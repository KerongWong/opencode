---
phase: 08-reg-10-row-open
reviewed: 2026-12-31T08:23:45Z
depth: standard
files_reviewed: 14
files_reviewed_list:
  - packages/desktop/features/workspace-registry/src/availability.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/sessions.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/view.rs
  - packages/desktop/features/workspace-registry/src/focus.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/workspace/registry/probe.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs
  - packages/desktop/crates/opencode-i18n/locales/rune/en.json
  - packages/desktop/crates/opencode-i18n/locales/rune/zh.json
findings:
  critical: 0
  warning: 3
  info: 6
  total: 9
  necessity: 0
status: issues_found
---

# Phase 08-reg-10-row-open: Code Review Report

**Reviewed:** 2026-12-31T08:23:45Z
**Depth:** standard
**Files Reviewed:** 14
**Status:** issues_found

## Summary

Reviewed the full Phase 8 file scope at standard depth, including the Plan 08-09 gap-closure changes in `availability.rs` and `workspace/registry/probe.rs`. The three named gap closures are present on their direct paths: `FetchL`/`LResolved` carry `(scope, generation, batch_epoch)` and the poll guard rejects stale cross-scope/generation/epoch completions before any cycle or machine mutation; `stale_l` is keyed by `(ServerScope, String)` and cleared at round boundaries; empty-pending `RoundTarget::SingleRows` idles as `Idle(SingleRows)` with an idle gate split between `AllVisible`/visible and `pending_single`.

The `row_open`/`rendered_sessions_for` switch, DC-16 quick-new guards, unavailable-row presentation, Story variant 8 trace, file-size budgets and the two new locale keys are coherent and match the contract. No critical security or data-loss issue was found. Three warning-level runtime/robustness defects remain: row completion visibility filtering can strand a flight/slot and drop a re-added row's probe, reconnect/scope-switch probe rounds can miss the fixed 12 s fetch deadline behind already-running 10 s worker jobs, and `State::open_keys` still uses the compile-target platform instead of the host platform. Six info-level items cover prior deferred diagnostics/lifecycle issues and one dead branch.

## Warnings

### WR-01: Non-visible row completions are dropped without freeing their in-flight flight, and removed rows are still probed

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:393-403, 431-434, 137-147, 189-204`
**Issue:** In `poll`, a `ProbeCompletion::Row` whose tag matches the current round is only passed to `availability_step(Complete)` when `visible_key_set.contains(&key)` (line 400). If the row was removed from the document while its probe was in flight, the completion is silently discarded: the matching `Flight` stays in `sa.machine.in_flight` until its 12 s deadline, so the K=4 slot is occupied and `promote` never starts the next queued rows until `Tick` expires it. The queue/rows are never pruned on removal either: `promote` only checks `state.rows.contains_key(&key)` (line 193), so a removed row that was still queued is still probed when a slot frees, and its completion is then dropped by the same visibility gate. If the row is re-added while that old flight is still present (or after its completion was dropped), the `ReadyL` flush does `std::mem::take(&mut sa.pending_single)` (line 431) and `EnqueueRow` returns early because `state.in_flight.contains_key(&key)` (line 138), losing the pending request. The old flight then expires to `Inconclusive(Timeout)` with its old `last` (for example `Available`), and the restored row is never re-probed until another full-round trigger, so an actually missing folder can remain open/unavailable-undetected.
**Fix:** Always retire matching completions so the flight is freed (for example pass them to `Complete` even when the key is no longer visible, since `Complete` already validates `flight.tag` and `rows.contains_key`, or add an explicit `CancelRow` that removes the flight and promotes), prune queued/row entries for non-visible keys on removal, and do not discard a `pending_single` entry when the key is already in flight—keep it pending until that flight resolves or cancel/requeue it explicitly.

### WR-02: Reconnect / scope-switch FetchL can miss its 12 s logical deadline behind already-running 10 s probe jobs

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:16, 255-258, 410-423`; `packages/desktop/apps/desktop/src/workspace/registry/probe.rs:213, 242, 306-325, 369-435`; `packages/desktop/features/workspace-registry/src/sessions.rs:256-276`
**Issue:** `session_reconnected` bumps generation and calls `request_reconnect_round` (which only invalidates the feature machine), but never sends `ProbeControl::CancelQueued` to the probe pool; `run_work(ProbeControl::Enabled)` does not bump the pool epoch either. Old-generation row jobs already queued or running in the four-worker pool therefore continue, and a `FetchL` job for the new round is appended behind them. Each worker can block for the 10 s HTTP timeout (`get_json_within_with(..., Duration::from_secs(10), ...)`), while the feature's fetch deadline is only `now + PROBE_LOGICAL_DEADLINE_SECS` (12 s). If all four workers are busy with old 10 s jobs when reconnect starts, `FetchL` waits up to ~10 s in the queue and then takes up to another 10 s; the logical deadline expires first (line 413), the round becomes `LFailed`, and the late `LResolved` is discarded because `sa.cycle` is no longer `FetchingL`. Scope switch has the same limitation for already-running jobs: `on_scope_leave` sends `CancelQueued`, which bumps the pool epoch and drops queued jobs, but cannot stop blocking running jobs.
**Fix:** Send `ProbeControl::CancelQueued` on reconnect as well (drops queued old jobs and clears `stale_l`), and decouple `FetchL` from row-probe queue wait—for example reserve/dedicate a worker or priority lane for `FetchL`, or make the fetch deadline account for worst-case pool queue wait plus the 10 s HTTP timeout (instead of 12 s total), so a stale-scope/reconnect fetch cannot be expired before it has a chance to run.

