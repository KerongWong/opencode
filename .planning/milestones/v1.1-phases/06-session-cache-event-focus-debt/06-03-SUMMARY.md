---
phase: 06-session-cache-event-focus-debt
plan: 03
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, event-bridge, mute-mask, WR-02, IN-02, DBT-02, tech-debt]
requires:
  - phase: 04-session-projection-status-relative-time
    provides: session_rows status projection, WorkspaceRegistryHost adapter bridge and Workspaces/Registry Story
  - phase: 06-session-cache-event-focus-debt
    provides: 06-01 session cache/event baseline and 06-02 focus/clock baseline
provides:
  - shared RegistryStatusCandidates::project pure mute-mask helper masking only failed/unread
  - WR-02 adapter event bridge with mode-off early returns, form.created sessionID fallback, empty/global guard and Activity root_of routing
  - truthful Story muted projection labels/note, candidate-document label rename and variant-6 session_event dirty trace
affects: [Phase 6 06-04 verification, later UI-05/REG-10 incremental status work, 04-REVIEW-DISPOSITION DBT-02/IN-02 closure]
actuals:
  tokens: 3019
  tasks: 2
  commits: 0
tech-stack:
  added: []
  patterns:
    - "RegistryStatusCandidates::project is the single pure mute-mask projection shared by adapter session_rows and Story muted observations"
    - "Adapter on_session_event resolves form.created ids from data.form.sessionID only as an empty-sid fallback and drops empty/global sentinels before matching"
    - "Only Activity events resolve child session ids through App::root_of at the adapter boundary; Deleted stays id-only and row_index remains root-only"
    - "Story variant 6 observes feature session_event Created/Activity results on the in-memory fixture via a reset-cleared thread_local trace"
key-files:
  created: []
  modified:
    - packages/desktop/features/workspace-registry/src/status.rs
    - packages/desktop/apps/desktop/src/workspace/registry.rs
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
key-decisions:
  - "Implemented RegistryStatusCandidates::project as a const fn applying !muted only to failed and unread while passing approval/input/working through"
  - "Kept official event handling files untouched and added mode-off early returns plus form.created fallback/shutdown filtering only in the adapter bridge"
  - "Mapped only Activity through a standalone let root_sid = s.root_of(sid).to_owned() to avoid borrow conflicts and avoid mapping Deleted to root"
  - "Replaced Story muted all-false candidates with real project calls and replaced the misleading Persisted value label with Candidate document (in-memory, persists() == false)"
patterns-established:
  - "Adapter and Story status observations share one pure mute-mask helper instead of duplicating masking equations"
  - "Deterministic Story evidence for event routing is shown as observation output in variant 6 without adding variants, keys or assertions"
requirements-completed: [DBT-02]
coverage:
  - id: D1
    description: "WR-02 adapter event bridge fixes form.created sid fallback, empty/global guard, Activity root_of mapping, mode-off early returns and shared project status projection"
    requirement: DBT-02
    verification:
      - kind: other
        ref: "Task 1 source gates PASS; code audit of on_session_event/on_reconnected/session_rows; cargo check -p opencode-feature-workspace-registry --offline and cargo check -p opencode-desktop --offline exit 0"
        status: pass
    human_judgment: true
    rationale: "Runtime real-host event routing and Story execution are reserved for 06-04/final acceptance; 06-03 records build-check plus code audit only."
  - id: D2
    description: "IN-02 shared mute-mask helper used by both adapter and Story muted scenarios with truthful labels and note"
    requirement: DBT-02
    verification:
      - kind: other
        ref: "Task 2 source gates PASS (three RegistryStatusCandidates::project calls, no Persisted value label); code audit of status.rs project and Story status_time_observations; line counts within budget"
        status: pass
    human_judgment: true
    rationale: "Story observation run and final phase verification are deferred to 06-04; 06-03 verifies source and compile only."
  - id: D3
    description: "Variant-6 deterministic Session event dirty trace readout from feature session_event Created/Activity calls plus honest fixture/code-audit note"
    requirement: DBT-02
    verification:
      - kind: other
        ref: "Task 2 source gates confirm ACTIVITY_DIRTY_TRACE, SessionEvent::Activity, Session event dirty trace and activity root (dirty owning root row):; Story run intentionally not executed in 06-03"
        status: pass
    human_judgment: true
    rationale: "No Story/headless runtime observation was run in this plan; actual trace values must be observed in 06-04 before claiming runtime proof."
# Metrics
duration: not instrumented (start timestamp not recorded)
completed: 2026-12-30
status: complete
---

# Phase [6] Plan [03]: [WR-02 adapter event bridge and IN-02 shared mute-mask projection] Summary

**Fixed adapter session-event routing for form.created/child activity and shared one truthful mute-mask projector between adapter status_rows and the Workspaces/Registry Story.**

## Performance

- **Duration:** not instrumented (start timestamp not recorded before first edit)
- **Started:** not recorded
- **Completed:** 2026-12-30
- **Tasks:** 2 completed
- **Files modified:** 3 (0 created, 3 modified)

