---
phase: 08-reg-10-row-open
plan: "04"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, row-open, open-keys, session-load-domain, m-04, AVL-02, AVL-12]
requires:
  - phase: 08-reg-10-row-open (Plan 08-03, Wave 3)
    provides: "Gate G PASS on exact Wave 2 binary SHA 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501 with gate_g_pass true, retained T/p8-gate result.json/build-info.json and T/p8-story-base/T/p8-verify baselines"
  - phase: 08-reg-10-row-open (Plans 08-01/08-02, Waves 1-2)
    provides: "State::is_unavailable, State::row_open, State::open_keys and ScopeAvailability driver wired into after_stream/session_reconnected"
provides:
  - "State::rendered_sessions_for (row_open gated sessions_for slice) plus state.rs has_expanded_rows/has_visible_time_rows and lib.rs nav_order/unread_uids/reveal_uid switched to row_open"
  - "sessions.rs flush_loads open_keys M-04 load domain with open_ordered visible-order request loops, expanded_changed effective_open/protected open_keys, and reconnect probe (all visible) vs session reload (open rows only) separation"
affects:
  - "08-05 remaining view/focus consumers (view sidebar body mount and workspace_row header open/chevron, view focus_order, focus.rs rendered_session_owner) plus quick-new and action guards"
  - "08-07 final-binary Gate G re-run and central AVL-* requirement close-out"
actuals:
  tokens: 13977
  basis: touched
  tasks: 3
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - "No-git sequential execution: zero git mutations/commits, commits 0 top-level and actuals, no plan_head_before/plan_head_after, all edits left uncommitted"
    - "Gate G precondition bound to recorded binary SHA before any Batch 8B edit with a persisted external-temp precondition record re-verified by every task gate"
    - "open_keys HashSet membership/protected domain plus open_ordered Vec doc.visible() order for deterministic request loops and M-04 retention (visible_set) vs load (open_keys) pairing"
    - "External-temp Node crypto SHA-256 manifests and PowerShell static gates with retained T/p8-verify scripts for 08-05..08-07"
key-files:
  created: []
  modified:
    - "packages/desktop/features/workspace-registry/src/state.rs"
    - "packages/desktop/features/workspace-registry/src/sessions.rs"
    - "packages/desktop/features/workspace-registry/src/lib.rs"
key-decisions:
  - "Pre-edit Gate G binary SHA precondition bound and recorded in T/p8-verify/w4-gate-g-precondition.json before any 8B source edit; --verify-record re-verifies the SUMMARY/result.json/build-info.json chain without comparing rebuilt binaries"
  - "open_ordered Vec in doc.visible() order alongside open_keys HashSet so reconnect reload, dirty refresh and lazy-load request loops iterate visible order deterministically while all request_row protected sets and membership tests use open_keys"
  - "entries, dir_lru, dirty and row_index retention kept on visible_set per M-04 so unavailable or collapsed rows keep cached snapshots in memory without fetching"
  - "expanded_changed derives effective_open from expanded and row_open so non-open rows cancel lingering Requested entries and the protected set equals State::open_keys"
  - "row_index is rebuilt only from open applied_keys (subset of requested_keys subset of open_keys) during reconnect reload while pre-existing row_index retention stays visible_set guarded"
patterns-established:
  - "Precondition record binds an evidence chain to an on-disk binary SHA at check time; later rebuilds verify the record, not the current binary"
  - "M-04 domain pairing enforced by executable static audit plus clippy -D warnings at task boundaries and Story 0..7 non-side SHA identity on the rebuilt Wave 4 binary"
  - "Separated evidence headings [Build/check], [Code audit], [Model/Story — persists()==false] with explicit no real-host/human-attended claims"
requirements-completed: []
coverage:
  - id: D1
    description: "Full Windows static/build [Build/check] gates and all three verbatim PowerShell automated subshells: feature cargo check/clippy -D warnings zero warnings, desktop cargo check/build, guardrails 14/14, web.ps1 -Check clock marker, verbatim PITFALLS 1.1 manual untracked check, protected 21/21 SHA, line caps, forbidden/staged diffs empty, HEAD unchanged"
    requirement: null
    verification:
      - kind: other
        ref: "Task 1, Task 2 and Task 3 verbatim PowerShell automated subshells exited 0: feature clippy 0 diagnostics (4.04s/3.59s/2.98s), desktop cargo build produced Wave 4 binary SHA-256 70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a, guardrails 14/14 passed in 2.1s, web.ps1 -Check exit 0 with web clock 2091 files in 60 crates no std::time::Instant or SystemTime::now, manual-untracked-check OK, protected-sha256 OK (21/21), line caps 505/520 452/520 546/585 506/540 153/185 491/560 726/760 552/760 487/760 585/645, git diff --cached empty, HEAD cf72f7af77832c575d4f1827f26dc918909bfe75"
        status: pass
    human_judgment: false
  - id: D2
    description: "[Code audit] Gate G precondition chain and record, unallowed-file 503-entry SHA manifest byte identity, pre-8A file and 03/04 disposition hashes, p04_state_lib_audit and p04_sessions_audit M-04 pairings and consumer switch, p04_untracked_extra token/folder-shape/untracked checks"
    requirement: null
    verification:
      - kind: other
        ref: "node T/p8-verify/p04_gate_g_precondition.cjs --pre-edit printed PRE-EDIT OK sha256 7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501 before edits and --verify-record printed OK in every gate; node T/p8-verify/p04_unallowed_sha.cjs --verify printed OK files 503 with only 3 files_modified paths allowed; p04_state_lib_audit.cjs printed p04-state-lib-audit OK; p04_sessions_audit.cjs printed p04-sessions-audit OK; p04_untracked_extra.cjs printed p04-untracked-extra OK and desktop-wave4-warn-check OK with 24 pre-existing or cached warning blocks"
        status: pass
    human_judgment: false
  - id: D3
    description: "[Model/Story — persists()==false] p04_story_smoke.cjs on the Wave 4 binary: all 8 Story variants 0..7 non-side element arrays byte-identical to T/p8-story-base baselines, v7-after-v non-side identical, side chrome keys unchanged (variant 7 and trigger v present, variant 8 and trigger p absent), binary SHA consistent across runs and w4-story scratch cleaned"
    requirement: null
    verification:
      - kind: other
        ref: "node T/p8-verify/p04_story_smoke.cjs printed p04-story-smoke OK binary_sha256 70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a and story_w4_cleanup OK; variants 0..7 non-side SHA pairs equal (v0 295ff818, v1 dbecbb8c, v2 45da2b6a, v3 c92776c5, v4 c6ad7861, v5 f7534069, v6 84d373b7, v7 70155085) with counts 846/846/846/846/846/846/893/1120, v7_after_v_non_side_identical true, side_key_count 35 each"
        status: pass
    human_judgment: true
    rationale: "Headless Rune Story runs on the in-memory fixture with persists() == false; they prove only non-interference of Story variant 0..7 rendering where is_unavailable is false (row_open equals expanded) and never constitute human-attended visual, UIA, theme, RTL or reduced-motion acceptance. Unavailable visual/body behavior is verified later in 08-06 variant 8 and 08-07 real-host matrix; real-host Gate G evidence was owned by 08-03 and final-binary re-verification belongs to 08-07."
