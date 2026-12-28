//! 通用 UI 组件与图表（canvas 绘制）。保持 KISS：所有页面共享同一套卡片/表格/按钮/图表。

use crate::theme::Theme;
use gpui::prelude::*;
use gpui::{
    canvas, div, font, point, px, quad, rgb, transparent_black, App, BorderStyle, Div, FontWeight, PathBuilder, SharedString, Stateful, TextRun, Window,
};
use atw_core::domain::Bar;

pub fn card(t: Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(14.))
        .rounded(px(12.))
        .bg(rgb(t.surface))
        .border_1()
        .border_color(rgb(t.border_soft))
        .overflow_hidden()
}

/// 卡片标题：左侧短强调条 + 标题；右侧可继续追加徽标/操作。
pub fn section_header(t: Theme, title: &str, _sub: Option<&str>) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .w_full()
        .min_h(px(22.))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(7.))
                .child(div().w(px(3.)).h(px(12.)).rounded(px(99.)).bg(rgb(t.accent)))
                .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(t.text)).child(title.to_string())),
        )
}

pub fn page_title(t: Theme, title: &str, _sub: &str, right: Option<Div>) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .w_full()
        .mb(px(2.))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(9.))
                .child(div().w(px(4.)).h(px(18.)).rounded(px(99.)).bg(rgb(t.accent)))
                .child(div().text_size(px(19.)).font_weight(FontWeight::BOLD).text_color(rgb(t.text)).child(title.to_string())),
        )
        .when_some(right, |d, r| d.child(r))
}

pub fn btn(t: Theme, id: impl Into<SharedString>, label: impl Into<SharedString>, primary: bool, disabled: bool) -> Stateful<Div> {
    let id: SharedString = id.into();
    let bg = if primary { t.accent } else { t.surface2 };
    let fg = if primary { 0xFFFFFF } else { t.text };
    let border = if primary { t.accent } else { t.border_soft };
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .px(px(11.))
        .py(px(5.5))
        .rounded(px(8.))
        .bg(rgb(bg))
        .border_1()
        .border_color(rgb(border))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .whitespace_nowrap()
        .when(disabled, |d| d.opacity(0.45))
        .when(!disabled, |d| {
            d.cursor_pointer()
                .hover(move |s| {
                    s.bg(rgb(if primary { t.accent_hover } else { t.surface3 }))
                        .border_color(rgb(if primary { t.accent_hover } else { t.border }))
                })
                .active(move |s| s.bg(rgb(if primary { t.accent_hover } else { t.surface2 })))
        })
        .child(label)
}

pub fn icon_btn(t: Theme, id: impl Into<SharedString>, glyph: impl Into<SharedString>) -> Stateful<Div> {
    let id: SharedString = id.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(31.))
        .h(px(31.))
        .rounded(px(8.))
        .bg(rgb(t.surface2))
        .border_1()
        .border_color(rgb(t.border_soft))
        .text_size(px(14.))
        .text_color(rgb(t.muted))
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(t.surface3)).text_color(rgb(t.text)).border_color(rgb(t.border)))
        .active(move |s| s.bg(rgb(t.surface2)))
        .child(glyph.into())
}

/// 圆角筛选/开关芯片。
pub fn chip_btn(t: Theme, id: impl Into<SharedString>, label: impl Into<SharedString>, active: bool) -> Stateful<Div> {
    let id: SharedString = id.into();
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(9.))
        .py(px(4.))
        .rounded(px(7.))
        .bg(rgb(if active { t.accent_soft } else { t.surface2 }))
        .border_1()
        .border_color(rgb(if active { t.accent } else { t.border_soft }))
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(if active { t.accent_text } else { t.muted }))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(if active { t.accent_soft } else { t.surface3 })).text_color(rgb(if active { t.accent_text } else { t.text })))
        .active(move |s| s.bg(rgb(t.surface3)))
        .child(label)
}

