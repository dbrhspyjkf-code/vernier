//! 本地持久化：JSON 文件（原子写入），零数据库依赖，便携友好。
//!
//! 存储结构：
//! - settings.json        主题/自选/LLM/数据模式/端口
//! - ledger.json          交易流水与初始资金
//! - journal.json         交易日志 + 明日验证
//! - decisions.json       多智能体决策记录（绩效跟踪）
//! - research/*.json      深度研究报告归档
//! - reports/*.md         深度研究报告 Markdown
//! - local-api.json       本地 API/MCP 端口与令牌

use crate::config::Settings;
use crate::domain::{AgentAnalysis, DecisionRecord, JournalEntry, ResearchReport, TradeRecord, VerificationItem};
use crate::util::{now_ts, Lcg};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LedgerData {
    pub initial_cash: f64,
    pub trades: Vec<TradeRecord>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct JournalData {
    pub entries: Vec<JournalEntry>,
    pub verifications: Vec<VerificationItem>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LocalApiInfo {
    pub port: u16,
    pub token: String,
    pub read_only: bool,
    pub started_at: String,
}

pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let _ = fs::create_dir_all(&root);
        let _ = fs::create_dir_all(root.join("research"));
        let _ = fs::create_dir_all(root.join("reports"));
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    fn read<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        match fs::read_to_string(self.path(name)) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => T::default(),
        }
    }

    fn write<T: Serialize + ?Sized>(&self, name: &str, value: &T) {
        let path = self.path(name);
        let tmp = path.with_extension("json.tmp");
        if let Ok(text) = serde_json::to_string_pretty(value) {
            if fs::write(&tmp, text).is_ok() && fs::rename(&tmp, &path).is_err() {
                let _ = fs::remove_file(&path);
                let _ = fs::rename(&tmp, &path);
            }
        }
    }

    pub fn settings(&self) -> Settings {
        let mut s: Settings = self.read("settings.json");
        if s.watchlist.is_empty() {
            s.watchlist = Settings::default().watchlist;
        }
        if s.theme.is_empty() {
            s.theme = "dark".into();
        }
        if s.api_port == 0 {
            s.api_port = 32170;
        }
        if s.llm.model.is_empty() {
            s.llm = crate::llm::LlmConfig::default();
        }
        s
    }

    pub fn save_settings(&self, settings: &Settings) {
        self.write("settings.json", settings);
    }

    pub fn ledger(&self, default_cash: f64) -> LedgerData {
        let mut l: LedgerData = self.read("ledger.json");
        if l.initial_cash <= 0.0 {
            l.initial_cash = if default_cash > 0.0 { default_cash } else { 100_000.0 };
        }
        l
    }

    pub fn save_ledger(&self, ledger: &LedgerData) {
        self.write("ledger.json", ledger);
    }

    pub fn journal(&self) -> JournalData {
        self.read("journal.json")
    }

    pub fn save_journal(&self, data: &JournalData) {
        self.write("journal.json", data);
    }

    pub fn decisions(&self) -> Vec<DecisionRecord> {
        self.read("decisions.json")
    }

    pub fn save_decisions(&self, list: &[DecisionRecord]) {
        self.write("decisions.json", list);
    }

    pub fn save_research(&self, report: &ResearchReport) -> PathBuf {
        let safe = format!("{}_{}", report.symbol, chrono::Local::now().format("%Y%m%d_%H%M%S"));
        let json_path = self.root.join("research").join(format!("{safe}.json"));
        let _ = fs::write(&json_path, serde_json::to_string_pretty(report).unwrap_or_default());
        let md_path = self.root.join("reports").join(format!("{safe}.md"));
        let _ = fs::write(&md_path, &report.report_md);
        md_path
    }

    pub fn list_research(&self) -> Vec<ResearchReport> {
        let mut out = Vec::new();
        if let Ok(rd) = fs::read_dir(self.root.join("research")) {
            for entry in rd.flatten() {
                if entry.path().extension().map(|e| e == "json").unwrap_or(false) {
                    if let Ok(text) = fs::read_to_string(entry.path()) {
                        if let Ok(r) = serde_json::from_str::<ResearchReport>(&text) {
                            out.push(r);
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        out
    }

    pub fn save_agents(&self, analysis: &AgentAnalysis) {
        let mut list = self.list_agents();
        list.retain(|a| !(a.symbol == analysis.symbol && a.generated_at == analysis.generated_at));
        list.insert(0, analysis.clone());
        list.truncate(50);
        self.write("agents.json", &list);
    }

    pub fn list_agents(&self) -> Vec<AgentAnalysis> {
        self.read("agents.json")
    }

    pub fn chat(&self) -> Vec<crate::ai::ChatTurn> {
        self.read("chat.json")
    }

    pub fn save_chat(&self, messages: &[crate::ai::ChatTurn]) {
        self.write("chat.json", messages);
    }

    pub fn alerts(&self) -> Vec<crate::alert::AlertRule> {
        self.read("alerts.json")
    }

    pub fn save_alerts(&self, rules: &[crate::alert::AlertRule]) {
        self.write("alerts.json", rules);
    }

    pub fn alert_events(&self) -> Vec<crate::alert::AlertEvent> {
        self.read("alert_events.json")
    }

    pub fn save_alert_events(&self, events: &[crate::alert::AlertEvent]) {
        self.write("alert_events.json", events);
    }

    pub fn local_api_info(&self) -> Option<LocalApiInfo> {
        let text = fs::read_to_string(self.path("local-api.json")).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn save_local_api_info(&self, info: &LocalApiInfo) {
        self.write("local-api.json", info);
    }

    /// 生成并持久化本地 API 令牌（首次启动时，类似 go-stock 的 local-api.json）。
    pub fn ensure_api_token(&self) -> (u16, String) {
        let settings = self.settings();
        if let Some(info) = self.local_api_info() {
            if info.port == settings.api_port && !info.token.is_empty() {
                return (info.port, info.token);
            }
        }
        let mut seed = (now_ts() as u64) ^ ((std::process::id() as u64) << 32);
        let mut rnd = Lcg::new(seed.max(1));
        let alphabet = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
        let mut token = String::new();
        for _ in 0..32 {
            seed = rnd.next_u64();
            token.push(alphabet[(seed % alphabet.len() as u64) as usize] as char);
        }
        let info = LocalApiInfo {
            port: settings.api_port,
            token: token.clone(),
            read_only: true,
            started_at: crate::util::now_str(),
        };
        self.save_local_api_info(&info);
        (info.port, token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_and_journal_roundtrip() {
        let dir = std::env::temp_dir().join(format!("atw_test_{}", crate::util::now_ts()));
        let store = Store::new(&dir);
        let mut s = store.settings();
        assert_eq!(s.theme, "dark");
        assert!(!s.watchlist.is_empty());
        s.theme = "light".into();
        s.watchlist.push("000001".into());
        store.save_settings(&s);
        let s2 = store.settings();
        assert_eq!(s2.theme, "light");
        assert!(s2.watchlist.contains(&"000001".to_string()));
        let (port, token) = store.ensure_api_token();
        assert!(port > 0 && token.len() == 32);
        let info = store.local_api_info().unwrap();
        assert_eq!(info.token, token);
        let mut j = JournalData::default();
        j.entries.push(JournalEntry { id: "x".into(), ..Default::default() });
        store.save_journal(&j);
        assert_eq!(store.journal().entries.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
