//! System tray icon (with procedural Mac-style HICON) and context menu.

use std::ptr;

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::BI_RGB;
use windows::Win32::Graphics::Gdi::BITMAPINFO;
use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
use windows::Win32::Graphics::Gdi::CreateBitmap;
use windows::Win32::Graphics::Gdi::CreateCompatibleDC;
use windows::Win32::Graphics::Gdi::CreateDIBSection;
use windows::Win32::Graphics::Gdi::DIB_RGB_COLORS;
use windows::Win32::Graphics::Gdi::DeleteDC;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::UI::Shell::NIF_ICON;
use windows::Win32::UI::Shell::NIF_MESSAGE;
use windows::Win32::UI::Shell::NIF_TIP;
use windows::Win32::UI::Shell::NIM_ADD;
use windows::Win32::UI::Shell::NIM_DELETE;
use windows::Win32::UI::Shell::NIM_MODIFY;
use windows::Win32::UI::Shell::NOTIFYICONDATAW;
use windows::Win32::UI::Shell::Shell_NotifyIconW;
use windows::Win32::UI::WindowsAndMessaging::AppendMenuW;
use windows::Win32::UI::WindowsAndMessaging::CreateIconIndirect;
use windows::Win32::UI::WindowsAndMessaging::CreatePopupMenu;
use windows::Win32::UI::WindowsAndMessaging::DestroyIcon;
use windows::Win32::UI::WindowsAndMessaging::DestroyMenu;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::UI::WindowsAndMessaging::HICON;
use windows::Win32::UI::WindowsAndMessaging::ICONINFO;
use windows::Win32::UI::WindowsAndMessaging::MF_CHECKED;
use windows::Win32::UI::WindowsAndMessaging::MF_SEPARATOR;
use windows::Win32::UI::WindowsAndMessaging::MF_STRING;
use windows::Win32::UI::WindowsAndMessaging::MF_UNCHECKED;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::TPM_BOTTOMALIGN;
use windows::Win32::UI::WindowsAndMessaging::TPM_LEFTALIGN;
use windows::Win32::UI::WindowsAndMessaging::TPM_RETURNCMD;
use windows::Win32::UI::WindowsAndMessaging::TrackPopupMenu;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;
use windows::core::PCWSTR;

/// Custom window message ID used for tray icon notifications.
pub const WM_TRAY_ICON: u32 = WM_APP + 10;

/// Actions returned from the tray context menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrayCommand {
    CaptureNow = 1001,
    CaptureDelayed3s = 1002,
    OpenSaveDir = 1003,
    OpenSettings = 1004,
    ToggleAutoStart = 1005,
    Exit = 1006,
}

impl TrayCommand {
    fn from_id(id: u32) -> Option<Self> {
        match id {
            1001 => Some(Self::CaptureNow),
            1002 => Some(Self::CaptureDelayed3s),
            1003 => Some(Self::OpenSaveDir),
            1004 => Some(Self::OpenSettings),
            1005 => Some(Self::ToggleAutoStart),
            1006 => Some(Self::Exit),
            _ => None,
        }
    }
}

/// Manages the Win32 notification area icon and procedural HICON lifetime.
pub struct TrayIcon {
    hwnd: HWND,
    hicon: HICON,
    added: bool,
}

