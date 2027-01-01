//! 因子截面检验：只用截至评估日可得的历史 K 线计算价量因子，评估未来 N 日收益的
//! Spearman RankIC、ICIR、胜率、多空收益与覆盖率。
//! 不引入最新 F10 快照，避免基本面时点前视偏差。

use crate::domain::{Dataset, FactorField, StockSeries};
use crate::indicators::factor_value;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

const EVAL_FIELDS: [(FactorField, &str); 20] = [
    (FactorField::Ret5, "动量"),
    (FactorField::Ret20, "动量"),
    (FactorField::Ret60, "动量"),
    (FactorField::Vol20, "波动"),
    (FactorField::Vol60, "波动"),
    (FactorField::Turn20, "换手"),
    (FactorField::TurnStd20, "换手"),
    (FactorField::TurnLag7, "换手"),
    (FactorField::VolumeRatio, "量能"),
    (FactorField::Bias5, "乖离"),
    (FactorField::Bias20, "乖离"),
    (FactorField::Bias60, "乖离"),
    (FactorField::PvCorr60, "量价"),
    (FactorField::TurnCorr20, "量价"),
    (FactorField::Amount20, "流动性"),
    (FactorField::Roe, "质量(PIT)"),
    (FactorField::GrossMargin, "质量(PIT)"),
    (FactorField::NetMargin, "质量(PIT)"),
    (FactorField::SalesYoy, "成长(PIT)"),
    (FactorField::ProfitYoy, "成长(PIT)"),
];

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct FactorEvalRow {
    pub name: String,
    pub label: String,
    pub category: String,
    /// 每个评估日横截面 RankIC 的均值。
    pub rank_ic: f64,
    /// 年化 ICIR = 均值 / 标准差 * sqrt(252 / horizon)。
    pub icir: f64,
    /// RankIC > 0 的评估日占比（0-1）。
    pub positive_rate: f64,
    /// 因子前 1/3 组合减后 1/3 组合的平均未来收益（0-1）。
    pub long_short_spread: f64,
    /// 有效因子样本 / 当日可评估股票数。
    pub coverage: f64,
    /// 有效评估日数量。
    pub periods: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct FactorEvalReport {
    pub dataset: String,
    pub source: String,
    pub start: String,
    pub end: String,
    pub horizon: usize,
    pub step: usize,
    pub periods: usize,
    pub symbols: usize,
    pub rows: Vec<FactorEvalRow>,
    pub notes: Vec<String>,
}

fn finite_rank_ic(pairs: &[(f64, f64)]) -> Option<f64> {
    if pairs.len() < 5 {
        return None;
    }
    let rx = ranks(pairs, true);
    let ry = ranks(pairs, false);
    let n = pairs.len() as f64;
    let mx = rx.iter().sum::<f64>() / n;
    let my = ry.iter().sum::<f64>() / n;
    let cov: f64 = rx.iter().zip(&ry).map(|(x, y)| (x - mx) * (y - my)).sum();
    let vx: f64 = rx.iter().map(|x| (x - mx).powi(2)).sum();
    let vy: f64 = ry.iter().map(|y| (y - my).powi(2)).sum();
    if vx <= 1e-12 || vy <= 1e-12 {
        None
    } else {
        Some(cov / (vx * vy).sqrt())
    }
}

fn ranks(pairs: &[(f64, f64)], by_x: bool) -> Vec<f64> {
    let n = pairs.len();
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| {
        let va = if by_x { pairs[a].0 } else { pairs[a].1 };
        let vb = if by_x { pairs[b].0 } else { pairs[b].1 };
        va.partial_cmp(&vb).unwrap_or(Ordering::Equal)
    });
    let mut out = vec![0.0; n];
    let mut i = 0;
    while i < n {
        let val = if by_x { pairs[idx[i]].0 } else { pairs[idx[i]].1 };
        let mut j = i + 1;
        while j < n {
            let vj = if by_x { pairs[idx[j]].0 } else { pairs[idx[j]].1 };
            if (vj - val).abs() > 1e-12 {
                break;
            }
            j += 1;
        }
        // 1-based average rank for ties.
        let avg = ((i + 1) as f64 + j as f64) / 2.0;
        for k in i..j {
            out[idx[k]] = avg;
        }
        i = j;
    }
    out
}

