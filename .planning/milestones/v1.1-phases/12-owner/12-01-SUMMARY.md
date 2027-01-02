---
phase: 12-owner
plan: "01"
subsystem: desktop-workspace-registry
tags: [rust, rune, workspace-registry, hydration, host-platform, write-gate, booted-dirty]
requires:
  - phase: 11
    provides: "Workspace Registry v2 feature crate at HEAD 1d67a967 (maintenance.rs, actions.rs, scroll.rs, state.rs, model.rs, lib.rs)"
provides:
  - "EVL-01 DC-27 minimal write-skip in hydrate_scope phase_tag == 2 (always promote Ready; single read; same-platform decoded equality; at most one write)"
  - "EVL-03 platform_mismatch_entries pure helper, memory-only ScopeState field rebuilt at all three raw decode sites, and write gate across all four whole-document to_json() write points"
affects: [12-03-EVL-BOOTEDDIRTY, 12-04-EVL-HOSTPLATFORM, 12-05-REAL-HOST-ACCEPTANCE, ACC-01]

actuals:
  tokens: 60000
  basis: touched
  tasks: 2
  commits: 0

tech-stack:
  added: []
  patterns:
    - "DC-27 BootedDirty promotion: always Phase::Ready(candidate), single storage_read_json, same-platform from_json_for semantic equality, at most one write when stored None/different and mismatch == 0"
    - "Memory-only ScopeState.platform_mismatch_entries rebuilt from the same raw Value+HOST platform at install/ready/boot; never in WorkspaceRegistry/PartialEq/to_json/logs"
    - "Whole-document write gate: every storage_write_json point keeps in-memory/no-op semantics but skips the write when platform_mismatch_entries > 0"

key-files:
  created: []
  modified:
    - packages/desktop/features/workspace-registry/src/model.rs
    - packages/desktop/features/workspace-registry/src/state.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/features/workspace-registry/src/actions.rs
    - packages/desktop/features/workspace-registry/src/scroll.rs
    - packages/desktop/features/workspace-registry/src/maintenance.rs

key-decisions:
  - "Rewrote phase_tag == 2 without unreachable!(): non-BootedDirty phase returns false; candidate cloned once, Ready set before the storage borrow, mismatch read inside registry_mut"
  - "Single read + semantic compare uses WorkspaceRegistry::from_json_for(value, platform) == candidate; mismatch != 0 skips both the read and the write while Ready promotion still happens"
  - "Write gates only suppress the Some(to_json()) value construction (actions Ready, scroll Ready) or the write-tuple condition (maintenance), preserving commit_ok/doc_changed/removed counting and in-memory mutation"

patterns-established:
  - "Mismatch helper placed beside raw_protected_keys in model.rs reusing private WorkspaceEntry::from_json + registrable across Win32/Darwin/Linux, excluding all-platform garbage"
  - "No new module, no new import, no new write call site (feature src remains 4 host.storage_write_json call lines + 1 host.rs trait declaration)"

requirements-completed: [EVL-01, EVL-03]

coverage:
  - id: D1
    description: "EVL-01 DC-27 minimal write-skip in hydrate_scope phase_tag == 2: always promotes BootedDirty to Phase::Ready(candidate), reads stored once, compares same-platform decoded document, writes at most once only when stored is None/different and mismatch is zero"
    requirement: EVL-01
    verification:
      - kind: other
        ref: "cargo check -p opencode-feature-workspace-registry --offline; cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings; cargo check -p opencode-desktop --offline; rg assertions from 12-01 task verify (if mismatch == 0, from_json_for == candidate, Phase::Ready(candidate.clone()), let mismatch = scope_state.platform_mismatch_entries, host.storage_read_json count == 3 in lib.rs)"
        status: pass
    human_judgment: true
    rationale: "Only `[Code audit]`/static `[Build/check]` evidence at this plan; real-host timing and write-call counting are deferred to 12-03 (EVL-01 evaluation record) and cannot be inferred from Story/build checks."
  - id: D2
    description: "EVL-03 HostPlatform non-truncating write protection: platform_mismatch_entries pure helper (valid entries registrable only on another HostPlatform), memory-only ScopeState field rebuilt at install/ready/boot decode sites, and write gate across lib.rs promotion, actions::commit_candidate, scroll::persist_user_offset, maintenance::clean_orphan_expanded"
    requirement: EVL-03
    verification:
      - kind: other
        ref: "cargo check/clippy feature + desktop check; rg write-gate assertions (persists && scope_state.platform_mismatch_entries == 0; changed && scope_state.platform_mismatch_entries == 0; let blocked = scope_state.platform_mismatch_entries > 0; removed > 0 && persists && !blocked); 4 host.storage_write_json call lines; protected-baseline shasum -c 23/23 OK"
        status: pass
    human_judgment: true
    rationale: "Only `[Code audit]`/`[Build/check]` evidence at this plan; isolated real-host non-truncation probe and Web/Windows boundary documentation are delivered in 12-04 and 12-05."
