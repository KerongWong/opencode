---
phase: 07-scrollstate-after-stream-dialogstate-apply-change
plan: "01"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, scroll-state-machine, explicit-state-machine, scroll-restore, DC-14, DBT-01, tech-debt]
requires:
  - phase: 06-session-cache-event-focus-debt
    provides: Phase 6 focus.rs extraction and poll/prepare focus separation (poll_focus_restore on real tx in poll, focus-free poll_host_steps on Tx::default() in prepare) plus Phase 6 uncommitted review-fix sessions.rs/session_cache.rs working-tree state pinned by SHA-256
provides:
  - Pure explicit scroll restoration machine module scroll.rs (ScrollPhase, ScrollState + ScrollState::new, ScrollInput, ScrollEvent, ScrollEffect, scroll_step) implementing the locked DC-14 Option A transition table
  - Crate-root public re-export of the six pure machine symbols via private `mod scroll;` and `pub use scroll::{...};` in lib.rs so external Story code (later plans) can import them
  - Pre-edit headless Story `--tree` baselines for variants 0..6 and 17-file protected SHA-256 manifest in approved external temp for Plan 07-04 byte-identical comparison
affects: [Phase 7 Plan 07-02 (edge runner drain/SCROLL_RESTORE_WAKE_KEY, ScopeState RefCell<ScrollState>, view/state/actions wiring, after_stream), Phase 7 Plan 07-03 (Story variant 7 pure trace consuming crate-root machine exports), Phase 7 Plan 07-04 (final build/guardrails/Story/real-host gates and baseline cmp + cleanup), 04-IN-04 / 03-IN-02 explicit ScrollState conversion, 03-IN-03 DC-14 Option A verification]
actuals:
  tokens: 50921
  basis: touched
  tasks: 2
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - "Explicit enum phase machine (ScrollPhase variants carry only valid fields) inside plain-field ScrollState with pure scroll_step(&mut ScrollState, ScrollEvent) -> Vec<ScrollEffect> performing zero I/O, zero Tx/host/storage calls, zero clock reads (event now only)"
    - "RESTORE_EPS = 0.5 restricted exclusively to landed and max comparisons; user Observed persistence uses exact offset != state.saved and writes exact offset into state.saved"
    - "DC-14 Option A bounded retry: fixed deadline (now + 2.0s) set once on entering Restoring, shared retries counter (< 32) across Observed max-growth and Tick due branches, budget exhaustion to Landed + CancelWake with zero Persist and zero ScrollTo"
    - "No-git sequential execution: all deliverables left uncommitted with empty git index and commits: 0; evidence classes kept strictly separate"
key-files:
  created:
    - packages/desktop/features/workspace-registry/src/scroll.rs
  modified:
    - packages/desktop/features/workspace-registry/src/lib.rs
key-decisions:
  - "Kept Wave 1 scroll.rs strictly limited to the pure machine surface (no SCROLL_RESTORE_WAKE_KEY, drain, push_scroll_input, or impl State) and lib.rs delta to exactly `mod scroll;` plus the single crate-root `pub use` line so zero allow(dead_code) and zero dead-code warnings are needed"
  - "Matched `state.phase` by Copy field bindings (all ScrollPhase fields are f64/u8) with early returns and explicit exhaustive variant arms in scroll_step, preserving started_at/deadline and avoiding Default on ScrollPhase"
  - "Stored pre-edit baselines, protected-sha256.txt and p01_audit.cjs outside the repository under approved external temp (/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-baseline and p7-verify) and retained them for Plan 07-04"
  - "Left DBT-01 unmarked in REQUIREMENTS.md because requirements.ready-ids returned ready=[] and blocked=[DBT-01] (DBT-01 is shared by 07-01..07-04 and requires real-host verification); recorded commits: 0 per no-git override"
patterns-established:
  - "Private machine constants (RESTORE_WINDOW_SECS, RESTORE_RETRY_SECS, MAX_RESTORE_RETRIES, RESTORE_EPS) and helpers (sanitize_nonneg, is_user_source) stay module-private while only the six public machine types/scroll_step are re-exported at crate root"
  - "External-temp Node brace-matching structural audit (p01_audit.cjs) verifies scroll_step purity tokens, user-branch zero RESTORE_EPS, shared retry cap/deadline guards and Wave 1 lib.rs scope without adding any tests to packages/desktop"
requirements-completed: []
coverage:
  - id: D1
    description: "Pre-edit headless Story --tree baselines for Workspaces/Registry variants 0..6 (Empty, Lifecycle, Damaged document, No-op guard, Sorting, fold and scroll, Path boundaries, Status & time) plus 17-entry protected-sha256.txt captured in external temp before any .rs edit, with pinned Phase 6 sessions.rs/session_cache.rs hashes verified"
    verification:
      - kind: other
        ref: "From packages/desktop (before .rs edits): cargo build -p opencode-desktop --offline (exit 0, 0.46s) and 7x ./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --playground 'Workspaces/Registry' --variant '<name>' --settle --at 1.0 --tree <p7-baseline>/v{0..6}.json (all exit 0); shasum -a 256 -c protected-sha256.txt (17/17 OK)"
        status: pass
    human_judgment: true
    rationale: "Baseline files and hashes were verified on disk and match pinned Phase 6 hashes; byte-identical regression comparison after variants/wiring changes is deliberately executed in Plan 07-04, not self-certified here."
  - id: D2
    description: "New pure scroll.rs machine module (4-variant ScrollPhase, plain-field ScrollState + new, 2-variant ScrollInput, 7-variant ScrollEvent, 4-variant ScrollEffect, pure scroll_step) and minimal lib.rs wiring (`mod scroll;` + exact crate-root `pub use` of the six symbols) preserving all Phase 6 uncommitted lib.rs edits"
    verification:
      - kind: other
        ref: "packages/desktop/features/workspace-registry/src/scroll.rs (260 lines) and lib.rs (543 lines, +2 lines at :23 and :27); rg -qF positive symbol/export gates in Task 1 <automated> (exit 0); p01_audit.cjs shape/table/purity checks (p01-code-audit: OK)"
        status: pass
    human_judgment: true
    rationale: "Static structure, purity and transition-table rules were verified by clippy and brace-matched audit; behavioral Story variant 7 traces and real-host scroll behavior are delivered and proven in Plans 07-03 and 07-04 respectively, and DBT-01 is not marked complete in this plan."
  - id: D3
    description: "Wave 1 focused verification gates pass: feature cargo check and clippy -D warnings with zero diagnostics and zero allow(dead_code)/tests, line budgets met (scroll.rs 260 <= 520 target and <= 760 cap; lib.rs 543 <= 760), p01-code-audit OK, all 17 protected SHA-256 checks OK, forbidden Phase 7 surface diffs empty, git index empty and commits: 0"
    verification:
      - kind: other
        ref: "Task 1 <automated> subshell exit 0 (cargo check 0.92s, clippy -D warnings 0.51s, both zero feature diagnostics) and Task 2 <automated> subshell exit 0 (p01-code-audit: OK, 17x SHA OK, empty pathspec git diff and empty git diff --cached --name-only)"
        status: pass
    human_judgment: true
    rationale: "Build/static checks and code audits are deterministic and passed, but full phase build/guardrails/web gates, Story byte-identical and trace checks, and real-host verification run in Plan 07-04 with final sign-off by verify-work."
