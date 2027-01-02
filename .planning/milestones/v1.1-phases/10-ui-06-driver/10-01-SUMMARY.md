---
phase: 10-ui-06-driver
plan: "01"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, add-open, state-machine, driver, probe]
requires:
  - phase: 09-ui-05-show-more
    provides: "ScopeState/after_stream scheduling seams, waterline map and build/check discipline"
provides:
  - "add_open.rs pure AddOpenState/AddOpenEvent/AddOpenEffect machine, classify_add/AddOutcome, apply_picked_directory, poll edge runner and Driver-A fetch application"
  - "SessionStore::loaded_rows readiness seam and AvailabilityState/ScopeAvailability::row_settled settle seam"
  - "WorkspaceRegistryHost AddOpenIntent/fetch DTOs, bool open_draft_in/open_session, focus_composer and optional intent/fetch methods"
  - "adapter Driver-A one-shot /api/session fetch bridge (probe.rs done_sessions queue) + shared registry_session projection"
  - "picker done closure delegation with real logical now and after_stream add_open::poll insertion between waterline lift and scroll drain"
affects: [10-02, 10-03, 10-04]

actuals:
  tokens: 105000
  basis: touched
  tasks: 2
  commits: 0
plan_head_before: 1d67a967cb51bc663fc967067221d5e117628f5b
plan_head_after: 1d67a967cb51bc663fc967067221d5e117628f5b

tech-stack:
  added: []
  patterns:
    - "Pure single-word add_open.rs module with zero I/O/Tx/host/clock/storage reads in transition_add_open and four explicit effects"
    - "RefCell<AddOpenState>/RefCell<Option<AddOpenFetched>> per ScopeState plus pending_add_open_wake_cancel Cell on State"
    - "Readiness/settle gates: loaded_rows requires Loaded + matching server + reload Idle; row_settled rejects queued/in-flight/Probing"
    - "Driver-A one-shot /api/session fetch reuses the K=4 probe pool via unified QueuedJob and Generic ReplyGuard<T> RAII fallback"
    - "No commits/no staging (commits: 0), no tests, no cargo fmt/rustfmt per global AGENTS.md and plan D-10"

key-files:
  created:
    - packages/desktop/features/workspace-registry/src/add_open.rs
  modified:
    - packages/desktop/features/workspace-registry/src/state.rs
    - packages/desktop/features/workspace-registry/src/session_cache.rs
    - packages/desktop/features/workspace-registry/src/availability.rs
    - packages/desktop/features/workspace-registry/src/host.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/features/workspace-registry/src/actions.rs
    - packages/desktop/apps/desktop/src/workspace/registry.rs
    - packages/desktop/apps/desktop/src/workspace/registry/probe.rs

key-decisions:
  - "No git add/commit; all eight modified files and new add_open.rs remain uncommitted in the working tree (commits: 0)"
  - "Adapted PowerShell/Windows-authored verification to macOS bash/Node equivalents with the approved external temp dir; actual HEAD is 1d67a967 (plan commit) while plan text cited 2b6f736"
  - "Kept SessionsReady arm stop-table-free (preserves due, no WatchStop) and transient Opening resolves in the same poll boundary via boolean open dispatch"
  - "Extracted registry_session helper for UI-thread SessionInfo projection; driver fetch stores raw completions in done_sessions and maps only in drain_session_lists"
  - "Compacted registry.rs additions to stay within <=640 target; add_open.rs is 678 lines (<=800 hard, <=760 Wave 2 target)"

patterns-established:
  - "Pure machine + once-per-frame edge runner split (scroll.rs precedent) for add-after-auto-open"
  - "Effectful completion bridges stay feature-owned DTOs without Debug/Clone; Server/SessionInfo/URL/error strings stay in probe.rs"
  - "Verification evidence recorded separately as [Build/check] and [Code audit] with no real-host/Story upgrade"

requirements-completed: [AOP-01, AOP-02, AOP-03, AOP-04, AOP-05, AOP-06, AOP-07, AOP-08, AOP-09, AOP-10, AOP-12]

