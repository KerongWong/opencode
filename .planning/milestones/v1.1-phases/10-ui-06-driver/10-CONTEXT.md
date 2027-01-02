# Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver - Context

**Gathered:** 2027-01-01
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 10 delivers UI-06 add-after-auto-open (`AOP-01`..`AOP-12`, `DC-24`/`DC-25`/`DC-26`, `DC-22`/`DC-23` planner defaults, `DC-08`/`DC-09`) inside `packages/desktop` only:

1. New single-word feature module `packages/desktop/features/workspace-registry/src/add_open.rs` (the only `add_*` module) owning the explicit pure state machine `transition_add_open` over exactly four states `idle` / `awaiting` / `opening` / `failed`, handling only events `registered` / `sessions.ready` / `watch.timed-out` / `opened` / `open.failed` / `disposed`, and returning explicit effects (`watch.start` / `watch.stop` / `open.recent` / `open.new` equivalents). The transition performs zero I/O, storage writes, timers, `Tx`, clock reads, or open calls; effects contain no Toast/Dialog/Persist/Scroll variants by type construction. The module also owns `ADD_OPEN_WAKE_KEY` and the edge driver helpers (`apply_picked_directory`, poll/drain, effect runner, disposal).
2. Typed picker outcome (`AddedNew` / `Restored` / `DuplicateVisible` / `Rejected`) derived read-only from the document before mutation without changing the public `model::register` / `RegisterResult` shape. Only `AddedNew` and `Restored` (`changed == true`) start auto-open; duplicate visible Add is silent reuse with no trigger, no `expanded` change, no storage write, and no invalidation of an in-flight attempt; picker cancel, unregistrable path, and pre-hydration rejection never start. Add/restore still auto-expand and persist `expanded` in the single registration document write; restore preserves original `title`/`order`/`createdAt` and clears `removedAt`.
3. Edge driver with `DC-22` Driver-A (one-shot read-only `session.list` for the exact directory) and `DC-23` Option A (deterministic pre-checks + host open dispatch acceptance result). `awaiting` waits for genuinely ready session data for the current attempt AND the target row's availability probe to settle within the same 10s logical deadline; confirmed `Unavailable` feeds `open.failed` silently without calling open; available or `Inconclusive` carrying prior available proceeds. With sessions, opens `rows[0]` (activity-desc, id-asc) through official `open_session` using the raw session id; with zero sessions, opens an official `open_draft_in` draft with composer input focus without creating a server session until first send. No Registry order/title/expanded mutation.
4. Anti-draft-hijack / user-intent guard: capture a small read-only intent baseline at valid `registered` (route/tab identity, active composer/draft content revision, active server/scope/generation — never prompt text); explicit user-intent changes cancel via `disposed` (`Idle` + stop watch) without stealing focus or changing the user's draft directory. Dialogs, menus, and an open folder-picker defer focus-stealing steps within the remaining 10s deadline. Cold start, hydration completion, and model-level `register()` never auto-open.
5. Silent bounded behavior and lifecycle cleanup: 10s deadline from valid `registered`, not reset by `sessions.ready`; timeout or open failure transitions silently to `failed` with no error dialog/toast and sidebar immediately usable; rapid consecutive Adds replace prior `awaiting` or `opening` attempts (new `attempt`, new 10s deadline, stale events ignored); `disposed` / mode-off / scope switch / reconnect invalidation / window close / picker-token isolation clean up resources and prevent late opens; `failed` never blocks a subsequent Add or manual actions.
6. Story `Workspaces/Registry` appends variant `10` `("Add auto-open", 10)` with a deterministic pure `transition_add_open` trace and a fixture add/restore summary labeled `persists()==false` / `StageHeld` caveat; existing variants `0..9` and existing `KEYS` stay untouched; `v11.rs <= 520` and main Story `<= 720` raw lines.
7. Evidence discipline: build / feature clippy `-D warnings` / `pwsh scripts/web.ps1 -Check` / `pwsh scripts/guardrails.ps1` 14/14 / manual read-only untracked `.rs` check; Story and real-host synthetic observations recorded separately; human-attended focus/timeout rows remain `pending (manual/human-attended)`; zero automated tests under `packages/desktop`; zero `git add`/`git commit`.

