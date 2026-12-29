---
phase: 04-session-projection-status-relative-time
reviewed: 2026-12-28T16:42:00Z
depth: standard
files_reviewed: 14
files_reviewed_list:
  - packages/desktop/apps/desktop/src/session/events/incoming.rs
  - packages/desktop/apps/desktop/src/session/events/mod.rs
  - packages/desktop/apps/desktop/src/session/events/react.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/project.rs
  - packages/desktop/features/workspace-registry/src/row_view.rs
  - packages/desktop/features/workspace-registry/src/sessions.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/status.rs
  - packages/desktop/features/workspace-registry/src/view.rs
findings:
  critical: 0
  warning: 6
  info: 3
  total: 9
  necessity: 1
status: issues_found
---

# Phase 04: Code Review Report

**Reviewed:** 2026-12-28T16:42:00Z
**Depth:** standard
**Files Reviewed:** 14
**Status:** issues_found

## Summary

本轮以 `11d1d1d36aca8db4bc85f3e1e68f6e335cb9d176` 为基准，审查了清单中的 14 个文件当前磁盘状态：包含已提交的 04-01（会话投影 / 状态 / 相对时间）以及**尚未提交的 04-02 焦点恢复改动**（`state.rs`、`lib.rs`、`row_view.rs`）。未修改任何源文件，未新增/运行任何自动化测试。

总体评估：Phase 4 的核心投影规则（根会话 / 非归档 / 活动 server / 精确归一化目录、`activity desc, id asc`、50 行上限）、状态优先级 `failed > approval > input > working > unread > idle`、语义 token 图标映射、四档相对时间与未来时间钳制、状态槽占位与 `a11y_hidden()`、空行非交互、以及 04-02 的显式 `SessionFocusRestore` 状态机（不再用字符串前缀匹配目录键，上一轮 IN-03 已实质解决）均按 UI-SPEC 实现，未发现 Critical（安全 / 崩溃 / 数据丢失）缺陷。

但存在 **6 条 Warning**，其中 1 条为 04-02 新引入的响应式缓存回归，1 条为 04-01 的懒加载/重连一致性缺陷，1 条为可证明的 necessity（同步宿主下永不可达的异步回复守卫），另 3 条为此前开放且仍可复现的缺陷；以及 3 条 Info（死代码/重复过滤、Story muted 证据标签、`ScrollState` 隐式状态机 carryover）。

**04-02 重点关注（新发现）**：`poll_focus_restore` 在 `poll` 的每一帧都无条件调用两次 `host.registry_mut()`，而 `WORKSPACE_REGISTRY` 是普通 `Slot::new()`（tracked），`StateSlots::get_mut` 每次都会 bump 版本；`registry::stamp` 又把该 slot 版本作为 `sidebar-contents` 区域输入哈希的一部分。结果是 **Registry 模式启用期间 stamp 每帧都变，整个侧栏区域每帧强制重建**，直接违背本轮"折叠时不重建 / 窄 stamp / 零无关 Tracked invalidations"的目标。详见 WR-04。

关于 necessity：已阅读 `C:/Users/theso/.config/opencode/gsd-core/references/necessity-review.md`，本轮记录 1 条 necessity（WR-06）。

## Narrative Findings (AI reviewer)

## Warnings

### WR-01: 折叠状态下 Registry 的 Open tabs 标题不响应 `session.renamed` 事件

