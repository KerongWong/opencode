# Phase 4: Session Projection, Status & Relative Time - Pattern Map

**Mapped:** 2026-12-27
**Files analyzed:** 13 target files (2 new feature modules + 11 modified/optional)
**Analogs found:** 11 / 13 (2 new modules have partial/role-match analogs; no feature-local event analog)

Scope: retain/audit/fix Phase 4 gaps only (04-CONTEXT). No source edits made in this mapping.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog(s) | Match Quality |
|---|---|---|---|---|
| `packages/desktop/features/workspace-registry/src/sessions.rs` (NEW) | service / projection + cache + event state | event-driven, CRUD-projection, batch | `project.rs` (projection) + `state.rs:52-64,276-346` (per-scope cache) + `lib.rs:330-384` (poll drains) | role-match (no feature event module exists) |
| `packages/desktop/features/workspace-registry/src/status.rs` (NEW) | utility / transform | transform | `host.rs:38-59` (`RegistryStatus::priority`) + `view.rs:608-640` (status mark/label) | role-match |
| `features/workspace-registry/src/host.rs` | DTO / port interface | request-response | existing `host.rs:36-73,105-111`; adapter `apps/desktop/src/workspace/registry.rs:321-345,414-424` | exact (self-pattern) |
| `features/workspace-registry/src/state.rs` | state / store | event-driven, CRUD-cache | `state.rs:52-64` (`SessionRowCache`), `state.rs:135-274` (explicit `DragState` state machine) | exact |
| `features/workspace-registry/src/lib.rs` | orchestrator / poll | event-driven, batch | `lib.rs:330-384` (`poll`), `lib.rs:344-370` (scope-change invalidation), `lib.rs:396-469` (nav/unread helpers) | exact |
| `features/workspace-registry/src/actions.rs` | actions / expansion | request-response | `actions.rs:164-171` (`set_expanded_in`), `actions.rs:180-226` (`apply_change`), `actions.rs:251-255` (`is_current`), `actions.rs:257-304` (`sync_spelling`) | exact |
| `features/workspace-registry/src/view.rs` | view / component | request-response, render | existing `view.rs:49-174` (sidebar), `view.rs:503-640` (session_rows/status), `view.rs:642-702` (focus order) | exact (budget-tight: 780/800) |
| `features/workspace-registry/src/project.rs` | utility / projection | transform | existing `project.rs:1-37` | exact (extend for feature-owned root/archived/server filter) |
| `features/workspace-registry/src/time.rs` | utility / formatter | transform | existing `time.rs:1-42` | exact (logic already correct; Story boundary observation only) |
| `apps/desktop/src/workspace/registry.rs` | adapter / host impl | request-response, projection | existing `registry.rs:69-107` (stamp), `registry.rs:321-345` (rows), `registry.rs:414-424` (status), `registry.rs:426-474` (Feature::register) | exact (thin adapter) |
| `apps/desktop/src/session/events/react.rs` + `incoming.rs` | adapter event hook | event-driven | `react.rs:337,345,362-377` (feature-hook calls), `react.rs:504-530` (shutdown filter), `incoming.rs:214` (reconnect hook) | role-match (notification-only hook) |
| `apps/desktop/src/stories/shell/workspace_registry.rs` | story / fixture evidence | transform / display | existing `stories/shell/workspace_registry.rs:37-164` (triggers), `:369-388,451-458` (time/status output) | exact |
| `crates/opencode-i18n/locales/rune/{en,zh}.json` | config / copy | — | existing keys `en.json:902-919`, `zh.json:627-644` | exact (ideally unchanged; add en+zh only if forced) |

## Pattern Assignments

### `features/workspace-registry/src/sessions.rs` (NEW — projection/cache/lazy/event state)

**Analogs:** `project.rs`, `state.rs` cache + `DragState`, `lib.rs` poll drains.

- **Pure projection + deterministic sort/cap** (`project.rs:10-36`):
```rust
pub const SESSION_LIMIT: usize = 50;
pub fn group_for_directories(rows: &[RegistrySession], directories: &HashSet<String>, platform: HostPlatform)
    -> HashMap<String, Vec<RegistrySession>> {
    for row in rows {
        let key = directory_key(&row.directory, platform);
        if key.is_empty() || !directories.contains(&key) { continue; }
        grouped.entry(key).or_default().push(row.clone());
    }
    for sessions in grouped.values_mut() {
        sessions.sort_by(|l, r| r.activity.cmp(&l.activity).then_with(|| l.id.cmp(&r.id)));
        sessions.truncate(SESSION_LIMIT);
    }
    grouped
}
```
Extend here (or in `sessions.rs`) to own `parent_id == null && !archived && server == active_server` filtering per UI-03 (move out of adapter; add read-only fields to `RegistrySession`).

