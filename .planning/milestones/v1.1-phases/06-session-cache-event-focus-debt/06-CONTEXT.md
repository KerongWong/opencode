# Phase 6: 会话缓存、事件桥与焦点恢复技术债清理 - Context

**Gathered:** 2026-12-30
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 6 delivers the v1.1 technical-debt cleanup required before any new v1.1 feature mounts: extract `SessionStore`/`RowLoad`/`ReloadState` into `session_cache.rs` and the focus-restore machine/helpers into `focus.rs`, eliminate per-frame `WORKSPACE_REGISTRY` slot bumping from `poll_focus_restore` (WR-04), fix `form.created`/child-activity routing (WR-02), replace lexical cache eviction with ordered eviction (WR-03), finish the WR-05 reload-scope seam, remove unreachable sync guards (WR-06), add the shared mute-mask Story/adaptor helper (IN-02), verify/close `04-WR-01` (moot after `261229-w80`) and `04-IN-03` (exact key equality already in `04-02`), and remove the meaningless `attempt` binding/field portion of IN-01. No user-facing new feature ships in this phase; tree remains default-off isolated and all files stay within the 760 target / 800 hard cap.

</domain>

<decisions>
## Implementation Decisions

### 模块边界与抽取
- 新建 `session_cache.rs` 承载 `RowLoad`/`ReloadState`/`SessionStore` 与 recency 缓存；`sessions.rs` 保留 `SessionEvent`/增量事件/`flush_loads` 等编排并用 `pub(crate) use` 重导出 `SessionStore` 保持路径稳定
- 新建 `focus.rs` 承载 `SessionFocusRestore` 及其纯转换、`SESSION_FOCUS_WAKE_KEY`、`rendered_session_owner`、`poll_focus_restore`/`row_focus_lost` 相关逻辑；`row_view.rs` 保留 session row markup 与高亮/选中判断，`is_session_selected` 共享抽取留待 Phase 9
- 模块命名遵守 folder-shape：`session_cache.rs` 是唯一 `session_*.rs`；不创建 `state_*`/`view_*`/`model_*` 兄弟文件；不新增例外清单条目

### 去 stamp 抖动（WR-04 / DBT-05）
- 删除 `ScopeState`/焦点状态中存储的 `focus_clock`/`focus_user_input` 隐式字段；在 `poll_focus_restore` 内直接从 `tx.clock()`/`tx.input_waiting()` 读取
- `poll_focus_restore` 与 `row_focus_lost` 仅在状态确实变化（`next != before`）时调用一次 `registry_mut()`；`Idle` 且焦点不在 `registry-row-session:` 时零分配快退
- 消除每帧对 `rendered_session_owner` 的重复扫描与 `format!` 分配（仅在需要确认当前焦点/追踪行归属时计算）；`apply_focus_effect` 返回真实是否执行动作
- 保持 `poll_focus_restore` 在 `INGEST_HYDRATE` 的既有位置与 `.on_focus_change` 提交时丢失追踪（04-02 已验证）；`prepare(host, now)` 使用真实逻辑时钟而非 `0.0`

### 有界缓存淘汰（WR-03 / WR-06 / WR-05 seam）
- tombstone 按最旧 epoch 淘汰（保留既有 256 上限）；row index 与目录 entries 缓存按 recency/seq 顺序淘汰并保留既有容量/hysteresis；队列清空/扩缩使用 `shrink_to` 滞后
- `flush_loads` 的 reload 分支只请求非折叠（Phase 6 用 `expanded` 接缝，后续 Phase 8 切到 `row_open`/`open_keys`）行，reload 帧同样执行折叠 `Requested` 取消；retain 域保持 `visible_set`，dirty/load/cancel 域与 `open_keys` 精确配对
- `flush_loads` 移除不可达的异步回复守卫、重复逐行 tombstone 过滤与 `RowLoad::Requested` 的 `attempt`/`next_attempt` 死字段；保留 `epoch`、pre-group `tombstone_ids` 过滤与已删会话不复活行为，更新同步 host 快照契约注释

