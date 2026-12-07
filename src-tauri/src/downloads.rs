use std::{
    fs::File,
    io::{Read, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    thread,
};

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadItem {
    id: String,
    url: String,
    file_name: String,
    path: String,
    downloaded_bytes: u64,
    total_bytes: Option<u64>,
    status: String,
    error: Option<String>,
}

#[derive(Default)]
pub struct DownloadManager {
    items: Arc<Mutex<Vec<DownloadItem>>>,
}

#[tauri::command]
pub fn list_downloads(manager: State<'_, DownloadManager>) -> Vec<DownloadItem> {
    manager.items.lock().map(|items| items.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn start_download(
    app: AppHandle,
    manager: State<'_, DownloadManager>,
    url: String,
) -> Result<String, String> {
    let parsed = url::Url::parse(url.trim())
        .map_err(|_| "Enter a valid direct download URL".to_string())?;
    if !matches!(parsed.scheme(), "https" | "http") {
        return Err("Only HTTP and HTTPS downloads are supported".into());
    }

    let raw = parsed
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .filter(|segment| !segment.is_empty())
        .unwrap_or("download.bin");
    let safe: String = raw
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect();

    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed).to_string();
    let dir = app
        .path()
        .download_dir()
        .map_err(|error| error.to_string())?
        .join("GameVault");
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("Create download folder: {error}"))?;
    let path: PathBuf = dir.join(format!("{id}-{safe}"));

    manager
        .items
        .lock()
        .map_err(|_| "Download manager lock failed".to_string())?
        .push(DownloadItem {
            id: id.clone(),
            url: url.clone(),
            file_name: safe,
            path: path.to_string_lossy().into_owned(),
            downloaded_bytes: 0,
            total_bytes: None,
            status: "queued".into(),
            error: None,
        });

    let items = manager.items.clone();
    let worker_id = id.clone();
    thread::spawn(move || {
        let update = |callback: &mut dyn FnMut(&mut DownloadItem)| {
            if let Ok(mut list) = items.lock() {
                if let Some(item) = list.iter_mut().find(|item| item.id == worker_id) {
                    callback(item);
                }
            }
        };

        update(&mut |item| item.status = "downloading".into());

        let result = (|| -> Result<(), String> {
            let client = reqwest::blocking::Client::builder()
                .user_agent("GameVault/0.1.0")
                .build()
                .map_err(|error| error.to_string())?;
            let mut response = client
                .get(&url)
                .send()
                .map_err(|error| format!("Request failed: {error}"))?
                .error_for_status()
                .map_err(|error| format!("Download response: {error}"))?;

            let total = response.content_length();
            update(&mut |item| item.total_bytes = total);

            let mut file = File::create(&path)
                .map_err(|error| format!("Create download file: {error}"))?;
            let mut buffer = [0u8; 65536];
            loop {
                let count = response
                    .read(&mut buffer)
                    .map_err(|error| format!("Download interrupted: {error}"))?;
                if count == 0 {
                    break;
                }
                file.write_all(&buffer[..count])
                    .map_err(|error| format!("Write download: {error}"))?;
                update(&mut |item| item.downloaded_bytes += count as u64);
            }
            file.flush().map_err(|error| error.to_string())?;
            Ok(())
        })();

        match result {
            Ok(()) => update(&mut |item| item.status = "completed".into()),
            Err(error) => {
                let _ = std::fs::remove_file(&path);
                update(&mut |item| {
                    item.status = "failed".into();
                    item.error = Some(error.clone());
                });
            }
        }
    });

    Ok(id)
}

pub(crate) fn prepare_browser_download(
    app: &AppHandle,
    url: &url::Url,
) -> Result<PathBuf, String> {
    let raw = url
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .filter(|segment| !segment.is_empty())
        .unwrap_or("download.bin");
    let safe: String = raw
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect();

    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed).to_string();
    let dir = app
        .path()
        .download_dir()
        .map_err(|error| error.to_string())?
        .join("GameVault");
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let path = dir.join(format!("{id}-{safe}"));

    let items = app.state::<DownloadManager>().items.clone();
    {
        let mut list = items
            .lock()
            .map_err(|_| "Download manager lock failed".to_string())?;
        list.push(DownloadItem {
            id,
            url: url.to_string(),
            file_name: safe,
            path: path.to_string_lossy().into_owned(),
            downloaded_bytes: 0,
            total_bytes: None,
            status: "downloading".into(),
            error: None,
        });
    }

    Ok(path)
}

pub(crate) fn finish_browser_download(
    app: &AppHandle,
    url: &url::Url,
    path: &std::path::Path,
    success: bool,
) {
    let items = app.state::<DownloadManager>().items.clone();
    {
        let mut list = match items.lock() {
            Ok(list) => list,
            Err(_) => return,
        };
        if let Some(item) = list
            .iter_mut()
            .find(|item| item.url == url.as_str() && item.status == "downloading")
        {
            item.path = path.to_string_lossy().into_owned();
            if success {
                item.status = "completed".into();
                item.downloaded_bytes = std::fs::metadata(path)
                    .map(|metadata| metadata.len())
                    .unwrap_or(0);
            } else {
                item.status = "failed".into();
                item.error = Some("The browser download did not complete".into());
            }
        }
    }
}
