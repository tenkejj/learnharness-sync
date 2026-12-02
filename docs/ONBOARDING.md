# Bring existing LearnHarness data into Sync

Import is an explicit, one-time operation for supported LearnHarness 0.6.1 or 0.7.0 conversations and knowledge graph records. It reads a user-selected **read-only Btrfs snapshot** of a cleanly closed ordinary profile and writes only to an empty managed vault of the same version. Your original profile stays in its original location and is never edited by Sync.

## Before import

1. Install an exact reviewed LearnHarness 0.7.0 or 0.6.1 AppImage and meet the managed prerequisites in [Install](INSTALL.md). Check which build Sync selected; 0.7.0 takes priority when both are installed.
2. Close the ordinary LearnHarness application completely. Make a read-only Btrfs snapshot of its profile using your own backup workflow. Keep the original profile and the snapshot. Sync does not select a personal profile automatically or create a snapshot from a live source.
3. In Sync, open **LearnHarness → Open managed LearnHarness** once, then close it normally. This prepares a separate managed destination. Leave that destination empty before import.

## Import

1. Expand **Import conversations from an existing profile** in the LearnHarness workspace.
2. Enter the absolute path to the read-only snapshot root. Confirm that the source was closed and that its LearnHarness version matches the verified AppImage selected by Sync. The 0.6.1 and 0.7.0 chat and graph schemas do not themselves prove the source version, so you must check the version yourself.
3. Sync checks the snapshot’s read-only status and full supported inventory. Unsupported files or records, an occupied managed destination, or a writable source stop the operation. Do not remove unsupported records to force a pass.
4. If accepted, Sync makes an independent destination backup and stages the supported data in the managed vault. Open managed LearnHarness and close it normally. Only application readback completes the import.

Credentials, device settings, caches and logs are not imported or synchronized. Sign in to ChatGPT or configure an API-key provider separately inside the managed LearnHarness window on each computer. The pinned 0.7.0 build opens ChatGPT authorization in your browser and receives its callback on device loopback; Sync does not store or transfer provider credentials. Import does not join 0.6.1 and 0.7.0 vaults, and it does not copy arbitrary attachments or plugins. [Authentication](AUTHENTICATION.md) · [Compatibility](UPSTREAM_COMPATIBILITY.md)

If import refuses, keep the source snapshot and original profile. **Settings → Advanced → Check a LearnHarness backup** can show aggregate parser counts for a supported read-only snapshot, but a passing inspection is not an import authorization or a version guarantee. [Troubleshooting](TROUBLESHOOTING.md)
