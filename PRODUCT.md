# LearnHarness Sync
<!-- impeccable:product-schema 1 -->
## Platform
Linux desktop
Desktop control center for Linux, backed by a local engine.
## Stack
Tauri 2, Rust/Quinn/rustls/Tokio/mdns-sd, React and TypeScript. One desktop process owns the native engine. Python code remains behavioral reference only. Linux is the initial build target.
## Users
LearnHarness users alternating laptop and desktop on Omarchy, including offline use.
## Product Purpose
Private, local-first synchronization for LearnHarness, with immutable histories and explicit divergence.
## Capabilities and Constraints
Never overwrite active data or silently adopt an ordinary LearnHarness profile. Managed 0.6.1 and 0.7.0 profiles use explicit opt-in automatic synchronization, quarantine, backed-up Apply and application readback for a narrow verified data contract. Keep credentials local. Live ChatGPT authentication, full automatic two-device acceptance and physical reverse acceptance remain stable-release blockers. Use disposable profiles for tests. Product copy is English.
## Brand Commitments
LearnHarness Sync. Canonical approved PNGs in assets/brand, unchanged. Black, white and gray. Unofficial community companion.
## Product Principles
Preserve recoverability; report uncertainty; use causal ancestry; do not fabricate connectivity.
## Evidence on Hand
The owner reported secure physical pairing and A→B display readback of four LearnHarness 0.7.0 messages and a folder on foxhound/sheikah. Super+W closure blocked automated verification; B→A remains unverified. See docs/evidence/physical-070-owner-report-2026-12-01.md. Packaged A→B→A tests on one host do not certify physical completion.
