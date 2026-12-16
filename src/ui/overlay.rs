//! Full-virtual-screen interactive capture overlay window.

use std::path::PathBuf;
use std::ptr;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicIsize;
use std::sync::atomic::Ordering;

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::POINT;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::Graphics::Gdi::BI_RGB;
use windows::Win32::Graphics::Gdi::BITMAPINFO;
use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
use windows::Win32::Graphics::Gdi::BitBlt;
use windows::Win32::Graphics::Gdi::CreateCompatibleDC;
use windows::Win32::Graphics::Gdi::CreateDIBSection;
use windows::Win32::Graphics::Gdi::DIB_RGB_COLORS;
use windows::Win32::Graphics::Gdi::DeleteDC;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::Graphics::Gdi::GetDC;
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::Graphics::Gdi::HGDIOBJ;
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::Graphics::Gdi::ReleaseDC;
use windows::Win32::Graphics::Gdi::SRCCOPY;
use windows::Win32::Graphics::Gdi::SelectObject;
use windows::Win32::Graphics::Gdi::UpdateWindow;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Input::KeyboardAndMouse::SetCapture;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_BACK;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_CONTROL;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_DOWN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_LEFT;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RETURN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RIGHT;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SHIFT;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_UP;
use windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
use windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::IDC_ARROW;
use windows::Win32::UI::WindowsAndMessaging::IDC_CROSS;
use windows::Win32::UI::WindowsAndMessaging::IDC_HAND;
use windows::Win32::UI::WindowsAndMessaging::IDC_SIZEALL;
use windows::Win32::UI::WindowsAndMessaging::IDC_SIZENESW;
use windows::Win32::UI::WindowsAndMessaging::IDC_SIZENS;
use windows::Win32::UI::WindowsAndMessaging::IDC_SIZENWSE;
use windows::Win32::UI::WindowsAndMessaging::IDC_SIZEWE;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;
use windows::Win32::UI::WindowsAndMessaging::LoadCursorW;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::Win32::UI::WindowsAndMessaging::RegisterClassExW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;
use windows::Win32::UI::WindowsAndMessaging::SetCursor;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::SetTimer;
use windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;
use windows::Win32::UI::WindowsAndMessaging::WM_CHAR;
use windows::Win32::UI::WindowsAndMessaging::WM_ERASEBKGND;
use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDBLCLK;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCCREATE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;
use windows::Win32::UI::WindowsAndMessaging::WM_PAINT;
use windows::Win32::UI::WindowsAndMessaging::WM_RBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_TIMER;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST;
use windows::Win32::UI::WindowsAndMessaging::WS_POPUP;
use windows::core::w;

use super::annotation::Annotation;
use super::annotation::AnnotationStore;
use super::annotation::AnnotationTool;
use super::annotation::PointF;
use super::annotation::mosaic_brush_params;
use super::annotation::stamp_mosaic_segment;
use super::d2d_renderer::D2dRenderer;
use super::d2d_renderer::OverlayRenderState;
use super::d2d_renderer::PrewarmedGpuContext;
use super::loupe::format_hex_bgra;
use super::spring::QpcClock;
use super::spring::SpringRect;
use super::spring::SpringValue;
use super::theme::MacTheme;
use super::toolbar::PropertyHit;
use super::toolbar::ToolbarButtonId;
use super::toolbar::ToolbarInteraction;
use super::toolbar::ToolbarLayout;
use super::toolbar::button_to_tool;
use crate::capture::CapturedFrame;
use crate::capture::DetectedWindow;
use crate::capture::RectI;
use crate::capture::frame::timestamped_png_path;
use crate::capture::save_bgra_png;
use crate::config::AppConfig;
use crate::win32::copy_bgra_image;
use crate::win32::copy_unicode_text;
use crate::win32::dpi::MonitorLayout;
use crate::win32::dpi::window_dpi_scale;
use crate::win32::save_png_dialog;

/// Message posted to the main app window when an overlay session finishes.
///
/// `lparam` carries a boxed `OverlayOutcome` pointer that the app handler must free with `Box::from_raw`.
pub const WM_OVERLAY_FINISHED: u32 = WM_APP + 20;

const WM_GPU_READY: u32 = WM_APP + 25;
const ANIM_TIMER_ID: usize = 1;

/// Handle to a background thread pre-initializing D3D11/D2D/DirectWrite resources.
pub struct GpuPrewarmHandle {
    result: Arc<Mutex<Option<Result<PrewarmedGpuContext, String>>>>,
    target_hwnd: Arc<AtomicIsize>,
}

