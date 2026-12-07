mod game_detection;
mod ludusavi;
mod store;
mod downloads;

use rusqlite::{params, Connection};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Manager, State};

pub(crate) struct AppState { pub(crate) db: Mutex<Connection> }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DashboardSummary { games_count: i64, backups_count: i64, storage_bytes: i64, recent_activity_count: i64 }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ActivityEntry { id: i64, event_type: String, message: String, created_at: String, status: String }

fn initialize_database(path: &std::path::Path) -> Result<Connection, String> {
    let connection = Connection::open(path).map_err(|e| format!("Open database: {e}"))?;
    connection.pragma_update(None, "foreign_keys", "ON").map_err(|e| format!("Enable foreign keys: {e}"))?;
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')));
         CREATE TABLE IF NOT EXISTS games (id TEXT PRIMARY KEY, title TEXT NOT NULL, install_path TEXT, executable_path TEXT, detection_source TEXT NOT NULL DEFAULT 'manual', created_at TEXT NOT NULL DEFAULT (datetime('now')), updated_at TEXT NOT NULL DEFAULT (datetime('now')));
         CREATE TABLE IF NOT EXISTS save_locations (id TEXT PRIMARY KEY, game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE, path TEXT NOT NULL, source TEXT NOT NULL DEFAULT 'custom', confidence TEXT NOT NULL DEFAULT 'unverified', created_at TEXT NOT NULL DEFAULT (datetime('now')));
         CREATE TABLE IF NOT EXISTS backup_destinations (id TEXT PRIMARY KEY, name TEXT NOT NULL, path TEXT NOT NULL, destination_type TEXT NOT NULL, is_available INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL DEFAULT (datetime('now')));
         CREATE TABLE IF NOT EXISTS backups (id TEXT PRIMARY KEY, game_id TEXT NOT NULL REFERENCES games(id), destination_id TEXT REFERENCES backup_destinations(id), created_at TEXT NOT NULL DEFAULT (datetime('now')), completed_at TEXT, size_bytes INTEGER NOT NULL DEFAULT 0, file_count INTEGER NOT NULL DEFAULT 0, status TEXT NOT NULL, integrity_status TEXT NOT NULL DEFAULT 'pending');
         CREATE TABLE IF NOT EXISTS backup_files (id INTEGER PRIMARY KEY AUTOINCREMENT, backup_id TEXT NOT NULL REFERENCES backups(id) ON DELETE CASCADE, relative_path TEXT NOT NULL, size_bytes INTEGER NOT NULL, sha256 TEXT);
         CREATE TABLE IF NOT EXISTS restore_history (id TEXT PRIMARY KEY, backup_id TEXT NOT NULL REFERENCES backups(id), started_at TEXT NOT NULL DEFAULT (datetime('now')), completed_at TEXT, status TEXT NOT NULL, details TEXT);
         CREATE TABLE IF NOT EXISTS activity_logs (id INTEGER PRIMARY KEY AUTOINCREMENT, event_type TEXT NOT NULL, message TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'info', created_at TEXT NOT NULL DEFAULT (datetime('now')));
         CREATE TABLE IF NOT EXISTS application_settings (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now')));
         CREATE INDEX IF NOT EXISTS idx_save_locations_game_id ON save_locations(game_id);
         CREATE INDEX IF NOT EXISTS idx_backups_game_id_created ON backups(game_id, created_at DESC);
         CREATE INDEX IF NOT EXISTS idx_backup_files_backup_id ON backup_files(backup_id);
         CREATE INDEX IF NOT EXISTS idx_activity_created ON activity_logs(created_at DESC);
         INSERT OR IGNORE INTO schema_migrations(version) VALUES (1);"
    ).map_err(|e| format!("Initialize database schema: {e}"))?;
    connection.execute("INSERT INTO activity_logs(event_type, message, status) VALUES (?1, ?2, ?3)", params!["application", "GameVault started", "success"]).map_err(|e| format!("Write startup activity: {e}"))?;
    Ok(connection)
}

