//! Bottom-right macOS-style lightweight screenshot preview toast (`WS_EX_LAYERED`).

use std::path::PathBuf;
use std::ptr;

use windows::Win32::Foundation::COLORREF;
use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::POINT;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U;
use windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_HOLLOW;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN;
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
use windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_INTERPOLATION_MODE_LINEAR;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_CAP_STYLE_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT;
use windows::Win32::Graphics::Direct2D::D2D1_EXTEND_MODE_CLAMP;
use windows::Win32::Graphics::Direct2D::D2D1_FACTORY_TYPE_SINGLE_THREADED;
use windows::Win32::Graphics::Direct2D::D2D1_GAMMA_2_2;
use windows::Win32::Graphics::Direct2D::D2D1_LINE_JOIN_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_RENDER_TARGET_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::Direct2D::D2D1_STROKE_STYLE_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE;
use windows::Win32::Graphics::Direct2D::D2D1CreateFactory;
use windows::Win32::Graphics::Direct2D::ID2D1DCRenderTarget;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1RenderTarget;
use windows::Win32::Graphics::DirectWrite::DWRITE_FACTORY_TYPE_SHARED;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_SEMI_BOLD;
use windows::Win32::Graphics::DirectWrite::DWRITE_PARAGRAPH_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_WORD_WRAPPING_NO_WRAP;
use windows::Win32::Graphics::DirectWrite::DWriteCreateFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteFactory;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::AC_SRC_ALPHA;
use windows::Win32::Graphics::Gdi::AC_SRC_OVER;
use windows::Win32::Graphics::Gdi::BI_RGB;
use windows::Win32::Graphics::Gdi::BITMAPINFO;
use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
use windows::Win32::Graphics::Gdi::BLENDFUNCTION;
use windows::Win32::Graphics::Gdi::CreateCompatibleDC;
use windows::Win32::Graphics::Gdi::CreateDIBSection;
use windows::Win32::Graphics::Gdi::DIB_RGB_COLORS;
use windows::Win32::Graphics::Gdi::DeleteDC;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::Graphics::Gdi::GetDC;
use windows::Win32::Graphics::Gdi::ReleaseDC;
use windows::Win32::Graphics::Gdi::SelectObject;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
use windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;
use windows::Win32::UI::WindowsAndMessaging::RegisterClassExW;
use windows::Win32::UI::WindowsAndMessaging::SPI_GETWORKAREA;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE;
use windows::Win32::UI::WindowsAndMessaging::SetTimer;
use windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
use windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;
use windows::Win32::UI::WindowsAndMessaging::ULW_ALPHA;
use windows::Win32::UI::WindowsAndMessaging::UpdateLayeredWindow;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_NCCREATE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;
use windows::Win32::UI::WindowsAndMessaging::WM_TIMER;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_LAYERED;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_NOACTIVATE;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST;
use windows::Win32::UI::WindowsAndMessaging::WS_POPUP;
use windows::core::HSTRING;
use windows::core::PCWSTR;
use windows::core::w;
use windows_numerics::Vector2;

use super::spring::QpcClock;
use super::spring::SpringValue;
use super::theme::MacTheme;
use crate::config::ThemeMode;

const TOAST_TIMER_ID: usize = 1;

/// Posted to `notify_hwnd` when a toast popup finishes and is destroyed.
pub const WM_TOAST_CLOSED: u32 = WM_APP + 24;

struct ToastState {
    notify_hwnd: Option<HWND>,
    target_x: i32,
    target_y: i32,
    width: i32,
    height: i32,
    slide_y: SpringValue,
    opacity: SpringValue,
    clock: QpcClock,
    elapsed_ms: f32,
    saved_path: Option<PathBuf>,
    surface_bgra: Vec<u8>,
}

/// Shows a transient Mac-style thumbnail preview card at the bottom-right corner of the work area.
pub fn show_capture_toast(
    theme_mode: ThemeMode,
    thumb_bgra: &[u8],
    thumb_w: u32,
    thumb_h: u32,
    title: &str,
    subtitle: &str,
    saved_path: Option<PathBuf>,
) {
    show_capture_toast_with_notify(
        theme_mode, thumb_bgra, thumb_w, thumb_h, title, subtitle, saved_path, None,
    );
}

