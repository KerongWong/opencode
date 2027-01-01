# Roadmap: OpenCode Workspace Registry v2

## Milestones

- ✅ **v1.0 Custom Sidebar Core** — Phases 1-5 (shipped 2026-12-29)
- 🚧 **v1.1 Workspace Registry v2 收尾** — Phases 6-12 (in progress)

## Phases

<details>
<summary>✅ v1.0 Custom Sidebar Core (Phases 1-5) — SHIPPED 2026-12-29</summary>

- [x] Phase 1: Feature Crate Foundation & Registry Model (1/1 plans) — completed 2026-12-27
- [x] Phase 2: Custom Sidebar Layout Mode & Navigation Surface (1/1 plans) — completed 2026-12-27
- [x] Phase 3: Registry Sidebar Interactions & Persistence (1/1 plans) — completed 2026-12-27
- [x] Phase 4: Session Projection, Status & Relative Time (2/2 plans) — completed 2026-12-29
- [x] Phase 5: Retained-Scope Acceptance & HIST Regression (1/1 plans) — completed 2026-12-29

</details>

### 🚧 v1.1 Workspace Registry v2 收尾 (In Progress)

**Milestone Goal:** Close out Workspace Registry v2 by delivering the four retained deferred capabilities (UI-05 waterline, UI-06 add-after-auto-open, REG-10 directory availability, and independent orphan `expanded` maintenance) under the Locked ADR, resolving all open Phase 04 review findings plus carried scroll/helper debt, completing bounded `BootedDirty`/Web/platform evaluations, and running separated real-host and human-attended acceptance.

- [x] **Phase 6: 会话缓存、事件桥与焦点恢复技术债清理** - Extract session cache/focus modules and clear Phase 04 WR-01..06 / IN-01..03 debt, removing per-frame Registry slot churn. (completed 2026-12-31)
- [x] **Phase 7: 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝** - Convert scroll restoration to an explicit state machine with DC-14 bounded retry, add the two-phase after_stream stage, exhaustive dialog helpers, and candidate-clone apply_change. (completed 2026-12-31)
- [x] **Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句** - Read-only R-LOC directory availability probe with the mandatory early project/worktree full-row SHA gate before UI shipping, single `open = expanded && !unavailable` predicate, unavailable-row UI/a11y/menu/drag/rename/remove, quick-new guard, and reconnect probe/reload split. (completed 2027-01-01)
- [x] **Phase 9: UI-05 会话水位线与 Show more** - CR-02 `index < 50` attention/selection lift, 5/+5/tail-show-all Show more contract, memory-only per-scope waterlines, and consistent slice/focus/nav consumers. (completed 2027-01-01)
- [ ] **Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver** - Pure idle/awaiting/opening/failed `transition_add_open` plus adapter driver with DC-24/25/26 triggers, silent bounded failure, rapid-add invalidation, disposal cleanup, and anti-draft-hijack guards.
- [ ] **Phase 11: 独立孤立 expanded 维护 API 与 UI 入口** - Definition A pre-registrable-protected orphan cleanup through a dedicated `Phase::Ready` API and footer entry reachable at 0 rows, leaving ordinary `remove` Locked ADR semantics untouched, plus IN-01 helper/version cleanup.
- [ ] **Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账** - BootedDirty / Web Phase 4 / HostPlatform evaluations, layered evidence-classed acceptance with explicit human-attendance boundary, and single-owner disposition/UAT/gate reconciliation.

## Phase Details

### Phase 6: 会话缓存、事件桥与焦点恢复技术债清理

**Goal**: The session cache, event bridge, and focus-restore tech debt from Phase 04 is cleared and the feature's hot files are extracted below their line budgets, so idle frames stop churning the Registry slot version/stamp and later UI-05/REG-10 state assertions are measurable.
**Depends on**: Phase 5
**Requirements**: DBT-02, DBT-03, DBT-04, DBT-05
**Hygiene / must-haves**: 04-WR-01 (verify on post-`261229-w80` tree and close `skipped` with Source citing `261229-w80`; no broad `session_stamp`, no `react.rs`/`shell/tabs/actions.rs` edits), 04-WR-02 (`form.created` sid from `data.form.sessionID` ignoring `""`/`global`; Activity child->root dirty; keep shutdown filter), 04-WR-03 (recency/epoch-ordered bounded eviction with caps + hysteresis), 04-WR-04 (read `tx.clock()`/`tx.input_waiting()`, remove stored focus clock/input fields, write slot only on `next != before`, zero-alloc Idle fast exit), 04-WR-05 (Phase 6 seam: reload only non-collapsed/expanded rows, reload-frame cancellation, `row_index` from loaded open keys; `open` switch completes in Phase 8), 04-WR-06 (remove unreachable synchronous guards/dead attempt fields; keep epoch + pre-group tombstone filtering), 04-IN-01 (attempt-binding `let _ = attempt` part; remaining helper/`version` cleanup is Phase 11), 04-IN-02 (shared pure mute mask helper for adapter + Story, truthful labels), 04-IN-03 (verify exact `session_elem_key == elem_key` with no `split(':')` remains and close `fixed`).
**Success Criteria** (what must be TRUE):
  1. `sessions.rs`, `state.rs`, `row_view.rs`, and `lib.rs` split their session-cache/focus responsibilities into new `session_cache.rs` (`RowLoad`/`ReloadState`/`SessionStore` plus recency caches) and `focus.rs` (focus-restore machine, wake key, and rendered-owner helpers), with every touched `.rs` file at or below the 760-line target (hard cap 800), `#![forbid(unsafe_code)]`, zero new dependencies, zero `#[allow(dead_code)]`, and feature clippy `-D warnings` clean.
  2. Idle or unchanged frames do not bump the `WORKSPACE_REGISTRY` slot version or `registry::stamp` and do not rebuild `sidebar-contents`; focus restore reads `tx.clock()`/`tx.input_waiting()` with no stored implicit clock/input fields, fast-exits non-session focus without allocations, and writes the slot only on a real state transition; `prepare(host, now)` receives `tx.clock()` rather than a poisoned constant (DBT-05, 04-WR-04).
  3. `form.created` resolves its session id from `data.form.sessionID` while ignoring empty/`global` sentinels; child-session activity/permission events dirty only the owning root row (no child rows listed, no `Deleted` on root, shutdown filter kept); the owning visible root row reflects current `input`/`working` status and clears per STAT priority in real time matching official tab/session status without a full sidebar rebuild (DBT-02, 04-WR-02).
  4. Bounded row/tombstone/directory caches evict in recency/epoch order (tombstones ~256; row index LRU with hysteresis; directory LRU protects expanded/requested rows) so a lexically smallest newly inserted key never self-evicts or resurrects deleted sessions; reconnect reloads only open/non-collapsed rows, collapsed rows stay collapsed with no hidden pre-fetch or stuck loading ghosts, load/dirty/cancel/in-flight sets stay paired, and unreachable synchronous guards plus dead attempt fields are removed while keeping live epoch values and pre-group tombstone filtering (DBT-03, DBT-04, 04-WR-03, 04-WR-05 seam, 04-WR-06).
  5. Adapter and Story share one pure mute-mask helper so Story `muted` observations genuinely exercise masking with truthful labels; `04-WR-01` is verified and closed `skipped` on the post-`261229-w80` tree, and `04-IN-03` verifies exact focus key equality with no `:` prefix parsing and closes `fixed`; build (`cargo build -p opencode-desktop`), feature clippy `-D warnings`, `pwsh scripts/web.ps1 -Check`, `pwsh scripts/guardrails.ps1` (14/14), and the manual read-only untracked `.rs` check pass; code-audit, Story dirty trace, and real-host synthetic evidence are recorded separately and human-attended items stay `pending (manual/human-attended)` (04-IN-02, 04-IN-03, 04-WR-01).
