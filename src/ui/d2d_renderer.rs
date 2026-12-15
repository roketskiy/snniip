//! Direct2D 1.1 + Direct3D 11 + DirectWrite GPU renderer for Mac-style micro-skeuomorphic UI.

use std::ptr;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::CLSID_D2D1GaussianBlur;
use windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2U;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_U;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U;
use windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_IGNORE;
use windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COMPOSITE_MODE_SOURCE_OVER;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_FILLED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_CLOSED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
use windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT;
use windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_OPTIONS_CANNOT_DRAW;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_OPTIONS_CPU_READ;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_OPTIONS_NONE;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_OPTIONS_TARGET;
use windows::Win32::Graphics::Direct2D::D2D1_BITMAP_PROPERTIES1;
use windows::Win32::Graphics::Direct2D::D2D1_CAP_STYLE_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_COMBINE_MODE_EXCLUDE;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::Direct2D::D2D1_EXTEND_MODE_CLAMP;
use windows::Win32::Graphics::Direct2D::D2D1_FACTORY_TYPE_SINGLE_THREADED;
use windows::Win32::Graphics::Direct2D::D2D1_GAMMA_2_2;
use windows::Win32::Graphics::Direct2D::D2D1_GAUSSIANBLUR_PROP_BORDER_MODE;
use windows::Win32::Graphics::Direct2D::D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION;
use windows::Win32::Graphics::Direct2D::D2D1_INTERPOLATION_MODE_LINEAR;
use windows::Win32::Graphics::Direct2D::D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR;
use windows::Win32::Graphics::Direct2D::D2D1_LAYER_PARAMETERS1;
use windows::Win32::Graphics::Direct2D::D2D1_LINE_JOIN_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_MAP_OPTIONS_READ;
use windows::Win32::Graphics::Direct2D::D2D1_PROPERTY_TYPE_FLOAT;
use windows::Win32::Graphics::Direct2D::D2D1_PROPERTY_TYPE_UINT32;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::Direct2D::D2D1_STROKE_STYLE_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_UNIT_MODE_PIXELS;
use windows::Win32::Graphics::Direct2D::D2D1CreateFactory;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::Graphics::Direct2D::ID2D1Device;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;
use windows::Win32::Graphics::Direct2D::ID2D1Effect;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1Factory1;
use windows::Win32::Graphics::Direct2D::ID2D1Geometry;
use windows::Win32::Graphics::Direct2D::ID2D1LinearGradientBrush;
use windows::Win32::Graphics::Direct2D::ID2D1RenderTarget;
use windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush;
use windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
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
use windows::Win32::Graphics::Dxgi::DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
use windows::Win32::Graphics::Dxgi::DXGI_USAGE_RENDER_TARGET_OUTPUT;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Dxgi::IDXGIFactory2;
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows::Win32::Graphics::Dxgi::IDXGISwapChain1;
use windows::core::Interface;
use windows::core::w;
use windows_numerics::Matrix3x2;
use windows_numerics::Vector2;

use super::annotation::Annotation;
use super::annotation::AnnotationStore;
use super::annotation::StrokeWeight;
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

/// Data required to render one overlay frame.
pub struct OverlayRenderState<'a> {
    pub theme: MacTheme,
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

/// Owns D3D11 + Direct2D 1.1 + DirectWrite resources for the active capture session.
///
/// Dropped immediately when the capture overlay closes so background idle memory stays near zero.
pub struct D2dRenderer {
    _d3d_device: ID3D11Device,
    d2d_factory: ID2D1Factory1,
    d2d_context: ID2D1DeviceContext,
    swap_chain: Option<IDXGISwapChain1>,
    target_bmp: Option<ID2D1Bitmap1>,
    desktop_bmp: ID2D1Bitmap1,
    blurred_bmp: ID2D1Bitmap1,
    dwrite_factory: IDWriteFactory,
    font_badge: IDWriteTextFormat,
    font_step: IDWriteTextFormat,
    font_text: IDWriteTextFormat,
    stroke_round: ID2D1StrokeStyle,
    width: u32,
    height: u32,
}

impl D2dRenderer {
    /// Creates an on-screen SwapChain-backed renderer for `hwnd` and pre-blurs `frame`.
    pub fn new_for_hwnd(hwnd: HWND, frame: &CapturedFrame) -> Result<Self, String> {
        Self::create_internal(Some(hwnd), frame)
    }

