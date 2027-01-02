---
phase: 08-reg-10-row-open
plan: "08"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, availability, gap-closure, CR-01, CR-02, AVL-01, AVL-02, AVL-06]
gap_closure: true
requires:
  - phase: 08-reg-10-row-open (Plan 08-07, Wave 7)
    provides: "Final Phase 8 execution evidence and 08-VERIFICATION.md gaps (CR-01, CR-02, pending_single visibility filter) plus 08-REVIEW.md / 08-UI-REVIEW.md findings"
provides:
  - "CR-02 stale-L re-resolution: fieldless ProbeFailKind::StaleLocation completion, current-epoch stale-L invalidation (AvailabilityEvent::Invalidate, ScopeCycle::Idle(RoundTarget::AllVisible), armed_wake_due = None, ProbeControl::CancelQueued) and same-poll fresh FetchL; stale_l clears on non-empty LResolved in both native and wasm FetchL paths"
  - "CR-01 SingleRows preservation: RoundTarget::SingleRows no longer calls BeginRound; pending pairs flow through the shared ReadyL sync_identity plus EnqueueRow flush preserving other rows' prior availability"
  - "pending_single visibility filter: pending_single.retain against visible_key_set before drained completions, LResolved target construction and ReadyL flush"
  - "Rebuilt Windows desktop binary SHA-256 1a2746ca7883cf4db47443e11132106b0ad240bfef3bc9d1d24a221befa29e64 and full static gate / code-audit evidence (uncommitted, zero git mutations)"
affects:
  - "Re-verification of Phase 8 gaps (CR-01, CR-02, pending_single) and Phase 9 consumption of rendered_sessions_for on this availability runtime"
actuals:
  tokens: 11853
  basis: touched
  tasks: 3
  commits: 0
commits: 0
plan_head_before: cf72f7af77832c575d4f1827f26dc918909bfe75
plan_head_after: cf72f7af77832c575d4f1827f26dc918909bfe75
tech-stack:
  added: []
  patterns:
    - "Fieldless stale-L completion (ProbeFailKind::StaleLocation) drives runtime invalidation and fresh /api/debug/location fetch without URL/path/message payloads"
    - "Single-row availability round merges pending rows through the shared ReadyL sync_identity + EnqueueRow flush instead of BeginRound retain"
    - "Pending single-row enqueue entries are filtered against the current visible key set before any probe target or flush consumes them"
key-files:
  created: []
  modified:
    - packages/desktop/features/workspace-registry/src/availability.rs
    - packages/desktop/apps/desktop/src/workspace/registry/probe.rs
key-decisions:
  - "Removed dead LFailed normalization required making ScopeCycle::LFailed fieldless and dropping the now-unused fetch_exp field so feature clippy -D warnings stays at zero diagnostics (Rule 1 auto-fix; no #[allow(dead_code)] added)"
  - "Real-host synthetic harness not run in this gap closure (optional best-effort); recorded honest not_observed codes instead of claiming runtime observation"
  - "No git mutations or commits per plan prohibitions; all changes left uncommitted with staged diff empty and HEAD unchanged"
patterns-established:
  - "Availability stale-L signal travels as a distinct fieldless ProbeAnswer -> ProbeFailKind::StaleLocation, guarded by exact scope/generation/batch_epoch before invalidation"
  - "Single-row round preservation relies on EnqueueRow's non-pruning merge rather than altering BeginRound's pure retain semantics"
