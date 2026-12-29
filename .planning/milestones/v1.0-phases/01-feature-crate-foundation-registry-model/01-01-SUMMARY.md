---
phase: 01-feature-crate-foundation-registry-model
plan: "01"
subsystem: desktop-feature-crate
tags:
  - rust
  - rune
  - workspace-registry
  - storybook
  - model-decode
requires: []
provides:
  - "Platform-aware WorkspaceRegistry decode normalizes accepted entry.directory spelling while preserving D-05 first-valid-wins and D-03 tolerant recovery"
  - "path.rs documents the syntactic symlink / Windows 8.3 / case-insensitive alias limitation"
  - "Workspaces/Registry Story labeled model/Story evidence only, with host-consistent path-boundary fixtures, whole-corrupt and legacy-missing expanded document observations, and operation outcome tracking"
affects:
  - "02-custom-sidebar-layout-mode-navigation-surface"
  - "03-registry-sidebar-interactions-persistence"
  - "04-session-projection-status-relative-time"
  - "05-retained-scope-acceptance-hist-regression"
actuals:
  tokens: 9115
  tasks: 3
  commits: 3
plan_head_before: db3249a2d65ec6784537b45af829242cb66fae61
plan_head_after: d37cf4672056a5846773cc0fcf610631407b02fe
tech-stack:
  added: []
  patterns:
    - "Platform-aware decode normalizes accepted directory spelling immediately (REG-01, accepted assumption A1) while filtering invalid records before duplicate bookkeeping"
    - "Story operation outcomes recorded as label + returned changed boolean in a thread-local Cell; persisted JSON remains pure model to_json()"
    - "Host-platform-specific Story fixtures with cross-platform pure-function examples rendered in the view text"
key-files:
  created:
    - packages/desktop/features/workspace-registry/src/path.rs
  modified:
    - packages/desktop/features/workspace-registry/src/model.rs
    - packages/desktop/features/workspace-registry/src/path.rs
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
key-decisions:
  - "Accepted assumption A1: platform-aware decode stores the normalized directory spelling for accepted entries per REG-01, while D-05 first valid duplicate wins and D-03 tolerant recovery remain intact."
  - "Phase 1 records model/Story, code-audit, and build/check evidence separately; the Story is in-memory (persists() == false) and is not real-host SQLite/localStorage persistence evidence."
  - "Found an out-of-scope actions.rs::set_scroll_top change-detection divergence while exposing Story outcomes; recorded it without editing actions.rs because Phase 1 scope is limited to model.rs, path.rs, and the Story."
patterns-established:
  - "Tolerant decode validates registrable path, normalizes spelling, derives key from normalized spelling, then dedups by seen key (invalid records never occupy a key)."
  - "Workspaces/Registry Story fixtures follow current host platform while the view shows pure-function Win32 and POSIX normalization/default-title examples on every host."
requirements-completed:
  - PLUGIN-02
  - PLUGIN-06
  - PLUGIN-07
  - PLUGIN-08
  - REG-01
  - REG-02
  - REG-04
  - REG-07
  - REG-08
  - REQ-plugin-isolation
coverage:
  - id: D1
    description: "Platform-aware decode normalization, documented alias limitation, Path boundaries coverage, and whole-corrupt / legacy-missing expanded document coverage"
    requirement: "REG-01, REG-02, REG-04"
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline"
        status: pass
      - kind: manual_procedural
        ref: "headless Story --playground Workspaces/Registry --variant 'Path boundaries' --tree and --variant 'Damaged document' --script keys c/l --tree"
        status: pass
    human_judgment: true
    rationale: "Phase 1 uses model/Story evidence only; packages/desktop forbids automated tests and real-host persistence evidence is not claimed until later phases."
  - id: D2
    description: "Story operation outcome observability and locked rename/remove/spelling lifecycles"
    requirement: "REG-02, REG-07, REG-08, PLUGIN-07"
    verification:
      - kind: manual_procedural
        ref: "headless Story --playground Workspaces/Registry Lifecycle/No-op guard/Sorting scripts for keys a,d,x,t,b,g,u,n,f,h,m,q,o,e,s --tree"
        status: pass
      - kind: other
        ref: "code audit of model.rs::remove, model.rs::rename, model.rs::adopt_directory, actions.rs::apply_change, actions.rs::register_in, actions.rs::sync_spelling"
        status: pass
    human_judgment: true
    rationale: "Story walkthroughs are interactive model/Story evidence and the actions.rs scroll observation finding is recorded for later review."
  - id: D3
    description: "Isolated crate build/check evidence and structural guardrails"
    requirement: "PLUGIN-02, PLUGIN-06, PLUGIN-08, REQ-plugin-isolation"
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps -- -D warnings"
        status: pass
      - kind: other
        ref: "cd packages/desktop && cargo build -p opencode-desktop"
        status: pass
      - kind: other
        ref: "cd packages/desktop && pwsh scripts/guardrails.ps1"
        status: pass
      - kind: other
        ref: "cd packages/desktop && pwsh scripts/web.ps1 -Check"
        status: pass
      - kind: other
        ref: "cd packages/desktop && target/debug/opencode-desktop.exe --list-stories (contains Workspaces/Registry)"
        status: pass
    human_judgment: false
