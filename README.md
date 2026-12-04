# GameVault

GameVault is an offline-first desktop application for managing PC game saves and backups.

**Primary target:** Windows 10/11 x64. Development may be performed on Linux, but Windows compatibility is checked by the Windows GitHub Actions workflow.

## Current status

The Browser workspace renders websites inside the main GameVault window using a Tauri child WebView. Windows uses WebView2 and Linux uses WebKitGTK. The child view is positioned over the Browser content area and resized with the main layout; it is hidden when users leave the Browser section. Downloads initiated inside the Store WebView are routed into `Downloads/GameVault` and appear in the GameVault Downloads screen. Direct HTTP/HTTPS URLs can also be submitted to the download manager for byte-level progress tracking. The embedded-browser download callback reports requested/completed state; detailed live progress for browser-origin downloads is not exposed by Tauri's current callback.

This repository integrates the official Ludusavi Windows CLI and manifest for offline/standalone game installations, including repacks such as FitGirl and DODI. Users can add game installation roots, preview save discovery, and create local backups.

GameVault now records each completed backup in SQLite with its game, version order, timestamp, archive path, size, and SHA-256 digest. The Backup History screen can re-check archive integrity. Ludusavi retention is configured for 10 full backups and 5 differential backups per full backup; GameVault marks history records as pruned when Ludusavi removes an old archive. Restore/conflict handling, richer save-location cards, USB destinations, and full Windows runtime QA remain in progress.

## Windows build

Every push to `main`, pull request targeting `main`, or manual workflow dispatch runs the Windows x64 workflow. It performs frontend compilation, Rust tests and checks, then packages an NSIS `.exe` installer.

To download a successful build:
1. Open the repository's **Actions** tab.
2. Open the latest successful **Windows build** run.
3. Download the `GameVault-Windows-x64-...` artifact.
4. Extract the ZIP and run the installer on Windows 10/11 x64.

Artifacts are retained for 30 days. This workflow creates a CI artifact, not a permanent GitHub Release.

## Technology

- Tauri 2
- React + TypeScript + Vite
- Rust
- SQLite via rusqlite
- SHA-256 via sha2

## Development

Requirements: Node.js 22, Rust stable, and the Windows platform prerequisites listed in the official Tauri documentation.

```bash
npm install
npm run tauri dev
```

Checks:

```bash
npm run build
cd src-tauri
cargo fmt --all
cargo test
cargo check
```

Build a desktop bundle on a supported host:

```bash
npm run tauri -- build
```

## Data safety

Core local workflows are designed to work offline. GameVault must never silently overwrite game saves or delete backups. The current scanner is read-only with respect to game installation files; it stores candidate metadata in the application-local SQLite database. Detection results are heuristic and should be reviewed.

See [Architecture](docs/ARCHITECTURE.md), [Roadmap](docs/DEVELOPMENT_ROADMAP.md), [Testing](docs/TESTING.md), and [Implementation Status](docs/IMPLEMENTATION_STATUS.md).