**Research flag**: Skip `--research-phase` — all rewrite sites and replacement logic are already line-verified; plan directly lists line-level replacements with clippy `-D warnings` verification.
**Plans**: 4/4 plans complete
- [x] 06-01-PLAN.md
- [x] 06-02-PLAN.md
- [x] 06-03-PLAN.md
- [x] 06-04-PLAN.md

### Phase 7: 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝

**Goal**: Scroll restoration becomes an explicit `ScrollState` enum with a pure `step` under the locked `DC-14` bound; the two-phase `after_stream` scheduler, exhaustive `DialogState` helpers, and candidate-clone `apply_change` seam are in place before any v1.1 feature mounts on them.
**Depends on**: Phase 6
**Requirements**: DBT-01
**Hygiene / must-haves**: 04-IN-04 and 03-IN-02 (explicit `ScrollState` enum + pure `step` conversion), 03-IN-03 (`DC-14` locked before `scroll.rs`: Option A bounded content-growth-aware retry becomes `fixed` only after real-host verification; Option B is `skipped`, never `fixed`); `03-IN-01` dated erratum/reference note may be added here, but its final closure/disposition belongs to Phase 12.
**Success Criteria** (what must be TRUE):
  1. `ScrollState`'s six bool/Cell fields are converted to an explicit `ScrollState`/phase enum with pure `step` returning effects; all existing scroll touchpoints (state init, `sync_scroll`, hydration, render/scroll observation, drain, actions, view mount/restore) use the state machine; programmatic/clamped/settling offsets never persist; `Direct`/`Momentum` user scroll or user input immediately cancels restoration and persists only the user offset (DBT-01, 04-IN-04, 03-IN-02).
  2. With `DC-14` Option A, after cold start/reload with saved `scrollTop > 0`, late content growth retries to the saved offset only within the bounded logical window (<= 2.0s / finite attempts, keyed wake only while in flight, `ScrollPos.max`/`source` aware), `420` restores once height suffices, `99999` stays byte-identical in storage, unchanged offsets write nothing, and writes coalesce <= 1/frame; if Option B is locked, the one-shot clamp protection remains and `03-IN-03` is recorded `skipped` instead of `fixed`; `03-IN-03` becomes `fixed` only after real-host verification.
  3. `workspace_registry.after_stream` is registered in `DERIVE_TIMELINE` with `.after_all(&["tick.stream", "jobs.poll"])`; `flush_loads` and `sync_spelling` run there, `focus::poll_focus_restore` keeps its existing `INGEST_HYDRATE` `poll` position, `prepare(host, now)` receives `tx.clock()`, and mode-off/scope-switch cancels all installed wakes and clears scroll inbox input; no `.after` edge points from any `INGEST_*` system back to `after_stream`.
  4. `DialogState` gains exhaustive helpers (scope, generation, return-focus, overlay ID or a single `close_info`) and `close_dialog_without_focus`, `cancel_dialog`, `close_stale_dialog`, and `clear_disabled_state` consume only those helpers; `apply_change`/`register_in` clone a candidate document and call `registry_mut()` once only when `changed`, while keeping `persists()`/`Phase` write gates; `apply_change`, `add_folder_in`, and `is_current` become `pub(crate)` for later phases.
  5. Story `Workspaces/Registry` appends variant `7` `("Scroll restore & retry", 7)` with deterministic scroll trace coverage while variants `0..6` stay byte-identical; build, feature clippy `-D warnings`, `pwsh scripts/web.ps1 -Check`, `pwsh scripts/guardrails.ps1` 14/14, and the manual untracked `.rs` check pass with all touched files <=760 target (<=800 hard); model/Story (`persists()==false`) and agent real-host synthetic `420`/`99999`/user-scroll observations are labeled separately and human confirmation stays `pending (manual/human-attended)`.
**Research flag**: Skip `--research-phase` — `ScrollPos`/`ScrollSource`, wake semantics, stage topology, and dialog helpers are source-verified; plan only confirms once (read-only) that `opencode_ui::scroller` forwards `ScrollPos.source`/`max`.
**Plans**: 4/4 plans complete
- [x] 07-01-PLAN.md
- [x] 07-02-PLAN.md
- [x] 07-03-PLAN.md
- [x] 07-04-PLAN.md

### Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句

