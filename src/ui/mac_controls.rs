//! Shared Direct2D micro-skeuomorphic window & control primitives for Settings and Welcome UIs.

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_FILLED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_HOLLOW;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_CLOSED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN;
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
use windows::Win32::Graphics::Direct2D::D2D1_ARC_SEGMENT;
use windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_LARGE;
use windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_SMALL;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::Direct2D::D2D1_EXTEND_MODE_CLAMP;
use windows::Win32::Graphics::Direct2D::D2D1_GAMMA_2_2;
use windows::Win32::Graphics::Direct2D::D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_CLOCKWISE;
use windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1HwndRenderTarget;
use windows::Win32::Graphics::Direct2D::ID2D1LinearGradientBrush;
use windows::Win32::Graphics::Direct2D::ID2D1RenderTarget;
use windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush;
use windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT;
use windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_PARAGRAPH_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING;
use windows::Win32::Graphics::DirectWrite::DWRITE_WORD_WRAPPING_NO_WRAP;
use windows::Win32::Graphics::DirectWrite::IDWriteFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteTextFormat;
use windows::Win32::Graphics::Dwm::DWM_WINDOW_CORNER_PREFERENCE;
use windows::Win32::Graphics::Dwm::DWMWA_WINDOW_CORNER_PREFERENCE;
use windows::Win32::Graphics::Dwm::DWMWCP_ROUND;
use windows::Win32::Graphics::Dwm::DwmExtendFrameIntoClientArea;
use windows::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_CONTROL;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_LWIN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RWIN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SHIFT;
use windows::core::w;
use windows_numerics::Vector2;

use crate::config::Language;
use crate::config::ThemeMode;
use crate::config::hotkey::MOD_MASK_ALT;
use crate::config::hotkey::MOD_MASK_CTRL;
use crate::config::hotkey::MOD_MASK_SHIFT;
use crate::config::hotkey::MOD_MASK_WIN;
use crate::i18n::pick;

/// Icon badge category rendered on the left side of setting/setup rows.
#[derive(Clone, Copy, Debug)]
pub enum BadgeKind {
    Hotkey,
    Folder,
    RoundedWindow,
    AutoArchive,
    Appearance,
    Language,
    AutoStart,
}

/// Visual interaction state for a micro-skeuomorphic button.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ButtonVisualState {
    Normal,
    Hovered,
    Pressed,
}

/// Theme color palette shared across Settings and Welcome windows.
pub struct SettingsPalette {
    pub win_bg: D2D1_COLOR_F,
    pub card_bg: D2D1_COLOR_F,
    pub card_shadow: D2D1_COLOR_F,
    pub card_border: D2D1_COLOR_F,
    pub card_highlight: D2D1_COLOR_F,
    pub divider: D2D1_COLOR_F,
    pub group_divider: D2D1_COLOR_F,
    pub text_primary: D2D1_COLOR_F,
    pub text_secondary: D2D1_COLOR_F,
    pub btn_top: D2D1_COLOR_F,
    pub btn_bot: D2D1_COLOR_F,
    pub btn_hover_top: D2D1_COLOR_F,
    pub btn_hover_bot: D2D1_COLOR_F,
    pub btn_press_top: D2D1_COLOR_F,
    pub btn_press_bot: D2D1_COLOR_F,
    pub btn_border: D2D1_COLOR_F,
    pub keycap_top: D2D1_COLOR_F,
    pub keycap_bot: D2D1_COLOR_F,
    pub keycap_border: D2D1_COLOR_F,
    pub keycap_shadow: D2D1_COLOR_F,
    pub track_bg: D2D1_COLOR_F,
    pub track_border: D2D1_COLOR_F,
    pub pill_top: D2D1_COLOR_F,
    pub pill_bot: D2D1_COLOR_F,
    pub pill_border: D2D1_COLOR_F,
    pub switch_off: D2D1_COLOR_F,
    pub accent: D2D1_COLOR_F,
    pub accent_top: D2D1_COLOR_F,
    pub accent_bot: D2D1_COLOR_F,
    pub accent_soft: D2D1_COLOR_F,
    pub amber: D2D1_COLOR_F,
    pub white: D2D1_COLOR_F,
}

