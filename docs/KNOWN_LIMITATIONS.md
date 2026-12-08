# Known limitations of v1.0.0

The GitHub release is a prerelease while real-account and physical two-device validation remain outstanding. Keep an independent backup of important LearnHarness data and review Sync status after a new device first receives data.

## Compatibility and accounts

- Linux x86_64 is packaged. Windows, macOS and other CPU architectures have no managed-profile installer.
- Only exact, hash-verified LearnHarness 0.6.1 and 0.7.0 AppImages are qualified. Their vaults and peer formats are separate; migration does not transfer queued peer revisions between formats, and old-format revisions remain preserved for review. A 0.6.1→0.7.0 migration requires an explicit read-only Btrfs snapshot and empty 0.7.0 destination; reverse migration is refused. The focused disposable transaction passed, but packaged 0.7.0 application readback remains unverified.
- The 0.7.0 build owns ChatGPT browser OAuth, refresh, persistence and logout. Sync's host-browser guard and credential exclusion have disposable checks, but a live ChatGPT account, subscription entitlement, workspace policy and model use have not been verified in this release run. Provider policies decide access.
- Ordinary-profile import requires a user-selected read-only Btrfs snapshot from the same supported LearnHarness build and an empty managed vault. The explicit 0.6.1→0.7.0 migration is the one cross-version exception; it has its own dual-format validation. The source schema does not prove its build version. Sync never opens an ordinary profile automatically.

## Data and conflicts

- Supported text conversations, message order, graph records, 0.7.0 folders and placements merge when changes are compatible. Attachments, arbitrary imported files, plugin/job records, unsupported graph histories and unknown durable records are refused.
- A deletion record can remove an entire qualified file or conversation only when a complete prior capture and the receiver's exact current bytes match. Missing records in older or incomplete revisions are additive, not deletions. There is no qualified tombstone contract for nested messages, folders or graph entities within a retained file; Sync preserves or refuses these cases rather than silently deleting them.
- The in-app conflict review presents verified path-level local/incoming choices and refuses a stale generation. It does not construct an automatic duplicate-conversation fork or merge incompatible message orders. Keep backups when resolving a conflict.
- Managed profiles require Btrfs, subordinate UID mappings, user namespaces and display helpers. Generations and backups consume space; there is no automatic history pruning or at-rest encryption. The native object store is capped at 1 GiB.

## Network and updates

- Direct peers need a reachable IPv4 path. LAN discovery helps pairing; a saved direct endpoint supports existing Tailscale or another trusted route. Sync has no relay, NAT traversal or centralized service. Offline transfers retry on reconnection.
- The v1 journal retries retained captures in order after an offline peer reconnects, up to 1,024 local revisions. When that bound is reached, new capture stops for review instead of dropping an intermediate revision. Histories created by the beta before ordered backlog support, or revisions not retained by a peer, can still leave an exact-parent deletion unresolved; the incoming revision stays staged and local data remains intact.
- Automatic synchronization is opt-in. The tray keeps the process active after closing the window only where a system tray is available. If tray setup fails, closing the window exits. Autostart is optional. No system daemon is installed.
- The app offers signed update checks and an install action for a user-owned writable AppImage; a real in-app replacement against a newer signed release remains unverified. DEB, RPM and AUR installs are package-owned and update through their package managers. The in-app updater does not qualify or install newer upstream LearnHarness binaries. An unqualified LearnHarness build never opens a managed vault.

## Validation still outstanding

Earlier manual alpha use demonstrated A→B display readback of real 0.7.0 conversations and a folder on two physical computers. The new automatic A→B→A path, live ChatGPT sign-in/refresh/logout, physical compositor close and real disk-full interruption need owner observation. Disposable one-host tests do not replace these checks. [Release readiness](RELEASE_READINESS.md) · [Compatibility](UPSTREAM_COMPATIBILITY.md)
