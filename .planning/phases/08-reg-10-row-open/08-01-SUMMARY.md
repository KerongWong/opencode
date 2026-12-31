---
phase: 08-reg-10-row-open
plan: "01"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, availability, pure-state-machine, AVL-01, AVL-03, AVL-05, AVL-06]
requires:
  - phase: 07-scrollstate-after-stream-dialogstate-apply-change (Plan 07-04, Wave 4)
    provides: Phase 7 after_stream slot, protected pure-machine/dialog seams and uncommitted working-tree discipline
p8_story_base_binary_sha256: 79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e
provides:
  - Pure availability machine module `availability.rs` with `availability_step` (exactly 3 `AvailabilityEffect` variants, zero I/O/host/Tx/storage/clock reads), `AvailabilityState`, `RowAvailability`, `ProbeTag`, `ProbeFailKind`, `ProbeAnswer`, `AvailabilityEvent` (6 variants incl. unit `SessionChanged`) and bridge DTOs `ProbeControl`/`ProbeBatch`/`ProbeItem`/`ProbeCompletion`
  - Crate-root `pub use availability::{...}` exporting 15 public symbols with private `mod availability;`
  - `WorkspaceRegistryHost` 3 default-body object-safe methods `server_unavailable_for_draft`, `run_probe_work`, `drain_probe_completions`
  - `ScopeState.availability: RefCell<ScopeAvailability>` and read-only `State::is_unavailable`, `State::row_open`, `State::open_keys` seams
  - External-temp pre-Phase-8 baselines `p8-story-base/` (8 trees + v7-after-v + 21-entry protected manifest + meta.json with Windows binary SHA-256) and Wave 1 audit scripts `p8-verify/`
affects:
  - "08-02 adapter probe pool and runtime driver"
  - "08-04/08-05 row_open consumers"
  - "08-06 Story variant 8 pure trace"
actuals:
  tokens: 88000
  basis: touched
  tasks: 3
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - No-git sequential execution: zero git mutations/commits, `commits: 0` top-level and `actuals`, no `plan_head_before`/`plan_head_after`, all edits left uncommitted
    - Pure machine module in private `mod availability;` with crate-root `pub use` (15 symbols) so clippy `-D warnings` has zero `dead_code`/`private_interfaces` without any `#[allow]`
    - Fieldless `Copy` error/answer types (`ProbeFailKind`/`ProbeAnswer`) plus non-`Debug`/non-`Clone` owned bridge DTOs (`ProbeBatch`/`ProbeItem`/`ProbeCompletion`) moved by value
    - Deterministic `BTreeMap`/`BTreeSet`/`VecDeque` machine structures with `wrapping_add(1).max(1)` attempt minting and `MAX_CONCURRENT_PROBES = 4` cap
    - External-temp Node/PowerShell audit scripts (`p8-verify/`) verifying untracked file hygiene, protected SHA-256, unallowed-file SHA snapshot, pure machine structure and Story non-side equality
key-files:
  created:
    - packages/desktop/features/workspace-registry/src/availability.rs
  modified:
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/features/workspace-registry/src/host.rs
    - packages/desktop/features/workspace-registry/src/state.rs
key-decisions:
  - Derived `Debug` on private `Flight` (RESEARCH-derived `AvailabilityState` derives `Debug` and contains `BTreeMap<String, Flight>`) instead of dropping the `AvailabilityState: Debug` derive
  - Replaced manual `impl Default for ScopeAvailability` with `#[derive(Default)]` and used `!scopes.contains_key(scope)` in `seed_availability_for_fixture` to satisfy feature clippy `-D warnings` (`derivable_impls`, `unnecessary_get_then_check`) without any `#[allow]`
  - Kept `ScopeAvailability` Wave 1 minimal (`machine` field + `row_forces_closed` only; `#[derive(Default)]`), leaving `ScopeCycle`, `poll`, `pending_probe_wake_cancel`, `rendered_sessions_for`, `PROBE_WAKE_KEY`, `clear_rows` and `sync_identity` to Wave 2/4 with their callers
  - Story non-side smoke filters side chrome by actual `playground-side` path segment (paths are `rune-frame/playground/playground-side...`, not `playground/playground-side...`); both variants 0 and 4 non-side arrays match baseline byte-for-byte
  - Did not run `requirements.mark-complete`; `requirements-completed: []` because AVL-* IDs close centrally in Plan 08-07 after final-binary Gate G re-run
patterns-established:
  - "Wave 1-only pure machine seam: every `pub(crate)` item is called in the same wave (`ScopeAvailability::row_forces_closed` by `State::is_unavailable`, `seed_row` by `seed_availability_for_fixture`), zero `#[allow(dead_code)]`"
  - "Separated SUMMARY evidence headings `[Build/check]`, `[Code audit]`, `[Model/Story — persists()==false]` with explicit no-upgrade boundary and no real-host/human-attended claims"
  - "Pre-Phase-8 baseline capture from clean HEAD before edits; `p8-story-base/` left intact for Waves 2–7 and never re-captured"
