# Release checklist

## v1.0.1 maintenance release

- [x] Dynamic managed-window resize, maximization and HiDPI on Omarchy/Hyprland passed with synthetic windows; a disposable real LearnHarness 0.7.0 managed window closed cleanly. [Evidence](evidence/managed-window-resize-1.0.1.md).
- [x] Signed v1.0.1 AppImage, DEB, RPM, manifest and checksums built and verified; production smoke and package-content audit passed. [Artifact integrity](evidence/release-artifact-integrity-1.0.1.md).
- [x] v1.0.1 AUR/Omarchy recipe stamped; local source verification, package build, extracted AppImage digest comparison and fresh public-release download passed. [AUR evidence](evidence/aur-package-v1.0.1.md).
- [x] v1.0.1 tag and GitHub prerelease published; all six asset digests and five published checksum entries verified. The updater manifest is staged for `main` and its public endpoint will be checked after push. [Artifact integrity](evidence/release-artifact-integrity-1.0.1.md).

## v1.0.0 release

This checklist records v1 source, package and publication evidence without promoting outstanding checks to passed status.

- [x] Latest main after v0.3.0-beta.1 is the base of this work.
- [x] v1 source adds in-app path conflict review, explicit one-way migration, and a signed AppImage updater configuration.
- [x] Focused disposable conflict-choice, exact-parent deletion, reconnect backlog and Btrfs Apply/backup/recovery checks passed. The Btrfs fixture left only disposable subvolumes in ignored `target/` after a cleanup permission error.
- [x] The updater key is private; only the public key is committed. A disposable signed payload verified and a modified payload was rejected.
- [x] Rust dependency audit reports zero vulnerabilities after removing the updater ZIP feature and patching `serde_json`; four pre-existing informational warnings remain documented in release readiness.
- [x] Final v1 AppImage, DEB and RPM built and audited; signed AppImage, manifest and all five checksum entries match. [Artifact integrity](evidence/release-artifact-integrity-1.0.0.md) · [Package audit](evidence/native-package-audit-1.0.0.json).
- [x] AUR/Omarchy recipe stamped with the final AppImage digest; local package build and package-contained AppImage hash check passed. A fresh remote `makepkg --verifysource` download also matched all four source hashes after publication. [Evidence](evidence/aur-package-v1.0.0.md).
- [x] Commit `4af7ecb` and tag `v1.0.0` were pushed. The [GitHub release](https://github.com/tenkejj/learnharness-sync/releases/tag/v1.0.0) is marked prerelease; all six GitHub asset digests match the local release files. [Artifact integrity](evidence/release-artifact-integrity-1.0.0.md).
- [x] Public updater endpoint `updates/latest.json` was added after the signed GitHub asset existed.

**Outstanding owner observations:** live ChatGPT sign-in/refresh/logout and provider entitlement; automatic real-data A→B→A on two physical computers; physical compositor interruption. Nested entity tombstones, packaged migration application readback and a real in-app signed replacement remain unqualified. [Release readiness](RELEASE_READINESS.md) · [Known limitations](KNOWN_LIMITATIONS.md)
