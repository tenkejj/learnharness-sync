# Install LearnHarness Sync on Linux

The v0.2.0-alpha.1 packages target Linux x86_64. Download the AppImage, DEB or RPM and `SHA256SUMS` from the [public prerelease](https://github.com/tenkejj/learnharness-sync/releases/tag/v0.2.0-alpha.1). Check the downloaded files in one directory:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

Choose one package:

```sh
# Portable AppImage
chmod u+x LearnHarness-Sync_0.2.0-alpha.1_amd64.AppImage
./LearnHarness-Sync_0.2.0-alpha.1_amd64.AppImage

# Ubuntu or Debian
sudo apt install ./LearnHarness-Sync_0.2.0-alpha.1_amd64.deb

# Fedora or another RPM distribution
sudo dnf install ./LearnHarness-Sync-0.2.0-alpha.1-1.x86_64.rpm
```

The AppImage has a GLIBC 2.39 symbol floor. If FUSE 2 is unavailable, run it with `--appimage-extract-and-run`. The DEB/RPM entries launch **LearnHarness Sync** from the application menu. Ubuntu 24.04.5 and Fedora 44 userlands were used for earlier package qualification; [release readiness](RELEASE_READINESS.md) records the current build’s checks. Other distributions and graphics drivers can differ.

## Install LearnHarness for managed use

Download the exact [LearnHarness 0.7.0 Linux x86_64 AppImage](https://github.com/amosblomqvist/learnharness/releases/tag/v0.7.0) and place it at `~/Applications/LearnHarness-0.7.0-x86_64.AppImage`. LearnHarness Sync checks its full size and SHA-256 against the [reviewed build catalog](../support/learnharness-builds.json) before opening it. The upstream AppImage is not bundled or sent to peers. A separately reviewed 0.6.1 AppImage is also recognized, but it uses its own managed vault and does not receive 0.7.0 revisions.

Managed profiles require:

- Btrfs storage for the managed data directory and enough free space for generations and backups.
- Unprivileged user namespaces and existing subordinate UID/GID allocations for the current user, with `newuidmap` and `newgidmap` available.
- `bubblewrap`, util-linux and `btrfs-progs`.
- `xauth` plus rootful Xwayland on Wayland, or Xephyr for an X11 session.

Sync reports a specific managed-launch refusal when a prerequisite is missing. It creates a separate, subordinate-UID-owned vault; it does not select or edit your ordinary LearnHarness profile. The managed 0.7.0 application has network access for supported API-key providers and custom endpoints. Set provider credentials again inside the managed window on each computer; settings and secrets are device-local. Browser-based OAuth sign-in has not been qualified for this alpha. The managed window must close cleanly before Sync can send or apply data. The legacy 0.6.1 contract remains limited to the reviewed offline test model.

## First use

1. Install the same LearnHarness Sync release on both computers and open both applications.
2. Choose **Add Device**, compare all eight verification groups, and approve on both screens. [Pairing guide](SECOND_COMPUTER.md)
3. Open **LearnHarness → Open managed LearnHarness**, configure your provider, and close the window normally to save its generation.
4. To bring in existing supported data from the same reviewed LearnHarness version, follow the explicit [import guide](ONBOARDING.md). Otherwise start new conversations in the managed window.
5. Send from one computer and apply on the other. Reopen managed LearnHarness to complete application readback. [Everyday workflow](../README.md#use-on-two-computers)

Closing LearnHarness Sync stops peer communication. No tray service or background daemon is installed.

## Build from source

Install stable Rust, Node.js 22+, npm and the Tauri 2 Linux GTK/WebKit development and packaging prerequisites. From this checkout:

```sh
npm ci
npm run build
cargo test --locked --workspace --all-features
scripts/build-linux-candidates
```

The normal packages contain the native Rust engine and React frontend. They do not contain the private acceptance runner, its test console, Python, Syncthing or an upstream LearnHarness executable. The packages are written beneath `target/release/bundle/`. Use `npm run desktop` for development. [Troubleshooting](TROUBLESHOOTING.md)
