---
phase: 03-registry-sidebar-interactions-persistence
fixed_at: 2026-12-27T09:06:33Z
review_path: D:/01-project/02-opensource/opencode/.planning/phases/03-registry-sidebar-interactions-persistence/03-REVIEW.md
iteration: 1
findings_in_scope: 4
fixed: 4
skipped: 0
status: all_fixed
---

# Phase 03: Code Review Fix Report

**Fixed at:** 2026-12-27T09:06:33Z
**Source review:** `D:/01-project/02-opensource/opencode/.planning/phases/03-registry-sidebar-interactions-persistence/03-REVIEW.md`
**Iteration:** 1

**Summary:**
- Findings in scope: 4 (WR-01, WR-02, WR-03, WR-04)
- Fixed: 4
- Skipped: 0

范围说明：按本轮指示处理全部 Warning（含经核对为真实死分支的 necessity 项 WR-04）；`IN-01`/`IN-02`/`IN-03` 经评估不在本次源码修复范围，未修改，仍保留在 `03-REVIEW.md`。

## Fixed Issues

### WR-01: 水合对账重置 `spelling_checked` 但未重置 `spelling_stamp`，拼写校准不会重新执行

**Files modified:** `packages/desktop/features/workspace-registry/src/lib.rs`, `packages/desktop/features/workspace-registry/src/actions.rs`
**Commit:** `d61bf671d4`
**Status:** fixed: requires human verification
**Applied fix:** `hydrate_scope` 在 `phase_tag == 1` 且 boot 文档与存储文档不一致、提升 generation 时同时清空 `spelling_stamp`（`set(None)`），使同一 `session_stamp` 下的 `sync_spelling` 不再早退；`bump_generation` 的其他显式 generation 提升路径同样清理 `spelling_checked` 与 `spelling_stamp`，保持一致的重新校准语义。涉及水合对账状态处理，按规则标记需人工复核语义。
**Verification:** 已重新读取修改后的 `lib.rs:118-122` 与 `actions.rs:81-87` 并核对 diff；`cargo check -p opencode-feature-workspace-registry --offline` 通过。验证在 main checkout（`D:/01-project/02-opensource/opencode`）执行。

### WR-02: 新菜单的归属状态会被被替换旧菜单的 dismiss 回调清空

**Files modified:** `packages/desktop/features/workspace-registry/src/state.rs`, `packages/desktop/features/workspace-registry/src/actions.rs`
**Commit:** `2a49cdf88a`
**Status:** fixed: requires human verification
**Applied fix:** 为每次 `open_workspace_menu` 从 `State::next_token` 生成唯一 `token`，`MenuState::Owned` 增加 `token` 字段，菜单 tag 追加该 token；pick 回调将同一 token 传给 `clear_menu_owner`，只有 scope/generation/token 全部匹配时才把 `Owned` 清回 `Closed`。旧菜单被新菜单替换时，旧回调不再清掉新菜单归属。涉及菜单归属状态机，按规则标记需人工复核语义。
**Verification:** 已重新读取修改后的 `state.rs:93-101` 与 `actions.rs` 菜单打开/清理路径并核对 diff；`cargo check -p opencode-feature-workspace-registry --offline` 通过；feature clippy 在后续 WR-03/WR-04 后统一复跑通过。验证在 main checkout（`D:/01-project/02-opensource/opencode`）执行。

### WR-03: 过期作用域对话框走 Escape 时仍会恢复旧作用域 `return_focus`

**Files modified:** `packages/desktop/features/workspace-registry/src/actions.rs`
**Commit:** `f703687d0d`
**Status:** fixed: requires human verification
**Applied fix:** Rename/Remove 对话框仍把 `return_focus` 保存在 `DialogState` 中，但注册到通用 overlay 栈时改为 `on_overlay_opened(id, None)`；Escape 经 `apply_effects` 调用 `cancel_dialog` 时，由 `cancel_dialog` 的 `is_current(scope, generation)` 校验决定是否 `tx.return_focus`，避免通用 overlay 栈在 dismiss 回调校验前无条件恢复旧作用域焦点。涉及焦点恢复状态顺序，按规则标记需人工复核语义。
**Verification:** 已重新读取修改后的 `actions.rs` 两个对话框打开路径并核对 diff；`cargo check -p opencode-feature-workspace-registry --offline` 与 `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` 通过。验证在 main checkout（`D:/01-project/02-opensource/opencode`）执行。

