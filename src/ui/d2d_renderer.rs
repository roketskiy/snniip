//! Direct2D 1.1 + Direct3D 11 + DirectWrite GPU renderer for Mac-style micro-skeuomorphic UI.

use std::ptr;
use std::time::Instant;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2U;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_U;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U;
use windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_IGNORE;
use windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_FILLED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_CLOSED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT;
use windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED;
use windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_BRUSH_PROPERTIES1;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_OPTIONS_CANNOT_DRAW;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_OPTIONS_CPU_READ;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_OPTIONS_NONE;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_OPTIONS_TARGET;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_PROPERTIES1;
use windows::Win32::Graphics::Direct2D::D2D1_CAP_STYLE_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::Direct2D::D2D1_EXTEND_MODE_CLAMP;
use windows::Win32::Graphics::Direct2D::D2D1_FACTORY_TYPE_MULTI_THREADED;
use windows::Win32::Graphics::Direct2D::D2D1_INTERPOLATION_MODE_LINEAR;
use windows::Win32::Graphics::Direct2D::D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR;
use windows::Win32::Graphics::Direct2D::D2D1_LAYER_PARAMETERS1;
use windows::Win32::Graphics::Direct2D::D2D1_LINE_JOIN_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_MAP_OPTIONS_READ;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::Direct2D::D2D1_STROKE_STYLE_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_UNIT_MODE_PIXELS;
use windows::Win32::Graphics::Direct2D::D2D1CreateFactory;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::Graphics::Direct2D::ID2D1BitmapBrush1;
use windows::Win32::Graphics::Direct2D::ID2D1Device;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1Factory1;
use windows::Win32::Graphics::Direct2D::ID2D1Geometry;
use windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush;
use windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
use windows::Win32::Graphics::Direct3D11::D3D11_CREATE_DEVICE_BGRA_SUPPORT;
use windows::Win32::Graphics::Direct3D11::D3D11_SDK_VERSION;
use windows::Win32::Graphics::Direct3D11::D3D11CreateDevice;
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::DirectWrite::DWRITE_FACTORY_TYPE_SHARED;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_BOLD;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_MEDIUM;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_SEMI_BOLD;
use windows::Win32::Graphics::DirectWrite::DWRITE_PARAGRAPH_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING;
use windows::Win32::Graphics::DirectWrite::DWriteCreateFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteTextFormat;
use windows::Win32::Graphics::Dxgi::Common::DXGI_ALPHA_MODE_IGNORE;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::Win32::Graphics::Dxgi::CreateDXGIFactory1;
use windows::Win32::Graphics::Dxgi::DXGI_PRESENT;
use windows::Win32::Graphics::Dxgi::DXGI_SWAP_CHAIN_DESC1;
use windows::Win32::Graphics::Dxgi::DXGI_SWAP_EFFECT_FLIP_DISCARD;
use windows::Win32::Graphics::Dxgi::DXGI_USAGE_RENDER_TARGET_OUTPUT;
use windows::Win32::Graphics::Dxgi::IDXGIAdapter1;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Dxgi::IDXGIDevice3;
use windows::Win32::Graphics::Dxgi::IDXGIFactory1;
use windows::Win32::Graphics::Dxgi::IDXGIFactory2;
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows::Win32::Graphics::Dxgi::IDXGISwapChain1;
use windows::core::Interface;
use windows::core::w;
use windows_numerics::Matrix3x2;
use windows_numerics::Vector2;

use super::annotation::Annotation;
use super::annotation::AnnotationStore;
use super::annotation::AnnotationTool;
use super::annotation::StrokeWeight;
use super::annotation::mosaic_brush_params;
use super::loupe::LoupeLayout;
use super::loupe::format_hex_bgra;
use super::theme::ANNOTATION_PALETTE;
use super::theme::Color;
use super::theme::MacTheme;
use super::toolbar::PropertyHit;
use super::toolbar::ToolbarButtonId;
use super::toolbar::ToolbarInteraction;
use super::toolbar::ToolbarLayout;
use super::toolbar::button_to_tool;
use crate::capture::CapturedFrame;
use crate::capture::RectI;
use crate::capture::apply_rounded_mask_bgra;
use crate::config::Language;
use crate::win32::ScreenBounds;
use crate::win32::dpi::MonitorLayout;

/// Data required to render one overlay frame.
pub struct OverlayRenderState<'a> {
    pub monitors: &'a MonitorLayout,
    pub theme: MacTheme,
    pub language: Language,
    pub scrim_alpha: f32,
    pub toolbar_alpha: f32,
    pub toolbar_y_offset: f32,
    pub sel_x: f32,
    pub sel_y: f32,
    pub sel_w: f32,
    pub sel_h: f32,
    pub corner_radius: f32,
    pub show_handles: bool,
    pub show_toolbar: bool,
    pub show_loupe: bool,
    pub cursor_local_x: f32,
    pub cursor_local_y: f32,
    pub scale: f32,
    pub annotations: &'a AnnotationStore,
    pub toolbar_layout: Option<&'a ToolbarLayout>,
    pub toolbar_interaction: ToolbarInteraction,
    pub text_editing: Option<(f32, f32, &'a str)>,
}

/// Pre-initialized D3D11 + DXGI + Direct2D 1.1 + DirectWrite context created on a background thread.
pub struct PrewarmedGpuContext {
    d3d_device: ID3D11Device,
    dxgi_factory: IDXGIFactory2,
    d2d_factory: ID2D1Factory1,
    d2d_device: ID2D1Device,
    d2d_context: ID2D1DeviceContext,
    solid_brush: ID2D1SolidColorBrush,
    dwrite_factory: IDWriteFactory,
    font_badge: IDWriteTextFormat,
    font_step: IDWriteTextFormat,
    font_text: IDWriteTextFormat,
    font_tooltip: IDWriteTextFormat,
    stroke_round: ID2D1StrokeStyle,
}

// SAFETY: `d3d_device` is thread-safe by D3D11 specification, `d2d_factory`/`d2d_device`/`d2d_context`
// are created with `D2D1_FACTORY_TYPE_MULTI_THREADED`, and `dwrite_factory` is `DWRITE_FACTORY_TYPE_SHARED`.
// Ownership is transferred once from the prewarm thread to the UI thread with no concurrent access.
unsafe impl Send for PrewarmedGpuContext {}

impl PrewarmedGpuContext {
    /// Initializes D3D11, DXGI, Direct2D 1.1, DirectWrite fonts, and shared brushes.
    pub fn create() -> Result<Self, String> {
        // SAFETY: Initializes thread-safe D3D11, DXGI, multi-threaded D2D1, and shared DirectWrite.
        unsafe {
            let d3d_device = create_d3d_device()?;
            let dxgi_device: IDXGIDevice = d3d_device
                .cast()
                .map_err(|err| format!("IDXGIDevice cast failed: {err}"))?;
            let dxgi_factory: IDXGIFactory2 =
                CreateDXGIFactory1().map_err(|err| format!("CreateDXGIFactory1 failed: {err}"))?;

            let d2d_factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, None)
                    .map_err(|err| format!("D2D1CreateFactory failed: {err}"))?;
            let d2d_device: ID2D1Device = d2d_factory
                .CreateDevice(&dxgi_device)
                .map_err(|err| format!("CreateDevice failed: {err}"))?;
            let d2d_context: ID2D1DeviceContext = d2d_device
                .CreateDeviceContext(
                    windows::Win32::Graphics::Direct2D::D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
                )
                .map_err(|err| format!("CreateDeviceContext failed: {err}"))?;

            d2d_context.SetUnitMode(D2D1_UNIT_MODE_PIXELS);
            d2d_context.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

            let solid_brush = d2d_context
                .CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 1.0,
                    },
                    None,
                )
                .map_err(|err| format!("CreateSolidColorBrush(shared) failed: {err}"))?;

            let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .map_err(|err| format!("DWriteCreateFactory failed: {err}"))?;
            let font_badge = dwrite_factory
                .CreateTextFormat(
                    w!("Segoe UI"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    12.5,
                    w!("zh-CN"),
                )
                .map_err(|err| format!("CreateTextFormat(badge) failed: {err}"))?;
            let _ = font_badge.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
            let _ = font_badge.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

            let font_step = dwrite_factory
                .CreateTextFormat(
                    w!("Segoe UI"),
                    None,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    14.0,
                    w!("zh-CN"),
                )
                .map_err(|err| format!("CreateTextFormat(step) failed: {err}"))?;
            let _ = font_step.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
            let _ = font_step.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

            let font_text = dwrite_factory
                .CreateTextFormat(
                    w!("Microsoft YaHei UI"),
                    None,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    18.0,
                    w!("zh-CN"),
                )
                .map_err(|err| format!("CreateTextFormat(text) failed: {err}"))?;
            let _ = font_text.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);

            let font_tooltip = dwrite_factory
                .CreateTextFormat(
                    w!("Microsoft YaHei UI"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    11.0,
                    w!("zh-CN"),
                )
                .map_err(|err| format!("CreateTextFormat(tooltip) failed: {err}"))?;
            let _ = font_tooltip.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
            let _ = font_tooltip.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

            let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 4.0,
                ..Default::default()
            };
            let stroke_round = ID2D1Factory::CreateStrokeStyle(&d2d_factory, &stroke_props, None)
                .map_err(|err| format!("CreateStrokeStyle failed: {err}"))?;

            Ok(Self {
                d3d_device,
                dxgi_factory,
                d2d_factory,
                d2d_device,
                d2d_context,
                solid_brush,
                dwrite_factory,
                font_badge,
                font_step,
                font_text,
                font_tooltip,
                stroke_round,
            })
        }
    }
}

