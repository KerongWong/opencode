---
phase: 04-session-projection-status-relative-time
plan: 02
subsystem: ui
gap_ids:
  - G-04-4
tags:
  - rust
  - rune
  - desktop
  - workspace-registry
  - focus
  - gap-closure
requires:
  - phase: 04-session-projection-status-relative-time
    provides: Session projection, status, relative time, focus restore baseline, and UAT G-04-4 diagnosis
provides:
  - Feature-owned explicit SessionFocusRestore state machine tracking focused session-row identity across frames on per-scope ScopeState and restoring focus after row removal/collapse to owning visible workspace header, fallback visible header, or empty-state Add
  - Post-removal commit-time focus-loss handling via session-row on_focus_change plus bounded keyed-wake follow-ups on poll now: f64, with guards for dialogs/menus/non-Registry popups/user input/scope switch/mode disable
  - Separated build/check, code-audit, model/Story-untouched, and real-host evidence for G-04-4 closure (all edits left uncommitted per project git rule)
affects:
  - 05-retained-scope-acceptance-hist-regression
tech-stack:
  added: []
  patterns:
    - Explicit SessionFocusRestore enum (Idle/Tracking/PendingRestore) + FocusFrame/SessionFocusEvent + SessionFocusEffect transition step on feature ScopeState
    - Session-row on_focus_change reports focus loss at commit time; poll and keyed wake follow-ups verify/complete bounded restoration
    - Poll logical now: f64 drives all deadlines; single runtime-unique WakeKey; wake cancelled on completion/timeout/cancel/scope-switch/disable
key-files:
  created:
    - .planning/phases/04-session-projection-status-relative-time/04-02-SUMMARY.md
  modified:
    - packages/desktop/features/workspace-registry/src/state.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/features/workspace-registry/src/row_view.rs
key-decisions:
  - "ScopeState owns one explicit SessionFocusRestore enum (Idle / Tracking / PendingRestore) stepped by session_focus_step returning SessionFocusEffect Focus/Wake directives; no new App fields, bool-soup, or StateSlots schema changes."
  - "Focus restoration runs after row removal at commit time via each session row's on_focus_change(false) handler (row_focus_lost) plus per-frame poll, so it follows INGEST_STREAM SessionStore removal instead of only checking before drain at INGEST_HYDRATE."
  - "Restoration is bounded to 1.5s with immediate first ask and keyed follow-ups at ~0.12s/0.35s/0.80s/1.5s (at most 4 asks); single keyed WakeKey is cancelled on landing, timeout, cancel, scope switch, or mode disable; no idle timers."
  - "Target precedence is owning visible workspace header, else first/fallback visible workspace header, else registry-add-folder-empty only when no visible headers exist; registry-add-folder-row is never targeted."
  - "Framework/official transient positions (None, registry row fallback inside sidebar, prompt within 0.6s early settle window) can be overridden; dialog/menu non-closed, popup/non-sidebar focus, poll-frame user input, and scope/disable cancel immediately."
  - "RowLost arming ignores same-frame input_waiting so an official fold/action collapse that keeps row focus can still restore to the owning header; pending polls still cancel on user input so real subsequent keyboard/pointer focus is respected."
  - "All edits intentionally left uncommitted: zero git add/commit operations per global AGENTS.md; SUMMARY lists changed files and actuals.commits: 0."
actuals:
  tokens: 6492
  tasks: 2
  commits: 0
requirements-completed:
  - STAT-07
  - X-02
