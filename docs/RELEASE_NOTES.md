# LearnHarness Sync v0.3.0-beta.1

Linux x86_64 prerelease of the independent, local-first LearnHarness companion. Download the AppImage, DEB or RPM together with `SHA256SUMS` from the [release page](https://github.com/tenkejj/learnharness-sync/releases/tag/v0.3.0-beta.1). LearnHarness 0.7.0 is a separate, exact-build-verified download and is not included.

## New in this beta

- Opt-in automatic capture after a clean managed LearnHarness shutdown, authenticated delivery to paired peers, queued incoming revisions and conservative Apply while no managed writer is active. A device-local journal tracks completed captures, applied revisions and delivery receipts; offline peers retry on reconnect. Manual send and Apply remain available.
- Linux tray controls to open, pause/resume or quit Sync; optional login autostart; close-to-tray when automatic sync is on and a tray is available. Status shows pending changes and errors. A saved direct IPv4 endpoint lets already paired devices reconnect across Tailscale or another trusted route without a relay.
- A narrow host-browser bridge for the official LearnHarness 0.7.0 ChatGPT OAuth authorization request. Upstream LearnHarness handles PKCE, loopback callback, token refresh, persistent local credentials and logout. The bridge checks the issuer, request shape and callback destination and transfers no credentials to peers. API-key providers remain supported.
- Application-aware merge improvements for folders and placements, duplicate graph identity refusal, and complete-capture file deletion records bound to an exact prior snapshot and exact local bytes. Stale or conflicting deletions leave both revisions intact. Automatic Apply retains independent backups, generation switching and recovery.
- Simplified managed-workspace copy and visible automatic-sync controls. Experimental manual sending is available behind a disclosure.

## Boundaries

This beta is **not v1.0.0**. Live ChatGPT account entitlement/sign-in, token refresh/logout and automatic real-data A→B→A on two physical computers have not been verified in this run. Earlier owner evidence covered a manual A→B display readback of four messages and a folder. The new browser handoff and deletion rules have disposable automated tests. A peer that missed intermediate captures may refuse an exact-parent deletion and retain the incoming revision for manual reconciliation. Nested message/folder/graph deletions, in-app conflict winner selection, cross-version managed-profile migration and signed in-app Sync updates remain unavailable. Unsupported records are refused, not silently dropped. [Known limitations](KNOWN_LIMITATIONS.md) · [Compatibility](UPSTREAM_COMPATIBILITY.md) · [Release readiness](RELEASE_READINESS.md)

Provider access follows upstream and account/workspace policies. A ChatGPT subscription does not imply access to every model. Credentials, settings, caches and logs remain on each device. Sync does not provide a cloud account, relay or centralized storage.

## Before upgrading

Keep a backup of your managed profile and pairing identity. Install the new package over the previous one; the engine retains its established data directory. Leave both LearnHarness and Sync closed during package replacement. The 0.6.1 and 0.7.0 managed vaults remain separate, and an unqualified upstream build is never opened automatically. [Install](INSTALL.md) · [Recovery](RECOVERY.md)
