//! Pure CPU-SDF + GDI layered popup menu for the system tray (zero D3D11/D2D overhead).
//!
//! Uses `WS_EX_NOACTIVATE` + `SW_SHOWNOACTIVATE` so opening the menu never steals focus from
//! the Windows 11 system tray overflow flyout (`TopLevelWindowForOverflowXamlIsland`), paired with
//! a 60ms foreground/visibility guard timer and short-lived LL mouse/keyboard hooks for reliable dismissal.

use std::ptr;
use std::sync::atomic::AtomicI32;
use std::sync::atomic::AtomicIsize;
use std::sync::atomic::Ordering;

use windows::Win32::Foundation::COLORREF;
use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::POINT;
use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::Graphics::Gdi::AC_SRC_ALPHA;
use windows::Win32::Graphics::Gdi::AC_SRC_OVER;
use windows::Win32::Graphics::Gdi::BI_RGB;
use windows::Win32::Graphics::Gdi::BITMAPINFO;
use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
use windows::Win32::Graphics::Gdi::BLENDFUNCTION;
use windows::Win32::Graphics::Gdi::CLEARTYPE_NATURAL_QUALITY;
use windows::Win32::Graphics::Gdi::CLIP_DEFAULT_PRECIS;
use windows::Win32::Graphics::Gdi::CreateCompatibleDC;
use windows::Win32::Graphics::Gdi::CreateDIBSection;
use windows::Win32::Graphics::Gdi::CreateFontW;
use windows::Win32::Graphics::Gdi::DEFAULT_CHARSET;
use windows::Win32::Graphics::Gdi::DEFAULT_PITCH;
use windows::Win32::Graphics::Gdi::DIB_RGB_COLORS;
use windows::Win32::Graphics::Gdi::DT_LEFT;
use windows::Win32::Graphics::Gdi::DT_RIGHT;
use windows::Win32::Graphics::Gdi::DT_SINGLELINE;
use windows::Win32::Graphics::Gdi::DT_VCENTER;
use windows::Win32::Graphics::Gdi::DeleteDC;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::Graphics::Gdi::DrawTextW;
use windows::Win32::Graphics::Gdi::FF_DONTCARE;
use windows::Win32::Graphics::Gdi::FONT_QUALITY;
use windows::Win32::Graphics::Gdi::FW_NORMAL;
use windows::Win32::Graphics::Gdi::GetDC;
use windows::Win32::Graphics::Gdi::GetMonitorInfoW;
use windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST;
use windows::Win32::Graphics::Gdi::MONITORINFO;
use windows::Win32::Graphics::Gdi::MonitorFromPoint;
use windows::Win32::Graphics::Gdi::OUT_DEFAULT_PRECIS;
use windows::Win32::Graphics::Gdi::ReleaseDC;
use windows::Win32::Graphics::Gdi::SelectObject;
use windows::Win32::Graphics::Gdi::SetBkMode;
use windows::Win32::Graphics::Gdi::SetTextColor;
use windows::Win32::Graphics::Gdi::TRANSPARENT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::TME_LEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT;
use windows::Win32::UI::Input::KeyboardAndMouse::TrackMouseEvent;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_DOWN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RETURN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_UP;
use windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
use windows::Win32::UI::WindowsAndMessaging::CallNextHookEx;
use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
use windows::Win32::UI::WindowsAndMessaging::DispatchMessageW;
use windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::GetMessageW;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::HHOOK;
use windows::Win32::UI::WindowsAndMessaging::IDC_ARROW;
use windows::Win32::UI::WindowsAndMessaging::IDC_HAND;
use windows::Win32::UI::WindowsAndMessaging::IsWindow;
use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
use windows::Win32::UI::WindowsAndMessaging::KBDLLHOOKSTRUCT;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;
use windows::Win32::UI::WindowsAndMessaging::LoadCursorW;
use windows::Win32::UI::WindowsAndMessaging::MA_NOACTIVATE;
use windows::Win32::UI::WindowsAndMessaging::MSG;
use windows::Win32::UI::WindowsAndMessaging::MSLLHOOKSTRUCT;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::Win32::UI::WindowsAndMessaging::PostQuitMessage;
use windows::Win32::UI::WindowsAndMessaging::RegisterClassExW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE;
use windows::Win32::UI::WindowsAndMessaging::SWP_NOACTIVATE;
use windows::Win32::UI::WindowsAndMessaging::SWP_NOZORDER;
use windows::Win32::UI::WindowsAndMessaging::SetCursor;
use windows::Win32::UI::WindowsAndMessaging::SetTimer;
use windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::SetWindowPos;
use windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW;
use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
use windows::Win32::UI::WindowsAndMessaging::TranslateMessage;
use windows::Win32::UI::WindowsAndMessaging::ULW_ALPHA;
use windows::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx;
use windows::Win32::UI::WindowsAndMessaging::UpdateLayeredWindow;
use windows::Win32::UI::WindowsAndMessaging::WH_KEYBOARD_LL;
use windows::Win32::UI::WindowsAndMessaging::WH_MOUSE_LL;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;
use windows::Win32::UI::WindowsAndMessaging::WM_CANCELMODE;
use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_MBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEACTIVATE;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCCREATE;
use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;
use windows::Win32::UI::WindowsAndMessaging::WM_NCLBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_NCRBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_QUIT;
use windows::Win32::UI::WindowsAndMessaging::WM_RBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_SYSKEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_TIMER;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_LAYERED;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_NOACTIVATE;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW;
use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST;
use windows::Win32::UI::WindowsAndMessaging::WS_POPUP;
use windows::core::w;