**Goal**: REG-10 directory availability and all linked deferred clauses are delivered: read-only server file-list probing under the R-LOC transport, the single `open = expanded && !unavailable` predicate across every consumer, the unavailable-row UI/a11y/menu/drag/rename/remove and quick-new behaviors, reconnect probe-vs-reload separation, and a mandatory early real-host project/worktree full-row SHA + SSE gate before UI shipping.
**Depends on**: Phase 7
**Requirements**: AVL-01, AVL-02, AVL-03, AVL-04, AVL-05, AVL-06, AVL-07, AVL-08, AVL-09, AVL-10, AVL-11, AVL-12, AVL-13, AVL-14
**Hygiene / must-haves**: `DC-16` locked (quick-new disabled + localized reason tooltip/accessible description; server-unavailable reason via cached read-only health), `DC-17` (first probe on `Phase::Ready`; scope re-entry re-probes once), `04-WR-05` open switch completed (reconnect session reload only `open` rows; probe still covers all `visible` rows), `ScopeState` pre-`registrable` protection set kept for Phase 11, stale "without any availability probe" comments updated, and the early real-host gate is a hard pre-condition for batch 8B UI shipping.
**Success Criteria** (what must be TRUE):
  1. On a scope's first `Ready` load, reconnect, scope re-entry, and newly added/restored row, every visible row (collapsed included) is probed once read-only through the target server's `/api/fs/list` using R-LOC (fixed cached `L` resolved from `/api/debug/location`, explicit `location[directory]=L` plus exactly encoded absolute row path; never `location[directory]=row_dir`, `location=None`, bare `/api/location`, `list_server_dir`/`list_entries`, or shared/negative 404 cache reads or writes); K=4 resident background workers with bounded single-flight, stale scope/generation/batch-epoch/attempt/visibility results discarded, native work off the UI thread, fieldless error kinds with no URLs/paths/logs, zero Registry writes, no idle polling timer, and no incremental-event/fold/Show-more/Narrow-resize probing; only tagged 404 `FileNotFoundError` classifies `Unavailable`, all other outcomes stay conservative `Inconclusive` preserving prior known and re-probe on reconnect (AVL-01, AVL-02, AVL-03, AVL-04, AVL-06).
  2. Before the availability UI (batch 8B) ships, the isolated real-host gate passes on a fresh `RUNE_DIRS_ROOT` + scratch server DB with >=3 neutral non-project directories, a pre-archived official project row, and a server started from a never-booted non-project cwd: first-load/scope-switch/reconnect probes (including nonexistent path, file-as-directory, renamed/recreated directory, and paths with spaces/`&`/non-ASCII) leave `project` and `worktree` full-row canonical SHA-256 and row counts byte-identical, archived `time_archived` unchanged, zero attributable `project.updated` SSE, server session rows unchanged, and client Registry value/`updated_at` unchanged; any mismatch stops the UI availability ship and returns to transport correction (AVL-01, AVL-04).
  3. `open = expanded && !unavailable` is the single effective-open predicate across every consumer (render, `aria-expanded`, chevron, `focus_order`, nav/unread/reveal, stamp/expanded-row/time-row checks, rendered-session-owner, lazy-load/dirty/reload sets); an unavailable row keeps its position and title and shows localized `Folder unavailable`/`目录不可用` plus a non-color-only warning icon, tooltip, and accessible name/description; its header remains focusable/operable and click/Enter/Space does not expand, toggle/write `expanded`, or load sessions (no `.disabled`/`aria-disabled` breaking menu/drag/focus); availability flips never delete/rewrite persisted `expanded`, and a previously unavailable `expanded=true` row auto-reopens and renders when available again; rename/move on disk never auto-follows identity or deletes the row (AVL-05, AVL-07, AVL-08, AVL-09, AVL-10).
  4. An unavailable row retains More/right-click/`Shift+F10` menu, drag reorder (persisting only visible order), Rename, and Remove with normal dialog cancel semantics; unavailable rows do not fetch/reload session batches while open available rows lazy-load once and reconnect reloads sessions only for open rows (collapsed/unavailable stay collapsed), and incremental events never re-probe; quick-new is disabled on unavailable rows with localized reason tooltip/accessible description (server-unavailable reason via cached read-only health when applicable, no new polling) and activation does nothing, while available rows keep official quick-new; availability is memory-only per server scope and mode-off stops all probing with zero Registry reads/writes (AVL-11, AVL-12, AVL-13, AVL-14).
  5. `Workspaces/Registry` appends variant `8` `("Availability", 8)` with an interactive unavailable fixture (seeded unavailable + `expanded: true` proving `open=false` while `to_json` keeps `expanded: true`, menu/drag retained) and pure availability step trace (cap 4, prior preservation, stale attempt ignored, incremental zero-probe); en/zh keys are added; build, feature clippy `-D warnings`, `pwsh scripts/web.ps1 -Check`, `pwsh scripts/guardrails.ps1` 14/14, and the manual untracked `.rs` check pass within line budgets; early-gate and synthetic real-host evidence are labeled separately; `DC-16`/`DC-17` dispositions are recorded and human-attended visual/UIA rows stay `pending (manual/human-attended)` (AVL-14).
**Research flag**: Flag `--research-phase 8` (narrow, adapter field validation) — confirm `GET /api/debug/location` response shape/auth and non-empty cached `L` behavior on cold sidecar + standalone `opencode serve` (never fall back to `location=None`/`GET /api/location`); validate K=4 resident worker wake/zero-idle-poll details on native queue and wasm32 `spawn_local`; verify `probe_client` server matching for non-active `ServerKey` and `Server::is_local` behavior.
**Plans**: 9/9 plans complete (08-08 and 08-09 gap-closure plans pending)
**Wave 1**
- [x] 08-01-PLAN.md

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 08-02-PLAN.md

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 08-03-PLAN.md

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 08-04-PLAN.md

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 08-05-PLAN.md

**Wave 6** *(blocked on Wave 5 completion)*
- [x] 08-06-PLAN.md

**Wave 7** *(blocked on Wave 6 completion)*
- [x] 08-07-PLAN.md

**Wave 8** *(blocked on Wave 7 completion)*
- [x] 08-08-PLAN.md

**Wave 9** *(blocked on Wave 8 completion)*
- [x] 08-09-PLAN.md
**UI hint**: yes

### Phase 9: UI-05 会话水位线与 Show more

