---
phase: 10-ui-06-driver
fixed_at: 2027-01-01T17:26:59Z
review_path: /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/10-ui-06-driver/10-REVIEW.md
iteration: 1
findings_in_scope: 4
fixed: 4
skipped: 0
status: all_fixed
---

# Phase 10: Code Review Fix Report

**Fixed at:** 2027-01-01T17:26:59Z
**Source review:** /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/10-ui-06-driver/10-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 4
- Fixed: 4
- Skipped: 0

## Fixed Issues

### WR-01: `ProbeControl::CancelQueued` discards completed add-open fetch completions

**Files modified:** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** Removed `clear_session_done(&sh)` from the `ProbeControl::CancelQueued` branch so completed `RawSessionFetch` completions stay available for `add_open::poll`; stale completions are already discarded by the attempt/scope/generation/dir_key match. `Disabled` and `close_window` still clear `done_sessions`.

### WR-02: `OpenRecent` liveness accepts a deleted or moved session from the stale fetch snapshot

**Files modified:** `packages/desktop/features/workspace-registry/src/add_open.rs`, `packages/desktop/features/workspace-registry/src/sessions.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** `target_live` now rejects ids present in `SessionStore::tombstones` and ids whose `dir_for_session` resolves to a different directory key. `SessionEvent::Deleted` records a tombstone for fetched-only ids using the active `Awaiting`/`Opening` dir key and clears `add_open_fetched` when the id matches its fetched set; `SessionEvent::Moved` clears `add_open_fetched` when the moved id matches the active fetched set.

### WR-03: `open_draft_in` adapter checks `replaces_composer` after official state mutation

**Files modified:** `packages/desktop/apps/desktop/src/workspace/registry.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** Captured `let replaced = crate::location_missing::replaces_composer(self);` before invoking official `ProjectsHost::open_draft_in`, and returns `matches!(&*self.route, Draft(_)) && !replaced` afterward.

### WR-04: `StaleLocation` reset drops the pending probe wake cancel

**Files modified:** `packages/desktop/features/workspace-registry/src/availability.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** Set `sa.pending_wake_cancel = true` in the `StaleLocation` reset alongside clearing `armed_wake_due`, matching the other invalidate paths.

## Verification

- Ran from `packages/desktop` (main checkout): `cargo check -p opencode-feature-workspace-registry --offline`, `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`, and `cargo check -p opencode-desktop --offline` — all passed.
- Did not run `cargo test` (forbidden by `packages/desktop/AGENTS.md`).

---

_Fixed: 2027-01-01T17:26:59Z_
_Fixer: gsd-code-fixer workflow (executed in primary session)_
_Iteration: 1_
