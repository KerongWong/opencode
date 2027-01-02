---
phase: 04
review: 04-REVIEW.md
titles: json
findings:
  - id: WR-01
    severity: warning
    disposition: skipped
    title: "折叠状态下 Registry 的 Open tabs 标题不响应 `session.renamed` 事件"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "`form.created` 活动事件映射不可达（空 `sid` 被提前丢弃），且非 root 子会话事件也不命中行索引"
  - id: WR-03
    severity: warning
    disposition: fixed
    title: "有界会话缓存的淘汰策略按字典序而非时间，可丢弃最近 tombstone/活跃映射并触发重载抖动"
  - id: WR-04
    severity: warning
    disposition: fixed
    title: "`poll_focus_restore` 每帧无条件 `registry_mut()` 导致 stamp 每帧变化、整个 Registry 侧栏每帧重建"
  - id: WR-05
    severity: warning
    disposition: fixed
    title: "重连触发的 `flush_loads` reload 分支给所有可见目录（含折叠行）发请求并缓存，绕过懒加载与折叠取消守卫"
  - id: WR-06
    severity: warning
    disposition: fixed
    title: "Impossible-state guard — 同步 `flush_loads` 中的异步回复守卫永不可达"
  - id: IN-01
    severity: info
    disposition: fixed
    title: "`project::is_visible_row` 未被使用且过滤条件在 `group_for_directories` 重复实现；`sessions.rs` 存在无意义绑定"
  - id: IN-02
    severity: info
    disposition: fixed
    title: "Story 中 \"muted\" 场景并未实际观察 mute 屏蔽，证据标签夸大覆盖范围"
  - id: IN-04
    severity: info
    disposition: fixed
    title: "`ScrollState` 仍是布尔/单元组合的隐式状态机，本轮继续增加 `restore_ignore` 而未按项目规则收敛"
  - id: IN-03
    severity: info
    disposition: fixed
    title: "`restore_focus` 用字符串前缀匹配目录 key，含 `:` 的 POSIX 目录名会命中错误工作区"
open: 0
fixed: 9
skipped: 1
deferred: 0
total: 10
recorded: 2026-12-28T16:43:29.329Z
---

