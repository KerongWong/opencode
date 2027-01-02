<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

### 用户接管取消边界（本次讨论用户拍板）
- **D-01:** 等待期间只有**显式意图信号**才取消 pending auto-open：路由/tab 切换、编辑当前草稿或会话输入框内容、手动打开其他会话/草稿、或新的有效 Add 替换当前 `attempt` 时，driver 向 `transition_add_open` feed `disposed`（`Idle` + `cancel` watch），不抢焦点、不改用户草稿目录。单纯焦点移动、滚动、工作区行展开/折叠、拖拽不取消；已锁 AOP-11 的对话框/菜单打开继续按“延后抢焦点步骤但 10s deadline 照常走”处理。基线在有效 `registered` 时捕获（路由/tab 标识、当前 composer/draft 内容 revision、active server/scope/generation；只存小型 `u64`/枚举事实，绝不存 prompt 文本）；driver 在喂 `sessions.ready` 或执行打开前比较基线，变化即 `disposed`。自身打开效果造成的变化不得被误判为用户接管。 — **Reversibility:** reversible — 纯内部 driver/状态机判断，不涉及存储格式或公开契约
- **D-02:** 目录选择器再次打开不视为取消现有等待：存在未完成的新 Add picker（`pending_picks` 非空）时，自动打开的 `sessions.ready`/打开步骤像对话框/菜单一样延迟到 picker 关闭后、在剩余 10s deadline 内继续；取消 picker（`(token, None)`）只做 token 隔离 no-op，不 `disposed` 无关的 Add attempt；完成有效的新 Add 由 `registered` 以新 `attempt` 替换前次（AOP-09）。若 10s 到点仍被 picker/对话框/菜单挡住，则静默 `failed`。 — **Reversibility:** reversible — 纯边缘调度条件

### 已锁定并继续适用（不重问）
- `DC-24`（已锁）：触发域 = `AddedNew` + `Restored`（`changed == true`）；恢复保留原 `title`/`order`/`createdAt`、清 `removedAt`，并保持 `REG-09` 添加/恢复自动展开的单次持久化写入。
- `DC-25`（已锁）：重复可见 Add 静默复用，不产生 UI-06 触发、不改 `expanded`、零存储写、不失效在途 attempt。
- `DC-26`（已锁）：`awaiting` 在共享 10s deadline 内同时等目标行可用性 settle 与 session ready；confirmed `Unavailable` → `open.failed` 静默 `failed` 且绝不调 open；`Available`（或携带 prior available 的 `Inconclusive`）才进入 session-ready 评估；confirmed-unavailable 行保留持久 `expanded=true` 供后续自愈。
- `DC-08` / `DC-09`（已锁）：四状态、六事件、独立 `attempt`（非 `scope.generation`）、`disposed` 回 `Idle`、deadline 自 `registered` 起 10s 且不因 `sessions.ready` 重置、`Failed` 可被下次 Add 重置、无 Toast/Dialog 效果、无冷启动/`register()` 触发；picker cancel token 隔离、对话框/菜单不抢焦点、`add_folder_in` 单闭包注册+展开一次写。
- `DC-22` / `DC-23`（研究默认锁定，非用户问题）：`DC-22` Driver-A = 后台一次性只读 `GET /api/session?directory=<enc>&parentID=null&archived=false&order=desc&limit=50`（`get_json_within_with` 超时 `<10s` + 共享 `SessionInfo` 状态映射 + feature 侧 UI-03 重过滤/排序/cap 50）；`DC-23` Option A = 确定性 pre-check + host `open_*` 返回真实 dispatch 接受 `bool`。

### Agent Discretion（用户委托按最优方式完成剩余选择）
- **D-03:** 草稿分支严格沿用官方 `open_draft_in` 行为：当前 route 已是未编辑 Draft 且意图基线未变时，官方流程复用该草稿并切目录（`workspace/projects.rs:307-337`）；否则新开该目录的 draft tab。用户已编辑草稿/切走 route 则先由 D-01 取消。输入焦点通过薄 `host.focus_composer(tx)` 委托官方 `focus_session_entry(true, tx.focus_visible(), tx)`（`session/timeline/question.rs:109-156`），尊重 `auto_focus_composer`（touch 策略）、question/permission dock 优先级和 `location_missing` 接管；不在 feature 内复制焦点规则。Story 的 `StageHeld` 绝不作为 prompt focus 证明。 — **Reversibility:** reversible — 复用官方既有 flow
- **D-04:** 恢复行水位基线：`Restored` 成功时清除该 `dir_key` 的内存-only `ScopeState.waterlines` 条目，使恢复行像新添加一样从基线 `max(5, required)` + 当前自动抬升开始，不沿用移除前的 Show more/自动抬升高水位；`DuplicateVisible` 不改水位；零存储写、不写任何 waterline key。 — **Reversibility:** reversible — 纯内存状态清理
- **D-05:** 打开目标与可靠结果：`OpenRecent` 目标必须是当前行加载切片 `rows[0]`（UI-03 activity-desc, id-asc）的原始 `session.id`；`OpenDraft` 目标是规范化行的原始绝对 `directory`。打开前同步 pre-check：`registry_enabled()`、active scope/server 匹配（保证 `with_server` 走 active 分支）、`attempt`/generation 仍当前、行仍可见、非 confirmed unavailable、dialog/menu/picker 已关闭、意图基线未变；`OpenRecent` 还要确认目标 session 仍在当前加载切片中。`open_session`/`open_draft_in` 返回真实 dispatch 接受 `bool`（不是恒 `true`；`location_missing::replaces_composer` 接管或前置拒绝返回 `false`）；`true` → `opened` → `Idle`，`false` → `open.failed` → `Failed`（静默）。打开效果每次 `opening` 只发一次，不修改 Registry 文档/order/title/expanded。 — **Reversibility:** costly — 改变 `WorkspaceRegistryHost` 的 open 签名与适配器调用点，后续阶段/Story 依赖 bool 语义
- **D-06:** 就绪、可用性与 settle 门：feature 侧最低就绪守卫通过 `SessionStore::loaded_rows(server, key)` 仅接受 `store.server == Some(server)`、`store.reload == ReloadState::Idle` 且 `entries[key] == RowLoad::Loaded`；明确拒绝 `Unloaded`、`Requested`（即使保留旧 rows）、错误 server；禁止用 `sessions_for(...).is_empty()` 或 `rows().is_some()`，禁止要求 `Loaded.stamp == host.session_stamp`。Driver-A 在有效 `registered` 后启动/排队一次性 session 查询并 arm 唯一的 10s wake；`awaiting -> opening` 不得发生在 `apply_picked_directory`/同一 poll 调用栈内，至少经过后续 `after_stream` 帧并先由 `flush_loads`/驱动数据落地。目标行 availability 未 settle 前不喂 `sessions.ready`；settle 为 `Unavailable` → `open.failed` 静默；`Available` 或携带 prior available 的 `Inconclusive` → 继续评估 session ready。 — **Reversibility:** reversible — 内部就绪判定与调度条件
- **D-07:** 调度与生命周期：`after_stream` 固定顺序保持 availability → `flush_loads` → `sync_spelling` → waterline lift → `add_open::poll` → `scroll::drain`；`add_open` 的 10s timeout 由 `poll` 的 logical `now` 驱动，使用唯一 `ADD_OPEN_WAKE_KEY`（建议 `0x7773_616f_3030_3031`，plan 时 grep 确认无冲突）。`disposed` 清理接线覆盖：`clear_disabled_state`（离开模式，真实 `tx` cancel wake）、`poll` 的 scope-change 分支、`session_reconnected` 在既有变更块里置 `Idle` 并 bump generation、窗口关闭 `builder.add_close("workspace_registry.close", ...)`（现有 `probe::close_window` 关闭注册需合并/扩展为同时执行 feature `dispose` 纯状态清理并 bump token/generation，不重复注册同名 close；无 `Tx` 时依赖运行时销毁 wakes）。timer 路径不触发 `apply_change`/`notReady` toast；`add_open` 状态存 `ScopeState.add_open: RefCell<AddOpenState>`，纯机迁移绝不 `registry_mut()`/slot bump/存储写；`attempt` 从 `State.next_token` 递增 mint。 — **Reversibility:** reversible — 内部调度与清理接线
- **D-08:** 模块/接口边界：`add_open.rs` 负责纯机类型/`transition_add_open`/`apply_picked_directory`/`poll`/effect runner/`dispose`；`actions.rs` 仅在 `add_folder` 的 picker `done` 闭包把 `_tx` 改为 `tx` 并委托 `apply_picked_directory`（约 2 行净增，当前 737 行，须守住 ≤760 target/≤800 hard）；`host.rs` 增加 `open_* -> bool`（或窄 `try_open_*` 返回 bool）、`focus_composer`、以及 D-01/D-03/D-05 所需的只读意图/草稿事实方法（小型 DTO：route/tab 标识 + 内容 revision + server/scope/generation；若 Driver-A 需要异步取数，复用/扩展现有 Phase 8 的 `probe.rs` K=4 有界桥或等价窄宿主桥，保持 `Server`/`probe_client` 不进入 feature trait）。`WorkspaceRegistryHost` 唯一实现方是 `App`，无新 `App` 字段；`model.rs` 公共 `register`/`RegisterResult` 签名不改。 — **Reversibility:** reversible — 内部 trait 与模块边界，仅唯一实现方受影响
- **D-09:** Story variant 10 与证据：`Workspaces/Registry` 末尾追加 `("Add auto-open", 10)`，现有 `VARIANTS[0..=9]` 与所有既有 `KEYS` 字节不变；新 trigger 使用未占用字符且 body 首行做 variant 守卫；纯 trace 覆盖 `9.999s` 不超时 / `10.0s` 超时、`Awaiting` 与 `Opening` 双态被新 `registered` 替换、旧 `attempt` 的迟到 `sessions.ready`/`opened`/`open.failed` 全忽略、`disposed -> Idle` 后新 Add 可用、`Failed` 后新 Add 可用、`AddedNew`/`Restored`/`DuplicateVisible`/`Rejected` 分流、availability unavailable 静默失败、效果枚举无 Toast/Dialog；fixture 展示一次 add/restore 的内存 `doc`/`entries`/`expanded` 与 route 摘要并显式标 `persists()==false`、`StageHeld` 不证明 prompt focus。注意当前 `v11.rs` 504/520、主 Story 699/720，余量极小：planner 须先用只做空白/换行合并且经树/脚本 SHA 等价证明的方式压缩既有 v11 代码（参考 Phase 8 先例），再紧凑加入 variant 10 helpers，保持 `v11.rs <=520`、主 Story `<=720`；新 `thread_local!` 在 `reset(s)` 清理；无断言宏/panic/unwrap/expect、无网络/真实存储写。 — **Reversibility:** reversible — append-only Story 与 fixture 助手
- **D-10 [informational]:** 流程与验证纪律沿用项目硬规则：因全局 `AGENTS.md` 禁止 `git add`/`git commit`，本 workflow 的 git_commit 步骤不执行，记录 `commits: 0`、所有产物留工作树；`packages/desktop` 零自动化测试（无 `#[test]`/`#[cfg(test)]`/test 文件/mock），不运行 `cargo test`/`bun test`；验证用 `cargo build -p opencode-desktop`、feature clippy `-D warnings`、`pwsh scripts/web.ps1 -Check`、`pwsh scripts/guardrails.ps1` 14/14、手动只读 untracked `.rs` 检查、Story 观测与隔离真机合成观测；证据严格分级不升级，human-attended focus/timeout rows 保持 `pending (manual/human-attended)`。

### the agent's Discretion
- 用户已明确将剩余灰区委托给 agent 按最优方式完成（`2027-01-01`）；上述 D-02..D-10 为 agent 决策，planner/executor 应视为锁定上下文，除非实现时发现源码事实冲突并记录原因。
- 精确的 intent baseline 实现载体（适配器哪个只读 revision/事实字段最稳，如 route/tab 标识、draft 文本内容修订号、composer 文本修订号）与 Driver-A 异步桥的具体 DTO/线程接线留给 plan/research 验证；行为边界由 D-01/D-03/D-05/D-06 锁定。
- 精确的 effect 命名、`AddOpenEvent` 字段布局、内部 helper 名称、Story 固定 readout 文案由 planner/executor 按现有模块风格定稿。

### Deferred Ideas (OUT OF SCOPE)
- Phase 11：独立孤立 `expanded` 维护 API/UI 入口（`maintenance.rs`、`DialogState::MaintainExpanded`、`DC-20`/`DC-21`）及 `04-IN-01` 剩余 helper/`version` 清理。
- Phase 12：`BootedDirty` / Web Phase 4 / `HostPlatform` 有界评估、三类/多标签分层验收、human-attended 清单与单 owner 簿记对账。
- 无新增越界需求；讨论未产生新能力。
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| AOP-01 | 显式纯 `transition_add_open` 四态/六事件/显式 effects，零 I/O/存储/定时器/Tx/open，过期/不适用事件原样返回空效果，无 Toast/Dialog 效果 | §Architecture Patterns 1；§Verified facts 1（`state.rs`/`scroll.rs`/`availability.rs` 纯机模式）；transition table |
| AOP-02 | 仅 `AddedNew`/`Restored`(`changed==true`) 启动；重复可见 Add 静默复用零写不失效；取消/不可登记/未水合拒绝不启动；add/restore 单写自动展开；restore 保留 title/order/createdAt 清 removedAt | §Patterns 2；`actions.rs:266-291` 单 `apply_change`、`model.rs:214-267` 预读 `entry_for_key` 分类 |
| AOP-03 | `awaiting` 等真实就绪数据（合法空也算）与目标 availability settle，共享 10s deadline，至少一 settle frame，confirmed Unavailable → `open.failed` 静默，`Available`/prior-available `Inconclusive` 继续 | §Patterns 3、4；`session_cache.rs:22-33` `RowLoad`、`availability.rs:33-43,57-60,137-147,189-204`（queued 行伪 settled 风险） |
| AOP-04 | 有会话 → `opening` 发 open-recent，官方 `open_session` 用 raw `session.id` 开 `rows[0]`（activity-desc,id-asc），不建会话不改 Registry | §Patterns 4、5；`registry.rs:352-360` 现有 `with_server`+`clear_home_search`+`open`；`project.rs:28-57` 排序/filter |
| AOP-05 | 无会话 → `opening` 发 open-new，官方 `open_draft_in` 精确目录草稿并聚焦 composer（尊重 touch 策略），不建服务端会话不改顺序/布局 | §Patterns 5、6；`projects.rs:307-337`、`question.rs:109-156`、`app.rs:210-212`、`location_missing/mod.rs:275-282` |
| AOP-06 | 匹配 `opened` 从 `opening` 回 `idle` 停 watch/无残留 timer；其他 attempt 的 `opened` 无效 | §Patterns 1 transition table（`Opened` 匹配 → Idle + WatchStop） |
| AOP-07 | 自 `registered` 起 10s 逻辑时钟（不因 `sessions.ready` 重置，覆盖 `awaiting` 与 `opening`），超时静默 `failed`，无 dialog/toast，侧栏可用不损坏字段 | §Patterns 1、7；lock DC-08；`scroll.rs:283-285`/`availability.rs:18,466-467` wake 模式；`lib.rs:338-372` logical `now` |
| AOP-08 | 当前 attempt open 失败（目标消失/scope/server 变化/host 拒绝/confirmed unavailable/`location_missing` 接管）→ `open.failed` 静默 `failed`；Registry 一致 | §Patterns 1、5；`host.rs:114-115` 当前 `()`、`checkout.rs:381-432` `with_server` 语义、`location_missing/mod.rs:275-282` |
| AOP-09 | 快速连续 Add 从 `awaiting` 或 `opening` 重置新 `attempt`/目标/10s watch；旧 attempt 迟到事件忽略 | §Patterns 1、2；`state.rs:325,343` `next_token`、`actions.rs:371-372` mint 模式 |
| AOP-10 | `failed` 不阻塞后续 Add/侧栏；新 `registered` 从 `failed` 启新 `awaiting`（更高 attempt，新 10s）；`failed` 期间手动操作正常 | §Patterns 1 transition table；无持有资源（wake 已停） |
| AOP-11 | `disposed` 任意态回 `idle` 取消 timeout wakes/观察资源；teardown/mode-off/scope switch/reconnect/picker-cancel token 隔离；用户意图变化取消不抢焦不改草稿目录；dialog/menu 延后；文档/冷启动/`register()` 不触发 | §Patterns 6、7；`lib.rs:252-323,405-459`、`sessions.rs:256-277`、`registry.rs:577`、`probe.rs:445-464` |
| AOP-12 | 自动打开与 REG-10/UI-05 一致：打开/选中高亮/水位抬升、不选 unavailable 行、confirmed-unavailable 保留持久 `expanded=true` | §Patterns 6、8；`state.rs:363-372,427-456`；`waterline.rs:228-287`；`actions.rs:266-291` 不改 `expanded` 语义 |
</phase_requirements>

# Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver - Research

**Researched:** 2027-01-01
**Domain:** `packages/desktop` Workspace Registry feature (`opencode-feature-workspace-registry`) + desktop adapter + Story（Rust/Rune，无新依赖）
**Confidence:** HIGH（源码事实全部本会话读取核对）；MEDIUM（Driver-A 查询拼写/真机时序/Story 行压缩估算待 plan/真机确认）

## Summary

Phase 10 在现有 Phase 7/8/9 接缝上落地 UI-06：新增唯一 `add_open.rs`（纯 `transition_add_open` 四态/六事件 + 边界 driver），在 `ScopeState` 增加 `RefCell<AddOpenState>`，在 `after_stream` 的 waterline lift 之后、`scroll::drain` 之前运行 `add_open::poll`，把 picker `done` 闭包（`actions.rs:380` 当前 `_tx`）改为 `tx` 并委托 `apply_picked_directory`。现有源码与本上下文全部吻合；`add_open`/`loaded_rows`/`row_settled` 当前均不存在（已 grep 确认）。`host.rs:114-115` 两个 open 方法仍返回 `()`，适配器 `open_session`（`registry.rs:352-360`）丢弃 `with_server` 结果；`ScopeState`（`state.rs:45-55`）尚无 `add_open` 字段；Story `v11.rs` 504/520、主 Story 699/720 余量极小。

研究得出三项必须写进 plan 的关键修正/发现：**(1)** lock 的 `DC-08`/AOP-07 明确“进 `opening` 不停表”（拒绝旧分支），因此 `sessions.ready` 不能发出 `watch.stop`；wake 必须在整个 `opening` 期间保持 armed，只有 `opened`/`open.failed`/`watch.timed-out`/`disposed` 才停表（与 `.planning/research/ARCHITECTURE.md:398-401` 的 `[CancelWake, open]` 示例冲突，以锁定需求为准）。**(2)** 服务器 `session.list` 的 `directory` 过滤是 SQL 精确等值（`packages/core/src/session/store.ts:190`），而服务端创建会话会经 `LocationServiceMap.canonical` 归一（Windows 下 `path.win32.normalize` → 反斜杠，`location-service-map.ts:78-86`），registry 的 `entry.directory` 却用 `/` 归一（`path.rs:157-196`）；Driver-A 若把 registry 归一后拼写直接放进 `directory=` 会在 Windows 上必然查空并误开草稿——查询应使用 picker 传入的原始目录拼写（与官方会话创建/服务器 canonical 拼写一致），feature 侧再用 `directory_key` 重过滤。**(3)** `availability_step` 的 `EnqueueRow` 对未开始探测的排队行会先写 `settled_of(prior)`（对未知键即 `Available`），`promote` 只对前 K=4 个入队项写 `Probing`；仅看 `RowAvailability` 无法区分“排队的预设 Available”和“探测完成的 Available”，settle helper 必须同时检查 `in_flight` 与 `queue`。

