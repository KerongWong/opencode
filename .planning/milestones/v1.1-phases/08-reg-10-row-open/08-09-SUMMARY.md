---
phase: 08-reg-10-row-open
plan: "09"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, availability, gap-closure, AVL-03, WR-01, WR-02]
gap_closure: true
requires:
  - phase: 08-reg-10-row-open (Plan 08-08, Wave 8)
    provides: "CR-02 stale-L invalidation/fresh FetchL, CR-01 SingleRows no-BeginRound EnqueueRow flush, pending_single visibility filter, rebuilt binary 1a2746ca..., static gate and code-audit evidence"
  - phase: 08-reg-10-row-open (08-VERIFICATION.md AVL-03 failed truth and 08-08-REVIEW.md)
    provides: "AVL-03 missing cross-scope LResolved discard gap; WR-01 pool stale_l scope key/clearing; WR-02 empty-pending SingleRows idle escalation"
provides:
  - "AVL-03: ProbeItem::FetchL and ProbeCompletion::LResolved carry originating scope: ServerScope and generation: u64 alongside batch_epoch; poll accepts an LResolved only when c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch before any cycle/machine/batch mutation; identity propagated through JobKind::FetchL, fallback_for_item, native/wasm execute, and run_work fallback/JobSpec; all four LResolved sites tagged"
  - "WR-01: pool stale_l is Option<(ServerScope, String)> across all eight type occurrences; is_stale_l/mark_stale_l/row_outcome_with_l_tracking are scope-aware using tag.scope; clear_stale_l(&sh.stale_l) runs on Disabled, CancelQueued, Enabled FetchL enqueue, and close_window in addition to non-empty LResolved clears in both native and wasm paths"
  - "WR-02: empty-pending RoundTarget::SingleRows sets ScopeCycle::Idle(RoundTarget::SingleRows) and the idle start gate starts AllVisible only when visible is non-empty while still starting SingleRows for non-empty pending_single"
  - "Rebuilt Windows desktop binary SHA-256 9b3a0225cdef9bbc64e9649b8d818f3e6cc1b949a942910db930a5872c9d8366 and full static gate / gap code-audit evidence (uncommitted, zero git mutations)"
affects:
  - "Re-verification of Phase 8 gaps (AVL-03 stale cross-scope LResolved, WR-01 stale_l scope key/clear, WR-02 empty-pending SingleRows) and Phase 9 consumption of the availability runtime"
actuals:
  tokens: 12087
  basis: touched
  tasks: 3
  commits: 0
commits: 0
plan_head_before: cf72f7af77832c575d4f1827f26dc918909bfe75
plan_head_after: cf72f7af77832c575d4f1827f26dc918909bfe75
tech-stack:
  added: []
  patterns:
    - "Cross-scope FetchL/LResolved identity travels as scope + generation + batch_epoch and is validated at the poll boundary before any cycle, machine, batch, or slot mutation"
    - "Pool-shared stale-L marker is keyed by (ServerScope, l) and cleared on CancelQueued, Disabled, Enabled FetchL enqueue, non-empty LResolved, and close_window"
    - "Idle start gate distinguishes AllVisible (requires non-empty visible rows) from SingleRows (requires non-empty pending_single) so an emptied SingleRows round never escalates to a full-table probe round"
key-files:
  created: []
  modified:
    - packages/desktop/features/workspace-registry/src/availability.rs
    - packages/desktop/apps/desktop/src/workspace/registry/probe.rs
key-decisions:
  - "ProbeItem::FetchL / ProbeCompletion::LResolved carry originating scope + generation + batch_epoch; poll accepts only c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch and a rejected completion has zero state effect"
  - "stale_l stored as Option<(ServerScope, String)> (no type alias) and compared by scope and l; cleared on Disabled, CancelQueued, Enabled FetchL enqueue and close_window"
  - "Empty-pending SingleRows idles as Idle(RoundTarget::SingleRows); idle gate split AllVisible/visible and pending_single conditions"
  - "WR-03 and IN-01..IN-04 explicitly deferred without code edits to keep the gap closure minimal and confined to availability.rs and probe.rs"
  - "Optional real-host synthetic harness not run; honest fixed not_observed codes recorded instead of claiming runtime observation"
  - "No git mutations or commits per plan prohibitions; all changes left uncommitted with staged diff empty and HEAD unchanged"
