//! 条件预警：价格/涨跌幅/量比/买卖点信号规则，持久化与触发记录。
//! 仅对真实行情/真实信号做判断，不生成任何模拟数据。

use crate::domain::{Quote, SignalSummary};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AlertKind {
    PriceAbove,
    PriceBelow,
    PctAbove,
    PctBelow,
    VolumeRatioAbove,
    SignalBuy,
}

impl AlertKind {
    pub fn label(&self) -> &'static str {
        match self {
            AlertKind::PriceAbove => "价格上破",
            AlertKind::PriceBelow => "价格下破",
            AlertKind::PctAbove => "涨幅超过%",
            AlertKind::PctBelow => "跌幅超过%",
            AlertKind::VolumeRatioAbove => "量比超过",
            AlertKind::SignalBuy => "买入信号路数≥",
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            AlertKind::PriceAbove => "price_above",
            AlertKind::PriceBelow => "price_below",
            AlertKind::PctAbove => "pct_above",
            AlertKind::PctBelow => "pct_below",
            AlertKind::VolumeRatioAbove => "volume_ratio_above",
            AlertKind::SignalBuy => "signal_buy",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        match s {
            "price_above" => Some(AlertKind::PriceAbove),
            "price_below" => Some(AlertKind::PriceBelow),
            "pct_above" => Some(AlertKind::PctAbove),
            "pct_below" => Some(AlertKind::PctBelow),
            "volume_ratio_above" => Some(AlertKind::VolumeRatioAbove),
            "signal_buy" => Some(AlertKind::SignalBuy),
            _ => None,
        }
    }

