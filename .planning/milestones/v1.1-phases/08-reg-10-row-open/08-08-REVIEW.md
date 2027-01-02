---
phase: 08-reg-10-row-open
reviewed: 2026-12-31T06:42:04Z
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
  critical: 1
  warning: 3
  info: 4
  total: 8
  necessity: 0
status: issues_found
---

# Phase 08-reg-10-row-open: Code Review Report

**Reviewed:** 2026-12-31T06:42:04Z
**Depth:** standard
**Files Reviewed:** 14
**Status:** issues_found

## Summary

Reviewed the full Phase 8 file scope at standard depth with particular attention to the Plan 08-08 gap closures in `availability.rs` and `registry/probe.rs`: CR-01 (`RoundTarget::SingleRows` prior preservation), CR-02 (`ProbeFailKind::StaleLocation` invalidation/re-fetch), and the `pending_single` visible-key filter.

The three intended gap-closure mechanics are present and work on their direct paths: `SingleRows` no longer calls `BeginRound` and merges pending rows through the shared `ReadyL` `sync_identity` + `EnqueueRow` flush (preserving other rows' priors); the `pending_single.retain(visible_key_set)` filter runs before completion handling, target selection and the `ReadyL` flush; and a current-epoch `StaleLocation` completion drives `Invalidate`, `Idle(AllVisible)`, `armed_wake_due = None`, `CancelQueued`, and a same-poll fresh `FetchL`, with `stale_l` cleared on non-empty `LResolved` in both native and wasm paths.

One new correctness hole remains in the CR-02 transport: `ProbeCompletion::LResolved` carries only `batch_epoch` and `directories`, with no originating scope/server or generation. Because per-scope `next_batch_epoch` counters start at 0 (first mint is 1) and new scopes start at generation 1, a late `LResolved` from the previous active scope can satisfy the new scope's `FetchingL` guard and corrupt that scope's round (wrong `L`, real `LResolved` later ignored). Two secondary warnings and four info-level items are also present.

## Critical Issues

### CR-01: `LResolved` is untagged, so a stale FetchL completion from another scope can be accepted as the active scope's `L`

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:362-366` (with `ProbeCompletion::LResolved` at line 114, `on_scope_leave` at lines 292-296, and per-scope `next_batch_epoch` at lines 229/243-246)
**Issue:** `ProbeItem::FetchL`/`ProbeCompletion::LResolved` carry only `batch_epoch` and `directories`; unlike `ProbeTag` (which carries `scope`, `generation`, `batch_epoch`, `row_attempt`), a fetch completion has no originating scope/server or generation. The matching guard in `poll` is:

```rust
if let Some((c_gen, cur_epoch, target, _deadline)) = cur_fetch
    && cur_epoch == batch_epoch
    && c_gen == generation
```

Both values are taken from the *new active scope's* cycle; the completion's origin is never checked. Each `ScopeAvailability` owns an independent `next_batch_epoch` starting at 0 (`first mint = 1`), and each `ScopeState::new` starts at `generation = 1`. When scope A is in `FetchingL { batch_epoch: 1 }` and the user switches to scope B, `on_scope_leave` (`availability.rs:292-296`) drains only already-queued completions and sends `CancelQueued` (which drops queued jobs but cannot stop a FetchL job already running on a worker). B then starts its own first fetch with `batch_epoch: 1`. If A's in-flight FetchL finishes after that, its `LResolved { batch_epoch: 1, directories }` is drained by B's poll and matches B's `FetchingL` (`generation == 1`, `cur_epoch == 1`). B then adopts A's `L` (or `Vec::new()` → `LFailed`), and B's own real `LResolved` is later ignored because `sa.cycle` is no longer `FetchingL`. Consequences: probes sent to B with A's directory location (or B stuck in `LFailed` with no probing until reconnect/scope re-entry/add) and extra stale-L invalidation churn. This violates the AVL-03 requirement to discard stale scope/generation/batch-epoch completions.
**Fix:** Tag the fetch request/completion with its originating identity and validate both ends (or use a pool-global monotonic fetch epoch that cannot collide across scopes). For example:
```rust
pub enum ProbeItem {
    FetchL { server: ServerKey, scope: ServerScope, generation: u64, batch_epoch: u64 },
    Row { server: ServerKey, l: String, tag: ProbeTag, key: String, directory: String },
}
pub enum ProbeCompletion {
    LResolved { scope: ServerScope, generation: u64, batch_epoch: u64, directories: Vec<String> },
    Row { tag: ProbeTag, key: String, answer: ProbeAnswer },
}
```
and in `poll`:
```rust
let cur_fetch = match &sa.cycle {
    ScopeCycle::FetchingL { generation: g, batch_epoch: b, target, deadline } => Some((*g, *b, *target, *deadline)),
    _ => None,
};
if let Some((c_gen, cur_epoch, target, _)) = cur_fetch
    && completion_scope == scope
    && completion_generation == generation
    && c_gen == generation
    && cur_epoch == batch_epoch
{ ... }
```
If adding scope/generation to the DTOs is undesirable, allocate `fresh_epoch` from an adapter/process-wide counter instead of per-scope `next_batch_epoch`, so epochs are globally unique and a previous scope's completion can never equal a new scope's epoch.

## Warnings

### WR-01: Pool-global `stale_l` is keyed only by the `l` string and survives `CancelQueued`/`Disabled`

**File:** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs:96-109,192,201,223-226,378-383`
**Issue:** `PoolShared.stale_l` is a single `Option<String>` shared by every scope and server in the window pool. `mark_stale_l` stores only the `l` path; `is_stale_l` short-circuits any row job whose `l` string matches, regardless of owning server/scope. Two scopes on different servers can legitimately share the same directory string (for example a local and remote server both using `/work` or `D:\work`). A late old-scope job can re-mark the marker after the new scope's FetchL cleared it, causing the new scope's row jobs to return `StaleLocation` before HTTP and forcing a spurious invalidate/refetch. The marker is also never cleared by `ProbeControl::CancelQueued` or `ProbeControl::Disabled` (only non-empty `LResolved` or `close_window`), so it can persist across scope/mode changes.
**Fix:** Scope the stale marker by originating server/scope (for example `HashMap<ServerKey, String>` or a small struct holding the server key and `l`) and clear it on `CancelQueued`/`Disabled`; or tag each stale marker with the fetch `batch_epoch` and only short-circuit jobs whose round matches. At minimum, clear `stale_l` when a new round's FetchL is queued (`ProbeControl::Enabled` with a FetchL item) before workers can consume it.

### WR-02: Empty-pending `SingleRows` completion falls straight into a full `AllVisible` probe round

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:377-379,418-423`
**Issue:** When `LResolved` completes a `RoundTarget::SingleRows` fetch and the filtered `pending_single` is empty (for example the added row was removed while the fetch was in flight, so line 356 filtered it out), the arm sets `sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible)`. In the same poll, the idle block at lines 418-423 sees `Idle(AllVisible)` with a non-empty `visible` list and immediately starts a fresh `FetchL` for `AllVisible`; its `LResolved` then runs `BeginRound` over all visible rows. This produces an unprompted full-table probe round on a row-removal (not an allowed AVL-02 trigger) and doubles the fetch cycle in that scenario. The `!sa.pending_single.is_empty()` half of the idle condition is also now dead for a non-fixture scope because the line-356 filter already restricts pending keys to the visible key set.
**Fix:** Represent the no-work idle state without the `AllVisible` target and gate the idle start on the target and pending list:
```rust
RoundTarget::SingleRows => {
    if sa.pending_single.is_empty() {
        sa.cycle = ScopeCycle::Idle(RoundTarget::SingleRows);
    }
}
```
and in the idle block:
```rust
if let Some(target) = idle_target
    && ((matches!(target, RoundTarget::AllVisible) && !visible.is_empty())
        || !sa.pending_single.is_empty())
{
    ...
}
```
so an empty single-row request ends idle instead of refetching all rows.

### WR-03: `State::open_keys` uses the compile-target platform instead of the host platform

**File:** `packages/desktop/features/workspace-registry/src/state.rs:372-381`
**Issue:** `open_keys` builds keys with `HostPlatform::current()` (line 374), while its callers in `sessions.rs` (`flush_loads` lines 300-312 and `expanded_changed` line 90) build `visible_set`/`open_keys`/`protected` with `host.host_platform()`. `path.rs:10-14` documents that `current()` is only a compile-target fallback and that the host must supply the active server's platform. When the host platform differs from `current()` (for example a wasm32/remote session), `open_keys` returns keys that never match the visible keys, so `flush_loads` treats open rows as non-open (cancels requests, trims cached rows, skips dirty refreshes) and `expanded_changed` protects the wrong keys.
**Fix:** Take the platform as a parameter (`pub fn open_keys(&self, scope: &ServerScope, platform: HostPlatform) -> HashSet<String>`) and pass `host.host_platform()` from the callers, or store the active platform on `State` when wired.

## Info

### IN-01: Duplicate `Fixture` guard and redundant `ready` re-check in `availability::poll`

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:312-315,355,419`
**Issue:** The `ScopeCycle::Fixture` check runs at lines 312-315 and again at line 355 inside the borrowed block with no mutation between them. Separately, `ready` is guaranteed true after the early return at line 316 (the ready branch starts at line 337), so the `&& ready` test inside the idle block at line 419 is always true.
**Fix:** Keep one `Fixture` guard after acquiring the scope borrow and drop the redundant `ready` re-check (or use the single computed `ready` value only for the branch choice).

