---
phase: 06-session-cache-event-focus-debt
plan: 02
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, focus-restore, WR-04, DBT-05, tech-debt, logical-clock, module-extraction]
requires:
  - phase: 04-session-projection-status-relative-time
    provides: SessionFocusRestore machine, keyed-wake restoration and commit-time on_focus_change loss tracking
  - phase: 06-session-cache-event-focus-debt
    provides: 06-01 session_cache split and refresh seams (baseline tree before focus extraction)
provides:
  - feature-owned focus.rs with SessionFocusRestore machine, SESSION_FOCUS_WAKE_KEY, rendered-owner helpers, poll_focus_restore and row_focus_lost
  - WR-04 zero-bump focus polling: logical now from poll/prepare, commit-time tx.clock()/tx.input_waiting(), single registry_mut write only when next != before, zero-allocation Idle fast exit, lazy visible_directory_keys and one owner scan per needed key
  - borrowed exact session_elem_matches element-key comparison without colon splitting; restored_target key == dir_key preserved
  - prepare(host, now: f64) forwarding the adapter AppEnv::clock() value into poll
affects: [Phase 6 plans 03-04, Phase 8/11 focus-restore and stamp-isolation work, 06-04 full verification, WR-04/04-IN-03 disposition bookkeeping]
actuals:
  tokens: 10433
  tasks: 2
  commits: 0
tech-stack:
  added: []
  patterns:
    - "focus.rs owns the pure SessionFocusRestore machine plus poll_focus_restore/row_focus_lost; state.rs re-exports SessionFocusRestore to keep crate paths stable"
    - "Per-frame focus polling reads host.registry() only, clones the small state, steps a local next, and calls host.registry_mut() at most once iff next != before"
    - "Idle with non-session focus or open overlays returns before any focus-string clone, visible_keys build or session scan; owner scans are computed once per needed key and visible_directory_keys lazily"
    - "rendered_session_owner matches exact full element keys through borrowed session_elem_matches (prefix + exact dir_key + ':' + exact session.id); allocated owner tuple only on a real match"
    - "row_focus_lost reads tx.clock()/tx.input_waiting() at commit time and writes back only on state change"
key-files:
  created:
    - packages/desktop/features/workspace-registry/src/focus.rs
  modified:
    - packages/desktop/features/workspace-registry/src/state.rs
    - packages/desktop/features/workspace-registry/src/row_view.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/apps/desktop/src/workspace/registry.rs
key-decisions:
  - "Moved the pure focus machine unchanged in semantics into focus.rs and kept a pub(crate) use re-export in state.rs so ScopeState and lib.rs imports resolve without broad path churn"
  - "Kept session_elem_matches as a borrowed helper taking &RegistrySession so the comparison is literally rest == session.id and allocates the owned (dir_key, elem_key) tuple only on an actual match"
  - "Applied the applied-effect bool from apply_focus_effect only for real tx.focus/wake_at_key/cancel_wake actions, OR-ed with the state-write bool so genuine transitions report redraw while steady frames return false"
  - "Preserved poll_focus_restore as the last INGEST_HYDRATE poll step and kept commit-time .on_focus_change row_focus_lost tracking unchanged in placement"
  - "Kept restored_target's exact key == dir_key check and passive_position's registry-row- element-key prefix check unchanged"
patterns-established:
  - "Focus state polling clones the small machine state from host.registry(), steps a local copy, and writes back via a single registry_mut only on next != before"
  - "Fast-exit gate for Idle non-session focus avoids all per-frame focus allocations and session scans"
  - "Lazy visible_directory_keys and single-owner-scan reuse for Tracking steady frames prevent per-frame format!/scan churn"
