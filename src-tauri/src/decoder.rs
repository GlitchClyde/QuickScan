use image::{imageops::{resize, FilterType}, DynamicImage, GrayImage};

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult { pub payload: String, pub kind: &'static str, pub risk_flags: Vec<&'static str> }

const SHORTENERS: [&str; 8] = ["bit.ly", "tinyurl.com", "t.co", "goo.gl", "ow.ly", "is.gd", "cutt.ly", "rb.gy"];

fn classify(payload: String) -> ScanResult {
    let lower = payload.to_ascii_lowercase();
    let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://"));
    let mut risk_flags = Vec::new();
    if lower.starts_with("http://") { risk_flags.push("http-only"); }
    if let Some(rest) = rest {
        let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or("");
        if authority.contains('@') { risk_flags.push("hidden-host"); }
        let host = authority.rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("");
        let host = host.trim_end_matches('.').trim_start_matches("www.");
        if SHORTENERS.contains(&host) { risk_flags.push("shortener"); }
    }
    let kind = if rest.is_some() { "url" } else if lower.starts_with("wifi:") { "wifi" } else { "text" };
    ScanResult { payload, kind, risk_flags }
}

fn read(gray: &GrayImage, found: &mut Vec<String>) {
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(
        gray.width() as usize, gray.height() as usize,
        |x, y| gray.get_pixel(x as u32, y as u32).0[0],
    );
    for grid in prepared.detect_grids() {
        if let Ok((_, text)) = grid.decode() {
            if !found.contains(&text) { found.push(text); }
        }
    }
}

/// Add a plain margin: tightly drawn boxes often cut off the blank border a QR code needs.
fn pad(img: &GrayImage, shade: u8) -> GrayImage {
    let m = (img.width().min(img.height()) / 8).max(16);
    let mut out = GrayImage::from_pixel(img.width() + 2 * m, img.height() + 2 * m, image::Luma([shade]));
    image::imageops::replace(&mut out, img, m.into(), m.into());
    out
}

pub fn decode(img: &DynamicImage) -> Vec<ScanResult> {
    let gray = img.to_luma8();
    let mut inverted = gray.clone();
    image::imageops::invert(&mut inverted);
    let mut found = Vec::new();
    for base in [&gray, &inverted] {
        read(base, &mut found);
        read(&pad(base, 255), &mut found);
        // Small codes decode better enlarged. Huge screenshots are not enlarged, to save memory.
        if u64::from(base.width()) * u64::from(base.height()) <= 4_500_000 {
            let (w, h) = (base.width() * 2, base.height() * 2);
            for filter in [FilterType::Nearest, FilterType::CatmullRom] {
                read(&pad(&resize(base, w, h, filter), 255), &mut found);
            }
        }
    }
    found.into_iter().map(classify).collect()
}

#[cfg(test)]
mod tests {
    use super::classify;
    #[test]
    fn flags_risky_links() {
        assert_eq!(classify("HTTP://www.bit.ly/x".into()).risk_flags, ["http-only", "shortener"]);
        assert_eq!(classify("https://bank.com@evil.test".into()).risk_flags, ["hidden-host"]);
        assert!(classify("https://example.com/?u=a@b".into()).risk_flags.is_empty());
        assert_eq!(classify("javascript:alert(1)".into()).kind, "text");
    }
}
