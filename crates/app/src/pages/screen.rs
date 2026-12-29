//! 智能选股：12 个真实策略（全市场快照 → K线技术 → F10 → 9因子 → 风险/集中度）+ DeepSeek AI 精选重排。

use crate::icons::Icon;
use crate::state::{AtwApp, Page};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use atw_core::screener::{strategies, strategy_by_id};

impl AtwApp {
    pub fn page_screen(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        let right = div().flex().flex_row().gap(px(6.)).flex_wrap()
            .child(chip_btn(t, "screen-view-toggle", if self.screen.compact { "紧凑视图" } else { "卡片视图" }, self.screen.compact).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.screen.compact = !this.screen.compact; cx.notify(); })))
            .child(btn_icon(t, "screen-export", Icon::Download, "导出 CSV", false, self.screen.picks.is_empty()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.export_screen_csv(cx))))
            .child(btn(t, "screen-ask", "问财选股", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Ai, cx))))
            .child(btn(t, "screen-run", if self.screen.running && self.screen.last_label == "规则多因子" { "选股中…" } else { "运行选股" }, true, self.screen.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_screen(cx, false))))
            .child(btn(t, "screen-ai", if self.screen.running && self.screen.last_label == "AI 精选重排" { "AI 评审中…" } else { "AI 精选重排" }, false, self.screen.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_screen(cx, true))));
        root = root.child(page_title(t, "智能选股", "", Some(right)));

        // 策略切换
        let mut tabs = tab_bar(t);
        for st in strategies() {
            let id = st.id.to_string();
            let active = st.id == self.screen.strategy;
            tabs = tabs.child(tab_btn(t, eid(format!("sc-{}", st.id)), st.name, active).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if this.screen.strategy == id {
                    return;
                }
                this.screen.strategy = id.clone();
                this.screen.ran = false;
                this.screen.summary = None;
                this.screen.picks.clear();
                this.screen.error = None;
                this.run_screen(cx, false);
            })));
        }
        root = root.child(card(t).child(tabs));

        if let Some(e) = &self.screen.error {
            root = root.child(banner(t, &format!("选股失败：{e}"), t.up));
        }
        if self.screen.running && self.screen.picks.is_empty() {
            let name = strategy_by_id(&self.screen.strategy).name;
            root = root.child(card(t).child(empty_state(t, &format!("正在按「{}」扫描 5,500+ 只 A 股并计算因子与风险…", name))));
            return root;
        }
        if self.screen.running {
            root = root.child(banner(t, &format!("正在重新计算「{}」…", strategy_by_id(&self.screen.strategy).name), t.accent));
        }
        let Some(summary) = &self.screen.summary else {
            root = root.child(card(t).child(empty_state(t, "选择策略开始选股")));
            return root;
        };
        let st = strategy_by_id(&self.screen.strategy);
        let pass_rate = if summary.evaluated > 0 { summary.passed_hard as f64 / summary.evaluated as f64 * 100.0 } else { 0.0 };
        let sum_card = card(t)
            .child(
                section_header(t, st.name, None)
                    .child(
                        div().flex().flex_row().items_center().gap(px(5.)).flex_wrap()
                            .child(tag(t, st.id, t.muted))
                            .child(tag(t, st.category, t.accent))
                            .child(tag(t, &self.screen.last_label, t.muted))
                            .child(tag(t, atw_core::util::now_str().chars().skip(11).collect::<String>(), t.faint)),
                    ),
            )
            .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child(st.description))
            .child(div().text_size(px(10.5)).text_color(rgb(t.faint)).child("最终分 = 规则多因子分 − 风险/集中度扣分；因子分按全市场横截面百分位计算（0–100）。"))
            .child(
                div().flex().flex_row().flex_wrap().w_full().gap(px(2.))
                    .child(metric(t, "全市场样本", format!("{}", summary.evaluated), None, None))
                    .child(metric(t, "通过过滤", format!("{}", summary.passed_hard), None, None))
                    .child(metric(t, "通过率", format!("{:.2}%", pass_rate), None, None))
                    .child(metric(t, "输出候选", format!("{}", summary.picks), None, Some(t.accent))),
            );
        root = root.child(sum_card);

        if self.screen.picks.is_empty() {
            root = root.child(card(t).child(empty_state(t, "无符合条件的候选")));
            return root;
        }
        if self.screen.compact {
            let cols = [("#", 32.0, false), ("股票", 128.0, false), ("现价", 62.0, false), ("涨跌", 58.0, false), ("规则分", 54.0, false), ("风险扣", 54.0, false), ("最终分", 54.0, false), ("行业", 66.0, false), ("逻辑 / 风险", 0.0, true)];
            let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
            rows = rows.child(table_header(t, &cols));
            for (i, p) in self.screen.picks.clone().into_iter().enumerate() {
                let sym = p.symbol.clone();
                let mut note = p.thesis.clone();
                if p.llm_thesis != p.thesis && !p.llm_thesis.is_empty() {
                    note.push_str(&format!(" · AI：{}", p.llm_thesis));
                }
                if !p.risk_flags.is_empty() {
                    note.push_str(&format!(" · 风险：{}", p.risk_flags.join("、")));
                }
                let cells = vec![
                    Cell::w(format!("{}", p.rank), 32.).bold().color(t.accent),
                    Cell::w(format!("{} {}", p.symbol, p.name), 128.).bold(),
                    Cell::w(format!("{:.2}", p.price), 62.).color(t.change_color(p.change_pct)),
                    Cell::w(format!("{:+.2}%", p.change_pct), 58.).color(t.change_color(p.change_pct)),
                    Cell::w(format!("{:.1}", p.screen_score), 54.).color(t.muted),
                    Cell::w(format!("-{:.1}", p.risk_penalty), 54.).color(t.warn),
                    Cell::w(format!("{:.1}", p.final_score), 54.).bold().color(t.accent),
                    Cell::w(p.industry.clone(), 66.).color(t.muted),
                    Cell::flex(note),
                ];
                rows = rows.child(table_row_clickable(t, eid(format!("sc-compact-{}", p.symbol)), &cells, i % 2 == 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx))));
            }
            root = root.child(card(t).child(div().flex().flex_row().items_center().justify_between().w_full()
                .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(format!("{} 只候选", self.screen.picks.len())))
                .child(tag(t, "点击行查看个股", t.muted))).child(rows));
            return root;
        }
        for p in self.screen.picks.clone() {
            let sym = p.symbol.clone();
            let fs = &p.factor_scores;
            let mut factor_grid = div().flex().flex_row().gap(px(6.)).flex_wrap().w_full();
            for (label, val) in fs.as_pairs() {
                let color = if val >= 70.0 { t.accent } else if val >= 50.0 { t.warn } else { t.muted };
                factor_grid = factor_grid.child(
                    div().flex().flex_col().gap(px(3.)).w(px(178.)).px(px(8.)).py(px(6.)).rounded(px(7.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border_soft))
                        .child(div().flex().flex_row().justify_between().items_center()
                            .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(label.to_string()))
                            .child(div().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(format!("{:.0}", val))))
                        .child(div().w_full().h(px(3.)).rounded(px(99.)).bg(rgb(t.surface3)).child(div().h_full().w(gpui::relative((val / 100.0).clamp(0.0, 1.0) as f32)).rounded(px(99.)).bg(rgb(color)))),
                );
            }
            let mut flags = div().flex().flex_row().gap(px(4.)).flex_wrap().items_center();
            for f in &p.risk_flags {
                flags = flags.child(tag(t, f, t.warn));
            }
            for r in &p.llm_risks {
                flags = flags.child(tag(t, r, t.up));
            }
            let rank_badge = div().w(px(34.)).h(px(34.)).flex_none().flex().items_center().justify_center().rounded(px(9.)).bg(rgb(t.accent_soft)).border_1().border_color(rgb(t.accent)).text_color(rgb(t.accent_text)).font_weight(FontWeight::BOLD).text_size(px(14.)).child(format!("{}", p.rank));
            let head = div().flex().flex_row().items_center().gap(px(10.)).flex_1().min_w(px(300.))
                .child(rank_badge)
                .child(
                    div().flex().flex_col().gap(px(3.)).flex_1()
                        .child(
                            div().flex().flex_row().items_center().gap(px(6.)).flex_wrap()
                                .child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).text_color(rgb(t.text)).child(p.name.clone()))
                                .child(div().text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.muted)).child(p.symbol.clone()))
                                .when(!p.industry.is_empty(), |d| d.child(tag(t, &p.industry, t.accent)))
                                .when(p.llm_score > 0.0, |d| d.child(tag(t, "AI 精选", t.ma20)))
                                .child(tag(t, format!("风险{}", p.risk_level), t.risk_color(&p.risk_level))),
                        )
                        .child(div().flex().flex_row().items_center().gap(px(8.)).flex_wrap()
                            .child(div().text_size(px(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.change_color(p.change_pct))).child(format!("{:.2}", p.price)))
                            .child(tag(t, format!("{:+.2}%", p.change_pct), t.change_color(p.change_pct)))
                            .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(format!("规则 {:.1} − 风险扣 {:.1}{}", p.screen_score, p.risk_penalty, if p.llm_score > 0.0 { format!(" · AI {:.1}", p.llm_score) } else { String::new() })))),
                );
            let sym_watch = p.symbol.clone();
            let in_watch = self.settings.watchlist.contains(&p.symbol);
            let scores = div().flex().flex_row().items_center().gap(px(8.)).flex_none()
                .child(ring_gauge(t, p.final_score, 56.0, t.accent, "最终分"))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(chip_btn(t, eid(format!("sc-watch-{}", p.symbol)), if in_watch { "已自选" } else { "加自选" }, in_watch).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_watchlist(sym_watch.clone(), cx))))
                    .child(btn(t, eid(format!("sc-open-{}", p.symbol)), "查看个股", false, false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx)))));
            let pairs = fs.as_pairs();
            let radar = radar_chart(t, &pairs, 172.0);
            root = root.child(
                card(t)
                    .child(div().flex().flex_row().justify_between().items_center().gap(px(10.)).flex_wrap().w_full().child(head).child(scores))
                    .child(div().text_size(px(11.5)).text_color(rgb(t.text)).child(format!("{} · {}", p.thesis, p.llm_thesis)))
                    .child(div().flex().flex_row().items_center().gap(px(10.)).flex_wrap().w_full()
                        .child(radar)
                        .child(div().flex().flex_col().gap(px(6.)).flex_1().min_w(px(360.)).child(factor_grid)))
                    .when(!p.risk_flags.is_empty() || !p.llm_risks.is_empty(), |d| d.child(flags)),
            );
        }
        root
    }
}