requirements-completed: [DBT-05]
coverage:
  - id: D1
    description: "Focus-restore machine, wake key, rendered-owner helpers, poll_focus_restore and row_focus_lost extracted into focus.rs; state.rs/row_view.rs/lib.rs slimmed and updated"
    requirement: DBT-05
    verification:
      - kind: other
        ref: "Task 1 + Task 2 source gates PASS; cargo check -p opencode-feature-workspace-registry --offline exit 0; line counts focus.rs 487, state.rs 476, row_view.rs 139, lib.rs 533, adapter registry.rs 554"
        status: pass
    human_judgment: true
    rationale: "Runtime/Story and real-host proof (idle stamp stability, G-04-4 Cases A-F) is reserved for 06-04/final acceptance; 06-02 evidence is build-check plus code audit only."
  - id: D2
    description: "WR-04 zero-bump steady-state focus polling with logical now, single write on next != before, zero-allocation Idle fast exit, lazy visible keys, exact borrowed owner matching, and commit-time tx clock/input"
    requirement: DBT-05
    verification:
      - kind: other
        ref: "Code audit focus.rs: poll_focus_restore fast exit/owner scan/lazy visible keys/single registry_mut; session_elem_matches rest == session.id; row_focus_lost tx.clock()/tx.input_waiting(); source gates confirm no stored focus_clock/focus_user_input and no colon splitting"
        status: pass
    human_judgment: true
    rationale: "Idle slot-version/stamp sampling beyond 100 polls and focus matrix re-run are real-host checks deferred to 06-04; 06-02 records code audit and compile evidence only."
  - id: D3
    description: "prepare(host, now: f64) forwards the real logical clock and adapter sync passes AppEnv::clock via s.clock()"
    requirement: DBT-05
    verification:
      - kind: other
        ref: "Source gates confirm prepare(host, now: f64), poll(host, now, ...), adapter AppEnv import and let now = s.clock(); prepare(s, now); cargo check -p opencode-desktop --offline exit 0"
        status: pass
    human_judgment: true
    rationale: "Real-host startup/setup clock behavior is verified in later real-host acceptance; this plan verifies source and compile only."
# Metrics
duration: not instrumented (start timestamp not recorded)
completed: 2026-12-30
status: complete
---

# Phase [6] Plan [02]: [Focus extraction and WR-04 zero-bump focus polling] Summary

**Extracted the focus-restore machine and edge helpers into focus.rs, removed stored focus clock/input fields, implemented WR-04 zero-bump steady-state polling with exact borrowed owner matching, and wired the real logical clock through prepare(host, now).**

## Performance

- **Duration:** not instrumented (plan start timestamp was not recorded before first edit)
- **Started:** not recorded
- **Completed:** 2026-12-30
- **Tasks:** 2 completed
- **Files modified:** 5 (1 created, 4 modified)

## Evidence Classes (kept separate)

### Build-check
- `cargo check -p opencode-feature-workspace-registry --offline` (working directory `packages/desktop`): exit 0, `Finished dev profile`, zero warnings from the feature crate.
- `cargo check -p opencode-desktop --offline` (working directory `packages/desktop`): exit 0, `Finished dev profile`. Output contained only pre-existing warnings in unrelated crates/files (`session-view`, `opencode-plugin-runtime`, `timeline-extras`, and existing unused/dead-code warnings in desktop modules); no warning named `workspace-registry` or `workspace/registry.rs`.
- Fast local loop only: no full build, clippy, guardrails or `web.ps1 -Check` run here; those are intentionally deferred to `06-04-PLAN.md`.

### Code audit
- Task 1 + Task 2 source gates script: `TASK1+TASK2 VERIFY PASS` (all 21 checks observed):
  - Absent: `focus_clock` / `focus_user_input` in `state.rs` and `lib.rs`; `split(':')` / `split_once(':')` in `focus.rs`; `poll(host, 0.0` in `lib.rs`; `prepare(s);` in adapter `registry.rs`.
  - Present: `tx.clock()` and `tx.input_waiting()` in `focus.rs`; `SESSION_FOCUS_WAKE_KEY`; `session_elem_matches`; literal `rest == session.id`; `crate::focus::poll_focus_restore` in `lib.rs`; `row_focus_lost` in `row_view.rs`; `pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64)`; adapter `AppEnv`, `let now = s.clock();`, `prepare(s, now)`.
- Raw physical line counts (observed):
  - `packages/desktop/features/workspace-registry/src/focus.rs`: 487 (new)
  - `packages/desktop/features/workspace-registry/src/state.rs`: 476
  - `packages/desktop/features/workspace-registry/src/row_view.rs`: 139
  - `packages/desktop/features/workspace-registry/src/lib.rs`: 533
  - `packages/desktop/apps/desktop/src/workspace/registry.rs`: 554
  - All <= 760 target / 800 hard cap.
