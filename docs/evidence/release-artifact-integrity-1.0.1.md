# v1.0.1 signed artifact integrity

`scripts/build-linux-candidates` built the production AppImage, DEB and RPM with the protected v1 updater key and generated a version-bound `latest.json`. `scripts/prepare_signed_release.py` verified the AppImage signature against the committed public key and the expected v1.0.1 version. `sha256sum -c SHA256SUMS` passed all five entries. The production AppImage `--smoke-test` reported `ok=true`. [Extracted package audit](native-package-audit-1.0.1.json) found no targeted private-state files or credentials in 431 AppImage, 14 DEB and 13 RPM regular files; its scope and reviewed public-library matches are in the JSON file.

| Asset | SHA-256 |
|---|---|
| `LearnHarness-Sync_1.0.1_amd64.AppImage` | `4a4aca23def672eff44a2ab74b36bd2376c4b5d4530e0bd40e9b17d84db7959b` |
| `LearnHarness-Sync_1.0.1_amd64.AppImage.sig` | `e29880d8f8c21a1218739071a4a7834a3d006b33ac9c9b232b90e34a2d5e0ad3` |
| `LearnHarness-Sync_1.0.1_amd64.deb` | `5b4a7d5e741ca3fbf0a533d5436c6de9f7d3b0d966c7f072b09813b09a1f0359` |
| `LearnHarness-Sync-1.0.1-1.x86_64.rpm` | `2c6eabe000dcb89f8ba148cf95f7b6cb2d547c02ac9800043c9d6b316bf79a3e` |
| `latest.json` | `cae923d80f2cdb12009ad6b74c590816cc79320faf2014984a56663a777cb42a` |
| `SHA256SUMS` (published, flat download format) | `d9ae5cbc7a419461b57e1ead34ec7a301953726aacc8449e27941a91f1f74822` |

The build directory's path-qualified `SHA256SUMS` has SHA-256 `68b5b104cacd6a67d2d78e934a1a866dd890cca556e39dc8f5826bbb8607ff82`. The release publisher rewrote it with bare filenames so users can verify a flat download directory. All six GitHub asset digests match the corresponding local files, and the five published checksum entries match their payloads. The release API confirms `isPrerelease=true`. The [public raw updater endpoint](https://raw.githubusercontent.com/tenkejj/learnharness-sync/main/updates/latest.json) was fetched after push and matched the local signed v1.0.1 manifest byte for byte, SHA-256 `cae923d80f2cdb12009ad6b74c590816cc79320faf2014984a56663a777cb42a`.
