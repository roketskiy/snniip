//! Mac-style micro-skeuomorphic Settings window rendered with Direct2D + Win11 rounded corners.

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_FILLED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_HOLLOW;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_CLOSED;
use windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN;
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
use windows::Win32::Graphics::Direct2D::D2D1_CAP_STYLE_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::Direct2D::D2D1_EXTEND_MODE_CLAMP;
use windows::Win32::Graphics::Direct2D::D2D1_FACTORY_TYPE_SINGLE_THREADED;
use windows::Win32::Graphics::Direct2D::D2D1_GAMMA_2_2;
use windows::Win32::Graphics::Direct2D::D2D1_HWND_RENDER_TARGET_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_LINE_JOIN_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_RENDER_TARGET_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::Direct2D::D2D1_STROKE_STYLE_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1CreateFactory;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1HwndRenderTarget;
use windows::Win32::Graphics::Direct2D::ID2D1LinearGradientBrush;
use windows::Win32::Graphics::Direct2D::ID2D1RenderTarget;
use windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush;
use windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle;
use windows::Win32::Graphics::DirectWrite::DWRITE_FACTORY_TYPE_SHARED;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_MEDIUM;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_SEMI_BOLD;
use windows::Win32::Graphics::DirectWrite::DWRITE_PARAGRAPH_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING;
use windows::Win32::Graphics::DirectWrite::DWRITE_WORD_WRAPPING_NO_WRAP;
use windows::Win32::Graphics::DirectWrite::DWriteCreateFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteTextFormat;
use windows::Win32::Graphics::Dwm::DWMWA_WINDOW_CORNER_PREFERENCE;
use windows::Win32::Graphics::Dwm::DWMWCP_ROUND;
use windows::Win32::Graphics::Dwm::DwmExtendFrameIntoClientArea;
use windows::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows::Win32::Graphics::Gdi::ValidateRect;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Input::KeyboardAndMouse::TME_LEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT;
use windows::Win32::UI::Input::KeyboardAndMouse::TrackMouseEvent;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_CONTROL;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_LWIN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RETURN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RWIN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SHIFT;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
use windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::HTCAPTION;
use windows::Win32::UI::WindowsAndMessaging::IDC_ARROW;
use windows::Win32::UI::WindowsAndMessaging::IDC_HAND;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;
use windows::Win32::UI::WindowsAndMessaging::LoadCursorW;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::Win32::UI::WindowsAndMessaging::RegisterClassExW;
use windows::Win32::UI::WindowsAndMessaging::SPI_GETWORKAREA;
use windows::Win32::UI::WindowsAndMessaging::SW_MINIMIZE;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;
use windows::Win32::UI::WindowsAndMessaging::SWP_NOZORDER;
use windows::Win32::UI::WindowsAndMessaging::SendMessageW;
use windows::Win32::UI::WindowsAndMessaging::SetCursor;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::SetTimer;
use windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::SetWindowPos;
use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
use windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;
use windows::Win32::UI::WindowsAndMessaging::WM_ERASEBKGND;
use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCCREATE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;
use windows::Win32::UI::WindowsAndMessaging::WM_NCLBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_PAINT;
use windows::Win32::UI::WindowsAndMessaging::WM_SYSKEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_TIMER;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW;
use windows::Win32::UI::WindowsAndMessaging::WS_MINIMIZEBOX;
use windows::Win32::UI::WindowsAndMessaging::WS_POPUP;
use windows::Win32::UI::WindowsAndMessaging::WS_SYSMENU;
use windows::core::HSTRING;
use windows::core::PCWSTR;
use windows::core::w;
use windows_numerics::Vector2;

use super::spring::QpcClock;
use super::spring::SpringValue;
use crate::config::AppConfig;
use crate::config::HotkeySpec;
use crate::config::ThemeMode;
use crate::config::hotkey::MOD_MASK_ALT;
use crate::config::hotkey::MOD_MASK_CTRL;
use crate::config::hotkey::MOD_MASK_SHIFT;
use crate::config::hotkey::MOD_MASK_WIN;
use crate::config::hotkey::is_modifier_vk;
use crate::win32::dpi::window_dpi_scale;
use crate::win32::pick_folder;

/// Posted to `app_hwnd` when the user clicks "保存并应用" (`lparam = Box::into_raw(Box<AppConfig>)`).
pub const WM_SETTINGS_SAVED: u32 = WM_APP + 22;

/// Posted to `app_hwnd` when the Settings window closes.
pub const WM_SETTINGS_CLOSED: u32 = WM_APP + 23;

const ANIM_TIMER_ID: usize = 1;
const LOGICAL_W: f32 = 580.0;
const LOGICAL_H: f32 = 564.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ControlHit {
    CloseTraffic,
    MinimizeTraffic,
    HeaderDrag,
    HotkeyBox,
    BrowseDir,
    OpenDir,
    ToggleCorners,
    ToggleAutoSave,
    ThemeLight,
    ThemeDark,
    ToggleAutoStart,
    ResetDefault,
    Cancel,
    SaveApply,
}

#[derive(Clone, Copy, Debug)]
enum BadgeKind {
    Hotkey,
    Folder,
    RoundedWindow,
    AutoArchive,
    Appearance,
    AutoStart,
}

struct SettingsPalette {
    win_bg: D2D1_COLOR_F,
    header_bg: D2D1_COLOR_F,
    footer_bg: D2D1_COLOR_F,
    card_bg: D2D1_COLOR_F,
    card_shadow: D2D1_COLOR_F,
    card_border: D2D1_COLOR_F,
    card_highlight: D2D1_COLOR_F,
    divider: D2D1_COLOR_F,
    text_primary: D2D1_COLOR_F,
    text_secondary: D2D1_COLOR_F,
    text_section: D2D1_COLOR_F,
    btn_top: D2D1_COLOR_F,
    btn_bot: D2D1_COLOR_F,
    btn_hover_top: D2D1_COLOR_F,
    btn_hover_bot: D2D1_COLOR_F,
    btn_press_top: D2D1_COLOR_F,
    btn_press_bot: D2D1_COLOR_F,
    btn_border: D2D1_COLOR_F,
    keycap_top: D2D1_COLOR_F,
    keycap_bot: D2D1_COLOR_F,
    keycap_border: D2D1_COLOR_F,
    keycap_shadow: D2D1_COLOR_F,
    track_bg: D2D1_COLOR_F,
    track_border: D2D1_COLOR_F,
    pill_top: D2D1_COLOR_F,
    pill_bot: D2D1_COLOR_F,
    pill_border: D2D1_COLOR_F,
    switch_off: D2D1_COLOR_F,
    accent: D2D1_COLOR_F,
    accent_top: D2D1_COLOR_F,
    accent_bot: D2D1_COLOR_F,
    amber: D2D1_COLOR_F,
    white: D2D1_COLOR_F,
}

impl SettingsPalette {
    const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                win_bg: rgba(242, 243, 247, 1.0),
                header_bg: rgba(247, 248, 251, 1.0),
                footer_bg: rgba(238, 240, 245, 1.0),
                card_bg: rgba(253, 253, 255, 1.0),
                card_shadow: rgba(15, 23, 42, 0.055),
                card_border: rgba(20, 24, 38, 0.085),
                card_highlight: rgba(255, 255, 255, 0.96),
                divider: rgba(20, 24, 38, 0.065),
                text_primary: rgba(24, 26, 32, 0.95),
                text_secondary: rgba(102, 108, 122, 0.92),
                text_section: rgba(96, 104, 118, 0.92),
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
                amber: rgba(245, 158, 11, 1.0),
                white: rgba(255, 255, 255, 1.0),
            },
            ThemeMode::Dark => Self {
                win_bg: rgba(28, 30, 36, 1.0),
                header_bg: rgba(33, 35, 42, 1.0),
                footer_bg: rgba(24, 26, 32, 1.0),
                card_bg: rgba(40, 42, 50, 1.0),
                card_shadow: rgba(0, 0, 0, 0.28),
                card_border: rgba(255, 255, 255, 0.095),
                card_highlight: rgba(255, 255, 255, 0.085),
                divider: rgba(255, 255, 255, 0.075),
                text_primary: rgba(244, 246, 250, 0.96),
                text_secondary: rgba(162, 168, 182, 0.88),
                text_section: rgba(152, 158, 174, 0.90),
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
                amber: rgba(251, 191, 36, 1.0),
                white: rgba(255, 255, 255, 1.0),
            },
        }
    }
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

