# Implementation Status

## Checkpoint: Initial desktop foundation

### Implemented in this source checkpoint
- Tauri 2 + React + TypeScript + Vite scaffold.
- Rust backend with SQLite initialization.
- Initial tables for games, save locations, destinations, backups, backup files, restore history, activity, settings, and schema version.
- Tauri commands for dashboard summary and recent activity.
- Responsive dashboard shell and navigation placeholders.
- Architecture, roadmap, and testing documentation.

### Not implemented
- Game detection.
- Ludusavi manifest integration.
- Save discovery.
- Backup creation and versioning.
- Restore and conflict handling.
- SHA-256 verification.
- USB destination detection.
- Windows runtime verification.

### Validation
Source has been committed to GitHub. No local dependency installation, compiler, automated test, or runtime build has been executed in this chat environment. This checkpoint is not a completed or tested Windows application.

### Next steps
1. Install dependencies on a development machine.
2. Run frontend typecheck and production build.
3. Run Rust formatting, check, and tests.
4. Fix any build issues.
5. Implement game detection with safe temporary-directory tests.
6. Implement manifest-based save discovery, backup, restore, storage, and full UI integration.
