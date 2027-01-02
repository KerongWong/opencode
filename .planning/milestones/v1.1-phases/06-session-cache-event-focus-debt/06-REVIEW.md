---
phase: 06-session-cache-event-focus-debt
reviewed: 2026-12-30T17:02:00Z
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
  critical: 0
  warning: 1
  info: 1
  total: 2
  necessity: 2
status: issues_found
---

# Phase 06: Code Review Report

**Reviewed:** 2026-12-30T17:02:00Z
**Depth:** standard
**Files Reviewed:** 9
**Status:** issues_found

## Summary

Iteration 2 re-review after iteration 1 fixes. All 9 scoped `.rs` files were read in full from the **current working tree on disk** (Phase 6 checkpoint `0fc62d3586` plus uncommitted fixer edits in `lib.rs`, `session_cache.rs`, and `sessions.rs` — confirmed via read-only `git status` / `git diff HEAD` showing exactly those 3 modified `.rs` files). Cross-referenced callers and callees outside the file list (`project.rs`, `view.rs`, `actions.rs`, `model.rs`, `path.rs`, `host.rs`, `crates/opencode-kernel/src/scheduler/mod.rs`, `tick.rs`, `shell/tick_cadence/adapter.rs`, `shell/tick_cadence/adapter/fast_exit.rs`, `features/tick-cadence/src/{skip_flags,cert,cadence}.rs`, `shell/nav/layout_state.rs`, `session/events/{mod,react}.rs`, `packages/schema/src/{session-id,identifier}.ts`, and `.planning/ROADMAP.md`). Only read-only git commands ran; no source files or other planning files were modified.

### Iteration 1 fix verification verdicts (all four resolved)

- **CR-01 — resolved.** `trim_directory_entries` (`session_cache.rs:226-250`) now trims candidates to `MAX_DIRECTORY_ENTRIES - DIRECTORY_LRU_HYSTERESIS` (224, `:230`) via `remove = candidates.len().saturating_sub(target)` (`:240`). `evictable_directory_count` (`:209-216`) and `candidates` (`:231-238`) use the exact same filter (`!protected.contains(*key) && !matches!(load, RowLoad::Requested { .. })`), so whenever `directory_trim_needed` is true (`evictable > 256`, `:218-220`), `remove >= 33` entries are actually removed and remaining `evictable` is exactly 224 < 256 — `directory_trim_needed` turns false immediately after the trim (`changed` in `flush_loads` is true at `sessions.rs:418-420` only on a real removal). Verified the specific edge cases: (a) `Requested` rows are excluded from both `evictable_directory_count` and `candidates`, so any number of lingering `Requested` rows cannot keep `directory_trim_needed` true (and non-`expanded` `Requested` rows are also cancelled to `Unloaded`/`Loaded` in the same `flush_loads` pass at `sessions.rs:393-404`); (b) `protected` (`expanded` visible keys) growth is bounded by user-expanded visible workspaces and protected by design (ROADMAP criterion 4 "directory LRU protects expanded/requested rows"); (c) every `needs_work` disjunct (`sessions.rs:331-352`) maps 1:1 to a real mutation setting `changed = true` inside `:356-422`, and the later `registry_mut()` at `:464` runs only when `requested_keys` is non-empty (`:441-443`) and all its keys still pass the `Requested`/`expanded` filter so `applied_keys` is non-empty (`:470-495`). Steady frames therefore make zero `registry_mut()` calls and bump neither `WORKSPACE_REGISTRY` version nor `registry::stamp`. `dir_lru` remains a strict subset of `entries` keys (removed together at `session_cache.rs:245-246` and retained together at `sessions.rs:366-367`).

