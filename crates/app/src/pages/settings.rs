//! 系统设置：左侧分类导航 + 右侧表单（通用/外观/行情/数据/AI/API-MCP/通知/快捷键/隐私/关于）。

use crate::icons::{icon, Icon};
use crate::state::AtwApp;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use atw_core::signal::Sensitivity;

impl AtwApp {
    pub fn page_settings(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(12.)).w_full();
        root = root.child(page_title(t, "系统设置", "", None));

        let tab = self.settings_state.tab.min(9);
        let query = self.settings_search_input.read(cx).text().trim().to_lowercase();
        let cats: [(usize, &str, Icon, &str); 10] = [
            (0, "通用", Icon::Settings, "自动刷新 信号 敏感度 间隔 通用"),
            (1, "外观", Icon::Sun, "主题 浅色 深色 外观"),
            (2, "行情", Icon::Activity, "代理 行情 数据源 连接 健康"),
            (3, "数据", Icon::Database, "历史 数据库 sqlite 同步 K线 缓存"),
            (4, "AI 模型", Icon::Sparkles, "deepseek api key 模型 连接 测试"),
            (5, "API / MCP", Icon::Zap, "api mcp 端口 端点 本地服务"),
            (6, "通知", Icon::Bell, "预警 通知 规则 提醒"),
            (7, "快捷键", Icon::Keyboard, "快捷键 键盘 搜索 ctrl k"),
            (8, "隐私", Icon::Info, "隐私 本地 数据 清理 缓存 目录"),
            (9, "关于", Icon::Star, "关于 版本 更新 github releases"),
        ];
        let mut nav = div().flex().flex_col().gap(px(2.)).w_full();
        for (id, label, ic, keys) in cats {
            if !query.is_empty() && !format!("{} {}", label, keys).to_lowercase().contains(&query) {
                continue;
            }
            let active = tab == id;
            nav = nav.child(
                div()
                    .id(eid(format!("set-tab-{id}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .w_full()
                    .h(px(32.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .bg(rgb(if active { t.accent_soft } else { t.surface }))
                    .hover(move |s| s.bg(rgb(if active { t.accent_soft } else { t.surface2 })))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.settings_state.tab = id;
                        cx.notify();
                    }))
                    .child(icon(t, ic, 15.0, if active { t.accent_text } else { t.muted }))
                    .child(div().text_size(px(12.5)).font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL }).text_color(rgb(if active { t.accent_text } else { t.muted })).child(label)),
            );
        }
        let search_box = div().flex().flex_row().items_center().gap(px(6.)).px(px(8.)).h(px(32.)).rounded(px(7.))
            .bg(rgb(t.surface2)).border_1().border_color(rgb(t.border))
            .child(icon(t, Icon::Search, 14.0, t.muted))
            .child(div().flex_1().min_w(px(0.)).child(self.settings_search_input.clone()));
        let nav_card = div().flex().flex_col().gap(px(6.)).w(px(168.)).flex_none().p(px(8.)).rounded(px(8.)).bg(rgb(t.surface)).border_1().border_color(rgb(t.border))
            .child(search_box)
            .child(nav);

        let search_items: [(&str, &str, usize); 24] = [
            ("通用", "自动刷新间隔", 0),
            ("通用", "信号敏感度（敏感 / 标准 / 严格）", 0),
            ("外观", "主题：浅色 / 深色", 1),
            ("外观", "主题预览", 1),
            ("行情", "HTTP 代理", 2),
            ("行情", "数据源健康与延迟", 2),
            ("数据", "历史 K 线保留天数", 3),
            ("数据", "同步全市场历史 K 线", 3),
            ("数据", "SQLite 行情数据库", 3),
            ("AI 模型", "DeepSeek API Key", 4),
            ("AI 模型", "Base URL / 模型 / 代理", 4),
            ("AI 模型", "测试 DeepSeek 连接", 4),
            ("API / MCP", "本地 API 端口", 5),
            ("API / MCP", "REST 端点", 5),
            ("API / MCP", "MCP 配置", 5),
            ("通知", "预警规则与触发记录", 6),
            ("快捷键", "Ctrl + K 全局搜索", 7),
            ("快捷键", "键盘快捷键一览", 7),
            ("隐私", "数据目录 / settings.json", 8),
            ("隐私", "清理磁盘缓存", 8),
            ("关于", "当前版本", 9),
            ("关于", "检查更新", 9),
            ("关于", "GitHub Releases", 9),
            ("关于", "开源协议 MIT", 9),
        ];

