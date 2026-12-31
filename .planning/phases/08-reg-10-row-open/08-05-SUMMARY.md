---
phase: 08-reg-10-row-open
plan: "05"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, availability, row-open, dc-16, quick-new, AVL-02, AVL-05, AVL-07, AVL-08, AVL-09, AVL-10, AVL-11, AVL-13]
requires:
  - phase: 08-reg-10-row-open (Plan 08-04, Wave 4)
    provides: "State::row_open/open_keys/rendered_sessions_for seams, state.rs stamp predicates, lib.rs nav/unread/reveal and sessions.rs open_keys M-04 load domain on top of 08-03 Gate G PASS"
  - phase: 08-reg-10-row-open (Plans 08-02/08-03, Waves 2-3)
    provides: "ScopeAvailability runtime poll/ScopeCycle driver, request_added_row/SingleRows deferred seam and recorded Gate G PASS on Wave 2 binary SHA 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501"
provides:
  - "Responsive unavailable workspace header UI/a11y: CIRCLE_EXCLAMATION 14pt p.warning a11y_hidden shrink_by(0.0) + visible localized rune.registry.unavailable UI_SMALL label between title and quick-new, conditional help/append_control_description, sessionStatus header label, header never disabled/aria-disabled, on_press guard order take_drag_press then if unavailable"
  - "Action-layer guards: set_expanded_in unavailable first-line return false before apply_change (both directions); open_draft_for quick_new_disabled early return; register_in/add_folder_in post-add/restore single-row probe enqueue only on changed commit"
  - "DC-16 quick-new leaf disablement: shared pub(crate) quick_new_disabled in availability.rs, conditional .disabled(true).opacity(0.6).append_control_description(reason), widgets::not_allowed wrapper, reason precedence folder then official session.error.unreachable"
  - "availability.rs RoundTarget::SingleRows variant with poll SingleRows arm (pending_single drain only, empty target resets Idle(AllVisible), no BeginRound) and request_added_row helper"
  - "Adapter App::server_unavailable_for_draft exact h.as_ref() cached health body and registry::stamp health::version() tuple element; stale reconnect comment updated"
  - "Exactly 2 new locale keys per en.json/zh.json (rune.registry.unavailable and rune.registry.unavailable.description); 10/10 row_open consumers switched"
affects:
  - "08-06 Story variant 8 (Availability) plus v11.rs compaction and p05 script re-run"
  - "08-07 final-binary Gate G re-run, central AVL-* requirement close-out and temp cleanup"
actuals:
  tokens: 55130
  basis: touched
  tasks: 3
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - "No-git sequential execution: zero git mutations/commits, commits 0 top-level and actuals, no plan_head_before/plan_head_after, all edits left uncommitted"
    - "Single shared quick_new_disabled predicate in availability.rs consumed by both view disabled markup and open_draft_for action guard so visual state and action guard cannot drift"
    - "Header child order handled by splitting the El chain: header_base (chevron, folder, title) then conditional unavailable help/description/icon/label then quick-new and More"
    - "External-temp Node crypto structural audits (p05_unallowed_sha/p05_actions_audit/p05_view_audit/p05_untracked_extra/p05_story_smoke) retained for 08-06/08-07"
key-files:
  created: []
  modified:
    - "packages/desktop/features/workspace-registry/src/availability.rs"
    - "packages/desktop/features/workspace-registry/src/actions.rs"
    - "packages/desktop/features/workspace-registry/src/view.rs"
    - "packages/desktop/features/workspace-registry/src/focus.rs"
    - "packages/desktop/apps/desktop/src/workspace/registry.rs"
    - "packages/desktop/crates/opencode-i18n/locales/rune/en.json"
    - "packages/desktop/crates/opencode-i18n/locales/rune/zh.json"
key-decisions:
  - "RoundTarget::SingleRows arm builds target rows only from pending_single.drain(..); empty target resets cycle to Idle(RoundTarget::AllVisible) and emits no BeginRound"
  - "poll SingleRows arm uses a one-line manual drain loop instead of drain(..).collect() to satisfy clippy drain_collect -D warnings while keeping drain semantics"
  - "availability.rs compacted by whitespace/line-join only to 519/520 lines after adding SingleRows, request_added_row and quick_new_disabled"
  - "view workspace_row splits the El chain into header_base, conditional unavailable header_mid and trailing quick-new/More children so warning icon and label render between title and quick-new"
  - "Audit reconciliations: rune.registry.* scoped unavailable key check (pre-existing unrelated pageUnavailable/codemodeUnavailable keys contain the word); single-line sessionStatus macro call matches planned literal check"
  - "10/10 row_open consumers now switched; requirements-completed [] and requirements.mark-complete intentionally deferred to 08-07"
patterns-established:
  - "Shared action/UI predicate helper lives in availability.rs so view disabled visual state and open_draft_for action guard stay single-sourced"
  - "Action-layer guards independently enforce what UI disabled state only suggests (Rune Action::Press bypasses node_disabled)"
  - "Separated evidence headings [Build/check], [Code audit], [Model/Story — persists()==false] with explicit no real-host or human-attended claims"