impl GpuPrewarmHandle {
    /// Binds the overlay window handle and immediately notifies if prewarming already finished.
    pub fn bind_hwnd(&self, hwnd: HWND) {
        self.target_hwnd.store(hwnd.0 as isize, Ordering::Release);
        let ready = self
            .result
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false);
        if ready {
            // SAFETY: `hwnd` is the active overlay window just created on this UI thread.
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_GPU_READY, WPARAM(0), LPARAM(0));
            }
        }
    }

    /// Clears the target window handle on window destruction so background threads do not post to a dead HWND.
    pub fn unbind_hwnd(&self) {
        self.target_hwnd.store(0, Ordering::Release);
    }

    fn try_take(&self) -> Option<Result<PrewarmedGpuContext, String>> {
        self.result.lock().ok().and_then(|mut g| g.take())
    }

    fn wait_take(&self) -> Result<PrewarmedGpuContext, String> {
        loop {
            if let Some(res) = self.try_take() {
                return res;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}

/// Spawns a background thread to initialize D3D11/D2D/DirectWrite in parallel with screen capture.
#[must_use]
pub fn spawn_gpu_prewarm() -> GpuPrewarmHandle {
    let result = Arc::new(Mutex::new(None));
    let target_hwnd = Arc::new(AtomicIsize::new(0));
    let res_bg = Arc::clone(&result);
    let hwnd_bg = Arc::clone(&target_hwnd);

    std::thread::spawn(move || {
        let gpu_res = PrewarmedGpuContext::create();
        if let Ok(mut guard) = res_bg.lock() {
            *guard = Some(gpu_res);
        }
        let raw_hwnd = hwnd_bg.load(Ordering::Acquire);
        if raw_hwnd != 0 {
            // SAFETY: `raw_hwnd` is non-zero only while the overlay window is alive.
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(raw_hwnd as *mut core::ffi::c_void)),
                    WM_GPU_READY,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    });

    GpuPrewarmHandle {
        result,
        target_hwnd,
    }
}

struct GdiFallbackSurface {
    mem_dc: HDC,
    bmp: HBITMAP,
    old_obj: HGDIOBJ,
    bits_ptr: *mut u8,
    dimmed_bgra: Vec<u8>,
    width: i32,
    height: i32,
}

impl GdiFallbackSurface {
    fn new(frame: &CapturedFrame) -> Option<Self> {
        let width = frame.bounds.width.max(1);
        let height = frame.bounds.height.max(1);
        let byte_len = (width as usize) * (height as usize) * 4;
        if frame.bgra.len() < byte_len {
            return None;
        }

        let mut dimmed_bgra = Vec::with_capacity(byte_len);
        // SAFETY: `dimmed_bgra` has capacity `byte_len` and every 4-byte pixel is initialized below.
        unsafe {
            let src = frame.bgra.as_ptr();
            let dst: *mut u8 = dimmed_bgra.as_mut_ptr();
            let mut i = 0_usize;
            while i < byte_len {
                *dst.add(i) = ((u16::from(*src.add(i)) * 142) >> 8) as u8;
                *dst.add(i + 1) = ((u16::from(*src.add(i + 1)) * 142) >> 8) as u8;
                *dst.add(i + 2) = ((u16::from(*src.add(i + 2)) * 142) >> 8) as u8;
                *dst.add(i + 3) = 255;
                i += 4;
            }
            dimmed_bgra.set_len(byte_len);
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            bmiColors: [Default::default(); 1],
        };

        // SAFETY: Allocates a reusable top-down 32bpp DIB section and memory DC for instant first-frame blitting.
        unsafe {
            let screen_dc = GetDC(None);
            let mem_dc = CreateCompatibleDC(Some(screen_dc));
            let _ = ReleaseDC(None, screen_dc);
            if mem_dc.is_invalid() {
                return None;
            }
            let mut raw_ptr: *mut core::ffi::c_void = ptr::null_mut();
            let Ok(bmp) =
                CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut raw_ptr, None, 0)
            else {
                let _ = DeleteDC(mem_dc);
                return None;
            };
            if raw_ptr.is_null() {
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(mem_dc);
                return None;
            }
            let old_obj = SelectObject(mem_dc, bmp.into());
            Some(Self {
                mem_dc,
                bmp,
                old_obj,
                bits_ptr: raw_ptr.cast::<u8>(),
                dimmed_bgra,
                width,
                height,
            })
        }
    }

    fn present(
        &self,
        hwnd: HWND,
        frame: &CapturedFrame,
        sel_x: f32,
        sel_y: f32,
        sel_w: f32,
        sel_h: f32,
    ) {
        let w = self.width as usize;
        let h = self.height as usize;
        let byte_len = w * h * 4;
        // SAFETY: `self.bits_ptr` points to `byte_len` writable bytes of the active DIB section.
        unsafe {
            ptr::copy_nonoverlapping(self.dimmed_bgra.as_ptr(), self.bits_ptr, byte_len);

            let x0 = (sel_x.round() as isize).clamp(0, self.width as isize) as usize;
            let y0 = (sel_y.round() as isize).clamp(0, self.height as isize) as usize;
            let x1 = ((sel_x + sel_w).round() as isize).clamp(0, self.width as isize) as usize;
            let y1 = ((sel_y + sel_h).round() as isize).clamp(0, self.height as isize) as usize;

            if x1 > x0 && y1 > y0 {
                let row_bytes = (x1 - x0) * 4;
                for y in y0..y1 {
                    let off = (y * w + x0) * 4;
                    ptr::copy_nonoverlapping(
                        frame.bgra.as_ptr().add(off),
                        self.bits_ptr.add(off),
                        row_bytes,
                    );
                }

                // Crisp 2px macOS blue border around the active selection.
                let border_px: [u8; 4] = [255, 122, 0, 255];
                let bx0 = x0;
                let by0 = y0;
                let bx1 = x1.saturating_sub(1);
                let by1 = y1.saturating_sub(1);
                for t in 0..2_usize {
                    let top_y = (by0 + t).min(h - 1);
                    let bot_y = by1.saturating_sub(t);
                    for x in bx0..=bx1 {
                        ptr::copy_nonoverlapping(
                            border_px.as_ptr(),
                            self.bits_ptr.add((top_y * w + x) * 4),
                            4,
                        );
                        ptr::copy_nonoverlapping(
                            border_px.as_ptr(),
                            self.bits_ptr.add((bot_y * w + x) * 4),
                            4,
                        );
                    }
                    let left_x = (bx0 + t).min(w - 1);
                    let right_x = bx1.saturating_sub(t);
                    for y in by0..=by1 {
                        ptr::copy_nonoverlapping(
                            border_px.as_ptr(),
                            self.bits_ptr.add((y * w + left_x) * 4),
                            4,
                        );
                        ptr::copy_nonoverlapping(
                            border_px.as_ptr(),
                            self.bits_ptr.add((y * w + right_x) * 4),
                            4,
                        );
                    }
                }
            }

            let win_dc = GetDC(Some(hwnd));
            if !win_dc.is_invalid() {
                let _ = BitBlt(
                    win_dc,
                    0,
                    0,
                    self.width,
                    self.height,
                    Some(self.mem_dc),
                    0,
                    0,
                    SRCCOPY,
                );
                let _ = ReleaseDC(Some(hwnd), win_dc);
            }
        }
    }
}

impl Drop for GdiFallbackSurface {
    fn drop(&mut self) {
        // SAFETY: Restores original bitmap selection and releases the GDI DIB and memory DC.
        unsafe {
            let _ = SelectObject(self.mem_dc, self.old_obj);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.mem_dc);
        }
    }
}

