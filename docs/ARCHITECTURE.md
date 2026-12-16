# GameVault Architecture

**Status reviewed:** 2026-12-16  
**Scope:** Current feature branch implementation, not a claim of production readiness.

## Product boundary

GameVault is a Windows-first, offline-oriented desktop application for discovering installed games and managing game-save backups. The current source is a Tauri 2 desktop shell with a React/TypeScript/Vite frontend, Rust native commands, and SQLite metadata storage.

## Runtime architecture

```text
React + TypeScript frontend
        |
        | Tauri invoke / events
        v
Rust application layer
  |-- game_detection.rs: heuristic Windows installation scan
  |-- ludusavi.rs: bundled Ludusavi CLI, manifest, preview, backup, history, SHA-256
  |-- downloads.rs: direct HTTP(S) downloads and browser download bookkeeping
  |-- store.rs: isolated child WebView and browser controls
  |
  +--> SQLite (application metadata and backup history)
  +--> App data/ludusavi (Ludusavi config and roots)
  +--> App data/Backups (Ludusavi archive payloads)
  +--> Downloads/GameVault (downloaded files)
```

## Persistence

- SQLite is initialized in the Tauri application data directory as `gamevault.sqlite3`.
- Tables include games, save locations, backup destinations, backups, backup file metadata, restore history, activity logs, application settings, and schema migration markers.
- Ludusavi config and game-root settings are stored under the application data directory.
- Ludusavi backup archives are stored in the GameVault application data backup directory.
- The direct download manager currently keeps task state in memory; download history does not survive an application restart.
- The current schema initialization is idempotent but is not yet a complete migration framework.

## Backup lifecycle

1. User adds one or more game installation roots; the backend canonicalizes and persists the directories.
2. GameVault writes a Ludusavi configuration with the official manifest URL and local backup path.
3. User requests a read-only Ludusavi preview and selects a game title.
4. GameVault records a pending history row, snapshots archive metadata, and invokes Ludusavi using argument-separated process execution (no shell).
5. A newly written archive is identified, hashed with SHA-256, and recorded in SQLite.
6. History verification re-hashes the archive and checks that its canonical path remains inside the backup root.

Archive discovery now uses iterative directory traversal, skips symlink entries, and tracks canonical directories to avoid cycles. Restore and conflict resolution are not yet implemented.

## Browser isolation

The Browser workspace creates a Tauri child WebView inside the main native window. The child WebView has HTTP/HTTPS navigation filtering and denies new-window creation. The main window's capability file is scoped to the main window; the child WebView is not given the application's default capability. Browser-origin downloads are directed into the GameVault download directory and represented in the in-memory download manager.

Tauri's multi-WebView API currently requires the `unstable` Cargo feature in this implementation. Windows WebView2 and Linux WebKitGTK behavior still require independent build and runtime validation.

## Platform strategy

- **Windows 10/11 x64:** primary target. Ludusavi is currently bundled as a Windows executable by the Windows Actions workflow. The heuristic scanner searches selected common Windows install locations and Steam library folders.
- **Linux:** not yet a supported game-discovery target. The current scanner explicitly reports that automatic discovery is Windows-only. Browser WebKitGTK compatibility is not established by source presence alone.
- **Steam Proton:** future work; no verified Proton save discovery is claimed.

## Security and reliability boundaries

- Original game files should be read only during discovery and backup.
- Backup archives must be staged and verified before being reported as completed; interruption recovery still needs further work.
- Ludusavi operations are serialized because they share one config file and backup directory. Archive paths are canonicalized and checked against the backup root before history reconciliation or hashing.
- Restore must preview conflicts and require explicit confirmation before replacing existing files.
- Removable storage must never silently fall back to another destination.
- Remote browser content must remain isolated from privileged GameVault commands.
- Downloads need bounded size/time, cancellation, durable task history, and redirect/network policy before production use.
- CI verifies the pinned SHA-256 of the Ludusavi v0.31.0 archive before extraction. The checksum pin must be refreshed and independently checked whenever the bundled version changes.
- See [Security Review](SECURITY_REVIEW.md), [Project Status](PROJECT_STATUS.md), and [Next Session](NEXT_SESSION.md).

## Current release classification

**Functional prototype, not production-ready.** The Ludusavi and embedded-browser work exists on open feature branches and requires successful CI plus real Windows runtime QA. Restore, USB destinations, robust download lifecycle, and Linux/Proton support remain incomplete.