requirements-completed: []
coverage:
  - id: D1
    description: "Full Windows [Build/check] gates: feature cargo check and clippy -D warnings zero diagnostics, desktop check/build, guardrails 14/14, web.ps1 -Check clock marker, PITFALLS section 1.1 manual untracked check, protected 33-file SHA equality, staged diff empty, HEAD unchanged, binary SHA recorded"
    requirement: null
    verification:
      - kind: other
        ref: "Task 1/2/3 verbatim PowerShell 7 automated gates exited 0; availability.rs 510/520 raw lines, probe.rs 460/520 raw lines; guardrails 14/14 passed; web-check OK with no std::time::Instant or SystemTime::now; manual-untracked-check: OK; protected-33 OK; binary SHA 1a2746ca7883cf4db47443e11132106b0ad240bfef3bc9d1d24a221befa29e64"
        status: pass
    human_judgment: false
  - id: D2
    description: "[Code audit] Exact post-edit file:line mapping for CR-02 StaleLocation invalidation/refetch, CR-01 SingleRows no-BeginRound shared EnqueueRow, pending_single visible filter, budgets, forbidden token absence, and protected file byte equality"
    requirement: null
    verification:
      - kind: other
        ref: "Post-edit availability.rs:26,356,373-379,393-403,409-423,424-435; probe.rs:111-119,211-216,218-231,240-245,247-260; BeginRound occurrence count 2; protected 33-file SHA equality OK"
        status: pass
    human_judgment: false
  - id: D3
    description: "[Real-host — synthetic-attendance] Optional stale-L / LFailed+add / pending-remove synthetic host scenarios on rebuilt binary"
    requirement: null
    verification: []
    human_judgment: true
    rationale: "Optional best-effort real-host harness was not run in this gap closure (no retained Gate G harness artifacts after 08-07 cleanup and the synthetic proxy/inspect scenarios were not driven); honest not_observed codes stale_l_scenario_not_observed, add_after_lfailed_not_drivable, pending_removed_not_drivable are recorded. No runtime observation is claimed."
duration: ~12 min
completed: 2026-12-31
status: complete
---

# Phase 08 Plan 08: Gap closure for CR-02 stale-L dead-end, CR-01 SingleRows prior wipe and pending_single visibility Summary

**Closed the three Phase 8 verification gaps in the availability runtime and probe transport: `LocationNotFoundError` now returns a distinct fieldless `ProbeFailKind::StaleLocation` answer that drives runtime invalidation and a fresh `/api/debug/location` fetch, `RoundTarget::SingleRows` no longer calls `BeginRound` and preserves prior row availability through the shared `EnqueueRow` flush, and `pending_single` is filtered against the current visible key set before any probe target is built; all static/build gates and the 33-file protected hash manifest pass with zero git mutations.**

## Performance

- **Duration:** ~12 min
- **Started / Completed:** 2026-12-31 (UTC+08 host session; same-day close-out)
- **Tasks:** 3/3
- **Files modified:** 2 production files (`availability.rs`, `probe.rs`); zero commits (uncommitted by plan prohibition)
- **Actuals (tokens):** `11853` = chars/4 over the two touched source files (`availability.rs` 26218 chars + `probe.rs` 21194 chars = 47412 / 4), `basis: touched`. `commits: 0`, `plan_head_before == plan_head_after == cf72f7af77832c575d4f1827f26dc918909bfe75`.

## Accomplishments

