---
phase: 08-reg-10-row-open
plan: "07"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, final-verification, gate-g, acceptance, AVL-01, AVL-02, AVL-03, AVL-04, AVL-05, AVL-06, AVL-07, AVL-08, AVL-09, AVL-10, AVL-11, AVL-12, AVL-13, AVL-14]
requires:
  - phase: 08-reg-10-row-open (Plan 08-06, Wave 6)
    provides: "Story variant 8 (Availability), v11.rs 400-line compaction, p06 Story/audit evidence and Wave 6 final binary SHA-256 24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe"
  - phase: 08-reg-10-row-open (Plans 08-01..08-05, Waves 1-5)
    provides: "Pure availability machine, adapter R-LOC probe transport, 08-03 Gate G PASS on Wave 2 binary 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501, state/sessions/lib/focus/view/actions row_open consumers, unavailable header UI, DC-16 quick-new, and exact 2 rune en/zh locale keys"
provides:
  - "Final Phase 8 clean build binary SHA-256 24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe bound across final-build-info.json, result-final.json, post8b-result.json and the on-disk opencode-desktop.exe"
  - "Final Windows static gates and audits: feature cargo check/clippy --no-deps -D warnings zero diagnostics, desktop check/build, guardrails 14/14 passed, web.ps1 -Check exit 0 clock-clean, p07 final scope/audit plus retained p05/p06 audits, protected manifest 21/21, manual untracked OK"
  - "Final-binary Gate G re-run PASS (result-final.json): gate_g_pass true, G1..G9 all true, non-vacuous 45 probes / 5 rounds / max inflight 4 / fixed L, zero server/client mutation, 08-03 result.json and build-info.json preserved byte-identical"
  - "Bounded synthetic real-host 8B observations (post8b-result.json): post8b_checks_pass true, 27 observed checks true, honest not_observed codes keyboard_menu_not_observed / rename_not_observed / drag_not_observed, privacy verified"
  - "External Phase 8 temp artifacts (T/p8-story-base, T/p8-gate, T/p8-verify, any p8-gate-run-*) cleaned after evidence capture; unrelated temp dirs preserved"
  - "Centralized AVL-01..AVL-14 completion via official requirements.ready-ids + requirements.mark-complete after all gates and final-binary evidence passed"
affects:
  - "Phase 9 waterline/Show more consumes rendered_sessions_for on the final Phase 8 state/binary"
  - "Phase 12 acceptance/evaluation human-attended visual/theme/RTL/narrow/reduced-motion/keyboard/UIA rows remain pending (manual/human-attended)"
final_binary_sha256: "24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe"
gate_g_final_binary_sha256: "24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe"
final_gate_result: pass
post8b_checks_pass: true
actuals:
  tokens: 14174
  basis: touched
  tasks: 3
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - "No-git sequential close-out: zero repository source/locale/Story/planning edits in Task 1-3, zero git staging/commits/mutations, files_modified [], commits 0, HEAD cf72f7af77832c575d4f1827f26dc918909bfe75"
    - "Final-binary evidence chain: final-build-info.json -> result-final.json -> post8b-result.json -> on-disk opencode-desktop.exe all bound to one Node-crypto SHA-256"
    - "Final Gate G harness derived from retained 08-03 scripts changing only output path, final-build-info binding and p07_final_scope scope invocation; 08-03 result.json/build-info.json preserved byte-identical"
    - "Synthetic real-host observation harness with isolated scratch server/client DB, ephemeral loopback proxy, inspect RPC input/tree, clean inspect quit, verified-PID server stop, sanitized result and honest not_observed fixed codes"
    - "External-temp phase artifacts cleaned only after final evidence cross-check and protected manifest verification; unrelated temp directories untouched"
key-files:
  created: []
  modified: []
key-decisions:
  - "Final Phase 8 binary SHA-256 24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe (cargo build --offline of unchanged Phase 8 tree) bound across final-build-info.json, result-final.json, post8b-result.json and on-disk exe"
  - "Final-binary Gate G re-run on 24a35746... passed all G1..G9 with p07_final_scope source scope proof and 08-03 result.json/build-info.json preserved byte-identical"
  - "Post-8B synthetic observations passed 27 observed checks with not_observed codes keyboard_menu_not_observed, rename_not_observed, drag_not_observed; no human-attended upgrade"
  - "p07_final_scope.cjs (508-file snapshot) and p07_final_audit.cjs are the authoritative final scope/audit proofs; only the 14 allowed production files differ and 08-07 itself modified zero repository source files"
  - "Post8b Scenario C's recreated k0 directory was removed again before Scenario D boot so Scenario D's required pre-stop k0/k3 Folder unavailable state held for AVL-06 inconclusive prior-preservation checks"
  - "All 14 AVL-01..AVL-14 requirements marked complete only via official requirements.ready-ids + requirements.mark-complete after all Task gates and final-binary evidence; human-attended Phase 12 ACC-02..05 rows remain pending (manual/human-attended)"
patterns-established:
  - "Final verification reuses retained harnesses by derivation rather than editing them; 08-03 evidence files are never overwritten"
  - "Synthetic real-host observations are recorded with explicit observed booleans plus fixed not_observed codes rather than upgrading undrivable interactions"
  - "Phase temp artifacts are deleted only after final cross-check, protected manifest check and evidence capture; unrelated temp directories are left intact"
