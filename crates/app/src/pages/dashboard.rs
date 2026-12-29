//! 行情总览：同步进度、指数卡（含迷你走势）、市场宽度、自选股（可排序 + 迷你K线）、情绪仪表盘、涨停梯队、榜单、板块、龙虎榜、快讯。

use crate::icons::{icon, triangle, Icon};
use crate::state::AtwApp;
use crate::state::*;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, rgb, ClickEvent, Context, Div, FontWeight};
use atw_core::domain::StockSnapshot;
use atw_core::util::{money, pct};

fn quote_key(q: &atw_core::domain::Quote, col: usize) -> f64 {
    match col {
        2 => q.price,
        3 => q.change_pct,
        4 => q.amount,
        5 => q.turnover,
        6 => q.pe,
        _ => 0.0,
    }
}

impl AtwApp {
    pub fn page_dashboard(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme();
        let mut root = div().flex().flex_col().gap(px(12.)).w_full();
        let refresh = div()
            .flex()
            .flex_row()
            .gap(px(6.))
            .flex_wrap()
            .child(btn_icon(t, "dash-screen", Icon::Filter, "智能选股", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Screen, cx))))
            .child(btn_icon(t, "dash-ai", Icon::Sparkles, "AI 问财", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Ai, cx))))
            .child(btn_icon(t, "dash-review", Icon::Refresh, "短线复盘", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Review, cx))))
            .child(btn_icon(t, "dash-refresh", Icon::Refresh, if self.dash.loading { "加载中…" } else { "刷新" }, true, self.dash.loading).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.refresh_dashboard(cx))));
        root = root.child(page_title(t, "行情总览", "", Some(refresh)));

        // 历史库同步进度条：同步中始终显示，完成后自动消失。
        let hist = self.history_status.clone();
        if hist.running {
            let total = hist.total.max(hist.done).max(1);
            let pct_val = (hist.done as f64 / total as f64 * 100.0).clamp(0.0, 100.0);
            root = root.child(
                div().flex().flex_col().gap(px(6.)).w_full().px(px(12.)).py(px(9.)).rounded(px(8.)).bg(rgb(t.surface)).border_1().border_color(rgb(t.border))
                    .child(
                        div().flex().flex_row().items_center().justify_between().gap(px(8.)).w_full()
                            .child(div().flex().flex_row().items_center().gap(px(7.))
                                .child(icon(t, Icon::Database, 14.0, t.accent))
                                .child(div().text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(format!("正在同步全市场历史日K  {}/{} 只", hist.done, total))))
                            .child(div().flex().flex_row().items_center().gap(px(8.))
                                .child(div().font_family("Consolas").text_size(px(12.)).text_color(rgb(t.accent_text)).child(format!("{:.0}%", pct_val)))
                                .child(div().text_size(px(11.)).text_color(rgb(t.muted)).child("后台执行，可继续使用其他页面"))),
                    )
                    .child(progress(t, pct_val, t.accent)),
            );
        }

        // 首次启动引导：历史库为空时明确告知需要同步。
        if (hist.daily_bars == 0 || (hist.running && hist.done < 30)) && !self.settings.onboarding_done {
            let mut onboard = div().flex().flex_col().gap(px(8.)).w_full().p(px(12.)).rounded(px(8.))
                .bg(rgb(t.surface)).border_1().border_color(rgb(t.accent)).overflow_hidden();
            onboard = onboard
                .child(div().flex().flex_row().items_center().gap(px(8.))
                    .child(div().flex().items_center().justify_center().w(px(24.)).h(px(24.)).rounded(px(6.)).bg(rgb(t.accent_soft)).text_color(rgb(t.accent_text)).text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).child("1"))
                    .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("首次使用：同步全市场历史数据")))
                .child(div().text_size(px(11.5)).line_height(px(18.)).text_color(rgb(t.muted))
                    .child("K 线、智能选股、回测与因子计算读取本地 SQLite 历史库（约 5,500 只 A 股、最近一年日线，首次同步约 2–5 分钟，可在后台执行）。"))
                .child(div().flex().flex_row().gap(px(6.)).flex_wrap()
                    .child(btn_icon(t, "dash-onboard-sync", Icon::Download, "开始同步历史数据", true, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sync_history_now(cx))))
                    .child(btn(t, "dash-onboard-skip", "先看实时行情", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.settings.onboarding_done = true;
                        this.store.save_settings(&this.settings);
                        cx.notify();
                    }))));
            root = root.child(onboard);
        }

        // 历史库数据新鲜度
        let latest = hist.latest.clone();
        let lag_days = chrono::NaiveDate::parse_from_str(&latest, "%Y-%m-%d")
            .ok()
            .map(|d| (chrono::Local::now().date_naive() - d).num_days())
            .unwrap_or(-1);
        let fresh_color = if hist.running { t.accent } else if hist.daily_bars == 0 { t.warn } else if lag_days > 2 { t.warn } else { t.good };
        let fresh_text = if hist.running {
            format!("历史库同步中 · 已入库 {} 条日K", hist.daily_bars)
        } else if hist.daily_bars == 0 {
            "历史库尚未同步：选股/回测/因子需要本地历史数据".to_string()
        } else if lag_days > 2 {
            format!("历史库最新 {}（落后 {} 天）· {} 只 · {} 条日K", latest, lag_days, hist.stock_count, hist.daily_bars)
        } else {
            format!("历史库最新 {} · {} 只股票 · {} 条日K · {:.0} MB", latest, hist.stock_count, hist.daily_bars, hist.size_bytes as f64 / 1_048_576.0)
        };
        root = root.child(
            div().flex().flex_row().items_center().justify_between().gap(px(8.)).w_full().px(px(11.)).py(px(6.)).rounded(px(7.))
                .bg(rgb(t.surface)).border_1().border_color(rgb(t.border_soft))
                .child(div().flex().flex_row().items_center().gap(px(7.)).min_w(px(0.))
                    .child(div().w(px(6.)).h(px(6.)).flex_none().rounded(px(99.)).bg(rgb(fresh_color)))
                    .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child(fresh_text)))
                .child(btn_icon(t, "dash-fresh-sync", Icon::Database, if hist.running { "同步中…" } else { "更新" }, false, hist.running)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sync_history_now(cx)))),
        );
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

        // 指数卡片（含迷你走势）
        let mut idx_row = div().flex().flex_row().gap(px(8.)).flex_wrap().w_full();
        for (i, q) in data.indices.iter().enumerate() {
            let color = t.change_color(q.change_pct);
            let idx_sym = q.symbol.clone();
            let spark = data.index_sparks.get(i).cloned().unwrap_or_default();
            idx_row = idx_row.child(
                div()
                    .id(eid(format!("idx-{}", q.symbol)))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .flex_1()
                    .min_w(px(136.))
                    .p(px(10.))
                    .rounded(px(8.))
                    .bg(rgb(t.surface))
                    .border_1()
                    .border_color(rgb(t.border))
                    .overflow_hidden()
                    .cursor_pointer()
                    .hover(move |s| s.border_color(rgb(t.accent)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_index(idx_sym.clone(), cx)))
                    .child(
                        div().flex().flex_row().items_center().justify_between().gap(px(4.))
                            .child(div().text_size(px(11.)).text_color(rgb(t.muted)).child(q.name.clone()))
                            .child(tag(t, pct(q.change_pct), color)),
                    )
                    .child(
                        div().flex().flex_row().items_baseline().gap(px(5.))
                            .child(div().font_family("Consolas").text_size(px(18.)).font_weight(FontWeight::BOLD).text_color(rgb(color)).child(format!("{:.2}", q.price)))
                            .child(div().font_family("Consolas").text_size(px(10.5)).text_color(rgb(color)).child(format!("{:+.2}", q.change))),
                    )
                    .child(div().h(px(26.)).w_full().child(sparkline(t, spark, color, 26.)))
                    .child(div().flex().flex_row().items_center().justify_between().gap(px(4.)).w_full()
                        .child(div().text_size(px(10.)).text_color(rgb(t.faint)).child(format!("成交 {}", money(q.amount))))
                        .child(div().text_size(px(9.5)).text_color(rgb(t.faint)).child(q.updated_at.chars().skip(11).collect::<String>()))),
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
                div().flex().flex_row().items_center().gap(px(2.)).flex_wrap().w_full()
                    .child(metric(t, "上涨家数", data.up_count.to_string(), None, Some(t.up)))
                    .child(metric(t, "下跌家数", data.down_count.to_string(), None, Some(t.down)))
                    .child(metric(t, "平盘", data.flat_count.to_string(), None, Some(t.muted)))
                    .child(metric(t, "全市场成交额", money(data.total_amount), Some(format!("{} 只活跃 A 股", data.up_count + data.down_count + data.flat_count)), None))
                    .child(metric(t, "涨停 / 炸板 / 跌停", format!("{} / {} / {}", data.pools.limit_up.len(), data.pools.broken.len(), data.pools.limit_down.len()), Some(format!("昨日涨停 {} 只", data.pools.yesterday_limit_up.len())), Some(t.up)))
                    .child(metric(t, "更新时间", data.updated_at.clone(), None, None)),
            )
            .child(
                div().w_full().h(px(6.)).rounded(px(99.)).overflow_hidden().flex().flex_row()
                    .child(div().h_full().w(gpui::relative(up_w)).bg(rgb(t.up)))
                    .child(div().h_full().w(gpui::relative(flat_w)).bg(rgb(t.faint)))
                    .child(div().h_full().flex_1().bg(rgb(t.down))),
            );
        root = root.child(breadth);

        // 自选 + 情绪
        let mut quotes = data.watch_quotes.clone();
        if let Some((col, asc)) = self.dash.watch_sort {
            quotes.sort_by(|a, b| {
                let ord = quote_key(a, col).partial_cmp(&quote_key(b, col)).unwrap_or(std::cmp::Ordering::Equal);
                if asc { ord } else { ord.reverse() }
            });
        }
        // 自选分组（按自选列表顺序切片：核心持仓 前3 / 观察 次3 / 短线 其余）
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
            ("代码", 62.0, false),
            ("名称", 0.0, true),
            ("最新价", 64.0, false),
            ("涨跌幅", 62.0, false),
            ("成交额", 70.0, false),
            ("换手%", 46.0, false),
            ("PE", 40.0, false),
            ("走势", 56.0, false),
        ];
        let mut head = div().flex().flex_row().items_center().w_full().px(px(8.)).py(px(6.)).rounded(px(6.)).bg(rgb(t.surface2));
        for (ci, (name, w, flex)) in sort_cols.iter().enumerate() {
            let active = self.dash.watch_sort.map(|(c, _)| c == ci).unwrap_or(false);
            let arrow = self.dash.watch_sort.map(|(c, asc)| if c == ci { if asc { " ▲" } else { " ▼" } } else { "" }).unwrap_or("");
            let label = format!("{}{}", name, arrow);
            let clickable = ci != 7;
            let mut cell = div().id(eid(format!("watch-sort-{ci}"))).flex().items_center().text_size(px(10.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(if active { t.accent_text } else { t.muted })).whitespace_nowrap().child(label);
            cell = if *flex { cell.flex_1().min_w(px(0.)) } else { cell.w(px(*w)).flex_none() };
            if clickable {
                cell = cell.cursor_pointer().hover(move |s| s.text_color(rgb(t.text))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.dash.watch_sort = Some(match this.dash.watch_sort {
                        Some((c, asc)) if c == ci => (ci, !asc),
                        _ => (ci, ci == 1 || ci == 6),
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
                .flex()
                .flex_row()
                .items_center()
                .w_full()
                .px(px(8.))
                .py(px(3.5))
                .rounded(px(5.))
                .when(i % 2 == 1, |d| d.bg(rgb(t.row_alt)))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(t.surface2)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx)))
                .child(div().w(px(62.)).flex_none().font_family("Consolas").text_size(px(11.5)).text_color(rgb(t.muted)).child(q.symbol.clone()))
                .child(div().flex_1().min_w(px(0.)).text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).child(q.name.clone()))
                .child(div().w(px(64.)).flex_none().flex().justify_end().font_family("Consolas").text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(format!("{:.2}", q.price)))
                .child(div().w(px(62.)).flex_none().flex().justify_end().child(tag(t, pct(q.change_pct), color)))
                .child(div().w(px(70.)).flex_none().flex().justify_end().font_family("Consolas").text_size(px(11.5)).text_color(rgb(t.text)).child(money(q.amount)))
                .child(div().w(px(46.)).flex_none().flex().justify_end().font_family("Consolas").text_size(px(11.5)).text_color(rgb(t.muted)).child(format!("{:.2}", q.turnover)))
                .child(div().w(px(40.)).flex_none().flex().justify_end().font_family("Consolas").text_size(px(11.5)).text_color(rgb(t.muted)).child(if q.pe > 0.0 { format!("{:.1}", q.pe) } else { "--".into() }))
                .child(div().w(px(56.)).flex_none().h(px(20.)).child(sparkline(t, spark, color, 20.)));
            watch_rows = watch_rows.child(row);
        }
        let watch_card = card(t)
            .flex_1()
            .min_w(px(560.))
            .child(section_header(t, "自选股", None).child(div().flex().flex_row().items_center().gap(px(5.)).flex_wrap()
                .child(group_tabs)
                .child(btn_icon(t, "watch-add", Icon::Plus, "添加", false, false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.navigate(Page::Stock, cx))))))
            .child(head)
            .child(watch_rows);

        let emo = &data.emotion;
        let (emo_color, emo_label) = score_color(t, emo.score);
        let mut sorted_lu = data.pools.limit_up.clone();
        sorted_lu.sort_by(|a, b| b.streak.cmp(&a.streak).then(b.seal_amount.partial_cmp(&a.seal_amount).unwrap_or(std::cmp::Ordering::Equal)));
        let max_seal = sorted_lu.iter().map(|s| s.seal_amount).fold(1.0_f64, f64::max);
        let mut ladder_box = div().flex().flex_col().gap(px(2.)).w_full();
        if sorted_lu.is_empty() {
            ladder_box = ladder_box.child(empty_state(t, "当前日期涨停池为空"));
        }
        for s in sorted_lu.iter().take(6) {
            let sym = s.symbol.clone();
            let seal_w = ((s.seal_amount / max_seal) as f32).clamp(0.04, 1.0);
            ladder_box = ladder_box.child(
                div()
                    .id(eid(format!("dash-lu-{}", s.symbol)))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .px(px(5.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(move |st| st.bg(rgb(t.surface2)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(sym.clone(), cx)))
                    .child(
                        div().flex().flex_row().items_center().gap(px(6.)).w_full()
                            .child(tag(t, format!("{}板", s.streak), if s.streak >= 3 { t.up } else { t.warn }))
                            .child(div().flex_1().min_w(px(0.)).text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(t.text)).whitespace_nowrap().child(format!("{} {}", s.symbol, s.name)))
                            .when(s.open_times > 0, |d| d.child(tag(t, format!("开板{}次", s.open_times), t.muted)))
                            .child(div().font_family("Consolas").text_size(px(10.)).text_color(rgb(t.up)).child(format!("封单 {}", money(s.seal_amount)))),
                    )
                    .child(div().w_full().h(px(3.)).rounded(px(99.)).bg(rgb(t.surface2)).child(div().h_full().w(gpui::relative(seal_w)).rounded(px(99.)).bg(rgb(t.up)))),
            );
        }
        let emotion_card = card(t)
            .w(px(320.))
            .flex_none()
            .child(section_header(t, "市场情绪", None).child(tag(t, format!("{:.0} 分 · {}", emo.score, emo_label), emo_color)))
            .child(arc_gauge(t, emo.score, 296.0, 132.0))
            .child(div().flex().flex_row().items_center().justify_between().gap(px(4.)).w_full()
                .child(div().text_size(px(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(emo_color)).child(emo.phase.clone()))
                .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(format!("涨停 {} · 炸板 {} · 跌停 {}", emo.limit_up, emo.broken, emo.limit_down))))
            .child(div().text_size(px(10.)).line_height(px(15.)).text_color(rgb(t.faint)).child("口径：35% 热度 + 40% 赚钱效应 + 25% 结构 − 25% 跌停压力（0–100）"))
            .child(
                div().flex().flex_row().gap(px(2.)).flex_wrap().w_full()
                    .child(metric(t, "昨日涨停溢价", format!("{:+.2}%", emo.yesterday_premium), None, Some(t.change_color(emo.yesterday_premium))))
                    .child(metric(t, "晋级率", format!("{:.1}%", emo.promotion_rate), None, None))
                    .child(metric(t, "炸板率", format!("{:.1}%", emo.broken_rate), None, None))
                    .child(metric(t, "最高连板", format!("{}板", emo.max_streak), None, Some(t.up))),
            )
            .child(divider(t))
            .child(div().flex().flex_row().items_center().gap(px(6.)).child(icon(t, Icon::Flame, 13.0, t.up)).child(div().text_size(px(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child("涨停梯队")))
            .child(ladder_box);

        root = root.child(div().flex().flex_row().flex_wrap().gap(px(12.)).items_start().w_full().child(watch_card).child(emotion_card));

        // 涨幅 / 跌幅 / 成交额
        let mover_table = |items: &[StockSnapshot], title: &'static str, prefix: &'static str, cx: &mut Context<Self>| -> Div {
            let cols = [("名称", 0.0, true), ("最新价", 54.0, false), ("涨跌幅", 58.0, false), ("成交额", 66.0, false)];
            let mut rows = div().flex().flex_col().gap(px(1.)).w_full();
            if items.is_empty() {
                rows = rows.child(empty_state(t, "暂无数据"));
            }
            for (i, s) in items.iter().enumerate() {
                let snap = s.clone();
                let color = t.change_color(s.change_pct);
                let cells = vec![
                    Cell::flex(format!("{} {}", s.symbol, s.name)).bold(),
                    Cell::w(format!("{:.2}", s.price), 54.).color(color),
                    Cell::w(pct(s.change_pct), 58.).color(color),
                    Cell::w(money(s.amount), 66.),
                ];
                rows = rows.child(
                    table_row_clickable(t, eid(format!("{prefix}-{i}")), &cells, i % 2 == 1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_stock(snap.symbol.clone(), cx))),
                );
            }
            card(t).flex_1().min_w(px(280.)).child(section_header(t, title, None)).child(table_header(t, &cols)).child(rows)
        };
        let up_items: Vec<StockSnapshot> = data.movers_up.iter().take(8).cloned().collect();
        let down_items: Vec<StockSnapshot> = data.movers_down.iter().take(8).cloned().collect();
        let hot_items: Vec<StockSnapshot> = data.hot_amount.iter().take(8).cloned().collect();
        root = root.child(
            div().flex().flex_row().flex_wrap().gap(px(12.)).items_start().w_full()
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

        let lhb_cols = [("日期", 60.0, false), ("股票", 0.0, true), ("净买入", 72.0, false), ("上榜原因", 112.0, false)];
        let mut lhb_rows = div().flex().flex_col().gap(px(1.)).w_full();
        for (i, l) in data.lhb.iter().take(8).enumerate() {
            let cells = vec![
                Cell::w(l.date.get(5..).unwrap_or(&l.date), 60.).color(t.muted),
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

        root = root.child(div().flex().flex_row().flex_wrap().gap(px(12.)).items_start().w_full().child(theme_card).child(lhb_card).child(news_card));

        // 板块热力图：面积 = 成交额，颜色 = 涨跌幅
        let mut heat_items: Vec<(String, f64, f64)> = data.boards.iter().filter(|b| b.kind == "industry")
            .map(|b| (b.name.clone(), b.turnover.abs().max(1.0), b.change_pct)).collect();
        if heat_items.is_empty() {
            heat_items = data.themes.iter().map(|th| (th.name.clone(), th.heat.max(1.0), th.change_pct)).collect();
        }
        if !heat_items.is_empty() {
            root = root.child(
                card(t)
                    .child(section_header(t, "板块热力图", None).child(tag(t, "面积=成交额 · 颜色=涨跌幅", t.muted)))
                    .child(treemap(t, heat_items, 200.0)),
            );
        }
        let _ = triangle;
        root
    }
}
