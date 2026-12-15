//! Persistent background message-only controller managing tray, hotkeys, and UI lifecycles.

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
use windows::Win32::UI::WindowsAndMessaging::DispatchMessageW;
use windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA;
use windows::Win32::UI::WindowsAndMessaging::GetMessageW;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::HWND_MESSAGE;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;
use windows::Win32::UI::WindowsAndMessaging::MSG;
use windows::Win32::UI::WindowsAndMessaging::PostQuitMessage;
use windows::Win32::UI::WindowsAndMessaging::RegisterClassExW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::SetTimer;
use windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::TranslateMessage;
use windows::Win32::UI::WindowsAndMessaging::WM_HOTKEY;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDBLCLK;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;
use windows::Win32::UI::WindowsAndMessaging::WM_RBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_TIMER;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW;
use windows::core::HSTRING;
use windows::core::PCWSTR;
use windows::core::w;

use crate::capture::capture_virtual_screen;
use crate::capture::detect_windows;
use crate::config::AppConfig;
use crate::ui::overlay::OverlayOutcome;
use crate::ui::overlay::WM_OVERLAY_FINISHED;
use crate::ui::overlay::open_capture_overlay;
use crate::ui::pin_window::WM_PIN_CLOSED;
use crate::ui::pin_window::spawn_pin_window;
use crate::ui::settings_window::WM_SETTINGS_CLOSED;
use crate::ui::settings_window::WM_SETTINGS_SAVED;
use crate::ui::settings_window::open_settings_window;
use crate::ui::toast::show_capture_toast;
use crate::win32::HotkeyGuard;
use crate::win32::TrayCommand;
use crate::win32::TrayIcon;
use crate::win32::hotkey_guard::CAPTURE_HOTKEY_ID;
use crate::win32::set_auto_start;
use crate::win32::single_instance::wake_message_id;
use crate::win32::tray::WM_TRAY_ICON;
use crate::win32::virtual_screen_bounds;

const DELAY_CAPTURE_TIMER_ID: usize = 100;

struct AppState {
    config: AppConfig,
    hotkey_guard: HotkeyGuard,
    tray: TrayIcon,
    wake_msg: u32,
    overlay_hwnd: Option<HWND>,
    settings_hwnd: Option<HWND>,
    pin_hwnds: Vec<HWND>,
}

