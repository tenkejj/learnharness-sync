# v1.0.0 release checklist

This checklist records v1 source and package evidence without promoting owner-only checks to passed status. The final artifact audit and GitHub asset digests must be recorded before checking publication items.

- [x] Latest main after v0.3.0-beta.1 is the base of this work.
- [x] v1 source adds in-app path conflict review, explicit one-way migration, and a signed AppImage updater configuration.
- [x] Focused disposable conflict-choice, exact-parent deletion, reconnect backlog and Btrfs Apply/backup/recovery checks passed. The Btrfs fixture left only disposable subvolumes in ignored `target/` after a cleanup permission error.
- [x] The updater key is private; only the public key is committed. A disposable signed payload verified and a modified payload was rejected.
- [x] Rust dependency audit reports zero vulnerabilities after removing the updater ZIP feature and patching `serde_json`; four pre-existing informational warnings remain documented in release readiness.
- [x] Final v1 AppImage, DEB and RPM built and audited; signed AppImage, manifest and all five checksum entries match. [Artifact integrity](evidence/release-artifact-integrity-1.0.0.md) · [Package audit](evidence/native-package-audit-1.0.0.json).
- [x] AUR/Omarchy recipe stamped with the final AppImage digest; local source verification, package build and package-contained AppImage hash check passed. [Evidence](evidence/aur-package-v1.0.0.md). Remote source verification follows GitHub asset publication.
- [ ] v1 tag, release assets and GitHub digests verified. The release must be marked prerelease while real-account or physical-device gates remain false.
- [ ] Public updater endpoint `updates/latest.json` pushed only after its signed GitHub asset exists.

**Outstanding owner observations:** live ChatGPT sign-in/refresh/logout and provider entitlement; automatic real-data A→B→A on two physical computers; physical compositor interruption. Nested entity tombstones, packaged migration application readback and a real in-app signed replacement remain unqualified. [Release readiness](RELEASE_READINESS.md) · [Known limitations](KNOWN_LIMITATIONS.md)
