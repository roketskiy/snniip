//! Shared Direct2D window & control primitives (components layer) for Settings and Welcome pages.
//! All colors/sizes come from theme tokens; pages compose, never restyle.

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_FILLED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_HOLLOW;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_CLOSED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN;
use windows::Win32::Graphics::Direct2D::D2D1_ARC_SEGMENT;
use windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_LARGE;
use windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_SMALL;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_CLOCKWISE;
use windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1HwndRenderTarget;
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

/// Windowed-page palette: the V2 token set for the current theme mode.
pub use super::theme::UiTokens as SettingsPalette;

/// Optical hairline stroke width in physical pixels (0.5pt at window DPI).
#[must_use]
pub const fn hairline(s: f32) -> f32 {
    0.5 * s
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

/// Draws the two-level window shell: bg_deep chrome with the bg_base main
/// pane floated inside an 8pt gutter at pane radius. The pane keeps a
/// visible tonal step from the shell in both themes.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_window_shell(
    rt: &ID2D1HwndRenderTarget,
    client_w: f32,
    client_h: f32,
    p: &SettingsPalette,
    s: f32,
) {
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let deep = solid(rt, p.bg_deep.to_d2d()).expect("brush");
        rt.FillRectangle(
            &D2D_RECT_F {
                left: 0.0,
                top: 0.0,
                right: client_w,
                bottom: client_h,
            },
            &deep,
        );
        let inset = 8.0 * s;
        let pane_rect = D2D_RECT_F {
            left: inset,
            top: inset,
            right: client_w - inset,
            bottom: client_h - inset,
        };
        let radius = super::theme::RADIUS_PANE * s;
        let pane_rr = D2D1_ROUNDED_RECT {
            rect: pane_rect,
            radiusX: radius,
            radiusY: radius,
        };
        let pane_br = solid(rt, p.bg_base.to_d2d()).expect("brush");
        rt.FillRoundedRectangle(&pane_rr, &pane_br);
        let ring_br = solid(rt, p.border_muted.to_d2d()).expect("brush");
        rt.DrawRoundedRectangle(&pane_rr, &ring_br, hairline(s), None);
    }
}

/// Draws a quiet grouped card (L0.5): layer_01 fill, 0.5px inset ring, and
/// zero outward drop shadow so static cards never grow muddy halos.
pub unsafe fn draw_quiet_card(
    rt: &ID2D1HwndRenderTarget,
    rect: D2D_RECT_F,
    radius: f32,
    p: &SettingsPalette,
    s: f32,
) {
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let card_rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: radius,
            radiusY: radius,
        };
        let fill_br = solid(rt, p.layer_01.to_d2d()).expect("brush");
        rt.FillRoundedRectangle(&card_rr, &fill_br);
        let ring_br = solid(rt, p.border_muted.to_d2d()).expect("brush");
        rt.DrawRoundedRectangle(&card_rr, &ring_br, hairline(s), None);
    }
}

/// Draws a 0.5pt hairline row divider inside a grouped card.
pub unsafe fn draw_row_divider(
    rt: &ID2D1HwndRenderTarget,
    row: D2D_RECT_F,
    indent_left: f32,
    indent_right: f32,
    p: &SettingsPalette,
    s: f32,
) {
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let br = solid(rt, p.border_base.to_d2d()).expect("brush");
        rt.DrawLine(
            Vector2 {
                X: indent_left,
                Y: row.bottom,
            },
            Vector2 {
                X: indent_right,
                Y: row.bottom,
            },
            &br,
            hairline(s),
            None,
        );
    }
}

