# Troubleshooting

Keep the managed profile, original profile, backups and received revisions when an operation refuses. The refusal is designed to preserve data.

| Symptom | What to do |
|---|---|
| LearnHarness is not detected | Put the exact reviewed x86_64 AppImage at `~/Applications/LearnHarness-0.7.0-x86_64.AppImage`. Reopen the LearnHarness workspace. An unknown or changed build is refused even if its version label looks right. |
| Managed window will not start | Check that the Sync data directory is on Btrfs and that subordinate UID/GID mappings, user namespaces, bubblewrap, `newuidmap`, `newgidmap`, util-linux, btrfs-progs and display helpers are installed. See [Install](INSTALL.md). |
| Session says Recovery required | Close any managed LearnHarness window. Choose **Recover managed session**. Sync retains the interrupted tree and resumes the last sealed generation; inspect the result before reapplying a received revision. Do not edit vault files by hand. |
| Device not found | Open **Add Device** on both computers on the same LAN. If multicast discovery is blocked, use **Can’t find your computer?** and exchange an invitation over a trusted channel. Both computers must still compare the complete verification string. |
| Pairing strings differ | Reject on both computers. Never approve a partial match or rely on the nearby name alone. |
| Device is offline | Keep Sync open on both computers. Check the same LAN, firewall rules for the application’s UDP port, and VPN or Wi-Fi client isolation. A previous verified exchange remains history, not proof of current data. |
| Send or Apply refuses a record | Preserve both profiles. The validator rejects unsupported files, providers, attachments, jobs, schema versions and broken graph links. Consult [Compatibility](UPSTREAM_COMPATIBILITY.md); do not delete records to force a transfer. |
| Import refuses a source | Close the original LearnHarness first and choose an already read-only Btrfs snapshot of a profile from the same supported version as the managed AppImage. The managed destination must be empty. A passing backup inspection is only a parser check, not an import authorization or version proof. |
| Conflict preserved | Open **History** to inspect both branches. A newer timestamp is not a merge rule. Do not remove object or backup files; see [Recovery](RECOVERY.md). |
| Applied data awaits readback | Open managed LearnHarness, inspect the conversations, and close its window normally. Sync then checks the application-level readback. |
| AppImage will not mount | Run `./LearnHarness-Sync_0.2.0-alpha.1_amd64.AppImage --appimage-extract-and-run` or install the DEB/RPM package for your distribution. |
| Renderer fails on Wayland | The package sets a per-process WebKit renderer default. If your graphics driver still fails, try `GDK_BACKEND=x11` for this app under XWayland. |

For technical error details, open **Settings → Advanced → Diagnostics**. Report a reproducible issue without posting device keys, provider credentials or personal transcripts. [Security reporting](../SECURITY.md)