requirements-completed: []
coverage:
  - id: D1
    description: Full Windows static/build `[Build/check]` gates on Wave 1 tree from packages/desktop — feature cargo check, feature clippy -D warnings, desktop cargo check and offline build, guardrails.ps1 14/14, web.ps1 -Check, verbatim PITFALLS 1.1 manual untracked check, p01 audits, protected 21/21 SHA, line caps and zero-forbidden-diff checks
    requirement: null
    verification:
      - kind: other
        ref: 'Verbatim Task 3 <automated> subshell from 08-01-PLAN.md:261 run from repo root exited 0: feature clippy 0 warnings, guardrails 14/14 passed, web.ps1 -Check clock-clean marker, manual-untracked-check: OK, p01-untracked-extra: OK, p01-pure-audit: OK, p01-hygiene: OK, p01-story-smoke: OK, protected-sha256: OK (21/21), desktop-warn-check: OK (24 pre-existing warning header lines, zero Wave 1 warnings), git diff --cached empty, HEAD cf72f7af77832c575d4f1827f26dc918909bfe75'
        status: pass
    human_judgment: false
  - id: D2
    description: '[Code audit] p01_pure_audit.cjs and p01_hygiene.cjs structural verification of the pure availability machine, 15 crate-root exports, private mod availability, host bridge methods, State predicates, unallowed-file SHA-256 snapshot identity (306 files), line caps and git state'
    requirement: null
    verification:
      - kind: other
        ref: 'node T/p8-verify/p01_pure_audit.cjs printed p01-pure-audit: OK (exit 0) and node T/p8-verify/p01_hygiene.cjs printed p01-hygiene: OK (306 manifest files, 4 line caps, git clean-staged/head intact) (exit 0) executed from packages/desktop and inside verbatim Task 1/2/3 <automated> gates'
        status: pass
    human_judgment: false
  - id: D3
    description: '[Model/Story — persists()==false] pre-Phase-8 baseline capture on clean HEAD (8 headless Story trees v0..v7 + v7-after-v + 21-entry protected manifest + meta.json with Windows binary SHA-256 79f49b9f...) and Wave 1 Story non-side smoke for variants Empty and Sorting, fold and scroll matching baselines'
    requirement: null
    verification:
      - kind: other
        ref: 'node T/p8-verify/p01_story_smoke.cjs printed p01-story-smoke: OK (exit 0): Empty non-side 846=846 sha256 295ff8181ee43402655d5aa4be4007ab50d425e06071464c74d3adb6ac8571cb, Sorting, fold and scroll non-side 846=846 sha256 c6ad786168076e3c5311706a432dc46d8f1c9ef2e03e2dffc5ec2bdd7bef647f; no playground-variant-8 or playground-trigger-p in Wave 1 side chrome'
        status: pass
    human_judgment: true
    rationale: Story trees run on the in-memory fixture with persists() == false; they prove only that in-memory fixture Story rendering of variants 0 and 4 is unchanged, not real-host storage, live SST/HTTP probe behavior, or human visual acceptance.
duration: 20 min
completed: 2026-12-31
status: complete
---

# Phase 08 Plan 01: Batch 8A Wave 1 pure availability machine, host bridge DTOs and row_open seam Summary

**Created the pure directory-availability state machine `availability.rs` with 15 crate-root exports, 3 default-body `WorkspaceRegistryHost` bridge methods, `ScopeState.availability` and `State::is_unavailable`/`row_open`/`open_keys`, captured pre-Phase-8 Windows baselines and passed every Wave 1 Windows static gate with zero git mutations and HEAD unchanged.**

## Performance

- **Duration:** 20 min
- **Started:** 2026-12-31T02:47Z (approximate; baseline capture `p8-story-base/meta.json` captured at `2026-12-31T02:57:25Z`)
- **Completed:** 2026-12-31 (UTC non-git tracking close-out same session)
- **Tasks:** 3/3
- **Files modified:** 4 repository source files (`availability.rs` created; `lib.rs`, `host.rs`, `state.rs` modified) + this SUMMARY. Zero commits. External-temp baselines retained in `T/p8-story-base/` and audit scripts in `T/p8-verify/` (`T = C:/Users/theso/AppData/Local/Temp/opencode`).

## Accomplishments