**Primary recommendation:** 按锁定 `DC-22` Driver-A + `DC-23` Option A 实现：`add_open.rs` 纯机（含 deadline 状态与 `watch.timed-out` 的纯时间守卫）+ 边界；`SessionStore::loaded_rows` 与 `AvailabilityState` 只读 settle helper；`host.rs` 增 `open_* -> bool`、`focus_composer`、意图基线 DTO、Driver-A 桥（复用 `probe.rs` K=4 池 + UI 线程 `SessionInfo`→`RegistrySession` 映射，不把 `Server` 泄进 trait）；Drive-A 用 picker 原始拼写查询并考虑对规范化拼写做有界并查兜底；`open_draft_in` 前对“当前 route 是 Draft 且已有内容”先 `disposed` 防目录劫持；`now` 由 `poll` 的 `now` 经 `drain_picked` 或真实 `tx.clock()` 传入，绝不用 `prepare` 的 `Tx::default()`；Story 先做空白/换行 only 压缩并证明 token/树等价，再加 variant 10（未占用触发字符 `i`/`j`/`k`/`z` 中选一个）。

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| 纯 `transition_add_open` 四态/六事件/effect 枚举 | Feature crate `add_open.rs` | — | 显式状态机规则（`AGENTS.md` "Explicit state machines"），零 I/O/`Tx`/clock/host 读取，Story 可直接构造 trace |
| Add/restore 分类（`AddedNew`/`Restored`/`DuplicateVisible`/`Rejected`）与单写展开 | Feature `actions.rs` (`add_folder_in`) + `add_open.rs` edge | — | 文档归属 feature；`add_folder_in` 已有单 `apply_change`（`actions.rs:266-291`）保持 REG-09 单写 |
| Picker 完成 → `registered` 驱动 | Feature `add_open.rs::apply_picked_directory`（`actions.rs` picker closure 委托） | Adapter `pick_folder` + `drain_picked` | 用户意图/文档规则在 feature；picker 线程/队列在 adapter；不改变 picker token 隔离 |
| 10s deadline / keyed wake / `after_stream` 调度 | Feature `lib.rs` (`after_stream`) + `add_open::poll` | Adapter `Feature::register` 既有调度 | 复用 `DERIVE_TIMELINE` 固定顺序与唯一 `ADD_OPEN_WAKE_KEY` |
| readiness + availability settle 判定 | Feature `session_cache.rs` (`loaded_rows`)、`availability.rs`（settle 只读 helper）、`add_open::poll` | — | feature 拥有缓存/可用性状态机；不信任 `Requested`/空切片/队列预设 |
| Driver-A 一次性目录会话查询 | Adapter `workspace/registry/probe.rs`（K=4 池）+ `workspace/registry.rs` 映射 | Feature trait DTO（无 `Server`/`SessionInfo`/`probe_client`） | 只有 adapter 持有 `Server` 和官方状态来源；`SessionInfo`→`RegistrySession` 映射需 App marks/`recent_page`，必须在 UI 线程做 |
| Pre-check + 官方打开 dispatch 接受 `bool` | Adapter `workspace/registry.rs`（`impl WorkspaceRegistryHost for App`） | Feature `add_open` effect runner pre-check | 唯一实现方是 `App`；`with_server` 在非 active 不执行闭包（`checkout.rs:414-427`），必须返回真实结果 |
| `focus_composer`（尊重 touch/dock/`location_missing`） | Adapter `App::focus_composer` 委托 `focus_session_entry` | Feature effect runner 调用 | 不复制官方焦点规则（D-03） |
| 意图基线读取（route/tab/composer 内容 hash/draft 事实） | Adapter `App` 只读 DTO | Feature 比较并 `disposed` | 只存小型 `u64`/枚举事实；绝不传 prompt 文本 |
| Add/restore 自动展开持久化 | Feature `actions.rs::add_folder_in`（已有） | — | `apply_change` candidate-clone + `!changed` 零写（`actions.rs:184-262`） |
| 生命周期清理（mode off/scope switch/reconnect/close/hydrate） | Feature `lib.rs` / `sessions.rs` / `add_open::dispose` | Adapter `registry.rs` close hook + `probe::close_window` | 单 owner 清理；无 `Tx` 路径用 pending cancel 或运行时销毁 |
| Story variant 10 观测 | Story `stories/shell/workspace_registry.rs` + `v11.rs` | Feature `pub use` 纯机符号 | append-only、`persists()==false`、`StageHeld` caveat |

## Standard Stack

### Core
| Library / Crate | Version | Purpose | Why Standard |
|-----------------|---------|---------|--------------|
| `opencode-feature-workspace-registry`（本仓） | workspace 当前树 | 状态机 + driver + 文档 + 缓存 | UI-06 领域逻辑必须留在 feature（`PLUGIN-03`/`AGENTS.md`） |
| `opencode-kit`（本仓） | workspace 当前树 | `Server::get_json_within_with`（`crates/opencode-kit/src/client/http.rs:507-516`）、`SessionInfo::parse_sessions_bytes`（`MODEL parse/session_wire.rs:450-452`） | 现有已认证 `Server` 客户端与严格流式解析；不新建 HTTP 客户端 |
| `opencode-servers` / `opencode-search` | workspace 当前树 | `ServerKey`/`ServerScope`（`servers/key.rs:15-98`）、URL `percent_encode`（`probe.rs:64`） | 与现有 probe 相同编码/身份来源 |
| `rune`（pinned rev） | `packages/desktop/Cargo.toml` 单一 rev | `Tx::wake_at_key`/`cancel_wake`、`WakeKey::new(u64)`、`Tracked` | 现有 scroll/probe/focus 同款逻辑时钟 keyed wake |
| Rust `std` / `core` | toolchain 1.99.1（仓库 rust-toolchain） | `RefCell`/`Cell`/`BTreeMap`/`DefaultHasher`/`core::time::Duration` | 无新依赖；`std::time::Instant`/`SystemTime` 被 `web.ps1 -Check` 禁止 |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `opencode_kernel::Slot` / `StateSlots` | workspace 当前树 | 适配器侧 probe 池或 Driver-A 原始完成队列（若新增 slot 需 `register_slot`） | 仅当不能复用 `PROBE_POOL` 现有共享结构时；不新加 `struct App` 字段 |
| `opencode_ui` `Pal`/`El`/`text` | workspace 当前树 | Story variant 10 面板（`p.text`/`p.muted`/`p.faint`） | Story 只读展示 |
| `serde_json` | workspace 既有 | Story fixture JSON | 仅 Story |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| 复用 `probe.rs` K=4 池扩展 `SessionList` job | 新独立窄桥 slot + 自己的线程/队列 | 新桥需复制 native/wasm 两套池/取消/超时代码并新增 `App` 字段风险（只能用 StateSlots）；复用现有池只加一个 job kind 与原始结果队列，取消语义（`CancelQueued`/`Disabled`/close）自动覆盖 Driver-A |
| 适配器返回真实 dispatch acceptance `bool`（Option A） | Option B 观察 `Route::Draft`/session uid 的 bounded observation | Option B 引入 `Opening` 多帧验证/短间隔 re-arm 与误报风险，且要求新只读 observation DTO；锁定 D-05 选 Option A，非必要不选 B |
| 将 Driver-A 行写入 `SessionStore::entries` 作 `Loaded` | 仅在 driver 侧缓存 fetch 结果 | 写入 SessionStore 会与 `flush_loads` 的 `stamp` 比较/全局快照刷新冲突（下一次 `session_stamp` 变化会用 `host.session_rows` 覆盖为可能为空的旧/索引外投影），超出本阶段范围；推荐独立 fetch cache（仅保存 attempt/recent id） |
| 单拼写 exact directory query | 原始 picker 拼写 + 归一拼写并行有界查询（max 2） | 见 §Common Pitfalls P-10：服务器 SQL 精确匹配 + Windows canonical 拼写导致单拼写可漏会话；并查最多 2 个 GET/attempt、同一 8s 超时、仍一次性无轮询 |

**Installation:** 无（零新依赖；不编辑 `Cargo.toml`/`Cargo.lock`）。

**Version verification:** 无外部包需要 registry 查询；所有 API 均由本会话读取当前工作树源码核实（见 §Verified Source Facts）。`0x7773_616f_3030_3031` 全仓 grep `0x7773_` 仅命中 focus/scroll/probe 与 4 个 `WORKSPACE_*_WAKE_KEY`（`0x7773_5f...`），无冲突。

## Package Legitimacy Audit

No external packages are installed or added in this phase. All work is in the existing workspace crates (`opencode-feature-workspace-registry`, `opencode-desktop`) using existing pinned dependencies; `cargo add`/npm/pip are out of scope.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| — | — | — | — | — | — | No installs |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Verified Source Facts（本会话读取核对，含 verbatim 引用）

> 所有行号均为当前工作树 `Read` 实测；`packages/desktop` 路径相对仓库根。离散值一律引用原文（provenance 规则）。

### Feature 接缝

| 事实 | 证据（path:lines） | Verbatim quote |
|------|--------------------|----------------|
| `add_open.rs` / `loaded_rows` / `row_settled` 当前不存在 | 全仓 `rg` 仅匹配无关 crate 的 `wrap_row_settled`/`unloaded_rows_height` | — |
| `WorkspaceRegistryHost` open 方法仍返回 `()` | `packages/desktop/features/workspace-registry/src/host.rs:114-115` | `fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx);`<br>`fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx);` |
| Probe bridge 默认方法已存在 | `host.rs:96-101` | `fn server_unavailable_for_draft(&self, _server: &ServerKey) -> bool { false }`<br>`fn run_probe_work(&self, _batch: ProbeBatch) {}`<br>`fn drain_probe_completions(&self) -> Vec<ProbeCompletion> { Vec::new() }` |
| `ScopeState` 字段（无 `add_open`） | `features/workspace-registry/src/state.rs:45-55` | `pub(crate) struct ScopeState {`<br>`    pub(crate) phase: Phase,`<br>`    pub(crate) generation: u64,`<br>`    pub(crate) scroll: RefCell<ScrollState>,`<br>`    pub(crate) sessions: RefCell<SessionStore>,`<br>`    pub(crate) availability: RefCell<ScopeAvailability>,`<br>`    pub(crate) waterlines: RefCell<BTreeMap<String, WaterlineState>>,`<br>`    pub(crate) spelling_checked: Cell<bool>,`<br>`    pub(crate) spelling_stamp: Cell<Option<u64>>,`<br>`    pub(crate) focus_restore: SessionFocusRestore,`<br>`}` |
| `ScopeState` 单构造器 | `state.rs:57-71` | `pub(crate) fn new(phase: Phase) -> Self {` … `focus_restore: SessionFocusRestore::Idle,` |
| `State.next_token` 字段与初值 | `state.rs:325` / `state.rs:343` | `pub(crate) next_token: u64,` / `next_token: 0,` |
| token mint 既有模式（picker/menu） | `features/workspace-registry/src/actions.rs:369-373` | `let token = {`<br>`        let state = host.registry_mut();`<br>`        state.next_token = state.next_token.wrapping_add(1).max(1);`<br>`        state.next_token`<br>`    };` |
| `RowLoad` 三态（`Requested` 也保留 rows） | `features/workspace-registry/src/session_cache.rs:22-33` | `pub(crate) enum RowLoad {`<br>`    Unloaded,`<br>`    Requested {`<br>`        stamp: u64,`<br>`        rows: Rc<[RegistrySession]>,`<br>`    },`<br>`    Loaded {`<br>`        stamp: u64,`<br>`        rows: Rc<[RegistrySession]>,`<br>`    },`<br>`}` |
| `SessionStore` server/entries/reload | `session_cache.rs:58-70` | `pub(crate) struct SessionStore {`<br>`    pub(crate) server: Option<ServerKey>,`<br>`    pub(crate) entries: BTreeMap<String, RowLoad>,` … `    pub(crate) reload: ReloadState,` |
| `RowLoad::rows()` 对 `Requested` 返回 `Some` | `session_cache.rs:36-42` | `Self::Requested { rows, .. } \| Self::Loaded { rows, .. } => Some(rows),` |
| `expanded_changed` 触发懒加载/取消 | `features/workspace-registry/src/sessions.rs:57-66` | `pub(crate) fn expanded_changed(`<br>`    host: &mut dyn WorkspaceRegistryHost,`<br>`    scope: &ServerScope,`<br>`    key: &str,`<br>`    expanded: bool,`<br>`) {` … `let effective_open = expanded && host.registry().row_open(scope, key);` |
| `session_reconnected` 现有清理块 | `sessions.rs:256-277` | `scope_state.generation = scope_state.generation.wrapping_add(1).max(1);`<br>`scope_state.spelling_checked.set(false);`<br>`scope_state.spelling_stamp.set(None);`<br>`scope_state.waterlines.borrow_mut().clear();`<br>`let mut store = scope_state.sessions.borrow_mut();`<br>`store.clear();`<br>`store.server = Some(server);`<br>`store.reload = ReloadState::Pending;` |
| `flush_loads` 位于 `sessions.rs` 后段（非 410 起） | `sessions.rs:286-492`（`Loaded` 写入在 465-490） | `pub(crate) fn flush_loads(host: &mut dyn WorkspaceRegistryHost) -> bool {` … `RowLoad::Loaded { stamp: fetch_stamp, rows: rows_for_key }` |
| `AvailabilityState` 字段私有（无公开 row 访问器） | `features/workspace-registry/src/availability.rs:57-60` | `pub struct AvailabilityState {`<br>`    scope: ServerScope, generation: u64, batch_epoch: u64, next_attempt: u64, armed_deadline: Option<f64>,`<br>`    in_flight: BTreeMap<String, Flight>, queue: VecDeque<(String, String)>, rows: BTreeMap<String, RowAvailability>,`<br>`}` |
| `RowAvailability` 变体 | `availability.rs:32-33` | `pub enum RowAvailability { Unprobed, Probing { attempt: u64, last: KnownAvailability, deadline: f64 }, Available, Unavailable, Inconclusive { kind: ProbeFailKind, last: KnownAvailability } }` |
| `forces_closed` / `prior` 语义 | `availability.rs:36-43` | `Self::Unavailable => true, Self::Probing { last, .. } \| Self::Inconclusive { last, .. } => *last == KnownAvailability::Unavailable, Self::Unprobed \| Self::Available => false` |
| `EnqueueRow` 先写 `settled_of(prior)` 再入队；`promote` 仅前 K=4 写 `Probing` | `availability.rs:137-147` / `189-204` | `let prior = entry.prior();`<br>`*entry = settled_of(prior);`<br>`state.queue.push_back((key, directory));` … `state.rows.insert(key.clone(), RowAvailability::Probing { attempt: row_attempt, last, deadline });` |
| `request_added_row` 只在 live + enabled + 非 Fixture 生效 | `availability.rs:261-271` | `if !host.registry_enabled() \|\| !host.is_live() { return; }` … `if matches!(sa.cycle, ScopeCycle::Fixture) { return; }` |
| `ScopeAvailability` 字段（含 `pending_single`/`cycle`） | `availability.rs:227-238` | `pub(crate) struct ScopeAvailability {`<br>`    pub(crate) machine: AvailabilityState, cycle: ScopeCycle, pending_single: Vec<(String, String)>,`<br>`    next_batch_epoch: u64, armed_wake_due: Option<f64>, pending_wake_cancel: bool,`<br>`}` |
| 现有 wake keys（`0x7773_` 命名家族） | `scroll.rs:267-268`、`focus.rs:19`、`availability.rs:17-18` | `pub(crate) const SCROLL_RESTORE_WAKE_KEY: WakeKey = WakeKey::new(0x7773_7372_3030_3031);`<br>`pub(crate) const SESSION_FOCUS_WAKE_KEY: WakeKey = WakeKey::new(0x7773_6672_3030_3031);`<br>`pub(crate) const PROBE_WAKE_KEY: WakeKey = WakeKey::new(0x7773_7072_3030_3031);` |
| `after_stream` 当前固定顺序（无 add_open） | `features/workspace-registry/src/lib.rs:347-372` | `let mut changed = crate::availability::poll(host, now, tx);`<br>`changed |= crate::sessions::flush_loads(host);`<br>`let server = host.active_server();`<br>`changed |= sync_spelling(host, &scope, &server);`<br>`changed |= crate::waterline::lift(host);`<br>`changed |= scroll::drain(host, now, tx);`<br>`changed` |
| `poll` 签名/末尾 focus restore（不接收 `now` 进 `poll_host_steps`） | `lib.rs:338-342` | `pub fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {`<br>`    let mut changed = poll_host_steps(host, tx);`<br>`    changed |= crate::focus::poll_focus_restore(host, now, tx);`<br>`    changed`<br>`}` |
| `prepare` 丢弃 `now` 并使用 `Tx::default()` | `lib.rs:472-476` | `pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64) -> bool {`<br>`    let _ = now;`<br>`    let mut tx = Tx::default();`<br>`    poll_host_steps(host, &mut tx)`<br>`}` |
| `clear_disabled_state` 清理点 | `lib.rs:252-323` | `fn clear_disabled_state(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) -> bool {` … `tx.cancel_wake(crate::focus::SESSION_FOCUS_WAKE_KEY);` |
| scope-change 清理块 | `lib.rs:405-459` | `let scope_changed = host.registry().last_scope.as_ref() != Some(&active_scope);` … `if focus_reset { tx.cancel_wake(crate::focus::SESSION_FOCUS_WAKE_KEY); }` |
| `drain_picked` 调 picker `done` 闭包（`now` 未传入） | `lib.rs:210-238`（调用 `(pending.done)(host, directory, tx);` 第 234 行） | `let picked: Vec<(u64, Option<String>)> = host.registry().picked.borrow_mut().drain(..).collect();` … `(pending.done)(host, directory, tx);` |
| `PendingPick` 闭包签名（无 `now`） | `state.rs:167-176` | `pub(crate) type PendingPick =`<br>`    Box<dyn FnOnce(&mut dyn WorkspaceRegistryHost, Option<String>, &mut Tx) + 'static>;`<br>`pub(crate) struct PendingPickEntry {`<br>`    pub(crate) token: u64,`<br>`    pub(crate) scope: ServerScope,`<br>`    pub(crate) generation: u64,`<br>`    pub(crate) done: PendingPick,`<br>`}` |
| `pending_picks` / `dialog` / `menu` 字段 | `state.rs:320-332` | `pub(crate) dialog: DialogState,`<br>`pub(crate) menu: MenuState,`<br>`pub(crate) picked: PickedQueue,`<br>`pub(crate) pending_picks: Vec<PendingPickEntry>,`<br>`pub(crate) next_token: u64,`<br>`pub(crate) pending_scroll_wake_cancel: Cell<bool>,` … `pub(crate) drag: DragState,` `pub(crate) last_scope: Option<ServerScope>,` `pub(crate) mode_enabled: bool,` |
| 现有 focus restore 的 dialog/menu 门（模式可复用） | `features/workspace-registry/src/focus.rs:338-339` | `let dialog_closed = matches!(host.registry().dialog, DialogState::Closed);`<br>`let menu_closed = matches!(host.registry().menu, MenuState::Closed);` |
| `add_folder_in` 单次 `apply_change` 注册+展开；无 typed outcome | `actions.rs:266-291` | `pub(crate) fn add_folder_in(`<br>`    host: &mut dyn WorkspaceRegistryHost,`<br>`    scope: &ServerScope,`<br>`    directory: &str,`<br>`) -> bool {`<br>`    let now = host.now_ms();`<br>`    let changed = apply_change(host, scope, \|doc, platform\| {`<br>`        let result = doc.register(directory, platform, now);`<br>`        if !result.changed {`<br>`            return false;`<br>`        }` … `doc.set_expanded(&key, true);`<br>`        true`<br>`    });` |
| `add_folder` picker `done` 闭包当前丢弃 `_tx` | `actions.rs:358-396`（闭包 380-391，调用 390） | `done: Box::new(move \|host, directory, _tx\| {`<br>`            let Some(directory) = directory else {`<br>`                return;`<br>`            };`<br>`            if host.active_scope() != callback_scope` … `add_folder_in(host, &callback_scope, &directory);`<br>`        }),` |
| `open_draft_for` 现有 quick-new 调用点忽略 bool | `actions.rs:622-638` / `row_view.rs:107` | `pub fn open_draft_for(` … `host.open_draft_in(server, directory, tx);` / `s.open_session(&open_server, &open_id, tx);` |
| `model::register` 语义（可见复用 `changed:false`；removed 恢复 `changed:true`；无 `Restored` 类型） | `features/workspace-registry/src/model.rs:220-267` | `if self.entries[index].removed_at.is_none() { return RegisterResult { entry: Some(self.entries[index].clone()), changed: false, }; }`<br>`self.entries[index].removed_at = None;`<br>`return RegisterResult { entry: Some(self.entries[index].clone()), changed: true, };` |
| `RegisterResult` 字段 | `model.rs:58-64` | `pub struct RegisterResult {`<br>`    pub entry: Option<WorkspaceEntry>,`<br>`    pub changed: bool,`<br>`}` |
| `entry_for_key` 公共只读查询（当前在 214 行，非 CONTEXT 的 213） | `model.rs:213-218` | `/// Registry lookup by normalized key (first matching record).`<br>`pub fn entry_for_key(&self, key: &str, platform: HostPlatform) -> Option<&WorkspaceEntry> {`<br>`    self.entries`<br>`        .iter()`<br>`        .find(\|entry\| directory_key(&entry.directory, platform) == key)`<br>`}` |
| `apply_change` 候选克隆/`!changed` 零写/commit 单写 | `actions.rs:184-216` / `218-262` | `let changed = change(&mut candidate, platform);`<br>`if !changed { return false; }`<br>`commit_candidate(host, scope, candidate)` … `if commit_ok && let Some(value) = write { host.storage_write_json(STORAGE_NAMESPACE, &storage_key(scope), &value); }` |

