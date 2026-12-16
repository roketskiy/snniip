//! First-run Welcome & Quick-Setup window rendered with Direct2D + Win11 rounded corners.

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U;
use windows::Win32::Graphics::Direct2D::D2D1_CAP_STYLE_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::Direct2D::D2D1_FACTORY_TYPE_SINGLE_THREADED;
use windows::Win32::Graphics::Direct2D::D2D1_HWND_RENDER_TARGET_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_LINE_JOIN_ROUND;
use windows::Win32::Graphics::Direct2D::D2D1_RENDER_TARGET_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::Direct2D::D2D1_STROKE_STYLE_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE;
use windows::Win32::Graphics::Direct2D::D2D1CreateFactory;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1HwndRenderTarget;
use windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush;
use windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle;
use windows::Win32::Graphics::DirectWrite::DWRITE_FACTORY_TYPE_SHARED;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_MEDIUM;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_SEMI_BOLD;
use windows::Win32::Graphics::DirectWrite::DWriteCreateFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteTextFormat;
use windows::Win32::Graphics::Gdi::ValidateRect;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Input::KeyboardAndMouse::TME_LEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT;
use windows::Win32::UI::Input::KeyboardAndMouse::TrackMouseEvent;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RETURN;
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
use windows::Win32::UI::WindowsAndMessaging::SetWindowTextW;
use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
use windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;
use windows::Win32::UI::WindowsAndMessaging::WM_CLOSE;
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

use super::mac_controls::BadgeKind;
use super::mac_controls::ButtonVisualState;
use super::mac_controls::SettingsPalette;
use super::mac_controls::configure_frameless_rounded_window;
use super::mac_controls::current_modifiers;
use super::mac_controls::draw_app_logo;
use super::mac_controls::draw_card_surface;
use super::mac_controls::draw_hotkey_box;
use super::mac_controls::draw_mac_switch;
use super::mac_controls::draw_row_divider;
use super::mac_controls::draw_row_meta;
use super::mac_controls::draw_segmented_language;
use super::mac_controls::draw_segmented_theme;
use super::mac_controls::draw_skeuo_button;
use super::mac_controls::draw_text;
use super::mac_controls::draw_win_caption_btn;
use super::mac_controls::make_fmt;
use super::mac_controls::shorten_path_middle;
use super::mac_controls::solid;
use super::spring::QpcClock;
use super::spring::SpringValue;
use crate::config::AppConfig;
use crate::config::HotkeySpec;
use crate::config::Language;
use crate::config::ThemeMode;
use crate::config::hotkey::is_modifier_vk;
use crate::i18n::pick;
use crate::i18n::status_hotkey_recorded;
use crate::win32::dpi::window_dpi_scale;
use crate::win32::pick_folder;

/// Posted to `app_hwnd` when onboarding finishes (`lparam = Box::into_raw(Box<AppConfig>)`).
pub const WM_WELCOME_FINISHED: u32 = WM_APP + 24;

/// Posted to `app_hwnd` when the Welcome window is destroyed.
pub const WM_WELCOME_CLOSED: u32 = WM_APP + 25;

const ANIM_TIMER_ID: usize = 1;
const LOGICAL_W: f32 = 576.0;
const LOGICAL_H: f32 = 552.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ControlHit {
    CloseBtn,
    MinimizeBtn,
    HeaderDrag,
    LangZh,
    LangEn,
    HotkeyBox,
    BrowseDir,
    ThemeLight,
    ThemeDark,
    ToggleAutoStart,
    SkipDefault,
    StartUsing,
}

fn rect_center(rc: D2D_RECT_F) -> (f32, f32) {
    ((rc.left + rc.right) * 0.5, (rc.top + rc.bottom) * 0.5)
}

/// Returns the scaled center coordinate of the Dark theme segment inside the Welcome window.
#[must_use]
pub fn theme_dark_button_center(client_w: f32, client_h: f32, scale: f32) -> (f32, f32) {
    rect_center(compute_layout(client_w, client_h, scale, Language::Zh).theme_dark)
}

/// Returns the scaled center coordinate of the English language segment inside Welcome.
#[must_use]
pub fn language_en_button_center(client_w: f32, client_h: f32, scale: f32) -> (f32, f32) {
    rect_center(compute_layout(client_w, client_h, scale, Language::Zh).lang_en)
}