- D1 `[Build/check]`: Passed the verbatim Task 1 (`08-01-PLAN.md:167`), Task 2 (`:218`) and Task 3 (`:261`) Windows PowerShell 7 `<automated>` gates (all exit 0): feature `cargo check`/`cargo clippy -- -D warnings` (0 diagnostics), desktop `cargo check`/`cargo build --offline`, `pwsh scripts/guardrails.ps1` `14/14 passed`, `pwsh scripts/web.ps1 -Check` exit 0 with web-clock marker, verbatim `manual-untracked.ps1`, `check_protected_sha.cjs` `21/21 OK`, line caps and forbidden-path/staged diffs empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- D2 `[Code audit]`: `p01-pure-audit: OK` and `p01-hygiene: OK` prove the exact pure machine types/derives/step, 6-variant `AvailabilityEvent` (unit `SessionChanged`), 3-variant `AvailabilityEffect`, non-`Debug`/non-`Clone` bridge DTOs, private `mod availability;` with 15 `pub use` exports, the 3 host methods, `is_unavailable`/`row_open`/`open_keys` formulas, and 306-file unallowed-SHA identity (zero Wave 1 edits outside the 4 allowed files).
- D3 `[Model/Story — persists()==false]`: Captured pre-Phase-8 baselines on the clean tree before any source edit (`p8_story_base_binary_sha256: 79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`; 8 trees `v0.json`..`v7.json`, `v7-after-v.json`, `protected-sha256.txt` 21 entries, `meta.json`), and `p01-story-smoke: OK` confirms variants `Empty` and `Sorting, fold and scroll` non-side elements are byte-identical to baselines while Wave 1 side chrome has no `playground-variant-8`/`playground-trigger-p`.

## Task Commits

No commits were created because root `AGENTS.md` and the orchestrator override forbid `git add`/`git commit` and every git mutation; all edits (including the new untracked `availability.rs`) are left uncommitted, `git diff --cached --name-only` was empty after every task/gate and HEAD stayed `cf72f7af77832c575d4f1827f26dc918909bfe75`.

1. **Task 1: Create pure availability machine module and crate-root exports** — `—` (not committed by instruction)
2. **Task 2: Add object-safe host bridge methods and row_open/open_keys State seams with hygiene audit** — `—` (not committed by instruction)
3. **Task 3: Run full Windows static gates and Wave 1 Story non-side smoke check** — `—` (not committed by instruction)

## Files Created/Modified

- **Created:**
  - `packages/desktop/features/workspace-registry/src/availability.rs` (385 raw lines, untracked; cap 520) — pure machine `availability_step`/`promote`/`sync_wake_effect`, types (`KnownAvailability`, `ProbeFailKind`, `ProbeAnswer`, `RowAvailability`, `ProbeTag`, private `Flight`, `AvailabilityState`, `AvailabilityEvent`, `AvailabilityEffect`), bridge DTOs (`ProbeControl`, `ProbeBatch`, `ProbeItem`, `ProbeCompletion`), minimal `ScopeAvailability`, `visible_closed_flags`, `seed_availability_for_fixture`.
- **Modified:**
  - `packages/desktop/features/workspace-registry/src/lib.rs` (537 raw lines, cap 585) — `mod availability;` + `pub use availability::{...}` 15-symbol export block only.
  - `packages/desktop/features/workspace-registry/src/host.rs` (153 raw lines, cap 185) — `use crate::availability::{ProbeBatch, ProbeCompletion};` and 3 default-body trait methods after `registry_enabled`.
  - `packages/desktop/features/workspace-registry/src/state.rs` (494 raw lines, cap 540) — `ScopeAvailability` import, `ScopeState.availability: RefCell<ScopeAvailability>` field + `ScopeState::new` init, `State::is_unavailable`, `State::row_open`, `State::open_keys`, `HashSet` in std collections import.
- **Plan summary:** `.planning/phases/08-reg-10-row-open/08-01-SUMMARY.md` (this file; uncommitted).
- **External-temp only (not repository files, retained for Waves 2–7):** `T/p8-story-base/` (`v0.json`..`v7.json`, `v7-after-v.json`, `protected-sha256.txt` 21 lines, `meta.json`) and `T/p8-verify/` (`check_protected_sha.cjs`, `manual_untracked.ps1`, `p01_snapshot.cjs`, `p01_pure_audit.cjs`, `p01_hygiene.cjs`, `p01_untracked_extra.cjs`, `p01_desktop_warn_check.cjs`, `p01_story_smoke.cjs`, `v.json`, `w1-unallowed-sha.json`, `w1-meta.json`). `w1-story` scratch was removed by the Task 3 gate and is re-created/cleaned by each `p01_story_smoke.cjs` run.
- **Tracking files updated after `status: complete` and `## Self-Check: PASSED` via official non-git `gsd-tools.cjs query` verbs only** (never `gsd_run query commit`): `.planning/ROADMAP.md` (`roadmap.update-plan-progress`) and `.planning/STATE.md` (`state.advance-plan`, `state.update-progress`, `state.record-metric`, `state.add-decision`, `state.record-session`). `.planning/PROJECT.md` and `.planning/REQUIREMENTS.md` never modified (read-only `requirements.ready-ids` only; `requirements.mark-complete` intentionally NOT run in Plans 01–06).

