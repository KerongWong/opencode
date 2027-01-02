---
phase: 12-owner
plan: "05"
subsystem: desktop-workspace-registry
tags: [acceptance, real-host, synthetic-attendance, gates, guardrails, scope-isolation, zero-change, evidence-discipline]
requires:
  - phase: 12
    plan: "01"
    provides: "Frozen Phase 12 feature/adapter source (write-skip, mismatch gates)"
  - phase: 12
    plan: "03"
    provides: "Clean binary SHA-256 a25fac7d... (evl01-result.txt) and restored adapter"
  - phase: 12
    plan: "04"
    provides: "EVL-02 Web Phase 4 blockers and EVL-03 HostPlatform probe observed=true (a25fac7d...)"
provides:
  - ".planning/phases/12-owner/12-REAL-HOST-ACCEPTANCE.md: dated ACC-01 native smoke + ACC-05 agent-run [Real-host — synthetic-attendance] acceptance bound to final clean binary SHA-256 a25fac7d..."
  - "T/p12-verify/{final-source.sha256,final-build-info.txt,final-gates.txt,real-host-result.txt,p12-realhost-run.json,p12-baseline.txt,p12-baseline-value.bin} (temp evidence; cleaned in 12-07)"
affects: [12-06, 12-07, ACC-01, ACC-05]

actuals:
  tokens: 52000
  basis: touched
  tasks: 2
  commits: 0

tech-stack:
  added: []
  patterns:
    - "Final-source manifest freeze (29 files) + clean rebuild SHA comparison (no build skew) + full ACC-01 static/guardrail/manual-untracked/hygiene/privacy gate set on frozen source"
    - "Isolated two-server real-host sandbox under T/p12-realhost-*: local scratch opencode serve behind auth-injecting proxy + distinct neighbor HTTP opencode serve added via server list and selected on Home; ≥5s settle, official quit exit 0, offline read-only SQLite value SHA-256 + updated_at comparison per window"
    - "Evidence honesty: [Real-host — synthetic-attendance] only; unreachable rows (repeat remove, duplicate Add, auto-lift, 999.7/999.14 real-host, HIST live) stay not_observed/pending; human rows stay pending (manual/human-attended)"

key-files:
  created:
    - .planning/phases/12-owner/12-REAL-HOST-ACCEPTANCE.md
  modified: []

key-decisions:
  - "Final clean rebuild reproduced the 12-03 clean SHA a25fac7d... (build_skew=false); no EVL-03 probe re-run and no 12-EVL-HOSTPLATFORM.md update needed"
  - "Scope isolation established with a real distinct neighbor opencode serve selected from Home (server list seeded and active scope switching observed): local key workspace-registry.v1 vs 44-byte NUL key <scope>\\0workspace-registry.v1 (NUL at position 23); independent writes verified both directions with no cross-scope writes"
  - "Zero-change matrix: 0-orphan cleanup, unchanged rename, Remove Cancel, unavailable header click, Waterline Show more, mode-off all observed with value SHA-256 + updated_at unchanged; unavailable probe flip observed as available-after-directory-create fold persistence; repeat remove, duplicate visible Add, auto-lift honestly not_observed"
  - "Identity invariants on official open + ACT-05 quick-new attempt: existing project rows' worktree/vcs/name/icon/time_archived/time_initialized unchanged; one row's time_active changed on official open (allowed); one new project row from quick-new draft"
  - "Backlog 999.7/999.14 real-host attempts and HIST-01..05 live attempt stay not_observed/pending; no hist-live-observed.flag written; Web localStorage reload blocked/pending by EVL-02"

patterns-established:
  - "Per-window isolated acceptance protocol: fresh baseline seed + original value backup + ≥4s settle + official quit exit 0 + offline read-only SQLite value SHA-256 + updated_at comparison paired with code write-gate evidence"
  - "macOS platform adaptation: bash scripts/guardrails.sh 14/14, cargo check wasm32, bun scripts/web-clock.ts clock marker; pwsh absent and never claimed"

requirements-completed: [ACC-01, ACC-05]