- **Per-scope cache pattern** (`state.rs:52-64,327-346`):
```rust
pub(crate) struct SessionRowCache { pub(crate) stamp: u64, pub(crate) rows: Rc<[RegistrySession]> }
// cached_sessions compares host.session_stamp then Rc::from(host.session_rows(server))
```
Replace single whole-server cache with directory-indexed per-row `(scope, dir_key) -> RowCache` (≤50 `Rc` rows + attempt/load state + dirty/coalesced flags). Bound/clear on scope/server change (`lib.rs:344-370`).

- **Explicit state machine pattern** (`state.rs:135-274`, `DragState`/`DragEvent`/`DragEffect`/`drag_step`): model lazy load as enum (e.g. `Unloaded -> Requested -> Loaded`, plus tombstone/attempt), one transition fn returning effects rather than bool soup. No per-row timers.

- **Drain pattern in poll** (`lib.rs:236-264` `drain_picked`, `:171-234` `drain_scroll`, `:330-384` `poll`): coalesce event dirty set/tombstones in `State`, flush once per poll; guard with `is_current`-style scope+generation (`actions.rs:251-255`) and tombstones check after await/refresh.

- **Event DTO contract** (new, based on official `crate::session::events`): `SessionEvent::{Created{id,parent_id,directory}, Archived{id}, Unarchived{id}, Deleted{id}, Renamed{id}, Activity{id}, Reconnected}`. Map `ty`/`data` at adapter; all matching/coalescing/single-flight/deleted-first in feature. Official shutdown predicate (`session/events/mod.rs:177-183`):
```rust
fn is_shutdown_interrupt(ty: &str, data: &Value) -> bool {
    ty == "session.execution.interrupted" && data["reason"] == "shutdown"
}
```

### `features/workspace-registry/src/status.rs` (NEW — candidate priority resolver)

**Analog:** `host.rs:38-59` priority + `view.rs:608-640`.

```rust
pub enum RegistryStatus { Failed, Approval, Input, Working, Unread, Idle }
impl RegistryStatus {
    pub fn priority(self) -> u8 { /* Failed 6 .. Idle 1, failed > approval > input > working > unread > idle */ }
}
```
Add candidate set/projection and `resolve(candidates) -> RegistryStatus` picking max `priority()`; `view.rs` renders exactly one `status_mark` from the resolved status. Existing mark mapping to reuse (`view.rs:619-640`): `Failed` `ic::CIRCLE_X`/`p.danger`, `Approval` `ic::CIRCLE_EXCLAMATION`/`p.warning`, `Input` `ic::HELP`/`p.warning`, `Working` `activity_ring_*`, `Unread` `ic::CHECK_SMALL`/`p.success`, `Idle` none. Do not re-derive status in feature from raw App fields (P2/D7).

### `features/workspace-registry/src/host.rs` (DTO / port)

**Analog:** existing `host.rs:36-73,105-111`; adapter `registry.rs:321-345,414-424`.

Extend:
- `RegistrySession` with read-only fields for feature-owned filtering (`server`, `parent_id`/`root`, `archived`), and replace/augment `status: RegistryStatus` with read-only status candidate bitset/struct populated by adapter.
- Add notification-only hook entry (e.g. `pub fn session_event(...)` in feature `lib.rs`, not a trait method requiring App storage) and reconnect handling.
- Keep trait methods synchronous/read-only snapshot (`session_rows`, `session_stamp`); keep `RegistryStatus` public exports in `lib.rs:22-30`.

### `features/workspace-registry/src/state.rs` (state / cache)

**Analog:** `ScopeState` (`state.rs:57-90`), `SessionRowCache` (`:52-55`), `State::cached_sessions` (`:327-346`).

Store per-scope directory cache, lazy load state, dirty/in-flight flags, tombstones, pending event batch in `ScopeState`/`State` (inside existing `WORKSPACE_REGISTRY` `StateSlots` — no new App fields). Keep `clear_*` paths for mode-off/scope switch (see `lib.rs:281-314`).

### `features/workspace-registry/src/lib.rs` (poll / helpers)

**Analog:** `poll` (`lib.rs:330-384`), scope-change block (`:344-370`), `hydrate_scope` (`:57-169`), `nav_order`/`unread_uids`/`reveal_uid` (`:396-511`).

