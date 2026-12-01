# LearnHarness Sync

<img src="assets/brand/learnharness-sync-app-icon-512.png" width="96" alt="LearnHarness Sync project mark">

LearnHarness Sync is an unofficial, local-first Linux companion for [LearnHarness](https://github.com/amosblomqvist/learnharness). It connects two computers on the same LAN and exchanges supported conversations and knowledge graph data between separate managed LearnHarness profiles. It is independent of, and is not endorsed by, the LearnHarness developers.

**Public alpha · Linux x86_64.** Sync keeps the original LearnHarness profile untouched. Receiving a transfer does not change the managed profile until you review and apply it. Provider credentials and device settings stay on each computer. The supported data contract is deliberately narrow; [check compatibility](docs/UPSTREAM_COMPATIBILITY.md) before importing or sending data.

![LearnHarness Sync desktop with a disposable profile](docs/evidence/ux/packaged-linux.png)

## Install

Download the AppImage, DEB, or RPM and `SHA256SUMS` from the [v0.2.0-alpha.1 prerelease](https://github.com/tenkejj/learnharness-sync/releases/tag/v0.2.0-alpha.1). Keep the files together and check them before installing:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

On Linux x86_64, choose one package:

| Package | Install or run |
|---|---|
| AppImage | `chmod u+x LearnHarness-Sync_0.2.0-alpha.1_amd64.AppImage && ./LearnHarness-Sync_0.2.0-alpha.1_amd64.AppImage` |
| Ubuntu/Debian | `sudo apt install ./LearnHarness-Sync_0.2.0-alpha.1_amd64.deb` |
| Fedora/RPM | `sudo dnf install ./LearnHarness-Sync-0.2.0-alpha.1-1.x86_64.rpm` |

Install the exact reviewed [LearnHarness 0.7.0 x86_64 AppImage](https://github.com/amosblomqvist/learnharness/releases/tag/v0.7.0) at `~/Applications/LearnHarness-0.7.0-x86_64.AppImage` on both computers. Sync verifies its digest before opening a managed workspace. The upstream AppImage is downloaded separately and is not included in Sync packages. Managed operation also needs Btrfs, subordinate UID/GID mappings, user namespaces, bubblewrap, `newuidmap`/`newgidmap`, and display helpers. See the [installation guide](docs/INSTALL.md) for package-specific help.

## Use on two computers

1. Open LearnHarness Sync on both computers. Choose **Add Device**, select the other computer, compare all eight groups of the verification string, and approve on both screens. If discovery fails, use **Can’t find your computer?** to exchange an invitation over a trusted channel.
2. Open **LearnHarness** in Sync. Choose **Open managed LearnHarness** to use the separate managed workspace. With 0.7.0, configure a supported API-key provider or custom endpoint inside that window on each device. Close its window normally before sending or applying data; each clean exit seals a local generation.
3. If you have existing supported data, use **Import conversations from an existing profile** once in an empty managed workspace. Select a *read-only Btrfs snapshot* of a cleanly closed LearnHarness profile matching the verified managed AppImage, and explicitly authorize import. Sync never opens or changes the original profile. Reopen managed LearnHarness and close it normally for application readback. [Import instructions](docs/ONBOARDING.md)
4. On the sending computer, choose the paired device and **Send verified copy**. On the receiving computer, review **Received LearnHarness data** and explicitly choose **Apply verified revision**. Sync backs up the destination and preserves conflicts. Reopen and close managed LearnHarness to confirm application readback.
5. After new work on the second computer, send its managed workspace back and apply it on the first. Keep both Sync applications open during each transfer. There is no background daemon or internet relay.

Pairing, transfer and readback are separate states. A **Connected** label confirms an authenticated peer connection; it does not prove that the latest conversations have been applied. Read the status in the LearnHarness workspace after each send or Apply. [Second computer guide](docs/SECOND_COMPUTER.md) · [Recovery](docs/RECOVERY.md)

## What this alpha supports

| Area | Scope |
|---|---|
| Computers | Linux x86_64, same-LAN IPv4 pairing and encrypted direct transfer |
| LearnHarness builds | Exact pinned 0.7.0 AppImage for supported online provider conversations; legacy 0.6.1 for the reviewed offline test model. Separate managed vaults; no cross-version Apply or profile upgrade |
| Data | Reviewed text conversations, supported graph records, provenance and layout; 0.7.0 chat folders and placements |
| Import | Explicit, read-only snapshot import of supported data from the same reviewed LearnHarness version into an empty managed profile |
| Safety | Device-local credentials, incoming quarantine, explicit Apply, independent backups, conflict preservation and application readback |

Attachments, arbitrary files, jobs, plugins and unknown records are refused. Conversation deletion does not propagate. Other architectures and Windows/macOS are not packaged. [Full compatibility matrix](docs/UPSTREAM_COMPATIBILITY.md) · [Known limitations](docs/KNOWN_LIMITATIONS.md) · [Troubleshooting](docs/TROUBLESHOOTING.md)

The owner has already demonstrated real 0.7.0 data transfer and display readback on two physical computers. The reverse real-data path and some interruption scenarios remain outstanding for real-world alpha use; they are **not** marked as passed. See [release readiness](docs/RELEASE_READINESS.md) and [release notes](docs/RELEASE_NOTES.md).

## Build from source

Use stable Rust, Node.js 22+, npm and Linux Tauri 2 development prerequisites:

```sh
git clone https://github.com/tenkejj/learnharness-sync.git
cd learnharness-sync
npm ci
npm run build
cargo test --locked --workspace --all-features
scripts/build-linux-candidates
```

Packages appear under `target/release/bundle/`. Use `npm run desktop` for development. Tests must use disposable profiles; never point them at an existing personal LearnHarness profile. [Testing](docs/TESTING.md) · [Contributing](CONTRIBUTING.md)

## Privacy, security and license

Each installation has its own Ed25519 identity. Pairing pins the approved peer certificate; transfers use authenticated encryption and content digests. Credentials, settings, caches and logs are not synchronized. There is no at-rest encryption, so protect local profiles and backups with normal filesystem access controls. Report security issues privately and omit keys, transcripts and provider credentials. [Security](SECURITY.md) · [Privacy](docs/PRIVACY.md)

Source code is MIT licensed. Project artwork and redistributed dependencies have separate terms. The upstream LearnHarness AppImage is not bundled. [License](LICENSE) · [Notices](NOTICE)
