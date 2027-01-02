---
phase: 06
fixed_at: 2026-12-30T16:53:57Z
review_path: /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/06-session-cache-event-focus-debt/06-REVIEW.md
iteration: 1
findings_in_scope: 4
fixed: 4
skipped: 0
status: all_fixed
---

# Phase 6: Code Review Fix Report

**Fixed at:** 2026-12-30T16:53:57Z
**Source review:** /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/06-session-cache-event-focus-debt/06-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 4
- Fixed: 4
- Skipped: 0
- Out of scope for critical_warning (left open): WR-04 (necessity), IN-01 (info/necessity)
- Git/worktree policy: `workflow.use_worktrees` is `false`, so all edits and verification ran directly in the main checkout (`/Users/kerong/Kerong/01-project/02-opensource/opencode`). Per `AGENTS.md` and the run's no-git policy, zero git mutations ran and all fix edits remain uncommitted in the working tree. Zero automated tests were added or run (`packages/desktop` no-tests rule). Runtime/Story behavior verification of these logic fixes is left to the phase verifier; live Story/headless execution was not run here.

## Fixed Issues

### CR-01: `trim_directory_entries` target formula non-converges and forces perpetual per-frame `WORKSPACE_REGISTRY` slot bumps

**Files modified:** `packages/desktop/features/workspace-registry/src/session_cache.rs`
**Commit:** — (uncommitted — no-git policy per AGENTS.md)
**Applied fix:** Removed the `protected_present` floor and the non-converging `evictable` loop counter from `trim_directory_entries`. Because `directory_trim_needed` and `candidates` both count the exact same non-protected, non-`Requested` entry set, trimming `candidates` by `candidates.len().saturating_sub(MAX_DIRECTORY_ENTRIES.saturating_sub(DIRECTORY_LRU_HYSTERESIS))` removes down to 224 candidates whenever `evictable > 256` (224). Protected (`expanded`) and in-flight `Requested` entries are never candidates and never evicted, and after any trim `evictable` is 224 < 256 so `directory_trim_needed` turns false on the next frame and `flush_loads` stops calling `registry_mut()` on steady frames. Hysteresis caps and `shrink_caches_after_bulk_change()` bookkeeping are preserved. This is a logic fix; runtime convergence behavior verification is left to the phase verifier.
**Verification:** Ran in the main checkout (worktrees disabled). Tier 1 re-read lines 216–255 and confirmed surrounding code intact; `wc -l` = 433 lines (<= 760); forbidden-token scan (`split(':')`, `split_once(':')`, `tab.title`, `#[allow(dead_code)]`, `use crate::*`, `keys().next()`, `next_attempt`) clean. `cargo check -p opencode-feature-workspace-registry --offline` exited 0, and full-batch `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` exited 0 with zero warnings.

### WR-01: `prepare` steps focus restoration with the real clock on a discarded `Tx::default()`, stranding `PendingRestore` wakes and dropping `Tracking` state

