//! 因子实验室：用真实 K 线 + 真实 F10 为个股计算 65 个因子值（与 Vibe-Quant 因子口径对齐）。
//! 仅对真实数据做计算；缺失基本面字段返回 NaN 并在界面显示“缺失”。

use crate::catalog::factor_catalog;
use crate::domain::*;
use crate::indicators::factor_value;
use crate::providers::service::StockContext;
use crate::util::mean;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct FactorRow {
    pub name: String,
    pub category: String,
    pub description: String,
    pub value: f64,
    pub display: String,
}

const FIELDS: [FactorField; 41] = [
    FactorField::Close, FactorField::Cap, FactorField::FloatCap, FactorField::Pe, FactorField::Pb, FactorField::Ps, FactorField::Pcf,
    FactorField::DivYield, FactorField::Roe, FactorField::GrossMargin, FactorField::NetMargin, FactorField::SalesYoy, FactorField::ProfitYoy,
    FactorField::QSalesYoy, FactorField::QProfitYoy, FactorField::OcfMargin, FactorField::Ret5, FactorField::Ret20, FactorField::Ret60,
    FactorField::Ret120, FactorField::Ret250, FactorField::Vol20, FactorField::Vol60, FactorField::Turn20, FactorField::TurnStd20,
    FactorField::TurnLag7, FactorField::VolumeRatio, FactorField::Bias5, FactorField::Bias20, FactorField::Bias60, FactorField::PvCorr60,
    FactorField::TurnCorr20, FactorField::Ep, FactorField::Bp, FactorField::CashYield, FactorField::Leverage, FactorField::ProfitAssets,
    FactorField::OcfAssets, FactorField::Amount20, FactorField::ProfitGrowth242, FactorField::OcfGrowth242,
];

fn fmt_value(v: f64, name: &str) -> String {
    if !v.is_finite() {
        return "缺失".into();
    }
    if name.contains("cap") || name == "cap" || name.contains("amount20") || name == "amount_5" || name == "profit_ttm" || name == "ocf_ttm" || name == "sales_ttm" || name == "assets" || name == "liabilities" {
        return crate::util::money(v);
    }
    if v.abs() >= 100.0 {
        format!("{:.1}", v)
    } else if v.abs() >= 1.0 {
        format!("{:.2}", v)
    } else {
        format!("{:.4}", v)
    }
}