duration: 45 min
completed: 2026-12-31
status: complete
---

# Phase 08 Plan 04: Batch 8B Wave 4 non-view `row_open`/`open_keys` consumers Summary

**Switched six of the ten `doc.expanded` consumer sites to `row_open`/`open_keys` across `state.rs`, `sessions.rs` and `lib.rs` on top of the recorded Gate G pass (`State::rendered_sessions_for` + stamp predicates + nav functions + M-04 `flush_loads`/`expanded_changed` session-load domain with `open_ordered` visible-order loops), passing every verbatim Windows static gate, audit and Story 0..7 non-side baseline with zero git mutations and HEAD unchanged.**

## Performance

- **Duration:** ~45 min
- **Started / Completed:** 2026-12-31 (UTC; non-git tracking close-out same session)
- **Tasks:** 3/3
- **Files modified:** 3 repository source files (`packages/desktop/features/workspace-registry/src/state.rs`, `sessions.rs`, `lib.rs`) + this SUMMARY; one planning-artifact YAML quoting fix in `08-03-SUMMARY.md` (see Deviations); external-temp audit scripts/manifests retained in `T/p8-verify/` (`T` = approved external temp root `<external-temp>/opencode`). Zero commits.
- **Actuals (tokens):** `13977` = chars/4 over the three touched source files (`state.rs` 16,516 B, `sessions.rs` 17,709 B, `lib.rs` 21,683 B; total 55,908 B / 4), `basis: touched`.

## Accomplishments

- D1 `[Build/check]`: Passed the verbatim Task 1, Task 2 and Task 3 Windows PowerShell 7 automated subshells (all exit 0): feature `cargo check` and `clippy --no-deps -- -D warnings` (0 diagnostics at every gate), desktop `cargo check` and `cargo build --offline` (Wave 4 binary SHA-256 `70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a`), `pwsh -NoProfile -File scripts/guardrails.ps1` `14/14 passed`, `pwsh -NoProfile -File scripts/web.ps1 -Check` exit 0 with `no std::time::Instant or SystemTime::now`, verbatim PITFALLS section 1.1 `manual_untracked.ps1` `manual-untracked-check: OK`, `protected-sha256: OK (21/21)`, all ten line caps OK, forbidden/staged diffs empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- D2 `[Code audit]`: `p04_gate_g_precondition.cjs --pre-edit` printed `p04-gate-g-precondition: PRE-EDIT OK sha256=7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` before any 8B source edit and wrote `T/p8-verify/w4-gate-g-precondition.json`; `p04_gate_g_precondition.cjs --verify-record` printed `p04-gate-g-precondition: OK` in all three gates; `p04_unallowed_sha.cjs` recorded 503 files before edits and `--verify` printed `p04-unallowed-sha: OK files=503` after every task (only the three `files_modified` paths differ; pre-8A `view.rs`/`focus.rs`/`actions.rs`/`en.json`/`zh.json` hashes and `03`/`04` disposition SHAs unchanged); `p04_state_lib_audit.cjs` printed `p04-state-lib-audit: OK`; `p04_sessions_audit.cjs` printed `p04-sessions-audit: OK`; `p04_untracked_extra.cjs` printed `p04-untracked-extra: OK` and `desktop-wave4-warn-check: OK` (`preexisting_or_cached_desktop_warnings=24`).
- D3 `[Model/Story — persists()==false]`: `p04_story_smoke.cjs` printed `p04-story-smoke: OK binary_sha256=70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a` and `story_w4_cleanup: OK`: variants `0..7` non-side element arrays and SHA-256 identical to `T/p8-story-base/v0..v7.json`, `v7-after-v` non-side identical to `T/p8-story-base/v7-after-v.json`, side chrome keys unchanged (`playground-variant-7`/`playground-trigger-v` present, `playground-variant-8`/`playground-trigger-p` absent, 35 side keys each), binary SHA consistent across runs.

