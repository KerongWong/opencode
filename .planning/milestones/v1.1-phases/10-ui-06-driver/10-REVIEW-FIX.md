---
phase: 10-ui-06-driver
fixed_at: 2027-01-01T17:42:43Z
review_path: /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/10-ui-06-driver/10-REVIEW.md
iteration: 3
findings_in_scope: 2
fixed: 2
skipped: 0
status: all_fixed
---

# Phase 10: Code Review Fix Report

**Fixed at:** 2027-01-01T17:42:43Z
**Source review:** /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/10-ui-06-driver/10-REVIEW.md
**Iteration:** 3

**Summary:**
- Findings in scope: 2
- Fixed: 2
- Skipped: 0

## Fixed Issues

### WR-08: `SessionStore::moved` overrides outlive the attempt and become stale on later moves, dropping a live recent session

**Files modified:** `packages/desktop/features/workspace-registry/src/session_cache.rs`, `packages/desktop/features/workspace-registry/src/sessions.rs`, `packages/desktop/features/workspace-registry/src/add_open.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** `SessionEvent::Moved` now refreshes `SessionStore::moved` only while an add attempt is active (and removes any stale entry otherwise). `moved` is cleared when an add attempt terminates in `add_open::step`, `fail_add_open_attempt`, `dispose`, and when a new attempt registers in `apply_picked_directory`; `apply_deleted`/`apply_created`/`clear` already remove/clear entries.

### WR-09: Fetched-hit deletion/move of any fetched session aborts the entire add attempt, not only the selected recent session

**Files modified:** `packages/desktop/features/workspace-registry/src/sessions.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** Added `fetched_hit_status` returning both fetched-set membership and whether the id is the selected `recent_session_id`. On `Deleted`/`Moved`, only a recent-id hit fails the attempt via `OpenFailed`; a non-recent fetched id is removed from `fetched_session_ids` while the attempt continues so the selected recent session can still open.

## Verification

- Ran from `packages/desktop` (main checkout): `cargo check -p opencode-feature-workspace-registry --offline`, `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`, and `cargo check -p opencode-desktop --offline` — all passed.
- Did not run `cargo test` (forbidden by `packages/desktop/AGENTS.md`).

---

_Fixed: 2027-01-01T17:42:43Z_
_Fixer: gsd-code-fixer workflow (executed in primary session)_
_Iteration: 3_
