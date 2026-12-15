//! Per-Monitor DPI V2 initialization and virtual screen geometry helpers.

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::EnumDisplayMonitors;
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext;
use windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics;
use windows::Win32::UI::WindowsAndMessaging::SM_CXVIRTUALSCREEN;
use windows::Win32::UI::WindowsAndMessaging::SM_CYVIRTUALSCREEN;
use windows::Win32::UI::WindowsAndMessaging::SM_XVIRTUALSCREEN;
use windows::Win32::UI::WindowsAndMessaging::SM_YVIRTUALSCREEN;
use windows_core::BOOL;

/// Bounding rectangle of the entire virtual desktop in physical pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScreenBounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Visible monitor rectangles in capture-local pixels, cached for one overlay session.
pub struct MonitorLayout {
    screens: Vec<ScreenBounds>,
}

impl MonitorLayout {
    /// Takes one snapshot of the desktop topology, including monitors left of or above the primary.
    #[must_use]
    pub fn for_frame(frame: ScreenBounds) -> Self {
        let mut screens: Vec<ScreenBounds> = Vec::new();
        let data = LPARAM((&raw mut screens) as isize);
        // SAFETY: The callback runs synchronously with exclusive access to `screens`.
        unsafe {
            let _ = EnumDisplayMonitors(None, None, Some(collect_monitor), data);
        }
        Self::from_monitors(frame, screens)
    }

    /// Clips desktop coordinates to the captured frame before translating to local pixels.
    #[must_use]
    pub fn from_monitors(frame: ScreenBounds, mut screens: Vec<ScreenBounds>) -> Self {
        screens.retain_mut(|screen| {
            let right = (screen.x + screen.width).min(frame.x + frame.width);
            let bottom = (screen.y + screen.height).min(frame.y + frame.height);
            let left = screen.x.max(frame.x);
            let top = screen.y.max(frame.y);
            *screen = ScreenBounds {
                x: left - frame.x,
                y: top - frame.y,
                width: right - left,
                height: bottom - top,
            };
            right > left && bottom > top
        });
        if screens.is_empty() {
            screens.push(ScreenBounds {
                x: 0,
                y: 0,
                ..frame
            });
        }
        Self { screens }
    }

    /// Prefer the largest overlap. In a desktop gap, use the nearest visible screen.
    #[must_use]
    pub fn screen_for(&self, x: f32, y: f32, width: f32, height: f32) -> ScreenBounds {
        let mut best = self.screens[0];
        let mut best_area = -1.0;
        let mut best_distance = f32::INFINITY;
        for &screen in &self.screens {
            let left = screen.x as f32;
            let top = screen.y as f32;
            let right = left + screen.width as f32;
            let bottom = top + screen.height as f32;
            let overlap_x = (x + width).min(right) - x.max(left);
            let overlap_y = (y + height).min(bottom) - y.max(top);
            let area = overlap_x.max(0.0) * overlap_y.max(0.0);
            let distance = overlap_x.min(0.0).powi(2) + overlap_y.min(0.0).powi(2);
            if area > best_area || (area == best_area && distance < best_distance) {
                best = screen;
                best_area = area;
                best_distance = distance;
            }
        }
        best
    }
}

unsafe extern "system" fn collect_monitor(
    _: HMONITOR,
    _: HDC,
    rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    // SAFETY: EnumDisplayMonitors supplies a valid rectangle for this call and `for_frame`
    // passes its live, exclusively borrowed vector. Only the rectangle values are retained.
    unsafe {
        let screens = &mut *(data.0 as *mut Vec<ScreenBounds>);
        let rect = *rect;
        screens.push(ScreenBounds {
            x: rect.left,
            y: rect.top,
            width: rect.right - rect.left,
            height: rect.bottom - rect.top,
        });
    }
    BOOL(1)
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
