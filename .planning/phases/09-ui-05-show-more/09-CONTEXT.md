# Phase 9: UI-05 会话水位线与 Show more - Context

**Gathered:** 2027-01-01
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 9 delivers UI-05 session waterline (`WAT-01`..`WAT-12`, CR-02 `index < 50` lift, `DC-13`/`DC-18`/`DC-19`) inside `packages/desktop` only:

1. New single-word feature module `packages/desktop/features/workspace-registry/src/waterline.rs` holding pure waterline math (`required_row` / `next_waterline` / effective / remaining-hidden helpers, `WaterlineState`/per-row state), the independent monotonic auto-lift high-water bookkeeping, fold-reset edge, Show more edge, and localized Show more row/button rendering contract.
2. `ScopeState` gains memory-only per-scope waterline state (`ScopeState::waterlines`); it lives only inside `StateSlots` memory, never in `WorkspaceRegistry`/`to_json()`/`PartialEq`, and NEVER causes `storage_write_json`/`set_expanded`/`set_scroll_top`.
3. `State::rendered_sessions_for` (`state.rs:432`, Phase 8 seam) is the single slice switch point: `open` rows return the waterline-visible slice (first `effective` sessions of the full loaded slice, `effective = min(total, max(5, stored, auto_high, required))`); collapsed/unavailable/non-active rows return empty. `view::session_rows`, `focus_order`, `nav_order`, `unread_uids`, `reveal_uid`, `focus.rs` `rendered_session_owner`, and stamp predicates all consume the same visible slice.
4. `view.rs` renders exactly the visible slice through the existing `row_view::session_rows` markup path and appends a localized bottom `Show more` row/button only when `open && effective < total`; button label uses `N = remaining_hidden = total - effective`, each activation reveals the next 5 or all remaining when `<= 5` remain (then button disappears), zero Registry storage writes, no collapse of already-visible rows, no `Show less` ever.
5. Attention/selection auto-lift: over the whole loaded session slice (including below-waterline/unmounted sessions), a session whose resolved primary status is `working`/`approval`/`input` OR which is currently selected (shared `is_session_selected` predicate identical to row highlight) at 0-based `index < 50` lifts that row's effective waterline to at least `index + 1` (index 49 → 50, index 50 → no lift); non-selected `unread`/`failed`/`idle` never lift; auto-lift never scrolls the viewport.
6. Shared `view::focus_order` includes rendered `Show more` buttons (`DC-19`), keyboard navigation reaches them when rendered, non-terminal clicks keep focus on the button, the terminal click that hides the button moves focus to the owning visible workspace header (`workspace_header_key(dir_key)`); element key is `registry-waterline-more:<dir_key>` (never a `registry-row-` prefix).
7. i18n: plural-safe `Show more` keys in `en.json` (`.one` + `.other`) and `zh.json` (`.other`), label count `N = total - effective`; exact wording/styling stays close to requirement-v2 `Show N more` / `显示更多 N 条` (planner/UI-SPEC may finalize exact copy).
8. Story `Workspaces/Registry` appends variant `9` `("Waterline", 9)` with a `>=51` synthetic slice pure trace proving `index 49 → 50`, `index 50 → no lift`, selected `idle`/`failed` lift vs non-selected `unread`/`failed`/`idle` no lift, fold baseline behavior, monotonic/no-mutation steady state, and JSON with no waterline keys, plus a safe real-view preview; fixtures seed `Loaded` using the current `host.session_stamp`; existing variants `0..8` remain untouched; `v11.rs <= 520` raw lines, main Story `<= 720`.
9. Real-host synthetic checks (separate evidence class) show Show-more click/lift leave `workspace-registry.v1` `value`/`updated_at` unchanged after settle while restart resets waterline and `expanded` persists; `index=50` is claimed only via Model/Story, never live; human visual/keyboard rows stay `pending (manual/human-attended)`.

Out of scope: UI-06 add-auto-open (`add_open.rs`, Phase 10), independent orphan `expanded` maintenance (`maintenance.rs`/`MaintainExpanded`, Phase 11), bounded evaluations/bookkeeping reconciliation (Phase 12), any change to official Projects/Tabs/Sessions/HIST or `packages/core`/Protocol/Server/Schema/TUI/pinned Rune, new dependencies, new `struct App` fields, automated tests under `packages/desktop`.