## Files Created/Modified

- **Repository source files modified (exact `files_modified` set, no others):**
  - `packages/desktop/features/workspace-registry/src/state.rs` (506 raw lines; cap 540) — added `pub(crate) fn rendered_sessions_for(&self, scope, dir_key) -> Rc<[RegistrySession]>` (`if self.row_open(scope, dir_key) { self.sessions_for(scope, dir_key) } else { Rc::from(Vec::new()) }`) immediately after `sessions_for`; switched `has_expanded_rows` (name and exact signature unchanged) to `reg.row_open(&scope, &key)` and `has_visible_time_rows` to `reg.row_open(&scope, &key)` plus `!reg.rendered_sessions_for(&scope, &key).is_empty()`; `is_unavailable`, `row_open`, `open_keys` untouched; zero `registry_mut`/`set_expanded`/`storage_write_json`/`apply_change`.
  - `packages/desktop/features/workspace-registry/src/sessions.rs` (491 raw lines; cap 560) — `expanded_changed` now computes `effective_open = expanded && host.registry().row_open(scope, key)` for `needs_mutation`, `protected` (built from `host.registry().open_keys(scope)`) and the final request branch, keeping non-open `Requested` cancellation; `flush_loads` computes `(visible_set, open_keys, open_ordered)` via `reg.open_keys(&scope)` before any `sessions.borrow()` with `open_ordered` in `doc.visible()` order, gates `current_stamp` on `open_keys.is_empty()`, and applies the M-04 domain pairs (visible_set retention for entries/dir_lru/dirty/row_index; open_keys for cancel/dirty refresh/lazy load/stamp refresh/trim/requested_keys/group/apply; `&open_ordered` loops with `store.request_row(key, &open_keys)`); `session_reconnected` and `session_event` bodies preserved (single `registry_mut`, `store.reload = Pending`, `drop(store)`, `request_reconnect_round`); stale `Phase 8 will switch` comment replaced.
  - `packages/desktop/features/workspace-registry/src/lib.rs` (546 raw lines; cap 585) — `nav_order`, `unread_uids`, `reveal_uid` use `let reg = host.registry();`, skip `!reg.row_open(&scope, &key)`, read `reg.rendered_sessions_for(&scope, &key)`, preserving `seen` dedup, status matches and the exact `reveal_uid` `scroll_into_view_in(view::scroll_key(&scope), format!("registry-row-session:{key}:{}", session.id))` + `return true` / final `false`; `after_stream`, `poll_host_steps`, availability wiring and exports untouched.
- **Planning artifacts:** `.planning/phases/08-reg-10-row-open/08-04-SUMMARY.md` created (this file); `.planning/phases/08-reg-10-row-open/08-03-SUMMARY.md` minimally corrected (one `patterns` list scalar wrapped in double quotes so gsd-tools `frontmatter.get` can parse its frontmatter; recorded values unchanged — see Deviations). `.planning/ROADMAP.md` and `.planning/STATE.md` updated after `status: complete` via non-git `gsd-tools.cjs query` verbs only (never `gsd_run query commit`); `.planning/PROJECT.md` and `.planning/REQUIREMENTS.md` never modified (`requirements-completed: []`; `requirements.mark-complete` intentionally NOT run).
- **External-temp only (not repository files; retained in `T/p8-verify/` for 08-05..08-07):** `p04_gate_g_precondition.cjs`, `p04_unallowed_sha.cjs`, `p04_state_lib_audit.cjs`, `p04_sessions_audit.cjs`, `p04_untracked_extra.cjs`, `p04_story_smoke.cjs`, `w4-gate-g-precondition.json`, `w4-unallowed-sha.json` (503 entries). `T/p8-story-base/`, `T/p8-gate/` and all prior `p01_*`/`p02_*` scripts/manifests were left intact (never deleted or re-captured); `w4-story` scratch created and removed by the Story smoke script.

## Task Commits

No commits were created because root `AGENTS.md` and the orchestrator override forbid `git add`/`git commit` and every git mutation; all edits (the three modified `.rs` files, the `08-03-SUMMARY.md` quoting fix and this SUMMARY) are left uncommitted, `git diff --cached --name-only` was empty after every task/gate and HEAD stayed `cf72f7af77832c575d4f1827f26dc918909bfe75`.

1. **Task 1: Verify Gate G precondition and switch state.rs and lib.rs non-session consumers to row_open** — `—` (not committed by instruction)
2. **Task 2: Switch sessions.rs flush_loads and expanded_changed to open_keys with M-04 pairing** — `—` (not committed by instruction)
3. **Task 3: Run full static gates, source scope guards and Story 0..7 non-side regression on Wave 4 binary** — `—` (not committed by instruction)

## Decisions Made

- Pre-edit Gate G binary SHA precondition bound and recorded in `T/p8-verify/w4-gate-g-precondition.json` before any 8B source edit; `--verify-record` re-verifies the `08-03-SUMMARY.md` / `result.json` / `build-info.json` chain without comparing rebuilt binaries (later tasks legitimately rebuild the desktop binary).
- `open_ordered: Vec<String>` in `doc.visible()` order alongside `open_keys: HashSet<String>` so reconnect reload, dirty refresh and lazy-load request loops iterate visible order deterministically while all `request_row` protected sets and membership tests use `open_keys`.
- `entries`, `dir_lru`, `dirty` and `row_index` retention kept on `visible_set` per M-04 so unavailable/collapsed rows keep cached snapshots in memory without fetching; `row_index` is rebuilt only from open `applied_keys`.
- `expanded_changed` derives `effective_open` from `expanded && row_open` so non-open rows cancel lingering `Requested` entries and the protected set equals `State::open_keys`.
- `current_stamp` is `None` when `open_keys` is empty, so all-collapsed/unavailable scopes never call `host.session_stamp`.

