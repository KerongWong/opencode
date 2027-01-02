---
phase: 09-ui-05-show-more
plan: "02"
subsystem: ui
tags: [rune, desktop, workspace-registry, waterline, show-more, i18n, focus]

# Dependency graph
requires:
  - phase: 09-ui-05-show-more
    plan: "01"
    provides: "waterline.rs pure math/state (WaterlineState, effective, remaining_hidden, show_more, fold_reset, required_for_sessions, lift), ScopeState.waterlines/waterline_for, waterline-slicing rendered_sessions_for, lifecycle clears"
provides:
  - "rune.registry.showMore plural locale keys (en .one/.other, zh .other) rendered via opencode_i18n::plural!"
  - "waterline::fold (D-02 fold baseline max merge into memory only) wired in actions.rs::set_expanded_in on changed && !expanded"
  - "waterline::activate_show_more (D-05 single in-memory registry_mut write, is_current + row_open guards, Some(shown < total))"
  - "waterline::show_more_row (D-06 localized bottom Show more row/button with exact element key, a11y, semantic tokens, focus handoff)"
  - "view.rs more_elem_key/more_logical_key/focus_elem_key, sidebar waterline slice + Show more append, focus_order Show more key, on_row_key focus_elem_key mapping"
affects: [09-03, 09-04]

# Actuals (#2632) — chars/4 over the 5 changed files (not a harness token count)
actuals:
  tokens: 38936
  tasks: 2
  commits: 0
plan_head_before: 0b1597ca003c99954645c2e501b9c36da4ba5c45
plan_head_after: 0b1597ca003c99954645c2e501b9c36da4ba5c45

tech-stack:
  added: []
  patterns:
    - "Waterline Show more row helper lives in waterline.rs; view.rs only appends it after row_view::session_rows"
    - "Memory-only waterline writes: single registry_mut only when state actually changes, zero storage/to_json/set_expanded/scroll"
    - "Distinct Show more element key prefix registry-waterline-more:<dir_key> (no registry-row- prefix) with logical key waterline:<dir_key> mapped by focus_elem_key"
    - "i18n plural keys rendered only through opencode_i18n::plural!(\"rune.registry.showMore\", remaining)"

key-files:
  created: []
  modified:
    - packages/desktop/features/workspace-registry/src/waterline.rs
    - packages/desktop/features/workspace-registry/src/actions.rs
    - packages/desktop/features/workspace-registry/src/view.rs
    - packages/desktop/crates/opencode-i18n/locales/rune/en.json
    - packages/desktop/crates/opencode-i18n/locales/rune/zh.json

key-decisions:
  - "fold uses !host.registry().scopes.contains_key(scope) instead of scopes.get(scope).is_none() to satisfy clippy -D warnings (behavior identical)"
  - "activate_show_more writes ScopeState.waterlines in exactly one registry_mut only when show_more returned true; returns Some(effective(total, ...) < total)"
  - "show_more_row calls take_drag_press first, activate_show_more on Some calls tx.instant(), terminal click focuses workspace_header_key(dir_key) with tx.focus_visible(), non-terminal keeps focus"
  - "No git add/commit, no tests, no cargo fmt/rustfmt per global AGENTS.md and plan prohibitions"

patterns-established:
  - "Show more activation is a pure in-memory edge: guards is_current + row_open, single map insert on change, zero persisted-state effects"
  - "Focus expansion of logical key waterline:<dir> -> registry-waterline-more:<dir> happens only in view::focus_elem_key; focus.rs untouched so passive_position does not treat it as passive"
  - "Sidebar renders the waterline-visible slice through the existing row_view::session_rows markup and appends localized Show more row iff shown < total"

requirements-completed: [WAT-01, WAT-02, WAT-03, WAT-04, WAT-05, WAT-10, WAT-12]

