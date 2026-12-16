//! Persistent background message-only controller and short-lived GPU worker entrypoints.
//!
//! Keeping D3D11/DXGI/Direct2D/DirectWrite strictly inside short-lived worker processes ensures
//! GPU driver DLLs (often 20-80+ MB) never remain resident in the background tray process.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Child;
use std::process::Command;

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
use windows::Win32::UI::WindowsAndMessaging::DispatchMessageW;
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
use windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA;
use windows::Win32::UI::WindowsAndMessaging::GetMessageW;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::HWND_MESSAGE;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;
use windows::Win32::UI::WindowsAndMessaging::MSG;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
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
use crate::config::Language;
use crate::config::ThemeMode;
use crate::i18n::pick;
use crate::i18n::toast_copied_sub;
use crate::i18n::toast_hotkey_busy;
use crate::i18n::toast_hotkey_conflict;
use crate::i18n::toast_ready;
use crate::i18n::toast_saved_sub;
use crate::ui::overlay::OverlayOutcome;
use crate::ui::overlay::WM_OVERLAY_FINISHED;
use crate::ui::overlay::open_capture_overlay_progressive;
use crate::ui::overlay::spawn_gpu_prewarm;
use crate::ui::pin_window::WM_PIN_CLOSED;
use crate::ui::pin_window::spawn_pin_window;
use crate::ui::settings_window::WM_SETTINGS_CLOSED;
use crate::ui::settings_window::WM_SETTINGS_SAVED;
use crate::ui::settings_window::open_settings_window;
use crate::ui::toast::WM_TOAST_CLOSED;
use crate::ui::toast::show_capture_toast_with_notify;
use crate::ui::welcome_window::WM_WELCOME_CLOSED;
use crate::ui::welcome_window::WM_WELCOME_FINISHED;
use crate::ui::welcome_window::open_welcome_window;
use crate::win32::HotkeyGuard;
use crate::win32::TrayCommand;
use crate::win32::TrayIcon;
use crate::win32::dpi::MonitorLayout;
use crate::win32::hotkey_guard::CAPTURE_HOTKEY_ID;
use crate::win32::set_auto_start;
use crate::win32::single_instance::APP_HOST_CLASS;
use crate::win32::single_instance::APP_HOST_TITLE;
use crate::win32::single_instance::find_app_host_hwnd;
use crate::win32::single_instance::reload_config_message_id;
use crate::win32::single_instance::spawn_pin_message_id;
use crate::win32::single_instance::wake_message_id;
use crate::win32::tray::WM_TRAY_ICON;
use crate::win32::trim_process_memory;
use crate::win32::virtual_screen_bounds;

const DELAY_CAPTURE_TIMER_ID: usize = 100;
const IDLE_TRIM_TIMER_ID: usize = 101;

struct AppState {
    config: AppConfig,
    hotkey_guard: HotkeyGuard,
    tray: TrayIcon,
    wake_msg: u32,
    reload_msg: u32,
    spawn_pin_msg: u32,
    capture_child: Option<Child>,
    settings_child: Option<Child>,
    welcome_child: Option<Child>,
    pin_hwnds: Vec<HWND>,
    tray_menu_open: bool,
}

