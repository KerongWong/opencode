---
phase: 04-session-projection-status-relative-time
plan: 01
subsystem: ui
tags:
  - rust
  - rune
  - desktop
  - workspace-registry
  - sessions
  - status
  - relative-time
  - events
requires:
  - phase: 03-registry-sidebar-interactions-persistence
    provides: Registry document, workspace rows, persistence, dialogs, and sidebar rendering
provides:
  - Feature-owned exact-directory root-session projection with bounded lazy per-row cache and incremental event/reconnect refresh
  - Official read-only status candidate projection resolved by strict STAT priority with single-mark/time rendering, a11y, and focus-loss restoration
  - Workspaces/Registry Status & time Story observations and separated model/Story, build/check, code-audit, pending real-host evidence
affects:
  - 05-retained-scope-acceptance-hist-regression
tech-stack:
  added: []
  patterns:
    - Adapter projects official read-only status candidates; feature resolves strict failed > approval > input > working > unread > idle priority and renders one mark
    - Explicit RowLoad/SessionStore lazy per-directory cache with scope/generation/server/attempt/tombstone guards
    - Notification-only event and reconnect hooks mapping raw official events to feature DTOs
    - Conditional Registry stamp (session sources only when expanded; minute clock only when time rows exist)
key-files:
  created:
    - packages/desktop/features/workspace-registry/src/status.rs
    - packages/desktop/features/workspace-registry/src/sessions.rs
    - packages/desktop/features/workspace-registry/src/row_view.rs
    - .planning/phases/04-session-projection-status-relative-time/04-01-SUMMARY.md
  modified:
    - packages/desktop/features/workspace-registry/src/host.rs
    - packages/desktop/features/workspace-registry/src/state.rs
    - packages/desktop/features/workspace-registry/src/project.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/features/workspace-registry/src/actions.rs
    - packages/desktop/features/workspace-registry/src/view.rs
    - packages/desktop/apps/desktop/src/workspace/registry.rs
    - packages/desktop/apps/desktop/src/session/events/react.rs
    - packages/desktop/apps/desktop/src/session/events/incoming.rs
    - packages/desktop/apps/desktop/src/session/events/mod.rs
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
key-decisions:
  - "Adapter projects official read-only status candidates (separate permission/form, family busy/working job/run_expected, raw outcome failed independent of unread, unread/manual/muted masking) from the loaded official session snapshot including closed-project sessions; feature resolves strict STAT priority."
  - "Feature session store is per-scope/per-directory with explicit RowLoad Unloaded/Requested/Loaded state, bounded caches/index/tombstones, dirty coalescing, and scope/generation/server/epoch/attempt guards; render only reads the cache and poll flushes one host snapshot per batch."
  - "Event and reconnect hooks are notification-only from the official react/incoming routers; raw ty/data mapping and shutdown-interrupt filtering stay in the adapter, while all matching/coalescing/tombstone/reconnect rules live in the feature."
  - "Registry stamp hashes session sources only while expanded rows exist and the minute clock only while expanded rows have cached sessions; the view reads now_minute_ms once per build only for non-empty expanded rows."
  - "Working ring uses activity_ring_static on reduced_motion() or settled_software(), otherwise activity_ring_sized; relative time uses Direction::Auto and append_control_description(age) with existing en/zh copy."
  - "Status & time Story observations use neutral fixtures and are labeled model/Story evidence only (persists() == false); real-host/visual/live items remain pending/blocked."
actuals:
  tokens: 8188
  tasks: 3
  commits: 3
requirements-completed:
  - UI-03
  - STAT-01
  - STAT-02
  - STAT-03
  - STAT-04
  - STAT-05
  - STAT-06
  - STAT-07
  - REQ-session-status-icons
  - REQ-session-relative-time