/// Shows a transient Mac-style thumbnail preview card and optionally notifies `notify_hwnd` on close.
#[allow(clippy::too_many_arguments)]
pub fn show_capture_toast_with_notify(
    theme_mode: ThemeMode,
    thumb_bgra: &[u8],
    thumb_w: u32,
    thumb_h: u32,
    title: &str,
    subtitle: &str,
    saved_path: Option<PathBuf>,
    notify_hwnd: Option<HWND>,
) {
    if register_toast_class().is_err() {
        if let Some(nh) = notify_hwnd {
            // SAFETY: Posts `WM_TOAST_CLOSED` so a waiting worker process does not hang.
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                    Some(nh),
                    WM_TOAST_CLOSED,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
        return;
    }

    // SAFETY: Queries system DPI for crisp toast sizing on high-DPI screens.
    let scale = (unsafe { GetDpiForSystem() } as f32 / 96.0).max(1.0);
    let card_w = (304.0 * scale).round() as i32;
    let card_h = (88.0 * scale).round() as i32;
    let mut work = windows::Win32::Foundation::RECT::default();
    // SAFETY: Queries the primary monitor work area rectangle.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut work).cast()),
            Default::default(),
        );
    }
    let margin = (18.0 * scale).round() as i32;
    let target_x = (work.right - card_w - margin).max(16);
    let target_y = (work.bottom - card_h - margin).max(16);

    let surface_bgra = match render_toast_card(
        theme_mode,
        card_w as u32,
        card_h as u32,
        scale,
        thumb_bgra,
        thumb_w,
        thumb_h,
        title,
        subtitle,
    ) {
        Ok(buf) => buf,
        Err(_) => {
            if let Some(nh) = notify_hwnd {
                // SAFETY: Posts `WM_TOAST_CLOSED` if rendering failed so a waiting worker can exit.
                unsafe {
                    let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                        Some(nh),
                        WM_TOAST_CLOSED,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
            return;
        }
    };

    let mut slide_y = SpringValue::new(26.0, 320.0, 30.0);
    slide_y.set_target(0.0);
    let mut opacity = SpringValue::new(0.0, 260.0, 28.0);
    opacity.set_target(1.0);

    let state = Box::new(ToastState {
        notify_hwnd,
        target_x,
        target_y,
        width: card_w,
        height: card_h,
        slide_y,
        opacity,
        clock: QpcClock::new(),
        elapsed_ms: 0.0,
        saved_path,
        surface_bgra,
    });
    let state_ptr = Box::into_raw(state);

    // SAFETY: Creates layered toast popup window and starts animation timer.
    unsafe {
        let Ok(hinstance) = GetModuleHandleW(None) else {
            drop(Box::from_raw(state_ptr));
            return;
        };
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("SnniipToastClass"),
            w!("Snniip Toast"),
            WS_POPUP,
            target_x,
            target_y + 26,
            card_w,
            card_h,
            None,
            None,
            Some(hinstance.into()),
            Some(state_ptr.cast()),
        ) else {
            drop(Box::from_raw(state_ptr));
            return;
        };

        let _ = present_toast(hwnd, &*state_ptr);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetTimer(Some(hwnd), TOAST_TIMER_ID, 16, None);
    }
}

fn register_toast_class() -> Result<(), String> {
    static REGISTERED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    REGISTERED
        .get_or_init(|| {
            // SAFETY: Registers `SnniipToastClass` once for the process.
            unsafe {
                let hinstance =
                    GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(toast_wnd_proc),
                    hInstance: hinstance.into(),
                    lpszClassName: w!("SnniipToastClass"),
                    ..Default::default()
                };
                if RegisterClassExW(&wc) == 0 {
                    return Err("RegisterClassExW(SnniipToastClass) failed".to_owned());
                }
            }
            Ok(())
        })
        .clone()
}

/// Renders an unpremultiplied BGRA toast preview image for deterministic E2E verification.
pub fn render_toast_preview(
    mode: ThemeMode,
    title: &str,
    subtitle: &str,
    scale: f32,
) -> Result<(Vec<u8>, u32, u32), String> {
    let s = scale.max(1.0);
    let w = (304.0 * s).round() as u32;
    let h = (88.0 * s).round() as u32;
    let mut bgra = render_toast_card(mode, w, h, s, &[], 0, 0, title, subtitle)?;
    for px in bgra.as_chunks_mut::<4>().0.iter_mut() {
        let a = px[3];
        if a > 0 && a < 255 {
            px[0] = ((u16::from(px[0]) * 255) / u16::from(a)).min(255) as u8;
            px[1] = ((u16::from(px[1]) * 255) / u16::from(a)).min(255) as u8;
            px[2] = ((u16::from(px[2]) * 255) / u16::from(a)).min(255) as u8;
        }
    }
    Ok((bgra, w, h))
}

