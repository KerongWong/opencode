---
gsd_state_version: "1.0"
milestone: v1.1
milestone_name: Workspace Registry v2 收尾
current_phase: 6
current_phase_name: 会话缓存、事件桥与焦点恢复技术债清理
status: executing
stopped_at: v1.1 roadmap created (Phases 6–12; 61/61 requirements mapped)
last_updated: "2026-12-30T09:20:56.262Z"
last_activity: 2026-12-30
last_activity_desc: Phase 6 execution started
state_head: 407d76668eb041e2fc5db310d0d7b9ca3561f85d
progress:
  total_phases: 7
  completed_phases: 0
  total_plans: 4
  completed_plans: 0
  percent: 0
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-30)

**Core value:** Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state lives only in its own per-server-scope Registry document, while official projects, sessions, model input, and storage stay untouched.
**Current focus:** Phase 6 — 会话缓存、事件桥与焦点恢复技术债清理

## Current Position

Phase: 6 (会话缓存、事件桥与焦点恢复技术债清理) — EXECUTING
Plan: 1 of 4
Status: Executing Phase 6
Last activity: 2026-12-30 — Phase 6 execution started

Progress: [░░░░░░░░░░] 0%

### v1.1 Phases (6-12)

- [ ] Phase 6: 会话缓存、事件桥与焦点恢复技术债清理
- [ ] Phase 7: 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝
- [ ] Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句
- [ ] Phase 9: UI-05 会话水位线与 Show more
- [ ] Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver
- [ ] Phase 11: 独立孤立 expanded 维护 API 与 UI 入口
- [ ] Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账


## Performance Metrics

**Velocity:**
- Total plans completed: 6
- Average duration: 15 min
- Total execution time: 0.6 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 1 | 1 | - | - |
| 2 | 1 | - | - |
| 3 | 1 | 17 min | 17 min |
| 04 | 2 | - | - |
| 05 | 1 | - | - |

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

- [v1.1 Planning]: Scope restoration — UI-05 waterline, UI-06 add-after-auto-open, and REG-10 directory availability are restored into v1.1 Active scope (superseding v1.0 CR-01 deferral bullets below for these three items); CR-02 `index < 50` is now live scope; orphan `expanded` cleanup is authorized only as an independent maintenance API/UI, never inside ordinary `remove` (Locked ADR unchanged).
- [v1.1 Planning]: `@` short paths (MENT-01..08 / A8) remain Closed / won't do (condition not met per spike 261230-jnp on pinned Rune `591bc516`); excluded from v1.1 implementation.
- [v1.1 Planning]: Global `AGENTS.md` no-`git add`/no-`git commit` rule applies to new-milestone and phase work unless the user explicitly instructs otherwise; planning artifacts are left in the working tree. Phase numbering continues at Phase 6.
- [v1.0 Planning — superseded for UI-05/UI-06/REG-10/orphan maintenance in v1.1]: Locked ADR — only first valid removal of an existing visible record sets `removedAt`, clears its own `expanded` key, reports changed, and writes; repeated removal/unregistrable path/no matching record (incl. orphan `expanded` key) is full no-op (Locked ADR rule itself still active; "no orphan cleanup API/UI this round" was v1.0-only).
- [v1.0 Planning — CR-01 deferrals lifted for UI-06/UI-05/REG-10 in v1.1]: CR-01 governed v1.0 scope only; D2 `@` short paths now closed/won't do.
- [v1.1 Planning]: CR-02 — waterline attention-lift boundary uses requirement-v2 `index < 50` (active requirement in v1.1).
- [Planning]: CR-03 — copy/undo uses HIST-01..05 regression-verify-only semantics over existing official capability; no reimplementation.
- [Planning]: A-1 Open tabs strip was an approved contract exception revising REG-05/UI-01 empty state; **superseded by quick task 261229-w80** which removed the strip from the custom sidebar. P1/D6 hydration gate and P2/D7 official read-only status projection approved.
- [Quick 261229-w80]: Removed the A-1 "Open tabs / 已打开标签" flat strip from the custom sidebar after live visual review showed it displaced the workspace-grouped tree; custom list now renders only registered workspaces and nested sessions, with empty state + Add local folder directly visible. Rebuilt isolated local Windows installer (`1be5c9fe...`), uncommitted.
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
- [Phase 04-02]: Closed G-04-4 via explicit feature-local `SessionFocusRestore` state machine (Idle/Tracking/PendingRestore), commit-time row-loss tracking, bounded 1.5s logical-clock keyed-wake restoration to owning/fallback visible workspace header or empty Add, with dialog/menu/user-intent/scope/disable guards; real-host verified on uncovered window (synthetic-attendance caveat); all edits left uncommitted (zero git add/commit).