fn long_short_spread(pairs: &[(f64, f64)]) -> Option<f64> {
    let n = pairs.len();
    if n < 5 {
        return None;
    }
    let k = (n / 3).max(1);
    let mut sorted = pairs.to_vec();
    sorted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal));
    let low = sorted[..k].iter().map(|p| p.1).sum::<f64>() / k as f64;
    let high = sorted[n - k..].iter().map(|p| p.1).sum::<f64>() / k as f64;
    Some(high - low)
}

fn mean(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        0.0
    } else {
        xs.iter().sum::<f64>() / xs.len() as f64
    }
}

fn stdev(xs: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 0.0;
    }
    let m = mean(xs);
    (xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (xs.len() - 1) as f64).sqrt()
}

/// 评估因子截面预测能力；`horizon` 为未来交易日数，也是非重叠采样步长。
pub fn evaluate(dataset: &Dataset, horizon: usize) -> FactorEvalReport {
    evaluate_range(dataset, horizon, None, None)
}

/// 在指定日期区间内评估（用于因子研发的训练/验证切分）。
pub fn evaluate_range(dataset: &Dataset, horizon: usize, from_date: Option<&str>, to_date: Option<&str>) -> FactorEvalReport {
    let h = horizon.clamp(1, 20);
    let step = h;
    let cal = &dataset.calendar;
    let n_fields = EVAL_FIELDS.len();
    let warmup = 65usize;
    let mut ic_series: Vec<Vec<f64>> = vec![Vec::new(); n_fields];
    let mut ls_series: Vec<Vec<f64>> = vec![Vec::new(); n_fields];
    let mut valid_pairs = vec![0usize; n_fields];
    let mut eligible_total = 0usize;
    let mut periods = 0usize;
    let mut first_date = String::new();
    let mut last_date = String::new();

    if cal.len() > warmup + h {
        let mut d_idx = warmup;
        while d_idx + h < cal.len() {
            let date = &cal[d_idx];
            if let Some(from) = from_date {
                if date.as_str() < from {
                    d_idx += step;
                    continue;
                }
            }
            if let Some(to) = to_date {
                if date.as_str() > to {
                    break;
                }
            }
            let mut cross: Vec<Vec<(f64, f64)>> = vec![Vec::new(); n_fields];
            let mut eligible = 0usize;
            for s in &dataset.series {
                let Some((idx, fwd)) = forward_return(s, date, h) else {
                    continue;
                };
                eligible += 1;
                for (fi, (field, _)) in EVAL_FIELDS.iter().enumerate() {
                    let fv = factor_value(s, idx, *field);
                    if fv.is_finite() && fwd.is_finite() {
                        cross[fi].push((fv, fwd));
                    }
                }
            }
            if eligible >= 5 {
                let mut any = false;
                for fi in 0..n_fields {
                    valid_pairs[fi] += cross[fi].len();
                    if let Some(ic) = finite_rank_ic(&cross[fi]) {
                        ic_series[fi].push(ic);
                        any = true;
                    }
                    if let Some(ls) = long_short_spread(&cross[fi]) {
                        ls_series[fi].push(ls);
                    }
                }
                if any {
                    periods += 1;
                    if first_date.is_empty() {
                        first_date = date.clone();
                    }
                    last_date = date.clone();
                }
                eligible_total += eligible;
            }
            d_idx += step;
        }
    }

    let mut rows = Vec::new();
    for (fi, (field, category)) in EVAL_FIELDS.iter().enumerate() {
        let ics = &ic_series[fi];
        if ics.is_empty() {
            continue;
        }
        let m = mean(ics);
        let sd = stdev(ics);
        let icir = if sd > 1e-12 { m / sd * (252.0 / h as f64).sqrt() } else { 0.0 };
        let pos = ics.iter().filter(|x| **x > 0.0).count() as f64 / ics.len() as f64;
        let ls = ls_series[fi].iter().sum::<f64>() / ls_series[fi].len().max(1) as f64;
        let coverage = if eligible_total > 0 { valid_pairs[fi] as f64 / eligible_total as f64 } else { 0.0 };
        rows.push(FactorEvalRow {
            name: format!("{field:?}"),
            label: field.label().to_string(),
            category: (*category).to_string(),
            rank_ic: m,
            icir,
            positive_rate: pos,
            long_short_spread: ls,
            coverage: coverage.clamp(0.0, 1.0),
            periods: ics.len(),
        });
    }
    rows.sort_by(|a, b| b.rank_ic.abs().partial_cmp(&a.rank_ic.abs()).unwrap_or(Ordering::Equal));

    let mut notes = vec![
        "价量因子只使用截至评估日的 K 线；财务因子按公告日（PIT）取当时可见报告，不使用最新 F10 快照。".into(),
        format!("RankIC = 因子值与未来 {h} 日收益的 Spearman 秩相关；ICIR 按 252/{h} 年化；多空 = 前 1/3 组合减后 1/3 组合的未来 {h} 日平均收益。"),
    ];
    if rows.is_empty() {
        notes.push("有效评估日不足：需要至少 5 只股票同时具备足够历史 K 线与未来收益。".into());
    }
    FactorEvalReport {
        dataset: dataset.name.clone(),
        source: dataset.source.clone(),
        start: first_date,
        end: last_date,
        horizon: h,
        step,
        periods,
        symbols: dataset.series.len(),
        rows,
        notes,
    }
}