pub fn compute_factors(ctx: &StockContext) -> Vec<FactorRow> {
    let mut f = ctx.fundamentals.clone().unwrap_or_default();
    if f.cap <= 0.0 { f.cap = ctx.quote.market_cap; }
    if f.float_cap <= 0.0 { f.float_cap = ctx.quote.float_cap; }
    if f.pe == 0.0 { f.pe = ctx.quote.pe; }
    if f.pb == 0.0 { f.pb = ctx.quote.pb; }
    if f.ps <= 0.0 && f.cap > 0.0 && f.revenue_ttm > 0.0 { f.ps = f.cap / f.revenue_ttm; }
    if f.pcf <= 0.0 && f.cap > 0.0 && f.ocf_ttm > 0.0 { f.pcf = f.cap / f.ocf_ttm; }
    let series = StockSeries { symbol: ctx.quote.symbol.clone(), name: ctx.quote.name.clone(), bars: ctx.bars.clone(), fundamentals: f.clone(), pit: Vec::new() };
    let idx = series.bars.len().saturating_sub(1);
    let catalog = factor_catalog();
    let mut rows = Vec::with_capacity(65);
    for (i, field) in FIELDS.iter().enumerate() {
        let field = *field;
        let v = factor_value(&series, idx, field);
        let (name, cat, desc) = catalog.get(i).cloned().unwrap_or_else(|| (field.label().to_string(), "其他", ""));
        rows.push(FactorRow { display: fmt_value(v, &name), name, category: cat.to_string(), description: desc.to_string(), value: if v.is_finite() { v } else { f64::NAN } });
    }
    let bars = &ctx.bars;
    let n = bars.len();
    let close_arr: Vec<f64> = bars.iter().map(|b| b.close).collect();
    let avg = |xs: &[f64]| -> f64 { if xs.is_empty() { f64::NAN } else { mean(xs) } };
    let last_n = |k: usize, f: &dyn Fn(&Bar) -> f64| -> f64 {
        if n == 0 { f64::NAN } else { avg(&bars[n.saturating_sub(k)..].iter().map(|b| f(b)).collect::<Vec<_>>()) }
    };
    let range = |k: usize| -> f64 {
        if n < 2 { return f64::NAN; }
        let seg = &bars[n.saturating_sub(k)..];
        let hi = seg.iter().map(|b| b.high).fold(f64::MIN, f64::max);
        let lo = seg.iter().map(|b| b.low).fold(f64::MAX, f64::min);
        if lo > 0.0 { hi / lo - 1.0 } else { f64::NAN }
    };
    let limit_days = bars.iter().rev().take(20).filter(|b| b.change_pct >= 9.8).count() as f64;
    let age_days = match ctx.f10.as_ref().and_then(|x| x.profile.as_ref()).map(|p| p.listing_date.clone()) {
        Some(d) => match chrono::NaiveDate::parse_from_str(d.as_str(), "%Y-%m-%d") {
            Ok(dt) => (chrono::Local::now().date_naive() - dt).num_days() as f64,
            Err(_) => f64::NAN,
        },
        None => f64::NAN,
    };
    let extras: Vec<(&str, f64)> = vec![
        ("assets", f.assets),
        ("liabilities", f.liabilities),
        ("profit_ttm", f.profit_ttm),
        ("ocf_ttm", f.ocf_ttm),
        ("sales_growth242", f.sales_yoy),
        ("sales_ttm", f.revenue_ttm),
        ("float_shares", f.float_shares),
        ("total_shares", f.total_shares),
        ("peg", if f.pe > 0.0 && f.profit_yoy > 0.0 { f.pe / f.profit_yoy } else { f64::NAN }),
        ("pcf_positive", if f.pcf > 0.0 { 1.0 } else { 0.0 }),
        ("div_payout", f64::NAN),
        ("eps_ttm", f.eps),
        ("bvps", f.bvps),
        ("ocf_ps", if f.total_shares > 0.0 { f.ocf_ttm / f.total_shares } else { f64::NAN }),
        ("high_20", if n > 0 { bars[n.saturating_sub(20)..].iter().map(|b| b.high).fold(f64::MIN, f64::max) } else { f64::NAN }),
        ("low_20", if n > 0 { bars[n.saturating_sub(20)..].iter().map(|b| b.low).fold(f64::MAX, f64::min) } else { f64::NAN }),
        ("range_20", range(20)),
        ("range_40", range(40)),
        ("volume_5", last_n(5, &|b| b.volume)),
        ("volume_20", last_n(20, &|b| b.volume)),
        ("amount_5", last_n(5, &|b| b.amount)),
        ("limit_up_days_20", limit_days),
        ("is_main_board", if series.fundamentals.board == Board::Main { 1.0 } else { 0.0 }),
        ("age_days", age_days),
        ("st_flag", if series.fundamentals.st { 1.0 } else { 0.0 }),
    ];
    for (name, v) in extras {
        if let Some((_, cat, desc)) = catalog.iter().find(|(n, _, _)| n == name) {
            rows.push(FactorRow { name: name.to_string(), category: cat.to_string(), description: desc.to_string(), value: v, display: fmt_value(v, name) });
        }
    }
    let _ = close_arr;
    rows.truncate(65);
    rows
}

#[cfg(test)]
mod tests {
    use crate::fixtures::sample_stock_context;

    #[test]
    fn factor_lab_covers_catalog_with_real_inputs() {
        let ctx = sample_stock_context();
        let rows = super::compute_factors(&ctx);
        assert_eq!(rows.len(), 65);
        assert!(rows.iter().any(|r| r.name == "roe" && r.value > 0.0));
        assert!(rows.iter().any(|r| r.name == "bias20" && r.value.is_finite()));
    }
}
