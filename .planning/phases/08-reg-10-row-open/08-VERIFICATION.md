---
phase: 08-reg-10-row-open
verified: 2026-12-31T08:26:56Z
status: human_needed
score: 16/17 must-haves verified
covered_files: [".planning/phases/08-reg-10-row-open/08-01-PLAN.md", ".planning/phases/08-reg-10-row-open/08-01-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-02-PLAN.md", ".planning/phases/08-reg-10-row-open/08-02-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-03-PLAN.md", ".planning/phases/08-reg-10-row-open/08-03-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-04-PLAN.md", ".planning/phases/08-reg-10-row-open/08-04-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-05-PLAN.md", ".planning/phases/08-reg-10-row-open/08-05-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-06-PLAN.md", ".planning/phases/08-reg-10-row-open/08-06-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-07-PLAN.md", ".planning/phases/08-reg-10-row-open/08-07-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-08-PLAN.md", ".planning/phases/08-reg-10-row-open/08-08-REVIEW.md", ".planning/phases/08-reg-10-row-open/08-08-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-09-PLAN.md", ".planning/phases/08-reg-10-row-open/08-09-SUMMARY.md", ".planning/phases/08-reg-10-row-open/08-REVIEW-DISPOSITION.md", ".planning/phases/08-reg-10-row-open/08-REVIEW.md", "packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs", "packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs", "packages/desktop/apps/desktop/src/workspace/registry.rs", "packages/desktop/apps/desktop/src/workspace/registry/probe.rs", "packages/desktop/crates/opencode-i18n/locales/rune/en.json", "packages/desktop/crates/opencode-i18n/locales/rune/zh.json", "packages/desktop/features/workspace-registry/src/actions.rs", "packages/desktop/features/workspace-registry/src/availability.rs", "packages/desktop/features/workspace-registry/src/focus.rs", "packages/desktop/features/workspace-registry/src/host.rs", "packages/desktop/features/workspace-registry/src/lib.rs", "packages/desktop/features/workspace-registry/src/sessions.rs", "packages/desktop/features/workspace-registry/src/state.rs", "packages/desktop/features/workspace-registry/src/view.rs"]
covered_digest: "v4:sha256:9f085e52c9c81987da6b252aa592fa3c98996dc6d1f774164ec5240ca18707ba"
behavior_unverified: 1
overrides_applied: 0
re_verification:
  previous_status: gaps_found
  previous_score: 15/17
  gaps_closed:
    - "AVL-03 stale FetchL completion discard: ProbeItem::FetchL and ProbeCompletion::LResolved now carry originating scope: ServerScope and generation: u64 alongside batch_epoch; poll accepts LResolved only when c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch and rejects any mismatch before mutating cycle/machine/batches; all four probe.rs LResolved constructions are tagged; idle FetchL carries scope.clone() + generation"
    - "WR-01 scope-keyed stale_l: pool marker is Option<(ServerScope, String)> across all eight type occurrences, is_stale_l/mark_stale_l/row_outcome_with_l_tracking compare tag.scope + l, and clear_stale_l(&sh.stale_l) runs on Disabled, CancelQueued, Enabled FetchL enqueue, and close_window in addition to non-empty LResolved clears"
    - "WR-02 empty-pending SingleRows idle: the SingleRows arm sets ScopeCycle::Idle(RoundTarget::SingleRows) instead of Idle(AllVisible), and the idle start gate starts AllVisible only when visible rows are non-empty while still starting SingleRows when pending_single is non-empty"
  gaps_remaining: []
  regressions: []
advisory: []
behavior_unverified_items:
  - truth: "AVL-11: An unavailable row retains More-button menu, right-click/Shift+F10 menu, drag reorder, Rename, and Remove workspace with normal dialog defaults/Escape/no-side-effect cancel"
    test: "With a row confirmed unavailable, open Shift+F10/right-click menu, perform keyboard Rename (commit + Escape), and drag-reorder rows"
    expected: "Menu lists Rename/Remove workspace; Rename changes local title only; reorder persists only visible order; Escape/Cancel has zero side effects"
    why_human: "No runtime observation exists for keyboard menu, drag reorder, or rename write paths (post8b recorded keyboard_menu_not_observed, rename_not_observed, drag_not_observed; 08-08/08-09 gap rounds ran no harness and recorded pending-remove/stale-L/cross-scope not_observed codes); code presence/wiring cannot prove these interaction behaviors"
