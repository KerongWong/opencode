---
phase: 08-reg-10-row-open
plan: "03"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, gate-g, real-host, synthetic-attendance, r-loc, sqlite-sha256, AVL-01, AVL-04]
requires:
  - phase: 08-reg-10-row-open (Plan 08-02, Wave 2)
    provides: Wave 2 8A adapter R-LOC probe transport (probe.rs), fixed K=4 pools, ScopeAvailability runtime driver wired into after_stream/session_reconnected/scope-leave/mode-off with recorded binary SHA 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501
provides:
  - Early Real-Host Hard Gate G PASS on exact Wave 2 binary SHA-256 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501 with G1-G9 honesty equations all true
  - Non-vacuous external-proxy probe evidence (45 /api/fs/list requests, 5 verified rounds, 9 rows incl. 4 collapsed, fixed non-row L, max inflight 4, R1 max 4 under 150ms delay) and zero official/Registry mutation
  - Retained external-temp Gate G harness/result/build-info in T/p8-gate for Plan 08-07 reuse
affects: ["08-04 Batch 8B non-view consumers (hard Gate G precondition)", "08-05 Batch 8B UI/quick-new consumers", "08-07 final-binary Gate G re-run via retained T/p8-gate scripts"]
actuals:
  tokens: 53455
  basis: touched
  tasks: 2
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - "No-git sequential execution: zero git mutations/commits, `commits: 0` top-level and `actuals`, no `plan_head_before`/`plan_head_after`, zero repository source files modified (`files_modified: []`)"
    - External-temp Node built-ins-only Gate G harness (run_gate_g.mjs, proxy_lib.mjs, inspect_lib.mjs, verify_gate_g.cjs, p03_gate_static_check.cjs) with two-boot mode-off quiesce baseline, isolated scratch opencode serve v2.7.0 (explicit OPENCODE_DB=opencode.db), external loopback streaming read-only proxy, two independent SSE taps, and in-memory-only raw path logging
    - Offline SQLite full-row canonical SHA-256 (project 14 cols, worktree 4 cols, session_v2) + client workspace-registry.v1 hex/updated_at/expanded byte identity verification across pre-probe baseline and post-exit read-only reopens
    - Gate G result.json strict honesty equations independently recomputed by verify_gate_g.cjs with live binary SHA/build-info binding, spawned-PID ESRCH checks, on-disk sandbox absence, protected manifest and git scope checks
key-files:
  created: []
  modified: []
key-decisions:
  - Gate G passed on exact Wave 2 binary SHA 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501 with gate_g_pass true, all G1-G9 honesty equations true and zero repository source edits (files_modified [])
  - Reconnect proof used proxy-sse-drop-warm-backend (primary warm-backend SSE drop; no backend-restart fallback needed, baseline_recomputed_after_server_restart false)
  - L warm-up method was desktop-official-startup (desktop startup populated non-empty debug.location before baseline; no manual GET /api/config warm-up was required)
  - Per planner contract, scope re-entry fresh-cycle evidence uses custom-mode-off-on-fresh-cycle (Custom mode off then on via Settings General mode cards) plus the real stream reconnect, rather than claiming a multi-server scope-switch UI click
  - Offline SQL seed Method A inserted the pre-archived project row (time_archived 1700000000000) plus git project and worktree rows while server was stopped; two fixture sessions (ses_p8_gate_fixture_a/b) were created via POST /api/session on the already-seeded official-git location BEFORE Boot 1 baseline so session_v2 baseline was non-empty while zero session mutations occurred in measured windows
  - Gate G harness scripts, manifest, build-info and result.json are retained under external-temp T/p8-gate for Plan 08-07 final-binary re-run; zero transport source fixes were required and zero git mutations were performed
patterns-established:
  - "Two-boot mode-off quiesce Gate G baseline separates desktop official startup mutations from probe-attributed mutations while an external loopback proxy proves non-vacuous R-LOC probe execution in memory"
  - "Separated evidence headings [Build/check], [Code audit], [Real-host — synthetic-attendance] with explicit synthetic-attendance boundary and no human-attendance claims"
  - "No-git sequential execution with retained external-temp verification artifacts and non-git tracking close-out only after SUMMARY status complete"
