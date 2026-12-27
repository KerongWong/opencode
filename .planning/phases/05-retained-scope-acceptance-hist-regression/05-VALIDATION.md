---
phase: "05"
slug: "retained-scope-acceptance-hist-regression"
status: draft
nyquist_compliant: false
wave_0_complete: true
created: "2026-12-27"
---

# Phase 05 — Validation Strategy

> **Update (2026-12-27, Phase 3 gate §6):** Served Web bundle and `wasm-bindgen-cli 0.2.129` now exist; Web local-scope localStorage, native local+non-local server scope, mode-off rows, and native narrow transition have agent-driven real-host observations with exact caveats in `03-REAL-HOST-GATE.md` §6. Web non-local scope switching, full visual/theme/RTL/narrow/reduced-motion matrix, remaining no-op/focus/reachability/quick-new checks, and Phase 4 execution/verification remain pending/blocked; no full pass is claimed.

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | None under `packages/desktop` (repo rule: no automated tests); verification via Cargo check/build/clippy, guardrails, headless Story/fixture observations, code audits, and real-host checklist records |
| **Config file** | none — workspace manifests under `packages/desktop`; existing `--fixture`/`--playground` Story runner |
| **Quick run command** | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` (from repo root) |
| **Full suite command** | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1 && pwsh scripts/web.ps1 -Check` (last command is build/check diagnostic only) |
| **Estimated runtime** | ~60–120 seconds (plus documentation/privacy audits) |

---

## Sampling Rate

