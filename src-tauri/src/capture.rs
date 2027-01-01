use image::DynamicImage;
use xcap::Monitor;

/// Box drawn in the overlay, in logical (CSS) pixels.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Region { pub x: f64, pub y: f64, pub width: f64, pub height: f64, pub viewport_width: f64, pub viewport_height: f64 }

fn err(e: impl std::fmt::Display) -> String { format!("Screen capture failed: {e}") }

/// Capture the monitor under a physical-pixel point.
pub fn monitor_at(x: f64, y: f64, scale: f64) -> Result<DynamicImage, String> {
    // macOS addresses monitors in logical points; Windows and X11 use physical pixels.
    let s = if cfg!(target_os = "macos") { scale } else { 1.0 };
    let monitor = Monitor::from_point((x / s) as i32, (y / s) as i32).map_err(err)?;
    Ok(DynamicImage::ImageRgba8(monitor.capture_image().map_err(err)?))
}

/// Crop the frozen screenshot. The overlay stretches it to fill the window, so scale by that ratio.
pub fn crop(img: &DynamicImage, r: &Region) -> DynamicImage {
    let sx = f64::from(img.width()) / r.viewport_width.max(1.0);
    let sy = f64::from(img.height()) / r.viewport_height.max(1.0);
    img.crop_imm((r.x * sx).max(0.0) as u32, (r.y * sy).max(0.0) as u32, (r.width * sx) as u32, (r.height * sy) as u32)
}
