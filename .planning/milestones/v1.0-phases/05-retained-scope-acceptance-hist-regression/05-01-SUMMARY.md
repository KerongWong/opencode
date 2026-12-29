---
phase: 05-retained-scope-acceptance-hist-regression
plan: 01
subsystem: acceptance-evidence
tags:
  - docs-only
  - retained-scope
  - hist-regression
  - evidence-archive
requires:
  - phase: 03-registry-sidebar-interactions-persistence
    provides: 03-REAL-HOST-GATE.md evidence §1-§8 and partial/human_needed gate record
  - phase: 04-session-projection-status-relative-time
    provides: 04-VERIFICATION.md passed 10/10, 04-01/04-02 summaries, 04-UAT diagnosed record, uncommitted 04-02 source baseline
provides:
  - Retained-scope acceptance matrix across A1-A7, A9, A12-A14, A11 fold/scroll, and A-1 with requirement IDs, evidence class, exact references, outcomes, statuses, and deferred record
  - HIST-01..05 regression-only code audit, separate Model/Story observations, and explicit pending live/real-host rows
  - Separated evidence archive, Phase 5 continuation real-host gate, and final verification record
affects:
  - 05-retained-scope-acceptance-hist-regression verification/close-out
tech-stack:
  added: []
  patterns:
    - Strict evidence-class separation (Model/Story, Build/check, Code audit, Real-host) with no class upgrade
    - Pending/blocked labels preserved for unobserved manual/live items; synthetic-attendance caveat retained
key-files:
  created:
    - .planning/phases/05-retained-scope-acceptance-hist-regression/05-ACCEPTANCE-MATRIX.md
    - .planning/phases/05-retained-scope-acceptance-hist-regression/05-HIST-REGRESSION.md
    - .planning/phases/05-retained-scope-acceptance-hist-regression/05-EVIDENCE-ARCHIVE.md
    - .planning/phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md
    - .planning/phases/05-retained-scope-acceptance-hist-regression/05-01-SUMMARY.md
  modified: []
key-decisions:
  - "Evidence classes are recorded separately with no upgrade: Model/Story fixtures (persists() == false), Build/check commands, Code audit, and Real-host (attended vs synthetic-attendance caveat)."
  - "04-UAT.md remains status: diagnosed/unreconciled (Tests 1-3 and 5 pass; Test 4 issue G-04-4 closed per 04-VERIFICATION.md + 04-02-SUMMARY.md Cases A-F; Test 6 blocked/deferred); not summarized as an all-pass record."
  - "HIST-01..05 are regression-verified only over existing official Rune flows; no second copy/undo implementation, port, dependency, i18n key, test, or official source edit was added."
  - "Non-Git/non-snapshot directories restore messages/draft only; files are not restored. Snapshot-enabled local Git file restore remains Pending (real host)."
  - "Deferred record (A8/MENT, A10/UI-06, UI-05 waterline, REG-10 availability probe, orphan expanded-key maintenance) is marked Not delivered (deferred); no new deferred items."
  - "All five Phase 5 docs and the pre-existing uncommitted 04-02 source/planning changes remain uncommitted; zero git add/commit/checkout/reset/stash ran (actuals.commits: 0)."
actuals:
  tokens: 20857
  tasks: 3
  commits: 0
duration: ~25 min
completed: "2026-12-29"
started: "2026-12-29"
plan_head_before: dae1c7f3ba670f66c669869313d2edcb61e34e1d
plan_head_after: dae1c7f3ba670f66c669869313d2edcb61e34e1d
status: complete
requirements-completed:
  - X-06
  - X-07
  - REQ-message-copy-undo
---

# Phase 5 Plan 1: Retained-Scope Acceptance & HIST Regression Summary

**Phase 5 documents the retained v2 acceptance matrix, HIST-01..05 regression-only audit and observations, separated evidence archive, and a continuation real-host gate (`status: partial`, overall `human_needed`), with all unobserved manual/live items explicitly pending or blocked and all edits left uncommitted.**

## Summary / Accomplishments

