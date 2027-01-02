---
phase: 11-expanded-api-ui
plan: "01"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, maintenance, orphan-expanded, dialog, model]
requires:
  - phase: 09-ui-05-show-more
    provides: "ScopeState/Phase/DialogState seams, exhaustive DialogState helper pattern and build/check discipline"
provides:
  - "model.rs raw_protected_keys (Definition A pre-registrable capture) plus pure WorkspaceRegistry::orphan_expanded_count / remove_orphan_expanded_keys sharing private is_orphan_key"
  - "ScopeState.raw_protected memory-only BTreeSet<String> rebuilt at install + both persistent hydrate_scope decode arms"
  - "maintenance.rs single-word module: maintenance_ready, orphan_expanded_count, maintenance_generation, clean_orphan_expanded (dedicated Phase::Ready single-write gate), open_maintenance_dialog, confirm_maintenance"
  - "DialogState::MaintainExpanded + all 7 exhaustive helper arms + State::maintenance_dialog_open + MAINTAIN_OVERLAY_ID"
  - "lib.rs pub mod maintenance, crate-root re-exports and model::raw_protected_keys re-export"
affects: [11-02, 11-03, 11-04, 11-05, 11-06]

actuals:
  tokens: 104509
  basis: touched
  tasks: 1
  commits: 0
plan_head_before: 1d67a967cb51bc663fc967067221d5e117628f5b
plan_head_after: 1d67a967cb51bc663fc967067221d5e117628f5b

tech-stack:
  added: []
  patterns:
    - "Definition A raw protection capture from pre-registrable WorkspaceEntry::from_json-valid records plus live entries keys union, one shared is_orphan_key predicate"
    - "Memory-only ScopeState.raw_protected field (never WorkspaceRegistry/PartialEq/to_json) rebuilt at every raw decode site"
    - "Dedicated Phase::Ready single-write maintenance gate that repairs nothing through apply_change/commit_candidate and never calls sync_scroll"
    - "DialogState::MaintainExpanded exhaustive helper arms without _ wildcards; cancel_dialog/close_dialog_without_focus cover lifecycle automatically"
    - "No commits/no staging (commits: 0), no tests, no cargo fmt/rustfmt per global AGENTS.md and plan prohibitions"

key-files:
  created:
    - packages/desktop/features/workspace-registry/src/maintenance.rs
  modified:
    - packages/desktop/features/workspace-registry/src/model.rs
    - packages/desktop/features/workspace-registry/src/state.rs
    - packages/desktop/features/workspace-registry/src/lib.rs

key-decisions:
  - "No git add/commit; all four files remain uncommitted in the working tree (commits: 0, HEAD 1d67a967)"
  - "ScopeState.raw_protected is memory-only (never WorkspaceRegistry/PartialEq/to_json) and rebuilt at install and both persistent hydrate_scope decode arms; non-persistent/phase_tag==2 paths keep/preserve the captured set"
  - "clean_orphan_expanded order: is_current -> read-only Phase::Ready + count 0 early return before registry_mut -> single registry_mut block rechecks Ready, clones raw_protected before document_mut, removes orphans, writes once only when removed > 0 && persists"
  - "maintenance_generation read-only public wrapper chosen over widening State::scope_generation (P9 recommendation)"
  - "requirements-completed kept [] because ORM-01..ORM-06 are shared across Phase 11 plans 11-01..11-06 and ready-ids reports them blocked until sibling plans finish"
  - "Adapted verification to macOS bash without pwsh; approved external temp baseline T/p11-verify/protected-baseline.json retained until Plan 11-06 cleanup"

patterns-established:
  - "Raw pre-registrable protection keys collected in model.rs without registrable/to_json/entry_for_key"
  - "Single-word maintenance.rs owning count/gate/dialog actions parallel to scroll.rs/waterline.rs module shape"
  - "Exhaustive DialogState helper arms extended for a new dialog without touching actions.rs or ordinary remove paths"
  - "Evidence recorded separately as [Build/check] and [Code audit] with no real-host/Story/UI upgrade"

requirements-completed: []

