//! Global hotkey specification, parsing, and formatting.

use std::fmt;
use std::str::FromStr;

use windows::Win32::UI::Input::KeyboardAndMouse::HOT_KEY_MODIFIERS;
use windows::Win32::UI::Input::KeyboardAndMouse::MOD_ALT;
use windows::Win32::UI::Input::KeyboardAndMouse::MOD_CONTROL;
use windows::Win32::UI::Input::KeyboardAndMouse::MOD_NOREPEAT;
use windows::Win32::UI::Input::KeyboardAndMouse::MOD_SHIFT;
use windows::Win32::UI::Input::KeyboardAndMouse::MOD_WIN;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_DELETE;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_END;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_F1;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_F12;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_HOME;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_INSERT;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SNAPSHOT;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SPACE;

/// Modifier bitmask stored in config (matches Win32 MOD_ALT/CONTROL/SHIFT/WIN bits).
pub const MOD_MASK_ALT: u32 = 0x0001;
pub const MOD_MASK_CTRL: u32 = 0x0002;
pub const MOD_MASK_SHIFT: u32 = 0x0004;
pub const MOD_MASK_WIN: u32 = 0x0008;

/// Serializable global hotkey combination.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HotkeySpec {
    pub modifiers: u32,
    pub vk: u32,
}

impl HotkeySpec {
    /// Creates a new hotkey specification.
    #[must_use]
    pub const fn new(modifiers: u32, vk: u32) -> Self {
        Self { modifiers, vk }
    }

    /// Returns whether the hotkey is valid for system-wide registration.
    ///
    /// PrintScreen can be registered bare; other keys require at least one modifier.
    #[must_use]
    pub fn is_valid(self) -> bool {
        if self.vk == 0 || is_modifier_vk(self.vk) {
            return false;
        }
        self.modifiers != 0 || self.vk == u32::from(VK_SNAPSHOT.0)
    }

    /// Converts modifiers into Win32 `HOT_KEY_MODIFIERS` with `MOD_NOREPEAT`.
    #[must_use]
    pub fn win32_modifiers(self) -> HOT_KEY_MODIFIERS {
        let mut flags = MOD_NOREPEAT;
        if (self.modifiers & MOD_MASK_ALT) != 0 {
            flags |= MOD_ALT;
        }
        if (self.modifiers & MOD_MASK_CTRL) != 0 {
            flags |= MOD_CONTROL;
        }
        if (self.modifiers & MOD_MASK_SHIFT) != 0 {
            flags |= MOD_SHIFT;
        }
        if (self.modifiers & MOD_MASK_WIN) != 0 {
            flags |= MOD_WIN;
        }
        flags
    }
}

impl Default for HotkeySpec {
    fn default() -> Self {
        Self {
            modifiers: MOD_MASK_ALT,
            vk: u32::from(b'A'),
        }
    }
}

impl fmt::Display for HotkeySpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts: Vec<String> = Vec::new();
        if (self.modifiers & MOD_MASK_CTRL) != 0 {
            parts.push("Ctrl".to_owned());
        }
        if (self.modifiers & MOD_MASK_ALT) != 0 {
            parts.push("Alt".to_owned());
        }
        if (self.modifiers & MOD_MASK_SHIFT) != 0 {
            parts.push("Shift".to_owned());
        }
        if (self.modifiers & MOD_MASK_WIN) != 0 {
            parts.push("Win".to_owned());
        }
        parts.push(vk_to_name(self.vk));
        write!(f, "{}", parts.join("+"))
    }
}

impl FromStr for HotkeySpec {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut modifiers: u32 = 0;
        let mut vk: Option<u32> = None;

        for raw in s.split('+') {
            let token = raw.trim();
            if token.is_empty() {
                continue;
            }
            match token.to_ascii_uppercase().as_str() {
                "CTRL" | "CONTROL" => modifiers |= MOD_MASK_CTRL,
                "ALT" | "MENU" => modifiers |= MOD_MASK_ALT,
                "SHIFT" => modifiers |= MOD_MASK_SHIFT,
                "WIN" | "SUPER" => modifiers |= MOD_MASK_WIN,
                other => {
                    let parsed = name_to_vk(other)
                        .ok_or_else(|| format!("unrecognized key token '{token}'"))?;
                    vk = Some(parsed);
                }
            }
        }

