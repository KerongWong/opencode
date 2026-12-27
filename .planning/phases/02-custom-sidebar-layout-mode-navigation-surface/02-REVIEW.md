---
phase: 02-custom-sidebar-layout-mode-navigation-surface
reviewed: 2026-12-27T07:26:43Z
depth: standard
files_reviewed: 41
files_reviewed_list:
  - packages/desktop/apps/desktop/Cargo.toml
  - packages/desktop/apps/desktop/src/dialogs/settings/mod.rs
  - packages/desktop/apps/desktop/src/exports.rs
  - packages/desktop/apps/desktop/src/kernel.rs
  - packages/desktop/apps/desktop/src/session/meta/status.rs
  - packages/desktop/apps/desktop/src/shell/nav/layout_state.rs
  - packages/desktop/apps/desktop/src/shell/tabs/actions.rs
  - packages/desktop/apps/desktop/src/shell/tabs/navigation.rs
  - packages/desktop/apps/desktop/src/shell/view/composer.rs
  - packages/desktop/apps/desktop/src/shell/view/mod.rs
  - packages/desktop/apps/desktop/src/shell/view/sidebar.rs
  - packages/desktop/apps/desktop/src/shell/view/sidebar/pinned_area/split.rs
  - packages/desktop/apps/desktop/src/shell/view/sidebar/selection/mod.rs
  - packages/desktop/apps/desktop/src/shell/view/sidebar/selection/model.rs
  - packages/desktop/apps/desktop/src/stories/order.rs
  - packages/desktop/apps/desktop/src/stories/shell/mod.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/workspace/mod.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/workspace/servers/adapter.rs
  - packages/desktop/apps/desktop/src/workspace/system/notifications.rs
  - packages/desktop/apps/desktop/src/workspace/windows/settings_sync.rs
  - packages/desktop/Cargo.lock
  - packages/desktop/Cargo.toml
  - packages/desktop/crates/opencode-i18n/locales/rune/en.json
  - packages/desktop/crates/opencode-i18n/locales/rune/zh.json
  - packages/desktop/features/settings/src/host.rs
  - packages/desktop/features/settings/src/lib.rs
  - packages/desktop/features/settings/src/mode_card.rs
  - packages/desktop/features/settings/src/new_navigation.rs
  - packages/desktop/features/settings/src/pages/sidebar_nav.rs
  - packages/desktop/features/settings/src/search/mod.rs
  - packages/desktop/features/workspace-registry/Cargo.toml
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/dialog.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/project.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/time.rs
  - packages/desktop/features/workspace-registry/src/view.rs
findings:
  critical: 0
  warning: 0
  info: 3
  total: 3
  necessity: 0
status: clean
---

# Phase 02: Code Review Report

**Reviewed:** 2026-12-27T07:26:43Z
**Depth:** standard
**Files Reviewed:** 41
**Status:** clean

## Summary

本轮复查覆盖 Phase 2 原始 7 个文件，以及修复提交 `80b3a0f697`、`4e1c3e0ce2`、`e288a53be7`、`fc0eb0dbf2`、`fc150aea79` 触及的全部文件，共 41 个源/配置文件。逐项阅读了修复 diff 与当前完整实现，并交叉核对 `02-UI-SPEC.md`、`02-01-PLAN.md`、相关滚动/宿主/设置同步实现及调用方。

验证结果：