coverage:
  - id: D1
    description: "Feature-owned exact-directory root-session projection, bounded lazy per-row cache, official status candidate resolution/icons/static ring, relative-time/a11y rendering, and official open flow (Task 1)"
    requirement: UI-03
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline"
        status: pass
      - kind: manual_procedural
        ref: "Workspaces/Registry Status & time headless Story observations (model/Story evidence only)"
        status: unknown
    human_judgment: true
    rationale: "No automated tests under packages/desktop; lazy-load/status/time/open behavior is code-audited and observed only as model/Story; live host/visual parity remains pending."
  - id: D2
    description: "Notification-only incremental events/reconnect/tombstones/coalescing, focus-loss restoration, and conditional minute/session stamp reactivity (Task 2)"
    requirement: STAT-04
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings"
        status: pass
      - kind: manual_procedural
        ref: "Workspaces/Registry Status & time transition trigger observations plus code audit (model/Story evidence only)"
        status: unknown
    human_judgment: true
    rationale: "Event matching/delete/reconnect/read-clear/focus behavior requires attended live interaction; the current host snapshot is synchronous so no async reply path is exercised and stale-discard guards are defensive/code-audited."
  - id: D3
    description: "Workspaces/Registry Status & time Story boundary observations, build/check/guardrails evidence, structural audit, and separated pending real-host records (Task 3)"
    requirement: STAT-07
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1 && pwsh scripts/web.ps1 -Check"
        status: pass
      - kind: manual_procedural
        ref: "Headless Workspaces/Registry Status & time variants and key-y/key-yy transitions under temp output (model/Story evidence only)"
        status: unknown
    human_judgment: true
    rationale: "Story evidence is model/Story only (persists() == false); real-host SQLite/localStorage/scope and visual/theme/RTL/narrow/reduced-motion matrices remain pending/blocked per 03-REAL-HOST-GATE.md."
duration: 25 min
completed: 2026-12-28
started: 2026-12-28T11:27:00+08:00
finished: 2026-12-28T11:52:00+08:00
plan_head_before: 458f6ffd8e32ba279bf10a7f0e6c6350b54cb965
plan_head_after: df2ffc21e636cd323891cea2cd9244b8af11824e
status: complete
---

# Phase 4 Plan 1: Session Projection, Status & Relative Time Summary

**Exact-directory root sessions now project through a bounded lazy per-row cache with notification-only event/reconnect refresh, official read-only status candidates resolve by strict STAT priority into one mark/time row, and the Workspaces/Registry Story observes six statuses/priority/muted/time boundaries as model/Story evidence only with build/check and pending real-host evidence kept separate.**

## Performance

- **Duration:** ~25 min (task commits 2026-12-28T11:35:11+08:00, 2026-12-28T11:47:00+08:00 approx., 2026-12-28T11:50:06+08:00; evidence audit finished 2026-12-28T11:52:00+08:00)
- **Started:** 2026-12-28T11:27:00+08:00 (approx., execution start; manifest saved 11:31:20+08:00)
- **Completed:** 2026-12-28T11:52:00+08:00
- **Tasks:** 3/3 completed
- **Files modified:** 14 source/Story files (9 changed in this execution after checkpoint `458f6ffd8e`; `status.rs`/`sessions.rs`/`row_view.rs` and part of the feature/adapter already landed in that checkpoint) + SUMMARY

## Accomplishments

- **Task 1 (tracer — G1 core, G3, G5 view, G6):** Verified/retained the feature-owned projection: `host.rs` carries `RegistrySession` with `server`/`parent_id`/`archived` and `RegistryStatusCandidates`; `project.rs` filters active-server root/non-archived rows by exact normalized directory, sorts `activity` desc then `id` asc, caps at 50; `sessions.rs` adds `RowLoad`/`SessionStore` lazy cache, bounded indexes/tombstones and poll flushing; `status.rs` resolves strict STAT priority and maps one 14pt mark per row (static ring on `reduced_motion() || settled_software()`); `row_view.rs` renders the 16x16 `a11y_hidden` status slot, single mark, `Direction::Auto` tabular-nums age with `append_control_description(age)`, non-interactive no-session row, and official `open_session` press/Enter/Space with drag-press swallow; `view.rs` reads cached rows only, reads `now_minute_ms` once only for non-empty expanded rows, and stays at 642 lines; session state accessors/expanded/time helpers moved from `sessions.rs` (868 lines at checkpoint) into `state.rs` so all touched files are `<= 800`; `flush_loads` no longer clones the Registry document each poll.
- **Task 2 (G1 rest, G2, G4 focus, G5 settled/perf):** Added notification-only official hooks: `react.rs` forwards every event to `registry::on_session_event`, `incoming.rs` calls `registry::on_reconnected` on `Reconnected`, `events/mod.rs` exposes the existing shutdown predicate `is_shutdown_interrupt` as `pub(crate)`, and adapter `on_session_event` maps raw `ty`/`data` to `SessionEvent` (created parent/directory, archived/unarchived/deleted/renamed/moved, activity list, shutdown interrupt skipped) without changing official event application. Feature `session_event` handles created-by-visible-directory/root, pure-ID archive/unarchive/rename/delete/activity via `session_id -> directory` index, removes + tombstones deletes before scheduling refresh, coalesces dirty rows and flushes one host snapshot per poll with scope/generation/server/epoch/attempt/tombstone guards; `session_reconnected` clears active-scope state and schedules one full visible reload with no availability probe. `row_view::restore_focus` (called from `lib.rs::poll`) restores disappearing focused session rows to the owning visible workspace header or first visible header/empty Add fallback. Adapter `stamp` now includes `session_stamp` only when expanded rows exist and `now_minute_ms` only when cached session/time rows render; `session_stamp` is trimmed to session/status/activity inputs.
- **Task 3 (G5 evidence, G7):** Extended `stories/shell/workspace_registry.rs` with a `Status & time` variant (index 6) and `y` transition trigger observing candidate-set resolution for all six statuses, strict priority combinations, failed-without-unread, approval/input/working/unread priority, muted masking/preservation, `working -> unread -> idle` stages, rendered marks/tokens, and relative-time boundaries `0/59/60/3599/3600/86399/86400s` plus future clamp. Ran headless Story probes, feature/desktop checks, feature clippy, desktop build, guardrails (14/14), and `web.ps1 -Check` diagnostic; recorded separated evidence and structural audit below.

