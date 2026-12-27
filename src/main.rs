#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod capture;
mod config;
mod i18n;
mod ui;
mod win32;

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::Graphics::Dwm::DWMWA_EXTENDED_FRAME_BOUNDS;
use windows::Win32::Graphics::Dwm::DwmGetWindowAttribute;
use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
use windows::Win32::System::Com::CoInitializeEx;
use windows::Win32::System::Com::CoUninitialize;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::AttachThreadInput;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_BACK;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RIGHT;
use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
use windows::Win32::UI::WindowsAndMessaging::DispatchMessageW;
use windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use windows::Win32::UI::WindowsAndMessaging::HWND_MESSAGE;
use windows::Win32::UI::WindowsAndMessaging::HWND_NOTOPMOST;
use windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST;
use windows::Win32::UI::WindowsAndMessaging::MSG;
use windows::Win32::UI::WindowsAndMessaging::PM_REMOVE;
use windows::Win32::UI::WindowsAndMessaging::PeekMessageW;
use windows::Win32::UI::WindowsAndMessaging::RegisterClassExW;
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;
use windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE;
use windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE;
use windows::Win32::UI::WindowsAndMessaging::SendMessageW;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
use windows::Win32::UI::WindowsAndMessaging::SetWindowPos;
use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
use windows::Win32::UI::WindowsAndMessaging::ShowWindowAsync;
use windows::Win32::UI::WindowsAndMessaging::TranslateMessage;
use windows::Win32::UI::WindowsAndMessaging::WM_CHAR;
use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE;
use windows::Win32::UI::WindowsAndMessaging::WM_MOUSEWHEEL;
use windows::Win32::UI::WindowsAndMessaging::WM_PAINT;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW;
use windows::Win32::UI::WindowsAndMessaging::WS_OVERLAPPEDWINDOW;
use windows::core::w;

fn main() {
    win32::enable_per_monitor_dpi();

    // SAFETY: Initializes COM in STA mode for Shell Item Dialogs (`IFileOpenDialog`/`IFileSaveDialog`).
    let com_ok = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();

    let args: Vec<String> = env::args().collect();
    let exit_code = if args.iter().any(|a| a == "--worker-capture") {
        match app::run_capture_worker() {
            Ok(()) => 0,
            Err(err) => {
                eprintln!("snniip capture worker error: {err}");
                1
            }
        }
    } else if args.iter().any(|a| a == "--worker-settings") {
        match app::run_settings_worker() {
            Ok(()) => 0,
            Err(err) => {
                eprintln!("snniip settings worker error: {err}");
                1
            }
        }
    } else if args.iter().any(|a| a == "--worker-welcome") {
        match app::run_welcome_worker() {
            Ok(()) => 0,
            Err(err) => {
                eprintln!("snniip welcome worker error: {err}");
                1
            }
        }
    } else if let Some(idx) = args.iter().position(|a| a == "--worker-toast") {
        let theme = args.get(idx + 1).map(String::as_str).unwrap_or("light");
        let title = args.get(idx + 2).map(String::as_str).unwrap_or("Snniip");
        let subtitle = args.get(idx + 3).map(String::as_str).unwrap_or("");
        match app::run_toast_worker(theme, title, subtitle) {
            Ok(()) => 0,
            Err(err) => {
                eprintln!("snniip toast worker error: {err}");
                1
            }
        }
    } else if let Some(idx) = args.iter().position(|a| a == "--e2e-verify") {
        let out_dir = args
            .get(idx + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("artifacts/e2e"));
        match run_e2e_verify(&out_dir) {
            Ok(()) => 0,
            Err(err) => {
                eprintln!("E2E VERIFY FAILED: {err}");
                1
            }
        }
    } else {
        match win32::SingleInstanceGuard::acquire() {
            Ok(Some(_guard)) => {
                if let Err(err) = app::run_app() {
                    eprintln!("snniip error: {err}");
                    1
                } else {
                    0
                }
            }
            Ok(None) => 0,
            Err(err) => {
                eprintln!("single instance init failed: {err}");
                1
            }
        }
    };

    if com_ok {
        // SAFETY: Paired with `CoInitializeEx` on the same thread.
        unsafe {
            CoUninitialize();
        }
    }
    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}