</domain>

<decisions>
## Implementation Decisions

### 自动抬升单调性（本次讨论用户拍板）
- **D-01:** 自动抬升使用**独立的内存单调高水位**（建议命名 `auto_high`，按规范化 `dir_key` 存在 `ScopeState.waterlines` 内）；`effective = min(total, max(5, stored, auto_high, required))`。注意力/选中状态清除或刷新导致 `required` 回落后，行保持打开期间已自动揭示的会话**不自动缩回**（满足 WAT-09“运行期只升不降 / 不因注意力清除或刷新自动下降”）。`stored` 仍只在 Show more 点击、折叠重置、生命周期重置时改变；`auto_high` 只在真实自动抬升（`required > 当前 max(stored, auto_high)` 且行 `open`）时上升，并在真实抬升的帧内**最多一次批量 `registry_mut()`/slot bump** 提交该帧所有行抬升，稳态帧零状态突变、零 slot bump、零存储写。 — **Reversibility:** reversible — 纯内存字段 + 渲染切片公式；移除或改回派生公式只影响本 crate 的渲染与抬升计算，不涉及持久化格式或公开契约
- **D-02:** 折叠工作区行时采用用户选择的「并入基线 max」语义：`stored = max(5, required_at_fold, auto_high)`，随后清空该行 `auto_high`。即折叠前一瞬已通过手动 Show more 或自动抬升揭示的会话在重开后仍保留（不会被折叠缩回到 `max(5, required_at_fold)` 以下），重开从该基线加当前 `required` 起算，无 bare-5 重弹跳；此决定扩展了 WAT-10 “重置为 max(5, required_at_fold)”的字面基线以包含折叠前已揭示的自动抬升高水位，下游 planner/verifier 以本用户决定为准。 — **Reversibility:** reversible — 折叠边界的纯内存状态赋值，仅影响该行后续重开时的可见条数
- **D-03:** 自动抬升需求 `required` 从整行**已加载会话切片**（`State::sessions_for`，最多 50 条，包含水位线以下/未挂载行）派生，不依赖已挂载会话行回调；仅 0-based `index < 50`（`take(50)`，最大抬升 50）参与；状态为 `working`/`approval`/`input` 或满足共享 `is_session_selected` 选中谓词的会话贡献 `index + 1`；非选中 `unread`/`failed`/`idle` 不贡献；`status.resolve()` 严格按 STAT 优先级；自动抬升绝不调用 `scroll_into_view`/主动滚动视口。 — **Reversibility:** reversible — 纯函数计算 + 渲染读取
- **D-04:** 生命周期与翻转边界（依 WAT-11、`SUMMARY.md` 与用户确认）：水位状态（`stored` 与 `auto_high`）仅内存、严格按 server scope 隔离；在 `ScopeState` 新建/新文档 hydrate、完整重载/`session_reconnected` 清缓存重载、应用刷新/重启、离开 Custom sidebar 模式（`clear_disabled_state`）、切 scope 离开（非活动 scope 清理，满足有界内存）时全部回基线；普通增量 session 事件（`session.created`/activity 等）永不清除已升高的 `stored`/`auto_high`；`unavailable` 翻转只令 `open=false` 隐藏内容，不清除 `stored`/`auto_high`，恢复可用后按单调 `max` 恢复；同一 scope 内 Standard↔Narrow 壳折叠保留。`.planning/research/ARCHITECTURE.md` 中“跨 mode/scope 保留”的旧表述被 WAT-11 与本条覆盖，不采用。 — **Reversibility:** reversible — 运行时清理点接线，不改存储 schema
- **D-05:** Show more 公式与按钮契约（`DC-13`/`DC-03` 锁定）：`effective = min(total, max(5, stored, auto_high, required))`；`remaining_hidden = total.saturating_sub(effective)`；按钮只在 `open && effective < total` 时渲染（`total <= 5` 自然无按钮）；点击 `next_waterline`：`base = max(stored, effective, auto_high)`，`total <= base → base`，否则 `total - base <= 5 → total`，否则 `(base + 5).min(total)`；仅在 `next != stored` 时更新 `stored = next` 并 `tx.instant()`（不满足则零 slot touch）；尾部 `<= 5` 一次揭示全部并立即隐藏按钮；点击不折叠任何已可见行、零 Registry 存储写、无 Show less。 — **Reversibility:** reversible — 纯公式/内存状态与按钮显隐
- **D-06:** 共享消费切片与键盘/焦点（`DC-18`/`DC-19` 锁定）：Phase 8 的 `State::rendered_sessions_for` 是唯一切片入口，Phase 9 只改其实现为水位切片；`view.rs` `if open` 分支把 `&sessions[..shown]` 传给现有 `row_view::session_rows`（不另写行 markup，保留 lifted 行 status `a11y_hidden`、时间 description、官方打开流程）；`focus_order` 含所有可见 header + `open` 行的 shown 内 session keys + 实际渲染的 Show more 按钮（顺序位于该行可见 session 之后）；`nav_order`/`unread_uids`/`reveal_uid` 只处理渲染 slice，`reveal_uid` 对未挂载 key 返回 `false`/no-op 且不调用 `scroll_into_view`；`row_view.rs` 提取共享 `is_session_selected` 供行高亮与水位线共用；Show more key 固定 `registry-waterline-more:<dir_key>`（helper `more_elem_key` 单一来源，避免 `registry-row-` 前缀误入 `passive_position` 抢焦），`.role("button")`/可见 label 与 `.label(...)` 对齐、`.append_control_description(...)` 上下文描述、`.focusable(true).press_on_return().focus_inset(p)`、`.h(28.0)`、逻辑 inset `.pl(30.0).pr(8.0)`、`.dir(rune::Direction::Auto)`、语义 `p.muted`/`p.text`、无 `.cursor`/自定义动画；非终次点击保持焦点，终次点击按钮卸载时显式 `tx.focus(workspace_header_key(dir_key), tx.focus_visible())` 到所属可见 header；`focus.rs` `rendered_session_owner` 只在当前渲染水位 slice 内匹配（保持精确字符串相等 `IN-03`）。 — **Reversibility:** reversible — 内部 helper/key/焦点接线，无存储或协议变化
- **D-07:** 渲染与稳态纪律（DBT-05 / WR-04）：仅阅读 `host.registry()` 与既有 `ScopeState` 内 `RefCell` 簿记；稳态帧 `required <= 当前` 时零水位状态突变、零 `registry_mut()`/slot bump、零 `to_json`/存储写；显示 slice 变化/按钮增删/真实抬升才做单次批量 slot 提交；`has_visible_time_rows` 保持使用 `rendered_sessions_for`（`open` 行非空 slice 即 true）；`model.rs`/存储文档 `to_json` 绝不出现 `waterline`/`watermark`/`revealed` key（WAT-11）。 — **Reversibility:** reversible — 运行时读写时序约束
- **D-08:** Story variant 9 与不可升级的种子事实：`Workspaces/Registry` 末尾追加 `("Waterline", 9)`（`VARIANTS[0..=8]` 与既有 KEYS 字节不变），trigger 使用未占用字符并首行加 variant 守卫；纯 trace 使用 `>=51` 合成 slice（精确固定标签/摘要）覆盖 `index 49 → 50`、`index 50 → 无抬升`、未选中/选中状态矩阵、fold baseline（含并入基线 max）、单调/稳态零突变、JSON 无水位 key；真实 view 预览点击走真实 `waterline::show_more` 边缘且不离开 Story；Story fixture 用 `seed_sessions_for_fixture` 时必须使用当前 `host.session_stamp(&server)`（并设置 `store.server`、行内 `server`、`row_index`、`doc.expanded=true`），防止下一帧 `flush_loads` 将种子冲掉；Story 无断言宏、无网络/真实存储写，标注 `persists() == false` / model-only；helper 全部放 `stories/shell/workspace_registry/v11.rs`，保持 `v11.rs <= 520`、主 Story `<= 720`、所有 touched `.rs` <= 760 target（<= 800 hard）。 — **Reversibility:** reversible — 仅 append-only Story 变体与 fixture 助手
- **D-09 [informational]:** 证据与验证分级（ACC-01/项目 guardrail）：零 `git add`/`git commit`/分支变更；`packages/desktop` 零自动化测试（无 `#[test]`/`#[cfg(test)]`/test 文件/mock）；证据严格分级记录 `[Model/Story — persists()==false]`、`[Build/check]`、`[Code audit]`、`[Real-host — synthetic-attendance]`，不得升级；`index=50` 仅 Model/Story 证明，绝不宣称 live；human visual/keyboard rows 保持 `pending (manual/human-attended)`。所需检查：`cargo build -p opencode-desktop`、feature clippy `-D warnings`、`pwsh scripts/web.ps1 -Check`、`pwsh scripts/guardrails.ps1` 14/14、手动只读 untracked `.rs` 检查。 — **Reversibility:** reversible — 流程与文档纪律