requirements-completed: [AVL-01, AVL-02, AVL-03, AVL-04, AVL-05, AVL-06, AVL-07, AVL-08, AVL-09, AVL-10, AVL-11, AVL-12, AVL-13, AVL-14]
coverage:
  - id: D1
    description: "Full Windows [Build/check] gates on the final Phase 8 tree: feature cargo check and clippy -D warnings zero diagnostics, desktop cargo check/build, guardrails 14/14, web.ps1 -Check clock marker, p07 final scope/audit, retained p05/p06 audits, protected manifest 21/21, manual untracked OK, final binary SHA binding, forbidden/staged diffs empty, HEAD unchanged"
    requirement: null
    verification:
      - kind: other
        ref: "Task 1/2/3 verbatim PowerShell 7 automated subshells exited 0: feature cargo check and clippy Finished (0 diagnostics), desktop cargo check/build Finished (pre-existing unrelated warnings only), guardrails: ok (14/14 passed in 2.2s), web clock: 2091 files in 60 crates no std::time::Instant or SystemTime::now, protected-sha256: OK (21/21), p07-final-scope: OK files=508, p07-final-audit: OK, p05-actions-audit/p05-view-audit/p06-story-audit/p06-story-v8/p05-untracked-extra OK, manual-untracked-check: OK, final binary SHA 24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe bound, staged diff empty, HEAD cf72f7af77832c575d4f1827f26dc918909bfe75"
        status: pass
    human_judgment: false
  - id: D2
    description: "[Code audit] p07_final_scope.cjs 508-file snapshot verify, p07_final_audit.cjs structural audit, retained p05_actions_audit/p05_view_audit/p06_story_audit/p05_untracked_extra, protected manifest 21/21, 03/04 disposition SHAs, i18n exact keys and untouched existing keys, Story order/budget"
    requirement: null
    verification:
      - kind: other
        ref: "p07_final_scope.cjs --record/--verify printed p07-final-scope: OK files=508 and protected-sha256: OK (21/21); p07_final_audit.cjs printed p07-final-audit: OK with 12 touched .rs caps all within budget (availability 519/520, probe 452/520, host 153/185, state 506/540, sessions 491/560, lib 546/585, actions 734/760, view 605/760, focus 488/760, adapter registry 591/760, main Story 696/720, v11 400/520) and 17 feature src files with only availability.rs added; p06_unallowed_sha --verify OK files=506; p06_story_audit OK main 696 v11 400 use 7 mod 1 keys 21 variant_count 9; 03/04 disposition SHAs exact; locale diff exactly rune/en.json + rune/zh.json"
        status: pass
    human_judgment: false
  - id: D3
    description: "[Model/Story — persists()==false] variant 8 deterministic trace matrix, preview tree checks, p1..p4/ppr scripts, Lifecycle s, Empty p/v, and variants 0..7 non-side identity on final binary"
    requirement: null
    verification:
      - kind: other
        ref: "node p06_story_v8.cjs printed p06-story-v8: OK binary_sha256=24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe and story_w6_cleanup: OK; variant8 trace SHA ef650f3869a6b6d07651712ce432a3780390a2f4367b1b742997dee8f1ade4f0 equal across runs and scripts p1..p4/ppr; variants 0..7 non-side identical to p8-story-base (295ff818, dbecbb8c, 45da2b6a, c92776c5, c6ad7861, f7534069, 84d373b7, 70155085), v7-v 7e073672 identical, side_key_count=37 with variant7/trigger v/variant8/trigger p"
        status: pass
    human_judgment: true
    rationale: "Headless Rune Story runs on the in-memory fixture host (persists() == false) with model-only probe transport disabled; they prove deterministic pure availability_step trace, fixture tree/script observations and non-regression of variants 0..7, not real-host SQLite storage, live probe transport, or human visual/UIA/theme/RTL/reduced-motion acceptance. Human-attended Phase 12 items remain pending (manual/human-attended)."
  - id: D4
    description: "[Real-host — synthetic-attendance] Final-binary Gate G re-run (result-final.json) plus bounded synthetic real-host 8B observations (post8b-result.json) on final binary SHA-256 24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe"
    requirement: null
    verification:
      - kind: other
        ref: "node run_final_gate_g.mjs --out result-final.json and verify_final_gate_g.cjs printed p07-final-gate-check: OK: gate_g_pass true, G1..G9 all true, binary_sha256 24a35746..., server_version opencode v2.7.0, server_binary_sha256 c5b30f63..., probe_fs_list_requests_total=45, rounds_verified_count=5, max_inflight_fs_list=4, r1_max_inflight_fs_list=4, project_count=7, worktree_count=2; node run_post8b_observe.mjs wrote post8b-result.json with schema p8-post8b-observation-v1, attendance Real-host — synthetic-attendance, binary_sha256 24a35746..., observed_count=27, failed_observed_checks=[], post8b_checks_pass=true, result_privacy_verified=true, not_observed [keyboard_menu_not_observed, rename_not_observed, drag_not_observed]"
        status: pass
    human_judgment: true
    rationale: "Gate G and post8b runs are agent-driven native --live windows with synthetic inspect RPC input/tree sampling in isolated scratch processes/DBs; they prove real-host transport/observation behavior under synthetic attendance only and never constitute human-attended visual, UIA, theme, RTL, reduced-motion or stress acceptance."
duration: 30 min
completed: 2026-12-31
status: complete
---

# Phase 08 Plan 07: Final clean build, static gates, final-binary Gate G and acceptance close-out Summary

**Built/bound the final Phase 8 desktop binary (`24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe`), passed all Windows static/build/code-audit/Story gates, re-ran Gate G on the final binary with 08-03 evidence preserved (`G1..G9` all true), captured 27 honest synthetic real-host 8B observations with explicit `not_observed` codes, cleaned all Phase 8 external-temp artifacts, and closed AVL-01..AVL-14 via official requirement verbs without any repository source edits or git mutations.**

## Performance

- **Duration:** ~30 min
- **Started / Completed:** 2026-12-31 (UTC; non-git tracking close-out same session)
- **Tasks:** 3/3
- **Files modified:** zero repository source/locale/Story files (`files_modified: []`); only this `08-07-SUMMARY.md` plus official non-git planning bookkeeping. Temporary Node/PowerShell harnesses lived under `T` (`C:/Users/theso/AppData/Local/Temp/opencode`) and were removed after evidence capture. Zero commits.
- **Actuals (tokens):** `14174` = chars/4 over this `08-07-SUMMARY.md` (zero repository source files touched; external-temp harnesses were removed after evidence capture), `basis: touched`.

## Accomplishments

- D1 `[Build/check]`: Final Phase 8 binary built/bound at SHA-256 `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe`; all three verbatim PowerShell 7 automated gates executed and exited 0: feature `cargo check`/`clippy --no-deps --offline -- -D warnings` 0 diagnostics, desktop `cargo check`/`build --offline` (pre-existing unrelated warnings only), `pwsh -NoProfile -File scripts/guardrails.ps1` `14/14 passed`, `pwsh -NoProfile -File scripts/web.ps1 -Check` exit 0 with `web clock: 2091 files in 60 crates, no std::time::Instant or SystemTime::now`, `protected-sha256: OK (21/21)`, `manual_untracked.ps1` `manual-untracked-check: OK`, final-build-info binary SHA binding, staged diff empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- D2 `[Code audit]`: `p07_final_scope.cjs --record/--verify` snapshotted 508 files and proved `p07-final-scope: OK files=508` (only the 14 allowed production files differ, forbidden paths empty, locale diff exactly `rune/en.json` + `rune/zh.json`, protected 21/21, 03/04 disposition SHAs exact); `p07_final_audit.cjs` printed `p07-final-audit: OK` (single `doc.expanded(` in `state.rs::row_open`, header guard order, zero write/probe-trigger tokens, exact i18n keys, module shape, line budgets); retained `p05_actions_audit`, `p05_view_audit`, `p05_untracked_extra`, `p06_story_audit`, `p06_unallowed_sha --verify`, `check_protected_sha` all OK.
- D3 `[Model/Story — persists()==false]`: `p06_story_v8.cjs` on the final binary printed `p06-story-v8: OK binary_sha256=24a35746...` and `story_w6_cleanup: OK` (variant 8 trace SHA `ef650f38...` deterministic across two runs and scripts p1..p4/ppr; variants 0..7 and v7-v non-side SHA equal to `p8-story-base`; side chrome 37 keys with variant 7/trigger v/variant 8/trigger p).
- D4 `[Real-host — synthetic-attendance]`: final-binary Gate G re-run produced `result-final.json` with `gate_g_pass: true`, G1..G9 all true and `verify_final_gate_g.cjs` printing `p07-final-gate-check: OK`; `run_post8b_observe.mjs` wrote sanitized `post8b-result.json` with `post8b_checks_pass: true`, 27 observed checks true, `failed_observed_checks: []`, honest `not_observed` codes, privacy verified, all spawned PIDs gone and sandboxes deleted. 08-03 `result.json`/`build-info.json` remained byte-identical; all Phase 8 temp artifacts were cleaned after evidence capture.

## Files Created/Modified