coverage:
  - id: G-04-4-code
    description: "Explicit feature-local SessionFocusRestore state machine and post-removal commit/poll restoration replacing stateless pre-ingest restore_focus (state.rs, lib.rs, row_view.rs)"
    requirement: STAT-07
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline"
        status: pass
      - kind: other
        ref: "cd packages/desktop && pwsh scripts/guardrails.ps1 (14/14 passed)"
        status: pass
      - kind: other
        ref: "cd packages/desktop && pwsh scripts/web.ps1 -Check (web clock: 2086 files in 60 crates, no std::time::Instant or SystemTime::now)"
        status: pass
    human_judgment: false
    rationale: "Feature-level state machine and guards are code-audited and compile/clippy/guardrails clean; no automated tests added under packages/desktop."
  - id: G-04-4-real-host
    description: "Real native host uncovered-window verification for G-04-4: Case A unopened deletion, Case B active-open deletion, owner collapse, dialog/menu guard, user-intent non-steal, and Test 4 regression smoke"
    requirement: X-02
    verification:
      - kind: manual_procedural
        ref: "Isolated native desktop build (packages/desktop/target/debug/opencode-desktop.exe --live) with isolated sidecar/local fixture dirs and OS-verified uncovered foreground window; reports focus02-final-group1-report.json, focus02-final-case-b-report.json, focus02-collapse-front-report.json, focus02-uia-report.json; screenshots focus02-final-case-a-header-4s.png, focus02-final-case-b-header-4s.png, focus02-final-row-focus-ring.png"
        status: pass
    human_judgment: true
    rationale: "Agent-driven synthetic-attendance real-host observation with zero app input during observation windows; no manual human hand attendance is claimed."
duration: ~100 min
completed: 2026-12-29
started: 2026-12-28T22:45:00+08:00
finished: 2026-12-29T00:30:00+08:00
plan_head_before: dae1c7f3ba670f66c669869313d2edcb61e34e1d
plan_head_after: dae1c7f3ba670f66c669869313d2edcb61e34e1d
status: complete
---

# Phase 4 Plan 2: G-04-4 Focus Restoration Summary

**Focused session rows now restore focus through a feature-owned explicit state machine that observes row removal at commit time, overrides Rune sibling fallback and official tab-switch prompt focus within a bounded logical-clock window, lands on the owning visible workspace header (or fallback header / empty Add), and never steals from dialogs, menus, or subsequent user focus.**

## Performance

- **Duration:** ~100 min (execution, local builds, and real-host verification)
- **Started:** 2026-12-28T22:45:00+08:00 (approx.)
- **Completed:** 2026-12-29T00:30:00+08:00
- **Tasks:** 2/2 completed
- **Files modified:** 3 source files + this SUMMARY (all uncommitted)

## Accomplishments

- **Task 1 (G-04-4 core):** Replaced stateless pre-ingest `restore_focus` with an explicit `SessionFocusRestore` state machine on per-scope `ScopeState` (`state.rs:151-384`): `Idle`, `Tracking { dir_key, row_elem_key }`, and `PendingRestore { dir_key, row_elem_key, started_at, last_asked_at, asks }`, stepped by `session_focus_step` returning `SessionFocusEffect` focus/wake directives. Session rows report focus loss at commit time via `.on_focus_change` (`row_view.rs:111`), `poll_focus_restore` steps the machine each frame (`row_view.rs:205`), and effects are applied through `Tx::focus`/`wake_at_key`/`cancel_wake` (`row_view.rs:185`). Target precedence is owning visible header -> first visible header -> `registry-add-folder-empty` only when no visible headers exist (`state.rs:199`); never `registry-add-folder-row`. Bounded 1.5s window with immediate ask and keyed follow-ups (`state.rs:144,210-312`), cancelled on landing, timeout, dialog/menu non-closed, non-passive focus, user input, scope switch (`lib.rs:419-429`), or mode disable (`lib.rs:339-355`). Also preserved disabled-mode zero storage reads/writes and existing poll responsibilities.
- **Task 2 (verification, audit, SUMMARY):** Ran feature/desktop checks, feature clippy `-D warnings`, desktop build, guardrails 14/14, and `web.ps1 -Check`; audited all G-04-4 `missing` items and Test 4 regressions with file:line citations; ran real-native-host focus verification on an isolated, OS-verified uncovered foreground window (zero app input during observation windows); recorded honest separated evidence below. All changes left uncommitted (zero git add/commit).

## Deviances / Adjustments

