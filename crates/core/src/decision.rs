//! 决策仪表盘（daily_stock_analysis 结构 × TradingAgents 证据纪律）。
//!
//! 所有结论都来自可复算的行情/指标/筹码/信号，并给出失效条件与观察点；
//! 不输出确定性买卖指令，仅作为研究参考。

use crate::domain::*;
use crate::indicators::snapshot_extras;
use crate::util::{now_str, round2};

pub struct DecisionInput<'a> {
    pub quote: &'a Quote,
    pub bars: &'a [Bar],
    pub ind: &'a IndicatorSnapshot,
    pub chip: &'a ChipDistribution,
    pub signal: &'a SignalSummary,
    pub news: &'a [NewsItem],
}

/// A 股情绪分档（daily_stock_analysis decision_scale 对齐）。
pub fn score_band(score: f64) -> (&'static str, &'static str, &'static str) {
    if score >= 80.0 {
        ("强烈看多", "积极关注", "偏多")
    } else if score >= 60.0 {
        ("看多", "关注买入", "偏多")
    } else if score >= 40.0 {
        ("观望", "等待确认", "中性")
    } else if score >= 20.0 {
        ("谨慎", "控制仓位", "偏空")
    } else {
        ("看空", "回避风险", "偏空")
    }
}

pub fn news_sentiment(news: &[NewsItem]) -> (f64, Vec<String>, Vec<String>) {
    let mut score: f64 = 0.0;
    let mut cats = Vec::new();
    let mut risks = Vec::new();
    for item in news {
        let text = format!("{} {}", item.title, item.summary);
        let hit_pos = ["预增", "增长", "中标", "订单", "回购", "分红", "突破", "超预期", "净买入", "涨价", "获批"];
        let hit_neg = ["预减", "亏损", "减持", "处罚", "问询", "风险警示", "风险提示", "下调", "解禁", "净卖出", "退市", "立案"];
        for k in hit_pos {
            if text.contains(k) {
                score += 1.0;
                if !cats.contains(&item.title) {
                    cats.push(item.title.clone());
                }
            }
        }
        for k in hit_neg {
            if text.contains(k) {
                score -= 1.0;
                if !risks.contains(&item.title) {
                    risks.push(item.title.clone());
                }
            }
        }
    }
    (score.clamp(-4.0, 4.0), cats, risks)
}

