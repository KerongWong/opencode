---
phase: 01-registry-core-boundary-persistence-gate
fixed_at: 2026-12-24T14:21:16Z
review_path: D:/01-project/02-opensource/opencode/.planning/phases/01-registry-core-boundary-persistence-gate/01-REVIEW.md
iteration: 1
findings_in_scope: 2
fixed: 2
skipped: 0
status: all_fixed
---

# Phase 01: Code Review Fix Report

**Fixed at:** 2026-12-24T14:21:16Z
**Source review:** `D:/01-project/02-opensource/opencode/.planning/phases/01-registry-core-boundary-persistence-gate/01-REVIEW.md`
**Iteration:** 1

**Summary:**
- Findings in scope: 2
- Fixed: 2
- Skipped: 0

范围说明：`fix_scope` 为 `critical_warning`，仅处理 `WR-01` 与 `WR-02`；`IN-01`（Info）按范围保留在 `REVIEW.md` 中未修改。

## Fixed Issues

### WR-01: `remove` 只检查“首个匹配记录”，损坏文档中的重复目录键会阻断可见记录的有效移除

**Files modified:** `packages/desktop/features/workspace-registry/src/model.rs`
**Commit:** `f907d074d0`
**Status:** fixed: requires human verification
**Applied fix:** 将 `remove` 的查找改为在 `self.entries` 中定位首个 `removed_at.is_none()` 且 `directory_key` 匹配的记录，不再复用包含已移除记录的 `find`；保留 `find` 供其他调用方使用。清理该记录自身 `expanded` key 与写入 `removed_at` 的既有行为不变。该修复改变了移除分支逻辑，按规则需人工确认语义正确性。
**Verification:** Tier 1 已重新读取修改后的 `model.rs:161-176` 并核对 diff；Rust 不在语法检查表中，未运行额外编译检查（按 Tier 3 回退接受 Tier 1）。验证在 main checkout（`D:/01-project/02-opensource/opencode`）执行。

### WR-02: 真实宿主基线记录的 SQLite 数据库路径漏掉 `rune-opencode` 应用目录

**Files modified:** `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md`
**Commit:** `7420e7a09c`
**Status:** fixed
**Applied fix:** 将文档第 14 行与第 86 行的数据库路径示例更正为 `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`；并在第 14 行补充说明“设置 `RUNE_DIRS_ROOT` 后应用目录名固定为 `rune-opencode`，不再附加 `.debug` 后缀”。
**Verification:** Tier 1 已重新读取修改后的两处内容并核对 diff；Markdown 无语法检查器（Tier 3 回退接受 Tier 1）。验证在 main checkout（`D:/01-project/02-opensource/opencode`）执行。

---

_Fixed: 2026-12-24T14:21:16Z_
_Fixer: the agent (gsd-code-fixer)_
_Iteration: 1_