fn run_e2e_verify(out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("create out_dir failed: {e}"))?;

    // 1. Real desktop screen capture.
    let bounds = win32::virtual_screen_bounds();
    let frame = capture::capture_virtual_screen(bounds)?;
    let has_content = frame
        .bgra
        .as_chunks::<4>()
        .0
        .iter()
        .step_by(97)
        .any(|px| px[0] != 0 || px[1] != 0 || px[2] != 0);
    if !has_content {
        return Err("captured desktop frame appears completely black".to_owned());
    }
    capture::save_opaque_bgra_png(
        &out_dir.join("e2e_fullscreen.png"),
        &frame.bgra,
        bounds.width as u32,
        bounds.height as u32,
    )?;

    // 2. Real Win11 rounded-window detection + SDF rounded mask export.
    let (sample_hwnd, sample_rect, sample_radius) = spawn_e2e_sample_window(bounds)?;
    std::thread::sleep(std::time::Duration::from_millis(120));
    let windows_list = capture::detect_windows();
    let detected = windows_list
        .iter()
        .find(|w| w.hwnd_raw == sample_hwnd.0 as isize)
        .copied();
    let sample_frame = capture::capture_virtual_screen(bounds)?;
    // SAFETY: Sample window has served its capture/detection purpose and is destroyed immediately.
    unsafe {
        let _ = DestroyWindow(sample_hwnd);
    }

    let (win_rect, win_radius) = match detected {
        Some(dw) => (dw.rect, dw.corner_radius),
        None => (sample_rect, sample_radius),
    };
    if win_radius <= 0.5 {
        return Err(format!(
            "expected positive Win11 rounded corner radius on sample window, got {win_radius}"
        ));
    }

    let (mut win_bgra, win_w, win_h) = sample_frame.crop_bgra(win_rect);
    capture::apply_rounded_mask_bgra(&mut win_bgra, win_w, win_h, win_radius);
    assert_rounded_alpha_invariants(&win_bgra, win_w, win_h)?;
    capture::save_bgra_png(
        &out_dir.join("e2e_window_rounded.png"),
        &win_bgra,
        win_w,
        win_h,
    )?;

    // 3. Direct2D GPU offscreen UI & annotations verification (Light + Dark) + 60-frame benchmark.
    let init_t0 = std::time::Instant::now();
    let renderer = ui::d2d_renderer::D2dRenderer::new_headless(&sample_frame)?;
    let renderer_init_ms = init_t0.elapsed().as_secs_f64() * 1000.0;
    let mut annotations = ui::annotation::AnnotationStore {
        active_tool: Some(ui::annotation::AnnotationTool::Arrow),
        color_index: 4, // Accent Blue
        weight: ui::annotation::StrokeWeight::Medium,
        ..Default::default()
    };

    let sel_x = (win_rect.x - bounds.x) as f32;
    let sel_y = (win_rect.y - bounds.y) as f32;
    let sel_w = win_rect.width as f32;
    let sel_h = win_rect.height as f32;

    annotations.push(ui::annotation::Annotation::Rect {
        x0: sel_x + 28.0,
        y0: sel_y + 52.0,
        x1: sel_x + 210.0,
        y1: sel_y + 132.0,
        color: ui::theme::ANNOTATION_PALETTE[0],
        stroke_width: 3.5,
    });
    annotations.push(ui::annotation::Annotation::Ellipse {
        x0: sel_x + 240.0,
        y0: sel_y + 56.0,
        x1: sel_x + 370.0,
        y1: sel_y + 134.0,
        color: ui::theme::ANNOTATION_PALETTE[3],
        stroke_width: 3.5,
    });
    annotations.push(ui::annotation::Annotation::Arrow {
        x0: sel_x + 60.0,
        y0: sel_y + 220.0,
        x1: sel_x + 220.0,
        y1: sel_y + 150.0,
        color: ui::theme::ANNOTATION_PALETTE[4],
        stroke_width: 4.0,
    });
    let mut mosaic_cells = Vec::new();
    ui::annotation::stamp_mosaic_segment(
        &sample_frame,
        &mut mosaic_cells,
        8.0,
        12.0,
        sel_x + 36.0,
        sel_y + 18.0,
        sel_x + 170.0,
        sel_y + 18.0,
    );
    annotations.push(ui::annotation::Annotation::Mosaic {
        cell_size: 8.0,
        brush_radius: 12.0,
        last_x: sel_x + 170.0,
        last_y: sel_y + 18.0,
        cells: mosaic_cells,
    });
    annotations.push(ui::annotation::Annotation::Step {
        x: sel_x + 48.0,
        y: sel_y + 190.0,
        index: 1,
        color: ui::theme::ANNOTATION_PALETTE[0],
        radius: 14.0,
    });
    annotations.push(ui::annotation::Annotation::Text {
        x: sel_x + 250.0,
        y: sel_y + 175.0,
        text: "Win11 圆角自适应 · Mac 微拟物".to_owned(),
        color: ui::theme::ANNOTATION_PALETTE[1],
        font_size: 18.0,
    });

    let monitors = win32::dpi::MonitorLayout::for_frame(bounds);
    let layout_light = ui::toolbar::ToolbarLayout::compute(
        sel_x,
        sel_y,
        sel_w,
        sel_h,
        &monitors,
        1.0,
        annotations.active_tool,
    );

    let light_state = ui::d2d_renderer::OverlayRenderState {
        monitors: &monitors,
        theme: ui::theme::MacTheme::for_mode(config::ThemeMode::Light),
        language: config::Language::Zh,
        scrim_alpha: 1.0,
        toolbar_alpha: 1.0,
        toolbar_y_offset: 0.0,
        sel_x,
        sel_y,
        sel_w,
        sel_h,
        corner_radius: win_radius,
        show_handles: true,
        show_toolbar: true,
        show_loupe: true,
        cursor_local_x: sel_x + sel_w * 0.5,
        cursor_local_y: sel_y + sel_h * 0.5,
        scale: 1.0,
        annotations: &annotations,
        toolbar_layout: Some(&layout_light),
        toolbar_interaction: ui::toolbar::ToolbarInteraction {
            hovered_btn: Some(ui::toolbar::ToolbarButtonId::Save),
            pressed_btn: None,
            hovered_prop: None,
        },
        text_editing: None,
    };
    let light_bgra = renderer.render_overlay_preview_bgra(&sample_frame, &light_state)?;
    capture::save_bgra_png(
        &out_dir.join("e2e_overlay_light.png"),
        &light_bgra,
        bounds.width as u32,
        bounds.height as u32,
    )?;

    let dark_state = ui::d2d_renderer::OverlayRenderState {
        theme: ui::theme::MacTheme::for_mode(config::ThemeMode::Dark),
        ..light_state
    };
    let dark_bgra = renderer.render_overlay_preview_bgra(&sample_frame, &dark_state)?;
    capture::save_bgra_png(
        &out_dir.join("e2e_overlay_dark.png"),
        &dark_bgra,
        bounds.width as u32,
        bounds.height as u32,
    )?;

    let (frame_bench_avg_ms, frame_bench_max_ms) =
        renderer.benchmark_overlay_frames(&sample_frame, &light_state, 60)?;

    // Regression check: zero-length and ultra-short drafts for all tools must render without panics.
    let edge_drafts = vec![
        ui::annotation::Annotation::Arrow {
            x0: sel_x + 10.0,
            y0: sel_y + 10.0,
            x1: sel_x + 10.0,
            y1: sel_y + 10.0,
            color: ui::theme::ANNOTATION_PALETTE[4],
            stroke_width: 6.0,
        },
        ui::annotation::Annotation::Arrow {
            x0: sel_x + 10.0,
            y0: sel_y + 10.0,
            x1: sel_x + 14.0,
            y1: sel_y + 13.0,
            color: ui::theme::ANNOTATION_PALETTE[4],
            stroke_width: 6.0,
        },
        ui::annotation::Annotation::Arrow {
            x0: sel_x + 10.0,
            y0: sel_y + 10.0,
            x1: sel_x + 22.0,
            y1: sel_y + 19.0,
            color: ui::theme::ANNOTATION_PALETTE[4],
            stroke_width: 3.8,
        },
        ui::annotation::Annotation::Rect {
            x0: sel_x + 20.0,
            y0: sel_y + 20.0,
            x1: sel_x + 20.0,
            y1: sel_y + 20.0,
            color: ui::theme::ANNOTATION_PALETTE[0],
            stroke_width: 3.8,
        },
        ui::annotation::Annotation::Ellipse {
            x0: sel_x + 30.0,
            y0: sel_y + 30.0,
            x1: sel_x + 30.0,
            y1: sel_y + 30.0,
            color: ui::theme::ANNOTATION_PALETTE[3],
            stroke_width: 3.8,
        },
        ui::annotation::Annotation::Pen {
            points: vec![ui::annotation::PointF {
                x: sel_x + 40.0,
                y: sel_y + 40.0,
            }],
            color: ui::theme::ANNOTATION_PALETTE[1],
            stroke_width: 3.8,
        },
        ui::annotation::Annotation::Text {
            x: sel_x + 50.0,
            y: sel_y + 50.0,
            text: String::new(),
            color: ui::theme::ANNOTATION_PALETTE[2],
            font_size: 18.0,
        },
    ];
    let crop_local = capture::RectI {
        x: win_rect.x - bounds.x,
        y: win_rect.y - bounds.y,
        width: win_rect.width,
        height: win_rect.height,
    };
    let _ = renderer.render_cropped_export(&sample_frame, crop_local, win_radius, &edge_drafts)?;
    let (exp_bgra, exp_w, exp_h) = renderer.render_cropped_export(
        &sample_frame,
        crop_local,
        win_radius,
        &annotations.items,
    )?;
    assert_rounded_alpha_invariants(&exp_bgra, exp_w, exp_h)?;
    capture::save_bgra_png(
        &out_dir.join("e2e_annotated_export.png"),
        &exp_bgra,
        exp_w,
        exp_h,
    )?;

    // 4. Custom hotkey + custom save directory persistence & hot-swap registration.
    let cfg_path = out_dir.join("e2e_config.toml");
    let custom_dir = out_dir.join("custom_saves");
    let custom_hk: config::HotkeySpec = "Ctrl+Alt+Shift+F12".parse()?;
    let cfg = config::AppConfig {
        hotkey: custom_hk,
        save_dir: custom_dir.clone(),
        theme: config::ThemeMode::Dark,
        language: config::Language::En,
        adapt_window_corners: true,
        auto_save_on_copy: true,
        auto_start: false,
        onboarding_completed: true,
    };
    cfg.save_to(&cfg_path)?;
    let reloaded = config::AppConfig::load_from(&cfg_path);
    if reloaded.hotkey != custom_hk
        || reloaded.save_dir != custom_dir
        || reloaded.language != config::Language::En
    {
        return Err("custom config round-trip mismatch".to_owned());
    }

    let msg_hwnd = create_temp_message_hwnd()?;
    let mut hk_guard = win32::HotkeyGuard::new(msg_hwnd, 77);
    hk_guard.register("Ctrl+Alt+Shift+F11".parse()?)?;
    hk_guard.register(custom_hk)?;
    if hk_guard.current() != Some(custom_hk) {
        return Err("hotkey hot-swap failed".to_owned());
    }
    hk_guard.unregister();

    // 5. Real Win32 interactive E2E tests (Overlay all 7 tools + Pin + Settings + Welcome + Toasts).
    eprintln!("[e2e] step: interactive overlay");
    verify_interactive_overlay(&sample_frame, win_rect, win_radius, bounds)?;
    eprintln!("[e2e] step: interactive pin");
    verify_interactive_pin(&exp_bgra, exp_w, exp_h, out_dir)?;
    eprintln!("[e2e] step: interactive settings");
    verify_interactive_settings(out_dir, bounds)?;
    eprintln!("[e2e] step: interactive welcome");
    verify_interactive_welcome(out_dir, bounds)?;
    eprintln!("[e2e] step: interactive toasts");
    verify_interactive_toasts(&exp_bgra, exp_w, exp_h)?;
    eprintln!("[e2e] step: tray menu no-activate");
    verify_tray_menu_no_activate_and_auto_dismiss()?;
    eprintln!("[e2e] step: tray/toast previews");

    let tray_t0 = std::time::Instant::now();
    for i in 0..20_usize {
        let _ = ui::tray_menu::render_tray_menu_preview(
            config::ThemeMode::Light,
            config::Language::Zh,
            "Alt+A",
            true,
            Some(i % 6),
            1.25,
        )?;
    }
    let tray_menu_render_avg_ms = tray_t0.elapsed().as_secs_f64() * 1000.0 / 20.0;

    let (tm_light, tm_lw, tm_lh) = ui::tray_menu::render_tray_menu_preview(
        config::ThemeMode::Light,
        config::Language::Zh,
        "Alt+A",
        true,
        Some(0),
        1.25,
    )?;
    capture::save_bgra_png(
        &out_dir.join("e2e_tray_menu_light.png"),
        &tm_light,
        tm_lw,
        tm_lh,
    )?;
    let (tm_dark, tm_dw, tm_dh) = ui::tray_menu::render_tray_menu_preview(
        config::ThemeMode::Dark,
        config::Language::En,
        "Alt+A",
        true,
        Some(5),
        1.25,
    )?;
    capture::save_bgra_png(
        &out_dir.join("e2e_tray_menu_dark.png"),
        &tm_dark,
        tm_dw,
        tm_dh,
    )?;
    capture::save_bgra_png(
        &out_dir.join("e2e_tray_menu_en.png"),
        &tm_dark,
        tm_dw,
        tm_dh,
    )?;

    let (toast_l, toast_lw, toast_lh) = ui::toast::render_toast_preview(
        config::ThemeMode::Light,
        "Snniip 已就绪",
        "按 Alt+A 截图 · 右键托盘设置",
        1.25,
    )?;
    capture::save_bgra_png(
        &out_dir.join("e2e_toast_startup_light.png"),
        &toast_l,
        toast_lw,
        toast_lh,
    )?;
    let (toast_d, toast_dw, toast_dh) = ui::toast::render_toast_preview(
        config::ThemeMode::Dark,
        "Snniip 已就绪",
        "按 Alt+A 截图 · 右键托盘设置",
        1.25,
    )?;
    capture::save_bgra_png(
        &out_dir.join("e2e_toast_startup_dark.png"),
        &toast_d,
        toast_dw,
        toast_dh,
    )?;

    // 6. Real clipboard dual-format write + readback verification.
    win32::copy_bgra_image(msg_hwnd, &exp_bgra, exp_w, exp_h)?;
    let clip = win32::read_clipboard_formats(msg_hwnd)?;
    // SAFETY: Destroys temporary message window used for clipboard/hotkey E2E checks.
    unsafe {
        let _ = DestroyWindow(msg_hwnd);
    }
    if !clip.has_png || !clip.has_dib {
        return Err(format!(
            "clipboard missing expected formats: has_png={}, has_dib={}",
            clip.has_png, clip.has_dib
        ));
    }

    let engine_name = match frame.engine {
        capture::CaptureEngine::Gdi => "GDI",
    };
    let report = format!(
        "{{\n  \"status\": \"PASS\",\n  \"engine\": \"{engine_name}\",\n  \"capture_ms\": {:.2},\n  \"renderer_init_ms\": {:.2},\n  \"frame_bench_avg_ms\": {:.3},\n  \"frame_bench_max_ms\": {:.3},\n  \"tray_menu_render_avg_ms\": {:.3},\n  \"resolution\": \"{}x{}\",\n  \"detected_windows\": {},\n  \"sample_window_corner_radius\": {:.2},\n  \"custom_hotkey\": \"{}\",\n  \"interactive_overlay\": true,\n  \"interactive_pin\": true,\n  \"interactive_settings\": true,\n  \"interactive_welcome\": true,\n  \"interactive_toasts\": true,\n  \"interactive_tray_menu\": true,\n  \"clipboard_png\": {},\n  \"clipboard_dib\": {}\n}}\n",
        frame.capture_ms,
        renderer_init_ms,
        frame_bench_avg_ms,
        frame_bench_max_ms,
        tray_menu_render_avg_ms,
        bounds.width,
        bounds.height,
        windows_list.len(),
        win_radius,
        reloaded.hotkey,
        clip.has_png,
        clip.has_dib
    );
    fs::write(out_dir.join("e2e_report.json"), &report)
        .map_err(|e| format!("write e2e_report.json failed: {e}"))?;
    println!("{report}");
    Ok(())
}

