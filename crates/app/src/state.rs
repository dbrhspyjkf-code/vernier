//! 应用状态：按页面拆分（单一职责），共享真实行情服务与主题设置。

use crate::chart::{KlineGeom, KlineSub};
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, SharedString};
use atw_core::ai::{ChatTurn, NlScreenPlan};
use atw_core::alert::{AlertEvent, AlertRule};
use atw_core::config::Settings;
use atw_core::domain::*;
use atw_core::factor_lab::FactorRow;
use atw_core::providers::service::{MarketService, StockContext};
use atw_core::review::ReviewSnapshot;
use atw_core::screener::ScreenSummary;
use atw_core::storage::{JournalData, LedgerData, LocalApiInfo, Store};
use atw_core::workflows::PortfolioCheck;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Stock,
    News,
    Screen,
    Ai,
    Signal,
    Quant,
    Agents,
    Research,
    Review,
    Portfolio,
    Settings,
}

impl Page {
    pub const ALL: [Page; 12] = [
        Page::Dashboard,
        Page::Stock,
        Page::News,
        Page::Screen,
        Page::Ai,
        Page::Signal,
        Page::Quant,
        Page::Agents,
        Page::Research,
        Page::Review,
        Page::Portfolio,
        Page::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Page::Dashboard => "行情总览",
            Page::Stock => "个股行情",
            Page::News => "资讯中心",
            Page::Screen => "智能选股",
            Page::Ai => "AI 助手",
            Page::Signal => "信号预警",
            Page::Quant => "量化工坊",
            Page::Agents => "多智能体",
            Page::Research => "深度研究",
            Page::Review => "短线复盘",
            Page::Portfolio => "持仓日志",
            Page::Settings => "系统设置",
        }
    }

    /// 侧边栏分组（同花顺式：行情 / 决策 / 研究 / 量化 / 交易 / 系统）。
    pub fn group(self) -> &'static str {
        match self {
            Page::Dashboard | Page::Stock | Page::News => "行情",
            Page::Screen | Page::Ai | Page::Signal => "决策",
            Page::Agents | Page::Research | Page::Review => "研究",
            Page::Quant => "量化",
            Page::Portfolio => "交易",
            Page::Settings => "系统",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StockTab {
    Overview,
    Indicators,
    Flow,
    F10,
    News,
    Signals,
    Decisions,
}

impl StockTab {
    pub const ALL: [StockTab; 7] = [
        StockTab::Overview,
        StockTab::Indicators,
        StockTab::Flow,
        StockTab::F10,
        StockTab::News,
        StockTab::Signals,
        StockTab::Decisions,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StockTab::Overview => "行情",
            StockTab::Indicators => "技术指标",
            StockTab::Flow => "资金筹码",
            StockTab::F10 => "财务",
            StockTab::News => "资讯研报",
            StockTab::Signals => "信号",
            StockTab::Decisions => "决策",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum QuantTab {
    Backtest,
    Strategies,
    Factors,
    Rl,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NewsTab {
    Fast,
    Announcements,
    Reports,
    Lhb,
}

#[derive(Clone, Debug, Default)]
pub struct DashboardData {
    pub indices: Vec<Quote>,
    pub watch_quotes: Vec<Quote>,
    pub movers_up: Vec<StockSnapshot>,
    pub movers_down: Vec<StockSnapshot>,
    pub hot_amount: Vec<StockSnapshot>,
    pub pools: LimitPools,
    pub themes: Vec<ThemeInfo>,
    pub boards: Vec<BoardInfo>,
    pub news: Vec<NewsItem>,
    pub lhb: Vec<LhbItem>,
    pub emotion: EmotionSnapshot,
    pub up_count: u32,
    pub down_count: u32,
    pub flat_count: u32,
    pub total_amount: f64,
    pub updated_at: String,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SignalItem {
    pub symbol: String,
    pub name: String,
    pub price: f64,
    pub change_pct: f64,
    pub signal: SignalSummary,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct SignalState {
    pub items: Vec<SignalItem>,
    pub rules: Vec<AlertRule>,
    pub events: Vec<AlertEvent>,
    pub loading: bool,
    pub ran: bool,
    pub error: Option<String>,
    pub alert_kind: usize,
}

#[derive(Default)]
pub struct DashboardState {
    pub data: Option<DashboardData>,
    pub loading: bool,
    pub error: Option<String>,
}

pub struct StockState {
    pub symbol: String,
    pub period: Period,
    pub ctx: Option<StockContext>,
    pub chart_bars: Vec<Bar>,
    pub chart_ma: (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>),
    pub chart_range: usize,
    pub chart_sub: KlineSub,
    pub chart_hover: Option<usize>,
    pub chart_geom: Arc<Mutex<KlineGeom>>,
    pub chart_loading: bool,
    pub live_refreshing: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub tab: StockTab,
    pub ai_comment: Option<String>,
    pub ai_loading: bool,
    pub ai_error: Option<String>,
}

impl Default for StockState {
    fn default() -> Self {
        Self {
            symbol: "600519".into(),
            period: Period::Daily,
            ctx: None,
            chart_bars: Vec::new(),
            chart_ma: (Vec::new(), Vec::new(), Vec::new(), Vec::new()),
            chart_range: 120,
            chart_sub: KlineSub::Macd,
            chart_hover: None,
            chart_geom: Arc::new(Mutex::new(KlineGeom::default())),
            chart_loading: false,
            live_refreshing: false,
            loading: false,
            error: None,
            tab: StockTab::Overview,
            ai_comment: None,
            ai_loading: false,
            ai_error: None,
        }
    }
}

#[derive(Default)]
pub struct ScreenState {
    pub strategy: String,
    pub picks: Vec<ScreenPick>,
    pub summary: Option<ScreenSummary>,
    pub running: bool,
    pub ran: bool,
    pub error: Option<String>,
    pub last_label: String,
}

#[derive(Default)]
pub struct QuantState {
    pub tab: Option<QuantTab>,
    pub strategy: String,
    pub use_watchlist: bool,
    pub liquid_count: usize,
    pub report: Option<BacktestReport>,
    pub running: bool,
    pub error: Option<String>,
    pub rl: Option<RlReport>,
    pub rl_running: bool,
    pub rl_error: Option<String>,
    pub episodes: u32,
    pub factor_rows: Vec<FactorRow>,
    pub factor_loading: bool,
    pub factor_error: Option<String>,
    pub factor_symbol: String,
}

pub struct AgentsState {
    pub symbol: String,
    pub analysis: Option<AgentAnalysis>,
    pub perf: Option<PerformanceStats>,
    pub history: Vec<AgentAnalysis>,
    pub running: bool,
    pub error: Option<String>,
    pub use_llm: bool,
}

impl Default for AgentsState {
    fn default() -> Self {
        Self { symbol: "600519".into(), analysis: None, perf: None, history: Vec::new(), running: false, error: None, use_llm: true }
    }
}

pub struct ResearchState {
    pub symbol: String,
    pub report: Option<ResearchReport>,
    pub history: Vec<ResearchReport>,
    pub running: bool,
    pub error: Option<String>,
    pub use_llm: bool,
}

impl Default for ResearchState {
    fn default() -> Self {
        Self { symbol: "600519".into(), report: None, history: Vec::new(), running: false, error: None, use_llm: true }
    }
}

pub struct ReviewState {
    pub tab: usize,
    pub snapshot: Option<ReviewSnapshot>,
    pub journal: JournalData,
    pub playbook_stats: Vec<(String, usize, f64, f64)>,
    pub sentiment_stats: Vec<(String, usize, f64)>,
    pub loading: bool,
    pub error: Option<String>,
    pub playbook_idx: usize,
    pub side_buy: bool,
    pub ai_comment: Option<String>,
    pub ai_running: bool,
    pub ai_error: Option<String>,
}

impl Default for ReviewState {
    fn default() -> Self {
        Self {
            tab: 0,
            snapshot: None,
            journal: JournalData::default(),
            playbook_stats: Vec::new(),
            sentiment_stats: Vec::new(),
            loading: false,
            error: None,
            playbook_idx: 0,
            side_buy: true,
            ai_comment: None,
            ai_running: false,
            ai_error: None,
        }
    }
}

pub struct PortfolioState {
    pub tab: usize,
    pub check: Option<PortfolioCheck>,
    pub ledger: LedgerData,
    pub loading: bool,
    pub error: Option<String>,
    pub side_buy: bool,
    pub playbook_idx: usize,
    pub ai_comment: Option<String>,
    pub ai_running: bool,
    pub ai_error: Option<String>,
}

impl Default for PortfolioState {
    fn default() -> Self {
        Self { tab: 0, check: None, ledger: LedgerData::default(), loading: false, error: None, side_buy: true, playbook_idx: 0, ai_comment: None, ai_running: false, ai_error: None }
    }
}

#[derive(Default)]
pub struct NewsState {
    pub tab: Option<NewsTab>,
    pub fast: Vec<NewsItem>,
    pub announcements: Vec<NewsItem>,
    pub reports: Vec<ResearchReportItem>,
    pub lhb: Vec<LhbItem>,
    pub loading: bool,
    pub error: Option<String>,
    pub report_kind: String,
    pub reports_loaded_kind: String,
}

pub struct AiState {
    pub messages: Vec<ChatTurn>,
    pub sending: bool,
    pub error: Option<String>,
    pub nl_plan: Option<NlScreenPlan>,
    pub nl_picks: Vec<ScreenPick>,
    pub nl_summary: Option<ScreenSummary>,
    pub nl_running: bool,
    pub nl_error: Option<String>,
    pub nl_ai_rerank: bool,
    pub nl_ran: bool,
}

impl Default for AiState {
    fn default() -> Self {
        Self {
            messages: Vec::new(),
            sending: false,
            error: None,
            nl_plan: None,
            nl_picks: Vec::new(),
            nl_summary: None,
            nl_running: false,
            nl_error: None,
            nl_ai_rerank: true,
            nl_ran: false,
        }
    }
}

#[derive(Default)]
pub struct SettingsState {
    pub tab: usize,
    pub testing_llm: bool,
    pub llm_test_result: Option<String>,
    pub llm_test_error: Option<String>,
    pub checking_sources: bool,
    pub source_message: Option<String>,
}

#[derive(Clone, Debug)]
pub enum InputEvent {
    Submit,
}

/// 轻量文本输入框实体（支持光标移动、选区全选、删除、粘贴、中文输入与回车提交）。
pub struct TextInput {
    pub value: String,
    pub placeholder: SharedString,
    pub password: bool,
    focus_handle: FocusHandle,
    id: u64,
    cursor: usize,
    select_all: bool,
}

impl EventEmitter<InputEvent> for TextInput {}

static INPUT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl TextInput {
    pub fn new(placeholder: impl Into<SharedString>, initial: impl Into<String>, password: bool, cx: &mut Context<Self>) -> Self {
        let value = initial.into();
        let cursor = value.len();
        Self { value, placeholder: placeholder.into(), password, focus_handle: cx.focus_handle(), id: INPUT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed), cursor, select_all: false }
    }

    pub fn text(&self) -> String {
        self.value.trim().to_string()
    }

    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.value = text.into();
        self.cursor = self.value.len();
        self.select_all = false;
        cx.notify();
    }

    fn cursor_pos(&self) -> usize {
        let mut c = self.cursor.min(self.value.len());
        while !self.value.is_char_boundary(c) {
            c -= 1;
        }
        c
    }

    fn prev_boundary(&self, idx: usize) -> usize {
        self.value[..idx].char_indices().next_back().map(|(i, _)| i).unwrap_or(0)
    }

    fn next_boundary(&self, idx: usize) -> usize {
        self.value[idx..].chars().next().map(|c| idx + c.len_utf8()).unwrap_or(self.value.len())
    }

    fn insert_text(&mut self, text: &str) {
        if self.select_all {
            self.value.clear();
            self.cursor = 0;
            self.select_all = false;
        }
        let pos = self.cursor_pos();
        self.value.insert_str(pos, text);
        self.cursor = pos + text.len();
    }

    pub fn on_key_down(&mut self, event: &gpui::KeyDownEvent, _window: &mut gpui::Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let ctrl = event.keystroke.modifiers.control;
        if ctrl && key == "a" {
            self.select_all = !self.value.is_empty();
            self.cursor = self.value.len();
            cx.notify();
            return;
        }
        if ctrl && key == "v" {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                let clean: String = text.trim().chars().filter(|c| !c.is_control()).collect();
                self.insert_text(&clean);
                cx.notify();
            }
            return;
        }
        if key == "enter" {
            cx.emit(InputEvent::Submit);
            return;
        }
        if key == "backspace" {
            if self.select_all {
                self.value.clear();
                self.cursor = 0;
                self.select_all = false;
            } else {
                let pos = self.cursor_pos();
                if pos > 0 {
                    let prev = self.prev_boundary(pos);
                    self.value.drain(prev..pos);
                    self.cursor = prev;
                }
            }
            cx.notify();
            return;
        }
        if key == "delete" {
            if self.select_all {
                self.value.clear();
                self.cursor = 0;
                self.select_all = false;
            } else {
                let pos = self.cursor_pos();
                if pos < self.value.len() {
                    let next = self.next_boundary(pos);
                    self.value.drain(pos..next);
                    self.cursor = pos;
                }
            }
            cx.notify();
            return;
        }
        if key == "left" {
            self.cursor = self.prev_boundary(self.cursor_pos());
            self.select_all = false;
            cx.notify();
            return;
        }
        if key == "right" {
            self.cursor = self.next_boundary(self.cursor_pos());
            self.select_all = false;
            cx.notify();
            return;
        }
        if key == "home" {
            self.cursor = 0;
            self.select_all = false;
            cx.notify();
            return;
        }
        if key == "end" {
            self.cursor = self.value.len();
            self.select_all = false;
            cx.notify();
            return;
        }
        if let Some(ch) = event.keystroke.key_char.as_ref() {
            if !ctrl && !event.keystroke.modifiers.platform {
                let clean: String = ch.chars().filter(|c| !c.is_control()).collect();
                if !clean.is_empty() {
                    self.insert_text(&clean);
                    cx.notify();
                }
            }
        }
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl gpui::Render for TextInput {
    fn render(&mut self, _window: &mut gpui::Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        use gpui::prelude::*;
        use gpui::{div, px};
        let theme = cx.try_global::<crate::theme::ThemeGlobal>().map(|g| g.0).unwrap_or_else(crate::theme::Theme::dark);
        let display: String = if self.password { "•".repeat(self.value.chars().count()) } else { self.value.clone() };
        let focused = self.focus_handle.is_focused(_window);
        let cursor = self.cursor_pos();
        let cursor_chars = self.value[..cursor].chars().count();
        let mut content = div().flex().flex_row().items_center().min_w(px(0.)).overflow_hidden();
        if focused && !display.is_empty() && self.select_all {
            content = content.child(
                div()
                    .px(px(1.))
                    .rounded(px(3.))
                    .bg(gpui::rgb(theme.accent_soft))
                    .text_color(gpui::rgb(theme.text))
                    .whitespace_nowrap()
                    .child(display.clone()),
            );
        } else if focused {
            let split = display.char_indices().nth(cursor_chars).map(|(i, _)| i).unwrap_or(display.len());
            let (before, after) = display.split_at(split);
            if !before.is_empty() {
                content = content.child(div().text_color(gpui::rgb(theme.text)).whitespace_nowrap().child(before.to_string()));
            }
            content = content.child(div().w(px(1.5)).h(px(14.)).rounded(px(99.)).bg(gpui::rgb(theme.accent)));
            if !after.is_empty() {
                content = content.child(div().text_color(gpui::rgb(theme.text)).whitespace_nowrap().child(after.to_string()));
            }
            if display.is_empty() {
                content = content.child(div().text_color(gpui::rgb(theme.muted)).whitespace_nowrap().child(self.placeholder.clone()));
            }
        } else if display.is_empty() {
            content = content.child(div().text_color(gpui::rgb(theme.muted)).whitespace_nowrap().child(self.placeholder.clone()));
        } else {
            content = content.child(div().text_color(gpui::rgb(theme.text)).whitespace_nowrap().child(display.clone()));
        }
        div()
            .id(gpui::SharedString::from(format!("ti-{}", self.id)))
            .track_focus(&self.focus_handle)
            .cursor(gpui::CursorStyle::IBeam)
            .w_full()
            .px(px(9.))
            .py(px(5.5))
            .rounded(px(8.))
            .bg(gpui::rgb(if focused { theme.surface } else { theme.surface2 }))
            .border_1()
            .border_color(gpui::rgb(if focused { theme.accent } else { theme.border_soft }))
            .text_size(px(12.))
            .overflow_hidden()
            .on_click(cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                window.focus(&this.focus_handle);
                this.cursor = this.value.len();
                this.select_all = false;
                cx.notify();
            }))
            .on_key_down(cx.listener(Self::on_key_down))
            .child(content)
    }
}


pub struct AtwApp {
    pub store: Arc<Store>,
    pub svc: Arc<MarketService>,
    pub settings: Settings,
    pub page: Page,
    pub nav_seq: u64,
    pub _subscriptions: Vec<gpui::Subscription>,
    pub toast: Option<String>,
    pub api_info: Option<LocalApiInfo>,
    pub service_started: bool,
    pub dash: DashboardState,
    pub signal: SignalState,
    pub stock: StockState,
    pub screen: ScreenState,
    pub quant: QuantState,
    pub agents: AgentsState,
    pub research: ResearchState,
    pub review: ReviewState,
    pub portfolio: PortfolioState,
    pub news: NewsState,
    pub ai: AiState,
    pub settings_state: SettingsState,
    pub tick_seconds: i64,
    pub source_statuses: Vec<SourceStatus>,
    // 输入框
    pub search_input: Entity<TextInput>,
    pub stock_input: Entity<TextInput>,
    pub agents_input: Entity<TextInput>,
    pub research_input: Entity<TextInput>,
    pub journal_symbol_input: Entity<TextInput>,
    pub journal_plan_input: Entity<TextInput>,
    pub trade_symbol_input: Entity<TextInput>,
    pub trade_price_input: Entity<TextInput>,
    pub trade_qty_input: Entity<TextInput>,
    pub llm_base_input: Entity<TextInput>,
    pub llm_key_input: Entity<TextInput>,
    pub llm_model_input: Entity<TextInput>,
    pub llm_proxy_input: Entity<TextInput>,
    pub proxy_input: Entity<TextInput>,
    pub refresh_input: Entity<TextInput>,
    pub history_days_input: Entity<TextInput>,
    pub api_port_input: Entity<TextInput>,
    pub alert_symbol_input: Entity<TextInput>,
    pub alert_threshold_input: Entity<TextInput>,
    pub ai_input: Entity<TextInput>,
    pub nl_input: Entity<TextInput>,
    pub factor_input: Entity<TextInput>,
    pub strategy_input: Entity<TextInput>,
    pub sensitivity: atw_core::signal::Sensitivity,
}

pub fn make_input(cx: &mut Context<AtwApp>, placeholder: &str, initial: &str, password: bool) -> Entity<TextInput> {
    let placeholder = placeholder.to_string();
    let initial = initial.to_string();
    cx.new(move |cx| TextInput::new(placeholder, initial, password, cx))
}