/// Returns the scaled center coordinate of the primary Start button inside the Welcome window.
#[must_use]
pub fn start_button_center(client_w: f32, client_h: f32, scale: f32) -> (f32, f32) {
    rect_center(compute_layout(client_w, client_h, scale, Language::Zh).start_btn)
}

struct WelcomeState {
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
    sw_autostart: SpringValue,
    seg_theme: SpringValue,
    seg_lang: SpringValue,
    clock: QpcClock,
    timer_running: bool,
    factory: ID2D1Factory,
    rt: ID2D1HwndRenderTarget,
    stroke_round: ID2D1StrokeStyle,
    fmt_header: IDWriteTextFormat,
    fmt_hero_title: IDWriteTextFormat,
    fmt_hero_sub: IDWriteTextFormat,
    fmt_chip: IDWriteTextFormat,
    fmt_title: IDWriteTextFormat,
    fmt_sub: IDWriteTextFormat,
    fmt_keycap: IDWriteTextFormat,
    fmt_btn: IDWriteTextFormat,
    fmt_seg: IDWriteTextFormat,
    fmt_tip: IDWriteTextFormat,
}

/// Opens the first-run Welcome & Quick-Setup window.
pub fn open_welcome_window(app_hwnd: HWND, config: AppConfig) -> Result<HWND, String> {
    register_welcome_class()?;

    let mut work = RECT::default();
    // SAFETY: Queries primary monitor work area to center the Welcome window.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut work).cast()),
            Default::default(),
        );
    }

    // SAFETY: Creates the Win11 rounded frameless Welcome HWND and initializes Direct2D.
    unsafe {
        let title_w = HSTRING::from(pick(
            config.language,
            "欢迎使用 Snniip",
            "Welcome to Snniip",
        ));
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("SnniipWelcomeClass"),
            PCWSTR(title_w.as_ptr()),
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
        .map_err(|e| format!("CreateWindowExW(Welcome) failed: {e}"))?;

        configure_frameless_rounded_window(hwnd);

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
        rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);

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

        let fmt_header = make_fmt(&dwrite, 13.0 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?;
        let fmt_hero_title = make_fmt(&dwrite, 18.0 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?;
        let fmt_hero_sub = make_fmt(&dwrite, 11.5 * scale, DWRITE_FONT_WEIGHT_NORMAL, false)?;
        let fmt_chip = make_fmt(&dwrite, 10.8 * scale, DWRITE_FONT_WEIGHT_MEDIUM, true)?;
        let fmt_title = make_fmt(&dwrite, 12.8 * scale, DWRITE_FONT_WEIGHT_MEDIUM, false)?;
        let fmt_sub = make_fmt(&dwrite, 11.0 * scale, DWRITE_FONT_WEIGHT_NORMAL, false)?;
        let fmt_keycap = make_fmt(&dwrite, 11.2 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, true)?;
        let fmt_btn = make_fmt(&dwrite, 12.2 * scale, DWRITE_FONT_WEIGHT_MEDIUM, true)?;
        let fmt_seg = make_fmt(&dwrite, 11.5 * scale, DWRITE_FONT_WEIGHT_MEDIUM, true)?;
        let fmt_tip = make_fmt(&dwrite, 11.0 * scale, DWRITE_FONT_WEIGHT_NORMAL, false)?;

        let bool_val = |v: bool| if v { 1.0 } else { 0.0 };
        let theme_val = |t: ThemeMode| match t {
            ThemeMode::Light => 0.0,
            ThemeMode::Dark => 1.0,
        };
        let lang_val = |l: Language| match l {
            Language::Zh => 0.0,
            Language::En => 1.0,
        };

        let state = Box::new(WelcomeState {
            app_hwnd,
            initial: config.clone(),
            sw_autostart: SpringValue::new(bool_val(config.auto_start), 20.0, 0.005),
            seg_theme: SpringValue::new(theme_val(config.theme), 20.0, 0.005),
            seg_lang: SpringValue::new(lang_val(config.language), 20.0, 0.005),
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
            fmt_hero_title,
            fmt_hero_sub,
            fmt_chip,
            fmt_title,
            fmt_sub,
            fmt_keycap,
            fmt_btn,
            fmt_seg,
            fmt_tip,
        });
        let ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);

        let _ = (&*ptr).render();
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        Ok(hwnd)
    }
}