- **Task 1 (tracer — acceptance matrix):** Created `05-ACCEPTANCE-MATRIX.md` with the observed baseline (HEAD `dae1c7f3ba`, branch `workspace-registry-v2`, uncommitted 04-02 `state.rs`/`lib.rs`/`row_view.rs` preserved, Phases 1–4 verified statuses, `04-UAT.md` `diagnosed` details, open advisories), evidence-class preamble, carried `03-REAL-HOST-GATE.md` §8 summary with synthetic-attendance caveat, one row per retained scenario A1–A7, A9, A11 fold/scroll only, A12–A14, and A-1, deferred table marked `Not delivered (deferred)`, and evidence-discipline notes.
- **Task 2 (HIST regression record):** Created `05-HIST-REGRESSION.md` with re-verified official `file:line` audit targets for HIST-01..05 and `REQ-message-copy-undo`, copy completeness/empty guards/feedback nuance, fork boundary/context/restrictions, revert/Undo draft restore/focus, snapshot-enabled Git restore vs non-Git/non-snapshot limitation (files are not restored), failure/timeout rollback, in-progress disable, sub-session restrictions, Custom sidebar isolation, Model/Story observations, and pending live/real-host rows.
- **Task 3 (build/check, archive, gate, summary):** Ran current-tree build/check commands (feature check, desktop check, feature clippy `-D warnings`, desktop build, guardrails 14/14, `web.ps1 -Check` diagnostic), recorded honest outcomes and environment probes in `05-EVIDENCE-ARCHIVE.md` §2 and below; created `05-EVIDENCE-ARCHIVE.md` (§1–§6), `05-REAL-HOST-GATE.md` (continuation gate + residual checklists), and this final record. No production source, test, Story, Cargo, i18n, toolchain, or bookkeeping file was changed.

## Files Created/Modified

Only the five Phase 5 documents were written (all uncommitted; zero `git add`/`git commit`):

- `.planning/phases/05-retained-scope-acceptance-hist-regression/05-ACCEPTANCE-MATRIX.md` — retained-scope matrix + deferred record.
- `.planning/phases/05-retained-scope-acceptance-hist-regression/05-HIST-REGRESSION.md` — HIST-01..05 regression-only record.
- `.planning/phases/05-retained-scope-acceptance-hist-regression/05-EVIDENCE-ARCHIVE.md` — separated evidence archive + privacy/scope audit.
- `.planning/phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md` — Phase 5 continuation real-host gate.
- `.planning/phases/05-retained-scope-acceptance-hist-regression/05-01-SUMMARY.md` — this summary/final verification record.

Pre-existing uncommitted working-tree state preserved untouched: `packages/desktop/features/workspace-registry/src/{state.rs,lib.rs,row_view.rs}` and pre-existing modified/untracked planning artifacts (including `.planning/debug/`, `04-02-PLAN.md`, `04-02-SUMMARY.md`). No bookkeeping file (`ROADMAP.md`, `REQUIREMENTS.md`, `STATE.md`) or `05-VALIDATION.md` was modified.

## Evidence — Class 1: Model/Story (not real-host evidence)

- `cd packages/desktop && cargo run -q -p opencode-desktop --offline -- --list-stories` → exit 0; includes `Workspaces/Registry`, `Timeline/Rewind`, `Timeline/Fork`.
- `Timeline/Rewind` / `Rewound` and `Message menu`, `Timeline/Fork` / `Dialog` and `Forked session` ran headlessly (`--fixture apps/desktop/assets/fixture.json --playground "<story>" --variant "<variant>" --settle --at 1.0 --tree <temp>/phase5-hist/<name>.json`), all exit 0, trees written. Observed model/Story strings: toast `Reverted` + `Undo`, restored composer prompt, `Copy message` / `Fork from here` / `Undo` menu items, `Fork from message` dialog with session/prompt rows, fork title `Fix flaky reconnect in the event stream (fork #1)`. Key-script runs (`u`, `d`, `z`, `o`, `f`) exit 0 with no observable settled-tree delta.
- Phase 1–4 `Workspaces/Registry` variants remain referenced from `03-REAL-HOST-GATE.md` §1 and `04-01-SUMMARY.md` (`persists() == false`, in-memory only). Model/Story observations are not live clipboard/server/snapshot/attended evidence and do not prove real-host behavior.

## Evidence — Class 2: Build/Check (not real-host evidence)