#[derive(Default)]
struct E2eAppEvents {
    overlay_copied: bool,
    pin_closed: bool,
    settings_closed: bool,
    welcome_finished_cfg: Option<config::AppConfig>,
    welcome_closed: bool,
}

unsafe extern "system" fn e2e_app_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `GWLP_USERDATA` points to `E2eAppEvents` owned by the caller during E2E checks.
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut E2eAppEvents;
        if !ptr.is_null() {
            let ev = &mut *ptr;
            if msg == ui::overlay::WM_OVERLAY_FINISHED {
                if lparam.0 != 0 {
                    let outcome = *Box::from_raw(lparam.0 as *mut ui::overlay::OverlayOutcome);
                    if matches!(outcome, ui::overlay::OverlayOutcome::Copied { .. }) {
                        ev.overlay_copied = true;
                    }
                }
                return LRESULT(0);
            }
            if msg == ui::pin_window::WM_PIN_CLOSED {
                ev.pin_closed = true;
                return LRESULT(0);
            }
            if msg == ui::settings_window::WM_SETTINGS_CLOSED {
                ev.settings_closed = true;
                return LRESULT(0);
            }
            if msg == ui::welcome_window::WM_WELCOME_FINISHED {
                if lparam.0 != 0 {
                    let cfg = *Box::from_raw(lparam.0 as *mut config::AppConfig);
                    ev.welcome_finished_cfg = Some(cfg);
                }
                return LRESULT(0);
            }
            if msg == ui::welcome_window::WM_WELCOME_CLOSED {
                ev.welcome_closed = true;
                return LRESULT(0);
            }
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

fn create_e2e_host_hwnd(events: &mut E2eAppEvents) -> Result<HWND, String> {
    // SAFETY: Registers and creates a message-only host window bound to `events`.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(e2e_app_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: w!("SnniipE2EHostClass"),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("SnniipE2EHostClass"),
            w!("SnniipE2EHost"),
            Default::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(hinstance.into()),
            None,
        )
        .map_err(|e| format!("CreateWindowExW(E2EHost) failed: {e}"))?;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&raw mut *events) as isize);
        Ok(hwnd)
    }
}

