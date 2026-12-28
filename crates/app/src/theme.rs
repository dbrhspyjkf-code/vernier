//! 浅色 / 深色双主题。所有界面颜色仅从 Theme 取值，切换主题即时生效。
//! 设计语言：深色为石墨蓝黑 + 电光蓝强调色；浅色为柔和云灰 + 清透白卡片。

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
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            bg: 0x0A0E14,
            surface: 0x111720,
            surface2: 0x17202C,
            surface3: 0x202B3A,
            sidebar: 0x0C1118,
            topbar: 0x0C1118,
            border: 0x1F2A38,
            border_soft: 0x18222F,
            row_alt: 0x141C27,
            text: 0xECF2FB,
            muted: 0x8996AA,
            faint: 0x5E6B7E,
            accent: 0x4D8DFF,
            accent_hover: 0x6EA4FF,
            accent2: 0x22D3EE,
            accent_soft: 0x152B4F,
            accent_text: 0xA9C7FF,
            up: 0xF26A6A,
            up_soft: 0x351B21,
            down: 0x2FD3A0,
            down_soft: 0x103129,
            warn: 0xF6B84A,
            good: 0x2FD3A0,
            grid: 0x1C2735,
            ma5: 0xF6B84A,
            ma10: 0x60A5FA,
            ma20: 0xC084FC,
            ma60: 0x2FD3A0,
            chart_bg: 0x0E141D,
        }
    }

    pub fn light() -> Self {
        Self {
            bg: 0xF4F6FA,
            surface: 0xFFFFFF,
            surface2: 0xF1F4FA,
            surface3: 0xE6ECF5,
            sidebar: 0xFFFFFF,
            topbar: 0xFFFFFF,
            border: 0xDFE5EF,
            border_soft: 0xEBF0F7,
            row_alt: 0xF7F9FC,
            text: 0x111827,
            muted: 0x647084,
            faint: 0x9AA4B4,
            accent: 0x2563EB,
            accent_hover: 0x1D4ED8,
            accent2: 0x0891B2,
            accent_soft: 0xE8F0FF,
            accent_text: 0x1D4ED8,
            up: 0xD92D3F,
            up_soft: 0xFDECEF,
            down: 0x0E8F65,
            down_soft: 0xE1F6EE,
            warn: 0xB45309,
            good: 0x0E8F65,
            grid: 0xE8EDF5,
            ma5: 0xD97706,
            ma10: 0x2563EB,
            ma20: 0x7C3AED,
            ma60: 0x059669,
            chart_bg: 0xFBFCFE,
        }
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
        [self.accent, self.up, self.down, self.warn, self.ma20, self.ma60]
    }
}

impl gpui::Global for ThemeGlobal {}

/// 供子实体（输入框）读取当前主题的全局值。
#[derive(Clone, Copy, Debug)]
pub struct ThemeGlobal(pub Theme);
