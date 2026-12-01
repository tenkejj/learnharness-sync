# Dependency audit, 2026-12-01

Run against the locked candidate source on December 1, 2026:

| Check | Result |
|---|---|
| `npm audit --audit-level=high --json` | 0 reported vulnerabilities across 87 dependencies (5 production, 83 development, 63 optional; categories overlap). |
| `cargo audit --json` | 0 reported vulnerabilities in the 487-package lockfile. Advisory database commit `8b46c1ad6c00f8bf237b4b12a64652364eb3b2e8`. |
| RustSec informational warnings | `chrono 0.4.45` and `proc-macro-error 1.0.4` are unmaintained; `glib 0.18.5` carries the `VariantStrIter` unsoundness advisory `RUSTSEC-2024-0429`. |
| `cargo tree --locked -p learnharness-sync -i glib` | The affected GLib version comes through Tauri 2.12.6 and its GTK/WebKit Linux runtime dependencies. |

No vulnerability report is not a security certification. The GLib advisory's affected iterator methods and the runtime dependency tree still need a reviewed disposition for the packaged binary. Corresponding source and bundled-library license notices are separate, open redistribution gates. The public release gate remains false.
