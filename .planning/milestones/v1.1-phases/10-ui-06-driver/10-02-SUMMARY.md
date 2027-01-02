---
phase: 10-ui-06-driver
plan: "02"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, add-open, intent-baseline, dispose, lifecycle, probe]

requires:
  - phase: 10-ui-06-driver
    plan: "01"
    provides: "add_open.rs pure state machine + poll edge runner, loaded_rows/row_settled seams, host AddOpenIntent/fetch DTOs, Driver-A fetch bridge, after_stream add_open::poll insertion"
provides:
  - "add_open::poll intent-baseline cancellation (identity/row visibility -> Disposed, explicit intent change -> Disposed), dialog/menu/picker defer gate with deadline still elapsed, edited-draft guard, hardened opening_precheck + fetched-or-loaded liveness"
  - "add_open::dispose pure single-registry_mut cleanup re-exported at crate root"
  - "Lifecycle disposal/wake cancellation in clear_disabled_state, scope-change block, session_reconnected and probe::close_window (single workspace_registry.close registration)"
affects: [10-03, 10-04, 11, 12]

actuals:
  tokens: 124000
  basis: touched
  tasks: 3
  commits: 0
plan_head_before: 1d67a967cb51bc663fc967067221d5e117628f5b
plan_head_after: 1d67a967cb51bc663fc967067221d5e117628f5b

tech-stack:
  added: []
  patterns:
    - "Intent baseline compared before readiness/open as small u8/u64/bool facts only; identity/visibility loss and intent change both feed Disposed"
    - "Defer gate ordering: identity -> row visibility -> intent -> deadline -> defer (dialog/menu/picker) -> settle/loaded -> fetched -> SessionsReady"
    - "Single-registry_mut pure dispose; lifecycle wake cancel on real Tx or pending_add_open_wake_cancel flag flushed in after_stream"
    - "No commits/no staging (commits: 0), no tests, no cargo fmt/rustfmt per global AGENTS.md and plan D-10"

key-files:
  created: []
  modified:
    - packages/desktop/features/workspace-registry/src/add_open.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/features/workspace-registry/src/sessions.rs
    - packages/desktop/apps/desktop/src/workspace/registry/probe.rs

key-decisions:
  - "No git add/commit; all edits remain uncommitted in the working tree (commits: 0) per D-10 and global AGENTS.md"
  - "Platform/checkout adaptation: PowerShell/Windows verification adapted to macOS bash/Node; audit script written to approved temp dir; actual HEAD 1d67a967 (plan text cited 2b6f736c); waterline.rs already committed at HEAD and hash unchanged"
  - "Deadline checked before defer gate so WatchTimedOut still fires while dialog/menu/picker deferred; SessionsReady never reachable while deferred"
  - "Added row_settled(&dir_key) == Some(true) to opening_precheck; OpenRecent liveness accepts fetched_session_ids OR loaded_rows (never loaded-only)"
  - "dispose uses exactly one registry_mut() (no Tx/storage); step terminal set is WatchTimedOut/Opened/OpenFailed/Disposed so add_open_fetched clears only on terminal events"

patterns-established:
  - "Explicit user-intent guard compares hashed AddOpenIntent only (no prompt text) after identity/row-visibility guards and before any readiness/open"
  - "Four lifecycle sites funnel to add_open Idle + fetched clear + wake cancel, with one add_close registration extended in place"
  - "Evidence recorded separately as [Build/check] and [Code audit] with no real-host/Story upgrade"

requirements-completed: [AOP-02, AOP-03, AOP-07, AOP-08, AOP-09, AOP-10, AOP-11, AOP-12]