/// Draws a borderless Windows caption button: transparent at rest, quiet
/// overlay wash on hover, and the system close red only for Close hover.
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
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        if active {
            let bg_c = if is_close {
                p.close_hover
            } else if pressed {
                p.ghost_pressed_fill
            } else {
                p.ghost_hover_fill
            };
            if let Ok(bg_br) = solid(rt, bg_c.to_d2d()) {
                let rr = D2D1_ROUNDED_RECT {
                    rect,
                    radiusX: super::theme::RADIUS_BUTTON * s,
                    radiusY: super::theme::RADIUS_BUTTON * s,
                };
                rt.FillRoundedRectangle(&rr, &bg_br);
            }
        }
        let icon_c = if is_close && active {
            p.primary_text
        } else if active {
            p.text_base
        } else {
            p.text_muted
        };
        let Ok(icon_br) = solid(rt, icon_c.to_d2d()) else {
            return;
        };
        if is_close {
            let d = 4.0 * s;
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
            let d = 4.5 * s;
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

/// Draws the Snniip app tile: a neutral contrast fill with a crisp
/// viewfinder glyph (no gradient, no saturated brand blue).
pub unsafe fn draw_app_logo(
    rt: &ID2D1HwndRenderTarget,
    factory: &ID2D1Factory,
    stroke: &ID2D1StrokeStyle,
    rect: D2D_RECT_F,
    p: &SettingsPalette,
    s: f32,
) -> Result<(), String> {
    let w = (rect.right - rect.left).max(1.0);
    let corner = (w * 0.27).max(4.5 * s);
    let pad = w * 0.245;
    let arm = w * 0.155;
    let sw = (w * 0.075).max(1.25 * s);
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: corner,
            radiusY: corner,
        };
        let tile_br = solid(rt, p.primary_fill.to_d2d())?;
        rt.FillRoundedRectangle(&rr, &tile_br);
        let ring_br = solid(rt, p.primary_ring.to_d2d())?;
        rt.DrawRoundedRectangle(&rr, &ring_br, hairline(s), None);
        let glyph_br = solid(rt, p.primary_text.to_d2d())?;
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
        rt.DrawGeometry(&path, &glyph_br, sw, stroke);
    }
    Ok(())
}

