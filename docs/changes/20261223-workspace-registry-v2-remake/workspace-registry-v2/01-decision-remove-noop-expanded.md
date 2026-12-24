# 阶段 1 决策：移除 no-op 与孤立 expanded key

**状态：已确认（本记录承载已确认的 no-op 语义决策）**  
**行为基线：** [`../workspace-registry-v2.md`](../workspace-registry-v2.md)（只读；原行为基线保持不变，未修改）  
**决策来源：** `docs/designs/workspace-registry-v2-stage1-review.md` 的「需要确认的一处规格冲突」；按 [`README.md`](README.md) 执行规则 7，以独立阶段决策记录澄清行为，不修改原需求文档。

**证据等级声明：** 本决策记录只承载语义决策与文档口径，不是 `真实宿主证据`，也不是真实 native SQLite / Web localStorage 持久化验收证明。`模型/Story 证据`、`构建/检查证据`、`真实宿主证据` 三类证据不得互相升级；真实宿主持久化基线记录见 [`01-live-persistence-baseline.md`](01-live-persistence-baseline.md)。

## 背景与冲突

原行为基线 [`../workspace-registry-v2.md`](../workspace-registry-v2.md) 中两处表述存在冲突（只读引用）：

- 「移除与恢复」写明：`重复移除、找不到或不可登记目录，移除为 no-op`。
- 「3.7 持久化」写明：`remove() 同时清理该目录的折叠 key`。

当前模型实现 `packages/desktop/features/workspace-registry/src/model.rs::remove` 末尾以 `self.expanded.remove(&key).is_some() || changed` 作为返回值和 changed 判定：在目录不可登记、没有匹配记录，或匹配记录已经移除时，只要存在对应的孤立 `expanded` key，它仍会删除该 key 并返回 changed，经 `lib.rs::mutate` 进入写入路径。这与基线「重复移除、不可登记或找不到目录的移除为 no-op」的规则冲突。

## 决策

**规则（逐字）：**

> 仅对存在的可见记录（removedAt 为空）首次有效移除才设置 removedAt、删除该目录自身 expanded key、返回 changed 并写入；重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（含存在孤立 expanded key）全部完全 no-op：不修改时间戳或任何 key、不返回 changed、不写存储

具体语义：

- 只有对存在的可见记录（`removedAt` 为空）执行首次有效移除时，才设置 `removedAt`、删除该目录自身的 `expanded` key、返回 changed 并写入存储。
- 重复移除已移除记录、不可登记路径（空 / 纯空白 / 相对路径）、无匹配记录（含存在孤立 `expanded` key 的情形）全部完全 no-op：不修改时间戳或任何 key、不返回 changed、不写存储。
- 普通 `remove` 永不清理孤立 `expanded` key；`remove` 只清理被有效移除记录自身的 `expanded` key。
- 本阶段不新增孤立 `expanded` key 的清理或维护 API，也不新增对应 UI。
- 孤立 `expanded` key 的独立清理/维护入口仅作为未来可能另行设计的维护修复，列入 Deferred（延期），不混入普通 `remove`。

## 正常使用影响

孤立 `expanded` key 仅来自文档损坏、手工编辑或异常数据遗留，正常 UI 流程不会产生。它不影响登记、重命名、排序、滚动、会话、持久化或 server 隔离。后续阶段 5 折叠 UI 接入后，仅可能出现在同目录重新登记时沿用旧展开状态的小影响；该情形不要求普通 `remove` 清理孤立 key。

## 证据等级

三类证据必须分开记录，不得互相升级：

- `模型/Story 证据`：`Workspaces/Registry` Story 的 fixture 内存态输出，只验证模型与编码，不冒充真实 SQLite / localStorage 重启证据。
- `构建/检查证据`：`cargo build`、`cargo clippy`、`pwsh scripts/web.ps1 -Check`、guardrails、`--list-stories` 等实现检查记录。
- `真实宿主证据`：真实 native 桌面宿主（SQLite）、真实 Web 宿主（localStorage）与真实 server scope 的行为观察，由 [`01-live-persistence-baseline.md`](01-live-persistence-baseline.md) 承载。

本决策记录不新增真实持久化验收结论；真实持久化验收仍以待人工验收的基线记录为准。
