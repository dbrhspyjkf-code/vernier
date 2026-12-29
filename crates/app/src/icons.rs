//! Lucide 风格线性图标：统一 24 网格、1.5px 描边、currentColor 由主题传入。
//! 使用 canvas 直接绘制，避免外部字体/图片资源，任意 DPI 下保持清晰。

use crate::theme::Theme;
use gpui::prelude::*;
use gpui::{canvas, div, point, px, rgb, Div, PathBuilder};

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Grid,
    Candle,
    News,
    Filter,
    Bot,
    Users,
    Search,
    Flask,
    Refresh,
    Bell,
    Wallet,
    Settings,
    Sun,
    Moon,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    Star,
    TrendingUp,
    TrendingDown,
    Sparkles,
    Clock,
    Database,
    Activity,
    Download,
    Upload,
    Play,
    Check,
    X,
    Plus,
    Copy,
    External,
    AlertTriangle,
    Info,
    Wifi,
    Zap,
    PieChart,
    BarChart,
    PanelLeft,
    Flame,
    Telescope,
    CircleCheck,
    Circle,
    ArrowUp,
    ArrowDown,
    Keyboard,
    Target,
    TrendLine,
    HLine,
    Fib,
    Rect,
    Eraser,
    Pencil,
    Send,
    Stop,
    Columns,
    Trash,
}

fn deg_points(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, segs: usize) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let a = a0 + (a1 - a0) * i as f32 / segs as f32;
        let rad = a.to_radians();
        out.push((cx + r * rad.cos(), cy + r * rad.sin()));
    }
    out
}

fn draw(b: &mut PathBuilder, ox: f32, oy: f32, s: f32, pts: &[(f32, f32)], close: bool) {
    if pts.is_empty() {
        return;
    }
    b.move_to(point(px(ox + pts[0].0 * s), px(oy + pts[0].1 * s)));
    for p in &pts[1..] {
        b.line_to(point(px(ox + p.0 * s), px(oy + p.1 * s)));
    }
    if close {
        b.close();
    }
}

fn seg(b: &mut PathBuilder, ox: f32, oy: f32, s: f32, x1: f32, y1: f32, x2: f32, y2: f32) {
    draw(b, ox, oy, s, &[(x1, y1), (x2, y2)], false);
}

fn rect(b: &mut PathBuilder, ox: f32, oy: f32, s: f32, x: f32, y: f32, w: f32, h: f32) {
    draw(b, ox, oy, s, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], true);
}

fn circle(b: &mut PathBuilder, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, r: f32) {
    let pts = deg_points(cx, cy, r, 0.0, 360.0, 20);
    draw(b, ox, oy, s, &pts, true);
}