coverage:
  - id: D1
    description: "model.rs raw_protected_keys (pre-registrable Definition A capture) plus pure orphan_expanded_count/remove_orphan_expanded_keys sharing is_orphan_key"
    verification:
      - kind: other
        ref: "packages/desktop: cargo check -p opencode-feature-workspace-registry --offline; cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings"
        status: pass
    human_judgment: true
    rationale: "No automated tests under packages/desktop; Definition A byte-equivalence and orphan classification are verified by build/check plus static audit now, and by Story variant 11 / real host in later Phase 11 plans and Phase 12 acceptance."
  - id: D2
    description: "ScopeState.raw_protected memory-only field rebuilt at install and both persistent hydrate_scope decode arms"
    verification:
      - kind: other
        ref: "packages/desktop: cargo check -p opencode-feature-workspace-registry --offline; cargo check -p opencode-desktop --offline"
        status: pass
    human_judgment: true
    rationale: "Hydration path behavior across real persisted scopes is a runtime property; this plan proves compile and structural wiring only."
  - id: D3
    description: "maintenance.rs single-word module: maintenance_ready, orphan_expanded_count, maintenance_generation, clean_orphan_expanded dedicated Phase::Ready single-write gate, open_maintenance_dialog, confirm_maintenance"
    verification:
      - kind: other
        ref: "packages/desktop: cargo check -p opencode-feature-workspace-registry --offline; cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings; cargo check -p opencode-desktop --offline"
        status: pass
    human_judgment: true
    rationale: "Write-gate runtime invariants (single storage write, zero slot bump at 0 orphans, persists()==false memory-only) are checked structurally; real-host and UI confirmation flow are validated by later Phase 11 plans."
  - id: D4
    description: "DialogState::MaintainExpanded + 7 exhaustive helper arms + State::maintenance_dialog_open + MAINTAIN_OVERLAY_ID + lib.rs module/constant/re-exports"
    verification:
      - kind: other
        ref: "packages/desktop: cargo check -p opencode-feature-workspace-registry --offline; cargo clippy --no-deps --offline -- -D warnings; cargo check -p opencode-desktop --offline"
        status: pass
    human_judgment: true
    rationale: "Dialog lifecycle/focus behavior is exercised by later dialog/overlay wiring and human-attended UAT; this plan proves the exhaustive state seam compiles and existing consumers remain untouched."
---

# Phase 11 Plan 01: End-to-end orphan maintenance core path Summary

**Definition A raw pre-registrable protection capture, pure orphan `expanded` count/removal, dedicated `Phase::Ready` single-write maintenance gate and exhaustive `MaintainExpanded` dialog state**

## Performance

- **Duration:** ~10 min (single sequential execution)
- **Started:** 2027-01-02 (Phase 11 execution)
- **Completed:** 2027-01-02
- **Tasks:** 1/1 (tracer task)
- **Files modified:** 3 tracked + 1 new (`maintenance.rs`)
- **Commits:** 0 (per project AGENTS.md)
- **HEAD:** `1d67a967cb51bc663fc967067221d5e117628f5b`

## Accomplishments

- Added `model.rs` `raw_protected_keys(value, platform)` collecting `WorkspaceEntry::from_json`-valid raw entry keys BEFORE `registrable` filtering, and `WorkspaceRegistry::orphan_expanded_count` / `remove_orphan_expanded_keys` sharing private `is_orphan_key` (`key.is_empty() || !protected.contains(key)`); removal touches only `expanded`, keeping `entries`, `scroll_top`, `entry_for_key` and `remove` unchanged.
- Added memory-only `ScopeState.raw_protected: BTreeSet<String>` (initialized empty in `ScopeState::new`) and rebuilt it in `lib.rs` `install` plus both persistent `hydrate_scope` decode arms (`0 | 1` Ready and `boot && phase_tag == 0` Booted), reading `host.host_platform()` before `host.registry_mut()`; the non-persistent path stays empty and the `phase_tag == 2` promotion preserves the boot-captured set.
- Created the single-word `maintenance.rs` module with private `protected_keys(raw, doc, platform)` (raw union live `entries()` non-empty normalized keys), `maintenance_ready`, `orphan_expanded_count`, `maintenance_generation`, `clean_orphan_expanded` (is_current → read-only Ready/count-0 early return before any `registry_mut()` → single `registry_mut()` block rechecking `Phase::Ready`, cloning `raw_protected` before `document_mut()`, removing orphans and building a single write only when `removed > 0 && persists` → one `storage_write_json` outside the borrow), `open_maintenance_dialog` and `confirm_maintenance`.
- Extended `DialogState` with `MaintainExpanded { scope, generation, return_focus }` (no stored count) across all 7 exhaustive helpers (`scope`, `generation`, `return_focus`, `overlay_id`, `is_open`, `rename_edit`, `rename_edit_mut`) with no `_` wildcards, added `State::maintenance_dialog_open`, and wired `lib.rs` `pub mod maintenance;`, `MAINTAIN_OVERLAY_ID = "dialog.workspace_registry.maintain_expanded"`, crate-root maintenance re-exports and `raw_protected_keys` in `pub use model::{...}`.