- **RowLost input nuance:** `row_lost_transition` arms restoration with `honor_input: false` (`state.rs:346-363`, `arm_pending` `honor_input` flag at `state.rs:241-259`) so an official fold/action collapse dispatched while a row was focused (and where the same frame is flagged as input) still restores to the owning header. Pending polls still cancel on `frame.user_input` (`state.rs:277`), preserving user-intent non-steal.
- **Real-host window geometry:** An unrelated visible desktop window (`SpeedBall`) overlapped a wide 1360px test window; the isolated test window was sized to 960x860 at (25,24) so the OS Z-order walk confirmed `overlappers_above: []` before/after observation windows. This is a verification-harness detail, not a product change.
- No source changes outside `state.rs`, `lib.rs`, `row_view.rs`, plus this SUMMARY. No automated tests, deps, Cargo, i18n, App fields, adapter, official tab/Rune, or `sessions.rs` changes.

## Files Changed (uncommitted; zero git add/commit)

- `packages/desktop/features/workspace-registry/src/state.rs` (717 raw physical lines) — added `focus_restore`, `focus_clock`, `focus_user_input` to `ScopeState` (`:64-88`), explicit `SessionFocusRestore`/`FocusFrame`/`SessionFocusEvent`/`WakeDirective`/`SessionFocusEffect` types and `session_focus_step` transition logic (`:144-384`).
- `packages/desktop/features/workspace-registry/src/lib.rs` (552 lines) — `poll` now takes `now: f64` and calls `poll_focus_restore` (`:446`); disable cleanup resets focus state/cancels wake (`:339-355`); scope-switch reset/cancel for all scopes (`:419-429`).
- `packages/desktop/features/workspace-registry/src/row_view.rs` (312 lines) — session row `.on_focus_change` loss handler (`:111`), `rendered_session_owner`/`visible_directory_keys` (`:148-183`), focus effect applier (`:185-203`), `poll_focus_restore` (`:205-256`), `row_focus_lost` (`:258-312`), unique `SESSION_FOCUS_WAKE_KEY` (`:25`).
- `.planning/phases/04-session-projection-status-relative-time/04-02-SUMMARY.md` — this record.

## Evidence — Class 1: Build/Check (not real-host evidence)

All commands run from `packages/desktop`:

