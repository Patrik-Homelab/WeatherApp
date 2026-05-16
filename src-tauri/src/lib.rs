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
        .invoke_handler(tauri::generate_handler![get_town])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
