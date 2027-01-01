//! 浅色 / 深色双主题。所有界面颜色仅从 Theme 取值，切换主题即时生效。
//! 设计令牌对齐 Vernier UI 原型：默认浅色（#EDF0F5 底 / #FFFFFF 卡 / #1B66E8 主色 / 涨 #D92D3A / 跌 #07856F），深色为可选主题。

use gpui::{Pixels, px};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub bg: u32,
    pub surface: u32,
    pub surface2: u32,
    pub surface3: u32,
    pub sidebar: u32,
    pub topbar: u32,
    pub border: u32,
    pub border_soft: u32,
    pub row_alt: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub accent2: u32,
    pub accent_soft: u32,
    pub accent_text: u32,
    pub up: u32,
    pub up_soft: u32,
    pub down: u32,
    pub down_soft: u32,
    pub warn: u32,
    pub good: u32,
    pub grid: u32,
    pub ma5: u32,
    pub ma10: u32,
    pub ma20: u32,
    pub ma60: u32,
    pub chart_bg: u32,
    /// 字体大小档位系数（设置 → 外观 → 字体大小），所有界面字号经 `fs()` 按它换算。
    pub font_scale: f32,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            bg: 0x0B0E14,
            surface: 0x111722,
            surface2: 0x151D2B,
            surface3: 0x1A2436,
            sidebar: 0x0D121C,
            topbar: 0x0D121C,
            border: 0x1E2939,
            border_soft: 0x18222F,
            row_alt: 0x131A27,
            text: 0xE8EEF7,
            muted: 0x9AA9BE,
            faint: 0x61718A,
            accent: 0x2F7CF6,
            accent_hover: 0x3D84F5,
            accent2: 0x22C3D6,
            accent_soft: 0x14264A,
            accent_text: 0x7DB2FF,
            up: 0xF23645,
            up_soft: 0x2E171C,
            down: 0x0BB39A,
            down_soft: 0x0E2A28,
            warn: 0xE8930C,
            good: 0x0BB39A,
            grid: 0x1C2739,
            ma5: 0xE8930C,
            ma10: 0x22C3D6,
            ma20: 0x9D8FFF,
            ma60: 0x3D84F5,
            chart_bg: 0x0E131C,
            font_scale: 1.0,
        }
    }

    pub fn light() -> Self {
        Self {
            bg: 0xEDF0F5,
            surface: 0xFFFFFF,
            surface2: 0xF7F9FC,
            surface3: 0xE9EFF7,
            sidebar: 0xFFFFFF,
            topbar: 0xFFFFFF,
            border: 0xE1E8F1,
            border_soft: 0xEDF1F7,
            row_alt: 0xF7F9FC,
            text: 0x131722,
            muted: 0x4C5A6E,
            faint: 0x8494AB,
            accent: 0x1B66E8,
            accent_hover: 0x1A5AD0,
            accent2: 0x0E9DB5,
            accent_soft: 0xE8F1FF,
            accent_text: 0x1B66E8,
            up: 0xD92D3A,
            up_soft: 0xFCEDEF,
            down: 0x07856F,
            down_soft: 0xE7F4F1,
            warn: 0xC77F04,
            good: 0x07856F,
            grid: 0xE6ECF5,
            ma5: 0xE7A23B,
            ma10: 0x1B66E8,
            ma20: 0x6D5DF0,
            ma60: 0x07856F,
            chart_bg: 0xFFFFFF,
            font_scale: 1.0,
        }
    }

    /// 按字体大小档位换算字号：`fs(12.)` 在"大"档下为 13.8px。
    pub fn fs(&self, base: f32) -> Pixels {
        px(base * self.font_scale)
    }

    pub fn for_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }

    pub fn is_dark(&self) -> bool {
        self.bg < 0x800000
    }

    /// 涨跌颜色（A 股：红涨绿跌）。
    pub fn change_color(&self, pct: f64) -> u32 {
        if pct > 0.0 {
            self.up
        } else if pct < 0.0 {
            self.down
        } else {
            self.muted
        }
    }

    /// 风险/状态颜色。
    pub fn risk_color(&self, level: &str) -> u32 {
        match level {
            "低" | "A" | "已验证" | "Buy" => self.good,
            "中" | "B" | "C" | "待验证" | "Hold" => self.warn,
            "高" | "D" | "F" | "被证伪" | "Sell" => self.up,
            _ => self.muted,
        }
    }

    pub fn heat_color(&self, heat: f64) -> u32 {
        if heat >= 75.0 {
            self.up
        } else if heat >= 50.0 {
            self.warn
        } else {
            self.muted
        }
    }

    pub fn palette(&self) -> [u32; 6] {
        [self.accent, self.up, self.down, self.warn, self.ma20, self.ma10]
    }
}

impl gpui::Global for ThemeGlobal {}

/// 供子实体（输入框）读取当前主题的全局值。
#[derive(Clone, Copy, Debug)]
pub struct ThemeGlobal(pub Theme);