### Adapter 与官方 flow

| 事实 | 证据 | Verbatim quote |
|------|------|----------------|
| `impl WorkspaceRegistryHost` 唯一实现方是 `App` | `apps/desktop/src/workspace/registry.rs:274` | `impl WorkspaceRegistryHost for App {`（全仓仅此一处） |
| 适配器 open 方法当前转发/丢弃结果 | `workspace/registry.rs:348-360` | `fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx) {`<br>`        <Self as crate::projects::ProjectsHost>::open_draft_in(self, server, directory, tx);`<br>`    }`<br>`fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx) {` … `crate::servers::runtime::with_server(self, server, \|s\| {`<br>`            s.clear_home_search(false, tx);`<br>`            s.open(session_id, tx);`<br>`        });` |
| `session_rows` 是 `SessionInfo`→`RegistrySession` 状态映射所在（需提取共享 helper） | `workspace/registry.rs:422-464` | `fn session_rows(&self, server: &ServerKey) -> Vec<RegistrySession> {` … `let sessions = Tracked::untracked(&self.sessions);`<br>`let recent = Tracked::untracked(&self.recent_page);`<br>`let marks = self.marks_snapshot();`<br>`sessions.iter().map(\|info\| {` … `let root = self.root_of(info.id.as_str());` … `RegistrySession { id: info.id.to_string(), uid: crate::tabs::session_uid(server, info.id.as_str()), server: server.clone(), parent_id: info.parent.as_deref().map(str::to_owned), archived: info.is_archived(), directory: info.directory.to_string(), title: info.title.to_string(), activity: recent.time(info), status: RegistryStatusCandidates::project(raw_failed, approval, input, working, raw_unread, muted), }` |
| Feature 注册：`add_close` 单钩子 + 既有 `DERIVE_TIMELINE` 顺序 | `workspace/registry.rs:577-589` | `builder.add_close("workspace_registry.close", probe::close_window);` … `.schedule(crate::tick::stage::DERIVE_TIMELINE, "workspace_registry.after_stream", \|s, now, tx\| opencode_feature_workspace_registry::after_stream(s, now, tx))`<br>`.after_all(&["tick.stream", "jobs.poll"]);` |
| `probe::close_window` 当前只关池（不调 feature dispose） | `workspace/registry/probe.rs:445-464` | `pub(super) fn close_window(app: &mut App) {` … `state.status = PoolStatus::Closed; state.enabled = false; state.epoch = state.epoch.wrapping_add(1); state.queue.clear();` |
| `CloseFn` 无 `Tx`；`add_close` 只 push（同名不 panic 但会重复执行） | `crates/opencode-kernel/src/scheduler/types.rs:48` / `scheduler/mod.rs:200-203` | `pub type CloseFn<S> = fn(&mut S);` / `pub fn add_close(&mut self, _name: &'static str, f: CloseFn<S>) { self.schedule_mut().close.push(f); }` |
| `probe.rs` 池结构：`probe_client`、`JobSpec`、`execute_native_job`、`run_work`、`drain_done`、`PROBE_POOL` slot | `registry/probe.rs:32-38,158-179,181-233,369-443` | `pub(super) static PROBE_POOL: Slot<ProbePoolSlot> = Slot::new();`<br>`fn probe_client(app: &App, server_key: &ServerKey) -> Option<opencode_kit::client::Server> {` … `struct JobSpec { server: Server, kind: JobKind, queue_epoch: u64, fallback: ProbeCompletion }`<br>`pub(super) fn run_work(app: &App, batch: ProbeBatch)`<br>`pub(super) fn drain_done(app: &App) -> Vec<ProbeCompletion>` |
| `with_server` 仅在 active 或 parked 时执行闭包，返回 `Option<R>` | `workspace/servers/adapter/checkout.rs:381-432` | `pub fn with_server<R>(s: &mut App, key: &ServerKey, f: impl FnOnce(&mut App) -> R) -> Option<R> { with_server_inner(s, key, true, f) }` … `if !s.checkout.slot.parked.iter().any(\|(k, ..)\| k == key) {` `if run_snap {` `let _ = snap::prune_closed_snaps(s);` `}` `return;` `}` |
| 官方 `ProjectsHost::open_draft_in` 复用当前 Draft 并切目录 / 否则 `new_draft_tab` | `workspace/projects.rs:307-337` | `fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx) {`<br>`        let dir = clean_dir(directory);`<br>`        if let Route::Draft(id) = &*self.route` … `if self.draft_dir() != dir { self.set_draft_project(dir); }` … `crate::servers::runtime::switch(self, server);`<br>`        *self.default_dir = dir;`<br>`        self.new_draft_tab(tx);` |
| `App::open` 返回 `()`，同步设置 route（`open_with_mode` 内 `*self.route = target_route`） | `session/meta/open.rs:326-328,473-508` | `pub fn open(&mut self, id: &str, tx: &mut Tx) { self.open_mode(id, OpenMode::Immediate, tx); }` … `if route_changed {` … `*self.route = target_route;` |
| `focus_session_entry` 签名与 touch/dock/StageHeld 行为 | `session/timeline/question.rs:109-156` | `pub(crate) fn focus_session_entry(&mut self, can_compose: bool, ring: bool, tx: &mut Tx) -> SessionEntryFocus {`<br>`let eligible = crate::auto_focus_composer(tx) && (dock_shown \|\| (can_compose && self.has_composer()));`<br>`if self.fixture_run.stage.is_some() {` … `return SessionEntryFocus::StageHeld;` |
| `auto_focus_composer` 官方 touch 策略 | `app.rs:207-212` | `/// On a touch screen (`touch_controls()`), only a direct tap inside a text field or a hardware key (`tx.by_keys()`) puts focus in the composer;`<br>`pub(crate) fn auto_focus_composer(tx: &Tx) -> bool {`<br>`    !session_view::style::touch_controls() \|\| tx.by_keys()`<br>`}` |
| `replaces_composer` 读 `LOCATION_MISSING` slot 的同步检查（异步驱动） | `session/composer/location_missing/mod.rs:275-282` | `fn gone(s: &App) -> Option<(sync::Kind, &str, &ServerKey, &str)> {`<br>`    let (kind, id, server, directory) = folder(s)?;`<br>`    let check = s.kernel.slots.get(&LOCATION_MISSING).sync.as_ref()?;`<br>`    (same_location(&check.location, kind, id, server, directory) && check.missing() && !s.dock_shown()).then_some((kind, id, server, directory))`<br>`}`<br>`pub(crate) fn replaces_composer(s: &App) -> bool { gone(s).is_some() }` |
| `Route` 变体与身份 | `shell/nav/route.rs:61-97` | `pub enum Route {` `    #[default]` `    Home,` `    Automations,` `    Session { server: ServerKey, id: String },` `    Draft(String),` `}` |
| `draft_dir()` / `update_draft_dir` / `default_dir` | `shell/tabs/actions.rs:406-428` | `pub fn draft_dir(&self) -> &str {`<br>`        match &*self.route {`<br>`            Route::Draft(id) => self.tabs.iter().find(\|t\| t.id == *id).map_or(self.default_dir.as_str(), \|t\| t.directory.as_str()),`<br>`            _ => &self.default_dir,` `        }` `    }`<br>`pub(crate) fn update_draft_dir(&mut self, dir: String) {` … `*self.default_dir = dir;` |
| Composer 内容可见且已有文本 hash 先例（`drafts.rs` 用 `Tracked::version(&s.composer)` + `text.as_str()`；`draft_has_content` 存在） | `shell/navigation/drafts.rs:84-105,153-157` / `workspace/lifecycle/restore.rs:717` | `let cell_id = rune::Tracked::id(&s.composer);`<br>`let version = rune::Tracked::version(&s.composer);` … `let title_hash = first_line_title_hash(rune::Tracked::untracked(&s.composer).text.as_str());` / `pub(crate) fn draft_has_content(&self, key: &str) -> bool { draft_has_content(self, key) }` |
| `clean_dir` 只裁剪空白/尾部，不转换斜杠 | `features/projects/src/lib.rs:151-153` | `pub fn clean_dir(raw: &str) -> String {`<br>`    path::trim(raw.trim()).to_owned()`<br>`}` |
| 本地/远程 picker 返回 server 拼写（Windows 用 `\`） | `features/projects/src/remote_picker/mod.rs:286-295` / `remote_picker/paths.rs:68` | `Ok(Some(path)) => return on_pick(h, clean_dir(&path.to_string_lossy()), tx),`<br>`if is_windows_path(path) \|\| is_windows_drive(home) { return path.replace('/', "\\"); }` |
| 现有 open flow 调用点忽略 bool（编译无 must_use 负担） | `row_view.rs:107`、`actions.rs:637` | `s.open_session(&open_server, &open_id, tx);` / `host.open_draft_in(server, directory, tx);` |
| Workspace registry 路径归一：Win32 转 `/`、盘符大写、去冗余斜杠 | `features/workspace-registry/src/path.rs:46-54,157-196` | `fn normalize_win32(input: &str) -> String {`<br>`    let folded: String = input.chars().map(\|ch\| if ch == '\\' { '/' } else { ch }).collect();` … `out.replace_range(0..1, &upper.to_string());` |

### 服务端/协议/客户端事实（Driver-A 正确性）

| 事实 | 证据 | Verbatim quote |
|------|------|----------------|
| `session.list` 端点/查询参数/响应 envelope | `packages/protocol/src/groups/session.ts:147-165` | `HttpApiEndpoint.get("session.list", "/api/session", {`<br>`        query: SessionsQuery,`<br>`        success: Schema.Struct({`<br>`          data: Schema.Array(PublicSessionInfo),`<br>`          cursor: Schema.Struct({` `            previous: Session.ListCursor.pipe(Schema.optional),` `            next: Session.ListCursor.pipe(Schema.optional),` `          }),` `        }).annotate({ identifier: "SessionsResponse" }),` |
| 查询参数语义（`parentID=null` → root；`archived=false`；`order=desc`；`limit` 默认 50；`directory` exact absolute） | `packages/schema/src/session.ts:75-109` | `order: Schema.Literals(["asc", "desc"]).pipe(Schema.optional)`<br>`parentID: Schema.Union([` ` ID,` ` Schema.Null.pipe(...encodeTo(Schema.Literal("null"))...)` `]).annotate({ description: "Filter by parent session. Use null to return only root sessions." })`<br>`archived: Schema.Literals(["true", "false"])` … `directory: AbsolutePath.pipe(Schema.optional),` |
| 服务端 directory 过滤为 SQL 精确等值 | `packages/core/src/session/store.ts:190`（list 184-237） | `if ("directory" in input) conditions.push(eq(SessionTable.directory, input.directory))` |
| 服务端创建会话时把 location 归一为 platform canonical（Windows 用 `path.win32.normalize` → `\`） | `packages/core/src/session.ts:331` + `packages/core/src/location-service-map.ts:78-86` | `const location = parent?.location ?? (input.location && LocationServiceMap.canonical(input.location))`<br>`export function canonical(ref: Location.Ref) {`<br>`  // Workspace refs can hold remote POSIX paths even on a Windows host.`<br>`  const flavor = process.platform === "win32" && !ref.directory.startsWith("/") ? path.win32 : path.posix`<br>`  const normalized = flavor.normalize(ref.directory)` … `directory: AbsolutePath.make(trailing ? normalized.slice(0, -1) : normalized),` |
| 客户端 `create_session` 原样发送 `location.directory` | `crates/opencode-kit/src/client.rs:624-631` | `pub async fn create_session(&self, directory: &str) -> Result<SessionInfo, WireError> {`<br>`        self.create(serde_json::json!({ "location": { "directory": directory } })).await`<br>`    }` |
| `SESSION_INDEX_PATH` 为 newest-500 根索引；`SESSION_GET_TIMEOUT` 15s | `crates/opencode-kit/src/client/worker.rs:29-38` / `crates/opencode-kit/src/session_ops.rs:19,387-397` | `pub const SESSION_INDEX_LIMIT: usize = 500;`<br>`pub const SESSION_INDEX_PATH: &str = "/api/session?parentID=null&archived=false&order=desc&limit=500";`<br>`const SESSION_GET_TIMEOUT: Duration = Duration::from_secs(15);` |
| `get_json_within_with` 签名（自定义 timeout + streaming decode） | `crates/opencode-kit/src/client/http.rs:507-516` | `pub async fn get_json_within_with<T: Default>(`<br>`        &self,`<br>`        path: &str,`<br>`        timeout: Duration,`<br>`        decode: impl FnOnce(&[u8]) -> Result<T, String>,`<br>`    ) -> Result<T, WireError> {` |
| `SessionInfo::parse_sessions_bytes` 接受 `[...]` 或 `{data:[...]}` envelope | `crates/opencode-kit/src/model/parse/session_wire.rs:448-452,426-431` | `pub fn parse_sessions_bytes(bytes: &[u8]) -> Result<Vec<Self>, String> {`<br>`        Self::parse_sessions_page_bytes(bytes).map(|(sessions, _)| sessions)`<br>`    }` |
| `recent.page.time(info)` 对页外/新 session 回退（供 activity 重排） | `crates/opencode-runtime/src/recent_page/page.rs:294-314` | `pub fn time(&self, session: &SessionInfo) -> i64 {` … `(None, Some((oldest, newest))) if session.created <= newest => { session.active_ms().min(oldest) }` … `_ => session.active_ms(),` |
| `SessionInfo` 公开字段（id/parent/title/directory/updated/created/outcome/browser 等） | `crates/opencode-kit/src/model/session.rs:99-124` | `pub struct SessionInfo {` `    pub id: SharedStr,` `    pub parent: OptParentId,` … `    pub title: Box<str>,` `    pub directory: InternedDir,` `    pub updated: i64,` … `    pub outcome: SessionOutcome,` `}` |
| `probe.rs` 用 `percent_encode` 编码 query；`Duration` 来自 `core::time::Duration` | `registry/probe.rs:4,61-67` | `use core::time::Duration;`<br>`format!("/api/fs/list?location%5Bdirectory%5D={}&path={}", opencode_search::query::percent_encode(l), opencode_search::query::percent_encode(directory),)` |
| `HttpApiMiddleware` 只给 per-session 端点加 `sessionLocationMiddleware`；`session.list` 直接 `session.list(ctx.query)` | `packages/server/src/handlers/session.ts:112-125` | `.handle("session.list", Effect.fnUntraced(function* (ctx) { return yield* session.list(ctx.query).pipe(` … |
| `max`/`Activity` 客户端映射：`host.rs` `RegistrySession` 字段/`session_rows` 投影是共享状态映射来源 | `host.rs:67-80`、`workspace/registry.rs:422-464` | `pub struct RegistrySession { pub id: String, pub uid: String, pub server: ServerKey, pub parent_id: Option<String>, pub archived: bool, pub directory: String, pub title: String, pub activity: i64, pub status: RegistryStatusCandidates }` |

### Story 与预算

| 事实 | 证据 | Verbatim quote / 实测 |
|------|------|----------------------|
| `VARIANTS` 当前 0..=9（无 10）；`KEYS` 触发字符 | `apps/desktop/src/stories/shell/workspace_registry.rs:18-29,47-186` | `("Scroll restore & retry", 7),` `("Availability", 8),` `("Waterline", 9),`；KEYS 触发字：`a,d,x,t,b,g,u,n,h,m,q,o,e,s,c,l,y,v,p,w` + `replay` 的 `r`（`stories/mod.rs:147-148` `Trigger::key('r', "Replay", run)`）；未占用：`i,j,k,z` |
| 主 Story 末尾注册与证据文案 | `stories/shell/workspace_registry.rs:547-553,697-699` | `if *s.fixture_run.variant == 7 \|\| *s.fixture_run.variant == 8 \|\| *s.fixture_run.variant == 9 { root = root.child(v11::panel(s, p)); }`<br>`text("Evidence\nModel/Story evidence only — in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.")` |
| `reset` 分派/fixture 与 `seed_fixture9` | `workspace_registry.rs:342,347-348` / `v11.rs:413-432` | `7 \| 8 \| 9 => v11::fixture_value(s),`<br>`if *s.fixture_run.variant == 8 { v11::seed_fixture(s); }`<br>`if *s.fixture_run.variant == 9 { v11::seed_fixture9(s); }` |
| v11 分发 guards / `reset` / `thread_local!` | `v11.rs:19-54,64-66` | `thread_local! {` … `static WL_DEMO_STEP: Cell<usize> = const { Cell::new(0) };` `}`<br>`pub(super) fn fixture_value(s: &App) -> serde_json::Value { if *s.fixture_run.variant == 9 { return fixture9_value(s); }` … `if *s.fixture_run.variant == 8 { return fixture8_value(s); }`<br>`pub(super) fn reset(_s: &App) { PREVIEW_STAGE.set(0); LAST_PREVIEW_CHANGED.set(None); reset8(); reset9(); }`<br>`pub(super) fn panel(s: &App, p: &Pal) -> El { if *s.fixture_run.variant == 9 { return panel9(s, p); }` … |
| 当前原始行数（精确 `ReadAllLines().Length`）+ 预算 | 本会话 PowerShell 实测；预算见 CONTEXT D-09 | 主 Story **699**（cap `<=720`）、`v11.rs` **504**（cap `<=520`）；feature：`actions.rs` 737、`availability.rs` 510、`state.rs` 524、`lib.rs` 559、`host.rs` 153、`sessions.rs` 492、`session_cache.rs` 433、`waterline.rs` 375、`view.rs` 600、`model.rs` 407；adapter `workspace/registry.rs` 591、`probe.rs` 464 |
| Story `StageHeld` 现状：Story stage 强制 `focus_session_entry` 返回 `StageHeld`，Story 文件中尚无该词标签 | `question.rs:126-135`；Story grep 无 `StageHeld` | `if self.fixture_run.stage.is_some() {` … `return SessionEntryFocus::StageHeld;` → variant 10 panel 需显式新增 `StageHeld` caveat 文本 |
| `v11.rs` 已有密集单行风格（variant 8/9 区）及可压缩的多行块（thread_local、imports、fixture_value、reset、panel、TraceRun、b1..b6） | `v11.rs:1-277`（variant 7 区）vs `278-504`（variant 8/9 区） | 例：`thread_local!` 块 19-30（12 行可合至约 5 行）；`fixture_value` 34-47（14 → 约 6）；`panel` 64-90（27 → 约 15）；`b6` 246-277（32 → 约 22）；`phase_tag`/count helpers/TraceRun 合计可省约 30+；估算总可回收 ~90-110 行（空白/换行 only，token 流不变） |
| 现有 `persists() == false` 标签模式 | `v11.rs:69,392,403,493,502`；主 Story `:550-553` | `let mut trace = col().key("registry-waterline-trace").w_full().gap(8.0).role("group").label("Waterline trace, model/Story fixture, persists() == false")…`<br>`text("Observation text only. In-memory fixture (persists() == false), model-only; …")` |
| 09 验证命令模式（可复用） | `09-04-SUMMARY.md:158-172`（[Build/check]）与 `PITFALLS.md:1392-1469` | `cargo check -p opencode-feature-workspace-registry --offline`；`cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`；`cargo check -p opencode-desktop --offline`；`cargo build -p opencode-desktop --offline`；`pwsh -NoProfile -File scripts/guardrails.ps1`；`pwsh -NoProfile -File scripts/web.ps1 -Check`；手动 `$code | node -` untracked 块；`git diff --cached --name-only` 空 |
| 无 `#[allow(dead_code)]` 且 feature 私有模块 `pub` 项需 re-export；无 `unused_must_use` 对普通 `bool`；`expect_used`/`unwrap_used` warn→`-D warnings` 生效 | `packages/desktop/Cargo.toml:438-457`；`08-PATTERNS.md:36` | `unused_must_use = "deny"`、`expect_used = "warn"`、`unwrap_used = "warn"`、`let_underscore_must_use = "warn"`（普通 `bool` 非 `must_use`，忽略返回值安全） |

## Architecture Patterns

### System Architecture Diagram

```
User clicks Add folder (view.rs add_folder_row on_press -> actions::add_folder)
        │
        ▼
actions::add_folder: ensure scope/hydrated, token mint, push PendingPick, host.pick_folder
        │  picker completes -> State.picked queue (token, Option<dir>) / (token, None)
        ▼
poll (INGEST_HYDRATE) -> poll_host_steps -> drain_picked (validates enabled/scope/generation/token)
        │  Some(raw_dir) -> add_open::apply_picked_directory(host, scope, server, generation, raw_dir, now, tx)
        │  None (cancel) -> closure early return, NO event, NO disposer of other attempts (D-02)
        ▼
apply_picked_directory:
  1. read pre-mutation doc (entry_for_key/registrable) => typed outcome
     AddedNew | Restored | DuplicateVisible | Rejected
  2. add_folder_in(host, scope, raw_dir)  // single apply_change: register + set_expanded(true)
        │ changed == true only for AddedNew/Restored
        ├─ DuplicateVisible / Rejected / !changed -> return (no trigger, zero write, no invalidate)
        ▼
  3. Restored -> clear memory waterline entry for dir_key (no storage write) (D-04)
  4. valid registered (AddedNew/Restored & changed):
       capture intent baseline (host read-only DTO, no prompt text)
       mint attempt from State.next_token
       transition_add_open(Registered{attempt,target,now}) -> Awaiting{due:now+10, ...} + WatchStart{due}
       execute WatchStart -> tx.wake_at_key(ADD_OPEN_WAKE_KEY, due)
       queue Driver-A one-shot read-only session fetch for raw_dir (adapter pool)
        ▲  ║  NO awaiting -> opening here (settle frame requirement)
        ║
after_stream (DERIVE_TIMELINE, after tick.stream/jobs.poll):
  availability::poll      (apply probe completions, enqueue/flush added row probe, drive FetchL/Row)
  sessions::flush_loads   (RowLoad::Requested -> Loaded from host.session_rows snapshot)
  sync_spelling
  waterline::lift
  add_open::poll          (drain Driver-A completions -> feature DTO; read state)
       ├─ mode/scope/server/generation/row-visible/attempt guard fails -> disposed (never bare return)
       ├─ deadline reached (now >= due) -> feed watch.timed-out -> Failed + WatchStop (tx.cancel_wake)
       ├─ user intent baseline changed -> disposed -> Idle + WatchStop
       ├─ dialog open || menu open || pending_picks nonempty -> defer (stay Awaiting; deadline still runs)
       ├─ availability unsettled -> wait; confirmed unavailable -> open.failed -> Failed + WatchStop
       ├─ fetch failed -> stay Awaiting until deadline (or planner-chosen open.failed; silent either way)
       └─ availability openable && SessionStore::loaded_rows(server,key)==Some && fetch rows for attempt ready
            => compute UI-03 filter/sort/cap over fetched rows -> recent_session_id
            => transition_add_open(SessionsReady{attempt, recent}) -> Opening (keep due, DO NOT WatchStop)
               effects: [OpenRecent{server, session_id}] | [OpenDraft{server, directory}]
               effect runner re-runs D-05 pre-checks -> host.open_session/open_draft_in -> bool
                  true  -> feed Opened{attempt}  -> Idle + WatchStop
                  false -> feed OpenFailed{attempt}-> Failed + WatchStop
                  (OpenDraft true also calls host.focus_composer(tx))
  scroll::drain
        │
        ▼
open_session: with_server(active) + clear_home_search(false) + App::open(raw session id)
open_draft_in: official ProjectsHost::open_draft_in(server, normalized row directory) + focus_session_entry
```

### Pattern 1: 显式纯状态机（`add_open.rs`，对齐 `scroll.rs`/`availability.rs` 模式）

**What:** `AddOpenState` 仅四个变体；`AddOpenEvent` 仅六种；`transition_add_open(&mut AddOpenState, AddOpenEvent) -> Vec<AddOpenEffect>` 纯函数，零 host/`Tx`/clock/storage 访问；effects 由 caller 在 drop `RefCell` borrow 后执行。

锁定的状态/事件/效果形状（planner 可定字段名，但语义与变体集合固定；`due` 必须存在以覆盖 `opening` 的 10s 截止）：

```rust
// packages/desktop/features/workspace-registry/src/add_open.rs (new)
pub const ADD_OPEN_TIMEOUT_SECS: f64 = 10.0;
/// Bounded add-open keyed wake (`0x7773_616f_3030_3031`), independent of focus/scroll/probe wakes.
pub(crate) const ADD_OPEN_WAKE_KEY: WakeKey = WakeKey::new(0x7773_616f_3030_3031);

#[derive(Clone, Debug, PartialEq)]
pub enum AddOpenState {
    Idle,
    Awaiting { attempt: u64, scope: ServerScope, server: ServerKey, generation: u64, dir_key: String, directory: String, query_directory: String, due: f64 /* , intent baseline */ },
    Opening { attempt: u64, scope: ServerScope, server: ServerKey, generation: u64, dir_key: String, directory: String, due: f64 },
    Failed { attempt: u64 },
}

pub enum AddOpenEvent {
    Registered { attempt: u64, scope: ServerScope, server: ServerKey, generation: u64, dir_key: String, directory: String, query_directory: String, now: f64 },
    SessionsReady { attempt: u64, recent_session_id: Option<String> },
    WatchTimedOut { attempt: u64, now: f64 },
    Opened { attempt: u64 },
    OpenFailed { attempt: u64 },
    Disposed,
}

/// Exactly 4 variants; no Toast/Dialog/Persist/Scroll variant exists by construction.
pub enum AddOpenEffect {
    WatchStart { due: f64 },      // tx.wake_at_key(ADD_OPEN_WAKE_KEY, due); same key replaces deadline
    WatchStop,                    // tx.cancel_wake(ADD_OPEN_WAKE_KEY)
    OpenRecent { attempt: u64, server: ServerKey, session_id: String },
    OpenDraft { attempt: u64, server: ServerKey, directory: String },
}
```

**Transition table（锁定的语义；`*` = 当前 variant 的 `attempt`）:**

| Current | Event | Guard | Next | Effects |
|---|---|---|---|---|
| Any | `Registered { attempt:new, .., now }` | — | `Awaiting { attempt:new, .., due: now + 10.0 }` | `[WatchStart { due }]`（同 key 替换旧 deadline；覆盖 Awaiting/Opening 快速连续 Add） |
| `Awaiting{attempt,due}` | `SessionsReady { attempt:ev, recent }` | `ev == attempt` | `Opening { attempt, .., due }`（**保留原 due，不发 WatchStop**） | `[OpenRecent \| OpenDraft]`（只发一次） |
| `Awaiting{attempt,due}` | `WatchTimedOut { attempt:ev, now }` | `ev == attempt && now >= due` | `Failed { attempt }` | `[WatchStop]` |
| `Opening{attempt,due}` | `WatchTimedOut { attempt:ev, now }` | `ev == attempt && now >= due` | `Failed { attempt }` | `[WatchStop]` |
| `Awaiting{attempt}` | `OpenFailed { attempt:ev }` | `ev == attempt` | `Failed { attempt }` | `[WatchStop]`（DC-26 confirmed unavailable 在 awaiting 就 feed `open.failed`） |
| `Opening{attempt}` | `OpenFailed { attempt:ev }` | `ev == attempt` | `Failed { attempt }` | `[WatchStop]` |
| `Opening{attempt}` | `Opened { attempt:ev }` | `ev == attempt` | `Idle` | `[WatchStop]` |
| `Awaiting` / `Opening` | `Disposed` | — | `Idle` | `[WatchStop]` |
| `Failed` | `Disposed` | — | `Idle` | `[]`（wake 已停；发 `WatchStop` 也安全） |
| `Idle` | `Disposed` | — | `Idle` | `[]`（unchanged/empty） |
| 任何不适用/过期 | e.g. stale `attempt`、`SessionsReady` in `Opening`/`Idle`/`Failed`、`Opened` in `Awaiting`、`WatchTimedOut` early (`now < due`) | — | unchanged | `[]` |

**关键纠正（相对于 `.planning/research/ARCHITECTURE.md:398-401`）:** 该旧表在 `Awaiting + SessionsReady → Opening` 发出 `[CancelWake, open]` 并在 `Opening` 说“wake already cancelled”。锁定 `DC-08` 明确“`D-AOP-3` 拒绝旧分支进 `opening` 停表”，且 AOP-07 要求 deadline 覆盖 `awaiting` 与 `opening`。因此：**进入 `Opening` 不发 `WatchStop`，wake 保持 armed 至原 `due`**；仅 `Opened`/`OpenFailed`/`WatchTimedOut`/`Disposed` 出 `WatchStop`。Option A 下 `Opening` 通常在同一边界调用内即由 `Opened`/`OpenFailed` 结束，但纯机必须仍支持 `Opening` 超时与 Story 的 `Opening` 替换/超时 trace。

**When to use:** `add_open.rs` 内本状态机；Story trace 直接构造 `AddOpenState`/事件调用 `transition_add_open`（`pub` 符号在 `lib.rs` re-export）。`transition_add_open` 与 `AddOpenState` 变体 `pub`，以便 Story 构造；内部辅助 `pub(crate)` 且在同 wave 有 caller（无 `#[allow(dead_code)]`）。

**Example（对齐 `scroll.rs:100-123` 的 `std::mem::take` + 构造 match 风格）:**

```rust
pub fn transition_add_open(state: &mut AddOpenState, event: AddOpenEvent) -> Vec<AddOpenEffect> {
    match (std::mem::take(state), event) {
        (_, AddOpenEvent::Registered { attempt, scope, server, generation, dir_key, directory, query_directory, now }) => {
            let due = now + ADD_OPEN_TIMEOUT_SECS;
            *state = AddOpenState::Awaiting { attempt, scope, server, generation, dir_key, directory, query_directory, due };
            vec![AddOpenEffect::WatchStart { due }]
        }
        (AddOpenState::Awaiting { attempt, scope, server, generation, dir_key, directory, due, .. }, AddOpenEvent::SessionsReady { attempt: ev, recent_session_id }) if ev == attempt => {
            *state = AddOpenState::Opening { attempt, scope, server, generation, dir_key: dir_key.clone(), directory: directory.clone(), due };
            vec![match recent_session_id {
                Some(session_id) => AddOpenEffect::OpenRecent { attempt, server, session_id },
                None => AddOpenEffect::OpenDraft { attempt, server, directory },
            }]
        }
        // (Awaiting/Opening + WatchTimedOut now >= due) => Failed + [WatchStop]
        // (Awaiting/Opening + OpenFailed ev == attempt) => Failed + [WatchStop]
        // (Opening + Opened ev == attempt) => Idle + [WatchStop]
        // (_, Disposed) => match previous { Idle | Failed => Idle + [], _ => Idle + [WatchStop] }
        (previous, _) => { *state = previous; Vec::new() }
    }
}
```

### Pattern 2: 添加边缘与 typed outcome（`actions.rs` 约 +2 行 + `add_open::apply_picked_directory`）

**What:** `add_folder` 的 `done` 闭包（`actions.rs:380`）当前为 `move |host, directory, _tx|` 且只 `add_folder_in`（390 行）。改为 `tx` 并委托 `crate::add_open::apply_picked_directory(host, &callback_scope, &callback_generation, &directory, now, tx)`（或捕获 callback server；签名 planner 定）。保持 `model.rs` 公共 `register`/`RegisterResult` 签名不变。

**typed outcome 只读推导（不改 `model.rs`）:**
- Pre-mutation 读 `host.registry().get(scope)` → `doc.entry_for_key(&dir_key, platform)`（`model.rs:214-218`）+ `registrable(directory, platform)`（`path.rs:64-97`）。
- `entry.removed_at.is_none()` → `DuplicateVisible`；`removed_at.is_some()` → `Restored`；`None` + registrable → `AddedNew`；不可登记/未水合/disabled → `Rejected`（在 edge 层检查 `host.registry_enabled()`、`host.registry().get(scope).is_some()`；`add_folder_in` 内 `apply_change` 已有 hydration reject + Toast，但 picker closure 入口已做 `reject_until_hydrated` 提前返回，见 `add_folder` 364-367 → `Rejected` 不会走到 driver）。
- 再调用 `add_folder_in`（单次 `apply_change`，`actions.rs:266-291`）；仅 `AddedNew`/`Restored` 且 `add_folder_in` 返回 `true` 才启动 machine（`changed == true` 条件）；`DuplicateVisible` 返回 false 且不得 invalidate in-flight attempt（D-02/DC-25）。
- `Restored` 成功且 `changed` → 清内存 `ScopeState.waterlines` 该 `dir_key` 条目（D-04；零存储写）。`DuplicateVisible` 不改水位。

**`now` 来源（P-04 级注意）:** `poll(host, now, tx)`（`lib.rs:338`）当前调用 `poll_host_steps(host, tx)` 时未传 `now`，`drain_picked` 也不收 `now`（`lib.rs:210-238`）；`prepare` 用 `Tx::default()`（clock 0.0，`lib.rs:472-476`）。**必须**把真实 `now` 传下去（扩展 `poll_host_steps(host, now, tx)` / `drain_picked(host, now, tx)` / `PendingPick` 闭包签名带 `now: f64`，并让 `prepare` 使用其 `now` 参数），或至少用真实 `tx.clock()`（`tx.clock()` 在仓库广泛使用，如 `features/workspace-tools/src/home_search.rs:40`、`session/speech/split.rs:581`）；绝不能用 `prepare` 的 0.0 作为 `registered` 时间。推荐显式传 `now`（deterministic，可与 `after_stream` 的 `now` 同源）。

**Ordering guarantee:** `apply_picked_directory` 只在 `poll`（Ingest）或 picker completion 内 feed `Registered` 并 arm wake；不得调用 `SessionsReady`/open；真正的 `SessionsReady` 在后续 `after_stream` 的 `add_open::poll` 评估（且 availability probe 至少完成一轮后）。

### Pattern 3: 就绪与可用性 settle 门（feature）

**`SessionStore::loaded_rows`（D-06，新增于 `session_cache.rs`）:**

```rust
pub(crate) fn loaded_rows(&self, server: &ServerKey, key: &str) -> Option<Rc<[RegistrySession]>> {
    if self.server.as_ref() != Some(server) || self.reload != ReloadState::Idle {
        return None;
    }
    match self.entries.get(key) {
        Some(RowLoad::Loaded { rows, .. }) => Some(Rc::clone(rows)),
        _ => None,
    }
}
```
只接受 `Loaded`（拒绝 `Unloaded`、`Requested` 即使有旧 rows）、server 匹配、`ReloadState::Idle`；**不**比较 `stamp == host.session_stamp`（`session_stamp` 含流式持续 bump 的版本，`registry.rs:119-162`；P-05）。`sessions_for(...).is_empty()`/`rows().is_some()` 禁止用于就绪判断（合法空 `Loaded` 必须走 draft 分支）。

**Availability settle 只读 helper（`availability.rs`，DC-26）:** 当前 `AvailabilityState.rows`/`queue`/`in_flight` 私有且仅 `row_forces_closed` 公开（`availability.rs:57-74`）。新增只读 helper，例如：

```rust
/// None = not settled yet (queued / in-flight / Unprobed / Probing);
/// Some(true) = openable (Available, or Inconclusive preserving prior Available);
/// Some(false) = blocked (Unavailable, or Inconclusive preserving prior Unavailable) -> feed open.failed.
pub fn row_settled(&self, key: &str) -> Option<bool> {
    if self.in_flight.contains_key(key) || self.queue.iter().any(|(k, _)| k == key) {
        return None;
    }
    match self.rows.get(key) {
        None | Some(RowAvailability::Unprobed) | Some(RowAvailability::Probing { .. }) => None,
        Some(RowAvailability::Available) => Some(true),
        Some(RowAvailability::Unavailable) => Some(false),
        Some(RowAvailability::Inconclusive { last, .. }) => Some(*last == KnownAvailability::Available),
    }
}
```

**为什么必须查 `queue`/`in_flight`:** `availability_step(EnqueueRow)` 先 `*entry = settled_of(prior)`（新键 `Unprobed.prior()==Available` → 直接写 `Available`）再入 `queue`；`promote` 只把前 4 个队列项改为 `Probing`（`availability.rs:137-147,189-204`）。仅看 `rows` 会把尚未开始探测的排队行误判为 settled `Available`，违反 DC-26“等目标行 availability settle”。同理 `BeginRound` 对全可见行先写 `settled_of(prior)`。`Inconclusive{last: Available}` 是探测超时后 settle 的“保留 prior available”，按 DC-26 继续；`Inconclusive{last: Unavailable}` 与 `Unavailable` 走 `open.failed` 静默（不调 open）。confirmed-unavailable 行保留持久 `expanded=true`（`add_folder_in` 已写，无任何 availability 写路径会清理它；`AVL-09`）。

**Settle frame:** `add_open::poll` 在 `after_stream` 中位于 `availability::poll`、`flush_loads`、`waterline::lift` 之后（D-07），所以同帧内 availability 刚 enqueue/probe 启动（`Probing` 或 `queue` 包含键）→ `row_settled` 返回 `None`，等待至少一次后续帧的 probe completion + `flush_loads`。`loaded_rows` 需 `flush_loads` 至少跑过一次，因此即使 availability 已 settle（例如恢复行 prior 状态），也至少经过 `flush_loads` 帧。

### Pattern 4: Driver-A 一次性目录会话查询（adapter `probe.rs` + `registry.rs`）

**What:** 在有效 `registered` 后对目标目录做一次有界、只读的 `GET /api/session?...`，结果回到 feature 后由 feature 做 UI-03 过滤/排序/截断。

**URL 与解析（verified）:**
- `GET /api/session?directory=<enc>&parentID=null&archived=false&order=desc&limit=50`（`DC-22`；协议字段见 `protocol/src/groups/session.ts:147-165`、`schema/src/session.ts:75-109`；`SESSION_INDEX_PATH` 同形 `worker.rs:38`）。
- 编码 `opencode_search::query::percent_encode`（`probe.rs:64`）。`directory` 查询值是 **exact absolute**（`store.ts:190` SQL `eq`）。
- 超时：`Duration::from_secs(8)`（严格 `< 10s`；`probe.rs` 用 `core::time::Duration`，`get_json_within_with` 支持自定义 timeout `http.rs:507-516`；不要用 `fetch_sessions` 的 15s `session_ops.rs:19,396`）。
- 解析：`SessionInfo::parse_sessions_bytes`（`session_wire.rs:450-452`；接受 `[...]` 或 `{"data":[...],"cursor":...}`）。**重要坑**：`get_json_within_with<T: Default>` 的 `T=Vec<SessionInfo>`（`Vec` 是 `Default`），decode 函数直接用 `SessionInfo::parse_sessions_bytes` 即可。

**目录拼写（本会话关键发现；见 P-10）:**
- 服务器 `session.list` 的 `directory` 过滤是 SQL 精确等值 `eq(SessionTable.directory, input.directory)`（`packages/core/src/session/store.ts:190`）。
- 服务端 `Session.create` 把 `input.location` 经 `LocationServiceMap.canonical` 归一（`packages/core/src/session.ts:331`）；Windows host 下 `canonical` 用 `path.win32.normalize` → **反斜杠**（`location-service-map.ts:78-86`）。
- Registry 的 `entry.directory` 经过 `normalize_win32` 转成 **正斜杠**（`path.rs:157-196`，`normalize_directory` 在 `path.rs:46-54`）。
- Picker 的原始结果（native dialog `clean_dir(path.to_string_lossy())`，`remote_picker/mod.rs:286-295`；远程 picker 在 Windows 下显式把 `/` 换 `\`，`remote_picker/paths.rs:68`）是 Windows 反斜杠拼写，与服务器 canonical 拼写一致。
- 结论：Driver-A 查询应使用 **picker 传回的原始 `directory` 拼写**（`query_directory`），不要使用 normalized `entry.directory`（`D:/...`）。feature 端仍用 `directory_key(row.directory, platform) == dir_key` 重过滤（跨拼写可匹配）。
- 但同一目录可能存在两种历史拼写（官方 Add/服务器 canonical 用 `\`；registry quick-new 传 normalized `entry.directory` 给 `open_draft_in`，`view.rs:300,444-451` → draft 目录为 `/` → 之后创建的 session 经 server canonical 仍变回 `\`? 注意 server 创建会 canonicalize，故 server DB 始终 canonical `\`；但 `session.move`/旧数据可能不同）。**建议**：attempt 内对 `query_directory`（raw）查询；若 raw 与 `entry.directory` 的 `directory_key` 相同但字符串不同（Windows `\` vs `/`），可并行发起第二次 `directory=<entry.directory>` 查询并合并去重（最多 2 个 GET、同 8s 超时、同一 attempt、仍一次性；K=4 池足够）；或至少记录单拼写边界。planner 须在 plan 中明确选一种并写进真机合成观测。

**传输/线程接线（不泄露 `Server`/`probe_client` 到 feature trait）:**
- `probe_client(app, server_key) -> Option<Server>` 在适配器持有且接收 `&App`（非 `Send`），必须在 UI 线程（`run_work` 等 `&App` 调用点）解析 `Server` 并 move 到 worker job（`probe.rs:158-179, 369-437` 已如此）。
- 复用现有 K=4 native 线程 / wasm lane `JobKind` 模式（`probe.rs:181-263`）：新增一个 job kind（如 `JobKind::SessionList { directory, query_tag }`），在 `execute_native_job`/`execute_wasm_job` 执行 `block_on_fast(server.get_json_within_with(&url, Duration::from_secs(8), SessionInfo::parse_sessions_bytes))`（`probe.rs:213,229,242,258` 同款）。RAII `ProbeReplyGuard`（`probe.rs:130-149`）保证每个 job 恰有一个完成（成功/错误/panic/取消）；错误不携带 URL/路径/error 字符串进入 feature（只留 fieldless 失败类）。
- 由于 `SessionInfo` 映射为 `RegistrySession` 需要 `&App` 官方状态源（`marks_snapshot`、`recent_page.time`、`root_of`、`session_menu` muted/unread、`run_expected`），**worker 不能做状态映射**。推荐 adapter 侧另设 raw 完成队列（在 `ProbePoolSlot`/`PoolShared` 增加 `done_sessions: Arc<Mutex<Vec<RawSessionFetch>>>`，或独立窄 slot；不新加 `App` 字段），worker push `(attempt/request tag, Result<Vec<SessionInfo>, fieldless fail kind>)`；UI 线程的新 host 方法（如 `drain_add_open_fetches(&self) -> Vec<AddOpenFetchCompletion>`）用 `&App` 的共享映射 helper 将 `SessionInfo` 投影为 `RegistrySession` 并返回 feature DTO：
  - `AddOpenFetchCompletion { attempt: u64, scope: ServerScope, generation: u64, dir_key: String, result: FetchedRows }`，`FetchedRows::Rows(Vec<RegistrySession>) | Failed`（无错误字符串）。
  - 提取 `registry.rs:422-464` 的闭包为私有 helper，例如 `fn registry_session(app: &App, server: &ServerKey, info: &SessionInfo, marks: &MarksSnapshot, recent: &RecentPage) -> RegistrySession`（保持 `RegistrySession` 的官方候选投影完全一致；`RegistryStatusCandidates` 语义不变）。
- 启动方式：`host` trait 增加窄方法（默认空实现以减少编译耦合或同 wave 实现 `App`）如 `fn request_add_open_fetch(&self, request: AddOpenFetchRequest)`（内部复用 `ProbePoolSlot` 队列；`run_work`-like `&App` 路径），或在现有 `run_probe_work` 之外加一个独立队列。取消/清理：复用 `ProbeControl::CancelQueued`（scope leave / reconnect / new attempt/dispose 可选）和 `ProbeControl::Disabled`（mode off）、`close_window`（close）；完成项在 UI 线程按 `attempt/scope/generation/dir_key` 校验，过期丢弃（不进入 feature 状态）。池队列满时（4 个 probe 在飞）新 job 排队，仍受 10s deadline 约束。
- Feature 侧 `add_open::poll` 每帧调用 `host.drain_add_open_fetches()`（或只 `Awaiting` 时调用；空成本低），把匹配当前 attempt 的 `Rows` 通过 feature UI-03 规则（`project::is_visible_row` + `directory_key == dir_key` + activity desc/id asc + cap `SESSION_LIMIT = 50`，`project.rs:13-57`）计算 `recent_session_id = rows.first().map(|s| s.id.clone())`；保存在 driver 的 attempt-keyed cache 中（`AddOpenFetched` 同时保留 re-filter 后 fetched slice 的 id 集合 `fetched_session_ids`；见 §Pattern 8 关于不写入 `SessionStore` 的理由）。`Failed` → 不进 `SessionsReady`；等 10s deadline 超时静默 `Failed`（或 planner 选择立即 feed `open.failed`；两者皆静默，见 Assumptions A2）。
- 不把 fetched rows 写入 `SessionStore`（避免与 `flush_loads` 的 `stamp` 比较/全局快照刷新冲突；见 Alternatives）。`loaded_rows` 仍需 `Some`（D-06 最低就绪守卫，且保证至少一 settle frame）；目录落在 newest-500 之外时 `flush_loads` 写入 `Loaded` 空切片，`loaded_rows == Some(empty)` 仍满足。`OpenRecent` liveness 以 fetched slice 的 `fetched_session_ids` OR `loaded_rows` 判定（`loaded_rows` 为空/省略目标时不误判 fetched `rows[0]` 消失，DC-22 blind-spot）。

### Pattern 5: `DC-23` Option A 打开与真实接受 `bool`

**Driver 侧确定性 pre-check（执行 open effect 前，全部满足才调 host）:**
- `host.registry_enabled()`
- `host.active_scope() == scope && host.active_server() == server`（保证 `with_server` 走 active 分支 `checkout.rs:415-420`，不会静默 `None`）
- `scope_generation(scope) == generation` 且 machine 仍在 `Opening` 且 `attempt` 匹配
- row 仍在 `doc.visible()`（`removed_at.is_none()`）且非 confirmed unavailable（`row_settled == Some(true)`；`is_unavailable` false）
- `dialog == Closed && menu == Closed && pending_picks.is_empty()`
- 用户意图基线未变（`host.add_open_intent()` 等于 Awaiting 捕获值；执行 effect 的同一帧自身即将产生的 route 变化发生在比较之后）
- `OpenRecent`：`session_id` 仍在当前行加载切片中（`sessions_for(scope, dir_key)` 或 driver fetch rows 的 `[0]` id 仍存在；若 vanished → feed `open.failed`；`OpenDraft`：若当前 route 是 `Draft` 且 `draft_has_content` 为真 → feed `disposed`，不调用官方 `open_draft_in`，否则官方会复用并把已编辑草稿切到目标目录（`projects.rs:309-324`，P-06））

**Adapter `bool` 返回（唯一实现 `App`，`registry.rs:348-360`）:**
- `open_session(server, session_id, tx) -> bool`:
  ```rust
  fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx) -> bool {
      if *crate::servers::runtime::active(self) != *server { return false; }
      crate::servers::runtime::with_server(self, server, |s| {
          s.clear_home_search(false, tx);
          s.open(session_id, tx);
      }).is_some()
  }
  ```
  `with_server` 只在 active 或 parked 时执行闭包并返回 `Some`（`checkout.rs:381-432`）；加 active-server 前置检查确保未走临时 checkout 且避免 `None` 恒 true 伪装。`App::open` 同步设置 route（`open.rs:326-328,500`），dispatch 接受即真实。
- `open_draft_in(server, directory, tx) -> bool`:
  ```rust
  fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx) -> bool {
      if *crate::servers::runtime::active(self) != *server || !registry_mode(self) { return false; }
      <Self as crate::projects::ProjectsHost>::open_draft_in(self, server, directory, tx);
      matches!(&*self.route, crate::Route::Draft(_)) && !crate::location_missing::replaces_composer(self)
  }
  ```
  `replaces_composer` 是异步驱动的 `LOCATION_MISSING` slot 检查（`location_missing/mod.rs:275-282`），同调用返回 true 仅当 missing 卡已接管 composer；同时 `location_missing` 若在 open 后才异步接管，driver 已进 `Idle`（不会对抗官方卡片；见 A5/真机观测）。`OpenDraft` 的 `directory` 目标是规范化行的原始绝对 directory（D-05），即 `entry.directory`；`open_draft_in` 内部 `clean_dir` 裁剪空白（`projects.rs:308`）。
- `focus_composer(&mut self, tx: &mut Tx)`:
  ```rust
  fn focus_composer(&mut self, tx: &mut Tx) {
      let _ = self.focus_session_entry(true, tx.focus_visible(), tx);
  }
  ```
  委托官方 `focus_session_entry`（`question.rs:109-156`），自动尊重 `auto_focus_composer`（touch 策略，`app.rs:210-212`）、question/permission dock 优先级、`location_missing`（`dock_shown`/`replaces_composer` 相关既有规则）、Story `StageHeld`。driver 在 `open_draft_in` 返回 true 后同一边界调用（或在后续帧 route 匹配时最多一次；planner 选其一并真机验证 0.5s/2s 保持；Story 绝不作为 prompt focus 证据）。`open_draft_in` 自身已在 eligible 分支设 `composer.focused = true`（`projects.rs:325-330`）；`focus_session_entry` 额外发 `tx.focus("prompt", ring)`（与现有 `focus.rs` 在 poll 发 `tx.focus` 的模式一致）。

**Result feedback:** `true` → 立即 feed `Opened { attempt }`（同一边界，不跨帧挂起）→ `Idle` + `WatchStop`；`false` → feed `OpenFailed { attempt }` → `Failed` + `WatchStop`（静默，无 Toast/Dialog）。每次 `Opening` 只执行一次 open effect（状态机只在进入 Opening 时发一次），不重发。

### Pattern 6: 意图基线 DTO 与防草稿劫持（D-01 / D-03）

**Adapter 只读 DTO（`host.rs`，小 `u64`/枚举，无 prompt 文本）:**
```rust
/// Read-only user-intent facts captured at valid `registered`; never contains prompt text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddOpenIntent {
    pub route_tag: u8,          // Home=0 / Automations=1 / Session=2 / Draft=3
    pub route_id: u64,          // hash of session id / draft tab id (0 for Home/Automations)
    pub tab_uid: u64,           // hash of current tab uid (0 when none)
    // 不比较整个 tabs 集合版本：sync_tab_titles 等后台标题/目录同步不是用户意图，会误取消
    pub composer_text: u64,     // hash of s.composer.text.as_str() (content revision fact; no text)
    pub draft_dir: u64,         // hash of s.draft_dir() / default_dir (catches manual dir change)
    pub draft_has_content: bool,// current draft content fact (Restore::draft_has_content or composer non-empty)
}
```
- 来源（全部本会话核实）：`Route`（`route.rs:61-73`）、`self.tabs`/`current_tab_str()`（`registry.rs:367-368`，仅当前 tab 标识；不取全 tabs 集合版本）、`s.composer.text.as_str()`（`drafts.rs:104` 同款只读访问）、`s.draft_dir()`（`tabs/actions.rs:406-411`）、`Restore::draft_has_content`（`restore.rs:717`）或 `composer_text` 非空。
- 哈希用 `std::collections::hash_map::DefaultHasher`（adapter 已在 `registry.rs:86` 使用）；只在进程内比较，不持久化。
- 不用 `Tracked::version(&s.composer)` 作唯一内容修订：`composer.focused = true` 等赋值也经过 `Tracked`（`app.rs:797`），可能把单纯焦点移动误判为内容编辑（D-01 明确焦点移动不取消）；文本内容 hash 不受焦点/光标影响。可同时保留 `composer_text`（内容 hash）作为主判据。
- 自身效果排除：Awaiting 阶段尚未有任何自身 route/composer 变化（`add_folder_in` 只改 Registry 文档/展开）；Open effect 执行前的基线比较在自身效果之前完成；`Opened`/`OpenFailed` 直接终结 attempt，不再比较基线。故自身 open 造成的 route/draft-dir 变化不会被误判。

**比较点与动作:**
- 捕获：有效 `registered` 时 `host.add_open_intent()` 存入 Awaiting（或 driver 侧 attempt-keyed）。
- `add_open::poll` 在每次 `Awaiting` 处理时比较当前 `host.add_open_intent()`：不等 → feed `Disposed`（→ Idle + WatchStop），不抢焦点、不改草稿目录。
- 另加：`Awaiting` 且 active scope/server/generation 不匹配、`registry_enabled` false、row 不再 visible → `Disposed`（显式事件，不 bare return；P-04）。
- 单击/键入/打开其他会话或草稿/切换 tab → route/tab/composer 变化 → `Disposed`。单纯焦点、滚动、行展开/折叠、拖拽不改变上述字段 → 不取消。再次打开 picker 不改这些字段，但 `pending_picks` 非空 → 仅延后（D-02）。
- `OpenDraft` 额外守卫：若 `host.add_open_intent().draft_has_content` 且当前 route 是 `Draft` → 不调用官方（会复用切换目录）；feed `Disposed`。若内容是在等待期间出现，基线比较已先触发 `Disposed`。

### Pattern 7: 生命周期清理与 wake 取消接线

| 清理点 | 现有位置 | Plan 动作 |
|---|---|---|
| 离开 Custom mode | `lib.rs:252-323 clear_disabled_state(host, tx)`（已有真实 `tx`） | 对每个 scope 的 `add_open` feed `Disposed`（或 `add_open::dispose_scope` 纯置 Idle）；任一非 Idle 则 `tx.cancel_wake(ADD_OPEN_WAKE_KEY)`；`on_mode_disabled_cleanup` 已向 probe 池发 `Disabled`（清 Driver-A 队列） |
| 切换 server scope | `lib.rs:405-459 poll_host_steps` scope-change 分支（真实 `tx`） | 对 previous/active（或所有）scope 的 `add_open` dispose；`tx.cancel_wake(ADD_OPEN_WAKE_KEY)` 一次；`on_scope_leave` 已发 `ProbeControl::CancelQueued` |
| reconnect | `sessions.rs:256-277 session_reconnected`（无 `tx`） | 在既有 `registry_mut` 块内把 `scope_state.add_open` 置 `Idle`（纯状态清理）+ bump generation（已有）；设 `State.pending_add_open_wake_cancel: Cell<bool>`（新字段，仿 `pending_scroll_wake_cancel` `state.rs:327`）由下一帧真实 `tx` 的 `after_stream`/`add_open::poll` flush `tx.cancel_wake`；或依赖迟到 wake 时状态 Idle 无效果不 re-arm（AOP-11 要求取消 pending wake，故加 pending flag 更稳） |
| 文档 hydrate / generation bump | `lib.rs:126-165 hydrate_scope`（Booted→Ready doc 不同 bump generation） | generation 变化后 driver 会把旧 attempt 视为 scope/generation 不匹配 → `Disposed`；可在 hydrate 清理块同时置 Idle 保持零延迟清理 |
| 窗口关闭 | `registry.rs:577 builder.add_close("workspace_registry.close", probe::close_window)`；`CloseFn = fn(&mut S)`（`scheduler/types.rs:48`） | 合并成单一 close hook（`add_close` 只 push，重复注册同名会执行两次）：例如在新 wrapper 或 `probe::close_window` 末尾调用 `opencode_feature_workspace_registry::dispose(app)`；`dispose(host)` 纯状态把所有 scope `add_open` 置 Idle、bump generation/token（不新增 `Tx`，运行时销毁 keyed wakes）；同时保留 probe 池关闭 |
| picker cancel `(token, None)` | `actions.rs:380-383` 闭包 `None` 早退；`drain_picked` 只消费匹配 token（`lib.rs:216-224`） | 保持 no-op：不 feed `registered`/`disposed`；`pending_picks` 被 `drain_picked` 移除后 driver 自动恢复评估（D-02） |
| 新 attempt 替换 | `apply_picked_directory` → `registered` | 旧 Awaiting/Opening 在同一 transition 被新 Awaiting 替换并 `WatchStart{due}`（同 key 覆盖 deadline）；旧 Driver-A 完成因 `attempt` 不匹配被丢弃；旧迟到 `sessions.ready`/`opened`/`open.failed`/`watch.timed-out` 被纯机忽略 |

**Wake key:** `ADD_OPEN_WAKE_KEY = WakeKey::new(0x7773_616f_3030_3031)`（"wsao0001"）；全仓 `0x7773_` grep 已确认无冲突（唯一其他 `0x7773_` 为 focus `wsfr0001`、scroll `wssr0001`、probe `wspr0001` 及 4 个 `WORKSPACE_*_WAKE_KEY` `0x7773_5f...`）。同 key `wake_at_key` 替换旧 deadline（现有 `availability.rs:451-468` 用单 key 重 arm 先例；无须额外 `ArmWake` 累加）。

### Pattern 8: 状态/调度/写入纪律

- `ScopeState.add_open: RefCell<AddOpenState>`（`state.rs` 新增字段，`ScopeState::new` 初始化 `Idle`）；`ScopeState` 不入 `PartialEq`（现有），不写 `to_json`/`WorkspaceRegistry`，无任何 `storage_write_json`/`read` 调用。
- 纯机迁移只改 `ScopeState.add_open` 内部 `RefCell`，不调用 `registry_mut()`/slot bump；只有 edges 的真实可见变化（open effect、wake 取消无 bump）才可能触及 host；`add_open` 不写 Registry 文档（D-04 的水位清理为纯内存 map remove，不写 waterline key/存储）。
- `attempt` 由 `State.next_token` mint（`wrapping_add(1).max(1)`；`state.rs:325,343`，`actions.rs:371-372` 同款）；`attempt` 非 `scope.generation`（`generation` 在 scope switch/reconnect/doc mismatch bump，与 Add 无效/替换语义不同；P-04）。
- 调度顺序固定：`after_stream` = availability → flush_loads → sync_spelling → waterline lift → **add_open::poll** → scroll::drain（D-07）；使用非短路 `|=` 确保每帧都跑。`add_open::poll` 无待处理状态时只读、无 `registry_mut`/无 `Tx` 调用、返 false。
- Fetch 结果缓存（仅 driver 需要 `recent_session_id`/通过标记）建议放在 `ScopeState` 内的 runtime 结构（如 `AddOpenDriver { state: AddOpenState, fetch: Option<Fetched { attempt, recent: Option<String> }> }`）或与 `add_open` 相邻的 `RefCell<Option<...>>`（attempt-keyed），在 disposed/terminal/新 registered 清空；避免写 `SessionStore`（`flush_loads` 会用全局快照覆盖且 `stamp` 比较会触发重载）。所有 `AddOpenState`/driver 内存态不序列化。
- Story fixture (`persists()==false`, `is_live()==false`) 下 `request_added_row` 早退（`availability.rs:262`），Driver-A 不启动（`probe.rs:370` `if !app.live() { return; }`），因此 variant 10 是纯机 trace + 内存 fixture 摘要，不能证明真机网络/耗时/焦点。

### Pattern 9: Story variant 10 与行预算策略

**append-only 约束（verified）:**
- `VARIANTS` 末尾追加 `("Add auto-open", 10)`（当前 0..=9 字节不动；`workspace_registry.rs:18-29`）。
- `KEYS` 追加一个新 `Trigger::key('<unused>', "...", |s, _| v11::advance_add_open(s))`（现有 char：`a,d,x,t,b,g,u,n,f,h,m,q,o,s,c,l,y,v,p,w` 及 replay `r`；**未占用 `i,j,k,z`**；推荐 `i`）。body 首行 variant 守卫 `if *s.fixture_run.variant != 10 { return; }`。既有 KEYS 字节不变。
- `reset` fixture 分派：`workspace_registry.rs:342` `7 | 8 | 9 => v11::fixture_value(s)` → 加 `| 10`；可在 `:349` 附近 `if *s.fixture_run.variant == 10 { v11::seed_fixture10(s); }`（若需要 seeded fixture；也可仅用 `fixture_value` 返回内存 doc 并在 panel 里做 add/restore 摘要）。
- View panel 门禁 `workspace_registry.rs:547`：把 `... == 9` 扩为含 `10`（同处一行内编辑，不新增行）。
- 新 `thread_local!` 放 `v11.rs`（如 `ADD_OPEN_DEMO_STEP`），并在 `v11::reset`（`v11.rs:49-54`）重置。
- 约束：无断言宏/`panic!`/`unwrap`/`expect`/`unreachable!`、无网络/真实存储写、无 `.cursor`/`.link`/`.selectable`、`p.text`/`p.muted`/`p.faint`、显式 `persists() == false` 与 `StageHeld` caveat（Story stage 使 `focus_session_entry` 返回 `StageHeld`，`question.rs:126-135`，不可证 prompt focus）。

**要求的纯 trace 覆盖（D-09）:**
- `9.999s` 不超时 / `10.0s` 超时（`WatchTimedOut{now:...}` 与 `due` 比较；覆盖 Awaiting 与 Opening 的 deadline）。
- `Awaiting` 与 `Opening` 被新 `registered` 替换（attempt 递增/新 deadline/旧 attempt 迟到事件忽略）。
- 旧 attempt 的迟到 `sessions.ready`/`opened`/`open.failed`/`watch.timed-out` 全忽略（state unchanged + effects empty）。
- `disposed → Idle` 后新 Add 可用；`Failed` 后新 Add 可用（fresh attempt/新 10s）。
- `AddedNew`/`Restored`/`DuplicateVisible`/`Rejected` 分流摘要；availability unavailable → `open.failed` 静默 `failed`；效果 tag 集合无 Toast/Dialog。
- 效果枚举检查可展示 `WatchStart`/`WatchStop`/`OpenRecent`/`OpenDraft` 标签并注明枚举中不存在 Toast/Dialog 变体（由类型构造保证）。
- fixture add/restore 摘要：内存 `doc`/`entries`/`expanded`/route 文本，明确 `persists()==false`、`StageHeld` 不证明 prompt focus、`not real-host persistence or human-attendance evidence`。

**行预算策略（v11 504→需 ≤520；主 Story 699→≤720）:**
- 主 Story 仅需 +2~3 行（VARIANTS 一行、KEYS 一行、可选 seed 一行；`reset` match arm/panel 门禁同处编辑不增行）→ 699+3=702 ≤720。先前 Phase 8/9 先例已证明此模式。
- `v11.rs` 只有 16 行余量，variant 10 纯 trace + panel 约需 ~60–100 行紧凑代码（参照 variant 9 约 99 行 `v11.rs:406-504`）。必须先在现有 v11 上做**仅空白/换行合并**（不改变任何 token/字符串/求值顺序）以回收 ~90–110 行：候选块 `v11.rs:1-3` doc、`7-11` imports、`19-30` thread_local、`34-47` fixture_value、`49-54` reset、`56-62` advance、`64-90` panel、`92-99` phase_tag、`101-112` counters/fx_tag、`114-140` TraceRun、`142-277` b1..b6（多行 `push`/数组/`format!` 可并到单行，参照 `278-504` 已用单行密度）。验证等价：先保存压缩前文件，写只读脚本比较 token 流（去除空白后逐字节/逐 token 相同；字符串/字符字面量内空白保留），并用 Story `--playground Workspaces/Registry --size 1280x2400` 对 variants 0..9 的 non-side tree/脚本输出与基线 SHA 逐项比对（Phase 8/9 先例：`08-PATTERNS.md:165`、`09-04-SUMMARY.md:196-206` 的 variants 0..8 non-side SHA 9/9 匹配）。**绝不运行 `cargo fmt`/`rustfmt`**（会重排/膨胀并破坏字节等价）。
- 若空白压缩回收不足，可进一步压缩既有 helper（如合并 `reset8`/`reset9`、复用 `avl_fx_tag` 风格），但仍须证明 variants 0..9 输出不变；不新建文件、不改 `stories/shell/mod.rs`/`order.rs`/主 Story 既有 `VARIANTS[0..=9]`/`KEYS` 字节。

### Recommended Project Structure

```text
packages/desktop/
├── features/workspace-registry/src/
│   ├── add_open.rs            # NEW 唯一 add_* 模块：纯 AddOpenState/Event/Effect/transition_add_open + 边缘 apply_picked_directory/poll/dispose/effect runner + ADD_OPEN_WAKE_KEY（目标 ≤310，hard ≤800；无 sibling add_*.rs）
│   ├── state.rs               # + ScopeState.add_open: RefCell<AddOpenState>；+ ScopeState::new 初始 Idle；+ State.pending_add_open_wake_cancel（可选）；现 524 行
│   ├── actions.rs             # add_folder closure _tx→tx 委托 apply_picked_directory（净 ~2 行）；add_folder_in 可改 typed outcome 或 edge 组合；现 737（≤760 target/≤800 hard）
│   ├── lib.rs                 # + mod add_open + pub use；after_stream 插入 add_open::poll（waterline lift 后、scroll drain 前）；clear_disabled_state/scope-change dispose+wake；+ pub fn dispose(host)；现 559
│   ├── host.rs                # + open_* -> bool、focus_composer、add_open_intent、request/drain add-open fetch（窄桥 DTO）；现 153
│   ├── sessions.rs            # session_reconnected 既有块置 add_open Idle + pending wake cancel flag；可选 loaded_rows 调用；现 492
│   ├── session_cache.rs       # + SessionStore::loaded_rows(server, key)；现 433
│   ├── availability.rs        # + AvailabilityState::row_settled(key)（queue/in_flight/rows 判定）；现 510
│   ├── waterline.rs           # 复用 ScopeState.waterlines 清理（D-04 可在 add_open edge 做）；现 375
│   └── model.rs               # 不改（复用 register/entry_for_key/registrable/directory_key）；现 407
├── apps/desktop/src/workspace/
│   ├── registry.rs            # + bool open_*、focus_composer、intent DTO、add-open fetch bridge 方法、共享 SessionInfo→RegistrySession helper、合并 close hook；现 591
│   └── registry/probe.rs      # + SessionList job kind + raw SessionInfo 完成队列 + 关闭/取消复用（不泄露 Server/SessionInfo 到 feature trait）；现 464
└── apps/desktop/src/stories/shell/
    ├── workspace_registry.rs  # + VARIANTS ("Add auto-open",10)、+ KEYS 新 trigger、reset match arm + panel gate；现 699（≤720）
    └── workspace_registry/v11.rs  # 先空白/换行 only 压缩（token/树等价证明），再 + 紧凑 variant 10 helpers；现 504（≤520）
```

### Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| 打开会话/草稿 | 自建 route/tab 切换 | 官方 `with_server` + `clear_home_search(false)` + `App::open`（`registry.rs:352-360`）、官方 `<ProjectsHost>::open_draft_in`（`projects.rs:307-337`） | 保留官方 tab/read-clear/selected highlight/draft reuse 语义（AOP-04/05） |
| Composer 焦点 | feature 内复制 touch/dock/missing 规则或直接 `tx.focus("prompt")` | `host.focus_composer` → `App::focus_session_entry(true, tx.focus_visible(), tx)`（`question.rs:109-156`） | 官方 `auto_focus_composer`/dock/missing 优先级；不复制 |
| 会话目录查询传输 | 新 HTTP 客户端/线程池/或 `Session::new` | 扩展 `probe.rs` 现有 `probe_client` + K=4 池 + `get_json_within_with` + `SessionInfo::parse_sessions_bytes` | 已认证 `Server` 来自 UI 线程；复用 native/wasm 双路径与取消/超时/RAII fallback；`Server::new` 读 env 密码（禁止） |
| 状态反馈 | 错误 Toast/Dialog/重试 timer | 纯 `AddOpenEffect` 无 Toast/Dialog 变体；`Failed`/`Idle` 静默；不调 `apply_change` from timer | `AOP-07/08` 静默、`notReady` Toast 风暴（P-07） |
| 就绪判定 | `rows_for().is_empty()`/`RowLoad::rows().is_some()`/`stamp == session_stamp` | 新增 `SessionStore::loaded_rows(server,key)` | `Requested` 也返 rows；合法空必须开 draft；stamp 会被流式饿死（P-05） |
| 可用性 settle | 只看 `RowAvailability`/`forces_closed` | `row_settled` 同时检查 `in_flight`/`queue`/`rows` | 排队行会被预写 `Available`（`availability.rs:137-147,189-204`） |
| 时钟/定时器 | `std::time::Instant`/`SystemTime::now`/`now_ms()` 比 deadline | 逻辑 `now: f64`（`poll`/`after_stream` 参数）+ `Tx::wake_at_key(ADD_OPEN_WAKE_KEY, due)` | wasm 时钟检查禁止 `Instant`/`SystemTime`；`now_ms` 是 wall ms 单位不同（P-04） |
| 意图/草稿事实 | 复制文本保存/字符串比较 prompt | adapter 只读 `AddOpenIntent`（hash/u64/枚举） | D-01 禁止存 prompt 文本；`drafts.rs` 已有文本 hash 先例 |
| Story 状态清除 | 新增未重置 static 或断言/panic | `thread_local!` + `reset(s)` 清；沿用 `persists()==false` 标签与 `p.text/muted/faint` | Story 约束/零断言/稳定确定性 |
| 生命周期清理 | 每处分散写/重复 `add_close` | 单一 `add_close("workspace_registry.close", merged)` + `add_open::dispose`/pending wake cancel | `add_close` 只 push（同名会跑两次）；`CloseFn` 无 `Tx` |

### Code Examples（基于本会话核实的既有模式/签名）

#### 1) 纯机模块头与 `step`（仿 `scroll.rs:1-5,100-123` / `availability.rs:1-3`）
```rust
//! Explicit UI-06 add-after-auto-open state machine and edge driver.
//! `transition_add_open` is pure: it reads only `state` + event payload (incl. logical `now`),
//! returns `AddOpenEffect` directives, and performs zero I/O, host, `Tx`, storage or clock reads.
use opencode_kit::servers::{ServerKey, ServerScope};
use rune::{Tx, WakeKey};
use crate::host::WorkspaceRegistryHost;
use crate::state::Phase;
```

#### 2) `loaded_rows`（新增于 `session_cache.rs:impl SessionStore`，对照 `RowLoad` 原文 `session_cache.rs:22-33`）
```rust
pub(crate) fn loaded_rows(&self, server: &ServerKey, key: &str) -> Option<Rc<[RegistrySession]>> {
    if self.server.as_ref() != Some(server) || self.reload != ReloadState::Idle { return None; }
    match self.entries.get(key) {
        Some(RowLoad::Loaded { rows, .. }) => Some(Rc::clone(rows)),
        _ => None,
    }
}
```
（`server` 引用 `opencode_kit::servers::ServerKey`；`ReloadState` 在 `session_cache.rs:44-49`，`sessions.rs:12` 已 re-export `pub(crate) use`。）

#### 3) `apply_picked_directory` typed outcome（不改 `model.rs` 公共签名；读 `model.rs:214-218` 的 `entry_for_key`）
```rust
pub(crate) fn apply_picked_directory(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    server: &ServerKey,
    raw_directory: &str,
    now: f64,
    tx: &mut Tx,
) {
    let platform = host.host_platform();
    let key = directory_key(raw_directory, platform);
    let outcome = {
        let reg = host.registry();
        if !host.registry_enabled() || reg.get(scope).is_none() || !registrable(raw_directory, platform) || key.is_empty() {
            AddOutcome::Rejected
        } else {
            match reg.get(scope).and_then(|doc| doc.entry_for_key(&key, platform)) {
                Some(entry) if entry.removed_at.is_none() => AddOutcome::DuplicateVisible { key },
                Some(_) => AddOutcome::Restored { key },
                None => AddOutcome::AddedNew { key },
            }
        }
    };
    if matches!(outcome, AddOutcome::Rejected | AddOutcome::DuplicateVisible { .. }) { return; }
    if !crate::actions::add_folder_in(host, scope, raw_directory) { return; }
    if matches!(outcome, AddOutcome::Restored { .. }) {
        if let Some(ss) = host.registry().scopes.get(scope) {
            ss.waterlines.borrow_mut().remove(&key);
        }
    }
    let directory = host.registry().get(scope)
        .and_then(|doc| doc.entry_for_key(&key, platform))
        .map(|entry| entry.directory.clone())
        .unwrap_or_else(|| raw_directory.to_owned());
    let intent = host.add_open_intent();
    let attempt = { let s = host.registry_mut(); s.next_token = s.next_token.wrapping_add(1).max(1); s.next_token };
    // pure step Registered{attempt, scope, server, generation, dir_key:key, directory, query_directory:raw_directory, now}
    // -> Awaiting + WatchStart{due}; execute tx.wake_at_key(ADD_OPEN_WAKE_KEY, due)
    // queue Driver-A fetch for raw_directory under attempt/scope/generation/dir_key
}
```
（注：`entry.removed_at`/`entry_for_key` 为 public `model.rs:13-19,214-218`；`waterlines` 是 `pub(crate)` `state.rs:51`；`next_token` mint 模式见 `actions.rs:369-373`；`add_folder_in` 目前 `pub(crate)` `actions.rs:266`，若改为返回 typed outcome 则此处同步简化——两种皆可，保持 `model::register` 签名不变。）

#### 4) Effect runner（drop borrow 后执行；仿 `scroll.rs:282-335` / `availability.rs:351-470`）
```rust
pub(crate) fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if host.registry().pending_add_open_wake_cancel.replace(false) {
        tx.cancel_wake(ADD_OPEN_WAKE_KEY);
    }
    if !host.registry_enabled() { /* dispose all scopes, cancel wake if any was active */ }
    // drain host.drain_add_open_fetches() (feature DTO, UI-thread mapped) -> attempt-keyed cache
    // read scope_state.add_open state + availability.row_settled + sessions.loaded_rows
    // build event (disposed / watch.timed-out / open.failed / sessions.ready) or none
    // let effects = { borrow_mut state; transition_add_open(&mut state, event) }; // borrow dropped
    // execute effects outside borrow:
    //   WatchStart{due} -> tx.wake_at_key(ADD_OPEN_WAKE_KEY, due)
    //   WatchStop -> tx.cancel_wake(ADD_OPEN_WAKE_KEY)
    //   OpenRecent{server, session_id} -> pre-check; host.open_session(..) -> feed Opened/OpenFailed
    //   OpenDraft{server, directory} -> pre-check; host.open_draft_in(..) -> if ok { host.focus_composer(tx); feed Opened } else { feed OpenFailed }
}
```
`transition_add_open` 结果写回 `RefCell` 时先比较 `next != current` 才写，避免非 due tick 的稳态 mut；steps 不调用 `registry_mut()`。返回 `bool` 仅当真实变化（真实文档/可见变化才允许一次 `registry_mut`/slot bump；纯机状态/`RefCell` 簿记不 bump — Phase 6–9 模式）。

#### 5) Driver-A decode + job（仿 `probe.rs:213,229`；不泄露 `SessionInfo` 到 feature）
```rust
// adapter workspace/registry/probe.rs
let url = format!(
    "/api/session?directory={}&parentID=null&archived=false&order=desc&limit=50",
    opencode_search::query::percent_encode(&directory),
);
let res = opencode_kit::async_task::block_on_fast(
    server.get_json_within_with(&url, Duration::from_secs(8), opencode_kit::model::SessionInfo::parse_sessions_bytes),
);
// map res -> raw completion (Ok(Vec<SessionInfo>) | fieldless Failed), RAII guard fallback; never retain url/error strings.
```
UI 线程 drain 时用共享映射（来自 `registry.rs:422-464`）：
```rust
let marks = app.marks_snapshot();
let recent = Tracked::untracked(&app.recent_page);
let rows: Vec<RegistrySession> = infos.iter().map(|info| registry_session(app, server, info, &marks, recent)).collect();
```
（`marks_snapshot()` 是 `pub(crate)` `session/meta/status.rs:161`；`recent.time(info)` 是 `pub` `recent_page/page.rs:298`；`root_of` `tabs/actions.rs:268`；`muted`/`manual`/`run_expected` 在 `session_rows` 现有闭包内。）

#### 6) Adapter open acceptance（真实 bool；`registry.rs:348-360` 更新）
见 §Pattern 5 代码（`with_server(...).is_some()`；`open_draft_in` 后 `matches!(route, Draft(_)) && !replaces_composer`）。`replaces_composer` 见 `location_missing/mod.rs:282`；`auto_focus_composer` 见 `app.rs:210-212`。

#### 7) Story variant 10 摘要标签（仿 `v11.rs:392,403,493,502`）
```rust
let preview = col().key("registry-add-open-live-preview").w_full().gap(8.0).role("group")
    .label("Add auto-open fixture summary, persists() == false")
    .child(text("Add auto-open fixture summary (persists() == false)").wrap().w_full().color(p.text))
    .child(text(format!("doc_entries=... expanded=... route=... last_outcome=... last_attempt=...")).wrap().w_full().color(p.muted))
    .child(text("Model/Story evidence only: in-memory fixture (persists() == false); Story stage holds focus (StageHeld) so prompt focus is NOT proven here; not real-host persistence or human-attendance evidence.").wrap().w_full().color(p.faint));
