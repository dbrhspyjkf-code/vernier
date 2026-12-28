use crate::domain::Board;
use std::time::{SystemTime, UNIX_EPOCH};

/// 统一代码规范化：600519 / sh600519 / 1.600519 -> 600519；保留市场后缀判断。
pub fn normalize_symbol(input: &str) -> String {
    let s = input.trim().to_ascii_lowercase();
    let s = s
        .strip_prefix("sh")
        .or_else(|| s.strip_prefix("sz"))
        .or_else(|| s.strip_prefix("bj"))
        .unwrap_or(&s);
    let s = s.rsplit('.').next().unwrap_or(s);
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

/// 东财股票 secid：沪市(含科创) 1.xxxx，深市/北交所 0.xxxx。
pub fn secid(symbol: &str) -> String {
    let s = normalize_symbol(symbol);
    if s.is_empty() {
        return String::new();
    }
    if s.starts_with('6') {
        format!("1.{s}")
    } else {
        format!("0.{s}")
    }
}

/// 东财指数 secid：上证系指数 1.xxxx，深证系 0.xxxx。
pub fn index_secid(symbol: &str) -> String {
    let s = normalize_symbol(symbol);
    if s.starts_with("399") || s.starts_with("899") {
        format!("0.{s}")
    } else {
        format!("1.{s}")
    }
}

pub fn is_index(symbol: &str) -> bool {
    let s = normalize_symbol(symbol);
    matches!(
        s.as_str(),
        "000001" | "399001" | "399006" | "000300" | "000905" | "000852" | "000016" | "000688" | "899050" | "399005"
    )
}

/// 腾讯行情代码前缀。
pub fn tencent_code(symbol: &str) -> String {
    let s = normalize_symbol(symbol);
    if s.starts_with('6') {
        format!("sh{s}")
    } else if s.starts_with("43") || s.starts_with("83") || s.starts_with("87") || s.starts_with("92") {
        format!("bj{s}")
    } else {
        format!("sz{s}")
    }
}

/// 腾讯指数代码：399xxx 为深市指数，其余上证系为 sh。
pub fn index_tencent_code(symbol: &str) -> String {
    let s = normalize_symbol(symbol);
    if s.starts_with("399") {
        format!("sz{s}")
    } else {
        format!("sh{s}")
    }
}

/// A 股涨跌停幅度（主板 10%，创业板/科创板 20%，北交所 30%，ST 5%）。
pub fn limit_pct(symbol: &str, name: &str, board: Board) -> f64 {
    let s = normalize_symbol(symbol);
    if name.contains("ST") {
        return 0.05;
    }
    if s.starts_with("688") || s.starts_with("689") || s.starts_with("300") || s.starts_with("301") {
        return 0.20;
    }
    match board {
        Board::Star | Board::Gem => 0.20,
        Board::Bse => 0.30,
        Board::Main => 0.10,
    }
}

pub fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

pub fn pct(x: f64) -> String {
    format!("{:+.2}%", x)
}

pub fn num(x: f64, digits: usize) -> String {
    if !x.is_finite() {
        return "--".to_string();
    }
    format!("{:.*}", digits, x)
}

pub fn money(x: f64) -> String {
    let ax = x.abs();
    if ax >= 1e12 {
        format!("{:.2}万亿", x / 1e12)
    } else if ax >= 1e8 {
        format!("{:.2}亿", x / 1e8)
    } else if ax >= 1e4 {
        format!("{:.2}万", x / 1e4)
    } else {
        format!("{:.0}", x)
    }
}

pub fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn now_str() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn today_str() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn today_compact() -> String {
    chrono::Local::now().format("%Y%m%d").to_string()
}

/// 确定性伪随机数（避免引入 rand；合成数据/RL 可复现）。
#[derive(Clone, Debug)]
pub struct Lcg {
    state: u64,
}

impl Lcg {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407),
        }
    }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 11
    }
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() as f64) / ((1u64 << 53) as f64)
    }
    /// 标准正态（Box-Muller）。
    pub fn normal(&mut self) -> f64 {
        let u1 = self.next_f64().max(1e-12);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }
}

/// 计算相关系数。
pub fn corr(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len().min(ys.len());
    if n < 3 {
        return 0.0;
    }
    let mx = xs[..n].iter().sum::<f64>() / n as f64;
    let my = ys[..n].iter().sum::<f64>() / n as f64;
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for i in 0..n {
        let dx = xs[i] - mx;
        let dy = ys[i] - my;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx <= 1e-12 || syy <= 1e-12 {
        0.0
    } else {
        sxy / (sxx.sqrt() * syy.sqrt())
    }
}

pub fn mean(xs: &[f64]) -> f64 {
    if xs.is_empty() { 0.0 } else { xs.iter().sum::<f64>() / xs.len() as f64 }
}

pub fn stdev(xs: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 0.0;
    }
    let m = mean(xs);
    (xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (xs.len() - 1) as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_and_secid() {
        assert_eq!(normalize_symbol("sh600519"), "600519");
        assert_eq!(normalize_symbol("1.600519"), "600519");
        assert_eq!(secid("600519"), "1.600519");
        assert_eq!(secid("000001"), "0.000001");
        assert_eq!(index_secid("000001"), "1.000001");
        assert_eq!(index_tencent_code("000001"), "sh000001");
        assert_eq!(tencent_code("600519"), "sh600519");
        assert_eq!(limit_pct("600519", "贵州茅台", Board::Main), 0.10);
        assert_eq!(limit_pct("300750", "宁德时代", Board::Gem), 0.20);
        assert_eq!(limit_pct("600000", "ST测试", Board::Main), 0.05);
    }

    #[test]
    fn formatting() {
        assert_eq!(pct(1.234), "+1.23%");
        assert_eq!(money(2.5e8), "2.50亿");
        assert!((corr(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]) - 1.0).abs() < 1e-9);
    }
}
