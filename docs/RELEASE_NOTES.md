# LearnHarness Sync v0.2.0-alpha.1

Public Linux x86_64 prerelease of an unofficial, independent LearnHarness companion. Download the AppImage, DEB or RPM with `SHA256SUMS` from the [release page](https://github.com/tenkejj/learnharness-sync/releases/tag/v0.2.0-alpha.1). The upstream LearnHarness AppImage is a separate download and is not included.

## What is usable

- Pair two computers on a reachable IPv4 LAN, verify the full eight-group string on both screens, and exchange authenticated, encrypted revisions.
- Use a separate managed LearnHarness 0.7.0 workspace with persistent text conversations from the supported API-key provider allowlist or a custom endpoint. The legacy 0.6.1 workspace retains its reviewed offline test-model contract. Credentials and settings remain on each device and never enter the sync wire. Browser-based OAuth is not qualified.
- Explicitly import supported conversations and graph records from a user-selected read-only Btrfs snapshot of a cleanly closed existing profile into an empty managed vault. The original profile remains untouched. The source must be from the same supported LearnHarness version as the selected managed AppImage; persisted chat and graph schemas cannot prove the source version automatically.
- Send a verified managed revision, review it in quarantine on the receiver, explicitly Apply with an independent backup, and reopen LearnHarness for application readback. Divergent history is preserved and unsafe merges are refused.
- Recover a managed session after an interrupted close while retaining the interrupted tree and sealed generations.

## Installation and boundaries

Linux x86_64 managed use requires Btrfs, subordinate UID/GID mappings, user namespaces, bubblewrap, `newuidmap`/`newgidmap`, util-linux and display helpers. Only exact reviewed LearnHarness AppImages are launched. LearnHarness 0.6.1 and 0.7.0 have separate vaults and peer formats; there is no cross-version Apply or in-place upgrade. Attachments, jobs, plugins, arbitrary files and unknown records are refused. Deletions do not propagate. There is no background daemon, relay, at-rest encryption or automatic conflict winner. [Install](INSTALL.md) · [Compatibility](UPSTREAM_COMPATIBILITY.md) · [Known limitations](KNOWN_LIMITATIONS.md)

## Validation status

The owner previously observed real LearnHarness 0.7.0 messages and a folder after A→B Apply between two physical computers. Physical B→A real-data readback and physical compositor interruption validation remain outstanding for alpha use. A prior local packaged A→B→A disposable run and the owner’s bidirectional synthetic LAN result are separate evidence. The final public AppImage passed disposable managed launch, capture and recovery checks. The final DEB and RPM passed isolated installation and upgrade checks. The release’s automated results are recorded in [release readiness](RELEASE_READINESS.md); the disposable synthetic-key provider check does not claim that personal external-account authentication was exercised.

Do not post personal transcripts, device keys or provider credentials in issue reports. [Troubleshooting](TROUBLESHOOTING.md) · [Security reporting](../SECURITY.md) · [License and notices](../NOTICE)
