//! 量化工坊：真实历史回测（41 策略）、65 因子真实计算实验室、分析技能目录、真实数据 RL 实验。

use crate::state::{VernierApp, Page, QuantTab};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use vernier_core::backtest::{strategy_by_id, strategy_catalog};
use vernier_core::catalog::factor_catalog;
use vernier_core::util::{money, pct};

impl VernierApp {
    pub fn page_quant(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let tab = self.quant.tab.unwrap_or(QuantTab::Backtest);
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        let mut tabs = tab_bar(t);
        tabs = tabs
            .child(tab_btn(t, "q-tab-backtest", "策略回测", tab == QuantTab::Backtest).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.tab = Some(QuantTab::Backtest); cx.notify(); })))
            .child(tab_btn(t, "q-tab-strategies", "策略库 41", tab == QuantTab::Strategies).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.tab = Some(QuantTab::Strategies); cx.notify(); })))
            .child(tab_btn(t, "q-tab-factors", "因子 65", tab == QuantTab::Factors).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.tab = Some(QuantTab::Factors); cx.notify(); })))
            .child(tab_btn(t, "q-tab-rl", "RL 实验", tab == QuantTab::Rl).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.tab = Some(QuantTab::Rl); cx.notify(); })));
        root = root.child(page_title(t, "量化工坊", "", Some(tabs)));
        match tab {
            QuantTab::Backtest => root = root.child(self.quant_backtest(cx)),
            QuantTab::Strategies => root = root.child(self.quant_strategies(cx)),
            QuantTab::Factors => root = root.child(self.quant_factors(cx)),
            QuantTab::Rl => root = root.child(self.quant_rl(cx)),
        }
        root
    }

    fn quant_backtest(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let current = strategy_by_id(&self.quant.strategy);
        let mut data_seg = seg_group(t);
        data_seg = data_seg
            .child(seg_btn(t, "q-data-liquid", "流动性池", !self.quant.use_watchlist).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.use_watchlist = false; cx.notify(); })))
            .child(seg_btn(t, "q-data-watch", "仅自选", self.quant.use_watchlist).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.use_watchlist = true; cx.notify(); })));
        let mut liq_seg = seg_group(t);
        liq_seg = liq_seg
            .child(seg_btn(t, "q-liq-8", "8只", self.quant.liquid_count == 8).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.liquid_count = 8; cx.notify(); })))
            .child(seg_btn(t, "q-liq-12", "12只", self.quant.liquid_count == 12).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.liquid_count = 12; cx.notify(); })))
            .child(seg_btn(t, "q-liq-20", "20只", self.quant.liquid_count == 20).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.liquid_count = 20; cx.notify(); })));
        let mut factor_tags = div().flex().flex_row().gap(px(4.)).flex_wrap();
        for (f, asc) in &current.ranks {
            factor_tags = factor_tags.child(tag(t, format!("{}{}", f.label(), if *asc { " ↑" } else { " ↓" }), t.accent));
        }
        let controls = card(t)
            .child(section_header(t, "回测参数", None).child(div().flex().flex_row().items_center().gap(px(5.))
                .child(tag(t, current.id.to_uppercase(), t.accent))
                .child(tag(t, "前复权", t.muted))
                .child(tag(t, "含手续费", t.muted))))
            .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                .child(div().w(px(150.)).child(field(t, "策略 ID", self.strategy_input.clone())))
                .child(div().flex().flex_col().gap(px(4.)).child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("股票池")).child(data_seg))
                .child(div().flex().flex_col().gap(px(4.)).child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("流动性池数量")).child(liq_seg))
                .child(btn(t, "q-run", if self.quant.running { "回测中…" } else { "运行回测" }, true, self.quant.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_backtest(cx))))
                .child(btn(t, "q-wf", if self.quant.wf_running { "验证中…".to_string() } else { format!("{} 折样本外验证", self.quant.wf_windows) }, false, self.quant.wf_running || self.quant.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_walk_forward(cx)))))
            .child(
                div().flex().flex_row().items_center().gap(px(6.)).flex_wrap().w_full()
                    .child(div().text_size(t.fs(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(format!("{} · {}", current.name, current.category)))
                    .child(tag(t, format!("调仓 {} 日", current.rebalance_days), t.muted))
                    .child(tag(t, format!("持仓 {} 只", current.hold_n), t.muted))
                    .child(factor_tags),
            )
            .child(div().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(current.description));
        let mut out = div().flex().flex_col().gap(px(14.)).w_full().child(controls);
        if self.quant.wf_error.is_some() || self.quant.wf.is_some() || self.quant.wf_running {
            let mut wf_card = card(t).child(section_header(t, "Walk-forward 样本外检验", Some("扩展窗口重跑 · 仅统计 OOS 区间")).child(tag(t, "固定参数策略", t.muted)));
            if let Some(e) = &self.quant.wf_error {
                wf_card = wf_card.child(banner(t, &format!("样本外验证失败：{e}"), t.up));
            } else if let Some(w) = &self.quant.wf {
                wf_card = wf_card.child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                    .child(stat(t, "样本外总收益", pct(w.oos_return_pct), Some(format!("{} 折复利", w.windows)), Some(t.change_color(w.oos_return_pct))))
                    .child(stat(t, "样本外基准", pct(w.oos_benchmark_pct), Some("股票池等权".into()), Some(t.change_color(w.oos_benchmark_pct))))
                    .child(stat(t, "样本外超额", pct(w.oos_excess_pct), Some(format!("胜出 {} / {} 折", w.positive_folds, w.windows)), Some(t.change_color(w.oos_excess_pct))))
                    .child(stat(t, "最差折", pct(w.worst_fold_pct), Some("单折收益下限".into()), Some(t.change_color(w.worst_fold_pct)))));
                let mut rows = div().flex().flex_col().gap(px(2.)).w_full()
                    .child(table_header(t, &[("折", 40.0, false), ("OOS 区间", 0.0, true), ("策略收益", 82.0, false), ("基准", 76.0, false), ("超额", 76.0, false), ("最大回撤", 80.0, false), ("交易", 52.0, false)]));
                for (i, f) in w.folds.iter().enumerate() {
                    let cells = vec![
                        Cell::w(format!("#{}", f.index), 40.),
                        Cell::flex(format!("{} → {}", f.test_start, f.test_end)),
                        Cell::w(pct(f.return_pct), 82.).color(t.change_color(f.return_pct)),
                        Cell::w(pct(f.benchmark_pct), 76.).color(t.change_color(f.benchmark_pct)),
                        Cell::w(pct(f.excess_pct), 76.).color(t.change_color(f.excess_pct)),
                        Cell::w(format!("{:.2}%", f.max_drawdown_pct), 80.).color(t.down),
                        Cell::w(format!("{}", f.trades), 52.),
                    ];
                    rows = rows.child(table_row(t, &cells, i % 2 == 1));
                }
                wf_card = wf_card.child(rows);
                if !w.note.is_empty() { wf_card = wf_card.child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(w.note.clone())); }
            } else {
                wf_card = wf_card.child(empty_state(t, "正在按扩展窗口重跑回测并统计 OOS 区间…"));
            }
            out = out.child(wf_card);
        }
        if let Some(e) = &self.quant.error {
            return out.child(banner(t, &format!("回测失败：{e}"), t.up));
        }
        if self.quant.running && self.quant.report.is_none() {
            return out.child(
                card(t)
                    .child(section_header(t, "回测运行中", None).child(tag(t, "真实行情 · 真实财报", t.accent)))
                    .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                        .child(stat(t, "数据源", "SQLite 日线".to_string(), Some("前复权".into()), None))
                        .child(stat(t, "策略", format!("{}", current.name), Some(format!("调仓 {} 日", current.rebalance_days)), None))
                        .child(stat(t, "候选池", if self.quant.use_watchlist { "仅自选".into() } else { format!("流动性前 {} 只", self.quant.liquid_count) }, None, None))
                        .child(stat(t, "状态", "计算中".to_string(), Some("K线 / F10 / 因子".into()), Some(t.accent))))
                    .child(div().flex().flex_row().gap(px(10.)).w_full()
                        .child(div().flex().flex_col().gap(px(8.)).flex_1().min_w(px(0.)).child(skeleton_lines(t, 4)))
                        .child(div().flex().flex_col().gap(px(8.)).w(px(260.)).flex_none().child(skeleton_lines(t, 4))))
                    .child(div().w_full().h(px(150.)).rounded(px(10.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border_soft)).flex().items_center().justify_center()
                        .child(div().text_size(t.fs(11.5)).text_color(rgb(t.faint)).child("正在并行读取历史日线与财务快照…"))),
            );
        }
        let Some(rep) = self.quant.report.clone() else {
            return out.child(card(t)
                .child(section_header(t, "回测结果", None).child(tag(t, "待运行", t.muted)))
                .child(empty_state(t, "选择策略与股票池后运行回测；结果包含净值曲线、回撤、交易明细与期末持仓。"))
                .child(div().flex().flex_row().gap(px(6.)).w_full().justify_center()
                    .child(btn(t, "q-run-empty", "运行回测", true, self.quant.running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_backtest(cx))))));
        };
        let m = &rep.metrics;
        let buy_count = rep.trades.iter().filter(|t| t.side == "买入").count();
        let sell_count = rep.trades.iter().filter(|t| t.side == "卖出").count();
        let closed_count = rep.trades.iter().filter(|t| t.pnl.is_some()).count();
        let realized: f64 = rep.trades.iter().filter_map(|t| t.pnl).sum();
        let excess = m.total_return - m.benchmark_return;
        let insufficient = rep.trades.len() < 2 || sell_count == 0 || closed_count < 3;
        let guard = |text: String| -> String { if insufficient { "样本不足".into() } else { text } };
        let mut stats = card(t)
            .child(section_header(t, &format!("{} · {} → {}", rep.strategy_name, rep.start, rep.end), None).child(tag(t, format!("{} 笔记录 · 买 {} / 卖 {}", m.trade_count, buy_count, sell_count), t.muted)))
            .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                .child(stat(t, "总收益（含浮动）", pct(m.total_return * 100.0), None, Some(t.change_color(m.total_return))))
                .child(stat(t, "年化收益", guard(pct(m.annual_return * 100.0)), if insufficient { Some("样本不足".into()) } else { None }, if insufficient { None } else { Some(t.change_color(m.annual_return)) }))
                .child(stat(t, "最大回撤", format!("{:.2}%", m.max_drawdown * 100.0), None, Some(t.down)))
                .child(stat(t, "Sharpe", guard(format!("{:.2}", m.sharpe)), if insufficient { Some("样本不足".into()) } else { None }, None))
                .child(stat(t, "Sortino", guard(format!("{:.2}", m.sortino)), if insufficient { Some("样本不足".into()) } else { None }, None))
                .child(stat(t, "Calmar", guard(format!("{:.2}", m.calmar)), if insufficient { Some("样本不足".into()) } else { None }, None))
                .child(stat(t, "基准收益", pct(m.benchmark_return * 100.0), Some("股票池等权持有".into()), Some(t.change_color(m.benchmark_return))))
                .child(stat(t, "超额收益", pct(excess * 100.0), Some("策略 − 基准".into()), Some(t.change_color(excess))))
                .child(stat(t, "已实现盈亏", format!("{:+.0}", realized), Some(format!("已平仓 {} 笔", closed_count)), Some(t.change_color(realized))))
                .child(stat(t, "胜率", guard(format!("{:.1}%", m.win_rate)), if insufficient { Some("样本不足".into()) } else { Some(format!("盈亏比 {:.2}", m.profit_factor)) }, None)))
            .child(div().text_size(t.fs(11.)).text_color(rgb(t.faint)).child(format!("口径：收盘价逐日估值（持仓市值 + 现金），总收益包含未平仓浮动盈亏；买入/卖出各计一笔记录。累计费用 {:.0}，最佳单日 {:+.2}% / 最差单日 {:+.2}%。", m.fees, m.best_day * 100.0, m.worst_day * 100.0)));
        if insufficient {
            stats = stats.child(banner(
                t,
                &format!(
                    "样本不足：当前区间仅 {} 笔交易记录（买 {} / 卖 {}，已平仓 {} 笔）；年化、Sharpe、Sortino、Calmar 与胜率不具统计意义，已标记为样本不足。请扩大股票池（如 20 只）或拉长回测区间后再评估。",
                    m.trade_count, buy_count, sell_count, closed_count
                ),
                t.warn,
            ));
        }
        let pool_note = format!("候选池：{}；策略要求持仓 {} 只。若通过策略过滤的标的不足，交易记录会明显少于调仓次数。", if self.quant.use_watchlist { "仅自选" } else { "按策略硬过滤后的流动性池（至少 20 只候选）" }, strategy_by_id(&rep.strategy_id).hold_n);
        stats = stats.child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(pool_note));
        let nav: Vec<f64> = rep.curve.iter().map(|p| p.nav / rep.initial_cash).collect();
        let bench: Vec<f64> = rep.curve.iter().map(|p| p.benchmark / rep.initial_cash).collect();
        let dd: Vec<f64> = rep.curve.iter().map(|p| -p.drawdown.abs() * 100.0).collect();
        stats = stats.child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child("指标口径：Sharpe 风险调整收益（>1 较好）· Sortino 仅计下行波动 · Calmar 年化收益/最大回撤 · 最大回撤为净值高点到低点跌幅 · 胜率与盈亏比基于已平仓交易。"));
        let curve_card = card(t)
            .child(section_header(t, "净值曲线", None).child(legend(t, &[("策略净值", t.accent), ("基准（股票池等权）", t.muted)])))
            .child(line_chart(t, vec![(nav, t.accent), (bench, t.muted)], 230.0))
            .child(div().mt(px(6.)).child(section_header(t, "回撤面积", None).child(legend(t, &[("策略回撤", t.down)]))))
            .child(drawdown_chart(t, dd, 112.0));
        let mut trade_rows = div().flex().flex_col().gap(px(1.)).w_full();
        trade_rows = trade_rows.child(table_header(t, &[("日期", 84.0, false), ("股票", 110.0, false), ("方向", 48.0, false), ("价格", 64.0, false), ("数量", 60.0, false), ("金额", 80.0, false), ("费用", 52.0, false), ("盈亏", 76.0, false), ("原因", 0.0, true)]));
        let show_limit = if self.quant.show_all_trades { rep.trades.len() } else { 18.min(rep.trades.len()) };
        for (i, tr) in rep.trades.iter().rev().take(show_limit).enumerate() {
            let cells = vec![
                Cell::w(&tr.date, 84.), Cell::w(&tr.name, 110.), Cell::w(&tr.side, 48.).color(if tr.side == "买入" { t.up } else { t.down }),
                Cell::w(format!("{:.2}", tr.price), 64.), Cell::w(format!("{:.0}", tr.qty), 60.), Cell::w(money(tr.amount), 80.), Cell::w(format!("{:.1}", tr.fee), 52.),
                Cell::w(tr.pnl.map(|p| format!("{:+.0}", p)).unwrap_or_else(|| "--".into()), 76.).color(tr.pnl.map(|p| if p >= 0.0 { t.up } else { t.down }).unwrap_or(t.muted)),
                Cell::flex(&tr.reason),
            ];
            trade_rows = trade_rows.child(table_row(t, &cells, i % 2 == 1));
        }
        let mut pos_row = div().flex().flex_row().gap(px(6.)).flex_wrap().w_full();
        if rep.positions.is_empty() { pos_row = pos_row.child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child("期末空仓")); }
        for (sym, name, qty, value) in &rep.positions { pos_row = pos_row.child(tag(t, &format!("{} {} ×{:.0} ≈ {}", sym, name, qty, money(*value)), t.accent)); }
        let mut monthly = div().flex().flex_row().gap(px(6.)).flex_wrap().w_full();
        for (m, ret) in &rep.monthly {
            monthly = monthly.child(
                div().flex().flex_col().gap(px(1.)).w(px(92.)).px(px(8.)).py(px(5.)).rounded(px(7.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border_soft))
                    .child(div().text_size(t.fs(10.)).text_color(rgb(t.muted)).child(m.clone()))
                    .child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.change_color(*ret))).child(format!("{:+.2}%", ret))),
            );
        }
        let mut warn_box = div().flex().flex_col().gap(px(2.)).w_full();
        for w in &rep.warnings { warn_box = warn_box.child(div().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(format!("· {}", w))); }
        for u in rep.unfilled.iter().take(8) { warn_box = warn_box.child(div().text_size(t.fs(11.)).text_color(rgb(t.warn)).child(format!("· {}", u))); }
        let mut pos_card = card(t).child(section_header(t, "期末持仓", None).child(tag(t, format!("{} 只", rep.positions.len()), t.accent))).child(pos_row);
        if !rep.monthly.is_empty() { pos_card = pos_card.child(divider(t)).child(section_header(t, "月度收益", None)).child(monthly); }
        if !rep.warnings.is_empty() || !rep.unfilled.is_empty() { pos_card = pos_card.child(divider(t)).child(warn_box); }
        let toggle_label = if self.quant.show_all_trades { "收起".to_string() } else { "展开全部".to_string() };
        out = out.child(stats).child(curve_card).child(pos_card)
            .child(card(t).child(section_header(t, "交易明细", None).child(div().flex().flex_row().items_center().gap(px(6.))
                .child(tag(t, if self.quant.show_all_trades { format!("全部 {} 笔", rep.trades.len()) } else { format!("最近 {} / 共 {} 笔", show_limit, rep.trades.len()) }, t.muted))
                .when(rep.trades.len() > 18, |d| d.child(btn(t, "q-trades-toggle", toggle_label, false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.show_all_trades = !this.quant.show_all_trades; cx.notify(); }))))))
                .child(trade_rows));
        out
    }

    fn quant_strategies(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let catalog = strategy_catalog();
        let mut cats: Vec<String> = Vec::new();
        for st in &catalog {
            if !cats.contains(&st.category) {
                cats.push(st.category.clone());
            }
        }
        let mut filter = div().flex().flex_row().items_center().gap(px(5.)).flex_wrap().w_full();
        filter = filter.child(chip_btn(t, "stf-all", "全部", self.quant.strategy_filter.is_empty()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.strategy_filter.clear(); cx.notify(); })));
        for (i, c) in cats.iter().enumerate() {
            let cat = c.clone();
            filter = filter.child(chip_btn(t, eid(format!("stf-{i}")), c.clone(), self.quant.strategy_filter == *c).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { this.quant.strategy_filter = cat.clone(); cx.notify(); })));
        }
        let shown: Vec<_> = catalog.iter().filter(|s| self.quant.strategy_filter.is_empty() || s.category == self.quant.strategy_filter).collect();
        let mut grid = div().flex().flex_row().gap(px(8.)).flex_wrap().w_full();
        for st in &shown {
            let id = st.id.clone();
            let ranks = st.ranks.iter().map(|(f, asc)| format!("{}{}", f.label(), if *asc { "↑" } else { "↓" })).collect::<Vec<_>>().join(" · ");
            let filters = if st.filters.is_empty() { "无过滤".to_string() } else { format!("{} 条过滤", st.filters.len()) };
            grid = grid.child(
                div()
                    .id(eid(format!("st-{}", st.id)))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .w(px(250.))
                    .p(px(10.))
                    .rounded(px(8.))
                    .bg(rgb(t.surface2))
                    .border_1()
                    .border_color(rgb(t.border_soft))
                    .cursor_pointer()
                    .hover(move |s| s.border_color(rgb(t.accent)).bg(rgb(t.surface3)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.quant.strategy = id.clone();
                        this.strategy_input.update(cx, |inp, cx| inp.set_text(id.clone(), cx));
                        this.quant.tab = Some(QuantTab::Backtest);
                        this.run_backtest(cx);
                        this.navigate(Page::Quant, cx);
                    }))
                    .child(div().flex().flex_row().items_center().justify_between().gap(px(4.))
                        .child(tag(t, st.id.to_uppercase(), t.accent))
                        .child(tag(t, st.category.clone(), t.muted)))
                    .child(div().text_size(t.fs(13.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(st.name.clone()))
                    .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(format!("调仓 {} 日 · 持仓 {} 只 · {}", st.rebalance_days, st.hold_n, filters)))
                    .child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(ranks))
                    .child(div().text_size(t.fs(10.5)).text_color(rgb(t.accent_text)).child("运行回测 →")),
            );
        }
        div().flex().flex_col().gap(px(12.)).w_full()
            .child(card(t).child(section_header(t, "策略库", None).child(div().flex().flex_row().items_center().gap(px(5.)).child(tag(t, format!("{} 条", catalog.len()), t.accent)).child(tag(t, format!("显示 {}", shown.len()), t.muted)))).child(filter))
            .child(div().flex().flex_row().gap(px(8.)).flex_wrap().w_full().child(grid))
    }

    fn quant_factors(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        // 因子截面检验（历史价量 → 未来收益）
        let mut eval_watch_seg = seg_group(t);
        eval_watch_seg = eval_watch_seg
            .child(seg_btn(t, "eval-universe-liquid", "流动性池", !self.quant.eval_use_watchlist).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.eval_use_watchlist = false; cx.notify(); })))
            .child(seg_btn(t, "eval-universe-watch", "仅自选", self.quant.eval_use_watchlist).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.eval_use_watchlist = true; cx.notify(); })));
        let mut eval_pool_seg = seg_group(t);
        for n in [12usize, 20, 30] {
            eval_pool_seg = eval_pool_seg.child(seg_btn(t, format!("eval-pool-{n}"), format!("{n}只"), self.quant.eval_pool == n).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { this.quant.eval_pool = n; cx.notify(); })));
        }
        let mut eval_h_seg = seg_group(t);
        for h in [5usize, 10, 20] {
            eval_h_seg = eval_h_seg.child(seg_btn(t, format!("eval-h-{h}"), format!("{h}日"), self.quant.eval_horizon == h).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { this.quant.eval_horizon = h; cx.notify(); })));
        }
        let mut eval_controls = div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full();
        eval_controls = eval_controls
            .child(div().flex().flex_col().gap(px(4.)).child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("股票池")).child(eval_watch_seg))
            .child(div().flex().flex_col().gap(px(4.)).child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("池规模")).child(eval_pool_seg))
            .child(div().flex().flex_col().gap(px(4.)).child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("未来收益窗口")).child(eval_h_seg))
            .child(btn(t, "eval-run", if self.quant.eval_running { "检验中…" } else { "运行因子检验" }, true, self.quant.eval_running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_factor_eval(cx))));
        eval_controls = eval_controls.child(btn(t, "eval-research", if self.quant.research_running { "研发中…" } else { "因子研发闭环" }, false, self.quant.research_running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_factor_research(cx))));
        let mut eval = card(t)
            .child(section_header(t, "因子截面检验", None).child(tag(t, "RankIC · ICIR · 多空", t.accent)))
            .child(eval_controls);
        if let Some(e) = &self.quant.eval_error {
            eval = eval.child(banner(t, &format!("因子检验失败：{e}"), t.up));
        }
        if let Some(report) = &self.quant.eval_report {
            let summary = format!("{} 只 · {} 个评估日 · {} ~ {} · 未来 {} 日", report.symbols, report.periods, if report.start.is_empty() { "--" } else { &report.start }, if report.end.is_empty() { "--" } else { &report.end }, report.horizon);
            eval = eval.child(div().flex().flex_row().items_center().gap(px(6.)).flex_wrap().w_full()
                .child(tag(t, summary, t.accent))
                .child(tag(t, "仅历史价量因子", t.muted)));
            let cell = |text: String, w: f32| div().w(px(w)).flex_none().text_size(t.fs(11.)).text_color(rgb(t.text)).child(text);
            let mut table = div().flex().flex_col().gap(px(2.)).w_full()
                .child(div().flex().flex_row().gap(px(6.)).px(px(8.)).py(px(5.)).rounded(px(6.)).bg(rgb(t.surface2))
                    .child(cell("因子".into(), 130.))
                    .child(cell("类别".into(), 56.))
                    .child(cell("RankIC".into(), 70.))
                    .child(cell("ICIR".into(), 60.))
                    .child(cell("胜率".into(), 56.))
                    .child(cell("多空".into(), 76.))
                    .child(cell("覆盖".into(), 56.)));
            for (i, r) in report.rows.iter().enumerate() {
                let ic_color = if r.rank_ic > 0.0 { t.accent } else { t.muted };
                let ls_color = t.change_color(r.long_short_spread);
                table = table.child(div().flex().flex_row().items_center().gap(px(6.)).px(px(8.)).py(px(5.)).rounded(px(5.)).when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                    .child(div().w(px(130.)).flex_none().text_size(t.fs(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(r.label.clone()))
                    .child(div().w(px(56.)).flex_none().child(tag(t, r.category.clone(), t.muted)))
                    .child(div().w(px(70.)).flex_none().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(ic_color)).child(format!("{:+.3}", r.rank_ic)))
                    .child(div().w(px(60.)).flex_none().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(t.text)).child(format!("{:.2}", r.icir)))
                    .child(div().w(px(56.)).flex_none().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(format!("{:.0}%", r.positive_rate * 100.0)))
                    .child(div().w(px(76.)).flex_none().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(ls_color)).child(pct(r.long_short_spread * 100.0)))
                    .child(div().w(px(56.)).flex_none().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(format!("{:.0}%", r.coverage * 100.0))));
            }
            eval = eval.child(table);
            eval = eval.child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(format!("{} · {} 条因子 · 非重叠 {} 日采样；RankIC 为因子值与未来收益的秩相关，ICIR 按 252/{} 年化。", report.source, report.rows.len(), report.step, report.horizon)));
        } else if self.quant.eval_running {
            eval = eval.child(empty_state(t, "正在读取历史日线并计算截面 RankIC…"));
        } else {
            eval = eval.child(empty_state(t, "选择股票池与未来收益窗口，运行因子截面检验。"));
        }
        if let Some(e) = &self.quant.research_error {
            eval = eval.child(banner(t, &format!("因子研发失败：{e}"), t.up));
        }
        if let Some(r) = &self.quant.research {
            let passed = r.selected.iter().filter(|f| f.passed).count();
            eval = eval.child(divider(t))
                .child(section_header(t, "因子研发闭环（训练 → 验证）", Some("72% 训练 / 28% 验证 · 训练标签不跨切分日")).child(tag(t, format!("通过 {}/{}", passed, r.selected.len()), if passed > 0 { t.good } else { t.warn })))
                .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                    .child(tag(t, format!("切分日 {}", r.split_date), t.muted))
                    .child(tag(t, format!("训练期 {} 段", r.train_periods), t.muted))
                    .child(tag(t, format!("验证期 {} 段", r.test_periods), t.muted))
                    .child(tag(t, format!("候选 {}", r.candidates_evaluated), t.muted)));
            if r.selected.is_empty() {
                eval = eval.child(empty_state(t, if r.note.is_empty() { "训练或验证样本不足" } else { &r.note }));
            } else {
                let mut rows = div().flex().flex_col().gap(px(2.)).w_full()
                    .child(table_header(t, &[("因子", 120.0, false), ("训练RankIC", 88.0, false), ("训练ICIR", 78.0, false), ("验证RankIC", 88.0, false), ("验证ICIR", 78.0, false), ("IC衰减", 66.0, false), ("结论", 0.0, true)]));
                for (i, f) in r.selected.iter().enumerate() {
                    let cells = vec![
                        Cell::w(format!("{} · {}", f.label, f.category), 120.),
                        Cell::w(format!("{:+.3}", f.train_rank_ic), 88.).color(t.change_color(f.train_rank_ic)),
                        Cell::w(format!("{:.2}", f.train_icir), 78.),
                        Cell::w(if f.test_rank_ic.is_finite() { format!("{:+.3}", f.test_rank_ic) } else { "缺失".into() }, 88.).color(if f.test_rank_ic.is_finite() { t.change_color(f.test_rank_ic) } else { t.muted }),
                        Cell::w(format!("{:.2}", f.test_icir), 78.),
                        Cell::w(format!("{:.0}%", f.ic_decay * 100.0), 66.),
                        Cell::flex(if f.passed { "通过样本外确认".to_string() } else { "未通过（方向反转/幅度不足）".to_string() }).color(if f.passed { t.good } else { t.warn }),
                    ];
                    rows = rows.child(table_row(t, &cells, i % 2 == 1));
                }
                eval = eval.child(rows);
            }
            if !r.note.is_empty() { eval = eval.child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(r.note.clone())); }
        }
        root = root.child(eval);
        // 因子实验室（真实计算）
        let lab_head = div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
            .child(field(t, "股票代码", self.factor_input.clone()))
            .child(btn(t, "factor-run", if self.quant.factor_loading { "计算中…" } else { "计算 65 因子" }, true, self.quant.factor_loading).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.load_factors(cx))));
        let mut lab = div().flex().flex_col().gap(px(8.)).w_full().child(lab_head);
        if let Some(e) = &self.quant.factor_error { lab = lab.child(banner(t, &format!("因子计算失败：{e}"), t.warn)); }
        if self.quant.factor_rows.is_empty() {
            lab = lab.child(empty_state(t, if self.quant.factor_loading { "计算中…" } else { "输入代码计算因子" }));
        } else {
            let mut grid = div().flex().flex_row().gap(px(6.)).flex_wrap().w_full();
            for (i, row) in self.quant.factor_rows.iter().enumerate() {
                let color = t.palette()[i % 6];
                let pct_opt = self.quant.factor_percentiles.iter().find(|(n, _)| n == &row.name).map(|(_, p)| *p);
                grid = grid.child(
                    div().flex().flex_col().gap(px(3.)).w(px(178.)).p(px(8.)).rounded(px(8.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border))
                        .child(div().flex().flex_row().items_center().justify_between().gap(px(4.))
                            .child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(row.description.clone()))
                            .child(tag(t, &row.category, color)))
                        .child(div().flex().flex_row().items_baseline().justify_between()
                            .child(div().font_family("JetBrains Mono").text_size(t.fs(14.)).font_weight(FontWeight::BOLD).text_color(rgb(if row.display == "缺失" { t.muted } else { t.accent_text })).child(row.display.clone()))
                            .when_some(pct_opt, |d, p| d.child(div().text_size(t.fs(9.5)).text_color(rgb(t.muted)).child(format!("分位 {:.0}%", p)))))
                        .when_some(pct_opt, |d, p| d.child(div().w_full().h(px(3.)).rounded(px(99.)).bg(rgb(t.surface3)).child(div().h_full().w(gpui::relative((p / 100.0).clamp(0.0, 1.0) as f32)).rounded(px(99.)).bg(rgb(color)))))
                        .child(div().text_size(t.fs(9.5)).text_color(rgb(t.faint)).child(row.name.clone())),
                );
            }
            lab = lab.child(div().text_size(t.fs(13.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(format!("{} · 65 因子", self.quant.factor_symbol))).child(grid);
            lab = lab.child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child("分位 = 该因子在全部 A 股截面中的百分位（0–100，越高表示数值越大，不代表越好）；未标分位的是基于个股自身历史计算的因子。"));
        }
        root = root.child(card(t).child(section_header(t, "因子实算（65）", None)).child(lab));

        // 因子目录
        let factors = factor_catalog();
        let mut tiles = div().flex().flex_row().gap(px(6.)).flex_wrap().w_full();
        for (i, (name, cat, desc)) in factors.iter().enumerate() {
            let color = t.palette()[i % 6];
            tiles = tiles.child(
                div().flex().flex_col().gap(px(2.)).w(px(170.)).p(px(8.)).rounded(px(8.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border))
                    .child(div().flex().flex_row().items_center().justify_between().gap(px(4.))
                        .child(div().text_size(t.fs(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(desc.to_string()))
                        .child(tag(t, cat, color)))
                    .child(div().text_size(t.fs(9.5)).text_color(rgb(t.faint)).child(name.clone())),
            );
        }
        root = root.child(card(t).child(section_header(t, "因子目录（65）", None)).child(tiles));

        root
    }

    fn quant_rl(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        let controls = card(t)
            .child(section_header(t, "强化学习实验", None))
            .child(div().flex().flex_row().items_center().gap(px(6.)).flex_wrap()
                .child(chip_btn(t, "rl-mode-w", "仅自选股", self.quant.use_watchlist).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.use_watchlist = true; cx.notify(); })))
                .child(chip_btn(t, "rl-mode-l", "全市场流动性前6 + 自选", !self.quant.use_watchlist).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.use_watchlist = false; cx.notify(); })))
                .child(chip_btn(t, "rl-ep-20", "20 轮", self.quant.episodes == 20).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.episodes = 20; cx.notify(); })))
                .child(chip_btn(t, "rl-ep-50", "50 轮", self.quant.episodes == 50).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.episodes = 50; cx.notify(); })))
                .child(chip_btn(t, "rl-ep-100", "100 轮", self.quant.episodes == 100).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.quant.episodes = 100; cx.notify(); })))
                .child(btn(t, "rl-run", if self.quant.rl_running { "训练中…" } else { "运行 RL 实验" }, true, self.quant.rl_running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_rl(cx)))));
        root = root.child(controls);
        if let Some(e) = &self.quant.rl_error { return root.child(banner(t, &format!("RL 实验失败：{e}"), t.up)); }
        if self.quant.rl_running && self.quant.rl.is_none() { return root.child(card(t).child(empty_state(t, "训练中…"))); }
        let Some(rep) = self.quant.rl.clone() else { return root.child(card(t).child(empty_state(t, "选择参数后运行"))); };
        let m = &rep.metrics;
        let stats = card(t).child(section_header(t, "RL 评估结果", None))
            .child(div().flex().flex_row().gap(px(8.)).flex_wrap().w_full()
                .child(stat(t, "训练轮数", format!("{}", rep.episodes), None, None))
                .child(stat(t, "评估总收益", pct(m.total_return * 100.0), None, Some(t.change_color(m.total_return))))
                .child(stat(t, "年化收益", pct(m.annual_return * 100.0), None, Some(t.change_color(m.annual_return))))
                .child(stat(t, "最大回撤", format!("{:.2}%", m.max_drawdown * 100.0), None, Some(t.down)))
                .child(stat(t, "Sharpe", format!("{:.2}", m.sharpe), None, None))
                .child(stat(t, "基准收益", pct(m.benchmark_return * 100.0), Some("等权基准".into()), None))
                .child(stat(t, "胜率", format!("{:.1}%", m.win_rate), None, None))
                .child(stat(t, "特征", rep.feature_names.join(" / "), None, None)));
        let nav: Vec<f64> = rep.equity_curve.iter().map(|p| p.nav / 100.0).collect();
        let bench: Vec<f64> = rep.equity_curve.iter().map(|p| p.benchmark / 100.0).collect();
        let curve = card(t).child(section_header(t, "评估净值曲线", None))
            .child(legend(t, &[("RL 策略", t.accent), ("等权基准", t.muted)]))
            .child(line_chart(t, vec![(nav, t.accent), (bench, t.muted)], 200.0));
        let train = card(t).child(section_header(t, "训练曲线（每轮累计收益 %）", None))
            .child(line_chart(t, vec![(rep.train_curve.clone(), t.ma20)], 140.0));
        root.child(stats).child(curve).child(train)
    }
}