- **CR-01 已修复（自包含）**：`packages/desktop` 相对 HEAD 无未提交源文件（`git status --porcelain -- packages/desktop` 与 `git diff HEAD -- packages/desktop` 均为空）；在 `packages/desktop` 下执行 `cargo check -p opencode-desktop` 通过，干净 HEAD 快照可编译。
- **WR-01 已修复**：`layout_state.rs` 的 `open_sidebar` 对宽窗口继续通过 `toggle_sidebar` 展开，对窄窗口（`shows_sidebar() == false` 且布局有侧栏）记录 `sidebar_open = true`；`settings_sync.rs` 的 `apply_settings_diff` 在跨窗口 Settings 切入 Registry 时于 `sync_tab_layout` 后调用 `open_sidebar`。同窗口 `pick_mode` 与跨窗口同步路径现在一致。
- **WR-02 已修复**：`view.rs` 将 `registry-scroll` 契约 key 放到 scroller 外层容器，内部 viewport 仍由 `Scroller::prepare_viewport` 持有真实的 `workspace-registry-scroll:<scope>` 滚动 key；`stamp` 的 gutter 查询、滚动恢复、`scroll_into_view_in` 与 `reveal_uid` 均继续使用真实滚动 key。
- **WR-03 已修复**：Open tabs strip、工作区行、会话行及右键标题/重命名与移除对话框标题统一经 `single_line_title` 单行化；`ctx_title`、`menu_title` 均改为规范化后的显示标题。
- **WR-04 已修复**：overlay 注册与 render 增加 `registry_mode` / `registry_enabled` 闸门；feature `poll` 在离开 Registry 模式时关闭 dialog、清空 drag/pending picks/picked/scroll sink；`is_current` 及 `apply_change`、`register_in`、`add_folder`、`set_scroll_top`、`drain_scroll` 等写路径均在模式关闭时拒绝；story 的 `reset` 同步把 fixture 切到 Registry 模式以覆盖新闸门。

未发现新的 Critical 或 Warning。此前 IN-01（关闭 Registry 时 poll 读取/变更 Registry 状态并返回 `changed = true`）已随 WR-04 的早退与清理逻辑解决。以下保留 3 条 Info 级建议。

## Narrative Findings (AI reviewer)

## Info

### IN-02: Registry 模式下 `sidebar_shows_draft_title` 仍引用未挂载的 `sidebar_draft_region`

**File:** `packages/desktop/apps/desktop/src/shell/view/composer.rs:116-124`, `packages/desktop/apps/desktop/src/shell/view/composer.rs:164-169`
**Issue:** `sidebar_shows_draft_title` 匹配 `NavSurface::Sessions | NavSurface::Registry`，但 Registry 的 Open tabs strip 没有渲染官方 Sessions 列表中的 `sidebar_draft_region`。草稿编辑时 `resolve_retained_change` 可能返回未挂载 region 的 token，导致 retained fast path 失效或在草稿标题每次变化时回退到更粗的 root/region 重建。
**Fix:** 为 Registry Open tabs strip 的草稿标题提供独立 `RetainedRegion`（或在 Registry 模式下把该刷新并入 strip 的现有 region），否则不要在 Registry 模式下返回 `sidebar_draft_region` token。

### IN-03: Registry region stamp 混合较宽的全局/粗粒度 Tracked 版本

**File:** `packages/desktop/apps/desktop/src/workspace/registry.rs:69-107`, `packages/desktop/apps/desktop/src/workspace/registry.rs:109-177`
**Issue:** `stamp`/`session_stamp` 同时哈希 `Tracked::version` 的 `source`、`sessions`、`projects`、`running`、`requests`、`pending`、`inboxes`、`recent_page`、`queue.starts`、`unsent`、`project_state.closed`、`sidebar_inbox`、`checkout` 及全局 `servers::version()`、`servers::runtime::version()`、`projects::home::store_version()`、`owners::version()`、`list_stamp::stamp(s)`。其中大量变化与活动 scope 下 Registry 可见内容无关，可能使 Registry 侧栏 region 在无关会话/服务器/预览变化时过度重建。
**Fix:** 将 stamp 收窄为活动 scope 相关的 open-tab/session/status/time-bucket 摘要，复用/新建类似 `open_tabs_sessions_stamp` 的窄摘要；若因跨模块耦合暂不处理，可在 SUMMARY/注释中明确记录为已知 Phase 2 取舍。

### IN-04: `single_line_title` 的路径派生 fallback 未单行化

**File:** `packages/desktop/features/workspace-registry/src/view.rs:340-342`
**Issue:** `workspace_row` 先构造 `fallback_title = default_title(directory)`，再调用 `single_line_title(title, &fallback_title)`；`single_line_title` 在 `title` 为空白时直接返回未规范化的 fallback。POSIX 目录名合法包含换行/制表符，若存储记录的 `title` 为空则 fallback 仍可能把换行带入 28pt 单行 row。
**Fix:** 对路径派生 fallback 也做一次规范化（例如先 `let fallback_title = single_line_title(&default_title(directory), "").into_owned();` 再作为 fallback 传入），或将 `default_title` 的输出约定为单行。

---

_Reviewed: 2026-12-27T07:26:43Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