**Goal**: UI-05 session waterline is implemented with CR-02's `index < 50` attention/selection lift, the `Show more` +5/tail-show-all contract, memory-only per-scope state, and consistent slice/focus/navigation consumers, observable through Story variant 9 and real-host no-write checks.
**Depends on**: Phase 8
**Requirements**: WAT-01, WAT-02, WAT-03, WAT-04, WAT-05, WAT-06, WAT-07, WAT-08, WAT-09, WAT-10, WAT-11, WAT-12
**Hygiene / must-haves**: `DC-13` label `N = remaining_hidden = total - effective`; `DC-18` nav/unread/reveal only on rendered slice; `DC-19` Show more included in `focus_order` when rendered and terminal click focuses owning visible header; waterlines stored memory-only per scope in `ScopeState` (never in `to_json`/`PartialEq`); shared `is_session_selected` helper; Show more element key `registry-waterline-more:<dir_key>` (no `registry-row-` prefix); `seed_sessions_for_fixture` must use current `host.session_stamp`; all touched files <=760 target (<=800 hard).
**Success Criteria** (what must be TRUE):
  1. When an expanded available row has more than 5 loaded root sessions, exactly the first 5 render and a localized bottom `Show more` button shows the total hidden count `N = total - effective` using plural-safe en/zh keys; activating it reveals the next 5 (or all remaining when <=5 remain, then hides the button) with zero Registry storage writes and no collapse of already-visible rows; rows with <=5 sessions show no button, and no `Show less` control exists; rendering passes the shown slice to the existing `session_rows` markup path (WAT-01, WAT-02, WAT-03, WAT-04, WAT-05, DC-13).
  2. Attention/selection lift uses the whole loaded session slice (including unmounted sessions): a session whose resolved status is `working`, `approval`, or `input`, or which is currently selected (same predicate as row highlight), at 0-based index `< 50` lifts the row waterline to at least `index + 1`; index 49 lifts to 50 and index 50 does not; non-selected `unread`/`failed`/`idle` never lift; auto-lift never scrolls the viewport (WAT-06, WAT-07, WAT-08, CR-02).
  3. Waterline invariants hold: `effective = min(total, max(5, stored, required))`; while open it never decreases automatically on status/selection clearing or refresh; steady-state frames with `required <= current` perform zero waterline state mutations and zero storage writes; folding resets stored waterline in memory to `max(5, required_at_fold)` and reopening starts from that baseline without a bare-5 bounce; waterline is memory-only per server scope (no `waterline`/`watermark`/`revealed` key), resets on reload/restart/leaving mode/scope switch, and incremental session events never reset an already-raised waterline (WAT-09, WAT-10, WAT-11, DC-03).
  4. Waterline-hidden sessions are absent from `focus_order`, `nav_order`, `unread_uids`, and `reveal_uid` (unmounted keys return no-op/false); `Show more` is keyboard-focusable with a visible focus ring, localized accessible name/context description, participates in `focus_order` when rendered, keeps focus on non-terminal clicks, moves focus to the owning visible header on the terminal click, and uses an element key `registry-waterline-more:<dir_key>` without the `registry-row-` prefix (WAT-12, DC-18, DC-19, DC-03).
  5. Story `Workspaces/Registry` appends variant `9` `("Waterline", 9)` with a >=51 synthetic slice trace proving `index 49 -> 50`, `index 50 -> no lift`, selected vs non-selected status cases, fold baseline, monotonic/no-mutation, and document JSON with no waterline keys, plus a safe real-view preview; fixtures seed `Loaded` with the current `host.session_stamp`; existing variants `0..8` remain untouched; build/check/clippy/guardrails/web-Check/manual untracked check pass; real-host synthetic checks show Show-more/click/lift leave `value` and `updated_at` unchanged after settle while restart resets waterline and `expanded` persists; `index=50` is claimed only via Model/Story, never live; human visual/keyboard rows stay `pending (manual/human-attended)`.
**Research flag**: Skip `--research-phase` — formulas, state lifecycle, consumer line numbers, and the Story seed-stamp trap are already explicit; `DC-19` UI-SPEC detail locks once in plan.
**Plans**: 4/4 plans complete
**Wave 1**
- [x] 09-01-PLAN.md

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 09-02-PLAN.md

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 09-03-PLAN.md

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 09-04-PLAN.md
**UI hint**: yes

### Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver

**Goal**: UI-06 add-after-auto-open is governed by an explicit pure `transition_add_open` state machine and an edge driver with truthful readiness/open-outcome evidence, silent bounded failure, rapid-add invalidation, disposal cleanup, and anti-draft-hijack guards, observable through Story variant 10 and synthetic real-host flows.
**Depends on**: Phase 8, Phase 9
**Requirements**: AOP-01, AOP-02, AOP-03, AOP-04, AOP-05, AOP-06, AOP-07, AOP-08, AOP-09, AOP-10, AOP-11, AOP-12
**Hygiene / must-haves**: `DC-24` trigger = new Add (`AddedNew`) + Restore (`Restored`); `DC-25` duplicate visible Add silent reuse, no trigger/no write/no in-flight invalidation; `DC-26` `awaiting` waits for availability settle within shared 10s deadline; `DC-22` driver choice (Driver-A one-shot `session.list` per directory recommended, or Driver-B with documented newest-500 boundary); `DC-23` open-outcome derivation (Option A real dispatch acceptance `bool`/narrow try recommended, or bounded observation); `DC-09` user-intent `disposed` cancellation; `add_open.rs` is the only `add_*` module; `ADD_OPEN_WAKE_KEY`; `add_close("workspace_registry.close", ...)`; zero UI-06 Toast/dialog effects; no cold-start/hydration/`register()` trigger; Story `StageHeld` never proves prompt focus.
**Success Criteria** (what must be TRUE):
  1. `add_open.rs` defines pure `transition_add_open` over exactly four states `idle`, `awaiting` (with `attempt`/target), `opening` (with `attempt`), and `failed` (with `attempt`), handling only `registered`, `sessions.ready`, `watch.timed-out`, `opened`, `open.failed`, and `disposed` and returning explicit effects (`watch.start`/`watch.stop`/`open.recent`/`open.new` equivalents) with zero I/O, storage writes, timers, `Tx`, or open calls inside; inapplicable or stale-attempt events return unchanged state and empty effects; effects contain no Toast or Dialog variant (AOP-01, AOP-06, AOP-07, AOP-10).
  2. Only `AddedNew` and `Restored` (`changed==true`) registration outcomes start auto-open; duplicate visible add silently reuses with no UI-06 trigger, no `expanded` change, zero storage write, and no invalidation of an in-flight attempt; picker cancel, unregistrable path, and pre-hydration rejected registration never start; add/restore auto-expands and persists `expanded` in the single registration document write; restore preserves title/order/createdAt and clears `removedAt`; cold start, hydration completion, and model `register()` never auto-open; the 10s deadline starts at valid `registered` and does not reset; timeout or open failure transitions silently to `failed` with no error dialog/toast and the sidebar immediately usable (AOP-02, AOP-07, AOP-08, AOP-10, DC-24, DC-25).
  3. `awaiting` waits for genuinely ready session data for the current attempt (legit loaded-empty counts as ready; unloaded/requested/placeholder/stale-server does not; at least one settle frame, never same-poll `awaiting -> opening`) and, within the same 10s deadline, for the target availability probe to settle; confirmed `Unavailable` feeds `open.failed` silently without opening; available (or `Inconclusive` preserving prior available) proceeds; with sessions, opens `rows[0]` (activity-desc, id-asc) via official `open_session` using the raw session id without creating a server session or mutating Registry; with zero sessions, opens an official `open_draft_in` draft with composer focus (desktop non-touch; touch follows official policy) without a server session until first send (AOP-03, AOP-04, AOP-05, DC-26).
  4. Rapid consecutive adds invalidate prior `awaiting` or `opening` attempts (new attempt/deadline; late old events ignored; only the last add can open); matching `opened` returns to `idle` stopping resources; `disposed` from any state returns to `idle`, cancels timeout wakes, and prevents later opens across teardown, mode leave, scope switch, reconnect invalidation, and picker-cancel token isolation; user intent changes (route/tab switch, draft edit/takeover) cancel via `disposed` without stealing focus or changing the user's draft directory, dialogs/menus defer focus-stealing within the remaining deadline, and auto-open selection respects waterline lift and never targets an unavailable row while keeping persisted `expanded=true` (AOP-06, AOP-09, AOP-11, AOP-12, DC-09).
  5. The selected driver (`DC-22` Driver-A one-shot `session.list` per directory recommended, or Driver-B with the newest-500 boundary documented) and `DC-23` open-outcome derivation (Option A real dispatch acceptance with deterministic pre-check, or bounded observation) are implemented with truthful `opened`/`open.failed`; Story appends variant `10` `("Add auto-open", 10)` with deterministic state trace and a fixture add summary labeled `persists()==false`/`StageHeld` caveat; build/clippy/web-Check/guardrails/manual untracked check pass; real-host synthetic observations (recent session, draft focus, rapid add only-last, silent timeout or documented diagnostic hook) are labeled separately and human-attended focus/timeout rows stay `pending (manual/human-attended)`.
**Research flag**: Flag `--research-phase 10` (conditional, narrow) — only if the adapter driver bridge is unsure or Driver-A/Option B is chosen: confirm the user-draft-change baseline fact (`draft_has_content`/composer revision) visibility, Driver-A background per-directory fetch + `SessionInfo` shared status mapping with <10s timeout/`Send` thread handling, and (if Option B) `Route::Draft`/`active_session_id`/focus observation timing. If default `DC-22` Driver-A + `DC-23` Option A are fixed in the Wave 1 contract, mark skip.
**Plans**: 4 plans
**Wave 1**
- [ ] 10-01-PLAN.md

**Wave 2** *(blocked on Wave 1 completion)*
- [ ] 10-02-PLAN.md

**Wave 3** *(blocked on Wave 2 completion)*
- [ ] 10-03-PLAN.md

**Wave 4** *(blocked on Wave 3 completion)*
- [ ] 10-04-PLAN.md
**UI hint**: yes

### Phase 11: 独立孤立 expanded 维护 API 与 UI 入口

**Goal**: Independent orphan `expanded` maintenance ships as a dedicated feature API and footer entry reachable at 0 visible rows, using pre-`registrable` Definition A protection and a dedicated `Phase::Ready` single-write gate, leaving ordinary `remove` Locked ADR semantics byte-for-byte unchanged, with remaining IN-01 helpers cleaned up and observable through Story variant 11.
**Depends on**: Phase 7, Phase 10
**Requirements**: ORM-01, ORM-02, ORM-03, ORM-04, ORM-05, ORM-06, ORM-07, ORM-08, ORM-09
**Hygiene / must-haves**: `04-IN-01` remaining unused helpers/`version` cleanup after zero-caller `rg` (`with_scroll_top`, `entry_for_key`, `version` getter + private field while keeping JSON `"version"`, duplicate `project::is_visible_row`, meaningless binding); zero `#[allow(dead_code)]`; `DC-20` Definition A; `DC-21` zero-orphan entry visible disabled with localized reason; `model.rs` pure methods only, dedicated `Phase::Ready` API (never generic `apply_change`/`BootedDirty`, never `sync_scroll`), footer entry outside `visible.is_empty()` branch, `DialogState::MaintainExpanded` extends Phase 7 exhaustive helpers; `maintenance.rs` is a single-word module name with no `maintenance_*` siblings; all touched files <=760 target (<=800 hard).
**Success Criteria** (what must be TRUE):
  1. `model.rs` provides pure orphan count/removal methods implementing `DC-20` Definition A: protection is the union of pre-`registrable` raw `from_json`-valid record keys (including removed and cross-platform records) plus live `entries` keys; only `expanded` keys with no matching valid record are removed (including `""`/unmatched relative keys), while all `entries` fields, `removedAt`, `scrollTop`, `version`, and non-orphan keys stay byte-equivalent; 0 orphans returns `changed=false`/count 0; no ordinary `remove`/`remove_in`/`confirm_remove`/Remove flow invokes or merges maintenance, and Locked ADR `remove` keeps its exact first-valid-removal/own-key/no-op semantics (ORM-01, ORM-02, ORM-03, ORM-04, DC-01, DC-20).
  2. Maintenance runs only through a dedicated `Phase::Ready`-gated API: mode-off/not-current returns early; before `Ready` the entry is disabled with no `notReady` toast and zero mutation; 0 orphans returns before `registry_mut()` (zero slot bump); a single `registry_mut()` block rechecks `Ready`, calls orphan removal without `sync_scroll`, and writes real storage at most once only when `changed && Ready && persists()` to the active scope only; non-persistent/fixture hosts update in-memory state with zero real storage write; other scopes and mode-off remain untouched (ORM-05, ORM-06, DC-10).
  3. A persistent feature footer maintenance entry inside the Custom sidebar list area is reachable with 0 visible rows and with rows/collapsed/unavailable; it is keyboard-focusable/activatable with a visible focus ring, semantic role/label, and localized en/zh copy; with 0 orphans it remains visible and disabled with a localized "no orphaned keys" reason tooltip/accessible description; it is disabled whenever `Ready`/mode preconditions fail, shows count when orphans exist, and activation opens the confirmation dialog directly without Settings/official chrome or a row-only menu; from 0 orphans no interaction triggers a dialog or write (ORM-07, ORM-08, DC-11, DC-21).
  4. The confirmation dialog uses an official `DialogSize` preset and semantic tokens with en/zh copy stating N and that no workspace rows, folders, sessions, titles, order, or remove history are deleted; default focus lands on Cancel; Enter on default Cancel, Escape, outside-click, and Cancel close with zero data/key/storage change; Confirm performs the single cleanup write, closes, and moves focus to a sensible surviving visible target (exact trigger on Cancel/Escape); `DialogState::MaintainExpanded { scope, generation, return_focus }` extends the Phase 7 exhaustive helpers, and the overlay traps focus, cleans up on server switch/mode off, and has zero side effects when dismissed (ORM-09, DC-10).
  5. Story appends variant `11` `("Orphan maintenance", 11)` covering retained vs orphan keys, pre-`registrable` protection sample, byte-identical entries/scrollTop, second run `changed=false`, and ordinary `remove` no-op matrix with `persists()==false` label; `04-IN-01` remaining helpers/`version` getter+field are removed after zero-caller `rg` while JSON `"version"` remains; build, feature clippy `-D warnings` (zero `#[allow(dead_code)]`), `pwsh scripts/web.ps1 -Check`, `pwsh scripts/guardrails.ps1` 14/14, and the manual untracked `.rs` check pass within line budgets; Story and synthetic real-host observations are labeled separately and human UIA/dialog rows stay `pending (manual/human-attended)`.
