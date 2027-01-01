//! 量化回测引擎（Vibe-Quant 体系移植）。
//!
//! - 41 条内置策略（跨截面因子排名 + 硬过滤，调仓日收盘选股、次日开盘成交）
//! - T+1、100 股整数手（科创板 200 起）、佣金（最低 5 元）、印花税、滑点、涨跌停限制
//! - 指标：总收益/年化/最大回撤/Sharpe/Sortino/Calmar/基准/费用/胜率/盈亏比
//! - 输出净值曲线、回撤、交易明细、月末收益、未成交记录与告警

use crate::domain::*;
use crate::indicators::factor_value;
use crate::util::mean;
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// 策略目录：41 条策略（对应 Vibe-Quant catalog.json）
// ---------------------------------------------------------------------------

fn s(
    id: &str,
    name: &str,
    category: &str,
    description: &str,
    rebalance_days: usize,
    hold_n: usize,
    ranks: Vec<(FactorField, bool)>,
    filters: Vec<FilterRule>,
) -> StrategySpec {
    StrategySpec {
        id: id.to_string(),
        name: name.to_string(),
        category: category.to_string(),
        description: description.to_string(),
        rebalance_days,
        hold_n,
        ranks,
        filters,
        timing: None,
        keep_buffer: 0,
    }
}

use FactorField as F;
use FilterRule as R;

