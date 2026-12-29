# Phase 1: Feature Crate Foundation & Registry Model - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-27
**Phase:** 1-feature-crate-foundation-registry-model
**Areas discussed:** 现有实现基线, 文档版本与兼容, 根路径默认标题, 重复记录解码策略

---

## 现有实现基线

| Option | Description | Selected |
|--------|-------------|----------|
| 保留并核对补齐（Recommended） | 保留现有未提交 crate/Story/宿主代码，按 REG-01/02/04/07/08 与 PLUGIN-* 逐项核对、修补 Phase 1 缺口并取得构建/Story 证据，不删除、不重写 | ✓ |
| 仅保留 Phase 1 文件 | 只保留当前 crate 与 Story，把设置/导航/宿主等 Phase 2+ 的未提交修改还原或搁置 | |
| 从 draft 重做 | 丢弃未提交实现，从已提交 draft model.rs 与 Story 草稿重新实现 | |

**User's choice:** 保留并核对补齐（Recommended）
**Notes:** 工作区已有一套未提交的完整实现；用户选择以现有资产为 Phase 1 基线，不做重写。

---

## 文档版本与兼容

### 版本标识形状

| Option | Description | Selected |
|--------|-------------|----------|
| 字符串 `version`（Recommended） | 写入 `"version": "workspace-registry.v1"`；解码缺失/未知值不丢数据；与存储 key 同名、自描述、与现有 Story 样例一致 | ✓ |
| 数字 `version: 1` | 写入数字版本；更紧凑但语义不直观，演进需映射表 | |
| `schemaVersion` 字符串 | 字段名用 `schemaVersion`；语义明确但需改模型与样例 | |

**User's choice:** 字符串 `version`（Recommended）

### 未知版本处理

| Option | Description | Selected |
|--------|-------------|----------|
| 容错解码并规范化写回（Recommended） | 未知/缺失/非字符串版本不阻止解码 entries/scrollTop/expanded，下次真实写入统一写回 `workspace-registry.v1` | ✓ |
| 保留未知版本原文 | 解码容错但写回时保留原版本字符串，直到未来迁移 | |
| 未知版本视为空文档 | 当作空文档，简单但丢弃可恢复记录，与 REG-04 冲突 | |

**User's choice:** 容错解码并规范化写回（Recommended）

---

## 根路径默认标题

| Option | Description | Selected |
|--------|-------------|----------|
| 词法片段（Recommended） | `/`、`C:`、UNC 共享末段（如 `share`）；普通目录取最后一段；稳定、与语言无关 | ✓ |
| 完整根路径 | 根路径用完整归一化路径 `/`、`C:/`、`//server/share`；普通目录仍取末段 | |
| 本地化人类标签 | 如“根目录/本地磁盘/网络共享”；依赖 locale，切换语言后已有标题不更新 | |

**User's choice:** 词法片段（Recommended）

---

## 重复记录解码策略

| Option | Description | Selected |
|--------|-------------|----------|
| 首条有效记录优先（Recommended） | 按文档顺序保留第一条有效记录，后续同键记录跳过 | ✓ |
| 末条有效记录覆盖 | 后面的有效记录覆盖前面的同键记录 | |

**User's choice:** 首条有效记录优先（Recommended）

---

## the agent's Discretion

- Story 场景/触发器命名与展示细节、Phase 1 核对补齐过程中的内部实现细节由 agent 按需求与代码约定处理

## Deferred Ideas

- 无新增延后项；既有 D2–D5 延后范围与孤立 `expanded` key 清理维护保持原样，不属于 Phase 1