## Task Commits

Each task was committed atomically on `workspace-registry-v2` (no hooks bypassed, no `--no-verify`):

1. **Task 1: End-to-end expanded-row session projection (G1 core, G3, G5 view, G6)** - `c1a8fdcc74` (`refactor(04-01): split session state helpers under line cap`)
2. **Task 2: Incremental events, reconnect/stale guards, focus restoration, narrow stamp/cache reactivity (G1 rest, G2, G4 focus, G5 settled/perf)** - `fd06ccdae1` (`feat(04-01): wire incremental session events and conditional stamp`)
3. **Task 3: Workspaces/Registry Story status/time boundary evidence + build/check/audit/evidence record (G5 evidence, G7)** - `df2ffc21e6` (`feat(04-01): add Status & time Story observations`)

**Plan metadata:** `docs(04-01): complete session projection, status and relative time plan` (recorded after this summary).

**Checkpoint note:** The pre-existing checkpoint commit `458f6ffd8e` already contained a partial Phase 4 implementation (`status.rs`, `sessions.rs` at 868 lines, `row_view.rs`, `host.rs`/`state.rs`/`project.rs`/`lib.rs`/`actions.rs`/`view.rs`/adapter changes). This execution verified and completed the remaining gaps (line-cap refactor, event/reconnect hooks, conditional stamp, Story/evidence) without rewriting the crate.

## Files Created/Modified

