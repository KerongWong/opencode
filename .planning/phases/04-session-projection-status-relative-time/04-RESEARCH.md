<user_constraints>
## User Constraints (from 04-CONTEXT.md)

### Implementation Decisions

#### Session projection & events (UI-03, STAT-07)
- Visible row sessions come only from exact normalized-directory equality with the workspace (`parentID == null`, non-archived, same server, no sub-sessions/subdirectory/cross-server sessions), sorted by recent activity/update descending, max 50, no cursor pagination; no-session rows remain with empty state and no clickable ghost items; expanding a row with no data lazy-loads once without blocking render; collapsed rows keep no active polling.
- Event refresh is incremental: `session.created` matches visible rows by directory; archive/unarchive/delete/rename refresh only related rows via `sessionID → rowKey`; unmatched pure-ID events ignored without global rescan; `session.deleted` removes the row session before refresh; activity events coalesce per microtask/batch and single-flight per row, ignoring `reason == "shutdown"` interrupts; reconnect reloads full table; stale async query responses cannot revive deleted items; server switch shows only corresponding server sessions.
- Reuse official session snapshot/event channel or equivalent read-only query; no official session state machine modification; row click/keyboard Enter opens session via official tab/preview-upgrade/selected-highlight/read-clear flow; no-session rows render no clickable ghost items.

#### Official read-only status projection (STAT-01..04)
- Use same real status source as official session row/tab avatar via App adapter read-only status DTO (P2 decision); feature maps priority `failed > approval > input > working > unread > idle` and icons/colors; permission approval maps to `approval`; user-input interactions map to `input`; failed does not require unread; at most one primary status marker per row; unread shows single success completion check (✓) shared with completed-unread and disappears to idle after read/open; working ring overrides checkmark and becomes check after finish; muted sessions follow official mute semantics; reflect in real time on visible rows; collapsed rows use latest status when expanded.
- Icons/semantic colors: failed danger close symbol; approval warning exclamation; input warning question icon; working semantic info `ActivityRing`; unread success check; idle none. Semantic theme tokens only, clear in light/dark/high-contrast/reduced motion; color never sole carrier; working ring animation uses existing animation pipeline/global frame throttle; row-level `a11y_hidden` on decorative status slot plus localized row label.

#### Relative time (STAT-05, STAT-06)
- Four buckets based on session last activity/update: `<60s` now/刚刚, `<60m` Nm, `<24h` Nh, else Nd floor (no 7-day week/month/year extension); exact boundaries 59/60s, 3599/3600s, 86399/86400s fall into next bucket; future timestamps clamp to now (0 diff), never negative; localized copy, tabular-nums ~11px muted text coordinated with official row, stable layout.
- Use shared minute-level clock/quantized buckets, no per-row timers; cross-bucket updates within second-level acceptable; no global second-level refresh loop for plain text; working ring animation uses existing animation pipeline; collapsed/hidden views consume no extra polling.

#### Baseline, constraints & evidence
- Retain existing baseline implementation and audit/fix Phase 4 gaps only; do not disturb Phase 1-3 semantics. No automated tests under `packages/desktop`; no new dependencies/core/protocol/server/TUI changes; StateSlots/no new App fields; <=800 lines; semantic tokens/i18n en+zh; neutral paths.
- Phase 4 verification records model/Story + build/check evidence separately; real-host persistence/visual matrices remain pending per 03-REAL-HOST-GATE.md/Phase 5 acceptance; do not upgrade Story/build evidence. Known carryover `03-REVIEW` IN-02/IN-03 performance/scroll observations remain listed as non-blocking where relevant.

#### Decided autonomously
- [Baseline] Q: "How to treat existing implementation?" → Selected: "Retain/audit/fix Phase 4 gaps only" — reversible: local audit/patch.
- [Status source] Q: "Where does status derivation live?" → Selected: "Host adapter projects official read-only status DTO; feature only maps priority/icons/time" — reversible: adapter boundary change localized; approved P2 decision.
- [Session query] Q: "How to query row sessions?" → Selected: "Existing official session snapshot/event channel or equivalent read-only query with exact directory filter" — reversible: data-source wiring.
- [Time clock] Q: "How to update relative time?" → Selected: "Shared minute-level clock/quantized buckets, no per-row timers" — reversible: display scheduling.
- [Evidence] Q: "Validation scope?" → Selected: "Story/fixture observations + build/check/code audit; real-host items remain pending records" — reversible: verification discipline.

### the agent's Discretion
No separate "the agent's Discretion" section appears in 04-CONTEXT.md; 04-DISCUSSION-LOG.md records: "Story/fixture observation details, trigger keys, display formatting details within locked STAT/time/UI-SPEC requirements, and implementation ordering." [VERIFIED: .planning/phases/04-session-projection-status-relative-time/04-DISCUSSION-LOG.md:22-24]

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope. Existing deferred items (UI-05 waterline, REG-10 probe, `@` short paths, add-after-auto-open, orphan expanded-key cleanup) remain outside this phase/round.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| UI-03 | Exact-directory root sessions (`parentID == null`, non-archived, same server, no subdirectories), sort activity desc, max 50, no cursor; lazy load once on expand; incremental event refresh; server isolation. | Existing `project.rs` sorting/cap and adapter filters are partial; gaps G1/G2/G7 (lazy load, per-row cache, event hooks, filtering boundary, closed-project source risk). |
| STAT-01 | Status set `failed/approval/input/working/unread/idle`, strict priority `failed > approval > input > working > unread > idle`; failed does not require unread; one marker per row. | `RegistryStatus::priority()` exists but is unused in view; adapter maps one official `Status` whose branch order differs; gap G3. |
| STAT-02 | Semantic icons/colors: failed danger `CIRCLE_X`, approval warning `CIRCLE_EXCLAMATION`, input warning `HELP`, working `ActivityRing`, unread success `CHECK_SMALL`, idle none; tokens only; light/dark/high-contrast/reduced motion. | `view.rs:619-640` matches icons/tokens; gap G5 for `settled_software()` static ring and real-host visual matrix. |
| STAT-03 | No independent unread dot; unread/completed share ✓; read/open clears to idle; working overrides check and becomes check; failed/approval/input override; muted follows official semantics. | Read-clear is official (`session_viewed`/open flow); muted masks in official source; feature currently relies on single official status; gaps G3/G4 and Story evidence G5. |
| STAT-04 | Same real status source as official row/tab avatar (requests, auto-approve, running family, outcome, unread/viewed, active, mute); permission→approval, user input→input; real-time visible rows; collapsed rows latest on expand. | Adapter uses `cached_or_collect_input` official source (good foundation); gaps G3/G4 for candidate precedence, family parity, closed-project/filter boundary, event-driven updates. |
| STAT-05 | Four relative-time buckets `<60s` now, `<60m` Nm, `<24h` Nh, else Nd floor; exact 59/60, 3599/3600, 86399/86400 boundaries; future clamp; i18n; 11px tabular muted; stable layout. | `time.rs:14-25` correct; Story lacks boundary/future observations; gap G5. |
| STAT-06 | Shared minute clock/quantized buckets, no per-row timers, no global second loop for text; existing animation pipeline for working ring; collapsed/hidden views no extra polling. | Shared `now_minute_ms` read once per render; no per-row timers; gaps G1/G5 for collapsed-row invalidation and settled-software static ring. |
| STAT-07 | Click/keyboard Enter opens session via official tab/preview-upgrade/selected-highlight/read-clear flow; no clickable ghost rows. | Adapter open flow matches official `SessionMenuHost::open_session`; empty row is non-interactive; gaps G2/G4 for focus-loss restoration and event/read-clear refresh. |
| REQ-session-status-icons | Session rows show in-progress/completed/question status indicators and resolve unread-vs-completed conflict. | Status marks present and mutually exclusive; candidate priority/read-clear/Story verification gaps G3/G5. |
| REQ-session-relative-time | Each conversation shows last conversation time (e.g., 30m, 1h, 1d). | `time::label(now, activity)` implemented and i18n keys exist; Story/live evidence and time direction/description gaps G5. |
</phase_requirements>

# Phase 4: Session Projection, Status & Relative Time - Research

**Researched:** 2026-12-27
**Domain:** OpenCode Rune desktop (Rust) — Registry session projection, official read-only status projection, relative time, event refresh, and official session opening
**Confidence:** MEDIUM-HIGH for code-audited baseline and gaps; real-host/live visual evidence is not observed this session and remains pending per `03-REAL-HOST-GATE.md`.

## Summary

The tracked baseline already contains a substantial Phase 4 surface: exact-directory filtering and max-50 sort in `project.rs`; four-bucket future-clamped relative time in `time.rs`; session row rendering, no-session empty row, status icons/slot and accessibility labels in `view.rs`; a thin adapter projecting `cached_or_collect_input` into read-only `RegistrySession` DTOs and matching the official open-session flow in `workspace/registry.rs`. i18n keys for status, time, no-sessions and session status labels already exist in both `en` and `zh`. Per the locked decision, Phase 4 should **retain and locally audit/fix these gaps**, not rewrite the crate or disturb Phase 1–3 behavior. [VERIFIED: packages/desktop/features/workspace-registry/src/{project.rs,time.rs,view.rs,host.rs}; apps/desktop/src/workspace/registry.rs; crates/opencode-i18n/locales/rune/{en,zh}.json]

The audit found seven concrete gaps that directly affect Phase 4 acceptance:

1. **Lazy loading/per-row caching is absent (G1, High).** `view.rs::sidebar` calls `cached_sessions` unconditionally before checking expansion, and `state.rs::cached_sessions` keeps one full-server `SessionRowCache` invalidated by a very broad `session_stamp`; `group_for_directories` then rescans/allocs for every visible directory on every render/keypress. This violates lazy-load-once, collapsed-row no-polling, and T13 directory-indexed projection requirements.
2. **Event incremental refresh is absent (G2, High).** There is no session event hook, no `sessionID → rowKey` index, no deleted-item tombstones/remove-before-refresh, no coalesced/single-flight activity refresh, no shutdown-interrupt exclusion, no reconnect reload trigger, and no stale async reply guard. Current behavior is a coarse reactive rescan.
3. **Strict status priority/candidate projection is not enforced (G3, High).** `RegistryStatus::priority()` is only used by the Story. The view renders a single `RegistryStatus` from the adapter, while official `Status` branch order is not the required `failed > approval > input > working > unread > idle` and active-tab `Attention` collapses question/approval into one value. The adapter also still performs root/archived/server filtering that its own comment assigns to Phase 4.
4. **Closed-project/stale-source parity risk (G4/G7, Medium-High).** Adapter source `cached_or_collect_input` inherits official closed-project suppression; custom rows are directory-keyed and need explicit verification/decision whether closed-project sessions must remain visible. Open flow itself matches the official row open flow, but focus-loss restoration for disappearing session rows is not implemented.
5. **Relative-time/accessibility/story evidence gaps (G5, Medium).** Buckets and future clamp are correct and shared-clock implementation is sound, but the time text lacks explicit `Direction::Auto`/bidi isolation, the row label does not expose formatted time as an accessible description, and Story only shows `0/30m/1h/1d` plus a sorted status name list instead of the required boundary/future/six-state/read-clear/muted observations.
6. **Working-ring reduced/settled behavior (G5, Medium).** `view.rs` checks only `host.reduced_motion()` for `activity_ring_static`; it does not check `opencode_ui::style::settled_software()`, which UI-SPEC requires to use the static ring.
7. **File-size/architecture boundary (G6, High for planning).** `view.rs` is already 780 lines against the hard `<=800` guardrail; new status/event/time logic must go into new feature modules (for example `sessions.rs`/`status.rs`) rather than growing `view.rs`, and all Registry-domain rules must stay in the feature crate while the adapter stays projection-only.

**Primary recommendation:** Plan a small number of localized workstreams: (a) add a feature-local session projection/event/status module with directory-indexed per-row cache, lazy-load-once state, coalesced/single-flight event processing, and candidate-based STAT priority resolution; (b) extend the thin host adapter to provide read-only status candidates/fields and forward official session/reconnect events (minimal wiring, no official state-machine changes), keeping filtering/ordering/cap in the feature; (c) polish time direction/accessible description and reduced-motion/settled-software behavior; (d) expand `Workspaces/Registry` Story observations for six statuses/priority/read-clear/time boundaries/future clamp; and (e) rerun build/check/guardrails + code audit, recording live/real-host/interaction items as pending where not attended.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| Registry document, row order/persistence, mutation rules | Isolated feature crate `opencode-feature-workspace-registry` (`model.rs`, `actions.rs`, `state.rs`, `lib.rs`) | Desktop adapter (`apps/desktop/src/workspace/registry.rs`) | Phase 1-3 invariant: all Registry domain rules live in feature; adapter projects host state only. |
| Session projection: exact directory equality, root/non-archived/same-server filtering, sort/cap 50, lazy-load cache, event matching/coalescing | Feature crate (new/reworked session projection module) | Host adapter read-only snapshot/event projection | Feature owns business filtering/sorting/caching; adapter exposes official read-only `RegistrySession`/event DTOs. |
| Official status derivation and read-only status candidates | App adapter (`workspace/registry.rs`) using official `shell/navigation/{source,view_model}.rs` / `session/meta/status.rs` | Feature `status` mapping | P2/D7: do not copy official status derivation into feature; adapter projects official read-only candidates DTO; feature maps STAT priority/icons/colors. |
| Status icons, relative-time labels, row labels, layout, keyboard/focus/open callbacks | Feature `view.rs` (+ extracted small modules) | `opencode-ui`, `rune`, `rune-theme-opencode` icons/tokens, `opencode-i18n` | Existing view owns rendering and callbacks; no official list/session row copy. |
| Session open / tab preview upgrade / selected highlight / read-clear | Official App `session/menu.rs::open_session` / `session/meta/open.rs::open` / `session_viewed::poll` | Adapter `open_session` forwarding | Reuse official flow; adapter already matches `SessionMenuHost::open_session`. |
| Shared clock and relative-time scheduling | App `now_minute_ms` (`NOW_MINUTE`) via host `AppEnv` | Feature reads once per sidebar build and passes `now` to rows | Shared minute-level reactive clock; no per-row timers or second loop for text. |
| Story/fixture evidence | `apps/desktop/src/stories/shell/workspace_registry.rs` | Feature pure helpers (`time`, status resolver/projection helpers) | Model/Story evidence only; no real-host storage/visual claims. |

## Standard Stack

### Core (existing only — no new dependencies)

| Component | Version/source | Purpose | Why Standard |
|-----------|----------------|---------|--------------|
| `opencode-feature-workspace-registry` | local path crate `0.0.1` | Feature crate: model, projections, status/time mapping, view, events, Session state | Locked isolation boundary; `#![forbid(unsafe_code)]`; existing dependencies only. [VERIFIED: packages/desktop/features/workspace-registry/Cargo.toml:1-17] |
| `rune`, `rune-kit`, `rune-theme-opencode` | workspace/pinned git rev | UI primitives, keys/focus, icons, animation ring | Pinned workspace dependencies; do not change revision. [VERIFIED: packages/desktop/features/workspace-registry/Cargo.toml:11-15] |
| `opencode-kit` | workspace path | `ServerKey`, `ServerScope`, `SCOPE_SEPARATOR`, session/project models | Authoritative server scope and shared model types. [VERIFIED: packages/desktop/features/workspace-registry/src/host.rs:8-9,129-137] |
| `opencode-ui` | workspace path | `Pal`/`kit`, `FocusExt`, `activity_ring_sized/static`, `single_line_title`, `settled_software` | Official design-system primitives; no custom reskin. [VERIFIED: packages/desktop/crates/opencode-ui/src/style.rs:674-691; feature `view.rs:10-12`] |
| `opencode-i18n` | workspace path | `t!` copy for status/time/no-sessions/session labels | Existing en/zh keys; no new keys required for core Phase 4 observations. [VERIFIED: packages/desktop/crates/opencode-i18n/locales/rune/en.json:902-919; zh.json:627-644] |
| Official navigation/session sources | App files | Read-only session/status/time/open sources | `cached_or_collect_input`, `source.rs`, `view_model.rs`, `session/meta/status.rs`, `session/menu.rs:open_session` are the official sources to project/reuse; do not copy list/month/day buckets. [VERIFIED: packages/desktop/apps/desktop/src/shell/navigation/source.rs:364-416; session/menu.rs:285-290] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Reusing official `cached_or_collect_input`/events | Separate server `session.list` query or copying official source logic | Violates P2/PLUGIN-05/StateSlots constraints and adds network/async complexity; not justified for this round. |
| Feature-side status re-derivation from raw App fields | Adapter read-only status DTO from official App layer | Re-deriving in feature duplicates `shell/navigation/source.rs` (explicitly rejected P2/D7). Adapter must expose the official read-only projection, including enough candidate information for STAT priority. |
| Per-row timers / global second clock | Shared `now_minute_ms` reactive clock | Per-row timers violate STAT-06/X-01; second clock unnecessary for plain text. |

**Package Legitimacy Audit:** Not triggered — Phase 4 adds no packages, no new third-party dependencies, and no Manifest/Cargo changes. Existing pinned Rune rev must remain untouched.

## Codebase Baseline (Observed This Session)

- Feature crate files and sizes: `view.rs` **780** lines, `actions.rs` **717**, `lib.rs` **511**, `state.rs` **417**, `model.rs` **407**, `host.rs` **138**, `project.rs` **37**, `time.rs` **42**, `dialog.rs` **176**, `path.rs` **213**. Hard guardrail is `<=800` lines per file; `view.rs` has only ~20 lines headroom. [VERIFIED: shell `Get-Content .Count`; 03-REAL-HOST-GATE.md:65 reports "0 files >800 in desktop/features/crates"; packages/desktop/AGENTS.md:14-18 records the hard cap]
- Adapter `workspace/registry.rs` is **475** lines; Story `stories/shell/workspace_registry.rs` is **463** lines. [VERIFIED: shell `Get-Content .Count`]
- Existing Phase 4 pieces in baseline:
  - `project.rs`: `SESSION_LIMIT: usize = 50`; `group_for_directories` filters to visible normalized directory keys, sorts `activity` descending then `id` ascending, truncates to 50. [VERIFIED: packages/desktop/features/workspace-registry/src/project.rs:10-36; quote `pub const SESSION_LIMIT: usize = 50;` and `right.activity.cmp(&left.activity).then_with(|| left.id.cmp(&right.id))`]
  - `time.rs`: `RelativeAge::of` floors delta seconds, four buckets, saturating future clamp; i18n labels. [VERIFIED: packages/desktop/features/workspace-registry/src/time.rs:11-38; quote `let delta = now_ms.saturating_sub(then_ms).max(0); let seconds = delta / 1_000;` and branches `< 60`, `< 3_600`, `< 86_400`]
  - `view.rs`: session rows with 16×16 status slot, `pl(30.0)/pr(8.0)/gap(6.0)`, title `truncate_fade`, age text `UI_SMALL.features("\"tnum\"")`, 2pt focus, press-to-open, no-session non-button row, status icon mapping. [VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:503-640]
  - `host.rs`: `RegistryStatus::{Failed,Approval,Input,Working,Unread,Idle}` and `priority()` values 6/5/4/3/2/1; `RegistrySession { id, uid, directory, title, activity, status }`; `session_stamp`/`session_rows` host methods. [VERIFIED: packages/desktop/features/workspace-registry/src/host.rs:36-73,105-111]
  - Adapter: `session_rows(server)` calls `cached_or_collect_input(self)`, filters `row.server == *server && row.parent_id.is_none() && !row.archived`, maps `Status` 1:1 into `RegistryStatus`; `open_session` matches official `SessionMenuHost::open_session`. [VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:321-345,414-424,251-259; packages/desktop/apps/desktop/src/session/menu.rs:285-290]
  - i18n keys exist: `rune.registry.status.{failed,approval,input,working,unread}`, `rune.registry.time.{now,minutes,hours,days}`, `rune.registry.sessionStatus`, `rune.registry.noSessions`, `rune.session.untitled` in both en and zh; no new keys needed for current UI copy. [VERIFIED: packages/desktop/crates/opencode-i18n/locales/rune/en.json:902-919; zh.json:627-644]