| Command | Outcome |
|---|---|
| `cargo check -p opencode-feature-workspace-registry --offline` | Finished `dev` profile, exit 0 |
| `cargo check -p opencode-desktop --offline` | Finished `dev` profile, exit 0 (pre-existing warnings only) |
| `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | Finished, exit 0, no diagnostics |
| `cargo build -p opencode-desktop --offline` | Finished `dev` profile, exit 0 (binary rebuilt for live verification) |
| `pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 34.0s)`, exit 0; arch-check: 40 features, 32 crates, 6 root files, 93/94 effective App fields, 0 cycles, 0 files >800 in desktop/features/crates, 0 wildcards; file-size over-800: 8 pre-existing warnings / 0 errors; private-strings errors 0; motion-check ok |
| `pwsh scripts/web.ps1 -Check` | exit 0; `opencode-web` check finished; `web clock: 2086 files in 60 crates, no std::time::Instant or SystemTime::now`; no toolchain install/upgrade |

## Evidence — Class 2: Code Audit / G-04-4 `missing` Mapping (file:line)

| G-04-4 missing property / requirement | Implementation | Audit result |
|---|---|---|
| Track focused session-row identity across frames in feature-owned state; explicit enum, no App fields; cleared on scope switch/disable | `ScopeState` fields `focus_restore`/`focus_clock`/`focus_user_input` (`state.rs:64-66,86-88`); enum `SessionFocusRestore::{Idle,Tracking,PendingRestore}` (`state.rs:151-155`); tracking established from exact rendered session row in `poll_transition` (`state.rs:306-333`) and `row_lost_transition` (`state.rs:344-363`); reset in `clear_disabled_state` (`lib.rs:339-355`) and scope-change branch (`lib.rs:419-429`); no new App fields (guardrails 93/94) | Present and wired |
| Focus lands on/remains owning visible workspace header, else fallback visible header, else `registry-add-folder-empty` only when no visible headers; never `registry-add-folder-row`; covers Case A sibling fallback and Case B prompt after tab switch | `restored_target` (`state.rs:199-208`) checks owning `dir_key` in `visible_keys` -> `workspace_header_key`, else first visible key -> header, else `registry-add-folder-empty`; `arm_pending`/`pending_poll` apply `tx.focus(target, tx.focus_visible())` via `apply_focus_effect` (`row_view.rs:185-203`); Case A/B tests below observe owning `registry-row-workspace:<owner>` (never sibling row or prompt) | Present; verified live (Cases A/B) |
| Run/re-assert after row-removal commit (not only pre-ingest at INGEST_HYDRATE); overrides Rune `focus_fallback` and official `prompt` focus; bounded no endless retries/wake loop; uses `poll` `now: f64`, not `std::time` | Commit-time session-row `.on_focus_change` loss hook (`row_view.rs:111`) invokes `row_focus_lost` (`row_view.rs:258-312`) which arms/asks during the removal commit; `poll_focus_restore` (`row_view.rs:205-256`) called from `poll` (`lib.rs:446`) with `now`; bounded 1.5s window (`state.rs:144`), immediate ask + follow-ups at +0.12/+0.35/+0.80/+1.5s (`next_check_at` `state.rs:210-212`, `pending_poll` `state.rs:261-304`), max 4 asks; single `WakeKey` `SESSION_FOCUS_WAKE_KEY` (`row_view.rs:25`) armed/cancelled via `WakeDirective` (`row_view.rs:197-202`); no `std::time::Instant`/`SystemTime::now` (web-clock clean); no idle polling when `Idle`/`Tracking` | Present; verified live (Case A 368ms, Case B 378ms header) |
| Cancel on dialog/menu open, non-Registry popup/menu, hidden/unmounted targets, user keyboard/pointer/focus actions; only fire for tracked focused row disappearing | `poll_transition`/`row_lost_transition` check `dialog_closed && menu_closed` (`state.rs:306-310,344-348`); `passive_position` (`state.rs:216-223`) limits overridable positions (None, registry `registry-row-*` fallback inside sidebar, `prompt` only within 0.6s early settle); `frame.user_input` cancels pending polls (`state.rs:277`) and `honor_input` cancels poll arming (`state.rs:245`); non-sidebar/non-passive focus cancels; scope mismatch ignored in `row_focus_lost` (`row_view.rs:264-267`) and enabled=false skips; target keys only chosen from visible headers/empty Add (`state.rs:199-208`); no callback for unmounted focus target | Present; verified live (Case D/E; collapse/popup focus behavior) |
| Preserve passing Test 4 / Test 1-3 behaviors: role=button 2pt ring, official open_session click/Enter/Space without duplicate sessions/tabs, non-interactive no-session row, Arrow/Home/End order + scroll_into_view, a11y_hidden status slot, label/description, semantic tokens, per-scope projection, line caps | Row rendering/a11y/open unchanged (`row_view.rs:74-132`: `role("button")` `:85`, `append_control_description(age)` `:87`, `press_on_return()` `:89`, `focus_inset(p)` `:97`, `open_session` `:106`, `a11y_hidden()` `:121`); only added `.on_focus_change` (`:111`); `focus_order`/`on_row_key` in `view.rs` untouched; `sessions.rs` byte-unchanged (789 lines); no i18n/deps/App/Cargo/Rune changes; all touched files <=800 lines (`state.rs` 717, `lib.rs` 552, `row_view.rs` 312) | Present; verified live (Case F) |

Threat model checks: T-04-08 guarded by tracked-row-only arming, passive allowlist, dialog/menu/user-input/scope/disable cancellation and landed verification; T-04-09 guarded by single `WakeKey`, hard 1.5s window, max 4 asks, cancel on every exit path; T-04-10 guarded by neutral fixture paths/IDs and separated evidence classes; T-04-SC no packages/deps/toolchain installs.

## Evidence — Class 3: Real-Host Evidence (agent-driven real native host, synthetic-attendance caveat)

- **Class/caveat:** Real native host (`packages/desktop/target/debug/opencode-desktop.exe --live`) launched with isolated `RUNE_DIRS_ROOT`/XDG dirs and an isolated local sidecar (port 18831); neutral fixture directories `D:/rune-verify/focus02/dirs/{alpha,beta,gamma,...}` and neutral session IDs (`ses_f02_*`). Agent-driven synthetic input/setup; not manual human-attended observation. Observation windows used zero app pointer/keyboard events; read-only inspect `tree` and external `PrintWindow` screenshots only. App closed normally via quota/quit path (exit 0); isolated sidecar and bridge stopped; scratch helper scripts cleaned.
- **Uncovered-window verification facts:** Window moved via Win32 `MoveWindow` to (25,24) 960x860; `SetForegroundWindow`/`BringWindowToTop` after `VK_F24` unlock; OS Z-order walk (visible non-cloaked windows overlapping >64px above app) returned `overlappers_above: []` before and after observation windows; `GetForegroundWindow() == main_hwnd` true; OS cursor parked outside sidebar. (A wider 1360px window previously overlapped an unrelated `SpeedBall` window; test window size was narrowed to keep OS-verified coverage clear.)
- **Evidence files outside repo:** `<temp>/opencode/focus02/focus02-final-group1-report.json`, `focus02-final-case-b-report.json`, `focus02-collapse-front-report.json`, `focus02-uia-report.json`, and `evidence/focus02-final-case-a-header-4s.png`, `evidence/focus02-final-case-b-header-4s.png`, `evidence/focus02-final-row-focus-ring.png` (temporary helper scripts removed; no personal paths/credentials recorded).

| Sub-check | Observed result | Status |
|---|---|---|
| **a. Unopened focused row deleted (Case A)** | Alpha expanded with 4+ root rows; keyboard ArrowDown from Alpha header landed on `registry-row-session:...:ses_f02_fin_ca2` (`walk: [alpha header, fin_ca3, fin_ca2]`). Before delete: focused target row, row mounted, `fg_matches: true`, `overlappers_above: []`. After HTTP DELETE with zero app input: transition at **368.2 ms** to owning `registry-row-workspace:D:/rune-verify/focus02/dirs/alpha` with row unmounted; still that header at **4.0 s**; overlappers `[]`; screenshot `focus02-final-case-a-header-4s.png` captured. No sibling row/prompt final focus. | **pass** |
| **b. Active-open session row deleted (Case B)** | Created `ses_f02_final_cb`, tapped row -> open tab `registry-row-open-tab:ses_f02_final_cb` appeared with active fill `#00000014`; focused row via keyboard ArrowDown from Alpha header. Before delete: focused row mounted, `fg_matches: true`, `overlappers_above: []`. After HTTP DELETE zero input: at **378.1 ms** focused owning Alpha header, row unmounted, active tab removed; still owning Alpha header at **4.0 s**; overlappers `[]`; screenshot `focus02-final-case-b-header-4s.png` captured. Never settled on prompt or sibling row. | **pass** |
| **c. Owner workspace collapse while session row focused** | Three independent triggers: pointer tap on owning header while row focused, keyboard `ArrowUp` to header then `Enter` fold, and inspect official `action` click/fold while row focused (focused before: `ses_f02_fin_cc` row; action dispatched). All observed final focus `registry-row-workspace:D:/rune-verify/focus02/dirs/alpha` (owning visible header), expanded false. | **pass** |
| **d. Dialog/menu/no-steal guard** | Menu: focused row `ses_f02_fin_dmenu`, opened Registry menu (focus `popup-menu`), deleted row via API; at 1.4s menu still open, focus still `popup-menu`, row gone. Dialog: opened Beta Rename dialog (focus `input`, dialog present), created/deleted a Beta row via API; at 1.2s dialog still present, focus still `input`, row gone. Escape closed cleanly. | **pass** |
| **e. Non-target user focus respected** | After row deletion restored owning Alpha header at ~400ms, explicit real `ArrowUp` moved focus to `registry-row-session:...beta:ses_f02_beta01` and it stayed there 1.5s (not yanked back). Separate prompt test: after restore to Alpha header at ~400ms, explicit pointer tap on `prompt` focused `prompt` and it stayed there 1.5s. | **pass** |
| **f. Regression smoke** | `ArrowDown` chain from Beta header matched order: Beta header -> beta02 row -> beta01 row -> Alpha header -> Gamma header -> Sub header; `Home` = draft open tab, `End` = Sub header. Empty Sub row rendered `registry-empty-...` wrapper + text element `还没有会话` (`role=text`, `focusable=false`, 0 session rows, skipped by ArrowDown). Enter on focused row `ses_f02_fin_open` opened session via official flow: server session count `[50, 50]`, open tabs `[4, 5]` (no duplicate session/tab); row `role=button`, `focusable=true`, label `Final Enter Open`, non-empty age description; status slot non-focusable. Inspect a11y: 22 session buttons; UIA `uia_bad_rows: 0`, `uia_status_or_progressbar_leaks: 0`. Focus-ring screenshot `focus02-final-row-focus-ring.png` captured (row markup/`focus_inset(p)` unchanged from prior verified 2pt ring). | **pass** |

