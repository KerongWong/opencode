---
phase: 03-registry-sidebar-interactions-persistence
reviewed: 2026-12-27T09:20:00Z
depth: standard
files_reviewed: 7
files_reviewed_list:
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/dialog.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/view.rs
findings:
  critical: 0
  warning: 0
  info: 3
  total: 3
  necessity: 0
status: clean
---

# Phase 03: Code Review Report

**Reviewed:** 2026-12-27T09:20:00Z
**Depth:** standard
**Files Reviewed:** 7
**Status:** clean

## Summary

这是 Phase 3 修复后的第 2 轮复审，覆盖 `bbb22becbb..HEAD`（含修复提交 `d61bf671d4`、`2a49cdf88a`、`f703687d0d`、`74feaf48e6`）触及的 7 个源文件，并复核了 `03-REVIEW-FIX.md`、overlay 注册/焦点路径、菜单与对话框状态机以及滚动/水合逻辑。未修改任何源码，也未提交。

上轮 4 条 Warning（含 1 条 necessity）已全部核对关闭：

- **WR-01 — 已修复（`d61bf671d4`）：** `lib.rs:118-122` 在 `Booted` 文档与存储文档不一致、提升 generation 时同时设置 `spelling_stamp = None`；`actions.rs:81-87` 的 `bump_generation` 也同步清理 `spelling_checked`/`spelling_stamp`，因此同一 `session_stamp` 下 `sync_spelling` 不再早退。
- **WR-02 — 已修复（`2a49cdf88a`）：** `state.rs:93-101` 的 `MenuState::Owned` 增加 `token`；`actions.rs:634-667,700-717` 从 `State::next_token` 生成唯一 token，写入菜单 tag 并随 pick 回调传回，`clear_menu_owner` 仅在 scope/generation/token 全部匹配时清空。旧菜单被替换时的 `None` 回调不会清掉新菜单归属。
- **WR-03 — 已修复（`f703687d0d`）：** `actions.rs:415-425,440-449` 不再把 `return_focus` 交给通用 overlay 栈（`on_overlay_opened(id, None)`）；`cancel_dialog`（`actions.rs:478-523`）在 Escape/Cancel/Save/外部点击路径统一校验 `is_current` 后再 `tx.return_focus`，过期作用域关闭不会留下旧 scope 的未校验焦点请求；`confirm_remove` 的移除后焦点回退逻辑保持不变。
- **WR-04 — 已修复（`74feaf48e6`）：** `actions.rs:334-337` 与 `lib.rs:254-257` 删除了 `generation != 0` 短路，始终比较 `scope_generation(scope) != Some(expected)`；pending pick 仅在 `ensure_scope_exists` 后记录且 generation 恒为非零，改动不引入正常回调误丢弃。

未发现新的 Critical/Warning 问题。复核验证：`cargo check -p opencode-feature-workspace-registry --offline`、`cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`、`pwsh scripts/guardrails.ps1`（14/14）均通过；`actions.rs` 717、`state.rs` 417、`lib.rs` 511、`view.rs` 780 等均 ≤800 行；无新增依赖/i18n/DialogSize/App 字段/测试；`packages/desktop` 工作树干净。真实宿主与视觉项仍按 `03-REAL-HOST-GATE.md` 保持 pending/blocked，属预期。

保留 3 条 Info（上轮非阻塞项，本轮修复未涉及；其中 IN-01 属规划文档证据引用，IN-02/IN-03 属既有基线结构/滚动恢复边界）：

## Narrative Findings (AI reviewer)

## Info

### IN-01: `03-01-SUMMARY.md` 证据引用中的命令范围与行号存在漂移

**File:** `.planning/phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md:246`, `.planning/phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md:205-225`
**Issue:** SUMMARY 第 246 行仍称 `git diff --name-only bbb22becbb..HEAD` 恰好列出 7 个计划源文件，但该范围包含 5 个 planning 文档（需加 `-- packages/desktop`）；审计表的部分行号仍与当前源码不完全对应（例如 UI-04 的 `view.rs:81,410-437`、REG-09/G7 的 `view.rs:406-412`/`406-418`、X-02 的 `view.rs:664-699`）。行为已复核正确，仅证据引用精度不足。
**Fix:** 将命令范围记录为 `git diff --name-only bbb22becbb..HEAD -- packages/desktop`，并刷新 SUMMARY/REAL-HOST-GATE 中的行号引用。

### IN-02: `ScrollState` 仍以多个独立 `Cell<bool>`/`Cell<f64>` 编码隐式状态机

**File:** `packages/desktop/features/workspace-registry/src/state.rs:38-50,350-394`
**Issue:** 滚动恢复仍用 `saved/observed/restore_pending/restore_issued/restore_armed` 组合表达 `待恢复/已发起/已布防/已取消` 状态，与 `AGENTS.md` 的显式状态机/禁止布尔组合编码约定不一致；当前守卫覆盖已知路径，但非法组合仍可表达。
**Fix:** 若后续允许结构性清理，可收敛为 `ScrollRestore` 枚举加纯 `step` 函数；或在基线说明中明确记录为已接受债务。

### IN-03: 滚动恢复一次性 `restore_issued` 在内容高度增长/钳制时可能丢失保存位置或回写较小值

**File:** `packages/desktop/features/workspace-registry/src/state.rs:377-394`, `packages/desktop/features/workspace-registry/src/lib.rs:171-234,374-376`
**Issue:** `take_scroll_restore` 发出恢复请求即置 `restore_issued = true`。若发出时内容高度尚不足以达到保存的 `scrollTop`（例如展开行会话/工作区数据异步加载后内容才增高），运行时可能钳制到较小偏移；`drain_scroll` 随后可能将钳制结果当作真实滚动回写，或在无回调时由 `restore_issued` 阻止后续重试。此为滚动恢复边界风险，需真实宿主观测进一步确认。
**Fix:** 将恢复后的首次偏移与用户真实滚动区分开，并允许内容高度增长后的恢复重试（或只在用户实际滚动后写回）。

---

_Reviewed: 2026-12-27T09:20:00Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_

## REVIEW COMPLETE
