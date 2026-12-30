//! 短线复盘：真实涨停/炸板/跌停/昨日涨停池、连板天梯、情绪周期、题材轮动、明日验证。
//!
//! 情绪分 = 35% 热度 + 40% 赚钱效应 + 25% 结构 − 25% 跌停压力（easy-stock 口径）。
//! 输入全部来自东方财富真实池子 + 全市场快照 + 行业/概念板块。

use crate::domain::*;
use serde::{Deserialize, Serialize};
use crate::util::{round2, today_str};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ReviewSnapshot {
    pub date: String,
    pub emotion: EmotionSnapshot,
    pub ladder: Vec<(u32, Vec<LimitUpStock>)>,
    pub themes: Vec<ThemeInfo>,
    pub first_boards: Vec<LimitUpStock>,
    pub broken_pool: Vec<LimitUpStock>,
    pub limit_down_pool: Vec<LimitUpStock>,
    pub yesterday_pool: Vec<LimitUpStock>,
    pub lhb: Vec<LhbItem>,
    pub news: Vec<NewsItem>,
    pub notes: Vec<String>,
}

/// 由真实池子 + 市场宽度计算情绪快照。
pub fn emotion_snapshot(pools: &LimitPools, index_pct: f64, up_count: u32, down_count: u32) -> EmotionSnapshot {
    let lu = pools.limit_up.len() as u32;
    let broken = pools.broken.len() as u32;
    let limit_down = pools.limit_down.len() as u32;
    let max_streak = pools.limit_up.iter().map(|s| s.streak).max().unwrap_or(0);
    let first_board = pools.limit_up.iter().filter(|s| s.streak <= 1).count() as u32;
    let multi = pools.limit_up.iter().filter(|s| s.streak >= 2).count() as u32;

    // 晋级率：昨日涨停今日继续涨停家数 / 昨日涨停家数。
    let yesterday_syms: std::collections::HashSet<&str> = pools.yesterday_limit_up.iter().map(|s| s.symbol.as_str()).collect();
    let today_set: std::collections::HashSet<&str> = pools.limit_up.iter().map(|s| s.symbol.as_str()).collect();
    let promoted = yesterday_syms.iter().filter(|s| today_set.contains(*s)).count() as u32;
    let promotion_rate = if yesterday_syms.is_empty() {
        if pools.limit_up.is_empty() { 0.0 } else { multi as f64 / pools.limit_up.len() as f64 * 100.0 }
    } else {
        promoted as f64 / yesterday_syms.len() as f64 * 100.0
    };

    // 昨日涨停溢价：昨日涨停池今日平均涨跌幅。
    let yesterday_premium = if pools.yesterday_limit_up.is_empty() {
        0.0
    } else {
        pools.yesterday_limit_up.iter().map(|s| s.change_pct).sum::<f64>() / pools.yesterday_limit_up.len() as f64
    };

    let width = if up_count + down_count > 0 {
        up_count as f64 / (up_count + down_count) as f64 * 100.0
    } else {
        50.0
    };
    let max_streak_seen = pools.limit_up.iter().map(|s| s.streak).chain(pools.yesterday_limit_up.iter().map(|s| s.streak)).max().unwrap_or(0);
    let heat = ((lu.min(120) as f64 * 1.5) * 0.55 + width * 0.35 + (max_streak_seen.min(10) as f64 * 3.0)).clamp(0.0, 100.0);
    let profit_effect = (50.0 + yesterday_premium * 12.0 + promotion_rate * 0.35 - (broken as f64 / (lu.max(1) + broken) as f64) * 20.0).clamp(0.0, 100.0);
    let seal_ratio = if lu + broken > 0 { lu as f64 / (lu + broken) as f64 } else { 0.5 };
    let broken_rate = if lu + broken > 0 { broken as f64 / (lu + broken) as f64 * 100.0 } else { 0.0 };
    let structure = (seal_ratio * 70.0 + if max_streak_seen >= 5 { 25.0 } else if max_streak_seen >= 3 { 20.0 } else { 12.0 } + (1.0 - broken_rate / 100.0) * 8.0).clamp(0.0, 100.0);
    let limit_down_pressure = (limit_down as f64 * 12.0).clamp(0.0, 100.0);
    let score = (0.35 * heat + 0.40 * profit_effect + 0.25 * structure - 0.25 * limit_down_pressure).clamp(0.0, 100.0);
    let phase = if score < 25.0 {
        "冰点"
    } else if score < 40.0 {
        "退潮"
    } else if score < 52.0 {
        "启动/修复"
    } else if score < 68.0 {
        if broken_rate > 35.0 { "强分歧" } else { "发酵/主升" }
    } else if score < 82.0 {
        "高潮"
    } else {
        "高潮（警惕分歧）"
    };
    EmotionSnapshot {
        date: pools.date.clone(),
        limit_up: lu,
        limit_down,
        broken,
        max_streak,
        first_board,
        promotion_rate: round2(promotion_rate),
        heat: round2(heat),
        profit_effect: round2(profit_effect),
        structure: round2(structure),
        limit_down_pressure: round2(limit_down_pressure),
        score: round2(score),
        phase: phase.to_string(),
        index_pct: round2(index_pct),
        up_count,
        down_count,
        yesterday_premium: round2(yesterday_premium),
        broken_rate: round2(broken_rate),
    }
}