    /// Creates a headless offscreen renderer (used for deterministic E2E verification).
    pub fn new_headless(frame: &CapturedFrame) -> Result<Self, String> {
        Self::create_internal(None, frame)
    }

    fn create_internal(hwnd: Option<HWND>, frame: &CapturedFrame) -> Result<Self, String> {
        let width = frame.bounds.width.max(1) as u32;
        let height = frame.bounds.height.max(1) as u32;

        // SAFETY: Initializes D3D11, DXGI, Direct2D 1.1, DirectWrite, and optional HWND Flip SwapChain.
        unsafe {
            let d3d_device = create_d3d_device()?;
            let dxgi_device: IDXGIDevice = d3d_device
                .cast()
                .map_err(|err| format!("IDXGIDevice cast failed: {err}"))?;

            let d2d_factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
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

            let (swap_chain, target_bmp) = if let Some(target_hwnd) = hwnd {
                let dxgi_factory: IDXGIFactory2 = CreateDXGIFactory1()
                    .map_err(|err| format!("CreateDXGIFactory1 failed: {err}"))?;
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
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                    Flags: 0,
                };
                let sc = dxgi_factory
                    .CreateSwapChainForHwnd(&d3d_device, target_hwnd, &sc_desc, None, None)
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
                let target = d2d_context
                    .CreateBitmapFromDxgiSurface(&back_buffer, Some(&target_props))
                    .map_err(|err| format!("CreateBitmapFromDxgiSurface failed: {err}"))?;
                d2d_context.SetTarget(&target);
                (Some(sc), Some(target))
            } else {
                (None, None)
            };

            let desktop_props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
                ..Default::default()
            };
            let desktop_bmp = d2d_context
                .CreateBitmap(
                    D2D_SIZE_U { width, height },
                    Some(frame.bgra.as_ptr().cast()),
                    width * 4,
                    &desktop_props,
                )
                .map_err(|err| format!("CreateBitmap(desktop) failed: {err}"))?;

            let blurred_bmp = build_blurred_desktop(&d2d_context, &desktop_bmp, width, height)?;

