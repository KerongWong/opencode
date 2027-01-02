---
phase: 10-ui-06-driver
reviewed: 2027-01-01T17:22:57Z
depth: standard
files_reviewed: 12
files_reviewed_list:
  - packages/desktop/features/workspace-registry/src/add_open.rs
  - packages/desktop/features/workspace-registry/src/session_cache.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/availability.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/sessions.rs
  - packages/desktop/apps/desktop/src/workspace/registry/probe.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
findings:
  critical: 0
  warning: 4
  info: 3
  total: 7
  necessity: 0
status: issues_found
---

# Phase 10: Code Review Report

**Reviewed:** 2027-01-01T17:22:57Z
**Depth:** standard
**Files Reviewed:** 12
**Status:** issues_found

## Summary

Reviewed the new `add_open.rs` pure state machine/edge driver and its integration seams across `state.rs`, `session_cache.rs`, `availability.rs`, `host.rs`, `lib.rs`, `actions.rs`, `sessions.rs`, the desktop adapter (`registry.rs`), the probe bridge (`probe.rs`), and Story variant 10 (`workspace_registry.rs` / `v11.rs`). The module structure, transition table, readiness guards, and lifecycle disposal wiring largely match the locked design, and the Story traces are self-contained and deterministic.

The main correctness risks are cross-path races and ordering choices: completed session-list fetch results are destroyed by `ProbeControl::CancelQueued` (which runs before `add_open::poll` drains them), the `OpenRecent` liveness check accepts deleted/moved sessions from the stale fetch snapshot, and the `open_draft_in` adapter evaluates the `location_missing::replaces_composer` guard after the official flow has already mutated state. No critical security or data-loss defects were found. Necessity review found no category-4 findings (`necessity: 0`).

## Warnings

### WR-01: `ProbeControl::CancelQueued` discards completed add-open fetch completions

**File:** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs:424-431`

**Issue:** `run_work(ProbeControl::CancelQueued)` calls `clear_session_done(&sh)` (`probe.rs:428`), wiping every completed `RawSessionFetch` in `done_sessions`. `availability::poll` emits `CancelQueued` in several non-disposal paths (`availability.rs:396-399` when the location fetch resolves empty, `availability.rs:406-410` on `StaleLocation`, `availability.rs:424-428` on `FetchL` timeout; executed at `availability.rs:481`), and `after_stream` runs `availability::poll` **before** `add_open::poll` (`lib.rs:388-393`). If an `Awaiting` attempt's Driver-A session fetch has completed into `done_sessions` when `availability::poll` emits `CancelQueued`, the completion is cleared before `add_open::poll` drains it (`add_open.rs:686-687`). `add_open_fetched` stays `None`, `next_event` never reaches `SessionsReady` (`add_open.rs:447-448`), and the attempt silently times out to `Failed` after 10 s even though the directory had sessions.

**Fix:** Do not clear `done_sessions` on `CancelQueued`; bumping `state.epoch` and clearing `state.queue` already prevents queued session jobs from running, and stale completions are discarded by the feature's attempt/scope/generation/dir_key match in `apply_fetch_completions` (`add_open.rs:337-354`). Keep `clear_session_done` only for `Disabled`/`close_window`, or filter completions by cancelled scope instead of clearing all.

### WR-02: `OpenRecent` liveness accepts a deleted or moved session from the stale fetch snapshot

**File:** `packages/desktop/features/workspace-registry/src/add_open.rs:574-600`

**Issue:** `target_live` returns `true` whenever `session_id` is present in `AddOpenFetched.fetched_session_ids` (`add_open.rs:586-594`) without consulting `SessionStore::tombstones` or the current `row_index`. `add_open_fetched` is captured once from the Driver-A snapshot and is not updated or cleared by `SessionEvent::Deleted` or `SessionEvent::Moved` while the attempt is `Awaiting` (`sessions.rs:156-251`). If the fetched session is deleted (or moved out of the directory) after the fetch and before dispatch, `dispatch_open_recent` still calls `host.open_session` (`add_open.rs:614-618`). `probe::registry_session`'s `open_session` adapter returns `with_server(...).is_some()` (`registry.rs:377-389`), which is true whenever the checkout runs without verifying that the session still exists, so the feature transitions to `Opened`/`Idle` with a dead tab instead of `Failed`. The `SessionEvent::Deleted` handler also returns before recording a tombstone when the id is not in `row_index`/visible (`sessions.rs:165-171`), so a DC-22 blind-spot fetched-only session deletion is untracked entirely.

**Fix:** In `target_live`, reject `session_id` when `scope_state.sessions.borrow().tombstones.contains_key(session_id)`, and when `dir_for_session(session_id)` resolves to a different key, treat it as stale. In addition, have `SessionEvent::Deleted`/`Moved` invalidate `add_open_fetched` (or feed `Disposed`) when the affected id matches the active `Awaiting` fetched set, and record tombstones for fetched ids even when the row is not yet cached.

### WR-03: `open_draft_in` adapter checks `replaces_composer` after official state mutation

**File:** `packages/desktop/apps/desktop/src/workspace/registry.rs:368-375`

**Issue:** The adapter invokes `<Self as ProjectsHost>::open_draft_in(...)` first (`registry.rs:372`) and only then evaluates `matches!(&*self.route, Route::Draft(_)) && !crate::location_missing::replaces_composer(self)` (`registry.rs:373-374`). `replaces_composer` is derived from the current route/folder plus `LOCATION_MISSING::sync` (`location_missing/mod.rs:252-282`), while official `open_draft_in` mutates `default_dir`, switches/creates draft tabs, sets `route`, or changes the draft tab directory (`workspace/projects.rs:307-336`, `shell/tabs/actions.rs:465-501`). After that mutation, `gone(s)` compares the old missing-location sync against the new route/id/directory and normally returns false, so the pre-call location-missing takeover never produces the intended `false` (auto-open then calls `focus_composer`, fighting the official card). In the unchanged-directory case it returns `false` only after official work already ran, so the boolean also stops being truthful about whether a draft was opened.

**Fix:** Capture the pre-call condition before invoking official code:
```rust
let replaced = crate::location_missing::replaces_composer(self);
<Self as crate::projects::ProjectsHost>::open_draft_in(self, server, directory, tx);
matches!(&*self.route, crate::Route::Draft(_)) && !replaced
```
(or return `false` before calling official when `replaced` is true).

### WR-04: `StaleLocation` reset drops the pending probe wake cancel

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:406-410`