coverage:
  - id: D1
    description: "add_open.rs pure transition_add_open machine (4 states/6 events/4 effects), classify_add/AddOutcome, apply_picked_directory with single add_folder_in write and D-04 restore waterline clear, poll edge runner"
    verification:
      - kind: other
        ref: "packages/desktop: cargo check -p opencode-feature-workspace-registry --offline; cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings; p10-wave1-audit: OK"
        status: pass
    human_judgment: true
    rationale: "No automated tests under packages/desktop; runtime behavior awaits Phase 10-04 model/Story and real-host observation. Wave 1 proves compile/clippy plus read-only structural audit only."
  - id: D2
    description: "Readiness seam SessionStore::loaded_rows and availability settle seam AvailabilityState::row_settled/ScopeAvailability::row_settled"
    verification:
      - kind: other
        ref: "p10-wave1-audit: OK (loaded_rows Loaded-only + reload Idle guard; row_settled in_flight/queue guards)"
        status: pass
    human_judgment: true
    rationale: "Structural audit plus compile only; race/settle behavior on real sessions is verified in later Wave 3/4 observations."
  - id: D3
    description: "host.rs AddOpenIntent/fetch DTOs, bool open_draft_in/open_session, focus_composer, add_open_intent and adapter bool acceptance/focus/intent implementations"
    verification:
      - kind: other
        ref: "p10-wave1-audit: OK; cargo check -p opencode-desktop --offline"
        status: pass
    human_judgment: true
    rationale: "No automated tests under packages/desktop; truthful open acceptance and focus delegation need Story/real-host observation later."
  - id: D4
    description: "Adapter Driver-A one-shot GET /api/session?directory=... (8s timeout, percent_encode, SessionInfo::parse_sessions_bytes) via unified probe pool queue and UI-thread registry_session projection"
    verification:
      - kind: other
        ref: "p10-wave1-audit: OK (URL/timeout/parse/done_sessions/ReplyGuard); cargo check -p opencode-desktop --offline"
        status: pass
    human_judgment: true
    rationale: "Network completion behavior is a runtime property; structural audit and desktop check passed but live server fetch is not exercised in Wave 1."
  - id: D5
    description: "Picker edge delegates apply_picked_directory with real now; after_stream calls add_open::poll between waterline lift and scroll drain with now plumbing and early-arm wake cancel flush"
    verification:
      - kind: other
        ref: "p10-wave1-audit: OK (after_stream order, now plumbing, picker delegation); cargo check/clippy pass"
        status: pass
    human_judgment: true
    rationale: "Scheduling and real-frame behavior are validated by later Story/real-host observation; Wave 1 evidence is static only."
---

# Phase 10 Plan 01: End-to-end add-after-auto-open happy path Summary

**Pure add-after-auto-open state machine, readiness/settle seams, Driver-A one-shot session fetch bridge and truthful bool open dispatch wired across feature crate and desktop adapter**

## Performance

- **Duration:** 2027-01-02 session (single sequential execution)
- **Started:** 2027-01-02 (Phase 10 execution)
- **Completed:** 2027-01-02
- **Tasks:** 2/2 (Task 1 implementation + Task 2 read-only verification)
- **Files modified:** 8 tracked + 1 new (`add_open.rs`)

## Accomplishments

- Created `packages/desktop/features/workspace-registry/src/add_open.rs` with pure `transition_add_open` (4 states / 6 events / 4 effects), `classify_add`/`AddOutcome`, `apply_picked_directory`, `AddOpenFetched` and `poll`; no storage/Tx/clock/I/O in the pure transition and no Toast/Dialog/Persist/Scroll effect variants.
- Added `SessionStore::loaded_rows` (Loaded-only, matching server, reload Idle) and `AvailabilityState::row_settled`/`ScopeAvailability::row_settled` (None while queued/in-flight/Probing; Some(true/false) for Available/Unavailable/Inconclusive prior).
- Extended `WorkspaceRegistryHost` with `AddOpenIntent` (u8/u64/bool only), `AddOpenFetchRequest`/`AddOpenFetchCompletion`/`FetchedRows`, `open_draft_in -> bool`, `open_session -> bool`, `focus_composer`, `add_open_intent`, `request_add_open_fetch`, `drain_add_open_fetches`.
- Implemented App adapter methods with active-server/registry-mode guards, `with_server(...).is_some()`, `Route::Draft` + `!replaces_composer(self)`, official `focus_session_entry(true, tx.focus_visible(), tx)` and extracted `registry_session` helper.
- Extended `probe.rs` with unified `QueuedJob`, generic `ReplyGuard<T>`, raw `done_sessions` completion queue and one-shot `/api/session?directory={}&parentID=null&archived=false&order=desc&limit=50` fetch (`Duration::from_secs(8)`, `opencode_search::query::percent_encode`, `SessionInfo::parse_sessions_bytes`).
- Wired picker `done` closure `now`/server delegation into `add_open::apply_picked_directory`, added `mod add_open;`/re-exports, inserted `add_open::poll` between `waterline::lift` and `scroll::drain`, plumbed `now` through `poll_host_steps`/`drain_picked`/`prepare`, and flushed pending add-open wake cancels in both `after_stream` early-return arms.