#[allow(clippy::too_many_arguments)]
fn render_toast_card(
    mode: ThemeMode,
    w_px: u32,
    h_px: u32,
    s: f32,
    thumb_bgra: &[u8],
    thumb_w: u32,
    thumb_h: u32,
    title: &str,
    subtitle: &str,
) -> Result<Vec<u8>, String> {
    let theme = MacTheme::for_mode(mode);
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w_px as i32,
            biHeight: -(h_px as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        bmiColors: [Default::default(); 1],
    };

    // SAFETY: Renders the toast card using Direct2D `ID2D1DCRenderTarget` into a premultiplied DIB.
    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let mut bits_ptr: *mut core::ffi::c_void = ptr::null_mut();
        let bmp = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
            .map_err(|e| {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                format!("{e}")
            })?;
        let old_obj = SelectObject(mem_dc, bmp.into());

        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
            .map_err(|e| format!("{e}"))?;
        let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        let rt: ID2D1DCRenderTarget = factory
            .CreateDCRenderTarget(&rt_props)
            .map_err(|e| format!("{e}"))?;
        rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let bind_rc = windows::Win32::Foundation::RECT {
            left: 0,
            top: 0,
            right: w_px as i32,
            bottom: h_px as i32,
        };
        rt.BindDC(mem_dc, &bind_rc).map_err(|e| format!("{e}"))?;

        let dwrite: IDWriteFactory =
            DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).map_err(|e| format!("{e}"))?;
        let fmt_title = dwrite
            .CreateTextFormat(
                w!("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                13.5 * s,
                w!("zh-CN"),
            )
            .map_err(|e| format!("{e}"))?;
        let _ = fmt_title.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = fmt_title.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
        let fmt_sub = dwrite
            .CreateTextFormat(
                w!("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                11.5 * s,
                w!("zh-CN"),
            )
            .map_err(|e| format!("{e}"))?;
        let _ = fmt_sub.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = fmt_sub.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);

        rt.BeginDraw();
        rt.Clear(Some(&D2D1_COLOR_F {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        }));

        let card_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: 6.0 * s,
                top: 4.0 * s,
                right: w_px as f32 - 6.0 * s,
                bottom: h_px as f32 - 8.0 * s,
            },
            radiusX: 14.0 * s,
            radiusY: 14.0 * s,
        };
        let sh_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: 5.0 * s,
                top: 6.0 * s,
                right: w_px as f32 - 5.0 * s,
                bottom: h_px as f32 - 4.0 * s,
            },
            radiusX: 15.0 * s,
            radiusY: 15.0 * s,
        };
        let sh_br = rt
            .CreateSolidColorBrush(&theme.shadow_ambient.to_d2d(), None)
            .map_err(|e| format!("{e}"))?;
        rt.FillRoundedRectangle(&sh_rr, &sh_br);

        let bg_color = match mode {
            ThemeMode::Light => D2D1_COLOR_F {
                r: 0.98,
                g: 0.985,
                b: 0.995,
                a: 0.97,
            },
            ThemeMode::Dark => D2D1_COLOR_F {
                r: 0.145,
                g: 0.155,
                b: 0.185,
                a: 0.97,
            },
        };
        let bg_br = rt
            .CreateSolidColorBrush(&bg_color, None)
            .map_err(|e| format!("{e}"))?;
        let border_br = rt
            .CreateSolidColorBrush(&theme.glass_border.to_d2d(), None)
            .map_err(|e| format!("{e}"))?;
        rt.FillRoundedRectangle(&card_rr, &bg_br);
        rt.DrawRoundedRectangle(&card_rr, &border_br, 1.0, None);
        let hi_br = rt
            .CreateSolidColorBrush(&theme.glass_inner_highlight.with_alpha(0.35), None)
            .map_err(|e| format!("{e}"))?;
        rt.DrawLine(
            Vector2 {
                X: card_rr.rect.left + card_rr.radiusX,
                Y: card_rr.rect.top + 1.0,
            },
            Vector2 {
                X: card_rr.rect.right - card_rr.radiusX,
                Y: card_rr.rect.top + 1.0,
            },
            &hi_br,
            1.0,
            None,
        );

        // Premultiplied copy of thumbnail for D2D bitmap.
        if thumb_w > 0
            && thumb_h > 0
            && thumb_bgra.len() == (thumb_w as usize) * (thumb_h as usize) * 4
        {
            let mut premul = vec![0_u8; thumb_bgra.len()];
            for (s, d) in thumb_bgra
                .as_chunks::<4>()
                .0
                .iter()
                .zip(premul.as_chunks_mut::<4>().0.iter_mut())
            {
                let a = f32::from(s[3]) / 255.0;
                d[0] = (f32::from(s[0]) * a).round() as u8;
                d[1] = (f32::from(s[1]) * a).round() as u8;
                d[2] = (f32::from(s[2]) * a).round() as u8;
                d[3] = s[3];
            }
            let bmp_props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
            };
            if let Ok(d2d_thumb) = rt.CreateBitmap(
                D2D_SIZE_U {
                    width: thumb_w,
                    height: thumb_h,
                },
                Some(premul.as_ptr().cast()),
                thumb_w * 4,
                &bmp_props,
            ) {
                let box_w = 56.0_f32 * s;
                let box_h = 50.0_f32 * s;
                let ratio = (box_w / thumb_w as f32).min(box_h / thumb_h as f32);
                let dw = thumb_w as f32 * ratio;
                let dh = thumb_h as f32 * ratio;
                let dx = 18.0 * s + (box_w - dw) * 0.5;
                let dy = 14.0 * s + (box_h - dh) * 0.5;
                let dst_rc = D2D_RECT_F {
                    left: dx,
                    top: dy,
                    right: dx + dw,
                    bottom: dy + dh,
                };
                rt.DrawBitmap(
                    &d2d_thumb,
                    Some(&dst_rc),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
        } else if let Some((r, g, b)) = parse_hex_color(subtitle) {
            let swatch_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: 20.0 * s,
                    top: 16.0 * s,
                    right: 68.0 * s,
                    bottom: 64.0 * s,
                },
                radiusX: 11.0 * s,
                radiusY: 11.0 * s,
            };
            if let Ok(sw_br) = rt.CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a: 1.0 }, None) {
                rt.FillRoundedRectangle(&swatch_rr, &sw_br);
                rt.DrawRoundedRectangle(&swatch_rr, &border_br, 1.0, None);
            }
        } else {
            // Draw Snniip App badge icon for system/startup notifications.
            let icon_rc = D2D_RECT_F {
                left: 20.0 * s,
                top: 17.0 * s,
                right: 66.0 * s,
                bottom: 63.0 * s,
            };
            draw_toast_app_logo(&rt, &factory, icon_rc, s)?;
        }

        let fg = rt
            .CreateSolidColorBrush(&theme.icon_primary.to_d2d(), None)
            .map_err(|e| format!("{e}"))?;
        let muted = rt
            .CreateSolidColorBrush(&theme.icon_muted.with_alpha(0.92), None)
            .map_err(|e| format!("{e}"))?;
        let title_w: Vec<u16> = title.encode_utf16().collect();
        let sub_w: Vec<u16> = subtitle.encode_utf16().collect();
        let text_left = 80.0 * s;
        rt.DrawText(
            &title_w,
            &fmt_title,
            &D2D_RECT_F {
                left: text_left,
                top: 17.0 * s,
                right: w_px as f32 - 14.0 * s,
                bottom: 40.0 * s,
            },
            &fg,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
        );
        rt.DrawText(
            &sub_w,
            &fmt_sub,
            &D2D_RECT_F {
                left: text_left,
                top: 41.0 * s,
                right: w_px as f32 - 14.0 * s,
                bottom: 63.0 * s,
            },
            &muted,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
        );
        let _ = rt.EndDraw(None, None);

        let byte_len = (w_px as usize) * (h_px as usize) * 4;
        let mut out = vec![0_u8; byte_len];
        if !bits_ptr.is_null() {
            ptr::copy_nonoverlapping(bits_ptr.cast::<u8>(), out.as_mut_ptr(), byte_len);
        }

        let _ = SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
        Ok(out)
    }
}