/// 全部 41 条策略定义。规则透明可审计（asc=true 表示越小越好）。
pub fn strategy_catalog() -> Vec<StrategySpec> {
    vec![
        s("vq01", "小盘均线回归", "量价信号", "小市值 + 偏离均线回归（Bias20 越低越优先）", 10, 10,
          vec![(F::FloatCap, true), (F::Bias20, true)], vec![R::ExcludeSt, R::MaxFloatCap(8e9), R::ExcludeLoss]),
        s("vq02", "月度小市值", "小市值", "每月按流通市值最小排序持有", 20, 10,
          vec![(F::FloatCap, true)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq03", "月频红利低波", "红利策略", "高股息 + 低波动双因子", 20, 20,
          vec![(F::DivYield, false), (F::Vol20, true)], vec![R::ExcludeSt, R::MinDivYield(0.5)]),
        s("vq04", "小市值（每月）", "小市值", "每月等权持有最小市值组合", 20, 20,
          vec![(F::FloatCap, true)], vec![R::ExcludeSt]),
        s("vq05", "低波动（每月）", "低波与风控", "20 日年化波动最低的股票", 20, 20,
          vec![(F::Vol20, true)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq06", "价值EP+BP（每月）", "低估值", "EP(1/PE)+BP(1/PB) 双因子价值", 20, 20,
          vec![(F::Ep, false), (F::Bp, false)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq07", "红利+低波（每月）", "红利策略", "高股息池中选低波", 20, 20,
          vec![(F::DivYield, false), (F::Vol20, true)], vec![R::MinDivYield(1.0)]),
        s("vq08", "小市值+低股价（每周）", "多因子组合", "小市值与低绝对股价", 5, 10,
          vec![(F::FloatCap, true), (F::Close, true)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq09", "小市值+只要盈利（每周）", "小市值", "仅保留盈利的小市值公司", 5, 10,
          vec![(F::FloatCap, true)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq10", "低换手冷门股（每月）", "量价信号", "20 日平均换手率最低", 20, 30,
          vec![(F::Turn20, true)], vec![R::ExcludeSt, R::MinAmount20(2e7)]),
        s("vq11", "高股息（每月）", "红利策略", "股息率最高组合", 20, 30,
          vec![(F::DivYield, false)], vec![R::ExcludeSt, R::MinDivYield(1.0)]),
        s("vq12", "百亿流通市值里的低估值股", "低估值", "百亿以上流通市值中 EP/BP 最优", 20, 20,
          vec![(F::Ep, false), (F::Bp, false)], vec![R::MinFloatCap(1e10), R::ExcludeLoss]),
        s("vq13", "十股高息组合", "红利策略", "集中持有股息率前 10", 20, 10,
          vec![(F::DivYield, false)], vec![R::MinDivYield(1.5)]),
        s("vq14", "低市盈率与低市净率", "低估值", "低 PE + 低 PB", 20, 20,
          vec![(F::Pe, true), (F::Pb, true)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq15", "高股息池里的小市值", "小市值", "股息率前池中选最小市值", 20, 10,
          vec![(F::FloatCap, true)], vec![R::MinDivYield(2.0), R::ExcludeSt]),
        s("vq16", "创业板小市值月轮动", "小市值", "仅创业板小市值", 20, 10,
          vec![(F::FloatCap, true)], vec![R::BoardGemOnly, R::ExcludeLoss]),
        s("vq17", "小市值与低换手双排名", "多因子组合", "小市值 + 低换手", 20, 15,
          vec![(F::FloatCap, true), (F::Turn20, true)], vec![R::ExcludeSt]),
        s("vq18", "有现金流的分红小盘股", "小市值", "分红、经营现金流为正、营收利润增长的小盘", 20, 15,
          vec![(F::FloatCap, true)],
          vec![R::MinClose(4.0), R::MinOcfMargin(0.0), R::MinSalesYoy(0.0), R::MinProfitYoy(0.0), R::MinDivYield(0.1)]),
        s("vq19", "盈利增长与高息五十股", "红利策略", "高股息 + 利润增长", 20, 20,
          vec![(F::DivYield, false), (F::ProfitYoy, false)], vec![R::MinDivYield(1.0), R::MinProfitYoy(10.0)]),
        s("vq20", "微盘盈利增长双排名", "质量成长", "微盘 + 利润增速", 20, 15,
          vec![(F::FloatCap, true), (F::ProfitYoy, false)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq21", "单季营收与利润双增长", "质量成长", "单季营收/利润同比双增", 20, 20,
          vec![(F::QProfitYoy, false), (F::QSalesYoy, false)], vec![R::MinQSalesYoy(0.0), R::MinQProfitYoy(0.0)]),
        s("vq22", "正盈利低市净率组合", "低估值", "盈利且 PB 最低", 20, 20,
          vec![(F::Pb, true)], vec![R::ExcludeLoss, R::MaxPb(3.5)]),
        s("vq23", "红利池中的低波百股", "低波与风控", "高股息池中选低波动", 20, 30,
          vec![(F::Vol20, true)], vec![R::MinDivYield(1.0)]),
        s("vq24", "每日等权微盘四百股", "小市值", "每日等权持有微盘（演示集按可交易数量截断）", 1, 30,
          vec![(F::FloatCap, true)], vec![R::ExcludeSt]),
        s("vq25", "极小市值百股月轮动", "小市值", "极小市值 25 只月度轮动", 20, 25,
          vec![(F::FloatCap, true)], vec![R::ExcludeSt]),
        s("vq26", "小微盘三百股等权组合", "小市值", "小微盘等权", 20, 30,
          vec![(F::FloatCap, true)], vec![R::ExcludeSt]),
        s("vq27", "主板小盘低价缩量组合", "多因子组合", "主板 + 小盘 + 低价 + 低换手", 20, 15,
          vec![(F::FloatCap, true), (F::Close, true), (F::Turn20, true)], vec![R::BoardMainOnly, R::MaxTurn20(3.0)]),
        s("vq28", "六十日量价背离", "量价信号", "量价相关性最低（背离）", 20, 15,
          vec![(F::PvCorr60, true)], vec![R::MinAmount20(5e7), R::ExcludeSt]),
        s("vq29", "低波高活跃二十股", "低波与风控", "低波动 + 高换手", 20, 20,
          vec![(F::Vol20, true), (F::Turn20, false)], vec![R::ExcludeSt]),
        s("vq30", "营收与利润双增三成的小盘股", "小市值", "营收/利润同比 ≥30% 的小盘", 20, 10,
          vec![(F::FloatCap, true)], vec![R::MinSalesYoy(30.0), R::MinProfitYoy(30.0), R::ExcludeSt]),
        s("vq31", "同行低市销率与营收成长", "低估值", "低 PS + 营收增速", 20, 20,
          vec![(F::Ps, true), (F::SalesYoy, false)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq32", "现金收益率三十股", "低估值", "1/PCF 最高", 20, 30,
          vec![(F::CashYield, false)], vec![R::ExcludeSt, R::MinOcfMargin(0.0)]),
        s("vq33", "全市场低市销率组合", "低估值", "全市场 PS 最低", 20, 30,
          vec![(F::Ps, true)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq34", "低负债三十股", "低波与风控", "资产负债率最低", 20, 30,
          vec![(F::Leverage, true)], vec![R::MaxLeverage(0.55), R::ExcludeSt]),
        s("vq35", "规模、估值、盈利与波动四因子", "多因子组合", "规模+EP+ROE+低波", 20, 20,
          vec![(F::Cap, false), (F::Ep, false), (F::Roe, false), (F::Vol20, true)],
          vec![R::MinFloatCap(2e9), R::MinTurn20(0.5)]),
        s("vq36", "收盘价与换手率背离", "量价信号", "价量换手相关性最低", 20, 15,
          vec![(F::TurnCorr20, true)], vec![R::ExcludeSt, R::MinAmount20(3e7)]),
        s("vq37", "小盘价值与区间反转", "多因子组合", "小盘 + 高 BP + 60 日超跌", 20, 15,
          vec![(F::FloatCap, true), (F::Bp, false), (F::Bias60, true)], vec![R::ExcludeSt, R::ExcludeLoss]),
        s("vq38", "换手率稳定八股组合", "低波与风控", "20 日换手率标准差最小", 20, 8,
          vec![(F::TurnStd20, true)], vec![R::MaxTurnStd20(2.5), R::ExcludeSt]),
        s("vq39", "双增长与净利率五股轮动", "质量成长", "单季双增 + 高净利率", 20, 5,
          vec![(F::NetMargin, false)], vec![R::MinQSalesYoy(0.0), R::MinQProfitYoy(0.0)]),
        s("vq40", "利润跳升与经营现金流", "质量成长", "利润增长 >1000% 且经营现金流增长 >10%", 20, 10,
          vec![(F::FloatCap, true)], vec![R::MinProfitGrowth242(1000.0), R::MinOcfGrowth242(10.0)]),
        s("vq41", "盈利、成长与低杠杆十五股", "质量成长", "ROE + 利润增速 + 低杠杆", 20, 15,
          vec![(F::Roe, false), (F::ProfitYoy, false), (F::Leverage, true)], vec![R::ExcludeSt, R::ExcludeLoss]),
    ]
}

pub fn strategy_by_id(id: &str) -> StrategySpec {
    let catalog = strategy_catalog();
    catalog
        .iter()
        .find(|s| s.id.eq_ignore_ascii_case(id))
        .cloned()
        .unwrap_or_else(|| catalog[0].clone())
}

fn pass_filter(series: &StockSeries, idx: usize, rule: &FilterRule) -> bool {
    let f_owned = crate::indicators::fundamentals_asof(series, idx);
    let f = &f_owned;
    let v = |field: FactorField| factor_value(series, idx, field);
    match rule {
        R::ExcludeSt => !f.st,
        R::ExcludeLoss => f.profit_ttm > 0.0,
        R::PositiveOcf => f.ocf_ttm > 0.0,
        R::MinPrice(x) => v(F::Close) >= *x,
        R::MaxPrice(x) => v(F::Close) <= *x,
        R::MinCap(x) => v(F::Cap) >= *x,
        R::MaxCap(x) => v(F::Cap) <= *x,
        R::MinFloatCap(x) => f.float_cap >= *x,
        R::MaxFloatCap(x) => f.float_cap <= *x,
        R::MinDivYield(x) => f.div_yield >= *x,
        R::MinOcfMargin(x) => f.ocf_margin >= *x,
        R::MinSalesYoy(x) => f.sales_yoy >= *x,
        R::MinProfitYoy(x) => f.profit_yoy >= *x,
        R::MinQSalesYoy(x) => f.q_sales_yoy >= *x,
        R::MinQProfitYoy(x) => f.q_profit_yoy >= *x,
        R::MinProfitGrowth242(x) => f.profit_growth242 >= *x,
        R::MinOcfGrowth242(x) => f.ocf_growth242 >= *x,
        R::MinRoe(x) => f.roe >= *x,
        R::MaxPe(x) => f.pe > 0.0 && f.pe <= *x,
        R::MaxPb(x) => f.pb > 0.0 && f.pb <= *x,
        R::MaxLeverage(x) => f.assets > 0.0 && f.liabilities / f.assets <= *x,
        R::MinTurn20(x) => v(F::Turn20) >= *x,
        R::MaxTurn20(x) => v(F::Turn20) <= *x,
        R::MinAmount20(x) => v(F::Amount20) >= *x,
        R::MaxTurnStd20(x) => v(F::TurnStd20) <= *x,
        R::MinClose(x) => v(F::Close) >= *x,
        R::BoardMainOnly => f.board == Board::Main,
        R::BoardGemOnly => f.board == Board::Gem,
        R::ExcludeGemStar => !matches!(f.board, Board::Gem | Board::Star),
    }
}

fn rank_percentile(values: &[f64], v: f64, asc: bool) -> f64 {
    let valid: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
    if valid.is_empty() || !v.is_finite() {
        return 0.0;
    }
    let less = valid.iter().filter(|x| **x < v).count() as f64;
    let equal = valid.iter().filter(|x| **x == v).count() as f64;
    let rank = (less + equal * 0.5) / valid.len() as f64;
    if asc { 1.0 - rank } else { rank }
}

// ---------------------------------------------------------------------------
// 回测引擎
// ---------------------------------------------------------------------------

#[derive(Clone, Default)]
struct Position {
    qty: f64,
    avg_cost: f64,
    name: String,
}

pub fn run_backtest(dataset: &Dataset, config: &BacktestConfig) -> BacktestReport {
    let strategy = strategy_by_id(&config.strategy_id);
    let mut report = BacktestReport {
        strategy_id: strategy.id.clone(),
        strategy_name: strategy.name.clone(),
        dataset_name: dataset.name.clone(),
        source: dataset.source.clone(),
        initial_cash: config.initial_cash,
        ..Default::default()
    };
    let mut calendar = if !dataset.calendar.is_empty() {
        dataset.calendar.clone()
    } else {
        dataset.series.iter().map(|s| s.bars.len()).max().map(|_| dataset.series[0].bars.iter().map(|b| b.date.clone()).collect()).unwrap_or_default()
    };
    calendar.sort();
    calendar.dedup();
    report.validation = crate::calendar::validate(dataset, None);
    if report.validation.duplicate_bars > 0 || report.validation.unsorted_bars > 0 || report.validation.non_trading_bars > 0 {
        report.warnings.push(format!(
            "交易日历校验异常：重复K线 {}、乱序 {}、非交易日 {}",
            report.validation.duplicate_bars, report.validation.unsorted_bars, report.validation.non_trading_bars
        ));
    }
    if calendar.len() < 40 || dataset.series.is_empty() {
        report.warnings.push("数据集过短，无法回测".into());
        report.warnings.push("至少需要 40 个交易日与 1 只股票".into());
        return report;
    }
    // date -> index for each series
    let mut index_maps: Vec<HashMap<String, usize>> = Vec::with_capacity(dataset.series.len());
    for series in &dataset.series {
        let mut m = HashMap::new();
        for (i, b) in series.bars.iter().enumerate() {
            m.insert(b.date.clone(), i);
        }
        index_maps.push(m);
    }
    let bar_of = |si: usize, date: &str| -> Option<&Bar> {
        index_maps[si].get(date).and_then(|i| dataset.series[si].bars.get(*i))
    };
    let min_history = 60usize.min(calendar.len().saturating_sub(20)).max(20);
    let rebalance = strategy.rebalance_days.max(1);
    let mut cash = config.initial_cash;
    let mut positions: HashMap<String, Position> = HashMap::new();
    let mut fees_total = 0.0;
    let mut trades: Vec<SimTrade> = Vec::new();
    let mut unfilled: Vec<String> = Vec::new();
    let mut curve: Vec<EquityPoint> = Vec::new();
    let mut pending_orders: Option<Vec<String>> = None;
    let mut peak = config.initial_cash;
    let mut last_rebalance_idx: Option<usize> = None;
    let mut round_trips: Vec<f64> = Vec::new();
    let benchmark = equal_weight_benchmark(dataset, &calendar);
    let _ = &mut report.start;
    report.start = calendar.first().cloned().unwrap_or_default();
    report.end = calendar.last().cloned().unwrap_or_default();

    for (t, date) in calendar.iter().enumerate() {
        // 1) 执行昨日收盘生成的调仓指令（次日开盘，T+1）
        if let Some(targets) = pending_orders.take() {
            let prices: HashMap<String, f64> = dataset
                .series
                .iter()
                .enumerate()
                .filter_map(|(si, s)| bar_of(si, date).map(|b| (s.symbol.clone(), b.open)))
                .collect();
            let _total_equity: f64 = cash
                + positions
                    .iter()
                    .filter_map(|(sym, p)| prices.get(sym).map(|px| *px * p.qty))
                    .sum::<f64>();
            // 卖出不在目标中的持仓
            let sells: Vec<String> = positions
                .keys()
                .filter(|sym| !targets.contains(sym))
                .cloned()
                .collect();
            for sym in sells {
                let Some(pos) = positions.get(&sym).cloned() else { continue };
                let Some(px) = prices.get(&sym).copied() else { continue };
                let prev = dataset.series.iter().find(|s| s.symbol == sym).and_then(|s| {
                    index_maps.iter().enumerate().find(|(i, m)| m.contains_key(date) && dataset.series[*i].symbol == sym).and_then(|(_, m)| {
                        m.get(date).and_then(|i| if *i > 0 { s.bars.get(*i - 1) } else { None })
                    })
                });
                let exec_price = px * (1.0 - config.slippage);
                if let Some(pb) = prev {
                    let lp = crate::util::limit_pct(&sym, &pos.name, Board::from_symbol(&sym));
                    if exec_price <= pb.close * (1.0 - lp) * 1.001 && px <= pb.close * (1.0 - lp) * 1.001 {
                        unfilled.push(format!("{date} {sym} 跌停无法卖出"));
                        continue;
                    }
                }
                let amount = exec_price * pos.qty;
                let fee = (amount * config.commission_rate).max(config.min_commission) + amount * config.stamp_tax;
                cash += amount - fee;
                fees_total += fee;
                let pnl = (exec_price - pos.avg_cost) * pos.qty - fee;
                round_trips.push(pnl);
                trades.push(SimTrade {
                    date: date.clone(),
                    symbol: sym.clone(),
                    name: pos.name.clone(),
                    side: "卖出".into(),
                    price: exec_price,
                    qty: pos.qty,
                    amount,
                    fee,
                    reason: "调仓换出".into(),
                    pnl: Some(pnl),
                });
                positions.remove(&sym);
            }
            // 买入目标（等权）
            let n = targets.len().max(1) as f64;
            let current_equity: f64 = cash
                + positions
                    .iter()
                    .filter_map(|(sym, p)| prices.get(sym).map(|px| *px * p.qty))
                    .sum::<f64>();
            let target_value = current_equity / n;
            for sym in &targets {
                if positions.contains_key(sym) {
                    continue;
                }
                let Some(px) = prices.get(sym).copied() else {
                    unfilled.push(format!("{date} {sym} 无开盘价"));
                    continue;
                };
                let series = dataset.series.iter().find(|s| s.symbol == *sym);
                let name = series.map(|s| s.name.clone()).unwrap_or_else(|| sym.clone());
                let board = Board::from_symbol(sym);
                let prev = series.and_then(|s| {
                    index_maps.iter().enumerate().find(|(i, m)| m.contains_key(date) && dataset.series[*i].symbol == *sym).and_then(|(_, m)| {
                        m.get(date).and_then(|i| if *i > 0 { s.bars.get(*i - 1) } else { None })
                    })
                });
                let exec_price = px * (1.0 + config.slippage);
                if let Some(pb) = prev {
                    let lp = crate::util::limit_pct(sym, &name, board);
                    if px >= pb.close * (1.0 + lp) * 0.999 {
                        unfilled.push(format!("{date} {sym} 涨停无法买入"));
                        continue;
                    }
                }
                let lot = board.lot_size() as f64;
                let budget = target_value.min(cash);
                let qty_raw = budget / (exec_price * (1.0 + config.commission_rate));
                let qty = (qty_raw / lot).floor() * lot;
                if qty <= 0.0 {
                    unfilled.push(format!("{date} {sym} 资金不足一手"));
                    continue;
                }
                let amount = exec_price * qty;
                let fee = (amount * config.commission_rate).max(config.min_commission);
                if amount + fee > cash {
                    continue;
                }
                cash -= amount + fee;
                fees_total += fee;
                trades.push(SimTrade {
                    date: date.clone(),
                    symbol: sym.clone(),
                    name: name.clone(),
                    side: "买入".into(),
                    price: exec_price,
                    qty,
                    amount,
                    fee,
                    reason: "调仓换入".into(),
                    pnl: None,
                });
                positions.insert(sym.clone(), Position { qty, avg_cost: (amount + fee) / qty, name });
            }
        }
        // 2) 收盘估值
        let value: f64 = cash
            + positions
                .iter()
                .filter_map(|(sym, p)| {
                    dataset
                        .series
                        .iter()
                        .enumerate()
                        .find(|(_, s)| s.symbol == *sym)
                        .and_then(|(si, _)| bar_of(si, date).map(|b| b.close * p.qty))
                })
                .sum::<f64>();
        peak = peak.max(value);
        let dd = if peak > 0.0 { value / peak - 1.0 } else { 0.0 };
        let bench = benchmark.get(t).copied().unwrap_or(1.0);
        curve.push(EquityPoint { date: date.clone(), nav: value, benchmark: config.initial_cash * bench, drawdown: dd });

        // 3) 调仓日：用截至今日收盘数据选股，次日开盘执行
        let can_select = t + 1 >= min_history && t + 1 < calendar.len();
        let due = can_select
            && (last_rebalance_idx.is_none() || t - last_rebalance_idx.unwrap_or(t) >= rebalance);
        if due {
            let targets = select_targets(dataset, &index_maps, date, &strategy);
            last_rebalance_idx = Some(t);
            if !targets.is_empty() {
                pending_orders = Some(targets);
            }
        }
    }
    // 最终持仓
    let last_date = calendar.last().cloned().unwrap_or_default();
    let mut positions_out = Vec::new();
    for (sym, pos) in &positions {
        let px = dataset
            .series
            .iter()
            .enumerate()
            .find(|(_, s)| s.symbol == *sym)
            .and_then(|(si, _)| bar_of(si, &last_date).map(|b| b.close))
            .unwrap_or(0.0);
        positions_out.push((sym.clone(), pos.name.clone(), pos.qty, px * pos.qty));
    }
    let final_value = curve.last().map(|c| c.nav).unwrap_or(config.initial_cash);

    // 指标
    let mut daily_returns: Vec<f64> = Vec::new();
    for i in 1..curve.len() {
        if curve[i - 1].nav > 0.0 {
            daily_returns.push(curve[i].nav / curve[i - 1].nav - 1.0);
        }
    }
    let total_return = if config.initial_cash > 0.0 { final_value / config.initial_cash - 1.0 } else { 0.0 };
    let days = curve.len().max(1) as f64;
    let annual_return = if days > 1.0 && 1.0 + total_return > 0.0 {
        (1.0 + total_return).powf(252.0 / days) - 1.0
    } else {
        0.0
    };
    let max_drawdown = curve.iter().map(|c| c.drawdown).fold(0.0_f64, f64::min);
    let avg_ret = mean(&daily_returns);
    let vol = crate::util::stdev(&daily_returns);
    let sharpe = if vol > 1e-12 { avg_ret / vol * 252.0_f64.sqrt() } else { 0.0 };
    let downside: Vec<f64> = daily_returns.iter().map(|r| r.min(0.0)).collect();
    let dvol = (downside.iter().map(|x| x * x).sum::<f64>() / downside.len().max(1) as f64).sqrt();
    let sortino = if dvol > 1e-12 { avg_ret / dvol * 252.0_f64.sqrt() } else { 0.0 };
    let calmar = if max_drawdown.abs() > 1e-9 { annual_return / max_drawdown.abs() } else { 0.0 };
    let wins: Vec<f64> = round_trips.iter().copied().filter(|x| *x > 0.0).collect();
    let losses: Vec<f64> = round_trips.iter().copied().filter(|x| *x <= 0.0).collect();
    let win_rate = if round_trips.is_empty() { 0.0 } else { wins.len() as f64 / round_trips.len() as f64 * 100.0 };
    let gain_sum: f64 = wins.iter().sum();
    let loss_sum: f64 = losses.iter().sum::<f64>().abs();
    let profit_factor = if loss_sum > 1e-9 { gain_sum / loss_sum } else if gain_sum > 0.0 { 99.0 } else { 0.0 };
    let avg_win = if wins.is_empty() { 0.0 } else { mean(&wins) };
    let avg_loss = if losses.is_empty() { 0.0 } else { mean(&losses) };
    let benchmark_return = curve.last().and_then(|c| if config.initial_cash > 0.0 { Some(c.benchmark / config.initial_cash - 1.0) } else { None }).unwrap_or(0.0);
    let worst_day = daily_returns.iter().copied().fold(0.0_f64, f64::min);
    let best_day = daily_returns.iter().copied().fold(0.0_f64, f64::max);

    // 月末收益
    let mut monthly: Vec<(String, f64)> = Vec::new();
    let mut last_month = String::new();
    let mut month_start_nav = config.initial_cash;
    let mut month_end_nav = config.initial_cash;
    for point in &curve {
        let month: String = point.date.chars().take(7).collect();
        if month != last_month {
            if !last_month.is_empty() && month_start_nav > 0.0 {
                monthly.push((last_month.clone(), (month_end_nav / month_start_nav - 1.0) * 100.0));
            }
            last_month = month;
            month_start_nav = month_end_nav;
        }
        month_end_nav = point.nav;
    }
    if !last_month.is_empty() && month_start_nav > 0.0 {
        monthly.push((last_month, (month_end_nav / month_start_nav - 1.0) * 100.0));
    }

    let buy_count = trades.iter().filter(|t| t.side == "买入").count();
    let sell_count = trades.iter().filter(|t| t.side == "卖出").count();
    let mut warnings = vec![
        "调仓日收盘选股、次日开盘成交；T+1 与涨跌停限制生效".to_string(),
        "费用：佣金万三（最低 5 元）+ 印花税万五（卖出）+ 滑点万五".to_string(),
        "基准为股票池等权持有；不含分红与拆股调整".to_string(),
    ];
    if trades.len() < 2 || sell_count == 0 || round_trips.len() < 3 {
        warnings.push(format!(
            "样本不足：区间内仅 {} 笔记录（买 {} / 卖 {}，已平仓 {} 笔）。年化、Sharpe、Sortino、Calmar 与胜率仅供参考；建议扩大股票池或拉长回测区间。",
            trades.len(), buy_count, sell_count, round_trips.len()
        ));
    }
    report.metrics = BacktestMetrics {
        total_return,
        annual_return,
        max_drawdown,
        sharpe,
        sortino,
        calmar,
        benchmark_return,
        fees: fees_total,
        trade_count: trades.len(),
        win_rate,
        profit_factor,
        avg_win,
        avg_loss,
        worst_day,
        best_day,
    };
    report.final_value = final_value;
    report.metrics.fees = fees_total;
    report.curve = curve;
    report.trades = trades;
    report.positions = positions_out;
    report.unfilled = unfilled;
    report.monthly = monthly;
    report.warnings = warnings;
    report
}

/// 扩展窗口 Walk-forward / 分段样本外检验。
/// 固定参数策略在前缀数据上重跑，只统计每个 OOS 窗口的收益、回撤与交易笔数。
pub fn walk_forward(dataset: &Dataset, config: &BacktestConfig, windows: usize) -> WalkForwardReport {
    let strategy = strategy_by_id(&config.strategy_id);
    let mut rep = WalkForwardReport {
        strategy_id: strategy.id.clone(),
        strategy_name: strategy.name.clone(),
        ..Default::default()
    };
    let mut cal = dataset.calendar.clone();
    cal.sort();
    cal.dedup();
    let n = cal.len();
    let folds = windows.clamp(2, 6);
    let warmup = 60usize.min(n.saturating_sub(20)).max(40);
    if n < warmup + folds * 5 {
        rep.note = format!("交易日不足（{} 日），至少需要 {} 日才能做 {} 折 Walk-forward", n, warmup + folds * 5, folds);
        return rep;
    }
    let span = (n - warmup) / folds;
    rep.windows = folds;
    let mut oos_nav = 1.0;
    let mut bench_nav = 1.0;
    for i in 0..folds {
        let start_idx = warmup + i * span;
        let end_idx = if i == folds - 1 { n - 1 } else { warmup + (i + 1) * span - 1 };
        let sliced = crate::calendar::slice_dataset(dataset, &cal[end_idx]);
        let fold_cfg = BacktestConfig { strategy_id: strategy.id.clone(), ..config.clone() };
        let result = run_backtest(&sliced, &fold_cfg);
        let nav_at = |date: &str| -> Option<f64> { result.curve.iter().find(|p| p.date == date).map(|p| p.nav) };
        let start_nav = if start_idx == 0 { result.initial_cash } else { nav_at(&cal[start_idx - 1]).unwrap_or(result.initial_cash) };
        let end_nav = nav_at(&cal[end_idx]).unwrap_or(start_nav);
        let start_bench = if start_idx == 0 { result.initial_cash } else { result.curve.iter().find(|p| p.date == cal[start_idx - 1]).map(|p| p.benchmark).unwrap_or(result.initial_cash) };
        let end_bench = result.curve.iter().find(|p| p.date == cal[end_idx]).map(|p| p.benchmark).unwrap_or(start_bench);
        let ret = if start_nav > 0.0 { end_nav / start_nav - 1.0 } else { 0.0 };
        let bench = if start_bench > 0.0 { end_bench / start_bench - 1.0 } else { 0.0 };
        let mut peak = 1.0_f64;
        let mut dd = 0.0_f64;
        for p in result.curve.iter().filter(|p| p.date.as_str() >= cal[start_idx].as_str() && p.date.as_str() <= cal[end_idx].as_str()) {
            let rel = if start_nav > 0.0 { p.nav / start_nav } else { 1.0 };
            peak = peak.max(rel);
            dd = dd.min(rel / peak - 1.0);
        }
        let trades = result.trades.iter().filter(|t| t.date.as_str() >= cal[start_idx].as_str() && t.date.as_str() <= cal[end_idx].as_str()).count();
        oos_nav *= 1.0 + ret;
        bench_nav *= 1.0 + bench;
        rep.folds.push(WalkForwardFold {
            index: i + 1,
            test_start: cal[start_idx].clone(),
            test_end: cal[end_idx].clone(),
            return_pct: ret * 100.0,
            benchmark_pct: bench * 100.0,
            excess_pct: (ret - bench) * 100.0,
            max_drawdown_pct: dd * 100.0,
            trades,
        });
    }
    rep.oos_return_pct = (oos_nav - 1.0) * 100.0;
    rep.oos_benchmark_pct = (bench_nav - 1.0) * 100.0;
    rep.oos_excess_pct = rep.oos_return_pct - rep.oos_benchmark_pct;
    rep.positive_folds = rep.folds.iter().filter(|f| f.return_pct > 0.0).count();
    rep.worst_fold_pct = rep.folds.iter().map(|f| f.return_pct).fold(0.0_f64, f64::min);
    rep.note = "固定参数策略在前缀数据上扩展窗口重跑，仅统计各折 OOS 区间收益/回撤/交易；不含参数拟合与前视信息。".into();
    rep
}

fn select_targets(
    dataset: &Dataset,
    index_maps: &[HashMap<String, usize>],
    date: &str,
    strategy: &StrategySpec,
) -> Vec<String> {
    let mut candidates: Vec<(usize, Vec<f64>)> = Vec::new();
    for (si, series) in dataset.series.iter().enumerate() {
        let Some(&idx) = index_maps[si].get(date) else { continue };
        if idx + 1 < 30 {
            continue;
        }
        if series.bars[idx].volume <= 0.0 {
            continue;
        }
        if !strategy.filters.iter().all(|r| pass_filter(series, idx, r)) {
            continue;
        }
        let vals: Vec<f64> = strategy.ranks.iter().map(|(f, _)| factor_value(series, idx, *f)).collect();
        // 因子缺失即剔除该标的（fail-closed），禁止用 0 填充参与横截面排名。
        if vals.iter().any(|v| !v.is_finite()) {
            continue;
        }
        candidates.push((si, vals));
    }
    if candidates.is_empty() {
        return Vec::new();
    }
    // 逐因子跨截面百分位，等权合成。
    let mut scores: Vec<f64> = vec![0.0; candidates.len()];
    for (fi, (_field, asc)) in strategy.ranks.iter().enumerate() {
        let col: Vec<f64> = candidates.iter().map(|(_, vals)| vals[fi]).collect();
        for (ci, (_, vals)) in candidates.iter().enumerate() {
            scores[ci] += rank_percentile(&col, vals[fi], *asc);
        }
    }
    let nf = strategy.ranks.len().max(1) as f64;
    let mut order: Vec<(usize, f64)> = scores.iter().enumerate().map(|(i, s)| (i, s / nf)).collect();
    order.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    order
        .into_iter()
        .take(strategy.hold_n.max(1))
        .map(|(i, _)| dataset.series[candidates[i].0].symbol.clone())
        .collect()
}

fn equal_weight_benchmark(dataset: &Dataset, calendar: &[String]) -> Vec<f64> {
    let mut out = Vec::with_capacity(calendar.len());
    let mut firsts: Vec<Option<f64>> = vec![None; dataset.series.len()];
    let mut lasts: Vec<f64> = vec![1.0; dataset.series.len()];
    for date in calendar {
        let mut sum = 0.0;
        let mut cnt = 0;
        for (si, series) in dataset.series.iter().enumerate() {
            if let Some(bar) = series.bars.iter().find(|b| b.date == *date) {
                let first = *firsts[si].get_or_insert(bar.close);
                if first > 0.0 {
                    lasts[si] = bar.close / first;
                }
                sum += lasts[si];
                cnt += 1;
            }
        }
        out.push(if cnt > 0 { sum / cnt as f64 } else { out.last().copied().unwrap_or(1.0) });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::demo_dataset;

    #[test]
    fn catalog_has_41_strategies_with_unique_ids() {
        let catalog = strategy_catalog();
        assert_eq!(catalog.len(), 41);
        let mut ids: Vec<&str> = catalog.iter().map(|s| s.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 41);
        for st in &catalog {
            assert!(st.hold_n > 0 && st.rebalance_days > 0);
            assert!(!st.ranks.is_empty());
        }
    }

    #[test]
    fn demo_backtest_produces_consistent_report() {
        let ds = demo_dataset();
        for id in ["vq01", "vq03", "vq14", "vq21", "vq35"] {
            let cfg = BacktestConfig { strategy_id: id.into(), ..Default::default() };
            let rep = run_backtest(&ds, &cfg);
            assert_eq!(rep.strategy_id, id);
            assert!(!rep.curve.is_empty());
            assert!(rep.final_value > 0.0);
            assert!(rep.metrics.max_drawdown <= 0.0);
            assert_eq!(rep.curve.first().unwrap().nav, cfg.initial_cash);
            assert!(rep.metrics.total_return.is_finite());
            assert!(!rep.warnings.is_empty());
            for p in rep.curve.windows(2) {
                assert!(p[1].nav > 0.0);
            }
        }
    }

    #[test]
    fn most_strategies_trade_on_demo_universe() {
        let ds = demo_dataset();
        let mut active = 0;
        for st in strategy_catalog() {
            let cfg = BacktestConfig { strategy_id: st.id.clone(), ..Default::default() };
            let rep = run_backtest(&ds, &cfg);
            if rep.metrics.trade_count > 0 {
                active += 1;
            }
        }
        assert!(active >= 34, "only {active}/41 strategies traded on demo dataset");
    }

    #[test]
    fn rebalance_rotates_and_sells() {
        let ds = demo_dataset();
        for st in strategy_catalog() {
            let rep = run_backtest(&ds, &BacktestConfig { strategy_id: st.id.clone(), ..Default::default() });
            let buys = rep.trades.iter().filter(|t| t.side == "买入").count();
            let sells = rep.trades.iter().filter(|t| t.side == "卖出").count();
            if buys >= 2 && sells >= 1 {
                return;
            }
        }
        panic!("expected at least one strategy to rotate positions and emit sells on demo dataset");
    }

    #[test]
    fn walk_forward_produces_finite_oos_folds() {
        let ds = demo_dataset();
        let rep = walk_forward(&ds, &BacktestConfig { strategy_id: "vq01".into(), ..Default::default() }, 4);
        assert_eq!(rep.folds.len(), 4);
        assert_eq!(rep.windows, 4);
        assert!(rep.oos_return_pct.is_finite());
        assert!(rep.folds.iter().all(|f| f.test_start.as_str() < f.test_end.as_str()));
        assert!(rep.positive_folds <= 4);
    }

    #[test]
    fn unknown_strategy_falls_back_to_first() {
        let ds = demo_dataset();
        let rep = run_backtest(&ds, &BacktestConfig { strategy_id: "nope".into(), ..Default::default() });
        assert_eq!(rep.strategy_id, "vq01");
    }
}