duration: 8min
completed: 2027-01-02
status: complete
---

# Phase 12 Plan 01: EVL-01/EVL-03 Source Freeze Summary

**DC-27 BootedDirty promotion write-skip plus memory-only `platform_mismatch_entries` write gate across all four whole-document Registry write points, with protected surfaces unchanged and all edits left uncommitted**

## Performance

- **Duration:** 8 min
- **Started:** 2027-01-01T21:16Z (approx., session start)
- **Completed:** 2027-01-01T21:24Z
- **Tasks:** 2/2
- **Files modified:** 6
- **Commits:** 0 (per project AGENTS.md: no `git add`/`git commit`; HEAD unchanged at `1d67a967cb51bc663fc967067221d5e117628f5b`)

## Accomplishments

- **EVL-01 DC-27 write-skip (`lib.rs` `hydrate_scope` `phase_tag == 2`):** always promotes `BootedDirty` to `Phase::Ready(candidate)` after `scope_state.sync_scroll()`; reads stored JSON exactly once via `host.storage_read_json(STORAGE_NAMESPACE, &key)`; compares `WorkspaceRegistry::from_json_for(value, platform) == candidate` with the same `HostPlatform`; calls `storage_write_json` at most once only when stored is `None` or decoded differs and `mismatch == 0`. No field merge, no second read, no `unreachable!()`, `persists()`/`Booted`/`BootedDirty` non-downgrade unchanged.
- **EVL-03 helper (`model.rs`):** `pub fn platform_mismatch_entries(value, platform) -> usize` beside `raw_protected_keys`, iterating raw `entries` through private `WorkspaceEntry::from_json` and counting entries rejected by `registrable(directory, platform)` but registrable on any other `HostPlatform` variant (`Win32`/`Darwin`/`Linux`), excluding all-platform garbage.
- **EVL-03 memory-only state (`state.rs`):** `ScopeState.platform_mismatch_entries: usize` initialized to `0`; never on `WorkspaceRegistry`, `PartialEq`, `to_json`, logs or error strings. Rebuilt from the same raw `Value` + `platform` at `install`, `hydrate_scope` ready `0 | 1`, and boot `0`; `phase_tag == 2` preserves the boot-captured count; no-raw/Waiting/non-persistent paths keep `0`.
- **EVL-03 write gates (all four whole-document `to_json()` writes):**
  1. `lib.rs` promotion write — gated via `if mismatch == 0`.
  2. `actions.rs::commit_candidate` `Phase::Ready` — `value` is `Some(candidate.to_json())` only when `persists && scope_state.platform_mismatch_entries == 0`; `commit_ok = true` and `Phase::Ready(candidate)` kept.
  3. `scroll.rs::persist_user_offset` `Phase::Ready` — keeps `let changed = doc.set_scroll_top(y)` and returns `(changed, value)`, building `value` only when `changed && scope_state.platform_mismatch_entries == 0`; outer write stays unchanged.
  4. `maintenance.rs::clean_orphan_expanded` — captures `let blocked = scope_state.platform_mismatch_entries > 0;` before `document_mut()`; writes only when `removed > 0 && persists && !blocked`, preserving in-memory orphan removal and returned count.

## Actual line counts vs budgets

| File | Lines | Budget | Hard cap |
|---|---|---|---|
| `model.rs` | 443 | <= 460 | <= 800 |
| `state.rs` | 552 | <= 560 | <= 800 |
| `lib.rs` | 635 | <= 675 | <= 800 |
| `actions.rs` | 742 | <= 750 | <= 800 |
| `scroll.rs` | 434 | <= 450 | <= 800 |
| `maintenance.rs` | 183 | <= 205 | <= 800 |