unsafe fn present_toast(hwnd: HWND, state: &ToastState) -> Result<(), String> {
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: state.width,
            biHeight: -state.height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        bmiColors: [Default::default(); 1],
    };

    // SAFETY: Copies pre-rendered card pixels into a DIB and updates the layered window alpha/position.
    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let mut bits_ptr: *mut core::ffi::c_void = ptr::null_mut();
        let bmp = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
            .map_err(|e| {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                format!("{e}")
            })?;
        if !bits_ptr.is_null() {
            ptr::copy_nonoverlapping(
                state.surface_bgra.as_ptr(),
                bits_ptr.cast::<u8>(),
                state.surface_bgra.len(),
            );
        }
        let old_obj = SelectObject(mem_dc, bmp.into());

        let pt_dst = POINT {
            x: state.target_x,
            y: state.target_y + state.slide_y.value.round() as i32,
        };
        let size = SIZE {
            cx: state.width,
            cy: state.height,
        };
        let pt_src = POINT { x: 0, y: 0 };
        let alpha_byte = (state.opacity.value.clamp(0.0, 1.0) * 255.0).round() as u8;
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha_byte,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        let _ = UpdateLayeredWindow(
            hwnd,
            Some(screen_dc),
            Some(&pt_dst),
            Some(&size),
            Some(mem_dc),
            Some(&pt_src),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );

        let _ = SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
    }
    Ok(())
}

