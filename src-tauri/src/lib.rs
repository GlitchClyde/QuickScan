mod capture;
mod decoder;

use std::{sync::Mutex, thread, time::Duration};
use tauri::{menu::{Menu, MenuItem}, tray::TrayIconBuilder, AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Screenshot taken just before the region overlay opens.
#[derive(Default)]
struct Frozen(Mutex<Option<image::DynamicImage>>);

fn report(app: &AppHandle, outcome: Result<Vec<decoder::ScanResult>, String>) {
    let _ = match outcome {
        Ok(r) => app.emit_to("main", "scan-result", r),
        Err(e) => app.emit_to("main", "scan-error", e),
    };
    if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); }
}

fn open_overlay(app: &AppHandle) -> Result<(), String> {
    if app.get_webview_window("overlay").is_some() { return Ok(()); }
    if let Some(w) = app.get_webview_window("main") { let _ = w.hide(); }
    thread::sleep(Duration::from_millis(250));
    let e = |e: tauri::Error| e.to_string();
    let cursor = app.cursor_position().map_err(e)?;
    let monitor = app.monitor_from_point(cursor.x, cursor.y).map_err(e)?.or(app.primary_monitor().map_err(e)?);
    let scale = monitor.as_ref().map_or(1.0, |m| m.scale_factor());
    let shot = capture::monitor_at(cursor.x, cursor.y, scale)?;
    *app.state::<Frozen>().0.lock().map_err(|x| x.to_string())? = Some(shot);
    let w = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html#overlay".into()))
        .decorations(false).always_on_top(true).skip_taskbar(true).resizable(false).visible(false)
        .build().map_err(e)?;
    if let Some(m) = monitor { w.set_position(*m.position()).map_err(e)?; w.set_size(*m.size()).map_err(e)?; }
    Ok(())
}

/// Width and height (4 bytes each, little-endian) followed by RGBA pixels.
#[tauri::command]
async fn snip_background(app: AppHandle) -> Result<tauri::ipc::Response, String> {
    let frozen = app.state::<Frozen>();
    let guard = frozen.0.lock().map_err(|e| e.to_string())?;
    let rgba = guard.as_ref().ok_or("No screenshot")?.to_rgba8();
    let mut out = [rgba.width().to_le_bytes(), rgba.height().to_le_bytes()].concat();
    out.extend_from_slice(rgba.as_raw());
    Ok(tauri::ipc::Response::new(out))
}

#[tauri::command]
fn show_overlay(app: AppHandle) {
    if let Some(w) = app.get_webview_window("overlay") { let _ = w.show(); let _ = w.set_focus(); }
}

// Window creation happens off the main thread to avoid a WebView2 deadlock on Windows.
fn snip(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || if let Err(e) = open_overlay(&app) { report(&app, Err(e)) });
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
    w.close().map_err(|e| e.to_string())?;
    let shot = app.state::<Frozen>().0.lock().map_err(|e| e.to_string())?.take();
    let outcome = shot.ok_or_else(|| "No screenshot".to_string()).map(|i| decoder::decode(&capture::crop(&i, &region)));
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
        .manage(Frozen::default())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app, _, e| if e.state == ShortcutState::Pressed { snip(app) })
            .build())
        .invoke_handler(tauri::generate_handler![start_region_snip, capture_and_decode_fullscreen, capture_and_decode_region, decode_image_bytes, cancel_snip, hide_main, snip_background, show_overlay])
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