impl SettingsPalette {
    /// Returns the palette matching `mode`.
    #[must_use]
    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                win_bg: rgba(244, 246, 250, 1.0),
                card_bg: rgba(253, 254, 255, 1.0),
                card_shadow: rgba(15, 23, 42, 0.05),
                card_border: rgba(20, 24, 38, 0.085),
                card_highlight: rgba(255, 255, 255, 0.96),
                divider: rgba(20, 24, 38, 0.06),
                group_divider: rgba(20, 24, 38, 0.095),
                text_primary: rgba(24, 26, 32, 0.95),
                text_secondary: rgba(102, 108, 122, 0.92),
                btn_top: rgba(255, 255, 255, 1.0),
                btn_bot: rgba(240, 242, 247, 1.0),
                btn_hover_top: rgba(255, 255, 255, 1.0),
                btn_hover_bot: rgba(232, 236, 244, 1.0),
                btn_press_top: rgba(232, 235, 242, 1.0),
                btn_press_bot: rgba(224, 228, 237, 1.0),
                btn_border: rgba(20, 26, 40, 0.13),
                keycap_top: rgba(255, 255, 255, 1.0),
                keycap_bot: rgba(235, 238, 245, 1.0),
                keycap_border: rgba(20, 26, 40, 0.16),
                keycap_shadow: rgba(15, 23, 42, 0.12),
                track_bg: rgba(228, 231, 238, 1.0),
                track_border: rgba(20, 26, 40, 0.08),
                pill_top: rgba(255, 255, 255, 1.0),
                pill_bot: rgba(247, 248, 252, 1.0),
                pill_border: rgba(20, 26, 40, 0.10),
                switch_off: rgba(206, 211, 222, 1.0),
                accent: rgba(0, 122, 255, 1.0),
                accent_top: rgba(26, 138, 255, 1.0),
                accent_bot: rgba(0, 102, 224, 1.0),
                accent_soft: rgba(0, 122, 255, 0.10),
                amber: rgba(245, 158, 11, 1.0),
                white: rgba(255, 255, 255, 1.0),
            },
            ThemeMode::Dark => Self {
                win_bg: rgba(30, 32, 38, 1.0),
                card_bg: rgba(41, 43, 52, 1.0),
                card_shadow: rgba(0, 0, 0, 0.26),
                card_border: rgba(255, 255, 255, 0.095),
                card_highlight: rgba(255, 255, 255, 0.085),
                divider: rgba(255, 255, 255, 0.07),
                group_divider: rgba(255, 255, 255, 0.115),
                text_primary: rgba(244, 246, 250, 0.96),
                text_secondary: rgba(162, 168, 182, 0.88),
                btn_top: rgba(58, 61, 72, 1.0),
                btn_bot: rgba(47, 50, 60, 1.0),
                btn_hover_top: rgba(68, 72, 85, 1.0),
                btn_hover_bot: rgba(55, 58, 70, 1.0),
                btn_press_top: rgba(42, 44, 53, 1.0),
                btn_press_bot: rgba(38, 40, 48, 1.0),
                btn_border: rgba(255, 255, 255, 0.13),
                keycap_top: rgba(66, 70, 82, 1.0),
                keycap_bot: rgba(50, 53, 64, 1.0),
                keycap_border: rgba(255, 255, 255, 0.16),
                keycap_shadow: rgba(0, 0, 0, 0.36),
                track_bg: rgba(26, 28, 34, 1.0),
                track_border: rgba(255, 255, 255, 0.08),
                pill_top: rgba(64, 68, 82, 1.0),
                pill_bot: rgba(54, 57, 69, 1.0),
                pill_border: rgba(255, 255, 255, 0.14),
                switch_off: rgba(68, 72, 84, 1.0),
                accent: rgba(10, 132, 255, 1.0),
                accent_top: rgba(32, 146, 255, 1.0),
                accent_bot: rgba(0, 112, 232, 1.0),
                accent_soft: rgba(10, 132, 255, 0.16),
                amber: rgba(251, 191, 36, 1.0),
                white: rgba(255, 255, 255, 1.0),
            },
        }
    }
}

/// Converts 0-255 sRGB bytes and alpha into `D2D1_COLOR_F`.
#[must_use]
pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

/// Applies Win11 rounded corners and subtle DWM drop shadow to a frameless popup HWND.
pub unsafe fn configure_frameless_rounded_window(hwnd: HWND) {
    let round_pref = DWMWCP_ROUND;
    let margins = MARGINS {
        cxLeftWidth: 1,
        cxRightWidth: 1,
        cyTopHeight: 1,
        cyBottomHeight: 1,
    };
    // SAFETY: Caller passes a valid top-level window `hwnd`.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const round_pref).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
    }
}

/// Creates a single-line DirectWrite text format.
pub unsafe fn make_fmt(
    dwrite: &IDWriteFactory,
    size: f32,
    weight: DWRITE_FONT_WEIGHT,
    centered: bool,
) -> Result<IDWriteTextFormat, String> {
    // SAFETY: Creates a DirectWrite text format configured for crisp single-line UI rendering.
    unsafe {
        let fmt = dwrite
            .CreateTextFormat(
                w!("Microsoft YaHei UI"),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("zh-CN"),
            )
            .map_err(|e| format!("{e}"))?;
        let _ = fmt.SetTextAlignment(if centered {
            DWRITE_TEXT_ALIGNMENT_CENTER
        } else {
            DWRITE_TEXT_ALIGNMENT_LEADING
        });
        let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
        Ok(fmt)
    }
}

/// Creates a Direct2D solid color brush on `rt`.
pub unsafe fn solid(
    rt: &ID2D1HwndRenderTarget,
    c: D2D1_COLOR_F,
) -> Result<ID2D1SolidColorBrush, String> {
    // SAFETY: Called on a valid render target.
    unsafe {
        rt.CreateSolidColorBrush(&c, None)
            .map_err(|e| format!("{e}"))
    }
}

/// Creates a two-stop vertical linear gradient brush on `rt`.
pub unsafe fn vgrad(
    rt: &ID2D1HwndRenderTarget,
    top_y: f32,
    bot_y: f32,
    top_c: D2D1_COLOR_F,
    bot_c: D2D1_COLOR_F,
) -> Result<ID2D1LinearGradientBrush, String> {
    let stops = [
        D2D1_GRADIENT_STOP {
            position: 0.0,
            color: top_c,
        },
        D2D1_GRADIENT_STOP {
            position: 1.0,
            color: bot_c,
        },
    ];
    // SAFETY: Called on a valid render target.
    unsafe {
        let stop_col = ID2D1RenderTarget::CreateGradientStopCollection(
            rt,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )
        .map_err(|e| format!("{e}"))?;
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: Vector2 { X: 0.0, Y: top_y },
            endPoint: Vector2 { X: 0.0, Y: bot_y },
        };
        rt.CreateLinearGradientBrush(&props, None, &stop_col)
            .map_err(|e| format!("{e}"))
    }
}

/// Draws text inside `rect`. Must be called within `BeginDraw` / `EndDraw`.
pub unsafe fn draw_text(
    rt: &ID2D1HwndRenderTarget,
    fmt: &IDWriteTextFormat,
    brush: &ID2D1SolidColorBrush,
    rect: D2D_RECT_F,
    text: &str,
) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        rt.DrawText(
            &wide,
            fmt,
            &rect,
            brush,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}

