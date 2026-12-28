---
phase: 04-session-projection-status-relative-time
reviewed: 2026-12-28T05:55:29Z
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
  warning: 3
  info: 4
  total: 7
  necessity: 0
status: issues_found
---

# Phase 04: Code Review Report

**Reviewed:** 2026-12-28T05:55:29Z
**Depth:** standard
**Files Reviewed:** 14
**Status:** issues_found

## Summary

本轮以 `11d1d1d36a..HEAD` 为基准，逐一审查了 Phase 4 计划 `04-01` 涉及的 14 个源文件（包含 checkpoint `458f6ffd8e` 中的 Phase 4 基线，以及 `c1a8fdcc74`、`fd06ccdae1`、`df2ffc21e6` 三个后续提交），并跨文件核对了官方 session/status 事件协议（`packages/schema/src/{form,session-event,permission,session-status-event}.ts`）、官方 `App::marks_snapshot`/`root_of`/`note_tab_titles` 语义、Rune 的 `a11y_hidden` 子树裁剪与 `append_control_description` 行为、i18n en/zh 键、以及 `opencode-kernel` 的 `StateSlots::get_mut` 版本语义。未修改任何源文件，未添加任何自动化测试。

总体评估：核心投影与显隐语义大体符合计划与 UI-SPEC——feature 侧按 `active server / root / non-archived / exact directory_key` 过滤并按 `activity desc, id asc` 截断 50，严格状态优先级 `failed > approval > input > working > unread > idle`，相对时间四档与 future clamp 正确，`Working` 环在 `reduced_motion() || settled_software()` 下走静态路径，状态槽在行视图带 `a11y_hidden()`，session 行为 `role=button` 且 `append_control_description(age)` 可访问，空行保持非交互；adapter 仅做只读投影，未在源码中发现崩溃、注入、凭据或数据丢失类 Critical 问题。

但本轮发现 **3 条 Warning**，均属于可复现的行为/健壮性缺陷：

1. 条件化后的 `registry::stamp` 在没有任何展开行时完全不哈希 `s.sessions`，而 SSE `session.renamed` 路径又不会调用 `note_tab_titles()` 同步 `s.tabs` 版本，导致折叠状态下 Registry "Open tabs" 中会话标题在收到重命名事件后保持陈旧，直到其他 stamp 输入变化。
2. 适配器将 `form.created` 列入活动事件，但官方 schema 中 `sessionID` 嵌套在 `data.form.sessionID`，`StreamEvent.session_id` 从顶层 `data["sessionID"]` 取值得到空串，`on_session_event` 的 `if sid.is_empty() { return false; }` 使该映射永远不可达（当前仅靠宽泛的 `session_stamp` 重载掩盖可见影响）。
3. `SessionStore` 的 `trim_tombstones`、`trim_directory_entries`、`index_session` 都按 `BTreeMap` 键的字典序淘汰最小键，而非淘汰最旧条目；超过上限时会随机丢弃最近删除的 tombstone、活跃会话映射或可见目录缓存，削弱 stale-response 防护并可能在 >256 个可见工作区时造成反复重载。

另记录了 4 条 Info（死代码/重复过滤、Story "muted" 证据并不能实际观察 mute 屏蔽、focus 恢复的字符串前缀在含 `:` 的 POSIX 目录名上存在歧义、以及 `ScrollState` 隐式布尔状态机 carryover 在本轮继续扩张）。所有 Warning 都已给出最小、局部化的修复建议；修复时注意 `sessions.rs` 当前 789 行，距离 800 行硬上限只剩 11 行。

## Narrative Findings (AI reviewer)

## Warnings

### WR-01: 折叠状态下 Registry 的 Open tabs 标题不响应 `session.renamed` 事件

