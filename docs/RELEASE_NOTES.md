# LearnHarness Sync v1.0.1

Linux x86_64 maintenance prerelease. This patch fixes the managed LearnHarness window leaving a black area when its rootful Xwayland surface is resized or maximized on Omarchy/Hyprland. The release includes AppImage, DEB and RPM packages, an AppImage updater signature, an updater manifest and `SHA256SUMS`.

## Fix

The rootful Xwayland geometry is now only an initial size. A small host-side X11 controller fits the visible LearnHarness main window to the private X root as the compositor changes it. Transient dialogs keep their own size. Rootful Xwayland uses its HiDPI mode, and Xephyr's fallback screen is resizable. The managed application's filesystem, process, display authentication and credential isolation remain in place. The controller stops with the managed session.

The [synthetic Omarchy regression](evidence/managed-window-resize-1.0.1.md) covered floating resize and maximization on a 1.25-scale output. A disposable managed LearnHarness 0.7.0 launch closed through Hyprland and saved cleanly. The Btrfs test runner could not remove its synthetic mapped-UID subvolume afterward; no personal LearnHarness data was used.

## Validation and limits

This is a maintenance fix on top of v1.0.0. [Release readiness](RELEASE_READINESS.md) retains the prior security and data-integrity evidence and lists the remaining owner-only gates. Live ChatGPT account sign-in and full automatic synchronization across two physical computers remain unverified, so this GitHub release is marked **prerelease** despite its v1.0.1 tag. Nested entity tombstones, packaged migration readback and an actual in-app replacement with a newer signed release also remain outstanding. See [known limitations](KNOWN_LIMITATIONS.md).

## Upgrading

Close managed LearnHarness and Sync before installing the new package. Preserve the existing managed profile and pairing identity. DEB, RPM and AUR installations update through their package managers; a writable user-owned AppImage can use the signed in-app updater. The independent LearnHarness 0.7.0 AppImage remains a separate, exact-build-verified download.