gate_g_pass: true
gate_g_binary_sha256: "7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501"
requirements-completed: []
coverage:
  - id: D1
    description: "Full Windows static/build [Build/check] gates and Task 1/Task 2 verbatim PowerShell automated subshells: feature cargo check/clippy -D warnings, desktop cargo check/build, guardrails 14/14, web.ps1 -Check clock marker, p03 gate static verify, verbatim PITFALLS 1.1 manual untracked check, protected 21/21 SHA, line caps, locale/Cargo/forbidden/staged diffs empty, HEAD unchanged"
    requirement: null
    verification:
      - kind: other
        ref: "Verbatim Task 1 (08-03-PLAN.md:370) and Task 2 (08-03-PLAN.md:422) PowerShell <automated> subshells exited 0: feature cargo check 3.28s and clippy -D warnings 3.16s with 0 diagnostics; desktop cargo check 4.50s (pre-existing warnings only) and cargo build 4.42s; guardrails 14/14 passed (2.2s); web.ps1 -Check exit 0 with web clock: 2091 files in 60 crates, no std::time::Instant or SystemTime::now; p03-gate-static: OK (GATE_FIX_FILES=[]); protected-sha256: OK (21/21); manual-untracked-check: OK; line caps all OK; git diff --cached empty; HEAD cf72f7af77832c575d4f1827f26dc918909bfe75"
        status: pass
    human_judgment: false
  - id: D2
    description: "[Code audit] p03_gate_static_check.cjs --verify manifest identity (508 files), allowed-fix line-multiset audit (GATE_FIX_FILES=[]), disposition SHAs, protected manifest, probe/availability static transport invariants recap (not runtime proof)"
    requirement: null
    verification:
      - kind: other
        ref: "node T/p8-gate/p03_gate_static_check.cjs --verify printed GATE_FIX_FILES=[] (zero allowed transport files changed), protected-sha256: OK (21/21), all 10 line counts, p03-gate-static: OK (exit 0); 508-file pre-gate manifest byte-identical including view.rs/focus.rs/actions.rs/sessions.rs/state.rs/host.rs/model.rs/session_cache.rs/Story v11.rs/locales/allow files; 03/04 disposition SHA constants match; git staged empty and HEAD unchanged"
        status: pass
    human_judgment: false
  - id: D3
    description: "[Real-host — synthetic-attendance] Early Real-Host Hard Gate G on exact Wave 2 binary SHA-256: G1-G9 honesty equations all true, non-vacuous 45 probe /api/fs/list requests across 5 rounds, fixed non-row L, max concurrency 4, zero project.updated SSE, project/worktree/session_v2 full-row SHA + counts identical, archived time_archived 1700000000000 unchanged, client workspace-registry.v1 value/updated_at/expanded byte-identical, clean process/sandbox teardown"
    requirement: AVL-04
    verification:
      - kind: other
        ref: "node T/p8-gate/run_gate_g.mjs --out T/p8-gate/result.json exited 0 (started 2026-12-31T04:02:41.597Z finished 2026-12-31T04:03:37.117Z); node T/p8-gate/verify_gate_g.cjs T/p8-gate/result.json exited 0 printing p03-gate-g-check: OK: gate_g_pass true, gates G1..G9 all true, binary_sha256=7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501, probe_fs_list_requests_total=45, rounds_verified_count=5, max_inflight_fs_list=4, r1_max_inflight_fs_list=4, project_count=7, worktree_count=2"
        status: pass
    human_judgment: true
    rationale: "Gate G runs are agent-driven native --live desktop windows with synthetic inspect RPC input/tree sampling and isolated external-temp scratch processes/DBs; they prove real-host transport non-mutation under synthetic attendance only and never constitute human-attended visual, UIA, theme, RTL or reduced-motion acceptance."
duration: 50 min
completed: 2026-12-31
status: complete
---

# Phase 08 Plan 03: Batch 8A Early Real-Host Hard Gate G Summary

**Passed the mandatory Early Real-Host Hard Gate G on exact Wave 2 binary SHA-256 `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501`: G1–G9 all true with non-vacuous external-proxy probe evidence (45 `/api/fs/list` requests, 5 verified rounds, 9 rows including 4 collapsed, fixed non-row `L`, max concurrency 4 under 150 ms delay), zero official/Registry mutation, clean process/sandbox teardown, zero repository source edits and zero git mutations.**

## Performance

- **Duration:** ~50 min
- **Started:** 2026-12-31T~03:15Z (approx.; external-temp p8-gate harness authored from 03:47Z)
- **Completed:** 2026-12-31T~04:05Z (UTC; successful Gate G run 04:02:41.597Z–04:03:37.117Z, non-git tracking close-out same session)
- **Tasks:** 2/2
- **Files modified:** zero repository source files (`files_modified: []`); only this `08-03-SUMMARY.md` plus external-temp harness artifacts under `T/p8-gate/` (`T` = approved external temp root, no personal username in result or summary). Zero commits.

## Accomplishments

- D1 `[Build/check]`: Passed both verbatim PowerShell `<automated>` gates (Task 1 and Task 2, exit 0): feature `cargo check`/`clippy --no-deps -- -D warnings` (0 diagnostics), desktop `cargo check`/`cargo build --offline`, `pwsh scripts/guardrails.ps1` `14/14 passed`, `pwsh scripts/web.ps1 -Check` exit 0 with `no std::time::Instant or SystemTime::now`, `p03_gate_static_check.cjs --verify` `GATE_FIX_FILES=[]` `p03-gate-static: OK`, `protected-sha256: OK (21/21)`, verbatim PITFALLS §1.1 `manual-untracked-check: OK`, all 10 line caps OK, locale/Cargo/forbidden/staged diffs empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- D2 `[Code audit]`: `p03_gate_static_check.cjs --verify` proved all 508 pre-gate manifest files byte-identical (including `view.rs`, `focus.rs`, `actions.rs`, `sessions.rs`, `state.rs`, `host.rs`, `model.rs`, `session_cache.rs`, all Story files including `v11.rs`, all locale JSON and all allow/exception files), zero allowed-fix file changes (`GATE_FIX_FILES=[]`), exact `03`/`04` disposition SHAs, protected manifest 21/21, untracked status of `availability.rs`/`probe.rs` and tracked baseline `scroll.rs`/`v11.rs`, and exact HEAD/staged state.
- D3 `[Real-host — synthetic-attendance]`: Gate G passed on recorded binary SHA `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501`: all G1–G9 honesty equations true; `project` 7→7 rows with identical full-row SHA-256 `9c4671d650af7d89aab5086a8192f9f845a08d8976281aae860db8d4cbe9d389`, `worktree` 2→2 identical `49af13673f2b155be06b353201fbdf7ac592bcf00a8bba690797eb5f29a7f64c`, `session_v2` 2→2 identical `608bdc3a8fa89d8b829cd59e34cea9f3e04c188addfecf65da9bc29dfbe65d2d`, `archived time_archived` `1700000000000` unchanged, client `workspace-registry.v1` value SHA `5765efbb8e6f0b6874852be9de692d13cc9accf5723997003661d8b6a41b7f68` / `updated_at` `1798800000000` / expanded SHA `9548ca6f65bd6d301135839440389d4064e3b2b5f141565ea36b048dd8cd5368` byte-identical, zero `project.updated` proxy/direct SSE events, and all spawned processes/sandboxes cleaned.

## Files Created/Modified

