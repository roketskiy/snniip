//! Persistent user settings stored in `%APPDATA%\snniip\config.toml`.

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;

use serde::Deserialize;
use serde::Serialize;

use super::hotkey::HotkeySpec;

/// Visual theme for the Mac-inspired overlay and settings UI.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

/// User interface display language.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Zh,
    En,
}

/// Application configuration persisted on disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppConfig {
    pub hotkey: HotkeySpec,
    pub save_dir: PathBuf,
    pub theme: ThemeMode,
    pub language: Language,
    pub adapt_window_corners: bool,
    pub auto_save_on_copy: bool,
    pub auto_start: bool,
    pub onboarding_completed: bool,
}

#[derive(Debug, Deserialize, Serialize)]
struct StoredConfig {
    hotkey: String,
    save_dir: String,
    theme: ThemeMode,
    #[serde(default)]
    language: Language,
    adapt_window_corners: bool,
    auto_save_on_copy: bool,
    auto_start: bool,
    #[serde(default)]
    onboarding_completed: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            hotkey: HotkeySpec::default(),
            save_dir: default_save_dir(),
            theme: ThemeMode::Light,
            language: Language::Zh,
            adapt_window_corners: true,
            auto_save_on_copy: false,
            auto_start: false,
            onboarding_completed: false,
        }
    }
}

impl AppConfig {
    /// Returns the default configuration file path under `%APPDATA%\snniip\config.toml`.
    #[must_use]
    pub fn default_config_path() -> PathBuf {
        let base = env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("snniip").join("config.toml")
    }

    /// Loads configuration from `default_config_path()`, falling back to defaults if absent or invalid.
    #[must_use]
    pub fn load() -> Self {
        let path = Self::default_config_path();
        Self::load_from(&path)
    }

    /// Loads configuration from an explicit TOML path.
    #[must_use]
    pub fn load_from(path: &Path) -> Self {
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(parsed) = toml::from_str::<StoredConfig>(&content) else {
            return Self::default();
        };
        let hotkey = HotkeySpec::from_str(&parsed.hotkey).unwrap_or_default();
        let save_dir = if parsed.save_dir.trim().is_empty() {
            default_save_dir()
        } else {
            PathBuf::from(parsed.save_dir)
        };
        Self {
            hotkey,
            save_dir,
            theme: parsed.theme,
            language: parsed.language,
            adapt_window_corners: parsed.adapt_window_corners,
            auto_save_on_copy: parsed.auto_save_on_copy,
            auto_start: parsed.auto_start,
            onboarding_completed: parsed.onboarding_completed,
        }
    }

    /// Saves configuration to `default_config_path()`.
    pub fn save(&self) -> Result<(), String> {
        let path = Self::default_config_path();
        self.save_to(&path)
    }

    /// Saves configuration to an explicit TOML path, creating parent directories if needed.
    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("failed to create config directory: {err}"))?;
        }
        let stored = StoredConfig {
            hotkey: self.hotkey.to_string(),
            save_dir: self.save_dir.to_string_lossy().into_owned(),
            theme: self.theme,
            language: self.language,
            adapt_window_corners: self.adapt_window_corners,
            auto_save_on_copy: self.auto_save_on_copy,
            auto_start: self.auto_start,
            onboarding_completed: self.onboarding_completed,
        };
        let text = toml::to_string_pretty(&stored)
            .map_err(|err| format!("failed to serialize config: {err}"))?;
        fs::write(path, text).map_err(|err| format!("failed to write config: {err}"))
    }

    /// Ensures the configured screenshot save directory exists and returns it.
    pub fn ensure_save_dir(&self) -> Result<&Path, String> {
        fs::create_dir_all(&self.save_dir)
            .map_err(|err| format!("failed to create save directory: {err}"))?;
        Ok(&self.save_dir)
    }
}

/// Returns the default screenshot save directory (`%USERPROFILE%\Pictures\Snniip`).
#[must_use]
pub fn default_save_dir() -> PathBuf {
    let home = env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join("Pictures").join("Snniip")
}