pub fn build_dashboard(input: DecisionInput<'_>) -> DecisionDashboard {
    let q = input.quote;
    let ind = input.ind;
    let chip = input.chip;
    let sig = input.signal;
    let bars = input.bars;
    let name = if q.name.is_empty() { q.symbol.clone() } else { q.name.clone() };
    let price = if q.price > 0.0 { q.price } else { bars.last().map(|b| b.close).unwrap_or(0.0) };
    let (_ch60, _ch20, high20, low20, vr) = snapshot_extras(bars);
    let ma5 = ind.ma5;
    let ma10 = ind.ma10;
    let ma20 = ind.ma20;
    let ma60 = ind.ma60;
    let fin = |x: f64| x.is_finite() && x > 0.0;
    let trend_bull = fin(price) && fin(ma5) && fin(ma10) && fin(ma20) && price > ma20 && ma5 > ma10 && ma10 > ma20;
    let bear = fin(price) && fin(ma20) && price < ma20 && fin(ma5) && fin(ma10) && ma5 < ma10;
    let (ma_alignment, trend_score) = if trend_bull {
        ("多头排列".to_string(), 82.0)
    } else if bear {
        ("空头排列".to_string(), 22.0)
    } else if fin(price) && fin(ma20) && price > ma20 {
        ("均线纠缠偏多".to_string(), 60.0)
    } else {
        ("均线纠缠".to_string(), 48.0)
    };

    // 情绪评分：趋势 30 + 动量 25 + 量能 15 + 筹码 15 + 信号 15。
    let mut score: f64 = 0.0;
    score += trend_score * 0.30;
    let mut mom: f64 = 50.0;
    if ind.rsi14.is_finite() {
        mom += (ind.rsi14 - 50.0) * 0.35;
    }
    if ind.macd_hist.is_finite() {
        mom += if ind.macd_hist > 0.0 { 8.0 } else { -8.0 };
    }
    mom = mom.clamp(0.0, 100.0);
    score += mom * 0.25;
    let vol_score = {
        let v = if ind.volume_ratio5.is_finite() && ind.volume_ratio5 > 0.0 { ind.volume_ratio5 } else { vr };
        let mut v: f64 = if (1.2..=4.0).contains(&v) { 70.0 } else if v > 4.0 { 55.0 } else { 45.0 };
        if q.change_pct > 0.0 && v > 50.0 {
            v += 10.0;
        }
        v.clamp(0.0, 100.0)
    };
    score += vol_score * 0.15;
    let chip_score: f64 = if chip.profit_ratio > 0.0 {
        (chip.profit_ratio * 0.6 + (100.0 - chip.concentration90.min(100.0)) * 0.4).clamp(0.0, 100.0)
    } else {
        50.0
    };
    score += chip_score * 0.15;
    let sig_score: f64 = ((sig.buy_score as f64 - sig.sell_score as f64) * 6.0 + 50.0).clamp(0.0, 100.0);
    score += sig_score * 0.15;
    let (news_score, catalysts, news_risks) = news_sentiment(input.news);
    score += (news_score * 2.5).clamp(-10.0, 10.0);
    let mut risks = news_risks;
    if q.change_pct >= 7.0 {
        risks.push("短期涨幅较大，追高回撤风险上升".into());
        score -= 4.0;
    }
    if q.change_pct <= -7.0 {
        risks.push("当日跌幅较大，警惕趋势破位".into());
        score -= 3.0;
    }
    if ind.rsi14.is_finite() && ind.rsi14 > 80.0 {
        risks.push("RSI 超买，短线过热".into());
        score -= 3.0;
    }
    if fin(price) && fin(ma20) && price < ma20 {
        risks.push("收盘价位于 MA20 下方".into());
    }
    score = score.clamp(0.0, 100.0);
    let (band, advice, dtype) = score_band(score);

    let bias_ma5 = if fin(ma5) { (price / ma5 - 1.0) * 100.0 } else { 0.0 };
    let atr = if ind.atr14.is_finite() && ind.atr14 > 0.0 { ind.atr14 } else { price * 0.02 };
    let support = [low20, ma20, if ma60.is_finite() { ma60 } else { 0.0 }]
        .into_iter()
        .filter(|x| *x > 0.0 && *x <= price)
        .fold(0.0_f64, f64::max);
    let support = if support > 0.0 { support } else { (price - 2.0 * atr).max(0.01) };
    let resistance = [high20, price + 2.0 * atr]
        .into_iter()
        .filter(|x| *x > price)
        .fold(f64::INFINITY, f64::min);
    let resistance = if resistance.is_finite() { resistance } else { price + 2.0 * atr };
    let ideal_buy = round2((support * 1.01).min(price * 0.985));
    let secondary_buy = round2((support * 0.97).max(0.01));
    let stop_loss = round2((support - atr * 0.8).max(0.01).min(price * 0.93));
    let take_profit = round2((price + 3.0 * atr).max(resistance));

    let volume_status = {
        let v = if ind.volume_ratio5.is_finite() { ind.volume_ratio5 } else { vr };
        if v >= 2.5 {
            "显著放量"
        } else if v >= 1.5 {
            "温和放量"
        } else if v >= 0.8 {
            "量能平稳"
        } else {
            "缩量"
        }
    };
    let chip_health = if chip.profit_ratio >= 70.0 && chip.concentration90 < 25.0 {
        "筹码集中且获利盘充足"
    } else if chip.profit_ratio < 30.0 {
        "套牢盘较重，上方压力大"
    } else if chip.concentration90 > 40.0 {
        "筹码分散，分歧较大"
    } else {
        "筹码结构中性"
    };

    let position = if score >= 80.0 {
        "可分批建仓，单票不超过组合 20%"
    } else if score >= 60.0 {
        "轻仓试探，回踩支撑再加"
    } else if score >= 40.0 {
        "暂不建仓，等待放量突破或回踩企稳"
    } else {
        "以防守为主，已有持仓考虑减仓"
    };
    let entry_plan = if score >= 60.0 {
        format!(
            "理想买点 {:.2}（支撑 {} 上方），次级买点 {:.2}；不追高于 {:.2}",
            ideal_buy,
            round2(support),
            secondary_buy,
            round2(resistance)
        )
    } else {
        format!("等待站稳 MA20（{:.2}）且量能回升后再评估", if fin(ma20) { ma20 } else { price })
    };
    let risk_control = format!("止损参考 {:.2}（跌破 {} 或 2×ATR 离场）；止盈参考 {:.2}", stop_loss, round2(support), take_profit);

    let types = if trend_bull { "趋势跟随" } else if bear { "超跌反弹" } else { "区间震荡" };
    let checklist = vec![
        format!("趋势：{}（{} 分）", ma_alignment, trend_score as i32),
        format!(
            "量能：{}（量比 {:.2}，换手 {:.2}%）",
            volume_status,
            if ind.volume_ratio5.is_finite() { ind.volume_ratio5 } else { vr },
            q.turnover
        ),
        format!(
            "筹码：{}（获利盘 {:.1}%，90% 成本 {:.2}~{:.2}）",
            chip_health, chip.profit_ratio, chip.cost90_low, chip.cost90_high
        ),
        format!("技术信号：{}", sig.verdict),
        format!("RSI14 {:.1}，MACD 柱 {:.3}，ATR14 {:.2}", ind.rsi14, ind.macd_hist, atr),
    ];
    let confidence = if bars.len() >= 120 && !chip.histogram.is_empty() && !q.is_index {
        "中高（数据充分）"
    } else if bars.len() >= 60 {
        "中（数据基本充分）"
    } else {
        "低（历史数据不足）"
    };
    let mut watch_conditions = vec![
        format!("放量突破 {:.2} 且站稳 2 日，确认趋势延续", round2(resistance)),
        format!("回踩 {:.2} 缩量企稳可观察低吸机会", round2(ideal_buy)),
        format!("跌破 {:.2} 则按纪律止损/回避", round2(stop_loss)),
    ];
    if sig.sell_score > sig.buy_score && sig.sell_score >= 4 {
        watch_conditions.insert(0, "卖出信号占优，优先观察风险".into());
    }

    DecisionDashboard {
        symbol: q.symbol.clone(),
        name,
        price,
        generated_at: now_str(),
        sentiment_score: round2(score),
        operation_advice: advice.to_string(),
        decision_type: format!("{band}/{dtype}/{types}"),
        confidence: confidence.to_string(),
        one_sentence: format!(
            "{}（{}分）：{}，{}；关键支撑 {:.2}，压力 {:.2}",
            band, score as i32, ma_alignment, sig.verdict, round2(support), round2(resistance)
        ),
        ma_alignment: ma_alignment.to_string(),
        trend_score,
        is_bullish: score >= 60.0,
        ma5: round2(ma5),
        ma10: round2(ma10),
        ma20: round2(ma20),
        bias_ma5: round2(bias_ma5),
        support: round2(support),
        resistance: round2(resistance),
        volume_status: volume_status.to_string(),
        volume_ratio: round2(if ind.volume_ratio5.is_finite() { ind.volume_ratio5 } else { vr }),
        turnover: round2(q.turnover),
        chip_profit_ratio: round2(chip.profit_ratio),
        chip_avg_cost: round2(chip.avg_cost),
        chip_concentration: round2(chip.concentration90),
        chip_health: chip_health.to_string(),
        ideal_buy,
        secondary_buy,
        stop_loss,
        take_profit,
        position_advice: position.to_string(),
        entry_plan,
        risk_control,
        checklist,
        watch_conditions,
        risk_warnings: risks,
        catalysts,
        key_points: vec![
            format!("情绪评分 {:.1}（{band}），建议：{advice}", score),
            format!("趋势 {}，{}", ma_alignment, volume_status),
            format!("量比 {:.2}，换手率 {:.2}%", q.volume_ratio, q.turnover),
        ],
        data_sources: vec![format!("行情:{}", q.source), "技术指标: 本地计算".into(), "筹码: 本地 CYQ 推断".into()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::indicators::chip_distribution;
    use crate::indicators::compute_snapshot;
    use crate::indicators::tests::sample_bars;
    use crate::fixtures::{demo_news, demo_quote};
    use crate::signal::{evaluate, Sensitivity};

    #[test]
    fn dashboard_is_consistent() {
        let bars = sample_bars(180);
        let q = demo_quote("600519");
        let ind = compute_snapshot(&bars);
        let chip = chip_distribution(&bars, 40);
        let sig = evaluate(&bars, "600519", "贵州茅台", Sensitivity::Standard);
        let news = demo_news(Some("600519"));
        let d = build_dashboard(DecisionInput {
            quote: &q,
            bars: &bars,
            ind: &ind,
            chip: &chip,
            signal: &sig,
            news: &news,
        });
        assert!((0.0..=100.0).contains(&d.sentiment_score));
        assert!(d.stop_loss > 0.0);
        assert!(d.take_profit > d.stop_loss);
        assert!(d.ideal_buy > 0.0);
        assert!(!d.one_sentence.is_empty());
        assert!(!d.checklist.is_empty());
    }

    #[test]
    fn bands_cover_range() {
        assert_eq!(score_band(85.0).0, "强烈看多");
        assert_eq!(score_band(65.0).0, "看多");
        assert_eq!(score_band(45.0).0, "观望");
        assert_eq!(score_band(25.0).0, "谨慎");
        assert_eq!(score_band(10.0).0, "看空");
    }
}