/// Draws a micro-skeuomorphic rounded card with soft shadow, hairline border, and top highlight.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_card_surface(
    rt: &ID2D1HwndRenderTarget,
    rect: D2D_RECT_F,
    radius: f32,
    br_shadow: &ID2D1SolidColorBrush,
    br_card: &ID2D1SolidColorBrush,
    br_border: &ID2D1SolidColorBrush,
    br_hi: &ID2D1SolidColorBrush,
    s: f32,
) {
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        let sh_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: rect.left,
                top: rect.top + 2.0 * s,
                right: rect.right,
                bottom: rect.bottom + 2.5 * s,
            },
            radiusX: radius,
            radiusY: radius,
        };
        rt.FillRoundedRectangle(&sh_rr, br_shadow);

        let card_rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: radius,
            radiusY: radius,
        };
        rt.FillRoundedRectangle(&card_rr, br_card);
        rt.DrawRoundedRectangle(&card_rr, br_border, 1.0, None);
        rt.DrawLine(
            Vector2 {
                X: rect.left + radius,
                Y: rect.top + 1.0,
            },
            Vector2 {
                X: rect.right - radius,
                Y: rect.top + 1.0,
            },
            br_hi,
            1.0,
            None,
        );
    }
}

/// Draws a horizontal row divider inside a settings card.
pub unsafe fn draw_row_divider(
    rt: &ID2D1HwndRenderTarget,
    row: D2D_RECT_F,
    indent_left: f32,
    br_div: &ID2D1SolidColorBrush,
    s: f32,
) {
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        rt.DrawLine(
            Vector2 {
                X: indent_left,
                Y: row.bottom,
            },
            Vector2 {
                X: row.right - 14.0 * s,
                Y: row.bottom,
            },
            br_div,
            1.0,
            None,
        );
    }
}

/// Draws a Windows-style top-right rounded minimize or close caption button.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_win_caption_btn(
    rt: &ID2D1HwndRenderTarget,
    stroke: &ID2D1StrokeStyle,
    rect: D2D_RECT_F,
    is_close: bool,
    btn_state: ButtonVisualState,
    p: &SettingsPalette,
    s: f32,
) {
    let cx = (rect.left + rect.right) * 0.5;
    let cy = (rect.top + rect.bottom) * 0.5;
    let active = btn_state != ButtonVisualState::Normal;
    let pressed = btn_state == ButtonVisualState::Pressed;
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        if active {
            let bg_c = if is_close {
                if pressed {
                    rgba(204, 36, 46, 0.96)
                } else {
                    rgba(232, 46, 56, 0.92)
                }
            } else if pressed {
                p.btn_press_bot
            } else {
                p.track_bg
            };
            if let Ok(bg_br) = solid(rt, bg_c) {
                let rr = D2D1_ROUNDED_RECT {
                    rect,
                    radiusX: 6.0 * s,
                    radiusY: 6.0 * s,
                };
                rt.FillRoundedRectangle(&rr, &bg_br);
            }
        }

        let icon_c = if is_close && active {
            p.white
        } else if active {
            p.text_primary
        } else {
            p.text_secondary
        };
        let Ok(icon_br) = solid(rt, icon_c) else {
            return;
        };
        if is_close {
            let d = 3.8 * s;
            rt.DrawLine(
                Vector2 {
                    X: cx - d,
                    Y: cy - d,
                },
                Vector2 {
                    X: cx + d,
                    Y: cy + d,
                },
                &icon_br,
                1.4 * s,
                stroke,
            );
            rt.DrawLine(
                Vector2 {
                    X: cx + d,
                    Y: cy - d,
                },
                Vector2 {
                    X: cx - d,
                    Y: cy + d,
                },
                &icon_br,
                1.4 * s,
                stroke,
            );
        } else {
            let d = 4.2 * s;
            rt.DrawLine(
                Vector2 { X: cx - d, Y: cy },
                Vector2 { X: cx + d, Y: cy },
                &icon_br,
                1.4 * s,
                stroke,
            );
        }
    }
}

/// Draws the rounded gradient Snniip App icon with a crisp viewfinder glyph.
pub unsafe fn draw_app_logo(
    rt: &ID2D1HwndRenderTarget,
    factory: &ID2D1Factory,
    stroke: &ID2D1StrokeStyle,
    rect: D2D_RECT_F,
    s: f32,
) -> Result<(), String> {
    let w = (rect.right - rect.left).max(1.0);
    let corner = (w * 0.27).max(4.5 * s);
    let pad = w * 0.245;
    let arm = w * 0.155;
    let sw = (w * 0.075).max(1.25 * s);
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        let grad = vgrad(
            rt,
            rect.top,
            rect.bottom,
            rgba(38, 152, 255, 1.0),
            rgba(74, 86, 232, 1.0),
        )?;
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: corner,
            radiusY: corner,
        };
        rt.FillRoundedRectangle(&rr, &grad);

        let hi = solid(rt, rgba(255, 255, 255, 0.35))?;
        rt.DrawRoundedRectangle(&rr, &hi, 0.85 * s, None);

        let white = solid(rt, rgba(255, 255, 255, 0.96))?;
        let l = rect.left + pad;
        let t = rect.top + pad;
        let r = rect.right - pad;
        let b = rect.bottom - pad;

        let path = factory.CreatePathGeometry().map_err(|e| format!("{e}"))?;
        let sink = path.Open().map_err(|e| format!("{e}"))?;
        sink.BeginFigure(Vector2 { X: l, Y: t + arm }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(Vector2 { X: l, Y: t });
        sink.AddLine(Vector2 { X: l + arm, Y: t });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);

        sink.BeginFigure(Vector2 { X: r - arm, Y: t }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(Vector2 { X: r, Y: t });
        sink.AddLine(Vector2 { X: r, Y: t + arm });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);

        sink.BeginFigure(Vector2 { X: r, Y: b - arm }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(Vector2 { X: r, Y: b });
        sink.AddLine(Vector2 { X: r - arm, Y: b });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);

        sink.BeginFigure(Vector2 { X: l + arm, Y: b }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(Vector2 { X: l, Y: b });
        sink.AddLine(Vector2 { X: l, Y: b - arm });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        sink.Close().map_err(|e| format!("{e}"))?;
        rt.DrawGeometry(&path, &white, sw, stroke);
    }
    Ok(())
}

