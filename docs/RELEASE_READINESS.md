# v0.2.0-alpha.1 release readiness

This document separates the public alpha shipping checks from physical validation that continues during use. A checked build or disposable test does not imply a physical result.

| Area | Evidence and status |
|---|---|
| Physical LAN pairing and synthetic transfer | The owner reported pairing and synthetic synchronization in both directions on two computers. [Owner report](evidence/physical-synthetic-owner-report.md) |
| Physical LearnHarness 0.7.0 A→B | The owner observed four real messages and a folder on the second computer after Apply. Managed-window closure blocked automated completion. [Owner report](evidence/physical-070-owner-report-2026-12-01.md) |
| Physical LearnHarness 0.7.0 B→A and compositor interruption | **Outstanding during alpha use.** Neither is represented as passed. A disposable Hyprland close regression passed after the fix, but it does not replace the physical check. |
| Disposable packaged A→B→A | The prior pinned-build package passed local application readback on one host. The final public AppImage also passed the disposable 0.7.0 managed launcher, snapshot, writer refusal, restart and interruption recovery regression. Neither result substitutes for physical B→A. [Earlier packaged evidence](evidence/packaged-real-roundtrip-2026-11-25.md) |
| Online provider flow | A disposable external loopback provider requiring a synthetic bearer key created a 0.7.0 conversation, then reopened and extended it with the key retained locally. Captured export omitted the key and auth/settings paths. Personal external accounts and browser OAuth were not tested. |
| Existing-profile import | A real Btrfs read-only synthetic snapshot containing supported conversation and graph records was imported into an empty managed vault; source bytes were unchanged, an occupied destination was refused, and the destination entered backed-up readback. The source-version match remains a user declaration because the 0.6.1 and 0.7.0 persisted schemas cannot prove it. |
| Packaging and legal | The final AppImage, DEB and RPM built and passed extracted-artifact scans. The 197 AppImage ELF files matched 105 native package versions in the bundled notice manifest, with no unmatched library. A source offer and available license texts are in all three packages. The DEB and RPM installed, launched and preserved identity/history across an upgrade in disposable Ubuntu 24.04.5 and Fedora 44 roots. [Final package audit](evidence/native-package-audit-2026-12-02.json) · [Notices](../NOTICE) |

The upstream LearnHarness AppImage is not redistributed. The ordinary personal profile is never automatically opened, adopted or changed. The sync wire excludes credentials, settings, caches and logs. Unknown durable records and unsafe merges are refused. [Compatibility matrix](UPSTREAM_COMPATIBILITY.md) · [Known limitations](KNOWN_LIMITATIONS.md)

## Final source and installer checks

On the release source, 41 Rust tests, 22 frontend tests, 10 UI tests and 82
Python tests passed. `cargo fmt --check`, frontend lint/format/build, the
repository private-data scan, `npm audit` and `cargo audit` completed. Both
audits reported zero vulnerabilities; the RustSec informational warnings and
the GLib code-path review remain documented separately. The public AppImage
passed its native WebKit smoke and the full disposable 0.7.0 managed launcher
regression. Its test-only acceptance console was absent. The DEB and RPM
upgrade/install regressions passed on the final artifacts. See the [package
audit](evidence/native-package-audit-2026-12-02.json), [ELF
inventory](evidence/linux-candidate-elf-inventory.json), [dependency
review](evidence/dependency-audit-2026-12-02.md) and [release
checklist](RELEASE_CHECKLIST.md).

## Evidence discipline

The owner’s physical observation, disposable one-host package tests and current source tests are different kinds of evidence. Release notes must name each one accurately. The two-computer real-data reverse path and physical closure check remain open during real-world alpha use; the project will record the eventual results without retroactively marking them passed for this release.
