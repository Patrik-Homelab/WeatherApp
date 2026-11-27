mod chmi;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::{Duration, Timelike, Utc};
use std::time::Duration as StdDuration;
use tauri_plugin_log::log::{error, info};

struct HttpClient(tauri_plugin_http::reqwest::Client);

fn build_user_agent(app_handle: &tauri::AppHandle) -> String {
    let version = &app_handle.package_info().version;
    format!("WeatherApp/{version} (https://github.com/Patrik-Homelab/WeatherApp)")
}

async fn fetch_frames_concurrent(
    client: tauri_plugin_http::reqwest::Client,
    entries: Vec<chmi::FrameEntry>,
    mime: &'static str,
    user_agent: String,
) -> Vec<(String, String)> {
    let mut frames = Vec::new();

    for chunk in entries.chunks(6) {
        let mut handles = Vec::with_capacity(chunk.len());
        for entry in chunk {
            let client = client.clone();
            let user_agent = user_agent.clone();
            let entry = entry.clone();

            handles.push(tauri::async_runtime::spawn(async move {
                info!("Fetching frame: {}", entry.url);
                match client
                    .get(&entry.url)
                    .header("User-Agent", &user_agent)
                    .send()
                    .await
                {
                    Ok(response) if response.status().is_success() => match response.bytes().await
                    {
                        Ok(bytes) => {
                            let b64 = STANDARD.encode(bytes);
                            Some((
                                format!("data:{mime};base64,{b64}"),
                                entry.timestamp_ms.to_string(),
                            ))
                        }
                        Err(err) => {
                            error!("Failed to read frame bytes from {}: {}", entry.url, err);
                            None
                        }
                    },
                    Ok(response) => {
                        error!(
                            "Frame {} not available (Status: {})",
                            entry.url,
                            response.status()
                        );
                        None
                    }
                    Err(err) => {
                        error!("Failed to fetch frame {}: {}", entry.url, err);
                        None
                    }
                }
            }));
        }

        for handle in handles {
            if let Ok(Some(frame)) = handle.await {
                frames.push(frame);
            }
        }
    }

    frames
}

fn build_radar_fallback_entries(count: usize) -> Vec<chmi::FrameEntry> {
    let now = Utc::now();
    let minute = now.minute() - (now.minute() % 10);
    let mut current_frame_time = now
        .with_minute(minute)
        .and_then(|t| t.with_second(0))
        .unwrap_or(now);

    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let filename = format!(
            "pacz2gmaps3.z_max3d.{}.0.png",
            current_frame_time.format("%Y%m%d.%H%M")
        );
        entries.push(chmi::FrameEntry {
            url: chmi::build_radar_url(&filename),
            timestamp_ms: current_frame_time.timestamp_millis(),
        });
        current_frame_time -= Duration::minutes(10);
    }
    entries.reverse();
    entries
}

fn build_satellite_fallback_entries(product: &str, count: usize) -> Vec<chmi::FrameEntry> {
    let now = Utc::now();
    let minute = now.minute() - (now.minute() % 15);
    let mut current_frame_time = now
        .with_minute(minute)
        .and_then(|t| t.with_second(0))
        .unwrap_or(now);

    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let filename = format!(
            "{}_geo_{}_cz.jpg",
            current_frame_time.format("%Y%m%d%H%M"),
            product
        );
        entries.push(chmi::FrameEntry {
            url: chmi::build_satellite_url(product, &filename),
            timestamp_ms: current_frame_time.timestamp_millis(),
        });
        current_frame_time -= Duration::minutes(15);
    }
    entries.reverse();
    entries
}

#[tauri::command]
async fn get_town(
    app_handle: tauri::AppHandle,
    http: tauri::State<'_, HttpClient>,
    lat: f64,
    lon: f64,
) -> Result<serde_json::Value, String> {
    chmi::validate_coordinates(lat, lon)?;

    let user_agent = build_user_agent(&app_handle);
    let url = chmi::build_nominatim_url(lat, lon);

    let res = http
        .0
        .get(&url)
        .header("User-Agent", &user_agent)
        .header("Accept-Language", "cs,en;q=0.8")
        .send()
        .await
        .map_err(|e| format!("Error fetching town: {e}"))?;

    let status = res.status();
    if !status.is_success() {
        let body = res.text().await.unwrap_or_default();
        let snippet: String = body.chars().take(200).collect();
        error!("Nominatim returned HTTP {status}: {snippet}");
        return Err(format!("Nominatim returned status {status}: {snippet}"));
    }

    let json: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("Error parsing JSON: {e}"))?;

    if let Some(err) = json.get("error") {
        error!("Nominatim returned error payload: {err}");
        return Err(format!("Nominatim error: {err}"));
    }

    Ok(json)
}

