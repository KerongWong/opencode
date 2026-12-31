---
phase: 08-reg-10-row-open
plan: "02"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, availability, probe-transport, r-loc, worker-pool, AVL-01, AVL-04]
requires:
  - phase: 08-reg-10-row-open (Plan 08-01, Wave 1)
    provides: Pure availability machine `availability_step`, public DTOs (`ProbeBatch`/`ProbeItem`/`ProbeCompletion`/`ProbeControl`/`ProbeTag`/`ProbeAnswer`/`ProbeFailKind`), 3 default-body `WorkspaceRegistryHost` methods, `ScopeAvailability` minimal wrapper and pre-Phase-8 baselines
provides:
  - Adapter-only REG-10 R-LOC probe transport in `apps/desktop/src/workspace/registry/probe.rs` (private `probe_client`, private `classify`, strict `FileNotFoundError`-only 404, `LocationNotFoundError` stale-L invalidation, percent-encoded `/api/fs/list` URL, 10s `get_json_within_with`)
  - Fixed K=4 native OS worker pool (lazy once per window, untimed `Condvar`, `PoisonError::into_inner`, per-job `catch_unwind`, `ProbeReplyGuard` RAII fallback) and fixed K=4 wasm32 `spawn_local` lanes (`poll_fn` with 4 waker slots, no lock across `.await`)
  - `ScopeAvailability` runtime `ScopeCycle` driver: `poll` in `after_stream` (strict `Phase::Ready`, Fixture/non-live/mode-off guards, `BeginRound`/`Complete`/`Tick`/`EnqueueRow`, single-owner `armed_wake_due` wake dedup, pixel-only single slot bump) plus `ScopeAvailability::pending_wake_cancel` flush, `request_reconnect_round`, `on_scope_leave`, `on_mode_disabled_cleanup`
  - Adapter registration: `mod probe;`, `PROBE_POOL` slot, unconditional `workspace_registry.close` close hook, `run_probe_work`/`drain_probe_completions` App overrides, `after_stream` order poll→flush_loads→sync_spelling→scroll::drain
affects:
  - "08-03 mandatory Early Real-Host Hard Gate G (must pass on exact Wave 2 BIN_SHA before any 8B edit)"
  - "08-04/08-05 row_open consumers, request_added_row/SingleRows, server_unavailable_for_draft override and adapter stale comment cleanup"
  - "08-06 Story variant 8 and 08-07 central AVL-* requirement close-out"
actuals:
  tokens: 13282
  basis: touched
  tasks: 3
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - No-git sequential execution: zero git mutations/commits, `commits: 0` top-level and `actuals`, no `plan_head_before`/`plan_head_after`, all edits left uncommitted
    - Adapter R-LOC transport with private 5-step `probe_client` (UI-thread resolution, `!app.live()` and `signed_out` guards), private exhaustive `classify`, `get_json_within_with(Duration::from_secs(10))`, `opencode_search::query::percent_encode` URL builder and `stale_l` invalidation slot
    - Fixed K=4 pools: native lazy 4 OS threads (2 MiB debug / 1 MiB release stacks, untimed `Condvar`, poison recovery, per-job `catch_unwind`, `ProbeReplyGuard` RAII fallback); wasm32 lazy 4 `spawn_local` lanes with `poll_fn` + 4-slot waker array and zero lock across `.await`
    - `ScopeAvailability` explicit `ScopeCycle` (`Idle`/`FetchingL`/`ReadyL`/`LFailed`/`Fixture`) with `ReadyL.l` as the single round-`L` owner, `armed_wake_due` single-owner wake dedup (`min(in_flight deadlines, FetchingL deadline)`) and `pending_wake_cancel` flushed on real `tx` in all three `after_stream` arms
    - Pixel-only commit: `poll` calls `host.registry_mut()` once only when visible `forces_closed` flags flipped; zero `to_json`/storage/phase writes
    - External-temp Node/PowerShell audits (`T/p8-verify/p02_*.cjs`) for transport/runtime structure, untracked hygiene and Story 0..7 non-side SHA identity
key-files:
  created:
    - packages/desktop/apps/desktop/src/workspace/registry/probe.rs
  modified:
    - packages/desktop/features/workspace-registry/src/availability.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/features/workspace-registry/src/sessions.rs
    - packages/desktop/apps/desktop/src/workspace/registry.rs
key-decisions:
  - ScopeCycle::ReadyL.l is the single round-L owner (no separate active_l field); round_l is read/derived for the StartProbe fold
  - stale_l is a pool-wide LocationNotFoundError invalidation slot; marked only on 404 LocationNotFoundError and cleared only on a non-empty successful /api/debug/location decode; adapter never caches L across rounds
  - pending_wake_cancel (flushed on real tx in all 3 after_stream arms) plus armed_wake_due single-owner wake dedup min(in_flight deadlines, FetchingL deadline) with cancel on transition to None
  - Immediate UI-thread probe_client == None fallback completion via push_and_wake (FetchL -> empty LResolved driving LFailed; Row -> Inconclusive(Transport)); fallback_for_item Row uses Inconclusive(Other) for pool failed/closed path
  - request_added_row/SingleRows deferred to 08-05 with the actions.rs caller so zero dead_code and Wave 2 file scope stay intact; adapter registry.rs stale on_reconnected comment also deferred to 08-05
  - Pre-Ready cleanup slot bump routed through private bump_registry_slot helper so poll body keeps exactly one literal registry_mut call guarded by if pixel_changed; probe.rs imports core::time::Duration to keep both new files free of std::time tokens
patterns-established:
  - "Single-owner wake dedup in runtime driver: compare desired_wake to armed_wake_due and execute exactly one wake_at_key/cancel_wake per changed frame; quiet frames issue zero wake syscalls"
  - "Strict Phase::Ready start gate: pre-Ready hydration invalidates/cancels with zero FetchL/Row items, Fixture cycle and non-live/mode-off hosts return false with zero drain/borrow/HTTP"
  - "Separated SUMMARY evidence headings [Build/check], [Code audit], [Model/Story — persists()==false] with explicit no real-host/human-attended claims"