coverage:
  - id: D1
    description: "Intent-baseline cancellation, row-visibility/identity Disposed guards, dialog/menu/picker defer gate with elapsed deadline, and deadline-not-reset behavior in add_open::poll"
    verification:
      - kind: other
        ref: "packages/desktop: cargo check/clippy feature + desktop check; p10-wave2-audit: OK (next_event order + intent fields + adapter derivation)"
        status: pass
    human_judgment: true
    rationale: "No automated tests under packages/desktop; runtime defer/cancel timing awaits Phase 10-04 Story/real-host observation. Wave 2 proves compile/clippy plus read-only structural audit only."
  - id: D2
    description: "Anti-draft-hijack OpenDraft guard, focus_composer timing, OpenRecent fetched-or-loaded liveness, and hardened opening_precheck (row_settled, !is_unavailable, dialog/menu/picker)"
    verification:
      - kind: other
        ref: "p10-wave2-audit: OK (OpenDraft guard order, focus timing, target_live fetched|loaded, opening_precheck tokens)"
        status: pass
    human_judgment: true
    rationale: "Structural audit plus compile only; focus/draft behavior on a live host is observed in later Wave 3/4 acceptance."
  - id: D3
    description: "pub fn dispose (single registry_mut, Idle/fetched clear/generation+token bump/pending cancel) re-exported at crate root; lifecycle wiring in clear_disabled_state, scope-change, session_reconnected and probe::close_window with single close registration"
    verification:
      - kind: other
        ref: "p10-wave2-audit: OK (dispose body, four lifecycle call sites, single add_close); cargo check/clippy feature + desktop"
        status: pass
    human_judgment: true
    rationale: "Runtime teardown/mode-off/scope-switch/reconnect/close behavior is observed on a real host later; Wave 2 provides static audit and compile evidence."
  - id: D4
    description: "Wave 2 static gates, repo hygiene scope check (tracked diff 9 files, untracked add_open.rs, unchanged waterline hash, staged empty, zero git mutations, commits: 0)"
    verification:
      - kind: other
        ref: "feature cargo check/clippy exit 0; desktop cargo check exit 0; node --check exit 0; node p10_wave2_audit.cjs -> p10-wave2-audit: OK exit 0"
        status: pass
    human_judgment: true
    rationale: "Read-only verification task; evidence is build/check plus structural audit, not runtime acceptance."
---

# Phase 10 Plan 02: UI-06 edge guards, dispose helper and lifecycle cleanup Summary

**Intent-baseline cancellation, dialog/menu/picker defer gate, edited-draft guard, hardened pre-checks, pure `dispose` and four-site lifecycle disposal with single close hook**

## Performance

- **Duration:** 2027-01-02 session (single sequential execution)
- **Started:** 2027-01-02 (Phase 10 Wave 2)
- **Completed:** 2027-01-02
- **Tasks:** 3/3 (Task 1 feature guards/dispose, Task 2 lifecycle wiring, Task 3 read-only audit)
- **Files modified:** 4 tracked (`add_open.rs` was already untracked from 10-01; `sessions.rs` newly dirty; `lib.rs`, `probe.rs` extended)

## Accomplishments

- `add_open.rs`: `next_event` Awaiting flow now runs identity guards (`registry_enabled`, active scope/server, `scope_generation`) -> row-visibility guard (`entry_for_key` with `removed_at.is_none()` -> `Disposed`) -> intent compare `host.add_open_intent() != intent` -> `now >= due` `WatchTimedOut` -> defer gate (`dialog.is_open()`, `MenuState::Closed`, `pending_picks.is_empty()` -> `None`) -> `row_settled(&dir_key) == Some(true)` (`Some(false)` -> `OpenFailed`, `None` waits) -> `loaded_rows(server, &dir_key)` -> matching `add_open_fetched` -> `SessionsReady`.
- `add_open.rs`: `opening_precheck` adds `row_settled(&dir_key) == Some(true)` alongside `!is_unavailable`, row visibility, dialog/menu/picker and generation/attempt guards; `target_live` keeps fetched-slice `fetched_session_ids` membership OR `loaded_rows(server, dir_key)` membership; `dispatch_open_draft` feeds `Disposed` when fresh intent is `route_tag == 3 && draft_has_content` before calling `open_draft_in`, and calls `focus_composer(tx)` only when `open_draft_in` returns `true`; `dispatch_open_recent` has no draft-content guard and opens raw `session_id` via `host.open_session`.
- `add_open.rs`: added `pub fn dispose(host: &mut dyn WorkspaceRegistryHost)` with exactly one `registry_mut()`, iterating `scopes.values_mut()` to set `AddOpenState::Idle`, clear `add_open_fetched`, bump `generation` `wrapping_add(1).max(1)`, then bump `next_token` and set `pending_add_open_wake_cancel.set(true)`; no `Tx`, no storage, no document mutation.
- `lib.rs`: re-exported `dispose` in the crate-root `pub use add_open::{...}` list; `clear_disabled_state` and the `poll_host_steps` scope-change block reset each scope's add_open/fetched and cancel `ADD_OPEN_WAKE_KEY` once on real `tx`; `after_stream` early arms already flush `pending_add_open_wake_cancel` (verified, 2 flush sites).
- `sessions.rs`: `session_reconnected` existing cleanup block sets add_open Idle, `add_open_fetched = None`, and `pending_add_open_wake_cancel.set(true)`.
- `probe.rs`: `close_window` now runs pool shutdown/queue clear inside `if let Some(sh) = shared` (clearing unified queue and raw `done_sessions`), then calls `opencode_feature_workspace_registry::dispose(app)` unconditionally; the single `builder.add_close("workspace_registry.close", probe::close_window)` registration is unchanged.