- `packages/desktop/features/workspace-registry/src/host.rs` (145) — read-only `RegistrySession` with server/parent/archived/candidate status; `session_rows` contract documents all loaded rows incl. children/archived/closed-project rows.
- `packages/desktop/features/workspace-registry/src/status.rs` (95) — `RegistryStatusCandidates`, strict `resolve()`, `status_label`, one `status_mark` icon/token mapping, static ring on reduced motion/settled software.
- `packages/desktop/features/workspace-registry/src/sessions.rs` (789) — `SessionEvent`, `RowLoad`/`SessionStore`, lazy request/cancel, dirty coalescing, event/reconnect handlers, `flush_loads` with scope/generation/server/epoch/attempt/tombstone guards.
- `packages/desktop/features/workspace-registry/src/row_view.rs` (195) — session row UI/a11y/time/open flow, no-session empty row, focus-loss restoration.
- `packages/desktop/features/workspace-registry/src/state.rs` (474) — added `sessions_for`, `session_dir_key`, `session_rows_generation`, `loaded_directories`, `has_expanded_rows`, `has_visible_time_rows`; existing StateSlots state preserved.
- `packages/desktop/features/workspace-registry/src/project.rs` (57) — exact normalized directory grouping, root/non-archived/active-server filter, activity desc + id asc, cap 50.
- `packages/desktop/features/workspace-registry/src/lib.rs` (527) — poll flushes loads and focus restoration, scope-switch session-store cleanup, cache-backed `nav_order`/`unread_uids`/`reveal_uid`, re-exports.
- `packages/desktop/features/workspace-registry/src/actions.rs` (734) — expand/auto-expand schedules lazy load via `expanded_changed`; `sync_spelling` gated/reuses loaded rows.
- `packages/desktop/features/workspace-registry/src/view.rs` (642) — cache-only render, `now_minute_ms` only for non-empty expanded rows, focus order, slimmed from 780 lines.
- `packages/desktop/features/workspace-registry/src/time.rs` (42) — four floored buckets/future clamp logic retained unchanged (already correct), now observed in Story.
- `packages/desktop/apps/desktop/src/workspace/registry.rs` (553) — thin read-only projection of loaded official sessions incl. closed-project sessions, official activity/UID and status candidates; conditional stamp; notification-only event/reconnect mapper/hooks; official open flow parity comment.
- `packages/desktop/apps/desktop/src/session/events/react.rs` (612) — one notification-only `on_session_event` line; official event application unchanged.
- `packages/desktop/apps/desktop/src/session/events/incoming.rs` (762) — one `on_reconnected` line on `Reconnected`; no availability probe.
- `packages/desktop/apps/desktop/src/session/events/mod.rs` (688) — visibility-only `pub(crate)` for existing `is_shutdown_interrupt`.
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (633) — new `Status & time` variant, `y` transition trigger, candidate/muted/mark/token and time-boundary observations with neutral fixtures and model/Story-only labeling.
- `.planning/phases/04-session-projection-status-relative-time/04-01-SUMMARY.md` — this evidence/audit record.

## Evidence — Class 1: Model/Story (model/Story evidence ONLY)

Headless `Workspaces/Registry` fixture (`persists() == false`, in-memory; not real-host SQLite/localStorage persistence evidence). Commands run from `packages/desktop` with output under the approved temp directory (shown as `<temp>`):

- `cargo run -q -p opencode-desktop --offline -- --list-stories` → exit 0; output includes `"path": "Workspaces/Registry"`, `"group": "Workspaces"`.
- `.\target\debug\opencode-desktop.exe --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant <name> --settle --at 1.0 --tree <temp>/<name>.json [--script <temp>/key-*.json]`
  - Variants run: Empty, Lifecycle, Damaged document, No-op guard, Sorting, fold and scroll, Path boundaries, Status & time → all exit 0, trees written.
  - Status & time with script `{"events":[{"t":0.2,"type":"key","name":"y"}]}` and two `y` taps → exit 0, trees written.

Observed results (model/Story only; no assertions/tests added):

| Observation | Result |
|-------------|--------|
| Status & time candidate scenarios | `failed alone (no unread) -> Failed`; `failed over approval/input/working/unread -> Failed`; `approval + input + working + unread -> Approval`; `input + working -> Input`; `working + unread -> Working`; `unread -> Unread`; `idle (no candidates) -> Idle (none)` |
| Muted candidate sets | `muted: failed + unread masked -> Idle`; `muted: approval preserved -> Approval`; `muted: working preserved -> Working`; note that adapter masks failed/unread while approval/input/working follow official semantics |
| Rendered marks/tokens | Failed `CIRCLE_X 14pt p.danger`; Approval `CIRCLE_EXCLAMATION 14pt p.warning`; Input `HELP 14pt p.warning`; Working `activity_ring 14pt (static on reduced_motion/settled_software)`; Unread `CHECK_SMALL 14pt p.success`; Idle `no mark (16x16 slot retained)` |
| Transition trigger `y` | stage 0 `working -> Working`; after one `y` stage 1 `unread after finish -> Unread`; after two `y` stage 2 `idle after read-clear/open -> Idle` |
| Relative time boundaries | `0s -> now (Now)`; `59s -> now (Now)`; `60s -> 1m (Minutes(1))`; `3599s -> 59m (Minutes(59))`; `3600s -> 1h (Hours(1))`; `86399s -> 23h (Hours(23))`; `86400s -> 1d (Days(1))`; `future now+60s -> now (Now)` |
| Existing variants still render | Empty contains `(empty)`; Lifecycle `Alpha`; Damaged `Recovered alpha`; No-op guard `Alpha`; Sorting `Beta`; Path boundaries path text present; Status & time visible rows `D:/work/alpha · Alpha · order 0` / `D:/work/beta · Beta · order 1` |
| Evidence labeling | Story header and variant panel say `Model/Story evidence only` and `in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence` |