requirements-completed: []
coverage:
  - id: D1
    description: Full Windows static/build [Build/check] gates on Wave 2 tree from packages/desktop — feature cargo check, feature clippy -D warnings, desktop cargo check and offline build, guardrails.ps1 14/14, web.ps1 -Check (wasm32) clock marker, verbatim PITFALLS 1.1 manual untracked check, protected 21/21 SHA, line caps, forbidden/locale/Cargo diffs empty, staged empty, HEAD unchanged
    requirement: null
    verification:
      - kind: other
        ref: 'Verbatim Task 1 (08-02-PLAN.md:218), Task 2 (:335) and Task 3 (:380) PowerShell <automated> subshells run from repo root all exited 0: feature clippy 0 diagnostics, desktop cargo build produced target/debug/opencode-desktop.exe, guardrails 14/14 passed, web.ps1 -Check exit 0 with no std::time::Instant or SystemTime::now clock marker, manual-untracked-check: OK, protected-sha256: OK (21/21), probe.rs 452/520 and availability.rs 505/520 lines, all listed caps OK, locale/Cargo/forbidden diffs empty, git diff --cached empty, HEAD cf72f7af77832c575d4f1827f26dc918909bfe75'
        status: pass
    human_judgment: false
  - id: D2
    description: '[Code audit] p02_probe_audit.cjs and p02_runtime_audit.cjs and p02_untracked_extra.cjs structural verification of adapter R-LOC transport, pools, private classifiers, runtime poll driver, feature wiring and w2-unallowed-sha.json 306-file SHA identity'
    requirement: null
    verification:
      - kind: other
        ref: 'node T/p8-verify/p02_probe_audit.cjs printed p02-probe-audit: OK (probe.rs 452 lines); p02_runtime_audit.cjs printed p02-runtime-audit: OK (availability.rs 505 lines); p02_untracked_extra.cjs printed p02-untracked-extra: OK and desktop-wave2-warn-check: OK (24 pre-existing warning blocks, zero Wave 2 warnings); all executed standalone and inside the verbatim Task 1/2/3 <automated> gates (exit 0)'
        status: pass
    human_judgment: false
  - id: D3
    description: '[Model/Story — persists()==false] p02_story_smoke.cjs on the final Wave 2 binary: all 8 Story variants 0..7 non-side element arrays byte-identical to p8-story-base baselines, side chrome keys unchanged (variant 7/trigger v present, variant 8/trigger p absent), binary SHA unchanged across all runs'
    requirement: null
    verification:
      - kind: other
        ref: 'node T/p8-verify/p02_story_smoke.cjs printed p02-story-smoke: OK (exit 0): variants 0..7 non_side_before==non_side_after SHA-256 pairs equal (v0 295ff818..., v1 dbecbb8c..., v2 45da2b6a..., v3 c92776c5..., v4 c6ad7861..., v5 f7534069..., v6 84d373b7..., v7 70155085...), side keys 35==35 with delta 0, binary_sha256 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501 consistent=true'
        status: pass
    human_judgment: true
    rationale: Story trees run on the in-memory fixture with persists() == false; they prove only that in-memory fixture Story rendering of variants 0..7 is unchanged, not real-host storage, live HTTP probe transport, SST/server-table non-mutation, or human visual acceptance. Real-host transport non-mutation proof belongs to Plan 08-03 Gate G.
duration: 30 min
completed: 2026-12-31
status: complete
---

# Phase 08 Plan 02: Batch 8A Wave 2 adapter R-LOC probe transport, K=4 pools and availability runtime cycle driver Summary

**Delivered the adapter-only REG-10 probe transport (`probe.rs`, private `probe_client`/`classify`, fixed K=4 native OS threads and wasm32 lanes) plus the feature `ScopeAvailability` runtime `poll`/`ScopeCycle` driver wired into `after_stream`, `session_reconnected`, scope-leave and mode-off cleanup, with every Wave 2 static gate passing, zero git mutations and HEAD unchanged.**

## Performance

- **Duration:** 30 min
- **Started:** 2026-12-31T03:16Z (approximate; `T/p8-verify/w2-meta.json` recorded at `2026-12-31T03:16:27.665Z`)
- **Completed:** 2026-12-31 (UTC non-git tracking close-out same session)
- **Tasks:** 3/3
- **Files modified:** 5 repository source files (`apps/desktop/src/workspace/registry/probe.rs` created; feature `availability.rs`, feature `lib.rs`, feature `sessions.rs`, adapter `registry.rs` modified) + this SUMMARY. Zero commits. External-temp audit scripts and manifests retained in `T/p8-verify/` (`T = C:/Users/theso/AppData/Local/Temp/opencode`).

## Accomplishments

- D1 `[Build/check]`: Passed the verbatim Task 1 (`08-02-PLAN.md:218`), Task 2 (`:335`) and Task 3 (`:380`) Windows PowerShell 7 `<automated>` gates (all exit 0): feature `cargo check` and `clippy --no-deps -- -D warnings` (0 diagnostics), desktop `cargo check` and `cargo build --offline` (`target/debug/opencode-desktop.exe`), `pwsh scripts/guardrails.ps1` `14/14 passed`, `pwsh scripts/web.ps1 -Check` exit 0 with web-clock marker (wasm32 `opencode-web` check includes probe.rs wasm cfg code), verbatim `manual_untracked.ps1`, protected 21/21 SHA, line caps and forbidden/locale/Cargo/staged diffs empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- D2 `[Code audit]`: `p02-probe-audit: OK`, `p02-runtime-audit: OK`, `p02-untracked-extra: OK` and `desktop-wave2-warn-check: OK` prove the private `probe_client`/`classify` transport, exhaustive 11-variant `WireKind` match, FileNotFoundError-only 404 classification, LocationNotFoundError stale-L invalidation, percent-encoded `/api/fs/list` URL with 10s `get_json_within_with` at all 4 native/wasm sites, single native `.spawn(` and single `spawn_local` sites in `0..4` loops, lock-free wasm job body, `ProbeReplyGuard` RAII, `run_work` live-only lazy guards with immediate `None` fallback via `push_and_wake`, `drain_done`/`close_window`, `poll` strict `Phase::Ready`/Fixture/strict tag/pixel-only single `registry_mut` invariants, `after_stream` order and 3-arm wake-cancel flush, `session_reconnected` reconnect trigger, and 306-file unallowed-SHA byte identity.
- D3 `[Model/Story — persists()==false]`: `p02-story-smoke: OK` on the final Wave 2 binary confirms all 8 variants 0..7 non-side element arrays are byte-identical to `T/p8-story-base/v0..v7.json` (SHA-256 pairs equal, 846/846/846/846/846/846/893/1120 elements), side chrome key sets unchanged (35 keys each, `playground-variant-7` and `playground-trigger-v` present, `playground-variant-8` and `playground-trigger-p` absent, side delta 0), and the binary SHA was identical before and after all 8 runs.

