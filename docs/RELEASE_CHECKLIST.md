# v0.2.0-alpha.1 release checklist

This checklist records the public alpha boundary. Physical reverse readback and
the physical compositor interruption check continue during real-world use;
neither is a passed release test.

- [x] Writer exclusion, pinned LearnHarness 0.6.1/0.7.0 executables, explicit
  consent, quarantine, independent backup and readback remain enforced.
- [x] Disposable 0.7.0 API-key provider flow created, reopened and extended a
  conversation. The synthetic credential stayed local and was absent from the
  export. Browser-based OAuth and personal external accounts were not tested.
- [x] Explicit import from a read-only Btrfs snapshot passed a synthetic
  conversation and graph test; source bytes were unchanged and occupied
  destinations were refused. Matching source version remains the user's
  declaration.
- [x] Locked dependency audit reported zero vulnerabilities. The GLib
  informational advisory and the limits of the code-path review are recorded
  in [dependency evidence](evidence/dependency-audit-2026-12-02.md).
- [x] Third-party versions, licenses, available notices and a corresponding
  source offer are prepared for inclusion in the installers.
- [x] Native, frontend and Python regressions passed on the release source.
- [x] Final AppImage, DEB and RPM were built, extracted, checked for notices,
  private artifacts and credentials, and their checksums generated.
- [x] Public AppImage smoke and installer qualification passed on the final
  artifacts.
- [x] Git tag, [GitHub public prerelease](https://github.com/tenkejj/learnharness-sync/releases/tag/v0.2.0-alpha.1) and binary/checksum uploads are verified. GitHub reports a non-draft prerelease, and its asset digests match the local audited files.

[Release readiness](RELEASE_READINESS.md) · [Known limitations](KNOWN_LIMITATIONS.md)