`commits: 0`; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; no staged changes (`git diff --cached --name-only` empty); all edits uncommitted in the working tree. Pre-existing uncommitted Phase 10/11 modifications in other feature files were left untouched.

## [Build/check]

All commands run from `packages/desktop` cwd (macOS bash/zsh):

| Command | Result |
|---|---|
| `cargo check -p opencode-feature-workspace-registry --offline` | exit 0 (`Finished dev profile ...`) |
| `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | exit 0 (zero diagnostics) |
| `cargo check -p opencode-desktop --offline` | exit 0 (`opencode-desktop (lib) generated 15 warnings` — pre-existing warnings in unrelated files such as `apps/desktop/src/workspace/system/speech.rs`, no errors) |

Static guards:

- `rg -c 'host\.storage_read_json' lib.rs` = 3 (ready read + boot read + new phase_tag==2 read; baseline 2, expected 3).
- `rg -n 'host\.storage_write_json\(' features/workspace-registry/src` = 4 implementation call lines (`lib.rs`, `actions.rs`, `scroll.rs`, `maintenance.rs`); `rg -n 'storage_write_json'` = 5 lines including `host.rs` trait declaration.
- Forbidden tokens (`#[test`, `cfg(test`, `use crate::*`, `#[allow(dead_code)]`, `std::time::Instant`, `SystemTime`, `unwrap(`, `expect(`, `panic!`, `assert!`): zero matches across all six touched files.
- `shasum -a 256 -c $T/p12-verify/protected-baseline.sha256` from `packages/desktop`: exit 0, 23/23 OK.

## [Code audit]