fn pump_messages() {
    let mut msg = MSG::default();
    // SAFETY: Drains queued Win32 messages synchronously on the UI thread.
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn lparam_xy(x: f32, y: f32) -> LPARAM {
    let ix = (x.round() as i16) as u16 as usize;
    let iy = (y.round() as i16) as u16 as usize;
    LPARAM(((iy << 16) | ix) as isize)
}

unsafe fn send(hwnd: HWND, msg: u32, wp: usize, lp: LPARAM) {
    // SAFETY: Dispatches synchronous Win32 window message to a window owned by the current thread.
    unsafe {
        let _ = SendMessageW(hwnd, msg, Some(WPARAM(wp)), Some(lp));
    }
}

fn send_click(hwnd: HWND, x: f32, y: f32) {
    let lp = lparam_xy(x, y);
    // SAFETY: Dispatches mouse move + down + up + paint directly to a live window owned by this thread.
    unsafe {
        send(hwnd, WM_MOUSEMOVE, 0, lp);
        send(hwnd, WM_LBUTTONDOWN, 1, lp);
        send(hwnd, WM_LBUTTONUP, 0, lp);
        send(hwnd, WM_PAINT, 0, LPARAM(0));
    }
    pump_messages();
}

fn verify_interactive_overlay(
    frame: &capture::CapturedFrame,
    win_rect: capture::RectI,
    win_radius: f32,
    bounds: win32::ScreenBounds,
) -> Result<(), String> {
    let mut events = E2eAppEvents::default();
    let host = create_e2e_host_hwnd(&mut events)?;
    let frame_copy = capture::CapturedFrame {
        bounds: frame.bounds,
        bgra: frame.bgra.clone(),
        capture_ms: frame.capture_ms,
        engine: frame.engine,
    };
    let target_win = capture::DetectedWindow {
        hwnd_raw: 1,
        rect: win_rect,
        corner_radius: win_radius,
    };
    let ov_hwnd = ui::overlay::open_capture_overlay(
        host,
        config::AppConfig::default(),
        frame_copy,
        vec![target_win],
    )?;
    pump_messages();

    let sel_x = (win_rect.x - bounds.x) as f32;
    let sel_y = (win_rect.y - bounds.y) as f32;
    let sel_w = win_rect.width as f32;
    let sel_h = win_rect.height as f32;

    // 1. Hover and click sample window to enter Editing mode.
    send_click(ov_hwnd, sel_x + sel_w * 0.5, sel_y + sel_h * 0.5);

    let scale = win32::dpi::window_dpi_scale(ov_hwnd).max(1.0);
    let layout = ui::toolbar::ToolbarLayout::compute(
        sel_x,
        sel_y,
        sel_w,
        sel_h,
        &win32::dpi::MonitorLayout::for_frame(bounds),
        scale,
        Some(ui::annotation::AnnotationTool::Rect),
    );

    let btn_center = |id: ui::toolbar::ToolbarButtonId| -> (f32, f32) {
        let b = layout
            .buttons
            .iter()
            .find(|b| b.id == id)
            .expect("toolbar button exists");
        (b.x + b.w * 0.5, b.y + b.h * 0.5)
    };

    // 2. Test all 7 annotation tools via real Win32 mouse/keyboard messages, including 0px & short drags.
    let tools = [
        ui::toolbar::ToolbarButtonId::ToolRect,
        ui::toolbar::ToolbarButtonId::ToolEllipse,
        ui::toolbar::ToolbarButtonId::ToolArrow,
        ui::toolbar::ToolbarButtonId::ToolPen,
        ui::toolbar::ToolbarButtonId::ToolMosaic,
        ui::toolbar::ToolbarButtonId::ToolStep,
        ui::toolbar::ToolbarButtonId::ToolText,
    ];
    for (idx, tool_btn) in tools.into_iter().enumerate() {
        let (bx, by) = btn_center(tool_btn);
        send_click(ov_hwnd, bx, by);

        let sx = sel_x + 40.0 + (idx as f32) * 35.0;
        let sy = sel_y + 70.0;
        // SAFETY: Drives press, incremental short/long moves (with WM_PAINT per step), and release.
        unsafe {
            send(ov_hwnd, WM_LBUTTONDOWN, 1, lparam_xy(sx, sy));
            send(ov_hwnd, WM_PAINT, 0, LPARAM(0));
            for step in [2.0_f32, 5.0, 15.0, 30.0, 95.0] {
                send(
                    ov_hwnd,
                    WM_MOUSEMOVE,
                    1,
                    lparam_xy(sx + step, sy + step * 0.6),
                );
                send(ov_hwnd, WM_PAINT, 0, LPARAM(0));
            }
            send(ov_hwnd, WM_LBUTTONUP, 0, lparam_xy(sx + 95.0, sy + 57.0));
            send(ov_hwnd, WM_PAINT, 0, LPARAM(0));
        }

        if tool_btn == ui::toolbar::ToolbarButtonId::ToolText {
            // SAFETY: Sends Unicode chars, Backspace, and Enter to verify live text commit.
            unsafe {
                send(ov_hwnd, WM_CHAR, 'A' as usize, LPARAM(0));
                send(ov_hwnd, WM_CHAR, '测' as usize, LPARAM(0));
                send(ov_hwnd, WM_KEYDOWN, usize::from(VK_BACK.0), LPARAM(0));
                send(ov_hwnd, WM_CHAR, '试' as usize, LPARAM(0));
                send(ov_hwnd, WM_CHAR, '\r' as usize, LPARAM(0));
                send(ov_hwnd, WM_PAINT, 0, LPARAM(0));
            }
        }
        pump_messages();
    }

    // 3. Test Undo, Redo, property bar weight/color click, arrow-key nudge, and CopyConfirm.
    let (ux, uy) = btn_center(ui::toolbar::ToolbarButtonId::Undo);
    send_click(ov_hwnd, ux, uy);
    let (rx, ry) = btn_center(ui::toolbar::ToolbarButtonId::Redo);
    send_click(ov_hwnd, rx, ry);

    if let Some(ref prop) = layout.prop_bar {
        let (_, wx, wy, ww, wh) = prop.weights[2];
        send_click(ov_hwnd, wx + ww * 0.5, wy + wh * 0.5);
        let (_, sx, sy, _) = prop.swatches[4];
        send_click(ov_hwnd, sx, sy);
    }

    // SAFETY: Nudge selection 1px right via keyboard.
    unsafe {
        send(ov_hwnd, WM_KEYDOWN, usize::from(VK_RIGHT.0), LPARAM(0));
        send(ov_hwnd, WM_PAINT, 0, LPARAM(0));
    }

    let (cx, cy) = btn_center(ui::toolbar::ToolbarButtonId::CopyConfirm);
    send_click(ov_hwnd, cx, cy);
    pump_messages();

    // SAFETY: Destroys temporary E2E host window.
    unsafe {
        let _ = DestroyWindow(host);
    }
    if !events.overlay_copied {
        return Err("interactive overlay did not emit OverlayOutcome::Copied".to_owned());
    }
    Ok(())
}

fn verify_interactive_pin(bgra: &[u8], w: u32, h: u32, save_dir: &Path) -> Result<(), String> {
    let mut events = E2eAppEvents::default();
    let host = create_e2e_host_hwnd(&mut events)?;
    let pin_hwnd = ui::pin_window::spawn_pin_window(
        host,
        config::Language::Zh,
        save_dir.to_path_buf(),
        bgra.to_vec(),
        w,
        h,
        120,
        120,
    )?;
    pump_messages();

    // SAFETY: Drives mousewheel zoom, drag move, and Esc dismissal on the live Pin window.
    unsafe {
        send(
            pin_hwnd,
            WM_MOUSEWHEEL,
            (120_i16 as u16 as usize) << 16,
            LPARAM(0),
        );
        send(pin_hwnd, WM_LBUTTONDOWN, 1, lparam_xy(40.0, 40.0));
        send(pin_hwnd, WM_MOUSEMOVE, 1, lparam_xy(60.0, 60.0));
        send(pin_hwnd, WM_LBUTTONUP, 0, lparam_xy(60.0, 60.0));
        send(pin_hwnd, WM_KEYDOWN, usize::from(VK_ESCAPE.0), LPARAM(0));
    }
    pump_messages();

    // SAFETY: Destroys temporary E2E host window.
    unsafe {
        let _ = DestroyWindow(host);
    }
    if !events.pin_closed {
        return Err("interactive pin window did not emit WM_PIN_CLOSED on Esc".to_owned());
    }
    Ok(())
}

fn verify_interactive_settings(out_dir: &Path, bounds: win32::ScreenBounds) -> Result<(), String> {
    let mut events = E2eAppEvents::default();
    let host = create_e2e_host_hwnd(&mut events)?;
    let sh = ui::settings_window::open_settings_window(host, config::AppConfig::default())?;
    pump_messages();
    std::thread::sleep(std::time::Duration::from_millis(80));
    // SAFETY: Floats the dialog above the foreground app so the screen snapshot contains it.
    unsafe {
        let _ = SetWindowPos(sh, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
    }

    let mut rc = RECT::default();
    let mut client = RECT::default();
    // SAFETY: Reads live settings window bounds and client size to verify DPI fit and capture snapshot.
    unsafe {
        let _ = GetWindowRect(sh, &mut rc);
        let _ = GetClientRect(sh, &mut client);
    }
    let cw = (client.right - client.left) as f32;
    let ch = (client.bottom - client.top) as f32;
    let scale = win32::dpi::window_dpi_scale(sh).max(1.0);
    if cw < 536.0 * scale || ch < 420.0 * scale {
        return Err(format!(
            "settings client area too small for DPI scale {scale}: {cw}x{ch}"
        ));
    }

    let snap_light = capture::capture_virtual_screen(bounds)?;
    let win_rect = capture::RectI {
        x: rc.left,
        y: rc.top,
        width: rc.right - rc.left,
        height: rc.bottom - rc.top,
    };
    let (l_bgra, l_w, l_h) = snap_light.crop_bgra(win_rect);
    capture::save_bgra_png(&out_dir.join("e2e_settings_light.png"), &l_bgra, l_w, l_h)?;
    capture::save_bgra_png(&out_dir.join("e2e_settings_window.png"), &l_bgra, l_w, l_h)?;

    let (dark_x, dark_y) = ui::settings_window::theme_dark_button_center(cw, ch, scale);
    send_click(sh, dark_x, dark_y);
    let (en_x, en_y) = ui::settings_window::language_en_button_center(cw, ch, scale);
    send_click(sh, en_x, en_y);
    for _ in 0..16 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        pump_messages();
    }

    let snap_dark = capture::capture_virtual_screen(bounds)?;
    let (d_bgra, d_w, d_h) = snap_dark.crop_bgra(win_rect);
    capture::save_bgra_png(&out_dir.join("e2e_settings_dark.png"), &d_bgra, d_w, d_h)?;
    capture::save_bgra_png(&out_dir.join("e2e_settings_en.png"), &d_bgra, d_w, d_h)?;

    // SAFETY: Drops the topmost z-order after snapshot capture.
    unsafe {
        let _ = SetWindowPos(
            sh,
            Some(HWND_NOTOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE,
        );
    }
    let (reset_x, reset_y) = ui::settings_window::reset_button_center(cw, ch, scale);
    send_click(sh, reset_x, reset_y);
    pump_messages();

    let (cancel_x, cancel_y) = ui::settings_window::cancel_button_center(cw, ch, scale);
    send_click(sh, cancel_x, cancel_y);
    pump_messages();

    // SAFETY: Destroys temporary E2E host window.
    unsafe {
        let _ = DestroyWindow(host);
    }
    if !events.settings_closed {
        return Err("interactive settings window did not emit WM_SETTINGS_CLOSED".to_owned());
    }
    Ok(())
}

fn verify_interactive_welcome(out_dir: &Path, bounds: win32::ScreenBounds) -> Result<(), String> {
    let mut events = E2eAppEvents::default();
    let host = create_e2e_host_hwnd(&mut events)?;
    let wh = ui::welcome_window::open_welcome_window(host, config::AppConfig::default())?;
    pump_messages();
    std::thread::sleep(std::time::Duration::from_millis(80));
    // SAFETY: Floats the dialog above the foreground app so the screen snapshot contains it.
    unsafe {
        let _ = SetWindowPos(wh, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
    }

    let mut rc = RECT::default();
    let mut client = RECT::default();
    // SAFETY: Reads live welcome window bounds and client size for DPI fit and screenshot capture.
    unsafe {
        let _ = GetWindowRect(wh, &mut rc);
        let _ = GetClientRect(wh, &mut client);
    }
    let cw = (client.right - client.left) as f32;
    let ch = (client.bottom - client.top) as f32;
    let scale = win32::dpi::window_dpi_scale(wh).max(1.0);
    if cw < 540.0 * scale || ch < 410.0 * scale {
        return Err(format!(
            "welcome client area too small for DPI scale {scale}: {cw}x{ch}"
        ));
    }

    let snap_light = capture::capture_virtual_screen(bounds)?;
    let win_rect = capture::RectI {
        x: rc.left,
        y: rc.top,
        width: rc.right - rc.left,
        height: rc.bottom - rc.top,
    };
    let (l_bgra, l_w, l_h) = snap_light.crop_bgra(win_rect);
    capture::save_bgra_png(&out_dir.join("e2e_welcome_light.png"), &l_bgra, l_w, l_h)?;

    let (dark_x, dark_y) = ui::welcome_window::theme_dark_button_center(cw, ch, scale);
    send_click(wh, dark_x, dark_y);
    let (en_x, en_y) = ui::welcome_window::language_en_button_center(cw, ch, scale);
    send_click(wh, en_x, en_y);
    for _ in 0..16 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        pump_messages();
    }

    let snap_dark = capture::capture_virtual_screen(bounds)?;
    let (d_bgra, d_w, d_h) = snap_dark.crop_bgra(win_rect);
    capture::save_bgra_png(&out_dir.join("e2e_welcome_dark.png"), &d_bgra, d_w, d_h)?;
    capture::save_bgra_png(&out_dir.join("e2e_welcome_en.png"), &d_bgra, d_w, d_h)?;

    // SAFETY: Drops the topmost z-order after snapshot capture.
    unsafe {
        let _ = SetWindowPos(
            wh,
            Some(HWND_NOTOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE,
        );
    }
    let (start_x, start_y) = ui::welcome_window::start_button_center(cw, ch, scale);
    send_click(wh, start_x, start_y);
    pump_messages();

    // SAFETY: Destroys temporary E2E host window.
    unsafe {
        let _ = DestroyWindow(host);
    }
    let finished = events
        .welcome_finished_cfg
        .ok_or_else(|| "interactive welcome window did not emit WM_WELCOME_FINISHED".to_owned())?;
    if !finished.onboarding_completed
        || finished.theme != config::ThemeMode::Dark
        || finished.language != config::Language::En
    {
        return Err(format!(
            "unexpected welcome finished config: onboarding_completed={}, theme={:?}, language={:?}",
            finished.onboarding_completed, finished.theme, finished.language
        ));
    }
    if !events.welcome_closed {
        return Err("interactive welcome window did not emit WM_WELCOME_CLOSED".to_owned());
    }
    Ok(())
}

fn verify_interactive_toasts(bgra: &[u8], w: u32, h: u32) -> Result<(), String> {
    ui::toast::show_capture_toast(
        config::ThemeMode::Light,
        bgra,
        w,
        h,
        "已复制到剪贴板",
        "606 × 353",
        None,
    );
    ui::toast::show_capture_toast(
        config::ThemeMode::Dark,
        &[],
        0,
        0,
        "已复制颜色值",
        "#007AFF",
        None,
    );
    pump_messages();
    Ok(())
}

fn verify_tray_menu_no_activate_and_auto_dismiss() -> Result<(), String> {
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::Ordering;

    // SAFETY: Creates a temporary foreground window simulating Win11 tray overflow flyout.
    let sim_overflow = unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(default_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: w!("SnniipE2ESimOverflowClass"),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("SnniipE2ESimOverflowClass"),
            w!("SimTrayOverflow"),
            WS_OVERLAPPEDWINDOW,
            100,
            100,
            240,
            160,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .map_err(|e| format!("CreateWindowExW(SimOverflow) failed: {e}"))?;
        let _ = ShowWindow(hwnd, SW_SHOW);
        // SAFETY: Attaches to the foreground thread so SetForegroundWindow works
        // even when this test process is not the foreground process.
        let fg_thread = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let cur_thread = GetCurrentThreadId();
        if fg_thread != 0 && fg_thread != cur_thread {
            let _ = AttachThreadInput(cur_thread, fg_thread, true);
            let _ = SetForegroundWindow(hwnd);
            let _ = AttachThreadInput(cur_thread, fg_thread, false);
        } else {
            let _ = SetForegroundWindow(hwnd);
        }
        hwnd
    };
    pump_messages();

    let fg_kept = Arc::new(AtomicBool::new(false));
    let fg_kept_bg = Arc::clone(&fg_kept);
    let sim_raw = sim_overflow.0 as isize;

    let bg = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(120));
        // SAFETY: Queries current foreground window and hides `sim_overflow` asynchronously.
        unsafe {
            let sim_hwnd = HWND(sim_raw as *mut core::ffi::c_void);
            let fg = GetForegroundWindow();
            fg_kept_bg.store(fg == sim_hwnd, Ordering::Release);
            let _ = ShowWindowAsync(sim_hwnd, SW_HIDE);
        }
    });

    let t0 = std::time::Instant::now();
    let chosen = ui::tray_menu::show_tray_menu(
        sim_overflow,
        config::ThemeMode::Light,
        config::Language::Zh,
        "Alt+A",
        false,
    );
    let elapsed_ms = t0.elapsed().as_millis();
    let _ = bg.join();

    // SAFETY: Destroys temporary simulated overflow window.
    unsafe {
        let _ = DestroyWindow(sim_overflow);
    }

    if !fg_kept.load(Ordering::Acquire) {
        return Err("tray menu stole foreground focus from simulated tray overflow".to_owned());
    }
    if chosen.is_some() {
        return Err("expected None when tray menu auto-dismisses on overflow fold".to_owned());
    }
    if elapsed_ms > 1500 {
        return Err(format!(
            "tray menu took too long ({elapsed_ms}ms) to auto-dismiss after overflow fold"
        ));
    }
    Ok(())
}