/// 渲染一个线性图标。`size` 为像素边长（建议 14 / 16 / 18）。
pub fn icon(_t: Theme, kind: Icon, size: f32, color: u32) -> Div {
    let s = size / 24.0;
    let stroke = px((1.5 * s).max(1.0));
    div().w(px(size)).h(px(size)).flex_none().child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| {
                let ox = f32::from(bounds.origin.x);
                let oy = f32::from(bounds.origin.y);
                let mut b = PathBuilder::stroke(stroke);
                match kind {
                    Icon::Grid => {
                        rect(&mut b, ox, oy, s, 3.0, 3.0, 7.0, 7.0);
                        rect(&mut b, ox, oy, s, 14.0, 3.0, 7.0, 7.0);
                        rect(&mut b, ox, oy, s, 3.0, 14.0, 7.0, 7.0);
                        rect(&mut b, ox, oy, s, 14.0, 14.0, 7.0, 7.0);
                    }
                    Icon::Candle => {
                        seg(&mut b, ox, oy, s, 7.0, 3.0, 7.0, 7.5);
                        rect(&mut b, ox, oy, s, 4.5, 7.5, 5.0, 7.5);
                        seg(&mut b, ox, oy, s, 7.0, 15.0, 7.0, 21.0);
                        seg(&mut b, ox, oy, s, 17.0, 2.0, 17.0, 5.5);
                        rect(&mut b, ox, oy, s, 14.5, 5.5, 5.0, 8.5);
                        seg(&mut b, ox, oy, s, 17.0, 14.0, 17.0, 19.0);
                    }
                    Icon::News => {
                        rect(&mut b, ox, oy, s, 4.0, 5.0, 16.0, 14.0);
                        seg(&mut b, ox, oy, s, 8.0, 9.0, 16.0, 9.0);
                        seg(&mut b, ox, oy, s, 8.0, 12.5, 16.0, 12.5);
                        seg(&mut b, ox, oy, s, 8.0, 16.0, 13.0, 16.0);
                    }
                    Icon::Filter => {
                        draw(&mut b, ox, oy, s, &[(4.0, 5.0), (20.0, 5.0), (14.0, 12.0), (14.0, 19.0), (10.0, 17.0), (10.0, 12.0)], true);
                    }
                    Icon::Bot => {
                        rect(&mut b, ox, oy, s, 4.0, 8.0, 16.0, 10.0);
                        seg(&mut b, ox, oy, s, 12.0, 4.0, 12.0, 8.0);
                        circle(&mut b, ox, oy, s, 12.0, 3.5, 0.8);
                        seg(&mut b, ox, oy, s, 9.0, 12.5, 9.0, 13.5);
                        seg(&mut b, ox, oy, s, 15.0, 12.5, 15.0, 13.5);
                        seg(&mut b, ox, oy, s, 8.0, 18.0, 8.0, 21.0);
                        seg(&mut b, ox, oy, s, 16.0, 18.0, 16.0, 21.0);
                    }
                    Icon::Users => {
                        circle(&mut b, ox, oy, s, 9.0, 8.0, 3.2);
                        draw(&mut b, ox, oy, s, &[(3.0, 20.0), (3.0, 18.0), (5.0, 15.0), (9.0, 14.0), (13.0, 15.0), (15.0, 18.0), (15.0, 20.0)], false);
                        circle(&mut b, ox, oy, s, 17.5, 9.0, 2.4);
                        draw(&mut b, ox, oy, s, &[(17.0, 14.0), (20.0, 15.0), (21.0, 18.0), (21.0, 20.0)], false);
                    }
                    Icon::Search => {
                        circle(&mut b, ox, oy, s, 11.0, 11.0, 6.0);
                        seg(&mut b, ox, oy, s, 15.5, 15.5, 20.0, 20.0);
                    }
                    Icon::Flask => {
                        seg(&mut b, ox, oy, s, 9.0, 3.0, 15.0, 3.0);
                        seg(&mut b, ox, oy, s, 10.0, 3.0, 10.0, 9.0);
                        draw(&mut b, ox, oy, s, &[(10.0, 9.0), (4.0, 19.0), (4.5, 20.5), (19.5, 20.5), (20.0, 19.0), (14.0, 9.0), (14.0, 3.0)], false);
                        seg(&mut b, ox, oy, s, 7.5, 15.0, 16.5, 15.0);
                    }
                    Icon::Refresh => {
                        let pts = deg_points(12.0, 12.0, 8.0, -60.0, 240.0, 18);
                        draw(&mut b, ox, oy, s, &pts, false);
                        draw(&mut b, ox, oy, s, &[(13.5, 4.0), (16.0, 7.0), (12.5, 8.0)], false);
                    }
                    Icon::Bell => {
                        draw(&mut b, ox, oy, s, &[(6.0, 16.0), (6.0, 10.0), (7.5, 6.5), (12.0, 5.0), (16.5, 6.5), (18.0, 10.0), (18.0, 16.0)], false);
                        seg(&mut b, ox, oy, s, 4.0, 16.0, 20.0, 16.0);
                        draw(&mut b, ox, oy, s, &[(10.0, 19.0), (12.0, 20.5), (14.0, 19.0)], false);
                        seg(&mut b, ox, oy, s, 12.0, 3.0, 12.0, 5.0);
                    }
                    Icon::Wallet => {
                        rect(&mut b, ox, oy, s, 3.0, 6.0, 18.0, 14.0);
                        draw(&mut b, ox, oy, s, &[(3.0, 10.0), (21.0, 10.0)], false);
                        circle(&mut b, ox, oy, s, 17.0, 15.0, 1.2);
                    }
                    Icon::Settings => {
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 3.2);
                        for i in 0..8 {
                            let a = (i as f32 * 45.0).to_radians();
                            seg(&mut b, ox, oy, s, 12.0 + 5.2 * a.cos(), 12.0 + 5.2 * a.sin(), 12.0 + 7.6 * a.cos(), 12.0 + 7.6 * a.sin());
                        }
                    }
                    Icon::Sun => {
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 4.0);
                        for i in 0..8 {
                            let a = (i as f32 * 45.0).to_radians();
                            seg(&mut b, ox, oy, s, 12.0 + 6.5 * a.cos(), 12.0 + 6.5 * a.sin(), 12.0 + 9.0 * a.cos(), 12.0 + 9.0 * a.sin());
                        }
                    }
                    Icon::Moon => {
                        let outer = deg_points(12.0, 12.0, 8.0, 40.0, 320.0, 20);
                        draw(&mut b, ox, oy, s, &outer, false);
                        let inner = deg_points(15.0, 10.0, 6.2, 95.0, 260.0, 14);
                        draw(&mut b, ox, oy, s, &inner, false);
                    }
                    Icon::ChevronLeft => draw(&mut b, ox, oy, s, &[(15.0, 5.0), (8.0, 12.0), (15.0, 19.0)], false),
                    Icon::ChevronRight => draw(&mut b, ox, oy, s, &[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)], false),
                    Icon::ChevronDown => draw(&mut b, ox, oy, s, &[(5.0, 9.0), (12.0, 16.0), (19.0, 9.0)], false),
                    Icon::Star => {
                        let mut pts = Vec::with_capacity(10);
                        for i in 0..10 {
                            let r = if i % 2 == 0 { 8.2 } else { 3.6 };
                            let a = (-90.0 + i as f32 * 36.0).to_radians();
                            pts.push((12.0 + r * a.cos(), 12.0 + r * a.sin()));
                        }
                        draw(&mut b, ox, oy, s, &pts, true);
                    }
                    Icon::TrendingUp => {
                        draw(&mut b, ox, oy, s, &[(3.0, 17.0), (9.0, 11.0), (13.0, 15.0), (21.0, 7.0)], false);
                        draw(&mut b, ox, oy, s, &[(15.0, 7.0), (21.0, 7.0), (21.0, 13.0)], false);
                    }
                    Icon::TrendingDown => {
                        draw(&mut b, ox, oy, s, &[(3.0, 7.0), (9.0, 13.0), (13.0, 9.0), (21.0, 17.0)], false);
                        draw(&mut b, ox, oy, s, &[(15.0, 17.0), (21.0, 17.0), (21.0, 11.0)], false);
                    }
                    Icon::Sparkles => {
                        let star = |cx: f32, cy: f32, r: f32| -> Vec<(f32, f32)> {
                            vec![(cx, cy - r), (cx + r * 0.28, cy - r * 0.28), (cx + r, cy), (cx + r * 0.28, cy + r * 0.28), (cx, cy + r), (cx - r * 0.28, cy + r * 0.28), (cx - r, cy), (cx - r * 0.28, cy - r * 0.28)]
                        };
                        draw(&mut b, ox, oy, s, &star(10.0, 10.0, 7.0), true);
                        draw(&mut b, ox, oy, s, &star(18.0, 17.0, 3.6), true);
                    }
                    Icon::Clock => {
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 8.5);
                        draw(&mut b, ox, oy, s, &[(12.0, 7.0), (12.0, 12.0), (15.5, 14.0)], false);
                    }
                    Icon::Database => {
                        let top = deg_points(12.0, 6.0, 8.0, 0.0, 360.0, 20);
                        draw(&mut b, ox, oy, s, &top, true);
                        seg(&mut b, ox, oy, s, 4.0, 6.0, 4.0, 18.0);
                        seg(&mut b, ox, oy, s, 20.0, 6.0, 20.0, 18.0);
                        let bottom = deg_points(12.0, 18.0, 8.0, 0.0, 180.0, 10);
                        draw(&mut b, ox, oy, s, &bottom, false);
                        let mid = deg_points(12.0, 12.0, 8.0, 0.0, 180.0, 10);
                        draw(&mut b, ox, oy, s, &mid, false);
                    }
                    Icon::Activity => draw(&mut b, ox, oy, s, &[(3.0, 12.0), (7.0, 12.0), (9.5, 5.0), (13.5, 19.0), (16.0, 12.0), (21.0, 12.0)], false),
                    Icon::Download => {
                        seg(&mut b, ox, oy, s, 12.0, 3.0, 12.0, 15.0);
                        draw(&mut b, ox, oy, s, &[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)], false);
                        seg(&mut b, ox, oy, s, 4.0, 20.0, 20.0, 20.0);
                    }
                    Icon::Upload => {
                        seg(&mut b, ox, oy, s, 12.0, 16.0, 12.0, 4.0);
                        draw(&mut b, ox, oy, s, &[(7.0, 9.0), (12.0, 4.0), (17.0, 9.0)], false);
                        seg(&mut b, ox, oy, s, 4.0, 20.0, 20.0, 20.0);
                    }
                    Icon::Play => draw(&mut b, ox, oy, s, &[(7.0, 4.0), (19.0, 12.0), (7.0, 20.0)], true),
                    Icon::Check => draw(&mut b, ox, oy, s, &[(4.0, 12.5), (9.5, 18.0), (20.0, 6.0)], false),
                    Icon::X => {
                        seg(&mut b, ox, oy, s, 5.0, 5.0, 19.0, 19.0);
                        seg(&mut b, ox, oy, s, 19.0, 5.0, 5.0, 19.0);
                    }
                    Icon::Plus => {
                        seg(&mut b, ox, oy, s, 12.0, 5.0, 12.0, 19.0);
                        seg(&mut b, ox, oy, s, 5.0, 12.0, 19.0, 12.0);
                    }
                    Icon::Copy => {
                        rect(&mut b, ox, oy, s, 9.0, 9.0, 11.0, 11.0);
                        draw(&mut b, ox, oy, s, &[(5.0, 15.0), (4.0, 15.0), (4.0, 4.0), (15.0, 4.0), (15.0, 5.0)], false);
                    }
                    Icon::External => {
                        draw(&mut b, ox, oy, s, &[(9.0, 5.0), (5.0, 5.0), (5.0, 19.0), (19.0, 19.0), (19.0, 15.0)], false);
                        seg(&mut b, ox, oy, s, 12.0, 12.0, 20.0, 4.0);
                        draw(&mut b, ox, oy, s, &[(14.0, 4.0), (20.0, 4.0), (20.0, 10.0)], false);
                    }
                    Icon::AlertTriangle => {
                        draw(&mut b, ox, oy, s, &[(12.0, 3.0), (22.0, 20.0), (2.0, 20.0)], true);
                        seg(&mut b, ox, oy, s, 12.0, 9.0, 12.0, 14.0);
                        seg(&mut b, ox, oy, s, 12.0, 17.0, 12.0, 17.2);
                    }
                    Icon::Info => {
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 8.5);
                        seg(&mut b, ox, oy, s, 12.0, 11.0, 12.0, 16.0);
                        seg(&mut b, ox, oy, s, 12.0, 7.5, 12.0, 7.8);
                    }
                    Icon::Wifi => {
                        let a1 = deg_points(12.0, 18.0, 4.0, -135.0, -45.0, 8);
                        draw(&mut b, ox, oy, s, &a1, false);
                        let a2 = deg_points(12.0, 18.0, 8.5, -135.0, -45.0, 12);
                        draw(&mut b, ox, oy, s, &a2, false);
                        let a3 = deg_points(12.0, 18.0, 13.0, -135.0, -45.0, 14);
                        draw(&mut b, ox, oy, s, &a3, false);
                        seg(&mut b, ox, oy, s, 12.0, 18.0, 12.0, 18.2);
                    }
                    Icon::Zap => {
                        draw(&mut b, ox, oy, s, &[(13.0, 2.0), (4.0, 14.0), (11.0, 14.0), (10.0, 22.0), (20.0, 10.0), (13.0, 10.0)], true);
                    }
                    Icon::PieChart => {
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 8.5);
                        draw(&mut b, ox, oy, s, &[(12.0, 12.0), (12.0, 3.5)], false);
                        draw(&mut b, ox, oy, s, &[(12.0, 12.0), (19.5, 16.0)], false);
                    }
                    Icon::BarChart => {
                        seg(&mut b, ox, oy, s, 4.0, 20.0, 20.0, 20.0);
                        seg(&mut b, ox, oy, s, 7.0, 20.0, 7.0, 13.0);
                        seg(&mut b, ox, oy, s, 12.0, 20.0, 12.0, 7.0);
                        seg(&mut b, ox, oy, s, 17.0, 20.0, 17.0, 11.0);
                    }
                    Icon::PanelLeft => {
                        rect(&mut b, ox, oy, s, 3.0, 4.0, 18.0, 16.0);
                        seg(&mut b, ox, oy, s, 9.0, 4.0, 9.0, 20.0);
                    }
                    Icon::Flame => {
                        draw(&mut b, ox, oy, s, &[(12.0, 3.0), (15.0, 7.0), (18.0, 9.5), (19.0, 14.0), (17.0, 18.0), (12.0, 21.0), (7.0, 18.0), (5.0, 14.0), (6.0, 10.0), (9.0, 11.0), (9.5, 7.0)], true);
                    }
                    Icon::Telescope => {
                        draw(&mut b, ox, oy, s, &[(4.0, 15.0), (20.0, 5.0), (21.0, 8.0), (5.0, 18.0)], true);
                        seg(&mut b, ox, oy, s, 10.0, 14.0, 13.0, 20.0);
                        seg(&mut b, ox, oy, s, 10.0, 20.0, 16.0, 20.0);
                    }
                    Icon::CircleCheck => {
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 8.5);
                        draw(&mut b, ox, oy, s, &[(8.0, 12.0), (11.0, 15.0), (16.5, 9.0)], false);
                    }
                    Icon::Circle => {
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 7.5);
                    }
                    Icon::ArrowUp => draw(&mut b, ox, oy, s, &[(12.0, 5.0), (19.0, 12.0), (15.0, 12.0), (15.0, 19.0), (9.0, 19.0), (9.0, 12.0), (5.0, 12.0)], true),
                    Icon::ArrowDown => draw(&mut b, ox, oy, s, &[(12.0, 19.0), (19.0, 12.0), (15.0, 12.0), (15.0, 5.0), (9.0, 5.0), (9.0, 12.0), (5.0, 12.0)], true),
                    Icon::Keyboard => {
                        rect(&mut b, ox, oy, s, 2.5, 6.0, 19.0, 12.0);
                        seg(&mut b, ox, oy, s, 6.0, 10.0, 6.1, 10.0);
                        seg(&mut b, ox, oy, s, 10.0, 10.0, 10.1, 10.0);
                        seg(&mut b, ox, oy, s, 14.0, 10.0, 14.1, 10.0);
                        seg(&mut b, ox, oy, s, 18.0, 10.0, 18.1, 10.0);
                        seg(&mut b, ox, oy, s, 8.0, 14.0, 16.0, 14.0);
                    }
                    Icon::Target => {
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 8.5);
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 4.8);
                        seg(&mut b, ox, oy, s, 12.0, 12.0, 12.0, 12.2);
                    }
                    Icon::TrendLine => {
                        seg(&mut b, ox, oy, s, 3.5, 17.5, 9.0, 12.0);
                        seg(&mut b, ox, oy, s, 9.0, 12.0, 12.5, 15.5);
                        seg(&mut b, ox, oy, s, 12.5, 15.5, 19.5, 8.0);
                        draw(&mut b, ox, oy, s, &[(15.0, 8.0), (19.5, 8.0), (19.5, 12.5)], false);
                    }
                    Icon::HLine => {
                        seg(&mut b, ox, oy, s, 3.0, 12.0, 21.0, 12.0);
                        circle(&mut b, ox, oy, s, 12.0, 12.0, 2.0);
                    }
                    Icon::Fib => {
                        for y in [5.0, 9.5, 14.0, 18.5] {
                            seg(&mut b, ox, oy, s, 4.0, y, 20.0, y);
                        }
                        seg(&mut b, ox, oy, s, 7.0, 3.0, 7.0, 21.0);
                    }
                    Icon::Rect => rect(&mut b, ox, oy, s, 4.0, 6.0, 16.0, 12.0),
                    Icon::Eraser => {
                        seg(&mut b, ox, oy, s, 7.0, 20.0, 20.0, 20.0);
                        draw(&mut b, ox, oy, s, &[(5.5, 15.5), (14.0, 7.0), (18.5, 11.5), (12.5, 17.5), (8.0, 17.5)], true);
                    }
                    Icon::Pencil => {
                        draw(&mut b, ox, oy, s, &[(16.5, 4.5), (19.5, 7.5), (8.0, 19.0), (4.0, 20.0), (5.0, 16.0)], true);
                        seg(&mut b, ox, oy, s, 14.5, 6.5, 17.5, 9.5);
                    }
                    Icon::Send => {
                        draw(&mut b, ox, oy, s, &[(21.0, 3.0), (10.5, 13.5), (21.0, 3.0), (14.2, 21.0), (10.5, 13.5), (3.0, 9.8)], false);
                    }
                    Icon::Stop => rect(&mut b, ox, oy, s, 6.0, 6.0, 12.0, 12.0),
                    Icon::Columns => {
                        rect(&mut b, ox, oy, s, 3.5, 4.0, 5.0, 16.0);
                        rect(&mut b, ox, oy, s, 9.5, 4.0, 5.0, 16.0);
                        rect(&mut b, ox, oy, s, 15.5, 4.0, 5.0, 16.0);
                    }
                    Icon::Trash => {
                        seg(&mut b, ox, oy, s, 4.0, 7.0, 20.0, 7.0);
                        draw(&mut b, ox, oy, s, &[(9.5, 7.0), (9.5, 4.0), (14.5, 4.0), (14.5, 7.0)], false);
                        draw(&mut b, ox, oy, s, &[(6.5, 7.0), (7.5, 20.0), (16.5, 20.0), (17.5, 7.0)], false);
                        seg(&mut b, ox, oy, s, 10.0, 11.0, 10.0, 17.0);
                        seg(&mut b, ox, oy, s, 14.0, 11.0, 14.0, 17.0);
                    }
                }
                if let Ok(path) = b.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}

/// 实心小三角（涨跌方向），避免 emoji。
pub fn triangle(up: bool, size: f32, color: u32) -> Div {
    let s = size;
    div().w(px(size)).h(px(size)).flex_none().child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| {
                let ox = f32::from(bounds.origin.x);
                let oy = f32::from(bounds.origin.y);
                let mut b = PathBuilder::fill();
                if up {
                    b.move_to(point(px(ox + s * 0.5), px(oy + s * 0.22)));
                    b.line_to(point(px(ox + s * 0.88), px(oy + s * 0.78)));
                    b.line_to(point(px(ox + s * 0.12), px(oy + s * 0.78)));
                } else {
                    b.move_to(point(px(ox + s * 0.5), px(oy + s * 0.78)));
                    b.line_to(point(px(ox + s * 0.88), px(oy + s * 0.22)));
                    b.line_to(point(px(ox + s * 0.12), px(oy + s * 0.22)));
                }
                b.close();
                if let Ok(path) = b.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}
