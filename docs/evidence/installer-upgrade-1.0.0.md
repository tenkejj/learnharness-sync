# Disposable Linux installer upgrade qualification, v1.0.0

Two independent disposable distribution-root overlays exercised package-manager upgrades from public v0.3.0-beta.1 to production v1.0.0. The seed used invented device identity, trust, ledger, objects, manifests and independent backups; no personal LearnHarness or Sync profile was opened.

| Overlay | Procedure | Result |
|---|---|---|
| Ubuntu | `apt-get --no-install-recommends` installed the beta DEB, opened its GUI, upgraded to the v1 DEB, opened the installed v1 GUI, reinstalled v1 and ran installed `--smoke-test`. | Passed; identity, trusted peer, ledger, objects, manifests and backups remained byte-for-byte identical. The older `automatic_sync` settings shape migrated without losing the device record. |
| Fedora | `dnf` installed the beta RPM, opened its GUI, upgraded to the v1 RPM, opened the installed v1 GUI, reinstalled v1 and ran installed `--smoke-test`. | Passed; the same private state files remained byte-for-byte identical and no extra profile was adopted. |

Initial fixture runs attempted direct `dpkg -i` and `rpm -Uvh` for the beta packages and stopped because the disposable roots lacked a required `libayatana` dependency. The test fixture was corrected to install both beta and v1 packages through `apt-get` or `dnf`, so dependencies were resolved as they would be for package-manager installation. Those initial fixture failures were not counted as product passes. The passing runs used the corrected fixture in [`tests/package-reinstall`](../../tests/package-reinstall).

These are disposable overlay and installed-GUI checks. They do not prove an owner machine upgrade, a real ChatGPT account or two physical devices.
