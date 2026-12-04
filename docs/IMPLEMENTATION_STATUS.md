# Implementation Status

## Checkpoint: Ludusavi integration for offline Windows games

### Implemented in source
- Tauri 2 + React + TypeScript + Vite desktop scaffold.
- Rust backend with SQLite initialization and dashboard/activity commands.
- Initial Windows heuristic game-candidate scanner and My Games scan interface.
- Ludusavi CLI and manifest integration for offline/standalone game folders.
- Ludusavi retention configured for up to 10 full backups and 5 differential backups per full backup.
- Each GameVault backup operation creates a SQLite history row, tracks its archive path/size/time, and stores a SHA-256 digest.
- Native Backup History screen lists versions and exposes an on-demand SHA-256 recheck.
- History reconciles entries whose archive was removed by Ludusavi retention, marking them as pruned rather than silently presenting a missing archive as available.
- Ludusavi CLI v0.31.0 is bundled by Windows CI from the official upstream release.
- GameVault creates an isolated Ludusavi config, supports adding generic Windows game roots, updating the official manifest, previewing save discovery, and explicitly backing up a selected title locally.
- Phase 1 target is offline/standalone games including FitGirl and DODI repacks; launcher-aware Steam/Epic/GOG installation detection is deferred.
- GitHub Actions Windows x64 workflow triggered by pushes to main, pull requests, and manual dispatch.
- Frontend production compilation, Rust formatting, Rust unit tests, and Windows-target cargo check in CI.
- NSIS installer packaging and 30-day workflow artifact upload.

### Important validation boundary
The workflow has been committed but has not yet completed a Windows runner execution in this checkpoint. Do not consider the installer available until the Actions run is green and the installer artifact exists. CI compilation and automated tests are not a substitute for interactive testing on a real Windows 10/11 machine.

### Store and download integration checkpoint

Implemented on the feature branch: the Browser section opens a dedicated Tauri WebView window at its configured homepage (default: `https://store.steampowered.com`). The main app provides an address bar, accepts ordinary domains by adding HTTPS when no scheme is supplied, and exposes back, forward, reload, and homepage controls. The homepage preference is saved in local storage and is opened automatically whenever the user enters the Browser section. Quick links are available for Steam, Epic Games, and GOG. The browser uses WebView2 on Windows and WebKitGTK on Linux. The remote browser window has no `default` capability, so it does not inherit the main app's privileged Tauri commands. The WebView download callback directs browser downloads to the GameVault Downloads folder and records requested/completed/failed status. Direct HTTP/HTTPS downloads use a Rust streaming worker and report byte progress in the Downloads screen.

Limitations: the Store is currently a separate GameVault-owned window rather than a child view inside the main React layout. Tauri's download callback reports request and completion events, not per-chunk progress, so browser-origin download progress is not yet available. Downloads requiring a login/session are supported when initiated in the Store WebView; direct-URL downloads do not inherit browser cookies. Download history is currently in memory and resets when the app restarts.

## Still not implemented
- Restore and conflict handling.
- Safe staged backup operations with interruption recovery and progress/cancellation.
- Detailed native save-location cards parsed from Ludusavi preview output.
- USB destination detection.
- Full interactive Windows QA and signed release distribution.

### Next steps
1. Inspect the first Windows Actions run and fix any frontend, Rust, or packaging failures.
2. Download and smoke-test the resulting NSIS installer.
3. Have the user perform real Windows installation and scan testing.
4. Complete restore/conflict handling and safe staged backup operations.
