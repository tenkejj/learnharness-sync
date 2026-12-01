# v0.2.0-alpha.1 release readiness

This document separates the public alpha shipping checks from physical validation that continues during use. A checked build or disposable test does not imply a physical result.

| Area | Evidence and status |
|---|---|
| Physical LAN pairing and synthetic transfer | The owner reported pairing and synthetic synchronization in both directions on two computers. [Owner report](evidence/physical-synthetic-owner-report.md) |
| Physical LearnHarness 0.7.0 A→B | The owner observed four real messages and a folder on the second computer after Apply. Managed-window closure blocked automated completion. [Owner report](evidence/physical-070-owner-report-2026-12-01.md) |
| Physical LearnHarness 0.7.0 B→A and compositor interruption | **Outstanding during alpha use.** Neither is represented as passed. A disposable Hyprland close regression passed after the fix, but it does not replace the physical check. |
| Disposable packaged A→B→A | The prior pinned-build package passed local application readback on one host. The public alpha source changes require their own essential regression and packaging checks before publication. [Packaged evidence](evidence/packaged-real-roundtrip-2026-11-25.md) |
| Online provider flow | The managed launcher and parser now support a reviewed provider allowlist with device-local settings. The alpha gate is a disposable provider-flow regression, not a claim that personal external-account sign-in was tested. |
| Existing-profile import | Explicit read-only snapshot import into an empty managed vault requires a closed source, backed-up destination and application readback. The source-version match remains a user declaration because the 0.6.1 and 0.7.0 persisted schemas cannot prove it. |
| Packaging and legal | Public AppImage, DEB and RPM must have exact checksums, dependency notices, corresponding-source availability, private-artifact exclusion and final release checks recorded before upload. See [notices](../NOTICE) and [release checklist](RELEASE_CHECKLIST.md). |

The upstream LearnHarness AppImage is not redistributed. The ordinary personal profile is never automatically opened, adopted or changed. The sync wire excludes credentials, settings, caches and logs. Unknown durable records and unsafe merges are refused. [Compatibility matrix](UPSTREAM_COMPATIBILITY.md) · [Known limitations](KNOWN_LIMITATIONS.md)

## Evidence discipline

The owner’s physical observation, disposable one-host package tests and current source tests are different kinds of evidence. Release notes must name each one accurately. The two-computer real-data reverse path and physical closure check remain open during real-world alpha use; the project will record the eventual results without retroactively marking them passed for this release.