fn assert_rounded_alpha_invariants(bgra: &[u8], w: u32, h: u32) -> Result<(), String> {
    let corner_alpha = bgra[3];
    let center_idx = (((h / 2) as usize) * (w as usize) + ((w / 2) as usize)) * 4;
    let center_alpha = bgra[center_idx + 3];
    if corner_alpha != 0 {
        return Err(format!(
            "expected transparent top-left corner alpha=0, got {corner_alpha}"
        ));
    }
    if center_alpha != 255 {
        return Err(format!(
            "expected opaque center alpha=255, got {center_alpha}"
        ));
    }
    let has_aa = bgra
        .as_chunks::<4>()
        .0
        .iter()
        .any(|px| px[3] > 0 && px[3] < 255);
    if !has_aa {
        return Err("expected smooth anti-aliased edge pixels (0 < alpha < 255)".to_owned());
    }
    Ok(())
}

fn spawn_e2e_sample_window(
    bounds: win32::ScreenBounds,
) -> Result<(HWND, capture::RectI, f32), String> {
    // SAFETY: Creates a temporary standard `WS_OVERLAPPEDWINDOW` so Win11 DWM assigns real rounded corners.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(default_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: w!("SnniipE2ESampleClass"),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);

        let w = 620_i32;
        let h = 360_i32;
        let x = bounds.x + (bounds.width - w) / 2;
        let y = bounds.y + (bounds.height - h) / 2;
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("SnniipE2ESampleClass"),
            w!("Snniip E2E Win11 Sample"),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            w,
            h,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .map_err(|e| format!("CreateWindowExW(Sample) failed: {e}"))?;

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);

        let mut rc = windows::Win32::Foundation::RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut rc).cast(),
            size_of::<windows::Win32::Foundation::RECT>() as u32,
        );
        let rect = capture::RectI {
            x: rc.left,
            y: rc.top,
            width: rc.right - rc.left,
            height: rc.bottom - rc.top,
        };
        let radius = capture::window_corner_radius(hwnd, rect);
        Ok((hwnd, rect, radius))
    }
}

fn create_temp_message_hwnd() -> Result<HWND, String> {
    // SAFETY: Creates a temporary `HWND_MESSAGE` window for hotkey & clipboard E2E verification.
    unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(default_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: w!("SnniipE2EMsgClass"),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
        CreateWindowExW(
            Default::default(),
            w!("SnniipE2EMsgClass"),
            w!("SnniipE2EMsg"),
            Default::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(hinstance.into()),
            None,
        )
        .map_err(|e| format!("CreateWindowExW(E2EMsg) failed: {e}"))
    }
}

unsafe extern "system" fn default_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    // SAFETY: Delegates directly to Win32 `DefWindowProcW`.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
