# Native release checklist

- [x] All native/frontend/reference tests pass on the exact candidate sources.
- [x] Two independent native processes pass authenticated transfer, restart and divergence.
- [x] Actual Tauri/WebKit smoke passes in a disposable Linux environment.
- [x] GUI pairing and synthetic sync were reported by the owner on foxhound and sheikah. This does not certify real-data sync.
- [ ] Physical LearnHarness 0.7.0 A→B automated verification and B→A application readback pass with retained disposable profiles; current A→B display readback was observed, but Super+W closure entered recovery.
- [ ] Normal Hyprland Super+W closure saves a managed generation and passes the physical regression.
- [ ] Provider authentication and persistent ordinary conversations work inside the managed profile while credentials stay local and outside the wire contract.
- [ ] Existing users have a verified, backed-up import with explicit consent and recovery; the current read-only inspector is not an import.
- [x] Linux candidate packages are independently installed and inspected for absent Python/sidecars/private state.
- [x] The managed launcher excludes ordinary-UID writers; packaged Apply has explicit consent, independent backup, injected storage-full refusal, SIGKILL recovery and real application readback. See [packaged acceptance evidence](PRODUCTION_SYNC_ACCEPTANCE.md).
- [x] The owner authorized the supplied artwork and its derivatives for project distribution.
- [ ] Binary dependency notices, corresponding source and advisory review are complete.
- [x] Repository, index/history and extracted artifacts are scanned for private data and credentials.
- [x] No unsupported platform or internet connectivity claim appears in release notes.
- [ ] Exact checksums and signatures are reviewed.
- [x] The owner selected LearnHarness Sync and authorized experimental source publication. Identity, trust and backup continuity must be tested for each package update.

Do not infer checked items from this file. The [physical owner report](evidence/physical-070-owner-report-2026-12-01.md), [0.7.0 qualification](evidence/learnharness-070-compatibility-2026-11-25.md), and false gates in `.github/release-gates.json` are the current evidence.