No automated tests or assertions were added. Live rendered sidebar/dialog/pointer/keyboard/theme/RTL/narrow/reduced-motion observations were not attended and are **pending/manual** (see Class 4).

## Evidence — Class 2: Build/Check (not real-host evidence)

Run from `packages/desktop`:

| Command | Outcome |
|---------|---------|
| `cargo check -p opencode-feature-workspace-registry --offline` | Finished `dev` profile, exit 0 |
| `cargo check -p opencode-desktop --offline` | Finished `dev` profile, exit 0 (pre-existing warnings only) |
| `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | Finished, exit 0, no diagnostics |
| `cargo build -p opencode-desktop --offline` | Finished `dev` profile, exit 0 |
| `pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 17.0s)`, exit 0; arch-check: 40 features, 32 crates, 6 root files, 93/94 effective App fields, 0 cycles, 0 files >800 in desktop/features/crates, 0 wildcards; file-size errors 0 (8 warnings in pre-existing excluded/generated files); folder-shape 0; dialog-size 0; tables-check ok (146 stories/146 ordered; rune i18n 918 en keys; plugin spec ok); cursor/text-clip/private-strings/motion-check errors 0 |
| `pwsh scripts/web.ps1 -Check` | exit 0; `opencode-web` check finished; `web clock: 2086 files in 60 crates, no std::time::Instant or SystemTime::now` — build/check diagnostic only; no toolchain installed and no served-Web real-host pass claimed |

Structural/constraint audit:

- Task 1 pre-edit manifest saved outside the repo at `../Temp/opencode/phase04-01-manifest` (`git status --porcelain=v1 --untracked-files=all` + SHA-256 of changed/untracked files); pre-existing working-tree modifications were only `.planning/STATE.md` and `.planning/state.json`, which were not discarded.
- `git diff --name-only 458f6ffd8e..HEAD -- packages/desktop` contains exactly 9 planned files: `session/events/{incoming,mod,react}.rs`, `workspace/registry.rs`, and feature `{lib,sessions,state,view}.rs`; Task 3 Story commit adds only `stories/shell/workspace_registry.rs`; this SUMMARY is the only other planned artifact.
- No changes to `packages/core`, Protocol/Server, TUI, `packages/desktop/Cargo.toml`/`Cargo.lock`, pinned Rune rev, or `packages/desktop/crates/opencode-i18n/locales`; `requirement-v2.md`, `requirement.md`, design doc, and reference images unmodified (`git diff --name-only 458f6ffd8e -- <forbidden paths>` empty).
- No test markers (`#[test]`, `#[cfg(test)]`, test modules/files) in touched files; guardrails arch-check reports zero automated tests. No new App fields (93/94 effective fields; all new state in existing `WORKSPACE_REGISTRY` StateSlots `State`). No new dependencies/DialogSize/i18n keys; no hardcoded Chinese (CJK scan on touched files: none); no accent/hardcoded hex in Phase 4 feature modules (only comment mention).
- All touched files `<= 800` lines: `host.rs` 145, `status.rs` 95, `sessions.rs` 789, `row_view.rs` 195, `state.rs` 474, `project.rs` 57, `lib.rs` 527, `actions.rs` 734, `view.rs` 642, `time.rs` 42, adapter `workspace/registry.rs` 553, `react.rs` 612, `incoming.rs` 762, `events/mod.rs` 688, Story 633.
- Adapter remains thin: reads official `self.sessions`/`recent_page`/`marks_snapshot`/preferences/unread/muted and forwards `open_session`/`open_draft_in`; all filtering, sorting, cap, lazy cache, event matching/coalescing, priority resolution, time formatting, focus fallback, and Story logic remain in the feature crate.

## Evidence — Class 3: Code Audit / Requirement Mapping (file:line)

