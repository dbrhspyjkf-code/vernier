//! 智能选股：12 个真实策略（全市场快照 → K线技术 → F10 → 9因子 → 风险/集中度）+ DeepSeek AI 精选重排。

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
                this.screen.strategy = id.clone();
                this.screen.ran = false;
                this.run_screen(cx, false);
            })));
        }
        root = root.child(card(t).child(tabs));

        if let Some(e) = &self.screen.error {
            root = root.child(banner(t, &format!("选股失败：{e}"), t.up));
        }
        if self.screen.running && self.screen.picks.is_empty() {
            root = root.child(card(t).child(empty_state(t, "选股中…")));
            return root;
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
                            .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(format!("规则 {:.1}{}", p.screen_score, if p.llm_score > 0.0 { format!(" · AI {:.1}", p.llm_score) } else { String::new() })))),
                );
            let scores = div().flex().flex_row().items_center().gap(px(8.)).flex_none()
                .child(
                    div().flex().flex_col().items_end().gap(px(1.))
                        .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).text_color(rgb(t.accent)).child(format!("{:.1}", p.final_score)))
                        .child(div().text_size(px(9.5)).text_color(rgb(t.muted)).child("最终分")),
                )
                .child(btn(t, eid(format!("sc-open-{}", p.symbol)), "查看个股", false, false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx))));
            root = root.child(
                card(t)
                    .child(div().flex().flex_row().justify_between().items_center().gap(px(10.)).flex_wrap().w_full().child(head).child(scores))
                    .child(div().text_size(px(11.5)).text_color(rgb(t.text)).child(format!("{} · {}", p.thesis, p.llm_thesis)))
                    .child(factor_grid)
                    .when(!p.risk_flags.is_empty() || !p.llm_risks.is_empty(), |d| d.child(flags)),
            );
        }
        root
    }
}
