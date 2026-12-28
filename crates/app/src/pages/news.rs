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
                let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
                let mut last_date = String::new();
                for (i, n) in self.news.fast.iter().enumerate() {
                    let date = n.time.chars().take(10).collect::<String>();
                    if !date.is_empty() && date != last_date {
                        last_date = date.clone();
                        rows = rows.child(div().flex().flex_row().items_center().gap(px(8.)).pt(px(8.)).pb(px(3.))
                            .child(div().w(px(3.)).h(px(10.)).rounded(px(99.)).bg(rgb(t.accent)))
                            .child(div().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.muted)).child(date)));
                    }
                    let time = n.time.chars().skip(11).take(5).collect::<String>();
                    rows = rows.child(
                        div().flex().flex_row().items_start().gap(px(10.)).px(px(8.)).py(px(7.)).rounded(px(8.)).when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                            .child(div().w(px(40.)).flex_none().text_size(px(10.5)).text_color(rgb(t.faint)).child(if time.is_empty() { n.time.chars().take(5).collect::<String>() } else { time }))
                            .child(div().w(px(3.)).h(px(13.)).flex_none().mt(px(2.)).rounded(px(99.)).bg(rgb(t.accent)))
                            .child(
                                div().flex().flex_col().gap(px(3.)).flex_1().min_w(px(0.))
                                    .child(div().flex().flex_row().items_center().gap(px(6.)).w_full()
                                        .child(tag(t, &n.source, t.accent))
                                        .child(div().flex_1().min_w(px(0.)).text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(n.title.clone())))
                                    .when(!n.summary.is_empty() && n.summary != n.title, |d| {
                                        let sum = if n.summary.chars().count() > 140 { format!("{}…", n.summary.chars().take(140).collect::<String>()) } else { n.summary.clone() };
                                        d.child(div().w_full().text_size(px(11.)).line_height(px(17.)).text_color(rgb(t.muted)).child(sum))
                                    }),
                            ),
                    );
                }
                root.child(card(t).child(section_header(t, "实时快讯", None).child(tag(t, format!("{} 条", self.news.fast.len()), t.accent))).child(rows))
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
                root.child(card(t).child(section_header(t, "最新公告", None).child(tag(t, format!("{} 条", self.news.announcements.len()), t.warn))).child(rows))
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
                    let sym = l.symbol.clone();
                    let cells = vec![
                        Cell::w(&l.date, 82.).color(t.muted),
                        Cell::w(format!("{} {}", l.symbol, l.name), 132.).bold(),
                        Cell::w(format!("{:.2}", l.close), 64.),
                        Cell::w(format!("{:+.2}", l.change_pct), 64.).color(t.change_color(l.change_pct)),
                        Cell::w(money(l.net_buy), 84.).color(if l.net_buy >= 0.0 { t.up } else { t.down }),
                        Cell::flex(&l.reason),
                        Cell::w(l.explanation.chars().take(18).collect::<String>(), 150.).color(t.muted),
                    ];
                    rows = rows.child(table_row_clickable(t, eid(format!("lhb-{i}")), &cells, i % 2 == 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx))));
                }
                root.child(card(t).child(section_header(t, "龙虎榜", None).child(tag(t, format!("{} 条", self.news.lhb.len()), t.warn))).child(table_header(t, &cols)).child(rows))
            }
        }
    }
}
