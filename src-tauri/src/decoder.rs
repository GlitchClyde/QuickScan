use image::{DynamicImage, GrayImage};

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

pub fn decode(img: &DynamicImage) -> Vec<ScanResult> {
    let gray: GrayImage = img.to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(
        gray.width() as usize, gray.height() as usize,
        |x, y| gray.get_pixel(x as u32, y as u32).0[0],
    );
    prepared.detect_grids().iter()
        .filter_map(|g| g.decode().ok())
        .map(|(_, text)| classify(text))
        .collect()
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