- **Repository source files created or modified:** NONE (`files_modified: []`). Zero `.rs`, locale JSON, Story, Cargo manifest, allow/exception or historical disposition files edited; `git diff --cached --name-only` empty; HEAD unchanged at `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- **Plan summary:** `.planning/phases/08-reg-10-row-open/08-03-SUMMARY.md` (this file; uncommitted created by plan output).
- **External-temp only (not repository files; retained for Plan 08-07 reuse), under `T/p8-gate/` where `T` is the approved external temp root `<external-temp>/opencode`:** `run_gate_g.mjs`, `proxy_lib.mjs`, `inspect_lib.mjs`, `verify_gate_g.cjs`, `p03_gate_static_check.cjs`, `pre-gate-repo-sha.json` (508 entries), `pre-fix-copy/` (4 allowed-fix copies), `build-info.json`, `result.json`. Existing `T/p8-story-base/` and `T/p8-verify/` left read-only/intact.
- **Tracking files updated after `status: complete` and `## Self-Check: PASSED` via official non-git `gsd-tools.cjs query` verbs only (never `gsd_run query commit`):** `.planning/ROADMAP.md` (`roadmap.update-plan-progress`) and `.planning/STATE.md` (`state.advance-plan`, `state.update-progress`, `state.record-metric`, `state.add-decision`, `state.record-session`). `.planning/PROJECT.md` and `.planning/REQUIREMENTS.md` never modified (read-only `requirements.ready-ids` only; `requirements.mark-complete` intentionally NOT run in 08-03).

## Task Commits

No commits were created because root `AGENTS.md` and the orchestrator override forbid `git add`/`git commit` and every git mutation; all edits (only this SUMMARY; zero repository source edits) are left uncommitted, `git diff --cached --name-only` was empty after every task/gate and HEAD stayed `cf72f7af77832c575d4f1827f26dc918909bfe75`.

1. **Task 1: Author and syntax-check external Gate G harness and run 8A static gates with binary baseline** — `—` (not committed by instruction)
2. **Task 2: Execute Gate G on 8A binary with bounded transport-only repair loop and strict result checker** — `—` (not committed by instruction)

## Decisions Made

- Gate G passed on the exact Wave 2 binary SHA `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501`; `result.json` `gate_g_pass: true`, `gates` G1–G9 all true, `binary_sha256_consistent: true`, `build-info.json` `binary_sha256` equal to on-disk binary, and zero repository source edits (`files_modified: []`).
- `reconnect_method`: `proxy-sse-drop-warm-backend` (primary warm-backend SSE drop; `reconnect_new_sse_connection_observed: true`; backend-restart fallback not used, `baseline_recomputed_after_server_restart: false`).
- `l_warmup_method`: `desktop-official-startup` (desktop startup itself populated non-empty `debug.location` before baseline; no manual `GET /api/config` warm-up was needed).
- `scope_reentry_method`: `custom-mode-off-on-fresh-cycle` — per the planner contract, Gate G scope re-entry fresh-cycle evidence uses the Custom mode off/on cycle reset (Settings General mode cards `new-nav-mode-tabs` then `new-nav-mode-registry`) plus the real stream reconnect round, and does not claim a multi-server scope-switch UI click.
- Offline SQL seed Method A: while the isolated server was stopped, pure SQL inserted the pre-archived official project row (`id=prj_neutral_archived_seed`, `time_archived=1700000000000`), the git project row (`id=prj_neutral_git_seed`) and one `worktree` row (`count=2` at baseline after startup project rows). Two fixture sessions (`ses_p8_gate_fixture_a`, `ses_p8_gate_fixture_b`) were created via direct `POST /api/session` on the already-seeded `official-git` location before Boot 1 baseline so `session_v2` baseline was non-empty (`session_count_before: 2`) while measured probe windows contained zero session mutations.
- Gate G harness scripts, manifest, `build-info.json` and `result.json` are retained under `T/p8-gate/` for Plan 08-07 final-binary re-run; no transport source fix was needed and no git mutation was performed.

## Deviations from Plan

None - plan executed exactly as written (zero repository source files edited; `files_modified: []`; `GATE_FIX_FILES=[]`; `gate_g_pass: true` on the recorded binary SHA). All correcting iterations were confined to external-temp harness scripts and are recorded under `## Issues Encountered`.

## Issues Encountered

- **Gate G harness invocations:** 5 total invocations of `run_gate_g.mjs` were needed; **0 transport source fix attempts** (the 8A Rust/cargo binary SHA stayed `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` throughout; no `.rs` edit, no rebuild after initial build). Corrections were strictly harness-only in external-temp `T/p8-gate/` scripts:
  1. Attempt 1 (`settings-open-failed`): `tapTextMatch` selected the focused `switcher-input` search field (same text) instead of the palette option row; fixed to exclude switcher inputs and prefer `sw-command:*` / `role="option"` rows. Also aligned probe row-path checks to the Win32-normalized forward-slash directory keys that Registry decode produces (`normalizeDirectoryKeyJS`) instead of raw backslash seed strings.
  2. Attempt 2/3 (`disk I/O error` transient when reopening the newly force-stopped scratch server SQLite DB): added a short post-stop settle, SQLite `busy_timeout`, transactional seed and bounded retry around `seedServerFixturesOffline`; the seed then succeeded and stayed consistent.
  3. Attempt 4 (G5 `sse_server_connected_observed`/`proxy_server_connected_seen` false; G9 false): the native SSE dialer sends `Accept-Encoding: gzip, identity`, so the instrumented proxy's passive SSE tap saw compressed bytes; stripped `accept-encoding` on proxy upstream requests to force identity for plain-byte taps, and set `result_privacy_verified` before computing gates (it had been set after gate computation, leaving internal G9 false while the written JSON was already `true`).
  4. Attempt 5: PASS — all G1–G9 true, `verify_gate_g.cjs` exited 0, `gate_g_pass: true`.
- No blockers; no auth gates; no leftover sandboxes or spawned processes after the passing run.

## User Setup Required

None - no external service configuration required.

## Evidence

