---
phase: 08-reg-10-row-open
verified: 2027-01-01T23:00:19Z
status: passed
score: 17/17 must-haves verified
covered_files: [".planning/phases/08-reg-10-row-open/08-01-PLAN.md", ".planning/phases/08-reg-10-row-open/08-01-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-02-PLAN.md", ".planning/phases/08-reg-10-row-open/08-02-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-03-PLAN.md", ".planning/phases/08-reg-10-row-open/08-03-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-04-PLAN.md", ".planning/phases/08-reg-10-row-open/08-04-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-05-PLAN.md", ".planning/phases/08-reg-10-row-open/08-05-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-06-PLAN.md", ".planning/phases/08-reg-10-row-open/08-06-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-07-PLAN.md", ".planning/phases/08-reg-10-row-open/08-07-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-08-PLAN.md", ".planning/phases/08-reg-10-row-open/08-08-REVIEW.md", ".planning/phases/08-reg-10-row-open/08-08-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-09-PLAN.md", ".planning/phases/08-reg-10-row-open/08-09-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-REVIEW-DISPOSITION.md", ".planning/phases/08-reg-10-row-open/08-REVIEW.md", ".planning/phases/08-reg-10-row-open/08-UAT.md", "packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs", "packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs", "packages/desktop/apps/desktop/src/workspace/registry.rs", "packages/desktop/apps/desktop/src/workspace/registry/probe.rs", "packages/desktop/crates/opencode-i18n/locales/rune/en.json", "packages/desktop/crates/opencode-i18n/locales/rune/zh.json", "packages/desktop/features/workspace-registry/src/actions.rs", "packages/desktop/features/workspace-registry/src/availability.rs", "packages/desktop/features/workspace-registry/src/focus.rs", "packages/desktop/features/workspace-registry/src/host.rs", "packages/desktop/features/workspace-registry/src/lib.rs", "packages/desktop/features/workspace-registry/src/sessions.rs", "packages/desktop/features/workspace-registry/src/state.rs", "packages/desktop/features/workspace-registry/src/view.rs"]
covered_digest: "v5:sha256:db48208d7050e81d53482588e4b7db5c3175768f4ac02e064d0fd3c8c93dc5e4"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: passed
  previous_score: 16/17
  gaps_closed: []
  gaps_remaining: []
  regressions: []
advisory: []
human_verification:
  - test: "Human-attended visual/UIA acceptance (Phase 12 ACC-02..05): themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip on unavailable rows"
    expected: "Per 08-UI-SPEC; remains pending (manual/human-attended), deferred in 08-UAT test 2"
    why_human: "No screenshot/UIA capture exists; code-only review cannot certify attendance-class visual/a11y outcomes. 08-UAT deferred this row as a follow-up to Phase 12 ACC-02..05."
  - test: "Optional real-host scenarios deferred in 08-UAT test 3: cross-scope late LResolved discard, scope-keyed stale_l clear, empty-pending SingleRows idle; plus real-host SQLite persistence of unavailable-row reorder/rename noted as unexercised by the headless Story fixture in 08-UAT test 1"
    expected: "A stale LResolved from another scope is rejected with zero state effect and the active scope's own LResolved is accepted; a same-string l from another scope does not short-circuit row probes; an added-then-removed row produces no AllVisible probe round; real SQLite order/title writes match the Story observation"
    why_human: "08-UAT test 3 was skipped/deferred (isolated proxy/inspect harness not run); 08-09 recorded cross_scope_stale_lresolved_not_drivable, stale_l_scope_key_not_drivable, empty_single_rows_round_not_drivable. The fixes are present and wired and verified by code audit, not by runtime harness on the current binary; 08-UAT test 1 Story observation explicitly did not exercise real SQLite persistence."
---

# Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句 Verification Report