#[tauri::command]
fn get_dashboard_summary(state: State<'_, AppState>) -> Result<DashboardSummary, String> {
    let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let games_count = db.query_row("SELECT COUNT(*) FROM games", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    let backups_count = db.query_row("SELECT COUNT(*) FROM backups WHERE status = 'completed'", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    let storage_bytes = db.query_row("SELECT COALESCE(SUM(size_bytes), 0) FROM backups WHERE status = 'completed'", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    let recent_activity_count = db.query_row("SELECT COUNT(*) FROM activity_logs", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    Ok(DashboardSummary { games_count, backups_count, storage_bytes, recent_activity_count })
}

#[tauri::command]
fn get_recent_activity(state: State<'_, AppState>) -> Result<Vec<ActivityEntry>, String> {
    let db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let mut statement = db.prepare("SELECT id, event_type, message, created_at, status FROM activity_logs ORDER BY id DESC LIMIT 12").map_err(|e| e.to_string())?;
    let rows = statement.query_map([], |row| Ok(ActivityEntry { id: row.get(0)?, event_type: row.get(1)?, message: row.get(2)?, created_at: row.get(3)?, status: row.get(4)? })).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_installed_games(state: State<'_, AppState>) -> Result<Vec<game_detection::DetectedGame>, String> {
    let roots = game_detection::discover_scan_roots();
    if roots.is_empty() {
        return Err("Automatic game discovery is currently available on Windows only. Linux support is planned for Phase 2.".to_string());
    }

    let mut detected = Vec::new();
    for (root, source) in roots {
        detected.extend(game_detection::scan_root(&root, &source, 2));
    }

    let mut db = state.db.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let tx = db.transaction().map_err(|e| format!("Start scan transaction: {e}"))?;
    for game in &detected {
        tx.execute(
            "INSERT INTO games(id, title, install_path, executable_path, detection_source)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET title=excluded.title, executable_path=excluded.executable_path,
             detection_source=excluded.detection_source, updated_at=datetime('now')",
            params![game.install_path, game.title, game.install_path, game.executable_path, game.detection_source],
        ).map_err(|e| format!("Save detected game: {e}"))?;
    }
    tx.execute("INSERT INTO activity_logs(event_type, message, status) VALUES ('game_scan', ?1, 'success')",
        params![format!("Game scan completed: {} candidate(s) found", detected.len())])
        .map_err(|e| format!("Record scan activity: {e}"))?;
    tx.commit().map_err(|e| format!("Commit scan results: {e}"))?;
    Ok(detected)
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;
            let connection = initialize_database(&app_data_dir.join("gamevault.sqlite3")).map_err(std::io::Error::other)?;
            app.manage(AppState { db: Mutex::new(connection) });
            Ok(())
        })
        .manage(downloads::DownloadManager::default())
        .invoke_handler(tauri::generate_handler![get_dashboard_summary, get_recent_activity, scan_installed_games, store::open_store_window, store::store_go_back, store::store_go_forward, store::store_reload, store::set_browser_bounds, store::hide_embedded_browser, downloads::start_download, downloads::list_downloads, ludusavi::ludusavi_status, ludusavi::ludusavi_add_root, ludusavi::ludusavi_scan_preview, ludusavi::ludusavi_update_manifest, ludusavi::ludusavi_backup_game, ludusavi::get_backup_history, ludusavi::verify_backup_integrity])
        .run(tauri::generate_context!())
        .expect("error while running GameVault");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn database_initializes_expected_tables() {
        let path = std::env::temp_dir().join(format!("gamevault-test-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let db = initialize_database(&path).expect("database should initialize");
        let count: i64 = db.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('games','save_locations','backups','activity_logs')", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 4);
        drop(db);
        let _ = std::fs::remove_file(path);
    }
}