## Decisions Made

- `Flight` derives `Debug` in addition to the RESEARCH `Clone, PartialEq` because `AvailabilityState` derives `Debug` and stores `BTreeMap<String, Flight>` (compile fix; private struct, no sensitive fields).
- `ScopeAvailability` uses `#[derive(Default)]` (equivalent to the planned manual `Default`) and `seed_availability_for_fixture` guards with `!host.registry().scopes.contains_key(scope)` instead of `.get(scope).is_none()` to satisfy clippy `-D warnings` with zero `#[allow]`.
- Wave 1 `ScopeAvailability` is minimal (`machine` + `row_forces_closed`, derive `Default`); Wave 2 items (`ScopeCycle`, `poll`, `pending_probe_wake_cancel`, `PROBE_WAKE_KEY`, `clear_rows`, `sync_identity`, `request_reconnect_round`, `request_added_row`, `invalidate_scope_availability`, `on_scope_leave`, `on_mode_disabled_cleanup`) and Wave 4 `rendered_sessions_for` are intentionally absent.
- Story non-side predicate filters actual side paths (`rune-frame/playground/playground-side...`); the plan's literal `startsWith('playground/playground-side')` did not match the real `rune-frame/...` path prefix. Both variants non-side arrays equal baselines byte-for-byte (846 elements each).
- `requirements-completed: []`: AVL-01/AVL-03/AVL-05/AVL-06/AVL-* close centrally in Plan 08-07 after final-binary Gate G re-run via `requirements.ready-ids`/`requirements.mark-complete`; `REQUIREMENTS.md` was not hand-edited.

## Deviations from Plan

1. **[Rule 1 - Bug] `Flight` missing `Debug` derive (compile error)** — `AvailabilityState` derives `Debug` and contains `BTreeMap<String, Flight>`; exact RESEARCH `Flight` dtype `#[derive(Clone, PartialEq)]` failed `cargo check`. Fixed by `#[derive(Clone, Debug, PartialEq)]` on private `Flight` in `availability.rs`.
2. **[Rule 1 - Bug / clippy] `impl Default for ScopeAvailability` and `.get(scope).is_none()`** — `clippy -D warnings` flagged `derivable_impls` and `unnecessary_get_then_check`. Replaced with `#[derive(Default)]` and `!host.registry().scopes.contains_key(scope)` (no `#[allow]`).
3. **[Rule 1 - Plan typo reconciliation] Story non-side path predicate** — `p01_story_smoke.cjs` filters side chrome by `/playground-side` path segment (actual paths include `rune-frame/playground/playground-side`); plan's literal `startsWith('playground/playground-side')` would have selected zero side elements. Non-side equality and side-chrome checks still enforced.
4. **Tooling path** — On this Windows host `gsd_run` is `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs`; baseline/verify scripts live under `C:/Users/theso/AppData/Local/Temp/opencode/` as the plan external-temp dictates.

## Issues Encountered

- First Task 1 gate run failed `cargo check` (`Flight: Debug`) and post-fix `cargo clippy` failed on two style lints; both fixed inline in `availability.rs` and the Task 1 gate re-run passed. Task 2/3 gates passed on first run (Task 3 ran with the pre-existing unrelated warnings in `opencode-desktop`/other crates only; `p01_desktop_warn_check.cjs` confirmed zero warning blocks touching `availability.rs`/`state.rs`/`host.rs`/`lib.rs`/new symbols).
- No blockers; no auth gates.

## User Setup Required

None - no external service configuration required.

## Evidence

### [Build/check]

All commands run from `packages/desktop` in Windows PowerShell 7 except the verbatim `<automated>` gates whose first line resolves repo root and `Set-Location packages/desktop`. Cargo ran strictly sequentially with `--offline`, never concurrently, never from repo root with `--manifest-path`. Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `git add`/`commit`/`checkout`/`restore`/`reset`/`stash`/`switch`/`clean` or `gsd_run query commit`.

