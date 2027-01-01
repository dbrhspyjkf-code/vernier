//! 资讯中心：7x24 快讯、公告、券商研报（行业/宏观）、龙虎榜，以及右侧板块热力/热议个股/龙虎榜速览。

use crate::state::{VernierApp, NewsTab};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use vernier_core::util::money;

const NEWS_CATS: [(&str, &str); 8] = [
    ("all", "全部"),
    ("watch", "只看自选"),
    ("macro", "宏观"),
    ("semi", "半导体"),
    ("newenergy", "新能源"),
    ("ai", "AI算力"),
    ("consumption", "消费"),
    ("finance", "金融"),
];

fn news_matches(n: &vernier_core::domain::NewsItem, cat: &str, watchlist: &[String]) -> bool {
    match cat {
        "all" => true,
        "watch" => n.symbol.as_ref().map(|s| watchlist.contains(s)).unwrap_or(false),
        "macro" => {
            let hay = format!("{} {}", n.title, n.summary).to_lowercase();
            ["宏观", "央行", "利率", "降准", "降息", "gdp", "cpi", "pmi", "汇率", "财政", "政策", "经济"].iter().any(|k| hay.contains(k))
        }
        "semi" => {
            let hay = format!("{} {}", n.title, n.summary).to_lowercase();
            ["半导体", "芯片", "晶圆", "光刻", "存储", "封装", "集成电路"].iter().any(|k| hay.contains(k))
        }
        "newenergy" => {
            let hay = format!("{} {}", n.title, n.summary).to_lowercase();
            ["新能源", "锂电", "光伏", "储能", "风电", "电池", "充电桩", "汽车"].iter().any(|k| hay.contains(k))
        }
        "ai" => {
            let hay = format!("{} {}", n.title, n.summary).to_lowercase();
            ["ai", "人工智能", "算力", "大模型", "机器人", "数据中心", "智能"].iter().any(|k| hay.contains(k))
        }
        "consumption" => {
            let hay = format!("{} {}", n.title, n.summary).to_lowercase();
            ["消费", "白酒", "零售", "家电", "食品", "旅游", "餐饮"].iter().any(|k| hay.contains(k))
        }
        "finance" => {
            let hay = format!("{} {}", n.title, n.summary).to_lowercase();
            ["金融", "银行", "证券", "保险", "券商", "地产", "房地产"].iter().any(|k| hay.contains(k))
        }
        _ => true,
    }
}

fn announcement_time(n: &vernier_core::domain::NewsItem) -> String {
    let raw = n.time.chars().take(16).collect::<String>();
    let date_part = raw.chars().take(10).collect::<String>();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    if date_part > today {
        format!("{raw} 公告日")
    } else {
        raw
    }
}

impl VernierApp {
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