# Metrics
duration: 6 min
completed: 2026-12-31
status: complete
---

# Phase 07 Plan 01: Pre-edit Baselines and Pure ScrollState Machine Summary

**Captured pre-edit Story `0..6` trees and protected SHA-256 baselines in external temp, then landed the pure `DC-14` Option A `scroll_step` state machine (`scroll.rs`) with minimal crate-root exports and zero warnings, zero tests, and zero git commits.**

## Performance

- **Duration:** 6 min (through SUMMARY self-check pass)
- **Started:** 2026-12-30T18:52:31Z
- **Completed:** 2026-12-30T18:57:55Z (UTC self-check pass time; local date 2026-12-31)
- **Tasks:** 2/2
- **Files modified:** 2 repository source files (`scroll.rs` created, `lib.rs` 2 lines added) + this SUMMARY and non-git tracking files

## Accomplishments

- Captured genuine pre-edit baselines before any `.rs` edit: rebuilt `opencode-desktop` offline on the pre-Phase-7 working tree (exit 0), exported all 7 `Workspaces/Registry` variants `0..6` headless `--tree` JSON snapshots (`v0.json`..`v6.json`, each exit 0, non-empty) and wrote the 17-file `protected-sha256.txt` manifest to `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-baseline` (outside the repository), with `sessions.rs` (`b9768dbd...`) and `session_cache.rs` (`6fa0a8dd...`) matching the Phase 6 uncommitted review-fix hashes exactly.
- Created `packages/desktop/features/workspace-registry/src/scroll.rs` (260 raw lines — under the <=520 target and <=760 hard budget) implementing the exact `07-UI-SPEC.md:244-268` pure transition table (`ScrollPhase`, `ScrollState` + `ScrollState::new`, `ScrollInput`, `ScrollEvent`, `ScrollEffect`, private constants `RESTORE_WINDOW_SECS`/`RESTORE_RETRY_SECS`/`MAX_RESTORE_RETRIES`/`RESTORE_EPS`, private helpers `sanitize_nonneg`/`is_user_source`, `pub fn scroll_step`) with `use rune::ScrollSource;` as its sole import and zero `Cell`, zero `#[allow(dead_code)]`, zero tests, zero `unwrap`/`expect`/`panic`/`std::time`/`Instant`/`SystemTime`.
- Wired Wave 1 exports in `packages/desktop/features/workspace-registry/src/lib.rs` by adding only `mod scroll;` (`:23`) and `pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};` (`:27`) — `lib.rs` went from 541 to 543 lines and every Phase 6 uncommitted edit (`poll`, `poll_host_steps`, `prepare`, focus restore placement) stayed byte-identical. Feature `cargo check` and `cargo clippy --no-deps -D warnings` both exit 0 with zero feature diagnostics.

## Task Commits

No commits were created (executor override explicitly forbids git add/git commit):

1. **Task 1: Capture pre-edit baselines and create pure scroll_step machine with crate-root export** — `—` (not committed by instruction)
2. **Task 2: Audit pure transition table completeness and Wave 1 source hygiene** — `—` (not committed by instruction)

**Plan metadata:** `—` (not committed by instruction)

_All task deliverables remain uncommitted in the working tree. `git diff --cached --name-only` is empty throughout and HEAD stayed `0fc62d358648b25ae782c53d92b6c606017acd64`. Zero `git add`, `git commit`, `git reset`, `git checkout`, `git restore`, `git stash`, `git switch`, branch, worktree, or `gsd_run query commit` mutations were run (read-only `git status`, `git diff`, `git rev-parse` only)._

## Files Created/Modified

- **Created (task deliverable):** `packages/desktop/features/workspace-registry/src/scroll.rs` (260 lines) — pure explicit `DC-14` Option A scroll restoration state machine surface; uncommitted (untracked `.rs`, kept on disk for Wave 2–4 per no-git rule; note PITFALLS manual untracked `.rs` check is deferred to Plan 07-04 per plan scope).
- **Modified (task deliverable):** `packages/desktop/features/workspace-registry/src/lib.rs` — added only `mod scroll;` at `:23` and `pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};` at `:27`; pre-existing Phase 6 uncommitted edits preserved byte-for-byte.
- **Created (plan summary):** `.planning/phases/07-scrollstate-after-stream-dialogstate-apply-change/07-01-SUMMARY.md` — this summary; uncommitted.
- **External-temp artifacts (outside repository, not repo files):** `p7-baseline/v0.json..v6.json`, `p7-baseline/protected-sha256.txt`, `p7-verify/p01_audit.cjs` (exact paths and hashes in `## Baseline Artifacts for Later Plans`).
- **Tracking files updated via official non-git `gsd_run query` verbs only** (never `gsd_run query commit`; run only after SUMMARY self-check passes — actual responses appended in the Tracking Close-Out Log below).

## Evidence

### [Build/check]

All Cargo commands and Story exports ran with working directory `packages/desktop` (`/Users/kerong/Kerong/01-project/02-opensource/opencode/packages/desktop`), platform macOS (`Darwin`), no `pwsh`, no `cargo test`, no tests added.