/// 页面级页签容器（分段式）。
pub fn tab_bar(t: Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(10.))
        .bg(rgb(t.surface2))
        .border_1()
        .border_color(rgb(t.border_soft))
        .flex_wrap()
}

pub fn tab_btn(t: Theme, id: impl Into<SharedString>, label: impl Into<SharedString>, active: bool) -> Stateful<Div> {
    let id: SharedString = id.into();
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .px(px(11.))
        .py(px(5.))
        .rounded(px(7.))
        .bg(rgb(if active { if t.is_dark() { t.surface3 } else { t.surface } } else { t.surface2 }))
        .border_1()
        .border_color(rgb(if active { t.accent } else { t.surface2 }))
        .text_size(px(11.5))
        .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
        .text_color(rgb(if active { t.accent_text } else { t.muted }))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(t.surface3)).text_color(rgb(t.text)))
        .active(move |s| s.bg(rgb(t.surface2)))
        .child(label)
}

/// 工具栏内紧凑分段按钮组（周期、区间、副图指标）。
pub fn seg_group(t: Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(8.))
        .bg(rgb(t.surface2))
        .border_1()
        .border_color(rgb(t.border_soft))
}

pub fn seg_btn(t: Theme, id: impl Into<SharedString>, label: impl Into<SharedString>, active: bool) -> Stateful<Div> {
    let id: SharedString = id.into();
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .px(px(9.))
        .py(px(3.5))
        .rounded(px(6.))
        .bg(rgb(if active { t.accent } else { t.surface2 }))
        .text_size(px(11.))
        .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
        .text_color(rgb(if active { 0xFFFFFF } else { t.muted }))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(if active { t.accent_hover } else { t.surface3 })).text_color(rgb(if active { 0xFFFFFF } else { t.text })))
        .active(move |s| s.bg(rgb(if active { t.accent_hover } else { t.surface2 })))
        .child(label)
}

/// 柔和着色徽标：低饱和底色 + 同色文字 + 细边。
pub fn tag(t: Theme, text: impl AsRef<str>, color: u32) -> Div {
    let mut bg = rgb(color);
    bg.a = if t.is_dark() { 0.16 } else { 0.09 };
    let mut border = rgb(color);
    border.a = if t.is_dark() { 0.36 } else { 0.24 };
    div()
        .flex()
        .items_center()
        .px(px(6.5))
        .py(px(2.))
        .rounded(px(5.))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(color))
        .whitespace_nowrap()
        .child(text.as_ref().to_string())
}

pub fn stat(t: Theme, label: &str, value: impl Into<String>, sub: Option<String>, color: Option<u32>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .p(px(10.))
        .flex_1()
        .min_w(px(112.))
        .rounded(px(10.))
        .bg(rgb(t.surface2))
        .border_1()
        .border_color(rgb(t.border_soft))
        .child(div().text_size(px(11.)).text_color(rgb(t.muted)).child(label.to_string()))
        .child(div().text_size(px(18.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color.unwrap_or(t.text))).child(value.into()))
        .when_some(sub, |d, s| d.child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(s)))
}

/// 扁平指标：放在卡片内，无嵌套卡片边框。
pub fn metric(t: Theme, label: &str, value: impl Into<String>, sub: Option<String>, color: Option<u32>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .flex_1()
        .min_w(px(96.))
        .px(px(10.))
        .py(px(4.))
        .child(div().text_size(px(11.)).text_color(rgb(t.muted)).child(label.to_string()))
        .child(div().text_size(px(19.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color.unwrap_or(t.text))).child(value.into()))
        .when_some(sub, |d, s| d.child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(s)))
}

pub fn kv(t: Theme, k: &str, v: String, color: Option<u32>) -> Div {
    div()
        .flex()
        .flex_row()
        .justify_between()
        .items_center()
        .w_full()
        .py(px(3.))
        .child(div().text_size(px(11.5)).text_color(rgb(t.muted)).child(k.to_string()))
        .child(div().text_size(px(12.5)).text_color(rgb(color.unwrap_or(t.text))).child(v))
}

