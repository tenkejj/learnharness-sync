# LearnHarness Sync v1.0.0

Linux x86_64 v1.0.0-tagged prerelease of the independent, local-first LearnHarness companion. The [GitHub release](https://github.com/tenkejj/learnharness-sync/releases/tag/v1.0.0) provides AppImage, DEB and RPM packages, an AppImage updater signature, an updater manifest and `SHA256SUMS`. LearnHarness itself is a separate, exact-build-verified download.

## What changed

- Automatic bidirectional delivery continues from clean managed LearnHarness captures. Paired devices queue verified revisions while offline and apply them only when their managed writer is closed. The tray and optional login autostart keep Sync available in the background.
- LearnHarness 0.7.0 ChatGPT sign-in opens through a narrowly validated host-browser OAuth handoff. The upstream app owns persistent local authentication, refresh and logout. Provider credentials and settings never enter sync revisions.
- Whole supported file deletions carry explicit, content-bound records from complete captures. Stale or concurrent changes fail closed. A new in-app conflict review presents local and incoming choices for conflicting paths, bound to the reviewed managed generation; backups and transactional Apply remain in force.
- An explicit one-way migration imports supported 0.6.1 data from a read-only Btrfs snapshot into an empty 0.7.0 managed vault after dual-format validation. The original source remains untouched, and device-local credentials are excluded.
- The app offers signed update checks and an explicit install action for user-owned writable AppImages. Tauri verifies the downloaded signature before replacement and binds the advertised version. A real in-app replacement against a newer signed release has not yet been exercised. DEB, RPM and AUR installations update through their package managers. The repository includes a version-pinned Arch Linux and Omarchy `-bin` recipe; an AUR listing is a separate publication step.
- Onboarding, pairing, import, recovery and status screens use clearer actions and error states. [Disposable UI screenshots](evidence/ux/v1-fixture-home.png) show the v1 interface; they are synthetic fixtures, not real-account evidence.

## Validation and limits

The release gate and exact completed checks are recorded in [release readiness](RELEASE_READINESS.md). Live ChatGPT account entitlement, sign-in/refresh/logout and full automatic A→B→A on two physical computers still require owner observation. If those gates remain unverified, the GitHub release is marked **prerelease** despite its v1.0.0 tag.

Nested message, folder and graph entity removals inside a retained file have no safe ancestry tombstone contract yet. They are refused or preserved for review rather than silently propagated. The 0.6.1→0.7.0 migration has a disposable Btrfs transaction test, but packaged 0.7.0 application readback remains outstanding. The reverse migration is refused. Unsupported attachments, arbitrary files, plugins, jobs and unknown durable records stop export or Apply. [Known limitations](KNOWN_LIMITATIONS.md) · [Compatibility](UPSTREAM_COMPATIBILITY.md) · [Security](../SECURITY.md)

## Upgrading

Back up the managed profile and pairing identity, close managed LearnHarness and Sync, then install the new package. Existing device identity, trusted peers and history remain in the established data directory. Keep both qualified upstream AppImages if you use both vaults. LearnHarness Sync is moving to maintenance, bug fixes, upstream compatibility and user adoption after v1.0.0; new upstream builds still require exact-binary qualification.