coverage:
  - id: D1
    description: "Final clean binary rebuild (SHA a25fac7d..., no build skew), 29-file final-source manifest, and full ACC-01 static/guardrail/manual-untracked/hygiene/privacy gates on the frozen tree"
    requirement: ACC-01
    verification:
      - kind: other
        ref: "Task 1 automated verify TASK1-VERIFY-OK (final-build-info/final-source/final-gates files; shasum -c 29/29; cargo build/check feature+desktop; clippy -D warnings; wasm check; web-clock marker; guardrails 14/14; manual untracked OK; line caps; forbid unsafe; hygiene diffs empty; untracked add_open.rs+maintenance.rs; privacy exit 1; staged empty; HEAD 1d67a967...)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Dated 12-REAL-HOST-ACCEPTANCE.md: ACC-01 native smoke (rows, Show more, unavailable row/menu, ordinary remove leaves orphan + maintenance reachable, SQL parse) and ACC-05 agent-run synthetic-attendance rows (SQLite exit/restart, scope isolation, zero-change matrix, mode-off/identity, backlog/HIST honest not_observed/pending, human pending boundary, 10-item probe accounting)"
    requirement: ACC-05
    verification:
      - kind: other
        ref: "Task 2 automated verify TASK2-VERIFY-OK (required tokens and heading terms; clean binary SHA in record; real-host-result binary_sha256/sandbox_removed=true/human_rows=pending; 0 p12-realhost-* dirs; privacy clean; staged empty; HEAD 1d67a967...; final-source manifest matches)"
        status: pass
    human_judgment: false
duration: 20min
completed: 2027-01-02
status: complete
---

# Phase 12 Plan 05: Final Clean Build, ACC-01 Gates and Real-Host Acceptance Summary

**Final clean binary (`a25fac7d...`, no build-skew) rebuilt from the frozen Phase 12 tree, all ACC-01 static/guardrail/hygiene gates pass, and the isolated agent-run `[Real-host — synthetic-attendance]` ACC-05 acceptance is recorded with honest not_observed/pending rows and human rows left `pending (manual/human-attended)` — zero source edits, `commits: 0`.**

## Performance

- **Duration:** ~20 min
- **Tasks:** 2/2
- **Files created:** 1 (`.planning/phases/12-owner/12-REAL-HOST-ACCEPTANCE.md`)
- **Source files modified:** 0
- **Commits:** 0 (per project AGENTS.md: no `git add`/`git commit`; HEAD unchanged at `1d67a967cb51bc663fc967067221d5e117628f5b`)

## Accomplishments