### [Build/check]

All commands run from `packages/desktop` in Windows PowerShell 7 except the verbatim `<automated>` gates whose first line resolves repo root and `Set-Location packages/desktop`. Cargo ran serially with `--offline`, never concurrently, never from repo root with `--manifest-path`. Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `git add`/`commit`/`checkout`/`restore`/`reset`/`stash`/`switch`/`clean` or `gsd_run query commit`.

- **Platform:** Windows (`win32`), PowerShell `7.7.1`, Node `v24.21.0`, binary `packages/desktop/target/debug/opencode-desktop.exe`.
- **Binary SHA-256 history:** initial and final recorded binary SHA-256 is `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` (computed via Node crypto over `target/debug/opencode-desktop.exe` before Task 1 gates, after Task 1 build, in Gate G start/end, in `verify_gate_g.cjs`, and in Task 2 automated). `build-info.json` = `{"binary_sha256":"7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501","built_at_utc":"2026-12-31T03:54:55.278Z","static_gates_pass":true}`. Pre-Phase-8 `p8-story-base/meta.json` baseline remains `79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`. No rebuild occurred after any source edit; this plan authored zero `.rs`/i18n/Cargo files.
- **Task 1 gate (`08-03-PLAN.md:370`, exit 0):**
  - `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ... in 3.28s`; `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished ... in 3.16s` (0 diagnostics); `cargo check -p opencode-desktop --offline` → `Finished ... in 4.50s` (pre-existing unrelated warnings only: `opencode-desktop (lib) generated 16 warnings`, `session-view` 1, `opencode-plugin-runtime` 1, `opencode-feature-timeline-extras` 2; zero warnings touching Wave 2 / 8A files or symbols).
  - `cargo build -p opencode-desktop --offline` → `Finished dev profile ... in 4.42s`, binary SHA `7283971d...`; `pwsh -NoProfile -File scripts/guardrails.ps1` → `guardrails: ok (14/14 passed in 2.2s)`; `pwsh -NoProfile -File scripts/web.ps1 -Check` → exit 0, `web clock: 2091 files in 60 crates, no std::time::Instant or SystemTime::now`.
  - `node T/p8-gate/p03_gate_static_check.cjs --record` recorded 508 files; `--record-build` printed `p03-gate-static: build-recorded sha256=7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501`; `--verify` printed `GATE_FIX_FILES=[]`, `protected-sha256: OK (21/21)`, `p03-gate-static: OK`.
  - `node T/p8-gate/p03_gate_static_check.cjs --verify` line counts: availability.rs `505/520`, probe.rs `452/520`, host.rs `153/195`, lib.rs `543/760`, state.rs `494/760`, sessions.rs `499/760`, actions.rs `726/760`, view.rs `552/760`, focus.rs `487/760`, adapter registry.rs `585/760`.
  - `node T/p8-verify/check_protected_sha.cjs` → `protected-sha256: OK (21/21)`; `pwsh -NoProfile -File T/p8-verify/manual_untracked.ps1` → `apps/desktop/src/workspace/registry/probe.rs: 452 raw lines`, `features/workspace-registry/src/availability.rs: 505 raw lines`, `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`.
  - `git diff --name-only -- crates/opencode-i18n/locales Cargo.toml Cargo.lock` empty; `git diff --cached --name-only` empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`; `p8-story-base/v7-after-v.json` present.
- **Task 2 gate (`08-03-PLAN.md:422`, exit 0, final):**
  - `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished ... in 3.08s` (0 diagnostics); `pwsh -NoProfile -File scripts/guardrails.ps1` → `14/14 passed`.
  - `node T/p8-gate/p03_gate_static_check.cjs --verify` → `GATE_FIX_FILES=[]`, `protected-sha256: OK (21/21)`, all line counts above, `p03-gate-static: OK`; `node T/p8-gate/verify_gate_g.cjs T/p8-gate/result.json` → `p03-gate-g-check: OK` (exit 0) with summary line `gate-g-pass: binary_sha256=7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501 probe_fs_list_requests_total=45 rounds_verified_count=5 max_inflight_fs_list=4 r1_max_inflight_fs_list=4 project_count=7 worktree_count=2`.
  - `node T/p8-verify/check_protected_sha.cjs` → `protected-sha256: OK (21/21)`; `pwsh -NoProfile -File T/p8-verify/manual_untracked.ps1` → `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`.
  - Forbidden diff `packages/core packages/server packages/protocol packages/schema packages/tui docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md docs/changes/20261225-workspace-registry-v2-remake/requirement.md` empty; locale/Cargo diff empty; staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`; `p8-gate`, `p8-story-base`, `p8-verify` directories all present.

### [Code audit]

Static structural evidence only (not runtime proof; real-host proof is in the next section).

