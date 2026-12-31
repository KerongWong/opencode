---
gsd_state_version: "1.0"
milestone: v1.1
milestone_name: Workspace Registry v2 收尾
current_phase: 8
current_phase_name: REG-10 可用性探针、row_open 统一与关联延期子句
status: planning
stopped_at: "Paused by user: Phase 08 plans 01-04 written (01 validated, 02-04 pending mechanical check); 05-07 not yet written"
last_updated: "2026-12-30T20:15:05.097Z"
last_activity: 2026-12-31
last_activity_desc: Phase 07 complete, transitioned to Phase 8
state_head: 0fc62d358648b25ae782c53d92b6c606017acd64
progress:
  total_phases: 7
  completed_phases: 2
  total_plans: 8
  completed_plans: 8
  percent: 29
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-31)

**Core value:** Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state lives only in its own per-server-scope Registry document, while official projects, sessions, model input, and storage stay untouched.
**Current focus:** Phase 8 — REG-10 可用性探针、row_open 统一与关联延期子句

## Current Position

Phase: 8 — REG-10 可用性探针、row_open 统一与关联延期子句
Plan: Not started
Status: Ready to plan
Last activity: 2026-12-31 — Phase 07 complete, transitioned to Phase 8

Progress: [███░░░░░░░] 29%

### v1.1 Phases (6-12)

- [x] Phase 6: 会话缓存、事件桥与焦点恢复技术债清理
- [x] Phase 7: 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝
- [ ] Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句
- [ ] Phase 9: UI-05 会话水位线与 Show more
- [ ] Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver
- [ ] Phase 11: 独立孤立 expanded 维护 API 与 UI 入口
- [ ] Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账


## Performance Metrics

**Velocity:**
- Total plans completed: 14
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
| 06 | 4 | - | - |
| 07 | 4 | - | - |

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
| Phase 06 P04 | 40 min | 3 tasks | 1 files |
| Phase 07 P01 | 6 min | 2 tasks | 2 files |
| Phase 07 P02 | 8 min | 3 tasks | 6 files |
| Phase 07 P03 | 7 min | 2 tasks | 2 files |
| Phase 07 P04 | 23 min | 3 tasks | 2 files |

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
- [Phase 06]: Record only this run's own verified evidence in 04-REVIEW-DISPOSITION.md Source cells, replacing prior interrupted run Source cells (committed in checkpoint 0fc62d3586) that cited an unverified Windows binary SHA and timings
- [Phase 06]: Close WR-01 skipped and WR-02 through WR-06, IN-02, IN-03 fixed; keep IN-01 open (helper/version cleanup deferred to Phase 11/12) and IN-04 open (Phase 7 ScrollState), with counts open 2, fixed 7, skipped 1, deferred 0, total 10
- [Phase 06]: On macOS use packages/desktop as cwd for every cargo/script command, bash scripts/guardrails.sh and the two exact web.ps1 -Check constituent commands, and never run cargo test or add tests
- [Phase 06]: Perform real-host synthetic-attendance WR-02 observation on a native --live window driven by Rune --inspect-socket read-only find/tree plus HTTP form API, isolated RUNE_DIRS_ROOT and isolated server DB/ports under approved external temp, with child spawned after desktop SSE connection so official session.created supplies parent knowledge
- [Phase 06]: Make zero git add/git commit/branch mutations per root AGENTS.md and plan prohibitions; record commits: 0 and update tracking markdown only via non-git gsd_run query verbs
- [Phase 06 review-fix]: Code-review `--fix --auto` closed CR-01 (candidate-only trim to 224 matching `directory_trim_needed` so it converges without per-frame slot bumps), WR-01 (`poll` runs focus restore on real frame `tx`; `prepare` runs only focus-free `poll_host_steps` so `PendingRestore` effects are not dropped on `Tx::default()`), WR-02 (`reindex_directories` from rendered `grouped` rows preserving `seq` and assigning new `seq` in ascending activity), WR-03 (full visible-expanded `protected` set); only necessity-only items remain open in `06-REVIEW-DISPOSITION.md` (all uncommitted, zero git add/commit).
- [Phase 07]: Explicit pure `ScrollState` machine (`scroll.rs`) implements locked `DC-14` Option A (bounded `<=2.0s` logical-clock retry with finite cap; exact `offset != state.saved` for user `Direct`/`Momentum`; `input_waiting()` cancels without persisting clamped offset; `99999` stored `value`/`updated_at` byte-identical; wake `SCROLL_RESTORE_WAKE_KEY` only while restoring on real `tx`).
- [Phase 07]: Two-stage scheduler: `after_stream` in `DERIVE_TIMELINE` `.after_all(&["tick.stream", "jobs.poll"])` runs `flush_loads` → `sync_spelling` → `scroll::drain` once per frame on real `tx` (mode-off/scope-switch cancel wakes via `pending_scroll_wake_cancel` flushed on real `tx`); `poll` keeps hydration/drag and ends with `focus::poll_focus_restore` on real `tx`; `prepare` stays focus-free on `Tx::default()`.
- [Phase 07]: `DialogState` 7 exhaustive no-`_` helpers replace scattered variant matches in the 4 close/disabled consumers; `apply_change`/`register_in` clone candidate first (pre-fold `machine_saved`), early-return `false` on `!changed` with zero `registry_mut`/storage write, single commit when changed; `ScopeState.scroll: RefCell<ScrollState>` keeps `ScopeState` out of `PartialEq` doc equality.
- [Phase 07]: Story variant `7` (`"Scroll restore & retry"`, `v11.rs` + `mod v11;` net +8 lines to 693 raw lines) keeps `VARIANTS[0..=6]`/existing `KEYS` byte-identical; non-`playground/playground-side` Story elements byte-identical for `0..=6` per `07-UI-SPEC.md:450` fallback (Rune sidebar chrome legitimately adds `playground-variant-7` and `playground-trigger-v`); code review `clean` (0 findings) and UI review 23/24 (0 blockers).
- [Phase 07]: Real-host synthetic-attendance A/B/C (gated by C1) passed on binary SHA `3bf471bf…fe059` (`rh_closure_pass: true`; honest flags `late_growth_observed=false`, C2 `was_in_flight_at_injection=false`, D `tree.reduced_motion=false` recorded); `03` `IN-02`/`IN-03` and `04` `IN-04` closed `fixed` (`IN-01` kept `open`), `DBT-01` marked complete via `requirements.mark-complete`, verification `passed` (43/43 must-haves), zero git commits.

