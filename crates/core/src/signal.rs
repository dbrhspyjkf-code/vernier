//! go-stock 风格 19 路买卖点信号（5 组，可配置阈值）。
//!
//! 组 0：超卖反转；组 1：趋势/动量；组 2：量能与资金；组 3：突破与多周期；组 4：SMI。
//! 买入窗口 4 根、卖出窗口 2 根，阈值：敏感 5/5、标准 8/8、严格 9/9（19 路）。
//! `minGroups = 2` 才视为有效信号。

use crate::domain::{Bar, SignalRoute, SignalSummary};
use crate::indicators::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Sensitivity {
    Sensitive,
    #[default]
    Standard,
    Strict,
}

impl Sensitivity {
    pub fn label(self) -> &'static str {
        match self {
            Sensitivity::Sensitive => "敏感",
            Sensitivity::Standard => "标准",
            Sensitivity::Strict => "严格",
        }
    }

    /// (买入阈值, 卖出阈值)；19 路信号体系。
    pub fn thresholds(self) -> (u32, u32) {
        match self {
            Sensitivity::Sensitive => (5, 5),
            Sensitivity::Standard => (8, 8),
            Sensitivity::Strict => (9, 9),
        }
    }
}

const BUY_NAMES: [&str; 19] = [
    "RSI↑30",
    "KDJ低位金叉",
    "CCI↑-100",
    "BIAS超卖回升",
    "看涨K线形态",
    "MACD金叉",
    "TEMA斜率转正",
    "TRIX斜率转正",
    "ADX转强",
    "收复VWAP",
    "放量>1.5×5日均量",
    "MFI↑20",
    "CMF转正",
    "获利盘回升",
    "突破20期高",
    "Supertrend翻多",
    "上穿BBI",
    "多周期共振",
    "SMI底部转强",
];
const SELL_NAMES: [&str; 19] = [
    "RSI↓70",
    "KDJ高位死叉",
    "CCI↓+100",
    "BIAS超买回落",
    "看跌K线形态",
    "MACD死叉",
    "TEMA斜率转负",
    "TRIX斜率转负",
    "ADX转弱",
    "跌破VWAP",
    "放量下跌",
    "MFI↓80",
    "CMF转负",
    "获利盘回落",
    "跌破20期低",
    "Supertrend翻空",
    "下穿BBI",
    "多周期转空",
    "SMI顶部转弱",
];
const GROUPS: [u8; 19] = [
    0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 4,
];

struct Series {
    rsi6: Vec<f64>,
    k: Vec<f64>,
    d: Vec<f64>,
    cci: Vec<f64>,
    bias5: Vec<f64>,
    macd_dif: Vec<f64>,
    macd_dea: Vec<f64>,
    tema: Vec<f64>,
    trix: Vec<f64>,
    adx: Vec<f64>,
    pdi: Vec<f64>,
    mdi: Vec<f64>,
    vwap: Vec<f64>,
    mfi: Vec<f64>,
    cmf: Vec<f64>,
    st_up: Vec<bool>,
    bbi: Vec<f64>,
    smi: Vec<f64>,
    ma5: Vec<f64>,
    ma10: Vec<f64>,
    ma20: Vec<f64>,
    vol5: Vec<f64>,
}

fn build_series(bars: &[Bar]) -> Series {
    let closes: Vec<f64> = bars.iter().map(|b| b.close).collect();
    let vol: Vec<f64> = bars.iter().map(|b| b.volume).collect();
    let (k, d, _) = kdj(bars, 9);
    let (dif, dea, _) = macd(&closes);
    let (adx, pdi, mdi) = adx(bars, 14);
    let (_st, st_up) = supertrend(bars, 10, 3.0);
    Series {
        rsi6: rsi(&closes, 6),
        k,
        d,
        cci: cci(bars, 14),
        bias5: bias(&closes, 5).iter().map(|x| x * 100.0).collect(),
        macd_dif: dif,
        macd_dea: dea,
        tema: tema(&closes, 10),
        trix: trix(&closes, 12),
        adx,
        pdi,
        mdi,
        vwap: rolling_vwap(bars, 20),
        mfi: mfi(bars, 14),
        cmf: cmf(bars, 20),
        st_up,
        bbi: bbi(&closes),
        smi: smi(bars, 14, 3),
        ma5: sma(&closes, 5),
        ma10: sma(&closes, 10),
        ma20: sma(&closes, 20),
        vol5: sma(&vol, 5),
    }
}

fn idx_at(len: usize, end: usize) -> usize {
    end.min(len.saturating_sub(1))
}

