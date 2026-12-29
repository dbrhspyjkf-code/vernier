//! 资讯中心：7x24 快讯、公告、券商研报（行业/宏观）、龙虎榜。

use crate::state::{NewsTab, AtwApp};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use atw_core::util::money;

impl AtwApp {
    pub fn page_news(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let tab = self.news.tab.unwrap_or(NewsTab::Fast);
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        let right = div().flex().flex_row().gap(px(6.)).flex_wrap()
            .child(btn(t, "news-refresh", if self.news.loading { "加载中…" } else { "刷新资讯" }, true, self.news.loading).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.load_news(cx))));
        root = root.child(page_title(t, "资讯中心", "", Some(right)));
        if let Some(e) = &self.news.error {
            root = root.child(banner(t, &format!("部分资讯加载失败：{e}"), t.warn));
        }
        let mut tabs = tab_bar(t);
        tabs = tabs
            .child(tab_btn(t, "news-tab-fast", format!("7x24 快讯 {}", self.news.fast.len()), tab == NewsTab::Fast).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.news.tab = Some(NewsTab::Fast); cx.notify(); })))
            .child(tab_btn(t, "news-tab-ann", format!("公告 {}", self.news.announcements.len()), tab == NewsTab::Announcements).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.news.tab = Some(NewsTab::Announcements); cx.notify(); })))
            .child(tab_btn(t, "news-tab-rep", format!("研报 {}", self.news.reports.len()), tab == NewsTab::Reports).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.news.tab = Some(NewsTab::Reports); cx.notify(); })))
            .child(tab_btn(t, "news-tab-lhb", format!("龙虎榜 {}", self.news.lhb.len()), tab == NewsTab::Lhb).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.news.tab = Some(NewsTab::Lhb); cx.notify(); })));
        root = root.child(tabs);

        match tab {
            NewsTab::Fast => {
                if self.news.fast.is_empty() {
                    return root.child(card(t).child(empty_state(t, if self.news.loading { "正在抓取快讯…" } else { "暂无快讯" })));
                }
                let starred_count = self.news.fast.iter().filter(|n| self.news.starred.contains(&n.title)).count();
                let mut filter = div().flex().flex_row().items_center().gap(px(5.));
                filter = filter
                    .child(chip_btn(t, "news-filter-all", "全部", !self.news.only_starred).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.news.only_starred = false; cx.notify(); })))
                    .child(chip_btn(t, "news-filter-star", format!("收藏 {}", starred_count), self.news.only_starred).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.news.only_starred = true; cx.notify(); })));
                let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                let mut last_date = String::new();
                let mut shown = 0usize;
                for (i, n) in self.news.fast.iter().enumerate() {
                    let key = n.title.clone();
                    let starred = self.news.starred.contains(&key);
                    if self.news.only_starred && !starred {
                        continue;
                    }
                    let read = self.news.read.contains(&key);
                    let sym_opt = n.symbol.clone().filter(|s| s.len() == 6);
                    let date = n.time.chars().take(10).collect::<String>();
                    if !date.is_empty() && date != last_date {
                        last_date = date.clone();
                        rows = rows.child(div().flex().flex_row().items_center().gap(px(8.)).pt(px(8.)).pb(px(3.))
                            .child(div().w(px(3.)).h(px(10.)).rounded(px(99.)).bg(rgb(t.accent)))
                            .child(div().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.muted)).child(date)));
                    }
                    shown += 1;
                    let time = n.time.chars().skip(11).take(5).collect::<String>();
                    let key_star = key.clone();
                    let key_read = key.clone();
                    let mut row = div().id(eid(format!("fast-{}-{i}", n.time))).flex().flex_row().items_start().gap(px(10.)).px(px(8.)).py(px(7.)).rounded(px(8.))
                        .when(shown % 2 == 0, |d| d.bg(rgb(t.row_alt)))
                        .when(read, |d| d.opacity(0.72))
                        .child(div().w(px(40.)).flex_none().text_size(px(10.5)).text_color(rgb(t.faint)).child(if time.is_empty() { n.time.chars().take(5).collect::<String>() } else { time }))
                        .child(div().w(px(3.)).h(px(13.)).flex_none().mt(px(2.)).rounded(px(99.)).bg(rgb(if starred { t.warn } else { t.accent })))
                        .child(
                            div().flex().flex_col().gap(px(3.)).flex_1().min_w(px(0.))
                                .child(div().flex().flex_row().items_center().gap(px(6.)).w_full()
                                    .child(tag(t, &n.source, t.accent))
                                    .when_some(sym_opt.clone(), |d, sym| d.child(chip_btn(t, eid(format!("fast-sym-{i}-{sym}")), format!("{} →", sym), false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        this.news.read.insert(key_read.clone());
                                        this.open_stock(sym.clone(), cx);
                                    }))))
                                    .child(div().flex_1().min_w(px(0.)).text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(n.title.clone())))
                                .when(!n.summary.is_empty() && n.summary != n.title, |d| {
                                    let sum = if n.summary.chars().count() > 140 { format!("{}…", n.summary.chars().take(140).collect::<String>()) } else { n.summary.clone() };
                                    d.child(div().w_full().text_size(px(11.)).line_height(px(17.)).text_color(rgb(t.muted)).child(sum))
                                }),
                        )
                        .child(chip_btn(t, eid(format!("fast-star-{i}")), if starred { "★" } else { "☆" }, starred).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_news_star(&key_star, cx))));
                    let _ = &mut row;
                    rows = rows.child(row);
                }
                if shown == 0 {
                    rows = rows.child(empty_state(t, "暂无收藏快讯，点击每条右侧 ☆ 收藏"));
                }
                root.child(card(t).child(section_header(t, "实时快讯", None).child(div().flex().flex_row().items_center().gap(px(6.)).child(filter).child(tag(t, format!("{} 条", shown), t.accent)))).child(rows))
            }
            NewsTab::Announcements => {
                if self.news.announcements.is_empty() {
                    return root.child(card(t).child(empty_state(t, "暂无公告")));
                }
                let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                for (i, n) in self.news.announcements.iter().enumerate() {
                    let sym = n.symbol.clone().unwrap_or_default();
                    let clickable = sym.len() == 6;
                    let mut row = div().id(eid(format!("ann-{}", n.title))).flex().flex_row().items_center().gap(px(8.)).px(px(8.)).py(px(7.)).rounded(px(7.))
                        .when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                        .child(tag(t, &n.source, t.warn))
                        .when(!sym.is_empty(), |d| d.child(tag(t, &sym, t.accent)))
                        .child(div().w(px(96.)).flex_none().text_size(px(10.5)).text_color(rgb(t.faint)).child(n.time.chars().take(16).collect::<String>()))
                        .child(div().flex_1().min_w(px(0.)).text_size(px(12.)).text_color(rgb(t.text)).child(n.title.clone()));
                    if clickable {
                        let sym2 = sym.clone();
                        row = row.cursor_pointer()
                            .hover(move |s| s.bg(rgb(t.surface2)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym2.clone(), cx)));
                    }
                    rows = rows.child(row);
                }
                root.child(card(t).child(section_header(t, "全市场最新公告", None).child(tag(t, format!("{} 条", self.news.announcements.len()), t.warn))).child(rows))
            }
            NewsTab::Reports => {
                let kind = self.news.report_kind.clone();
                let mut kind_bar = tab_bar(t);
                kind_bar = kind_bar
                    .child(tab_btn(t, "rep-ind", "行业研报", kind == "industry").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.load_reports_kind("industry", cx))))
                    .child(tab_btn(t, "rep-macro", "宏观研报", kind == "macro").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.load_reports_kind("macro", cx))));
                let cols = [("日期", 82.0, false), ("机构", 110.0, false), ("标题", 0.0, true), ("行业", 86.0, false)];
                let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                for (i, r) in self.news.reports.iter().enumerate() {
                    let cells = vec![Cell::w(&r.publish_date, 82.).color(t.muted), Cell::w(&r.org, 110.), Cell::flex(&r.title), Cell::w(&r.industry, 86.).color(t.accent)];
                    rows = rows.child(table_row(t, &cells, i % 2 == 1));
                }
                root.child(card(t).child(section_header(t, "券商研报", None).child(kind_bar)).child(table_header(t, &cols)).child(if self.news.reports.is_empty() { div().p(px(10.)).child(empty_state(t, "暂无研报")) } else { rows }))
            }
            NewsTab::Lhb => {
                if self.news.lhb.is_empty() {
                    return root.child(card(t).child(empty_state(t, "暂无龙虎榜数据")));
                }
                let cols = [("日期", 82.0, false), ("股票", 132.0, false), ("收盘", 64.0, false), ("涨跌%", 64.0, false), ("净买入", 84.0, false), ("上榜原因", 0.0, true), ("解读", 150.0, false)];
                let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                for (i, l) in self.news.lhb.iter().enumerate() {
                    let item = l.clone();
                    let selected = self.news.lhb_selected.as_ref().map(|x| x.symbol == l.symbol && x.date == l.date).unwrap_or(false);
                    let cells = vec![
                        Cell::w(&l.date, 82.).color(t.muted),
                        Cell::w(format!("{} {}", l.symbol, l.name), 132.).bold(),
                        Cell::w(format!("{:.2}", l.close), 64.),
                        Cell::w(format!("{:+.2}", l.change_pct), 64.).color(t.change_color(l.change_pct)),
                        Cell::w(money(l.net_buy), 84.).color(if l.net_buy >= 0.0 { t.up } else { t.down }),
                        Cell::flex(&l.reason),
                        Cell::w(l.explanation.chars().take(18).collect::<String>(), 150.).color(t.muted),
                    ];
                    rows = rows.child(table_row_clickable(t, eid(format!("lhb-{i}")), &cells, i % 2 == 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.select_lhb(item.clone(), cx))));
                    if selected {
                        rows = rows.child(div().text_size(px(10.)).text_color(rgb(t.accent)).px(px(8.)).pb(px(4.)).child("已选中：查看下方席位明细"));
                    }
                }
                let table_card = card(t).child(section_header(t, "龙虎榜（同股多原因已合并）", None).child(tag(t, format!("{} 条 · 点击查看席位", self.news.lhb.len()), t.warn))).child(table_header(t, &cols)).child(rows);
                if let Some(sel) = &self.news.lhb_selected {
                    let sym = sel.symbol.clone();
                    let mut seats_box = div().flex().flex_col().gap(px(4.)).w_full();
                    if self.news.lhb_seats_loading {
                        seats_box = seats_box.child(empty_state(t, "正在加载买入/卖出前五营业部席位…"));
                    } else if let Some(e) = &self.news.lhb_seats_error {
                        seats_box = seats_box.child(banner(t, &format!("席位加载失败：{e}"), t.warn));
                    } else if self.news.lhb_seats.is_empty() {
                        seats_box = seats_box.child(empty_state(t, "暂无席位明细"));
                    } else {
                        for side in ["买入", "卖出"] {
                            let list: Vec<_> = self.news.lhb_seats.iter().filter(|s| s.side == side).collect();
                            if list.is_empty() {
                                continue;
                            }
                            seats_box = seats_box.child(div().text_size(px(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(if side == "买入" { t.up } else { t.down })).pt(px(4.)).child(format!("{}前五营业部", side)));
                            for (i, s) in list.iter().enumerate() {
                                seats_box = seats_box.child(
                                    div().flex().flex_row().items_center().gap(px(8.)).w_full().px(px(8.)).py(px(5.)).rounded(px(6.)).when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                                        .child(tag(t, &s.side, if s.side == "买入" { t.up } else { t.down }))
                                        .child(div().flex_1().min_w(px(0.)).text_size(px(11.5)).text_color(rgb(t.text)).child(s.name.clone()))
                                        .child(div().w(px(88.)).flex_none().text_size(px(11.)).text_color(rgb(t.muted)).child(format!("买 {}", money(s.buy))))
                                        .child(div().w(px(88.)).flex_none().text_size(px(11.)).text_color(rgb(t.muted)).child(format!("卖 {}", money(s.sell))))
                                        .child(div().w(px(88.)).flex_none().text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(rgb(if s.net >= 0.0 { t.up } else { t.down })).child(format!("净 {}", money(s.net)))),
                                );
                            }
                        }
                    }
                    let seat_card = card(t).child(div().flex().flex_row().items_center().justify_between().w_full()
                        .child(section_header(t, &format!("席位明细 · {} {} · {}", sel.symbol, sel.name, sel.date), None))
                        .child(btn(t, "lhb-open-stock", "查看个股 K 线", false, false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx))))).child(seats_box);
                    return root.child(seat_card).child(table_card);
                }
                root.child(table_card)
            }
        }
    }
}