- **Repository source files created or modified by Plan 08-07:** NONE (`files_modified: []`, `key-files.created: []`, `key-files.modified: []`). Zero `.rs`, locale JSON, Story, Cargo manifest, allow/exception or historical disposition files edited; `git diff --cached --name-only` empty; HEAD unchanged.
- **Prior-wave Phase 8 production files covered by the final audit (unchanged by 08-07):**
  - `packages/desktop/features/workspace-registry/src/availability.rs` (519 raw lines / 520)
  - `packages/desktop/features/workspace-registry/src/lib.rs` (546 / 585)
  - `packages/desktop/features/workspace-registry/src/host.rs` (153 / 185)
  - `packages/desktop/features/workspace-registry/src/state.rs` (506 / 540)
  - `packages/desktop/features/workspace-registry/src/sessions.rs` (491 / 560)
  - `packages/desktop/features/workspace-registry/src/actions.rs` (734 / 760, target 746)
  - `packages/desktop/features/workspace-registry/src/view.rs` (605 / 760, target 665)
  - `packages/desktop/features/workspace-registry/src/focus.rs` (488 / 760, target 495)
  - `packages/desktop/apps/desktop/src/workspace/registry.rs` (591 / 760, target 645)
  - `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` (452 / 520)
  - `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (696 / 720, target 700)
  - `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (400 / 520, target 430, goal <=400)
  - `packages/desktop/crates/opencode-i18n/locales/rune/en.json` (+2 keys; 922 raw lines) and `rune/zh.json` (+2 keys; 647 raw lines)
- **Plan summary:** `.planning/phases/08-reg-10-row-open/08-07-SUMMARY.md` (this file; uncommitted, created via Write).
- **External-temp only (not repository files; created during execution and deleted after evidence capture):** under `T/p8-verify/`: `p07_final_scope.cjs`, `p07_final_audit.cjs`, `run_post8b_observe.mjs`, `post8b-result.json`; under `T/p8-gate/`: `p07-final-repo-sha.json`, `final-build-info.json`, `final-build-sha.txt`, `run_final_gate_g.mjs`, `verify_final_gate_g.cjs`, `result-final.json`; plus pre-existing `T/p8-story-base/`, `T/p8-gate/`, `T/p8-verify/` retained from earlier waves, all removed at Task 3 after final cross-check. Unrelated temp directories under `T` were preserved.
- **Tracking files updated after `status: complete` and initial `uat.classify-coverage` via official non-git `gsd-tools.cjs query` verbs only (never `gsd_run query commit`):** `.planning/ROADMAP.md` (`roadmap.update-plan-progress "08"`), `.planning/STATE.md` (`state.advance-plan`, `state.update-progress`, `state.record-metric`, `state.add-decision`, `state.record-session`), `.planning/REQUIREMENTS.md` via official `requirements.ready-ids` + `requirements.mark-complete` only. `.planning/PROJECT.md` unchanged; never ran `phase.complete`, never hand-edited REQUIREMENTS/ROADMAP/STATE, never ticked ROADMAP phase `[x]`.

## Task Commits

No commits were created because root `AGENTS.md` and the orchestrator override forbid `git add`/`git commit` and every git mutation; zero repository source edits occurred in Tasks 1-3 and this SUMMARY is left uncommitted, `git diff --cached --name-only` was empty after every task/gate and HEAD stayed `cf72f7af77832c575d4f1827f26dc918909bfe75`.

1. **Task 1: Final clean build, full static gates, code audit, scope manifest and final-build reconciliation** — `—` (not committed by instruction)
2. **Task 2: Re-run Gate G on the final binary and capture bounded synthetic real-host 8B observations** — `—` (not committed by instruction)
3. **Task 3: Final evidence cross-check and external-temp cleanup before SUMMARY close-out** — `—` (not committed by instruction)

## Decisions Made

- Final binary SHA-256 `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe` is bound across `final-build-info.json`, `result-final.json`, `post8b-result.json` and the on-disk `packages/desktop/target/debug/opencode-desktop.exe` via Node crypto; the `cargo build --offline` of the unchanged Phase 8 tree produced the same binary as Wave 6 (no source edits after 08-06).
- Final-binary Gate G re-run used derived `run_final_gate_g.mjs`/`verify_final_gate_g.cjs` changing only output path (`result-final.json`), `final-build-info.json` binding and `p07_final_scope.cjs --verify` scope check; all G1..G9 equations and 08-03 `result.json`/`build-info.json` were preserved byte-identical (`result.json` SHA `7c8db931...`, `build-info.json` SHA `2282ab78...`).
- Post-8B synthetic observations recorded 27 observed checks all true and honest `not_observed` codes `keyboard_menu_not_observed`, `rename_not_observed`, `drag_not_observed`; no human-attended upgrade and no claim for keyboard menu/drag/rename write.
- `p07_final_scope.cjs` (508-file snapshot + scope rules) and `p07_final_audit.cjs` are the authoritative final scope/audit proofs; only the 14 allowed production files differ under `packages/desktop`, forbidden paths diff empty, locale diff exactly rune en/zh, protected manifest 21/21.
- Post8b Scenario C recreated k0's `missing-row` directory for recovery auto-open, then removed it again before Scenario D boot so Scenario D's required pre-stop state (k0/k3 `Folder unavailable`) and AVL-06 prior-preservation checks could be observed honestly on the final binary.
- All 14 `AVL-01..AVL-14` requirements were marked complete only via official `requirements.ready-ids` + `requirements.mark-complete` after all Task gates and final-binary evidence passed; human-attended Phase 12 `ACC-02..05` rows remain literally `pending (manual/human-attended)`.

## Deviations from Plan

1. **[Rule 1 - Audit scope reconciliation] `p07_final_audit.cjs` forbidden-token scan scope.** The initial audit scanned the entire `apps/desktop/src/workspace` recursive tree and found pre-existing `allow(dead_code)` in nine unrelated workspace files (`lifecycle/*`, `system/open_in.rs`, `system/sounds.rs`, `search/split.rs`, `servers/connect_screen/camera.rs`, `windows/peer/wake.rs`). Scoped the forbidden-token scan to feature `src` + touched adapter files (`workspace/registry.rs`, `workspace/registry/probe.rs`) + Story files (matching p05/p06 audit precedent); zero violations remain in any Phase 8 touched file. The 14-file scope manifest still covers the whole adapter workspace recursively.
2. **[Rule 1 - Harness setup] Post8b Scenario C/D fixture state.** Scenario C recreates k0's `missing-row` directory to observe recovery; after the Scenario C offline zero-write check, the harness removes that directory again before booting Scenario D so the plan's Scenario D pre-stop expectation (k0/k3 show `Folder unavailable`) holds. This is external-temp fixture setup only, with no repository source edits.
3. **[Rule 1 - Rune key name] Space key in post8b Scenario A.** Rune's key table treats space as the single-character key, so the harness sends `name: ' '` for Space (Enter as `name: 'Enter'`); both were sent after focusing the k0 header via inspect `focus_key` and observed no expansion/write.
4. **Tooling path:** On this Windows host `gsd_run` is `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs`; external scripts/artifacts live under `C:/Users/theso/AppData/Local/Temp/opencode/`.

## Issues Encountered

- `cargo check -p opencode-desktop --offline` and `cargo build -p opencode-desktop --offline` emit only pre-existing unrelated warnings (`opencode-desktop` lib 16 warnings, `session-view` 1, `opencode-plugin-runtime` 1, `opencode-feature-timeline-extras` 2; wasm check pre-existing warnings); feature `cargo check` and `clippy --no-deps -- -D warnings` have zero diagnostics. No warnings touch Phase 8 files/symbols.
- Final binary SHA equals the Wave 6 final SHA because 08-07 made zero repository source edits; `cargo build --offline` was up-to-date and the SHA was still re-bound and verified via Node crypto after every gate.
- Task 1, Task 2 and Task 3 verbatim `<automated>` gates all exited 0 on first execution; Gate G final run and post8b synthetic run both passed on first execution. No blockers; no auth gates.

## User Setup Required