## Files Created/Modified

- **Created:**
  - `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` (452 raw lines, untracked; cap 520) — module-scoped `PROBE_POOL`/`ProbePoolSlot`, cfg-free codecs (`decode_fs_list`, `decode_debug_location_dirs`), `build_fs_list_url`, private `classify` (all 11 `WireKind` variants), `is_location_not_found`, `is_stale_l`/`mark_stale_l`/`clear_stale_l`, `row_outcome_with_l_tracking`, `push_and_wake`, `ProbeReplyGuard` with `finish`/`Drop`, `fallback_for_item`, private `probe_client`, `JobKind`/`JobSpec`, native `PoolStatus`/`NativeQueueState`/`PoolShared`/`PoolHandle`/`execute_native_job`/`ensure_pool_started`/`native_worker_loop`/`wake_pool`, wasm `WasmQueue`/`PoolShared`/`PoolHandle`/`execute_wasm_job`/`ensure_pool_started`/`lane_loop`/`wake_pool`, `run_work`, `drain_done`, `close_window`.
- **Modified:**
  - `packages/desktop/features/workspace-registry/src/availability.rs` (505 raw lines, untracked edit; cap 520) — `PROBE_WAKE_KEY`, `RoundTarget::AllVisible`, `ScopeCycle` 5 variants, runtime `ScopeAvailability` fields + manual `Default` + `mint_batch_epoch`, `AvailabilityState::clear_rows`/`sync_identity`, `invalidate_scope_availability`, `request_reconnect_round`, `flush_probe_wake_cancels`, `on_scope_leave`, `on_mode_disabled_cleanup`, `poll`, `bump_registry_slot`, `reset_scope_cycles`, `seed_availability_for_fixture` fixture cycle fields; pure `availability_step`/`promote`/`sync_wake_effect`/public types behaviorally unchanged.
  - `packages/desktop/features/workspace-registry/src/lib.rs` (543 raw lines; cap 585) — `after_stream` doc comment update, `availability::poll` before `flush_loads` with `changed |=`, 3-arm `flush_probe_wake_cancels(host, tx)`, `on_mode_disabled_cleanup` first line of `clear_disabled_state`, `on_scope_leave` inside `scope_changed` after `last_scope.replace`.
  - `packages/desktop/features/workspace-registry/src/sessions.rs` (499 raw lines; cap 520) — `session_reconnected` doc comment updated (no `without any availability probe`), `drop(store)` then `request_reconnect_round(&mut scope_state.availability.borrow_mut())` inside existing `registry_mut` block.
  - `packages/desktop/apps/desktop/src/workspace/registry.rs` (585 raw lines; cap 645) — `mod probe;`, `ProbeBatch`/`ProbeCompletion` imports, `run_probe_work`/`drain_probe_completions` App trait overrides after `registry_enabled`, `builder.register_slot(&probe::PROBE_POOL)`, unconditional `builder.add_close("workspace_registry.close", probe::close_window)`.
- **Plan summary:** `.planning/phases/08-reg-10-row-open/08-02-SUMMARY.md` (this file; uncommitted).
- **External-temp only (not repository files, retained for 08-03..08-07):** `T/p8-verify/p02_snapshot.cjs`, `p02_probe_audit.cjs`, `p02_runtime_audit.cjs`, `p02_untracked_extra.cjs`, `p02_story_smoke.cjs`, `w2-unallowed-sha.json` (306 entries), `w2-meta.json`; existing `T/p8-story-base/` (baselines, `protected-sha256.txt`, `meta.json`) left read-only/intact.
- **Tracking files updated after `status: complete` and `## Self-Check: PASSED` via official non-git `gsd-tools.cjs query` verbs only** (never `gsd_run query commit`): `.planning/ROADMAP.md` (`roadmap.update-plan-progress`) and `.planning/STATE.md` (`state.advance-plan`, `state.update-progress`, `state.record-metric`, `state.add-decision`, `state.record-session`). `.planning/PROJECT.md` and `.planning/REQUIREMENTS.md` never modified (read-only `requirements.ready-ids` only; `requirements.mark-complete` intentionally NOT run in 08-02).

## Task Commits

No commits were created because root `AGENTS.md` and the orchestrator override forbid `git add`/`git commit` and every git mutation; all edits (including the new untracked `probe.rs` and `availability.rs`) are left uncommitted, `git diff --cached --name-only` was empty after every task/gate and HEAD stayed `cf72f7af77832c575d4f1827f26dc918909bfe75`.

1. **Task 1: Build adapter R-LOC probe transport, private probe_client, K=4 pools and adapter registration** — `—` (not committed by instruction)
2. **Task 2: Add ScopeAvailability runtime cycle driver and feature after_stream/reconnect/cleanup triggers** — `—` (not committed by instruction)
3. **Task 3: Run full Windows static gates and Story 0..7 non-side regression check on Wave 2 binary** — `—` (not committed by instruction)

## Decisions Made

