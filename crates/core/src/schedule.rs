//! 本地定时任务：持久化任务清单、按间隔判断到期、记录最近运行结果。
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ScheduledTask {
    pub id: String,
    pub name: String,
    /// resolve_decisions | review_refresh | history_sync
    pub kind: String,
    pub interval_secs: u64,
    pub enabled: bool,
    #[serde(default)]
    pub last_run_ts: i64,
    #[serde(default)]
    pub last_run_at: String,
    #[serde(default)]
    pub last_status: String,
    #[serde(default)]
    pub last_message: String,
    #[serde(default)]
    pub last_duration_ms: u64,
}

pub fn default_tasks() -> Vec<ScheduledTask> {
    vec![
        ScheduledTask {
            id: "resolve_decisions".into(),
            name: "结算历史决策（5 日收益）".into(),
            kind: "resolve_decisions".into(),
            interval_secs: 3600,
            enabled: true,
            ..Default::default()
        },
        ScheduledTask {
            id: "review_refresh".into(),
            name: "刷新短线复盘快照".into(),
            kind: "review_refresh".into(),
            interval_secs: 900,
            enabled: false,
            ..Default::default()
        },
        ScheduledTask {
            id: "history_sync".into(),
            name: "同步全市场历史日线".into(),
            kind: "history_sync".into(),
            interval_secs: 3600,
            enabled: false,
            ..Default::default()
        },
    ]
}

pub fn normalize_tasks(mut tasks: Vec<ScheduledTask>) -> Vec<ScheduledTask> {
    if tasks.is_empty() {
        return default_tasks();
    }
    for d in default_tasks() {
        if !tasks.iter().any(|t| t.kind == d.kind) {
            tasks.push(d);
        }
    }
    tasks
}

pub fn due_tasks(tasks: &[ScheduledTask], now_ts: i64) -> Vec<String> {
    tasks
        .iter()
        .filter(|t| t.enabled && t.interval_secs > 0 && now_ts.saturating_sub(t.last_run_ts) >= t.interval_secs as i64)
        .map(|t| t.id.clone())
        .collect()
}

pub fn record_run(tasks: &mut [ScheduledTask], id: &str, status: &str, message: &str, now_ts: i64, duration_ms: u64) -> bool {
    if let Some(t) = tasks.iter_mut().find(|t| t.id == id) {
        t.last_run_ts = now_ts;
        t.last_run_at = crate::util::now_str();
        t.last_status = status.to_string();
        t.last_message = message.chars().take(240).collect();
        t.last_duration_ms = duration_ms;
        true
    } else {
        false
    }
}

pub fn toggle(tasks: &mut [ScheduledTask], id: &str) -> Option<bool> {
    let t = tasks.iter_mut().find(|t| t.id == id)?;
    t.enabled = !t.enabled;
    Some(t.enabled)
}

pub fn set_interval(tasks: &mut [ScheduledTask], id: &str, interval_secs: u64) -> bool {
    if let Some(t) = tasks.iter_mut().find(|t| t.id == id) {
        t.interval_secs = interval_secs.max(60);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_logic_and_record_run() {
        let mut tasks = default_tasks();
        let now = 1_000_000;
        let due = due_tasks(&tasks, now);
        assert_eq!(due, vec!["resolve_decisions".to_string()]);
        assert!(record_run(&mut tasks, "resolve_decisions", "ok", "结算 1 条", now, 120));
        assert!(due_tasks(&tasks, now + 10).is_empty());
        assert_eq!(due_tasks(&tasks, now + 3600), vec!["resolve_decisions".to_string()]);
        assert_eq!(toggle(&mut tasks, "review_refresh"), Some(true));
        assert!(due_tasks(&tasks, now).contains(&"review_refresh".to_string()));
        assert!(set_interval(&mut tasks, "review_refresh", 5));
        assert_eq!(tasks.iter().find(|t| t.id == "review_refresh").unwrap().interval_secs, 60);
    }

    #[test]
    fn normalize_keeps_custom_and_adds_defaults() {
        let custom = vec![ScheduledTask { id: "custom".into(), kind: "resolve_decisions".into(), enabled: true, interval_secs: 120, ..Default::default() }];
        let out = normalize_tasks(custom);
        assert_eq!(out.len(), 3);
        assert!(out.iter().any(|t| t.id == "custom"));
    }
}
