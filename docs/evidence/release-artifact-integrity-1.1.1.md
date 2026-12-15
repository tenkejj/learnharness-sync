# v1.1.1 signed artifact integrity

Protected [native release workflow](https://github.com/tenkejj/learnharness-sync/actions/runs/49573679367) built the production AppImage, DEB and RPM and signed the AppImage and version-bound updater manifest. `scripts/prepare_signed_release.py` verified the AppImage Ed25519 signature against the committed public key and checked the manifest. `sha256sum -c SHA256SUMS` passed all five path-qualified entries. Production AppImage `--smoke-test` reported `ok=true` with disposable state and the host display. The [extracted package audit](native-package-audit-1.1.1.json) found no targeted private-state files or credentials in 369 AppImage, 14 DEB and 13 RPM regular files; its scope and reviewed public-library matches are in the JSON file.

| Asset | SHA-256 |
|---|---|
| `LearnHarness-Sync_1.1.1_amd64.AppImage` | `24bf72a8f3cfab6af4d09cd6a691c52f3d4d085c6ebaa8f50871e700ab67de90` |
| `LearnHarness-Sync_1.1.1_amd64.AppImage.sig` | `d61348e730d1e3f6cdb89ad61477cc129cf697611d9c9f22575161775c679534` |
| `LearnHarness-Sync_1.1.1_amd64.deb` | `20ad78b5bdb401a8b80712c93b7b62cc2f0040e8202eb218121d427cda16ac32` |
| `LearnHarness-Sync-1.1.1-1.x86_64.rpm` | `3d3bb6d8c4cd1f9222c10143f2becaa5fe553038f79846088c87a868e0aa927d` |
| `latest.json` | `b206e03dcc2d5270968450a5b422fb2fa549cd76e12c1f917cf8ef84cbe0a3fd` |

The build directory's path-qualified `SHA256SUMS` has SHA-256 `954a42679f7e06436ed2acd69552187d129887514aa1e9951b32c0850503d889`. The release publisher rewrote it with bare filenames for a flat download directory; the published file has SHA-256 `8a30024320307f8416352d6ecf809409c08bc505d94b93f02c2e0b99d7ad8132`. All six GitHub asset digests match the corresponding local files, and the five downloaded checksum entries match their payloads. The release API confirms `isPrerelease=true`. The [public raw updater endpoint](https://raw.githubusercontent.com/tenkejj/learnharness-sync/main/updates/latest.json) was fetched after push and matches the local signed manifest byte for byte, SHA-256 `b206e03dcc2d5270968450a5b422fb2fa549cd76e12c1f917cf8ef84cbe0a3fd`.