**File:** `packages/desktop/apps/desktop/src/workspace/registry.rs:71-113`（相关：`packages/desktop/apps/desktop/src/session/events/mod.rs:392-397`、`packages/desktop/apps/desktop/src/session/events/react.rs:545-548`）
**Issue:** 仍可复现。`registry::stamp` 现在仅在 `expanded == true` 时哈希 `session_stamp(s, server)`（`workspace/registry.rs:109-111`）；当所有可见工作区行折叠时，stamp 只哈希 `s.tabs` 等外层输入，不读取/哈希 `s.sessions`。但 `open_tabs_snapshot`（`workspace/registry.rs:462-502`）为会话 tab 提供标题时优先使用 `s.session_untracked(&tab.id).title`（untracked 读取）。SSE `session.renamed` 在 `apply_event_shared` 里只通过 `write_session_meta_at` 改 `s.sessions` 并置 `done.renamed = true`（`events/mod.rs:392-397`），`react_with` 仅在 `done.project || done.renamed` 时让 search 失效（`react.rs:545-548`），并未像 `session.moved` 分支（`react.rs:401-403`）那样调用 `note_tab_titles()`；若对应工作区行未加载过，`registry::on_session_event` 的 `row_index` 也未命中，不会 bump slot 版本。结果：`sidebar-contents` 的输入哈希不变，折叠状态下的 Registry "Open tabs" 继续显示旧标题，直到其他输入变化（例如路由切换或下一次 `Incoming::Info` 才走 `note_tab_titles`）。
**Fix:** 最小修复是在 `react_with` 的 `session.renamed` / `done.renamed` 路径同步 tab 标题，让已始终参与外层 stamp 的 `tabs` 版本变化：
```rust
// apps/desktop/src/session/events/react.rs（react_with，处理 done.renamed 处）
if done.renamed {
    self.note_tab_titles();
}
```
或把 Open tabs 标题摘要（而非完整 `session_stamp`）无条件并入 `registry::stamp`；不建议恢复无条件 `session_stamp`，以免折叠侧栏重新订阅全部 session 源。

### WR-02: `form.created` 活动事件映射不可达（空 `sid` 被提前丢弃），且非 root 子会话事件也不命中行索引

**File:** `packages/desktop/apps/desktop/src/workspace/registry.rs:163-166,209-214`（根因：`packages/desktop/apps/desktop/src/session/events/mod.rs:232`、`packages/schema/src/form.ts:173`；子会话：`packages/desktop/features/workspace-registry/src/sessions.rs:724-730`）
**Issue:** 仍可复现。官方 `form.created` 事件 schema 是 `{ form: Info }`，`sessionID` 位于 `data["form"]["sessionID"]`（`packages/schema/src/form.ts:173` → `Info.sessionID:131`），顶层没有 `sessionID`。`StreamEvent.session_id` 由 `events/mod.rs:232` 取 `data["sessionID"]` 得到空串，`registry::on_session_event` 开头的 `if sid.is_empty() { return false; }`（`workspace/registry.rs:164-166`）直接返回，`:209-214` 的 `is_registry_activity_event` 中 `"form.created"` 映射永远不可达。类似地，`flush_loads` 构建 `snapshot_index` 时跳过 `parent_id.is_some()`（`sessions.rs:724-730`），因此子会话的 `permission.asked` / `execution.*` / inbox 等 Activity 事件也不会通过行索引标脏父 root 行。当前可见影响被宽泛的 `session_stamp`（含 `pending`/`requests`/`running`/`sessions` 版本）整批重载掩盖，但这意味着所宣称的增量事件路径是死代码；一旦收窄 stamp 或改为纯增量刷新，form 输入状态与子会话活动将无法实时反映。
**Fix:** 在适配器内按事件类型解析真实 sid，而不是仅信任 `StreamEvent.session_id`：
```rust
// workspace/registry.rs::on_session_event 开头
let sid = if sid.is_empty() && ty == "form.created" {
    data["form"]["sessionID"].as_str().unwrap_or("")
} else {
    sid
};
if sid.is_empty() {
    return false;
}
```
对子会话活动事件，可把 `is_registry_activity_event` 的 `sid` 解析为其 root（`let root = s.root_of(sid)`），使 `row_index` 能命中可见 root 行；或在 `SessionStore` 维护 child→root 目录键索引。