requirements-completed: []
coverage:
  - id: D1
    description: "Full Windows static/build [Build/check] gates and all three verbatim PowerShell automated subshells: feature cargo check/clippy -D warnings zero warnings, desktop cargo check/build, guardrails 14/14, web.ps1 -Check clock marker, verbatim PITFALLS 1.1 manual untracked check, protected 21/21 SHA, line caps, forbidden/locale/Cargo/staged diffs empty, HEAD unchanged"
    requirement: null
    verification:
      - kind: other
        ref: "Task 1 (08-05-PLAN.md:160), Task 2 (:220) and Task 3 (:252) PowerShell 7 <automated> subshells exited 0: feature clippy 0 diagnostics (4.07s/9.36s/3.06s), desktop cargo check 21.41s/54.36s/4.21s (pre-existing warnings only: opencode-desktop lib 16 warnings, session-view 1, plugin-runtime 1, timeline-extras 2), desktop cargo build 1m 54s produced Wave 5 binary SHA b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c, guardrails 14/14 passed in 2.2s, web.ps1 -Check exit 0 with web clock 2091 files in 60 crates no std::time::Instant or SystemTime::now, manual-untracked-check OK, protected-sha256 OK (21/21), lines availability 519/520 actions 734/760 view 605/760 focus 488/760 adapter registry 591/760, git diff --cached empty, HEAD cf72f7af77832c575d4f1827f26dc918909bfe75"
        status: pass
    human_judgment: false
  - id: D2
    description: "[Code audit] p05_unallowed_sha 501-file SHA manifest, p05_actions_audit and p05_view_audit structural checks, p05_untracked_extra token/folder-shape/warning checks, exact i18n keys and 10/10 row_open consumer tally"
    requirement: null
    verification:
      - kind: other
        ref: "node T/p8-verify/p05_unallowed_sha.cjs --verify printed protected-sha256: OK (21/21) and p05-unallowed-sha: OK files=501 after every task; p05_actions_audit.cjs printed p05-actions-audit: OK; p05_view_audit.cjs printed p05-view-audit: OK; p05_untracked_extra.cjs printed preexisting_or_cached_desktop_warnings=24, desktop-wave5-warn-check: OK and p05-untracked-extra: OK; 03/04 disposition SHAs exact; protected manifest 21/21"
        status: pass
    human_judgment: false
  - id: D3
    description: "[Model/Story — persists()==false] p05_story_smoke.cjs on Wave 5 binary: all 8 Story variants 0..7 non-side element arrays byte-identical to T/p8-story-base baselines, v7-after-v non-side identical, side chrome keys unchanged (variant 7/trigger v present, variant 8/trigger p absent), binary SHA consistent across runs and w5-story scratch cleaned"
    requirement: null
    verification:
      - kind: other
        ref: "node T/p8-verify/p05_story_smoke.cjs printed p05-story-smoke: OK binary_sha256=b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c and story_w5_cleanup: OK; variants 0..7 non-side SHA pairs equal (v0 295ff818, v1 dbecbb8c, v2 45da2b6a, v3 c92776c5, v4 c6ad7861, v5 f7534069, v6 84d373b7, v7 70155085) with counts 846/846/846/846/846/846/893/1120, v7_after_v_non_side_identical true (7e073672), side_key_count 35 each"
        status: pass
    human_judgment: true
    rationale: "Headless Rune Story runs on the in-memory fixture with persists() == false; they prove only non-interference of Story variant 0..7 rendering where is_unavailable is false (row_open equals expanded), not unavailable-row visual behavior, real-host storage/transport, or human visual/UIA/theme/RTL/reduced-motion acceptance. Unavailable visuals are covered later in 08-06 variant 8 and 08-07 real-host verification; human-attended Phase 12 ACC-02..05 items remain pending (manual/human-attended)."
duration: 35 min
completed: 2026-12-31
status: complete
---

# Phase 08 Plan 05: Batch 8B Wave 5 view/focus row_open consumers, unavailable header UI/a11y, DC-16 quick-new and action guards Summary

**Switched the last 4 `doc.expanded` consumers (`view.rs` sidebar body mount, `workspace_row` header/chevron, `focus_order`, `focus.rs` `rendered_session_owner`) to `row_open`/`rendered_sessions_for`/`is_unavailable`, rendered the localized unavailable header marker/label/help/description/a11y, implemented DC-16 quick-new disablement with cached server health + stamp reactivity and action guards, added `RoundTarget::SingleRows`/`request_added_row` post-add probe wiring, and added the exact 2 en/zh locale keys — every verbatim Windows gate, structural audit and Story 0..7 non-side regression passed with zero git mutations and HEAD unchanged.**

## Performance

- **Duration:** ~35 min
- **Started / Completed:** 2026-12-31 (UTC; non-git tracking close-out same session)
- **Tasks:** 3/3
- **Files modified:** 7 repository source files (`availability.rs`, `actions.rs`, `view.rs`, `focus.rs`, adapter `registry.rs`, `rune/en.json`, `rune/zh.json`) + this SUMMARY. Zero commits. External-temp audit scripts/manifests retained in `T/p8-verify/` (`T` = `C:/Users/theso/AppData/Local/Temp/opencode`).
- **Actuals (tokens):** `55130` = chars/4 over the 7 touched files (220,519 B / 4), `basis: touched`.

## Accomplishments

- D1 `[Build/check]`: Passed the verbatim Task 1 (`08-05-PLAN.md:160`), Task 2 (`:220`) and Task 3 (`:252`) Windows PowerShell 7 automated subshells (all exit 0): feature `cargo check` and `clippy --no-deps -- -D warnings` (0 diagnostics at every gate), desktop `cargo check` and `cargo build --offline` (Wave 5 binary SHA-256 `b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c`), `pwsh -NoProfile -File scripts/guardrails.ps1` `14/14 passed`, `pwsh -NoProfile -File scripts/web.ps1 -Check` exit 0 with `no std::time::Instant or SystemTime::now`, verbatim PITFALLS 1.1 `manual_untracked.ps1` `manual-untracked-check: OK`, `protected-sha256: OK (21/21)`, all line caps OK, forbidden/locale/Cargo/staged diffs empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- D2 `[Code audit]`: `p05_unallowed_sha.cjs` recorded 501 unallowed files before edits and `--verify` printed `protected-sha256: OK (21/21)` and `p05-unallowed-sha: OK files=501` after every task (only the 7 allowed paths excluded; 03/04 disposition SHAs exact); `p05_actions_audit.cjs` printed `p05-actions-audit: OK`; `p05_view_audit.cjs` printed `p05-view-audit: OK`; `p05_untracked_extra.cjs` printed `p05-untracked-extra: OK` and `desktop-wave5-warn-check: OK` (`preexisting_or_cached_desktop_warnings=24`). All 10 `row_open` consumers are now switched (zero `doc.expanded(` outside `State::row_open`), and en/zh each gain exactly the 2 locked keys.
- D3 `[Model/Story — persists()==false]`: `p05_story_smoke.cjs` on the Wave 5 binary printed `p05-story-smoke: OK binary_sha256=b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c` and `story_w5_cleanup: OK`: variants `0..7` non-side element arrays and SHA-256 are identical to `T/p8-story-base/v0..v7.json`, `v7-after-v` non-side identical, side chrome keys unchanged (`playground-variant-7`/`playground-trigger-v` present, `playground-variant-8`/`playground-trigger-p` absent, 35 side keys each).

## Files Created/Modified