Out of scope: Phase 11 independent orphan `expanded` maintenance and `04-IN-01` helper/`version` cleanup; Phase 12 bounded evaluations (`BootedDirty`/Web Phase 4/`HostPlatform`), layered acceptance, and single-owner bookkeeping reconciliation; cold-start auto-open at app launch; any change to official Projects/Tabs/Sessions/Projects/Sessions data, `packages/core`, Protocol, Server, Schema, TUI, or pinned Rune `591bc516`; new dependencies, new `struct App` fields, or new automated tests; new i18n keys or Toast/Dialog UI for UI-06.

</domain>

<decisions>
## Implementation Decisions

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

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase requirements & roadmap
- `.planning/REQUIREMENTS.md` — AOP-01..AOP-12 全文、`DC-24`/`DC-25`/`DC-26`、Resolved decision summary（`DC-08`/`DC-09`/`DC-22`/`DC-23`）、Out of Scope、Traceability
- `.planning/ROADMAP.md` — Phase 10 章节（Goal / Requirements / Hygiene must-haves / 5 条 Success Criteria / Research flag）与 Cross-Phase Hard Guardrails、Sidebar evidence classes
- `.planning/PROJECT.md` — Core Value、Constraints、Locked Decisions `<decisions>`、v1.1 scope supersession
- `.planning/STATE.md` — 当前完成状态、既有决策、Operator Next Steps、guardrails

