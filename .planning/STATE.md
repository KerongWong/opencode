---
gsd_state_version: "1.0"
milestone: v1.1
milestone_name: Workspace Registry v2 收尾
current_phase: 10
current_phase_name: UI-06 添加后自动打开显式状态机与边缘 driver
status: planning
stopped_at: Phase 10 context gathered
last_updated: "2027-01-01T13:51:19.924Z"
last_activity: 2027-01-01
last_activity_desc: Phase 09 complete, transitioned to Phase 10
state_head: 2b6f736c7a6368af103e4bd698ff9ec9626fa962
progress:
  total_phases: 7
  completed_phases: 4
  total_plans: 21
  completed_plans: 21
  percent: 57
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2027-01-01)

**Core value:** Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state lives only in its own per-server-scope Registry document, while official projects, sessions, model input, and storage stay untouched.
**Current focus:** Phase 10 — UI-06 添加后自动打开显式状态机与边缘 driver

## Current Position

Phase: 10 — UI-06 添加后自动打开显式状态机与边缘 driver
Plan: Not started
Status: Ready to plan
Last activity: 2027-01-01 — Phase 09 complete, transitioned to Phase 10

Progress: [██████░░░░] 57%

### v1.1 Phases (6-12)

- [x] Phase 6: 会话缓存、事件桥与焦点恢复技术债清理
- [x] Phase 7: 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝
- [x] Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句
- [x] Phase 9: UI-05 会话水位线与 Show more
- [ ] Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver
- [ ] Phase 11: 独立孤立 expanded 维护 API 与 UI 入口
- [ ] Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账


## Performance Metrics