```
（`StageHeld` 语义见 `question.rs:126-135`；Story 文件当前无 `StageHeld` 文本，variant 10 需新增该 caveat。）

## Common Pitfalls

### P-10（新发现，高）: Driver-A `directory=` 用 registry 归一拼写 → Windows 上 SQL 精确等值必查空并误开 draft
**What goes wrong:** 若用 `entry.directory`（`path.rs:157-196` 归一为 `D:/work/x`）拼 URL，`session.list` 的 `session.list(ctx.query)` 在 SQL 做 `eq(SessionTable.directory, ...)`（`store.ts:190`），而服务端 `Session.create` 经 `LocationServiceMap.canonical`（Windows `path.win32.normalize`，`location-service-map.ts:78-86`）写入 `D:\work\x`；查询返回 0 → `sessions.ready` 判空 → 打开 draft 而非最近会话（违反 AOP-04）。相反用 `D:\work\x` 查询但 feature 用 `directory_key`（转 `/`）重过滤可正常工作。
**How to avoid:** Awaiting/Registered 保存 `query_directory` = picker 原始目录（`remote_picker/mod.rs:294` 的 `clean_dir(path)`，`paths.rs:68` 对 Windows server 已转 `\`；与官方创建拼写一致），feature 重过滤用 `directory_key`（`path.rs:58-60`）。可选：当 `query_directory != entry.directory` 且 `directory_key` 相同，并行对两拼写各发一次有界查询（max 2 GET、同 8s、同 attempt），合并去重后重排序；仍属一次性无轮询。**必须**在 plan/真机合成观测中验证（至少 Windows native 目录有旧会话时只有 1 tab 且不误开 draft；`D:` 路径与 `/` 拼写都测）。
**Warning signs:** 添加有历史会话目录却打开 draft；`GET /api/session?directory=D%3A%2F...` 返回 `{"data":[]}` 但 UI 全局索引中有该目录会话。

### P-11（新发现，高）: `Awaiting → Opening` 停表 / `open.failed` 只在 `Opening` 处理
**What goes wrong:** 照旧 ARCHITECTURE 表在 `sessions.ready` 发 `CancelWake` 会导致 `opening` 无 deadline（违反 AOP-07/DC-08 “拒绝旧分支进 opening 停表”），`Opening` 超时不可达；只在 `Opening` 匹配 `open.failed` 会让 DC-26（awaiting 阶段 confirmed unavailable → `open.failed`）无路径，卡在 Awaiting 直到超时（静默 Failed 仍发生但语义错误/可能继续 wait）；`Opening` 忽略 `registered` 会违背 AOP-09 快速连续 Add。
**How to avoid:** 按 §Pattern 1 表：`SessionsReady` 不发 `WatchStop`、保留 `due`；`OpenFailed` 在 `Awaiting` 和 `Opening` 都匹配当前 attempt → `Failed` + `WatchStop`；`WatchTimedOut` 同样在两态按 `now >= due` 生效；`Registered` 在任意态都重置为新 attempt/Awaiting；`Opened` 只从 `Opening` 匹配 → Idle + WatchStop。Story trace 必须覆盖这四点。

### P-12（新发现，中-高）: availability `EnqueueRow` 排队行看起来是 settled `Available`
**What goes wrong:** `availability_step(EnqueueRow)` 先把 `rows[key]` 设为 `settled_of(prior)`（新键 = `Available`）再入队；`promote` 只提升到 K=4（`availability.rs:137-147,189-204`）。若 settle helper 只看 `rows`，队列满时目标行被误判 settled `Available`，在探测前进入 opening（违反 DC-26）。`Probing{last:Available}` 的 `forces_closed()==false` 也不能当作 settled。
**How to avoid:** `row_settled` 同时检查 `in_flight.contains_key(key)` 与 `queue.iter().any(|(k,_)| k==key)`；`rows` 仅 `Available`/`Unavailable`/`Inconclusive` 且不在 queue/in_flight 才是 settled；`Inconclusive` 按 `last` 分类（`last==Available` 继续，`last==Unavailable` → `open.failed`）。

### P-13（已有 P-04/P-05/P-06/P-07 综合，高）: 旧机缺陷清单
- **P-04:** 不用 `scope.generation` 当 `attempt`（`state.rs:325` `next_token` mint）；timer 自 valid `registered` 起算（不是 picker 打开）；不混 `now_ms()`（wall ms）与 `now: f64`（logical seconds）；不把 `Disposed` 做成死端状态；不因 `is_current` 失败而 bare-return 卡死机器（显式 feed `disposed`）；`prepare` 的 `Tx::default()` 时钟 0.0 不用于真实 deadline（`lib.rs:472-476`）。
- **P-05:** 不把 `Requested` 当 ready（`RowLoad::rows()` 对 `Requested` 返回旧 rows，`session_cache.rs:36-42`）；不用 `sessions_for(...).is_empty()`；不要求 `Loaded.stamp == host.session_stamp`（流式 token 会饿死）；no same-poll `awaiting → opening`（`apply_picked_directory` 只 feed `Registered`；`add_open::poll` 在 `after_stream` 且依赖 availability settle + `loaded_rows`）；`OpenRecent` 执行前确认目标 session 仍在切片（消失 → `open.failed`）；旧 attempt 的迟到结果因 `attempt` 不匹配丢弃。
- **P-06:** 晚到 `open_draft_in` 会复用当前 Draft 并改目录（`projects.rs:309-324` → `update_draft_dir` 改 `tab.directory`/`default_dir`/worktree 目标而不清文本）；基线 + `draft_has_content`/route 检查先 `disposed`；`with_server` 非 active 不执行闭包（`checkout.rs:414-427`）→ pre-check `active_server()==server` + 返回真 bool；`location_missing`/touch `auto_focus_composer` 通过官方 `focus_session_entry`；Story `StageHeld` 绝不作为 prompt focus 证据；`open_session` 传 raw `session.id` 不是 `uid`（`RegistrySession.id` vs `.uid`，`host.rs:68-73`）。
- **P-07:** 不以 `drain_picked` 的 bool 触发（它对 `None` cancel 与 `add_folder_in==false` 也把 `changed` 置 true，`lib.rs:234-236`）；cancel B `(token,None)` 只 no-op（不能 `disposed` 无关 A）；`DuplicateVisible` 不触发、不改 `expanded`、零写、不失效 in-flight；`add_folder_in` 保持单闭包 register+`set_expanded(true)` 一次写（不额外 `set_expanded`/双写）；timer 路径不调 `apply_change`（避免 `reject_until_hydrated` → `toast_say` `actions.rs:177-182`）；restore 用 pre-mutation `entry_for_key` 区分 `Restored`（`RegisterResult` 无 restored 标识，`model.rs:58-64`）。

### P-14（Story/预算，高）: v11/主 Story 行帽与未跟踪新文件 guardrail 盲区
**What goes wrong:** `guardrails.ps1`（arch-check/file-size/folder-shape）只枚举 `git ls-files`（`PITFALLS.md:1392-1394`），新 untracked `add_open.rs` 不会被扫描；`v11.rs` 仅 16 行余量、主 Story 21 行余量；粗心压缩/`cargo fmt` 会改变既有 variants/KEYS。
**How to avoid:** 运行 `PITFALLS.md:1392-1469` 的手动只读 `$code | node -` untracked 检查（查 `<=800`、test attrs、`use crate::*`、forbid unsafe、folder-shape: `add_open.rs` 单单词无 `_` 不建 `add.rs`/`add/` 或其他 `add_*.rs`）；v11 先只做空白/换行合并并证明 token 流/Story 树等价（variants 0..9 non-side SHA 9/9），再加 variant 10；主 Story 仅 +2~3 行；**绝不 `cargo fmt`/`rustfmt` Story 文件**；`rg` 补刀检查 `std::time::(Instant|SystemTime)`、`#[test]`/`cfg(test)`、`#[allow(dead_code)]` 在新文件为零。

