# Development Log

## 2026-12-16 — Multi-repository engineering mission

### GameVault
- Verified repository: `ramajayama-max/game-vault`; default branch `main`.
- Discovered existing branches `feature/ludusavi-offline-repack-support` and `feature/embedded-browser-main-window`.
- Confirmed open PR #2 (Ludusavi integration) and PR #3 (embedded browser); PR #3 targets PR #2's feature branch.
- Created `work/mission-hardening` from `feature/embedded-browser-main-window`.
- Changed archive discovery from recursive traversal to iterative traversal; symlink entries are skipped and canonical directories are tracked.
- Added a Unix regression test for symlinked directory escape/cycles.
- Updated Windows workflow triggers for the working branch and a draft stacked PR.
- Opened draft PR #4 against `feature/embedded-browser-main-window`; did not merge it.

### Validation
- Source-level review performed.
- Attempted to clone the working branch for local testing; network DNS resolution for github.com was unavailable.
- Initial PR-event lookup returned no run; later the push-triggered Windows workflow run #60 (ID `49854017315`) was observed in progress.
- Frontend build/type check and Rust formatting completed successfully. Run #60 was later cancelled during Rust tests; Windows-target check and NSIS packaging were skipped.
- Added a second hardening pass: canonicalize the backup root and reject traversed directories resolving outside it, covering Windows junction/reparse-point cases.
- Added a process-wide mutex around Ludusavi configuration, backup, history and verification commands to prevent concurrent commands racing over the shared backup directory.
- Added canonical archive path resolution for history and integrity checks, with regression tests for parent traversal and symlink escapes.
- Pinned and enforced the Ludusavi v0.31.0 archive SHA-256 in Windows CI before extraction; checksum sourced from ScoopInstaller/Extras.
- Latest code commit `97515615d8161800e0e1f02302ac4b90c18ae821` adds the CI checksum check. Fresh CI validation is pending.