impl TrayIcon {
    /// Registers the tray icon on `hwnd` with the current hotkey hint.
    pub fn create(hwnd: HWND, hotkey_label: &str) -> Result<Self, String> {
        let hicon = create_mac_tray_icon()?;
        let mut nid = build_nid(hwnd, hicon, &format!("Snniip ({hotkey_label})"));
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY_ICON;

        // SAFETY: `nid` is fully initialized with valid `hwnd`, `hicon`, and null-terminated `szTip`.
        let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) };
        if !ok.as_bool() {
            // SAFETY: `hicon` was created by `create_mac_tray_icon` and must be destroyed on error.
            unsafe {
                let _ = DestroyIcon(hicon);
            }
            return Err("Shell_NotifyIconW(NIM_ADD) failed".to_owned());
        }

        Ok(Self {
            hwnd,
            hicon,
            added: true,
        })
    }

    /// Updates the tray tooltip text (for example after changing the hotkey).
    pub fn update_tooltip(&self, hotkey_label: &str) {
        if !self.added {
            return;
        }
        let mut nid = build_nid(
            self.hwnd,
            self.hicon,
            &format!("Snniip ({hotkey_label})"),
        );
        nid.uFlags = NIF_TIP;
        // SAFETY: `nid` points to an active tray icon owned by `self.hwnd`.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    /// Displays the native context menu at the cursor position and returns the chosen command.
    #[must_use]
    pub fn show_context_menu(
        &self,
        hotkey_label: &str,
        auto_start: bool,
    ) -> Option<TrayCommand> {
        // SAFETY: `CreatePopupMenu` creates an empty HMENU owned by this function.
        let Ok(hmenu) = (unsafe { CreatePopupMenu() }) else {
            return None;
        };

        let capture_label = wide_z(&format!("立即截图 ({hotkey_label})"));
        let delay_label = wide_z("延迟 3 秒截图");
        let folder_label = wide_z("打开保存目录");
        let settings_label = wide_z("偏好设置...");
        let autostart_label = wide_z("开机自启动");
        let exit_label = wide_z("退出 Snniip");

        let auto_flags = if auto_start {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING | MF_UNCHECKED
        };

        // SAFETY: `hmenu` is valid and all `wide_z` buffers remain alive across `AppendMenuW` calls.
        unsafe {
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                TrayCommand::CaptureNow as usize,
                PCWSTR(capture_label.as_ptr()),
            );
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                TrayCommand::CaptureDelayed3s as usize,
                PCWSTR(delay_label.as_ptr()),
            );
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                TrayCommand::OpenSaveDir as usize,
                PCWSTR(folder_label.as_ptr()),
            );
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                TrayCommand::OpenSettings as usize,
                PCWSTR(settings_label.as_ptr()),
            );
            let _ = AppendMenuW(
                hmenu,
                auto_flags,
                TrayCommand::ToggleAutoStart as usize,
                PCWSTR(autostart_label.as_ptr()),
            );
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                TrayCommand::Exit as usize,
                PCWSTR(exit_label.as_ptr()),
            );
        }

        let mut pt = POINT::default();
        // SAFETY: `pt` is a valid stack `POINT`, `SetForegroundWindow` ensures menu dismissal on click-away.
        let cmd_id = unsafe {
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(self.hwnd);
            let chosen = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
                pt.x,
                pt.y,
                Some(0),
                self.hwnd,
                None,
            );
            let _ = DestroyMenu(hmenu);
            chosen.0 as u32
        };

        TrayCommand::from_id(cmd_id)
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        if self.added {
            let nid = build_nid(self.hwnd, self.hicon, "");
            // SAFETY: Removes the registered tray icon before destroying `self.hicon`.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            self.added = false;
        }
        if !self.hicon.is_invalid() {
            // SAFETY: `self.hicon` was created by `CreateIconIndirect` and has not been destroyed.
            unsafe {
                let _ = DestroyIcon(self.hicon);
            }
        }
    }
}

fn build_nid(hwnd: HWND, hicon: HICON, tip: &str) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        hIcon: hicon,
        ..Default::default()
    };
    let encoded: Vec<u16> = tip.encode_utf16().collect();
    let max_len = nid.szTip.len().saturating_sub(1);
    let count = encoded.len().min(max_len);
    nid.szTip[..count].copy_from_slice(&encoded[..count]);
    nid
}

