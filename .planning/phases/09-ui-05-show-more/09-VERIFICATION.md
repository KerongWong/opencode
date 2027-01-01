---
phase: 09-ui-05-show-more
verified: 2027-01-01T05:40:00Z
status: human_needed
score: 13/17 must-haves verified
covered_files: [".planning/phases/09-ui-05-show-more/09-01-PLAN.md", ".planning/phases/09-ui-05-show-more/09-01-SUMMARY.md", ".planning/phases/09-ui-05-show-more/09-02-PLAN.md", ".planning/phases/09-ui-05-show-more/09-02-SUMMARY.md", ".planning/phases/09-ui-05-show-more/09-03-PLAN.md", ".planning/phases/09-ui-05-show-more/09-03-SUMMARY.md", ".planning/phases/09-ui-05-show-more/09-04-PLAN.md", ".planning/phases/09-ui-05-show-more/09-04-SUMMARY.md", "packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs", "packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs", "packages/desktop/crates/opencode-i18n/locales/rune/en.json", "packages/desktop/crates/opencode-i18n/locales/rune/zh.json", "packages/desktop/features/workspace-registry/src/actions.rs", "packages/desktop/features/workspace-registry/src/lib.rs", "packages/desktop/features/workspace-registry/src/row_view.rs", "packages/desktop/features/workspace-registry/src/sessions.rs", "packages/desktop/features/workspace-registry/src/state.rs", "packages/desktop/features/workspace-registry/src/view.rs", "packages/desktop/features/workspace-registry/src/waterline.rs"]
covered_digest: "v4:sha256:801e98bd317a4c44621e12fbaaff489ad6b3f8d8290ffad958c3d8b9e1910e55"
behavior_unverified: 4
overrides_applied: 0
behavior_unverified_items:
  - truth: "WAT-06/WAT-07/WAT-08: The host-aware waterline lift pass (after_stream -> waterline::lift) raises auto_high/required for attention/selected sessions across the whole loaded slice at index < 50 without clicking, never scrolls the viewport, and performs a single batched registry_mut only when a row actually lifts"
    test: "Open an available row with >5 sessions; mark a below-waterline session working/approval/input or select it at index < 50 (including index 49); then drive steady frames with no new attention/selection and with selection cleared"
    expected: "Waterline raises to index+1 (index 49 lifts to 50, index 50 never lifts); non-selected unread/failed/idle do not lift; no stored change; steady frames do not write waterlines or bump the registry slot; viewport does not scroll"
    why_human: "lift() runtime pass is wired at lib.rs:369 but no Story or real-host run triggers it (09-04 real-host recorded lift_real_host_not_observed); Story wl1/wl2/wl5 exercise only the pure required_row/required_waterline/apply_lift helpers"
  - truth: "WAT-09: While a row stays open its waterline never decreases automatically when attention/selection clears or sessions refresh, and steady-state frames with required <= current perform zero waterline state mutations"
    test: "Raise a row's waterline via click/lift, then clear all attention statuses/selection and refresh sessions; observe the rendered slice and Registry slot across steady frames"
    expected: "effective never decreases below the stored/auto_high floor and zero waterline state mutations/slot bumps occur on steady frames"
    why_human: "Structural code audit shows lift() returns false before registry_mut when pending is empty and nothing lowers auto_high except fold_reset/lifecycle clears, but no runtime observation measures steady-frame in-memory mutations (real-host observed only zero storage writes; lift not observed)"
  - truth: "WAT-10: Folding an expanded row resets its stored waterline in memory to max(5, required_at_fold) and reopening renders from that baseline plus current required without a bare-5 reset bounce"
    test: "Expand a row with >5 sessions, raise/lift its waterline, fold the row (header toggle), then reopen it; inspect persisted expanded and the rendered slice"
    expected: "stored baseline merges auto_high/required_at_fold (auto_high/required cleared); reopen renders from that baseline with zero bare-5 bounce and zero persisted write"
    why_human: "actions.rs fold hook and pure fold_reset are code-audited and Story wl3 proves fold_reset math, but no Story or real-host interaction folds and reopens an open waterline row"
  - truth: "WAT-12: Show more is keyboard-focusable/activatable with a visible focus ring, participates in focus_order when rendered, keeps focus on non-terminal clicks, and moves focus to the owning visible workspace header on the terminal click"
    test: "Keyboard-only traversal (Up/Down/Home/End) into the Show more button, activate it twice (non-terminal then terminal), and observe focus ring, accessible name/description, and hidden session exclusion"
    expected: "Focus ring visible; Show more reached in traversal only when rendered; non-terminal activation retains focus on the button; terminal activation focuses registry-row-workspace:<dir_key>; hidden sessions absent from traversal/reveal"
    why_human: "Only pointer taps were observed (Story Pass C recorded focused registry-row-workspace:D:/work/wl-many); keyboard traversal/activation, focus ring visuals, and non-terminal focus retention have no runtime observation and remain pending (manual/human-attended)"