| Requirement | Evidence | Audit result |
|-------------|----------|--------------|
| UI-03 | `project.rs:13,16-21,28-56` (SESSION_LIMIT 50; active server, `parent_id.is_none()`, `!archived`, exact `directory_key`, activity desc + id asc, truncate); `host.rs:67-79,118`; adapter `workspace/registry.rs:393-435` (raw loaded official sessions incl. closed projects, parent/archived/server/activity/uid); `sessions.rs:21,51-63,80-95,168-214,333-386` (SessionEvent, RowLoad Unloaded/Requested/Loaded, bounded store/index/tombstone, lazy request/cancel); `sessions.rs:388-523` (created root/visible directory, pure-ID via index, deleted removes+tombstones before refresh, moved old/new visible rows, activity dirty); `sessions.rs:527-544,549-786` (reconnect full reload; one host snapshot per flush; scope/generation/server/epoch/attempt/tombstone guards; collapsed Requested cancel); `state.rs:401-473` (cache helpers, expanded/time-row checks); `lib.rs:361-422` (scope cleanup, flush, focus restore); `view.rs:50-135` (render reads cache only, now read only for non-empty expanded rows); `actions.rs:164-175,234-258,266-320` (expand/auto-expand scheduling, spelling gated) | Present and wired; live event/reconnect/delete/server-switch behavior pending attended observation; synchronous snapshot means no async reply path exists |
| STAT-01 | `host.rs:40-60` (priority 6..1); `status.rs:15-57` (candidate set + strict max-priority `failed > approval > input > working > unread > idle`, Idle on empty); `status.rs:74-93` (one mapped mark); `row_view.rs:62-63,102-109` (single resolved mark in one slot) | Candidate combinations observed in Story (failed alone, all candidates, approval+input+working+unread, input+working, working+unread, unread, idle); live parity pending |
| STAT-02 | `status.rs:77-93` (`CIRCLE_X` danger, `CIRCLE_EXCLAMATION`/`HELP` warning, `CHECK_SMALL` success, `activity_ring_*`, 14pt, semantic tokens only); `row_view.rs:105-108` (16x16 `a11y_hidden` slot); no accent/hex in status/row_view | Code-audited; real-host light/dark/high-contrast/reduced-motion visual matrix pending |
| STAT-03 | `status.rs:42-57,74-93`; adapter `workspace/registry.rs:413-419` (failed independent of unread, muted masks failed/unread); `status.rs:83-88` (working ring, static on reduced motion/settled software); `row_view.rs:93-101` + adapter `play` open flow `323-330` (official `open_session` read-clear, no local unread mutation); no unread dot | Code-audited + Story candidate/transition observation; live working->unread/read-clear pending |
| STAT-04 | adapter `workspace/registry.rs:393-435` (official `sessions` snapshot incl. closed projects; `marks_snapshot().family_requests/family_busy/working_job`, `run_expected`, `outcome_str`, `unread`, `manual`, `preferences::muted`); `react.rs:346` + `incoming.rs:215` + adapter `163-250` notification-only hooks/filter; `status.rs:42-57`; adapter `71-155` conditional stamp | Code-audited + Story candidate resolution; live official row/tab parity and real-time event refresh pending |
| STAT-05 | `time.rs:14-36` (floored seconds, `<60` Now, `<3600` Minutes, `<86400` Hours, else Days, `saturating_sub(...).max(0)` future clamp); `row_view.rs:64,121-128` (`time::label(now, session.activity)`, UI_SMALL 11/440/16 + `tnum`, `p.faint`/selected `p.muted`, `shrink()`, `Direction::Auto`); existing keys `en.json:916-919` / `zh.json:641-644`; Story boundary observations | Code-audited + model/Story boundaries observed; live visual/RTL typography pending |
| STAT-06 | `view.rs:117-135` (`now_minute_ms` read once per build only when expanded row has cached sessions); adapter `workspace/registry.rs:71-113,115-158` (`session_stamp`/`now_minute_ms` only when `has_expanded_rows`/`has_visible_time_rows`; session sources trimmed); `state.rs:444-473` helpers; `status.rs:84-88` static ring; no per-row timers/global second loop in feature | Code-audited + guardrails; live minute/collapsed wake observation pending |
| STAT-07 | `row_view.rs:74-101` (role button, localized status label, focusable, `press_on_return`, 2pt focus inset, drag-press swallow, official open_session); `row_view.rs:32-46` (no-session non-interactive row); `view.rs:46-48,511-565` (stable row keys, focus_order open tabs -> workspace headers -> expanded session rows, Up/Down/Home/End scroll_into_view/focus); `row_view.rs:137-194` (focus-loss restoration to owner visible header/first visible header/empty Add, not while dialog/menu open); adapter `323-330` official open flow parity comment | Code-audited + Story status/time observations; live keyboard/pointer/focus/read-clear pending |
| REQ-session-status-icons | `status.rs:74-93`; `row_view.rs:62-63,102-109`; Story rendered mark/token observations for Failed/Approval/Input/Working/Unread/Idle | Code-audited + model/Story; live parity pending |
| REQ-session-relative-time | `time.rs:14-42`; `row_view.rs:64,121-128`; Story `0/59/60/3599/3600/86399/86400s` + future clamp observations | Code-audited + model/Story; live RTL/visual typography pending |

