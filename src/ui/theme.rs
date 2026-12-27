//! V2 neutral design tokens: the single source of truth for every color,
//! spacing, radius, and type size used by windowed pages.
//!
//! Surfaces step bg_deep -> bg_base -> layer_01 -> layer_02. Static grouped
//! cards are quiet trays: a 0.5px inset ring (border_muted) and zero outward
//! drop shadow. The single primary action uses the neutral bg_contrast
//! fill in both themes (never a saturated blue block).

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

use crate::config::ThemeMode;

/// RGBA color helper (0-255 sRGB bytes carried as floats).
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

    /// Converts to Direct2D D2D1_COLOR_F.
    #[must_use]
    pub const fn to_d2d(self) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
    }

    /// Converts to Direct2D D2D1_COLOR_F with overridden alpha.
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

/// Curated annotation palette (user-chosen drawing colors; content, not chrome).
pub const ANNOTATION_PALETTE: [Color; 6] = [
    Color::rgba8(255, 59, 48, 1.0),
    Color::rgba8(255, 140, 0, 1.0),
    Color::rgba8(255, 204, 0, 1.0),
    Color::rgba8(52, 199, 89, 1.0),
    Color::rgba8(0, 122, 255, 1.0),
    Color::rgba8(255, 255, 255, 1.0),
];

/// 4pt spacing whitelist (only these gaps may appear in page layouts).
#[allow(dead_code)]
pub const SP_1: f32 = 4.0;
#[allow(dead_code)]
pub const SP_2: f32 = 8.0;
pub const SP_3: f32 = 12.0;
#[allow(dead_code)]
pub const SP_4: f32 = 16.0;
pub const SP_5: f32 = 20.0;
#[allow(dead_code)]
pub const SP_6: f32 = 24.0;

/// Concentric corner radii: pane -> card -> button -> badge.
pub const RADIUS_PANE: f32 = 12.0;
pub const RADIUS_CARD: f32 = 8.0;
pub const RADIUS_BUTTON: f32 = 6.0;
#[allow(dead_code)]
pub const RADIUS_BADGE: f32 = 4.0;

/// Compact integrated titlebar height for dialog shells.
pub const TITLEBAR_H: f32 = 36.0;

/// Type scale sizes (pt). Weights stay on one step (MEDIUM) in both themes:
/// Microsoft YaHei UI snaps abruptly around weight 550, so Light/Dark title
/// weights must never straddle that jump.
pub const TYPE_PAGE_TITLE: f32 = 17.0;
pub const TYPE_SECTION: f32 = 14.0;
pub const TYPE_BODY: f32 = 13.0;
pub const TYPE_CAPTION: f32 = 12.0;
pub const TYPE_MICRO: f32 = 11.0;

/// Complete V2 token set for one theme mode (windowed pages). The full
/// ladder stays defined even where a page has no surface at that depth yet.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct UiTokens {
    pub bg_deep: Color,
    pub bg_base: Color,
    pub layer_01: Color,
    pub layer_02: Color,
    pub layer_03: Color,
    pub layer_04: Color,
    pub text_base: Color,
    pub text_muted: Color,
    pub text_faint: Color,
    pub icon_base: Color,
    pub icon_muted: Color,
    pub icon_faint: Color,
    pub border_muted: Color,
    pub border_base: Color,
    pub border_strong: Color,
    pub border_focus: Color,
    pub overlay_hover: Color,
    pub overlay_pressed: Color,
    pub primary_fill: Color,
    pub primary_fill_hover: Color,
    pub primary_fill_pressed: Color,
    pub primary_text: Color,
    pub primary_ring: Color,
    pub primary_catchlight: Color,
    pub neutral_fill: Color,
    pub neutral_fill_hover: Color,
    pub neutral_fill_pressed: Color,
    pub neutral_ring: Color,
    pub ghost_hover_fill: Color,
    pub ghost_pressed_fill: Color,
    pub danger_fg: Color,
    pub danger_hover_bg: Color,
    pub warn_fg: Color,
    pub switch_off_fill: Color,
    pub switch_on_fill: Color,
    pub switch_thumb_off: Color,
    pub switch_thumb_on: Color,
    pub segment_track_fill: Color,
    pub segment_pill_fill: Color,
    pub segment_pill_ring: Color,
    pub keycap_fill: Color,
    pub keycap_ring: Color,
    pub close_hover: Color,
    pub scrim: Color,
    pub shadow_l1: Color,
    pub shadow_thumb: Color,
}

