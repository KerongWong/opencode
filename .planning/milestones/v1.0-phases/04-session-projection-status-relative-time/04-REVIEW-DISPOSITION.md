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
    disposition: open
    title: "`project::is_visible_row` 未被使用且过滤条件在 `group_for_directories` 重复实现；`sessions.rs` 存在无意义绑定"
  - id: IN-02
    severity: info
    disposition: fixed
    title: "Story 中 \"muted\" 场景并未实际观察 mute 屏蔽，证据标签夸大覆盖范围"
  - id: IN-04
    severity: info
    disposition: open
    title: "`ScrollState` 仍是布尔/单元组合的隐式状态机，本轮继续增加 `restore_ignore` 而未按项目规则收敛"
  - id: IN-03
    severity: info
    disposition: fixed
    title: "`restore_focus` 用字符串前缀匹配目录 key，含 `:` 的 POSIX 目录名会命中错误工作区"
open: 2
fixed: 7
skipped: 1
deferred: 0
total: 10
recorded: 2026-12-28T16:43:29.329Z
---

# Phase 04: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-01 | warning | skipped | quick task 261229-w80 removed the A-1 open-tabs strip; 06-04 code audit finds no rendered `OpenTabInfo.title` consumer (only `tab.active`/`tab.directory` in view.rs:78-81 and row_view.rs:57-59; titles come from session rows at row_view.rs:63 and entry.title at view.rs:100); session titles refresh via SessionStore and gated session_stamp for expanded rows (workspace/registry.rs:82,110-112); react.rs and shell/tabs/actions.rs unchanged |
| WR-02 | warning | fixed | 06-03 adapter bridge: mode-off early return (workspace/registry.rs:164-167), form.created data.form.sessionID fallback and empty/global ignore (:168-175), shutdown filter and Activity root_of(sid).to_owned() (:219-223), Deleted id-only (:202), is_registry_activity_event list (:230-253), no child rows (project.rs:36; sessions.rs:448); 06-04 Story Session event dirty trace shows activity root dirty true and child unindexed false; Real-host synthetic-attendance 06-04 observed child form -> root row P6 Form Root (needs input) plus one warning-colored 14pt status icon (#cb9f34ff; code audit HELP glyph) in 178.8 ms and cancel clears in 166.0 ms (binary SHA-256 f7fb1893c2f79653544e3fe380221eb63df3fca81fa4d9409a6c5fdaac9e78d6, synthetic only; human visual/status remains pending) |
| WR-03 | warning | fixed | session_cache.rs ordered eviction: oldest-epoch tombstone eviction with epoch tie-break (trim_tombstones :264-281), seq LRU row_index eviction with 64 hysteresis (:285-301), protected/Requested directory LRU eviction with 32 hysteresis (:224-260), cancel_request restores non-empty Requested to Loaded without dirty re-insert (:188-202); no keys().next() and no next_attempt |
| WR-04 | warning | fixed | focus.rs reads logical now/tx.clock() and tx.input_waiting() (poll :331-354; row_focus_lost :435-436), stored focus_clock/focus_user_input fields removed (state.rs keeps only focus_restore at :66,86), single guarded registry_mut only when next != before (focus.rs:411-422 and :481-485), zero-allocation Idle fast exit (:343-349), lazy visible keys and one owner scan (:357-395), acted-only apply_focus_effect (:303-326), prepare(host, now) forwards s.clock() (lib.rs:450; workspace/registry.rs:48-49) |
| WR-05 | warning | fixed | 06-01 sessions.rs reload requests only expanded keys (for key in &expanded :367-375), clears row_index before reload (:370), reload frames run collapsed Requested cancellation (:376-387), row_index rebuilt from applied expanded keys with snapshot_index (:446-455, :484-492); Phase 8 completes the open/row_open switch |
| WR-06 | warning | fixed | sync-only contract comment updated (sessions.rs:271-275); dead post-fetch async guards and duplicate per-row tombstone re-filter removed (no fetch_epoch/scope_generation/attempt); pre-group tombstone_ids filter retained (:430-445); epoch retained (session_cache.rs:67,366); RowLoad::Requested no longer carries attempt/next_attempt (session_cache.rs:23-36) |
| IN-01 | info | open | 06-01 removed the attempt binding and Requested.attempt/next_attempt fields (sessions.rs; session_cache.rs:23-36); remaining with_scroll_top/entry_for_key/version (model.rs:171,177,214) and project::is_visible_row (project.rs:16) cleanup is deferred to Phase 11/12 after feature landing |
| IN-02 | info | fixed | shared pure RegistryStatusCandidates::project(..., muted) masks only failed/unread (status.rs:43-59) and is used by adapter session_rows (workspace/registry.rs:442-444) and Story scenarios (stories/shell/workspace_registry.rs:574,578,582); Story muted projection labels/note now describe the real helper (:573-645) and 06-04 Story observation shows masked/preserved outputs |
| IN-04 | info | open | Phase 7 explicit ScrollState machine work owns this carryover |
| IN-03 | info | fixed | 06-04 code audit: focus.rs rendered_session_owner matches through session_elem_matches with exact full session element key comparison rest == session.id (:275-286; strips registry-row-session: then exact dir_key then ':'); no split(':')/split_once(':') in feature src; restored_target keeps exact key == dir_key (:71-74); same semantics as 04-02 session_elem_key == elem_key (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