/// Returns the scaled center coordinate of the Cancel button inside the Settings client area.
#[must_use]
pub fn cancel_button_center(client_w: f32, client_h: f32, scale: f32) -> (f32, f32) {
    let pad = 22.0 * scale;
    let save_left = (client_w - pad) - 114.0 * scale;
    let cancel_right = save_left - 10.0 * scale;
    let cancel_left = cancel_right - 80.0 * scale;
    let btn_top = client_h - 48.0 * scale;
    ((cancel_left + cancel_right) * 0.5, btn_top + 16.0 * scale)
}

struct SettingsState {
    app_hwnd: HWND,
    initial: AppConfig,
    draft: AppConfig,
    recording_hotkey: bool,
    status_note: Option<String>,
    hovered: Option<ControlHit>,
    pressed: Option<ControlHit>,
    tracking_mouse: bool,
    scale: f32,
    client_w: f32,
    client_h: f32,
    sw_corners: SpringValue,
    sw_autosave: SpringValue,
    sw_autostart: SpringValue,
    seg_theme: SpringValue,
    clock: QpcClock,
    timer_running: bool,
    factory: ID2D1Factory,
    rt: ID2D1HwndRenderTarget,
    stroke_round: ID2D1StrokeStyle,
    fmt_header: IDWriteTextFormat,
    fmt_badge: IDWriteTextFormat,
    fmt_section: IDWriteTextFormat,
    fmt_title: IDWriteTextFormat,
    fmt_sub: IDWriteTextFormat,
    fmt_keycap: IDWriteTextFormat,
    fmt_btn: IDWriteTextFormat,
    fmt_seg: IDWriteTextFormat,
    fmt_status: IDWriteTextFormat,
}

/// Opens (or brings to front) the Settings window.
pub fn open_settings_window(app_hwnd: HWND, config: AppConfig) -> Result<HWND, String> {
    register_settings_class()?;

    let mut work = RECT::default();
    // SAFETY: Reads primary monitor work area to center the settings window.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut work).cast()),
            Default::default(),
        );
    }

    // SAFETY: Creates the frameless Win11 rounded Settings HWND and initializes Direct2D.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("SnniipSettingsClass"),
            w!("Snniip 偏好设置"),
            WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU,
            work.left + 80,
            work.top + 80,
            LOGICAL_W as i32,
            LOGICAL_H as i32,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .map_err(|e| format!("CreateWindowExW(Settings) failed: {e}"))?;

        let round_pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const round_pref).cast(),
            size_of::<windows::Win32::Graphics::Dwm::DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let margins = MARGINS {
            cxLeftWidth: 1,
            cxRightWidth: 1,
            cyTopHeight: 1,
            cyBottomHeight: 1,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

        let scale = window_dpi_scale(hwnd).max(1.0);
        let scaled_w = (LOGICAL_W * scale).round() as i32;
        let scaled_h = (LOGICAL_H * scale).round() as i32;
        let sx = work.left + ((work.right - work.left) - scaled_w) / 2;
        let sy = work.top + ((work.bottom - work.top) - scaled_h) / 2;
        let _ = SetWindowPos(hwnd, None, sx, sy, scaled_w, scaled_h, SWP_NOZORDER);

        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);
        let cw = (client.right - client.left).max(1) as u32;
        let ch = (client.bottom - client.top).max(1) as u32;

        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
            .map_err(|e| format!("D2D1CreateFactory: {e}"))?;
        let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: D2D_SIZE_U {
                width: cw,
                height: ch,
            },
            ..Default::default()
        };
        let rt = factory
            .CreateHwndRenderTarget(&rt_props, &hwnd_props)
            .map_err(|e| format!("CreateHwndRenderTarget: {e}"))?;

        let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            miterLimit: 4.0,
            ..Default::default()
        };
        let stroke_round = factory
            .CreateStrokeStyle(&stroke_props, None)
            .map_err(|e| format!("CreateStrokeStyle: {e}"))?;

        let dwrite: IDWriteFactory =
            DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).map_err(|e| format!("{e}"))?;

        let fmt_header = make_fmt(&dwrite, 14.5 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?;
        let fmt_badge = make_fmt(&dwrite, 10.5 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, true)?;
        let fmt_section = make_fmt(&dwrite, 11.5 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?;
        let fmt_title = make_fmt(&dwrite, 13.0 * scale, DWRITE_FONT_WEIGHT_MEDIUM, false)?;
        let fmt_sub = make_fmt(&dwrite, 11.2 * scale, DWRITE_FONT_WEIGHT_NORMAL, false)?;
        let fmt_keycap = make_fmt(&dwrite, 11.5 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, true)?;
        let fmt_btn = make_fmt(&dwrite, 12.2 * scale, DWRITE_FONT_WEIGHT_MEDIUM, true)?;
        let fmt_seg = make_fmt(&dwrite, 11.8 * scale, DWRITE_FONT_WEIGHT_MEDIUM, true)?;
        let fmt_status = make_fmt(&dwrite, 11.5 * scale, DWRITE_FONT_WEIGHT_NORMAL, false)?;

        let bool_val = |v: bool| if v { 1.0 } else { 0.0 };
        let theme_val = |t: ThemeMode| match t {
            ThemeMode::Light => 0.0,
            ThemeMode::Dark => 1.0,
        };

        let state = Box::new(SettingsState {
            app_hwnd,
            initial: config.clone(),
            sw_corners: SpringValue::new(bool_val(config.adapt_window_corners), 420.0, 32.0),
            sw_autosave: SpringValue::new(bool_val(config.auto_save_on_copy), 420.0, 32.0),
            sw_autostart: SpringValue::new(bool_val(config.auto_start), 420.0, 32.0),
            seg_theme: SpringValue::new(theme_val(config.theme), 420.0, 32.0),
            draft: config,
            recording_hotkey: false,
            status_note: None,
            hovered: None,
            pressed: None,
            tracking_mouse: false,
            scale,
            client_w: cw as f32,
            client_h: ch as f32,
            clock: QpcClock::new(),
            timer_running: false,
            factory,
            rt,
            stroke_round,
            fmt_header,
            fmt_badge,
            fmt_section,
            fmt_title,
            fmt_sub,
            fmt_keycap,
            fmt_btn,
            fmt_seg,
            fmt_status,
        });
        let ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);

        let _ = (&*ptr).render();
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        Ok(hwnd)
    }
}

unsafe fn make_fmt(
    dwrite: &IDWriteFactory,
    size: f32,
    weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
    centered: bool,
) -> Result<IDWriteTextFormat, String> {
    // SAFETY: Creates a DirectWrite text format configured for single-line crisp UI rendering.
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

fn register_settings_class() -> Result<(), String> {
    static REGISTERED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    REGISTERED
        .get_or_init(|| {
            // SAFETY: Registers `SnniipSettingsClass` once for the process.
            unsafe {
                let hinstance =
                    GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(settings_wnd_proc),
                    hInstance: hinstance.into(),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: w!("SnniipSettingsClass"),
                    ..Default::default()
                };
                if RegisterClassExW(&wc) == 0 {
                    return Err("RegisterClassExW(SnniipSettingsClass) failed".to_owned());
                }
            }
            Ok(())
        })
        .clone()
}

