//! 持仓与交易日志：流水回放、组合风险体检、VaR/ES、风险贡献、相关性、压力情景。

use crate::icons::{icon, Icon};
use crate::state::VernierApp;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use vernier_core::domain::TradeSide;
use vernier_core::journal::PLAYBOOKS;
use vernier_core::util::{money, pct};

impl VernierApp {
    pub fn page_portfolio(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        let right = div().flex().flex_row().gap(px(6.)).flex_wrap()
            .child(btn(t, "pf-ai", if self.portfolio.ai_running { "诊断中…" } else { "DeepSeek 持仓诊断" }, false, self.portfolio.ai_running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_portfolio_ai(cx))))
            .child(btn(t, "pf-refresh", if self.portfolio.loading { "计算中…" } else { "刷新体检" }, true, self.portfolio.loading).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.load_portfolio(cx))));
        root = root.child(page_title(t, "持仓日志", "", Some(right)));
        if let Some(e) = &self.portfolio.error { root = root.child(banner(t, &format!("加载失败：{e}"), t.up)); }

        let tab = self.portfolio.tab;
        let trade_count = self.portfolio.ledger.trades.len();
        let mut tabs = tab_bar(t);
        tabs = tabs
            .child(tab_btn(t, "pf-tab-overview", "持仓概览", tab == 0).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.tab = 0; cx.notify(); })))
            .child(tab_btn(t, "pf-tab-risk", "风险体检", tab == 1).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.tab = 1; cx.notify(); })))
            .child(tab_btn(t, "pf-tab-stress", "压力测试", tab == 2).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.tab = 2; cx.notify(); })))
            .child(tab_btn(t, "pf-tab-trades", format!("交易流水 {}", trade_count), tab == 3).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.tab = 3; cx.notify(); })))
            .child(tab_btn(t, "pf-tab-opt", "组合优化", tab == 4).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.tab = 4; cx.notify(); })));
        root = root.child(tabs);

        match tab {
            0 => {
                let Some(check) = self.portfolio.check.clone() else {
                    root = root.child(card(t).child(empty_state(t, if self.portfolio.loading { "正在计算组合…" } else { "暂无组合数据" })));
                    return root;
                };
                let s = &check.ledger;
                let m = &check.metrics;
                let mv: f64 = s.holdings.iter().map(|h| h.market_value).sum();
                root = root.child(card(t)
                    .child(section_header(t, "组合概览", None).child(tag(t, format!("持仓 {} 只 · 现金 {:.1}%", s.holdings.len(), if s.total_asset > 0.0 { s.cash / s.total_asset * 100.0 } else { 0.0 }), t.accent)))
                    .child(div().flex().flex_row().gap(px(2.)).flex_wrap().w_full()
                        .child(metric(t, "总资产", format!("{:.2}", s.total_asset), Some(format!("市值 {}", money(mv))), None))
                        .child(metric(t, "可用现金", format!("{:.2}", s.cash), None, None))
                        .child(metric(t, "已实现盈亏", format!("{:+.2}", s.realized_pnl), Some(format!("费用 {:.2}", s.total_fees)), Some(t.change_color(s.realized_pnl))))
                        .child(metric(t, "累计收益 TWR", pct(m.total_return * 100.0), Some(format!("年化 {:.1}%", m.xirr * 100.0)), Some(t.change_color(m.total_return))))
                        .child(metric(t, "年化波动", format!("{:.1}%", m.annual_vol * 100.0), None, None))
                        .child(metric(t, "最大回撤", format!("{:.2}%", m.max_drawdown * 100.0), None, Some(t.down)))
                        .child(metric(t, "集中度 HHI", format!("{:.2}", m.hhi), Some(format!("前3权重 {:.1}%", m.top3_weight)), None)))
                    .when(!s.bad_rows.is_empty(), |d| d.child(banner(t, &format!("已忽略坏行：{}", s.bad_rows.join("；")), t.warn))));
                let cash_pct = if s.total_asset > 0.0 { (s.cash / s.total_asset * 100.0).max(0.0) } else { 100.0 };
                let mut items: Vec<(String, f64, u32)> = s.holdings.iter().take(6).map(|h| (format!("{} {}", h.symbol, h.name), h.weight, t.palette()[0])).collect();
                for (i, item) in items.iter_mut().enumerate() {
                    item.2 = t.palette()[i % 6];
                }
                if s.holdings.is_empty() {
                    items = vec![("现金".into(), 100.0, t.muted)];
                } else if cash_pct > 0.5 {
                    items.push(("现金".into(), cash_pct, t.muted));
                }
                let alloc_card = card(t).flex_1().min_w(px(480.)).justify_between()
                    .child(section_header(t, "资产配置", None).child(tag(t, if s.holdings.is_empty() { "空仓 · 100% 现金".into() } else { format!("{} 只持仓 · 现金 {:.1}%", s.holdings.len(), cash_pct) }, t.muted)))
                    .child(donut_chart(t, items, 144.0))
                    .child(div().text_size(t.fs(11.5)).text_color(rgb(t.muted)).child(if s.holdings.is_empty() { "尚未建立持仓。录入交易流水或导入券商 CSV 后，将按真实行情计算权重、收益与风险。" } else { "按最新收盘价计算持仓权重；现金占比 = 可用现金 / 总资产。" }))
                    .child(div().flex().flex_row().gap(px(2.)).w_full()
                        .child(metric(t, "持仓数量", format!("{} 只", s.holdings.len()), None, None))
                        .child(metric(t, "现金占比", format!("{:.1}%", cash_pct), None, None))
                        .child(metric(t, "累计收益 TWR", pct(m.total_return * 100.0), None, Some(t.change_color(m.total_return)))));

                let risk_card = card(t).w(px(360.)).flex_none().justify_between()
                    .child(section_header(t, "风险摘要", None).child(tag(t, if s.holdings.is_empty() { "待建仓" } else { "实时测算" }, if s.holdings.is_empty() { t.muted } else { t.accent })))
                    .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                        .child(stat(t, "VaR 95%", if s.holdings.is_empty() { "--".into() } else { format!("{:.2}%", m.var95 * 100.0) }, Some("单日损失分位".into()), Some(if s.holdings.is_empty() { t.muted } else { t.warn })))
                        .child(stat(t, "ES 95%", if s.holdings.is_empty() { "--".into() } else { format!("{:.2}%", m.es95 * 100.0) }, Some("尾部平均损失".into()), Some(if s.holdings.is_empty() { t.muted } else { t.warn })))
                        .child(stat(t, "年化波动", if s.holdings.is_empty() { "--".into() } else { format!("{:.1}%", m.annual_vol * 100.0) }, Some("近 180 日".into()), None))
                        .child(stat(t, "最大回撤", if s.holdings.is_empty() { "--".into() } else { format!("{:.2}%", m.max_drawdown * 100.0) }, Some("历史曲线".into()), Some(if s.holdings.is_empty() { t.muted } else { t.down }))))
                    .child(divider(t))
                    .child(if s.holdings.is_empty() {
                        let mut steps = div().flex().flex_col().gap(px(6.)).w_full();
                        for (idx, title, desc) in [
                            ("01", "录入交易流水", "填写代码、方向、价格与数量"),
                            ("02", "导入券商 CSV", "自动识别同花顺 / 券商成交记录"),
                            ("03", "生成风险体检", "VaR / 波动 / 相关性 / 压力测试"),
                        ] {
                            steps = steps.child(div().flex().flex_row().items_center().gap(px(8.)).w_full()
                                .child(div().w(px(22.)).h(px(22.)).flex_none().flex().items_center().justify_center().rounded(px(6.)).bg(rgb(t.accent_soft)).text_size(t.fs(10.)).font_family("JetBrains Mono").font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.accent_text)).child(idx))
                                .child(div().flex().flex_col().gap(px(0.))
                                    .child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(title))
                                    .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(desc))));
                        }
                        steps
                    } else {
                        div().flex().flex_col().gap(px(5.)).w_full()
                            .child(div().text_size(t.fs(11.5)).text_color(rgb(t.text)).child(format!("前 3 大权重 {:.1}% · 集中度 HHI {:.2}", m.top3_weight, m.hhi)))
                            .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("相关性矩阵、行业暴露与压力情景可在「风险体检」查看。"))
                    })
                    .child(btn(t, "pf-risk-shortcut", "查看风险体检", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.tab = 1; cx.notify(); })));

                root = root.child(div().flex().flex_row().flex_wrap().gap(px(14.)).items_stretch().w_full()
                    .child(alloc_card)
                    .child(risk_card));

                let mut ai_box = div().flex().flex_col().gap(px(6.)).w_full();
                if self.portfolio.ai_running {
                    ai_box = ai_box.child(div().flex().flex_row().items_center().gap(px(7.)).py(px(6.))
                        .child(icon(t, Icon::Sparkles, 14.0, t.accent))
                        .child(div().text_size(t.fs(11.5)).text_color(rgb(t.muted)).child("正在读取持仓、风险指标与最新行情，生成组合诊断…")));
                } else if let Some(c) = &self.portfolio.ai_comment {
                    ai_box = ai_box.child(div().text_size(t.fs(12.)).line_height(px(19.)).text_color(rgb(t.text)).child(c.clone()));
                } else if let Some(e) = &self.portfolio.ai_error {
                    ai_box = ai_box.child(banner(t, &format!("AI 诊断失败：{e}"), t.warn));
                } else {
                    ai_box = ai_box.child(div().flex().flex_row().items_center().justify_between().gap(px(8.)).w_full().py(px(4.))
                        .child(div().flex().flex_row().items_center().gap(px(7.))
                            .child(icon(t, Icon::Sparkles, 14.0, t.accent))
                            .child(div().text_size(t.fs(11.5)).text_color(rgb(t.muted)).child(if s.holdings.is_empty() { "建立持仓后，可生成组合风险、集中度与操作建议诊断。" } else { "基于当前持仓、风险指标与最新行情生成组合诊断。" })))
                        .child(btn(t, "pf-ai-empty", "生成持仓诊断", false, s.holdings.is_empty()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_portfolio_ai(cx)))));
                }
                root = root.child(card(t).child(section_header(t, "AI 持仓诊断", None).child(tag(t, "DeepSeek", if self.portfolio.ai_comment.is_some() { t.good } else { t.muted }))).child(ai_box));

                let mut hrows = div().flex().flex_col().gap(px(1.)).w_full();
                hrows = hrows.child(table_header(t, &[("股票", 0.0, true), ("数量", 56.0, false), ("成本价", 62.0, false), ("现价", 62.0, false), ("市值", 80.0, false), ("浮动盈亏", 76.0, false), ("盈亏%", 62.0, false), ("权重", 54.0, false)]));
                if s.holdings.is_empty() {
                    hrows = hrows.child(div().w_full().py(px(6.)).child(empty_state(t, "暂无持仓记录，录入交易流水后在此显示持仓明细。")));
                }
                for (i, h) in s.holdings.iter().enumerate() {
                    let sym = h.symbol.clone();
                    let cells = vec![
                        Cell::flex(format!("{} {}", h.symbol, h.name)).bold(),
                        Cell::w(format!("{:.0}", h.qty), 56.),
                        Cell::w(format!("{:.2}", h.avg_cost), 62.),
                        Cell::w(format!("{:.2}", h.price), 62.).color(t.change_color(h.pnl)),
                        Cell::w(money(h.market_value), 80.),
                        Cell::w(format!("{:+.0}", h.pnl), 76.).color(t.change_color(h.pnl)),
                        Cell::w(pct(h.pnl_pct), 62.).color(t.change_color(h.pnl_pct)),
                        Cell::w(format!("{:.1}%", h.weight), 54.).color(t.accent),
                    ];
                    hrows = hrows.child(table_row_clickable(t, eid(format!("pf-holding-{i}")), &cells, i % 2 == 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx))));
                }
                root = root.child(card(t).child(section_header(t, "当前持仓", None).child(tag(t, format!("{} 只", s.holdings.len()), t.muted))).child(hrows));
            }
            1 => {
                let Some(check) = self.portfolio.check.clone() else {
                    root = root.child(card(t).child(empty_state(t, if self.portfolio.loading { "正在计算风险指标…" } else { "暂无组合数据" })));
                    return root;
                };
                if check.ledger.holdings.is_empty() {
                    root = root.child(card(t)
                        .child(section_header(t, "风险体检", None).child(tag(t, "待建仓", t.muted)))
                        .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                            .child(stat(t, "VaR 95%", "--".to_string(), Some("单日损失分位".into()), Some(t.warn)))
                            .child(stat(t, "ES 95%", "--".to_string(), Some("尾部平均损失".into()), Some(t.warn)))
                            .child(stat(t, "VaR 99%", "--".to_string(), Some("极端损失分位".into()), Some(t.up)))
                            .child(stat(t, "ES 99%", "--".to_string(), Some("极端尾部损失".into()), Some(t.up)))
                            .child(stat(t, "年化波动", "--".to_string(), Some("近 180 日".into()), None))
                            .child(stat(t, "最大回撤", "--".to_string(), Some("历史曲线".into()), None)))
                        .child(empty_state(t, "当前空仓，暂无风险指标。先在「交易流水」录入或导入成交记录，系统会自动计算 VaR/ES、波动率、相关性与行业暴露。"))
                        .child(div().flex().flex_row().gap(px(6.)).child(btn(t, "pf-risk-go-trades", "去录入 / 导入交易流水", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.tab = 3; cx.notify(); })))));
                    return root;
                }
                let m = &check.metrics;
                let mut risk = div().flex().flex_col().gap(px(10.)).w_full();
                risk = risk.child(
                    div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                        .child(stat(t, "VaR 95%", format!("{:.2}%", m.var95 * 100.0), Some("单日损失分位".into()), Some(t.warn)))
                        .child(stat(t, "ES 95%", format!("{:.2}%", m.es95 * 100.0), Some("尾部平均损失".into()), Some(t.warn)))
                        .child(stat(t, "VaR 99%", format!("{:.2}%", m.var99 * 100.0), None, Some(t.up)))
                        .child(stat(t, "ES 99%", format!("{:.2}%", m.es99 * 100.0), None, Some(t.up))),
                );
                if !m.gaps.is_empty() {
                    risk = risk.child(banner(t, &format!("数据缺口：{}", m.gaps.join("；")), t.warn));
                }
                let rc_bars: Vec<(String, f64, Option<String>)> = m.risk_contributions.iter().map(|(sym, v)| (sym.clone(), v.max(0.0), Some(format!("{:.1}%", v)))).collect();
                let ind_bars: Vec<(String, f64, Option<String>)> = m.industry_exposure.iter().map(|(name, v)| (name.clone(), *v, Some(format!("{:.1}%", v)))).collect();
                let max_rc = rc_bars.iter().map(|x| x.1).fold(0.0_f64, f64::max).max(1.0);
                let max_ind = ind_bars.iter().map(|x| x.1).fold(0.0_f64, f64::max).max(1.0);
                risk = risk
                    .child(divider(t))
                    .child(div().flex().flex_row().flex_wrap().gap(px(16.)).items_start().w_full()
                        .child(div().flex().flex_col().gap(px(5.)).flex_1().min_w(px(300.)).child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("风险贡献（方差占比）")).child(hbar_list(t, rc_bars, max_rc, t.accent)))
                        .child(div().flex().flex_col().gap(px(5.)).flex_1().min_w(px(300.)).child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("行业暴露")).child(hbar_list(t, ind_bars, max_ind, t.ma10))));
                if !m.correlation.is_empty() && m.symbols.len() <= 8 {
                    let mut grid = div().flex().flex_col().gap(px(2.)).w_full();
                    let mut head = div().flex().flex_row().gap(px(2.)).child(div().w(px(96.)).flex_none().text_size(t.fs(10.)).text_color(rgb(t.muted)).child("相关性"));
                    for sym in &m.symbols {
                        head = head.child(div().w(px(68.)).flex_none().text_size(t.fs(10.)).text_color(rgb(t.muted)).child(sym.clone()));
                    }
                    grid = grid.child(head);
                    for (i, row) in m.correlation.iter().enumerate() {
                        let mut r = div().flex().flex_row().gap(px(2.)).child(div().w(px(96.)).flex_none().text_size(t.fs(10.)).text_color(rgb(t.text)).child(m.symbols[i].clone()));
                        for v in row {
                            let (bg, c) = if *v > 0.6 { (t.up_soft, t.up) } else if *v < -0.1 { (t.down_soft, t.down) } else { (t.surface2, t.muted) };
                            r = r.child(div().w(px(68.)).flex_none().px(px(4.)).py(px(2.)).rounded(px(4.)).bg(rgb(bg)).text_size(t.fs(10.)).text_color(rgb(c)).child(format!("{:.2}", v)));
                        }
                        grid = grid.child(r);
                    }
                    risk = risk.child(divider(t)).child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("相关性矩阵（近 180 日日收益）")).child(grid);
                }
                root = root.child(card(t).child(section_header(t, "风险体检", None)).child(risk));
            }
            2 => {
                let Some(check) = self.portfolio.check.clone() else {
                    root = root.child(card(t).child(empty_state(t, if self.portfolio.loading { "正在计算压力情景…" } else { "暂无组合数据" })));
                    return root;
                };
                if check.ledger.holdings.is_empty() {
                    root = root.child(card(t).child(section_header(t, "压力测试", None)).child(empty_state(t, "当前空仓，无法计算压力情景收益。先录入或导入持仓交易记录，系统将基于真实历史行情回放压力区间。")).child(div().flex().flex_row().gap(px(6.)).child(btn(t, "pf-stress-go-trades", "去录入 / 导入交易流水", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.tab = 3; cx.notify(); })))));
                    return root;
                }
                let mut sc_rows = div().flex().flex_col().gap(px(1.)).w_full();
                sc_rows = sc_rows.child(table_header(t, &[("情景", 126.0, false), ("区间", 150.0, false), ("组合收益", 70.0, false), ("最大回撤", 70.0, false), ("最差单日", 70.0, false), ("基准收益", 70.0, false), ("覆盖率", 56.0, false)]));
                for (i, sc) in check.scenarios.iter().enumerate() {
                    let cells = vec![
                        Cell::w(&sc.name, 126.).bold(),
                        Cell::w(format!("{} ~ {}", sc.start, sc.end), 150.).color(t.muted),
                        Cell::w(pct(sc.portfolio_return), 70.).color(t.change_color(sc.portfolio_return)),
                        Cell::w(format!("{:.2}%", sc.max_drawdown), 70.).color(t.down),
                        Cell::w(format!("{:.2}%", sc.worst_day), 70.).color(t.down),
                        Cell::w(pct(sc.benchmark_return), 70.).color(t.change_color(sc.benchmark_return)),
                        Cell::w(format!("{:.0}%", sc.coverage), 56.),
                    ];
                    sc_rows = sc_rows.child(table_row(t, &cells, i % 2 == 1));
                }
                if check.scenarios.is_empty() {
                    sc_rows = sc_rows.child(empty_state(t, "暂无持仓，无法进行压力测试"));
                }
                root = root.child(card(t).child(section_header(t, "压力测试", None).child(tag(t, format!("{} 个情景", check.scenarios.len()), t.muted))).child(sc_rows));
            }
            3 => {
                let mut play_chips = div().flex().flex_row().gap(px(5.)).flex_wrap();
                for (i, p) in PLAYBOOKS.iter().enumerate() {
                    let active = self.portfolio.playbook_idx % PLAYBOOKS.len() == i;
                    play_chips = play_chips.child(chip_btn(t, eid(format!("pf-pb-{i}")), *p, active).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { this.portfolio.playbook_idx = i; cx.notify(); })));
                }
                let form = card(t)
                    .child(section_header(t, "录入交易流水", None).child(div().flex().flex_row().items_center().gap(px(6.))
                        .child(tag(t, format!("初始资金 {:.0} · 费用 5 元", self.portfolio.ledger.initial_cash), t.muted))
                        .child(btn(t, "pf-clear", "清空流水", false, self.portfolio.ledger.trades.is_empty()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_confirm(crate::state::ConfirmDialog { title: "清空交易流水".into(), message: "将删除本地全部交易流水记录，无法恢复。".into(), confirm_label: "清空".into(), danger: true, action: crate::state::ConfirmAction::ClearTrades }, cx))))))
                    .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                        .child(div().w(px(150.)).child(field(t, "股票代码", self.trade_symbol_input.clone())))
                        .child(div().w(px(170.)).child(field(t, "成交价（留空取现价）", self.trade_price_input.clone())))
                        .child(div().w(px(110.)).child(field(t, "数量（股）", self.trade_qty_input.clone())))
                        .child(btn(t, "pf-add", "保存流水", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.add_trade(cx)))))
                    .child(div().flex().flex_row().items_center().gap(px(8.)).flex_wrap()
                        .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("方向"))
                        .child(chip_btn(t, "pf-side-buy", "买入", self.portfolio.side_buy).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.side_buy = true; cx.notify(); })))
                        .child(chip_btn(t, "pf-side-sell", "卖出", !self.portfolio.side_buy).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.portfolio.side_buy = false; cx.notify(); })))
                        .child(div().w(px(1.)).h(px(16.)).bg(rgb(t.border_soft)))
                        .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("玩法"))
                        .child(play_chips));
                root = root.child(form);
                let import_card = card(t)
                    .child(section_header(t, "从 CSV 导入", None).child(tag(t, "支持同花顺/券商导出", t.accent)))
                    .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                        .child(div().flex_1().min_w(px(320.)).child(field(t, "CSV 文件路径（支持 UTF-8 / GBK 编码）", self.trade_csv_input.clone())))
                        .child(btn_icon(t, "pf-pick-csv", Icon::Upload, "选择文件", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.pick_trade_csv(cx))))
                        .child(btn(t, "pf-import-csv", "导入 CSV", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.import_trades(cx)))))
                    .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("自动识别表头列：成交日期、证券代码、证券名称、操作（买入/卖出）、成交价格、成交数量、手续费；示例：成交日期,证券代码,证券名称,操作,成交价格,成交数量,手续费"));
                root = root.child(import_card);

                let mut trows = div().flex().flex_col().gap(px(1.)).w_full();
                trows = trows.child(table_header(t, &[("日期", 86.0, false), ("股票", 130.0, false), ("方向", 54.0, false), ("价格", 74.0, false), ("数量", 68.0, false), ("费用", 54.0, false), ("玩法", 56.0, false), ("备注", 0.0, true)]));
                let mut trades = self.portfolio.ledger.trades.clone();
                trades.sort_by(|a, b| b.date.cmp(&a.date));
                if trades.is_empty() {
                    trows = trows.child(empty_state(t, "暂无交易流水"));
                }
                for (i, tr) in trades.iter().take(30).enumerate() {
                    let side_color = if tr.side == TradeSide::Buy { t.up } else { t.down };
                    let cells = vec![
                        Cell::w(&tr.date, 86.).color(t.muted),
                        Cell::w(format!("{} {}", tr.symbol, tr.name), 130.).bold(),
                        Cell::w(if tr.side == TradeSide::Buy { "买入" } else { "卖出" }, 54.).color(side_color),
                        Cell::w(format!("{:.2}", tr.price), 74.),
                        Cell::w(format!("{:.0}", tr.qty), 68.),
                        Cell::w(format!("{:.1}", tr.fee), 54.),
                        Cell::w(&tr.playbook, 56.).color(t.accent),
                        Cell::flex(&tr.note).color(t.muted),
                    ];
                    trows = trows.child(table_row(t, &cells, i % 2 == 1));
                }
                root = root.child(card(t).child(section_header(t, "交易流水", None).child(div().flex().flex_row().items_center().gap(px(5.))
                    .child(tag(t, format!("{} 笔", self.portfolio.ledger.trades.len()), t.accent))
                    .child(btn_icon(t, "pf-export-csv", Icon::Download, "导出 CSV", false, self.portfolio.ledger.trades.is_empty()).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.export_trades_csv(cx)))))).child(trows));
            }
            _ => {
                let mut cap_seg = seg_group(t);
                for w in [0.25f64, 0.35, 0.50] {
                    cap_seg = cap_seg.child(seg_btn(t, format!("pf-opt-cap-{}", (w * 100.0) as i32), format!("单票≤{:.0}%", w * 100.0), (self.portfolio.opt_max_weight - w).abs() < 1e-6).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { this.portfolio.opt_max_weight = w; cx.notify(); })));
                }
                root = root.child(card(t)
                    .child(section_header(t, "组合优化", Some("真实历史日收益协方差 · 对角收缩 20% · 最小方差 + 换手惩罚")).child(tag(t, format!("目标函数 min wᵀΣw · 单票≤{:.0}%", self.portfolio.opt_max_weight * 100.0), t.accent)))
                    .child(div().flex().flex_row().items_end().gap(px(8.)).flex_wrap().w_full()
                        .child(div().flex().flex_col().gap(px(4.)).child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("单票权重上限")).child(cap_seg))
                        .child(btn(t, "pf-opt-run", if self.portfolio.opt_running { "优化中…" } else { "生成优化权重" }, true, self.portfolio.opt_running).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_optimize(cx)))))
                    .child(div().text_size(t.fs(11.)).text_color(rgb(t.muted)).child("使用持仓（无持仓时用自选）真实日线估计协方差，在仅做多与单票上限约束下求解最小方差权重；不预测收益，不构成投资建议。")));
                if let Some(e) = &self.portfolio.opt_error {
                    root = root.child(banner(t, &format!("组合优化失败：{e}"), t.up));
                }
                if self.portfolio.opt_running && self.portfolio.opt.is_none() {
                    root = root.child(card(t).child(empty_state(t, "正在读取真实日收益、估计协方差并求解约束权重…")));
                }
                if let Some(o) = &self.portfolio.opt {
                    root = root.child(card(t)
                        .child(section_header(t, "优化结果", None).child(tag(t, format!("{} 日样本 · 迭代 {} 次", o.days, o.iterations), t.muted)))
                        .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                            .child(stat(t, "目标年化波动", format!("{:.2}%", o.annual_vol), Some(format!("当前 {:.2}%", o.current_annual_vol)), Some(t.good)))
                            .child(stat(t, "预期年化收益", format!("{:+.2}%", o.expected_return), Some("历史均值估计（非预测）".into()), None))
                            .child(stat(t, "有效持仓数", format!("{:.1}", o.effective_n), Some(format!("分散度 {:.2}", o.diversification)), None))
                            .child(stat(t, "单边换手", format!("{:.1}%", o.turnover), Some(format!("单票上限 {:.0}%", o.max_weight)), None))
                            .child(stat(t, "夏普估计", format!("{:.2}", o.sharpe), Some("无风险利率 2%".into()), None)))
                        .child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(o.note.clone())));
                    let mut rows = div().flex().flex_col().gap(px(1.)).w_full()
                        .child(table_header(t, &[("股票", 0.0, true), ("当前权重", 82.0, false), ("目标权重", 82.0, false), ("调整", 76.0, false), ("日波动%", 76.0, false)]));
                    for (i, h) in o.holdings.iter().enumerate() {
                        let cells = vec![
                            Cell::flex(format!("{} {}", h.symbol, h.name)).bold(),
                            Cell::w(format!("{:.1}%", h.current_weight), 82.),
                            Cell::w(format!("{:.1}%", h.target_weight), 82.).color(t.accent),
                            Cell::w(format!("{:+.1}%", h.change), 76.).color(t.change_color(h.change)),
                            Cell::w(format!("{:.2}%", h.daily_vol), 76.).color(t.muted),
                        ];
                        rows = rows.child(table_row(t, &cells, i % 2 == 1));
                    }
                    root = root.child(card(t).child(section_header(t, "目标权重", None).child(tag(t, format!("{} 只", o.holdings.len()), t.accent))).child(rows));
                }
            }
        }
        root
    }
}