### IN-02: Added/restored row probes queue the raw caller spelling instead of the stored row directory

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:261-269` (callers `actions.rs:129,285`)
**Issue:** `request_added_row(host, scope, directory)` stores the raw argument passed to `register_in`/`add_folder_in` in `pending_single`. `WorkspaceRegistry::register` normalizes new entries or restores an existing record's stored spelling (`model.rs:244,237`), so the `path=` probe target can differ from the row's stored `entry.directory` (trailing separators, duplicate separators, case), contradicting the exact-row-directory requirement (IN-03 from the prior review is still open).
**Fix:** Resolve the committed document entry by `directory_key(directory, host.host_platform())` and queue `entry.directory.clone()`, falling back to the raw argument only when no entry is found.

### IN-03: Inconsistent `ProbeFailKind` for empty-`l` and pool fallback paths

**File:** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs:150-154,219-221,248-250,413-416`
**Issue:** An empty `l` produces `Inconclusive(ProbeFailKind::Transport)` in `run_work` (line 415) but `Inconclusive(ProbeFailKind::Other)` in `execute_native_job`/`execute_wasm_job` (lines 220, 249), and the generic `fallback_for_item` Row fallback uses `Other` (line 153). All are fieldless and behave identically to the runtime, but diagnostics differ by path (prior IN-04 still open).
**Fix:** Choose one kind (e.g., `Transport`) and use it at `run_work`, both execute paths, and `fallback_for_item`.

### IN-04: Stale-L invalidation can leave an old `PROBE_WAKE_KEY` armed when no rows are visible

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:396-399,451-454`
**Issue:** The stale-L branch sets `sa.armed_wake_due = None` and relies on the same-poll idle path to schedule the fresh FetchL deadline. If the visible list is empty (so the idle path at lines 418-423 does not start a FetchL), `desired_wake` is also `None`; because `armed_wake_due` was already forced to `None`, the comparison at line 454 is equal and `wake_cmd` is `None`, so no `CancelWake` is emitted and the previously armed wake remains live until it fires.
**Fix:** Preserve the prior armed deadline when deciding whether to cancel, or emit `CancelWake` explicitly in the stale branch when no replacement fetch deadline will be scheduled.

---

_Reviewed: 2026-12-31T06:42:04Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
