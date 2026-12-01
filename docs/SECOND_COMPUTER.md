# Set up a second computer

Install the same checksummed [LearnHarness Sync v0.2.0-alpha.1 package](INSTALL.md) and the exact reviewed LearnHarness 0.7.0 AppImage on both Linux x86_64 computers. Keep each computer’s Sync profile and identity on that computer. Never copy a profile, pairing key or managed vault between machines.

1. Open LearnHarness Sync on both computers on the same reachable IPv4 LAN.
2. On each, choose **Add Device**. Select the discovered computer on one side. If discovery is blocked, choose **Can’t find your computer?** and exchange an invitation over a trusted channel.
3. Compare **all eight groups** of the verification string on both screens. Approve on both only if every group matches. A nearby name by itself does not verify a peer.
4. On each computer, open **LearnHarness → Open managed LearnHarness**. With 0.7.0, configure supported provider credentials locally and close the window normally. The two managed vaults are independent until you send and apply data.
5. On the first computer, choose the paired device and **Send verified copy**. On the second, review the received revision and explicitly choose **Apply verified revision**. Sync backs up the destination. Reopen and normally close managed LearnHarness to verify readback.
6. After editing on the second computer, reverse the send and apply direction. Keep both Sync applications open during each transfer.

The **Connected** label confirms an authenticated peer connection. It does not mean a transfer was applied or that both application profiles have the latest conversations. Read the managed status on each computer. A conflicting branch is retained for review rather than silently overwritten. [Known limitations](KNOWN_LIMITATIONS.md) · [Recovery](RECOVERY.md)

The owner previously observed real LearnHarness 0.7.0 conversations and a folder on a second physical computer. Physical reverse real-data validation remains outstanding for alpha usage. This guide is an operating procedure, not a claim that the remaining physical checks passed. [Evidence](evidence/physical-070-owner-report-2026-12-01.md)
