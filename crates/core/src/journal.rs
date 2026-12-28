//! 交易日志（vibe-astock 交易日志 + easy-stock 复盘手册的有机结合）。
//!
//! - 玩法标签：打板 / 低吸 / 接力 / 半路 / 套利 / 其它
//! - 自动标注：入场日情绪标签、连板高度
//! - 事后复盘：最大浮盈 / 最大回撤（基于 K 线）
//! - 统计：按玩法汇总胜率与盈亏幅度

use crate::domain::*;
use crate::util::round2;

pub const PLAYBOOKS: [&str; 6] = ["打板", "低吸", "接力", "半路", "套利", "其它"];

pub fn sentiment_tag(emotion_score: f64) -> &'static str {
    if emotion_score < 30.0 {
        "冰点"
    } else if emotion_score < 50.0 {
        "修复"
    } else if emotion_score < 70.0 {
        "发酵"
    } else {
        "高潮"
    }
}

pub fn board_position(streak: u32) -> String {
    match streak {
        0 => "未涨停".into(),
        1 => "首板".into(),
        n => format!("{n}连板"),
    }
}

/// 自动标签：情绪分 + 连板数，对应 vibe-astock “入场日情绪自动标注”。
pub fn auto_tag(emotion_score: f64, streak: Option<u32>) -> (String, String) {
    let s = sentiment_tag(emotion_score).to_string();
    let b = streak.map(board_position).unwrap_or_else(|| "未标注".into());
    (s, b)
}

#[allow(clippy::too_many_arguments)]
pub fn create_entry(
    id: &str,
    date: &str,
    symbol: &str,
    name: &str,
    side: &str,
    playbook: &str,
    plan: &str,
    stop_loss: f64,
    take_profit: f64,
    sentiment: &str,
    position: &str,
) -> JournalEntry {
    JournalEntry {
        id: id.to_string(),
        date: date.to_string(),
        symbol: symbol.to_string(),
        name: name.to_string(),
        side: side.to_string(),
        playbook: if playbook.is_empty() { "其它".into() } else { playbook.to_string() },
        sentiment_tag: sentiment.to_string(),
        board_pos: position.to_string(),
        plan: plan.to_string(),
        review: String::new(),
        stop_loss,
        take_profit,
        max_gain_pct: 0.0,
        max_drawdown_pct: 0.0,
    }
}

/// 计算入场后 `hold_days` 内的最大浮盈与最大回撤（以入场日收盘为基准；空头反向）。
pub fn max_excursion(bars: &[Bar], entry_date: &str, side: &str, hold_days: usize) -> (f64, f64) {
    let Some(idx) = bars.iter().position(|b| b.date == entry_date) else {
        return (0.0, 0.0);
    };
    let entry = bars[idx].close;
    if entry <= 0.0 {
        return (0.0, 0.0);
    }
    let end = (idx + hold_days.max(1)).min(bars.len());
    let mut best = 0.0_f64;
    let mut worst = 0.0_f64;
    for b in &bars[idx..end] {
        let (hi, lo) = if side.contains("空") {
            ((entry - b.low) / entry * 100.0, (entry - b.high) / entry * 100.0)
        } else {
            ((b.high - entry) / entry * 100.0, (b.low - entry) / entry * 100.0)
        };
        best = best.max(hi);
        worst = worst.min(lo);
    }
    (round2(best), round2(worst))
}

pub fn apply_excursion(entry: &mut JournalEntry, bars: &[Bar]) -> bool {
    let (gain, dd) = max_excursion(bars, &entry.date, &entry.side, 10);
    if gain == 0.0 && dd == 0.0 {
        return false;
    }
    entry.max_gain_pct = gain;
    entry.max_drawdown_pct = dd;
    true
}

/// 按玩法统计：(玩法, 笔数, 平均最大浮盈%, 平均最大回撤%)。
pub fn playbook_stats(entries: &[JournalEntry]) -> Vec<(String, usize, f64, f64)> {
    let mut out = Vec::new();
    for pb in PLAYBOOKS {
        let xs: Vec<&JournalEntry> = entries.iter().filter(|e| e.playbook == pb).collect();
        if xs.is_empty() {
            continue;
        }
        let n = xs.len() as f64;
        let gain = xs.iter().map(|e| e.max_gain_pct).sum::<f64>() / n;
        let dd = xs.iter().map(|e| e.max_drawdown_pct).sum::<f64>() / n;
        out.push((pb.to_string(), xs.len(), round2(gain), round2(dd)));
    }
    out
}

/// 按情绪标签统计笔数与平均最大浮盈，帮助识别“在什么情绪下什么玩法有效”。
pub fn sentiment_stats(entries: &[JournalEntry]) -> Vec<(String, usize, f64)> {
    let mut out = Vec::new();
    for tag in ["冰点", "修复", "发酵", "高潮", "未标注"] {
        let xs: Vec<&JournalEntry> = entries.iter().filter(|e| e.sentiment_tag == tag).collect();
        if xs.is_empty() {
            continue;
        }
        let gain = xs.iter().map(|e| e.max_gain_pct).sum::<f64>() / xs.len() as f64;
        out.push((tag.to_string(), xs.len(), round2(gain)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::demo_bars;

    #[test]
    fn excursion_and_stats_work() {
        let bars = demo_bars("600519", 80);
        let date = bars[40].date.clone();
        let (gain, dd) = max_excursion(&bars, &date, "做多", 10);
        assert!(gain >= 0.0);
        assert!(dd <= 0.0);
        let mut e = create_entry("j1", &date, "600519", "贵州茅台", "做多", "低吸", "回踩 MA20", 90.0, 120.0, sentiment_tag(80.0), "未涨停");
        assert_eq!(e.sentiment_tag, "高潮");
        assert!(apply_excursion(&mut e, &bars));
        assert!(e.max_gain_pct >= 0.0);
        let stats = playbook_stats(std::slice::from_ref(&e));
        assert_eq!(stats[0].0, "低吸");
        assert_eq!(stats[0].1, 1);
        let s = sentiment_stats(std::slice::from_ref(&e));
        assert_eq!(s[0].0, "高潮");
    }

    #[test]
    fn tags_and_boundaries() {
        assert_eq!(sentiment_tag(10.0), "冰点");
        assert_eq!(sentiment_tag(55.0), "发酵");
        assert_eq!(board_position(3), "3连板");
        assert_eq!(auto_tag(72.0, Some(2)).0, "高潮");
        assert_eq!(auto_tag(72.0, Some(2)).1, "2连板");
    }
}