## Task Results

1. **Task 1: End-to-end add-after-auto-open happy path** — implemented all feature/adapter edits; feature check/clippy and desktop check pass.
2. **Task 2: Wave 1 static gates, mutation audit and wiring regression** — read-only; wrote `p10_wave1_audit.cjs` under approved external temp and ran it: `p10-wave1-audit: OK`.

## [Build/check]

Run from `packages/desktop`:

- `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ...` exit 0
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ...` exit 0 (zero diagnostics)
- `cargo check -p opencode-desktop --offline` → `Finished dev profile ...` exit 0 (only pre-existing unrelated warnings)
- `node --check /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p10-verify/p10_wave1_audit.cjs` → exit 0
- `node /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p10-verify/p10_wave1_audit.cjs` → `p10-wave1-audit: OK` exit 0

## [Code audit]

- **Pure machine:** `AddOpenState` variants `Idle/Awaiting/Opening/Failed` (4); `AddOpenEvent` `Registered/SessionsReady/WatchTimedOut/Opened/OpenFailed/Disposed` (6); `AddOpenEffect` `WatchStart/WatchStop/OpenRecent/OpenDraft` (4) with zero Toast/Dialog/Persist/Scroll tokens; `transition_add_open` body contains zero `tx.`/`host.`/`registry_mut`/`storage_write`/`open_session`/`open_draft_in`; `SessionsReady` preserves `due` and emits no `WatchStop`; `WatchTimedOut`/`OpenFailed` match both `Awaiting` and `Opening`; `Registered` matches any previous state; `Disposed` returns `Idle`.
- **Readiness/settle:** `loaded_rows` compares `self.reload != ReloadState::Idle`, rejects `Requested`, and matches only `RowLoad::Loaded { rows, .. } => Some(Rc::clone(rows))`; `row_settled` checks `in_flight.contains_key(key) || self.queue.iter().any(...)` before `Available/Unavailable/Inconclusive` classification; `ScopeAvailability::row_settled` forwards.
- **Driver-A:** URL literal `/api/session?directory={}&parentID=null&archived=false&order=desc&limit=50`, `opencode_search::query::percent_encode`, `Duration::from_secs(8)`, `SessionInfo::parse_sessions_bytes`, raw `RawSessionFetch`/`RawSessionResult` queue in `done_sessions`, `ReplyGuard<T>` RAII fallback, `request_session_list`/`drain_session_lists` present; `Server`/`SessionInfo`/`probe_client` absent from `host.rs` feature DTOs; request/completion structs derive neither Debug nor Clone.
- **Host DTO privacy:** `AddOpenIntent` fields exactly `route_tag:u8`, `route_id:u64`, `tab_uid:u64`, `composer_text:u64`, `draft_dir:u64`, `draft_has_content:bool` (no String/text field); adapter `add_open_intent` builds `tab_uid` from `current_tab_str()` and `composer_text` from `Tracked::untracked(&self.composer).text.as_str()` hash only; no all-tabs revision.
- **Bool open acceptance:** `host.rs` declares bool `open_draft_in`/`open_session`; adapter `open_session` checks active server then returns `with_server(self, server, |s| { ... }).is_some()`; `open_draft_in` checks active server + `registry_mode`, calls official `ProjectsHost::open_draft_in`, returns `Route::Draft` && `!replaces_composer(self)`; `focus_composer` delegates `focus_session_entry(true, tx.focus_visible(), tx)`; `open_draft_for`/`row_view` call sites unchanged and compile.
- **after_stream/now:** order `availability::poll` < `flush_loads` < `sync_spelling(host, &scope, &server)` < `waterline::lift` < `add_open::poll(host, now, tx)` < `scroll::drain(host, now, tx)`; `poll` → `poll_host_steps(host, now, tx)` → `drain_picked(host, now, tx)` → `(pending.done)(host, directory, now, tx)`; `prepare` forwards real `now`; early arms flush `pending_add_open_wake_cancel` with `ADD_OPEN_WAKE_KEY`.
- **Picker/D-04:** `actions.rs` picker closure keeps `let Some(directory) = directory else { return; };` cancel early-return and delegates `crate::add_open::apply_picked_directory(host, &callback_scope, callback_generation, &callback_server, &directory, now, tx)`; `add_folder_in` still `bool` and still one `apply_change` per call; `Restored` removes only in-memory `waterlines` entry; `model.rs` unchanged.
- **Budgets / lines (raw):** add_open.rs 678 (<=800; <=760 Wave 2 target), actions.rs 738 (<=760), host.rs 194 (<=220), lib.rs 570 (<=600), state.rs 531 (<=545), session_cache.rs 445 (<=450), availability.rs 521 (<=525), registry.rs 634 (<=640), probe.rs 551 (<=600). No touched `.rs` >800.
- **Forbidden surfaces:** zero `#[test]`/`#[cfg(test)]`/`use crate::*`/`#[allow(dead_code)]`/`std::time::Instant`/`SystemTime` in touched feature files; `lib.rs` retains `#![forbid(unsafe_code)]`; zero new dependencies/Cargo edits; zero new `struct App` fields.