None - no external service configuration required.

## Evidence

### [Build/check]

All commands run from `packages/desktop` in Windows PowerShell 7 (`pwsh`; Node `v24.21.0`) except the verbatim `<automated>` gates whose first line resolves repo root and `Set-Location packages/desktop`. Cargo ran serially with `--offline`, never concurrently, never from repo root with `--manifest-path`. Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `git add`/`commit`/`checkout`/`restore`/`reset`/`stash`/`switch`/`clean` or `gsd_run query commit`, no `cargo fmt`/`rustfmt`.

- **Platform:** Windows (`win32`), PowerShell `7`, Node `v24.21.0`, final binary `packages/desktop/target/debug/opencode-desktop.exe` SHA-256 `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe`; `final-build-info.json` recorded `{binary_sha256, built_at_utc, static_gates_pass: true, git_head: 'cf72f7af77832c575d4f1827f26dc918909bfe75'}` and matched the on-disk exe.
- **Task 1 automated gate (`08-07-PLAN.md:111`) exit 0:** feature `cargo check` and `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` Finished with 0 diagnostics; `cargo check -p opencode-desktop --offline` and `cargo build -p opencode-desktop --offline` Finished (pre-existing warnings only); `pwsh -NoProfile -File scripts/guardrails.ps1` → `guardrails: ok (14/14 passed in 2.2s)` (`arch check: ok (40 features, 32 crates, 6 apps/desktop/src root files, 93/94 effective App fields, 0 cycles, 0 files >800, 0 crate::* wildcards)`, `tables check: ok`, `cursor allow-list: 91 entries, 101 calls, errors: 0`, `text clip: errors: 0`, `private strings: 1632 files checked, errors: 0`, `motion-check: ok (253 files scanned)`); `pwsh -NoProfile -File scripts/web.ps1 -Check` exit 0 with `web clock: 2091 files in 60 crates, no std::time::Instant or SystemTime::now`; `node p07_final_scope.cjs --verify` → `protected-sha256: OK (21/21)` + `p07-final-scope: OK files=508`; `node p07_final_audit.cjs` → `p07-final-audit: OK`; `node p06_unallowed_sha.cjs --verify` → `protected-sha256: OK (21/21)` + `p06-unallowed-sha: OK files=506`; `p05_actions_audit.cjs` → `p05-actions-audit: OK`; `p05_view_audit.cjs` → `p05-view-audit: OK`; `p06_story_audit.cjs` → `main_story_raw_lines=696 v11_raw_lines=400 use_lines=7 mod_lines=1 keys=21 variant_count=9` + `p06-story-audit: OK`; `p06_story_v8.cjs` → `p06-story-v8: OK binary_sha256=24a35746...` + `story_w6_cleanup: OK`; `check_protected_sha.cjs` → `protected-sha256: OK (21/21)`; final-build binding Node check passed; `manual_untracked.ps1` → `apps/desktop/src/workspace/registry/probe.rs: 452 raw lines`, `features/workspace-registry/src/availability.rs: 519 raw lines`, `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`; `w6-story` absent; staged diff empty; HEAD unchanged.
- **Step 4 retained audit re-run:** `p05_untracked_extra.cjs` → `preexisting_or_cached_desktop_warnings=24`, `desktop-wave5-warn-check: OK`, `p05-untracked-extra: OK`; `p07_final_scope.cjs --verify` re-confirmed `p07-final-scope: OK files=508`.
- **Task 2 automated gate (`08-07-PLAN.md:156`) exit 0:** all required final-gate/post8b files present and node --check clean; `verify_final_gate_g.cjs result-final.json` → `protected-sha256: OK (21/21)`, `gate-g-pass: binary_sha256=24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe probe_fs_list_requests_total=45 rounds_verified_count=5 max_inflight_fs_list=4 r1_max_inflight_fs_list=4 project_count=7 worktree_count=2`, `p07-final-gate-check: OK`; post8b schema/binding/privacy checks passed; no leftover `p8-gate-run-*`; `protected-sha256: OK (21/21)`; staged diff empty; HEAD unchanged.
- **Task 3 automated gate (`08-07-PLAN.md:185`) exit 0:** `p8-story-base`, `p8-gate`, `p8-verify` absent; zero `p8-gate-run-*` dirs; prior `08-01..08-06-SUMMARY.md` exist non-empty; forbidden diffs empty; staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- **Line counts (raw lines) on final tree:** availability `519/520`, probe `452/520`, host `153/185`, state `506/540`, sessions `491/560`, lib `546/585`, actions `734/760` (target `746`), view `605/760` (target `665`), focus `488/760` (target `495`), adapter registry `591/760` (target `645`), main Story `696/720` (target `700`), v11 `400/520` (target `430`, goal `<=400`); all touched `.rs` files `<=800`. Locale JSON diff is exactly `rune/en.json` + `rune/zh.json` (2 keys each; existing keys unchanged).

### [Code audit]

Static structural evidence only (not runtime proof; runtime evidence is in the real-host section). Zero repository source edits by 08-07; all prior-wave file content was re-audited unchanged on the final tree.

- **`p07_final_scope.cjs --record` → `p07-final-scope: recorded count=508 head=cf72f7af77832c575d4f1827f26dc918909bfe75`; `--verify` → `protected-sha256: OK (21/21)` + `p07-final-scope: OK files=508`:** snapshot covers feature `src` `.rs`, adapter `workspace` `.rs` recursive, `stories` `.rs` recursive, `locales` `.json` recursive, `scripts/*-(allow|exceptions).txt`, and both 03/04 disposition files; tracked `packages/` diffs are subset of the 14 allowed production paths, untracked production files are the two allowed new files, forbidden paths (`core`/`server`/`protocol`/`schema`/`tui`, requirement docs, Cargo.toml/Cargo.lock, stories `mod.rs`/`order.rs`, `scripts`) have empty diffs, locale diff is exactly rune `en.json` + `zh.json`, 03 disposition SHA `f213c59e...` and 04 `b03df40b...` exact, staged diff empty, HEAD exact.
- **`p07_final_audit.cjs` → `p07-final-audit: OK`:** feature `src` has exactly one `doc.expanded(` in `state.rs` inside `pub fn row_open` with exact formula `self.get(scope).is_some_and(|doc| doc.expanded(key)) && !self.is_unavailable(scope, key)` and zero elsewhere; `view.rs` header block has zero `.disabled(`/`.aria_disabled`/`.aria_disabled_pressable`, signature `open: bool, unavailable: bool`, `on_press` order `take_drag_press` < `if unavailable` < `set_expanded_for`, `quick_new_disabled` helper/view/actions guard lines present; `actions.rs` `set_expanded_in` first statement unavailable guard before `apply_change`, `open_draft_for` guard and `register_in`/`add_folder_in` single `request_added_row` calls present; `availability.rs` and `probe.rs` contain zero `apply_change`/`set_expanded`/`to_json`/`storage_write_json`/`storage_read_json`/`adopt_directory`; `poll` has exactly one `registry_mut` guarded by `if pixel_changed`; `session_event` and `view.rs` have zero probe/availability trigger tokens; stale `without any availability probe` and `Phase 8 will switch` strings absent; `probe.rs` contains `location%5Bdirectory%5D=`, `path=`, `Duration::from_secs(10)`, `FileNotFoundError`, zero `"/api/location"` and zero `std::fs`; feature `src` + `probe.rs` zero `std::time::Instant`/`SystemTime`/`std::env::var`; i18n exact values and only the two added keys in en/zh with all prior keys unchanged and official `session.error.unreachable` present; feature src + touched adapter + Story files have zero `#[test`/`#[cfg(test`/test path/`use crate::*;`/`allow(dead_code)`/`V11_TEMP_DIAGNOSTIC_HOOK` and feature src/Story have zero `.cursor(`/`.link(`/`.selectable(`; feature `lib.rs` has `#![forbid(unsafe_code)]`; feature `src` has only single-word `availability.rs` added (no `avail_*`/`probe_*`/`availability_*` family), `workspace/registry/` contains only `probe.rs`, Story shell has only `workspace_registry.rs` + `workspace_registry/v11.rs`.
- **Retained audits:** `p05_actions_audit.cjs` `p05-actions-audit: OK`; `p05_view_audit.cjs` `p05-view-audit: OK` (10/10 `row_open` consumers switched; i18n exact); `p05_untracked_extra.cjs` `p05-untracked-extra: OK`; `p06_story_audit.cjs` `p06-story-audit: OK` (`main_story_raw_lines=696 v11_raw_lines=400 use_lines=7 mod_lines=1 keys=21 variant_count=9`; main Story exact 5 allowed edits vs HEAD; variants order 0..8; KEYS 21 with `'p'` last label `Step availability observation`; v11 zero forbidden tokens/asserts/`t!`/`registry_mut`); `p06_unallowed_sha.cjs --verify` `p06-unallowed-sha: OK files=506`; `check_protected_sha.cjs` `protected-sha256: OK (21/21)`.

