---
gsd_state_version: "1.0"
milestone: v1.0
current_phase: 04
current_phase_name: Session Projection, Status & Relative Time
status: verifying
stopped_at: Completed 04-01-PLAN.md
last_updated: "2026-12-28T04:30:41.752Z"
last_activity: 2026-12-28
last_activity_desc: Phase 04 execution started
state_head: df2ffc21e636cd323891cea2cd9244b8af11824e
progress:
  total_phases: 5
  completed_phases: 3
  total_plans: 5
  completed_plans: 4
milestone_name: Custom Sidebar Core
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-27)

**Core value:** Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state lives only in its own per-server-scope Registry document, while official projects, sessions, model input, and storage stay untouched.
**Current focus:** Phase 04 — Session Projection, Status & Relative Time

## Current Position

Phase: 04 (Session Projection, Status & Relative Time) — EXECUTING
Plan: 1 of 1
Status: Phase complete — ready for verification
Last activity: 2026-12-28 — Phase 04 execution started

## Performance Metrics

**Velocity:**
- Total plans completed: 3
- Average duration: 15 min
- Total execution time: 0.6 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 1 | 1 | - | - |
| 2 | 1 | - | - |
| 3 | 1 | 17 min | 17 min |

**Recent Trend:**
- Last 5 plans: 03-01 (17 min)
- Trend: Stable

*Updated after each plan completion*
**Per-Plan Metrics:**

| Plan | Duration | Tasks | Files |
|------|----------|-------|-------|
| Phase 01 P01 | 10 min | 3 tasks | 3 files |
| Phase 02 P01 | 19 min | 3 tasks | 6 files |
| Phase 03 P01 | 17 min | 3 tasks | 7 files |
| Phase 04 P01 | 25 min | 3 tasks | 14 files |

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table and `<decisions>` block. Recent decisions affecting current work:

- [Planning]: Locked ADR — only first valid removal of an existing visible record sets `removedAt`, clears its own `expanded` key, reports changed, and writes; repeated removal/unregistrable path/no matching record (incl. orphan `expanded` key) is full no-op; no orphan cleanup API/UI this round.
- [Planning]: CR-01 — D2–D5 deferrals govern this round; `@` short paths (MENT-01..08/A8), add-after-auto-open (UI-06/A10), session waterline (UI-05/A11), directory availability probe (REG-10/A11) are deferred/v2, not mapped to current phases.
- [Planning]: CR-02 — waterline attention-lift boundary uses requirement-v2 `index < 50` (applies when deferred UI-05 is restored).
- [Planning]: CR-03 — copy/undo uses HIST-01..05 regression-verify-only semantics over existing official capability; no reimplementation.
- [Planning]: A-1 Open tabs strip is an approved contract exception revising REG-05/UI-01 empty state; P1/D6 hydration gate and P2/D7 official read-only status projection approved.
- [Planning]: Approach B phases = Phase 1 Slice 0, Phase 2 Slice 1 layout/nav shell, Phase 3 Slice 1 sidebar+persistence+early real-host gate, Phase 4 Slice 2 core, Phase 5 Slice 4 acceptance/HIST/evidence.
- [Phase 01]: Accepted A1: platform-aware decode normalizes accepted entry.directory spelling immediately per REG-01 while preserving D-05 first-valid-wins and D-03 tolerant recovery.
- [Phase 01]: Found actions.rs::set_scroll_top reports changed=false while changing scrollTop; not fixed because actions.rs is outside Phase 1 planned files; flagged for Phase 3/real-host persistence gate.
- [Phase 02]: G1 pick_mode order fixed to change_settings → sync_tab_layout → conditional open_sidebar only when entering Registry; G4 reverted home_search and uses_drafts_section to recent_list() only while retaining needs_inbox_requests, notification reveal, and sidebar snapshot gates.
- [Phase 02]: Registry stamp includes active-scope scroller gutter; open-tab snapshot filters closing tabs and projects loaded session titles for rune.session.untitled fallback; registry-list-content wraps every list branch including both-empty; adapter boundaries documented as Phase 4 follow-ups.
- [Phase 02]: Phase 2 evidence is headless Story/fixture observation + code audit + build/check/guardrails only; no real-host persistence/restart/scope-isolation claim and no automated tests added.
- [Phase 03]: Closed G1-G8 in the feature crate/adapter with StateSlots menu state, mount-scoped scroll restore/BootedDirty retention, explicit dialog return_focus/no-focus closes, status a11y hiding, normalized path fallback, and guarded quick-new/more; evidence classes recorded separately in 03-REAL-HOST-GATE.md and 03-01-SUMMARY.md.
- [Phase 04]: Adapter projects official read-only status candidates (separate permission/form, family busy/working job/run_expected, raw outcome failed independent of unread, unread/manual/muted masking) from the loaded official session snapshot including closed-project sessions; feature resolves strict STAT priority.
- [Phase 04]: Feature session store is per-scope/per-directory with explicit RowLoad Unloaded/Requested/Loaded state, bounded caches/index/tombstones, dirty coalescing, and scope/generation/server/epoch/attempt guards; render only reads cache and poll flushes one host snapshot per batch.
- [Phase 04]: Event/reconnect hooks are notification-only from official react/incoming; raw event mapping and shutdown-interrupt filtering stay in adapter while matching/coalescing/tombstone/reconnect rules live in feature.
- [Phase 04]: Registry stamp hashes session sources only while expanded rows exist and minute clock only while cached session/time rows render; view reads now_minute_ms once per build only for non-empty expanded rows.
- [Phase 04]: Working ring uses static ring on reduced_motion or settled_software; relative time uses Direction::Auto and append_control_description(age) with existing en/zh keys.
- [Phase 04]: Status & time Story observations use neutral fixtures and are model/Story evidence only (persists false); real-host/visual/live items remain pending/blocked.

### Pending Todos

- Complete attended real-host gate (native SQLite exit/restart, served Web localStorage reload, real local + distinct non-local scope) and narrow/theme/RTL visual matrices; see .planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md (all pending/blocked).

### Blockers/Concerns

- Web served real-host gate blocked/pending: missing wasm-bindgen CLI and packages/desktop/target/web bundle; wasm32 target is present in the 1.99.1 toolchain; Windows/wasm HostPlatform fallback risk unverified; no toolchain installed.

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

Last session: 2026-12-28T04:30:14.603Z
Stopped at: Completed 04-01-PLAN.md
Resume file: None