- **After every task commit:** confirm changed files are Phase 5 documentation only; run line-count, neutral-path, and evidence-class/status label audit on the new document.
- **After every wave/task:** rerun quick crate check when any source/build output was touched; docs-only changes require no source check beyond diff audit.
- **Before verification:** full build/check command list recorded on current HEAD; acceptance matrix rows and HIST record complete with explicit `pending`/`blocked` statuses; evidence classes separated.
- **Max feedback latency:** ~120 seconds.

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 05-01-T1 | 01 | 1 | A1–A7, A9, A12–A14, A11 fold/scroll, A-1; X-06, X-07 | T-05-01, T-05-02, T-05-03 | Retained-scope acceptance matrix maps every scenario to requirement IDs, evidence class, exact reference, observed outcome, and status; no class upgrade; Phase 4-dependent rows stay pending/blocked; deferred items marked not delivered; neutral paths only | Documentation/matrix audit + line count | Verify `.planning/phases/05-retained-scope-acceptance-hist-regression/05-ACCEPTANCE-MATRIX.md` exists, covers all required scenarios/deferred rows/evidence classes, and is ≤800 lines | pending (created by T1) | pending |
| 05-01-T2 | 01 | 1 | HIST-01, HIST-02, HIST-03, HIST-04, HIST-05, REQ-message-copy-undo, X-06, X-07 | T-05-01, T-05-02, T-05-04 | HIST regression-only record audits official copy/fork/revert/Undo implementation with file:line evidence; records available model/Story observations separately; keeps live/real-host rows pending; no second implementation or official-flow edits; neutral fixtures only | Code audit + model/Story observation + docs audit | Verify `.planning/phases/05-retained-scope-acceptance-hist-regression/05-HIST-REGRESSION.md` covers HIST-01..05 and nuance/limitation rows; `cd packages/desktop && cargo run -q -p opencode-desktop --offline -- --list-stories` includes `Timeline/Rewind` and `Timeline/Fork`; HEADLESS Story runs recorded as model/Story only | pending (created by T2) | pending |
| 05-01-T3 | 01 | 1 | HIST-01..HIST-05, REQ-message-copy-undo, X-06, X-07, retained scenarios referenced | T-05-01, T-05-02, T-05-03, T-05-05, T-05-SC | Evidence archive keeps model/Story, build/check, code audit, and real-host classes separate; current-HEAD build/check outcomes recorded honestly; privacy/diff/no-test/line-budget audits confirm docs-only change; Phase 4/Phase 3 blockers and deferred items explicit; final verification record never claims completion for unmet prerequisites | Build/check + privacy/hygiene audit + documentation review | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1`; `pwsh scripts/web.ps1 -Check` diagnostic; diff/privacy/no-test/line-count audit | pending (created by T3; `05-01-SUMMARY.md` includes final verification record) | pending |

*Status: pending -> passed; map mirrors `05-01-PLAN.md` `<validation_mapping>`.*

---

## Wave 0 Requirements

Existing infrastructure covers all phase requirements — no automated test files, new scripts, dependencies, or toolchain installs are added under `packages/desktop` per repository policy. Build/check commands, guardrails, `Workspaces/Registry` and `Timeline/Rewind`/`Timeline/Fork` Stories, and `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` are available. No Wave 0 gaps.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Retained-scope acceptance matrix (A1–A7, A9, A12–A14, A11 fold/scroll, A-1) | Retained requirement IDs; X-06, X-07 | No automated tests under `packages/desktop`; rows combine recorded evidence and pending/blocked real-host items; Phase 4 is not executed/verified at HEAD | Review `05-ACCEPTANCE-MATRIX.md`: every scenario has requirement IDs, evidence class, exact reference, observed outcome, and status; no evidence upgrade; Phase 4-dependent rows pending/blocked; deferred table complete with neutral paths |
| HIST-01..05 live copy/fork/revert/Undo flows | HIST-01..05, REQ-message-copy-undo | Live clipboard/fork boundary/Undo/snapshot Git file restore/non-Git limitation/failure-timeout/focus/custom-sidebar-on-off require attended real-host interaction; code audit and Story are separate classes | Follow `05-HIST-REGRESSION.md` and `05-REAL-HOST-GATE.md` checklists; record live observations only if actually attended, otherwise mark pending; never claim live pass from Story/build/code audit |
| Real-host persistence and visual matrices (native SQLite, Web localStorage, distinct non-local scope, theme/high-contrast/RTL/narrow/reduced-motion) | A1–A7, A12–A14, A11, X-07 | Phase 3 gate remains `human_needed` with native partial observations (synthetic-attendance caveat); Web gate blocked/pending (missing `wasm-bindgen` CLI and `packages/desktop/target/web` bundle; no toolchain install); non-local scope requires second real non-local server; visual matrices require attended observation | Reference `03-REAL-HOST-GATE.md` §4–§5 with exact caveats and pending items; carry pending/blocked status into `05-EVIDENCE-ARCHIVE.md` and `05-REAL-HOST-GATE.md`; no substitution of two local/sidecar scopes and no toolchain installs |
| Phase 4-dependent retained rows (A2 session filtering, A5 post-send row, A6 status icons, A7 relative time, Phase 4-augmented Story/build evidence) | UI-03, STAT-01..07, REQ-session-status-icons, REQ-session-relative-time | Phase 4 plan is committed as planning docs only at HEAD; Phase 4 execution/verification has not occurred | At execution, check for `04-01-SUMMARY.md`, `04-VERIFICATION.md`, and Phase 4 source modules; if absent, keep affected rows explicitly pending/blocked and record the Phase 4 prerequisite blocker; never claim final retained-scope completion |
| HIST model/Story observations (`Timeline/Rewind`, `Timeline/Fork`) | HIST-01..05, REQ-message-copy-undo | Stories are `--fixture` observations, not live host/server/clipboard proof | Run existing variants headlessly with neutral fixtures/temp output; record commands/results under model/Story class only; no Story changes or automated assertions |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies (manual/Story verification documented)
- [ ] Sampling continuity: no 3 consecutive tasks without verification
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter (manual-only phase per packages/desktop no-tests policy; keep false if manual-only)

**Approval:** pending

## Validation Audit

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 0 |
