---
phase: 07-scrollstate-after-stream-dialogstate-apply-change
reviewed: 2026-12-30T19:29:42Z
depth: standard
files_reviewed: 8
files_reviewed_list:
  - packages/desktop/features/workspace-registry/src/scroll.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/view.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs
findings:
  critical: 0
  warning: 0
  info: 0
  total: 0
  necessity: 0
status: clean
---

# Phase 7: Code Review Report

**Reviewed:** 2026-12-30T19:29:42Z
**Depth:** standard
**Files Reviewed:** 8
**Status:** clean

## Summary

Reviewed the exact 8 Phase 7 Rust files on disk (uncommitted working tree on top of `0fc62d358648b25ae782c53d92b6c606017acd64`) at `standard` depth against `07-CONTEXT.md`, `07-UI-SPEC.md`, `07-01`..`07-04` plans, project `AGENTS.md` / `packages/desktop/AGENTS.md` rules, and pinned Rune (`591bc516`) runtime sources. All reviewed files meet quality standards. No issues found.

Key checks performed (read-only; zero `.rs` or other planning files modified, zero git mutations, staging left empty):

- **Pure `scroll_step` machine (`scroll.rs`):** cross-checked every event branch (`Reset`, `Disabled`, `SetSaved`, `Rendered`, user `Direct`/`Momentum` `Observed`, non-user `Observed` across `WaitingRender`/`Restoring`/`Landed`/`Idle`, `Tick`, `UserInput`) against the `07-UI-SPEC.md` transition table. `Persist` is emitted only inside the `is_user_source` branch using exact `offset != state.saved` with no `RESTORE_EPS`; `deadline` is fixed once on entering `Restoring`; `retries` is shared and hard-capped at `MAX_RESTORE_RETRIES = 32` across both max-growth and `Tick` retries; `now` comes only from the event payload with zero `Tx`/`host`/`storage`/wall-clock access. Re-ran independent 1:1 numeric simulations of all six `v11.rs` trace scripts (`b1`..`b6`) and confirmed they reproduce the exact expected observation summaries (including `99999` stored byte-identity simulation and `wake_armed=false` on completion/cancel).
- **Edge runner `drain` and wake lifecycle:** verified `pending_scroll_wake_cancel` is flushed on real `tx` on every `after_stream` path (mode-off early return, missing-doc early return, and `scroll::drain` entry) and never flushed on throwaway `prepare` `Tx`. Both `"workspace_registry.poll"` and `"workspace_registry.after_stream"` fall back to skip flags `0` (`tick-cadence` skip table and `FAST_EXIT_KNOWN_UNFLAGGED`) so `after_stream` runs on every non-quit tick alongside `poll` and flushes deferred cancels. Verified Rune `set_keyed_wake` last-call-per-key-per-turn semantics make `cancel_wake` followed by `wake_at_key` deterministic. Confirmed `drain` self-healing `Tick` only fires when `now >= due - 1e-6` (where `Tick` never returns `[]`, always re-arming or cancelling so a fired keyed wake is never silently dropped while `Restoring`), coalesces to `<= 1` `ScrollTo`/`WakeAt`/`cancel_wake`/`Persist` per frame, gates `ScrollTo` on `still_restoring`, and never holds a `RefCell` borrow across `tx` or `host` calls.
- **Persistence gates and `99999` byte-identity:** `persist_user_offset` skips `!persists()` (updating machine `saved` only, zero slot bump) and `Phase::Waiting` (pre-`registry_mut()` check, zero Toast/`registry_mut()`), writes `Ready` storage outside the `registry_mut()` borrow only on `set_scroll_top` change, and routes `Booted`/`BootedDirty` without early storage writes; `sync_spelling` and candidate `apply_change` do not clobber stored `99999` on no-op changes.
- **`after_stream` and `lib.rs` wiring:** `after_stream` order is non-short-circuiting `flush_loads` → `sync_spelling` → `scroll::drain` via `|=` after mode-off and read-only `has_doc` early returns (both flushing `pending_scroll_wake_cancel`); `drain` appears only once in `lib.rs`; `poll` keeps `poll_host_steps` then `focus::poll_focus_restore` on real `tx`; `prepare` keeps `Tx::default()` + `poll_host_steps` (`focus.rs` untouched). Preserved intentional Phase 6 focus separation. Mode-off/scope-switch/mode-on-`Reset`/`set_scroll_top` all route `CancelWake` through `pending_scroll_wake_cancel` rather than calling `tx` directly.
- **`DialogState` helpers and focus parity (`state.rs`, `actions.rs`, `lib.rs`):** all 7 `pub(crate)` helpers use explicit `Self::Closed`/`Self::Rename`/`Self::Remove` arms without `_`; all five close consumers contain no `DialogState::Rename`/`Remove` patterns. Compared `cancel_dialog`, `close_dialog_without_focus`, `submit_rename`, and `confirm_remove` against `git show 0fc62d3586:.../actions.rs` — scope/generation `is_current` gating, `overlay_id` selection, `clear_dialog_state`, `on_overlay_closed`, and `tx.return_focus(target, tx.focus_visible())` conditions are behaviorally identical to pre-refactor.
- **Candidate `apply_change`/`register_in` and `commit_candidate`:** pre-fold `machine_saved` before `change`/`register` on cloned candidate; `!changed` early-returns with zero `registry_mut()`/`to_json`/`storage_write_json`; single shared `commit_candidate` preserves `Phase`/`persists()` matrix (`Booted` stays `Booted` when `!persists()`, `BootedDirty` deferred write, `Ready` serialized once before move and written once after slot borrow drops). `apply_change`, `add_folder_in`, `is_current` are `pub(crate)`; `register_in` stays private. `set_scroll_top` keeps signature without `tx` and syncs `SetSaved` with `pending_scroll_wake_cancel` on `CancelWake`.
- **Render purity, Story append-only lock, and repo guardrails:** `view.rs` `sidebar` pushes `Rendered`/`Observed { offset, max, source }` into `scroll_inbox` via `try_borrow_mut` with no `registry_mut()`, `borrow_mut()`, or `Cell` mutation during render. Main Story diff vs `0fc62d3586` is pure insertion of exactly 8 lines (`0` removed/modified lines, `VARIANTS[0..=6]` and existing `KEYS` byte-identical); `v11::advance` has the exact first-line `variant != 7` guard and `v11::reset` touches only `v11` `thread_local!` cells (`panel` is mounted only under main `view`'s `variant == 7` guard, matching `07-03-PLAN.md`). Adapter registers `after_stream` at `DERIVE_TIMELINE` with `.after_all(&["tick.stream", "jobs.poll"])` and no reverse `INGEST_*` edges.
- **Protected files, line budgets, and necessity:** read-only `shasum -a 256 -c --quiet` against `p7-baseline/protected-sha256.txt` passed (`ALL_PROTECTED_SHA_OK`) — no protected Phase 6/existing files (including `focus.rs`, `dialog.rs`, `sessions.rs`, `session_cache.rs`, `model.rs`, `row_view.rs`) differ from baseline, and `git diff --cached` is empty. Raw line counts: `scroll.rs` 434/760, `state.rs` 467/760, `lib.rs` 531/760, `view.rs` 552/760, `actions.rs` 726/760 (34 lines headroom — keep any future fixes minimal and inline), adapter `registry.rs` 573/760, main Story 693/720 (27 lines headroom), `v11.rs` 421/520. `necessity-review.md` was read (`depth: standard`): `necessity: 0` because defensive `Phase::Waiting`/mode-off guards and explicit `DialogState`/transition-table arms are contract-pinned by `07-UI-SPEC.md` and `p04_code_audit.cjs` (and `Phase::Waiting` pre-checks are trust-boundary/hydration-gate checks), not unneeded guards. Human-attended visual/RTL/theme/reduced-motion items intentionally remain `pending (manual/human-attended)` for Phase 12 and are not code-review findings.

---

_Reviewed: 2026-12-30T19:29:42Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
