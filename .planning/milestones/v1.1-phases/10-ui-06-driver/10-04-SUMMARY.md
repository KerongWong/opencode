---
phase: 10-ui-06-driver
plan: "04"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, add-open, verification, code-audit, story, real-host, cleanup]

requires:
  - phase: 10-ui-06-driver
    plan: "01"
    provides: "add_open.rs pure AddOpenState/AddOpenEvent/AddOpenEffect machine, classify_add, apply_picked_directory, poll; loaded_rows/row_settled seams; host AddOpenIntent/fetch DTOs; Driver-A probe fetch bridge; after_stream add_open::poll insertion"
  - phase: 10-ui-06-driver
    plan: "02"
    provides: "intent-baseline cancellation, defer gate, edited-draft guard, dispose helper and four-site lifecycle disposal with single close hook"
  - phase: 10-ui-06-driver
    plan: "03"
    provides: "Story variant 10 (\"Add auto-open\") pure trace/fixture summary, v11.rs compaction, baseline p10-story-base and p10_story_audit/p10_story_v10 scripts"
provides:
  - "Final-tree Build/check evidence: feature check + clippy -D warnings, desktop check/build, guardrails 14/14, wasm web check + web-clock marker, manual untracked .rs check, binary SHA-256 1ca6ed3939eaf1bbb0c9f4281ca9f14279f11935f6b71de59a2ea3eb340fee27"
  - "Exhaustive read-only UI-06 code audit (p10-final-audit: OK) across AOP-01..AOP-12 / D-01..D-09 / DC-08..DC-26 and line/forbidden-surface budgets"
  - "Story variant 10 full matrix re-run on the final binary (p10-story-v10-full: OK) with variants 0..9 baseline 10/10 and 'i' no-op 10/10"
  - "Bounded isolated real-host synthetic attempt with computed result_privacy_verified=true and honest add_open_real_host_not_observed code (prerequisite incomplete: native OS Add picker not inspect-drivable)"
  - "All Phase 10 external temp p10-* artifacts removed; repository untouched by 10-04 (commits: 0)"
affects: [11, 12]

actuals:
  tokens: 82000
  basis: touched
  tasks: 2
  commits: 0
plan_head_before: 1d67a967cb51bc663fc967067221d5e117628f5b
plan_head_after: 1d67a967cb51bc663fc967067221d5e117628f5b

tech-stack:
  added: []
  patterns:
    - "Read-only final verification gate: cargo check/clippy feature, desktop check/build, guardrails 14/14, wasm32 web check + web-clock, manual untracked .rs check, exhaustive JS code audit"
    - "Fallback-driven code audit uses comment-stripped source, brace-matched enum/function bodies and exact literal assertions; every failure throws"
    - "Bounded isolated real-host attempt: fresh sandbox, isolated HOME/RUNE_DIRS_ROOT/XDG/OPENCODE_DB, ephemeral loopback proxy, in-memory Basic token, inspect hello/tree/quit, verified PID cleanup, sandbox deletion"
    - "Computed serialization privacy scan (home dir both slashes, sandbox root/name, token, auth markers, non-neutral ses_ ids) with --scan-only re-verification before any temp deletion"
    - "No commits/no staging (commits: 0), no tests, no cargo fmt/rustfmt per global AGENTS.md and plan D-10"

key-files:
  created:
    - .planning/phases/10-ui-06-driver/10-04-SUMMARY.md
  modified: []

key-decisions:
  - "No git add/commit; zero repository source edits in 10-04 (files_modified []); all evidence lives only in this SUMMARY (commits: 0) per D-10 and global AGENTS.md"
  - "Platform/checkout adaptation: Windows PowerShell commands adapted to macOS bash/Node (`scripts/guardrails.sh` prints 14/14 passed; `web.ps1 -Check` adapted as `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts` clock marker); binary target/debug/opencode-desktop SHA-256 1ca6ed39...; actual HEAD 1d67a967...; waterline.rs is committed at HEAD (hash unchanged 8d6b4346...) so the tracked diff is 11 files"
  - "Honesty precedence: the must_haves prohibition forbids claiming observed_checks_pass:true when the prerequisite was not established, so the honest fallback records prerequisite_established:false and observed_checks_pass:false (observed {}), not the plan template's literal true"
  - "Real-host prerequisite gap: scratch server, two neutral sessions, desktop launch, inspect hello/tree and clean inspect quit all succeeded, but the official Add local-folder picker for the app's own/loopback server is an OS-native dialog outside the Rune inspect tree (no forbidden raw Registry write used), so all six add-flow observations are recorded as not_observed"
  - "Human-attended focus (0.5s/2s) and silent live 10s timeout rows remain literally pending (manual/human-attended); Phase 12 ACC-05 owns real-host records when not observed here; zero cross-class upgrades"