#[tauri::command]
async fn fetch_radar_sequence(
    app_handle: tauri::AppHandle,
    http: tauri::State<'_, HttpClient>,
    frame_count: usize,
) -> Result<Vec<(String, String /* URL, DateTime in UTC */)>, String> {
    let user_agent = build_user_agent(&app_handle);
    let count = frame_count.clamp(1, chmi::MAX_RADAR_FRAMES);
    let mut listing_err: Option<String> = None;

    let mut entries = match http
        .0
        .get(chmi::RADAR_BASE_URL)
        .header("User-Agent", &user_agent)
        .send()
        .await
    {
        Ok(res) if res.status().is_success() => match res.text().await {
            Ok(html) => chmi::parse_radar_listing(&html, count),
            Err(err) => {
                let msg = format!("Error reading radar listing: {err}");
                error!("{msg}");
                listing_err = Some(msg);
                Vec::new()
            }
        },
        Ok(res) => {
            let msg = format!("Radar listing returned status {}", res.status());
            error!("{msg}");
            listing_err = Some(msg);
            Vec::new()
        }
        Err(err) => {
            let msg = format!("Error fetching radar listing: {err}");
            error!("{msg}");
            listing_err = Some(msg);
            Vec::new()
        }
    };

    if entries.is_empty() {
        entries = build_radar_fallback_entries(count);
    }

    let frames = fetch_frames_concurrent(http.0.clone(), entries, "image/png", user_agent).await;
    if frames.is_empty() {
        if let Some(err) = listing_err {
            return Err(err);
        }
    }

    Ok(frames)
}

#[tauri::command]
async fn fetch_satellite_sequence(
    app_handle: tauri::AppHandle,
    http: tauri::State<'_, HttpClient>,
    product: String,
    frame_count: usize,
) -> Result<Vec<(String, String /* URL, DateTime in UTC */)>, String> {
    if !chmi::is_valid_satellite_product(&product) {
        return Err(format!("Unsupported satellite product: {product}"));
    }

    let user_agent = build_user_agent(&app_handle);
    let count = frame_count.clamp(1, chmi::MAX_SAT_FRAMES);
    let listing_url = format!("{}{}/", chmi::SAT_BASE_URL, product);
    let mut listing_err: Option<String> = None;

    let mut entries = match http
        .0
        .get(&listing_url)
        .header("User-Agent", &user_agent)
        .send()
        .await
    {
        Ok(res) if res.status().is_success() => match res.text().await {
            Ok(html) => chmi::parse_satellite_listing(&html, &product, count),
            Err(err) => {
                let msg = format!("Error reading satellite listing: {err}");
                error!("{msg}");
                listing_err = Some(msg);
                Vec::new()
            }
        },
        Ok(res) => {
            let msg = format!("Satellite listing returned status {}", res.status());
            error!("{msg}");
            listing_err = Some(msg);
            Vec::new()
        }
        Err(err) => {
            let msg = format!("Error fetching satellite listing: {err}");
            error!("{msg}");
            listing_err = Some(msg);
            Vec::new()
        }
    };

    if entries.is_empty() {
        entries = build_satellite_fallback_entries(&product, count);
    }

    let frames = fetch_frames_concurrent(http.0.clone(), entries, "image/jpeg", user_agent).await;
    if frames.is_empty() {
        if let Some(err) = listing_err {
            return Err(err);
        }
    }

    Ok(frames)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let client = tauri_plugin_http::reqwest::Client::builder()
        .connect_timeout(StdDuration::from_secs(10))
        .timeout(StdDuration::from_secs(15))
        .build()
        .expect("failed to build HTTP client");

    tauri::Builder::default()
        .manage(HttpClient(client))
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_http::init())
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_geolocation::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_town,
            fetch_radar_sequence,
            fetch_satellite_sequence
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