            if let Some(ref target) = target_bmp {
                d2d_context.SetTarget(target);
            }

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
                _d3d_device: d3d_device,
                d2d_factory,
                d2d_context,
                swap_chain,
                target_bmp,
                desktop_bmp,
                blurred_bmp,
                dwrite_factory,
                font_badge,
                font_step,
                font_text,
                stroke_round,
                width,
                height,
            })
        }
    }

    /// Renders a full interactive overlay frame and presents the DXGI SwapChain.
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

        // SAFETY: `d2d_context` is bound to `target` and SwapChain `Present` runs on the owning UI thread.
        unsafe {
            self.d2d_context.SetTarget(target);
            self.d2d_context.BeginDraw();
            self.draw_overlay_scene(frame, state)?;
            self.d2d_context
                .EndDraw(None, None)
                .map_err(|err| format!("EndDraw failed: {err}"))?;
            let _ = sc.Present(1, DXGI_PRESENT(0));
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

            let has_sel = state.sel_w >= 2.0 && state.sel_h >= 2.0;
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

            // Dimmed scrim outside the selection (adapts seamlessly to window corner radius).
            let scrim_brush = self
                .d2d_context
                .CreateSolidColorBrush(
                    &state
                        .theme
                        .scrim
                        .with_alpha(state.theme.scrim.a * state.scrim_alpha),
                    None,
                )
                .map_err(|err| format!("CreateSolidColorBrush(scrim) failed: {err}"))?;

            if has_sel {
                let full_geo = self
                    .d2d_factory
                    .CreateRectangleGeometry(&full_rect)
                    .map_err(|err| format!("CreateRectangleGeometry failed: {err}"))?;
                let sel_geo = self
                    .d2d_factory
                    .CreateRoundedRectangleGeometry(&sel_rr)
                    .map_err(|err| format!("CreateRoundedRectangleGeometry failed: {err}"))?;
                let path_geo = self
                    .d2d_factory
                    .CreatePathGeometry()
                    .map_err(|err| format!("CreatePathGeometry failed: {err}"))?;
                let sink = path_geo
                    .Open()
                    .map_err(|err| format!("PathGeometry Open failed: {err}"))?;
                full_geo
                    .CombineWithGeometry(&sel_geo, D2D1_COMBINE_MODE_EXCLUDE, None, 0.25, &sink)
                    .map_err(|err| format!("CombineWithGeometry failed: {err}"))?;
                sink.Close()
                    .map_err(|err| format!("GeometrySink Close failed: {err}"))?;
                self.d2d_context.FillGeometry(&path_geo, &scrim_brush, None);
            } else {
                self.d2d_context.FillRectangle(&full_rect, &scrim_brush);
            }

            if has_sel {
                // Clip annotations cleanly to the rounded selection region.
                let sel_geo = self
                    .d2d_factory
                    .CreateRoundedRectangleGeometry(&sel_rr)
                    .map_err(|err| format!("CreateRoundedRectangleGeometry(clip) failed: {err}"))?;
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
                    self.draw_live_text_box(
                        tx,
                        ty,
                        text,
                        state.annotations.current_color(),
                        state.scale,
                    )?;
                }
                self.d2d_context.PopLayer();
                core::mem::ManuallyDrop::into_inner(clip_layer.geometricMask);

                // Crisp selection ring + subtle inner contrast outline.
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
                let sel_brush = self
                    .d2d_context
                    .CreateSolidColorBrush(&state.theme.selection_border.to_d2d(), None)
                    .map_err(|err| format!("CreateSolidColorBrush(sel) failed: {err}"))?;
                self.d2d_context
                    .DrawRoundedRectangle(&outer_ring, &sel_brush, 2.0, None);

                if state.show_handles {
                    self.draw_selection_handles(state)?;
                }

                self.draw_dimension_badge(state)?;
            }

            if state.show_toolbar
                && state.toolbar_alpha > 0.02
                && let Some(layout) = state.toolbar_layout
            {
                self.draw_toolbar(state, layout)?;
            }

            if state.show_loupe {
                self.draw_loupe(frame, state)?;
            }
        }
        Ok(())
    }

    unsafe fn draw_selection_handles(&self, state: &OverlayRenderState<'_>) -> Result<(), String> {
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
            let shadow = self
                .d2d_context
                .CreateSolidColorBrush(&state.theme.shadow_contact.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let fill = self
                .d2d_context
                .CreateSolidColorBrush(&state.theme.handle_fill.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let stroke = self
                .d2d_context
                .CreateSolidColorBrush(&state.theme.handle_stroke.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;

            for (cx, cy) in pts {
                let sh_e = D2D1_ELLIPSE {
                    point: Vector2 {
                        X: cx,
                        Y: cy + 1.2 * s,
                    },
                    radiusX: r + 0.8 * s,
                    radiusY: r + 0.8 * s,
                };
                self.d2d_context.FillEllipse(&sh_e, &shadow);

                let e = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: r,
                    radiusY: r,
                };
                self.d2d_context.FillEllipse(&e, &fill);
                self.d2d_context.DrawEllipse(&e, &stroke, 1.6 * s, None);
            }
        }
        Ok(())
    }

    unsafe fn draw_dimension_badge(&self, state: &OverlayRenderState<'_>) -> Result<(), String> {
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
        let bx = state
            .sel_x
            .clamp(margin, (self.width as f32 - badge_w - margin).max(margin));
        let by = if state.sel_y - badge_h - 8.0 * s >= margin {
            state.sel_y - badge_h - 8.0 * s
        } else {
            (state.sel_y + 8.0 * s).min(self.height as f32 - badge_h - margin)
        };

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
            let bg = self
                .d2d_context
                .CreateSolidColorBrush(&state.theme.badge_bg.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let border = self
                .d2d_context
                .CreateSolidColorBrush(&state.theme.badge_border.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let fg = self
                .d2d_context
                .CreateSolidColorBrush(&state.theme.badge_text.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;

            self.d2d_context.FillRoundedRectangle(&rr, &bg);
            self.d2d_context
                .DrawRoundedRectangle(&rr, &border, 1.0, None);

            let wide: Vec<u16> = text.encode_utf16().collect();
            self.d2d_context.DrawText(
                &wide,
                &self.font_badge,
                &rr.rect,
                &fg,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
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
    ) -> Result<(), String> {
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

        // SAFETY: Draws dual-layer soft shadows, blurred backdrop clipped to `rr`, top sheen, and 1px border.
        unsafe {
            // Ambient + contact drop shadows.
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
            let ambient_br = self
                .d2d_context
                .CreateSolidColorBrush(
                    &theme
                        .shadow_ambient
                        .with_alpha(theme.shadow_ambient.a * alpha),
                    None,
                )
                .map_err(|e| format!("{e}"))?;
            self.d2d_context
                .FillRoundedRectangle(&ambient_rr, &ambient_br);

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
            let contact_br = self
                .d2d_context
                .CreateSolidColorBrush(
                    &theme
                        .shadow_contact
                        .with_alpha(theme.shadow_contact.a * alpha),
                    None,
                )
                .map_err(|e| format!("{e}"))?;
            self.d2d_context
                .FillRoundedRectangle(&contact_rr, &contact_br);

            // Clipped frosted backdrop from pre-blurred desktop bitmap.
            let geo = self
                .d2d_factory
                .CreateRoundedRectangleGeometry(&rr)
                .map_err(|e| format!("{e}"))?;
            let layer = D2D1_LAYER_PARAMETERS1 {
                contentBounds: rect,
                geometricMask: core::mem::ManuallyDrop::new(Some(
                    geo.cast::<ID2D1Geometry>().map_err(|e| format!("{e}"))?,
                )),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: alpha,
                ..Default::default()
            };
            self.d2d_context.PushLayer(&layer, None);
            self.d2d_context.DrawBitmap(
                &self.blurred_bmp,
                Some(&rect),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                Some(&rect),
                None,
            );
            let tint_br = self
                .d2d_context
                .CreateSolidColorBrush(&theme.glass_tint.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            self.d2d_context.FillRectangle(&rect, &tint_br);

            // Micro-skeuomorphic vertical sheen gradient.
            let sheen_brush = self.create_vertical_gradient(
                y,
                y + h,
                theme.glass_top_sheen,
                theme.glass_bottom_tint,
            )?;
            self.d2d_context.FillRectangle(&rect, &sheen_brush);
            self.d2d_context.PopLayer();
            core::mem::ManuallyDrop::into_inner(layer.geometricMask);

            // Top 1px inner specular highlight + outer hairline border.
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
            let hi_br = self
                .d2d_context
                .CreateSolidColorBrush(
                    &theme
                        .glass_inner_highlight
                        .with_alpha(theme.glass_inner_highlight.a * alpha),
                    None,
                )
                .map_err(|e| format!("{e}"))?;
            self.d2d_context
                .DrawRoundedRectangle(&inner_rr, &hi_br, 1.0, None);

            let border_br = self
                .d2d_context
                .CreateSolidColorBrush(
                    &theme.glass_border.with_alpha(theme.glass_border.a * alpha),
                    None,
                )
                .map_err(|e| format!("{e}"))?;
            self.d2d_context
                .DrawRoundedRectangle(&rr, &border_br, 1.0, None);
        }
        Ok(())
    }

    unsafe fn draw_toolbar(
        &self,
        state: &OverlayRenderState<'_>,
        layout: &ToolbarLayout,
    ) -> Result<(), String> {
        let s = state.scale.max(1.0);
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
            )?;

            let divider_br = self
                .d2d_context
                .CreateSolidColorBrush(
                    &state
                        .theme
                        .divider
                        .with_alpha(state.theme.divider.a * alpha),
                    None,
                )
                .map_err(|e| format!("{e}"))?;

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
                    radiusX: 8.5 * s,
                    radiusY: 8.5 * s,
                };

                let mut icon_color = state.theme.icon_primary;
                if (btn.id == ToolbarButtonId::Undo && !state.annotations.can_undo())
                    || (btn.id == ToolbarButtonId::Redo && !state.annotations.can_redo())
                {
                    icon_color = state.theme.icon_muted;
                }

                if btn.id == ToolbarButtonId::CopyConfirm {
                    let top = if is_hovered {
                        Color::rgba8(70, 218, 108, alpha)
                    } else {
                        Color::rgba8(
                            (state.theme.confirm_top.r * 255.0) as u8,
                            (state.theme.confirm_top.g * 255.0) as u8,
                            (state.theme.confirm_top.b * 255.0) as u8,
                            alpha,
                        )
                    };
                    let bot = Color::rgba8(
                        (state.theme.confirm_bottom.r * 255.0) as u8,
                        (state.theme.confirm_bottom.g * 255.0) as u8,
                        (state.theme.confirm_bottom.b * 255.0) as u8,
                        alpha,
                    );
                    let grad = self.create_vertical_gradient(
                        btn_rr.rect.top,
                        btn_rr.rect.bottom,
                        top,
                        bot,
                    )?;
                    self.d2d_context.FillRoundedRectangle(&btn_rr, &grad);
                    icon_color = Color::rgba8(255, 255, 255, alpha);
                } else if is_tool_active {
                    let grad = self.create_vertical_gradient(
                        btn_rr.rect.top,
                        btn_rr.rect.bottom,
                        Color::rgba8(
                            (state.theme.btn_active_top.r * 255.0) as u8,
                            (state.theme.btn_active_top.g * 255.0) as u8,
                            (state.theme.btn_active_top.b * 255.0) as u8,
                            alpha,
                        ),
                        Color::rgba8(
                            (state.theme.btn_active_bottom.r * 255.0) as u8,
                            (state.theme.btn_active_bottom.g * 255.0) as u8,
                            (state.theme.btn_active_bottom.b * 255.0) as u8,
                            alpha,
                        ),
                    )?;
                    self.d2d_context.FillRoundedRectangle(&btn_rr, &grad);
                    icon_color = Color::rgba8(255, 255, 255, alpha);
                } else if is_hovered {
                    let grad = self.create_vertical_gradient(
                        btn_rr.rect.top,
                        btn_rr.rect.bottom,
                        state.theme.btn_hover_top,
                        state.theme.btn_hover_bottom,
                    )?;
                    self.d2d_context.FillRoundedRectangle(&btn_rr, &grad);
                }

                let icon_br = self
                    .d2d_context
                    .CreateSolidColorBrush(&icon_color.with_alpha(icon_color.a * alpha), None)
                    .map_err(|e| format!("{e}"))?;
                self.draw_toolbar_icon(
                    btn.id,
                    btn.x + btn.w * 0.5,
                    by + btn.h * 0.5 + press_offset,
                    8.0 * s,
                    &icon_br,
                    s,
                );

                if btn.is_divider_after {
                    let dx = btn.x + btn.w + 6.0 * s;
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: dx,
                            Y: by + 6.0 * s,
                        },
                        Vector2 {
                            X: dx,
                            Y: by + btn.h - 6.0 * s,
                        },
                        &divider_br,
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
                )?;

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
                        let grad = self.create_vertical_gradient(
                            wrr.rect.top,
                            wrr.rect.bottom,
                            state.theme.btn_active_top,
                            state.theme.btn_active_bottom,
                        )?;
                        self.d2d_context.FillRoundedRectangle(&wrr, &grad);
                    } else if is_hovered {
                        let grad = self.create_vertical_gradient(
                            wrr.rect.top,
                            wrr.rect.bottom,
                            state.theme.btn_hover_top,
                            state.theme.btn_hover_bottom,
                        )?;
                        self.d2d_context.FillRoundedRectangle(&wrr, &grad);
                    }

                    let dot_r = match weight {
                        StrokeWeight::Thin => 2.2 * s,
                        StrokeWeight::Medium => 3.6 * s,
                        StrokeWeight::Thick => 5.2 * s,
                    };
                    let dot_color = if is_active {
                        Color::rgba8(255, 255, 255, alpha)
                    } else {
                        state.theme.icon_primary
                    };
                    let dot_br = self
                        .d2d_context
                        .CreateSolidColorBrush(&dot_color.with_alpha(dot_color.a * alpha), None)
                        .map_err(|e| format!("{e}"))?;
                    let dot = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: wx + ww * 0.5,
                            Y: wy + dy + wh * 0.5,
                        },
                        radiusX: dot_r,
                        radiusY: dot_r,
                    };
                    self.d2d_context.FillEllipse(&dot, &dot_br);
                }

                let div_x = prop.x + 98.0 * s;
                self.d2d_context.DrawLine(
                    Vector2 {
                        X: div_x,
                        Y: prop.y + dy + 8.0 * s,
                    },
                    Vector2 {
                        X: div_x,
                        Y: prop.y + dy + prop.h - 8.0 * s,
                    },
                    &divider_br,
                    1.0,
                    None,
                );

                let ring_br = self
                    .d2d_context
                    .CreateSolidColorBrush(&state.theme.handle_fill.with_alpha(alpha), None)
                    .map_err(|e| format!("{e}"))?;
                for &(idx, cx, cy, r) in &prop.swatches {
                    let c = ANNOTATION_PALETTE[idx];
                    let sw_br = self
                        .d2d_context
                        .CreateSolidColorBrush(&c.with_alpha(alpha), None)
                        .map_err(|e| format!("{e}"))?;
                    let e = D2D1_ELLIPSE {
                        point: Vector2 { X: cx, Y: cy + dy },
                        radiusX: r,
                        radiusY: r,
                    };
                    self.d2d_context.FillEllipse(&e, &sw_br);
                    if idx == state.annotations.color_index {
                        let ring = D2D1_ELLIPSE {
                            point: Vector2 { X: cx, Y: cy + dy },
                            radiusX: r + 2.5 * s,
                            radiusY: r + 2.5 * s,
                        };
                        self.d2d_context.DrawEllipse(&ring, &ring_br, 1.8 * s, None);
                    }
                }
            }
        }
        Ok(())
    }

    unsafe fn draw_toolbar_icon(
        &self,
        id: ToolbarButtonId,
        cx: f32,
        cy: f32,
        r: f32,
        brush: &ID2D1SolidColorBrush,
        scale: f32,
    ) {
        let lw = 1.8 * scale;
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
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.68,
                            Y: cy + r * 0.05,
                        },
                        Vector2 {
                            X: cx - r * 0.15,
                            Y: cy + r * 0.58,
                        },
                        brush,
                        lw * 1.2,
                        &self.stroke_round,
                    );
                    self.d2d_context.DrawLine(
                        Vector2 {
                            X: cx - r * 0.15,
                            Y: cy + r * 0.58,
                        },
                        Vector2 {
                            X: cx + r * 0.72,
                            Y: cy - r * 0.5,
                        },
                        brush,
                        lw * 1.2,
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
        let s = state.scale.max(1.0);
        let loupe = LoupeLayout::compute(
            state.cursor_local_x,
            state.cursor_local_y,
            self.width as f32,
            self.height as f32,
            s,
        );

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
            )?;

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

            let grid_rr = D2D1_ROUNDED_RECT {
                rect: dst_rect,
                radiusX: 7.0 * s,
                radiusY: 7.0 * s,
            };
            let clip_geo = self
                .d2d_factory
                .CreateRoundedRectangleGeometry(&grid_rr)
                .map_err(|e| format!("{e}"))?;
            let layer = D2D1_LAYER_PARAMETERS1 {
                contentBounds: dst_rect,
                geometricMask: core::mem::ManuallyDrop::new(Some(
                    clip_geo
                        .cast::<ID2D1Geometry>()
                        .map_err(|e| format!("{e}"))?,
                )),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: 1.0,
                ..Default::default()
            };
            self.d2d_context.PushLayer(&layer, None);
            self.d2d_context.DrawBitmap(
                &self.desktop_bmp,
                Some(&dst_rect),
                1.0,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                Some(&src_rect),
                None,
            );

            // Subtle pixel grid + highlighted center pixel.
            let grid_br = self
                .d2d_context
                .CreateSolidColorBrush(&Color::rgba8(255, 255, 255, 0.16).to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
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
                    &grid_br,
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
                    &grid_br,
                    1.0,
                    None,
                );
            }
            self.d2d_context.PopLayer();
            core::mem::ManuallyDrop::into_inner(layer.geometricMask);

            let center_rect = D2D_RECT_F {
                left: loupe.grid_x + 5.0 * loupe.cell_size,
                top: loupe.grid_y + 5.0 * loupe.cell_size,
                right: loupe.grid_x + 6.0 * loupe.cell_size,
                bottom: loupe.grid_y + 6.0 * loupe.cell_size,
            };
            let accent_br = self
                .d2d_context
                .CreateSolidColorBrush(&state.theme.accent.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            self.d2d_context
                .DrawRectangle(&center_rect, &accent_br, 1.5, None);

            let px = frame.sample_bgra(frame.bounds.x + cx_px, frame.bounds.y + cy_px);
            let hex = format_hex_bgra(px);
            let info_text = format!("{hex}  ({cx_px}, {cy_px})");
            let wide: Vec<u16> = info_text.encode_utf16().collect();
            let fg = self
                .d2d_context
                .CreateSolidColorBrush(&state.theme.icon_primary.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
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
                &fg,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }

    unsafe fn draw_annotation(
        &self,
        frame: &CapturedFrame,
        item: &Annotation,
    ) -> Result<(), String> {
        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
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
                    let br = self
                        .d2d_context
                        .CreateSolidColorBrush(&color.to_d2d(), None)
                        .map_err(|e| format!("{e}"))?;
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
                    self.d2d_context
                        .DrawRoundedRectangle(&rr, &br, *stroke_width, None);
                }
                Annotation::Ellipse {
                    x0,
                    y0,
                    x1,
                    y1,
                    color,
                    stroke_width,
                } => {
                    let br = self
                        .d2d_context
                        .CreateSolidColorBrush(&color.to_d2d(), None)
                        .map_err(|e| format!("{e}"))?;
                    let e = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: (x0 + x1) * 0.5,
                            Y: (y0 + y1) * 0.5,
                        },
                        radiusX: (x1 - x0).abs() * 0.5,
                        radiusY: (y1 - y0).abs() * 0.5,
                    };
                    self.d2d_context.DrawEllipse(&e, &br, *stroke_width, None);
                }
                Annotation::Arrow {
                    x0,
                    y0,
                    x1,
                    y1,
                    color,
                    stroke_width,
                } => {
                    let br = self
                        .d2d_context
                        .CreateSolidColorBrush(&color.to_d2d(), None)
                        .map_err(|e| format!("{e}"))?;
                    let dx = x1 - x0;
                    let dy = y1 - y0;
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    let ux = dx / len;
                    let uy = dy / len;
                    let px = -uy;
                    let py = ux;

                    let head_len = (stroke_width * 4.2).clamp(14.0, len * 0.45);
                    let head_half_w = head_len * 0.48;
                    let shaft_end_x = x1 - ux * head_len * 0.72;
                    let shaft_end_y = y1 - uy * head_len * 0.72;

                    self.d2d_context.DrawLine(
                        Vector2 { X: *x0, Y: *y0 },
                        Vector2 {
                            X: shaft_end_x,
                            Y: shaft_end_y,
                        },
                        &br,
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
                    self.d2d_context.FillGeometry(&path, &br, None);
                }
                Annotation::Pen {
                    points,
                    color,
                    stroke_width,
                } => {
                    if points.len() >= 2 {
                        let br = self
                            .d2d_context
                            .CreateSolidColorBrush(&color.to_d2d(), None)
                            .map_err(|e| format!("{e}"))?;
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
                                &br,
                                *stroke_width,
                                &self.stroke_round,
                            );
                        }
                    }
                }
                Annotation::Mosaic {
                    x0,
                    y0,
                    x1,
                    y1,
                    block_size,
                } => {
                    let left = x0.min(*x1).max(0.0);
                    let top = y0.min(*y1).max(0.0);
                    let right = x0.max(*x1).min(self.width as f32);
                    let bottom = y0.max(*y1).min(self.height as f32);
                    let step = block_size.max(8.0);
                    let mut py = top;
                    while py < bottom {
                        let cell_b = (py + step).min(bottom);
                        let mut px = left;
                        while px < right {
                            let cell_r = (px + step).min(right);
                            let sx = frame.bounds.x + ((px + cell_r) * 0.5) as i32;
                            let sy = frame.bounds.y + ((py + cell_b) * 0.5) as i32;
                            let bgra = frame.sample_bgra(sx, sy);
                            let br = self
                                .d2d_context
                                .CreateSolidColorBrush(
                                    &Color::rgba8(bgra[2], bgra[1], bgra[0], 1.0).to_d2d(),
                                    None,
                                )
                                .map_err(|e| format!("{e}"))?;
                            let cell_rect = D2D_RECT_F {
                                left: px,
                                top: py,
                                right: cell_r,
                                bottom: cell_b,
                            };
                            self.d2d_context.FillRectangle(&cell_rect, &br);
                            px += step;
                        }
                        py += step;
                    }
                }
                Annotation::Step {
                    x,
                    y,
                    index,
                    color,
                    radius,
                } => {
                    let fill = self
                        .d2d_context
                        .CreateSolidColorBrush(&color.to_d2d(), None)
                        .map_err(|e| format!("{e}"))?;
                    let border = self
                        .d2d_context
                        .CreateSolidColorBrush(&Color::rgba8(255, 255, 255, 0.96).to_d2d(), None)
                        .map_err(|e| format!("{e}"))?;
                    let e = D2D1_ELLIPSE {
                        point: Vector2 { X: *x, Y: *y },
                        radiusX: *radius,
                        radiusY: *radius,
                    };
                    self.d2d_context.FillEllipse(&e, &fill);
                    self.d2d_context.DrawEllipse(&e, &border, 1.8, None);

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
                        &border,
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
                    let br = self
                        .d2d_context
                        .CreateSolidColorBrush(&color.to_d2d(), None)
                        .map_err(|e| format!("{e}"))?;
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
                        &br,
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
        scale: f32,
    ) -> Result<(), String> {
        let s = scale.max(1.0);
        let box_w = ((text.chars().count().max(4) as f32) * 14.0 + 28.0) * s;
        let box_h = 34.0 * s;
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
            let bg = self
                .d2d_context
                .CreateSolidColorBrush(&Color::rgba8(20, 22, 28, 0.55).to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let border = self
                .d2d_context
                .CreateSolidColorBrush(&Color::rgba8(255, 255, 255, 0.72).to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let fg = self
                .d2d_context
                .CreateSolidColorBrush(&color.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            self.d2d_context.FillRoundedRectangle(&rr, &bg);
            self.d2d_context
                .DrawRoundedRectangle(&rr, &border, 1.2, None);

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
            self.d2d_context.DrawText(
                &wide,
                &self.font_text,
                &rect,
                &fg,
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

    unsafe fn create_vertical_gradient(
        &self,
        y0: f32,
        y1: f32,
        top: Color,
        bottom: Color,
    ) -> Result<ID2D1LinearGradientBrush, String> {
        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: top.to_d2d(),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: bottom.to_d2d(),
            },
        ];
        // SAFETY: `stops` is a 2-element stack array valid for `CreateGradientStopCollection`.
        unsafe {
            let stop_coll = ID2D1RenderTarget::CreateGradientStopCollection(
                &self.d2d_context,
                &stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )
            .map_err(|e| format!("{e}"))?;
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: Vector2 { X: 0.0, Y: y0 },
                endPoint: Vector2 { X: 0.0, Y: y1 },
            };
            self.d2d_context
                .CreateLinearGradientBrush(&props, None, &stop_coll)
                .map_err(|e| format!("{e}"))
        }
    }
}

unsafe fn create_d3d_device() -> Result<ID3D11Device, String> {
    let mut device: Option<ID3D11Device> = None;
    // SAFETY: Attempts hardware D3D11 device creation with BGRA support, falling back to WARP.
    let res = unsafe {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            Default::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
    };
    if res.is_ok()
        && let Some(dev) = device
    {
        return Ok(dev);
    }

    let mut warp_dev: Option<ID3D11Device> = None;
    // SAFETY: Fallback WARP software rasterizer with BGRA support.
    unsafe {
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
    }
    warp_dev.ok_or_else(|| "D3D11CreateDevice returned null".to_owned())
}

unsafe fn build_blurred_desktop(
    ctx: &ID2D1DeviceContext,
    desktop_bmp: &ID2D1Bitmap1,
    width: u32,
    height: u32,
) -> Result<ID2D1Bitmap1, String> {
    // SAFETY: Creates a target bitmap and renders `CLSID_D2D1GaussianBlur` into it once at capture start.
    unsafe {
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
            ..Default::default()
        };
        let blurred = ctx
            .CreateBitmap(D2D_SIZE_U { width, height }, None, 0, &props)
            .map_err(|err| format!("CreateBitmap(blurred) failed: {err}"))?;

        let blur: ID2D1Effect = ctx
            .CreateEffect(&CLSID_D2D1GaussianBlur)
            .map_err(|err| format!("CreateEffect(GaussianBlur) failed: {err}"))?;
        blur.SetInput(0, desktop_bmp, false);

        let std_dev: f32 = 14.0;
        let std_bytes =
            std::slice::from_raw_parts((&raw const std_dev).cast::<u8>(), size_of::<f32>());
        blur.SetValue(
            D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32,
            D2D1_PROPERTY_TYPE_FLOAT,
            std_bytes,
        )
        .map_err(|err| format!("SetValue(StandardDeviation) failed: {err}"))?;

        // `D2D1_BORDER_MODE_HARD` = 1u32 prevents transparent vignette at screen edges.
        let border_hard: u32 = 1;
        let border_bytes =
            std::slice::from_raw_parts((&raw const border_hard).cast::<u8>(), size_of::<u32>());
        blur.SetValue(
            D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32,
            D2D1_PROPERTY_TYPE_UINT32,
            border_bytes,
        )
        .map_err(|err| format!("SetValue(BorderMode) failed: {err}"))?;

        let out_img = blur
            .GetOutput()
            .map_err(|err| format!("GaussianBlur GetOutput failed: {err}"))?;

        ctx.SetTarget(&blurred);
        ctx.BeginDraw();
        ctx.DrawImage(
            &out_img,
            None,
            None,
            D2D1_INTERPOLATION_MODE_LINEAR,
            D2D1_COMPOSITE_MODE_SOURCE_OVER,
        );
        ctx.EndDraw(None, None)
            .map_err(|err| format!("EndDraw(blurred) failed: {err}"))?;

        Ok(blurred)
    }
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
