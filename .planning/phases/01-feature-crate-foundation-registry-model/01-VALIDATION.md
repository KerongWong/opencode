---
phase: "01"
slug: "feature-crate-foundation-registry-model"
status: validated
nyquist_compliant: false
wave_0_complete: true
created: "2026-12-27"
---

# Phase 01 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | None under `packages/desktop` (repo rule: no automated tests); verification via Cargo build/check, feature clippy, guardrails, and interactive fixture/Story observation |
| **Config file** | none — workspace manifests under `packages/desktop` |
| **Quick run command** | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` (from repo root) |
| **Full suite command** | `cd packages/desktop && cargo check -p opencode-desktop --offline`, `cargo build -p opencode-desktop`, feature clippy, `pwsh scripts/guardrails.ps1`, `pwsh scripts/web.ps1 -Check` |
| **Estimated runtime** | ~35–90 seconds |

---

## Sampling Rate

- **After every task commit:** Run quick check in affected crate (feature check / clippy as relevant)
- **After every plan wave:** Run `cargo check -p opencode-desktop` and `pwsh scripts/guardrails.ps1`
- **Before `/gsd-verify-work`:** Full checks green and Story walked through in fixture mode
- **Max feedback latency:** ~90 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 01-01-01 | 01 | 1 | REG-01, REG-02, REG-04, PLUGIN-06, PLUGIN-07 | T-01-01, T-01-02, T-01-04 | Platform-aware decode normalizes accepted directory spelling; first valid duplicate kept; version marker normalized; Story labels model/Story evidence only | manual/Story + build | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline` | existing | passed |
| 01-01-02 | 01 | 1 | REG-02, REG-04, PLUGIN-06, PLUGIN-07 | T-01-01, T-01-02, T-01-04 | Rejects empty/whitespace/relative; normalizes separators, drive case, roots/UNC; POSIX case-sensitive; damaged expanded and legacy missing expanded preserve entries/scrollTop | manual/Story + build | `cd packages/desktop && cargo check -p opencode-desktop --offline` | existing | passed |
| 01-01-03 | 01 | 1 | REG-02, REG-07, REG-08, PLUGIN-07 | T-01-03 | Only first valid removal mutates/cleans own expanded key; rename only local title; no-op paths write nothing; spelling calibration same-key-only/no-cross-row/empty-list fallback/unchanged no-write (code audit) | manual/Story + build + code audit | `cd packages/desktop && cargo check -p opencode-desktop --offline` | existing | passed |
| gate | 01 | 1 | PLUGIN-02, PLUGIN-06, PLUGIN-07, PLUGIN-08, REQ-plugin-isolation | T-01-04, T-01-05, T-01-SC | Isolated feature crate, no unsafe/third-party deps, file caps, registered Story covering required states; no tests; baseline delta only | build/guardrails + Story | `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps -- -D warnings`; `cd packages/desktop && cargo build -p opencode-desktop`; `cd packages/desktop && pwsh scripts/guardrails.ps1`; `cd packages/desktop && pwsh scripts/web.ps1 -Check` | existing | passed |

*Status: ? pending → ? green → ? red → ?? flaky*

---

## Wave 0 Requirements

Existing infrastructure covers all phase requirements — no automated test files are added under `packages/desktop` per repository policy. Build/check commands, guardrails, and the registered `Workspaces/Registry` Story are already available.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Registry document tolerant decode (damaged entries/scroll/expanded, legacy missing expanded with entries and non-zero scrollTop) | REG-04 | No automated tests allowed under `packages/desktop` | Launch `Workspaces/Registry` Story in `--fixture`, walk `Damaged document` variant and confirm recoverable entries/scroll preserved, invalid fields fall back, default collapsed, and whole-corrupt/legacy-missing `expanded` fall back to empty without losing entries/scrollTop |
| Path normalization/identity boundaries | REG-02 | Same | Walk `Path boundaries` variant (Win32 drive/UNC, POSIX case, duplicate separators, rejected relative/empty, default titles); confirm one record per key and decoded normalized directory spelling |
| Server spelling calibration (same-key only, no cross-row, empty-list fallback, unchanged no-write) | REG-02 | Code-audited API (no Story fixture unless divergence found) | Review `model.rs::adopt_directory` and `actions.rs::sync_spelling`; record result in phase summary |
| Remove no-op guard and rename semantics | REG-07, REG-08 | Same | Walk `No-op guard` and `Lifecycle` variants; confirm repeated/unregistrable/no-match removal reports no change and leaves persisted JSON untouched (including orphan `expanded` key); rename trims, rejects empty/unchanged/missing, allows duplicates |
| Crate isolation, file caps, Story registration | PLUGIN-02, PLUGIN-06, PLUGIN-07, PLUGIN-08, REQ-plugin-isolation | Guardrail inspection + Story listing | Run `cargo check -p opencode-desktop`, `cargo build -p opencode-desktop`, feature clippy, `pwsh scripts/guardrails.ps1`, `pwsh scripts/web.ps1 -Check`; verify `Workspaces/Registry` appears in Story list and Story text marks itself as model/Story evidence only; compare pre/post snapshot manifest for allowed file delta |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies (where applicable; manual/Story verification documented)
- [x] Sampling continuity: no 3 consecutive tasks without verification
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter (manual-only phase per packages/desktop no-tests policy; `nyquist_compliant: false` retained)

**Approval:** approved 2026-12-27

## Validation Audit 2026-12-27

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 4 |
