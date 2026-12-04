use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

#[tauri::command]
pub fn open_store_window(app: AppHandle, url: String) -> Result<(), String> {
    let parsed = url::Url::parse(&url).map_err(|_| "Enter a valid website URL, including https://".to_string())?;
    if !matches!(parsed.scheme(), "https" | "http") { return Err("Only HTTP and HTTPS websites can be opened in the Store.".into()); }
    if let Some(window) = app.get_webview_window("store") { window.set_focus().map_err(|e| e.to_string())?; return Ok(()); }
    WebviewWindowBuilder::new(&app, "store", WebviewUrl::External(parsed))
        .title("GameVault Store")
        .inner_size(1180.0, 800.0)
        .min_inner_size(800.0, 600.0)
        .build().map(|_| ()).map_err(|e| format!("Open Store window: {e}"))
}