**Velocity:**
- Total plans completed: 27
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
| 08 | 9 | - | - |
| 09 | 4 | - | - |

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
| Phase 08 P01 | 20 min | 3 tasks | 4 files |
| Phase 08 P02 | 30 min | 3 tasks | 5 files |
| Phase 08 P03 | 50 min | 2 tasks | 0 files |
| Phase 08 P04 | 45 min | 3 tasks | 3 files |
| Phase 08 P05 | 35 min | 3 tasks | 7 files |
| Phase 08 P06 | 28 min | 3 tasks | 2 files |
| Phase 08 P07 | 30 min | 3 tasks | 0 files |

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
- [Phase 08]: Derived Debug on private Flight (AvailabilityState derives Debug and contains BTreeMap<String, Flight>) instead of dropping AvailabilityState Debug
- [Phase 08]: Replaced manual Default impl for ScopeAvailability with #[derive(Default)] and used !scopes.contains_key(scope) in seed_availability_for_fixture to satisfy feature clippy -D warnings (derivable_impls, unnecessary_get_then_check) without any #[allow]
- [Phase 08]: Kept ScopeAvailability Wave 1 minimal (machine field + row_forces_closed only, derive Default), leaving ScopeCycle, poll, pending_probe_wake_cancel, rendered_sessions_for, PROBE_WAKE_KEY, clear_rows and sync_identity to Wave 2/4 with their callers
- [Phase 08]: Story non-side smoke filters side chrome by actual playground-side path segment (paths are rune-frame/playground/playground-side...); both variants 0 and 4 non-side arrays match baseline byte-for-byte
- [Phase 08]: Did not run requirements.mark-complete; requirements-completed: [] because AVL-* IDs close centrally in Plan 08-07 after final-binary Gate G re-run
- [Phase 08]: ScopeCycle::ReadyL.l is the single round-L owner; no separate active_l field
- [Phase 08]: stale_l pool slot is invalidated only on LocationNotFoundError 404 and cleared only on non-empty successful /api/debug/location decode; adapter never caches L across rounds
- [Phase 08]: pending_wake_cancel flushed on real tx in all 3 after_stream arms plus armed_wake_due single-owner wake dedup min(in_flight deadlines, FetchingL deadline)
- [Phase 08]: Immediate UI-thread probe_client None fallback via push_and_wake (Row Transport; FetchL empty LResolved); fallback_for_item Row uses Inconclusive(Other)
- [Phase 08]: request_added_row and SingleRows deferred to 08-05 with actions.rs caller for zero dead_code and Wave 2 file scope; adapter on_reconnected stale comment deferred to 08-05
- [Phase 08]: Pre-Ready cleanup slot bump routed through bump_registry_slot so poll keeps one literal pixel_changed-guarded registry_mut; probe.rs uses core::time::Duration for zero std::time tokens
- [Phase 08]: Gate G passed on exact Wave 2 binary SHA 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501 with gate_g_pass true, G1-G9 honesty equations all true and zero repository source edits (files_modified [])
- [Phase 08]: Reconnect proof used proxy-sse-drop-warm-backend (primary warm-backend SSE drop; no backend-restart fallback; baseline_recomputed_after_server_restart false)
- [Phase 08]: L warm-up method was desktop-official-startup (no manual GET /api/config warm-up required)
- [Phase 08]: Per planner contract scope re-entry fresh-cycle evidence uses custom-mode-off-on-fresh-cycle (Custom mode off/on via Settings General mode cards) plus real stream reconnect, not a multi-server scope-switch UI click
- [Phase 08]: Offline SQL seed Method A inserted pre-archived project row (time_archived 1700000000000) plus git project and worktree rows while stopped; two fixture sessions created via POST /api/session on already-seeded official-git location BEFORE Boot 1 baseline so session_v2 baseline non-empty while zero session mutations in measured windows
- [Phase 08]: Gate G harness scripts, manifest, build-info and result.json retained under external-temp T/p8-gate for Plan 08-07 final-binary re-run; zero transport source fixes and zero git mutations
- [Phase 08]: Pre-edit Gate G binary SHA precondition bound and recorded in T/p8-verify/w4-gate-g-precondition.json before any 8B source edit; --verify-record re-verifies the SUMMARY/result.json/build-info.json chain without comparing rebuilt binaries
- [Phase 08]: open_ordered Vec in doc.visible() order alongside open_keys HashSet so reconnect reload, dirty refresh and lazy-load request loops iterate visible order deterministically while all request_row protected sets and membership tests use open_keys
- [Phase 08]: entries, dir_lru, dirty and row_index retention kept on visible_set per M-04 so unavailable or collapsed rows keep cached snapshots in memory without fetching
- [Phase 08]: expanded_changed derives effective_open from expanded and row_open so non-open rows cancel lingering Requested entries and the protected set equals State::open_keys
- [Phase 08]: row_index is rebuilt only from open applied_keys (subset of requested_keys subset of open_keys) during reconnect reload while pre-existing row_index retention stays visible_set guarded
- [Phase 08]: RoundTarget::SingleRows arm builds target rows only from pending_single.drain(..); empty target resets cycle to Idle(RoundTarget::AllVisible) and emits no BeginRound
- [Phase 08]: poll SingleRows arm uses a one-line manual drain loop instead of drain(..).collect() to satisfy clippy drain_collect -D warnings while keeping drain semantics
- [Phase 08]: availability.rs compacted by whitespace/line-join only to 519/520 lines after adding SingleRows, request_added_row and quick_new_disabled
- [Phase 08]: view workspace_row splits the El chain into header base, conditional unavailable header mid and trailing quick-new/More children so warning icon and label render between title and quick-new
- [Phase 08]: Audit reconciliations: rune.registry.* scoped unavailable key check; single-line sessionStatus macro call matches planned literal check
- [Phase 08]: 10/10 row_open consumers now switched; requirements-completed [] and requirements.mark-complete intentionally deferred to 08-07
- [Phase 08]: v11.rs variant 7 compaction was whitespace/line-join only preserving tokens/strings/El/evaluation order; non-side SHA equality proven for variants 0..7 and v7-v
- [Phase 08]: Variant 8 seeds after install via v11::seed_fixture -> seed_availability_for_fixture(s, &scope, rows_vec) with explicit ScopeCycle::Fixture and Vec by value
- [Phase 08]: seed_fixture calls feature prepare(s, 0.0) before seeding so first-frame poll_host_steps on_scope_leave does not clear seeded availability rows
- [Phase 08]: Pure availability_step trace is stack-local with fixed now literals and deterministic machine; ProbeTag cloned via find_map with zero assertions/panics in Story
- [Phase 08]: Main Story exactly 3 single-line insertions and 2 in-place edits -> 696 raw lines <=700 target <=720 hard, no new use/mod
- [Phase 08]: Final v11.rs 400 raw lines (goal <=400, Phase 8 check <=430, hard <=520); variant 7 untouched after compaction
- [Phase 08]: requirements-completed [] with requirements.mark-complete and centralized AVL close deferred to 08-07
- [Phase 08]: Final Phase 8 binary SHA-256 24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe bound across final-build-info, result-final, post8b-result and on-disk exe
- [Phase 08]: Final-binary Gate G re-run on 24a35746... passed G1..G9 with p07_final_scope source scope proof and 08-03 result.json/build-info.json preserved byte-identical
- [Phase 08]: Post-8B synthetic observations passed 27 observed checks with not_observed codes keyboard_menu_not_observed, rename_not_observed, drag_not_observed; no human-attended upgrade
- [Phase 08]: p07_final_scope.cjs 508-file snapshot and p07_final_audit.cjs are authoritative final scope/audit proofs; only 14 allowed production files differ and 08-07 modified zero repository source files
- [Phase 08]: Post8b Scenario C recreated k0 directory was removed again before Scenario D boot so Scenario D pre-stop k0/k3 Folder unavailable state held for AVL-06 inconclusive prior-preservation checks
- [Phase 08]: All 14 AVL-01..AVL-14 requirements marked complete only via official requirements.ready-ids + requirements.mark-complete after all gates and final-binary evidence; human-attended Phase 12 ACC-02..05 rows remain pending (manual/human-attended)
- [Phase 09]: UI-05 waterline in memory-only per-scope `ScopeState.waterlines` (never serialized): `effective = min(total, max(5, stored, required))`, lift for `working`/`approval`/`input`/selected at `index < 50`, Show more +5/tail-show-all with `N = total - effective` and `DC-18`/`DC-19` focus/nav contract; zero Registry storage writes on click/lift
- [Phase 09]: Verification canonicalized to passed after all 4 human-attendance rows were recorded skipped/deferred in 09-UAT.md and promoted to ROADMAP backlog 999.3–999.6 (Phase 12 ACC-02..05 ownership); lift_real_host_not_observed remains honestly flagged

