//! Floating always-on-top Pin window using `WS_EX_LAYERED` + `UpdateLayeredWindow`.

use std::path::PathBuf;
use std::ptr;

use windows::Win32::Foundation::COLORREF;
use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::POINT;
use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Foundation::WPARAM;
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
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::AppendMenuW;
use windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
use windows::Win32::UI::WindowsAndMessaging::CreatePopupMenu;
use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
use windows::Win32::UI::WindowsAndMessaging::DestroyMenu;
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
use windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
use windows::Win32::UI::WindowsAndMessaging::IDC_SIZEALL;
use windows::Win32::UI::WindowsAndMessaging::LoadCursorW;
use windows::Win32::UI::WindowsAndMessaging::MF_SEPARATOR;
use windows::Win32::UI::WindowsAndMessaging::MF_STRING;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::Win32::UI::WindowsAndMessaging::RegisterClassExW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE;
use windows::Win32::UI::WindowsAndMessaging::SetCursor;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
use windows::Win32::UI::WindowsAndMessaging::TPM_LEFTALIGN;
use windows::Win32::UI::WindowsAndMessaging::TPM_RETURNCMD;
use windows::Win32::UI::WindowsAndMessaging::TPM_TOPALIGN;
use windows::Win32::UI::WindowsAndMessaging::TrackPopupMenu;
use windows::Win32::UI::WindowsAndMessaging::ULW_ALPHA;
use windows::Win32::UI::WindowsAndMessaging::UpdateLayeredWindow;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;
use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDBLCLK;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEWHEEL;
use windows::Win32::UI::WindowsAndMessaging::WM_NCCREATE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;
use windows::Win32::UI::WindowsAndMessaging::WM_RBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_LAYERED;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST;
use windows::Win32::UI::WindowsAndMessaging::WS_POPUP;
use windows::core::PCWSTR;
use windows::core::w;

use crate::capture::save_bgra_png;
use crate::config::Language;
use crate::i18n::pick;
use crate::win32::copy_bgra_image;
use crate::win32::save_png_dialog;

/// Message posted to the main app window when a Pin window is closed (`wparam = hwnd_raw`).
pub const WM_PIN_CLOSED: u32 = WM_APP + 21;

const SHADOW_PAD: i32 = 12;

struct PinState {
    app_hwnd: HWND,
    language: Language,
    save_dir: PathBuf,
    bgra: Vec<u8>,
    width: u32,
    height: u32,
    zoom: f32,
    opacity: f32,
    dragging: bool,
    drag_start_cursor: POINT,
    drag_start_win: POINT,
}

/// Spawns a layered always-on-top Pin window at `(screen_x, screen_y)`.
#[allow(clippy::too_many_arguments)]
pub fn spawn_pin_window(
    app_hwnd: HWND,
    language: Language,
    save_dir: PathBuf,
    bgra: Vec<u8>,
    width: u32,
    height: u32,
    screen_x: i32,
    screen_y: i32,
) -> Result<HWND, String> {
    register_pin_class()?;

    let state = Box::new(PinState {
        app_hwnd,
        language,
        save_dir,
        bgra,
        width,
        height,
        zoom: 1.0,
        opacity: 1.0,
        dragging: false,
        drag_start_cursor: POINT::default(),
        drag_start_win: POINT::default(),
    });
    let state_ptr = Box::into_raw(state);

    let win_w = width as i32 + SHADOW_PAD * 2;
    let win_h = height as i32 + SHADOW_PAD * 2;

    // SAFETY: Creates a layered topmost popup window and transfers `state_ptr` ownership to `WM_NCCREATE`/`WM_NCDESTROY`.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            w!("SnniipPinClass"),
            w!("Snniip Pin"),
            WS_POPUP,
            screen_x - SHADOW_PAD,
            screen_y - SHADOW_PAD,
            win_w,
            win_h,
            None,
            None,
            Some(hinstance.into()),
            Some(state_ptr.cast()),
        )
        .map_err(|e| {
            drop(Box::from_raw(state_ptr));
            format!("CreateWindowExW(Pin) failed: {e}")
        })?;

        render_pin_layered(hwnd, &*state_ptr)?;
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        Ok(hwnd)
    }
}

fn register_pin_class() -> Result<(), String> {
    static REGISTERED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    REGISTERED
        .get_or_init(|| {
            // SAFETY: Registers `SnniipPinClass` once for the process.
            unsafe {
                let hinstance =
                    GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(pin_wnd_proc),
                    hInstance: hinstance.into(),
                    hCursor: LoadCursorW(None, IDC_SIZEALL).unwrap_or_default(),
                    lpszClassName: w!("SnniipPinClass"),
                    style: windows::Win32::UI::WindowsAndMessaging::CS_DBLCLKS,
                    ..Default::default()
                };
                if RegisterClassExW(&wc) == 0 {
                    return Err("RegisterClassExW(SnniipPinClass) failed".to_owned());
                }
            }
            Ok(())
        })
        .clone()
}