- `node T/p8-gate/p03_gate_static_check.cjs --verify` (exit 0): `GATE_FIX_FILES=[]`, `protected-sha256: OK (21/21)`, `p03-gate-static: OK`. All 508 files in `pre-gate-repo-sha.json` matched byte-for-byte; the 4 allowed transport-fix files (`availability.rs`, `probe.rs`, feature `lib.rs`, adapter `registry.rs`) were also byte-identical to `pre-fix-copy` (zero changed lines; line-multiset diff audit empty for `lib.rs`/`registry.rs`).
- Non-allowed files verified byte-identical to Wave 3 start: `view.rs`, `focus.rs`, `actions.rs`, `sessions.rs`, `state.rs`, `host.rs`, `model.rs`, `session_cache.rs`, `scroll.rs`, `dialog.rs`, all Story files (pre-8A `v11.rs` SHA `5ac1f4a311fc3a62297aefaac02a873a697374a8ba88d6f2845d3e53965e0c6e`), all `crates/opencode-i18n/locales` files, all `scripts/*-allow.txt`/`*-exceptions.txt`, and both historical dispositions (`03` SHA `f213c59efac1ecd0d4c98fae1aa66b841617bdebf4cd96d900e69a6db12429d7`, `04` SHA `b03df40b8fa9b40a192f8e0504c20f6b4c52d93bff0512d974de76e2826c459d`).
- `availability.rs` and `probe.rs` remain untracked-only (`git ls-files --others --exclude-standard`) and not tracked; tracked baselines `scroll.rs` and `v11.rs` remain tracked-only; both new files are free of `.unwrap(`, `.expect(`, `std::time`, `Instant`, `SystemTime`, `std::env::var`, `std::fs`, test attrs, wildcard imports and `allow(dead_code)`; feature `lib.rs` retains `#![forbid(unsafe_code)]`.
- Static transport invariants recap from retained Wave 2 audits: `probe.rs` classifies only `404` with `tag == Some("FileNotFoundError")` as `Missing`; `LocationNotFoundError` maps to `Inconclusive(Other)` and marks `stale_l` invalidation; fieldless `ProbeFailKind`; no `WireError`/message/URL/path strings stored or logged; private `probe_client`; fixed K=4 native OS thread pool and wasm32 lanes; `PROBE_WAKE_KEY` arm/cancel only on real `tx`; `after_stream` runs `availability::poll` before `flush_loads`; `session_reconnected` requests reconnect round. These are static structural statements, not runtime evidence.

### [Real-host — synthetic-attendance]

> **Attendance boundary:** Every run below is an agent-driven native `--live` desktop window with synthetic inspect RPC (`hello`, `windows`, `window.foreground`, `window.resize` on calibration Boot 0 only, `input` events for Settings palette/mode cards, `tree` read-only sampling, `quit` with `confirm: true`) against isolated external-temp sandboxes — **synthetic attendance, never human attendance**. `App::attended()` is never cited as human attendance. Human-attended visual/UIA/theme/RTL/reduced-motion items remain literally `pending (manual/human-attended)` for Phase 12.

- **Environment:** `server_version` `opencode v2.7.0`, `server_binary_sha256` `c5b30f63511b44e04f3d1c4a5474ee03133e2549047032f932d9e7cb4f121522` (path referenced only as `<installed-opencode>`), `node_version` `v24.21.0`, desktop `binary_sha256` `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` (`binary_sha256_consistent: true`). Successful run `started_at_utc` `2026-12-31T04:02:41.597Z`, `finished_at_utc` `2026-12-31T04:03:37.117Z`; `quit_exit_codes: [0, 0, 0]` (Boot 0 calibration, Boot 1 mode-off quiesce, Boot 2 Custom mode ON all normal inspect-quit exit 0); isolated servers stopped only via verified-spawned-PID `taskkill /PID <pid> /T /F` with ESRCH checks (`all_server_pids_gone: true`, `leftover_server_pids: []`, `leftover_desktop_pids: []`).
- **Gate summary (all true):**

| Gate | Result | Key evidence |
|---|---|---|
| G1 | PASS | `cwd_non_git: true`, `server_version_matches: true`, `cold_server_debug_location_empty: true`, `cold_server_debug_location_after_seed: true`, `server_cwd_not_in_project_at_launch: true`, `neutral_nonproject_absent_count: 8`, `worktree_count_baseline: 2` |
| G2 | PASS | `project_count` `7 → 7`, full-row SHA `9c4671d650af7d89aab5086a8192f9f845a08d8976281aae860db8d4cbe9d389` both, `mid_round_online_hashes_match: true`, `hash_deterministic_across_reopens: true` |
| G3 | PASS | `worktree_count` `2 → 2`, full-row SHA `49af13673f2b155be06b353201fbdf7ac592bcf00a8bba690797eb5f29a7f64c` both |
| G4 | PASS | `archived_time_before: 1700000000000`, `archived_time_after: 1700000000000` |
| G5 | PASS | `project_updated_proxy_count: 0`, `project_updated_direct_count: 0`, `sse_server_connected_observed: true`, `proxy_server_connected_seen: true` |
| G6 | PASS | `session_count` `2 → 2`, full-row SHA `608bdc3a8fa89d8b829cd59e34cea9f3e04c188addfecf65da9bc29dfbe65d2d` both, baseline ≥ 1 |
| G7 | PASS | client `workspace-registry.v1` value SHA `5765efbb8e6f0b6874852be9de692d13cc9accf5723997003661d8b6a41b7f68` both, `client_value_hex_equal: true`, `updated_at` `1798800000000` both, expanded SHA `9548ca6f65bd6d301135839440389d4064e3b2b5f141565ea36b048dd8cd5368` both, `client_expanded_equal: true`, Boot 1 mode-off value/updated_at unchanged, `boot1_mode_off_probe_fs_list_count: 0`, `registry_seed_unchanged_before_boot2: true` |
| G8 | PASS | `proxy_preflight_pass: true`, `custom_mode_sidebar_visible: true`, `scope_a_headers_visible_count: 9`, `visible_row_count: 9`, `collapsed_row_count: 4`, `collapsed_rows_probed_count: 4`, `probe_hit_by_row_index` all true, `probe_fs_list_requests_total: 45`, `rounds_verified_count: 5`, `r1_round_pass`/`mode_reentry_round_pass`/`reconnect_round_pass`/`rename_round_pass`/`recreate_round_pass` all true, `all_probe_requests_used_fixed_l: true`, `zero_row_dir_in_location_param: true`, `zero_empty_location_param: true`, `l_matches_debug_location_first: true`, `max_inflight_fs_list: 4`, `r1_max_inflight_fs_list: 4`, `r1_per_row_once: true`, `reconnect_per_row_once: true`, `reconnect_new_sse_connection_observed: true`, `rename_away_404_file_not_found: true`, `special_char_rename_404: true`, `zero_moved_path_requests: true`, `recreate_200_no_negative_cache: true`, `special_char_200_initial: true`, `special2_200_initial: true`, `missing_and_file_404_file_not_found: true`, `zero_idle_poll_after_settle: true`, `zero_debug_location_evict_or_heap_calls: true`, `mode_off_confirmed_no_registry_tree: true`, `mode_off_zero_probe_requests: true`, `post_reconnect_sidebar_visible: true`, debug location key arrays deep-equal (4 keys) |
| G9 | PASS | `quit_exit_codes: [0,0,0]`, empty leftover desktop/server/sandbox lists, `sandbox_deleted: true`, `all_server_pids_gone: true`, `preexisting_untouched: true`, `external_temp_root_only: true`, `proxy_port_closed: true`, `result_privacy_verified: true`, `staged_git_diff_empty: true`, `head_unchanged: true`, `repo_source_untouched_outside_allowed: true`, `runner_errors: []` |