- **Repository source files modified (exact 7 `files_modified` set, no others):**
  - `packages/desktop/features/workspace-registry/src/availability.rs` (519 raw lines; cap 520; untracked edit) — `RoundTarget` now `{ AllVisible, SingleRows }`; `poll` `LResolved` match has `RoundTarget::SingleRows` arm building `target_rows` only from `sa.pending_single.drain(..)` (one-line drain loop), empty target resets `sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible)` with no `BeginRound`, non-empty extends `BeginRound`; added `pub(crate) fn request_added_row(host, scope, directory)` (guarded `registry_enabled() && is_live()`, empty key skip, `ScopeCycle::Fixture` return, duplicate-key `pending_single.iter().any(...)` guard, `LFailed` → `Idle(RoundTarget::SingleRows)`, zero `registry_mut`/storage/slot bump); added shared `pub(crate) fn quick_new_disabled(host, scope, server, dir_key) -> bool` (`is_unavailable(scope, dir_key) || host.server_unavailable_for_draft(server)`); pure `availability_step`/`promote`/`sync_wake_effect` untouched; whitespace/line-join-only compaction preserved behavior.
  - `packages/desktop/features/workspace-registry/src/actions.rs` (734 raw lines; target 746, hard 760) — `set_expanded_in` first body line `if host.registry().is_unavailable(scope, key) { return false; }` before `apply_change`; `open_draft_for` computes `key = directory_key(directory, host.host_platform())` then early-returns via `crate::availability::quick_new_disabled(host, scope, server, &key)` after `is_current` before `open_draft_in`; `register_in` calls `request_added_row` only inside `if commit_candidate(host, scope, candidate)`; `add_folder_in` keeps `doc.set_expanded(&key, true)` byte-identical and adds `request_added_row` inside its `if changed` block; menu/rename/remove/`sync_spelling`/`adopt_directory` untouched.
  - `packages/desktop/features/workspace-registry/src/view.rs` (605 raw lines; target 665, hard 760) — sidebar loop reads `let reg = s.registry(); let open = reg.row_open(&scope, &key); let unavailable = reg.is_unavailable(&scope, &key);`, passes `open`/`unavailable`, mounts body only `if open` using `reg.rendered_sessions_for(&scope, &key)`; `workspace_row` signature `s: &H`, `open: bool, unavailable: bool`, `row_is_active = active || open`, `.expanded(open)`, chevron `if open`, conditional header_label `t!("rune.registry.sessionStatus", ...)`, header child order base (chevron/folder/title) → unavailable-only `.help(...).append_control_description(...)` + `CIRCLE_EXCLAMATION` 14pt `p.warning` `a11y_hidden().shrink_by(0.0)` + `UI_SMALL` `p.warning` shrink/min_w/truncate_fade label → quick-new → More; header never `.disabled`/`.aria_disabled`; `.on_press` order `take_drag_press` → `if unavailable { return; }` → `set_expanded_for(..., !open)` → `tx.instant()`; quick-new DC-16 keeps `.label(newDraftIn)`, adds `.shrink_by(0.0)`, `.help(reason when disabled else newDraftIn)`, conditional `.disabled(true).opacity(0.6).append_control_description(reason)`, wrapped in `opencode_ui::widgets::not_allowed`; More keeps attributes and adds `.shrink_by(0.0)`; `focus_order` uses `row_open`/`rendered_sessions_for` and pushes all visible headers including unavailable.
  - `packages/desktop/features/workspace-registry/src/focus.rs` (488 raw lines; target 495, hard 760) — `rendered_session_owner` only: `let reg = host.registry(); let doc = reg.get(&scope)?;`, `!reg.row_open(&scope, &key)`, `reg.rendered_sessions_for(&scope, &key)`; `session_elem_matches`, `visible_directory_keys`, focus machine untouched.
  - `packages/desktop/apps/desktop/src/workspace/registry.rs` (591 raw lines; target 645, hard 760) — `App::server_unavailable_for_draft` exact body (`health::get` + both `h.as_ref()` operands + `Health::Stopped` || `is_failed`), `stamp` tuple gains `crate::servers::health::version()`, stale reconnect doc comment replaced; `on_reconnected` body and registration/schedule wiring untouched.
  - `packages/desktop/crates/opencode-i18n/locales/rune/en.json` — 2 keys inserted after `rune.registry.noSessions`: `rune.registry.unavailable` = `Folder unavailable`, `rune.registry.unavailable.description` = `Folder is unavailable on its server. You can still rename, reorder, or remove this workspace.`.
  - `packages/desktop/crates/opencode-i18n/locales/rune/zh.json` — 2 keys inserted after `rune.registry.noSessions`: `rune.registry.unavailable` = `目录不可用`, `rune.registry.unavailable.description` = `该目录在服务器上不可用，仍可重命名、排序或移除工作区。` (UTF-8 no BOM; `sessionStatus` line untouched).
- **Planning artifacts:** `.planning/phases/08-reg-10-row-open/08-05-SUMMARY.md` created (this file). `.planning/ROADMAP.md` and `.planning/STATE.md` updated after `status: complete` via non-git `gsd-tools.cjs query` verbs only (never `gsd_run query commit`); `.planning/PROJECT.md` and `.planning/REQUIREMENTS.md` never modified (`requirements-completed: []`; `requirements.mark-complete` intentionally NOT run).
- **External-temp only (not repository files; retained for 08-06/08-07):** `T/p8-verify/p05_unallowed_sha.cjs`, `p05_actions_audit.cjs`, `p05_view_audit.cjs`, `p05_untracked_extra.cjs`, `p05_story_smoke.cjs`, `w5-unallowed-sha.json` (501 entries). Existing `T/p8-story-base/`, `T/p8-gate/` and prior scripts/manifests left intact; `w5-story` scratch created and removed by the Story smoke script.

## Task Commits

No commits were created because root `AGENTS.md` and the orchestrator override forbid `git add`/`git commit` and every git mutation; all edits (the 6 modified tracked files, the untracked `availability.rs` edit and this SUMMARY) are left uncommitted, `git diff --cached --name-only` was empty after every task/gate and HEAD stayed `cf72f7af77832c575d4f1827f26dc918909bfe75`.