impl UiTokens {
    /// Returns the V2 tokens for the given mode.
    #[must_use]
    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                bg_deep: Color::rgba8(250, 250, 250, 1.0),
                bg_base: Color::rgba8(255, 255, 255, 1.0),
                layer_01: Color::rgba8(250, 250, 250, 1.0),
                layer_02: Color::rgba8(242, 242, 242, 1.0),
                layer_03: Color::rgba8(238, 238, 238, 1.0),
                layer_04: Color::rgba8(219, 219, 219, 1.0),
                text_base: Color::rgba8(22, 22, 22, 1.0),
                text_muted: Color::rgba8(92, 92, 92, 1.0),
                text_faint: Color::rgba8(128, 128, 128, 1.0),
                icon_base: Color::rgba8(58, 58, 58, 1.0),
                icon_muted: Color::rgba8(128, 128, 128, 1.0),
                icon_faint: Color::rgba8(174, 174, 174, 1.0),
                border_muted: Color::rgba8(0, 0, 0, 0.08),
                border_base: Color::rgba8(0, 0, 0, 0.10),
                border_strong: Color::rgba8(0, 0, 0, 0.20),
                border_focus: Color::rgba8(59, 92, 246, 1.0),
                overlay_hover: Color::rgba8(0, 0, 0, 0.04),
                overlay_pressed: Color::rgba8(0, 0, 0, 0.08),
                primary_fill: Color::rgba8(36, 36, 36, 1.0),
                primary_fill_hover: Color::rgba8(58, 58, 58, 1.0),
                primary_fill_pressed: Color::rgba8(22, 22, 22, 1.0),
                primary_text: Color::rgba8(255, 255, 255, 1.0),
                primary_ring: Color::rgba8(58, 58, 58, 1.0),
                primary_catchlight: Color::rgba8(255, 255, 255, 0.14),
                neutral_fill: Color::rgba8(255, 255, 255, 1.0),
                neutral_fill_hover: Color::rgba8(250, 250, 250, 1.0),
                neutral_fill_pressed: Color::rgba8(242, 242, 242, 1.0),
                neutral_ring: Color::rgba8(0, 0, 0, 0.12),
                ghost_hover_fill: Color::rgba8(245, 245, 245, 1.0),
                ghost_pressed_fill: Color::rgba8(236, 236, 236, 1.0),
                danger_fg: Color::rgba8(184, 45, 53, 1.0),
                danger_hover_bg: Color::rgba8(252, 235, 235, 1.0),
                warn_fg: Color::rgba8(203, 159, 52, 1.0),
                switch_off_fill: Color::rgba8(219, 219, 219, 1.0),
                switch_on_fill: Color::rgba8(36, 36, 36, 1.0),
                switch_thumb_off: Color::rgba8(255, 255, 255, 1.0),
                switch_thumb_on: Color::rgba8(255, 255, 255, 1.0),
                segment_track_fill: Color::rgba8(238, 238, 238, 1.0),
                segment_pill_fill: Color::rgba8(255, 255, 255, 1.0),
                segment_pill_ring: Color::rgba8(0, 0, 0, 0.10),
                keycap_fill: Color::rgba8(255, 255, 255, 1.0),
                keycap_ring: Color::rgba8(0, 0, 0, 0.14),
                close_hover: Color::rgba8(196, 43, 28, 1.0),
                scrim: Color::rgba8(22, 22, 22, 0.40),
                shadow_l1: Color::rgba8(0, 0, 0, 0.10),
                shadow_thumb: Color::rgba8(0, 0, 0, 0.28),
            },
            ThemeMode::Dark => Self {
                bg_deep: Color::rgba8(8, 8, 8, 1.0),
                bg_base: Color::rgba8(22, 22, 22, 1.0),
                layer_01: Color::rgba8(36, 36, 36, 1.0),
                layer_02: Color::rgba8(46, 46, 46, 1.0),
                layer_03: Color::rgba8(58, 58, 58, 1.0),
                layer_04: Color::rgba8(92, 92, 92, 1.0),
                text_base: Color::rgba8(242, 242, 242, 1.0),
                text_muted: Color::rgba8(174, 174, 174, 1.0),
                text_faint: Color::rgba8(128, 128, 128, 1.0),
                icon_base: Color::rgba8(219, 219, 219, 1.0),
                icon_muted: Color::rgba8(128, 128, 128, 1.0),
                icon_faint: Color::rgba8(92, 92, 92, 1.0),
                border_muted: Color::rgba8(255, 255, 255, 0.08),
                border_base: Color::rgba8(255, 255, 255, 0.10),
                border_strong: Color::rgba8(255, 255, 255, 0.20),
                border_focus: Color::rgba8(118, 152, 253, 1.0),
                overlay_hover: Color::rgba8(255, 255, 255, 0.06),
                overlay_pressed: Color::rgba8(255, 255, 255, 0.10),
                primary_fill: Color::rgba8(74, 74, 78, 1.0),
                primary_fill_hover: Color::rgba8(92, 92, 96, 1.0),
                primary_fill_pressed: Color::rgba8(58, 58, 62, 1.0),
                primary_text: Color::rgba8(255, 255, 255, 1.0),
                primary_ring: Color::rgba8(255, 255, 255, 0.36),
                primary_catchlight: Color::rgba8(255, 255, 255, 0.28),
                neutral_fill: Color::rgba8(46, 46, 46, 1.0),
                neutral_fill_hover: Color::rgba8(58, 58, 58, 1.0),
                neutral_fill_pressed: Color::rgba8(36, 36, 36, 1.0),
                neutral_ring: Color::rgba8(255, 255, 255, 0.14),
                ghost_hover_fill: Color::rgba8(34, 34, 34, 1.0),
                ghost_pressed_fill: Color::rgba8(42, 42, 42, 1.0),
                danger_fg: Color::rgba8(241, 116, 113, 1.0),
                danger_hover_bg: Color::rgba8(70, 21, 22, 1.0),
                warn_fg: Color::rgba8(242, 207, 118, 1.0),
                switch_off_fill: Color::rgba8(92, 92, 92, 1.0),
                switch_on_fill: Color::rgba8(232, 232, 232, 1.0),
                switch_thumb_off: Color::rgba8(242, 242, 242, 1.0),
                switch_thumb_on: Color::rgba8(22, 22, 22, 1.0),
                segment_track_fill: Color::rgba8(46, 46, 46, 1.0),
                segment_pill_fill: Color::rgba8(58, 58, 58, 1.0),
                segment_pill_ring: Color::rgba8(255, 255, 255, 0.16),
                keycap_fill: Color::rgba8(58, 58, 58, 1.0),
                keycap_ring: Color::rgba8(255, 255, 255, 0.16),
                close_hover: Color::rgba8(196, 43, 28, 1.0),
                scrim: Color::rgba8(0, 0, 0, 0.60),
                shadow_l1: Color::rgba8(0, 0, 0, 0.30),
                shadow_thumb: Color::rgba8(0, 0, 0, 0.35),
            },
        }
    }
}

