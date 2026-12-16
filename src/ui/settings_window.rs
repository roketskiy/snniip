//! Mac-style micro-skeuomorphic Settings window rendered with Direct2D + Win11 rounded corners.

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
use windows::Win32::Graphics::Direct2D::D2D1_STROKE_STYLE_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE;
use windows::Win32::Graphics::Direct2D::D2D1CreateFactory;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1HwndRenderTarget;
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
use windows::Win32::UI::WindowsAndMessaging::SetWindowTextW;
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

/// Posted to `app_hwnd` when the user clicks "保存并应用" (`lparam = Box::into_raw(Box<AppConfig>)`).
pub const WM_SETTINGS_SAVED: u32 = WM_APP + 22;

/// Posted to `app_hwnd` when the Settings window closes.
pub const WM_SETTINGS_CLOSED: u32 = WM_APP + 23;

const ANIM_TIMER_ID: usize = 1;
const LOGICAL_W: f32 = 584.0;
const LOGICAL_H: f32 = 500.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ControlHit {
    CloseBtn,
    MinimizeBtn,
    HeaderDrag,
    HotkeyBox,
    BrowseDir,
    OpenDir,
    ToggleCorners,
    ToggleAutoSave,
    ThemeLight,
    ThemeDark,
    LangZh,
    LangEn,
    ToggleAutoStart,
    ResetDefault,
    Cancel,
    SaveApply,
}

fn rect_center(rc: D2D_RECT_F) -> (f32, f32) {
    ((rc.left + rc.right) * 0.5, (rc.top + rc.bottom) * 0.5)
}

/// Returns the scaled center coordinate of the Cancel button inside the Settings client area.
#[must_use]
pub fn cancel_button_center(client_w: f32, client_h: f32, scale: f32) -> (f32, f32) {
    rect_center(compute_layout(client_w, client_h, scale, Language::Zh).cancel_btn)
}

/// Returns the scaled center coordinate of the Dark theme segment button inside the Settings client area.
#[must_use]
pub fn theme_dark_button_center(client_w: f32, client_h: f32, scale: f32) -> (f32, f32) {
    rect_center(compute_layout(client_w, client_h, scale, Language::Zh).theme_dark)
}

/// Returns the scaled center coordinate of the English language segment button inside Settings.
#[must_use]
pub fn language_en_button_center(client_w: f32, client_h: f32, scale: f32) -> (f32, f32) {
    rect_center(compute_layout(client_w, client_h, scale, Language::Zh).lang_en)
}