### G1–G7 Closure Map

| Gap | Closure evidence |
|-----|------------------|
| G1 — eager/global loading, rescans, spelling bypass | Feature-owned directory cache/lazy `RowLoad` (`sessions.rs:51-63,333-386,549-786`), cache helpers (`state.rs:401-473`), render cache-only (`view.rs:50-135`), cache-backed `nav_order`/`unread_uids`/`reveal_uid` (`lib.rs:435-527`) and gated `sync_spelling` (`actions.rs:266-320`), conditional stamp (`workspace/registry.rs:71-158`) |
| G2 — no incremental events/reconnect/stale guard | `SessionEvent` + `session_event`/`session_reconnected` (`sessions.rs:21-47,388-544`), tombstones/attempt/epoch/scope-generation guards (`sessions.rs:309-318,706-786`), notification-only hooks/mapper (`react.rs:346`, `incoming.rs:215`, `events/mod.rs:181`, adapter `163-250`), poll flush (`lib.rs:416`) |
| G3 — strict priority/candidate projection/filtering boundary | Adapter raw official rows + candidate projection (`workspace/registry.rs:393-435`), read-only DTO fields (`host.rs:67-79`), strict resolver + single mark (`status.rs:15-93`, `row_view.rs:62-63,102-109`), feature-owned filter/sort/cap (`project.rs:13-56`) |
| G4 — closed-project omission, focus loss, open parity | Adapter reads loaded `self.sessions` incl. closed-project sessions (`workspace/registry.rs:393-431`); open parity comment/flow (`323-330`); `restore_focus` (`row_view.rs:137-194`) called from poll (`lib.rs:421`) |
| G5 — time/a11y/settled/Story evidence | `Direction::Auto` age + `append_control_description(age)` (`row_view.rs:78,121-128`); static ring on `reduced_motion() || settled_software()` (`status.rs:84-88`); shared minute clock gated (`view.rs:117-135`, `workspace/registry.rs:71-113`); Story Status & time variant/triggers/boundaries (`stories/shell/workspace_registry.rs:24,32,167,490-633`) |
| G6 — `view.rs`/file-size budget | `view.rs` 642 lines; extracted `status.rs` 95, `sessions.rs` 789, `row_view.rs` 195; `state.rs` 474; all touched files <=800 (guardrails arch-check 0 files >800) |
| G7 — evidence classes / pending real-host | This SUMMARY separates model/Story, build/check, code-audit, and pending/blocked real-host; no tests added; real-host items listed pending/blocked per `03-REAL-HOST-GATE.md`; deferred UI-05/REG-10 noted |

**Known limitations / carryovers:** Host snapshot is synchronous today, so no async reply path is exercised; stale-response discard/tombstone/attempt checks are defensive code-audited (see `sessions.rs:706-786`). `03-REVIEW` IN-02 (`ScrollState` implicit bool-cell machine) and IN-03 (one-shot scroll-restore clamp boundary) remain non-blocking carryovers and were not worsened. Deferred UI-05 session waterline and REG-10 directory availability probe are not delivered in this plan. No Task 3 source defect was found; Task 3 edited only the Story and this SUMMARY.

## Evidence — Class 4: Real-Host / Visual Status (pending/blocked, never claimed passed)

All Phase 4 real-host/visual/live items remain **pending (manual/human-attended)** or **blocked/pending** per `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md`; none are claimed passed and no Story/build evidence was upgraded:

