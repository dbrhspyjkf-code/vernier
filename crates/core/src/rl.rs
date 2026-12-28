//! RL 实验模块（FinRL 思想移植，纯 Rust 轻量实现）。
//!
//! 环境：多股票日频，状态为个股横截面特征（动量/波动/偏离/RSI），
//! 动作：softmax 资金权重（[0,1] 连续权重），奖励：次日组合收益 − 换手成本。
//! 训练：REINFORCE（带移动平均基线）；评估：确定性策略回测。
//! 与 FinRL 的 StockTradingEnv 相同核心：现金+持仓估值变化驱动奖励，离线可运行。

use crate::domain::*;
use crate::indicators::{bias, rsi};
use crate::util::{mean, stdev, Lcg};

pub struct RlConfig {
    pub episodes: usize,
    pub learning_rate: f64,
    pub noise: f64,
    pub train_ratio: f64,
    pub cost: f64,
    pub seed: u64,
}

impl Default for RlConfig {
    fn default() -> Self {
        Self { episodes: 50, learning_rate: 0.02, noise: 0.4, train_ratio: 0.7, cost: 0.0006, seed: 42 }
    }
}

const FEATURES: [&str; 5] = ["5日动量", "20日动量", "20日波动", "20日偏离", "RSI14(中心化)"];

struct Market {
    dates: Vec<String>,
    n: usize,
    t: usize,
    close: Vec<Vec<f64>>,
    features: Vec<Vec<Vec<f64>>>,
}

fn align(dataset: &Dataset) -> Option<Market> {
    let calendar: Vec<String> = if dataset.calendar.is_empty() {
        dataset.series.first()?.bars.iter().map(|b| b.date.clone()).collect()
    } else {
        dataset.calendar.clone()
    };
    let n = dataset.series.len();
    if n == 0 || calendar.len() < 80 {
        return None;
    }
    let t = calendar.len();
    let mut close = vec![vec![0.0; n]; t];
    for (si, s) in dataset.series.iter().enumerate() {
        let mut map = std::collections::HashMap::new();
        for b in &s.bars {
            map.insert(b.date.as_str(), b.close);
        }
        let mut last = s.bars.first().map(|b| b.close).unwrap_or(1.0);
        for (ti, d) in calendar.iter().enumerate() {
            if let Some(c) = map.get(d.as_str()) {
                last = *c;
            }
            close[ti][si] = last.max(0.01);
        }
    }
    let mut features = vec![vec![vec![0.0; FEATURES.len()]; n]; t];
    for si in 0..n {
        let series: Vec<f64> = (0..t).map(|ti| close[ti][si]).collect();
        let r14 = rsi(&series, 14);
        let b20 = bias(&series, 20);
        for ti in 0..t {
            let ret = |k: usize| -> f64 {
                if ti < k {
                    0.0
                } else {
                    let prev = close[ti - k][si];
                    if prev > 0.0 { close[ti][si] / prev - 1.0 } else { 0.0 }
                }
            };
            let vol = if ti >= 21 {
                let rets: Vec<f64> = (ti - 20..ti)
                    .map(|j| if close[j][si] > 0.0 { close[j + 1][si] / close[j][si] - 1.0 } else { 0.0 })
                    .collect();
                stdev(&rets) * 252.0_f64.sqrt()
            } else {
                0.2
            };
            features[ti][si][0] = ret(5);
            features[ti][si][1] = ret(20);
            features[ti][si][2] = vol;
            features[ti][si][3] = if b20[ti].is_finite() { b20[ti].clamp(-0.5, 0.5) } else { 0.0 };
            let r = r14[ti];
            features[ti][si][4] = if r.is_finite() { (r - 50.0) / 50.0 } else { 0.0 };
        }
        for f in 0..FEATURES.len() {
            let col: Vec<f64> = (0..t).map(|ti| features[ti][si][f]).collect();
            let m = mean(&col);
            let sd = stdev(&col).max(1e-6);
            for ti in 0..t {
                features[ti][si][f] = ((features[ti][si][f] - m) / sd).clamp(-4.0, 4.0);
            }
        }
    }
    Some(Market { dates: calendar, n, t, close, features })
}

