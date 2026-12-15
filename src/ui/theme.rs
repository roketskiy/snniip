//! Mac-inspired micro-skeuomorphic color tokens and surface styling.

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

use crate::config::ThemeMode;

/// RGBA color helper.
#[derive(Clone, Copy, Debug)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    /// Creates an RGBA color from 0..255 sRGB bytes and float alpha.
    #[must_use]
    pub const fn rgba8(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a,
        }
    }

    /// Converts to Direct2D `D2D1_COLOR_F`.
    #[must_use]
    pub const fn to_d2d(self) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
    }

    /// Converts to Direct2D `D2D1_COLOR_F` with overridden alpha.
    #[must_use]
    pub const fn with_alpha(self, a: f32) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r,
            g: self.g,
            b: self.b,
            a,
        }
    }
}

/// Curated Mac annotation palette: Red, Orange, Yellow, Green, Blue, White/Slate.
pub const ANNOTATION_PALETTE: [Color; 6] = [
    Color::rgba8(255, 59, 48, 1.0),  // macOS Red
    Color::rgba8(255, 149, 0, 1.0),  // macOS Orange
    Color::rgba8(255, 204, 0, 1.0),  // macOS Yellow
    Color::rgba8(52, 199, 89, 1.0),  // macOS Green
    Color::rgba8(0, 122, 255, 1.0),  // macOS Accent Blue
    Color::rgba8(242, 242, 247, 1.0), // Ceramic White
];

/// Complete theme palette for Light Ceramic Frosted and Dark Translucent Glass.
#[derive(Clone, Copy, Debug)]
pub struct MacTheme {
    pub mode: ThemeMode,
    pub accent: Color,
    pub scrim: Color,
    pub glass_tint: Color,
    pub glass_top_sheen: Color,
    pub glass_bottom_tint: Color,
    pub glass_border: Color,
    pub glass_inner_highlight: Color,
    pub icon_primary: Color,
    pub icon_muted: Color,
    pub btn_hover_top: Color,
    pub btn_hover_bottom: Color,
    pub btn_active_top: Color,
    pub btn_active_bottom: Color,
    pub divider: Color,
    pub badge_bg: Color,
    pub badge_text: Color,
    pub badge_border: Color,
    pub selection_border: Color,
    pub handle_fill: Color,
    pub handle_stroke: Color,
    pub shadow_contact: Color,
    pub shadow_ambient: Color,
    pub confirm_top: Color,
    pub confirm_bottom: Color,
}

impl MacTheme {
    /// Returns the theme tokens for `mode`.
    #[must_use]
    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                mode,
                accent: Color::rgba8(0, 122, 255, 1.0),
                scrim: Color::rgba8(14, 18, 26, 0.44),
                glass_tint: Color::rgba8(248, 249, 252, 0.78),
                glass_top_sheen: Color::rgba8(255, 255, 255, 0.42),
                glass_bottom_tint: Color::rgba8(232, 236, 242, 0.25),
                glass_border: Color::rgba8(20, 24, 34, 0.16),
                glass_inner_highlight: Color::rgba8(255, 255, 255, 0.88),
                icon_primary: Color::rgba8(28, 30, 36, 0.94),
                icon_muted: Color::rgba8(110, 116, 128, 0.55),
                btn_hover_top: Color::rgba8(255, 255, 255, 0.85),
                btn_hover_bottom: Color::rgba8(232, 236, 244, 0.72),
                btn_active_top: Color::rgba8(18, 134, 255, 0.96),
                btn_active_bottom: Color::rgba8(0, 102, 230, 0.98),
                divider: Color::rgba8(20, 24, 34, 0.12),
                badge_bg: Color::rgba8(24, 26, 32, 0.82),
                badge_text: Color::rgba8(250, 250, 252, 0.96),
                badge_border: Color::rgba8(255, 255, 255, 0.18),
                selection_border: Color::rgba8(0, 122, 255, 0.96),
                handle_fill: Color::rgba8(255, 255, 255, 1.0),
                handle_stroke: Color::rgba8(0, 122, 255, 0.95),
                shadow_contact: Color::rgba8(10, 14, 24, 0.16),
                shadow_ambient: Color::rgba8(10, 14, 24, 0.14),
                confirm_top: Color::rgba8(56, 206, 94, 1.0),
                confirm_bottom: Color::rgba8(36, 174, 72, 1.0),
            },
            ThemeMode::Dark => Self {
                mode,
                accent: Color::rgba8(10, 132, 255, 1.0),
                scrim: Color::rgba8(8, 10, 16, 0.50),
                glass_tint: Color::rgba8(32, 34, 42, 0.74),
                glass_top_sheen: Color::rgba8(255, 255, 255, 0.14),
                glass_bottom_tint: Color::rgba8(18, 20, 26, 0.28),
                glass_border: Color::rgba8(255, 255, 255, 0.16),
                glass_inner_highlight: Color::rgba8(255, 255, 255, 0.32),
                icon_primary: Color::rgba8(244, 246, 250, 0.95),
                icon_muted: Color::rgba8(160, 166, 178, 0.52),
                btn_hover_top: Color::rgba8(255, 255, 255, 0.16),
                btn_hover_bottom: Color::rgba8(255, 255, 255, 0.08),
                btn_active_top: Color::rgba8(24, 140, 255, 0.96),
                btn_active_bottom: Color::rgba8(0, 108, 235, 0.98),
                divider: Color::rgba8(255, 255, 255, 0.14),
                badge_bg: Color::rgba8(22, 24, 30, 0.86),
                badge_text: Color::rgba8(245, 246, 250, 0.96),
                badge_border: Color::rgba8(255, 255, 255, 0.18),
                selection_border: Color::rgba8(10, 132, 255, 0.98),
                handle_fill: Color::rgba8(255, 255, 255, 1.0),
                handle_stroke: Color::rgba8(10, 132, 255, 0.98),
                shadow_contact: Color::rgba8(0, 0, 0, 0.28),
                shadow_ambient: Color::rgba8(0, 0, 0, 0.24),
                confirm_top: Color::rgba8(52, 211, 96, 1.0),
                confirm_bottom: Color::rgba8(32, 176, 74, 1.0),
            },
        }
    }
}