## Task Results

1. **Task 1 (tracer): End-to-end orphan maintenance core path** — Step 0 wrote `T/p11-verify/protected-baseline.json` (18 protected files, Node SHA-256); implemented `maintenance.rs` + `model.rs`/`state.rs`/`lib.rs` edits; feature check, feature clippy `-D warnings` and desktop check all exit 0; plan automated verify block printed `VERIFY_ALL_PASSED`.

## [Build/check]

Run from `packages/desktop`:

- `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ...` exit 0
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ...` exit 0 (one redundant-closure finding fixed before final pass)
- `cargo check -p opencode-desktop --offline` → `Finished dev profile ...` exit 0 (15 pre-existing unrelated warnings; none in `workspace-registry` touched files)
- Plan automated verify block (`bash -c` from repo root, static `rg` checks + line caps + 3 cargo commands) → `VERIFY_ALL_PASSED`
- Protected baseline check (Node SHA-256 over 18 protected files incl. `actions.rs`, `host.rs`, `path.rs`, `add_open.rs`, `probe.rs`, stories mod/order, `Cargo.toml`, `Cargo.lock`) → 0 changed

## [Code audit]

- **Raw line counts (targets ≤760 / hard cap ≤800):** `maintenance.rs` 182, `model.rs` 443, `state.rs` 548, `lib.rs` 613 — all within target; `actions.rs` untouched (738).
- **Definition A protection audit:** `raw_protected_keys` iterates `value.get("entries").and_then(Value::as_array).into_iter().flatten().filter_map(WorkspaceEntry::from_json).map(|e| directory_key(&e.directory, platform)).filter(|k| !k.is_empty()).collect()` with no `registrable`, no `to_json`, no `entry_for_key`; `protected_keys` clones `raw_protected` and extends with live `doc.entries()` normalized non-empty keys; one shared `is_orphan_key` = `key.is_empty() || !protected.contains(key)` used by both count and removal; 0 orphans yields count 0 and `remove_orphan_expanded_keys` returns 0 with no mutation; only `expanded` is mutated (`before - after`).
- **`clean_orphan_expanded` order audit:** (1) `is_current(host, scope, generation)` else 0; (2) read-only `host.registry()` block requires `Phase::Ready(doc)` else 0 and computes protected/count, returning 0 BEFORE any `registry_mut()`; `platform`/`persists` read before the mutable borrow; (3) one `host.registry_mut()` block rechecks `Phase::Ready`, clones `ss.raw_protected` before `document_mut()`, calls `remove_orphan_expanded_keys(&protected)`, builds `write = Some((storage_key(scope), doc.to_json()))` only when `removed > 0 && persists`; never calls `apply_change`/`commit_candidate`/`sync_scroll`; (4) one `host.storage_write_json(STORAGE_NAMESPACE, &key, &value)` outside the borrow; `persists() == false` updates memory only; `state.scopes` is never iterated. `open_maintenance_dialog` gates on `is_current` + `maintenance_ready` + `orphan_expanded_count > 0`, then sets `DialogState::MaintainExpanded` and calls `on_overlay_opened(MAINTAIN_OVERLAY_ID, None)`; `confirm_maintenance` clones dialog, closes without focus, runs the single cleanup, and returns focus to the first visible workspace header → `registry-add-folder-empty` → `return_focus` (only when not already focused).
- **Exhaustive `DialogState` audit:** all 7 helpers (`scope`, `generation`, `return_focus`, `overlay_id`, `is_open`, `rename_edit`, `rename_edit_mut`) include `MaintainExpanded` arms with zero `_` wildcards; `overlay_id` maps to `MAINTAIN_OVERLAY_ID`; `maintenance_dialog_open` compares `overlay_id()` to `MAINTAIN_OVERLAY_ID`; `actions.rs`, `cancel_dialog`, `close_dialog_without_focus`, `close_stale_dialog`, `clear_disabled_state` untouched and still cover the new variant via helpers.
- **`lib.rs` decode rebuild audit:** `install` reads platform once, decodes `from_json_for`, builds `ScopeState::new(Phase::Ready(doc))`, assigns `raw_protected = raw_protected_keys(value, platform)` before `registry_mut().scopes.insert`; `hydrate_scope` Ready (`0 | 1`) and Booted (`boot && phase_tag == 0`) arms compute `platform` + `raw_protected` from the same `raw` Value before `registry_mut()` and assign alongside `phase = Phase::Ready(doc)` / `Phase::Booted(doc)`; non-persistent path leaves the default empty set; `phase_tag == 2` promotion untouched.
- **Forbidden surfaces:** zero `#[test]`/`#[cfg(test)]`/`use crate::*`/`#[allow(dead_code)]`/`std::time::Instant`/`SystemTime`/`unwrap(`/`expect(`/`panic!`/`assert!` in `maintenance.rs`/`model.rs`/`state.rs`/`lib.rs`; `maintenance.rs` contains no `apply_change`/`commit_candidate`/`sync_scroll`; `#![forbid(unsafe_code)]` retained; no dependencies/Cargo edits; no new `struct App` fields; no tests added.
- **Platform adaptation:** macOS checkout has no `pwsh`; Step 0 baseline computed with Node `crypto` and verification run via bash/`rg`/cargo with `packages/desktop` as cwd. `pwsh` was not run and is not claimed.