### [Model/Story — persists()==false]

> **Evidence-class boundary:** Headless Rune Story runs on the in-memory fixture host (`persists() == false`) with model-only probe transport disabled. They prove deterministic pure `availability_step` trace, fixture tree/script observations and non-regression of variants 0..7, not real-host SQLite/transport behavior or human attendance. Human-attended Phase 12 items remain literally `pending (manual/human-attended)`.

- `node p06_story_v8.cjs` on final binary SHA `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe` printed `p06-story-v8: OK binary_sha256=24a35746...` and `story_w6_cleanup: OK`:
  - Default `--variant "Availability"` two independent runs: trace strings JSON/SHA equal `variant8_trace_sha256_a=ef650f3869a6b6d07651712ce432a3780390a2f4367b1b742997dee8f1ade4f0` == `_b`, `trace_count=10`; both required titles, exact 4 scenario lines in fixed order (`concurrency cap 4 over 6 rows -> start_first=4 start_next=1 max_in_flight=4 queued_after=1`; `Inconclusive preserves prior known -> probing_unavail_closed=true inconcl_unavail_kept=true probing_avail_open=true inconcl_avail_open=true first_inconcl_not_unavail=true`; `stale tag completions ignored -> stale_ignored=4 of=4 unchanged=true not_marked_unavailable=true`; `incremental and idle tick zero probe -> events=3 effects=0 starts=0 state_unchanged=true`), detail block `Availability step trace\n` with `\nev=`/`ev=cap:begin`, initial summary exact `r0(exp=true open=false unavail=true json_exp=true) r1(exp=true open=true) r2(exp=false open=false unavail=false) r3(exp=false open=false unavail=true)`, initial `Last p step: none (press p to step header guard and availability)`, safety note with `persists() == false`/`model-only`, final `Evidence\nModel/Story evidence only`.
  - Preview tree: k0/k3 `expanded=false`, label includes `Folder unavailable`, no body/session container, quick-new `disabled=true` with `Folder unavailable` help/description and 22×22 rect, More no disabled; k1 `expanded=true`, no unavailable label, body `registry-empty-<d1>` present, quick-new enabled with `New conversation in avl-open`; k2 `expanded=false`, no unavailable label, quick-new enabled. Scripts p1..p4/ppr trace SHA equal across two runs each with expected `Last p step`/summary/body transitions; Lifecycle `s` and Empty `p`/`v` non-side identity verified.
  - Variants 0..7 non-side elements and SHA-256 identical to `T/p8-story-base/v0..v7.json`: `k=0 295ff818...` (846), `k=1 dbecbb8c...` (846), `k=2 45da2b6a...` (846), `k=3 c92776c5...` (846), `k=4 c6ad7861...` (846), `k=5 f7534069...` (846), `k=6 84d373b7...` (893), `k=7 70155085...` (1120); `v7_v` non-side `7e073672...` identical (1120); side chrome on every variant has `playground-variant-7`, `playground-trigger-v`, `playground-variant-8`, `playground-trigger-p` (`side_key_count=37`); `binary_sha256_consistent=true`.

### [Real-host — synthetic-attendance]

> **Attendance boundary:** Every run below is an agent-driven native `--live` desktop window with synthetic inspect RPC input/tree sampling and isolated external-temp scratch processes/DBs — **synthetic attendance, never human attendance**. `App::attended()` is never cited as human attendance. Human-attended visual/theme/contrast/RTL/narrow/reduced-motion/keyboard/UIA/menus/dialog/focus/tooltip/drag/stress flows remain literally `pending (manual/human-attended)` for Phase 12 `ACC-02..05`.