        let Some(key_vk) = vk else {
            return Err("missing primary key in hotkey".to_owned());
        };
        let spec = Self {
            modifiers,
            vk: key_vk,
        };
        if !spec.is_valid() {
            return Err(format!(
                "hotkey '{s}' requires a modifier (except PrintScreen)"
            ));
        }
        Ok(spec)
    }
}

/// Returns true if `vk` is a modifier-only virtual key.
#[must_use]
pub fn is_modifier_vk(vk: u32) -> bool {
    matches!(
        vk,
        0x10 | 0x11 | 0x12 | 0xA0..=0xA5 | 0x5B | 0x5C
    )
}

fn vk_to_name(vk: u32) -> String {
    if (u32::from(b'A')..=u32::from(b'Z')).contains(&vk)
        || (u32::from(b'0')..=u32::from(b'9')).contains(&vk)
    {
        return char::from(vk as u8).to_string();
    }
    let f1 = u32::from(VK_F1.0);
    let f12 = u32::from(VK_F12.0);
    if (f1..=f12).contains(&vk) {
        return format!("F{}", vk - f1 + 1);
    }
    if vk == u32::from(VK_SNAPSHOT.0) {
        return "PrintScreen".to_owned();
    }
    if vk == u32::from(VK_SPACE.0) {
        return "Space".to_owned();
    }
    if vk == u32::from(VK_INSERT.0) {
        return "Insert".to_owned();
    }
    if vk == u32::from(VK_DELETE.0) {
        return "Delete".to_owned();
    }
    if vk == u32::from(VK_HOME.0) {
        return "Home".to_owned();
    }
    if vk == u32::from(VK_END.0) {
        return "End".to_owned();
    }
    match vk {
        0xC0 => "`".to_owned(),
        0xBD => "-".to_owned(),
        0xBB => "=".to_owned(),
        0xDB => "[".to_owned(),
        0xDD => "]".to_owned(),
        0xDC => "\\".to_owned(),
        0xBA => ";".to_owned(),
        0xDE => "'".to_owned(),
        0xBC => ",".to_owned(),
        0xBE => ".".to_owned(),
        0xBF => "/".to_owned(),
        _ => format!("VK_{vk:02X}"),
    }
}

fn name_to_vk(name: &str) -> Option<u32> {
    if name.len() == 1 {
        let b = name.as_bytes()[0];
        if b.is_ascii_uppercase() || b.is_ascii_digit() {
            return Some(u32::from(b));
        }
        return match b {
            b'`' => Some(0xC0),
            b'-' => Some(0xBD),
            b'=' => Some(0xBB),
            b'[' => Some(0xDB),
            b']' => Some(0xDD),
            b'\\' => Some(0xDC),
            b';' => Some(0xBA),
            b'\'' => Some(0xDE),
            b',' => Some(0xBC),
            b'.' => Some(0xBE),
            b'/' => Some(0xBF),
            _ => None,
        };
    }

    if let Some(rest) = name.strip_prefix('F')
        && let Ok(num) = rest.parse::<u32>()
        && (1..=12).contains(&num)
    {
        return Some(u32::from(VK_F1.0) + num - 1);
    }

    if let Some(hex) = name.strip_prefix("VK_")
        && let Ok(val) = u32::from_str_radix(hex, 16)
    {
        return Some(val);
    }

    match name {
        "PRINTSCREEN" | "PRTSC" | "SNAPSHOT" => Some(u32::from(VK_SNAPSHOT.0)),
        "SPACE" => Some(u32::from(VK_SPACE.0)),
        "INSERT" | "INS" => Some(u32::from(VK_INSERT.0)),
        "DELETE" | "DEL" => Some(u32::from(VK_DELETE.0)),
        "HOME" => Some(u32::from(VK_HOME.0)),
        "END" => Some(u32::from(VK_END.0)),
        _ => None,
    }
}
