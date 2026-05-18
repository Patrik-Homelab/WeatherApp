use std::thread::current;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::{Duration, Timelike, Utc};
use tauri_plugin_log::log::{error, info};

#[tauri::command]
async fn get_town(
    app_handle: tauri::AppHandle,
    lat: f64,
    lon: f64,
) -> Result<serde_json::Value, String> {
    let version = app_handle.package_info().version.clone();
    let url =
        format!("https://nominatim.openstreetmap.org/reverse?format=json&lat={lat}&lon={lon}");

    let client = tauri_plugin_http::reqwest::Client::new();
    let res = client
        .get(&url)
        .header(
            "User-Agent",
            format!(
                "WeatherApp/{} (https://github.com/Patrik-Homelab/WeatherApp)",
                version
            ),
        )
        .send()
        .await
        .map_err(|e| format!("Error fetching town: {}", e))?;

    let json: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("Error parsing JSON: {}", e))?;

    Ok(json)
}

#[tauri::command]
async fn fetch_radar_sequence() -> Result<Vec<(String, String /* URL, DateTime in UTC */)>, String>
{
    let client = tauri_plugin_http::reqwest::Client::new();
    let mut frames = Vec::new();

    let now = Utc::now();
    let minute = now.minute() - (now.minute() % 10);
    let mut current_frame_time = now.with_minute(minute).unwrap().with_second(0).unwrap();

    // Fetch the last 6 frames (1 hour)
    for _ in 0..6 {
        // CHMÚ format: pacz2gmaps3.z_max3d.YYYYMMDD.HHMM.0.png
        let timestamp = current_frame_time.format("%Y%m%d.%H%M").to_string();
        let url = format!(
            "https://intranet.chmi.cz/files/portal/docs/meteo/rad/inca-cz/data/czrad-z_max3d/pacz2gmaps3.z_max3d.{}.0.png",
            timestamp
        );

        info!("Fetching radar frame: {}", url);

        let res = client
            .get(&url)
            .header("User-Agent", "WeatherApp/1.0")
            .send()
            .await;

        if let Ok(response) = res {
            if response.status().is_success() {
                if let Ok(bytes) = response.bytes().await {
                    let b64 = STANDARD.encode(bytes);
                    // Push to the front so the oldest frame is first in the animation array
                    frames.insert(
                        0,
                        (
                            format!("data:image/png;base64,{}", b64),
                            current_frame_time.timestamp_millis().to_string(),
                        ),
                    );
                }
            } else {
                error!(
                    "Frame {} not available yet (Status: {})",
                    timestamp,
                    response.status()
                );
            }
        }

        // Step back 10 minutes for the next loop iteration
        current_frame_time -= Duration::minutes(10);
    }

    Ok(frames)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_geolocation::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_town, fetch_radar_sequence])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