## Deviations from Plan

1. **[Rule 3 - Blocking] `08-03-SUMMARY.md` frontmatter YAML quoting fix** — `node gsd-tools.cjs query frontmatter.get ... 08-03-SUMMARY.md` returned `Frontmatter is not parseable YAML`, because the `patterns` list item (frontmatter line 22) contained an unquoted `: ` sequence (`` `commits: 0` ``) and parsed as a mapping. Wrapped that single scalar in double quotes (no value changed) before running `--pre-edit`; afterwards `frontmatter.get` returns `"complete"`, `"true"`, and the Gate G SHA. This is a planning artifact edit outside the three source files; recorded here for audit. (`08-01-SUMMARY.md` and `08-02-SUMMARY.md` remain unparseable by gsd-tools but are not read by this plan; `08-04-SUMMARY.md` frontmatter was written valid and verified parseable.)
2. **[Rule 1 - Tool semantics] `getFm` boolean normalization** — gsd-tools parses frontmatter under its failsafe YAML schema, so `frontmatter.get ... gate_g_pass --raw` returns the JSON string `"true"` rather than a boolean. `p04_gate_g_precondition.cjs` `getFm` maps `'true'`/`'false'` to JS booleans (and treats an `{error}` response as failure) so the plan's `gate_g_pass === true` check holds on the real tool output.
3. **[Rule 1 - Plan audit reconciliation] `p04_state_lib_audit.cjs` scope of zero-write tokens** — the plan grouped zero `storage_write_json`/`apply_change(`/`set_expanded(` with `state.rs` only, and the audit applies those to `state.rs` only because `lib.rs` legitimately contains the pre-existing `host.storage_write_json(...)` in `hydrate_scope`; `allow(dead_code)` and `#[test` are checked on both files.
4. **[Rule 1 - Plan audit reconciliation] `needs_work` `open_keys` disjunct count** — plan prose asked for at least 6 `open_keys` occurrences in `needs_work`, but the M-04 table defines exactly 5 `open_keys` disjuncts (non-open `Requested` cancellation, dirty refresh, lazy load, `Loaded` stamp check, `directory_trim_needed`). `p04_sessions_audit.cjs` enforces explicit pattern checks for each of the five plus a count of at least 5; source code follows the M-04 table without padding.
5. **[Rule 1 - Plan typo reconciliation] Story side-chrome predicate** — actual Rune tree paths are `rune-frame/playground/playground-side...`; the plan's literal `startsWith('playground/playground-side')` matches zero elements on this host. `p04_story_smoke.cjs` uses the segment-aware predicate (`startsWith` OR `/playground-side/` OR endsWith `/playground-side`), matching the same finding recorded in `08-01`/`08-02` SUMMARYs; non-side equality and side key-set gates are both enforced (35 side keys each).
6. **Tooling path** — On this Windows host `gsd_run` is `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs`; audit scripts/manifests live under the approved external temp root.

## Issues Encountered

- The only blocking issue was the unparseable YAML frontmatter in `08-03-SUMMARY.md` described in Deviations #1; fixed minimally before any 8B source edit. The Gate G chain itself on disk was already valid (`result.json` `gate_g_pass: true`, `binary_sha256` `7283971d...`; `build-info.json` `static_gates_pass: true`, `binary_sha256` `7283971d...`; on-disk binary SHA `7283971d...`).
- All three task gates passed on their first execution after the edits; no compile/clippy/audit failures required source corrections. No blockers; no auth gates.

## User Setup Required

None - no external service configuration required.

## Evidence

### [Build/check]

All commands run from `packages/desktop` in Windows PowerShell 7 except the verbatim automated subshells whose first line resolves repo root and `Set-Location packages/desktop`. Cargo ran serially with `--offline`, never concurrently, never from repo root with `--manifest-path`. Zero `cargo test`, zero tests added, zero `#[allow(...)]` added, zero `git add`/`commit`/`checkout`/`restore`/`reset`/`stash`/`switch`/`clean` or `gsd_run query commit`.

- **Platform:** Windows (`win32`), PowerShell `7.7.1`, Node `v24.21.0`, binary `packages/desktop/target/debug/opencode-desktop.exe`.
- **Binary SHA-256 history:** Gate G recorded Wave 2 binary `7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501` (on-disk binary matched at `--pre-edit` check); after Task 3 `cargo build` the Wave 4 binary SHA-256 is `70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a` (consistent before/after all 9 Story runs and unchanged after tracking close-out; pre-Phase-8 baseline remains `79f49b9f9ccbdd3b5b264f5af3c2aa10fc55c48c30091400bbd04d90d8ffca4e`).
- **Task 1 automated gate (exit 0):**
  - `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ... in 4.00s`; `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ... in 4.04s` (0 diagnostics).
  - `p04-gate-g-precondition: OK`; `protected-sha256: OK (21/21)`; `p04-unallowed-sha: OK files=503`; `p04-state-lib-audit: OK`; `manual_untracked.ps1` → `apps/desktop/src/workspace/registry/probe.rs: 452 raw lines`, `features/workspace-registry/src/availability.rs: 505 raw lines`, `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`; line caps OK (state.rs 506/540, lib.rs 546/585, sessions.rs 499/540 before Task 2, host.rs 153/185, availability.rs 505/520, probe.rs 452/520, view.rs 552/760, focus.rs 487/760, actions.rs 726/760, adapter registry.rs 585/645); staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.