- **WR-01 — resolved.** `prepare` (`lib.rs:457-461`) now runs only `poll_host_steps` on a local `Tx::default()` and never calls `poll_focus_restore`; `poll` (`lib.rs:374-378`) runs `poll_host_steps` followed by non-short-circuiting `changed |= crate::focus::poll_focus_restore(host, now, tx)` on the caller's real `tx`. Checked all callers:
  - `prepare` has exactly one caller, adapter `sync` (`apps/desktop/src/workspace/registry.rs:47-50`), which itself has exactly two call sites: `builder.add_setup("workspace_registry.prepare", ...)` (`registry.rs:557-559`, startup setup with no frame transaction, `focus_restore` initially `Idle`) and `App::sync_tab_layout` (`shell/nav/layout_state.rs:348`, called from `shell/navigation/customize.rs:150`, `workspace/windows/settings_sync.rs:150`, and Story closures `dialogs/settings/stories.rs:42` / `shell/view/peek_story.rs:47`). None of those event handlers relied on `Tx::default()` focus stepping (which only produced bogus `Tracking -> Idle` cancellations or wake-dropping `PendingRestore` advances). Synchronous focus loss is still tracked at commit time on real `tx` via `.on_focus_change` -> `row_focus_lost` (`row_view.rs:104-108`, `focus.rs:425-487`), and `poll` runs focus restore with real `tx.focused()`, `tx.input_waiting()`, and committed `tx.focus`/`tx.wake_at_key`/`tx.cancel_wake` effects.
  - `poll` cannot be skipped on layout/preview/Story/idle frames: `workspace_registry.poll` is scheduled at `INGEST_HYDRATE` (`registry.rs:560-564`); `"workspace_registry.poll"` is absent from `system_skip_flags` (`features/tick-cadence/src/skip_flags.rs:146-213` -> `flags = 0` -> `should_skip_system` always false) and absent from `FAST_EXIT_KNOWN_UNFLAGGED` (`skip_flags.rs:58-75` -> `is_fast_exit_covered_system` false -> `fast_exit_ok` false at `apps/desktop/src/tick.rs:306` -> `try_certify_fast_exit` never certifies a pre-`SpanBatch` fast exit, so `run_all_indexed` runs it). Focus restore is never double-run from `prepare` because `poll` is its sole caller.
  - `prepare` keeps the exact `pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64)` signature with adapter `let now = s.clock(); prepare(s, now)` (`registry.rs:48-49`), satisfying ROADMAP success criterion 2 ("`prepare(host, now)` receives `tx.clock()` rather than a poisoned constant") and plan source-token gates. Inside `prepare`, `now` is not forwarded because nothing left in `poll_host_steps` consumes a timestamp (the only closure callback reached, `pending.done` in `actions.rs:347`, ignores `_tx` and uses `host.now_ms()`); `let _ = now;` (`lib.rs:458`) marks it used without triggering clippy `-D warnings` (`f64` is `Copy`, so `let_underscore_drop` does not apply).
  - Minor non-finding note: `poll` now also calls `poll_focus_restore` on mode-off frames (pre-split `poll` early-returned on `!registry_enabled()`). `clear_disabled_state` (`lib.rs:341-352`) leaves `focus_restore = Idle` and `entries` empty, and no mode-off path repopulates `entries`, so `poll_focus_restore` always no-ops with `next == before` and performs zero `registry_mut()` writes while off.

- **WR-02 — resolved.** The uncapped ascending-`id` `BTreeMap` `snapshot_index` rebuild is replaced by `store.reindex_directories(&applied_keys, &grouped)` (`sessions.rs:491-493`; implementation at `session_cache.rs:313-354`), seeded from `project::group_for_directories` (`project.rs:28-56`: active server, root `parent_id.is_none()`, non-archived, sorted `activity` desc then `id` asc, truncated to `SESSION_LIMIT = 50` — the exact rows stored in `entries[key]` at `sessions.rs:476-486`).
  - New entries receive `seq` from `next_lru_seq()` while iterating ascending `activity` with `id`-descending tie-break (`session_cache.rs:338-340`, `:341-352`); for `descending()` IDs (`packages/schema/src/session-id.ts:9`, `identifier.ts:31-35` — newer IDs are lexicographically smaller fixed-width hex) equal-activity newer sessions sort later and get larger `seq`, so `trim_row_index` (`:275-291`, ascending `(seq, id)`) evicts oldest least-recently-active entries first. Retained same-directory rows keep their prior recency `seq` (`:342` skips existing keys, preserving `touch_row_index` recency); `trim_row_index()` runs once per batch instead of per insert. Stale `dir` mappings for moved rows are removed by `retain` (`:328-331`) and re-inserted with the current `dir`.
  - Checked every `row_index` reader/writer (`dir_for_session`, `index_session`, `touch_row_index`, `session_event` `Deleted`/`Activity`/`Archived`/`Unarchived`/`Renamed` at `sessions.rs:175, 205`, `Moved` at `:233`, `session_dir_key` at `state.rs:412` used by `view.rs:83` which ORs a `sessions_for` scan, and `flush_loads` `visible_set` prune at `:374-383`): immediately after any `reindex_directories` batch (modulo >4096-entry `trim_row_index` pressure), `row_index` covers 100% of rendered rows in `applied` directories, and `retain` preserves non-`applied` directories' index entries. Dropping non-rendered tail rows beyond `SESSION_LIMIT` from `row_index` loses no dirty-marking or lazy-load lookup because non-rendered rows are absent from `entries[key]` (nothing rendered to remove immediately), `tombstone_ids` pre-group filtering still excludes deleted IDs from fresh `grouped` data (`sessions.rs:447-462`), and official `apply_created`/`apply_archive`/`apply_deleted` run in `apply_event_shared` (`session/events/mod.rs:346-355`) before `react` (`:268`) bumps `Tracked` `s.sessions` version — which feeds `session_stamp` (`workspace/registry.rs:134-137`) and `flush_loads`'s authoritative `Some(*stamp) != current_stamp` reload comparison (`sessions.rs:346-351, 409-411`) on the very next `flush_loads` regardless of `row_index`. Even under >4096-entry LRU pressure that evicts a rendered row from `row_index`, an `id` lookup miss (`dir_for_session` `None`) merely skips `session_event`'s immediate per-row fast path and falls back to that `stamp` reload; `dirty` (directory keys) and `tombstones` are independent of `trim_row_index` session-id eviction. Reconnect (`session_reconnected` -> `clear` + `ReloadState::Pending`, `:266-283`) clears `row_index` and re-requests all `expanded` in the same `flush_loads` (`:384-390`), keeping reload/`applied_keys`/`expanded` pairing intact. Re-indexing does not re-index `entries` rows of other already-`Loaded` expanded directories in an unrelated partial batch, which is fine because their prior index entries are retained (`!applied.contains(&entry.dir)`).