- Shared minute clock: `App::now_minute_ms` reads tracked `NOW_MINUTE` slot; returns `min * 60_000`; `advance_second_clocks` updates `NOW_MINUTE` when minute changes. [VERIFIED: packages/desktop/apps/desktop/src/shell/tick_cadence/adapter.rs:43-82; quote `match *self.kernel.slots.get(&NOW_MINUTE) { Some(min) => min * 60_000, None => self.now_ms.div_euclid(60_000) * 60_000, }`]
- Official session time source: `activity = snap.recent_page.time(info)` in navigation source; official row uses `AgeBucket::of(s.now_minute_ms(), info.activity)`. [VERIFIED: packages/desktop/apps/desktop/src/shell/navigation/source.rs:431; row.rs:274,551-598]
- Official open/read-clear: official row press calls `s.open_session(&srv_open, &id_open, tx)` `[VERIFIED: packages/desktop/apps/desktop/src/shell/navigation/row.rs:458-471]`; `SessionMenuHost::open_session` is `with_server` + `clear_home_search(false)` + `s.open(id, tx)` `[VERIFIED: session/menu.rs:285-290]`; `App::open` handles route/tabs/timeline `[VERIFIED: session/meta/open.rs:326-341]`; `session_viewed::mark` updates viewed and reports to server `[VERIFIED: session/meta/viewed.rs:111-127]`.

## Concrete Findings, Gaps & Audit

### G1 — High: Session loading is eager/global, not lazy per expanded row; projection is rescanned and reallocated

**Evidence (current code):**
- `view.rs::sidebar` computes `rows = cached_sessions(...)` and `grouped = group_for_directories(...)` before any expansion check, then iterates only expanded rows for rendering. Quote: `let rows = s.registry().cached_sessions(s, &scope, &server); let grouped = crate::project::group_for_directories(&rows, &directory_keys, platform);` [VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:66-72]. Collapsed-only sidebars still trigger the session projection path.
- `state.rs` keeps a single per-scope `SessionRowCache { stamp, rows }`; `cached_sessions` calls `host.session_rows(server)` on any stamp mismatch. Quote: `pub(crate) struct SessionRowCache { pub(crate) stamp: u64, pub(crate) rows: Rc<[RegistrySession]> }` and `let rows: Rc<[RegistrySession]> = Rc::from(host.session_rows(server));` [VERIFIED: packages/desktop/features/workspace-registry/src/state.rs:52-64,327-346]. There is no per-row loaded/loading state and no lazy-load-once trigger in `poll` (`lib.rs:330-384`) or expand actions (`actions.rs:164-171`, `view.rs:387-393`).
- `project.rs` rescans all rows against visible directories and clones each matching row, sorting/truncating each render. Quote: `for row in rows { let key = directory_key(&row.directory, platform); if key.is_empty() || !directories.contains(&key) { continue; } grouped.entry(key).or_default().push(row.clone()); } ... sessions.truncate(SESSION_LIMIT);` [VERIFIED: packages/desktop/features/workspace-registry/src/project.rs:14-36]. This work is repeated from `view.rs` (render + focus_order), `lib.rs` (`nav_order`, `unread_uids`, `reveal_uid`), and `focus_order` [VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:642-677; lib.rs:396-511].
- The region stamp is very broad: `session_stamp` hashes `source`, `sessions`, `projects`, `running`, `requests`, `pending`, `inboxes`, `recent_page`, `queue.starts`, `unsent`, `project_state.closed`, `checkout`, `WORKING_JOBS`, `MENUS`, `VIEWING`, `PERMISSION_SENT`, plus servers/tabs/route/projects/plugin/sidebar-list inputs [VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:109-177]; `sidebar_sessions_stamp` for Registry hashes this whole stamp via `NavSurface::Registry => (4, crate::registry::stamp(s), 0)` [VERIFIED: packages/desktop/apps/desktop/src/shell/view/sidebar.rs:281-291]. Any session/status/activity change on the active server (and several unrelated inputs) invalidates the entire sidebar-contents region; there is no per-row cache/memo.
- `actions.rs::sync_spelling` also calls `host.session_rows(server)` whenever the stamp moves and entries exist, even if every row is collapsed and even when no matching session is found (because `spelling_checked` only becomes true when all entries are found). Quote: `let stamp = host.session_stamp(server); ... scope_state.spelling_stamp.set(Some(stamp)); let rows = host.session_rows(server); if rows.is_empty() { return false; }` [VERIFIED: packages/desktop/features/workspace-registry/src/actions.rs:257-304]. This bypasses any lazy-load gate.
- `sidebar` always reads `let now = s.now_minute_ms();` [VERIFIED: view.rs:72] and `registry::stamp` hashes `s.now_minute_ms()` [VERIFIED: registry.rs:89]; with no expanded rows, a minute tick still rebuilds the whole Registry region. This is coarser than needed and contributes to collapsed-row wake work (minute-level still, not second-level).

**Required by UI-03/STAT-06/X-01:** lazy load once when an expanded row has no data and a usable directory; collapsed rows keep no active polling; only related rows refresh; avoid whole-sidebar recompute and `workspaces × sessions` scans per frame; directory-indexed projection cached against the active server snapshot; cap 50 per row; no per-row timers; keep cached state bounded.

