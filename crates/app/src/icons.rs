//! Lucide icons rendered by GPUI Component `Icon` + bundled `gpui-kit-assets` SVG catalog
//! (ISC License). 24×24 viewBox, 1.5px stroke, theme-driven `currentColor` — matches the
//! icon language of the reference HTML prototype exactly.

use crate::theme::Theme;
use gpui::prelude::*;
use gpui::{px, rgb, IntoElement};
use gpui_component::Icon as GcIcon;
use gpui_kit_assets::IconName;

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
    fn name(self) -> IconName {
        match self {
            Icon::Grid => IconName::LayoutGrid,
            Icon::Candle => IconName::ChartCandlestick,
            Icon::News => IconName::Newspaper,
            Icon::Filter => IconName::Funnel,
            Icon::Bot => IconName::Bot,
            Icon::Users => IconName::Users,
            Icon::Search => IconName::Search,
            Icon::Flask => IconName::FlaskConical,
            Icon::Refresh => IconName::RefreshCw,
            Icon::Bell => IconName::Bell,
            Icon::Wallet => IconName::Wallet,
            Icon::Settings => IconName::Settings,
            Icon::Sun => IconName::Sun,
            Icon::Moon => IconName::Moon,
            Icon::ChevronLeft => IconName::ChevronLeft,
            Icon::ChevronRight => IconName::ChevronRight,
            Icon::ChevronDown => IconName::ChevronDown,
            Icon::Star => IconName::Star,
            Icon::TrendingUp => IconName::TrendingUp,
            Icon::TrendingDown => IconName::TrendingDown,
            Icon::Sparkles => IconName::Sparkles,
            Icon::Clock => IconName::Clock,
            Icon::Database => IconName::Database,
            Icon::Activity => IconName::Activity,
            Icon::Download => IconName::Download,
            Icon::Upload => IconName::Upload,
            Icon::Play => IconName::Play,
            Icon::Check => IconName::Check,
            Icon::X => IconName::X,
            Icon::Plus => IconName::Plus,
            Icon::Copy => IconName::Copy,
            Icon::External => IconName::ExternalLink,
            Icon::AlertTriangle => IconName::TriangleAlert,
            Icon::Info => IconName::Info,
            Icon::Wifi => IconName::Wifi,
            Icon::Zap => IconName::Zap,
            Icon::PieChart => IconName::ChartPie,
            Icon::BarChart => IconName::ChartColumn,
            Icon::PanelLeft => IconName::PanelLeft,
            Icon::Flame => IconName::Flame,
            Icon::Telescope => IconName::Telescope,
            Icon::CircleCheck => IconName::CircleCheck,
            Icon::Circle => IconName::Circle,
            Icon::ArrowUp => IconName::ArrowUp,
            Icon::ArrowDown => IconName::ArrowDown,
            Icon::Keyboard => IconName::Keyboard,
            Icon::Target => IconName::Target,
            Icon::TrendLine => IconName::TrendingUp,
            Icon::HLine => IconName::Minus,
            Icon::Fib => IconName::Ruler,
            Icon::Rect => IconName::Square,
            Icon::Eraser => IconName::Eraser,
            Icon::Pencil => IconName::Pencil,
            Icon::Send => IconName::Send,
            Icon::Stop => IconName::Square,
            Icon::Columns => IconName::Columns3,
            Icon::Trash => IconName::Trash,
        }
    }
}

/// Render a Lucide SVG icon via GPUI Component. `size` is the pixel edge (14 / 16 / 18).
pub fn icon(_t: Theme, kind: Icon, size: f32, color: u32) -> impl IntoElement {
    GcIcon::new(kind.name())
        .w(px(size))
        .h(px(size))
        .text_color(rgb(color))
}