use crate::config::Language;
use crate::config::ThemeMode;
use crate::i18n::pick;
use crate::win32::TrayCommand;
use crate::win32::dpi::window_dpi_scale;

const ITEM_COUNT: usize = 6;
const SHADOW_PAD: f32 = 11.0;
const CARD_W_ZH: f32 = 186.0;
const CARD_W_EN: f32 = 212.0;
const CARD_PAD_Y: f32 = 4.0;
const ROW_H: f32 = 28.0;
const SEP_H: f32 = 7.0;

const GUARD_TIMER_ID: usize = 1;
const WM_MENU_DISMISS: u32 = WM_APP + 30;
const WM_MENU_KEY: u32 = WM_APP + 31;

static HOOK_MENU_HWND: AtomicIsize = AtomicIsize::new(0);
static HOOK_CARD_LEFT: AtomicI32 = AtomicI32::new(0);
static HOOK_CARD_TOP: AtomicI32 = AtomicI32::new(0);
static HOOK_CARD_RIGHT: AtomicI32 = AtomicI32::new(0);
static HOOK_CARD_BOTTOM: AtomicI32 = AtomicI32::new(0);

#[derive(Clone, Copy, Debug)]
enum MenuIcon {
    Capture,
    Delay,
    Folder,
    Settings,
    AutoStart,
    Exit,
}

struct MenuItem {
    cmd: TrayCommand,
    label: &'static str,
    shortcut: String,
    icon: MenuIcon,
    checked: bool,
    destructive: bool,
    top_px: i32,
    bot_px: i32,
}

struct TrayMenuState {
    theme: ThemeMode,
    scale: f32,
    items: Vec<MenuItem>,
    separators_y: [i32; 2],
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    hovered: Option<usize>,
    pressed: Option<usize>,
    tracking_mouse: bool,
    initial_fg: HWND,
    initial_fg_visible: bool,
    chosen: Option<TrayCommand>,
    closed: bool,
}

struct MenuHookGuard {
    mouse_hook: Option<HHOOK>,
    key_hook: Option<HHOOK>,
}

impl MenuHookGuard {
    fn install(menu_hwnd: HWND, card_rc: RECT) -> Self {
        HOOK_CARD_LEFT.store(card_rc.left, Ordering::Relaxed);
        HOOK_CARD_TOP.store(card_rc.top, Ordering::Relaxed);
        HOOK_CARD_RIGHT.store(card_rc.right, Ordering::Relaxed);
        HOOK_CARD_BOTTOM.store(card_rc.bottom, Ordering::Relaxed);
        HOOK_MENU_HWND.store(menu_hwnd.0 as isize, Ordering::Release);

        // SAFETY: Installs temporary global LL hooks strictly for the lifetime of this popup menu.
        unsafe {
            let mouse_hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_ll_proc), None, 0).ok();
            let key_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_ll_proc), None, 0).ok();
            Self {
                mouse_hook,
                key_hook,
            }
        }
    }
}

impl Drop for MenuHookGuard {
    fn drop(&mut self) {
        HOOK_MENU_HWND.store(0, Ordering::Release);
        // SAFETY: Unhooks the LL hooks installed in `MenuHookGuard::install`.
        unsafe {
            if let Some(h) = self.mouse_hook.take() {
                let _ = UnhookWindowsHookEx(h);
            }
            if let Some(h) = self.key_hook.take() {
                let _ = UnhookWindowsHookEx(h);
            }
        }
    }
}