### Pending Todos

- Complete remaining attended/manual real-host items in v1.1 acceptance (carry-over gate archives at `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` §8, `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md`, and Phase 4 deferred items). Human-attended rows must remain `pending (manual/human-attended)` until a human participates.

### Blockers/Concerns

- Non-blocking cross-phase fingerprint note (not a blocker): Phase 6 is officially `Complete` in ROADMAP (`4/4`), but `init.manager` reports its old `06-VERIFICATION.md` as `stale` (`phase_complete: false`) solely because Phase 7 legitimately edited 4 files in `06`'s `covered_files` (`lib.rs`, `state.rs`, adapter `registry.rs`, main Story). Phase 6 regression invariants were independently re-verified on the final tree in `07-VERIFICATION.md` (`passed`, 43/43). Later phase verifiers re-verify prior-phase non-regression invariants cumulatively; do NOT re-run Phase 6.
- None blocking Phase 10–12 progression. Scheduled scope items (owned by specific phases, not blockers): `BootedDirty`/Web Phase 4/`HostPlatform` bounded evaluations and `03-IN-01`/`04-UAT.md`/`ACC-06` single-owner reconciliation in Phase 12; `04-IN-01` non-attempt helper/`version` cleanup in Phases 11 (code) and 12 (disposition); Phase 09 human-attendance rows deferred to Phase 12 ACC-02..05 (ROADMAP backlog 999.3–999.6).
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

Last session: 2027-01-01T13:51:17.490Z
Stopped at: Phase 10 context gathered
Resume file: D:/01-project/02-opensource/opencode/.planning/phases/10-ui-06-driver/10-CONTEXT.md

## Operator Next Steps

- `$gsd-autonomous` run active: autonomously progress Phases 7 → 8 → 9 → 10 → 11 → 12 sequentially (smart discuss → UI design contract check → plan → execute → code review/fix → verify → transition; lifecycle audit/complete/cleanup after all phases). Per global `AGENTS.md` and project guardrails: never run `git add`/`git commit`, never add automated tests under `packages/desktop`, keep human-attended items `pending (manual/human-attended)` until a human participates.