### Prior locked decisions carried forward (no re-ask)
- `DC-13`：Show more 标签 `N = remaining_hidden = total - effective`（隐藏总数）；每次点击揭示 5 条，尾部 `<= 5` 揭示全部并隐藏按钮；`en.json` 用 `.one`/`.other`，`zh.json` 用 `.other`，通过 `opencode_i18n::plural!` 渲染。
- `DC-18`：`nav_order`/`unread_uids`/`reveal_uid` 只覆盖渲染 slice；未挂载 key 的 `reveal_uid` 返回 no-op/false。
- `DC-19`：Show more 渲染时纳入 `focus_order`；终次点击焦点移到所属可见 header；非终次保持焦点；元素 key 无 `registry-row-` 前缀。
- `WAT-10`（被 D-02 用户决定扩展）：折叠重置基线不出现 bare-5 重弹跳；重开从基线 + 当前 `required` 起算。
- `WAT-11`：水位仅内存、per scope、无序列化 key；刷新/重载/重启/离开模式/切 scope 回基线；增量事件不重置。
- Phase 8 已锁定的 `row_open`/`open_keys`/`rendered_sessions_for` 切换点与 10 消费点接线（只替换 slice helper 实现一次到位）。

### the agent's Discretion
- Show more 的精确 en/zh 文案措辞与视觉微调由 planner/UI-SPEC 按 requirement-v2（`Show N more` / `显示更多 N 条`）与现有 `rune.registry.*` 语义 token 习惯定稿；本讨论未另立新偏好。
- Show more 点击后的视口滚动行为未单独拍板：遵循“自动抬升绝不滚动”的已锁规则；点击 Show more 沿用 Rune 现有焦点/布局默认（不新增主动滚动逻辑），若 UI-SPEC 有明确惯性滚动需求再在 plan 记录。
- 折叠/不可用等边缘的 `stored`/`auto_high` 清理细节按 D-02/D-04 实现；具体 `WaterlineState` 内部数据结构/常量命名由 planner 定。

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase requirements & roadmap
- `.planning/REQUIREMENTS.md` — WAT-01..WAT-12 全文；`DC-13`/`DC-18`/`DC-19`；Resolved decision summary
- `.planning/ROADMAP.md` — Phase 9 章节（Goal / Requirements / Hygiene must-haves / 5 条 Success Criteria / Research flag）与 Cross-Phase Hard Guardrails、Sidebar evidence classes
- `.planning/PROJECT.md` — Core Value、Constraints、Locked Decisions `<decisions>`、CR-02 `index < 50` 与 scope supersession
- `.planning/STATE.md` — Phase 8 完成状态、既有决策、Operator Next Steps、guardrails