### P-15（中）: `add_close` 重复注册 / close hook 无 `Tx`
`add_close(name, f)` 把 `f` 直接 `push` 进 `Vec`（`scheduler/mod.rs:200-203`），同名重复注册会执行两次；`CloseFn<S> = fn(&mut S)` 无 `Tx`（`types.rs:48`）。因此只保留 `registry.rs:577` 的这一处 `"workspace_registry.close"`，把 `probe::close_window` 与 feature `dispose(app)` 合并（或 wrapper），不新增第二个同名注册；`dispose` 仅纯状态（置 Idle + bump generation/token），不尝试 `tx.cancel_wake`（窗口销毁时运行时丢弃 keyed wakes；README/Research 允许）。

### P-16（中）: 意图基线误报/漏报
**What goes wrong:** 用 `Tracked::version(&s.composer)` 作为唯一内容 revision 可能因 `composer.focused = true` 等自身/焦点赋值而变（`app.rs:797` 等），造成“焦点移动被误判为编辑”违反 D-01；只比较 route 不比较 composer 内容会漏掉“用户在当前草稿/会话输入框打字”（D-01 明确要取消）；只比较 `draft_has_content` 布尔会在从有内容到有内容（改字）时漏报；用已编辑草稿调用 `open_draft_in` 会切目录劫持（P-06）。
**How to avoid:** `composer_text: u64 = hash(s.composer.text.as_str())`（内容 hash，无 prompt 文本）；`route_tag/route_id` + `tab_uid` + `draft_dir` + `draft_has_content`（不含全 tabs 集合修订号：`sync_tab_titles` 等后台标题/目录同步不得触发误取消）；打开前比较；对 `OpenDraft` 额外要求当前非“已编辑 Draft”（若 `draft_has_content` true 且 route Draft → `disposed`）；自身 open 后不再比较。Story/真机需覆盖“等待期间打字 → 不劫持且不改目录”。

