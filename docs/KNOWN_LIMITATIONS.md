# Known limitations of v0.3.0-beta.1

This prerelease expands everyday synchronization but still needs a short real-account and physical-device qualification. Keep an independent backup of important LearnHarness data and review Sync status after a new device first receives data.

## Compatibility and accounts

- Linux x86_64 is packaged. Windows, macOS and other CPU architectures have no managed-profile installer.
- Only exact, hash-verified LearnHarness 0.6.1 and 0.7.0 AppImages are qualified. Their vaults and peer formats are separate. There is no production migration between them, even though portions of the persisted schema look alike.
- The 0.7.0 build owns ChatGPT browser OAuth, refresh, persistence and logout. Sync's host-browser bridge and credential exclusion have disposable checks, but a live ChatGPT account, subscription entitlement, workspace policy and model use have not been verified in this release run. API-key providers remain supported inside managed LearnHarness. Provider policies decide access.
- Existing-profile import requires a user-selected read-only Btrfs snapshot from the same supported LearnHarness build and an empty managed vault. The source schema does not prove its build version. Sync never opens an ordinary profile automatically.

## Data and conflicts

- Supported text conversations, message order, graph records, 0.7.0 folders and placements can merge when changes are compatible. Attachments, arbitrary imported files, plugin/job records, unsupported graph histories and unknown durable records are refused.
- A deletion record can remove an entire qualified file or conversation only when a complete prior capture and the receiver's exact current bytes match. Missing records in older or incomplete revisions are additive, not deletions. Deletions of nested messages, folders or graph entities within a retained file are not propagated as tombstones.
- Conflicting edits preserve the staged incoming revision and local profile. Sync shows a path-specific refusal. It has no in-app winner picker or automatic duplicate-conversation fork. Resolve the content in LearnHarness or retain both branches for review; do not delete backups to force an Apply.
- Managed 0.6.1 and 0.7.0 profiles require Btrfs, subordinate UID mappings, user namespaces and display helpers. Generations and backups consume space; there is no automatic history pruning or at-rest encryption. The native object store is capped at 1 GiB.

## Network and updates

- Direct peers need a reachable IPv4 path. LAN discovery helps pairing; a saved direct endpoint supports existing Tailscale or another trusted route. Sync has no relay, NAT traversal or centralized service. When peers are offline, transfer retries after reconnection.
- After several sessions while a peer is offline, Sync may deliver the newest complete capture without the intermediate captures. Additive records can merge, but an exact-parent file deletion can be refused until the histories are reconciled manually. The incoming revision stays staged and local data remains intact.
- Automatic synchronization is opt-in. The tray keeps the process active after closing the window only where a system tray is available. If tray setup fails, closing the window exits. Autostart is optional. No system daemon is installed.
- Sync checks exact upstream LearnHarness builds; an unqualified newer build never opens a managed vault. The upstream monitor reports candidates but does not approve or install them. Sync package updates currently require downloading the published artifact, verifying `SHA256SUMS`, and installing it with the package-specific command. There is no in-app signed self-updater.

## Validation still outstanding

Earlier manual alpha use demonstrated A→B display readback of real 0.7.0 conversations and a folder on two physical computers. The new automatic A→B→A path, live ChatGPT sign-in/refresh/logout, physical compositor close and real disk-full interruption need final owner observation. Disposable one-host tests do not replace these checks. [Release readiness](RELEASE_READINESS.md) · [Compatibility](UPSTREAM_COMPATIBILITY.md)