- **D1 `[Build/check]`:** Rebuilt `packages/desktop/target/debug/opencode-desktop.exe` (Node-crypto SHA-256 `1a2746ca7883cf4db47443e11132106b0ad240bfef3bc9d1d24a221befa29e64`); feature `cargo check` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` finished with zero diagnostics; desktop `cargo check`/`build --offline` finished (pre-existing unrelated warnings only); guardrails `14/14 passed`; `web.ps1 -Check` exit 0 with `no std::time::Instant or SystemTime::now`; verbatim PITFALLS section 1.1 manual untracked check `OK`; protected 33-file SHA-256 manifest OK; untracked list exactly the two changed files; staged diff empty; HEAD unchanged.
- **D2 `[Code audit]`:** Exact post-edit file:line mapping proves CR-02 (fieldless `StaleLocation`, exact epoch guard, `Invalidate` + `Idle(AllVisible)` + `armed_wake_due = None` + `CancelQueued`, same-poll fresh `FetchL`, `stale_l` clear on non-empty `LResolved` in native/wasm), CR-01 (`SingleRows` arm contains no `BeginRound`; shared `ReadyL` `sync_identity` + `EnqueueRow` flush preserves other rows) and pending_single visibility (`retain` against `visible_key_set` at poll scope start).
- **D3 (not run, honest boundary):** Optional real-host synthetic harness not driven; fixed `not_observed` codes recorded (`stale_l_scenario_not_observed`, `add_after_lfailed_not_drivable`, `pending_removed_not_drivable`). No real-host, Story, or human-attended evidence is claimed.

## Files Created/Modified

- **Modified** `packages/desktop/features/workspace-registry/src/availability.rs` (510 raw lines / 520 cap): added fieldless `ProbeFailKind::StaleLocation`; rewrote poll row-completion arm; removed redundant `enabled_now` and dead `LFailed` normalization; fieldless `ScopeCycle::LFailed`; added `pending_single.retain` visibility filter; rewrote `LResolved` `AllVisible`/`SingleRows` arms.
- **Modified** `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` (460 raw lines / 520 cap): 3 literal `ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation)` sites (row outcome tracking and native/wasm stale short-circuits); FetchL non-empty `clear_stale_l` preserved.
- **Created (uncommitted)** `.planning/phases/08-reg-10-row-open/08-08-SUMMARY.md` (this file).
- Zero other repository files modified; zero temp `p8-gap*` directories present.

## Task Commits

No commits were created because the plan's binding prohibitions and root `AGENTS.md` forbid every git mutation (`git add`, `git commit`, `git checkout`, `git restore`, `git reset`, `git stash`, `git switch`, `git clean`, `gsd_run query commit`). All changes are left uncommitted; `git diff --cached --name-only` is empty and HEAD stayed `cf72f7af77832c575d4f1827f26dc918909bfe75`.

1. **Task 1: CR-02 add fieldless StaleLocation answer and runtime stale-L invalidation and fresh L refetch** — `—` (not committed by instruction)
2. **Task 2: CR-01 and UI-REVIEW #2 preserve rows in SingleRows round and filter pending_single to visible keys** — `—` (not committed by instruction)
3. **Task 3: Rebuild, static gates, gap code audit, optional isolated real-host verification, and close-out evidence** — `—` (not committed by instruction)

## Decisions Made

- Made `ScopeCycle::LFailed` fieldless and simplified the `fetch_exp` tuple after removing the dead `lb == 0` normalization; without this the now-unread fields fail `clippy --no-deps -- -D warnings` with `dead_code`. No `#[allow(dead_code)]` was added.
- The stale-L invalidation branch deliberately does not set `pending_wake_cancel`; it resets `armed_wake_due` to `None` and lets the same poll's `idle_target` block emit a fresh `ProbeItem::FetchL` with a newly minted batch epoch after the `CancelQueued` batch.
- Each `LFailed` timeout path is left intact except for the fieldless variant shape; `request_added_row` still enters `Idle(RoundTarget::SingleRows)` from `LFailed`.
- Optional real-host synthetic verification was not driven; evidence is kept strictly to `[Build/check]` and `[Code audit]` with explicit `not_observed` codes.

## Deviations from Plan

1. **[Rule 1 - Bug/Compiler warning] `ScopeCycle::LFailed` made fieldless after dead normalization removal.**
   - **Found during:** Task 1 automated gate (first run failed feature clippy).
   - **Issue:** Removing the dead `LFailed` generation/`lb == 0` normalization left `LFailed { generation, batch_epoch }` fields unread; `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` failed with `fields generation and batch_epoch are never read` (`-D dead-code`). `#[allow(dead_code)]` is prohibited by the plan.
   - **Fix:** Changed `ScopeCycle::LFailed { generation: u64, batch_epoch: u64 }` to fieldless `ScopeCycle::LFailed`, updated its three construction/match sites (`request_added_row`, `LResolved` empty result, `FetchingL` timeout) and trimmed the now-unused `batch_epoch` element from the `fetch_exp` tuple.
   - **Files modified:** `packages/desktop/features/workspace-registry/src/availability.rs`.
   - **Verification:** Task 1 automated gate re-run exit 0 (feature check, clippy zero diagnostics, desktop check); Task 2 and Task 3 gates exit 0.
