# LearnHarness Sync

<img src="assets/brand/learnharness-sync-app-icon-512.png" width="96" alt="LearnHarness Sync project mark">

LearnHarness Sync is an independent, unofficial Linux companion for [LearnHarness](https://github.com/amosblomqvist/learnharness). It keeps a separate, local managed LearnHarness profile on each computer and exchanges qualified conversations and knowledge graph data directly between devices you pair. It is not endorsed by the LearnHarness developers.

**v1.1.1 · Linux x86_64 prerelease.** Sync downloads exact reviewed upstream AppImages into its own private cache, supports LearnHarness 0.8.0 and keeps the previous managed version available during upgrades. This maintenance release fixes the managed ChatGPT browser handoff on Omarchy/Hyprland. Live ChatGPT account sign-in and the two-computer automatic real-data path still need final owner validation. See [release readiness](docs/RELEASE_READINESS.md) before relying on this prerelease for important study data.

![LearnHarness Sync v1 home with disposable fixture data](docs/evidence/ux/v1-fixture-home.png)

Screenshots use synthetic fixtures. [Pairing](docs/evidence/ux/v1-fixture-pairing.png) · [Migration](docs/evidence/ux/v1-fixture-migration.png) · [Conflict review](docs/evidence/ux/v1-fixture-conflict-review.png) · [Signed update](docs/evidence/ux/v1-fixture-signed-update.png)

## Install

Download the AppImage, DEB or RPM together with `SHA256SUMS` from the [v1.1.1 release](https://github.com/tenkejj/learnharness-sync/releases/tag/v1.1.1), then verify the download:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

| Package | Run or install |
|---|---|
| AppImage | `chmod u+x LearnHarness-Sync_1.1.1_amd64.AppImage && ./LearnHarness-Sync_1.1.1_amd64.AppImage` |
| Ubuntu/Debian | `sudo apt install ./LearnHarness-Sync_1.1.1_amd64.deb` |
| Fedora/RPM | `sudo dnf install ./LearnHarness-Sync-1.1.1-1.x86_64.rpm` |

Arch Linux and Omarchy users can build the version-pinned [`learnharness-sync-bin` recipe](packaging/aur/README.md) after the release assets are published; the recipe is not itself an AUR listing.

Sync downloads the exact reviewed [LearnHarness 0.8.0 x86_64 AppImage](https://github.com/amosblomqvist/learnharness/releases/tag/v0.8.0) when needed. It verifies size and full SHA-256 and retains it in a private cache independent of an ordinary LearnHarness installation. Managed operation requires Btrfs, subordinate UID/GID mappings, user namespaces, bubblewrap, `newuidmap`/`newgidmap` and display helpers. See [installation details](docs/INSTALL.md).

## Start using it

1. Open Sync on both computers. Select **Add Device**, compare all eight groups of the verification string, and approve on both. Pairing establishes cryptographic device trust. Nearby discovery uses the local network; for Tailscale or another trusted route, save the other computer’s `IPv4:port` under **Devices → Manage device → Direct address** after pairing.
2. Open **LearnHarness** in Sync. Its managed profile is separate from your ordinary LearnHarness profile. Sign in to ChatGPT through LearnHarness’s browser flow, or configure a supported API-key provider, separately on each computer. Credentials stay on that computer. [Provider sign-in](docs/AUTHENTICATION.md)
3. In **Settings**, enable **Sync automatically**. Optionally enable **Start Sync when I sign in**. When you close LearnHarness cleanly, Sync captures a complete qualified revision and sends it to reachable paired devices. A receiver verifies and stages it, then applies it only while its managed LearnHarness writer is closed. Incoming changes wait while LearnHarness is open. The tray keeps Sync running after its window closes when the desktop supports a tray.
4. Open managed LearnHarness on the other computer and continue studying. The application must reopen and close cleanly for readback after an Apply. Check the LearnHarness workspace status for pending changes or errors. Offline devices retry on reconnect. Manual send and Apply remain available in the workspace.

To bring supported conversations from an existing profile, use **Import conversations from an existing profile** with a read-only Btrfs snapshot of a cleanly closed source. The standard import requires the same qualified LearnHarness version. The separate one-way 0.6.1→0.7.0 option requires an empty 0.7.0 vault and dual-format validation. The original profile is never edited. [Import guide](docs/ONBOARDING.md) · [Second computer](docs/SECOND_COMPUTER.md) · [Recovery](docs/RECOVERY.md)

## Supported scope

| Area | v1 scope |
|---|---|
| Platforms | Linux x86_64 AppImage, DEB and RPM |
| LearnHarness | Exact pinned 0.8.0 and 0.7.0 builds for the shared reviewed online text schema; legacy 0.6.1 for its qualified offline subset |
| Network | Mutually approved devices, authenticated direct QUIC transfer, LAN discovery and persistent trusted IPv4 endpoints such as Tailscale addresses; no relay or required account |
| Data | Reviewed text conversations, message ordering, graph records and relationships, 0.7.0/0.8.0 folders and placements; complete-capture whole-file deletion records require exact parent and prior bytes; conflicting paths require an explicit in-app choice |
| Safety | Device-local credentials, writer exclusion, quarantine, independent backup, transactional Apply, generation recovery and application readback |

Unsupported attachments, arbitrary files, plugins, jobs and unknown durable records stop export or Apply. Missing files in an older or incomplete revision never imply deletion. Nested message, folder and graph entity deletions inside retained files remain unqualified. Conflicting paths are reviewed in-app against a fixed managed generation. Explicit one-way migration from a read-only 0.6.1 snapshot to an empty 0.7.0 vault is available; reverse migration is refused. [Compatibility matrix](docs/UPSTREAM_COMPATIBILITY.md) · [Known limitations](docs/KNOWN_LIMITATIONS.md) · [Security](SECURITY.md)

## Build and test

Use stable Rust, Node.js 22+, npm and Linux Tauri 2 development prerequisites:

```sh
git clone https://github.com/tenkejj/learnharness-sync.git
cd learnharness-sync
npm ci
npm run build
cargo test --locked -p harness-sync-core -p harness-sync-native
cargo check --locked -p learnharness-sync
```

The release maintainer runs `scripts/build-linux-candidates` with protected Tauri updater signing variables. Packages appear under `target/release/bundle/`. Use `npm run desktop` for development. Tests must use disposable profiles; never point them at a personal LearnHarness profile. [Testing](docs/TESTING.md) · [Contributing](CONTRIBUTING.md)

Each installation has its own Ed25519 device identity. Transfers use authenticated encryption and content digests. Credentials, settings, caches and logs stay local. There is no at-rest encryption; protect local profiles and backups with filesystem access controls. Source code is MIT licensed; artwork and dependencies have separate terms. The upstream LearnHarness AppImage is not bundled. [Privacy](docs/PRIVACY.md) · [Notices](NOTICE) · [License](LICENSE)