**File:** `packages/desktop/apps/desktop/src/workspace/registry.rs:81-82,106-111`（相关：`packages/desktop/apps/desktop/src/session/events/mod.rs:392-397`、`packages/desktop/apps/desktop/src/session/events/react.rs:401-403`）
**Issue:** `registry::stamp` 现在只在 `expanded == true` 时才哈希 `session_stamp(s, server)`；当所有工作区行折叠时，`stamp` 只哈希 `s.tabs` 版本，不读取/哈希 `s.sessions`。但 `open_tabs_snapshot`（`workspace/registry.rs:475-492`）给 session tab 的标题优先取自 `s.session_untracked(&tab.id).title`（未跟踪读取）。官方在 `apply_event_shared` 处理 SSE `session.renamed` 时只执行 `write_session_meta_at` 改 `s.sessions` 标题并置 `done.renamed = true`（`events/mod.rs:392-397`），`react_with` 只在 `done.project || done.renamed` 时让 search 失效，并没有像 `session.moved` 分支（`react.rs:401-403`）那样调用 `self.note_tab_titles()`，因此 `s.tabs` 版本不变；同时若对应工作区从未加载过，`row_index` 未命中使 `registry::on_session_event` 也不 bump `WORKSPACE_REGISTRY` slot 版本。结果：sidebar 缓存边界（`shell/view/sidebar.rs:290,322`）认为 stamp 未变而跳过重建，Registry Open tabs 条继续显示旧标题；同窗口 `Incoming::Info` 路径因 `visible_meta` 调用 `note_tab_titles()` 反而能更新，表现为只有 SSE rename 路径陈旧。
**Fix:** 最小修复是在 `react_with` 的 `session.renamed`（或 `done.renamed`）路径调用 `self.note_tab_titles();`，让 `sync_tab_titles` 把新标题写入 `s.tabs` 并 bump `Tracked::version(&s.tabs)`，从而命中已始终哈希的 `tabs` 版本：
```rust
// apps/desktop/src/session/events/react.rs（react_with）
if done.renamed {
    self.note_tab_titles();
}
```
或者把 Open tabs 标题摘要（而非完整 `session_stamp`）无条件并入 `registry::stamp`；但不建议恢复无条件 `session_stamp`，以免违背“折叠时不订阅 session 源”的目标。修复后应检查 `note_tab_titles` 在 `session.renamed` 事件窗口中的调用是否会影响 Tab 自身的标题同步（当前 `sync_tab_titles` 仅变更时 bump，成本受控）。

### WR-02: `form.created` 活动事件映射不可达（空 `sid` 被提前丢弃），且非 root 子会话事件也不命中行索引

**File:** `packages/desktop/apps/desktop/src/workspace/registry.rs:163-166,209-214,231-235`（根因参考：`packages/desktop/apps/desktop/src/session/events/mod.rs:232`、`packages/schema/src/form.ts:173`）
**Issue:** 官方 `form.created` schema 是 `{ form: Info }`，`sessionID` 在 `data["form"]["sessionID"]`（`form.ts:131,136,173`），顶层没有 `sessionID`。`events/mod.rs:232` 构造 `StreamEvent.session_id` 时取 `data["sessionID"].as_str().unwrap_or("")`，因此 `react_with` 传给 `registry::on_session_event` 的 `sid` 为空串；适配器开头 `if sid.is_empty() { return false; }`（`workspace/registry.rs:164-166`）直接返回，`:231-235` 的 `"form.created"` 分支永远不会到达。后果：form 出现时的 `input` 状态候选不会通过增量事件路径标脏/刷新对应行（`react_with` 仍因 `done.status` 返回变更，且当前展开行会因 `session_stamp` 包含 `requests/pending` 版本变化被整批重载，因此可见状态通常被掩盖；但该事件映射本身是死代码，且一旦未来收窄 `session_stamp` 或改为纯增量刷新，form 输入状态将无法实时更新）。同类问题还存在于子会话（subagent）的 `permission.asked` / `execution.*` 等事件：`row_index` 只索引 root 行（`sessions.rs:722-731` 跳过 `parent_id.is_some()`），子会话 ID 的 Activity 不会标脏父 root 行，只能靠粗粒度 `session_stamp` 重载。
**Fix:** 在适配器内用事件自身的有效 session id，而不是仅信任 `StreamEvent.session_id`：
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
若希望覆盖子会话对 root 行的状态影响，可在 `on_session_event` 中对 `is_registry_activity_event` 的事件把 `sid` 解析为 `s.root_of(sid)`（仅当该 root 是可见 root 行时），或在 feature `SessionStore` 额外维护 `child_id -> root_dir_key` 映射；注意 `root_of` 仅依赖已加载的 `s.sessions`，`session_state::known_parent_here` 可作缺失兜底。

