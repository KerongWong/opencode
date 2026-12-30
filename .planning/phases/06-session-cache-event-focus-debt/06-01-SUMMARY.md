---
phase: 06-session-cache-event-focus-debt
plan: 01
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, session-cache, lru-eviction, tombstone, tech-debt, WR-03, WR-05, WR-06, IN-01, DBT-03, DBT-04]
requires:
  - phase: 04-session-projection-status-relative-time
    provides: SessionStore/RowLoad/ReloadState, session event bridge and flush_loads baseline
provides:
  - feature-owned session_cache.rs with RowLoad/ReloadState/SessionStore and bounded recency metadata
  - sessions.rs re-export plus expanded-domain reload seam, collapsed Requested cancellation and convergent flush_loads
  - epoch/seq-ordered tombstone, row_index and directory LRU eviction with protected expanded/Requested rows
  - synchronous-host contract comment and removal of dead attempt/epoch/generation locals and duplicate tombstone re-filter
affects: [Phase 6 plans 02-04, Phase 8 REG-10 open_keys seam, Phase 11/12 helper cleanup, final review disposition bookkeeping]
actuals:
  tokens: 8054
  tasks: 2
  commits: 0
tech-stack:
  added: []
  patterns:
    - "session_cache.rs holds RowLoad/ReloadState/SessionStore and recency eviction metadata; sessions.rs re-exports via pub(crate) use to keep module paths stable"
    - "flush_loads pairs visible_set retention with an expanded load/dirty/cancel seam (Phase 8 switches to open/row_open)"
    - "tombstones evict by oldest epoch; row_index and directory entries evict by recency seq in hysteresis batches with deterministic id/key tie-break"
    - "cancelled non-empty Requested rows restore Loaded without re-entering dirty"
key-files:
  created:
    - packages/desktop/features/workspace-registry/src/session_cache.rs
  modified:
    - packages/desktop/features/workspace-registry/src/sessions.rs
    - packages/desktop/features/workspace-registry/src/state.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
key-decisions:
  - "Kept crate-internal visibility and re-exported SessionStore/RowLoad/ReloadState from sessions.rs so state.rs and existing callers keep their paths"
  - "Used expanded visible rows as the Phase 6 load/dirty/cancel domain and left an explicit comment marking the Phase 8 open/row_open switch"
  - "Treated protected expanded rows plus in-flight Requested entries as non-evictable directory entries; evicted oldest dir_lru entries back to max(224, protected count)"
  - "Released allocation for emptied BTree maps/sets inside shrink_caches_after_bulk_change because BTreeMap/BTreeSet expose no shrink_to on the pinned toolchain"
patterns-established:
  - "Bounded BTree cache eviction uses monotonic recency seq with hysteresis (row_index 64, directory 32) and deterministic tie-break"
  - "Synchronous host snapshot contract is documented at flush_loads; async restore checklist names scope/generation/server/epoch re-checks and attempt tokens"
  - "verify gates use source-level marker assertions plus raw physical line-count budget (target <=760, hard cap 800)"
requirements-completed: [DBT-03, DBT-04]
coverage:
  - id: D1
    description: "Session cache extracted to session_cache.rs with RowLoad/ReloadState/SessionStore re-exported from sessions.rs"
    requirement: DBT-03
    verification:
      - kind: other
        ref: "Task 1 + Task 2 source gates (marker/line-count checks) PASS; cargo check -p opencode-feature-workspace-registry --offline exit 0"
        status: pass
    human_judgment: true
    rationale: "Runtime/Story and real-host proof is reserved for 06-04/final acceptance; 06-01 evidence is build-check plus code audit only."
  - id: D2
    description: "WR-03 ordered eviction: tombstones by oldest epoch, row_index and directory entries by recency seq with hysteresis and expanded/Requested protection"
    requirement: DBT-03
    verification:
      - kind: other
        ref: "Code audit session_cache.rs:218-390; source gates confirm dir_for_session/trim_tombstones present and no lexical keys().next() or next_attempt"
        status: pass
    human_judgment: true
    rationale: "Deterministic cap-boundary Model/Story evidence and real-host reconnect checks are outside 06-01 scope (06-04/final acceptance)."
  - id: D3
    description: "WR-05/WR-06 flush_loads seam: expanded-only reload requests, reload-frame cancellation, paired retention domains, convergent state, sync guard cleanup, and cancel_request without dirty re-insert"
    requirement: DBT-04
    verification:
      - kind: other
        ref: "Code audit sessions.rs:269-497 and session_cache.rs:190-198; source gates confirm for key in &expanded, tombstone_ids, scope_generation/fetch_epoch/let _ = attempt absent, cancel_request no dirty.insert; cargo check exit 0"
        status: pass
    human_judgment: true
    rationale: "Behavioral reconnect/real-host verification and final phase gates run later; 06-01 provides compile-check plus source audit only."
