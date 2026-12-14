# Install LearnHarness Sync on Linux

The v1.1.0 packages target Linux x86_64. Download the AppImage, DEB or RPM and `SHA256SUMS` from the [v1.1.0 release](https://github.com/tenkejj/learnharness-sync/releases/tag/v1.1.0). Check the downloaded files in one directory:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

Choose one package:

```sh
# Portable AppImage
chmod u+x LearnHarness-Sync_1.1.0_amd64.AppImage
./LearnHarness-Sync_1.1.0_amd64.AppImage

# Ubuntu or Debian
sudo apt install ./LearnHarness-Sync_1.1.0_amd64.deb

# Fedora or another RPM distribution
sudo dnf install ./LearnHarness-Sync-1.1.0-1.x86_64.rpm
```

The AppImage has a GLIBC 2.39 symbol floor, as observed in the earlier package audit; this release is checked separately. If FUSE 2 is unavailable, run it with `--appimage-extract-and-run`. The DEB/RPM entries launch **LearnHarness Sync** from the application menu. Ubuntu 24.04.5 and Fedora 44 userlands were used for earlier package qualification; [release readiness](RELEASE_READINESS.md) records this build’s checks. Other distributions and graphics drivers can differ. Arch Linux and Omarchy users can build the version-pinned [`learnharness-sync-bin` recipe](../packaging/aur/README.md) once the release AppImage is published. A recipe in this repository is not an AUR listing. After the release asset and checksum are verified, run `makepkg -si` from `packaging/aur/` to install it through pacman.

## Install LearnHarness for managed use

Open the LearnHarness workspace while online. Sync downloads the exact reviewed [LearnHarness 0.8.0 Linux x86_64 AppImage](https://github.com/amosblomqvist/learnharness/releases/tag/v0.8.0) into its private application data and checks its full size and SHA-256 against the [reviewed build catalog](../support/learnharness-builds.json). No ordinary LearnHarness installation is required. Existing 0.7.0 managed profiles stay selected while Sync prepares 0.8.0 separately. The upstream AppImage is not bundled or sent to peers. A separately reviewed 0.6.1 build retains its distinct vault and peer wire format. [Compatibility and upgrade guide](UPSTREAM_COMPATIBILITY.md).

Managed profiles require:

- Btrfs storage for the managed data directory and enough free space for generations and backups.
- Unprivileged user namespaces and existing subordinate UID/GID allocations for the current user, with `newuidmap` and `newgidmap` available.
- `bubblewrap`, util-linux and `btrfs-progs`.
- `xauth` plus rootful Xwayland on Wayland, or Xephyr for an X11 session.

Sync reports a specific managed-launch refusal when a prerequisite is missing. It creates a separate, subordinate-UID-owned vault; it does not select or edit your ordinary LearnHarness profile. The managed 0.7.0/0.8.0 application has network access for its supported providers. Its ChatGPT browser sign-in uses a tightly limited host-browser handoff; upstream LearnHarness handles callback, refresh and logout. API keys and OAuth credentials stay on each device. Real-account sign-in still needs final validation. [Authentication](AUTHENTICATION.md)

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
cargo check --locked -p learnharness-sync
```

The release maintainer builds the signed AppImage, DEB and RPM with `scripts/build-linux-candidates` and protected Tauri updater signing variables. The normal packages contain the native Rust engine and React frontend. They do not contain the private acceptance runner, its test console, Python, Syncthing or an upstream LearnHarness executable. The packages are written beneath `target/release/bundle/`. Use `npm run desktop` for development. [Troubleshooting](TROUBLESHOOTING.md)

## Application updates

The v1 AppImage is signed with the Tauri updater key. A user-owned, writable AppImage can use the in-app signed update flow when a newer release becomes available; the updater checks the signed manifest and verifies the downloaded signature before replacement. The real replacement path remains unverified until a newer signed release exists. DEB, RPM and AUR installations must be updated through their package managers because the installed application is package-owned. `SHA256SUMS` provides an additional download integrity check for every release asset. Never install an update from an unverified LearnHarness Sync source.