### WR-03: 有界会话缓存的淘汰策略按字典序而非时间，可丢弃最近 tombstone/活跃映射并触发重载抖动

**File:** `packages/desktop/features/workspace-registry/src/sessions.rs:230-259`
**Issue:** `trim_directory_entries`（`entries.keys().next()`，`sessions.rs:230-237`）、`trim_tombstones`（`tombstones.keys().next()`，`:239-246`）与 `index_session`（`row_index.keys().next()`，`:252-258`）都在超过 `MAX_DIRECTORY_ENTRIES(256)` / `MAX_TOMBSTONES(256)` / `MAX_SESSION_INDEX(4096)` 时删除 `BTreeMap` 中字典序最小的 key。这些 key 是目录路径、`session.id`、`session_id`，与插入/删除时间无关，因此：
- 刚删除的、ID 字典序靠前的 session 的 tombstone 可能立刻被淘汰，而旧 tombstone 仍在，违背 "stale responses cannot revive deleted items" 的守卫意图；
- 活跃会话的 `session_id -> dir_key` 索引可能被随机淘汰，之后其纯 ID 事件（rename/delete/activity）在 `session_event` 中被静默忽略；
- 可见工作区超过 256 个时，展开并加载其中一个工作区可能触发 `request_row` 淘汰另一个仍处于 `Loaded` 的可见行；下一帧 `flush_loads` 又因该可见行缺失重新请求并再次淘汰其他行，形成每帧反复 `session_rows` 拉取与行内容闪现（当前 `visible` 顺序不受控制，无法保证被淘汰行总是折叠行）。
**Fix:** 按时间淘汰而不是按键淘汰。例如为 tombstones 存 `BTreeMap<u64, String>`（以 `epoch` 为键、`id` 为值，或 `VecDeque<String>` + `HashSet<String>`），淘汰最早插入项；`row_index`/`entries` 可改存 `(sequence, value)` 或在插入时刷新序号，淘汰最小序号。保持现有上限常量与 `epoch`/attempt 守卫语义不变。改动落在 `sessions.rs` 内部即可，不需要改 host 接口；注意 `sessions.rs` 仅剩 11 行到 800 行上限，需同样压缩其他行或把数据结构辅助移到新模块。

## Info

### IN-01: `project::is_visible_row` 未被使用且过滤条件在 `group_for_directories` 重复实现；`sessions.rs` 存在无意义绑定

**File:** `packages/desktop/features/workspace-registry/src/project.rs:16-21,28-43`、`packages/desktop/features/workspace-registry/src/sessions.rs:207-209`
**Issue:** `is_visible_row` 作为 `pub fn` 暴露但仓库内无任何调用者；`group_for_directories` 在 `:36` 重复写了 `row.server != *active_server || row.parent_id.is_some() || row.archived` 过滤，两处条件将来容易漂移。另外 `SessionStore::request_row` 的 `Requested` 分支里 `let _ = attempt;`（`:208`）只是为忽略绑定，属于无意义语句。
**Fix:** 删除未使用的 `is_visible_row`，或让 `group_for_directories` 直接调用它（并在其中同时检查 `directories.contains`）；把 `RowLoad::Requested { attempt, .. }` 中的 `attempt` 改为不绑定（`RowLoad::Requested { .. }`）并删除 `let _ = attempt;`。