/// Draws a setting row: a quiet monochrome line icon (never a colored
/// badge) plus the title/subtitle pair on the 4pt spacing grid.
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
    p: &SettingsPalette,
    s: f32,
) -> Result<(), String> {
    let icon_size = super::theme::SP_5 * s;
    let icon_left = row.left + super::theme::SP_5 * s;
    let icon_top = (row.top + row.bottom - icon_size) * 0.5;
    let icon_rc = D2D_RECT_F {
        left: icon_left,
        top: icon_top,
        right: icon_left + icon_size,
        bottom: icon_top + icon_size,
    };
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let glyph = solid(rt, p.icon_muted.to_d2d())?;
        draw_badge_glyph(rt, factory, stroke, icon_rc, kind, &glyph, s)?;
        let text_left = icon_rc.right + super::theme::SP_3 * s;
        draw_text(
            rt,
            fmt_title,
            br_title,
            D2D_RECT_F {
                left: text_left,
                top: row.top + 7.0 * s,
                right: text_right,
                bottom: row.top + 27.0 * s,
            },
            title,
        );
        draw_text(
            rt,
            fmt_sub,
            br_sub,
            D2D_RECT_F {
                left: text_left,
                top: row.top + 27.0 * s,
                right: text_right,
                bottom: row.bottom - 7.0 * s,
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

/// Width a hotkey field needs for the given shortcut label, so the field
/// hugs its keycaps instead of leaving an empty void on the left.
#[must_use]
pub fn hotkey_box_width(label: &str, s: f32) -> f32 {
    let parts: Vec<&str> = label.split('+').filter(|part| !part.is_empty()).collect();
    let caps: f32 = parts
        .iter()
        .map(|part| ((part.chars().count() as f32) * 7.2 + 13.0).max(24.0))
        .sum();
    let gaps = parts.len().saturating_sub(1) as f32 * 5.0;
    (caps + gaps + 16.0).clamp(96.0, 232.0) * s
}

/// Draws the hotkey recorder: a compact bordered field (sized by the caller
/// to the shortcut width) holding tactile keycaps. Recording swaps the
/// ring for the single blue focus token.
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
    s: f32,
) -> Result<(), String> {
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let radius = super::theme::RADIUS_BUTTON * s;
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: radius,
            radiusY: radius,
        };
        let fill_br = solid(rt, p.layer_02.to_d2d())?;
        rt.FillRoundedRectangle(&rr, &fill_br);
        let ring_c = if recording {
            p.border_focus
        } else if hovered {
            p.border_strong
        } else {
            p.border_base
        };
        let ring_br = solid(rt, ring_c.to_d2d())?;
        let ring_w = if recording { 1.25 * s } else { hairline(s) };
        rt.DrawRoundedRectangle(&rr, &ring_br, ring_w, None);

        if recording {
            let hint_br = solid(rt, p.text_muted.to_d2d())?;
            draw_text(
                rt,
                fmt_keycap,
                &hint_br,
                rect,
                pick(language, "请按下组合键...", "Press shortcut..."),
            );
            return Ok(());
        }

        let parts: Vec<&str> = hotkey_label
            .split('+')
            .filter(|part| !part.is_empty())
            .collect();
        let cap_h = 22.0 * s;
        let cap_y = (rect.top + rect.bottom - cap_h) * 0.5;
        let gap = 5.0 * s;
        let widths: Vec<f32> = parts
            .iter()
            .map(|part| ((part.chars().count() as f32) * 7.2 + 13.0).max(24.0) * s)
            .collect();
        let total_w: f32 =
            widths.iter().sum::<f32>() + (parts.len().saturating_sub(1) as f32) * gap;
        let mut cur_x = (rect.right - 6.0 * s - total_w).max(rect.left + 6.0 * s);
        let cap_fill = solid(rt, p.keycap_fill.to_d2d())?;
        let cap_ring = solid(rt, p.keycap_ring.to_d2d())?;
        let cap_shadow = solid(rt, p.border_strong.to_d2d())?;
        let cap_text = solid(rt, p.text_base.to_d2d())?;
        let cap_radius = 5.0 * s;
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
                    bottom: cap_rc.bottom + 1.0 * s,
                },
                radiusX: cap_radius,
                radiusY: cap_radius,
            };
            rt.FillRoundedRectangle(&sh_rr, &cap_shadow);
            let cap_rr = D2D1_ROUNDED_RECT {
                rect: cap_rc,
                radiusX: cap_radius,
                radiusY: cap_radius,
            };
            rt.FillRoundedRectangle(&cap_rr, &cap_fill);
            rt.DrawRoundedRectangle(&cap_rr, &cap_ring, hairline(s), None);
            draw_text(rt, fmt_keycap, &cap_text, cap_rc, part);
            cur_x += *w + gap;
        }
        if parts.is_empty() {
            let sub_br = solid(rt, p.text_muted.to_d2d())?;
            draw_text(
                rt,
                fmt_keycap,
                &sub_br,
                rect,
                pick(language, "未设置", "Not Set"),
            );
        }
    }
    Ok(())
}

/// Button weight. At most one Primary per screen; DestructiveGhost stays
/// quiet at rest and only turns danger-tinted on hover.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ButtonKind {
    Primary,
    Neutral,
    Ghost,
    DestructiveGhost,
}

