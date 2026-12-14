# LearnHarness Sync v1.1.1

Linux x86_64 prerelease. This maintenance release fixes the managed LearnHarness 0.8.0 ChatGPT browser handoff on Omarchy/Hyprland. The isolated `xdg-open` can now read its strict OAuth URL guard; the host relay acknowledges browser launch results and reports sanitized, actionable failures. The bridge still permits only the reviewed ChatGPT authorization URL shape, PKCE S256 and a loopback callback.

The fix was exercised through a packaged managed session with synthetic authorization requests and a disposable host browser handler. An unexpected origin was blocked without opening a browser, and a host-side refusal returned a sanitized error. No personal LearnHarness profile or credentials were used. [Browser handoff evidence](evidence/managed-oauth-handoff-1.1.1.md)

The v1.1.0 upstream version management, exact-binary verification, process isolation, credential boundaries, safe migration and rollback remain in place. This release includes signed AppImage, DEB and RPM packages plus checksums. DEB, RPM and AUR installations update through their package managers; writable AppImages use the signed Sync updater.

**Open validation gates:** live ChatGPT sign-in, refresh and logout; automatic real-data A→B→A on two physical computers; packaged migration readback and in-app signed replacement. This GitHub release remains a **prerelease** despite its v1.1.1 tag. Synthetic browser handoff does not establish a successful live sign-in. [Release readiness](RELEASE_READINESS.md)
