# Rebuilt private physical-070 candidate, 2026-12-01

This is a **private acceptance handoff**, not a public release or a physical acceptance result. The original `build/physical-070/` bundle and retained foxhound/sheikah profiles were not changed.

The new bundle is `build/physical-070-fixed/` and contains the ordinary AppImage, the feature-enabled `PRIVATE-ACCEPTANCE` AppImage, the exact reviewed LearnHarness 0.7.0 AppImage, the private runner, the reviewed build catalog and `SHA256SUMS`. The SHA-256 of `SHA256SUMS` is:

```text
83821022fb43f61b178cd8a1f12d524b484d0a29d6ac35983579dd58b40f2d7f
```

`sha256sum -c SHA256SUMS` passed for all five content files. The ordinary AppImage digest is `a493ac73f1c2e4816606c4af4832a9d3f834c90f99df32440d1b30b70c11465c`; the private acceptance AppImage digest is `17c18740dc271b420308ad5582c0be14802e6ba867f928dbfdca461bb7af5219`. They are distinct. The official LearnHarness image digest remained `772b5e04d380cbe8a72a75dbff269aeb6a47f4d4452711b1da8059a872067613`.

The runner's `rebind` operation passed an isolated real-binary probe: the ordinary AppImage refused its private console and the feature-enabled AppImage accepted a clean shutdown inside a fresh temporary HOME/XDG pair. The runner itself is `3dc11789450f0d27240972779069ceacd202fadd07af715f205bb998bf37f1fd` (SHA-256).

The rebuilt ordinary AppImage passed the full disposable 0.7.0 managed-launcher test on Hyprland: real application probe and snapshot, WebView IPC, writer refusal, interrupted helper recovery, supervisor kill recovery, Xwayland SIGKILL recovery, compositor-close save and reopen. A first focused close run had an uncertain helper response despite a saved vault state; a repeat focused run and the full packaged run passed. That intermittent result remains a reason to require the owner's exact physical continuation before clearing the closure gate. The extracted AppImage, DEB and RPM passed the [targeted artifact scan](linux-candidate-artifact-audit-2026-12-01.json). This does not certify third-party notices, provider authentication, import or physical B→A.

The release collector refuses any directory containing `PRIVATE-ACCEPTANCE` and probes an ordinary AppImage for absence of the private peer console. The public release gate is still false.
