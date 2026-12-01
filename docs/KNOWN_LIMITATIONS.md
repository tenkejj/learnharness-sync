# Known limitations of v0.2.0-alpha.1

This is a usable Linux alpha with a deliberately strict data contract. Keep a separate backup of important LearnHarness data and read the status after each Apply.

## Compatibility

- Linux x86_64 is packaged. Windows, macOS, other CPU architectures, and unreviewed LearnHarness builds have no installer or managed-profile support.
- LearnHarness 0.6.1 and 0.7.0 use separate vaults and peer formats. Cross-version Apply and in-place vault upgrades are refused. Import requires a read-only Btrfs snapshot of a profile from the same supported version as the managed AppImage and an empty managed vault. The on-disk chat and graph schemas alone cannot prove the source version, so the user must verify it.
- Online provider records are supported only in the reviewed 0.7.0 managed profile and only for the allowlisted text conversation formats in the [compatibility matrix](UPSTREAM_COMPATIBILITY.md). The 0.6.1 contract remains the earlier offline test-model subset. Supported graph records, provenance, layout, and 0.7.0 folder placements can be exchanged. Attachments, arbitrary imported files, jobs, plugins, unknown records and unsupported graph histories cause refusal. Text that users type into a message is still message content.
- Deleting a conversation in one managed profile does not delete it on another computer. Divergent edits can preserve both branches and require review; there is no automatic conflict winner.

## Everyday operation

- Both LearnHarness Sync applications must be open for transfer on a reachable IPv4 LAN. There is no background daemon, cloud relay, or internet peer traversal. The managed LearnHarness window must close cleanly before capture or Apply.
- AI provider credentials and settings are configured separately on each computer. They are excluded from the synchronization contract. API-key providers and custom endpoints have a disposable provider-flow regression; browser-based OAuth sign-in has not been qualified. The managed LearnHarness application has host network access for provider calls, including potential access to LAN and localhost services; it is not an egress sandbox.
- An incoming verified transfer is quarantined. You must authorize Apply on the receiver, then reopen and cleanly close LearnHarness for application readback. A connected peer or a durable transfer receipt alone does not mean conversations are current in the application.
- Managed Btrfs generations and independent backups consume space. There is no automatic history pruning or at-rest encryption. The native object store is capped at 1 GiB.

## Validation still outstanding

The owner demonstrated real LearnHarness 0.7.0 data transfer and display readback on two physical computers. The reverse real-data path and physical interruption scenarios remain outstanding for real-world alpha use. Local packaged A→B→A tests on disposable profiles are separate evidence and do not close these physical checks. Live provider sign-in with personal credentials has not been run as part of automated release testing. [Release readiness](RELEASE_READINESS.md) · [Physical owner report](evidence/physical-070-owner-report-2026-12-01.md)
