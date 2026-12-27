---
gsd_state_version: "1.0"
milestone: v1.0
current_phase: 1
current_phase_name: Feature Crate Foundation & Registry Model
status: executing
stopped_at: Phase 1 context gathered
last_updated: "2026-12-27T03:54:54.118Z"
last_activity: 2026-12-27
last_activity_desc: Milestone v1.0 roadmap created (5 phases, 68 requirements mapped)
state_head: 49358022bbb1c3e7983f63e90d481ccd7d330f70
progress:
  total_phases: 5
  completed_phases: 0
  total_plans: 1
  completed_plans: 0
milestone_name: Custom Sidebar Core
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-27)

**Core value:** Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state lives only in its own per-server-scope Registry document, while official projects, sessions, model input, and storage stay untouched.
**Current focus:** Phase 1: Feature Crate Foundation & Registry Model

## Current Position

Phase: 1 (Feature Crate Foundation & Registry Model) — READY TO EXECUTE
Plan: 0 of 0 in current phase
Status: Ready to execute
Last activity: 2026-12-27 — Milestone v1.0 roadmap created (5 phases, 68 requirements mapped)

## Performance Metrics

**Velocity:**
- Total plans completed: 0
- Average duration: 0 min
- Total execution time: 0.0 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| - | - | - | - |

**Recent Trend:**
- Last 5 plans: none
- Trend: Stable

*Updated after each plan completion*

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table and `<decisions>` block. Recent decisions affecting current work:

- [Planning]: Locked ADR — only first valid removal of an existing visible record sets `removedAt`, clears its own `expanded` key, reports changed, and writes; repeated removal/unregistrable path/no matching record (incl. orphan `expanded` key) is full no-op; no orphan cleanup API/UI this round.
- [Planning]: CR-01 — D2–D5 deferrals govern this round; `@` short paths (MENT-01..08/A8), add-after-auto-open (UI-06/A10), session waterline (UI-05/A11), directory availability probe (REG-10/A11) are deferred/v2, not mapped to current phases.
- [Planning]: CR-02 — waterline attention-lift boundary uses requirement-v2 `index < 50` (applies when deferred UI-05 is restored).
- [Planning]: CR-03 — copy/undo uses HIST-01..05 regression-verify-only semantics over existing official capability; no reimplementation.
- [Planning]: A-1 Open tabs strip is an approved contract exception revising REG-05/UI-01 empty state; P1/D6 hydration gate and P2/D7 official read-only status projection approved.
- [Planning]: Approach B phases = Phase 1 Slice 0, Phase 2 Slice 1 layout/nav shell, Phase 3 Slice 1 sidebar+persistence+early real-host gate, Phase 4 Slice 2 core, Phase 5 Slice 4 acceptance/HIST/evidence.

### Pending Todos

None yet.

### Blockers/Concerns

None yet.

## Deferred Items

Items acknowledged and deferred for this round:

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| `@` short paths | MENT-01..08 / A8 (incl. `REQ-file-mention-short-path`), spike gate on pinned Rune TextEdit | Deferred (D2 / CR-01) | 2026-12-27 | current round |
| Add-after-auto-open | UI-06 / A10 (incl. `REQ-add-open-auto-flow`, `REQ-add-open-state-machine`); add/restore auto-expand retained | Deferred (D3 / CR-01) | 2026-12-27 | current round |
| Session waterline | UI-05 / A11 part; boundary `index < 50` when restored; current round renders loaded sessions up to 50 directly | Deferred (D4 / CR-01) | 2026-12-27 | current round |
| Directory availability | REG-10 / A11 part (probe + unavailable state); host failure feedback remains | Deferred (D5 / CR-01) | 2026-12-27 | current round |
| Expanded key maintenance | Orphan `expanded` key cleanup API/UI (locked ADR Deferred, not part of ordinary `remove`) | Deferred (ADR) | 2026-12-27 | current round |

## Session Continuity

Last session: 2026-12-27T03:26:30.482Z
Stopped at: Phase 1 context gathered
Resume file: .planning/phases/01-feature-crate-foundation-registry-model/01-CONTEXT.md