### Product & design specs
- `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` §UI-06（lines 191–195）、A10（line 310） — 用户行为规范（旧分支状态机参考，受 v1.1 锁定决策覆盖）
- `docs/changes/20261225-workspace-registry-v2-remake/requirement.md` — 原始行为基线（UI-06 不在此文件，用于整体约束）
- `docs/designs/workspace-registry-v2-staged-implementation.md` — D3 UI-06 原延期条款与 v1.1 恢复背景
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/04-add-open.md` — 旧分支 UI-06 行为参考（**不是**治理标准；凡与 `requirement-v2.md`/`REQUIREMENTS.md`/本 CONTEXT 冲突以本 CONTEXT 与锁定决策为准）

### Research, decisions & pitfalls
- `.planning/research/SUMMARY.md` — UI-06 可观察契约、就绪/打开失败边界（lines 151–162）、`DC-08`/`DC-09`/`DC-22`..`DC-26` 决策表（lines 189–207）、Phase 10 Delivers/Avoids（lines 250–255）、Codebase refs
- `.planning/research/ARCHITECTURE.md` — §1B UI-06 `add_open.rs` 状态机/过渡表、会话就绪、effect runner、disposed 清理（lines 337–418）；§2 UI-06 流程（lines 1052–1126）；调度槽位与 `after_stream` 顺序
- `.planning/research/PITFALLS.md` — P-04..P-07 UI-06 状态机/driver 失真、用户意图防草稿劫持、超时/就绪陷阱；untracked `.rs` 检查（§1.1）与证据纪律
- `.planning/research/FEATURES.md` — UI-06 需求溯源与开放决策背景
- `.planning/research/STACK.md` — 零新依赖、运行时约束、`Server` HTTP 客户端事实

### Prior phase seams & conventions
- `.planning/phases/09-ui-05-show-more/09-CONTEXT.md` — 水位线 `effective`/`stored`/`auto_high`/`required`、生命周期清理、`render_sessions` 切片、Story variant 9 预算与 fixture 模式
- `.planning/phases/08-reg-10-row-open/08-CONTEXT.md` — `availability.rs` 纯机/`ScopeAvailability`、`RowAvailability` settle、`row_open`/`open_keys`/`rendered_sessions_for` 接缝、`probe.rs` K=4 桥与 `after_stream` 顺序
- `.planning/phases/08-reg-10-row-open/08-UI-SPEC.md` — 跨阶段边界、Story variant 8 合同/预算、a11y/focus/token 约定
- `.planning/phases/07-scrollstate-after-stream-dialogstate-apply-change/07-CONTEXT.md` — `after_stream` 两阶段调度、`DialogState` 穷尽 helper、`apply_change` 候选 clone、wake 清理模式、文件预算
- `.planning/phases/07-scrollstate-after-stream-dialogstate-apply-change/07-UI-SPEC.md` — focus/token/Story 约定
- `packages/desktop/AGENTS.md` — no tests、guardrails、explicit state machines、StateSlots、行预算规则
- `packages/desktop/ARCHITECTURE.md` — 文件归属、wiring、`StateSlots`/slot 约定、app fields/guardrails

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `packages/desktop/features/workspace-registry/src/actions.rs:266` — `pub(crate) fn add_folder_in(host, scope, directory) -> bool` 当前单次 `apply_change` 内 `register` + `set_expanded(true)`，成功后调用 `sessions::expanded_changed` 与 `availability::request_added_row`；`:358` `add_folder` 的 picker `done` 闭包当前 `_tx` 未用，Phase 10 改为把 `tx` 传入并委托 `add_open::apply_picked_directory`；`:637` `open_draft_for` 已有 unavailable/health guard，复用 `quick_new_disabled`。
- `packages/desktop/features/workspace-registry/src/model.rs:220` — `register(directory, platform, now_ms) -> RegisterResult { entry, changed }` 已区分新登记/恢复 vs 已可见（`changed=false`）；`model.rs:213` `entry_for_key`、`path.rs` `registrable`/`directory_key`/`normalize_directory`；restore 保持 `title/order/created_at`、清 `removed_at`（`model.rs:237-241`）；无匹配/无效/重复的 no-op 语义已有测试基线（Story）。
- `packages/desktop/features/workspace-registry/src/state.rs:45` — `ScopeState { phase, generation, scroll, sessions, availability, waterlines, spelling_checked, spelling_stamp, focus_restore }`，`ScopeState::new` 单构造器；新增 `add_open: RefCell<AddOpenState>` 初始 `Idle`。`State.next_token`（`state.rs` `State` 字段/`Default`）用于 mint 唯一 token/`attempt`；`state.rs:363` `is_unavailable`、`:370` `row_open`、`:427` `waterline_for`、`:434` `sessions_for`、`:443` `rendered_sessions_for`。
- `packages/desktop/features/workspace-registry/src/session_cache.rs:23` — `RowLoad::{Unloaded, Requested { stamp, rows }, Loaded { stamp, rows }}`、`ReloadState`、`SessionStore`（`server: Option<ServerKey>`、`entries`、`reload`）；`rows_for` 对 `Requested` 也返回旧 rows（不可用于就绪）；新增 `loaded_rows(server, key)` 只认 `Loaded` + server 匹配 + `ReloadState::Idle`。
- `packages/desktop/features/workspace-registry/src/sessions.rs:57` — `expanded_changed`；`:120` `session_event`；`session_reconnected` 在既有块里 bump generation/清 store/重置 reload；`:410-491` `flush_loads` 将 `open_keys` 中 `Requested` 行从 `host.session_rows` 装入 `Loaded` 并 bump rows_generation。Phase 10 在 `session_reconnected` 既有清理块里 dispose `add_open`。
- `packages/desktop/features/workspace-registry/src/availability.rs` — 纯 `availability_step` / `AvailabilityState` / `RowAvailability::{Unprobed, Probing{last}, Available, Unavailable, Inconclusive{kind,last}}` / `forces_closed()` / `prior()`；`ScopeAvailability` runtime 壳（`cycle: Idle/FetchingL/ReadyL/LFailed/Fixture`）；`request_added_row` 已在 add/restore 后入 `pending_single` 并触发单行探测；`poll` 在 `after_stream` 内运行并把 probe completions 应用到 machine。DC-26 需要读取目标行 availability 是否 settle 及结果（可在 `State`/`ScopeAvailability` 添加只读 helper，不改变现有 `row_forces_closed` 语义）。
- `packages/desktop/features/workspace-registry/src/lib.rs:338` `poll`（INGEST_HYDRATE：cleanup/scope switch/hydrate/drain_picked/focus restore）；`:347` `after_stream`（DERIVE_TIMELINE，当前顺序 availability::poll → sessions::flush_loads → sync_spelling → waterline::lift → scroll::drain）；`:252` `clear_disabled_state`；`:374` `poll_host_steps` scope-change block；`lib.rs` 需要插入 `add_open::poll` 到 waterline lift 之后、scroll::drain 之前，并在 cleanup/scope switch 处理 dispose/wake cancel。
- `packages/desktop/features/workspace-registry/src/host.rs:85` — `WorkspaceRegistryHost`（唯一 `App` 实现 `apps/desktop/src/workspace/registry.rs:274`）；当前 `open_draft_in`/`open_session` 返回 `()`（`:114-115`），`server_unavailable_for_draft`/`run_probe_work`/`drain_probe_completions` 已有；Phase 10 加 bool 返回（或窄 try 方法）、`focus_composer`、意图/草稿修订只读 DTO；`ProbeBatch`/`ProbeCompletion` 等桥 DTO 在 `availability.rs` 中已 `pub` 并 crate-root re-export，且故意不 derive Debug/Clone。
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — `:348` `open_draft_in` 直接转发 `ProjectsHost::open_draft_in`；`:352` `open_session` 走 `with_server` + `clear_home_search(false)` + `s.open`（当前丢弃返回值，需返回真实 dispatch 接受）；`:422-464` `session_rows` 用 `Tracked::untracked(self.sessions)` + `recent_page` + `marks_snapshot` + `RegistryStatusCandidates::project` 投影 `RegistrySession`；`:533` `RegistryFeature::register` 已在 `:577` 注册 `add_close("workspace_registry.close", probe::close_window)`（需与 feature `dispose` 合并/扩展，避免同名冲突）；`:583-589` 注册 DERIVE_TIMELINE `.after_all(&["tick.stream", "jobs.poll"])`；`probe.rs`（464 行）持有 K=4 有界 probe 池与 `probe_client`。
- `packages/desktop/features/workspace-registry/src/view.rs` — `:231` `add_folder_row`（`on_press` 调用 `add_folder(s, tx)` + `tx.instant()`）；`:268` `workspace_row` 菜单/拖拽/quick-new；`open_draft_for` 在 `actions.rs`；UI-06 无新视觉组件/新 i18n 键，Story preview 可复用 `panel`/`fixture` 模式。
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs`（504 raw lines，硬顶 520）与 `workspace_registry.rs`（699 raw lines，硬顶 720）— Phase 7/8/9 已追加 variants 7–9 并含 `thread_local!`/`reset`/`panel`/`fixture_value` 分派；Phase 10 必须先做空白/换行合并且证明 variants 0..9/KEYS 输出不变，才能在 16 行余量内加入 variant 10（必要时进一步压缩既有 helper）。
- 官方参考：`packages/desktop/apps/desktop/src/workspace/projects.rs:307-337` `open_draft_in`（若 route 是 Draft 复用并切换目录，否则 switch server + default_dir + `new_draft_tab`）；`session/meta/open.rs:326+` `App::open`（`open_with_mode`/`focus_opened_entry`，web/官方 tab 打开与 read-clear）；`session/timeline/question.rs:109-156` `focus_session_entry`（`auto_focus_composer`/dock 优先/StageHeld）；`app.rs:210` `auto_focus_composer`；`shell/tabs/actions.rs` 的 `update_draft_dir` 等仅在官方流程内部被调用，不编辑该文件。