**Research flag**: Skip `--research-phase` — pure model methods, `Phase::Ready` write gate, and modal/overlay/focus patterns follow the existing Rename/Remove implementations; prerequisite `DC-20` locked and Phase 7 helpers present.
**Plans**: TBD
**UI hint**: yes

### Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账

**Goal**: Three bounded evaluations (`BootedDirty`, Web Phase 4, `HostPlatform` DC-15 boundary with non-truncating write protection), layered evidence-classed acceptance with an explicit human-attendance boundary, and single-owner bookkeeping reconciliation close the v1.1 milestone truthfully without over-claiming any evidence class.
**Depends on**: Phase 6, Phase 7, Phase 8, Phase 9, Phase 10, Phase 11
**Requirements**: EVL-01, EVL-02, EVL-03, ACC-01, ACC-02, ACC-03, ACC-04, ACC-05, ACC-06
**Hygiene / must-haves**: single-owner sequential reconciliation of `04-REVIEW-DISPOSITION.md`, `03-REVIEW-DISPOSITION.md`, `04-UAT.md`, gate/HIST/debug docs (temp backup before edits; never rewrite historical claims); `03-IN-01` erratum/closure; final dispositions of `04-IN-01`, `03-IN-03`, `04-IN-04` only after code verification; A-1 row `superseded — removed by quick task 261229-w80`; active gate links corrected to `.planning/milestones/v1.0-phases/...` without touching `04-VERIFICATION.md` `covered_files`; unobserved human items remain `pending (manual/human-attended)` with gate `partial`/`human_needed`.
**Success Criteria** (what must be TRUE):
  1. Dated evaluation records with evidence-classed decisions/boundaries are delivered: `BootedDirty` (fixed pre-Ready behavior and exact observed model/Story or temporary `V11_TEMP_DIAGNOSTIC_HOOK` diagnostic-build real-host timing with hook removal, clean rebuild, and new SHA; redundant-write skip outcome recorded; Story never claimed for `BootedDirty`; SQL `updated_at` never alone proves zero write calls); Web Phase 4 on a freshly built current wasm/Web bundle with recorded mtime + SHA-256 covering exact-directory root filtering, status marks/tokens, 4-bucket relative time, incremental events, reconnect reload+probe, and per-scope `localStorage` keys, with browser observations labeled synthetic vs human-attended and boundary blockers documented, never substituting native results; `HostPlatform` DC-15 Option B document-only boundary with `platform_mismatch_entries` non-truncating write protection (`HostPlatform::current()`/`REG-02` unchanged, limitations/workarounds documented, `Path boundaries` Story unchanged, Web Windows-path/cross-OS gates marked `boundary-protected`/`blocked`, never claimed pass) (EVL-01, EVL-02, EVL-03).
  2. `ACC-01` holds: every requirement records its explicit evidence class with zero cross-class upgrades; from `packages/desktop`, `cargo build -p opencode-desktop`, feature clippy `-D warnings`, `pwsh scripts/web.ps1 -Check`, and `pwsh scripts/guardrails.ps1` (14/14) pass, plus the manual read-only untracked `.rs` check (line cap <=800, zero tests/test paths, zero `use crate::*`, forbid unsafe, folder-shape family) because `git add` remains forbidden; `requirement-v2.md`, `requirement.md`, and reference images are unmodified; no personal paths, real session IDs, credentials, or tailnet hostnames appear in code/Story/logs; scripts/screenshots/dumps stay in `<temp>` and are removed; `git diff --cached --name-only` is empty; the final clean binary is rebuilt, its SHA-256 recorded, and a native smoke run passes on it.
  3. Agent-observed real-host records (`ACC-05` agent part, labeled `Real-host — synthetic-attendance`) prove native SQLite full-exit/restart, Web `localStorage` reload within the documented boundary, and local + distinct non-local HTTP server scope isolation with per-scope key isolation, persisted `expanded` and orphan-cleanup survival, zero-change operations (0-orphan cleanup, repeat remove, duplicate add, unchanged rename, Remove Cancel, availability flip, waterline click/lift) leaving `value` byte-identical and `updated_at` unchanged after settle, pre-hydration seeds not overwritten, and mode-off zero Registry reads/writes with official Tabs/Sessions/Projects untouched; HIST-01..05 live regression observations are appended dated to `05-HIST-REGRESSION.md` without editing historical claims and official copy/revert implementation diffs remain empty (ACC-05).
  4. The human-attendance boundary is explicit: a complete human checklist is produced for `ACC-02` (HIST-01..05 live ON/OFF), `ACC-03` (themes/high-contrast/RTL-LTR/136-640pt widths/narrow/reduced-motion/visual), `ACC-04` (keyboard-only/UIA), and the `ACC-05` human sub-rows (Inbox removed-workspace reachability/deep link/re-add identity, non-blocking Toast for explicit user-action failure, rapid interleaved scope/mode/add/picker/probe stress, full official Tabs/Sessions/Projects manual regression); any item not actually observed by a human remains `[pending (manual/human-attended)]` with its gate `partial`/`human_needed`, never marked pass from Story, code audit, or synthetic/diagnostic runs; if a human session occurs, it is recorded with date, clean binary SHA-256, preset flags, `attendance: human-attended live`, and specific observation notes (ACC-02, ACC-03, ACC-04, ACC-05).
  5. Single-owner bookkeeping reconciliation is truthful and internally consistent: `04-REVIEW-DISPOSITION.md` and `03-REVIEW-DISPOSITION.md` use only `open`/`fixed`/`skipped`/`deferred` tokens with frontmatter counts matching table rows and verifiable Sources per closed row; `04-UAT.md` records G-04-4 closure via `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A-F with the synthetic-attendance caveat while Test 6/Web rows follow actual EVL outcomes (`blocked`/boundary, never all-pass); active gate links point to `.planning/milestones/v1.0-phases/...` without editing `04-VERIFICATION.md` `covered_files` or historical claims; the A-1 Open-tabs row is marked `superseded — removed by quick task 261229-w80`; `03-IN-01` erratum/reference drift and final dispositions of `04-IN-01`, `03-IN-03`, and `04-IN-04` are recorded only after their code is verified; historical SHAs/timestamps/observations remain verbatim, `.planning/milestones/` historical files are not rewritten, and a temp backup is taken before edits (ACC-06).
**Research flag**: Flag `--research-phase 12` (lightweight, scoped) — confirm existing server home/location/flavor sources if `HostPlatform` Option L is ever considered; verify current Web local vs non-local `ServerKey` serialized key forms in the switcher; read exact HIST revert route strings from `packages/server/src/handlers/session.ts` + `protocol/groups/session.ts` rather than guessing proxy paths.
**Plans**: TBD

## Cross-Phase Hard Guardrails (Phases 6-12)

- **Fixed append-only Story variant order**: `VARIANTS` indices `0..6` stay byte-identical; new variants append in the fixed order `7` Scroll ("Scroll restore & retry", Phase 7) -> `8` Availability (Phase 8) -> `9` Waterline (Phase 9) -> `10` Add auto-open (Phase 10) -> `11` Orphan maintenance (Phase 11). Reuse the single `"Workspaces/Registry"` Story path; new `KEYS` use only unused characters with a variant guard; new `thread_local!` values reset in `reset(s)`; helper functions live in `stories/shell/workspace_registry/v11.rs`; main Story <=720 lines, `v11.rs` <=520 lines.
- **`DialogState` exhaustive helpers before adding any variant**: Phase 7 generalizes `close_stale_dialog`, `close_dialog_without_focus`, `cancel_dialog`, and `clear_disabled_state` to exhaustive helpers (scope, generation, return focus, overlay ID) so Phase 11 only extends the exhaustive `match` arms; no new non-exhaustive `matches!` or `was_*` booleans.
- **Untracked `.rs` guard blindness (no `git add`)**: Because global `AGENTS.md` forbids `git add`/`git commit`, `guardrails.ps1` (`git ls-files`) misses new untracked `.rs` files. Every phase that adds a `.rs` file must also run the read-only manual untracked check from `PITFALLS.md:1396-1469` (raw line cap <=800, zero `#[test]`/`#[cfg(test)]`/test paths, zero `use crate::*;`, feature `lib.rs` `#![forbid(unsafe_code)]`, folder-shape family check) plus `rg` for test attributes and `std::time::Instant`/`SystemTime`, and confirm `git diff --cached --name-only` is empty; record its output under `Build/check` evidence.
- **Module naming and folder-shape**: Feature `src/` uses single-word names `waterline.rs`, `availability.rs`, `maintenance.rs`, `scroll.rs`, `focus.rs`; `add_open.rs` remains the only `add_*` file; `session_cache.rs` remains the only `session_*` file. Adapter uses `workspace/registry.rs` + `workspace/registry/probe.rs`; Story uses `stories/shell/workspace_registry.rs` + `stories/shell/workspace_registry/v11.rs`. Never add exceptions to `folder-shape-exceptions.txt`, `file-size-exceptions.txt`, or `arch-check-exceptions.txt`.
- **Line budgets and zero automated tests**: Every touched file targets <=760 lines and hard-caps at <=800 raw lines. Zero `#[test]`/`#[cfg(test)]`/test files/mocks under `packages/desktop`; verification is build, feature clippy `-D warnings`, `pwsh scripts/web.ps1 -Check`, `pwsh scripts/guardrails.ps1` (14/14), manual untracked check, Story/fixture observations, and real-host observations. No new dependencies, no new `App` fields, no edits to pinned Rune (`591bc516`), `packages/core`, Protocol, Server, Schema, TUI, `react.rs`, `shell/tabs/actions.rs`, or `incoming.rs`; default-off mode performs zero Registry reads/writes/probes.
- **StateSlots and write discipline**: Non-pixel bookkeeping lives in interior `RefCell`/local state without slot bumps; visible/document changes compare `next != current` and commit with a single `registry_mut()`; no per-frame `registry_mut()`; never use `try_get_mut_untracked` on a `Slot::new()` slot. `apply_change` clones candidate docs and only writes on real change. `persists()==false` fixtures never write real storage.
- **Evidence classes and human-attendance boundary**: Record `[Model/Story — persists()==false]`, `[Fixture/model — persists()==false]`, `[Build/check]`, `[Code audit]`, `[Real-host — synthetic-attendance]`, `[Real-host — diagnostic-build synthetic-attendance]`, and `[Real-host — human-attended]` separately with zero cross-class upgrades. `App::attended()` is a storage-write permission flag, never proof of human attendance. Any human-attended item not actually observed by a human remains `pending (manual/human-attended)` and its gate stays `partial`/`human_needed`.
- **No git mutations / no source edits in roadmap stage**: No `git add` or `git commit`; all artifacts stay in the working tree. Phase execution is strictly sequential (`6 -> 7 -> 8 -> 9 -> 10 -> 11 -> 12`), with per-phase waves split only across non-overlapping files and verification never concurrent with source edits.