### Pending Todos

- Complete remaining attended/manual real-host items in v1.1 acceptance (carry-over gate archives at `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` §8, `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md`, and Phase 4 deferred items). Human-attended rows must remain `pending (manual/human-attended)` until a human participates.

### Blockers/Concerns

- None blocking v1.1 requirements/roadmap. Known evaluation items in scope: Windows/wasm `HostPlatform` Linux-fallback path-registration limitation, Web Phase 4 projection, `BootedDirty` early-edit-before-Ready timing, and 03-IN-03 scroll late-content-growth auto-retry decision/fix.
- Human-attended real-host items (visual/theme/RTL/high-contrast/reduced-motion/narrow/dialog/Toast/Inbox/rapid-stress and live HIST-01..05 flows) cannot be closed by Story, code audit, or synthetic-attendance observations alone.
- Phase 04 review dispositions WR-01..WR-06 and IN-01..IN-04 open on record (04-IN-03 `:` prefix code path already exact-matched by 04-02 — verify and close disposition; see `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md`).

### Quick Tasks Completed

| # | Description | Date | Commit | Status | Directory |
|---|-------------|------|--------|--------|-----------|
| 261229-w80 | Remove A-1 open-tabs strip from custom sidebar; restore workspace-grouped tree matching requirement.md and reference images | 2026-12-29 | — | complete | [261229-w80-remove-a-1-open-tabs-strip-from-custom-s](./quick/261229-w80-remove-a-1-open-tabs-strip-from-custom-s/) |
| 261230-jnp | Read-only @ short path display-layer spike on pinned Rune 591bc516 (conditional feasibility; see summary) | 2026-12-30 | — | complete | [261230-jnp-short-path-display-layer-feasibility-spi](./quick/261230-jnp-short-path-display-layer-feasibility-spi/) |

## Deferred Items

Items acknowledged from v1.0 (UI-05, UI-06, REG-10, and independent orphan `expanded` maintenance were removed from this table on 2026-12-30 because v1.1 restores them into Active scope):

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| debug_sessions | session-list-event-flush-idle | diagnosed (occlusion/harness artifact per 04-UAT reconciliation; verify record) | 2026-12-29 | v1.0 |
| debug_sessions | session-row-focus-fallback-target | root_cause_found (G-04-4 closed in 04-02; reconcile 04-UAT record) | 2026-12-29 | v1.0 |
| uat_gaps | 04/04-UAT.md | diagnosed (reconcile in v1.1 bookkeeping) | 2026-12-29 | v1.0 |

### Closed / Won't Do

| Item | Decision | Date | Reason |
|------|----------|------|--------|
| `@` short paths (MENT-01..08 / A8, `REQ-file-mention-short-path`) | Closed / won't do | 2026-12-30 | Pinned Rune `591bc516` lacks per-pill display-label/help APIs; `display_pills` drops length-changed pills (`rune-edit/src/display.rs:404-407`). Spike 261230-jnp report in `.planning/quick/261230-jnp-short-path-display-layer-feasibility-spi/`; recorded in `TODOS.md`; no implementation started. |

## Session Continuity

Last session: 2026-12-30T08:26:17.716Z
Stopped at: v1.1 roadmap created (Phases 6–12; 61/61 requirements mapped)
Resume file: None

## Operator Next Steps

- v1.1 roadmap created and awaiting approval; then run `/gsd-discuss-phase 6` (no phase number reset; per global rule no git add/commit unless explicitly authorized; no git add/commit was performed during roadmap creation).