### Product & design specs
- `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` §UI-05（lines 187–190）、A11（line 311） — 用户行为规范（5/+5/tail/auto-lift/index<50/内存态）
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/05-waterline-expanded.md` — 旧分支水位线行为规范（基线 5、最大 50、Show N more、+5、tail show-all、无 Show less、折叠重置）
- `.planning/INGEST-CONFLICTS.md` — CR-02 边界冲突记录（`index <= 50` 旧分支偏差 vs `index < 50` 规格）
- `docs/designs/workspace-registry-v2-staged-implementation.md` — D4 原延期条款（v1.0 已延期、v1.1 已恢复；scope/non-goals 参考）

### Research, decisions & pitfalls
- `.planning/research/SUMMARY.md` — (c) UI-05 公式与存储位置、DC-03/DC-13/DC-18/DC-19、内存生命周期选择（WAT-11 覆盖旧 ARCHITECTURE 保留说法）、Story seed stamp 陷阱、Phase 9 详细 Delivers/Avoids 清单
- `.planning/research/ARCHITECTURE.md` — §1A UI-05 Waterline（常量/公式/结构草案/边缘 helper/Show more 行/焦点）与 §5B；注意其中“跨 mode/scope 保留”的旧内存生命周期说法已被 WAT-11 + SUMMARY + D-04 覆盖
- `.planning/research/PITFALLS.md` — P-01（`<=50` 边界/状态值/selected 排除）、P-02（点击基准/按钮显隐/fold 抖动/leak/PartialEq）、P-03（focus/nav/reveal/slice 漂移/`registry-row-` key/终次点击丢焦）
- `.planning/research/FEATURES.md` / `.planning/research/constraints.md` — 如有矛盾时的需求/约束背景

### Prior phase seams & conventions
- `.planning/phases/07-scrollstate-after-stream-dialogstate-apply-change/07-CONTEXT.md` — 固定 `after_stream` 顺序（availability → flush_loads → sync_spelling → scroll::drain；Phase 9 水位槽位在 sync_spelling 后）、不短路 `|=`、wake 清理模式、改文件预算（Phase 9 约定见 lines 99–103）
- `.planning/phases/08-reg-10-row-open/08-CONTEXT.md` — `row_open`/`open_keys`/`rendered_sessions_for` 接缝、`State` helper 命名、10 消费点、Story 共享 v11.rs 预算
- `.planning/phases/08-reg-10-row-open/08-UI-SPEC.md` — §跨阶段边界（Phase 8 返回全量 sessions slice，Phase 9 只改 helper）、UI tokens/布局/focus 约定、Story variant 8 构造参考
- `.planning/phases/07-scrollstate-after-stream-dialogstate-apply-change/07-UI-SPEC.md` — 相关 UI/focus/token 约定
- `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-UAT.md` line 102 — Rune 逻辑 inset `.pl(30.0)` 在 Arabic RTL 实机翻转已证
- `packages/desktop/AGENTS.md` — no tests、guardrails、StateSlots、explicit state machines、no `.cursor` 无授权、行预算规则
- `packages/desktop/ARCHITECTURE.md` — 文件归属、wiring、`StateSlots`/slot 约定

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `packages/desktop/features/workspace-registry/src/state.rs:432` — `pub(crate) fn rendered_sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]>` 当前 `if row_open { sessions_for } else { empty }`；Phase 9 唯一替换点。
- `state.rs:367` `row_open`、`:372` `open_keys`、`:423` `sessions_for`、`:44-68` `ScopeState` 结构/单构造器 `ScopeState::new`（已有 `scroll`/`sessions`/`availability` 的 `RefCell` 先例）。
- `view.rs:117-140` `if open` 主体渲染分支（`rendered_sessions_for` → `row_view::session_rows`）；`view.rs:481` `focus_order`；`view.rs:504` `on_row_key`（Up/Down/Home/End）；`row_view.rs:21` `session_rows` 及 `:17` `SESSION_ROW_H=28.0`/`:18` `SESSION_ROW_GAP=3.0`；`row_view.rs:57-59` 选中谓词（提取共享 `is_session_selected` 的来源）。
- `lib.rs:336-359` `after_stream`（当前顺序 availability::poll → flush_loads → sync_spelling → scroll::drain；非短路 `|=`）——waterline lift 槽位在 `sync_spelling` 后、`scroll::drain` 前（或按 planner 在 `flush_loads` 后同帧计算，保持固定顺序记录在 plan）；`lib.rs:467/492/523` `nav_order`/`unread_uids`/`reveal_uid` 均已走 `rendered_sessions_for`。
- `lib.rs` `poll_host_steps`（约 :393-445）scope 切换清理；`clear_disabled_state` 约 :270-312 mode-off 清理；`sessions.rs` `session_reconnected` 既有 `registry_mut` 清理块；`actions.rs` `set_expanded_in`（约 :164-175）折叠写入口 —— 放置水位 lifecycle/fold reset 接线的现有位置。
- `view.rs` `workspace_row` header key `format!("workspace:{key}")` 与 `row_elem_key` (`format!("registry-row-{row_key}")`/`session_elem_key` 前缀) —— Show more key 必须用独立 `registry-waterline-more:<dir_key>` 且焦点目标 header key 取 `workspace_header_key(dir_key)` 既有 helper（确认当前函数名）；`focus.rs` `rendered_session_owner` 使用 `rendered_sessions_for` 且保持精确 `session_elem_key == elem_key`。
- `state.rs:220` 附近 `passive_position` 按 `registry-row-` 前缀当可覆盖 passive 位次 —— Show more key 不带该前缀即可避免抢焦。
- i18n：`packages/desktop/crates/opencode-i18n/src/lib.rs` `plural!`/`plural_key!`/`t!`（不自动加 `rune.` 前缀）；`locales/rune/en.json` + `zh.json` 键位约 en:895–921 / zh:620–646；现有复数样例 `rune.sections.closeAll.one/.other`；`plural!` 传 base key，由构建/表检查校验 `.one`/`.other` 覆盖。
- Story：`packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`（当前 ~696 行）注册唯一 `"Workspaces/Registry"` 路径、`VARIANTS` 0..8；`stories/shell/workspace_registry/v11.rs`（当前 ~421 行，Phase 8 后已压至 <=430 左右）含 variant 7/8 helper、`thread_local!`、`fixture_value`/`panel`/`reset` 分派；variant 9 追加后须 <=520，所有新 helper 放此处，`reset` 清理新 statics。
- `packages/desktop/features/workspace-registry/src/availability.rs` — Phase 8 纯状态机/Story 导出类型/seed helper 模式（`seed_availability_for_fixture`）；可参照其 `AvailabilityState`/`availability_step` 的纯函数边界与 `pub` 导出方式。

### Established Patterns
- 纯状态机模块模式：feature 单单词模块（`waterline.rs`），纯函数 `step`/计算，无 I/O、无 `Tx`/host/clock 读取；Story 可直接 `pub` 类型/函数构造确定性 trace。
- `ScopeState` 内非像素状态用 `RefCell`/普通字段，绝不进入 `WorkspaceRegistry` doc / `PartialEq`；只有可见值变化才 `registry_mut()` 单次提交（Phase 6/7/8 反复验证的 WR-04/DBT-05 纪律）。
- `after_stream` 每帧一次；evaluate all stages 用非短路 `|=` 或局部变量；`prepare` 在 `Tx::default()` 上不丢 wake；mode-off/scope-switch 清理在真实 tx 与现有清理路径完成。
- Story variant append-only：`fixture_value`/`panel` 首行按 `*s.fixture_run.variant == 9` 守卫；新 trigger 字符必须未占用并在 body 首行做 variant 守卫；`reset(s)` 清理全部新 `thread_local!`；无断言宏/无 panic/unwrap/expect；readouts 用 `.wrap().w_full()`、仅 `p.text`/`p.muted`/`p.faint`，显式 `persists()==false`/model-only/no-network 提示。
- 验证/证据纪律：无 `#[test]`/`#[cfg(test)]`/测试文件/`cargo test`；用 `cargo build -p opencode-desktop`、feature clippy `-D warnings`、`pwsh scripts/web.ps1 -Check`、`pwsh scripts/guardrails.ps1` 14/14、手动只读 untracked `.rs` 检查、Story 观测与（若执行到真机阶段）隔离 `RUNE_DIRS_ROOT`/scratch DB 合成观测；零 git staging/commit。