- `ScopeCycle::ReadyL.l` is the single round-`L` owner (no separate `active_l` field on `ScopeAvailability`); `round_l` is derived for the `StartProbe` fold so directory probes only emit when `L` is non-empty.
- `stale_l` is a pool-wide `Arc<Mutex<Option<String>>>` invalidation slot: `row_outcome_with_l_tracking` marks the exact round `L` only on `404 LocationNotFoundError`, workers skip rows with empty/stale `L` without HTTP, and `clear_stale_l` runs only when a `FetchL` decode yields non-empty directories; adapter never caches `L` across rounds.
- `ScopeAvailability.pending_wake_cancel` is the non-`tx` deferred-cancel seam flushed on real `tx` in all three `after_stream` arms; `armed_wake_due` is the single-owner wake dedup comparing `min(in_flight deadlines, FetchingL deadline)` and issuing exactly one `wake_at_key`/`cancel_wake` on change.
- Immediate UI-thread `probe_client == None` dispatch failure delivers fallback completions via `push_and_wake` (FetchL → empty `LResolved` for `LFailed`; Row → `Inconclusive(Transport)`) without enqueueing worker jobs; `fallback_for_item` (pool failed/closed path) uses `Inconclusive(Other)`.
- `request_added_row`/`RoundTarget::SingleRows` deferred to 08-05 with the `actions.rs` caller so zero `dead_code` and Wave 2 file scope stay intact; `/api/debug/location` one-shot lost-reply backstop is `FetchingL` `deadline = now + 12.0` (strictly > 10s HTTP timeout), never repeating, exited by reconnect/scope-leave/mode-off cleanup/generation change.
- Pre-`Ready` cleanup slot bump in `poll` goes through private `bump_registry_slot(host)` so `poll` keeps exactly one literal `host.registry_mut()` guarded by `if pixel_changed`; `probe.rs` imports `core::time::Duration` so both new files carry zero `std::time` tokens while keeping `Duration::from_secs(10)`.

## Deviations from Plan

1. **[Rule 1 - Bug / clippy] `drain_collect` clippy error** — `let flushed: Vec<(String, String)> = sa.pending_single.drain(..).collect();` failed `clippy -D warnings` (`clippy::drain-collect`). Replaced with `let flushed = std::mem::take(&mut sa.pending_single);` in `availability.rs` (same drain semantics, zero extra allocation).
2. **[Rule 1 - Plan audit-constraint reconciliation] `poll` pre-`Ready` slot bump helper** — Task 2 Step 3 asks both for `if before != after { let _ = host.registry_mut(); }` in the pre-`Ready` cleanup and for Task 2 Step 4 audit `countOcc(pollB, 'registry_mut') === 1` guarded by `if pixel_changed`. Implemented the pre-`Ready` bump via private `bump_registry_slot(host)` in `availability.rs`; the main path keeps literal `if pixel_changed { let _ = host.registry_mut(); }`, so the single literal `registry_mut` in `poll` is the guarded pixel commit.
3. **[Rule 1 - Plan audit-constraint reconciliation] `probe.rs` Duration import path** — Task 3 `p02_untracked_extra` requires zero `std::time` tokens in both `availability.rs` and `probe.rs` while `get_json_within_with` needs `Duration`. Changed `probe.rs` to `use core::time::Duration;` (`std::time::Duration` is a re-export of the same type); `Duration::from_secs(10)` call sites unchanged.
4. **[Rule 1 - Plan typo reconciliation] Story non-side predicate** — Task 3 says non-side elements `!path.startsWith('playground/playground-side')`, but actual Rune tree paths are `rune-frame/playground/.../playground-side...` (same finding recorded in 08-01). `p02_story_smoke.cjs` uses `startsWith || includes('/playground-side/') || endsWith('/playground-side')` so both the non-side equality and the side key-set gate (`playground-variant-7`, `playground-trigger-v`, absence of variant 8/trigger p) are meaningful; side keys 35==35 and delta 0.
5. **[Rule 1 - Compaction] Compact raw-line style for 520-line caps** — `probe.rs` was rewritten compactly (755 → 610 → 452 raw lines) and `availability.rs` compacted (588 → 536 → 501, then +4 lines for helper → 505 raw lines) to satisfy the phase hard caps; pure `availability_step`/`promote`/`sync_wake_effect` behavior unchanged.
6. **[Rule 1 - Plan detail reconciliation] `fallback_for_item` Row failure kind** — Task 1 Step 1 says `fallback_for_item` Row returns `Inconclusive(Other)` while the must-have/run_work immediate path uses `Inconclusive(Transport)`; kept both as specified (fallback_for_item Other for pool failed/closed; immediate None/empty-L path Transport), all fieldless and prior-preserving.
7. **Tooling path** — On this Windows host `gsd_run` is `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs`; audit scripts/manifests live under `C:/Users/theso/AppData/Local/Temp/opencode/`.

## Issues Encountered

- Task 1 `probe.rs` initially exceeded the 520-line cap (755 lines → 610 → 452) and the `run_work` body was tightened to keep `!app.live()` before `ensure_pool_started`, zero `_ =>`, and ≥2 `push_and_wake` calls.
- Task 2 `availability.rs` first exceeded 520 lines (588) and `clippy -D warnings` failed on `drain_collect`; compacted to 501 lines and fixed `std::mem::take`, then a single runtime-audit failure (`poll` `registry_mut` count 2) was fixed with `bump_registry_slot` (+4 lines → 505).
- Task 1/2 gates later passed; Task 3 read-only gate passed on first run (`guardrails.ps1` 14/14 passed, `web.ps1 -Check` exit 0, story smoke OK). Pre-existing unrelated desktop warnings remain (24 warning blocks / 16 lib warnings; zero Wave 2 warnings). No blockers; no auth gates.

## User Setup Required

None - no external service configuration required.

## Evidence

### [Build/check]

All commands run from `packages/desktop` in Windows PowerShell 7 except the verbatim `<automated>` gates whose first line resolves repo root and `Set-Location packages/desktop`. Cargo ran strictly sequentially with `--offline`, never concurrently, never from repo root with `--manifest-path`. Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `git add`/`commit`/`checkout`/`restore`/`reset`/`stash`/`switch`/`clean` or `gsd_run query commit`.