pub fn progress(t: Theme, pct: f64, color: u32) -> Div {
    let pct = pct.clamp(0.0, 100.0) as f32;
    div()
        .w_full()
        .h(px(6.))
        .rounded(px(99.))
        .bg(rgb(t.surface2))
        .overflow_hidden()
        .child(div().h_full().w(gpui::relative(pct / 100.0)).rounded(px(99.)).bg(rgb(color)))
}

pub fn bar_row(t: Theme, label: &str, value_text: &str, pct: f64, color: u32) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .w_full()
        .child(div().w(px(108.)).flex_none().text_size(px(11.5)).text_color(rgb(t.muted)).whitespace_nowrap().child(label.to_string()))
        .child(div().flex_1().min_w(px(40.)).child(progress(t, pct.clamp(0.0, 100.0), color)))
        .child(div().w(px(96.)).flex_none().flex().justify_end().text_size(px(11.)).text_color(rgb(t.text)).whitespace_nowrap().child(value_text.to_string()))
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub text: String,
    pub width: f32,
    pub color: Option<u32>,
    pub flex: bool,
    pub bold: bool,
}

impl Cell {
    pub fn w(text: impl Into<String>, width: f32) -> Self {
        Self { text: text.into(), width, color: None, flex: false, bold: false }
    }
    pub fn flex(text: impl Into<String>) -> Self {
        Self { text: text.into(), width: 0.0, color: None, flex: true, bold: false }
    }
    pub fn color(mut self, c: u32) -> Self {
        self.color = Some(c);
        self
    }
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
}

pub fn table_header(t: Theme, cols: &[(&str, f32, bool)]) -> Div {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(7.))
        .bg(rgb(t.surface2));
    for (name, width, flex) in cols {
        let mut c = div().text_size(px(10.5)).text_color(rgb(t.muted)).font_weight(FontWeight::SEMIBOLD).whitespace_nowrap().child(name.to_string());
        c = if *flex { c.flex_1() } else { c.w(px(*width)).flex_none() };
        row = row.child(c);
    }
    row
}

fn cells_row(t: Theme, cells: &[Cell], zebra: bool) -> Div {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .px(px(10.))
        .py(px(5.5))
        .rounded(px(6.))
        .when(zebra, |d| d.bg(rgb(t.row_alt)));
    for c in cells {
        let mut el = div()
            .text_size(px(12.))
            .text_color(rgb(c.color.unwrap_or(t.text)))
            .when(c.bold, |d| d.font_weight(FontWeight::SEMIBOLD))
            .when(!c.flex, |d| d.whitespace_nowrap())
            .child(c.text.clone());
        el = if c.flex { el.flex_1().min_w(px(0.)) } else { el.w(px(c.width)).flex_none() };
        row = row.child(el);
    }
    row
}

pub fn table_row(t: Theme, cells: &[Cell], zebra: bool) -> Div {
    cells_row(t, cells, zebra)
}

pub fn table_row_clickable(t: Theme, id: SharedString, cells: &[Cell], zebra: bool) -> Stateful<Div> {
    cells_row(t, cells, zebra)
        .id(id)
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(t.surface2)))
        .active(move |s| s.bg(rgb(t.surface3)))
}

pub fn eid(s: impl Into<String>) -> SharedString {
    SharedString::from(s.into())
}

pub fn field(t: Theme, label: &str, input: gpui::Entity<crate::state::TextInput>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .flex_1()
        .min_w(px(140.))
        .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(label.to_string()))
        .child(input)
}

pub fn code_block(t: Theme, text: &str) -> Div {
    div()
        .w_full()
        .p(px(10.))
        .rounded(px(8.))
        .bg(rgb(t.surface2))
        .border_1()
        .border_color(rgb(t.border))
        .text_size(px(11.5))
        .line_height(px(18.))
        .text_color(rgb(t.text))
        .child(text.to_string())
}

