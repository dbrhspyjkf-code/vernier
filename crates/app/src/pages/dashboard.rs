//! 行情总览：指数、市场宽度、自选、情绪、涨停梯队、涨跌/成交额榜、板块资金、龙虎榜、快讯。

use crate::state::AtwApp;
use crate::state::*;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use atw_core::domain::StockSnapshot;
use atw_core::util::{money, pct};

impl AtwApp {
    pub fn page_dashboard(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(14.)).w_full();
        let refresh = div()
            .flex()
            .flex_row()
            .gap(px(6.))
            .flex_wrap()
            .child(btn(t, "dash-screen", "智能选股", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Screen, cx))))
            .child(btn(t, "dash-ai", "AI 问财", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Ai, cx))))
            .child(btn(t, "dash-review", "短线复盘", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Review, cx))))
            .child(btn(t, "dash-refresh", if self.dash.loading { "加载中…" } else { "刷新" }, true, self.dash.loading).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.refresh_dashboard(cx))));
        root = root.child(page_title(t, "行情总览", "", Some(refresh)));

        // 首次启动引导：历史库为空时明确告知需要同步，而不是让用户面对空图表。
        let hist = self.history_status.clone();
        if (hist.daily_bars == 0 || (hist.running && hist.done < 30)) && !self.settings.onboarding_done {
            let mut onboard = div().flex().flex_col().gap(px(8.)).w_full().p(px(14.)).rounded(px(12.))
                .bg(rgb(t.surface)).border_1().border_color(rgb(t.accent)).overflow_hidden();
            onboard = onboard
                .child(div().flex().flex_row().items_center().gap(px(8.))
                    .child(div().flex().items_center().justify_center().w(px(26.)).h(px(26.)).rounded(px(8.)).bg(rgb(t.accent_soft)).text_color(rgb(t.accent_text)).text_size(px(13.)).child("1"))
                    .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("首次使用：先同步全市场历史数据")))
                .child(div().text_size(px(11.5)).line_height(px(18.)).text_color(rgb(t.muted))
                    .child("K 线、智能选股、回测与因子计算都读取本地 SQLite 历史库（约 5,500 只 A 股、最近一年日线，首次同步约 2–5 分钟，可在后台执行）。同步完成后本提示自动消失。"))
                .child(div().flex().flex_row().gap(px(6.)).flex_wrap()
                    .child(btn(t, "dash-onboard-sync", "开始同步历史数据", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sync_history_now(cx))))
                    .child(btn(t, "dash-onboard-skip", "先看实时行情", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.settings.onboarding_done = true;
                        this.store.save_settings(&this.settings);
                        cx.notify();
                    }))));
            root = root.child(onboard);
        }

        // 历史库数据新鲜度：与实时行情日期分开标注，避免误以为回测/选股用了当日数据。
        let latest = hist.latest.clone();
        let lag_days = chrono::NaiveDate::parse_from_str(&latest, "%Y-%m-%d")
            .ok()
            .map(|d| (chrono::Local::now().date_naive() - d).num_days())
            .unwrap_or(-1);
        let fresh_color = if hist.running { t.accent } else if hist.daily_bars == 0 { t.warn } else if lag_days > 2 { t.warn } else { t.good };
        let fresh_text = if hist.running {
            let total = hist.total.max(hist.done).max(1);
            format!("正在同步全市场历史日K {}/{}（{:.0}%）", hist.done, total, hist.done as f64 / total as f64 * 100.0)
        } else if hist.daily_bars == 0 {
            "历史库尚未同步：选股/回测/因子需要本地历史数据".to_string()
        } else if lag_days > 2 {
            format!("历史库最新 {}（落后 {} 天）· {} 只 · {} 条日K", latest, lag_days, hist.stock_count, hist.daily_bars)
        } else {
            format!("历史库最新 {} · {} 只股票 · {} 条日K · {:.0} MB", latest, hist.stock_count, hist.daily_bars, hist.size_bytes as f64 / 1_048_576.0)
        };
        root = root.child(
            div().flex().flex_row().items_center().justify_between().gap(px(8.)).w_full().px(px(11.)).py(px(7.)).rounded(px(9.))
                .bg(rgb(t.surface)).border_1().border_color(rgb(t.border_soft))
                .child(div().flex().flex_row().items_center().gap(px(7.)).min_w(px(0.))
                    .child(div().w(px(6.)).h(px(6.)).flex_none().rounded(px(99.)).bg(rgb(fresh_color)))
                    .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child(fresh_text)))
                .child(btn(t, "dash-fresh-sync", if hist.running { "同步中…" } else { "同步 / 更新" }, false, hist.running)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sync_history_now(cx)))),
        );
        if let Some(e) = &self.dash.error {
            root = root.child(banner(t, &format!("加载失败：{e}"), t.up));
        }
        let Some(data) = self.dash.data.clone() else {
            root = root.child(card(t).child(empty_state(t, if self.dash.loading { "加载中…" } else { "暂无行情数据" })));
            return root;
        };
        if !data.errors.is_empty() {
            root = root.child(banner(t, &format!("部分数据未加载：{}", data.errors.join("；")), t.warn));
        }

        // 指数卡片
        let mut idx_row = div().flex().flex_row().gap(px(10.)).flex_wrap().w_full();
        for q in &data.indices {
            let color = t.change_color(q.change_pct);
            let idx_sym = q.symbol.clone();
            idx_row = idx_row.child(
                div()
                    .id(eid(format!("idx-{}", q.symbol)))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(136.))
                    .rounded(px(12.))
                    .bg(rgb(t.surface))
                    .border_1()
                    .border_color(rgb(t.border_soft))
                    .overflow_hidden()
                    .cursor_pointer()
                    .hover(move |s| s.border_color(rgb(t.accent)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_index(idx_sym.clone(), cx)))
                    .child(div().h(px(2.5)).w_full().bg(rgb(color)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .p(px(11.))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .justify_between()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child(q.name.clone()))
                                    .child(tag(t, pct(q.change_pct), color)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_baseline()
                                    .gap(px(6.))
                                    .child(div().text_size(px(20.)).font_weight(FontWeight::BOLD).text_color(rgb(color)).child(format!("{:.2}", q.price)))
                                    .child(div().text_size(px(10.5)).text_color(rgb(color)).child(format!("{:+.2}", q.change))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(div().text_size(px(10.)).text_color(rgb(t.faint)).child(format!("成交 {}", money(q.amount))))
                                    .child(div().w(px(2.)).h(px(2.)).rounded(px(99.)).bg(rgb(t.faint)))
                                    .child(div().text_size(px(10.)).text_color(rgb(t.faint)).child(q.updated_at.chars().skip(11).collect::<String>())),
                            ),
                    ),
            );
        }
        if !data.indices.is_empty() {
            root = root.child(idx_row);
        }

        // 市场宽度
        let total = (data.up_count + data.down_count + data.flat_count).max(1) as f32;
        let up_w = (data.up_count as f32 / total).max(0.004);
        let flat_w = (data.flat_count as f32 / total).max(0.002);
        let breadth = card(t)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .flex_wrap()
                    .w_full()
                    .gap(px(2.))
                    .child(metric(t, "上涨家数", data.up_count.to_string(), None, Some(t.up)))
                    .child(metric(t, "下跌家数", data.down_count.to_string(), None, Some(t.down)))
                    .child(metric(t, "平盘", data.flat_count.to_string(), None, Some(t.muted)))
                    .child(metric(t, "全市场成交额", money(data.total_amount), Some(format!("{} 只活跃 A 股", data.up_count + data.down_count + data.flat_count)), None))
                    .child(metric(t, "涨停 / 炸板 / 跌停", format!("{} / {} / {}", data.pools.limit_up.len(), data.pools.broken.len(), data.pools.limit_down.len()), Some(format!("昨日涨停 {} 只", data.pools.yesterday_limit_up.len())), Some(t.up)))
                    .child(metric(t, "更新时间", data.updated_at.clone(), None, None)),
            )
            .child(
                div()
                    .w_full()
                    .h(px(5.))
                    .rounded(px(99.))
                    .overflow_hidden()
                    .flex()
                    .flex_row()
                    .child(div().h_full().w(gpui::relative(up_w)).bg(rgb(t.up)))
                    .child(div().h_full().w(gpui::relative(flat_w)).bg(rgb(t.faint)))
                    .child(div().h_full().flex_1().bg(rgb(t.down))),
            );
        root = root.child(breadth);

        // 自选 + 情绪
        let cols = [("代码", 62.0, false), ("名称", 0.0, true), ("最新价", 68.0, false), ("涨跌幅", 62.0, false), ("成交额", 74.0, false), ("换手%", 48.0, false), ("PE", 42.0, false)];
        let mut watch_rows = div().flex().flex_col().gap(px(1.)).w_full();
        if data.watch_quotes.is_empty() {
            watch_rows = watch_rows.child(empty_state(t, "暂无自选股"));
        }
        for (i, q) in data.watch_quotes.iter().enumerate() {
            let sym = q.symbol.clone();
            let cells = vec![
                Cell::w(&q.symbol, 62.).color(t.muted),
                Cell::flex(&q.name).bold(),
                Cell::w(format!("{:.2}", q.price), 68.).color(t.change_color(q.change_pct)).bold(),
                Cell::w(pct(q.change_pct), 62.).color(t.change_color(q.change_pct)),
                Cell::w(money(q.amount), 74.),
                Cell::w(format!("{:.2}", q.turnover), 48.),
                Cell::w(if q.pe > 0.0 { format!("{:.1}", q.pe) } else { "--".into() }, 42.),
            ];
            watch_rows = watch_rows.child(
                table_row_clickable(t, eid(format!("watch-{i}")), &cells, i % 2 == 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx))),
            );
        }
        let watch_card = card(t)
            .flex_1()
            .min_w(px(430.))
            .child(section_header(t, "自选股", None).child(tag(t, format!("{} 只", data.watch_quotes.len()), t.accent)))
            .child(table_header(t, &cols))
            .child(watch_rows);

        let emo = &data.emotion;
        let (emo_color, _) = score_color(t, emo.score);
        let mut emotion_card = card(t)
            .w(px(310.))
            .child(section_header(t, "市场情绪", None).child(tag(t, format!("{} 分", emo.score as i32), emo_color)))
            .child(score_gauge(t, emo.score, &emo.phase, &format!("涨停 {} · 炸板 {} · 跌停 {}", emo.limit_up, emo.broken, emo.limit_down)))
            .child(div().text_size(px(10.)).text_color(rgb(t.faint)).child("口径：35% 热度 + 40% 赚钱效应 + 25% 结构 − 25% 跌停压力（0–100）"))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(2.))
                    .flex_wrap()
                    .w_full()
                    .child(metric(t, "昨日涨停溢价", format!("{:+.2}%", emo.yesterday_premium), None, Some(t.change_color(emo.yesterday_premium))))
                    .child(metric(t, "晋级率", format!("{:.1}%", emo.promotion_rate), None, None))
                    .child(metric(t, "炸板率", format!("{:.1}%", emo.broken_rate), None, None))
                    .child(metric(t, "最高连板", format!("{}板", emo.max_streak), None, Some(t.up))),
            );
        let mut ladder_box = div().flex().flex_col().gap(px(1.)).w_full();
        let mut sorted_lu = data.pools.limit_up.clone();
        sorted_lu.sort_by(|a, b| b.streak.cmp(&a.streak).then(b.seal_amount.partial_cmp(&a.seal_amount).unwrap_or(std::cmp::Ordering::Equal)));
        if sorted_lu.is_empty() {
            ladder_box = ladder_box.child(empty_state(t, "当前日期涨停池为空"));
        }
        for s in sorted_lu.iter().take(6) {
            let sym = s.symbol.clone();
            ladder_box = ladder_box.child(
                div()
                    .id(eid(format!("dash-lu-{}", s.symbol)))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(7.))
                    .px(px(5.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(move |st| st.bg(rgb(t.surface2)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx)))
                    .child(tag(t, format!("{}板", s.streak), if s.streak >= 3 { t.up } else { t.warn }))
                    .child(div().flex_1().text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).whitespace_nowrap().child(format!("{} {}", s.symbol, s.name)))
                    .child(div().text_size(px(10.)).text_color(rgb(t.muted)).whitespace_nowrap().child(if s.reason.is_empty() { s.industry.clone() } else { s.reason.chars().take(10).collect::<String>() })),
            );
        }
        emotion_card = emotion_card
            .child(divider(t))
            .child(div().flex().flex_row().items_center().gap(px(6.)).child(div().w(px(3.)).h(px(10.)).rounded(px(99.)).bg(rgb(t.up))).child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("涨停梯队")))
            .child(ladder_box);

        root = root.child(div().flex().flex_row().flex_wrap().gap(px(14.)).w_full().child(watch_card).child(emotion_card));

        // 涨幅 / 跌幅 / 成交额
        let movers_cols = [("名称", 0.0, true), ("最新价", 56.0, false), ("涨跌幅", 58.0, false), ("成交额", 66.0, false)];
        let mover_table = |items: &[StockSnapshot], title: &'static str, prefix: &'static str, cx: &mut Context<Self>| -> Div {
            let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
            if items.is_empty() {
                rows = rows.child(empty_state(t, "暂无数据"));
            }
            for (i, s) in items.iter().enumerate() {
                let snap = s.clone();
                let cells = vec![
                    Cell::flex(format!("{} {}", s.symbol, s.name)).bold(),
                    Cell::w(format!("{:.2}", s.price), 56.).color(t.change_color(s.change_pct)),
                    Cell::w(pct(s.change_pct), 58.).color(t.change_color(s.change_pct)),
                    Cell::w(money(s.amount), 66.),
                ];
                rows = rows.child(
                    table_row_clickable(t, eid(format!("{prefix}-{i}")), &cells, i % 2 == 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(snap.symbol.clone(), cx))),
                );
            }
            card(t).flex_1().min_w(px(270.)).child(section_header(t, title, None)).child(table_header(t, &movers_cols)).child(rows)
        };
        let up_items: Vec<StockSnapshot> = data.movers_up.iter().take(8).cloned().collect();
        let down_items: Vec<StockSnapshot> = data.movers_down.iter().take(8).cloned().collect();
        let hot_items: Vec<StockSnapshot> = data.hot_amount.iter().take(8).cloned().collect();
        root = root.child(
            div().flex().flex_row().flex_wrap().gap(px(14.)).items_start().w_full()
                .child(mover_table(&up_items, "涨幅榜", "up", cx))
                .child(mover_table(&down_items, "跌幅榜", "down", cx))
                .child(mover_table(&hot_items, "成交额榜", "hot", cx)),
        );

        // 板块 / 龙虎榜 / 快讯
        let mut theme_rows = div().flex().flex_col().gap(px(5.)).w_full();
        for th in data.themes.iter().take(10) {
            theme_rows = theme_rows.child(bar_row(t, &th.name, &format!("{} {}", pct(th.change_pct), th.stage), th.heat, t.change_color(th.change_pct)));
        }
        if data.themes.is_empty() {
            theme_rows = theme_rows.child(empty_state(t, "板块数据暂不可用"));
        }
        let mut flows: Vec<_> = data.boards.iter().filter(|b| b.kind == "industry").cloned().collect();
        flows.sort_by(|a, b| b.main_net.partial_cmp(&a.main_net).unwrap_or(std::cmp::Ordering::Equal));
        let mut flow_rows = div().flex().flex_col().gap(px(5.)).w_full();
        for b in flows.iter().take(5) {
            flow_rows = flow_rows.child(bar_row(t, &format!("{} · {}", b.name, b.leader), &format!("{} {:+.2}%", money(b.main_net), b.change_pct), b.main_net.abs().min(40e8) / 40e8 * 100.0, if b.main_net >= 0.0 { t.up } else { t.down }));
        }
        let mut outflow: Vec<_> = flows.clone();
        outflow.sort_by(|a, b| a.main_net.partial_cmp(&b.main_net).unwrap_or(std::cmp::Ordering::Equal));
        for b in outflow.iter().take(3) {
            flow_rows = flow_rows.child(bar_row(t, &format!("{} · {}", b.name, b.leader), &format!("{} {:+.2}%", money(b.main_net), b.change_pct), b.main_net.abs().min(40e8) / 40e8 * 100.0, t.down));
        }
        let theme_card = card(t)
            .flex_1()
            .min_w(px(340.))
            .child(section_header(t, "热门板块", None))
            .child(theme_rows)
            .child(divider(t))
            .child(div().text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.muted)).child("主力净流入 / 流出"))
            .child(flow_rows);

        let lhb_cols = [("日期", 64.0, false), ("股票", 0.0, true), ("净买入", 72.0, false), ("上榜原因", 112.0, false)];
        let mut lhb_rows = div().flex().flex_col().gap(px(1.)).w_full();
        for (i, l) in data.lhb.iter().take(8).enumerate() {
            let cells = vec![
                Cell::w(l.date.get(5..).unwrap_or(&l.date), 64.).color(t.muted),
                Cell::flex(format!("{} {}", l.symbol, l.name)).bold(),
                Cell::w(money(l.net_buy), 72.).color(if l.net_buy >= 0.0 { t.up } else { t.down }),
                Cell::w(l.reason.chars().take(10).collect::<String>(), 112.).color(t.muted),
            ];
            lhb_rows = lhb_rows.child(table_row(t, &cells, i % 2 == 1));
        }
        if data.lhb.is_empty() {
            lhb_rows = lhb_rows.child(empty_state(t, "龙虎榜暂无数据"));
        }
        let lhb_card = card(t)
            .flex_1()
            .min_w(px(340.))
            .child(section_header(t, "龙虎榜", None))
            .child(table_header(t, &lhb_cols))
            .child(lhb_rows);

        let mut news_rows = div().flex().flex_col().gap(px(8.)).w_full();
        for n in data.news.iter().take(9) {
            news_rows = news_rows.child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(7.))
                    .w_full()
                    .child(div().mt(px(5.)).w(px(4.)).h(px(4.)).flex_none().rounded(px(99.)).bg(rgb(t.accent)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(div().text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(n.title.clone()))
                            .child(div().text_size(px(10.)).text_color(rgb(t.faint)).child(format!("{} · {}", n.source, n.time))),
                    ),
            );
        }
        if data.news.is_empty() {
            news_rows = news_rows.child(empty_state(t, "暂无快讯"));
        }
        let news_card = card(t)
            .flex_1()
            .min_w(px(340.))
            .child(section_header(t, "7x24 快讯", None))
            .child(news_rows);

        root = root.child(div().flex().flex_row().flex_wrap().gap(px(14.)).items_start().w_full().child(theme_card).child(lhb_card).child(news_card));
        root
    }
}