Run from repo root with explicit `cd packages/desktop && ...` prefix on the current working tree (includes uncommitted 04-02 files), 2026-12-29:

| Command | Outcome |
|---|---|
| `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | Finished `dev` profile in 10.56s, exit 0 |
| `cd packages/desktop && cargo check -p opencode-desktop --offline` | Finished `dev` profile in 10.32s, exit 0 (pre-existing warnings only) |
| `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | Finished in 1.73s, exit 0, no diagnostics |
| `cd packages/desktop && cargo build -p opencode-desktop --offline` | Finished `dev` profile in 5.10s, exit 0 (pre-existing warnings only) |
| `cd packages/desktop && pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 26.2s)`, exit 0; arch-check 40 features/32 crates/6 root files/93-94 App fields/0 files >800/0 automated tests; file-size 0 errors; tables-check ok; private-strings 0; motion-check ok |
| `cd packages/desktop && pwsh scripts/web.ps1 -Check` | exit 0; `opencode-web` check finished; `web clock: 2086 files in 60 crates, no std::time::Instant or SystemTime::now` (diagnostic only) |

Environment probes only (no install/upgrade): `wasm-bindgen --version` → `wasm-bindgen 0.2.129`; `Test-Path packages/desktop/target/web` → `True` (existing bundle, LastWriteTime `2026/12/27 20:12:43`). `web.ps1 -Check` is a build/check diagnostic and not served-Web real-host acceptance.

## Code Audit / Requirement Mapping

- Retained scenarios A1–A7, A9, A11 fold/scroll, A12–A14, A-1: `05-ACCEPTANCE-MATRIX.md` (requirement IDs, evidence class, exact reference, observed outcome, status).
- HIST-01..05 + `REQ-message-copy-undo`: `05-HIST-REGRESSION.md` (official `file:line` audit targets, Model/Story observations, pending live/real-host rows). X-06/X-07 privacy/evidence discipline: `05-EVIDENCE-ARCHIVE.md` §6 and `05-ACCEPTANCE-MATRIX.md` evidence-discipline notes.
- Registry isolation grep returned exit 1 (no matches); official HIST path `git diff` empty; no-test marker grep exit 1; protected paths diff 0; baseline docs status 0; `packages/desktop` status only the three pre-existing 04-02 files.
- Open advisories: `04-REVIEW-DISPOSITION.md` WR-01..06 and IN-01/IN-02/IN-04 remain open/non-blocking; IN-03 resolution is recorded in `04-REVIEW.md:41` and `04-VERIFICATION.md` while the disposition row remains open/not in current review; `03-REVIEW.md` IN-02 (`ScrollState` implicit bool/cell state, heading at `:55`) and IN-03 (`:61`) remain non-blocking carryovers.

## Evidence — Class 3: Real-Host Gate Status (pending/blocked, never claimed passed)