**Files modified:** `packages/desktop/features/workspace-registry/src/lib.rs`
**Commit:** — (uncommitted — no-git policy per AGENTS.md)
**Applied fix:** Split `poll` so the shared hydration/persist/load steps live in private `poll_host_steps(host, tx)`, while `poll` runs `poll_host_steps` and then `crate::focus::poll_focus_restore(host, now, tx)` on the caller's real frame `Tx` (non-short-circuiting `|=` preserved). `prepare(host: &mut dyn WorkspaceRegistryHost, now: f64)` keeps its signature and adapter real-clock contract (`s.clock()` passed via `prepare(s, now)`) but runs only `poll_host_steps` on `Tx::default()`, never calling `poll_focus_restore` on a throwaway `Tx`. Consequently `prepare` never advances `last_asked_at`/`asks` or cancels `PendingRestore` while dropping `wake_at_key`/`focus`/`cancel_wake`, never clobbers `Tracking` to `Idle` (no double slot bump), and leaves the real runtime's armed keyed wake untouched until `poll` steps the machine with real `tx.focused()`, `tx.input_waiting()`, and committed focus/wake effects. `poll_focus_restore` itself is unchanged (single `registry_mut()` only on `next != before`, Idle zero-allocation fast exit). `layout_state.rs` was not edited. This is a logic fix; runtime focus-restoration matrix verification is left to the phase verifier.
**Verification:** Ran in the main checkout (worktrees disabled). Tier 1 re-read `lib.rs` lines 370–460; `wc -l` = 541 lines (<= 760); `#![forbid(unsafe_code)]` retained; forbidden tokens absent (`focus_clock`, `focus_user_input`, `poll(host, 0.0`, `split(':')`, `split_once(':')`, `tab.title`, `#[allow(dead_code)]`, `use crate::*`) and `crate::focus::poll_focus_restore` plus exact `pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64)` signature present. `cargo check -p opencode-feature-workspace-registry --offline` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` both exited 0 with zero warnings, and `cargo check -p opencode-desktop --offline` / `cargo build -p opencode-desktop --offline` exited 0 confirming the unchanged adapter `prepare(s, now)` call contract compiles and links.

### WR-02: `row_index` bulk rebuild assigns recency `seq` in reverse-chronological `BTreeMap` key order, so `trim_row_index` evicts the newest sessions first

**Files modified:** `packages/desktop/features/workspace-registry/src/session_cache.rs`, `packages/desktop/features/workspace-registry/src/sessions.rs`
**Commit:** — (uncommitted — no-git policy per AGENTS.md)
**Applied fix:** Added `SessionStore::reindex_directories(&mut self, applied: &BTreeSet<String>, grouped: &HashMap<String, Rc<[RegistrySession]>>)` and replaced the uncapped `snapshot_index` (`BTreeMap` ascending-`id`) rebuild in `flush_loads` with `store.reindex_directories(&applied_keys, &grouped)`. The rebuild seeds exclusively from `grouped` — the already activity-sorted, capped (`SESSION_LIMIT` = 50) rendered rows stored in `entries` for `applied_keys` — so uncapped tail rows beyond the display limit never enter `row_index` or crowd out displayed rows. Sessions still rendered in the same directory keep their existing recency `seq` (preserving prior `touch_row_index` recency); newly indexed rows receive `seq` in ascending `activity` order (oldest first, tie-broken by `id` descending for `descending()` ids so newer ids come last) so newest/most-active rows get the largest `seq` and are evicted last by `trim_row_index`. `trim_row_index()` runs once after the batch instead of per-insert `index_session` trim churn. Tombstoned ids are excluded (`!self.tombstones.contains_key(&row.id)` in addition to pre-group `tombstone_ids` filtering), stale `dir` mappings are refreshed, non-`applied` directories' index entries are left intact, and WR-05 `applied_keys`/`expanded` reload pairing is preserved. Single-item `apply_created` and `Moved` incremental `index_session` semantics are unchanged. Removed the now-unused `BTreeMap` import in `sessions.rs`. This is a logic fix; runtime eviction-order and `session_event` trace verification is left to the phase verifier.
**Verification:** Ran in the main checkout (worktrees disabled). Tier 1 re-read `session_cache.rs` `reindex_directories` and `sessions.rs` `flush_loads` tail; `wc -l` = 433 (`session_cache.rs`) and 497 (`sessions.rs`), both <= 760. Required tokens `tombstone_ids` (3), `for key in &expanded` (2) present; forbidden tokens (`fetch_epoch`, `scope_generation`, `let _ = attempt`, `keys().next()`, `next_attempt`, `split(':')`, `split_once(':')`, `tab.title`, `#[allow(dead_code)]`, `use crate::*`) absent. `cargo check -p opencode-feature-workspace-registry --offline` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` exited 0 with zero warnings.

### WR-03: `expanded_changed` passes a singleton `protected` set, letting `request_row` evict other expanded rows' cached snapshots

**Files modified:** `packages/desktop/features/workspace-registry/src/sessions.rs`
**Commit:** — (uncommitted — no-git policy per AGENTS.md)
**Applied fix:** In `expanded_changed`, built `protected` from all currently expanded visible directory keys (`doc.visible()` mapped through `directory_key` and filtered by non-empty key and `doc.expanded(&dir_key)`, matching `flush_loads`'s `expanded` domain) using an immutable `host.registry()` read before `host.registry_mut()`, instead of `HashSet::from([key.to_owned()])`. `should_request` now calls `store.request_row(key, &protected)` with that full expanded set, so `request_row`'s internal `trim_directory_entries` never evicts other expanded rows' `Loaded` snapshots (and the toggled `key` is itself both in `protected` once expanded and `Requested` during load). Collapse handling and `cancel_request` (restoring non-empty `Requested` to `Loaded` without `dirty.insert`) are unchanged. This is a logic fix; runtime expand/collapse flicker verification is left to the phase verifier.
**Verification:** Ran in the main checkout (worktrees disabled). Tier 1 re-read `sessions.rs` lines 55–125; `wc -l` = 497 lines (<= 760); `tombstone_ids` and `for key in &expanded` still present and `fetch_epoch`/`scope_generation`/`let _ = attempt` absent; `cancel_request` body confirmed free of `dirty.insert`. `cargo check -p opencode-feature-workspace-registry --offline` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` exited 0 with zero warnings, and full final checks plus `cargo build -p opencode-desktop --offline` all exited 0.

---

_Verification summary (all run in the main checkout; `workflow.use_worktrees=false`):_
- `cargo check -p opencode-feature-workspace-registry --offline`: exit 0, zero warnings.
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`: exit 0, zero warnings.
- `cargo check -p opencode-desktop --offline`: exit 0 (15 pre-existing warnings in unrelated desktop modules; none in `workspace-registry` or any modified file).
- `cargo build -p opencode-desktop --offline`: exit 0 (only pre-existing unrelated lib warnings plus the macOS linker `__eh_frame` compact-unwind note).
- `git diff --cached --name-only`: empty (nothing staged); zero git mutations performed; edits left uncommitted per `AGENTS.md`.

_Fixed: 2026-12-30T16:53:57Z_
_Fixer: the agent (gsd-code-fixer)_
_Iteration: 1_
