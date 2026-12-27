---
phase: 01-feature-crate-foundation-registry-model
reviewed: 2026-12-27T04:40:44Z
depth: standard
files_reviewed: 3
files_reviewed_list:
  - packages/desktop/features/workspace-registry/src/model.rs
  - packages/desktop/features/workspace-registry/src/path.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
findings:
  critical: 0
  warning: 0
  info: 4
  total: 4
  necessity: 0
status: clean
---

# Phase 01: Code Review Report

**Reviewed:** 2026-12-27T04:40:44Z
**Depth:** standard
**Files Reviewed:** 3
**Status:** clean

## Summary

这是 Phase 1（`db3249a2d6..HEAD`，含迭代 3 修复提交 `030bf97c6c`）的复审。审查范围仍为 `model.rs`、`path.rs` 与 `Workspaces/Registry` Story；已核对 `01-CONTEXT.md`、`01-01-PLAN.md`、`01-01-SUMMARY.md`、`01-RESEARCH.md`、`01-REVIEW-FIX.md`、`packages/desktop/AGENTS.md`、`.planning/REQUIREMENTS.md` 与 `requirement-v2.md`。未修改任何源文件；本次复核执行了 `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` 与 `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`，均通过（零诊断）。

### Prior findings verification

- **CR-01 — Fixed:** `path.rs` 不再裁剪非空路径首尾空白；leading-space 相对路径被拒绝，`/work/alpha ` 与 `/work/alpha` 保持不同 key，`default_title` 保留尾随空格；Story `Path boundaries` 有对应 fixture/view 证据。
- **CR-02 — Fixed:** `model.rs::decode` 在平台感知分支归一化 `expanded` key（仍只保留 `true`），旧拼写 key 与归一化 entry key 对齐，`remove` 能删除自身 key，孤立 key 与 No-op guard 行为保持不变；Story 有 raw `expanded` key 证据。
- **WR-01 — Fixed:** `registrable` 拒绝 `\\?\`、`\\.\`、`//C:/work` 等设备/扩展/伪 UNC 根，Story 增加被拒 fixture 与 view 证据。
- **WR-02（迭代 2 残余）— Fixed:** 提交 `030bf97c6c` 在 `apply_order` 中先构造当前可见记录 key 集合（`model.rs:311-317`），输入循环跳过不可登记、不可见（已移除/未登记）和重复 key（`:320-330`）；位置从 0 连续分配，未列出记录保持不变。此前 `["removed", "visible"]` 会令 visible 得到 `order = 1` 的残余已消除。
- **WR-03 — Resolved within Phase 1 scope as documented limitation:** `HostPlatform::current()` 的 wasm32/远程 server fallback 限制已记录在 `path.rs:22-39`；宿主平台来源作为后续接线跟进项保留为 IN-01。
- **WR-04 — Fixed:** Story 触发器标签已为跨变体准确的中性描述。

本次复审未发现 Critical/Warning 问题，也未发现新的回归；仅保留 4 条非阻塞 Info 建议（`necessity: 0`）。`actions.rs::set_scroll_top` 的既有限制仍属范围外后续 Phase 3 事项。

## Narrative Findings (AI reviewer)

本次变更仅涉及 `model.rs::apply_order`（提交 `030bf97c6c`），已检查 `visible_keys` 构造、`positions` 连续计数与更新循环：仅当前可见且出现在最终有序列表中的记录被写入从 0 连续的 `order = index`，已移除记录与不在列表中的记录保持原值。未发现新问题或回归。

## Info

### IN-01: `HostPlatform::current()` 的 wasm32/远程 server 平台限制仍是后续宿主接线跟进项

**File:** `packages/desktop/features/workspace-registry/src/path.rs:22-39`
**Issue:** Phase 1 已记录该编译目标 fallback 限制（wasm32 回退 `Linux`，远程不同 OS server 使用客户端目标）；`apps/desktop/src/workspace/registry.rs` 仍调用该 fallback（范围外、按 D-01 未改动）。当前路径纯函数 API 已支持显式 `HostPlatform`，后续接线仍需由活跃 server/配置提供平台。
**Fix:** 在后续 host wiring 阶段由 `WorkspaceRegistryHost::host_platform` 提供活跃 server 平台，保留当前 fallback 文档与示例即可。

### IN-02: `WorkspaceRegistry::version()` 与 `entry_for_key` 仍未使用，`version` 字段与固定写出不一致

**File:** `packages/desktop/features/workspace-registry/src/model.rs:73-74, 147-151, 177-179, 213-218`
**Issue:** `version` 字段由 `decode` 读取，但 `to_json` 始终写 `DOCUMENT_VERSION`；`version()` 与 `entry_for_key` 在仓库内仍无调用方（grep 仅定义处），`version()` 可能返回未知原始版本字符串而持久化固定写 `workspace-registry.v1`。
**Fix:** 若后续阶段需要版本展示/迁移，明确消费方和语义；否则移除未使用 getter/辅助方法或收紧可见性，同时保持固定版本写出。

### IN-03: `normalize_posix` 仍保留不可达的 `out == "//"` 分支

**File:** `packages/desktop/features/workspace-registry/src/path.rs:132-154`
**Issue:** 循环已折叠连续 `/`，因此 `if out == "//" { out.truncate(1); }` 不可达。
**Fix:** 删除不可达分支（或简化为一次 trailing-slash 处理），保持当前归一化结果不变。

### IN-04: 公共平台无关 `WorkspaceRegistry::from_json` 仍绕过 REG-02/D-05

**File:** `packages/desktop/features/workspace-registry/src/model.rs:89-93, 102-126`
**Issue:** `from_json(value)` 调用 `decode(value, None)`，不执行 `registrable`、目录归一化或 D-05 重复 key 过滤；仓库内宿主解码均走 `from_json_for`（`lib.rs:49,107,134`），作为 raw 变体保留但仍是 `pub` API。
**Fix:** 保持 raw 语义时收紧为 `pub(crate)` 或使用明确的 `raw_from_json` 命名/文档，避免后续宿主解码误用。

---

_Reviewed: 2026-12-27T04:40:44Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