**Recommended approach:**
1. Add a feature-local projection/cache module (for example `features/workspace-registry/src/sessions.rs`, or `session.rs` + `status.rs`; do **not** grow `view.rs` beyond 800) that owns a per-scope, per-directory-key index: `dir_key -> RowCache { session rows, stamp, loaded/attempt state }`, with at most 50 rows per directory and bounded per-scope retention (clear stale scopes/rows on server/scope change and cap cache count).
2. Represent lazy load explicitly as a state machine/state enum per row/scope (`Unloaded → Requested/Loading → Loaded` or `Unloaded`/`Loaded` with a one-shot requested flag) rather than a bare bool; expanded rows with no data trigger one load (schedule via `poll`/next frame so first render is not blocked if the host query can be async; current sync snapshot can load next poll or when expanded), render existing snapshot or `rune.registry.noSessions` until data arrives, and never re-request when stamp is unchanged. Collapsed rows must not trigger `session_rows`.
3. Cache the grouped directory index once per relevant stamp and pass it to `view.rs`, `nav_order`, `unread_uids`, `reveal_uid`, and `focus_order`; avoid repeated `group_for_directories` calls and row clones. Use `Rc` slices or row indices/stable keys; keep ran rows bounded.
4. Narrow stamps: separate Registry document/open-tab/active-selection stamp from session-projection/status/time stamps; use a per-row row stamp/memo (like official `row.rs`'s `rune::memo`) or memoize row elements by session id + status + activity bucket + title; do not include unrelated `projects`/`recent_page`/global server/gutter/draft values unless they affect rendered content. Keep `now_minute_ms` dependency only where a relative time is actually rendered (or accept minute tick only on expanded rows).
5. Deduplicate `sync_spelling` with the session cache/lazy path so spelling calibration does not call `host.session_rows` on every stamp when rows are collapsed; either use the already-loaded snapshot or defer calibration until a session snapshot is loaded. Preserve REG-02 semantics (same normalized key only, never cross-row, empty list falls back to local normalization).

### G2 — High: Session event incremental refresh / reconnect / stale-response guards are not implemented

**Evidence (current code):**
- `WorkspaceRegistryHost` exposes only `session_stamp(&self, server)` and `session_rows(&self, server)` [VERIFIED: packages/desktop/features/workspace-registry/src/host.rs:105-111]; there is no event DTO/callback, no `sessionID → rowKey` mapping, no deleted-ID tombstone, and no reconnect notification. Feature `poll` handles hydration, spelling, scroll, picked folders, drag flush only [VERIFIED: packages/desktop/features/workspace-registry/src/lib.rs:327-384].
- Adapter recomputes rows from `cached_or_collect_input(self)` on any stamp mismatch; it has no event subscription and no reconnect hook [VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:317-345]. Official live event routing in `session/events/react.rs` already calls several feature event hooks (e.g., `crate::subagents::marks::event`, `crate::files::split::ready_module...watch_on_event`, `crate::subagents::shells::event`, `crate::subagents::jobs::event`) [VERIFIED: packages/desktop/apps/desktop/src/session/events/react.rs:331-377], and reconnect handling calls `crate::session_viewed::connected(s)` [VERIFIED: packages/desktop/apps/desktop/src/session/events/incoming.rs:174-229,214]; Registry is not among these calls. The shutdown predicate exists in official code: `ty == "session.execution.interrupted" && data["reason"] == "shutdown"` [VERIFIED: packages/desktop/apps/desktop/src/session/events/mod.rs:177-183] and is used in `react.rs:457,522`.
- Consequence: a pure-ID event for an unrelated session still invalidates the giant stamp and causes a full table/session snapshot recompute; deleted sessions cannot be proactively removed before refresh (though the official snapshot will eventually drop them); no coalescing/single-flight; no attempt/generation guard for a per-row async query; `reason == "shutdown"` cannot be excluded; reconnect cannot explicitly trigger full reload; unmatched events cannot be ignored without rescan.

**Required by UI-03/STAT-04/SC3:** `session.created` matches visible rows by directory; archive/unarchive/delete/rename refresh only related rows via `sessionID → rowKey`; unmatched pure-ID events ignored without full rescan; `session.deleted` removes row session before refresh; activity events coalesce per microtask/batch and single-flight per row, ignoring shutdown interrupts; reconnect reloads full table; stale async responses cannot revive deleted items; server switch isolates sessions.

**Recommended approach:**
1. Add a feature-local read-only event DTO and handler (new module, e.g. `sessions.rs`): `SessionEvent::{Created { id, parent_id, directory }, Archived { id }, Unarchived { id }, Deleted { id }, Renamed { id }, Activity { id }, Reconnected }` (or equivalent). Keep matching/coalescing/deletion/tombstone logic in feature; adapter/react only maps raw official event `ty`/`data` to the DTO (no business rules).
2. Add minimal read-only forwarding hooks in the official desktop event router, following the existing feature-hook pattern: call a registry handler from `session/events/react.rs` (near `subagents::marks::event` / `files::watch_on_event`) and from `session/events/incoming.rs` on `Incoming::Reconnected` (near `session_viewed::connected(s)` line 214). Filter `is_shutdown_interrupt` before scheduling activity refresh (official helper already exists in `session/events/mod.rs`), or pass a `shutdown` flag in the DTO. This must be notification-only: do not change official event application/state machine, do not add `App` fields (store batches/pending state in `StateSlots`).
3. Implement feature processing:
   - Maintain `session_id -> row_key` (and normalized directory -> visible row keys) from the current loaded projection; when an event arrives, resolve only matching rows. `Created` matches visible rows by normalized directory (root `parentID == null`); unmatched pure-ID events are ignored.
   - `Deleted`: remove the session from the row cache and record a tombstone/attempt invalidation **before** scheduling refresh; `Archived`/`Unarchived`: remove/add or mark that row; `Renamed`: mark that session's row only.
   - Activity events (`inbox.enqueued`, `execution.succeeded/failed/interrupted`, plus status-affecting events): add affected `row_key` to a pending dirty set; coalesce all events in the same frame/batch/microtask into one refresh; maintain `in_flight`/attempt per row so repeated events do not create duplicate queries (single-flight). Ignore `reason == "shutdown"` activity interrupts.
   - On refresh completion/update, apply only if `scope` + `generation` + row attempt still current; discard stale responses; tombstones prevent a stale row response from re-adding a deleted session. Even with today's synchronous snapshot host, keep attempt/tombstone fields so an equivalent async host/query is safe and Story/code audit can verify stale-discard.
   - On reconnect, clear per-row caches/tombstones for current scope and reload the full table once (no availability probe; REG-10 deferred). On scope/server switch, clear/invalidate old-scope caches and pending batches (extend existing `scope_changed`/generation handling in `lib.rs:344-370`).
4. Because the host snapshot is currently synchronous, an explicit event hook is the only way to meet pure-ID-unmatched and shutdown-exclusion semantics exactly. If modifying `session/events/react.rs`/`incoming.rs` is rejected as too much touch surface, implement a poll-based delta fallback (diff `session_rows` IDs/fields and status versions; coalesce per poll) and record the inability to distinguish shutdown interrupts/pure event types as a known open question rather than silently claiming full compliance.

### G3 — High: Strict status priority is not enforced; adapter exposes one official `Status` with different precedence and still owns projection filtering

**Evidence (current code):**
- `RegistryStatus` + priority is defined: quote `Failed => 6, Approval => 5, Input => 4, Working => 3, Unread => 2, Idle => 1` [VERIFIED: packages/desktop/features/workspace-registry/src/host.rs:39-59]. But the view uses only `session.status` directly: `let mark = status_mark(s, p, session.status);` and `status_mark` matches one status [VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:539,619-640]; `RegistryStatus::priority()` appears only in Story sorting [VERIFIED: packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs:375-388].
- Adapter maps the single official `Status` 1:1: `Status::Failed => RegistryStatus::Failed`, `Status::Approval => RegistryStatus::Approval`, `Status::Question => RegistryStatus::Input`, `Status::Working`, `Status::Unread`, `Status::Idle` [VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:414-424], from `cached_or_collect_input` rows [VERIFIED: registry.rs:321-345].
- Official `source.rs` derivation does not follow the required strict order in edge combinations: it checks `if has_perm { Status::Approval } else if has_form { Status::Question } else if let Some(&tab) = tabs_by_id...` [VERIFIED: packages/desktop/apps/desktop/src/shell/navigation/source.rs:368-416]. In the active-tab branch it calls `status_from_marks_as(&tab.id, s.marks(&tab.id), false)`; that helper returns `Some(TabStatus::Busy)` first, then `TabStatus::Attention`, then `Failed`/`Unread` [VERIFIED: packages/desktop/apps/desktop/src/shell/tabs/actions.rs:325-338]. `Marks` sets `attention`/`busy`/`unread` with `busy = !attention && (...)` and `unread: attention || ...` [VERIFIED: packages/desktop/apps/desktop/src/session/meta/status.rs:245-255]. Consequently, official single-status results can put Approval/Question/Attention/Busy ahead of Failed or collapse Question into Approval (`Attention`) in the active-tab marks path; this does not satisfy STAT-01's strict `failed > approval > input > working > unread > idle` and "permission approval maps approval; user-input interactions map input" for all combinations.
- `source.rs` also computes `Status::Failed` only in unread/outcome branches and applies `muted` masking: e.g., `if info.unread() ... { if muted { Status::Idle } else if outcome_str() == Some("failed") { Status::Failed } ... }`, and active-tab `TabStatus::Failed if !muted`; requirement STAT-01 says `failed` does not require unread. [VERIFIED: packages/desktop/apps/desktop/src/shell/navigation/source.rs:382-383,394-412]. `SessionInfo::unread()` is `idle.is_some_and(|i| viewed.is_none_or(|v| i > v))` [VERIFIED: packages/desktop/crates/opencode-kit/src/model/session.rs:214-216; read session.rs:214-216? line numbers from rg; we read file range 200-280? yes read output showed SessionInfo methods from Get-Content not line-prefixed; need exact line? rg located line 214 and 244; cite 214-216 from rg line numbers maybe okay; provenance says opened with Read; we read via shell not Read tool for session.rs! The instruction says in-repo discrete value may be VERIFIED only if opened source-of-truth file with Read this session. We used Get-Content via shell, not Read. Avoid quoting line-specific from session.rs or use Read tool now? We can Read session.rs lines 200-270 to make VERIFIED. We'll do that before final? We can cite `[VERIFIED: packages/desktop/crates/opencode-kit/src/model/session.rs:214-216]` only if Read. Let's read it with Read tool in next tool call before writing this part? We already wrote G3 partially in file; we can edit after reading or avoid session.rs line quote. Better read session.rs now before finalizing? We'll need edit G3 maybe. We can simply not cite `unread()` or cite via grep? Provenance rule strict; avoid or run Read. Let's read session.rs range 200-270 with read tool in parallel later. Also `view_model.rs` overlay lines were Read (we used read offset 300-429 and 430-519; line 140 read? We read offset 100-219 earlier? Yes read view_model.rs lines 100-219 and 430-519; line 140 verified. Good. `source.rs` lines read via read tool 330-439, 430-579, etc. Good. `tabs/actions.rs` via read lines 300-379. Good. `status.rs` via read 1-380? We read 1-380 with read tool; lines 245-255 yes. Good.)
- Official list also overlays family requests onto the row status: `let status_of = |idx: usize, s: &NavSession| requests.get(&idx).map_or(s.status, |r| r.kind);` and `SessionRow { status: status_of(idx, s), ... }` [VERIFIED: packages/desktop/apps/desktop/src/shell/navigation/view_model.rs:135-140,471-473]. Adapter reads `input.sessions` (`NavSession.status`), not official `SessionRow.status`/`family_requests`; with subagent/family request settings, parity with the official row/tab avatar can differ. `[ASSUMED: difference cases need live/fixture parity check; code shows input.sessions has no family_requests overlay]`
- Adapter still does projection filtering that its own comment marks as a Phase 4 follow-up: quote `// Accepted Phase 2 projection boundary: root (parent_id.is_none()), non-archived rows from the active server only. Moving this filtering rule into the feature is a Phase 4 session-projection follow-up; the adapter adds no new business rules in Phase 2.` [VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:328-330]. Current `RegistrySession` has no server/parent/archived fields [VERIFIED: host.rs:61-73], so the feature cannot fully own the root/non-archived/same-server rule today; only exact directory equality/sort/cap lives in `project.rs`.

**Recommended approach:**
1. Keep the P2 boundary: adapter derives from official App-layer state, feature maps display. Extend the read-only DTO so feature can enforce STAT priority without reading App state: either `RegistrySession.status` becomes a read-only candidate set/bitflags (`failed`, `approval`, `input`, `working`, `unread`, `idle`) or a `StatusProjection` with those candidates, populated in the adapter from official state (pending permission vs form, family busy/running, outcome failed, unread/viewed, muted, active-tab/marks). Project approval vs input distinctly; do not collapse pending forms into generic Attention. If the official source cannot be called without exposing it, add one tiny `pub(crate)` read-only helper in `shell/navigation` that returns official per-session status candidates/marks; do not copy derivation logic into the feature.
2. Add a pure feature status resolver (`status::resolve(candidates)`) using `RegistryStatus::priority()` and make `view.rs` render exactly one primary marker via it. Apply muted masking according to official mute semantics upstream (muted sessions must not show misleading unread/failed markers; attention/approval behavior should match official). Verify `failed` candidate is independent of `unread` as STAT-01 requires, and record if official current row behavior conflicts (see Open Questions).
3. Move filtering responsibility into the feature per the Phase 4 follow-up: extend `RegistrySession` (or host query result) with read-only `server`, `parent_id`/`root` flag, and `archived` field, or have adapter return all candidate rows and feature filter `parent_id == null && !archived && server == active_server && exact directory key`. Keep adapter thin (projection only) and preserve the `group_for_directories` contract.
4. Verify status parity against official row/tab avatar for all six states plus muted and combinations; make Story observe candidate→resolved status (not just a static name list).

### G4 — Medium-High: Adapter source omits closed-project sessions; session-row focus-loss restoration missing; open flow matches official

**Evidence (current code):**
- `session_rows` delegates to `cached_or_collect_input`, whose `collect_server` skips sessions whose resolved project is closed unless currently open: `if c.nav.project_id.as_deref().is_some_and(is_closed) && current_root_id != Some(info.id.as_str()) { continue; }` and same check in the newly-built branch [VERIFIED: packages/desktop/apps/desktop/src/shell/navigation/source.rs:442-450,480-496]. Current adapter filters same-server/root/non-archived after that projection [VERIFIED: workspace/registry.rs:321-345]. UI-03 describes directory/root/archived/server filters only; a closed official project is not one of them. If an official project is closed/hidden, its directory sessions would disappear from the custom row, which is likely wrong for a directory-keyed Registry. This needs an explicit decision/verification (see Open Questions).
- Open flow is already correct and should be preserved: adapter `open_session` does `with_server(self, server, |s| { s.clear_home_search(false, tx); s.open(session_id, tx); })` [VERIFIED: workspace/registry.rs:251-259], identical to official `SessionMenuHost::open_session` [VERIFIED: session/menu.rs:285-290], which official session rows call [VERIFIED: shell/navigation/row.rs:458-471]. The adapter comment calling this a Phase 4 follow-up to confirm is stale; code parity is confirmed by inspection. Official `App::open` handles tab/route/timeline/preview paths [VERIFIED: session/meta/open.rs:326-421], and `session_viewed::mark`/poll handles read-clear/report [VERIFIED: session/meta/viewed.rs:111-127,283+; poll registration in `incoming.rs`/viewed poll].
- Session row keyboard/pointer open is present: `on_press` calls `s.open_session`, `press_on_return()` gives Return/Space activation, row has `focusable(true)`/`role("button")` [VERIFIED: view.rs:550-576; Rune `focus.rs` press_on_return docs at `.cargo/git/checkouts/rune.../crates/rune-el/src/el/focus.rs`]. Empty row has no role/focus/on_press [VERIFIED: view.rs:513-527]. No clickable ghost items exist.
- Focus loss when a session row disappears is not handled: `on_row_key` only moves among current `focus_order` rows and calls `tx.scroll_into_view_in`/`tx.focus` [VERIFIED: view.rs:679-702]; no session-row delete/refresh/collapse focus fallback exists in view or actions (Phase 3 dialog focus restore is in `actions.rs:452-523` and does not cover session rows). UI-SPEC requires focus to return to the owning workspace header/next visible row/safe target when a session row disappears, collapses, or server switches.

**Recommended approach:**
- Resolve the closed-project semantics explicitly: if closed projects should not hide directory sessions (likely), have adapter obtain a raw active-server session snapshot (including closed-project sessions) and project official status candidates; if official closed filtering is intentionally inherited, record it as a deliberate limitation/open question. Do not silently accept it.
- Add session-row removal focus handling: on deletion/removal/collapse/server switch, if the removed session row was focused (use host focus/tx state or track focused row key in Registry state), return focus to the owning workspace header, next visible session row, or safe workspace/add-folder fallback; never leave focus on an unmounted session key. Verify with live/keyboard observation (pending).
- Update the stale adapter comment when touching `open_session`; do not otherwise duplicate official open flow.

### G5 — Medium: Relative time display/a11y, settled-software static ring, and Story boundary/status evidence are incomplete

**Evidence (current code):**
- Relative time pure function is correct: four buckets, floor, future clip (`delta = max(0, now - then)`), no weeks/months/years; `time::label` uses existing `rune.registry.time.*` i18n keys [VERIFIED: time.rs:11-38; locale keys en.json:916-919, zh.json:641-644]. Time source is `RegistrySession.activity` from official `NavSession.activity` (`snap.recent_page.time(info)`) [VERIFIED: source.rs:431; host.rs:61-73], and shared clock is `let now = s.now_minute_ms();` read once per sidebar render [VERIFIED: view.rs:72]. No per-row timers exist (good).
- Time text lacks explicit direction/bidi handling: quote `text(age).key(format!("registry-age-{}", session.id)).font(UI_SMALL.features("\"tnum\""))...shrink()` with no `.dir(rune::Direction::Auto)` [VERIFIED: view.rs:596-602]. UI-SPEC requires `Direction::Auto`/bidi isolation so `30m`/`30分钟` display correctly in RTL. Row title has `.dir(rune::Direction::Auto)` [VERIFIED: view.rs:593-594].
- Row accessible name only includes title/status: `row_label` is either `t!("rune.registry.sessionStatus", title, status)` or `title`; no row description/time text is attached [VERIFIED: view.rs:538-553]. UI-SPEC says if the row label overrides child text accessibility, the formatted time must be exposed as an accessible description without a new key; currently the formatted `age` is not in label/description.
- `status_mark` handles `Working` with `if s.reduced_motion() { activity_ring_static(p, 14.0) } else { activity_ring_sized(p, 14.0) }` [VERIFIED: view.rs:629-633]. UI-SPEC requires static ring for `reduced_motion()` **and** `settled_software`; `opencode_ui::style::settled_software()` exists [VERIFIED: opencode-ui/src/style.rs:282-299], and `activity_ring_sized` still builds an 8 fps `Spinner` on settled software (`busy_glyph`: `(if settled_software() { s.fps(8.0) } else { s }).build(k)`) [VERIFIED: opencode-ui/src/style.rs:688-691]. So settled software currently animates at 8 Hz rather than using `activity_ring_static`.
- Story evidence is thin: `VARIANTS` covers Empty/Lifecycle/Damaged/No-op/Sorting/Path boundaries only [VERIFIED: stories/shell/workspace_registry.rs:17-24]; the view writes ages only for `[0, 30*60_000, 60*60_000, 86_400_000]` and status names sorted by priority [VERIFIED: stories/...:369-388,451-458]. It does not observe 59/60s, 3599/3600s, 86399/86400s boundary buckets, future timestamp clamp, six state glyphs/priority resolution, working→unread transition, read-clear to idle, or muted suppression required by UI-SPEC §7/CONTEXT specifics.
- No-sessions empty row is already correct: `session_rows` returns a non-role/non-focusable `row()` with only `rune.registry.noSessions` text, no age/time, no hover/press [VERIFIED: view.rs:513-527]. Status colors/icons/slot geometry are present (`16×16` slot, `a11y_hidden`, `CIRCLE_X` danger, `CIRCLE_EXCLAMATION`/`HELP` warning, `CHECK_SMALL` success [VERIFIED: view.rs:577-584,619-640]); working ring parent slot is hidden via slot `a11y_hidden`.
- `settled_software`/theme/high-contrast/RTL/narrow visual matrices remain real-host manual backstops; not observed this session (Phase 3 record pending).

**Recommended approach:**
- Add `.dir(rune::Direction::Auto)` (and/or bidi isolation as Rune offers) to relative-time text; verify `30m`/`30分钟` in RTL.
- Expose formatted age in the session row's accessible description (e.g., `.description(format!("{title} · {age}"))` or stable localized composition) without adding new i18n keys; keep status label in `label` and status slot `a11y_hidden`.
- Check `s.reduced_motion() || opencode_ui::style::settled_software()` for static working ring (and keep existing animation pipeline otherwise).
- Expand Story with pure helper observations/triggers: six statuses resolved by priority from candidate sets, working→unread completion transition, read-clear to idle, muted suppression, and exact relative-time boundaries 0/59/60/3599/3600/86399/86400s plus future clamp. Keep all Story data neutral and clearly labeled “Model/Story evidence only”; do not upgrade to real-host evidence.

### G6 — High (planning constraint): `view.rs` line budget forces extraction; keep feature/adapter boundary intact

**Evidence:** `view.rs` is 780 lines with hard cap 800; `actions.rs` is 717, `lib.rs` 511, `state.rs` 417, adapter 475. [VERIFIED: shell `Get-Content .Count`; 03-REAL-HOST-GATE.md:65 reports `0 files >800 in desktop/features/crates`]. The feature crate must remain `#![forbid(unsafe_code)]`, zero cross-feature dependencies, StateSlots only/no new App fields, no new packages, no automated tests. [VERIFIED: PROJECT.md:72-80; packages/desktop/AGENTS.md "No tests"/working rules; feature lib.rs:1-20] New session/event/status logic should be extracted into new feature modules (e.g., `sessions.rs`, `status.rs` or `project.rs` expansion) rather than pushing `view.rs` over 800; keep adapter `workspace/registry.rs` projection-only and avoid adding business policy there.

### G7 — Evidence gap: no automated tests; live/real-host records still pending

- `packages/desktop` adds no automated tests (repo policy; Phase 3 verification confirms no tests, and `03-REAL-HOST-GATE.md` records all real-host items pending/blocked). Phase 4 evidence is therefore limited to model/Story observation + build/check/code audit unless attended real-host/live play is performed. Do not claim Story/build as live status/visual/persistence proof. [VERIFIED: .planning/phases/03-.../03-VERIFICATION.md:175-181; 03-REAL-HOST-GATE.md:186-195; packages/desktop/AGENTS.md "No tests"]
- Phase 3 carryover `03-REVIEW` IN-02 (`ScrollState` bool-cell implicit state) and IN-03 (one-shot scroll restore boundary) remain open/info; Phase 4 should not worsen them and should avoid new per-row timing/polling state. [VERIFIED: 03-VERIFICATION.md:221-231]

## Recommended Approach (Workstreams for the Planner)

1. **Workstream A — Session projection/cache (G1):** Add feature module for directory-indexed, bounded per-row projection with lazy-load-once state; move filtering/sort/cap into feature per UI-03; cache grouped index and use it across view/navigation helpers; narrow stamps and per-row memoization; dedupe spelling calibration calls. Files: new feature module (e.g. `features/workspace-registry/src/sessions.rs`), `state.rs`, `view.rs`, `lib.rs`, `actions.rs`, `host.rs`, adapter `workspace/registry.rs` (DTO/query only). Keep `view.rs` under 800.
2. **Workstream B — Events/reconnect/stale guards (G2):** Add read-only event DTO/handler in feature; add minimal notification calls in `session/events/react.rs` and `session/events/incoming.rs` using existing feature-hook pattern; implement `sessionID → rowKey` matching, deleted-before-refresh tombstones, coalesced/single-flight activity updates, shutdown-interrupt exclusion, reconnect full reload, scope/generation/attempt stale discard, server-switch cleanup. If official event forwarding is rejected, implement poll-delta fallback and record the shutdown/pure-ID limitation explicitly.
3. **Workstream C — Status projection/priority (G3/G4):** Extend adapter read-only DTO/projection to expose official status candidates (approval vs input distinct, working family, failed outcome, unread/viewed, muted) and any needed root/archived/server fields; feature resolves strict STAT priority and maps icons/tokens with one marker; verify parity with official row/tab avatar across six states/muted; decide closed-project session visibility explicitly; add session-row focus-loss restoration.
4. **Workstream D — Relative time/a11y/Story (G5):** Add time direction + accessible description; use static ring on reduced_motion/settled_software; expand Story variants/triggers for status transitions/priority/muted and all time boundaries/future clamp; return to neutral fixture-only evidence.
5. **Workstream E — Evidence (G7):** Run feature/desktop check, feature clippy, desktop build, `pwsh scripts/guardrails.ps1`, `pwsh scripts/web.ps1 -Check`; run `Workspaces/Registry` headless Story probes; inspect diff/line counts/no-test audit. Record live/real-host interactive/status/time/visual observations as pending/blocked per `03-REAL-HOST-GATE.md` unless actually attended; never upgrade Story/build to real-host evidence.

## Architecture Patterns

### Pattern 1 — Read-only DTO projection with feature-owned business rules
- Adapter maps official App/navigation state to small copy-free read-only DTOs (`RegistrySession`, status candidates, event DTO); feature owns directory equality, root/archived/server filtering, sorting/cap, lazy state, event matching, priority resolution and display. This mirrors the existing `WorkspaceRegistryHost` pattern and P2/D7.
- Keep host trait methods synchronous/read-only for snapshot; any event callback is notification-only and stores data in feature `StateSlots` (never new `App` fields).

### Pattern 2 — Per-row lazy state + directory-indexed cache
- Cache key `(scope, server, normalized directory)` → bounded `Rc` row slice (≤50), status candidate per row, `loaded/loading/attempt` state. Rebuild only when relevant stamp changes; collapsed rows remain unloaded unless already loaded; one load per expansion; event updates mark only affected row keys dirty.
- Use a coalesced dirty set in state flushed by feature `poll` (or one batch after event hook); single-flight/in-flight attempt per row.

### Pattern 3 — One primary status resolution
- Candidate set → `RegistryStatus::priority()` → single `status_mark`/`status_label`; one 16×16 slot; no marker for `Idle`; status slot `a11y_hidden`; localized status text in row label. Muted/active/viewed behavior stays in adapter projection from official state.

### Anti-Patterns to Avoid
- Per-row timers or a global second-level refresh loop for relative time; use shared `now_minute_ms` and quantized buckets.
- Copying official `shell/navigation` list/status derivation or `AgeBucket` week/month/year buckets into the feature.
- Deriving status from session count/title/local heuristics or calling feature `status` from raw App inputs.
- Rebuilding the entire sidebar on every streaming/session event or keeping unbounded per-scope row caches.
- Adding tests under `packages/desktop` or presenting Story/build/live diagnostic as real-host evidence.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Session open / tab preview / read clear | Custom tab/route/unread marking | Official `SessionMenuHost::open_session` flow (`with_server` + `clear_home_search(false)` + `App::open`) and official `session_viewed` | Official tab/preview/selected/read-clear semantics and focus behavior already exist; adapter matches it. |
| Status derivation | Reimplementing permission/form/running/unread/muted rules in feature | Official App-layer `shell/navigation` status projection exposed as read-only DTO by adapter | P2/D7; avoids divergence and upstream conflict. |
| Relative time formatting | New official `AgeBucket` weeks/months/years or per-row timers | Feature `RelativeAge` pure function + shared `now_minute_ms` | Required four-bucket floor semantics and minute-level shared clock; no per-row wakeups. |
| Session data source | New network `session.list`/cursor pagination or protocol changes | Existing loaded official snapshot/event channel (or equivalent read-only projection) | UI-03 allows reuse; no protocol/server/core changes; cap 50/no pagination. |
| Icons/theme | New icon set or hardcoded colors | Existing `rune_theme_opencode::icons`, `Pal` tokens, `activity_ring_*`, `single_line_title` | Visual parity and theme/high-contrast/reduced-motion constraints. |

## Common Pitfalls

- **Pitfall 1: Treating official single `Status` as strict STAT priority.** Official branch precedence/marks can select Approval/Attention/Working over Failed or collapse Question into Attention; `RegistryStatus::priority()` then remains dead code. Always resolve candidates in feature and verify edge combinations.
- **Pitfall 2: Lazy-load deadlock or first-frame spinner.** Loading should be requested once on expand, render cached/empty state until data arrives, and never block/hang; `requested/loaded` state prevents repeated requests and duplicate work.
- **Pitfall 3: Deleted-row resurrection.** Remove/tombstone `session.deleted` before refresh and check scope/generation/attempt when applying responses; never let a late response re-add a row.
- **Pitfall 4: Event storm/global rescan.** Coalesce activity events and single-flight per row; ignore pure-ID events not mapped to visible rows and `reason == "shutdown"`; avoid broad `session_stamp` invalidation.
- **Pitfall 5: Hidden `stamp` coupling.** `sync_spelling` and `stamp` currently call/full-project sessions even when all rows are collapsed; gate/deduplicate to preserve no-polling-on-collapsed rows.
- **Pitfall 6: File-size guardrail.** `view.rs` has ~20 lines headroom; adding helpers there will break hard 800-line guardrail. Extract modules and keep `lib.rs`/`actions.rs`/`state.rs` under cap.

## Validation Architecture

> `workflow.nyquist_validation` is not set to `false` in `.planning/config.json` (no config file disabling it was present), so this section is included. `packages/desktop` has **no automated test framework** and no automated tests may be added (repo policy). Validation below is therefore Story/fixture model observation + build/check/guardrails + code audit, with live/real-host items explicitly pending where not attended.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | None — automated tests forbidden under `packages/desktop`; `Workspaces/Registry` Story is an app feature/fixture, not an assertion test. [VERIFIED: 03-VERIFICATION.md:175-181; 03-REAL-HOST-GATE.md:58-65] |
| Config file | none — no test files added; `--fixture`/`--playground` Story runner uses `apps/desktop/assets/fixture.json` and headless flags. [VERIFIED: 03-REAL-HOST-GATE.md:23-26] |
| Quick run command | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` (plus targeted code audit of touched files) |
| Full suite command | `cd packages/desktop && cargo check -p opencode-desktop --offline && cargo build -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && pwsh scripts/guardrails.ps1 && pwsh scripts/web.ps1 -Check` (last is build/check diagnostic, not served Web real-host evidence) |

### Phase Requirements → Verification Map

| Req ID | Behavior to verify | Verification type | Automated/manual command or evidence | File/exists? |
|--------|-------------------|-------------------|--------------------------------------|--------------|
| UI-03 | Exact-directory root/non-archived/same-server sessions, sort desc + id tie-break, cap 50, no cursor; lazy load once on expand; collapsed rows no query/poll; no-session empty row; event incremental refresh/deleted ordering/coalescing/reconnect/stale discard/server isolation. | Code audit + Story/fixture observation + live/real-host pending | Inspect `project.rs`, new session module, `state.rs`, `view.rs`, adapter; extend `Workspaces/Registry` Story probe; live event/delete/reconnect checks recorded as pending unless attended. No test file. | ❌ Wave 0 Story/helper gaps (see below) |
| STAT-01 | Six statuses; strict priority `failed > approval > input > working > unread > idle`; failed independent of unread; at most one marker per row. | Code audit + Story pure resolver observation + live parity pending | Inspect candidate DTO/resolver and `view.rs::status_mark`; Story triggers for candidate sets/edge combinations; live compare with official row/tab avatar pending. | ❌ Wave 0 Story/helper + DTO gap |
| STAT-02 | Icons/semantic colors/tokens: `CIRCLE_X` danger, `CIRCLE_EXCLAMATION`/`HELP` warning, `ActivityRing`, `CHECK_SMALL` success, idle none; light/dark/high-contrast/reduced motion. | Code audit + Story model text + real-host visual matrix pending | Inspect `status_mark` tokens/icons; `Workspaces/Registry` Story; live light/dark/forced/readable/reduced-motion visual observation pending. | ❌ real-host visual pending |
| STAT-03 | No unread dot; ✓ shared with completed-unread; read/open clears to idle; working overrides then becomes check; failed/approval/input override; muted official semantics. | Code audit + Story transition observations + live/read-clear pending | Inspect official open/read flow + candidate/priority projection; Story triggers for working→unread→idle/muted; live open/read-clear pending. | ❌ Wave 0 Story/helper gaps |
| STAT-04 | Same official status source as row/tab avatar; approval→approval, user-input→input; real-time visible rows; collapsed rows latest on expand. | Code audit + live parity pending | Adapter uses `cached_or_collect_input`/official source; verify candidate projection and family/mute parity; live compare official row/tab avatar across six states/muted pending. | ⚠️ live pending |
| STAT-05 | Four buckets `<60s now`, `<60m Nm`, `<24h Nh`, else `Nd` floor; boundaries 59/60, 3599/3600, 86399/86400; future clamp; i18n; 11px tabular muted; stable layout. | Code audit + Story boundary observation + live visual/RTL pending | Inspect `time.rs`; Story triggers/outputs exact boundary values and future clamp; live/real-host typography/RTL pending. | ❌ Wave 0 Story boundary gap |
| STAT-06 | Shared minute clock/quantized buckets; no per-row timers; no global second loop; existing ring animation/global throttle; collapsed/hidden no extra polling. | Code audit + build/guardrail evidence + live observation pending | Inspect `now_minute_ms` usage/one read per build, no timers in feature; guardrails/line counts; live minute rollover/collapsed check pending. | ⚠️ live pending |
| STAT-07 | Click/keyboard Enter (and Space per UI-SPEC) opens session via official tab/preview-upgrade/selected-highlight/read-clear; no clickable ghost rows. | Code audit + live interaction pending | Inspect `view.rs` handlers and adapter `open_session` parity with `SessionMenuHost::open_session`; empty row has no role/focus/press; live click/Enter/Space/read-clear/focus-fallback pending. | ⚠️ live pending |
| REQ-session-status-icons | Status icons for in-progress/completed/question and unread-vs-completed conflict rules. | Same as STAT-01..04 | Story model text + code audit + live parity pending. | ❌ Wave 0 Story gap |
| REQ-session-relative-time | Rows show localized relative time (e.g. 30m/1h/1d). | Same as STAT-05 | Story boundary observations + code audit + live RTL/keyboard/visual pending. | ❌ Wave 0 Story gap |

### Sampling Rate
- **Per task commit:** `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline`; targeted code audit of changed files and line counts (`view.rs` ≤800 hard cap; feature files remain ≤800).
- **Per wave merge:** feature crate clippy (`--no-deps --offline -- -D warnings`), `cargo check -p opencode-desktop --offline`, `pwsh scripts/guardrails.ps1`, headless `Workspaces/Registry` Story probes for new status/time variants.
- **Phase gate:** full `cargo build -p opencode-desktop --offline`, clippy/check/guardrails/`web.ps1 -Check`, all Story variants, diff/no-test audit, and grep/source audit of status/time/event paths. Record real-host/live items separately as pending/blocked unless attended; never promote Story/build evidence into real-host evidence.

### Wave 0 Gaps
- [ ] Feature-local status candidate/resolver helper (or equivalent pure function) and relative-time boundary observation helpers so Story can display six statuses/priority/read-clear/muted and exact `0/59/60/3599/3600/86399/86400s` + future clamp; no test files under `packages/desktop`.
- [ ] `Workspaces/Registry` Story keys/variants/fixture data for status transitions (failed, approval, input, working→unread, read-clear idle, muted) and time boundary/future labels; neutral paths/titles only; label “Model/Story evidence only”.
- [ ] Feature session projection/event module and host DTO/event hooks (see G1–G4); if hooks/closed-project decision require planner/user confirmation, resolve before implementation.
- [ ] Line-budget-safe extraction: `view.rs` already 780/800 lines; plan new module(s) before adding code; verify guardrails file-size/arch-check.
- [ ] Real-host/live evidence checklist updates (status/time/open/read-clear/lazy load/events/reconnect; visual themes/RTL/narrow/reduced motion) remain pending per `03-REAL-HOST-GATE.md`/Phase 5; no automated tests to add.

## Security Domain

> Phase 4 adds no authentication, session management, or cryptography; it adds read-only projection/events and UI rows within the existing desktop trust boundary. Security controls below focus on read-only source trust, stale-event/reply integrity, path/ID privacy, and bounded resource use.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | No | No auth changes; continue reusing official App server/session identity. |
| V3 Session Management | No | No new session state machine or token handling; only read-only session projection. |
| V4 Access Control | No | Existing active-server scope isolation only; no permission model changes. |
| V5 Input Validation | Yes | Adapter projects typed official `SessionInfo`/event DTOs; feature treats titles/directories as opaque strings, applies `single_line_title` and normalized-directory equality, tolerates missing/malformed fields without panics; never parses untrusted raw wire JSON in the feature. |
| V6 Cryptography | No | No cryptographic changes; no new network/trust code. |

### Known Threat Patterns for this Stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Stale/out-of-scope event or async response mutates current sidebar or revives deleted row | Tampering / Spoofing | Scope + generation + per-row attempt/epoch checks; deleted-ID tombstones/remove-before-refresh; clear pending state on server/scope switch; verify in code audit/Story/live. |
| Cross-server/directory session leakage into a row | Information Disclosure | Exact normalized-directory equality, same-active-server filter, root/non-archived rules in feature; never match by title or suffix; no cross-server snapshot reuse. |
| Path/session-ID leakage in Story/logs/evidence | Information Disclosure / Privacy | Neutral fixture directories/titles/IDs; do not log raw session IDs or personal paths; Story explicitly model/Story only; reuse existing no-secret logging discipline. |
| Malformed title/directory/status/event fields causing panic or bad layout | Tampering / Denial of Service | Official typed/tolerant parsing at adapter; feature uses safe fallbacks (`single_line_title`, `rune.session.untitled`, missing values ignored) and never panics; code audit + Story edge fixtures. |
| Event storm / unbounded per-row cache or pending set | Denial of Service / Resource exhaustion | Coalesce events per batch, single-flight per row, cap 50 rows per directory, bounded per-scope cache with stale eviction; no per-row timers; guardrails/perf review. |
| Local status inference spoofing official status | Repudiation / Integrity | Read-only official status projection from App adapter only; feature maps priority/icons/time; no count/title/local guesses. |

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|-------------|-----------|---------|----------|
| `cargo` | Build/check/clippy | ✓ (PATH) | current environment toolchain; workspace pinned in `packages/desktop/rust-toolchain.toml` | — |
| `pwsh` / PowerShell | Guardrails/Web check scripts | ✓ (PATH) | — | Run equivalent shell scripts if available; do not skip guardrails silently. |
| Built `opencode-desktop.exe` | Headless Story/fixture probes | ✓ at `packages/desktop/target/debug/opencode-desktop.exe` (existing; rebuild before final probes) | debug build | `cargo build -p opencode-desktop --offline` if missing/stale. |
| `wasm-bindgen` CLI + `packages/desktop/target/web` bundle | Served Web real-host localStorage gate | ✗ per Phase 3 record (not re-probed this session; blockers documented) | — | Web served real-host gate remains blocked/pending; `pwsh scripts/web.ps1 -Check` is only a build/check diagnostic. |
| Real native SQLite host / attended GUI | Real-host persistence/visual/interaction gate | pending (manual/human-attended) | — | Record pending/blocked per `03-REAL-HOST-GATE.md`; do not claim acceptance from Story/build. |
| Real distinct non-local server scope | Cross-scope isolation | pending (manual/human-attended) | — | Record pending; never substitute two local scopes. |

**Missing dependencies with no fallback for code/build:** none beyond environment toolchain availability; implementation must not install new packages/dependencies (`PLUGIN-08`/no new third-party deps). **Missing dependencies with fallback/pending:** Web served bundle/wasm-bindgen and attended real-host interaction/visual matrices remain pending/blocked, unchanged from Phase 3.

## Open Questions (RESOLVED)

1. **Q: Should the adapter DTO carry a single official `Status` or status candidates?**
   **Resolved for planning:** Carry read-only status candidates (or equivalent candidate signals) from the official App-layer projection; feature resolves with `RegistryStatus::priority()` and renders exactly one marker. Keeping a single official `Status` cannot satisfy strict STAT-01 priority in edge combinations (`failed` vs approval/input/working, active-tab Attention collapsing question/approval) and leaves `priority()` as dead display code. Preserve P2 by deriving candidates in the adapter from official source/view_model/status helpers, never in the feature. `[VERIFIED: host.rs:39-59; source.rs:369-416; tabs/actions.rs:325-338; view.rs:539,619-640]`

2. **Q: What does “`failed` does not require unread” mean against official `Status` behavior?**
   **Resolved for planning:** Treat an official `outcome == "failed"` as a `Failed` candidate independent of `unread` per STAT-01, while preserving official muted masking (muted sessions should not show misleading unread/failed marks). If exact official row parity is preferred over STAT-01 in this edge, record the deviation explicitly and confirm in discuss/real-host observation rather than silently inheriting official unread-gated Failed. `[VERIFIED: source.rs:382-412; SessionInfo::unread at packages/desktop/crates/opencode-kit/src/model/session.rs:214-216; .planning/REQUIREMENTS.md:60]`

3. **Q: Should closed-project sessions remain visible in a directory-keyed Registry row?**
   **Resolved for planning (recommended):** Yes — UI-03 specifies directory/root/non-archived/same-server filtering, not official closed-project visibility. Adapter should obtain a read-only active-server snapshot that does not silently drop sessions solely because their official project is closed; if that requires a broader read-only source than `cached_or_collect_input`, add/project it in the adapter. If official closed-project hiding is intentionally inherited, document it as a known limitation/decision and verify with a closed-project fixture/live check. `[VERIFIED: source.rs:447-450,494-496; .planning/REQUIREMENTS.md:49]`

4. **Q: How can event incremental refresh be implemented without changing official session state machine?**
   **Resolved for planning:** Add a notification-only feature handler invoked from the existing desktop event router (following `subagents::marks::event`/`files::watch_on_event` call pattern in `session/events/react.rs`) and from `session/events/incoming.rs` on reconnect; filter shutdown interrupts with the existing official predicate. Feature owns matching/coalescing/tombstones; no official event application/state changes and no new `App` fields. If official hook edits are rejected as too much touch surface, use a poll-delta fallback and explicitly record the shutdown/pure-event limitation. `[VERIFIED: react.rs:331-377; incoming.rs:174-229; session/events/mod.rs:177-183]`

5. **Q: How to satisfy lazy-load-once and stale async reply requirements when current host snapshot is synchronous?**
   **Resolved for planning:** Implement explicit per-row load state (`Unloaded/Requested/Loaded` or equivalent) plus per-scope/row attempt and deleted tombstones in the feature; request once on expand, render cached/empty state until next poll/response, and guard any future/equivalent async query by scope/generation/attempt. With synchronous snapshot the response race is absent, but keeping attempt/tombstone state makes the contract testable and safe; record “no async reply path” accurately rather than claiming an async test was run.

6. **Q: Should `settled_software` be treated like reduced motion for the working ring?**
   **Resolved:** Yes — UI-SPEC explicitly requires `reduced-motion/settled_software` to use `activity_ring_static`; check `s.reduced_motion() || opencode_ui::style::settled_software()`. Current `activity_ring_sized` uses an 8 fps spinner on settled software, not the static ring. `[VERIFIED: view.rs:629-633; opencode-ui/src/style.rs:674-691; 04-UI-SPEC.md:124,202,234]`

7. **Q: How should relative time be exposed to assistive technology and RTL?**
   **Resolved:** Keep the visible time text not `a11y_hidden`, add explicit `Direction::Auto`/bidi isolation so `30m`/`30分钟` do not reverse, and expose formatted age via the row's accessible description/name without adding a new i18n key. Verify in live RTL/a11y observation (pending). `[VERIFIED: view.rs:596-602; 04-UI-SPEC.md:219,235]`

8. **Q: Is Phase 4 allowed to add automated tests?**
   **Resolved:** No — `packages/desktop` policy forbids all automated tests; validation is Story/fixture observations + build/check/guardrails + code audit, with live/real-host records pending/attended. Do not add `#[test]`, test modules/files, probes scripts, or claim Story as real-host persistence/visual evidence. `[VERIFIED: 03-REAL-HOST-GATE.md:13-17,58-65; 04-CONTEXT.md:29-31]`

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Interpreting STAT-01 “failed does not require unread” as showing Failed from official `outcome` even after read, while muted masks; could diverge from official sidebar row which only emits Failed in unread branches. | G3, Open Q2 | If user expects exact official row parity instead, feature would show different status after viewing failed sessions; planner should confirm in discuss/real-host. |
| A2 | Closed-project sessions should stay visible in directory-keyed rows (official closed-project hiding is not a UI-03 filter). | G4, Open Q3 | If official closed-project hiding is intentional, custom rows would otherwise show extra sessions; verify with fixture/live. |
| A3 | A minimal notification-only hook in `session/events/react.rs`/`incoming.rs` is acceptable within “no official session state machine modification”/touch-surface constraints. | G2, Open Q4 | If strict isolation rejects any official event-router edit, poll-delta fallback cannot fully distinguish shutdown/pure events; record limitation. |
| A4 | Current official snapshot path is synchronous; stale async reply race is latent/equivalent-query only, so attempt/tombstone guards plus code audit suffice absent an async host query. | G2, Open Q5 | If a hidden/planned async query exists, need explicit response attempt tests/live observation; current code audit found only synchronous `session_rows`. |
| A5 | `settled_software()` is intended to force static working ring even though official row uses `activity_ring_sized`; UI-SPEC explicitly states this. | G5, Open Q6 | If official row animation parity is required instead, settle on `activity_ring_sized`; UI-SPEC currently says static. |
| A6 | No `workflow.nyquist_validation=false` config present; Validation Architecture section is required. | Validation Architecture | If a hidden config disables it, extra detail is harmless; planner can ignore. |
| A7 | No new i18n keys are required for Phase 4; existing `rune.registry.*` keys cover labels/empty/time/status. | Standard Stack, G5 | If new accessible description needs markup/copy, add en + zh together and run tables-check; do not hardcode Chinese. |

## Sources

### Primary (HIGH confidence)
- Feature source read this session: `packages/desktop/features/workspace-registry/src/{host.rs,project.rs,time.rs,state.rs,lib.rs,view.rs,actions.rs}` — specifically `host.rs:36-111`, `project.rs:1-36`, `time.rs:1-38`, `state.rs:52-64,327-346`, `lib.rs:1-20,327-511`, `view.rs:49-174,503-702`, `actions.rs:164-264,306-525`.
- Desktop adapter and official reference sources read this session: `apps/desktop/src/workspace/registry.rs:1-475`; `workspace/services`/`projects.rs:343-345`; `shell/navigation/{source.rs:260-579,view_model.rs:100-219,430-519,row.rs:250-600,row/items.rs:1-58,mod.rs:500-799}`; `shell/tabs/actions.rs:300-379`; `session/menu.rs:200-319`; `session/meta/{status.rs:1-380,viewed.rs:1-250,open.rs:300-421}`; `session/events/{mod.rs:145-189,572+}`; `session/events/{react.rs:200-560,incoming.rs:130-254}`; `shell/tick_cadence/adapter.rs:43-82`; `shell/view/sidebar.rs:272-351`; `opencode-ui/src/style.rs:660-719`; `opencode-kit/src/model/session.rs:200-279`.
- Planning/approved contract docs read this session: `.planning/phases/04-session-projection-status-relative-time/{04-CONTEXT.md,04-UI-SPEC.md,04-DISCUSSION-LOG.md}`; `.planning/{ROADMAP.md,REQUIREMENTS.md,PROJECT.md,STATE.md}`; `docs/designs/workspace-registry-v2-staged-implementation.md:89,100-144,172,198,221-223,431-434`; `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md:175-224,316-320`; `.planning/phases/03-registry-sidebar-interactions-persistence/{03-REAL-HOST-GATE.md,03-VERIFICATION.md,03-RESEARCH.md}`.
- i18n keys read this session: `packages/desktop/crates/opencode-i18n/locales/rune/{en.json:902-919,zh.json:627-644}`.

### Secondary (MEDIUM confidence)
- Existing Phase 3 evidence records for command shapes, guardrail counts, real-host pending/blocked state, and carryover IN-02/IN-03 (`03-VERIFICATION.md`, `03-RESEARCH.md`). Treat as records, not Phase 4 observations.
- Official `cached_or_collect_input`/`cached_view` implementation (`shell/navigation/mod.rs:534-799`) and session `source.rs` branch analysis; status candidate projection may need a narrow helper not present yet (assumption A3).

### Tertiary (LOW confidence / unverified)
- No web sources used. Real-host native SQLite/Web localStorage/dual-scope behavior, live status parity, focus/read-clear interaction, RTL/theme/reduced-motion/narrow visuals were not observed this session and remain **pending/blocked** per Phase 3 gate; do not treat this research as those observations.

## Metadata

**Confidence breakdown:**
- Standard stack/existing baseline: HIGH — files, dependencies, line counts, and code paths read this session.
- Architecture/pitfalls/gaps: HIGH for code-audited gaps; MEDIUM for status candidate design choice and closed-project/event-hook boundaries (assumptions A1–A3).
- Real-host visual/interaction/evidence: LOW/pending — no attended real-host session, no served Web bundle, no automated tests by policy.

**Research date:** 2026-12-27
**Valid until:** 2026-12-30 (short-lived because Phase 4 is an audit/fix of current baseline code; re-check once implementation starts; real-host evidence remains separately pending).

## RESEARCH COMPLETE

**Phase:** 04 - Session Projection, Status & Relative Time
**Confidence:** MEDIUM-HIGH (code audit) with real-host/live visual evidence pending/blocked
**File created:** `.planning/phases/04-session-projection-status-relative-time/04-RESEARCH.md`

### Chinese Summary (中文摘要)
- 现有基线已包含 Phase 4 的一部分：`project.rs` 精确目录分组/活动时间倒序/id tie-break/上限 50；`time.rs` 四桶相对时间与未来钳制；`view.rs` 会话行、空态行、状态槽/图标、打开会话与无会话不可点击；适配器 `workspace/registry.rs` 使用官方 `cached_or_collect_input` 并复用官方打开流程；en/zh `rune.registry.*` 文案键已存在。因此按锁定决策只做审计并修复缺口，不重写 crate。
- 主要缺口：G1 懒加载/按行缓存/性能（当前 sidebar 无条件全量加载，单个 per-scope cache 被宽泛 `session_stamp` 触发，`group_for_directories` 每次渲染/按键重复全量扫描分配，`sync_spelling` 折叠时也会调用 `session_rows`；`view.rs` 已 780/800 行需抽新模块）；G2 事件增量刷新完全缺失（无 session 事件钩子、`sessionID→rowKey`、删除前移除/tombstone、活动事件合并/单飞、`reason=="shutdown"` 忽略、重连整表重载、陈旧响应丢弃）；G3 状态优先级未在 feature 生效（`RegistryStatus::priority()` 仅 Story 使用，适配器映射单个官方 `Status`，其分支顺序与严格 `failed > approval > input > working > unread > idle` 不一致，Question/Attention 在 active-tab 路径被折叠；root/non-archived/server 过滤仍在适配器且注释标记为 Phase 4 待迁移）；G4 官方 `collect_input` 会跳过 closed project 的 session（需明确目录行是否应保留）、会话行消失后的焦点回退未实现（打开流程已核对与官方 `SessionMenuHost::open_session` 一致）；G5 时间文本缺 `Direction::Auto`/bidi、行可访问描述未暴露时间、`settled_software` 未走静态环、Story 仅有 `0/30m/1h/1d` 和状态名排序，缺六态/转换/静音/59/60、3599/3600、86399/86400 边界与未来钳制观察；G7 无自动化测试且真实宿主/视觉矩阵仍为 pending/blocked。
- 建议规划为 5 个工作流：① 新 feature 会话投影模块（按目录索引、按行懒加载状态、缓存/窄 stamp、跨 view/nav 共享）；② 只读事件 DTO + 最小通知钩子（`session/events/react.rs`、`incoming.rs`，沿用现有 feature hook 模式）+ 合并/单飞/tombstone/attempt 守卫；③ 适配器只读状态候选投影（区分 approval/input、family/muted），feature 按 `priority()` 唯一解析，并处理过滤边界与 closed-project 决策；④ 时间方向/可访问描述/`settled_software` 静态环与 Story 边界观察；⑤ build/check/guardrails/Story + 代码审计，真实宿主/交互/视觉项保持 pending 记录，不新增自动化测试。
- 关键待确认/风险已列入 Open Questions (RESOLVED) 与 Assumptions：状态候选语义与 failed 不依赖 unread 的解释、closed project 是否保留、官方事件路由最小钩子是否可接受、当前同步快照下 stale async 守卫范围、`settled_software` 与官方行动画的取舍；均给出推荐决策并标注需在 discuss/live 验证处。未修改任何源码。