unsafe extern "system" fn mouse_ll_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: Standard `WH_MOUSE_LL` hook procedure; forwards all events via `CallNextHookEx`.
    unsafe {
        if code >= 0 {
            let msg = wparam.0 as u32;
            if matches!(
                msg,
                WM_LBUTTONDOWN
                    | WM_RBUTTONDOWN
                    | WM_MBUTTONDOWN
                    | WM_NCLBUTTONDOWN
                    | WM_NCRBUTTONDOWN
            ) {
                let raw_hwnd = HOOK_MENU_HWND.load(Ordering::Acquire);
                if raw_hwnd != 0 && lparam.0 != 0 {
                    let pt = (*(lparam.0 as *const MSLLHOOKSTRUCT)).pt;
                    let inside = pt.x >= HOOK_CARD_LEFT.load(Ordering::Relaxed)
                        && pt.x <= HOOK_CARD_RIGHT.load(Ordering::Relaxed)
                        && pt.y >= HOOK_CARD_TOP.load(Ordering::Relaxed)
                        && pt.y <= HOOK_CARD_BOTTOM.load(Ordering::Relaxed);
                    if !inside {
                        let _ = PostMessageW(
                            Some(HWND(raw_hwnd as *mut core::ffi::c_void)),
                            WM_MENU_DISMISS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                }
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }
}

unsafe extern "system" fn keyboard_ll_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: Standard `WH_KEYBOARD_LL` hook procedure; intercepts navigation keys only while menu is open.
    unsafe {
        if code >= 0 {
            let msg = wparam.0 as u32;
            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                let raw_hwnd = HOOK_MENU_HWND.load(Ordering::Acquire);
                if raw_hwnd != 0 && lparam.0 != 0 {
                    let vk = (*(lparam.0 as *const KBDLLHOOKSTRUCT)).vkCode;
                    if vk == u32::from(VK_ESCAPE.0)
                        || vk == u32::from(VK_UP.0)
                        || vk == u32::from(VK_DOWN.0)
                        || vk == u32::from(VK_RETURN.0)
                    {
                        let _ = PostMessageW(
                            Some(HWND(raw_hwnd as *mut core::ffi::c_void)),
                            WM_MENU_KEY,
                            WPARAM(vk as usize),
                            LPARAM(0),
                        );
                        return LRESULT(1);
                    }
                }
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }
}

/// Displays a compact Mac-style micro-skeuomorphic tray popup menu without stealing focus.
#[must_use]
pub fn show_tray_menu(
    _owner_hwnd: HWND,
    theme: ThemeMode,
    language: Language,
    hotkey_label: &str,
    auto_start: bool,
) -> Option<TrayCommand> {
    if register_tray_menu_class().is_err() {
        return None;
    }

    let mut cursor = POINT::default();
    // SAFETY: Captures cursor position and current foreground window before creating the popup.
    let initial_fg = unsafe {
        let _ = GetCursorPos(&mut cursor);
        GetForegroundWindow()
    };
    // SAFETY: Checks whether the initial foreground window (e.g. Win11 tray overflow) is visible.
    let initial_fg_visible =
        unsafe { !initial_fg.is_invalid() && IsWindowVisible(initial_fg).as_bool() };

    // SAFETY: Creates a non-activating layered popup (`WS_EX_NOACTIVATE`) with no `HWND_MESSAGE` parent.
    unsafe {
        let Ok(hinstance) = GetModuleHandleW(None) else {
            return None;
        };
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("SnniipTrayMenuClass"),
            w!("Snniip Tray Menu"),
            WS_POPUP,
            cursor.x,
            cursor.y,
            1,
            1,
            None,
            None,
            Some(hinstance.into()),
            None,
        ) else {
            return None;
        };

        let scale = window_dpi_scale(hwnd).max(1.0);
        let mut state = build_menu_state(
            theme,
            language,
            hotkey_label,
            auto_start,
            scale,
            initial_fg,
            initial_fg_visible,
        );

        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let hmon = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
        let work = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            mi.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        };

        let pad = (SHADOW_PAD * scale).round() as i32;
        let card_w = state.win_w - pad * 2;
        let card_h = state.win_h - pad * 2;
        let mut card_x = cursor.x;
        if card_x + card_w > work.right - 6 {
            card_x = cursor.x - card_w;
        }
        card_x = card_x.clamp(work.left + 6, (work.right - card_w - 6).max(work.left));

        let mut card_y = cursor.y - card_h - 6;
        if card_y < work.top + 6 {
            card_y = cursor.y + 6;
        }
        card_y = card_y.clamp(work.top + 6, (work.bottom - card_h - 6).max(work.top));

        state.win_x = card_x - pad;
        state.win_y = card_y - pad;

        let card_screen_rc = RECT {
            left: card_x,
            top: card_y,
            right: card_x + card_w,
            bottom: card_y + card_h,
        };

        let state_box = Box::new(state);
        let state_ptr = Box::into_raw(state_box);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        let _ = SetWindowPos(
            hwnd,
            None,
            (*state_ptr).win_x,
            (*state_ptr).win_y,
            (*state_ptr).win_w,
            (*state_ptr).win_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let _ = present_menu(hwnd, &*state_ptr);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

        let _ = SetTimer(Some(hwnd), GUARD_TIMER_ID, 60, None);
        let _hooks = MenuHookGuard::install(hwnd, card_screen_rc);

        let mut msg = MSG::default();
        loop {
            if (*state_ptr).closed {
                break;
            }
            let ret = GetMessageW(&mut msg, None, 0, 0);
            if ret.0 <= 0 {
                if msg.message == WM_QUIT {
                    PostQuitMessage(msg.wParam.0 as i32);
                }
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        drop(_hooks);
        let _ = KillTimer(Some(hwnd), GUARD_TIMER_ID);
        let chosen = (*state_ptr).chosen;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let _ = DestroyWindow(hwnd);
        drop(Box::from_raw(state_ptr));
        chosen
    }
}

/// Renders an unpremultiplied BGRA preview image of the tray menu for deterministic E2E verification.
pub fn render_tray_menu_preview(
    theme: ThemeMode,
    language: Language,
    hotkey_label: &str,
    auto_start: bool,
    hovered: Option<usize>,
    scale: f32,
) -> Result<(Vec<u8>, u32, u32), String> {
    let mut state = build_menu_state(
        theme,
        language,
        hotkey_label,
        auto_start,
        scale.max(1.0),
        HWND::default(),
        false,
    );
    state.hovered = hovered;
    let mut bgra = render_menu_bitmap(&state)?;
    for px in bgra.as_chunks_mut::<4>().0.iter_mut() {
        let a = px[3];
        if a > 0 && a < 255 {
            px[0] = ((u16::from(px[0]) * 255) / u16::from(a)).min(255) as u8;
            px[1] = ((u16::from(px[1]) * 255) / u16::from(a)).min(255) as u8;
            px[2] = ((u16::from(px[2]) * 255) / u16::from(a)).min(255) as u8;
        }
    }
    Ok((bgra, state.win_w as u32, state.win_h as u32))
}

fn build_menu_state(
    theme: ThemeMode,
    language: Language,
    hotkey_label: &str,
    auto_start: bool,
    scale: f32,
    initial_fg: HWND,
    initial_fg_visible: bool,
) -> TrayMenuState {
    let pad = (SHADOW_PAD * scale).round() as i32;
    let pad_y = (CARD_PAD_Y * scale).round() as i32;
    let row_h = (ROW_H * scale).round() as i32;
    let sep_h = (SEP_H * scale).round() as i32;
    let logical_w = match language {
        Language::Zh => CARD_W_ZH,
        Language::En => CARD_W_EN,
    };
    let card_w = (logical_w * scale).round() as i32;

    let mut y = pad + pad_y;
    let mut items = Vec::with_capacity(ITEM_COUNT);

    let push_item = |items: &mut Vec<MenuItem>,
                     y: &mut i32,
                     cmd: TrayCommand,
                     label: &'static str,
                     shortcut: String,
                     icon: MenuIcon,
                     checked: bool,
                     destructive: bool| {
        items.push(MenuItem {
            cmd,
            label,
            shortcut,
            icon,
            checked,
            destructive,
            top_px: *y,
            bot_px: *y + row_h,
        });
        *y += row_h;
    };

    push_item(
        &mut items,
        &mut y,
        TrayCommand::CaptureNow,
        pick(language, "立即截图", "Capture Now"),
        hotkey_label.to_owned(),
        MenuIcon::Capture,
        false,
        false,
    );
    push_item(
        &mut items,
        &mut y,
        TrayCommand::CaptureDelayed3s,
        pick(language, "延迟 3 秒截图", "Capture in 3s"),
        String::new(),
        MenuIcon::Delay,
        false,
        false,
    );
    let sep1_y = y + sep_h / 2;
    y += sep_h;

    push_item(
        &mut items,
        &mut y,
        TrayCommand::OpenSaveDir,
        pick(language, "打开保存目录", "Open Save Folder"),
        String::new(),
        MenuIcon::Folder,
        false,
        false,
    );
    push_item(
        &mut items,
        &mut y,
        TrayCommand::OpenSettings,
        pick(language, "设置", "Settings"),
        String::new(),
        MenuIcon::Settings,
        false,
        false,
    );
    push_item(
        &mut items,
        &mut y,
        TrayCommand::ToggleAutoStart,
        pick(language, "开机自启动", "Launch at Startup"),
        String::new(),
        MenuIcon::AutoStart,
        auto_start,
        false,
    );
    let sep2_y = y + sep_h / 2;
    y += sep_h;

    push_item(
        &mut items,
        &mut y,
        TrayCommand::Exit,
        pick(language, "退出 Snniip", "Quit Snniip"),
        String::new(),
        MenuIcon::Exit,
        false,
        true,
    );

    let win_w = card_w + pad * 2;
    let win_h = y + pad_y + pad;

    TrayMenuState {
        theme,
        scale,
        items,
        separators_y: [sep1_y, sep2_y],
        win_x: 0,
        win_y: 0,
        win_w,
        win_h,
        hovered: None,
        pressed: None,
        tracking_mouse: false,
        initial_fg,
        initial_fg_visible,
        chosen: None,
        closed: false,
    }
}

fn register_tray_menu_class() -> Result<(), String> {
    static REGISTERED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    REGISTERED
        .get_or_init(|| {
            // SAFETY: Registers `SnniipTrayMenuClass` once per process.
            unsafe {
                let hinstance =
                    GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(tray_menu_wnd_proc),
                    hInstance: hinstance.into(),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: w!("SnniipTrayMenuClass"),
                    ..Default::default()
                };
                if RegisterClassExW(&wc) == 0 {
                    return Err("RegisterClassExW(SnniipTrayMenuClass) failed".to_owned());
                }
            }
            Ok(())
        })
        .clone()
}

unsafe fn present_menu(hwnd: HWND, state: &TrayMenuState) -> Result<(), String> {
    let bgra = render_menu_bitmap(state)?;
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: state.win_w,
            biHeight: -state.win_h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        bmiColors: [Default::default(); 1],
    };

    // SAFETY: Copies premultiplied BGRA surface into a DIB and presents via `UpdateLayeredWindow`.
    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let mut bits_ptr: *mut core::ffi::c_void = ptr::null_mut();
        let bmp = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
            .map_err(|e| {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                format!("{e}")
            })?;
        if !bits_ptr.is_null() {
            ptr::copy_nonoverlapping(bgra.as_ptr(), bits_ptr.cast::<u8>(), bgra.len());
        }
        let old_obj = SelectObject(mem_dc, bmp.into());

        let pt_dst = POINT {
            x: state.win_x,
            y: state.win_y,
        };
        let size = SIZE {
            cx: state.win_w,
            cy: state.win_h,
        };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = UpdateLayeredWindow(
            hwnd,
            Some(screen_dc),
            Some(&pt_dst),
            Some(&size),
            Some(mem_dc),
            Some(&pt_src),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );

        let _ = SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
    }
    Ok(())
}

fn render_menu_bitmap(state: &TrayMenuState) -> Result<Vec<u8>, String> {
    let s = state.scale;
    let w = state.win_w as usize;
    let h = state.win_h as usize;
    let pad = (SHADOW_PAD * s).round();
    let card_l = pad;
    let card_t = pad;
    let card_r = (state.win_w as f32) - pad;
    let card_b = (state.win_h as f32) - pad;
    let card_cx = (card_l + card_r) * 0.5;
    let card_cy = (card_t + card_b) * 0.5;
    let card_hw = (card_r - card_l) * 0.5;
    let card_hh = (card_b - card_t) * 0.5;
    let radius = 9.5 * s;

    let (
        card_rgb,
        border_rgb,
        border_a,
        hi_rgb,
        hi_a,
        div_rgb,
        text_rgb,
        sub_rgb,
        accent_rgb,
        shadow_max_a,
    ) = match state.theme {
        ThemeMode::Light => (
            (252.0_f32, 253.0_f32, 255.0_f32),
            (20.0_f32, 24.0_f32, 38.0_f32),
            0.13_f32,
            (255.0_f32, 255.0_f32, 255.0_f32),
            0.92_f32,
            (20.0_f32, 24.0_f32, 38.0_f32, 0.08_f32),
            (24_u8, 26_u8, 32_u8),
            (110_u8, 116_u8, 130_u8),
            (0_u8, 122_u8, 255_u8),
            0.22_f32,
        ),
        ThemeMode::Dark => (
            (38.0_f32, 40.0_f32, 48.0_f32),
            (255.0_f32, 255.0_f32, 255.0_f32),
            0.13_f32,
            (255.0_f32, 255.0_f32, 255.0_f32),
            0.12_f32,
            (255.0_f32, 255.0_f32, 255.0_f32, 0.09_f32),
            (244_u8, 246_u8, 250_u8),
            (154_u8, 160_u8, 174_u8),
            (10_u8, 132_u8, 255_u8),
            0.44_f32,
        ),
    };

    let mut pixels = vec![0_u8; w * h * 4];

    // 1. Soft shadow + card body + crisp 1px outer border + 1px top inner highlight.
    for y in 0..h {
        let py = y as f32 + 0.5;
        for x in 0..w {
            let px = x as f32 + 0.5;
            let dist = rounded_box_sdf(px - card_cx, py - card_cy, card_hw, card_hh, radius);
            let card_cov = (0.5 - dist).clamp(0.0, 1.0);

            let sh_dist = rounded_box_sdf(
                px - card_cx,
                py - (card_cy + 2.5 * s),
                card_hw,
                card_hh,
                radius + 0.8 * s,
            );
            let sh_a = if sh_dist <= 0.0 {
                shadow_max_a
            } else {
                shadow_max_a * (-sh_dist / (3.8 * s)).exp()
            };

            let mut out_r = 0.0_f32;
            let mut out_g = 0.0_f32;
            let mut out_b = 0.0_f32;
            let mut out_a = sh_a;

            if card_cov > 0.0 {
                let mut cr = card_rgb.0;
                let mut cg = card_rgb.1;
                let mut cb = card_rgb.2;

                if dist > -1.05 {
                    cr = lerp(cr, border_rgb.0, border_a);
                    cg = lerp(cg, border_rgb.1, border_a);
                    cb = lerp(cb, border_rgb.2, border_a);
                } else if py - card_t <= 2.0 && dist > -2.2 {
                    cr = lerp(cr, hi_rgb.0, hi_a);
                    cg = lerp(cg, hi_rgb.1, hi_a);
                    cb = lerp(cb, hi_rgb.2, hi_a);
                }

                out_r = cr * card_cov + out_r * (1.0 - card_cov);
                out_g = cg * card_cov + out_g * (1.0 - card_cov);
                out_b = cb * card_cov + out_b * (1.0 - card_cov);
                out_a = card_cov + out_a * (1.0 - card_cov);
            }

            let idx = (y * w + x) * 4;
            pixels[idx] = out_b.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 1] = out_g.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 2] = out_r.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    // 2. Separators.
    let div_x0 = (card_l + 10.0 * s).round() as usize;
    let div_x1 = (card_r - 10.0 * s).round() as usize;
    for &sy in &state.separators_y {
        if sy >= 0 && (sy as usize) < h {
            for x in div_x0..div_x1.min(w) {
                blend_pixel(
                    &mut pixels,
                    w,
                    x,
                    sy as usize,
                    div_rgb.0,
                    div_rgb.1,
                    div_rgb.2,
                    div_rgb.3,
                );
            }
        }
    }

    // 3. Hover pill highlight.
    if let Some(hov_idx) = state.hovered
        && let Some(item) = state.items.get(hov_idx)
    {
        let hl_l = card_l + 4.5 * s;
        let hl_r = card_r - 4.5 * s;
        let hl_t = item.top_px as f32 + 1.0 * s;
        let hl_b = item.bot_px as f32 - 1.0 * s;
        let hl_cx = (hl_l + hl_r) * 0.5;
        let hl_cy = (hl_t + hl_b) * 0.5;
        let hl_hw = (hl_r - hl_l) * 0.5;
        let hl_hh = (hl_b - hl_t) * 0.5;
        let hl_rad = 6.0 * s;

        let (top_c, bot_c) = if item.destructive {
            (
                (242.0_f32, 74.0_f32, 70.0_f32),
                (218.0_f32, 46.0_f32, 42.0_f32),
            )
        } else {
            (
                (28.0_f32, 138.0_f32, 255.0_f32),
                (0.0_f32, 108.0_f32, 228.0_f32),
            )
        };

        let y0 = (hl_t.floor() as isize).max(0) as usize;
        let y1 = (hl_b.ceil() as usize + 1).min(h);
        let x0 = (hl_l.floor() as isize).max(0) as usize;
        let x1 = (hl_r.ceil() as usize + 1).min(w);
        for y in y0..y1 {
            let py = y as f32 + 0.5;
            let grad_t = ((py - hl_t) / (hl_b - hl_t).max(1.0)).clamp(0.0, 1.0);
            let mut pr = lerp(top_c.0, bot_c.0, grad_t);
            let mut pg = lerp(top_c.1, bot_c.1, grad_t);
            let mut pb = lerp(top_c.2, bot_c.2, grad_t);
            if py - hl_t <= 1.1 {
                pr = (pr + 26.0).min(255.0);
                pg = (pg + 26.0).min(255.0);
                pb = (pb + 26.0).min(255.0);
            }
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                let d = rounded_box_sdf(px - hl_cx, py - hl_cy, hl_hw, hl_hh, hl_rad);
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    blend_pixel(&mut pixels, w, x, y, pr, pg, pb, cov);
                }
            }
        }
    }

    // 4. Crisp SDF vector icons + auto-start checkmark.
    for (idx, item) in state.items.iter().enumerate() {
        let is_hov = state.hovered == Some(idx);
        let icon_rgb = if is_hov {
            (255.0_f32, 255.0_f32, 255.0_f32)
        } else if item.destructive {
            (226.0_f32, 62.0_f32, 58.0_f32)
        } else {
            (
                f32::from(text_rgb.0),
                f32::from(text_rgb.1),
                f32::from(text_rgb.2),
            )
        };
        let icx = card_l + 19.0 * s;
        let icy = (item.top_px as f32 + item.bot_px as f32) * 0.5;
        draw_menu_icon(&mut pixels, w, h, icx, icy, s, item.icon, icon_rgb);

        if item.checked {
            let chk_rgb = if is_hov {
                (255.0_f32, 255.0_f32, 255.0_f32)
            } else {
                (
                    f32::from(accent_rgb.0),
                    f32::from(accent_rgb.1),
                    f32::from(accent_rgb.2),
                )
            };
            let cx = card_r - 15.0 * s;
            let cy = icy;
            draw_sdf_line(
                &mut pixels,
                w,
                h,
                cx - 3.4 * s,
                cy + 0.2 * s,
                cx - 1.0 * s,
                cy + 2.6 * s,
                1.35 * s,
                chk_rgb,
            );
            draw_sdf_line(
                &mut pixels,
                w,
                h,
                cx - 1.0 * s,
                cy + 2.6 * s,
                cx + 3.8 * s,
                cy - 2.6 * s,
                1.35 * s,
                chk_rgb,
            );
        }
    }

    // 5. GDI DrawTextW with ClearType for sharp Chinese & shortcut text, then restore interior alpha = 255.
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        bmiColors: [Default::default(); 1],
    };

    // SAFETY: Draws ClearType GDI text onto the opaque card interior and restores interior alpha to 255.
    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let mut bits_ptr: *mut core::ffi::c_void = ptr::null_mut();
        let bmp = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
            .map_err(|e| {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                format!("{e}")
            })?;
        if !bits_ptr.is_null() {
            ptr::copy_nonoverlapping(pixels.as_ptr(), bits_ptr.cast::<u8>(), pixels.len());
        }
        let old_bmp = SelectObject(mem_dc, bmp.into());
        let _ = SetBkMode(mem_dc, TRANSPARENT);

        let font_main = CreateFontW(
            -((13.5 * s).round() as i32),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            FONT_QUALITY(CLEARTYPE_NATURAL_QUALITY as u8),
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Microsoft YaHei UI"),
        );
        let font_sub = CreateFontW(
            -((11.5 * s).round() as i32),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            FONT_QUALITY(CLEARTYPE_NATURAL_QUALITY as u8),
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Microsoft YaHei UI"),
        );
        let old_font = SelectObject(mem_dc, font_main.into());

        for (idx, item) in state.items.iter().enumerate() {
            let is_hov = state.hovered == Some(idx);
            let fg_color = if is_hov {
                COLORREF(0x00FF_FFFF)
            } else if item.destructive {
                COLORREF((58_u32 << 16) | (62_u32 << 8) | 226_u32)
            } else {
                COLORREF(
                    (u32::from(text_rgb.2) << 16)
                        | (u32::from(text_rgb.1) << 8)
                        | u32::from(text_rgb.0),
                )
            };
            let _ = SelectObject(mem_dc, font_main.into());
            let _ = SetTextColor(mem_dc, fg_color);
            let mut label_w: Vec<u16> = item.label.encode_utf16().collect();
            let mut label_rc = RECT {
                left: (card_l + 32.0 * s).round() as i32,
                top: item.top_px,
                right: (card_r - 11.0 * s).round() as i32,
                bottom: item.bot_px,
            };
            let _ = DrawTextW(
                mem_dc,
                &mut label_w,
                &mut label_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );

            if !item.shortcut.is_empty() {
                let sc_color = if is_hov {
                    COLORREF(0x00F0_F4FF)
                } else {
                    COLORREF(
                        (u32::from(sub_rgb.2) << 16)
                            | (u32::from(sub_rgb.1) << 8)
                            | u32::from(sub_rgb.0),
                    )
                };
                let _ = SelectObject(mem_dc, font_sub.into());
                let _ = SetTextColor(mem_dc, sc_color);
                let mut sc_w: Vec<u16> = item.shortcut.encode_utf16().collect();
                let mut sc_rc = RECT {
                    left: (card_l + 32.0 * s).round() as i32,
                    top: item.top_px,
                    right: (card_r - 12.0 * s).round() as i32,
                    bottom: item.bot_px,
                };
                let _ = DrawTextW(
                    mem_dc,
                    &mut sc_w,
                    &mut sc_rc,
                    DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
                );
            }
        }

        if !bits_ptr.is_null() {
            ptr::copy_nonoverlapping(bits_ptr.cast::<u8>(), pixels.as_mut_ptr(), pixels.len());
        }

        let _ = SelectObject(mem_dc, old_font);
        let _ = DeleteObject(font_main.into());
        let _ = DeleteObject(font_sub.into());
        let _ = SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
    }

    // Restore alpha = 255 strictly inside the opaque text area so GDI-drawn glyphs stay solid.
    let safe_l = (card_l + 29.0 * s).ceil() as usize;
    let safe_r = ((card_r - 9.0 * s).floor() as usize).min(w);
    for item in &state.items {
        let safe_t = (item.top_px as usize).max((card_t + 3.0 * s).ceil() as usize);
        let safe_b = (item.bot_px as usize).min((card_b - 3.0 * s).floor() as usize);
        for y in safe_t..safe_b {
            for x in safe_l..safe_r {
                pixels[(y * w + x) * 4 + 3] = 255;
            }
        }
    }

    Ok(pixels)
}

