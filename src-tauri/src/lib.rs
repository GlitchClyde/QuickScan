mod capture;
mod decoder;

use std::{thread, time::Duration};
use tauri::{menu::{Menu, MenuItem}, tray::TrayIconBuilder, AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

fn report(app: &AppHandle, outcome: Result<Vec<decoder::ScanResult>, String>) {
    let _ = match outcome {
        Ok(r) => app.emit_to("main", "scan-result", r),
        Err(e) => app.emit_to("main", "scan-error", e),
    };
    if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); }
}

fn open_overlay(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window("overlay").is_some() { return Ok(()); }
    if let Some(w) = app.get_webview_window("main") { w.hide()?; }
    let cursor = app.cursor_position()?;
    let monitor = app.monitor_from_point(cursor.x, cursor.y)?.or(app.primary_monitor()?);
    let w = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html#overlay".into()))
        .decorations(false).transparent(true).always_on_top(true).skip_taskbar(true).resizable(false).visible(false)
        .build()?;
    if let Some(m) = monitor { w.set_position(*m.position())?; w.set_size(*m.size())?; }
    w.show()?;
    w.set_focus()
}

// Window creation happens off the main thread to avoid a WebView2 deadlock on Windows.
fn snip(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || if let Err(e) = open_overlay(&app) { report(&app, Err(e.to_string())) });
}

fn scan_screen(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        if let Some(w) = app.get_webview_window("main") { let _ = w.hide(); }
        thread::sleep(Duration::from_millis(250)); // let our window and the tray menu disappear
        let outcome = app.cursor_position().map_err(|e| e.to_string()).and_then(|c| {
            let scale = app.monitor_from_point(c.x, c.y).ok().flatten().map_or(1.0, |m| m.scale_factor());
            capture::monitor_at(c.x, c.y, scale)
        });
        report(&app, outcome.map(|i| decoder::decode(&i)));
    });
}

#[tauri::command]
fn start_region_snip(app: AppHandle) { snip(&app) }

#[tauri::command]
fn capture_and_decode_fullscreen(app: AppHandle) { scan_screen(&app) }

#[tauri::command]
async fn capture_and_decode_region(app: AppHandle, region: capture::Region) -> Result<(), String> {
    let w = app.get_webview_window("overlay").ok_or("Overlay is not open")?;
    let placement = capture::placement(&w);
    w.close().map_err(|e| e.to_string())?;
    thread::sleep(Duration::from_millis(250));
    let outcome = placement.and_then(|p| capture::region(&p, &region)).map(|i| decoder::decode(&i));
    report(&app, outcome);
    Ok(())
}

#[tauri::command]
async fn decode_image_bytes(bytes: Vec<u8>) -> Result<Vec<decoder::ScanResult>, String> {
    let img = image::load_from_memory(&bytes).map_err(|e| format!("Could not read that image: {e}"))?;
    Ok(decoder::decode(&img))
}

#[tauri::command]
fn cancel_snip(app: AppHandle) {
    if let Some(w) = app.get_webview_window("overlay") { let _ = w.close(); }
    if let Some(w) = app.get_webview_window("main") { let _ = w.show(); }
}

#[tauri::command]
fn hide_main(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") { let _ = w.hide(); }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app, _, e| if e.state == ShortcutState::Pressed { snip(app) })
            .build())
        .invoke_handler(tauri::generate_handler![start_region_snip, capture_and_decode_fullscreen, capture_and_decode_region, decode_image_bytes, cancel_snip, hide_main])
        .setup(|app| {
            let item = |id: &str, label: &str| MenuItem::with_id(app, id, label, true, None::<&str>);
            let menu = Menu::with_items(app, &[&item("region", "Scan Region")?, &item("screen", "Auto-Scan Screen")?, &item("show", "Show QuickScan")?, &item("quit", "Quit")?])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("bundled icon").clone())
                .menu(&menu)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "region" => snip(app),
                    "screen" => scan_screen(app),
                    "show" => { if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); } }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            let keys = if cfg!(target_os = "macos") { "Cmd+Shift+Q" } else { "Ctrl+Shift+Q" };
            // Fails on Wayland or if another app owns the keys; the tray still works.
            if let Err(e) = app.global_shortcut().register(keys) { eprintln!("Hotkey unavailable: {e}"); }
            Ok(())
        })
        .on_window_event(|w, e| if let WindowEvent::CloseRequested { api, .. } = e {
            if w.label() == "main" { api.prevent_close(); let _ = w.hide(); }
        })
        .run(tauri::generate_context!())
        .expect("error while running QuickScan");
}