patterns-established:
  - "Stale completions crossing the WorkspaceRegistryHost bridge are discarded by identity tag (scope, generation, batch_epoch) before touching ScopeCycle, machine, or batches"
  - "Adapter pool shared markers are scoped and cleared at every round boundary (enqueue, cancel, disable, window close) so same-string l from another scope cannot short-circuit row probes"
requirements-completed: []
coverage:
  - id: D1
    description: "Full Windows [Build/check] gates: feature cargo check and clippy -D warnings zero diagnostics, desktop check/build, guardrails 14/14, web.ps1 -Check clock marker, verbatim PITFALLS section 1.1 manual untracked check, protected 33-file SHA equality, staged diff empty, HEAD unchanged, binary SHA recorded"
    requirement: null
    verification:
      - kind: other
        ref: "Task 1/2/3 automated gates exited 0 (Task 3 gate rerun with only the local `$t` loop variable renamed to `$mv` to avoid PowerShell case-insensitive collision with `$T`; see Deviations); availability.rs 510/520 raw lines, probe.rs 464/520 raw lines; guardrails: ok (14/14 passed); web clock: 2091 files in 60 crates, no std::time::Instant or SystemTime::now; manual-untracked-check: OK; protected 33-file SHA-256 manifest matched; binary SHA 9b3a0225cdef9bbc64e9649b8d818f3e6cc1b949a942910db930a5872c9d8366"
        status: pass
    human_judgment: false
  - id: D2
    description: "[Code audit] Exact post-edit file:line mapping for AVL-03 scope/generation-tagged FetchL/LResolved and poll guard, WR-01 scope-keyed stale_l and clear sites, WR-02 SingleRows idle target/gate, regression invariants, budgets, forbidden token absence, and protected file byte equality"
    requirement: null
    verification:
      - kind: other
        ref: "Post-edit availability.rs:109,114,362,366,378,419,422; probe.rs:15,96-99,101-104,106-109,111-120,153,181,193,202,208,212-217,224,230,237,241-246,253,259,376,383,408-412,463; four tagged LResolved sites; eight Option<(ServerScope, String)> occurrences; clear_stale_l(&sh.stale_l) four sites; three literal StaleLocation sites; BeginRound occurrence count 2; protected 33-file SHA equality OK"
        status: pass
    human_judgment: false
  - id: D3
    description: "[Real-host — synthetic-attendance] Optional cross-scope late LResolved (S4), stale_l scope key/clear (S5), and empty-pending SingleRows (S6) synthetic host scenarios on rebuilt binary"
    requirement: null
    verification: []
    human_judgment: true
    rationale: "Optional best-effort real-host harness was not run in this gap closure (no retained Gate G harness/sandbox artifacts and the synthetic proxy/inspect scenarios were not driven); honest fixed not_observed codes cross_scope_stale_lresolved_not_drivable, stale_l_scope_key_not_drivable, empty_single_rows_round_not_drivable and prior codes stale_l_scenario_not_observed, add_after_lfailed_not_drivable, pending_removed_not_drivable are recorded. No runtime observation is claimed."
duration: ~15 min
completed: 2026-12-31
status: complete
---

# Phase 08 Plan 09: Gap closure for AVL-03 cross-scope stale LResolved, WR-01 scope-keyed stale_l and WR-02 empty-pending SingleRows Summary

**Closed the Phase 8 AVL-03 verification blocker and the two directly related 08-08-REVIEW warnings in the same two files: `FetchL` requests and `LResolved` completions now carry originating `scope` + `generation` + `batch_epoch` and `poll` rejects any completion whose scope/generation/cycle-generation/epoch does not all match with zero state effect; pool `stale_l` is keyed by `(ServerScope, l)` and cleared on CancelQueued/Disabled/Enabled FetchL/close; an emptied `RoundTarget::SingleRows` round stays `Idle(SingleRows)` instead of escalating to a full `AllVisible` fetch round; all static/build gates, protected 33-file hashes, line budgets and zero-git constraints pass.**