- **Scenario/decision facts:** `reconnect_method: "proxy-sse-drop-warm-backend"`; `l_warmup_method: "desktop-official-startup"`; `scope_reentry_method: "custom-mode-off-on-fresh-cycle"`; `mode_off_fs_list_count: 0`; `tail_fs_list_count: 0`; `boot1_total_fs_list_requests: 0`; `debug_location_unchanged: true`; `baseline_recomputed_after_server_restart: false`; `session_seed_statuses: [200,200]`; `client_seed_verified: true`; `projectColumns` 14 names recorded; `worktreeColumns` 4 names recorded.
- **Full `result.json` embedded verbatim (compact single-line JSON; deep-equal to on-disk `T/p8-gate/result.json`, privacy verified: zero personal home-path strings and zero token strings):**

```json
{"schema":"p8-gate-g-v1","attendance":"Real-host — synthetic-attendance","binary_path":"packages/desktop/target/debug/opencode-desktop.exe","binary_sha256":"7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501","binary_sha256_consistent":true,"server_version":"opencode v2.7.0","server_binary_sha256":"c5b30f63511b44e04f3d1c4a5474ee03133e2549047032f932d9e7cb4f121522","node_version":"v24.21.0","started_at_utc":"2026-12-31T04:02:41.597Z","finished_at_utc":"2026-12-31T04:03:37.117Z","gate_g_pass":true,"gates":{"G1":true,"G2":true,"G3":true,"G4":true,"G5":true,"G6":true,"G7":true,"G8":true,"G9":true},"failure_reasons":[],"runner_errors":[],"cwd_non_git":true,"server_version_matches":true,"cold_server_debug_location_empty":true,"cold_server_debug_location_after_seed":true,"server_cwd_not_in_project_at_launch":true,"neutral_nonproject_absent_count":8,"worktree_count_baseline":2,"project_count_before":7,"project_count_after":7,"project_sha_before":"9c4671d650af7d89aab5086a8192f9f845a08d8976281aae860db8d4cbe9d389","project_sha_after":"9c4671d650af7d89aab5086a8192f9f845a08d8976281aae860db8d4cbe9d389","worktree_count_before":2,"worktree_count_after":2,"worktree_sha_before":"49af13673f2b155be06b353201fbdf7ac592bcf00a8bba690797eb5f29a7f64c","worktree_sha_after":"49af13673f2b155be06b353201fbdf7ac592bcf00a8bba690797eb5f29a7f64c","session_count_before":2,"session_count_after":2,"session_sha_before":"608bdc3a8fa89d8b829cd59e34cea9f3e04c188addfecf65da9bc29dfbe65d2d","session_sha_after":"608bdc3a8fa89d8b829cd59e34cea9f3e04c188addfecf65da9bc29dfbe65d2d","mid_round_online_hashes_match":true,"hash_deterministic_across_reopens":true,"archived_time_before":1700000000000,"archived_time_after":1700000000000,"project_updated_proxy_count":0,"project_updated_direct_count":0,"sse_server_connected_observed":true,"proxy_server_connected_seen":true,"client_value_sha_before":"5765efbb8e6f0b6874852be9de692d13cc9accf5723997003661d8b6a41b7f68","client_value_sha_after":"5765efbb8e6f0b6874852be9de692d13cc9accf5723997003661d8b6a41b7f68","client_value_hex_equal":true,"client_updated_at_before":1798800000000,"client_updated_at_after":1798800000000,"client_expanded_sha_before":"9548ca6f65bd6d301135839440389d4064e3b2b5f141565ea36b048dd8cd5368","client_expanded_sha_after":"9548ca6f65bd6d301135839440389d4064e3b2b5f141565ea36b048dd8cd5368","client_expanded_equal":true,"boot1_mode_off_value_unchanged":true,"boot1_mode_off_updated_at_unchanged":true,"boot1_mode_off_probe_fs_list_count":0,"registry_seed_unchanged_before_boot2":true,"visible_row_count":9,"collapsed_row_count":4,"collapsed_rows_probed_count":4,"probe_hit_by_row_index":[true,true,true,true,true,true,true,true,true],"probe_fs_list_requests_total":45,"rounds_verified_count":5,"r1_round_pass":true,"mode_reentry_round_pass":true,"reconnect_round_pass":true,"rename_round_pass":true,"recreate_round_pass":true,"all_probe_requests_used_fixed_l":true,"zero_row_dir_in_location_param":true,"zero_empty_location_param":true,"l_matches_debug_location_first":true,"max_inflight_fs_list":4,"r1_max_inflight_fs_list":4,"r1_per_row_once":true,"reconnect_per_row_once":true,"reconnect_new_sse_connection_observed":true,"rename_away_404_file_not_found":true,"special_char_rename_404":true,"zero_moved_path_requests":true,"recreate_200_no_negative_cache":true,"special_char_200_initial":true,"special2_200_initial":true,"missing_and_file_404_file_not_found":true,"zero_idle_poll_after_settle":true,"debug_location_keys_before":["205f812cce5f4dcbcba4adc53a9875320ceaa867e68624ff143c42767d37b8b3","a355258d0a19b61d2151c8eee501148fde404c080f0eb11e92390f11092ffe44","c9a0b1f7c1a8bf942d10d16c2416d24f1bde06bb997d20b9fb6c3e65efa99237","cb85b324a18a8e50208505c451a01e0ea4327498894ab924480ad26996712748"],"debug_location_keys_after":["205f812cce5f4dcbcba4adc53a9875320ceaa867e68624ff143c42767d37b8b3","a355258d0a19b61d2151c8eee501148fde404c080f0eb11e92390f11092ffe44","c9a0b1f7c1a8bf942d10d16c2416d24f1bde06bb997d20b9fb6c3e65efa99237","cb85b324a18a8e50208505c451a01e0ea4327498894ab924480ad26996712748"],"zero_debug_location_evict_or_heap_calls":true,"proxy_preflight_pass":true,"custom_mode_sidebar_visible":true,"scope_a_headers_visible_count":9,"mode_off_confirmed_no_registry_tree":true,"mode_off_zero_probe_requests":true,"reconnect_method":"proxy-sse-drop-warm-backend","scope_reentry_method":"custom-mode-off-on-fresh-cycle","post_reconnect_sidebar_visible":true,"quit_exit_codes":[0,0,0],"spawned_desktop_pids":[28696,57584,48928],"spawned_server_pids":[5720,40484],"leftover_desktop_pids":[],"leftover_server_pids":[],"leftover_sandbox_dirs":[],"sandbox_deleted":true,"all_server_pids_gone":true,"preexisting_untouched":true,"external_temp_root_only":true,"proxy_port_closed":true,"result_privacy_verified":true,"staged_git_diff_empty":true,"head_unchanged":true,"repo_source_untouched_outside_allowed":true,"projectColumns":["id","worktree","vcs","name","icon_url","icon_url_override","icon_color","time_created","time_updated","time_initialized","time_active","time_archived","sandboxes","commands"],"worktreeColumns":["project_id","directory","strategy","time_created"],"l_warmup_method":"desktop-official-startup","server_cwd_project_rows_at_baseline":0,"boot1_total_fs_list_requests":0,"mode_off_fs_list_count":0,"tail_fs_list_count":0,"session_seed_statuses":[200,200],"client_seed_verified":true,"baseline_recomputed_after_server_restart":false,"debug_location_unchanged":true,"non_get_fs_list_count":0}
```