human_verification:
  - test: "Human visual/keyboard Show more acceptance (09-UI-REVIEW): focus ring, keyboard traversal per DC-19, accessible name/description, hover/focus text state, themes/RTL/reduced-motion, and scroll-into-view after non-terminal activation"
    expected: "Visible focus ring on Show more; Up/Down/Home/End reach it only when rendered; terminal click focuses owning header; accessible description adds context instead of duplicating the name; non-terminal activation keeps focused button in view; text visibly highlights on keyboard focus"
    why_human: "No screenshots/UI-SPEC or human keyboard session exists; 09-UI-REVIEW is code-only and human visual/keyboard rows remain pending (manual/human-attended). UI review also flags duplicate accessible description (waterline.rs:327-328), missing .hover_group_focus() (waterline.rs:324-343), and no scroll_into_view on non-terminal click"
  - test: "Real-host auto-lift zero-write observation: drive a working/approval/input or selected session below the waterline in an expanded row and verify index+1 reveal with client workspace-registry.v1 value/updated_at unchanged"
    expected: "Row reveals index+1 without click; zero client storage write after settle; no viewport scroll"
    why_human: "09-04 recorded lift_real_host_not_observed (no active model execution/selection drivable in bounded sandbox); Phase 12 ACC-05 owns the real-host auto-lift zero-write record"
  - test: "Fold/reopen waterline reset: fold an expanded wl-many-style row and reopen it; verify stored baseline max(5, required_at_fold) and no bare-5 bounce or persisted write"
    expected: "Reopened slice starts at merged baseline; persisted expanded toggles normally with zero waterline in storage"
    why_human: "No Story interaction or real-host harness folded and reopened an open waterline row; only pure fold_reset math (wl3) and code wiring exist"
  - test: "Non-click Show more unmount focus recovery (09-REVIEW WR-02) and remove/re-add waterline reset (09-REVIEW WR-01)"
    expected: "If a background refresh/availability/lift removes the focused Show more button, keyboard focus lands on the owning visible header; removing then re-adding the same directory starts from baseline waterline"
    why_human: "Open review warnings WR-01/WR-02 are unexercised interaction paths; keyboard focus recovery cannot be certified by code audit alone"
---

# Phase 9: UI-05 会话水位线与 Show more Verification Report

**Phase Goal:** UI-05 session waterline is implemented with CR-02's `index < 50` attention/selection lift, the `Show more` +5/tail-show-all contract, memory-only per-scope state, and consistent slice/focus/navigation consumers, observable through Story variant 9 and real-host no-write checks.
**Verified:** 2027-01-01T05:40:00Z
**Status:** human_needed
**Re-verification:** No — initial verification

## Goal Achievement

### Observable Truths

