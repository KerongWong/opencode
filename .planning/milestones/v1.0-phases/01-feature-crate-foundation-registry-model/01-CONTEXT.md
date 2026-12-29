# Phase 1: Feature Crate Foundation & Registry Model - Context

**Gathered:** 2026-12-27
**Status:** Ready for planning

<domain>
## Phase Boundary

交付可构建、隔离的 `opencode-feature-workspace-registry` feature crate，包含 Registry 文档模型、目录归一化与身份、逐字段容错解码、锁定的 remove no-op 语义、rename 语义，以及注册的 `Workspaces/Registry` 交互式 Story。本阶段覆盖 PLUGIN-02、PLUGIN-06、PLUGIN-07、PLUGIN-08、REG-01、REG-02、REG-04、REG-07、REG-08、REQ-plugin-isolation；不交付真实宿主持久化接线、设置布局切换、完整侧栏 UI、会话投影/状态/时间与 HIST 回归。证据仅限模型/Story 与构建/检查两类，不得当作真实宿主持久化证据。

</domain>

<decisions>
## Implementation Decisions

### 现有实现基线
- **D-01:** 保留工作区中已存在的未提交实现（`features/workspace-registry` crate、`Workspaces/Registry` Story 及宿主接入代码），Phase 1 以现有代码为基线逐项核对 REG-01/02/04/07/08 与 PLUGIN-* 要求、修补 Phase 1 缺口并取得构建/Story 证据；不重写、不丢弃现有工作，不扰动后续阶段接线。
  - **Reversibility:** reversible — 改动局限在现有 feature crate/Story 核对与补齐，后续阶段仍可独立调整。

### 文档版本与兼容
- **D-02:** 持久化文档写入固定字符串版本标识 `"version": "workspace-registry.v1"`，与存储 key 同名，保持自描述并与现有 Story 样例一致。
  - **Reversibility:** costly — 持久化文档形状影响既有数据与后续阶段的读写兼容，修改需要兼容/迁移策略。
- **D-03:** 解码时缺失、非字符串或未知版本值不阻断 `entries` / `scrollTop` / `expanded` 的容错恢复，不丢弃可恢复数据；后续真实写入时统一规范化写回 `"version": "workspace-registry.v1"`。
  - **Reversibility:** costly — 兼容策略决定损坏/旧文档的恢复结果，后续改变会影响已有存储文档。

### 根路径默认标题
- **D-04:** 新登记根/边界路径的默认标题采用词法片段：POSIX 根为 `/`，Windows 盘符根为 `C:`，UNC 共享取末段（如 `//server/share` → `share`），普通目录取最后一段。标题与语言无关、可直接持久化。

### 重复记录解码策略
- **D-05:** 同一文档中出现多条归一化目录键相同的有效记录时，按文档顺序保留第一条有效记录，后续同键记录跳过；非法记录先被过滤，不参与占位。

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### 规划与需求
- `.planning/PROJECT.md` — 当前里程碑目标、锁定决策、约束与证据分级
- `.planning/REQUIREMENTS.md` — v1 需求（本阶段追溯 PLUGIN-02/06/07/08、REG-01/02/04/07/08、REQ-plugin-isolation）及被延后的 v2 范围
- `.planning/ROADMAP.md` — Phase 1 目标、边界与 5 条成功标准
- `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` — 行为验收基线（含 REG 字段/归一化/容错/no-op/rename 与证据分级章节）
- `docs/designs/workspace-registry-v2-staged-implementation.md` — Approach B；Slice 0 的 crate/model/Story 要求、A-1 修订与 P1/P2 决策（后续阶段使用）

### 锁定 ADR 与历史参考
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md` — 锁定 ADR：仅首次有效移除设置 `removedAt` 并清理自身 `expanded` key；重复移除/不可登记/无匹配（含孤立 key）完全 no-op
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md` — 历史阶段行为基线（仅参考，其历史“已完成”状态不是当前分支证据）

### 工程约束
- `packages/desktop/AGENTS.md` — `packages/desktop` 不新增自动化测试；构建/Story/live 验收；显式状态机、crate 依赖分层与 guardrails
- `packages/desktop/ARCHITECTURE.md` — feature crate 分层、StateSlots、薄宿主适配与文件大小约束

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `packages/desktop/features/workspace-registry/Cargo.toml`：`opencode-feature-workspace-registry` 清单已存在，依赖仅现有 `opencode-{i18n,kernel,kit,ui}` 与 Rune 基础 crate
- `packages/desktop/features/workspace-registry/src/model.rs`：`WorkspaceEntry`、`WorkspaceRegistry`（`DOCUMENT_VERSION`、`from_json_for`、`to_json`、`visible`、`register`、`remove`、`rename`、`apply_order`、`adopt_directory`、`set_scroll_top`、`set_expanded`）已实现主要模型语义
- `packages/desktop/features/workspace-registry/src/path.rs`：`HostPlatform`、`normalize_directory`、`directory_key`、`registrable`、`default_title` 已实现 REG-02 归一化与标题策略
- `packages/desktop/features/workspace-registry/src/lib.rs`：host trait 边界、scope key、显式水合状态与 `mutate` 写入协调（供后续阶段接入）
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`：`Workspaces/Registry` Story 已注册，含 Empty、Lifecycle、Damaged document、No-op guard、Sorting/fold/scroll、Path boundaries 场景与触发器

### Established Patterns
- 模型操作返回 `changed`/`RegisterResult`，不直接写存储；由 `lib.rs` 统一决定仅 changed 且持久化时写入
- 解析/归一化保持同步纯函数，不引入 `unsafe`；feature crate 保持零跨 feature 依赖
- Story 为 fixture 内存证据（`persists() == false`），不代表真实宿主写入

### Integration Points
- `packages/desktop/Cargo.toml` 的 workspace 成员与 `apps/desktop/Cargo.toml` 依赖清单
- `packages/desktop/apps/desktop/src/stories/shell/mod.rs`、`stories/order.rs` 的 Story 注册与顺序校验
- `packages/desktop/scripts/guardrails.ps1` / `scripts/guardrails`（arch-check、文件行数、Story 顺序等）；`cargo build -p opencode-desktop` 与 feature clippy

</code_context>

<specifics>
## Specific Ideas

- 用户明确要求保留现有未提交实现并按 Phase 1 规格核对补齐，而不是从 draft 重做
- 证据等级严格区分：模型/Story 证据不等于真实宿主持久化证据；本阶段不新增 `packages/desktop` 自动化测试
- 文档版本、根路径标题、重复记录解码策略均已在本讨论中明确拍板，后续阶段不得改动其语义

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope. 既有延后项（D2–D5：`@` 短路径、add-after-auto-open、session waterline、目录可用性探测；孤立 `expanded` key 清理维护）继续按 `.planning/PROJECT.md` / `.planning/REQUIREMENTS.md` 保持延后，不属于本阶段。

</deferred>

---

*Phase: 1-Feature Crate Foundation & Registry Model*
*Context gathered: 2026-12-27*