/// Result produced when the capture overlay closes.
pub enum OverlayOutcome {
    Cancelled,
    Copied {
        bgra: Vec<u8>,
        width: u32,
        height: u32,
        auto_saved: Option<PathBuf>,
    },
    Saved {
        bgra: Vec<u8>,
        width: u32,
        height: u32,
        path: PathBuf,
    },
    Pinned {
        bgra: Vec<u8>,
        width: u32,
        height: u32,
        screen_x: i32,
        screen_y: i32,
    },
    ColorCopied {
        hex: String,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CaptureMode {
    HoverWindow,
    DraggingNew,
    Editing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DragAction {
    MoveSelection,
    Resize(ResizeHandle),
    DrawAnnotation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResizeHandle {
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
}

struct OverlayState {
    app_hwnd: HWND,
    config: AppConfig,
    frame: CapturedFrame,
    monitors: MonitorLayout,
    windows: Vec<DetectedWindow>,
    renderer: Option<D2dRenderer>,
    gpu_prewarm: Option<GpuPrewarmHandle>,
    gdi_fallback: Option<GdiFallbackSurface>,
    theme: MacTheme,
    scale: f32,
    mode: CaptureMode,
    sel_spring: SpringRect,
    scrim_alpha: SpringValue,
    toolbar_alpha: SpringValue,
    toolbar_y_offset: SpringValue,
    clock: QpcClock,
    timer_running: bool,
    cursor_x: f32,
    cursor_y: f32,
    drag_start_x: f32,
    drag_start_y: f32,
    drag_orig_rect: (f32, f32, f32, f32),
    drag_action: Option<DragAction>,
    annotations: AnnotationStore,
    toolbar_interaction: ToolbarInteraction,
    text_editing: Option<(f32, f32, String)>,
    hovered_win_hwnd: Option<isize>,
    dirty: bool,
    finished: bool,
}

/// Launches the full-screen interactive capture overlay window synchronously (used by E2E).
pub fn open_capture_overlay(
    app_hwnd: HWND,
    config: AppConfig,
    frame: CapturedFrame,
    windows: Vec<DetectedWindow>,
) -> Result<HWND, String> {
    let monitors = MonitorLayout::for_frame(frame.bounds);
    open_overlay_internal(app_hwnd, config, frame, windows, monitors, None)
}

/// Launches the overlay instantly using GDI first-frame presentation while GPU initializes in parallel.
pub fn open_capture_overlay_progressive(
    app_hwnd: HWND,
    config: AppConfig,
    frame: CapturedFrame,
    windows: Vec<DetectedWindow>,
    monitors: MonitorLayout,
    gpu_prewarm: GpuPrewarmHandle,
) -> Result<HWND, String> {
    open_overlay_internal(
        app_hwnd,
        config,
        frame,
        windows,
        monitors,
        Some(gpu_prewarm),
    )
}

fn open_overlay_internal(
    app_hwnd: HWND,
    config: AppConfig,
    frame: CapturedFrame,
    windows: Vec<DetectedWindow>,
    monitors: MonitorLayout,
    gpu_prewarm: Option<GpuPrewarmHandle>,
) -> Result<HWND, String> {
    register_overlay_class()?;

    let bounds = frame.bounds;
    // SAFETY: Creates a topmost borderless window spanning the entire virtual desktop.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            w!("SnniipOverlayClass"),
            w!("Snniip Overlay"),
            WS_POPUP,
            bounds.x,
            bounds.y,
            bounds.width,
            bounds.height,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .map_err(|e| format!("CreateWindowExW(Overlay) failed: {e}"))?;

        let scale = window_dpi_scale(hwnd).max(1.0);
        let (renderer, gdi_fallback) = if gpu_prewarm.is_some() {
            (None, GdiFallbackSurface::new(&frame))
        } else {
            (Some(D2dRenderer::new_for_hwnd(hwnd, &frame)?), None)
        };
        let theme = MacTheme::for_mode(config.theme);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cursor_x = (pt.x - bounds.x) as f32;
        let cursor_y = (pt.y - bounds.y) as f32;

        let mut sel_spring = SpringRect::new(cursor_x, cursor_y, 0.0, 0.0, 0.0);
        let mut hovered_win_hwnd = None;
        if let Some(win) = find_window_at(&windows, pt.x, pt.y) {
            hovered_win_hwnd = Some(win.hwnd_raw);
            let r = if config.adapt_window_corners {
                win.corner_radius
            } else {
                0.0
            };
            sel_spring.snap(
                (win.rect.x - bounds.x) as f32,
                (win.rect.y - bounds.y) as f32,
                win.rect.width as f32,
                win.rect.height as f32,
                r,
            );
        }

        let mut scrim_alpha = SpringValue::new(0.0, 28.0, 0.005);
        scrim_alpha.set_target(1.0);
        let toolbar_alpha = SpringValue::new(0.0, 28.0, 0.005);
        let toolbar_y_offset = SpringValue::new(10.0, 28.0, 0.35);

        let state = Box::new(OverlayState {
            app_hwnd,
            config,
            frame,
            monitors,
            windows,
            renderer,
            gpu_prewarm,
            gdi_fallback,
            theme,
            scale,
            mode: CaptureMode::HoverWindow,
            sel_spring,
            scrim_alpha,
            toolbar_alpha,
            toolbar_y_offset,
            clock: QpcClock::new(),
            timer_running: false,
            cursor_x,
            cursor_y,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            drag_orig_rect: (0.0, 0.0, 0.0, 0.0),
            drag_action: None,
            annotations: AnnotationStore::default(),
            toolbar_interaction: ToolbarInteraction::default(),
            text_editing: None,
            hovered_win_hwnd,
            dirty: false,
            finished: false,
        });
        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        (&mut *state_ptr).ensure_anim_timer(hwnd);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = (&*state_ptr).render_now(hwnd);
        let _ = UpdateWindow(hwnd);
        let _ = SetForegroundWindow(hwnd);
        if let Some(ref handle) = (*state_ptr).gpu_prewarm {
            handle.bind_hwnd(hwnd);
        }
        Ok(hwnd)
    }
}

impl OverlayState {
    fn ensure_anim_timer(&mut self, hwnd: HWND) {
        if !self.timer_running {
            // SAFETY: Starts an 8ms (~120Hz) animation timer while springs are moving.
            unsafe {
                let _ = SetTimer(Some(hwnd), ANIM_TIMER_ID, 8, None);
            }
            self.timer_running = true;
            self.clock.tick_dt();
        }
    }

    fn advance_animations(&mut self, hwnd: HWND) {
        if !self.any_anim_active() {
            self.stop_anim_timer_if_settled(hwnd);
            return;
        }
        let dt = self.clock.tick_dt();
        self.sel_spring.step(dt);
        self.scrim_alpha.step(dt);
        self.toolbar_alpha.step(dt);
        self.toolbar_y_offset.step(dt);
        self.stop_anim_timer_if_settled(hwnd);
    }

    fn any_anim_active(&self) -> bool {
        self.sel_spring.x.is_active()
            || self.sel_spring.y.is_active()
            || self.sel_spring.w.is_active()
            || self.sel_spring.h.is_active()
            || self.sel_spring.radius.is_active()
            || self.scrim_alpha.is_active()
            || self.toolbar_alpha.is_active()
            || self.toolbar_y_offset.is_active()
    }

    fn request_repaint(&mut self, hwnd: HWND) {
        if !self.dirty {
            self.dirty = true;
            // SAFETY: Marks client region dirty so Windows coalesces high-frequency input into one `WM_PAINT`.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
    }

    fn stop_anim_timer_if_settled(&mut self, hwnd: HWND) {
        if !self.any_anim_active() && self.timer_running {
            // SAFETY: Stops the animation timer as soon as all springs settle so idle CPU is 0%.
            unsafe {
                let _ = KillTimer(Some(hwnd), ANIM_TIMER_ID);
            }
            self.timer_running = false;
        }
    }

    fn toolbar_layout(&self) -> Option<ToolbarLayout> {
        if self.mode != CaptureMode::Editing {
            return None;
        }
        Some(ToolbarLayout::compute(
            self.sel_spring.x.value,
            self.sel_spring.y.value,
            self.sel_spring.w.value,
            self.sel_spring.h.value,
            &self.monitors,
            self.scale,
            self.annotations.active_tool,
        ))
    }

    fn ensure_renderer(&mut self, hwnd: HWND) -> Result<(), String> {
        if self.renderer.is_some() {
            return Ok(());
        }
        let renderer = if let Some(handle) = self.gpu_prewarm.take() {
            let gpu = handle.wait_take()?;
            D2dRenderer::from_prewarmed(gpu, Some(hwnd), &self.frame)?
        } else {
            D2dRenderer::new_for_hwnd(hwnd, &self.frame)?
        };
        self.renderer = Some(renderer);
        self.gdi_fallback = None;
        Ok(())
    }

    fn render_now(&self, hwnd: HWND) -> Result<(), String> {
        if let Some(ref renderer) = self.renderer {
            let layout = self.toolbar_layout();
            let text_tuple = self
                .text_editing
                .as_ref()
                .map(|(x, y, s)| (*x, *y, s.as_str()));
            let state = OverlayRenderState {
                monitors: &self.monitors,
                theme: self.theme,
                language: self.config.language,
                scrim_alpha: self.scrim_alpha.value,
                toolbar_alpha: self.toolbar_alpha.value,
                toolbar_y_offset: self.toolbar_y_offset.value,
                sel_x: self.sel_spring.x.value,
                sel_y: self.sel_spring.y.value,
                sel_w: self.sel_spring.w.value,
                sel_h: self.sel_spring.h.value,
                corner_radius: self.sel_spring.radius.value,
                show_handles: self.mode == CaptureMode::Editing,
                show_toolbar: self.mode == CaptureMode::Editing,
                show_loupe: self.mode != CaptureMode::Editing,
                cursor_local_x: self.cursor_x,
                cursor_local_y: self.cursor_y,
                scale: self.scale,
                annotations: &self.annotations,
                toolbar_layout: layout.as_ref(),
                toolbar_interaction: self.toolbar_interaction,
                text_editing: text_tuple,
            };
            renderer.render(&self.frame, &state)
        } else if let Some(ref fallback) = self.gdi_fallback {
            fallback.present(
                hwnd,
                &self.frame,
                self.sel_spring.x.value,
                self.sel_spring.y.value,
                self.sel_spring.w.value,
                self.sel_spring.h.value,
            );
            Ok(())
        } else {
            Ok(())
        }
    }

    fn current_crop_rect(&self) -> RectI {
        RectI {
            x: self.sel_spring.x.target.round() as i32,
            y: self.sel_spring.y.target.round() as i32,
            width: self.sel_spring.w.target.round().max(1.0) as i32,
            height: self.sel_spring.h.target.round().max(1.0) as i32,
        }
    }

    fn export_selection(&mut self, hwnd: HWND) -> Result<(Vec<u8>, u32, u32), String> {
        self.ensure_renderer(hwnd)?;
        self.commit_text_if_any();
        self.annotations.commit_draft();
        let crop = self.current_crop_rect();
        let radius = if self.config.adapt_window_corners {
            self.sel_spring.radius.target
        } else {
            0.0
        };
        let Some(ref renderer) = self.renderer else {
            return Err("renderer unavailable for export".to_owned());
        };
        renderer.render_cropped_export(&self.frame, crop, radius, &self.annotations.items)
    }

    fn commit_text_if_any(&mut self) {
        if let Some((x, y, text)) = self.text_editing.take()
            && !text.trim().is_empty()
        {
            self.annotations.push(Annotation::Text {
                x,
                y,
                text,
                color: self.annotations.current_color(),
                font_size: 16.0 + (self.annotations.weight.px() - 2.2) * 2.5,
            });
        }
    }

    fn finish(&mut self, hwnd: HWND, outcome: OverlayOutcome) {
        if self.finished {
            return;
        }
        self.finished = true;
        if self.timer_running {
            // SAFETY: Stops active timer before posting completion and destroying window.
            unsafe {
                let _ = KillTimer(Some(hwnd), ANIM_TIMER_ID);
            }
            self.timer_running = false;
        }
        let boxed = Box::into_raw(Box::new(outcome));
        // SAFETY: `self.app_hwnd` is the persistent message window; ownership of `boxed` transfers to it.
        unsafe {
            let _ = PostMessageW(
                Some(self.app_hwnd),
                WM_OVERLAY_FINISHED,
                WPARAM(0),
                LPARAM(boxed as isize),
            );
            let _ = DestroyWindow(hwnd);
        }
    }
}

fn find_window_at(windows: &[DetectedWindow], vx: i32, vy: i32) -> Option<DetectedWindow> {
    windows.iter().copied().find(|w| w.rect.contains(vx, vy))
}

fn register_overlay_class() -> Result<(), String> {
    static REGISTERED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    REGISTERED
        .get_or_init(|| {
            // SAFETY: Registers `SnniipOverlayClass` once for the process.
            unsafe {
                let hinstance =
                    GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(overlay_wnd_proc),
                    hInstance: hinstance.into(),
                    hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
                    lpszClassName: w!("SnniipOverlayClass"),
                    style: windows::Win32::UI::WindowsAndMessaging::CS_DBLCLKS,
                    ..Default::default()
                };
                if RegisterClassExW(&wc) == 0 {
                    return Err("RegisterClassExW(SnniipOverlayClass) failed".to_owned());
                }
            }
            Ok(())
        })
        .clone()
}

fn is_ctrl_down() -> bool {
    // SAFETY: `GetKeyState` queries the current virtual key state.
    unsafe { (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0 }
}

fn is_shift_down() -> bool {
    // SAFETY: `GetKeyState` queries the current virtual key state.
    unsafe { (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0 }
}

fn cursor_x_y(lparam: LPARAM) -> (f32, f32) {
    let x = (lparam.0 & 0xFFFF) as i16 as f32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
    (x, y)
}

fn hit_resize_handle(
    px: f32,
    py: f32,
    sx: f32,
    sy: f32,
    sw: f32,
    sh: f32,
    scale: f32,
) -> Option<ResizeHandle> {
    let tol = 9.0 * scale.max(1.0);
    let x0 = sx;
    let y0 = sy;
    let x1 = sx + sw;
    let y1 = sy + sh;
    let xm = (x0 + x1) * 0.5;
    let ym = (y0 + y1) * 0.5;
    let candidates = [
        (ResizeHandle::TopLeft, x0, y0),
        (ResizeHandle::Top, xm, y0),
        (ResizeHandle::TopRight, x1, y0),
        (ResizeHandle::Right, x1, ym),
        (ResizeHandle::BottomRight, x1, y1),
        (ResizeHandle::Bottom, xm, y1),
        (ResizeHandle::BottomLeft, x0, y1),
        (ResizeHandle::Left, x0, ym),
    ];
    for (handle, hx, hy) in candidates {
        if (px - hx).abs() <= tol && (py - hy).abs() <= tol {
            return Some(handle);
        }
    }
    None
}

unsafe extern "system" fn overlay_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: User-data pointer is initialized immediately after window creation and freed on `WM_NCDESTROY`.
    unsafe {
        if msg == WM_NCCREATE {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }

        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &mut *ptr;

        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_GPU_READY => {
                if state.renderer.is_none()
                    && let Some(handle) = state.gpu_prewarm.take()
                    && let Some(Ok(gpu)) = handle.try_take()
                    && let Ok(renderer) = D2dRenderer::from_prewarmed(gpu, Some(hwnd), &state.frame)
                {
                    state.renderer = Some(renderer);
                    state.gdi_fallback = None;
                    state.dirty = false;
                    let _ = state.render_now(hwnd);
                }
                LRESULT(0)
            }
            WM_PAINT => {
                let _ = windows::Win32::Graphics::Gdi::ValidateRect(Some(hwnd), None);
                state.dirty = false;
                state.advance_animations(hwnd);
                let _ = state.render_now(hwnd);
                LRESULT(0)
            }
            WM_TIMER => {
                if state.any_anim_active() {
                    state.request_repaint(hwnd);
                } else {
                    state.stop_anim_timer_if_settled(hwnd);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let (cx, cy) = cursor_x_y(lparam);
                state.cursor_x = cx;
                state.cursor_y = cy;

                match state.mode {
                    CaptureMode::HoverWindow => {
                        let vx = state.frame.bounds.x + cx.round() as i32;
                        let vy = state.frame.bounds.y + cy.round() as i32;
                        let hit = find_window_at(&state.windows, vx, vy);
                        let new_hwnd = hit.map(|w| w.hwnd_raw);
                        if new_hwnd != state.hovered_win_hwnd {
                            if !state.any_anim_active() {
                                state.clock.tick_dt();
                            }
                            state.hovered_win_hwnd = new_hwnd;
                            if let Some(win) = hit {
                                let r = if state.config.adapt_window_corners {
                                    win.corner_radius
                                } else {
                                    0.0
                                };
                                state.sel_spring.set_target(
                                    (win.rect.x - state.frame.bounds.x) as f32,
                                    (win.rect.y - state.frame.bounds.y) as f32,
                                    win.rect.width as f32,
                                    win.rect.height as f32,
                                    r,
                                );
                            } else {
                                state.sel_spring.set_target(cx, cy, 0.0, 0.0, 0.0);
                            }
                            state.ensure_anim_timer(hwnd);
                        } else if new_hwnd.is_none() {
                            state.sel_spring.set_target(cx, cy, 0.0, 0.0, 0.0);
                        }
                        state.request_repaint(hwnd);
                    }
                    CaptureMode::DraggingNew => {
                        let x = state.drag_start_x.min(cx);
                        let y = state.drag_start_y.min(cy);
                        let w = (cx - state.drag_start_x).abs();
                        let h = (cy - state.drag_start_y).abs();
                        state.sel_spring.snap(x, y, w, h, 0.0);
                        state.request_repaint(hwnd);
                    }
                    CaptureMode::Editing => {
                        handle_editing_mousemove(hwnd, state, cx, cy);
                    }
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let (cx, cy) = cursor_x_y(lparam);
                state.cursor_x = cx;
                state.cursor_y = cy;
                match state.mode {
                    CaptureMode::HoverWindow => {
                        state.mode = CaptureMode::DraggingNew;
                        state.drag_start_x = cx;
                        state.drag_start_y = cy;
                        SetCapture(hwnd);
                    }
                    CaptureMode::Editing => {
                        handle_editing_lbuttondown(hwnd, state, cx, cy);
                    }
                    CaptureMode::DraggingNew => {}
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (cx, cy) = cursor_x_y(lparam);
                state.cursor_x = cx;
                state.cursor_y = cy;
                let _ = ReleaseCapture();

                match state.mode {
                    CaptureMode::DraggingNew => {
                        let dist = ((cx - state.drag_start_x).powi(2)
                            + (cy - state.drag_start_y).powi(2))
                        .sqrt();
                        if dist < 5.0 {
                            let vx = state.frame.bounds.x + cx.round() as i32;
                            let vy = state.frame.bounds.y + cy.round() as i32;
                            if let Some(win) = find_window_at(&state.windows, vx, vy) {
                                let r = if state.config.adapt_window_corners {
                                    win.corner_radius
                                } else {
                                    0.0
                                };
                                state.sel_spring.snap(
                                    (win.rect.x - state.frame.bounds.x) as f32,
                                    (win.rect.y - state.frame.bounds.y) as f32,
                                    win.rect.width as f32,
                                    win.rect.height as f32,
                                    r,
                                );
                            } else {
                                state.mode = CaptureMode::HoverWindow;
                                state.request_repaint(hwnd);
                                return LRESULT(0);
                            }
                        } else {
                            let x = state.drag_start_x.min(cx);
                            let y = state.drag_start_y.min(cy);
                            let w = (cx - state.drag_start_x).abs().max(4.0);
                            let h = (cy - state.drag_start_y).abs().max(4.0);
                            state.sel_spring.snap(x, y, w, h, 0.0);
                        }
                        state.mode = CaptureMode::Editing;
                        state.toolbar_alpha.set_target(1.0);
                        state.toolbar_y_offset.set_target(0.0);
                        state.ensure_anim_timer(hwnd);
                        state.request_repaint(hwnd);
                    }
                    CaptureMode::Editing => {
                        let had_pressed = state.toolbar_interaction.pressed_btn.take().is_some();
                        if let Some(action) = state.drag_action.take() {
                            if action == DragAction::DrawAnnotation {
                                state.annotations.commit_draft();
                            }
                            state.request_repaint(hwnd);
                            return LRESULT(0);
                        }
                        if let Some(layout) = state.toolbar_layout() {
                            if let Some(btn_id) = layout.hit_button(cx, cy) {
                                execute_toolbar_button(hwnd, state, btn_id);
                                return LRESULT(0);
                            }
                            if let Some(prop_hit) = layout.hit_property(cx, cy) {
                                match prop_hit {
                                    PropertyHit::Weight(w) => state.annotations.weight = w,
                                    PropertyHit::Color(idx) => state.annotations.color_index = idx,
                                }
                                state.request_repaint(hwnd);
                                return LRESULT(0);
                            }
                        }
                        if had_pressed {
                            state.request_repaint(hwnd);
                        }
                    }
                    CaptureMode::HoverWindow => {}
                }
                LRESULT(0)
            }
            WM_LBUTTONDBLCLK => {
                let (cx, cy) = cursor_x_y(lparam);
                if state.mode == CaptureMode::Editing {
                    let in_toolbar = state
                        .toolbar_layout()
                        .is_some_and(|l| l.contains_point(cx, cy));
                    if !in_toolbar && state.annotations.active_tool.is_none() {
                        perform_copy_and_close(hwnd, state);
                    } else {
                        handle_editing_lbuttondown(hwnd, state, cx, cy);
                    }
                }
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                if state.mode == CaptureMode::Editing && state.annotations.active_tool.is_some() {
                    state.commit_text_if_any();
                    state.annotations.active_tool = None;
                    state.request_repaint(hwnd);
                } else {
                    state.finish(hwnd, OverlayOutcome::Cancelled);
                }
                LRESULT(0)
            }
            WM_CHAR => {
                if let Some((_, _, ref mut buf)) = state.text_editing {
                    let ch = char::from_u32(wparam.0 as u32).unwrap_or('\0');
                    if ch == '\r' {
                        state.commit_text_if_any();
                    } else if !ch.is_control() {
                        buf.push(ch);
                    }
                    state.request_repaint(hwnd);
                    return LRESULT(0);
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                handle_keydown(hwnd, state, wparam.0 as u16);
                LRESULT(0)
            }
            WM_NCDESTROY => {
                if let Some(ref handle) = state.gpu_prewarm {
                    handle.unbind_hwnd();
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe fn handle_editing_mousemove(hwnd: HWND, state: &mut OverlayState, cx: f32, cy: f32) {
    if let Some(action) = state.drag_action {
        let dx = cx - state.drag_start_x;
        let dy = cy - state.drag_start_y;
        let (ox, oy, ow, oh) = state.drag_orig_rect;
        let max_w = state.frame.bounds.width as f32;
        let max_h = state.frame.bounds.height as f32;

        match action {
            DragAction::MoveSelection => {
                let nx = (ox + dx).clamp(0.0, (max_w - ow).max(0.0));
                let ny = (oy + dy).clamp(0.0, (max_h - oh).max(0.0));
                let cur_r = state.sel_spring.radius.target;
                state.sel_spring.snap(nx, ny, ow, oh, cur_r);
            }
            DragAction::Resize(handle) => {
                let mut left = ox;
                let mut top = oy;
                let mut right = ox + ow;
                let mut bottom = oy + oh;
                match handle {
                    ResizeHandle::TopLeft => {
                        left += dx;
                        top += dy;
                    }
                    ResizeHandle::Top => {
                        top += dy;
                    }
                    ResizeHandle::TopRight => {
                        right += dx;
                        top += dy;
                    }
                    ResizeHandle::Right => {
                        right += dx;
                    }
                    ResizeHandle::BottomRight => {
                        right += dx;
                        bottom += dy;
                    }
                    ResizeHandle::Bottom => {
                        bottom += dy;
                    }
                    ResizeHandle::BottomLeft => {
                        left += dx;
                        bottom += dy;
                    }
                    ResizeHandle::Left => {
                        left += dx;
                    }
                }
                let nx = left.min(right).clamp(0.0, max_w);
                let ny = top.min(bottom).clamp(0.0, max_h);
                let nw = (right - left).abs().max(8.0);
                let nh = (bottom - top).abs().max(8.0);
                // Manual resizing switches to rectangular bounds.
                state.sel_spring.snap(nx, ny, nw, nh, 0.0);
            }
            DragAction::DrawAnnotation => {
                if let Some(ref mut draft) = state.annotations.draft {
                    match draft {
                        Annotation::Rect { x1, y1, .. }
                        | Annotation::Ellipse { x1, y1, .. }
                        | Annotation::Arrow { x1, y1, .. } => {
                            *x1 = cx;
                            *y1 = cy;
                        }
                        Annotation::Mosaic {
                            cell_size,
                            brush_radius,
                            last_x,
                            last_y,
                            cells,
                        } => {
                            stamp_mosaic_segment(
                                &state.frame,
                                cells,
                                *cell_size,
                                *brush_radius,
                                *last_x,
                                *last_y,
                                cx,
                                cy,
                            );
                            *last_x = cx;
                            *last_y = cy;
                        }
                        Annotation::Pen { points, .. } => {
                            if let Some(last) = points.last() {
                                let d = ((cx - last.x).powi(2) + (cy - last.y).powi(2)).sqrt();
                                if d >= 2.5 {
                                    points.push(PointF { x: cx, y: cy });
                                }
                            }
                        }
                        Annotation::Step { .. } | Annotation::Text { .. } => {}
                    }
                }
            }
        }
        state.request_repaint(hwnd);
        return;
    }

    let layout = state.toolbar_layout();
    let hovered_btn = layout.as_ref().and_then(|l| l.hit_button(cx, cy));
    let hovered_prop = layout.as_ref().and_then(|l| l.hit_property(cx, cy));
    let changed = state.toolbar_interaction.hovered_btn != hovered_btn
        || state.toolbar_interaction.hovered_prop != hovered_prop;
    state.toolbar_interaction.hovered_btn = hovered_btn;
    state.toolbar_interaction.hovered_prop = hovered_prop;

    // Update cursor shape to reflect hovered element.
    // SAFETY: `LoadCursorW` + `SetCursor` uses standard system cursors.
    unsafe {
        let cursor_res = if hovered_btn.is_some() || hovered_prop.is_some() {
            LoadCursorW(None, IDC_HAND)
        } else if let Some(handle) = hit_resize_handle(
            cx,
            cy,
            state.sel_spring.x.value,
            state.sel_spring.y.value,
            state.sel_spring.w.value,
            state.sel_spring.h.value,
            state.scale,
        ) {
            match handle {
                ResizeHandle::TopLeft | ResizeHandle::BottomRight => {
                    LoadCursorW(None, IDC_SIZENWSE)
                }
                ResizeHandle::TopRight | ResizeHandle::BottomLeft => {
                    LoadCursorW(None, IDC_SIZENESW)
                }
                ResizeHandle::Top | ResizeHandle::Bottom => LoadCursorW(None, IDC_SIZENS),
                ResizeHandle::Left | ResizeHandle::Right => LoadCursorW(None, IDC_SIZEWE),
            }
        } else if state.annotations.active_tool.is_some() {
            LoadCursorW(None, IDC_CROSS)
        } else if cx >= state.sel_spring.x.value
            && cx <= state.sel_spring.x.value + state.sel_spring.w.value
            && cy >= state.sel_spring.y.value
            && cy <= state.sel_spring.y.value + state.sel_spring.h.value
        {
            LoadCursorW(None, IDC_SIZEALL)
        } else {
            LoadCursorW(None, IDC_ARROW)
        };
        if let Ok(cur) = cursor_res {
            let _ = SetCursor(Some(cur));
        }
    }

    if changed || state.annotations.active_tool == Some(AnnotationTool::Mosaic) {
        state.request_repaint(hwnd);
    }
}

unsafe fn handle_editing_lbuttondown(hwnd: HWND, state: &mut OverlayState, cx: f32, cy: f32) {
    if let Some(layout) = state.toolbar_layout() {
        if let Some(btn_id) = layout.hit_button(cx, cy) {
            state.toolbar_interaction.pressed_btn = Some(btn_id);
            state.request_repaint(hwnd);
            return;
        }
        if layout.hit_property(cx, cy).is_some() {
            return;
        }
    }

    if let Some(handle) = hit_resize_handle(
        cx,
        cy,
        state.sel_spring.x.value,
        state.sel_spring.y.value,
        state.sel_spring.w.value,
        state.sel_spring.h.value,
        state.scale,
    ) {
        state.commit_text_if_any();
        state.drag_start_x = cx;
        state.drag_start_y = cy;
        state.drag_orig_rect = (
            state.sel_spring.x.value,
            state.sel_spring.y.value,
            state.sel_spring.w.value,
            state.sel_spring.h.value,
        );
        state.drag_action = Some(DragAction::Resize(handle));
        // SAFETY: Captures mouse during drag operation.
        unsafe {
            SetCapture(hwnd);
        }
        return;
    }

    let in_sel = cx >= state.sel_spring.x.value
        && cx <= state.sel_spring.x.value + state.sel_spring.w.value
        && cy >= state.sel_spring.y.value
        && cy <= state.sel_spring.y.value + state.sel_spring.h.value;

    if let Some(tool) = state.annotations.active_tool
        && in_sel
    {
        let color = state.annotations.current_color();
        let sw = state.annotations.weight.px();
        match tool {
            AnnotationTool::Step => {
                state.commit_text_if_any();
                let idx = state.annotations.next_step;
                state.annotations.push(Annotation::Step {
                    x: cx,
                    y: cy,
                    index: idx,
                    color,
                    radius: 13.0 * state.scale,
                });
                state.request_repaint(hwnd);
            }
            AnnotationTool::Text => {
                state.commit_text_if_any();
                state.text_editing = Some((cx, cy, String::new()));
                state.request_repaint(hwnd);
            }
            _ => {
                state.commit_text_if_any();
                state.drag_action = Some(DragAction::DrawAnnotation);
                state.annotations.draft = Some(match tool {
                    AnnotationTool::Rect => Annotation::Rect {
                        x0: cx,
                        y0: cy,
                        x1: cx,
                        y1: cy,
                        color,
                        stroke_width: sw,
                    },
                    AnnotationTool::Ellipse => Annotation::Ellipse {
                        x0: cx,
                        y0: cy,
                        x1: cx,
                        y1: cy,
                        color,
                        stroke_width: sw,
                    },
                    AnnotationTool::Arrow => Annotation::Arrow {
                        x0: cx,
                        y0: cy,
                        x1: cx,
                        y1: cy,
                        color,
                        stroke_width: sw,
                    },
                    AnnotationTool::Pen => Annotation::Pen {
                        points: vec![PointF { x: cx, y: cy }],
                        color,
                        stroke_width: sw,
                    },
                    AnnotationTool::Mosaic => {
                        let (cell_size, brush_radius) =
                            mosaic_brush_params(state.annotations.weight, state.scale);
                        let mut cells = Vec::new();
                        stamp_mosaic_segment(
                            &state.frame,
                            &mut cells,
                            cell_size,
                            brush_radius,
                            cx,
                            cy,
                            cx,
                            cy,
                        );
                        Annotation::Mosaic {
                            cell_size,
                            brush_radius,
                            last_x: cx,
                            last_y: cy,
                            cells,
                        }
                    }
                    AnnotationTool::Step | AnnotationTool::Text => unreachable!(),
                });
                // SAFETY: Captures mouse during annotation drag.
                unsafe {
                    SetCapture(hwnd);
                }
            }
        }
        return;
    }

    if in_sel {
        state.drag_start_x = cx;
        state.drag_start_y = cy;
        state.drag_orig_rect = (
            state.sel_spring.x.value,
            state.sel_spring.y.value,
            state.sel_spring.w.value,
            state.sel_spring.h.value,
        );
        state.drag_action = Some(DragAction::MoveSelection);
        // SAFETY: Captures mouse during selection move.
        unsafe {
            SetCapture(hwnd);
        }
    }
}

unsafe fn execute_toolbar_button(hwnd: HWND, state: &mut OverlayState, id: ToolbarButtonId) {
    if let Some(tool) = button_to_tool(id) {
        state.commit_text_if_any();
        state.annotations.active_tool = if state.annotations.active_tool == Some(tool) {
            None
        } else {
            Some(tool)
        };
        state.request_repaint(hwnd);
        return;
    }

    match id {
        ToolbarButtonId::Undo => {
            if state.annotations.undo() {
                state.request_repaint(hwnd);
            }
        }
        ToolbarButtonId::Redo => {
            if state.annotations.redo() {
                state.request_repaint(hwnd);
            }
        }
        ToolbarButtonId::Pin => {
            perform_pin_and_close(hwnd, state);
        }
        ToolbarButtonId::Save => {
            perform_save_and_close(hwnd, state);
        }
        ToolbarButtonId::Cancel => {
            state.finish(hwnd, OverlayOutcome::Cancelled);
        }
        ToolbarButtonId::CopyConfirm => {
            perform_copy_and_close(hwnd, state);
        }
        _ => {}
    }
}

unsafe fn handle_keydown(hwnd: HWND, state: &mut OverlayState, vk: u16) {
    let ctrl = is_ctrl_down();

    if vk == VK_ESCAPE.0 {
        if state.text_editing.is_some() {
            state.text_editing = None;
            state.request_repaint(hwnd);
            return;
        }
        state.finish(hwnd, OverlayOutcome::Cancelled);
        return;
    }

    if let Some((_, _, ref mut buf)) = state.text_editing {
        if vk == VK_BACK.0 {
            buf.pop();
            state.request_repaint(hwnd);
        }
        return;
    }

    if vk == VK_RETURN.0 && state.mode == CaptureMode::Editing {
        perform_copy_and_close(hwnd, state);
        return;
    }

    if ctrl {
        match vk as u8 {
            b'Z' => {
                if state.annotations.undo() {
                    state.request_repaint(hwnd);
                }
            }
            b'Y' => {
                if state.annotations.redo() {
                    state.request_repaint(hwnd);
                }
            }
            b'C' if state.mode == CaptureMode::Editing => {
                perform_copy_and_close(hwnd, state);
            }
            b'S' if state.mode == CaptureMode::Editing => {
                perform_save_and_close(hwnd, state);
            }
            b'T' if state.mode == CaptureMode::Editing => {
                perform_pin_and_close(hwnd, state);
            }
            _ => {}
        }
        return;
    }

    if vk as u8 == b'C' && state.mode != CaptureMode::Editing {
        let px = state.frame.sample_bgra(
            state.frame.bounds.x + state.cursor_x.round() as i32,
            state.frame.bounds.y + state.cursor_y.round() as i32,
        );
        let hex = format_hex_bgra(px);
        let _ = copy_unicode_text(hwnd, &hex);
        state.finish(hwnd, OverlayOutcome::ColorCopied { hex });
        return;
    }

    if state.mode == CaptureMode::Editing {
        let step = if is_shift_down() { 10.0 } else { 1.0 };
        let (dx, dy) = if vk == VK_LEFT.0 {
            (-step, 0.0)
        } else if vk == VK_RIGHT.0 {
            (step, 0.0)
        } else if vk == VK_UP.0 {
            (0.0, -step)
        } else if vk == VK_DOWN.0 {
            (0.0, step)
        } else {
            return;
        };
        let max_w = state.frame.bounds.width as f32;
        let max_h = state.frame.bounds.height as f32;
        let nx =
            (state.sel_spring.x.value + dx).clamp(0.0, (max_w - state.sel_spring.w.value).max(0.0));
        let ny =
            (state.sel_spring.y.value + dy).clamp(0.0, (max_h - state.sel_spring.h.value).max(0.0));
        state.sel_spring.snap(
            nx,
            ny,
            state.sel_spring.w.value,
            state.sel_spring.h.value,
            state.sel_spring.radius.value,
        );
        state.request_repaint(hwnd);
    }
}

fn perform_copy_and_close(hwnd: HWND, state: &mut OverlayState) {
    let Ok((bgra, w, h)) = state.export_selection(hwnd) else {
        state.finish(hwnd, OverlayOutcome::Cancelled);
        return;
    };
    let _ = copy_bgra_image(hwnd, &bgra, w, h);

    let auto_saved = if state.config.auto_save_on_copy && state.config.ensure_save_dir().is_ok() {
        let path = timestamped_png_path(&state.config.save_dir);
        if save_bgra_png(&path, &bgra, w, h).is_ok() {
            Some(path)
        } else {
            None
        }
    } else {
        None
    };

    state.finish(
        hwnd,
        OverlayOutcome::Copied {
            bgra,
            width: w,
            height: h,
            auto_saved,
        },
    );
}

fn perform_save_and_close(hwnd: HWND, state: &mut OverlayState) {
    let Ok((bgra, w, h)) = state.export_selection(hwnd) else {
        state.finish(hwnd, OverlayOutcome::Cancelled);
        return;
    };
    let _ = state.config.ensure_save_dir();
    let default_name = format!(
        "Snniip_{}.png",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );
    if let Ok(Some(path)) = save_png_dialog(
        hwnd,
        &state.config.save_dir,
        &default_name,
        state.config.language,
    ) && save_bgra_png(&path, &bgra, w, h).is_ok()
    {
        state.finish(
            hwnd,
            OverlayOutcome::Saved {
                bgra,
                width: w,
                height: h,
                path,
            },
        );
    }
}

fn perform_pin_and_close(hwnd: HWND, state: &mut OverlayState) {
    let crop = state.current_crop_rect();
    let screen_x = state.frame.bounds.x + crop.x;
    let screen_y = state.frame.bounds.y + crop.y;
    let Ok((bgra, w, h)) = state.export_selection(hwnd) else {
        state.finish(hwnd, OverlayOutcome::Cancelled);
        return;
    };
    state.finish(
        hwnd,
        OverlayOutcome::Pinned {
            bgra,
            width: w,
            height: h,
            screen_x,
            screen_y,
        },
    );
}
