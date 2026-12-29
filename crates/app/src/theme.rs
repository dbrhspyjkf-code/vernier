//! 浅色 / 深色双主题。所有界面颜色仅从 Theme 取值，切换主题即时生效。
//! 设计令牌：深色底 #0B0E14 / 面板 #121722 / 边框 #1E2635 / 主色 #3E7BFA / 涨 #E5484D / 跌 #30A46C。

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
            bg: 0x0B0E14,
            surface: 0x121722,
            surface2: 0x18202E,
            surface3: 0x222C3D,
            sidebar: 0x0C1018,
            topbar: 0x0C1018,
            border: 0x1E2635,
            border_soft: 0x171F2C,
            row_alt: 0x141B27,
            text: 0xE6EAF2,
            muted: 0x8B94A7,
            faint: 0x5C667A,
            accent: 0x3E7BFA,
            accent_hover: 0x5A90FF,
            accent2: 0x22D3EE,
            accent_soft: 0x14264A,
            accent_text: 0x9EC0FF,
            up: 0xE5484D,
            up_soft: 0x371A1F,
            down: 0x30A46C,
            down_soft: 0x103024,
            warn: 0xF5A524,
            good: 0x30A46C,
            grid: 0x1A2231,
            ma5: 0xF5A524,
            ma10: 0x5B9DFF,
            ma20: 0xB58CFF,
            ma60: 0x30A46C,
            chart_bg: 0x0E131C,
        }
    }

    pub fn light() -> Self {
        Self {
            bg: 0xF5F7FB,
            surface: 0xFFFFFF,
            surface2: 0xF0F4FA,
            surface3: 0xE4EBF5,
            sidebar: 0xFFFFFF,
            topbar: 0xFFFFFF,
            border: 0xDCE3EE,
            border_soft: 0xE9EFF7,
            row_alt: 0xF7F9FC,
            text: 0x0F172A,
            muted: 0x5F6B7E,
            faint: 0x98A2B3,
            accent: 0x3E7BFA,
            accent_hover: 0x2F68E0,
            accent2: 0x0891B2,
            accent_soft: 0xEAF1FF,
            accent_text: 0x2B5FD0,
            up: 0xD93036,
            up_soft: 0xFDECEE,
            down: 0x1E8E5A,
            down_soft: 0xE3F5EC,
            warn: 0xB45309,
            good: 0x1E8E5A,
            grid: 0xE6ECF4,
            ma5: 0xD97706,
            ma10: 0x2563EB,
            ma20: 0x7C3AED,
            ma60: 0x059669,
            chart_bg: 0xFAFBFD,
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
        [self.accent, self.up, self.down, self.warn, self.ma20, self.ma10]
    }
}

impl gpui::Global for ThemeGlobal {}

/// 供子实体（输入框）读取当前主题的全局值。
#[derive(Clone, Copy, Debug)]
pub struct ThemeGlobal(pub Theme);
