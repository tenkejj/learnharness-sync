# LearnHarness Sync v1.1.0

Linux x86_64 prerelease. This release adds a managed upstream version service and exact-binary LearnHarness 0.8.0 support. Sync downloads reviewed upstream AppImages into its own private cache, verifies the full size and SHA-256, and no longer requires a separate ordinary LearnHarness installation.

The 0.7.0 and 0.8.0 builds use the same validated chat, graph and folder schema and share one strict peer wire format. Their executables and Btrfs vaults remain separate. Existing 0.7.0 users stay on their working build while Sync prepares 0.8.0. An explicit upgrade copies supported records through the transactional import path, retains the original vault and binary, and requires managed-app readback. An interrupted upgrade restores the previous selection; the workspace offers a return action. Credentials, provider settings and ordinary profiles are never copied or synchronized. [Compatibility and recovery](UPSTREAM_COMPATIBILITY.md) · [Disposable evidence](evidence/learnharness-080-compatibility-2026-12-14.md)

The upstream monitor now checks daily and prepares a draft compatibility pull request when official release metadata, tracked source contracts, isolated extraction and strict parser checks pass. An unknown executable remains untrusted until the candidate receives a reviewed catalog entry in a Sync release. The UI shows the selected and latest qualified upstream versions and the retained prior version.

The v1.0.1 managed-window resize, signed update, process isolation, writer exclusion, conflict handling and offline retry paths remain in place. This release includes signed AppImage, DEB and RPM packages plus checksums. DEB, RPM and AUR installations update through their package managers; writable AppImages use the signed Sync updater.

**Open validation gates:** live ChatGPT sign-in, refresh and logout; automatic real-data A→B→A on two physical computers; packaged 1.1.0 migration readback and in-app signed replacement. This GitHub release remains a **prerelease** despite its v1.1.0 tag. Disposable one-host tests do not clear those gates. [Release readiness](RELEASE_READINESS.md)