### 事件桥与状态口径（WR-02 / IN-02）
- 适配器 `on_session_event` 增加 mode-off 早退；`form.created` 当 `sid` 为空时从 `data["form"]["sessionID"]` 取 id 并忽略 `""`/`"global"`；保留 `is_shutdown_interrupt` 过滤
- 仅 `Activity` 臂把子会话 sid 通过 `App::root_of` 映射到父 root 标脏（不向 `row_index` 增子行、不把 `Deleted` 映射到 root）
- `status.rs` 提供共享纯 mute-mask helper（如 `RegistryStatusCandidates::project(..., muted)`，`!muted` 仅作用于 failed/unread），适配器投影与 Story 共用；Story 的 muted 场景标签/说明改为精确描述实际观察

### 核对关闭与清理边界
- `04-WR-01`：在 post-`261229-w80` 当前树核验没有渲染元素消费 `OpenTabInfo.title`、会话标题经 `SessionStore`/`session_stamp` 刷新后，以 `skipped` 关闭并注明 `261229-w80`；不修改 `react.rs`/`shell/tabs/actions.rs`，不恢复宽泛 `session_stamp`
- `04-IN-03`：核验 `rendered_session_owner` 使用 `session_elem_key == elem_key` 精确相等且无 `split(':')` 前缀解析后以 `fixed` 关闭
- `04-IN-01`：本阶段只移除 `sessions.rs` 的 `let _ = attempt` 绑定与死 `Requested.attempt` 字段；`with_scroll_top`/`entry_for_key`/`version`/`project::is_visible_row` 留到 Phase 11/12 在功能落地后全仓 `rg` 零调用再删，避免误删 Phase 11 孤立维护可能使用的 `entry_for_key`
- 不新增任何 `#[test]`/`#[cfg(test)]`/测试文件/mock；关闭 disposition 行时同步更新 YAML、表行与 frontmatter 计数（仅允许 `open`/`fixed`/`skipped`/`deferred` token），历史正文不改写

### Decided autonomously
- [模块边界] Q: "session/focus 抽取到哪里？" → Selected: "新建 session_cache.rs 与 focus.rs，row_view.rs 仅留 session row markup" — 纯 crate 内私有重构，可逆成本低
- [去 stamp 抖动] Q: "如何满足 WR-04 零每帧 bump？" → Selected: "删除 focus_clock/focus_user_input 存储字段，从 tx.clock()/tx.input_waiting() 现读，仅 next != before 写回一次，Idle 非 session 焦点零分配快退" — 局部签名/实现调整，行为由既有焦点恢复矩阵守护
- [缓存淘汰] Q: "有界缓存如何淘汰？" → Selected: "tombstone 按 oldest epoch；row index/目录缓存按 recency/seq + 既有 cap 与 hysteresis" — 内部数据结构替换，JSON/UI 契约不变
- [事件映射] Q: "form.created 与子会话活动怎么归属？" → Selected: "form.created 从 data.form.sessionID 取值并忽略空/global；仅 Activity 经 root_of 标脏父 root；保留 shutdown 过滤；mode-off 早退" — 适配器映射，可由 Story dirty trace 与真机状态观察验证
- [WR-01/IN-03] Q: "已过时/已修复项怎么处理？" → Selected: "当前树只读核验后分别以 skipped 与 fixed 关闭 disposition，不动 react.rs/shell/tabs 且不扩宽 session_stamp" — 仅记录与只读核验，可随时重开复核
- [未使用 helper] Q: "现在删还是稍后删？" → Selected: "仅移除 attempt 绑定与死字段；其余 helper 留到功能落地后零调用再删" — 后续 rg/clippy 兜底，避免误删未来使用者
- [IN-02 Story] Q: "如何让 muted 场景不夸大？" → Selected: "status.rs 共享纯 mute-mask helper 供适配器与 Story 共用并修正标签" — 纯函数与 Story 文本调整，无持久数据影响
- [验证/Git] Q: "验证方式与 Git 操作？" → Selected: "零新增自动化测试；build/clippy/guardrails/web-Check + 手工 untracked .rs 检查 + Story/真机 synthetic 证据；全程不执行 git add/commit" — 无仓库历史副作用，可重复验证