coverage:
  - id: D1
    description: "Plural Show more locale keys (en .one Show 1 more / .other Show {{count}} more; zh .other 显示更多 {{count}} 条) and plural! label rendering"
    requirement: "WAT-04"
    verification:
      - kind: other
        ref: "plan 09-02 Task 1 automated gate locale JSON checks (key counts/values, zh no .one) + Task 2 plural! check"
        status: pass
    human_judgment: false
  - id: D2
    description: "D-02 fold reset edge in waterline::fold and actions.rs::set_expanded_in fold hook (changed && !expanded, unavailable guard first)"
    requirement: "WAT-10"
    verification:
      - kind: other
        ref: "plan 09-02 Task 1 automated gate fold/actions string checks + cargo clippy -D warnings (exit 0)"
        status: pass
    human_judgment: false
  - id: D3
    description: "D-05 Show more activation edge (is_current + row_open guards, single registry_mut, zero storage/scroll, Some(shown < total)) and D-06 localized bottom Show more row"
    requirement: "WAT-05"
    verification:
      - kind: other
        ref: "plan 09-02 Task 2 automated gate activate_show_more/show_more_row checks + cargo clippy -D warnings (exit 0)"
        status: pass
    human_judgment: false
  - id: D4
    description: "view.rs sidebar waterline slice + Show more append, focus_order Show more key, on_row_key focus_elem_key mapping"
    requirement: "WAT-12"
    verification:
      - kind: other
        ref: "plan 09-02 Task 2 automated gate view.rs checks + cargo check -p opencode-desktop (exit 0)"
        status: pass
    human_judgment: false
  - id: D5
    description: "Visible visual/keyboard behavior of the rendered Show more button and Story variant 9 / real-host observation"
    requirement: "WAT-12"
    verification: []
    human_judgment: true
    rationale: "Story variant 9 and real-host synthetic-attendance and human visual/keyboard evidence are owned by 09-03/09-04; no human-attended or real-host claims are made here."

duration: ~4min
completed: 2027-01-01
status: complete
---

# Phase 9 Plan 02: UI-05 Show more Locale Keys, Fold Reset, Activation/Render Edge and View/Focus Wiring Summary

**Localized Show more row on the waterline slice with memory-only +5/tail-show-all activation, D-02 fold baseline merge via actions.rs, and focus_order/on_row_key logical-to-element mapping**

## Performance

- **Duration:** ~4 min
- **Completed:** 2027-01-01T12:32+08:00
- **Tasks:** 2/2
- **Files modified:** 5 (all declared in `files_modified`; `waterline.rs` remains untracked from 09-01)

## Accomplishments
- Added the exact Show more plural locale keys:
  - `en.json`: `rune.registry.showMore.one` = `Show 1 more`, `rune.registry.showMore.other` = `Show {{count}} more`
  - `zh.json`: `rune.registry.showMore.other` = `显示更多 {{count}} 条` (no `.one`, per DC-13)
  Both parse as JSON, UTF-8 without BOM; no other locale file changed.
- `waterline.rs` (370 raw lines) now also provides:
  - `fold(host, scope, dir_key)` — D-02 full-slice `required_for_sessions` + `fold_reset`; writes only `ScopeState.waterlines` in memory when changed, never storage/`to_json`/`set_expanded`/scroll.
  - `activate_show_more(host, scope, generation, dir_key) -> Option<bool>` — guards `is_current` and `row_open`, runs pure `show_more`, writes the row state in exactly one `registry_mut()` only when changed, returns `Some(shown < total)`.
  - `show_more_row<H>(...) -> El` — bottom row with element key `registry-waterline-more:<dir_key>`, `.role("button")`, `.label` + `.append_control_description`, `.focusable(true)`, `.press_on_return()`, `.h(28.0)`, `.shrink_by(0.0)`, `.pl(30.0).pr(8.0)`, `.gap(6.0)`, `.center_y()`, `.radius(6.0)`, `.focus_inset(p)`, semantic `p.hover`/`p.pressed`/`p.muted`/`p.text`, `text(label)` with `.font(UI).color(p.muted).group_color(p.text)...dir(Auto).truncate_fade()`; no `.cursor`, no animation, no `.disabled`.
  - Press handler: `take_drag_press` first, `activate_show_more` next (`None` returns without tx), `tx.instant()` on `Some`, terminal (`!still_rendered`) calls `tx.focus(workspace_header_key(&handoff_key), tx.focus_visible())`, `Some(true)` keeps focus. `on_key` routes to `view::on_row_key` with logical `waterline:<dir_key>`.
- `actions.rs::set_expanded_in` keeps the unavailable guard first and adds `if !expanded { let _ = crate::waterline::fold(host, scope, key); }` after `expanded_changed` inside `if changed`.
- `view.rs` (624 raw lines):
  - Added one-line `more_elem_key` (`registry-waterline-more:<dir_key>`), `more_logical_key` (`waterline:<dir_key>`), and `focus_elem_key` (`waterline:` prefix → `more_elem_key`, else `row_elem_key`).
  - Sidebar `if open` branch computes `total = reg.sessions_for(&scope, &key).len()` and `shown = sessions.len()`, passes the existing waterline slice to `row_view::session_rows`, and appends `crate::waterline::show_more_row::<H>(p, &scope, generation, &key, total - shown)` only when `shown < total`.
  - `focus_order` pushes `more_logical_key(&key)` immediately after that row's visible session keys when `sessions.len() < reg.sessions_for(&scope, &key).len()`.
  - `on_row_key` maps logical keys via `focus_elem_key`; header/session keys still map to their exact existing element keys.
