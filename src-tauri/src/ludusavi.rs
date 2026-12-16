use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State};

use crate::AppState;

const MANIFEST_URL: &str = "https://raw.githubusercontent.com/mtkennerly/ludusavi-manifest/master/data/manifest.yaml";

// Ludusavi shares one config file and backup directory across commands. Serialize
// every operation that reads or mutates those resources so concurrent UI calls
// cannot associate one game's archive with another game's history entry.
static LUDUSAVI_OPERATION_LOCK: Mutex<()> = Mutex::new(());

fn lock_ludusavi_operations() -> Result<MutexGuard<'static, ()>, String> {
    LUDUSAVI_OPERATION_LOCK
        .lock()
        .map_err(|_| "Ludusavi operation lock poisoned".to_string())
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LudusaviStatus {
    pub available: bool,
    pub version: String,
    pub config_dir: String,
    pub backup_dir: String,
    pub roots: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupHistoryEntry {
    pub id: String,
    pub game_title: String,
    pub created_at: String,
    pub completed_at: Option<String>,
    pub size_bytes: i64,
    pub file_count: i64,
    pub status: String,
    pub integrity_status: String,
    pub archive_path: Option<String>,
    pub sha256: Option<String>,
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
    let mut yaml = format!("manifest:\n  enable: true\n  url: \"{}\"\nroots:\n", MANIFEST_URL);
    for root in roots {
        yaml.push_str(&format!("  - path: {}\n    store: other\n", quote_yaml(root)));
    }
    yaml.push_str(&format!(
        "backup:\n  path: {}\n  format:\n    chosen: zip\n    compression:\n      zip:\n        compression: deflate\n  retention:\n    full: 10\n    differential: 5\nrestore:\n  path: {}\n",
        quote_yaml(&backups.to_string_lossy()),
        quote_yaml(&backups.to_string_lossy())
    ));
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

fn collect_archives(root: &Path, found: &mut Vec<PathBuf>) {
    // Ludusavi owns this directory, but it can still contain filesystem links.
    // Never recurse through symlinked directories: doing so can escape the
    // backup root or create cycles (for example, a link back to an ancestor).
    let Ok(root_canonical) = root.canonicalize() else {
        return;
    };
    let mut pending = vec![root.to_path_buf()];
    let mut visited = HashSet::new();

    while let Some(directory) = pending.pop() {
        let Ok(canonical) = directory.canonicalize() else {
            continue;
        };
        // Also reject Windows junctions or other reparse points that may not
        // be reported as ordinary symlinks by DirEntry::file_type().
        if !canonical.starts_with(&root_canonical) || !visited.insert(canonical) {
            continue;
        }

        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            // file_type() describes the directory entry itself and therefore
            // lets us reject symlinks without following their targets.
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                pending.push(path);
            } else if file_type.is_file()
                && path.extension().is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("zip") || ext.eq_ignore_ascii_case("7z")
                })
            {
                found.push(path);
            }
        }
    }
}

fn archive_snapshot(root: &Path) -> HashMap<PathBuf, (u64, Option<SystemTime>)> {
    let mut files = Vec::new();
    collect_archives(root, &mut files);
    files.into_iter().filter_map(|path| {
        let metadata = fs::metadata(&path).ok()?;
        Some((path, (metadata.len(), metadata.modified().ok())))
    }).collect()
}