# Phase 04: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-01 | warning | skipped | quick task 261229-w80 removed the A-1 strip (.planning/quick/261229-w80-remove-a-1-open-tabs-strip-from-custom-s/261229-w80-SUMMARY.md:10-30; view.rs:3 notes no flat open-tabs strip); 06-04 code audit finds no rendered `OpenTabInfo.title` consumer (view.rs:62-66 snapshot filtered by server, only `tab.active`/`tab.directory` used at view.rs:78-81 for `has_active`, row_view.rs:57-59 uses `tab.active`/`tab.kind`/`tab.tab_id` for `selected`; `rg` `tab\.title` over feature src exit 1; view.rs:100 `entry.title` is workspace entry title); session titles come from `SessionStore` `sessions_for` (view.rs:114, row_view.rs:63 `session.title`) refreshed under gated `session_stamp` only when expanded (workspace/registry.rs:82,110-112, no broad `session_stamp`); `react.rs` and `shell/tabs/actions.rs` unchanged (empty git diff working tree, cached, 407d76668e..HEAD and 0fc62d3586) |
| WR-02 | warning | fixed | 06-03 adapter bridge (`workspace/registry.rs`): mode-off early return (:164-167), `form.created` `data["form"]["sessionID"]` fallback and empty/`"global"` ignore (:168-175), shutdown filter and Activity-only `s.root_of(sid).to_owned()` (:219-223), `Deleted` id-only (:202), `is_registry_activity_event` list (:230), `on_reconnected` mode guard (:257-260), no child rows in `row_index` (`project.rs:36`, `sessions.rs:463` `group_for_directories` root grouping, `session_cache.rs:300-302` directory `row_index` entries); Story (`persists() == false`) `Session event dirty trace` shows `activity root (dirty owning root row): true` and `activity child (not indexed): false` (`workspace_registry.rs:531`); 06-04 `[Real-host — synthetic-attendance]` macOS native binary SHA-256 `8eafa71157ae472af3ffa1263b013e76d47a59adda32a80e3578e53f809323db` on OS-uncovered foreground window (`occluded: false`, `overlappers_above: []`, zero app input): child form on `ses_p6_form_child` (SSE `form.created` `data.sessionID` absent, `data.form.sessionID` child) set owning root row label `"P6 Form Root (needs input)"` in 28.74 ms from POST start (25.61 ms post-response) with 14x14 icon color `#f2cf76ff` (HELP on `p.warning`, `status.rs:103`) in 16x16 slot and unchanged row path/rect, `DELETE` cancel cleared to `"P6 Form Root"` in 14.35 ms (13.11 ms post-response) and server form state pending to cancelled (list 1 to 0); root reply parity passed (41.74 ms post-response to input, 21.92 ms from reply start to clear); child parent known via live `session.created` (startup index is `parentID=null`); synthetic only, human visual/status remains `pending (manual/human-attended)`; after 06 code-review fixes (adapter event bridge untouched), rebuilt binary SHA-256 `26fed1f4c6baee7f3a49a6a02f4152693adb891d573b103037db487ffaef7558` re-verified headless Story trace unchanged |
| WR-03 | warning | fixed | `session_cache.rs` ordered eviction and convergence: oldest-epoch tombstone eviction with epoch then id tie-break (`trim_tombstones` :254-269, `MAX_TOMBSTONES` 256 at :15, `epoch` bumped in `apply_deleted` :404-405), seq LRU `row_index` eviction with 64 hysteresis (`INDEX_LRU_HYSTERESIS` at :17, `trim_row_index` :275-290 target `MAX_SESSION_INDEX - INDEX_LRU_HYSTERESIS` at :279, `touch_row_index` updates only already-indexed ids at :152-159, `index_session` :293-306, cap at :14), protected/`Requested`-excluding directory LRU eviction with 32 hysteresis (`evictable_directory_count` filter :209-216, `directory_trim_needed` :218-220, `trim_directory_entries` :226 with target `MAX_DIRECTORY_ENTRIES - DIRECTORY_LRU_HYSTERESIS` = 224 at :230 and candidate filter :235 over the exact same non-protected non-`Requested` set so count drops to 224 < 256 — review `CR-01` convergence fix in `06-REVIEW-FIX.iter2.md`, no perpetual slot bump); `reindex_directories` :313 preserves retained `seq` and assigns new `seq` in ascending `activity` order at :338-340 so newest active sessions are not evicted first (review `WR-02` fix); full protected sets passed at `sessions.rs:89-104,122` and `:389,414,418` (review `WR-03` fix); `cancel_request` restores non-empty `Requested` to `Loaded` without dirty re-insert (:190-202); no `keys().next()` and no `next_attempt` in `session_cache.rs` (`rg` exit 1) |
| WR-04 | warning | fixed | `focus.rs` uses logical `now`/`tx.clock()` and `tx.input_waiting()` (`poll_focus_restore` `now` param :331-335 and `tx.input_waiting()` :354, `row_focus_lost` `tx.clock()` and `tx.input_waiting()` :435-436); stored `focus_clock`/`focus_user_input` fields removed (`state.rs` `ScopeState` :59-67 holds only `focus_restore` at :66 and init :86, re-export at :13; literal tokens absent from `state.rs`); single guarded `registry_mut` only when `next != before` (poll `focus.rs:411-421` and row_focus_lost `:481-485`; `rg` `registry_mut(` over `focus.rs` matches only :412 and :482); zero-allocation `Idle` non-session-focus fast exit before `clone` (:343-349); lazy `visible_directory_keys` and gated owner scans (:357-390), acted-only `apply_focus_effect` (:303-326); `poll` runs `poll_focus_restore` on real frame `tx` every tick (`lib.rs:374-377`), while `prepare(host, now)` keeps signature and runs only focus-free `poll_host_steps` on `Tx::default()` (`lib.rs:457-461`, avoiding dropped focus/wake effects on throwaway `Tx` — review `WR-01` fix in `06-REVIEW-FIX.iter2.md`); adapter passes real clock `s.clock()` (`workspace/registry.rs:47-50`) |
| WR-05 | warning | fixed | `sessions.rs` reload seam: reload requests only `expanded` rows (`for key in &expanded` `request_row` at :388-390 inside reload block :384-392 after `store.row_index.clear()` at :387, `needs_work` includes reload `Pending` at :332); reload frames run collapsed `Requested` cancellation in the same `needs_work` block (collapsed filter and `cancel_request` at :393-404); `row_index` rebuilt from applied expanded rendered rows via `reindex_directories(&applied_keys, &grouped)` at :491-492 (`applied_keys` restricted to expanded `Requested` rows at :469-489; `session_cache.rs` `reindex_directories` :313 retains rendered rows with preserved `seq` at :328-331 and assigns new `seq` by ascending `activity` at :338-345 — review `WR-02` fix replacing uncapped `snapshot_index` loop); Phase 8 completes the open/`row_open` switch |
| WR-06 | warning | fixed | Sync-only contract comment updated (`sessions.rs:288-291`, synchronous `host.session_rows` at :446 with no post-fetch reply guards); dead post-fetch sync guards and duplicate per-row tombstone re-filter removed (no `fetch_epoch`/`scope_generation`/`attempt` in `sessions.rs`); `RowLoad::Requested` `attempt`/`next_attempt` fields and `let _ = attempt` removed (`Requested` carries only `stamp`/`rows` at `session_cache.rs:25-28` with `{ rows, .. }` match at :39; `rg` `let _ = attempt` in `sessions.rs` exit 1); pre-group `tombstone_ids` filter retained (`sessions.rs:447-461` before `group_for_directories` at :463); `epoch` preserved (`session_cache.rs:67`, bumped in `apply_deleted` at :404) |
| IN-01 | info | fixed | 06-01 removed the `attempt` binding and `Requested.attempt`/`next_attempt` fields (`sessions.rs` has no `let _ = attempt` by `rg` exit 1; `session_cache.rs` `Requested` carries only `stamp`/`rows`); Phase 11 cleanup removed unused `with_scroll_top`, the `version` getter and private `version` field (JSON `"version": DOCUMENT_VERSION` retained in `model.rs:188`) and the duplicate `project::is_visible_row` after scoped zero-caller `rg` exit 1; zero `#[allow(dead_code)]` by `rg` exit 1; feature clippy `-D warnings` clean on the unchanged 12-05 final-source manifest (29/29 OK); verification transcript and reconciliation evidence recorded in `12-RECONCILIATION.md` (Code and closure verification) |
| IN-02 | info | fixed | Shared pure `RegistryStatusCandidates::project(..., muted)` masks only `failed`/`unread` (`status.rs:43-58` with `failed && !muted` at :52 and `unread && !muted` at :56, `approval`/`input`/`working` passthrough) and is used by adapter `session_rows` (`workspace/registry.rs:442-444` with official preference lookup `muted` at :423) and Story scenarios (`stories/shell/workspace_registry.rs:574,578,582`); Story labels and note describe the real helper (:573-583, :645) and candidate label at :510 is `Candidate document (in-memory, persists() == false)` (no `Persisted value`); 06-04 headless Story observed masked failed+unread -> `Idle (none)`, preserved approval -> `Approval (awaiting approval)`, preserved working -> `Working (working)` |
| IN-04 | info | fixed | ScrollPhase (scroll.rs:21), ScrollState (scroll.rs:41), pure scroll_step (scroll.rs:100) and state.rs pub(crate) scroll: RefCell<ScrollState> (state.rs:46) replace six Cell fields across all eight touchpoints on machine; p04-code-audit: OK, clippy -D warnings zero diagnostics; Story variant 7 pure trace [Model/Story — persists()==false] (persists() == false); final-binary [Real-host — synthetic-attendance] A/B/C pass on binary SHA-256 3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059 per DBT-01 real-host rule; Phase 12 ACC-06 final single-owner audit and human-attended items pending (manual/human-attended). |
| IN-03 | info | fixed | 06-04 code audit: `focus.rs` `rendered_session_owner` matches via `session_elem_matches` (`focus.rs:251-271` call at :265; helper :275-286 strips `registry-row-session:`, exact `dir_key`, single `:`, then exact `rest == session.id` at :285, colon-containing `dir_key` safe); no `split(':')`/`split_once(':')` anywhere in feature `src` (`rg` exit 1); `restored_target` keeps exact `key == dir_key` (:71-80 at :73); same semantics as 04-02 `session_elem_key == elem_key` (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