/// 连板天梯：按连板高度分组降序。
pub fn build_ladder(limit_up: &[LimitUpStock]) -> Vec<(u32, Vec<LimitUpStock>)> {
    let mut list = limit_up.to_vec();
    list.sort_by(|a, b| {
        b.streak
            .cmp(&a.streak)
            .then(b.seal_amount.partial_cmp(&a.seal_amount).unwrap_or(std::cmp::Ordering::Equal))
    });
    let mut out: Vec<(u32, Vec<LimitUpStock>)> = Vec::new();
    for item in list {
        let s = item.streak.max(1);
        if let Some(last) = out.last_mut() {
            if last.0 == s {
                last.1.push(item);
                continue;
            }
        }
        out.push((s, vec![item]));
    }
    out
}

pub fn rank_themes(mut themes: Vec<ThemeInfo>) -> Vec<ThemeInfo> {
    themes.sort_by(|a, b| b.heat.partial_cmp(&a.heat).unwrap_or(std::cmp::Ordering::Equal));
    themes
}

pub fn first_boards(limit_up: &[LimitUpStock]) -> Vec<LimitUpStock> {
    let mut v: Vec<LimitUpStock> = limit_up.iter().filter(|s| s.streak <= 1).cloned().collect();
    v.sort_by(|a, b| b.seal_amount.partial_cmp(&a.seal_amount).unwrap_or(std::cmp::Ordering::Equal));
    v
}

/// 构建复盘快照（全部真实池子与市场数据）。
pub fn build_snapshot(
    pools: LimitPools,
    themes: Vec<ThemeInfo>,
    index_pct: f64,
    up_count: u32,
    down_count: u32,
    lhb: Vec<LhbItem>,
    news: Vec<NewsItem>,
) -> ReviewSnapshot {
    let emotion = emotion_snapshot(&pools, index_pct, up_count, down_count);
    let ladder = build_ladder(&pools.limit_up);
    let themes = rank_themes(themes);
    let first_boards = first_boards(&pools.limit_up);
    let mut notes = vec![
        "情绪分公式：35% 热度 + 40% 赚钱效应 + 25% 结构 − 25% 跌停压力".into(),
        "涨停/炸板/跌停/昨日涨停池来自东方财富 push2ex；晋级率=昨日涨停今日继续涨停数/昨日涨停数；昨日溢价=昨日涨停池今日平均涨跌幅".into(),
        "涨停原因与几天几板优先采用涨停揭秘字段，缺失时回退为东财行业字段".into(),
        format!("数据日期：{}；涨跌家数来自全市场 A 股快照", if pools.date.is_empty() { today_str() } else { pools.date.clone() }),
    ];
    if pools.limit_up.is_empty() {
        notes.push("涨停池为空：可能为非交易日或盘前尚未生成".into());
    }
    ReviewSnapshot {
        date: pools.date.clone(),
        emotion,
        ladder,
        themes,
        first_boards,
        broken_pool: pools.broken,
        limit_down_pool: pools.limit_down,
        yesterday_pool: pools.yesterday_limit_up,
        lhb,
        news,
        notes,
    }
}