### Established Patterns
- 纯显式状态机模块模式（`scroll.rs`/`availability.rs`）：feature 单字模块；一个 `enum State` 变体只携带合法字段；一个纯 `step`/`transition_add_open` 返回 effects；零 I/O、零 `Tx`/host/clock 读取；Story 可直接 `pub` 类型/函数构造确定性 trace；effects 由 caller 在 drop `RefCell` borrow 后执行。
- 非像素状态簿记与可见提交分离（Phase 6–9 反复验证）：`ScopeState` 内部 `RefCell` 状态变化不触发 `registry_mut()`/slot bump；只有真实文档/可见变化才单次提交；`apply_change` candidate-clone + `!changed` 零写；`persists()==false` fixture 不写真实存储；不碰 `to_json`/`PartialEq`/存储 schema。
- `after_stream` 两阶段调度：实时 SSE/`jobs.poll` 之后在 DERIVE_TIMELINE 中一次处理；各阶段用非短路 `|=` 执行，确保每帧都跑；wake 取消需要 pending flag 或真实 `tx` 清理，`prepare` 的 `Tx::default()` 不丢 wake；`poll_host_steps`/`poll` 保留 `focus::poll_focus_restore` 末尾位置。
- 生命周期清理集中接线：`clear_disabled_state`（离开模式）、`poll` scope-change、`session_reconnected` 既有变更块、`after_stream` 早退分支、`add_close` 窗口关闭；`tx.wake_at_key(ADD_OPEN_WAKE_KEY, due)` 同 key 替换 deadline；`cancel_wake` 在终态/dispose/离开时调用。
- Story append-only 结构：唯一 `"Workspaces/Registry"` 路径；`VARIANTS` 索引固定顺序、`KEYS` 既有条目不变；新 trigger 字符未占用 + variant 首次守卫；`thread_local!` 在 `reset(s)` 清；仅 `p.text`/`p.muted`/`p.faint`，无断言宏/panic/unwrap/expect；fixture 标 `persists() == false`；`seed_*_for_fixture` 必须用当前 `host.session_stamp`。
- 证据/流程纪律：零自动化测试、零 `git add`/`git commit`（记录 `commits: 0`）；`packages/desktop` 为 cwd 跑 build/clippy/scripts/guardrails；手动只读 untracked `.rs` 检查（<=800 lines、test attrs、`use crate::*`、`#![forbid(unsafe_code)]`、folder-shape）；`std::time::Instant`/`SystemTime` 禁用（wasm 时钟检查）；证据类别严格分离。