| #   | Truth   | Status     | Evidence       |
| --- | ------- | ---------- | -------------- |
| 1 | WAT-01: expanded available row with >5 loaded root sessions renders exactly the first 5 and a localized bottom `Show more` button with `N = total - effective` using plural-safe en/zh keys; sessions beyond position 5 are not rendered | ✓ VERIFIED | `state.rs:443-458` returns the first `effective` sessions; `view.rs:128-156` passes the slice to `row_view::session_rows` and appends `show_more_row` only when `shown < total`; `waterline.rs:318` uses `plural!("rune.registry.showMore", remaining)`; `en.json:906-907` = `Show 1 more` / `Show {{count}} more`; `zh.json:631` = `显示更多 {{count}} 条`; Story default shows 5 rows `ses_p9_wl_00..04` + `Show 7 more`; real-host observed `initial_five_session_rows`/`initial_show_more_label_show_7_more` true |
| 2 | WAT-02: activating `Show more` reveals the next 5, updates the remaining count, collapses nothing already visible, and writes zero Registry storage | ✓ VERIFIED | `waterline.rs:69-78` `next_waterline` and `:110-118` `show_more` only raise `stored`; `:291-308` `activate_show_more` guards `is_current`+`row_open`, performs one `registry_mut` insert only on change, no storage/`set_expanded`/scroll; Story Pass B readout `stored=10 shown=10 remaining=2`, 10 rows, `Show 2 more`; real-host `after_tap1_ten_rows`/`after_tap1_label_show_2_more` true and client value hex/`updated_at` unchanged offline after 2100 ms |
| 3 | WAT-03: when <=5 remain hidden, one activation reveals all remaining and removes the `Show more` button with no stranded hidden rows | ✓ VERIFIED | `waterline.rs:73-74` tail branch `total - base <= MORE_STEP -> total`; `:307` returns `Some(effective < total)` false; `view.rs:153-155` omits the row when `shown == total`; Story Pass C `stored=12 shown=12 remaining=0`, zero `registry-waterline-more:` elements, 12 rows; real-host `after_tap2_twelve_rows`/`after_tap2_button_removed` true |
| 4 | WAT-04: an expanded available row with <=5 sessions renders all (empty state at 0) and never renders `Show more` | ✓ VERIFIED | `effective` (`waterline.rs:59-61`) returns `total` for `total <= 5`; `view.rs:153` gate `shown < total` false; empty path `row_view` empty state unchanged with total 0 (`shown=0`); Story wl4 `total5_e=5 r=0 button=false` and `total6_e=5` boundary |
| 5 | WAT-05: no `Show less` control exists; only folding the workspace row collapses revealed rows | ✓ VERIFIED | grep `Show less`/`showLess` in feature `src` and Story files = zero (only unrelated official locale files); collapse path remains `actions.rs:160-175` `set_expanded_in`; no new collapse/reveal control added |
| 6 | WAT-06/WAT-07/WAT-08 lift predicate/bound: whole loaded slice (`take(50)`), `Working`/`Approval`/`Input` or shared selected predicate at `index < 50`; index 49 lifts to 50, index 50 never lifts; non-selected `Unread`/`Failed`/`Idle` contribute nothing; lift never scrolls/focuses/mutates `expanded` | ✓ VERIFIED | `project.rs:13` `SESSION_LIMIT = 50` and `waterline.rs:25` `LIFT_LIMIT`; `:38-45` `required_row` `index < LIFT_LIMIT && (selected || Working\|Approval\|Input)`; `:173-192` `required_for_sessions` scans full slice with `status.resolve()` + shared `is_session_selected`; `:228-287` lift has no `scroll_into_view`; Story wl1 `index49_required=50 index49_lifts=true index50_required=0 index50_lifts=false selected49_lifts=true selected50_lifts=false`, wl2 matrix exact |
| 7 | WAT-06/WAT-07/WAT-08 runtime: host-aware `waterline::lift` in `after_stream` actually raises `auto_high`/`required` for open visible rows on attention/selection, batched in one `registry_mut`, without touching `stored`, and steady frames perform zero waterline mutation | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `lib.rs:369` wires `changed |= crate::waterline::lift(host);` after `sync_spelling` before `scroll::drain`; `waterline.rs:228-287` read-only candidate/pending computation, one `registry_mut` at `:276` writing `auto_high`/`required` only (`stored` untouched, `registry_mut` count=1), no `tx`/`scroll`/storage; candidate gate `sessions.len() > BASE_ROWS`; but no Story/real-host run exercises `lift` end-to-end and real-host recorded `lift_real_host_not_observed` — see `behavior_unverified_items` |
| 8 | WAT-09 formula/persistence: `effective = min(total, max(5, stored, required))`; `stored` changes only on click/fold/lifecycle reset; lift never writes `stored`; zero Registry storage writes | ✓ VERIFIED | `waterline.rs:59-61` exact formula, `:116` stored only in `show_more`, `:88/:221` fold reset, `:283-284` lift writes only `auto_high`/`required`; `state.rs:443-458` uses effective; Story wl4/wl5 exact sequences; real-host client value/`updated_at` byte-identical after taps; `model.rs` untouched |
| 9 | WAT-09 steady-state invariant: while open, waterline never decreases automatically when attention/selection clears or sessions refresh; steady frames with `required <= current` perform zero waterline state mutations | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Code audit: `lift` returns false before `registry_mut` when pending empty (`waterline.rs:273-275`), `needs_lift` only raises (`:95-107`), `apply_lift` never lowers, no other lowering path except `fold_reset`/lifecycle clears; but no runtime observation measures steady-frame in-memory mutation/slot bump — see `behavior_unverified_items` |
| 10 | WAT-10 fold reset: folding resets in-memory stored waterline to `max(5, required_at_fold)` (merging `auto_high`), clears `auto_high`/`required`, and reopening starts from that baseline without a bare-5 bounce; zero persisted-state effect | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `waterline.rs:81-92` `fold_baseline`/`fold_reset` exact; `:197-223` `fold` computes `required_at_fold` from full slice via tabs/active and writes memory-only insert only when `next != current`; `actions.rs:160-175` unavailable guard first, fold only inside `if changed` + `if !expanded` after `expanded_changed`; Story wl3 `fold_merged=12 auto_cleared=true reopen_effective=12 relift_below_baseline=false relift_above=true e_after_above=13 low_baseline=7`; runtime fold/reopen interaction unobserved — see `behavior_unverified_items` |
| 11 | WAT-11 memory-only per-scope state: never serialized into `workspace-registry.v1` (no `waterline`/`watermark`/`revealed`), resets on hydrate/mode-off/scope-switch/reconnect, incremental session events never reset; restart resets waterline while `expanded` persists | ✓ VERIFIED | `state.rs:51,66` `ScopeState.waterlines: RefCell<BTreeMap<String, WaterlineState>>`; `:427-432` `waterline_for`; `model.rs` untouched and grep shows zero waterline/watermark/revealed in model/to_json; Story wl6 `keys=entries,expanded,scrollTop,version waterline_keys=false text_has_waterline=false`; clears at `lib.rs:149` (hydrate ready), `:308-311` (`clear_disabled_state` empty-check sets changed), `:416` (scope switch previous scope), `sessions.rs:269` (reconnect); `session_event`/`expanded_changed` contain zero `waterline`; real-host `relaunch_five_rows_again`/`relaunch_expanded_persisted` true |
| 12 | Shared selection predicate: single `row_view::is_session_selected` used by session-row highlight and `required_for_sessions`; no duplicate expression | ✓ VERIFIED | `row_view.rs:21-29` single definition; raw expression `tab.active && tab.kind == OpenTabKind::Session` count=1 (row_view.rs:27); callers `row_view.rs:69` and `waterline.rs:186`; `focus.rs` untouched |
| 13 | WAT-12 Show more contract/wiring: element key `registry-waterline-more:<dir_key>` (no `registry-row-` prefix), localized accessible name, participates in `focus_order` only when rendered, terminal click focuses owning visible header, non-terminal keeps focus, keyboard-focusable with focus ring | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `view.rs:51-60` `more_elem_key`/`more_logical_key`/`focus_elem_key`; `:515-518` `focus_order` pushes logical key only when `sessions.len() < sessions_for.len()`; `:542` `on_row_key` uses `focus_elem_key`; `waterline.rs:324-369` `.role("button")`, `.label`, `.append_control_description`, `.focusable(true)`, `.press_on_return()`, `.focus_inset(p)`, `take_drag_press` first, `activate_show_more` `None` returns no tx, non-terminal `tx.instant()` no focus, terminal `tx.focus(workspace_header_key, focus_visible)`; Story Pass C recorded focused `registry-row-workspace:D:/work/wl-many`; keyboard traversal/ring/non-terminal retention unobserved — see `behavior_unverified_items` |
| 14 | Memory-only/scope prohibitions: no storage/set_scroll_top/scroll_into_view in waterline paths, `set_expanded` only in `seed_sessions_for_fixture`, no Show less, `focus.rs`/`model.rs`/`host.rs`/`session_cache.rs` and all forbidden surfaces unchanged, zero tests/debt markers/time tokens | ✓ VERIFIED | `waterline.rs` zero `storage_write_json`/`storage_read_json`/`set_scroll_top`/`scroll_into_view`; `set_expanded` count=1 inside seed helper (`:144`); `activate_show_more`/`show_more_row` zero storage/set_expanded; `git diff` empty for `focus.rs`,`model.rs`,`host.rs`,`session_cache.rs`,`availability.rs`,`scroll.rs`,`project.rs`, `stories/shell/mod.rs`, `stories/order.rs`, `scripts/*`, packages core/server/protocol/schema/tui, Cargo.toml/lock, requirement docs; grep zero `#[test]`/`cfg(test)`/`use crate::*`/`std::time::Instant`/`SystemTime`/`allow(dead_code)` in 11 touched production paths; zero `TBD`/`FIXME`/`XXX` |
| 15 | Story variant 9: append-only `("Waterline", 9)`, `'w'` trigger, fixture seeding 12 sessions with current stamp through `seed_sessions_for_fixture` (`persists() == false`), six deterministic pure traces (index 49→50 / 50 no-lift, matrix, fold baseline, Show more +5/tail/boundaries, monotonic/steady, JSON without waterline keys), real-view preview; variants 0..8 untouched | ✓ VERIFIED | `workspace_registry.rs` diff exactly 5 edits (variant entry, `Trigger::key('w', ...)`, `7 \| 8 \| 9 =>`, `if variant == 9 { seed_fixture9 }`, panel gate includes 9; no new mod/use; 699 <=720); `v11.rs` 504 <=520: `WL_DEMO_STEP`/`reset9`(called in `reset`)/`fixture9_value`/`seed_fixture9`/`advance_waterline`/`wl1..wl6`/fixed `WL_LABELS`/`panel9` (`registry-waterline-v11`/`-trace`/`-live-preview`/`-preview-box` height 430); variant-9 guards first line; zero assert/unwrap/expect/panic/`t!`/`registry_mut`/`get_mut`/`.cursor`/`.link`/`.selectable`; recorded Story trace/match/Pass B/C readouts and variants 0..8 non-side 9/9 match |
| 16 | Build/static gates & repo hygiene: feature check/clippy `-D warnings`, desktop check/build, guardrails 14/14, web clock check, manual untracked `.rs` check, line caps, uncommitted `commits: 0`, HEAD unchanged, staged empty, temp cleanup | ✓ VERIFIED | 独立复跑：`cargo check -p opencode-feature-workspace-registry --offline` exit 0；`cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` exit 0（零诊断）；`cargo check -p opencode-desktop --offline` exit 0（16 条既有无关 warnings）；`scripts/guardrails.ps1` = `guardrails: ok (14/14 passed in 1.3s)`；`scripts/web.ps1 -Check` = `web clock: 2092 files in 60 crates, no std::time::Instant or SystemTime::now`；行数 `waterline=370, view=624, actions=737, state=524, lib=559, row_view=147, sessions=492, main Story=699, v11=504` 全在预算内；`git status` 仅 10 个已修改 tracked + 未跟踪 `waterline.rs`；staged 空；HEAD `0b1597ca003c99954645c2e501b9c36da4ba5c45`；`T/p9-*` 临时目录 count=0；feature `lib.rs` 含 `#![forbid(unsafe_code)]` |
| 17 | Real-host synthetic observation evidence & honest boundary: Show more 5→10→12 rows/labels with client `workspace-registry.v1` value/`updated_at` unchanged after settle, restart resets waterline while `expanded` persists; `index=50` claimed only via Model/Story; human rows pending | ✓ VERIFIED | `09-04-SUMMARY.md` `[Real-host — synthetic-attendance]`: schema `p9-waterline-real-host-v1`, `observed_checks_pass: true`, 15 observed booleans true (initial 5 rows, `Show 7 more`, tap1 10 rows/`Show 2 more`, tap2 12 rows/button removed, offline client value hex/`updated_at` unchanged after 2100 ms settle, relaunch 5 rows + `Show 7 more` + client `expanded` persists), `not_observed: [lift_real_host_not_observed]`, `quit_exit_codes [0,0,0]`, sandbox deleted, privacy verified; `index=50 not claimed live`; human visual/keyboard rows literally `pending (manual/human-attended)`; all `p9-*` temp dirs absent |