/// Starts the persistent background tray application and runs the Win32 message loop.
pub fn run_app() -> Result<(), String> {
    let config = AppConfig::load();
    let _ = set_auto_start(config.auto_start);

    // SAFETY: Registers message-only controller window class and creates `HWND_MESSAGE` host window.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(app_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: w!("SnniipAppHostClass"),
            ..Default::default()
        };
        if RegisterClassExW(&wc) == 0 {
            return Err("RegisterClassExW(SnniipAppHostClass) failed".to_owned());
        }

        let hwnd = CreateWindowExW(
            Default::default(),
            w!("SnniipAppHostClass"),
            w!("SnniipHost"),
            Default::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(hinstance.into()),
            None,
        )
        .map_err(|e| format!("CreateWindowExW(HWND_MESSAGE) failed: {e}"))?;

        let mut hotkey_guard = HotkeyGuard::new(hwnd, CAPTURE_HOTKEY_ID);
        let _ = hotkey_guard.register(config.hotkey);

        let hk_label = config.hotkey.to_string();
        let tray = TrayIcon::create(hwnd, &hk_label)?;
        let wake_msg = wake_message_id();

        let state = Box::new(AppState {
            config,
            hotkey_guard,
            tray,
            wake_msg,
            overlay_hwnd: None,
            settings_hwnd: None,
            pin_hwnds: Vec::new(),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    Ok(())
}

impl AppState {
    fn start_capture(&mut self, hwnd: HWND) {
        if self.overlay_hwnd.is_some() {
            return;
        }
        let bounds = virtual_screen_bounds();
        let windows = detect_windows();
        let Ok(frame) = capture_virtual_screen(bounds) else {
            return;
        };
        if let Ok(ov_hwnd) = open_capture_overlay(hwnd, self.config.clone(), frame, windows) {
            self.overlay_hwnd = Some(ov_hwnd);
        }
    }

    fn open_settings(&mut self, hwnd: HWND) {
        if let Some(sh) = self.settings_hwnd {
            // SAFETY: Brings existing settings window to foreground.
            unsafe {
                let _ = SetForegroundWindow(sh);
            }
            return;
        }
        if let Ok(sh) = open_settings_window(hwnd, self.config.clone()) {
            self.settings_hwnd = Some(sh);
        }
    }

    fn apply_config(&mut self, mut new_cfg: AppConfig) {
        if new_cfg.hotkey != self.config.hotkey {
            if self.hotkey_guard.register(new_cfg.hotkey).is_err() {
                let fallback = self.hotkey_guard.current().unwrap_or(self.config.hotkey);
                new_cfg.hotkey = fallback;
                show_capture_toast(
                    new_cfg.theme,
                    &[],
                    0,
                    0,
                    "快捷键已被占用",
                    &format!("已保留原快捷键: {fallback}"),
                    None,
                );
            }
            self.tray.update_tooltip(&new_cfg.hotkey.to_string());
        }
        if new_cfg.auto_start != self.config.auto_start {
            let _ = set_auto_start(new_cfg.auto_start);
        }
        self.config = new_cfg;
        let _ = self.config.save();
    }
}

unsafe extern "system" fn app_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `GWLP_USERDATA` holds `Box<AppState>` allocated in `run_app` and freed on `WM_NCDESTROY`.
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &mut *ptr;

        if msg == state.wake_msg && state.wake_msg != 0 {
            state.start_capture(hwnd);
            return LRESULT(0);
        }

        match msg {
            WM_HOTKEY => {
                if wparam.0 as i32 == CAPTURE_HOTKEY_ID {
                    state.start_capture(hwnd);
                }
                LRESULT(0)
            }
            WM_TIMER => {
                if wparam.0 == DELAY_CAPTURE_TIMER_ID {
                    let _ = KillTimer(Some(hwnd), DELAY_CAPTURE_TIMER_ID);
                    state.start_capture(hwnd);
                }
                LRESULT(0)
            }
            WM_TRAY_ICON => {
                let event = lparam.0 as u32;
                if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
                    state.start_capture(hwnd);
                } else if event == WM_RBUTTONUP {
                    let label = state.config.hotkey.to_string();
                    if let Some(cmd) = state
                        .tray
                        .show_context_menu(&label, state.config.auto_start)
                    {
                        match cmd {
                            TrayCommand::CaptureNow => state.start_capture(hwnd),
                            TrayCommand::CaptureDelayed3s => {
                                let _ = SetTimer(Some(hwnd), DELAY_CAPTURE_TIMER_ID, 3000, None);
                            }
                            TrayCommand::OpenSaveDir => {
                                let _ = state.config.ensure_save_dir();
                                let dir_w = HSTRING::from(state.config.save_dir.as_os_str());
                                let _ = ShellExecuteW(
                                    None,
                                    w!("open"),
                                    PCWSTR(dir_w.as_ptr()),
                                    PCWSTR::null(),
                                    PCWSTR::null(),
                                    SW_SHOW,
                                );
                            }
                            TrayCommand::OpenSettings => state.open_settings(hwnd),
                            TrayCommand::ToggleAutoStart => {
                                let mut updated = state.config.clone();
                                updated.auto_start = !updated.auto_start;
                                state.apply_config(updated);
                            }
                            TrayCommand::Exit => {
                                PostQuitMessage(0);
                            }
                        }
                    }
                }
                LRESULT(0)
            }
            WM_OVERLAY_FINISHED => {
                state.overlay_hwnd = None;
                let outcome_ptr = lparam.0 as *mut OverlayOutcome;
                if !outcome_ptr.is_null() {
                    let outcome = *Box::from_raw(outcome_ptr);
                    match outcome {
                        OverlayOutcome::Cancelled => {}
                        OverlayOutcome::Copied {
                            bgra,
                            width,
                            height,
                            auto_saved,
                        } => {
                            let sub = if let Some(ref p) = auto_saved {
                                format!(
                                    "已保存: {}",
                                    p.file_name().unwrap_or_default().to_string_lossy()
                                )
                            } else {
                                format!("{width} × {height}  ·  点击或稍后自动收起")
                            };
                            show_capture_toast(
                                state.config.theme,
                                &bgra,
                                width,
                                height,
                                "已复制到剪贴板",
                                &sub,
                                auto_saved,
                            );
                        }
                        OverlayOutcome::Saved {
                            bgra,
                            width,
                            height,
                            path,
                        } => {
                            let fname = path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned();
                            show_capture_toast(
                                state.config.theme,
                                &bgra,
                                width,
                                height,
                                "已保存截图",
                                &format!("{fname} · 点击定位文件"),
                                Some(path),
                            );
                        }
                        OverlayOutcome::Pinned {
                            bgra,
                            width,
                            height,
                            screen_x,
                            screen_y,
                        } => {
                            if let Ok(pin_hwnd) = spawn_pin_window(
                                hwnd,
                                state.config.save_dir.clone(),
                                bgra,
                                width,
                                height,
                                screen_x,
                                screen_y,
                            ) {
                                state.pin_hwnds.push(pin_hwnd);
                            }
                        }
                        OverlayOutcome::ColorCopied { hex } => {
                            show_capture_toast(
                                state.config.theme,
                                &[],
                                0,
                                0,
                                "已复制颜色值",
                                &hex,
                                None,
                            );
                        }
                    }
                }
                LRESULT(0)
            }
            WM_PIN_CLOSED => {
                let closed_raw = wparam.0 as isize;
                state.pin_hwnds.retain(|h| (h.0 as isize) != closed_raw);
                LRESULT(0)
            }
            WM_SETTINGS_SAVED => {
                let cfg_ptr = lparam.0 as *mut AppConfig;
                if !cfg_ptr.is_null() {
                    let new_cfg = *Box::from_raw(cfg_ptr);
                    state.apply_config(new_cfg);
                }
                LRESULT(0)
            }
            WM_SETTINGS_CLOSED => {
                state.settings_hwnd = None;
                LRESULT(0)
            }
            WM_NCDESTROY => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