    pub fn needs_signal(&self) -> bool {
        matches!(self, AlertKind::SignalBuy)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub symbol: String,
    pub name: String,
    pub kind: AlertKind,
    pub threshold: f64,
    pub enabled: bool,
    pub triggered: bool,
    pub triggered_at: String,
    pub created_at: String,
    #[serde(default)]
    pub note: String,
    /// 冷却秒数：>0 时触发后经过该时长可再次触发；0 表示一次性规则。
    #[serde(default = "default_rule_cooldown")]
    pub cooldown_secs: u64,
    /// 最近一次触发的 Unix 时间戳（用于冷却判断，兼容旧规则）。
    #[serde(default)]
    pub last_triggered_ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct AlertEvent {
    pub time: String,
    pub symbol: String,
    pub name: String,
    pub message: String,
    pub rule_id: String,
}

fn default_rule_cooldown() -> u64 {
    300
}

fn parse_ts(now: &str) -> i64 {
    chrono::NaiveDateTime::parse_from_str(now, "%Y-%m-%d %H:%M:%S")
        .ok()
        .map(|dt| dt.and_utc().timestamp())
        .unwrap_or(0)
}

pub fn rule_description(rule: &AlertRule) -> String {
    match rule.kind {
        AlertKind::PriceAbove => format!("{} 价格 ≥ {:.2}", rule.symbol, rule.threshold),
        AlertKind::PriceBelow => format!("{} 价格 ≤ {:.2}", rule.symbol, rule.threshold),
        AlertKind::PctAbove => format!("{} 涨幅 ≥ {:.2}%", rule.symbol, rule.threshold),
        AlertKind::PctBelow => format!("{} 跌幅 ≤ -{:.2}%", rule.symbol, rule.threshold),
        AlertKind::VolumeRatioAbove => format!("{} 量比 ≥ {:.2}", rule.symbol, rule.threshold),
        AlertKind::SignalBuy => format!("{} 买入信号 ≥ {:.0} 路", rule.symbol, rule.threshold),
    }
}

/// 检查规则：enabled 规则满足条件时触发；冷却期外可再次触发，`cooldown_secs=0` 为一次性规则。
pub fn check_rules(
    rules: &mut [AlertRule],
    quotes: &HashMap<String, Quote>,
    signals: &HashMap<String, SignalSummary>,
    now: &str,
) -> Vec<AlertEvent> {
    let mut events = Vec::new();
    let now_ts = parse_ts(now);
    for rule in rules.iter_mut() {
        if !rule.enabled {
            continue;
        }
        if rule.triggered {
            if rule.cooldown_secs == 0 {
                continue;
            }
            let last = if rule.last_triggered_ts > 0 { rule.last_triggered_ts } else { parse_ts(&rule.triggered_at) };
            if now_ts > 0 && last > 0 && now_ts.saturating_sub(last) < rule.cooldown_secs as i64 {
                continue;
            }
        }
        let q = quotes.get(&rule.symbol);
        let hit_msg = match rule.kind {
            AlertKind::PriceAbove => q.filter(|q| q.price > 0.0 && q.price >= rule.threshold).map(|q| format!("现价 {:.2} 上破阈值 {:.2}", q.price, rule.threshold)),
            AlertKind::PriceBelow => q.filter(|q| q.price > 0.0 && q.price <= rule.threshold).map(|q| format!("现价 {:.2} 下破阈值 {:.2}", q.price, rule.threshold)),
            AlertKind::PctAbove => q.filter(|q| q.change_pct >= rule.threshold).map(|q| format!("涨幅 {:+.2}% ≥ {:.2}%", q.change_pct, rule.threshold)),
            AlertKind::PctBelow => q.filter(|q| q.change_pct <= -rule.threshold).map(|q| format!("跌幅 {:.2}% ≤ -{:.2}%", q.change_pct, rule.threshold)),
            AlertKind::VolumeRatioAbove => q.filter(|q| q.volume_ratio >= rule.threshold).map(|q| format!("量比 {:.2} ≥ {:.2}", q.volume_ratio, rule.threshold)),
            AlertKind::SignalBuy => signals.get(&rule.symbol).filter(|s| s.buy_score as f64 >= rule.threshold).map(|s| format!("买入信号 {}/19 路：{}", s.buy_score, s.verdict)),
        };
        if let Some(msg) = hit_msg {
            rule.triggered = true;
            rule.triggered_at = now.to_string();
            if now_ts > 0 {
                rule.last_triggered_ts = now_ts;
            }
            if !rule.name.is_empty() {
                events.push(AlertEvent {
                    time: now.to_string(),
                    symbol: rule.symbol.clone(),
                    name: rule.name.clone(),
                    message: format!("{}：{}", rule.name, msg),
                    rule_id: rule.id.clone(),
                });
            } else {
                events.push(AlertEvent { time: now.to_string(), symbol: rule.symbol.clone(), name: String::new(), message: msg, rule_id: rule.id.clone() });
            }
        }
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote(symbol: &str, price: f64, pct: f64, vr: f64) -> Quote {
        Quote { symbol: symbol.into(), name: "测试".into(), price, change_pct: pct, volume_ratio: vr, ..Default::default() }
    }

    #[test]
    fn rules_trigger_once_until_reset() {
        let mut rules = vec![
            AlertRule { id: "1".into(), symbol: "600519".into(), name: "贵州茅台".into(), kind: AlertKind::PriceAbove, threshold: 1500.0, enabled: true, triggered: false, triggered_at: String::new(), created_at: String::new(), note: String::new(), cooldown_secs: 300, last_triggered_ts: 0 },
            AlertRule { id: "2".into(), symbol: "600519".into(), name: "贵州茅台".into(), kind: AlertKind::PriceBelow, threshold: 1400.0, enabled: true, triggered: false, triggered_at: String::new(), created_at: String::new(), note: String::new(), cooldown_secs: 300, last_triggered_ts: 0 },
            AlertRule { id: "3".into(), symbol: "600519".into(), name: "贵州茅台".into(), kind: AlertKind::SignalBuy, threshold: 6.0, enabled: true, triggered: false, triggered_at: String::new(), created_at: String::new(), note: String::new(), cooldown_secs: 0, last_triggered_ts: 0 },
        ];
        let mut quotes = HashMap::new();
        quotes.insert("600519".into(), quote("600519", 1530.0, 0.5, 1.2));
        let mut signals = HashMap::new();
        signals.insert("600519".into(), SignalSummary { symbol: "600519".into(), buy_score: 7, verdict: "买入信号".into(), ..Default::default() });
        let events = check_rules(&mut rules, &quotes, &signals, "2026-12-23 10:00:00");
        assert_eq!(events.len(), 2);
        assert!(rules[0].triggered);
        assert!(!rules[1].triggered);
        assert!(rules[2].triggered);
        // 再次检查不重复触发
        let again = check_rules(&mut rules, &quotes, &signals, "2026-12-23 10:01:00");
        assert!(again.is_empty());
        // 冷却期结束后，带冷却的规则可再次触发；一次性规则不再触发
        let later = check_rules(&mut rules, &quotes, &signals, "2026-12-23 10:06:00");
        assert_eq!(later.len(), 1);
        assert_eq!(later[0].rule_id, "1");
    }
}