fn softmax(logits: &[f64], temp: f64) -> Vec<f64> {
    let t = temp.max(1e-3);
    let m = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = logits.iter().map(|x| ((x - m) / t).exp()).collect();
    let sum: f64 = exps.iter().sum::<f64>().max(1e-12);
    exps.into_iter().map(|e| e / sum).collect()
}

fn logits(w: &[Vec<f64>], b: &[f64], x: &[Vec<f64>]) -> Vec<f64> {
    (0..x.len())
        .map(|i| {
            let dot: f64 = w[i].iter().zip(x[i].iter()).map(|(a, b)| a * b).sum();
            dot + b[i]
        })
        .collect()
}

fn rollout_returns(m: &Market, w: &[Vec<f64>], b: &[f64], start: usize, cost: f64) -> Vec<f64> {
    let mut prev_w = vec![1.0 / m.n as f64; m.n];
    let mut rets = Vec::new();
    for ti in start..m.t.saturating_sub(1) {
        let pred = logits(w, b, &m.features[ti]);
        let weights = softmax(&pred, 1.0);
        let turnover: f64 = weights.iter().zip(prev_w.iter()).map(|(a, b)| (a - b).abs()).sum::<f64>() / 2.0;
        let next_ret: f64 = (0..m.n).map(|i| weights[i] * (m.close[ti + 1][i] / m.close[ti][i] - 1.0)).sum();
        rets.push(next_ret - turnover * cost);
        prev_w = weights;
    }
    rets
}