        let mut content = div().flex().flex_col().gap(px(12.)).flex_1().min_w(px(0.));
        if !query.is_empty() {
            let matches: Vec<&(&str, &str, usize)> = search_items
                .iter()
                .filter(|(cat, item, _)| format!("{} {}", cat, item).to_lowercase().contains(&query))
                .collect();
            let mut list = div().flex().flex_col().gap(px(2.)).w_full();
            if matches.is_empty() {
                list = list.child(empty_state(t, &format!("没有找到与“{}”相关的设置项", query)));
            }
            for (i, (cat, item, tab_id)) in matches.iter().enumerate() {
                let target = *tab_id;
                list = list.child(
                    div().id(eid(format!("set-search-{i}"))).flex().flex_row().items_center().gap(px(10.)).w_full().px(px(10.)).py(px(8.)).rounded(px(7.))
                        .cursor_pointer().when(i % 2 == 1, |d| d.bg(rgb(t.row_alt))).hover(move |s| s.bg(rgb(t.surface2)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.settings_state.tab = target;
                            this.settings_search_input.update(cx, |inp, cx| inp.set_text("", cx));
                            cx.notify();
                        }))
                        .child(tag(t, *cat, t.accent))
                        .child(div().flex_1().text_size(px(12.5)).text_color(rgb(t.text)).child(*item))
                        .child(icon(t, Icon::ChevronRight, 14.0, t.faint)),
                );
            }
            content = content.child(card(t).child(section_header(t, &format!("搜索设置：{} 项匹配", matches.len()), None)).child(list));
            return root.child(div().flex().flex_row().gap(px(12.)).items_start().w_full().child(nav_card).child(content));
        }

        let mut content = div().flex().flex_col().gap(px(12.)).flex_1().min_w(px(0.));
        match tab {
            0 => {
                let drag = div().flex().flex_row().items_center().gap(px(8.)).flex_wrap();
                let mut seg = seg_group(t);
                seg = seg
                    .child(seg_btn(t, "set-sens-sensitive", "敏感 5路", self.sensitivity == Sensitivity::Sensitive).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_sensitivity(Sensitivity::Sensitive, cx))))
                    .child(seg_btn(t, "set-sens-standard", "标准 8路", self.sensitivity == Sensitivity::Standard).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_sensitivity(Sensitivity::Standard, cx))))
                    .child(seg_btn(t, "set-sens-strict", "严格 9路", self.sensitivity == Sensitivity::Strict).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_sensitivity(Sensitivity::Strict, cx))));
                content = content.child(
                    card(t)
                        .child(section_header(t, "通用", None))
                        .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                            .child(div().w(px(220.)).child(field(t, "自动刷新间隔（秒，0 关闭）", self.refresh_input.clone())))
                            .child(btn_icon(t, "set-conn-save", Icon::Check, "保存", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_connection_settings(cx)))))
                        .child(div().flex().flex_row().items_center().gap(px(8.)).flex_wrap()
                            .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child("信号敏感度"))
                            .child(seg)
                            .child(div().text_size(px(10.5)).text_color(rgb(t.faint)).child("控制买卖信号路线数量；敏感模式更早触发，严格模式要求更多确认。"))),
                );
                content = content.child(div().flex().flex_row().gap(px(8.)).child(drag));
            }
            1 => {
                let dark = self.settings.is_dark();
                let mut theme_seg = seg_group(t);
                theme_seg = theme_seg
                    .child(seg_btn(t, "set-theme-dark", "深色", dark).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { if !this.settings.is_dark() { this.toggle_theme(cx); } })))
                    .child(seg_btn(t, "set-theme-light", "浅色", !dark).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { if this.settings.is_dark() { this.toggle_theme(cx); } })));
                let themes = [("深色 · 石墨蓝黑", crate::theme::Theme::dark()), ("浅色 · 云灰白卡", crate::theme::Theme::light())];
                let mut previews = div().flex().flex_row().gap(px(10.)).flex_wrap().w_full();
                for (name, th) in themes {
                    previews = previews.child(
                        div().flex().flex_col().gap(px(6.)).w(px(220.)).p(px(8.)).rounded(px(8.)).bg(rgb(th.bg)).border_1().border_color(rgb(t.border))
                            .child(div().flex().flex_row().gap(px(5.)).h(px(54.))
                                .child(div().w(px(54.)).h_full().rounded(px(5.)).bg(rgb(th.surface)))
                                .child(div().flex().flex_col().gap(px(4.)).flex_1()
                                    .child(div().flex().flex_row().gap(px(4.)).h(px(16.)).child(div().flex_1().rounded(px(3.)).bg(rgb(th.accent))).child(div().w(px(28.)).rounded(px(3.)).bg(rgb(th.up))).child(div().w(px(28.)).rounded(px(3.)).bg(rgb(th.down))))
                                    .child(div().h(px(12.)).w_full().rounded(px(3.)).bg(rgb(th.surface)))
                                    .child(div().h(px(12.)).w(gpui::relative(0.7)).rounded(px(3.)).bg(rgb(th.surface2)))))
                            .child(div().text_size(px(11.)).text_color(rgb(th.text)).child(name)),
                    );
                }
                content = content.child(
                    card(t)
                        .child(section_header(t, "外观", None).child(theme_seg))
                        .child(previews),
                );
            }
            2 => {
                content = content.child(
                    card(t)
                        .child(section_header(t, "行情连接", None))
                        .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                            .child(field(t, "HTTP 代理（留空直连，如 http://127.0.0.1:7890）", self.proxy_input.clone()))
                            .child(btn_icon(t, "set-proxy-save", Icon::Check, "保存", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_connection_settings(cx))))),
                );
                let statuses = if self.source_statuses.is_empty() { self.svc.data_status() } else { self.source_statuses.clone() };
                let mut st_rows = div().flex().flex_col().gap(px(1.)).w_full();
                st_rows = st_rows.child(table_header(t, &[("数据源", 96.0, false), ("能力", 96.0, false), ("状态", 62.0, false), ("延迟ms", 66.0, false), ("最近成功", 144.0, false), ("最近错误", 0.0, true)]));
                for (i, st) in statuses.iter().enumerate() {
                    let cells = vec![
                        Cell::w(&st.name, 96.).bold(),
                        Cell::w(&st.capability, 96.).color(t.muted),
                        Cell::w(if st.ok { "正常" } else if st.last_error.is_empty() { "待探测" } else { "失败" }, 62.).color(if st.ok { t.good } else if st.last_error.is_empty() { t.muted } else { t.up }),
                        Cell::w(format!("{}", st.latency_ms), 66.),
                        Cell::w(if st.last_ok.is_empty() { "--".into() } else { st.last_ok.clone() }, 144.).color(t.muted),
                        Cell::flex(if st.last_error.is_empty() { "--".into() } else { st.last_error.chars().take(64).collect::<String>() }).color(t.muted),
                    ];
                    st_rows = st_rows.child(table_row(t, &cells, i % 2 == 1));
                }
                content = content.child(card(t)
                    .child(section_header(t, "数据源健康", None).child(btn_icon(t, "set-check-sources", Icon::Refresh, if self.settings_state.checking_sources { "检测中…" } else { "检测数据源" }, false, self.settings_state.checking_sources).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.check_sources(cx)))))
                    .when_some(self.settings_state.source_message.clone(), |d, m| d.child(banner(t, &m, t.accent)))
                    .child(st_rows));
            }
            3 => {
                let st = self.history_status.clone();
                let total = if st.running { st.total.max(st.done) } else { st.ok.max(st.stock_count) };
                let pct = if st.running && total > 0 {
                    (st.done as f64 / total as f64 * 100.0).min(100.0)
                } else if st.daily_bars > 0 {
                    100.0
                } else {
                    0.0
                };
                content = content.child(
                    card(t)
                        .child(div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
                            .child(div().flex().flex_row().items_center().gap(px(7.))
                                .child(icon(t, Icon::Database, 15.0, t.accent))
                                .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("历史行情数据库")))
                            .child(div().flex().flex_row().items_center().gap(px(6.))
                                .child(tag(t, "SQLite", t.muted))
                                .child(tag(t, if st.running { "同步中" } else { "就绪" }, if st.running { t.warn } else { t.good }))
                                .child(btn_icon(t, "history-sync", Icon::Download, if st.running { "同步中…" } else { "同步历史 K 线" }, false, st.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sync_history_now(cx))))))
                        .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                            .child(div().w(px(200.)).child(field(t, "保留天数（30-3650）", self.history_days_input.clone())))
                            .child(btn(t, "history-save-days", "保存", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_history_settings(cx)))))
                        .child(div().flex().flex_row().gap(px(2.)).flex_wrap().w_full()
                            .child(metric(t, "覆盖股票", format!("{}", st.stock_count), None, None))
                            .child(metric(t, "日K记录", format!("{}", st.daily_bars), None, Some(t.good)))
                            .child(metric(t, "起始日", if st.earliest.is_empty() { "--".into() } else { st.earliest.clone() }, None, None))
                            .child(metric(t, "最新日", if st.latest.is_empty() { "--".into() } else { st.latest.clone() }, None, Some(t.accent)))
                            .child(metric(t, "库大小", format!("{:.1} MB", st.size_bytes as f64 / 1_048_576.0), None, None))
                            .child(metric(t, "更新时间", if st.updated_at.len() >= 19 { st.updated_at[11..19].to_string() } else { "--".into() }, None, None)))
                        .child(progress(t, pct, t.accent))
                        .when(st.running || st.failed > 0 || st.daily_bars == 0, |d| {
                            d.child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(st.message.clone()))
                        }),
                );
            }
            4 => {
                let llm = self.settings.llm_with_proxy();
                content = content.child(
                    card(t)
                        .child(div().flex().flex_row().items_center().justify_between().w_full()
                            .child(div().flex().flex_row().items_center().gap(px(7.))
                                .child(icon(t, Icon::Sparkles, 15.0, t.accent))
                                .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("DeepSeek")))
                            .child(div().flex().flex_row().items_center().gap(px(6.))
                                .child(tag(t, if llm.is_ready() { "已配置" } else { "未配置" }, if llm.is_ready() { t.good } else { t.warn }))
                                .child(btn_icon(t, "set-llm-test", Icon::Zap, if self.settings_state.testing_llm { "测试中…" } else { "测试连接" }, false, self.settings_state.testing_llm).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.test_llm(cx))))))
                        .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                            .child(field(t, "Base URL", self.llm_base_input.clone()))
                            .child(div().flex().flex_row().items_end().gap(px(5.))
                                .child(field(t, "API Key（本地掩码保存）", self.llm_key_input.clone()))
                                .child(chip_btn(t, "set-llm-key-toggle", if self.llm_key_input.read(cx).is_password() { "显示" } else { "隐藏" }, !self.llm_key_input.read(cx).is_password()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.llm_key_input.update(cx, |i, cx| i.toggle_password(cx));
                                    cx.notify();
                                }))))
                            .child(div().w(px(180.)).child(field(t, "模型", self.llm_model_input.clone())))
                            .child(div().w(px(180.)).child(field(t, "代理", self.llm_proxy_input.clone())))
                            .child(btn_icon(t, "set-llm-save", Icon::Check, "保存", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_llm(cx)))))
                        .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child("API Key 默认以圆点掩码显示，只保存在本机 data/settings.json，不会写入日志或上传；可点击“显示”核对。"))
                        .when_some(self.settings_state.llm_test_result.clone(), |d, r| d.child(banner(t, &format!("连接成功：{}", r), t.good)))
                        .when_some(self.settings_state.llm_test_error.clone(), |d, e| d.child(banner(t, &format!("连接失败：{}", e), t.up))),
                );
            }
            5 => {
                let api = self.api_info.clone().or_else(|| self.store.local_api_info());
                let (port, token, running) = match &api {
                    Some(info) => (info.port, info.token.clone(), self.service_started),
                    None => (self.settings.api_port, "<启动后生成>".to_string(), false),
                };
                let auto_api = self.settings.auto_start_api;
                let endpoints = "GET  /health\nGET  /api/v1/quote?codes=600519,000001\nGET  /api/v1/kline?code=600519&period=daily&limit=250\nGET  /api/v1/intraday?code=600519\nGET  /api/v1/f10?code=600519\nGET  /api/v1/market/snapshot?limit=100\nGET  /api/v1/limit_pools\nGET  /api/v1/boards?kind=industry\nGET  /api/v1/flow?code=600519\nGET  /api/v1/lhb\nGET  /api/v1/fast_news\nGET  /api/v1/reports?kind=industry\nGET  /api/v1/factor_lab?code=600519\nGET  /api/v1/screen?strategy=balanced_alpha\nPOST /api/v1/nl_screen?query=...\nPOST /api/v1/ai/test\nPOST /api/v1/ai/chat";
                let mcp = format!("{{\n  \"mcpServers\": {{\n    \"atw\": {{\n      \"type\": \"http\",\n      \"url\": \"http://127.0.0.1:{port}/mcp\",\n      \"headers\": {{ \"Authorization\": \"Bearer {token}\" }}\n    }}\n  }}\n}}");
                let ep_copy = endpoints.to_string();
                let mcp_copy = mcp.clone();
                content = content.child(card(t)
                    .child(div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
                        .child(div().flex().flex_row().items_center().gap(px(7.))
                            .child(icon(t, Icon::Zap, 15.0, t.accent))
                            .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("本地 API / MCP")))
                        .child(div().flex().flex_row().items_center().gap(px(6.))
                            .child(tag(t, if running { "运行中" } else { "未启动" }, if running { t.good } else { t.warn }))
                            .child(chip_btn(t, "set-api-auto", if auto_api { "随应用启动" } else { "手动启动" }, auto_api).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.settings.auto_start_api = !this.settings.auto_start_api; this.store.save_settings(&this.settings); cx.notify(); })))
                            .child(btn(t, "set-api-start", if running { "已启动" } else { "启动服务" }, true, running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.start_api(cx))))))
                    .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                        .child(div().w(px(140.)).child(field(t, "端口", self.api_port_input.clone())))
                        .child(btn(t, "set-api-save", "保存端口", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_api_port(cx))))
                        .child(tag(t, format!("http://127.0.0.1:{port}"), t.accent)))
                    .child(div().flex().flex_row().gap(px(10.)).flex_wrap().items_start().w_full()
                        .child(div().flex().flex_col().gap(px(6.)).flex_1().min_w(px(420.))
                            .child(div().flex().flex_row().items_center().justify_between().w_full()
                                .child(div().text_size(px(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.muted)).child("REST 端点"))
                                .child(btn(t, "set-api-copy-ep", "复制", false, false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(ep_copy.clone()));
                                    this.set_toast("已复制 REST 端点", cx);
                                }))))
                            .child(code_block(t, endpoints)))
                        .child(div().flex().flex_col().gap(px(6.)).flex_1().min_w(px(380.))
                            .child(div().flex().flex_row().items_center().justify_between().w_full()
                                .child(div().text_size(px(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.muted)).child("MCP 配置"))
                                .child(btn(t, "set-api-copy-mcp", "复制", false, false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(mcp_copy.clone()));
                                    this.set_toast("已复制 MCP 配置", cx);
                                }))))
                            .child(code_block(t, &mcp)))));
            }
            6 => {
                let rules = self.signal.rules.len();
                let events = self.signal.events.len();
                content = content.child(
                    card(t)
                        .child(section_header(t, "通知与预警", None).child(tag(t, format!("{} 条规则", rules), t.accent)))
                        .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                            .child(metric(t, "预警规则", format!("{}", rules), None, None))
                            .child(metric(t, "触发记录", format!("{}", events), None, Some(t.warn))))
                        .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child("桌面端为静默提醒：满足价格/涨跌幅/量比等条件时记录到预警事件列表，并在顶栏铃铛显示红点。可在「信号预警」页新增/删除规则并查看历史触发。"))
                        .child(btn_icon(t, "set-go-signal", Icon::Bell, "前往信号预警", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(crate::state::Page::Signal, cx)))),
                );
            }
            7 => {
                let rows: [(&str, &str); 8] = [
                    ("Ctrl + K", "全局聚焦搜索框，输入代码/名称/拼音后回车跳转"),
                    ("Enter", "提交当前输入框（搜索、AI 提问、问财选股、回测代码等）"),
                    ("Ctrl + V", "粘贴（支持中文股票名称）"),
                    ("Ctrl + C / Ctrl + X", "复制 / 剪切选中文本"),
                    ("Ctrl + A", "全选输入框内容"),
                    ("← / → / Home / End", "移动光标"),
                    ("Backspace / Delete", "删除字符"),
                    ("鼠标悬停 K 线", "十字光标 + OHLC 浮窗，右键图表区域查看详情"),
                ];
                let mut list = div().flex().flex_col().gap(px(1.)).w_full();
                for (i, (k, desc)) in rows.iter().enumerate() {
                    list = list.child(
                        div().flex().flex_row().items_center().gap(px(10.)).px(px(8.)).py(px(6.)).rounded(px(5.)).when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                            .child(div().w(px(160.)).flex_none().child(kbd(t, k)))
                            .child(div().text_size(px(12.)).text_color(rgb(t.text)).child(*desc)),
                    );
                }
                content = content.child(card(t).child(section_header(t, "快捷键", None)).child(list));
            }
            8 => {
                let data_path = atw_core::config::data_dir().to_string_lossy().to_string();
                content = content.child(
                    card(t)
                        .child(section_header(t, "隐私与本地数据", None))
                        .child(kv(t, "数据目录", data_path.clone(), None))
                        .child(kv(t, "行情数据库", format!("{}{}", data_path, "\\atw.db"), None))
                        .child(kv(t, "配置文件", format!("{}{}", data_path, "\\settings.json"), None))
                        .child(kv(t, "DeepSeek Key", "仅保存在本机 settings.json，默认掩码显示".into(), None))
                        .child(divider(t))
                        .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child("除调用公开行情接口与 DeepSeek（仅在配置 Key 且启用 AI 功能时）外，数据不会离开本机；本地 API 仅监听 127.0.0.1 并需要 Bearer Token。"))
                        .child(btn_icon(t, "set-clear-cache", Icon::Database, "清理磁盘缓存", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            match this.svc.clear_disk_cache() {
                                Ok(n) => this.set_toast(format!("已清理 {n} 条磁盘缓存"), cx),
                                Err(e) => this.set_toast(format!("清理失败：{e}"), cx),
                            }
                        }))),
                );
            }
            _ => {
                let version = env!("CARGO_PKG_VERSION");
                content = content.child(
                    card(t)
                        .child(section_header(t, "关于与更新", None).child(tag(t, format!("v{version}"), t.accent)))
                        .child(div().flex().flex_row().gap(px(2.)).flex_wrap().w_full()
                            .child(metric(t, "当前版本", format!("v{version}"), None, None))
                            .child(metric(t, "数据目录", atw_core::config::data_dir().to_string_lossy().to_string(), None, None))
                            .child(metric(t, "开源协议", "MIT", None, None)))
                        .child(div().flex().flex_row().items_center().gap(px(8.)).flex_wrap()
                            .child(btn_icon(t, "about-update", Icon::Refresh, if self.settings_state.update_checking { "检查中…" } else { "检查更新" }, false, self.settings_state.update_checking).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.check_update(cx))))
                            .child(btn_icon(t, "about-release", Icon::External, "GitHub Releases", false, false).on_click(cx.listener(|_this, _: &ClickEvent, _, cx| cx.open_url("https://github.com/yaoyue123/atw/releases/latest"))))
                            .child(btn(t, "about-design", "设计说明", false, false).on_click(cx.listener(|_this, _: &ClickEvent, _, cx| cx.open_url("https://github.com/yaoyue123/atw/blob/main/docs/DESIGN.zh-CN.md")))))
                        .when_some(self.settings_state.update_message.clone(), |d, m| d.child(banner(t, &m, if m.starts_with("发现") { t.accent } else { t.good })))
                        .child(divider(t))
                        .child(div().text_size(px(11.)).text_color(rgb(t.muted)).child("atw — Astock Trading Workbench · A 股智能投研终端。本软件仅供研究学习，不构成投资建议。")),
                );
            }
        }
        root.child(div().flex().flex_row().gap(px(12.)).items_start().w_full().child(nav_card).child(content))
    }
}
