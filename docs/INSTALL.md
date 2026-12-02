# Install LearnHarness Sync on Linux

The v0.3.0-beta.1 packages target Linux x86_64. Download the AppImage, DEB or RPM and `SHA256SUMS` from the [public prerelease](https://github.com/tenkejj/learnharness-sync/releases/tag/v0.3.0-beta.1). Check the downloaded files in one directory:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

Choose one package:

```sh
# Portable AppImage
chmod u+x LearnHarness-Sync_0.3.0-beta.1_amd64.AppImage
./LearnHarness-Sync_0.3.0-beta.1_amd64.AppImage

# Ubuntu or Debian
sudo apt install ./LearnHarness-Sync_0.3.0-beta.1_amd64.deb

# Fedora or another RPM distribution
sudo dnf install ./LearnHarness-Sync-0.3.0-beta.1-1.x86_64.rpm
```

The AppImage has a GLIBC 2.39 symbol floor. If FUSE 2 is unavailable, run it with `--appimage-extract-and-run`. The DEB/RPM entries launch **LearnHarness Sync** from the application menu. Ubuntu 24.04.5 and Fedora 44 userlands were used for earlier package qualification; [release readiness](RELEASE_READINESS.md) records this build’s checks. Other distributions and graphics drivers can differ.

## Install LearnHarness for managed use

Download the exact [LearnHarness 0.7.0 Linux x86_64 AppImage](https://github.com/amosblomqvist/learnharness/releases/tag/v0.7.0) and place it at `~/Applications/LearnHarness-0.7.0-x86_64.AppImage`. LearnHarness Sync checks its full size and SHA-256 against the [reviewed build catalog](../support/learnharness-builds.json) before opening it. The upstream AppImage is not bundled or sent to peers. A separately reviewed 0.6.1 AppImage is also recognized, but it uses its own managed vault and does not receive 0.7.0 revisions.

Managed profiles require:

- Btrfs storage for the managed data directory and enough free space for generations and backups.
- Unprivileged user namespaces and existing subordinate UID/GID allocations for the current user, with `newuidmap` and `newgidmap` available.
- `bubblewrap`, util-linux and `btrfs-progs`.
- `xauth` plus rootful Xwayland on Wayland, or Xephyr for an X11 session.

Sync reports a specific managed-launch refusal when a prerequisite is missing. It creates a separate, subordinate-UID-owned vault; it does not select or edit your ordinary LearnHarness profile. The managed 0.7.0 application has network access for its supported providers. Its ChatGPT browser sign-in uses a tightly limited host-browser handoff; upstream LearnHarness handles callback, refresh and logout. API keys and OAuth credentials stay on each device. Real-account sign-in still needs final validation. [Authentication](AUTHENTICATION.md)

## First use

1. Install the same LearnHarness Sync release on both computers and open both applications.
2. Choose **Add Device**, compare all eight verification groups, and approve on both screens. [Pairing guide](SECOND_COMPUTER.md)
3. Open **LearnHarness → Open managed LearnHarness**, configure your provider, and close the window normally to save its generation.
4. To bring in existing supported data from the same reviewed LearnHarness version, follow the explicit [import guide](ONBOARDING.md). Otherwise start new conversations in the managed window.
5. In **Settings**, enable **Sync automatically**. Optionally enable login autostart. Sync captures, exchanges and safely applies supported changes after LearnHarness closes. Reopen managed LearnHarness on the other computer to continue. [Everyday workflow](../README.md#start-using-it)

With automatic sync enabled, closing the window leaves the process in the system tray when a tray is available. The tray can reopen, pause or quit Sync. If no tray is available, closing the window exits visibly rather than leaving an inaccessible process. Sync does not install a system daemon. On Linux you can keep paired devices reachable over Tailscale or another trusted route by saving a direct `IPv4:port` endpoint under **Devices**.

## Build from source

Install stable Rust, Node.js 22+, npm and the Tauri 2 Linux GTK/WebKit development and packaging prerequisites. From this checkout:

```sh
npm ci
npm run build
cargo test --locked --workspace --all-features
scripts/build-linux-candidates
```

The normal packages contain the native Rust engine and React frontend. They do not contain the private acceptance runner, its test console, Python, Syncthing or an upstream LearnHarness executable. The packages are written beneath `target/release/bundle/`. Use `npm run desktop` for development. [Troubleshooting](TROUBLESHOOTING.md)
