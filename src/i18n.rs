//! Bilingual UI localization strings (`zh` / `en`).

use crate::config::HotkeySpec;
use crate::config::Language;

/// Selects a static localized string for `lang`.
#[must_use]
pub const fn pick(lang: Language, zh: &'static str, en: &'static str) -> &'static str {
    match lang {
        Language::Zh => zh,
        Language::En => en,
    }
}

/// Startup toast when global hotkey registration succeeds.
#[must_use]
pub fn toast_ready(lang: Language, hotkey_label: &str) -> (&'static str, String) {
    match lang {
        Language::Zh => (
            "Snniip 已就绪",
            format!("按 {hotkey_label} 截图 · 右键托盘打开设置"),
        ),
        Language::En => (
            "Snniip is Ready",
            format!("Press {hotkey_label} to capture · Right-click tray for Settings"),
        ),
    }
}

/// Startup toast when global hotkey registration fails due to conflict.
#[must_use]
pub fn toast_hotkey_conflict(lang: Language, hotkey_label: &str) -> (&'static str, String) {
    match lang {
        Language::Zh => (
            "Snniip 已启动（快捷键冲突）",
            format!("{hotkey_label} 已被占用 · 请在设置中修改"),
        ),
        Language::En => (
            "Snniip Started (Hotkey Conflict)",
            format!("{hotkey_label} is in use · Change it in Settings"),
        ),
    }
}

/// Toast shown when a newly requested hotkey is unavailable and previous one is kept.
#[must_use]
pub fn toast_hotkey_busy(lang: Language, fallback: HotkeySpec) -> (&'static str, String) {
    match lang {
        Language::Zh => ("快捷键已被占用", format!("已保留原快捷键: {fallback}")),
        Language::En => (
            "Hotkey Already in Use",
            format!("Kept previous hotkey: {fallback}"),
        ),
    }
}

/// Subtitle for the "copied to clipboard" toast.
#[must_use]
pub fn toast_copied_sub(
    lang: Language,
    width: u32,
    height: u32,
    auto_saved_name: Option<&str>,
) -> String {
    match (lang, auto_saved_name) {
        (Language::Zh, Some(name)) => format!("已保存: {name}"),
        (Language::En, Some(name)) => format!("Saved: {name}"),
        (Language::Zh, None) => format!("{width} × {height}  ·  点击或稍后自动收起"),
        (Language::En, None) => format!("{width} × {height}  ·  Click or auto-dismiss"),
    }
}

/// Subtitle for the "screenshot saved" toast.
#[must_use]
pub fn toast_saved_sub(lang: Language, file_name: &str) -> String {
    match lang {
        Language::Zh => format!("{file_name} · 点击定位文件"),
        Language::En => format!("{file_name} · Click to reveal file"),
    }
}

/// Status text shown after recording a new hotkey in Settings or Welcome UI.
#[must_use]
pub fn status_hotkey_recorded(lang: Language, spec: HotkeySpec) -> String {
    match lang {
        Language::Zh => format!("已设置快捷键: {spec}"),
        Language::En => format!("Shortcut set to: {spec}"),
    }
}