- **`platform_mismatch_entries` semantics:** mirrors `raw_protected_keys` iteration (`value.get("entries").and_then(Value::as_array).into_iter().flatten().filter_map(WorkspaceEntry::from_json)`) then `.filter(|entry| platform_mismatch(&entry.directory, platform)).count()`. Private `platform_mismatch` = `!registrable(directory, platform) && [Win32, Darwin, Linux].into_iter().any(|other| other != platform && registrable(directory, other))`. Structurally invalid records (empty/whitespace/NUL/missing title/non-finite numbers) are dropped by `WorkspaceEntry::from_json`; relative paths, device namespaces and pseudo-UNC (`\\?\`, `\\.\`, server/share with `:`/`?`/`.`) fail `registrable` on every platform and are not counted.
- **Rebuild sites:** `install` (`scope_state.platform_mismatch_entries = platform_mismatch_entries(value, platform)`), `hydrate_scope` ready `0 | 1` arm (`let mismatch = raw.as_ref().map(|value| platform_mismatch_entries(value, platform)).unwrap_or_default();` assigned alongside `raw_protected`), and boot `0` arm (same pattern). `phase_tag == 2` captures `let mismatch = scope_state.platform_mismatch_entries;` without overwrite. Non-persistent / `Waiting` paths leave the `ScopeState::new` default `0`.
- **`phase_tag == 2` flow:** single `registry_mut()` block checks `scopes.get_mut(scope)` (missing -> `return false`), calls `scope_state.sync_scroll()`, clones `Phase::BootedDirty(doc)` as `candidate` (other phase -> `return false`), captures `mismatch`, sets `scope_state.phase = Phase::Ready(candidate.clone())`, returns `(candidate, mismatch)`. Outside the borrow: `if mismatch == 0` does one `host.storage_read_json(STORAGE_NAMESPACE, &key)`, `host.host_platform()`, `let same = stored.as_ref().map(|value| WorkspaceRegistry::from_json_for(value, platform) == candidate).unwrap_or(false);`, and `if !same { host.storage_write_json(STORAGE_NAMESPACE, &key, &candidate.to_json()); }`; `mismatch != 0` performs no read and no write while `Ready` is already promoted. Then `return true;`.
- **Write gates:** see Accomplishments items 2–4. `remove` Locked ADR semantics, orphan definitions (`protected_keys` Definition A, `orphan_expanded_count`, `remove_orphan_expanded_keys`), `apply_change` early return, `notReady` toasts, dialogs, Story variants, locales and UI surfaces are unchanged; zero UI/Toast/i18n additions.
- **Protected surfaces:** SHA-256 baseline captured before edits at `T/p12-verify/protected-baseline.sha256` (`T=/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode`) covering `path.rs`, `host.rs`, `view.rs`, `dialog.rs`, `project.rs`, `row_view.rs`, `availability.rs`, `focus.rs`, `session_cache.rs`, `sessions.rs`, `status.rs`, `time.rs`, `waterline.rs`, `add_open.rs`, `apps/desktop/src/workspace/registry.rs`, `apps/desktop/src/workspace/registry/probe.rs`, Story main/v11, en/zh locales, feature `Cargo.toml`, `Cargo.toml`, `Cargo.lock` — all 23 hashes verified unchanged after edits. `path.rs` (`HostPlatform::current()` / `REG-02`), `from_json_for`/`decode` drop semantics and `Path boundaries` Story expected bytes untouched; `#![forbid(unsafe_code)]` intact; zero new modules, dependencies, tests, or `#[allow]` attributes.
- **Spec-less probe accounting:** this plan authors 0 new edge-probe items and upgrades none; cumulative phase distribution remains 11 (12-02) + 2 (12-03) + 3 (12-04) + 10 (12-05) + 5 (12-07) = 31 with zero drops.

## Files Created/Modified

- `packages/desktop/features/workspace-registry/src/model.rs` — added `platform_mismatch_entries` + private `platform_mismatch` beside `raw_protected_keys`.
- `packages/desktop/features/workspace-registry/src/state.rs` — added memory-only `platform_mismatch_entries: usize` (default 0).
- `packages/desktop/features/workspace-registry/src/lib.rs` — re-exported `platform_mismatch_entries`; rebuild at `install` + ready/boot decode; rewrote `phase_tag == 2` DC-27/EVL-03 flow.
- `packages/desktop/features/workspace-registry/src/actions.rs` — `commit_candidate` Ready write gate on `platform_mismatch_entries == 0`.
- `packages/desktop/features/workspace-registry/src/scroll.rs` — `persist_user_offset` Ready write gate preserving memory update and `doc_changed`.
- `packages/desktop/features/workspace-registry/src/maintenance.rs` — `clean_orphan_expanded` write gate on `!blocked` preserving removal/count.
- External temp (cleaned in 12-07): `T/p12-verify/protected-baseline.sha256`.

## Decisions Made

- Removed the `unreachable!()`-based duplicate match in `phase_tag == 2`; the new clone-and-promote flow handles any non-`BootedDirty` phase with `return false` and also keeps the forbidden-token check clean (`panic!`/`unreachable!` not needed).
- Kept the mismatch value as a local `let mismatch = scope_state.platform_mismatch_entries;` read inside the `registry_mut()` block (matches plan's locked flow), avoiding extra borrowing in `actions.rs`/`scroll.rs`/`maintenance.rs` by reading the field directly at each gate.

## Deviations from Plan

None - plan executed exactly as written.

## Threat Flags

None — no new network endpoints, auth paths, file-access patterns or trust-boundary surface introduced beyond the plan's threat model (T-12-01..T-12-05 mitigated as specified).

## Issues Encountered

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Source freeze complete for 12-03/12-04/12-05 evaluation and acceptance records; 12-02 (ACC-02..05 records) is wave-1 independent.
- Residual boundary to document in `12-EVL-BOOTEDDIRTY.md`: concurrent `Early → Ready` external storage change still faces whole-document overwrite; no field-level merge and no safe-merge claim.
- No further source edits should land on the six touched files before the final clean build / binary SHA-256 capture in 12-05/12-07.

---

## Self-Check: PASSED

- Found: `packages/desktop/features/workspace-registry/src/{model,state,lib,actions,scroll,maintenance}.rs`
- Found: `.planning/phases/12-owner/12-01-SUMMARY.md`
- Commits: 0 (per project AGENTS.md policy, no `git add`/`git commit`; `git diff --cached --name-only` empty; HEAD remains `1d67a967cb51bc663fc967067221d5e117628f5b`). No commit hash to verify.
- Coverage block present with D1/D2 (`human_judgment: true` + rationale each); `gsd-tools query uat.classify-coverage` is not available in the installed gsd-tools version (`Unknown uat subcommand. Available: render-checkpoint`), so block was verified manually against the template's `<coverage_guidance>`.

---
*Phase: 12-owner*
*Completed: 2027-01-02*