- **Cleanup verification:** per-run sandboxes `T/p8-gate-run-*` all deleted (`sandbox_deleted: true`, `leftover_sandbox_dirs: []`, and `verify_gate_g.cjs` confirmed zero `p8-gate-run-*` directories under `T`); all spawned desktop/server PIDs confirmed `ESRCH` by the checker; `preexisting_untouched: true` (no pre-existing user process signaled, no `opencode service` commands, no user profile DB touched); retained `T/p8-gate/` scripts/`pre-gate-repo-sha.json`/`pre-fix-copy/`/`build-info.json`/`result.json`, `T/p8-story-base/` and `T/p8-verify/` kept on disk for Plan 08-07 reuse.
- **Human-attended items:** visual/theme/contrast/RTL/reduced-motion/UIA/Inbox/dialog/Toast/stress and Phase 12 `ACC-02..05` items remain literally `pending (manual/human-attended)`.

## Next Phase Readiness

- **Plan `08-04` hard precondition:** `08-04` Task 1 first step must verify this file has `status: complete`, `gate_g_pass: true` and `gate_g_binary_sha256: 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` equal to the current on-disk `packages/desktop/target/debug/opencode-desktop.exe` SHA-256 before any Batch 8B edit. The recorded binary SHA is unchanged from Wave 2 and all G1–G9 honesty equations passed on it.
- **Retained artifacts for Plan `08-07`:** `T/p8-gate/` (five scripts, 508-entry manifest, 4 pre-fix copies, `build-info.json`, `result.json`), `T/p8-story-base/` (8 barrel trees, `v7-after-v.json`, 21-entry protected manifest, `meta.json`) and `T/p8-verify/` remain intact; Wave 7 owns final cleanup. `08-04`/`08-05` must not modify protected files, locale JSON or `view.rs`/`focus.rs`/`actions.rs`/`sessions.rs`/`state.rs`/`host.rs` without the normal phase gates.
- **Phase 11 (`ORM-*`) pre-`registrable` capture note:** `ScopeState` still has no pre-`registrable` protection set and `model.rs:115` `registrable` filtering is untouched; Phase 11 must capture raw `entries`/`expanded` keys from the `from_json_for` input JSON before that filter drops unregistrable entries.
- **Requirements:** `requirements-completed: []`; all `AVL-*` IDs close centrally in Plan `08-07` via `requirements.ready-ids`/`requirements.mark-complete` after final-binary Gate G re-run.

## Tracking Close-Out Log