### WR-03: 有界会话缓存的淘汰策略按字典序而非时间，可丢弃最近 tombstone/活跃映射并触发重载抖动

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:230-259`
**Issue:** 仍可复现，且存在比上一轮更直接的失败模式。`trim_directory_entries`（`:230-237`）、`trim_tombstones`（`:239-246`）与 `index_session`（`:252-258`）都在超过上限（256/256/4096）时删除 `BTreeMap` 中**字典序最小**的 key（分别是目录路径、`session.id`、`session_id`），与插入/删除时间无关。具体后果：
- 若新 `request_row` 的目录键在 256 个条目中字典序最小，插入后立刻被 `trim_directory_entries` 淘汰；该可见展开行因此在下一帧 `flush_loads` 又被判定缺失并重新请求，形成**每帧 fetch→evict 的自激循环**，该目录永远不显示会话；
- 刚删除且 ID 字典序靠前的会话 tombstone 可能被立刻淘汰，而旧 tombstone 滞留，削弱 "stale response 不得复活已删除项" 的守卫；
- 活跃会话的 `session_id -> dir_key` 映射可在高会话数（>4096）下被随机淘汰，使其 rename/delete/activity 增量事件被静默忽略；
- >256 个可见工作区时会话行内容反复闪现/重载。
**Fix:** 改为按插入/活跃时间淘汰而非按键：tombstones 用 `VecDeque<String>`（或 `BTreeMap<u64, String>` 以 `epoch` 为键），`row_index`/`entries` 给条目增加单调序号/最近访问时间，淘汰最小序号项；同时在 `request_row` 后不要把刚请求的 key 作为淘汰对象。保持上限常量、`epoch`/`attempt` 语义不变。注意 `sessions.rs` 已 789 行（硬上限 800），修复时需把辅助数据结构移到新子模块或压缩现有行。

### WR-04: `poll_focus_restore` 每帧无条件 `registry_mut()` 导致 stamp 每帧变化、整个 Registry 侧栏每帧重建

**File:** `packages/desktop/features/workspace-registry/src/row_view.rs:205-256`（调用：`packages/desktop/features/workspace-registry/src/lib.rs:446`；stamp 与区域输入：`packages/desktop/apps/desktop/src/workspace/registry.rs:71-113`、`packages/desktop/apps/desktop/src/shell/view/sidebar.rs:290,322`；slot 语义：`packages/desktop/crates/opencode-kernel/src/slots.rs:331-336,532-538`）
**Issue:** 04-02 新引入的响应式回归。`WORKSPACE_REGISTRY` 用 `Slot::new()` 声明（`workspace/registry.rs:26`），是 tracked-mut slot；`StateSlots::get_mut` 每次调用都会通过 `require_mut` → `value_mut_touch()` bump 该 `Tracked` cell 的版本。`poll_focus_restore` 被 `poll` 以 `INGEST_HYDRATE` 每帧调度（`workspace/registry.rs:547-551`），且**无论当前 `SessionFocusRestore` 是否 `Idle`、是否有行持有焦点**，都会：
1. 在 `row_view.rs:217` 无条件 `host.registry_mut()` 并把 `focus_clock = now`、`focus_user_input = user_input` 写入（`:220-221`）；
2. 在 `row_view.rs:252` 再次无条件 `host.registry_mut()` 写回同一份 `restore`（即便状态与值都未变）。

`registry::stamp` 始终哈希 `s.kernel.slots.version(&WORKSPACE_REGISTRY)`（`workspace/registry.rs:85-86`），而 `sidebar_sessions_stamp` 将 `registry::stamp` 作为 `sidebar-contents` 区域输入（`sidebar.rs:290,322`）。因此 Registry 模式开启时，该版本**每帧递增**，stamp 每帧都变，`sidebar-contents` 的缓存边界每帧必然 miss，整块 Registry 侧栏被每帧重建——直接违背 `workspace/registry.rs:67-70` 注释宣称的"compact reactive stamp ... keep the region cached"以及项目"零无关 Tracked invalidations / 窄 stamp"的硬性 guardrail。即使窗口停在空闲帧，只要 `poll` 执行就会触发；折叠状态同样受害（stamp 外层无条件哈希 slot 版本）。
**Fix:** 不要在稳态 poll 中触碰 tracked slot。建议任一实现：
- 把 `focus_clock`、`focus_user_input` 改为 `Cell<f64>` / `Cell<bool>`（`ScopeState` 内），通过共享 `&State` 读取/写入（不 bump slot 版本），并只在状态机真正发生转移时（`next != current` 或需要写回 focus/wake effect）才用一次性 `registry_mut()` 写入 `focus_restore`；或
- 该 slot 改用 `Slot::new_untracked_mut()`，为 poll 路径提供 `try_get_mut_untracked` 访问（`StateSlots` 已提供），只在显式 UI 动作需要通知订阅者时才调用 tracked `touch()`/`get_mut()`。

同时在 `poll_focus_restore` 开头用共享引用先判断：`Idle` 且 `tx.focused()` 不落在任何渲染中的会话行时可直接更新不透明的 clock 后返回 `false`，避免任何 slot mutation。修复后应确认空闲/折叠帧内 `registry::stamp` 不再变化。

### WR-05: 重连触发的 `flush_loads` reload 分支给所有可见目录（含折叠行）发请求并缓存，绕过懒加载与折叠取消守卫

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:638-645`（相关：`:577-614`、`:647-658`、`:679-694`、`:745-777`）
**Issue:** `session_reconnected` 将 `store.reload = ReloadState::Pending`；下一帧 `flush_loads` 的 reload 分支写的是：
```rust
for key in &visible {
    store.request_row(key);
}
```
`visible` 是文档中所有可见工作区目录键（含折叠行），而 `expanded` 才是当前展开行集合。于是重连后：
- 折叠工作区也会被 `request_row`，并在同一调用中被 `request_attempts` 收集、`host.session_rows` 全量抓取、写入 `RowLoad::Loaded` 与 `row_index`（`sessions.rs:688-777`），绕过 `needs_work` 中"折叠行的 `Requested` 必须取消"的守卫（`:594-597`、`:647-658`）；
- 一次重连会为至多 256 个折叠工作区（`MAX_DIRECTORY_ENTRIES`）各缓存最多 50 条 `RegistrySession`（含 String 克隆），并让隐藏目录的会话进入 `row_index`，之后折叠目录的 `session_event` 也会返回 `true` 触发无意义的 redraw；
- 与 UI-SPEC "折叠行不保持活跃轮询、不发起额外请求 / 折叠行与不可见侧栏不消耗额外轮询"及本文件懒加载设计不一致。
**Fix:** reload 分支只请求当前展开目录：
```rust
for key in &visible {
    if expanded.contains(key) {
        store.request_row(key);
    }
}
```
或直接遍历 `expanded`（同时保留 `store.row_index.clear()` 与 `dirty.clear()`）。清理 `row_index` 后仅由实际加载的展开目录重建索引即可。并补一条守卫（或复用 `expanded` 集合）避免后续再次从折叠目录写入 `row_index`。

