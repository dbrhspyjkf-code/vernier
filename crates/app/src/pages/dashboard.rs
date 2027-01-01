//! 行情总览：对齐 Vernier UI 原型（浅色终端）
//! 结构：概览标题 / 8 大指数（4×2）/ 自选股 + 情绪仪表 / 涨停梯队 + 板块 + 快讯 / 热力图 + 资金流向 / 异动榜。

use crate::icons::{icon, Icon};
use crate::theme::Theme;
use crate::state::VernierApp;
use crate::state::*;
use crate::widgets::*;
use vernier_core::domain::{LimitUpStock, Quote, StockSnapshot};
use vernier_core::util::{money, pct};
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};

fn quote_key(q: &Quote, col: usize) -> f64 {
    match col {
        1 => q.price,
        2 => q.change_pct,
        3 => q.change,
        4 => q.volume,
        5 => q.turnover,
        6 => q.pe,
        _ => 0.0,
    }
}

fn index_card(t: Theme, q: &Quote, spark: Vec<f64>, _idx: usize, cx: &mut Context<VernierApp>) -> impl IntoElement {
    let color = t.change_color(q.change_pct);
    let sym = q.symbol.clone();
    let mut pill_bg = rgb(color);
    pill_bg.a = 0.10;
    div()
        .id(eid(format!("idx-{}", q.symbol)))
        .relative()
        .flex()
        .flex_col()
        .gap(px(3.))
        .flex_1()
        .min_w(px(170.))
        .h(px(105.))
        .p(px(12.))
        .rounded(px(10.))
        .bg(rgb(t.surface))
        .border_1()
        .border_color(rgb(t.border))
        .overflow_hidden()
        .cursor_pointer()
        .hover(move |s| s.border_color(rgb(t.accent)).bg(rgb(t.surface2)))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_index(sym.clone(), cx)))
        .child(
            div().flex().flex_row().items_center().justify_between().gap(px(4.))
                .child(div().flex().flex_row().items_baseline().gap(px(6.)).min_w(px(0.))
                    .child(div().text_size(t.fs(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.muted)).child(q.name.clone()))
                    .child(div().font_family("JetBrains Mono").text_size(t.fs(10.)).text_color(rgb(t.faint)).child(q.symbol.clone())))
                .child(div().px(px(6.)).py(px(1.5)).rounded(px(5.)).bg(pill_bg).font_family("JetBrains Mono").text_size(t.fs(10.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(pct(q.change_pct))),
        )
        .child(div().font_family("JetBrains Mono").text_size(t.fs(22.)).font_weight(FontWeight::BOLD).text_color(rgb(t.text)).child(format!("{:.2}", q.price)))
        .child(
            div().flex().flex_row().items_center().gap(px(8.)).w_full().pr(px(78.))
                .child(div().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(color)).child(format!("{:+.2}", q.change)))
                .child(div().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(color)).child(pct(q.change_pct)))
                .child(div().text_size(t.fs(10.)).text_color(rgb(t.faint)).whitespace_nowrap().child(format!("额 {}", money(q.amount)))),
        )
        .child(div().absolute().right(px(8.)).bottom(px(8.)).w(px(78.)).h(px(30.)).child(sparkline(t, spark, color, 30.)).opacity(0.85))
}

fn sentiment_row(t: Theme, label: &str, value: String, pct: f64, color: u32) -> Div {
    div().flex().flex_row().items_center().gap(px(10.)).w_full()
        .child(div().w(px(82.)).flex_none().text_size(t.fs(11.5)).text_color(rgb(t.muted)).child(label.to_string()))
        .child(div().flex_1().min_w(px(30.)).child(progress(t, pct.clamp(0.0, 100.0), color)))
        .child(div().w(px(78.)).flex_none().flex().justify_end().font_family("JetBrains Mono").text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(value))
}

impl VernierApp {
    pub fn page_dashboard(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(12.)).w_full().min_w(px(0.));