## Evidence Classes (kept separate)

### Build-check
- `cargo check -p opencode-feature-workspace-registry --offline` (working directory `packages/desktop`): exit 0, `Finished dev profile`, zero warnings.
- `cargo check -p opencode-desktop --offline` (working directory `packages/desktop`): exit 0, `Finished dev profile`. Output contained only pre-existing warnings in unrelated crates/files (`session-view`, `opencode-plugin-runtime`, `timeline-extras`, desktop plugin_host/composer/shell/sidebar/speech modules); no warning named `status.rs`, `workspace/registry.rs`, or `stories/shell/workspace_registry.rs`.
- Not run here (deferred to `06-04-PLAN.md`): full build, clippy, guardrails, `web.ps1 -Check`, headless Story run, and real-host observation.

### Code audit
- Task 1 source gate script: `TASK1 VERIFY PASS`
  - `status.rs` has `pub const fn project`, `failed && !muted`, `unread && !muted` and passes approval/input/working through unchanged.
  - Adapter `workspace/registry.rs` uses `RegistryStatusCandidates::project` in `session_rows`; forbidden tokens `let failed = !muted` / `let unread = !muted` are absent (including comments).
  - Adapter literals present: `["form"]["sessionID"]`, `sid == "global"`, `is_shutdown_interrupt`, `root_of(sid).to_owned()`, `if !registry_mode(s)`.
  - Bridge logic: `on_session_event` returns `false` before sid handling when `!registry_mode(s)`; effective sid uses `data["form"]["sessionID"]` only when top-level sid is empty and `ty == "form.created"`; empty and `"global"` effective sid return `false`; existing match arms keep `Deleted` id-only; activity arm keeps shutdown filter and maps only through `let root_sid = s.root_of(sid).to_owned();`.
  - `on_reconnected` returns early when `!registry_mode(s)`.
  - `session_rows` passes raw failed (`info.outcome_str() == Some("failed")`), approval `permission.is_some()`, input `form.is_some()`, derived working and raw unread (`info.unread() || manual_unread`) with `muted` into `RegistryStatusCandidates::project`; DTO fields unchanged and no child session rows were added/inserted into `row_index` by event-handling code in this plan.
- Task 2 source gate script: `TASK2 VERIFY PASS`
  - Story file has `Candidate document (in-memory, persists() == false)` and no remaining `Persisted value` literal.
  - Muted scenarios call `RegistryStatusCandidates::project` three times, including exact `RegistryStatusCandidates::project(true, false, false, false, true, true)`; labels begin `muted projection:` and the bottom note names the shared pure helper and the adapter preference-lookup boundary.
  - Variant-6 trace markers present: `ACTIVITY_DIRTY_TRACE`, `SessionEvent::Activity`, `Session event dirty trace`, `activity root (dirty owning root row):`; `ACTIVITY_DIRTY_TRACE` is cleared to `None` in `reset` and populated for variant 6 after `install` with four feature `session_event` calls.
  - Existing `VARIANTS` entries (including `("Empty", 0)` and `("Status & time", 6)`), `KEYS`, and variant indexes 0..6 remain unchanged; no new variant or key was added.
- Raw physical line counts (observed):
  - `packages/desktop/features/workspace-registry/src/status.rs`: 115
  - `packages/desktop/apps/desktop/src/workspace/registry.rs`: 566
  - `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`: 685
  - All within Story <=720 and other files <=760 target / <=800 hard cap.
- Forbidden-pattern scan across the three touched files: zero matches for `#[test]`, `#[cfg(test`, `use crate::*;`, `allow(dead_code)`.
- No forbidden files edited (`react.rs`, `incoming.rs`, `shell/tabs/actions.rs`, `session/events/mod.rs`, `stories/order.rs`, `stories/shell/mod.rs`, Cargo manifests, pinned Rune/Core/Protocol/Server/TUI left untouched); no new dependencies.
- Static code-audit expectation for the variant-6 trace (not executed runtime evidence): feature `session_event` root `Created` is indexed/visible -> true; child `Created` with `parent_id` -> false; root `Activity` finds the indexed root row -> dirty -> true; child `Activity` is unindexed -> false. Actual rendered Story output remains to be observed in `06-04-PLAN.md`.

### Model/Story
- Not run in 06-03. No Story/Model runtime output, headless `--tree` observation, or real-host claim is made here; the new trace/readout and truthful labels are source-added and compile-checked only. Headless Story evidence and variant-6 trace observation remain owned by `06-04-PLAN.md`.

### Git
- No `git add`, `git commit`, `git switch`, `git checkout`, `git reset`, `git stash`, branch, or worktree operations performed (executor override).
- `git diff --cached --name-only` remains empty.
- Only the three plan files were modified by this execution; pre-existing dirty planning files (`PROJECT.md`, `ROADMAP.md`, `STATE.md`, `state.json`, `TODOS.md`, `.planning/research/**`, `.planning/phases/**`, `.planning/quick/**`) and earlier Wave 1/2 changes (`sessions.rs`, `session_cache.rs`, `state.rs`, `row_view.rs`, `focus.rs`, `lib.rs`) were left untouched.