- **Task 1 — final source freeze + clean rebuild + ACC-01 gates:** wrote `T/p12-verify/final-source.sha256` (29 files: all `features/workspace-registry/src/*.rs` incl. `add_open.rs`/`maintenance.rs`, adapter `registry.rs`/`probe.rs`, Story files, i18n en/zh, feature/Cargo manifests/lock). `cargo build -p opencode-desktop --offline` reproduced clean binary SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` (equals 12-03 clean SHA `a25fac7d...`; `build_skew=false`), recorded in `T/p12-verify/final-build-info.txt`. Every gate passed and is logged in `T/p12-verify/final-gates.txt`; Task 1 verify `TASK1-VERIFY-OK`.
- **Task 2 — isolated real-host acceptance + dated record:** authored and ran `T/p12-verify/run_p12_real_host.mjs` in a fresh `T/p12-realhost-<timestamp>` sandbox (removed after run) with local scratch `opencode serve` (auth-injecting proxy) and a distinct neighbor HTTP `opencode serve`; produced `T/p12-verify/real-host-result.txt` and `T/p12-verify/p12-realhost-run.json`, and wrote `.planning/phases/12-owner/12-REAL-HOST-ACCEPTANCE.md`; Task 2 verify `TASK2-VERIFY-OK`.

## [Build/check]

Run from `packages/desktop` cwd (macOS; `pwsh` absent and never claimed):

| Gate | Result |
|---|---|
| `cargo build -p opencode-desktop --offline` | exit 0; binary SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` (`final_binary_sha256`; `build_skew=false`) |
| `cargo check -p opencode-feature-workspace-registry --offline` | exit 0 |
| `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | exit 0 |
| `cargo check -p opencode-desktop --offline` | exit 0 (pre-existing warnings only) |
| `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` | exit 0 |
| `bun scripts/web-clock.ts` | exit 0, `web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now` |
| `bash scripts/guardrails.sh` | exit 0, `guardrails: ok (14/14 passed in 0.3s)` (macOS equivalent of `pwsh scripts/guardrails.ps1`; platform adaptation recorded) |
| Manual read-only untracked `.rs` check (Node via stdin) | `manual-untracked-check: OK`; untracked = `features/workspace-registry/src/add_open.rs` (752 lines) + `maintenance.rs` (183 lines); no test attr/path, no `use crate::*`, no folder-shape family |
| Line caps | state 552, model 443, lib 635, actions 742, scroll 434, maintenance 183, add_open 752, adapter registry 650, probe 593, Story 705, v11 472 (all ≤800) |
| Feature `lib.rs` `#![forbid(unsafe_code)]` | present |
| Forbidden tokens over listed feature/adapter files | `rg` exit 1 (no `#[test`/`cfg(test`/`use crate::*`/`allow(dead_code)`/`std::time::Instant`/`SystemTime`) |
| Repo test attrs / std::time / `V11_TEMP_DIAGNOSTIC_HOOK` over feature/adapter/Story | `rg` exit 1 each |
| Hygiene | `git diff --cached --name-only` empty; requirement docs diff exit 0; Cargo manifests/lock diff empty; forbidden surfaces diff empty; untracked under `packages/desktop` = add_open.rs + maintenance.rs; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` |
| Privacy scan | `rg` exit 1 over touched `.rs` and Phase 12 records (`12-HUMAN-ATTENDED-CHECKLIST.md`, `12-EVL-BOOTEDDIRTY.md`, `12-EVL-WEB-PHASE4.md`, `12-EVL-HOSTPLATFORM.md`) |
| Temp artifacts | only under approved `T/p12-verify`; no temp artifacts in repo; 0 `p12-realhost-*` dirs remain |

## [Code audit]

- Final-source manifest freezes 29 files; `shasum -a 256 -c T/p12-verify/final-source.sha256` 29/29 OK at Task 1, after Task 2, and in the Task 2 verify.
- Write-gate pairing for zero-change rows: `actions::commit_candidate` Ready, `scroll::persist_user_offset`, `maintenance::clean_orphan_expanded` and the `BootedDirty -> Ready` promotion write each only call `storage_write_json` when their own gates pass; SQL `updated_at` alone was never treated as zero-write proof.
- `WorkspaceRegistry::remove` no-op for already-removed/unmatched directories and `HostPlatform` mismatch write gates unchanged; no repository source edited by this plan.
- Probe accounting (10 unresolved spec-less edge-probe items, none upgraded): ACC-01 boundary, adjacency, empty, ordering, precision, concurrency (6); ACC-05 boundary, precision, idempotency, concurrency (4). Cumulative phase distribution: 11 (12-02) + 2 (12-03) + 3 (12-04) + 10 (here) + 5 (12-07) = 31, zero drops.

## [Real-host — synthetic-attendance]

Class only: `[Real-host — synthetic-attendance]` on clean binary `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`; never human-attended, never upgraded.

- **Native smoke (`pass`):** registry sidebar rendered seeded rows; Show more appeared for 7 seeded `/work/alpha` sessions and revealed 5 → 7 rows (key then gone); unavailable `/work/missing-dir` row forced closed with header tap staying closed and menu present; ordinary remove of `/work/gamma` opened the remove dialog, persisted `removedAt`, dropped its own expanded key, left the orphan `expanded` key intact and `registry-maintain-expanded` opened `registry-maintain-dialog` (then cancelled); official quit exit code 0; offline SQLite parsed `workspace-registry.v1`.
- **SQLite exit/restart (`observed`):** official quit path exit code 0 every window (no force-kill); run 1 maintenance cleanup + fold alpha persisted (orphan removed, alpha not expanded, entries/`removedAt:30`/`scrollTop:12`/`version` preserved, `updated_at` advanced); run 2 (restart, no re-seed) alpha stayed collapsed, orphan/footer stayed disabled (tap opened no dialog), value byte-identical to run 1; pre-seed row absent with baseline backup recorded.
- **Scope isolation (`observed`):** local + distinct neighbor standalone HTTP `opencode serve` (neighbor added via saved server list and selected on Home; registry scroll key switched to neighbor URL scope, local rows hidden). SQLite two keys: local `workspace-registry.v1` (`hex` `776F726B...`, 21 bytes) and neighbor `<scope>\0workspace-registry.v1` (44 bytes = URL 22 + NUL 1 + 21, NUL at 1-based pos 23). Neighbor fold wrote only the neighbor key (local value SHA/`updated_at` unchanged); local fold wrote only the local key (neighbor key unchanged) — no cross-scope writes.
- **Zero-change matrix (`observed`):** each in its own settled window (≥5s settle, official quit exit 0, offline SQL `value` SHA-256 + `updated_at` compare): 0-orphan cleanup (no dialog opened), unchanged rename (dialog Save identical title), Remove Cancel, unavailable header click, Waterline Show more (5 → 7, key gone) — all `value` SHA-256 and `updated_at` unchanged; unavailable probe flip observed (directory created → relaunch → header fold persisted as available). Honestly `not_observed`: repeat remove (hidden row), duplicate visible Add (OS-native picker), Waterline auto-lift (no live attention-status session).
- **Mode-off + identity invariants (`observed`):** `navigation.mode = tabs` → Registry sidebar absent, official `sidebar`/`titlebar-tabs`/`tab-strip` and Home main content present, registry value/`updated_at` unchanged. Official open of a Registry session row + ACT-05 quick-new attempt: 5 pre-existing server `project` rows — `worktree`/`vcs`/`name`/`icon_url`/`icon_url_override`/`icon_color`/`time_archived`/`time_initialized` all unchanged, 1 row `time_active` changed (official open, allowed), 1 new project row from the quick-new draft directory.
- **Backlog 999.7 / 999.14 and HIST-01..05:** `not_observed`/pending — OS-native picker not inspect-drivable; variant 11 + variants 0..10 matrix is Model/Story evidence with no retained scriptable real-host re-run harness; no scriptable live HIST channel established, so **no** `hist-live-observed.flag` was written and HIST-01..HIST-05 stay pending (official copy/revert path diffs empty; 12-07 owns any future dated append to `05-HIST-REGRESSION.md`).
- **Web `localStorage` reload:** `blocked`/pending (EVL-02 fresh bundle unavailable per `12-EVL-WEB-PHASE4.md`).
- **Human boundary:** all human rows remain `[pending (manual/human-attended)]`; `real-host-result.txt` records `human_rows=pending`, `sandbox_removed=true`, `binary_sha256=a25fac7d...`.

## `real-host-result.txt` (verbatim)

```
binary_sha256=a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef
build_skew=false
native_smoke=pass
sqlite_restart=observed
scope_isolation=observed
zero_change_matrix=observed
mode_off=observed
identity_invariants=observed
backlog_999_7=not_observed
backlog_999_14=not_observed
hist_live=not_observed
human_rows=pending
sandbox_removed=true
```

## Task Commits

No commits — project `AGENTS.md` forbids `git add` / `git commit`; all changes left uncommitted in the working tree (`commits: 0`, HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`).