| Step | Exact command (cwd `packages/desktop` unless noted) | Exit | Output / timing |
|------|------------------------------------------------------|------|-----------------|
| Baseline build (before any `.rs` edit) | `cargo build -p opencode-desktop --offline` | 0 | `Finished dev profile [unoptimized + debuginfo] target(s) in 0.46s` (binary `./target/debug/opencode-desktop` Mach-O matched pre-Phase-7 working tree; pre-existing warnings only in unrelated `session-view`, `opencode-plugin-runtime`, `timeline-extras`, `apps/desktop` and linker `__eh_frame` note — zero warnings from `opencode-feature-workspace-registry`) |
| Pre-edit Story exports `0..6` (before any `.rs` edit) | `./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant "NAME" --settle --at 1.0 --tree /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-baseline/OUT` for `(Empty,v0.json)`, `(Lifecycle,v1.json)`, `(Damaged document,v2.json)`, `(No-op guard,v3.json)`, `(Sorting, fold and scroll,v4.json)`, `(Path boundaries,v5.json)`, `(Status & time,v6.json)` | all 0 | 7/7 exited `0` and produced non-empty JSON trees (`733730`..`779450` bytes); baseline exports only — **not** claimed as a post-change `[Model/Story — persists()==false]` behavioral trace |
| Protected SHA-256 write & initial verify (before `.rs` edits) | `shasum -a 256 <17 protected paths> > <p7-baseline>/protected-sha256.txt` then `shasum -a 256 -c <p7-baseline>/protected-sha256.txt` | 0 | `17` lines in `hash  path` format; `17/17 OK` on initial capture; `sessions.rs` = `b9768dbd0724e71cae3bfee0e188e900268ee42840d90ea5747cb80476294596` and `session_cache.rs` = `6fa0a8dd9049e3b8e3a2b414455d4a0a75f49ccb0427b9f71b35266ed4718c56` (both match plan-pinned Phase 6 values) |
| Task 1 focused feature check | `cargo check -p opencode-feature-workspace-registry --offline` | 0 | `Checking opencode-feature-workspace-registry v0.0.1 (...)` / `Finished dev profile [unoptimized + debuginfo] target(s) in 0.92s` — **0 warnings, 0 diagnostics in feature crate** |
| Task 1 focused feature clippy | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | 0 | `Checking opencode-feature-workspace-registry v0.0.1 (...)` / `Finished dev profile [unoptimized + debuginfo] target(s) in 0.51s` — **0 diagnostics, 0 warnings, 0 `#[allow(dead_code)]`** |
| Task 1 `<automated>` gate | Verbatim plan `<automated>` subshell from repo root (runs `cd packages/desktop`, `cargo check`, `cargo clippy -D warnings`, `wc -l` budgets `<= 760`, all `rg -qF` positive symbol/export/`forbid(unsafe_code)` gates, all 7 baseline JSONs + manifest `test -s`, `git diff --cached --name-only` empty) | 0 | `TASK1_AUTOMATED_EXIT=0 DURATION_SECS=1` (total subshell wall time ~1 s; individual check/clippy timings above) |
| Line counts (`wc -l`) | `wc -l features/workspace-registry/src/scroll.rs features/workspace-registry/src/lib.rs` | 0 | `scroll.rs`: **260** raw lines (target `<= 520`, hard budget `<= 760` — met); `lib.rs`: **543** raw lines (baseline `541` + exactly 2 lines added — `<= 760` met) |
| Task 2 `<automated>` gate | Verbatim plan `<automated>` subshell from repo root (`cd packages/desktop`, `test -f p01_audit.cjs`, `node p01_audit.cjs`, `shasum -a 256 -c protected-sha256.txt`, pathspec `git diff --name-only` empty check, staged diff empty check) | 0 | `TASK2_AUTOMATED_EXIT=0 DURATION_SECS=0`; `shasum -a 256 -c` reported **17/17 `OK`** on final tree (including `focus.rs`, `dialog.rs`, Phase 6 `sessions.rs` and `session_cache.rs`, `Cargo.toml`, `Cargo.lock`) |
| Git index / HEAD hygiene | `git diff --cached --name-only`; `git rev-parse HEAD` | 0 | Staged output `""` (empty) before tasks, after Task 1, after Task 2, and at self-check; HEAD `0fc62d358648b25ae782c53d92b6c606017acd64` unchanged |

Deliberately **not** claimed in this plan: post-change `[Model/Story — persists()==false]` trace behavior (Plan `07-03`), full desktop build / `guardrails.sh` 14/14 / wasm `web-clock` final phase gates (Plan `07-04`), and `[Real-host — synthetic-attendance]` observations (Plan `07-04`).

### [Code audit]

`p01-code-audit: OK` printed by `node /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-verify/p01_audit.cjs` with cwd `packages/desktop` (exit 0), accompanied by:

```text
p01-code-audit: OK
scroll.rs lines: 260 (target <= 520, cap <= 760); lib.rs lines: 543 (cap <= 760)
features/workspace-registry/src/focus.rs: OK
features/workspace-registry/src/dialog.rs: OK
features/workspace-registry/src/sessions.rs: OK
features/workspace-registry/src/session_cache.rs: OK
features/workspace-registry/src/model.rs: OK
features/workspace-registry/src/row_view.rs: OK
apps/desktop/src/shell/tabs/actions.rs: OK
apps/desktop/src/session/events/react.rs: OK
apps/desktop/src/session/events/incoming.rs: OK
apps/desktop/src/session/events/mod.rs: OK
apps/desktop/src/shell/view/sidebar.rs: OK
apps/desktop/src/tick.rs: OK
apps/desktop/src/kernel.rs: OK
apps/desktop/src/stories/shell/mod.rs: OK
apps/desktop/src/stories/order.rs: OK
Cargo.toml: OK
Cargo.lock: OK
```

Current `file:line` citations (verified with `rg -n` / `nl -ba` on the final tree):

