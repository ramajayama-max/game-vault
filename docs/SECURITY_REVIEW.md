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
- The mission change makes archive discovery skip symlinks, avoid recursive directory cycles, and enforce canonical containment under the backup root (including junction/reparse-point targets).
- Ludusavi configuration, backup, history, and integrity operations are serialized behind a process-wide mutex to prevent application-side concurrent backup/config races.

## Findings / remaining work

| Severity | Finding | Required follow-up |
|---|---|---|
| High | Ludusavi is downloaded by CI from a release URL; the workflow prints a SHA-256 hash but does not compare it against a trusted, pinned checksum. | Pin and verify a checksum or verify a signed upstream release before bundling. |
| Medium | Direct HTTP(S) downloads have no explicit maximum size, total timeout, or cancellation mechanism. | Add configurable limits/timeouts, cancellation, and partial-file cleanup tests. |
| Medium | Download state is held only in memory and is lost after restart. | Persist task metadata and reconcile incomplete files on startup. |
| Medium | Browser-origin download completion is matched by URL and status rather than a unique download identifier; simultaneous downloads of the same URL may be ambiguous. | Track a unique task token per browser download if supported by Tauri's callback API. |
| Medium | The backup integration and child-WebView depend on Windows-specific Ludusavi packaging and Tauri's unstable multi-WebView API. | Verify Windows build/runtime and Linux build/runtime independently; document unsupported combinations. |
| Low | `docs/ARCHITECTURE.md` on the baseline branch describes the original scaffold and is stale relative to feature-branch code. | Update architecture documentation after validating the final feature branch. |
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