struct LayoutRects {
    header: D2D_RECT_F,
    close_dot: D2D_RECT_F,
    min_dot: D2D_RECT_F,
    traffic_zone: D2D_RECT_F,
    card1: D2D_RECT_F,
    row1: D2D_RECT_F,
    row2: D2D_RECT_F,
    hotkey_box: D2D_RECT_F,
    browse_btn: D2D_RECT_F,
    open_btn: D2D_RECT_F,
    card2: D2D_RECT_F,
    row3: D2D_RECT_F,
    row4: D2D_RECT_F,
    row5: D2D_RECT_F,
    row6: D2D_RECT_F,
    corners_toggle: D2D_RECT_F,
    autosave_toggle: D2D_RECT_F,
    theme_track: D2D_RECT_F,
    theme_light: D2D_RECT_F,
    theme_dark: D2D_RECT_F,
    autostart_toggle: D2D_RECT_F,
    footer: D2D_RECT_F,
    reset_btn: D2D_RECT_F,
    cancel_btn: D2D_RECT_F,
    save_btn: D2D_RECT_F,
}

impl SettingsState {
    fn layout(&self) -> LayoutRects {
        let s = self.scale;
        let pad = 22.0 * s;
        let header_h = 56.0 * s;
        let header = D2D_RECT_F {
            left: 0.0,
            top: 0.0,
            right: self.client_w,
            bottom: header_h,
        };

        let dot_d = 12.0 * s;
        let dot_y = (header_h - dot_d) * 0.5;
        let close_dot = D2D_RECT_F {
            left: 18.0 * s,
            top: dot_y,
            right: 18.0 * s + dot_d,
            bottom: dot_y + dot_d,
        };
        let min_dot = D2D_RECT_F {
            left: close_dot.right + 8.0 * s,
            top: dot_y,
            right: close_dot.right + 8.0 * s + dot_d,
            bottom: dot_y + dot_d,
        };
        let traffic_zone = D2D_RECT_F {
            left: close_dot.left - 4.0 * s,
            top: dot_y - 4.0 * s,
            right: min_dot.right + 4.0 * s,
            bottom: dot_y + dot_d + 4.0 * s,
        };

        let card_l = pad;
        let card_r = self.client_w - pad;
        let row_h = 62.0 * s;

        let card1_top = 86.0 * s;
        let row1 = D2D_RECT_F {
            left: card_l,
            top: card1_top,
            right: card_r,
            bottom: card1_top + row_h,
        };
        let row2 = D2D_RECT_F {
            left: card_l,
            top: row1.bottom,
            right: card_r,
            bottom: row1.bottom + row_h,
        };
        let card1 = D2D_RECT_F {
            left: card_l,
            top: card1_top,
            right: card_r,
            bottom: row2.bottom,
        };

        let hotkey_box = D2D_RECT_F {
            left: card_r - 208.0 * s,
            top: row1.top + 14.0 * s,
            right: card_r - 14.0 * s,
            bottom: row1.bottom - 14.0 * s,
        };

        let open_btn = D2D_RECT_F {
            left: card_r - 68.0 * s,
            top: row2.top + 16.0 * s,
            right: card_r - 14.0 * s,
            bottom: row2.bottom - 16.0 * s,
        };
        let browse_btn = D2D_RECT_F {
            left: open_btn.left - 78.0 * s,
            top: row2.top + 16.0 * s,
            right: open_btn.left - 8.0 * s,
            bottom: row2.bottom - 16.0 * s,
        };

        let card2_top = card1.bottom + 36.0 * s;
        let row3 = D2D_RECT_F {
            left: card_l,
            top: card2_top,
            right: card_r,
            bottom: card2_top + row_h,
        };
        let row4 = D2D_RECT_F {
            left: card_l,
            top: row3.bottom,
            right: card_r,
            bottom: row3.bottom + row_h,
        };
        let row5 = D2D_RECT_F {
            left: card_l,
            top: row4.bottom,
            right: card_r,
            bottom: row4.bottom + row_h,
        };
        let row6 = D2D_RECT_F {
            left: card_l,
            top: row5.bottom,
            right: card_r,
            bottom: row5.bottom + row_h,
        };
        let card2 = D2D_RECT_F {
            left: card_l,
            top: card2_top,
            right: card_r,
            bottom: row6.bottom,
        };

        let toggle_w = 42.0 * s;
        let toggle_h = 24.0 * s;
        let mk_toggle = |row: D2D_RECT_F| D2D_RECT_F {
            left: card_r - 14.0 * s - toggle_w,
            top: (row.top + row.bottom - toggle_h) * 0.5,
            right: card_r - 14.0 * s,
            bottom: (row.top + row.bottom + toggle_h) * 0.5,
        };
        let corners_toggle = mk_toggle(row3);
        let autosave_toggle = mk_toggle(row4);
        let autostart_toggle = mk_toggle(row6);

        let track_w = 196.0 * s;
        let track_h = 32.0 * s;
        let theme_track = D2D_RECT_F {
            left: card_r - 14.0 * s - track_w,
            top: (row5.top + row5.bottom - track_h) * 0.5,
            right: card_r - 14.0 * s,
            bottom: (row5.top + row5.bottom + track_h) * 0.5,
        };
        let mid_x = (theme_track.left + theme_track.right) * 0.5;
        let theme_light = D2D_RECT_F {
            left: theme_track.left + 2.5 * s,
            top: theme_track.top + 2.5 * s,
            right: mid_x - 1.0 * s,
            bottom: theme_track.bottom - 2.5 * s,
        };
        let theme_dark = D2D_RECT_F {
            left: mid_x + 1.0 * s,
            top: theme_track.top + 2.5 * s,
            right: theme_track.right - 2.5 * s,
            bottom: theme_track.bottom - 2.5 * s,
        };

        let footer_h = 64.0 * s;
        let footer = D2D_RECT_F {
            left: 0.0,
            top: self.client_h - footer_h,
            right: self.client_w,
            bottom: self.client_h,
        };
        let btn_top = self.client_h - 48.0 * s;
        let btn_bot = btn_top + 32.0 * s;
        let reset_btn = D2D_RECT_F {
            left: card_l,
            top: btn_top,
            right: card_l + 88.0 * s,
            bottom: btn_bot,
        };
        let save_btn = D2D_RECT_F {
            left: card_r - 114.0 * s,
            top: btn_top,
            right: card_r,
            bottom: btn_bot,
        };
        let cancel_btn = D2D_RECT_F {
            left: save_btn.left - 90.0 * s,
            top: btn_top,
            right: save_btn.left - 10.0 * s,
            bottom: btn_bot,
        };

        LayoutRects {
            header,
            close_dot,
            min_dot,
            traffic_zone,
            card1,
            row1,
            row2,
            hotkey_box,
            browse_btn,
            open_btn,
            card2,
            row3,
            row4,
            row5,
            row6,
            corners_toggle,
            autosave_toggle,
            theme_track,
            theme_light,
            theme_dark,
            autostart_toggle,
            footer,
            reset_btn,
            cancel_btn,
            save_btn,
        }
    }

    fn hit_test(&self, px: f32, py: f32) -> Option<ControlHit> {
        let r = self.layout();
        let in_rc =
            |rc: D2D_RECT_F| px >= rc.left && px <= rc.right && py >= rc.top && py <= rc.bottom;
        let in_pad = |rc: D2D_RECT_F, p: f32| {
            px >= rc.left - p && px <= rc.right + p && py >= rc.top - p && py <= rc.bottom + p
        };

        if in_pad(r.close_dot, 3.0 * self.scale) {
            Some(ControlHit::CloseTraffic)
        } else if in_pad(r.min_dot, 3.0 * self.scale) {
            Some(ControlHit::MinimizeTraffic)
        } else if in_rc(r.header) {
            Some(ControlHit::HeaderDrag)
        } else if in_rc(r.hotkey_box) {
            Some(ControlHit::HotkeyBox)
        } else if in_rc(r.browse_btn) {
            Some(ControlHit::BrowseDir)
        } else if in_rc(r.open_btn) {
            Some(ControlHit::OpenDir)
        } else if in_rc(r.corners_toggle) {
            Some(ControlHit::ToggleCorners)
        } else if in_rc(r.autosave_toggle) {
            Some(ControlHit::ToggleAutoSave)
        } else if in_rc(r.theme_light) {
            Some(ControlHit::ThemeLight)
        } else if in_rc(r.theme_dark) {
            Some(ControlHit::ThemeDark)
        } else if in_rc(r.autostart_toggle) {
            Some(ControlHit::ToggleAutoStart)
        } else if in_rc(r.reset_btn) {
            Some(ControlHit::ResetDefault)
        } else if in_rc(r.save_btn) {
            Some(ControlHit::SaveApply)
        } else if in_rc(r.cancel_btn) {
            Some(ControlHit::Cancel)
        } else {
            None
        }
    }