fn register_welcome_class() -> Result<(), String> {
    static REGISTERED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    REGISTERED
        .get_or_init(|| {
            // SAFETY: Registers `SnniipWelcomeClass` once per process.
            unsafe {
                let hinstance =
                    GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(welcome_wnd_proc),
                    hInstance: hinstance.into(),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: w!("SnniipWelcomeClass"),
                    ..Default::default()
                };
                if RegisterClassExW(&wc) == 0 {
                    return Err("RegisterClassExW(SnniipWelcomeClass) failed".to_owned());
                }
            }
            Ok(())
        })
        .clone()
}

struct LayoutRects {
    header: D2D_RECT_F,
    close_btn: D2D_RECT_F,
    min_btn: D2D_RECT_F,
    hero_logo: D2D_RECT_F,
    hero_title: D2D_RECT_F,
    hero_sub: D2D_RECT_F,
    chips: [D2D_RECT_F; 3],
    setup_card: D2D_RECT_F,
    row1: D2D_RECT_F,
    row2: D2D_RECT_F,
    row3: D2D_RECT_F,
    row4: D2D_RECT_F,
    row5: D2D_RECT_F,
    lang_track: D2D_RECT_F,
    lang_zh: D2D_RECT_F,
    lang_en: D2D_RECT_F,
    hotkey_box: D2D_RECT_F,
    browse_btn: D2D_RECT_F,
    theme_track: D2D_RECT_F,
    theme_light: D2D_RECT_F,
    theme_dark: D2D_RECT_F,
    autostart_toggle: D2D_RECT_F,
    tip_row: D2D_RECT_F,
    skip_btn: D2D_RECT_F,
    start_btn: D2D_RECT_F,
}