### the agent's Discretion
None — all decisions above are either fixed by locked requirements/research or autonomously decided reversible technical choices.

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `features/workspace-registry/src/sessions.rs`（789 行，仅 11 行余量）：`RowLoad`/`ReloadState`/`SessionStore`、`SessionEvent`、`flush_loads`
- `features/workspace-registry/src/state.rs`（717 行）：`SessionFocusRestore`/`session_focus_step`、`ScopeState`、`Phase`、`DialogState`、`MenuState`
- `features/workspace-registry/src/row_view.rs`（312 行）：`session_rows`、`rendered_session_owner`、`poll_focus_restore`、`row_focus_lost`、`is_session_selected` 语义
- `apps/desktop/src/workspace/registry.rs`（553 行）：`WorkspaceRegistryHost` 实现、`on_session_event`、`stamp`、`session_rows` 状态投影
- `features/workspace-registry/src/status.rs`（95 行）：`RegistryStatusCandidates`/`resolve`，P2 官方状态源
- `apps/desktop/src/stories/shell/workspace_registry.rs`（633 行）：`Workspaces/Registry` 既有 variants 0..6、muted 场景标签
- `crates/opencode-kernel/src/slots.rs`：`Slot::new()`/`get`/`get_mut` 版本语义（每次 `get_mut` bump）

### Established Patterns
- 显式状态机 `enum` + 纯 `step(&mut State, Event) -> Effects`，调用方执行 `Tx`/host 副作用
- 有界缓存使用固定 cap + `shrink_to` 滞后，避免每帧分配
- 事件钩子 `session_event`/`session_reconnected`/`on_reconnected` 为通知式，官方状态机不改
- 证据分类：Story `persists() == false`、Build/check、Code audit、Real-host synthetic-attendance 分离；`packages/desktop` 禁止任何自动化测试

### Integration Points
- `sessions.rs` ↔ `state.rs`（`State::sessions_for`/`flush_loads` 调用）、`lib.rs` poll 编排、`view.rs`/`row_view.rs` 渲染读取
- `apps/desktop/src/workspace/registry.rs` `on_session_event` 钩子来自 `session/events/react.rs`
- `status.rs` 投影被适配器 `session_rows` 与 Story `status_time_observations` 共用
- 改动仅涉 feature crate `src/`、适配器 `workspace/registry.rs`、Story 文件与 `.planning` 闭环记录；`react.rs`/`incoming.rs`/`shell/tabs/actions.rs` 零编辑

</code_context>

<specifics>
## Specific Ideas

- 遵循 `.planning/research/SUMMARY.md` Phase 6 的精确行号与契约（含 WR-04 零分配/单写回、WR-03 epoch/seq、WR-06 保留 live tombstone 过滤、WR-02 `root_of` 仅用于 Activity）
- Story 文案中 `"Persisted value"` 在触及 Story 时改为 `"Candidate document (in-memory, persists() == false)"` 以保持证据诚实
- 每个新增未跟踪 `.rs` 文件必须额外跑手工只读守卫检查（800 行、零测试属性、folder-shape、无 `use crate::*`）

</specifics>

<deferred>
## Deferred Ideas

- `is_session_selected` 共享 helper 抽取 → Phase 9（UI-05 水位线）
- `with_scroll_top`/`entry_for_key`/`version`/`project::is_visible_row` 清理 → Phase 11/12（功能落地后零调用再删）
- 其余 UI 功能（REG-10、UI-05、UI-06、孤立维护）严格留给后续 Phase 8–11

</deferred>
