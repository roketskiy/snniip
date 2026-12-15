//! Windows auto-start registry integration (`HKCU\...\Run`).

use std::env;

use windows::Win32::System::Registry::HKEY;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Registry::KEY_SET_VALUE;
use windows::Win32::System::Registry::REG_OPTION_RESERVED;
use windows::Win32::System::Registry::REG_SZ;
use windows::Win32::System::Registry::RegCloseKey;
use windows::Win32::System::Registry::RegDeleteValueW;
use windows::Win32::System::Registry::RegOpenKeyExW;
use windows::Win32::System::Registry::RegSetValueExW;
use windows::core::w;

/// Enables or disables launching Snniip on Windows sign-in.
pub fn set_auto_start(enabled: bool) -> Result<(), String> {
    let mut hkey = HKEY::default();
    let subkey = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

    // SAFETY: Opens the current user's Run key with `KEY_SET_VALUE` permission.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey,
            Some(REG_OPTION_RESERVED.0),
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status.is_err() {
        return Err(format!("RegOpenKeyExW failed: {:?}", status));
    }

    let result = if enabled {
        let exe_path = env::current_exe()
            .map_err(|err| format!("current_exe failed: {err}"))?;
        let quoted = format!("\"{}\"", exe_path.to_string_lossy());
        let wide: Vec<u16> = quoted.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide` is null-terminated UTF-16 and `bytes` views its initialized memory.
        let bytes = unsafe {
            std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2)
        };
        // SAFETY: `hkey` is an open registry key and `bytes` is a valid `REG_SZ` payload.
        let write_status = unsafe { RegSetValueExW(hkey, w!("Snniip"), None, REG_SZ, Some(bytes)) };
        if write_status.is_err() {
            Err(format!("RegSetValueExW failed: {:?}", write_status))
        } else {
            Ok(())
        }
    } else {
        // SAFETY: `hkey` is an open registry key; missing value is treated as already disabled.
        let _ = unsafe { RegDeleteValueW(hkey, w!("Snniip")) };
        Ok(())
    };

    // SAFETY: `hkey` was opened by `RegOpenKeyExW`.
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    result
}
