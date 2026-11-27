pub const RADAR_BASE_URL: &str =
    "https://opendata.chmi.cz/meteorology/weather/radar/composite/maxz/png/";
pub const SAT_BASE_URL: &str = "https://opendata.chmi.cz/meteorology/weather/satellite/geo/";
pub const ALLOWED_SAT_PRODUCTS: &[&str] = &[
    "ir108", "vis-ir", "ir108BT", "airmass", "24M", "night-M", "wv062",
];
pub const MAX_RADAR_FRAMES: usize = 288;
pub const MAX_SAT_FRAMES: usize = 192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameEntry {
    pub url: String,
    pub timestamp_ms: i64,
}

pub fn is_valid_satellite_product(product: &str) -> bool {
    ALLOWED_SAT_PRODUCTS.contains(&product)
}

pub fn validate_coordinates(lat: f64, lon: f64) -> Result<(), String> {
    if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
        return Err(format!("Invalid latitude: {lat}"));
    }
    if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
        return Err(format!("Invalid longitude: {lon}"));
    }
    Ok(())
}

pub fn build_nominatim_url(lat: f64, lon: f64) -> String {
    format!(
        "https://nominatim.openstreetmap.org/reverse?format=json&addressdetails=1&lat={lat}&lon={lon}"
    )
}

pub fn build_radar_url(filename: &str) -> String {
    format!("{RADAR_BASE_URL}{filename}")
}

