# v1.0.0 signed release artifact integrity

The production build produced AppImage, DEB and RPM installers plus the AppImage updater signature and `latest.json`. `sha256sum -c SHA256SUMS` passed all five entries in `target/release/bundle`. `scripts/prepare_signed_release.py` independently decoded and verified the Tauri AppImage Ed25519 signature, its BLAKE2b payload digest, signed trusted comment and `version:1.0.0` binding against the public key in `src-tauri/tauri.conf.json`; the manifest matched the signed asset. An earlier disposable signed probe verified, while a changed payload was rejected. No private signing key or password is in the repository or release files.

| Release asset | SHA-256 |
|---|---|
| `LearnHarness-Sync_1.0.0_amd64.AppImage` | `0af68304c0919fd73ecf8c9e9805799365fd96133b4e17bee629c9429516150c` |
| `LearnHarness-Sync_1.0.0_amd64.AppImage.sig` | `9586e6f50477556a8682ac12533d9f130ee1dd473510bbd9a14fcbbec6fcaed2` |
| `LearnHarness-Sync_1.0.0_amd64.deb` | `d397dff862f45a7427d056d058b26c196e864bbe92b1fb44c2246f00b42e9d18` |
| `LearnHarness-Sync-1.0.0-1.x86_64.rpm` | `6af2c8e7c30735c2a4169797ebad0f651bc23ed94af3055a22865e71c9c0ad91` |
| `latest.json` | `123180ffd58d6a6762d1097b0f62621a014a47cecdfd512c9c9ae14303dfe62a` |

The [extracted package audit](native-package-audit-1.0.0.json) reports no external engine/private state files and no targeted credentials in all three packages. This is a targeted scan, not an exhaustive security certification. A real in-app replacement against a future signed release remains unverified.

After publication, `gh release view v1.0.0` reported `isPrerelease=true` and SHA-256 digests for all six GitHub assets that matched the local files, including `SHA256SUMS` (`618bde46ef6b154bbc79325449b555871b557497b95d84270af51a3c7bc35af0`). The public AUR recipe downloaded the AppImage from that release and verified its pinned checksum.
