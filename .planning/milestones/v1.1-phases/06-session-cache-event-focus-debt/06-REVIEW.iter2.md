---
phase: 06-session-cache-event-focus-debt
reviewed: 2026-12-30T16:45:58Z
depth: standard
files_reviewed: 9
files_reviewed_list:
  - packages/desktop/features/workspace-registry/src/session_cache.rs
  - packages/desktop/features/workspace-registry/src/sessions.rs
  - packages/desktop/features/workspace-registry/src/focus.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/row_view.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/status.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
findings:
  critical: 1
  warning: 4
  info: 1
  total: 6
  necessity: 2
status: issues_found
---

# Phase 06: Code Review Report

**Reviewed:** 2026-12-30T16:45:58Z
**Depth:** standard
**Files Reviewed:** 9
**Status:** issues_found

## Summary

Reviewed all 9 in-scope Rust source files at `standard` depth against Phase 6 base `407d76668eb041e2fc5db310d0d7b9ca3561f85d` (Phase 6 source checkpoint `0fc62d3586`, inspected via read-only `git diff` / `git show`), reading full current file contents and cross-referencing called modules and APIs (`view.rs`, `project.rs`, `actions.rs`, `model.rs`, `crates/opencode-kernel/src/slots.rs` and scheduler, Rune `Tx` clock/focus/wake implementation, `session/events/{mod,react,incoming/deleted}.rs`, `shell/tabs/actions.rs` `root_of`, `shell/nav/layout_state.rs`, `shell/navigation/customize.rs`, `workspace/windows/settings_sync.rs`, and `packages/schema/src/{session-id,identifier}.ts`). `TODOS.md` (workflow cross-check addition) was omitted as root planning notes, not Phase 6 product source.

Project rules respected (not flagged): `packages/desktop/AGENTS.md` `## No tests` forbids tests/mocks by design (none added, and none reported as missing); all 9 files are within budget (`session_cache.rs` 395, `sessions.rs` 497, `focus.rs` 487, `state.rs` 476, `row_view.rs` 139, `lib.rs` 533, `status.rs` 115, adapter `registry.rs` 566, Story 685 lines — all `<= 760` target and `<= 800` hard, Story `<= 720`); `#![forbid(unsafe_code)]` remains at `lib.rs:8`; zero `#[allow(dead_code)]`, `use crate::*`, or unsafe blocks in touched code. `necessity-review.md` was read and applied (2 necessity findings: 1 Warning, 1 Info; `necessity` is a subset of `warning` + `info` and is not added to `total`).