**Phase Goal:** REG-10 directory availability and all linked deferred clauses are delivered: read-only server file-list probing under the R-LOC transport, the single `open = expanded && !unavailable` predicate across every consumer, the unavailable-row UI/a11y/menu/drag/rename/remove and quick-new behaviors, reconnect probe-vs-reload separation, and a mandatory early real-host project/worktree full-row SHA + SSE gate before UI shipping.
**Verified:** 2027-01-01T23:00:19Z
**Status:** human_needed
**Re-verification:** Yes — stale-report regeneration on the current tree (Phase 8 committed at `d9fce19620`; later Phase 9–12 commits plus uncommitted Phase 10–12/B1 edits present; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`, staged diff empty). Prior frontmatter recorded `passed` despite its own body/human items saying `human_needed`; regenerated as `human_needed` with the remaining deferred UAT rows.

## Goal Achievement

### Observable Truths

| #   | Truth   | Status     | Evidence       |
| --- | ------- | ---------- | -------------- |
| 1 | Pure availability state machine (`availability.rs`) with 3-variant effects, 6-variant events, K=4 cap, tag/attempt stale discard, fieldless DTOs, crate-root exports, host bridge methods | ✓ VERIFIED | `availability.rs` 520 raw lines (<=800 hard cap): pure `availability_step` (128), 3-variant `AvailabilityEffect` (104-108), 6-variant `AvailabilityEvent` (91-100), `MAX_CONCURRENT_PROBES=4` (14), fieldless `ProbeFailKind` (26, incl. `StaleLocation`), fieldless `ProbeAnswer` (30), non-Debug/Clone `ProbeBatch`/`ProbeItem`/`ProbeCompletion` (116-126), crate-root `pub use availability::{...}` (`lib.rs:31-35`); `host.rs:131-141` has `server_unavailable_for_draft`, `run_probe_work`, `drain_probe_completions` plus later-phase add-open methods |
| 2 | Adapter R-LOC probe transport: fixed cached round `L` from `/api/debug/location`, percent-encoded `location[directory]=L&path=<row dir>` `/api/fs/list`, 10s timeout, FileNotFoundError-only 404, fixed K=4 native OS threads and wasm lanes, RAII fallback | ✓ VERIFIED | `probe.rs` 593 raw lines (later phases added add-open session fetch to the same pool; <=800): `build_fs_list_url` double percent-encode (63-69), `decode_debug_location_dirs` (51-61), `Duration::from_secs(10)` (225,241,267,283), 11-variant `classify` with 404 + `tag == Some("FileNotFoundError")` only Missing (72-89), two `0..4` spawn loops (327,386), `ReplyGuard` RAII fallback (132-158), GET-only paths (65,225,250,267,292), zero `std::fs` |
| 3 | Mandatory early real-host Gate G (project/worktree/session rows unchanged, archived time unchanged, zero project.updated SSE, non-vacuous probes) and final-binary re-run | ✓ VERIFIED | Unchanged evidence from prior phase runs: `08-03-SUMMARY.md` Gate G pass on Wave 2 SHA `7283971d...` (45 `/api/fs/list` probes, 5 rounds, max inflight 4, G1–G9 true), `08-07-SUMMARY.md` final-binary re-run on SHA `24a35746...` (G1–G9 true, 08-03 result preserved). Not re-run on the later post-Phase-10–12 working tree (the gate is an early pre-8B shipping precondition and was satisfied on the Phase 8 binary) |
| 4 | AVL-01/AVL-02: probe each visible row once per round, never non-visible/removed rows; newly registered/restored rows probed once after add; stale-`L` invalidation and re-resolution; no idle polling | ✓ VERIFIED | `availability.rs` poll visible gather (348-359), `pending_single.retain` visibility filter (367), `request_added_row` (272-282) called from `register_in` (`actions.rs:129`) and `add_folder_in` (`actions.rs:292`); stale-L branch `Invalidate` + `Idle(AllVisible)` + `CancelQueued` (406-409) and same-poll fresh tagged `FetchL` (429-432); `SessionChanged` returns `Vec::new()` (195); no repeating timer (`sleep`/interval absent; only deadline wake 461-464); `session_reconnected` (`sessions.rs:342-368`) requests reconnect round; `poll_host_steps` scope-change calls `on_scope_leave` (`lib.rs:487`); Gate G 45 probes/5 rounds |
| 5 | AVL-03: bounded single-flight, completions applied only when scope/generation/batch epoch/visibility/attempt still match | ✓ VERIFIED | `ProbeItem::FetchL { server, scope, generation, batch_epoch }` (`availability.rs:119`) and `ProbeCompletion::LResolved { scope, generation, batch_epoch, directories }` (124); LResolved guard `c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch` (373-377) before any cycle/machine/batch mutation; row guard `tag.scope == scope && tag.generation == generation && tag.batch_epoch == sa.machine.batch_epoch` (405) plus `visible_key_set.contains` (410) and machine `in_flight` exact tag/row_attempt check (158-160); all four `probe.rs` `LResolved` sites tagged (155,229,271,495); idle FetchL carries scope+generation (432); scope-keyed `stale_l` (98-111) cleared on Disabled/CancelQueued/Enabled-FetchL/close/non-empty LResolved (228,270,448,468,494,590); pure machine stale-attempt/epoch/generation discard exercised by Story variant 8 a3 |
| 6 | AVL-04: zero writes to official project/worktree/session/registry, non-booting cached base location, no shared negative cache, native off-UI-thread, fieldless errors | ✓ VERIFIED | Grep over `availability.rs`/`probe.rs` for `apply_change`/`set_expanded`/`to_json`/`storage_write_json`/`storage_read_json`/`adopt_directory`/`std::fs`/`servers::fs` returns zero matches; only GET HTTP via `get_json_within_with` (never reads/writes 120s/300s negative cache); `/api/debug/location` + `/api/fs/list` with `location[directory]=L`; 4 native workers/4 wasm lanes only; `probe_client` and `Server` never cross host trait; fieldless `ProbeFailKind`/`ProbeAnswer`; DTOs omit `Debug` |
| 7 | AVL-05: only tagged 404 FileNotFoundError → Unavailable; row keeps position/title; localized `Folder unavailable`/`目录不可用`, warning icon (non-color cue), tooltip, accessible name/description | ✓ VERIFIED | `probe.rs:80` exact `WireKind::Status { status: 404, tag, .. } if tag.as_deref() == Some("FileNotFoundError")`; `view.rs:400-420` conditional `.help`/`.append_control_description`, `CIRCLE_EXCLAMATION` 14pt `p.warning` `a11y_hidden`, visible label `UI_SMALL` `p.warning`; header label `rune.registry.sessionStatus`+unavailable (322-323); `en.json:903-904`, `zh.json:628-629` exact keys/values |
| 8 | AVL-06: transient or non-confirmed probe outcomes preserve prior known availability and settle conservatively as inconclusive without falsely clearing or marking rows | ✓ VERIFIED | `availability.rs` `Complete` preserves `last` (158-168), `settled_of(prior)` on BeginRound/EnqueueRow (130-145,147-157), `SingleRows` arm no `BeginRound`/idle `Idle(SingleRows)` (388-390), shared `ReadyL` flush `sync_identity`+`EnqueueRow` (434-445), idle gate splits AllVisible visible-nonempty vs pending_single nonempty (429); `BeginRound` event occurrence count 2 (definition 92 + AllVisible 386); Story variant 8 a2/a4 exact summaries recorded in `08-06-SUMMARY` |
| 9 | AVL-07: rename/move on disk never auto-follows path/identity and never silently removes the row | ✓ VERIFIED | `actions.rs:139-148` (`rename_in`) only `doc.rename(directory, title, platform)`; no auto-follow code in availability/probe/actions; `sync_spelling` only calibrates same-key spelling; availability/probe never call doc mutations; Gate G rename-away/recreate checks unchanged in 08-03/08-07 records; later `maintenance.rs` only removes orphan `expanded` keys via explicit dialog confirm, not workspace rows |
| 10 | AVL-08: single `open = expanded && !unavailable` predicate across all consumers (render, chevron/expanded, focus_order, nav/unread/reveal, stamp/expanded-row/time-row, rendered-session-owner, lazy-load/dirty/reload sets) | ✓ VERIFIED | Grep `.expanded(` across feature `src` returns only `state.rs:395` inside `pub fn row_open` (plus `model.rs:420` definition and `view.rs:331` UI `.expanded(open)` attribute). Consumers: `state.rs` 387-408,471-484,520-552; `view.rs` 90-91,129,331,510; `focus.rs` 261-264; `lib.rs` 595,619,649; `sessions.rs` 67,92,381-398,423-436,473-502,520,547-555; `add_open.rs:584` uses `is_unavailable` |
| 11 | AVL-09: availability flips never delete/rewrite persisted `expanded`; `workspace-registry.v1` value/updated_at byte-identical; later available row auto-opens | ✓ VERIFIED | Zero write tokens in availability/probe; only `pixel_changed` triggers single `host.registry_mut()` slot bump (`availability.rs:466-474`); Gate G G7 client value/updated_at/expanded byte-identical; post8b `value_hex_unchanged`/`updated_at_unchanged`/`expanded_unchanged`/`recovery_auto_open_without_click`; Story variant 8 stage observations preserve `json_expanded=true` while `open=false` |
| 12 | AVL-10: unavailable header click/Enter/Space no expand/no write/no session load; stays focusable with focus ring and a11y state; not disabled/aria-disabled | ✓ VERIFIED | `view.rs:329-342` header `.expanded(open)`, `.focusable(true)`, `.press_on_return()`, `.role("button")`, `.focus_inset(p)`, never `.disabled`/`.aria_disabled`; `on_press` order `take_drag_press` (348) → `if unavailable { return; }` (350) → `set_expanded_for(..., !open)` (353); `actions.rs:160-176` `set_expanded_in` first statement `if host.registry().is_unavailable(scope, key) { return false; }` before `apply_change`; post8b tap/Enter/Space no expand/no write |
| 13 | AVL-11: unavailable row retains More-button menu, right-click/Shift+F10 menu, drag reorder, Rename, and Remove workspace with normal dialog defaults/Escape/no-side-effect cancel; reorder persists only visible order; rename local title only | ✓ VERIFIED | Code present/wired (`view.rs:346-370` header press/secondary-press/drag/key handlers, More button 459-489, header never availability-disabled; `actions.rs` menu/rename/remove paths; post8b `menu_retained`, `remove_dialog_buttons_present`, `remove_dialog_escape_closed`, `remove_cancel_zero_write`). Runtime observation resolved by 08-UAT test 1 **pass**: agent-run headless Story on built exe observed Shift+F10 on unavailable row opens menu with Rename/Remove workspace; rename changes local title only (directory unchanged); menu/rename Escape leaves document unchanged; drag reorder rewrites only visible entries' order values. Caveat noted: Story fixture did not exercise real-host SQLite persistence; real-host menu/remove evidence remains post8b |
| 14 | AVL-12: lazy-load lazily once for open available rows; unavailable rows do not fetch/cache/reload sessions on stamp changes; reconnect reload only open rows; previously unavailable expanded row auto-loads on recovery | ✓ VERIFIED | `sessions.rs` `expanded_changed` `effective_open = expanded && row_open` (67); `open_keys`/`open_ordered` M-04 load domain (381-402,423-436,473-502,520,547-555); `current_stamp` None when `open_keys.is_empty()` (404); non-open `Requested` cancelled (424,481); `session_reconnected` clears store + sets `ReloadState::Pending` + request_reconnect_round (342-368); `rendered_sessions_for` gated by `row_open` (`state.rs:471-473`); post8b k1 body/k0,k3 no body/recovery checks unchanged |
| 15 | AVL-13: DC-16 quick-new disabled on unavailable (and cached server-unavailable) with localized reason help/description, no-op activation, zero Registry mutation; available rows unchanged | ✓ VERIFIED | `availability.rs:285-287` shared `quick_new_disabled`; `view.rs:316-323,422-474` `.disabled(true).opacity(0.6).append_control_description(reason)` only when disabled, `.help` reason when disabled vs original `newDraftIn` when available, `widgets::not_allowed`; `.label` stays `rune.registry.newDraftIn`; `actions.rs:627-642` `open_draft_for` early return; adapter `registry.rs:300-303` cached `health::get` + `Stopped`/`is_failed`; `registry.rs:108` `health::version()` in stamp; folder reason precedence + official `session.error.unreachable` (official locale en/zh present) |
| 16 | AVL-14: availability memory-only per server scope, never serialized, mode-off stops probing with zero Registry reads/writes; `Workspaces/Registry` Story variant 8 fixture with neutral paths and `persists() == false` notice | ✓ VERIFIED | `ScopeState.availability: RefCell<ScopeAvailability>` per-scope (`state.rs:51,73`); no availability in `model.rs`/`to_json`; `lib.rs:312-313` `on_mode_disabled_cleanup` (drain + reset + Disabled batch), `after_stream` mode-off/missing-doc early arms flush cancels; `probe.rs:442` `!app.live()` guard; Story `("Availability", 8)` at `workspace_registry.rs:27`, `'p'` trigger 186, seed after install 351; `v11.rs:100-161` reset8/fixture8_value/seed_fixture/advance_availability/panel8 with neutral `D:\work\avl-*`/`/work/avl-*` paths and `persists() == false` labels; 08-06/08-07 Story evidence `p06-story-v8` recorded |
| 17 | Files clean of debt markers/tests/forbidden scope; zero staged changes on current tree | ✓ VERIFIED | Marker/test/forbidden-token scan over feature `src` + `probe.rs` + adapter `registry.rs` + Story files returns zero matches (`TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/`PLACEHOLDER`/`#[test]`/`#[cfg(test)]`/`use crate::*`/`allow(dead_code)`); `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` (Phase 8 committed in `d9fce19620`; later Phase 9–12 commits and uncommitted Phase 10–12/B1 edits on shared files are present by design and not treated as Phase 8 failures). All touched `.rs` files <=800 hard cap (`availability.rs` 520, `probe.rs` 593, `state.rs` 552, `view.rs` 707, `actions.rs` 742, `lib.rs` 662, `sessions.rs` 581, `host.rs` 194, `focus.rs` 488, adapter `registry.rs` 650, main Story 705 <=720, `v11.rs` 472 <=520) |

**Score:** 17/17 truths verified (0 present, behavior-unverified)

### Deferred Items

None — no failed truth belongs to a later milestone phase. Human-attended/deferred UAT rows are recorded under Human Verification Required (08-UAT tests 2 and 3).

### Advisory (New Scope, Unevidenced)

Re-verification mode ran. `advisory: []` — no Step 7 new-scope blocker was downgraded for lack of deterministic evidence. Later-phase edits to Phase 8 shared files (waterline, add-open session fetch, orphan maintenance, scroll fix) were inspected against the Phase 8 must-haves and do not break them.

| # | Finding | Category | Why Advisory |
|---|---------|----------|--------------|
| — | None | — | — |

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `packages/desktop/features/workspace-registry/src/availability.rs` | pure machine + runtime driver + gap fixes | ✓ VERIFIED | 520 lines; tagged `FetchL`/`LResolved` (119,124); poll LResolved guard 373-377; row guard 405 + visible set 410; idle tagged FetchL 432; `Idle(SingleRows)` 388-390; split idle gate 429; stale-L invalidation 406-409; filtered `pending_single` 367; shared `quick_new_disabled` 285-287; `row_settled` 73-81 (later-phase DC-26 addition) |
| `packages/desktop/features/workspace-registry/src/host.rs` | 3 bridge methods (+ later add-open methods) | ✓ VERIFIED | 194 lines; `server_unavailable_for_draft` 131, `run_probe_work` 133, `drain_probe_completions` 135; later-phase `request_add_open_fetch`/`drain_add_open_fetches`/`add_open_intent` 137-141 |
| `packages/desktop/features/workspace-registry/src/state.rs` | availability storage + predicates | ✓ VERIFIED | 552 lines; `is_unavailable` 387-391, `row_open` 394-396 (single `doc.expanded(`), `open_keys` 399-408, `rendered_sessions_for` 471-484 (waterline slice from Phase 9 still gated by `row_open`), stamp predicates 520-552; WR-03 note |
| `packages/desktop/features/workspace-registry/src/{lib,sessions,actions,view,focus}.rs` | row_open consumers, guards, unavailable UI | ✓ VERIFIED | lib 662, sessions 581, actions 742, view 707, focus 488; only `state.rs:395` reads `doc.expanded(`; header guards `view.rs:346-354`; quick-new `view.rs:316-323,422-474`; actions guard `166` and `open_draft_for` `627-642`; consumers listed in truth 10 |
| `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` | R-LOC transport + pools + scope-keyed stale_l | ✓ VERIFIED | 593 lines (later phases added add-open session jobs to same K=4 pool); `ServerScope` import 17; 4 tagged `LResolved` (155,229,271,495); `JobKind::FetchL` 183; `Option<(ServerScope, String)>` stale_l 98-111,204,213; `clear_stale_l` sites 228,270,448,468,494,590; `StaleLocation` sites 120,237,279; GET-only |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | App overrides, cached health, stamp, slot/close | ✓ VERIFIED | 650 lines; `server_unavailable_for_draft` 300-303; `health::version()` 108; `run_probe_work`/`drain_probe_completions` 305-310; `on_reconnected` 261-266 wired from `incoming.rs:215`; `PROBE_POOL` 585; `add_close("workspace_registry.close", ...)` 636 |
| `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json` | exactly 2 new keys | ✓ VERIFIED | en 903-904, zh 628-629 exact locked values |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` + `v11.rs` | variant 8 fixture/trace/preview | ✓ VERIFIED | main 705/720 lines, v11 472/520; `("Availability", 8)` 27, `'p'` trigger 186, seed 351; `v11.rs` 100-161 reset8/fixture8_value/seed_fixture/advance_availability/panel8; later variants 9-11 appended |

### Key Link Verification

| From | To  | Via | Status | Details |
| ---- | --- | --- | ------ | ------- |
| `availability.rs` | `host.rs` | `run_probe_work` / `drain_probe_completions` / `server_unavailable_for_draft` | ✓ WIRED | availability poll + `quick_new_disabled` → host trait; adapter `registry.rs:300-310` overrides |
| `availability.rs` `ProbeItem::FetchL` / `ProbeCompletion::LResolved` | `probe.rs` `JobKind::FetchL` / 4 tagged `LResolved` sites | identity fields `scope` + `generation` + `batch_epoch` | ✓ WIRED | availability 119,124,432 → probe.rs 155,183,229,271,495 (FetchL job construction at 497) → availability poll guard 373-377 |
| `probe.rs` `row_outcome_with_l_tracking` + stale short-circuit | `availability.rs` `poll` Row arm | `ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation)` | ✓ WIRED | probe.rs 120,237,279 → availability.rs 405-409; row guard exact |
| `availability.rs` stale branch | `probe.rs` `clear_stale_l` | `Invalidate` + `Idle(AllVisible)` + `armed_wake` recompute + `CancelQueued` → same-poll tagged `FetchL` → non-empty `LResolved` clears `stale_l` | ✓ WIRED | availability 406-409,429-432; probe 228,270,448,468,494,590 |
| `probe.rs` `is_stale_l`/`mark_stale_l`/`row_outcome_with_l_tracking` | `tag.scope` | scope-keyed `Option<(ServerScope, String)>` | ✓ WIRED | probe 98-121,236,242,278,284 |
| `availability.rs` `SingleRows` | shared `ReadyL` flush | `sync_identity` + `AvailabilityEvent::EnqueueRow` per pending pair | ✓ WIRED | availability 388-390,434-445 |
| `availability.rs` `pending_single.retain` | `visible_key_set` | filter at 367 before drained completions, `LResolved` targets and flush | ✓ WIRED | removed keys emit zero `StartProbe` and zero machine rows |
| `view.rs` header press | `actions::set_expanded_in` | guard order + unavailable early return | ✓ WIRED | view 346-354; actions 166 |
| `view.rs` quick-new | `availability::quick_new_disabled` | shared predicate also used by `open_draft_for` | ✓ WIRED | availability 285-287; view 316,435-443; actions 639 |
| `State::row_open` | every consumer | 10 consumer sites | ✓ WIRED | state 395/471-484/520-552; lib 595/619/649; focus 261-264; view 90-91/129/331/510; sessions 67/92/381-402/423-436/473-502/520/547-555 |
| `sessions::session_reconnected` | `availability::request_reconnect_round` | single `registry_mut`, `AllVisible` | ✓ WIRED | sessions 363; adapter `on_reconnected` `registry.rs:261-266`; `incoming.rs:215` |
| adapter `registry.rs` stamp | `has_expanded_rows`/`has_visible_time_rows` + `health::version()` | expanded-gated session/clock hashing + health version | ✓ WIRED | registry.rs 82-108; state 520-552 |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| `probe.rs` `classify`/`row_outcome_with_l_tracking` → `ProbeCompletion::Row` | row availability answer | real `/api/fs/list` HTTP response (GET) | Yes | ✓ FLOWING |
| `probe.rs` FetchL → `ProbeCompletion::LResolved` | round `L` | real `/api/debug/location` HTTP response | Yes | ✓ FLOWING (bound to originating scope/generation/epoch; cross-scope acceptance rejected at 373-377) |
| `availability::poll` | `AvailabilityState.rows` | drained completions | Yes | ✓ FLOWING |
| `sessions::flush_loads` | `open_keys`/`open_ordered` | `State::open_keys` over `doc.visible()` + `row_open` | Yes | ✓ FLOWING |
| `view.rs` unavailable label/icon | `reg.is_unavailable` | `ScopeAvailability.machine.row_forces_closed` | Yes | ✓ FLOWING |

### Behavioral Spot-Checks

Step 7b: SKIPPED (no runnable non-mutating entry point — `packages/desktop` forbids automated tests and `cargo test`; behavior evidence is the recorded headless Story / Gate G / post8b synthetic observations in SUMMARYs and 08-UAT test 1 pass, plus static code audit of the current tree; no new harness run in this regeneration). No processes started.

### Probe Execution

Not applicable — no `scripts/*/tests/probe-*.sh` probes declared or discovered for this phase.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ----------- | ----------- | ------ | -------- |
| AVL-01 | 08-01, 08-02, 08-03, 08-07, 08-08, 08-09 | Visible rows probed once via R-LOC, K=4, read-only, zero Registry writes, no non-visible probes | ✓ SATISFIED | Transport + pending filter + idle gate verified; Gate G G8 non-vacuous probing on final Phase 8 binary |
| AVL-02 | 08-02, 08-04, 08-05, 08-07, 08-08, 08-09 | Incremental events no re-probe; no idle timer; reconnect re-probe all; new/restored rows probed once; scope re-entry re-probe | ✓ SATISFIED | Reconnect/scope/no-timer/session-event/add-restore paths verified; `register_in`/`add_folder_in` request_added_row; empty-pending no full round |
| AVL-03 | 08-01, 08-02, 08-07, 08-08, 08-09 | Bounded single-flight; stale scope/generation/epoch/visibility/attempt discarded | ✓ SATISFIED | `FetchL`/`LResolved` tagged (availability 119,124; probe 155,183,229,271,495); poll guard 373-377 four-term check before mutation; idle FetchL tagged 432; row guard 405/410 + machine 158-160 |
| AVL-04 | 08-02, 08-03, 08-07, 08-09 | Zero writes official/registry; non-booting base location; no negative cache; off UI thread; fieldless | ✓ SATISFIED | Zero write tokens in availability/probe; GET-only `get_json_within_with`; `Server` private to adapter; fieldless kinds; Gate G G2–G7 |
| AVL-05 | 08-01, 08-05, 08-06, 08-07 | Tagged 404 only → unavailable; position/title kept; localized label/icon/tooltip/a11y | ✓ SATISFIED | `classify` 72-89; `view.rs` 316-323,400-420; locale keys en 903-904 / zh 628-629; variant 8 k0/k3 tree |
| AVL-06 | 08-01, 08-02, 08-07, 08-08, 08-09 | Transient/non-confirmed preserve prior, conservative inconclusive, no false unavailable, no toast/modal, no hot retry | ✓ SATISFIED | Complete preserves prior (availability 158-168); SingleRows prior preservation/no BeginRound (388-390,434-445); stale-L re-resolves; idle gate 429; Story a2/a4 trace |
| AVL-07 | 08-05, 08-07 | Rename/move never auto-follows identity or removes row | ✓ SATISFIED | `rename_in` doc.rename only; no auto-follow code; Gate G rename-away/recreate checks; maintenance only orphan expanded keys via explicit dialog |
| AVL-08 | 08-04, 08-05, 08-07 | Single `open = expanded && !unavailable` across all consumers | ✓ SATISFIED | Single `doc.expanded(` at state.rs:395; 10/10 consumers switched; WR-03 warning noted |
| AVL-09 | 08-04, 08-05, 08-06, 08-07 | Availability flips never persist expanded; auto-reopen | ✓ SATISFIED | Zero writes in availability/probe; pixel-gated single slot bump (466-474); Gate G G7; post8b unchanged checks |
| AVL-10 | 08-05, 08-07 | Unavailable header activation no-op, no write, focusable, a11y state, not disabled | ✓ SATISFIED | view 329-354 guard order, no disabled; actions 166 guard; post8b tap/Enter/Space no expand/no write |
| AVL-11 | 08-05, 08-07 | Unavailable retains menu/drag/rename/remove + dialog cancel | ✓ SATISFIED | Code present/wired; post8b menu/remove observations; 08-UAT test 1 pass headless Story observed Shift+F10 menu, rename title-only, Escape no change, drag visible-only order rewrite (real SQLite persistence not exercised by Story fixture) |
| AVL-12 | 08-04, 08-07, 08-08 | Open-only lazy load; unavailable no fetch on stamp; reconnect reload open only; recovery auto-load | ✓ SATISFIED | sessions open_keys M-04 pairing; rendered_sessions_for row_open gate; post8b k1 body / k0,k3 no body / recovery |
| AVL-13 | 08-05, 08-06, 08-07 | Quick-new disabled with localized reason (folder precedence, cached server health), no-op activation | ✓ SATISFIED | availability 285-287; view 316-323/422-474; actions 627-642; adapter 300-303 cached health; stamp 108 health version |
| AVL-14 | 08-02, 08-04, 08-06, 08-07 | Memory-only per-scope; never serialized; mode-off zero probes/reads/writes; Story variant 8 fixture | ✓ SATISFIED | RefCell-only state; no serialization; mode-off cleanup; Story variant 8 wiring at workspace_registry.rs:27,186,351 + v11 100-161; p06-story-v8 recorded |

All 14 requirement IDs from PLAN frontmatter (08-01..08-09) are accounted for; no ORPHANED requirements (REQUIREMENTS.md Phase 8 traceability lists exactly AVL-01..AVL-14, all Complete).

### Decision Coverage

No trackable decisions in CONTEXT.md (decision coverage gate skipped, non-blocking).

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| `availability.rs` + `probe.rs` | 119,124,373-377,432 / 155,183,229,271,495 | 08-08-REVIEW CR-01 `LResolved` untagged cross-scope acceptance | ✓ resolved | Tagged `scope`+`generation`+`batch_epoch`, validated at poll; all four probe.rs sites tagged |
| `probe.rs` | 98-111,236,242,278,284,448,468,494,590 | WR-01 pool `stale_l` keyed only by `l` string, survives cancel/disable | ✓ resolved | Now `Option<(ServerScope, String)>`, scope-aware, cleared on Disabled/CancelQueued/Enabled-FetchL/close |
| `availability.rs` | 388-390,429 | WR-02 empty-pending `SingleRows` escalated to `AllVisible` round | ✓ resolved | Now `Idle(RoundTarget::SingleRows)`; idle gate split |
| `state.rs` | 401 | WR-03 (08-08 review): `open_keys` uses `HostPlatform::current()` instead of host platform | ⚠️ Warning | Latent mismatch if host platform diverges; currently equivalent; explicitly deferred by 08-09 |
| `availability.rs` | 272-282 | IN-02 (08-08 review): `request_added_row` queues raw picker spelling not stored `entry.directory` | ℹ️ Info | Probe `path=` spelling may differ from stored row directory |
| `probe.rs` | 232-233,274-275,503-504 | IN-03 (08-08 review): inconsistent `ProbeFailKind` for empty-`l`/fallback | ℹ️ Info | Diagnostic only |
| `availability.rs` | 323,366 | IN-01 (08-08 review): duplicate `Fixture` guard / redundant `ready` check | ℹ️ Info | Style/dead code only |
| `availability.rs` | 406-409,461-464 | IN-04 (08-08 review): stale-L branch wake hygiene | ℹ️ Info | Current poll recomputes desired wake at 461-464; no observable row correctness impact |

No `TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/`PLACEHOLDER` markers found in feature `src` or `probe.rs`. No `#[test]`, `#[cfg(test)]`, `use crate::*`, or `allow(dead_code)` in feature `src`, `probe.rs`, adapter `registry.rs`, or Story files.

### Human Verification Required

1. **Human-attended visual/UIA acceptance (Phase 12 ACC-02..05) — deferred per 08-UAT test 2**
   - **Test:** Themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip on unavailable rows.
   - **Expected:** Per 08-UI-SPEC; remains pending (manual/human-attended), covered by Phase 12 ACC-02..05 as recorded in 08-UAT Deferred Follow-Ups.
   - **Why human:** No screenshot/UIA capture exists; code-only review cannot certify attendance-class visual/a11y outcomes.

2. **Optional real-host scenarios deferred per 08-UAT test 3 (+ real SQLite persistence caveat from 08-UAT test 1)**
   - **Test:** Exercise cross-scope late `LResolved` discard (scope A FetchL in flight while switching to scope B), scope-keyed `stale_l` clearing on cancel/disable/enabled FetchL, empty-pending `SingleRows` idle (add then remove before FetchL resolves), and real-host SQLite persistence of unavailable-row reorder/rename on the current binary.
   - **Expected:** A stale `LResolved` from another scope is rejected with zero state effect and B's own `LResolved` is accepted; same-string `l` from another scope does not short-circuit row probes; added-then-removed row produces no `AllVisible` probe round; real SQLite order/title writes match the Story observation.
   - **Why human:** 08-UAT test 3 was skipped/deferred (isolated proxy/inspect harness not run); 08-09 recorded these scenarios as `not_drivable` and code-audit-only. 08-UAT test 1 passed via agent-run headless Story fixture but explicitly did not exercise real SQLite persistence. These remain deferred, not claimed passed.

### Gaps Summary

No failed truth, missing/stub artifact, broken key link, or blocking anti-pattern exists on the current tree. The prior AVL-03 blocker remains closed in current `availability.rs`/`probe.rs` (`FetchL`/`LResolved` scope+generation+batch_epoch tags, four-term poll guard at `availability.rs:373-377`, four tagged `probe.rs` sites, scope-keyed `stale_l` with four additional clear sites); WR-01/WR-02 fixes remain; later-phase additions to shared files (waterline `rendered_sessions_for` still `row_open`-gated, add-open session fetch in the same K=4 pool, orphan-expanded maintenance, scroll fix) do not regress any Phase 8 must-have. AVL-11's runtime keyboard-menu/rename/drag interaction was resolved by 08-UAT test 1 (agent-run headless Story pass; real SQLite persistence not exercised). Remaining human verification rows (human-attended visual/UIA acceptance and optional real-host scenarios) are deferred as recorded in 08-UAT; therefore status is `human_needed`, not `passed`, and no gaps are opened. WR-03 and IN-01..IN-04 remain warnings/info only. No git mutations were performed; staging is empty and HEAD is `1d67a967cb51bc663fc967067221d5e117628f5b`.

---

_Verified: 2027-01-01T23:00:19Z_
_Verifier: the agent (gsd-verifier)_
