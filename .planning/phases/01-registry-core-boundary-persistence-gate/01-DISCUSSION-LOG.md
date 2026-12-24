# Phase 01: Registry 核心边界与真实持久化关口 - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-24
**Phase:** 01-Registry 核心边界与真实持久化关口
**Areas discussed:** No-op 语义与验证

---

## 初始灰色区域选择

初始呈现的可选区域：No-op 语义与验证、决策记录与文档校正、真实宿主取证方式、在途阶段 3 改动处理。

**User's choice:** 仅选择 `No-op 语义与验证`。

---

## No-op 语义与验证

### 问题 1：no-op 优先级

| Option | Description | Selected |
|--------|-------------|----------|
| 接受推荐优先级 | 只有首次有效移除才写入；重复移除、不可登记路径、无匹配记录（含孤立 expanded key）全部完全 no-op | ✓ |
| 保留孤立 key 清理 | 维持现有 `model.rs::remove` 行为：存在孤立 key 时仍删除 key、返回 changed/写入 | |
| 拆出维护清理 API | 普通 `remove` 严格 no-op；另立独立维护/修复入口清理孤立 key | |

**User's choice:** 接受推荐优先级
**Notes:** 与设计评审 Open Question 1 和 REG-02 一致；普通 `remove` 永不清理孤立 key。

### 问题 2：模型验证方式

| Option | Description | Selected |
|--------|-------------|----------|
| 扩展 Registry Story | 在 `Workspaces/Registry` Story 增加可观察场景/触发器，标注为模型/fixture 证据 | ✓ |
| 留给 live / 静态证据 | 不改 Story，依赖真实侧栏可达操作与静态阅读 | |
| Story + 静态对照记录 | Story 场景之外附修改前后 `remove` 逻辑对照记录 | |

**User's choice:** 扩展 Registry Story
**Notes:** `packages/desktop` 不新增自动化测试；Story 不冒充真实宿主持久化证明。

### 问题 3：孤立 `expanded` key 清理能力

| Option | Description | Selected |
|--------|-------------|----------|
| 不新增，仅记录 | 本阶段不新增清理 API/UI；只在决策记录写明普通 `remove` 永不清理孤立 key，未来需要另行设计 | ✓ |
| 本阶段新增维护函数 | 在 feature crate 增加独立纯维护函数清理孤立 key，不接 UI | |
| 记录并列入延期项 | 本次记入 CONTEXT 的延期想法，供后续路线图评估 | |

**User's choice:** 先以自由文本询问「这个是什么意思？这个需求其实我没有看懂」；解释孤立 `expanded` key 的来源与正常使用影响后，确认按推荐方式继续（不新增，仅记录）。
**Notes:** 用户关注正常使用是否受影响；确认孤立 key 仅在损坏/异常文档中遗留，不影响登记、重命名、排序、滚动、会话、持久化或 server 隔离，仅后续折叠 UI 接入后可能让同目录重新登记沿用旧展开状态。

---

## the agent's Discretion

- `Workspaces/Registry` Story 的场景名称、触发器键位与展示文案。
- 独立阶段决策记录的具体文件路径与措辞，以及阶段文档修订的排版细节。
- 只要不改变 no-op 语义、证据等级和最小改动边界即可。

## Deferred Ideas

- 孤立 `expanded` key 的独立清理/维护入口：若未来确需清理，另行设计维护修复能力并评估，不混入普通 `remove`。