        // 首次启动引导（只在历史库为空且未完成引导时出现）
        let hist = self.history_status.clone();
        if hist.running {
            let total = hist.total.max(hist.done).max(1);
            let pct_val = (hist.done as f64 / total as f64 * 100.0).clamp(0.0, 100.0);
            root = root.child(
                div().flex().flex_col().gap(px(6.)).w_full().px(px(14.)).py(px(9.)).rounded(px(10.)).bg(rgb(t.surface)).border_1().border_color(rgb(t.border))
                    .child(
                        div().flex().flex_row().items_center().justify_between().gap(px(8.)).w_full()
                            .child(div().flex().flex_row().items_center().gap(px(7.))
                                .child(icon(t, Icon::Database, 14.0, t.accent))
                                .child(div().text_size(t.fs(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(format!("正在同步全市场历史日K  {}/{} 只", hist.done, total))))
                            .child(div().font_family("JetBrains Mono").text_size(t.fs(12.)).text_color(rgb(t.accent_text)).child(format!("{:.0}%", pct_val))),
                    )
                    .child(progress(t, pct_val, t.accent)),
            );
        }
        if (hist.daily_bars == 0 || (hist.running && hist.done < 30)) && !self.settings.onboarding_done {
            root = root.child(
                div().flex().flex_col().gap(px(8.)).w_full().p(px(14.)).rounded(px(10.)).bg(rgb(t.surface)).border_1().border_color(rgb(t.accent))
                    .child(div().text_size(t.fs(13.5)).font_weight(FontWeight::BOLD).text_color(rgb(t.text)).child("首次使用：同步全市场历史数据"))
                    .child(div().text_size(t.fs(11.5)).text_color(rgb(t.muted)).child("K 线、选股、回测读取本地 SQLite 历史库（约 5,500 只 A 股、最近一年日线，首次同步约 2–5 分钟）。"))
                    .child(div().flex().flex_row().gap(px(6.)).flex_wrap()
                        .child(btn_icon(t, "dash-onboard-sync", Icon::Download, "开始同步历史数据", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sync_history_now(cx))))
                        .child(btn(t, "dash-onboard-skip", "先看实时行情", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.settings.onboarding_done = true;
                            this.store.save_settings(&this.settings);
                            cx.notify();
                        })))),
            );
        }
        if let Some(e) = &self.dash.error {
            root = root.child(banner(t, &format!("加载失败：{e}"), t.up));
        }
        let Some(data) = self.dash.data.clone() else {
            root = root.child(card(t).child(skeleton_lines(t, 6)));
            return root;
        };
        if !data.errors.is_empty() {
            root = root.child(banner(t, &format!("部分数据未加载：{}", data.errors.join("；")), t.warn));
        }

        let update_time = data.updated_at.split(' ').nth(1).unwrap_or(&data.updated_at).to_string();
        let breadth = format!(
            "两市成交 {} · 上涨 {} / 下跌 {} / 平盘 {}",
            money(data.total_amount), data.up_count, data.down_count, data.flat_count
        );
        root = root.child(
            div().flex().flex_row().items_baseline().justify_between().gap(px(12.)).flex_wrap().w_full()
                .child(div().flex().flex_row().items_baseline().gap(px(12.)).flex_wrap()
                    .child(div().text_size(t.fs(20.)).font_weight(FontWeight::BOLD).text_color(rgb(t.text)).child("行情总览"))
                    .child(div().text_size(t.fs(12.5)).text_color(rgb(t.muted)).child(breadth)))
                .child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(format!("更新 {}", update_time))),
        );

        // 8 大指数：4 列 × 2 行
        if !data.indices.is_empty() {
            let mut base = 0usize;
            for chunk in data.indices.chunks(4) {
                let mut row = div().flex().flex_row().gap(px(12.)).w_full().min_w(px(0.));
                for (j, q) in chunk.iter().enumerate() {
                    let idx = base + j;
                    let spark = data.index_sparks.get(idx).cloned().unwrap_or_default();
                    row = row.child(index_card(t, q, spark, idx, cx));
                }
                for _ in chunk.len()..4 {
                    row = row.child(div().flex_1().min_w(px(0.)));
                }
                root = root.child(row);
                base += chunk.len();
            }
        }

        // 自选股 + 市场情绪
        let mut quotes = data.watch_quotes.clone();
        if let Some((col, asc)) = self.dash.watch_sort {
            quotes.sort_by(|a, b| {
                let ord = quote_key(a, col).partial_cmp(&quote_key(b, col)).unwrap_or(std::cmp::Ordering::Equal);
                if asc { ord } else { ord.reverse() }
            });
        }
        let watch_pos: Vec<String> = self.settings.watchlist.clone();
        let total_w = watch_pos.len();
        let core_n = (total_w + 2) / 3;
        let watch_n = (total_w + 1) / 3;
        let short_n = total_w.saturating_sub(core_n + watch_n);
        let group_syms: Vec<String> = match self.dash.watch_group {
            1 => watch_pos.iter().take(core_n).cloned().collect(),
            2 => watch_pos.iter().skip(core_n).take(watch_n).cloned().collect(),
            3 => watch_pos.iter().skip(core_n + watch_n).take(short_n).cloned().collect(),
            _ => watch_pos.clone(),
        };
        if self.dash.watch_group != 0 {
            quotes.retain(|q| group_syms.iter().any(|s| s == &q.symbol));
        }
        let group_chip = |label: String, g: u8, active: bool, cx: &mut Context<Self>| -> gpui::Stateful<Div> {
            chip_btn(t, eid(format!("watch-group-{g}")), label, active).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dash.watch_group = g;
                cx.notify();
            }))
        };
        let group_tabs = div().flex().flex_row().items_center().gap(px(4.)).flex_wrap()
            .child(group_chip(format!("全部 {}", total_w), 0, self.dash.watch_group == 0, cx))
            .child(group_chip(format!("核心持仓 {}", core_n), 1, self.dash.watch_group == 1, cx))
            .child(group_chip(format!("观察 {}", watch_n), 2, self.dash.watch_group == 2, cx))
            .child(group_chip(format!("短线 {}", short_n), 3, self.dash.watch_group == 3, cx));

        let sort_cols: [(&str, f32, bool); 8] = [
            ("名称 / 代码", 0.0, true),
            ("现价", 58.0, false),
            ("涨跌幅", 62.0, false),
            ("涨跌额", 56.0, false),
            ("成交量", 70.0, false),
            ("换手%", 46.0, false),
            ("市盈率", 46.0, false),
            ("分时", 52.0, false),
        ];
        let mut head = div().flex().flex_row().items_center().gap(px(4.)).w_full().px(px(4.)).py(px(6.)).rounded(px(6.)).bg(rgb(t.surface2));
        for (ci, (name, w, flex)) in sort_cols.iter().enumerate() {
            let active = self.dash.watch_sort.map(|(c, _)| c == ci).unwrap_or(false);
            let arrow = self.dash.watch_sort.map(|(c, asc)| if c == ci { if asc { " ▲" } else { " ▼" } } else { "" }).unwrap_or("");
            let label = format!("{}{}", name, arrow);
            let clickable = !*flex && ci != 7;
            let mut cell = div().id(eid(format!("watch-sort-{ci}"))).flex().items_center().justify_end().text_size(t.fs(10.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(if active { t.accent_text } else { t.muted })).whitespace_nowrap().child(label);
            cell = if *flex { cell.flex_1().min_w(px(0.)).justify_start() } else { cell.w(px(*w)).flex_none() };
            if clickable {
                cell = cell.cursor_pointer().hover(move |s| s.text_color(rgb(t.text))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.dash.watch_sort = Some(match this.dash.watch_sort {
                        Some((c, asc)) if c == ci => (ci, !asc),
                        _ => (ci, matches!(ci, 2 | 5)),
                    });
                    cx.notify();
                }));
            }
            head = head.child(cell);
        }
        let mut watch_rows = div().flex().flex_col().gap(px(1.)).w_full();
        if quotes.is_empty() {
            watch_rows = watch_rows.child(
                empty_state(t, "暂无自选股").child(btn_icon(t, "watch-empty-search", Icon::Search, "搜索添加", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Stock, cx)))),
            );
        }
        for (i, q) in quotes.iter().enumerate() {
            let sym = q.symbol.clone();
            let color = t.change_color(q.change_pct);
            let spark = data.watch_sparks.get(&q.symbol).cloned().unwrap_or_default();
            let row = div()
                .id(eid(format!("watch-{}", q.symbol)))
                .flex().flex_row().items_center().gap(px(4.)).w_full().px(px(4.)).py(px(6.5)).rounded(px(6.))
                .when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                .cursor_pointer().hover(move |s| s.bg(rgb(t.surface2)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx)))
                .child(div().flex_1().min_w(px(0.)).flex().flex_row().items_baseline().gap(px(6.)).overflow_hidden()
                    .child(div().text_size(t.fs(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).whitespace_nowrap().child(q.name.clone()))
                    .child(div().font_family("JetBrains Mono").text_size(t.fs(10.)).text_color(rgb(t.faint)).child(q.symbol.clone())))
                .child(div().w(px(58.)).flex_none().flex().justify_end().font_family("JetBrains Mono").text_size(t.fs(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(format!("{:.2}", q.price)))
                .child(div().w(px(62.)).flex_none().flex().justify_end().child(tag(t, pct(q.change_pct), color)))
                .child(div().w(px(56.)).flex_none().flex().justify_end().font_family("JetBrains Mono").text_size(t.fs(11.5)).text_color(rgb(color)).child(format!("{:+.2}", q.change)))
                .child(div().w(px(70.)).flex_none().flex().justify_end().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(t.muted)).child(money(q.volume)))
                .child(div().w(px(46.)).flex_none().flex().justify_end().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(t.muted)).child(format!("{:.2}", q.turnover)))
                .child(div().w(px(46.)).flex_none().flex().justify_end().font_family("JetBrains Mono").text_size(t.fs(11.)).text_color(rgb(t.muted)).child(if q.pe > 0.0 { format!("{:.1}", q.pe) } else { "--".into() }))
                .child(div().w(px(52.)).flex_none().h(px(22.)).child(sparkline(t, spark, color, 22.)));
            watch_rows = watch_rows.child(row);
        }
        let avg_chg = if quotes.is_empty() { 0.0 } else { quotes.iter().map(|q| q.change_pct).sum::<f64>() / quotes.len() as f64 };
        let up_n = quotes.iter().filter(|q| q.change_pct > 0.0).count();
        let down_n = quotes.iter().filter(|q| q.change_pct < 0.0).count();
        let strongest = quotes.iter().max_by(|a, b| a.change_pct.partial_cmp(&b.change_pct).unwrap_or(std::cmp::Ordering::Equal));
        let weak = quotes.iter().min_by(|a, b| a.change_pct.partial_cmp(&b.change_pct).unwrap_or(std::cmp::Ordering::Equal));
        let watch_summary = div().flex().flex_row().gap(px(2.)).w_full().pt(px(2.))
            .child(metric(t, "平均涨跌", format!("{:+.2}%", avg_chg), None, Some(t.change_color(avg_chg))))
            .child(metric(t, "上涨 / 下跌", format!("{} / {}", up_n, down_n), Some(format!("平盘 {}", quotes.len().saturating_sub(up_n + down_n))), None))
            .child(metric(t, "最强", strongest.map(|q| format!("{} {:+.2}%", q.name, q.change_pct)).unwrap_or_else(|| "--".into()), None, strongest.map(|q| t.change_color(q.change_pct))))
            .child(metric(t, "最弱", weak.map(|q| format!("{} {:+.2}%", q.name, q.change_pct)).unwrap_or_else(|| "--".into()), None, weak.map(|q| t.change_color(q.change_pct))));
        let watch_card = card(t)
            .flex_1()
            .min_w(px(440.))
            .child(
                section_header(t, "自选股", Some(&format!("{} · {} 只 · 点击进入个股", match self.dash.watch_group { 1 => "核心持仓", 2 => "观察", 3 => "短线", _ => "全部" }, quotes.len())))
                    .child(div().flex().flex_row().items_center().gap(px(4.)).flex_wrap().justify_end()
                        .child(group_tabs)
                        .child(btn_icon(t, "watch-add", Icon::Plus, "添加", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Stock, cx))))),
            )
            .child(head)
            .child(watch_rows)
            .when(!quotes.is_empty(), |d| d.child(divider(t)).child(watch_summary));

        let emo = &data.emotion;
        let (emo_color, emo_label) = score_color(t, emo.score);
        let total_b = (data.up_count + data.down_count + data.flat_count).max(1) as f32;
        let up_w = (data.up_count as f32 / total_b).max(0.004);
        let flat_w = (data.flat_count as f32 / total_b).max(0.002);
        let up_w = up_w.min(0.99);
        let limit_base = (emo.limit_up + emo.limit_down).max(1) as f32;
        let limit_pct = emo.limit_up as f64 / limit_base as f64 * 100.0;
        let emo_card = card(t)
            .w(gpui::relative(0.37))
            .min_w(px(310.))
            .child(section_header(t, "市场情绪", Some("综合 6 项指标")).child(tag(t, format!("{:.0} 分 · {}", emo.score, emo_label), emo_color)))
            .child(div().flex().justify_center().w_full().child(arc_gauge(t, emo.score, 260.0, 142.0)))
            .child(
                div().flex().flex_col().gap(px(5.)).w_full()
                    .child(div().w_full().h(px(8.)).rounded(px(99.)).overflow_hidden().flex().flex_row().bg(rgb(t.surface3))
                        .child(div().h_full().w(gpui::relative(up_w)).bg(rgb(t.up)))
                        .child(div().h_full().w(gpui::relative(flat_w)).bg(rgb(t.faint)))
                        .child(div().h_full().flex_1().bg(rgb(t.down))))
                    .child(div().flex().flex_row().items_center().justify_between().w_full()
                        .child(div().text_size(t.fs(11.)).text_color(rgb(t.up)).child(format!("上涨 {}", data.up_count)))
                        .child(div().text_size(t.fs(11.)).text_color(rgb(t.faint)).child(format!("平盘 {}", data.flat_count)))
                        .child(div().text_size(t.fs(11.)).text_color(rgb(t.down)).child(format!("下跌 {}", data.down_count)))),
            )
            .child(
                div().flex().flex_col().gap(px(8.)).w_full().mt(px(2.))
                    .child(sentiment_row(t, "涨停 / 跌停", format!("{} / {}", emo.limit_up, emo.limit_down), limit_pct, if emo.limit_up >= emo.limit_down { t.up } else { t.down }))
                    .child(sentiment_row(t, "昨日涨停溢价", format!("{:+.2}%", emo.yesterday_premium), (emo.yesterday_premium.abs() / 8.0 * 100.0).clamp(8.0, 100.0), t.change_color(emo.yesterday_premium)))
                    .child(sentiment_row(t, "晋级率", format!("{:.1}%", emo.promotion_rate), emo.promotion_rate, t.warn))
                    .child(sentiment_row(t, "炸板率", format!("{:.1}%", emo.broken_rate), emo.broken_rate, t.down)),
            )
            .child(div().text_size(t.fs(10.)).line_height(px(15.)).text_color(rgb(t.faint)).child("口径：热度 35% + 赚钱效应 40% + 结构 25% − 跌停压力；0–100"));

        root = root.child(div().flex().flex_row().flex_wrap().gap(px(12.)).w_full().min_w(px(0.)).child(watch_card).child(emo_card));

        // 涨停梯队 + 热门板块 + 实时快讯
        let mut sorted_lu = data.pools.limit_up.clone();
        sorted_lu.sort_by(|a, b| b.seal_amount.partial_cmp(&a.seal_amount).unwrap_or(std::cmp::Ordering::Equal));
        let groups: [(&str, u32, u32); 5] = [("首板", 1, 1), ("2连板", 2, 2), ("3连板", 3, 3), ("4连板", 4, 4), ("高度", 5, 99)];
        let ladder_cols = |label: &str, lo: u32, hi: u32, items: &[LimitUpStock], cx: &mut Context<Self>| -> Div {
            let list: Vec<&LimitUpStock> = items.iter().filter(|s| s.streak >= lo && s.streak <= hi).collect();
            let mut col = div().flex().flex_col().gap(px(3.)).flex_1().min_w(px(0.)).p(px(8.)).rounded(px(8.)).bg(rgb(t.surface2)).border_1().border_color(rgb(t.border_soft));
            col = col.child(div().flex().flex_row().items_center().justify_between().w_full()
                .child(div().text_size(t.fs(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.muted)).child(label.to_string()))
                .child(div().font_family("JetBrains Mono").text_size(t.fs(10.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(if list.is_empty() { t.faint } else { t.up })).child(format!("{}", list.len()))));
            if list.is_empty() {
                col = col.child(div().text_size(t.fs(10.)).text_color(rgb(t.faint)).child("—"));
            }
            for s in list.iter().take(3) {
                let sym = s.symbol.clone();
                col = col.child(
                    div().id(eid(format!("ladder-{}-{}", label, s.symbol)))
                        .flex().flex_col().gap(px(0.)).w_full().px(px(4.)).py(px(3.)).rounded(px(5.)).cursor_pointer()
                        .hover(move |st| st.bg(rgb(t.surface3)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx)))
                        .child(div().text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).whitespace_nowrap().overflow_hidden().child(s.name.clone()))
                        .child(div().font_family("JetBrains Mono").text_size(t.fs(9.5)).text_color(rgb(t.faint)).whitespace_nowrap().overflow_hidden().text_ellipsis().child(format!("{} · 封{}", s.symbol, money(s.seal_amount)))),
                );
            }
            col
        };
        let mut ladder = div().flex().flex_row().gap(px(6.)).w_full().min_w(px(0.));
        for (label, lo, hi) in groups {
            ladder = ladder.child(ladder_cols(label, lo, hi, &sorted_lu, cx));
        }
        let ladder_card = card(t).w(gpui::relative(0.42)).min_w(px(380.))
            .child(section_header(t, "涨停梯队", Some("连板天梯 · 封单额")).child(tag(t, format!("{} 只涨停", data.pools.limit_up.len()), t.up)))
            .child(ladder);

        let mut sectors: Vec<(String, f64, f64)> = data.boards.iter().filter(|b| b.kind == "industry").map(|b| (b.name.clone(), b.change_pct, b.turnover)).collect();
        if sectors.is_empty() {
            sectors = data.themes.iter().map(|th| (th.name.clone(), th.change_pct, th.heat)).collect();
        }
        sectors.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let mut sector_rows = div().flex().flex_col().gap(px(8.)).w_full();
        if sectors.is_empty() {
            sector_rows = sector_rows.child(empty_state(t, "板块数据暂不可用"));
        }
        for (name, pct_v, _vol) in sectors.iter().take(6) {
            let color = t.change_color(*pct_v);
            sector_rows = sector_rows.child(
                div().flex().flex_col().gap(px(3.)).w_full()
                    .child(div().flex().flex_row().items_center().justify_between().gap(px(6.))
                        .child(div().text_size(t.fs(12.)).text_color(rgb(t.text)).whitespace_nowrap().child(name.clone()))
                        .child(div().font_family("JetBrains Mono").text_size(t.fs(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(pct(*pct_v))))
                    .child(progress(t, ((pct_v.abs() / 5.0) * 100.0).clamp(4.0, 100.0), color)),
            );
        }
        let sector_card = card(t).w(gpui::relative(0.27)).min_w(px(230.))
            .child(section_header(t, "板块涨幅", Some("行业板块")).child(tag(t, "领涨", t.up)))
            .child(sector_rows);

        let mut news_rows = div().flex().flex_col().gap(px(2.)).w_full();
        if data.news.is_empty() {
            news_rows = news_rows.child(empty_state(t, "暂无快讯"));
        }
        for (ni, n) in data.news.iter().take(6).enumerate() {
            let time = n.time.split(' ').nth(1).unwrap_or(&n.time).chars().take(5).collect::<String>();
            news_rows = news_rows.child(
                div().id(eid(format!("dash-news-{ni}"))).flex().flex_row().items_start().gap(px(8.)).w_full().py(px(5.)).px(px(4.)).rounded(px(6.)).cursor_pointer()
                    .hover(move |s| s.bg(rgb(t.surface2)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::News, cx)))
                    .child(div().w(t.fs(34.)).flex_none().whitespace_nowrap().font_family("JetBrains Mono").text_size(t.fs(10.5)).text_color(rgb(t.accent_text)).child(time))
                    .child(div().flex_1().min_w(px(0.)).text_size(t.fs(11.5)).line_height(px(17.)).text_color(rgb(t.text)).child(n.title.chars().take(46).collect::<String>())),
            );
        }
        let news_card = card(t).flex_1().min_w(px(260.))
            .child(section_header(t, "实时快讯", Some("7x24")).child(chip_btn(t, "dash-all-news", "全部 →", false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::News, cx)))))
            .child(news_rows);

        root = root.child(div().flex().flex_row().flex_wrap().gap(px(12.)).items_start().w_full().min_w(px(0.)).child(ladder_card).child(sector_card).child(news_card));

        // 热力图 + 资金流向（真实行业板块数据）
        let mut heat_items: Vec<(String, f64, f64)> = data.boards.iter().filter(|b| b.kind == "industry")
            .map(|b| (b.name.clone(), b.turnover.abs().max(1.0), b.change_pct)).collect();
        if heat_items.is_empty() {
            heat_items = data.themes.iter().map(|th| (th.name.clone(), th.heat.max(1.0), th.change_pct)).collect();
        }
        let mut boards_flow: Vec<_> = data.boards.iter().filter(|b| b.kind == "industry").cloned().collect();
        boards_flow.sort_by(|a, b| b.main_net.partial_cmp(&a.main_net).unwrap_or(std::cmp::Ordering::Equal));
        let inflow: Vec<(String, f64)> = boards_flow.iter().filter(|b| b.main_net > 0.0).take(5).map(|b| (b.name.clone(), b.main_net)).collect();
        let outflow: Vec<(String, f64)> = boards_flow.iter().filter(|b| b.main_net < 0.0).rev().take(4).map(|b| (b.name.clone(), -b.main_net)).collect();
        let net_total: f64 = boards_flow.iter().map(|b| b.main_net).sum();
        let flow_color = if net_total >= 0.0 { t.up } else { t.down };
        let flow_card = card(t).w(gpui::relative(0.38)).min_w(px(330.))
            .child(section_header(t, "资金流向", Some("主力资金 → 行业板块")).child(tag(t, format!("净{} {}", if net_total >= 0.0 { "流入" } else { "流出" }, money(net_total.abs())), flow_color)))
            .child(if inflow.is_empty() && outflow.is_empty() {
                div().h(px(220.)).child(empty_state(t, "暂无行业资金流向数据"))
            } else {
                capital_flow_sankey(t, inflow, outflow, 220.0)
            });
        if !heat_items.is_empty() || !boards_flow.is_empty() {
            let mut row = div().flex().flex_row().flex_wrap().gap(px(12.)).items_start().w_full().min_w(px(0.));
            if !heat_items.is_empty() {
                row = row.child(card(t).flex_1().min_w(px(420.))
                    .child(section_header(t, "板块热力图", Some("面积 = 成交额 · 颜色 = 涨跌幅")))
                    .child(treemap(t, heat_items, 220.0)));
            } else {
                row = row.child(card(t).flex_1().min_w(px(420.)).child(empty_state(t, "暂无板块热力数据")));
            }
            row = row.child(flow_card);
            root = root.child(row);
        }

        // 市场资金：北向资金 + 两融（真实数据）
        if data.northbound.is_some() || data.margin.is_some() {
            let mut row = div().flex().flex_row().flex_wrap().gap(px(10.)).items_start().w_full().min_w(px(0.));
            if let Some(n) = &data.northbound {
                let total_color = if n.total >= 0.0 { t.up } else { t.down };
                let has_hist = n.history.iter().any(|h| h.net_deal_amt != 0.0 || h.fund_inflow != 0.0);
                let mut hist = div().flex().flex_col().gap(px(2.)).w_full();
                for h in n.history.iter().filter(|h| h.net_deal_amt != 0.0 || h.fund_inflow != 0.0).take(5) {
                    let v = if h.net_deal_amt != 0.0 { h.net_deal_amt } else { h.fund_inflow };
                    hist = hist.child(div().flex().flex_row().justify_between().text_size(t.fs(11.))
                        .child(div().text_color(rgb(t.muted)).child(h.date.clone()))
                        .child(div().font_family("JetBrains Mono").text_color(rgb(t.change_color(v))).child(format!("{:+.2} 亿", v / 1e4))));
                }
                row = row.child(card(t).flex_1().min_w(px(300.))
                    .child(section_header(t, "北向资金", Some("沪股通 + 深股通")).child(tag(t, format!("净{} {:.2} 亿", if n.total >= 0.0 { "流入" } else { "流出" }, n.total.abs() / 1e4), total_color)))
                    .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                        .child(stat(t, "沪股通", format!("{:+.2} 亿", n.hk2sh / 1e4), Some("当日净流入".into()), Some(t.change_color(n.hk2sh))))
                        .child(stat(t, "深股通", format!("{:+.2} 亿", n.hk2sz / 1e4), Some("当日净流入".into()), Some(t.change_color(n.hk2sz)))))
                    .when(has_hist, |d| d.child(divider(t)).child(hist))
                    .when(n.history.is_empty() && !n.history_note.is_empty(), |d| d.child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(n.history_note.clone())))
                    .child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(format!("{} · {}", n.date, n.source))));
            }
            if let Some(m) = &data.margin {
                row = row.child(card(t).flex_1().min_w(px(300.))
                    .child(section_header(t, "两融资金", Some("融资融券汇总")).child(tag(t, m.date.clone(), t.muted)))
                    .child(div().flex().flex_row().gap(px(6.)).flex_wrap().w_full()
                        .child(stat(t, "融资余额", format!("{:.2} 亿", m.financing_balance / 1e8), Some("全市场".into()), None))
                        .child(stat(t, "融资买入", format!("{:.2} 亿", m.financing_buy / 1e8), Some("当日".into()), None))
                        .child(stat(t, "融资净买入", format!("{:+.2} 亿", m.financing_net_buy / 1e8), None, Some(t.change_color(m.financing_net_buy))))
                        .child(stat(t, "融券余额", format!("{:.2} 亿", m.securities_lending_balance / 1e8), Some(format!("两融合计 {:.2} 亿", m.total_balance / 1e8)), None)))
                    .child(div().text_size(t.fs(10.5)).text_color(rgb(t.faint)).child(format!("{} · {}", m.source, m.fetched_at))));
            }
            root = root.child(row);
        }

        // 异动榜（保留原功能，压缩为 6 行）
        let mover_table = |items: &[StockSnapshot], title: &'static str, prefix: &'static str, cx: &mut Context<Self>| -> Div {
            let cols = [("名称", 0.0, true), ("现价", 52.0, false), ("涨跌幅", 56.0, false), ("成交额", 64.0, false)];
            let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
            if items.is_empty() {
                rows = rows.child(empty_state(t, "暂无数据"));
            }
            for (i, s) in items.iter().take(6).enumerate() {
                let snap = s.clone();
                let color = t.change_color(s.change_pct);
                let cells = vec![
                    Cell::flex(format!("{} {}", s.symbol, s.name)).bold(),
                    Cell::w(format!("{:.2}", s.price), 52.).color(color),
                    Cell::w(pct(s.change_pct), 56.).color(color),
                    Cell::w(money(s.amount), 64.),
                ];
                rows = rows.child(
                    table_row_clickable(t, eid(format!("{prefix}-{i}")), &cells, i % 2 == 1)
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(snap.symbol.clone(), cx))),
                );
            }
            card(t).flex_1().min_w(px(280.)).child(section_header(t, title, None)).child(table_header(t, &cols)).child(rows)
        };
        let up_items: Vec<StockSnapshot> = data.movers_up.iter().take(6).cloned().collect();
        let down_items: Vec<StockSnapshot> = data.movers_down.iter().take(6).cloned().collect();
        let hot_items: Vec<StockSnapshot> = data.hot_amount.iter().take(6).cloned().collect();
        root = root.child(
            div().flex().flex_row().flex_wrap().gap(px(12.)).items_start().w_full().min_w(px(0.))
                .child(mover_table(&up_items, "涨幅榜", "up", cx))
                .child(mover_table(&down_items, "跌幅榜", "down", cx))
                .child(mover_table(&hot_items, "成交额榜", "hot", cx)),
        );
        root
    }
}