- Flush coalesced event dirty set + tombstones in `poll`; clear on scope/server switch; trigger reconnect full reload.
- Route `nav_order`, `unread_uids`, `reveal_uid`, focus order through the shared directory-indexed cache instead of repeated `group_for_directories` scans (G1).
- Expose pure helper(s) for Story evidence (boundary/priority) without adding tests.

### `features/workspace-registry/src/actions.rs` (expand → lazy load)

**Analog:** `set_expanded_in` (`actions.rs:164-171`), `apply_change` (`:180-226`), `is_current` (`:251-255`), `sync_spelling` (`:257-304`), `add_folder` stale-scope guard (`:308-346`).

- On expand (`set_expanded_in`/`set_expanded_for`) schedule one lazy load if `Unloaded`; collapsed rows never call `session_rows`.
- Deduplicate `sync_spelling`'s `host.session_rows` call with the session cache (currently bypasses lazy gate, `actions.rs:271-279`).
- Keep scope+generation guard pattern (`is_current`) for any deferred completion.

### `features/workspace-registry/src/view.rs` (render polish)

**Analog:** existing `session_rows` (`view.rs:503-640`), `sidebar` (`:49-174`), `focus_order`/`on_row_key` (`:642-702`).

Reuse row markup (`h 28/pl 30/pr 8/gap 6/radius 6`, 16×16 slot `a11y_hidden`, title `single_line_title` + `Direction::Auto` + `truncate_fade`, time `UI_SMALL.features("\"tnum\"")` + `shrink()`). Apply fixes:
- `.dir(rune::Direction::Auto)` on time text (`view.rs:596-602`) and expose formatted age via accessible description without new i18n key.
- Working static ring: `if s.reduced_motion() || opencode_ui::style::settled_software() { activity_ring_static(p, 14.0) } else { activity_ring_sized(p, 14.0) }` (`view.rs:629-633`; `opencode-ui/src/style.rs:282-284,674-691`).
- Focus-loss restoration when a session row disappears (port Phase 3 `return_focus` pattern from `actions.rs:518-522,599-603`).
- **Budget:** `view.rs` is 780/800 — move logic to new modules, do not exceed 800.

### `features/workspace-registry/src/project.rs`

Extend `group_for_directories` (or add directory-index builder in `sessions.rs`) to take feature-owned filtering/sort/cap; preserve tie-break `activity desc, id asc` and `SESSION_LIMIT = 50`.

### `features/workspace-registry/src/time.rs`

Correct already: floors seconds, 4 buckets, future clamp `saturating_sub(...).max(0)`, i18n keys (`time.rs:11-38`). No week/month/year extension. Only add boundary observation helpers if Story needs them.

### `apps/desktop/src/workspace/registry.rs` (thin adapter)

**Analog:** existing adapter file + official sources.

- **Status candidate projection:** extend `registry_status` (`registry.rs:414-424`) to project official read-only candidates from `shell/navigation/source.rs:364-416` derivation inputs (permission vs form, family busy, outcome failed, unread/viewed, muted, active-tab marks) — do NOT copy derivation into feature; reuse official helpers (`App::marks`/`marks_snapshot` `session/meta/status.rs:70-81,245-255`, `status_from_marks_as` `shell/tabs/actions.rs:325-338`). Note `source.rs` branch order is not strict STAT priority and active-tab `Attention` collapses question/approval; expose candidates so feature resolves G3.
- **Projection fields:** populate new root/archived/server fields; consider closed-project visibility decision (G4): official `collect_server` skips closed-project sessions (`source.rs:442-450,480-496`) — choose raw active-server snapshot or record limitation explicitly.
- **Open flow:** keep `open_session` (`registry.rs:251-259`: `with_server` + `clear_home_search(false)` + `s.open`) — matches official `SessionMenuHost::open_session`; update stale "Phase 4 follow-up" comment.
- **Event hooks / reconnect:** add notification-only entry points invoked from `session/events/react.rs` and `incoming.rs`; call into feature (store in existing `WORKSPACE_REGISTRY` slot). No new `App` fields.
- **Stamp narrowing:** `stamp`/`session_stamp` (`registry.rs:69-107,109-177`) currently hashes very broad tracked state; ensure collapsed rows don't force session recompute (G1).

### `apps/desktop/src/session/events/react.rs` + `incoming.rs` (notification-only hooks)

