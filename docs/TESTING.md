# Testing Guide

## Frontend
From the repository root:

```bash
npm install
npm run typecheck
npm run build
```

## Rust

```bash
cd src-tauri
cargo fmt --check
cargo test
cargo check
```

## Tauri development and packaging

```bash
cd ..
npm run tauri dev
npm run tauri build
```

Tauri packaging requires platform-specific host prerequisites. Consult the official Tauri prerequisites for the current OS before installing system packages.

## Safety test policy
Future backup and restore tests must use temporary directories and generated dummy save files. Never use actual user saves as fixtures. Restore tests must verify conflict detection and must not overwrite pre-existing fixtures without an explicit test path.

Record commands, host OS, toolchain versions, results, and skipped platform checks in `docs/IMPLEMENTATION_STATUS.md`. Never report a Windows test as passed unless it actually ran on Windows.
