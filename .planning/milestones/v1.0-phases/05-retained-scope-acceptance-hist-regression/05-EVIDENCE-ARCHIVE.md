---
phase: 05-retained-scope-acceptance-hist-regression
plan: 01
artifact: evidence-archive
status: partial
created: "2026-12-29"
---

# Phase 5: Separated Evidence Archive

Documentation/evidence archive for retained v2 scope acceptance. No production code, tests, Story files, Cargo manifests, i18n, or bookkeeping files were changed; all Phase 5 edits remain uncommitted (zero `git add`/`git commit`/`git checkout`/`git reset`/`git stash`).

## Working-Tree / HEAD Note

- **Branch / HEAD:** `workspace-registry-v2` at `dae1c7f3ba670f66c669869313d2edcb61e34e1d` (`dae1c7f3ba test(04): persist human verification items as UAT`).
- **Uncommitted 04-02 source baseline (preserved, untouched):** `packages/desktop/features/workspace-registry/src/{state.rs,lib.rs,row_view.rs}` (verified state in `04-VERIFICATION.md` and `03-REAL-HOST-GATE.md` §8).
- **Pre-existing planning changes preserved:** modified `.planning/*` artifacts and untracked `.planning/debug/`, `04-02-PLAN.md`, `04-02-SUMMARY.md`. Phase 5 wrote only the five Phase 5 documents (`05-ACCEPTANCE-MATRIX.md`, `05-HIST-REGRESSION.md`, `05-EVIDENCE-ARCHIVE.md`, `05-REAL-HOST-GATE.md`, `05-01-SUMMARY.md`).

## Evidence Classes (strictly separated; never upgraded)

1. **Model/Story** — headless fixtures (`persists() == false` for `Workspaces/Registry`). Not real-host persistence or live UI evidence.
2. **Build/check** — Cargo check/clippy/build, guardrails, `web.ps1 -Check` diagnostic. Not real-host behavior evidence.
3. **Code audit** — `file:line`, grep, diff/status audits. Not live UI evidence.
4. **Real-host** — dated host observations: attended/manual, or agent-driven **with the synthetic-attendance caveat** (`03-REAL-HOST-GATE.md` §4–§8, `04-UAT.md`, `04-02-SUMMARY.md`). Synthetic-attendance evidence is not manual/human-attended acceptance and is not Story/build evidence.

No automated tests exist or were added under `packages/desktop` (repository policy). Phase 5 performed no new attended real-host session; new real-host rows remain pending/blocked.

## §1 Model/Story Evidence (not real-host evidence)

- Registration command: `cd packages/desktop && cargo run -q -p opencode-desktop --offline -- --list-stories` → exit 0; output includes `"path": "Workspaces/Registry"`, `"path": "Timeline/Rewind"`, `"path": "Timeline/Fork"`.
- `Workspaces/Registry` variants (Empty, Lifecycle, Damaged document, No-op guard, Sorting/fold and scroll, Path boundaries, Status & time) are recorded in `03-REAL-HOST-GATE.md` §1 and `04-01-SUMMARY.md` Class 1; `persists() == false`; not re-run as new Phase 5 evidence.
- Phase 5 HIST/Registry Story runs recorded separately in `05-HIST-REGRESSION.md` "Model/Story Observations" using `--fixture apps/desktop/assets/fixture.json --playground "<story>" --variant "<variant>" --settle --at 1.0 --tree <temp>/phase5-hist/<name>.json` with neutral outputs:
  - `Timeline/Rewind` `Rewound` / `Message menu`: exit 0, trees written (toast `Reverted` + `Undo`, restored composer prompt, `Copy message` / `Fork from here` / `Undo` popup items).
  - `Timeline/Fork` `Dialog` / `Forked session`: exit 0, trees written (`Fork from message` dialog, full/session prompt rows, `Fix flaky reconnect in the event stream (fork #1)`).
  - Key-script runs (`u`, `d`, `z`, `o`, `f`) exit 0; no observable settled-tree delta over base variant.