### Integration Points
- `state.rs:44-68`：`ScopeState` 加 `waterlines` 字段并在 `ScopeState::new` 初始化；实现 `waterline_for`/effective/required 读取 helper（`pub(crate)` 或 `pub` 供 Story）。
- `state.rs:432`：替换 `rendered_sessions_for` body 为水位切片（`row_open` 时按 `effective` 截取 `sessions_for` 的 `Rc<[RegistrySession]>`，注意借用与 per-frame 分配最小化）。
- `view.rs`：`sidebar` `if open` 处用 `rendered_sessions_for`（已是）并 append Show more 行；`focus_order` append Show more key；`workspace_row`/`workspace_header_key` 目标复用；`on_row_key` 保持精确 key 映射。
- `lib.rs:336-359` `after_stream`：插入 waterline lift 扫描/批量提交（读 `host.registry()` 先算 pending lifts，仅当集合非空且某行 `required > max(stored, auto_high)` 时一次 `registry_mut()` 应用；不要每帧 `registry_mut()`）；`poll_host_steps`/`clear_disabled_state`/scope 离开处清理 `waterlines`；`sessions.rs::session_reconnected` 在既有 `registry_mut` 内清 `waterlines`；`actions.rs::set_expanded_in` 真折叠时按 D-02 更新 `stored`/清 `auto_high`（或抽小 helper 避免 `actions.rs` 行预算超限，当前 actions.rs 约 697 行 <=760）。
- `row_view.rs`：提取 `pub(crate) fn is_session_selected(...)` 并替换行高亮内联表达式；`waterline::required_row` 使用同一 helper。
- `en.json`/`zh.json`：新增 `rune.registry.showMore` plural 键组（en `.one`/`.other`，zh `.other`；`plural!("rune.registry.showMore", remaining)`），不修改其他 locale（回退 en）。
- `stories/shell/workspace_registry/v11.rs` + 主 Story：variant 9 helper/trigger/fixture；共享行预算严格控制。