## Research Flags

- **Phase 6**: Skip `--research-phase` — debt sites are line-verified.
- **Phase 7**: Skip `--research-phase` — `ScrollPos`/`ScrollSource`/stage rules are source-verified; one read-only `scroller` forwarding check.
- **Phase 8**: Flag narrow `--research-phase 8` — adapter field validation for `/api/debug/location` cached `L` availability/auth, K=4 worker wake mechanics, and `probe_client` server matching.
- **Phase 9**: Skip `--research-phase` — formulas, consumers, and Story seed-stamp trap are documented.
- **Phase 10**: Conditional narrow `--research-phase 10` — only if the adapter driver bridge (`DC-22` Driver-A / `DC-23` Option B) is not fixed in the Wave 1 interface contract.
- **Phase 11**: Skip `--research-phase` — model/write-gate/modal patterns follow existing Rename/Remove; `DC-20` locked and Phase 7 helpers required.
- **Phase 12**: Flag lightweight `--research-phase 12` — environment facts for HostPlatform sources, Web `ServerKey` forms, and exact HIST route strings.

## Progress

**Execution Order:**
Phases execute in numeric order: 6 -> 7 -> 8 -> 9 -> 10 -> 11 -> 12

| Phase | Milestone | Plans Complete | Status | Completed |
|-------|-----------|----------------|--------|-----------|
| 6. 会话缓存、事件桥与焦点恢复技术债清理 | v1.1 | 4/4 | Complete    | 2026-12-31 |
| 7. 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝 | v1.1 | 4/4 | Complete    | 2026-12-31 |
| 8. REG-10 可用性探针、row_open 统一与关联延期子句 | v1.1 | 9/9 | Complete    | 2027-01-01 |
| 9. UI-05 会话水位线与 Show more | v1.1 | 4/4 | Complete    | 2027-01-01 |
| 10. UI-06 添加后自动打开显式状态机与边缘 driver | v1.1 | 0/TBD | Not started | - |
| 11. 独立孤立 expanded 维护 API 与 UI 入口 | v1.1 | 0/TBD | Not started | - |
| 12. 有界评估、三类/多标签分层验收与单 owner 簿记对账 | v1.1 | 0/TBD | Not started | - |