/// Draws a setting row's colored badge icon plus title & subtitle pair.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_row_meta(
    rt: &ID2D1HwndRenderTarget,
    factory: &ID2D1Factory,
    stroke: &ID2D1StrokeStyle,
    fmt_title: &IDWriteTextFormat,
    fmt_sub: &IDWriteTextFormat,
    br_title: &ID2D1SolidColorBrush,
    br_sub: &ID2D1SolidColorBrush,
    row: D2D_RECT_F,
    kind: BadgeKind,
    title: &str,
    subtitle: &str,
    text_right: f32,
    s: f32,
) -> Result<(), String> {
    let icon_size = 26.0 * s;
    let icon_left = row.left + 14.0 * s;
    let icon_top = (row.top + row.bottom - icon_size) * 0.5;
    let icon_rc = D2D_RECT_F {
        left: icon_left,
        top: icon_top,
        right: icon_left + icon_size,
        bottom: icon_top + icon_size,
    };

    let (c_top, c_bot) = match kind {
        BadgeKind::Hotkey => (rgba(36, 148, 255, 1.0), rgba(0, 102, 224, 1.0)),
        BadgeKind::Folder => (rgba(255, 178, 36, 1.0), rgba(228, 126, 0, 1.0)),
        BadgeKind::RoundedWindow => (rgba(155, 107, 255, 1.0), rgba(110, 60, 230, 1.0)),
        BadgeKind::AutoArchive => (rgba(52, 199, 89, 1.0), rgba(28, 156, 62, 1.0)),
        BadgeKind::Appearance => (rgba(94, 92, 230, 1.0), rgba(62, 60, 194, 1.0)),
        BadgeKind::Language => (rgba(48, 176, 199, 1.0), rgba(16, 128, 166, 1.0)),
        BadgeKind::AutoStart => (rgba(255, 94, 87, 1.0), rgba(217, 56, 50, 1.0)),
    };

    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        let grad = vgrad(rt, icon_rc.top, icon_rc.bottom, c_top, c_bot)?;
        let rr = D2D1_ROUNDED_RECT {
            rect: icon_rc,
            radiusX: 7.0 * s,
            radiusY: 7.0 * s,
        };
        rt.FillRoundedRectangle(&rr, &grad);
        let hi = solid(rt, rgba(255, 255, 255, 0.30))?;
        rt.DrawRoundedRectangle(&rr, &hi, 0.85 * s, None);

        let glyph = solid(rt, rgba(255, 255, 255, 0.96))?;
        draw_badge_glyph(rt, factory, stroke, icon_rc, kind, &glyph, s)?;

        let text_left = icon_rc.right + 11.0 * s;
        let mid_y = (row.top + row.bottom) * 0.5;
        draw_text(
            rt,
            fmt_title,
            br_title,
            D2D_RECT_F {
                left: text_left,
                top: row.top + 7.5 * s,
                right: text_right,
                bottom: mid_y + 2.0 * s,
            },
            title,
        );
        draw_text(
            rt,
            fmt_sub,
            br_sub,
            D2D_RECT_F {
                left: text_left,
                top: mid_y - 1.0 * s,
                right: text_right,
                bottom: row.bottom - 7.5 * s,
            },
            subtitle,
        );
    }
    Ok(())
}