- `03-REAL-HOST-GATE.md` remains `status: partial`, overall `human_needed`; its §4–§8 observations are real-host evidence with the **synthetic-attendance caveat** (not manual/human-attended). §8.1 Web local+non-local scope switching on the existing bundle (Windows/wasm caveat remains), §8.2 native current-build SQLite persistence + two-key scope isolation, §8.3 IN-03 saved-offset preservation without auto-retry, §8.4 removal reachability via official search/open with official rows unchanged, §8.5 visual/focus cross-reference.
- `04-UAT.md` remains `status: diagnosed`/unreconciled: Tests 1–3 and 5 pass; Test 4 records issue **G-04-4** (minor) with gap `status: failed`, closed per `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F (synthetic-attendance caveat); Test 6 blocked/deferred (`blocked_by: other`) for Web/BootedDirty carryovers. `04-02-SUMMARY.md` Cases A–F pass with the synthetic-attendance caveat.
- Phase 5 performed no new attended real-host session. Residual real-host checks are listed in `05-REAL-HOST-GATE.md` and remain pending (manual/human-attended) or blocked/pending; no live/real-host pass is claimed.

## Deferred Items

No new deferred items were added. All are `Not delivered (deferred)`:

| Item | Requirement(s) | Reference |
|---|---|---|
| `@` reference short paths (A8) | MENT-01..08, `REQ-file-mention-short-path` | `REQUIREMENTS.md:109-119`; `STATE.md` Deferred Items |
| Add-after-auto-open (A10) | UI-06, `REQ-add-open-auto-flow`, `REQ-add-open-state-machine` | `REQUIREMENTS.md:121-125`; `STATE.md` Deferred Items |
| Session waterline (A11 part) | UI-05 | `REQUIREMENTS.md:127-129`; `STATE.md` Deferred Items |
| Directory availability probe (A11 part) | REG-10 | `REQUIREMENTS.md:131-133`; `STATE.md` Deferred Items |
| Orphan `expanded` key maintenance | ADR maintenance note | `REQUIREMENTS.md:135-137`; `STATE.md` Deferred Items |

## Carried Pending/Blocked Items

- Web Windows/wasm `HostPlatform::current()` → Linux path-rejection limitation (confirmed, not fixed) and attended browser acceptance; Web Phase 4 projection.
- `BootedDirty` early-edit-before-Ready timing; IN-03 late-content-growth auto-retry; repeated-remove/invalid-picker via normal UI (Story/code-audit only).
- Low-level dialog focus-return/outside-click/Toast/RTL-dialog/reduced-motion scroll; workspace header UIA; Inbox removal path; ACT-05 draft reuse/directory-switch/focus remainder; rapid stale-callback/scope/mode stress; manual visual attendance.
- All HIST live rows (copy/fork/revert/Undo, snapshot-enabled Git file restore vs non-Git/non-snapshot limitation, failure/timeout UI restore, in-progress disable, sub-session restrictions, Custom sidebar on/off).

## Decisions / Deviations / Issues

- No source defects or regressions were observed during this docs-only pass; no production code was changed and no deviation fix was needed.
- **2 subtle plan-reference corrections (documented, not behavior changes):** (1) `03-REVIEW.md` IN-02 heading is at line 55 (line 49 is IN-01); the matrix/archive cite the verified line 55 while keeping IN-02/IN-03 as non-blocking carryovers. (2) Official HIST line numbers were re-verified at execution and reflect the current tracked source (for example `rewind/mod.rs:637-694`, `fork/mod.rs:252-409`, `snapshot.ts:82-150,231-248`), superseding approximate research ranges.
- Scripted Story key events (`u`/`d`/`z`/`o`/`f`) were accepted by the runner (exit 0, trees written) but produced no observable settled-tree delta over the base variant; recorded honestly as such.
- `git diff`/`git status` at execution confirmed no writes beyond the five Phase 5 docs; no git staging/commit or destructive git command ran.

## Constraints and Privacy Audit

- Docs-only scope: only the five Phase 5 docs written; pre-existing uncommitted 04-02 source and planning changes preserved; no test files added; no Cargo/dependency/toolchain/core/protocol/server/TUI/pinned Rune/i18n/App-field/baseline doc/image changes; `05-VALIDATION.md`/bookkeeping files unchanged.
- Neutral paths/titles/IDs only; privacy grep over the five docs for personal-path/home-dir/tailnet/credential patterns returns no matches; no real session IDs or large private logs; DB path redacted as `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`; Story outputs under `<temp>/phase5-hist/` (temporary helper scripts removed).
- All five documents are <= 800 physical lines.

## Final Verification Record

**Current HEAD / working tree.** Branch `workspace-registry-v2`, HEAD `dae1c7f3ba` (`test(04): persist human verification items as UAT`), unchanged by Phase 5. Uncommitted 04-02 files `packages/desktop/features/workspace-registry/src/{state.rs,lib.rs,row_view.rs}` present and untouched; pre-existing modified planning files and untracked `.planning/debug/`, `04-02-PLAN.md`, `04-02-SUMMARY.md` preserved. Zero `git add`/`git commit`/`git checkout`/`git reset`/`git stash`.

**Phases 1–4 verified statuses.** `01-VERIFICATION.md` passed (8/8); `02-VERIFICATION.md` passed (8/8); `03-VERIFICATION.md` passed (7/7) after `03-REAL-HOST-GATE.md` §8; `04-VERIFICATION.md` passed (10/10) with deferred items in frontmatter.

**`04-UAT.md` remains `status: diagnosed`/unreconciled.** Tests 1–3 and 5 pass; Test 4 records issue G-04-4 (minor, gap `status: failed`) closed per `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F (synthetic-attendance caveat); Test 6 blocked/deferred (`blocked_by: other`) for Web/BootedDirty carryovers.