### WR-06: Impossible-state guard — 同步 `flush_loads` 中的异步回复守卫永不可达

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:548,679-705,737-752`（宿主签名：`packages/desktop/features/workspace-registry/src/host.rs:118`；唯一实现：`packages/desktop/apps/desktop/src/workspace/registry.rs:393-435`）
**Category:** necessity
**Issue:** `flush_loads` 文件头注释自称 "The host snapshot is synchronous today; the guards keep an async reply path safe."，但在当前技术栈中该被守卫的状态**不可能出现**：`WorkspaceRegistryHost::session_rows(&self, &ServerKey) -> Vec<RegistrySession>` 是同步、纯 `&self` 读接口，`App` 实现仅遍历 `Tracked::untracked(&self.sessions)`、`recent_page` 与 `marks_snapshot()` 的只读数据，内部不会回调 feature、不会 `await`、不会修改 `WORKSPACE_REGISTRY`（`State` 无公开可变 API 能在此访问）。`flush_loads` 在捕获 `request_attempts`/`fetch_epoch`（`:679-694`）之后唯一执行的宿主调用是 `let rows = host.session_rows(&server);`（`:699`），在它之前/之后没有任何 `Tx`/回调/线程交错；单线程 Rune UI 中 `registry_enabled`、`active_scope`、`active_server`、`scope_state.generation`、`store.server`、`store.epoch` 与各 `attempt` 均不可能在 `:699` 与 `:700-705`/`:737-752` 之间变化。因此 `:700-705`、`:737-743`、`:746-752` 的检查分支及为它们维护的 `attempt`/`epoch` 状态在今天的全部宿主（含 Story）上永远为假，属于 impossible-state guard（不是防御性纵深，因为不存在信任边界或并发层）。
**Fix:** 如果近期不打算把 `session_rows` 改成异步接口，删除这些获取后的回复守卫以及仅为其服务的 `attempt`/`epoch` 比较（tombstone 仍需 epoch 可保留）；改为在函数注释中记录"同步宿主，若将来改为异步必须恢复 scope/generation/epoch/attempt 校验"。若保留，请在 phase 记录中明确其属于为未来异步接口预留的死保护，而不是当前正确性所需。注意 `sessions.rs` 接近 800 行上限。

## Info

### IN-01: `project::is_visible_row` 未被使用且过滤条件在 `group_for_directories` 重复实现；`sessions.rs` 存在无意义绑定

**File:** `packages/desktop/features/workspace-registry/src/project.rs:15-21,28-43`、`packages/desktop/features/workspace-registry/src/sessions.rs:196-210`
**Issue:** 仍可复现（carryover）。`is_visible_row` 为 `pub fn` 但仓库内零调用；`group_for_directories` 在 `project.rs:36` 重复写了 `row.server != *active_server || row.parent_id.is_some() || row.archived`（与 `is_visible_row:17-19` 条件相同但忽略 `directory_key` 空检查，由 `:40` 补齐），两处未来容易漂移。另 `sessions.rs:196-209` 的 `RowLoad::Requested` 分支用 `let _ = attempt;` 忽略已绑定字段。
**Fix:** 删除未使用的 `is_visible_row` 或让 `group_for_directories` 调用它（并保留 `directories.contains` 判断）；把该分支模式改为 `RowLoad::Requested { .. }` 并删除 `let _ = attempt;`。

### IN-02: Story 中 "muted" 场景并未实际观察 mute 屏蔽，证据标签夸大覆盖范围

**File:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs:520-531,592-595`
**Issue:** 仍可复现（carryover）。`status_time_observations` 的 "muted: failed + unread masked" 只是 `RegistryStatusCandidates::new(false,false,false,false,false)`（与 idle 完全相同）；"muted: approval preserved"/"muted: working preserved" 也只是普通 Approval/Working 候选集。Story 从未经过 `workspace/registry.rs:407-419` 中 `preferences::muted` 掩码产生的投影路径，不能作为 muted 语义的模型/Story 证据。
**Fix:** 将场景改名/加说明为 candidate-level only（明确 mute 屏蔽只发生在适配器层，Story 不执行），或在 Story 内提供一个不依赖真实存储的投影辅助并展示其输出；否则不应以 "muted: ..." 命名这些仅等价于全 false 的候选集。