unsafe fn draw_badge_glyph(
    rt: &ID2D1HwndRenderTarget,
    factory: &ID2D1Factory,
    stroke: &ID2D1StrokeStyle,
    rc: D2D_RECT_F,
    kind: BadgeKind,
    br: &ID2D1SolidColorBrush,
    s: f32,
) -> Result<(), String> {
    let cx = (rc.left + rc.right) * 0.5;
    let cy = (rc.top + rc.bottom) * 0.5;
    let sw = 1.4 * s;

    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        match kind {
            BadgeKind::Hotkey => {
                let r = 2.0 * s;
                let off = 2.6 * s;
                let box_rc = D2D_RECT_F {
                    left: cx - off,
                    top: cy - off,
                    right: cx + off,
                    bottom: cy + off,
                };
                rt.DrawRectangle(&box_rc, br, sw, None);
                for (dx, dy) in [
                    (-off - r, -off - r),
                    (off + r, -off - r),
                    (-off - r, off + r),
                    (off + r, off + r),
                ] {
                    let e = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: cx + dx * 0.72,
                            Y: cy + dy * 0.72,
                        },
                        radiusX: r * 0.8,
                        radiusY: r * 0.8,
                    };
                    rt.DrawEllipse(&e, br, sw * 0.9, None);
                }
            }
            BadgeKind::Folder => {
                let path = factory.CreatePathGeometry().map_err(|e| format!("{e}"))?;
                let sink = path.Open().map_err(|e| format!("{e}"))?;
                let l = cx - 6.0 * s;
                let r = cx + 6.0 * s;
                let t = cy - 4.5 * s;
                let b = cy + 4.8 * s;
                sink.BeginFigure(
                    Vector2 {
                        X: l,
                        Y: t + 1.4 * s,
                    },
                    D2D1_FIGURE_BEGIN_HOLLOW,
                );
                sink.AddLine(Vector2 { X: l, Y: t });
                sink.AddLine(Vector2 {
                    X: cx - 1.1 * s,
                    Y: t,
                });
                sink.AddLine(Vector2 {
                    X: cx + 0.5 * s,
                    Y: t + 1.8 * s,
                });
                sink.AddLine(Vector2 {
                    X: r,
                    Y: t + 1.8 * s,
                });
                sink.AddLine(Vector2 { X: r, Y: b });
                sink.AddLine(Vector2 { X: l, Y: b });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close().map_err(|e| format!("{e}"))?;
                rt.DrawGeometry(&path, br, sw, stroke);
            }
            BadgeKind::RoundedWindow => {
                let win_rr = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cx - 6.0 * s,
                        top: cy - 4.8 * s,
                        right: cx + 6.0 * s,
                        bottom: cy + 4.8 * s,
                    },
                    radiusX: 3.0 * s,
                    radiusY: 3.0 * s,
                };
                rt.DrawRoundedRectangle(&win_rr, br, sw, None);
                rt.DrawLine(
                    Vector2 {
                        X: cx - 5.7 * s,
                        Y: cy - 1.4 * s,
                    },
                    Vector2 {
                        X: cx + 5.7 * s,
                        Y: cy - 1.4 * s,
                    },
                    br,
                    1.0 * s,
                    None,
                );
            }
            BadgeKind::AutoArchive => {
                rt.DrawLine(
                    Vector2 {
                        X: cx,
                        Y: cy - 5.2 * s,
                    },
                    Vector2 {
                        X: cx,
                        Y: cy + 2.0 * s,
                    },
                    br,
                    sw,
                    stroke,
                );
                rt.DrawLine(
                    Vector2 {
                        X: cx - 2.8 * s,
                        Y: cy - 0.5 * s,
                    },
                    Vector2 {
                        X: cx,
                        Y: cy + 2.2 * s,
                    },
                    br,
                    sw,
                    stroke,
                );
                rt.DrawLine(
                    Vector2 {
                        X: cx + 2.8 * s,
                        Y: cy - 0.5 * s,
                    },
                    Vector2 {
                        X: cx,
                        Y: cy + 2.2 * s,
                    },
                    br,
                    sw,
                    stroke,
                );
                let path = factory.CreatePathGeometry().map_err(|e| format!("{e}"))?;
                let sink = path.Open().map_err(|e| format!("{e}"))?;
                sink.BeginFigure(
                    Vector2 {
                        X: cx - 5.6 * s,
                        Y: cy + 2.3 * s,
                    },
                    D2D1_FIGURE_BEGIN_HOLLOW,
                );
                sink.AddLine(Vector2 {
                    X: cx - 5.6 * s,
                    Y: cy + 5.1 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx + 5.6 * s,
                    Y: cy + 5.1 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx + 5.6 * s,
                    Y: cy + 2.3 * s,
                });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                sink.Close().map_err(|e| format!("{e}"))?;
                rt.DrawGeometry(&path, br, sw, stroke);
            }
            BadgeKind::Appearance => {
                let e = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: 5.2 * s,
                    radiusY: 5.2 * s,
                };
                rt.DrawEllipse(&e, br, sw, None);
                let e_inner = D2D1_ELLIPSE {
                    point: Vector2 {
                        X: cx + 1.5 * s,
                        Y: cy,
                    },
                    radiusX: 2.0 * s,
                    radiusY: 2.0 * s,
                };
                rt.FillEllipse(&e_inner, br);
            }
            BadgeKind::Language => {
                // Crisp wireframe globe badge glyph.
                let r = 6.0 * s;
                let outer = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: r,
                    radiusY: r,
                };
                rt.DrawEllipse(&outer, br, sw, None);
                let meridian = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: r * 0.48,
                    radiusY: r,
                };
                rt.DrawEllipse(&meridian, br, sw * 0.85, None);
                rt.DrawLine(
                    Vector2 { X: cx - r, Y: cy },
                    Vector2 { X: cx + r, Y: cy },
                    br,
                    sw * 0.85,
                    None,
                );
                rt.DrawLine(
                    Vector2 {
                        X: cx - r * 0.82,
                        Y: cy - r * 0.45,
                    },
                    Vector2 {
                        X: cx + r * 0.82,
                        Y: cy - r * 0.45,
                    },
                    br,
                    sw * 0.75,
                    None,
                );
                rt.DrawLine(
                    Vector2 {
                        X: cx - r * 0.82,
                        Y: cy + r * 0.45,
                    },
                    Vector2 {
                        X: cx + r * 0.82,
                        Y: cy + r * 0.45,
                    },
                    br,
                    sw * 0.75,
                    None,
                );
            }
            BadgeKind::AutoStart => {
                let path = factory.CreatePathGeometry().map_err(|e| format!("{e}"))?;
                let sink = path.Open().map_err(|e| format!("{e}"))?;
                sink.BeginFigure(
                    Vector2 {
                        X: cx + 1.1 * s,
                        Y: cy - 5.8 * s,
                    },
                    D2D1_FIGURE_BEGIN_FILLED,
                );
                sink.AddLine(Vector2 {
                    X: cx - 4.1 * s,
                    Y: cy + 0.5 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx - 0.3 * s,
                    Y: cy + 0.5 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx - 1.4 * s,
                    Y: cy + 5.8 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx + 4.1 * s,
                    Y: cy - 0.7 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx + 0.3 * s,
                    Y: cy - 0.7 * s,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close().map_err(|e| format!("{e}"))?;
                rt.FillGeometry(&path, br, None);
            }
        }
    }
    Ok(())
}