- **Platform:** Windows (`win32`), PowerShell `7.7.1`, Node `v24.21.0`, binary `packages/desktop/target/debug/opencode-desktop.exe`.
- **Pre-Phase-8 baseline capture (Step 0, before any source edit on clean HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`):**
  - `cargo build -p opencode-desktop --offline` on unmodified tree → `target/debug/opencode-desktop.exe` SHA-256 `79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e` (`p8_story_base_binary_sha256`, recorded in `p8-story-base/meta.json`).
  - 8 headless Story `--tree` exports with flags `--fixture apps/desktop/assets/fixture.json --playground Workspaces/Registry --settle --at 1.0 --variant "<name>"` for `Empty`, `Lifecycle`, `Damaged document`, `No-op guard`, `Sorting, fold and scroll`, `Path boundaries`, `Status & time`, `Scroll restore & retry` → `p8-story-base/v0.json`..`v7.json` (all exit 0); `v7-after-v.json` with `--script` `[{"t":0.2,"type":"type","text":"v"}]` (exit 0). `meta.json.binary_sha256` is 64-hex; `protected-sha256.txt` has 21 lines.
  - `node T/p8-verify/p01_snapshot.cjs` printed `p01-snapshot: OK (306 files, head cf72f7af77832c575d4f1827f26dc918909bfe75)`; `check_protected_sha.cjs` printed `protected-sha256: OK (21/21)`.
- **Task 1 gate (`08-01-PLAN.md:167`, run twice: first failed on `Flight: Debug`, then clippy lints; final run exit 0):**
  - `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ... in 3.99s` (0 warnings).
  - `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ... in 3.24s` (0 diagnostics).
  - `node T/p8-verify/p01_pure_audit.cjs` → `p01-pure-audit: OK`; `node T/p8-verify/check_protected_sha.cjs` → `protected-sha256: OK (21/21)`; `pwsh -NoProfile -File T/p8-verify/manual_untracked.ps1` → `features/workspace-registry/src/availability.rs: 385 raw lines` + `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`; availability cap 520 OK; forbidden/locale/staged diffs empty; HEAD unchanged.
- **Task 2 gate (`08-01-PLAN.md:218`, exit 0):**
  - Feature `cargo check` (`4.34s`), feature `clippy -D warnings` (`4.47s`), `cargo check -p opencode-desktop --offline` (`58.86s`, pre-existing warnings only: `opencode-desktop (lib) generated 16 warnings`, `session-view` 1, `opencode-plugin-runtime` 1, `opencode-feature-timeline-extras` 2 — none referencing Wave 1 files/symbols).
  - `p01-pure-audit: OK`; `p01-hygiene: OK (306 manifest files, 4 line caps, git clean-staged/head intact)`; `protected-sha256: OK (21/21)`; `manual-untracked-check: OK`; caps availability 520/state 540/host 185/lib 585 all OK; locale/Cargo/staged diffs empty.
  - Action run before gate: `node T/p8-verify/p01_hygiene.cjs` → `p01-hygiene: OK`.
- **Task 3 gate (`08-01-PLAN.md:261`, exit 0, wave 1 final):**
  - Feature `cargo check` (`3.17s`) / feature `clippy -D warnings` (`3.24s`) → 0 diagnostics; `cargo check -p opencode-desktop --offline` → `Finished ... in 4.48s` (pre-existing warnings only); `cargo build -p opencode-desktop --offline` → `Finished ... in 2m 21s` (produced `target/debug/opencode-desktop.exe`, new binary SHA-256 `c9c8f4bab24ed25fc7fc4472b95c173d35d96044bdb903dd65681911afa11116`).
  - `node T/p8-verify/p01_desktop_warn_check.cjs` → `desktop-warn-check: OK (24 pre-existing warning header lines, zero Wave 1 warnings)`.
  - `pwsh -NoProfile -File scripts/guardrails.ps1` → `14/14 passed`; `pwsh -NoProfile -File scripts/web.ps1 -Check` → exit 0 with `no std::time::Instant or SystemTime::now` marker (wasm32 `opencode-web` check `Finished ... in 54.02s`).
  - `pwsh -NoProfile -File T/p8-verify/manual_untracked.ps1` → `availability.rs: 385 raw lines` + `manual-untracked-check: OK (...)`; `node T/p8-verify/p01_untracked_extra.cjs` → `p01-untracked-extra: OK`; `p01-pure-audit: OK`; `p01-hygiene: OK (306 manifest files, 4 line caps, git clean-staged/head intact)`; `p01-story-smoke: OK` (see D3); `protected-sha256: OK (21/21)`; line caps state/host/lib/availability OK; forbidden/locale/Cargo/staged diffs empty; HEAD unchanged; `w1-story` removed; `p8-story-base/v7-after-v.json` present.
- **Line counts (raw lines):** `availability.rs` 385/520; `state.rs` 494/540; `host.rs` 153/185; `lib.rs` 537/585 (all `<= 800`).
- **Baseline capture result:** pre-Phase-8 `p8-story-base` binary SHA-256 `79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`; `protected-sha256.txt` 21/21 OK; 8 baseline Story trees + `v7-after-v.json` + `meta.json` retained; `availability.rs` remains untracked (`git ls-files --others --exclude-standard` lists it; not in `git ls-files`).

### [Code audit]

- `node T/p8-verify/p01_pure_audit.cjs` → **`p01-pure-audit: OK`** (read-only; ran standalone from `packages/desktop` and inside Task 1/2/3 `<automated>` gates). Checked: `MAX_CONCURRENT_PROBES: usize = 4`, `PROBE_LOGICAL_DEADLINE_SECS: f64 = 12.0`; all 15 expected symbols in `pub use availability::{...}` (exactly 15, no extras); private `mod availability;` and no `pub mod availability`; `#![forbid(unsafe_code)]` retained in `lib.rs`; `availability_step` contains all 6 event arms, `!matches_flight` early-return `Vec::new()` before `state.in_flight.remove`, `now >= flight.deadline`, `wrapping_add(1).max(1)`, `SessionChanged => Vec::new()`, and none of `host`/`Tx`/`registry_mut`/`storage_`/`to_json`/`set_expanded`/`apply_change`/`Instant`/`SystemTime`/`std::time`/`thread`/`fs::`/`unwrap(`/`expect(`/`panic!`/`todo!`/`dbg!`; `promote` has `state.in_flight.len() < MAX_CONCURRENT_PROBES`, `wrapping_add(1).max(1)`, `now + PROBE_LOGICAL_DEADLINE_SECS`; `sync_wake_effect` has `reduce(f64::min)` and `state.armed_deadline == want`; `AvailabilityEffect` has exactly `StartProbe`/`WakeAt`/`CancelWake` and none of `Persist`/`SetExpanded`/`Toast`/`Dialog`/`Focus`/`Open(`; `ProbeBatch`/`ProbeItem`/`ProbeCompletion` headers (60-char window) have no `Debug`/`Clone`; `RowAvailability` derive has no `Eq`/`Copy`; `ProbeTag` derive has `Clone`+`Eq` and no `Copy`; `ProbeFailKind` has all 7 fieldless variants and no `String`; whole-file hygiene (no `#[test`/`#[cfg(test`/`allow(dead_code)`/`use crate::*`/`.cursor(`/`std::time`/`SystemTime`/`Instant`/`std::env::var`); `availability.rs` 385 <= 520; `state.rs` has `pub(crate) availability: RefCell<ScopeAvailability>` and `ScopeState::new` init; `DialogState` variants exactly `Closed`/`Rename`/`Remove` (no `MaintainExpanded`).
- `node T/p8-verify/p01_hygiene.cjs` → **`p01-hygiene: OK (306 manifest files, 4 line caps, git clean-staged/head intact)`**: every file in `w1-unallowed-sha.json` (all `.rs` under feature `src`, adapter `workspace`, `stories`, all `locales/rune/*.json`, both `03`/`04-REVIEW-DISPOSITION.md`) SHA-256 identical to pre-Wave-1 snapshot; manifest `.planning` entries are exactly the two disposition files and exclude top-level tracking files; `availability.rs` untracked-only, `scroll.rs` and `v11.rs` tracked-only; `host.rs` 3 trait methods each once with zero bare `Server` type references (comments stripped, `ServerKey` excluded); `state.rs` exact `row_open` formula `self.get(scope).is_some_and(|doc| doc.expanded(key)) && !self.is_unavailable(scope, key)`, zero `rendered_sessions_for`, zero `pending_probe_wake_cancel`, zero `allow(dead_code)`, zero `#[test`; line caps; staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- `node T/p8-verify/p01_untracked_extra.cjs` → **`p01-untracked-extra: OK`**: untracked new files `["features/workspace-registry/src/availability.rs"]`; tracked baseline `scroll.rs`, `v11.rs`; all feature `src` `.rs` + adapter `registry.rs` + Story files line-budgeted (availability 520, lib 585, host 185, state 540, others 800 hard cap); zero test attrs, wildcard imports, `allow(dead_code)`; `availability.rs` free of `unwrap(`/`expect(`/`todo!`/`dbg!`/`panic!`/`unreachable!`/`std::time`/`Instant`/`SystemTime`/`std::fs`/`std::thread`/`std::env::var`/`WireError`/`unsafe`/`classify_probe_answer`; `lib.rs` contains `#![forbid(unsafe_code)]`; `session_*.rs` == `["session_cache.rs"]`; no `avail_*`/`probe_*`/`availability_*.rs` in feature `src`; adapter `workspace/registry/` absent; `03`/`04` disposition SHA-256 exact (`f213c59e...` / `b03df40b...`).
- `node T/p8-verify/p01_desktop_warn_check.cjs` → **`desktop-warn-check: OK (24 pre-existing warning header lines, zero Wave 1 warnings)`** (raw `spawnSync` `cargo check -p opencode-desktop --offline`, exit 0; no warning block touches `availability.rs`, `state.rs`, `host.rs`, `lib.rs` or `ScopeAvailability`/`row_open`/`open_keys`/`is_unavailable`).
- **Static pure-machine notes:** `availability_step` is pure `(&mut AvailabilityState, AvailabilityEvent) -> Vec<AvailabilityEffect>` with deterministic `BTreeMap`/`BTreeSet`/`VecDeque`; `Complete` matches only stored `Flight.tag == tag` and existing row, returning `Vec::new()` before any mutation otherwise; `Invalidate` bumps `batch_epoch` via `wrapping_add(1).max(1)` and returns `sync_wake_effect`; `SessionChanged` unit variant is an explicit no-op. Bridge DTOs are `pub` with `pub` fields re-exported at crate root (`ProbeBatch`/`ProbeItem`/`ProbeCompletion` without `Debug`/`Clone`). `ScopeState` stays derive-free.

### [Model/Story — persists()==false]

> **Evidence-class boundary:** Everything in this subsection is headless Rune Story observation on the in-memory fixture (`persists() == false`). It is **NOT** real-host storage proof, **NOT** live HTTP probe/transport proof (`poll`/adapter `probe.rs` are not implemented in Wave 1), and **NOT** human attendance. Real-host Gate G remains owned by a later wave (08-02/08-03); human-attended Phase 12 `ACC-02..05` items remain `pending (manual/human-attended)`.

- Pre-Phase-8 baselines captured on the clean pre-edit binary (`binary_sha256: 79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`, `head: cf72f7af77832c575d4f1827f26dc918909bfe75`) into `T/p8-story-base/` (`v0.json`..`v7.json` 775 KB–1.20 MB, `v7-after-v.json`, `meta.json`, `protected-sha256.txt`). `p8-story-base/` was never re-captured or edited after any source edit.
- `node T/p8-verify/p01_story_smoke.cjs` after the final Task 3 build printed:
  - `Empty: non-side before=846 after=846`, `before_sha256=295ff8181ee43402655d5aa4be4007ab50d425e06071464c74d3adb6ac8571cb` == `after_sha256=295ff8181ee43402655d5aa4be4007ab50d425e06071464c74d3adb6ac8571cb` (element `JSON.stringify` equality; non-side excludes `playground-side` subtree).
  - `Sorting, fold and scroll: non-side before=846 after=846`, `before_sha256=c6ad786168076e3c5311706a432dc46d8f1c9ef2e03e2dffc5ec2bdd7bef647f` == `after_sha256=c6ad786168076e3c5311706a432dc46d8f1c9ef2e03e2dffc5ec2bdd7bef647f`.
  - `p01-story-smoke: OK`; no `playground-variant-8` or `playground-trigger-p` in Wave 1 side chrome. Scratch `w1-story` removed by the Task 3 gate.

## Next Phase Readiness

- **Wave 2 (`08-02` adapter probe pool and runtime driver):** `availability.rs` (385/520 lines) leaves ~135 lines of phase budget; `ScopeAvailability` is minimal (`machine` only; `#[derive(Default)]`) so Wave 2 adds `ScopeCycle`, `pending_single`, `active_l`, `next_batch_epoch`, `PROBE_WAKE_KEY`, `poll`, hooks (`request_reconnect_round`, `request_added_row`, `invalidate_scope_availability`, `on_scope_leave`, `on_mode_disabled_cleanup`), `clear_rows`, `sync_identity` together with their callers. `host.rs` only declares default-body bridge methods; `App` in adapter `registry.rs` must override `run_probe_work`/`drain_probe_completions` (and `server_unavailable_for_draft` in Wave 5) and add `mod probe;` + `PROBE_POOL` slot + `add_close`. Baselines `T/p8-story-base/` (`meta.json.binary_sha256` must equal `79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`) and `T/p8-verify/` scripts are retained for Waves 2–7.
- **Verified planner finding (`08-PATTERNS.md:1656-1674`):** `ScopeState` has 7 pre-Phase-8 fields and **no pre-`registrable` protection set exists today**; Phase 8 leaves it absent and `model.rs` decode untouched per `08-CONTEXT.md:115`. Phase 11 (`ORM-*`) must capture pre-`registrable` raw `entries`/`expanded` keys from raw JSON input in `from_json_for` before `model.rs:115` `registrable` filtering drops unregistrable entries.
- **Deferred (not in Wave 1):** `State::rendered_sessions_for` (Wave 4), `State::pending_probe_wake_cancel` (Wave 2), 10 `row_open` consumer switches, unavailable visuals/quick-new disable, i18n keys, Story variant 8, Gate G real-host run, `requirements.mark-complete` (Plan 08-07).

## Tracking Close-Out Log

All tracking updates below were executed from repository root **after** `08-01-SUMMARY.md` had `status: complete` on disk and the initial `uat.classify-coverage` exited `0` (`mode: "coverage"`, `total: 3`, `errors: []`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`), after a fresh `<project_root_pin>` pass (`root=D:/01-project/02-opensource/opencode head=cf72f7af77832c575d4f1827f26dc918909bfe75`), with `GSD_WS=""` and `GSD_WORKSTREAM=""`, using `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs query ...` (`gsd_run query ...`). Every verb exited `0`. **Never** ran `gsd_run query commit` or any git mutation; `requirements.mark-complete` was intentionally NOT run.

| Order | Verb | Exit | Response summary |
|---|---|---|---|
| 1 | `roadmap.update-plan-progress "08"` | `0` | `updated: true`, `phase: "08"`, `plan_count: 7`, `summary_count: 1`, `status: "In Progress"`, `complete: false`, `verification_stale_check_indeterminate: false` (`reason` absent — not `missing_phase_details`) |
| 2 | `state.advance-plan` | `0` | `advanced: true`, `previous_plan: 1`, `current_plan: 2`, `total_plans: 7`, updated `Status`/`Current Position`/`progress.completed_plans` |
| 3 | `state.update-progress` | `0` | `updated: true`, `percent: 29`, `completed: 9`, `total: 15` |
| 4 | `state.record-metric --phase "08" --plan "01" --duration "20 min" --tasks "3" --files "4"` | `0` | `recorded: true`, `phase: "08"`, `plan: "01"`, `duration: "20 min"` |
| 5 | `state.add-decision --phase "08" --summary <5 key-decisions>` | `0` ×5 | `added: true` for all 5 decisions (Flight Debug derive; ScopeAvailability `#[derive(Default)]` + `contains_key` clippy fixes; minimal Wave 1 `ScopeAvailability`; Story non-side path predicate; `requirements.mark-complete` deferred to 08-07) |
| 6 | `state.record-session --stopped-at "Completed 08-01-PLAN.md" --resume-file "None"` | `0` | `recorded: true`, updated `Last session`/`Stopped At` (replaced `"Phase 08 planned (7 plans, plan-checker passed); ready to execute"`) |
| 7 | `requirements.ready-ids "<08-01-PLAN.md>" AVL-01 AVL-03 AVL-05 AVL-06` (read-only) | `0` | `ready: []`, `blocked: ["AVL-01","AVL-03","AVL-05","AVL-06"]`, `total: 4` — correctly blocked because sibling plans 08-02..08-07 remain incomplete; no `requirements.mark-complete` run |

- **`PROJECT.md` SHA-256 before:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`; **after:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555` — unchanged by all tracking verbs.
- **After tracking verbs:** `git diff --cached --name-only` empty (`STAGED=[]`), HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`. Never ran `phase.complete`, never ticked ROADMAP phase `[x]`, never hand-edited `REQUIREMENTS.md`.
- **Tracking files touched by verbs only:** `.planning/ROADMAP.md`, `.planning/STATE.md` (plus `.planning/state.json` which was already modified before this plan's execution). External temp `T/p8-verify/` scripts/manifest and `T/p8-story-base/` retained for Waves 2–7 (Wave 7 owns final cleanup).

## Self-Check: PASSED

- [x] Deliverable paths exist and are non-empty: `packages/desktop/features/workspace-registry/src/availability.rs` (385 raw lines, untracked), `lib.rs` (537), `host.rs` (153), `state.rs` (494), `.planning/phases/08-reg-10-row-open/08-01-SUMMARY.md`.
- [x] All 3 tasks executed per `<sequential_execution>`; all three verbatim `<automated>` gates (`08-01-PLAN.md:167`, `:218`, `:261`) executed and exited 0.
- [x] `uat.classify-coverage` (run before and after close-out edits) exited 0 with `mode: "coverage"`, `total: 3`, `errors: []`.
- [x] `check_protected_sha.cjs` printed `protected-sha256: OK (21/21)`; `w1-unallowed-sha.json` 306-file SHA-256 snapshot identical; `p01-pure-audit: OK`, `p01-hygiene: OK`, `p01-untracked-extra: OK`, `desktop-warn-check: OK`, `p01-story-smoke: OK`.
- [x] `T/p8-story-base/` intact (8 trees `v0..v7`, `v7-after-v.json`, 21-line `protected-sha256.txt`, `meta.json` with `binary_sha256` `79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`); never re-captured after edits.
- [x] Zero git staging/commits/mutations: `git diff --cached --name-only` empty and HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`; only allowed repository source files changed (`availability.rs`, `lib.rs`, `host.rs`, `state.rs`) plus planning artifacts.
- [x] Non-git tracking close-out performed in exact order after initial `uat.classify-coverage` pass and recorded in `## Tracking Close-Out Log`; `PROJECT.md` SHA-256 unchanged; `requirements.mark-complete` not run; `requirements-completed: []` (AVL IDs close centrally in 08-07).
- [x] Evidence classes kept strictly separated under `### [Build/check]`, `### [Code audit]`, `### [Model/Story — persists()==false]`; no real-host/human-attended claims; human-attended Phase 12 `ACC-02..05` items remain `pending (manual/human-attended)`.
- [x] Deviations documented (Flight `Debug` derive; clippy-driven `#[derive(Default)]`/`contains_key`; Story non-side path predicate reconciliation; Windows `gsd-tools.cjs` entrypoint path).