**Score:** 13/17 truths verified (4 present, behavior-unverified)

### Deferred Items

None — no failed truth belongs to a later milestone phase. The real-host auto-lift zero-write record is explicitly owned by Phase 12 `ACC-05` per `09-04-SUMMARY.md` (`lift_real_host_not_observed`), and human visual/keyboard acceptance is owned by Phase 12 `ACC-02..05`; the waterline behavior itself is delivered in this phase and only awaits runtime/human observation.

### Advisory (New Scope, Unevidenced)

Not applicable — initial verification (not a re-verification pass); no Step 7 new-scope blocker was downgraded.

### Required Artifacts

| Artifact | Expected    | Status | Details |
| -------- | ----------- | ------ | ------- |
| `packages/desktop/features/workspace-registry/src/waterline.rs` | Pure math/state + host-aware `lift`/`fold`/`activate_show_more`/`show_more_row`/`seed_sessions_for_fixture` | ✓ VERIFIED | 370 raw lines (<=760; target 560); `BASE_ROWS=5`, `MORE_STEP=5`, `LIFT_LIMIT=SESSION_LIMIT` (=50); locked formulas exact; `required_for_sessions` scans full `take(50)` slice; `lift` one `registry_mut`, no stored write; `seed_sessions_for_fixture` uses current `session_stamp`/`ensure_server`/`index_session`/in-memory `set_expanded`; zero storage/to_json/test/debt tokens |
| `packages/desktop/features/workspace-registry/src/row_view.rs` | Shared `is_session_selected`; `session_rows` uses it | ✓ VERIFIED | 147 raw lines (<=180); predicate defined once at 21-29; inline expression replaced and unused `uid` local removed; row markup/tokens unchanged |
| `packages/desktop/features/workspace-registry/src/state.rs` | `ScopeState.waterlines`, `State::waterline_for`, waterline-slicing `rendered_sessions_for` | ✓ VERIFIED | 524 raw lines (<=600); `waterlines: RefCell<BTreeMap<String, WaterlineState>>` at 51 initialized 66; `waterline_for` 427-432; `rendered_sessions_for` 443-458 empty when closed / slice by `effective` / full `Rc` reuse when `shown >= total` |
| `packages/desktop/features/workspace-registry/src/lib.rs` | `mod waterline`, re-exports, `after_stream` lift stage, lifecycle clears | ✓ VERIFIED | 559 raw lines (<=620); `mod waterline;` 25; re-exports 35-37 (no `lift`); `after_stream` order `sync_spelling` 368 → `waterline::lift` 369 → `scroll::drain` 370; clears 149/308-311/416; `#![forbid(unsafe_code)]` present |
| `packages/desktop/features/workspace-registry/src/sessions.rs` | `session_reconnected` waterline clear | ✓ VERIFIED | 492 raw lines (<=520); clear at 269 in same `registry_mut` block before store clear; `session_event` untouched |
| `packages/desktop/features/workspace-registry/src/actions.rs` | Fold hook in `set_expanded_in` | ✓ VERIFIED | 737 raw lines (<=760); unavailable guard first; `changed` → `expanded_changed` → `if !expanded { fold }` at 167-172 |
| `packages/desktop/features/workspace-registry/src/view.rs` | Key helpers, sidebar slice + Show more row, `focus_order`, `on_row_key` | ✓ VERIFIED | 624 raw lines (<=760/target 700); helpers 51-60; open branch `total`/`shown` + `show_more_row` 128-156; `focus_order` Show more gate 516-518; `on_row_key` `focus_elem_key` 542; no Show less/cursor/link/selectable |
| `packages/desktop/crates/opencode-i18n/locales/rune/en.json` | `rune.registry.showMore.one`/`.other` exact | ✓ VERIFIED | 906-907: `Show 1 more` / `Show {{count}} more`; JSON parses; UTF-8 no BOM; other locale files unchanged |
| `packages/desktop/crates/opencode-i18n/locales/rune/zh.json` | `rune.registry.showMore.other` exact, no `.one` | ✓ VERIFIED | 631: `显示更多 {{count}} 条`; no `.one` key (CLDR other); JSON parses; UTF-8 no BOM |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | Append-only variant 9 edits | ✓ VERIFIED | 699 raw lines (<=720); exactly 5 planned edits; no new mod/use; `stories/shell/mod.rs`/`order.rs` unchanged |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` | Variant 9 fixture/trace/panel helpers | ✓ VERIFIED | 504 raw lines (<=520); `WL_DEMO_STEP`/`reset9`/`fixture9_value`/`seed_fixture9`/`advance_waterline`/`wl1..wl6`/`WL_LABELS`/`panel9`; variant-9 first-line guards; zero forbidden/assert tokens |

### Key Link Verification

| From | To  | Via | Status | Details |
| ---- | --- | --- | ------ | ------- |
| `view.rs` sidebar open branch | `waterline::show_more_row` → `activate_show_more` → pure `show_more` → single `registry_mut` `waterlines` insert | render slice `shown < total` | ✓ WIRED | `view.rs:128-156`, `waterline.rs:291-308,311-369`; zero storage/collapse |
| `actions.rs::set_expanded_in` | `waterline::fold` → `fold_reset` memory insert | fold hook after `expanded_changed` inside `if changed` + `if !expanded` | ✓ WIRED | `actions.rs:167-172`, `waterline.rs:197-223`; runtime fold interaction behavior-unverified |
| `view.rs` `focus_order`/`on_row_key` | `more_logical_key`/`focus_elem_key`/`more_elem_key` and terminal `workspace_header_key` focus | `focus_order` pushes `waterline:<dir>` only when rendered; `on_row_key` maps via `focus_elem_key` | ✓ WIRED | `view.rs:51-60,515-518,542`; `waterline.rs:325,342-358`; terminal focus observed in Story Pass C; keyboard path behavior-unverified |
| `show_more_row` | `opencode_i18n::plural!("rune.registry.showMore", remaining)` → en/zh locale keys | remaining = `total - shown` | ✓ WIRED | `waterline.rs:318`; `view.rs:129-130,153-154`; en/zh keys verified |
| `state.rs::rendered_sessions_for` | `crate::waterline::effective` + `State::waterline_for` + `State::row_open` → 7 existing consumers | single slice switch without signature change | ✓ WIRED | `state.rs:443-458`; consumers `view.rs`×2, `state.rs::has_visible_time_rows`, `lib.rs::nav_order`/`unread_uids`/`reveal_uid`, `focus.rs::rendered_session_owner`; `reveal_uid` scans only rendered slice and returns false for hidden/unmatched |
| `lib.rs::after_stream` | `waterline::lift` → one batched `registry_mut` into `ScopeState.waterlines` (`auto_high`/`required` only) | ordered after `sync_spelling`, before `scroll::drain` | ✓ WIRED | `lib.rs:366-370`; `waterline.rs:228-287`; runtime lift pass behavior-unverified |
| lifecycle clears (`hydrate`/`clear_disabled_state`/scope switch/reconnect) | `ScopeState.waterlines.clear()` | `lib.rs:149,308-311,416`; `sessions.rs:269` | ✓ WIRED | incremental `session_event`/`expanded_changed` never mention `waterline` |
| `v11.rs::seed_fixture9` | `opencode_feature_workspace_registry::seed_sessions_for_fixture` (current stamp, `ensure_server`, `index_session`, in-memory `set_expanded`) | Story preview fixture | ✓ WIRED | `v11.rs:420-432`; `waterline.rs:124-169`; `persists() == false` guard |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| `view.rs` sidebar session list | `sessions` | `Reg.rendered_sessions_for` over `sessions_for` (`SessionStore::rows_for`) sliced by `effective` | Yes | ✓ FLOWING |
| `view.rs` Show more count | `remaining = total - shown` | `sessions_for(...).len()` vs rendered slice len; passed to `show_more_row` | Yes | ✓ FLOWING |
| `waterline.rs` `lift` | `auto_high`/`required` | `sessions_for` full slice + `open_tabs_snapshot` + `active_session_id` filtered by shared predicate | Yes (runtime unobserved) | ✓ FLOWING (behavior-unverified at runtime) |
| `State` waterlines | per-scope map | `ScopeState.waterlines` memory `RefCell<BTreeMap>` (clicks/fold/lift/lifecycle) | Yes | ✓ FLOWING |
| `model.rs`/`to_json()` | `workspace-registry.v1` JSON | persisted document only; no waterline field | Yes (waterline excluded) | ✓ VERIFIED |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Feature crate compiles | `cd packages/desktop; cargo check -p opencode-feature-workspace-registry --offline` | Finished `dev` profile, exit 0 | ✓ PASS |
| Feature clippy `-D warnings` clean | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | Finished, exit 0, zero diagnostics | ✓ PASS |
| Desktop app compiles | `cargo check -p opencode-desktop --offline` | Finished, exit 0 (16 pre-existing unrelated warnings) | ✓ PASS |
| Guardrails 14/14 | `pwsh -NoProfile -File scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 1.3s)` | ✓ PASS |
| Web clock ban | `pwsh -NoProfile -File scripts/web.ps1 -Check` | `web clock: 2092 files in 60 crates, no std::time::Instant or SystemTime::now` | ✓ PASS |
| Git hygiene | `git status --porcelain -- packages/desktop; git diff --cached --name-only; git rev-parse HEAD` | 10 modified tracked + untracked `waterline.rs`; staged empty; `0b1597ca003c99954645c2e501b9c36da4ba5c45` | ✓ PASS |
| Story variant 9 + real-host evidence (recorded, scripts cleaned) | `09-03-SUMMARY`/`09-04-SUMMARY` recorded hashes/readouts; `T/p9-*` absent | Recorded `p09-story-v9-full: OK` + `observed_checks_pass: true`; temp dirs count 0 | ✓ PASS (recorded; not re-run) |

### Probe Execution

None — no `scripts/*/tests/probe-*.sh` or phase-declared probes exist for this phase; no probes executed.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ---------- | ----------- | ------ | -------- |
| WAT-01 | 09-01, 09-02, 09-03, 09-04 | First 5 render + localized plural `Show more` with `N = total - effective`; beyond 5 not rendered | ✓ SATISFIED | Truth 1, 15, 17; `state.rs:443-458`, `view.rs:128-156`, `waterline.rs:318`, en/zh keys |
| WAT-02 | 09-01, 09-02, 09-03, 09-04 | +5 reveal, count update, no collapse, zero storage write | ✓ SATISFIED | Truth 2; `waterline.rs:69-78,110-118,291-308`; Story Pass B; real-host tap1 + zero write |
| WAT-03 | 09-01, 09-02, 09-03, 09-04 | Tail `<=5` reveals all + removes button, no stranded rows | ✓ SATISFIED | Truth 3; `waterline.rs:73-74,307`; Story Pass C; real-host tap2 |
| WAT-04 | 09-01, 09-02, 09-03, 09-04 | `<=5` total renders all (empty state at 0), no button | ✓ SATISFIED | Truth 4; `effective`; Story wl4 boundaries |
| WAT-05 | 09-01, 09-02, 09-03, 09-04 | No `Show less`; only fold collapses | ✓ SATISFIED | Truth 5; grep zero; fold-only path |
| WAT-06 | 09-01, 09-03, 09-04 | Whole-slice attention lift `working`/`approval`/`input` at index `<50`, 49→50, 50 no lift, no viewport scroll | ? NEEDS HUMAN | Truth 6 verified for pure predicate/bound; Truth 7 lift pass runtime + `lift_real_host_not_observed` pending human/Phase 12 ACC-05 |
| WAT-07 | 09-01, 09-03, 09-04 | Selected/open session at index `<50` lifts even idle/unread/failed via shared predicate | ? NEEDS HUMAN | Truth 6 shared predicate + Story trace verified; Truth 7 runtime lift pass unobserved |
| WAT-08 | 09-01, 09-03, 09-04 | Non-selected unread/failed/idle never lift | ? NEEDS HUMAN | Truth 6 pure predicate/matrix verified; Truth 7 runtime lift pass unobserved |
| WAT-09 | 09-01, 09-02, 09-03, 09-04 | Formula, stored-only-on-click/fold/lifecycle, never auto-decrease, steady frames zero mutation & zero storage writes | ? NEEDS HUMAN | Truth 8 formula/storage verified + real-host zero write; Truth 9 steady-frame runtime invariant unobserved |
| WAT-10 | 09-02, 09-03, 09-04 | Fold resets stored to `max(5, required_at_fold)` in memory; reopen from baseline without bare-5 bounce; no persisted write | ? NEEDS HUMAN | Truth 10 fold math + hook verified; runtime fold/reopen interaction unobserved |
| WAT-11 | 09-01, 09-02, 09-03, 09-04 | Memory-only per-scope, never serialized, resets on lifecycle, incremental events never reset | ✓ SATISFIED | Truth 11; `state.rs` memory map; model/to_json clean; clears; real-host relaunch reset + expanded persisted |
| WAT-12 | 09-01, 09-02, 09-03, 09-04 | Hidden sessions absent from focus/nav/unread/reveal; Show more focusable/keyed/ordered/focus handoff; no `registry-row-` prefix | ? NEEDS HUMAN | Truth 12 nav/reveal/keys + Truth 13 terminal pointer focus observed; keyboard traversal/focus ring/non-terminal focus retention human-pending |

**Orphaned requirements check:** REQUIREMENTS.md traceability maps exactly WAT-01..WAT-12 to Phase 9; all 12 appear in at least one PLAN frontmatter `requirements` field (09-01 covers WAT-01..12, 09-02 covers WAT-01..05/10/12, 09-03/09-04 cover all 12). No orphaned requirement IDs.

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts. (`check.decision-coverage-verify` → `total: 8, honored: 8, not_honored: []`, non-blocking.)

### Anti-Patterns Found

No blocking anti-patterns. Zero `TBD`/`FIXME`/`XXX` debt markers, zero tests (`#[test]`/`cfg(test)`), zero stub implementations in the waterline paths, no empty returns/hardcoded placeholders in the slice/Show more flow, no `#[allow(dead_code)]`, no wildcard imports, no `std::time::Instant`/`SystemTime`.

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| `packages/desktop/features/workspace-registry/src/actions.rs` | 134-137 | `remove_in` does not clear `ScopeState.waterlines` (09-REVIEW WR-01) | ⚠️ Warning | Removing then re-adding the same directory can inherit old `stored`/`auto_high`; not a literal WAT must-have failure (WAT-11 lists hydrate/mode/scope/reconnect resets), tracked open in `09-REVIEW-DISPOSITION.md` |
| `packages/desktop/features/workspace-registry/src/waterline.rs` | 342-355 | Show more unmount via non-click path (refresh/availability/lift) not in focus-restore ownership (09-REVIEW WR-02) | ⚠️ Warning | Keyboard focus could dangle if the button disappears without a terminal click; routed to human verification, open review finding |
| `packages/desktop/features/workspace-registry/src/waterline.rs` | 327-328 | `.append_control_description(label.clone())` duplicates accessible name (09-UI-REVIEW) | ⚠️ Warning | Screen reader may announce the count twice; visual/a11y quality, routed to human verification |
| `packages/desktop/features/workspace-registry/src/waterline.rs` | 324-343 | Missing `.hover_group_focus()` on Show more row (09-UI-REVIEW) | ⚠️ Warning | Keyboard focus does not light up the muted text like adjacent rows; UI quality, human-pending |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` | 423-425 | `seed_fixture9` calls `session_menu::hydrate`/`session_viewed::poll` to stabilize stamp (09-REVIEW IN-06) | ℹ️ Info | Documented deviation to keep seeds past `flush_loads`; Story-only side effect, no production impact |

### Human Verification Required

1. **Human visual/keyboard Show more acceptance (09-UI-REVIEW)**
   **Test:** With a row showing >5 sessions, drive Show more by keyboard only (Up/Down/Home/End, Tab, Enter/Space) and verify focus ring, accessible name/description, hover/keyboard text styling, non-terminal focus retention, scroll-into-view after non-terminal activation, terminal focus on owning header, themes/RTL/reduced-motion.
   **Expected:** Visible focus ring; Show more reached in traversal only when rendered; hidden sessions absent from traversal/reveal; terminal click focuses owning workspace header; accessible description adds context rather than duplicate name; keyboard focus visibly highlights the row like adjacent rows.
   **Why human:** Code-only UI review; no screenshots/UI-SPEC or human keyboard session; human visual/keyboard rows remain `pending (manual/human-attended)`.

2. **Real-host auto-lift zero-write observation**
   **Test:** In a live isolated row with >5 sessions, make a session below the waterline `working`/`approval`/`input` or select it at index `<50`; inspect rendered slice and offline client `workspace-registry.v1` value/`updated_at`.
   **Expected:** Row reveals `index+1` without click (index 49→50, index 50 no lift); zero client storage write after settle; no viewport scroll.
   **Why human:** `09-04-SUMMARY` recorded `lift_real_host_not_observed`; Phase 12 `ACC-05` owns the real-host auto-lift zero-write record.

3. **Fold/reopen waterline reset**
   **Test:** Expand a row with >5 sessions, raise/lift its waterline, fold the row, then reopen it; inspect stored baseline and persisted `expanded`.
   **Expected:** Stored baseline merges `max(5, required_at_fold, auto_high)`, `auto_high`/`required` clear, reopen renders from baseline with no bare-5 bounce and zero persisted waterline write.
   **Why human:** No Story or real-host interaction exercises fold/reopen on an open waterline row; only pure `fold_reset` trace (wl3) and code wiring exist.

4. **Non-click unmount focus recovery & remove/re-add waterline baseline (09-REVIEW WR-02 / WR-01)**
   **Test:** While Show more is focused, cause it to disappear via background session refresh/availability/auto-lift; and remove then re-add the same directory after raising its waterline.
   **Expected:** Focus moves to owning visible header; re-added directory starts from baseline waterline (5/required) rather than inherited `stored`/`auto_high`.
   **Why human:** Open review warnings; interaction paths are unexercised by Story/real-host harness and cannot be certified by code audit alone.

### Gaps Summary

No blocking gaps. All 11 production artifacts exist, are substantive, and are wired into the single slice switch (`rendered_sessions_for`), the Show more render/activation edge, the fold hook, the lift stage, lifecycle clears, and the Story variant 9 fixture/preview. Locked formulas (`BASE_ROWS=5`, `MORE_STEP=5`, `LIFT_LIMIT=50`, `effective`, `next_waterline`, `fold_baseline`/`fold_reset`, `required_row`, `needs_lift`, `apply_lift`, `show_more`) match the plans exactly; locales are exact and valid; `model.rs`/`to_json` contain no waterline keys; forbidden surfaces are untouched; independent static gates (feature check/clippy `-D warnings`, desktop check, guardrails 14/14, web clock check) pass; repository remains uncommitted on HEAD `0b1597ca003c99954645c2e501b9c36da4ba5c45` with only the 10 tracked modifications plus untracked `waterline.rs`.

Four behavior-dependent truths remain ⚠️ PRESENT_BEHAVIOR_UNVERIFIED (host-aware `lift` runtime, steady-frame zero-mutation invariant, fold/reopen reset runtime, keyboard/focus-ring/non-terminal-focus Show more interaction) because the code is present and wired but no Story/real-host observation exercises them; the real-host run explicitly recorded `lift_real_host_not_observed`. Human visual/keyboard acceptance rows remain `pending (manual/human-attended)`. No review finding rises to a must-have failure; the open code-review warnings/info (WR-01, WR-02, IN-01..IN-06) and UI-review warnings are quality/UX follow-ups, not phase-goal blockers.

---

_Verified: 2027-01-01T05:40:00Z_
_Verifier: the agent (gsd-verifier)_