2. **Tooling path:** `gsd_run` was not invoked for any commit/tracking; all shell commands ran via Windows PowerShell 7 from `packages/desktop` (or repo root for read-only git queries). Optional real-host harness not attempted, so no `p8-gap-*` temp directories were created.

**Total deviations:** 1 auto-fixed (Rule 1). **Impact:** Required to satisfy the plan's zero-diagnostic clippy gate without adding an `#[allow]`; removes unused state fields and reduces raw line count (availability.rs 510/520).

## Issues Encountered

- First Task 1 gate run failed feature clippy on `dead_code` for the now-unused `LFailed` fields; resolved via the fieldless variant deviation above and the gate re-run exited 0.
- Feature `cargo check`/`clippy` finished with zero diagnostics. Desktop `cargo check`/`build --offline` and wasm web check print only pre-existing unrelated warnings (e.g. `session-view`, `opencode-plugin-runtime`, `opencode-feature-timeline-extras`, desktop unused imports/dead code in unrelated modules); no warnings touch `availability.rs` or `probe.rs`.
- No auth gates; no blockers.

## User Setup Required

None - no external service configuration required.

## Evidence

### [Build/check]

Commands ran serially from `packages/desktop` in Windows PowerShell 7 (`pwsh`), cargo with `--offline`. Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `cargo fmt`/`rustfmt`, zero git mutations.

