//! 行情缓存策略、K 线规范化与派生指标计算。
//!
//! 实时行情/K 线采用内存短 TTL；历史 K 线持久化统一落 SQLite（见 `crate::db`）。
//! 这里只保留无状态的时间策略与数据规范化函数。

use crate::domain::Bar;
use chrono::{Datelike, Duration, Local, Timelike};

/// 是否处于 A 股连续竞价时段（周一至周五 9:15-11:30 / 13:00-15:00）。
pub fn is_trading_time() -> bool {
    let now = Local::now();
    if now.weekday().num_days_from_monday() >= 5 {
        return false;
    }
    let m = now.hour() * 60 + now.minute();
    (9 * 60 + 15..=11 * 60 + 30).contains(&m) || (13 * 60..=15 * 60).contains(&m)
}

/// 当前市场阶段显示文案。
pub fn market_phase() -> &'static str {
    let now = Local::now();
    if now.weekday().num_days_from_monday() >= 5 {
        return "休市";
    }
    let m = now.hour() * 60 + now.minute();
    if m < 9 * 60 + 15 {
        "未开盘"
    } else if m <= 11 * 60 + 30 {
        "交易中"
    } else if m < 13 * 60 {
        "午间休市"
    } else if m <= 15 * 60 {
        "交易中"
    } else {
        "已收盘"
    }
}

/// 实时行情缓存 TTL：盘中 2 秒，盘后 30 秒。
pub fn quote_ttl() -> i64 {
    if is_trading_time() { 2 } else { 30 }
}

/// 分时 TTL：盘中 10 秒，盘后 5 分钟。
pub fn intraday_ttl() -> i64 {
    if is_trading_time() { 10 } else { 300 }
}

/// K 线 TTL：盘中 45 秒（拉新当前 bar），盘后 6 小时；指数/个股共用。
pub fn kline_ttl() -> i64 {
    if is_trading_time() { 45 } else { 6 * 3600 }
}

/// 历史 K 线保留截止日（含）：今天减去 `days` 个自然日。
pub fn today_prefix() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn retention_cutoff(days: u32) -> String {
    let days = days.clamp(30, 3650) as i64;
    (Local::now().date_naive() - Duration::days(days)).format("%Y-%m-%d").to_string()
}

/// 全市场同步时每只股票需要拉取的 K 线根数（按每年约 250 个交易日估算，并留缓冲）。
pub fn fetch_limit_for_days(days: u32) -> usize {
    let days = days.clamp(30, 3650) as f64;
    let trading = (days * 250.0 / 365.0).ceil() as usize + 20;
    trading.clamp(120, 640)
}

/// 按日期升序整理并去重，过滤非法 OHLC，并补齐振幅/量比等派生字段。
pub fn normalize_bars(mut bars: Vec<Bar>) -> Vec<Bar> {
    bars.retain(|b| !b.date.is_empty() && b.close > 0.0 && b.high >= b.low);
    bars.sort_by(|a, b| a.date.cmp(&b.date));
    let mut out: Vec<Bar> = Vec::with_capacity(bars.len());
    for b in bars {
        if let Some(last) = out.last_mut() {
            if last.date == b.date {
                *last = b;
                continue;
            }
        }
        out.push(b);
    }
    let mut prev_close = 0.0;
    for i in 0..out.len() {
        if out[i].amplitude <= 0.0 && prev_close > 0.0 {
            out[i].amplitude = (out[i].high - out[i].low) / prev_close * 100.0;
        }
        if out[i].volume_ratio <= 0.0 && i > 0 {
            let start = i.saturating_sub(5);
            let vols = &out[start..i];
            if !vols.is_empty() {
                let avg = vols.iter().map(|b| b.volume).sum::<f64>() / vols.len() as f64;
                if avg > 0.0 {
                    out[i].volume_ratio = out[i].volume / avg;
                }
            }
        }
        prev_close = out[i].close;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(date: &str, close: f64, volume: f64) -> Bar {
        Bar { date: date.into(), open: close, high: close, low: close, close, volume, amount: 1.0, turnover: 0.0, change_pct: 0.0, amplitude: 0.0, volume_ratio: 0.0 }
    }

    #[test]
    fn normalize_sorts_dedups_and_filters_invalid() {
        let bars = vec![bar("2026-12-03", 10.0, 10.0), bar("2026-12-01", 9.0, 5.0), bar("2026-12-03", 10.5, 20.0), bar("2026-12-02", 0.0, 1.0)];
        let out = normalize_bars(bars);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].date, "2026-12-01");
        assert_eq!(out[1].date, "2026-12-03");
        assert!((out[1].close - 10.5).abs() < 1e-9);
        assert!((out[1].volume_ratio - 4.0).abs() < 1e-9);
    }

    #[test]
    fn fetch_limit_scales_with_retention() {
        assert_eq!(fetch_limit_for_days(365), 270);
        assert_eq!(fetch_limit_for_days(30), 120);
        assert_eq!(fetch_limit_for_days(3650), 640);
    }
}
