# LearnHarness Sync

<img src="assets/brand/learnharness-sync-app-icon-512.png" width="96" alt="LearnHarness Sync project mark">

LearnHarness Sync is an independent, unofficial Linux companion for [LearnHarness](https://github.com/amosblomqvist/learnharness). It keeps a separate, local managed LearnHarness profile on each computer and exchanges qualified conversations and knowledge graph data directly between devices you pair. It is not endorsed by the LearnHarness developers.

**v0.3.0-beta.1 · Linux x86_64 prerelease.** Automatic synchronization, background operation and a browser handoff for LearnHarness 0.7.0 ChatGPT sign-in are included. Live ChatGPT account sign-in and the two-computer automatic real-data path still need final owner validation. See [release readiness](docs/RELEASE_READINESS.md) before relying on this beta for important study data.

![LearnHarness Sync desktop with a disposable profile](docs/evidence/ux/packaged-linux.png)

## Install

Download the AppImage, DEB or RPM together with `SHA256SUMS` from the [v0.3.0-beta.1 release](https://github.com/tenkejj/learnharness-sync/releases/tag/v0.3.0-beta.1), then verify the download:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

| Package | Run or install |
|---|---|
| AppImage | `chmod u+x LearnHarness-Sync_0.3.0-beta.1_amd64.AppImage && ./LearnHarness-Sync_0.3.0-beta.1_amd64.AppImage` |
| Ubuntu/Debian | `sudo apt install ./LearnHarness-Sync_0.3.0-beta.1_amd64.deb` |
| Fedora/RPM | `sudo dnf install ./LearnHarness-Sync-0.3.0-beta.1-1.x86_64.rpm` |

Install the exact reviewed [LearnHarness 0.7.0 x86_64 AppImage](https://github.com/amosblomqvist/learnharness/releases/tag/v0.7.0) at `~/Applications/LearnHarness-0.7.0-x86_64.AppImage` on both computers. Sync checks its size and full SHA-256 before opening the managed profile. The upstream AppImage is a separate download. Managed operation requires Btrfs, subordinate UID/GID mappings, user namespaces, bubblewrap, `newuidmap`/`newgidmap` and display helpers. See [installation details](docs/INSTALL.md).

## Start using it

1. Open Sync on both computers. Select **Add Device**, compare all eight groups of the verification string, and approve on both. Pairing establishes cryptographic device trust. Nearby discovery uses the local network; for Tailscale or another trusted route, save the other computer’s `IPv4:port` under **Devices → Manage device → Direct address** after pairing.
2. Open **LearnHarness** in Sync. Its managed profile is separate from your ordinary LearnHarness profile. Sign in to ChatGPT through LearnHarness’s browser flow, or configure a supported API-key provider, separately on each computer. Credentials stay on that computer. [Provider sign-in](docs/AUTHENTICATION.md)
3. In **Settings**, enable **Sync automatically**. Optionally enable **Start Sync when I sign in**. When you close LearnHarness cleanly, Sync captures a complete qualified revision and sends it to reachable paired devices. A receiver verifies and stages it, then applies it only while its managed LearnHarness writer is closed. Incoming changes wait while LearnHarness is open. The tray keeps Sync running after its window closes when the desktop supports a tray.
4. Open managed LearnHarness on the other computer and continue studying. The application must reopen and close cleanly for readback after an Apply. Check the LearnHarness workspace status for pending changes or errors. Offline devices retry on reconnect. Manual send and Apply remain available in the workspace.

To bring supported conversations from an existing profile, use **Import conversations from an existing profile** once with a read-only Btrfs snapshot of a cleanly closed source of the same qualified LearnHarness version. The original profile is never edited. [Import guide](docs/ONBOARDING.md) · [Second computer](docs/SECOND_COMPUTER.md) · [Recovery](docs/RECOVERY.md)

## Supported scope

| Area | Beta scope |
|---|---|
| Platforms | Linux x86_64 AppImage, DEB and RPM |
| LearnHarness | Exact pinned 0.7.0 build for reviewed online text conversations; legacy 0.6.1 for its qualified offline subset |
| Network | Mutually approved devices, authenticated direct QUIC transfer, LAN discovery and persistent trusted IPv4 endpoints such as Tailscale addresses; no relay or required account |
| Data | Reviewed text conversations, message ordering, graph records and relationships, 0.7.0 folders and placements; complete-capture file deletion records require exact parent and prior bytes |
| Safety | Device-local credentials, writer exclusion, quarantine, independent backup, transactional Apply, generation recovery and application readback |

Unsupported attachments, arbitrary files, plugins, jobs and unknown durable records stop export or Apply. Missing files in an older or incomplete revision never imply deletion. Deletion inside a conversation or graph file, conflicting edits to the same record, and cross-version managed-profile migration remain limited; Sync preserves data and asks for review instead of choosing a winner. [Compatibility matrix](docs/UPSTREAM_COMPATIBILITY.md) · [Known limitations](docs/KNOWN_LIMITATIONS.md) · [Security](SECURITY.md)

## Build and test

Use stable Rust, Node.js 22+, npm and Linux Tauri 2 development prerequisites:

```sh
git clone https://github.com/tenkejj/learnharness-sync.git
cd learnharness-sync
npm ci
npm run build
cargo test --locked -p harness-sync-core -p harness-sync-native
scripts/build-linux-candidates
```

Packages appear under `target/release/bundle/`. Use `npm run desktop` for development. Tests must use disposable profiles; never point them at a personal LearnHarness profile. [Testing](docs/TESTING.md) · [Contributing](CONTRIBUTING.md)

Each installation has its own Ed25519 device identity. Transfers use authenticated encryption and content digests. Credentials, settings, caches and logs stay local. There is no at-rest encryption; protect local profiles and backups with filesystem access controls. Source code is MIT licensed; artwork and dependencies have separate terms. The upstream LearnHarness AppImage is not bundled. [Privacy](docs/PRIVACY.md) · [Notices](NOTICE) · [License](LICENSE)