## Task Results

1. **Task 1: Intent-baseline cancellation, defer gate, anti-draft-hijack guard, hardened pre-checks and dispose helper** — implemented in `add_open.rs` + `lib.rs` re-export; feature check/clippy and desktop check pass.
2. **Task 2: Lifecycle disposal and wake cancellation across mode-off, scope change, reconnect and the single close hook** — implemented in `lib.rs`, `sessions.rs`, `probe.rs`; gates pass; exactly one close registration intact.
3. **Task 3: Wave 2 static gates, intent/defer/draft-guard code audit and lifecycle call-site audit** — read-only; wrote `p10_wave2_audit.cjs` under approved external temp and ran it: `p10-wave2-audit: OK`.

## [Build/check]

Run from `packages/desktop`:

- `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ...` exit 0
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ...` exit 0 (zero diagnostics)
- `cargo check -p opencode-desktop --offline` → `Finished dev profile ...` exit 0 (only pre-existing unrelated warnings; 15 warnings in lib)
- `node --check /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p10-verify/p10_wave2_audit.cjs` → exit 0
- `node /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p10-verify/p10_wave2_audit.cjs` → `p10-wave2-audit: OK` exit 0

## [Code audit]

- **D-01 intent baseline cancellation:** `next_event` Awaiting arm explicitly destructures `intent`; after `registry_enabled`/scope/server/generation identity guards and row visibility (`entry_for_key(&dir_key, platform)` + `removed_at.is_none()`) it compares `host.add_open_intent() != intent` and returns `AddOpenEvent::Disposed`; comparison occurs before deadline, defer, readiness and any open. `host.rs` `AddOpenIntent` fields are exactly `route_tag`, `route_id`, `tab_uid`, `composer_text`, `draft_dir`, `draft_has_content` (no String/revision); adapter `add_open_intent` builds `tab_uid` from `self.current_tab_str()` and `composer_text` from `Tracked::untracked(&self.composer).text.as_str()` hash only. Own opens terminate via `Opened`/`OpenFailed` so no post-dispatch baseline comparison exists.
- **D-02 defer gate + deadline:** defer condition `state.dialog.is_open() || !matches!(state.menu, MenuState::Closed) || !state.pending_picks.is_empty()` returns `None` (stays `Awaiting`, no `SessionsReady`, no open) and appears after the `now >= due` timeout check; audit confirms no `SessionsReady` path inside the defer branch. Picker cancel `(token, None)` remains `let Some(directory) = directory else { return; };` with no event/Disposed call and delegates `crate::add_open::apply_picked_directory`.
- **D-03 anti-draft-hijack:** `dispatch_open_draft` reads `now_intent = host.add_open_intent()`, feeds `Disposed` when `route_tag == 3 && draft_has_content` before `host.open_draft_in`, and calls `host.focus_composer(tx)` once only inside `if accepted`. `OpenDraft` carries the normalized visible `entry.directory` from `apply_picked_directory`; `OpenRecent` does not reference `draft_has_content`, passes raw `session_id` to `host.open_session`.
- **D-05 pre-check hardening:** `opening_precheck` verifies `registry_enabled`, active scope/server, machine still `Opening` with same attempt/scope/server, `scope_generation`, visible non-removed row, `row_settled(&dir_key) == Some(true)`, `!is_unavailable`, dialog closed, menu `Closed`, `pending_picks` empty. `target_live` checks `add_open_fetched` matching `attempt` membership in `fetched_session_ids` (returns true early) OR `loaded_rows(server, dir_key)` slice membership (never loaded-only). `open_*` bool false feeds `OpenFailed`. `step` clears `add_open_fetched` only on terminal events (`Opened`/`OpenFailed`/`WatchTimedOut`/`Disposed`; retained through `SessionsReady`/`Opening`).
- **D-07 disposal + lifecycle:** `pub fn dispose` has one `registry_mut()`, sets every scope add_open `Idle` + fetched `None` + generation bump, increments `next_token`, sets `pending_add_open_wake_cancel.set(true)`, and contains zero storage/Tx tokens; `lib.rs` re-exports `dispose` in `pub use add_open::{...}`. `clear_disabled_state` resets add_open/fetched and calls `tx.cancel_wake(crate::add_open::ADD_OPEN_WAKE_KEY)` on real `tx`; scope-change block resets all scopes' add_open/fetched and cancels the wake once; `session_reconnected` sets add_open Idle/fetched None and `pending_add_open_wake_cancel.set(true)`; `probe::close_window` clears unified queue + raw `done_sessions` and calls `opencode_feature_workspace_registry::dispose(app)` unconditionally after the pool guard; `registry.rs` has exactly one `add_close("workspace_registry.close", probe::close_window)` and no duplicate.
- **D-04 waterline preservation:** `apply_picked_directory` unchanged from Wave 1 (`Restored` removes only in-memory `ScopeState.waterlines` entry for `dir_key`; `DuplicateVisible` does not touch waterlines; auto-open writes no Registry/waterline key).
- **Budgets / lines (raw):** `add_open.rs` 716 (target <=760; hard <=800), `lib.rs` 592 (<=620), `sessions.rs` 496 (<=510), `probe.rs` 553 (<=600), `registry.rs` 634 (<=640). Zero touched `.rs` >800.
- **Forbidden surfaces:** zero `#[test`/`cfg(test`/`use crate::*`/`std::time::Instant`/`SystemTime`/`allow(dead_code)` across all touched `.rs`; `add_open.rs` free of `storage_write_json`/`storage_read_json`/`unwrap(`/`expect(`/`panic!`/`assert!`; zero Cargo.toml/Cargo.lock changes; zero new `struct App` fields.

