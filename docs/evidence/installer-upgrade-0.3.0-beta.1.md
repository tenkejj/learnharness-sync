# Linux installer upgrade qualification, v0.3.0-beta.1

Two disposable distribution-root overlays exercised package-manager upgrades from public v0.2.0-alpha.1 packages to the v0.3.0-beta.1 DEB and RPM. The fixture started with an alpha-format `devices.json` and invented paired identities, ledger, objects, manifests and independent backups. No personal Sync or LearnHarness profile was used.

- Ubuntu 24.04.5: `apt-get install /current.deb` resolved the new tray dependencies (`libayatana-appindicator3-1` and its runtime libraries), upgraded the package, opened the GUI and passed installed WebKit/native smoke. The prior identity, trusted peer, history objects, manifests and backups matched byte-for-byte; the settings record preserved its prior fields with the new `automatic_sync` default added.
- Fedora 44: `dnf install /current.rpm` resolved `libayatana-appindicator3.so.1`, upgraded the package, opened the GUI and passed installed WebKit/native smoke. The same profile/history checks passed, and the previous legacy binary ownership was replaced.
- Reinstalling the current package retained the data in both overlays. The package checks used the actual distribution package managers because the new tray library is a declared dependency and the isolated roots did not have it preinstalled.

Earlier attempts used a fixture written with the new settings field and low-level `dpkg`/`rpm` installation without dependency resolution. They correctly failed, prompting the alpha-format fixture and real package-manager upgrade path. The final DEB and RPM checks exited successfully. These one-host overlays do not qualify every Linux distribution or a live owner's profile.