### IN-02: Story 中 "muted" 场景并未实际观察 mute 屏蔽，证据标签夸大覆盖范围

**File:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs:517-531`
**Issue:** `status_time_observations` 的 "muted: failed + unread masked" 只是 `RegistryStatusCandidates::new(false, false, false, false, false)`，与 "idle (no candidates)" 完全相同；"muted: approval preserved" / "muted: working preserved" 也只是普通 Approval/Working 候选集。Story 从未经过适配器的 `preferences::muted` 掩码逻辑（mute 屏蔽发生在 `workspace/registry.rs:410-419` 的投影阶段，feature 的 `RegistryStatusCandidates` 本身不携带 muted 位），因此该面板并不能作为 "muted suppression" 的模型/Style 证据，标签容易让读者误以为已观察 mute 语义。
**Fix:** 将这两个场景标注为 "candidate-level only（由适配器产生；Story 不执行 mute 投影）"，或给 Story 增加独立的只读说明文本明确 mute 屏蔽只在适配器层；若确需在 Story 观察 mute 结果，可在 Story 中提供一个纯函数/构造辅助的重放（不引入真实存储/宿主依赖），否则不要以 "muted: ... masked" 命名仅等于 all-false 的候选集。

### IN-03: `restore_focus` 用字符串前缀匹配目录 key，含 `:` 的 POSIX 目录名会命中错误工作区

**File:** `packages/desktop/features/workspace-registry/src/row_view.rs:160-176`
**Issue:** 恢复焦点时按 `focused.strip_prefix(&format!("registry-row-session:{key}:"))` 遍历 `visible` 顺序判断 owner。POSIX 目录名允许包含 `:`；若同时存在可见工作区 `/work/a` 与 `/work/a:b`，聚焦行 key 为 `registry-row-session:/work/a:b:ses_x` 时，若 `/work/a` 在 `visible` 中排在前面，`prefix = "registry-row-session:/work/a:"` 会错误匹配，得到 `session_id = "b:ses_x"`，`present = false`，焦点被抢到 `/work/a` 的 header，尽管 `/work/a:b` 下该行仍存在。Windows 路径通常不含额外冒号，但 POSIX 合法。
**Fix:** 先用完整 key/最长匹配确定 owner：按 `visible` 生成的候选 key 长度降序匹配前缀，或直接用 `sessions_for(&scope, &key)` 中的 `session.id` 构造 `session_elem_key(&key, &session.id)` 与 `focused` 做精确相等比较（后者最稳妥，且能复用 `view::session_elem_key` 的格式）。`present` 可同时由该精确匹配得出。

### IN-04: `ScrollState` 仍是布尔/单元组合的隐式状态机，本轮继续增加 `restore_ignore` 而未按项目规则收敛

**File:** `packages/desktop/features/workspace-registry/src/state.rs:40-55,324-345`、`packages/desktop/features/workspace-registry/src/lib.rs:129-140,196-223`
**Issue:** 这是 `03-REVIEW` IN-02/IN-03 的 carryover，但 Phase 4 修改了 `hydrate_scope`/`drain_scroll`/`note_rendered`，并在 `ScrollState` 上新增 `restore_ignore: Cell<Option<f64>>`，使 `saved/observed/restore_pending/restore_issued/restore_armed/restore_ignore` 的非法组合空间进一步扩大，仍与 `packages/desktop/AGENTS.md` 的 "No encoded state" / "Touched code: convert implicit state machine" 规则不一致。当前路径守卫未观察到新的行为回归，作为非阻塞技术债记录。
**Fix:** 后续允许结构性整理时，将滚动恢复收敛为显式 `enum ScrollRestore { Idle, Pending, Issued { saved: f64 }, ... }` 加 `step` 函数（返回效果），至少把新增 `restore_ignore` 纳入同一枚举；若本轮不处理，建议在 phase 记录中明确其仍属 non-blocking carryover 并避免继续在 `ScrollState` 上叠加独立 `Cell`。

---

_Reviewed: 2026-12-28T05:55:29Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
