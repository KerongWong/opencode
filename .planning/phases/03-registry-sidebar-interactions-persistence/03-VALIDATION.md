---
phase: "03"
slug: "registry-sidebar-interactions-persistence"
status: validated
nyquist_compliant: false
wave_0_complete: true
created: "2026-12-27"
---

# Phase 03 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | None under `packages/desktop` (repo rule: no automated tests); verification via Cargo check/build/clippy, guardrails, Story/fixture headless observations, code audits, and manual real-host checklist records |
| **Config file** | none — workspace manifests under `packages/desktop` |
| **Quick run command** | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` (from repo root) |
| **Full suite command** | `cd packages/desktop && cargo check -p opencode-desktop --offline`, feature clippy, `cargo build -p opencode-desktop --offline`, `pwsh scripts/guardrails.ps1`; `pwsh scripts/web.ps1 -Check` diagnostic only when toolchain absent |
| **Estimated runtime** | ~60–120 seconds |

---

## Sampling Rate

- **After every task commit:** Run quick check for touched feature/desktop crates
- **After every plan wave:** Run desktop check, clippy, build, guardrails, Story observations
- **Before verification:** Full build/check green; model/Story vs build/check vs real-host evidence recorded separately
- **Max feedback latency:** ~120 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 03-01-01 | 01 | 1 | REG-03, REG-09, REG-11, ACT-06 | T-03-01, T-03-02 | Per-scope hydration/write gate; rAF scroll coalescing and changed detection; scope/mode cleanup; mount-scoped restore preserving observed > 0 from live mounts; Booted early scroll preserved as BootedDirty and written once after Ready (cold start Waiting→Booted→Ready/direct Ready, no write) | Story + audit + build | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline` | ? pending | ? pending |
| 03-01-02 | 01 | 1 | REG-05, REG-06, REG-07, REG-08, UI-02, UI-04, UI-07, UI-08, ACT-01..06, X-02, X-03, X-05, VIS-01, VIS-02, VIS-04, REQs | T-03-03, T-03-04, T-03-05 | Row actions/dialogs/menus/focus restore (incl. adapter overlay with_dismiss call sites, stale/scope-invalid no-focus close, Remove next-visible-row-or-empty-Add fallback)/no half-update; working ring a11y hidden; fallback title single-line; quick-new/more scope+directory-key press guards | Story + audit + build | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | ? pending | ? pending |
| 03-01-03 | 01 | 1 | All Phase 3 IDs + early real-host gate | T-03-01..06, T-03-SC | Audit-only (no source edits; defects routed), build/check evidence, Story/fixture evidence, explicit real-host checklist with blocked/pending items (Web blocked; native/scope attended pending), narrow-width/sidebar-resize + theme/high-contrast + RTL/LTR observed-or-pending records | build/guardrails + Story + manual records | `cd packages/desktop && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1` | ? pending | ? pending |

*Status: ? pending → ? green → ? red → ?? flaky*

---

## Wave 0 Requirements

Existing infrastructure covers all phase requirements — no automated test files are added under `packages/desktop` per repository policy. Build/check commands, guardrails, `Workspaces/Registry` Story, and the real-host gate checklist are the verification surfaces.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Workspace rows, quick-new draft, more menu, rename/remove dialogs, toast errors, drag reorder, fold/scroll persistence | UI-02/04/07/08, ACT-01..06, REG-05/06/09/11, VIS-01/02/04 | No automated tests/UI harness under packages/desktop | Walk `Workspaces/Registry` Story + headless fixture; verify visible code paths and record as model/Story evidence; confirm no half-updated UI, focus restore, keyboard/a11y, semantic tokens |
| Real-host native SQLite full exit/restart, cold-start seeded doc preservation, no-change zero writes, real scroll offset | REG-03/09/11, Phase 3 early gate | Requires attended native GUI and isolated `RUNE_DIRS_ROOT` scratch root | Follow `03-REAL-HOST-GATE.md`; record exact observed values; write separately as real-host evidence; mark pending if not executable |
| Real-host Web localStorage reload | REG-03/09/11, early gate | Missing wasm32/wasm-bindgen/served bundle on current machine; attended browser required | Record blocked/pending with toolchain evidence; do not claim pass from `web.ps1 -Check` or Story |
| Real local + distinct non-local server scope isolation | REG-03/11, early gate | Requires second real non-local server identity + attended scope switching | Follow gate checklist; record separate persistence keys/documents and observed values; mark pending if not allowed/executable |
| Narrow width/sidebar resize, theme/high-contrast matrix, RTL/LTR matrix | X-02/03, VIS-04, UI-SPEC backstops | Visual/interaction manual observation | Observe or explicitly record pending in `03-REAL-HOST-GATE.md`/SUMMARY |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies (manual/Story verification documented)
- [x] Sampling continuity: no 3 consecutive tasks without verification
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter (manual-only phase per packages/desktop no-tests policy; keep false if manual-only)

**Approval:** approved 2026-12-27

## Validation Audit 2026-12-27

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 5 |