duration: 10 min
completed: 2026-12-27
status: complete
---

# Phase 01 Plan 01: Feature Crate Foundation & Registry Model Summary

**Platform-aware registry decode normalization, documented path alias limits, and a headlessly verified Workspaces/Registry Story covering path boundaries, damaged documents, no-op guards, and operation outcomes.**

## Performance

- **Duration:** 10 min (measured from pre-edit snapshot at 2026-12-27T03:56:43Z to summary completion)
- **Started:** 2026-12-27T03:56:43Z
- **Completed:** 2026-12-27T04:06:13Z
- **Tasks:** 3
- **Files modified:** 3 (`model.rs`, `path.rs`, `workspace_registry.rs`; `path.rs` is newly tracked)

## Accomplishments

- `WorkspaceRegistry::from_json_for` now normalizes every accepted decoded `directory` spelling only after `registrable` filtering and before duplicate key bookkeeping; D-05 first valid duplicate wins and D-03 tolerant recovery remain unchanged. `to_json()` still writes the fixed `workspace-registry.v1` version; `from_json()` remains the documented platform-less raw variant.
- `path.rs` module docs now state explicitly that syntactic normalization can produce two rows for symlink aliases, Windows 8.3 short names, and case-insensitive filesystem aliases, and that these are documented known limitations rather than silently merged.
- `Workspaces/Registry` Story is explicitly labeled model/Story evidence only (`persists() == false`, not real-host storage evidence) in the module header and visible view.
- Path boundaries Story coverage now includes host-consistent Win32 (`c:\work\`, `C:/`, `\\server\share`, backslash/duplicate/trailing separators, normalized delta) and POSIX (`/`, case-distinct `/work/Alpha` vs `/work/alpha`, `//` collapse, normalized delta) fixtures plus cross-platform pure-function normalization/default-title examples, rejected entries, and duplicate-key first-wins visibility.
- Damaged document Story coverage retains per-entry recovery and invalid `scrollTop` fallback, and adds triggers for whole-corrupt `expanded` (array) falling back to `{}` with entries/scrollTop preserved and a legacy document with no `version`/`expanded` and non-zero `scrollTop` decoding collapsed while preserving entries and scrollTop.
- Story operation outcome tracking now records `Last operation: <label> changed: <bool|none>` for every existing trigger and new rename edge triggers (`f` trim-empty, `h` unchanged, `m` missing, `q` duplicate title across two visible rows).

## Task Commits

Each task was committed atomically (scoped files only; unrelated pre-existing working-tree modifications were left untouched):

1. **Task 1: End-to-end normalize decoded directory through model and Story path fixture** - `ec3a36aa16` (feat)
2. **Task 2: Complete Path boundaries and damaged-document Story coverage** - `0afb1c7754` (feat)
3. **Task 3: Expose operation outcomes for register/restore/rename/no-op/fold/scroll and audit locked semantics** - `d37cf46720` (feat)

**Plan metadata:** created after this SUMMARY (see final docs commit).

## Files Created/Modified

- `packages/desktop/features/workspace-registry/src/model.rs` - platform-aware decode normalizes accepted `entry.directory` after registrable check and before duplicate bookkeeping; `from_json_for` doc updated.
- `packages/desktop/features/workspace-registry/src/path.rs` - documented syntactic alias known-limitation sentence (no behavior change; no `std::path`/filesystem calls).
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` - evidence label, host-consistent Path boundaries fixtures, whole-corrupt/legacy missing-expanded document triggers, generalized operation outcome tracking, rename/lifecycle triggers.

## Verification Evidence

### Build/check evidence

Run from repository root with `cd packages/desktop && ...`:

1. `cargo check -p opencode-feature-workspace-registry --offline` - **PASS** (`Finished dev profile ... in 1.77s`, then re-run `0.93s`; only pre-existing warnings in unrelated crates).
2. `cargo clippy -p opencode-feature-workspace-registry --no-deps -- -D warnings` - **PASS** (`Finished dev profile ... in 1.58s`, zero diagnostics).
3. `cargo build -p opencode-desktop` - **PASS** (`Finished dev profile ... in 52.57s`; pre-existing warnings in unrelated files only).
4. `pwsh scripts/guardrails.ps1` - **PASS** (`guardrails: ok (14/14 passed in 0.8s)`); arch-check reported `40 features, 32 crates, 6 apps/desktop/src root files, 93/94 effective App fields, 0 cycles, 0 files >800 in desktop/features/crates, 0 crate::* wildcards`; private-strings 0 errors; tables-check stories 146 registered / 146 ordered.
5. `pwsh scripts/web.ps1 -Check` - **PASS** (`Finished dev profile ... in 17.45s`; `web clock: 2083 files in 60 crates, no std::time::Instant or SystemTime::now`).
6. `target/debug/opencode-desktop.exe --list-stories` - **PASS** (`EXIT=0`, output contains `"path": "Workspaces/Registry"`).
7. Structural snapshot audit (pre-edit snapshot saved outside repo at `%TEMP%\phase01-before-status.txt` / `phase01-before-hashes.txt`; after manifest at `%TEMP%\phase01-after-status.txt` / `phase01-after-hashes.txt`):
   - Code-edit snapshot (before SUMMARY/STATE/ROADMAP/REQUIREMENTS updates): `git status` diff before vs after showed only the three planned files disappearing from status because they were committed; SHA256 manifest diff showed only `model.rs`, `path.rs`, `workspace_registry.rs` differed.
   - Final snapshot after workflow planning updates additionally shows only expected planning artifacts: new `01-01-SUMMARY.md`, modified `STATE.md`, `ROADMAP.md`, `REQUIREMENTS.md` (which also had a pre-existing baseline modification), and `.planning/state.json` cache hash updated; no code or wiring file outside the three planned files differs from the baseline.
   - `packages/desktop/features/workspace-registry/Cargo.toml`, `packages/desktop/Cargo.toml`, `packages/desktop/Cargo.lock`, and `packages/desktop/features/workspace-registry/src/lib.rs` hashes identical pre/post; no later-phase wiring files changed.
   - `packages/desktop/features/workspace-registry/src/lib.rs` contains `#![forbid(unsafe_code)]`; runtime state uses `StateSlots` slot `WORKSPACE_REGISTRY` (`packages/desktop/apps/desktop/src/workspace/registry.rs:25`).
   - Line counts: `model.rs` 389, `path.rs` 191, `workspace_registry.rs` 431 (all `<= 800`).
   - No automated tests were added under `packages/desktop`.

### Model/Story evidence (in-memory fixture only, `persists() == false`)

Headless Story render/tree observations were produced with the built binary from `packages/desktop` (`--fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant ... --tree ...`, and `--script` key events where noted). This is **model/Story evidence only**, not real-host SQLite/localStorage persistence evidence.

- **Empty**: visible `(empty)`; persisted JSON `version = "workspace-registry.v1"`, `entries = []`, `scrollTop = 0`, `expanded = {}`; last operation `none changed: none`.
- **Lifecycle**:
  - Initial visible `D:/work/alpha · Alpha · order 0`; persisted JSON includes `D:/work/alpha` and removed `D:/work/beta` (`removedAt: 30`), `scrollTop: 12`, `expanded: {"D:/work/alpha": true}`.
  - `d` register same visible directory: `Last operation: Register the same directory changed: false`; JSON unchanged.
  - `u` restore removed directory: `Last operation: Restore the removed directory changed: true`; visible beta returns with original title `Custom beta`, `order: 1`, `createdAt: 20`; `removedAt` cleared.
  - `a` register new directory: `Last operation: Register a new directory changed: true`; gamma appended with default title `gamma`, order 2.
  - `x` first valid removal: changed true; visible becomes `(empty)`; alpha gets `removedAt`; alpha's own expanded key is removed.
  - `n` valid rename: `Last operation: Rename the first visible row changed: true`; title becomes trimmed `Renamed locally`, only title changed, JSON otherwise unchanged.
  - `f` trim-empty rename: `Last operation: Rename with a trim-empty title changed: false`; JSON byte-identical to initial.
  - `h` unchanged title rename: `Last operation: Rename to the unchanged title changed: false`; JSON byte-identical.
  - `m` missing directory rename: `Last operation: Rename a missing directory changed: false`; JSON byte-identical.
- **Damaged document**:
  - Base variant 2: per-record recovery keeps `Recovered alpha` (invalid `removedAt` treated absent), drops malformed beta missing `title`, invalid `scrollTop` falls back to `0`, per-entry `expanded` keeps `D:/work/alpha: true` and filters invalid/non-true values.
  - `c` whole-corrupt `expanded` (array): `Last operation: none changed: none`; entries alpha/beta both survive, `scrollTop: 32` survives, `expanded: {}`.
  - `l` legacy document with no `version` and no `expanded`, entries alpha/beta, `scrollTop: 24`: decoded `version = "workspace-registry.v1"`, entries survive, `scrollTop: 24` survives, `expanded: {}` (collapsed by default).
- **No-op guard**:
  - `x` first valid removal: changed true; alpha gets `removedAt`, alpha's own key removed, remaining orphan keys (`D:/work/beta`, `D:/work/gamma`, `""`, `relative/path`) stay untouched in JSON.
  - `x` then `t`: `Last operation: Repeat removal of the removed row changed: false`; JSON after `x+t` byte-identical to JSON after `x`.
  - `t` alone (already removed beta): changed false; JSON byte-identical to base.
  - `b` unregistrable paths: changed false; JSON byte-identical to base.
  - `g` unregistered gamma with orphan expanded key: changed false; JSON byte-identical to base (orphan `D:/work/gamma` key untouched).
- **Sorting, fold and scroll**:
  - Base visible order uses ascending order with createdAt/directory tie-breaker: `D:/work/beta` (0, created 5), `D:/work/alpha` (0, created 10), `D:/work/gamma` (2).
  - `q` duplicate first title on second row: `changed: true`; visible rows become titles `Beta`, `Beta`, `Gamma` (duplicate titles allowed).
  - `o` reverse visible order: `changed: true`; orders become gamma 0, alpha 1, beta 2 and visible rows follow.
  - `e` fold on: `changed: true`; expanded adds `D:/work/beta: true`; `ee` folds off and removes beta key (expanded returns to only alpha), preserving existing alpha key.
  - `s` scroll advance: persisted JSON `scrollTop` changed `40 -> 45`, but **`Last operation: Advance the saved scroll position changed: false`** (see Issues Encountered below).
- **Path boundaries** (Win32 host): visible rows are `D:/work/alpha`, `C:/work` (from `c:\work\`), `C:/`, `//server/share` (from `\\server\share`), `D:/work/delta` (from `d:\work\\delta\` with supplied title `Normalized delta`); duplicate-key `Duplicate key` entry and relative/empty/blank entries are dropped; persisted JSON directories are all normalized and retained supplied titles. View text renders both Win32 and POSIX pure-function examples: `c:\work\ -> C:/work (default title work)`, `C:/ -> C:/ (default title C:)`, `\\server\share -> //server/share (default title share)`, `d:\work\\alpha\ -> D:/work/alpha (default title alpha)`, `/work//alpha/ -> /work/alpha (title alpha)`, `/work/Alpha` vs `/work/alpha` distinct, `/ -> / (title /)`, rejected paths, duplicate-key first-wins.
- **Evidence label**: rendered view contains `Evidence / Model/Story evidence only - in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.`

### Code-audit evidence

- **Locked ADR remove semantics** (`model.rs::remove`): returns `false` before touching `expanded` for unregistrable input, unmatched directory (including orphan key), or already-removed record; only the first visible match sets `removedAt` and removes its own normalized key; no orphan-key cleanup path exists. Story observations match.
- **Rename semantics** (`model.rs::rename`): trims input; rejects trim-empty, unchanged title, and missing directory; updates only `title`; no uniqueness check so duplicate titles are allowed. Story observations match.
- **Write gate** (`actions.rs::apply_change` / `register_in`): only calls `storage_write_json` when `changed` is true, `persists()` is true, and the phase permits writing (`Ready` writes; `Booted` transitions to `BootedDirty`; `BootedDirty`/`Waiting` write nothing; non-persistent hosts never write). No divergence found.
- **REG-02 server spelling calibration** (`model.rs::adopt_directory` / `actions.rs::sync_spelling`): `adopt_directory` rejects non-registrable server spellings, normalizes the server spelling, accepts only when `directory_key(server normalized)` equals the existing row's normalized key (same-key only, never cross-row), and returns false when the row is missing or the normalized spelling already matches stored spelling (unchanged/no write). `sync_spelling` returns false without writing when `session_rows` is empty (empty-list fallback keeps local normalization), matches rows by normalized `directory_key`, calls `adopt_directory` only for same-key rows inside `apply_change`, and marks spelling checked only when all entry keys were found. No divergence found.
- **Audit finding (out of scope, not fixed)**: `actions.rs::set_scroll_top` sets `scope_state.scroll.saved` to the new value before calling `apply_change`; `apply_change` then runs `scope_state.sync_scroll()`, which applies that value to the document before the closure calls `doc.set_scroll_top(value)`. The closure therefore sees no change and returns `false` while the document's `scrollTop` actually changed (Story `s`: JSON 40 -> 45, reported `changed: false`; the same gate would skip a persistent write for this action in a `Ready` host). `actions.rs` is outside this plan's three planned files; recorded for Phase 3 / real-host persistence gate follow-up. The separate scroll-event persistence path in `lib.rs::drain_scroll` (`with_scroll_top` + `scroll.saved`) was not modified.

## Decisions Made

- Adopted A1: platform-aware decode normalizes accepted `directory` spelling immediately (REG-01) rather than preserving raw legacy spelling until a later write; D-05 first-valid-wins ordering and D-03 tolerant recovery remain unchanged.
- Kept decode `title` semantics unchanged (`WorkspaceEntry::from_json` still requires persisted `title`; default titles are derived only by `register`).
- Kept Story as in-memory model/Story evidence only; added explicit visible evidence label and neutral fixtures only.
- Kept Phase 1 code changes strictly inside the three planned files; recorded the discovered `actions.rs::set_scroll_top` divergence in the summary rather than editing out-of-scope code.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

- **`actions.rs::set_scroll_top` reports `changed: false` while changing `scrollTop`**: exposed by Task 3's operation outcome trigger `s` (`scrollTop` 40 -> 45 in persisted JSON, label `Advance the saved scroll position changed: false`). Root cause is described in Audit findings above. Not fixed because `actions.rs` is outside Phase 1's three planned files; flag for Phase 3 scroll persistence / real-host gate.

## Next Phase Readiness

- Phase 1 model and Story foundation is ready: accepted directories normalize on decode, path alias limitation is documented, tolerant decode covers whole-corrupt/legacy-missing expanded, locked remove/rename/spelling semantics are code-audited, and `Workspaces/Registry` is registered and headlessly observable.
- No real-host persistence evidence is claimed in Phase 1 (fixture in-memory only, `persists() == false`); real native SQLite / Web localStorage restart and scope-isolation acceptance remain for later phases.
- Follow-up candidate before relying on `actions.rs::set_scroll_top` in a persistent host: fix its pre-`apply_change` `scroll.saved` ordering so changed calculations and write gating reflect the actual scrollTop transition.
- No later-phase wiring files were touched; baseline uncommitted changes outside the three planned files remain untouched.

## Self-Check: PASSED

- [x] `packages/desktop/features/workspace-registry/src/model.rs` exists and is committed in `ec3a36aa16`.
- [x] `packages/desktop/features/workspace-registry/src/path.rs` exists and is committed in `ec3a36aa16`.
- [x] `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` exists and is committed in `d37cf46720`.
- [x] Commits `ec3a36aa16`, `0afb1c7754`, and `d37cf46720` are ancestors of HEAD.
- [x] All task verification commands and plan-level build/check gate passed (see Verification Evidence above).