All tracking updates below were executed from repository root **after** `08-03-SUMMARY.md` had `status: complete` on disk and the initial `uat.classify-coverage` exited `0` (`mode: "coverage"`, `total: 3`, `all_auto_covered: false`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`, `errors: []`), after a fresh `<project_root_pin>` pass (`root=D:/01-project/02-opensource/opencode head=cf72f7af77832c575d4f1827f26dc918909bfe75`), with `GSD_WS=""` and `GSD_WORKSTREAM=""`, using the GSD tool entrypoint on this host (`gsd_run query ...`, i.e. the local `gsd-core/bin/gsd-tools.cjs` invoked with `node`). Every verb exited `0`. **Never** ran `gsd_run query commit` or any git mutation; `requirements.mark-complete` was intentionally NOT run.

| Order | Verb | Exit | Response summary |
|---|---|---|---|
| 1 | `roadmap.update-plan-progress "08"` | `0` | `updated: true`, `phase: "08"`, `plan_count: 7`, `summary_count: 3`, `status: "In Progress"`, `complete: false`, `verification_stale_check_indeterminate: false` (`reason` absent — not `missing_phase_details`) |
| 2 | `state.advance-plan` | `0` | `advanced: true`, `previous_plan: 3`, `current_plan: 4`, `total_plans: 7`, `updated: ["Current Position","progress.completed_plans"]`, `milestone_conflict: null` |
| 3 | `state.update-progress` | `0` | `updated: true`, `percent: 29`, `completed: 11`, `total: 15`, `bar: "[███░░░░░░░] 29%"` |
| 4 | `state.record-metric --phase "08" --plan "03" --duration "50 min" --tasks "2" --files "0"` | `0` | `recorded: true`, `phase: "08"`, `plan: "03"`, `duration: "50 min"` |
| 5 | `state.add-decision --phase "08" --summary <6 key-decisions>` | `0` ×6 | `added: true` for all 6 (Gate G pass on exact Wave 2 SHA + zero repo edits; `proxy-sse-drop-warm-backend` reconnect; `desktop-official-startup` L warm-up; `custom-mode-off-on-fresh-cycle` scope re-entry contract; offline SQL Method A + pre-baseline fixture sessions; retained `T/p8-gate` for 08-07 + zero transport fixes/git mutations) |
| 6 | `state.record-session --stopped-at "Completed 08-03-PLAN.md" --resume-file "None"` | `0` | `recorded: true`, `updated: ["Last session","Stopped At"]`, `replacedRecord: {"Stopped At":"Completed 08-02-PLAN.md"}` |
| 7 | `requirements.ready-ids "D:/01-project/02-opensource/opencode/.planning/phases/08-reg-10-row-open/08-03-PLAN.md" AVL-01 AVL-04 AVL-06` (read-only) | `0` | `ready: []`, `blocked: ["AVL-01","AVL-04","AVL-06"]`, `total: 3` — correctly blocked because sibling plans 08-04..08-07 remain incomplete; no `requirements.mark-complete` run |

- **`PROJECT.md` SHA-256 before:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`; **after:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555` — unchanged by all tracking verbs.
- **After tracking verbs:** `git diff --cached --name-only` empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75` (checked again after this log section was recorded). Never ran `phase.complete`, never ticked ROADMAP phase `[x]`, never hand-edited `REQUIREMENTS.md`; `requirements-completed: []` (AVL-* close centrally in 08-07).
- **Tracking files touched by verbs only:** `.planning/ROADMAP.md`, `.planning/STATE.md` (plus `.planning/state.json` which was already modified before this plan's execution). External temp `T/p8-gate/` harness artifacts and `T/p8-story-base/`/`T/p8-verify/` retained for Plans 08-04..08-07 (Wave 7 owns final cleanup).
- **`uat.classify-coverage` re-run after this log was recorded:** exit `0`, `mode: "coverage"`, `total: 3`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`, `errors: []`, `missing_block` absent/falsy.

## Self-Check: PASSED

- [x] `08-03-SUMMARY.md` exists and is non-empty; `T/p8-gate/result.json` (5,469 bytes), `build-info.json`, `run_gate_g.mjs`, `proxy_lib.mjs`, `inspect_lib.mjs`, `verify_gate_g.cjs`, `p03_gate_static_check.cjs`, `pre-gate-repo-sha.json` and `pre-fix-copy/` all exist under the retained external-temp `T/p8-gate/`; `T/p8-story-base/v7-after-v.json` exists.
- [x] Frontmatter `gate_g_pass: true` and `gate_g_binary_sha256: 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` match `T/p8-gate/result.json` and current on-disk `packages/desktop/target/debug/opencode-desktop.exe` SHA-256; embedded `result.json` fenced JSON parses deep-equal and byte-equal to on-disk `result.json` and contains zero personal home-path strings/tokens.
- [x] Both verbatim `automated` gates (`08-03-PLAN.md:370` Task 1 and `08-03-PLAN.md:422` Task 2) executed and exited 0; `p03_gate_static_check.cjs --verify` printed `p03-gate-static: OK` (`GATE_FIX_FILES=[]`, `protected-sha256: OK (21/21)`, all line caps); `verify_gate_g.cjs` printed `p03-gate-g-check: OK` (`gate_g_pass true`, G1–G9 all true).
- [x] `uat.classify-coverage` was run before close-out and re-run after the tracking log was recorded, exiting 0 both times with `mode: "coverage"`, `total: 3`, `errors: []`, `missing_block` falsy.
- [x] `03`/`04` historical disposition SHA-256 values unchanged (`f213c59efac1ecd0d4c98fae1aa66b841617bdebf4cd96d900e69a6db12429d7` / `b03df40b8fa9b40a192f8e0504c20f6b4c52d93bff0512d974de76e2826c459d`); `protected-sha256.txt` 21/21 OK; zero repository source edits (`files_modified: []`); `GATE_FIX_FILES=[]`.
- [x] All spawned PIDs verified `ESRCH`, zero leftover desktop/server PIDs, zero `p8-gate-run-*` sandbox directories on disk (`leftover_*` arrays empty, `sandbox_deleted: true`), `preexisting_untouched: true`, `proxy_port_closed: true`, `result_privacy_verified: true`.
- [x] `git diff --cached --name-only` empty and HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75` (re-checked after tracking verbs and log edit); `PROJECT.md` SHA-256 unchanged (`0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`); `requirements-completed: []`; no `requirements.mark-complete`, no `phase.complete`, ROADMAP phase checkbox not ticked.
- [x] Zero commits created (all Task rows marked `—`; all edits uncommitted); `T/p8-gate/`, `T/p8-story-base/` and `T/p8-verify/` retained for Plans 08-04..08-07.
- [x] Evidence classes kept strictly separated under `### [Build/check]`, `### [Code audit]` and `### [Real-host — synthetic-attendance]`; real-host evidence labeled synthetic attendance only; human-attended Phase 12 items remain literally `pending (manual/human-attended)`.