- **WR-03 — resolved.** `expanded_changed` (`sessions.rs:87-104`) builds `protected` from all currently expanded visible directory keys (`doc.visible()` mapped through `directory_key`, non-empty, `doc.expanded(&dir_key)`) using an immutable `host.registry()` read before `host.registry_mut()`, and passes `&protected` to `store.request_row(key, &protected)` (`:122`). On collapse (`expanded == false`), `protected` is empty (`:102-104`) but the collapse path only calls `store.cancel_request(key)` (`:125`), which never calls `trim_directory_entries`. Verified every `request_row` and `trim_directory_entries` caller in the crate: `sessions.rs:122` passes the full visible-expanded set, and `flush_loads` passes `&expanded` (`sessions.rs:389, 414, 418`); no caller passes a singleton `protected` set anymore.

### Remaining necessity items (out of `critical_warning` fix scope — intentionally preserved in this report)

The two iteration-1 necessity items (`WR-04`, `IN-01`) were left unfixed by the iteration-1 fixer because `**Category:** necessity` is outside `critical_warning` fix scope. Both are still present unchanged in current source (line references updated for edits above them) and are carried in this report under fresh `id_seed` IDs (`WR-05` and `IN-02`, starting at `WR=4` -> `WR-05` and `IN=1` -> `IN-02` with no ID collision). They are documented rather than force-removed under default fix scope so removal remains an explicit human scope decision (`necessity-review.md` / #4100); resolving them or explicitly deferring them under `--all` keeps the ledger consistent. `necessity: 2` counts both among `warning` + `info` (`1 + 1 = 2`) and is not added to `total` (`0 + 1 + 1 = 2`).

### Project rules and hygiene verification

- `packages/desktop/AGENTS.md` `## No tests` respected: zero tests, mocks, or `#[test]`/`#[cfg(test)]` code exist or were requested (not flagged).
- Line budgets all within `<= 760` target and `<= 800` hard cap: `session_cache.rs` 433, `sessions.rs` 497, `focus.rs` 487, `state.rs` 476, `row_view.rs` 139, `lib.rs` 541, `status.rs` 115, adapter `registry.rs` 566, Story `685` lines (also within Story `<= 720` budget).
- `#![forbid(unsafe_code)]` intact at `lib.rs:8`; grep over all 9 files found zero `#[allow(dead_code)]`, `use crate::*`, or `unsafe` blocks.
- Locked ADR `remove` semantics and default-off zero Registry read/write semantics are untouched by the fixes: `apply_change` still gates on `host.registry_enabled()` (`actions.rs:189`), `hydrate_scope` still gates on `host.persists()` before any storage read/write (`lib.rs:67-77`), and `session_event` / `session_reconnected` / adapter `on_session_event` / `on_reconnected` retain their mode-off early returns. Human-attended real-host items staying `pending (manual/human-attended)` were not flagged.
- `necessity-review.md` was read before classifying findings (`necessity: 2`, both provable/clearly evidenced in source, neither Critical).

## Narrative Findings (AI reviewer)

No Critical or non-necessity Warning/Info defects remain from iteration 1 or were introduced by its fixes. The two remaining findings below are necessity-only items carried over from iteration 1 (`WR-04` -> `WR-05`, `IN-01` -> `IN-02`) and are out of default `critical_warning` fixer scope via their `**Category:** necessity` markers.

## Warnings

### WR-05: Impossible-state guard — `current_stamp.unwrap_or_else` fallback is unreachable after the `expanded` domain switch (prior WR-04, still present)

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:445` (invariant proof at `sessions.rs:320-324, 424-440`)
**Category:** necessity
**Issue:** `let fetch_stamp = current_stamp.unwrap_or_else(|| host.session_stamp(&server));` guards against `current_stamp == None`, a state that provably cannot occur at line 445:
- `current_stamp` is `None` if and only if `expanded.is_empty()` (`sessions.rs:320-324`: `if expanded.is_empty() { None } else { Some(host.session_stamp(&server)) }`).
- Execution reaches line 445 only after `if requested_keys.is_empty() { return changed; }` (`sessions.rs:441-443`), so `requested_keys` is non-empty at line 445.
- `requested_keys` is collected exclusively from `store.entries` entries whose key satisfies `expanded.contains(*key)` (`sessions.rs:432-437`). `requested_keys` non-empty therefore proves `expanded` is non-empty, which proves `current_stamp` is `Some(_)`.

Consequently the `unwrap_or_else` closure (including the redundant `host.session_stamp(&server)` call) is dead code reachable only if the `requested_keys` domain invariant breaks in a future edit, not in any current execution path. Iteration 1's fixer intentionally left it unchanged because `Category: necessity` is excluded from `critical_warning` fix scope.
**Fix:** Encode the proven non-empty `expanded` / `Some(current_stamp)` invariant directly in control flow and drop the unreachable fallback call (requires human `all` fix scope or manual removal per #4100):
```rust
let Some(fetch_stamp) = current_stamp else {
    return changed;
};
```

## Info

### IN-02: Cargo-culted pattern — `shrink_caches_after_bulk_change` remains a no-op on `BTreeMap`/`BTreeSet` (prior IN-01, still present)

**File:** `packages/desktop/features/workspace-registry/src/session_cache.rs:413-432` (call sites: `session_cache.rs:114, 248, 270, 290` and `packages/desktop/features/workspace-registry/src/sessions.rs:421`)
**Category:** necessity
**Issue:** `shrink_caches_after_bulk_change` is still carried over as the "`shrink_to` hysteresis" helper for BTree-backed caches, yet all five branches are guarded by `.is_empty()` and assign `BTreeMap::new()` / `BTreeSet::new()`:
- On **non-empty** collections (where capacity hysteresis would matter) the body does nothing.
- On **already-empty** `BTreeMap`/`BTreeSet` node-based collections, removing elements / `.clear()` already freed their nodes and an empty tree reserves no contiguous backing capacity, so assigning `BTreeMap::new()` / `BTreeSet::new()` releases nothing. In `SessionStore::clear` (`session_cache.rs:104-115`) it is invoked immediately after `.clear()` on the very same five collections, guaranteeing all five branches are no-ops there.
- It also runs unconditionally in `trim_tombstones` (`session_cache.rs:270`) on every `apply_deleted` even when no tombstone exceeded `MAX_TOMBSTONES`, and unconditionally at the end of every `flush_loads` `needs_work` block (`sessions.rs:421`), executing five empty checks per dirty pass that free no memory. Its doc comment ("releasing an emptied map ... is the allocation-shrink equivalent", `session_cache.rs:413-415`) describes an effect `BTreeMap::new()` assignment on an already-empty BTree map cannot provide.

Iteration 1's fixer intentionally left it unchanged because `Category: necessity` is excluded from `critical_warning` fix scope.
**Fix:** Remove `shrink_caches_after_bulk_change` and its five call sites (or drop the helper and document the `MAX_*` hysteresis caps alone as the BTree bounding mechanism), subject to human scope approval for necessity removal.

---

_Reviewed: 2026-12-30T17:02:00Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