pub fn build_satellite_url(product: &str, filename: &str) -> String {
    format!("{SAT_BASE_URL}{product}/{filename}")
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

/// Howard Hinnant's civil-from-days inverse: days since 1970-01-01.
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (month as i64 + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn utc_ymd_hm_to_millis(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
) -> Option<i64> {
    let max_day = days_in_month(year, month)?;
    if day < 1 || day > max_day || hour > 23 || minute > 59 {
        return None;
    }
    let days = days_from_civil(year as i64, month, day);
    let secs = days
        .checked_mul(86_400)?
        .checked_add(hour as i64 * 3_600 + minute as i64 * 60)?;
    secs.checked_mul(1_000)
}

fn parse_ascii_u32(s: &str) -> Option<u32> {
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn parse_ascii_i32(s: &str) -> Option<i32> {
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn extract_hrefs(html: &str) -> Vec<&str> {
    let mut hrefs = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"href=") {
            let after_eq = i + 5;
            if after_eq < bytes.len() {
                let quote = bytes[after_eq];
                if quote == b'"' || quote == b'\'' {
                    let start = after_eq + 1;
                    if let Some(rel_end) = bytes[start..].iter().position(|&b| b == quote) {
                        let end = start + rel_end;
                        if let Some(href) = html.get(start..end) {
                            hrefs.push(href);
                        }
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    hrefs
}

pub fn parse_radar_listing(html: &str, frame_count: usize) -> Vec<FrameEntry> {
    let count = frame_count.clamp(1, MAX_RADAR_FRAMES);
    let mut entries = Vec::new();

    for href in extract_hrefs(html) {
        if href.contains('/') || href.contains("..") {
            continue;
        }
        let Some(rest) = href
            .strip_prefix("pacz2gmaps3.z_max3d.")
            .and_then(|s| s.strip_suffix(".0.png"))
        else {
            continue;
        };
        if rest.len() != 13 || rest.as_bytes()[8] != b'.' {
            continue;
        }
        let (date_part, time_part) = (&rest[..8], &rest[9..13]);
        let (Some(year), Some(month), Some(day), Some(hour), Some(minute)) = (
            parse_ascii_i32(&date_part[0..4]),
            parse_ascii_u32(&date_part[4..6]),
            parse_ascii_u32(&date_part[6..8]),
            parse_ascii_u32(&time_part[0..2]),
            parse_ascii_u32(&time_part[2..4]),
        ) else {
            continue;
        };
        if let Some(timestamp_ms) = utc_ymd_hm_to_millis(year, month, day, hour, minute) {
            entries.push(FrameEntry {
                url: build_radar_url(href),
                timestamp_ms,
            });
        }
    }

    entries.sort_by_key(|e| e.timestamp_ms);
    entries.dedup_by_key(|e| e.timestamp_ms);

    let Some(newest) = entries.last() else {
        return Vec::new();
    };
    let anchor_mod = (newest.timestamp_ms / 60_000).rem_euclid(10);
    let mut filtered: Vec<FrameEntry> = entries
        .iter()
        .filter(|e| (e.timestamp_ms / 60_000).rem_euclid(10) == anchor_mod)
        .cloned()
        .collect();

    if filtered.is_empty() {
        filtered = entries;
    }

    let start = filtered.len().saturating_sub(count);
    filtered.split_off(start)
}

pub fn parse_satellite_listing(html: &str, product: &str, frame_count: usize) -> Vec<FrameEntry> {
    if !is_valid_satellite_product(product) {
        return Vec::new();
    }
    let count = frame_count.clamp(1, MAX_SAT_FRAMES);
    let suffix = format!("_geo_{product}_cz.jpg");
    let mut entries = Vec::new();

    for href in extract_hrefs(html) {
        if href.contains('/') || href.contains("..") {
            continue;
        }
        let Some(ts) = href.strip_suffix(&suffix) else {
            continue;
        };
        if ts.len() != 12 {
            continue;
        }
        let (Some(year), Some(month), Some(day), Some(hour), Some(minute)) = (
            parse_ascii_i32(&ts[0..4]),
            parse_ascii_u32(&ts[4..6]),
            parse_ascii_u32(&ts[6..8]),
            parse_ascii_u32(&ts[8..10]),
            parse_ascii_u32(&ts[10..12]),
        ) else {
            continue;
        };
        if let Some(timestamp_ms) = utc_ymd_hm_to_millis(year, month, day, hour, minute) {
            entries.push(FrameEntry {
                url: build_satellite_url(product, href),
                timestamp_ms,
            });
        }
    }

    entries.sort_by_key(|e| e.timestamp_ms);
    entries.dedup_by_key(|e| e.timestamp_ms);

    let start = entries.len().saturating_sub(count);
    entries.split_off(start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_utc_ymd_hm_to_millis() {
        assert_eq!(utc_ymd_hm_to_millis(1970, 1, 1, 0, 0), Some(0));
        assert_eq!(
            utc_ymd_hm_to_millis(2024, 2, 29, 12, 30),
            Some(1_709_209_800_000)
        );
        assert_eq!(
            utc_ymd_hm_to_millis(2026, 11, 27, 22, 55),
            Some(1_795_820_100_000)
        );
        assert_eq!(utc_ymd_hm_to_millis(2025, 2, 29, 0, 0), None);
        assert_eq!(utc_ymd_hm_to_millis(2026, 13, 1, 0, 0), None);
        assert_eq!(utc_ymd_hm_to_millis(2026, 11, 27, 24, 0), None);
    }

    #[test]
    fn test_parse_radar_listing_anchored_to_55_and_deduped() {
        let html = r#"
            <a href="../">../</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2255.0.png">newest</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2230.0.png">30</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2235.0.png">35</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2240.0.png">40</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2245.0.png">45</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2245.0.png">45 dup</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2250.0.png">50</a>
            <a href="other.png">other</a>
            <a href="../pacz2gmaps3.z_max3d.20261127.2255.0.png">traversal</a>
        "#;
        let frames = parse_radar_listing(html, 10);
        let urls: Vec<&str> = frames.iter().map(|f| f.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://opendata.chmi.cz/meteorology/weather/radar/composite/maxz/png/pacz2gmaps3.z_max3d.20261127.2235.0.png",
                "https://opendata.chmi.cz/meteorology/weather/radar/composite/maxz/png/pacz2gmaps3.z_max3d.20261127.2245.0.png",
                "https://opendata.chmi.cz/meteorology/weather/radar/composite/maxz/png/pacz2gmaps3.z_max3d.20261127.2255.0.png",
            ]
        );
        assert!(frames.windows(2).all(|w| w[0].timestamp_ms < w[1].timestamp_ms));
    }

    #[test]
    fn test_parse_radar_listing_anchored_to_00_and_limit() {
        let html = r#"
            <a href="pacz2gmaps3.z_max3d.20261127.2230.0.png">30</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2235.0.png">35</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2240.0.png">40</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2245.0.png">45</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2250.0.png">50</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2255.0.png">55</a>
            <a href="pacz2gmaps3.z_max3d.20261127.2300.0.png">00</a>
        "#;
        let frames = parse_radar_listing(html, 2);
        let urls: Vec<&str> = frames.iter().map(|f| f.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://opendata.chmi.cz/meteorology/weather/radar/composite/maxz/png/pacz2gmaps3.z_max3d.20261127.2250.0.png",
                "https://opendata.chmi.cz/meteorology/weather/radar/composite/maxz/png/pacz2gmaps3.z_max3d.20261127.2300.0.png",
            ]
        );
    }

    #[test]
    fn test_parse_satellite_listing_filters_cz_and_orders() {
        let html = r#"
            <a href="202611271445_geo_vis-ir_ce.jpg">ce</a>
            <a href="202611271445_geo_vis-ir_eu.jpg">eu</a>
            <a href="202611271500_geo_vis-ir_cz.jpg">cz2</a>
            <a href="202611271430_geo_vis-ir_cz.jpg">cz1</a>
            <a href="202611271445_geo_vis-ir_cz.jpg">cz1b</a>
        "#;
        let frames = parse_satellite_listing(html, "vis-ir", 10);
        let urls: Vec<&str> = frames.iter().map(|f| f.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://opendata.chmi.cz/meteorology/weather/satellite/geo/vis-ir/202611271430_geo_vis-ir_cz.jpg",
                "https://opendata.chmi.cz/meteorology/weather/satellite/geo/vis-ir/202611271445_geo_vis-ir_cz.jpg",
                "https://opendata.chmi.cz/meteorology/weather/satellite/geo/vis-ir/202611271500_geo_vis-ir_cz.jpg",
            ]
        );

        let ir_html = r#"
            <a href="202611272215_geo_ir108_cz.jpg">1</a>
            <a href="202611272230_geo_ir108_cz.jpg">2</a>
            <a href="202611272245_geo_ir108_cz.jpg">3</a>
        "#;
        let ir_frames = parse_satellite_listing(ir_html, "ir108", 2);
        assert_eq!(ir_frames.len(), 2);
        assert!(ir_frames[0].url.ends_with("202611272230_geo_ir108_cz.jpg"));
        assert!(ir_frames[1].url.ends_with("202611272245_geo_ir108_cz.jpg"));
    }

    #[test]
    fn test_is_valid_satellite_product() {
        assert!(is_valid_satellite_product("ir108"));
        assert!(is_valid_satellite_product("vis-ir"));
        assert!(!is_valid_satellite_product("../ir108"));
        assert!(!is_valid_satellite_product("ir108/.."));
        assert!(!is_valid_satellite_product("unknown"));
    }

    #[test]
    fn test_validate_coordinates() {
        assert!(validate_coordinates(50.0755, 14.4378).is_ok());
        assert!(validate_coordinates(-90.0, 180.0).is_ok());
        assert!(validate_coordinates(f64::NAN, 14.0).is_err());
        assert!(validate_coordinates(50.0, f64::INFINITY).is_err());
        assert!(validate_coordinates(91.0, 14.0).is_err());
        assert!(validate_coordinates(50.0, -181.0).is_err());
    }
}