Verified sound Phase 6 behavior:
- `focus.rs` `session_elem_matches` (`strip_prefix("registry-row-session:")` -> `strip_prefix(dir_key)` -> `strip_prefix(':')` -> `rest == session.id`) is exactly equivalent to `format!("registry-row-session:{dir_key}:{id}") == elem_key` for arbitrary `dir_key` (colons included) without allocation; `restored_target` keys match `view.rs` rendered header keys (`registry-row-workspace:...`) and empty key (`registry-add-folder-empty`).
- `poll_focus_restore` writes via `registry_mut()` only when `next != before`, uses non-short-circuiting `wrote | apply_focus_effect(...)`, and reads commit-time `tx.clock()`/`tx.input_waiting()` in `row_focus_lost` (same logical clock base as `poll`'s `now` and `wake_at_key` deadlines).
- `RegistryStatusCandidates::project` masks only `failed`/`unread` and is shared by adapter `session_rows` and Story muted scenarios with truthful labels; Story `ACTIVITY_DIRTY_TRACE` and `"Candidate document (in-memory, persists() == false)"` accurately describe fixture evidence. Adapter `form.created` `data.form.sessionID` fallback, empty/`"global"` guard, `is_shutdown_interrupt` filter, and Activity-only `root_of` mapping match `06-CONTEXT.md`.
- The `06-04-SUMMARY` documented run-2 pre-boot child `root_of` limitation stems from official startup loading only `parentID=null` sessions (`SESSION_INDEX_PATH`) so official parent knowledge is absent; `root_of` is official's own resolver shared with official marks. It is an upstream data-availability boundary, not a Phase 6 code regression, and is not reported as a finding here.

Key defects found: a non-converging `trim_directory_entries` loop condition that stalls eviction and drives a perpetual per-frame `WORKSPACE_REGISTRY` slot-version bump (`CR-01`); `prepare` stepping the focus machine on a throwaway `Tx::default()` with the real logical clock so `PendingRestore` advances `asks`/`last_asked_at` while its replacement wake and focus effects are dropped (`WR-01`); inverted recency `seq` assignment during `row_index` bulk rebuild that evicts the newest sessions first (`WR-02`); singleton `protected` set in `expanded_changed` allowing other expanded rows' snapshots to be evicted (`WR-03`); plus 2 necessity items (`WR-04`, `IN-01`).

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: `trim_directory_entries` target formula non-converges and forces perpetual per-frame `WORKSPACE_REGISTRY` slot bumps

**File:** `packages/desktop/features/workspace-registry/src/session_cache.rs:224-260` (related: `packages/desktop/features/workspace-registry/src/session_cache.rs:218-220`, `packages/desktop/features/workspace-registry/src/sessions.rs:335, 339-344, 401`)
**Issue:** `evictable` in `trim_directory_entries` counts only non-protected, non-`Requested` candidates (`:245`, decremented per removal at `:253`), but its stopping `target` is computed as `max(MAX_DIRECTORY_ENTRIES - DIRECTORY_LRU_HYSTERESIS, protected_present)` = `max(224, protected_present)` (`:228-235`). Mixing `protected_present` (which is already excluded from `evictable` and `candidates`) into a candidate-only stopping threshold breaks convergence whenever `protected_present > MAX_DIRECTORY_ENTRIES` (256) while `evictable_directory_count` also exceeds 256:

- Reachable example: `entries` holds 257 expanded visible directories as `Loaded` (in `protected = expanded`, so `protected_present = 257`) plus 257 collapsed visible directories also cached as `Loaded` (retained because `flush_loads` retains `entries` by `visible_set` at `sessions.rs:348-349`, not by `expanded`; non-protected count = 257). All stamps match `current_stamp`, `dirty` is empty, `reload` is `Idle`.
- `directory_trim_needed(&expanded)` returns `evictable (257) > 256` = `true` (`:218-220`), so `needs_work` is `true` every frame (`sessions.rs:335`).
- `flush_loads` immediately calls `host.registry_mut()` at `sessions.rs:340`. On `App`, `registry_mut()` calls `slots.get_mut(&WORKSPACE_REGISTRY)` (`apps/desktop/src/workspace/registry.rs:276-278`), and `StateSlots::get_mut` bumps the `Tracked` cell version on `DerefMut` (`crates/opencode-kernel/src/slots.rs` `value_mut_touch` / `value_mut`). That version is hashed directly into `registry::stamp` (`workspace/registry.rs:87`), so the sidebar region is invalidated on every frame.
- Inside `trim_directory_entries`, `target = max(224, 257) = 257`, and the loop hits `if evictable <= target { break; }` on its very first iteration (`257 <= 257`) and removes nothing (`:247-250`), returning `changed = false` (`:259`). `flush_loads` returns `false` (`sessions.rs:424-426`), yet the `registry_mut()` bump at `sessions.rs:340` already happened and repeats on every subsequent frame forever.
- Even when `protected_present > 256` is smaller than initial `evictable` (e.g. `protected_present = 270`, `evictable = 300`), the loop evicts only down to `target = 270`, leaving `evictable (270) > MAX_DIRECTORY_ENTRIES (256)`. From the next frame onward it stalls at 270 exactly as above: `directory_trim_needed` stays true, nothing is evicted, and `WORKSPACE_REGISTRY` version bumps on every frame.

Result: (1) an infinite per-frame `WORKSPACE_REGISTRY` slot-version bump and continuous sidebar rebuild loop with no quiescent frame (directly regressing Phase 6's DBT-05 / WR-04 zero-per-frame-churn goal), and (2) the non-protected directory cache never shrinks below `protected_present` (bounded-cache WR-03 contract broken). Note that with `target` fixed, every other `needs_work` branch in `sessions.rs` corresponds 1:1 to an actual state mutation, so `registry_mut()` at `sessions.rs:340` will then only run on frames that really mutate state.

**Fix:** Since `candidates`/`evictable` already exclude `protected` and `Requested` entries, trim the candidate count to the constant hysteresis target `MAX_DIRECTORY_ENTRIES - DIRECTORY_LRU_HYSTERESIS` (224) with no `protected_present` floor (and compute removals from `candidates.len()` directly):
```rust
pub(crate) fn trim_directory_entries(&mut self, protected: &HashSet<String>) -> bool {
    if !self.directory_trim_needed(protected) {
        return false;
    }
    let target = MAX_DIRECTORY_ENTRIES.saturating_sub(DIRECTORY_LRU_HYSTERESIS);
    let mut candidates: Vec<(u64, String)> = self
        .entries
        .iter()
        .filter(|(key, load)| {
            !protected.contains(*key) && !matches!(load, RowLoad::Requested { .. })
        })
        .map(|(key, _)| (self.dir_lru.get(key).copied().unwrap_or(0), key.clone()))
        .collect();
    candidates.sort_unstable();
    let remove = candidates.len().saturating_sub(target);
    if remove == 0 {
        return false;
    }
    for (_, key) in candidates.into_iter().take(remove) {
        self.entries.remove(&key);
        self.dir_lru.remove(&key);
    }
    self.shrink_caches_after_bulk_change();
    true
}
```
After any trim triggered by `evictable > 256`, remaining `evictable` is exactly `224 < 256`, so `directory_trim_needed` is false on the next frame and `flush_loads` converges to zero `registry_mut()` calls.

## Warnings

### WR-01: `prepare` steps focus restoration with the real clock on a discarded `Tx::default()`, stranding `PendingRestore` wakes and dropping `Tracking` state

**File:** `packages/desktop/features/workspace-registry/src/lib.rs:444, 450-453` (related: `packages/desktop/features/workspace-registry/src/focus.rs:152-175, 194-208, 411-422`, `packages/desktop/apps/desktop/src/workspace/registry.rs:47-50`; callers outside review scope: `apps/desktop/src/shell/nav/layout_state.rs:346-348`, `apps/desktop/src/workspace/windows/settings_sync.rs:150`, `apps/desktop/src/shell/navigation/customize.rs:150`)
**Issue:** Phase 6 changed `prepare` from `poll(host, 0.0, &mut tx)` to `poll(host, now, &mut tx)` (`lib.rs:450-453`), and adapter `sync` now passes `let now = s.clock(); prepare(s, now)` (`apps/desktop/src/workspace/registry.rs:47-50`). `prepare` still constructs a local `Tx::default()` (`focused() == None`, `input_waiting() == false`, `clock() == 0.0` per Rune's `Tx::clock` doc) and drops it — along with every queued `tx.focus` / `tx.wake_at_key` / `tx.cancel_wake` — as soon as `poll` returns. `poll` unconditionally calls `crate::focus::poll_focus_restore(host, now, tx)` (`lib.rs:444`), which commits state mutations to the real `host.registry_mut()` at `focus.rs:411-415`.

Two concrete failure modes (the first is newly introduced by Phase 6's real-`now` change; the second is pre-existing behavior carried into the extracted `poll_focus_restore`):

1. **`PendingRestore` wake loss (Phase 6 regression):** Before Phase 6, `now = 0.0` made `frame.now <= last_asked_at` always true in `pending_poll` (`focus.rs:153`), so `prepare` never advanced `PendingRestore`. With real `s.clock()`, `pending_poll` now advances state during `prepare` while its `wake_at_key` is discarded:
   - A pending restore is armed at `t = 10.00` (`started_at = 10.00`, `last_asked_at = 10.00`, `asks = 1`) with a real keyed wake at `due = 10.12`. The first focus ask did not land (the target header was not mounted/focusable yet — the exact case `PendingRestore` follow-ups exist for).
   - At `t = 10.20`, before the 10.12 wake has been processed (e.g. window occluded/throttled, or wake queued behind event work), `sync_tab_layout` runs (e.g. cross-window settings sync at `settings_sync.rs:150` or sort change at `customize.rs:150`) -> `registry::sync` -> `prepare(s, 10.20)`.
   - In `pending_poll` (`focus.rs:153-174`): `frame.now (10.20) > last_asked_at (10.00)`, `now + EPS >= due (10.12)`, `focused` from default `Tx` is `None` (treated as passive by `passive_position`, `focus.rs:90`), `user_input` is `false` -> returns `PendingRestore { last_asked_at: 10.20, asks: 2, .. }` and `Transition { focus: Some(target), wake: At(10.35) }`.
   - `poll_focus_restore` writes this new state into real scope state (`focus.rs:412-415`), but `apply_focus_effect` (`focus.rs:422`) calls `tx.focus` and `tx.wake_at_key(SESSION_FOCUS_WAKE_KEY, 10.35)` on the throwaway `Tx::default()`, so neither executes.
   - On the next real poll frame at `t = 10.21`, the old 10.12 wake is consumed, and `pending_poll` computes `due = next_check_at(10.00, asks = 2) = 10.35` and takes the not-due branch (`frame.now + FOCUS_EPS < due` at `focus.rs:153-157`) which returns `SessionFocusEffect::None` **without re-arming `wake_at_key`**. Because the 10.35 wake was written to the discarded default `Tx` and the 10.12 wake is already consumed, **no wake is armed anymore**. `PendingRestore` is stranded in non-`Idle` state indefinitely and never restores focus (until unrelated user focus/input cancels it). Timeout/cancel branches of `pending_poll` similarly write `Idle` to real state while their `cancel_wake` is dropped.

2. **`Tracking` clobbered to `Idle` and double slot bump (pre-existing `Tx::default()` interaction):** When `sync`/`prepare` runs while `focus_restore` is `Tracking` on a session row that is still rendered and focused (e.g. `sync_tab_layout` from cross-window settings sync), `Tx::default().focused()` is `None`, so `focused_row` is `None` while `tracked_present` is `true`; `poll_transition` takes `None => cancel_to_idle(...)` (`focus.rs:207`) and writes `Idle` via `registry_mut()` (bumping `WORKSPACE_REGISTRY` once). On the next real poll frame `poll_focus_restore` sees the row still focused and transitions `Idle -> Tracking` (`focus.rs:187-191`), bumping `WORKSPACE_REGISTRY` a second time. If the row disappears in the gap while `Idle`, focus loss is not tracked and no restore is armed.

`sync_tab_layout(&mut self, tx: &mut Tx)` already holds a real frame `tx` at its call site (`shell/nav/layout_state.rs:346`), so routing it through a synthetic `Tx::default()` is avoidable.

**Fix:** Never run `poll_focus_restore` against a `Tx::default()`. Split `poll` so `prepare` only runs hydration/persist/load steps, and pass the real caller `tx` wherever a frame transaction exists:
```rust
// features/workspace-registry/src/lib.rs
pub fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    poll_inner(host, now, tx, true)
}

pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64) -> bool {
    let mut tx = Tx::default();
    poll_inner(host, now, &mut tx, false)
}

fn poll_inner(
    host: &mut dyn WorkspaceRegistryHost,
    now: f64,
    tx: &mut Tx,
    focus_poll: bool,
) -> bool {
    // ... existing body up to drain/flush_loads ...
    if focus_poll {
        changed |= crate::focus::poll_focus_restore(host, now, tx);
    }
    changed
}
```
Additionally, give the adapter a `sync_with_tx(s: &mut App, tx: &mut Tx)` that calls `opencode_feature_workspace_registry::poll(s, s.clock(), tx)` and use it from `App::sync_tab_layout` (`shell/nav/layout_state.rs:348`) instead of `registry::sync(self)` so layout/sync transitions observe real `tx.focused()` and commit focus/wake effects to the runtime.

### WR-02: `row_index` bulk rebuild assigns recency `seq` in reverse-chronological `BTreeMap` key order, so `trim_row_index` evicts the newest sessions first

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:446-455, 484-492` (related: `packages/desktop/features/workspace-registry/src/session_cache.rs:283-316`; ID encoding outside review scope: `packages/schema/src/session-id.ts:9`, `packages/schema/src/identifier.ts:31-35`)
**Issue:** `row_index` eviction claims to be recency-ordered ("Bounded `session_id -> directory_key` mapping with a recency sequence for ordered eviction", `session_cache.rs:51`; "Evicts the least-recently-touched session index entries", `:283`; module doc `:5` "Eviction follows epoch and recency sequence order, never map key order"), but the bulk rebuild after `flush_loads` populates `seq` in **inverted** recency order:

- `snapshot_index` is a `BTreeMap<String, String>` keyed by session `id` (`sessions.rs:446`), iterated in **ascending string `id` order** at `sessions.rs:488` (`for (id, dir) in &snapshot_index`).
- `index_session` (`session_cache.rs:303-316`) assigns `seq = self.next_lru_seq()` (monotonically increasing) on every insert.
- Session IDs are `"ses_" + descending()` (`packages/schema/src/session-id.ts:9`), and `descending()` encodes `value = ~current` as big-endian hex (`identifier.ts:31-35`). Newer timestamps therefore produce **lexicographically smaller** `id` strings, so `BTreeMap` ascending iteration visits **newest sessions first, oldest sessions last**.
- Consequently the **newest** sessions receive the **smallest** `seq` and the **oldest** sessions receive the **largest** `seq`. `trim_row_index` (`session_cache.rs:290-299`) sorts `(seq, id)` ascending and removes `.take(remove)` — i.e. **evicts the newest sessions first** whenever `row_index.len() > MAX_SESSION_INDEX` (4096). Bulk rebuild also does not call `touch_row_index`, so all rows in a rebuilt directory get batch-order `seq` regardless of actual use.

Compounding this, `snapshot_index` (`sessions.rs:447-455`) includes **all** non-parent root rows from `filtered` for applied directories without `SESSION_LIMIT` (50) capping, whereas `entries` only renders the top 50 (`project.rs:12, 49`). When `row_index` exceeds 4096, non-rendered tail rows (positions 51..500+) crowd out rendered top-50 rows from `row_index`. Once a displayed session is evicted from `row_index`, `session_event` (`sessions.rs:158, 188`) gets `None` from `dir_for_session` and returns `false` without running `apply_deleted` (no tombstone, no immediate `remove_from_rows`, no dirty mark) or marking `dirty`/`touch_row_index` — dropping event-driven updates onto later `session_stamp` polling and defeating `tombstone_ids` protection for that row.

**Fix:** Assign `seq` so least-recently-active entries get the smallest `seq` (evicted first) and newest/rendered rows get the largest `seq` (kept). At minimum iterate `snapshot_index` in reverse ID order (`.iter().rev()` yields oldest `id` first, newest last, matching chronological age for `descending()` IDs); better, derive `row_index` from `grouped` (the capped rows actually stored in `entries`, indexed last / with freshest `seq`) and assign `seq` in ascending `activity` order:
```rust
// In flush_loads, replace the snapshot_index insertion order so oldest IDs get smallest seq
// and newest IDs get largest seq (descending() IDs are newest-first in BTreeMap ascending order):
for (id, dir) in snapshot_index.iter().rev() {
    if applied_keys.contains(dir) && !store.tombstones.contains_key(id) {
        store.index_session(id, dir);
    }
}
```
Prefer also prioritizing the rendered `grouped` rows (the 50 rows per directory stored in `entries`) for `row_index` retention before unrendered tail rows so displayed sessions are not the first evicted from `row_index`.

### WR-03: `expanded_changed` passes a singleton `protected` set, letting `request_row` evict other expanded rows' cached snapshots

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:103-106` (related: `packages/desktop/features/workspace-registry/src/session_cache.rs:184-186, 222-260`)
**Issue:** `request_row` always runs `self.trim_directory_entries(protected)` (`session_cache.rs:185`), and `trim_directory_entries` protects only keys in its `protected` argument (plus `Requested` entries). `flush_loads` passes `&expanded` (all expanded visible keys, `sessions.rs:372, 397, 401`), but `expanded_changed` passes only the single toggled key:
```rust
let protected: HashSet<String> = HashSet::from([key.to_owned()]);
store.request_row(key, &protected);
```
**Failure scenario:** `entries` has accumulated >256 non-`Requested` cached `Loaded` rows across visible directories (retained by `visible_set`). Several workspace directories A, B, C are currently expanded with non-empty `Loaded` snapshots, and the user expands directory D via a click or key press (`set_expanded_in` -> `expanded_changed(..., true)` at `sessions.rs:172`/`actions.rs:255`). `request_row` sets D to `Requested` and calls `trim_directory_entries` with `protected = {D}`. Neither A, B, nor C is in `protected` (and their entries are `Loaded`, not `Requested`), so if they fall within the oldest `dir_lru` candidates (`evictable - 224` entries are evicted), their `Loaded` entries are deleted from `entries`. Their cached rows are then gone on the current event's view pass (before the next `INGEST_HYDRATE` `flush_loads` runs): `rows_for` falls back to `empty_rows()` (`session_cache.rs:139-146`) and `session_rows` renders the `"rune.registry.noSessions"` placeholder (`row_view.rs:30-43`) for already-expanded rows, followed by an extra refetch and redraw on the next `flush_loads` when it notices `None` in `expanded` (`sessions.rs:326-328`). This violates `trim_directory_entries`'s own contract of "protecting the `protected` open rows" (`session_cache.rs:222-223`).

**Fix:** Build `protected` in `expanded_changed` from all expanded visible directory keys (same `expanded` set built in `flush_loads` at `sessions.rs:290-300`) rather than a singleton set:
```rust
let protected: HashSet<String> = doc
    .visible()
    .into_iter()
    .map(|entry| directory_key(&entry.directory, host.host_platform()))
    .filter(|k| !k.is_empty() && doc.expanded(k))
    .collect();
if should_request {
    store.request_row(key, &protected);
}
```
(Computed from `host.registry().get(scope)` before `host.registry_mut()`, matching the immutable read pattern used above in `expanded_changed`.)

### WR-04: Impossible-state guard — `current_stamp.unwrap_or_else` fallback is unreachable after the `expanded` domain switch

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:428`
**Category:** necessity
**Issue:** `current_stamp.unwrap_or_else(|| host.session_stamp(&server))` guards against `current_stamp == None`, which cannot occur at this line in Phase 6:
- `current_stamp` is `None` iff `expanded.is_empty()` (`sessions.rs:303-307`).
- Reaching line 428 requires `requested_keys` to be non-empty, because lines 424-426 return early when `requested_keys.is_empty()`.
- `requested_keys` is collected only from entries satisfying `expanded.contains(*key)` (`sessions.rs:418-420`), so `!requested_keys.is_empty()` proves `expanded` is non-empty, which proves `current_stamp` is `Some(_)` at line 428.

In base (`407d7666`), this fallback was reachable because `request_attempts` collected every `Requested` row in `store.entries` regardless of `expanded`. Phase 6 restricted the request domain to `expanded` without updating the stamp fallback, leaving an unreachable state guard (Impossible-state guard subtype).
**Fix:** Use `current_stamp.unwrap_or_default()` (or restructure `let Some(fetch_stamp) = current_stamp else { return changed; };` to encode the non-empty `expanded` invariant in control flow) and remove the redundant `host.session_stamp(&server)` fallback call:
```rust
let Some(fetch_stamp) = current_stamp else {
    return changed;
};
```

## Info

### IN-01: Cargo-culted pattern — `shrink_caches_after_bulk_change` is a no-op on `BTreeMap`/`BTreeSet`

**File:** `packages/desktop/features/workspace-registry/src/session_cache.rs:375-394` (call sites: `session_cache.rs:114, 257, 280, 300` and `packages/desktop/features/workspace-registry/src/sessions.rs:404`)
**Category:** necessity
**Issue:** `shrink_caches_after_bulk_change` is the substituted "`shrink_to` hysteresis" helper for the BTree caches (06-01 summary deviation 1). Every branch is guarded by `if self.<map>.is_empty()` and assigns `BTreeMap::new()` / `BTreeSet::new()`:
- For **non-empty** maps/sets — the only case where capacity hysteresis/shrinking is meaningful — it does nothing at all.
- For **already-empty** `BTreeMap`/`BTreeSet` — which are node-based trees without a contiguous backing `Vec`/`HashMap` capacity reservation — `clear()` and removing all elements already deallocate their nodes; replacing an empty map with `BTreeMap::new()` releases no additional capacity. In `SessionStore::clear` (`session_cache.rs:106-114`) it runs immediately after `.clear()` on the very same collections, guaranteeing all five branches are no-ops there.
- It is also invoked unconditionally in `trim_tombstones` (`session_cache.rs:280`) on every `apply_deleted` even when no tombstone exceeded the cap, and at the end of every `flush_loads` `needs_work` block (`sessions.rs:404`), running five empty checks that free nothing. Its doc comment ("releasing an emptied map ... is the allocation-shrink equivalent") describes an effect `BTreeMap::new()` assignment on an empty map cannot provide.
**Fix:** Remove `shrink_caches_after_bulk_change` and its call sites (or document the hysteresis caps alone as the BTree bounding mechanism and drop the helper), avoiding dead no-op bookkeeping carried into future Phase 8 `row_open` cache work.

---

_Reviewed: 2026-12-30T16:45:58Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
