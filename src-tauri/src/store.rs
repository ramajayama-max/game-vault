use tauri::{
    webview::{DownloadEvent, WebviewBuilder},
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl,
};

const BROWSER_LABEL: &str = "gamevault-browser";

fn browser(app: &AppHandle) -> Result<tauri::webview::Webview, String> {
    app.get_webview(BROWSER_LABEL)
        .ok_or_else(|| "The embedded browser has not been created yet.".to_string())
}

fn validate_url(value: &str) -> Result<url::Url, String> {
    let parsed = url::Url::parse(value)
        .map_err(|_| "Enter a valid website URL, including https://".to_string())?;
    if !matches!(parsed.scheme(), "https" | "http") {
        return Err("Only HTTP and HTTPS websites can be opened in GameVault Browser.".into());
    }
    Ok(parsed)
}

#[tauri::command]
pub async fn open_store_window(
    app: AppHandle,
    url: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<(), String> {
    let parsed = validate_url(&url)?;
    if width <= 0.0 || height <= 0.0 {
        return Err("The browser content area has no available size.".into());
    }

    if let Some(view) = app.get_webview(BROWSER_LABEL) {
        view.navigate(parsed)
            .map_err(|error| format!("Navigate browser: {error}"))?;
        view.set_position(LogicalPosition::new(x, y))
            .map_err(|error| format!("Position browser: {error}"))?;
        view.set_size(LogicalSize::new(width, height))
            .map_err(|error| format!("Resize browser: {error}"))?;
        view.show()
            .map_err(|error| format!("Show browser: {error}"))?;
        return Ok(());
    }

    let main = app
        .get_window("main")
        .ok_or_else(|| "GameVault main window is not available.".to_string())?;
    let download_app = app.clone();
    let builder = WebviewBuilder::new(BROWSER_LABEL, WebviewUrl::External(parsed))
        .on_navigation(|url| matches!(url.scheme(), "http" | "https"))
        .on_new_window(|_url, _features| tauri::webview::NewWindowResponse::Deny)
        .on_download(move |_webview, event| match event {
            DownloadEvent::Requested { url, destination } => {
                match crate::downloads::prepare_browser_download(&download_app, &url) {
                    Ok(path) => {
                        *destination = Some(path);
                        true
                    }
                    Err(_) => false,
                }
            }
            DownloadEvent::Finished {
                url,
                path,
                success,
            } => {
                if let Some(path) = path.as_deref() {
                    crate::downloads::finish_browser_download(
                        &download_app,
                        &url,
                        path,
                        success,
                    );
                }
                true
            }
            _ => true,
        });

    main.add_child(
        builder,
        LogicalPosition::new(x, y),
        LogicalSize::new(width, height),
    )
    .map_err(|error| format!("Create embedded browser: {error}"))?;
    Ok(())
}

#[tauri::command]
pub fn set_browser_bounds(
    app: AppHandle,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<(), String> {
    let view = browser(&app)?;
    if width <= 0.0 || height <= 0.0 {
        return view
            .hide()
            .map_err(|error| format!("Hide browser: {error}"));
    }
    view.set_position(LogicalPosition::new(x, y))
        .map_err(|error| format!("Position browser: {error}"))?;
    view.set_size(LogicalSize::new(width, height))
        .map_err(|error| format!("Resize browser: {error}"))
}

#[tauri::command]
pub fn hide_embedded_browser(app: AppHandle) -> Result<(), String> {
    if let Some(view) = app.get_webview(BROWSER_LABEL) {
        view.hide()
            .map_err(|error| format!("Hide browser: {error}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn store_go_back(app: AppHandle) -> Result<(), String> {
    browser(&app)?
        .eval("history.back()")
        .map_err(|error| format!("Browser back: {error}"))
}

#[tauri::command]
pub fn store_go_forward(app: AppHandle) -> Result<(), String> {
    browser(&app)?
        .eval("history.forward()")
        .map_err(|error| format!("Browser forward: {error}"))
}

#[tauri::command]
pub fn store_reload(app: AppHandle) -> Result<(), String> {
    browser(&app)?
        .reload()
        .map_err(|error| format!("Browser reload: {error}"))
}