unsafe extern "system" fn toast_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: Standard Win32 user-data pointer lifecycle (`WM_NCCREATE` .. `WM_NCDESTROY`).
    unsafe {
        if msg == WM_NCCREATE {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToastState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &mut *ptr;

        match msg {
            WM_TIMER => {
                let dt = state.clock.tick_dt();
                state.elapsed_ms += dt * 1000.0;
                if state.elapsed_ms > 2800.0 {
                    state.opacity.set_target(0.0);
                    state.slide_y.set_target(14.0);
                }
                let moving_y = state.slide_y.step(dt);
                let moving_a = state.opacity.step(dt);
                if state.elapsed_ms > 2800.0 && state.opacity.value <= 0.03 {
                    let _ = KillTimer(Some(hwnd), TOAST_TIMER_ID);
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                if moving_y || moving_a || state.elapsed_ms < 500.0 {
                    let _ = present_toast(hwnd, state);
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                if let Some(ref path) = state.saved_path {
                    let arg = HSTRING::from(format!("/select,\"{}\"", path.display()));
                    let _ = ShellExecuteW(
                        None,
                        w!("open"),
                        w!("explorer.exe"),
                        PCWSTR(arg.as_ptr()),
                        PCWSTR::null(),
                        SW_SHOW,
                    );
                }
                let _ = KillTimer(Some(hwnd), TOAST_TIMER_ID);
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_NCDESTROY => {
                if let Some(nh) = state.notify_hwnd {
                    let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                        Some(nh),
                        WM_TOAST_CLOSED,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn parse_hex_color(s: &str) -> Option<(f32, f32, f32)> {
    let hex = s.trim().strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some((
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
    ))
}

unsafe fn draw_toast_app_logo(
    rt: &ID2D1DCRenderTarget,
    factory: &ID2D1Factory,
    rect: D2D_RECT_F,
    s: f32,
) -> Result<(), String> {
    let stops = [
        D2D1_GRADIENT_STOP {
            position: 0.0,
            color: D2D1_COLOR_F {
                r: 38.0 / 255.0,
                g: 152.0 / 255.0,
                b: 1.0,
                a: 1.0,
            },
        },
        D2D1_GRADIENT_STOP {
            position: 1.0,
            color: D2D1_COLOR_F {
                r: 74.0 / 255.0,
                g: 86.0 / 255.0,
                b: 232.0 / 255.0,
                a: 1.0,
            },
        },
    ];
    // SAFETY: Draws a rounded gradient App icon with crisp white viewfinder corners inside `BeginDraw`.
    unsafe {
        let stop_col = ID2D1RenderTarget::CreateGradientStopCollection(
            rt,
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )
        .map_err(|e| format!("{e}"))?;
        let grad_props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: Vector2 {
                X: 0.0,
                Y: rect.top,
            },
            endPoint: Vector2 {
                X: 0.0,
                Y: rect.bottom,
            },
        };
        let grad = rt
            .CreateLinearGradientBrush(&grad_props, None, &stop_col)
            .map_err(|e| format!("{e}"))?;
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: 11.5 * s,
            radiusY: 11.5 * s,
        };
        rt.FillRoundedRectangle(&rr, &grad);

        let hi = rt
            .CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: 0.35,
                },
                None,
            )
            .map_err(|e| format!("{e}"))?;
        rt.DrawRoundedRectangle(&rr, &hi, 1.0 * s, None);

        let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            miterLimit: 4.0,
            ..Default::default()
        };
        let stroke = factory
            .CreateStrokeStyle(&stroke_props, None)
            .map_err(|e| format!("{e}"))?;
        let white = rt
            .CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: 0.96,
                },
                None,
            )
            .map_err(|e| format!("{e}"))?;

        let pad = 11.0 * s;
        let l = rect.left + pad;
        let t = rect.top + pad;
        let r = rect.right - pad;
        let b = rect.bottom - pad;
        let arm = 6.5 * s;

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
        rt.DrawGeometry(&path, &white, 2.2 * s, &stroke);
    }
    Ok(())
}
