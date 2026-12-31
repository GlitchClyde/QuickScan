use image::DynamicImage;
use tauri::WebviewWindow;
use xcap::Monitor;

/// Box drawn in the overlay, in logical (CSS) pixels.
#[derive(serde::Deserialize)]
pub struct Region { pub x: f64, pub y: f64, pub width: f64, pub height: f64 }

fn err(e: impl std::fmt::Display) -> String { format!("Screen capture failed: {e}") }

/// Capture the monitor under a physical-pixel point.
pub fn monitor_at(x: f64, y: f64, scale: f64) -> Result<DynamicImage, String> {
    // macOS addresses monitors in logical points; Windows and X11 use physical pixels.
    let s = if cfg!(target_os = "macos") { scale } else { 1.0 };
    let monitor = Monitor::from_point((x / s) as i32, (y / s) as i32).map_err(err)?;
    Ok(DynamicImage::ImageRgba8(monitor.capture_image().map_err(err)?))
}

/// Screen position of the overlay's content, plus its scale and monitor origin.
pub struct Placement { x: f64, y: f64, scale: f64, monitor: (f64, f64) }

pub fn placement(w: &WebviewWindow) -> Result<Placement, String> {
    let pos = w.inner_position().map_err(err)?;
    let monitor = w.current_monitor().map_err(err)?.ok_or("No monitor found")?;
    let origin = monitor.position();
    Ok(Placement { x: pos.x as f64, y: pos.y as f64, scale: w.scale_factor().map_err(err)?, monitor: (origin.x as f64, origin.y as f64) })
}

pub fn region(p: &Placement, r: &Region) -> Result<DynamicImage, String> {
    let img = monitor_at(p.monitor.0 + 1.0, p.monitor.1 + 1.0, p.scale)?;
    let x = (p.x - p.monitor.0 + r.x * p.scale).max(0.0) as u32;
    let y = (p.y - p.monitor.1 + r.y * p.scale).max(0.0) as u32;
    Ok(img.crop_imm(x, y, (r.width * p.scale) as u32, (r.height * p.scale) as u32))
}
