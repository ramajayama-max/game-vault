# GameVault Security Review

**Assessment date:** 2026-12-16  
**Scope:** Source review of the embedded-browser feature branch and the mission-hardening change. This is not a penetration test.

## Positive controls observed

- Main-window Tauri capability file grants only `core:default`; the remote child WebView is created separately and is not assigned that capability.
- Browser navigation is limited to HTTP/HTTPS and new-window creation is denied.
- Ludusavi is launched with `std::process::Command` arguments, not through a shell, reducing shell-injection risk from game titles.
- User-added game roots are canonicalized before persistence.
- Backup integrity verification canonicalizes the archive path and checks that it remains under the canonical backup root.
- SQLite statements use parameter binding for user-supplied values.
- Archive discovery skips symlinks, avoids recursive directory cycles, and enforces canonical containment under the backup root (including junction/reparse-point targets).
- Backup-history reconciliation and integrity verification both resolve canonical archive paths and reject paths outside the backup root.
- Ludusavi configuration, backup, history, and integrity operations are serialized behind a process-wide mutex to prevent application-side concurrent backup/config races.
- Windows CI now checks the pinned SHA-256 of the Ludusavi v0.31.0 release archive before extraction; the pin is sourced from the ScoopInstaller/Extras package manifest.

## Findings / remaining work

| Severity | Finding | Required follow-up |
|---|---|---|
| Medium | Ludusavi v0.31.0 archive integrity is now checked against a pinned SHA-256 sourced from ScoopInstaller/Extras; the archive itself is not independently signed. | Verify checksum provenance against upstream release/package metadata whenever the pinned version changes. |
| Medium | Direct HTTP(S) downloads have no explicit maximum size, total timeout, or cancellation mechanism. | Add configurable limits/timeouts, cancellation, and partial-file cleanup tests. |
| Medium | Download state is held only in memory and is lost after restart. | Persist task metadata and reconcile incomplete files on startup. |
| Medium | Browser-origin download completion is matched by URL and status rather than a unique download identifier; simultaneous downloads of the same URL may be ambiguous. | Track a unique task token per browser download if supported by Tauri's callback API. |
| Medium | The backup integration and child-WebView depend on Windows-specific Ludusavi packaging and Tauri's unstable multi-WebView API. | Verify Windows build/runtime and Linux build/runtime independently; document unsupported combinations. |
| Low | Cargo and npm lockfiles were not found at the inspected branch paths. | Confirm repository policy; add committed lockfiles for reproducible application builds if appropriate. |

## Tests still required

- Interrupted and failed Ludusavi backup; unchanged save data; retention pruning.
- Corrupt archive and missing archive verification.
- Symlinked directories and filesystem permission failures.
- Concurrent backups and simultaneous browser downloads of the same URL.
- Oversized/slow HTTP downloads, redirects, and private-network URL handling.
- WebView navigation, popup denial, and capability isolation on Windows WebView2 and Linux WebKitGTK.
- Dependency and secret scans on the complete repository checkout.

## Release recommendation

Do not ship as production-ready. Complete the listed integrity, download lifecycle, supply-chain, and platform validation work first. No production deployment or signing action was performed.