patterns-established:
  - "Verification-only plan leaves the repository byte-identical to its entry state; evidence is recorded in separated [Build/check], [Code audit], [Model/Story — persists()==false], [Real-host — synthetic-attendance] sections"
  - "Privacy scan computes result_privacy_verified (never hardcoded) and is exposed as --scan-only which must exit 0 before any T/p10-* deletion; the computed value and verbatim output are recorded in this SUMMARY"
  - "When a synthetic real-host harness cannot establish a prerequisite, record fixed not_observed codes verbatim and never promote Story/build/code-audit evidence into a real-host or human-attended claim"

requirements-completed: [AOP-01, AOP-02, AOP-03, AOP-04, AOP-05, AOP-06, AOP-07, AOP-08, AOP-09, AOP-10, AOP-11, AOP-12]

coverage:
  - id: D1
    description: "Final-tree Build/check gates (feature check + clippy -D warnings, desktop check/build, guardrails 14/14, wasm32 web check + web-clock marker, manual untracked add_open.rs check)"
    verification:
      - kind: other
        ref: "packages/desktop: cargo check -p opencode-feature-workspace-registry --offline; cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings; cargo check -p opencode-desktop --offline; cargo build -p opencode-desktop --offline; bash scripts/guardrails.sh -> 14/14 passed; cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline; bun scripts/web-clock.ts -> no std::time::Instant or SystemTime::now; node p10_manual_untracked.cjs -> manual-untracked-check: OK"
        status: pass
    human_judgment: true
    rationale: "Verification-only plan records evidence in this SUMMARY; no product change is shipped by 10-04 and no automated tests exist under packages/desktop, so a human verifies the recorded outputs rather than a test artifact."
  - id: D2
    description: "Exhaustive UI-06 code audit (AOP-01..AOP-12 / D-01..D-09 / DC-08..DC-26 truth table incl. 4/6/4 machine, transition guards, readiness/settle guards, Driver-A URL/timeout/parse, DTO privacy, bool open acceptance, focus delegation, after_stream order/now, four lifecycle disposal sites, single close hook, budgets, forbidden surfaces)"
    verification:
      - kind: other
        ref: "node p10_final_audit.cjs -> p10-final-audit: OK; node p10_story_audit.cjs -> p10-story-audit: OK mainLines=702 v11Lines=450"
        status: pass
    human_judgment: true
    rationale: "Read-only structural audit (no automated tests under packages/desktop); runtime behavior claims remain separated from static audit evidence and await real-host/human acceptance."
  - id: D3
    description: "Story variant 10 full matrix re-run on final binary: two-run determinism, viewport/stage/preview containment, six scenario lines, readout/caveats, 'i' step/'r' reset, variants 0..9 baseline 10/10 and 'i' no-op 10/10"
    verification:
      - kind: other
        ref: "node p10_story_v10.cjs --mode full -> p10-story-v10-full: OK (variants 0..9 baseline match: 10/10; i no-op: 10/10)"
        status: pass
    human_judgment: true
    rationale: "Model/Story evidence only (persists() == false, StageHeld); it is explicitly not real-host persistence, prompt-focus or human-attended proof, so no automated route may auto-pass it as those."
  - id: D4
    description: "Bounded isolated real-host synthetic observation attempt: computed result_privacy_verified=true, clean skip/cleanup, honest add_open_real_host_not_observed code when the official Add picker prerequisite is not inspect-drivable"
    verification:
      - kind: other
        ref: "node run_p10_real_host.mjs -> p10-real-host: OK result_privacy_verified=true; node run_p10_real_host.mjs --scan-only p10_real_host_result.json -> p10-real-host-scan: OK result_privacy_verified=true"
        status: pass
    human_judgment: true
    rationale: "No observation was claimed (observed {}, prerequisite_established false); human-attended focus/timeout rows stay pending (manual/human-attended) and Phase 12 ACC-05 owns real-host add-flow records."
  - id: D5
    description: "Cleanup of all T/p10-* external temp artifacts and final read-only repository hygiene gate (tracked diff 11 files, untracked add_open.rs only, staged empty, HEAD unchanged, waterline hash unchanged, commits 0)"
    verification:
      - kind: other
        ref: "T listing empty after deleting p10-*; git diff --name-only -- packages/desktop = 11 Phase 10 files; git ls-files --others .rs = add_open.rs; git diff --cached --name-only empty; HEAD 1d67a967cb51bc663fc967067221d5e117628f5b; waterline.rs SHA-256 8d6b43462ab5e5fd228e396a6d18b397856c77ff9b668b528c9d692d08111baf"
        status: pass
    human_judgment: false

duration: ~20min
completed: 2027-01-02
status: complete
---

# Phase 10 Plan 04: Final gates, UI-06 code audit, Story re-run, bounded real-host attempt and cleanup Summary

**Final tree passes feature check/clippy `-D warnings`, desktop check/build, guardrails 14/14, wasm web-clock check, exhaustive `p10-final-audit: OK`, Story variant 10 full matrix 10/10 baseline, and a bounded real-host attempt that honestly records `add_open_real_host_not_observed` (native Add picker not inspect-drivable) with computed `result_privacy_verified=true`, then removes every `p10-*` temp artifact leaving the repository untouched (`commits: 0`).**