- **Constants & helpers (`features/workspace-registry/src/scroll.rs`):** `RESTORE_WINDOW_SECS: f64 = 2.0` `:9`, `RESTORE_RETRY_SECS: f64 = 0.1` `:10`, `MAX_RESTORE_RETRIES: u8 = 32` `:11`, `RESTORE_EPS: f64 = 0.5` `:12` (all private `const`); `sanitize_nonneg` `:81-83`; `is_user_source` (`matches!(source, ScrollSource::Direct | ScrollSource::Momentum)`, non_exhaustive-safe) `:85-87`. Sole import is `use rune::ScrollSource;` at `:7`.
- **`ScrollPhase` (`scroll.rs:15-32`, `#[derive(Clone, Debug, PartialEq)]`):** `WaitingRender { target }` `:18`, `Restoring { target, started_at, due, deadline, retries, last_max_at_ask }` `:20-27`, `Landed { offset }` `:29`, `Idle` `:31`. No `Default` derive, zero `bool`/`Cell` fields.
- **`ScrollState` (`scroll.rs:35-41`):** plain fields `pub phase: ScrollPhase` `:37`, `pub saved: f64` `:38`, `pub observed: f64` `:39`, `pub max: f64` `:40` (zero `Cell`, zero `bool`). `ScrollState::new(saved: f64)` `:46-50` (sanitizes non-finite/`<= 0.0` to `0.0`; `saved > 0.0` → `WaitingRender { target: saved }` else `Idle`; `observed: 0.0, max: 0.0`).
- **`ScrollInput` (`scroll.rs:54-58`):** `Rendered` `:56`, `Observed { offset, max, source }` `:57` (no `now` field).
- **`ScrollEvent` (`scroll.rs:61-70`):** `Rendered { now }` `:63`, `Observed { now, offset, max, source }` `:64`, `Tick { now }` `:65`, `UserInput { now }` `:66`, `Reset { target, observed }` `:67`, `SetSaved { offset }` `:68`, `Disabled` `:69`.
- **`ScrollEffect` (`scroll.rs:73-79`):** `ScrollTo(f64)` `:75`, `WakeAt(f64)` `:76`, `CancelWake` `:77`, `Persist(f64)` `:78`.
- **`scroll_step` (`pub fn scroll_step` at `scroll.rs:95-260`) — manual read + structural audit confirmation of every event branch:**
  - `Reset { target, observed }` `:97-110`: `was_restoring` captured before mutation; `saved = sanitize_nonneg(target)`, `observed = sanitize_nonneg(observed)`, `max` untouched; `saved > 0.0` → `WaitingRender` else `Idle`; `CancelWake` iff `was_restoring`; never `ScrollTo`/`Persist`.
  - `Disabled` `:111-118`: `Idle`, keeps `saved`/`observed`/`max`; `CancelWake` iff prior `Restoring`; never `Persist`/`ScrollTo`.
  - `SetSaved { offset }` `:119-130`: invalid guard (`!offset.is_finite() || offset < 0.0` → `return Vec::new()`) at `:120-122` before any mutation; valid path sets `saved = offset`, `phase = Idle` and `CancelWake` iff `was_restoring`; never `Persist`/`ScrollTo`.
  - `Rendered { now }` `:131-155`: `WaitingRender` arm `:132-151` (`target <= 0.0` → `Idle` `vec![]` at `:133-136`; `state.observed > RESTORE_EPS` → `Idle` keeping `saved` `vec![]` at `:137-140`; else builds `Restoring` with `started_at: now`, `deadline: now + RESTORE_WINDOW_SECS` (`:146`), `due: now + RESTORE_RETRY_SECS`, `retries: 0`, `last_max_at_ask: state.max` and returns `ScrollTo(target), WakeAt(due)` at `:149`); non-`WaitingRender` `Restoring`/`Landed`/`Idle` arms `:152-154` return `Vec::new()` with zero mutation.
  - `Observed { now, offset, max, source }` `:156-214`: preamble invalid-offset guard `!offset.is_finite() || offset < 0.0` → `return Vec::new()` at `:157-159` **before** mutating state; `max = sanitize_nonneg(max)` `:160`, `state.observed = offset` `:161`, `state.max = max` `:162`, `was_restoring` captured `:163`. User branch `if is_user_source(source)` `:164-179`: `let need_persist = offset != state.saved;` (`:165`, exact rule — zero `RESTORE_EPS` anywhere in the user branch span), `phase = Idle` `:166`, `state.saved = offset` inside `if need_persist` `:167-169`, effects push `CancelWake` iff `was_restoring` then `Persist(offset)` iff `need_persist` (`:170-177`), never `ScrollTo`. Non-user exhaustive match on all four `ScrollPhase` variants (no `_` wildcard): `WaitingRender` `:180` → `Vec::new()` keeping phase/`saved`; `Restoring` `:181-207` checks in exact order (a) `offset + RESTORE_EPS >= target` → `Idle` + `CancelWake` `:182-185`; (b) `max` growth + layout-explainable position + `now < deadline` + `retries < MAX_RESTORE_RETRIES` → rebuild with `retries + 1`/`last_max_at_ask: max`/`due: new_due` and unchanged `started_at`/`deadline`, return `ScrollTo(target), WakeAt(new_due)` `:186-201`; (c) `now >= deadline || retries >= MAX_RESTORE_RETRIES` → `Landed { offset: state.observed }` + `CancelWake` (`saved` untouched) `:202-205`; (d) else `Vec::new()` with `due` and all `Restoring` fields unchanged `:206`; `Landed` non-user `:208-211` updates `Landed { offset: state.observed }`, `saved` unchanged, `Vec::new()`; `Idle` non-user `:212` → `Vec::new()` keeping phase/`saved`. Zero `Persist` in any non-user branch.
  - `Tick { now }` `:215-246`: non-`Restoring` (`Idle`/`WaitingRender`/`Landed`) `:216` → `Vec::new()` zero mutation; `Restoring` `:217-245` single chain (b) `state.observed + RESTORE_EPS >= target` → `Idle` + `CancelWake` `:219-222`; (c) `now + 1e-6 < due` → `return Vec::new()` without touching `due` or emitting `WakeAt` `:223-225`; (d) `now >= due - 1e-6 && now < deadline && retries < MAX_RESTORE_RETRIES` `:226-242` computes `grew`/`can_land` from `state.max` before updating `last_max_at_ask`, rebuilds with `retries + 1` and unchanged `started_at`/`deadline`/`target`, emits `ScrollTo(target), WakeAt(new_due)` if `grew || can_land` else `WakeAt(new_due)` only; (e) exhaustion tail → `Landed { offset: state.observed }` + `CancelWake` (`saved` unchanged, no `ScrollTo`) `:243-244`.
  - `UserInput { .. }` `:247-258`: `WaitingRender` `:248-251` → `Idle` `Vec::new()` (no `CancelWake`); `Restoring` `:252-255` → `Idle` `vec![CancelWake]`; `Idle` `:256` and `Landed` `:257` unchanged `Vec::new()`; never `Persist`/`ScrollTo`, never overwrites `saved`.