## Repo diff confirmation

- `git diff --name-only -- packages/desktop` (sorted, 9 files): `apps/desktop/src/workspace/registry.rs`, `apps/desktop/src/workspace/registry/probe.rs`, `features/workspace-registry/src/actions.rs`, `availability.rs`, `host.rs`, `lib.rs`, `session_cache.rs`, `sessions.rs`, `state.rs` (cumulative 10-01 + 10-02 edited tracked files).
- `waterline.rs` hash unchanged: `8d6b43462ab5e5fd228e396a6d18b397856c77ff9b668b528c9d692d08111baf`; on this checkout it is already committed at HEAD and not dirty (plan's PowerShell check assumed it appeared in the tracked diff).
- Untracked `.rs` under `packages/desktop` exactly `packages/desktop/features/workspace-registry/src/add_open.rs`.
- Staged diff empty; `commits: 0`; zero `git add`/`git commit`/branch mutations; HEAD actual `1d67a967cb51bc663fc967067221d5e117628f5b` (plan text cited `2b6f736c...`).

## Deviations from Plan

- **Platform/checkout adaptation (Rule 3 - blocking):** Plan verification blocks were Windows PowerShell 7 with `C:/Users/theso/...` temp paths and expected HEAD `2b6f736c...`. This checkout is macOS without `pwsh`; verification ran as equivalent bash/Node checks using approved temp `/private/var/folders/.../T/opencode/p10-verify`, matching the 10-01 adaptation. Audit script written there as `p10_wave2_audit.cjs`. Actual HEAD is `1d67a967...`; `waterline.rs` hash is unchanged and committed.
- **`step` terminal set alignment (Rule 1 - bug/quality):** Removed `AddOpenEvent::Registered` from `step`'s `terminal` match so `add_open_fetched` clears only on the four terminal events; `step` never receives `Registered` (`apply_picked_directory` clears fetched itself), so behavior is unchanged.
- **`row_settled` literal form:** Refactored the availability settle check in `next_event` to include the plan-required literal `row_settled(&dir_key) == Some(true)` while preserving `Some(false) -> OpenFailed` and `None -> wait`.
- **`commits: 0`:** Per plan output/D-10 and global `AGENTS.md`, no task or metadata commits were made.

## Issues Encountered

- None blocking. Tasks 1-2 gates and Task 3 audit passed on first run; no human checkpoint reached.

## Next Phase Readiness

- Ready for Plan 10-03 (Story variant 10 / retention of existing variants and budgets) and the remaining Phase 10 Waves.
- Wave 2 guarantees intent-baseline cancellation, defer gate, anti-draft-hijack guard, hardened pre-checks and lifecycle disposal are wired and compile clean.

---

*Phase: 10-ui-06-driver*
*Completed: 2027-01-02*

## Self-Check: PASSED

- `packages/desktop/features/workspace-registry/src/add_open.rs` exists (716 raw lines); `lib.rs` 592, `sessions.rs` 496, `probe.rs` 553, `registry.rs` 634; tracked diff 9 files; untracked `.rs` exactly `add_open.rs`; staged diff empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; `commits: 0`.
- Feature `cargo check`, feature `cargo clippy --no-deps --offline -- -D warnings`, and `cargo check -p opencode-desktop --offline` exit 0; `node --check` and `p10_wave2_audit.cjs` exit 0 (`p10-wave2-audit: OK`).
- `uat.classify-coverage` returned `missing_block: false` and `errors: []`.
- STATE.md, ROADMAP.md updated via `gsd_run query` verbs; no `git add`/`git commit` performed.