/// Owns D3D11 + Direct2D 1.1 + DirectWrite resources for the active capture session.
///
/// Reuses cached brushes and 1/4-res blurred backdrop so each frame executes with zero COM allocations.
/// Dropped immediately when the capture overlay closes so background idle memory stays near zero.
pub struct D2dRenderer {
    d3d_device: ID3D11Device,
    d2d_factory: ID2D1Factory1,
    d2d_device: ID2D1Device,
    d2d_context: ID2D1DeviceContext,
    swap_chain: Option<IDXGISwapChain1>,
    target_bmp: Option<ID2D1Bitmap1>,
    desktop_bmp: ID2D1Bitmap1,
    desktop_brush: ID2D1BitmapBrush1,
    blurred_brush: ID2D1BitmapBrush1,
    solid_brush: ID2D1SolidColorBrush,
    dwrite_factory: IDWriteFactory,
    font_badge: IDWriteTextFormat,
    font_step: IDWriteTextFormat,
    font_text: IDWriteTextFormat,
    font_tooltip: IDWriteTextFormat,
    stroke_round: ID2D1StrokeStyle,
    width: u32,
    height: u32,
}

impl D2dRenderer {
    /// Creates an on-screen SwapChain-backed renderer for `hwnd` and pre-blurs `frame`.
    pub fn new_for_hwnd(hwnd: HWND, frame: &CapturedFrame) -> Result<Self, String> {
        let gpu = PrewarmedGpuContext::create()?;
        Self::from_prewarmed(gpu, Some(hwnd), frame)
    }

    /// Creates a headless offscreen renderer (used for deterministic E2E verification).
    pub fn new_headless(frame: &CapturedFrame) -> Result<Self, String> {
        let gpu = PrewarmedGpuContext::create()?;
        Self::from_prewarmed(gpu, None, frame)
    }

    /// Binds a prewarmed GPU context to `hwnd` and uploads the desktop + 1/4-res blurred bitmaps.
    pub fn from_prewarmed(
        gpu: PrewarmedGpuContext,
        hwnd: Option<HWND>,
        frame: &CapturedFrame,
    ) -> Result<Self, String> {
        let width = frame.bounds.width.max(1) as u32;
        let height = frame.bounds.height.max(1) as u32;

        // SAFETY: Binds optional SwapChain, uploads desktop + CPU-blurred 1/4-res bitmap to `gpu.d2d_context`.
        unsafe {
            let (swap_chain, target_bmp) = if let Some(target_hwnd) = hwnd {
                let sc_desc = DXGI_SWAP_CHAIN_DESC1 {
                    Width: width,
                    Height: height,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    Stereo: false.into(),
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    Scaling: windows::Win32::Graphics::Dxgi::DXGI_SCALING_NONE,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                    Flags: 0,
                };
                let sc = gpu
                    .dxgi_factory
                    .CreateSwapChainForHwnd(&gpu.d3d_device, target_hwnd, &sc_desc, None, None)
                    .map_err(|err| format!("CreateSwapChainForHwnd failed: {err}"))?;
                let back_buffer: IDXGISurface = sc
                    .GetBuffer(0)
                    .map_err(|err| format!("SwapChain GetBuffer(0) failed: {err}"))?;
                let target_props = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_IGNORE,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                };
                let target = gpu
                    .d2d_context
                    .CreateBitmapFromDxgiSurface(&back_buffer, Some(&target_props))
                    .map_err(|err| format!("CreateBitmapFromDxgiSurface failed: {err}"))?;
                gpu.d2d_context.SetTarget(&target);
                (Some(sc), Some(target))
            } else {
                (None, None)
            };

            let desktop_props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
                ..Default::default()
            };
            let desktop_bmp = gpu
                .d2d_context
                .CreateBitmap(
                    D2D_SIZE_U { width, height },
                    Some(frame.bgra.as_ptr().cast()),
                    width * 4,
                    &desktop_props,
                )
                .map_err(|err| format!("CreateBitmap(desktop) failed: {err}"))?;

            let (blurred_bgra, blur_w, blur_h) =
                build_blurred_bgra_quarter(&frame.bgra, width, height);
            let blurred_bmp = gpu
                .d2d_context
                .CreateBitmap(
                    D2D_SIZE_U {
                        width: blur_w,
                        height: blur_h,
                    },
                    Some(blurred_bgra.as_ptr().cast()),
                    blur_w * 4,
                    &desktop_props,
                )
                .map_err(|err| format!("CreateBitmap(blurred) failed: {err}"))?;