        let main = match tab {
            NewsTab::Fast => self.news_fast_panel(cx),
            NewsTab::Announcements => self.news_announcements_panel(cx),
            NewsTab::Reports => self.news_reports_panel(cx),
            NewsTab::Lhb => self.news_lhb_panel(cx),
        };
        let sidebar = self.news_sidebar(cx);
        root.child(div().flex().flex_row().gap(px(12.)).items_start().w_full()
            .child(div().flex().flex_col().gap(px(12.)).flex_1().min_w(px(0.)).child(main))
            .child(div().w(px(270.)).flex_none().child(sidebar)))
    }

    fn news_fast_panel(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        if self.news.fast.is_empty() {
            return card(t).child(empty_state(t, if self.news.loading { "正在抓取快讯…" } else { "暂无快讯" }));
        }
        let starred_count = self.news.fast.iter().filter(|n| self.news.starred.contains(&n.title)).count();
        let mut filter = div().flex().flex_row().items_center().gap(px(5.)).flex_wrap();
        let current_cat = if self.news.category.is_empty() { "all".to_string() } else { self.news.category.clone() };
        for (key, label) in NEWS_CATS {
            let k = key.to_string();
            let active = if k == "watch" { self.news.only_watch } else { current_cat == k && !self.news.only_watch };
            filter = filter.child(chip_btn(t, eid(format!("news-cat-{key}")), label, active).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if k == "watch" {
                    this.news.only_watch = !this.news.only_watch;
                    if this.news.only_watch { this.news.category = "all".into(); }
                } else {
                    this.news.only_watch = false;
                    this.news.category = k.clone();
                }
                cx.notify();
            })));
        }
        filter = filter
            .child(chip_btn(t, "news-filter-star", format!("收藏 {}", starred_count), self.news.only_starred).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.news.only_starred = true; cx.notify(); })));

        let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
        let mut last_date = String::new();
        let mut shown = 0usize;
        let watchlist = self.settings.watchlist.clone();
        let cat = if self.news.only_watch { "watch".to_string() } else if self.news.category.is_empty() { "all".to_string() } else { self.news.category.clone() };
        for (i, n) in self.news.fast.iter().enumerate() {
            let key = n.title.clone();
            let starred = self.news.starred.contains(&key);
            if self.news.only_starred && !starred {
                continue;
            }
            if !news_matches(n, &cat, &watchlist) {
                continue;
            }
            let read = self.news.read.contains(&key);
            let sym_opt = n.symbol.clone().filter(|s| s.len() == 6);
            let date = n.time.chars().take(10).collect::<String>();
            if !date.is_empty() && date != last_date {
                last_date = date.clone();
                rows = rows.child(div().flex().flex_row().items_center().gap(px(8.)).pt(px(8.)).pb(px(3.))
                    .child(div().w(px(3.)).h(px(10.)).rounded(px(99.)).bg(rgb(t.accent)))
                    .child(div().text_size(t.fs(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.muted)).child(date)));
            }
            shown += 1;
            let time = n.time.chars().skip(11).take(5).collect::<String>();
            let key_star = key.clone();
            let key_read = key.clone();
            let summary_clean = {
                let title = n.title.trim();
                let rest = n.summary.trim().strip_prefix(title).unwrap_or(n.summary.trim());
                rest.trim_start_matches(|c: char| c.is_whitespace() || "：:，,|—-".contains(c)).trim().to_string()
            };
            let mut row = div().id(eid(format!("fast-{}-{i}", n.time))).flex().flex_row().items_start().gap(px(10.)).px(px(8.)).py(px(7.)).rounded(px(8.))
                .when(shown % 2 == 0, |d| d.bg(rgb(t.row_alt)))
                .when(read, |d| d.opacity(0.72))
                .child(div().w(px(40.)).flex_none().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(if time.is_empty() { n.time.chars().take(5).collect::<String>() } else { time }))
                .child(div().w(px(3.)).h(px(13.)).flex_none().mt(px(2.)).rounded(px(99.)).bg(rgb(if starred { t.warn } else { t.accent })))
                .child(
                    div().flex().flex_col().gap(px(3.)).flex_1().min_w(px(0.))
                        .child(div().flex().flex_row().items_center().gap(px(6.)).w_full()
                            .child(tag(t, &n.source, t.accent))
                            .when_some(sym_opt.clone(), |d, sym| d.child(chip_btn(t, eid(format!("fast-sym-{i}-{sym}")), format!("{} →", sym), false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.news.read.insert(key_read.clone());
                                this.open_stock(sym.clone(), cx);
                            }))))
                            .child(div().flex_1().min_w(px(0.)).text_size(t.fs(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(n.title.clone())))
                        .when(!summary_clean.is_empty(), |d| {
                            let sum = if summary_clean.chars().count() > 140 { format!("{}…", summary_clean.chars().take(140).collect::<String>()) } else { summary_clean.clone() };
                            d.child(div().w_full().text_size(t.fs(11.5)).line_height(px(17.)).text_color(rgb(t.muted)).child(sum))
                        }),
                )
                .child(chip_btn(t, eid(format!("fast-star-{i}")), if starred { "★" } else { "☆" }, starred).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_news_star(&key_star, cx))));
            let _ = &mut row;
            rows = rows.child(row);
        }
        if shown == 0 {
            rows = rows.child(empty_state(t, "当前筛选条件下暂无快讯，试试切换分类或取消收藏筛选"));
        }
        card(t)
            .child(section_header(t, "实时快讯", None).child(div().flex().flex_row().items_center().gap(px(6.)).child(tag(t, format!("{} 条", shown), t.accent))))
            .child(div().pb(px(6.)).child(filter))
            .child(rows)
    }

    fn news_announcements_panel(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        if self.news.announcements.is_empty() {
            return card(t).child(empty_state(t, "暂无公告"));
        }
        let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
        for (i, n) in self.news.announcements.iter().enumerate() {
            let sym = n.symbol.clone().unwrap_or_default();
            let clickable = sym.len() == 6;
            let mut row = div().id(eid(format!("ann-{}", n.title))).flex().flex_row().items_center().gap(px(8.)).px(px(8.)).py(px(7.)).rounded(px(7.))
                .when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                .child(tag(t, &n.source, t.warn))
                .when(!sym.is_empty(), |d| d.child(tag(t, &sym, t.accent)))
                .child(div().w(px(172.)).flex_none().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(announcement_time(n)))
                .child(div().flex_1().min_w(px(0.)).text_size(t.fs(12.)).text_color(rgb(t.text)).child(n.title.clone()));
            if clickable {
                let sym2 = sym.clone();
                row = row.cursor_pointer()
                    .hover(move |s| s.bg(rgb(t.surface2)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym2.clone(), cx)));
            }
            rows = rows.child(row);
        }
        card(t)
            .child(section_header(t, "全市场最新公告", None).child(div().flex().flex_row().items_center().gap(px(6.)).child(tag(t, "公告日口径", t.warn)).child(tag(t, format!("{} 条", self.news.announcements.len()), t.warn))))
            .child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).pb(px(4.)).child("日期为交易所公告日（盘后披露公告的公告日可能为次一交易日）；列表按源站最新发布时间排序，不修改原始公告日期。"))
            .child(rows)
    }

    fn news_reports_panel(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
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
        card(t).child(section_header(t, "券商研报", None).child(kind_bar)).child(table_header(t, &cols)).child(if self.news.reports.is_empty() { div().p(px(10.)).child(empty_state(t, "暂无研报")) } else { rows })
    }

    fn news_lhb_panel(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        if self.news.lhb.is_empty() {
            return card(t).child(empty_state(t, "暂无龙虎榜数据"));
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
                rows = rows.child(div().text_size(t.fs(10.)).text_color(rgb(t.accent)).px(px(8.)).pb(px(4.)).child("已选中：查看下方席位明细"));
            }
        }
        let table_card = card(t).child(section_header(t, "龙虎榜（同股多原因已合并）", None).child(tag(t, format!("{} 条 · 点击查看席位", self.news.lhb.len()), t.warn))).child(table_header(t, &cols)).child(rows);
        let mut out = div().flex().flex_col().gap(px(12.)).w_full();
        if let Some(sel) = self.news.lhb_selected.clone() {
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
                    seats_box = seats_box.child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(if side == "买入" { t.up } else { t.down })).pt(px(4.)).child(format!("{}前五营业部", side)));
                    for (i, s) in list.iter().enumerate() {
                        seats_box = seats_box.child(
                            div().flex().flex_row().items_center().gap(px(8.)).w_full().px(px(8.)).py(px(5.)).rounded(px(6.)).when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                                .child(tag(t, &s.side, if s.side == "买入" { t.up } else { t.down }))
                                .child(div().flex_1().min_w(px(0.)).text_size(t.fs(11.5)).text_color(rgb(t.text)).child(s.name.clone()))
                                .child(div().w(px(88.)).flex_none().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(format!("买 {}", money(s.buy))))
                                .child(div().w(px(88.)).flex_none().text_size(t.fs(11.)).text_color(rgb(t.muted)).child(format!("卖 {}", money(s.sell))))
                                .child(div().w(px(88.)).flex_none().text_size(t.fs(11.)).font_weight(FontWeight::MEDIUM).text_color(rgb(if s.net >= 0.0 { t.up } else { t.down })).child(format!("净 {}", money(s.net)))),
                        );
                    }
                }
            }
            let seat_card = card(t).child(div().flex().flex_row().items_center().justify_between().w_full()
                .child(section_header(t, &format!("席位明细 · {} {} · {}", sel.symbol, sel.name, sel.date), None))
                .child(btn(t, "lhb-open-stock", "查看个股 K 线", false, false).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx))))).child(seats_box);
            out = out.child(seat_card);
        }
        out.child(table_card)
    }

    fn news_sidebar(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let (themes, hot_stocks) = match &self.dash.data {
            Some(d) => {
                let mut th = d.themes.clone();
                th.sort_by(|a, b| b.heat.partial_cmp(&a.heat).unwrap_or(std::cmp::Ordering::Equal));
                (th.into_iter().take(5).collect::<Vec<_>>(), d.hot_amount.iter().take(6).cloned().collect::<Vec<_>>())
            }
            None => (Vec::new(), Vec::new()),
        };
        let mut theme_rows = div().flex().flex_col().gap(px(4.)).w_full();
        if themes.is_empty() {
            theme_rows = theme_rows.child(div().text_size(t.fs(11.)).text_color(rgb(t.faint)).child("板块数据加载中；刷新行情总览后显示。"));
        }
        for th in &themes {
            theme_rows = theme_rows.child(
                div().flex().flex_row().items_center().gap(px(6.)).px(px(7.)).py(px(5.)).rounded(px(6.)).bg(rgb(t.surface2))
                    .child(div().flex_1().min_w(px(0.)).text_size(t.fs(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(th.name.clone()))
                    .child(div().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(t.change_color(th.change_pct))).child(format!("{:+.2}%", th.change_pct)))
                    .child(div().w(px(34.)).text_size(t.fs(10.)).text_color(rgb(t.heat_color(th.heat))).child(format!("{:.0}", th.heat))),
            );
        }
        let mut hot_rows = div().flex().flex_col().gap(px(2.)).w_full();
        if hot_stocks.is_empty() {
            hot_rows = hot_rows.child(div().text_size(t.fs(11.)).text_color(rgb(t.faint)).child("成交额榜加载中…"));
        }
        for (i, s) in hot_stocks.iter().enumerate() {
            let sym = s.symbol.clone();
            hot_rows = hot_rows.child(
                div().id(eid(format!("news-hot-{i}-{sym}"))).flex().flex_row().items_center().gap(px(6.)).px(px(6.)).py(px(4.)).rounded(px(5.)).cursor_pointer()
                    .hover(move |st| st.bg(rgb(t.surface2)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx)))
                    .child(div().flex_1().min_w(px(0.)).text_size(t.fs(11.5)).text_color(rgb(t.text)).child(format!("{} {}", s.symbol, s.name)))
                    .child(div().font_family("JetBrains Mono").text_size(t.fs(10.5)).text_color(rgb(t.change_color(s.change_pct))).child(format!("{:+.2}%", s.change_pct))),
            );
        }
        let mut lhb_rows = div().flex().flex_col().gap(px(2.)).w_full();
        if self.news.lhb.is_empty() {
            lhb_rows = lhb_rows.child(div().text_size(t.fs(11.)).text_color(rgb(t.faint)).child("暂无龙虎榜"));
        }
        for (i, l) in self.news.lhb.iter().take(5).enumerate() {
            let sym = l.symbol.clone();
            lhb_rows = lhb_rows.child(
                div().id(eid(format!("news-lhb-{i}-{sym}"))).flex().flex_row().items_center().gap(px(6.)).px(px(6.)).py(px(4.)).rounded(px(5.)).cursor_pointer()
                    .hover(move |st| st.bg(rgb(t.surface2)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx)))
                    .child(div().flex_1().min_w(px(0.)).text_size(t.fs(11.5)).text_color(rgb(t.text)).child(format!("{} {}", l.symbol, l.name)))
                    .child(div().font_family("JetBrains Mono").text_size(t.fs(10.5)).text_color(rgb(if l.net_buy >= 0.0 { t.up } else { t.down })).child(money(l.net_buy))),
            );
        }
        div().flex().flex_col().gap(px(10.)).w_full()
            .child(card(t).child(section_header(t, "板块热力 Top5", None).child(tag(t, "热度", t.warn))).child(theme_rows))
            .child(card(t).child(section_header(t, "热议个股", None).child(tag(t, "成交额", t.accent))).child(hot_rows))
            .child(card(t).child(section_header(t, "龙虎榜速览", None).child(tag(t, format!("{} 条", self.news.lhb.len()), t.muted))).child(lhb_rows))
    }
}