**Analog:** existing feature hooks in `react.rs:331-377` and reconnect in `incoming.rs:214`:
```rust
changed |= crate::subagents::marks::event(self, ty, data, sid, &done.deleted); // react.rs:337
if let Some(m) = crate::files::split::ready_module(self) { (m.watch_on_event)(self, ty, data, sid); } // :345
...
t if is_execution_ended(t) && !is_shutdown_interrupt(ty, data) => { /* react.rs:457 */ }
```
Add a registry hook next to these; only notify/map raw `ty`/`data` → event DTO; never alter official event application/state machine. For reconnect, add hook near `crate::session_viewed::connected(s);` (`incoming.rs:214`) / `crate::session_state::reconnected(s, tx);` (`:219`). Use existing `is_shutdown_interrupt` filter (`session/events/mod.rs:177-183`).

### `apps/desktop/src/stories/shell/workspace_registry.rs` (model/Story evidence)

**Analog:** existing `VARIANTS`/`KEYS`/`view` (`:17-24,37-164,344-459`). Expand to observe: six status marks + priority resolution (from candidate sets), working→unread→idle(read-clear), muted suppression, exact time boundaries `0/59/60/3599/3600/86399/86400s`, future clamp, neutral paths/titles, "Model/Story evidence only". Not a test, no assertions.

### `crates/opencode-i18n/locales/rune/{en,zh}.json`

Existing keys cover all Phase 4 copy (`en.json:902-919`, `zh.json:627-644`: status.*, time.*, sessionStatus, noSessions, `rune.session.untitled`). Prefer zero new keys; if unavoidable add en+zh in same change and pass `tables-check`. Never hardcode Chinese.

## Shared Patterns

### Feature/host boundary (P2/D7)
**Source:** `host.rs:1-6`, `apps/desktop/src/workspace/registry.rs:1-6`.
Feature owns directory equality, root/archived/server filtering, sort/cap, lazy state, event matching, STAT priority, mapping/formatting. Adapter only projects official read-only DTOs/events and forwards official actions (`open_session`, `pick_folder`).

### Scope + generation + stale guard
**Source:** `actions.rs:251-255` (`is_current`), `lib.rs:344-370` (scope change), `lib.rs:251-262` (pending pick generation check).
Apply to: lazy load completions, event refreshes, tombstones, server switch, reconnect.

### Semantic tokens / icons / typography
**Source:** `view.rs:26-28,577-602,619-640`; `opencode-ui/src/style.rs:674-691`; `icons` in `view.rs:622-638`.
No hex; `Pal`/`kit(p)` only; Phase 4 rows/marks/time must not use `accent`/`bg_accent`; `UI_SMALL` 11/440/16 + `tnum`; `Direction::Auto`; status slot `a11y_hidden`; localized row label.

### Shared minute clock
**Source:** `shell/tick_cadence/adapter.rs:43-54` (`now_minute_ms`), `view.rs:72` (read once per build), `row.rs:274` (official).
No per-row timers, no second-level loop; collapsed/hidden views no extra work.

### State slots
**Source:** `registry.rs:25,434` (`WORKSPACE_REGISTRY: Slot<RegistryState>`), `lib.rs:22-30`.
All new feature state lives in feature `State` held in `StateSlots`; no new `App` fields (`struct App <= 94`).

### Explicit state machines
**Source:** `state.rs:135-274` (`DragState`/`drag_step`), `state.rs:11-36` (`Phase`).
New lazy-load/event state must be enums/transition functions, not flags/bools.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| `features/workspace-registry/src/sessions.rs` (event processing part) | service / event handler | event-driven | No feature-crate event handler exists; only official `session/events` hooks (`react.rs`/`incoming.rs`). Use RESEARCH patterns + those hook sites as adapter analog. |
| `features/workspace-registry/src/status.rs` | utility | transform | No candidate-resolution module exists; `priority()` is in `host.rs` and only used by Story. Compose from `host.rs` + `view.rs` mapping. |

## Gaps G1–G7 (audit targets for planner)