## Performance

- **Duration:** ~15 min
- **Started / Completed:** 2026-12-31 (UTC+08 host session; same-day close-out)
- **Tasks:** 3/3
- **Files modified:** 2 production files (`availability.rs`, `probe.rs`); zero commits (uncommitted by plan prohibition)
- **Actuals (tokens):** `12087` = chars/4 over the two touched source files (`availability.rs` 26451 chars + `probe.rs` 21898 chars = 48349 / 4), `basis: touched`. `commits: 0`, `plan_head_before == plan_head_after == cf72f7af77832c575d4f1827f26dc918909bfe75`.

## Accomplishments

- **D1 `[Build/check]`:** Rebuilt `packages/desktop/target/debug/opencode-desktop.exe` (Node-crypto SHA-256 `9b3a0225cdef9bbc64e9649b8d818f3e6cc1b949a942910db930a5872c9d8366`); feature `cargo check` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` finished with zero diagnostics; desktop `cargo check`/`build --offline` finished (pre-existing unrelated warnings only); guardrails `14/14 passed`; `web.ps1 -Check` exit 0 with `no std::time::Instant or SystemTime::now`; verbatim PITFALLS section 1.1 manual untracked check `OK`; protected 33-file SHA-256 manifest matched; untracked list exactly the two changed files; staged diff empty; HEAD unchanged.
- **D2 `[Code audit]`:** Exact post-edit file:line mapping proves AVL-03 (tagged `FetchL`/`LResolved` in both files, four tagged probe.rs constructions, four-term poll guard before any mutation, idle FetchL carries `scope.clone()` + `generation`), WR-01 (eight scoped `stale_l` type occurrences, scope+l comparison, `tag.scope` passed in native/wasm, four `clear_stale_l(&sh.stale_l)` sites plus two non-empty LResolved clears), WR-02 (`SingleRows` empty-pending `Idle(RoundTarget::SingleRows)`, split idle gate), and regression invariants (CR-02/CR-01/pending_single/BeginRound count 2/tagged-404/zero writes).
- **D3 (not run, honest boundary):** Optional real-host synthetic harness not driven; fixed `not_observed` codes recorded (`cross_scope_stale_lresolved_not_drivable`, `stale_l_scope_key_not_drivable`, `empty_single_rows_round_not_drivable`, `stale_l_scenario_not_observed`, `add_after_lfailed_not_drivable`, `pending_removed_not_drivable`). No real-host, Story, or human-attended evidence is claimed.

## Files Created/Modified

- **Modified** `packages/desktop/features/workspace-registry/src/availability.rs` (510 raw lines / 520 cap): `ProbeItem::FetchL` and `ProbeCompletion::LResolved` carry `scope: ServerScope` + `generation: u64`; `poll` LResolved arm destructures `c_scope`/`r_gen` and requires `c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch`; idle FetchL pushed with `scope: scope.clone(), generation, batch_epoch: fresh_epoch`; empty-pending `SingleRows` sets `ScopeCycle::Idle(RoundTarget::SingleRows)`; idle start gate splits `AllVisible` visible/non-empty and `pending_single` non-empty.
- **Modified** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` (464 raw lines / 520 cap): `ServerScope` imported; `JobKind::FetchL` and all four `ProbeCompletion::LResolved` constructions tagged; `run_work` FetchL destructure/JobSpec carry `scope`/`generation`/`batch_epoch`; `stale_l` is `Arc<Mutex<Option<(ServerScope, String)>>>` at all eight occurrences; scope-aware `is_stale_l`/`mark_stale_l`/`row_outcome_with_l_tracking`; `clear_stale_l(&sh.stale_l)` added to `Disabled`, `CancelQueued`, and `Enabled` FetchL arm (close_window and non-empty LResolved clears preserved).
- **Created (uncommitted)** `.planning/phases/08-reg-10-row-open/08-09-SUMMARY.md` (this file).
- Zero other repository files modified; zero temp `p8-gap-09*` directories present.

