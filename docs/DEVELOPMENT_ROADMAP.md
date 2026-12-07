# GameVault Development Roadmap

## Phase 1 — Windows offline and standalone games

### Foundation
- [x] Tauri 2 + React + TypeScript + Rust scaffold
- [x] SQLite initialization and initial schema
- [x] Dashboard reads summary and recent activity
- [x] Architecture and testing documentation
- [ ] Dedicated migration runner
- [ ] Installer icons and packaging polish

### Game detection
- [ ] Scan user-selected directories
- [ ] Detect likely game executables and installation roots
- [ ] Extract available executable metadata
- [ ] Avoid duplicate and false-positive game records
- [ ] Manual add, edit, exclude, and rescan

### Save discovery
- [ ] Review Ludusavi manifest format and license
- [ ] Resolve Windows environment variables and manifest patterns
- [ ] Support multiple locations and custom paths
- [ ] Distinguish manifest matches from heuristic suggestions
- [ ] Cache manifest for offline use

### Backup engine
- [ ] Safe staged backup operations
- [ ] Preserve source-relative paths
- [x] Versioned backups through Ludusavi retention (10 full, 5 differential)
- [x] Native SQLite backup history with archive path, timestamp, size, and file count
- [x] SHA-256 digest storage and on-demand archive verification
- [ ] Handle permission errors, changing files, and interruption
- [ ] Progress and cancellation

### Restore and storage
- [ ] Integrity verification
- [ ] Conflict preview and explicit overwrite confirmation
- [ ] Safe restore staging and rollback strategy
- [ ] Local destinations
- [ ] Removable USB destination detection
- [ ] Missing-drive handling and capacity reporting

### Store and downloads
- [x] Embedded child WebView inside the main GameVault window using the platform Tauri engine (WebView2 on Windows, WebKitGTK on Linux)
- [x] Configurable Store homepage and quick links for Steam, Epic, and GOG
- [x] Browser address bar with HTTP/HTTPS navigation and automatic HTTPS for bare domains
- [x] Browser back, forward, reload, and homepage controls
- [x] Automatically open the configured homepage when entering the Browser section
- [x] Isolated remote child WebView without GameVault's privileged application commands
- [x] Route browser-origin downloads into the GameVault Downloads folder and record completion
- [x] Direct HTTP/HTTPS download manager with byte progress and status
- [x] Inline child-WebView embedded inside the main React layout with layout-aware positioning and resize handling
- [ ] Browser-origin download byte progress, pause/resume, and cancellation
- [ ] Persistent download history across app restarts

### Desktop integration
- [ ] Functional game library and details
- [x] Native backup history screen and per-version integrity status
- [ ] Restore manager
- [ ] Storage manager
- [ ] Searchable activity logs
- [ ] Settings and first-run experience

## Phase 2 — Official launchers
Steam, GOG, Epic Games, and other launchers.

## Future

### General-purpose BitTorrent downloads
- [ ] Support opening and downloading from `.torrent` files and magnet links in the Download Manager
- [ ] Evaluate and select a maintained BitTorrent engine with a suitable Rust integration
- [ ] Display torrent progress, download/upload speeds, ETA, peers, and seeders
- [ ] Support pause, resume, remove, and destination selection
- [ ] Add configurable bandwidth limits and seeding controls
- [ ] Integrate torrent tasks, status, and history alongside regular HTTP/HTTPS downloads
- [ ] Keep the feature protocol-focused and user-directed; users are responsible for ensuring they have the rights to download and share the content

Linux and Steam Proton, cloud storage, synchronization, and gaming profiles.

## Release gate
Do not call Phase 1 complete until core local backup and restore workflows pass safe dummy-fixture tests and Windows compatibility is verified on Windows or CI. A Linux-only build is not proof of Windows runtime compatibility.