### P-17（中）: `open_session`/`open_draft_in` 恒 true 的假成功
**What goes wrong:** 直接把 `()` 改成恒 `true` 会让 `open.failed` 不可达（WR-06 同类错）；`with_server` 在 server 非 active 且不在 parked 时不执行闭包（`checkout.rs:422-427`），`location_missing` 接管会替换 composer（`location_missing/mod.rs:282`）。
**How to avoid:** adapter 返回真实 dispatch 接受：`with_server(...).is_some()`（+ active server 前置），`open_draft_in` 返回 `matches!(route, Draft(_)) && !replaces_composer(self)`（+ active server/`registry_mode` 前置）；driver 侧 D-05 确定性 pre-check；`true→Opened→Idle`、`false→OpenFailed→Failed` 静默；Story 可在真实 `App` fixture 上展示 `open.failed` 路径（但 Stage `fixture_run.stage.is_some()` 使 `focus` 为 StageHeld，不能证 prompt focus）。

## State of the Art

| Old Approach（旧分支/旧研究示例） | Current Approach（本 phase 锁定） | When Changed | Impact |
|---|---|---|---|
| 旧 `add-open-machine.ts`：`opening` 忽略 `registered`、`disposed` 仅 awaiting 停表 | v1.1 AOP-09/DC-08：`opening` 也接受新 `registered` 替换为新 `Awaiting`；`disposed` 从任意态回 `Idle` | 2026-12-30 v1.1 需求恢复时 | 快速连续 Add 只有最后打开；`disposed` 非死态 |
| 旧分支进 `opening` 停表 | DC-08/AOP-07：deadline 自 `registered` 起 10s 全程覆盖 `awaiting` 与 `opening`，`sessions.ready` 不重置 | v1.1 锁定 | `sessions.ready` 不发 `WatchStop`；`Opening` 可超时 |
| ARCHITECTURE 示例 `Awaiting+SessionsReady → Opening` 发 `[CancelWake, open]` | 修正为只发 open effect，wake 继续 armed 至原 due | 本研究会话发现与 DC-08 冲突 | 见 P-11 |
| 旧 render 用 `RowLoad::rows()` 或空切片判断“无会话” | `SessionStore::loaded_rows` 仅 `Loaded`+server+`ReloadState::Idle`；`stamp` 不参与相等 | P-05/DC-22 | 合法空开 draft；`Requested` 等待；不饿死 |
| Driver-B（仅内存 `Loaded` 快照，newest-500 盲区） | DC-22 Driver-A 一次只读 `GET /api/session?directory=...&parentID=null&archived=false&order=desc&limit=50`（<10s 超时）+ feature UI-03 重过滤/排序/cap | v1.1 默认锁定 | 消除最新 500 以外目录误判开 draft；需处理目录拼写（P-10） |
| `host.rs` open 方法 `()`（丢弃结果） | `DC-23` Option A：真实 dispatch 接受 `bool` + 确定性 pre-check + 静默 `open.failed` | v1.1 锁定 | `open.failed` 可达真实；无残余 timer |
| 旧 `open_draft_in` 直接对当前 Draft 复用切目录 | 意图基线 + `draft_has_content`/route 守卫；已编辑 Draft 走 `disposed` 不劫持 | D-01/D-03 | 等待期间用户打字/已编辑草稿不被改目录 |
| Story 无 variant 10；`v11.rs` 504/520 | 先空白压缩证明等价，再 append variant 10（`("Add auto-open",10)`，触发字 `i/j/k/z` 之一） | 本 phase | 保持 0..=9 字节不变、`v11.rs<=520`、主 Story `<=720` |

