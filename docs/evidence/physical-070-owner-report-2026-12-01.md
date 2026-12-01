# Physical LearnHarness 0.7.0 acceptance: owner report

**Status: A → B observed; automated readback and B → A pending.** This report records the owner's December 1, 2026 account of testing on foxhound (desktop) and sheikah (laptop). It is not a result produced by CI or by this repository.

Both Omarchy/Arch computers verified the private physical-070 package and paired securely. The desktop sent real managed LearnHarness data to the laptop. The laptop applied the received revision, and LearnHarness 0.7.0 displayed the four transferred messages, including Unicode, and the transferred chat folder.

Closing managed LearnHarness with Hyprland's Super+W shortcut produced `Managed LearnHarness stopped abnormally. Recovery required.` The resulting recovery state blocked the automated `verify` command. The physical reverse direction has not been run or verified. The owner's retained disposable roots are `learnharness-sync-physical-ve23m8s9` on foxhound and `learnharness-sync-physical-wwan4kkm` on sheikah. The test chat identifier is `chat_mx4z73o6_9c7cee20`. These identifiers do not authorize any automated access to the profiles.

The next acceptance attempt must use a rebuilt, checksummed private package containing the managed-close fix. Preserve both roots and their history. Run the exact continuation in [TWO_DEVICE_ACCEPTANCE.md](../TWO_DEVICE_ACCEPTANCE.md); record actual command output and application readback before marking either direction complete. Never publish the `PRIVATE-ACCEPTANCE` AppImage.