- Forbidden-pattern scan across the five touched files: no `#[test]`, `#[cfg(test`, `use crate::*`, `allow(dead_code)`, `try_get_mut_untracked`, `next_attempt`, `focus_clock`, `focus_user_input`, or colon-splitting tokens.
- WR-04 structure confirmed by reading `focus.rs`:
  - `poll_focus_restore` reads `host.registry()` (`dialog`/`menu`/`focus_restore`) and `tx.focused()`; returns `false` before cloning focus strings, building `visible_directory_keys`, or scanning sessions when `before` is `Idle` and overlays are open, focus is absent, or focus does not start with `registry-row-session:`.
  - Owner scans: `Idle` scans the focused key once; `Tracking` scans the tracked key once and reuses that owner tuple when focus equals the tracked row, otherwise scans the focused key once; `PendingRestore` and overlays-open paths skip owner scans. `visible_directory_keys` is computed only for `PendingRestore` or missing tracked row in `Tracking`.
  - State write: `let mut next = before.clone(); session_focus_step(...);` then `host.registry_mut()` only inside `if next != before`, writing `focus_restore` once; returns `wrote | apply_focus_effect(tx, effect)` where `apply_focus_effect` returns `acted` only for real `tx.focus` / `wake_at_key` / `cancel_wake` calls.
  - `rendered_session_owner` uses `session_elem_matches` (`strip_prefix("registry-row-session:")`, `strip_prefix(dir_key)`, `strip_prefix(':')`, `rest == session.id`) and returns `Some((key, elem_key.to_owned()))` only on a match; `restored_target` retains `key == dir_key`.
  - `row_focus_lost` reads `now = tx.clock()` and `user_input = tx.input_waiting()` directly from `tx`, clones `before` from `host.registry()`, computes row-still-rendered/focused owner only when overlays are closed (and focused owner only when row still rendered), lazily builds `visible_directory_keys`, and writes `focus_restore` once only when `next != before`.
  - `poll_focus_restore` remains the last call in `poll` (`lib.rs` line 444) and `.on_focus_change` still calls `crate::focus::row_focus_lost` at commit time in `row_view.rs`.
- No `focus.rs` new prefix family; no new dependencies; no edits to `react.rs`, `incoming.rs`, `session/events/mod.rs`, `shell/tabs/actions.rs`, Cargo files, or pinned dependencies.

### Model/Story
- Not run in 06-02. No Story/Model or real-host claims are made here; idle stamp/version sampling and G-04-4 Cases A–F remain deferred to later Phase 6/final verification (`06-04-PLAN.md`).

### Git
- No `git add`, `git commit`, branch, reset, stash, or worktree operations performed (executor override).
- `git diff --cached --name-only` remains empty.
- Only the five plan files were touched in code; pre-existing dirty planning files (`PROJECT.md`, `ROADMAP.md`, `STATE.md`, `state.json`, `TODOS.md`, `.planning/research/**`, `.planning/quick/**`) and pre-existing Wave 1 changes (`sessions.rs`, `session_cache.rs`) were left untouched.

## Accomplishments
- Created `packages/desktop/features/workspace-registry/src/focus.rs` (487 lines) holding `SESSION_FOCUS_WAKE_KEY`, `SESSION_FOCUS_WINDOW_SECS`, `SESSION_FOCUS_PROMPT_GRACE_SECS`, `SESSION_FOCUS_MAX_ASKS`, `FOCUS_EPS`, `SessionFocusRestore`, `FocusFrame`, `SessionFocusEvent`, `WakeDirective`, `SessionFocusEffect`, `session_focus_step`, all pure transition helpers, `rendered_session_owner`, `session_elem_matches`, `visible_directory_keys`, `apply_focus_effect`, `poll_focus_restore`, and `row_focus_lost`.
- Removed the focus machine block (236 lines) and stored `focus_clock`/`focus_user_input` fields and initializers from `state.rs`; retained `pub(crate) use crate::focus::SessionFocusRestore;` and `ScopeState.focus_restore` field.
- Slimmed `row_view.rs` to session-row markup only (139 lines), removing the focus constants/imports/helpers and routing the `.on_focus_change` closure through `crate::focus::row_focus_lost`; deleted `row_view.rs` `SESSION_FOCUS_WAKE_KEY`, owner/visible/effect/poll/row-lost definitions.
- Updated `lib.rs`: `pub(crate) mod focus;`, focus wake cancel references to `crate::focus::SESSION_FOCUS_WAKE_KEY`, removed clock/input reset writes in `clear_disabled_state` and scope-change while keeping `focus_restore` reset and single wake cancel, kept `crate::focus::poll_focus_restore(host, now, tx)` last in `poll`, and changed `prepare` to `prepare(host: &mut dyn WorkspaceRegistryHost, now: f64)` forwarding `now`.
- Updated adapter `workspace/registry.rs`: imported `AppEnv` and changed `sync` to `let now = s.clock(); let _ = opencode_feature_workspace_registry::prepare(s, now);`.