### Integration Points
- `state.rs`：`ScopeState` 加 `add_open: RefCell<AddOpenState>`；`ScopeState::new` 初始化 `AddOpenState::Idle`；新增只读 helper 读取当前 `AddOpenState`/target attempt/availability settle 状态（供 `add_open::poll` 与 Story）。
- `lib.rs`：模块声明 `mod add_open;` + crate root re-export（按 Story 需要 `pub`）；`after_stream` 在 `waterline::lift` 后调用 `add_open::poll(host, now, tx)`（非短路累加）；`poll_host_steps` scope-change/`clear_disabled_state` 调用 dispose 并 cancel `ADD_OPEN_WAKE_KEY`；新增 `pub fn dispose(host)` 供 `add_close`（纯状态重置 + bump token/generation）。
- `actions.rs`：`add_folder` picker `done` 闭包从 `_tx` 改 `tx`，委托 `add_open::apply_picked_directory(host, &directory, tx)`；该 edge 先读 doc 计算 typed outcome，再调用 `add_folder_in`（保持单次写），成功后按 `AddedNew`/`Restored` 启动 machine、`Restored` 清该 key 的 waterline（D-04）；`DuplicateVisible`/`Rejected` 不启动；`add_folder_in` 可返回 typed outcome 或在 edge 组合，避免改 `model.rs` 公共签名。
- `host.rs` / `apps/desktop/src/workspace/registry.rs`：`open_draft_in`/`open_session` 返回真实接受 `bool`；新增 `focus_composer`；新增意图基线只读方法/DTO（route/tab 标识、draft/composer 内容 revision、active server/scope/generation）；Driver-A 一次性 `/api/session` 查询走有界适配器桥（评估复用 `probe.rs` K=4 池或新增窄桥，不能泄露 `Server`/`probe_client` 到 feature trait）；`open_session` 需捕获 `with_server` 是否真正执行；`open_draft_in` 检查 `location_missing::replaces_composer`/前置拒绝；`add_close("workspace_registry.close", ...)` 合并 `probe::close_window` + feature `dispose`（避免同名重复注册）；`registry::stamp` 可能需要包含驱动桥状态/generation 以触发重绘（不新增 `App` 字段）。
- `availability.rs` / `sessions.rs` / `session_cache.rs`：`loaded_rows`、`row_settled`/availability getter（DC-26）、`session_reconnected` dispose、`flush_loads` 与 Driver-A 就绪数据源衔接；`request_added_row` 保持仅在 add/restore `changed` 后触发（duplicate 不探测）。
- `stories/shell/workspace_registry/v11.rs` + `workspace_registry.rs`：variant 10 `("Add auto-open", 10)`、新 trigger、纯 trace/fixture/panel/reset；先压缩既有 v11 空白并验证 variants 0..9 树/脚本等价；保持行预算 `v11 <=520`、主 Story `<=720`；所有 touched `.rs` 目标 `<=760`（hard `<=800`），当前 `actions.rs` 737、`availability.rs` 510、`state.rs` 524、`lib.rs` 559、adapter `registry.rs` 591、`probe.rs` 464、`v11.rs` 504。
- `packages/desktop/features/workspace-registry/src/model.rs`：仅复用 `register`/`entries`/`registrable`/`directory_key`，不改公共 `RegisterResult`；`waterline.rs` 提供内存清理/基线重置接口供 restore 使用（若 `waterlines` map 直接移除即可则从 `actions`/`add_open` 访问 `ScopeState.waterlines`）。

</code_context>

<specifics>
## Specific Ideas

