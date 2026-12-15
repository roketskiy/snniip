//! Mac-style micro-skeuomorphic Settings window rendered with Direct2D + Win11 rounded corners.

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::Direct2D::D2D1_FACTORY_TYPE_SINGLE_THREADED;
use windows::Win32::Graphics::Direct2D::D2D1_HWND_RENDER_TARGET_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_RENDER_TARGET_PROPERTIES;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::Direct2D::D2D1CreateFactory;
use windows::Win32::Graphics::Direct2D::ID2D1Factory;
use windows::Win32::Graphics::Direct2D::ID2D1HwndRenderTarget;
use windows::Win32::Graphics::DirectWrite::DWRITE_FACTORY_TYPE_SHARED;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_NORMAL;
use windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_SEMI_BOLD;
use windows::Win32::Graphics::DirectWrite::DWRITE_PARAGRAPH_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_CENTER;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING;
use windows::Win32::Graphics::DirectWrite::DWriteCreateFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteFactory;
use windows::Win32::Graphics::DirectWrite::IDWriteTextFormat;
use windows::Win32::Graphics::Dwm::DWMWA_WINDOW_CORNER_PREFERENCE;
use windows::Win32::Graphics::Dwm::DWMWCP_ROUND;
use windows::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows::Win32::Graphics::Gdi::ValidateRect;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_CONTROL;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_LWIN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU;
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
use windows::Win32::UI::WindowsAndMessaging::IDC_ARROW;
use windows::Win32::UI::WindowsAndMessaging::IDC_HAND;
use windows::Win32::UI::WindowsAndMessaging::LoadCursorW;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::Win32::UI::WindowsAndMessaging::RegisterClassExW;
use windows::Win32::UI::WindowsAndMessaging::SPI_GETWORKAREA;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;
use windows::Win32::UI::WindowsAndMessaging::SWP_NOZORDER;
use windows::Win32::UI::WindowsAndMessaging::SetCursor;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::SetWindowPos;
use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
use windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;
use windows::Win32::UI::WindowsAndMessaging::WM_ERASEBKGND;
use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCCREATE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;
use windows::Win32::UI::WindowsAndMessaging::WM_PAINT;
use windows::Win32::UI::WindowsAndMessaging::WM_SYSKEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW;
use windows::Win32::UI::WindowsAndMessaging::WS_CAPTION;
use windows::Win32::UI::WindowsAndMessaging::WS_MINIMIZEBOX;
use windows::Win32::UI::WindowsAndMessaging::WS_OVERLAPPED;
use windows::Win32::UI::WindowsAndMessaging::WS_SYSMENU;
use windows::core::HSTRING;
use windows::core::PCWSTR;
use windows::core::w;

use super::theme::MacTheme;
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ControlHit {
    HotkeyBox,
    BrowseDir,
    OpenDir,
    ToggleCorners,
    ToggleAutoSave,
    ThemeLight,
    ThemeDark,
    ToggleAutoStart,
    SaveApply,
    Cancel,
}

struct SettingsState {
    app_hwnd: HWND,
    draft: AppConfig,
    recording_hotkey: bool,
    status_note: Option<String>,
    hovered: Option<ControlHit>,
    scale: f32,
    client_w: f32,
    client_h: f32,
    rt: ID2D1HwndRenderTarget,
    fmt_title: IDWriteTextFormat,
    fmt_body: IDWriteTextFormat,
    fmt_small: IDWriteTextFormat,
    fmt_small_center: IDWriteTextFormat,
    fmt_center: IDWriteTextFormat,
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
    let win_w = 540_i32;
    let win_h = 468_i32;
    let x = work.left + ((work.right - work.left) - win_w) / 2;
    let y = work.top + ((work.bottom - work.top) - win_h) / 2;