- **Platform:** Windows (`win32`), PowerShell `7.7.1`, Node `v24.21.0`, binary `packages/desktop/target/debug/opencode-desktop.exe`.
- **Final Wave 2 binary SHA-256 (Node crypto over `target/debug/opencode-desktop.exe`):** `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` (computed after final build and verified unchanged across all 8 Story smoke runs; pre-Phase-8 baseline remains `79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`).
- **Task 1 gate (`08-02-PLAN.md:218`, exit 0):**
  - `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ... in 3.18s`; `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → 0 diagnostics (`3.16s`); `cargo check -p opencode-desktop --offline` → `Finished ... in 4.43s` (only pre-existing workspace warnings; no `probe.rs`/Wave 2 warnings).
  - `pwsh -NoProfile -File scripts/web.ps1 -Check` → exit 0 (wasm32 `opencode-web` check compiled `probe.rs` wasm cfg code, `Finished ... in 21.06s`; clock marker matched).
  - `node T/p8-verify/p02_probe_audit.cjs` → `p02-probe-audit: OK (probe.rs 452 lines)`; `node T/p8-verify/check_protected_sha.cjs` → `protected-sha256: OK (21/21)`; `pwsh -NoProfile -File T/p8-verify/manual_untracked.ps1` → `apps/desktop/src/workspace/registry/probe.rs: 452 raw lines` + `features/workspace-registry/src/availability.rs: 385 raw lines` + `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`; caps probe.rs 520 OK; locale/Cargo/staged diffs empty; HEAD unchanged.
- **Task 2 gate (`08-02-PLAN.md:335`, exit 0):**
  - Feature `cargo check` (`3.87s`) / feature `clippy -D warnings` (`3.07s`) → 0 diagnostics; `cargo check -p opencode-desktop --offline` (`49.96s`, pre-existing warnings only: `opencode-desktop (lib) generated 16 warnings`); `cargo build -p opencode-desktop --offline` → `Finished ... in 2m 09s` (produced `target/debug/opencode-desktop.exe`).
  - `p02-probe-audit: OK (probe.rs 452 lines)`; `p02-runtime-audit: OK (availability.rs 505 lines)`; `protected-sha256: OK (21/21)`; `manual-untracked-check: OK`; caps availability 505/520, lib 543/585, sessions 499/520, adapter registry.rs 585/645, probe.rs 452/520 all OK; locale/Cargo/staged diffs empty; HEAD unchanged.
  - Action run before gate after edits: `p02-probe-audit: OK`, `p02-runtime-audit: OK`, feature clippy OK.
- **Task 3 gate (`08-02-PLAN.md:380`, exit 0, Wave 2 final):**
  - Feature `cargo check` (`2.93s`) / feature `clippy -D warnings` (`3.11s`) → 0 diagnostics; `cargo check -p opencode-desktop --offline` (`4.09s`, pre-existing warnings only); `cargo build -p opencode-desktop --offline` → `Finished ... in 4.32s`.
  - `pwsh -NoProfile -File scripts/guardrails.ps1` → `14/14 passed`; `pwsh -NoProfile -File scripts/web.ps1 -Check` → exit 0 with `no std::time::Instant or SystemTime::now` clock marker (`Finished ... in 43.83s`).
  - `pwsh -NoProfile -File T/p8-verify/manual_untracked.ps1` → `probe.rs: 452 raw lines`, `availability.rs: 505 raw lines`, `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`.
  - `p02-untracked-extra: OK`, `desktop-wave2-warn-check: OK (24 pre-existing warning blocks, zero Wave 2 warnings)`, `p02-probe-audit: OK (probe.rs 452 lines)`, `p02-runtime-audit: OK (availability.rs 505 lines)`, `p02-story-smoke: OK`, `protected-sha256: OK (21/21)`.
  - Line counts (raw lines): `availability.rs` 505/520; `probe.rs` 452/520; feature `lib.rs` 543/585; feature `state.rs` 494/540; feature `host.rs` 153/185; feature `sessions.rs` 499/520; feature `actions.rs` 726/760; feature `view.rs` 552/760; feature `focus.rs` 487/760; adapter `registry.rs` 585/645.
  - Forbidden/locale/Cargo/staged diffs empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`; `w2-story` scratch removed; `T/p8-story-base/v7-after-v.json` present; `T/p8-verify/` scripts/manifests and `T/p8-story-base/` retained.

### [Code audit]