            let desktop_brush_props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
                extendModeX: D2D1_EXTEND_MODE_CLAMP,
                extendModeY: D2D1_EXTEND_MODE_CLAMP,
                interpolationMode: D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            };
            let desktop_brush = gpu
                .d2d_context
                .CreateBitmapBrush(&desktop_bmp, Some(&desktop_brush_props), None)
                .map_err(|err| format!("CreateBitmapBrush(desktop) failed: {err}"))?;

            let blurred_brush_props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
                extendModeX: D2D1_EXTEND_MODE_CLAMP,
                extendModeY: D2D1_EXTEND_MODE_CLAMP,
                interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
            };
            let blurred_brush = gpu
                .d2d_context
                .CreateBitmapBrush(&blurred_bmp, Some(&blurred_brush_props), None)
                .map_err(|err| format!("CreateBitmapBrush(blurred) failed: {err}"))?;
            let sx = width as f32 / blur_w as f32;
            let sy = height as f32 / blur_h as f32;
            blurred_brush.SetTransform(&Matrix3x2::scale(sx, sy));

            Ok(Self {
                d3d_device: gpu.d3d_device,
                d2d_factory: gpu.d2d_factory,
                d2d_device: gpu.d2d_device,
                d2d_context: gpu.d2d_context,
                swap_chain,
                target_bmp,
                desktop_bmp,
                desktop_brush,
                blurred_brush,
                solid_brush: gpu.solid_brush,
                dwrite_factory: gpu.dwrite_factory,
                font_badge: gpu.font_badge,
                font_step: gpu.font_step,
                font_text: gpu.font_text,
                font_tooltip: gpu.font_tooltip,
                stroke_round: gpu.stroke_round,
                width,
                height,
            })
        }
    }

    /// Renders a full interactive overlay frame and presents immediately without VSync blocking.
    pub fn render(
        &self,
        frame: &CapturedFrame,
        state: &OverlayRenderState<'_>,
    ) -> Result<(), String> {
        let Some(ref sc) = self.swap_chain else {
            return Err("render() called on headless renderer".to_owned());
        };
        let Some(ref target) = self.target_bmp else {
            return Err("missing swapchain target bitmap".to_owned());
        };

        // SAFETY: `d2d_context` is bound to `target` and SwapChain `Present(0, 0)` never blocks UI input.
        unsafe {
            self.d2d_context.SetTarget(target);
            self.d2d_context.BeginDraw();
            self.draw_overlay_scene(frame, state)?;
            self.d2d_context
                .EndDraw(None, None)
                .map_err(|err| format!("EndDraw failed: {err}"))?;
            let _ = sc.Present(0, DXGI_PRESENT(0));
        }
        Ok(())
    }

    /// Renders the complete overlay scene offscreen into a straight-alpha BGRA buffer for E2E verification.
    pub fn render_overlay_preview_bgra(
        &self,
        frame: &CapturedFrame,
        state: &OverlayRenderState<'_>,
    ) -> Result<Vec<u8>, String> {
        // SAFETY: Creates temporary GPU target + CPU staging bitmaps, draws the scene, and copies pixels.
        unsafe {
            let target_props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..Default::default()
            };
            let offscreen = self
                .d2d_context
                .CreateBitmap(
                    D2D_SIZE_U {
                        width: self.width,
                        height: self.height,
                    },
                    None,
                    0,
                    &target_props,
                )
                .map_err(|err| format!("CreateBitmap(offscreen) failed: {err}"))?;

            self.d2d_context.SetTarget(&offscreen);
            self.d2d_context.BeginDraw();
            self.draw_overlay_scene(frame, state)?;
            self.d2d_context
                .EndDraw(None, None)
                .map_err(|err| format!("EndDraw(offscreen) failed: {err}"))?;

            readback_bitmap(&self.d2d_context, &offscreen, self.width, self.height)
        }
    }

    /// Benchmarks `frame_count` consecutive overlay frames on a reusable GPU target and returns `(avg_ms, max_ms)`.
    pub fn benchmark_overlay_frames(
        &self,
        frame: &CapturedFrame,
        state: &OverlayRenderState<'_>,
        frame_count: usize,
    ) -> Result<(f64, f64), String> {
        // SAFETY: Allocates one reusable GPU target bitmap and times `frame_count` real `draw_overlay_scene` passes.
        unsafe {
            let target_props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..Default::default()
            };
            let target = self
                .d2d_context
                .CreateBitmap(
                    D2D_SIZE_U {
                        width: self.width,
                        height: self.height,
                    },
                    None,
                    0,
                    &target_props,
                )
                .map_err(|err| format!("CreateBitmap(bench) failed: {err}"))?;

            self.d2d_context.SetTarget(&target);
            let mut total_ms = 0.0_f64;
            let mut max_ms = 0.0_f64;

            for _ in 0..frame_count {
                let t0 = Instant::now();
                self.d2d_context.BeginDraw();
                self.draw_overlay_scene(frame, state)?;
                self.d2d_context
                    .EndDraw(None, None)
                    .map_err(|err| format!("EndDraw(bench) failed: {err}"))?;
                let dt = t0.elapsed().as_secs_f64() * 1000.0;
                total_ms += dt;
                max_ms = max_ms.max(dt);
            }
            Ok((total_ms / frame_count.max(1) as f64, max_ms))
        }
    }

    /// Exports the cropped selection with all GPU-rendered annotations and SDF rounded-corner alpha mask.
    pub fn render_cropped_export(
        &self,
        frame: &CapturedFrame,
        crop_local: RectI,
        corner_radius: f32,
        annotations: &[Annotation],
    ) -> Result<(Vec<u8>, u32, u32), String> {
        let w = crop_local.width.max(1) as u32;
        let h = crop_local.height.max(1) as u32;

        // SAFETY: Renders cropped desktop + annotations onto a GPU target bitmap, reads back to CPU,
        // and applies the SDF rounded-corner alpha mask.
        let mut bgra = unsafe {
            let target_props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..Default::default()
            };
            let target = self
                .d2d_context
                .CreateBitmap(
                    D2D_SIZE_U {
                        width: w,
                        height: h,
                    },
                    None,
                    0,
                    &target_props,
                )
                .map_err(|err| format!("CreateBitmap(export target) failed: {err}"))?;

            self.d2d_context.SetTarget(&target);
            self.d2d_context.BeginDraw();
            self.d2d_context.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            }));

            let src_rect = D2D_RECT_F {
                left: crop_local.x as f32,
                top: crop_local.y as f32,
                right: (crop_local.x + crop_local.width) as f32,
                bottom: (crop_local.y + crop_local.height) as f32,
            };
            let dst_rect = D2D_RECT_F {
                left: 0.0,
                top: 0.0,
                right: w as f32,
                bottom: h as f32,
            };
            self.d2d_context.DrawBitmap(
                &self.desktop_bmp,
                Some(&dst_rect),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                Some(&src_rect),
                None,
            );

            self.d2d_context.SetTransform(&Matrix3x2::translation(
                -(crop_local.x as f32),
                -(crop_local.y as f32),
            ));
            for item in annotations {
                self.draw_annotation(frame, item)?;
            }
            self.d2d_context.SetTransform(&Matrix3x2::identity());

            self.d2d_context
                .EndDraw(None, None)
                .map_err(|err| format!("EndDraw(export) failed: {err}"))?;

            readback_bitmap(&self.d2d_context, &target, w, h)?
        };

        for px in bgra.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
        if corner_radius > 0.5 {
            apply_rounded_mask_bgra(&mut bgra, w, h, corner_radius);
        }
        Ok((bgra, w, h))
    }

    unsafe fn set_brush(&self, color: Color) {
        // SAFETY: `self.solid_brush` is a valid cached brush owned by `self`.
        unsafe {
            self.solid_brush.SetColor(&color.to_d2d());
        }
    }

    unsafe fn set_brush_alpha(&self, color: Color, alpha_mul: f32) {
        // SAFETY: `self.solid_brush` is a valid cached brush owned by `self`.
        unsafe {
            self.solid_brush
                .SetColor(&color.with_alpha(color.a * alpha_mul));
        }
    }

    unsafe fn draw_overlay_scene(
        &self,
        frame: &CapturedFrame,
        state: &OverlayRenderState<'_>,
    ) -> Result<(), String> {
        let w_f = self.width as f32;
        let h_f = self.height as f32;
        let full_rect = D2D_RECT_F {
            left: 0.0,
            top: 0.0,
            right: w_f,
            bottom: h_f,
        };

        // SAFETY: Called exclusively between `BeginDraw` and `EndDraw` on `self.d2d_context`.
        unsafe {
            self.d2d_context.SetTransform(&Matrix3x2::identity());
            self.d2d_context.DrawBitmap(
                &self.desktop_bmp,
                Some(&full_rect),
                1.0,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                Some(&full_rect),
                None,
            );

            // Single full-screen scrim fill (no CPU geometry boolean operations).
            self.set_brush_alpha(state.theme.scrim, state.scrim_alpha);
            self.d2d_context
                .FillRectangle(&full_rect, &self.solid_brush);

            let has_sel = state.sel_w >= 2.0 && state.sel_h >= 2.0;
            if has_sel {
                let sel_rr = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: state.sel_x,
                        top: state.sel_y,
                        right: state.sel_x + state.sel_w,
                        bottom: state.sel_y + state.sel_h,
                    },
                    radiusX: state.corner_radius,
                    radiusY: state.corner_radius,
                };

                // Punch out crisp rounded selection directly with the cached 1:1 desktop bitmap brush.
                self.d2d_context
                    .FillRoundedRectangle(&sel_rr, &self.desktop_brush);

                let has_annotations = !state.annotations.items.is_empty()
                    || state.annotations.draft.is_some()
                    || state.text_editing.is_some();
                if has_annotations {
                    if state.corner_radius > 0.5 {
                        let sel_geo = self
                            .d2d_factory
                            .CreateRoundedRectangleGeometry(&sel_rr)
                            .map_err(|err| {
                                format!("CreateRoundedRectangleGeometry(clip) failed: {err}")
                            })?;
                        let clip_layer = D2D1_LAYER_PARAMETERS1 {
                            contentBounds: sel_rr.rect,
                            geometricMask: core::mem::ManuallyDrop::new(Some(
                                sel_geo
                                    .cast::<ID2D1Geometry>()
                                    .map_err(|e| format!("{e}"))?,
                            )),
                            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                            maskTransform: Matrix3x2::identity(),
                            opacity: 1.0,
                            ..Default::default()
                        };
                        self.d2d_context.PushLayer(&clip_layer, None);
                        for item in &state.annotations.items {
                            self.draw_annotation(frame, item)?;
                        }
                        if let Some(ref draft) = state.annotations.draft {
                            self.draw_annotation(frame, draft)?;
                        }
                        if let Some((tx, ty, text)) = state.text_editing {
                            let font_sz = 16.0 + (state.annotations.weight.px() - 2.2) * 2.5;
                            self.draw_live_text_box(
                                tx,
                                ty,
                                text,
                                state.annotations.current_color(),
                                font_sz,
                                state.scale,
                            )?;
                        }
                        self.d2d_context.PopLayer();
                        core::mem::ManuallyDrop::into_inner(clip_layer.geometricMask);
                    } else {
                        self.d2d_context
                            .PushAxisAlignedClip(&sel_rr.rect, D2D1_ANTIALIAS_MODE_ALIASED);
                        for item in &state.annotations.items {
                            self.draw_annotation(frame, item)?;
                        }
                        if let Some(ref draft) = state.annotations.draft {
                            self.draw_annotation(frame, draft)?;
                        }
                        if let Some((tx, ty, text)) = state.text_editing {
                            let font_sz = 16.0 + (state.annotations.weight.px() - 2.2) * 2.5;
                            self.draw_live_text_box(
                                tx,
                                ty,
                                text,
                                state.annotations.current_color(),
                                font_sz,
                                state.scale,
                            )?;
                        }
                        self.d2d_context.PopAxisAlignedClip();
                    }
                }

                let outer_ring = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: state.sel_x - 0.5,
                        top: state.sel_y - 0.5,
                        right: state.sel_x + state.sel_w + 0.5,
                        bottom: state.sel_y + state.sel_h + 0.5,
                    },
                    radiusX: if state.corner_radius > 0.5 {
                        state.corner_radius + 0.5
                    } else {
                        0.0
                    },
                    radiusY: if state.corner_radius > 0.5 {
                        state.corner_radius + 0.5
                    } else {
                        0.0
                    },
                };
                self.set_brush(state.theme.selection_border);
                self.d2d_context
                    .DrawRoundedRectangle(&outer_ring, &self.solid_brush, 2.0, None);

                if state.show_handles {
                    self.draw_selection_handles(state);
                }

                self.draw_dimension_badge(state);

                if state.show_toolbar
                    && state.annotations.active_tool == Some(AnnotationTool::Mosaic)
                    && state.cursor_local_x >= state.sel_x
                    && state.cursor_local_x <= state.sel_x + state.sel_w
                    && state.cursor_local_y >= state.sel_y
                    && state.cursor_local_y <= state.sel_y + state.sel_h
                {
                    let (_, brush_r) =
                        mosaic_brush_params(state.annotations.weight, state.scale.max(1.0));
                    let ring = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: state.cursor_local_x,
                            Y: state.cursor_local_y,
                        },
                        radiusX: brush_r,
                        radiusY: brush_r,
                    };
                    self.set_brush(Color::rgba8(0, 0, 0, 0.45));
                    self.d2d_context
                        .DrawEllipse(&ring, &self.solid_brush, 2.2, None);
                    self.set_brush(Color::rgba8(255, 255, 255, 0.92));
                    self.d2d_context
                        .DrawEllipse(&ring, &self.solid_brush, 1.2, None);
                }
            }

            if state.show_loupe {
                self.draw_loupe(frame, state)?;
            }

            if state.show_toolbar
                && state.toolbar_alpha > 0.02
                && let Some(layout) = state.toolbar_layout
            {
                self.draw_toolbar(state, layout);
            }
        }
        Ok(())
    }

    unsafe fn draw_selection_handles(&self, state: &OverlayRenderState<'_>) {
        let s = state.scale.max(1.0);
        let r = 4.5 * s;
        let x0 = state.sel_x;
        let y0 = state.sel_y;
        let x1 = state.sel_x + state.sel_w;
        let y1 = state.sel_y + state.sel_h;
        let xm = (x0 + x1) * 0.5;
        let ym = (y0 + y1) * 0.5;
        let pts = [
            (x0, y0),
            (xm, y0),
            (x1, y0),
            (x1, ym),
            (x1, y1),
            (xm, y1),
            (x0, y1),
            (x0, ym),
        ];

        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
        unsafe {
            for (cx, cy) in pts {
                self.set_brush(state.theme.shadow_contact);
                let sh_e = D2D1_ELLIPSE {
                    point: Vector2 {
                        X: cx,
                        Y: cy + 1.2 * s,
                    },
                    radiusX: r + 0.8 * s,
                    radiusY: r + 0.8 * s,
                };
                self.d2d_context.FillEllipse(&sh_e, &self.solid_brush);

                let e = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: r,
                    radiusY: r,
                };
                self.set_brush(state.theme.handle_fill);
                self.d2d_context.FillEllipse(&e, &self.solid_brush);
                self.set_brush(state.theme.handle_stroke);
                self.d2d_context
                    .DrawEllipse(&e, &self.solid_brush, 1.6 * s, None);
            }
        }
    }

    unsafe fn draw_dimension_badge(&self, state: &OverlayRenderState<'_>) {
        let s = state.scale.max(1.0);
        let w_px = state.sel_w.round().max(1.0) as i32;
        let h_px = state.sel_h.round().max(1.0) as i32;
        let text = if state.corner_radius > 0.5 {
            format!("{w_px} × {h_px}  R{}", state.corner_radius.round() as i32)
        } else {
            format!("{w_px} × {h_px}")
        };
        let badge_w = (text.len() as f32 * 7.6 + 22.0) * s;
        let badge_h = 26.0 * s;
        let margin = 10.0 * s;
        let screen = state
            .monitors
            .screen_for(state.sel_x, state.sel_y, state.sel_w, state.sel_h);
        let left = screen.x as f32 + margin;
        let top = screen.y as f32 + margin;
        let right = (screen.x + screen.width) as f32 - margin;
        let bottom = (screen.y + screen.height) as f32 - margin;
        let bx = state.sel_x.clamp(left, (right - badge_w).max(left));
        let gap = 8.0 * s;
        let mut above = state.sel_y - badge_h - gap;
        let mut inside = state.sel_y + gap;
        if state.show_toolbar
            && let Some(layout) = state.toolbar_layout
        {
            // Leave both toolbar rows clear when the controls flip above the selection.
            let bar_bottom = layout
                .prop_bar
                .as_ref()
                .map_or(layout.bar_y + layout.bar_h, |p| p.y + p.h);
            if bx < layout.bar_x + layout.bar_w && bx + badge_w > layout.bar_x {
                if above + badge_h > layout.bar_y && above < bar_bottom {
                    above = layout.bar_y - badge_h - gap;
                }
                if inside + badge_h > layout.bar_y && inside < bar_bottom {
                    inside = bar_bottom + gap;
                }
            }
        }
        let by = if above >= top { above } else { inside }.clamp(top, (bottom - badge_h).max(top));

        let rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: bx,
                top: by,
                right: bx + badge_w,
                bottom: by + badge_h,
            },
            radiusX: 8.0 * s,
            radiusY: 8.0 * s,
        };

        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
        unsafe {
            self.set_brush(state.theme.badge_bg);
            self.d2d_context
                .FillRoundedRectangle(&rr, &self.solid_brush);
            self.set_brush(state.theme.badge_border);
            self.d2d_context
                .DrawRoundedRectangle(&rr, &self.solid_brush, 1.0, None);
            self.set_brush(state.theme.badge_text);
            let wide: Vec<u16> = text.encode_utf16().collect();
            self.d2d_context.DrawText(
                &wide,
                &self.font_badge,
                &rr.rect,
                &self.solid_brush,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_frosted_pill(
        &self,
        theme: MacTheme,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        alpha: f32,
        scale: f32,
    ) {
        let rect = D2D_RECT_F {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: radius,
            radiusY: radius,
        };

        // SAFETY: Draws dual-layer soft shadows and frosted glass using cached brushes with zero allocations.
        unsafe {
            let ambient_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: x - 2.0 * scale,
                    top: y + 4.0 * scale,
                    right: x + w + 2.0 * scale,
                    bottom: y + h + 10.0 * scale,
                },
                radiusX: radius + 2.0 * scale,
                radiusY: radius + 2.0 * scale,
            };
            self.set_brush_alpha(theme.shadow_ambient, alpha);
            self.d2d_context
                .FillRoundedRectangle(&ambient_rr, &self.solid_brush);

            let contact_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: x,
                    top: y + 1.5 * scale,
                    right: x + w,
                    bottom: y + h + 3.5 * scale,
                },
                radiusX: radius,
                radiusY: radius,
            };
            self.set_brush_alpha(theme.shadow_contact, alpha);
            self.d2d_context
                .FillRoundedRectangle(&contact_rr, &self.solid_brush);

            // Real frosted backdrop in a single FillRoundedRectangle call (zero PushLayer!).
            self.blurred_brush.SetOpacity(alpha);
            self.d2d_context
                .FillRoundedRectangle(&rr, &self.blurred_brush);

            self.set_brush_alpha(theme.glass_tint, alpha);
            self.d2d_context
                .FillRoundedRectangle(&rr, &self.solid_brush);

            // Subtle micro-skeuomorphic top highlight band.
            let inner_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: x + 1.0,
                    top: y + 1.0,
                    right: x + w - 1.0,
                    bottom: y + h - 1.0,
                },
                radiusX: (radius - 1.0).max(1.0),
                radiusY: (radius - 1.0).max(1.0),
            };
            self.set_brush_alpha(theme.glass_inner_highlight, alpha);
            self.d2d_context
                .DrawRoundedRectangle(&inner_rr, &self.solid_brush, 1.0, None);

            self.set_brush_alpha(theme.glass_border, alpha);
            self.d2d_context
                .DrawRoundedRectangle(&rr, &self.solid_brush, 1.0, None);
        }
    }

    unsafe fn draw_toolbar(&self, state: &OverlayRenderState<'_>, layout: &ToolbarLayout) {
        let s = layout.scale;
        let dy = state.toolbar_y_offset;
        let alpha = state.toolbar_alpha.clamp(0.0, 1.0);

        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
        unsafe {
            self.draw_frosted_pill(
                state.theme,
                layout.bar_x,
                layout.bar_y + dy,
                layout.bar_w,
                layout.bar_h,
                layout.bar_radius,
                alpha,
                s,
            );

            for btn in &layout.buttons {
                let by = btn.y + dy;
                let is_tool_active = button_to_tool(btn.id).is_some()
                    && button_to_tool(btn.id) == state.annotations.active_tool;
                let is_hovered = state.toolbar_interaction.hovered_btn == Some(btn.id);
                let is_pressed = state.toolbar_interaction.pressed_btn == Some(btn.id);
                let press_offset = if is_pressed { 1.0 * s } else { 0.0 };

                let btn_rr = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: btn.x,
                        top: by + press_offset,
                        right: btn.x + btn.w,
                        bottom: by + btn.h + press_offset,
                    },
                    radiusX: 7.0 * s,
                    radiusY: 7.0 * s,
                };

                let mut icon_color = state.theme.icon_primary;
                if (btn.id == ToolbarButtonId::Undo && !state.annotations.can_undo())
                    || (btn.id == ToolbarButtonId::Redo && !state.annotations.can_redo())
                {
                    icon_color = state.theme.icon_muted;
                }

                if btn.id == ToolbarButtonId::CopyConfirm {
                    let fill_c = if is_hovered {
                        Color::rgba8(26, 146, 255, 1.0)
                    } else {
                        state.theme.btn_active_top
                    };
                    self.set_brush_alpha(fill_c, alpha);
                    self.d2d_context
                        .FillRoundedRectangle(&btn_rr, &self.solid_brush);
                    self.set_brush_alpha(Color::rgba8(255, 255, 255, 0.28), alpha);
                    self.d2d_context
                        .DrawRoundedRectangle(&btn_rr, &self.solid_brush, 1.0, None);
                    icon_color = Color::rgba8(255, 255, 255, 1.0);
                } else if is_tool_active {
                    self.set_brush_alpha(state.theme.btn_active_top, alpha);
                    self.d2d_context
                        .FillRoundedRectangle(&btn_rr, &self.solid_brush);
                    self.set_brush_alpha(Color::rgba8(255, 255, 255, 0.28), alpha);
                    self.d2d_context
                        .DrawRoundedRectangle(&btn_rr, &self.solid_brush, 1.0, None);
                    icon_color = Color::rgba8(255, 255, 255, 1.0);
                } else if is_hovered {
                    self.set_brush_alpha(state.theme.btn_hover_top, alpha);
                    self.d2d_context
                        .FillRoundedRectangle(&btn_rr, &self.solid_brush);
                }

                self.set_brush_alpha(icon_color, alpha);
                self.draw_toolbar_icon(
                    btn.id,
                    btn.x + btn.w * 0.5,
                    by + btn.h * 0.5 + press_offset,
                    6.4 * s,
                    s,
                );

                if btn.is_divider_after {
                    let dx = btn.x + btn.w + 4.5 * s;
                    self.set_brush_alpha(state.theme.divider, alpha);
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: dx,
                            Y: by + 5.0 * s,
                        },
                        Vector2 {
                            X: dx,
                            Y: by + btn.h - 5.0 * s,
                        },
                        &self.solid_brush,
                        1.0,
                        None,
                    );
                }
            }

            if let Some(prop) = &layout.prop_bar {
                self.draw_frosted_pill(
                    state.theme,
                    prop.x,
                    prop.y + dy,
                    prop.w,
                    prop.h,
                    prop.radius,
                    alpha,
                    s,
                );

                for &(weight, wx, wy, ww, wh) in &prop.weights {
                    let is_active = state.annotations.weight == weight;
                    let is_hovered =
                        state.toolbar_interaction.hovered_prop == Some(PropertyHit::Weight(weight));
                    let wrr = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: wx,
                            top: wy + dy,
                            right: wx + ww,
                            bottom: wy + dy + wh,
                        },
                        radiusX: 6.5 * s,
                        radiusY: 6.5 * s,
                    };
                    if is_active {
                        self.set_brush_alpha(state.theme.btn_active_top, alpha);
                        self.d2d_context
                            .FillRoundedRectangle(&wrr, &self.solid_brush);
                    } else if is_hovered {
                        self.set_brush_alpha(state.theme.btn_hover_top, alpha);
                        self.d2d_context
                            .FillRoundedRectangle(&wrr, &self.solid_brush);
                    }

                    let dot_r = match weight {
                        StrokeWeight::Thin => 1.8 * s,
                        StrokeWeight::Medium => 3.0 * s,
                        StrokeWeight::Thick => 4.2 * s,
                    };
                    let dot_color = if is_active {
                        Color::rgba8(255, 255, 255, 1.0)
                    } else {
                        state.theme.icon_primary
                    };
                    self.set_brush_alpha(dot_color, alpha);
                    let dot = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: wx + ww * 0.5,
                            Y: wy + dy + wh * 0.5,
                        },
                        radiusX: dot_r,
                        radiusY: dot_r,
                    };
                    self.d2d_context.FillEllipse(&dot, &self.solid_brush);
                }

                let div_x = prop.x + 81.0 * s;
                self.set_brush_alpha(state.theme.divider, alpha);
                self.d2d_context.DrawLine(
                    Vector2 {
                        X: div_x,
                        Y: prop.y + dy + 6.0 * s,
                    },
                    Vector2 {
                        X: div_x,
                        Y: prop.y + dy + prop.h - 6.0 * s,
                    },
                    &self.solid_brush,
                    1.0,
                    None,
                );

                for &(idx, cx, cy, r) in &prop.swatches {
                    let c = ANNOTATION_PALETTE[idx];
                    self.set_brush_alpha(c, alpha);
                    let e = D2D1_ELLIPSE {
                        point: Vector2 { X: cx, Y: cy + dy },
                        radiusX: r,
                        radiusY: r,
                    };
                    self.d2d_context.FillEllipse(&e, &self.solid_brush);
                    if idx == state.annotations.color_index {
                        self.set_brush_alpha(state.theme.handle_fill, alpha);
                        let ring = D2D1_ELLIPSE {
                            point: Vector2 { X: cx, Y: cy + dy },
                            radiusX: r + 2.0 * s,
                            radiusY: r + 2.0 * s,
                        };
                        self.d2d_context
                            .DrawEllipse(&ring, &self.solid_brush, 1.8 * s, None);
                    }
                }
            }

            if let Some((tip_text, ax, ay, aw, ah)) =
                layout.hovered_tooltip(state.toolbar_interaction, state.language)
            {
                self.draw_tooltip(
                    state.theme,
                    tip_text,
                    ax,
                    ay + dy,
                    aw,
                    ah,
                    alpha,
                    s,
                    layout.screen,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_tooltip(
        &self,
        theme: MacTheme,
        text: &str,
        anchor_x: f32,
        anchor_y: f32,
        anchor_w: f32,
        anchor_h: f32,
        alpha: f32,
        scale: f32,
        screen: ScreenBounds,
    ) {
        let mut text_w = 0.0_f32;
        for ch in text.chars() {
            text_w += if ch.is_ascii() { 6.6 } else { 12.0 };
        }
        let tip_w = (text_w + 16.0) * scale;
        let tip_h = 22.0 * scale;
        let margin = 8.0 * scale;

        let left = screen.x as f32 + margin;
        let top = screen.y as f32 + margin;
        let right = (screen.x + screen.width) as f32 - margin;
        let bottom = (screen.y + screen.height) as f32 - margin;
        let cx = anchor_x + anchor_w * 0.5;
        let tx = (cx - tip_w * 0.5).clamp(left, (right - tip_w).max(left));
        let above_y = anchor_y - tip_h - 6.0 * scale;
        let ty = if above_y >= top {
            above_y
        } else {
            (anchor_y + anchor_h + 6.0 * scale).min(bottom - tip_h)
        };

        let sh_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: tx,
                top: ty + 2.0 * scale,
                right: tx + tip_w,
                bottom: ty + tip_h + 3.0 * scale,
            },
            radiusX: 7.0 * scale,
            radiusY: 7.0 * scale,
        };
        let rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: tx,
                top: ty,
                right: tx + tip_w,
                bottom: ty + tip_h,
            },
            radiusX: 7.0 * scale,
            radiusY: 7.0 * scale,
        };

        // SAFETY: Called within active `BeginDraw`/`EndDraw`, reusing `self.solid_brush`.
        unsafe {
            self.set_brush_alpha(theme.shadow_contact, alpha);
            self.d2d_context
                .FillRoundedRectangle(&sh_rr, &self.solid_brush);
            self.set_brush_alpha(theme.badge_bg, alpha);
            self.d2d_context
                .FillRoundedRectangle(&rr, &self.solid_brush);
            self.set_brush_alpha(theme.badge_border, alpha);
            self.d2d_context
                .DrawRoundedRectangle(&rr, &self.solid_brush, 1.0, None);
            self.set_brush_alpha(theme.badge_text, alpha);

            let wide: Vec<u16> = text.encode_utf16().collect();
            self.d2d_context.DrawText(
                &wide,
                &self.font_tooltip,
                &rr.rect,
                &self.solid_brush,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    unsafe fn draw_toolbar_icon(&self, id: ToolbarButtonId, cx: f32, cy: f32, r: f32, scale: f32) {
        let lw = 1.5 * scale;
        let brush = &self.solid_brush;
        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
        unsafe {
            match id {
                ToolbarButtonId::ToolRect => {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - r * 0.85,
                            top: cy - r * 0.72,
                            right: cx + r * 0.85,
                            bottom: cy + r * 0.72,
                        },
                        radiusX: 2.2 * scale,
                        radiusY: 2.2 * scale,
                    };
                    self.d2d_context.DrawRoundedRectangle(&rr, brush, lw, None);
                }
                ToolbarButtonId::ToolEllipse => {
                    let e = D2D1_ELLIPSE {
                        point: Vector2 { X: cx, Y: cy },
                        radiusX: r * 0.85,
                        radiusY: r * 0.72,
                    };
                    self.d2d_context.DrawEllipse(&e, brush, lw, None);
                }
                ToolbarButtonId::ToolArrow => {
                    let p0 = Vector2 {
                        X: cx - r * 0.75,
                        Y: cy + r * 0.65,
                    };
                    let p1 = Vector2 {
                        X: cx + r * 0.75,
                        Y: cy - r * 0.65,
                    };
                    self.d2d_context
                        .DrawLine(p0, p1, brush, lw, &self.stroke_round);
                    self.d2d_context.DrawLine(
                        p1,
                        Vector2 {
                            X: p1.X - r * 0.65,
                            Y: p1.Y,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        p1,
                        Vector2 {
                            X: p1.X,
                            Y: p1.Y + r * 0.65,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::ToolPen => {
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.7,
                            Y: cy + r * 0.65,
                        },
                        Vector2 {
                            X: cx + r * 0.6,
                            Y: cy - r * 0.65,
                        },
                        brush,
                        lw * 1.15,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.7,
                            Y: cy + r * 0.65,
                        },
                        Vector2 {
                            X: cx - r * 0.85,
                            Y: cy + r * 0.8,
                        },
                        brush,
                        lw * 0.8,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::ToolMosaic => {
                    let cell = r * 0.5;
                    for row in 0..3 {
                        for col in 0..3 {
                            if (row + col) % 2 == 0 {
                                let cell_rect = D2D_RECT_F {
                                    left: cx - cell * 1.5 + col as f32 * cell,
                                    top: cy - cell * 1.5 + row as f32 * cell,
                                    right: cx - cell * 0.5 + col as f32 * cell,
                                    bottom: cy - cell * 0.5 + row as f32 * cell,
                                };
                                self.d2d_context.FillRectangle(&cell_rect, brush);
                            }
                        }
                    }
                }
                ToolbarButtonId::ToolStep => {
                    let e = D2D1_ELLIPSE {
                        point: Vector2 { X: cx, Y: cy },
                        radiusX: r * 0.85,
                        radiusY: r * 0.85,
                    };
                    self.d2d_context.DrawEllipse(&e, brush, lw, None);
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx,
                            Y: cy - r * 0.4,
                        },
                        Vector2 {
                            X: cx,
                            Y: cy + r * 0.4,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::ToolText => {
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.7,
                            Y: cy - r * 0.65,
                        },
                        Vector2 {
                            X: cx + r * 0.7,
                            Y: cy - r * 0.65,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx,
                            Y: cy - r * 0.65,
                        },
                        Vector2 {
                            X: cx,
                            Y: cy + r * 0.75,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::Undo => {
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.7,
                            Y: cy - r * 0.1,
                        },
                        Vector2 {
                            X: cx + r * 0.55,
                            Y: cy - r * 0.1,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx + r * 0.55,
                            Y: cy - r * 0.1,
                        },
                        Vector2 {
                            X: cx + r * 0.55,
                            Y: cy + r * 0.55,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.7,
                            Y: cy - r * 0.1,
                        },
                        Vector2 {
                            X: cx - r * 0.25,
                            Y: cy - r * 0.55,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.7,
                            Y: cy - r * 0.1,
                        },
                        Vector2 {
                            X: cx - r * 0.25,
                            Y: cy + r * 0.35,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::Redo => {
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.55,
                            Y: cy - r * 0.1,
                        },
                        Vector2 {
                            X: cx + r * 0.7,
                            Y: cy - r * 0.1,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.55,
                            Y: cy - r * 0.1,
                        },
                        Vector2 {
                            X: cx - r * 0.55,
                            Y: cy + r * 0.55,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx + r * 0.7,
                            Y: cy - r * 0.1,
                        },
                        Vector2 {
                            X: cx + r * 0.25,
                            Y: cy - r * 0.55,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx + r * 0.7,
                            Y: cy - r * 0.1,
                        },
                        Vector2 {
                            X: cx + r * 0.25,
                            Y: cy + r * 0.35,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::Pin => {
                    let head = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: cx,
                            Y: cy - r * 0.35,
                        },
                        radiusX: r * 0.45,
                        radiusY: r * 0.45,
                    };
                    self.d2d_context.DrawEllipse(&head, brush, lw, None);
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx,
                            Y: cy + r * 0.1,
                        },
                        Vector2 {
                            X: cx,
                            Y: cy + r * 0.85,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::Save => {
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx,
                            Y: cy - r * 0.75,
                        },
                        Vector2 {
                            X: cx,
                            Y: cy + r * 0.25,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx,
                            Y: cy + r * 0.25,
                        },
                        Vector2 {
                            X: cx - r * 0.45,
                            Y: cy - r * 0.2,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx,
                            Y: cy + r * 0.25,
                        },
                        Vector2 {
                            X: cx + r * 0.45,
                            Y: cy - r * 0.2,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.75,
                            Y: cy + r * 0.65,
                        },
                        Vector2 {
                            X: cx + r * 0.75,
                            Y: cy + r * 0.65,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::Cancel => {
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.6,
                            Y: cy - r * 0.6,
                        },
                        Vector2 {
                            X: cx + r * 0.6,
                            Y: cy + r * 0.6,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx + r * 0.6,
                            Y: cy - r * 0.6,
                        },
                        Vector2 {
                            X: cx - r * 0.6,
                            Y: cy + r * 0.6,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
                ToolbarButtonId::CopyConfirm => {
                    // Standard overlapping two-sheet copy icon.
                    let back_l = cx - r * 0.72;
                    let back_t = cy - r * 0.78;
                    let back_r = cx + r * 0.28;
                    let back_b = cy + r * 0.34;
                    let front_rr = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - r * 0.28,
                            top: cy - r * 0.34,
                            right: cx + r * 0.72,
                            bottom: cy + r * 0.78,
                        },
                        radiusX: 1.5 * scale,
                        radiusY: 1.5 * scale,
                    };
                    self.d2d_context
                        .DrawRoundedRectangle(&front_rr, brush, lw, None);
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: back_l,
                            Y: back_b - r * 0.25,
                        },
                        Vector2 {
                            X: back_l,
                            Y: back_t,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: back_l,
                            Y: back_t,
                        },
                        Vector2 {
                            X: back_r,
                            Y: back_t,
                        },
                        brush,
                        lw,
                        &self.stroke_round,
                    );
                }
            }
        }
    }

    unsafe fn draw_loupe(
        &self,
        frame: &CapturedFrame,
        state: &OverlayRenderState<'_>,
    ) -> Result<(), String> {
        let loupe = LoupeLayout::compute(
            state.cursor_local_x,
            state.cursor_local_y,
            state.monitors,
            state.scale,
        );
        let s = loupe.scale;

        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
        unsafe {
            self.draw_frosted_pill(
                state.theme,
                loupe.x,
                loupe.y,
                loupe.w,
                loupe.h,
                12.0 * s,
                1.0,
                s,
            );

            let cx_px = state.cursor_local_x.round() as i32;
            let cy_px = state.cursor_local_y.round() as i32;
            let src_rect = D2D_RECT_F {
                left: (cx_px - 5) as f32,
                top: (cy_px - 5) as f32,
                right: (cx_px + 6) as f32,
                bottom: (cy_px + 6) as f32,
            };
            let dst_rect = D2D_RECT_F {
                left: loupe.grid_x,
                top: loupe.grid_y,
                right: loupe.grid_x + loupe.grid_size,
                bottom: loupe.grid_y + loupe.grid_size,
            };

            self.d2d_context
                .PushAxisAlignedClip(&dst_rect, D2D1_ANTIALIAS_MODE_ALIASED);
            self.d2d_context.DrawBitmap(
                &self.desktop_bmp,
                Some(&dst_rect),
                1.0,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                Some(&src_rect),
                None,
            );

            self.set_brush(Color::rgba8(128, 134, 148, 0.24));
            for i in 1..11 {
                let offset = i as f32 * loupe.cell_size;
                self.d2d_context.DrawLine(
                    Vector2 {
                        X: loupe.grid_x + offset,
                        Y: loupe.grid_y,
                    },
                    Vector2 {
                        X: loupe.grid_x + offset,
                        Y: loupe.grid_y + loupe.grid_size,
                    },
                    &self.solid_brush,
                    1.0,
                    None,
                );
                self.d2d_context.DrawLine(
                    Vector2 {
                        X: loupe.grid_x,
                        Y: loupe.grid_y + offset,
                    },
                    Vector2 {
                        X: loupe.grid_x + loupe.grid_size,
                        Y: loupe.grid_y + offset,
                    },
                    &self.solid_brush,
                    1.0,
                    None,
                );
            }
            self.d2d_context.PopAxisAlignedClip();

            let center_rect = D2D_RECT_F {
                left: loupe.grid_x + 5.0 * loupe.cell_size,
                top: loupe.grid_y + 5.0 * loupe.cell_size,
                right: loupe.grid_x + 6.0 * loupe.cell_size,
                bottom: loupe.grid_y + 6.0 * loupe.cell_size,
            };
            self.set_brush(state.theme.accent);
            self.d2d_context
                .DrawRectangle(&center_rect, &self.solid_brush, 1.5, None);

            let px = frame.sample_bgra(frame.bounds.x + cx_px, frame.bounds.y + cy_px);
            let hex = format_hex_bgra(px);
            let info_text = format!("{hex}  ({cx_px}, {cy_px})");
            let wide: Vec<u16> = info_text.encode_utf16().collect();
            self.set_brush(state.theme.icon_primary);
            let text_rect = D2D_RECT_F {
                left: loupe.x + 4.0 * s,
                top: loupe.grid_y + loupe.grid_size + 4.0 * s,
                right: loupe.x + loupe.w - 4.0 * s,
                bottom: loupe.y + loupe.h - 4.0 * s,
            };
            self.d2d_context.DrawText(
                &wide,
                &self.font_badge,
                &text_rect,
                &self.solid_brush,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }

    unsafe fn draw_annotation(
        &self,
        _frame: &CapturedFrame,
        item: &Annotation,
    ) -> Result<(), String> {
        // SAFETY: Called within active `BeginDraw`/`EndDraw`, reusing `self.solid_brush`.
        unsafe {
            match item {
                Annotation::Rect {
                    x0,
                    y0,
                    x1,
                    y1,
                    color,
                    stroke_width,
                } => {
                    self.set_brush(*color);
                    let rr = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: x0.min(*x1),
                            top: y0.min(*y1),
                            right: x0.max(*x1),
                            bottom: y0.max(*y1),
                        },
                        radiusX: 4.0,
                        radiusY: 4.0,
                    };
                    self.d2d_context.DrawRoundedRectangle(
                        &rr,
                        &self.solid_brush,
                        *stroke_width,
                        None,
                    );
                }
                Annotation::Ellipse {
                    x0,
                    y0,
                    x1,
                    y1,
                    color,
                    stroke_width,
                } => {
                    self.set_brush(*color);
                    let e = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: (x0 + x1) * 0.5,
                            Y: (y0 + y1) * 0.5,
                        },
                        radiusX: (x1 - x0).abs() * 0.5,
                        radiusY: (y1 - y0).abs() * 0.5,
                    };
                    self.d2d_context
                        .DrawEllipse(&e, &self.solid_brush, *stroke_width, None);
                }
                Annotation::Arrow {
                    x0,
                    y0,
                    x1,
                    y1,
                    color,
                    stroke_width,
                } => {
                    let dx = x1 - x0;
                    let dy = y1 - y0;
                    let raw_len = (dx * dx + dy * dy).sqrt();
                    if raw_len < 2.0 {
                        return Ok(());
                    }
                    self.set_brush(*color);
                    let ux = dx / raw_len;
                    let uy = dy / raw_len;
                    let px = -uy;
                    let py = ux;

                    let head_len = (stroke_width * 4.2).max(10.0).min(raw_len * 0.65);
                    let head_half_w = head_len * 0.48;
                    let shaft_end_x = x1 - ux * head_len * 0.72;
                    let shaft_end_y = y1 - uy * head_len * 0.72;

                    self.d2d_context.DrawLine(
                        Vector2 { X: *x0, Y: *y0 },
                        Vector2 {
                            X: shaft_end_x,
                            Y: shaft_end_y,
                        },
                        &self.solid_brush,
                        *stroke_width,
                        &self.stroke_round,
                    );

                    let path = self
                        .d2d_factory
                        .CreatePathGeometry()
                        .map_err(|e| format!("{e}"))?;
                    let sink = path.Open().map_err(|e| format!("{e}"))?;
                    sink.BeginFigure(Vector2 { X: *x1, Y: *y1 }, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(Vector2 {
                        X: x1 - ux * head_len + px * head_half_w,
                        Y: y1 - uy * head_len + py * head_half_w,
                    });
                    sink.AddLine(Vector2 {
                        X: x1 - ux * head_len * 0.72,
                        Y: y1 - uy * head_len * 0.72,
                    });
                    sink.AddLine(Vector2 {
                        X: x1 - ux * head_len - px * head_half_w,
                        Y: y1 - uy * head_len - py * head_half_w,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    sink.Close().map_err(|e| format!("{e}"))?;
                    self.d2d_context
                        .FillGeometry(&path, &self.solid_brush, None);
                }
                Annotation::Pen {
                    points,
                    color,
                    stroke_width,
                } => {
                    if points.len() >= 2 {
                        self.set_brush(*color);
                        for pair in points.windows(2) {
                            self.d2d_context.DrawLine(
                                Vector2 {
                                    X: pair[0].x,
                                    Y: pair[0].y,
                                },
                                Vector2 {
                                    X: pair[1].x,
                                    Y: pair[1].y,
                                },
                                &self.solid_brush,
                                *stroke_width,
                                &self.stroke_round,
                            );
                        }
                    }
                }
                Annotation::Mosaic {
                    cell_size, cells, ..
                } => {
                    for cell in cells {
                        self.set_brush(Color::rgba8(cell.r, cell.g, cell.b, 1.0));
                        let left = cell.col as f32 * *cell_size;
                        let top = cell.row as f32 * *cell_size;
                        let cell_rect = D2D_RECT_F {
                            left,
                            top,
                            right: left + *cell_size,
                            bottom: top + *cell_size,
                        };
                        self.d2d_context
                            .FillRectangle(&cell_rect, &self.solid_brush);
                    }
                }
                Annotation::Step {
                    x,
                    y,
                    index,
                    color,
                    radius,
                } => {
                    let e = D2D1_ELLIPSE {
                        point: Vector2 { X: *x, Y: *y },
                        radiusX: *radius,
                        radiusY: *radius,
                    };
                    self.set_brush(*color);
                    self.d2d_context.FillEllipse(&e, &self.solid_brush);
                    self.set_brush(Color::rgba8(255, 255, 255, 0.96));
                    self.d2d_context
                        .DrawEllipse(&e, &self.solid_brush, 1.8, None);

                    let label = index.to_string();
                    let wide: Vec<u16> = label.encode_utf16().collect();
                    let rect = D2D_RECT_F {
                        left: x - radius,
                        top: y - radius,
                        right: x + radius,
                        bottom: y + radius,
                    };
                    self.d2d_context.DrawText(
                        &wide,
                        &self.font_step,
                        &rect,
                        &self.solid_brush,
                        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                        windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                Annotation::Text {
                    x,
                    y,
                    text,
                    color,
                    font_size,
                } => {
                    self.set_brush(*color);
                    let wide: Vec<u16> = text.encode_utf16().collect();
                    let fmt = self.create_text_format(*font_size)?;
                    let rect = D2D_RECT_F {
                        left: *x,
                        top: *y,
                        right: x + 1200.0,
                        bottom: y + 400.0,
                    };
                    self.d2d_context.DrawText(
                        &wide,
                        &fmt,
                        &rect,
                        &self.solid_brush,
                        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                        windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
            }
        }
        Ok(())
    }

    unsafe fn draw_live_text_box(
        &self,
        x: f32,
        y: f32,
        text: &str,
        color: Color,
        font_size: f32,
        scale: f32,
    ) -> Result<(), String> {
        let s = scale.max(1.0);
        let box_w = ((text.chars().count().max(4) as f32) * (font_size * 0.78) + 28.0) * s;
        let box_h = (font_size + 14.0) * s;
        let rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: x - 6.0 * s,
                top: y - 4.0 * s,
                right: x + box_w,
                bottom: y + box_h,
            },
            radiusX: 6.0 * s,
            radiusY: 6.0 * s,
        };
        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
        unsafe {
            let fmt = self.create_text_format(font_size)?;
            self.set_brush(Color::rgba8(20, 22, 28, 0.55));
            self.d2d_context
                .FillRoundedRectangle(&rr, &self.solid_brush);
            self.set_brush(Color::rgba8(255, 255, 255, 0.72));
            self.d2d_context
                .DrawRoundedRectangle(&rr, &self.solid_brush, 1.2, None);

            let display = if text.is_empty() {
                "|".to_owned()
            } else {
                format!("{text}|")
            };
            let wide: Vec<u16> = display.encode_utf16().collect();
            let rect = D2D_RECT_F {
                left: x,
                top: y,
                right: x + box_w + 400.0,
                bottom: y + box_h,
            };
            self.set_brush(color);
            self.d2d_context.DrawText(
                &wide,
                &fmt,
                &rect,
                &self.solid_brush,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }

    unsafe fn create_text_format(&self, font_size: f32) -> Result<IDWriteTextFormat, String> {
        if (font_size - 18.0).abs() < 0.5 {
            return Ok(self.font_text.clone());
        }
        // SAFETY: `self.dwrite_factory` is valid for the lifetime of `D2dRenderer`.
        unsafe {
            self.dwrite_factory
                .CreateTextFormat(
                    w!("Microsoft YaHei UI"),
                    None,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    font_size,
                    w!("zh-CN"),
                )
                .map_err(|e| format!("{e}"))
        }
    }
}

unsafe fn create_d3d_device() -> Result<ID3D11Device, String> {
    // SAFETY: Prefer primary adapter (index 0) so hybrid-GPU laptops don't wake a sleeping dGPU.
    unsafe {
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>()
            && let Ok(adapter) = factory.EnumAdapters1(0)
        {
            let mut adapter_dev: Option<ID3D11Device> = None;
            let res = D3D11CreateDevice(
                &adapter as &IDXGIAdapter1,
                D3D_DRIVER_TYPE_UNKNOWN,
                Default::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut adapter_dev),
                None,
                None,
            );
            if res.is_ok()
                && let Some(dev) = adapter_dev
            {
                return Ok(dev);
            }
        }

        let mut device: Option<ID3D11Device> = None;
        let res = D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            Default::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        );
        if res.is_ok()
            && let Some(dev) = device
        {
            return Ok(dev);
        }

        let mut warp_dev: Option<ID3D11Device> = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_WARP,
            Default::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut warp_dev),
            None,
            None,
        )
        .map_err(|err| format!("D3D11CreateDevice(WARP) failed: {err}"))?;
        warp_dev.ok_or_else(|| "D3D11CreateDevice returned null".to_owned())
    }
}

/// Fast pure-CPU 1/4-res downsample + 3-pass separable box blur (approximates Gaussian blur
/// without cold-compiling `CLSID_D2D1GaussianBlur` shaders).
fn build_blurred_bgra_quarter(src: &[u8], width: u32, height: u32) -> (Vec<u8>, u32, u32) {
    let w = width.max(1) as usize;
    let h = height.max(1) as usize;
    let bw = (w / 4).max(1);
    let bh = (h / 4).max(1);
    let len = bw * bh * 4;
    let mut buf_a = vec![255_u8; len];
    let mut buf_b = vec![255_u8; len];

    // 4x4 box downsample into `buf_a`.
    for by in 0..bh {
        let sy0 = (by * 4).min(h - 1);
        let sy1 = (sy0 + 4).min(h);
        let row_cnt = (sy1 - sy0) as u32;
        for bx in 0..bw {
            let sx0 = (bx * 4).min(w - 1);
            let sx1 = (sx0 + 4).min(w);
            let cnt = row_cnt * ((sx1 - sx0) as u32);
            let mut sb = 0_u32;
            let mut sg = 0_u32;
            let mut sr = 0_u32;
            for sy in sy0..sy1 {
                let row_off = sy * w;
                for sx in sx0..sx1 {
                    let idx = (row_off + sx) * 4;
                    if idx + 2 < src.len() {
                        sb += u32::from(src[idx]);
                        sg += u32::from(src[idx + 1]);
                        sr += u32::from(src[idx + 2]);
                    }
                }
            }
            let dst_idx = (by * bw + bx) * 4;
            buf_a[dst_idx] = (sb / cnt) as u8;
            buf_a[dst_idx + 1] = (sg / cnt) as u8;
            buf_a[dst_idx + 2] = (sr / cnt) as u8;
            buf_a[dst_idx + 3] = 255;
        }
    }

    // 3 passes of separable horizontal + vertical box blur (radius = 4 at 1/4 res).
    let radius = 4_isize;
    let win = (radius * 2 + 1) as u32;
    for _ in 0..3 {
        // Horizontal: buf_a -> buf_b
        for y in 0..bh {
            let row = y * bw;
            let mut sb = 0_u32;
            let mut sg = 0_u32;
            let mut sr = 0_u32;
            for k in -radius..=radius {
                let cx = k.clamp(0, bw as isize - 1) as usize;
                let idx = (row + cx) * 4;
                sb += u32::from(buf_a[idx]);
                sg += u32::from(buf_a[idx + 1]);
                sr += u32::from(buf_a[idx + 2]);
            }
            for x in 0..bw {
                let dst = (row + x) * 4;
                buf_b[dst] = (sb / win) as u8;
                buf_b[dst + 1] = (sg / win) as u8;
                buf_b[dst + 2] = (sr / win) as u8;
                buf_b[dst + 3] = 255;

                let rem_x = (x as isize - radius).clamp(0, bw as isize - 1) as usize;
                let add_x = (x as isize + radius + 1).clamp(0, bw as isize - 1) as usize;
                let r_idx = (row + rem_x) * 4;
                let a_idx = (row + add_x) * 4;
                sb = sb + u32::from(buf_a[a_idx]) - u32::from(buf_a[r_idx]);
                sg = sg + u32::from(buf_a[a_idx + 1]) - u32::from(buf_a[r_idx + 1]);
                sr = sr + u32::from(buf_a[a_idx + 2]) - u32::from(buf_a[r_idx + 2]);
            }
        }

        // Vertical: buf_b -> buf_a
        for x in 0..bw {
            let mut sb = 0_u32;
            let mut sg = 0_u32;
            let mut sr = 0_u32;
            for k in -radius..=radius {
                let cy = k.clamp(0, bh as isize - 1) as usize;
                let idx = (cy * bw + x) * 4;
                sb += u32::from(buf_b[idx]);
                sg += u32::from(buf_b[idx + 1]);
                sr += u32::from(buf_b[idx + 2]);
            }
            for y in 0..bh {
                let dst = (y * bw + x) * 4;
                buf_a[dst] = (sb / win) as u8;
                buf_a[dst + 1] = (sg / win) as u8;
                buf_a[dst + 2] = (sr / win) as u8;
                buf_a[dst + 3] = 255;

                let rem_y = (y as isize - radius).clamp(0, bh as isize - 1) as usize;
                let add_y = (y as isize + radius + 1).clamp(0, bh as isize - 1) as usize;
                let r_idx = (rem_y * bw + x) * 4;
                let a_idx = (add_y * bw + x) * 4;
                sb = sb + u32::from(buf_b[a_idx]) - u32::from(buf_b[r_idx]);
                sg = sg + u32::from(buf_b[a_idx + 1]) - u32::from(buf_b[r_idx + 1]);
                sr = sr + u32::from(buf_b[a_idx + 2]) - u32::from(buf_b[r_idx + 2]);
            }
        }
    }

    (buf_a, bw as u32, bh as u32)
}

unsafe fn readback_bitmap(
    ctx: &ID2D1DeviceContext,
    src: &ID2D1Bitmap1,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    // SAFETY: Copies GPU target bitmap to CPU-readable staging bitmap and unmaps after copying.
    unsafe {
        let cpu_props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        let cpu_bmp = ctx
            .CreateBitmap(D2D_SIZE_U { width, height }, None, 0, &cpu_props)
            .map_err(|err| format!("CreateBitmap(cpu readback) failed: {err}"))?;

        let pt = D2D_POINT_2U { x: 0, y: 0 };
        let rc = D2D_RECT_U {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        cpu_bmp
            .CopyFromBitmap(Some(&pt), src, Some(&rc))
            .map_err(|err| format!("CopyFromBitmap failed: {err}"))?;

        let mapped = cpu_bmp
            .Map(D2D1_MAP_OPTIONS_READ)
            .map_err(|err| format!("ID2D1Bitmap1::Map failed: {err}"))?;

        let row_bytes = (width as usize) * 4;
        let mut out = vec![0_u8; row_bytes * (height as usize)];
        for y in 0..(height as usize) {
            let src_row = mapped.bits.add(y * (mapped.pitch as usize));
            let dst_row = out.as_mut_ptr().add(y * row_bytes);
            ptr::copy_nonoverlapping(src_row, dst_row, row_bytes);
        }
        let _ = cpu_bmp.Unmap();
        Ok(out)
    }
}

impl Drop for D2dRenderer {
    fn drop(&mut self) {
        // SAFETY: Explicitly detaches render targets and flushes/trims D2D1, D3D11, and DXGI caches
        // before COM interfaces are released.
        unsafe {
            self.d2d_context.SetTarget(None);
            self.target_bmp = None;
            self.swap_chain = None;
            self.d2d_device.ClearResources(0);
            if let Ok(ctx) = self.d3d_device.GetImmediateContext() {
                ctx.ClearState();
                ctx.Flush();
            }
            if let Ok(dxgi3) = self.d3d_device.cast::<IDXGIDevice3>() {
                dxgi3.Trim();
            }
        }
    }
}