- Model/Story observations never claim live clipboard/server/snapshot/theme/RTL/narrow/reduced-motion acceptance.

## §2 Build/Check Evidence (not real-host evidence)

Run from repo root with explicit `cd packages/desktop && ...` prefix on the current working tree (including uncommitted 04-02 files), 2026-12-29:

| Command | Outcome | Class |
|---|---|---|
| `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | Finished `dev` profile in 10.56s; exit 0 | Build/check |
| `cd packages/desktop && cargo check -p opencode-desktop --offline` | Finished `dev` profile in 10.32s; exit 0; pre-existing warnings only (session-view 1, opencode-plugin-runtime 1, opencode-feature-timeline-extras 2, opencode-desktop 16) | Build/check |
| `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | Finished in 1.73s; exit 0; no diagnostics | Build/check |
| `cd packages/desktop && cargo build -p opencode-desktop --offline` | Finished `dev` profile in 5.10s; exit 0 (pre-existing warnings only) | Build/check |
| `cd packages/desktop && pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 26.2s)`; exit 0 | Build/check |
| `cd packages/desktop && pwsh scripts/web.ps1 -Check` | exit 0; `opencode-web` check finished; `web clock: 2086 files in 60 crates, no std::time::Instant or SystemTime::now` | Build/check diagnostic only |

**Guardrails confirmation:** arch-check ok: 40 features, 32 crates, 6 `apps/desktop/src` root files, 93/94 effective App fields (56 direct, 11 wrappers -> 48 subfields), 0 cycles, 0 files >800 in desktop/features/crates, 0 `crate::*` wildcards; file-size: 8 pre-existing warnings, 0 errors, 0 over 1500; folder-shape 0 errors/warnings; dialog-size 0 errors; tables-check ok: 146 stories registered / 146 ordered, 83 commands, rune i18n 63 locales vs `en.json` (918 keys), plugin spec ok; plugin-props 0 errors (1272 ui calls, 1121 props tables); external-open 0; net-trust 0; engine-revision ok (ENGINE_REVISION 76, 146 input files); office-engine-revision ok (OFFICE_ENGINE_REVISION 15, 41 input files); cursor-allow 91 entries / 101 calls / 0 errors; text-clip 0 errors; private-strings 1632 files / 0 errors; motion-check ok (253 files scanned).

**Web toolchain/environment probe (facts only; no install/upgrade):** `wasm-bindgen --version` → `wasm-bindgen 0.2.129`; `Test-Path packages/desktop/target/web` → `True` (existing bundle LastWriteTime `2026/12/27 20:12:43`, predates IN-03 fix/Phase 4, not rebuilt). No toolchain or package was installed or upgraded. `web.ps1 -Check` is a build/check diagnostic only and does not establish a served-Web real-host pass.

## §3 Code Audit Summary