- **Final-binary Gate G re-run (`T/p8-gate/result-final.json`, final binary SHA-256 `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe`):**
  - Harness derived from retained `run_gate_g.mjs`/`verify_gate_g.cjs` only changing default out path (`result-final.json`), `final-build-info.json` binding, and `p07_final_scope.cjs --verify` scope invocation; 08-03 `result.json` SHA `7c8db931a9e684d86d43bb0ffa602a50f44bb4c82abc8687be2d4da41aa113f1` and `build-info.json` SHA `2282ab78ac504a1f0c7d7cae25727d4374c008321311eebd526589eb5eb0fe01` byte-identical before/after; `verify_final_gate_g.cjs` printed `p07-final-gate-check: OK`.
  - Environment: `server_version` `opencode v2.7.0`, `server_binary_sha256` `c5b30f63511b44e04f3d1c4a5474ee03133e2549047032f932d9e7cb4f121522`, `node_version` `v24.21.0`; run `started_at_utc` `2026-12-31T05:17:21.125Z` → `finished_at_utc` `2026-12-31T05:18:18.416Z`; `gate_g_pass: true`, gates `G1..G9` all true, `failure_reasons: []`, `runner_errors: []`.
  - G1: `cwd_non_git=true`, `server_version_matches=true`, `cold_server_debug_location_empty=true`, `cold_server_debug_location_after_seed=true`, `server_cwd_not_in_project_at_launch=true`, `neutral_nonproject_absent_count=8`, `worktree_count_baseline=2`.
  - G2: `project_count` `7 → 7`, full-row SHA `91d0e295017189653d6eb08d21cad4c092a98b88724f783719d6efbfa45b1c5d` both, `mid_round_online_hashes_match=true`, `hash_deterministic_across_reopens=true`.
  - G3: `worktree_count` `2 → 2`, SHA `e86fc4ec3983f68d01d4e05ab3b9ba1425ba4b1bee73a028937be4eb2b005f91` both.
  - G4: archived `time_archived` `1700000000000` before/after.
  - G5: `project_updated_proxy_count=0`, `project_updated_direct_count=0`, `sse_server_connected_observed=true`, `proxy_server_connected_seen=true`.
  - G6: `session_count` `2 → 2`, SHA `3b6eab6c46828fb93387b5afc5b274c2912e0baa1d0bc5da88ec7163099f8902` both.
  - G7: client `workspace-registry.v1` value SHA `73c8a4fd03a5a61d0905bce8364d9d780ed615a5f30b07ca03d4d6daf00fc7ec` both, `client_value_hex_equal=true`, `updated_at` `1798800000000` both, expanded SHA `3a205d9baa39603849b58f3f76db6906d2f18cebf4bc2ebef9acb44e26db27f3` both, `boot1_mode_off_value_unchanged=true`, `boot1_mode_off_updated_at_unchanged=true`, `boot1_mode_off_probe_fs_list_count=0`, `registry_seed_unchanged_before_boot2=true`.
  - G8: `proxy_preflight_pass=true`, `custom_mode_sidebar_visible=true`, `scope_a_headers_visible_count=9`, `visible_row_count=9`, `collapsed_row_count=4`, `collapsed_rows_probed_count=4`, `probe_hit_by_row_index` all true, `probe_fs_list_requests_total=45`, `rounds_verified_count=5`, `r1_round_pass`/`mode_reentry_round_pass`/`reconnect_round_pass`/`rename_round_pass`/`recreate_round_pass` all true, `all_probe_requests_used_fixed_l=true`, `zero_row_dir_in_location_param=true`, `zero_empty_location_param=true`, `l_matches_debug_location_first=true`, `max_inflight_fs_list=4`, `r1_max_inflight_fs_list=4`, `r1_per_row_once=true`, `reconnect_per_row_once=true`, `reconnect_new_sse_connection_observed=true`, `rename_away_404_file_not_found=true`, `special_char_rename_404=true`, `zero_moved_path_requests=true`, `recreate_200_no_negative_cache=true`, `special_char_200_initial=true`, `special2_200_initial=true`, `missing_and_file_404_file_not_found=true`, `zero_idle_poll_after_settle=true`, `zero_debug_location_evict_or_heap_calls=true`, `mode_off_confirmed_no_registry_tree=true`, `mode_off_zero_probe_requests=true`, `post_reconnect_sidebar_visible=true`, debug location key arrays deep-equal (4 keys), `l_warmup_method=desktop-official-startup`, `scope_reentry_method=custom-mode-off-on-fresh-cycle`, `reconnect_method=proxy-sse-drop-warm-backend`.
  - G9: `quit_exit_codes=[0,0,0]`, `spawned_desktop_pids=[35736,24176,52452]`, `spawned_server_pids=[48612,46268]`, `leftover_desktop_pids=[]`, `leftover_server_pids=[]`, `leftover_sandbox_dirs=[]`, `sandbox_deleted=true`, `all_server_pids_gone=true`, `preexisting_untouched=true`, `external_temp_root_only=true`, `proxy_port_closed=true`, `result_privacy_verified=true`, `staged_git_diff_empty=true`, `head_unchanged=true`, `repo_source_untouched_outside_allowed=true`, `runner_errors=[]`; `session_seed_statuses=[200,200]`, `client_seed_verified=true`, `baseline_recomputed_after_server_restart=false`, `debug_location_unchanged=true`, `non_get_fs_list_count=0`.
- **Bounded synthetic 8B observations (`T/p8-verify/post8b-result.json`):** schema `p8-post8b-observation-v1`, attendance `Real-host — synthetic-attendance`, final binary SHA `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe`, `started_at_utc` `2026-12-31T05:25:18.399Z` → `finished_at_utc` `2026-12-31T05:26:06.287Z`, `observed_count=27`, `failed_observed_checks=[]`, `post8b_checks_pass=true`, `runner_errors=[]`, `result_privacy_verified=true`.
  - All 27 observed checks true: `preview_unavailable_header_state`, `preview_open_row_body`, `preview_collapsed_available_row`, `quick_new_disabled_on_unavailable`, `quick_new_enabled_on_available`, `header_tap_no_expand`, `header_enter_no_expand`, `header_space_no_expand`, `header_activation_no_expand`, `value_hex_unchanged`, `updated_at_unchanged`, `expanded_unchanged`, `header_activation_no_write`, `menu_retained`, `menu_escape_closed`, `remove_dialog_buttons_present`, `remove_dialog_escape_closed`, `remove_cancel_zero_write`, `recovery_probe_available`, `recovery_auto_open_without_click`, `recovery_zero_registry_write`, `inconclusive_preserves_prior_unavailable`, `inconclusive_no_false_unavailable_on_available`, `inconclusive_preserves_open`, `inconclusive_no_modal_or_toast`, `mode_off_confirmed_no_registry_tree`, `mode_off_zero_probe_requests`.
  - Details: 4 seeded rows (k0 unavailable expanded=true, k1 available expanded=true, k2 available collapsed, k3 unavailable collapsed); `menu_items=['Rename','Remove workspace']`, `secondary_menu_method='more-button'`; `pre_stop_headers={k0:{unavailable:true,expanded:false,body:false}, k1:{unavailable:false,expanded:true,body:true}, k3:{unavailable:true,expanded:false,body:false}}`; `mode_off_fs_list_count=0`; `proxy_port_closed=true`; `quit_exit_codes=[0,0,0,0,0,0]`; `spawned_desktop_pids=[7828,22396,24892,41472,55812,56100]`, `spawned_server_pids=[25560,27484]`, leftover lists empty; `sandbox_deleted=true`, `all_desktop_pids_gone=true`, `all_server_pids_gone=true`.
  - `not_observed`: `["keyboard_menu_not_observed","rename_not_observed","drag_not_observed"]` — keyboard context menu, rename write path and synthetic drag were not driven and are never claimed as passed; human-attended visual/UIA/menu/drag rows remain pending (manual/human-attended).
- **Cleanup:** Phase 8 external-temp dirs `T/p8-story-base`, `T/p8-gate`, `T/p8-verify` and any `p8-gate-run-*` deleted after final cross-check and protected manifest verification; unrelated temp dirs (`focus02`, `gsd-*`, `phase3-*`, `phase4-*`, `restore-test-*`, `uat04`, `verify02`, `verify03`, `wr01`, etc.) preserved. No personal paths/tokens in either result JSON; sandbox and spawned processes fully gone.

## Requirement Evidence Map

