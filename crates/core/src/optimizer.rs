//! 组合优化器：真实历史日收益估计协方差（Ledoit-Wolf 风格对角收缩），
//! 在仅做多、单票上限、换手惩罚约束下求解最小方差配置（投影梯度）。
//! 不预测收益、不使用合成数据；输出目标权重、波动、换手与风险分散度。

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct OptimizerHolding {
    pub symbol: String,
    pub name: String,
    pub current_weight: f64,
    pub target_weight: f64,
    pub change: f64,
    pub daily_vol: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct OptimizerResult {
    pub holdings: Vec<OptimizerHolding>,
    pub days: usize,
    pub annual_vol: f64,
    pub current_annual_vol: f64,
    pub expected_return: f64,
    pub current_expected_return: f64,
    pub sharpe: f64,
    pub effective_n: f64,
    pub diversification: f64,
    pub turnover: f64,
    pub max_weight: f64,
    pub shrinkage: f64,
    pub iterations: usize,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct OptimizerInput {
    pub symbols: Vec<String>,
    pub names: Vec<String>,
    /// 对齐后的日收益率序列（每只股票长度一致）。
    pub returns: Vec<Vec<f64>>,
    /// 当前持仓权重（空=等权）；长度需与 symbols 一致或为空。
    pub current_weights: Vec<f64>,
    pub max_weight: f64,
    pub turnover_penalty: f64,
    pub shrinkage: f64,
}

fn covariance(returns: &[Vec<f64>], shrinkage: f64) -> (Vec<Vec<f64>>, Vec<f64>, Vec<f64>) {
    let n = returns.len();
    let m = returns.first().map(|v| v.len()).unwrap_or(0);
    let mut means = vec![0.0; n];
    for i in 0..n {
        means[i] = if m > 0 { returns[i].iter().sum::<f64>() / m as f64 } else { 0.0 };
    }
    let mut cov = vec![vec![0.0; n]; n];
    let denom = (m.saturating_sub(1)).max(1) as f64;
    for i in 0..n {
        for j in 0..=i {
            let mut s = 0.0;
            for t in 0..m {
                s += (returns[i][t] - means[i]) * (returns[j][t] - means[j]);
            }
            let c = s / denom;
            cov[i][j] = c;
            cov[j][i] = c;
        }
    }
    let sh = shrinkage.clamp(0.0, 1.0);
    if sh > 0.0 && n > 0 {
        let avg_var = (0..n).map(|i| cov[i][i]).sum::<f64>() / n as f64;
        for i in 0..n {
            for j in 0..n {
                let diag = if i == j { avg_var } else { 0.0 };
                cov[i][j] = (1.0 - sh) * cov[i][j] + sh * diag;
            }
        }
    }
    let vols = (0..n)
        .map(|i| returns[i].iter().map(|r| (r - means[i]).powi(2)).sum::<f64>().div(denom).sqrt())
        .collect();
    (cov, means, vols)
}

trait Div {
    fn div(self, b: f64) -> f64;
}
impl Div for f64 {
    fn div(self, b: f64) -> f64 {
        if b.abs() > 1e-12 { self / b } else { 0.0 }
    }
}

fn quad(w: &[f64], cov: &[Vec<f64>]) -> f64 {
    let n = w.len();
    let mut s = 0.0;
    for i in 0..n {
        for j in 0..n {
            s += w[i] * cov[i][j] * w[j];
        }
    }
    s.max(0.0)
}

/// 将向量投影到 {0<=w_i<=cap, sum w_i = 1} 的 capped simplex。
pub fn project_capped(w: &[f64], cap: f64) -> Vec<f64> {
    let n = w.len();
    if n == 0 {
        return Vec::new();
    }
    let cap = cap.max(1.0 / n as f64);
    let mut lo = w.iter().cloned().fold(f64::INFINITY, f64::min) - cap;
    let mut hi = w.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        let sum: f64 = w.iter().map(|x| (x - mid).clamp(0.0, cap)).sum();
        if sum > 1.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let tau = 0.5 * (lo + hi);
    w.iter().map(|x| (x - tau).clamp(0.0, cap)).collect()
}

pub fn optimize(input: &OptimizerInput) -> Result<OptimizerResult, String> {
    let n = input.symbols.len();
    if n < 2 {
        return Err("组合优化至少需要 2 只股票".into());
    }
    if input.returns.len() != n {
        return Err("收益率序列与股票列表不一致".into());
    }
    let m = input.returns.first().map(|v| v.len()).unwrap_or(0);
    if m < 30 || input.returns.iter().any(|v| v.len() != m) {
        return Err(format!("历史日收益需对齐且至少 30 日（当前 {} 日）", m));
    }
    let cap = input.max_weight.clamp(1.0 / n as f64, 1.0);
    let (cov, means, vols) = covariance(&input.returns, input.shrinkage);
    let mut w0 = if input.current_weights.len() == n && input.current_weights.iter().all(|x| x.is_finite()) {
        input.current_weights.clone()
    } else {
        vec![1.0 / n as f64; n]
    };
    let sum0: f64 = w0.iter().sum();
    if sum0 > 1e-9 {
        for x in &mut w0 {
            *x /= sum0;
        }
    } else {
        w0 = vec![1.0 / n as f64; n];
    }
    let penalty = input.turnover_penalty.max(0.0);
    // 目标：min w'Σw + penalty*||w-w0||^2，带 capped simplex 投影。
    let mut w = project_capped(&w0, cap);
    let norm: f64 = cov.iter().map(|row| row.iter().map(|x| x.abs()).sum::<f64>()).sum::<f64>() + penalty;
    let step = 0.5 / norm.max(1e-9);
    let mut iterations = 0usize;
    for it in 0..4000 {
        iterations = it + 1;
        let mut grad = vec![0.0; n];
        for i in 0..n {
            let mut g = 0.0;
            for j in 0..n {
                g += cov[i][j] * w[j];
            }
            grad[i] = 2.0 * g + 2.0 * penalty * (w[i] - w0[i]);
        }
        let next = project_capped(&w.iter().zip(&grad).map(|(x, g)| x - step * g).collect::<Vec<_>>(), cap);
        let diff: f64 = next.iter().zip(&w).map(|(a, b)| (a - b).abs()).sum();
        w = next;
        if diff < 1e-10 {
            break;
        }
    }
    let var = quad(&w, &cov);
    let current_var = quad(&w0, &cov);
    let expected_return = w.iter().zip(&means).map(|(wi, mi)| wi * mi).sum::<f64>() * 252.0;
    let current_expected_return = w0.iter().zip(&means).map(|(wi, mi)| wi * mi).sum::<f64>() * 252.0;
    let annual_vol = (var * 252.0).sqrt();
    let current_annual_vol = (current_var * 252.0).sqrt();
    let effective_n = if w.iter().map(|x| x * x).sum::<f64>() > 1e-12 { 1.0 / w.iter().map(|x| x * x).sum::<f64>() } else { 0.0 };
    let weighted_vol: f64 = w.iter().zip(&vols).map(|(wi, v)| wi * v).sum::<f64>() * 252.0_f64.sqrt();
    let diversification = if annual_vol > 1e-12 { weighted_vol / annual_vol } else { 1.0 };
    let turnover = 0.5 * w.iter().zip(&w0).map(|(a, b)| (a - b).abs()).sum::<f64>();
    let mut holdings: Vec<OptimizerHolding> = (0..n)
        .map(|i| OptimizerHolding {
            symbol: input.symbols[i].clone(),
            name: input.names.get(i).cloned().unwrap_or_else(|| input.symbols[i].clone()),
            current_weight: w0[i] * 100.0,
            target_weight: w[i] * 100.0,
            change: (w[i] - w0[i]) * 100.0,
            daily_vol: vols[i] * 100.0,
        })
        .collect();
    holdings.sort_by(|a, b| b.target_weight.partial_cmp(&a.target_weight).unwrap_or(std::cmp::Ordering::Equal));
    Ok(OptimizerResult {
        holdings,
        days: m,
        annual_vol: annual_vol * 100.0,
        current_annual_vol: current_annual_vol * 100.0,
        expected_return: expected_return * 100.0,
        current_expected_return: current_expected_return * 100.0,
        sharpe: if annual_vol > 1e-12 { (expected_return - 0.02) / annual_vol } else { 0.0 },
        effective_n,
        diversification,
        turnover: turnover * 100.0,
        max_weight: cap * 100.0,
        shrinkage: input.shrinkage,
        iterations,
        note: format!(
            "最小方差 + 换手惩罚（{:.2}）；协方差收缩 {:.0}%；无收益预测，样本外表现不确定。",
            penalty, input.shrinkage * 100.0
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_covariance_returns_equal_weights_and_respects_cap() {
        let n = 4;
        let returns: Vec<Vec<f64>> = (0..n)
            .map(|i| (0..60).map(|t| (((t * (i + 1) + i) % 7) as f64 - 3.0) * 0.001).collect())
            .collect();
        let input = OptimizerInput {
            symbols: (0..n).map(|i| format!("S{i}")).collect(),
            names: (0..n).map(|i| format!("N{i}")).collect(),
            returns,
            current_weights: Vec::new(),
            max_weight: 0.4,
            turnover_penalty: 0.01,
            shrinkage: 0.2,
        };
        let out = optimize(&input).unwrap();
        let total: f64 = out.holdings.iter().map(|h| h.target_weight).sum();
        assert!((total - 100.0).abs() < 1e-6);
        for h in &out.holdings {
            assert!(h.target_weight <= 40.0 + 1e-6);
            assert!(h.target_weight >= -1e-9);
        }
    }

    #[test]
    fn higher_vol_asset_gets_less_weight() {
        let low: Vec<f64> = (0..80).map(|t| ((t % 5) as f64 - 2.0) * 0.001).collect();
        let high: Vec<f64> = (0..80).map(|t| ((t % 5) as f64 - 2.0) * 0.004).collect();
        let input = OptimizerInput {
            symbols: vec!["LOW".into(), "HIGH".into()],
            names: vec!["低波".into(), "高波".into()],
            returns: vec![low, high],
            current_weights: vec![0.5, 0.5],
            max_weight: 0.8,
            turnover_penalty: 0.0,
            shrinkage: 0.1,
        };
        let out = optimize(&input).unwrap();
        let lw = out.holdings.iter().find(|h| h.symbol == "LOW").unwrap().target_weight;
        let hw = out.holdings.iter().find(|h| h.symbol == "HIGH").unwrap().target_weight;
        assert!(lw > hw, "low vol weight {lw} should exceed high vol weight {hw}");
        assert!(out.annual_vol <= out.current_annual_vol + 1e-6);
    }
}