/// Starts the persistent background tray application (zero D3D11/D2D/DWrite loaded in host).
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
            lpszClassName: APP_HOST_CLASS,
            ..Default::default()
        };
        if RegisterClassExW(&wc) == 0 {
            return Err("RegisterClassExW(SnniipAppHostClass) failed".to_owned());
        }

        let hwnd = CreateWindowExW(
            Default::default(),
            APP_HOST_CLASS,
            APP_HOST_TITLE,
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
        let hk_ok = hotkey_guard.register(config.hotkey).is_ok();

        let hk_label = config.hotkey.to_string();
        let tray = TrayIcon::create(hwnd, &hk_label)?;
        let wake_msg = wake_message_id();
        let reload_msg = reload_config_message_id();
        let spawn_pin_msg = spawn_pin_message_id();

        let state = Box::new(AppState {
            config,
            hotkey_guard,
            tray,
            wake_msg,
            reload_msg,
            spawn_pin_msg,
            capture_child: None,
            settings_child: None,
            welcome_child: None,
            pin_hwnds: Vec::new(),
            tray_menu_open: false,
        });
        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        let _ = SetTimer(Some(hwnd), IDLE_TRIM_TIMER_ID, 800, None);

        if !(*state_ptr).config.onboarding_completed {
            (*state_ptr).open_welcome(hwnd);
        } else if hk_ok {
            let (title, sub) = toast_ready((*state_ptr).config.language, &hk_label);
            (*state_ptr).spawn_toast_worker(title, &sub);
        } else {
            let (title, sub) = toast_hotkey_conflict((*state_ptr).config.language, &hk_label);
            (*state_ptr).spawn_toast_worker(title, &sub);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    Ok(())
}

impl AppState {
    fn reap_children(&mut self) {
        if let Some(ref mut child) = self.capture_child
            && !matches!(child.try_wait(), Ok(None))
        {
            self.capture_child = None;
        }
        if let Some(ref mut child) = self.settings_child
            && !matches!(child.try_wait(), Ok(None))
        {
            self.settings_child = None;
        }
        if let Some(ref mut child) = self.welcome_child
            && !matches!(child.try_wait(), Ok(None))
        {
            self.welcome_child = None;
        }
    }

    fn schedule_idle_trim(hwnd: HWND, delay_ms: u32) {
        // SAFETY: Arms a one-shot Win32 timer on the host `HWND_MESSAGE` window.
        unsafe {
            let _ = SetTimer(Some(hwnd), IDLE_TRIM_TIMER_ID, delay_ms, None);
        }
    }

    fn start_capture(&mut self, hwnd: HWND) {
        self.reap_children();
        if self.capture_child.is_some() {
            return;
        }
        if let Ok(exe) = env::current_exe()
            && let Ok(child) = Command::new(exe).arg("--worker-capture").spawn()
        {
            // SAFETY: Grants the spawned worker process permission to take foreground focus.
            unsafe {
                let _ = AllowSetForegroundWindow(child.id());
            }
            self.capture_child = Some(child);
            Self::schedule_idle_trim(hwnd, 1200);
        }
    }

    fn open_settings(&mut self, hwnd: HWND) {
        // SAFETY: Checks if a settings window is already open across processes.
        unsafe {
            if let Ok(existing) = FindWindowW(w!("SnniipSettingsClass"), PCWSTR::null())
                && !existing.is_invalid()
            {
                let _ = SetForegroundWindow(existing);
                return;
            }
        }
        self.reap_children();
        if self.settings_child.is_some() {
            return;
        }
        if let Ok(exe) = env::current_exe()
            && let Ok(child) = Command::new(exe).arg("--worker-settings").spawn()
        {
            // SAFETY: Grants the spawned settings worker permission to take foreground focus.
            unsafe {
                let _ = AllowSetForegroundWindow(child.id());
            }
            self.settings_child = Some(child);
            Self::schedule_idle_trim(hwnd, 1200);
        }
    }

    fn open_welcome(&mut self, hwnd: HWND) {
        // SAFETY: Checks if a Welcome window is already open across processes.
        unsafe {
            if let Ok(existing) = FindWindowW(w!("SnniipWelcomeClass"), PCWSTR::null())
                && !existing.is_invalid()
            {
                let _ = SetForegroundWindow(existing);
                return;
            }
        }
        self.reap_children();
        if self.welcome_child.is_some() {
            return;
        }
        if let Ok(exe) = env::current_exe()
            && let Ok(child) = Command::new(exe).arg("--worker-welcome").spawn()
        {
            // SAFETY: Grants the spawned Welcome worker permission to take foreground focus.
            unsafe {
                let _ = AllowSetForegroundWindow(child.id());
            }
            self.welcome_child = Some(child);
            Self::schedule_idle_trim(hwnd, 1200);
        }
    }

    fn spawn_toast_worker(&self, title: &str, subtitle: &str) {
        let theme_arg = match self.config.theme {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        };
        if let Ok(exe) = env::current_exe() {
            let _ = Command::new(exe)
                .args(["--worker-toast", theme_arg, title, subtitle])
                .spawn();
        }
    }

    fn reload_and_apply_config(&mut self, hwnd: HWND) {
        let was_onboarding = !self.config.onboarding_completed;
        let mut new_cfg = AppConfig::load();
        let mut hk_conflict = false;
        if new_cfg.hotkey != self.config.hotkey {
            if self.hotkey_guard.register(new_cfg.hotkey).is_err() {
                hk_conflict = true;
                let fallback = self.hotkey_guard.current().unwrap_or(self.config.hotkey);
                new_cfg.hotkey = fallback;
                let _ = new_cfg.save();
                let (title, sub) = toast_hotkey_busy(new_cfg.language, fallback);
                self.spawn_toast_worker(title, &sub);
            }
            self.tray.update_tooltip(&new_cfg.hotkey.to_string());
        }
        if new_cfg.auto_start != self.config.auto_start {
            let _ = set_auto_start(new_cfg.auto_start);
        }
        self.config = new_cfg;
        if was_onboarding && self.config.onboarding_completed && !hk_conflict {
            let hk_label = self.config.hotkey.to_string();
            if self.hotkey_guard.current().is_some() {
                let (title, sub) = toast_ready(self.config.language, &hk_label);
                self.spawn_toast_worker(title, &sub);
            } else {
                let (title, sub) = toast_hotkey_conflict(self.config.language, &hk_label);
                self.spawn_toast_worker(title, &sub);
            }
        }
        Self::schedule_idle_trim(hwnd, 800);
    }

    fn apply_config(&mut self, mut new_cfg: AppConfig) {
        if new_cfg.hotkey != self.config.hotkey {
            if self.hotkey_guard.register(new_cfg.hotkey).is_err() {
                let fallback = self.hotkey_guard.current().unwrap_or(self.config.hotkey);
                new_cfg.hotkey = fallback;
                let (title, sub) = toast_hotkey_busy(new_cfg.language, fallback);
                self.spawn_toast_worker(title, &sub);
            }
            self.tray.update_tooltip(&new_cfg.hotkey.to_string());
        }
        if new_cfg.auto_start != self.config.auto_start {
            let _ = set_auto_start(new_cfg.auto_start);
        }
        self.config = new_cfg;
        let _ = self.config.save();
    }

    fn spawn_pin_from_ipc(&mut self, hwnd: HWND, worker_pid: u32) {
        let path = pin_ipc_path(worker_pid);
        let Ok(bytes) = fs::read(&path) else {
            return;
        };
        let _ = fs::remove_file(&path);
        if bytes.len() < 16 {
            return;
        }
        let width = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let height = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        let screen_x = i32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        let screen_y = i32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
        let expected = 16_usize + (width as usize) * (height as usize) * 4;
        if bytes.len() != expected || width == 0 || height == 0 {
            return;
        }
        let bgra = bytes[16..].to_vec();
        if let Ok(pin_hwnd) = spawn_pin_window(
            hwnd,
            self.config.language,
            self.config.save_dir.clone(),
            bgra,
            width,
            height,
            screen_x,
            screen_y,
        ) {
            self.pin_hwnds.push(pin_hwnd);
        }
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
        if msg == state.reload_msg && state.reload_msg != 0 {
            state.reload_and_apply_config(hwnd);
            return LRESULT(0);
        }
        if msg == state.spawn_pin_msg && state.spawn_pin_msg != 0 {
            state.spawn_pin_from_ipc(hwnd, wparam.0 as u32);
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
                } else if wparam.0 == IDLE_TRIM_TIMER_ID {
                    let _ = KillTimer(Some(hwnd), IDLE_TRIM_TIMER_ID);
                    state.reap_children();
                    trim_process_memory();
                }
                LRESULT(0)
            }
            WM_TRAY_ICON => {
                let event = lparam.0 as u32;
                if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
                    state.start_capture(hwnd);
                } else if event == WM_RBUTTONUP {
                    if state.tray_menu_open {
                        return LRESULT(0);
                    }
                    state.tray_menu_open = true;
                    let label = state.config.hotkey.to_string();
                    let cmd = crate::ui::tray_menu::show_tray_menu(
                        hwnd,
                        state.config.theme,
                        state.config.language,
                        &label,
                        state.config.auto_start,
                    );
                    state.tray_menu_open = false;
                    AppState::schedule_idle_trim(hwnd, 600);
                    if let Some(cmd) = cmd {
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
                                AppState::schedule_idle_trim(hwnd, 600);
                            }
                            TrayCommand::Exit => {
                                let pins = std::mem::take(&mut state.pin_hwnds);
                                for ph in pins {
                                    let _ = DestroyWindow(ph);
                                }
                                PostQuitMessage(0);
                            }
                        }
                    }
                }
                LRESULT(0)
            }
            WM_PIN_CLOSED => {
                let closed_raw = wparam.0 as isize;
                state.pin_hwnds.retain(|h| (h.0 as isize) != closed_raw);
                if state.pin_hwnds.is_empty() {
                    AppState::schedule_idle_trim(hwnd, 500);
                }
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

fn pin_ipc_path(pid: u32) -> PathBuf {
    env::temp_dir().join(format!("snniip_pin_{pid}.bin"))
}

fn create_worker_message_hwnd(
    class_name: PCWSTR,
    wnd_proc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
) -> Result<HWND, String> {
    // SAFETY: Registers a worker-local message-only window class and creates an `HWND_MESSAGE` window.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
        CreateWindowExW(
            Default::default(),
            class_name,
            w!("SnniipWorker"),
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
        .map_err(|e| format!("CreateWindowExW(Worker) failed: {e}"))
    }
}

fn run_worker_message_loop() {
    // SAFETY: Standard Win32 message loop for short-lived worker process.
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// Short-lived worker process entrypoint for capture overlay + optional toast feedback.
pub fn run_capture_worker() -> Result<(), String> {
    let gpu_prewarm = spawn_gpu_prewarm();
    let config = AppConfig::load();
    let bounds = virtual_screen_bounds();
    let monitors = MonitorLayout::for_frame(bounds);
    let windows = detect_windows();
    let frame = capture_virtual_screen(bounds)?;

    let worker_hwnd =
        create_worker_message_hwnd(w!("SnniipCaptureWorkerClass"), capture_worker_proc)?;
    let ctx_ptr = Box::into_raw(Box::new((config.theme, config.language)));
    // SAFETY: Stores `(ThemeMode, Language)` pointer in `GWLP_USERDATA` for `capture_worker_proc`.
    unsafe {
        SetWindowLongPtrW(worker_hwnd, GWLP_USERDATA, ctx_ptr as isize);
    }

    if let Err(err) =
        open_capture_overlay_progressive(worker_hwnd, config, frame, windows, monitors, gpu_prewarm)
    {
        // SAFETY: Cleans up `worker_hwnd` on startup failure.
        unsafe {
            let _ = DestroyWindow(worker_hwnd);
        }
        return Err(err);
    }

    run_worker_message_loop();
    Ok(())
}

unsafe extern "system" fn capture_worker_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `GWLP_USERDATA` holds `Box<(ThemeMode, Language)>` freed on `WM_NCDESTROY`.
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut (ThemeMode, Language);
        match msg {
            WM_OVERLAY_FINISHED => {
                let (theme, language) = if ptr.is_null() {
                    (ThemeMode::Light, Language::Zh)
                } else {
                    *ptr
                };
                let outcome_ptr = lparam.0 as *mut OverlayOutcome;
                if outcome_ptr.is_null() {
                    PostQuitMessage(0);
                    return LRESULT(0);
                }
                let outcome = *Box::from_raw(outcome_ptr);
                match outcome {
                    OverlayOutcome::Cancelled => {
                        let _ = DestroyWindow(hwnd);
                        PostQuitMessage(0);
                    }
                    OverlayOutcome::Copied {
                        bgra,
                        width,
                        height,
                        auto_saved,
                    } => {
                        let auto_name = auto_saved.as_ref().map(|p| {
                            p.file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned()
                        });
                        let sub = toast_copied_sub(language, width, height, auto_name.as_deref());
                        show_capture_toast_with_notify(
                            theme,
                            &bgra,
                            width,
                            height,
                            pick(language, "已复制到剪贴板", "Copied to Clipboard"),
                            &sub,
                            auto_saved,
                            Some(hwnd),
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
                        let sub = toast_saved_sub(language, &fname);
                        show_capture_toast_with_notify(
                            theme,
                            &bgra,
                            width,
                            height,
                            pick(language, "已保存截图", "Screenshot Saved"),
                            &sub,
                            Some(path),
                            Some(hwnd),
                        );
                    }
                    OverlayOutcome::Pinned {
                        bgra,
                        width,
                        height,
                        screen_x,
                        screen_y,
                    } => {
                        let pid = std::process::id();
                        let path = pin_ipc_path(pid);
                        let mut buf = Vec::with_capacity(16 + bgra.len());
                        buf.extend_from_slice(&width.to_le_bytes());
                        buf.extend_from_slice(&height.to_le_bytes());
                        buf.extend_from_slice(&screen_x.to_le_bytes());
                        buf.extend_from_slice(&screen_y.to_le_bytes());
                        buf.extend_from_slice(&bgra);
                        if fs::write(&path, &buf).is_ok() {
                            let spawn_msg = spawn_pin_message_id();
                            if spawn_msg != 0
                                && let Some(host) = find_app_host_hwnd()
                            {
                                let _ = PostMessageW(
                                    Some(host),
                                    spawn_msg,
                                    WPARAM(pid as usize),
                                    LPARAM(0),
                                );
                            }
                        }
                        let _ = DestroyWindow(hwnd);
                        PostQuitMessage(0);
                    }
                    OverlayOutcome::ColorCopied { hex } => {
                        show_capture_toast_with_notify(
                            theme,
                            &[],
                            0,
                            0,
                            pick(language, "已复制颜色值", "Color Copied"),
                            &hex,
                            None,
                            Some(hwnd),
                        );
                    }
                }
                LRESULT(0)
            }
            WM_TOAST_CLOSED => {
                let _ = DestroyWindow(hwnd);
                PostQuitMessage(0);
                LRESULT(0)
            }
            WM_NCDESTROY => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                if !ptr.is_null() {
                    drop(Box::from_raw(ptr));
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Short-lived worker process entrypoint for the Settings window.
pub fn run_settings_worker() -> Result<(), String> {
    // SAFETY: Brings any already-open Settings window to foreground before creating a new one.
    unsafe {
        if let Ok(existing) = FindWindowW(w!("SnniipSettingsClass"), PCWSTR::null())
            && !existing.is_invalid()
        {
            let _ = SetForegroundWindow(existing);
            return Ok(());
        }
    }

    let config = AppConfig::load();
    let worker_hwnd =
        create_worker_message_hwnd(w!("SnniipSettingsWorkerClass"), settings_worker_proc)?;
    if let Err(err) = open_settings_window(worker_hwnd, config) {
        // SAFETY: Destroys `worker_hwnd` on startup failure.
        unsafe {
            let _ = DestroyWindow(worker_hwnd);
        }
        return Err(err);
    }
    run_worker_message_loop();
    Ok(())
}

unsafe extern "system" fn settings_worker_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: Handles settings save/close notifications and forwards config reload to the host.
    unsafe {
        match msg {
            WM_SETTINGS_SAVED => {
                let cfg_ptr = lparam.0 as *mut AppConfig;
                if !cfg_ptr.is_null() {
                    let new_cfg = *Box::from_raw(cfg_ptr);
                    let _ = new_cfg.save();
                    let reload_msg = reload_config_message_id();
                    if reload_msg != 0
                        && let Some(host) = find_app_host_hwnd()
                    {
                        let _ = PostMessageW(Some(host), reload_msg, WPARAM(0), LPARAM(0));
                    }
                }
                LRESULT(0)
            }
            WM_SETTINGS_CLOSED => {
                let _ = DestroyWindow(hwnd);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Short-lived worker process entrypoint for the first-run Welcome window.
pub fn run_welcome_worker() -> Result<(), String> {
    // SAFETY: Brings any already-open Welcome window to foreground before creating a new one.
    unsafe {
        if let Ok(existing) = FindWindowW(w!("SnniipWelcomeClass"), PCWSTR::null())
            && !existing.is_invalid()
        {
            let _ = SetForegroundWindow(existing);
            return Ok(());
        }
    }

    let config = AppConfig::load();
    let worker_hwnd =
        create_worker_message_hwnd(w!("SnniipWelcomeWorkerClass"), welcome_worker_proc)?;
    if let Err(err) = open_welcome_window(worker_hwnd, config) {
        // SAFETY: Destroys `worker_hwnd` on startup failure.
        unsafe {
            let _ = DestroyWindow(worker_hwnd);
        }
        return Err(err);
    }
    run_worker_message_loop();
    Ok(())
}

unsafe extern "system" fn welcome_worker_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: Handles welcome completion/close notifications and forwards config reload to the host.
    unsafe {
        match msg {
            WM_WELCOME_FINISHED => {
                let cfg_ptr = lparam.0 as *mut AppConfig;
                if !cfg_ptr.is_null() {
                    let mut new_cfg = *Box::from_raw(cfg_ptr);
                    new_cfg.onboarding_completed = true;
                    let _ = new_cfg.save();
                    let reload_msg = reload_config_message_id();
                    if reload_msg != 0
                        && let Some(host) = find_app_host_hwnd()
                    {
                        let _ = PostMessageW(Some(host), reload_msg, WPARAM(0), LPARAM(0));
                    }
                }
                LRESULT(0)
            }
            WM_WELCOME_CLOSED => {
                let _ = DestroyWindow(hwnd);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Short-lived worker process entrypoint for showing a single notification toast.
pub fn run_toast_worker(theme_arg: &str, title: &str, subtitle: &str) -> Result<(), String> {
    let theme = if theme_arg.eq_ignore_ascii_case("dark") {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let worker_hwnd = create_worker_message_hwnd(w!("SnniipToastWorkerClass"), toast_worker_proc)?;
    show_capture_toast_with_notify(theme, &[], 0, 0, title, subtitle, None, Some(worker_hwnd));
    run_worker_message_loop();
    Ok(())
}

unsafe extern "system" fn toast_worker_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: Exits worker message loop once toast closes.
    unsafe {
        if msg == WM_TOAST_CLOSED {
            let _ = DestroyWindow(hwnd);
            PostQuitMessage(0);
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}