pub fn empty_state(t: Theme, msg: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .w_full()
        .py(px(24.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(30.))
                .h(px(30.))
                .rounded(px(99.))
                .bg(rgb(t.surface2))
                .border_1()
                .border_color(rgb(t.border_soft))
                .text_size(px(13.))
                .text_color(rgb(t.muted))
                .child("◇"),
        )
        .child(div().text_size(px(12.)).text_color(rgb(t.muted)).child(msg.to_string()))
}

// ---------------------------------------------------------------------------
// Canvas 图表
// ---------------------------------------------------------------------------

fn paint_chart_text(window: &mut Window, cx: &mut App, text: &str, x: f32, y: f32, color: u32, size_px: f32) {
    let run = TextRun {
        len: text.len(),
        font: font("Microsoft YaHei UI"),
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(SharedString::from(text.to_string()), px(size_px), &[run], None);
    let _ = line.paint(point(px(x), px(y)), px(size_px + 3.0), window, cx);
}

/// 净值 / 折线图。series = [(values, color)]。带稀疏网格、面积填充与末端圆点。
pub fn line_chart(t: Theme, series: Vec<(Vec<f64>, u32)>, height: f32) -> Div {
    let bg = t.chart_bg;
    let grid = t.grid;
    let muted = t.muted;
    let accent = t.accent;
    div()
        .w_full()
        .h(px(height))
        .rounded(px(9.))
        .bg(rgb(bg))
        .overflow_hidden()
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, cx| {
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let pad_l = 10.0f32;
                    let pad_r = 54.0f32;
                    let pad_t = 10.0f32;
                    let pad_b = 10.0f32;
                    let paint_w = (w - pad_l - pad_r).max(1.0);
                    let paint_h = (h - pad_t - pad_b).max(1.0);
                    let (origin_x, origin_y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let mut min = f64::INFINITY;
                    let mut max = f64::NEG_INFINITY;
                    for (vals, _) in &series {
                        for v in vals {
                            if v.is_finite() {
                                min = min.min(*v);
                                max = max.max(*v);
                            }
                        }
                    }
                    if !min.is_finite() || !max.is_finite() {
                        return;
                    }
                    if (max - min).abs() < 1e-12 {
                        max = min + 1.0;
                    }
                    let y_of = |v: f64| -> f32 { origin_y + pad_t + paint_h * (1.0 - ((v - min) / (max - min)) as f32) };
                    // 水平网格与右侧刻度
                    for i in 0..=3 {
                        let frac = i as f32 / 3.0;
                        let y = origin_y + pad_t + paint_h * frac;
                        let mut gc = rgb(grid);
                        gc.a = if i == 3 { 0.9 } else { 0.65 };
                        let b = gpui::Bounds { origin: point(px(origin_x + pad_l), px(y)), size: gpui::size(px(paint_w), px(1.0)) };
                        window.paint_quad(quad(b, px(0.), gc, px(0.), transparent_black(), BorderStyle::Solid));
                        let val = max - (max - min) * frac as f64;
                        paint_chart_text(window, cx, &format!("{:.2}", val), origin_x + w - pad_r + 5.0, y - 6.0, muted, 10.0);
                    }
                    // 第一条序列面积填充
                    if let Some((vals, color)) = series.first() {
                        let n = vals.len();
                        if n >= 2 {
                            let last_valid = vals.iter().rposition(|v| v.is_finite());
                            if let Some(li) = last_valid {
                                let x_at = |i: usize| -> f32 { origin_x + pad_l + paint_w * (i as f32 / (n - 1) as f32) };
                                let mut builder = PathBuilder::fill();
                                let first = vals.iter().position(|v| v.is_finite()).unwrap_or(0);
                                let mut started = false;
                                for (i, v) in vals.iter().enumerate().take(li + 1) {
                                    if !v.is_finite() {
                                        continue;
                                    }
                                    let x = x_at(i);
                                    let y = y_of(*v);
                                    if !started {
                                        builder.move_to(point(px(x), px(y)));
                                        started = true;
                                    } else {
                                        builder.line_to(point(px(x), px(y)));
                                    }
                                }
                                if started {
                                    builder.line_to(point(px(x_at(li)), px(origin_y + pad_t + paint_h)));
                                    builder.line_to(point(px(x_at(first)), px(origin_y + pad_t + paint_h)));
                                    builder.close();
                                    if let Ok(path) = builder.build() {
                                        let mut fill = rgb(*color);
                                        fill.a = 0.10;
                                        window.paint_path(path, fill);
                                    }
                                }
                            }
                        }
                    }
                    // 折线
                    for (si, (vals, color)) in series.iter().enumerate() {
                        let n = vals.len();
                        if n < 2 {
                            continue;
                        }
                        let x_at = |i: usize| -> f32 { origin_x + pad_l + paint_w * (i as f32 / (n - 1) as f32) };
                        let mut builder = PathBuilder::stroke(px(if si == 0 { 1.8 } else { 1.3 }));
                        let mut started = false;
                        for (i, v) in vals.iter().enumerate() {
                            if !v.is_finite() {
                                started = false;
                                continue;
                            }
                            let p = point(px(x_at(i)), px(y_of(*v)));
                            if !started {
                                builder.move_to(p);
                                started = true;
                            } else {
                                builder.line_to(p);
                            }
                        }
                        if let Ok(path) = builder.build() {
                            window.paint_path(path, rgb(*color));
                        }
                        if let Some(li) = vals.iter().rposition(|v| v.is_finite()) {
                            let lx = x_at(li);
                            let ly = y_of(vals[li]);
                            let dot = gpui::Bounds { origin: point(px(lx - 2.5), px(ly - 2.5)), size: gpui::size(px(5.0), px(5.0)) };
                            window.paint_quad(quad(dot, px(2.5), rgb(*color), px(0.), transparent_black(), BorderStyle::Solid));
                        }
                    }
                    let _ = accent;
                },
            )
            .size_full(),
        )
}

