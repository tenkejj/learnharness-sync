# Release checklist

## v1.1.1 managed OAuth browser handoff

- [x] Reproduced the packaged failure: the isolated opener runs as mapped UID 1 and cannot read the host-created mode `600` URL guard.
- [x] Corrected guard readability; synthetic PKCE authorization requests pass through the signed packaged opener and host relay to a disposable HTTPS handler. Unexpected origin and host relay refusal are blocked with sanitized errors; clean managed window close passes. The [final cross-platform CI run](https://github.com/tenkejj/learnharness-sync/actions/runs/49573648501) passed. [Browser handoff evidence](evidence/managed-oauth-handoff-1.1.1.md).
- [x] Signed v1.1.1 AppImage, DEB, RPM, package audit, checksums, production smoke and local AUR recipe checks passed. [Artifact integrity](evidence/release-artifact-integrity-1.1.1.md) · [Package audit](evidence/native-package-audit-1.1.1.json) · [AUR evidence](evidence/aur-package-v1.1.1.md).
- [x] v1.1.1 tag and GitHub prerelease published; all six asset digests and five published checksum entries verified. Fresh public AUR source download passed. The public updater endpoint matches the signed manifest byte for byte. [Artifact integrity](evidence/release-artifact-integrity-1.1.1.md) · [AUR evidence](evidence/aur-package-v1.1.1.md).

Live ChatGPT sign-in, refresh and logout remain unverified. The v1.1.1 tag must retain prerelease status.

## v1.1.0 upstream compatibility release

- [x] Official 0.8.0 AppImage exact size and SHA-256 verified; tracked schema contracts match 0.7.0. [Disposable evidence](evidence/learnharness-080-compatibility-2026-12-14.md).
- [x] Disposable 0.8.0 managed app capture, writer exclusion, recovery and compositor close passed. Private HTTPS download, exact cache selection, 0.7.0→0.8.0 migration, rollback, interrupted-switch recovery and real-app readback passed in separate disposable profiles. No personal data was used.
- [x] Focused Rust core/native/desktop tests, frontend tests, TypeScript build and native clippy passed; the [final cross-platform CI run](https://github.com/tenkejj/learnharness-sync/actions/runs/49405263533) passed. Repository targeted scan and npm audit found no findings; cargo audit found zero vulnerabilities and seven informational warnings.
- [x] Signed v1.1.0 AppImage, DEB, RPM, checksum, package-content and AUR recipe checks. [Artifact integrity](evidence/release-artifact-integrity-1.1.0.md) · [Package audit](evidence/native-package-audit-1.1.0.json) · [AUR evidence](evidence/aur-package-v1.1.0.md).
- [x] v1.1.0 tag and GitHub prerelease published; all six asset digests and five published checksum entries verified. Fresh public AUR source download passed. The public updater endpoint matches the signed manifest byte for byte. [Artifact integrity](evidence/release-artifact-integrity-1.1.0.md) · [AUR evidence](evidence/aur-package-v1.1.0.md).

Live ChatGPT account use, automatic real-data A→B→A on two physical devices, packaged v1.1.0 migration and in-app signed replacement remain unverified. These are not release-pass claims; the tag must retain prerelease status.

## v1.0.1 maintenance release

- [x] Dynamic managed-window resize, maximization and HiDPI on Omarchy/Hyprland passed with synthetic windows; a disposable real LearnHarness 0.7.0 managed window closed cleanly. [Evidence](evidence/managed-window-resize-1.0.1.md).
- [x] Signed v1.0.1 AppImage, DEB, RPM, manifest and checksums built and verified; production smoke and package-content audit passed. [Artifact integrity](evidence/release-artifact-integrity-1.0.1.md).
- [x] v1.0.1 AUR/Omarchy recipe stamped; local source verification, package build, extracted AppImage digest comparison and fresh public-release download passed. [AUR evidence](evidence/aur-package-v1.0.1.md).
- [x] v1.0.1 tag and GitHub prerelease published; all six asset digests and five published checksum entries verified. The public updater endpoint matches the signed v1.0.1 manifest byte for byte. [Artifact integrity](evidence/release-artifact-integrity-1.0.1.md).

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