## Backlog

### Phase 999.1: Follow-up — Phase 08 deferred UAT follow-up: Test 2 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 08 verification
**Source phase:** 08
**Deferred at:** 2027-01-01 during /gsd-verify-work 08 session completion
**Follow-ups:**
- [ ] Test 2: Human-attended visual/UIA acceptance (themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip) deferred by user (low UI requirements); covered by Phase 12 ACC-02..05 human-attended acceptance (deferred 2027-01-01)

### Phase 999.2: Follow-up — Phase 08 deferred UAT follow-up: Test 3 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 08 verification
**Source phase:** 08
**Deferred at:** 2027-01-01 during /gsd-verify-work 08 session completion
**Follow-ups:**
- [ ] Test 3: Optional real-host synthetic scenarios (cross-scope late LResolved discard, scope-keyed stale_l clear, empty-pending SingleRows idle) require an isolated proxy/inspect harness on the final binary; code-audit-only evidence recorded in 08-09 (deferred 2027-01-01)

### Phase 999.3: Follow-up — Phase 09 deferred UAT follow-up: Test 1 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 09 verification
**Source phase:** 09
**Deferred at:** 2027-01-01 during /gsd-verify-work 09 session completion
**Follow-ups:**
- [ ] Test 1: Human visual/keyboard Show more acceptance (focus ring, keyboard traversal, themes/RTL/reduced-motion, accessible description, non-terminal focus retention/scroll, focus text highlight); code fixes for 09-UI-REVIEW warnings applied but human visual/keyboard acceptance remains pending. Covered by Phase 12 ACC-02..05 human-attended acceptance. (deferred 2027-01-01)

### Phase 999.4: Follow-up — Phase 09 deferred UAT follow-up: Test 2 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 09 verification
**Source phase:** 09
**Deferred at:** 2027-01-01 during /gsd-verify-work 09 session completion
**Follow-ups:**
- [ ] Test 2: Real-host auto-lift zero-write observation requires live runtime attention/selection below the waterline; 09-04 recorded lift_real_host_not_observed. Owned by Phase 12 ACC-05. (deferred 2027-01-01)

### Phase 999.5: Follow-up — Phase 09 deferred UAT follow-up: Test 3 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 09 verification
**Source phase:** 09
**Deferred at:** 2027-01-01 during /gsd-verify-work 09 session completion
**Follow-ups:**
- [ ] Test 3: Fold/reopen waterline runtime reset observation requires human/real-host interaction; only pure fold_reset Story math and code audit exist. Covered by Phase 12 ACC-02..05 / ACC-05. (deferred 2027-01-01)

### Phase 999.6: Follow-up — Phase 09 deferred UAT follow-up: Test 4 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 09 verification
**Source phase:** 09
**Deferred at:** 2027-01-01 during /gsd-verify-work 09 session completion
**Follow-ups:**
- [ ] Test 4: Non-click Show more unmount focus recovery (WR-02) and remove/re-add waterline reset (WR-01) are unexercised interaction paths; covered by Phase 12 ACC-02..05. (deferred 2027-01-01)

## Archived Details

- Milestone roadmap: `.planning/milestones/v1.0-ROADMAP.md`
- Milestone requirements: `.planning/milestones/v1.0-REQUIREMENTS.md`
- Milestone audit: `.planning/milestones/v1.0-MILESTONE-AUDIT.md` (status: tech_debt; non-blocking advisories/deferred items recorded)
- Deferred v2 scope and acknowledged items: `.planning/STATE.md` Deferred Items and archived requirements.