/// Draws a button at the given weight. Primary is the neutral contrast fill
/// in both themes (ink in Light, elevated graphite in Dark), never blue.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_button(
    rt: &ID2D1HwndRenderTarget,
    fmt_btn: &IDWriteTextFormat,
    rect: D2D_RECT_F,
    label: &str,
    btn_state: ButtonVisualState,
    kind: ButtonKind,
    p: &SettingsPalette,
    s: f32,
) -> Result<(), String> {
    let is_pressed = btn_state == ButtonVisualState::Pressed;
    let is_hovered = btn_state == ButtonVisualState::Hovered;
    let radius = super::theme::RADIUS_BUTTON * s;
    let rr = D2D1_ROUNDED_RECT {
        rect,
        radiusX: radius,
        radiusY: radius,
    };
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let (fill_c, ring_c, text_c, raised) = match kind {
            ButtonKind::Primary => (
                if is_pressed {
                    p.primary_fill_pressed
                } else if is_hovered {
                    p.primary_fill_hover
                } else {
                    p.primary_fill
                },
                p.primary_ring,
                p.primary_text,
                true,
            ),
            ButtonKind::Neutral => (
                if is_pressed {
                    p.neutral_fill_pressed
                } else if is_hovered {
                    p.neutral_fill_hover
                } else {
                    p.neutral_fill
                },
                p.neutral_ring,
                p.text_base,
                true,
            ),
            ButtonKind::Ghost => (
                if is_pressed {
                    p.ghost_pressed_fill
                } else if is_hovered {
                    p.ghost_hover_fill
                } else {
                    p.bg_base
                },
                p.border_muted,
                if is_hovered || is_pressed {
                    p.text_base
                } else {
                    p.text_muted
                },
                false,
            ),
            ButtonKind::DestructiveGhost => (
                if is_hovered || is_pressed {
                    p.danger_hover_bg
                } else {
                    p.bg_base
                },
                p.border_muted,
                if is_hovered || is_pressed {
                    p.danger_fg
                } else {
                    p.text_muted
                },
                false,
            ),
        };
        let ghost = matches!(kind, ButtonKind::Ghost | ButtonKind::DestructiveGhost);
        let rest_ghost = ghost && !is_hovered && !is_pressed;
        if raised && !is_pressed {
            let sh_br = solid(rt, p.shadow_l1.to_d2d())?;
            let sh_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: rect.left,
                    top: rect.top + 1.0 * s,
                    right: rect.right,
                    bottom: rect.bottom + 1.0 * s,
                },
                radiusX: radius,
                radiusY: radius,
            };
            rt.FillRoundedRectangle(&sh_rr, &sh_br);
        }
        if !rest_ghost {
            let fill_br = solid(rt, fill_c.to_d2d())?;
            rt.FillRoundedRectangle(&rr, &fill_br);
        }
        if kind == ButtonKind::Primary || kind == ButtonKind::Neutral {
            let ring_br = solid(rt, ring_c.to_d2d())?;
            rt.DrawRoundedRectangle(&rr, &ring_br, hairline(s), None);
        }
        if kind == ButtonKind::Primary {
            let catch_br = solid(rt, p.primary_catchlight.to_d2d())?;
            rt.DrawLine(
                Vector2 {
                    X: rect.left + radius * 0.7,
                    Y: rect.top + hairline(s),
                },
                Vector2 {
                    X: rect.right - radius * 0.7,
                    Y: rect.top + hairline(s),
                },
                &catch_br,
                hairline(s),
                None,
            );
        }
        let fg_br = solid(rt, text_c.to_d2d())?;
        draw_text(rt, fmt_btn, &fg_br, rect, label);
    }
    Ok(())
}

/// Draws the segmented track and sliding pill: recessed track fill, an
/// elevated active pill, and borderless inactive halves.
#[allow(clippy::too_many_arguments)]
unsafe fn draw_segmented_shell(
    rt: &ID2D1HwndRenderTarget,
    track: D2D_RECT_F,
    left_rc: D2D_RECT_F,
    right_rc: D2D_RECT_F,
    spring_t: f32,
    p: &SettingsPalette,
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
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let track_rr = D2D1_ROUNDED_RECT {
            rect: track,
            radiusX: 8.0 * s,
            radiusY: 8.0 * s,
        };
        let track_br = solid(rt, p.segment_track_fill.to_d2d())?;
        rt.FillRoundedRectangle(&track_rr, &track_br);
        let track_ring = solid(rt, p.border_muted.to_d2d())?;
        rt.DrawRoundedRectangle(&track_rr, &track_ring, hairline(s), None);
        let sh_br = solid(rt, p.shadow_l1.to_d2d())?;
        let sh_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: pill_rc.left,
                top: pill_rc.top + 1.0 * s,
                right: pill_rc.right,
                bottom: pill_rc.bottom + 1.0 * s,
            },
            radiusX: 6.0 * s,
            radiusY: 6.0 * s,
        };
        rt.FillRoundedRectangle(&sh_rr, &sh_br);
        let pill_rr = D2D1_ROUNDED_RECT {
            rect: pill_rc,
            radiusX: 6.0 * s,
            radiusY: 6.0 * s,
        };
        let pill_br = solid(rt, p.segment_pill_fill.to_d2d())?;
        rt.FillRoundedRectangle(&pill_rr, &pill_br);
        let pill_ring = solid(rt, p.segment_pill_ring.to_d2d())?;
        rt.DrawRoundedRectangle(&pill_rr, &pill_ring, hairline(s), None);
    }
    Ok(())
}