## Repo diff confirmation

- Tracked modifications added by this plan: `model.rs`, `state.rs`, `lib.rs` (plus pre-existing uncommitted Phase 10 working-tree changes preserved untouched).
- New untracked file: `packages/desktop/features/workspace-registry/src/maintenance.rs` (sole `maintenance*` module; no `maintenance_*` siblings).
- `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` unchanged; zero `git add`/`git commit`; `commits: 0`.
- External temp `T/p11-verify/protected-baseline.json` retained until Plan 11-06 cleanup.

## Deviations from Plan

- **Clippy compliance (Rule 1 - quality):** `raw_protected_keys` used `.filter_map(|raw| WorkspaceEntry::from_json(raw))`; `cargo clippy -D warnings` flagged `clippy::redundant_closure`. Changed to `.filter_map(WorkspaceEntry::from_json)`. No behavior change.
- **Shared requirements not marked complete:** `requirements.ready-ids` reported ORM-01..ORM-06 `blocked` (shared across plans 11-01..11-06), so no `requirements.mark-complete` was run and `requirements-completed: []`.
- **`commits: 0`:** Per plan output and global AGENTS.md, no task or metadata commits were made.

## Issues Encountered

- None blocking. The plan's edge-probe flagged assumptions (16 ORM-01..ORM-06 items) were left untouched as flagged assumptions, none upgraded to plain truths. No checkpoint reached.

## Next Phase Readiness

- Ready for Plan 11-02 (remaining `04-IN-01` cleanup: `with_scroll_top`, `version()` getter/field/decode local, `project::is_visible_row`, `view.rs` meaningless binding; `entry_for_key` and `to_json` `"version"` kept).
- `maintenance.rs` public API, `raw_protected` capture and `DialogState::MaintainExpanded` seams are in place for the UI/footer/dialog overlay/Story plans (11-03..11-05).

---

*Phase: 11-expanded-api-ui*
*Completed: 2027-01-02*

## Self-Check: PASSED

- `packages/desktop/features/workspace-registry/src/maintenance.rs` exists (182 raw lines); `model.rs` 443, `state.rs` 548, `lib.rs` 613; sole `maintenance*` module.
- `uat.classify-coverage` returned `missing_block: false`, `errors: []`, total 4 deliverables.
- Feature `cargo check`, feature `cargo clippy --no-deps --offline -- -D warnings`, and `cargo check -p opencode-desktop --offline` exit 0; plan automated verify block `VERIFY_ALL_PASSED`.
- Protected baseline 0 changed; `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; `commits: 0`; no git add/commit performed.
- STATE.md and ROADMAP.md updated via `gsd_run query` state/roadmap verbs.