fn wide_z(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Procedurally renders a crisp 32x32 Mac-style rounded squircle icon with viewfinder accents.
fn create_mac_tray_icon() -> Result<HICON, String> {
    const SIZE: i32 = 32;
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: SIZE,
            biHeight: -SIZE,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        bmiColors: [Default::default(); 1],
    };

    let mut bits_ptr: *mut core::ffi::c_void = ptr::null_mut();
    // SAFETY: Creates a memory DC and top-down 32bpp DIB section for icon pixel synthesis.
    let (hdc, color_bmp) = unsafe {
        let hdc = CreateCompatibleDC(None);
        let bmp = CreateDIBSection(Some(hdc), &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
            .map_err(|err| {
                let _ = DeleteDC(hdc);
                format!("CreateDIBSection failed: {err}")
            })?;
        (hdc, bmp)
    };

    if bits_ptr.is_null() {
        // SAFETY: Releases GDI handles on null DIB pointer.
        unsafe {
            let _ = DeleteObject(color_bmp.into());
            let _ = DeleteDC(hdc);
        }
        return Err("CreateDIBSection returned null pixel pointer".to_owned());
    }

    let pixel_count = (SIZE * SIZE) as usize;
    // SAFETY: `bits_ptr` points to `SIZE * SIZE * 4` writable bytes allocated by `CreateDIBSection`.
    let pixels = unsafe { std::slice::from_raw_parts_mut(bits_ptr.cast::<u32>(), pixel_count) };
    render_tray_squircle(pixels, SIZE as f32);

    // SAFETY: Creates a monochrome mask bitmap and builds the HICON from color + mask bitmaps.
    let icon_res = unsafe {
        let mask_bmp: HBITMAP = CreateBitmap(SIZE, SIZE, 1, 1, None);
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let hicon = CreateIconIndirect(&info)
            .map_err(|err| format!("CreateIconIndirect failed: {err}"));
        let _ = DeleteObject(mask_bmp.into());
        let _ = DeleteObject(color_bmp.into());
        let _ = DeleteDC(hdc);
        hicon
    };

    icon_res
}

fn render_tray_squircle(pixels: &mut [u32], size: f32) {
    let half = size * 0.5;
    let body_half = 12.5_f32;
    let radius = 5.5_f32;

    for y in 0..(size as usize) {
        for x in 0..(size as usize) {
            let px = x as f32 + 0.5 - half;
            let py = y as f32 + 0.5 - half;
            let dist = rounded_box_sdf(px, py, body_half, body_half, radius);
            let alpha = (0.5 - dist).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                pixels[y * (size as usize) + x] = 0;
                continue;
            }

            // Subtle vertical metallic-blue gradient with crisp white viewfinder corners.
            let t = ((py + body_half) / (2.0 * body_half)).clamp(0.0, 1.0);
            let mut r = 18.0 + t * 14.0;
            let mut g = 132.0 - t * 28.0;
            let mut b = 255.0 - t * 18.0;

            // Top 1px inner highlight for micro-skeuomorphic depth.
            if dist > -1.3 && py < -4.0 {
                r = (r + 45.0).min(255.0);
                g = (g + 45.0).min(255.0);
                b = 255.0;
            }

            // Center viewfinder frame + aperture dot.
            let ax = px.abs();
            let ay = py.abs();
            let in_bracket_h = (5.0..=7.2).contains(&ay) && (2.2..=7.2).contains(&ax);
            let in_bracket_v = (5.0..=7.2).contains(&ax) && (2.2..=7.2).contains(&ay);
            let dot = (px * px + py * py).sqrt() <= 2.2;
            if in_bracket_h || in_bracket_v || dot {
                r = 255.0;
                g = 255.0;
                b = 255.0;
            }

            let a8 = (alpha * 255.0).round() as u32;
            let r8 = ((r * alpha).round() as u32).min(255);
            let g8 = ((g * alpha).round() as u32).min(255);
            let b8 = ((b * alpha).round() as u32).min(255);
            pixels[y * (size as usize) + x] = (a8 << 24) | (r8 << 16) | (g8 << 8) | b8;
        }
    }
}

fn rounded_box_sdf(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - (bx - r);
    let qy = py.abs() - (by - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}