</code_context>

<specifics>
## Specific Ideas

- 用户本次只选择讨论“自动抬升单调性”一个灰区，并明确拍板：独立单调高水位 `auto_high` + 折叠时“并入基线 max”（D-01/D-02）。必须把这两条视为锁定决策，不按 SUMMARY 默认的只读派生或纯 WAT-10 字面折叠重置实现。
- `DC-03` 统一不变量：`effective = min(total, max(5, stored, auto_high, required))`；按钮 iff `open && effective < total`；点击 base 必须取 `max(stored, effective, auto_high)`；尾部 `<= 5` 一次置 `stored=total` 并隐藏按钮，防止 `total=7, shown=5, remaining=2` 按钮提前隐藏（P-02）。
- Show more 行的可访问性/布局参照：`.role("button")`、`.label(...)` 含可见文本、`.append_control_description(...)`、`.focusable(true).press_on_return().focus_inset(p)`、`.shrink_by(0.0)`、逻辑 inset `.pl(30.0).pr(8.0)`（RTL 已验证镜像）、`.dir(rune::Direction::Auto)`、`p.muted`/`p.text`、无 `.cursor`/动画；最终次点击 `tx.focus(workspace_header_key(dir_key), tx.focus_visible())`。
- Story variant 9 必须含 `>=51` 合成 slice 的纯 trace（精确覆盖 `index 49 → 50`、`index 50` 不抬升、selected `idle`/`failed` vs 非选中 `unread`/`failed`/`idle`、fold baseline 并入 auto_high、稳态无突变、JSON 无 `waterline`/`watermark`/`revealed` key）以及不离开 Story 的真实 view 预览；fixture seed 用当前 `host.session_stamp`。
- 研究明确提醒避免的坑：P-01 `<=50` off-by-one / 仅 `working` flag / selected 漏 `idle`；P-02 raw `stored` 点击基/`remaining > 5` 藏按钮/fold 抖动/水位入模型；P-03 focus/nav/reveal 切片漂移 / `registry-row-` key 抢焦 / 终次点击丢焦；M-02 view 少 clone 重算 key；M-05 Show more 放 header 内或吞非方向键；m-2 lifted 行重写 markup；m-4 把 now 写 tracked state 每帧 bump。
- 验证/提交纪律遵循项目既有做法：虽 discuss workflow 的 git_commit 步骤在通用模板中提及 commit，但根 `AGENTS.md` 与 v1.1 全局 guardrail 禁止 `git add`/`git commit`；本次记录 `commits: 0`，所有产物留工作树，后续 phase 同样零提交。

</specifics>

<deferred>
## Deferred Ideas

- UI-06 添加后自动打开显式状态机与边缘 driver → Phase 10。
- 独立孤立 `expanded` 维护 API 与 UI 入口（`maintenance.rs`/`MaintainExpanded`）→ Phase 11。
- 有界评估（`BootedDirty`/Web Phase 4/`HostPlatform`）、三类/多标签分层验收与单 owner 簿记对账 → Phase 12。
- 无新增延期项（讨论未产生越界需求）。

</deferred>

---

*Phase: 9-UI-05 会话水位线与 Show more*
*Context gathered: 2027-01-01*
