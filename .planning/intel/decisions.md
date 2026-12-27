# Decisions

## ADR-阶段1-移除-noop-与孤立-expanded-key
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md
- status: locked
- decision: 仅对存在的可见记录（`removedAt` 为空）首次有效移除才设置 `removedAt`、删除该目录自身 `expanded` key、返回 changed 并写入；重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（含存在孤立 `expanded` key）全部完全 no-op：不修改时间戳或任何 key、不返回 changed、不写存储；普通 `remove` 永不清理孤立 `expanded` key；本阶段不新增孤立 `expanded` key 的清理或维护 API/UI（仅作为未来可能的维护修复列入 Deferred）。
- scope: workspace registry; expanded key; remove(); removedAt; no-op semantics; persistence