- Live official status parity vs official row/tab avatar across all six states + muted, real-time visible-row updates, and collapsed-row latest status on expand: **pending (manual/human-attended)**.
- Live event incremental refresh (`session.created` by directory; archive/unarchive/delete/rename/moved via index; unmatched ignored; delete remove/tombstone; activity coalescing/single-flight; shutdown interrupt ignore), lazy expand load once/non-blocking, read-clear via official open flow, and focus-loss restoration: **pending (manual/human-attended)** — code-audited and Story-observed only.
- Native SQLite full-exit/restart persistence, served Web localStorage reload, and real local + distinct non-local server scope isolation checks: **pending/blocked per `03-REAL-HOST-GATE.md`** (Phase 3 record; no toolchain installed, no served-Web real-host pass claimed).
- Theme/high-contrast (`p.forced`) matrix, RTL/LTR matrix, narrow-width/sidebar 136–640pt resize, and reduced-motion/settled-software static ring observation: **pending (manual/human-attended)**.
- Deferred items: UI-05 session waterline (no Show-more/auto-lift; rows render loaded sessions up to 50 directly) and REG-10 directory availability probe/unavailable state — **not delivered**.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Blocking] Reduced `sessions.rs` under the 800-line hard cap and removed per-poll document cloning**
- **Found during:** Task 1 (line-budget/guardrail audit)
- **Issue:** The checkpoint `sessions.rs` was 868 lines, violating `packages/desktop` arch-check Rule 8, and `flush_loads` cloned the whole `WorkspaceRegistry` document every poll.
- **Fix:** Moved `State` session accessors and `has_expanded_rows`/`has_visible_time_rows` helpers into `state.rs`, updated crate-root re-exports, and read visible/expanded keys from a borrowed document in `flush_loads`.
- **Files modified:** `features/workspace-registry/src/{state.rs,sessions.rs,lib.rs}`
- **Verification:** `cargo check -p opencode-feature-workspace-registry --offline`, `cargo check -p opencode-desktop --offline`; `sessions.rs` 789 lines, `state.rs` 474; guardrails 14/14.
- **Committed in:** `c1a8fdcc74` (Task 1 commit)

**2. [Rule 1 - Bug] Fixed clippy warning and tightened unmatched-moved/empty-row minute handling**
- **Found during:** Task 2 (feature clippy and event/stamp review)
- **Issue:** Clippy rejected `bool::then` inside `filter_map` in `flush_loads`; a `Moved` event with neither old nor new directory visible still updated the index; expanded empty rows read `now_minute_ms` despite rendering no time.
- **Fix:** Rewrote the collapsed-entry collection as `filter` + `map`; ignore `Moved` when neither old nor new key is visible; skip the shared minute clock read while an expanded row has no cached sessions.
- **Files modified:** `features/workspace-registry/src/{sessions.rs,view.rs}`
- **Verification:** `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` (no diagnostics), feature/desktop cargo checks, Story probes.
- **Committed in:** `fd06ccdae1` (Task 2 commit)

---

**Total deviations:** 2 auto-fixed (2 Rule 1). **Impact:** Both were necessary for the 800-line guardrail, clippy cleanliness, and the matched-row/minute-reactivity contract; no scope creep and no architectural change.

## Issues Encountered

- Pre-existing checkpoint `458f6ffd8e` already carried partial Phase 4 implementation and left `sessions.rs` at 868 lines; execution audited/completed remaining gaps rather than rewriting (documented above).
- The host `session_rows` snapshot is synchronous, so no async reply path exists to exercise stale-discard behavior; pre-existing IoPort/clippy checks were the only build warnings (16 pre-existing desktop warnings).
- No other blockers or unresolved issues.

## User Setup Required

None — no external service configuration required.

## Next Phase Readiness

- Phase 4 plan 01 is complete with separated model/Story, build/check, code-audit, and pending/blocked real-host evidence; ready for phase verification/UAT.
- Real-host/live/visual matrices for Phase 4 (status parity, event refresh/read-clear/focus/lazy load/reconnect, SQLite/Web localStorage/scope isolation, theme/RTL/narrow/reduced-motion) remain pending/blocked per `03-REAL-HOST-GATE.md`.
- Deferred UI-05 waterline and REG-10 availability probe remain not delivered; known carryovers IN-02/IN-03 remain non-blocking.

## Self-Check: PASSED

- Planned artifacts exist on disk (`status.rs`, `sessions.rs`, `row_view.rs`, modified feature/adapter/event/Story files, and this SUMMARY).
- Task commits `c1a8fdcc74`, `fd06ccdae1`, `df2ffc21e6` are ancestors of HEAD (`git merge-base --is-ancestor` exit 0).