    fn has_unsaved_changes(&self) -> bool {
        self.draft.hotkey != self.initial.hotkey
            || self.draft.save_dir != self.initial.save_dir
            || self.draft.adapt_window_corners != self.initial.adapt_window_corners
            || self.draft.auto_save_on_copy != self.initial.auto_save_on_copy
            || self.draft.theme != self.initial.theme
            || self.draft.auto_start != self.initial.auto_start
    }

    fn sync_spring_targets(&mut self, hwnd: HWND) {
        self.sw_corners
            .set_target(if self.draft.adapt_window_corners {
                1.0
            } else {
                0.0
            });
        self.sw_autosave
            .set_target(if self.draft.auto_save_on_copy {
                1.0
            } else {
                0.0
            });
        self.sw_autostart
            .set_target(if self.draft.auto_start { 1.0 } else { 0.0 });
        self.seg_theme.set_target(match self.draft.theme {
            ThemeMode::Light => 0.0,
            ThemeMode::Dark => 1.0,
        });
        if !self.timer_running {
            self.clock = QpcClock::new();
            // SAFETY: Starts 60fps animation timer only while springs are moving.
            unsafe {
                let _ = SetTimer(Some(hwnd), ANIM_TIMER_ID, 16, None);
            }
            self.timer_running = true;
        }
    }

    fn render(&self) -> Result<(), String> {
        let p = SettingsPalette::for_mode(self.draft.theme);
        let s = self.scale;
        let rects = self.layout();
        let pad = 22.0 * s;

        // SAFETY: Renders the entire Mac-style Settings UI onto `self.rt`.
        unsafe {
            self.rt.BeginDraw();
            self.rt.Clear(Some(&p.win_bg));

            let br_text = solid(&self.rt, p.text_primary)?;
            let br_sub = solid(&self.rt, p.text_secondary)?;
            let br_section = solid(&self.rt, p.text_section)?;
            let br_header = solid(&self.rt, p.header_bg)?;
            let br_footer = solid(&self.rt, p.footer_bg)?;
            let br_card = solid(&self.rt, p.card_bg)?;
            let br_shadow = solid(&self.rt, p.card_shadow)?;
            let br_border = solid(&self.rt, p.card_border)?;
            let br_hi = solid(&self.rt, p.card_highlight)?;
            let br_div = solid(&self.rt, p.divider)?;
            let br_accent = solid(&self.rt, p.accent)?;
            let br_amber = solid(&self.rt, p.amber)?;
            let br_white = solid(&self.rt, p.white)?;
            let br_track = solid(&self.rt, p.track_bg)?;
            let br_track_bd = solid(&self.rt, p.track_border)?;
            let br_switch_off = solid(&self.rt, p.switch_off)?;

            // Header bar.
            self.rt.FillRectangle(&rects.header, &br_header);
            self.rt.DrawLine(
                Vector2 {
                    X: 0.0,
                    Y: rects.header.bottom,
                },
                Vector2 {
                    X: self.client_w,
                    Y: rects.header.bottom,
                },
                &br_div,
                1.0,
                None,
            );

            // Mac traffic lights (Close & Minimize).
            let traffic_hovered = matches!(
                self.hovered,
                Some(ControlHit::CloseTraffic | ControlHit::MinimizeTraffic)
            );
            draw_traffic_light(
                &self.rt,
                &self.stroke_round,
                rects.close_dot,
                rgba(255, 95, 87, 1.0),
                rgba(224, 68, 62, 1.0),
                traffic_hovered,
                true,
                s,
            );
            draw_traffic_light(
                &self.rt,
                &self.stroke_round,
                rects.min_dot,
                rgba(254, 188, 46, 1.0),
                rgba(222, 158, 30, 1.0),
                traffic_hovered,
                false,
                s,
            );

            // Header App logo + Title + Version pill (centered visually).
            let title_x = rects.traffic_zone.right + 14.0 * s;
            let logo_size = 24.0 * s;
            let logo_rc = D2D_RECT_F {
                left: title_x,
                top: (rects.header.bottom - logo_size) * 0.5,
                right: title_x + logo_size,
                bottom: (rects.header.bottom + logo_size) * 0.5,
            };
            draw_app_logo(&self.rt, &self.factory, &self.stroke_round, logo_rc, s)?;
            draw_text(
                &self.rt,
                &self.fmt_header,
                &br_text,
                D2D_RECT_F {
                    left: logo_rc.right + 10.0 * s,
                    top: 0.0,
                    right: logo_rc.right + 142.0 * s,
                    bottom: rects.header.bottom,
                },
                "Snniip 偏好设置",
            );

            let ver_rc = D2D_RECT_F {
                left: logo_rc.right + 132.0 * s,
                top: (rects.header.bottom - 18.0 * s) * 0.5,
                right: logo_rc.right + 172.0 * s,
                bottom: (rects.header.bottom + 18.0 * s) * 0.5,
            };
            let ver_rr = D2D1_ROUNDED_RECT {
                rect: ver_rc,
                radiusX: 9.0 * s,
                radiusY: 9.0 * s,
            };
            self.rt.FillRoundedRectangle(&ver_rr, &br_track);
            self.rt
                .DrawRoundedRectangle(&ver_rr, &br_track_bd, 1.0, None);
            draw_text(&self.rt, &self.fmt_badge, &br_sub, ver_rc, "v0.1");

            // Section 1 header.
            draw_text(
                &self.rt,
                &self.fmt_section,
                &br_section,
                D2D_RECT_F {
                    left: pad + 6.0 * s,
                    top: rects.header.bottom + 4.0 * s,
                    right: self.client_w - pad,
                    bottom: rects.card1.top - 2.0 * s,
                },
                "捕获与存储",
            );

            // Card 1.
            draw_card_surface(
                &self.rt,
                rects.card1,
                12.0 * s,
                &br_shadow,
                &br_card,
                &br_border,
                &br_hi,
                s,
            );
            draw_row_divider(&self.rt, rects.row1, pad + 54.0 * s, &br_div);

            // Row 1: Global hotkey + Mac keycaps.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row1,
                BadgeKind::Hotkey,
                "全局截图快捷键",
                if self.recording_hotkey {
                    "请按下修饰键 + 主键，按 Esc 取消"
                } else {
                    "在任意界面按下快捷键立即开始截图"
                },
                rects.hotkey_box.left - 12.0 * s,
                s,
            )?;
            self.draw_hotkey_control(rects.hotkey_box, &p, &br_accent, &br_text, &br_sub)?;

            // Row 2: Default save directory + smart middle ellipsis + buttons.
            let path_sub = shorten_path_middle(&self.draft.save_dir.to_string_lossy(), 36);
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row2,
                BadgeKind::Folder,
                "默认保存目录",
                &path_sub,
                rects.browse_btn.left - 12.0 * s,
                s,
            )?;
            self.draw_skeuo_button(
                rects.browse_btn,
                "更改...",
                ControlHit::BrowseDir,
                false,
                &p,
                &br_text,
            )?;
            self.draw_skeuo_button(
                rects.open_btn,
                "打开",
                ControlHit::OpenDir,
                false,
                &p,
                &br_text,
            )?;