# Metrics
duration: not instrumented (start timestamp not recorded)
completed: 2026-12-30
status: complete
---

# Phase [6] Plan [01]: [Session cache extraction, ordered eviction and flush_loads seam] Summary

**Extracted SessionStore/RowLoad/ReloadState into session_cache.rs, replaced lexical cache eviction with epoch/seq LRU eviction, and rewrote flush_loads around paired visible/expanded domains with sync-only guard cleanup.**

## Performance

- **Duration:** not instrumented (plan start timestamp not recorded before first edit)
- **Started:** not recorded
- **Completed:** 2026-12-30T17:26:31Z
- **Tasks:** 2 completed
- **Files modified:** 4 (1 created, 3 modified)

## Evidence Classes (kept separate)

### Build-check
- Command: `cargo check -p opencode-feature-workspace-registry --offline` (working directory `packages/desktop`)
- Result: exit 0, `Finished dev profile`, zero warnings (first run surfaced one unused-import warning, fixed and re-run)
- Note: full build/clippy/guardrails/web-check is intentionally deferred to `06-04-PLAN.md` per plan and executor override.

### Code audit
- Task 1 source gate script: `TASK1 VERIFY PASS` (intermediate counts: session_cache.rs 287 lines, sessions.rs 514 lines)
- Task 2 source gate script: `TASK2 VERIFY PASS`
  - Absent forbidden tokens: `next_attempt`, `keys().next()`, `let _ = attempt`, `fetch_epoch`, `scope_generation`, `for key in &visible`
  - Required markers present: `for key in &expanded`, `tombstone_ids`, `dir_for_session` (cache + state.rs), `trim_tombstones`, `pub(crate) struct SessionStore`, `pub(crate) use crate::session_cache::`, `pub(crate) mod session_cache;`
  - `cancel_request` regex match succeeded and contained no `dirty.insert`
  - No test attrs or `use crate::*` in session_cache.rs
- Final combined re-run after comment-only seam clarification: `TASK1+TASK2 VERIFY PASS (final)`
- Raw physical line counts (final):
  - `features/workspace-registry/src/session_cache.rs`: 395
  - `features/workspace-registry/src/sessions.rs`: 497
  - `features/workspace-registry/src/state.rs`: 715
  - `features/workspace-registry/src/lib.rs`: 536
  - All <= 760 target / 800 hard cap.
- Forbidden-pattern scan (`allow(dead_code)`, `use crate::*;`) across feature `src/*.rs`: zero matches.
- Key source references:
  - `session_cache.rs`: `RowLoad` :23, `ReloadState` :45, `IndexEntry` :53, `SessionStore` :58, `dir_for_session` :148, `touch_row_index` :152, `cancel_request` :190, `directory_trim_needed` :218, `trim_directory_entries` :224, `trim_tombstones` :264, `trim_row_index` :285, `shrink_caches_after_bulk_change` :378
  - `sessions.rs`: re-export :12, `expanded_changed` :57, `session_event` :113 (`dir_for_session` :158/:188/:216, `touch_row_index` :203), `session_reconnected` :249, `flush_loads` :276 (`for key in &expanded` :368/:385, `tombstone_ids` :427, `group_for_directories` :453)
  - `state.rs`: `session_dir_key` :651 uses `.dir_for_session(id)` :656
  - `lib.rs`: `pub(crate) mod session_cache;` :23

