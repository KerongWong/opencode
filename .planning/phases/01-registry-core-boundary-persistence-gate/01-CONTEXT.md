# Phase 01: Registry 核心边界与真实持久化关口 - Context

**Gathered:** 2026-12-24
**Status:** Ready for planning

<domain>
## Phase Boundary

在继续阶段 3 或新增 Registry UI 之前关闭 Registry 核心边界与真实持久化关口：校正阶段 1、阶段 2 与任务索引的状态及证据等级，确认并落实 no-op / 孤立 `expanded` key 语义，并使用阶段 2 已有侧栏入口取得真实 native SQLite 重启、Web localStorage 重载、真实 server scope 隔离与无变化不写存储的基线证据。本阶段不接新的 Registry UI、不实现折叠/水位线入口、不修改原需求文档、不向 `packages/desktop` 添加自动化测试。

</domain>

<decisions>
## Implementation Decisions

### No-op 与移除语义
- **D-01:** 只有对存在的可见记录（`removedAt` 为空）执行首次有效移除时，才设置 `removedAt`、清理该记录自己的 `expanded` key、返回 changed 并写入存储。已移除记录的再次移除、不可登记路径（空/纯空白/相对路径）、无匹配记录的移除（即使存在孤立 `expanded` key）全部为完全 no-op：不修改时间戳或任何 key、不返回 changed、不写存储。
- **D-02:** 普通 `remove` 永不清理孤立 `expanded` key；本阶段不新增孤立 key 的清理或维护 API，也不增加对应 UI。该语义写入独立阶段决策记录，孤立 key 清理仅作为未来可能另行设计的维护修复（见 Deferred Ideas）。
- **D-03:** 实现范围限定为最小修改 `WorkspaceRegistry::remove`（`packages/desktop/features/workspace-registry/src/model.rs`）的判定与清理逻辑：只在有效移除分支删除该目录的 `expanded` key；不可登记、无匹配或已移除分支直接 no-op，不触碰 `expanded`。不重构模块、不新增公开 API，保留 `lib.rs::mutate` 的“仅 changed 且 persists 时写入”路径。

### 验证方式
- **D-04:** 扩展 `Workspaces/Registry` Story（`packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`）的场景或触发器，使重复移除、不可登记路径、无匹配目录且存在孤立 `expanded` key 时待持久化 JSON 完全不变可观察，并覆盖首次有效移除时写入 `removedAt`、删除对应 `expanded` key 与触发 changed。Story 证据明确标注为模型/fixture 证据，不升级为真实宿主持久化证明；`packages/desktop` 不添加自动化测试。
- **D-05:** no-op 语义由独立阶段决策记录承载，原行为基线 `workspace-registry-v2.md` 保持不修改；同时按设计评审校正 `01-registry-core.md`、`02-workspaces-navigation.md` 与任务索引 `README.md` 的状态、证据等级和真实持久化关口表述，保留既有 build、clippy、Web 检查与 Story 记录且不升级其证据等级。

### the agent's Discretion
- `Workspaces/Registry` Story 的场景名称、触发器键位与展示文案；独立决策记录的具体文件路径与措辞；阶段文档修订的排版细节。执行时只要不改变上述语义和证据等级即可。

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### 行为基线与阶段文档
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md` — 原始功能与行为基线；“移除与恢复”（重复移除/不可登记目录为 no-op）与 `expanded` 文档模型/容错章节是语义冲突来源，保持不修改。
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md` — 分阶段执行索引与规则；执行规则 7 要求澄清行为另写阶段决策记录、不修改原需求文档。
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md` — 阶段 1 范围、完成标准、验证入口与验证记录；需校正状态与证据等级。
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md` — 阶段 2 状态、已实现范围、待 live 验收清单；需补真实持久化立即关口。
- `docs/designs/workspace-registry-v2-stage1-review.md` — 设计评审：证据矩阵、no-op / 孤立 `expanded` key 冲突与推荐优先级、立即执行的阶段 2 真实持久化关口。