unsafe fn render_pin_layered(hwnd: HWND, state: &PinState) -> Result<(), String> {
    let scaled_w = ((state.width as f32 * state.zoom).round() as i32).max(24);
    let scaled_h = ((state.height as f32 * state.zoom).round() as i32).max(24);
    let total_w = scaled_w + SHADOW_PAD * 2;
    let total_h = scaled_h + SHADOW_PAD * 2;

    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: total_w,
            biHeight: -total_h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        bmiColors: [Default::default(); 1],
    };

    // SAFETY: Builds a premultiplied-alpha 32bpp DIB and commits it via `UpdateLayeredWindow`.
    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let mut bits_ptr: *mut core::ffi::c_void = ptr::null_mut();
        let bmp = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
            .map_err(|e| {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                format!("CreateDIBSection(Pin) failed: {e}")
            })?;

        if !bits_ptr.is_null() {
            let dst = std::slice::from_raw_parts_mut(
                bits_ptr.cast::<u8>(),
                (total_w as usize) * (total_h as usize) * 4,
            );
            synthesize_pin_pixels(
                dst,
                total_w,
                total_h,
                &state.bgra,
                state.width,
                state.height,
                scaled_w,
                scaled_h,
                state.opacity,
            );
        }

        let old_bmp = SelectObject(mem_dc, bmp.into());
        let mut win_rc = RECT::default();
        let _ = GetWindowRect(hwnd, &mut win_rc);
        let dst_pt = POINT {
            x: win_rc.left,
            y: win_rc.top,
        };
        let dst_size = SIZE {
            cx: total_w,
            cy: total_h,
        };
        let src_pt = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        let res = UpdateLayeredWindow(
            hwnd,
            Some(screen_dc),
            Some(&dst_pt),
            Some(&dst_size),
            Some(mem_dc),
            Some(&src_pt),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );

        let _ = SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
        res.map_err(|e| format!("UpdateLayeredWindow(Pin) failed: {e}"))
    }
}

#[allow(clippy::too_many_arguments)]
fn synthesize_pin_pixels(
    dst: &mut [u8],
    total_w: i32,
    total_h: i32,
    src_bgra: &[u8],
    src_w: u32,
    src_h: u32,
    scaled_w: i32,
    scaled_h: i32,
    opacity: f32,
) {
    dst.fill(0);
    // Subtle soft drop shadow behind the pinned image.
    let pad = SHADOW_PAD;
    for y in 0..total_h {
        let img_y = y - pad;
        for x in 0..total_w {
            let img_x = x - pad;
            let dst_idx = ((y as usize) * (total_w as usize) + (x as usize)) * 4;

            if img_x >= 0 && img_x < scaled_w && img_y >= 0 && img_y < scaled_h {
                let sx = ((img_x as f32 + 0.5) / scaled_w as f32 * src_w as f32 - 0.5)
                    .clamp(0.0, src_w.saturating_sub(1) as f32)
                    .round() as usize;
                let sy = ((img_y as f32 + 0.5) / scaled_h as f32 * src_h as f32 - 0.5)
                    .clamp(0.0, src_h.saturating_sub(1) as f32)
                    .round() as usize;
                let s_idx = (sy * (src_w as usize) + sx) * 4;
                let a = (f32::from(src_bgra[s_idx + 3]) / 255.0 * opacity).clamp(0.0, 1.0);
                dst[dst_idx] = (f32::from(src_bgra[s_idx]) * a).round() as u8;
                dst[dst_idx + 1] = (f32::from(src_bgra[s_idx + 1]) * a).round() as u8;
                dst[dst_idx + 2] = (f32::from(src_bgra[s_idx + 2]) * a).round() as u8;
                dst[dst_idx + 3] = (a * 255.0).round() as u8;
            } else {
                // Soft ambient shadow halo around non-transparent edges.
                let dx = if img_x < 0 {
                    -img_x
                } else if img_x >= scaled_w {
                    img_x - scaled_w + 1
                } else {
                    0
                };
                let dy = if img_y < 2 {
                    2 - img_y
                } else if img_y >= scaled_h + 2 {
                    img_y - (scaled_h + 2) + 1
                } else {
                    0
                };
                let dist = ((dx * dx + dy * dy) as f32).sqrt();
                if dist < (SHADOW_PAD as f32) {
                    let t = 1.0 - dist / (SHADOW_PAD as f32);
                    let shadow_a = (t * t * 0.24 * opacity * 255.0).round() as u8;
                    dst[dst_idx + 3] = shadow_a;
                }
            }
        }
    }
}