/// 在给定末根 bar 上评估 19 路买/卖触发。
fn evaluate_at(bars: &[Bar], s: &Series, end: usize) -> ([bool; 19], [bool; 19]) {
    let mut buy = [false; 19];
    let mut sell = [false; 19];
    let i = idx_at(bars.len(), end);
    if i < 2 || bars.len() < 30 {
        return (buy, sell);
    }
    let p = i - 1;
    let pp = i.saturating_sub(2);
    let b = &bars[i];
    let pb = &bars[p];
    let c = b.close;
    let pc = pb.close;
    let fin = |x: f64| x.is_finite();

    // 0: RSI
    if fin(s.rsi6[i]) && fin(s.rsi6[p]) {
        buy[0] = s.rsi6[p] <= 30.0 && s.rsi6[i] > 30.0;
        sell[0] = s.rsi6[p] >= 70.0 && s.rsi6[i] < 70.0;
    }
    // 1: KDJ
    if fin(s.k[i]) && fin(s.d[i]) && fin(s.k[p]) && fin(s.d[p]) {
        let cross_up = s.k[p] <= s.d[p] && s.k[i] > s.d[i];
        let cross_dn = s.k[p] >= s.d[p] && s.k[i] < s.d[i];
        buy[1] = cross_up && s.k[i] < 35.0;
        sell[1] = cross_dn && s.k[i] > 65.0;
    }
    // 2: CCI
    if fin(s.cci[i]) && fin(s.cci[p]) {
        buy[2] = s.cci[p] <= -100.0 && s.cci[i] > -100.0;
        sell[2] = s.cci[p] >= 100.0 && s.cci[i] < 100.0;
    }
    // 3: BIAS
    if fin(s.bias5[i]) && fin(s.bias5[p]) {
        buy[3] = s.bias5[p] <= -5.0 && s.bias5[i] > s.bias5[p];
        sell[3] = s.bias5[p] >= 5.0 && s.bias5[i] < s.bias5[p];
    }
    // 4: 蜡烛形态
    let body = (b.close - b.open).abs();
    let lower_shadow = b.open.min(b.close) - b.low;
    let upper_shadow = b.high - b.open.max(b.close);
    let bull_engulf = pc < pb.open && c > pb.open && c > b.open;
    let hammer = lower_shadow > body * 2.0 && upper_shadow < body.max((b.high - b.low) * 0.15);
    buy[4] = c > b.open && (bull_engulf || hammer || (c - b.open) > b.open * 0.02);
    let bear_engulf = pc > pb.open && c < pb.open && c < b.open;
    let shooting = upper_shadow > body * 2.0 && lower_shadow < body.max((b.high - b.low) * 0.15);
    sell[4] = c < b.open && (bear_engulf || shooting || (b.open - c) > b.open * 0.02);
    // 5: MACD
    if fin(s.macd_dif[i]) && fin(s.macd_dea[i]) {
        let up = s.macd_dif[p] <= s.macd_dea[p] && s.macd_dif[i] > s.macd_dea[i];
        let dn = s.macd_dif[p] >= s.macd_dea[p] && s.macd_dif[i] < s.macd_dea[i];
        buy[5] = up;
        sell[5] = dn;
    }
    // 6: TEMA 斜率
    if fin(s.tema[i]) && fin(s.tema[p]) && fin(s.tema[pp]) {
        buy[6] = s.tema[i] > s.tema[p] && s.tema[p] <= s.tema[pp];
        sell[6] = s.tema[i] < s.tema[p] && s.tema[p] >= s.tema[pp];
    }
    // 7: TRIX 斜率
    if fin(s.trix[i]) && fin(s.trix[p]) && fin(s.trix[pp]) {
        buy[7] = s.trix[i] > s.trix[p] && s.trix[p] <= s.trix[pp];
        sell[7] = s.trix[i] < s.trix[p] && s.trix[p] >= s.trix[pp];
    }
    // 8: ADX
    if fin(s.adx[i]) && fin(s.pdi[i]) && fin(s.mdi[i]) && fin(s.adx[p]) {
        buy[8] = s.adx[i] > s.adx[p] && s.pdi[i] > s.mdi[i];
        sell[8] = s.adx[i] > s.adx[p] && s.mdi[i] > s.pdi[i];
    }
    // 9: VWAP
    if fin(s.vwap[i]) && fin(s.vwap[p]) {
        buy[9] = pc <= s.vwap[p] && c > s.vwap[i];
        sell[9] = pc >= s.vwap[p] && c < s.vwap[i];
    }
    // 10: 放量
    if fin(s.vol5[i]) && s.vol5[i] > 0.0 {
        buy[10] = b.volume > 1.5 * s.vol5[i] && c > pc;
        sell[10] = b.volume > 1.5 * s.vol5[i] && c < pc;
    }
    // 11: MFI
    if fin(s.mfi[i]) && fin(s.mfi[p]) {
        buy[11] = s.mfi[p] <= 20.0 && s.mfi[i] > 20.0;
        sell[11] = s.mfi[p] >= 80.0 && s.mfi[i] < 80.0;
    }
    // 12: CMF
    if fin(s.cmf[i]) && fin(s.cmf[p]) {
        buy[12] = s.cmf[p] <= 0.0 && s.cmf[i] > 0.0;
        sell[12] = s.cmf[p] >= 0.0 && s.cmf[i] < 0.0;
    }
    // 13: 获利盘回升（代理：连续两日收高且站上 MA5）
    buy[13] = c > pc && c > b.open && fin(s.ma5[i]) && c > s.ma5[i];
    sell[13] = c < pc && c < b.open && fin(s.ma5[i]) && c < s.ma5[i];
    // 14: 突破 20 期高/低
    if i >= 20 {
        let hi20 = bars[i - 20..i].iter().map(|x| x.high).fold(f64::NEG_INFINITY, f64::max);
        let lo20 = bars[i - 20..i].iter().map(|x| x.low).fold(f64::INFINITY, f64::min);
        buy[14] = c > hi20 && pc <= hi20;
        sell[14] = c < lo20 && pc >= lo20;
    }
    // 15: Supertrend 翻转
    if s.st_up[i] != s.st_up[p] {
        buy[15] = s.st_up[i];
        sell[15] = !s.st_up[i];
    }
    // 16: BBI 上下穿
    if fin(s.bbi[i]) && fin(s.bbi[p]) {
        buy[16] = pc <= s.bbi[p] && c > s.bbi[i];
        sell[16] = pc >= s.bbi[p] && c < s.bbi[i];
    }
    // 17: 多周期共振
    if fin(s.ma5[i]) && fin(s.ma10[i]) && fin(s.ma20[i]) {
        buy[17] = s.ma5[i] > s.ma10[i] && s.ma10[i] > s.ma20[i] && c > s.ma5[i];
        sell[17] = s.ma5[i] < s.ma10[i] && s.ma10[i] < s.ma20[i] && c < s.ma5[i];
    }
    // 18: SMI
    if fin(s.smi[i]) && fin(s.smi[p]) {
        buy[18] = s.smi[p] <= -40.0 && s.smi[i] > -40.0;
        sell[18] = s.smi[p] >= 40.0 && s.smi[i] < 40.0;
    }
    (buy, sell)
}

