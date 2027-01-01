# Phase 9: UI-05 会话水位线与 Show more - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2027-01-01
**Phase:** 9-UI-05 会话水位线与 Show more
**Areas discussed:** 自动抬升单调性

---

## 自动抬升单调性

### 问题 1：注意力/选中触发的自动抬升，在 required 回落后应如何表现？

| Option | Description | Selected |
|--------|-------------|----------|
| 独立单调高水位 (Recommended) | ScopeState 内存维护独立 auto_high；effective = min(total, max(5, stored, auto_high, required))；注意力/选中清除后已揭示会话保持可见直到折叠/生命周期重置；stored 仍只在点击/折叠/重置变；真实抬升每帧最多一次批量 slot bump，零存储写 | ✓ |
| 只读派生不入状态 | 维持 SUMMARY 默认公式，required 直接参与 effective，不写高水位；清除即自动缩回 stored/5；实现最简但与 WAT-09“不自动下降”字面冲突 | |
| 并入 stored 高水位 | 自动抬升直接写 stored = max(stored, required)；单调但破坏“stored 仅点击/折叠/重置改变”的表述且与 Show more 共用字段 | |

**User's choice:** 独立单调高水位 (Recommended)
**Notes:** 采用独立 `auto_high`，同时保留 `stored` 只由 Show more 点击/折叠重置/生命周期重置改变的语义；`effective = min(total, max(5, stored, auto_high, required))`；真实抬升时单帧一次批量提交，稳态零突变/零存储写。

### 问题 2：折叠工作区行时，独立自动抬升高水位 auto_high 应如何处理？

| Option | Description | Selected |
|--------|-------------|----------|
| 折叠清空 | 折叠瞬间清空 auto_high，stored = max(5, required_at_fold)；符合 WAT-10 字面但会收回到 5（若注意力已清除） | |
| 保留 auto_high | 折叠只把 stored = max(5, required_at_fold)，auto_high 保留；重开仍显示旧高水位；折叠无法收回到 5 | |
| 并入基线 max | 折叠时 stored = max(5, required_at_fold, auto_high) 然后清 auto_high；折叠前一瞬已揭示会话重开后仍保留 | ✓ |

**User's choice:** 并入基线 max
**Notes:** 用户明确选择保留折叠前一瞬已揭示的会话数（含自动抬升至 watermark 的条数）作为折叠后的内存基线；这扩展了 WAT-10 字面 `max(5, required_at_fold)`，下游以 CONTEXT.md D-02 为准，重开无 bare-5 重弹跳。

---

## the agent's Discretion

- Show more 的精确 en/zh 文案措辞与视觉微调留给 planner/UI-SPEC（默认按 requirement-v2 `Show N more` / `显示更多 N 条`）。
- Show more 点击后的视口滚动行为：自动抬升绝不滚动（已锁），点击沿用 Rune 默认不新增主动滚动逻辑，除非 UI-SPEC 另行规定。
- `WaterlineState` 内部数据结构/常量命名、waterline lift 在 `after_stream` 的具体接线细节由 planner 决定。

## Deferred Ideas

- None new — 讨论严格限于 Phase 9 水位线范围。既有延期项：UI-06（Phase 10）、孤儿 expanded 维护（Phase 11）、评估/验收对账（Phase 12）。