/// 生成“明日验证”条目：收盘后写下方向性条件，次日自动对账。
pub fn create_verification(symbol: &str, name: &str, dashboard: &DecisionDashboard, bars: &[Bar]) -> VerificationItem {
    let direction = if dashboard.sentiment_score >= 60.0 {
        "偏多"
    } else if dashboard.sentiment_score < 40.0 {
        "偏空"
    } else {
        "震荡"
    };
    let price = dashboard.price;
    let condition = match direction {
        "偏多" => format!("次日不跌破支撑 {:.2} 且收盘站上 {:.2} 视为验证", dashboard.support, price * 1.005),
        "偏空" => format!("次日跌破 {:.2} 或反弹不过压力 {:.2} 视为验证", dashboard.stop_loss, dashboard.resistance),
        _ => format!("次日维持 {:.2} ~ {:.2} 区间震荡视为验证", dashboard.support, dashboard.resistance),
    };
    let base_rate = if bars.len() >= 20 {
        let n = bars.len().min(60);
        let seg = &bars[bars.len() - n..];
        let up = seg.windows(2).filter(|w| w[1].close > w[0].close).count();
        Some(round2(up as f64 / (seg.len().saturating_sub(1).max(1)) as f64 * 100.0))
    } else {
        None
    };
    VerificationItem {
        id: format!("v_{}", symbol),
        date: today_str(),
        symbol: symbol.to_string(),
        name: name.to_string(),
        direction: direction.to_string(),
        condition,
        base_rate,
        status: "待验证".into(),
        resolved_date: None,
        actual_pct: None,
        note: format!("基准价 {:.2}", price),
    }
}

/// 次日对账：`latest_pct` 为次日涨跌幅，`latest_price` 为次日收盘价。
pub fn reconcile_verification(item: &mut VerificationItem, today: &str, latest_price: f64, latest_pct: f64) -> bool {
    if item.status != "待验证" || item.date == today {
        return false;
    }
    let ok = match item.direction.as_str() {
        "偏多" => latest_pct > 0.0,
        "偏空" => latest_pct < 0.0,
        _ => latest_pct.abs() < 2.0,
    };
    item.status = if ok { "已验证".into() } else { "被证伪".into() };
    item.resolved_date = Some(today.to_string());
    item.actual_pct = Some(round2(latest_pct));
    item.note = format!("{} 收盘 {:.2}，涨跌 {:.2}%", today, latest_price, latest_pct);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{demo_limit_up, demo_themes};

    fn pools() -> LimitPools {
        LimitPools {
            date: "2026-12-23".into(),
            limit_up: demo_limit_up(),
            broken: demo_limit_up().into_iter().take(2).map(|mut s| { s.open_times = 1; s }).collect(),
            limit_down: demo_limit_up().into_iter().take(1).collect(),
            yesterday_limit_up: demo_limit_up().into_iter().take(4).map(|mut s| { s.change_pct = 2.0; s }).collect(),
        }
    }

    #[test]
    fn emotion_and_ladder_are_consistent() {
        let p = pools();
        let e = emotion_snapshot(&p, 1.2, 3200, 1600);
        assert_eq!(e.limit_up, p.limit_up.len() as u32);
        assert_eq!(e.broken, 2);
        assert_eq!(e.limit_down, 1);
        assert!(e.max_streak >= 5);
        assert!((0.0..=100.0).contains(&e.score));
        assert!(e.yesterday_premium > 0.0);
        assert!(!e.phase.is_empty());
        let ladder = build_ladder(&p.limit_up);
        assert!(!ladder.is_empty());
        assert!(ladder[0].0 >= ladder.last().unwrap().0);
        let snap = build_snapshot(p.clone(), demo_themes(), 1.2, 3200, 1600, vec![], vec![]);
        let direct = emotion_snapshot(&p, 1.2, 3200, 1600);
        assert_eq!(snap.emotion.broken_rate, direct.broken_rate, "总览/短线必须同源：炸板率");
        assert_eq!(snap.emotion.promotion_rate, direct.promotion_rate, "总览/短线必须同源：晋级率");
        assert_eq!(snap.emotion.score, direct.score, "总览/短线必须同源：情绪分");
        assert!(!snap.themes.is_empty());
        assert!(snap.first_boards.iter().all(|s| s.streak <= 1));
        assert!(!snap.notes.is_empty());
    }

    #[test]
    fn verification_lifecycle() {
        let d = DecisionDashboard { sentiment_score: 75.0, price: 100.0, support: 95.0, resistance: 108.0, stop_loss: 92.0, ..Default::default() };
        let bars = crate::indicators::tests::sample_bars(70);
        let mut v = create_verification("600519", "贵州茅台", &d, &bars);
        assert_eq!(v.status, "待验证");
        let today = v.date.clone();
        assert!(!reconcile_verification(&mut v, &today, 100.0, 1.0), "当日不对账");
        assert!(reconcile_verification(&mut v, "2099-01-01", 101.0, 1.0));
        assert_eq!(v.status, "已验证");
        assert!(v.actual_pct.is_some());
    }
}