## Repo diff confirmation

- `git diff --name-only -- packages/desktop` (sorted): `apps/desktop/src/workspace/registry.rs`, `apps/desktop/src/workspace/registry/probe.rs`, `features/workspace-registry/src/actions.rs`, `availability.rs`, `host.rs`, `lib.rs`, `session_cache.rs`, `state.rs` (exactly the 8 Task-1 files).
- Pre-existing `waterline.rs` hash unchanged: `8d6b43462ab5e5fd228e396a6d18b397856c77ff9b668b528c9d692d08111baf` (content matches plan's expected `8D6B4346...`; on this checkout it is already committed at HEAD `1d67a967`, not dirty, so it does not appear in the tracked diff).
- Untracked `.rs` under `packages/desktop` exactly `packages/desktop/features/workspace-registry/src/add_open.rs`; no other `add_*` sibling modules.
- Staged diff empty; `commits: 0`; zero `git add`/`git commit`/branch mutations; HEAD actual `1d67a967cb51bc663fc967067221d5e117628f5b` (plan text cited `2b6f736c...`, which predates the Phase 10 plan commit and the committed waterline refinement).

## Deviations from Plan

- **Platform/checkout adaptation (Rule 3 - blocking):** Plan verification commands were Windows PowerShell 7 with `C:/Users/theso/...` temp paths and expected HEAD `2b6f736c...`. This checkout is macOS with no `pwsh`; verification was executed as equivalent bash/Node checks using approved temp `/private/var/folders/.../T/opencode/p10-verify`, and the audit script was written there. Actual HEAD is `1d67a967...`; `waterline.rs` content hash is unchanged and committed.
- **Clippy compliance (Rule 1 - bug/quality):** `AddOpenState` uses `#[derive(Default)]` with `#[default] Idle` instead of manual `impl Default`; `next_event` uses `?` instead of `let ... else`; `loaded_rows` matches `self.entries.get(key)?` directly so the exact `RowLoad::Loaded { rows, .. } => Some(Rc::clone(rows))` form is present. No behavior change.
- **`commits: 0`:** Per plan output/D-10 and global `AGENTS.md`, no task or metadata commits were made.

## Issues Encountered

- None blocking. Tracer Task 1 automated verification passed via adapted checks; no human checkpoint reached.

## Next Phase Readiness

- Ready for Plan 10-02 (Wave 2: intent baseline cancellation, defer gate, anti-draft-hijack guard, `pub fn dispose` and lifecycle wiring in `clear_disabled_state`, scope-change, `session_reconnected`, `probe::close_window`).
- Remaining Phase 10 work: Story variant 10 / trace + real-host observation in later plans.

---

*Phase: 10-ui-06-driver*
*Completed: 2027-01-02*

## Self-Check: PASSED

- `packages/desktop/features/workspace-registry/src/add_open.rs` exists (678 raw lines); 8 tracked files modified per `git diff --name-only -- packages/desktop`; untracked `.rs` exactly `add_open.rs`; staged diff empty.
- `web` feature `cargo check`, feature `cargo clippy --no-deps --offline -- -D warnings`, and `cargo check -p opencode-desktop --offline` exit 0; `p10-wave1-audit: OK`.
- `uat.classify-coverage` returned `missing_block: false` and `errors: []`.
- STATE.md, ROADMAP.md updated via `gsd_run query` verbs; `commits: 0`; no git add/commit performed.