- **Task 2 automated gate (exit 0):**
  - Feature check `3.85s`; feature clippy `3.59s` (0 diagnostics); `cargo check -p opencode-desktop --offline` → `Finished ... in 20.36s` with pre-existing unrelated warnings only (`opencode-desktop (lib) generated 16 warnings`, `session-view` 1, `opencode-plugin-runtime` 1, `opencode-feature-timeline-extras` 2; zero warnings touching workspace-registry files or Wave 4 symbols).
  - `p04-sessions-audit: OK`; `protected-sha256: OK (21/21)`; `p04-unallowed-sha: OK files=503`; `p04-gate-g-precondition: OK`; `manual-untracked-check: OK`; sessions.rs `491/560`; staged diff empty; HEAD unchanged.
- **Task 3 automated gate (exit 0, final Wave 4):**
  - Feature check `3.01s`; feature clippy `2.98s` (0 diagnostics); `cargo check -p opencode-desktop --offline` → `Finished ... in 4.13s` (pre-existing warnings only); `cargo build -p opencode-desktop --offline` → `Finished ... in 43.46s`, binary SHA `70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a`.
  - `pwsh -NoProfile -File scripts/guardrails.ps1` → exit 0, `guardrails: ok (14/14 passed in 2.1s)` (the verbatim gate enforces exit 0 and the `14/14 passed` marker; exact line captured in a follow-up read-only run).
  - `pwsh -NoProfile -File scripts/web.ps1 -Check` → exit 0, `web clock: 2091 files in 60 crates, no std::time::Instant or SystemTime::now` (the verbatim gate enforces exit 0 and the clock-clean marker; exact marker line captured in a follow-up read-only run).
  - `p04-unallowed-sha: OK files=503`; `p04-gate-g-precondition: OK`; `p04-state-lib-audit: OK`; `p04-sessions-audit: OK`; `p04-untracked-extra: OK` with all ten line counts printed (`availability.rs 505/520`, `probe.rs 452/520`, `lib.rs 546/585`, `state.rs 506/540`, `host.rs 153/185`, `sessions.rs 491/560`, `actions.rs 726/760`, `view.rs 552/760`, `focus.rs 487/760`, adapter `registry.rs 585/645`), `preexisting_or_cached_desktop_warnings=24`, `desktop-wave4-warn-check: OK`; `p04-story-smoke: OK binary_sha256=70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a`; `story_w4_cleanup: OK`; `protected-sha256: OK (21/21)`; `manual-untracked-check: OK`.
  - `w4-story` scratch absent after pass; `T/p8-story-base/v7-after-v.json` and `T/p8-gate/result.json` present; forbidden diff (`packages/core packages/server packages/protocol packages/schema packages/tui docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md docs/changes/20261225-workspace-registry-v2-remake/requirement.md`) empty; staged diff empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`.

### [Code audit]

Static structural evidence only (not runtime proof).

- **Gate G precondition:** `node T/p8-verify/p04_gate_g_precondition.cjs --pre-edit` exited 0 before any repository edit and printed `p04-gate-g-precondition: PRE-EDIT OK sha256=7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501`; record `T/p8-verify/w4-gate-g-precondition.json` = `{"schema":"p8-w4-gate-g-precondition-v1","checked_before_8b_edits":true,"binary_sha_matched_at_check":true,"status":"complete","gate_g_pass":true,"gate_g_binary_sha256":"7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501","on_disk_binary_sha_at_check":"7283971d6dc5331e3e1c2bb0152fb2ed2a7efb804b23e974184f268d63248501"}`; `--verify-record` printed `p04-gate-g-precondition: OK` in Task 1, Task 2 and Task 3 gates (full `08-03-SUMMARY` status/gate_g_pass/gate_g_binary_sha256 → `result.json` → `build-info.json` chain).
- **Unallowed manifest:** recorded before source edits with 503 entries (feature `src` `.rs`, recursive adapter `workspace` `.rs`, recursive `stories` `.rs`, recursive i18n locale `.json`, top-level `scripts/*-allow.txt`/`*-exceptions.txt` minus the 3 allowed paths); `--verify` printed `p04-unallowed-sha: OK files=503` after every task — only `state.rs`, `sessions.rs`, `lib.rs` differ from Wave 4 start; hardcoded pre-8A SHA-256 unchanged: `view.rs` `f3a3390ca61f245e0b95e49fb0282882937dad314de70944eec930ed66a5121e`, `focus.rs` `a7edddc84553936b5b425966e46fa655c1ace4bfce18fc3cbcad3b7cd6fdf907`, `actions.rs` `beb50027c28bd14c64dfbcca0f71d835e7081c0425f9dd49695ebd846e406de8`, `rune/en.json` `0f9412edd1c1e865136a73fba80e26343f2c1d75ec760df21b22d15c1456e4d8`, `rune/zh.json` `eda52cbbdd722382696afb2a537799647004ed1c89de6c140ab3812940871a9d`; historical dispositions unchanged (`03` `f213c59efac1ecd0d4c98fae1aa66b841617bdebf4cd96d900e69a6db12429d7`, `04` `b03df40b8fa9b40a192f8e0504c20f6b4c52d93bff0512d974de76e2826c459d`). `protected-sha256.txt` 21/21 OK.
- **`p04-state-lib-audit: OK`:** `State::rendered_sessions_for` is `pub(crate)` with body `if self.row_open(scope, dir_key) { self.sessions_for(scope, dir_key) } else { Rc::from(Vec::new()) }`; `has_expanded_rows` signature `pub fn has_expanded_rows(host: &dyn WorkspaceRegistryHost) -> bool` unchanged and body uses `reg.row_open(&scope, &key)` with zero `doc.expanded(` / `registry_mut`; `has_visible_time_rows` uses `reg.row_open(&scope, &key)` and `!reg.rendered_sessions_for(&scope, &key).is_empty()` with zero direct `sessions_for`; whole `state.rs` has exactly 1 `doc.expanded(` occurrence, inside `row_open` (`self.get(scope).is_some_and(|doc| doc.expanded(key)) && !self.is_unavailable(scope, key)`); `is_unavailable` (`row_forces_closed(key)`) and `open_keys` (`self.row_open(scope, key)`) bodies intact; `state.rs` zero `storage_write_json`/`apply_change(`/`set_expanded(`/`allow(dead_code)`/`#[test`; `lib.rs` `nav_order`/`unread_uids`/`reveal_uid` use `row_open(&scope, &key)` and `rendered_sessions_for(&scope, &key)` with zero `doc.expanded(`, zero direct `sessions_for`, zero `registry_mut`; `reveal_uid` retains `scroll_into_view_in`, `view::scroll_key(&scope)` and final `false`; `lib.rs` whole-file `doc.expanded(` count 0; Wave 2 markers retained (`flush_probe_wake_cancels` ×3, `sessions::flush_loads` ×1, `crate::availability::poll(`); `#![forbid(unsafe_code)]` present.
- **10-consumer switch tally after 08-04:** 6 of 10 `doc.expanded` consumer sites switched — `state.rs` `has_expanded_rows` (#4) and `has_visible_time_rows` (#5), `lib.rs` `nav_order` (#6), `unread_uids` (#7), `reveal_uid` (#8), and `sessions.rs` `flush_loads`/`expanded_changed` load domain (#10); the 4 remaining sites in `view.rs` (#1 body mount + sessions read, #2 `workspace_row` header open/chevron, #3 `focus_order`) and `focus.rs` (#9 `rendered_session_owner`) are intentionally still on `doc.expanded` until `08-05`.
- **`p04-sessions-audit: OK`:** `flush_loads` declares `let (visible_set, open_keys, open_ordered)` before the first `.sessions.borrow()`, with `reg.open_keys(&scope)` and `open_ordered.push(key)` inside the block and `current_stamp` between the tuple declaration and first borrow; `current_stamp` gated on `if open_keys.is_empty()` with `host.session_stamp(&server)`; M-04 pair table verified:
  - `entries`/`dir_lru` retention `visible_set` both sides; `dirty` retention `visible_set`; `row_index` retention `visible_set` (`!visible_set.contains` count 3 in `needs_work`); `row_index` rebuilt only from open `applied_keys`.
  - Non-open `Requested` cancellation predicate and filter both `!open_keys.contains`; `store.cancel_request(&key)` present.
  - Dirty refresh `store.dirty.iter().any(|key| open_keys.contains(key))`; lazy load and `Loaded` stamp disjuncts on `open_keys`; `store.directory_trim_needed(&open_keys)` and `store.trim_directory_entries(&open_keys)` paired.
  - Reload `Pending` loop and open request refresh loop both iterate `for key in &open_ordered` (count 2); both `store.request_row(key, &open_keys)` (count 2; all 2 `.request_row(` calls in `flush_loads` protected by `&open_keys`).
  - `requested_keys` filter, `project::group_for_directories(&filtered, &open_keys, &server, platform)` and apply guard `!open_keys.contains(key)` all on `open_keys`; no `expanded.contains` / `&expanded` / `doc.expanded(` in the tail.
- **`expanded_changed`:** `let effective_open = expanded && host.registry().row_open(scope, key);`; 4 `effective_open` uses across `needs_mutation`, `protected` and final request branch; `protected` built from `host.registry().open_keys(scope)` when `effective_open` else `HashSet::new()`; non-open `Requested` `store.cancel_request(key)` branch preserved; zero `doc.expanded(`.
- **`session_reconnected` / `session_event` / reconnect probe target:** `session_reconnected` has exactly one `registry_mut()`, `store.reload = ReloadState::Pending` then `drop(store)` then `crate::availability::request_reconnect_round(...)` (indexes strictly ordered); `availability.rs` `request_reconnect_round` body sets `RoundTarget::AllVisible` and calls no `clear_rows(` (settled priors preserved); `session_event` body has zero `/probe|availability/i` matches and zero `enqueue`/`storage_write_json`/`set_expanded`; whole `sessions.rs` zero `doc.expanded(`, `Phase 8 will switch`, `without any availability probe`, `allow(dead_code)`, `#[test`, `set_expanded(`, `apply_change(`, `storage_write_json`.
- **`p04-untracked-extra: OK`:** `features/workspace-registry/src/availability.rs` and `apps/desktop/src/workspace/registry/probe.rs` untracked and not tracked; tracked baselines `features/workspace-registry/src/scroll.rs` (SHA `fb3eb6c693147fbcfe4ba9ec7acec7479ef9d2955042e41b08f8796facab281e`) and `apps/desktop/src/stories/shell/workspace_registry/v11.rs` (SHA `5ac1f4a311fc3a62297aefaac02a873a697374a8ba88d6f2845d3e53965e0c6e`) tracked and not untracked; zero test attrs/test paths/`use crate::*`/`allow(dead_code)` across feature `src` `.rs` + `probe.rs` + adapter `registry.rs`; zero `unwrap(`/`expect(` in `state.rs`/`sessions.rs`/`lib.rs`; folder shape `session_*.rs == ["session_cache.rs"]`, no `avail_*`/`probe_*`/`availability_*.rs`, `workspace/registry/` entries `["probe.rs"]`; `#![forbid(unsafe_code)]` present; desktop warning check (`cargo check -p opencode-desktop --offline` in memory) status 0 with `preexisting_or_cached_desktop_warnings=24` and zero warning blocks referencing `rendered_sessions_for`/`open_ordered`/`effective_open` or `features/workspace-registry` dead_code/unused.

### [Model/Story — persists()==false]

> **Evidence-class boundary:** Everything in this subsection is headless Rune Story observation on the in-memory fixture (`persists() == false`). It is **NOT** real-host storage proof, **NOT** live HTTP probe/transport proof, **NOT** real-host server-table non-mutation proof, and **NOT** human attendance. Real-host Gate G evidence belongs to Plan `08-03` (recorded binary SHA `7283971d...`) and final-binary re-verification belongs to Plan `08-07`; human-attended Phase 12 items remain `pending (manual/human-attended)`.

- `node T/p8-verify/p04_story_smoke.cjs` on the Wave 4 binary (`binary_sha256=70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a`, `binary_sha256_consistent=true`, `story_w4_cleanup: OK`) relative to `T/p8-story-base/v0..v7.json`:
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
- **What this proves and does not prove:** Story runs on the fixture host (`persists() == false`) with zero unavailable rows (`is_unavailable == false`, so `row_open == expanded`), proving non-interference with available/collapsed rows only — it does not prove unavailable-row visual/body behavior (covered in `08-06` variant 8 and `08-07` real-host matrix) or any real-host persistence/transport property.
- **Human-attended items:** Phase 12 `ACC-02..05` and visual/theme/contrast/RTL/reduced-motion/UIA/Inbox/dialog/Toast/stress items remain literally `pending (manual/human-attended)`; `App::attended()` is never cited as human attendance.

## Next Phase Readiness

- **`08-05` remaining 4 consumer sites:** `view.rs` sidebar body mount (uses `doc.expanded` + `sessions_for`; switch to `row_open`/`is_unavailable` + `rendered_sessions_for`), `view.rs` `workspace_row` header `open`/`unavailable` args (chevron/expanded/press), `view.rs` `focus_order` (`row_open` + `rendered_sessions_for`), and `focus.rs` `rendered_session_owner` (`row_open` + `rendered_sessions_for`); plus quick-new disabled branch, `set_expanded_in`/`open_draft_for` action guards and `server_unavailable_for_draft` host method/`registry::stamp` health version.
- **Retained artifacts for `08-05`–`08-07`:** `T/p8-story-base/` (8 baselines, `v7-after-v.json`, 21-entry `protected-sha256.txt`, `meta.json`), `T/p8-gate/` (`result.json`, `build-info.json`, harness/checkers) and `T/p8-verify/` (`p04_*` scripts + `w4-gate-g-precondition.json`, `w4-unallowed-sha.json`) all intact; Wave 7 (`08-07`) owns final cleanup.
- **Phase 11 pre-`registrable` capture note still applies:** `ScopeState` has no pre-`registrable` protection set and `model.rs` `registrable` filtering is untouched; Phase 11 must capture raw `entries`/`expanded` keys before filtering.
- **Requirements:** `requirements-completed: []`; all `AVL-*` IDs close centrally in Plan `08-07` via `requirements.ready-ids`/`requirements.mark-complete` after the final-binary Gate G re-run. Human-attended items remain `pending (manual/human-attended)`.

## Tracking Close-Out Log

All tracking updates below were executed from repository root **after** `08-04-SUMMARY.md` had `status: complete` on disk and the initial `uat.classify-coverage` exited `0` (`mode: "coverage"`, `total: 3`, `all_auto_covered: false`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`, `errors: []`, `missing_block` absent/falsy), after a fresh project-root pin pass (`root=D:/01-project/02-opensource/opencode head=cf72f7af77832c575d4f1827f26dc918909bfe75`), with `GSD_WS=""` and `GSD_WORKSTREAM=""`, using `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs query ...` (`gsd_run query ...`). Every verb exited `0`. **Never** ran `gsd_run query commit` or any git mutation; `requirements.mark-complete` was intentionally NOT run.

| Order | Verb | Exit | Response summary |
|---|---|---|---|
| 1 | `roadmap.update-plan-progress "08"` | `0` | `updated: true`, `phase: "08"`, `plan_count: 7`, `summary_count: 4`, `status: "In Progress"`, `complete: false`, `verification_stale_check_indeterminate: false` (`reason` absent — not `missing_phase_details`) |
| 2 | `state.advance-plan` | `0` | `advanced: true`, `previous_plan: 4`, `current_plan: 5`, `total_plans: 7`, `updated: ["Current Position","progress.completed_plans"]`, `milestone_conflict: null` |
| 3 | `state.update-progress` | `0` | `updated: true`, `percent: 29`, `completed: 12`, `total: 15`, `bar: "[███░░░░░░░] 29%"` |
| 4 | `state.record-metric --phase "08" --plan "04" --duration "45 min" --tasks "3" --files "3"` | `0` | `recorded: true`, `phase: "08"`, `plan: "04"`, `duration: "45 min"` |
| 5 | `state.add-decision --phase "08" --summary <5 key-decisions>` | `0` ×5 | `added: true` for all 5 (pre-edit Gate G precondition record; `open_ordered` alongside `open_keys`; `visible_set` retention per M-04; `expanded_changed` `effective_open`; `row_index` rebuilt from open `applied_keys`) |
| 6 | `state.record-session --stopped-at "Completed 08-04-PLAN.md" --resume-file "None"` | `0` | `recorded: true`, `updated: ["Last session","Stopped At"]`, `replacedRecord: {"Stopped At":"Completed 08-03-PLAN.md"}` |
| 7 | `requirements.ready-ids "<08-04-PLAN.md>" AVL-02 AVL-08 AVL-09 AVL-12 AVL-14` (read-only) | `0` | `ready: []`, `blocked: ["AVL-02","AVL-08","AVL-09","AVL-12","AVL-14"]`, `total: 5` — correctly blocked because sibling plans 08-05..08-07 remain incomplete; no `requirements.mark-complete` run |

- **`PROJECT.md` SHA-256 before:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`; **after:** `0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555` — unchanged by all tracking verbs.
- **After tracking verbs:** `git diff --cached --name-only` empty, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`, Wave 4 on-disk binary SHA-256 `70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a` unchanged (tracking verbs touched `.planning` only). Never ran `phase.complete`, never ticked ROADMAP phase `[x]`, never hand-edited `REQUIREMENTS.md`; `requirements-completed: []` (AVL-* close centrally in 08-07).
- **Tracking files touched by verbs only:** `.planning/ROADMAP.md`, `.planning/STATE.md` (plus `.planning/state.json` which was already modified before this plan's execution). External temp `T/p8-verify/` scripts/manifests and `T/p8-story-base/`/`T/p8-gate/` retained for Plans 08-05..08-07 (Wave 7 owns final cleanup).

## Self-Check: PASSED

- [x] Deliverable paths exist and are non-empty (`test -s` equivalent): `packages/desktop/features/workspace-registry/src/state.rs` (506 raw lines, 16,516 B), `packages/desktop/features/workspace-registry/src/sessions.rs` (491 raw lines, 17,709 B), `packages/desktop/features/workspace-registry/src/lib.rs` (546 raw lines, 21,683 B), `.planning/phases/08-reg-10-row-open/08-04-SUMMARY.md`, plus retained `T/p8-verify/p04_*.cjs` (6 scripts), `w4-gate-g-precondition.json`, `w4-unallowed-sha.json` (503 entries), `T/p8-story-base/v7-after-v.json` and `T/p8-gate/result.json`.
- [x] All 3 tasks executed per sequential execution; all three verbatim PowerShell automated subshells (`08-04-PLAN.md:183`, `:287`, `:336`) executed and exited 0.
- [x] Gate G precondition `--pre-edit` exited 0 and wrote `w4-gate-g-precondition.json` BEFORE any 8B source edit; `--verify-record` exited 0 in all three task gates; only `state.rs`, `sessions.rs`, `lib.rs` modified in repository source (`p04-unallowed-sha: OK files=503`).
- [x] `uat.classify-coverage` run before and after close-out log editing exited 0 with `mode: "coverage"`, `total: 3`, `auto_passed: [D1, D2]`, `present: [D3 human_judgment]`, `errors: []`, `missing_block` absent/falsy.
- [x] `check_protected_sha.cjs` printed `protected-sha256: OK (21/21)`; `manual_untracked.ps1` printed `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`; `p04-state-lib-audit: OK`, `p04-sessions-audit: OK`, `p04-untracked-extra: OK`, `desktop-wave4-warn-check: OK` (`preexisting_or_cached_desktop_warnings=24`), `p04-story-smoke: OK binary_sha256=70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a`, `story_w4_cleanup: OK`.
- [x] Story variants `0..7` and `v7-after-v` non-side SHA-256 equal to `T/p8-story-base`; side chrome keys 35 each with variant 7/trigger v present and variant 8/trigger p absent; `w4-story` scratch removed; `T/p8-story-base/`, `T/p8-gate/` (incl. `result.json`) and `T/p8-verify/` retained for 08-05..08-07.
- [x] Zero git staging/commits/mutations: zero commits created (all Task rows marked `—`); `git diff --cached --name-only` empty and HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75` (re-checked after tracking verbs and log edit); Wave 4 binary SHA-256 `70f093ba44c78e0c08e98dfd02c34d1dcef3ad9f922eb3401ec4900a471a040a` unchanged after tracking verbs.
- [x] Non-git tracking close-out performed in exact order after initial `uat.classify-coverage` pass and recorded in `## Tracking Close-Out Log`; `PROJECT.md` SHA-256 unchanged (`0ce7db57fb110aea1408f76d23b14264c1763470ca00a06b1dd827d1092ee555`); `requirements.mark-complete` not run; `requirements-completed: []` (AVL IDs close centrally in 08-07); no `phase.complete`, ROADMAP phase `[x]` not ticked.
- [x] Evidence classes kept strictly separated under `### [Build/check]`, `### [Code audit]` and `### [Model/Story — persists()==false]`; no `[Real-host — synthetic-attendance]` section claimed in 08-04; human-attended Phase 12 items remain literally `pending (manual/human-attended)`.
- [x] Deviations documented (`08-03-SUMMARY.md` YAML quoting fix; `getFm` boolean normalization; `state.rs`-scoped zero-write token audit; M-04 five-disjunct audit count; Story side-chrome predicate reconciliation; Windows `gsd-tools.cjs` entrypoint).