| Requirement | Evidence classes and sources (no cross-class upgrade) |
|---|---|
| AVL-01 | `[Code audit]` `p07_final_audit`/`p02_probe_audit` static probe transport: K=4 native/wasm lanes, fixed cached round `L`, `location[directory]` fixed L + exact `path`, no client `std::fs`, zero Registry writes. `[Real-host — synthetic-attendance]` final Gate G G8 R1 probes all 9 visible rows including 4 collapsed once each, 45 probes/5 rounds, max inflight 4, fixed L, and G7 client unchanged. |
| AVL-02 | `[Code audit]` `p07_final_audit`/`p04_sessions_audit`: `session_event` zero probe/availability, no idle polling timer, reconnect/added-row/scope-entry/mode-off hooks; `[Model/Story — persists()==false]` variant 8 incremental/idle tick zero-probe trace; `[Real-host — synthetic-attendance]` final Gate G initial/reconnect/mode-reentry rounds, zero idle poll after settle, post8b Scenario C reconnect recovery. |
| AVL-03 | `[Code audit]` availability machine tag scope/generation/batch_epoch/row_attempt matching and stale discard (`p01_pure_audit`/`p05_actions_audit`); `[Model/Story — persists()==false]` variant 8 concurrency cap 4 and stale-tag completion trace; `[Real-host — synthetic-attendance]` final Gate G max inflight 4 and reconnect per-row once. |
| AVL-04 | `[Code audit]` `p07_final_audit`/`p02_probe_audit`: probe/availability zero persistence/write tokens, non-booting fixed-L lookup, no client `std::fs`, no `std::time`/env; `[Real-host — synthetic-attendance]` final Gate G G2-G7 project/worktree/session full-row hashes + counts unchanged, archived time unchanged, zero `project.updated` SSE, zero debug location evict/heap, non-vacuous 45 probes. |
| AVL-05 | `[Code audit]` classifier only tagged 404 `FileNotFoundError` → Missing, view unavailable label/help/description/`CIRCLE_EXCLAMATION`/`p.warning`/`a11y_hidden`, exact en/zh locale values; `[Model/Story — persists()==false]` variant 8 k0/k3 label/help/no body; `[Real-host — synthetic-attendance]` post8b `preview_unavailable_header_state` and Gate G 404 classification; human visual/UIA pending (manual/human-attended). |
| AVL-06 | `[Code audit]` non-confirmed outcomes → Inconclusive preserving prior known, fieldless error kinds, no hot retry; `[Model/Story — persists()==false]` variant 8 Inconclusive-preserves-prior trace; `[Real-host — synthetic-attendance]` post8b Scenario D `inconclusive_preserves_prior_unavailable`, `inconclusive_no_false_unavailable_on_available`, `inconclusive_preserves_open`, `inconclusive_no_modal_or_toast` all true. |
| AVL-07 | `[Code audit]` rename/move actions untouched, directory identity via `directory_key`, no auto-follow code; `[Real-host — synthetic-attendance]` final Gate G `rename_away_404_file_not_found`, `special_char_rename_404`, `zero_moved_path_requests`, `recreate_200_no_negative_cache`; post8b Scenario C recovery auto-open. Local rename write path `rename_not_observed` in post8b (no claim); human pending. |
| AVL-08 | `[Code audit]` single `State::row_open` formula, 10/10 consumers switched (`p05_view_audit`, `p04_*`), view/focus/sessions/lib/state checks; `[Model/Story — persists()==false]` variant 8 summary + preview tree; `[Real-host — synthetic-attendance]` post8b preview k0/k3 no body/no session rows, k1 open body, k2 collapsed; human visual pending. |
| AVL-09 | `[Code audit]` availability/probe/poll zero storage/set_expanded/to_json writes; `[Model/Story — persists()==false]` variant 8 `json_expanded` trace; `[Real-host — synthetic-attendance]` final Gate G G7 client value/updated_at/expanded byte-identical; post8b offline checks `value_hex_unchanged`, `updated_at_unchanged`, `expanded_unchanged` after header activation, remove cancel and recovery, plus `recovery_auto_open_without_click`. |
| AVL-10 | `[Code audit]` view header never disabled/aria_disabled, focusable true, `on_press` order `take_drag_press` → `if unavailable` → `set_expanded_for`, `set_expanded_in` unavailable guard; `[Model/Story — persists()==false]` variant 8 p1 stage real `set_expanded` guard false with `json_expanded=true`; `[Real-host — synthetic-attendance]` post8b `header_tap_no_expand`, `header_enter_no_expand`, `header_space_no_expand`, `header_activation_no_expand`, `header_activation_no_write`; human focus ring/UIA pending. |
| AVL-11 | `[Code audit]` More/secondary menu, Rename/Remove, drag reorder and dialog actions present in untouched code; `[Real-host — synthetic-attendance]` post8b `menu_retained` (`Rename`/`Remove workspace`), `remove_dialog_buttons_present`, `remove_dialog_escape_closed`, `remove_cancel_zero_write`; `keyboard_menu_not_observed` and `drag_not_observed` recorded honestly; human keyboard menu/drag pending. |
| AVL-12 | `[Code audit]` sessions `open_keys` M-04 pairing, `rendered_sessions_for`, reconnect reload only open available rows; `[Model/Story — persists()==false]` variant 8 open/body states; `[Real-host — synthetic-attendance]` final Gate G session table unchanged; post8b k1 open body, k0/k3 no body/session rows, `recovery_auto_open_without_click`; human pending. |
| AVL-13 | `[Code audit]` shared `quick_new_disabled` predicate, view disabled/opacity/help/description/`not_allowed`, `open_draft_for` guard, adapter cached health `version()` stamp; `[Model/Story — persists()==false]` variant 8 k0/k3 quick-new 22×22 disabled with `Folder unavailable` help and k1/k2 enabled; `[Real-host — synthetic-attendance]` post8b `quick_new_disabled_on_unavailable` and `quick_new_enabled_on_available`; human visual/activation pending. |
| AVL-14 | `[Code audit]` memory-only per-scope availability, no serialization into `workspace-registry.v1`, mode-off cleanup; `[Model/Story — persists()==false]` variant 8 neutral fixture with `persists() == false` notice and guardrails/tables OK; `[Real-host — synthetic-attendance]` post8b `mode_off_zero_probe_requests` with `mode_off_fs_list_count=0` and `mode_off_confirmed_no_registry_tree`; human pending. |

## Human-Attended Items (pending (manual/human-attended))

The following are **literally `pending (manual/human-attended)`**, owned by Phase 12 `ACC-02..05`; no synthetic/Story/build evidence in this plan upgrades them:

- Visual themes (light/dark/system), high-contrast, RTL/LTR, 136–640 pt widths, narrow layout, reduced-motion: `pending (manual/human-attended)`
- Keyboard-only flows, focus ring/order, UIA/screen-reader tree, hover tooltip readability: `pending (manual/human-attended)`
- Context menu via `Shift+F10`/right-click, More menu interaction, Rename/Remove dialog cancel/focus, drag reorder on unavailable/available rows: `pending (manual/human-attended)`
- Rapid interleaved scope/mode/add/picker/probe stress and full official regression: `pending (manual/human-attended)`
- Phase 12 `ACC-02..05` acceptance evaluation: `pending (manual/human-attended)`

## Next Phase Readiness

- **Phase 9 (waterline/Show more):** final Phase 8 code/build is ready; waterline/Show more consumers should use `State::rendered_sessions_for` and `row_open` / `open_keys` per the established 10/10 consumer pattern.
- **Phase 10 (availability settle helpers):** final binary and `availability.rs`/`probe.rs` transport are verified; next phase can build settle helpers on the stable `ScopeCycle`/`AvailabilityEffect` seams.
- **Phase 11 (`ORM-*`) pre-`registrable` capture note:** `ScopeState` still has no pre-`registrable` protection set and `model.rs` `registrable` filtering is untouched; Phase 11 must capture raw `entries`/`expanded` keys from the `from_json_for` input JSON before filtering drops unregistrable entries.
- **Phase 12 evaluation/acceptance:** all human-attended visual/theme/RTL/narrow/reduced-motion/keyboard/UIA/menus/dialog/focus/drag/stress items remain `pending (manual/human-attended)` for `ACC-02..05`.
- **Phase cleanup:** all Phase 8 external-temp artifacts (`T/p8-story-base`, `T/p8-gate`, `T/p8-verify`, `p8-gate-run-*`) are removed; 08-03 `result.json`/`build-info.json` values were verified byte-identical before cleanup; repository has zero new source edits and HEAD remains `cf72f7af77832c575d4f1827f26dc918909bfe75`.

## Tracking Close-Out Log