### WR-03: `State::open_keys` still uses the compile-target platform instead of the host platform

**File:** `packages/desktop/features/workspace-registry/src/state.rs:372-381` (callers `packages/desktop/features/workspace-registry/src/sessions.rs:90-94, 292-312`)
**Issue:** `open_keys` derives directory keys with `HostPlatform::current()` (line 374), while its callers (`flush_loads` and `expanded_changed`) build their `visible_set`, `open_ordered`, and `protected` sets from `host.host_platform()`. `path.rs:10-14` states the host is expected to supply the active server's platform and that `current()` is only a compile-target fallback; when the two differ (for example wasm32/remote server once wired), `open_keys` returns keys that do not match the host-platform keys, so open rows are treated as non-open (requests cancelled, cache trimmed, dirty refreshes skipped) and `protected` protects the wrong directory keys.
**Fix:** Take `platform: HostPlatform` in `open_keys` (`pub fn open_keys(&self, scope: &ServerScope, platform: HostPlatform)`), pass `host.host_platform()` from both callers, or store the active host platform on `State` once the adapter wires it.

## Info

### IN-01: Added/restored row probe queues raw caller spelling instead of the committed row directory

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:261-270` (callers `packages/desktop/features/workspace-registry/src/actions.rs:129, 285`)
**Issue:** `request_added_row(host, scope, directory)` stores the raw argument passed to `register_in`/`add_folder_in` in `pending_single`. `WorkspaceRegistry::register` normalizes a new entry or restores an existing record's stored spelling (`model.rs:230-265`), so the probe's `path=` target can differ from the row's stored `entry.directory` (trailing/duplicate separators, case), contrary to the exact-row-directory contract.
**Fix:** Look up the committed entry by `directory_key(directory, host.host_platform())` and queue `entry.directory.clone()` when found, falling back to the raw argument only if no entry exists.

### IN-02: Inconsistent `ProbeFailKind` for empty-`l` and pool fallback paths

**File:** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs:151-154, 219-222, 248-251, 418-420`
**Issue:** Empty `l` produces `Inconclusive(ProbeFailKind::Transport)` in `run_work` (line 419) but `Inconclusive(ProbeFailKind::Other)` in `execute_native_job`/`execute_wasm_job` (lines 221, 250), and the generic Row fallback in `fallback_for_item` uses `Other` (line 154). The variants are fieldless and behave identically, so this is diagnostic consistency only.
**Fix:** Choose one kind (e.g. `Transport`) and use it in `run_work`, both execute paths, and `fallback_for_item`.