#[allow(clippy::too_many_arguments)]
fn draw_menu_icon(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    cx: f32,
    cy: f32,
    s: f32,
    icon: MenuIcon,
    rgb: (f32, f32, f32),
) {
    let sw = 1.25 * s;
    match icon {
        MenuIcon::Capture => {
            let half = 4.4 * s;
            let arm = 2.1 * s;
            let l = cx - half;
            let r = cx + half;
            let t = cy - half;
            let b = cy + half;
            for (x0, y0, x1, y1) in [
                (l, t + arm, l, t),
                (l, t, l + arm, t),
                (r - arm, t, r, t),
                (r, t, r, t + arm),
                (r, b - arm, r, b),
                (r, b, r - arm, b),
                (l + arm, b, l, b),
                (l, b, l, b - arm),
            ] {
                draw_sdf_line(pixels, w, h, x0, y0, x1, y1, sw, rgb);
            }
            draw_sdf_circle_fill(pixels, w, h, cx, cy, 1.2 * s, rgb);
        }
        MenuIcon::Delay => {
            draw_sdf_ring(pixels, w, h, cx, cy, 4.4 * s, sw, rgb);
            draw_sdf_line(pixels, w, h, cx, cy - 2.4 * s, cx, cy, sw, rgb);
            draw_sdf_line(pixels, w, h, cx, cy, cx + 2.0 * s, cy + 1.1 * s, sw, rgb);
        }
        MenuIcon::Folder => {
            let l = cx - 4.7 * s;
            let r = cx + 4.7 * s;
            let t = cy - 3.6 * s;
            let b = cy + 3.8 * s;
            for (x0, y0, x1, y1) in [
                (l, t, cx - 1.0 * s, t),
                (cx - 1.0 * s, t, cx + 0.4 * s, t + 1.5 * s),
                (cx + 0.4 * s, t + 1.5 * s, r, t + 1.5 * s),
                (r, t + 1.5 * s, r, b),
                (r, b, l, b),
                (l, b, l, t),
            ] {
                draw_sdf_line(pixels, w, h, x0, y0, x1, y1, sw, rgb);
            }
        }
        MenuIcon::Settings => {
            draw_sdf_ring(pixels, w, h, cx, cy, 1.8 * s, sw, rgb);
            draw_sdf_ring(pixels, w, h, cx, cy, 4.0 * s, sw * 0.9, rgb);
            for i in 0..4 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_2;
                let (sa, ca) = ang.sin_cos();
                draw_sdf_line(
                    pixels,
                    w,
                    h,
                    cx + ca * 3.9 * s,
                    cy + sa * 3.9 * s,
                    cx + ca * 5.2 * s,
                    cy + sa * 5.2 * s,
                    sw,
                    rgb,
                );
            }
        }
        MenuIcon::AutoStart => {
            draw_sdf_line(
                pixels,
                w,
                h,
                cx + 1.0 * s,
                cy - 4.5 * s,
                cx - 3.0 * s,
                cy + 0.3 * s,
                sw,
                rgb,
            );
            draw_sdf_line(
                pixels,
                w,
                h,
                cx - 3.0 * s,
                cy + 0.3 * s,
                cx + 3.0 * s,
                cy + 0.3 * s,
                sw,
                rgb,
            );
            draw_sdf_line(
                pixels,
                w,
                h,
                cx + 3.0 * s,
                cy + 0.3 * s,
                cx - 1.0 * s,
                cy + 4.5 * s,
                sw,
                rgb,
            );
        }
        MenuIcon::Exit => {
            draw_sdf_ring_open_top(pixels, w, h, cx, cy + 0.5 * s, 4.1 * s, sw, rgb);
            draw_sdf_line(pixels, w, h, cx, cy - 4.5 * s, cx, cy + 0.3 * s, sw, rgb);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_sdf_line(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    thickness: f32,
    rgb: (f32, f32, f32),
) {
    let half_t = thickness * 0.5;
    let pad = half_t + 1.5;
    let min_x = (x0.min(x1) - pad).floor().max(0.0) as usize;
    let max_x = ((x0.max(x1) + pad).ceil() as usize + 1).min(w);
    let min_y = (y0.min(y1) - pad).floor().max(0.0) as usize;
    let max_y = ((y0.max(y1) + pad).ceil() as usize + 1).min(h);

    let dx = x1 - x0;
    let dy = y1 - y0;
    let len_sq = (dx * dx + dy * dy).max(1e-6);

    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let t = (((px - x0) * dx + (py - y0) * dy) / len_sq).clamp(0.0, 1.0);
            let qx = x0 + dx * t;
            let qy = y0 + dy * t;
            let d = ((px - qx) * (px - qx) + (py - qy) * (py - qy)).sqrt() - half_t;
            let cov = (0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_pixel(pixels, w, x, y, rgb.0, rgb.1, rgb.2, cov);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_sdf_ring(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    cx: f32,
    cy: f32,
    radius: f32,
    thickness: f32,
    rgb: (f32, f32, f32),
) {
    let half_t = thickness * 0.5;
    let pad = radius + half_t + 1.5;
    let min_x = (cx - pad).floor().max(0.0) as usize;
    let max_x = ((cx + pad).ceil() as usize + 1).min(w);
    let min_y = (cy - pad).floor().max(0.0) as usize;
    let max_y = ((cy + pad).ceil() as usize + 1).min(h);
    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let d =
                (((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt() - radius).abs() - half_t;
            let cov = (0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_pixel(pixels, w, x, y, rgb.0, rgb.1, rgb.2, cov);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_sdf_ring_open_top(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    cx: f32,
    cy: f32,
    radius: f32,
    thickness: f32,
    rgb: (f32, f32, f32),
) {
    let half_t = thickness * 0.5;
    let pad = radius + half_t + 1.5;
    let min_x = (cx - pad).floor().max(0.0) as usize;
    let max_x = ((cx + pad).ceil() as usize + 1).min(w);
    let min_y = (cy - pad).floor().max(0.0) as usize;
    let max_y = ((cy + pad).ceil() as usize + 1).min(h);
    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let vx = px - cx;
            let vy = py - cy;
            if vy < 0.0 && vx.abs() < radius * 0.48 {
                continue;
            }
            let d = ((vx * vx + vy * vy).sqrt() - radius).abs() - half_t;
            let cov = (0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_pixel(pixels, w, x, y, rgb.0, rgb.1, rgb.2, cov);
            }
        }
    }
}

fn draw_sdf_circle_fill(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    cx: f32,
    cy: f32,
    radius: f32,
    rgb: (f32, f32, f32),
) {
    let pad = radius + 1.5;
    let min_x = (cx - pad).floor().max(0.0) as usize;
    let max_x = ((cx + pad).ceil() as usize + 1).min(w);
    let min_y = (cy - pad).floor().max(0.0) as usize;
    let max_y = ((cy + pad).ceil() as usize + 1).min(h);
    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let d = ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt() - radius;
            let cov = (0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_pixel(pixels, w, x, y, rgb.0, rgb.1, rgb.2, cov);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blend_pixel(pixels: &mut [u8], w: usize, x: usize, y: usize, r: f32, g: f32, b: f32, a: f32) {
    let idx = (y * w + x) * 4;
    let inv = 1.0 - a;
    let cur_b = f32::from(pixels[idx]);
    let cur_g = f32::from(pixels[idx + 1]);
    let cur_r = f32::from(pixels[idx + 2]);
    let cur_a = f32::from(pixels[idx + 3]) / 255.0;

    let out_b = (b * a + cur_b * inv).round().clamp(0.0, 255.0) as u8;
    let out_g = (g * a + cur_g * inv).round().clamp(0.0, 255.0) as u8;
    let out_r = (r * a + cur_r * inv).round().clamp(0.0, 255.0) as u8;
    let out_a = ((a + cur_a * inv) * 255.0).round().clamp(0.0, 255.0) as u8;

    pixels[idx] = out_b;
    pixels[idx + 1] = out_g;
    pixels[idx + 2] = out_r;
    pixels[idx + 3] = out_a;
}

fn rounded_box_sdf(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - (bx - r);
    let qy = py.abs() - (by - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn hit_test_item(state: &TrayMenuState, px: f32, py: f32) -> Option<usize> {
    let pad = (SHADOW_PAD * state.scale).round();
    let card_l = pad + 4.0 * state.scale;
    let card_r = (state.win_w as f32) - pad - 4.0 * state.scale;
    if px < card_l || px > card_r {
        return None;
    }
    state
        .items
        .iter()
        .position(|it| py >= (it.top_px as f32) && py < (it.bot_px as f32))
}

unsafe extern "system" fn tray_menu_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `GWLP_USERDATA` points to `TrayMenuState` while the popup modal loop runs.
    unsafe {
        if msg == WM_NCCREATE {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }

        if msg == WM_MOUSEACTIVATE {
            return LRESULT(MA_NOACTIVATE as isize);
        }

        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayMenuState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &mut *ptr;

        match msg {
            WM_TIMER => {
                if wparam.0 == GUARD_TIMER_ID {
                    if state.initial_fg_visible
                        && (!IsWindow(Some(state.initial_fg)).as_bool()
                            || !IsWindowVisible(state.initial_fg).as_bool())
                    {
                        state.closed = true;
                        return LRESULT(0);
                    }
                    let cur_fg = GetForegroundWindow();
                    if !cur_fg.is_invalid() && cur_fg != state.initial_fg {
                        state.closed = true;
                        return LRESULT(0);
                    }
                }
                LRESULT(0)
            }
            WM_MENU_DISMISS | WM_CANCELMODE => {
                state.closed = true;
                LRESULT(0)
            }
            WM_MENU_KEY => {
                let vk = wparam.0 as u16;
                if vk == VK_ESCAPE.0 {
                    state.closed = true;
                } else if vk == VK_UP.0 {
                    state.hovered = Some(match state.hovered {
                        Some(0) | None => ITEM_COUNT - 1,
                        Some(i) => i - 1,
                    });
                    let _ = present_menu(hwnd, state);
                } else if vk == VK_DOWN.0 {
                    state.hovered = Some(match state.hovered {
                        None => 0,
                        Some(i) => (i + 1) % ITEM_COUNT,
                    });
                    let _ = present_menu(hwnd, state);
                } else if vk == VK_RETURN.0
                    && let Some(idx) = state.hovered
                {
                    state.chosen = Some(state.items[idx].cmd);
                    state.closed = true;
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
                let hit = hit_test_item(state, px, py);
                if hit != state.hovered {
                    state.hovered = hit;
                    let _ = present_menu(hwnd, state);
                }
                let cursor_id = if hit.is_some() { IDC_HAND } else { IDC_ARROW };
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    let _ = SetCursor(Some(cur));
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                state.tracking_mouse = false;
                if state.hovered.is_some() {
                    state.hovered = None;
                    let _ = present_menu(hwnd, state);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                state.pressed = hit_test_item(state, px, py);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let was_pressed = state.pressed.take();
                if let Some(idx) = hit_test_item(state, px, py)
                    && (was_pressed.is_none() || was_pressed == Some(idx))
                {
                    state.chosen = Some(state.items[idx].cmd);
                }
                state.closed = true;
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let _ = KillTimer(Some(hwnd), GUARD_TIMER_ID);
                state.closed = true;
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