fn compute_layout(client_w: f32, client_h: f32, s: f32, language: Language) -> LayoutRects {
    let pad = 20.0 * s;
    let header_h = 38.0 * s;
    let header = D2D_RECT_F {
        left: 0.0,
        top: 0.0,
        right: client_w,
        bottom: header_h,
    };

    let cap_size = 24.0 * s;
    let cap_y = (header_h - cap_size) * 0.5;
    let close_btn = D2D_RECT_F {
        left: client_w - 12.0 * s - cap_size,
        top: cap_y,
        right: client_w - 12.0 * s,
        bottom: cap_y + cap_size,
    };
    let min_btn = D2D_RECT_F {
        left: close_btn.left - 4.0 * s - cap_size,
        top: cap_y,
        right: close_btn.left - 4.0 * s,
        bottom: cap_y + cap_size,
    };

    let logo_size = 46.0 * s;
    let hero_top = header_h + 10.0 * s;
    let hero_logo = D2D_RECT_F {
        left: pad + 2.0 * s,
        top: hero_top,
        right: pad + 2.0 * s + logo_size,
        bottom: hero_top + logo_size,
    };
    let text_x = hero_logo.right + 14.0 * s;
    let hero_title = D2D_RECT_F {
        left: text_x,
        top: hero_top + 1.0 * s,
        right: client_w - pad,
        bottom: hero_top + 25.0 * s,
    };
    let hero_sub = D2D_RECT_F {
        left: text_x,
        top: hero_top + 25.0 * s,
        right: client_w - pad,
        bottom: hero_top + 45.0 * s,
    };

    let chip_top = hero_logo.bottom + 14.0 * s;
    let chip_h = 24.0 * s;
    let chip_gap = 8.0 * s;
    let chip_widths = match language {
        Language::Zh => [118.0 * s, 114.0 * s, 114.0 * s],
        Language::En => [150.0 * s, 122.0 * s, 98.0 * s],
    };
    let mut cx = pad;
    let mut chips = [D2D_RECT_F::default(); 3];
    for (idx, w) in chip_widths.iter().enumerate() {
        chips[idx] = D2D_RECT_F {
            left: cx,
            top: chip_top,
            right: cx + *w,
            bottom: chip_top + chip_h,
        };
        cx += *w + chip_gap;
    }

    let card_l = pad;
    let card_r = client_w - pad;
    let row_h = 56.0 * s;
    let card_top = chip_top + chip_h + 14.0 * s;

    let row1 = D2D_RECT_F {
        left: card_l,
        top: card_top,
        right: card_r,
        bottom: card_top + row_h,
    };
    let row2 = D2D_RECT_F {
        left: card_l,
        top: row1.bottom,
        right: card_r,
        bottom: row1.bottom + row_h,
    };
    let row3 = D2D_RECT_F {
        left: card_l,
        top: row2.bottom,
        right: card_r,
        bottom: row2.bottom + row_h,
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
    let setup_card = D2D_RECT_F {
        left: card_l,
        top: card_top,
        right: card_r,
        bottom: row5.bottom,
    };

    let track_w = 186.0 * s;
    let track_h = 30.0 * s;
    let mk_seg = |row: D2D_RECT_F| {
        let track = D2D_RECT_F {
            left: card_r - 14.0 * s - track_w,
            top: (row.top + row.bottom - track_h) * 0.5,
            right: card_r - 14.0 * s,
            bottom: (row.top + row.bottom + track_h) * 0.5,
        };
        let mid_x = (track.left + track.right) * 0.5;
        let left = D2D_RECT_F {
            left: track.left + 2.5 * s,
            top: track.top + 2.5 * s,
            right: mid_x - 1.0 * s,
            bottom: track.bottom - 2.5 * s,
        };
        let right = D2D_RECT_F {
            left: mid_x + 1.0 * s,
            top: track.top + 2.5 * s,
            right: track.right - 2.5 * s,
            bottom: track.bottom - 2.5 * s,
        };
        (track, left, right)
    };
    let (lang_track, lang_zh, lang_en) = mk_seg(row1);

    let hotkey_box = D2D_RECT_F {
        left: card_r - 196.0 * s,
        top: row2.top + 13.0 * s,
        right: card_r - 14.0 * s,
        bottom: row2.bottom - 13.0 * s,
    };
    let browse_btn = D2D_RECT_F {
        left: card_r - 86.0 * s,
        top: row3.top + 14.0 * s,
        right: card_r - 14.0 * s,
        bottom: row3.bottom - 14.0 * s,
    };
    let (theme_track, theme_light, theme_dark) = mk_seg(row4);

    let toggle_w = 40.0 * s;
    let toggle_h = 22.0 * s;
    let autostart_toggle = D2D_RECT_F {
        left: card_r - 14.0 * s - toggle_w,
        top: (row5.top + row5.bottom - toggle_h) * 0.5,
        right: card_r - 14.0 * s,
        bottom: (row5.top + row5.bottom + toggle_h) * 0.5,
    };

    let tip_row = D2D_RECT_F {
        left: card_l + 2.0 * s,
        top: setup_card.bottom + 10.0 * s,
        right: card_r,
        bottom: setup_card.bottom + 30.0 * s,
    };

    let btn_bot = client_h - 18.0 * s;
    let btn_top = btn_bot - 32.0 * s;
    let start_w = match language {
        Language::Zh => 134.0 * s,
        Language::En => 122.0 * s,
    };
    let skip_w = match language {
        Language::Zh => 112.0 * s,
        Language::En => 136.0 * s,
    };
    let start_btn = D2D_RECT_F {
        left: card_r - start_w,
        top: btn_top,
        right: card_r,
        bottom: btn_bot,
    };
    let skip_btn = D2D_RECT_F {
        left: start_btn.left - skip_w - 10.0 * s,
        top: btn_top,
        right: start_btn.left - 10.0 * s,
        bottom: btn_bot,
    };

    LayoutRects {
        header,
        close_btn,
        min_btn,
        hero_logo,
        hero_title,
        hero_sub,
        chips,
        setup_card,
        row1,
        row2,
        row3,
        row4,
        row5,
        lang_track,
        lang_zh,
        lang_en,
        hotkey_box,
        browse_btn,
        theme_track,
        theme_light,
        theme_dark,
        autostart_toggle,
        tip_row,
        skip_btn,
        start_btn,
    }
}

impl WelcomeState {
    fn layout(&self) -> LayoutRects {
        compute_layout(
            self.client_w,
            self.client_h,
            self.scale,
            self.draft.language,
        )
    }

    fn hit_test(&self, px: f32, py: f32) -> Option<ControlHit> {
        let r = self.layout();
        let in_rc =
            |rc: D2D_RECT_F| px >= rc.left && px <= rc.right && py >= rc.top && py <= rc.bottom;

        if in_rc(r.close_btn) {
            Some(ControlHit::CloseBtn)
        } else if in_rc(r.min_btn) {
            Some(ControlHit::MinimizeBtn)
        } else if in_rc(r.header) {
            Some(ControlHit::HeaderDrag)
        } else if in_rc(r.lang_zh) {
            Some(ControlHit::LangZh)
        } else if in_rc(r.lang_en) {
            Some(ControlHit::LangEn)
        } else if in_rc(r.hotkey_box) {
            Some(ControlHit::HotkeyBox)
        } else if in_rc(r.browse_btn) {
            Some(ControlHit::BrowseDir)
        } else if in_rc(r.theme_light) {
            Some(ControlHit::ThemeLight)
        } else if in_rc(r.theme_dark) {
            Some(ControlHit::ThemeDark)
        } else if in_rc(r.autostart_toggle) || in_rc(r.row5) {
            Some(ControlHit::ToggleAutoStart)
        } else if in_rc(r.skip_btn) {
            Some(ControlHit::SkipDefault)
        } else if in_rc(r.start_btn) {
            Some(ControlHit::StartUsing)
        } else {
            None
        }
    }

    fn btn_state(&self, hit: ControlHit) -> ButtonVisualState {
        if self.pressed == Some(hit) {
            ButtonVisualState::Pressed
        } else if self.hovered == Some(hit) {
            ButtonVisualState::Hovered
        } else {
            ButtonVisualState::Normal
        }
    }

    fn sync_spring_targets(&mut self, hwnd: HWND) {
        self.sw_autostart
            .set_target(if self.draft.auto_start { 1.0 } else { 0.0 });
        self.seg_theme.set_target(match self.draft.theme {
            ThemeMode::Light => 0.0,
            ThemeMode::Dark => 1.0,
        });
        self.seg_lang.set_target(match self.draft.language {
            Language::Zh => 0.0,
            Language::En => 1.0,
        });
        self.clock = QpcClock::new();
        if !self.timer_running {
            self.timer_running = true;
            // SAFETY: Starts 60fps animation timer for spring toggle/switcher feedback.
            unsafe {
                let _ = SetTimer(Some(hwnd), ANIM_TIMER_ID, 16, None);
            }
        }
    }

    fn finish_with(&self, hwnd: HWND, mut cfg: AppConfig) {
        cfg.onboarding_completed = true;
        let boxed = Box::into_raw(Box::new(cfg));
        // SAFETY: Delivers finished onboarding config back to host window and destroys Welcome HWND.
        unsafe {
            let _ = PostMessageW(
                Some(self.app_hwnd),
                WM_WELCOME_FINISHED,
                WPARAM(0),
                LPARAM(boxed as isize),
            );
            let _ = DestroyWindow(hwnd);
        }
    }

    fn render(&self) -> Result<(), String> {
        let lang = self.draft.language;
        let s = self.scale;
        let p = SettingsPalette::for_mode(self.draft.theme);
        let rects = self.layout();

        // SAFETY: Draws unified micro-skeuomorphic Welcome UI within active Direct2D target.
        unsafe {
            self.rt.BeginDraw();
            self.rt.Clear(Some(&p.win_bg));

            let br_text = solid(&self.rt, p.text_primary)?;
            let br_sub = solid(&self.rt, p.text_secondary)?;
            let br_card = solid(&self.rt, p.card_bg)?;
            let br_shadow = solid(&self.rt, p.card_shadow)?;
            let br_border = solid(&self.rt, p.card_border)?;
            let br_hi = solid(&self.rt, p.card_highlight)?;
            let br_div = solid(&self.rt, p.divider)?;
            let br_accent = solid(&self.rt, p.accent)?;
            let br_accent_soft = solid(&self.rt, p.accent_soft)?;
            let br_white = solid(&self.rt, p.white)?;
            let br_track = solid(&self.rt, p.track_bg)?;
            let br_track_bd = solid(&self.rt, p.track_border)?;
            let br_switch_off = solid(&self.rt, p.switch_off)?;

            // Slim integrated header directly on unified surface.
            let pad = 20.0 * s;
            draw_text(
                &self.rt,
                &self.fmt_header,
                &br_sub,
                D2D_RECT_F {
                    left: pad + 2.0 * s,
                    top: 0.0,
                    right: pad + 180.0 * s,
                    bottom: rects.header.bottom,
                },
                pick(lang, "首次使用向导", "First-Run Setup"),
            );
            draw_win_caption_btn(
                &self.rt,
                &self.stroke_round,
                rects.min_btn,
                false,
                self.btn_state(ControlHit::MinimizeBtn),
                &p,
                s,
            );
            draw_win_caption_btn(
                &self.rt,
                &self.stroke_round,
                rects.close_btn,
                true,
                self.btn_state(ControlHit::CloseBtn),
                &p,
                s,
            );

            // Hero section: 46x46 viewfinder icon + crisp welcome header.
            draw_app_logo(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                rects.hero_logo,
                s,
            )?;
            draw_text(
                &self.rt,
                &self.fmt_hero_title,
                &br_text,
                rects.hero_title,
                pick(lang, "欢迎使用 Snniip", "Welcome to Snniip"),
            );
            draw_text(
                &self.rt,
                &self.fmt_hero_sub,
                &br_sub,
                rects.hero_sub,
                pick(
                    lang,
                    "极速响应 · Win11 原生硬加速 · 后台空闲仅约 0.1 MB 驻留",
                    "Instant capture · Hardware accelerated · ~0.1 MB idle footprint",
                ),
            );

            // Compact feature highlight chips.
            let chip_labels = match lang {
                Language::Zh => ["Win11 圆角自适应", "轻量标注重绘", "即时桌面贴图"],
                Language::En => ["Win11 Rounded Corners", "Fast Annotations", "Desktop Pin"],
            };
            for (chip_rc, label) in rects.chips.iter().zip(chip_labels.iter()) {
                draw_feature_chip(
                    &self.rt,
                    &self.fmt_chip,
                    *chip_rc,
                    label,
                    &br_accent_soft,
                    &br_border,
                    &br_accent,
                    s,
                );
            }

            // Unified 5-row quick setup card.
            draw_card_surface(
                &self.rt,
                rects.setup_card,
                12.0 * s,
                &br_shadow,
                &br_card,
                &br_border,
                &br_hi,
                s,
            );
            let div_indent = pad + 50.0 * s;
            draw_row_divider(&self.rt, rects.row1, div_indent, &br_div, s);
            draw_row_divider(&self.rt, rects.row2, div_indent, &br_div, s);
            draw_row_divider(&self.rt, rects.row3, div_indent, &br_div, s);
            draw_row_divider(&self.rt, rects.row4, div_indent, &br_div, s);

            // Row 1: Interface Language (first row so any user can switch immediately).
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row1,
                BadgeKind::Language,
                pick(lang, "界面语言", "Language"),
                pick(
                    lang,
                    "切换界面语言 · Switch UI language",
                    "Choose display language for menus, tooltips, and UI",
                ),
                rects.lang_track.left - 14.0 * s,
                s,
            )?;
            draw_segmented_language(
                &self.rt,
                &self.fmt_seg,
                rects.lang_track,
                rects.lang_zh,
                rects.lang_en,
                lang,
                self.seg_lang.value,
                &p,
                &br_track,
                &br_track_bd,
                &br_text,
                &br_sub,
                s,
            )?;

            // Row 2: Hotkey.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row2,
                BadgeKind::Hotkey,
                pick(lang, "全局截图快捷键", "Global Capture Shortcut"),
                if self.recording_hotkey {
                    pick(
                        lang,
                        "请按下修饰键 + 主键，按 Esc 取消",
                        "Press modifier + key, Esc to cancel",
                    )
                } else {
                    pick(
                        lang,
                        "点击右侧键帽可改为顺手的组合键",
                        "Click the keycaps to assign a custom shortcut",
                    )
                },
                rects.hotkey_box.left - 12.0 * s,
                s,
            )?;
            let hk_label = self.draft.hotkey.to_string();
            draw_hotkey_box(
                &self.rt,
                &self.fmt_keycap,
                rects.hotkey_box,
                &hk_label,
                self.recording_hotkey,
                self.hovered == Some(ControlHit::HotkeyBox),
                lang,
                &p,
                &br_accent,
                &br_text,
                &br_sub,
                s,
            )?;

            // Row 3: Default save directory.
            let path_sub = shorten_path_middle(&self.draft.save_dir.to_string_lossy(), 42);
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row3,
                BadgeKind::Folder,
                pick(lang, "默认保存目录", "Default Save Folder"),
                &path_sub,
                rects.browse_btn.left - 12.0 * s,
                s,
            )?;
            draw_skeuo_button(
                &self.rt,
                &self.fmt_btn,
                rects.browse_btn,
                pick(lang, "更改...", "Browse..."),
                self.btn_state(ControlHit::BrowseDir),
                false,
                &p,
                &br_text,
                s,
            )?;

            // Row 4: Theme appearance.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row4,
                BadgeKind::Appearance,
                pick(lang, "界面风格", "Appearance"),
                pick(
                    lang,
                    "可随时在托盘菜单打开设置进行切换",
                    "Can also be changed anytime in Settings",
                ),
                rects.theme_track.left - 14.0 * s,
                s,
            )?;
            draw_segmented_theme(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_seg,
                rects.theme_track,
                rects.theme_light,
                rects.theme_dark,
                self.draft.theme,
                lang,
                self.seg_theme.value,
                &p,
                &br_track,
                &br_track_bd,
                &br_text,
                &br_sub,
                s,
            )?;

            // Row 5: Auto start.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row5,
                BadgeKind::AutoStart,
                pick(lang, "开机自动启动", "Launch at Startup"),
                pick(
                    lang,
                    "随系统静默驻留托盘，不打扰日常使用",
                    "Stay silently in tray on sign-in with zero clutter",
                ),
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

            // Tip / status indicator strip.
            let tip_dot = D2D1_ELLIPSE {
                point: Vector2 {
                    X: rects.tip_row.left + 4.0 * s,
                    Y: (rects.tip_row.top + rects.tip_row.bottom) * 0.5,
                },
                radiusX: 3.0 * s,
                radiusY: 3.0 * s,
            };
            self.rt.FillEllipse(&tip_dot, &br_accent);
            let default_tip = pick(
                lang,
                "提示：右键系统托盘图标随时打开「设置」，截图中按 Esc 可快速退出。",
                "Tip: Right-click the tray icon anytime to open Settings; press Esc to cancel capture.",
            );
            let tip_msg = self.status_note.as_deref().unwrap_or(default_tip);
            draw_text(
                &self.rt,
                &self.fmt_tip,
                &br_sub,
                D2D_RECT_F {
                    left: rects.tip_row.left + 12.0 * s,
                    top: rects.tip_row.top,
                    right: rects.tip_row.right,
                    bottom: rects.tip_row.bottom,
                },
                tip_msg,
            );

            // Bottom action buttons.
            draw_skeuo_button(
                &self.rt,
                &self.fmt_btn,
                rects.skip_btn,
                pick(lang, "跳过使用默认", "Skip with Defaults"),
                self.btn_state(ControlHit::SkipDefault),
                false,
                &p,
                &br_text,
                s,
            )?;
            draw_skeuo_button(
                &self.rt,
                &self.fmt_btn,
                rects.start_btn,
                pick(lang, "开始使用 Snniip", "Get Started"),
                self.btn_state(ControlHit::StartUsing),
                true,
                &p,
                &br_white,
                s,
            )?;

            let _ = self.rt.EndDraw(None, None);
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_feature_chip(
    rt: &ID2D1HwndRenderTarget,
    fmt: &IDWriteTextFormat,
    rect: D2D_RECT_F,
    label: &str,
    bg: &ID2D1SolidColorBrush,
    border: &ID2D1SolidColorBrush,
    fg: &ID2D1SolidColorBrush,
    s: f32,
) {
    let r = (rect.bottom - rect.top) * 0.5;
    let rr = D2D1_ROUNDED_RECT {
        rect,
        radiusX: r,
        radiusY: r,
    };
    // SAFETY: Called within active `BeginDraw` / `EndDraw`.
    unsafe {
        rt.FillRoundedRectangle(&rr, bg);
        rt.DrawRoundedRectangle(&rr, border, 1.0, None);
        draw_text(rt, fmt, fg, rect, label);
    }
    let _ = s;
}

