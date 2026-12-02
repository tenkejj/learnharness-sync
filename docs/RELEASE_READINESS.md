# v0.3.0-beta.1 release readiness

This beta keeps automated evidence, disposable packaged checks and owner observations separate. A test on one machine cannot certify a real ChatGPT entitlement or the two-device automatic study workflow.

| Area | Evidence and status |
|---|---|
| Exact upstream builds and strict data contract | The 0.6.1 and 0.7.0 catalogs remain hash-pinned. Native tests cover provider text parsing, graph identity, message ordering, folders and placements, schema refusal and cross-version refusal. |
| OAuth browser handoff | Disposable guard tests cover the official origin, PKCE request and loopback callback URL, including rejected alternate destinations. Upstream 0.7.0 source owns refresh, persistence and logout. **Live account sign-in, callback, refresh and logout are not verified.** [Authentication](AUTHENTICATION.md) |
| Automatic sync | Source implements clean-exit capture, a durable local receipt journal, authenticated delivery retry, staging, idle Apply and pending-before-launch processing. A disposable packaged B→A transfer after a B-authored follow-up passed automatic Apply and LearnHarness application readback. The first longer QA run encountered a transient display failure; recovery and the resumed automatic check passed. **Full automatic A→B→A and physical automatic use remain outstanding.** [Evidence](evidence/automatic-packaged-2026-12-02.md) |
| Data integrity | Tests cover exact-parent file deletion, stale deletion refusal, additive older revisions, folder/placement merge and independent backups. Nested entity tombstones and in-app conflict winner selection remain unavailable. |
| Earlier physical evidence | The owner previously observed manual 0.7.0 A→B display readback of four messages and a folder on two physical computers. B→A real-data readback and the new automatic path are outstanding. [Owner report](evidence/physical-070-owner-report-2026-12-01.md) |
| Existing-profile import | An earlier synthetic read-only Btrfs snapshot import passed source-preservation and occupied-destination checks. Matching source version remains the user's declaration. |
| Packaging and legal | Production AppImage, DEB and RPM built; the AppImage passed native smoke; all three passed targeted extracted contents, notices, credential-pattern scan and SHA-256 verification. Disposable Ubuntu and Fedora package-manager upgrades from public alpha preserved identity, trusted peer and history, opened the GUI and passed installed smoke. [Package audit](evidence/native-package-audit-0.3.0-beta.1.json) · [Upgrade evidence](evidence/installer-upgrade-0.3.0-beta.1.md) |

## Current source checks

On the v0.3.0-beta.1 worktree, 44 core/native Rust tests, 85 Python tests, 23 frontend tests and 10 browser UI tests passed. Rust formatting, native and desktop Clippy, frontend lint/format/build, repository private-data scan, `npm audit`, and `cargo audit` completed. Both audits reported zero vulnerabilities; RustSec informational warnings remain documented separately. The packaged managed check used disposable vaults and the exact pinned 0.7.0 AppImage, never a personal profile. The ignored real-app qualification tests remain ignored.

## Final owner validation

Only the following cannot be reproduced without the owner's real account or second physical device:

1. In packaged Sync, sign in to ChatGPT through managed LearnHarness 0.7.0, complete the loopback callback, reopen after a restart, use a permitted model and log out. Confirm the account and workspace allow that use.
2. With automatic sync enabled on both computers, study on A, close LearnHarness, open on B and continue the same conversation; close B and repeat B→A. Check Sync's applied/readback status and verify no manual export or Apply was used.
3. Close the Sync window to its tray, retry after one device has been offline, and check a managed-window interruption and recovery on the actual desktop environment.

These are outstanding release observations, not passed gates for this beta. They are required before a stable v1.0.0 claim. [Known limitations](KNOWN_LIMITATIONS.md) · [Release notes](RELEASE_NOTES.md)