### Pending Todos

- Complete remaining attended/manual real-host items in v1.1 acceptance (carry-over gate archives at `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` §8, `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md`, and Phase 4 deferred items). Human-attended rows must remain `pending (manual/human-attended)` until a human participates.

### Blockers/Concerns

- Non-blocking cross-phase fingerprint note (not a blocker): Phase 6 is officially `Complete` in ROADMAP (`4/4`), but `init.manager` reports its old `06-VERIFICATION.md` as `stale` (`phase_complete: false`) solely because Phase 7 legitimately edited 4 files in `06`'s `covered_files` (`lib.rs`, `state.rs`, adapter `registry.rs`, main Story). Phase 6 regression invariants were independently re-verified on the final tree in `07-VERIFICATION.md` (`passed`, 43/43). Later phase verifiers re-verify prior-phase non-regression invariants cumulatively; do NOT re-run Phase 6.
- None blocking Phase 8–12 progression. Scheduled scope items (owned by specific phases, not blockers): `04-WR-05` `open`/`row_open` reload switch in Phase 8; `BootedDirty`/Web Phase 4/`HostPlatform` bounded evaluations and `03-IN-01`/`04-UAT.md`/`ACC-06` single-owner reconciliation in Phase 12; `04-IN-01` non-attempt helper/`version` cleanup in Phases 11 (code) and 12 (disposition).
- Open non-blocking review leftovers: `03-REVIEW-DISPOSITION.md` has only `IN-01` open (`open:1, fixed:6`, `IN-02`/`IN-03` closed `fixed` in Phase 7); `04-REVIEW-DISPOSITION.md` has only `IN-01` open (`open:1, fixed:8, skipped:1`, `IN-04` closed `fixed` in Phase 7); `06-REVIEW-DISPOSITION.md` retains only necessity-only `open` rows outside `critical_warning` scope.
- Human-attended real-host items (visual/theme/RTL/high-contrast/reduced-motion/narrow/dialog/Toast/Inbox/rapid-stress and live HIST-01..05 flows) cannot be closed by Story, code audit, or synthetic-attendance observations alone and stay `pending (manual/human-attended)` for Phase 12 acceptance (non-blocking for code phases).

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

Last session: 2026-12-30T20:15:04.772Z
Stopped at: Paused by user: Phase 08 plans 01-04 written (01 validated, 02-04 pending mechanical check); 05-07 not yet written
Resume file: None

## Operator Next Steps

- `$gsd-autonomous` run active: autonomously progress Phases 7 → 8 → 9 → 10 → 11 → 12 sequentially (smart discuss → UI design contract check → plan → execute → code review/fix → verify → transition; lifecycle audit/complete/cleanup after all phases). Per global `AGENTS.md` and project guardrails: never run `git add`/`git commit`, never add automated tests under `packages/desktop`, keep human-attended items `pending (manual/human-attended)` until a human participates.