/// Draws the Mac-style hotkey keycap recorder box.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_hotkey_box(
    rt: &ID2D1HwndRenderTarget,
    fmt_keycap: &IDWriteTextFormat,
    rect: D2D_RECT_F,
    hotkey_label: &str,
    recording: bool,
    hovered: bool,
    language: Language,
    p: &SettingsPalette,
    br_accent: &ID2D1SolidColorBrush,
    br_text: &ID2D1SolidColorBrush,
    br_sub: &ID2D1SolidColorBrush,
    s: f32,
) -> Result<(), String> {
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        let track_br = solid(rt, p.track_bg)?;
        let border_br = solid(
            rt,
            if hovered && !recording {
                p.btn_border
            } else {
                p.track_border
            },
        )?;
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: 8.5 * s,
            radiusY: 8.5 * s,
        };
        rt.FillRoundedRectangle(&rr, &track_br);

        if recording {
            let glow_br = solid(
                rt,
                D2D1_COLOR_F {
                    r: p.accent.r,
                    g: p.accent.g,
                    b: p.accent.b,
                    a: 0.24,
                },
            )?;
            let outer = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: rect.left - 2.0 * s,
                    top: rect.top - 2.0 * s,
                    right: rect.right + 2.0 * s,
                    bottom: rect.bottom + 2.0 * s,
                },
                radiusX: 10.5 * s,
                radiusY: 10.5 * s,
            };
            rt.DrawRoundedRectangle(&outer, &glow_br, 2.5 * s, None);
            rt.DrawRoundedRectangle(&rr, br_accent, 1.5 * s, None);
            draw_text(
                rt,
                fmt_keycap,
                br_accent,
                rect,
                pick(language, "请按下组合键...", "Press shortcut..."),
            );
            return Ok(());
        }

        rt.DrawRoundedRectangle(&rr, &border_br, 1.0, None);
        let parts: Vec<&str> = hotkey_label
            .split('+')
            .filter(|part| !part.is_empty())
            .collect();
        let cap_h = 21.0 * s;
        let cap_y = (rect.top + rect.bottom - cap_h) * 0.5;
        let gap = 5.0 * s;
        let widths: Vec<f32> = parts
            .iter()
            .map(|part| ((part.chars().count() as f32) * 7.2 + 13.0).max(24.0) * s)
            .collect();
        let total_w: f32 =
            widths.iter().sum::<f32>() + (parts.len().saturating_sub(1) as f32) * gap;
        let mut cur_x = (rect.right - 7.0 * s - total_w).max(rect.left + 6.0 * s);

        let cap_grad = vgrad(rt, rect.top, rect.bottom, p.keycap_top, p.keycap_bot)?;
        let cap_bd = solid(rt, p.keycap_border)?;
        let cap_sh = solid(rt, p.keycap_shadow)?;
        let cap_hi = solid(rt, p.card_highlight)?;

        for (part, w) in parts.iter().zip(widths.iter()) {
            let cap_rc = D2D_RECT_F {
                left: cur_x,
                top: cap_y,
                right: (cur_x + *w).min(rect.right - 6.0 * s),
                bottom: cap_y + cap_h,
            };
            let sh_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: cap_rc.left,
                    top: cap_rc.top + 1.5 * s,
                    right: cap_rc.right,
                    bottom: cap_rc.bottom + 1.5 * s,
                },
                radiusX: 5.2 * s,
                radiusY: 5.2 * s,
            };
            rt.FillRoundedRectangle(&sh_rr, &cap_sh);
            let cap_rr = D2D1_ROUNDED_RECT {
                rect: cap_rc,
                radiusX: 5.2 * s,
                radiusY: 5.2 * s,
            };
            rt.FillRoundedRectangle(&cap_rr, &cap_grad);
            rt.DrawRoundedRectangle(&cap_rr, &cap_bd, 1.0, None);
            rt.DrawLine(
                Vector2 {
                    X: cap_rc.left + 4.0 * s,
                    Y: cap_rc.top + 1.0,
                },
                Vector2 {
                    X: cap_rc.right - 4.0 * s,
                    Y: cap_rc.top + 1.0,
                },
                &cap_hi,
                1.0,
                None,
            );
            draw_text(rt, fmt_keycap, br_text, cap_rc, part);
            cur_x += *w + gap;
        }
        if parts.is_empty() {
            draw_text(
                rt,
                fmt_keycap,
                br_sub,
                rect,
                pick(language, "未设置", "Not Set"),
            );
        }
    }
    Ok(())
}

