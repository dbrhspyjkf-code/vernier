//! 个股行情：交互式 K 线（周期/区间/副图/十字光标）、分时、五档、技术指标、资金筹码、财务、资讯、信号与决策。

use crate::chart::{kline_chart, KlineGeom, KlineSub};
use crate::icons::Icon;
use crate::state::VernierApp;
use crate::state::*;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use vernier_core::domain::{Board, Period};
use vernier_core::util::{money, num, pct};

fn fmt(x: f64, digits: usize) -> String {
    if x.is_finite() { num(x, digits) } else { "--".into() }
}

fn range_chip(label: &str) -> usize {
    label.parse::<usize>().unwrap_or(120)
}

fn quote_stat(t: crate::theme::Theme, label: &str, value: impl Into<String>, color: Option<u32>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(1.))
        .px(px(9.))
        .py(px(6.))
        .flex_1()
        .min_w(px(92.))
        .rounded(px(8.))
        .bg(rgb(t.surface2))
        .border_1()
        .border_color(rgb(t.border_soft))
        .child(div().text_size(t.fs(10.)).text_color(rgb(t.muted)).child(label.to_string()))
        .child(div().text_size(t.fs(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color.unwrap_or(t.text))).child(value.into()))
}

fn visible_span(total: usize, range: usize, zoom: f32, pan: usize) -> (usize, usize) {
    if total == 0 {
        return (0, 0);
    }
    let base = range.max(20);
    let len = ((base as f32 / zoom.max(0.2)).round() as usize).clamp(20, total.max(20)).min(total);
    let max_pan = total.saturating_sub(len);
    let pan = pan.min(max_pan);
    let end = total - pan;
    let start = end.saturating_sub(len);
    (start, end - start)
}

fn tool_short(tool: DrawTool) -> &'static str {
    match tool {
        DrawTool::Cursor => "光标",
        DrawTool::Trend => "趋势线",
        DrawTool::HLine => "水平线",
        DrawTool::Fib => "斐波那契",
        DrawTool::Rect => "矩形",
        DrawTool::Text => "文字",
        DrawTool::Eraser => "橡皮",
    }
}

fn hit_drawing(d: &ChartDrawing, g: &KlineGeom, x: f32, y: f32) -> bool {
    let x1 = g.x_of_bar(d.a_bar);
    let x2 = g.x_of_bar(d.b_bar);
    let y1 = g.y_of_price(d.a_price);
    let y2 = g.y_of_price(d.b_price);
    match d.kind {
        ChartDrawingKind::HLine => (y - y1).abs() < 8.0 && x >= g.ox + g.plot_x && x <= g.ox + g.plot_x + g.plot_w,
        ChartDrawingKind::Text => (x - (x1 + 22.0)).abs() < 40.0 && (y - (y1 - 9.0)).abs() < 14.0,
        ChartDrawingKind::Rect => {
            let (lx, hx) = (x1.min(x2) - 6.0, x1.max(x2) + 6.0);
            let (ly, hy) = (y1.min(y2) - 6.0, y1.max(y2) + 6.0);
            x >= lx && x <= hx && y >= ly && y <= hy
        }
        ChartDrawingKind::Trend => {
            let (dx, dy) = (x2 - x1, y2 - y1);
            let len2 = dx * dx + dy * dy;
            if len2 < 1.0 {
                return (x - x1).abs() < 8.0 && (y - y1).abs() < 8.0;
            }
            let t = (((x - x1) * dx + (y - y1) * dy) / len2).clamp(0.0, 1.0);
            let (px0, py0) = (x1 + t * dx, y1 + t * dy);
            ((x - px0).powi(2) + (y - py0).powi(2)).sqrt() < 8.0
        }
        ChartDrawingKind::Fib => {
            let (lx, hx) = (x1.min(x2) - 8.0, x1.max(x2) + 8.0);
            if x < lx || x > hx {
                return false;
            }
            (0..=6).any(|i| {
                let lvl = i as f32 / 6.0;
                let yy = y1 + (y2 - y1) * lvl;
                (y - yy).abs() < 8.0
            })
        }
    }
}