### Model/Story
- Not run in 06-01. No Model/Story or real-host claims are made here; deterministic cap-boundary Story evidence and full phase verification belong to later Phase 6 plans / `06-04-PLAN.md`.

### Git
- No `git add`, `git commit`, branch, reset, stash, or worktree operations performed (executor override).
- `git diff --cached --name-only` remains empty.
- Only the four plan files were touched by this execution; pre-existing dirty planning files (`PROJECT.md`, `ROADMAP.md`, `STATE.md`, `state.json`, `TODOS.md`, `.planning/research/**`, `.planning/phases/**`, `.planning/quick/**`) were left untouched.

## Accomplishments
- Created `session_cache.rs` (395 lines) as the crate-private home for `RowLoad`, `ReloadState`, `SessionStore`, `IndexEntry`, LRU/epoch eviction helpers, and `shrink_caches_after_bulk_change`; `sessions.rs` re-exports `SessionStore`/`RowLoad`/`ReloadState` so `state.rs` and existing callers keep compiling unchanged.
- Replaced lexical cache eviction with ordered eviction: tombstones drop oldest epoch at the 256 cap; `row_index` trims oldest `seq` in batches down to 4032 (4096 cap, 64 hysteresis) with deterministic id tie-break; directory entries evict oldest `dir_lru` non-protected entries in batches to `max(224, protected_present)` while protecting `expanded` and `Requested` rows.
- Rewrote `flush_loads` with paired `visible_set` retention and `expanded` load/dirty/cancel domains (Phase 8 seam comment for `open`/`row_open`), expanded-only reload requests, shared collapsed `Requested` cancellation on reload frames, `row_index` rebuild only from applied expanded keys, and convergent no-op second call without preparation `registry_mut`.
- Restored cancelled non-empty `Requested` rows to `Loaded` without re-entering `dirty`; re-open refresh now flows through loaded-stamp comparison or later real dirty events.
- Removed dead async-era guards/locals (`scope_generation`, `fetch_epoch`, post-fetch enabled/scope/server/generation/epoch/attempt re-checks), duplicate per-row tombstone re-filter, and `RowLoad::Requested` attempt field plus its counter/binding; updated the synchronous-host contract comment; kept `epoch`, pre-group `tombstone_ids` filtering, `fetch_stamp`, and `apply_created` tombstone clearing.
- Updated `State::session_dir_key` to read through `SessionStore::dir_for_session` and added crate-private module declaration in `lib.rs`.

## Task Commits

No commits were created (executor override explicitly forbids `git add`/`git commit`):

1. **Task 1: Extract SessionStore/RowLoad/ReloadState into session_cache.rs and wire re-export** — `—` (not committed by instruction)
2. **Task 2: Apply WR-03 recency/epoch eviction, WR-05 reload scope seam, WR-06 guard cleanup and IN-01 attempt removal** — `—` (not committed by instruction)

**Plan metadata:** `—` (not committed by instruction)

_All changes remain uncommitted in the working tree for orchestrator verification._

## Files Created/Modified
- `packages/desktop/features/workspace-registry/src/session_cache.rs` — new crate-private session projection cache: `RowLoad`, `ReloadState`, `IndexEntry`, `SessionStore`, epoch/seq LRU eviction, directory protection, `dir_for_session`/`touch_row_index`/`touch_directory`, `cancel_request` without dirty re-insert, `shrink_caches_after_bulk_change`
- `packages/desktop/features/workspace-registry/src/sessions.rs` — re-export of cache types; `expanded_changed` protected request; `session_event` recency touches/index reads; `session_reconnected` comment; rewritten `flush_loads` with expanded seam, convergence, sync contract comment, no dead guards or attempt fields
- `packages/desktop/features/workspace-registry/src/state.rs` — `State::session_dir_key` uses `SessionStore::dir_for_session`
- `packages/desktop/features/workspace-registry/src/lib.rs` — added `pub(crate) mod session_cache;`

