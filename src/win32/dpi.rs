//! Per-Monitor DPI V2 initialization and virtual screen geometry helpers.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext;
use windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics;
use windows::Win32::UI::WindowsAndMessaging::SM_CXVIRTUALSCREEN;
use windows::Win32::UI::WindowsAndMessaging::SM_CYVIRTUALSCREEN;
use windows::Win32::UI::WindowsAndMessaging::SM_XVIRTUALSCREEN;
use windows::Win32::UI::WindowsAndMessaging::SM_YVIRTUALSCREEN;

/// Bounding rectangle of the entire virtual desktop in physical pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScreenBounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Enables Per-Monitor DPI Awareness V2 for crisp physical-pixel rendering.
pub fn enable_per_monitor_dpi() {
    // SAFETY: `SetProcessDpiAwarenessContext` is thread-safe and valid before creating any HWND.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// Queries the bounding rectangle spanning all active monitors in physical pixels.
#[must_use]
pub fn virtual_screen_bounds() -> ScreenBounds {
    // SAFETY: `GetSystemMetrics` reads read-only OS display metrics with no pointer arguments.
    unsafe {
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let width = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let height = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);
        ScreenBounds {
            x,
            y,
            width,
            height,
        }
    }
}

/// Returns the DPI scale factor (e.g. 1.0, 1.25, 1.5, 2.0) for a given window.
#[must_use]
pub fn window_dpi_scale(hwnd: HWND) -> f32 {
    // SAFETY: `GetDpiForWindow` returns 96-based DPI or 0 if `hwnd` is invalid.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
}
