//! 多智能体：7 位 A 股分析师 → 质量门禁 → 多空辩论 → 研究经理 → 交易员 → 三方风控 → 组合经理；真实决策绩效。

use crate::state::AtwApp;
use crate::widgets::*;
use gpui::prelude::*;
use crate::icons::{icon, Icon};
use gpui::{div, linear_color_stop, linear_gradient, px, rgb, Animation, AnimationExt, ClickEvent, Context, Div, FontWeight};
use std::time::Duration;

fn workflow_strip(t: crate::theme::Theme, running: bool) -> Div {
    let steps: [(&str, Icon); 6] = [
        ("分析师", Icon::Users),
        ("多空辩论", Icon::Zap),
        ("研究经理", Icon::Telescope),
        ("交易员", Icon::Activity),
        ("三方风控", Icon::AlertTriangle),
        ("组合经理", Icon::Wallet),
    ];
    let mut row = div().flex().flex_row().items_center().justify_center().flex_wrap().w_full();
    for (i, (label, ic)) in steps.iter().enumerate() {
        let node = div().flex().flex_col().items_center().gap(px(4.)).w(px(86.))
            .child(
                div().flex().items_center().justify_center().w(px(34.)).h(px(34.)).rounded(px(99.))
                    .bg(if running { rgb(t.accent_soft) } else { rgb(t.surface2) })
                    .border_1().border_color(rgb(if running { t.accent } else { t.border_soft }))
                    .child(icon(t, *ic, 16.0, if running { t.accent_text } else { t.muted })),
            )
            .child(div().text_size(px(10.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(if running { t.text } else { t.muted })).child(*label))
            .child(div().font_family("JetBrains Mono").text_size(px(9.)).text_color(rgb(t.faint)).child(format!("STEP {}", i + 1)));
        let node = if running {
            node.with_animation(("agent-step", i), Animation::new(Duration::from_millis(950)).repeat().with_easing(|x| if x < 0.5 { x * 2.0 } else { (1.0 - x) * 2.0 }), |el, d| el.opacity(0.55 + 0.45 * d)).into_any_element()
        } else {
            node.into_any_element()
        };
        row = row.child(node);
        if i + 1 < steps.len() {
            row = row.child(div().w(px(18.)).h(px(1.)).bg(rgb(if running { t.accent } else { t.border })).mt(px(-16.)));
        }
    }
    row
}

impl AtwApp {
    pub fn page_agents(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        let llm_ready = self.settings.llm_with_proxy().is_ready();
        let controls = div().flex().flex_row().items_center().gap(px(6.)).flex_wrap()
            .child(div().w(px(120.)).child(self.agents_input.clone()))
            .child(chip_btn(t, "ag-llm", if self.agents.use_llm && llm_ready { "DeepSeek · 开" } else { "DeepSeek · 关" }, self.agents.use_llm && llm_ready).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.agents.use_llm = !this.agents.use_llm; cx.notify(); })))
            .child(btn(t, "ag-run", if self.agents.running { "协作中…" } else { "运行分析" }, true, self.agents.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_agents(cx))));
        root = root.child(page_title(t, "多智能体", "", Some(controls)));
        if let Some(e) = &self.agents.error {
            root = root.child(banner(t, &format!("分析失败：{e}"), t.up));
        }
        if !self.agents.history.is_empty() && !self.agents.running {
            let mut hist = tab_bar(t);
            for (i, h) in self.agents.history.iter().take(8).enumerate() {
                let a = h.clone();
                let active = self.agents.analysis.as_ref().map(|x| x.symbol == h.symbol && x.generated_at == h.generated_at).unwrap_or(false);
                let label = format!("{} {} · {}", h.symbol, h.name, h.generated_at.get(5..16).unwrap_or(""));
                hist = hist.child(tab_btn(t, eid(format!("ag-hist-{i}")), label, active).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { this.agents.analysis = Some(a.clone()); cx.notify(); })));
            }
            root = root.child(card(t).child(section_header(t, "历史分析", None).child(tag(t, format!("{} 份", self.agents.history.len()), t.muted))).child(hist));
        }
        if self.agents.running {
            root = root.child(
                card(t)
                    .child(empty_state(t, &format!("多智能体正在协作分析 {}…", self.agents.symbol)))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(t.muted))
                            .child(if llm_ready {
                                "7 位分析师 → 多空辩论 → 研究经理 → 交易员 → 三方风控 → 组合经理（DeepSeek 参与）"
                            } else {
                                "使用规则引擎逐个分析师计算；配置 DeepSeek 后可启用大模型推理"
                            }),
                    )
                    .child(workflow_strip(t, true)),
            );
        } else if self.agents.analysis.is_none() {
            root = root.child(
                card(t).child(
                    div().flex().flex_col().items_center().gap(px(10.)).py(px(24.)).w_full()
                        .child(
                            div().flex().items_center().justify_center().w(px(42.)).h(px(42.)).rounded(px(12.))
                                .bg(linear_gradient(135., linear_color_stop(rgb(t.accent), 0.), linear_color_stop(rgb(t.accent2), 1.)))
                                .text_color(rgb(0xFFFFFF)).text_size(px(19.)).child("❖"),
                        )
                        .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("多智能体投研流程"))
                        .child(workflow_strip(t, false))
                        .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child("输入股票代码运行，或直接一键分析示例标的；结果会自动保存到历史分析。"))
                        .child(div().flex().flex_row().gap(px(6.))
                            .child(btn(t, "ag-example", "一键分析示例：600519 贵州茅台", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.agents_input.update(cx, |i, cx| i.set_text("600519", cx));
                                this.run_agents(cx);
                            })))),
                ),
            );
        }
        if !llm_ready && !self.agents.running {
            root = root.child(div().text_size(px(10.5)).text_color(rgb(t.faint)).child("提示：当前未配置 DeepSeek API Key，多智能体与深度研究会使用规则引擎完成分析。"));
        }
        if let Some(a) = self.agents.analysis.clone() {
            let grade_color = t.risk_color(&a.quality_grade);
            let head = card(t)
                .child(
                    section_header(t, &format!("{} {} · 结论", a.symbol, a.name), None)
                        .child(
                            div().flex().flex_row().items_center().gap(px(4.)).flex_wrap()
                                .child(tag(t, format!("{} · {}", a.final_decision.rating, a.final_decision.horizon), t.accent))
                                .child(tag(t, format!("质量 {}", a.quality_grade), grade_color))
                                .child(tag(t, a.mode.clone(), t.muted))
                                .child(tag(t, a.generated_at.clone(), t.muted)),
                        ),
                )
                .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                    .child(stat(t, "最终评级", a.final_decision.rating.clone(), Some(a.final_decision.confidence.clone()), Some(t.accent)))
                    .child(stat(t, "周期", a.final_decision.horizon.clone(), None, None))
                    .child(stat(t, "分析师", format!("{} 位", a.analysts.len()), Some(format!("质量 {}", a.quality_grade)), Some(grade_color)))
                    .child(stat(t, "DeepSeek 角色", format!("{}/7", a.analysts.iter().filter(|x| x.evidence.iter().any(|e| e.contains("DeepSeek")) || x.summary.contains("DeepSeek")).count()), None, None)))
                .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(a.final_decision.summary.clone()))
                .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child(a.final_decision.thesis.clone()))
                .when_some(a.llm_note.clone(), |d, n| d.child(banner(t, &format!("综合裁决：{}", n), t.accent)))
                .child({ let mut v = div().flex().flex_row().gap(px(5.)).flex_wrap(); for s in &a.final_decision.strategic_actions { v = v.child(tag(t, s, t.accent)); } v })
                .child({ let mut v = div().flex().flex_row().gap(px(5.)).flex_wrap(); for r in &a.final_decision.risk_alerts { v = v.child(tag(t, r, t.warn)); } v });
            root = root.child(head);

            // 7 分析师
            let mut grid = div().flex().flex_row().gap(px(10.)).flex_wrap().w_full();
            for ar in &a.analysts {
                let stance_color = match ar.stance { atw_core::domain::Stance::Bullish => t.up, atw_core::domain::Stance::Bearish => t.down, _ => t.muted };
                let mut pts = div().flex().flex_col().gap(px(3.)).w_full();
                for p in &ar.points {
                    pts = pts.child(div().flex().flex_row().items_start().gap(px(5.)).w_full()
                        .child(div().mt(px(4.)).w(px(3.)).h(px(3.)).flex_none().rounded(px(99.)).bg(rgb(t.faint)))
                        .child(div().flex_1().text_size(px(11.)).text_color(rgb(t.text)).child(p.clone())));
                }
                let mut ev = div().flex().flex_row().gap(px(4.)).flex_wrap();
                for e in ar.evidence.iter().take(3) { ev = ev.child(tag(t, e, t.muted)); }
                grid = grid.child(
                    card(t).flex_1().min_w(px(340.)).max_w(px(420.))
                        .child(div().flex().flex_row().items_center().justify_between().gap(px(6.)).w_full()
                            .child(div().text_size(px(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(ar.title.clone()))
                            .child(div().flex().flex_row().gap(px(4.)).child(tag(t, ar.stance.label(), stance_color)).child(tag(t, format!("质量 {}", ar.quality), t.risk_color(&ar.quality)))))
                        .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child(ar.summary.clone()))
                        .child(pts)
                        .when(!ar.evidence.is_empty(), |d| d.child(ev))
                        .when(ar.missing_data > 0, |d| d.child(tag(t, format!("数据缺口 {}", ar.missing_data), t.warn))),
                );
            }
            root = root.child(card(t).child(section_header(t, "分析师观点", None).child(tag(t, format!("{} 位", a.analysts.len()), t.accent))).child(grid));

            // 辩论
            let mut debate = div().flex().flex_col().gap(px(6.)).w_full();
            for d in &a.debate {
                let c = match d.stance { atw_core::domain::Stance::Bullish => t.up, atw_core::domain::Stance::Bearish => t.down, _ => t.muted };
                debate = debate.child(div().flex().flex_row().gap(px(8.)).items_start().w_full().child(tag(t, format!("R{} · {}", d.round, d.speaker), c)).child(div().flex_1().min_w(px(0.)).text_size(px(11.5)).line_height(px(18.)).text_color(rgb(t.text)).child(d.content.clone())));
            }
            let mut risk = div().flex().flex_col().gap(px(6.)).w_full();
            for d in &a.risk_debate {
                let c = match d.stance { atw_core::domain::Stance::Bullish => t.up, atw_core::domain::Stance::Bearish => t.down, _ => t.muted };
                risk = risk.child(div().flex().flex_row().gap(px(8.)).items_start().w_full().child(tag(t, &d.speaker, c)).child(div().flex_1().min_w(px(0.)).text_size(px(11.5)).line_height(px(18.)).text_color(rgb(t.text)).child(d.content.clone())));
            }
            root = root.child(div().flex().flex_row().flex_wrap().gap(px(14.)).items_start().w_full()
                .child(card(t).flex_1().min_w(px(380.)).child(section_header(t, "多空辩论", None)).child(debate))
                .child(card(t).flex_1().min_w(px(380.)).child(section_header(t, "三方风控", None)).child(risk)));

            // 经理 / 交易员
            let ver = |title: &str, v: &Option<atw_core::domain::Verdict>| -> Div {
                let mut c = card(t).flex_1().min_w(px(340.)).child(section_header(t, title, None));
                if let Some(v) = v {
                    c = c.child(div().flex().flex_row().items_center().gap(px(6.)).child(tag(t, &v.rating, t.accent)).child(tag(t, &v.confidence, t.muted)))
                        .child(div().text_size(px(12.)).text_color(rgb(t.text)).child(v.summary.clone()))
                        .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child(v.thesis.clone()));
                    for s in &v.strategic_actions { c = c.child(div().text_size(px(11.)).text_color(rgb(t.text)).child(format!("▸ {}", s))); }
                    for r in &v.risk_alerts { c = c.child(div().text_size(px(11.)).text_color(rgb(t.up)).child(format!("▲ {}", r))); }
                }
                c
            };
            root = root.child(div().flex().flex_row().flex_wrap().gap(px(14.)).items_start().w_full().child(ver("研究经理", &a.research_plan)).child(ver("交易员提案", &a.trader)));
            if !a.quality_notes.is_empty() {
                let mut qn = div().flex().flex_col().gap(px(2.)).w_full();
                for n in &a.quality_notes { qn = qn.child(div().text_size(px(11.)).text_color(rgb(t.muted)).child(format!("· {}", n))); }
                root = root.child(card(t).child(section_header(t, "质量与记录", None)).child(qn));
            }
        }

        // 绩效
        if let Some(p) = self.agents.perf.clone() {
            if p.total_decisions == 0 {
                root = root.child(card(t).child(section_header(t, "历史决策绩效", None).child(tag(t, "0 条", t.muted))).child(empty_state(t, "暂无已结算决策")));
            } else {
                let mut recs = div().flex().flex_col().gap(px(1.)).w_full();
                for (i, r) in p.records.iter().rev().take(12).enumerate() {
                    let cells = vec![
                        Cell::w(&r.date, 86.).color(t.muted), Cell::w(format!("{} {}", r.symbol, r.name), 140.).bold(), Cell::w(&r.rating, 110.).color(t.accent), Cell::w(format!("{:.2}", r.price), 64.),
                        Cell::w(r.forward_5d_return.map(|x| format!("{:+.2}%", x)).unwrap_or_else(|| "待结算".into()), 84.).color(r.forward_5d_return.map(|x| t.change_color(x)).unwrap_or(t.muted)),
                        Cell::w(r.alpha_5d.map(|x| format!("{:+.2}%", x)).unwrap_or_else(|| "--".into()), 84.).color(r.alpha_5d.map(|x| t.change_color(x)).unwrap_or(t.muted)),
                        Cell::w(r.resolved_date.clone().unwrap_or_default(), 0.).color(t.muted),
                    ];
                    recs = recs.child(table_row(t, &cells, i % 2 == 1));
                }
                root = root.child(card(t)
                    .child(section_header(t, "历史决策绩效", None).child(tag(t, format!("{} 条", p.total_decisions), t.muted)))
                    .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                        .child(stat(t, "方向准确率", format!("{:.1}%", p.direction_accuracy), Some("剔除持有".into()), None))
                        .child(stat(t, "上涨概率", format!("{:.1}%", p.up_rate), None, None))
                        .child(stat(t, "跑赢沪深300", format!("{:.1}%", p.outperform_rate), None, None))
                        .child(stat(t, "平均5日收益", format!("{:+.2}%", p.avg_return_5d), None, Some(t.change_color(p.avg_return_5d))))
                        .child(stat(t, "平均超额", format!("{:+.2}%", p.avg_alpha_5d), None, Some(t.change_color(p.avg_alpha_5d)))))
                    .when_some(p.warning.clone(), |d, w| d.child(banner(t, &w, t.warn)))
                    .child(table_header(t, &[("日期", 86.0, false), ("股票", 140.0, false), ("评级", 110.0, false), ("记录价", 64.0, false), ("5日收益", 84.0, false), ("超额", 84.0, false), ("结算日", 0.0, true)]))
                    .child(recs));
            }
        }
        root
    }
}