## Decisions Made
- Kept `session_cache.rs` crate-private and preserved `sessions.rs` re-export path to minimize churn for `state.rs`/callers, per plan and 06-CONTEXT module-boundary decision.
- Chose `expanded` visible rows as the Phase 6 load/dirty/cancel domain (with comment marking Phase 8 switch to `open`/`row_open`) while retaining cached snapshots by `visible_set`.
- Protected both `protected` expanded keys and in-flight `Requested` entries during directory trim; used batch hysteresis `DIRECTORY_LRU_HYSTERESIS = 32` and `INDEX_LRU_HYSTERESIS = 64` with deterministic sorted tie-breaks.
- Removed attempt tracking entirely rather than keeping dead fields, per IN-01/P-15 clippy-dead-code guidance; no `#[allow(dead_code)]` added.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `shrink_to` unavailable on `BTreeMap`/`BTreeSet` with pinned toolchain**
- **Found during:** Task 2 (`session_cache.rs`)
- **Issue:** Plan wording asked for `shrink_to` hysteresis in `shrink_caches_after_bulk_change`, but the pinned Rust 1.99.1 toolchain reports `E0599: no method named shrink_to` for both `BTreeMap` and `BTreeSet` (verified with a throwaway `rustc` probe).
- **Fix:** Implemented `shrink_caches_after_bulk_change` as a bulk-release pass that replaces emptied `BTreeMap`/`BTreeSet` collections with fresh empty instances after clear/retain/trim; non-empty working sets remain bounded by the explicit hysteresis caps (256/4096). Documented the BTree limitation in code.
- **Files modified:** `packages/desktop/features/workspace-registry/src/session_cache.rs`
- **Verification:** `cargo check -p opencode-feature-workspace-registry --offline` exit 0; no new dependencies; line budget 395/760.
- **Committed in:** not committed (executor override)

**2. [Rule 1 - Bug] Unused `std::rc::Rc` import after removing duplicate tombstone filter**
- **Found during:** Task 2 compile check
- **Issue:** `cargo check` warned `unused import: std::rc::Rc` in `sessions.rs` after removing the per-row tombstone re-filter that cloned `Rc`.
- **Fix:** Removed the unused import.
- **Files modified:** `packages/desktop/features/workspace-registry/src/sessions.rs`
- **Verification:** Re-ran `cargo check -p opencode-feature-workspace-registry --offline`; zero warnings, exit 0.
- **Committed in:** not committed (executor override)

---

**Total deviations:** 2 auto-fixed (1 blocking, 1 bug)
**Impact on plan:** Minor implementation adaptation only; no scope expansion, no dependency changes, and all plan acceptance criteria/source gates pass.

## Issues Encountered
- No blocking issues. The only toolchain constraint was the missing `shrink_to` on BTree collections (handled as deviation 1 above).

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- `session_cache.rs` is ready for later Phase 6 plans to build on the `IndexEntry`/recency eviction and `SessionStore` API.
- `flush_loads` exposes the Phase 6 `expanded` load-domain seam for Phase 8's `open`/`row_open` switch; sync-host contract comment documents exactly which guards to restore if `session_rows` becomes asynchronous.
- Full build/clippy/guardrails/web-check and final phase verification were not run here and remain owned by `06-04-PLAN.md`.

## Self-Check: PASSED

- [x] `session_cache.rs` exists (395 lines) and defines `RowLoad`, `ReloadState`, `SessionStore`, `IndexEntry` with planned eviction/accessor methods
- [x] `sessions.rs` (497 lines) re-exports cache types, uses expanded seam, retains `tombstone_ids`/`epoch` filtering, and removes forbidden dead tokens
- [x] `state.rs` (715 lines) and `lib.rs` (536 lines) updated as specified; both <=760 lines
- [x] Task 1 and Task 2 automated source-gate scripts pass (observed outputs recorded above)
- [x] `cargo check -p opencode-feature-workspace-registry --offline` exits 0 with zero warnings from `packages/desktop`
- [x] Zero test attributes/files/mocks added; zero `use crate::*`; no `#[allow(dead_code)]`; no dependency/Cargo edits
- [x] No git staging/commits/branch/worktree operations performed; `git diff --cached --name-only` empty; unrelated dirty planning files untouched
- [x] Model/Story and real-host verification not claimed (explicitly deferred)