## Performance

- **Duration:** ~20 min (single sequential execution)
- **Started:** 2027-01-02 (Phase 10 Wave 4)
- **Completed:** 2027-01-02
- **Tasks:** 2/2 (Task 1 static gates + code audit + Story full matrix; Task 2 real-host attempt + cleanup + hygiene)
- **Files modified:** 0 repository files (evidence only; this SUMMARY is the only artifact)
- **HEAD:** `1d67a967cb51bc663fc967067221d5e117628f5b` (unchanged; plan text cited `2b6f736c...`, adapted as in 10-01..10-03)
- **Final binary SHA-256:** `1ca6ed3939eaf1bbb0c9f4281ca9f14279f11935f6b71de59a2ea3eb340fee27` (`packages/desktop/target/debug/opencode-desktop`)

## Accomplishments

- Ran the complete final-tree static gate set from `packages/desktop` with `--offline`: feature `cargo check`, feature `cargo clippy --no-deps --offline -- -D warnings`, desktop `cargo check`, desktop `cargo build`, `bash scripts/guardrails.sh` (`guardrails: ok (14/14 passed in 0.4s)`), wasm32 `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline`, and `bun scripts/web-clock.ts` (`no std::time::Instant or SystemTime::now`).
- Authored and ran read-only `p10_final_audit.cjs` (`p10-final-audit: OK`) asserting the full AOP-01..AOP-12 / D-01..D-09 / DC-08..DC-26 code contract across all 12 touched paths, line budgets, forbidden-token scan and forbidden-surface diff.
- Authored and ran read-only `p10_manual_untracked.cjs` (`manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed) lines=716`) proving untracked `.rs` is exactly `add_open.rs` with no tests/mocks/wildcards/clock tokens and `#![forbid(unsafe_code)]` intact.
- Confirmed `p10-story-base/meta.json` flags include `--size 1280x2400` and re-ran `p10_story_audit.cjs` (`p10-story-audit: OK mainLines=702 v11Lines=450`) plus `p10_story_v10.cjs --mode full` (`p10-story-v10-full: OK`, variants 0..9 baseline 10/10, `'i'` no-op 10/10); zero `p10-story-run-*` leftovers.
- Authored and ran the bounded isolated real-host harness `run_p10_real_host.mjs`: sandbox created, scratch server started, 2 neutral sessions seeded, ephemeral loopback proxy forwarded 16 requests, desktop launched with `--live --server <proxy> --directory <anchor> --inspect-socket`, inspect `hello`/`tree` succeeded, clean quit via inspect `quit {confirm:true}` succeeded, all PIDs gone and sandbox deleted, `result_privacy_verified=true` computed by serialization scan and re-verified by `--scan-only` before deletion; recorded honest `add_open_real_host_not_observed` (official Add local-folder picker is an OS-native dialog outside the Rune inspect tree).
- Deleted all `T/p10-*` external temp artifacts (`p10-story-base`, `p10-verify`, any run dirs); `T` listing is empty; unrelated temp untouched; repository left uncommitted with zero source edits in 10-04.

## Task Results

1. **Task 1: Run full static gates, code audit, manual untracked check and Story full matrix on final binary** — read-only; wrote `p10_final_audit.cjs` and `p10_manual_untracked.cjs` under external temp; all gates/audits/Story matrix pass.
2. **Task 2: Real-host synthetic observation attempt, cleanup of all `p10-*` temp artifacts and final repo hygiene gate** — read-only; bounded harness attempted and honestly recorded `not_observed`; scan-only exit 0; cleanup and hygiene verified.

## [Build/check]

