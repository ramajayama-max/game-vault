# GameVault

GameVault is an offline-first desktop application for managing PC game saves and backups.

**Primary target:** Windows 10/11. Development may be performed on Linux, but Windows compatibility must be verified on Windows or CI before release.

## Current status

This repository contains the initial Tauri 2 + React + TypeScript + Rust foundation. It includes a dashboard shell, SQLite metadata schema, and activity/summary queries. Game detection, save discovery, backup, restore, integrity verification, and USB workflows are planned and are not yet implemented.

## Technology

- Tauri 2
- React + TypeScript + Vite
- Rust
- SQLite via rusqlite

## Development

Requirements: Node.js LTS, Rust toolchain, and the platform prerequisites listed in the official Tauri documentation.

```bash
npm install
npm run tauri dev
```

Frontend preview: `npm run dev`

Checks: `npm run typecheck` and `npm run build`. Rust checks: `cd src-tauri && cargo fmt --check && cargo test && cargo check`.

Build a desktop bundle on a supported host: `npm run tauri build`.

## Data safety

Core local workflows are designed to work offline. GameVault must never silently overwrite game saves or delete backups. The current foundation creates an application-local SQLite database; it does not yet scan games or manipulate save files.

See [Architecture](docs/ARCHITECTURE.md), [Roadmap](docs/DEVELOPMENT_ROADMAP.md), [Testing](docs/TESTING.md), and [Implementation Status](docs/IMPLEMENTATION_STATUS.md).