unsafe extern "system" fn pin_wnd_proc(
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

        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PinState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &mut *ptr;

        match msg {
            WM_LBUTTONDOWN => {
                let _ = SetForegroundWindow(hwnd);
                state.dragging = true;
                let _ = GetCursorPos(&mut state.drag_start_cursor);
                let mut rc = RECT::default();
                let _ = GetWindowRect(hwnd, &mut rc);
                state.drag_start_win = POINT {
                    x: rc.left,
                    y: rc.top,
                };
                windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(hwnd);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                if state.dragging {
                    let mut cur = POINT::default();
                    let _ = GetCursorPos(&mut cur);
                    let nx = state.drag_start_win.x + (cur.x - state.drag_start_cursor.x);
                    let ny = state.drag_start_win.y + (cur.y - state.drag_start_cursor.y);
                    let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowPos(
                        hwnd,
                        None,
                        nx,
                        ny,
                        0,
                        0,
                        windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE
                            | windows::Win32::UI::WindowsAndMessaging::SWP_NOZORDER
                            | windows::Win32::UI::WindowsAndMessaging::SWP_NOACTIVATE,
                    );
                }
                if let Ok(cur) = LoadCursorW(None, IDC_SIZEALL) {
                    let _ = SetCursor(Some(cur));
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                if state.dragging {
                    state.dragging = false;
                    let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
                }
                LRESULT(0)
            }
            WM_LBUTTONDBLCLK => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_KEYDOWN => {
                if wparam.0 as u16 == VK_ESCAPE.0 {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam.0 >> 16) as i16) as f32 / 120.0;
                state.zoom = (state.zoom + delta * 0.1).clamp(0.3, 3.0);
                let _ = render_pin_layered(hwnd, state);
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                show_pin_context_menu(hwnd, state);
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let _ = PostMessageW(
                    Some(state.app_hwnd),
                    WM_PIN_CLOSED,
                    WPARAM(hwnd.0 as usize),
                    LPARAM(0),
                );
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe fn show_pin_context_menu(hwnd: HWND, state: &mut PinState) {
    // SAFETY: Creates and shows a transient popup menu for the Pin window.
    unsafe {
        let Ok(hmenu) = CreatePopupMenu() else {
            return;
        };
        let l_copy: Vec<u16> = format!(
            "{}\0",
            pick(state.language, "复制到剪贴板", "Copy to Clipboard")
        )
        .encode_utf16()
        .collect();
        let l_save: Vec<u16> = format!(
            "{}\0",
            pick(state.language, "另存为 PNG...", "Save as PNG...")
        )
        .encode_utf16()
        .collect();
        let l_op100: Vec<u16> =
            format!("{}\0", pick(state.language, "透明度 100%", "Opacity 100%"))
                .encode_utf16()
                .collect();
        let l_op85: Vec<u16> = format!("{}\0", pick(state.language, "透明度 85%", "Opacity 85%"))
            .encode_utf16()
            .collect();
        let l_op65: Vec<u16> = format!("{}\0", pick(state.language, "透明度 65%", "Opacity 65%"))
            .encode_utf16()
            .collect();
        let l_close: Vec<u16> = format!("{}\0", pick(state.language, "关闭贴图", "Close Pin"))
            .encode_utf16()
            .collect();

        let _ = AppendMenuW(hmenu, MF_STRING, 1, PCWSTR(l_copy.as_ptr()));
        let _ = AppendMenuW(hmenu, MF_STRING, 2, PCWSTR(l_save.as_ptr()));
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(hmenu, MF_STRING, 3, PCWSTR(l_op100.as_ptr()));
        let _ = AppendMenuW(hmenu, MF_STRING, 4, PCWSTR(l_op85.as_ptr()));
        let _ = AppendMenuW(hmenu, MF_STRING, 5, PCWSTR(l_op65.as_ptr()));
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(hmenu, MF_STRING, 6, PCWSTR(l_close.as_ptr()));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(
            hmenu,
            TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            Some(0),
            hwnd,
            None,
        );
        let _ = DestroyMenu(hmenu);

        match cmd.0 {
            1 => {
                let _ = copy_bgra_image(hwnd, &state.bgra, state.width, state.height);
            }
            2 => {
                if let Ok(Some(path)) =
                    save_png_dialog(hwnd, &state.save_dir, "Snniip_Pin.png", state.language)
                {
                    let _ = save_bgra_png(&path, &state.bgra, state.width, state.height);
                }
            }
            3 => {
                state.opacity = 1.0;
                let _ = render_pin_layered(hwnd, state);
            }
            4 => {
                state.opacity = 0.85;
                let _ = render_pin_layered(hwnd, state);
            }
            5 => {
                state.opacity = 0.65;
                let _ = render_pin_layered(hwnd, state);
            }
            6 => {
                let _ = DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}