/// 计算完整信号摘要。窗口：买入看最近 4 根、卖出看最近 2 根。
pub fn evaluate(bars: &[Bar], symbol: &str, name: &str, sensitivity: Sensitivity) -> SignalSummary {
    let mut summary = SignalSummary {
        symbol: symbol.to_string(),
        name: name.to_string(),
        ..Default::default()
    };
    if bars.len() < 30 {
        summary.verdict = "数据不足".into();
        summary.note = "至少需要 30 根 K 线才能评估信号".into();
        return summary;
    }
    let s = build_series(bars);
    let n = bars.len();
    let mut buy_trig = [false; 19];
    let mut sell_trig = [false; 19];
    let mut buy_detail = vec![String::new(); 19];
    let mut sell_detail = vec![String::new(); 19];
    for back in 0..4usize {
        if back >= n {
            break;
        }
        let end = n - 1 - back;
        let (buys, sells) = evaluate_at(bars, &s, end);
        for k in 0..19 {
            if buys[k] && !buy_trig[k] {
                buy_trig[k] = true;
                buy_detail[k] = format!("{} 触发", bars[end].date);
            }
            if back < 2 && sells[k] && !sell_trig[k] {
                sell_trig[k] = true;
                sell_detail[k] = format!("{} 触发", bars[end].date);
            }
        }
    }
    let last_val_str = |idx: usize| -> String {
        let c = bars.last().map(|b| b.close).unwrap_or(0.0);
        match idx {
            0 => format!("RSI6={:.1}", s.rsi6.last().copied().unwrap_or(f64::NAN)),
            1 => format!("K={:.1} D={:.1}", s.k.last().copied().unwrap_or(0.0), s.d.last().copied().unwrap_or(0.0)),
            2 => format!("CCI={:.1}", s.cci.last().copied().unwrap_or(0.0)),
            3 => format!("BIAS5={:.2}%", s.bias5.last().copied().unwrap_or(0.0)),
            5 => format!(
                "DIF={:.3} DEA={:.3}",
                s.macd_dif.last().copied().unwrap_or(0.0),
                s.macd_dea.last().copied().unwrap_or(0.0)
            ),
            6 => format!("TEMA={:.2}", s.tema.last().copied().unwrap_or(0.0)),
            7 => format!("TRIX={:.3}", s.trix.last().copied().unwrap_or(0.0)),
            8 => format!("ADX={:.1}", s.adx.last().copied().unwrap_or(0.0)),
            9 => format!("VWAP={:.2} 价={:.2}", s.vwap.last().copied().unwrap_or(0.0), c),
            10 => format!(
                "量比={:.2}",
                s.vol5.last().map(|v| if *v > 0.0 { bars[n - 1].volume / v } else { 1.0 }).unwrap_or(1.0)
            ),
            11 => format!("MFI={:.1}", s.mfi.last().copied().unwrap_or(0.0)),
            12 => format!("CMF={:.3}", s.cmf.last().copied().unwrap_or(0.0)),
            14 => format!("收盘={:.2}", c),
            15 => format!("Supertrend {}", if *s.st_up.last().unwrap_or(&false) { "多头" } else { "空头" }),
            16 => format!("BBI={:.2}", s.bbi.last().copied().unwrap_or(0.0)),
            17 => format!(
                "MA5={:.2} MA10={:.2} MA20={:.2}",
                s.ma5.last().copied().unwrap_or(0.0),
                s.ma10.last().copied().unwrap_or(0.0),
                s.ma20.last().copied().unwrap_or(0.0)
            ),
            18 => format!("SMI={:.1}", s.smi.last().copied().unwrap_or(0.0)),
            _ => "未触发".into(),
        }
    };
    for k in 0..19 {
        summary.buy_routes.push(SignalRoute {
            group: GROUPS[k],
            name: BUY_NAMES[k].to_string(),
            side: "buy".into(),
            triggered: buy_trig[k],
            detail: if buy_trig[k] { buy_detail[k].clone() } else { last_val_str(k) },
        });
        summary.sell_routes.push(SignalRoute {
            group: GROUPS[k],
            name: SELL_NAMES[k].to_string(),
            side: "sell".into(),
            triggered: sell_trig[k],
            detail: if sell_trig[k] { sell_detail[k].clone() } else { last_val_str(k) },
        });
    }
    summary.buy_score = buy_trig.iter().filter(|x| **x).count() as u32;
    summary.sell_score = sell_trig.iter().filter(|x| **x).count() as u32;
    let groups_of = |arr: &[bool; 19]| -> u32 {
        let mut g = [false; 5];
        for i in 0..19 {
            if arr[i] {
                g[GROUPS[i] as usize] = true;
            }
        }
        g.iter().filter(|x| **x).count() as u32
    };
    summary.buy_groups = groups_of(&buy_trig);
    let sell_groups = groups_of(&sell_trig);
    let (tb, ts) = sensitivity.thresholds();
    summary.level = sensitivity.label().to_string();
    let buy_ok = summary.buy_score >= tb && summary.buy_groups >= 2;
    let sell_ok = summary.sell_score >= ts && sell_groups >= 2;
    summary.verdict = if buy_ok && summary.buy_score >= summary.sell_score {
        format!("买入信号（{}/19 路，{} 组）", summary.buy_score, summary.buy_groups)
    } else if sell_ok && summary.sell_score > summary.buy_score {
        format!("卖出信号（{}/19 路，{} 组）", summary.sell_score, sell_groups)
    } else if summary.buy_score >= 2 || summary.sell_score >= 2 {
        "信号累积中，尚未达到阈值".into()
    } else {
        "无明确信号".into()
    };
    summary.note = format!(
        "阈值 {} 路且至少 2 组（当前买入 {} 路/{} 组，卖出 {} 路/{} 组）；买入窗口 4 根、卖出窗口 2 根",
        tb, summary.buy_score, summary.buy_groups, summary.sell_score, sell_groups
    );
    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::indicators::tests::sample_bars;

    #[test]
    fn signal_evaluation_is_bounded() {
        let bars = sample_bars(160);
        let s = evaluate(&bars, "600519", "贵州茅台", Sensitivity::Standard);
        assert_eq!(s.buy_routes.len(), 19);
        assert_eq!(s.sell_routes.len(), 19);
        assert!(s.buy_score <= 19 && s.sell_score <= 19);
        assert!(!s.verdict.is_empty());
    }

    #[test]
    fn short_bars_report_insufficient() {
        let bars = sample_bars(10);
        let s = evaluate(&bars, "600519", "贵州茅台", Sensitivity::Standard);
        assert_eq!(s.verdict, "数据不足");
    }

    #[test]
    fn thresholds_match_design() {
        assert_eq!(Sensitivity::Sensitive.thresholds(), (5, 5));
        assert_eq!(Sensitivity::Standard.thresholds(), (8, 8));
        assert_eq!(Sensitivity::Strict.thresholds(), (9, 9));
    }
}