## Task Commits

No commits were created (executor override explicitly forbids `git add`/`git commit`):

1. **Task 1: Extract focus.rs and implement WR-04 zero-bump focus polling and commit-time restoration** — `—` (not committed by instruction)
2. **Task 2: Pass real logical clock into prepare(host, now) and update adapter sync** — `—` (not committed by instruction)

**Plan metadata:** `—` (not committed by instruction)

_All changes remain uncommitted in the working tree for orchestrator verification._

## Files Created/Modified
- `packages/desktop/features/workspace-registry/src/focus.rs` — new focus module: pure `SessionFocusRestore` machine and helpers, wake key, WR-04 `poll_focus_restore`/`row_focus_lost`, borrowed exact `session_elem_matches` rendered-owner lookup, lazy visible keys, acted-only `apply_focus_effect`
- `packages/desktop/features/workspace-registry/src/state.rs` — removed focus machine block and stored clock/input fields; re-exports `SessionFocusRestore` from `focus`
- `packages/desktop/features/workspace-registry/src/row_view.rs` — session-row markup only; delegates commit-time focus loss to `crate::focus::row_focus_lost`
- `packages/desktop/features/workspace-registry/src/lib.rs` — declared `focus` module, updated wake/poll references, removed clock/input resets, added `prepare(host, now)`
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — imports `AppEnv`; `sync` reads `s.clock()` into `prepare(s, now)`

## Decisions Made
- Moved the pure machine into `focus.rs` with crate-internal visibility and re-exported `SessionFocusRestore` from `state.rs`, avoiding path churn in `state.rs`/`lib.rs`.
- Implemented `session_elem_matches` taking `&RegistrySession` so the exact comparison is literally `rest == session.id` (required by the gate) while remaining a borrowed zero-allocation check that returns the owned owner tuple only on match.
- Reused the single tracked-row owner lookup as `focused_row` when focus is on the tracked row to eliminate the duplicate per-frame scan; skipped owner scans for `PendingRestore` and open overlays and built `visible_directory_keys` lazily.
- Kept `apply_focus_effect` returning actual action truth (`tx.focus`/`wake_at_key`/`cancel_wake`) and combined it with the state-write bool via `|` so effect application always happens while steady frames report false.
- In `row_focus_lost` lazily limited owner/visible scans to branches that actually consume them; kept the commit-time logical clock/input reads direct from `tx`.
- Preserved `restored_target`'s exact `key == dir_key` comparison and `passive_position`'s `registry-row-` element-key prefix check unchanged.

## Deviations from Plan

None - plan executed exactly as written (no auto-fix deviations; builds passed on first check).

## Issues Encountered
- None. `cargo check -p opencode-feature-workspace-registry --offline` and `cargo check -p opencode-desktop --offline` both succeeded; the desktop check emitted only pre-existing warnings in unrelated files, none in the touched files.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- `focus.rs` provides the WR-04 focus polling/commit seam for later Phase 6 plans and final verification; `lib.rs` keeps `poll_focus_restore` at its verified INGEST_HYDRATE position and `prepare(host, now)` accepts the real logical clock.
- Full build/clippy/guardrails/web-check, manual untracked guard checks, idle stamp/version sampling and G-04-4 Cases A–F remain owned by `06-04-PLAN.md` (not claimed here).

## Self-Check: PASSED

- [x] `focus.rs` exists (487 lines) and owns the focus machine, wake key, rendered-owner helpers, `poll_focus_restore`, and `row_focus_lost`
- [x] `state.rs` (476), `row_view.rs` (139), `lib.rs` (533), adapter `registry.rs` (554) modified as specified; all <= 760 lines
- [x] Task 1 and Task 2 source-gate scripts pass with observed output recorded above
- [x] `cargo check -p opencode-feature-workspace-registry --offline` exits 0 with zero warnings; `cargo check -p opencode-desktop --offline` exits 0 with only pre-existing unrelated warnings
- [x] Zero test attributes/files/mocks added; zero `use crate::*`; no `#[allow(dead_code)]`; no dependency/Cargo edits
- [x] No git staging/commits/branch/worktree operations performed; `git diff --cached --name-only` empty; unrelated dirty planning files untouched
- [x] Model/Story and real-host verification not claimed (explicitly deferred to 06-04/final acceptance)
