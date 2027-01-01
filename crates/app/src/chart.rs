//! 专业 K 线图：蜡烛 + 均线 + 成交量 + 副图指标（MACD/KDJ/RSI/VOL），
//! 带价格/日期坐标轴、网格与鼠标十字光标。所有绘制只使用传入的真实 K 线数据。

use crate::state::{ChartDrawing, ChartDrawingKind};
use crate::theme::Theme;
use gpui::prelude::*;
use gpui::{canvas, div, font, point, px, rgb, size, App, BorderStyle, Bounds, Div, PathBuilder, SharedString, TextRun, Window};
use vernier_core::domain::Bar;
use vernier_core::indicators::{kdj, macd, rsi};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KlineSub {
    Macd,
    Kdj,
    Rsi,
    Vol,
}

impl KlineSub {
    pub const ALL: [KlineSub; 4] = [KlineSub::Macd, KlineSub::Kdj, KlineSub::Rsi, KlineSub::Vol];

    pub fn label(self) -> &'static str {
        match self {
            KlineSub::Macd => "MACD",
            KlineSub::Kdj => "KDJ",
            KlineSub::Rsi => "RSI",
            KlineSub::Vol => "成交量",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct KlineGeom {
    pub ox: f32,
    pub oy: f32,
    pub plot_x: f32,
    pub plot_w: f32,
    pub n: usize,
    /// 当前可见区间在全量 K 线中的起始索引（全局索引 = start + 局部索引）。
    pub start: usize,
    pub pmin: f64,
    pub pmax: f64,
    pub price_top: f32,
    pub price_h: f32,
    pub chart_w: f32,
}

impl KlineGeom {
    /// 全局 K 线下标 → 窗口 x 坐标。
    pub fn x_of_bar(&self, bar: f64) -> f32 {
        let n = self.n.max(1) as f32;
        self.ox + self.plot_x + self.plot_w * (((bar - self.start as f64) as f32 + 0.5) / n)
    }

    /// 价格 → 窗口 y 坐标。
    pub fn y_of_price(&self, price: f64) -> f32 {
        let span = (self.pmax - self.pmin).max(1e-9);
        self.price_top + self.price_h * (1.0 - ((price - self.pmin) / span) as f32)
    }

    /// 窗口 x 坐标 → 全局 K 线下标（浮点）。
    pub fn bar_at(&self, x: f32) -> f64 {
        let n = self.n.max(1) as f32;
        let left = self.ox + self.plot_x;
        let local = ((x - left) / self.plot_w.max(1.0) * n).clamp(0.0, (n - 0.001).max(0.0));
        self.start as f64 + local as f64
    }

    /// 窗口 y 坐标 → 价格。
    pub fn price_at(&self, y: f32) -> f64 {
        let frac = ((y - self.price_top) / self.price_h.max(1.0)).clamp(0.0, 1.0) as f64;
        self.pmin + (1.0 - frac) * (self.pmax - self.pmin)
    }
}

fn tail(v: &[f64], _start: usize, vis_len: usize) -> Vec<f64> {
    if v.len() >= vis_len {
        v[v.len() - vis_len..].to_vec()
    } else {
        let mut out = vec![f64::NAN; vis_len];
        let offset = vis_len - v.len();
        for (i, x) in v.iter().enumerate() {
            out[offset + i] = *x;
        }
        out
    }
}

fn line_path(values: &[f64], x_of: impl Fn(usize) -> f32, y_of: impl Fn(f64) -> f32, width: f32) -> Option<gpui::Path> {
    let mut b = PathBuilder::stroke(px(width));
    let mut started = false;
    for (i, v) in values.iter().enumerate() {
        if !v.is_finite() {
            started = false;
            continue;
        }
        let p = point(px(x_of(i)), px(y_of(*v)));
        if !started {
            b.move_to(p);
            started = true;
        } else {
            b.line_to(p);
        }
    }
    b.build().ok()
}

fn paint_text(window: &mut Window, cx: &mut App, text: &str, x: f32, y: f32, color: u32, size_px: f32) {
    let size_px = size_px * cx.global::<crate::theme::ThemeGlobal>().0.font_scale;
    let run = TextRun {
        len: text.len(),
        font: font("Manrope"),
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(SharedString::from(text.to_string()), px(size_px), &[run], None);
    let _ = line.paint(point(px(x), px(y)), px(size_px + 3.0), gpui::TextAlign::Left, None, window, cx);
}

fn short_date_label(d: &str) -> String {
    if d.len() >= 16 {
        format!("{} {}", &d[5..10], &d[11..16])
    } else if d.len() >= 10 {
        d[5..].to_string()
    } else {
        d.to_string()
    }
}

fn thin_h(window: &mut Window, x: f32, y: f32, w: f32, color: u32, alpha: f32) {
    let mut c = rgb(color);
    c.a = alpha;
    window.paint_quad(gpui::quad(Bounds { origin: point(px(x), px(y)), size: size(px(w), px(1.0)) }, px(0.), c, px(0.), gpui::transparent_black(), BorderStyle::Solid));
}

fn thin_v(window: &mut Window, x: f32, y: f32, h: f32, color: u32, alpha: f32) {
    let mut c = rgb(color);
    c.a = alpha;
    window.paint_quad(gpui::quad(Bounds { origin: point(px(x), px(y)), size: size(px(1.0), px(h)) }, px(0.), c, px(0.), gpui::transparent_black(), BorderStyle::Solid));
}

fn dot_line(window: &mut Window, path: Option<gpui::Path>, color: u32) {
    if let Some(p) = path {
        window.paint_path(p, rgb(color));
    }
}

/// 绘制完整 K 线图。`bars`/`ma` 为完整历史，`range` 为可见末端根数。
pub fn kline_chart(
    t: Theme,
    bars_all: Vec<Bar>,
    ma_all: (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>),
    sub: KlineSub,
    range: usize,
    pan: usize,
    hover: Option<usize>,
    geom: Arc<Mutex<KlineGeom>>,
    height: f32,
    ma_mask: [bool; 4],
    drawings: Vec<ChartDrawing>,
    draft: Option<ChartDrawing>,
) -> Div {
    let total = bars_all.len();
    let vis_len = total.min(range.max(20));
    if vis_len < 2 {
        return div().w_full().h(px(height)).rounded(px(10.)).bg(rgb(t.chart_bg)).flex().items_center().justify_center().text_size(t.fs(12.)).text_color(rgb(t.muted)).child("暂无K线数据");
    }
    let max_pan = total.saturating_sub(vis_len);
    let pan = pan.min(max_pan);
    let end = total - pan;
    let start = end.saturating_sub(vis_len);
    let vis_len = end - start;
    let bars: Vec<Bar> = bars_all[start..end].to_vec();
    let closes_all: Vec<f64> = bars_all.iter().map(|b| b.close).collect();
    let (dif_all, dea_all, hist_all) = macd(&closes_all);
    let (k_all, d_all, j_all) = kdj(&bars_all, 9);
    let rsi6_all = rsi(&closes_all, 6);
    let rsi14_all = rsi(&closes_all, 14);
    let dif = tail(&dif_all, start, vis_len);
    let dea = tail(&dea_all, start, vis_len);
    let hist = tail(&hist_all, start, vis_len);
    let k = tail(&k_all, start, vis_len);
    let d = tail(&d_all, start, vis_len);
    let j = tail(&j_all, start, vis_len);
    let rsi6 = tail(&rsi6_all, start, vis_len);
    let rsi14 = tail(&rsi14_all, start, vis_len);
    let ma5 = tail(&ma_all.0, start, vis_len);
    let ma10 = tail(&ma_all.1, start, vis_len);
    let ma20 = tail(&ma_all.2, start, vis_len);
    let ma60 = tail(&ma_all.3, start, vis_len);

    let bg = t.chart_bg;
    let grid = t.grid;
    let text = t.text;
    let muted = t.muted;
    let accent = t.accent;
    let up = t.up;
    let down = t.down;
    let c5 = t.ma5;
    let c10 = t.ma10;
    let c20 = t.ma20;
    let c60 = t.ma60;
    let panel_bg = t.surface2;
    let panel_border = t.border;
    let text_color = t.text;
    let has_sub = sub != KlineSub::Vol;

    div()
        .w_full()
        .h(px(height))
        .rounded(px(10.))
        .bg(rgb(bg))
        .overflow_hidden()
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, cx| {
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let ox = f32::from(bounds.origin.x);
                    let oy = f32::from(bounds.origin.y);
                    let n = bars.len();
                    let pad_l = 8.0f32;
                    let pad_r = 56.0f32;
                    let pad_t = 10.0f32;
                    let pad_b = 20.0f32;
                    let gap = 8.0f32;
                    let inner_w = (w - pad_l - pad_r).max(20.0);
                    let inner_left = ox + pad_l;
                    let body_h = (h - pad_t - pad_b).max(60.0);
                    let main_ratio = if has_sub { 0.66 } else { 0.78 };
                    let price_h = (body_h * main_ratio - gap * 1.0).max(40.0);
                    let vol_h = (body_h * 0.13).max(24.0);
                    let sub_h = if has_sub { (body_h - price_h - vol_h - gap * 2.0).max(30.0) } else { 0.0 };
                    let price_top = oy + pad_t;
                    let vol_top = price_top + price_h + gap;
                    let sub_top = vol_top + vol_h + gap;

                    let mut geom_pmin = 0.0_f64;
                    let mut geom_pmax = 1.0_f64;
                    let mut geom_price_top = price_top;
                    let mut geom_price_h = price_h;

                    // 价格范围
                    let mut pmin = f64::INFINITY;
                    let mut pmax = f64::NEG_INFINITY;
                    for b in &bars {
                        pmin = pmin.min(b.low);
                        pmax = pmax.max(b.high);
                    }
                    for arr in [&ma5, &ma10, &ma20, &ma60] {
                        for v in arr {
                            if v.is_finite() {
                                pmin = pmin.min(*v);
                                pmax = pmax.max(*v);
                            }
                        }
                    }
                    if !pmin.is_finite() || !pmax.is_finite() || (pmax - pmin).abs() < 1e-9 {
                        pmax = pmin + 1.0;
                    }
                    let pad_span = (pmax - pmin) * 0.04;
                    let pmin = pmin - pad_span;
                    let pmax = pmax + pad_span;
                    geom_pmin = pmin;
                    geom_pmax = pmax;
                    geom_price_top = price_top;
                    geom_price_h = price_h;
                    {
                        let mut g = geom.lock().unwrap_or_else(|e| e.into_inner());
                        *g = KlineGeom { ox, oy, plot_x: pad_l, plot_w: inner_w, n, start, pmin, pmax, price_top, price_h, chart_w: w };
                    }
                    let prange = (pmax - pmin) as f32;
                    let x_of = |i: usize| ox + pad_l + inner_w * (i as f32 + 0.5) / n as f32;
                    let y_of = |v: f64| oy + pad_t + price_h * (1.0 - ((v - pmin) as f32) / prange);

                    // 价格网格与右侧价格刻度
                    for i in 0..=4 {
                        let frac = i as f32 / 4.0;
                        let y = price_top + price_h * frac;
                        thin_h(window, inner_left, y, inner_w, grid, 1.0);
                        let price = pmax - (pmax - pmin) * frac as f64;
                        paint_text(window, cx, &format!("{:.2}", price), ox + w - pad_r + 4.0, y - 6.0, muted, 10.0);
                    }
                    // 日期网格与底部日期刻度
                    let x_ticks = 5usize;
                    for ti in 0..x_ticks {
                        let idx = ((n - 1) * ti / (x_ticks - 1)).min(n - 1);
                        let x = x_of(idx);
                        thin_v(window, x, price_top, price_h, grid, 0.65);
                        let label = short_date_label(&bars[idx].date);
                        let tx = (x - 16.0).max(inner_left);
                        paint_text(window, cx, &label, tx, oy + h - pad_b + 3.0, muted, 10.0);
                    }

                    // 蜡烛 + 成交量
                    let step = inner_w / n as f32;
                    let body_w = (step * 0.64).clamp(1.0, 14.0);
                    let vmax = bars.iter().map(|b| b.volume).fold(1.0_f64, f64::max);
                    let vol_bottom = vol_top + vol_h;
                    for (i, b) in bars.iter().enumerate() {
                        let color = if b.close >= b.open { up } else { down };
                        let x = x_of(i);
                        let yh = y_of(b.high);
                        let yl = y_of(b.low);
                        window.paint_quad(gpui::quad(
                            Bounds { origin: point(px(x - 0.5), px(yh)), size: size(px(1.0), px((yl - yh).max(1.0))) },
                            px(0.), rgb(color), px(0.), gpui::transparent_black(), BorderStyle::Solid,
                        ));
                        let yo = y_of(b.open);
                        let yc = y_of(b.close);
                        let top = yo.min(yc);
                        let bh = (yo - yc).abs().max(1.0);
                        window.paint_quad(gpui::quad(
                            Bounds { origin: point(px(x - body_w / 2.0), px(top)), size: size(px(body_w), px(bh)) },
                            px(0.), rgb(color), px(0.), gpui::transparent_black(), BorderStyle::Solid,
                        ));
                        // 成交量
                        let vh = ((b.volume / vmax) as f32 * (vol_h - 2.0)).max(1.0);
                        let mut vc = rgb(color);
                        vc.a = 0.62;
                        window.paint_quad(gpui::quad(
                            Bounds { origin: point(px(x - body_w / 2.0), px(vol_bottom - vh)), size: size(px(body_w), px(vh)) },
                            px(0.), vc, px(0.), gpui::transparent_black(), BorderStyle::Solid,
                        ));
                    }
                    thin_h(window, inner_left, vol_top - 4.0, inner_w, grid, 1.0);
                    paint_text(window, cx, "VOL", inner_left + 2.0, vol_top - 1.0, muted, 9.5);

                    // 主图均线（可按图例开关）
                    for (idx, (arr, color)) in [(&ma5, c5), (&ma10, c10), (&ma20, c20), (&ma60, c60)].into_iter().enumerate() {
                        if ma_mask[idx] {
                            dot_line(window, line_path(arr, |i| x_of(i), |v| y_of(v), 1.2), color);
                        }
                    }

                    // 副图
                    if has_sub {
                        thin_h(window, inner_left, sub_top - 4.0, inner_w, grid, 1.0);
                        match sub {
                            KlineSub::Macd => {
                                let mut mmax = 0.0_f64;
                                for arr in [&dif, &dea, &hist] {
                                    for v in arr.iter().filter(|x| x.is_finite()) {
                                        mmax = mmax.max(v.abs());
                                    }
                                }
                                let mmax = if mmax > 1e-9 { mmax * 1.15 } else { 1.0 };
                                let mid = sub_top + sub_h * 0.5;
                                let y_sub = |v: f64| mid - (v / mmax) as f32 * (sub_h * 0.46);
                                thin_h(window, inner_left, mid, inner_w, grid, 0.9);
                                for (i, v) in hist.iter().enumerate() {
                                    if !v.is_finite() {
                                        continue;
                                    }
                                    let x = x_of(i);
                                    let yv = y_sub(*v);
                                    let top = yv.min(mid);
                                    let hh = (yv - mid).abs().max(1.0);
                                    let col = if *v >= 0.0 { up } else { down };
                                    window.paint_quad(gpui::quad(
                                        Bounds { origin: point(px(x - body_w / 2.0), px(top)), size: size(px(body_w), px(hh)) },
                                        px(0.), rgb(col), px(0.), gpui::transparent_black(), BorderStyle::Solid,
                                    ));
                                }
                                dot_line(window, line_path(&dif, |i| x_of(i), |v| y_sub(v), 1.2), c5);
                                dot_line(window, line_path(&dea, |i| x_of(i), |v| y_sub(v), 1.2), c10);
                                paint_text(window, cx, "MACD", inner_left + 2.0, sub_top - 1.0, muted, 9.5);
                                paint_text(window, cx, &format!("{:.3}", mmax), ox + w - pad_r + 4.0, sub_top + 2.0, muted, 9.5);
                                paint_text(window, cx, &format!("{:.3}", -mmax), ox + w - pad_r + 4.0, sub_top + sub_h - 12.0, muted, 9.5);
                            }
                            KlineSub::Kdj => {
                                let lo = -20.0_f32;
                                let hi = 120.0_f32;
                                let y_sub = |v: f64| sub_top + sub_h * (1.0 - ((v.clamp(lo as f64, hi as f64) - lo as f64) / (hi - lo) as f64) as f32);
                                for g in [20.0, 50.0, 80.0] {
                                    let y = y_sub(g);
                                    thin_h(window, inner_left, y, inner_w, grid, 0.8);
                                }
                                dot_line(window, line_path(&k, |i| x_of(i), |v| y_sub(v), 1.2), c5);
                                dot_line(window, line_path(&d, |i| x_of(i), |v| y_sub(v), 1.2), c10);
                                dot_line(window, line_path(&j, |i| x_of(i), |v| y_sub(v), 1.2), c20);
                                paint_text(window, cx, "KDJ", inner_left + 2.0, sub_top - 1.0, muted, 9.5);
                            }
                            KlineSub::Rsi => {
                                let y_sub = |v: f64| sub_top + sub_h * (1.0 - (v.clamp(0.0, 100.0) / 100.0) as f32);
                                for g in [30.0, 50.0, 70.0] {
                                    let y = y_sub(g);
                                    thin_h(window, inner_left, y, inner_w, grid, 0.8);
                                }
                                dot_line(window, line_path(&rsi6, |i| x_of(i), |v| y_sub(v), 1.2), c5);
                                dot_line(window, line_path(&rsi14, |i| x_of(i), |v| y_sub(v), 1.2), c10);
                                paint_text(window, cx, "RSI", inner_left + 2.0, sub_top - 1.0, muted, 9.5);
                            }
                            KlineSub::Vol => {}
                        }
                    }
                    // 收盘价标签
                    if let Some(last) = bars.last() {
                        let y = y_of(last.close).clamp(price_top, price_top + price_h - 14.0);
                        let mut chip = rgb(accent);
                        chip.a = 0.95;
                        window.paint_quad(gpui::quad(
                            Bounds { origin: point(px(ox + w - pad_r + 2.0), px(y - 1.0)), size: size(px(pad_r - 4.0), px(16.0)) },
                            px(3.), chip, px(0.), gpui::transparent_black(), BorderStyle::Solid,
                        ));
                        paint_text(window, cx, &format!("{:.2}", last.close), ox + w - pad_r + 5.0, y + 1.0, 0xFFFFFF, 10.0);
                    }

                    // 用户画线（趋势线 / 水平线 / 斐波那契 / 矩形 / 文字）
                    {
                        let x_draw = |bar: f64| ox + pad_l + inner_w * (((bar - start as f64) as f32 + 0.5) / n as f32);
                        let mut paint_one = |d: &ChartDrawing, ghost: bool| {
                            let alpha = if ghost { 0.55 } else { 1.0 };
                            let x1 = x_draw(d.a_bar).clamp(inner_left, inner_left + inner_w);
                            let x2 = x_draw(d.b_bar).clamp(inner_left, inner_left + inner_w);
                            let y1 = y_of(d.a_price);
                            let y2 = y_of(d.b_price);
                            let draw_color = |base: u32, a: f32| -> gpui::Rgba {
                                let mut c = rgb(base);
                                c.a = a * alpha;
                                c
                            };
                            match d.kind {
                                ChartDrawingKind::Trend => {
                                    let mut b = PathBuilder::stroke(px(1.6));
                                    b.move_to(point(px(x1), px(y1)));
                                    b.line_to(point(px(x2), px(y2)));
                                    if let Ok(path) = b.build() {
                                        window.paint_path(path, draw_color(accent, 0.95));
                                    }
                                    for (px0, py0) in [(x1, y1), (x2, y2)] {
                                        window.paint_quad(gpui::quad(
                                            Bounds { origin: point(px(px0 - 3.0), px(py0 - 3.0)), size: size(px(6.0), px(6.0)) },
                                            px(3.), draw_color(accent, 0.95), px(0.), gpui::transparent_black(), BorderStyle::Solid,
                                        ));
                                    }
                                }
                                ChartDrawingKind::HLine => {
                                    let y = y1;
                                    thin_h(window, inner_left, y, inner_w, accent, 0.9 * alpha);
                                    let label = format!("{:.2}", d.a_price);
                                    let tx = (inner_left + inner_w - 56.0).max(inner_left);
                                    paint_text(window, cx, &label, tx, y - 13.0, accent, 9.5);
                                }
                                ChartDrawingKind::Rect => {
                                    let rx = x1.min(x2);
                                    let ry = y1.min(y2);
                                    let rw = (x1 - x2).abs().max(1.0);
                                    let rh = (y1 - y2).abs().max(1.0);
                                    window.paint_quad(gpui::quad(
                                        Bounds { origin: point(px(rx), px(ry)), size: size(px(rw), px(rh)) },
                                        px(2.), draw_color(accent, 0.12), px(1.0), draw_color(accent, 0.8), BorderStyle::Solid,
                                    ));
                                }
                                ChartDrawingKind::Fib => {
                                    let top_p = d.a_price.max(d.b_price);
                                    let bot_p = d.a_price.min(d.b_price);
                                    let rx = x1.min(x2);
                                    let rw = (x1 - x2).abs().max(1.0);
                                    let levels = [0.0_f64, 0.236, 0.382, 0.5, 0.618, 0.786, 1.0];
                                    for lvl in levels {
                                        let price = top_p - (top_p - bot_p) * lvl;
                                        let y = y_of(price);
                                        let c = if (lvl - 0.618).abs() < 0.001 || (lvl - 0.382).abs() < 0.001 { c5 } else { c10 };
                                        thin_h(window, rx, y, rw, c, 0.8 * alpha);
                                        let label = format!("{:.1}%  {:.2}", lvl * 100.0, price);
                                        let tx = (rx + rw + 4.0).min(ox + w - pad_r - 62.0);
                                        paint_text(window, cx, &label, tx.max(inner_left), y - 12.0, c, 9.0);
                                    }
                                    thin_v(window, rx, y1.min(y2), (y1 - y2).abs().max(1.0), c10, 0.5 * alpha);
                                    thin_v(window, rx + rw, y1.min(y2), (y1 - y2).abs().max(1.0), c10, 0.5 * alpha);
                                }
                                ChartDrawingKind::Text => {
                                    let label = if d.text.is_empty() { "标注".to_string() } else { d.text.clone() };
                                    let w_txt = 14.0 + label.chars().count() as f32 * 12.0;
                                    window.paint_quad(gpui::quad(
                                        Bounds { origin: point(px(x1 + 4.0), px(y1 - 18.0)), size: size(px(w_txt), px(18.0)) },
                                        px(3.), draw_color(c5, 0.16), px(1.0), draw_color(c5, 0.7), BorderStyle::Solid,
                                    ));
                                    paint_text(window, cx, &label, x1 + 8.0, y1 - 16.0, c5, 10.0);
                                }
                            }
                        };
                        for d in &drawings {
                            paint_one(d, false);
                        }
                        if let Some(d) = &draft {
                            paint_one(d, true);
                        }
                        let _ = (geom_pmin, geom_pmax, geom_price_top, geom_price_h);
                    }

                    // 十字光标 + OHLC 浮窗
                    if let Some(hi) = hover {
                        if hi < n {
                            let x = x_of(hi);
                            let b = &bars[hi];
                            let y = y_of(b.close).clamp(price_top, price_top + price_h);
                            let y_end = if has_sub { sub_top + sub_h } else { vol_top + vol_h };
                            thin_v(window, x, price_top, y_end - price_top, accent, 0.75);
                            thin_h(window, inner_left, y, inner_w, accent, 0.55);
                            // 价格轴光标标签
                            let mut pc = rgb(accent);
                            pc.a = 0.92;
                            window.paint_quad(gpui::quad(
                                Bounds { origin: point(px(ox + w - pad_r + 2.0), px(y - 8.0)), size: size(px(pad_r - 4.0), px(15.0)) },
                                px(3.), pc, px(0.), gpui::transparent_black(), BorderStyle::Solid,
                            ));
                            paint_text(window, cx, &format!("{:.2}", b.close), ox + w - pad_r + 4.0, y - 7.0, 0xFFFFFF, 9.5);
                            let date = short_date_label(&b.date);
                            let dx = (x - 30.0).clamp(inner_left, ox + w - pad_r - 76.0);
                            let mut chip = rgb(accent);
                            chip.a = 0.92;
                            window.paint_quad(gpui::quad(
                                Bounds { origin: point(px(dx), px(oy + h - pad_b + 1.0)), size: size(px(72.0), px(16.0)) },
                                px(3.), chip, px(0.), gpui::transparent_black(), BorderStyle::Solid,
                            ));
                            paint_text(window, cx, &date, dx + 3.0, oy + h - pad_b + 2.0, 0xFFFFFF, 9.5);
                            // OHLC 浮窗
                            let pw = 132.0f32;
                            let ph = 86.0f32;
                            let px0 = if x > ox + w * 0.55 { inner_left + 8.0 } else { ox + w - pad_r - pw - 6.0 };
                            let py0 = price_top + 6.0;
                            let mut pbg = rgb(panel_bg);
                            pbg.a = 0.94;
                            window.paint_quad(gpui::quad(
                                Bounds { origin: point(px(px0), px(py0)), size: size(px(pw), px(ph)) },
                                px(4.), pbg, px(1.0), rgb(panel_border), BorderStyle::Solid,
                            ));
                            let chg = if b.open > 0.0 { (b.close / b.open - 1.0) * 100.0 } else { 0.0 };
                            let chg_color = if b.close >= b.open { up } else { down };
                            paint_text(window, cx, &b.date, px0 + 8.0, py0 + 5.0, text_color, 10.0);
                            paint_text(window, cx, &format!("开 {:.2}  高 {:.2}", b.open, b.high), px0 + 8.0, py0 + 20.0, muted, 9.5);
                            paint_text(window, cx, &format!("低 {:.2}  收 {:.2}", b.low, b.close), px0 + 8.0, py0 + 33.0, muted, 9.5);
                            paint_text(window, cx, &format!("涨跌 {:+.2}%", chg), px0 + 8.0, py0 + 46.0, chg_color, 9.5);
                            paint_text(window, cx, &format!("量 {:.0} 手", b.volume / 100.0), px0 + 8.0, py0 + 59.0, muted, 9.5);
                            paint_text(window, cx, &format!("额 {:.2} 亿", b.amount / 1e8), px0 + 8.0, py0 + 72.0, muted, 9.5);
                        }
                    }
                    let _ = text;
                },
            )
            .size_full(),
        )
}