1. **Task 1: Final rebuild + ACC-01 gates** — uncommitted (external temp only under `T/p12-verify`: final-source.sha256, final-build-info.txt, final-gates.txt)
2. **Task 2: Real-host acceptance + dated record** — uncommitted (new file `.planning/phases/12-owner/12-REAL-HOST-ACCEPTANCE.md`; external temp `T/p12-verify/{run_p12_real_host.mjs,real-host-result.txt,p12-realhost-run.json,p12-baseline.txt,p12-baseline-value.bin}`; sandbox removed)

## Files Created/Modified

- `.planning/phases/12-owner/12-REAL-HOST-ACCEPTANCE.md` — new dated ACC-01 smoke + ACC-05 synthetic-attendance acceptance record.
- External temp only (cleaned in 12-07): `T/p12-verify/final-source.sha256`, `final-build-info.txt`, `final-gates.txt`, `run_p12_real_host.mjs`, `real-host-result.txt`, `p12-realhost-run.json`, `p12-baseline.txt`, `p12-baseline-value.bin`.
- No production source files modified; no `12-EVL-HOSTPLATFORM.md` change needed (`build_skew=false`).

## Deviations from Plan

- **Real-host harness scope (minor):** the zero-change matrix and acceptance ran in one script with per-operation isolated settled windows (fresh seed per window or relaunch without re-seed where restart persistence was the target); repeat remove, duplicate visible Add and Waterline auto-lift were not drivable through the inspect socket and were recorded honestly as `not_observed` with code-audit/Model/Story references instead of fabricated observations. Backlog 999.7/999.14 and HIST live attempt likewise stayed honest `not_observed`/pending (no flag file).
- **Unavailable probe flip observation:** after creating the missing directory and relaunching, the fold persisted (row became available) while the sessions container key did not appear in the sampled tree; recorded as the observed fold-persistence proof with a note that the sessions-container appearance was not sampled.

## Threat Flags

None — no new network endpoints, auth paths, file-access patterns or trust-boundary surface introduced by this plan (T-12-16 over-claim mitigated by `[Real-host — synthetic-attendance]` labels, not_observed/pending rows and final clean binary binding; T-12-17 by official quit exit 0, ≥5s settle and offline SQL value SHA-256/`updated_at` + code-gate pairing; T-12-18 by neutral paths/IDs and privacy scan; T-12-19 by sandbox removal, source manifest check and empty staged diff; T-12-SC zero installs/Cargo edits).

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- ACC-01 final gates and ACC-05 synthetic-attendance acceptance records complete on clean binary `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` (`build_skew=false`); frozen source manifest `T/p12-verify/final-source.sha256` available for 12-06/12-07.
- Human-attended rows remain `[pending (manual/human-attended)]`; Web `localStorage` blocked by EVL-02; HIST live pending (no flag).
- All edits and the record remain uncommitted; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` unchanged.

---

## Self-Check: PASSED

- Found: `.planning/phases/12-owner/12-REAL-HOST-ACCEPTANCE.md`; Found: `.planning/phases/12-owner/12-05-SUMMARY.md`.
- Task 1 automated verify: `TASK1-VERIFY-OK`; Task 2 automated verify: `TASK2-VERIFY-OK`.
- Commits: 0 (per project AGENTS.md policy, no `git add`/`git commit`; `git diff --cached --name-only` empty; HEAD remains `1d67a967cb51bc663fc967067221d5e117628f5b`).
- Coverage block present with D1/D2 (`human_judgment: false` with passing `verification` each).

---

*Phase: 12-owner*
*Completed: 2027-01-02*
