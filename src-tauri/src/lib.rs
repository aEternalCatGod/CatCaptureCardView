mod signal;

#[cfg(target_os = "linux")]
use webkit2gtk::{PermissionRequestExt, SettingsExt, WebViewExt};

/// Tells the frontend if the capture card sends a picture.
/// The check blocks for a moment, so it runs on a blocking thread.
#[tauri::command]
async fn is_signal_active() -> bool {
    tauri::async_runtime::spawn_blocking(|| signal::is_active(signal::DEVICE_PATH))
        .await
        .unwrap_or(false)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            #[cfg(target_os = "linux")]
            {
                use tauri::Manager;
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.with_webview(|webview| {
                        let wk = webview.inner();
                        // Enable WebRTC / MediaStream in WebKitGTK
                        if let Some(settings) = wk.settings() {
                            settings.set_enable_media_stream(true);
                            settings.set_enable_webrtc(true);
                        }
                        // Automatically approve camera/capture card permission requests
                        wk.connect_permission_request(|_, request| {
                            request.allow();
                            true
                        });
                    });
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![is_signal_active])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