/// Overlay chrome tokens (frosted toolbar, loupe, badges) built from the same
/// neutral ladder. The annotation palette and the selection/focus blue are the
/// only permitted saturated colors, and both are content/focus semantics.
#[derive(Clone, Copy, Debug)]
pub struct MacTheme {
    pub accent: Color,
    pub scrim: Color,
    pub glass_tint: Color,
    pub glass_border: Color,
    pub glass_inner_highlight: Color,
    pub icon_primary: Color,
    pub icon_muted: Color,
    pub btn_hover_top: Color,
    pub btn_active_top: Color,
    pub divider: Color,
    pub badge_bg: Color,
    pub badge_text: Color,
    pub badge_border: Color,
    pub selection_border: Color,
    pub handle_fill: Color,
    pub handle_stroke: Color,
    pub shadow_contact: Color,
    pub shadow_ambient: Color,
    pub text_muted: Color,
    pub layer_01: Color,
    pub primary_fill: Color,
    pub primary_text: Color,
    pub border_muted: Color,
}

impl MacTheme {
    /// Returns the overlay tokens for the given mode, derived from UiTokens.
    #[must_use]
    pub const fn for_mode(mode: ThemeMode) -> Self {
        let t = UiTokens::for_mode(mode);
        match mode {
            ThemeMode::Light => Self {
                accent: t.border_focus,
                scrim: t.scrim,
                glass_tint: Color::rgba8(255, 255, 255, 0.84),
                glass_border: Color::rgba8(0, 0, 0, 0.10),
                glass_inner_highlight: Color::rgba8(255, 255, 255, 0.60),
                icon_primary: Color {
                    a: 0.94,
                    ..t.text_base
                },
                icon_muted: Color::rgba8(128, 128, 128, 0.55),
                btn_hover_top: Color::rgba8(22, 22, 22, 0.07),
                btn_active_top: t.primary_fill,
                divider: Color::rgba8(0, 0, 0, 0.10),
                badge_bg: Color::rgba8(22, 22, 22, 0.88),
                badge_text: Color::rgba8(242, 242, 242, 1.0),
                badge_border: Color::rgba8(255, 255, 255, 0.18),
                selection_border: Color {
                    a: 0.98,
                    ..t.border_focus
                },
                handle_fill: Color::rgba8(255, 255, 255, 1.0),
                handle_stroke: Color {
                    a: 0.98,
                    ..t.border_focus
                },
                shadow_contact: Color::rgba8(0, 0, 0, 0.16),
                shadow_ambient: Color::rgba8(0, 0, 0, 0.10),
                text_muted: t.text_muted,
                layer_01: t.layer_01,
                primary_fill: t.primary_fill,
                primary_text: t.primary_text,
                border_muted: t.border_muted,
            },
            ThemeMode::Dark => Self {
                accent: t.border_focus,
                scrim: t.scrim,
                glass_tint: Color::rgba8(36, 36, 36, 0.86),
                glass_border: Color::rgba8(255, 255, 255, 0.12),
                glass_inner_highlight: Color::rgba8(255, 255, 255, 0.28),
                icon_primary: Color {
                    a: 0.95,
                    ..t.text_base
                },
                icon_muted: Color::rgba8(128, 128, 128, 0.55),
                btn_hover_top: Color::rgba8(255, 255, 255, 0.10),
                btn_active_top: t.primary_fill,
                divider: Color::rgba8(255, 255, 255, 0.10),
                badge_bg: Color::rgba8(22, 22, 22, 0.88),
                badge_text: Color::rgba8(242, 242, 242, 1.0),
                badge_border: Color::rgba8(255, 255, 255, 0.18),
                selection_border: Color {
                    a: 0.98,
                    ..t.border_focus
                },
                handle_fill: Color::rgba8(255, 255, 255, 1.0),
                handle_stroke: Color {
                    a: 0.98,
                    ..t.border_focus
                },
                shadow_contact: Color::rgba8(0, 0, 0, 0.30),
                shadow_ambient: Color::rgba8(0, 0, 0, 0.24),
                text_muted: t.text_muted,
                layer_01: t.layer_01,
                primary_fill: t.primary_fill,
                primary_text: t.primary_text,
                border_muted: t.border_muted,
            },
        }
    }
}
