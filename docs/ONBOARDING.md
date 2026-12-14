# Bring existing LearnHarness data into Sync

Import is an explicit, one-time operation for supported LearnHarness 0.6.1, 0.7.0 or 0.8.0 conversations and knowledge graph records. It reads a user-selected **read-only Btrfs snapshot** of a cleanly closed ordinary profile and writes only to an empty managed vault of the same qualified version. The separate one-way 0.6.1→0.7.0 migration is described below; managed 0.7.0→0.8.0 upgrades use Sync's own immutable vault and separate upgrade control. Your original profile stays in its original location and is never edited by Sync.

## Before import

1. Meet the managed prerequisites in [Install](INSTALL.md). Sync downloads and verifies its own reviewed AppImage; check the selected version in the LearnHarness workspace. An existing pinned 0.7.0 profile remains selected until you choose its upgrade.
2. Close the ordinary LearnHarness application completely. Make a read-only Btrfs snapshot of its profile using your own backup workflow. Keep the original profile and the snapshot. Sync does not select a personal profile automatically or create a snapshot from a live source.
3. In Sync, open **LearnHarness → Open managed LearnHarness** once, then close it normally. This prepares a separate managed destination. Leave that destination empty before import.

## Import

1. Expand **Import conversations from an existing profile** in the LearnHarness workspace.
2. Enter the absolute path to the read-only snapshot root. Confirm that the source was closed and that its LearnHarness version matches the verified AppImage selected by Sync. Shared chat and graph schemas do not themselves prove the source executable version, so you must check the version yourself.
3. Sync checks the snapshot’s read-only status and full supported inventory. Unsupported files or records, an occupied managed destination, or a writable source stop the operation. Do not remove unsupported records to force a pass.
4. If accepted, Sync makes an independent destination backup and stages the supported data in the managed vault. Open managed LearnHarness and close it normally. Only application readback completes the import.

Credentials, device settings, caches and logs are not imported or synchronized. Sign in to ChatGPT or configure an API-key provider separately inside the managed LearnHarness window on each computer. The pinned 0.7.0 build opens ChatGPT authorization in your browser and receives its callback on device loopback; Sync does not store or transfer provider credentials. Import does not join 0.6.1 and 0.7.0 vaults, and it does not copy arbitrary attachments or plugins. [Authentication](AUTHENTICATION.md) · [Compatibility](UPSTREAM_COMPATIBILITY.md)

If import refuses, keep the source snapshot and original profile. **Settings → Advanced → Check a LearnHarness backup** can show aggregate parser counts for a supported read-only snapshot, but a passing inspection is not an import authorization or a version guarantee. [Troubleshooting](TROUBLESHOOTING.md)

## Move a qualified 0.6.1 vault to 0.7.0

In the managed 0.7.0 import form, choose **0.6.1 — migrate to 0.7.0** as the snapshot version when the source is a cleanly closed, read-only Btrfs snapshot from the exact reviewed 0.6.1 build. The 0.7.0 managed destination must be empty and its exact AppImage must be verified. Sync validates both source and destination formats, stages a transactional destination backup and imports supported conversation and graph records. Keep the 0.6.1 vault and snapshot until the 0.7.0 application reopens and readback verifies the result. Provider credentials and settings remain device-local; sign in separately in 0.7.0. Queued peer revisions keep their old wire format and do not migrate automatically. A 0.7.0→0.6.1 downgrade is refused. [Compatibility and current validation limit](UPSTREAM_COMPATIBILITY.md)