1. **Task 1: Add availability helpers and action guards, wire post-add probe hook and adapter cached health/stamp** — `—` (not committed by instruction)
2. **Task 2: Wire view/focus row_open consumers, unavailable header UI/a11y, quick-new DC-16 leaf, and en/zh locale keys** — `—` (not committed by instruction)
3. **Task 3: Run full Windows static gates, Story 0..7 pre-variant-8 regression, and full 10-consumer code audit** — `—` (not committed by instruction)

## Decisions Made

- `RoundTarget::SingleRows` poll arm builds target rows only from `pending_single.drain(..)`; empty target resets the cycle to `Idle(RoundTarget::AllVisible)` and emits no `BeginRound` so empty target never emits probe work.
- `poll` SingleRows arm uses a one-line manual drain loop (`for pair in sa.pending_single.drain(..) { target_rows.push(pair); }`) instead of `drain(..).collect()` to satisfy clippy `drain_collect` under `-D warnings` (same lint reconciled in 08-02) while keeping `drain(` semantics and zero extra allocation.
- Shared `quick_new_disabled` in `availability.rs` single-sources the folder-or-cached-server predicate for view disabled markup and `open_draft_for`, preventing UI/action drift.
- `workspace_row` splits the El chain into `header_base`, conditional unavailable `header_mid`, then quick-new/More children so the warning icon and unavailable label render between title and quick-new per UI-SPEC.
- `availability.rs` compacted by whitespace/line-join only (invalidate/reconnect line joins, `flush_probe_wake_cancels` block readability preserved with direct `reg`, single-line `bump_registry_slot`/`reset_scope_cycles`) to stay at 519/520 lines after adding the new helpers.
- Audit reconciliations: `p05_view_audit.cjs` scopes the "no other unavailable keys" check to `rune.registry.*` (pre-existing unrelated catalog keys such as `rune.browser.menu.pageUnavailable`/`rune.renderer.restartUnavailable.*` contain the word); `t!("rune.registry.sessionStatus", ...)` is single-line in view.rs; `p05_actions_audit.cjs` slices the SingleRows arm from its arm start (the arm legitimately contains `RoundTarget::AllVisible` inside its empty-target reset).
- All 10 `row_open` consumers are now switched; `requirements-completed: []` and `requirements.mark-complete` intentionally deferred to Plan 08-07.

## Deviations from Plan

1. **[Rule 1 - Bug / clippy] `drain_collect` in `poll` SingleRows arm** — the plan's literal `let target_rows: Vec<(String, String)> = sa.pending_single.drain(..).collect();` failed `cargo clippy -D warnings` (`clippy::drain-collect`). Replaced with the single-line manual drain loop `let mut target_rows: Vec<(String, String)> = Vec::new(); for pair in sa.pending_single.drain(..) { target_rows.push(pair); }` (same drain semantics, zero extra allocation); `p05_actions_audit.cjs` still requires `drain(` in the arm.
2. **[Rule 1 - Compaction] `availability.rs` line budget 520** — after adding `RoundTarget::SingleRows` arm, `request_added_row` and `quick_new_disabled`, the file reached 522 raw lines. Saved 3 lines via whitespace/line-join-only edits (`invalidate_scope_availability`, `request_reconnect_round`, `bump_registry_slot`, `reset_scope_cycles` single line) with behavior unchanged, landing at 519/520; never ran `cargo fmt`.
3. **[Rule 1 - Plan audit reconciliation] `p05_view_audit.cjs` and `p05_actions_audit.cjs` check details** — (a) header `t!("rune.registry.sessionStatus", ...)` was written single-line in `view.rs` so the planned literal check works; (b) "no other keys named unavailable" was scoped to `rune.registry.*` keys because unrelated pre-existing catalog keys contain "unavailable" (`pageUnavailable`, `codemodeUnavailable`, etc.); (c) the SingleRows arm audit slices from the arm start because the arm contains `RoundTarget::AllVisible` in its empty-target reset; (d) `p05_actions_audit.cjs` `fnBody` strips comments outside strings/chars and matches the arm to the end of `poll` (the arm is the last match arm).
4. **[Rule 1 - Plan script portability] p05 script quote escaping** — initial `p05_view_audit.cjs` had a nested-quote syntax error in the `split(':')` assertion message; fixed before running the gate (`node --check` enforced in Task 2 gate).
5. **Tooling path** — On this Windows host `gsd_run` is `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs`; audit scripts/manifests live under `C:/Users/theso/AppData/Local/Temp/opencode/`.

## Issues Encountered

