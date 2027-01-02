---
phase: 09-ui-05-show-more
reviewed: 2027-01-01T00:00:00Z
depth: standard
files_reviewed: 11
files_reviewed_list:
  - packages/desktop/features/workspace-registry/src/waterline.rs
  - packages/desktop/features/workspace-registry/src/row_view.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/sessions.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/view.rs
  - packages/desktop/crates/opencode-i18n/locales/rune/en.json
  - packages/desktop/crates/opencode-i18n/locales/rune/zh.json
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs
findings:
  critical: 0
  warning: 2
  info: 6
  total: 8
  necessity: 0
status: issues_found
---

# Phase 09: Code Review Report

**Reviewed:** 2027-01-01T00:00:00Z
**Depth:** standard
**Files Reviewed:** 11
**Status:** issues_found

## Summary

本次审查覆盖 Phase 09（UI-05 会话水位线与 Show more）的 11 个源文件：`waterline.rs` 纯计算/状态/抬升/折叠与 Show more 渲染、`row_view.rs` 共享选中谓词、`state.rs` 内存水位 map 与切片入口、`lib.rs`/`sessions.rs` 生命周期清理与 `after_stream` 接线、`actions.rs` 折叠接线、`view.rs` 渲染与焦点顺序、en/zh 复数键以及 Story variant 9。

整体实现与 locked 公式（`effective`、`next_waterline`、`fold_baseline`/`fold_reset`、`index < 50`、尾部 `<=5` 揭示全部、单选共享谓词）和 D-01..D-08 的字面契约一致；`waterlines` 未进入 `WorkspaceRegistry`/`to_json`，稳态 `lift` 不写状态，切片入口与 D-06 key/焦点交接基本正确，en/zh 复数键与 `plural!` 回退链正确，行数上限也满足。

发现的问题集中在**行级内存状态生命周期**与**焦点恢复覆盖范围**：移除工作区后水位条目不会被清理，重新添加同一目录会继承旧 `stored`/`auto_high`；Show more 按钮在非点击路径卸载时不在焦点恢复机之内。其余为冗余字段、默认等价 map 写入、生产路径绕过纯 helper、硬编码行高及 Story fixture 副作用等质量项。

## Critical Issues

无 Critical 级别发现。

## Warnings

### WR-01: 移除工作区后 `ScopeState.waterlines` 条目残留，重新添加同一目录继承旧水位

**File:** `packages/desktop/features/workspace-registry/src/actions.rs:134-137`（另见 `waterline.rs:197-223`、`state.rs:51`）
**Issue:** `remove_in` 只调用 `apply_change(... doc.remove(...) ...)`，`model.remove` 仅移除 `expanded` key 并写入 `removedAt`，没有任何地方删除 `scope_state.waterlines` 中对应 `dir_key` 的条目。生命周期清理只覆盖 hydrate（`lib.rs:149`）、mode-off（`lib.rs:308-312`）、切 scope（`lib.rs:416`）和 reconnect（`sessions.rs:269`）。因此：
1. 用户对某行点击过 Show more 或触发过 `fold`/`lift`（例如 `stored=20, auto_high=40`）后移除该工作区，再通过 Add local folder / `register` 重新添加同一目录，`add_folder_in` 恢复记录并 `set_expanded(..., true)`，`rendered_sessions_for` 会直接使用残留 `stored`/`auto_high`，重开行显示旧的 20/40 条而不是基线 5，`lift` 的 `needs_lift` 也会以旧 `auto_high` 为下限。
2. 被移除目录的 map 条目直到下次 scope 切换/重连/模式切换才释放，`fold` 还会为每个折叠过的行插入条目，map 随移除/重加历史增长，且 `waterlines.is_empty()` 判断也会因残留条目误报变更（`lib.rs:308-312`）。
**Fix:**
```rust
// actions.rs: remove_in 成功后清理该行水位（或新增 waterline::forget(host, scope, key)）
fn remove_in(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, directory: &str) -> bool {
    let now = host.now_ms();
    let changed = apply_change(host, scope, |doc, platform| doc.remove(directory, platform, now));
    if changed {
        let key = directory_key(directory, host.host_platform());
        if let Some(scope_state) = host.registry_mut().scopes.get_mut(scope) {
            scope_state.waterlines.borrow_mut().remove(&key);
        }
    }
    changed
}
```
并在 `flush_loads` 或 `remove_in` 中按 `visible_set` 顺带修剪 `waterlines` 里已不在可见记录中的 key（`doc.visible()` 的规范化 key 集合），保证移除/损坏文档场景下条目有界。

### WR-02: Show more 按钮非点击卸载时不在焦点恢复状态机内，键盘焦点可能悬空