unsafe extern "system" fn welcome_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: Dispatches Win32 window messages with `GWLP_USERDATA` pointing to `WelcomeState`.
    unsafe {
        if msg == WM_NCCREATE {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            if !cs.lpCreateParams.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            }
            return LRESULT(1);
        }

        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WelcomeState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &mut *ptr;

        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let _ = state.render();
                let _ = ValidateRect(Some(hwnd), None);
                LRESULT(0)
            }
            WM_TIMER => {
                let dt = state.clock.tick_dt();
                let a1 = state.sw_autostart.step(dt);
                let a2 = state.seg_theme.step(dt);
                let a3 = state.seg_lang.step(dt);
                let _ = state.render();
                if !a1 && !a2 && !a3 {
                    state.timer_running = false;
                    let _ = KillTimer(Some(hwnd), ANIM_TIMER_ID);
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
                    if TrackMouseEvent(&raw mut tme).is_ok() {
                        state.tracking_mouse = true;
                    }
                }
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let hit = state.hit_test(px, py);
                let hand = !matches!(hit, None | Some(ControlHit::HeaderDrag));
                let cursor_id = if hand { IDC_HAND } else { IDC_ARROW };
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    let _ = SetCursor(Some(cur));
                }
                if state.hovered != hit {
                    state.hovered = hit;
                    let _ = state.render();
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
                        Some(lparam),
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
                let hit = state.hit_test(px, py);
                let was_pressed = state.pressed.take();
                if let Some(target) = hit
                    && was_pressed == Some(target)
                {
                    if target != ControlHit::HotkeyBox {
                        state.recording_hotkey = false;
                    }
                    match target {
                        ControlHit::CloseBtn => {
                            state.finish_with(hwnd, state.initial.clone());
                            return LRESULT(0);
                        }
                        ControlHit::MinimizeBtn => {
                            let _ = ShowWindow(hwnd, SW_MINIMIZE);
                            return LRESULT(0);
                        }
                        ControlHit::HeaderDrag => {}
                        ControlHit::LangZh => {
                            state.draft.language = Language::Zh;
                            state.status_note = None;
                            let title_w = HSTRING::from("欢迎使用 Snniip");
                            let _ = SetWindowTextW(hwnd, PCWSTR(title_w.as_ptr()));
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::LangEn => {
                            state.draft.language = Language::En;
                            state.status_note = None;
                            let title_w = HSTRING::from("Welcome to Snniip");
                            let _ = SetWindowTextW(hwnd, PCWSTR(title_w.as_ptr()));
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::HotkeyBox => {
                            state.recording_hotkey = !state.recording_hotkey;
                            state.status_note = if state.recording_hotkey {
                                Some(
                                    pick(
                                        state.draft.language,
                                        "请按下新截图快捷键（例如 Alt+A）",
                                        "Press a new shortcut (e.g. Alt+A)",
                                    )
                                    .to_owned(),
                                )
                            } else {
                                None
                            };
                        }
                        ControlHit::BrowseDir => {
                            if let Ok(Some(chosen)) =
                                pick_folder(hwnd, &state.draft.save_dir, state.draft.language)
                            {
                                state.draft.save_dir = chosen;
                                state.status_note = Some(
                                    pick(
                                        state.draft.language,
                                        "已选择新的默认保存目录",
                                        "Default save folder updated",
                                    )
                                    .to_owned(),
                                );
                            }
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
                        ControlHit::SkipDefault => {
                            state.finish_with(hwnd, state.initial.clone());
                            return LRESULT(0);
                        }
                        ControlHit::StartUsing => {
                            state.finish_with(hwnd, state.draft.clone());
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
                        state.status_note =
                            Some(status_hotkey_recorded(state.draft.language, spec));
                    } else {
                        state.status_note = Some(
                            pick(
                                state.draft.language,
                                "请包含 Ctrl / Alt / Shift / Win 修饰键",
                                "Include Ctrl, Alt, Shift, or Win modifier",
                            )
                            .to_owned(),
                        );
                    }
                    let _ = state.render();
                    return LRESULT(0);
                }
                if vk == u32::from(VK_ESCAPE.0) {
                    state.finish_with(hwnd, state.initial.clone());
                    return LRESULT(0);
                }
                if vk == u32::from(VK_RETURN.0) {
                    state.finish_with(hwnd, state.draft.clone());
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CLOSE => {
                state.finish_with(hwnd, state.initial.clone());
                LRESULT(0)
            }
            WM_NCDESTROY => {
                if state.timer_running {
                    let _ = KillTimer(Some(hwnd), ANIM_TIMER_ID);
                }
                let _ = PostMessageW(
                    Some(state.app_hwnd),
                    WM_WELCOME_CLOSED,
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