- **Purity audit result:** brace-matched `scroll_step` body contains zero `Tx`, `host`, `registry_mut`, `storage_`, `now_ms`, `tx.clock`, `Instant`, `SystemTime`, `std::time`, `unwrap(`, `expect(`, `todo!`, `dbg!`, `panic!`, `unreachable!`; whole `scroll.rs` has zero `#[test`, `#[cfg(test`, `assert!`/`assert_eq!`/`assert_ne!`, `allow(dead_code)`, `use crate::*`, `Cell<`, and zero Plan 07-02 runner items (`SCROLL_RESTORE_WAKE_KEY`, `drain`, `push_scroll_input`, `impl State`).
- **`lib.rs` export & Phase 6 preservation (`features/workspace-registry/src/lib.rs`):** `#![forbid(unsafe_code)]` `:8`; `mod actions;` `:22` → `mod scroll;` `:23` (private) → `pub(crate) mod focus;` `:24`; `pub use actions::*;` `:26` → `pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};` `:27` (`state::ScrollState` in `state.rs` is a distinct `pub(crate)` type and does not collide — `cargo check` confirms). Phase 6 code byte-identical (shifted +2 lines only): `pub fn poll` `:376-380` runs `poll_host_steps(host, tx)` then `crate::focus::poll_focus_restore(host, now, tx)` (`:378`); `fn poll_host_steps` `:382-453`; `pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64) -> bool` `:459-463` runs focus-free `poll_host_steps` on `Tx::default()` and never calls `poll_focus_restore`. No `pub fn after_stream` or `pub mod scroll` present in Wave 1.
- **ROADMAP Research flag read-only check (`ROADMAP.md:66,162` — `opencode_ui::scroller` `ScrollPos` forwarding):** **Confirmed.** Feature `view.rs:155-163` attaches `.on_scroll_offset(move |at: ScrollPos| ...)` directly to `viewport` (`rune::ScrollPos` has `offset: [f32; 2]`, `max: [f32; 2]`, `source: ScrollSource` — pinned Rune `crates/rune-el/src/el/layout_watch.rs:48-65`, `ScrollSource::{None, Direct, Momentum, EdgeReturn, Programmatic}` with `#[non_exhaustive]` at `:27-46`), and passes that `viewport` into `opencode_ui::scroller::scroller(scroll_key(&scope)).build::<H>(p, viewport, content)` at `view.rs:164-165`. In `crates/opencode-ui/src/scroller.rs`, `Scroller::build` (`:345-347`) → `build_inner` (`:350-351`) → `prepare_viewport` (`:327-334`) only applies `.key(...)`, `.scroll(self.spec)` / `.scroll_xy()` and `.keyboard_dismiss_mode(...)` and wraps the same `viewport` with scrollbar styling (`:353-372`, `:384-401`) — it never calls `.on_scroll_offset` or replaces the viewport's scroll-offset observer. Rune `El::on_scroll_offset` signature is `pub fn on_scroll_offset(self, f: impl Fn(ScrollPos) + 'static) -> Self` (`layout_watch.rs:739`), so the callback receives full `ScrollPos` (`offset`, `max`, `source` all present). **Zero `opencode-ui` edits needed or made** (`git diff` on `crates/opencode-ui` is empty).
- **Forbidden/untouched surface confirmation:** `git diff --name-only` (working tree vs HEAD) is empty (`""`) for `features/workspace-registry/src/state.rs`, `actions.rs`, `view.rs`, `focus.rs`, `dialog.rs`, and all 10 desktop `apps/`/`Cargo.*` files listed in Task 2 `<automated>` (`shell/tabs/actions.rs`, `session/events/{react,incoming,mod}.rs`, `shell/view/sidebar.rs`, `tick.rs`, `kernel.rs`, `stories/shell/mod.rs`, `stories/order.rs`, `Cargo.toml`, `Cargo.lock`). `sessions.rs` and `session_cache.rs` carry only their pre-existing Phase 6 uncommitted diffs — untouched by Phase 7, proven by SHA-256 still equal to the pre-edit manifest values (`b9768dbd...` and `6fa0a8dd...`) and `shasum -a 256 -c` reporting `OK`. No `v11.rs` or Story files created/edited. `focus.rs` SHA `a7edddc84553936b5b425966e46fa655c1ace4bfce18fc3cbcad3b7cd6fdf907` and `dialog.rs` SHA `d7567e949a3ac0cdaf08a6d92f5bee28787d434c2de472167b661299f6ac849e` match the manifest. `git diff --cached --name-only` is empty (`""`).

## Pre-edit Baseline Manifest (retained for Plan 07-04)

Directory (outside repository): `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-baseline/`

| File | Variant display name | Byte size | SHA-256 |
|------|----------------------|-----------|---------|
| `v0.json` | `Empty` (`0`) | 733730 | `c570e509ed932acf7e4bfecd05a6136acb40fd1aaa9ce0428240fbf3ee35ab48` |
| `v1.json` | `Lifecycle` (`1`) | 734430 | `15eb10f7f329123df18e4eb37185f2b1cc4517906c1d07a7f72d7e031bdaea33` |
| `v2.json` | `Damaged document` (`2`) | 734117 | `2932ec2f588a76fd958315ae86789e36c9f69af12f6096978b562d5606db3733` |
| `v3.json` | `No-op guard` (`3`) | 734647 | `0652dbdd19301eeb7f58233d17e01998a594641ef5dbc01ba9848b5a49bded9a` |
| `v4.json` | `Sorting, fold and scroll` (`4`) | 734764 | `42a9c95ebf7710b6873b27a6808cf9dee6d08c024704e4e9a5d3ca56e0d3df1f` |
| `v5.json` | `Path boundaries` (`5`) | 735638 | `929fb3ad15941dc168d17b1ff2068a58a8c9b8161416926550455baefeec6438` |
| `v6.json` | `Status & time` (`6`) | 779450 | `d0f3d9aba0344fa56415ee079a11adfc809b5f44610e58b9e6d5f8b417b541c3` |
| `protected-sha256.txt` | 17 protected relative paths | 1731 | (self-checked via `shasum -a 256 -c`: 17/17 `OK`) |

All seven JSON files were captured **before** creating/modifying any `.rs` file in Phase 7 and are retained untouched for Plan 07-04 `cmp` byte-identical comparison against post-change exports and for Plan 07-04's final cleanup. None live inside the repository.

## Baseline Artifacts for Later Plans

Later plans (`07-03`, `07-04`) must use these exact absolute paths — **do not delete `p7-baseline` until Plan 07-04 finishes `cmp` verification and cleanup**:

- **Pre-edit baseline directory (MUST remain for 07-04):** `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-baseline/`
  - Contains `v0.json`..`v6.json` (display-name variants `0..=6`, captured with `--settle --at 1.0 --tree` by passing `--variant "<display name>"`) and `protected-sha256.txt` (17 entries; verify from `packages/desktop` cwd with `shasum -a 256 -c /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-baseline/protected-sha256.txt`).
  - Note for 07-04 `cmp`: baseline exports used the pre-Phase-7 binary built at baseline time; re-export variants `0..6` on the final binary with identical flags into a separate directory and run `cmp` (never overwrite `p7-baseline/v*.json` before comparing).
- **Task 2 code audit script (external temp, retained):** `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-verify/p01_audit.cjs` (UTF-8 no BOM; run from `packages/desktop` cwd via `node /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-verify/p01_audit.cjs`; optional for later plans per plan text).

## Threat Model Mitigations (T-07-01..T-07-05)

| Threat ID | Wave 1 status | How mitigated in `scroll.rs` / `lib.rs` (with citations) |
|-----------|---------------|-----------------------------------------------------------|
| T-07-01 (Tampering — `Persist` emission / `saved` overwrite) | Mitigated in `scroll_step` (host drain gate in 07-02) | `Persist(` appears only inside `if is_user_source(source)` (`scroll.rs:164-179`) and is gated on exact `let need_persist = offset != state.saved` (`:165`) with `state.saved = offset` (`:168`) so `state.saved == offset` afterwards and zero `RESTORE_EPS` in the user branch. Non-user `Observed` in `WaitingRender`/`Restoring`/`Landed`/`Idle` emits zero `Persist` (`:180-213`), so clamped `519.83`/`420` programmatic/settle echoes cannot emit persistence over stored `99999`/`420`. Actual storage write gate (`Ready`/`persists()`/coalescing `<= 1` per frame) belongs to `drain` in Plan 07-02 by Wave 1 boundary. |
| T-07-02 (DoS — unbounded retry loop on `99999` or oscillating `max`) | Mitigated in `scroll_step` | `deadline` fixed once at `now + RESTORE_WINDOW_SECS` (`2.0` s) on entering `Restoring` (`:146`); verified unchanged in every `Restoring` rebuild (`:192-199`, `:230-238` — shorthand `deadline` and `started_at`, never `now`/`deadline + ...`). Shared `retries < MAX_RESTORE_RETRIES` (`32`) and `retries + 1` guard both `Observed` growth (`:186-201`) and `Tick` due (`:226-242`). Pre-due `Tick` `now + 1e-6 < due` returns `Vec::new()` unchanged without re-arming `due` (`:223-225`). Exhaustion transitions to `Landed` + `CancelWake` (`:202-205`, `:243-244`) with zero `Persist`/`ScrollTo`. |
| T-07-03 (Tampering — non-finite/negative `ScrollPos` offsets/maxima) | Mitigated in `scroll_step` and `ScrollState::new` | `Observed` rejects `!offset.is_finite() \|\| offset < 0.0` with `return Vec::new()` before mutating `state.observed`/`state.max`/phase (`:157-159`); `max` sanitized via `sanitize_nonneg` (`:160`); `Reset` sanitizes `target`/`observed` (`:99-100`); `SetSaved` guards non-finite/`< 0.0` before mutation (`:120-122`); `ScrollState::new` sanitizes `saved` (`:47`); `RESTORE_EPS` is never written into `saved` or offsets. |
| T-07-04 (Tampering — `UserInput` cancel over clamped `99999`) | Mitigated in `scroll_step` (edge `input_waiting` feed in 07-02) | `UserInput` (`:247-258`) maps `WaitingRender` and `Restoring` to `Idle` (emitting `CancelWake` only for `Restoring`) and leaves `Idle`/`Landed` unchanged — never emits `Persist` or `ScrollTo` and never overwrites `saved`/`observed`/`max`. Only a subsequent `Direct`/`Momentum` `Observed` persists the user's actual new offset. |
| T-07-05 (Information Disclosure — machine bookkeeping leaking into Registry document) | `ScrollState`/`scroll_step` part mitigated in Wave 1; `ScopeState` field placement scheduled in Plan 07-02 by plan design | Pure `ScrollState` holds only `phase: ScrollPhase`, `saved`/`observed`/`max: f64` (`:36-41`) with zero `Cell`/`bool`/slot/storage/document fields, and `scroll.rs` imports nothing from `crate::` (sole import `use rune::ScrollSource;`). `ScopeState` `RefCell<ScrollState>` replacement in `state.rs` and non-`PartialEq` / `to_json`-exclusion checks belong to Plan `07-02` (Wave 1 explicitly forbids editing `state.rs`, verified `state.rs` zero-diff). |

## Decisions Made

- Kept Wave 1 `scroll.rs` strictly pure-machine-only (260 lines): no `SCROLL_RESTORE_WAKE_KEY`, `drain`, `push_scroll_input`, or `impl State` until Plan 07-02 adds their consumers — this satisfies the Wave 1 scope boundary and gives zero dead-code warnings with zero `#[allow(dead_code)]` and zero `#[allow(...)]` attributes of any kind.
- Exported only the six public pure machine symbols via crate root (`pub use scroll::{...}`) while keeping `mod scroll;` private in `lib.rs`, matching the plan's `key_links` and keeping future crate-internal runner items (`scroll::drain`, `SCROLL_RESTORE_WAKE_KEY`) crate-internal in Plan 07-02.
- Implemented `scroll_step` as one function with top-level `match event` and exhaustive inner `match state.phase` arms (all four variants named, zero `_` wildcard) using `Copy` field bindings (`f64`/`u8` fields) and early `return`s — avoids moving `state.phase`, avoids `std::mem::replace`/`Default`, preserves `started_at`/`deadline` by construction, and follows root `AGENTS.md` early-return/no-`else` style.
- Left `DBT-01` out of `requirements-completed` and out of `requirements.mark-complete` after `requirements.ready-ids` returned `{"ready": [], "blocked": ["DBT-01"], "total": 1}`: `DBT-01` is shared by `07-01`, `07-02`, `07-03` and `07-04`, and `REQUIREMENTS.md:85` also gates `03-IN-03`/`04-IN-04`/`03-IN-02` closure on real-host verification (Plan 07-04).

## Deviations from Plan

1. **[Mandated protocol override — no git commits and non-git tracking writes]** (All tasks and close-out)
   - **Issue:** Default GSD `<task_commit_protocol>` and `execute-plan.md` prescribe per-task `git add`/`git commit` and `<final_commit>` `gsd_run query commit`. Task 1 `<action>` also says "do not touch `ROADMAP.md`/`STATE.md`" during task work.
   - **Fix:** Followed the explicit prompt `<objective>` / `<sequential_execution>` / `<state_updates_override>` override and root `AGENTS.md`: zero `git add`/`git commit`/any git mutation and zero `gsd_run query commit`; skipped commit-only HEAD/worktree branch guards. Left all deliverables uncommitted with `commits: 0` and `actuals.commits: 0`. After tasks completed, SUMMARY written, self-check passed, updated `ROADMAP.md` and `STATE.md` only via official non-git `gsd_run query` verbs (exact commands listed in Tracking Close-Out Log), per orchestrator instruction that overrides Task 1's local task-work note.
   - **Files modified:** source scope unchanged (`scroll.rs`, `lib.rs` only); tracking updates limited to `.planning/ROADMAP.md` and `.planning/STATE.md` (`.planning/REQUIREMENTS.md` untouched by `mark-complete` since `ready` was `[]`).
   - **Verification:** `git diff --cached --name-only` empty at every check; HEAD unchanged (`0fc62d358648b25ae782c53d92b6c606017acd64`).
   - **Committed in:** `—` (not committed by instruction).

**Total deviations:** 0 code auto-fixes (Rules 1–4) — `scroll.rs` and `lib.rs` needed zero logic edits after initial write and passed feature `cargo check` + `clippy -D warnings` and all `<automated>` gates. Only the mandated no-git/tracking protocol override applied, plus the external temp audit-script helper corrections noted under Issues Encountered (no repo source impact and no weakened assertions).

## Issues Encountered

- **External audit script (`p01_audit.cjs`) brace/marker slicing fixes (external temp file only):** The first runs of the newly authored Node audit script stopped with `FAIL:` messages caused by the script's own slice markers, not by `scroll.rs`:
  - `Rendered WaitingRender` block extraction initially passed the pattern start (`ScrollPhase::WaitingRender { target } =>`) to `braceBlock`, which matched the pattern's `{` instead of the arm body's `{` after `=>`; fixed to locate `=>` first.
  - `non-user Observed Restoring` end marker `'ScrollPhase::Landed'` matched `state.phase = ScrollPhase::Landed { ... }` *inside* the exhaustion branch rather than the `Landed` match arm, truncating braces; fixed all arm-slice delimiters to explicit `'ScrollPhase::... =>'` patterns. Similarly made `UserInput` slice boundaries use `'ScrollPhase::Idle =>'` / `'ScrollPhase::Landed { .. } =>'`.
  - `Tick` due-branch guard check looked for `retries < MAX_RESTORE_RETRIES` inside the `if` body slice rather than the enclosing `tickRestBody` condition span; corrected scope while keeping the assertion required (`retries < MAX_RESTORE_RETRIES` still asserted present).
  - None of these touched `scroll.rs` or `lib.rs` or weakened any plan invariant — all assertions remained enforced and the verbatim Task 2 `<automated>` gate exited `0` with `p01-code-audit: OK`.
- **Pre-existing warnings in unrelated crates during full `cargo build -p opencode-desktop --offline`:** `cargo build` emitted pre-existing `private_interfaces`, `deprecated fetch_update`, `unused_imports`, `dead_code` warnings in `session-view`, `opencode-plugin-runtime`, `timeline-extras`, `apps/desktop`, and an `ld` `__eh_frame` performance note. Per scope boundary rules these are pre-existing and out of scope — left untouched. `cargo build` exited `0`, and our focused feature crate `cargo check` and `clippy -D warnings` produced zero diagnostics.

## User Setup Required

None - no external service configuration required.

## Known Stubs

None — `scroll.rs` is a complete pure transition implementation of all 7 `ScrollEvent` variants and all 4 `ScrollPhase` variants with no placeholders, `todo!`/`unimplemented!`/`panic!`, hardcoded mock data, or unwired UI surface. Later-wave wiring (`ScopeState`, `view`, `actions`, `drain`, `after_stream`, Story variant 7) is intentionally scheduled in sibling plans `07-02`–`07-04`, not a stub in this plan.

## Pending / Deferred Evidence and Human-Attended Items

- `[Model/Story — persists()==false]` post-change deterministic scroll trace (variant 7 `Scroll restore & retry`) and variants `0..6` byte-identical `cmp` regression: **deferred to Plans 07-03 and 07-04** by Wave 1 scope (not claimed here).
- `[Real-host — synthetic-attendance]` `420` late-height restore, `99999` SQLite byte-identical full-exit/restart preservation, and user scroll cancellation: **deferred to Plan 07-04** (not claimed here). `03-IN-03` / `04-IN-04` / `03-IN-02` dispositions must not be marked `fixed` by this plan.
- Full phase build/check gate (`cargo build -p opencode-desktop`, `scripts/guardrails.sh` 14/14 on macOS, wasm `opencode-web` check + `bun scripts/web-clock.ts` equivalents of `web.ps1 -Check`, PITFALLS untracked `.rs` guard, cursor/folder-shape checks): **deferred to Plan 07-04** final tree per plan `<verification>`.
- Human-attended acceptance items (`ACC-02..05` — live user scroll/reload/scope visual and interaction confirmation, theme/high-contrast/RTL/reduced-motion/assistive checks): **`pending (manual/human-attended)`**, deferred to **Phase 12**; never substituted by Wave 1 build or static audit results.

## Next Phase Readiness

- Ready for Plan `07-02` (Wave 2): crate root now publicly exports `ScrollEffect`, `ScrollEvent`, `ScrollInput`, `ScrollPhase`, `ScrollState`, and `scroll_step`; `mod scroll;` is declared privately in `lib.rs` ready for `07-02` to append `pub(crate) const SCROLL_RESTORE_WAKE_KEY`, `pub(crate) fn drain`, and `State::push_scroll_input` inside `scroll.rs` alongside `ScopeState.scroll: RefCell<crate::ScrollState>` (`state.rs`), `view.rs` inbox observation push, `actions.rs` `SetSaved` sync, and `after_stream` wiring.
- Ready for Plan `07-03` and `07-04`: all six pure machine types/`scroll_step` are already importable from the crate root by external `apps/desktop` Story code (`use opencode_feature_workspace_registry::{...}`), and pre-edit baselines + `protected-sha256.txt` are preserved in external temp (`## Baseline Artifacts for Later Plans`).
- Non-blocking carryovers by design: `DBT-01` remains `Pending` in `REQUIREMENTS.md` until `07-02`–`07-04` complete and real-host verification passes; Phase 6 uncommitted changes across the tree remain preserved and uncommitted.

## Tracking Close-Out Log

All tracking updates below were executed from repository root (`/Users/kerong/Kerong/01-project/02-opensource/opencode`) **after** SUMMARY self-check passed (`## Self-Check: PASSED` already on disk and pre-update `uat.classify-coverage` exit 0), after a fresh `<project_root_pin>` guard pass (`ROOT PIN OK BEFORE STATE WRITES`), using `node /Users/kerong/.config/opencode/gsd-core/bin/gsd-tools.cjs` (`gsd_run query ...`) only. Every verb exited `0`. **Never** ran `gsd_run query commit`.

- `.planning/ROADMAP.md` via `gsd_run query roadmap.update-plan-progress "07"` → `{"updated": true, "phase": "07", "plan_count": 4, "summary_count": 1, "status": "In Progress", "complete": false, "verification_stale_check_indeterminate": false}` (no `missing_phase_details` decline; `reason` field absent). On-disk result: Phase 7 `**Plans**: 1/4 plans executed`, `- [x] 07-01-PLAN.md` (`07-02`..`07-04` remain `[ ]`), table row `1/4 | In Progress`. (The official verb also reconciled Phase 6's `06-04-PLAN.md` checkbox/table row to `[x]`/`4/4` because `06-04-SUMMARY.md` was already present on disk from Phase 6 — official verb reconciliation, no hand edit.)
- `.planning/STATE.md` via:
  - `state.advance-plan` → `{"advanced": true, "previous_plan": 1, "current_plan": 2, "total_plans": 4, "updated": ["Status", "Current Position", "progress.completed_plans", "progress.percent"], "milestone_conflict": null}` (Current Position now `Plan: 2 of 4`, `Status: In progress` — ready for sequential `07-02`).
  - `state.update-progress` → `{"updated": true, "percent": 18, "completed": 5, "total": 8, "bar": "[██░░░░░░░░] 18%"}`.
  - `state.record-metric --phase "07" --plan "01" --duration "6 min" --tasks "2" --files "2"` → `{"recorded": true, "phase": "07", "plan": "01", "duration": "6 min", "updated": ["Performance Metrics"]}`.
  - Four `state.add-decision --phase "07" --summary ...` calls (matching the four `key-decisions` frontmatter items) → all returned `"added": true`.
  - `state.record-session --stopped-at "Completed 07-01-PLAN.md" --resume-file "None"` → `{"recorded": true, "updated": ["Last session", "Stopped At", "Resume File"], ...}` (`stopped_at: Completed 07-01-PLAN.md` confirmed on disk).
- `.planning/REQUIREMENTS.md` — **unchanged by this plan** (`shasum -a 256` before and after state updates identical: `c9f23149a11b02460c497cff3bc554e7c6fc4a07c1fce4a9ba40729cdbd55847`):
  - `gsd_run query requirements.ready-ids "/Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/07-scrollstate-after-stream-dialogstate-apply-change/07-01-PLAN.md" DBT-01` returned `{"ready": [], "blocked": ["DBT-01"], "total": 1}`.
  - Because `ready` was empty (`0` safe IDs), `requirements.mark-complete` was **not** invoked (`mark-complete skipped: 0 ready requirement IDs (DBT-01 blocked by unfinished sibling plans)`). No manual checkbox edit of `REQUIREMENTS.md` was made. Frontmatter `requirements-completed: []` matches this exactly — `DBT-01` will be marked complete by a later sibling plan once `ready-ids` returns it as ready (`07-02`/`07-03`/`07-04` all declare `DBT-01`) and real-host verification is complete.
- Pre-existing `.planning` modifications and untracked Phase 6/Phase 7 planning files from before this executor's start were preserved and never reverted; `git diff --cached --name-only` remained empty throughout and `gsd_run query commit` was never called.

## Self-Check: PASSED

- [x] `<project_root_pin>` guard ran and passed (`ROOT PIN OK`: `ACTUAL_ROOT == PINNED_TL == /Users/kerong/Kerong/01-project/02-opensource/opencode`) before the first Edit/Write and before state-tracking writes.
- [x] Planned artifacts exist on disk and are non-empty (`FOUND`): `07-01-SUMMARY.md`, `packages/desktop/features/workspace-registry/src/scroll.rs`, `packages/desktop/features/workspace-registry/src/lib.rs`, all 7 baseline JSONs `v0.json`..`v6.json`, `protected-sha256.txt` and `p01_audit.cjs` in external temp.
- [x] `gsd_run query uat.classify-coverage --summary <07-01-SUMMARY.md>` exited `0` with valid JSON: `mode: "coverage"`, `total: 3`, `errors: []`, `missing_block: false` (no `malformed_block`); all three deliverables carry `human_judgment: true` and non-empty `rationale`.
- [x] Task 1 and Task 2 `<automated>` gates both exited `0`: feature `cargo check` and `cargo clippy --no-deps -D warnings` zero feature diagnostics, `p01-code-audit: OK`, `shasum -a 256 -c` 17/17 `OK` (including pinned Phase 6 `sessions.rs`/`session_cache.rs` hashes), forbidden surface diffs empty, line budgets met (`scroll.rs` 260 <= 520 target / 760 cap; `lib.rs` 543 <= 760).
- [x] Pure module hygiene verified: `scroll.rs` has zero `#[test]`/`#[cfg(test]`/`assert!` macros, zero `#[allow(dead_code)]` (or any `#[allow]`), zero `Cell` fields, zero `std::time`/`Instant`/`SystemTime`/`unwrap(`/`expect(`, and exact user comparison `offset != state.saved` with zero `RESTORE_EPS` in the user `Observed` branch.
- [x] Zero git mutations and zero commits: HEAD remained `0fc62d358648b25ae782c53d92b6c606017acd64` (`HEAD UNCHANGED`); `git diff --cached --name-only` is empty (`STAGED EMPTY`); no `git add`/`git commit`/`git reset`/`git checkout`/`git restore`/`git stash`/`gsd_run query commit` was run. `commits: 0` recorded in frontmatter `commits` and `actuals.commits`.
- [x] `requirements.ready-ids` (read-only) returned `ready: []`, `blocked: ["DBT-01"]` because `07-02`–`07-04` also declare `DBT-01` and are unfinished — `requirements-completed: []` matches this exactly; `DBT-01` is not marked complete by this plan.
