# Existing LearnHarness users

LearnHarness Sync does not import an ordinary LearnHarness profile into a managed profile yet. It never selects, edits, or migrates that profile automatically. Keep using the ordinary profile in LearnHarness; installing Sync does not change it.

## Start with a separate managed profile

1. Install the exact reviewed LearnHarness 0.7.0 Linux x86_64 AppImage and meet the managed-session prerequisites in [INSTALL.md](INSTALL.md). Sync verifies the complete executable digest before launching it.
2. In Sync, open **LearnHarness** from the main navigation, then **Open managed LearnHarness**. This creates a separate, isolated profile. Its first session starts empty. Close its window and make sure Sync reports a saved session before using snapshot or transfer actions.
3. Pair a second computer only after comparing the complete verification string on both screens. Sending places a verified copy in quarantine on the receiver. Applying it requires a separate confirmation, an independent managed backup, and a clean LearnHarness reopen for application readback.

The current managed application is offline and supports only the qualified, keyless `custom:qa-model` text-and-graph contract. Provider sign-in, API keys, ordinary model conversations, attachments, imported notes, unsupported jobs/plugins, profile deletion propagation, and arbitrary existing-profile import are not qualified. This workflow is for isolated acceptance and supported data, not general daily use.

## Assess a backup without importing it

**Settings → Advanced → Check a LearnHarness backup** accepts the root of a *user-selected, already read-only Btrfs snapshot*. It refuses a writable profile, symlinks, nested subvolumes, unsupported files and records, and data exceeding its 16 MiB inspection limit. The result is a count of supported sessions, propositions and chains. Sync does not read credentials or change the backup. A successful count establishes only that the inspected records match the narrow parser; it does not prove the backup was made by LearnHarness 0.7.0 or that it can be imported.

If the backup does not pass, retain it and the original profile. Do not copy its files into a managed vault or remove unsupported records to make inspection pass. If you have no existing read-only backup, continue using your ordinary profile; there is no need to make or expose one just to install Sync.

## Requirements before an import feature can ship

A future import flow must verify a cleanly closed source, the exact upstream version and complete inventory, and an immutable source backup. It must keep credentials local, require an empty managed destination and explicit consent, create and verify an independent destination backup, journal every profile switch, and recover after interruption. The imported profile must reopen in the real pinned LearnHarness application and pass readback before Sync reports completion. Until these checks and a physical two-device run pass, production import remains disabled.