**File:** `packages/desktop/features/workspace-registry/src/waterline.rs:342-355`（另见 `focus.rs:251-272`、`focus.rs:344-350`、`focus.rs:88-95`、`waterline.rs:311-369`）
**Issue:** 终次点击的焦点交接只发生在 `show_more_row` 的 `.on_press` 分支（`!still_rendered` → `tx.focus(workspace_header_key(...))`）。但按钮还会在非点击路径下卸载：
- 焦点停在 `registry-waterline-more:<dir>` 时，后台 `session_event` 的 `Deleted`/`Archived`/`Moved` 或刷新使 `total` 降到与 `shown` 相等，按钮消失；
- 周期 availability 探测把行标记为 unavailable（`row_open` 变 false），整行内容（含 Show more）卸载。

`focus.rs::poll_focus_restore` 的入口守卫（`focus.rs:344-350`）只在 `Idle` 且 `focused` 以 `registry-row-session:` 开头时才进入跟踪，`rendered_session_owner`（`focus.rs:251-272`）与 `session_elem_matches` 也只识别 `registry-row-session:`；`show_more_row` 没有 `.on_focus_change` 处理，`passive_position`（`focus.rs:88-95`）也未把 `registry-waterline-more:` 视为可覆盖的侧栏位次。结果与 session 行消失时被 `SessionFocusRestore` 兜底的路径不同，Show more 按钮消失后没有搭建 `PendingRestore` 到所属 workspace header 的恢复路径，键盘用户可能丢失焦点（鼠标点击终次卸载有显式 focus，恰好掩盖了该缺口）。
**Fix:** 二选一并保持与 session 行一致：
1. 让焦点归属识别 `registry-waterline-more:`，把 owner 映射到该行的 workspace header（例如 `rendered_owner` 增加 more 分支，返回 `(dir_key, workspace_header_key(dir))`），并在 `poll_focus_restore` 的入口守卫中允许 `registry-waterline-more:` 进入跟踪；
2. 给 Show more 行加 `.on_focus_change`，失去焦点且当前帧已不再渲染该按钮时调用 `row_focus_lost` 等价的恢复流程，目标为 `workspace_header_key(dir_key)`。

## Info

### IN-01: `WaterlineState.required` 在所有写入路径中与 `auto_high` 恒等，属于冗余状态字段

**File:** `packages/desktop/features/workspace-registry/src/waterline.rs:29-34`
**Issue:** 逐条核对全部写入点：`apply_lift`（`waterline.rs:100-107`）同时写入 `auto_high = required` 与 `required = required`；`lift` 的提交（`waterline.rs:281-285`）同样写两者相等；`fold_reset`（`waterline.rs:86-92`）同时清零两者；`Default` 与 Story 构造也都保持相等。读取侧 `effective`/`show_more` 同时取两者最大值，`needs_lift`（`waterline.rs:95-97`）只看 `stored`/`auto_high`/`BASE_ROWS` 而不看 `required`。也就是说 `required` 在当前所有可达状态中永远等于 `auto_high`，不产生任何独立行为，却扩大了 `WaterlineState` 的写入契约（两个字段必须同步维护）。
**Fix:** 要么删除 `required` 字段并统一用 `auto_high`（同步更新 `effective`/`show_more`/Story 构造），要么给出它独立于 `auto_high` 的真实语义并让 `needs_lift` 参与计算（若保留，建议在结构注释中说明为何两者不复用）。

### IN-02: 从未抬升/点击过的行在折叠时仍写入默认等价的 `stored = 5` 条目

**File:** `packages/desktop/features/workspace-registry/src/waterline.rs:81-92`（`fold` 见 `waterline.rs:197-223`）
**Issue:** `WaterlineState::default()` 为 `stored = 0, auto_high = 0, required = 0`，`effective(total, 0, 0, 0)` 已经通过 `BASE_ROWS = 5` 得到与 `stored = 5` 完全相同的结果。但 `fold_reset(Default, 0)` 得到 `{ stored: 5, auto_high: 0, required: 0 }`，与 `current` 不等，于是每次真实折叠都会走 `registry_mut()` 并往 `waterlines` 插入一个行为等价的条目（含零 session 的普通折叠行）。这使 09-01 威胁表 T-09-04 中“map entries are only inserted for open visible rows that actually lift”的前提失效，也加剧了 WR-01 的条目堆积与 `waterlines.is_empty()` 的误判。
**Fix:** 在 `fold` 写入前归一化默认等价状态，例如：
```rust
let next = fold_reset(&current, required_at_fold);
let baseline_is_default = current == WaterlineState::default()
    && next.auto_high == 0
    && next.required == 0
    && next.stored == BASE_ROWS;
if baseline_is_default || next == current {
    return false;
}
```
（或让 `fold_reset`/`WaterlineState` 以 `BASE_ROWS` 作为 `stored` 的默认下界，使 `Default` 与折叠基线表示同一状态。）