human_verification:
  - test: "AVL-11 keyboard context menu, drag reorder, and rename on unavailable rows"
    expected: "Menu lists Rename/Remove workspace; Rename changes local title only; reorder persists only visible order; Escape/Cancel has zero side effects"
    why_human: "Interactions were not driven synthetically (keyboard_menu_not_observed, rename_not_observed, drag_not_observed); runtime behavior is unexercised"
  - test: "Human-attended visual/UIA acceptance (Phase 12 ACC-02..05)"
    expected: "Per 08-UI-SPEC: themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip; remains pending (manual/human-attended)"
    why_human: "No screenshot/UIA capture exists; code-only review cannot certify attendance-class visual/a11y outcomes"
  - test: "Optional real-host scenarios not observed in 08-08/08-09 gap rounds (cross-scope late LResolved discard, scope-keyed stale_l clear, empty-pending SingleRows idle)"
    expected: "A stale LResolved from a previous scope is discarded with zero state effect and the active scope's own LResolved is accepted; a same-string l from another scope does not short-circuit row probes; added-then-removed row produces no AllVisible probe round"
    why_human: "08-09 explicitly recorded cross_scope_stale_lresolved_not_drivable, stale_l_scope_key_not_drivable, empty_single_rows_round_not_drivable; the fixes are verified by code audit only, not by a runtime harness on the final binary"
---

# Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句 Verification Report