/// 蜡烛图 + 均线 + 成交量（旧实现，保留备用）。
#[allow(dead_code)]
pub fn candlestick_chart(t: Theme, bars: Vec<Bar>, ma5: Vec<f64>, ma10: Vec<f64>, ma20: Vec<f64>, height: f32) -> Div {
    let bg = t.chart_bg;
    let grid = t.grid;
    let up = t.up;
    let down = t.down;
    let c5 = t.ma5;
    let c10 = t.ma10;
    let c20 = t.ma20;
    div()
        .w_full()
        .h(px(height))
        .rounded(px(8.))
        .bg(rgb(bg))
        .overflow_hidden()
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| {
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let ox = f32::from(bounds.origin.x);
                    let oy = f32::from(bounds.origin.y);
                    let pad_l = 8.0f32;
                    let pad_r = 8.0f32;
                    let pad_t = 8.0f32;
                    let pad_b = 6.0f32;
                    let plot_w = (w - pad_l - pad_r).max(1.0);
                    let n = bars.len();
                    if n < 2 {
                        return;
                    }
                    let price_h = (h - pad_t - pad_b) * 0.74;
                    let gap = 6.0f32;
                    let vol_h = (h - pad_t - pad_b - price_h - gap).max(10.0);
                    let vol_top = oy + pad_t + price_h + gap;
                    let mut min = f64::INFINITY;
                    let mut max = f64::NEG_INFINITY;
                    for b in &bars {
                        min = min.min(b.low);
                        max = max.max(b.high);
                    }
                    for arr in [&ma5, &ma10, &ma20] {
                        for v in arr.iter() {
                            if v.is_finite() {
                                min = min.min(*v);
                                max = max.max(*v);
                            }
                        }
                    }
                    if !min.is_finite() || !max.is_finite() || (max - min).abs() < 1e-9 {
                        return;
                    }
                    let px_range = (max - min) as f32;
                    let x_of = |i: usize| -> f32 { ox + pad_l + plot_w * (i as f32 + 0.5) / n as f32 };
                    let y_of = |v: f64| -> f32 { oy + pad_t + price_h * (1.0 - ((v - min) as f32) / px_range) };
                    // 网格
                    for i in 0..=4 {
                        let y = oy + pad_t + price_h * i as f32 / 4.0;
                        let b = gpui::Bounds { origin: point(px(ox + pad_l), px(y)), size: gpui::size(px(plot_w), px(1.0)) };
                        window.paint_quad(quad(b, px(0.), rgb(grid), px(0.), transparent_black(), BorderStyle::Solid));
                    }
                    let step = plot_w / n as f32;
                    let body_w = (step * 0.62).max(1.0);
                    let vmax = bars.iter().map(|b| b.volume).fold(0.0_f64, f64::max).max(1.0);
                    for (i, b) in bars.iter().enumerate() {
                        let color = if b.close >= b.open { up } else { down };
                        let x = x_of(i);
                        // 影线
                        let yh = y_of(b.high);
                        let yl = y_of(b.low);
                        let wick = gpui::Bounds { origin: point(px(x - 0.5), px(yh)), size: gpui::size(px(1.0), px((yl - yh).max(1.0))) };
                        window.paint_quad(quad(wick, px(0.), rgb(color), px(0.), transparent_black(), BorderStyle::Solid));
                        // 实体
                        let yo = y_of(b.open);
                        let yc = y_of(b.close);
                        let top = yo.min(yc);
                        let bh = (yo - yc).abs().max(1.0);
                        let body = gpui::Bounds { origin: point(px(x - body_w / 2.0), px(top)), size: gpui::size(px(body_w), px(bh)) };
                        window.paint_quad(quad(body, px(0.), rgb(color), px(0.), transparent_black(), BorderStyle::Solid));
                        // 成交量
                        let vh = (b.volume / vmax) as f32 * vol_h;
                        let vb = gpui::Bounds { origin: point(px(x - body_w / 2.0), px(vol_top + vol_h - vh)), size: gpui::size(px(body_w), px(vh.max(1.0))) };
                        let mut vc = rgb(color);
                        vc.a = 0.55;
                        window.paint_quad(quad(vb, px(0.), vc, px(0.), transparent_black(), BorderStyle::Solid));
                    }
                    // 均线
                    for (arr, color) in [(&ma5, c5), (&ma10, c10), (&ma20, c20)] {
                        if arr.len() != n {
                            continue;
                        }
                        let mut builder = PathBuilder::stroke(px(1.2));
                        let mut started = false;
                        for (i, v) in arr.iter().enumerate() {
                            if !v.is_finite() {
                                started = false;
                                continue;
                            }
                            let x = x_of(i);
                            let y = y_of(*v);
                            if !started {
                                builder.move_to(point(px(x), px(y)));
                                started = true;
                            } else {
                                builder.line_to(point(px(x), px(y)));
                            }
                        }
                        if let Ok(path) = builder.build() {
                            window.paint_path(path, rgb(color));
                        }
                    }
                },
            )
            .size_full(),
        )
}