- No Show less/`showLess` control, no `registry-row-` prefix for Show more, no `.cursor`/`.link`/`.selectable`; `focus.rs`, `model.rs`, `host.rs`, `session_cache.rs`, Story files, `nav_order`/`unread_uids`/`reveal_uid` untouched.

## Task Commits

No commits were made (plan + global AGENTS.md prohibit `git add`/`git commit`):

1. **Task 1: Add plural Show more locale keys, waterline fold edge and actions fold hook** - uncommitted (working tree)
2. **Task 2: Add Show more activation/render helpers and wire view.rs slice, Show more row, focus_order and key mapping** - uncommitted (working tree)

**HEAD:** `0b1597ca003c99954645c2e501b9c36da4ba5c45` (unchanged; `git diff --cached --name-only` empty)

## Files Created/Modified
- `packages/desktop/crates/opencode-i18n/locales/rune/en.json` — added `rune.registry.showMore.one`/`.other`
- `packages/desktop/crates/opencode-i18n/locales/rune/zh.json` — added `rune.registry.showMore.other`
- `packages/desktop/features/workspace-registry/src/waterline.rs` — added `fold`, `activate_show_more`, `show_more_row` (now 370 raw lines; untracked from 09-01)
- `packages/desktop/features/workspace-registry/src/actions.rs` — fold hook in `set_expanded_in` (737 raw lines)
- `packages/desktop/features/workspace-registry/src/view.rs` — key helpers, sidebar slice/Show more append, focus_order, on_row_key (624 raw lines)

Actual raw line counts (measured via `[System.IO.File]::ReadAllLines(...).Length`):
`waterline.rs=370`, `view.rs=624`, `actions.rs=737`, `state.rs=524`, `lib.rs=559`, `row_view.rs=147`, `sessions.rs=492`.

## Decisions Made
- `fold` uses `!host.registry().scopes.contains_key(scope)` instead of the plan prose's `get(scope).is_none()`; clippy `-D warnings` rejected `unnecessary_get_then_check` and behavior is identical.
- `activate_show_more` gates on `is_current` + `row_open`, mutates a local copy via `show_more`, commits the row state in exactly one `registry_mut()` only when `show_more` returned true, then returns `Some(effective(total, ...) < total)`.
- `show_more_row` lives in `waterline.rs` so `view.rs` only appends it; all focus/action logic follows D-06 exactly and never touches storage/scroll/persisted `expanded`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Clippy `unnecessary_get_then_check` in `waterline::fold`**
- **Found during:** Task 1 automated gate (`cargo clippy --no-deps --offline -- -D warnings`)
- **Issue:** `host.registry().scopes.get(scope).is_none()` triggered `clippy::unnecessary_get_then_check`, failing the `-D warnings` gate.
- **Fix:** Replaced with the equivalent `!host.registry().scopes.contains_key(scope)`.
- **Files modified:** `packages/desktop/features/workspace-registry/src/waterline.rs`
- **Verification:** Re-ran Task 1 gate; feature clippy `-D warnings` exit 0.
- **Committed in:** n/a (no commits)

### Verification harness adaptation (no code deviation)

**2. [Rule 3 - Blocking] Plan gate PowerShell `gitq` helper fails independently of code state**
- **Found during:** Task 1 automated gate run (same harness issue documented in 09-01-SUMMARY.md)
- **Issue:** The verbatim gate defines `function gitq { & 'git' @args ... }` and calls `gitq diff --name-only -- packages/desktop` after `Set-Location $D` (`packages/desktop`). On PowerShell 7.7.1 the `--` token is dropped when binding to a PowerShell function and the relative pathspec then fails (`fatal: ambiguous argument 'packages/desktop'`).
- **Fix:** Ran the same gate checks with the minimal harness adaptation `gitq` → `git -C <repo-root> @args` and quoted `'--'`; all string/token/cap/locale/diff/untracked checks and all cargo commands were executed unchanged.
- **Files modified:** none (harness-only)
- **Verification:** Task 1 and Task 2 adapted gates printed `PRE-CHECKS OK`; cargo checks exit 0.
- **Committed in:** n/a (no commits)

**Total deviations:** 1 auto-fixed (Rule 1) + 1 verification harness adaptation (Rule 3, verification only).
**Impact on plan:** No behavioral scope change; clippy fix is semantically identical and the gate intent was fully executed.

