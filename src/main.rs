#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod config;
mod ui;
mod win32;

fn main() {
    win32::enable_per_monitor_dpi();
    let cfg = config::AppConfig::load();
    println!(
        "snniip scaffold initialized: hotkey={}, save_dir={}",
        cfg.hotkey,
        cfg.save_dir.display()
    );
}
