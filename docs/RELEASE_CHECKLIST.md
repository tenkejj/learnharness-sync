# v0.3.0-beta.1 release checklist

This checklist records source and package evidence for this prerelease. It does not mark real-account or physical-device checks as passed.

- [x] Exact LearnHarness 0.6.1/0.7.0 build verification, writer exclusion, quarantine, backup, generation switching and recovery remain enforced.
- [x] Automated tests cover the OAuth browser URL guard, supported ChatGPT text shapes, authenticated native transfer, merge ordering, folder placement, exact-parent deletion refusal and source-preserving import behavior.
- [x] Source checks passed: 44 core/native Rust tests, 85 Python tests, 23 frontend tests and 10 browser UI tests. Rust formatting, native and desktop Clippy passed.
- [x] The production AppImage, DEB and RPM were built for Linux x86_64. The AppImage passed its isolated native smoke test; all three packages passed the targeted extracted-file and credential scan and SHA-256 verification. Notices cover the locked Rust/npm graph and AppImage native package inventory.
- [x] A disposable packaged automatic B→A managed follow-up passed authenticated delivery, idle Apply and application readback. The longer manual QA run recorded a transient display failure, recovery, ENOSPC and interrupted Apply. Full automatic A→B→A remains outstanding.
- [x] DEB and RPM package-manager upgrades from public alpha passed in disposable Ubuntu/Fedora roots, preserving pairing identity, settings and history. The new tray dependency was resolved by apt/dnf.
- [x] Repository private-data scan, dependency audits and final frontend/browser checks passed.
- [x] Public prerelease gate passed on the final source and artifacts. Outstanding stable-release gates remain false.
- [x] Commit `ee04d91` and tag `v0.3.0-beta.1` were pushed. The [GitHub prerelease](https://github.com/tenkejj/learnharness-sync/releases/tag/v0.3.0-beta.1) contains the AppImage, DEB, RPM and `SHA256SUMS`; all four GitHub asset digests match the local release files.

**Outstanding beyond this beta:** live ChatGPT sign-in/refresh/logout and provider entitlement; automatic real-data A→B→A on two physical computers; physical compositor interruption. These are final owner checks, not inferred from disposable tests. [Release readiness](RELEASE_READINESS.md) · [Known limitations](KNOWN_LIMITATIONS.md)