### WR-04: Impossible-state guard — `generation != 0` 跳过分支（necessity）

**Files modified:** `packages/desktop/features/workspace-registry/src/actions.rs`, `packages/desktop/features/workspace-registry/src/lib.rs`
**Commit:** `74feaf48e6`
**Status:** fixed: requires human verification
**Applied fix:** 经核对为真实死分支（`ScopeState::new` 固定 generation = 1，提升路径均 `.max(1)`，`add_folder` 在 `ensure_scope_exists` 后捕获非零 generation）；删除 `add_folder` 回调与 `drain_picked` 中的 `!= 0` 短路条件，始终比较 `scope_generation(scope) != Some(expected)`，避免未来出现 0 时静默关闭陈旧回调保护。按 necessity 移除规则标记需人工复核语义。
**Verification:** 已重新读取修改后的 `actions.rs` 与 `lib.rs:253-257` 并核对 diff；`cargo check -p opencode-feature-workspace-registry --offline` 与 feature clippy `-D warnings` 通过。验证在 main checkout（`D:/01-project/02-opensource/opencode`）执行。

## Evaluated Out-of-Scope Info Findings (not modified)

- **IN-01:** `03-01-SUMMARY.md` 证据引用/命令范围漂移。属规划证据文档修正，不在本轮允许修改的 Phase 3 源文件范围（feature crate / adapter），保留在 `03-REVIEW.md`，未修改。
- **IN-02:** `ScrollState` 隐式状态机收敛。属基线结构重构；本轮未改动滚动恢复实现，按“保留基线、最小修复”约束未重构，保留在 `03-REVIEW.md`。
- **IN-03:** 滚动恢复一次性 `restore_issued` 在内容高度变化/钳制下可能丢保存位置。修复需调整滚动恢复状态机并需要真实宿主观测，超出本次 Warning 修复范围，保留在 `03-REVIEW.md`。

## Verification (main checkout)

设备：main checkout `D:/01-project/02-opensource/opencode`（按约束未使用 worktree/branch）。

| Check | Result |
|-------|--------|
| `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | 通过（每次修复后复跑） |
| `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | 通过（无诊断） |
| `cd packages/desktop && cargo check -p opencode-desktop --offline` | 通过（仅既有警告） |
| `cd packages/desktop && cargo build -p opencode-desktop --offline` | 通过 |
| `cd packages/desktop && pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed)` |
| `cd packages/desktop && pwsh scripts/web.ps1 -Check` | 通过（`web clock: 2083 files in 60 crates, no std::time::Instant or SystemTime::now`） |
| `.\target\debug\opencode-desktop.exe --list-stories` | `Workspaces/Registry` 存在 |
| `.\target\debug\opencode-desktop.exe --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant Lifecycle --settle --at 1.0 --tree <temp>/w03-registry-story.json` | 渲染成功（临时树文件已清理）；仅模型/Story 证据，非真实宿主持久化证据 |

约束核对：仅修改 `packages/desktop/features/workspace-registry/src/{actions,lib,state}.rs`；无新依赖/i18n key/`DialogSize`/App 字段/测试；状态仍在 `StateSlots`；最终行数 `actions.rs` 717、`lib.rs` 511、`state.rs` 417（均 ≤800）；`git status --short -- packages/desktop` 干净（`03-REVIEW-FIX.md` 未提交）。

---

_Fixed: 2026-12-27T09:06:33Z_
_Fixer: the agent (gsd-code-fixer)_
_Iteration: 1_
