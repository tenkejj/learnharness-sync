# Set up a second computer

Install the same checksummed [LearnHarness Sync v1.1.0 package](INSTALL.md) on both Linux x86_64 computers. Sync downloads its own exact reviewed LearnHarness AppImage into a private cache on each device. Keep each computer’s Sync profile and identity there. Never copy a profile, pairing key or managed vault between machines.

1. Open LearnHarness Sync on both computers on a reachable IPv4 LAN for pairing.
2. On each, choose **Add Device**. Select the discovered computer on one side. If discovery is blocked, choose **Can’t find your computer?** and exchange an invitation over a trusted channel.
3. Compare **all eight groups** of the verification string on both screens. Approve on both only if every group matches. A nearby name by itself does not verify a peer.
4. If you also use Tailscale or another trusted routable network, open **Devices → Manage device**, enter the peer's reachable `IPv4:port` in **Direct address**, and save it. The saved address is a route; the pinned certificate remains the peer identity.
5. On each computer, open **LearnHarness → Open managed LearnHarness**. With 0.7.0 or 0.8.0, sign in to a permitted provider locally and close the window normally. In **Settings**, enable **Sync automatically** on both computers. You may also enable login autostart.
6. Study on the first computer and close managed LearnHarness cleanly. Sync captures and sends supported changes. On the second computer, incoming revisions wait while LearnHarness is open; once closed, a compatible revision is applied with a backup. Open LearnHarness there to continue, and close it cleanly for readback. Repeat in the other direction after editing there.

The **Connected** label confirms an authenticated peer connection. A transfer receipt confirms verified delivery, not remote application readback. Read the managed status on each computer. A conflicting revision stays staged and the local version is preserved; use the manual controls only after reviewing the error and backup. [Known limitations](KNOWN_LIMITATIONS.md) · [Recovery](RECOVERY.md)

The owner previously observed real LearnHarness 0.7.0 conversations and a folder on a second physical computer using the manual alpha flow. The new automatic path, real ChatGPT sign-in and physical reverse real-data path still need owner validation. This guide does not claim those checks passed. [Earlier evidence](evidence/physical-070-owner-report-2026-12-01.md)
