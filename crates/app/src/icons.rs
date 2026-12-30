//! Lucide 开源图标（ISC License）—— 直接使用官方 lucide.ttf 图标字体，保证线条与
//! 原型 HTML 中的 Lucide 24×24 图标一致。图标颜色由主题决定，任意 DPI 下矢量清晰。

use crate::theme::Theme;
use gpui::prelude::*;
use gpui::{div, px, rgb, Div};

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

impl Icon {
    /// Lucide 图标字体中的码位（与 lucide-static/font/lucide.css 一致）。
    fn glyph(self) -> char {
        let cp: u32 = match self {
            Icon::Grid => 0xE0FF,           // layout-grid
            Icon::Candle => 0xE4A8,         // chart-candlestick
            Icon::News => 0xE348,           // newspaper
            Icon::Filter => 0xE0DC,         // filter
            Icon::Bot => 0xE1BB,            // bot
            Icon::Users => 0xE1A4,          // users
            Icon::Search => 0xE151,         // search
            Icon::Flask => 0xE0D5,          // flask-conical
            Icon::Refresh => 0xE145,        // refresh-cw
            Icon::Bell => 0xE059,           // bell
            Icon::Wallet => 0xE204,         // wallet
            Icon::Settings => 0xE154,       // settings
            Icon::Sun => 0xE178,            // sun
            Icon::Moon => 0xE11E,           // moon
            Icon::ChevronLeft => 0xE06E,    // chevron-left
            Icon::ChevronRight => 0xE06F,   // chevron-right
            Icon::ChevronDown => 0xE06D,    // chevron-down
            Icon::Star => 0xE176,           // star
            Icon::TrendingUp => 0xE191,     // trending-up
            Icon::TrendingDown => 0xE190,   // trending-down
            Icon::Sparkles => 0xE412,       // sparkles
            Icon::Clock => 0xE087,          // clock
            Icon::Database => 0xE0AD,       // database
            Icon::Activity => 0xE038,       // activity
            Icon::Download => 0xE0B2,       // download
            Icon::Upload => 0xE19E,         // upload
            Icon::Play => 0xE13C,           // play
            Icon::Check => 0xE06C,          // check
            Icon::X => 0xE1B2,              // x
            Icon::Plus => 0xE13D,           // plus
            Icon::Copy => 0xE09E,           // copy
            Icon::External => 0xE0B9,       // external-link
            Icon::AlertTriangle => 0xE193,  // triangle-alert
            Icon::Info => 0xE0F9,           // info
            Icon::Wifi => 0xE1AE,           // wifi
            Icon::Zap => 0xE1B4,            // zap
            Icon::PieChart => 0xE06B,       // pie-chart
            Icon::BarChart => 0xE2A3,       // chart-column
            Icon::PanelLeft => 0xE12A,      // panel-left
            Icon::Flame => 0xE0D2,          // flame
            Icon::Telescope => 0xE5C5,      // telescope
            Icon::CircleCheck => 0xE226,    // circle-check
            Icon::Circle => 0xE076,         // circle
            Icon::ArrowUp => 0xE04A,        // arrow-up
            Icon::ArrowDown => 0xE042,      // arrow-down
            Icon::Keyboard => 0xE284,       // keyboard
            Icon::Target => 0xE180,         // target
            Icon::TrendLine => 0xE191,      // trending-up
            Icon::HLine => 0xE11C,          // minus
            Icon::Fib => 0xE14B,            // ruler
            Icon::Rect => 0xE167,           // square
            Icon::Eraser => 0xE28F,         // eraser
            Icon::Pencil => 0xE1F9,         // pencil
            Icon::Send => 0xE152,           // send
            Icon::Stop => 0xE167,           // square
            Icon::Columns => 0xE099,        // columns-3
            Icon::Trash => 0xE18E,          // trash-2
        };
        char::from_u32(cp).unwrap_or('\u{25A1}')
    }
}

/// 渲染一个 Lucide 图标。`size` 为像素边长（建议 14 / 16 / 18）。
pub fn icon(_t: Theme, kind: Icon, size: f32, color: u32) -> Div {
    div()
        .w(px(size))
        .h(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .font_family("lucide")
        .text_size(px(size))
        .line_height(px(size))
        .text_color(rgb(color))
        .child(kind.glyph().to_string())
}