### 规划与需求
- `.planning/ROADMAP.md` — Phase 1 目标、范围与成功标准（REG-01～REG-07）。
- `.planning/REQUIREMENTS.md` — 重点 `REG-02`（no-op 语义）与 `REG-03`（文档状态与决策记录）。
- `.planning/PROJECT.md` — 约束、关键决策与已知限制（个人使用、官方项目状态隔离、证据分级）。
- `.planning/codebase/CONVENTIONS.md` — 命名、格式、错误处理与模块设计约定。
- `.planning/codebase/ARCHITECTURE.md` — Location/服务分层与存储边界背景。

### 代码边界与约束
- `packages/desktop/AGENTS.md` — `packages/desktop` 不新增自动化测试；使用构建、fixture、Story 或 live 交互验收；显式状态机与 guardrail 规则。
- `packages/desktop/features/workspace-registry/src/model.rs` — 纯模型，当前 `remove` 末尾清理孤立 key 并返回 changed。
- `packages/desktop/features/workspace-registry/src/lib.rs` — host adapter、`load`、`mutate`（仅 changed 且 persists 时写存储）、`storage_key`。
- `packages/desktop/features/workspace-registry/src/path.rs` — 路径归一、`HostPlatform`、`registrable` 判定。
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — Desktop host adapter 与 feature 注册。
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` — `Workspaces/Registry` Story（`Empty`、`Lifecycle`、`Damaged document` 场景与触发器）。

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `WorkspaceRegistry` 纯模型（`packages/desktop/features/workspace-registry/src/model.rs`）：`register`、`remove`、`rename`、`apply_order`、`adopt_directory`、`set_scroll_top`、`set_expanded`、`to_json`/`from_json`。
- `lib.rs::mutate`：集中处理加载、当前 scope、平台、时间与“仅 changed 且 `persists()` 为真才 `storage::write_json`”的写入门，可直接验证 no-op 不写。
- `Workspaces/Registry` Story：已有 `reset` fixture、`Trigger` 键位、`view` 展示可见行与 `Persisted value` JSON，可直接扩展场景或触发器。

### Established Patterns
- 模型变更函数返回 `changed`，不直接写存储；由 host adapter 的 `mutate` 统一决定是否写入。
- Story 的 fixture app `persists() == false`（内存 fixture），仅作为模型与编码证据；真实宿主写入需另走 native/Web 验收。
- `packages/desktop` 不新增测试；验收依赖 build、fixture、Story、live 交互与人工记录。
- 路径身份为词法归一（`HostPlatform` 区分 Win32/Darwin/Linux），不做 realpath/符号链接解析。

### Integration Points
- `model.rs::remove` 当前末尾为 `self.expanded.remove(&key).is_some() || changed`；需仅在有效移除分支清理该目录 key 并返回 true。
- Story 触发器通过 `opencode_feature_workspace_registry::{register, remove, rename, reorder, set_expanded, set_scroll_top}` 调用 host adapter；`install` 可注入带孤立 key 的 fixture 文档。
- 真实宿主 baseline 使用阶段 2 已有入口：`Add local folder`、远端目录选择器、重命名、移除/恢复、拖拽排序与滚动；真实 server scope 由当前 server 身份派生。

</code_context>

<specifics>
## Specific Ideas

- 用户关注正常使用时是否受影响：决策记录与阶段文档应说明孤立 `expanded` key 在正常 UI 流程中不会产生（仅文档损坏、手工编辑或异常数据遗留），不影响登记、重命名、排序、滚动、会话、持久化或 server 隔离；后续折叠 UI 接入后，仅可能出现同目录重新登记沿用旧展开状态的小影响。
- 本次规格冲突的准确代码位置：`model.rs::remove` 的 `self.expanded.remove(&key).is_some() || changed` 会在无匹配/不可登记/已移除情况下因孤立 key 返回 changed，进而让 `lib.rs::mutate` 写存储。

</specifics>

<deferred>
## Deferred Ideas

- 孤立 `expanded` key 的独立清理/维护入口：若未来确需清理，另行设计维护修复能力并评估，不混入普通 `remove`（本阶段不实现）。

</deferred>

---

*Phase: 01-Registry 核心边界与真实持久化关口*
*Context gathered: 2026-12-24*