| ID | Gap | Primary files | Analog/excerpt |
|---|---|---|---|
| G1 | Eager whole-server load (`sidebar` calls `cached_sessions`/`group_for_directories` before expansion); single broad-stamp `SessionRowCache`; repeated rescans across view/nav/focus; `sync_spelling` bypasses lazy; minute tick rebuilds region | `state.rs:327-346`, `view.rs:66-72`, `project.rs`, `lib.rs:396-511`, `actions.rs:257-304`, `registry.rs:69-177` | `state.rs:52-64`, `lib.rs:330-384` |
| G2 | No incremental session events / `sessionID→rowKey` / deleted-first tombstones / coalesced single-flight activity / shutdown exclusion / reconnect reload / stale-response guard | `host.rs`, `lib.rs:330-384`, `state.rs`, `registry.rs`, `react.rs:331-377`, `incoming.rs:214` | `react.rs:337,345,457,522`, `session/events/mod.rs:177-183` |
| G3 | Strict STAT priority unused (`priority()` only Story); adapter maps one official `Status` whose order differs; active-tab Attention collapses question/approval; root/archived/server filtering still in adapter | `host.rs:38-59`, `view.rs:539,619-640`, `registry.rs:321-345,414-424` | `host.rs:38-59`, `source.rs:364-416`, `tabs/actions.rs:325-338`, `status.rs:245-255` |
| G4 | Closed-project sessions omitted by `cached_or_collect_input`; no session-row focus-loss restoration; open flow already matches official (stale comment) | `source.rs:442-450,480-496`, `registry.rs:251-259`, `view.rs:642-702` | `actions.rs:518-522,599-603` (focus restore), `registry.rs:251-259` (open) |
| G5 | Time text lacks `Direction::Auto`/accessible description; working ring ignores `settled_software()`; Story lacks six-state priority / transitions / muted / 59-60-3599-3600-86399-86400 boundaries / future clamp | `view.rs:596-602,629-633`, `time.rs`, `stories/shell/workspace_registry.rs:369-388,451-458` | `opencode-ui/src/style.rs:282-284,674-691`, `time.rs:11-38` |
| G6 | `view.rs` 780/800 hard cap; adapter 475, `actions.rs` 717, `lib.rs` 511; must extract modules, keep adapter projection-only | all feature files | `packages/desktop/AGENTS.md` file-size rule; `04-RESEARCH.md` G6 |
| G7 | No automated tests; live/real-host/visual matrix evidence pending (`03-REAL-HOST-GATE.md`); Story/build not real-host proof | verification only | `04-RESEARCH.md` G7; Phase 3 gate |

## Constraints (must hold)

- **No tests:** no `#[test]`, `#[cfg(test)]`, test files, mocks, probes scripts under `packages/desktop`.
- **File size:** hard `<= 800` lines per file (`view.rs` already 780); split into new modules (`sessions.rs`, `status.rs`) before adding.
- **StateSlots / no new App fields:** use existing `WORKSPACE_REGISTRY` slot + feature `State`; `struct App <= 94` effective fields.
- **Thin adapter:** `workspace/registry.rs` projects read-only official state/DTOs + forwards actions; no Registry business rules.
- **No new dependencies / core / protocol / server / TUI changes**; Rune rev pinned.
- **Feature crate:** `#![forbid(unsafe_code)]`, zero cross-feature deps, explicit note/stamp state machines, `#![no]` implicit bool state.
- **Semantic tokens only:** `Pal`/`kit(p)`, no hex; Phase 4 rows/marks/time no `accent`/`bg_accent`.
- **i18n en+zh:** reuse existing `rune.registry.*` keys; no hardcoded Chinese; add en+zh together only if needed (`tables-check`).
- **Relative time:** shared `now_minute_ms` read once per build, 4 buckets floor, future clamp, no per-row timers/second loop.
- **Events:** notification-only official hooks, no official session state-machine changes, ignore `reason=="shutdown"`.
- **Neutral Story paths/titles/IDs;** label "Model/Story evidence only"; do not upgrade Story/build to real-host evidence.

## Metadata

**Analog search scope:** `packages/desktop/features/workspace-registry/src`, `packages/desktop/apps/desktop/src/{workspace,shell/navigation,session/events,session/meta,stories/shell}`, `packages/desktop/crates/{opencode-i18n,opencode-ui}`
**Files read:** 04-CONTEXT.md, 04-UI-SPEC.md, 04-RESEARCH.md; feature `{view,project,time,host,lib,actions,state}.rs`; adapter `workspace/registry.rs`; `shell/navigation/{source,model,view_model,row,row/items,row/design}.rs`; `session/meta/status.rs`; `session/events/{react,incoming,mod}.rs`; `shell/tabs/actions.rs`; `shell/tick_cadence/adapter.rs`; stories `workspace_registry.rs`; i18n `en.json`/`zh.json` registry keys; `opencode-ui/src/style.rs`
**All analog paths verified git-tracked** via `git ls-files`
**Pattern extraction date:** 2026-12-27

## PATTERN MAPPING COMPLETE