/// Draws a micro-skeuomorphic pill/rounded button.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_skeuo_button(
    rt: &ID2D1HwndRenderTarget,
    fmt_btn: &IDWriteTextFormat,
    rect: D2D_RECT_F,
    label: &str,
    btn_state: ButtonVisualState,
    primary: bool,
    p: &SettingsPalette,
    fg_br: &ID2D1SolidColorBrush,
    s: f32,
) -> Result<(), String> {
    let is_pressed = btn_state == ButtonVisualState::Pressed;
    let is_hovered = btn_state == ButtonVisualState::Hovered;
    let radius = 8.0 * s;

    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        let (top_c, bot_c, border_c, shadow_c) = if primary {
            if is_pressed {
                (
                    p.accent_bot,
                    p.accent_bot,
                    p.accent_bot,
                    rgba(0, 102, 224, 0.20),
                )
            } else if is_hovered {
                (
                    rgba(
                        ((p.accent_top.r * 255.0).min(245.0) + 10.0) as u8,
                        ((p.accent_top.g * 255.0).min(245.0) + 10.0) as u8,
                        255,
                        1.0,
                    ),
                    p.accent_bot,
                    p.accent_bot,
                    rgba(0, 112, 235, 0.30),
                )
            } else {
                (
                    p.accent_top,
                    p.accent_bot,
                    p.accent_bot,
                    rgba(0, 112, 235, 0.24),
                )
            }
        } else if is_pressed {
            (
                p.btn_press_top,
                p.btn_press_bot,
                p.btn_border,
                rgba(0, 0, 0, 0.04),
            )
        } else if is_hovered {
            (
                p.btn_hover_top,
                p.btn_hover_bot,
                p.btn_border,
                p.card_shadow,
            )
        } else {
            (p.btn_top, p.btn_bot, p.btn_border, p.card_shadow)
        };

        if !is_pressed {
            let sh_br = solid(rt, shadow_c)?;
            let sh_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: rect.left,
                    top: rect.top + 1.5 * s,
                    right: rect.right,
                    bottom: rect.bottom + 1.5 * s,
                },
                radiusX: radius,
                radiusY: radius,
            };
            rt.FillRoundedRectangle(&sh_rr, &sh_br);
        }

        let fill = vgrad(rt, rect.top, rect.bottom, top_c, bot_c)?;
        let bd = solid(rt, border_c)?;
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: radius,
            radiusY: radius,
        };
        rt.FillRoundedRectangle(&rr, &fill);
        rt.DrawRoundedRectangle(&rr, &bd, 1.0, None);

        let hi = solid(
            rt,
            if primary {
                rgba(255, 255, 255, 0.28)
            } else {
                p.card_highlight
            },
        )?;
        rt.DrawLine(
            Vector2 {
                X: rect.left + radius * 0.7,
                Y: rect.top + 1.0,
            },
            Vector2 {
                X: rect.right - radius * 0.7,
                Y: rect.top + 1.0,
            },
            &hi,
            1.0,
            None,
        );
        draw_text(rt, fmt_btn, fg_br, rect, label);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_segmented_shell(
    rt: &ID2D1HwndRenderTarget,
    track: D2D_RECT_F,
    left_rc: D2D_RECT_F,
    right_rc: D2D_RECT_F,
    spring_t: f32,
    p: &SettingsPalette,
    br_track: &ID2D1SolidColorBrush,
    br_track_bd: &ID2D1SolidColorBrush,
    s: f32,
) -> Result<(), String> {
    let t = spring_t.clamp(0.0, 1.0);
    let pill_w = left_rc.right - left_rc.left;
    let pill_x = left_rc.left + (right_rc.left - left_rc.left) * t;
    let pill_rc = D2D_RECT_F {
        left: pill_x,
        top: left_rc.top,
        right: pill_x + pill_w,
        bottom: left_rc.bottom,
    };

    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        let track_rr = D2D1_ROUNDED_RECT {
            rect: track,
            radiusX: 8.5 * s,
            radiusY: 8.5 * s,
        };
        rt.FillRoundedRectangle(&track_rr, br_track);
        rt.DrawRoundedRectangle(&track_rr, br_track_bd, 1.0, None);

        let sh_br = solid(rt, p.card_shadow)?;
        let sh_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: pill_rc.left,
                top: pill_rc.top + 1.2 * s,
                right: pill_rc.right,
                bottom: pill_rc.bottom + 1.2 * s,
            },
            radiusX: 6.5 * s,
            radiusY: 6.5 * s,
        };
        rt.FillRoundedRectangle(&sh_rr, &sh_br);

        let pill_fill = vgrad(rt, pill_rc.top, pill_rc.bottom, p.pill_top, p.pill_bot)?;
        let pill_bd = solid(rt, p.pill_border)?;
        let pill_rr = D2D1_ROUNDED_RECT {
            rect: pill_rc,
            radiusX: 6.5 * s,
            radiusY: 6.5 * s,
        };
        rt.FillRoundedRectangle(&pill_rr, &pill_fill);
        rt.DrawRoundedRectangle(&pill_rr, &pill_bd, 1.0, None);
    }
    Ok(())
}

/// Draws an animated Mac segmented theme switcher (`浅色陶瓷`/`深色玻璃` or `Light`/`Dark`).
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_segmented_theme(
    rt: &ID2D1HwndRenderTarget,
    factory: &ID2D1Factory,
    stroke: &ID2D1StrokeStyle,
    fmt_seg: &IDWriteTextFormat,
    track: D2D_RECT_F,
    light_rc: D2D_RECT_F,
    dark_rc: D2D_RECT_F,
    active_theme: ThemeMode,
    language: Language,
    spring_t: f32,
    p: &SettingsPalette,
    br_track: &ID2D1SolidColorBrush,
    br_track_bd: &ID2D1SolidColorBrush,
    br_text: &ID2D1SolidColorBrush,
    br_sub: &ID2D1SolidColorBrush,
    s: f32,
) -> Result<(), String> {
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        draw_segmented_shell(
            rt,
            track,
            light_rc,
            dark_rc,
            spring_t,
            p,
            br_track,
            br_track_bd,
            s,
        )?;

        let light_active = active_theme == ThemeMode::Light;
        let light_br = if light_active { br_text } else { br_sub };
        let dark_br = if !light_active { br_text } else { br_sub };

        let sun_cx = light_rc.left + 15.0 * s;
        let sun_cy = (light_rc.top + light_rc.bottom) * 0.5;
        draw_sun_icon(rt, stroke, sun_cx, sun_cy, 4.0 * s, light_br);
        draw_text(
            rt,
            fmt_seg,
            light_br,
            D2D_RECT_F {
                left: light_rc.left + 13.0 * s,
                top: light_rc.top,
                right: light_rc.right - 3.0 * s,
                bottom: light_rc.bottom,
            },
            pick(language, "浅色陶瓷", "Light"),
        );

        let moon_cx = dark_rc.left + 14.0 * s;
        let moon_cy = (dark_rc.top + dark_rc.bottom) * 0.5;
        draw_moon_icon(rt, factory, stroke, moon_cx, moon_cy, 4.0 * s, dark_br)?;
        draw_text(
            rt,
            fmt_seg,
            dark_br,
            D2D_RECT_F {
                left: dark_rc.left + 13.0 * s,
                top: dark_rc.top,
                right: dark_rc.right - 3.0 * s,
                bottom: dark_rc.bottom,
            },
            pick(language, "深色玻璃", "Dark"),
        );
    }
    Ok(())
}

/// Draws an animated Mac segmented language switcher (`简体中文` / `English`).
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_segmented_language(
    rt: &ID2D1HwndRenderTarget,
    fmt_seg: &IDWriteTextFormat,
    track: D2D_RECT_F,
    zh_rc: D2D_RECT_F,
    en_rc: D2D_RECT_F,
    active_language: Language,
    spring_t: f32,
    p: &SettingsPalette,
    br_track: &ID2D1SolidColorBrush,
    br_track_bd: &ID2D1SolidColorBrush,
    br_text: &ID2D1SolidColorBrush,
    br_sub: &ID2D1SolidColorBrush,
    s: f32,
) -> Result<(), String> {
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        draw_segmented_shell(
            rt,
            track,
            zh_rc,
            en_rc,
            spring_t,
            p,
            br_track,
            br_track_bd,
            s,
        )?;

        let zh_active = active_language == Language::Zh;
        let zh_br = if zh_active { br_text } else { br_sub };
        let en_br = if !zh_active { br_text } else { br_sub };

        draw_text(rt, fmt_seg, zh_br, zh_rc, "简体中文");
        draw_text(rt, fmt_seg, en_br, en_rc, "English");
    }
    Ok(())
}