## Accomplishments
- Added `RegistryStatusCandidates::project(failed, approval, input, working, unread, muted)` as a pure `const` helper in `status.rs`; `!muted` masks only `failed` and `unread`, while approval/input/working pass through.
- Updated adapter `on_session_event`: mode-off early return, `form.created` fallback to `data["form"]["sessionID"]` only when top-level sid is empty, empty and `"global"` sid rejection, retained `is_shutdown_interrupt` filter, and Activity-only `s.root_of(sid).to_owned()` routing to the owning root; `Deleted` remains unmapped.
- Added mode-off early return to `on_reconnected` and switched `session_rows` to one `RegistryStatusCandidates::project(...)` call with raw failed/unread and decoded `muted`.
- Updated Story `status_time_observations` muted scenarios to call `RegistryStatusCandidates::project` with raw failed/unread candidates and truthful labels/note; replaced `"Persisted value"` with `"Candidate document (in-memory, persists() == false)"`.
- Added variant-6 deterministic `ACTIVITY_DIRTY_TRACE` readout driven by feature `session_event` Created/Activity calls on the in-memory fixture, reset-cleared and rendered as `Session event dirty trace` with an honest fixture/code-audit note.

## Task Commits

No commits were created (executor override explicitly forbids `git add`/`git commit`):

1. **Task 1: Fix WR-02 adapter event bridge and add shared IN-02 mute-mask projection** — `—` (not committed by instruction)
2. **Task 2: Make Story muted scenarios exercise the shared helper and rename the candidate-document label** — `—` (not committed by instruction)

**Plan metadata:** `—` (not committed by instruction)

_All changes remain uncommitted in the working tree for orchestrator verification._

## Files Created/Modified
- `packages/desktop/features/workspace-registry/src/status.rs` — added `RegistryStatusCandidates::project` pure const mute-mask helper; `new`/`resolve` unchanged (115 lines)
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — mode-off guards in `on_session_event`/`on_reconnected`, `form.created` sid fallback, empty/global ignore, Activity `root_of(sid).to_owned()` routing, and `session_rows` using `RegistryStatusCandidates::project` (566 lines)
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` — muted projection scenarios/note, candidate-document label, `ACTIVITY_DIRTY_TRACE` reset/recording, variant-6 `Session event dirty trace` readout (685 lines)

## Decisions Made
- Kept the mute-mask rule in one pure `const fn` on `RegistryStatusCandidates` so adapter and Story cannot diverge, leaving official preference lookup outside the feature helper.
- Avoided applying `root_of` to `Deleted` or indexing child rows; only Activity events are mapped to root at the adapter and the feature keeps root-only `row_index` semantics.
- Used a standalone `let root_sid = s.root_of(sid).to_owned()` before calling the feature to avoid borrowing `s` across the mutable host call.
- Kept the Story trace as observation text only (no assertions, variants, or key bindings), cleared in `reset` to avoid cross-run state leaks.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
- None. Both `cargo check` runs succeeded on first attempt; the desktop check emitted only pre-existing unrelated warnings.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- `RegistryStatusCandidates::project` is ready for adapter/Story use and later UI-05/REG-10 status work.
- Adapter event bridge now has the planned WR-02 behavior; runtime Story trace values and real-host event routing remain to be observed in `06-04-PLAN.md`.
- Full build/clippy/guardrails/web-check and headless Story evidence were not run in 06-03 and remain owned by `06-04-PLAN.md`.

## Self-Check: PASSED

- [x] `status.rs` (115 lines) defines `RegistryStatusCandidates::project` with only failed/unread masked; `new`/`resolve` unchanged
- [x] `workspace/registry.rs` (566 lines) has mode-off early returns, form.created fallback, empty/global guard, shutdown filter, Activity `root_of(sid).to_owned()`, and project-based `session_rows`; no forbidden local masked variables
- [x] `stories/shell/workspace_registry.rs` (685 lines) has three project-backed muted scenarios, truthful labels/note, candidate-document label, reset-cleared `ACTIVITY_DIRTY_TRACE`, and variant-6 `Session event dirty trace` readout; variants 0..6 and keys intact
- [x] Task 1 and Task 2 source-gate scripts passed with observed `TASK1 VERIFY PASS` / `TASK2 VERIFY PASS`
- [x] `cargo check -p opencode-feature-workspace-registry --offline` exit 0 with zero warnings; `cargo check -p opencode-desktop --offline` exit 0 with only pre-existing unrelated warnings
- [x] Zero test attributes/files/mocks, zero `use crate::*;`, no `#[allow(dead_code)]`, no dependency/Cargo edits, no forbidden files touched
- [x] No git staging/commits/branch/worktree operations; `git diff --cached --name-only` empty; unrelated dirty planning files and prior wave changes untouched
- [x] Story/Model runtime execution and real-host verification not claimed (deferred to 06-04); SUMMARY frontmatter records `commits: 0` and `requirements-completed: [DBT-02]`