**Issue:** In the `StaleLocation` branch, `availability_step(Invalidate)` returns `CancelWake` which is discarded via `drop(...)` (`availability.rs:407`), and `sa.armed_wake_due` is reset to `None` (`availability.rs:409`) without setting `sa.pending_wake_cancel = true`. Unlike `invalidate_scope_availability` (`availability.rs:263`) and `request_reconnect_round` (`availability.rs:268`), if the recomputed `desired_wake` at `availability.rs:465` is also `None` (for example, visible rows became empty before the reset), `wake_cmd` is `None` and no `tx.cancel_wake(PROBE_WAKE_KEY)` is emitted. The previously armed probe wake remains live and fires later, leaking a wake timer and contradicting the "zero pending wake/cancel leaks" lifecycle contract.

**Fix:** Set `sa.pending_wake_cancel = true` in the `StaleLocation` reset (or emit `AvailabilityEffect::CancelWake` / `tx.cancel_wake(PROBE_WAKE_KEY)` through `pending_wake_cancel`), matching the other invalidate paths.

## Info

### IN-01: Dead driver paths and unused `query_directory` in `add_open.rs`

**File:** `packages/desktop/features/workspace-registry/src/add_open.rs:38-40`

**Issue:** `AddOpenState::Awaiting.query_directory` is written on `Registered` (`add_open.rs:129, 299`) but is never read anywhere; `Opening` drops it. The `next_event` `Opening` branch that can emit `WatchTimedOut` (`add_open.rs:455-461`) is unreachable through the driver: `poll` transitions `Awaiting -> Opening` and immediately executes the single `OpenRecent`/`OpenDraft` effect in the same call, and every `dispatch_open_*` path feeds `Opened`, `OpenFailed`, or `Disposed` (`add_open.rs:602-656`), so `Opening` never survives to the next poll. Likewise `execute_watch_effect` converts `WatchStart`/`WatchStop` to `None` (`add_open.rs:492-504`), making the later `WatchStart | WatchStop` arm (`add_open.rs:712`) unreachable.

**Fix:** Remove the unused `query_directory` field from `AddOpenState::Awaiting` (keep it on the event/request only), or document it as intentional; either remove the unreachable `Opening` timeout branch / watch arm or keep them only if the driver is planned to become asynchronous, with a comment stating why.

### IN-02: `State::open_keys` normalizes with the compile-target platform instead of the host platform

**File:** `packages/desktop/features/workspace-registry/src/state.rs:382-390`

**Issue:** `open_keys` computes `let platform = crate::path::HostPlatform::current();` (`state.rs:384`), while its callers (`flush_loads` at `sessions.rs:293-316`, `expanded_changed` at `sessions.rs:67-95`, `has_expanded_rows` at `state.rs:499-510`) use `host.host_platform()`. Today the desktop adapter reports `HostPlatform::current()` (`registry.rs:32-38`), so these agree; once per-server host platform wiring lands (documented Phase 4/12 follow-up in `path.rs:23-30`), a remote Windows server on a POSIX client will normalize entry keys differently in `open_keys` than in `flush_loads`, so expanded rows are not treated as open, their sessions are never loaded, and the new add-open readiness guard (`loaded_rows`) cannot succeed.

**Fix:** Pass `HostPlatform` into `State::open_keys(scope, platform)` and use it from `flush_loads`/`expanded_changed`/`has_expanded_rows`, or derive it from the host consistently instead of calling `HostPlatform::current()` inside `state.rs`.

### IN-03: `Opening` does not carry the captured intent baseline and `opening_precheck` does not re-check it

**File:** `packages/desktop/features/workspace-registry/src/add_open.rs:42-50`

**Issue:** `Awaiting` carries `intent: AddOpenIntent` (`add_open.rs:39`), but `Opening` drops it (`add_open.rs:42-50`), and `opening_precheck` (`add_open.rs:517-572`) does not compare `host.add_open_intent()` against any baseline; `dispatch_open_draft` only re-checks the `route_tag == 3 && draft_has_content` guard (`add_open.rs:640-643`). The locked D-05/AOP-08 pre-check contract asks the effect runner to re-verify the intent baseline unchanged. This is currently masked because `transition_add_open` + effect dispatch happen synchronously in one `poll` call after `next_event`'s `Awaiting` intent check (`add_open.rs:417-419`), so no user action can occur between them; it becomes a real race if `Opening` ever survives across frames or an open effect is deferred.

**Fix:** Include `intent: AddOpenIntent` in `AddOpenState::Opening`, and in `opening_precheck` compare `host.add_open_intent() == intent` (returning `None`/feeding `Disposed` on mismatch). Consider replacing the hardcoded `route_tag == 3` in `dispatch_open_draft` with a shared named constant from `host.rs` so the adapter mapping cannot silently drift.

---

_Reviewed: 2027-01-01T17:22:57Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
