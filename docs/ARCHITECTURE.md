# GameVault Architecture

## Current status
This is the initial Tauri 2 + React + TypeScript + Rust foundation. Game detection, save discovery, backup, restore, hashing, and removable-drive workflows are not implemented in this checkpoint.

## Technology
- Desktop shell: Tauri 2
- UI: React + TypeScript + Vite
- Native backend: Rust
- Metadata persistence: SQLite via rusqlite

## Boundaries

```text
React UI --Tauri invoke--> Rust application layer
                              |-- dashboard queries
                              |-- planned game detection
                              |-- planned save discovery / manifest
                              |-- planned backup and restore
                              |-- planned storage destinations
                              |-- activity logging
                              v
                     SQLite metadata + filesystem backup payloads
```

## Initial database entities
- `games`: identity and installation metadata.
- `save_locations`: custom or discovered save paths and confidence.
- `backup_destinations`: local or removable destination metadata.
- `backups`: backup operation/version metadata and status.
- `backup_files`: relative paths, sizes, and integrity hashes.
- `restore_history`: restore operation history.
- `activity_logs`: user-visible activity.
- `application_settings`: persisted preferences.
- `schema_migrations`: schema version.

SQLite stores metadata only. Backup payloads will live in user-selected filesystem destinations. The database currently initializes an idempotent schema; a dedicated migration runner should be added before schema evolution becomes complex.

## Safety principles
1. Backups never modify original save files.
2. Restore detects existing destination files and requires explicit confirmation before replacement.
3. Backup writes use staging and only become complete after verification.
4. Validate paths and define symbolic-link behavior explicitly.
5. Missing removable media never causes silent redirection.
6. Logs must not contain secrets or unrelated file contents.

## Planned Rust module boundaries
`game_detection`, `save_discovery`, `manifest`, `backup`, `restore`, `storage`, `integrity`, `database`, and `logging`. Keep long-running filesystem work off the UI thread and report progress through Tauri events or task commands.

## Offline-first
Game detection, cached manifest lookup, backup, verification, and restore must work without network access. Manifest refresh is optional and must never block local workflows. Ludusavi integration and license review remain open tasks.