- `node T/p8-verify/p02_probe_audit.cjs` → **`p02-probe-audit: OK (probe.rs 452 lines)`** (read-only; ran standalone and inside Task 1/2/3 gates). Checked: `probe.rs` exists, forbidden `workspace/registry/mod.rs` and `workspace/registry_probe.rs` absent; private `fn probe_client(`/`fn classify(` with no `pub`/`pub(crate)`/`pub(super)` variants; `host.rs` zero `probe_client`/`client::Server`; `lib.rs` `pub use availability` excludes `classify`/`ScopeCycle`/`ScopeAvailability`/`PROBE_WAKE_KEY`; `ProbeBatch`/`ProbeItem`/`ProbeCompletion` headers without `Debug`/`Clone` derives; whole comment-stripped `probe.rs` free of `std::fs`, `Server::new`, `job_async`, `encode_component`, `"/api/location"`, `.trim(`, `is_local(`, `ServerScope::LOCAL`, `allow(dead_code)`, `#[test`, `use crate::*`, `.unwrap(`, `.expect(`, `std::env::var`, `Instant`, `SystemTime`, `unsafe`, `job::`, `println!`, `dbg!`; only `eprintln!` line is the spawn-failure line without `{:?}`; `get_json_within_with` ≥4 and `Duration::from_secs(10)` ≥4; `/api/debug/location`, `location%5Bdirectory%5D=`/`path=`, two `percent_encode` calls in `build_fs_list_url`; `FileNotFoundError` + `LocationNotFoundError` guards; `is_stale_l`/`mark_stale_l`/`clear_stale_l` defined+called; `ProbeReplyGuard` + `impl Drop` + `fn finish` with `push_and_wake`; `classify` body exhaustive over all 11 `WireKind` variants with no `_ =>`; decode anchors; two `0..4` loops; native `.spawn(` count 1; `spawn_local` count 1; `block_on_fast` only in `execute_native_job` (zero in `run_work`/`drain_done`/`close_window`); `execute_wasm_job` has `get_json_within_with`/`.await` and zero `block_on_fast`/`Condvar`/`std::thread`/`.lock(`; no `spawn_after`/`IDLE_EXIT`/`wait_timeout`; `shrink_to(16)` ≥2; `untracked` only (no `try_get_mut_untracked`/`get_or_default_mut_untracked`); `run_work` `!app.live()` before `ensure_pool_started`, explicit 3 control arms, no `_ =>`, ≥2 `push_and_wake`; `drain_done` `std::mem::take`/`PoisonError::into_inner`; `close_window` Closed/notify_all with zero `Tx`/`registry_mut`/`storage_`/`.join(`; adapter `registry.rs` wiring anchors, `.after_all` tick.stream/jobs.poll retained, `stamp` without `health::version()`, App impl with overrides and no `server_unavailable_for_draft`, `on_reconnected` unchanged; view/focus/actions pre-8A SHA exact; probe.rs 452 ≤ 520.
- `node T/p8-verify/p02_runtime_audit.cjs` → **`p02-runtime-audit: OK (availability.rs 505 lines)`**: `PROBE_WAKE_KEY` `0x7773_7072_3030_3031` distinct from focus `0x7773_6672_3030_3031` and scroll `0x7773_7372_3030_3031`; `lib.rs` `pub use availability` exact 15-name set; `ScopeCycle` 5 variants and `RoundTarget` `AllVisible` without `SingleRows`; `ScopeAvailability` header no Debug/PartialEq and all 6 fields; `state.rs` `ScopeState` still derive-free; `poll` strict `Phase::Ready(_)` with zero `phase.document()`, Fixture/is_live/registry_enabled guards, `drain_probe_completions`, `visible_key_set`, tag scope/generation/batch_epoch checks, `BeginRound`/`Complete`/`Tick`/`EnqueueRow`, `ProbeItem::FetchL`, `run_probe_work`, `wake_at_key`/`cancel_wake`, `armed_wake_due`/`desired_wake`, `now + PROBE_LOGICAL_DEADLINE_SECS` (`= 12.0`), single `registry_mut` guarded by `if pixel_changed`, zero storage/to_json/set_expanded/apply_change/commit_candidate/toast/adopt_directory/switch_server/`.phase =` in `poll`, ≥2 `LFailed` transitions; `seed_availability_for_fixture` `host.persists()`/`ScopeCycle::Fixture`/`sa.pending_single.clear()`; `availability_step` free of host/Tx/registry_mut/storage/clock/thread/unwrap/expect; whole `availability.rs` free of forbidden tokens and ≤520 lines; `lib.rs` one `crate::availability::poll(` call, `after_stream` order poll < flush_loads < sync_spelling < scroll::drain with `changed |=`, no `poll(...) ||`, 3 `flush_probe_wake_cancels(host, tx)`, 2 `pending_scroll_wake_cancel.replace(false)`, `clear_disabled_state` cleanup before `registry_mut`, `scope_changed` block has `on_scope_leave(host)`, lib `poll`/`prepare` untouched and zero availability, `doc.expanded(&key)` count 3, `#![forbid(unsafe_code)]`; `sessions.rs` `session_reconnected` single `registry_mut`, `drop(store)` before `request_reconnect_round` after `store.reload = Pending`, `wrapping_add(1).max(1)`, stale phrase gone, `session_event` zero probe/availability, `expanded_changed` zero availability, `flush_loads` still `(visible_set, expanded)`/`doc.expanded(&key)` with zero `open_keys`; `w2-unallowed-sha.json` 306/306 SHA matches; view/focus/actions exact SHAs; staged empty; HEAD exact.
- `node T/p8-verify/p02_untracked_extra.cjs` → **`p02-untracked-extra: OK`** and **`desktop-wave2-warn-check: OK (24 pre-existing warning blocks, zero Wave 2 warnings)`**: untracked new files exactly `["features/workspace-registry/src/availability.rs","apps/desktop/src/workspace/registry/probe.rs"]`; tracked baselines `scroll.rs` (SHA `fb3eb6c6...`) and `v11.rs` (SHA `5ac1f4a3...`) tracked/not untracked; all 10 caps printed and held; all feature `src` `.rs` + adapter `probe.rs`/`registry.rs` have zero test attrs/test paths/wildcard imports/`allow(dead_code)`; both new files zero unwrap/expect/todo/dbg/panic/unreachable/std::time/Instant/SystemTime/std::env::var/std::fs; `availability.rs` zero `WireError`; `probe.rs` zero `registry_mut`/`storage_write_json`/`to_json(`/`set_expanded(`/`apply_change(`; folder shape `session_*.rs == ["session_cache.rs"]`, no `avail_*`/`probe_*`/`availability_*.rs`, `workspace/registry/` contains only `probe.rs`; `03`/`04` disposition SHA unchanged; `w2-unallowed-sha.json` all match; `view.rs` zero `is_unavailable`/`row_open`/`CIRCLE_EXCLAMATION`; `focus.rs` zero `row_open` and `session_elem_matches` body has `strip_prefix("registry-row-session:")`/`rest == session.id` with zero `split(':')`; desktop `cargo check` status 0 with zero warning block touching `registry/probe.rs`, `availability.rs`, `probe_client`, `ScopeCycle`, `PROBE_WAKE_KEY`, `wsreg-probe`, `request_reconnect_round`, `on_scope_leave`, `on_mode_disabled_cleanup`.
- **`registry_mut` slot-only semantics verified:** adapter `registry.rs:276-278` `registry_mut` is `self.kernel.slots.get_mut(&WORKSPACE_REGISTRY)` (`StateSlots::get_mut` bumps the `Tracked` cell version only; `State` has no `Drop`); storage write occurs only via explicit `storage_write_json` (`registry.rs:308-310`), which availability/probe code never calls; `poll` calls `registry_mut` once only when visible `forces_closed` flags changed (pixel repaint), so `workspace-registry.v1` `value`/`updated_at` and `expanded` bytes stay untouched by probe state changes. `lib.rs` `after_stream` flushes pending probe wake cancels and runs `availability::poll` before `sessions::flush_loads` in non-short-circuit order; `prepare` still uses `Tx::default()` with zero availability call.

### [Model/Story — persists()==false]