### IN-04: `ScrollState` 仍是布尔/单元组合的隐式状态机，本轮继续增加 `restore_ignore` 而未按项目规则收敛

**File:** `packages/desktop/features/workspace-registry/src/state.rs:40-55,572-617`、`packages/desktop/features/workspace-registry/src/lib.rs:129-140,196-259`
**Issue:** 仍存在（carryover，原编号 IN-04）。`saved/observed/restore_pending/restore_issued/restore_armed/restore_ignore` 六个 `Cell` 字段通过组合表达滚动恢复状态，本轮 `lib.rs`/`state.rs` 继续修改 `hydrate_scope`、`drain_scroll`、`note_rendered`、`take_scroll_restore`，非法组合空间进一步扩大，与 `packages/desktop/AGENTS.md` 的 "No encoded state" / "Touched code: convert implicit state machine" 规则不一致。当前路径守卫未观察到新的行为回归，属非阻塞技术债。
**Fix:** 在允许结构性整理时收敛为显式 `enum ScrollRestore { Idle, Pending { saved: f64 }, Issued { saved: f64, ignored: Option<f64> }, ... }` 加 `step`/返回效果；若本轮不处理，应在 phase 记录中明确其为 non-blocking carryover，避免继续叠加独立 `Cell`。

---

_Reviewed: 2026-12-28T16:42:00Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
