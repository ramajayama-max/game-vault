use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGame {
    pub title: String,
    pub install_path: String,
    pub executable_path: String,
    pub detection_source: String,
    pub confidence: String,
}

fn is_excluded_executable(name: &str) -> bool {
    let value = name.to_ascii_lowercase();
    ["unins", "uninstall", "setup", "installer", "crash", "report",
     "redist", "vc_redist", "dxsetup", "eac", "battleye", "launcher"]
        .iter().any(|part| value.contains(part))
}

fn has_game_data(directory: &Path) -> bool {
    let Ok(entries) = fs::read_dir(directory) else { return false };
    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        entry.path().is_dir() && (
            name == "data" || name == "content" || name == "paks" ||
            name == "assets" || name == "engine" || name == "binaries"
        )
    })
}

fn inspect_directory(directory: &Path, source: &str) -> Option<DetectedGame> {
    let entries = fs::read_dir(directory).ok()?;
    let mut executables = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")) {
            let name = path.file_name()?.to_string_lossy().to_string();
            if !is_excluded_executable(&name) { executables.push(path); }
        }
    }
    executables.sort();
    let executable = executables.into_iter().next()?;
    let confidence = if has_game_data(directory) { "high" } else { "medium" };
    Some(DetectedGame {
        title: directory.file_name()?.to_string_lossy().to_string(),
        install_path: directory.to_string_lossy().to_string(),
        executable_path: executable.to_string_lossy().to_string(),
        detection_source: source.to_string(),
        confidence: confidence.to_string(),
    })
}

pub fn scan_root(root: &Path, source: &str, max_depth: usize) -> Vec<DetectedGame> {
    let mut found = Vec::new();
    let mut visited = HashSet::new();
    let mut pending = vec![(root.to_path_buf(), 0usize)];
    while let Some((directory, depth)) = pending.pop() {
        let canonical = directory.canonicalize().unwrap_or_else(|_| directory.clone());
        if !visited.insert(canonical) { continue; }
        if let Some(game) = inspect_directory(&directory, source) {
            found.push(game);
            continue;
        }
        if depth >= max_depth { continue; }
        let Ok(entries) = fs::read_dir(&directory) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() { continue; }
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name.starts_with('.') || name == "windows" || name == "system volume information" ||
               name == "$recycle.bin" || name == "programdata" {
                continue;
            }
            pending.push((path, depth + 1));
        }
    }
    found.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    found
}

#[cfg(windows)]
pub fn discover_scan_roots() -> Vec<(PathBuf, String)> {
    let mut roots: Vec<(PathBuf, String)> = Vec::new();
    let mut add = |path: PathBuf, source: &str| {
        if path.is_dir() && !roots.iter().any(|(existing, _)| existing == &path) {
            roots.push((path, source.to_string()));
        }
    };
    if let Some(value) = std::env::var_os("ProgramFiles") {
        let base = PathBuf::from(value);
        add(base.join("Games"), "Program Files");
        add(base.join("Steam").join("steamapps").join("common"), "Steam");
        add(base.join("Epic Games"), "Epic Games");
        add(base.join("XboxGames"), "Xbox");
    }
    if let Some(value) = std::env::var_os("ProgramFiles(x86)") {
        let base = PathBuf::from(value);
        add(base.join("Steam").join("steamapps").join("common"), "Steam");
        add(base.join("GOG Galaxy").join("Games"), "GOG Galaxy");
    }
    if let Some(value) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(value);
        add(base.join("Programs"), "User programs");
        add(base.join("EpicGamesLauncher").join("Games"), "Epic Games");
    }
    if let Some(value) = std::env::var_os("USERPROFILE") {
        let base = PathBuf::from(value);
        add(base.join("Games"), "User Games");
        add(base.join("Desktop"), "Desktop");
    }

    let vdf_candidates = [
        std::env::var_os("ProgramFiles").map(PathBuf::from).map(|p| p.join("Steam").join("steamapps").join("libraryfolders.vdf")),
        std::env::var_os("ProgramFiles(x86)").map(PathBuf::from).map(|p| p.join("Steam").join("steamapps").join("libraryfolders.vdf")),
    ];
    for vdf in vdf_candidates.into_iter().flatten() {
        let Ok(contents) = fs::read_to_string(vdf) else { continue };
        for line in contents.lines() {
            // Supports both legacy numeric library entries and current "path" entries.
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() >= 4 && (parts[1].chars().all(|c| c.is_ascii_digit()) || parts[1] == "path") {
                let raw = parts[3].replace("\\\\", "\\");
                add(PathBuf::from(raw).join("steamapps").join("common"), "Steam library");
            }
        }
    }
    roots
}

#[cfg(not(windows))]
pub fn discover_scan_roots() -> Vec<(PathBuf, String)> { Vec::new() }

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn finds_game_executable_and_marks_supporting_data() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("gamevault-scan-{unique}"));
        let game = root.join("Sample Game");
        fs::create_dir_all(game.join("Data")).unwrap();
        fs::write(game.join("SampleGame.exe"), b"test").unwrap();
        let results = scan_root(&root, "test", 2);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Sample Game");
        assert_eq!(results[0].confidence, "high");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ignores_uninstallers() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("gamevault-scan-{unique}"));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("unins000.exe"), b"test").unwrap();
        assert!(scan_root(&root, "test", 1).is_empty());
        fs::remove_dir_all(root).unwrap();
    }
}