- 用户本次只选择讨论“用户接管取消边界”，并明确拍板 **显式意图信号**（D-01）：路由/tab 切换、编辑当前草稿/输入框内容、手动打开其他会话/草稿、新的有效 Add 替换 attempt 才 `disposed`；单纯焦点移动、滚动、展开/折叠不取消；对话框/菜单只延后。随后用户委托 agent 按最优方式完成剩余灰区，故 D-02..D-10 为 agent 决策，均应视为已锁定。
- `DC-22` Driver-A 选择理由（已接受为默认）：内存 `RowLoad::Loaded` 只代表从当前全局最新 500 根索引投影的快照（`SESSION_INDEX_PATH` limit=500；wasm 保留 500、native 1000；冷启动可能来自 `launch.saved_lists` 上限 64），目录旧会话可能落在 500 之外导致误判“无会话”而开草稿；一次性按目录 `GET /api/session`（无 locationMiddleware、纯 DB 读）可消除该误判，仍须遵守 `<10s` 超时与共享状态映射，且不写 Registry/官方 Project/DB。
- `DC-23` Option A 选择理由（已接受为默认）：`open_*` 原返回 `()`，`with_server` 在 server 非 active 时不执行闭包；Option A 通过确定性 pre-check（server 必须 active 匹配）+ 适配器返回真实 dispatch 接受 `bool`（不是恒 `true`）得到 truthful `opened`/`open.failed`，进入 `Idle` 后无残余验证 timer，并可在 Story 真实 `App` fixture 上观察 `open.failed`；`location_missing` 接管返回 `false` 并静默失败，不对抗官方卡片。
- Draft 分支 D-03：复用官方 `open_draft_in`，当当前 route 为未编辑 Draft 时官方会复用该草稿并改目录（`projects.rs:307-337`）；若用户已编辑草稿/切换 route，D-01 先取消，不会改用户草稿目录。不要用 Story 的 `StageHeld` 证明 prompt focus；`focus_composer` 必须尊重 `auto_focus_composer` 与 dock 优先级。
- 超时/失败静默：`AddOpenEffect` 结构上没有 Toast/Dialog/Persist/Scroll 变体；timer `Tick` 不调用 `apply_change`（避免 `notReady` toast 风暴），`Failed` 后 sidebar 与下一次 Add 立即正常。10s 从有效 `registered` 起算且不因 `sessions.ready` 重置；`attempt` 独立于 `scope.generation`，快速连续 Add 从 `Awaiting` 或 `Opening` 都重置为新 `Awaiting` 并重设 deadline。
- 防劫持基线：只存小型 revision/枚举（route/tab 标识、内容修订号、server/scope/generation），不存 prompt 文本；打开前比较基线，变化即 `disposed`；dialog/menu/picker 打开只延后而不取消；自身 `open_*` 造成的 route 变化不计为接管。
- 可用性竞态：新增不存在目录时首帧可能先得到 `Loaded` 空列表；按 `DC-26` 必须等目标行 availability settle，confirmed `Unavailable` 直接 `open.failed` 静默失败，避免抢在 404 前开草稿；`Inconclusive` 携带 prior available 才继续，preserved `expanded=true` 不因 availability 改写。
- Story variant 10 的 `v11.rs` 预算极紧（当前 504/520）：必须先做空白/换行 only 压缩并验证 variants 0..9 的 `--tree`/脚本 SHA 等价，再加入紧凑 variant 10 trace/fixture；主 Story 699/720 只有 21 行余量，新增 `("Add auto-open", 10)`、trigger arm、`reset` 调用与 `mod v11;`/必要 wiring 需精打细算，优先复用 `v11.rs` 已有 `fixture_value`/`panel`/`reset` 分派模式。
- 真实主机合成观测（后续 executor 做，discuss 不执行）：最近会话只开唯一 tab 且 server session 数量不增；空目录开官方 draft + prompt 焦点保持（~0.5s/2s）；快速 A→B 只有 B 打开；取消 picker 零写；等待期间用户打字不劫持草稿目录；10s 静默超时非阻塞（若 clean binary 不可达可用隔离 HTTP 延迟代理或诊断构建 `V11_TEMP_DIAGNOSTIC_HOOK` 并彻底清理/重建；否则诚实标 `pending` 并引纯机 Model/Story 证据，绝不伪造）；human-attended focus/timeout 行保持 `pending (manual/human-attended)`。

</specifics>

<deferred>
## Deferred Ideas

- Phase 11：独立孤立 `expanded` 维护 API/UI 入口（`maintenance.rs`、`DialogState::MaintainExpanded`、`DC-20`/`DC-21`）及 `04-IN-01` 剩余 helper/`version` 清理。
- Phase 12：`BootedDirty` / Web Phase 4 / `HostPlatform` 有界评估、三类/多标签分层验收、human-attended 清单与单 owner 簿记对账。
- 无新增越界需求；讨论未产生新能力。

</deferred>

---

*Phase: 10-UI-06 添加后自动打开显式状态机与边缘 driver*
*Context gathered: 2027-01-01*
