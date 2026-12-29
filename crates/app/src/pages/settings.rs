//! 系统设置：外观、行情与缓存、数据源状态、DeepSeek、本地 API / MCP。

use crate::state::AtwApp;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use atw_core::signal::Sensitivity;

impl AtwApp {
    pub fn page_settings(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        root = root.child(page_title(t, "系统设置", "", None));

        let tab = self.settings_state.tab;
        let mut tabs = tab_bar(t);
        tabs = tabs
            .child(tab_btn(t, "set-tab-general", "常规", tab == 0).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.settings_state.tab = 0; cx.notify(); })))
            .child(tab_btn(t, "set-tab-sources", "数据源", tab == 1).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.settings_state.tab = 1; cx.notify(); })))
            .child(tab_btn(t, "set-tab-llm", "DeepSeek", tab == 2).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.settings_state.tab = 2; cx.notify(); })))
            .child(tab_btn(t, "set-tab-api", "API / MCP", tab == 3).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.settings_state.tab = 3; cx.notify(); })));
        root = root.child(tabs);

        match tab {
            0 => {
                let dark = self.settings.is_dark();
                let mut theme_seg = seg_group(t);
                theme_seg = theme_seg
                    .child(seg_btn(t, "set-theme-dark", "深色", dark).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { if !this.settings.is_dark() { this.toggle_theme(cx); } })))
                    .child(seg_btn(t, "set-theme-light", "浅色", !dark).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { if this.settings.is_dark() { this.toggle_theme(cx); } })));
                let appearance = card(t)
                    .child(section_header(t, "外观", None))
                    .child(div().flex().flex_row().items_center().gap(px(10.))
                        .child(theme_seg));
                root = root.child(appearance);

                let sens_card = card(t)
                    .child(section_header(t, "行情", None))
                    .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                        .child(field(t, "HTTP 代理", self.proxy_input.clone()))
                        .child(div().w(px(200.)).child(field(t, "自动刷新秒数（0 关闭）", self.refresh_input.clone())))
                        .child(btn(t, "set-conn-save", "保存", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_connection_settings(cx)))))
                    .child(div().flex().flex_row().items_center().gap(px(8.)).flex_wrap()
                        .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child("信号敏感度"))
                        .child({
                            let mut seg = seg_group(t);
                            seg = seg
                                .child(seg_btn(t, "set-sens-sensitive", "敏感 5路", self.sensitivity == Sensitivity::Sensitive).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_sensitivity(Sensitivity::Sensitive, cx))))
                                .child(seg_btn(t, "set-sens-standard", "标准 8路", self.sensitivity == Sensitivity::Standard).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_sensitivity(Sensitivity::Standard, cx))))
                                .child(seg_btn(t, "set-sens-strict", "严格 9路", self.sensitivity == Sensitivity::Strict).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_sensitivity(Sensitivity::Strict, cx))));
                            seg
                        }));
                root = root.child(sens_card);

                // 全市场历史日 K 数据库（SQLite）
                let st = self.history_status.clone();
                let total = if st.running { st.total.max(st.done) } else { st.ok.max(st.stock_count) };
                let pct = if st.running && total > 0 {
                    (st.done as f64 / total as f64 * 100.0).min(100.0)
                } else if st.daily_bars > 0 {
                    100.0
                } else {
                    0.0
                };
                let db_card = card(t)
                    .child(div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
                        .child(div().flex().flex_row().items_center().gap(px(7.))
                            .child(div().w(px(3.)).h(px(12.)).rounded(px(99.)).bg(rgb(t.accent)))
                            .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("历史行情数据库")))
                        .child(div().flex().flex_row().items_center().gap(px(6.))
                            .child(tag(t, "SQLite", t.muted))
                            .child(tag(t, if st.running { "同步中" } else { "就绪" }, if st.running { t.warn } else { t.good }))
                            .child(btn(t, "history-sync", if st.running { "同步中…" } else { "同步历史 K 线" }, false, st.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sync_history_now(cx))))))
                    .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                        .child(div().w(px(180.)).child(field(t, "保留天数（30-3650）", self.history_days_input.clone())))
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
                    });
                root = root.child(db_card);

                // 关于与更新
                let version = env!("CARGO_PKG_VERSION");
                let about_card = card(t)
                    .child(section_header(t, "关于与更新", None).child(tag(t, format!("v{version}"), t.accent)))
                    .child(div().flex().flex_row().gap(px(2.)).flex_wrap().w_full()
                        .child(metric(t, "当前版本", format!("v{version}"), None, None))
                        .child(metric(t, "数据目录", atw_core::config::data_dir().to_string_lossy().to_string(), None, None))
                        .child(metric(t, "开源协议", "MIT", None, None)))
                    .child(div().flex().flex_row().items_center().gap(px(8.)).flex_wrap()
                        .child(btn(t, "about-update", if self.settings_state.update_checking { "检查中…" } else { "检查更新" }, false, self.settings_state.update_checking).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.check_update(cx))))
                        .child(btn(t, "about-release", "打开 GitHub Releases", false, false).on_click(cx.listener(|_this, _: &ClickEvent, _, cx| cx.open_url("https://github.com/yaoyue123/atw/releases/latest"))))
                        .child(btn(t, "about-design", "设计说明", false, false).on_click(cx.listener(|_this, _: &ClickEvent, _, cx| cx.open_url("https://github.com/yaoyue123/atw/blob/main/docs/DESIGN.zh-CN.md")))))
                    .when_some(self.settings_state.update_message.clone(), |d, m| d.child(banner(t, &m, if m.starts_with("发现") { t.accent } else { t.good })));
                root = root.child(about_card);
            }
            1 => {
                let statuses = if self.source_statuses.is_empty() { self.svc.data_status() } else { self.source_statuses.clone() };
                let mut st_rows = div().flex().flex_col().gap(px(1.)).w_full();
                st_rows = st_rows.child(table_header(t, &[("数据源", 96.0, false), ("能力", 96.0, false), ("状态", 62.0, false), ("延迟ms", 66.0, false), ("最近成功", 144.0, false), ("最近错误", 0.0, true)]));
                for (i, st) in statuses.iter().enumerate() {
                    let cells = vec![
                        Cell::w(&st.name, 96.).bold(), Cell::w(&st.capability, 96.).color(t.muted),
                        Cell::w(if st.ok { "正常" } else if st.last_error.is_empty() { "待探测" } else { "失败" }, 62.).color(if st.ok { t.good } else if st.last_error.is_empty() { t.muted } else { t.up }),
                        Cell::w(format!("{}", st.latency_ms), 66.), Cell::w(if st.last_ok.is_empty() { "--".into() } else { st.last_ok.clone() }, 144.).color(t.muted),
                        Cell::flex(if st.last_error.is_empty() { "--".into() } else { st.last_error.chars().take(64).collect::<String>() }).color(t.muted),
                    ];
                    st_rows = st_rows.child(table_row(t, &cells, i % 2 == 1));
                }
                root = root.child(card(t)
                    .child(section_header(t, "数据源健康", None).child(btn(t, "set-check-sources", if self.settings_state.checking_sources { "检测中…" } else { "检测数据源" }, false, self.settings_state.checking_sources).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.check_sources(cx)))))
                    .when_some(self.settings_state.source_message.clone(), |d, m| d.child(banner(t, &m, t.accent)))
                    .child(st_rows));
            }
            2 => {
                let llm = self.settings.llm_with_proxy();
                let llm_card = card(t)
                    .child(div().flex().flex_row().items_center().justify_between().w_full()
                        .child(div().flex().flex_row().items_center().gap(px(7.))
                            .child(div().w(px(3.)).h(px(12.)).rounded(px(99.)).bg(rgb(t.accent)))
                            .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("DeepSeek")))
                        .child(div().flex().flex_row().items_center().gap(px(6.))
                            .child(tag(t, if llm.is_ready() { "已配置" } else { "未配置" }, if llm.is_ready() { t.good } else { t.warn }))
                            .child(btn(t, "set-llm-test", if self.settings_state.testing_llm { "测试中…" } else { "测试连接" }, false, self.settings_state.testing_llm).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.test_llm(cx))))))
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
                        .child(btn(t, "set-llm-save", "保存", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_llm(cx)))))
                    .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child("API Key 默认以圆点掩码显示，只保存在本机 data/settings.json，不会写入日志或上传；可点击“显示”核对。"))
                    .when_some(self.settings_state.llm_test_result.clone(), |d, r| d.child(banner(t, &format!("连接成功：{}", r), t.good)))
                    .when_some(self.settings_state.llm_test_error.clone(), |d, e| d.child(banner(t, &format!("连接失败：{}", e), t.up)));
                root = root.child(llm_card);
            }
            _ => {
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
                let api_card = card(t)
                    .child(div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
                        .child(div().flex().flex_row().items_center().gap(px(7.))
                            .child(div().w(px(3.)).h(px(12.)).rounded(px(99.)).bg(rgb(t.accent)))
                            .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("本地 API / MCP")))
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
                            .child(code_block(t, &mcp))));
                root = root.child(api_card);
            }
        }
        root
    }
}