/// Draws an animated segmented theme switcher (Light / Dark).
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
    s: f32,
) -> Result<(), String> {
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        draw_segmented_shell(rt, track, light_rc, dark_rc, spring_t, p, s)?;
        let light_active = active_theme == ThemeMode::Light;
        let active_br = solid(rt, p.text_base.to_d2d())?;
        let inactive_br = solid(rt, p.text_muted.to_d2d())?;
        let light_br = if light_active {
            &active_br
        } else {
            &inactive_br
        };
        let dark_br = if light_active {
            &inactive_br
        } else {
            &active_br
        };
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
            pick(language, "浅色", "Light"),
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
            pick(language, "深色", "Dark"),
        );
    }
    Ok(())
}

/// Draws an animated segmented language switcher (Simplified Chinese / English).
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
    s: f32,
) -> Result<(), String> {
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        draw_segmented_shell(rt, track, zh_rc, en_rc, spring_t, p, s)?;
        let zh_active = active_language == Language::Zh;
        let active_br = solid(rt, p.text_base.to_d2d())?;
        let inactive_br = solid(rt, p.text_muted.to_d2d())?;
        let zh_br = if zh_active { &active_br } else { &inactive_br };
        let en_br = if zh_active { &inactive_br } else { &active_br };
        draw_text(rt, fmt_seg, zh_br, zh_rc, "简体中文");
        draw_text(rt, fmt_seg, en_br, en_rc, "English");
    }
    Ok(())
}

/// Draws an animated toggle switch with tactile depth: recessed track,
/// neutral contrast on-fill (never saturated blue), and a shadowed thumb
/// that cross-fades its ink between the off and on states.
pub unsafe fn draw_mac_switch(
    rt: &ID2D1HwndRenderTarget,
    rect: D2D_RECT_F,
    t: f32,
    hovered: bool,
    p: &SettingsPalette,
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
    // SAFETY: Called within active BeginDraw / EndDraw on a valid render target.
    unsafe {
        let off_br = solid(rt, p.switch_off_fill.to_d2d()).expect("brush");
        rt.FillRoundedRectangle(&rr, &off_br);
        if t > 0.01 {
            let on_br = solid(rt, p.switch_on_fill.to_d2d()).expect("brush");
            on_br.SetOpacity(t);
            rt.FillRoundedRectangle(&rr, &on_br);
            on_br.SetOpacity(1.0);
        }
        let rim_c = if hovered {
            p.border_strong
        } else {
            p.border_muted
        };
        let rim_br = solid(rt, rim_c.to_d2d()).expect("brush");
        rt.DrawRoundedRectangle(&rr, &rim_br, hairline(s), None);
        let knob_r = r - 2.0 * s;
        let cx = (rect.left + r) + (rect.right - rect.left - h) * t;
        let cy = (rect.top + rect.bottom) * 0.5;
        let sh_br = solid(rt, p.shadow_thumb.to_d2d()).expect("brush");
        let sh = D2D1_ELLIPSE {
            point: Vector2 {
                X: cx,
                Y: cy + 1.0 * s,
            },
            radiusX: knob_r,
            radiusY: knob_r,
        };
        rt.FillEllipse(&sh, &sh_br);
        let thumb_off = solid(rt, p.switch_thumb_off.to_d2d()).expect("brush");
        let e = D2D1_ELLIPSE {
            point: Vector2 { X: cx, Y: cy },
            radiusX: knob_r,
            radiusY: knob_r,
        };
        rt.FillEllipse(&e, &thumb_off);
        if t > 0.01 {
            let thumb_on = solid(rt, p.switch_thumb_on.to_d2d()).expect("brush");
            thumb_on.SetOpacity(t);
            rt.FillEllipse(&e, &thumb_on);
            thumb_on.SetOpacity(1.0);
        }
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