- Acceptance matrix mapping: `05-ACCEPTANCE-MATRIX.md` (retained scenarios A1–A7, A9, A11 fold/scroll, A12–A14, A-1) and HIST-01..05 code audit: `05-HIST-REGRESSION.md`.
- **Code baseline:** Phases 1–4 verified — `01-VERIFICATION.md` passed, `02-VERIFICATION.md` passed, `03-VERIFICATION.md` passed after `03-REAL-HOST-GATE.md` §8, `04-VERIFICATION.md` passed 10/10 with deferred items; uncommitted 04-02 files `state.rs`/`lib.rs`/`row_view.rs` are the verified code baseline. `04-UAT.md` remains `status: diagnosed`/unreconciled (Tests 1–3 and 5 pass; Test 4 issue G-04-4 closed per `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F; Test 6 blocked/deferred).
- **Registry isolation grep:** `rg -n -i 'rewind|fork_from|message_items|copyMessage|undoMessage|revertMessage|tx\.copy' packages/desktop/features/workspace-registry packages/desktop/apps/desktop/src/workspace/registry.rs packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` → exit 1, zero matches (no Registry coupling to HIST implementation).
- **Official HIST paths unmodified:** `git diff --name-only -- packages/desktop/features/history packages/desktop/crates/session-view packages/desktop/apps/desktop/src/session/timeline packages/desktop/apps/desktop/src/shell/menus/popup/context.rs packages/core/src/session/revert.ts packages/core/src/snapshot.ts packages/server/src/handlers/session.ts` → exit 0, empty list.
- **Touch-surface / scope diff audit:** `git status --porcelain -- packages/desktop` lists only `M packages/desktop/features/workspace-registry/src/lib.rs`, `M .../row_view.rs`, `M .../state.rs` (pre-existing uncommitted 04-02 files); `git status --porcelain -- docs/changes/20261225-workspace-registry-v2-remake` → empty; `git diff --name-only` over `packages/core`, `packages/protocol`, `packages/server`, `packages/desktop/crates`, `packages/desktop/Cargo.toml`, `packages/desktop/Cargo.lock`, `packages/desktop/apps/desktop/Cargo.toml`, `packages/desktop/features/history`, `packages/desktop/crates/session-view`, `packages/desktop/crates/opencode-i18n/locales`, `docs/changes/20261225-workspace-registry-v2-remake` → 0 files changed.
- **No-test audit:** `rg -n '#\[cfg\(test\)\]|#\[test\]' packages/desktop/features/workspace-registry packages/desktop/apps/desktop/src/workspace/registry.rs` → exit 1, no matches; guardrails arch-check reports zero automated tests.
- **Official HIST audit specifics:** see `05-HIST-REGRESSION.md` table (rewind menu/dispatch, copy completeness/guards/feedback nuance, fork boundary/restrictions, revert/Undo draft/focus, snapshot-enabled Git vs non-Git/non-snapshot limitation, failure/timeout rollback, in-progress disable, sub-session restrictions).
- **Open advisory warnings (non-blocking):** `04-REVIEW-DISPOSITION.md` keeps WR-01..06 and IN-01/IN-02/IN-04 open. IN-03 resolution is recorded in `04-REVIEW.md:41` and `04-VERIFICATION.md`; the disposition file's IN-03 row itself remains open/not in the current review (not cited as the resolution).
- **Phase 3 review carryovers:** `03-REVIEW.md` IN-02 (`ScrollState` implicit bool/cell state; heading at `03-REVIEW.md:55`; non-blocking) and IN-03 (one-shot restore boundary; heading at `03-REVIEW.md:61`; saved offset preserved but no late-growth auto-retry observed §8.3) remain listed as non-blocking carryovers unless a real defect is observed; none was observed in this Phase 5 docs-only pass.

## §4 Real-Host Evidence Status (never claim unobserved)

- **Carried gate:** `03-REAL-HOST-GATE.md` remains `status: partial`, overall `human_needed`. §4–§8 are real-host observations with the **synthetic-attendance caveat** (not manual/human-attended acceptance, not Story/build evidence). §8 summary:
  - §8.1 Web local + non-local NUL-key switching/mutations/reload on the existing served bundle (POSIX seeded docs; Windows/wasm path-rejection caveat remains).
  - §8.2 Native current-build SQLite full-exit/restart + two-key local/non-local scope isolation (exit 0, byte-identical no-change rows).
  - §8.3 IN-03 late-content growth: saved `scrollTop:420` preserved byte-identically, 45 rows at 0.228 s, no automatic retry.
  - §8.4 ACT-04 removal reachability via official search/open with official session/project row hashes unchanged; Inbox path not separately exercised.
  - §8.5 cross-reference of `04-UAT.md` Tests 4–5 and `04-02-SUMMARY.md` (`focus02`) for theme/high-contrast, RTL/LTR, widths 136/200/248/640 pt, narrow 740/1000, reduced-motion static ring, a11y/UIA/focus.
- **Phase 4 UAT status:** `04-UAT.md` remains `status: diagnosed`/unreconciled — Tests 1–3 and 5 pass; Test 4 records issue G-04-4 (minor) with gap `status: failed`, whose closure is recorded in `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F (synthetic-attendance caveat); Test 6 is blocked/deferred (`blocked_by: other`) for Web/BootedDirty carryovers. `04-02-SUMMARY.md` Cases A–F pass with the synthetic-attendance caveat.
- **Pending/blocked list:** Web Windows/wasm `HostPlatform::current()` → Linux path-rejection limitation and attended browser acceptance; Web Phase 4 projection; `BootedDirty` early-edit timing; IN-03 late-growth auto-retry; repeated-remove/invalid-picker via UI (Story/code-audit only); low-level dialog focus-return/outside-click/Toast/RTL-dialog/reduced-motion scroll; workspace header UIA; Inbox removal path; ACT-05 remainder; rapid stale-callback stress; manual visual attendance; and HIST live rows (`05-HIST-REGRESSION.md`).
- **Phase 5 new real-host sessions:** none. All new real-host rows remain pending/blocked; no real-host pass is claimed for unobserved items.
- Continuation gate details/checklists: `05-REAL-HOST-GATE.md`.

## §5 Deferred Record

No new deferred items were added in Phase 5.

| Item | Requirement(s) | Status | Reference |
|---|---|---|---|
| `@` reference short paths (A8) | MENT-01..08, `REQ-file-mention-short-path` | Not delivered (deferred) | `REQUIREMENTS.md:109-119`; `STATE.md` Deferred Items |
| Add-after-auto-open (A10) | UI-06, `REQ-add-open-auto-flow`, `REQ-add-open-state-machine` | Not delivered (deferred) | `REQUIREMENTS.md:121-125`; `STATE.md` Deferred Items |
| Session waterline (A11 part) | UI-05 | Not delivered (deferred) | `REQUIREMENTS.md:127-129`; `STATE.md` Deferred Items |
| Directory availability probe / unavailable state (A11 part) | REG-10 | Not delivered (deferred) | `REQUIREMENTS.md:131-133`; `STATE.md` Deferred Items |
| Orphan `expanded` key cleanup/maintenance | ADR maintenance note | Not delivered (deferred) | `REQUIREMENTS.md:135-137`; `STATE.md` Deferred Items |

## §6 Privacy / Hygiene and Scope Audit

- **Files written by this plan:** only the five Phase 5 documents in `.planning/phases/05-retained-scope-acceptance-hist-regression/` (`05-ACCEPTANCE-MATRIX.md`, `05-HIST-REGRESSION.md`, `05-EVIDENCE-ARCHIVE.md`, `05-REAL-HOST-GATE.md`, `05-01-SUMMARY.md`). `05-VALIDATION.md`, `ROADMAP.md`, `REQUIREMENTS.md`, `STATE.md`, Phase 1–4 artifacts, source, Story, tests, Cargo, baseline docs/images were not modified by Phase 5.
- **Pre-existing working-tree changes preserved:** the three uncommitted 04-02 source files and pre-existing planning edits/untracked files remain untouched and uncommitted; zero git staging/commit/checkout/reset/stash ran.
- **Baseline documents/images:** `docs/changes/20261225-workspace-registry-v2-remake/` status empty; `requirement-v2.md`, `requirement.md`, and reference images including `undo-and-copy.png` unmodified.
- **Line counts:** every Phase 5 document is <= 800 physical lines (measured with PowerShell `Get-Content` line count in the final audit; see `05-01-SUMMARY.md` self-check).
- **Neutral paths/privacy:** documents use neutral paths/titles/IDs only (`D:/work/alpha`, `/work/alpha`, `D:\rune-verify\scratch`, `folder-a`/`folder-b`, `scroll-01`…, `<temp>/...`, redacted DB path `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`); privacy grep over the five documents for personal-path/hostname/credential patterns returns no matches.
- **Build/guardrails hygiene:** guardrails private-strings 0 errors; arch-check 0 files >800 in desktop/features/crates; zero automated tests; no new dependencies/Cargo/core/protocol/server/TUI/pinned Rune/i18n/App fields.