/// Draws an animated Mac toggle switch.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_mac_switch(
    rt: &ID2D1HwndRenderTarget,
    rect: D2D_RECT_F,
    t: f32,
    accent: &ID2D1SolidColorBrush,
    off_bg: &ID2D1SolidColorBrush,
    shadow: &ID2D1SolidColorBrush,
    knob: &ID2D1SolidColorBrush,
    hovered: bool,
    s: f32,
) {
    let t = t.clamp(0.0, 1.0);
    let h = rect.bottom - rect.top;
    let r = h * 0.5;
    let rr = D2D1_ROUNDED_RECT {
        rect,
        radiusX: r,
        radiusY: r,
    };
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        rt.FillRoundedRectangle(&rr, off_bg);
        if t > 0.01 {
            accent.SetOpacity(t);
            rt.FillRoundedRectangle(&rr, accent);
            accent.SetOpacity(1.0);
        }
        if hovered && let Ok(hov) = solid(rt, rgba(255, 255, 255, 0.25)) {
            rt.DrawRoundedRectangle(&rr, &hov, 1.2 * s, None);
        }

        let knob_r = r - 2.2 * s;
        let cx = (rect.left + r) + (rect.right - rect.left - h) * t;
        let cy = (rect.top + rect.bottom) * 0.5;
        let sh = D2D1_ELLIPSE {
            point: Vector2 {
                X: cx,
                Y: cy + 1.0 * s,
            },
            radiusX: knob_r,
            radiusY: knob_r,
        };
        rt.FillEllipse(&sh, shadow);
        let e = D2D1_ELLIPSE {
            point: Vector2 { X: cx, Y: cy },
            radiusX: knob_r,
            radiusY: knob_r,
        };
        rt.FillEllipse(&e, knob);
    }
}

unsafe fn draw_sun_icon(
    rt: &ID2D1HwndRenderTarget,
    stroke: &ID2D1StrokeStyle,
    cx: f32,
    cy: f32,
    r: f32,
    br: &ID2D1SolidColorBrush,
) {
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        let e = D2D1_ELLIPSE {
            point: Vector2 { X: cx, Y: cy },
            radiusX: r * 0.56,
            radiusY: r * 0.56,
        };
        rt.DrawEllipse(&e, br, 1.25, None);
        for i in 0..8 {
            let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
            let (sin_a, cos_a) = ang.sin_cos();
            rt.DrawLine(
                Vector2 {
                    X: cx + cos_a * r * 0.9,
                    Y: cy + sin_a * r * 0.9,
                },
                Vector2 {
                    X: cx + cos_a * r * 1.25,
                    Y: cy + sin_a * r * 1.25,
                },
                br,
                1.15,
                stroke,
            );
        }
    }
}

unsafe fn draw_moon_icon(
    rt: &ID2D1HwndRenderTarget,
    factory: &ID2D1Factory,
    stroke: &ID2D1StrokeStyle,
    cx: f32,
    cy: f32,
    r: f32,
    br: &ID2D1SolidColorBrush,
) -> Result<(), String> {
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        let path = factory.CreatePathGeometry().map_err(|e| format!("{e}"))?;
        let sink = path.Open().map_err(|e| format!("{e}"))?;
        sink.BeginFigure(
            Vector2 {
                X: cx + r * 0.25,
                Y: cy - r * 0.95,
            },
            D2D1_FIGURE_BEGIN_HOLLOW,
        );
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: Vector2 {
                X: cx + r * 0.85,
                Y: cy + r * 0.45,
            },
            size: D2D_SIZE_F {
                width: r,
                height: r,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_LARGE,
        });
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: Vector2 {
                X: cx + r * 0.25,
                Y: cy - r * 0.95,
            },
            size: D2D_SIZE_F {
                width: r * 0.85,
                height: r * 0.85,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        sink.Close().map_err(|e| format!("{e}"))?;
        rt.DrawGeometry(&path, br, 1.25, stroke);
    }
    Ok(())
}

/// Middle-ellipsizes long file paths while keeping drive prefix and folder tail readable.
#[must_use]
pub fn shorten_path_middle(path: &str, max_chars: usize) -> String {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= max_chars || max_chars < 12 {
        return path.to_owned();
    }
    let head_len = (max_chars - 3) / 2;
    let tail_len = max_chars - 3 - head_len;
    let head: String = chars[..head_len].iter().collect();
    let tail: String = chars[chars.len() - tail_len..].iter().collect();
    format!("{head}...{tail}")
}

/// Reads current Ctrl/Alt/Shift/Win modifier mask synchronously during keydown handling.
#[must_use]
pub fn current_modifiers() -> u32 {
    let mut mods = 0_u32;
    // SAFETY: Queries modifier key states synchronously during `WM_KEYDOWN`/`WM_SYSKEYDOWN`.
    unsafe {
        if (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0 {
            mods |= MOD_MASK_CTRL;
        }
        if (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0 {
            mods |= MOD_MASK_ALT;
        }
        if (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0 {
            mods |= MOD_MASK_SHIFT;
        }
        if ((GetKeyState(i32::from(VK_LWIN.0)) as u16 & 0x8000) != 0)
            || ((GetKeyState(i32::from(VK_RWIN.0)) as u16 & 0x8000) != 0)
        {
            mods |= MOD_MASK_WIN;
        }
    }
    mods
}