impl VernierApp {
    pub fn page_stock(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        if self.stock.chart_fullscreen && !self.stock.is_index && self.stock.ctx.is_some() {
            let exit = div().flex().flex_row().items_center().gap(px(6.))
                .child(btn_icon(t, "chart-fs-exit", Icon::X, "退出全屏", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.stock.chart_fullscreen = false;
                    cx.notify();
                })));
            let mut fs = div().flex().flex_col().gap(px(10.)).w_full()
                .child(page_title(t, "个股行情", "", Some(exit)));
            fs = fs.child(self.render_kline_panel(t, 720.0, cx));
            return fs;
        }
        let in_watch = self.settings.watchlist.contains(&self.stock.symbol);
        let mut root = div().flex().flex_col().gap(px(10.)).w_full().min_w(px(0.));
        if let Some(e) = &self.stock.error {
            root = root.child(banner(t, &format!("加载失败：{e}"), t.up));
        }
        if self.stock.is_index {
            root = root.child(
                div().flex().flex_row().items_center().justify_between().w_full()
                    .child(btn_icon(t, "idx-back", Icon::ChevronLeft, "返回行情总览", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Dashboard, cx))))
                    .child(div().text_size(t.fs(11.)).text_color(rgb(t.faint)).child("指数行情")),
            );
            return self.render_index_view(t, root, cx);
        }
        if self.stock.ctx.is_none() {
            root = root.child(card(t).child(empty_state(t, if self.stock.loading { "正在加载个股数据…" } else { "在顶部搜索框中输入股票代码 / 名称 / 拼音首字母" })));
            return root;
        }
        let ctx = self.stock.ctx.clone().unwrap();
        let q = &ctx.quote;
        let ind = &ctx.indicators;
        let dash = &ctx.dashboard;
        let sig = &ctx.signal;
        let chip = &ctx.chip;
        let color = t.change_color(q.change_pct);

        // 顶部报价卡片（对齐原型：名称代码 + 现价 + 关键价位 + 操作）
        let updated = q.updated_at.split(' ').nth(1).unwrap_or(&q.updated_at).to_string();
        let stat_item = |label: &str, value: String, c: Option<u32>| -> Div {
            div().flex().flex_col().gap(px(2.))
                .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(label.to_string()))
                .child(div().font_family("JetBrains Mono").text_size(t.fs(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c.unwrap_or(t.text))).child(value))
        };
        let stats_row = div().flex().flex_row().items_center().gap(px(16.)).flex_wrap()
            .child(stat_item("今开", fmt(q.open, 2), None))
            .child(stat_item("最高", if q.high > 0.0 { fmt(q.high, 2) } else { "--".into() }, Some(t.up)))
            .child(stat_item("最低", if q.low > 0.0 { fmt(q.low, 2) } else { "--".into() }, Some(t.down)))
            .child(stat_item("昨收", if q.prev_close > 0.0 { fmt(q.prev_close, 2) } else { "--".into() }, None))
            .child(stat_item("成交量", money(q.volume), None))
            .child(stat_item("成交额", money(q.amount), None));
        let actions = div().flex().flex_row().items_center().gap(px(8.)).flex_wrap()
            .child(btn_icon(t, "stock-watch", Icon::Star, if in_watch { "已自选" } else { "加自选" }, false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                let sym = this.stock.symbol.clone();
                this.toggle_watchlist(sym, cx);
            })))
            .child(btn_icon(t, "stock-alert", Icon::Bell, "设预警", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Signal, cx))))
            .child(btn_icon(t, "stock-ai", Icon::Sparkles, if self.stock.ai_loading { "分析中…" } else { "AI 分析" }, true, self.stock.ai_loading).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.stock_ai_comment(cx))));
        let head = card(t)
            .child(
                div().flex().flex_row().items_center().gap(px(14.)).flex_wrap().w_full().min_w(px(0.))
                    .child(
                        div().flex().flex_col().gap(px(5.)).min_w(px(210.))
                            .child(div().flex().flex_row().items_center().gap(px(8.)).flex_wrap()
                                .child(div().text_size(t.fs(23.)).font_weight(FontWeight::BOLD).text_color(rgb(t.text)).child(q.name.clone()))
                                .child(div().font_family("JetBrains Mono").text_size(t.fs(12.)).text_color(rgb(t.muted)).child(q.symbol.clone()))
                                .when(!q.industry.is_empty(), |d| d.child(tag(t, &q.industry, t.accent)))
                                .child(tag(t, Board::from_symbol(&q.symbol).label(), t.muted)))
                            .child(
                                div().flex().flex_row().items_baseline().gap(px(10.)).flex_wrap()
                                    .child(div().font_family("JetBrains Mono").text_size(t.fs(32.)).font_weight(FontWeight::BOLD).text_color(rgb(color)).child(format!("{:.2}", q.price)))
                                    .child(div().font_family("JetBrains Mono").text_size(t.fs(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(format!("{:+.2}", q.change)))
                                    .child(div().font_family("JetBrains Mono").text_size(t.fs(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(pct(q.change_pct)))
                                    .child(div().flex().flex_row().items_center().gap(px(4.))
                                        .child(div().w(px(6.)).h(px(6.)).rounded(px(99.)).bg(rgb(t.good)))
                                        .child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(if updated.is_empty() { "实时行情".to_string() } else { format!("实时 · {} 更新", updated) })))),
                    )
                    .child(div().flex_1().min_w(px(260.)).child(stats_row))
                    .child(actions),
            );
        root = root.child(head);

        // 图表 + 右侧栏（五档盘口 / 资金流向 / 关键指标）
        let chart = self.render_kline_panel(t, if self.stock.chart_expanded { 640.0 } else { 500.0 }, cx);

        let (ob_card, wei) = if let Some(ob) = &q.order_book {
            let max_vol = ob.asks.iter().chain(ob.bids.iter()).map(|x| x.volume).fold(1.0_f64, f64::max);
            let bid_sum: f64 = ob.bids.iter().map(|x| x.volume).sum();
            let ask_sum: f64 = ob.asks.iter().map(|x| x.volume).sum();
            let wei = if bid_sum + ask_sum > 0.0 { (bid_sum - ask_sum) / (bid_sum + ask_sum) * 100.0 } else { 0.0 };
            let level_row = |label: String, price: f64, volume: f64, is_ask: bool| -> Div {
                let c = if is_ask { t.down } else { t.up };
                let mut bg = rgb(c);
                bg.a = 0.10;
                let w = ((volume / max_vol) as f32).clamp(0.02, 1.0);
                div().relative().flex().flex_row().items_center().gap(px(6.)).h(px(19.)).px(px(4.)).rounded(px(4.))
                    .child(div().absolute().right(px(0.)).top(px(2.)).bottom(px(2.)).w(gpui::relative(w)).rounded(px(3.)).bg(bg))
                    .child(div().w(px(30.)).flex_none().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(label))
                    .child(div().flex_1().font_family("JetBrains Mono").text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c)).child(format!("{:.2}", price)))
                    .child(div().w(px(46.)).flex_none().flex().justify_end().font_family("JetBrains Mono").text_size(t.fs(10.5)).text_color(rgb(t.text)).child(format!("{:.0}", volume / 100.0)))
            };
            let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
            for (i, a) in ob.asks.iter().rev().enumerate() {
                rows = rows.child(level_row(format!("卖{}", 5 - i), a.price, a.volume, true));
            }
            rows = rows.child(
                div().flex().flex_row().items_center().justify_between().px(px(4.)).py(px(5.))
                    .child(div().font_family("JetBrains Mono").text_size(t.fs(15.)).font_weight(FontWeight::BOLD).text_color(rgb(color)).child(format!("{:.2}", q.price)))
                    .child(tag(t, pct(q.change_pct), color))
                    .child(div().font_family("JetBrains Mono").text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(format!("均价 {:.2}", q.avg_price))),
            );
            for (i, b) in ob.bids.iter().enumerate() {
                rows = rows.child(level_row(format!("买{}", i + 1), b.price, b.volume, false));
            }
            (card(t).child(section_header(t, "五档盘口", Some(&format!("委比 {:+.1}%", wei))).child(tag(t, "实时", t.good))).child(rows), wei)
        } else {
            (card(t).child(section_header(t, "五档盘口", None)).child(empty_state(t, "暂无五档盘口")), 0.0)
        };
        let _ = wei;

        let flow_card = if let Some(flow) = &ctx.flow {
            let f = &flow.latest;
            let items = [("超大单", f.super_large), ("大单", f.large), ("中单", f.medium), ("小单", f.small)];
            let max_abs = items.iter().map(|(_, v)| v.abs()).fold(1.0_f64, f64::max);
            let mut rows = div().flex().flex_col().gap(px(6.)).w_full();
            for (label, v) in items {
                let c = if v >= 0.0 { t.up } else { t.down };
                rows = rows.child(
                    div().flex().flex_row().items_center().gap(px(8.))
                        .child(div().w(px(42.)).flex_none().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(label))
                        .child(div().flex_1().min_w(px(30.)).child(progress(t, (v.abs() / max_abs * 100.0).clamp(3.0, 100.0), c)))
                        .child(div().w(px(68.)).flex_none().flex().justify_end().font_family("JetBrains Mono").text_size(t.fs(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c)).child(money(v))),
                );
            }
            let mc = if f.main >= 0.0 { t.up } else { t.down };
            card(t).child(section_header(t, "资金流向", Some("今日主力净流入")).child(tag(t, money(f.main), mc))).child(rows)
        } else {
            card(t).child(section_header(t, "资金流向", None)).child(empty_state(t, "暂无资金流数据"))
        };

        let key_cell = |label: &str, value: String, c: Option<u32>| -> Div {
            div().flex().flex_col().gap(px(1.)).w(gpui::relative(0.5)).min_w(px(105.))
                .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(label.to_string()))
                .child(div().font_family("JetBrains Mono").text_size(t.fs(13.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c.unwrap_or(t.text))).child(value))
        };
        let div_y = ctx.fundamentals.as_ref().map(|f| f.div_yield).unwrap_or(0.0);
        let key_rows = div().flex().flex_col().gap(px(8.)).w_full()
            .child(div().flex().flex_row().gap(px(8.)).w_full()
                .child(key_cell("总市值", if q.market_cap > 0.0 { money(q.market_cap) } else { "--".into() }, None))
                .child(key_cell("流通市值", if q.float_cap > 0.0 { money(q.float_cap) } else { "--".into() }, None)))
            .child(div().flex().flex_row().gap(px(8.)).w_full()
                .child(key_cell("市盈率 TTM", if q.pe != 0.0 { fmt(q.pe, 2) } else { "--".into() }, None))
                .child(key_cell("市净率", if q.pb != 0.0 { fmt(q.pb, 2) } else { "--".into() }, None)))
            .child(div().flex().flex_row().gap(px(8.)).w_full()
                .child(key_cell("换手率", format!("{:.2}%", q.turnover), None))
                .child(key_cell("股息率", if div_y > 0.0 { format!("{:.2}%", div_y) } else { "--".into() }, None)))
            .child(div().flex().flex_row().gap(px(8.)).w_full()
                .child(key_cell("量比", format!("{:.2}", q.volume_ratio), None))
                .child(key_cell("振幅", format!("{:.2}%", q.amplitude), None)));
        let key_card = card(t).child(section_header(t, "关键指标", None)).child(key_rows);
        let side_col = div().flex().flex_col().gap(px(12.)).w(gpui::relative(0.31)).min_w(px(270.))
            .child(ob_card).child(flow_card).child(key_card);
        root = root.child(
            div().flex().flex_row().flex_wrap().gap(px(12.)).items_start().w_full().min_w(px(0.))
                .child(div().flex_1().min_w(px(420.)).child(chart))
                .child(side_col),
        );

        // 页签（位于图表下方，与原型一致）
        let mut tab_row = underline_tabs(t);
        for tab in StockTab::ALL {
            let active = self.stock.tab == tab;
            tab_row = tab_row.child(underline_tab(t, eid(format!("stock-tab-{:?}", tab)), tab.label(), active).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.stock.tab = tab;
                if tab == StockTab::Microstructure && this.stock.ticks.is_none() && this.stock.auction.is_none() && !this.stock.micro_loading {
                    this.load_microstructure(cx);
                }
                cx.notify();
            })));
        }
        root = root.child(
            div().w_full().min_w(px(0.)).p(px(8.)).rounded(px(10.)).bg(rgb(t.surface)).border_1().border_color(rgb(t.border)).child(tab_row),
        );

        match self.stock.tab {
            StockTab::Overview => {
                let items: Vec<(&str, String, Option<u32>)> = vec![
                    ("现价", fmt(q.price, 2), Some(color)),
                    ("涨跌幅", pct(q.change_pct), Some(color)),
                    ("振幅", format!("{:.2}%", q.amplitude), None),
                    ("量比", format!("{:.2}", q.volume_ratio), None),
                    ("换手率", format!("{:.2}%", q.turnover), None),
                    ("成交额", money(q.amount), None),
                    ("总市值", if q.market_cap > 0.0 { money(q.market_cap) } else { "--".into() }, None),
                    ("流通市值", if q.float_cap > 0.0 { money(q.float_cap) } else { "--".into() }, None),
                ];
                let mut metrics = div().flex().flex_row().gap(px(2.)).flex_wrap().w_full();
                for (k, v, c) in items {
                    metrics = metrics.child(metric(t, k, v, None, c));
                }
                let mut body = card(t).child(section_header(t, "行情摘要", None)).child(metrics);
                if let Some(f) = &ctx.fundamentals {
                    let debt = if f.assets > 0.0 { f.liabilities / f.assets * 100.0 } else { 0.0 };
                    let fins: Vec<(&str, String, Option<u32>)> = vec![
                        ("营业收入(TTM)", money(f.revenue_ttm), None),
                        ("归母净利(TTM)", money(f.profit_ttm), Some(t.change_color(f.profit_yoy))),
                        ("毛利率", format!("{:.2}%", f.gross_margin), None),
                        ("净利率", format!("{:.2}%", f.net_margin), None),
                        ("ROE(加权)", format!("{:.2}%", f.roe), Some(if f.roe >= 10.0 { t.good } else { t.warn })),
                        ("资产负债率", format!("{:.2}%", debt), Some(if debt > 65.0 { t.warn } else { t.good })),
                        ("经营现金流(TTM)", money(f.ocf_ttm), None),
                        ("每股收益", format!("{:.3}", f.eps), None),
                    ];
                    let mut grid = div().flex().flex_col().gap(px(8.)).w_full();
                    for chunk in fins.chunks(4) {
                        let mut row = div().flex().flex_row().gap(px(2.)).w_full();
                        for (k, v, c) in chunk {
                            row = row.child(metric(t, k, v.clone(), None, *c));
                        }
                        grid = grid.child(row);
                    }
                    body = body.child(divider(t))
                        .child(section_header(t, "财务摘要", if f.report_date.is_empty() { None } else { Some(&f.report_date) }))
                        .child(grid);
                }
                root = root.child(body);
            }
            StockTab::Indicators => {
                let price = q.price;
                let bull = |ok: bool| -> Option<(&'static str, u32)> { Some(if ok { ("多", t.up) } else { ("空", t.down) }) };
                let osc = |v: f64, lo: f64, hi: f64| -> Option<(&'static str, u32)> {
                    if v >= hi { Some(("超买", t.up)) } else if v <= lo { Some(("超卖", t.down)) } else { Some(("中性", t.muted)) }
                };
                let sign = |v: f64| -> Option<(&'static str, u32)> { Some(if v >= 0.0 { ("多", t.up) } else { ("空", t.down) }) };
                let ma_grp: Vec<(&str, String, Option<u32>, Option<(&str, u32)>)> = vec![
                    ("MA5", fmt(ind.ma5, 2), None, bull(price >= ind.ma5)),
                    ("MA10", fmt(ind.ma10, 2), None, bull(price >= ind.ma10)),
                    ("MA20", fmt(ind.ma20, 2), None, bull(price >= ind.ma20)),
                    ("MA60", fmt(ind.ma60, 2), None, bull(price >= ind.ma60)),
                    ("EMA12", fmt(ind.ema12, 3), None, bull(price >= ind.ema12)),
                    ("EMA26", fmt(ind.ema26, 3), None, bull(price >= ind.ema26)),
                    ("TEMA", fmt(ind.tema, 2), None, bull(price >= ind.tema)),
                    ("BBI", fmt(ind.bbi, 2), None, bull(price >= ind.bbi)),
                    ("VWAP", fmt(ind.vwap, 2), None, bull(price >= ind.vwap)),
                    ("Supertrend", fmt(ind.supertrend, 2), Some(if ind.supertrend_up { t.up } else { t.down }), Some(if ind.supertrend_up { ("多", t.up) } else { ("空", t.down) })),
                ];
                let mom_grp: Vec<(&str, String, Option<u32>, Option<(&str, u32)>)> = vec![
                    ("MACD DIF", fmt(ind.macd_dif, 3), Some(if ind.macd_dif >= 0.0 { t.up } else { t.down }), sign(ind.macd_dif)),
                    ("MACD DEA", fmt(ind.macd_dea, 3), Some(if ind.macd_dea >= 0.0 { t.up } else { t.down }), sign(ind.macd_dea)),
                    ("MACD 柱", fmt(ind.macd_hist, 3), Some(if ind.macd_hist >= 0.0 { t.up } else { t.down }), sign(ind.macd_hist)),
                    ("RSI6", fmt(ind.rsi6, 1), Some(osc(ind.rsi6, 30.0, 70.0).map(|x| x.1).unwrap_or(t.text)), osc(ind.rsi6, 30.0, 70.0)),
                    ("RSI14", fmt(ind.rsi14, 1), Some(osc(ind.rsi14, 30.0, 70.0).map(|x| x.1).unwrap_or(t.text)), osc(ind.rsi14, 30.0, 70.0)),
                    ("KDJ K", fmt(ind.kdj_k, 1), None, bull(ind.kdj_k >= ind.kdj_d)),
                    ("KDJ D", fmt(ind.kdj_d, 1), None, None),
                    ("KDJ J", fmt(ind.kdj_j, 1), Some(if ind.kdj_j >= 100.0 { t.up } else if ind.kdj_j <= 0.0 { t.down } else { t.text }), osc(ind.kdj_j, 0.0, 100.0)),
                    ("CCI14", fmt(ind.cci14, 1), None, osc(ind.cci14, -100.0, 100.0)),
                    ("MFI14", fmt(ind.mfi14, 1), None, osc(ind.mfi14, 20.0, 80.0)),
                    ("SMI", fmt(ind.smi, 1), None, sign(ind.smi)),
                    ("ADX14", fmt(ind.adx14, 1), None, None),
                    ("TRIX", fmt(ind.trix, 3), None, sign(ind.trix)),
                ];
                let vol_grp: Vec<(&str, String, Option<u32>, Option<(&str, u32)>)> = vec![
                    ("BIAS5", format!("{:.2}%", ind.bias5), None, sign(ind.bias5)),
                    ("BIAS10", format!("{:.2}%", ind.bias10), None, sign(ind.bias10)),
                    ("BIAS20", format!("{:.2}%", ind.bias20), None, sign(ind.bias20)),
                    ("BOLL 上", fmt(ind.boll_upper, 2), None, None),
                    ("BOLL 中", fmt(ind.boll_mid, 2), None, bull(price >= ind.boll_mid)),
                    ("BOLL 下", fmt(ind.boll_lower, 2), None, None),
                    ("ATR14", fmt(ind.atr14, 2), None, None),
                    ("CMF20", fmt(ind.cmf20, 3), None, sign(ind.cmf20)),
                    ("量比(5日)", fmt(ind.volume_ratio5, 2), None, Some(if ind.volume_ratio5 >= 1.5 { ("放量", t.warn) } else { ("平稳", t.muted) })),
                ];
                let group_card = |title: &str, items: Vec<(&str, String, Option<u32>, Option<(&str, u32)>)>, tag_color: u32| -> Div {
                    let mut grid = div().flex().flex_row().gap(px(6.)).flex_wrap().w_full();
                    let count = items.len();
                    for (k, v, c, sig) in items {
                        let mut tile = div().flex().flex_col().gap(px(3.)).w(px(136.)).p(px(8.)).rounded(px(7.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border_soft));
                        let mut top = div().flex().flex_row().items_center().justify_between().gap(px(4.)).w_full()
                            .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(k.to_string()));
                        if let Some((label, sc)) = sig {
                            top = top.child(div().flex().flex_row().items_center().gap(px(3.))
                                .child(div().w(px(5.)).h(px(5.)).rounded(px(99.)).bg(rgb(sc)))
                                .child(div().text_size(t.fs(9.5)).text_color(rgb(sc)).child(label.to_string())));
                        }
                        tile = tile.child(top)
                            .child(div().font_family("JetBrains Mono").text_size(t.fs(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c.unwrap_or(t.text))).child(v));
                        grid = grid.child(tile);
                    }
                    card(t).child(section_header(t, title, None).child(tag(t, format!("{} 项", count), tag_color))).child(grid)
                };
                root = root.child(group_card("均线趋势", ma_grp, t.accent));
                root = root.child(group_card("动量振荡", mom_grp, t.ma20));
                root = root.child(group_card("波动与量能", vol_grp, t.ma10));
            }
            StockTab::Flow => {
                let flow_card = if let Some(flow) = &ctx.flow {
                    let cols = [("日期", 82.0, false), ("主力净流入", 92.0, false), ("超大单", 84.0, false), ("大单", 84.0, false), ("中单", 84.0, false), ("小单", 84.0, false)];
                    let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                    for (i, f) in flow.history.iter().take(10).enumerate() {
                        let cells = vec![
                            Cell::w(&f.date, 82.),
                            Cell::w(money(f.main), 92.).color(if f.main >= 0.0 { t.up } else { t.down }),
                            Cell::w(fmt(f.super_large, 0), 84.),
                            Cell::w(fmt(f.large, 0), 84.),
                            Cell::w(fmt(f.medium, 0), 84.),
                            Cell::w(fmt(f.small, 0), 84.),
                        ];
                        rows = rows.child(table_row(t, &cells, i % 2 == 1));
                    }
                    let main_hist: Vec<(String, f64)> = flow.history.iter().take(20).rev().map(|f| (f.date.clone(), f.main)).collect();
                    let flow_donut = donut_chart(t, vec![
                        ("超大单".into(), flow.latest.super_large.abs(), t.accent),
                        ("大单".into(), flow.latest.large.abs(), t.ma10),
                        ("中单".into(), flow.latest.medium.abs(), t.warn),
                        ("小单".into(), flow.latest.small.abs(), t.muted),
                    ], 104.0);
                    card(t).child(section_header(t, "资金流向", None))
                        .child(div().flex().flex_row().gap(px(8.)).w_full()
                            .child(stat(t, "主力净流入", money(flow.latest.main), None, Some(if flow.latest.main >= 0.0 { t.up } else { t.down })))
                            .child(stat(t, "超大单", money(flow.latest.super_large), None, None))
                            .child(stat(t, "大单", money(flow.latest.large), None, None))
                            .child(stat(t, "中单", money(flow.latest.medium), None, None))
                            .child(stat(t, "小单", money(flow.latest.small), None, None)))
                        .child(div().flex().flex_row().flex_wrap().gap(px(12.)).items_center().w_full()
                            .child(div().flex().flex_col().gap(px(4.)).flex_1().min_w(px(300.))
                                .child(div().text_size(t.fs(11.)).text_color(rgb(t.muted)).child("主力净流入（近 20 日，红入绿出）"))
                                .child(flow_bars(t, main_hist, 110.0)))
                            .child(flow_donut))
                        .child(table_header(t, &cols)).child(rows)
                } else {
                    card(t).child(section_header(t, "资金流向", None)).child(empty_state(t, "暂无资金流"))
                };
                let mut hist = chip.histogram.clone();
                hist.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                let max_w = hist.first().map(|x| x.1).unwrap_or(1.0);
                let bars: Vec<(String, f64, Option<String>)> = hist.iter().take(12).map(|(p, w)| (format!("{:.2}", p), *w, Some(format!("{:.1}%", w)))).collect();
                let chip_card = card(t)
                    .child(section_header(t, "筹码分布", None))
                    .child(div().flex().flex_row().gap(px(8.)).w_full()
                        .child(stat(t, "获利盘", format!("{:.1}%", chip.profit_ratio), None, Some(if chip.profit_ratio >= 60.0 { t.up } else { t.down })))
                        .child(stat(t, "平均成本", format!("{:.2}", chip.avg_cost), None, None))
                        .child(stat(t, "90% 成本区", format!("{:.2}~{:.2}", chip.cost90_low, chip.cost90_high), Some(format!("集中度 {:.1}%", chip.concentration90)), None)))
                    .child(hbar_list(t, bars, max_w, t.accent));
                let lhb_card = if let Some(l) = &ctx.lhb {
                    card(t).child(section_header(t, "龙虎榜", None))
                        .child(kv(t, "日期", l.date.clone(), None))
                        .child(kv(t, "上榜原因", l.reason.clone(), None))
                        .child(kv(t, "解读", l.explanation.clone(), None))
                        .child(kv(t, "净买入 / 买入 / 卖出", format!("{} / {} / {}", money(l.net_buy), money(l.buy), money(l.sell)), Some(if l.net_buy >= 0.0 { t.up } else { t.down })))
                } else {
                    card(t).child(section_header(t, "龙虎榜", None)).child(empty_state(t, "暂无龙虎榜"))
                };
                root = root.child(flow_card).child(div().flex().flex_row().flex_wrap().gap(px(10.)).items_start().w_full().child(chip_card.flex_1().min_w(px(380.))).child(lhb_card.flex_1().min_w(px(300.))));
            }
            StockTab::F10 => {
                let mut content = div().flex().flex_col().gap(px(10.)).w_full();
                if let Some(f10) = &ctx.f10 {
                    if let Some(f) = &f10.fundamentals {
                        let debt = if f.assets > 0.0 { f.liabilities / f.assets * 100.0 } else { 0.0 };
                        let stat_items: Vec<(String, String, Option<String>, Option<u32>)> = vec![
                            ("EPS".into(), format!("{:.3}", f.eps), Some(format!("BVPS {:.2}", f.bvps)), None),
                            ("ROE(加权)".into(), format!("{:.2}%", f.roe), None, Some(if f.roe >= 10.0 { t.good } else { t.warn })),
                            ("毛利率".into(), format!("{:.2}%", f.gross_margin), None, None),
                            ("净利率".into(), format!("{:.2}%", f.net_margin), None, None),
                            ("营收(TTM)".into(), money(f.revenue_ttm), Some(format!("同比 {:+.2}%", f.sales_yoy)), Some(t.change_color(f.sales_yoy))),
                            ("归母净利(TTM)".into(), money(f.profit_ttm), Some(format!("同比 {:+.2}%", f.profit_yoy)), Some(t.change_color(f.profit_yoy))),
                            ("单季营收/净利同比".into(), format!("{:+.2}% / {:+.2}%", f.q_sales_yoy, f.q_profit_yoy), None, None),
                            ("经营现金流(TTM)".into(), money(f.ocf_ttm), Some(format!("利润率 {:.2}% · 同比 {:+.2}%", f.ocf_margin, f.ocf_growth242)), None),
                            ("资产负债率".into(), format!("{:.2}%", debt), None, Some(if debt > 65.0 { t.warn } else { t.good })),
                            ("股息率(近12月)".into(), format!("{:.2}%", f.div_yield), None, None),
                            ("PE / PB".into(), format!("{:.2} / {:.2}", f.pe, f.pb), None, None),
                            ("PS / PCF".into(), format!("{:.2} / {:.2}", f.ps, f.pcf), None, None),
                        ];
                        let mut stat_rows = div().flex().flex_col().gap(px(6.)).w_full();
                        for chunk in stat_items.chunks(6) {
                            let mut row = div().flex().flex_row().gap(px(6.)).w_full();
                            for (k, v, sub, color) in chunk {
                                row = row.child(stat(t, k, v.clone(), sub.clone(), *color));
                            }
                            stat_rows = stat_rows.child(row);
                        }
                        let stats_card = card(t).child(section_header(t, "核心财务指标", None).child(tag(t, f.report_date.clone(), t.accent)))
                            .child(stat_rows);
                        content = content.child(stats_card);
                    }
                    let cols = [("报告期", 92.0, false), ("类型", 80.0, false), ("营收", 88.0, false), ("归母净利", 88.0, false), ("经营现金流", 88.0, false), ("ROE%", 58.0, false), ("毛利率%", 64.0, false), ("负债率%", 64.0, false), ("营收同比%", 72.0, false), ("净利同比%", 72.0, false)];
                    let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                    for (i, h) in f10.history.iter().enumerate() {
                        let cells = vec![
                            Cell::w(&h.report_date, 92.), Cell::w(&h.report_type, 80.), Cell::w(money(h.revenue), 88.), Cell::w(money(h.net_profit), 88.), Cell::w(money(h.ocf), 88.),
                            Cell::w(format!("{:.2}", h.roe), 58.), Cell::w(format!("{:.2}", h.gross_margin), 64.), Cell::w(format!("{:.2}", h.debt_ratio), 64.),
                            Cell::w(format!("{:+.2}", h.sales_yoy), 72.).color(t.change_color(h.sales_yoy)), Cell::w(format!("{:+.2}", h.profit_yoy), 72.).color(t.change_color(h.profit_yoy)),
                        ];
                        rows = rows.child(table_row(t, &cells, i % 2 == 1));
                    }
                    content = content.child(card(t).child(section_header(t, "财务历史", None).child(tag(t, format!("{} 期", f10.history.len()), t.muted))).child(table_header(t, &cols)).child(rows));
                    let mut left = div().flex().flex_col().gap(px(8.)).w_full();
                    if let Some(p) = &f10.profile {
                        left = left.child(kv(t, "公司全称", p.full_name.clone(), None))
                            .child(kv(t, "行业 / 地区", format!("{} / {}", p.industry, p.region), None))
                            .child(kv(t, "上市日期 / 成立日期", format!("{} / {}", p.listing_date, p.found_date), None))
                            .child(kv(t, "董事长 / 实控人", format!("{} / {}（{:.2}%）", p.chairman, p.control_holder, p.control_ratio), None))
                            .child(kv(t, "员工人数", format!("{:.0}", p.employees), None))
                            .child(kv(t, "注册地址", p.address.clone(), None))
                            .child(kv(t, "公司网站", p.website.clone(), None))
                            .child(div().text_size(t.fs(12.)).text_color(rgb(t.text)).child(format!("主营：{}", p.main_business)))
                            .child({
                                let desc = p.profile.chars().take(240).collect::<String>();
                                div().text_size(t.fs(11.5)).text_color(rgb(t.muted)).child(desc)
                            })
                            .child({
                                let mut chips = div().flex().flex_row().gap(px(4.)).flex_wrap();
                                for c in p.concepts.iter().take(18) {
                                    chips = chips.child(tag(t, c, t.accent));
                                }
                                chips
                            });
                    } else {
                        left = left.child(empty_state(t, "暂无公司概况"));
                    }
                    let profile_card = card(t).child(section_header(t, "公司概况", None)).child(left);
                    let mut holders = div().flex().flex_col().gap(px(3.)).w_full();
                    for h in f10.holders.iter().take(10) {
                        holders = holders.child(div().flex().flex_row().justify_between().py(px(2.)).child(div().text_size(t.fs(11.5)).text_color(rgb(t.text)).child(format!("#{} {}（{}）", h.rank, h.name, h.change))).child(div().text_size(t.fs(11.5)).text_color(rgb(t.muted)).child(format!("{:.2}% · {}万股", h.hold_ratio, h.hold_num / 1e4))));
                    }
                    let holders_card = card(t).child(section_header(t, "十大流通股东", None)).child(holders);
                    let mut divs = div().flex().flex_col().gap(px(3.)).w_full();
                    for d in f10.dividends.iter().take(8) {
                        divs = divs.child(div().flex().flex_row().justify_between().child(div().text_size(t.fs(11.5)).text_color(rgb(t.text)).child(format!("{} 除权 {}", d.ex_date, d.plan))).child(div().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(d.progress.clone())));
                    }
                    let div_card = card(t).child(section_header(t, "分红送配", None)).child(divs);
                    let mut extra = div().flex().flex_col().gap(px(4.)).w_full();
                    for th in &f10.core_themes {
                        extra = extra.child(div().flex().flex_col().gap(px(1.)).child(div().text_size(t.fs(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.accent_text)).child(th.name.clone())).child(div().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(th.reason.chars().take(80).collect::<String>())));
                    }
                    if !f10.lockups.is_empty() {
                        extra = extra.child(div().text_size(t.fs(13.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("限售解禁"));
                        for l in f10.lockups.iter().take(5) {
                            extra = extra.child(div().text_size(t.fs(11.5)).text_color(rgb(t.warn)).child(format!("{} {} {:.2}万股 · 占比 {:.2}%", l.free_date, l.stock_type, l.shares / 1e4, l.ratio)));
                        }
                    }
                    let extra_card = card(t).child(section_header(t, "核心题材", None)).child(extra);
                    content = content.child(div().flex().flex_row().flex_wrap().gap(px(10.)).items_start().w_full()
                        .child(div().flex_1().min_w(px(340.)).child(profile_card))
                        .child(div().flex_1().min_w(px(300.)).flex().flex_col().gap(px(10.)).child(holders_card).child(div_card))
                        .child(div().w(px(300.)).flex_grow(1.0).child(extra_card)));
                } else {
                    content = content.child(card(t).child(empty_state(t, "暂无 F10 数据")));
                }
                // PIT 时点财务：按公告日可见的历史报告
                if !self.stock.pit_reports.is_empty() {
                    let cols = [("报告期", 92.0, false), ("公告日", 92.0, false), ("类型", 72.0, false), ("营收", 88.0, false), ("归母净利", 88.0, false), ("ROE%", 58.0, false), ("毛利率%", 64.0, false), ("负债率%", 64.0, false), ("营收同比%", 72.0, false), ("净利同比%", 72.0, false)];
                    let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                    for (i, r) in self.stock.pit_reports.iter().take(12).enumerate() {
                        let cells = vec![
                            Cell::w(&r.report_date, 92.), Cell::w(&r.notice_date, 92.), Cell::w(&r.report_type, 72.), Cell::w(money(r.revenue), 88.), Cell::w(money(r.net_profit), 88.),
                            Cell::w(format!("{:.2}", r.roe), 58.), Cell::w(format!("{:.2}", r.gross_margin), 64.), Cell::w(format!("{:.2}", r.debt_ratio), 64.),
                            Cell::w(format!("{:+.2}", r.revenue_yoy), 72.).color(t.change_color(r.revenue_yoy)), Cell::w(format!("{:+.2}", r.profit_yoy), 72.).color(t.change_color(r.profit_yoy)),
                        ];
                        rows = rows.child(table_row(t, &cells, i % 2 == 1));
                    }
                    content = content.child(card(t)
                        .child(section_header(t, "PIT 时点财务（按公告日）", Some("SQLite financial_reports · 因子与回测按公告日取 as-of 报告")).child(tag(t, format!("{} 期", self.stock.pit_reports.len()), t.accent)))
                        .child(table_header(t, &cols)).child(rows));
                }
                root = root.child(content);
            }
            StockTab::Microstructure => {
                let mut top = div().flex().flex_row().flex_wrap().gap(px(10.)).items_start().w_full().min_w(px(0.));
                // 集合竞价
                let auction_card = if let Some(a) = &self.stock.auction {
                    let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                    rows = rows.child(table_header(t, &[("时间", 72.0, false), ("虚拟撮合价", 84.0, false), ("量(股)", 82.0, false), ("额", 86.0, false)]));
                    for (i, tk) in a.ticks.iter().rev().take(14).enumerate() {
                        let cells = vec![Cell::w(&tk.time, 72.), Cell::w(format!("{:.2}", tk.price), 84.), Cell::w(format!("{:.0}", tk.volume), 82.), Cell::w(money(tk.amount), 86.)];
                        rows = rows.child(table_row(t, &cells, i % 2 == 1));
                    }
                    card(t).flex_1().min_w(px(360.))
                        .child(section_header(t, "集合竞价", Some("09:15–09:25 真实撮合快照")).child(tag(t, format!("09:25 竞价 {:.2} · {:.0} 股", a.final_price, a.final_volume), t.accent)))
                        .child(rows)
                } else {
                    card(t).flex_1().min_w(px(360.)).child(section_header(t, "集合竞价", Some("09:15–09:25 真实撮合快照")).child(tag(t, "等待加载", t.muted))).child(empty_state(t, if self.stock.micro_loading { "正在加载逐笔与竞价…" } else { "暂无集合竞价数据（非交易日或尚未开始竞价）" }))
                };
                top = top.child(auction_card);
                if let Some(m) = &self.stock.margin_stock {
                    let card_c = card(t).flex_1().min_w(px(320.))
                        .child(section_header(t, "融资融券", Some("个股两融明细")).child(tag(t, m.date.clone(), t.muted)))
                        .child(div().flex().flex_row().flex_wrap().gap(px(6.)).w_full()
                            .child(stat(t, "融资余额", format!("{:.2} 亿", m.financing_balance / 1e8), Some(format!("占流通市值 {:.2}%", m.financing_balance_ratio)), None))
                            .child(stat(t, "融资买入", format!("{:.2} 亿", m.financing_buy / 1e8), None, None))
                            .child(stat(t, "融资净买入", format!("{:+.2} 亿", m.financing_net_buy / 1e8), None, Some(t.change_color(m.financing_net_buy))))
                            .child(stat(t, "融券余额", format!("{:.2} 亿", m.securities_lending_balance / 1e8), Some(format!("两融余额 {:.2} 亿", m.total_balance / 1e8)), None)))
                        .child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(format!("{} · {}", m.market, m.source)));
                    top = top.child(card_c);
                }
                root = root.child(top);
                if let Some(e) = &self.stock.micro_error {
                    root = root.child(banner(t, e, t.warn));
                }
                let ticks_card = if let Some(tl) = &self.stock.ticks {
                    let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                    rows = rows.child(table_header(t, &[("时间", 76.0, false), ("价格", 72.0, false), ("量(股)", 82.0, false), ("成交额", 90.0, false), ("方向", 56.0, false), ("笔数", 48.0, false)]));
                    for (i, tk) in tl.ticks.iter().rev().take(80).enumerate() {
                        let side_color = match tk.side.as_str() { "buy" => t.up, "sell" => t.down, _ => t.muted };
                        let side = match tk.side.as_str() { "buy" => "买盘", "sell" => "卖盘", _ => "中性" };
                        let cells = vec![
                            Cell::w(&tk.time, 76.), Cell::w(format!("{:.2}", tk.price), 72.).color(t.change_color(tk.price - tl.pre_close)),
                            Cell::w(format!("{:.0}", tk.volume), 82.), Cell::w(money(tk.amount), 90.), Cell::w(side, 56.).color(side_color), Cell::w(format!("{}", tk.trades), 48.),
                        ];
                        rows = rows.child(table_row(t, &cells, i % 2 == 1));
                    }
                    let title = format!("逐笔成交 · {} {}", tl.symbol, tl.date);
                    let sub = format!("最近 {} 笔 · {}", tl.ticks.len(), tl.source);
                    card(t).child(section_header(t, &title, Some(&sub)).child(tag(t, format!("昨收 {:.2}", tl.pre_close), t.muted)))
                        .child(div().flex().flex_col().w_full().child(rows))
                } else {
                    card(t).child(section_header(t, "逐笔成交", None).child(tag(t, "等待加载", t.muted))).child(empty_state(t, if self.stock.micro_loading { "正在加载真实逐笔成交…" } else { "暂无逐笔成交数据" }))
                };
                root = root.child(ticks_card);
            }
            StockTab::News => {
                let mut rep_rows = div().flex().flex_col().gap(px(1.)).w_full();
                if ctx.reports.is_empty() {
                    rep_rows = rep_rows.child(empty_state(t, "暂无券商研报"));
                }
                for (i, r) in ctx.reports.iter().enumerate() {
                    let cells = vec![
                        Cell::w(&r.publish_date, 84.), Cell::w(&r.org, 92.), Cell::flex(&r.title),
                        Cell::w(&r.rating, 54.), Cell::w(format!("{:.2}/{:.2}", r.eps_this_year, r.pe_this_year), 84.),
                    ];
                    rep_rows = rep_rows.child(table_row(t, &cells, i % 2 == 1));
                }
                let reports_card = card(t).child(section_header(t, "券商研报", None).child(tag(t, format!("{} 篇", ctx.reports.len()), t.accent)))
                    .child(table_header(t, &[("日期", 84.0, false), ("机构", 92.0, false), ("标题", 0.0, true), ("评级", 54.0, false), ("EPS/PE预测", 84.0, false)]))
                    .child(rep_rows);
                let mut news_rows = div().flex().flex_col().gap(px(6.)).w_full();
                for n in ctx.news.iter().take(30) {
                    news_rows = news_rows.child(
                        div().flex().flex_col().gap(px(3.)).p(px(10.)).rounded(px(8.)).bg(rgb(t.surface2))
                            .child(div().flex().flex_row().items_center().gap(px(8.)).child(tag(t, &n.source, if n.source.contains("公告") { t.warn } else { t.accent })).child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(n.time.clone())))
                            .child(div().text_size(t.fs(12.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(n.title.clone()))
                            .when(!n.summary.is_empty(), |d| d.child(div().text_size(t.fs(11.5)).text_color(rgb(t.muted)).child(n.summary.chars().take(160).collect::<String>()))),
                    );
                }
                root = root.child(reports_card).child(card(t).child(section_header(t, "新闻与公告", None).child(tag(t, format!("{} 条", ctx.news.len()), t.muted))).child(news_rows));
            }
            StockTab::Signals => {
                let legend_row = legend(t, &[("G0 超卖反转", t.up), ("G1 趋势动量", t.accent), ("G2 量能资金", t.ma10), ("G3 突破多周期", t.ma20), ("G4 SMI", t.ma60)]);
                let route_table = |routes: &[vernier_core::domain::SignalRoute], side_up: bool| -> Div {
                    let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                    rows = rows.child(table_header(t, &[("组", 34.0, false), ("路线", 150.0, false), ("状态", 64.0, false), ("当前值", 0.0, true)]));
                    for r in routes {
                        let cells = vec![
                            Cell::w(format!("G{}", r.group), 34.), Cell::w(&r.name, 150.),
                            Cell::w(if r.triggered { "触发" } else { "—" }, 64.).color(if r.triggered { if side_up { t.up } else { t.down } } else { t.muted }),
                            Cell::flex(&r.detail).color(if r.triggered { t.text } else { t.muted }),
                        ];
                        rows = rows.child(table_row(t, &cells, false));
                    }
                    card(t).flex_1().min_w(px(380.)).child(section_header(t, if side_up { "买入信号" } else { "卖出信号" }, None)).child(rows)
                };
                root = root
                    .child(card(t).child(div().flex().flex_row().items_center().justify_between().child(div().text_size(t.fs(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(sig.verdict.clone())).child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(sig.note.clone()))).child(legend_row))
                    .child(div().flex().flex_row().flex_wrap().gap(px(10.)).items_start().w_full().child(route_table(&sig.buy_routes, true)).child(route_table(&sig.sell_routes, false)));
            }
            StockTab::Decisions => {
                root = root.child(banner(t, "免责声明：以下评分、参考买点、止损止盈与仓位建议均由公开数据按规则模型自动计算，仅供研究学习，不构成任何投资建议或荐股；据此操作风险自担。", t.warn));
                let mut risk_list = div().flex().flex_col().gap(px(3.)).w_full();
                if dash.risk_warnings.is_empty() {
                    risk_list = risk_list.child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child("无显著风险"));
                } else {
                    for r in &dash.risk_warnings { risk_list = risk_list.child(div().text_size(t.fs(12.)).text_color(rgb(t.up)).child(r.clone())); }
                }
                let mut watch = div().flex().flex_col().gap(px(3.)).w_full();
                for w in &dash.watch_conditions { watch = watch.child(div().text_size(t.fs(12.)).text_color(rgb(t.text)).child(w.clone())); }
                let mut checks = div().flex().flex_col().gap(px(3.)).w_full();
                for item in &dash.checklist { checks = checks.child(div().text_size(t.fs(12.)).text_color(rgb(t.text)).child(item.clone())); }
                let dc = score_color(t, dash.sentiment_score).0;
                let price_card = |label: &str, v: f64, c: u32| -> Div {
                    div().flex().flex_col().gap(px(2.)).flex_1().px(px(9.)).py(px(7.)).rounded(px(6.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border_soft))
                        .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child(label.to_string()))
                        .child(div().font_family("JetBrains Mono").text_size(t.fs(16.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c)).child(format!("{:.2}", v)))
                };
                let price_cards = div().flex().flex_col().gap(px(4.)).w_full()
                    .child(div().flex().flex_row().gap(px(6.)).w_full()
                        .child(price_card("参考买点（模型）", dash.ideal_buy, t.up))
                        .child(price_card("参考止损（模型）", dash.stop_loss, t.down))
                        .child(price_card("参考止盈（模型）", dash.take_profit, t.accent)))
                    .child(div().flex().flex_row().items_center().gap(px(6.)).w_full().px(px(8.)).py(px(5.)).rounded(px(6.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.warn))
                        .child(tag(t, "非荐股", t.warn))
                        .child(div().text_size(t.fs(10.5)).text_color(rgb(t.muted)).child("以上买点 / 止损 / 止盈仅为公开数据与规则模型的测算参考，不构成投资建议；股市有风险，据此操作风险自担。")));
                let dash_card = card(t).flex_1().min_w(px(360.))
                    .child(section_header(t, "决策仪表盘", None).child(tag(t, &dash.decision_type, dc)))
                    .child(div().flex().flex_row().items_center().gap(px(12.)).w_full()
                        .child(ring_gauge(t, dash.sentiment_score, 92.0, dc, "情绪评分"))
                        .child(div().flex().flex_col().gap(px(4.)).flex_1().min_w(px(0.))
                            .child(div().flex().flex_row().items_center().gap(px(5.)).flex_wrap()
                                .child(tag(t, dash.operation_advice.clone(), dc))
                                .child(tag(t, dash.decision_type.clone(), dc)))
                            .child(div().text_size(t.fs(12.5)).line_height(px(19.)).text_color(rgb(t.text)).child(dash.one_sentence.clone()))))
                    .child(price_cards)
                    .child(divider(t))
                    .child(kv(t, "趋势 / 量能", format!("{} · {}", dash.ma_alignment, dash.volume_status), None))
                    .child(kv(t, "参考买点 / 次级参考", format!("{:.2} / {:.2}", dash.ideal_buy, dash.secondary_buy), Some(t.up)))
                    .child(kv(t, "参考止损 / 止盈", format!("{:.2} / {:.2}", dash.stop_loss, dash.take_profit), Some(t.down)))
                    .child(kv(t, "支撑 / 压力", format!("{:.2} / {:.2}", dash.support, dash.resistance), None))
                    .child(kv(t, "仓位建议", dash.position_advice.clone(), None))
                    .child(kv(t, "信心", dash.confidence.clone(), None))
                    .child(divider(t))
                    .child(div().text_size(t.fs(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("检查清单"))
                    .child(checks)
                    .child(divider(t))
                    .child(div().text_size(t.fs(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("观察与失效条件"))
                    .child(watch)
                    .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(dash.entry_plan.clone()))
                    .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(dash.risk_control.clone()))
                    .child(divider(t))
                    .child(div().text_size(t.fs(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("风险提示"))
                    .child(risk_list);
                let mut ai_box = div().flex().flex_col().gap(px(8.)).w_full();
                if self.stock.ai_loading {
                    ai_box = ai_box.child(empty_state(t, "AI 分析中…"));
                } else if let Some(comment) = &self.stock.ai_comment {
                    ai_box = ai_box.child(div().text_size(t.fs(12.5)).text_color(rgb(t.text)).child(comment.clone()));
                } else if let Some(e) = &self.stock.ai_error {
                    ai_box = ai_box.child(banner(t, &format!("AI 点评失败：{e}"), t.warn));
                }
                let ai_card = card(t).flex_1().min_w(px(360.))
                    .child(section_header(t, "AI 点评", None))
                    .child(ai_box)
                    .child(div().flex().flex_row().gap(px(6.)).flex_wrap()
                        .child(btn(t, "stock-ai-2", "生成 AI 点评", true, self.stock.ai_loading).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.stock_ai_comment(cx))))
                        .child(btn(t, "stock-verify", "明日验证", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.add_verification(cx)))));
                root = root.child(div().flex().flex_row().flex_wrap().gap(px(10.)).items_start().w_full().child(dash_card).child(ai_card));
            }
        }
        root
    }

    /// 指数视图：复用 K 线与指标图，不展示个股 F10/资金流等不适用的页签。
    fn render_kline_panel(&mut self, t: crate::theme::Theme, height: f32, cx: &mut Context<Self>) -> Div {
        // 周期：分时 / 日K / 周K / 月K
        let mut period_btns = seg_group(t);
        period_btns = period_btns.child(seg_btn(t, "per-intraday", "分时", self.stock.chart_show_intraday).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.stock.chart_show_intraday = true;
            this.stock.chart_hover = None;
            cx.notify();
        })));
        for p in Period::CHART_PERIODS {
            let active = !self.stock.chart_show_intraday && self.stock.period == p;
            period_btns = period_btns.child(seg_btn(t, eid(format!("per-{:?}", p)), p.label(), active).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.stock.chart_show_intraday = false;
                if this.stock.period == p {
                    cx.notify();
                } else {
                    this.load_chart(p, cx);
                }
            })));
        }
        let mut range_btns = seg_group(t);
        for r in ["30", "60", "120", "250", "500"] {
            let n = range_chip(r);
            range_btns = range_btns.child(seg_btn(t, eid(format!("range-{r}")), r, self.stock.chart_range == n).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.stock.chart_range = n;
                this.stock.chart_zoom = 1.0;
                this.stock.chart_pan = 0;
                this.stock.chart_hover = None;
                cx.notify();
            })));
        }
        let mut sub_btns = seg_group(t);
        for s in KlineSub::ALL {
            sub_btns = sub_btns.child(seg_btn(t, eid(format!("sub-{:?}", s)), s.label(), self.stock.chart_sub == s).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.stock.chart_sub = s;
                cx.notify();
            })));
        }
        let mut draw_btns = seg_group(t);
        for tool in DrawTool::ALL {
            draw_btns = draw_btns.child(seg_btn(t, eid(format!("draw-tool-{:?}", tool)), tool_short(tool), self.stock.draw_tool == tool).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.stock.draw_tool = tool;
                this.stock.draft = None;
                cx.notify();
            })));
        }
        let toolbar = if self.stock.chart_show_intraday {
            div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
                .child(period_btns)
                .child(tag(t, "分时走势", t.accent))
        } else {
            div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
                .child(div().flex().flex_row().items_center().gap(px(6.)).flex_wrap().child(period_btns).child(range_btns))
                .child(div().flex().flex_row().items_center().gap(px(6.)).flex_wrap().child(sub_btns).when(self.stock.chart_loading, |d| d.child(tag(t, "加载中…", t.muted))))
        };
        let draw_row = div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
            .child(div().flex().flex_row().items_center().gap(px(4.)).flex_wrap()
                .child(draw_btns)
                .when(!self.stock.drawings.is_empty(), |d| d.child(chip_btn(t, "draw-clear-all", format!("清除 {}", self.stock.drawings.len()), false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.stock.drawings.clear();
                    this.stock.draft = None;
                    cx.notify();
                })))))
            .child(div().flex().flex_row().items_center().gap(px(6.))
                .when(!self.stock.is_index, |d| d.child(chip_btn(t, "chart-fullscreen", "全屏", self.stock.chart_fullscreen).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.stock.chart_fullscreen = true;
                    cx.notify();
                }))))
                .child(chip_btn(t, "chart-expand", if self.stock.chart_expanded { "收起" } else { "放大" }, self.stock.chart_expanded).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.stock.chart_expanded = !this.stock.chart_expanded;
                    cx.notify();
                }))));

        if self.stock.chart_show_intraday {
            let intraday = self.stock.ctx.as_ref().and_then(|c| c.intraday.clone());
            let (intra_line, intra_stats) = match &intraday {
                Some(i) if !i.points.is_empty() => {
                    let prices: Vec<f64> = i.points.iter().map(|p| p.price).collect();
                    let avgs: Vec<f64> = i.points.iter().map(|p| p.avg_price).collect();
                    let high = prices.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                    let low = prices.iter().cloned().fold(f64::INFINITY, f64::min);
                    (
                        line_chart(t, vec![(prices.clone(), t.accent), (avgs, t.ma5)], (height - 96.0).max(220.0)),
                        div().flex().flex_row().items_center().gap(px(10.)).flex_wrap().w_full()
                            .child(div().text_size(t.fs(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(i.date.clone()))
                            .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("昨收 {:.2}", i.prev_close)))
                            .child(div().text_size(t.fs(12.)).text_color(rgb(t.up)).child(format!("高 {:.2}", if high.is_finite() { high } else { i.prev_close })))
                            .child(div().text_size(t.fs(12.)).text_color(rgb(t.down)).child(format!("低 {:.2}", if low.is_finite() { low } else { i.prev_close }))),
                    )
                }
                _ => (div().h(px((height - 96.0).max(220.0))).child(empty_state(t, if self.stock.chart_loading { "正在加载分时…" } else { "暂无分时数据" })), div()),
            };
            return card(t).child(toolbar).child(intra_stats).child(intra_line);
        }

        let range = self.stock.chart_range;
        let total = self.stock.chart_bars.len();
        let (start, vis_len) = visible_span(total, range, self.stock.chart_zoom, self.stock.chart_pan);
        let hover = self.stock.chart_hover;
        let view_idx = hover.map(|i| (start + i.min(vis_len.saturating_sub(1))).min(total.saturating_sub(1)));
        let ohlc_idx = view_idx.unwrap_or_else(|| total.saturating_sub(1));
        let bar_opt = self.stock.chart_bars.get(ohlc_idx).cloned();
        let ma_at = |arr: &Vec<f64>| arr.get(ohlc_idx).copied().map(|v| fmt(v, 2)).unwrap_or_else(|| "--".into());
        let ma_vals = [
            ma_at(&self.stock.chart_ma.0),
            ma_at(&self.stock.chart_ma.1),
            ma_at(&self.stock.chart_ma.2),
            ma_at(&self.stock.chart_ma.3),
        ];
        let info_row = if let Some(b) = &bar_opt {
            div().flex().flex_row().items_center().gap(px(10.)).flex_wrap().w_full().px(px(10.)).py(px(5.)).rounded(px(8.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border_soft))
                .child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(b.date.clone()))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("开 {}", fmt(b.open, 2))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("高 {}", fmt(b.high, 2))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("低 {}", fmt(b.low, 2))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.change_color(b.change_pct))).child(format!("收 {} ({:+.2}%)", fmt(b.close, 2), b.change_pct)))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("量 {}", money(b.volume))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("额 {}", money(b.amount))))
        } else {
            div().child(empty_state(t, "暂无K线"))
        };
        let mut ma_row = div().flex().flex_row().items_center().gap(px(4.)).flex_wrap().w_full();
        for (i, (label, c)) in [("MA5", t.ma5), ("MA10", t.ma10), ("MA20", t.ma20), ("MA60", t.ma60)].into_iter().enumerate() {
            let vis = self.stock.ma_visible[i];
            ma_row = ma_row.child(
                div().id(eid(format!("ma-toggle-{i}"))).flex().flex_row().items_center().gap(px(4.)).px(px(6.)).py(px(2.)).rounded(px(5.))
                    .cursor_pointer().when(!vis, |d| d.opacity(0.4)).hover(move |s| s.bg(rgb(t.surface2)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { this.stock.ma_visible[i] = !this.stock.ma_visible[i]; cx.notify(); }))
                    .child(div().w(px(8.)).h(px(2.)).rounded(px(99.)).bg(rgb(c)))
                    .child(div().font_family("JetBrains Mono").text_size(t.fs(10.5)).text_color(rgb(c)).child(format!("{} {}", label, ma_vals[i]))),
            );
        }
        if self.stock.draw_tool != DrawTool::Cursor {
            ma_row = ma_row.child(tag(t, format!("当前：{} · 图中点击/拖拽绘制", self.stock.draw_tool.label()), t.accent));
        }

        let geom = self.stock.chart_geom.clone();
        let geom_move = geom.clone();
        let chart_box = div()
            .id("stock-kline-chart")
            .w_full()
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                let g = *geom.lock().unwrap_or_else(|e| e.into_inner());
                if g.n == 0 || g.plot_w <= 0.0 {
                    return;
                }
                let mx = f32::from(ev.position.x);
                let my = f32::from(ev.position.y);
                if ev.click_count >= 2 && this.stock.draw_tool == DrawTool::Cursor {
                    this.stock.chart_fullscreen = !this.stock.chart_fullscreen;
                    this.stock.drag = None;
                    cx.notify();
                    return;
                }
                let bar = g.bar_at(mx);
                let price = g.price_at(my);
                match this.stock.draw_tool {
                    DrawTool::Cursor => {
                        this.stock.drag = Some((mx, this.stock.chart_pan, false));
                    }
                    DrawTool::Trend | DrawTool::Rect | DrawTool::Fib => {
                        let kind = match this.stock.draw_tool {
                            DrawTool::Trend => ChartDrawingKind::Trend,
                            DrawTool::Rect => ChartDrawingKind::Rect,
                            _ => ChartDrawingKind::Fib,
                        };
                        this.stock.draft = Some(ChartDrawing { kind, a_bar: bar, a_price: price, b_bar: bar, b_price: price, text: String::new() });
                    }
                    DrawTool::HLine => {
                        this.stock.drawings.push(ChartDrawing { kind: ChartDrawingKind::HLine, a_bar: bar, a_price: price, b_bar: bar, b_price: price, text: String::new() });
                    }
                    DrawTool::Text => {
                        this.stock.drawings.push(ChartDrawing { kind: ChartDrawingKind::Text, a_bar: bar, a_price: price, b_bar: bar, b_price: price, text: "标注".into() });
                    }
                    DrawTool::Eraser => {
                        if let Some(pos) = this.stock.drawings.iter().position(|d| hit_drawing(d, &g, mx, my)) {
                            this.stock.drawings.remove(pos);
                        }
                    }
                }
                cx.notify();
            }))
            .on_mouse_move(cx.listener(move |this, ev: &gpui::MouseMoveEvent, _, cx| {
                let g = *geom_move.lock().unwrap_or_else(|e| e.into_inner());
                if g.n == 0 || g.plot_w <= 0.0 {
                    return;
                }
                let mx = f32::from(ev.position.x);
                let my = f32::from(ev.position.y);
                let x = mx - (g.ox + g.plot_x);
                let next = if x >= 0.0 && x <= g.plot_w {
                    Some(((x / g.plot_w) * g.n as f32).floor().max(0.0).min((g.n - 1) as f32) as usize)
                } else {
                    None
                };
                let mut changed = this.stock.chart_hover != next;
                this.stock.chart_hover = next;
                if let Some(d) = this.stock.draft.as_mut() {
                    d.b_bar = g.bar_at(mx);
                    d.b_price = g.price_at(my);
                    changed = true;
                }
                if let Some((sx, start_pan, moved)) = this.stock.drag {
                    let dx = mx - sx;
                    let moved = moved || dx.abs() > 3.0;
                    let bar_w = (g.plot_w / g.n.max(1) as f32).max(1.0);
                    let shift = (dx / bar_w).round() as i64;
                    let max_pan = total.saturating_sub(vis_len.max(20));
                    let new_pan = (start_pan as i64 + shift).clamp(0, max_pan as i64) as usize;
                    if this.stock.chart_pan != new_pan {
                        this.stock.chart_pan = new_pan;
                        changed = true;
                    }
                    this.stock.drag = Some((sx, start_pan, moved));
                }
                if changed {
                    cx.notify();
                }
            }))
            .on_mouse_up(gpui::MouseButton::Left, cx.listener(move |this, _: &gpui::MouseUpEvent, _, cx| {
                if let Some(d) = this.stock.draft.take() {
                    let ok = match d.kind {
                        ChartDrawingKind::Trend => (d.a_bar - d.b_bar).abs() > 0.2 || (d.a_price - d.b_price).abs() > 0.001,
                        ChartDrawingKind::Rect | ChartDrawingKind::Fib => (d.a_bar - d.b_bar).abs() > 0.2 || (d.a_price - d.b_price).abs() > 0.001,
                        _ => true,
                    };
                    if ok {
                        this.stock.drawings.push(d);
                    }
                }
                this.stock.drag = None;
                cx.notify();
            }))
            .on_mouse_up_out(gpui::MouseButton::Left, cx.listener(move |this, _: &gpui::MouseUpEvent, _, cx| {
                if let Some(d) = this.stock.draft.take() {
                    let ok = (d.a_bar - d.b_bar).abs() > 0.2 || (d.a_price - d.b_price).abs() > 0.001;
                    if ok {
                        this.stock.drawings.push(d);
                    }
                }
                this.stock.drag = None;
                cx.notify();
            }))
            .on_scroll_wheel(cx.listener(move |this, ev: &gpui::ScrollWheelEvent, _, cx| {
                let dy = match ev.delta {
                    gpui::ScrollDelta::Pixels(p) => f32::from(p.y),
                    gpui::ScrollDelta::Lines(l) => l.y * 24.0,
                };
                if dy.abs() < 0.01 {
                    return;
                }
                let factor = if dy < 0.0 { 1.12 } else { 0.89 };
                let new_zoom = (this.stock.chart_zoom * factor).clamp(0.5, 6.0);
                if (new_zoom - this.stock.chart_zoom).abs() > 0.001 {
                    this.stock.chart_zoom = new_zoom;
                    let base = this.stock.chart_range.max(20);
                    let t_total = this.stock.chart_bars.len();
                    let new_vis = ((base as f32 / new_zoom).round() as usize).clamp(20, t_total.max(20)).min(t_total.max(1));
                    let max_pan = t_total.saturating_sub(new_vis);
                    this.stock.chart_pan = this.stock.chart_pan.min(max_pan);
                    this.stock.chart_hover = None;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(kline_chart(
                t,
                self.stock.chart_bars.clone(),
                self.stock.chart_ma.clone(),
                self.stock.chart_sub,
                vis_len.max(20),
                self.stock.chart_pan,
                self.stock.chart_hover,
                self.stock.chart_geom.clone(),
                height,
                self.stock.ma_visible,
                self.stock.drawings.clone(),
                self.stock.draft.clone(),
            ));

        card(t).child(toolbar).child(draw_row).child(ma_row).child(info_row).child(chart_box)
    }

    fn render_index_view(&mut self, t: crate::theme::Theme, mut root: Div, cx: &mut Context<Self>) -> Div {
        let Some(q) = self.stock.index_quote.clone() else {
            root = root.child(card(t).child(empty_state(t, if self.stock.loading { "正在加载指数行情…" } else { "暂无指数数据" })));
            return root;
        };
        let color = t.change_color(q.change_pct);
        let stats = [
            ("今开".to_string(), fmt(q.open, 2)),
            ("最高".to_string(), if q.high > 0.0 { fmt(q.high, 2) } else { "--".into() }),
            ("最低".to_string(), if q.low > 0.0 { fmt(q.low, 2) } else { "--".into() }),
            ("昨收".to_string(), if q.prev_close > 0.0 { fmt(q.prev_close, 2) } else { "--".into() }),
            ("成交额".to_string(), money(q.amount)),
            ("更新时间".to_string(), q.updated_at.chars().skip(11).collect::<String>()),
        ];
        let mut stat_row = div().flex().flex_row().gap(px(6.)).w_full();
        for (k, v) in &stats {
            stat_row = stat_row.child(quote_stat(t, k, v.clone(), None));
        }
        let head = card(t)
            .child(div().flex().flex_row().items_end().justify_between().gap(px(10.)).flex_wrap().w_full()
                .child(div().flex().flex_col().gap(px(5.))
                    .child(div().flex().flex_row().items_baseline().gap(px(8.)).flex_wrap()
                        .child(div().text_size(t.fs(22.)).font_weight(FontWeight::BOLD).text_color(rgb(t.text)).child(q.name.clone()))
                        .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("{} · 指数", q.symbol)))
                        .child(tag(t, "指数 K 线", t.accent)))
                    .child(div().text_size(t.fs(11.)).text_color(rgb(t.muted)).child("回测与选股使用本地历史库中的个股数据；指数仅用于行情参考与基准对比。")))
                .child(div().flex().flex_row().items_baseline().gap(px(8.))
                    .child(div().text_size(t.fs(32.)).font_weight(FontWeight::BOLD).text_color(rgb(color)).child(format!("{:.2}", q.price)))
                    .child(div().text_size(t.fs(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(format!("{:+.2}", q.change)))
                    .child(tag(t, pct(q.change_pct), color))))
            .child(stat_row);
        root = root.child(head);

        let range = self.stock.chart_range;
        let vis_len = self.stock.chart_bars.len().min(range.max(20));
        let start = self.stock.chart_bars.len().saturating_sub(vis_len);
        let view_idx = self.stock.chart_hover.map(|i| (start + i).min(self.stock.chart_bars.len().saturating_sub(1)));
        let ohlc_idx = view_idx.unwrap_or_else(|| self.stock.chart_bars.len().saturating_sub(1));
        let bar_opt = self.stock.chart_bars.get(ohlc_idx).cloned();
        let mut period_btns = seg_group(t);
        for p in Period::CHART_PERIODS {
            period_btns = period_btns.child(seg_btn(t, eid(format!("idx-per-{:?}", p)), p.label(), self.stock.period == p).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.load_chart(p, cx))));
        }
        let mut range_btns = seg_group(t);
        for r in ["30", "60", "120", "250", "500"] {
            let n = range_chip(r);
            range_btns = range_btns.child(seg_btn(t, eid(format!("idx-range-{r}")), r, self.stock.chart_range == n).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.stock.chart_range = n;
                this.stock.chart_hover = None;
                cx.notify();
            })));
        }
        let mut sub_btns = seg_group(t);
        for s in KlineSub::ALL {
            sub_btns = sub_btns.child(seg_btn(t, eid(format!("idx-sub-{:?}", s)), s.label(), self.stock.chart_sub == s).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.stock.chart_sub = s;
                cx.notify();
            })));
        }
        let toolbar = if self.stock.chart_show_intraday {
            div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
                .child(period_btns)
                .child(tag(t, "分时走势", t.accent))
        } else {
            div().flex().flex_row().items_center().justify_between().gap(px(8.)).flex_wrap().w_full()
                .child(div().flex().flex_row().items_center().gap(px(6.)).flex_wrap().child(period_btns).child(range_btns))
                .child(div().flex().flex_row().items_center().gap(px(6.)).flex_wrap().child(sub_btns).when(self.stock.chart_loading, |d| d.child(tag(t, "加载中…", t.muted))))
        };
        let info_row = if let Some(b) = &bar_opt {
            let ma_at = |arr: &Vec<f64>| arr.get(ohlc_idx).copied().map(|v| fmt(v, 2)).unwrap_or_else(|| "--".into());
            div().flex().flex_row().items_center().gap(px(10.)).flex_wrap().w_full().px(px(10.)).py(px(6.)).rounded(px(8.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border_soft))
                .child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(b.date.clone()))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("开 {}", fmt(b.open, 2))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("高 {}", fmt(b.high, 2))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("低 {}", fmt(b.low, 2))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.change_color(b.change_pct))).child(format!("收 {} ({:+.2}%)", fmt(b.close, 2), b.change_pct)))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.muted)).child(format!("量 {}", money(b.volume))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.ma5)).child(format!("MA5 {}", ma_at(&self.stock.chart_ma.0))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.ma10)).child(format!("MA10 {}", ma_at(&self.stock.chart_ma.1))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.ma20)).child(format!("MA20 {}", ma_at(&self.stock.chart_ma.2))))
                .child(div().text_size(t.fs(12.)).text_color(rgb(t.ma60)).child(format!("MA60 {}", ma_at(&self.stock.chart_ma.3))))
        } else {
            div().child(empty_state(t, "暂无K线"))
        };
        let geom = self.stock.chart_geom.clone();
        let chart_box = div()
            .id("index-kline-chart")
            .w_full()
            .on_mouse_move(cx.listener(move |this, ev: &gpui::MouseMoveEvent, _, cx| {
                let g = *geom.lock().unwrap_or_else(|e| e.into_inner());
                if g.n == 0 || g.plot_w <= 0.0 {
                    return;
                }
                let x = f32::from(ev.position.x) - (g.ox + g.plot_x);
                let next = if x >= 0.0 && x <= g.plot_w {
                    Some(((x / g.plot_w) * g.n as f32).floor().max(0.0).min((g.n - 1) as f32) as usize)
                } else {
                    None
                };
                if this.stock.chart_hover != next {
                    this.stock.chart_hover = next;
                    cx.notify();
                }
            }))
            .child(kline_chart(
                t,
                self.stock.chart_bars.clone(),
                self.stock.chart_ma.clone(),
                self.stock.chart_sub,
                range,
                0,
                self.stock.chart_hover,
                self.stock.chart_geom.clone(),
                if self.stock.chart_expanded { 640.0 } else { 420.0 },
                self.stock.ma_visible,
                Vec::new(),
                None,
            ));
        root.child(card(t).child(toolbar).child(info_row).child(chart_box))
    }
}

