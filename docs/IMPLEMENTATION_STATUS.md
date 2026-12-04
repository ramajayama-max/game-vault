# Implementation Status

## Checkpoint: Ludusavi integration for offline Windows games

### Implemented in source
- Tauri 2 + React + TypeScript + Vite desktop scaffold.
- Rust backend with SQLite initialization and dashboard/activity commands.
- Initial Windows heuristic game-candidate scanner and My Games scan interface.\n- Ludusavi CLI v0.31.0 is bundled by Windows CI from the official upstream release.\n- GameVault creates an isolated Ludusavi config, supports adding generic Windows game roots, updating the official manifest, previewing save discovery, and explicitly backing up a selected title locally.\n- Phase 1 target is offline/standalone games including FitGirl and DODI repacks; launcher-aware Steam/Epic/GOG installation detection is deferred.
- GitHub Actions Windows x64 workflow triggered by pushes to main, pull requests, and manual dispatch.
- Frontend production compilation, Rust formatting, Rust unit tests, and Windows-target cargo check in CI.
- NSIS installer packaging and 30-day workflow artifact upload.

### Important validation boundary
The workflow has been committed but has not yet completed a Windows runner execution in this checkpoint. Do not consider the installer available until the Actions run is green and the installer artifact exists. CI compilation and automated tests are not a substitute for interactive testing on a real Windows 10/11 machine.

### Still not implemented
- Ludusavi manifest integration and robust save discovery.
- Backup creation, versioning, and retention.
- Restore and conflict handling.
- SHA-256 verification.
- USB destination detection.
- Full interactive Windows QA and signed release distribution.

### Next steps
1. Inspect the first Windows Actions run and fix any frontend, Rust, or packaging failures.
2. Download and smoke-test the resulting NSIS installer.
3. Have the user perform real Windows installation and scan testing.
4. Implement manifest-based save discovery, followed by backup and restore workflows.