pub fn train(dataset: &Dataset, cfg: &RlConfig) -> RlReport {
    let mut report = RlReport {
        episodes: cfg.episodes as u32,
        feature_names: FEATURES.iter().map(|s| s.to_string()).collect(),
        note: "REINFORCE 策略梯度：状态=横截面个股价量特征，动作=softmax 权重，奖励=次日收益−换手成本；仅供参考，不构成投资建议".into(),
        ..Default::default()
    };
    let Some(m) = align(dataset) else {
        report.note = "数据不足，无法运行 RL 实验".into();
        return report;
    };
    let split = ((m.t as f64) * cfg.train_ratio).clamp(60.0, m.t.saturating_sub(30) as f64) as usize;
    let mut rnd = Lcg::new(cfg.seed);
    let k = FEATURES.len();
    let mut w = vec![vec![0.0; k]; m.n];
    for wi in w.iter_mut() {
        wi[0] = 0.05;
        wi[2] = -0.05;
    }
    let mut b = vec![0.0; m.n];
    let mut baseline = 0.0;
    let mut train_curve = Vec::with_capacity(cfg.episodes);
    let train_start = split.saturating_sub(60);
    for _ep in 0..cfg.episodes {
        let mut prev_w = vec![1.0 / m.n as f64; m.n];
        let mut ep_return = 0.0;
        for ti in train_start..split.saturating_sub(1) {
            let pred = logits(&w, &b, &m.features[ti]);
            let noise: Vec<f64> = (0..m.n).map(|_| rnd.normal()).collect();
            let noisy: Vec<f64> = pred.iter().zip(noise.iter()).map(|(p, e)| p + e * cfg.noise).collect();
            let weights = softmax(&noisy, 1.0);
            let turnover: f64 = weights.iter().zip(prev_w.iter()).map(|(a, b)| (a - b).abs()).sum::<f64>() / 2.0;
            let next_ret: f64 = (0..m.n).map(|i| weights[i] * (m.close[ti + 1][i] / m.close[ti][i] - 1.0)).sum();
            let reward = next_ret - turnover * cfg.cost;
            ep_return += reward;
            baseline = if baseline == 0.0 { reward } else { baseline * 0.95 + reward * 0.05 };
            let adv = reward - baseline;
            for i in 0..m.n {
                for f in 0..k {
                    let grad = (noise[i] / cfg.noise) * m.features[ti][i][f] * adv;
                    w[i][f] += cfg.learning_rate * grad;
                }
                b[i] += cfg.learning_rate * (noise[i] / cfg.noise) * adv * 0.1;
            }
            prev_w = weights;
        }
        train_curve.push(ep_return * 100.0);
    }
    let start_idx = 60.min(split.saturating_sub(1));
    let eval_rets = rollout_returns(&m, &w, &b, start_idx, cfg.cost);
    let mut nav = 100.0;
    let mut peak = nav;
    let mut bench_nav = 100.0;
    let mut curve = Vec::new();
    for (j, r) in eval_rets.iter().enumerate() {
        nav *= 1.0 + r;
        peak = peak.max(nav);
        let ti = start_idx + j;
        let bench_ret: f64 = (0..m.n).map(|i| (m.close[ti + 1][i] / m.close[ti][i] - 1.0) / m.n as f64).sum();
        bench_nav *= 1.0 + bench_ret;
        curve.push(EquityPoint {
            date: m.dates.get(ti + 1).cloned().unwrap_or_default(),
            nav,
            benchmark: bench_nav,
            drawdown: nav / peak - 1.0,
        });
    }
    let total_return = nav / 100.0 - 1.0;
    let days = eval_rets.len().max(1) as f64;
    let annual_return = if nav > 0.0 { (nav / 100.0).powf(252.0 / days) - 1.0 } else { 0.0 };
    let max_drawdown = curve.iter().map(|c| c.drawdown).fold(0.0_f64, f64::min);
    let avg = mean(&eval_rets);
    let vol = stdev(&eval_rets);
    let sharpe = if vol > 1e-12 { avg / vol * 252.0_f64.sqrt() } else { 0.0 };
    let downside: Vec<f64> = eval_rets.iter().map(|r| r.min(0.0)).collect();
    let dvol = (downside.iter().map(|x| x * x).sum::<f64>() / downside.len().max(1) as f64).sqrt();
    let sortino = if dvol > 1e-12 { avg / dvol * 252.0_f64.sqrt() } else { 0.0 };
    let calmar = if max_drawdown.abs() > 1e-9 { annual_return / max_drawdown.abs() } else { 0.0 };
    let benchmark_return = curve.last().map(|c| c.benchmark / 100.0 - 1.0).unwrap_or(0.0);
    report.metrics = BacktestMetrics {
        total_return,
        annual_return,
        max_drawdown,
        sharpe,
        sortino,
        calmar,
        benchmark_return,
        fees: 0.0,
        trade_count: eval_rets.len(),
        win_rate: if eval_rets.is_empty() {
            0.0
        } else {
            eval_rets.iter().filter(|r| **r > 0.0).count() as f64 / eval_rets.len() as f64 * 100.0
        },
        profit_factor: 0.0,
        avg_win: mean(&eval_rets.iter().copied().filter(|r| *r > 0.0).collect::<Vec<_>>()),
        avg_loss: mean(&eval_rets.iter().copied().filter(|r| *r <= 0.0).collect::<Vec<_>>()),
        worst_day: eval_rets.iter().copied().fold(0.0_f64, f64::min),
        best_day: eval_rets.iter().copied().fold(0.0_f64, f64::max),
    };
    report.train_curve = train_curve;
    report.equity_curve = curve;
    report.policy = w.into_iter().flatten().collect();
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::demo_dataset;

    #[test]
    fn rl_training_is_deterministic_and_bounded() {
        let ds = demo_dataset();
        let cfg = RlConfig { episodes: 6, ..Default::default() };
        let a = train(&ds, &cfg);
        let b = train(&ds, &cfg);
        assert_eq!(a.episodes, 6);
        assert_eq!(a.train_curve, b.train_curve);
        assert!(a.train_curve.len() == 6);
        assert!(!a.equity_curve.is_empty());
        assert_eq!(a.policy.len(), ds.series.len() * FEATURES.len());
        assert!(a.metrics.max_drawdown <= 0.0);
        assert_eq!(a.feature_names.len(), 5);
    }
}