## Issues Encountered
- PowerShell `gitq` `--`/cwd pathspec issue described above; resolved with the same adaptation used in 09-01.

## Verification

### Task 1 gate (verbatim first run, then adapted `gitq` only)
Verbatim run failed at the known harness `gitq` step before reaching cargo (see Deviations #2). Adapted run:
```
PRE-CHECKS OK
    Checking opencode-feature-workspace-registry v0.0.1 ... Finished `dev` profile ... in 1.34s
    Checking opencode-feature-workspace-registry v0.0.1 ... Finished `dev` profile ... in 1.45s
    Checking opencode-feature-workspace-registry ... Checking opencode-desktop v0.0.1 ...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.60s
```
(`opencode-desktop` emitted only pre-existing warnings in unrelated crates/files; zero warnings/diagnostics in `workspace-registry`; feature clippy `-D warnings` clean.)

### Task 2 gate (adapted `gitq` only)
```
PRE-CHECKS OK
    Checking opencode-feature-workspace-registry v0.0.1 ... Finished `dev` profile ... in 1.34s
    Checking opencode-feature-workspace-registry v0.0.1 ... Finished `dev` profile ... in 1.40s
    Checking opencode-feature-workspace-registry ... Checking opencode-desktop v0.0.1 ...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.04s
```
(`opencode-desktop` pre-existing unrelated warnings only; feature clippy `-D warnings` clean.)

### [Build/check] summary
- `cargo check -p opencode-feature-workspace-registry --offline` exit 0
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` exit 0 (zero warnings)
- `cargo check -p opencode-desktop --offline` exit 0

### [Code audit] evidence
- **Locale (DC-13):** `en.json` has exactly 2 `rune.registry.showMore*` keys with exact values `Show 1 more` / `Show {{count}} more`; `zh.json` has exactly 1 (`rune.registry.showMore.other` = `显示更多 {{count}} 条`, no `.one`); both parse as JSON, first bytes `7B 0A 20` (no BOM); only the two declared locale files changed under `packages/desktop` (other locale files untouched). `show_more_row` renders `opencode_i18n::plural!("rune.registry.showMore", remaining)` with `remaining = total - shown` (exact integer subtraction, `u64` count cast inside the macro), no hardcoded copy.
- **D-02 fold:** `waterline::fold` returns false when scope absent; reads `current = waterline_for`, computes `required_at_fold` from the full `sessions_for(scope, dir_key)` slice with one `open_tabs_snapshot()` filtered to `tab.server == active_server()` and one `active_session_id()`, calls `required_for_sessions`; `next = fold_reset(&current, required_at_fold)` gives `stored = max(5, required_at_fold, auto_high)`, `auto_high = 0`, `required = 0`; writes only `scope_state.waterlines.borrow_mut().insert(dir_key.to_owned(), next)` in one `registry_mut()` and only when `next != current`; no storage/`to_json`/`set_expanded`/scroll calls. `actions.rs::set_expanded_in` keeps `is_unavailable(scope, key)` first, keeps `apply_change` + `expanded_changed`, adds `if !expanded { let _ = crate::waterline::fold(host, scope, key); }` after `expanded_changed` inside `if changed`; expanding never resets.
- **D-05 click edge:** `activate_show_more` returns `None` on `!is_current` or `!row_open`; reads `total = sessions_for(...).len()` and `state = waterline_for(...)`; `show_more(&mut state, total)`; writes `scope_state.waterlines.insert(dir_key, state)` in exactly one `registry_mut()` (`registry_mut()` count in body = 1) only when changed; returns `Some(effective(total, state.stored, state.auto_high, state.required) < total)`; body contains no `storage_write_json`/`storage_read_json`/`to_json`/`set_expanded`/`set_scroll_top`/`scroll_into_view`; never collapses visible rows (pure `show_more` only increases `stored`).
- **D-06 render contract:** `show_more_row` element key is `crate::view::more_elem_key(dir_key)` = `registry-waterline-more:<dir_key>` (no `registry-row-` prefix); includes `.role("button")`, `.label(label.clone())`, `.append_control_description(label.clone())`, `.w_full()`, `.h(28.0)`, `.shrink_by(0.0)`, `.pl(30.0)`, `.pr(8.0)`, `.gap(6.0)`, `.center_y()`, `.radius(6.0)`, `.focusable(true)`, `.press_on_return()`, `.focus_inset(p)`, `.hover(p.hover)`, `.press(p.pressed)`, child `text(label)` with `.font(UI)`, `.color(p.muted)`, `.group_color(p.text)`, `.grow(1.0)`, `.shrink()`, `.min_w(0.0)`, `.dir(Direction::Auto)`, `.truncate_fade()`; zero `.cursor`, zero animation, zero `.disabled`/`.mono`, semantic tokens only. `.on_press`: `take_drag_press` first (`true` returns), then `activate_show_more`; `None` returns without tx; `Some(still_rendered)` calls `tx.instant()`; `!still_rendered` calls `tx.focus(workspace_header_key(&handoff_key), tx.focus_visible())`; `Some(true)` performs no focus call. `.on_key` routes `crate::view::on_row_key(s, ev, tx, &nav_key)` with `nav_key = more_logical_key(dir_key)`.
- **WAT-01..WAT-05 view wiring:** `view.rs` sidebar `if open` branch keeps `rendered_sessions_for`, computes `total = reg.sessions_for(&scope, &key).len()` and `shown = sessions.len()`, keeps the existing `row_now` minute cache and `row_view::session_rows::<H>(...)` call unchanged, and appends `show_more_row::<H>(p, &scope, generation, &key, total - shown)` only when `shown < total`; no new session-row markup; empty-state/add-folder/header/drag/rename/remove branches unchanged; no Show less/`showLess` anywhere.
- **WAT-12 focus/keyboard:** `focus_order` pushes every visible `workspace:{key}`, then the row's rendered `session:{key}:{id}` keys, then `more_logical_key(&key)` only when `sessions.len() < reg.sessions_for(&scope, &key).len()`; `on_row_key` uses `focus_elem_key(key)` mapping (only `waterline:` prefix → `more_elem_key`; all other logical keys → `row_elem_key`); `focus.rs` untouched so `passive_position` is unchanged; `nav_order`/`unread_uids`/`reveal_uid` untouched (slice-only via `rendered_sessions_for`).
- **Diff scope:** `git diff --name-only -- packages/desktop` is exactly the 8 expected tracked files (`lib.rs`, `row_view.rs`, `sessions.rs`, `state.rs` from 09-01 + `actions.rs`, `view.rs`, `en.json`, `zh.json`); the only untracked file under `packages/desktop` is `waterline.rs`; `focus.rs`, `model.rs`, `host.rs`, `session_cache.rs` have zero diff; `git diff --cached --name-only` empty; HEAD `0b1597ca003c99954645c2e501b9c36da4ba5c45` unchanged.
- **Hygiene:** line caps satisfied (`waterline.rs=370 <= 560`, `view.rs=624 <= 700`, `actions.rs=737 <= 760`, `state.rs=524`, `lib.rs=559`, `row_view.rs=147`, `sessions.rs=492`); zero `#[test]`/`cfg(test)`/`use crate::*`/`std::time::Instant`/`SystemTime`/`allow(dead_code)` in the audited files; no `cargo fmt`/`rustfmt`; no git staging/commits.

### Evidence class note
- `[Build/check]` + `[Code audit]` only in this plan.
- Story variant 9, real-host synthetic-attendance checks, and human visual/keyboard rows are owned by 09-03/09-04. No real-host, human-attended, or live `index=50` claims are made here.

## User Setup Required

None - no external service configuration required.

## Known Stubs
None.

## Threat Flags
None (no new network/auth/file-access surface; Show more writes memory only and `ScopeState.waterlines` remains memory-only; T-09-06..T-09-10 mitigations implemented as planned).

## Next Phase Readiness
- Waterline rendering/activation/focus wiring and locale keys compile cleanly; 09-03 can append Story variant 9 using `more_elem_key`/`more_logical_key`/`show_more_row` and `seed_sessions_for_fixture`.
- 09-04 can observe the real Show more row and focus handoff on the real host; all edits intentionally uncommitted (`commits: 0`).
- No blockers.

## Self-Check: PASSED
- Files exist and line counts confirmed: `waterline.rs=370`, `view.rs=624`, `actions.rs=737` (plus unchanged `state.rs=524`, `lib.rs=559`, `row_view.rs=147`, `sessions.rs=492`).
- Locale files exist, parse as JSON, and contain the exact `rune.registry.showMore` keys with UTF-8 no BOM.
- HEAD unchanged `0b1597ca003c99954645c2e501b9c36da4ba5c45`; no staged changes; tracked diff exactly the 8 expected files; only untracked production file `waterline.rs`; `focus.rs`/`model.rs`/`host.rs`/`session_cache.rs` unchanged.
- Cargo verification: feature `cargo check` pass, feature `cargo clippy --no-deps --offline -- -D warnings` pass (0 warnings), `cargo check -p opencode-desktop --offline` pass.

---
*Phase: 09-ui-05-show-more*
*Completed: 2027-01-01*
