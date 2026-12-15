//! Win32 FFI wrappers with explicit safety invariants.

pub mod clipboard;
pub mod dialogs;
pub mod dpi;
pub mod hotkey_guard;
pub mod memory;
pub mod single_instance;
pub mod startup;
pub mod tray;

pub use clipboard::copy_bgra_image;
pub use clipboard::copy_unicode_text;
pub use clipboard::read_clipboard_formats;
pub use dialogs::pick_folder;
pub use dialogs::save_png_dialog;
pub use dpi::ScreenBounds;
pub use dpi::enable_per_monitor_dpi;
pub use dpi::virtual_screen_bounds;
pub use hotkey_guard::HotkeyGuard;
pub use memory::trim_process_memory;
pub use single_instance::SingleInstanceGuard;
pub use startup::set_auto_start;
pub use tray::TrayCommand;
pub use tray::TrayIcon;