            // Section 2 header.
            draw_text(
                &self.rt,
                &self.fmt_section,
                &br_section,
                D2D_RECT_F {
                    left: pad + 6.0 * s,
                    top: rects.card1.bottom + 8.0 * s,
                    right: self.client_w - pad,
                    bottom: rects.card2.top - 2.0 * s,
                },
                "外观与行为",
            );

            // Card 2.
            draw_card_surface(
                &self.rt,
                rects.card2,
                12.0 * s,
                &br_shadow,
                &br_card,
                &br_border,
                &br_hi,
                s,
            );
            draw_row_divider(&self.rt, rects.row3, pad + 54.0 * s, &br_div);
            draw_row_divider(&self.rt, rects.row4, pad + 54.0 * s, &br_div);
            draw_row_divider(&self.rt, rects.row5, pad + 54.0 * s, &br_div);

            // Row 3: Rounded corners.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row3,
                BadgeKind::RoundedWindow,
                "窗口圆角自适应",
                "选中桌面窗口时自动贴合 Win11 圆角并保留透明边缘",
                rects.corners_toggle.left - 14.0 * s,
                s,
            )?;
            draw_mac_switch(
                &self.rt,
                rects.corners_toggle,
                self.sw_corners.value,
                &br_accent,
                &br_switch_off,
                &br_shadow,
                &br_white,
                self.hovered == Some(ControlHit::ToggleCorners),
                s,
            );

            // Row 4: Auto save on copy.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row4,
                BadgeKind::AutoArchive,
                "复制时自动归档保存",
                "复制截图到剪贴板的同时保存一份 PNG 至默认目录",
                rects.autosave_toggle.left - 14.0 * s,
                s,
            )?;
            draw_mac_switch(
                &self.rt,
                rects.autosave_toggle,
                self.sw_autosave.value,
                &br_accent,
                &br_switch_off,
                &br_shadow,
                &br_white,
                self.hovered == Some(ControlHit::ToggleAutoSave),
                s,
            );

            // Row 5: Theme segmented control.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row5,
                BadgeKind::Appearance,
                "界面风格",
                "切换选区工具栏与设置的视觉材质",
                rects.theme_track.left - 14.0 * s,
                s,
            )?;
            self.draw_segmented_theme(
                rects.theme_track,
                rects.theme_light,
                rects.theme_dark,
                &p,
                &br_track,
                &br_track_bd,
                &br_text,
                &br_sub,
            )?;

            // Row 6: Auto start.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row6,
                BadgeKind::AutoStart,
                "开机自动启动",
                "随 Windows 登录静默驻留系统托盘，随时响应快捷键",
                rects.autostart_toggle.left - 14.0 * s,
                s,
            )?;
            draw_mac_switch(
                &self.rt,
                rects.autostart_toggle,
                self.sw_autostart.value,
                &br_accent,
                &br_switch_off,
                &br_shadow,
                &br_white,
                self.hovered == Some(ControlHit::ToggleAutoStart),
                s,
            );

            // Footer bar.
            self.rt.FillRectangle(&rects.footer, &br_footer);
            self.rt.DrawLine(
                Vector2 {
                    X: 0.0,
                    Y: rects.footer.top,
                },
                Vector2 {
                    X: self.client_w,
                    Y: rects.footer.top,
                },
                &br_div,
                1.0,
                None,
            );

            self.draw_skeuo_button(
                rects.reset_btn,
                "恢复默认",
                ControlHit::ResetDefault,
                false,
                &p,
                &br_text,
            )?;

            // Status indicator dot + note.
            let status_text = if let Some(ref note) = self.status_note {
                Some((note.as_str(), &br_accent))
            } else if self.has_unsaved_changes() {
                Some(("有未保存更改", &br_amber))
            } else {
                None
            };
            if let Some((msg, dot_br)) = status_text {
                let dot_x = rects.reset_btn.right + 14.0 * s;
                let dot_y = (rects.reset_btn.top + rects.reset_btn.bottom) * 0.5;
                let e = D2D1_ELLIPSE {
                    point: Vector2 { X: dot_x, Y: dot_y },
                    radiusX: 3.5 * s,
                    radiusY: 3.5 * s,
                };
                self.rt.FillEllipse(&e, dot_br);
                draw_text(
                    &self.rt,
                    &self.fmt_status,
                    &br_sub,
                    D2D_RECT_F {
                        left: dot_x + 8.0 * s,
                        top: rects.reset_btn.top,
                        right: rects.cancel_btn.left - 8.0 * s,
                        bottom: rects.reset_btn.bottom,
                    },
                    msg,
                );
            }

            self.draw_skeuo_button(
                rects.cancel_btn,
                "取消",
                ControlHit::Cancel,
                false,
                &p,
                &br_text,
            )?;
            self.draw_skeuo_button(
                rects.save_btn,
                "保存并应用",
                ControlHit::SaveApply,
                true,
                &p,
                &br_white,
            )?;

            let _ = self.rt.EndDraw(None, None);
        }
        Ok(())
    }

    unsafe fn draw_hotkey_control(
        &self,
        rect: D2D_RECT_F,
        p: &SettingsPalette,
        br_accent: &ID2D1SolidColorBrush,
        br_text: &ID2D1SolidColorBrush,
        br_sub: &ID2D1SolidColorBrush,
    ) -> Result<(), String> {
        let s = self.scale;
        let is_hovered = self.hovered == Some(ControlHit::HotkeyBox);
        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
        unsafe {
            let track_br = solid(&self.rt, p.track_bg)?;
            let border_br = solid(
                &self.rt,
                if is_hovered && !self.recording_hotkey {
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
            self.rt.FillRoundedRectangle(&rr, &track_br);

            if self.recording_hotkey {
                let glow_br = solid(
                    &self.rt,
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
                self.rt
                    .DrawRoundedRectangle(&outer, &glow_br, 2.5 * s, None);
                self.rt.DrawRoundedRectangle(&rr, br_accent, 1.5 * s, None);
                draw_text(
                    &self.rt,
                    &self.fmt_keycap,
                    br_accent,
                    rect,
                    "请按下组合键...",
                );
                return Ok(());
            }

            self.rt.DrawRoundedRectangle(&rr, &border_br, 1.0, None);
            let label = self.draft.hotkey.to_string();
            let parts: Vec<&str> = label.split('+').filter(|part| !part.is_empty()).collect();
            let cap_h = 22.0 * s;
            let cap_y = (rect.top + rect.bottom - cap_h) * 0.5;
            let gap = 5.0 * s;
            let widths: Vec<f32> = parts
                .iter()
                .map(|part| ((part.chars().count() as f32) * 7.5 + 14.0).max(26.0) * s)
                .collect();
            let total_w: f32 =
                widths.iter().sum::<f32>() + (parts.len().saturating_sub(1) as f32) * gap;
            let mut cur_x = (rect.right - 8.0 * s - total_w).max(rect.left + 6.0 * s);

            let cap_grad = vgrad(&self.rt, rect.top, rect.bottom, p.keycap_top, p.keycap_bot)?;
            let cap_bd = solid(&self.rt, p.keycap_border)?;
            let cap_sh = solid(&self.rt, p.keycap_shadow)?;
            let cap_hi = solid(&self.rt, p.card_highlight)?;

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
                    radiusX: 5.5 * s,
                    radiusY: 5.5 * s,
                };
                self.rt.FillRoundedRectangle(&sh_rr, &cap_sh);
                let cap_rr = D2D1_ROUNDED_RECT {
                    rect: cap_rc,
                    radiusX: 5.5 * s,
                    radiusY: 5.5 * s,
                };
                self.rt.FillRoundedRectangle(&cap_rr, &cap_grad);
                self.rt.DrawRoundedRectangle(&cap_rr, &cap_bd, 1.0, None);
                self.rt.DrawLine(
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
                draw_text(&self.rt, &self.fmt_keycap, br_text, cap_rc, part);
                cur_x += *w + gap;
            }
            if parts.is_empty() {
                draw_text(&self.rt, &self.fmt_keycap, br_sub, rect, "未设置");
            }
        }
        Ok(())
    }

    unsafe fn draw_skeuo_button(
        &self,
        rect: D2D_RECT_F,
        label: &str,
        hit: ControlHit,
        primary: bool,
        p: &SettingsPalette,
        fg_br: &ID2D1SolidColorBrush,
    ) -> Result<(), String> {
        let s = self.scale;
        let is_pressed = self.pressed == Some(hit);
        let is_hovered = self.hovered == Some(hit);
        let radius = 8.0 * s;

        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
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
                let sh_br = solid(&self.rt, shadow_c)?;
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
                self.rt.FillRoundedRectangle(&sh_rr, &sh_br);
            }

            let fill = vgrad(&self.rt, rect.top, rect.bottom, top_c, bot_c)?;
            let bd = solid(&self.rt, border_c)?;
            let rr = D2D1_ROUNDED_RECT {
                rect,
                radiusX: radius,
                radiusY: radius,
            };
            self.rt.FillRoundedRectangle(&rr, &fill);
            self.rt.DrawRoundedRectangle(&rr, &bd, 1.0, None);

            let hi = solid(
                &self.rt,
                if primary {
                    rgba(255, 255, 255, 0.28)
                } else {
                    p.card_highlight
                },
            )?;
            self.rt.DrawLine(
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
            draw_text(&self.rt, &self.fmt_btn, fg_br, rect, label);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_segmented_theme(
        &self,
        track: D2D_RECT_F,
        light_rc: D2D_RECT_F,
        dark_rc: D2D_RECT_F,
        p: &SettingsPalette,
        br_track: &ID2D1SolidColorBrush,
        br_track_bd: &ID2D1SolidColorBrush,
        br_text: &ID2D1SolidColorBrush,
        br_sub: &ID2D1SolidColorBrush,
    ) -> Result<(), String> {
        let s = self.scale;
        let t = self.seg_theme.value.clamp(0.0, 1.0);
        let pill_w = light_rc.right - light_rc.left;
        let pill_x = light_rc.left + (dark_rc.left - light_rc.left) * t;
        let pill_rc = D2D_RECT_F {
            left: pill_x,
            top: light_rc.top,
            right: pill_x + pill_w,
            bottom: light_rc.bottom,
        };

        // SAFETY: Called within active `BeginDraw`/`EndDraw`.
        unsafe {
            let track_rr = D2D1_ROUNDED_RECT {
                rect: track,
                radiusX: 9.0 * s,
                radiusY: 9.0 * s,
            };
            self.rt.FillRoundedRectangle(&track_rr, br_track);
            self.rt
                .DrawRoundedRectangle(&track_rr, br_track_bd, 1.0, None);

            let sh_br = solid(&self.rt, p.card_shadow)?;
            let sh_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: pill_rc.left,
                    top: pill_rc.top + 1.2 * s,
                    right: pill_rc.right,
                    bottom: pill_rc.bottom + 1.2 * s,
                },
                radiusX: 7.0 * s,
                radiusY: 7.0 * s,
            };
            self.rt.FillRoundedRectangle(&sh_rr, &sh_br);

            let pill_fill = vgrad(
                &self.rt,
                pill_rc.top,
                pill_rc.bottom,
                p.pill_top,
                p.pill_bot,
            )?;
            let pill_bd = solid(&self.rt, p.pill_border)?;
            let pill_rr = D2D1_ROUNDED_RECT {
                rect: pill_rc,
                radiusX: 7.0 * s,
                radiusY: 7.0 * s,
            };
            self.rt.FillRoundedRectangle(&pill_rr, &pill_fill);
            self.rt.DrawRoundedRectangle(&pill_rr, &pill_bd, 1.0, None);

            let light_active = self.draft.theme == ThemeMode::Light;
            let light_br = if light_active { br_text } else { br_sub };
            let dark_br = if !light_active { br_text } else { br_sub };

            // Sun icon + label.
            let sun_cx = light_rc.left + 16.0 * s;
            let sun_cy = (light_rc.top + light_rc.bottom) * 0.5;
            draw_sun_icon(
                &self.rt,
                &self.stroke_round,
                sun_cx,
                sun_cy,
                4.2 * s,
                light_br,
            );
            draw_text(
                &self.rt,
                &self.fmt_seg,
                light_br,
                D2D_RECT_F {
                    left: light_rc.left + 14.0 * s,
                    top: light_rc.top,
                    right: light_rc.right - 4.0 * s,
                    bottom: light_rc.bottom,
                },
                "浅色陶瓷",
            );

            // Moon icon + label.
            let moon_cx = dark_rc.left + 15.0 * s;
            let moon_cy = (dark_rc.top + dark_rc.bottom) * 0.5;
            draw_moon_icon(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                moon_cx,
                moon_cy,
                4.2 * s,
                dark_br,
            )?;
            draw_text(
                &self.rt,
                &self.fmt_seg,
                dark_br,
                D2D_RECT_F {
                    left: dark_rc.left + 14.0 * s,
                    top: dark_rc.top,
                    right: dark_rc.right - 3.0 * s,
                    bottom: dark_rc.bottom,
                },
                "深色玻璃",
            );
        }
        Ok(())
    }
}

