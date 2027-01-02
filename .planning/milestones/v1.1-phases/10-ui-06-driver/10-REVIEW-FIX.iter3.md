---
phase: 10-ui-06-driver
fixed_at: 2027-01-01T17:36:47Z
review_path: /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/10-ui-06-driver/10-REVIEW.md
iteration: 2
findings_in_scope: 3
fixed: 3
skipped: 0
status: all_fixed
---

# Phase 10: Code Review Fix Report

**Fixed at:** 2027-01-01T17:36:47Z
**Source review:** /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/10-ui-06-driver/10-REVIEW.md
**Iteration:** 2

**Summary:**
- Findings in scope: 3
- Fixed: 3
- Skipped: 0

## Fixed Issues

### WR-05: `StaleLocation` pending cancel flag cancels the replacement probe wake armed in the same poll

**Files modified:** `packages/desktop/features/workspace-registry/src/availability.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** Removed the frame-delayed `armed_wake_due = None` / `pending_wake_cancel = true` writes from the `StaleLocation` reset so the existing `desired_wake` comparison at the end of `availability::poll` emits the correct same-frame `WakeAt` or `CancelWake` for the replacement round.

### WR-06: `CancelQueued` drops queued add-open session jobs without producing a completion

**Files modified:** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** `CancelQueued` now drops only `QueuedJob::Probe` entries and retains `QueuedJob::Session` entries stamped with the new epoch. Both the native worker loop and wasm lane loop push each dropped stale `SessionJob`'s `RawSessionFetch` fallback completion instead of discarding it silently.

### WR-07: Deletion or move arriving before the Driver-A fetch completion is untracked and can be reintroduced by the stale snapshot

**Files modified:** `packages/desktop/features/workspace-registry/src/session_cache.rs`, `packages/desktop/features/workspace-registry/src/sessions.rs`, `packages/desktop/features/workspace-registry/src/add_open.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** Added bounded `SessionStore::moved` directory overrides (cleared on create/delete/reconnect/clear). `Deleted` records tombstones using the active add attempt directory even when the id is uncached and not yet in the fetched set; `Moved` records the new directory key while an add attempt is active. `apply_fetch_completions` filters out tombstoned rows and rows moved or indexed to a different directory before choosing `recent_session_id`, and `target_live` also rejects moved directories. Fetched-hit deletions/moves now feed `OpenFailed` (with the pending wake cancel flag) so the attempt fails promptly instead of stalling to the deadline.

## Verification

- Ran from `packages/desktop` (main checkout): `cargo check -p opencode-feature-workspace-registry --offline`, `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`, and `cargo check -p opencode-desktop --offline` — all passed.
- Did not run `cargo test` (forbidden by `packages/desktop/AGENTS.md`).

---

_Fixed: 2027-01-01T17:36:47Z_
_Fixer: gsd-code-fixer workflow (executed in primary session)_
_Iteration: 2_
