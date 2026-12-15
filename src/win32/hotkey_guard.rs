//! RAII wrapper for global hotkey registration (`RegisterHotKey`).

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::RegisterHotKey;
use windows::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;

use crate::config::HotkeySpec;

/// Default Win32 hotkey ID used by the capture shortcut.
pub const CAPTURE_HOTKEY_ID: i32 = 1;

/// Owns a registered global hotkey and automatically unregisters it on drop or replacement.
pub struct HotkeyGuard {
    hwnd: HWND,
    id: i32,
    spec: Option<HotkeySpec>,
}

impl HotkeyGuard {
    /// Creates an unregistered hotkey guard bound to `hwnd` and `id`.
    #[must_use]
    pub const fn new(hwnd: HWND, id: i32) -> Self {
        Self {
            hwnd,
            id,
            spec: None,
        }
    }

    /// Registers or hot-swaps the active hotkey.
    ///
    /// If registering the new hotkey fails, attempts to restore the previous hotkey.
    pub fn register(&mut self, spec: HotkeySpec) -> Result<(), String> {
        if !spec.is_valid() {
            return Err(format!("invalid hotkey specification: {spec}"));
        }
        let previous = self.spec;
        self.unregister();

        // SAFETY: `self.hwnd` is a valid message window owned by the current thread.
        let res =
            unsafe { RegisterHotKey(Some(self.hwnd), self.id, spec.win32_modifiers(), spec.vk) };
        match res {
            Ok(()) => {
                self.spec = Some(spec);
                Ok(())
            }
            Err(err) => {
                if let Some(prev) = previous {
                    // SAFETY: Restoring previously valid hotkey on the same thread window.
                    let _ = unsafe {
                        RegisterHotKey(Some(self.hwnd), self.id, prev.win32_modifiers(), prev.vk)
                    };
                    self.spec = Some(prev);
                }
                Err(format!(
                    "failed to register hotkey '{spec}' (may conflict with another app): {err}"
                ))
            }
        }
    }

    /// Unregisters the hotkey if currently active.
    pub fn unregister(&mut self) {
        if self.spec.take().is_some() {
            // SAFETY: `self.hwnd` and `self.id` match an active `RegisterHotKey` call.
            unsafe {
                let _ = UnregisterHotKey(Some(self.hwnd), self.id);
            }
        }
    }

    /// Returns the currently registered hotkey, if any.
    #[must_use]
    pub const fn current(&self) -> Option<HotkeySpec> {
        self.spec
    }
}

impl Drop for HotkeyGuard {
    fn drop(&mut self) {
        self.unregister();
    }
}
