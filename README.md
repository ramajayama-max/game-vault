# GameVault

GameVault is an offline-first desktop application for managing PC game saves and backups.

**Primary target:** Windows 10/11 x64. Development may be performed on Linux, but Windows compatibility is checked by the Windows GitHub Actions workflow.

## Current status

This repository contains a Tauri 2 + React + TypeScript + Rust foundation, a SQLite metadata schema, a dashboard, and an initial heuristic Windows game-candidate scanner. The scanner checks selected common installation folders and Steam library paths; it is not yet a complete game catalogue.

Save discovery, Ludusavi manifest integration, backup creation/versioning, restore/conflict handling, SHA-256 verification, and USB destination workflows are still planned and are not yet implemented.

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