**Phase Goal:** REG-10 directory availability and all linked deferred clauses are delivered: read-only server file-list probing under the R-LOC transport, the single `open = expanded && !unavailable` predicate across every consumer, the unavailable-row UI/a11y/menu/drag/rename/remove and quick-new behaviors, reconnect probe-vs-reload separation, and a mandatory early real-host project/worktree full-row SHA + SSE gate before UI shipping.
**Verified:** 2026-12-31T08:26:56Z
**Status:** human_needed
**Re-verification:** Yes — after gap-closure plan 08-09 (uncommitted, HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`, staged diff empty)

## Goal Achievement

### Observable Truths

| #   | Truth   | Status     | Evidence       |
| --- | ------- | ---------- | -------------- |
| 1 | Pure availability state machine (`availability.rs`) with 3-variant effects, 6-variant events, K=4 cap, tag/attempt stale discard, fieldless DTOs, crate-root exports, host bridge methods | ✓ VERIFIED | `availability.rs` 510/520 raw lines: pure `availability_step`, `MAX_CONCURRENT_PROBES=4`, fieldless `ProbeFailKind` (with `StaleLocation`), `ProbeAnswer`, non-Debug/Clone `ProbeBatch`/`ProbeItem`/`ProbeCompletion`; `host.rs` 3 bridge methods present |
| 2 | Adapter R-LOC probe transport: fixed cached round `L` from `/api/debug/location`, percent-encoded `location[directory]=L&path=<row dir>` `/api/fs/list`, 10s timeout, FileNotFoundError-only 404, fixed K=4 native OS threads and wasm lanes, RAII fallback | ✓ VERIFIED | `probe.rs` 464/520 raw lines: `build_fs_list_url` double percent-encode (61-67), `Duration::from_secs(10)` (213,229,242,258), 11-variant `classify` with `FileNotFoundError`-only Missing (70-87), two `0..4` spawn loops, `ProbeReplyGuard`, zero `std::fs` |
| 3 | Mandatory early real-host Gate G (project/worktree/session rows unchanged, archived time unchanged, zero project.updated SSE, non-vacuous probes) and final-binary re-run | ✓ VERIFIED | Unchanged from prior pass: `08-03-SUMMARY.md` Gate G (Wave 2 SHA 7283971d…) and `08-07-SUMMARY.md` final rebind SHA 24a35746…, G1–G9 true. Not re-run in this gap round |
| 4 | AVL-01/AVL-02: probe each visible row once per round, never non-visible/removed rows; newly registered/restored rows probed once after add; stale-`L` invalidation and re-resolution; no idle polling | ✓ VERIFIED | `probe.rs:117,224,253` return fieldless `StaleLocation`; `availability.rs:395-399` invalidates/Idle(AllVisible)/armed_wake_due=None/CancelQueued; same-poll idle path (419-423) emits fresh tagged `FetchL`; `pending_single.retain` visibility filter (356); `protocol` SQL/poll unchanged; WR-02 empty-pending `Idle(SingleRows)` (378) + split idle gate (419) |
| 5 | AVL-03: bounded single-flight, completions applied only when scope/generation/batch epoch/visibility/attempt still match | ✓ VERIFIED | **Gap closed**: `ProbeItem::FetchL { server, scope, generation, batch_epoch }` (availability.rs:109) and `ProbeCompletion::LResolved { scope, generation, batch_epoch, directories }` (114); poll guard `c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch` (366) evaluated before any `sa.cycle`/machine/batch mutation, rejected completion falls through with zero effect; all four probe.rs `LResolved` sites tagged (153,217,246,410); idle `FetchL` carries `scope.clone()`+`generation` (422); row-complete guard exact (394); scope-keyed `stale_l` (96-109) cleared on Disabled/CancelQueued/Enabled-FetchL/close (376,383,409,463) |
| 6 | AVL-04: zero writes to official project/worktree/session/registry, non-booting cached base location, no shared negative cache, native off-UI-thread, fieldless errors | ✓ VERIFIED | Grep for `apply_change`/`set_expanded`/`to_json`/`storage_write_json`/`storage_read_json`/`adopt_directory` in `availability.rs` and `probe.rs` returns zero matches; worker threads/lanes only; `get_json_within_with` in pools |
| 7 | AVL-05: only tagged 404 FileNotFoundError → Unavailable; row keeps position/title; localized `Folder unavailable`/`目录不可用`, warning icon (non-color cue), tooltip, accessible name/description | ✓ VERIFIED | `probe.rs:78`; `view.rs:383-401` (`CIRCLE_EXCLAMATION` 14pt `p.warning` `a11y_hidden` + label, `.help` + `append_control_description` only when unavailable); `view.rs:305-309` sessionStatus header label; `en.json:903-904` `"Folder unavailable"` + description, `zh.json:628-629` `"目录不可用"` + description |
| 8 | AVL-06: transient or non-confirmed probe outcomes preserve prior known availability and settle conservatively as inconclusive without falsely clearing or marking rows | ✓ VERIFIED | `RoundTarget::SingleRows` arm (availability.rs:377-379) no `BeginRound`; shared `ReadyL` flush (424-435) `sync_identity` + `EnqueueRow`; `LFailed` clears only `pending_single`; stale-L re-resolve; empty-pending SingleRows idles as `Idle(SingleRows)`; idle gate splits `AllVisible`/pending (419); `BeginRound` occurrence count 2 |
| 9 | AVL-07: rename/move on disk never auto-follows path/identity and never silently removes the row | ✓ VERIFIED | No auto-follow code in availability/probe/actions; Gate G rename-away/recreate checks unchanged; rename action untouched |
| 10 | AVL-08: single `open = expanded && !unavailable` predicate across all consumers (render, chevron/expanded, focus_order, nav/unread/reveal, stamp/expanded-row/time-row, rendered-session-owner, lazy-load/dirty/reload sets) | ✓ VERIFIED | Grep `doc.expanded(` in feature `src` returns exactly 1 match: `state.rs:368` inside `pub fn row_open` (`self.get(scope).is_some_and(\|doc\| doc.expanded(key)) && !self.is_unavailable(scope, key)`); 10/10 consumers: `state.rs` 367-381,432-433,483,499-500; `lib.rs` 479,482,503,506,533,536; `focus.rs` 261,264; `view.rs` 79-80,118,314,493,496; `sessions.rs` 66,91,300+; `availability.rs` 242/274-275 |
| 11 | AVL-09: availability flips never delete/rewrite persisted `expanded`; `workspace-registry.v1` value/updated_at byte-identical; later available row auto-opens | ✓ VERIFIED | Zero write tokens in availability/probe; Gate G G7 client value/updated_at/expanded byte-identical; post8b `value_hex_unchanged`/`updated_at_unchanged`/`expanded_unchanged`/`recovery_auto_open_without_click` |
| 12 | AVL-10: unavailable header click/Enter/Space no expand/no write/no session load; stays focusable with focus ring and a11y state; not disabled/aria-disabled | ✓ VERIFIED | `view.rs:310-338`: header `.expanded(open)`, `.focusable(true)`, `.press_on_return()`, never `.disabled`/`.aria_disabled`; `.on_press` order `take_drag_press` (330) → `if unavailable { return; }` (333) → `set_expanded_for(..., !open)` (336); `actions.rs:166` `set_expanded_in` first statement `if host.registry().is_unavailable(scope, key) { return false; }` before `apply_change` |
| 13 | AVL-11: unavailable row retains More/right-click/Shift+F10 menu, drag reorder, Rename, Remove with normal dialog defaults/Escape/cancel; reorder persists only visible order; rename local title only | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Code present and wired (`view.rs:339-364` `.on_secondary_press` opens menu, `.on_drag` drag, `.on_key` `on_row_key`; header has no availability branch blocking these; `actions.rs` menu/rename/remove untouched; post8b `menu_retained`, `remove_dialog_buttons_present`, `remove_dialog_escape_closed`, `remove_cancel_zero_write` observed), but `keyboard_menu_not_observed`, `rename_not_observed`, `drag_not_observed` remain; 08-09 did not run the optional harness. See behavior_unverified_items |
| 14 | AVL-12: lazy-load lazily once for open available rows; unavailable rows do not fetch/cache/reload sessions on stamp changes; reconnect reload only open rows; previously unavailable expanded row auto-loads on recovery | ✓ VERIFIED | `sessions.rs` `open_keys`/`open_ordered` M-04 domain (291-314,334-346,383,391,408,412,430,457,465); `expanded_changed` `effective_open` (66); `rendered_sessions_for` gated by `row_open` (state.rs:432-433); post8b k1 body/k0,k3 no body/recovery checks unchanged |
| 15 | AVL-13: DC-16 quick-new disabled on unavailable (and cached server-unavailable) with localized reason help/description, no-op activation, zero Registry mutation; available rows unchanged | ✓ VERIFIED | `availability.rs:274-276` shared `quick_new_disabled`; `view.rs:299-304,405-443` (`.disabled(true).opacity(0.6).append_control_description(reason)` only when disabled, `widgets::not_allowed`, help reason); `actions.rs:631` early return; `registry.rs:299-302` `server_unavailable_for_draft` reads cached `health::get` only; `registry.rs:107` `health::version()` in stamp |
| 16 | AVL-14: availability memory-only per server scope, never serialized, mode-off stops probing with zero Registry reads/writes; `Workspaces/Registry` Story variant 8 fixture with neutral paths and `persists() == false` notice | ✓ VERIFIED | `ScopeState.availability` RefCell only; no `to_json` in availability; mode-off cleanup hooks; Story `("Availability", 8)` at `workspace_registry.rs:27`, `'p'` trigger 183, seed 345; `v11.rs:283,290,385` `seed_fixture`/`advance_availability`/`panel8` wiring present; 08-07 `p06-story-v8: OK` variant 8 deterministic trace + k0..k3 preview tree |
| 17 | Files clean of debt markers/tests/forbidden scope: no TBD/FIXME/XXX, no `#[test]`, no git staging, HEAD unchanged | ✓ VERIFIED | Marker/test/forbidden-token scan over feature `src` + probe.rs returned zero matches; `git diff --cached --name-only` empty; HEAD `cf72f7af77832c575d4f1827f26dc918909bfe75`; untracked under `packages/desktop` exactly `availability.rs` and `probe.rs`; changed tracked under `packages/desktop` exactly the other 12 touched files; line counts all within caps |

**Score:** 16/17 truths verified (1 present behavior-unverified)

### Deferred Items

None — no remaining failed truth belongs to a later milestone phase.

### Advisory (New Scope, Unevidenced)

Re-verification mode ran. `advisory: []` — no Step 7 new-scope blocker was downgraded for lack of deterministic evidence. The previous AVL-03 blocker is closed by 08-09 (`availability.rs`/`probe.rs`, modified in the prior gap round and re-checked this round). The warning/info findings below are reported as warnings/info, not blockers.

| # | Finding | Category | Why Advisory |
|---|---------|----------|--------------|
| — | None | — | — |

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `packages/desktop/features/workspace-registry/src/availability.rs` | pure machine + runtime driver + gap fixes | ✓ VERIFIED | 510/520 raw lines; scope/generation-tagged `FetchL`/`LResolved` (109,114); poll guard 366; idle tagged FetchL 422; WR-02 `Idle(SingleRows)` (378) + split idle gate (419); stale-L invalidation (395-399); filtered `pending_single` (356); `SingleRows` no-`BeginRound` (377-379) |
| `packages/desktop/features/workspace-registry/src/host.rs` | 3 bridge methods | ✓ VERIFIED | 153 lines; `server_unavailable_for_draft` default false (97), `run_probe_work`, `drain_probe_completions` |
| `packages/desktop/features/workspace-registry/src/state.rs` | availability storage + predicates | ✓ VERIFIED | 506 lines; `is_unavailable` 360, `row_open` 367-369 (single `doc.expanded(`), `open_keys` 372-381, `rendered_sessions_for` 432-433; WR-03 note |
| `packages/desktop/features/workspace-registry/src/{lib,sessions,actions,view,focus}.rs` | row_open consumers, guards, unavailable UI | ✓ VERIFIED | lib 546, sessions 491, actions 734, view 605, focus 488; all `doc.expanded(` removed except state.rs row_open |
| `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` | R-LOC transport + pools + scope-keyed stale_l | ✓ VERIFIED | 464/520 lines; `ServerScope` import (15); 4 tagged `LResolved` (153,217,246,410); `JobKind::FetchL` (181); 8 `Option<(ServerScope, String)>` staleness types; 4 `clear_stale_l(&sh.stale_l)` sites (376,383,409,463); 3 `StaleLocation` sites (118,225,254) |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | App overrides, cached health, stamp, slot/close | ✓ VERIFIED | 591 lines; `server_unavailable_for_draft` 299-302; `health::version()` 107; `run_probe_work`/`drain_probe_completions` 304-310 |
| `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json` | exactly 2 new keys | ✓ VERIFIED | en 903-904, zh 628-629 exact locked values |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` + `v11.rs` | variant 8 fixture/trace/preview | ✓ VERIFIED | main 696/720 lines, v11 400/520; `("Availability", 8)` 27, `'p'` trigger 183, seed after install 345; `v11.rs` 283/290/385 |

### Key Link Verification

| From | To  | Via | Status | Details |
| ---- | --- | --- | ------ | ------- |
| `availability.rs` | `host.rs` | `run_probe_work` / `drain_probe_completions` / `server_unavailable_for_draft` | ✓ WIRED | availability poll + quick_new_disabled → host trait; adapter `registry.rs:299-310` overrides |
| `availability.rs` `ProbeItem::FetchL` / `ProbeCompletion::LResolved` | `probe.rs` `JobKind::FetchL` / 4 tagged `LResolved` sites | identity fields `scope` + `generation` + `batch_epoch` | ✓ WIRED | availability 109,114,422 → probe.rs 153,181,212-217,241-246,408-412 → availability poll guard 366 |
| `probe.rs` `row_outcome_with_l_tracking` + stale short-circuit | `availability.rs` `poll` Row arm | `ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation)` | ✓ WIRED | probe.rs 118,225,254 → availability.rs 394-399; row guard exact |
| `availability.rs` stale branch | `probe.rs` `clear_stale_l` | `Invalidate` + `Idle(AllVisible)` + `armed_wake_due=None` + `CancelQueued` → same-poll tagged `FetchL` → non-empty `LResolved` clears `stale_l` | ✓ WIRED | availability 395-399,419-423; probe 216,245,376,383,409,463 |
| `probe.rs` `is_stale_l`/`mark_stale_l`/`row_outcome_with_l_tracking` | `tag.scope` | scope-keyed `Option<(ServerScope, String)>` | ✓ WIRED | probe 96-120,224,230,253,259 |
| `availability.rs` `SingleRows` | shared `ReadyL` flush | `sync_identity` + `AvailabilityEvent::EnqueueRow` per pending pair | ✓ WIRED | availability 377-379,424-435 |
| `availability.rs` `pending_single.retain` | `visible_key_set` | filter at 356 before drained completions, `LResolved` targets and flush | ✓ WIRED | removed keys emit zero `StartProbe` and zero machine rows |
| `view.rs` header press | `actions::set_expanded_in` | guard order + unavailable early return | ✓ WIRED | view 330-338; actions 166 |
| `view.rs` quick-new | `availability::quick_new_disabled` | shared predicate also used by `open_draft_for` | ✓ WIRED | availability 274-276; view 299,438-443; actions 631 |
| `State::row_open` | every consumer | 10 consumer sites | ✓ WIRED | state 367-381/432-433/483/499-500; lib 479/482/503/506/533/536; focus 261/264; view 79-80/118/493/496; sessions 66/91/300+ |
| `sessions::session_reconnected` | `availability::request_reconnect_round` | single `registry_mut`, `AllVisible` | ✓ WIRED | unchanged from prior pass |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| `probe.rs` `classify`/`row_outcome_with_l_tracking` → `ProbeCompletion::Row` | row availability answer | real `/api/fs/list` HTTP response | Yes | ✓ FLOWING |
| `probe.rs` FetchL → `ProbeCompletion::LResolved` | round `L` | real `/api/debug/location` HTTP response | Yes | ✓ FLOWING (now bound to originating scope/generation/epoch; cross-scope acceptance rejected) |
| `availability::poll` | `AvailabilityState.rows` | drained completions | Yes | ✓ FLOWING |
| `sessions::flush_loads` | `open_keys`/`open_ordered` | `State::open_keys` over `doc.visible()` + `row_open` | Yes | ✓ FLOWING |
| `view.rs` unavailable label/icon | `reg.is_unavailable` | `ScopeAvailability.machine.row_forces_closed` | Yes | ✓ FLOWING |

### Behavioral Spot-Checks

Step 7b: SKIPPED (no runnable non-mutating entry point — `packages/desktop` forbids automated tests; behavior evidence is headless Story/Gate G/synthetic observations recorded in SUMMARYs plus static code audit; 08-09 build/check gates recorded exit 0, binary SHA-256 `9b3a0225cdef9bbc64e9649b8d818f3e6cc1b949a942910db930a5872c9d8366`; optional real-host harness not run in 08-08/08-09).

### Probe Execution

Not applicable — no `scripts/*/tests/probe-*.sh` probes declared or discovered for this phase.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ----------- | ----------- | ------ | -------- |
| AVL-01 | 08-01, 08-02, 08-03, 08-07, 08-08, 08-09 | Visible rows probed once via R-LOC, K=4, read-only, zero Registry writes, no non-visible probes | ✓ SATISFIED | Transport + CR-02/CR-01/pending filter + WR-02 idle gate verified; Gate G G8 non-vacuous probing on final binary |
| AVL-02 | 08-02, 08-04, 08-05, 08-07, 08-08, 08-09 | Incremental events no re-probe; no idle timer; reconnect re-probe all; new/restored rows probed once; scope re-entry re-probe | ✓ SATISFIED | Reconnect/scope/no-timer/session-event/add-restore paths verified; `SingleRows` prior preservation and pending filter fixed; empty-pending no full round |
| AVL-03 | 08-01, 08-02, 08-07, 08-08, 08-09 | Bounded single-flight; stale scope/generation/epoch/visibility/attempt discarded | ✓ SATISFIED | `FetchL`/`LResolved` tagged with `scope`+`generation`+`batch_epoch` (availability 109,114; probe 153,181,212,241,408-412); poll guard 366 four-term check before mutation; idle FetchL tagged 422; row guard exact 394 |
| AVL-04 | 08-02, 08-03, 08-07, 08-09 | Zero writes official/registry; non-booting base location; no negative cache; off UI thread; fieldless | ✓ SATISFIED | Zero write tokens in availability/probe; `probe_client` non-booting; pools off UI thread; Gate G G2–G7 |
| AVL-05 | 08-01, 08-05, 08-06, 08-07 | Tagged 404 only → unavailable; position/title kept; localized label/icon/tooltip/a11y | ✓ SATISFIED | `classify` 70-87, `view.rs` 305-309,383-401, locale keys en 903-904 / zh 628-629; variant 8 k0/k3 tree |
| AVL-06 | 08-01, 08-02, 08-07, 08-08, 08-09 | Transient/non-confirmed preserve prior, conservative inconclusive, no false unavailable, no toast/modal, no hot retry | ✓ SATISFIED | CR-01 SingleRows prior preservation (377-379,424-435); stale-L re-resolves; WR-02 empty-pending idle (378,419); no repeating timer; post8b Scenario D |
| AVL-07 | 08-05, 08-07 | Rename/move never auto-follows identity or removes row | ✓ SATISFIED | No auto-follow code; Gate G rename-away/recreate checks |
| AVL-08 | 08-04, 08-05, 08-07 | Single `open = expanded && !unavailable` across all consumers | ✓ SATISFIED | Single `doc.expanded(` at state.rs:368; 10/10 consumers switched; WR-03 warning noted |
| AVL-09 | 08-04, 08-05, 08-06, 08-07 | Availability flips never persist expanded; auto-reopen | ✓ SATISFIED | Zero writes in availability/probe; Gate G G7; post8b unchanged checks |
| AVL-10 | 08-05, 08-07 | Unavailable header activation no-op, no write, focusable, a11y state, not disabled | ✓ SATISFIED | view 310-338 guard order, no disabled; actions 166 guard; post8b tap/Enter/Space no expand/no write |
| AVL-11 | 08-05, 08-07 | Unavailable retains menu/drag/rename/remove + dialog cancel | ⚠️ NEEDS HUMAN | Code present/wired; More menu + Remove dialog observed in post8b; keyboard menu/drag/rename runtime unobserved |
| AVL-12 | 08-04, 08-07, 08-08 | Open-only lazy load; unavailable no fetch on stamp; reconnect reload open only; recovery auto-load | ✓ SATISFIED | sessions open_keys M-04 pairing; rendered_sessions_for; post8b k1 body / k0,k3 no body / recovery |
| AVL-13 | 08-05, 08-06, 08-07 | Quick-new disabled with localized reason (folder precedence, cached server health), no-op activation | ✓ SATISFIED | availability 274-276; view 299-304/438-443; actions 631; adapter 299-302 cached health; stamp 107 health version |
| AVL-14 | 08-02, 08-04, 08-06, 08-07 | Memory-only per-scope; never serialized; mode-off zero probes/reads/writes; Story variant 8 fixture | ✓ SATISFIED | RefCell-only state; no to_json; Story variant 8 wiring at workspace_registry.rs:27,183,345 + v11 283/290/385; p06-story-v8 OK |

All 14 requirement IDs from PLAN frontmatter (08-01..08-09) are accounted for; no ORPHANED requirements (REQUIREMENTS.md Phase 8 traceability lists exactly AVL-01..AVL-14).

### Decision Coverage

No trackable decisions in CONTEXT.md (gate skipped, non-blocking).

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| `availability.rs` + `probe.rs` | 109,114,366,422 / 153,181,212,241,408 | 08-08-REVIEW CR-01 `LResolved` untagged cross-scope acceptance | ✓ resolved | Tagged `scope`+`generation`+`batch_epoch`, validated at poll; all four probe.rs sites tagged |
| `probe.rs` | 96-109,192,202,376,383,409,463 | WR-01 pool `stale_l` keyed only by `l` string, survives cancel/disable | ✓ resolved | Now `Option<(ServerScope, String)>`, scope-aware, cleared on Disabled/CancelQueued/Enabled-FetchL/close |
| `availability.rs` | 377-379,419 | WR-02 empty-pending `SingleRows` escalated to `AllVisible` round | ✓ resolved | Now `Idle(RoundTarget::SingleRows)`; idle gate split |
| `state.rs` | 372-381 | WR-03 (08-08 review): `open_keys` uses `HostPlatform::current()` instead of host platform | ⚠️ Warning | Latent mismatch if host platform diverges; currently equivalent (`registry.rs:283-285` returns `App::host_platform`); explicitly deferred by 08-09 |
| `availability.rs` | 261-271 | IN-02 (08-08 review): `request_added_row` queues raw picker spelling not stored `entry.directory` | ℹ️ Info | Probe `path=` spelling may differ from stored row directory |
| `probe.rs` | 153,221,250,419 | IN-03 (08-08 review): inconsistent `ProbeFailKind` for empty-`l`/fallback | ℹ️ Info | Diagnostic only |
| `availability.rs` | 312-315,355,419 | IN-01 (08-08 review): duplicate `Fixture` guard / redundant `ready` check | ℹ️ Info | Style/dead code only |
| `availability.rs` | 396-399,451-454 | IN-04 (08-08 review): stale-L branch can leave old `PROBE_WAKE_KEY` armed when visible list empty | ℹ️ Info | Wake hygiene; no correctness impact on rows |

No `TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/`PLACEHOLDER` markers found in feature `src` or `probe.rs`. No `#[test]`, `#[cfg(test)]`, `use crate::*`, or `allow(dead_code)` in feature `src` or `probe.rs`.

### Human Verification Required

1. **AVL-11 keyboard context menu, drag reorder, and rename on unavailable rows**
   - **Test:** With a row confirmed unavailable, open `Shift+F10`/right-click menu, perform keyboard Rename (commit + Escape), and drag-reorder rows.
   - **Expected:** Menu lists Rename/Remove workspace; Rename changes local title only; reorder persists only visible order; Escape/Cancel has zero side effects.
   - **Why human:** These interactions were not driven synthetically (`keyboard_menu_not_observed`, `rename_not_observed`, `drag_not_observed`); runtime behavior is unexercised.

2. **Human-attended visual/UIA acceptance (Phase 12 ACC-02..05, unchanged)**
   - **Test:** Themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip.
   - **Expected:** Per 08-UI-SPEC; remains `pending (manual/human-attended)`.
   - **Why human:** No screenshot/UIA capture exists; code-only review cannot certify attendance-class visual/a11y outcomes. 08-08/08-09 also recorded `stale_l_scenario_not_observed`, `add_after_lfailed_not_drivable`, `pending_removed_not_drivable`, `cross_scope_stale_lresolved_not_drivable`, `stale_l_scope_key_not_drivable`, `empty_single_rows_round_not_drivable` — none of the gap-closure runtime scenarios were observed on a real host.

3. **Optional real-host scenarios not observed in 08-08/08-09 gap rounds**
   - **Test:** Exercise cross-scope late `LResolved` discard (scope A FetchL in flight while switching to scope B), scope-keyed `stale_l` clearing on cancel/disable/enabled FetchL, and empty-pending `SingleRows` idle (add then remove before FetchL resolves) on the final binary.
   - **Expected:** A stale `LResolved` from another scope is rejected with zero state effect and B's own `LResolved` is accepted; same-string `l` from another scope does not short-circuit row probes; added-then-removed row produces no `AllVisible` probe round.
   - **Why human:** 08-09 explicitly recorded these as `not_drivable`; the fixes are verified by code audit only, not by a runtime harness on the rebuilt binary.

### Gaps Summary

上一轮唯一的 failed truth（AVL-03 跨 scope 迟到 `LResolved` 被误采纳）在 08-09 已修复并在代码中核实：`ProbeItem::FetchL`（`availability.rs:109`）与 `ProbeCompletion::LResolved`（`availability.rs:114`）携带来源 `scope: ServerScope` + `generation: u64` + `batch_epoch: u64`；`poll` 仅在 `c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch`（`availability.rs:366`）时接受该完成，任何不匹配项在修改 `sa.cycle`/machine/batches 之前被跳过；`probe.rs` 的四处 `LResolved` 构造（153、217、246、410）全部带标签；idle `FetchL`（422）携带 `scope.clone()` 与 `generation`。同时核实的同轮修复：WR-01 池级 `stale_l` 改为 `Option<(ServerScope, String)>`（8 处类型）并在 `Disabled`/`CancelQueued`/`Enabled` FetchL/`close_window` 清除（376、383、409、463），native/wasm 以 `tag.scope` 比对；WR-02 空 `pending_single` 的 `SingleRows` 改为 `Idle(RoundTarget::SingleRows)`（378），idle 启动条件按 `AllVisible && !visible.is_empty()` 或 `!pending_single.is_empty()` 分流（419）。回归不变量（CR-02 `StaleLocation` 失效与同帧新 `FetchL`、CR-01 `SingleRows` 不调用 `BeginRound`、`pending_single.retain` 可见性过滤、行完成标签校验、`BeginRound` 出现 2 次、零写令牌、无债务标记、行数 510/464、无暂存、HEAD 不变）均保持。

移除该失败后，无失败 truth、无缺失/存根 artifact、无断链关键链接、无阻断性反模式，因此不触发 `gaps_found`。但 AVL-11 的键盘菜单/拖拽/重命名运行时行为仍为 `PRESENT_BEHAVIOR_UNVERIFIED`，并且存在需人工到场的视觉/UIA 验收项与 08-09 未运行的实时宿主场景，故状态为 `human_needed`（16/17 verified，1 项行为未验证）。WR-03 与 IN-01..IN-04 作为警告/信息保留，不阻断。未运行任何 git 变更命令，08-09 源码改动保留为未提交工作树，HEAD 为 `cf72f7af77832c575d4f1827f26dc918909bfe75`，暂存区为空。

### Structured Gaps

None — no `gaps:` entries; 状态为 `human_needed`，结构化缺口列表为空。

---

_Verified: 2026-12-31T08:26:56Z_
_Verifier: the agent (gsd-verifier)_
