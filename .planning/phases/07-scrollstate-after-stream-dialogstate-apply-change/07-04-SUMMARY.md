---
phase: 07-scrollstate-after-stream-dialogstate-apply-change
plan: "04"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, scroll-state-machine, review-disposition, real-host, synthetic-attendance, DBT-01, DC-14, tech-debt]
requires:
  - phase: 07-scrollstate-after-stream-dialogstate-apply-change (Plan 07-01, Wave 1)
    provides: Pure scroll.rs machine and pre-edit Story v0..v6 baselines plus protected-sha256.txt manifest in external temp p7-baseline
  - phase: 07-scrollstate-after-stream-dialogstate-apply-change (Plan 07-02, Wave 2)
    provides: Explicit ScrollState edge wiring, after_stream at DERIVE_TIMELINE, render-pure view sidebar and candidate apply_change seam
  - phase: 07-scrollstate-after-stream-dialogstate-apply-change (Plan 07-03, Wave 3)
    provides: Story variant 7 Scroll restore & retry and v11.rs pure trace readouts with documented playground-side chrome delta and pre-07-04 clean code review (07-REVIEW.md status clean, 0 findings)
provides:
  - Final Plan 04 verification evidence on one final binary SHA-256 3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059 across separated Build/check, Code audit, Model/Story (persists()==false) and Real-host synthetic-attendance classes
  - Passing DBT-01 real-host gates A (420 restore), B (99999 byte-identical cap preservation), C1 (mid-Restoring Direct user scroll cancel with user-offset SQLite persistence) plus C2 and D synthetic observations, with zero leftover processes or plan external-temp artifacts
  - Verified Branch TRUE (fixed-realhost) closure in 03-REVIEW-DISPOSITION.md (IN-02 and IN-03 fixed, counts open 1 / fixed 6 / skipped 0 / deferred 0) and 04-REVIEW-DISPOSITION.md (IN-04 fixed in YAML and table, counts open 1 / fixed 8 / skipped 1 / deferred 0 / total 10)
affects:
  - Phase 8 availability slice consuming after_stream slot before flush_loads and pub(crate) candidate/dialog seams
  - Phase 9 waterline and Phase 10 add-auto-open consuming pub ScrollState / scroll_step and DialogState helpers
  - Phase 11 orphan maintenance (DialogState MaintainExpanded extension and 04-IN-01 remaining helpers) and Phase 12 ACC-06 single-owner reconciliation, 03-IN-01 erratum and human-attended ACC-02..05 acceptance
actuals:
  tokens: 200922
  basis: touched
  tasks: 3
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - DBT-01 two-branch rh_closure_pass disposition gate computed programmatically from A/B/C pass statuses plus on-disk binary SHA-256 equality and abc_all_pass, cross-checked by verbatim PITFALLS 1.3 checker and p04_disp_check.cjs against pre-edit cp -p backups and planning-meta.sha256
    - Self-calibrating header-median scroll offset measurement (c_h = y_cal[h] - y_t[h]) from Rune inspect tree against a scrollTop 0 calibration boot at identical 1280x860 geometry with header spread <=1.5 pt gate and registry-list-content crosscheck (zero hardcoded row heights)
    - Offline Python stdlib sqlite3 seed/read cycle on isolated RUNE_DIRS_ROOT DB while desktop is stopped (settings.v3 navigation.mode=registry, language locale en, exact seed value bytes + fixed seed_updated_at, DELETE FROM boot and PRAGMA application_id = 0, read-only mode=ro post-exit comparison after ~2.1s write-behind settle)
    - No-git sequential execution: zero commits, commits: 0 at top level and actuals, planning-meta files hashed before Task 3 edits and updated only after SUMMARY Self-Check via non-git gsd_run query verbs
key-files:
  created: []
  modified:
    - .planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md
    - .planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md
key-decisions:
  - Computed rh_closure_pass programmatically (A/B/C status all pass AND result.binary_sha256 equal to current on-disk binary SHA-256 AND abc_all_pass true) and took Branch TRUE (fixed-realhost), closing 03-IN-02, 03-IN-03 and 04-IN-04 fixed while keeping 03-IN-01 and 04-IN-01 open
  - Used exact same final binary SHA-256 3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059 for Task 1 build, Task 2 Story and real-host runs, and Task 3 disposition cross-check, with zero .rs source edits during Plan 04 (verified via .rs mtime audit and 17/17 protected SHA-256 manifest)
  - Applied UI-SPEC:450 structure-tree fallback in p04_story_check.cjs item 6 comparing non-playground/playground-side element arrays byte-for-byte (SHA-256 equal for all 7 variants) and asserting the Rune playground sidebar chrome delta contains playground-variant-7 and playground-trigger-v rather than falsely claiming whole-file cmp equality
  - Recorded real-host honesty flags truthfully (Scenario A late_growth_observed=false because 420 had already landed via instant first-frame scroll before first inspect sample; C2 was_in_flight_at_injection=false; Scenario D --prefer reduce-motion flag accepted and scroll_to_instant_f64 instant arrival observed while tree.reduced_motion reported false in runtime tree) and never cited App::attended() as human attendance
  - Deferred marking DBT-01 complete until after SUMMARY self-check and non-git state tracking, then used requirements.ready-ids plus official requirements.mark-complete only because rh_closure_pass was true and DBT-01 was ready
patterns-established:
  - "Evidence-class separation in SUMMARY: [Build/check], [Code audit], [Model/Story — persists()==false], and [Real-host — synthetic-attendance] in separate subsections with zero cross-class upgrades; App::attended() is only !headless() || harness_writes()"
  - "Two-format disposition closure discipline: scoped Edit only, external-temp cp -p backups before editing, non-target lines proven byte-identical against backups, PITFALLS 1.3 verbatim checker plus Phase 7 strict branch/whitelist checker both printing OK"
requirements-completed: [DBT-01]
coverage:
  - id: D1
    description: Final [Build/check] gates passing on final clean source from packages/desktop (feature cargo check and clippy -D warnings, desktop cargo check and offline cargo build, guardrails.sh 14/14, bun web-clock, exact-flags wasm32 check, PITFALLS 1.1 verbatim plus Phase 7 untracked guard, line budgets and protected/forbidden path checks)
    requirement: DBT-01
    verification:
      - kind: other
        ref: 'Verbatim Task 1 <automated> subshell from 07-04-PLAN.md:153 run from repo root (cd packages/desktop internally) exited 0 (TASK1_AUTOMATED_EXIT=0 DURATION_SECS=15): all cargo/guardrails/web-clock/wasm32/node/shasum/git checks exit 0, zero warnings referencing scroll.rs/v11.rs'
        status: pass
    human_judgment: false
  - id: D2
    description: Final [Code audit] structural verification (p04-code-audit: OK) covering scroll_step purity and Persist gating, legacy Cell/inbox removal, render purity, after_stream/poll/prepare separation, seven exhaustive DialogState helpers and helper-only consumers, candidate pre-fold commit_candidate seam, scheduling edges and HIST/hook isolation with zero .rs edits by Plan 04
    requirement: DBT-01
    verification:
      - kind: other
        ref: 'node T/p7-verify/p04_code_audit.cjs from packages/desktop and inside verbatim Task 1 <automated> gate printed p04-code-audit: OK (exit 0); protected-sha256.txt 17/17 OK; RS files modified after plan start epoch 1798659052 = []'
        status: pass
    human_judgment: false
  - id: D3
    description: '[Model/Story — persists()==false] headless observations on final binary: variant 7 six scenario strings in order, titles/caveat/preview summary, two-run trace determinism, v advance and r replay reset, Lifecycle s 17.0 regression, and variants 0..6 non-playground-side byte-identity (p04-story-all-checks: OK)'
    requirement: DBT-01
    verification:
      - kind: other
        ref: 'node T/p7-verify/p04_story_check.cjs T/p7-story-final from packages/desktop and inside verbatim Task 2 <automated> gate printed p04-story-all-checks: OK (TASK2_AUTOMATED_EXIT=0) with 7 matching non-side SHA-256 pairs and traceSha256=8a8ac3b8bbfbdf0df6f5cd57ffd8af4d5d7568e422c97eb15f6291efc317ce0f'
        status: pass
    human_judgment: true
    rationale: Story traces run on an in-memory fixture with persists() == false; they prove model/Story observation strings and key handling only, not native SQLite/localStorage persistence, Booted/BootedDirty timing, prompt focus or human visual acceptance.
  - id: D4
    description: '[Real-host — synthetic-attendance] native macOS --live A, B, C1 (+ C2 observation), D runs on final binary SHA-256 3bf471... all status pass (abc_all_pass=true) with isolated RUNE_DIRS_ROOT/server DB/ports/random tokens, normal quit exit 0, offline sqlite3 value/updated_at checks and full PID/sandbox cleanup (p04-rh-result-check: OK)'
    requirement: DBT-01
    verification:
      - kind: other
        ref: 'node T/p7-verify/run_realhost.mjs (P7_BIN_SHA=3bf471...) exited 0 on binary 3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059; node T/p7-verify/p04_rh_result_check.cjs from repo root and inside verbatim Task 2 <automated> gate printed spawned-pids-all-exited: OK and p04-rh-result-check: OK (exit 0)'
        status: pass
    human_judgment: true
    rationale: Real-host runs used agent synthetic-attendance (synthetic wheel input and inspect RPC observation) and D used --prefer reduce-motion CLI flag while runtime tree reported reduced_motion=false; human-attended visual/theme/RTL/reduced-motion/UIA acceptance remains pending (manual/human-attended) for Phase 12.
  - id: D5
    description: Verified Branch TRUE disposition closure in 03-REVIEW-DISPOSITION.md and 04-REVIEW-DISPOSITION.md with matching YAML/table/frontmatter counts, byte-identical non-target rows/historical files, PITFALLS 1.3 OK lines and p04-disposition-closure: OK branch=fixed-realhost plus external-temp cleanup on pass
    requirement: DBT-01
    verification:
      - kind: other
        ref: 'Verbatim Task 3 <automated> subshell from 07-04-PLAN.md:337 exited 0 (TASK3_AUTOMATED_EXIT=0): PITFALLS 1.3 printed OK rows=7 open=1 and OK rows=10 open=1, p04-disposition-closure: OK branch=fixed-realhost sha256=3bf471..., planning-meta 4/4 OK, staged diff empty, external-temp cleanup verified'
        status: pass
    human_judgment: false
# Metrics
duration: 23 min
completed: 2026-12-31
status: complete
---

# Phase 07 Plan 04: Final Phase 7 Verification, Real-Host Scroll Gates & Disposition Closure Summary

**Executed the single final Phase 7 `[Build/check]` and `[Code audit]` pass on clean source, collected deterministic `[Model/Story — persists()==false]` variant 7 and `0..=6` non-side byte-identity evidence, passed native macOS `[Real-host — synthetic-attendance]` gates A/B/C1/C2/D on final binary SHA-256 `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059`, and closed `03-IN-02`/`03-IN-03`/`04-IN-04` as `fixed` (`fixed-realhost` branch) with `OK` dual-format checkers, zero `.rs` edits and zero git commits.**

## Performance

- **Duration:** 23 min (through non-git tracking close-out `state.record-metric` run — exact elapsed `~22m 50s` from `2026-12-30T19:30:52Z` to close-out verbs at `19:53:42Z`; initial SUMMARY write took `18 min 59 s` at `19:49:51Z`; final tracking close-out completed at `2026-12-30T19:53Z`)
- **Started:** 2026-12-30T19:30:52Z (`PLAN_START_EPOCH=1798659052`)
- **Completed:** 2026-12-30T19:53:42Z (UTC non-git tracking close-out completion; initial SUMMARY write `2026-12-30T19:49:51Z`; local date `2026-12-31`)
- **Tasks:** 3/3
- **Files modified:** 2 repository deliverable files (the exact two frontmatter `files_modified` disposition Markdown files; **zero `.rs` files modified by this plan**) + this SUMMARY (`07-04-SUMMARY.md` created) and post-self-check non-git tracking updates to `.planning/ROADMAP.md`, `.planning/STATE.md` and (via official `requirements.mark-complete` verb after `ready-ids` + `rh_closure_pass` gate) `.planning/REQUIREMENTS.md`.

## Accomplishments

- Passed all final `[Build/check]` static/build gates once on the final clean source tree from `packages/desktop` (`cargo check` and `clippy -D warnings` on feature crate with 0 diagnostics, `cargo check` and `cargo build` on `opencode-desktop`, `scripts/guardrails.sh` `14/14 passed`, `bun scripts/web-clock.ts`, exact-`CARGO_ENCODED_RUSTFLAGS` wasm32 check, PITFALLS §1.1 verbatim + Phase 7 untracked/hygiene guard, line budgets, protected `17/17` SHA-256 and forbidden-path empty diffs), made **zero `.rs` edits**, and recorded final binary SHA-256 `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059`.
- Passed full `[Code audit]` structural audit (`p04-code-audit: OK`): pure `scroll_step` with `Persist` only in `is_user_source` (`offset != state.saved`), legacy `Cell`/`scroll_sink` removal, render-pure `sidebar`, single `scroll::drain` in `after_stream` with `poll`/`poll_host_steps`/`prepare` separation, 7 exhaustive `DialogState` helpers and helper-only close consumers, candidate pre-fold + shared `commit_candidate` seam, legal `.after_all` at `DERIVE_TIMELINE` with zero `INGEST_*` reverse edges, and zero HIST/`V11_TEMP_DIAGNOSTIC_HOOK` tokens.
- Observed `[Model/Story — persists()==false]` headless variant 7 six exact scenario rows in order with byte-identical two-run trace (`traceSha256=8a8ac3b8bbfbdf0df6f5cd57ffd8af4d5d7568e422c97eb15f6291efc317ce0f`), `'v'` advance and `'r'` reset restoring exact `d0`, variant 1 `'s'` `scrollTop: 17.0`/`changed: true`, and `0..=6` non-`playground/playground-side` Story-content byte-identity (`story_content_byte_identical=true` and equal non-side SHA-256 for all 7) — `p04-story-all-checks: OK`.
- Ran `[Real-host — synthetic-attendance]` native macOS `--live` scenarios A, B, C1 (+ C2 observation), and D on the single final binary SHA (`binary_sha256_consistent_across_runs: true`): **A, B, C, C1, C2 and D all `status: "pass"`** (`abc_all_pass: true`), with normal `quit {"confirm": true}` exit code `0` on every boot, offline SQLite `value` byte-identity on A/B (`99999` and `420` preserved, `updated_at` unchanged), C1 user-settled offset `0` persisted in SQLite after genuine mid-`Restoring` `Direct` wheel cancel with no pull-back past deadline, and all spawned PIDs verified `ESRCH` and sandboxes deleted (`p04-rh-result-check: OK`).
- Closed dispositions on verified **Branch TRUE (`fixed-realhost`)**: `03-IN-02` and `03-IN-03` set to `fixed` (`03` counts `open: 1, fixed: 6, skipped: 0, deferred: 0`, `IN-01` `open` byte-untouched) and `04-IN-04` set to `fixed` in both YAML and table (`04` counts `open: 1, fixed: 8, skipped: 1, deferred: 0, total: 10`, `recorded` and other 9 rows byte-identical). Both PITFALLS §1.3 verbatim checker (`rows=7` / `rows=10`) and `p04-disposition-closure: OK branch=fixed-realhost` passed, planning-meta hashes matched during Task 3, historical files were untouched, and all plan external-temp artifacts and processes were cleaned.

## Task Commits

No commits were created because root AGENTS.md forbids `git add`/`git commit` (and the orchestrator CRITICAL NO-GIT OVERRIDE forbids every git mutation); all edits (including both untracked new `.rs` files and both disposition files) are left uncommitted with `git diff --cached --name-only` empty.

1. **Task 1: Run final build, clippy, guardrails, web and untracked checks plus full code audit** — `—` (not committed by instruction)
2. **Task 2: Observe headless Story variant 7 and 0..6 identity and run real-host synthetic scroll gates A-D** — `—` (not committed by instruction)
3. **Task 3: Update 03 and 04 review dispositions for verified rows and run consistency checks** — `—` (not committed by instruction)

**Plan metadata:** — (not committed by instruction)

_All deliverables remain uncommitted in the working tree. `git diff --cached --name-only` was empty at plan start, after every task, inside every `<automated>` gate and at self-check. HEAD stayed `0fc62d358648b25ae782c53d92b6c606017acd64`. Zero `git add`, `git commit`, `git reset`, `git checkout` (including `git checkout -- file`), `git restore`, `git stash`, `git switch`, branch/worktree operations, `git clean`, `git push` or `gsd_run query commit` commands were run — only read-only `git status`, `git diff`, `git diff --cached --name-only`, `git rev-parse`, `git ls-files` (inside read-only PITFALLS guard) and `git -C ... rev-parse --show-toplevel`._

## Files Created/Modified

- **Modified (frontmatter `files_modified` exact set):**
  - `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md` — scoped `Edit` only on frontmatter `open: 3 → 1`, `fixed: 4 → 6` (`skipped: 0`, `deferred: 0` unchanged), `updated: 2026-12-27 → 2026-12-31`, and `IN-02`/`IN-03` table `Disposition` (`open → fixed`) and `Source / Reason` cells. `IN-01` row (`open`, `Docs-only info outside fix scope`), all `WR-01..WR-04` rows (including `WR-04` `warning (necessity)`), `findings` (`critical: 0, warning: 4, info: 3, total: 7`), `phase`/`review`/`status` proven byte-identical against pre-edit `cp -p` backup.
  - `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md` — scoped `Edit` only on `IN-04` YAML `disposition:` line (in place at lines 38–40 between `IN-02` and `IN-03`), frontmatter `open: 2 → 1` and `fixed: 7 → 8` (`skipped: 1`, `deferred: 0`, `total: 10` unchanged), and `IN-04` Markdown table row (`:66`) `Disposition` (`open → fixed`) and `Source` cell. `recorded: 2026-12-28T16:43:29.329Z`, `titles`, all other 9 YAML items and all other 9 table rows (including Phase 6 uncommitted Source-cell edits and `IN-01` `open`) proven byte-identical against pre-edit `cp -p` backup.