**Deprecated/outdated:**
- 旧 TS `transitionAddOpen` 语义（`04-add-open.md` 仅行为参考，不是治理标准）。
- `.planning/research/ARCHITECTURE.md:394-402` 的 `[CancelWake, open]` 及“wake already cancelled on entering Opening”示例（被锁定 DC-08/AOP-07 覆盖）。
- 以 `sessions_for().is_empty()`/`RowLoad::rows()`/`Loaded.stamp == session_stamp` 作就绪（P-05 禁止）。
- 用 `std::time::Instant`/`SystemTime` 或 `now_ms()` 计时（wasm 检查/P-04 禁止）。
- 新 i18n 键、Toast、Dialog、冷启动/`register()` 自动打开（out of scope）。

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Driver-A `directory=` 应以 picker 原始拼写（`query_directory`）查询，并可选择性并行查询归一拼写；feature 用 `directory_key` 重过滤 | Pattern 4 / P-10 | 若只查归一拼写：Windows 上有会话目录误判空并打开 draft（AOP-04 失败）；若只查原始拼写且历史会话为另一拼写可能漏判（需真机确认；建议并查兜底） |
| A2 | Driver-A transport 失败（timeout/HTTP error/parse）视为“未就绪”，由共享 10s deadline 到期静默 `Failed`（不额外事件）；planner 也可选立即 `open.failed` | Pattern 4 / P-11 | 若要求错误更快失败，用户等待 10s；两案均静默不误开，但 Story/真机观测期望需一致 |
| A3 | 用户已编辑当前 Draft 时 `OpenDraft` 应先 `disposed` 取消（不调用官方 `open_draft_in` 以免改目录）；`OpenRecent` 不因既有 Draft 内容取消（不修改 draft，仅切 route） | Pattern 6 / P-16 | 若产品希望已有草稿内容也阻止 OpenRecent，需要额外取消；若希望未编辑但非空草稿允许切目录，需放宽（与 D-03/防劫持冲突） |
| A4 | 阻塞/延后门 = Registry `dialog.is_open()` \|\| `menu != Closed` \|\| `pending_picks` 非空（复用 `focus.rs:338-339` 模式）；未检查官方 Settings/其它 popup（除非 host 暴露更多事实） | Pattern 6 / AOP-11 | 若官方菜单/设置打开时自动打开抢焦点，需扩展 host 只读事实；当前 registry 内部 dialog/menu + picker 已覆盖 D-02/既有 lock |
| A5 | `focus_composer` 在 `open_draft_in` 返回 true 后同一边界调用（或后续首个匹配帧一次）；`location_missing` 异步接管可能在 Idle 后发生但不与官方卡片对抗 | Pattern 5 / D-03 | 若同帧 `tx.focus("prompt")` 在 composer 挂载前被丢弃/落空，real-host 0.5s/2s 观测会发现；必要时改为下一帧一次（需状态/driver 标记，成本高） |
| A6 | Reconnect 无 `Tx` 通过 `State.pending_add_open_wake_cancel` 在下一真实 `tx` 帧取消 wake；close 无 `Tx` 依赖运行时销毁 keyed wakes | Pattern 7 | 迟到一次 wake 至多触发一次无效果帧（state Idle）不 re-arm；若必须即时取消需可写 Tx 的 reconnect 路径（当前无） |
| A7 | Driver-A 复用 `probe.rs` 现有 K=4 池，新增 job kind + raw `SessionInfo` 完成队列（在 `ProbePoolSlot`/`PoolShared` 或窄 slot）；不新增 `App` 字段 | Pattern 4 | 若 pool 槽/队列改动影响 REG-10 probe 行为（QueueStatus/epoch/cancel 交互），需在 wave 内隔离队列/测试 trace；独立窄桥为备选但有额外线程/wasm 代码 |
| A8 | `State.next_token` 与 picker/menu token 共用自增计数（`state.rs:325`, `actions.rs:371,656`）；attempt 唯一性足够 | Pattern 8 | 若担心与 picker token 语义混淆可另加 attempt 计数器，但会多字段且非必要（token 仅在 `pending_picks`/menu tag 内比较） |
| A9 | 现有 v11 的空白/换行合并可回收 ~90–110 行，足以在 `<=520` 内加入紧凑 variant 10；token 流/Story 树等价可脚本证明 | Pattern 9 / P-14 | 若不足，需进一步压缩 helper（仍保持 variants 0..9 行为字节不变）或与用户确认提高 cap；绝不可跳过等价证明或 `cargo fmt` |
| A10 | 真机合成观测中 10s 超时/焦点保持可能受 clean binary 可达性限制；按 D-09/Phase 12 规则，若不可达用隔离 HTTP 延迟代理或 `V11_TEMP_DIAGNOSTIC_HOOK`（彻底清理/重建）或诚实标 `pending` | D-09/D-10 / 证据 | 伪造/越级证据违反 ACC-01；human-attended focus/timeout 行必须保持 `pending (manual/human-attended)` |

## Open Questions (RESOLVED)

