//! Visible window enumeration (Z-order) and Windows 11 DWM rounded-corner radius detection.

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dwm::DWM_WINDOW_CORNER_PREFERENCE;
use windows::Win32::Graphics::Dwm::DWMWA_CLOAKED;
use windows::Win32::Graphics::Dwm::DWMWA_EXTENDED_FRAME_BOUNDS;
use windows::Win32::Graphics::Dwm::DWMWA_WINDOW_CORNER_PREFERENCE;
use windows::Win32::Graphics::Dwm::DWMWCP_DEFAULT;
use windows::Win32::Graphics::Dwm::DWMWCP_DONOTROUND;
use windows::Win32::Graphics::Dwm::DWMWCP_ROUND;
use windows::Win32::Graphics::Dwm::DWMWCP_ROUNDSMALL;
use windows::Win32::Graphics::Dwm::DwmGetWindowAttribute;
use windows::Win32::Graphics::Gdi::GetMonitorInfoW;
use windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST;
use windows::Win32::Graphics::Gdi::MONITORINFO;
use windows::Win32::Graphics::Gdi::MonitorFromWindow;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::EnumWindows;
use windows::Win32::UI::WindowsAndMessaging::GWL_EXSTYLE;
use windows::Win32::UI::WindowsAndMessaging::GWL_STYLE;
use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;
use windows::Win32::UI::WindowsAndMessaging::GetLayeredWindowAttributes;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongW;
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use windows::Win32::UI::WindowsAndMessaging::IsIconic;
use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
use windows::Win32::UI::WindowsAndMessaging::IsZoomed;
use windows::Win32::UI::WindowsAndMessaging::LWA_ALPHA;
use windows::Win32::UI::WindowsAndMessaging::WS_CAPTION;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_LAYERED;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TRANSPARENT;
use windows::Win32::UI::WindowsAndMessaging::WS_THICKFRAME;
use windows_core::BOOL;

use super::frame::RectI;
use crate::win32::ScreenBounds;
use crate::win32::dpi::virtual_screen_bounds;
use crate::win32::dpi::window_dpi_scale;

/// Detected top-level desktop window in front-to-back Z-order.
#[derive(Clone, Copy, Debug)]
pub struct DetectedWindow {
    pub hwnd_raw: isize,
    pub rect: RectI,
    pub corner_radius: f32,
}

struct EnumContext {
    self_pid: u32,
    bounds: ScreenBounds,
    windows: Vec<DetectedWindow>,
}

/// Enumerates all visible, non-cloaked desktop windows in Z-order and computes their rounded corner radius.
#[must_use]
pub fn detect_windows() -> Vec<DetectedWindow> {
    // SAFETY: `GetCurrentProcessId` takes no pointers; `EnumWindows` invokes `enum_proc` synchronously.
    let mut ctx = EnumContext {
        self_pid: unsafe { GetCurrentProcessId() },
        bounds: virtual_screen_bounds(),
        windows: Vec::with_capacity(32),
    };
    let lparam = LPARAM((&raw mut ctx) as isize);
    // SAFETY: `ctx` lives on stack for the entire synchronous duration of `EnumWindows`.
    unsafe {
        let _ = EnumWindows(Some(enum_window_proc), lparam);
    }
    ctx.windows
}

/// Computes the physical-pixel corner radius of a Win32 window on Windows 11.
#[must_use]
pub fn window_corner_radius(hwnd: HWND, rect: RectI) -> f32 {
    // SAFETY: `IsZoomed` reads window maximized state.
    if unsafe { IsZoomed(hwnd) }.as_bool() {
        return 0.0;
    }
    if is_fullscreen_or_snapped_edge(hwnd, rect) {
        return 0.0;
    }

    let mut pref = DWM_WINDOW_CORNER_PREFERENCE(DWMWCP_DEFAULT.0);
    // SAFETY: `DwmGetWindowAttribute` writes a 4-byte `DWM_WINDOW_CORNER_PREFERENCE`.
    let dwm_res = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw mut pref).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
    };

    let scale = window_dpi_scale(hwnd);
    if dwm_res.is_ok() {
        if pref == DWMWCP_DONOTROUND {
            return 0.0;
        }
        if pref == DWMWCP_ROUND {
            return 8.0 * scale;
        }
        if pref == DWMWCP_ROUNDSMALL {
            return 4.0 * scale;
        }
    }

    // `DWMWCP_DEFAULT`: Windows 11 rounds top-level windows that have caption or sizing frame.
    // SAFETY: `GetWindowLongW(GWL_STYLE)` reads window style bits.
    let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32;
    if (style & (WS_CAPTION.0 | WS_THICKFRAME.0)) != 0 {
        8.0 * scale
    } else {
        0.0
    }
}

fn is_fullscreen_or_snapped_edge(hwnd: HWND, rect: RectI) -> bool {
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `MonitorFromWindow` and `GetMonitorInfoW` read monitor bounds into stack `MONITORINFO`.
    let ok = unsafe {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(hmon, &mut mi).as_bool()
    };
    if !ok {
        return false;
    }
    let mon_w = mi.rcMonitor.right - mi.rcMonitor.left;
    let mon_h = mi.rcMonitor.bottom - mi.rcMonitor.top;
    rect.width >= mon_w && rect.height >= mon_h
}

unsafe extern "system" fn enum_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` points to `EnumContext` on the caller stack during `EnumWindows`.
    let ctx = unsafe { &mut *(lparam.0 as *mut EnumContext) };

    // SAFETY: Standard read-only Win32 window state checks.
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return BOOL(1);
        }

        let mut pid: u32 = 0;
        let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == ctx.self_pid {
            return BOOL(1);
        }

        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex_style & (WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0)) != 0 {
            return BOOL(1);
        }
        if (ex_style & WS_EX_LAYERED.0) != 0 {
            let mut alpha: u8 = 255;
            let mut flags =
                windows::Win32::UI::WindowsAndMessaging::LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
            if GetLayeredWindowAttributes(hwnd, None, Some(&mut alpha), Some(&mut flags)).is_ok()
                && (flags & LWA_ALPHA).0 != 0
                && alpha == 0
            {
                return BOOL(1);
            }
        }

        let mut cls_buf = [0_u16; 64];
        let cls_len = GetClassNameW(hwnd, &mut cls_buf);
        if cls_len > 0 {
            let cls_name = String::from_utf16_lossy(&cls_buf[..cls_len as usize]);
            if matches!(
                cls_name.as_str(),
                "Progman" | "WorkerW" | "Windows.UI.Core.CoreWindow"
            ) {
                return BOOL(1);
            }
        }

        let mut cloaked: u32 = 0;
        let cloak_ok = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        );
        if cloak_ok.is_ok() && cloaked != 0 {
            return BOOL(1);
        }

        let mut frame = RECT::default();
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut frame).cast(),
            size_of::<RECT>() as u32,
        )
        .is_err()
            && GetWindowRect(hwnd, &mut frame).is_err()
        {
            return BOOL(1);
        }

        let width = frame.right - frame.left;
        let height = frame.bottom - frame.top;
        if width < 24 || height < 24 {
            return BOOL(1);
        }

        let rect = RectI {
            x: frame.left,
            y: frame.top,
            width,
            height,
        }
        .clamp_to(ctx.bounds);
        if rect.width < 24 || rect.height < 24 {
            return BOOL(1);
        }
        let corner_radius = window_corner_radius(hwnd, rect);
        ctx.windows.push(DetectedWindow {
            hwnd_raw: hwnd.0 as isize,
            rect,
            corner_radius,
        });
    }

    BOOL(1)
}
