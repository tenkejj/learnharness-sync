# v1.1.0 signed artifact integrity

Protected [native release workflow](https://github.com/tenkejj/learnharness-sync/actions/runs/49404467687) built the production AppImage, DEB and RPM and signed the AppImage and version-bound updater manifest. `scripts/prepare_signed_release.py` verified the AppImage Ed25519 signature against the committed public key and checked the manifest. `sha256sum -c SHA256SUMS` passed all five path-qualified entries. The production AppImage `--smoke-test` passed with disposable state. The [extracted package audit](native-package-audit-1.1.0.json) found no targeted private-state files or credentials in 369 AppImage, 14 DEB and 13 RPM regular files; its scope and reviewed public-library matches are in the JSON file.

| Asset | SHA-256 |
|---|---|
| `LearnHarness-Sync_1.1.0_amd64.AppImage` | `9161c42e294a5ca5c4ada69d6bf8819653279dfa5893a83a5d8edc83f4a7e8b9` |
| `LearnHarness-Sync_1.1.0_amd64.AppImage.sig` | `296302badaec55450b82313d904ecefa96133d6e2a8992b3d35beb4a48cd4488` |
| `LearnHarness-Sync_1.1.0_amd64.deb` | `4a4229efb16654ffab2ff9ae48aa5cb42fa56dea5f1c594225b7a5eb7c5a4f30` |
| `LearnHarness-Sync-1.1.0-1.x86_64.rpm` | `8216fa944a9f878577e3653a01043f63a3eec99d4300377c19e3abc4cd96bf6f` |
| `latest.json` | `1e11263499db41e336dceef3acf612982c5a0d316d34930b7d6a37fcd97bb2c9` |

The build directory's path-qualified `SHA256SUMS` has SHA-256 `22261d9018d7dc1e3987531d7bb64c6ddf4741b9530fadae813014235972cc11`. The release publisher rewrote it with bare filenames for a flat download directory; the published file has SHA-256 `d4deff063d0d2e00ceb2bd66b4923b248e25c61ccfc78e91ba369615f6897700`. All six GitHub asset digests match the corresponding local files, and the five downloaded checksum entries match their payloads. The release API confirms `isPrerelease=true`. The [public raw updater endpoint](https://raw.githubusercontent.com/tenkejj/learnharness-sync/main/updates/latest.json) was fetched after push and matches the local signed manifest byte for byte, SHA-256 `1e11263499db41e336dceef3acf612982c5a0d316d34930b7d6a37fcd97bb2c9`.