## Task Commits

No commits were created because the plan's binding prohibitions and root `AGENTS.md` forbid every git mutation (`git add`, `git commit`, `git checkout`, `git restore`, `git reset`, `git stash`, `git switch`, `git clean`, `gsd_run query commit`). All changes are left uncommitted; `git diff --cached --name-only` is empty and HEAD stayed `cf72f7af77832c575d4f1827f26dc918909bfe75`.

1. **Task 1: AVL-03 tag FetchL/LResolved with originating scope and generation and validate in poll** — `—` (not committed by instruction)
2. **Task 2: WR-01 and WR-02 scope-key stale_l with cancel/disable/fetch clearing; empty-pending SingleRows stays idle** — `—` (not committed by instruction)
3. **Task 3: Rebuild, static gates, gap code audit, optional isolated real-host verification, and close-out evidence** — `—` (not committed by instruction)

## Decisions Made

- Tagged `FetchL`/`LResolved` with originating `scope` + `generation` + `batch_epoch` and validated all four terms at the `poll` boundary, rather than switching to a process-global epoch, matching the plan and keeping the bridge DTO field set minimal.
- `stale_l` stores `Option<(ServerScope, String)>` directly (no type alias) and compares scope and `l`; `clear_stale_l` runs at round boundaries (`Disabled`, `CancelQueued`, `Enabled` FetchL enqueue) and window close, with non-empty `LResolved` clears unchanged in native/wasm.
- Empty-pending `SingleRows` idles as `Idle(RoundTarget::SingleRows)` and the idle gate only starts `AllVisible` when visible rows exist; `request_added_row` still starts a single-row fetch when `pending_single` is non-empty.
- WR-03 (`state.rs` `open_keys` using `HostPlatform::current()`) and IN-01..IN-04 remain explicitly deferred with rationale; no code is changed for them to keep this gap closure confined to `availability.rs` and `probe.rs`.
- Optional real-host synthetic verification was not driven; evidence stays strictly `[Build/check]` and `[Code audit]` with explicit `not_observed` codes.

## Deviations from Plan

1. **[Rule 1 - Verifier script tooling] Task 3 gate `$t`/`$T` PowerShell variable collision.**
   - **Found during:** Task 3 automated gate first run.
   - **Issue:** The plan's verbatim Task 3 gate defines `$T='C:/Users/theso/AppData/Local/Temp/opencode'`, then later `foreach($m in $ms){ $t=$m.Value; ... }`; PowerShell variables are case-insensitive, so `$t` overwrote `$T` with the matched `ProbeCompletion::LResolved { ... }` text and the final `Get-ChildItem -LiteralPath $T -Directory` failed with `Cannot find parameter matching 'Directory'`. Every preceding check in that run (structural assertions, protected 33-file hashes, feature check/clippy, desktop check/build, guardrails 14/14, web.ps1 -Check, forbidden/staged diffs, HEAD, PITFALLS section 1.1, untracked list) had already passed.
   - **Fix:** Re-ran the identical Task 3 gate with only the `foreach` loop variable renamed `$t` → `$mv`; no other change to any check; the gate exited 0 (`TASK3-GATE-OK`).
   - **Files modified:** none (verifier-only tooling fix); no source change involved.
   - **Verification:** Re-run exited 0; Task 1 and Task 2 gates ran verbatim and exited 0.
2. **Tooling path:** No `gsd_run`, no git mutations, no STATE/ROADMAP/REQUIREMENTS updates, no `cargo test`/`bun test`/`cargo fmt`/`rustfmt`. Optional real-host harness not attempted, so no `p8-gap-09*` temp directories were created.

**Total deviations:** 1 tooling-only (no source impact). **Impact:** None on code, budgets, or gates; all source changes match the plan's edits exactly.

## Issues Encountered