    // SAFETY: Creates the Settings HWND, configures Win11 rounded corners, and initializes D2D render target.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("SnniipSettingsClass"),
            w!("Snniip 偏好设置"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            x,
            y,
            win_w,
            win_h,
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

        let scale = window_dpi_scale(hwnd).max(1.0);
        let scaled_w = (540.0 * scale).round() as i32;
        let scaled_h = (476.0 * scale).round() as i32;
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

        let dwrite: IDWriteFactory =
            DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).map_err(|e| format!("{e}"))?;
        let fmt_title = dwrite
            .CreateTextFormat(
                w!("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                16.0 * scale,
                w!("zh-CN"),
            )
            .map_err(|e| format!("{e}"))?;
        let fmt_body = dwrite
            .CreateTextFormat(
                w!("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                13.0 * scale,
                w!("zh-CN"),
            )
            .map_err(|e| format!("{e}"))?;
        let _ = fmt_body.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
        let _ = fmt_body.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

        let fmt_small = dwrite
            .CreateTextFormat(
                w!("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                11.5 * scale,
                w!("zh-CN"),
            )
            .map_err(|e| format!("{e}"))?;
        let _ = fmt_small.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

        let fmt_small_center = dwrite
            .CreateTextFormat(
                w!("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                11.5 * scale,
                w!("zh-CN"),
            )
            .map_err(|e| format!("{e}"))?;
        let _ = fmt_small_center.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
        let _ = fmt_small_center.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

        let fmt_center = dwrite
            .CreateTextFormat(
                w!("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                13.0 * scale,
                w!("zh-CN"),
            )
            .map_err(|e| format!("{e}"))?;
        let _ = fmt_center.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
        let _ = fmt_center.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

        let state = Box::new(SettingsState {
            app_hwnd,
            draft: config,
            recording_hotkey: false,
            status_note: None,
            hovered: None,
            scale,
            client_w: cw as f32,
            client_h: ch as f32,
            rt,
            fmt_title,
            fmt_body,
            fmt_small,
            fmt_small_center,
            fmt_center,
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
    hotkey_box: D2D_RECT_F,
    browse_btn: D2D_RECT_F,
    open_btn: D2D_RECT_F,
    corners_toggle: D2D_RECT_F,
    autosave_toggle: D2D_RECT_F,
    theme_light: D2D_RECT_F,
    theme_dark: D2D_RECT_F,
    autostart_toggle: D2D_RECT_F,
    cancel_btn: D2D_RECT_F,
    save_btn: D2D_RECT_F,
}

impl SettingsState {
    fn layout(&self) -> LayoutRects {
        let s = self.scale;
        let pad = 24.0 * s;
        let card_r = self.client_w - pad;
        let row_h = 46.0 * s;

        let y1 = 62.0 * s;
        let hotkey_box = D2D_RECT_F {
            left: card_r - 196.0 * s,
            top: y1 + 7.0 * s,
            right: card_r - 12.0 * s,
            bottom: y1 + 39.0 * s,
        };

        let y2 = y1 + row_h + 12.0 * s;
        let open_btn = D2D_RECT_F {
            left: card_r - 68.0 * s,
            top: y2 + 9.0 * s,
            right: card_r - 12.0 * s,
            bottom: y2 + 37.0 * s,
        };
        let browse_btn = D2D_RECT_F {
            left: open_btn.left - 80.0 * s,
            top: y2 + 9.0 * s,
            right: open_btn.left - 8.0 * s,
            bottom: y2 + 37.0 * s,
        };

        let y3 = y2 + row_h + 14.0 * s;
        let corners_toggle = D2D_RECT_F {
            left: card_r - 56.0 * s,
            top: y3 + 11.0 * s,
            right: card_r - 12.0 * s,
            bottom: y3 + 35.0 * s,
        };

        let y4 = y3 + row_h;
        let autosave_toggle = D2D_RECT_F {
            left: card_r - 56.0 * s,
            top: y4 + 11.0 * s,
            right: card_r - 12.0 * s,
            bottom: y4 + 35.0 * s,
        };

        let y5 = y4 + row_h;
        let theme_dark = D2D_RECT_F {
            left: card_r - 96.0 * s,
            top: y5 + 9.0 * s,
            right: card_r - 12.0 * s,
            bottom: y5 + 37.0 * s,
        };
        let theme_light = D2D_RECT_F {
            left: theme_dark.left - 90.0 * s,
            top: y5 + 9.0 * s,
            right: theme_dark.left - 6.0 * s,
            bottom: y5 + 37.0 * s,
        };

        let y6 = y5 + row_h;
        let autostart_toggle = D2D_RECT_F {
            left: card_r - 56.0 * s,
            top: y6 + 11.0 * s,
            right: card_r - 12.0 * s,
            bottom: y6 + 35.0 * s,
        };

        let btn_y = self.client_h - 54.0 * s;
        let save_btn = D2D_RECT_F {
            left: card_r - 116.0 * s,
            top: btn_y,
            right: card_r,
            bottom: btn_y + 34.0 * s,
        };
        let cancel_btn = D2D_RECT_F {
            left: save_btn.left - 92.0 * s,
            top: btn_y,
            right: save_btn.left - 10.0 * s,
            bottom: btn_y + 34.0 * s,
        };

        LayoutRects {
            hotkey_box,
            browse_btn,
            open_btn,
            corners_toggle,
            autosave_toggle,
            theme_light,
            theme_dark,
            autostart_toggle,
            cancel_btn,
            save_btn,
        }
    }

    fn hit_test(&self, px: f32, py: f32) -> Option<ControlHit> {
        let r = self.layout();
        let in_rc =
            |rc: D2D_RECT_F| px >= rc.left && px <= rc.right && py >= rc.top && py <= rc.bottom;
        if in_rc(r.hotkey_box) {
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
        } else if in_rc(r.save_btn) {
            Some(ControlHit::SaveApply)
        } else if in_rc(r.cancel_btn) {
            Some(ControlHit::Cancel)
        } else {
            None
        }
    }

    fn render(&self) -> Result<(), String> {
        let theme = MacTheme::for_mode(self.draft.theme);
        let s = self.scale;
        let rects = self.layout();
        let pad = 24.0 * s;

        let (win_bg, card_bg, ctrl_bg) = match self.draft.theme {
            ThemeMode::Light => (
                D2D1_COLOR_F {
                    r: 0.945,
                    g: 0.953,
                    b: 0.969,
                    a: 1.0,
                },
                D2D1_COLOR_F {
                    r: 0.985,
                    g: 0.988,
                    b: 0.996,
                    a: 1.0,
                },
                D2D1_COLOR_F {
                    r: 0.91,
                    g: 0.925,
                    b: 0.95,
                    a: 1.0,
                },
            ),
            ThemeMode::Dark => (
                D2D1_COLOR_F {
                    r: 0.11,
                    g: 0.118,
                    b: 0.14,
                    a: 1.0,
                },
                D2D1_COLOR_F {
                    r: 0.16,
                    g: 0.17,
                    b: 0.20,
                    a: 1.0,
                },
                D2D1_COLOR_F {
                    r: 0.22,
                    g: 0.235,
                    b: 0.27,
                    a: 1.0,
                },
            ),
        };

        // SAFETY: Renders the settings interface on `self.rt` within `BeginDraw` / `EndDraw`.
        unsafe {
            self.rt.BeginDraw();
            self.rt.Clear(Some(&win_bg));

            let fg = self
                .rt
                .CreateSolidColorBrush(&theme.icon_primary.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let muted = self
                .rt
                .CreateSolidColorBrush(&theme.icon_muted.with_alpha(0.9), None)
                .map_err(|e| format!("{e}"))?;
            let card_br = self
                .rt
                .CreateSolidColorBrush(&card_bg, None)
                .map_err(|e| format!("{e}"))?;
            let border_br = self
                .rt
                .CreateSolidColorBrush(&theme.glass_border.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let ctrl_br = self
                .rt
                .CreateSolidColorBrush(&ctrl_bg, None)
                .map_err(|e| format!("{e}"))?;
            let accent_br = self
                .rt
                .CreateSolidColorBrush(&theme.accent.to_d2d(), None)
                .map_err(|e| format!("{e}"))?;
            let white_br = self
                .rt
                .CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 1.0,
                    },
                    None,
                )
                .map_err(|e| format!("{e}"))?;

            // Header title.
            let title_w: Vec<u16> = "Snniip 偏好设置".encode_utf16().collect();
            self.rt.DrawText(
                &title_w,
                &self.fmt_title,
                &D2D_RECT_F {
                    left: pad,
                    top: 18.0 * s,
                    right: self.client_w - pad,
                    bottom: 48.0 * s,
                },
                &fg,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );

            // Top card: Hotkey + Save folder.
            let top_card = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: pad,
                    top: 58.0 * s,
                    right: self.client_w - pad,
                    bottom: 164.0 * s,
                },
                radiusX: 12.0 * s,
                radiusY: 12.0 * s,
            };
            self.rt.FillRoundedRectangle(&top_card, &card_br);
            self.rt
                .DrawRoundedRectangle(&top_card, &border_br, 1.0, None);

            draw_label(
                &self.rt,
                &self.fmt_body,
                &fg,
                pad + 14.0 * s,
                62.0 * s,
                260.0 * s,
                108.0 * s,
                "全局截图快捷键",
            );
            let hk_rr = D2D1_ROUNDED_RECT {
                rect: rects.hotkey_box,
                radiusX: 8.0 * s,
                radiusY: 8.0 * s,
            };
            self.rt.FillRoundedRectangle(&hk_rr, &ctrl_br);
            let hk_border = if self.recording_hotkey {
                &accent_br
            } else {
                &border_br
            };
            self.rt.DrawRoundedRectangle(
                &hk_rr,
                hk_border,
                if self.recording_hotkey { 1.8 } else { 1.0 },
                None,
            );
            let hk_text = if self.recording_hotkey {
                "请按下组合键...".to_owned()
            } else {
                self.draft.hotkey.to_string()
            };
            draw_centered(
                &self.rt,
                &self.fmt_center,
                if self.recording_hotkey {
                    &accent_br
                } else {
                    &fg
                },
                rects.hotkey_box,
                &hk_text,
            );

            let path_display = shorten_path(&self.draft.save_dir.to_string_lossy(), 28);
            draw_label(
                &self.rt,
                &self.fmt_body,
                &fg,
                pad + 14.0 * s,
                114.0 * s,
                150.0 * s,
                142.0 * s,
                "默认保存目录",
            );
            draw_label(
                &self.rt,
                &self.fmt_small,
                &muted,
                pad + 14.0 * s,
                136.0 * s,
                rects.browse_btn.left - 8.0 * s,
                160.0 * s,
                &path_display,
            );

            draw_pill_btn(
                &self.rt,
                &self.fmt_small_center,
                &ctrl_br,
                &border_br,
                &fg,
                rects.browse_btn,
                8.0 * s,
                "选择...",
                self.hovered == Some(ControlHit::BrowseDir),
                &accent_br,
            );
            draw_pill_btn(
                &self.rt,
                &self.fmt_small_center,
                &ctrl_br,
                &border_br,
                &fg,
                rects.open_btn,
                8.0 * s,
                "打开",
                self.hovered == Some(ControlHit::OpenDir),
                &accent_br,
            );

            // Second card: Behavior & Appearance.
            let bot_card = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: pad,
                    top: 178.0 * s,
                    right: self.client_w - pad,
                    bottom: 364.0 * s,
                },
                radiusX: 12.0 * s,
                radiusY: 12.0 * s,
            };
            self.rt.FillRoundedRectangle(&bot_card, &card_br);
            self.rt
                .DrawRoundedRectangle(&bot_card, &border_br, 1.0, None);

            draw_label(
                &self.rt,
                &self.fmt_body,
                &fg,
                pad + 14.0 * s,
                178.0 * s,
                380.0 * s,
                224.0 * s,
                "选中窗口时自动适应 Win11 圆角",
            );
            draw_mac_switch(
                &self.rt,
                rects.corners_toggle,
                self.draft.adapt_window_corners,
                &accent_br,
                &ctrl_br,
                &white_br,
            );

            draw_label(
                &self.rt,
                &self.fmt_body,
                &fg,
                pad + 14.0 * s,
                224.0 * s,
                380.0 * s,
                270.0 * s,
                "复制截图时同时保存到默认目录",
            );
            draw_mac_switch(
                &self.rt,
                rects.autosave_toggle,
                self.draft.auto_save_on_copy,
                &accent_br,
                &ctrl_br,
                &white_br,
            );

            draw_label(
                &self.rt,
                &self.fmt_body,
                &fg,
                pad + 14.0 * s,
                270.0 * s,
                280.0 * s,
                316.0 * s,
                "界面风格",
            );
            let light_active = self.draft.theme == ThemeMode::Light;
            draw_pill_btn(
                &self.rt,
                &self.fmt_small_center,
                if light_active { &accent_br } else { &ctrl_br },
                &border_br,
                if light_active { &white_br } else { &fg },
                rects.theme_light,
                8.0 * s,
                "浅色陶瓷",
                self.hovered == Some(ControlHit::ThemeLight),
                &accent_br,
            );
            draw_pill_btn(
                &self.rt,
                &self.fmt_small_center,
                if !light_active { &accent_br } else { &ctrl_br },
                &border_br,
                if !light_active { &white_br } else { &fg },
                rects.theme_dark,
                8.0 * s,
                "深色毛玻璃",
                self.hovered == Some(ControlHit::ThemeDark),
                &accent_br,
            );

            draw_label(
                &self.rt,
                &self.fmt_body,
                &fg,
                pad + 14.0 * s,
                316.0 * s,
                380.0 * s,
                362.0 * s,
                "开机自动启动 Snniip",
            );
            draw_mac_switch(
                &self.rt,
                rects.autostart_toggle,
                self.draft.auto_start,
                &accent_br,
                &ctrl_br,
                &white_br,
            );

            if let Some(ref note) = self.status_note {
                draw_label(
                    &self.rt,
                    &self.fmt_small,
                    &accent_br,
                    pad,
                    self.client_h - 52.0 * s,
                    rects.cancel_btn.left - 8.0 * s,
                    self.client_h - 20.0 * s,
                    note,
                );
            }

            draw_pill_btn(
                &self.rt,
                &self.fmt_center,
                &ctrl_br,
                &border_br,
                &fg,
                rects.cancel_btn,
                9.0 * s,
                "取消",
                self.hovered == Some(ControlHit::Cancel),
                &accent_br,
            );
            draw_pill_btn(
                &self.rt,
                &self.fmt_center,
                &accent_br,
                &accent_br,
                &white_br,
                rects.save_btn,
                9.0 * s,
                "保存并应用",
                self.hovered == Some(ControlHit::SaveApply),
                &accent_br,
            );

            let _ = self.rt.EndDraw(None, None);
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_label(
    rt: &ID2D1HwndRenderTarget,
    fmt: &IDWriteTextFormat,
    brush: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    text: &str,
) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
    unsafe {
        rt.DrawText(
            &wide,
            fmt,
            &D2D_RECT_F {
                left,
                top,
                right,
                bottom,
            },
            brush,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}

unsafe fn draw_centered(
    rt: &ID2D1HwndRenderTarget,
    fmt: &IDWriteTextFormat,
    brush: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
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
unsafe fn draw_pill_btn(
    rt: &ID2D1HwndRenderTarget,
    fmt: &IDWriteTextFormat,
    fill: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    border: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    fg: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    rect: D2D_RECT_F,
    radius: f32,
    text: &str,
    hovered: bool,
    hover_border: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
) {
    let rr = D2D1_ROUNDED_RECT {
        rect,
        radiusX: radius,
        radiusY: radius,
    };
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
    unsafe {
        rt.FillRoundedRectangle(&rr, fill);
        rt.DrawRoundedRectangle(&rr, if hovered { hover_border } else { border }, 1.1, None);
        draw_centered(rt, fmt, fg, rect, text);
    }
}

unsafe fn draw_mac_switch(
    rt: &ID2D1HwndRenderTarget,
    rect: D2D_RECT_F,
    on: bool,
    accent: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    off_bg: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    knob: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
) {
    let h = rect.bottom - rect.top;
    let r = h * 0.5;
    let rr = D2D1_ROUNDED_RECT {
        rect,
        radiusX: r,
        radiusY: r,
    };
    // SAFETY: Called within active `BeginDraw`/`EndDraw`.
    unsafe {
        rt.FillRoundedRectangle(&rr, if on { accent } else { off_bg });
        let knob_r = r - 2.5;
        let cx = if on { rect.right - r } else { rect.left + r };
        let cy = (rect.top + rect.bottom) * 0.5;
        let e = D2D1_ELLIPSE {
            point: windows_numerics::Vector2 { X: cx, Y: cy },
            radiusX: knob_r,
            radiusY: knob_r,
        };
        rt.FillEllipse(&e, knob);
    }
}

fn shorten_path(path: &str, max_chars: usize) -> String {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= max_chars {
        return path.to_owned();
    }
    let tail: String = chars[chars.len() - (max_chars - 3)..].iter().collect();
    format!("...{tail}")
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
            WM_MOUSEMOVE => {
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let hit = state.hit_test(px, py);
                if hit != state.hovered {
                    state.hovered = hit;
                    let _ = state.render();
                }
                let cursor_id = if hit.is_some() { IDC_HAND } else { IDC_ARROW };
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    let _ = SetCursor(Some(cur));
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                if let Some(hit) = state.hit_test(px, py) {
                    match hit {
                        ControlHit::HotkeyBox => {
                            state.recording_hotkey = !state.recording_hotkey;
                            state.status_note = if state.recording_hotkey {
                                Some("请按下新快捷键（Esc 取消）".to_owned())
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
                        }
                        ControlHit::ToggleAutoSave => {
                            state.draft.auto_save_on_copy = !state.draft.auto_save_on_copy;
                        }
                        ControlHit::ThemeLight => {
                            state.draft.theme = ThemeMode::Light;
                        }
                        ControlHit::ThemeDark => {
                            state.draft.theme = ThemeMode::Dark;
                        }
                        ControlHit::ToggleAutoStart => {
                            state.draft.auto_start = !state.draft.auto_start;
                        }
                        ControlHit::Cancel => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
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
                    let _ = state.render();
                }
                LRESULT(0)
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                if state.recording_hotkey {
                    let vk = wparam.0 as u32;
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
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_NCDESTROY => {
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
