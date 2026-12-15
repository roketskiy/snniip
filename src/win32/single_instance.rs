//! Single-instance mutex guard and wake-up broadcast message.

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Foundation::ERROR_ALREADY_EXISTS;
use windows::Win32::Foundation::GetLastError;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;
use windows::Win32::UI::WindowsAndMessaging::HWND_MESSAGE;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW;
use windows::core::PCWSTR;
use windows::core::w;

/// Window class name of the persistent background `HWND_MESSAGE` host.
pub const APP_HOST_CLASS: PCWSTR = w!("SnniipAppHostClass");
/// Window title of the persistent background `HWND_MESSAGE` host.
pub const APP_HOST_TITLE: PCWSTR = w!("SnniipHost");

/// Finds the active background host `HWND_MESSAGE` window, if running.
#[must_use]
pub fn find_app_host_hwnd() -> Option<HWND> {
    // SAFETY: Queries message-only windows using valid static UTF-16 class/title literals.
    unsafe { FindWindowExW(Some(HWND_MESSAGE), None, APP_HOST_CLASS, APP_HOST_TITLE).ok() }
}

/// Registers or retrieves the custom Win32 message used to wake an existing instance.
#[must_use]
pub fn wake_message_id() -> u32 {
    // SAFETY: `RegisterWindowMessageW` takes a valid null-terminated UTF-16 literal.
    unsafe { RegisterWindowMessageW(w!("Snniip.WakeAndCapture.Message")) }
}

/// Registers or retrieves the custom Win32 message telling the host to reload config.
#[must_use]
pub fn reload_config_message_id() -> u32 {
    // SAFETY: `RegisterWindowMessageW` takes a valid null-terminated UTF-16 literal.
    unsafe { RegisterWindowMessageW(w!("Snniip.ReloadConfig.Message")) }
}

/// Registers or retrieves the custom Win32 message telling the host to spawn a Pin window.
#[must_use]
pub fn spawn_pin_message_id() -> u32 {
    // SAFETY: `RegisterWindowMessageW` takes a valid null-terminated UTF-16 literal.
    unsafe { RegisterWindowMessageW(w!("Snniip.SpawnPin.Message")) }
}

/// RAII guard holding the named single-instance mutex.
pub struct SingleInstanceGuard {
    handle: HANDLE,
}

impl SingleInstanceGuard {
    /// Attempts to acquire the global mutex.
    ///
    /// Returns `Ok(Some(guard))` if this process is the primary instance,
    /// or `Ok(None)` if another instance is already running (and notifies it).
    pub fn acquire() -> Result<Option<Self>, String> {
        // SAFETY: `CreateMutexW` is called with a static UTF-16 name and no security descriptor.
        let handle = unsafe { CreateMutexW(None, false, w!("Local\\SnniipSingleInstanceMutex")) }
            .map_err(|err| format!("CreateMutexW failed: {err}"))?;

        // SAFETY: `GetLastError` reads the calling thread's last Win32 error code immediately after `CreateMutexW`.
        let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        if already_exists {
            // SAFETY: `handle` is a valid mutex handle returned by `CreateMutexW`.
            unsafe {
                let _ = CloseHandle(handle);
            }
            let msg = wake_message_id();
            if msg != 0
                && let Some(host) = find_app_host_hwnd()
            {
                // SAFETY: `host` is the active `HWND_MESSAGE` host window found above.
                unsafe {
                    let _ = PostMessageW(Some(host), msg, WPARAM(0), LPARAM(0));
                }
            }
            return Ok(None);
        }

        Ok(Some(Self { handle }))
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: `self.handle` was created by `CreateMutexW` and has not been closed yet.
            unsafe {
                let _ = CloseHandle(self.handle);
            }
        }
    }
}
