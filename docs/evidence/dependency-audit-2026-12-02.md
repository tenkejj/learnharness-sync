# Locked dependency security review, 2026-12-02

`npm audit --audit-level=high --json` reported zero findings. `cargo audit
--json` reported zero vulnerabilities in the locked 487-package graph, using
RustSec database commit `8b46c1ad6c00f8bf237b4b12a64652364eb3b2e8`.
It reported two unmaintained packages (`chrono 0.4.45`,
`proc-macro-error 1.0.4`) and one unsoundness advisory (`glib 0.18.5`,
`RUSTSEC-2024-0429`).

The GLib advisory concerns `VariantStrIter` iterator methods. The affected
version enters through Tauri's GTK/WebKit dependency tree. No project code or
the inspected Tauri, GTK, WebKit, Wry and GIO crate sources call
`Variant::array_iter_str` or `VariantStrIter`; occurrences in GLib itself are
the implementation and tests. This is a bounded code-path review, not a proof
that the GUI stack cannot reach the affected implementation. The alpha keeps
this informational advisory visible and will update the Tauri stack when it
supports the patched GLib line. [Advisory](https://rustsec.org/advisories/RUSTSEC-2024-0429.html).

These checks do not certify every dependency or substitute for package-content
inspection. The final installer build and targeted extraction scan must be run
after the release code is frozen.