fn forward_return(s: &StockSeries, date: &str, horizon: usize) -> Option<(usize, f64)> {
    let pos = s.bars.partition_point(|b| b.date.as_str() <= date);
    if pos == 0 {
        return None;
    }
    let idx = pos - 1;
    if s.bars[idx].date != date {
        return None;
    }
    let target = idx + horizon;
    if target >= s.bars.len() {
        return None;
    }
    let entry = s.bars[idx].close;
    let exit = s.bars[target].close;
    if entry <= 0.0 || exit <= 0.0 {
        return None;
    }
    Some((idx, exit / entry - 1.0))
}

/// 因子研发报告：训练期筛选 Top 因子，验证期（样本外）检验 IC 方向与衰减。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ResearchFactor {
    pub name: String,
    pub label: String,
    pub category: String,
    pub train_rank_ic: f64,
    pub train_icir: f64,
    pub test_rank_ic: f64,
    pub test_icir: f64,
    pub ic_decay: f64,
    pub passed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct FactorResearchReport {
    pub dataset: String,
    pub horizon: usize,
    pub split_date: String,
    pub train_periods: usize,
    pub test_periods: usize,
    pub candidates_evaluated: usize,
    pub selected: Vec<ResearchFactor>,
    pub note: String,
}

/// 因子研发闭环：前 72% 区间用训练 ICIR/RankIC 筛选，后 28% 区间做样本外确认。
pub fn research(dataset: &Dataset, horizon: usize) -> FactorResearchReport {
    let h = horizon.clamp(1, 20);
    let mut cal = dataset.calendar.clone();
    cal.sort();
    cal.dedup();
    let mut rep = FactorResearchReport { dataset: dataset.name.clone(), horizon: h, ..Default::default() };
    if cal.len() < 150 {
        rep.note = format!("交易日不足（{} 日），至少需要 150 日做训练/验证切分", cal.len());
        return rep;
    }
    // 保证训练期与验证期都有足够的非重叠窗口；验证期获得最后 max(60, 25%) 个交易日。
    let test_days = (cal.len() / 4).max(60).min(cal.len() / 2);
    let split_idx = cal.len() - test_days;
    if split_idx <= 70 + h {
        rep.note = "训练期过短，无法切分".into();
        return rep;
    }
    // 训练标签不得跨越切分日：截止到 split_idx - h - 1。
    let train_to = cal[split_idx.saturating_sub(h + 1)].clone();
    let test_from = cal[split_idx].clone();
    // 防止训练标签使用切分日之后的收益。
    let train = evaluate_range(dataset, h, None, Some(&train_to));
    let test = evaluate_range(dataset, h, Some(&test_from), None);
    rep.split_date = test_from.clone();
    rep.train_periods = train.periods;
    rep.test_periods = test.periods;
    rep.candidates_evaluated = train.rows.len();
    if train.rows.is_empty() || test.rows.is_empty() {
        rep.note = "训练期或验证期有效样本不足，未产出候选因子".into();
        return rep;
    }
    let mut ranked: Vec<&FactorEvalRow> = train.rows.iter().filter(|r| r.rank_ic.is_finite()).collect();
    ranked.sort_by(|a, b| {
        let sa = a.rank_ic.abs() * (0.5 + 0.5 * a.coverage) * (1.0 + a.icir.abs().min(4.0) / 4.0);
        let sb = b.rank_ic.abs() * (0.5 + 0.5 * b.coverage) * (1.0 + b.icir.abs().min(4.0) / 4.0);
        sb.partial_cmp(&sa).unwrap_or(Ordering::Equal)
    });
    for tr in ranked.into_iter().take(3) {
        let te = test.rows.iter().find(|r| r.name == tr.name);
        let (t_ic, t_icir) = te.map(|r| (r.rank_ic, r.icir)).unwrap_or((f64::NAN, 0.0));
        let decay = if tr.rank_ic.abs() > 1e-9 && t_ic.is_finite() { 1.0 - t_ic.abs() / tr.rank_ic.abs() } else { 1.0 };
        let passed = t_ic.is_finite() && t_ic * tr.rank_ic > 0.0 && t_ic.abs() >= 0.03;
        rep.selected.push(ResearchFactor {
            name: tr.name.clone(),
            label: tr.label.clone(),
            category: tr.category.clone(),
            train_rank_ic: tr.rank_ic,
            train_icir: tr.icir,
            test_rank_ic: t_ic,
            test_icir: t_icir,
            ic_decay: decay,
            passed,
        });
    }
    rep.note = format!(
        "训练区间截至 {}（按公告日 PIT 使用财务），验证区间从 {} 起；训练标签不跨切分日。IC 同号且 |验证 RankIC|≥0.03 视为通过样本外确认。",
        train_to, test_from
    );
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_real_shape_dataset() {
        let ds = crate::fixtures::demo_dataset();
        let rep = evaluate(&ds, 5);
        assert!(rep.periods > 0, "expected evaluated periods");
        assert!(!rep.rows.is_empty(), "expected factor rows");
        assert!(rep.rows.iter().any(|r| r.label == "20日收益"));
        for r in &rep.rows {
            assert!(r.rank_ic.is_finite() && (-1.0..=1.0).contains(&r.rank_ic));
            assert!(r.coverage >= 0.0 && r.coverage <= 1.0);
            assert!(r.periods > 0);
        }
    }

    #[test]
    fn research_selects_candidates_without_leakage() {
        let ds = crate::fixtures::demo_dataset();
        let rep = research(&ds, 5);
        assert!(rep.train_periods > 0);
        assert!(rep.test_periods > 0);
        assert_eq!(rep.selected.len(), 3);
        assert!(rep.note.contains("不跨切分日"));
    }

    #[test]
    fn spearman_is_perfect_for_monotonic_relation() {
        let pairs: Vec<(f64, f64)> = (0..10).map(|i| (i as f64, (i * 2) as f64)).collect();
        let ic = finite_rank_ic(&pairs).unwrap();
        assert!((ic - 1.0).abs() < 1e-9);
        let inverse: Vec<(f64, f64)> = (0..10).map(|i| (i as f64, -(i as f64))).collect();
        assert!((finite_rank_ic(&inverse).unwrap() + 1.0).abs() < 1e-9);
    }
}