- **Task 1 verbatim automated gate:** exit 0. `ProbeFailKind::StaleLocation` present; no `lb == 0`/`enabled_now`; Row completion arm has exact `tag.scope == scope && tag.generation == generation && tag.batch_epoch == sa.machine.batch_epoch` guard and `matches!(answer, ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation))` branch; stale branch has `AvailabilityEvent::Invalidate`, `ScopeCycle::Idle(RoundTarget::AllVisible)`, `armed_wake_due = None`, `ProbeControl::CancelQueued`, no `pending_wake_cancel` and no `AvailabilityEvent::Complete`; probe.rs has at least 3 `StaleLocation` literal sites and `mark_stale_l`/`clear_stale_l`; line counts `availability=510`, `probe=460` (both <= 520); `cargo check -p opencode-feature-workspace-registry --offline` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` finished (zero diagnostics); `cargo check -p opencode-desktop --offline` finished.
- **Task 2 verbatim automated gate:** exit 0. `pending_single.retain(|(k, _)| visible_key_set.contains(k))` present; `AvailabilityEvent::BeginRound {` count exactly 2; `RoundTarget::SingleRows` arm contains no `BeginRound`; `AllVisible` arm uses `rows: visible.clone()` and `pending_single.clear()`; `AvailabilityEvent::EnqueueRow` present; no `let mut target_rows`; `availability.rs` 510 lines; feature check/clippy zero diagnostics; desktop check finished.
- **Task 3 verbatim automated gate:** exit 0 with `protected-33: OK`, `guardrails: 14/14 passed`, `web-check: OK`, PITFALLS section 1.1 output, `task3-gate: ALL OK`.
  - `protected-33: OK` — all 33 protected/Phase 8 SHA-256 hashes match the plan manifest (21 earlier protected files + 12 Phase 8 touched files).
  - `cargo check -p opencode-desktop --offline`, `cargo build -p opencode-desktop --offline` finished; rebuilt `packages/desktop/target/debug/opencode-desktop.exe` SHA-256 `1a2746ca7883cf4db47443e11132106b0ad240bfef3bc9d1d24a221befa29e64` (Node crypto).
  - `pwsh -NoProfile -File scripts/guardrails.ps1` → `14/14 passed`.
  - `pwsh -NoProfile -File scripts/web.ps1 -Check` exit 0, clock marker `no std::time::Instant or SystemTime::now` present.
  - Forbidden path diff (`packages/core`, `packages/server`, `packages/protocol`, `packages/schema`, `packages/tui`, requirement docs, `Cargo.toml`, `Cargo.lock`, `stories/shell/mod.rs`, `stories/order.rs`, `packages/desktop/scripts`) is empty.
  - `git -C <root> diff --cached --name-only` empty; `git -C <root> rev-parse HEAD` = `cf72f7af77832c575d4f1827f26dc918909bfe75`.
  - `git -C <root> ls-files --others --exclude-standard -- packages/desktop` prints exactly:
    - `packages/desktop/apps/desktop/src/workspace/registry/probe.rs`
    - `packages/desktop/features/workspace-registry/src/availability.rs`
  - Verbatim PITFALLS section 1.1 manual untracked check (`.planning/research/PITFALLS.md` lines 1398-1464 piped to `node -` from `packages/desktop`) printed:
    ```
    apps/desktop/src/workspace/registry/probe.rs: 460 raw lines
    features/workspace-registry/src/availability.rs: 510 raw lines
    manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)
    ```
  - Line counts: `availability.rs` 510 raw lines / 520 cap; `probe.rs` 460 raw lines / 520 cap; all touched files <= 800.
  - No `p8-gap*` temp directories remain under `C:/Users/theso/AppData/Local/Temp/opencode` (none were created; harness not run).
- **Real host harness: not run** — optional best-effort verification was not attempted (no retained Gate G harness artifacts after 08-07 cleanup; synthetic proxy/inspect scenarios not driven). No `[Real-host — synthetic-attendance]` claim is made.

### [Code audit]

Static structural evidence only (not runtime proof). Post-edit citations:

- **CR-02 — fieldless `StaleLocation` answer and runtime invalidation/fresh fetch:**
  - `availability.rs:26` — `ProbeFailKind` is fieldless `{ Timeout, Transport, Auth, Forbidden, ServerError, BadBody, StaleLocation, Other }`, `Copy, Debug, PartialEq, Eq`.
  - `availability.rs:393-403` — `ProbeCompletion::Row { tag, key, answer }` arm requires `tag.scope == scope && tag.generation == generation && tag.batch_epoch == sa.machine.batch_epoch` (line 394); on `matches!(answer, ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation))` (line 395) runs `AvailabilityEvent::Invalidate` (line 396), sets `sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible)` (line 397), sets `sa.armed_wake_due = None` (line 398), pushes `ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() }` (line 399), and does not set `pending_wake_cancel` or call `AvailabilityEvent::Complete`; `else if visible_key_set.contains(&key)` (line 400-402) runs `Complete` as before.
  - `availability.rs:418-423` — same-poll `idle_target` block mints `fresh_epoch` and pushes `ProbeItem::FetchL { server, batch_epoch: fresh_epoch }` (`Enabled`) when `Idle(AllVisible)` has visible rows or pending singles, after the stale branch's `CancelQueued` batch.
  - `availability.rs:32-33` / `153-157` — `Complete` maps `ProbeAnswer::Inconclusive(kind)` to `RowAvailability::Inconclusive { kind, last }`, preserving prior `last` for `StaleLocation` fall-through in pure usage.
  - `probe.rs:111-119` — `row_outcome_with_l_tracking` marks `stale_l` and returns `ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation)` before `classify(result)` on `is_location_not_found`; `classify` (lines 69-87) unchanged with tagged 404 `FileNotFoundError` as the sole `Missing` rule (so `LocationNotFoundError` is never `Missing`/`Unavailable`).
  - `probe.rs:218-231` (native) and `247-260` (wasm) — `l.is_empty()` keeps `Inconclusive(ProbeFailKind::Other)` (lines 219-222, 248-251); `is_stale_l(&stale_l, &l)` returns `ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation)` before URL build/HTTP (lines 223-226, 252-255). Three literal `StaleLocation` answer sites total (lines 117, 224, 253).
  - `probe.rs:211-216` and `240-245` — FetchL keeps `if !directories.is_empty() { clear_stale_l(&stale_l); }` before `LResolved` in both native and wasm. `is_location_not_found` (lines 89-94), `mark_stale_l`/`clear_stale_l`/`is_stale_l` (lines 96-109) unchanged.
  - No URLs/paths/WireError messages stored or logged; `ProbeFailKind::StaleLocation` is fieldless and `Copy`; `ProbeBatch`/`ProbeItem`/`ProbeCompletion` have no new `Debug`/`Clone`.
- **CR-01 — `SingleRows` preserves prior availability:**
  - `availability.rs:377-379` — `RoundTarget::SingleRows` arm only sets `ScopeCycle::Idle(RoundTarget::AllVisible)` when `sa.pending_single.is_empty()`; contains no `BeginRound` call.
  - `availability.rs:424-435` — shared `ReadyL` flush runs `sa.machine.sync_identity(&scope, rg, rb)` when `batch_epoch`/`generation` differ (lines 428-430) and emits `AvailabilityEvent::EnqueueRow { key, directory, now }` per pending pair (lines 431-434); `EnqueueRow` (`availability.rs:137-147`) only touches pending keys and never prunes other `machine.rows` entries, so `BeginRound`'s `state.rows.retain` (line 122) never runs for single-row rounds and prior `Unavailable` states survive `LFailed` plus add/restore.
  - `availability.rs:373-376` — `RoundTarget::AllVisible` clears `pending_single` and calls the only runtime `BeginRound` with `rows: visible.clone()`. `AvailabilityEvent::BeginRound {` occurrence count = 2 (enum definition line 82 + this call).
  - `availability.rs:120-127` — pure `BeginRound` retain semantics unchanged; `EnqueueRow`, `request_added_row` (lines 261-271), `request_reconnect_round`, `invalidate_scope_availability`, `seed_availability_for_fixture` unchanged aside from form of LFailed match at line 270.
- **pending_single visibility filter:**
  - `availability.rs:356` — `sa.pending_single.retain(|(k, _)| visible_key_set.contains(k));` executes after the `Fixture` guard and before drained completions, `LResolved` target construction and the shared `ReadyL` flush; removed keys produce no `StartProbe`, no probe request and no machine row.
- **Budgets / invariants:**
  - `availability.rs` 510 raw lines (<= 520), `probe.rs` 460 raw lines (<= 520); no new modules/files; untracked list under `packages/desktop` is exactly the two files above.
  - Zero forbidden tokens (`#[test`, `cfg(test`, `use crate::*`, `allow(dead_code)`, `std::time::Instant`, `SystemTime`) in both changed files (Task 3 gate scan).
  - Protected 33-file SHA-256 manifest equality verified (`protected-33: OK`); other Phase 8 production/locale/Story/Cargo files byte-identical; forbidden/staged diffs empty; HEAD constant `cf72f7af77832c575d4f1827f26dc918909bfe75`.
  - `ScopeCycle::LFailed` is now fieldless (see Deviation 1); `LFailed` timeout block (lines 410-417) still emits `CancelQueued` and clears `pending_single`.
- **not_observed codes (honest boundary):** `stale_l_scenario_not_observed`, `add_after_lfailed_not_drivable`, `pending_removed_not_drivable` — none of the optional synthetic real-host scenarios were driven; code-audit/build evidence is not upgraded to real-host, Story, or human-attended evidence.

## Next Phase Readiness

- Phase 8 gap closures CR-02, CR-01 and the `pending_single` visibility filter are implemented in code and pass all static/build/audit gates on the rebuilt binary; verifier should re-run Phase 8 verification against these exact file:line changes.
- Phase 9 can consume `rendered_sessions_for` on this availability runtime; human-attended visual/theme/RTL/narrow/UIA acceptance and the AVL-11 keyboard/drag/rename runtime rows remain pending manual/human-attended as recorded in 08-VERIFICATION.md.

## Self-Check

- Created file `.planning/phases/08-reg-10-row-open/08-08-SUMMARY.md` exists on disk (written via Write tool after all three automated gates exited 0).
- Modified files `packages/desktop/features/workspace-registry/src/availability.rs` and `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` exist; line counts 510/460; rebuilt binary `packages/desktop/target/debug/opencode-desktop.exe` exists with recorded SHA-256.
- All three verbatim Task automated gates exited 0; zero commits; staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75` unchanged; zero other repository files modified; no `p8-gap*` temp dirs remain.

## Self-Check: PASSED