1. **Driver-A 目录拼写策略（RESOLVED 推荐; 实现时需真机确认）**
   - What we know: `session.list` 精确 SQL 等值（`store.ts:190`）；服务端 canonical Windows 用 `\`（`location-service-map.ts:78-86`）；registry 归一用 `/`（`path.rs:157-196`）；picker 原始为 `\`（`remote_picker/paths.rs:68`）。
   - Recommendation: 查询用 picker 原始 `query_directory`；若 `directory_key(query_directory)==dir_key` 且 `query_directory != entry.directory`，并行加查归一拼写并合并（max 2 GET / 8s / 同 attempt）；feature 端统一 `directory_key` 重过滤/排序/cap。若 planner 坚持单请求，采用 `query_directory`（与官方创建/服务器 canonical 一致），并在真机合成观测记录跨拼写边界。

2. **Driver-A transport 失败语义（RESOLVED 推荐：等待超时；planner 可改）**
   - What we know: requirements 只规定 ready 与 10s Silent `failed`；未规定 fetch 错误事件。
   - Recommendation: fetch 失败不产生 `sessions.ready`，由共享 10s deadline `watch.timed-out` → `Failed`（无需新事件变体）。或者若 planner 想要更快静默失败，feed `open.failed`（AOP-08 “open failure”可涵盖），但不调用 open。两者均满足静默且不改 Registry。

3. **`OpenDraft` 与已编辑当前 Draft（RESOLVED 推荐：`disposed`）**
   - What we know: `open_draft_in` 仅看 `Route::Draft(id)` 存在即复用并改目录（`projects.rs:309-324`），不清文本；D-03 说“未编辑 Draft 且意图基线未变”才复用；D-01 要求用户编辑草稿时取消。
   - Recommendation: `draft_has_content` 为真且当前 route 是 Draft → `disposed`（不调官方）；这同时覆盖 add 前已编辑与等待期间编辑两种情况。`OpenRecent` 仍可在有 Draft 内容时打开会话（不改 draft，route 切换由官方正常发生）；若产品要求更严格，可把它也纳入基线取消，但会超出 D-01 字面。

4. **阻塞/延后门范围（RESOLVED 推荐：Registry dialog/menu + pending picker；按需扩展）**
   - What we know: `focus.rs:338-339` 已用 `dialog`/`menu` closed 门；D-02 明确 `pending_picks`；AOP-11 说“open dialogs/menus defer focus-stealing steps”。
   - Recommendation: `dialog.is_open() || !matches!(menu, MenuState::Closed) || !pending_picks.is_empty()` 作为 `add_open` 延后条件（timeout 仍生效 `D-02`）。如果真实场景有官方 Settings/context menu 打开需延后，则给 `host.rs` 加只读 `ui_blocks_auto_open`（例如 `settings_open()`/全局 popup tag）但这是新增事实面，planner 评估是否必要。

5. **`focus_composer` 调用时机（RESOLVED 推荐：open 成功后同一边界调用，并可选择后续一帧一次；真机验证）**
   - What we know: `open_draft_in` 自身在 eligible 分支设 `composer.focused = true`（`projects.rs:325-330`）；`focus_session_entry` 同时 `tx.focus("prompt", ring)` 且尊重 touch/dock/StageHeld（`question.rs:109-156`）；`focus.rs` 已在 `poll` 通过 `tx.focus` 成功驱动焦点恢复（G-04-4 先例）。P-06 警告从 `INGEST_HYDRATE` 过早 `tx.focus("prompt")` 目标未挂载。
   - Recommendation: 在 `open_draft_in` 返回 true 后的同一 `add_open::poll`（DERIVE_TIMELINE，视图构建前）调用 `host.focus_composer(tx)`；若真机 0.5s/2s 显示未聚焦，可在 `Opened` 后保留一个“一次性后续帧 focus assist”标记（需在 driver 运行时保存，上限 1 帧）。Story 的 `StageHeld` 绝不作为证据。

6. **`add_folder_in` 返回 typed outcome vs edge 组合（RESOLVED：保留 `bool` + `apply_picked_directory` edge 分类 — 10-01-PLAN）**
   - What we know: `add_folder_in` 仅 `actions.rs` 内两个引用（`266` 定义、`390` add_folder closure），`pub(crate)`；改成返回 `AddOutcome` 或保留 `bool` 并在 edge 预读 `entry_for_key` 都可；`apply_change` 需要 `!changed` 零写（`actions.rs:212-214`）。
   - Recommendation: 保持 `add_folder_in -> bool` 不变（最小改动、避免影响潜在 `pub use actions::*` 语义），在 `apply_picked_directory` 先读 `entry_for_key` 分类，再调用 `add_folder_in`，仅 `AddedNew`/`Restored` && `true` 启动机器。避免改 `model.rs` 公共签名（D-08 已锁）。（RESOLVED：10-01-PLAN 采用此推荐——`add_folder_in -> bool` 不变 + `apply_picked_directory` edge 分类。）

7. **`v11.rs` 空白压缩的具体等价证明方法（RESOLVED：token-stream 等价 + variants 0..9 树 SHA 10/10 证明 — 10-03-PLAN）**
   - What we know: 需保持 `VARIANTS[0..=9]`/既有 `KEYS` 字节不变、variants 0..9 non-side tree SHA 匹配（09-04 已建立基线与脚本模式），`v11.rs` 504→≤520。
   - Recommendation: 先做 token-stream 等价脚本（去空白、保留字符串/字符字面量）并在 09 基线 binary/脚本上跑 variants 0..9 树 SHA 比对，再添加 variant 10；主 Story 仅 2~3 行新增；绝不 `cargo fmt`/`rustfmt`。（RESOLVED：10-03-PLAN 采用 token-stream 等价 + variants 0..9 非 side 树 SHA 10/10 证明，压缩后再加 variant 10。）

8. **Story variant 10 trigger 字符（RESOLVED 推荐 `i`）**
   - Used chars: `a,d,x,t,b,g,u,n,h,m,q,o,e,s,c,l,y,v,p,w,r(replay)`；unused: `i,j,k,z`。推荐 `Trigger::key('i', "Step add-open scenarios", |s, _| v11::advance_add_open(s))`，首行 `if *s.fixture_run.variant != 10 { return; }`。

## Environment Availability

Step 2.6: SKIPPED（no new external dependencies）。本 phase 仅修改现有 Rust/Story 源码；验证使用仓库已有工具链（`cargo`、`pwsh scripts/guardrails.ps1`、`pwsh scripts/web.ps1 -Check`、Node/Bun 运行 Story 脚本），与 Phase 8/9 相同，无新服务/依赖需要探测。

## Security Domain

> `workflow.security_enforcement` 未禁用（`.planning/config.json` 仅显式设置 `nyquist_validation: false`），故保留本节；范围为纯客户端 Rust 桌面/UI 功能 + 只读客户端 HTTP，无新服务器/网络暴露面。

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | 复用已有 `Server` 认证（`probe_client`/`opencode-kit`），本阶段不新建凭据或登录流 |
| V3 Session Management | no | 本阶段不建立会话状态；ticket/attempt 仅为进程内 `u64` 防陈旧，不传输/不持久化 |
| V4 Access Control | yes | `registry_enabled()` + active scope/server + scope generation + attempt 校验；只对当前 active server 目标目录做只读 `GET /api/session`（通过已有已认证 `Server`，不跨 scope/cross-server）；无 mode-off 时的读写/探测 |
| V5 Input Validation | yes | 目录经 `registrable`/`normalize_directory`/`directory_key` 校验（`path.rs:46-97`）；query 用 `percent_encode`（`probe.rs:64`）；服务端 JSON 经 `SessionInfo::parse_sessions_bytes` 严格流式解析（`session_wire.rs:450-452`）；session id 只取官方行 `RegistrySession.id`（不用户输入）；Story fixture 只用固定中性路径 |
| V6 Cryptography | no | 无新加密/哈希安全用途；意图基线 `u64` 哈希仅用于进程内相等比较，不是安全摘要，不持久化 |
| V7 Error Handling & Logging | yes | 失败静默（无 Toast/Dialog）；feature DTO 仅 fieldless 失败类，不携带 URL/路径/错误字符串（沿用 `availability.rs:24-30` `ProbeFailKind` 模式）；不 `eprintln!` 路径/凭据 |
| V8 Data Protection | yes | 意图基线绝不存 prompt 文本（只存 `u64`/枚举/布尔）；`AddOpenState`/fetch cache 不序列化、不进 `to_json`/`WorkspaceRegistry`/存储；不加新 i18n、不触官方 Projects/Tabs/Sessions 数据 |
| V11 Business Logic | yes | 显式四态六事件纯机（`AGENTS.md` state machine rule）；无冷启动/`register()` 触发；attempt 失效；防草稿劫持；deadline 不重置；`failed` 不阻塞；picker cancel token 隔离 |
| V12 Files & Resources | yes（最小） | 本 phase 不直接读文件系统；只读 `GET /api/session` 响应（8s timeout 有界）；最多 2 拼写/job（若并查）且复用 K=4 池；无新缓存增长（attempt-keyed 小 Option 清除） |

### Known Threat Patterns for {Rust desktop / Rune UI + read-only client HTTP}

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| 迟到/过期 async 完成（旧 attempt/旧 scope/reconnect）触发晚打开或串 scope | Tampering / Spoofing | 纯机只接受当前 `attempt` 的 `SessionsReady`/`Opened`/`OpenFailed`/`WatchTimedOut`；adapter fetch 标记 `attempt/scope/generation/dir_key`，feature 丢弃不匹配；`disposed` 清状态；关闭/切换清理 |
| 用户 prompt 文本泄漏到状态/DTO/日志/Story | Information Disclosure | `AddOpenIntent` 仅 `u64` hash/枚举/bool（`composer_text` hash），无 `String` 文本字段；不打印/不持久化；Story 只读内存 fixture 固定中性文本 |
| 网络 URL/凭据/路径错误串进入 feature 或日志 | Information Disclosure | `Server`/`SessionInfo`/`WireError` 留在 adapter `probe.rs`；feature DTO fieldless 失败类；URL 只拼 `/api/session` 相对路径 + `percent_encode`，不读取用户可注入 host；不 `Server::new` |
| 自动打开抢占用户正在输入的草稿/焦点（UI 劫持/数据误改） | Tampering / Repudiation | 意图基线（route/tab/composer hash/draft_dir/draft_has_content）；`OpenDraft` 已编辑 Draft → `disposed`；dialog/menu/pending picker 延后；`focus_composer` 走官方 `focus_session_entry`（touch/dock/location_missing）；自身效果不触发取消 |
| 解析恶意/损坏服务器 JSON 或超大响应 | Denial of Service / Tampering | `SessionInfo::parse_sessions_bytes` 严格解析（`Result<_, String>`）；8s `get_json_within_with`；不 `unwrap`/`expect` 解析结果（`unwrap_used`/`expect_used` under `-D warnings`）；失败静默 |
| 模式关闭/跨 scope 时仍读写或探测（隔离破坏） | Tampering | `registry_enabled()` 首行 guard（`add_folder`/`apply_picked_directory`/`poll`/`dispose`）；`on_mode_disabled_cleanup`/`on_scope_leave` 发取消；`!host.is_live()`/Fixture 不启动 Driver-A/不写存储 |
| 定时器/超时路径写入存储或弹 Toast（`notReady`） | Tampering / DoS | 纯机 effects 无 Persist/Toast/Dialog；timer 不调 `apply_change`/`storage_write_json`；`add_open::poll` 仅读 + 纯状态（`RefCell`），不 `registry_mut` |
| 静默失败需求被错误对话框/重试循环破坏 | Spoofing / Repudiation | 无 Toast/Dialog 变体；无重试 timer；单 `ADD_OPEN_WAKE_KEY` 替换不积累；失败即 Idle/Failed 可用 |
| 未跟踪新文件绕过 `git ls-files` guardrails（超 800 行/测试/通配/unsafe/folder-shape） | Tampering | 手动只读 untracked `.rs` 检查（`PITFALLS.md:1392-1469`）+ `rg` 补刀；`add_open.rs` 单单词无 `_`；`#![forbid(unsafe_code)]` 保持于 feature `lib.rs` |
| Story fixture 声称真机持久化/焦点证据（证据造假） | Repudiation | `persists()==false` + `StageHeld` caveat 文案；变体 10 只做 model/Story；human-attended row 保持 `pending (manual/human-attended)`；无断言/panic |
| 引入新依赖/修改核心/协议/服务器或 `App` 字段 | Tampering / Supply Chain | 零新依赖（无 Cargo.toml/lock diff）；仅 `packages/desktop` 内 feature/adapter/Story；`struct App` 字段数不增（`StateSlots`/既有槽）；不触 `packages/core\|server\|protocol\|schema\|tui`/Rune rev |
| 未清理临时诊断/代理/脚本或 `git add` 残留 | Repudiation | 诊断 hook（如需要）用后 `rg` 0 命中 + clean rebuild；临时脚本/JSON 在批准外部 temp 且删除；`git diff --cached --name-only` 空、零 commit |

## Project Constraints (from AGENTS.md)

来源于仓库根 `AGENTS.md`、`packages/desktop/AGENTS.md`、`packages/desktop/ARCHITECTURE.md`（以及与 Phase 10 直接相关的既有阶段约束）：

- **响应/文档语言:** 默认中文（技术术语、代码、路径、标识符保持英文）；新/改文档 UTF-8 无 BOM。
- **最小改动 / 范围:** 仅改当前任务所需；不做无关 cleanup/refactor/格式化/重命名/优化；改前先读文件；不新增测试；不新增依赖；不改 `packages/core`/Protocol/Server/Schema/TUI/官方 Projects/Tabs/Sessions/HIST/`requirement-v2.md`/`requirement.md`/参考图；不新增 i18n 键、Toast、Dialog、冷启动自动打开、`register()` 触发；不新增 `struct App` 字段（用 `StateSlots`/既有槽）。
- **Git:** **绝不 `git add` 或 `git commit`**（全局规则；`commits: 0`）；不动 branch；产物留工作树；验证只读。
- **零自动化测试:** `packages/desktop` 无任何 `#[test]`、`#[cfg(test)]`、`tests.rs`/`*_tests.rs`/`*_test.rs`/`tests/`、mock、fuzzer、golden/snapshot、bench；不运行 `cargo test`/`bun test`；验证靠 build/Story/fixture/real-host 观测。
- **守护命令（cwd = `packages/desktop`，严禁仓根 `--manifest-path`；串行避免 Cargo lock 争用）:**
  - `cargo check -p opencode-feature-workspace-registry --offline`
  - `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`（零 `#[allow(dead_code)]`）
  - `cargo check -p opencode-desktop --offline`（native `Send` 校验）
  - `cargo build -p opencode-desktop --offline`
  - `pwsh -NoProfile -File scripts/guardrails.ps1`（必须 `guardrails: ok (14/14 passed ...)`）
  - `pwsh -NoProfile -File scripts/web.ps1 -Check`（`web clock: ... no std::time::Instant or SystemTime::now`）
  - 手动只读 untracked `.rs` 检查（`PITFALLS.md:1392-1469` 的 `$code | node -`）因新 `add_open.rs` 未 `git add` 不在 `git ls-files` 扫描范围；验证 `<=800` 行、无测试属性/路径、无 `use crate::*`、`features/*/src/lib.rs` 有 `#![forbid(unsafe_code)]`、folder-shape 无前缀家族（`add_open.rs` 单单词安全，不建 `add.rs`/`add/`/其它 `add_*.rs`）。另 `rg` 检查 `std::time::(Instant|SystemTime)`、`#[\s*(test\b|cfg(...test...))`、`#[allow(dead_code)]` 均零命中。
- **行预算:** 所有触及 `.rs` 目标 `<=760`、绝对硬顶 `<=800`（`arch-check` Rule 8；未跟踪文件靠手动检查）；`v11.rs <= 520`（当前 504）；主 Story `<= 720`（当前 699）；`actions.rs` 当前 737，保持 `<=760`（净 ~2 行）；不要运行 `cargo fmt`/`rustfmt` 于 Story 文件。
- **Rust/结构约定:** `#![forbid(unsafe_code)]` feature crate；不 alias/star imports；避免 `else`（early return）；`const` 优先；不 `unwrap`/`expect`/`panic`/`assert`；显式 state machine（无 bool/Option 组合编码状态）；`ScopeState` 内部 `RefCell` 簿记不触发 `registry_mut()`/slot bump（只有真实可见变化单次提交）；不接触 `to_json`/`PartialEq`/存储 schema；测试/中间文件清理；临时文件放批准外部 temp 并清理。
- **wasm/时钟:** 不得在 browser build 使用 `std::time::Instant`/`SystemTime::now`（`web-clock`）；需要时钟用逻辑 `now: f64` / `rune::time::Instant`（feature 只用 `now` 参数）；`Duration` 用 `core::time::Duration` 允许。
- **追踪/性能:** `Tracked::untracked` 读官方源；不每帧 hash 粗粒度大结构；不增加每帧 `registry_mut`；`struct App <= 94` effective fields（当前 93/94，见 `09-04-SUMMARY.md:164`，不新增字段）；无 `#[allow(dead_code)]`（clippy `-D warnings` 含 `unwrap_used`/`expect_used`/`let_underscore_must_use`/`disallowed_methods`）。
- **隐私/证据:** 无个人路径（`/Users/<name>`）、真实 session ID、凭据、`*.ts.net`（除 `*.example.ts.net`）；用中性 `ses_v10_*`、`D:\work\...`/`/work/...`；证据类别严格分级（`[Model/Story — persists()==false]`、`[Build/check]`、`[Code audit]`、`[Real-host — synthetic-attendance]`、`[Real-host — diagnostic-build synthetic-attendance]`、`[Real-host — human-attended]`），禁止跨级升级；human-attended focus/timeout 行保持 `pending (manual/human-attended)`；必须诚实标注 `lift`/timeout 未观测（如未观测）。
- **官方一致性:** 不复制官方 bug；保持 `open_session`/`open_draft_in`/`focus_session_entry`/`auto_focus_composer` 官方语义（`AGENTS.md`: match official behavior with source citations）；不编辑官方 `shell/tabs/actions.rs` 等行为由官方 flow 承担。

## Sources

### Primary (HIGH confidence — 本会话 `Read`/grep 核实)
- `packages/desktop/features/workspace-registry/src/{host.rs,state.rs,actions.rs,lib.rs,sessions.rs,session_cache.rs,availability.rs,waterline.rs,scroll.rs,focus.rs,view.rs,row_view.rs,model.rs,path.rs,project.rs}`（读取本会话当前工作树；引用见 §Verified Source Facts）
- `packages/desktop/apps/desktop/src/workspace/registry.rs` / `registry/probe.rs` / `workspace/projects.rs` / `workspace/servers/adapter/checkout.rs` / `session/meta/open.rs` / `session/timeline/question.rs` / `app.rs` / `session/composer/location_missing/mod.rs` / `shell/nav/route.rs` / `shell/tabs/actions.rs` / `shell/navigation/drafts.rs` / `workspace/lifecycle/restore.rs`
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` + `workspace_registry/v11.rs` + `stories/mod.rs`
- `packages/desktop/crates/opencode-kit/src/{client/http.rs,client/worker.rs,client.rs,session_ops.rs,model/session.rs,model/parse/session_wire.rs,servers/key.rs}`、`crates/opencode-runtime/src/recent_page/page.rs`、`crates/opencode-kernel/src/scheduler/{mod.rs,types.rs}`、`packages/desktop/Cargo.toml`
- `packages/protocol/src/groups/session.ts`、`packages/schema/src/session.ts`、`packages/core/src/session/store.ts`、`packages/core/src/session.ts`、`packages/core/src/location-service-map.ts`、`packages/server/src/handlers/session.ts`、`packages/server/src/location.ts`
- `.planning/phases/10-ui-06-driver/10-CONTEXT.md`、`.planning/REQUIREMENTS.md`、`.planning/STATE.md`、`.planning/research/{SUMMARY.md,ARCHITECTURE.md,PITFALLS.md}`、`.planning/phases/{08-reg-10-row-open/08-PATTERNS.md,09-ui-05-show-more/09-PATTERNS.md,09-ui-05-show-more/09-VERIFICATION.md,09-ui-05-show-more/09-04-SUMMARY.md,09-ui-05-show-more/09-SECURITY.md}`、`docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md`、`docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/04-add-open.md`、`packages/desktop/{AGENTS.md,ARCHITECTURE.md}`、根 `AGENTS.md`

### Secondary (MEDIUM confidence)
- 无外部 Web/Context7 查询；所有结论来自本仓当前工作树/既有 planning 记录。设计中未实现的接口/时序（Driver-A bridge DTO、settle helper、intent DTO、focus timing）为基于已核实模式的推演，标 `[ASSUMED]`/Assumptions。

### Tertiary (LOW confidence)
- 无。未实测项（real-host Windows 目录拼写、10s 超时、prompt 焦点保持、Story 压缩后 token 等价）已在 Assumptions/Open Questions 说明，需在 plan Wave/real-host 观测确认。

## Metadata

**Confidence breakdown:**
- Standard Stack: HIGH — 零新依赖；所有 crate/API 本会话源码核实。
- Architecture: HIGH（现有接缝/状态机/调度/生命周期）— MEDIUM（Driver-A 传输/拼写策略、intent baseline 载体、focus timing 属设计决策，需真机/实现验证）。
- Pitfalls: HIGH — P-04..P-07 逐条源码核实；新增 P-10/P-11/P-12/P-14/P-15/P-16/P-17 有本会话源码证据（`store.ts:190`/`location-service-map.ts:78-86`/`availability.rs:137-147`/`ARCHITECTURE.md:398-401` vs `REQUIREMENTS.md` DC-08）。

**Research date:** 2027-01-01
**Valid until:** 2027-01-31（30 天，稳定仓库源码；若上游服务器/Protocol 或 `packages/desktop` 相关接缝改动需重新核对）

*Phase: 10-UI-06 添加后自动打开显式状态机与边缘 driver*
*Research completed: 2027-01-01*