/// 水平分布条（筹码分布 / 因子评分）。
pub fn hbar_list(t: Theme, items: Vec<(String, f64, Option<String>)>, max: f64, color: u32) -> Div {
    let max = if max > 0.0 { max } else { 1.0 };
    let mut col = div().flex().flex_col().gap(px(3.)).w_full();
    for (label, value, note) in items {
        let pct = (value / max * 100.0).clamp(0.0, 100.0);
        let note_text = note.unwrap_or_else(|| format!("{:.1}", value));
        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .w_full()
                .child(div().w(px(58.)).flex_none().text_size(px(11.)).text_color(rgb(t.muted)).child(label))
                .child(
                    div()
                        .flex_1()
                        .h(px(10.))
                        .rounded(px(4.))
                        .bg(rgb(t.surface2))
                        .child(div().h_full().w(gpui::relative((pct / 100.0) as f32)).rounded(px(4.)).bg(rgb(color))),
                )
                .child(div().w(px(52.)).flex_none().text_size(px(11.)).text_color(rgb(t.text)).child(note_text)),
        );
    }
    col
}

/// 情绪计量条：分段发光刻度的 0-100 仪表。
pub fn score_gauge(t: Theme, score: f64, label: &str, sub: &str) -> Div {
    let (color, _) = score_color(t, score);
    let blocks = 36usize;
    let mut track = div().flex().flex_row().gap(px(2.)).w_full().h(px(8.));
    for i in 0..blocks {
        let mid = (i as f64 + 0.5) / blocks as f64 * 100.0;
        let lit = mid <= score.clamp(0.0, 100.0);
        let seg_color = if !lit {
            t.surface3
        } else if mid >= 80.0 {
            t.up
        } else if mid >= 60.0 {
            t.up
        } else if mid >= 40.0 {
            t.warn
        } else {
            t.down
        };
        let mut c = rgb(seg_color);
        if !lit {
            c.a = if t.is_dark() { 0.55 } else { 0.75 };
        }
        track = track.child(div().flex_1().h_full().rounded(px(99.)).bg(c));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(7.))
        .w_full()
        .child(
            div()
                .flex()
                .flex_row()
                .items_end()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_baseline()
                        .gap(px(4.))
                        .child(div().text_size(px(30.)).font_weight(FontWeight::BOLD).text_color(rgb(color)).child(format!("{:.0}", score)))
                        .child(div().text_size(px(11.)).text_color(rgb(t.muted)).child("/ 100")),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(px(1.))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(label.to_string()))
                        .child(div().text_size(px(10.5)).text_color(rgb(t.muted)).child(sub.to_string())),
                ),
        )
        .child(track)
        .child(
            div()
                .flex()
                .justify_between()
                .w_full()
                .text_size(px(9.5))
                .text_color(rgb(t.muted))
                .child("0 冰点")
                .child("20")
                .child("40")
                .child("60")
                .child("80")
                .child("100 亢奋"),
        )
}