Commands run serially from `packages/desktop` with `--offline` (macOS adaptation of the plan's PowerShell commands; see Deviations):

- `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ...` exit **0**
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ...` exit **0** (zero diagnostics)
- `cargo check -p opencode-desktop --offline` → exit **0** (only pre-existing unrelated warnings; `opencode-desktop (lib) generated 15 warnings`)
- `cargo build -p opencode-desktop --offline` → `Finished dev profile ...` exit **0**; binary `target/debug/opencode-desktop` SHA-256 `1ca6ed3939eaf1bbb0c9f4281ca9f14279f11935f6b71de59a2ea3eb340fee27`
- `bash scripts/guardrails.sh` → `guardrails: ok (14/14 passed in 0.4s)` exit **0** (recorded from `guardrails.ps1`'s sibling script that runs the same 14 checks in `scripts/guardrails/run.mjs`)
- `bun scripts/web-clock.ts` → `web clock: 2093 files in 60 crates, no std::time::Instant or SystemTime::now` exit **0** (`web.ps1 -Check` clock marker)
- `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` → `Finished dev profile` exit **0** (`web.ps1 -Check` wasm check equivalent)
- `node --check` on `p10_final_audit.cjs`, `p10_manual_untracked.cjs`, `p10_story_audit.cjs`, `p10_story_v10.cjs`, `run_p10_real_host.mjs` → exit **0**
- Baseline `p10-story-base/meta.json` flags: `["--playground","Workspaces/Registry","--size","1280x2400"]` (includes `--size 1280x2400`) — confirmed
- `node p10_manual_untracked.cjs` → scanned untracked `.rs` paths: `packages/desktop/features/workspace-registry/src/add_open.rs`; `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed) lines=716`
- `node p10_final_audit.cjs` → `p10-final-audit: OK`
- `node p10_story_audit.cjs` → `p10-story-audit: OK mainLines=702 v11Lines=450`
- `node p10_story_v10.cjs --mode full` → `variant10 default: trace_sha256=e64ee46e4478225d5de56d99ce46c35e094831e38ef28cbb79e61b61f248604a nonSide_sha256=cc4244a3de9abc6aab6acf34399684e4d13eae7c772c556fe1d94019bbbb199f runs_equal=true`; `variants 0..9 baseline match: 10/10; i no-op: 10/10`; `p10-story-v10-full: OK` exit **0**
- Leftover `p10-story-run-*` scratch dirs after Story run: **none**

### Repo diff confirmation

- `git diff --name-only -- packages/desktop` (sorted, 11 files = 10-01..10-03 cumulative Phase 10 files): `apps/desktop/src/stories/shell/workspace_registry.rs`, `apps/desktop/src/stories/shell/workspace_registry/v11.rs`, `apps/desktop/src/workspace/registry.rs`, `apps/desktop/src/workspace/registry/probe.rs`, `features/workspace-registry/src/actions.rs`, `availability.rs`, `host.rs`, `lib.rs`, `session_cache.rs`, `sessions.rs`, `state.rs`.
- Pre-existing `features/workspace-registry/src/waterline.rs` is committed at HEAD `1d67a967...` (not dirty in this checkout); its SHA-256 is unchanged `8d6b43462ab5e5fd228e396a6d18b397856c77ff9b668b528c9d692d08111baf` (plan's expected `8D6B4346...`; plan's PowerShell check assumed it appeared in the tracked diff as a 12th entry).
- Untracked `.rs` under `packages/desktop`: exactly `packages/desktop/features/workspace-registry/src/add_open.rs`.
- Staged diff: empty (`git diff --cached --name-only` none). HEAD: `1d67a967cb51bc663fc967067221d5e117628f5b`. `commits: 0`; zero `git add`/`git commit`/branch mutations; zero repository source edits by 10-04.

## [Code audit]

`p10_final_audit.cjs` (read-only, comment-stripped, brace-matched; prints `p10-final-audit: OK`):

### AOP-01..AOP-12 truth table

| ID | Evidence asserted / observed |
|---|---|
| AOP-01 | `transition_add_open` pure (zero `tx.`/`host.`/`registry_mut`/`storage_write`/`open_session`/`open_draft_in`); `ADD_OPEN_TIMEOUT_SECS = 10.0`; `WatchTimedOut` guard `now >= due` in `Awaiting|Opening` → `Failed + WatchStop`; `SessionsReady` produces `Opening` preserving `due,` with **no `WatchStop`**; `Registered` matches any previous state `(_, AddOpenEvent::Registered {`; Story variants show 9.999s unchanged vs 10.0s failed. |
| AOP-02 | `classify_add` branches: `Rejected` (no registry / `!registrable || key.is_empty()`), `DuplicateVisible { key }` (visible entry), `Restored { key }` (removed entry), `AddedNew { key }`. |
| AOP-03 | `Opened` matches only `Opening` → `Idle + WatchStop`; `next_event` `Opening` arm emits only `WatchTimedOut` (no `SessionsReady`/`Opened`/`OpenFailed`) so one open dispatch per `Opening`; `poll` dispatches `OpenRecent`/`OpenDraft` once per effect. |
| AOP-04 | `Registered` any-state replacement; `SessionsReady`/`WatchTimedOut`/`OpenFailed`/`Opened` guards require `event_attempt == attempt`; `apply_picked_directory` mints `attempt` from `next_token` and sends `AddOpenEvent::Registered`. |
| AOP-05 | `AddOpenEffect` exactly `WatchStart`/`WatchStop`/`OpenRecent`/`OpenDraft` (no `Toast`/`Dialog`/`Persist`/`Scroll` token anywhere in `add_open.rs`). |
| AOP-06 | `OpenRecent` opens raw `session_id` via `open_session`; `OpenDraft` opens normalized visible `directory` via `open_draft_in`; truthful `bool` acceptance decides `Opened` vs `OpenFailed`. |
| AOP-07 | 10s deadline from `Registered` (`due = now + ADD_OPEN_TIMEOUT_SECS`); `SessionsReady` preserves `due`; `Session` fetch `Duration::from_secs(8)` bounded below deadline. |
| AOP-08 | `next_event` `availability.row_settled(&dir_key) == Some(false)` → `OpenFailed` (silent `Failed + WatchStop`, no UI effect); `opening_precheck` rejects `is_unavailable`. |
| AOP-09 | `Registered` any-state replaces `Awaiting` or `Opening` with new attempt/deadline (rapid consecutive add; Story replacement trace `replace2_due=13 replace3_state=Awaiting replace3_due=14`). |
| AOP-10 | `Disposed` → `Idle` (+ `WatchStop` when `Awaiting`/`Opening`); `dispose` resets every scope; four lifecycle disposal sites wired. |
| AOP-11 | `next_event` defer gate `state.dialog.is_open() \|\| !matches!(state.menu, MenuState::Closed) \|\| !state.pending_picks.is_empty()` returns `None`; deadline check `now >= due` precedes defer gate (deadline still elapsed); picker cancel `let Some(directory) = directory else { return; };` is a token-isolated no-op. |
| AOP-12 | `dispatch_open_draft` calls `host.focus_composer(tx)` only inside `if accepted { ... }` after `open_draft_in`; `dispatch_open_recent` has no draft guard and no `focus_composer`; Story `StageHeld` caveat explicitly states prompt focus is NOT proven there. |

### D-01..D-09 / DC-08..DC-09 / DC-22..DC-26 truth table

| ID | Evidence asserted |
|---|---|
| D-01 | `next_event` identity/row-visibility guards then `host.add_open_intent() != intent` → `Disposed` before deadline/defer/open; `AddOpenIntent` fields exactly `route_tag:u8, route_id:u64, tab_uid:u64, composer_text:u64, draft_dir:u64, draft_has_content:bool` (no `String`, no all-tabs revision); adapter hashes route/tab/composer text via `intent_hash` (no `self.tabs`/`revision`/`to_string`). |
| D-02 | Defer gate keeps waiting (no `SessionsReady`) while dialog/menu/pending picker open; deadline not reset; cancel picker early-return delegation in `actions.rs`. |
| D-03 | `dispatch_open_draft`: `now_intent.route_tag == 3 && now_intent.draft_has_content` → `Disposed` before `host.open_draft_in(&server, &directory, tx)`; `focus_composer` only after accepted. |
| D-04 | `apply_picked_directory` `AddOutcome::Restored` → `waterlines.borrow_mut().remove(&key)` (memory-only, guarded `if restored && let Some(scope_state)`); `add_folder_in` single `apply_change`, `doc.register` + `doc.set_expanded(&key, true)`, returns `bool`. |
| D-05 | `opening_precheck` verifies `registry_enabled`, scope/server/generation/attempt, visible non-removed row, `row_settled(&dir_key) != Some(true)`, `is_unavailable`, dialog/menu/picker; `target_live` accepts `fetched_session_ids.contains(session_id)` OR `rows.iter().any(|row| row.id == session_id)`; adapter `open_draft_in` = active + registry_mode + `Route::Draft(_)` + `!location_missing::replaces_composer(self)`; `open_session` = `with_server(self, server, ...).is_some()`; `focus_composer` = `focus_session_entry(true, tx.focus_visible(), tx)`. |
| D-06 | `SessionStore::loaded_rows` guard `self.server.as_ref() != Some(server) \|\| self.reload != ReloadState::Idle` then `RowLoad::Loaded { rows, .. } => Some(Rc::clone(rows))` else `None`; `AvailabilityState::row_settled` rejects `in_flight.contains_key(key) \|\| queue.iter().any(...)` + `Unprobed`/`Probing`, `Inconclusive { last, .. } => Some(*last == KnownAvailability::Available)`; `ScopeAvailability::row_settled` forwards. |
| D-07 | `after_stream` order strictly `availability::poll` < `sessions::flush_loads` < `sync_spelling` < `waterline::lift` < `add_open::poll(host, now, tx)` < `scroll::drain(host, now, tx)`; real-`now` signatures for `poll`/`after_stream`/`prepare`, `poll_host_steps(host, now, tx)` → `drain_picked(host, now, tx)`, schedule closures `|s, now, tx| ...::poll/after_stream(s, now, tx)`; disposal in `clear_disabled_state`, scope-change block (add_open Idle + fetched clear + wake cancel), `session_reconnected`, `probe::close_window` (clears `done_sessions` + `dispose(app)`); single `builder.add_close("workspace_registry.close", probe::close_window)` and no other `add_close(`; `ADD_OPEN_WAKE_KEY = WakeKey::new(0x7773_616f_3030_3031)` unique in `packages/desktop`; `after_stream` early arms flush `pending_add_open_wake_cancel` and cancel `ADD_OPEN_WAKE_KEY` (2 sites). |
| D-08 | `add_open.rs` owns machine/poll/dispose; `host.rs` has bool `open_draft_in`/`open_session`, `focus_composer`, `add_open_intent`, `request_add_open_fetch`/`drain_add_open_fetches` defaults, fetch DTOs `AddOpenFetchRequest`/`AddOpenFetchCompletion`/`FetchedRows` derive neither Debug nor Clone, no `SessionInfo`/`probe_client`/standalone `Server`; `model.rs` and other forbidden feature files unchanged; feature `lib.rs` `#![forbid(unsafe_code)]`; `actions.rs` picker closure receives `now` and delegates `apply_picked_directory`. |
| D-09 | `p10_story_audit: OK mainLines=702 v11Lines=450`; Story variant 10 full matrix OK (see Model/Story section); baseline flags include `--size 1280x2400`. |
| DC-08 | Enums exactly 4 states (`Idle/Awaiting/Opening/Failed`), 6 events (`Registered/SessionsReady/WatchTimedOut/Opened/OpenFailed/Disposed`), independent `attempt` from `next_token`, `Disposed` → `Idle`, `Failed` replaceable by new `Registered`. |
| DC-09 | Effects exactly 4 (`WatchStart/WatchStop/OpenRecent/OpenDraft`), zero Toast/Dialog/Persist/Scroll; no cold-start/`register()` trigger (`apply_picked_directory` only from picker completion); defer gate prevents preemption; picker cancel token-isolated. |
| DC-22 | `probe.rs` URL literal `/api/session?directory={}&parentID=null&archived=false&order=desc&limit=50` (native + wasm, count 2), `opencode_search::query::percent_encode`, `Duration::from_secs(8)`, `SessionInfo::parse_sessions_bytes`, raw `RawSessionFetch`/`RawSessionResult` in `done_sessions`, `ReplyGuard<T>` with `Drop` fallback + `finish`, fallback pushed to `done_sessions`, drain uses shared `super::registry_session`; `target_live` accepts fetched-or-loaded membership. |
| DC-23 | Deterministic `opening_precheck` + truthful bool `open_draft_in`/`open_session` adapter returns; `true` → `Opened`, `false` → `OpenFailed`. |
| DC-24 | `apply_picked_directory` proceeds with single `add_folder_in` only for `AddedNew`/`Restored`; `Restored` clears only in-memory waterline entry; `DuplicateVisible` does not touch `expanded`. |
| DC-25 | `DuplicateVisible`/`Rejected` early-return **before** `add_folder_in` (single call, no storage write, no attempt invalidation). |
| DC-26 | `next_event` waits on `availability.row_settled` (`Some(false)` → `OpenFailed`, `None` waits) then `loaded_rows(server, &dir_key)` then matching `add_open_fetched` attempt before `SessionsReady`. |

### Line budgets (raw lines, actual vs target / hard 800)

| File | Actual | Target | Hard |
|---|---:|---:|---:|
| `features/workspace-registry/src/add_open.rs` | 716 | 760 | 800 |
| `features/workspace-registry/src/actions.rs` | 738 | 760 | 800 |
| `features/workspace-registry/src/availability.rs` | 521 | 525 | 800 |
| `features/workspace-registry/src/host.rs` | 194 | 220 | 800 |
| `features/workspace-registry/src/lib.rs` | 592 | 620 | 800 |
| `features/workspace-registry/src/session_cache.rs` | 445 | 450 | 800 |
| `features/workspace-registry/src/sessions.rs` | 496 | 510 | 800 |
| `features/workspace-registry/src/state.rs` | 531 | 545 | 800 |
| `apps/desktop/src/workspace/registry.rs` | 634 | 640 | 800 |
| `apps/desktop/src/workspace/registry/probe.rs` | 553 | 600 | 800 |
| `apps/desktop/src/stories/shell/workspace_registry.rs` | 702 | 720 | 800 |
| `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | 450 | 520 | 800 |

- Zero `#[test`/`cfg(test`/`use crate::*`/`std::time::Instant`/`SystemTime`/`allow(dead_code)` tokens in all 12 touched paths; no `add_*` sibling modules (only `add_open.rs`); `model.rs`/Cargo/order/mod and all forbidden surfaces have empty `git diff --name-only`.

## [Model/Story — persists()==false]

Re-run on the final binary `1ca6ed3939eaf1bbb0c9f4281ca9f14279f11935f6b71de59a2ea3eb340fee27` with baseline flags `["--playground","Workspaces/Registry","--size","1280x2400"]`. Model/Story evidence only — never real-host persistence, prompt-focus, or human-attended evidence.

- Two independent default variant 10 runs equal: `trace_sha256=e64ee46e4478225d5de56d99ce46c35e094831e38ef28cbb79e61b61f248604a`, `nonSide_sha256=cc4244a3de9abc6aab6acf34399684e4d13eae7c772c556fe1d94019bbbb199f`, `runs_equal=true`.
- Geometry: `viewport=[1280,2400]`, `story-stage` height `2400`, `preview_box=[248,1745.25,720,240]` (height 240, contained in both stage rects).
- Default readout: `doc entries=2 expanded={"/work/ao-open":true} route=story-fixture (no official open in Story) scenario=0 last_outcome=AddedNew last_attempt=1`; default detail starts `Add auto-open detail [0]` + `awaiting: registered@0.0 state=Awaiting fx=WatchStart`; root evidence line contains `persists() == false`; caveat contains `StageHeld`, `prompt focus is NOT proven here`, `not real-host persistence or human-attendance evidence`; `Last operation: none changed: none`; `registry-add-open-v11`/`-trace`/`-live-preview`/`-preview-box` keys present; zero `registry-row-session:` elements.
- Six exact scenario lines present (deadline ~9.999s/10.0s Awaiting+Opening with `SessionsReady` preserving `due` and `ready_watch_stop=false`; replacement/stale attempt ignored; Disposed→Idle+WatchStop and new Add after Disposed/Failed; classify AddedNew/Restored/DuplicateVisible/Rejected; unavailable OpenFailed silent / Opened Idle / one open effect per Opening; effect taxonomy exactly `OpenDraft,OpenRecent,WatchStart,WatchStop` with no Toast/Dialog/Persist/Scroll variant) and all `AOP-01`..`AOP-12` tags appear in trace labels.
- `'i'` steps detail `[0]->[1]->[2]` with readout `scenario=0->1->2` (`last_outcome=Restored last_attempt=3` then `DuplicateVisible last_attempt=2`); `'r'` resets detail to `[0]` with readout equal to default and note cleared (`Last i step: none (press i to step auto-open scenarios)`).
- Variants 0..9: non-side SHA-256 equal to baseline **10/10** (`v0 d4090150…`, `v1 dfc10136…`, `v2 75daa164…`, `v3 20d90ff2…`, `v4 57106cf8…`, `v5 7e95c9d7…`, `v6 1f81dab2…`, `v7 44555e16…` (settled no-op compare `b74b23d0…`), `v8 2a655c5b…`, `v9 d0445521…`); `'i'` no-op **10/10** (`p10-story-v10-full: OK`).
- `story_focus_tree_not_observable`: Story stage holds focus (`StageHeld`), prompt focus is NOT proven here; no real-host/human-attended claim is made.

## [Real-host — synthetic-attendance]

Bounded isolated harness `run_p10_real_host.mjs` (Node ESM built-ins only) attempted against the final binary `1ca6ed3939eaf1bbb0c9f4281ca9f14279f11935f6b71de59a2ea3eb340fee27` in a fresh sandbox `T/p10-gate-run-*` with neutral dirs (`ao-recent`, `ao-empty`, `ao-a`, `ao-b`, `ao-typing`), isolated `RUNE_DIRS_ROOT`/`HOME`/`XDG_*`/`TMPDIR`, scratch `OPENCODE_DB`, random in-memory Basic token, ephemeral loopback proxy, desktop launched `--live --server <proxy> --directory <anchor> --inspect-socket`.

**Observed prerequisites (only what was actually established):**

- `binary_present=true`, `scratch_server_started=true`, `scratch_sessions_seeded=true` (`scratch_session_count=2` via official `POST /api/session` on the neutral recent dir), `desktop_launched=true`, `inspect_socket_appeared=true`, `inspect_hello=true`, `inspect_tree=true`, `clean_quit_via_inspect=true`, proxy forwarded `proxy_requests_observed=16`.
- `official_add_picker_drivable=false` — the official Add local-folder picker for the app's own/loopback server is the OS-native folder dialog (outside the Rune inspect tree), so the official Add flow cannot be exercised without a forbidden raw Registry write.

**Result (`p10_real_host_result.json`, sanitized):**

- `schema: p10-add-open-real-host-v1`, `attendance: Real-host — synthetic-attendance`, `prerequisite_established: false`
- `observed_checks_pass: false`, `observed: {}`, `failed_observed_checks: []`
- `not_observed: ["add_open_real_host_not_observed: official Add local-folder picker is an OS-native dialog outside the Rune inspect tree; the official Add flow cannot be exercised without a forbidden raw Registry write"]`
- No observation was claimed for recent-session add, empty-directory draft/focus, rapid A→B only-last, picker cancel zero-write, typing-during-wait non-hijack, or silent 10s timeout; no diagnostic build hook was used and no rebuild occurred.
- Cleanup: `sandbox_removed=true`, `server_pid_gone=true`, `desktop_pid_gone=true` (only sandbox-spawned PIDs stopped; clean quit via inspect).
- **Privacy evidence (T-10-18):** `result_privacy_verified` computed value = `true` (from the serialization privacy scan, never hardcoded); verbatim `--scan-only` output: `p10-real-host-scan: OK result_privacy_verified=true` (exit 0 before any temp deletion).
- Phase 12 `ACC-05` owns real-host UI-06 add-flow records when not observed here.
- **Human-attended rows (kept literally):** prompt focus observation (~0.5s / ~2s) `pending (manual/human-attended)`; live silent 10s timeout `pending (manual/human-attended)`; zero cross-class upgrades.

## Edge probe / prohibition accounting

All 17 SPEC-less edge-probe items remain flagged assumptions in `10-01-PLAN.md` (9) and `10-02-PLAN.md` (8); this plan adds verification coverage only and upgrades none to a plain truth. All kept prohibitions across plans are descriptor-less flagged-unverified entries in `must_haves.prohibitions`; no resolved-edge claims are made here (D-10).

## Cleanup confirmation

- All Phase 10 external temp artifacts under `T` (`p10-story-base`, `p10-verify`, any `p10-story-run-*`, `p10-gate-run-*`, any other `p10-*`) deleted; post-cleanup `T` listing is empty (remaining `p10-*` count 0); unrelated temp dirs untouched.
- Zero repository source edits by 10-04; zero `git add`/`git commit`; `commits: 0`.

## Deviations from Plan

- **Platform/checkout adaptation (Rule 3 - blocking):** Plan verification blocks were Windows PowerShell 7 (`C:/Users/theso/...`, `opencode-desktop.exe`, `pwsh scripts/guardrails.ps1`, `pwsh scripts/web.ps1 -Check`, HEAD `2b6f736c...`). This checkout is macOS without `pwsh`; verification ran as equivalent bash/Node checks (approved temp `/private/var/folders/.../T/opencode`): `bash scripts/guardrails.sh` → `14/14 passed`; `web.ps1 -Check` adapted as `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts` clock marker; binary is `target/debug/opencode-desktop` (no `.exe`). Actual HEAD is `1d67a967...`; `waterline.rs` is committed at HEAD and hash-unchanged so the tracked diff is 11 files rather than the plan's 12-entry allowed list.
- **Honest fallback `observed_checks_pass` (Rule 2 - honesty/precedence):** The plan's fallback template shows `observed_checks_pass:true` with `observed:{}`, but the plan's own prohibition forbids claiming `observed_checks_pass:true` when the prerequisite was not established. The stricter prohibition was applied: `prerequisite_established:false`, `observed_checks_pass:false`, `observed:{}`, `not_observed:[add_open_real_host_not_observed: ...]`, `failed_observed_checks:[]` (no contradiction observed; simply no observation claimed).
- **macOS real-host isolation adaptation:** Sandbox isolation used the macOS env recipe (`RUNE_DIRS_ROOT`, `OPENCODE_RUNE_HOME`, isolated `HOME`/`TMPDIR`/`XDG_*`, `OPENCODE_DB` scratch server DB, `OPENCODE_BROWSER_MOCK_KEYCHAIN=1`) instead of Windows `USERPROFILE/APPDATA/LOCALAPPDATA`; the scratch server was the installed `opencode serve` on an isolated DB; the native folder picker prerequisite was recorded as unavailable rather than fabricating a synthetic add bypass.
- **`commits: 0`:** Per plan D-10 and global `AGENTS.md`, no task or metadata commits were made.

## Issues Encountered

- No blocking issues. All static gates, code audit, manual untracked check and Story full matrix passed on the final binary. The real-host synthetic observation could not establish the official Add picker prerequisite and is recorded honestly as `add_open_real_host_not_observed`; human-attended focus/timeout rows remain `pending (manual/human-attended)`.

## Next Phase Readiness

- Phase 10 verification evidence is complete and separated by class: Build/check, Code audit, Model/Story (`persists()==false`), Real-host synthetic attempt (honest `not_observed`), cleanup, and repo hygiene (`commits: 0`, zero 10-04 edits).
- Remaining Phase 10 obligations outside this plan: Phase 12 `ACC-05` owns real-host UI-06 add-flow records when not observed here; human-attended focus/timeout rows stay pending.

---

*Phase: 10-ui-06-driver*
*Completed: 2027-01-02*

## Self-Check: PASSED

- `10-04-SUMMARY.md` written with separated evidence classes; final binary SHA-256 `1ca6ed3939eaf1bbb0c9f4281ca9f14279f11935f6b71de59a2ea3eb340fee27`; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; `commits: 0`.
- Feature check/clippy `-D warnings`, desktop check/build, guardrails `14/14 passed`, wasm32 web check + web-clock marker (`no std::time::Instant or SystemTime::now`), `p10_manual_untracked` OK, `p10-final-audit: OK`, `p10-story-audit: OK mainLines=702 v11Lines=450`, `p10-story-v10-full: OK` all exit 0.
- Real-host harness `p10-real-host: OK result_privacy_verified=true`; `--scan-only` output `p10-real-host-scan: OK result_privacy_verified=true` exit 0 before cleanup; not_observed code recorded verbatim; human rows `pending (manual/human-attended)`.
- `T/p10-*` cleaned (count 0); tracked diff 11 Phase 10 files + unchanged pre-existing `waterline.rs` (SHA-256 `8d6b4346...`); untracked `.rs` only `add_open.rs`; staged empty; zero git mutations.
- STATE.md, ROADMAP.md updated via `gsd_run query` state/roadmap verbs; no `git add`/`git commit` performed.