### IN-03: Stale-L invalidation can skip `CancelWake` when no replacement FetchL is scheduled

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:395-399, 451-454`
**Issue:** The `StaleLocation` branch forces `sa.armed_wake_due = None` and relies on the same-poll idle path to schedule the fresh fetch deadline. If `visible` is empty (for example the last row was removed before the stale completion is drained), the idle block does not start a new `FetchL`, `desired_wake` is `None`, `armed_wake_due` is already `None`, and the comparison at line 454 emits no `CancelWake`; the previously armed `PROBE_WAKE_KEY` wake remains live until it fires.
**Fix:** Do not overwrite `armed_wake_due` before computing the wake delta (let the normal `None` comparison emit `CancelWake`), or emit an explicit `CancelWake` in the stale branch when no replacement fetch wake will be armed.

### IN-04: Duplicate `Fixture` guard and redundant `ready` re-check in `availability::poll`

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:312-315, 355, 419`
**Issue:** `poll` checks `ScopeCycle::Fixture` once at lines 312-315 and again inside the borrow at line 355 with no mutation between them. After the early `!ready` return at line 316, the `ready` operand at line 419 is always true. This is redundant control flow, not a behavioral defect.
**Fix:** Keep a single `Fixture` guard after acquiring the scope borrow and drop the redundant `ready` check (or use the computed value only for the branch choice).

### IN-05: Unreachable not-ready invalidation branch in `availability::poll`

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:316-336`
**Issue:** `needs_invalidate` can only be true when a round has been started (in-flight > 0 or cycle not `Idle`/`Fixture`). `poll` only starts rounds in the `ready` branch (lines 337-423), and a scope's `Phase::Ready` is terminal in `hydrate_scope` (`lib.rs:95-96, 99-160` returns/stays `Ready`); before `Ready`, `ScopeAvailability` starts as `Idle(AllVisible)`, and `request_added_row` (pending only), `request_reconnect_round` (`Idle(AllVisible)`), `invalidate_scope_availability` (`Idle(AllVisible)`), and fixture seeding (`Fixture`) cannot make the condition true. The branch is therefore dead defensive code. It also bumps the registry slot when flags differ but still returns `false` on line 335, so if it ever became reachable the redraw signal would be lost.
**Fix:** Remove the unreachable `needs_invalidate` block (or replace it with a debug assertion/documenting the `Ready`-terminal invariant), or if it is intended as a future-proof guard, return `changed` when `before != after`.

### IN-06: Pool `stale_l` remains a single-slot `(scope, l)` that any FetchL can clear for all scopes

**File:** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs:96-109, 216, 245, 376, 383, 409, 463`
**Issue:** Scope-keying fixed the same-`l` cross-scope suppression, but the marker is still one `Option<(ServerScope, String)>` shared by the whole pool: two scopes cannot both hold a stale marker, a late old-scope job can overwrite the active scope's marker, and any non-empty `LResolved` or `FetchL` enqueue (or `CancelQueued`/`Disabled`) calls `clear_stale_l`, clearing every scope's marker. In the common case an unsuppressed row probe with a stale `l` still hits `LocationNotFoundError` and returns `StaleLocation`, so this mostly costs extra HTTP requests; if the server has also become unreachable, the lost marker can turn that into `Timeout` instead of the stale-L invalidation path.
**Fix:** Store per-scope markers in a small `BTreeMap<ServerScope, String>` (or key by scope plus generation/epoch) and clear only the matching scope on its own successful `FetchL`/`LResolved`.

---

_Reviewed: 2026-12-31T08:23:45Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