## Evidence — Class 4: Model/Story

Not touched in this plan — no new Story/fixture claims. Story `Workspaces/Registry` code and previous Phase 4 Story evidence remain unchanged from `04-01-SUMMARY.md`.

## Constraints & Hygiene Audit

- Touched Rust files only: `packages/desktop/features/workspace-registry/src/state.rs` (717 lines), `lib.rs` (552 lines), `row_view.rs` (312 lines); all <=800 raw physical lines. `sessions.rs` (789 lines) byte-unchanged. No `view.rs`, `actions.rs`, `host.rs`, adapter (`apps/desktop`), official tab/question, Rune, locale, Cargo, or dependency changes.
- No `#[test]`, `#[cfg(test)]`, test files/mocks/fixtures added; guardrails arch-check confirms zero automated tests. No new `App` fields (93/94 effective); no new i18n keys (918 en keys unchanged); no new deps/toolchain installs. No `std::time::Instant`/`SystemTime::now` introduced (`web.ps1 -Check` clean).
- Pre-existing working-tree modifications (`.planning/STATE.md`, `.planning/state.json`, `.planning/phases/.../04-UAT.md`) and untracked `.planning/debug/` + `04-02-PLAN.md` were left untouched; `04-UAT.md` gap reconciliation left to `/gsd-verify-work 04`.
- **Git rule:** Zero `git add`/`git commit`/`git checkout`/`git reset`/`git stash` operations performed. All three source edits and this SUMMARY are uncommitted (`actuals.commits: 0`; HEAD unchanged at `dae1c7f3ba670f66c669869313d2edcb61e34e1d`).
- `04-02-SUMMARY.md` created as the only new repo file; temporary helper scripts outside the repo were cleaned up; evidence reports/screenshots remain outside the repo under the approved temp directory.

## Known Stubs / Threat Flags

None — no stubs or new security-relevant surface introduced.

## Self-Check: PASSED

- Planned artifacts exist on disk: `state.rs`, `lib.rs`, `row_view.rs`, and `04-02-SUMMARY.md`.
- Changes are confined to the planned source files; `git diff --name-only -- packages/desktop` lists exactly those three Rust files; zero commit/staging operations were run.
- Feature check, desktop check, feature clippy `-D warnings`, desktop build, guardrails 14/14, and `web.ps1 -Check` all passed; real-host evidence recorded honestly with synthetic-attendance caveat.
