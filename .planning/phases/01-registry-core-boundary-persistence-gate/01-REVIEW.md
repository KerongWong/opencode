---
phase: 01-registry-core-boundary-persistence-gate
reviewed: 2026-12-24T14:08:08Z
depth: standard
files_reviewed: 7
files_reviewed_list:
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/features/workspace-registry/src/model.rs
findings:
  critical: 0
  warning: 2
  info: 1
  total: 3
  necessity: 0
status: issues_found
---

# Phase 01: Code Review Report

**Reviewed:** 2026-12-24T14:08:08Z
**Depth:** standard
**Files Reviewed:** 7
**Status:** issues_found

## Summary

本次审查覆盖 Phase 01 的 5 份阶段文档与 2 个 Rust 源文件，并把文档陈述与仓库内实际实现（`lib.rs`、`path.rs`、`opencode-storage`、`opencode-kit::servers::key`、`dirs.rs`、Rune playground 键位分发、`stories` 注册与 `order.rs`）交叉核对。

`WorkspaceRegistry::remove` 的严格 no-op 主线、Story 的 `No-op guard` 变体与 `t`/`b`/`g`/`x` 触发器、`Last changed` 可观察行、证据分级说明与各阶段状态文案整体与计划一致；`g` 替代原拟 `k` 也在 Rune playground 的 `nav.rs`（`j`/`k` 保留给故事导航）中得到了证实。发现 2 个 Warning 与 1 个 Info：损坏文档中重复目录键会阻碍可见记录的移除、真实宿主基线的数据库路径示例漏掉 `rune-opencode` 应用目录、决策记录对只读基线的引用不是逐字原文。未发现 Critical 问题，也未发现可证明的 necessity 问题（`necessity: 0`）。

## Narrative Findings (AI reviewer)

## Warnings

### WR-01: `remove` 只检查“首个匹配记录”，损坏文档中的重复目录键会阻断可见记录的有效移除

**File:** `packages/desktop/features/workspace-registry/src/model.rs:163-176`（相关：`59-83`、`264-268`）
**Issue:** `remove` 先通过 `self.find(&key, platform)` 取 `entries` 中首个目录键匹配项（`264-268` 的 `position` 不区分 `removed_at`），随后若该项 `removed_at.is_some()` 就直接返回 `false`。`from_json` 对 `entries` 不去重，因此损坏文档完全可能包含同一目录键的两条记录，例如 `{"entries":[{"directory":"/a","title":"old","order":0,"createdAt":1,"removedAt":2},{"directory":"/a","title":"new","order":1,"createdAt":3}]}`。此时 `visible()` 会返回第二条可见 `/a` 行，但 `remove("/a", Linux, now)` 因为首个匹配项已移除而返回 `false`：不写 `removedAt`、不清理该记录自身 `expanded` key、不返回 changed，侧栏对该可见行的移除会静默失败。该行为与函数 doc comment “Masks the first matching visible record” 以及本阶段固化的规则“仅对存在的可见记录（`removedAt` 为空）首次有效移除才……返回 changed 并写入”不一致。
**Fix:** 在 `remove` 中查找“首个可见的匹配记录”，而不是复用包含已移除记录的 `find`：

```rust
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    if !registrable(directory, platform) {
        return false;
    }
    let key = directory_key(directory, platform);
    let Some(index) = self.entries.iter().position(|entry| {
        entry.removed_at.is_none() && directory_key(&entry.directory, platform) == key
    }) else {
        return false;
    };
    self.entries[index].removed_at = Some(now_ms as f64);
    self.expanded.remove(&key);
    true
}
```

（保留 `find` 供其他调用方使用；若希望从源头消除歧义，也可在 `from_json` 中按 `directory_key` 去重。）

### WR-02: 真实宿主基线记录的 SQLite 数据库路径漏掉 `rune-opencode` 应用目录

**File:** `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md:14`（相关：`:86`）
**Issue:** 文档把 `RUNE_DIRS_ROOT` 下的数据库路径示例写成 `<RUNE_DIRS_ROOT>/data/opencode.sqlite`（`:86` 的观察配置记录表也重复了同一路径）。实际路径为 `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`：`Bases::rooted` 把 `data` 基础目录设为 `<root>/data`（rune `crates/rune-core/src/dirs.rs:345-355`），`Bases::app(app_id)` 追加应用目录 `path(&id)`（同文件 `332-342`），`apps/desktop/src/workspace/system/dirs.rs:39-45` 在 `dirs.is_rooted()` 时直接使用 `APP_ID = "rune-opencode"`（不追加 `.debug`），随后 `crates/opencode-storage/src/native/mod.rs:123` 在 `data` 目录下打开 `opencode.sqlite`。按当前文档，人工验收者在 `<RUNE_DIRS_ROOT>/data` 下找不到数据库，可能误判为未写入。另外，`RUNE_DIRS_ROOT` 模式下目录名固定为 `rune-opencode`，`rune-opencode.debug` 只适用于未设置 `RUNE_DIRS_ROOT` 的 debug 构建，文档应明确区分，避免验收者尝试 `<root>/data/rune-opencode.debug`。
**Fix:** 把两处示例改为 `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`（或相对写法 `data/rune-opencode/opencode.sqlite`），并补一句“设置 `RUNE_DIRS_ROOT` 后应用目录名固定为 `rune-opencode`，不再附加 `.debug` 后缀”。

## Info

### IN-01: 决策记录引用的原基线“移除”表述不是逐字原文

**File:** `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md:13`（相关：`:16`）
**Issue:** 文档以代码样式引用原行为基线「移除与恢复」为 `重复移除、找不到或不可登记目录，移除为 no-op`，但只读基线 `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md:127` 的实际原文是 `重复移除保留第一次写入的时间戳，已移除或不可登记目录的移除为 no-op`。第 16 行再次使用“重复移除、不可登记或找不到目录的移除为 no-op”并置于引号内。语义接近但并非逐字引用；在承载规格冲突裁决的决策记录里，引用与原文不一致会削弱后续核对与回溯。
**Fix:** 用逐字原文引用第 127 行（或明确标注为“概要/改述”），例如：`重复移除保留第一次写入的时间戳，已移除或不可登记目录的移除为 no-op`。

---

_Reviewed: 2026-12-24T14:08:08Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