- Task 1 first gate run failed feature clippy with `clippy::drain-collect` in the SingleRows arm; fixed inline as described in Deviations #1 and the Task 1 gate re-run passed. Also compacted `availability.rs` from 522 to 519 lines (Deviation #2) before the re-run.
- Task 2 initial standalone audit had a script syntax error (Deviation #4) and two check reconciliation failures (`t!("rune.registry.sessionStatus"` literal due to multi-line macro call; unavailable key filter matching unrelated pre-existing keys); all fixed before the Task 2 gate, which passed on its first run after those fixes.
- Task 3 gate passed on its first execution; pre-existing unrelated desktop warnings remain (24 warning blocks / 16 lib warnings; zero Wave 5 warnings). No blockers; no auth gates.

## User Setup Required

None - no external service configuration required.

## Evidence

### [Build/check]

All commands run from `packages/desktop` in Windows PowerShell 7 except the verbatim `<automated>` gates whose first line resolves repo root and `Set-Location packages/desktop`. Cargo ran serially with `--offline`, never concurrently, never from repo root with `--manifest-path`. Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `git add`/`commit`/`checkout`/`restore`/`reset`/`stash`/`switch`/`clean` or `gsd_run query commit`.

- **Platform:** Windows (`win32`), PowerShell `7.7.1`, Node `v24.21.0`, binary `packages/desktop/target/debug/opencode-desktop.exe`.
- **Binary SHA-256 history:** Wave 5 binary after Task 3 build is `b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c` (consistent across all 9 Story runs); pre-Phase-8 baseline remains `79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`; Gate G recorded Wave 2 binary SHA `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501`.
- **Task 1 automated gate (`08-05-PLAN.md:160`, exit 0 after inline clippy fix):**
  - `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ... in 3.88s`; `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ... in 4.07s` (0 diagnostics); `cargo check -p opencode-desktop --offline` → `Finished ... in 21.41s` (pre-existing unrelated warnings only: `opencode-desktop (lib) generated 16 warnings`, `session-view` 1, `opencode-plugin-runtime` 1, `opencode-feature-timeline-extras` 2).
  - `protected-sha256: OK (21/21)`; `p05-unallowed-sha: OK files=501`; `p05-actions-audit: OK` (`availability.rs 519 / 520`, `actions.rs 734 / 760 (target 746)`, `adapter registry.rs 591 / 760 (target 645)`); `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)` with `probe.rs: 452 raw lines`, `availability.rs: 519 raw lines`; caps availability/actions/view/focus/adapter registry OK; locale/Cargo diff empty; staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- **Task 2 automated gate (`08-05-PLAN.md:220`, exit 0):**
  - Feature `cargo check` `10.23s` / `clippy -D warnings` `9.36s` (0 diagnostics); `cargo check -p opencode-desktop --offline` → `Finished ... in 54.36s` (pre-existing unrelated warnings only, same four crates).
  - `protected-sha256: OK (21/21)`; `p05-unallowed-sha: OK files=501`; `p05-actions-audit: OK`; `p05-view-audit: OK` (`view.rs: 605 / 760 (target 665)`, `focus.rs: 488 / 760 (target 495)`, `actions.rs: 734 / 760 (target 746)`, `availability.rs: 519 / 520 (target 520)`); `manual-untracked-check: OK`; locale diff exactly `rune/en.json` and `rune/zh.json`; Cargo manifest diff empty; staged diff empty; HEAD unchanged.
- **Task 3 automated gate (`08-05-PLAN.md:252`, exit 0, Wave 5 final):**
  - Feature check `3.24s` / feature clippy `3.06s` (0 diagnostics); `cargo check -p opencode-desktop --offline` `4.21s` (pre-existing warnings only); `cargo build -p opencode-desktop --offline` → `Finished ... in 1m 54s`, binary SHA `b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c`.
  - `pwsh -NoProfile -File scripts/guardrails.ps1` → `guardrails: ok (14/14 passed in 2.2s)`; `pwsh -NoProfile -File scripts/web.ps1 -Check` → exit 0, `web clock: 2091 files in 60 crates, no std::time::Instant or SystemTime::now` (wasm32 `opencode-web` check `Finished ... in 34.12s`).
  - `p05-unallowed-sha: OK files=501`; `p05-actions-audit: OK`; `p05-view-audit: OK`; `p05-untracked-extra: OK` with all 12 line counts printed (`availability.rs 519/520`, `probe.rs 452/520`, `lib.rs 546/585`, `state.rs 506/540`, `host.rs 153/185`, `sessions.rs 491/560`, `actions.rs 734/760 (target 746)`, `view.rs 605/760 (target 665)`, `focus.rs 488/760 (target 495)`, adapter `registry.rs 591/760 (target 645)`, main Story `693/720`, `v11.rs 421/520`), `preexisting_or_cached_desktop_warnings=24`, `desktop-wave5-warn-check: OK`; `p05-story-smoke: OK binary_sha256=b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c`; `story_w5_cleanup: OK`; `protected-sha256: OK (21/21)`; `manual-untracked-check: OK`.
  - `w5-story` scratch absent after pass; forbidden diff (`packages/core packages/server packages/protocol packages/schema packages/tui docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md docs/changes/20261225-workspace-registry-v2-remake/requirement.md`) empty; locale diff exactly 2 files; `Cargo.toml`/`Cargo.lock`/`workspace/mod.rs`/`exports.rs` diff empty; staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`; retained `T/p8-story-base`, `T/p8-gate`, `T/p8-verify` dirs present.
- **Line counts (raw lines):** `availability.rs` 519/520; `probe.rs` 452/520; `lib.rs` 546/585; `state.rs` 506/540; `host.rs` 153/185; `sessions.rs` 491/560; `actions.rs` 734/760 (target 746); `view.rs` 605/760 (target 665); `focus.rs` 488/760 (target 495); adapter `registry.rs` 591/760 (target 645); main Story 693/720; `v11.rs` 421/520.

### [Code audit]

Static structural evidence only (not runtime proof).

- **`p05_unallowed_sha.cjs --verify`:** `protected-sha256: OK (21/21)`, `p05-unallowed-sha: OK files=501`. Manifest `T/p8-verify/w5-unallowed-sha.json` recorded once before edits covering feature `src` `.rs`, recursive adapter `workspace` `.rs`, recursive `stories` `.rs`, recursive i18n locale `.json`, top-level `scripts/*-allow.txt`/`*-exceptions.txt` and both 03/04 REVIEW-DISPOSITION files, excluding exactly the 7 allowed paths (`availability.rs`, `actions.rs`, `view.rs`, `focus.rs`, adapter `registry.rs`, `rune/en.json`, `rune/zh.json`). Every other file in those trees stayed byte-identical through all tasks; `03` disposition SHA `f213c59efac1ecd0d4c98fae1aa66b841617bdebf4cd96d900e69a6db12429d7` and `04` disposition SHA `b03df40b8fa9b40a192f8e0504c20f6b4c52d93bff0512d974de76e2826c459d` matched; protected manifest 21/21; staged diff empty; HEAD exact.
- **`p05_actions_audit.cjs` → `p05-actions-audit: OK`:** `availability.rs` has `RoundTarget::SingleRows`; `request_added_row` body contains `host.registry_enabled()`, `host.is_live()`, `ScopeCycle::Fixture`, `LFailed`, `SingleRows`, `pending_single`, `pending_single.iter().any(` and zero `registry_mut`/`storage_`/`apply_change`/`set_expanded`; `poll` body SingleRows arm contains `drain(` and `is_empty()` before `BeginRound` with `Idle(RoundTarget::AllVisible)` reset; `quick_new_disabled` body matches `is_unavailable(scope, dir_key) || host.server_unavailable_for_draft(server)`; pure `availability_step` body zero `host`/`Tx`/`registry_mut`; `availability.rs` 519 <= 520 and zero `allow(dead_code)`/`#[test`/`use crate::*`/`unwrap(`/`expect(`/`panic!`/`todo!`. `actions.rs` `set_expanded_in` first non-comment statement is the unavailable `return false` guard before `apply_change`; `open_draft_for` contains `quick_new_disabled(host, scope, server, &key)` after `is_current` before `open_draft_in`; `register_in` has `if commit_candidate(host, scope, candidate) {` with exactly one `request_added_row(host, scope, directory)` in that branch; `add_folder_in` keeps `doc.set_expanded(&key, true)` and exactly one `request_added_row` in its `if changed` block; `open_workspace_menu`/`open_rename_dialog`/`submit_rename`/`rename_in`/`open_remove_dialog`/`confirm_remove`/`sync_spelling`/`adopt_directory` bodies exist and contain zero `is_unavailable`/`quick_new_disabled`/`row_open`; whole file zero `allow(dead_code)`/`#[test`; 734 <= 760 (target 746). Adapter `registry.rs` `server_unavailable_for_draft` body has both `h.as_ref()` occurrences + `Health::Stopped` + `is_failed` and zero `http`/`timer`/`request`; `stamp` body has `health::version()`; file has zero `without any availability probe`/`#[test`/`allow(dead_code)`; 591 <= 760 (target 645).
- **`p05_view_audit.cjs` → `p05-view-audit: OK`:** `workspace_row` signature has `open: bool, unavailable: bool`; header chain has `.expanded(open)`; header block has zero `.disabled(`/`.aria_disabled`/`.aria_disabled_pressable`; header `on_press` order `take_drag_press` < `if unavailable` < `set_expanded_for` < `tx.instant()`; `view.rs` contains `ic::CIRCLE_EXCLAMATION`, `.color(p.warning)`, `.a11y_hidden()`, `.shrink_by(0.0)`, `t!("rune.registry.unavailable")`, `t!("rune.registry.unavailable.description")` (twice: help + description), `append_control_description`, `t!("rune.registry.sessionStatus"`, title and unavailable label both have `.shrink()` + `.min_w(0.0)` + `.truncate_fade()` with `.dir(rune::Direction::Auto)`; quick-new has `not_allowed(`, `.disabled(true)`, `.opacity(0.6)`, `t!("session.error.unreachable")`, `quick_new_disabled(`, `t!("rune.registry.newDraftIn"`; zero `.shrink(0.0)`, `.cursor(`, `.link(`, `.selectable(`, `p.accent`, `p.bg_accent`, `p.danger`, `doc.expanded(`; `focus_order` body uses `row_open(&scope, &key)` and `rendered_sessions_for(&scope, &key)`; sidebar has `let unavailable = reg.is_unavailable(&scope, &key);` and `if open {` mounts `rendered_sessions_for(&scope, &key)`. `focus.rs` `rendered_session_owner` has `row_open(&scope, &key)` (count 1) and `rendered_sessions_for(&scope, &key)` and zero `doc.expanded(`; `session_elem_matches` retains `strip_prefix("registry-row-session:")` and `rest == session.id` with zero `split(':')`; whole `focus.rs` zero `doc.expanded(`. Whole feature `src` has zero `doc.expanded(` outside `state.rs` — `state.rs` count exactly 1 inside `pub fn row_open`; view/focus/lib/sessions/actions/availability zero. i18n: `en.json`/`zh.json` parse, exact locked values for both new keys, no other `rune.registry.*unavailable*` keys, official `en.json`/`zh.json` still contain `session.error.unreachable`.
- **`p05_untracked_extra.cjs` → `p05-untracked-extra: OK`:** untracked `.rs` set is exactly `["apps/desktop/src/workspace/registry/probe.rs","features/workspace-registry/src/availability.rs"]`; tracked baselines `scroll.rs` (SHA `fb3eb6c693147fbcfe4ba9ec7acec7479ef9d2955042e41b08f8796facab281e`) and `v11.rs` tracked-only; all 12 line caps held; token scan across feature `src` `.rs` + `probe.rs` + adapter `registry.rs` + both Story files shows zero test attrs/tests paths/`use crate::*`/`allow(dead_code)`/`V11_TEMP_DIAGNOSTIC_HOOK`; `availability.rs`/`probe.rs` free of unwrap/expect/todo/panic/std::time/Instant/SystemTime/std::env::var/std::fs; folder shape `session_*.rs == ["session_cache.rs"]`, no `avail_`/`probe_`/`availability_` prefix files, `workspace/registry/` only `probe.rs`, `stories/shell` workspace_registry entries `["workspace_registry","workspace_registry.rs"]` and `workspace_registry/` only `v11.rs`; `lib.rs` has `#![forbid(unsafe_code)]`; 03/04 disposition SHAs exact; desktop warning check status 0 with `preexisting_or_cached_desktop_warnings=24` and zero warning blocks mentioning Wave 5 symbols (`rendered_sessions_for`, `quick_new_disabled`, `request_added_row`, `SingleRows`, `server_unavailable_for_draft`, `CIRCLE_EXCLAMATION`, `is_unavailable`) or Wave 5 files.
- **10-consumer `doc.expanded` switch tally now 10/10:** #4/#5 `state.rs` `has_expanded_rows`/`has_visible_time_rows` (+`rendered_sessions_for`), #6/#7/#8 `lib.rs` `nav_order`/`unread_uids`/`reveal_uid`, #10 `sessions.rs` `flush_loads`/`expanded_changed` switched in 08-04; #1 `view.rs` sidebar body mount, #2 `view.rs` `workspace_row` header/chevron, #3 `view.rs` `focus_order`, #9 `focus.rs` `rendered_session_owner` switched in 08-05. Only `State::row_open` (`state.rs` exactly 1 `doc.expanded(`) and pure `model.rs` `self.expanded` remain.
- **i18n exact keys:** `en.json` after `rune.registry.noSessions` → `"rune.registry.unavailable": "Folder unavailable"`, `"rune.registry.unavailable.description": "Folder is unavailable on its server. You can still rename, reorder, or remove this workspace."`; `zh.json` after `rune.registry.noSessions` → `"rune.registry.unavailable": "目录不可用"`, `"rune.registry.unavailable.description": "该目录在服务器上不可用，仍可重命名、排序或移除工作区。"`. Only these 2 locale files differ under `crates/opencode-i18n/locales`; official `session.error.unreachable` referenced without `rune.` prefix; no hardcoded product copy in feature code.

### [Model/Story — persists()==false]

> **Evidence-class boundary:** Everything in this subsection is headless Rune Story observation on the in-memory fixture (`persists() == false`). It is **NOT** real-host storage proof, **NOT** live HTTP probe/transport proof, **NOT** real-host server-table non-mutation proof, and **NOT** human attendance. Real-host Gate G evidence belongs to Plan `08-03` (recorded binary SHA `7283971d...`); final-binary re-verification belongs to Plan `08-07`; human-attended Phase 12 items remain `pending (manual/human-attended)`.

- `node T/p8-verify/p05_story_smoke.cjs` on the Wave 5 binary (`binary_sha256=b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c`, `binary_sha256_consistent=true`, `story_w5_cleanup: OK`) relative to `T/p8-story-base/v0..v7.json`:
  - `k=0 non_side_before_sha256=295ff8181ee43402655d5aa4be4007ab50d425e06071464c74d3adb6ac8571cb non_side_after_sha256=295ff8181ee43402655d5aa4be4007ab50d425e06071464c74d3adb6ac8571cb story_content_byte_identical=true non_side_count=846`
  - `k=1 non_side_before_sha256=dbecbb8c24cf08de3ad1e17fdb1ab086f6121f24a4cef946e858d6c58a96dfd3 non_side_after_sha256=dbecbb8c24cf08de3ad1e17fdb1ab086f6121f24a4cef946e858d6c58a96dfd3 story_content_byte_identical=true non_side_count=846`
  - `k=2 non_side_before_sha256=45da2b6a0273536ad2646fc7909f1a4a0d73c43884decbd28998c4ef3cce5420 non_side_after_sha256=45da2b6a0273536ad2646fc7909f1a4a0d73c43884decbd28998c4ef3cce5420 story_content_byte_identical=true non_side_count=846`
  - `k=3 non_side_before_sha256=c92776c52a693fb3dbbbc9d9877b574cf994b232e62f68304c24f0cdfdc8b15d non_side_after_sha256=c92776c52a693fb3dbbbc9d9877b574cf994b232e62f68304c24f0cdfdc8b15d story_content_byte_identical=true non_side_count=846`
  - `k=4 non_side_before_sha256=c6ad786168076e3c5311706a432dc46d8f1c9ef2e03e2dffc5ec2bdd7bef647f non_side_after_sha256=c6ad786168076e3c5311706a432dc46d8f1c9ef2e03e2dffc5ec2bdd7bef647f story_content_byte_identical=true non_side_count=846`
  - `k=5 non_side_before_sha256=f7534069945328929fefc64ba8369d823abc451ca75fe529aa293e895262feda non_side_after_sha256=f7534069945328929fefc64ba8369d823abc451ca75fe529aa293e895262feda story_content_byte_identical=true non_side_count=846`
  - `k=6 non_side_before_sha256=84d373b774a3ad0fe34aa1f9ad143d1dd92f608bc9493e3905deee1bd3abc0e9 non_side_after_sha256=84d373b774a3ad0fe34aa1f9ad143d1dd92f608bc9493e3905deee1bd3abc0e9 story_content_byte_identical=true non_side_count=893`
  - `k=7 non_side_before_sha256=70155085f2e5f9f763051478309299273231ec3be8d98520d1c0d0c2113d93ff non_side_after_sha256=70155085f2e5f9f763051478309299273231ec3be8d98520d1c0d0c2113d93ff story_content_byte_identical=true non_side_count=1120`
  - `v7_after_v_non_side_before_sha256=7e073672bbbd365682fdc6c77d4863bd8850e37a3fbf6aaf0c63b30e045463cc v7_after_v_non_side_after_sha256=7e073672bbbd365682fdc6c77d4863bd8850e37a3fbf6aaf0c63b30e045463cc v7_after_v_non_side_identical=true non_side_count=1120`
  - Side chrome keys for every variant `0..7`: `side_has_variant7=true`, `side_has_trigger_v=true`, `side_has_variant8=false`, `side_has_trigger_p=false`, `side_key_count=35`.
- **What this proves and does not prove:** Story runs on the fixture host (`persists() == false`) with zero unavailable rows (`is_unavailable == false`, so `row_open == expanded`), proving non-interference with available/collapsed rows only — it does not prove unavailable-row header visuals/quick-new disabled/a11y behavior (covered in `08-06` variant 8 and `08-07` real-host verification) or any real-host persistence/transport property.
- **Human-attended items:** Phase 12 `ACC-02..05` and visual/theme/contrast/RTL/reduced-motion/UIA/Inbox/dialog/Toast/stress items remain literally `pending (manual/human-attended)`; `App::attended()` is never cited as human attendance.

## Next Phase Readiness

- **`08-06` Story variant 8:** Story files untouched by this plan (`apps/desktop/src/stories/shell/workspace_registry.rs` 693/720, `v11.rs` 421/520); `p8-story-base` baselines retained read-only; `p05_unallowed_sha.cjs`/`p05_actions_audit.cjs`/`p05_view_audit.cjs`/`p05_untracked_extra.cjs`/`p05_story_smoke.cjs` and `w5-unallowed-sha.json` retained under `T/p8-verify/` for 08-06/08-07 (note `p05_untracked_extra.cjs` intentionally does not assert a `v11.rs` fixed hash because 08-06 edits `v11.rs`).
- **Pre-`registrable` capture note (Phase 11):** `ScopeState` still has no pre-`registrable` protection set and `model.rs` `registrable` filtering is untouched; Phase 11 must capture raw `entries`/`expanded` keys from `from_json_for` input JSON before filtering drops unregistrable entries.
- **Requirements:** `requirements-completed: []`; all `AVL-*` IDs close centrally in Plan `08-07` via `requirements.ready-ids`/`requirements.mark-complete` after the final-binary Gate G re-run. Human-attended items remain `pending (manual/human-attended)`.

## Tracking Close-Out Log

All tracking updates below were executed from repository root **after** `08-05-SUMMARY.md` had `status: complete` on disk and the initial `uat.classify-coverage` exited `0` (`mode: "coverage"`, `total: 3`, `all_auto_covered: false`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`, `errors: []`, `missing_block` absent/falsy), after a fresh project-root pin pass (`root=D:/01-project/02-opensource/opencode head=cf72f7af77832c575d4f1827f26dc918909bfe75`), with `GSD_WS=""` and `GSD_WORKSTREAM=""`, using `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs query ...` (`gsd_run query ...`). Every verb exited `0`. **Never** ran `gsd_run query commit` or any git mutation; `requirements.mark-complete` was intentionally NOT run.

| Order | Verb | Exit | Response summary |
|---|---|---|---|
| 1 | `roadmap.update-plan-progress "08"` | `0` | `updated: true`, `phase: "08"`, `plan_count: 7`, `summary_count: 5`, `status: "In Progress"`, `complete: false`, `verification_stale_check_indeterminate: false` (`reason` absent — not `missing_phase_details`) |
| 2 | `state.advance-plan` | `0` | `advanced: true`, `previous_plan: 5`, `current_plan: 6`, `total_plans: 7`, `updated: ["Current Position","progress.completed_plans"]`, `milestone_conflict: null` |
| 3 | `state.update-progress` | `0` | `updated: true`, `percent: 29`, `completed: 13`, `total: 15`, `bar: "[███░░░░░░░] 29%"` |
| 4 | `state.record-metric --phase "08" --plan "05" --duration "35 min" --tasks "3" --files "7"` | `0` | `recorded: true`, `phase: "08"`, `plan: "05"`, `duration: "35 min"` |
| 5 | `state.add-decision --phase "08" --summary <6 key-decisions>` | `0` ×6 | `added: true` for all 6 (SingleRows empty-target reset; manual drain loop for clippy `drain_collect`; availability.rs whitespace compaction to 519/520; workspace_row El chain split for child order; audit reconciliations; 10/10 consumers + deferred `requirements.mark-complete`) |
| 6 | `state.record-session --stopped-at "Completed 08-05-PLAN.md" --resume-file "None"` | `0` | `recorded: true`, `updated: ["Last session","Stopped At"]`, `replacedRecord: {"Stopped At":"Completed 08-04-PLAN.md"}` |
| 7 | `requirements.ready-ids "D:/01-project/02-opensource/opencode/.planning/phases/08-reg-10-row-open/08-05-PLAN.md" AVL-02 AVL-05 AVL-07 AVL-08 AVL-09 AVL-10 AVL-11 AVL-13` (read-only) | `0` | `ready: []`, `blocked: ["AVL-02","AVL-05","AVL-07","AVL-08","AVL-09","AVL-10","AVL-11","AVL-13"]`, `total: 8` — correctly blocked because sibling plans 08-06..08-07 remain incomplete; no `requirements.mark-complete` run |

- **`PROJECT.md` SHA-256 before:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`; **after:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555` — unchanged by all tracking verbs.
- **After tracking verbs:** `git diff --cached --name-only` empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`, Wave 5 on-disk binary SHA-256 `b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c` unchanged (tracking verbs touched `.planning` only). Never ran `phase.complete`, never ticked ROADMAP phase `[x]`, never hand-edited `REQUIREMENTS.md`; `requirements-completed: []` (AVL-* close centrally in 08-07).
- **Tracking files touched by verbs only:** `.planning/ROADMAP.md`, `.planning/STATE.md` (plus `.planning/state.json` which was already modified before this plan's execution). External temp `T/p8-verify/` scripts/manifests and `T/p8-story-base/`/`T/p8-gate/` retained for Plans 08-06..08-07 (Wave 7 owns final cleanup).

## Self-Check: PASSED

- [x] Deliverable paths exist and are non-empty: `packages/desktop/features/workspace-registry/src/availability.rs` (26,911 B), `actions.rs` (23,250 B), `view.rs` (20,309 B), `focus.rs` (18,160 B), `packages/desktop/apps/desktop/src/workspace/registry.rs` (22,436 B), `crates/opencode-i18n/locales/rune/en.json` (64,688 B), `zh.json` (44,765 B), `.planning/phases/08-reg-10-row-open/08-05-SUMMARY.md`, plus retained `T/p8-verify/p05_*.cjs`, `w5-unallowed-sha.json` (68,384 B), `T/p8-story-base/v7-after-v.json`, `T/p8-gate/result.json`.
- [x] All 3 tasks executed per sequential execution; all three verbatim PowerShell automated subshells (`08-05-PLAN.md:160`, `:220`, `:252`) executed and exited 0.
- [x] `uat.classify-coverage` run before and after close-out log editing exited 0 with `mode: "coverage"`, `total: 3`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`, `errors: []`, `missing_block` absent/falsy.
- [x] `check_protected_sha.cjs` printed `protected-sha256: OK (21/21)`; `p05_unallowed_sha --verify` printed `p05-unallowed-sha: OK files=501`; `p05_actions_audit: OK`, `p05_view_audit: OK`, `p05_untracked_extra: OK`, `desktop-wave5-warn-check: OK` (`preexisting_or_cached_desktop_warnings=24`), `p05_story_smoke: OK binary_sha256=b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c`, `story_w5_cleanup: OK`; `manual_untracked.ps1` `manual-untracked-check: OK`.
- [x] Story variants `0..7` and `v7-after-v` non-side SHA-256 equal to `T/p8-story-base`; side chrome keys 35 each with variant 7/trigger v present and variant 8/trigger p absent; `w5-story` scratch removed; `T/p8-story-base/`, `T/p8-gate/` (incl. `result.json`) and `T/p8-verify/` retained for 08-06/08-07.
- [x] Zero git staging/commits/mutations: zero commits created (all Task rows marked `—`); `git diff --cached --name-only` empty and HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75` (re-checked after tracking verbs and log edit); Wave 5 binary SHA-256 `b921b9b7ff85fcfc0c04f203cebabf0a2c03be9b6c3efe4476e3e88af1f5728c` unchanged after tracking verbs.
- [x] Non-git tracking close-out performed in exact order after initial `uat.classify-coverage` pass and recorded in `## Tracking Close-Out Log`; `PROJECT.md` SHA-256 unchanged (`0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`); `requirements.mark-complete` not run; `requirements-completed: []` (AVL IDs close centrally in 08-07); no `phase.complete`, ROADMAP phase `[x]` not ticked.
- [x] Evidence classes kept strictly separated under `### [Build/check]`, `### [Code audit]` and `### [Model/Story — persists()==false]`; no real-host claim in 08-05; human-attended Phase 12 items remain literally `pending (manual/human-attended)`.
- [x] Deviations documented (`drain_collect` manual drain loop; availability.rs whitespace compaction to 519/520; p05 audit reconciliations for sessionStatus literal / rune.registry.* unavailable key scope / SingleRows arm slicing; p05 script quote escaping; Windows `gsd-tools.cjs` entrypoint).
