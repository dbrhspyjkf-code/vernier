//! 深度研究：六阶段真实证据链（F10/研报一致预期/资金流/龙虎榜/新闻）+ DeepSeek 分阶段摘要；证据台账/计算校验。

use crate::state::VernierApp;
use crate::widgets::*;
use gpui::prelude::*;
use crate::icons::Icon;
use gpui::{div, px, rgb, Animation, AnimationExt, ClickEvent, Context, Div, FontWeight};
use std::time::Duration;

impl VernierApp {
    pub fn page_research(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        let llm_ready = self.settings.llm_with_proxy().is_ready();
        let controls = div().flex().flex_row().items_center().gap(px(6.)).flex_wrap()
            .child(div().w(px(110.)).child(self.research_input.clone()))
            .child(chip_btn(t, "rs-llm", if self.research.use_llm && llm_ready { "DeepSeek · 开" } else { "DeepSeek · 关" }, self.research.use_llm && llm_ready).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.research.use_llm = !this.research.use_llm; cx.notify(); })))
            .child(btn_icon(t, "rs-export", Icon::Download, "导出报告", false, self.research.report.is_none()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.export_research_md(cx))))
            .child(btn_icon(t, "rs-run", Icon::Play, if self.research.running { "研究中…" } else { "运行深度研究" }, true, self.research.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_research(cx))));
        root = root.child(page_title(t, "深度研究", "", Some(controls)));
        if let Some(e) = &self.research.error { root = root.child(banner(t, &format!("研究失败：{e}"), t.up)); }
        if self.research.running {
            let steps = ["数据采集", "业务质量", "估值与预期", "资金筹码", "风险校验", "综合结论"];
            let mut list = div().flex().flex_col().gap(px(6.)).w_full();
            for (i, name) in steps.iter().enumerate() {
                list = list.child(
                    div().flex().flex_row().items_center().gap(px(8.)).w_full()
                        .child(div().w(px(7.)).h(px(7.)).rounded(px(99.)).bg(rgb(if i == 0 { t.accent } else { t.border })).with_animation(("rs-step", i), Animation::new(Duration::from_millis(950)).repeat().with_easing(|x| if x < 0.5 { x * 2.0 } else { (1.0 - x) * 2.0 }), |el, d| el.opacity(0.4 + 0.6 * d)))
                        .child(div().font_family("JetBrains Mono").text_size(px(10.5)).text_color(rgb(t.faint)).child(format!("0{}", i + 1)))
                        .child(div().text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(*name))
                        .child(div().flex_1().h(px(6.)).child(skeleton(t, if i == 0 { 0.35 } else { 0.18 }, 6.0))),
                );
            }
            root = root.child(card(t).child(section_header(t, "研究进行中", None).child(tag(t, format!("{} {}", self.research.symbol, self.research_input.read(cx).text()), t.accent))).child(list));
        }
        if !self.research.history.is_empty() {
            let mut hist = tab_bar(t);
            for (i, h) in self.research.history.iter().take(8).enumerate() {
                let r = h.clone();
                let active = self.research.report.as_ref().map(|x| x.created_at == h.created_at && x.symbol == h.symbol).unwrap_or(false);
                hist = hist.child(tab_btn(t, eid(format!("rs-hist-{i}")), format!("{} {} · {}", h.symbol, h.name, h.created_at.get(11..19).unwrap_or("")), active).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { this.research.report = Some(r.clone()); cx.notify(); })));
            }
            root = root.child(card(t).child(section_header(t, "历史报告", None).child(tag(t, format!("{} 份", self.research.history.len()), t.muted))).child(hist));
        }
        let Some(rep) = self.research.report.clone() else {
            return root.child(card(t).child(
                div().flex().flex_col().items_center().gap(px(8.)).py(px(24.)).w_full()
                    .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("深度研究报告"))
                    .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child("六阶段证据链：数据采集 → 业务质量 → 估值与预期 → 资金筹码 → 风险校验 → 综合结论；证据与计算可追溯。"))
                    .child(div().flex().flex_row().gap(px(6.))
                        .child(btn(t, "rs-example", "一键研究示例：600519 贵州茅台", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.research_input.update(cx, |i, cx| i.set_text("600519", cx));
                            this.run_research(cx);
                        }))))
                    .when(!llm_ready, |d| d.child(div().text_size(px(10.5)).text_color(rgb(t.faint)).child("未配置 DeepSeek API Key 时使用规则引擎生成；配置后可获得 DeepSeek 分阶段摘要与综合裁决。"))),
            ));
        };
        let head = card(t)
            .child(
                section_header(t, &format!("{} {} · 深度研究报告", rep.symbol, rep.name), None)
                    .child(
                        div().flex().flex_row().items_center().gap(px(4.)).flex_wrap()
                            .child(tag(t, format!("Grade {}", rep.quality_grade), t.risk_color(&rep.quality_grade)))
                            .child(tag(t, rep.mode.clone(), t.accent))
                            .child(tag(t, rep.created_at.clone(), t.muted)),
                    ),
            )
            .child(
                div().flex().flex_row().gap(px(2.)).flex_wrap().w_full()
                    .child(metric(t, "阶段", format!("{}", rep.stages.len()), None, None))
                    .child(metric(t, "证据", format!("{}", rep.evidence.len()), None, Some(t.accent)))
                    .child(metric(t, "计算", format!("{}", rep.calcs.len()), None, Some(t.ma10)))
                    .child(metric(t, "缺口 / 冲突", format!("{}", rep.conflicts.len()), None, Some(if rep.conflicts.is_empty() { t.good } else { t.warn }))),
            );
        root = root.child(head);
        let mut stages = div().flex().flex_col().gap(px(8.)).w_full();
        for (i, st) in rep.stages.iter().enumerate() {
            stages = stages.child(
                card(t)
                    .child(div().flex().flex_row().items_center().justify_between().gap(px(8.)).w_full()
                        .child(div().flex().flex_row().items_center().gap(px(8.))
                            .child(div().flex().items_center().justify_center().w(px(24.)).h(px(24.)).rounded(px(7.)).bg(rgb(t.accent_soft)).border_1().border_color(rgb(t.accent)).text_color(rgb(t.accent_text)).text_size(px(11.)).font_weight(FontWeight::BOLD).child(format!("{}", i + 1)))
                            .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(st.title.clone()))
                            .child(div().text_size(px(10.5)).text_color(rgb(t.faint)).child(st.stage.clone())))
                        .child(div().flex().flex_row().items_center().gap(px(4.))
                            .child(tag(t, format!("证据 {}", st.evidence_ids.len()), t.accent))
                            .child(tag(t, format!("计算 {}", st.calc_ids.len()), t.ma10))))
                    .child(div().text_size(px(12.)).line_height(px(20.)).text_color(rgb(t.text)).child(st.summary.clone()))
                    .when(!st.notes.is_empty(), |d| d.child({ let mut n = div().flex().flex_col().gap(px(2.)).w_full(); for x in &st.notes { n = n.child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(format!("· {}", x))); } n })),
            );
        }
        root = root.child(stages);
        // 证据台账
        let ev_cols = [("ID", 40.0, false), ("阶段", 74.0, false), ("字段", 150.0, false), ("值", 220.0, false), ("期间", 98.0, false), ("来源", 200.0, false), ("层级", 84.0, false)];
        let mut ev_rows = div().flex().flex_col().gap(px(1.)).w_full();
        for (i, e) in rep.evidence.iter().enumerate() {
            let cells = vec![
                Cell::w(&e.id, 40.), Cell::w(&e.stage, 74.), Cell::w(&e.field, 150.), Cell::w(e.value.chars().take(42).collect::<String>(), 220.), Cell::w(e.period.chars().take(18).collect::<String>(), 98.),
                Cell::w(e.source.chars().take(34).collect::<String>(), 200.), Cell::w(&e.tier, 84.).color(if e.tier == "已披露证实" { t.good } else if e.tier == "有依据的推断" { t.accent } else { t.warn }),
            ];
            ev_rows = ev_rows.child(table_row(t, &cells, i % 2 == 1));
        }
        root = root.child(card(t).child(section_header(t, "证据台账", None).child(tag(t, format!("{} 条", rep.evidence.len()), t.accent))).child(table_header(t, &ev_cols)).child(ev_rows));
        // 计算记录
        let calc_cols = [("ID", 40.0, false), ("阶段", 74.0, false), ("名称", 140.0, false), ("公式", 220.0, false), ("值", 100.0, false), ("单位", 54.0, false), ("状态", 50.0, false), ("输入 / 备注", 0.0, true)];
        let mut calc_rows = div().flex().flex_col().gap(px(1.)).w_full();
        for (i, c) in rep.calcs.iter().enumerate() {
            let cells = vec![
                Cell::w(&c.id, 40.), Cell::w(&c.stage, 74.), Cell::w(&c.name, 140.), Cell::w(&c.formula, 220.), Cell::w(format!("{:.4}", c.value), 100.), Cell::w(&c.unit, 54.), Cell::w(&c.status, 50.).color(if c.status == "ok" { t.good } else { t.up }),
                Cell::flex(format!("{} | {}", c.inputs.join(", "), c.note)),
            ];
            calc_rows = calc_rows.child(table_row(t, &cells, i % 2 == 1));
        }
        root = root.child(card(t).child(section_header(t, "计算记录", None).child(tag(t, format!("{} 条", rep.calcs.len()), t.ma10))).child(table_header(t, &calc_cols)).child(calc_rows));
        if !rep.conflicts.is_empty() {
            let mut c = div().flex().flex_col().gap(px(3.)).w_full();
            for x in &rep.conflicts { c = c.child(div().text_size(px(12.)).text_color(rgb(t.warn)).child(format!("⚠ {}", x))); }
            root = root.child(card(t).child(section_header(t, "冲突与数据缺口", None).child(tag(t, format!("{} 条", rep.conflicts.len()), t.warn))).child(c));
        }
        root = root.child(card(t).child(section_header(t, "Markdown 报告", None).child(tag(t, "data/reports", t.muted))).child(code_block(t, &rep.report_md)));
        root
    }
}