### IN-03: `lift` 提交阶段重复实现 `apply_lift` 的写入，生产路径绕过已导出纯 helper

**File:** `packages/desktop/features/workspace-registry/src/waterline.rs:281-285`（对比 `waterline.rs:100-107`）
**Issue:** `lift` 先以 `needs_lift(&state, required)` 过滤 pending，然后在提交循环中直接 `entry.auto_high = required; entry.required = required;`。这与 `apply_lift` 的语义完全重复，且生产上唯一真正改变水位状态的路径没有调用 `apply_lift`；目前 `apply_lift` 只被 Story（`v11.rs` `wl3`/`wl5`）调用。若今后修改 `apply_lift`（例如只更新其中一个字段或追加不变量），生产 `lift` 与 Story 纯函数会静默分叉。
**Fix:** 提交循环改为调用 `apply_lift`（可保留 `needs_lift` 过滤，或根据 `apply_lift` 返回值决定是否计入 pending），确保单一写入语义：
```rust
for (key, required) in pending {
    let entry = map.entry(key).or_default();
    let _ = apply_lift(entry, required);
}
```

### IN-04: `show_more_row` 硬编码行高 `28.0`，与 `row_view::SESSION_ROW_H` 重复

**File:** `packages/desktop/features/workspace-registry/src/waterline.rs:332`（对比 `packages/desktop/features/workspace-registry/src/row_view.rs:17`）
**Issue:** Show more 行与 session 行同属会话列表视觉列，但高度写成字面量 `.h(28.0)`，而 session 行使用 `pub(crate) const SESSION_ROW_H: f32 = 28.0`（`row_view.rs:17`）。当前数值一致，但未来调整 session 行高时两处会漂移，且 `waterline.rs` 已依赖 `row_view`（`is_session_selected` 导入），引用常量没有额外耦合。
**Fix:** 使用 `crate::row_view::SESSION_ROW_H` 替代字面量 `28.0`（如需保持 D-06 文档中的数值，可在测试/Story 中验证常量值仍为 28.0）。

### IN-05: `shown < total`（是否渲染 Show more）在 `view.rs` 与 `focus_order` 两处重复维护

**File:** `packages/desktop/features/workspace-registry/src/view.rs:153-155`（`focus_order` 见 `view.rs:516-518`）
**Issue:** `sidebar` 用 `let shown = sessions.len(); if shown < total { show_more_row(...) }`，`focus_order` 用 `if sessions.len() < reg.sessions_for(&scope, &key).len() { out.push(more_logical_key(&key)); }` 重新计算同一条件。两处当前一致，但分别直接读 `rendered_sessions_for` / `sessions_for` 并重复 `total - shown` 推导；正是 Phase 9 研究 P-03 记录的“focus 与渲染切片漂移”风险点，后续任何一处引入额外条件（例如可用性再判断或空列表特例）都会让键盘顺序与实际按钮不一致。
**Fix:** 在 `State` 增加单一判定（例如 `pub(crate) fn show_more_for(&self, scope, key) -> Option<usize>` 返回 `Some(total - shown)`，同时供 `sidebar` 与 `focus_order`/`show_more_row` 使用），保证按钮是否渲染与焦点顺序来自同一来源。

### IN-06: Story variant 9 的 fixture reset 调用应用级 poll 并修改共享槽位，超出 Story 局部副作用约束

**File:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs:423-425`
**Issue:** `seed_fixture9` 在 Story reset 期间直接调用 `crate::session_menu::hydrate(s)` 与 `crate::session_viewed::poll(s, &mut rune::Tx::default())`，目的是提前推进 `MENUS`/`VIEWING` 版本，使 `host.session_stamp(&server)` 与后续稳定 stamp 一致（09-03 SUMMARY 记录的 Rule 1 auto-fix）。这会从 Story fixture 初始化修改应用级共享槽位（且依赖这两个内部 poll 的调用顺序与版本行为）；`packages/desktop/AGENTS.md` 要求 Story 的副作用保持局部于 Story、可安全重复探索，而 reset 只对 variant 9 执行这些应用级调用，属于把内部时序绕过写进了 Story fixture。
**Fix:** 优先在真实帧流程就绪后再 seed（或让 `seed_sessions_for_fixture` 支持在 host 提供稳定 stamp/seeding 时机，例如在 fixture 上延迟到首次 `flush_loads` 后写入），避免 Story 直接驱动 `session_menu`/`session_viewed` 内部 poll；若短期只能保留该调用，至少在函数注释中明确说明版本耦合点与移除条件，防止内部 poll 行为变化后 seed 再次被 `flush_loads` 覆盖。

---

_Reviewed: 2027-01-01T00:00:00Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
