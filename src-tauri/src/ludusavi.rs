use std::{fs, path::{Path, PathBuf}, process::Command};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const MANIFEST_URL: &str = "https://raw.githubusercontent.com/mtkennerly/ludusavi-manifest/master/data/manifest.yaml";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LudusaviStatus {
    pub available: bool,
    pub version: String,
    pub config_dir: String,
    pub backup_dir: String,\n    pub roots: Vec<String>,
}

fn executable(app: &AppHandle) -> Result<PathBuf, String> {
    let bundled = app.path().resource_dir().map_err(|e| e.to_string())?.join("resources").join("ludusavi.exe");
    if bundled.is_file() { return Ok(bundled); }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join("ludusavi.exe");
            if candidate.is_file() { return Ok(candidate); }
        }
    }
    Err("The bundled Ludusavi engine is missing. Reinstall the latest GameVault build.".into())
}

fn dirs(app: &AppHandle) -> Result<(PathBuf, PathBuf), String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let config = data.join("ludusavi");
    let backups = data.join("Backups");
    fs::create_dir_all(&config).map_err(|e| format!("Create Ludusavi config: {e}"))?;
    fs::create_dir_all(&backups).map_err(|e| format!("Create backup folder: {e}"))?;
    Ok((config, backups))
}

fn quote_yaml(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "/").replace('"', "\\\""))
}

fn write_config(config: &Path, backups: &Path, roots: &[String]) -> Result<(), String> {
    let mut yaml = format!(
        "manifest:\n  enable: true\n  url: \"{}\"\nroots:\n",
        MANIFEST_URL
    );
    for root in roots {
        yaml.push_str(&format!("  - path: {}\n    store: other\n", quote_yaml(root)));
    }
    yaml.push_str(&format!("backup:\n  path: {}\n  format:\n    chosen: zip\n    zip:\n      compression: deflate\n  retention:\n    full: 10\n    differential: 5\nrestore:\n  path: {}\n", quote_yaml(&backups.to_string_lossy()), quote_yaml(&backups.to_string_lossy())));
    fs::write(config.join("config.yaml"), yaml).map_err(|e| format!("Write Ludusavi config: {e}"))
}

fn read_roots(config: &Path) -> Vec<String> {
    fs::read(config.join("roots.json")).ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<String>>(&bytes).ok())
        .unwrap_or_default()
}

fn save_roots(config: &Path, roots: &[String]) -> Result<(), String> {
    fs::write(config.join("roots.json"), serde_json::to_vec_pretty(roots).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Save game roots: {e}"))
}

fn run_cli(app: &AppHandle, args: &[&str]) -> Result<String, String> {
    let exe = executable(app)?;
    let (config, _) = dirs(app)?;
    let output = Command::new(exe).arg("--config").arg(config).args(args).output()
        .map_err(|e| format!("Run Ludusavi: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        return Err(if stderr.is_empty() { stdout } else { stderr });
    }
    Ok(if stdout.is_empty() { stderr } else { stdout })
}

#[tauri::command]
pub fn ludusavi_status(app: AppHandle) -> Result<LudusaviStatus, String> {
    let exe = executable(&app)?;
    let (config, backups) = dirs(&app)?;
    let roots = read_roots(&config);
    write_config(&config, &backups, &roots)?;
    let output = Command::new(exe).arg("--version").output().map_err(|e| e.to_string())?;
    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(LudusaviStatus { available: output.status.success(), version, config_dir: config.to_string_lossy().into_owned(), backup_dir: backups.to_string_lossy().into_owned(), roots })
}

#[tauri::command]
pub fn ludusavi_add_root(app: AppHandle, path: String) -> Result<Vec<String>, String> {
    let candidate = PathBuf::from(path.trim());
    if !candidate.is_dir() { return Err("That folder does not exist or cannot be accessed.".into()); }
    let canonical = candidate.canonicalize().map_err(|e| format!("Resolve folder: {e}"))?;
    let (config, backups) = dirs(&app)?;
    let mut roots = read_roots(&config);
    let normalized = canonical.to_string_lossy().to_string();
    if !roots.iter().any(|r| r.eq_ignore_ascii_case(&normalized)) { roots.push(normalized); }
    save_roots(&config, &roots)?;
    write_config(&config, &backups, &roots)?;
    Ok(roots)
}

#[tauri::command]
pub fn ludusavi_scan_preview(app: AppHandle) -> Result<String, String> {
    let (config, backups) = dirs(&app)?;
    let roots = read_roots(&config);
    if roots.is_empty() {
        return Err("Add your game installation folder first (for example D:\\Games). The folder should contain individual game folders.".into());
    }
    write_config(&config, &backups, &roots)?;
    run_cli(&app, &["backup", "--preview", "--api", "--no-cloud-sync"])
}

#[tauri::command]
pub fn ludusavi_update_manifest(app: AppHandle) -> Result<String, String> {
    let (config, backups) = dirs(&app)?;
    write_config(&config, &backups, &read_roots(&config))?;
    run_cli(&app, &["manifest", "update"])
}

#[tauri::command]
pub fn ludusavi_backup_game(app: AppHandle, title: String) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() { return Err("Enter the exact game title shown by Ludusavi.".into()); }
    if title.len() > 200 { return Err("Game title is too long.".into()); }
    let (config, backups) = dirs(&app)?;
    write_config(&config, &backups, &read_roots(&config))?;
    run_cli(&app, &["backup", "--api", "--force", "--no-cloud-sync", title])
}
