# LearnHarness Sync 0.2.0-alpha.1 experimental source

LearnHarness Sync is an independent, unofficial companion application for LearnHarness. It is not affiliated with or endorsed by the LearnHarness developers.

This source candidate includes a Linux-only managed launcher for the pinned LearnHarness 0.6.1 and 0.7.0 x86_64 AppImages. Each version has a separate offline profile owned by a subordinate UID. The launcher gives the application a private display, network, PID namespace, HOME and XDG directories, and saves each clean exit as a read-only Btrfs generation. Interrupted sessions require explicit recovery.

The existing native store remains at its established internal Linux path. Package upgrade tests verify that the device identity, peer trust, immutable objects, manifests, ledger and backups survive the new display name and bundle identifier.

The desktop supports authenticated LAN pairing, encrypted transfers of the narrow supported LearnHarness 0.6.1 and 0.7.0 record subsets, quarantine on receipt, explicit consent before managed-profile Apply, independent backups and application readback. The ordinary personal LearnHarness profile is never opened or modified by synchronization. The exact packaged acceptance evidence and limits are recorded in [PRODUCTION_SYNC_ACCEPTANCE.md](PRODUCTION_SYNC_ACCEPTANCE.md) and [0.7.0 qualification](evidence/learnharness-070-compatibility-2026-11-25.md).

The packaged acceptance suite used two independent LearnHarness Sync peers and real LearnHarness 0.6.1 instances on disposable managed profiles. It verified A → B → A content and graph readback, concurrent-writer refusal, injected storage-full handling, helper SIGKILL after the durable generation switch, explicit recovery, and successful retry. This remains experimental: local packaged peers do not replace acceptance on two physical computers or actual power-loss testing.

Binary publication remains blocked. The owner observed A→B 0.7.0 content in the real application on a second physical computer, but Hyprland Super+W closure entered recovery before automated verification, and B→A remains unverified. Provider authentication, ordinary model conversations and a safe existing-user import are not yet supported. Dependency security disposition, corresponding-source and license-notice review also remain open. No installer is offered as a public release.

[Managed launcher and integration boundaries](MANAGED_LINUX.md) · [Release gates](RELEASE_READINESS.md) · [Physical acceptance procedure](TWO_DEVICE_ACCEPTANCE.md)