pub fn score_color(t: Theme, score: f64) -> (u32, &'static str) {
    if score >= 80.0 {
        (t.up, "强烈看多")
    } else if score >= 60.0 {
        (t.up, "看多")
    } else if score >= 40.0 {
        (t.warn, "观望")
    } else if score >= 20.0 {
        (t.down, "谨慎")
    } else {
        (t.down, "看空")
    }
}

/// 水平分隔线。
pub fn divider(t: Theme) -> Div {
    div().w_full().h(px(1.)).bg(rgb(t.border))
}

/// 顶部提示条（演示数据 / 错误）。
pub fn banner(t: Theme, text: &str, color: u32) -> Div {
    let mut bg = rgb(color);
    bg.a = if t.is_dark() { 0.12 } else { 0.07 };
    let mut border = rgb(color);
    border.a = if t.is_dark() { 0.30 } else { 0.20 };
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .w_full()
        .px(px(11.))
        .py(px(7.))
        .rounded(px(8.))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(px(11.5))
        .text_color(rgb(color))
        .child(text.to_string())
}

/// 迷你色块图例。
pub fn legend(t: Theme, items: &[(&str, u32)]) -> Div {
    let mut row = div().flex().flex_row().items_center().gap(px(12.)).flex_wrap();
    for (name, color) in items {
        row = row.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .child(div().w(px(8.)).h(px(8.)).rounded(px(2.)).bg(rgb(*color)))
                .child(div().text_size(px(11.)).text_color(rgb(t.muted)).child(name.to_string())),
        );
    }
    row
}
