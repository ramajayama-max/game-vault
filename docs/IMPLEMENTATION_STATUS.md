# Implementation Status

## Checkpoint: Windows game-detection foundation

### Implemented in source
- Tauri 2 + React + TypeScript + Vite desktop scaffold.
- Rust backend with SQLite initialization and dashboard/activity commands.
- Initial tables for games, save locations, destinations, backups, backup files, restore history, activity, settings, and schema version.
- Windows-only automatic scan roots for common Program Files, user game folders, Steam, Epic Games, XboxGames, and GOG Galaxy locations.
- Steam library folder discovery from `libraryfolders.vdf` (legacy numeric and current path entries).
- Bounded-depth, read-only executable scanning with basic installer/uninstaller exclusions.
- Candidate confidence label based on the presence of common game-data directories.
- Detected candidates are persisted in the local games table and a scan activity entry is recorded.
- Temporary-directory unit tests for candidate detection and uninstaller exclusion.
- Architecture, roadmap, and testing documentation.

### Detection limitations
- This is a heuristic candidate detector, not a definitive game catalogue.
- It currently scans only known Windows locations and a bounded directory depth; it does not scan every drive.
- A folder with a plausible executable may be a tool or launcher rather than a game. Users should review candidates before later backup features are enabled.
- It currently records the first eligible executable found in a candidate folder.
- Linux and Steam Proton discovery remain Phase 2.

### Not implemented
- Frontend game-library scan controls and candidate review UI.
- Ludusavi manifest integration and save discovery.
- Backup creation, versioning, and retention.
- Restore and conflict handling.
- SHA-256 verification.
- USB destination detection.
- Windows runtime verification.

### Validation
The source changes have been committed to GitHub. No local dependency installation, Rust compiler, automated test, Windows runtime, or installer build has been executed in this chat environment. The tests are added but have not yet been run. This checkpoint is not a verified Windows release.

### Next steps
1. Add a game-library scan and candidate review UI.
2. Set up GitHub Actions to compile and test the Windows target.
3. Implement manifest-based save discovery.
4. Implement safe backup, restore, integrity, and destination workflows.