/// Returns the scaled center coordinate of the Reset Default button inside the Settings client area.
#[must_use]
pub fn reset_button_center(client_w: f32, client_h: f32, scale: f32) -> (f32, f32) {
    rect_center(compute_layout(client_w, client_h, scale, Language::Zh).reset_btn)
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
    seg_lang: SpringValue,
    clock: QpcClock,
    timer_running: bool,
    factory: ID2D1Factory,
    rt: ID2D1HwndRenderTarget,
    stroke_round: ID2D1StrokeStyle,
    fmt_header: IDWriteTextFormat,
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
        let title_w = HSTRING::from(pick(config.language, "Snniip 设置", "Snniip Settings"));
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("SnniipSettingsClass"),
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
        .map_err(|e| format!("CreateWindowExW(Settings) failed: {e}"))?;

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

        let fmt_header = make_fmt(&dwrite, 13.2 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?;
        let fmt_title = make_fmt(&dwrite, 12.8 * scale, DWRITE_FONT_WEIGHT_MEDIUM, false)?;
        let fmt_sub = make_fmt(&dwrite, 11.0 * scale, DWRITE_FONT_WEIGHT_NORMAL, false)?;
        let fmt_keycap = make_fmt(&dwrite, 11.2 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, true)?;
        let fmt_btn = make_fmt(&dwrite, 12.0 * scale, DWRITE_FONT_WEIGHT_MEDIUM, true)?;
        let fmt_seg = make_fmt(&dwrite, 11.5 * scale, DWRITE_FONT_WEIGHT_MEDIUM, true)?;
        let fmt_status = make_fmt(&dwrite, 11.2 * scale, DWRITE_FONT_WEIGHT_NORMAL, false)?;

        let bool_val = |v: bool| if v { 1.0 } else { 0.0 };
        let theme_val = |t: ThemeMode| match t {
            ThemeMode::Light => 0.0,
            ThemeMode::Dark => 1.0,
        };
        let lang_val = |l: Language| match l {
            Language::Zh => 0.0,
            Language::En => 1.0,
        };

        let state = Box::new(SettingsState {
            app_hwnd,
            initial: config.clone(),
            sw_corners: SpringValue::new(bool_val(config.adapt_window_corners), 20.0, 0.005),
            sw_autosave: SpringValue::new(bool_val(config.auto_save_on_copy), 20.0, 0.005),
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
    close_btn: D2D_RECT_F,
    min_btn: D2D_RECT_F,
    main_card: D2D_RECT_F,
    row1: D2D_RECT_F,
    row2: D2D_RECT_F,
    hotkey_box: D2D_RECT_F,
    browse_btn: D2D_RECT_F,
    open_btn: D2D_RECT_F,
    row3: D2D_RECT_F,
    row4: D2D_RECT_F,
    row5: D2D_RECT_F,
    row6: D2D_RECT_F,
    row7: D2D_RECT_F,
    corners_toggle: D2D_RECT_F,
    autosave_toggle: D2D_RECT_F,
    theme_track: D2D_RECT_F,
    theme_light: D2D_RECT_F,
    theme_dark: D2D_RECT_F,
    lang_track: D2D_RECT_F,
    lang_zh: D2D_RECT_F,
    lang_en: D2D_RECT_F,
    autostart_toggle: D2D_RECT_F,
    reset_btn: D2D_RECT_F,
    cancel_btn: D2D_RECT_F,
    save_btn: D2D_RECT_F,
}

fn compute_layout(client_w: f32, client_h: f32, s: f32, language: Language) -> LayoutRects {
    let pad = 18.0 * s;
    let header_h = 40.0 * s;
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

    let card_l = pad;
    let card_r = client_w - pad;
    let row_h = 56.0 * s;

    let card_top = header_h + 6.0 * s;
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
    let row6 = D2D_RECT_F {
        left: card_l,
        top: row5.bottom,
        right: card_r,
        bottom: row5.bottom + row_h,
    };
    let row7 = D2D_RECT_F {
        left: card_l,
        top: row6.bottom,
        right: card_r,
        bottom: row6.bottom + row_h,
    };
    let main_card = D2D_RECT_F {
        left: card_l,
        top: card_top,
        right: card_r,
        bottom: row7.bottom,
    };

    let hotkey_box = D2D_RECT_F {
        left: card_r - 196.0 * s,
        top: row1.top + 13.0 * s,
        right: card_r - 14.0 * s,
        bottom: row1.bottom - 13.0 * s,
    };

    let open_btn = D2D_RECT_F {
        left: card_r - 68.0 * s,
        top: row2.top + 14.0 * s,
        right: card_r - 14.0 * s,
        bottom: row2.bottom - 14.0 * s,
    };
    let browse_btn = D2D_RECT_F {
        left: open_btn.left - 80.0 * s,
        top: row2.top + 14.0 * s,
        right: open_btn.left - 8.0 * s,
        bottom: row2.bottom - 14.0 * s,
    };

    let toggle_w = 40.0 * s;
    let toggle_h = 22.0 * s;
    let mk_toggle = |row: D2D_RECT_F| D2D_RECT_F {
        left: card_r - 14.0 * s - toggle_w,
        top: (row.top + row.bottom - toggle_h) * 0.5,
        right: card_r - 14.0 * s,
        bottom: (row.top + row.bottom + toggle_h) * 0.5,
    };
    let corners_toggle = mk_toggle(row3);
    let autosave_toggle = mk_toggle(row4);
    let autostart_toggle = mk_toggle(row7);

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
    let (theme_track, theme_light, theme_dark) = mk_seg(row5);
    let (lang_track, lang_zh, lang_en) = mk_seg(row6);

    let btn_bot = client_h - 16.0 * s;
    let btn_top = btn_bot - 30.0 * s;
    let reset_w = match language {
        Language::Zh => 84.0 * s,
        Language::En => 116.0 * s,
    };
    let reset_btn = D2D_RECT_F {
        left: card_l,
        top: btn_top,
        right: card_l + reset_w,
        bottom: btn_bot,
    };
    let save_w = match language {
        Language::Zh => 108.0 * s,
        Language::En => 114.0 * s,
    };
    let save_btn = D2D_RECT_F {
        left: card_r - save_w,
        top: btn_top,
        right: card_r,
        bottom: btn_bot,
    };
    let cancel_btn = D2D_RECT_F {
        left: save_btn.left - 84.0 * s,
        top: btn_top,
        right: save_btn.left - 10.0 * s,
        bottom: btn_bot,
    };

    LayoutRects {
        header,
        close_btn,
        min_btn,
        main_card,
        row1,
        row2,
        hotkey_box,
        browse_btn,
        open_btn,
        row3,
        row4,
        row5,
        row6,
        row7,
        corners_toggle,
        autosave_toggle,
        theme_track,
        theme_light,
        theme_dark,
        lang_track,
        lang_zh,
        lang_en,
        autostart_toggle,
        reset_btn,
        cancel_btn,
        save_btn,
    }
}

impl SettingsState {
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
        } else if in_rc(r.lang_zh) {
            Some(ControlHit::LangZh)
        } else if in_rc(r.lang_en) {
            Some(ControlHit::LangEn)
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
            || self.draft.language != self.initial.language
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
        self.seg_lang.set_target(match self.draft.language {
            Language::Zh => 0.0,
            Language::En => 1.0,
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
        let lang = self.draft.language;
        let p = SettingsPalette::for_mode(self.draft.theme);
        let s = self.scale;
        let rects = self.layout();
        let pad = 18.0 * s;

        // SAFETY: Renders the unified Mac-style Settings UI onto `self.rt`.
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
            let br_group_div = solid(&self.rt, p.group_divider)?;
            let br_accent = solid(&self.rt, p.accent)?;
            let br_amber = solid(&self.rt, p.amber)?;
            let br_white = solid(&self.rt, p.white)?;
            let br_track = solid(&self.rt, p.track_bg)?;
            let br_track_bd = solid(&self.rt, p.track_border)?;
            let br_switch_off = solid(&self.rt, p.switch_off)?;

            // Integrated compact header (unified surface, no separate top bar band).
            let logo_size = 18.0 * s;
            let logo_rc = D2D_RECT_F {
                left: pad + 2.0 * s,
                top: (rects.header.bottom - logo_size) * 0.5,
                right: pad + 2.0 * s + logo_size,
                bottom: (rects.header.bottom + logo_size) * 0.5,
            };
            draw_app_logo(&self.rt, &self.factory, &self.stroke_round, logo_rc, s)?;
            draw_text(
                &self.rt,
                &self.fmt_header,
                &br_text,
                D2D_RECT_F {
                    left: logo_rc.right + 8.0 * s,
                    top: 0.0,
                    right: logo_rc.right + 180.0 * s,
                    bottom: rects.header.bottom,
                },
                pick(lang, "Snniip 设置", "Snniip Settings"),
            );

            // Compact top-right Windows Minimize & Close buttons.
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

            // Unified single settings panel holding all 7 settings seamlessly.
            draw_card_surface(
                &self.rt,
                rects.main_card,
                12.0 * s,
                &br_shadow,
                &br_card,
                &br_border,
                &br_hi,
                s,
            );
            let div_indent = pad + 50.0 * s;
            draw_row_divider(&self.rt, rects.row1, div_indent, &br_div, s);
            draw_row_divider(&self.rt, rects.row2, pad + 14.0 * s, &br_group_div, s);
            draw_row_divider(&self.rt, rects.row3, div_indent, &br_div, s);
            draw_row_divider(&self.rt, rects.row4, pad + 14.0 * s, &br_group_div, s);
            draw_row_divider(&self.rt, rects.row5, div_indent, &br_div, s);
            draw_row_divider(&self.rt, rects.row6, pad + 14.0 * s, &br_group_div, s);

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
                        "在任意界面按下快捷键立即开始截图",
                        "Press anywhere to start capturing immediately",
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
            draw_skeuo_button(
                &self.rt,
                &self.fmt_btn,
                rects.open_btn,
                pick(lang, "打开", "Open"),
                self.btn_state(ControlHit::OpenDir),
                false,
                &p,
                &br_text,
                s,
            )?;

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
                pick(lang, "窗口圆角自适应", "Window Corner Adaptation"),
                pick(
                    lang,
                    "选中桌面窗口时自动贴合 Win11 圆角并保留透明边缘",
                    "Snap to Win11 rounded corners with transparent edges",
                ),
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
                pick(lang, "复制时自动归档保存", "Auto-Save on Copy"),
                pick(
                    lang,
                    "复制截图到剪贴板的同时保存一份 PNG 至默认目录",
                    "Also save a PNG copy to folder when copying to clipboard",
                ),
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
                pick(lang, "界面风格", "Appearance"),
                pick(
                    lang,
                    "切换选区工具栏与设置的视觉材质",
                    "Switch visual surface for toolbar and settings",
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

            // Row 6: Language segmented control.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row6,
                BadgeKind::Language,
                pick(lang, "界面语言", "Language"),
                pick(
                    lang,
                    "切换菜单、提示与设置界面的显示语言",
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

            // Row 7: Auto start.
            draw_row_meta(
                &self.rt,
                &self.factory,
                &self.stroke_round,
                &self.fmt_title,
                &self.fmt_sub,
                &br_text,
                &br_sub,
                rects.row7,
                BadgeKind::AutoStart,
                pick(lang, "开机自动启动", "Launch at Startup"),
                pick(
                    lang,
                    "随 Windows 登录静默驻留系统托盘，随时响应快捷键",
                    "Stay silently in tray on sign-in, ready for hotkeys",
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

            // Integrated bottom actions directly on the unified surface.
            draw_skeuo_button(
                &self.rt,
                &self.fmt_btn,
                rects.reset_btn,
                pick(lang, "恢复默认", "Restore Defaults"),
                self.btn_state(ControlHit::ResetDefault),
                false,
                &p,
                &br_text,
                s,
            )?;

            // Status indicator dot + note.
            let status_text = if let Some(ref note) = self.status_note {
                Some((note.as_str(), &br_accent))
            } else if self.has_unsaved_changes() {
                Some((pick(lang, "有未保存更改", "Unsaved changes"), &br_amber))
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

            draw_skeuo_button(
                &self.rt,
                &self.fmt_btn,
                rects.cancel_btn,
                pick(lang, "取消", "Cancel"),
                self.btn_state(ControlHit::Cancel),
                false,
                &p,
                &br_text,
                s,
            )?;
            draw_skeuo_button(
                &self.rt,
                &self.fmt_btn,
                rects.save_btn,
                pick(lang, "保存并应用", "Save & Apply"),
                self.btn_state(ControlHit::SaveApply),
                true,
                &p,
                &br_white,
                s,
            )?;

            let _ = self.rt.EndDraw(None, None);
        }
        Ok(())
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
                    let m5 = state.seg_lang.step(dt);
                    let _ = state.render();
                    if !(m1 || m2 || m3 || m4 || m5) {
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
                        ControlHit::CloseBtn | ControlHit::Cancel => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                        ControlHit::MinimizeBtn => {
                            let _ = ShowWindow(hwnd, SW_MINIMIZE);
                            return LRESULT(0);
                        }
                        ControlHit::HotkeyBox => {
                            state.recording_hotkey = !state.recording_hotkey;
                            state.status_note = if state.recording_hotkey {
                                Some(
                                    pick(
                                        state.draft.language,
                                        "请按下新组合键（Esc 取消）",
                                        "Press new shortcut (Esc to cancel)",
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
                                        "已更新保存路径，点击保存生效",
                                        "Save folder updated; click Save to apply",
                                    )
                                    .to_owned(),
                                );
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
                        ControlHit::LangZh => {
                            state.draft.language = Language::Zh;
                            state.status_note = None;
                            let title_w = HSTRING::from("Snniip 设置");
                            let _ = SetWindowTextW(hwnd, PCWSTR(title_w.as_ptr()));
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::LangEn => {
                            state.draft.language = Language::En;
                            state.status_note = None;
                            let title_w = HSTRING::from("Snniip Settings");
                            let _ = SetWindowTextW(hwnd, PCWSTR(title_w.as_ptr()));
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::ToggleAutoStart => {
                            state.draft.auto_start = !state.draft.auto_start;
                            state.sync_spring_targets(hwnd);
                        }
                        ControlHit::ResetDefault => {
                            let onboarding_completed = state.initial.onboarding_completed;
                            let language = state.draft.language;
                            state.draft = AppConfig {
                                onboarding_completed,
                                ..AppConfig::default()
                            };
                            state.recording_hotkey = false;
                            state.status_note = Some(
                                pick(
                                    language,
                                    "已恢复默认配置，点击保存生效",
                                    "Defaults restored; click Save to apply",
                                )
                                .to_owned(),
                            );
                            let title_w = HSTRING::from(pick(
                                state.draft.language,
                                "Snniip 设置",
                                "Snniip Settings",
                            ));
                            let _ = SetWindowTextW(hwnd, PCWSTR(title_w.as_ptr()));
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