fn find_new_archive(root: &Path, before: &HashMap<PathBuf, (u64, Option<SystemTime>)>) -> Result<PathBuf, String> {
    let mut files = Vec::new();
    collect_archives(root, &mut files);
    let mut changed: Vec<(SystemTime, PathBuf)> = files.into_iter().filter_map(|path| {
        let metadata = fs::metadata(&path).ok()?;
        let modified = metadata.modified().ok()?;
        let unchanged = before.get(&path).is_some_and(|(size, old_time)| {
            *size == metadata.len() && old_time.is_some_and(|old| old == modified)
        });
        if unchanged { return None; }
        Some((modified, path))
    }).collect();
    changed.sort_by_key(|(modified, _)| *modified);
    changed.pop().map(|(_, path)| path).ok_or_else(|| {
        "Ludusavi reported success, but GameVault could not find a newly written .zip or .7z backup archive. No completed history entry was recorded.".into()
    })
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|e| format!("Open backup archive for verification: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer).map_err(|e| format!("Read backup archive: {e}"))?;
        if count == 0 { break; }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn resolve_backup_archive(backup_root: &Path, relative: &str) -> Result<PathBuf, String> {
    let root = backup_root
        .canonicalize()
        .map_err(|e| format!("Resolve backup folder: {e}"))?;
    let archive = backup_root
        .join(relative)
        .canonicalize()
        .map_err(|e| format!("Backup archive is missing: {e}"))?;
    if !archive.starts_with(&root) {
        return Err("Backup archive path is outside the GameVault backup folder.".into());
    }
    if !archive.is_file() {
        return Err("Backup archive path does not reference a file.".into());
    }
    Ok(archive)
}

fn record_skipped(state: &State<'_, AppState>, id: &str, message: &str) {
    if let Ok(db) = state.db.lock() {
        let _ = db.execute("UPDATE backups SET status='skipped', integrity_status='not_applicable' WHERE id=?1", [id]);
        let _ = db.execute(
            "INSERT INTO activity_logs(event_type,message,status) VALUES ('backup_skipped',?1,'info')",
            [message],
        );
    }
}

fn record_failed(state: &State<'_, AppState>, id: &str, error: &str) {
    if let Ok(db) = state.db.lock() {
        let _ = db.execute("UPDATE backups SET status='failed', integrity_status='failed' WHERE id=?1", [id]);
        let _ = db.execute(
            "INSERT INTO activity_logs(event_type,message,status) VALUES ('backup_failed',?1,'error')",
            [format!("Backup failed: {error}")],
        );
    }
}

#[tauri::command]
pub fn ludusavi_status(app: AppHandle) -> Result<LudusaviStatus, String> {
    let _operation_guard = lock_ludusavi_operations()?;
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
    let _operation_guard = lock_ludusavi_operations()?;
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
    let _operation_guard = lock_ludusavi_operations()?;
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
    let _operation_guard = lock_ludusavi_operations()?;
    let (config, backups) = dirs(&app)?;
    write_config(&config, &backups, &read_roots(&config))?;
    run_cli(&app, &["manifest", "update"])
}

#[tauri::command]
pub fn ludusavi_backup_game(app: AppHandle, state: State<'_, AppState>, title: String) -> Result<String, String> {
    let _operation_guard = lock_ludusavi_operations()?;
    let title = title.trim();
    if title.is_empty() { return Err("Enter the exact game title shown by Ludusavi.".into()); }
    if title.len() > 200 { return Err("Game title is too long.".into()); }

    let (config, backup_root) = dirs(&app)?;
    let roots = read_roots(&config);
    if roots.is_empty() { return Err("Add at least one game installation folder before backing up.".into()); }
    write_config(&config, &backup_root, &roots)?;

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let backup_id = format!("gv-{}-{}", std::process::id(), now);
    let game_id = format!("ludusavi:{}", title.to_lowercase());

    {
        let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
        db.execute(
            "INSERT INTO games(id,title,install_path,detection_source) VALUES (?1,?2,NULL,'Ludusavi') ON CONFLICT(id) DO UPDATE SET title=excluded.title, updated_at=datetime('now')",
            rusqlite::params![game_id, title],
        ).map_err(|e| format!("Register game in GameVault: {e}"))?;
        db.execute(
            "INSERT INTO backups(id,game_id,size_bytes,file_count,status,integrity_status) VALUES (?1,?2,0,0,'pending','pending')",
            rusqlite::params![backup_id, game_id],
        ).map_err(|e| format!("Create backup history entry: {e}"))?;
        db.execute(
            "INSERT INTO activity_logs(event_type,message,status) VALUES ('backup_started',?1,'info')",
            [format!("Backup started: {title}")],
        ).map_err(|e| format!("Record backup start: {e}"))?;
    }

    let before = archive_snapshot(&backup_root);
    let started = SystemTime::now();
    let result = run_cli(&app, &["backup", "--api", "--force", "--no-cloud-sync", "--full-limit", "10", "--differential-limit", "5", title]);
    let cli_output = match result {
        Ok(output) => output,
        Err(error) => { record_failed(&state, &backup_id, &error); return Err(error); }
    };

    let archive = match find_new_archive(&backup_root, &before) {
        Ok(path) => path,
        Err(error) => {
            let message = format!("No new backup version was created for {title}. The save data may be unchanged or no supported save data was found. {error}");
            record_skipped(&state, &backup_id, &message);
            return Ok(format!("{message}\n\n{cli_output}"));
        }
    };
    let metadata = match fs::metadata(&archive) {
        Ok(value) => value,
        Err(error) => {
            let message = format!("Read completed archive metadata: {error}");
            record_failed(&state, &backup_id, &message);
            return Err(message);
        }
    };
    let digest = match sha256_file(&archive) {
        Ok(value) => value,
        Err(error) => {
            record_failed(&state, &backup_id, &error);
            return Err(error);
        }
    };
    let relative = archive.strip_prefix(&backup_root).unwrap_or(&archive).to_string_lossy().replace('\\', "/");
    let size = metadata.len() as i64;
    let file_name = archive.file_name().unwrap_or_default().to_string_lossy().to_string();

    {
        let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
        let tx = db.unchecked_transaction().map_err(|e| format!("Start backup completion transaction: {e}"))?;
        tx.execute(
            "UPDATE backups SET completed_at=datetime('now'),size_bytes=?1,file_count=1,status='completed',integrity_status='hashed' WHERE id=?2",
            rusqlite::params![size, backup_id],
        ).map_err(|e| format!("Complete backup history record: {e}"))?;
        tx.execute(
            "INSERT INTO backup_files(backup_id,relative_path,size_bytes,sha256) VALUES (?1,?2,?3,?4)",
            rusqlite::params![backup_id, relative, size, digest],
        ).map_err(|e| format!("Save backup file metadata: {e}"))?;
        tx.execute(
            "INSERT INTO activity_logs(event_type,message,status) VALUES ('backup_completed',?1,'success')",
            [format!("Backup completed: {title} ({})", file_name)],
        ).map_err(|e| format!("Record backup completion: {e}"))?;
        tx.commit().map_err(|e| format!("Commit backup history: {e}"))?;
    }

    let elapsed = started.elapsed().unwrap_or_default().as_secs();
    Ok(format!("Backup completed and SHA-256 verified. Archive: {relative}\nSize: {} bytes\nSHA-256: {digest}\nElapsed: {elapsed}s\n\n{cli_output}", size))
}

#[tauri::command]
pub fn get_backup_history(app: AppHandle, state: State<'_, AppState>) -> Result<Vec<BackupHistoryEntry>, String> {
    let _operation_guard = lock_ludusavi_operations()?;
    let (_, backup_root) = dirs(&app)?;
    let paths: Vec<(String, String)> = {
        let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
        let mut statement = db.prepare("SELECT b.id,bf.relative_path FROM backups b JOIN backup_files bf ON bf.backup_id=b.id WHERE b.status='completed'").map_err(|e| e.to_string())?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
    };
    {
        let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
        for (id, relative) in paths {
            if resolve_backup_archive(&backup_root, &relative).is_err() {
                db.execute("UPDATE backups SET status='pruned',integrity_status='missing' WHERE id=?1", [&id]).map_err(|e| e.to_string())?;
            }
        }
    }
    let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let mut statement = db.prepare(
        "SELECT b.id,g.title,b.created_at,b.completed_at,b.size_bytes,b.file_count,b.status,b.integrity_status,
         (SELECT bf.relative_path FROM backup_files bf WHERE bf.backup_id=b.id ORDER BY bf.id LIMIT 1),
         (SELECT bf.sha256 FROM backup_files bf WHERE bf.backup_id=b.id ORDER BY bf.id LIMIT 1)
         FROM backups b JOIN games g ON g.id=b.game_id ORDER BY b.created_at DESC LIMIT 500"
    ).map_err(|e| format!("Prepare backup history query: {e}"))?;
    let rows = statement.query_map([], |row| Ok(BackupHistoryEntry {
        id: row.get(0)?,
        game_title: row.get(1)?,
        created_at: row.get(2)?,
        completed_at: row.get(3)?,
        size_bytes: row.get(4)?,
        file_count: row.get(5)?,
        status: row.get(6)?,
        integrity_status: row.get(7)?,
        archive_path: row.get(8)?,
        sha256: row.get(9)?,
    })).map_err(|e| format!("Query backup history: {e}"))?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| format!("Read backup history: {e}"))
}

#[tauri::command]
pub fn verify_backup_integrity(app: AppHandle, state: State<'_, AppState>, backup_id: String) -> Result<bool, String> {
    let _operation_guard = lock_ludusavi_operations()?;
    let relative: String = {
        let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
        db.query_row(
            "SELECT relative_path FROM backup_files WHERE backup_id=?1 ORDER BY id LIMIT 1",
            [&backup_id],
            |row| row.get(0),
        ).map_err(|e| format!("Find backup archive: {e}"))?
    };
    let (_, backup_root) = dirs(&app)?;
    let archive = resolve_backup_archive(&backup_root, &relative)?;
    let expected: String = {
        let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
        db.query_row("SELECT sha256 FROM backup_files WHERE backup_id=?1 ORDER BY id LIMIT 1", [&backup_id], |row| row.get(0))
            .map_err(|e| format!("Read stored backup hash: {e}"))?
    };
    let actual = sha256_file(&archive)?;
    let valid = actual.eq_ignore_ascii_case(&expected);
    let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
    db.execute(
        "UPDATE backups SET integrity_status=?1 WHERE id=?2",
        rusqlite::params![if valid { "verified" } else { "failed" }, backup_id],
    ).map_err(|e| format!("Update integrity status: {e}"))?;
    db.execute(
        "INSERT INTO activity_logs(event_type,message,status) VALUES ('backup_verify',?1,?2)",
        rusqlite::params![format!("Backup integrity {}: {}", if valid { "verified" } else { "failed" }, relative), if valid { "success" } else { "error" }],
    ).map_err(|e| format!("Record integrity check: {e}"))?;
    Ok(valid)
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn backup_archive_resolution_rejects_parent_traversal() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("gamevault-backup-root-{unique}"));
        let outside = std::env::temp_dir().join(format!("gamevault-outside-{unique}.zip"));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("inside.zip"), b"inside").unwrap();
        fs::write(&outside, b"outside").unwrap();

        let outside_relative = format!("../gamevault-outside-{unique}.zip");
        assert!(resolve_backup_archive(&root, "inside.zip").is_ok());
        assert!(resolve_backup_archive(&root, &outside_relative).is_err());

        fs::remove_dir_all(root).unwrap();
        fs::remove_file(outside).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn archive_snapshot_does_not_follow_symlinked_directories() {
        use std::os::unix::fs::symlink;

        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("gamevault-archive-links-{unique}"));
        let outside = std::env::temp_dir().join(format!("gamevault-archive-outside-{unique}"));
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("external.zip"), b"outside").unwrap();
        symlink(&outside, root.join("linked-outside")).unwrap();
        symlink(&root, outside.join("cycle-to-root")).unwrap();

        let snapshot = archive_snapshot(&root);
        assert!(snapshot.is_empty(), "archive discovery must not follow directory symlinks");
        assert!(resolve_backup_archive(&root, "linked-outside/external.zip").is_err());

        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn sha256_file_matches_known_digest() {
        let path = std::env::temp_dir().join(format!("gamevault-sha256-{}.tmp", std::process::id()));
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(b"abc").unwrap();
        drop(file);
        assert_eq!(
            sha256_file(&path).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn archive_snapshot_detects_new_zip_archive() {
        let root = std::env::temp_dir().join(format!("gamevault-archive-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let before = archive_snapshot(&root);
        let archive = root.join("test-backup.zip");
        fs::write(&archive, b"backup").unwrap();
        assert_eq!(find_new_archive(&root, &before).unwrap(), archive);
        fs::remove_dir_all(root).unwrap();
    }
}