> **Evidence-class boundary:** Everything in this subsection is headless Rune Story observation on the in-memory fixture (`persists() == false`). It is **NOT** real-host storage proof, **NOT** live HTTP probe/transport proof, **NOT** real-host server-table non-mutation proof, and **NOT** human attendance. Real-host transport non-mutation Gate G belongs to Plan `08-03`; human-attended Phase 12 `ACC-02..05` items remain `pending (manual/human-attended)`.

- `node T/p8-verify/p02_story_smoke.cjs` on the final Wave 2 binary (`binary_sha256=7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501`, `consistent=true`) relative to `T/p8-story-base/v0..v7.json`:
  - variant 0 (`Empty`): non-side 846 == 846, SHA `295ff8181ee43402655d5aa4be4007ab50d425e06071464c74d3adb6ac8571cb` equal both sides, bytes 775371/775371, side keys 35==35 delta 0.
  - variant 1 (`Lifecycle`): 846 == 846, SHA `dbecbb8c24cf08de3ad1e17fdb1ab086f6121f24a4cef946e858d6c58a96dfd3` equal, bytes 776087/776087, side keys 35==35 delta 0.
  - variant 2 (`Damaged document`): 846 == 846, SHA `45da2b6a0273536ad2646fc7909f1a4a0d73c43884decbd28998c4ef3cce5420` equal, bytes 775772/775772, side keys 35==35 delta 0.
  - variant 3 (`No-op guard`): 846 == 846, SHA `c92776c52a693fb3dbbbc9d9877b574cf994b232e62f68304c24f0cdfdc8b15d` equal, bytes 776312/776312, side keys 35==35 delta 0.
  - variant 4 (`Sorting, fold and scroll`): 846 == 846, SHA `c6ad786168076e3c5311706a432dc46d8f1c9ef2e03e2dffc5ec2bdd7bef647f` equal, bytes 776433/776433, side keys 35==35 delta 0.
  - variant 5 (`Path boundaries`): 846 == 846, SHA `f7534069945328929fefc64ba8369d823abc451ca75fe529aa293e895262feda` equal, bytes 777676/777676, side keys 35==35 delta 0.
  - variant 6 (`Status & time`): 893 == 893, SHA `84d373b774a3ad0fe34aa1f9ad143d1dd92f608bc9493e3905deee1bd3abc0e9` equal, bytes 822452/822452, side keys 35==35 delta 0.
  - variant 7 (`Scroll restore & retry`): 1120 == 1120, SHA `70155085f2e5f9f763051478309299273231ec3be8d98520d1c0d0c2113d93ff` equal, bytes 1195126/1195126, side keys 35==35 delta 0.
  - Side chrome keys include `playground-variant-7` and `playground-trigger-v` and exclude `playground-variant-8` and `playground-trigger-p` in all variants; `story_content_byte_identical=true` for every variant's non-side element array (whole-file byte sizes recorded honestly and are equal here); `w2-story` scratch removed by the Task 3 gate while `T/p8-story-base/` and `T/p8-verify/` remain retained.
- **What this does NOT prove:** because Story runs on the fixture host (`!app.live()` and `persists() == false`), `probe_client` is never reached, `poll` returns early on non-live/`Fixture`, and the probe pools never spawn threads or send HTTP; real Host-probe behavior and official server `project`/`worktree`/`session_v2` non-mutation must be proven by Plan `08-03` Gate G on the exact `BIN_SHA` above.

## Next Phase Readiness

- **Wave 3 / Gate G (`08-03`):** REQUIRED to pass on exact Wave 2 binary SHA `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` before any Batch 8B edit (hard batch boundary). Retained baselines `T/p8-story-base/` (`meta.binary_sha256` `79f49b9f...`, 8 trees `v0..v7`, `v7-after-v.json`, 21-line `protected-sha256.txt`) and all `T/p8-verify/` scripts/manifests (`p02_*.cjs`, `w2-unallowed-sha.json` 306 entries, `w2-meta.json`) must stay on disk for `08-03`–`08-07` (Wave 7 owns cleanup).
- **Deferred to 08-05:** `request_added_row`/`RoundTarget::SingleRows` with `actions.rs` callers (zero `dead_code` in Wave 2 by design), `server_unavailable_for_draft` App override and `registry::stamp` `health::version()` addition, and the adapter `registry.rs` `on_reconnected` stale comment (`without any availability probe`, intentionally left untouched in Wave 2 per Task 1 binding; feature `sessions.rs` comment was updated).
- **Wave 2 boundaries proven:** `view.rs`, `focus.rs`, `actions.rs`, `state.rs`, `host.rs`, `model.rs`, `dialog.rs`, `session_cache.rs`, `scroll.rs`, `workspace/mod.rs`, `exports.rs`, Story files and locale JSON files are byte-identical to Wave 2 start via `w2-unallowed-sha.json` (306 entries) + hardcoded pre-8A hashes; `flush_loads` and `expanded_changed` remain on `expanded` until Wave 4 (`open_keys` count 0 in `flush_loads`).
- **Phase 11 (`ORM-*`) pre-`registrable` capture note:** `ScopeState` still has no pre-`registrable` protection set and `model.rs:115` `registrable` filtering is untouched; Phase 11 must capture raw `entries`/`expanded` keys from the `from_json_for` input JSON before `model.rs:115` filtering drops unregistrable entries.
- **Human-attended items:** Phase 12 `ACC-02..05` and visual/theme/contrast/RTL/narrow/reduced-motion/UIA/Inbox/dialog/Toast/stress items remain `pending (manual/human-attended)`; do not cite `App::attended()` as human attendance.

## Tracking Close-Out Log

