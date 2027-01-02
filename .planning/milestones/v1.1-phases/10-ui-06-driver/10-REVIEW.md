---
phase: 10-ui-06-driver
reviewed: 2027-01-01T17:40:58Z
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
  warning: 2
  info: 0
  total: 2
  necessity: 0
status: issues_found
---

# Phase 10: Code Review Report

**Reviewed:** 2027-01-01T17:40:58Z
**Depth:** standard
**Files Reviewed:** 12
**Status:** issues_found

## Summary

Re-reviewed the current source state after the iteration-2 fixes for WR-05..WR-07. The three prior warnings are addressed at their cited sites: the `StaleLocation` reset no longer sets a frame-delayed pending wake cancel (WR-05), `ProbeControl::CancelQueued` now retains `QueuedJob::Session` jobs re-stamped with the new epoch (WR-06), and `SessionStore::moved` plus completion/target filtering close the deletion/move-before-fetch-completion ordering hole (WR-07). No critical findings or necessity findings remain.

Two warnings remain in the new WR-07 supporting state: the `moved` override map is never cleared when an add attempt ends and is not refreshed when the same session later moves outside an active attempt, so a stale override can drop the true recent session from a future add-open; and the fetched-hit failure path aborts the whole attempt for a deletion/move of *any* fetched session rather than only the selected recent session. Both are edge-case ordering defects in the newly added bookkeeping; no critical data-loss or security issue was identified.

## Warnings

### WR-08: `SessionStore::moved` overrides outlive the attempt and become stale on later moves, dropping a live recent session

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:262-275` (with `session_cache.rs:65-67,174-202`; `add_open.rs:366-373,608-613`)

**Issue:** `moved` is cleared only by `SessionStore::clear()` (`session_cache.rs:114`), `apply_created` (`:451`), and `apply_deleted` (`:460`). It is not cleared when an add attempt ends (`add_open.rs` `step` terminal branch `:504-506` clears only `add_open_fetched`; `fail_add_open_attempt` `sessions.rs:315` and `dispose` `add_open.rs:698` do the same). Worse, `SessionEvent::Moved` records an override only when `add_active || fetched_hit` (`sessions.rs:273-275`). Because `add_active` is scope-wide, every move event during an active attempt writes `moved[id] = new_key`, even for sessions unrelated to the added directory. When the attempt ends, those entries persist (bounded at 256), and when the same session moves again while no attempt is active, the branch does not update or remove the entry: it can early-return at `sessions.rs:262-264` (neither directory visible) or proceed to index/dirty updates (`:276-287`) while skipping the `moved` update. A later add-open for the session's current directory `X` then filters the fetched snapshot with `store.moved_dir(&row.id).is_none_or(|dir| dir == dir_key)` (`add_open.rs:366-369`) and promotes `target_live` to reject the id (`add_open.rs:608-613`) whenever the stale `moved` key differs from `X`. The true most-recent session is dropped, so `recent_session_id` falls back to another session or `None` (draft).

**Fix:** Keep `moved` current on every move and scope it to the attempt. For example, update `sessions.rs:273-275` to always refresh the entry (or remove it when not active):

```rust
if add_active || fetched_hit {
    store.record_moved(&id, &new_key);
} else {
    store.moved.remove(&id);
}
```

and clear `moved` (or clear only entries tagged with the ended attempt) when an attempt terminates in `add_open.rs` `step` (`:504-506`), `fail_add_open_attempt` (`sessions.rs:311-315`), and `dispose` (`add_open.rs:694-703`).

### WR-09: Fetched-hit deletion/move of any fetched session aborts the entire add attempt, not only the selected recent session

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:168-200,247-295` (with `add_open.rs:380-382`)

**Issue:** `apply_fetch_completions` stores every row id of the directory slice in `fetched_session_ids` (`add_open.rs:380-382`), not just the chosen `recent_session_id`. `SessionEvent::Deleted` (`sessions.rs:168-172,195-197,200`) and `SessionEvent::Moved` (`sessions.rs:247-251,289-291,294`) treat `fetched_hit` as "id present in that full set" and call `fail_add_open_attempt`, which transitions the machine to `Failed` with `WatchStop` (`sessions.rs:311-318`). Consequently, when the added directory has e.g. two fetched sessions `[S1 (recent), S2]` and `S2` is deleted or moved by another client while the attempt is `Awaiting`, the attempt fails and `S1` is never auto-opened (nor is the draft opened). The folder stays added/expanded (`add_folder_in` already persisted), so the user silently gets no open effect. Only a deletion/move of the selected `recent_session_id` invalidates the open target; for other fetched ids the snapshot should simply be adjusted (drop the id / keep the existing recent).

**Fix:** Compare the event id against the attempt's selected recent id before failing, and otherwise remove the id from the cached fetched set without terminating the attempt. For example, expose `recent_session_id` alongside `fetched_session_ids` in the lookup and:

```rust
let (fetched_hit, recent_hit) = {
    let fetched = scope_state.add_open_fetched.borrow();
    match fetched.as_ref() {
        Some(fetched) => (
            fetched.fetched_session_ids.contains(&id),
            fetched.recent_session_id.as_deref() == Some(id.as_str()),
        ),
        None => (false, false),
    }
};
// ... after recording tombstone / applying move:
if fetched_hit {
    if recent_hit {
        fail_watch = fail_add_open_attempt(scope_state);
    } else if let Some(fetched) = scope_state.add_open_fetched.borrow_mut().as_mut() {
        fetched.fetched_session_ids.remove(&id);
    }
}
```

Apply the same distinction to both the `Deleted` and `Moved` branches.

---

_Reviewed: 2027-01-01T17:40:58Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