unsafe fn solid(
    rt: &ID2D1HwndRenderTarget,
    c: D2D1_COLOR_F,
) -> Result<ID2D1SolidColorBrush, String> {
    // SAFETY: Creates a solid color brush on `rt`.
    unsafe {
        rt.CreateSolidColorBrush(&c, None)
            .map_err(|e| format!("{e}"))
    }
}

unsafe fn vgrad(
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
    // SAFETY: Creates a two-stop vertical linear gradient brush on `rt`.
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

unsafe fn draw_text(
    rt: &ID2D1HwndRenderTarget,
    fmt: &IDWriteTextFormat,
    brush: &ID2D1SolidColorBrush,
    rect: D2D_RECT_F,
    text: &str,
) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
    unsafe {
        rt.DrawText(
            &wide,
            fmt,
            &rect,
            brush,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_card_surface(
    rt: &ID2D1HwndRenderTarget,
    rect: D2D_RECT_F,
    radius: f32,
    br_shadow: &ID2D1SolidColorBrush,
    br_card: &ID2D1SolidColorBrush,
    br_border: &ID2D1SolidColorBrush,
    br_hi: &ID2D1SolidColorBrush,
    s: f32,
) {
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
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

unsafe fn draw_row_divider(
    rt: &ID2D1HwndRenderTarget,
    row: D2D_RECT_F,
    indent_left: f32,
    br_div: &ID2D1SolidColorBrush,
) {
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
    unsafe {
        rt.DrawLine(
            Vector2 {
                X: indent_left,
                Y: row.bottom,
            },
            Vector2 {
                X: row.right - 14.0,
                Y: row.bottom,
            },
            br_div,
            1.0,
            None,
        );
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_traffic_light(
    rt: &ID2D1HwndRenderTarget,
    stroke: &ID2D1StrokeStyle,
    rect: D2D_RECT_F,
    fill_c: D2D1_COLOR_F,
    border_c: D2D1_COLOR_F,
    show_glyph: bool,
    is_close: bool,
    s: f32,
) {
    let cx = (rect.left + rect.right) * 0.5;
    let cy = (rect.top + rect.bottom) * 0.5;
    let r = (rect.right - rect.left) * 0.5;
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
    unsafe {
        let Ok(fill_br) = solid(rt, fill_c) else {
            return;
        };
        let Ok(bd_br) = solid(rt, border_c) else {
            return;
        };
        let e = D2D1_ELLIPSE {
            point: Vector2 { X: cx, Y: cy },
            radiusX: r,
            radiusY: r,
        };
        rt.FillEllipse(&e, &fill_br);
        rt.DrawEllipse(&e, &bd_br, 0.8 * s, None);

        if show_glyph && let Ok(g_br) = solid(rt, rgba(72, 24, 16, 0.85)) {
            let d = 2.6 * s;
            if is_close {
                rt.DrawLine(
                    Vector2 {
                        X: cx - d,
                        Y: cy - d,
                    },
                    Vector2 {
                        X: cx + d,
                        Y: cy + d,
                    },
                    &g_br,
                    1.35 * s,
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
                    &g_br,
                    1.35 * s,
                    stroke,
                );
            } else {
                rt.DrawLine(
                    Vector2 { X: cx - d, Y: cy },
                    Vector2 { X: cx + d, Y: cy },
                    &g_br,
                    1.4 * s,
                    stroke,
                );
            }
        }
    }
}

unsafe fn draw_app_logo(
    rt: &ID2D1HwndRenderTarget,
    factory: &ID2D1Factory,
    stroke: &ID2D1StrokeStyle,
    rect: D2D_RECT_F,
    s: f32,
) -> Result<(), String> {
    // SAFETY: Draws a rounded gradient App icon with a crisp viewfinder glyph inside.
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
            radiusX: 6.5 * s,
            radiusY: 6.5 * s,
        };
        rt.FillRoundedRectangle(&rr, &grad);

        let hi = solid(rt, rgba(255, 255, 255, 0.35))?;
        rt.DrawRoundedRectangle(&rr, &hi, 0.9 * s, None);

        let white = solid(rt, rgba(255, 255, 255, 0.96))?;
        let pad = 5.8 * s;
        let l = rect.left + pad;
        let t = rect.top + pad;
        let r = rect.right - pad;
        let b = rect.bottom - pad;
        let arm = 3.6 * s;

        let path = factory.CreatePathGeometry().map_err(|e| format!("{e}"))?;
        let sink = path.Open().map_err(|e| format!("{e}"))?;
        // Top-left corner
        sink.BeginFigure(Vector2 { X: l, Y: t + arm }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(Vector2 { X: l, Y: t });
        sink.AddLine(Vector2 { X: l + arm, Y: t });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        // Top-right corner
        sink.BeginFigure(Vector2 { X: r - arm, Y: t }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(Vector2 { X: r, Y: t });
        sink.AddLine(Vector2 { X: r, Y: t + arm });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        // Bottom-right corner
        sink.BeginFigure(Vector2 { X: r, Y: b - arm }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(Vector2 { X: r, Y: b });
        sink.AddLine(Vector2 { X: r - arm, Y: b });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        // Bottom-left corner
        sink.BeginFigure(Vector2 { X: l + arm, Y: b }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(Vector2 { X: l, Y: b });
        sink.AddLine(Vector2 { X: l, Y: b - arm });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        sink.Close().map_err(|e| format!("{e}"))?;
        rt.DrawGeometry(&path, &white, 1.55 * s, stroke);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_row_meta(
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
    let icon_size = 28.0 * s;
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
        BadgeKind::AutoStart => (rgba(255, 94, 87, 1.0), rgba(217, 56, 50, 1.0)),
    };

    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
    unsafe {
        let grad = vgrad(rt, icon_rc.top, icon_rc.bottom, c_top, c_bot)?;
        let rr = D2D1_ROUNDED_RECT {
            rect: icon_rc,
            radiusX: 7.5 * s,
            radiusY: 7.5 * s,
        };
        rt.FillRoundedRectangle(&rr, &grad);
        let hi = solid(rt, rgba(255, 255, 255, 0.30))?;
        rt.DrawRoundedRectangle(&rr, &hi, 0.85 * s, None);

        let glyph = solid(rt, rgba(255, 255, 255, 0.96))?;
        draw_badge_glyph(rt, factory, stroke, icon_rc, kind, &glyph, s)?;

        let text_left = icon_rc.right + 12.0 * s;
        let mid_y = (row.top + row.bottom) * 0.5;
        draw_text(
            rt,
            fmt_title,
            br_title,
            D2D_RECT_F {
                left: text_left,
                top: row.top + 9.0 * s,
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
                bottom: row.bottom - 9.0 * s,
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
    let sw = 1.45 * s;

    // SAFETY: Draws crisp vector glyph centered in `rc`.
    unsafe {
        match kind {
            BadgeKind::Hotkey => {
                // Command/clover symbol or keyboard frame.
                let r = 2.1 * s;
                let off = 2.8 * s;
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
                let l = cx - 6.5 * s;
                let r = cx + 6.5 * s;
                let t = cy - 4.8 * s;
                let b = cy + 5.2 * s;
                sink.BeginFigure(
                    Vector2 {
                        X: l,
                        Y: t + 1.5 * s,
                    },
                    D2D1_FIGURE_BEGIN_HOLLOW,
                );
                sink.AddLine(Vector2 { X: l, Y: t });
                sink.AddLine(Vector2 {
                    X: cx - 1.2 * s,
                    Y: t,
                });
                sink.AddLine(Vector2 {
                    X: cx + 0.5 * s,
                    Y: t + 2.0 * s,
                });
                sink.AddLine(Vector2 {
                    X: r,
                    Y: t + 2.0 * s,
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
                        left: cx - 6.5 * s,
                        top: cy - 5.2 * s,
                        right: cx + 6.5 * s,
                        bottom: cy + 5.2 * s,
                    },
                    radiusX: 3.2 * s,
                    radiusY: 3.2 * s,
                };
                rt.DrawRoundedRectangle(&win_rr, br, sw, None);
                rt.DrawLine(
                    Vector2 {
                        X: cx - 6.2 * s,
                        Y: cy - 1.6 * s,
                    },
                    Vector2 {
                        X: cx + 6.2 * s,
                        Y: cy - 1.6 * s,
                    },
                    br,
                    1.0 * s,
                    None,
                );
            }
            BadgeKind::AutoArchive => {
                // Downward arrow into tray.
                rt.DrawLine(
                    Vector2 {
                        X: cx,
                        Y: cy - 5.6 * s,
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
                        X: cx - 3.0 * s,
                        Y: cy - 0.6 * s,
                    },
                    Vector2 {
                        X: cx,
                        Y: cy + 2.4 * s,
                    },
                    br,
                    sw,
                    stroke,
                );
                rt.DrawLine(
                    Vector2 {
                        X: cx + 3.0 * s,
                        Y: cy - 0.6 * s,
                    },
                    Vector2 {
                        X: cx,
                        Y: cy + 2.4 * s,
                    },
                    br,
                    sw,
                    stroke,
                );
                let path = factory.CreatePathGeometry().map_err(|e| format!("{e}"))?;
                let sink = path.Open().map_err(|e| format!("{e}"))?;
                sink.BeginFigure(
                    Vector2 {
                        X: cx - 6.0 * s,
                        Y: cy + 2.5 * s,
                    },
                    D2D1_FIGURE_BEGIN_HOLLOW,
                );
                sink.AddLine(Vector2 {
                    X: cx - 6.0 * s,
                    Y: cy + 5.5 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx + 6.0 * s,
                    Y: cy + 5.5 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx + 6.0 * s,
                    Y: cy + 2.5 * s,
                });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                sink.Close().map_err(|e| format!("{e}"))?;
                rt.DrawGeometry(&path, br, sw, stroke);
            }
            BadgeKind::Appearance => {
                let e = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: 5.6 * s,
                    radiusY: 5.6 * s,
                };
                rt.DrawEllipse(&e, br, sw, None);
                let e_inner = D2D1_ELLIPSE {
                    point: Vector2 {
                        X: cx + 1.6 * s,
                        Y: cy,
                    },
                    radiusX: 2.2 * s,
                    radiusY: 2.2 * s,
                };
                rt.FillEllipse(&e_inner, br);
            }
            BadgeKind::AutoStart => {
                // Lightning bolt.
                let path = factory.CreatePathGeometry().map_err(|e| format!("{e}"))?;
                let sink = path.Open().map_err(|e| format!("{e}"))?;
                sink.BeginFigure(
                    Vector2 {
                        X: cx + 1.2 * s,
                        Y: cy - 6.2 * s,
                    },
                    D2D1_FIGURE_BEGIN_FILLED,
                );
                sink.AddLine(Vector2 {
                    X: cx - 4.4 * s,
                    Y: cy + 0.6 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx - 0.3 * s,
                    Y: cy + 0.6 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx - 1.5 * s,
                    Y: cy + 6.2 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx + 4.4 * s,
                    Y: cy - 0.8 * s,
                });
                sink.AddLine(Vector2 {
                    X: cx + 0.3 * s,
                    Y: cy - 0.8 * s,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close().map_err(|e| format!("{e}"))?;
                rt.FillGeometry(&path, br, None);
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_mac_switch(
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
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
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

        let knob_r = r - 2.4 * s;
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
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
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
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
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
        sink.AddArc(&windows::Win32::Graphics::Direct2D::D2D1_ARC_SEGMENT {
            point: Vector2 {
                X: cx + r * 0.85,
                Y: cy + r * 0.45,
            },
            size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F {
                width: r,
                height: r,
            },
            rotationAngle: 0.0,
            sweepDirection:
                windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
            arcSize: windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_LARGE,
        });
        sink.AddArc(&windows::Win32::Graphics::Direct2D::D2D1_ARC_SEGMENT {
            point: Vector2 {
                X: cx + r * 0.25,
                Y: cy - r * 0.95,
            },
            size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F {
                width: r * 0.85,
                height: r * 0.85,
            },
            rotationAngle: 0.0,
            sweepDirection: windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_SMALL,
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        sink.Close().map_err(|e| format!("{e}"))?;
        rt.DrawGeometry(&path, br, 1.25, stroke);
    }
    Ok(())
}

fn shorten_path_middle(path: &str, max_chars: usize) -> String {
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

fn current_modifiers() -> u32 {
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

unsafe extern "system" fn settings_wnd_proc(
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

        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &mut *ptr;

        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let _ = ValidateRect(Some(hwnd), None);
                let _ = state.render();
                LRESULT(0)
            }
            WM_TIMER => {
                if wparam.0 == ANIM_TIMER_ID {
                    let dt = state.clock.tick_dt();
                    let m1 = state.sw_corners.step(dt);
                    let m2 = state.sw_autosave.step(dt);
                    let m3 = state.sw_autostart.step(dt);
                    let m4 = state.seg_theme.step(dt);
                    let _ = state.render();
                    if !(m1 || m2 || m3 || m4) {
                        let _ = KillTimer(Some(hwnd), ANIM_TIMER_ID);
                        state.timer_running = false;
                    }
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                if !state.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    state.tracking_mouse = true;
                }
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let hit = state.hit_test(px, py);
                if hit != state.hovered {
                    state.hovered = hit;
                    let _ = state.render();
                }
                let cursor_id = match hit {
                    Some(ControlHit::HeaderDrag) | None => IDC_ARROW,
                    Some(_) => IDC_HAND,
                };
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    let _ = SetCursor(Some(cur));
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                state.tracking_mouse = false;
                if state.hovered.is_some() || state.pressed.is_some() {
                    state.hovered = None;
                    state.pressed = None;
                    let _ = state.render();
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let hit = state.hit_test(px, py);
                if hit == Some(ControlHit::HeaderDrag) {
                    let _ = ReleaseCapture();
                    let _ = SendMessageW(
                        hwnd,
                        WM_NCLBUTTONDOWN,
                        Some(WPARAM(HTCAPTION as usize)),
                        Some(LPARAM(0)),
                    );
                    return LRESULT(0);
                }
                state.pressed = hit;
                let _ = state.render();
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let was_pressed = state.pressed.take();
                let hit = state.hit_test(px, py);
                if state.recording_hotkey && hit != Some(ControlHit::HotkeyBox) {
                    state.recording_hotkey = false;
                    state.status_note = None;
                }
                if let Some(h) = hit
                    && (was_pressed.is_none() || was_pressed == Some(h))
                {
                    match h {
                        ControlHit::HeaderDrag => {}
                        ControlHit::CloseTraffic | ControlHit::Cancel => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                        ControlHit::MinimizeTraffic => {
                            let _ = ShowWindow(hwnd, SW_MINIMIZE);
                            return LRESULT(0);
                        }
                        ControlHit::HotkeyBox => {
                            state.recording_hotkey = !state.recording_hotkey;
                            state.status_note = if state.recording_hotkey {
                                Some("请按下新组合键（Esc 取消）".to_owned())
                            } else {
                                None
                            };
                        }
                        ControlHit::BrowseDir => {
                            if let Ok(Some(chosen)) = pick_folder(hwnd, &state.draft.save_dir) {
                                state.draft.save_dir = chosen;
                                state.status_note = Some("已更新保存路径，点击保存生效".to_owned());
                            }
                        }
                        ControlHit::OpenDir => {
                            let _ = state.draft.ensure_save_dir();
                            let dir_w = HSTRING::from(state.draft.save_dir.as_os_str());
                            let _ = ShellExecuteW(
                                None,
                                w!("open"),
                                PCWSTR(dir_w.as_ptr()),
                                PCWSTR::null(),
                                PCWSTR::null(),
                                SW_SHOW,
                            );
                        }
                        ControlHit::ToggleCorners => {
                            state.draft.adapt_window_corners = !state.draft.adapt_window_corners;
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::ToggleAutoSave => {
                            state.draft.auto_save_on_copy = !state.draft.auto_save_on_copy;
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::ThemeLight => {
                            state.draft.theme = ThemeMode::Light;
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::ThemeDark => {
                            state.draft.theme = ThemeMode::Dark;
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::ToggleAutoStart => {
                            state.draft.auto_start = !state.draft.auto_start;
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::ResetDefault => {
                            state.draft = AppConfig::default();
                            state.recording_hotkey = false;
                            state.status_note = Some("已恢复默认配置，点击保存生效".to_owned());
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::SaveApply => {
                            let boxed = Box::into_raw(Box::new(state.draft.clone()));
                            let _ = PostMessageW(
                                Some(state.app_hwnd),
                                WM_SETTINGS_SAVED,
                                WPARAM(0),
                                LPARAM(boxed as isize),
                            );
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                    }
                }
                let _ = state.render();
                LRESULT(0)
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let vk = wparam.0 as u32;
                if state.recording_hotkey {
                    if vk == u32::from(VK_ESCAPE.0) {
                        state.recording_hotkey = false;
                        state.status_note = None;
                        let _ = state.render();
                        return LRESULT(0);
                    }
                    if is_modifier_vk(vk) {
                        return LRESULT(0);
                    }
                    let mods = current_modifiers();
                    let spec = HotkeySpec::new(mods, vk);
                    if spec.is_valid() {
                        state.draft.hotkey = spec;
                        state.recording_hotkey = false;
                        state.status_note = Some(format!("已录制: {spec}"));
                    } else {
                        state.status_note =
                            Some("请包含 Ctrl / Alt / Shift / Win 修饰键".to_owned());
                    }
                    let _ = state.render();
                    return LRESULT(0);
                }
                if vk == u32::from(VK_ESCAPE.0) {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                if vk == u32::from(VK_RETURN.0) {
                    let boxed = Box::into_raw(Box::new(state.draft.clone()));
                    let _ = PostMessageW(
                        Some(state.app_hwnd),
                        WM_SETTINGS_SAVED,
                        WPARAM(0),
                        LPARAM(boxed as isize),
                    );
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_NCDESTROY => {
                if state.timer_running {
                    let _ = KillTimer(Some(hwnd), ANIM_TIMER_ID);
                }
                let _ = PostMessageW(
                    Some(state.app_hwnd),
                    WM_SETTINGS_CLOSED,
                    WPARAM(0),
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