- **Created (plan summary):** `.planning/phases/07-scrollstate-after-stream-dialogstate-apply-change/07-04-SUMMARY.md` — this summary; uncommitted. (Did not exist before this plan — verified via `ls` before `Write`.)
- **Zero `.rs` source edits by this plan:** Python mtime audit of all `.rs` files under `packages/desktop` found `RS files modified after plan start (epoch 1798659052): []`; pre-existing uncommitted Phase 6 and `07-01`..`07-03` `.rs` edits were left untouched and all 17 `protected-sha256.txt` files matched (`17/17 OK`).
- **External-temp artifacts (`T = /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode`, all created outside repo and all cleaned on pass):**
  - Created and verified removed: `T/p7-baseline` (removed by Task 3 gate; never written to before removal), `T/p7-verify` (`p04_untracked.cjs`, `p04_code_audit.cjs`, `p04_story_check.cjs`, `run_realhost.mjs`, `p7_sqlite.py`, `p04_rh_result_check.cjs`, `p04_disp_check.cjs` — plus pre-existing `p01`/`p02`/`p03` scripts removed together on Task 3 pass), `T/p7-story-final` (12 Story `--tree` JSONs + `v.json`/`vr.json`/`s.json` — removed by Task 2 `<automated>` on pass), `T/p7-realhost-result.json` (compact JSON, `11,944` bytes, SHA-256 `31477b605bc23f8e0496223bf1ac0bcb08295444213f8b3639807cf592037009` — printed between markers in Task 3 `<automated>` stdout and removed there on pass), `T/p7-disp-backup` (`cp -p` backups + `planning-meta.sha256` — removed by Task 3 `<automated>` after checks passed), and all five `mktemp -d` scenario sandboxes `T/p7-rh-*` (deleted by harness after offline SQL reads and server/desktop exit — verified `NO p7-rh sandboxes`).
  - Executor scratch log dir `T/p7-04-logs` (verify stdout/stderr captures and a byte-identical copy of `result.json` for SUMMARY composition): deleted by executor immediately after SUMMARY write and before final self-check so zero Plan `07-04` temp scratch remains. Prior sibling backup dirs `T/p7-02-backup` and `T/p7-03-backup` from Plans `07-02`/`07-03` were left untouched (outside this plan's cleanup list — scope boundary).
- **Tracking files updated after `status: complete` and `## Self-Check: PASSED` via official non-git `gsd_run query` verbs only** (never `gsd_run query commit`): `.planning/ROADMAP.md` (`roadmap.update-plan-progress`), `.planning/STATE.md` (`state.advance-plan`, `state.update-progress`, `state.record-metric`, `state.add-decision`, `state.record-session`), and `.planning/REQUIREMENTS.md` (`requirements.mark-complete DBT-01` only after `requirements.ready-ids` returned `ready: ["DBT-01"]` and `rh_closure_pass === true`). `.planning/PROJECT.md` never modified by any of these verbs. Exact verb responses recorded in `## Tracking Close-Out Log`.

## Evidence

### [Build/check]

All Cargo commands, `bash scripts/guardrails.sh`, `bun scripts/web-clock.ts`, wasm32 `cargo check` and Node scripts executed with working directory `packages/desktop` except the verbatim Task 1 `<automated>` subshell which was extracted byte-for-byte from `07-04-PLAN.md:153` and launched from repo root (its first command is `cd packages/desktop`). Cargo commands ran strictly sequentially (never concurrently, never with `--manifest-path` from repo root). Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `pwsh` usage (`pwsh` not installed on this macOS host — used official `bash scripts/guardrails.sh` and the exact two macOS constituents of `scripts/web.ps1 -Check` per `packages/desktop/AGENTS.md:32,44` and `06-04-SUMMARY.md:118`).

Platform: macOS (`Darwin` arm64). Binary `packages/desktop/target/debug/opencode-desktop` (Mach-O arm64, no `.exe`).
- **Final binary SHA-256** (`shasum -a 256 target/debug/opencode-desktop`): `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` (size `478,817,424` bytes; identical to `07-03` post-build binary because zero `.rs` edits occurred after `07-03` and Task 1 clean `cargo build` confirmed fresh/up-to-date in `0.18s`).
- **Binary mtime:** true UTC `2026-12-30T19:13:31.498Z` (`stat -f '%m'` epoch → UTC ISO); raw `stat -f '%Sm' target/debug/opencode-desktop` output `Dec 31 03:13:31 2026` (local timezone UTC+8). Part 1 Story SHA record at `2026-12-30T19:34:42Z` matched before and after all 12 Story exports and all real-host runs.
- Pre-`07-04` code review (`07-REVIEW.md`, `standard` depth, 8 Phase 7 `.rs` files) already had `status: clean` (`critical: 0, warning: 0, info: 0, total: 0`) with zero `--fix` edits; Plan 04 made zero `.rs` edits.

| Step | Exact command (cwd `packages/desktop` unless noted) | Exit | Observed output / result |
|------|------------------------------------------------------|------|--------------------------|
| 1. Feature `cargo check` | `cargo check -p opencode-feature-workspace-registry --offline` (inside verbatim Task 1 gate) | `0` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.13s` — **0 feature warnings/diagnostics**. |
| 2. Feature clippy | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` (inside Task 1 gate) | `0` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.15s` — **0 diagnostics, 0 warnings under `-D warnings`**, zero `#[allow(dead_code)]`. |
| 3. Desktop `cargo check` | `cargo check -p opencode-desktop --offline` (inside Task 1 gate) | `0` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.29s` — pre-existing warnings only: `opencode-desktop (lib) generated 15 warnings` plus pre-existing `session-view` 1 (`StickyClamp`), `opencode-plugin-runtime` (`fetch_update`), `timeline-extras` 2. `grep` over full stderr for `scroll.rs` / `v11.rs` / `workspace_registry.rs` / Phase 7 symbols: **0 warnings** (only `Checking opencode-feature-workspace-registry` progress line matched crate name). |
| 4. Desktop `cargo build` | `cargo build -p opencode-desktop --offline` (inside Task 1 gate) | `0` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.18s` — fresh/up-to-date on final source, produced/confirmed `target/debug/opencode-desktop` (`478,817,424` bytes); pre-existing lib warnings + macOS `ld: __eh_frame section too large ... compact unwind` linker note only; **0 warnings referencing Phase 7 files/symbols**. |
| 5. Guardrails | `bash scripts/guardrails.sh` (inside Task 1 gate, exact `g` capture with `14/14 passed` assertion) | `0` | `guardrails: ok (14/14 passed in 0.3s)` — `arch check: ok (40 features, 32 crates, 6 apps/desktop/src root files, 93/94 effective App fields ..., 0 cycles, 0 files >800 in desktop/features/crates, 0 crate::* wildcards)`; `file-size` `over 800: 8, over 1500: 0, errors: 0, warnings: 8` (all 8 pre-existing untouched `browser-engine`/`plugin-spec` files); `folder-shape` `families: 0, folders over 40: 0, errors: 0, warnings: 0`; `dialog size: errors: 0`; `tables check: ok` (`stories: 146 registered, 146 ordered`, `commands: 83 registered`, `plugin spec: ok`); `plugin-props` `0 error(s)`; `external open: errors: 0`; `net-trust` `errors: 0`; `engine-revision: ok (76)`; `office-engine-revision: ok (15)`; `cursor allow-list: 91 entries, 101 calls, errors: 0`; `text clip: errors: 0`; `private strings: 1632 files checked, errors: 0`; `motion-check: ok (253 files scanned)`. |
| 6a. Web clock | `bun scripts/web-clock.ts` (inside Task 1 gate, exact output capture with substring assertion) | `0` | `web clock: 2089 files in 60 crates, no std::time::Instant or SystemTime::now` |
| 6b. wasm32 `cargo check` (exact `web.ps1` `-SplitWasm` `-Check` flags) | `env -u RUSTFLAGS -u CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS CARGO_ENCODED_RUSTFLAGS="$encoded" cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` (exact bash array from plan `:153`) | `0` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 6.63s` — exit 0 on first try (no non-offline retry needed, `cargo fetch` never run). Pre-existing `opencode-web` dependency warnings only (`opencode-desktop (lib) generated 53 warnings` under wasm cfg — pre-existing unrelated `surfaces/files`/`sidebar`/`terminal` items, **0 mentioning `scroll.rs`, `v11.rs` or Phase 7 symbols**). Symbolic `CARGO_ENCODED_RUSTFLAGS` (`0x1F` separator, `RUSTFLAGS`/`CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS` unset): `--cfg` `getrandom_backend="wasm_js"` `-C` `target-feature=+simd128` `--cfg` `rune_wasm_split` `-C` `link-arg=-zstack-size=2097152` `--remap-path-prefix=<desktop>=/app` `--remap-path-prefix=<cargo-home>/registry/src=/cargo/reg` `--remap-path-prefix=<cargo-home>/git/checkouts=/cargo/git` `--remap-path-prefix=<sysroot>=/rustc` (`<desktop>` = `packages/desktop` absolute root, `<cargo-home>` = `${CARGO_HOME:-$HOME/.cargo}`, `<sysroot>` = `rustc --print sysroot`). |
| 7a. Verbatim PITFALLS §1.1 untracked guard (Part A) | `node /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-verify/p04_untracked.cjs` (Part A programmatically verified character-for-character equal to `PITFALLS.md:1398-1464` before Part B) | `0` | Enumerated `apps/desktop/src/stories/shell/workspace_registry/v11.rs: 421 raw lines` and `features/workspace-registry/src/scroll.rs: 434 raw lines`; printed `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`, **zero `WARN-REVIEW-CURSOR`** and zero folder-family FAILs. |
| 7b. Phase 7 untracked/hygiene append (Part B) | Same `p04_untracked.cjs` process (Part B IIFE with fresh `fs7`/`cp7` identifiers) | `0` | `phase7 untracked new .rs files: ["apps/desktop/src/stories/shell/workspace_registry/v11.rs","features/workspace-registry/src/scroll.rs"]` (both asserted in `newRs` AND `git ls-files --others --exclude-standard` AND absent from tracked `git ls-files`); printed all 8 per-file line counts/limits (below); asserted zero test attrs/paths, `use crate::*`, `allow(dead_code)`, `.cursor(`/`.selectable(`/`.link(`, `std::time::(Instant\|SystemTime)`/`SystemTime::now`/`std::env::var` across all 8 files + `sessions.rs` (9 files), zero `std::time` substring in `scroll.rs` and `v11.rs`, `#![forbid(unsafe_code)]` in `lib.rs`, `session_*.rs` sorted `== ["session_cache.rs"]`, zero `scroll_*.rs` entries, zero `v11.rs` hex color literals; printed `p04-untracked-and-hygiene: OK`. |
| 7c. Code audit script | `node /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-verify/p04_code_audit.cjs` | `0` | `p04-code-audit: OK` (details and line citations in `### [Code audit]`). |
| 8. Protected SHA-256 manifest | `shasum -a 256 -c /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-baseline/protected-sha256.txt` | `0` | **17/17 `OK`**: `features/workspace-registry/src/focus.rs`, `dialog.rs`, `sessions.rs`, `session_cache.rs`, `model.rs`, `row_view.rs`, `apps/desktop/src/shell/tabs/actions.rs`, `session/events/react.rs`, `session/events/incoming.rs`, `session/events/mod.rs`, `shell/view/sidebar.rs`, `tick.rs`, `kernel.rs`, `stories/shell/mod.rs`, `stories/order.rs`, `Cargo.toml`, `Cargo.lock` — all `: OK` (all 17 files byte-identical to Plan 01 baseline). |
| 9. Explicit line-budget loop (`wc -l`) and forbidden-path `git diff` | In Task 1 `<automated>` loop over 8 `file:limit` pairs; `git diff --name-only -- scripts/cursor-allow.txt scripts/folder-shape-exceptions.txt scripts/file-size-exceptions.txt scripts/arch-check-exceptions.txt Cargo.toml Cargo.lock features/tick-cadence crates/opencode-i18n/locales`; `git -C ../.. diff --name-only -- packages/core packages/server packages/protocol packages/schema docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md docs/changes/20261225-workspace-registry-v2-remake/requirement.md` | `0` | Every line-budget `test "$n" -le "$lim"` passed; **all three `git diff --name-only` outputs empty** (`test -z "$out"` passed on each). Also `shasum` protected manifest above proves `tick.rs`/`kernel.rs`/`focus.rs`/`dialog.rs`/Story `mod.rs`/`order.rs` zero diff. |
| 10. Staged git diff check and verbatim Task 1 `<automated>` subshell | `out=$(git diff --cached --name-only); test -z "$out"`; entire verbatim subshell from `07-04-PLAN.md:153` launched via `bash` from repo root | `0` | `git diff --cached --name-only` output `""` (empty). Whole verbatim Task 1 `<automated>` subshell: `TASK1_AUTOMATED_EXIT=0 DURATION_SECS=15` (run once — no source fixes needed, no re-run required because no `.rs` changed). |

Per-file raw line counts and caps from `p04_untracked.cjs` (also checked by `wc -l` loop in `<automated>` — all `<= 800` hard cap too):

| File (relative to `packages/desktop`) | Raw lines | Limit | Status |
|---|---:|---:|---|
| `features/workspace-registry/src/scroll.rs` | `434` | `760` | PASS |
| `features/workspace-registry/src/state.rs` | `467` | `760` | PASS |
| `features/workspace-registry/src/lib.rs` | `531` | `760` | PASS |
| `features/workspace-registry/src/view.rs` | `552` | `760` | PASS |
| `features/workspace-registry/src/actions.rs` | `726` | `760` | PASS |
| `apps/desktop/src/workspace/registry.rs` | `573` | `760` | PASS |
| `apps/desktop/src/stories/shell/workspace_registry.rs` | `693` | `720` | PASS |
| `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | `421` | `520` | PASS |

### [Code audit]

`p04_code_audit.cjs` (pure read-only Node, zero file writes, comments stripped via `stripLineComments` before function/block audits) printed **`p04-code-audit: OK`** (exit `0`, standalone run from `packages/desktop` and inside verbatim Task 1 `<automated>` gate). Paths below are relative to `packages/desktop`; line numbers verified on current post-edit source (and unchanged by this plan).

1. **`scroll.rs` purity, `Persist` gating, runner gate (`p04_code_audit.cjs` check 1 + `UI-SPEC:569`):**
   - `pub enum ScrollPhase` at `features/workspace-registry/src/scroll.rs:21` with four valid-only variants: `WaitingRender { target: f64 }` (`:23`), `Restoring { target, started_at, due, deadline, retries, last_max_at_ask }` (`:25-32`), `Landed { offset: f64 }` (`:34`), `Idle` (`:36`).
   - `pub struct ScrollState` at `scroll.rs:41` has ONLY `phase`, `saved`, `observed`, `max` plain fields (`:42-45`) — **zero `Cell` fields**. `ScrollState::new` at `scroll.rs:51` sanitizes `saved` and starts in `WaitingRender` iff `saved > 0.0` else `Idle`.
   - `pub fn scroll_step` at `scroll.rs:100`: `hasNone` verified for `Tx`, `host`, `registry_mut`, `storage_`, `now_ms`, `tx.clock`, `Instant`, `SystemTime`, `std::time`, `unwrap(`, `expect(` — pure `(state, event) -> Vec<ScrollEffect>` with time only from event payload `now` (events enum at `scroll.rs:67`, effects at `scroll.rs:79`: `ScrollTo`/`WakeAt`/`CancelWake`/`Persist`).
   - `is_user_source` (`scroll.rs:90` `Direct | Momentum`, branch at `scroll.rs:169`): every `Persist(` in `scroll_step` lies strictly inside `uBlock` (`uIdx < p < uIdx + uBlock.length` — sole `Persist(offset)` at `:180`); `uBlock` contains exact `offset != state.saved` (`:170`) and `state.saved = offset` (`:173`) and excludes `RESTORE_EPS`, cancels `Restoring` wake (`CancelWake` at `:177` when `was_restoring`). Non-user `Observed` in `Restoring` (`:186-212`) retries on `max > last_max_at_ask + RESTORE_EPS` (`:191`) or bounded `Tick` (`:231-247`) only while `now < deadline` (`:193`, `:231`, fixed `deadline = now + RESTORE_WINDOW_SECS` (`2.0s`, `:14`) set once on entering `Restoring` at `:151`) and `retries < MAX_RESTORE_RETRIES` (`32`, `:16`, `:194`, `:231`); `offset + RESTORE_EPS >= target` lands to `Idle` with `CancelWake` (`:187-189`, `:224-226`); budget/deadline expiry transitions to `Landed { offset }` with `CancelWake` and zero `Persist` (`:207-210`, `:248-249`); `Landed` ignores non-user echoes (`:213-216`). `UserInput` (`:252-263`) cancels `WaitingRender`/`Restoring` with `CancelWake`; `Disabled` (`:116-123`), `Reset` (`:102-115`), `SetSaved` (`:124-135`) explicit.
   - `SCROLL_RESTORE_WAKE_KEY` at `scroll.rs:268` `WakeKey::new(0x7773_7372_3030_3031)` distinct from `SESSION_FOCUS_WAKE_KEY` at `focus.rs:19` `WakeKey::new(0x7773_6672_3030_3031)` (`WakeKey::new` values verified unequal). `sScroll` `hasNone` `unwrap(`/`expect(`/`allow(dead_code)` and test-attr regex zero matches.
   - `persist_user_offset` (`scroll.rs:378`): `!host.persists()` early return (`:382`), `Phase::Waiting` skip (`:387`, `:399`), `doc.set_scroll_top(` on candidate in-memory doc (`:404`, `:414`, `:419`), single `storage_write_json` (`countOcc == 1`, `:431`) AFTER the closed `registry_mut()` block (`};` at `:429` between `registry_mut()` `:394` and `storage_write_json` `:431`), zero `apply_change` inside `persist_user_offset` (direct `doc.set_scroll_top` + `Phase::BootedDirty`/`Ready` commit so user offset never re-enters `apply_change` recursion).
   - `pub(crate) fn drain` (`scroll.rs:282`): gated `if still_restoring && let Some(y) = last_scroll_to {` (`:368`) executing `tx.scroll_to_instant_f64(scroll_key(&active_scope), 0.0, y)` (`:369` — exact `scroll_to_instant_f64` and `scroll_key(&active_scope)` tokens verified; never `ScrollTo` when batch ends outside `Restoring`), wake armed only when `still_restoring` (`:364-366`), `CancelWake` on `requested_cancel` (`:361-363`), `Persist` dispatched last (`:372-374`) after all `RefCell` borrows dropped.

2. **Legacy removal and `view.rs` render purity (checks 2 and 6):**
   - Non-comment `state.rs`, `lib.rs`, `view.rs` contain **zero** occurrences of `restore_pending`, `restore_issued`, `restore_armed`, `restore_ignore`, `scroll_sink`, `take_scroll_restore`, `note_rendered`, `drain_scroll` (all 8 legacy tokens checked via `hasNone`).
   - `view.rs` `pub fn sidebar` at `view.rs:51`: `s.registry().push_scroll_input(scope.clone(), generation, ScrollInput::Rendered)` (`:56`), `doc.expanded(&key)` still read (`:78`), `on_scroll_offset` (`:150`) pushes `ScrollInput::Observed { offset, max, source }` (`:161`) via non-blocking `scroll_inbox.try_borrow_mut()` (`:157`); `sideB` `hasNone` for `registry_mut`, `.borrow_mut(`, `.set(`; substring from `on_scroll_offset` to end of `sideB` has zero `tx.`, `registry_mut`, `.set(`. Zero `row_open` (`view.rs` never references Phase 8 symbol) and zero `.cursor(`/`.selectable(`/`.link(`.

3. **`state.rs` `DialogState` exhaustive helpers and `State` delegations (check 3, `impl`-scoped slices):**
   - Line-anchored `impl DialogState` (`state.rs:107`) located before first `impl State` (`state.rs:349`) (`iDlg >= 0 && iSt >= 0 && iDlg < iSt` verified; second `impl State` at `state.rs:395` never confused).
   - `enum DialogState` (`state.rs:87`) contains `Closed`, `Rename`, `Remove` and **not** `MaintainExpanded` (Phase 11 variant intentionally absent).
   - All 7 helpers searched strictly inside `sDlgImpl`: `scope` (`:108`), `generation` (`:115`), `return_focus` (`:122`), `overlay_id` (`:131` — returns `Some(crate::RENAME_OVERLAY_ID)`/`Some(crate::REMOVE_OVERLAY_ID)`/`None` at `:134-135`), `is_open` (`:139` — returns `false`/`true` at `:141-142`), `rename_edit` (`:146`), `rename_edit_mut` (`:153`): each `m.length > 0`, zero `_ =>` (`!m.includes('_ =>')`), and `hasAll` of `Self::Closed`, `Self::Rename`, `Self::Remove` (arms cover each variant explicitly or via exhaustive or-patterns naming all three `Self::*` variants — all three `Self::*` tokens verified present per function).
   - Strictly inside first `sStateImpl` (`state.rs:349`): `pub fn rename_dialog_open` (`:377`) and `pub fn remove_dialog_open` (`:381`) remain `pub fn` and use `overlay_id()`; `pub(crate) fn rename_edit` (`:385`) and `pub(crate) fn rename_edit_mut` (`:389`) delegate to `self.dialog.rename_edit(` / `self.dialog.rename_edit_mut(`.

4. **`actions.rs` candidate seam, visibility and dialog consumers (check 4):**
   - Visibility: `hasAll(sAct, ['pub(crate) fn apply_change(', 'fn register_in(', 'pub(crate) fn add_folder_in(', 'pub(crate) fn is_current('])` and `hasNone(sAct, ['pub(crate) fn register_in', 'pub fn register_in'])` — `register_in` stays private while `apply_change` (`actions.rs:178`), `add_folder_in` (`actions.rs:260`), `is_current` (`actions.rs:286`) are `pub(crate)`.
   - `pub(crate) fn apply_change` (`actions.rs:178`): strictly ordered `candidate.set_scroll_top(machine_saved)` (`:204`) `<` `change(&mut candidate, ...)` (`:205`) `<` `if !changed` (`:206`, early `return false` with zero `registry_mut`) `<` `commit_candidate` (`:209`); `hasNone(ap, ['registry_mut', 'storage_write_json', 'sync_scroll'])` — own body has zero direct slot mutation or storage write (`machine_saved` read from `ss.scroll.borrow().saved` under read-only `host.registry()` at `:198`).
   - Private `fn register_in` (`actions.rs:96`): strictly increasing indices of `candidate.set_scroll_top(machine_saved)` `<` `candidate.register(` `<` `if !result.changed` `<` `commit_candidate`; zero `registry_mut`/`storage_write_json`/`sync_scroll` in own body.
   - `fn commit_candidate` (`actions.rs:212`): `hasAll` `Phase::Booted(`, `Phase::BootedDirty(`, `Phase::Ready(`, `Phase::Waiting` (`:228`, `:237`, `:241`, `:246`); `persists` captured from `host.persists()` (`:217`) gating `Booted → BootedDirty` transition (`:229-234`) and `Ready` write value (`:242`); single `registry_mut` block (`:222`) closed by `};` (`:251`) before the single `storage_write_json` (`countOcc == 1` at `:253`, index after `registry_mut` and slice between them includes `};`); `Waiting` restores `Phase::Waiting` with `commit_ok = false` and zero write (`:246-249`).
   - Five close consumers — `clear_dialog_state` (`actions.rs:495`), `close_dialog_without_focus` (`actions.rs:506`), `cancel_dialog` (`actions.rs:514`) from `sAct`, `close_stale_dialog` (`lib.rs:229`) and `clear_disabled_state` (`lib.rs:241`) from `sLib` — all satisfy `hasNone` for `DialogState::Rename`, `DialogState::Remove`, `was_rename`, `was_remove`, `if let DialogState::` and do not match `/matches!\s*\([^)]*DialogState::/` (`MenuState`/`DragState` `matches!` not blanket-banned and preserved, e.g. `MenuState::Closed` in `clear_disabled_state`):
     - `close_dialog_without_focus`: `hasAll` `.overlay_id()`, `clear_dialog_state`, `on_overlay_closed`; `hasNone` `return_focus`, `tx.`.
     - `close_stale_dialog`: `hasAll` `.scope()`, `close_dialog_without_focus(host)`; zero `return_focus`.
     - `clear_disabled_state`: `hasAll` `.is_open()`, `scroll_inbox`; zero `return_focus`.
     - `cancel_dialog` (whitespace-normalized): `hasAll` `is_current(`, `dialog.return_focus()`, `tx.return_focus(target, tx.focus_visible())`, `.overlay_id()` — stale scope/generation validated via `is_current(` before returning focus on real `tx`.
     - `clear_dialog_state`: includes `rename_edit_mut` and `DialogState::Closed`.
   - Focus-pattern matrix preserved in submitters: `submit_rename` (`actions.rs:534`) retains `DialogState::Rename` and `title.is_empty()`; `confirm_remove` (`actions.rs:564`) retains `DialogState::Remove` and `registry-add-folder-empty` — untouched bodies.
   - `set_scroll_top` (`actions.rs:40`): signature header contains no `tx:` param; body contains `ScrollEvent::SetSaved` and `pending_scroll_wake_cancel.set(true)` (defers wake cancel flush to `after_stream` real `tx`).

5. **`lib.rs` scheduler, hydration separation and cross-stage `.after_all` legality (checks 5 and 7, `UI-SPEC:570,572`, `ROADMAP:63`):**
   - `#![forbid(unsafe_code)]` present in `lib.rs` (`lib.rs:8`). `mod scroll;` at `lib.rs:23`, crate-root `pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};` at `lib.rs:27`.
   - `pub fn poll` (`lib.rs:321`, `INGEST_HYDRATE` via adapter `"workspace_registry.poll"` at `apps/desktop/src/workspace/registry.rs:562`): calls `poll_host_steps(host, tx)` (`lib.rs:322`) before `crate::focus::poll_focus_restore(host, now, tx)` at the end on real `tx` (`lib.rs:323`, `changed |= ...`); zero `scroll::drain` and zero `SCROLL_RESTORE_WAKE_KEY` inside `poll`.
   - `scroll::drain` appears **exactly once** in all of `lib.rs` (`countOcc(sLib, 'scroll::drain') === 1`) — inside `pub fn after_stream` at `lib.rs:329` (`scroll::drain(host, now, tx)` at `:347`, `countOcc(afterB, 'scroll::drain') === 1`).
   - `after_stream` body order (`lib.rs:329-349`): mode-off early return with `pending_scroll_wake_cancel.replace(false)` → `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` (`:330-335`, first `.replace(false)`), scope document/has-doc consistency early return also flushing `.replace(false)` (`:337-343`, second `.replace(false)` — `countOcc(afterB, 'pending_scroll_wake_cancel.replace(false)') >= 2` verified), then strictly ordered `flush_loads` (`:344`) `<` `sync_spelling(` (`:346`) `<` `scroll::drain(host, now, tx)` (`:347`) with `changed |=` accumulation (`:346-347`). `hasNone(afterB)` verified for `poll_focus_restore`, `ensure_scope_exists`, `availability`, `waterline`, `add_open`, `wake_at_key` — later-phase slots are not pre-populated (only Phase 7 modules present).
   - `fn poll_host_steps` (`lib.rs:351`): `hasNone` for `flush_loads`, `sync_spelling`, `scroll::drain`, `SCROLL_RESTORE_WAKE_KEY`, `poll_focus_restore`, `pending_scroll_wake_cancel.replace(false)`; `hasAll` for `hydrate_scope`, `drain_picked`, `close_stale_dialog`, `SESSION_FOCUS_WAKE_KEY`, `pending_scroll_wake_cancel.set(true)` — sets deferral flag only, never flushes effects on throwaway `Tx`.
   - `pub fn prepare` (`lib.rs:447`): `hasAll` `Tx::default()` and `poll_host_steps(host, &mut tx)`; `hasNone` for `poll_focus_restore`, `scroll::drain`, `flush_loads`, `SCROLL_RESTORE_WAKE_KEY`. Rationale (Phase 6 review fix preserved): `prepare(s, s.clock())` (adapter setup `add_setup("workspace_registry.prepare"` at `registry.rs:557`) runs on `Tx::default()` so any `Tx` effect emitted there would be silently dropped — keeping `flush_loads`/`scroll::drain`/`poll_focus_restore` out of `prepare` and flushing `pending_scroll_wake_cancel` only on `after_stream`'s real `tx` guarantees zero dropped `Tx` effects.
   - `fn hydrate_scope` (`lib.rs:67`): `countOcc(hydB, 'sync_scroll()') === 1`, `countOcc(hydB, 'ScrollEvent::Reset') === 2` (Boot and Ready non-promotion paths only — `BootedDirty → Ready` promotion does not reset scroll machine), zero `tx.cancel_wake` inside `hydrate_scope`.
   - Adapter scheduling (`apps/desktop/src/workspace/registry.rs:557-571`): `add_setup("workspace_registry.prepare"` (`:557`), `INGEST_HYDRATE` `"workspace_registry.poll"` calling `opencode_feature_workspace_registry::poll(s, now, tx)` (`:562`), and `crate::tick::stage::DERIVE_TIMELINE` (`:567`) `"workspace_registry.after_stream"` (`:568`) calling `opencode_feature_workspace_registry::after_stream(s, now, tx)` (`:569`) with `.after_all(&["tick.stream", "jobs.poll"])` (`:571` — regex matched). Every line containing `workspace_registry.after_stream` has zero `INGEST_` and zero `.after(`; `kernel.rs` and `tick.rs` contain zero `"workspace_registry.after_stream"`.
   - `.after_all` legality & non-starvation rationale: `jobs.poll` is scheduled at `INGEST_PAGES` and `tick.stream` at `INGEST_STREAM` — both in `Phase::Ingest` (`tick.rs:64-70`), which precedes `Phase::Derive` `DERIVE_TIMELINE`; therefore `.after_all(&["tick.stream", "jobs.poll"])` is an intra-downstream dependency on already-earlier stages (legal in `KernelBuilder`, never cross-stage panic), and no `INGEST_*` system has a reverse `.after(...)` edge pointing back to `after_stream`. In `features/tick-cadence` skip tables `workspace_registry.after_stream` is unlisted, so it falls back to flags `0` and is **never skipped** on Quiet/Drag or cadence tiers, while `workspace_registry.poll` keeps its existing hydration cadence and forces `fast_exit_ok = false` (preserved; `features/tick-cadence` `git diff` empty).

6. **HIST / temporary hook isolation, Visual Freeze and `DC-15` boundary (check 8 + `must_haves`):**
   - `stripLineComments` of every `.rs` in `features/workspace-registry/src/` plus `apps/desktop/src/workspace/registry.rs` plus `apps/desktop/src/stories/shell/workspace_registry.rs` and `v11.rs` has **zero** matches for `/rewind|fork_from|message_items|copyMessage|undoMessage|revertMessage|tx\.copy/i` and **zero** for `/V11_TEMP_DIAGNOSTIC_HOOK/`.
   - Visual Freeze / scope discipline: zero future-phase symbols (`availability`, `waterline`, `add_open`, `row_open`, `MaintainExpanded`) in Phase 7 seam functions; `model.rs` `git diff` empty and protected SHA `OK` (so `04-IN-01` helpers `with_scroll_top`/`entry_for_key`/`version` and `version` field/JSON key are NOT prematurely deleted — Phase 11 owns zero-caller removal); `focus.rs` and `dialog.rs` protected SHA `OK` and `git diff` empty; `HostPlatform` and `directory_key` normalization untouched for `DC-15` Option B (no Windows-path/platform fallback edits, `Cargo.toml`/`Cargo.lock`/locale JSONs untouched).

### [Model/Story — persists()==false]

> **Evidence class boundary:** Everything in this section is headless Rune Story observation on the in-memory fixture (`persists() == false`) at final binary SHA-256 `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059`. It is **NOT** real-host SQLite/localStorage persistence proof, **NOT** `Booted`/`BootedDirty` hydration storage-write timing proof (`install` enters `Phase::Ready` directly and `persist_user_offset` early-returns on `!persists()`), **NOT** prompt/composer focus proof (`fixture_run.stage.is_some()` holds `StageHeld`), and **NOT** human attendance. `App::attended()` is never cited as human attendance (`App::attended()` source is simply `!headless() || harness_writes()` — a storage-write permission flag, not human presence).

All 12 exports ran from `packages/desktop` using `./target/debug/opencode-desktop` (Mach-O, no `.exe`), each exiting `0` (normal Rune headless summary logs captured in external temp, later cleaned), with all outputs written only to `T/p7-story-final` (`W`):
- Common flags `F = --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --settle --at 1.0`.
- Script files written via Write tool into `W`: `v.json` (`[{"t": 0.2, "type": "type", "text": "v"}]`), `vr.json` (`[{"t": 0.2, "type": "type", "text": "v"}, {"t": 0.4, "type": "type", "text": "r"}]`), `s.json` (`[{"t": 0.2, "type": "type", "text": "s"}]`).
- Exports: `v7-a.json` and `v7-b.json` (`F --variant "Scroll restore & retry"`), `after-v.json` (`F --variant "Scroll restore & retry" --script "$W/v.json"`), `after-vr.json` (same with `vr.json`), `lifecycle-s.json` (`F --variant "Lifecycle" --script "$W/s.json"`), and `after-v0.json`..`after-v6.json` with exact `07-01` baseline flag form (`--fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant "<NAME>" --settle --at 1.0 --tree "$W/after-v<k>.json"`, names in exact order `"Empty"`, `"Lifecycle"`, `"Damaged document"`, `"No-op guard"`, `"Sorting, fold and scroll"`, `"Path boundaries"`, `"Status & time"`).
- Binary SHA before Story exports = after Story exports = `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` (unchanged, never rebuilt in Task 2/3). `p04-story-check` ran once in action step from `packages/desktop` and again inside verbatim Task 2 `<automated>` gate — both printed identical `p04-story-all-checks: OK` and exited `0` (`TASK2_AUTOMATED_EXIT=0 DURATION_SECS=1`; Task 2 gate then deleted `W` and confirmed `test ! -e "$W"`).

**Full `p04_story_check.cjs` stdout (identical in action run and Task 2 `<automated>` gate):**

```text
variant 7 row indices strictly increasing: row_indices=3860,3869,3878,3887,3896,3905
row[1] idx=3860: restore 420 on late growth -> phase=idle saved=420.0 stored=420.0 persist=0 scroll_to=2 wake_armed=false
row[2] idx=3869: 99999 cap byte-identical -> phase=landed saved=99999.0 stored=99999.0 stored_eq=true persist=0 scroll_to=1 wake_armed=false
row[3] idx=3878: Direct user scroll cancel + persist once -> direct: phase=idle saved=168.0 cancel_p=1 tail_st=0 tail_p=0; mom: cancel_p=1 tail_p=0
row[4] idx=3887: unchanged offset zero persist -> phase=idle saved=168.0 persist=0 effects=0 scroll_to=0 wake_at=0
row[5] idx=3896: input cancel -> in_phase=idle in_p=0 in_cw=1 later_st=0 later_p=0 later_w=0 user_p=1 last_p=Some(136.0)
row[6] idx=3905: mode-off/scope-switch wake cancel -> off: phase=idle cw=1 p=0 late_st=0; sw: phase=waiting_render saved=88.0 cw=1 st=0; inbox: dropped=2 kept=1
determinism: trace count=14 traceSha256=8a8ac3b8bbfbdf0df6f5cd57ffd8af4d5d7568e422c97eb15f6291efc317ce0f byte_identical=true
after-v summary: doc_scrollTop=120.0 visible_rows=30 last_set_changed=true preview_stage=1 (present)
after-vr summary: doc_scrollTop=420.0 visible_rows=30 last_set_changed=none preview_stage=0 (present, detail === d0)
lifecycle-s: contains 'Last operation: Advance the saved scroll position changed: true' and '"scrollTop": 17.0'
p04-story-all-checks: OK
```

(The 7 per-variant `k=...` lines from `p04_story_check.cjs` are summarized in the two tables below with every SHA-256 and byte count verbatim.)

1. **Variant 7 default frame (`v7-a.json`):**
   - Six exact scenario rows found in `strings` at strictly increasing indices `3860, 3869, 3878, 3887, 3896, 3905` (listed verbatim in the stdout block above — all 6 exact matches).
   - Exact strings present in `strings`: `Scroll restore & retry (model/Story evidence only)`, `Live in-memory fixture preview (persists() == false)`, caveat `Observation text only. In-memory fixture (persists() == false), not real-host persistence or human-attendance evidence. Story scripts drive keys v, s, r, e only; never click quick-new buttons (they open official drafts/routes).`, initial preview summary `doc_scrollTop=420.0 visible_rows=30 last_set_changed=none preview_stage=0`, and trailing `Evidence\nModel/Story evidence only — in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.` (starts with `Evidence\nModel/Story evidence only`).
   - Default stage-0 `Selected scenario detail` (`d0`) verbatim:

   ```text
   Selected scenario detail
   ev=init@0.0 phase=waiting_render saved=420.0 fx=-
   ev=rendered@0.01 phase=restoring saved=420.0 fx=st,w
   ev=obs P max=120@0.05 phase=restoring saved=420.0 fx=-
   ev=obs P max=680@0.23 phase=restoring saved=420.0 fx=st,w
   ev=obs P landed@0.25 phase=idle saved=420.0 fx=cw
   ev=tick@0.30 phase=idle saved=420.0 fx=-
   ```

   Contains ` phase=restoring saved=420.0 fx=st,w` and ` phase=idle saved=420.0 fx=cw` and does not contain `saved=99999.0`.

2. **Determinism, `'v'`/`'r'` and variant 1 `'s'`:**
   - **Two-run determinism:** `traceStrings(v7-a)` (14 strings: 6 `ROWS` + 6 trace/detail entries per traversal — 14 total `ROWS`/`Selected scenario detail` strings in traversal order) JSON serialization byte-identical between `v7-a` and `v7-b` (`traceSha256 = 8a8ac3b8bbfbdf0df6f5cd57ffd8af4d5d7568e422c97eb15f6291efc317ce0f`).
   - **`'v'` advance (`after-v.json`):** contains exact `doc_scrollTop=120.0 visible_rows=30 last_set_changed=true preview_stage=1`; its detail differs from `d0` and contains `saved=99999.0` (first detail lines: `ev=init@0.0 phase=waiting_render saved=99999.0 fx=-`, `ev=rendered@0.01 phase=restoring saved=99999.0 fx=st,w`). Proves real candidate `set_scroll_top` advanced in-memory `420 → 120` (`changed == true`) and stage advanced `0 → 1` under `persists() == false`.
   - **`'v'` then `'r'` replay (`after-vr.json`):** contains exact `doc_scrollTop=420.0 visible_rows=30 last_set_changed=none preview_stage=0` and its detail string **strictly equals `d0`** — proves main `reset` reinstalled `420` fixture and `v11::reset` zeroed `PREVIEW_STAGE`/`LAST_PREVIEW_CHANGED`.
   - **Variant 1 `'s'` regression (`lifecycle-s.json`):** `strings` contains string with both `Last operation: Advance the saved scroll position changed: true` and `"scrollTop": 17.0` (in-memory `Candidate document (in-memory, persists() == false)` block: `12 + 5 = 17` `set_scroll_top` behavior unchanged).

3. **Variants `0..=6` pre/post Story-content byte-identity (UI-SPEC:450 structure-tree fallback — `p04_story_check.cjs` item 6):**

   **Non-`playground/playground-side` Story elements (`nonSide` filter on `elements` `path`):** equal nonzero element counts and byte-identical `JSON.stringify(nonSide(...))` with equal SHA-256 for all 7:

   | k | Variant name | Non-side count (`before == after`) | `non_side_before_sha256` | `non_side_after_sha256` | `story_content_byte_identical` |
   |---:|---|---:|---|---|---|
   | 0 | `Empty` | 828 | `40e0718c11b7f4899c38b0c06ba3c99fc52ac470ea8ca3371c85a7fcc0425d56` | `40e0718c11b7f4899c38b0c06ba3c99fc52ac470ea8ca3371c85a7fcc0425d56` | `true` |
   | 1 | `Lifecycle` | 828 | `1fef669dfc1da2db3a5bb928e4ead4a235f1bc8149bfbb3caa8481b8902019bb` | `1fef669dfc1da2db3a5bb928e4ead4a235f1bc8149bfbb3caa8481b8902019bb` | `true` |
   | 2 | `Damaged document` | 828 | `e0b4c754f9b549c944663308ede37b2836bb272a76640e1e06a9b82c5e1b7d49` | `e0b4c754f9b549c944663308ede37b2836bb272a76640e1e06a9b82c5e1b7d49` | `true` |
   | 3 | `No-op guard` | 828 | `e68e964acec1dc435c3594c0836c143cfb8454d895dabcace770d5c93cd5ff2d` | `e68e964acec1dc435c3594c0836c143cfb8454d895dabcace770d5c93cd5ff2d` | `true` |
   | 4 | `Sorting, fold and scroll` | 828 | `0d4eecb73749ca28619751560674390d02c9dac2981c3209b2a16a1470dea97c` | `0d4eecb73749ca28619751560674390d02c9dac2981c3209b2a16a1470dea97c` | `true` |
   | 5 | `Path boundaries` | 828 | `67b153fa6c59e75931df6de5a54ca912948c099575364b1c91b8ceb392ac6a18` | `67b153fa6c59e75931df6de5a54ca912948c099575364b1c91b8ceb392ac6a18` | `true` |
   | 6 | `Status & time` | 875 | `4b43623c2a47841805f902013ed189444626267a0b5e1449491de525f8e9bf88` | `4b43623c2a47841805f902013ed189444626267a0b5e1449491de525f8e9bf88` | `true` |

   **Whole-file wrapper byte sizes and SHA-256 (recorded honestly — whole-file `cmp` equality is NOT claimed because Rune's `--playground` chrome adds variant 7 and `'v'` buttons):**

   | k | `side_count_before` | `side_count_after` (`delta = +8` per variant, in `1..40`) | `before_bytes` | `after_bytes` (delta `+6,932`) | Whole-file `before_sha256` | Whole-file `after_sha256` |
   |---:|---:|---:|---:|---:|---|---|
   | 0 | 114 | 122 | 733,730 | 740,662 | `c570e509ed932acf7e4bfecd05a6136acb40fd1aaa9ce0428240fbf3ee35ab48` | `e196c79c9e993d097f46128aa591ba55b561056d863380c639709f4013a3b100` |
   | 1 | 114 | 122 | 734,430 | 741,362 | `15eb10f7f329123df18e4eb37185f2b1cc4517906c1d07a7f72d7e031bdaea33` | `88b039cf5f4eb1f47006cdb5698063fb051b66f25965d542aeba70efbd90e8c7` |
   | 2 | 114 | 122 | 734,117 | 741,049 | `2932ec2f588a76fd958315ae86789e36c9f69af12f6096978b562d5606db3733` | `2b47c245c4d3c83b32af3c05acfc96b4a7649505ecebd78448a5c2cc9dffc9d1` |
   | 3 | 114 | 122 | 734,647 | 741,579 | `0652dbdd19301eeb7f58233d17e01998a594641ef5dbc01ba9848b5a49bded9a` | `e4cbabccc081e30e26784d8e5b4fd8578ce991292785cadec445dfa32a0f36ef` |
   | 4 | 114 | 122 | 734,764 | 741,696 | `42a9c95ebf7710b6873b27a6808cf9dee6d08c024704e4e9a5d3ca56e0d3df1f` | `9ad3f98aebdb775b4c112066f4e13c2d87cc73031703c76f7603f9fa5ca43404` |
   | 5 | 114 | 122 | 735,638 | 742,570 | `929fb3ad15941dc168d17b1ff2068a58a8c9b8161416926550455baefeec6438` | `e4a949ede2b041e79ecc34e086b3115c09379e4ba03d6a3c65b9b0edbfc588fe` |
   | 6 | 114 | 122 | 779,450 | 786,382 | `d0f3d9aba0344fa56415ee079a11adfc809b5f44610e58b9e6d5f8b417b541c3` | `bbc4de910b14277191ba27d3d2a8e4448675969ab99e5f9fcdbc20d2007be8a2` |

   Sidebar delta verified programmatically in `p04_story_check.cjs` item 6: `sideAfter` keys include both `playground-variant-7` and `playground-trigger-v` while `sideBefore` keys contain neither, and `sideAfter.length - sideBefore.length` is `+8` on every variant (`114 → 122`, bounded in `1..40`). Root cause (also documented in `07-03-SUMMARY.md` `## Issues Encountered`): pinned Rune playground side column renders a picker button per `VARIANTS` entry and trigger button per `KEYS` entry, so appending variant index 7 and key `'v'` necessarily adds Rune's own `playground-variant-7` and `playground-trigger-v` buttons and shifts sidebar hint bounds. All Story stage content, `Candidate document`, accessibility and geometry outside `playground/playground-side` are byte-identical (`0` non-side element diffs, `7/7` SHA-256 matches).

### [Real-host — synthetic-attendance]

- **Binary path:** `packages/desktop/target/debug/opencode-desktop` (Mach-O arm64 native binary, no `.exe`, cwd `packages/desktop` on spawn).
- **Final binary SHA-256:** `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` — equals Task 1 build binary, Task 2 Story pre/post hashes, pre-launch/after-launch/after-exit/after-scenario/end-of-harness hashes (`shaCheckResults` all true), on-disk binary in Task 2 `<automated>` checker and Task 3 `p04_disp_check.cjs` current SHA. `binary_sha256_consistent_across_runs: true`. Zero `cargo` invocations and zero `.rs` edits in Tasks 2–3.
- **Binary mtime & run UTC timestamps:** binary mtime UTC `2026-12-30T19:13:31.498Z` (`stat -f '%Sm'` local `Dec 31 03:13:31 2026`); recorded run `started_at_utc: "2026-12-30T19:43:44.961Z"`, `finished_at_utc: "2026-12-30T19:44:43.603Z"` (harness duration `101s`, clean `exit 0`). (An earlier 101s harness pass on this exact unchanged binary SHA at `19:41:18Z` had a temp-script property-name typo `s.offset` instead of `s.off.offset` on C1/C2 pre-injection offsets; temp script was fixed and **the entire A–D suite was re-run cleanly from scratch on the same unchanged binary SHA** producing the results below — see `## Issues Encountered`.)
- **`binary_sha256_consistent_across_runs`:** `true`.
- **Evidence-class & attendance boundary:** Every row below is agent-run **`[Real-host — synthetic-attendance]`** on a native OS window driven by synthetic inspect RPC wheel/key events and read-only `tree`/`windows` sampling — **never human attendance**. `App::attended()` is not cited as human attendance (`App::attended()` is only `!headless() || harness_writes()`). Human-attended visual/theme/RTL/reduced-motion/UIA items remain literally `pending (manual/human-attended)` for Phase 12.

#### Isolation, process and SQLite lifecycle summary

- **External temp only:** all sandboxes created via `mktemp -d` matching `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-rh-XXXXXX` (5 separate sandboxes for A, B, C1, C2, D; exact paths recorded in `createdSandboxes` and deleted individually after offline SQL reads and process exit — `NO p7-rh sandboxes` verified). Scripts/sockets/DBs never written inside the repo. `external_temp_root_only: true`. Serialized `result.json` contains **no personal home path substrings** and **zero unredacted token** strings (asserted in harness before writing and by `p04_rh_result_check.cjs`). `result.json` compact byte size `11,944`, compact SHA-256 `31477b605bc23f8e0496223bf1ac0bcb08295444213f8b3639807cf592037009`.
- **Isolated `opencode serve` per scenario:** installed `opencode` CLI `v2.7.0` spawned as `opencode serve --hostname 127.0.0.1 --port <freePort>` (free port chosen by binding port `0` on `127.0.0.1` via `net.createServer` then closing) with `detached: true` (own process group — `pgid === child.pid` verified via `ps -o pgid= -p <pid>` before any signal), random per-run password in both `OPENCODE_SERVER_PASSWORD` and `OPENCODE_PASSWORD` (held only in memory, redacted everywhere), isolated `HOME`, `OPENCODE_TEST_HOME`, `XDG_DATA_HOME`/`XDG_CONFIG_HOME`/`XDG_CACHE_HOME`/`XDG_STATE_HOME`, `TMPDIR` under `<sandbox>/server-home`, cwd `<sandbox>/work` (no project config files present), `OPENCODE_DISABLE_MODELS_FETCH=1`, `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` and lowercase variants deleted, `NO_PROXY=127.0.0.1,localhost` (`no_proxy` too). HTTP 200 with Basic `opencode:<redacted>` verified via `node:http` (proxy-free) on `GET /api/project` and `GET /api/session` before creating sessions or continuing. Server DB lives inside isolated `HOME`/XDG dirs under `<sandbox>`.
- **Neutral directories & sessions:** directories `growth`, `alpha`, `beta`, `n-00`..`n-29` created via `fs.mkdirSync` under `<sandbox>/work/`; `path.normalize(dir) === dir` asserted for every directory (syntactic POSIX `directory_key` equals `dirPath`, no `/var` symlink alias). Root sessions created via HTTP `POST /api/session` with JSON `{ id: "ses_p7_<tag>_<n>", title: "P7 neutral session N", location: { directory: dir } }` — all HTTP `200` (45 root sessions in `growth` for A, C2 and D; raw session IDs never written to `result.json`).
- **Desktop env & launch:** args `["--live", "--server", serverUrl, "--directory", firstDir, "--inspect-socket", sockPath]` (for D appending `"--prefer", "reduce-motion"`), cwd `packages/desktop`, isolated `RUNE_DIRS_ROOT=<sandbox>/rune-dirs`, isolated `HOME`/`TMPDIR`/`XDG_*` under `<sandbox>/desktop-home`, `OPENCODE_SERVER_PASSWORD`/`OPENCODE_PASSWORD` = token, `LANG=en_US.UTF-8`, `LC_ALL=en_US.UTF-8`, proxy env stripped, `NO_PROXY`/`no_proxy` set. Explicit `--server` adopted as local `sidecar` scope (`"local"`) so storage key is bare `"workspace-registry.v1"` (`storage_key` `host.rs:136-139`) — confirmed at runtime: offline SQL found exact key `workspace-registry.v1` with `nav_mode="registry"` on every scenario.
- **Inspect RPC lifecycle (`--inspect-socket` v2 newline-delimited JSON-RPC 2.0 over Unix socket):** `hello` handshake → `windows` (`shown: true`) → setup-only `window.resize` `1280x860` and `window.foreground` → normal close ONLY via `quit` `{"confirm": true}` and child exit await (`quit_exit_code === 0` on **every** boot — Boot 0, calibration and observation; **zero SIGKILL/SIGTERM sent to any desktop**). Observation boots used fast start (`hello` → setup-only `window.foreground` → immediate read-only `tree` sampling) and verified window size from `tree.viewport`: `obs_first_viewport = [1280, 860]` on all 5 (`obs_resize_performed: false` on all 5 — persisted window size already `1280x860`, recorded honestly). Read-only `windows` state at observation: `shown: true`, `occluded: false`, `inputDenied: false`, `backgroundLocked: false`, `clockMode: "wall"`. Only read-only `tree`/`windows` RPCs used outside Scenario C injection steps; `input` RPC used only in C1 and C2 injection steps.
- **Offline SQLite seed & read protocol:** while desktop fully exited, Python 3 stdlib `sqlite3` (no `sqlite3` CLI needed) asserted `opencode.sqlite` exists after first boot (`<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`), updated `settings.v3` JSON preserving structure with `navigation.mode = "registry"` (removing `enabled: false` if present so `from_json` opts into `mode`) and `language` `{"locale":"en"}` rows, inserted exact seed `value` UTF-8 string bytes (`JSON.stringify` doc written to file and read as exact UTF-8) with fixed integer `seed_updated_at`, ran `DELETE FROM boot` and `PRAGMA application_id = 0`, committed, and verified `hex(value)` hex bytes and `updated_at` match seed plus `boot` count `0` and `application_id` `0`. Observation quit waited ~`2.1s` post-exit write-behind settle before Python `sqlite3` opened DB with **read-only `mode=ro` URI** and ran `SELECT hex(value), updated_at FROM state WHERE name='opencode.global.dat' AND key='workspace-registry.v1'` (all scenarios matched exact local bare key `workspace-registry.v1` on row 1 — zero fallback-key needed; `post.key = "workspace-registry.v1"`, `nav_mode = "registry"`).
- **Server/process cleanup & verification:** isolated servers stopped via `process.kill(-pgid, "SIGTERM")` ONLY on each server's own verified PGID (`pgid === pid`, in `spawnedServerPids`, never our own PID) — all 5 server processes exited and all PGID members gone (`leftover_server_pids_for_diagnostics_only: []` in `calibration`). Pre-existing `opencode-desktop` PIDs recorded via `ps -axo pid=,comm=` before any launch: `preexisting_desktop_pids: []`, `preexisting_untouched: true` (also pre-existing user `OpenCode` app PID `7732` observed before and still alive after — never signaled, never `pkill`ed). `leftover_desktop_pids: []`; all 15 spawned desktop PIDs and 5 spawned server PIDs verified `process.kill(pid, 0)` throws `ESRCH` by `p04_rh_result_check.cjs` (`spawned-pids-all-exited: OK`). Zero processes matching `opencode-desktop` or `p7-rh-` remained on `ps` after harness.

#### Calibration anchor method (zero hardcoded row heights)

For every scenario a `scrollTop: 0` calibration boot ran in the same sandbox with identical `entries` and `expanded` and window `1280x860` (`y_cal_list = 199` on all 5 scenarios), settled ~1.5s at offset `0` (machine `Idle`), recorded `y_cal` map of workspace header keys `registry-row-workspace:<dirKey>` → `rect[1]` (`header_count`: `3` for A/D/Growth layouts, `30` for B/C1 `n-*` layouts) and `y_cal_list = rect[1]` of `"registry-list-content"`, then normal `quit` exit `0`. Each observation sample computed `c_h = y_cal[h] - y_t[h]` over shared headers; `offset` used median `{c_h}` when `>= 1` shared headers and spread `<= 1.5` pt (`header-median` used on **100% of samples in every scenario** — `anchor_used_counts` shows `{"header-median": 38}` A, `35` B, `36` C1, `36` D — zero list-fallback samples needed), `max_header_spread_pt = 0` on every scenario, `shared_header_count_min` = `3`/`30` equal to full `header_count` (all calibrated headers stayed mounted at all sample times), and `list_crosscheck_ok: true` with `list_crosscheck_ok_ratio: 1` (`|offset - list_offset| <= 1.5` on all samples). `calibration.anchor_method` = `"header-median"`. `t_first_sidebar_ms` recorded per scenario (`0` on all 5 — sidebar present in very first observation sample) and `t_since_sidebar_ms = t_ms - t_first_sidebar_ms` used for pass timing windows.

#### Scenario A — `420` cold restore on `Growth` (45 sessions) — `status: "pass"`

- **Seed & result fields:**
  - Seed doc: `version: "workspace-registry.v1"`, `entries` = `Growth` (`order: 0`, `title: "Growth"`, full neutral `growth` dir `directory`) expanded (`expanded: { [growthKey]: true }`), `Alpha` (`order: 1`) and `Beta` (`order: 2`) collapsed; `scrollTop: 420`; 45 root sessions created in `growth` via HTTP `POST` 200 BEFORE boot. Fixed `seed_updated_at: 1798660000000`.
  - `status`: `"pass"`, `target`: `420`, `tolerance`: `0.5`
  - `reached_within_2s`: `true`, `reached_at_ms`: `0` (`reached_at_ms` is ms after `t_first_sidebar_ms = 0`, satisfying `>= 0 && <= 2000`)
  - `stable_after_reach_no_second_jump`: `true` (every sample from first reach through `t_since_sidebar_ms = 5135` ms within `420 ± 0.5` — in fact all samples are exact `420`)
  - `late_growth_observed`: **`false` (honest flag)** — first observation `tree` sample (`t_ms = 0`) already measured `offset = 420` and all subsequent 37 samples were `420`; initial content height / session cache was sufficient at first observed sidebar frame and initial `scroll_to_instant_f64` landed `420` on frame 1 before pre-sample early mount frames could be sampled. `late_growth_observed` is an honesty-only flag per plan and is not part of `A_pass`; no late-growth intermediate clamp is fabricated.
  - `seed_value_sha256`: `29d8f6d341b2b097dc31c456171d7ad4c2658db5bd81147647064b050dfd2f2b`
  - `post_value_sha256`: `29d8f6d341b2b097dc31c456171d7ad4c2658db5bd81147647064b050dfd2f2b`
  - `value_byte_identical`: `true`, `scrollTop_post`: `420` (`Math.abs(420 - 420) <= 1e-9`), `seed_updated_at`: `1798660000000`, `post_updated_at`: `1798660000000`, `updated_at_unchanged`: `true`
  - `quit_exit_code`: `0` (calibration `quit` exit `0`, Boot 0 `quit` exit `0`), `blocker`: `""`
- **Trajectory summary & full offset sample series (`t_ms:offset`, 38 samples):**

  | Window | Samples (`t_ms` ms from first sample; `t_first_sidebar_ms = 0`) | Offset (pt) |
  |---|---|---|
  | Initial (`t_ms = 0`) | `0` | `420` |
  | Early window (`0–500ms`) | `0, 127, 254, 390` | `420` throughout |
  | Mid window (`500–2000ms`) | `533` … `1933` | `420` throughout |
  | Post-deadline window (`2000–4500ms`) | `2072` … `4435` | `420` throughout, spread `0` |
  | Tail (`4500–5135ms`) | `4575, 4715, 4854, 4994, 5135` | `420` (no second jump) |

  Full series: `0:420, 127:420, 254:420, 390:420, 533:420, 675:420, 815:420, 957:420, 1097:420, 1237:420, 1377:420, 1516:420, 1656:420, 1796:420, 1933:420, 2072:420, 2211:420, 2351:420, 2486:420, 2622:420, 2762:420, 2902:420, 3037:420, 3177:420, 3317:420, 3457:420, 3596:420, 3736:420, 3875:420, 4014:420, 4154:420, 4294:420, 4435:420, 4575:420, 4715:420, 4854:420, 4994:420, 5135:420`.

#### Scenario B — `99999` cap byte-identical preservation and bounded retry stop — `status: "pass"`

- **Seed & result fields:** 30 all-collapsed neutral rows `n-00`..`n-29` (`title: "Neutral 00"`..`"Neutral 29"`, `expanded: {}`), `"scrollTop": 99999`, `version: "workspace-registry.v1"`, fixed `seed_updated_at: 1798660001000` (max scroll extent well below `99999` — observed clamp `349` pt, list genuinely scrollable).
  - `status`: `"pass"`, `post_deadline_no_jump`: `true`, `max_clamped_offset_observed`: `349`
  - `seed_value_sha256`: `8053f0315aa4b171464f0a0da8edc536df9170a5157073a7d0b87bab1056cd8c`
  - `post_value_sha256`: `8053f0315aa4b171464f0a0da8edc536df9170a5157073a7d0b87bab1056cd8c`
  - `value_byte_identical`: `true` (hex bytes identical), `scrollTop_post`: `99999` (strict `=== 99999` — never overwritten by `349` clamp), `seed_updated_at`: `1798660001000`, `post_updated_at`: `1798660001000`, `updated_at_unchanged`: `true`
  - `quit_exit_code`: `0` (calibration `quit` exit `0` too), `blocker`: `""`
- **Post-deadline spread & full series (35 samples, `t_since_sidebar_ms` through `4555` ms):** samples in `[2200, end]` window (`18` samples from `2264` to `4555`) have `min = max = 349`, spread `0.000 pt` (`<= 1.0`), and every sample with `t_since_sidebar_ms > 2100` has `offset = 349 <= max_clamped_offset_observed + 1.0` — zero pull-back toward `99999` and zero programmatic re-jump after retry budget stopped.

  Full series: `0:349, 121:349, 244:349, 369:349, 502:349, 638:349, 773:349, 909:349, 1046:349, 1181:349, 1317:349, 1452:349, 1587:349, 1721:349, 1856:349, 1992:349, 2129:349, 2264:349, 2398:349, 2533:349, 2665:349, 2800:349, 2934:349, 3070:349, 3204:349, 3338:349, 3472:349, 3607:349, 3743:349, 3878:349, 4014:349, 4149:349, 4284:349, 4420:349, 4555:349`.

#### Scenario C1 — `c1_99999_inflight_direct_cancel` (primary gate driving `C.status = "pass"`) — `status: "pass"`

- **Seed:** 30 all-collapsed neutral rows (`n-00`..`n-29`, `expanded: {}`, `scrollTop: 99999`), fixed `seed_updated_at: 1798660002000` — `99999` can never land so machine stays in `Restoring` for the full 2.0s logical retry window.
- **Injection & direction verification:** at first sample with `t_since_sidebar_ms >= 380`, injection fired at `injected_at_ms = 447` (`t_since_sidebar_ms = 447 < 2000` verified), `pre_injection_offset = 349` (bottom clamp `c0 = 349`, far below `99999`). Probe 1 sent `input` RPC `{"events":[{"t":0.0,"type":"wheel","phase":"moved","x":<cx>,"y":<cy>,"dx":0,"dy":240,"momentum":false,"precise":true},{"t":0.05,"type":"wheel","phase":"moved","x":<cx>,"y":<cy>,"dx":0,"dy":240,"momentum":false,"precise":true}],"awaitFrame":true}` at scroller rect center `(cx, cy)` — offset moved `349 → 0` (delta `-349.000`, verified `dy: 240` decreases offset away from bottom clamp on first probe — `verifiedDirection = {"kind":"wheel","sign":1}`; probes 2 and 3 not needed and not sent).
- **`c1_99999_inflight_direct_cancel` fields:**
  - `pre_injection_offset`: `349`, `injected_at_ms`: `447`, `user_settled_offset`: `0` (median of last 10 sample offsets `[0,0,0,0,0,0,0,0,0,0]` = `0`)
  - `user_moved_from_clamp`: `true` (`|0 - 349| = 349 > 5.0`)
  - `no_pullback_through_post_deadline`: `true` (all `27` samples with `t_ms >= injected_at_ms + 600 = 1047` through `t_ms = 4233` — well past original `2.0s` deadline — stay at `offset = 0`, `|0 - 0| = 0 <= 2.0`, never yanked back to clamp `349` or `99999`)
  - `sqlite_scrollTop`: `0` (offline post-exit read-only SQLite `scrollTop`), `sqlite_matches_user_offset`: `true` (`|0 - 0| <= 2.0`, `0 !== 99999`, `|0 - 349| = 349 > 5.0` — SQLite holds only the user's settled offset, not cancelled target or programmatic clamp)
  - `pass`: `true`
- **C-level fields:** `C.status`: `"pass"`, `C.quit_exit_codes`: `[0, 0]` (`[calQuitCode, obsQuitCode]` both normal `quit` exit `0`), `C.blocker`: `""`.
- **Honest storage-write context (expected user-offset persistence):** post-exit `value` SHA-256 differs from seed SHA-256 (`value_byte_identical = false` in internal diagnostic log — `value` changed **only** to persist the user's settled `scrollTop` `0` from seed `99999`, and `updated_at` changed from `1798660002000` to `1798659856507` due to that single user-offset write). After user offset settled, all subsequent non-user echoes produced zero further writes (`sqlite_scrollTop` stable `0` and `user_settled_offset` stable `0` through `4233ms`). Full `seed_value_sha256` / `post_value_sha256` prefixes recorded in `result.json` notes (`a77b68f5ca3e...` seed / `58c5fe6a8f94...` post — full hex of both not stored as top-level C keys per plan C schema; `sqlite_scrollTop` and `updated_at` exact values recorded above).
- **Full C1 offset sample series (36 samples):**

  | Phase | Samples (`t_ms:offset`) |
  |---|---|
  | Pre-injection at clamp `c0` (`0–447ms`) | `0:349, 105:349, 211:349, 329:349, 447:349` |
  | First post-wheel sample & immediate settle | `655:0, 769:0, 888:0, 1007:0` |
  | Through original 2.0s deadline (`1047–2200ms`) | `1127:0, 1246:0, 1364:0, 1483:0, 1603:0, 1724:0, 1843:0, 1962:0, 2082:0` |
  | Beyond deadline to end (`2200–4233ms`) | `2201:0, 2321:0, 2440:0, 2560:0, 2681:0, 2801:0, 2916:0, 3035:0, 3154:0, 3273:0, 3393:0, 3514:0, 3634:0, 3753:0, 3871:0, 3991:0, 4111:0, 4233:0` |

#### Scenario C2 — `c2_420_direct_cancel_observation` (informational observation — never gates `C.status`) — `status: "pass"`

- **Setup & action:** separate isolated sandbox, 45 root sessions in `growth`, same `420` `Growth` fixture as A (`entries`/`expanded`/`scrollTop: 420`), `scrollTop: 0` calibration boot first, observation boot normal args. Injected the verified-direction `Direct` wheel (`dy: 240` — `wheel dy=240 ok`) at earliest sidebar-ready frame (`t_since_sidebar_ms = 37 ms` after first sidebar sample).
- **Result fields (`c2_420_direct_cancel_observation`):**
  - `status`: `"pass"` (normal obs `quit_exit_code = 0`, calibration quit `0` — recorded in `notes`; no pull-back to `420` and `|sqlite_scrollTop - user_settled_offset| = 0 <= 2.0`)
  - `was_in_flight_at_injection`: **`false` (honest flag)** — `pre_injection_offset = 420` because `420` had already landed via instant first-frame restore before the first sidebar-ready sample (`37ms`); timing race reported truthfully, never dressed up as in-flight cancellation.
  - `pre_injection_offset`: `420`, `user_settled_offset`: `0` (median of last 10), `sqlite_scrollTop`: `0` (`|0 - 0| = 0 <= 2.0`)
  - `post+600ms` max `|offset - user_settled_offset|`: `0.000` pt (no pull-back to `420` through `> 2.5s` after injection — samples extend to `t_ms = 3102` = `3065ms` after injection).
- **Full C2 sample series (28 samples):** `0:420, 37:420, 156:0, 264:0, 379:0, 493:0, 613:0, 733:0, 852:0, 972:0, 1092:0, 1211:0, 1330:0, 1449:0, 1567:0, 1687:0, 1806:0, 1926:0, 2045:0, 2167:0, 2286:0, 2405:0, 2524:0, 2642:0, 2758:0, 2871:0, 2985:0, 3102:0`.

#### Scenario D — reduced-motion `420` observation (`--prefer reduce-motion`) — `status: "pass"` (not in A+B+C closure gate)

- **Method & flags:** `D.method` = `packages/desktop/target/debug/opencode-desktop --live --server <isolated-127.0.0.1> --directory <sandbox>/work/growth --inspect-socket <sandbox>/i-*.sock --prefer reduce-motion`; `D.reduced_motion_flag_used` = `"--prefer reduce-motion"`. Flag is documented in binary `--help` (`--prefer LIST accessibility preferences: comma-separated reduce-motion, ...`), accepted by binary (no launch rejection; clean run and normal `quit` exit `0` on observation and calibration).
- **Result fields:**
  - `status`: `"pass"`, `reached_420`: `true` (`final_offset = 420`, `|420 - 420| <= 0.5`), `instant_arrival_no_tween_observed`: `true`, `quit_exit_code`: `0`, `blocker`: `""`.
  - `instant_arrival_no_tween_observed` rule applied from recorded `samples`: `reached_420` true AND zero runs of `>= 2` consecutive samples strictly between pre-restore first-sample offset (`pre_offset = 420`) and `420` by `> 1` pt from both endpoints — observed `max consecutive intermediate run = 0` (all 36 samples at `420`).
  - **Honest runtime reduced-motion telemetry note (no overclaim):** `D.notes` records that in read-only `tree` responses `tree.reduced_motion` had counts `true/false/null = 0/35/0` (reported `false` in 35 non-null samples out of 36 pushed samples) and `tree.prefer.reduce_motion` had `true/false/null = 0/0/35` (no `prefer` override field emitted by `tree_json_core` — meaning `rt.system_reduced_motion()` was `false` at sampled frames after native live-window appearance initialization, which initializes system preferences from macOS). We therefore record `--prefer reduce-motion` CLI flag was passed and accepted and instant arrival was observed via the runner's unconditional `tx.scroll_to_instant_f64` path (`scroll.rs:369`), while **not** claiming `rt` system reduced-motion telemetry read `true` and **not** claiming human visual reduced-motion acceptance (human visual smoothness stays `pending (manual/human-attended)` for Phase 12). D never affects A/B/C or disposition closure.
- **Full D sample series (36 samples):** `0:420, 104:420, 210:420, 322:420, 434:420, 553:420, 670:420, 784:420, 905:420, 1025:420, 1146:420, 1265:420, 1384:420, 1503:420, 1623:420, 1744:420, 1863:420, 1983:420, 2103:420, 2222:420, 2341:420, 2456:420, 2575:420, 2694:420, 2814:420, 2933:420, 3052:420, 3171:420, 3290:420, 3410:420, 3529:420, 3652:420, 3775:420, 3894:420, 4017:420, 4139:420`.

#### Checker outputs and full `result.json` content

`p04_rh_result_check.cjs` ran from repo root in action step (immediately after `run_realhost.mjs` finished) and inside verbatim Task 2 `<automated>` gate — both printed identically with exit `0`:

```text
spawned-pids-all-exited: OK
A.status=pass reached_at_ms=0 B.status=pass C.status=pass c1.pass=true D.status=pass binary_sha256=3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059 abc_all_pass=true
p04-rh-result-check: OK
```

Full compact `result.json` was printed verbatim in Task 3 `<automated>` stdout between `=== BEGIN REAL-HOST RESULT JSON FOR SUMMARY ===` and `=== END REAL-HOST RESULT JSON FOR SUMMARY ===` (single compact line, `11,944` bytes, SHA-256 `31477b605bc23f8e0496223bf1ac0bcb08295444213f8b3639807cf592037009`), before the gate removed `result.json` on pass. Below is the **complete parsed content of that exact `result.json`** (identical parsed object — reformatting only expands indentation and puts each `{t_ms,offset}` sample on its own line; sample values and every field verbatim from the compact JSON):

```json
{
  "schema": "p7-realhost-v1",
  "attendance": "Real-host — synthetic-attendance",
  "binary_path": "packages/desktop/target/debug/opencode-desktop",
  "binary_sha256": "3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059",
  "binary_sha256_consistent_across_runs": true,
  "started_at_utc": "2026-12-30T19:43:44.961Z",
  "finished_at_utc": "2026-12-30T19:44:43.603Z",
  "calibration": {
    "anchor_method": "header-median",
    "A": {
      "header_count": 3,
      "y_cal_list": 199,
      "obs_first_viewport": [
        1280,
        860
      ],
      "obs_resize_performed": false,
      "shared_header_count_min": 3,
      "max_header_spread_pt": 0,
      "anchor_used_counts": {
        "header-median": 38
      },
      "list_crosscheck_ok_ratio": 1,
      "list_crosscheck_ok": true
    },
    "B": {
      "header_count": 30,
      "y_cal_list": 199,
      "obs_first_viewport": [
        1280,
        860
      ],
      "obs_resize_performed": false,
      "shared_header_count_min": 30,
      "max_header_spread_pt": 0,
      "anchor_used_counts": {
        "header-median": 35
      },
      "list_crosscheck_ok_ratio": 1,
      "list_crosscheck_ok": true
    },
    "C1": {
      "header_count": 30,
      "y_cal_list": 199,
      "obs_first_viewport": [
        1280,
        860
      ],
      "obs_resize_performed": false,
      "shared_header_count_min": 30,
      "max_header_spread_pt": 0,
      "anchor_used_counts": {
        "header-median": 36
      },
      "list_crosscheck_ok_ratio": 1,
      "list_crosscheck_ok": true
    },
    "D": {
      "header_count": 3,
      "y_cal_list": 199,
      "obs_first_viewport": [
        1280,
        860
      ],
      "obs_resize_performed": false,
      "shared_header_count_min": 3,
      "max_header_spread_pt": 0,
      "anchor_used_counts": {
        "header-median": 36
      },
      "list_crosscheck_ok_ratio": 1,
      "list_crosscheck_ok": true
    },
    "binary_sha256_consistent_across_runs": true,
    "leftover_server_pids_for_diagnostics_only": []
  },
  "A": {
    "status": "pass",
    "target": 420,
    "tolerance": 0.5,
    "reached_within_2s": true,
    "reached_at_ms": 0,
    "stable_after_reach_no_second_jump": true,
    "late_growth_observed": false,
    "samples": [
      {"t_ms":0,"offset":420},
      {"t_ms":127,"offset":420},
      {"t_ms":254,"offset":420},
      {"t_ms":390,"offset":420},
      {"t_ms":533,"offset":420},
      {"t_ms":675,"offset":420},
      {"t_ms":815,"offset":420},
      {"t_ms":957,"offset":420},
      {"t_ms":1097,"offset":420},
      {"t_ms":1237,"offset":420},
      {"t_ms":1377,"offset":420},
      {"t_ms":1516,"offset":420},
      {"t_ms":1656,"offset":420},
      {"t_ms":1796,"offset":420},
      {"t_ms":1933,"offset":420},
      {"t_ms":2072,"offset":420},
      {"t_ms":2211,"offset":420},
      {"t_ms":2351,"offset":420},
      {"t_ms":2486,"offset":420},
      {"t_ms":2622,"offset":420},
      {"t_ms":2762,"offset":420},
      {"t_ms":2902,"offset":420},
      {"t_ms":3037,"offset":420},
      {"t_ms":3177,"offset":420},
      {"t_ms":3317,"offset":420},
      {"t_ms":3457,"offset":420},
      {"t_ms":3596,"offset":420},
      {"t_ms":3736,"offset":420},
      {"t_ms":3875,"offset":420},
      {"t_ms":4014,"offset":420},
      {"t_ms":4154,"offset":420},
      {"t_ms":4294,"offset":420},
      {"t_ms":4435,"offset":420},
      {"t_ms":4575,"offset":420},
      {"t_ms":4715,"offset":420},
      {"t_ms":4854,"offset":420},
      {"t_ms":4994,"offset":420},
      {"t_ms":5135,"offset":420}
    ],
    "seed_value_sha256": "29d8f6d341b2b097dc31c456171d7ad4c2658db5bd81147647064b050dfd2f2b",
    "post_value_sha256": "29d8f6d341b2b097dc31c456171d7ad4c2658db5bd81147647064b050dfd2f2b",
    "value_byte_identical": true,
    "scrollTop_post": 420,
    "seed_updated_at": 1798660000000,
    "post_updated_at": 1798660000000,
    "updated_at_unchanged": true,
    "quit_exit_code": 0,
    "blocker": "",
    "notes": "A [Real-host — synthetic-attendance]: t_first_sidebar_ms=0, samples=38, last_t_since_sidebar_ms=5135; reached_at_ms=0 (ms after first sidebar sample); first sample offset=420, min_pre_reach_offset=null, late_growth_observed=false (honest flag: true iff pre-reach samples showed offset <419.5 before reaching 420±0.5 — first observation sample already at 420±0.5, pre-sample early mount frames not observed); 45 root sessions created via HTTP 200 in growth; seed/post value SHA-256 equal=true, key=workspace-registry.v1, nav_mode=registry, winState={\"shown\":true,\"occluded\":false,\"inputDenied\":false,\"backgroundLocked\":false,\"clockMode\":\"wall\"}; calibration={\"header_count\":3,\"y_cal_list\":199,\"obs_first_viewport\":[1280,860],\"obs_resize_performed\":false,\"shared_header_count_min\":3,\"max_header_spread_pt\":0,\"anchor_used_counts\":{\"header-median\":38},\"list_crosscheck_ok_ratio\":1,\"list_crosscheck_ok\":true}."
  },
  "B": {
    "status": "pass",
    "seed_value_sha256": "8053f0315aa4b171464f0a0da8edc536df9170a5157073a7d0b87bab1056cd8c",
    "post_value_sha256": "8053f0315aa4b171464f0a0da8edc536df9170a5157073a7d0b87bab1056cd8c",
    "value_byte_identical": true,
    "scrollTop_post": 99999,
    "seed_updated_at": 1798660001000,
    "post_updated_at": 1798660001000,
    "updated_at_unchanged": true,
    "post_deadline_no_jump": true,
    "max_clamped_offset_observed": 349,
    "samples": [
      {"t_ms":0,"offset":349},
      {"t_ms":121,"offset":349},
      {"t_ms":244,"offset":349},
      {"t_ms":369,"offset":349},
      {"t_ms":502,"offset":349},
      {"t_ms":638,"offset":349},
      {"t_ms":773,"offset":349},
      {"t_ms":909,"offset":349},
      {"t_ms":1046,"offset":349},
      {"t_ms":1181,"offset":349},
      {"t_ms":1317,"offset":349},
      {"t_ms":1452,"offset":349},
      {"t_ms":1587,"offset":349},
      {"t_ms":1721,"offset":349},
      {"t_ms":1856,"offset":349},
      {"t_ms":1992,"offset":349},
      {"t_ms":2129,"offset":349},
      {"t_ms":2264,"offset":349},
      {"t_ms":2398,"offset":349},
      {"t_ms":2533,"offset":349},
      {"t_ms":2665,"offset":349},
      {"t_ms":2800,"offset":349},
      {"t_ms":2934,"offset":349},
      {"t_ms":3070,"offset":349},
      {"t_ms":3204,"offset":349},
      {"t_ms":3338,"offset":349},
      {"t_ms":3472,"offset":349},
      {"t_ms":3607,"offset":349},
      {"t_ms":3743,"offset":349},
      {"t_ms":3878,"offset":349},
      {"t_ms":4014,"offset":349},
      {"t_ms":4149,"offset":349},
      {"t_ms":4284,"offset":349},
      {"t_ms":4420,"offset":349},
      {"t_ms":4555,"offset":349}
    ],
    "quit_exit_code": 0,
    "blocker": "",
    "notes": "B [Real-host — synthetic-attendance]: 30 all-collapsed neutral rows n-00..n-29, expanded={}; samples=35, t_first_sidebar_ms=0, last_t_since_sidebar_ms=4555; first offsets=[349,349,349,349,349], post-2.2s min/max spread=0.000 pt over 18 samples; max_clamped_offset_observed=349; seed/post value SHA-256 equal=true (seed=8053f0315aa4b171464f0a0da8edc536df9170a5157073a7d0b87bab1056cd8c, post=8053f0315aa4b171464f0a0da8edc536df9170a5157073a7d0b87bab1056cd8c), value_byte_identical=true, scrollTop_post=99999, updated_at seed/post=1798660001000/1798660001000, actual_key=workspace-registry.v1, nav_mode=registry; calibration={\"header_count\":30,\"y_cal_list\":199,\"obs_first_viewport\":[1280,860],\"obs_resize_performed\":false,\"shared_header_count_min\":30,\"max_header_spread_pt\":0,\"anchor_used_counts\":{\"header-median\":35},\"list_crosscheck_ok_ratio\":1,\"list_crosscheck_ok\":true}."
  },
  "C": {
    "status": "pass",
    "c1_99999_inflight_direct_cancel": {
      "pre_injection_offset": 349,
      "user_settled_offset": 0,
      "user_moved_from_clamp": true,
      "no_pullback_through_post_deadline": true,
      "injected_at_ms": 447,
      "sqlite_scrollTop": 0,
      "sqlite_matches_user_offset": true,
      "pass": true
    },
    "c2_420_direct_cancel_observation": {
      "status": "pass",
      "was_in_flight_at_injection": false,
      "pre_injection_offset": 420,
      "user_settled_offset": 0,
      "sqlite_scrollTop": 0,
      "notes": "C2 [Real-host — synthetic-attendance]: wheel dy=240 ok (C2 verified wheel direction dy=240); t_since_sidebar_at_inject_ms=37; pre_injection_offset=420, was_in_flight_at_injection=false, user_settled_offset=0, sqlite_scrollTop=0, post+600ms max |offset-user_settled|=0.000, normal obs quit_exit_code=0 (cal quit=0), samples=28; informational only, never gates C.status.",
      "samples": [
        {"t_ms":0,"offset":420},
        {"t_ms":37,"offset":420},
        {"t_ms":156,"offset":0},
        {"t_ms":264,"offset":0},
        {"t_ms":379,"offset":0},
        {"t_ms":493,"offset":0},
        {"t_ms":613,"offset":0},
        {"t_ms":733,"offset":0},
        {"t_ms":852,"offset":0},
        {"t_ms":972,"offset":0},
        {"t_ms":1092,"offset":0},
        {"t_ms":1211,"offset":0},
        {"t_ms":1330,"offset":0},
        {"t_ms":1449,"offset":0},
        {"t_ms":1567,"offset":0},
        {"t_ms":1687,"offset":0},
        {"t_ms":1806,"offset":0},
        {"t_ms":1926,"offset":0},
        {"t_ms":2045,"offset":0},
        {"t_ms":2167,"offset":0},
        {"t_ms":2286,"offset":0},
        {"t_ms":2405,"offset":0},
        {"t_ms":2524,"offset":0},
        {"t_ms":2642,"offset":0},
        {"t_ms":2758,"offset":0},
        {"t_ms":2871,"offset":0},
        {"t_ms":2985,"offset":0},
        {"t_ms":3102,"offset":0}
      ]
    },
    "samples": [
      {"t_ms":0,"offset":349},
      {"t_ms":105,"offset":349},
      {"t_ms":211,"offset":349},
      {"t_ms":329,"offset":349},
      {"t_ms":447,"offset":349},
      {"t_ms":655,"offset":0},
      {"t_ms":769,"offset":0},
      {"t_ms":888,"offset":0},
      {"t_ms":1007,"offset":0},
      {"t_ms":1127,"offset":0},
      {"t_ms":1246,"offset":0},
      {"t_ms":1364,"offset":0},
      {"t_ms":1483,"offset":0},
      {"t_ms":1603,"offset":0},
      {"t_ms":1724,"offset":0},
      {"t_ms":1843,"offset":0},
      {"t_ms":1962,"offset":0},
      {"t_ms":2082,"offset":0},
      {"t_ms":2201,"offset":0},
      {"t_ms":2321,"offset":0},
      {"t_ms":2440,"offset":0},
      {"t_ms":2560,"offset":0},
      {"t_ms":2681,"offset":0},
      {"t_ms":2801,"offset":0},
      {"t_ms":2916,"offset":0},
      {"t_ms":3035,"offset":0},
      {"t_ms":3154,"offset":0},
      {"t_ms":3273,"offset":0},
      {"t_ms":3393,"offset":0},
      {"t_ms":3514,"offset":0},
      {"t_ms":3634,"offset":0},
      {"t_ms":3753,"offset":0},
      {"t_ms":3871,"offset":0},
      {"t_ms":3991,"offset":0},
      {"t_ms":4111,"offset":0},
      {"t_ms":4233,"offset":0}
    ],
    "quit_exit_codes": [
      0,
      0
    ],
    "blocker": "",
    "notes": "C1 sub-checks drive C.status (C2 informational only). C1 [Real-host — synthetic-attendance]: probes=first injection at t_ms=447, t_since_sidebar_ms=447, pre_injection_offset=349; wheel dy=240 ok (probe1 dy=+240); after dy=+240 offset=0 (delta=-349.000); verifiedDirection={\"kind\":\"wheel\",\"sign\":1}; injected_at_ms=447, t_since_sidebar_at_inject_ms=447 (<2000 verified), pre_injection_offset=349, user_settled_offset=0 (median last 10=[0,0,0,0,0,0,0,0,0,0]), sqlite_scrollTop=0; samples=36, post-inject+600ms samples=27; seed/post SHA-256=a77b68f5ca3e.../58c5fe6a8f94... value_byte_identical=false (expected false because user offset persisted), updated_at seed/post=1798660002000/1798659856507 (expected changed by user persist), quit_exit_codes=[0,0]."
  },
  "D": {
    "status": "pass",
    "method": "packages/desktop/target/debug/opencode-desktop --live --server <isolated-127.0.0.1> --directory <sandbox>/work/growth --inspect-socket <sandbox>/i-*.sock --prefer reduce-motion",
    "reduced_motion_flag_used": "--prefer reduce-motion",
    "instant_arrival_no_tween_observed": true,
    "reached_420": true,
    "samples": [
      {"t_ms":0,"offset":420},
      {"t_ms":104,"offset":420},
      {"t_ms":210,"offset":420},
      {"t_ms":322,"offset":420},
      {"t_ms":434,"offset":420},
      {"t_ms":553,"offset":420},
      {"t_ms":670,"offset":420},
      {"t_ms":784,"offset":420},
      {"t_ms":905,"offset":420},
      {"t_ms":1025,"offset":420},
      {"t_ms":1146,"offset":420},
      {"t_ms":1265,"offset":420},
      {"t_ms":1384,"offset":420},
      {"t_ms":1503,"offset":420},
      {"t_ms":1623,"offset":420},
      {"t_ms":1744,"offset":420},
      {"t_ms":1863,"offset":420},
      {"t_ms":1983,"offset":420},
      {"t_ms":2103,"offset":420},
      {"t_ms":2222,"offset":420},
      {"t_ms":2341,"offset":420},
      {"t_ms":2456,"offset":420},
      {"t_ms":2575,"offset":420},
      {"t_ms":2694,"offset":420},
      {"t_ms":2814,"offset":420},
      {"t_ms":2933,"offset":420},
      {"t_ms":3052,"offset":420},
      {"t_ms":3171,"offset":420},
      {"t_ms":3290,"offset":420},
      {"t_ms":3410,"offset":420},
      {"t_ms":3529,"offset":420},
      {"t_ms":3652,"offset":420},
      {"t_ms":3775,"offset":420},
      {"t_ms":3894,"offset":420},
      {"t_ms":4017,"offset":420},
      {"t_ms":4139,"offset":420}
    ],
    "quit_exit_code": 0,
    "blocker": "",
    "notes": "D [Real-host — synthetic-attendance]: method=append \"--prefer\" \"reduce-motion\" to native --live args; tree.reduced_motion observed true/false/null counts=0/35/0, tree.prefer.reduce_motion true/false/null counts=0/0/35; instant_arrival_no_tween_observed rule: reached_420 (|final_offset - 420| <= 0.5 with final_offset=420) AND no run of >=2 consecutive samples strictly between first-sample pre-restore offset (pre_offset=420) and 420 by >1 pt from both endpoints — observed max consecutive intermediate run=0; samples=36, first 8 offsets=[420,420,420,420,420,420,420,420], final offsets=[420,420,420,420,420]; cal quit=0, obs normal quit_exit_code=0; agent synthetic observation only, human reduced-motion visual confirmation remains pending (manual/human-attended)."
  },
  "isolation": {
    "external_temp_root_only": true,
    "leftover_desktop_pids": [],
    "preexisting_desktop_pids": [],
    "preexisting_untouched": true
  },
  "spawned_desktop_pids": [
    73995,
    74005,
    74015,
    74062,
    74072,
    74082,
    74129,
    74139,
    74149,
    74196,
    74206,
    74216,
    74263,
    74273,
    74283
  ],
  "spawned_server_pids": [
    73985,
    74052,
    74119,
    74186,
    74253
  ],
  "abc_all_pass": true
}
```

### Human-attended items (kept literally pending — never upgraded)

All items below belong to human-attended visual/UIA acceptance owned by **Phase 12** (`ACC-02`/`ACC-03`/`ACC-04` and relevant `ACC-05` human sub-rows). Neither `[Build/check]`, `[Code audit]`, `[Model/Story — persists()==false]` (`persists() == false`), nor agent `[Real-host — synthetic-attendance]` (including `D`) upgrades any item below. `App::attended()` is never cited as human attendance (`App::attended()` source is only `!headless() || harness_writes()`). Relevant verification gates keep status `partial` / `human_needed` (Phase 12 owns final human gate status; historical `03-VERIFICATION.md` / `04-VERIFICATION.md` files were never edited by this plan):

- Light / dark / night-sky / high-contrast / raised / `forced`-theme visual matrix for scrollbar hover, selected row, focus ring and Rename/Remove dialog visual styling: `pending (manual/human-attended)` — Phase 12 (`ACC-03`).
- Arabic RTL vs LTR visual mirror, mixed-direction text layout and scroll-endpoint confirmation, including variant 7 readout/preview text visual readability: `pending (manual/human-attended)` — Phase 12 (`ACC-03`).
- Human visual confirmation of reduced-motion smoothness/instantness (separate from agent synthetic `--prefer reduce-motion` observation), plus `136`/`200`/`248`/`640`pt sidebar widths and narrow `740`/`1000`pt window visual non-occlusion checks: `pending (manual/human-attended)` — Phase 12 (`ACC-03` / `ACC-05` human sub-rows).
- Keyboard-only (`Tab`/arrow/Escape/Enter/shortcut) human traversal: Rename preselection, trim-empty Save disabled announcement, Remove default Cancel announcement, Escape/outside-click focus-ring return, stale-scope switch and mode-off no-stale-focus-restore verification: `pending (manual/human-attended)` — Phase 12 (`ACC-03`, `ACC-04` and relevant `ACC-02` human sub-rows).
- Windows UIA / screen-reader human traversal for Rename/Remove focus, live labels/roles, focus return and stale-scope/mode-off focus non-restoration, plus human-attended HIST/official-parity sub-rows assigned to `ACC-05` human acceptance: `pending (manual/human-attended)` — Phase 12 (`ACC-04`, `ACC-05`).
- Overall human-attended gates: stay `partial` / `human_needed` until a dated, binary-SHA- and preset-flags-recorded human-attended session observes them in Phase 12 (`ACC-02..05`).

## Disposition Closure Summary

- **Branch taken:** `fixed-realhost` (Branch TRUE — `rh_closure_pass === true`).
- **`rh_closure_pass` programmatic inputs** (computed in Task 3 Step 1 before editing and re-verified inside `p04_disp_check.cjs` and Task 3 `<automated>`):
  - `result.A.status`: `"pass"`
  - `result.B.status`: `"pass"`
  - `result.C.status`: `"pass"` (`c1_99999_inflight_direct_cancel.pass`: `true`)
  - `result.binary_sha256`: `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059`
  - Current on-disk `packages/desktop/target/debug/opencode-desktop` SHA-256 (`cur_sha`): `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` — `result.binary_sha256 === cur_sha` boolean: **`true`**
  - `result.abc_all_pass === true` boolean: **`true`**
  - Conjunction `rh_closure_pass`: **`true`**.

### Updated rows and counts (before → after)

| File | Row / YAML item | Before disposition | After disposition | Source / preservation note |
|---|---|---|---|---|
| `03-REVIEW-DISPOSITION.md` | `IN-02` | `open` | `fixed` | New Source cites `scroll.rs:21` (`ScrollPhase`), `scroll.rs:41` (`ScrollState`), `scroll.rs:100` (`scroll_step`), `state.rs:46` (`RefCell<ScrollState>`), `p04-code-audit: OK`, clippy `-D warnings` 0 diagnostics, Story variant 7 trace and final binary SHA `3bf471...` real-host A/B/C pass per `DBT-01` (623 chars, zero `\|`, no personal home path strings). |
| `03-REVIEW-DISPOSITION.md` | `IN-03` | `open` | `fixed` (never `skipped`) | New Source cites `DC-14` Option A `scroll.rs:100,282`, `lib.rs:329,347` (`after_stream` `scroll::drain`), Story traces `restore 420 on late growth` / `99999 cap byte-identical`, final binary SHA `3bf471...` and UTC date `2026-12-30` with concrete A (`420±0.5`, `scrollTop` `420` byte-identical), B (`99999` byte-identical, `updated_at` unchanged, no post-2s jump), C1 (`Direct` user scroll to `user_settled_offset` `0` in SQLite, no pull-back) values, synthetic-attendance note, human `pending (manual/human-attended)` and Phase 12 `ACC-06` (648 chars, zero `\|`, no personal home path strings). |
| `03-REVIEW-DISPOSITION.md` | `IN-01` | `open` | `open` (untouched) | Row byte-identical to pre-edit backup (`Docs-only info outside fix scope`) — Phase 12 owns `03-IN-01` erratum. |
| `04-REVIEW-DISPOSITION.md` | `IN-04` (YAML `findings` item at `:38-41` and table row at `:66`) | `open` (YAML + table) | `fixed` (YAML + table in place — position between `IN-02` and `IN-03` unchanged) | New Source cites `scroll.rs:21,41,100`, `state.rs:46` (`pub(crate) scroll: RefCell<ScrollState>`) replacing six `Cell` fields across all eight touchpoints, `p04-code-audit: OK` + clippy `-D warnings`, Story variant 7 pure trace and final-binary real-host A/B/C pass on SHA `3bf471...` per `DBT-01` rule (629 chars, zero `\|`, no personal home path strings). |

| File | Frontmatter counts (before → after) | Unchanged frontmatter / metadata |
|---|---|---|
| `03-REVIEW-DISPOSITION.md` | `open: 3 → 1`, `fixed: 4 → 6`, `skipped: 0 → 0`, `deferred: 0 → 0` (sum `7`) | `findings` block `critical: 0`, `warning: 4`, `info: 3`, `  total: 7` byte-untouched; `phase`, `review`, `status` untouched; `updated: 2026-12-27 → 2026-12-31` (plan-permitted current date). |
| `04-REVIEW-DISPOSITION.md` | `open: 2 → 1`, `fixed: 7 → 8`, `skipped: 1 → 1`, `deferred: 0 → 0`, `total: 10 → 10` | `recorded: 2026-12-28T16:43:29.329Z` byte-preserved; `titles`, `phase`, `review` and all 9 non-`IN-04` YAML items and 9 non-`IN-04` table rows (including `WR-01` `skipped`, `IN-01` `open`, and all Phase 6 uncommitted Source cells) byte-identical to pre-edit backup. |

### Verbatim checker outputs (manual run and inside verbatim Task 3 `<automated>` gate — identical)

PITFALLS §1.3 verbatim checker (Part A of `p04_disp_check.cjs`, character-for-character equal to `PITFALLS.md:1516-1572` — verified programmatically `PART_A_VERBATIM_MATCH: True`) and Phase 7 strict cross-check Part B:

```text
OK .planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md: rows=7, open=1
OK .planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md: rows=10, open=1
p04-disposition-closure: OK branch=fixed-realhost sha256=3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059
```

`planning-meta.sha256` check (`shasum -a 256 -c "$B/planning-meta.sha256"` from repo root inside Task 3 `<automated>` — proving Task 3 did not touch any planning-meta file):

```text
.planning/ROADMAP.md: OK
.planning/STATE.md: OK
.planning/REQUIREMENTS.md: OK
.planning/PROJECT.md: OK
```

(Note on timing: `planning-meta.sha256` and `p04_disp_check.cjs` recompute Node SHA-256 of those 4 files and both verified them byte-unchanged **through Task 3 completion and Task 3 `<automated>` pass**. Only AFTER Task 3 `<automated>` passed, SUMMARY was written and initial self-check passed do `<state_updates_override>` non-git verbs update `ROADMAP.md`/`STATE.md`/`REQUIREMENTS.md` tracking state — never inside Task 3. `PROJECT.md` is never touched.)

Task 3 `<automated>` overall result: `TASK3_AUTOMATED_EXIT=0` (`set -e` subshell ran `p04_disp_check.cjs` exit 0 → `shasum -c` exit 0 → empty `git diff --cached --name-only` check → printed `=== BEGIN/END REAL-HOST RESULT JSON FOR SUMMARY ===` with full compact `result.json` → `rm -rf` of `p7-disp-backup`, `p7-verify`, `p7-baseline`, `p7-story-final` and `rm -f` of `p7-realhost-result.json` → `test ! -e` assertions on each passed). Also verified manually after pass: all five paths `ABSENT OK`, no `p7-rh-*` sandboxes remain, `git diff --cached --name-only` empty, HEAD `0fc62d358648b25ae782c53d92b6c606017acd64` unchanged.

### Untouched historical / protected artifacts confirmation

- `git diff --name-only` on the exact 12 historical paths returned `""` (empty): `03-01-SUMMARY.md`, `03-VERIFICATION.md`, `03-REVIEW.md`, `04-01-SUMMARY.md`, `04-02-SUMMARY.md`, `04-VERIFICATION.md` (including `covered_files` — untouched), `04-REVIEW.md`, `v1.0-MILESTONE-AUDIT.md`, `v1.0-ROADMAP.md`, `v1.0-REQUIREMENTS.md`, `requirement-v2.md`, `requirement.md`.
- `git diff --name-only -- .planning/milestones/` contains ONLY `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md` and `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md` (`04` was already dirty from uncommitted Phase 6 edits before `07-04`; subset check passed); `git status --porcelain -- .planning/milestones/` has **zero `??` lines**.
- `03` `IN-01` row (`open`, `Docs-only info outside fix scope`) and `04` `IN-01` row (`open`) untouched and still `open`; `03` `WR-01..WR-04` stay `fixed`; `04` `WR-01` stays `skipped`, `WR-02..WR-06` stay `fixed`, `IN-02`/`IN-03` stay `fixed`. `03-IN-03` was never marked `skipped` and is `fixed` only because genuine final-binary A/B/C all passed on matching SHA.

### Prominent post-Plan-04 binary-SHA invalidation caveat

**Phase 7 `fixed` dispositions (`03-IN-02`, `03-IN-03`, `04-IN-04`) were closed on final binary SHA-256 `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` at the end of Plan `07-04` (real-host run UTC `2026-12-30T19:43:44.961Z`–`19:44:43.603Z`).** Pre-`07-04` `07-REVIEW.md` already ran clean (`status: clean`, `0` findings) and orchestrator handoff states no post-`07-04` code-review `--fix` is planned. **Conditional rule if that changes:** if end-of-phase `code-review --fix --auto` or ANY later step modifies ANY `.rs` source file after Plan 04, the desktop binary SHA changes and these `fixed` closures are valid only if the binary is rebuilt (`cargo build -p opencode-desktop --offline`) and real-host A–C is re-run and passes on the rebuilt binary with matching new SHA-256. Otherwise, executor/reviewer **MUST** revert `03-IN-03`/`03-IN-02`/`04-IN-04` rows back to `open` with matching frontmatter counts (`03` `open: 3, fixed: 4`; `04` `open: 2, fixed: 7` in both YAML and table, `IN-03` never `skipped`) via non-git scoped `Edit` with truthful Source notes and re-run the PITFALLS §1.3 and disposition checkers before continuing. Phase 12 `ACC-06` still performs final single-owner reconciliation.

## Threat Model Mitigations (T-07-30..T-07-35)

| Threat ID | Category / Severity | Status | How mitigated and verified in Plan 07-04 |
|---|---|---|---|
| T-07-30 | Tampering — premature or contradictory `03-IN-03`/`03-IN-02`/`04-IN-04` closure | Mitigated | `rh_closure_pass` computed programmatically from `result.json` (`A`/`B`/`C` `status` all `"pass"` AND `binary_sha256` == on-disk binary SHA AND `abc_all_pass === true` — all `true`); Branch TRUE taken only on real A/B/C pass. `p04_disp_check.cjs` enforces exact branch-to-disposition and frontmatter count equations both ways, bans `03-IN-03` `skipped` (only `open`/`fixed` allowed branch mapping; `skipped` impossible because `map03.get("IN-03")` must be `fixed` on pass or `open` on fail), keeps `03-IN-01`/`04-IN-01` `open` and proves all non-target lines byte-identical against `cp -p` backups. |
| T-07-31 | Tampering — harness touching user SQLite, pre-existing processes or historical evidence | Mitigated | Seeds written only via offline Python stdlib `sqlite3` while desktop fully exited to `<sandbox>/rune-dirs/data/rune-opencode/opencode.sqlite` under isolated `RUNE_DIRS_ROOT` inside approved external temp (`DELETE FROM boot` and `PRAGMA application_id = 0` only on that isolated DB); read-only `mode=ro` used for post-exit reads. Server `HOME`/XDG/ports/random tokens isolated; SIGTERM sent only to verified own `-pgid` after `pgid === child.pid` check. Desktop closed only via inspect `quit {"confirm": true}` exit `0` (zero desktop signals/kills); `preexisting_desktop_pids: []`, user `OpenCode` PID `7732` never signaled and alive. Historical files `git diff` empty; zero git restore/checkout/reset run. |
| T-07-32 | Repudiation — pre-fix vs post-fix binary SHA mismatch | Mitigated | Zero `.rs` edits in Plan 04 (`RS files modified after plan start: []` by mtime audit); Task 1 built final binary once after all source was final; Tasks 2–3 never edited `.rs` or ran `cargo`. Binary SHA asserted equal to Part 1 `BIN_SHA` before first launch, after each observation launch/exit, after calibration quit and at end (`binary_sha256_consistent_across_runs: true`), checked in Task 2 `p04_rh_result_check.cjs` against on-disk binary and again in Task 3 `p04_disp_check.cjs` before printing `fixed` branch OK. Invalidation caveat documented prominently above and in `## Next Phase Readiness`. |
| T-07-33 | Tampering — untracked `scroll.rs`/`v11.rs` escaping `git ls-files` guardrails | Mitigated | Verbatim PITFALLS §1.1 Node block plus explicit Part B checks required BOTH `features/workspace-registry/src/scroll.rs` and `apps/desktop/src/stories/shell/workspace_registry/v11.rs` in `newRs` (`newRs.length > 0`) and in untracked `git ls-files --others` and absent from tracked `git ls-files`; enforced 8 explicit line caps (`434/467/531/552/726/573/693/421` all within limits and `<= 800`), zero test attrs/paths, zero `use crate::*`, `forbid(unsafe_code)` in `lib.rs`, folder families clean (Part A passed), zero `allow(dead_code)` and `git diff --cached --name-only` empty. |
| T-07-34 | Information Disclosure — tokens, home paths or leftover scripts/DBs in repo/logs | Mitigated | Random 24-byte hex token per scenario generated in memory, added to redaction set, stripped proxy env and set `OPENCODE_DISABLE_MODELS_FETCH=1` on server; Basic auth used only transiently in harness memory. All scripts/sockets/SQLite DBs/sandboxes under `/private/var/folders/.../T/opencode` external temp — zero helper artifacts inside repo (`git status` verified only expected pre-existing/plan files). `result.json` asserted to contain no personal home path substrings and zero token substrings; sandboxes deleted after SQL reads; Task 2 and Task 3 gates removed `p7-story-final`, `p7-baseline`, `p7-verify`, `p7-disp-backup` and `p7-realhost-result.json`; `p7-04-logs` removed before final self-check. |
| T-07-35 | Tampering — evidence-class cross-upgrading or `App::attended()` treated as human attendance | Mitigated | Separate SUMMARY sections `[Build/check]`, `[Code audit]`, `[Model/Story — persists()==false]`, `[Real-host — synthetic-attendance]` with explicit non-upgrade statements; `p04_rh_result_check.cjs` enforces exact `status === "pass" ⇔ all required sub-check booleans true` equations (rejects false `pass`) and `blocker` non-empty iff `blocked`. Every real-host row labeled synthetic-attendance, `App::attended()` explicitly noted as `!headless() || harness_writes()` and never cited as human attendance; D `tree.reduced_motion=false` reported honestly; all theme/RTL/reduced-motion visual/keyboard-UIA items listed literally `pending (manual/human-attended)` for Phase 12 (`ACC-02..05`) with gates `partial`/`human_needed` and Phase 12 cited as `ACC-06` single-owner reconciliation owner. |

## Decisions Made

- Computed `rh_closure_pass` programmatically (`A`/`B`/`C` `status` all `"pass"` AND `result.binary_sha256` equal to current on-disk binary SHA-256 AND `abc_all_pass === true`) and took **Branch TRUE (`fixed-realhost`)**, closing `03-IN-02`, `03-IN-03` and `04-IN-04` as `fixed` with matching frontmatter/YAML/table counts while keeping `03-IN-01` and `04-IN-01` `open`.
- Used the exact same final binary SHA-256 `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` for Task 1 build, Task 2 Story and real-host observations, and Task 3 disposition cross-check, with **zero `.rs` source edits** during Plan 04 (verified by `.rs` mtime audit, 17/17 protected SHA-256 manifest and unchanged binary SHA across all runs).
- Applied the plan-updated item 6 (`UI-SPEC:450`) structure-tree fallback in `p04_story_check.cjs`: compared non-`playground/playground-side` element arrays byte-for-byte (SHA-256 equal for all 7 variants) and asserted the Rune sidebar delta contains `playground-variant-7` and `playground-trigger-v`, while printing whole-file byte sizes and SHA-256s without claiming raw whole-file `cmp` equality.
- Recorded real-host honesty flags and telemetry truthfully: Scenario A `late_growth_observed = false` (`420` already landed on first observed sidebar frame at `reached_at_ms = 0`, stable and byte-identical), C2 `was_in_flight_at_injection = false` (`pre_injection_offset = 420`), Scenario D `--prefer reduce-motion` flag passed and `scroll_to_instant_f64` instant arrival observed while `tree.reduced_motion` read `false`; never cited `App::attended()` as human attendance and kept all human items `pending (manual/human-attended)`.
- Deferred `DBT-01` completion bookkeeping until after SUMMARY initial self-check and non-git tracking steps: read-only `requirements.ready-ids` already returned `{"ready":["DBT-01"],"blocked":[],"total":1}` and `rh_closure_pass` is `true`, so official `requirements.mark-complete DBT-01` is run at close-out (never hand-editing `REQUIREMENTS.md` or calling any git verb) and `requirements-completed` updated to match on disk.

## Deviations from Plan

### Mandated protocol overrides and external-temp harness script corrections (zero `.rs` / source deviations)

**1. [Protocol override — no git commits and non-git state tracking]** (All tasks and close-out)
- **Found during:** Plan `07-04` execution (`<objective>` CRITICAL NO-GIT OVERRIDE, `<sequential_execution>` and `<state_updates_override>`).
- **Issue:** Default GSD `<task_commit_protocol>` / `execute-plan.md` prescribe per-task `git add`/`git commit`, `commits` measured from `rev-list`, `plan_head_before`/`plan_head_after`, `gsd_run query commit` for metadata, and `state.*` updates during normal flow.
- **Fix:** Followed orchestrator overrides and root/global `AGENTS.md`: zero git mutations and zero commits; `commits: 0` at top level and `actuals.commits: 0`, no `plan_head_before`/`plan_head_after`; per-task `—` (not committed by instruction); all three tasks and their `<automated>` gates run first before any `state.*`/`roadmap.*`/`requirements` verb (so Task 3 `planning-meta.sha256` check passed cleanly); SUMMARY written after Task 3 pass, self-checks run, `## Self-Check: PASSED` appended, and only then official non-git `gsd_run query` tracking verbs run from repo root after a fresh `<project_root_pin>` pass (recorded in `## Tracking Close-Out Log`). Also ran pre-Task 1 untracked guard from external temp scripts (per plan Step 1 explicit Write-to-`p7-verify` instruction).
- **Files modified:** Repository deliverables strictly limited to the 2 declared disposition files (`files_modified`) + `07-04-SUMMARY.md`; tracking writes limited to `ROADMAP.md`/`STATE.md`/`REQUIREMENTS.md` (via official verbs after self-check) — `PROJECT.md` untouched.
- **Verification:** `git diff --cached --name-only` empty at every check; HEAD `0fc62d358648b25ae782c53d92b6c606017acd64` unchanged; all 3 `<automated>` gates exited `0` verbatim.
- **Committed in:** `—` (not committed by instruction).

**2. [External-temp verification script corrections only — no `.rs` edits or binary rebuild]** (Task 2 action steps)
- **Found during:** Task 2 Part 1 Story runner loop and Part 2 `run_realhost.mjs` action runs.
- **Issue:** Three bugs in our own external-temp helper scripts (outside repo, never `.rs` files):
  (a) first `after-v0..v6` export shell loop used `${names[$k]}` with `$k=0` under zsh 1-based arrays → `--variant ""` exited `2` after the 5 named exports had already succeeded;
  (b) `p04_story_check.cjs` print loop line had `for (const i = 0; ...; i++)` (`TypeError: Assignment to constant variable`) before reaching check 6;
  (c) `run_realhost.mjs` first full A–D pass (`19:41:18Z`) read `s.offset` instead of `s.off.offset` on the `{tMs, m, off}` object returned by `pushSample` when recording C1/C2 `pre_injection_offset` (causing `undefined` omitted keys in `c1`/`c2` and NaN comparisons in C1 probe check — C1/C2 measured offsets themselves were genuine real-host wheel offsets `349 → 0` and `420 → 0`, and `p04_rh_result_check.cjs` correctly rejected the malformed `result.json` with missing keys, exit 1).
- **Fix:** Re-ran `after-v0..v6` exports with a newline-delimited `while IFS= read -r` loop (all 7 exit `0`), fixed `const i` → `let i` in external `p04_story_check.cjs`, and fixed `s.offset` → `s.off.offset` (plus clearer D `reduced_motion`/`prefer` notes telemetry breakdown) in external `run_realhost.mjs`, then **re-ran the entire real-host A–D suite from scratch on the exact same unchanged final binary SHA `3bf471...`** (zero `.rs` files edited, zero `cargo` commands run, binary SHA unchanged across both real-host runs).
- **Files modified:** Only external-temp files under `T` (all cleaned on pass); **zero repository `.rs` files or plan `files_modified` scope expansion** (repository edits still only the two disposition Markdown files).
- **Verification:** `RS files modified after plan start: []`, binary SHA unchanged (`3bf471...`); `p04_story_check.cjs` printed `p04-story-all-checks: OK`; second `run_realhost.mjs` run exited `0` with `A/B/C/D` all `pass` and `abc_all_pass: true`; `p04_rh_result_check.cjs` printed `spawned-pids-all-exited: OK` and `p04-rh-result-check: OK`; all three verbatim `<automated>` subshells exited `0`.
- **Committed in:** `—` (not committed by instruction).

---

**Total deviations:** 0 code bug auto-fixes in repository source (Rules 1–4 on `.rs` code: none — all Task 1 build/clippy/guardrails/web/wasm/code-audit and Task 2 Story/real-host gates passed on final source without any `.rs` edit). Only the mandated no-git/non-git tracking override (override 1) and external-temp helper script corrections (deviation 2, outside repo and leaving binary SHA unchanged) applied.
**Impact on plan:** None on source behavior, binary SHA identity or evidence validity — every final gate ran on the same single final binary SHA-256 `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` and passed verbatim.

## Issues Encountered

- **Scenario A `late_growth_observed` was `false` and C2 `was_in_flight_at_injection` was `false` (truthful timing outcome, not a failure or fabricated growth):**
  - In real-host A, the 45 root sessions created via HTTP before boot were loaded by desktop session hydration before the Registry sidebar's first presented frame, so content height already accommodated `420` on initial `Rendered` and `scroll.rs` issued `scroll_to_instant_f64` to `420` on the first frame. Our first observation `tree` sample (taken immediately after `hello` + `window.foreground` at `t_ms = 0`) already measured `offset = 420`, and all 38 samples through `t_since_sidebar_ms = 5135ms` stayed at exact `420` with zero pull-back or second jump, normal `quit` exit `0`, and post-exit SQLite `value` byte-identical to seed (`scrollTop` `420`, `updated_at` unchanged). `reached_at_ms = 0` satisfies the plan formula `>= 0 && <= 2000`; `late_growth_observed` is explicitly an honesty flag only (plan `:229` "honesty flag only, not part of `A_pass`") and was recorded `false` with explanation — the plan explicitly anticipates recording initial height sufficiency vs late growth honestly.
  - Same frame-1 instant landing explains C2 (`pre_injection_offset = 420` at injection `37ms` after first sidebar sample → `was_in_flight_at_injection = false`). C2 still demonstrated that a `Direct` user wheel after restore to `420` moves viewport to user offset `0`, is never pulled back to `420` through `> 3.0s`, and persists `scrollTop` `0` in SQLite (`sqlite_scrollTop = 0`, `quit` exit `0`), reported under informational C2 (`status: "pass"` per its formula; `C2` never gates `C.status`).
  - Genuine **mid-`Restoring` cancellation** was deterministically proven by **C1** on unlandable `scrollTop: 99999` (which keeps machine in `Restoring` for the full `2.0s` window and beyond retries): injected `Direct` wheel at `t_since_sidebar_ms = 447ms` (`< 2000ms`) while clamped at `c0 = 349`, moving offset to user-settled `0`, cancelling restore so viewport never returned to `349` or `99999` through `4233ms` (past original deadline), and persisting only user offset (`sqlite_scrollTop = 0`) in SQLite after normal exit (`quit_exit_codes = [0, 0]`).
- **Scenario D `--prefer reduce-motion` runtime `tree` telemetry:** `--prefer reduce-motion` was accepted by binary (`--help` lists `--prefer LIST ... reduce-motion`), launched cleanly and exited `0`; `scroll.rs:369` unconditionally executes `tx.scroll_to_instant_f64` for restore `ScrollTo`, and D observed direct `420` samples with `0` intermediate tween samples (`reached_420 = true`, `instant_arrival_no_tween_observed = true` per plan formula, `quit_exit_code = 0` → `D.status = "pass"`). However read-only `tree` JSON reported `tree.reduced_motion` `false` (`0/35/0` true/false/null counts) and omitted `tree.prefer` (`tree.prefer.reduce_motion` null in `35/35` samples — `rt.system_reduced_motion()` was `false` after native window appearance init). This is recorded explicitly in `D.notes` and above so D is never read as proof of `rt` system reduced-motion flag activation or human reduced-motion visual acceptance (human visual check stays `pending (manual/human-attended)`). D does not gate A/B/C.
- **Pre-existing unrelated compiler/linker warnings in desktop/wasm builds:** `opencode-desktop (lib)` pre-existing warnings (`15` native check, `53` under wasm cfg on unrelated `surfaces/`/`sidebar`/`terminal`/`shell` files), unrelated `session-view`/`plugin-runtime`/`timeline-extras` warnings and macOS `ld: __eh_frame section too large` note appeared, while feature clippy `-D warnings` had `0` diagnostics and **zero** warnings referenced `scroll.rs`, `v11.rs` or Phase 7 symbols. Left untouched per SCOPE BOUNDARY (pre-existing issues out of scope, never logged to `deferred-items.md` as blockers and never edited outside scope).

## User Setup Required

None - no external service configuration required.

## Known Stubs

None — Plan 04 creates zero runtime code stubs and edits only verification disposition records and this SUMMARY from real executed observations. Zero placeholder/`TODO`/`FIXME` strings, zero unwired data sources, zero `#[test]`/`assert!` additions. Human-attended acceptance items listed above are intentionally deferred Phase 12 acceptance gates (`pending (manual/human-attended)`), not code stubs.

## Next Phase Readiness

- **Phase 7 source & binary state for downstream phases and `gsd-verifier`:**
  - All Phase 7 source deliverables are complete and verified on final binary `packages/desktop/target/debug/opencode-desktop` (SHA-256 `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059`); zero `.rs` edits were made by Plan 04, protected files remain `17/17 OK`, and both untracked new `.rs` files (`scroll.rs` 434 lines, `v11.rs` 421 lines) remain untracked with `git diff --cached --name-only` empty per project no-git rule.
  - Phase 7 plan progress records `summary_count: 4` of `plan_count: 4` SUMMARYs in ROADMAP (`roadmap.update-plan-progress` updated `true`; official verb kept phase `status: "In Progress"` / `complete: false` pending phase verification and `phase.complete` — never hand-edited). **Phase checkbox `[x]` and `phase.complete` are NOT run by this plan** — orchestrator runs `gsd-verifier` first and `phase.complete` only after verifier passes (STATE status was set by official `state.advance-plan` to `ready_for_verification` with `current_plan: 4` of `total_plans: 4`). `DBT-01` was marked complete via official `requirements.mark-complete` at close-out (`marked_complete: ["DBT-01"]`, both `checkbox` and `traceability` write surfaces `applied: true`) because real-host A/B/C passed on final binary (`rh_closure_pass` true) and `ready-ids` returned `DBT-01` ready (`{"ready":["DBT-01"],"blocked":[],"total":1}`). Human-attended Phase 12 gates remain `partial`/`human_needed`.
- **What downstream phases consume from Phase 7:**
  - **Phase 8 (availability / REG-10 / `04-WR-05`):** existing `after_stream` single-owner slot at `DERIVE_TIMELINE` (`features/workspace-registry/src/lib.rs:329-349`, scheduled at `apps/desktop/src/workspace/registry.rs:567-571` with `.after_all(&["tick.stream", "jobs.poll"])`) — Phase 8 inserts `availability::poll` **before** `flush_loads` (`lib.rs:344`) per future-phase contract without touching `poll`/`prepare` separation or adding `INGEST_*` reverse edges. `DialogState` exhaustive helpers (`state.rs:107-159`) and `pub(crate)` candidate seams `apply_change` (`actions.rs:178`), `add_folder_in` (`actions.rs:260`), `is_current` (`actions.rs:286`) are ready for Phase 8 reuse without variant pattern duplication.
  - **Phase 9 (waterline) & Phase 10 (add auto-open):** `pub` crate-root re-exported `ScrollState` and `scroll_step` (`lib.rs:27`, `scroll.rs:41,100`) available for `max`-growth consumers; `DialogState` exhaustive helpers (`scope`, `generation`, `return_focus`, `overlay_id`, `is_open`, `rename_edit`, `rename_edit_mut`) ready for Phase 10 non-steal checks; `pub(crate)` `apply_change`/`add_folder_in`/`is_current` seams available. Note Phase 10 must use its own `DC-22`/`DC-23` driver seam and keep `MaintainExpanded` for Phase 11 only.
  - **Phase 11 (orphan `expanded` maintenance & helper cleanup):** owns `DialogState::MaintainExpanded { scope, generation, return_focus }` addition to `enum DialogState` (`state.rs:87`) — compiler exhaustive matching forces adding `MaintainExpanded` arms to all 7 `impl DialogState` helpers (`state.rs:107-159`) **without touching the five helper-only close consumers** (whose bodies pattern-match zero variants — extend helpers/tests via code audit and clippy `-D warnings`, never weakening exhaustive arms with `_`). Phase 11 also owns `MaintainExpanded` `.above(REMOVE_OVERLAY_ID)` overlay, `DC-20` Definition A, `DC-21` footer UI, `DC-10` dedicated `Phase::Ready`-gated maintenance API (never generic `apply_change` with `sync_scroll` for maintenance execution), and `04-IN-01` remaining helper cleanup (`with_scroll_top`, `entry_for_key`, `version` getter/field and `project::is_visible_row` duplicate) only after zero-caller `rg` verification — all left untouched (`open`) by Phase 7.
  - **Phase 12 (evaluations, human acceptance & single-owner bookkeeping):** owns `03-IN-01` dated erratum and final closure (left `open` in `03-REVIEW-DISPOSITION.md` with Source byte-identical `Docs-only info outside fix scope` — archived `03-01-SUMMARY.md` prose never rewritten and `git diff` empty; `04-IN-01` disposition closure after Phase 11; final single-owner `ACC-06` reconciliation of `03`/`04` disposition files, `04-UAT.md`, superseded A-1 row (`superseded — removed by quick task 261229-w80`), active archived-path links and final `03-IN-03`/`04-IN-04` audit without touching `04-VERIFICATION.md` `covered_files`). Phase 12 also owns `EVL-01`/`EVL-02`/`EVL-03` (`BootedDirty` with `DC-27` discipline and temporary diagnostic hook cleanup/rebuild if used, Web Phase 4 on fresh wasm bundle with mtime+SHA, `HostPlatform` `DC-15` Option B document boundary + `platform_mismatch_entries` protection) and all `ACC-02..05` human-attended items that remain `pending (manual/human-attended)`.
- **Post-plan source-change caveat (repeated for verifier/Phase 12 visibility):** if end-of-phase code review `--fix` or any later step modifies any `.rs` file after Plan `07-04`, binary SHA changes from `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` and `03-IN-03`/`03-IN-02`/`04-IN-04` `fixed` closure is valid only after rebuilding and re-running real-host A–C to `pass` on the rebuilt binary (then updating cited SHA); otherwise reset those rows to `open` with matching frontmatter counts and truthful notes via non-git `Edit` (and re-evaluate `DBT-01` if required by gate owner) before continuing to claim `fixed`.

## Tracking Close-Out Log

All tracking updates below were executed from repository root **after** SUMMARY had `status: complete` and `## Self-Check: PASSED` on disk and initial `uat.classify-coverage` had exited `0` (`mode="coverage"`, `total=5`, `missing_block=false`, `errors=[]`), after a fresh `<project_root_pin>` guard pass (`ROOT PIN OK BEFORE STATE WRITES`), using `node gsd-tools.cjs query ...` (`gsd_run query ...`) with `GSD_WS=""` (and `GSD_WORKSTREAM=""`) and argument-array `subprocess` invocation (no shell expansion). Every executed verb exited `0`. **Never** ran `gsd_run query commit` or any git mutation. The two-pass order respected `<sequential_execution>`: zero `state.*`/`roadmap.*`/`requirements` mutation verbs ran before or during Task 3 `<automated>` (Task 3 `planning-meta.sha256` 4/4 `OK` proved it), all ran after Task 3 pass and initial self-check.

1. `.planning/ROADMAP.md` via `gsd_run query roadmap.update-plan-progress "07"` →
   `{"updated": true, "phase": "07", "plan_count": 4, "summary_count": 4, "status": "In Progress", "complete": false, "verification_stale_check_indeterminate": false}`
   (`reason` field absent, programmatically verified `!= missing_phase_details` and `updated === true` before any `state.*` call; official verb recorded `4/4` plan summaries and kept phase `status` `In Progress` until phase verification/`phase.complete`).
2. `.planning/STATE.md` via:
   - `state.advance-plan` → `{"advanced": false, "reason": "last_plan", "current_plan": 4, "total_plans": 4, "status": "ready_for_verification", "updated": ["Status", "Current Position", "progress.completed_plans", "progress.percent"], "milestone_conflict": null}` (last-plan edge case: stays on plan `4` of `4`, sets `Status` to `ready_for_verification`).
   - `state.update-progress` → `{"updated": true, "percent": 29, "completed": 8, "total": 8, "bar": "[███░░░░░░░] 29%"}` (8 of 8 milestone plans with SUMMARYs; percentage recalculated by official verb).
   - `state.record-metric --phase "07" --plan "04" --duration "23 min" --tasks "3" --files "2"` → `{"recorded": true, "phase": "07", "plan": "04", "duration": "23 min", "updated": ["Performance Metrics"]}` (`--files "2"` = the two disposition files in `files_modified`).
   - Five `state.add-decision --phase "07" --summary <decision>` calls (one per frontmatter `key-decisions` item, `--phase "07"` explicit on all five) → all five returned `"added": true` with `"updated": ["Decisions"]` (verbatim decision strings recorded as `- [Phase 07]: ...`).
   - `state.record-session --stopped-at "Completed 07-04-PLAN.md" --resume-file "None"` → `{"recorded": true, "updated": ["Last session", "Stopped At"], "replacedRecord": {"Stopped At": "Completed 07-03-PLAN.md"}}`.
3. `.planning/REQUIREMENTS.md` — updated ONLY via official verbs (never hand-edited):
   - `rh_closure_pass` computed programmatically at close-out = `True` (`A.status == "pass"`, `B.status == "pass"`, `C.status == "pass"`, `result.binary_sha256` == current on-disk binary SHA `3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059`, `abc_all_pass` true).
   - Read-only `gsd_run query requirements.ready-ids "<absolute path to 07-04-PLAN.md>" DBT-01` → `{"ready": ["DBT-01"], "blocked": [], "total": 1}`.
   - Both `rh_closure_pass === true` and `DBT-01` in `ready` → ran `gsd_run query requirements.mark-complete DBT-01` → `{"updated": true, "marked_complete": ["DBT-01"], "already_complete": [], "not_found": [], "status_refused": [], "table_unmatched": [], "total": 1, "write_set": [{"requirement": "DBT-01", "surface": "checkbox", "applied": true}, {"requirement": "DBT-01", "surface": "traceability", "applied": true}], "write_set_complete": true}` (`write_set_complete: true` — checkbox and traceability both applied).
   - SUMMARY frontmatter updated to `requirements-completed: [DBT-01]` to match `mark-complete` and on-disk `REQUIREMENTS.md`, followed by a fresh `uat.classify-coverage` run (exit `0`) verified before final return.
4. `.planning/PROJECT.md` — **untouched by all tracking verbs**: `shasum`/SHA-256 before and after all verbs identical `6aef191e81bc8350875a510c33b948c6e9426eb2f1bbfbb504d151ca6140a952` (and identical to Task 3 `planning-meta.sha256` entry — `PROJECT.md` never changed from pre-Task-3 state).
5. Post-update hygiene verified at close-out: `git diff --cached --name-only` still empty, `HEAD` still `0fc62d358648b25ae782c53d92b6c606017acd64`, zero leftover harness processes and zero remaining `07-04` external-temp scratch files (`p7_04_tracking_closeout.json` transport temp also removed).

## Self-Check: PASSED

- [x] `<project_root_pin>` guard ran and passed before first Edit/Write (`ROOT PIN OK` printed with matching pinned root, project path omitted here for personal-path-free SUMMARY), before Task 1 external-temp scripts (`ROOT PIN OK BEFORE TASK 1 WRITE`), before Task 3 disposition `Edit`s (`ROOT PIN OK BEFORE TASK 3`), and before SUMMARY `Write` (`ROOT PIN OK BEFORE SUMMARY WRITE`), and again before state-tracking writes (`ROOT PIN OK BEFORE STATE WRITES`).
- [x] Planned deliverables exist on disk and are non-empty (`[ -s ]` printed `FOUND non-empty` for all three): `07-04-SUMMARY.md`, `03-REVIEW-DISPOSITION.md` (modified via scoped `Edit` only), `04-REVIEW-DISPOSITION.md` (modified via scoped `Edit` only). Repository edits by this plan are strictly limited to those 2 disposition files plus this SUMMARY (and non-git tracking files via official verbs after this section). Zero `.rs` files modified by this plan (`RS files modified after plan start: []` mtime audit; binary SHA unchanged).
- [x] Initial `gsd_run query uat.classify-coverage --summary <07-04-SUMMARY.md>` exited `0` with valid JSON: `mode: "coverage"`, `total: 5`, `missing_block: false`, `errors: []` (no `malformed_block`), `auto_passed` length `3` (`D1`, `D2`, `D5`), `present` length `2` (`D3`, `D4` with `human_judgment: true` and non-empty `rationale`). Frontmatter regex assertions passed: `status: complete`, top-level `commits: 0` and `actuals.commits: 0`, zero `plan_head_before`/`plan_head_after` keys. After non-git close-out `requirements.mark-complete DBT-01` succeeded (`marked_complete: ["DBT-01"]`, `write_set_complete: true`), frontmatter is `requirements-completed: [DBT-01]` and `uat.classify-coverage` was re-run exiting `0` with identical `total=5`, `missing_block: false`, `errors: []`.
- [x] All three tasks' `<automated>` gates executed verbatim (extracted programmatically from `07-04-PLAN.md` `<automated>` elements with zero transcription changes) and exited `0`: `TASK1_AUTOMATED_EXIT=0` (`15s`, clean source build/check/clippy/guardrails 14/14/web-clock/exact-flags wasm32/untracked/code-audit/protected SHA/line caps/forbidden diffs — run once, zero source fixes needed), `TASK2_AUTOMATED_EXIT=0` (`p04-story-all-checks: OK`, `p04-rh-result-check: OK`, `p7-story-final` deleted on pass), `TASK3_AUTOMATED_EXIT=0` (`p04_disp_check.cjs` OK + PITFALLS §1.3 `OK` lines, `planning-meta` 4/4 `OK`, full compact `result.json` printed to stdout then removed on pass with all `test ! -e` assertions passing).
- [x] Evidence classes kept strictly separated in `### [Build/check]`, `### [Code audit]`, `### [Model/Story — persists()==false]`, `### [Real-host — synthetic-attendance]`: build/audit gates never claimed as runtime proof; Story explicitly labeled `persists() == false` in-memory fixture (not SQLite/localStorage, not `Booted`/`BootedDirty`, not prompt focus, not human attendance); real-host labeled `synthetic-attendance` with full A (`pass`, `late_growth_observed=false` honest), B (`pass`, `99999` byte-identical SHA `8053f031...`, `updated_at` unchanged), C (`pass`, C1 `c1.pass=true` mid-`Restoring` Direct wheel `349 → 0` persisted in SQLite with no pull-back, C2 `pass` with `was_in_flight_at_injection=false` honest), D (`pass` synthetic observation with `tree.reduced_motion=false` reported honestly). Embedded full `result.json` block verified by `json.loads` equality against the exact compact `result.json` before cleanup (`11,944` bytes, compact SHA-256 `31477b605bc23f8e0496223bf1ac0bcb08295444213f8b3639807cf592037009`), and re-verified after cleanup against live on-disk binary SHA (`3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059`) with all 20 spawned PIDs `ESRCH`.
- [x] Disposition integrity confirmed both inside Task 3 `<automated>` and again post-cleanup via PITFALLS §1.3 verbatim block piped through `node -` from repo root (exit `0`, no files written, zero stray `packages/desktop/-` file): `OK ...03-REVIEW-DISPOSITION.md: rows=7, open=1` and `OK ...04-REVIEW-DISPOSITION.md: rows=10, open=1`. `p04-disposition-closure: OK branch=fixed-realhost sha256=3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059` printed by `p04_disp_check.cjs`. All 12 historical files `git diff` empty (`04-VERIFICATION.md` `covered_files` untouched), `03-IN-01`/`04-IN-01` `open` untouched, `04` `recorded` and non-target rows byte-identical to pre-edit `cp -p` backups.
- [x] Process and external-temp hygiene verified after Task 3 pass and scratch-dir removal: all 20 spawned PIDs (15 desktop + 5 server) throw `ESRCH` on `kill(pid, 0)`, `leftover_desktop_pids` empty, pre-existing `OpenCode` user process PID `7732` alive and untouched, zero `opencode-desktop` processes running (`ps` check), zero `p7-rh-*` sandboxes; `p7-disp-backup`, `p7-verify`, `p7-baseline`, `p7-story-final`, `p7-realhost-result.json` and our scratch `p7-04-logs` all confirmed absent (`ABSENT OK` for all six). Prior sibling backups `p7-02-backup` and `p7-03-backup` (owned by Plans `07-02`/`07-03`) left untouched. SUMMARY contains zero personal home path substrings and no auth tokens.
- [x] Zero git mutations and zero commits: HEAD remained `0fc62d358648b25ae782c53d92b6c606017acd64`; `git diff --cached --name-only` is empty at start, after every task gate and at self-check; no `git add`/`git commit`/`git reset`/`git checkout`/`git restore`/`git stash`/`git switch`/`git clean`/`git push`/worktree or `gsd_run query commit` command was run. Human-attended items remain literally `pending (manual/human-attended)` for Phase 12 with gates `partial`/`human_needed`, and Phase 12 owns `ACC-06` single-owner reconciliation and `03-IN-01` erratum.
- [x] Non-git `<state_updates_override>` tracking updates ran from repo root only after this `status: complete` SUMMARY had `## Self-Check: PASSED` on disk and initial `uat.classify-coverage` passed, after a fresh `<project_root_pin>` pass (`ROOT PIN OK BEFORE STATE WRITES`), with `GSD_WS=""`: `roadmap.update-plan-progress` (`updated: true`, `summary_count: 4` of `plan_count: 4`, `reason` absent), `state.advance-plan` (`last_plan`, `status: ready_for_verification`), `state.update-progress`, `state.record-metric` (`duration: "23 min"`, `tasks: 3`, `files: 2`), 5 `state.add-decision` (`added: true` all), `state.record-session` (`Completed 07-04-PLAN.md`), and `requirements.ready-ids` (`ready: ["DBT-01"]`) + `requirements.mark-complete DBT-01` (`updated: true`, `write_set_complete: true`) — all verbatim responses recorded in `## Tracking Close-Out Log`. `PROJECT.md` SHA-256 unchanged (`6aef191e...`), zero `gsd_run query commit` and zero git mutations.