All tracking updates below were executed from repository root **after** `08-07-SUMMARY.md` had `status: complete` on disk and the initial `uat.classify-coverage` exited `0` (`mode: "coverage"`, `total: 4`, `all_auto_covered: false`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment, D4 human_judgment]`, `errors: []`, `missing_block` absent/falsy), after a fresh project-root pin pass (`root=D:/01-project/02-opensource/opencode head=cf72f7af77832c575d4f1827f26dc918909bfe75`), with `GSD_WS=""` and `GSD_WORKSTREAM=""`, using `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs query ...` (`gsd_run query ...`). Every verb exited `0`. **Never** ran `gsd_run query commit` or any git mutation; `REQUIREMENTS.md` was updated only by the official `requirements.mark-complete` verb.

| Order | Verb | Exit | Response summary |
|---|---|---|---|
| 1 | `roadmap.update-plan-progress "08"` | `0` | `updated: true`, `phase: "08"`, `plan_count: 7`, `summary_count: 7`, `status: "In Progress"`, `complete: false`, `verification_stale_check_indeterminate: false` (`reason` absent — not `missing_phase_details`) |
| 2 | `state.advance-plan` | `0` | `advanced: false`, `reason: "last_plan"`, `current_plan: 7`, `total_plans: 7`, `status: "ready_for_verification"`, `updated: ["Status","Current Position","progress.completed_plans"]`, `milestone_conflict: null` |
| 3 | `state.update-progress` | `0` | `updated: true`, `percent: 29`, `completed: 15`, `total: 15`, `bar: "[███░░░░░░░] 29%"` |
| 4 | `state.record-metric --phase "08" --plan "07" --duration "30 min" --tasks "3" --files "0"` | `0` | `recorded: true`, `phase: "08"`, `plan: "07"`, `duration: "30 min"` |
| 5 | `state.add-decision --phase "08" --summary <6 key-decisions>` | `0` ×6 | `added: true` for all 6 (final binary SHA binding; final Gate G pass with 08-03 preserved; post8b 27 observed checks + not_observed codes; p07 scope/audit authoritative zero source edits; post8b Scenario C removal before D; centralized AVL mark-complete with human-attended rows pending) |
| 6 | `state.record-session --stopped-at "Completed 08-07-PLAN.md" --resume-file "None"` | `0` | `recorded: true`, `updated: ["Last session","Stopped At"]`, `replacedRecord: {"Stopped At":"Completed 08-06-PLAN.md"}` |
| 7 | `requirements.ready-ids "D:/01-project/02-opensource/opencode/.planning/phases/08-reg-10-row-open/08-07-PLAN.md" AVL-01 AVL-02 AVL-03 AVL-04 AVL-05 AVL-06 AVL-07 AVL-08 AVL-09 AVL-10 AVL-11 AVL-12 AVL-13 AVL-14` (read-only) | `0` | `ready: [AVL-01..AVL-14]`, `blocked: []`, `total: 14` — all 14 ready after sibling summaries 08-01..08-06 complete |
| 8 | `requirements.mark-complete AVL-01 AVL-02 AVL-03 AVL-04 AVL-05 AVL-06 AVL-07 AVL-08 AVL-09 AVL-10 AVL-11 AVL-12 AVL-13 AVL-14` | `0` | `updated: true`, `marked_complete: [AVL-01..AVL-14]`, `already_complete: []`, `not_found: []`, `table_unmatched: []`, `total: 14`, `write_set_complete: true` (checkbox + traceability applied true for all 14; `status_refused` absent/no refusals) |

- **`PROJECT.md` SHA-256 before:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`; **after:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555` — unchanged by all tracking verbs.
- **After tracking verbs:** `git diff --cached --name-only` empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`, final on-disk binary SHA-256 `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe` unchanged; `REQUIREMENTS.md` AVL-01..AVL-14 lines show `[x]` via official `requirements.mark-complete`; ROADMAP Phase 8 checkbox remains unticked `[ ]`; never ran `phase.complete`.
- **Tracking files touched by verbs only:** `.planning/ROADMAP.md`, `.planning/STATE.md`, `.planning/REQUIREMENTS.md` (plus `.planning/state.json` already modified before this plan). External Phase 8 temp artifacts removed after evidence capture; unrelated temp dirs preserved.
- **Final `uat.classify-coverage` re-run after this log was recorded:** exit `0`, `mode: "coverage"`, `total: 4`, `errors: []`, `missing_block` absent/falsy.

## Self-Check: PASSED

- [x] Deliverables exist and are non-empty: `.planning/phases/08-reg-10-row-open/08-07-SUMMARY.md`, final binary `packages/desktop/target/debug/opencode-desktop.exe` (SHA-256 `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe`), 08-01..08-06 prior SUMMARYs non-empty.
- [x] All 3 task `<automated>` gates (`08-07-PLAN.md:111`, `:156`, `:185`) executed verbatim and exited `0`; Step 4 retained audits (`p05_actions_audit`, `p05_view_audit`, `p05_untracked_extra`, `p06_story_audit`, `p06_story_v8`, `p06_unallowed_sha --verify`, `check_protected_sha`, `manual_untracked.ps1`, `p07_final_scope --verify`, `p07_final_audit`) all OK.
- [x] Final binary SHA-256 `24a357463301c461b488658f66038d3a6cad6d25b830b26e6f6b74b2522c6bfe` bound across `final-build-info.json`, `result-final.json`, `post8b-result.json` and on-disk binary; final-binary Gate G all G1..G9 true, `gate_g_pass true`, `p07-final-gate-check: OK`, 08-03 `result.json`/`build-info.json` byte-identical.
- [x] `post8b-result.json` schema `p8-post8b-observation-v1`, attendance `Real-host — synthetic-attendance`, final binary SHA, `observed_count=27`, `failed_observed_checks=[]`, `post8b_checks_pass=true`, `result_privacy_verified=true`, honest `not_observed` codes `keyboard_menu_not_observed`, `rename_not_observed`, `drag_not_observed`; all spawned PIDs gone and sandboxes deleted.
- [x] `protected-sha256: OK (21/21)`; `p07-final-scope: OK files=508`; `p07-final-audit: OK`; variant 8 trace SHA `ef650f38...` deterministic and variants 0..7 + v7-v non-side identical to `T/p8-story-base`; line budgets held (availability 519/520, probe 452/520, host 153/185, state 506/540, sessions 491/560, lib 546/585, actions 734/760, view 605/760, focus 488/760, adapter registry 591/760, main Story 696/720, v11 400/520).
- [x] Phase 8 external-temp artifacts removed (`T/p8-story-base`, `T/p8-gate`, `T/p8-verify`, `p8-gate-run-*` all absent); unrelated temp dirs preserved.
- [x] `requirements.ready-ids` returned all 14 AVL ready and official `requirements.mark-complete` marked AVL-01..AVL-14 complete (`marked_complete` all 14, `not_found: []`, `table_unmatched: []`, `write_set_complete: true`); `PROJECT.md` SHA-256 unchanged (`0ce7db57...`); ROADMAP phase checkbox not ticked; never ran `phase.complete`.
- [x] Zero git staging/commits/mutations: zero commits created, `git diff --cached --name-only` empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`, zero repository source/locale/Story edits by Plan 08-07 (`files_modified: []`).
- [x] `uat.classify-coverage` run before and after close-out exited `0` with `mode: "coverage"`, `total: 4`, `errors: []`, `missing_block` absent/falsy.
- [x] Evidence classes kept strictly separated under `### [Build/check]`, `### [Code audit]`, `### [Model/Story — persists()==false]`, `### [Real-host — synthetic-attendance]`; human-attended visual/theme/RTL/narrow/reduced-motion/keyboard/UIA/menus/dialog/focus/tooltip/drag/stress and Phase 12 `ACC-02..05` rows remain literally `pending (manual/human-attended)`.