**Gate / reviews.** Phase 3 gate `03-REAL-HOST-GATE.md` remains `status: partial` / overall `human_needed` with §8 synthetic-attendance evidence and caveats. `03-REVIEW` IN-02 (`ScrollState` implicit bool/cell state, `03-REVIEW.md:55`) and IN-03 (`:61`) remain non-blocking carryovers. Open advisories: `04-REVIEW-DISPOSITION.md` WR-01..06, IN-01/IN-02/IN-04 open/non-blocking; IN-03 resolution attributed to `04-REVIEW.md:41` and `04-VERIFICATION.md`, not to the disposition row (which remains open/not in current review).

**Build/check outcomes.** Feature check exit 0; desktop check exit 0 (pre-existing warnings only); feature clippy `-D warnings` exit 0 no diagnostics; desktop build exit 0; guardrails `ok (14/14 passed in 26.2s)`; `web.ps1 -Check` exit 0 diagnostic (`web clock: 2086 files in 60 crates, clean`); no toolchain install.

**Model/Story outcomes.** `--list-stories` includes `Workspaces/Registry`, `Timeline/Rewind`, `Timeline/Fork`; four base HIST variants and key-script runs all exit 0 with trees written; observations recorded as Model/Story only.

**Audit results.** Registry isolation grep exit 1/empty; official HIST path `git diff` empty; no-test marker grep exit 1/empty; protected-path diff 0; baseline docs status empty; `packages/desktop` status only the three uncommitted 04-02 files; privacy grep over the five docs no matches; all five docs <= 800 lines.

- **Observed:** five Phase 5 documents written; current-tree build/check and Model/Story runs recorded; code audits recorded; Phase 1–4 verified statuses and carried real-host evidence referenced accurately.
- **Pending:** manual/human-attended real-host/visual acceptance and all HIST live rows; Web Phase 4 projection and attended browser acceptance; ACT-05 remainder; Inbox removal path; rapid stress; low-level focus/Toast/RTL/reduced-motion/UIA observations.
- **Blocked:** Web Windows/wasm `HostPlatform::current()` → Linux path-rejection limitation; `BootedDirty` early-edit timing; IN-03 late-growth auto-retry; repeated-remove/invalid-picker normal-UI paths (Story/code-audit only).
- **Deferred:** A8/MENT (`@` short paths), A10/UI-06 add-after-auto-open, UI-05 session waterline, REG-10 availability probe, orphan `expanded` key maintenance — `Not delivered (deferred)`.
- **Verdict:** Phase 5 documentation deliverables are complete; retained-scope acceptance remains partial/pending for unobserved manual/live items. No final retained-scope completion is claimed for unverified manual items and no evidence class was upgraded. No production implementation occurred.
- **Next steps:** conduct attended real-host/manual sessions for the pending/blocked checklist items, complete HIST live verification (including snapshot-enabled local Git file restore and non-Git limitation), and handle bookkeeping/close-out updates outside this executor's scope.

## Next Steps / Next Phase Readiness

- Orchestrator owns bookkeeping updates (`ROADMAP.md`, `REQUIREMENTS.md`, `STATE.md`) and verification; executor left all tracking files untouched.
- Remaining acceptance work is manual/live and tracked in `05-REAL-HOST-GATE.md`; no code change is pending from this plan. Deferred items remain out of the current round.

## Self-Check: PASSED

- All five planned artifacts exist on disk (`05-ACCEPTANCE-MATRIX.md`, `05-HIST-REGRESSION.md`, `05-EVIDENCE-ARCHIVE.md`, `05-REAL-HOST-GATE.md`, `05-01-SUMMARY.md`).
- `git status --porcelain -- packages/desktop` lists only the three pre-existing uncommitted 04-02 files; no Phase 5 source/bookkeeping/validation edits; zero git add/commit operations (`actuals.commits: 0`).
- Build/check commands passed as recorded; Model/Story probes ran with neutral outputs; privacy and line-count audits passed.
