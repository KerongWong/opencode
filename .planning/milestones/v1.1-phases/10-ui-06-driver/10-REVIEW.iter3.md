---
phase: 10-ui-06-driver
reviewed: 2027-01-01T17:33:08Z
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
  warning: 3
  info: 0
  total: 3
  necessity: 0
status: issues_found
---

# Phase 10: Code Review Report

**Reviewed:** 2027-01-01T17:33:08Z
**Depth:** standard
**Files Reviewed:** 12
**Status:** issues_found

## Summary

Re-reviewed the current source state after the iteration-1 fixes for WR-01..WR-04. The four prior warnings are addressed at their cited sites: `ProbeControl::CancelQueued` no longer clears completed session fetches, `target_live` now consults tombstones and directory ownership, `open_draft_in` captures `replaces_composer` before the official call, and the `StaleLocation` reset marks a pending probe-wake cancel. All files still meet the standard-depth bar for security and data loss: no critical findings were identified.

Three new warnings remain in the current code: the WR-04 fix creates a wake-cancel flag that can cancel the replacement wake re-armed later in the same poll; availability's shared `CancelQueued` path still drops queued add-open session fetches without a completion; and the WR-02 fix misses deletions/moves that arrive before the one-shot fetch completion, letting a stale fetch snapshot reintroduce an uncached deleted or moved session. Necessity review found no category-4 findings (`necessity: 0`).

## Warnings

### WR-05: `StaleLocation` pending cancel flag cancels the replacement probe wake armed in the same poll

**File:** `packages/desktop/features/workspace-registry/src/availability.rs:406-410`

**Issue:** The iteration-1 fix sets `sa.pending_wake_cancel = true` and clears `sa.armed_wake_due` in the `StaleLocation` branch. The rest of the same `availability::poll` call then immediately starts a replacement `FetchingL` round whenever visible rows exist (`availability.rs:431-435`), computes `desired_wake = Some(now + PROBE_LOGICAL_DEADLINE_SECS)` and emits `tx.wake_at_key(PROBE_WAKE_KEY, due)` (`availability.rs:463-466`, `:477-481`). The pending flag is still `true` at the end of that poll, so the next frame's `flush_probe_wake_cancels` (`lib.rs:387`, `availability.rs:289-297`) emits `tx.cancel_wake(PROBE_WAKE_KEY)` and cancels the wake that was just armed. Because `armed_wake_due` already equals `desired_wake`, that frame's `wake_cmd` is `None` and no re-arm occurs. The probe deadline backstop is lost, contradicting the pending wake/cancel lifecycle contract that WR-04 was meant to close.

**Fix:** Do not route this branch through a frame-delayed pending cancel while a new wake is armed later in the same poll. Either keep `armed_wake_due` unchanged and let the existing `desired_wake` comparison emit `WakeAt` (new deadline) or `CancelWake` (`None`):

```rust
drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));
sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible);
// leave sa.armed_wake_due as-is; line 466 will re-arm or cancel correctly
host_batches.push(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() });
```

Or, if `pending_wake_cancel` is retained, clear it when `wake_cmd.is_some()` / emit the cancel directly in the same `tx` when no new wake is armed.

### WR-06: `CancelQueued` drops queued add-open session jobs without producing a completion

**File:** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs:424-430`

**Issue:** `ProbeControl::CancelQueued` bumps the pool epoch and clears the entire shared queue (`probe.rs:426`). The queue also holds `QueuedJob::Session` jobs created by `request_session_list` (`probe.rs:506-508`). If availability emits `CancelQueued` while an add-open fetch is still queued behind busy probe workers — for example on `StaleLocation` or `FetchL` timeout (`availability.rs:398`, `:411`, `:428`) — the queued `SessionJob` is silently discarded. The worker-side epoch check (`probe.rs:350-353`) likewise drops old-epoch jobs with `continue`, and no `RawSessionFetch::Failed` fallback is pushed. No completion ever reaches `apply_fetch_completions`, `add_open_fetched` stays `None`, and the active add attempt blocks on `next_event`'s `?` filter (`add_open.rs:447-448`) until the 10s watch expires into `Failed`, even when the directory had sessions. Availability probe cancellation should not cancel the independent Driver-A session fetch.

**Fix:** Separate session jobs from availability probe jobs (or preserve them on `CancelQueued`). For example, retain `QueuedJob::Session` entries and stamp them with the new epoch, dropping only `Probe` jobs:

```rust
let mut state = sh.state.lock()...;
state.epoch = state.epoch.wrapping_add(1);
let epoch = state.epoch;
state.queue.retain_mut(|job| match job {
    QueuedJob::Probe(_) => false,
    QueuedJob::Session(session) => { session.queue_epoch = epoch; true }
});
```

and in the worker/lane epoch-mismatch path push `fallback` for a dropped `SessionJob` instead of discarding it silently.

### WR-07: Deletion or move arriving before the Driver-A fetch completion is untracked and can be reintroduced by the stale snapshot

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:156-188`

**Issue:** The WR-02 fix records tombstones/liveness only when the affected id is already in `row_index` (`matched`) or already in `add_open_fetched.fetched_session_ids` (`fetched_hit`). For a DC-22 fetched-only session that is not in the official snapshot/`row_index` yet, a `SessionEvent::Deleted` arriving between `request_add_open_fetch` and its completion finds `matched == None` and `fetched_hit == false`, then returns `false` without recording a tombstone (`sessions.rs:186-188`). Likewise a `Moved` event in that window returns `false` (`sessions.rs:258-261`) without recording the new directory. When the in-flight fetch response (captured before the delete/move) completes, `apply_fetch_completions` (`add_open.rs:355-378`) builds `recent_session_id`/`fetched_session_ids` without consulting `SessionStore::tombstones` or the move state, and `target_live` (`add_open.rs:574-609`) finds no tombstone and no `dir_for_session` entry, treats the id as `in_fetched`, and `dispatch_open_recent` opens the deleted or moved session. This is the same WR-02 symptom (dead/wrong session opened) through the event-before-completion ordering. Additionally, when a matching `Deleted`/`Moved` does clear `add_open_fetched`, no terminal event is fed to the machine, so the attempt stalls in `Awaiting` until the deadline instead of failing promptly.

**Fix:** Track uncached deletions/moves for the active scope rather than dropping the event: record the tombstone (or new `directory_key`) even when the id is absent from `row_index`/`fetched_session_ids` while an `Awaiting` fetch for that scope exists, and have `apply_fetch_completions` drop tombstoned ids and reject rows whose current directory differs from `dir_key` before building `AddOpenFetched` (also reject if the recently deleted/moved id was the snapshot's first row). On a fetched-hit deletion/move, feed `AddOpenEvent::OpenFailed { attempt }` (or `Disposed`) so the watch stops immediately instead of waiting for `WatchTimedOut`.

---

_Reviewed: 2027-01-01T17:33:08Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