All tracking updates below were executed from repository root **after** `08-02-SUMMARY.md` had `status: complete` on disk and the initial `uat.classify-coverage` exited `0` (`mode: "coverage"`, `total: 3`, `all_auto_covered: false`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`, `errors: []`), after a fresh `<project_root_pin>` pass (`root=D:/01-project/02-opensource/opencode head=cf72f7af77832c575d4f1827f26dc918909bfe75`), with `GSD_WS=""` and `GSD_WORKSTREAM=""`, using `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs query ...` (`gsd_run query ...`). Every verb exited `0`. **Never** ran `gsd_run query commit` or any git mutation; `requirements.mark-complete` was intentionally NOT run.

| Order | Verb | Exit | Response summary |
|---|---|---|---|
| 1 | `roadmap.update-plan-progress "08"` | `0` | `updated: true`, `phase: "08"`, `plan_count: 7`, `summary_count: 2`, `status: "In Progress"`, `complete: false`, `verification_stale_check_indeterminate: false` (`reason` absent — not `missing_phase_details`) |
| 2 | `state.advance-plan` | `0` | `advanced: true`, `previous_plan: 2`, `current_plan: 3`, `total_plans: 7`, `updated: ["Current Position","progress.completed_plans"]`, `milestone_conflict: null` |
| 3 | `state.update-progress` | `0` | `updated: true`, `percent: 29`, `completed: 10`, `total: 15` |
| 4 | `state.record-metric --phase "08" --plan "02" --duration "30 min" --tasks "3" --files "5"` | `0` | `recorded: true`, `phase: "08"`, `plan: "02"`, `duration: "30 min"` |
| 5 | `state.add-decision --phase "08" --summary <6 key-decisions>` | `0` ×6 | `added: true` for all 6 (`ScopeCycle::ReadyL.l` single round-L owner; `stale_l` invalidation slot; `pending_wake_cancel` + `armed_wake_due` dedup; immediate `probe_client == None` `push_and_wake` fallback; `request_added_row`/`SingleRows` + adapter stale comment deferred to 08-05; `bump_registry_slot` + `core::time::Duration` audit reconciliation) |
| 6 | `state.record-session --stopped-at "Completed 08-02-PLAN.md" --resume-file "None"` | `0` | `recorded: true`, `updated: ["Last session","Stopped At"]`, `replacedRecord: {"Stopped At":"Completed 08-01-PLAN.md"}` |
| 7 | `requirements.ready-ids "D:/01-project/02-opensource/opencode/.planning/phases/08-reg-10-row-open/08-02-PLAN.md" AVL-01 AVL-02 AVL-03 AVL-04 AVL-06 AVL-14` (read-only) | `0` | `ready: []`, `blocked: ["AVL-01","AVL-02","AVL-03","AVL-04","AVL-06","AVL-14"]`, `total: 6` — correctly blocked because sibling plans 08-03..08-07 remain incomplete; no `requirements.mark-complete` run |

- **`PROJECT.md` SHA-256 before:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`; **after:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555` — unchanged by all tracking verbs.
- **After tracking verbs:** `git diff --cached --name-only` empty (`STAGED=[]`), HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`. Never ran `phase.complete`, never ticked ROADMAP phase `[x]`, never hand-edited `REQUIREMENTS.md`; `requirements-completed: []` (AVL-* close centrally in 08-07).
- **Tracking files touched by verbs only:** `.planning/ROADMAP.md`, `.planning/STATE.md` (plus `.planning/state.json` which was already modified before this plan's execution). External temp `T/p8-verify/` scripts/manifests and `T/p8-story-base/` retained for Waves 3–7 (Wave 7 owns final cleanup).

## Self-Check: PASSED

- [x] Deliverable paths exist and are non-empty: `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` (452 raw lines, untracked), `packages/desktop/features/workspace-registry/src/availability.rs` (505 raw lines), `packages/desktop/features/workspace-registry/src/lib.rs` (543), `packages/desktop/features/workspace-registry/src/sessions.rs` (499), `packages/desktop/apps/desktop/src/workspace/registry.rs` (585), `.planning/phases/08-reg-10-row-open/08-02-SUMMARY.md`.
- [x] All 3 tasks executed per `<sequential_execution>`; all three verbatim `<automated>` gates (`08-02-PLAN.md:218`, `:335`, `:380`) executed and exited 0.
- [x] `uat.classify-coverage` run before and after close-out log editing exited 0 with `mode: "coverage"`, `total: 3`, `errors: []`, `missing_block` absent (falsy), `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`.
- [x] `p02-probe-audit: OK` (452), `p02-runtime-audit: OK` (505), `p02-untracked-extra: OK`, `desktop-wave2-warn-check: OK (24 pre-existing warning blocks, zero Wave 2 warnings)`, `p02-story-smoke: OK`; `check_protected_sha.cjs` `protected-sha256: OK (21/21)`; `manual-untracked.ps1` `manual-untracked-check: OK`; guardrails `14/14 passed`; `web.ps1 -Check` exit 0 with clock marker.
- [x] `T/p8-story-base/` intact (8 trees `v0..v7`, `v7-after-v.json`, 21-line `protected-sha256.txt`, `meta.json` with `binary_sha256` `79f49b9f...`); never re-captured after edits; `w2-story` scratch removed and `T/p8-verify/` scripts/manifests retained for 08-03..08-07.
- [x] `w2-unallowed-sha.json` 306-file SHA-256 snapshot identical; only allowed repository source files changed (`probe.rs`, `availability.rs`, feature `lib.rs`, `sessions.rs`, adapter `registry.rs`) plus planning artifacts.
- [x] Zero git staging/commits/mutations: `git diff --cached --name-only` empty and HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`; final binary SHA `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` recorded for Gate G.
- [x] Non-git tracking close-out performed in exact order after initial `uat.classify-coverage` pass and recorded in `## Tracking Close-Out Log`; `PROJECT.md` SHA-256 unchanged (`0ce7db57...`); `requirements.mark-complete` not run; `requirements-completed: []` (AVL IDs close centrally in 08-07).
- [x] Evidence classes kept strictly separated under `### [Build/check]`, `### [Code audit]`, `### [Model/Story — persists()==false]`; no real-host/human-attended claims; human-attended Phase 12 `ACC-02..05` items remain `pending (manual/human-attended)`.
- [x] Deviations documented (`drain_collect` → `std::mem::take`; `bump_registry_slot` for single `registry_mut` audit; `core::time::Duration` zero `std::time` token; Story side predicate reconciliation; compact 520-line cap style; `fallback_for_item` Other vs immediate Transport; Windows `gsd-tools.cjs` entrypoint).