- Task 3 gate first run failed only on the `$t`/`$T` collision described above; resolved by renaming the loop variable and re-running the same gate to exit 0.
- Feature `cargo check`/`clippy` finished with zero diagnostics. Desktop `cargo check`/`build --offline` and wasm web check print only pre-existing unrelated warnings (e.g. `session-view`, `opencode-plugin-runtime`, `opencode-feature-timeline-extras`, desktop unused imports/dead code in unrelated modules); no warnings touch `availability.rs` or `probe.rs`.
- No auth gates; no blockers.

## User Setup Required

None - no external service configuration required.

## Evidence

### [Build/check]

Commands ran serially from `packages/desktop` in Windows PowerShell 7 (`pwsh`), cargo with `--offline`. Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `cargo fmt`/`rustfmt`, zero git mutations.

- **Task 1 verbatim automated gate:** exit 0. `availability.rs` `ProbeItem::FetchL` and `ProbeCompletion::LResolved` carry `scope: ServerScope` + `generation: u64` + `batch_epoch: u64`; no untagged `LResolved { batch_epoch`; LResolved arm destructures `scope: c_scope` and the guard `c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch` is present; idle FetchL item `{ server: server.clone(), scope: scope.clone(), generation, batch_epoch: fresh_epoch }`; probe.rs imports `{ServerKey, ServerScope}`, `JobKind::FetchL { scope: ServerScope, generation: u64, batch_epoch: u64 }` present, exactly 4 tagged `LResolved` constructions, run_work FetchL destructure and JobSpec carry identity; line counts `availability=510`, `probe=464` (both <= 520); no forbidden tokens; `cargo check -p opencode-feature-workspace-registry --offline` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` finished (zero diagnostics); `cargo check -p opencode-desktop --offline` finished.
- **Task 2 verbatim automated gate:** exit 0. `RoundTarget::SingleRows` arm contains `ScopeCycle::Idle(RoundTarget::SingleRows)` and no `ScopeCycle::Idle(RoundTarget::AllVisible)`; idle gate matches `if let Some(target) = idle_target && ready && ((matches!(target, RoundTarget::AllVisible) && !visible.is_empty()) || !sa.pending_single.is_empty())`; probe.rs has 8 `Option<(ServerScope, String)>` occurrences; `is_stale_l`/`mark_stale_l`/`row_outcome_with_l_tracking` take `scope: &ServerScope`; `s == scope && v.as_str() == l` and `*guard = Some((scope.clone(), l.to_owned()))` present; two `is_stale_l(&stale_l, &tag.scope, &l)` and two `row_outcome_with_l_tracking(&tag.scope, &l, res, &stale_l)` calls; no unscoped `is_stale_l(&stale_l, &l)` remains; four `clear_stale_l(&sh.stale_l)` sites with Disabled, CancelQueued and Enabled FetchL arm each containing its clear; two non-empty `LResolved` `clear_stale_l(&stale_l)` sites; line counts `availability=510`, `probe=464`; no forbidden tokens; feature check/clippy zero diagnostics; desktop check finished.
- **Task 3 automated gate (rerun with `$t`→`$mv` loop-variable fix; see Deviations):** exit 0, `TASK3-GATE-OK`.
  - All structural assertions passed: identity tags, origin guard, idle FetchL identity, SingleRows idle target, idle gate split, `pending_single.retain(|(k, _)| visible_key_set.contains(k))`, `AvailabilityEvent::BeginRound {` count exactly 2 with no `BeginRound` in SingleRows arm, no dead `lb == 0`/`enabled_now`, exactly 4 tagged probe.rs `LResolved` constructions, `JobKind::FetchL` identity, >= 8 scoped `stale_l` occurrences, `s == scope && v.as_str() == l`, no unscoped `is_stale_l` call, >= 4 `clear_stale_l(&sh.stale_l)` sites, >= 3 probe `StaleLocation` literal sites, FetchL non-empty `clear_stale_l(&stale_l)` present, no forbidden write tokens (`apply_change|set_expanded|to_json|storage_write_json|storage_read_json|adopt_directory`) in either file, no forbidden tokens (`#[test`, `cfg(test`, `use crate::*`, `allow(dead_code)`, `std::time::Instant`, `SystemTime`) in either file.
  - Protected 33-file SHA-256 manifest: all 33 hashes matched exactly (earlier protected files + Phase 8 touched files; manifest count 33).
  - `cargo check -p opencode-feature-workspace-registry --offline` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` finished with zero diagnostics; `cargo check -p opencode-desktop --offline` and `cargo build -p opencode-desktop --offline` finished; rebuilt `packages/desktop/target/debug/opencode-desktop.exe` Node-crypto SHA-256 `9b3a0225cdef9bbc64e9649b8d818f3e6cc1b949a942910db930a5872c9d8366` (256482304 bytes).
  - `pwsh -NoProfile -File scripts/guardrails.ps1` → `guardrails: ok (14/14 passed in 1.6s)` (exit 0).
  - `pwsh -NoProfile -File scripts/web.ps1 -Check` exit 0 → `web clock: 2091 files in 60 crates, no std::time::Instant or SystemTime::now`.
  - Forbidden path diff (`packages/core`, `packages/server`, `packages/protocol`, `packages/schema`, `packages/tui`, requirement docs, `Cargo.toml`, `Cargo.lock`, `stories/shell/mod.rs`, `stories/order.rs`, `packages/desktop/scripts`) is empty.
  - `git -C <root> diff --cached --name-only` empty; `git -C <root> rev-parse HEAD` = `cf72f7af77832c575d4f1827f26dc918909bfe75`.
  - `git -C <root> ls-files --others --exclude-standard -- packages/desktop` prints exactly:
    - `packages/desktop/apps/desktop/src/workspace/registry/probe.rs`
    - `packages/desktop/features/workspace-registry/src/availability.rs`
  - Verbatim PITFALLS section 1.1 manual untracked check (`.planning/research/PITFALLS.md` lines 1398-1464 piped to `node -` from `packages/desktop`) printed:
    ```
    apps/desktop/src/workspace/registry/probe.rs: 464 raw lines
    features/workspace-registry/src/availability.rs: 510 raw lines
    manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)
    ```
  - Line counts: `availability.rs` 510 raw lines / 520 cap; `probe.rs` 464 raw lines / 520 cap.
  - No `p8-gap-09*` temp directories under `C:/Users/theso/AppData/Local/Temp/opencode` (count 0; harness not run).
- **Real host harness: not run** — optional best-effort verification was not attempted (no retained Gate G harness/sandbox artifacts; synthetic proxy/inspect scenarios not driven). No `[Real-host — synthetic-attendance]` heading or claim is made.

### [Code audit]

Static structural evidence only (not runtime proof). Post-edit citations:

- **AVL-03 — scope/generation-tagged FetchL/LResolved and poll validation:**
  - `availability.rs:109` — `ProbeItem::FetchL { server: ServerKey, scope: ServerScope, generation: u64, batch_epoch: u64 },`.
  - `availability.rs:114` — `ProbeCompletion::LResolved { scope: ServerScope, generation: u64, batch_epoch: u64, directories: Vec<String> },`; no untagged `LResolved { batch_epoch` remains.
  - `availability.rs:362` — `ProbeCompletion::LResolved { scope: c_scope, generation: r_gen, batch_epoch, directories } =>`.
  - `availability.rs:366` — guard `if let Some((c_gen, cur_epoch, target, _deadline)) = cur_fetch && c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch {` before any `sa.cycle` mutation or `BeginRound`/`EnqueueRow`/`host_batches` push; a rejected completion falls through with zero mutation.
  - `availability.rs:422` — idle path pushes `ProbeItem::FetchL { server: server.clone(), scope: scope.clone(), generation, batch_epoch: fresh_epoch }`.
  - `probe.rs:15` — `use opencode_kit::servers::{ServerKey, ServerScope};`.
  - `probe.rs:153` — `fallback_for_item` FetchL arm destructures `{ scope, generation, batch_epoch, .. }` and returns tagged `LResolved` site #1.
  - `probe.rs:181` — `enum JobKind { FetchL { scope: ServerScope, generation: u64, batch_epoch: u64 }, Row { ... } }`.
  - `probe.rs:212-217` (native) and `241-246` (wasm) — `JobKind::FetchL { scope, generation, batch_epoch }` arms finish tagged `LResolved` sites #2/#3; existing `directories` sort/dedup/retain and `if !directories.is_empty() { clear_stale_l(&stale_l); }` lines (216, 245) unchanged.
  - `probe.rs:408-412` — `run_work` `ProbeItem::FetchL { server: server_key, scope, generation, batch_epoch }`, fallback tagged `LResolved` site #4 (410), `JobSpec { server, kind: JobKind::FetchL { scope, generation, batch_epoch }, queue_epoch: epoch, fallback }` (412).
  - Exactly four `ProbeCompletion::LResolved { ... }` constructions in probe.rs, each carrying `scope`, `generation`, `batch_epoch`. `ProbeBatch`/`ProbeItem`/`ProbeCompletion` add no `Debug`/`Clone` derives or path/URL payloads; only `ServerScope`/`u64` identity markers travel.
  - Rejection effect: a completion failing the 366 guard skips lines 367-390 entirely; it does not mutate `sa.cycle`, `sa.machine`, `host_batches` or `pending_single`. Scope B's own `LResolved` still matches because its scope/generation/`fresh_epoch` equals B's active scope/generation/`FetchingL` batch epoch.
- **WR-01 — scope-keyed `stale_l` and clearing:**
  - `probe.rs:96-99` — `is_stale_l(stale_l: &Arc<Mutex<Option<(ServerScope, String)>>>, scope: &ServerScope, l: &str)` returning `stale.as_ref().is_some_and(|(s, v)| s == scope && v.as_str() == l)`.
  - `probe.rs:101-104` — `mark_stale_l(... scope: &ServerScope, l: &str)` storing `*guard = Some((scope.clone(), l.to_owned()));`.
  - `probe.rs:106-109` — `clear_stale_l` with scoped type.
  - `probe.rs:111-120` — `row_outcome_with_l_tracking(scope: &ServerScope, l: &str, result, stale_l: &Arc<Mutex<Option<(ServerScope, String)>>>)` calling `mark_stale_l(stale_l, scope, l)` before returning fieldless `ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation)`.
  - Eight `Option<(ServerScope, String)>` occurrences: lines 96, 101, 106, 115, 193 (native `PoolShared`), 202 (wasm `PoolShared`), 208 (`execute_native_job`), 237 (`execute_wasm_job`); no type alias introduced.
  - `probe.rs:224` / `230` (native) and `253` / `259` (wasm) — `is_stale_l(&stale_l, &tag.scope, &l)` and `row_outcome_with_l_tracking(&tag.scope, &l, res, &stale_l)`; no unscoped `is_stale_l(&stale_l, &l)` remains.
  - `clear_stale_l(&sh.stale_l)` sites: line 376 (`Disabled`, after state lock update), line 383 (`CancelQueued`, after state lock update), line 409 (start of `Enabled` FetchL arm before `probe_client`/fallback/JobSpec), line 463 (`close_window`, preserved). Non-empty `LResolved` clears preserved at lines 216 and 245. Three literal `ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation)` sites at lines 118, 225, 254.
- **WR-02 — empty-pending `SingleRows` idle and idle gate:**
  - `availability.rs:377-379` — `RoundTarget::SingleRows => { if sa.pending_single.is_empty() { sa.cycle = ScopeCycle::Idle(RoundTarget::SingleRows); } }` (no `Idle(RoundTarget::AllVisible)` in the arm).
  - `availability.rs:419` — `if let Some(target) = idle_target && ready && ((matches!(target, RoundTarget::AllVisible) && !visible.is_empty()) || !sa.pending_single.is_empty()) {`; body lines 420-423 unchanged (mint `fresh_epoch`, set `FetchingL`, push tagged `FetchL`).
  - `request_added_row` (`availability.rs:261-271`) still sets `Idle(RoundTarget::SingleRows)` from `LFailed`; `request_reconnect_round` (255-258), `invalidate_scope_availability` (249-253), shared `ReadyL` flush (424-435) and pure `availability_step` unchanged.
- **Regression invariants:**
  - `probe.rs:78` — `classify` still maps only `WireKind::Status { status: 404, tag } if tag == Some("FileNotFoundError")` to `Missing`; `LocationNotFoundError` never classified `Missing`/`Unavailable`. `ProbeFailKind` (`availability.rs:26`) still fieldless incl. `StaleLocation`.
  - CR-02: row completion guard `tag.scope == scope && tag.generation == generation && tag.batch_epoch == sa.machine.batch_epoch` at `availability.rs:394`; stale-L invalidation branch at lines 395-399 (`Invalidate`, `Idle(AllVisible)`, `armed_wake_due = None`, `CancelQueued`) unchanged; same-poll fresh FetchL via lines 418-423.
  - CR-01: `RoundTarget::SingleRows` arm contains no `BeginRound`; shared `ReadyL` `sync_identity`/`EnqueueRow` flush at `availability.rs:424-435` unchanged; `AvailabilityEvent::BeginRound {` occurrence count = 2 (enum definition + `AllVisible` runtime call at line 375); `pending_single.retain(|(k, _)| visible_key_set.contains(k))` at line 356.
  - `availability.rs`/`probe.rs` contain zero `apply_change`/`set_expanded`/`to_json`/`storage_write_json`/`storage_read_json`/`adopt_directory`; poll has one `registry_mut` gated by `pixel_changed`; zero forbidden tokens (`#[test`/`cfg(test`/`use crate::*`/`allow(dead_code)`/`std::time::Instant`/`SystemTime`).
- **Budgets / scope:** `availability.rs` 510 raw lines and `probe.rs` 464 raw lines (both <= 520); protected 33-file SHA-256 manifest matched; zero new modules/files (untracked list exactly two); no locale/Cargo/Story diff; `git diff --cached --name-only` empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- **Explicit deferrals (no code change):**
  - WR-03 (`State::open_keys` using `HostPlatform::current()` in `state.rs`, callers in `sessions.rs` using `host.host_platform()`) deferred: outside this two-file minimal gap closure; currently equivalent per `registry.rs` platform handling as recorded in 08-08-REVIEW.md.
  - IN-01 (duplicate `Fixture` guard / redundant `ready` re-check), IN-02 (added-row probe uses raw caller spelling), IN-03 (inconsistent `ProbeFailKind` for empty-`l`/fallback paths), IN-04 (stale-L branch can leave armed `PROBE_WAKE_KEY` when no rows visible) all remain deferred with no code edits.
- **not_observed codes (honest boundary):** `cross_scope_stale_lresolved_not_drivable`, `stale_l_scope_key_not_drivable`, `empty_single_rows_round_not_drivable`, `stale_l_scenario_not_observed`, `add_after_lfailed_not_drivable`, `pending_removed_not_drivable` — none of the optional synthetic real-host scenarios were driven; code-audit/build evidence is not upgraded to real-host, Story, or human-attended evidence.

## Next Phase Readiness

- AVL-03, WR-01 and WR-02 gap closures are implemented in code and pass all static/build/audit gates on the rebuilt binary; verifier should re-run Phase 8 verification against these exact file:line changes (including the 08-VERIFICATION.md AVL-03 failed truth items).
- Phase 9 can consume the availability runtime; WR-03 and IN-01..IN-04 remain deferred and open for a future bounded change, and human-attended visual/keyboard/runtime acceptance remains pending as recorded in 08-VERIFICATION.md.

## Self-Check

- Created file `.planning/phases/08-reg-10-row-open/08-09-SUMMARY.md` exists on disk (written via Write tool after all three automated gates exited 0; Task 3 gate rerun with the `$t`→`$mv` loop-variable fix documented in Deviations).
- Modified files `packages/desktop/features/workspace-registry/src/availability.rs` and `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` exist; line counts 510/464; rebuilt binary `packages/desktop/target/debug/opencode-desktop.exe` exists with recorded SHA-256.
- All three Task automated gates exited 0 (Task 1 and Task 2 verbatim; Task 3 identical except the `$t` loop-variable rename); zero commits; staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75` unchanged; zero other repository files modified; no `p8-gap-09*` temp dirs remain.

## Self-Check: PASSED
