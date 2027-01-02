---
phase: 09-ui-05-show-more
verified: 2027-01-01T22:59:36Z
status: passed
score: 13/17 must-haves verified
covered_files: [".planning/phases/09-ui-05-show-more/09-01-PLAN.md", ".planning/phases/09-ui-05-show-more/09-01-SUMMARY.md", ".planning/phases/09-ui-05-show-more/09-02-PLAN.md", ".planning/phases/09-ui-05-show-more/09-02-SUMMARY.md", ".planning/phases/09-ui-05-show-more/09-03-PLAN.md", ".planning/phases/09-ui-05-show-more/09-03-SUMMARY.md", ".planning/phases/09-ui-05-show-more/09-04-PLAN.md", ".planning/phases/09-ui-05-show-more/09-04-SUMMARY.md", "packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs", "packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs", "packages/desktop/crates/opencode-i18n/locales/rune/en.json", "packages/desktop/crates/opencode-i18n/locales/rune/zh.json", "packages/desktop/features/workspace-registry/src/actions.rs", "packages/desktop/features/workspace-registry/src/lib.rs", "packages/desktop/features/workspace-registry/src/row_view.rs", "packages/desktop/features/workspace-registry/src/sessions.rs", "packages/desktop/features/workspace-registry/src/state.rs", "packages/desktop/features/workspace-registry/src/view.rs", "packages/desktop/features/workspace-registry/src/waterline.rs"]
covered_digest: "v5:sha256:7494a801c1e07ee9ec26011fb406f38181cb289d431c1c2ebead729bc52ef64a"
behavior_unverified: 4
overrides_applied: 0
re_verification:
  previous_status: human_needed
  previous_score: 13/17 must-haves verified
  gaps_closed: []
  gaps_remaining: []
  regressions: []
behavior_unverified_items:
  - truth: "WAT-06/WAT-07/WAT-08: 主机感知 lift 通道（after_stream -> waterline::lift）对打开可见行的完整已加载切片按 attention/selection 条件在 index < 50 内抬升 auto_high/required（不点击、不滚动、不触碰 stored），每次真实抬升只做一次批量 registry_mut，稳定帧零水位突变"
    test: "打开一个 >5 条会话的可用行；把水位下方的会话置为 working/approval/input 或在 index < 50（含 49）选中它；再驱动无新 attention/selection 的稳定帧并清除选中"
    expected: "水位抬升到 index+1（index 49 -> 50，index 50 永不抬升）；非选中 unread/failed/idle 不抬升；stored 不变；稳定帧不写 waterlines、不 bump registry slot；视口不滚动"
    why_human: "lift() 仍在 lib.rs:447 接入（sync_spelling 之后、scroll::drain 之前）并保持只读候选/单次 registry_mut 实现，但没有任何 Story 或 real-host 运行触发它；09-04 记录 lift_real_host_not_observed，Phase 12 ACC-05 也记录 Waterline auto-lift not_observed；Story wl1/wl2/wl5 只覆盖纯 required_row/required_waterline/apply_lift helper"
  - truth: "WAT-09: 行保持打开期间，attention/selection 清除或会话刷新时水位不会自动下降；required <= current 的稳定帧执行零水位状态突变"
    test: "通过 click/lift 抬升某行水位后，清除全部 attention 状态/选中并刷新会话；观察渲染切片与 Registry slot 跨稳定帧的变化"
    expected: "effective 永不自动降到 stored/auto_high 下限以下，稳定帧零水位突变/零 slot bump"
    why_human: "代码审计显示 lift() 在 pending 为空时先于 registry_mut 返回 false，且除 fold_reset/生命周期清空外无其他降低 auto_high 的路径；但无运行时观测测量稳定帧内存突变（real-host 仅观测到零存储写入，lift 未被观测）"
  - truth: "WAT-10: 折叠已展开行时内存 stored 水位重置为 max(5, required_at_fold) 并并入 auto_high，重开后从该基线加当前 required 渲染，不出现裸 5 反弹"
    test: "展开 >5 会话的行，抬升其水位，折叠该行（header 切换），再重新展开；检查 persisted expanded 与渲染切片"
    expected: "stored 基线并入 auto_high/required_at_fold（auto_high/required 清零）；重开从基线渲染、无裸 5 反弹、零持久化写入"
    why_human: "actions.rs fold hook 与纯 fold_reset 已代码审计且 Story wl3 证明 fold_reset 数学；但没有 Story/real-host 交互实际折叠再重开一个已抬升水位的打开行（09-UAT 测试 3 为 skipped 并延期至 Phase 12 ACC-03/ACC-05）"
  - truth: "WAT-12: Show more 可通过键盘聚焦/激活并显示可见焦点环，渲染时参与 focus_order，非终次点击保持焦点，终次点击把焦点移到所属可见 workspace header"
    test: "仅用键盘（Up/Down/Home/End、Enter/Space）遍历进入 Show more，非终次与终次各激活一次，观察焦点环、可访问名称/描述以及隐藏会话排除"
    expected: "焦点环可见；只有渲染时可在遍历中到达 Show more；非终次激活焦点保持在按钮且按钮滚入视口；终次激活聚焦 registry-row-workspace:<dir_key>；隐藏会话不在 traversal/reveal 中"
    why_human: "当前工作树 Story 运行已观测到指针点击的非终次焦点保持（focused=true）与终次 header 焦点交接，但键盘遍历/可见焦点环视觉/可访问描述与人工验收未观测；09-UAT 测试 1 为 skipped 且 Phase 12 ACC-03/ACC-04 人工行仍 pending (manual/human-attended)"
human_verification:
  - test: "人工视觉/键盘 Show more 验收（09-UI-REVIEW re-audit；09-UAT #1 skipped；Phase 12 ACC-03-WATERLINE / ACC-04-FOCUS / ACC-04-TRAVERSAL / ACC-04-UIA pending）：焦点环、按 DC-19 的键盘遍历、可访问名称/描述、hover/键盘聚焦文本状态、主题/RTL/reduced-motion，以及非终次激活后的 scroll-into-view"
    expected: "Show more 可见焦点环；仅在渲染时被 Up/Down/Home/End 到达；终次点击聚焦所属 header；可访问名称与可见文本一致且不重复播报；非终次激活保持聚焦按钮在视口内；键盘聚焦时文本点亮（hover_group_focus）"
    why_human: "无截图/UI-SPEC 或人工键盘会话；09-UI-REVIEW 为 code-only re-audit；09-UAT 测试 1 已记录 skipped，Phase 12 人工清单 ACC-03/ACC-04 仍为 pending (manual/human-attended)。当前工作树已应用 UI 修复（移除重复 append_control_description、补 hover_group_focus、非终次补 scroll_into_view_in），但仍需人工观测"
  - test: "Real-host 自动抬升零写入观测：在展开行中驱动水位下方的 working/approval/input 或选中会话，验证 index+1 揭示且客户端 workspace-registry.v1 value/updated_at 不变"
    expected: "不点击即揭示 index+1 行；settle 后客户端存储零写入；视口不自动滚动"
    why_human: "09-04-SUMMARY 记录 lift_real_host_not_observed；Phase 12 ACC-05 记录 Waterline auto-lift not_observed（无 live attention/selection 状态）；09-UAT 测试 2 为 skipped"
  - test: "折叠/重开水位重置：折叠一个展开的 wl-many 类行再重开；验证 stored 基线 max(5, required_at_fold) 且无裸 5 反弹或持久化写入"
    expected: "重开切片从合并基线开始；persisted expanded 正常切换且存储中无水位键"
    why_human: "没有 Story 交互或 real-host harness 对已抬升水位的打开行做折叠/重开；仅有纯 fold_reset 数学（wl3）与代码接线；09-UAT 测试 3 为 skipped，Phase 12 ACC-03-WATERLINE 为 pending"
  - test: "非点击卸载 Show more 的焦点恢复（09-REVIEW WR-02 / 09-UI-REVIEW Top Fix #1）与 remove/re-add 水位重置（09-REVIEW WR-01）"
    expected: "若后台刷新/availability/lift 移除当前聚焦的 Show more 按钮，键盘焦点落到所属可见 header；移除后重新添加同一目录从基线水位（5/required）开始而非继承旧 stored/auto_high"
    why_human: "开放 review 警告与未演练交互路径；Story/real-host harness 均未覆盖，不能仅靠代码审计认证；09-UAT 测试 4 为 skipped，Phase 12 ACC-04-FOCUS / ACC-05-INBOX 为 pending (manual/human-attended)"
---

# Phase 9: UI-05 会话水位线与 Show more 验证报告

**Phase Goal:** UI-05 session waterline is implemented with CR-02's `index < 50` attention/selection lift, the `Show more` +5/tail-show-all contract, memory-only per-scope state, and consistent slice/focus/navigation consumers, observable through Story variant 9 and real-host no-write checks.
**Verified:** 2027-01-01T22:59:36Z
**Status:** human_needed
**Re-verification:** 是 — 过期报告重生成（非 gap-closure）：后续 Phase 10–12 与 B1 scroll 修复修改了共享文件与 Story 容器文件，导致上一版指纹失效；本次按当前工作树（含未提交改动）重新核查并重算指纹。上一版文件 frontmatter 写成 `status: passed` 而正文/UAT/决策树均为 `human_needed`，本次修正为 `human_needed`。

## 当前工作树上下文（本次重新审计基线）

- 当前 HEAD 为 `1d67a967cb51bc663fc967067221d5e117628f5b`（`docs(planning): finalize Phase 09 records and plan Phase 10`）。Phase 9 实现提交为 `bf02ded25c feat(desktop): implement session waterline and Show more`（11 个文件）与后续 UI 修复提交 `f24b30a02d fix(desktop): refine Show more focus and scroll behavior`（仅 `waterline.rs` +6/-1）。当前 `waterline.rs` 与 `row_view.rs` 均自 `f24b30a02d` 起未再改动（`git log f24b30a02d..HEAD -- waterline.rs row_view.rs` 为空，`git status` 干净）。
- 当前工作树另有未提交的 Phase 10–12 与 B1 scroll 修复改动（`packages/desktop` 下共享文件 `view.rs`/`state.rs`/`lib.rs`/`sessions.rs`/`actions.rs`/`model.rs`/`host.rs`/`scroll.rs`/`session_cache.rs`/`availability.rs`/`dialog.rs`/`project.rs`、locale 文件、Story `workspace_registry.rs`/`v11.rs`，以及 `workspace/registry.rs`/`probe.rs`），并新增未跟踪源文件 `add_open.rs`、`maintenance.rs`。这些属于后续阶段，不视为 Phase 9 失败；本次逐项复核 Phase 9 接缝在当前文件中仍然存在且顺序/语义正确。
- 工作树现有已构建二进制 `packages/desktop/target/debug/opencode-desktop`（SHA-256 `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab`，mtime 2027-01-02 06:56:30，晚于所有相关源文件 mtime）。本次在 macOS 上对该二进制实际运行 Story variant 9（只读、临时输出已清理）：默认 5 行 + `Show 7 more`；单次 tap 后 10 行 + `Show 2 more` 且按钮保持焦点、仍位于视口内；二次 tap 后 12 行、按钮移除、焦点转到 `registry-row-workspace:/work/wl-many`；六条 trace 摘要精确匹配 `09-03-SUMMARY` 记录（平台路径为 POSIX `/work/wl-many`）。
- `09-UAT.md`：`status: complete`，4 项人工/后续跟进用例均为 `skipped` 并延期（测试 1 人工视觉/键盘、测试 2 real-host 自动抬升、测试 3 折叠/重开、测试 4 非点击卸载焦点恢复/remove-re-add）；`12-HUMAN-ATTENDED-CHECKLIST.md` 相关 ACC 行仍全部 `pending (manual/human-attended)`；`12-REAL-HOST-ACCEPTANCE.md` 额外记录 real-host Show more 点击（5→7 行、value/updated_at 不变）但 `Waterline auto-lift` 为 `not_observed`。`09-SECURITY.md`：`status: verified`、`threats_open: 0`。
- 与计划字面契约的已接受修正（沿袭）：D-06 原列 `.append_control_description(label.clone())` 已被移除、Show more 非终次点击增加显示层 `scroll_into_view_in`，均为 `09-UI-REVIEW` / `09-UAT` 记录的有意修复（消除重复读屏播报、保持聚焦按钮可见），不改变 WAT-01..12 行为；自动抬升 `lift` 仍零 `scroll`/零 `tx`。

## Goal Achievement

### Observable Truths

| #   | Truth   | Status     | Evidence       |
| --- | ------- | ---------- | -------------- |
| 1 | WAT-01：展开的可用行装载 >5 条根会话时仅渲染前 5 条，并在底部显示本地化 `Show more` 按钮给出 `N = total - effective`（en/zh 复数安全键），位置 5 之后不渲染 | ✓ VERIFIED | `state.rs:471-485` 按 `effective` 返回前 N；`view.rs:129-155` 将切片交给 `row_view::session_rows` 并仅在 `shown < total` 时追加 `show_more_row`；`waterline.rs:318` 使用 `plural!("rune.registry.showMore", remaining)`；`en.json:906-907` = `Show 1 more` / `Show {{count}} more`，`zh.json:631` = `显示更多 {{count}} 条`；当前树 Story 运行观测到默认 5 行 `ses_p9_wl_00..04` + 可访问名 `Show 7 more`、无 `ses_p9_wl_05..11` 元素；`09-04` real-host 记录 `initial_five_session_rows`/`initial_show_more_label_show_7_more` 为 true；`.label(label)` 提供本地化可访问名（重复 description 已移除） |
| 2 | WAT-02：激活 `Show more` 立即揭示后续 5 条、更新剩余计数、不折叠已可见行、零 Registry 存储写入 | ✓ VERIFIED | `waterline.rs:69-78` `next_waterline`、`:110-118` `show_more` 只升 `stored`；`:291-308` `activate_show_more` 校验 `is_current` + `row_open`，仅变化时一次 `registry_mut` 写 `waterlines`，无 storage/`set_expanded`；`:342-363` 点击路径先 `take_drag_press`、`Some` 调 `tx.instant()`（非终次另发显示层 `scroll_into_view_in`），无持久化效果；当前树 Story 单次 tap 观测到 `stored=10 shown=10 remaining=2`、10 行 `00..09`、`Show 2 more` 且按钮 `focused=true`；`09-04` real-host tap1 为 true 且离线客户端 value hex/`updated_at` 在 2100 ms settle 后不变；`12-REAL-HOST-ACCEPTANCE` 另记录 Show more 点击 5→7 行且 value/updated_at 不变 |
| 3 | WAT-03：当隐藏 <=5 条时一次激活揭示全部并完全移除 `Show more`，无残留隐藏行 | ✓ VERIFIED | `waterline.rs:73-74` tail 分支 `total - base <= MORE_STEP -> total`；`:307` 返回 `Some(effective < total)` 为 false；`view.rs:153-155` 在 `shown == total` 时不再渲染；当前树 Story 二次 tap 观测到 `stored=12 shown=12 remaining=0`、零 `registry-waterline-more:` 元素、12 行 `ses_p9_wl_00..11`；`09-04` real-host `after_tap2_twelve_rows`/`after_tap2_button_removed` 为 true |
| 4 | WAT-04：总计 <=5 条会话的展开可用行全部渲染（0 条为既有无交互空态），永不显示 `Show more` | ✓ VERIFIED | `waterline.rs:59-61` `effective` 对 `total <= 5` 返回 `total`；`view.rs:153` 门禁 `shown < total` 为假；0 条仍走 `row_view.rs` 空态行且 `shown=0`；Story wl4 `total5_e=5 r=0 button=false`、`total6_e=5` 边界（当前树 trace 精确） |
| 5 | WAT-05：工作区行不存在任何 `Show less` 控件；折叠已揭示会话行只能通过折叠 workspace 行 | ✓ VERIFIED | 对 feature src / Story 文件 grep `Show less`/`showLess` = 0；折叠路径仍为 `actions.rs:160-175` `set_expanded_in`；未新增折叠/隐藏控件 |
| 6 | WAT-06/07/08 抬升谓词与边界：完整已加载切片（`take(50)`、`Working`/`Approval`/`Input` 或共享选中谓词）在 `index < 50` 时贡献 `index + 1`；`index 49 -> 50`、`index 50` 永不抬升（即使选中）；非选中 `Unread`/`Failed`/`Idle` 不贡献；lift 不滚动/不聚焦/不改 `expanded` | ✓ VERIFIED | `project.rs` `SESSION_LIMIT = 50` 与 `waterline.rs:25` `LIFT_LIMIT`；`:38-45` `required_row` 同时满足 `index < LIFT_LIMIT` 与 `selected || Working\|Approval\|Input`；`:173-192` `required_for_sessions` 扫描完整切片并调用 `status.resolve()` 与共享 `is_session_selected`；`:228-287` `lift` 无 `scroll_into_view`/`tx`/`set_expanded`；当前树 Story trace 精确输出 `index49_required=50 index49_lifts=true index50_required=0 index50_lifts=false selected49_lifts=true selected50_lifts=false` 与 wl2 状态/选中矩阵 |
| 7 | WAT-06/07/08 运行时：`after_stream` 中的主机感知 `waterline::lift` 实际对打开可见行按 attention/selection 抬升 `auto_high`/`required`，一次批量 `registry_mut`，不触碰 `stored`；稳定帧执行零水位状态突变 | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `lib.rs:446-449` 顺序 `sync_spelling` 446 → `waterline::lift` 447 → `add_open::poll` 448 → `scroll::drain` 449；`waterline.rs:228-287` 只读候选（`row_open` + `sessions.len() > BASE_ROWS`）、一次 tabs 快照/active id、pending 为空先返回 false，唯一 `registry_mut` 在 `:276` 仅写 `auto_high`/`required`（`stored` 未写，计数=1），无 `tx`/scroll/storage；但无任何 Story/real-host 运行端到端触发 `lift`，`09-04` 记录 `lift_real_host_not_observed`，Phase 12 ACC-05 也记录 `not_observed` — 见 `behavior_unverified_items` |
| 8 | WAT-09 公式/持久化：`effective = min(total, max(5, stored, required))`；`stored` 只在 click/fold/lifecycle 重置时变化；lift 不写 `stored`；零 Registry 存储写入 | ✓ VERIFIED | `waterline.rs:59-61` 公式精确；`stored` 仅写入 `:116`（`show_more`）与 `:88`（`fold_reset`）及清空/默认；`:283-284` lift 只写 `auto_high`/`required`；`state.rs:478` 使用 `effective`；Story wl4/wl5 序列精确；`09-04` real-host 客户端 value/`updated_at` 在点击后字节一致；`model.rs:203-210` `to_json` 无水位键且 `model.rs` 无 `waterline`/`watermark`/`revealed` |
| 9 | WAT-09 稳定态不变量：行保持打开期间水位在 attention/selection 清除或会话刷新时不自动下降；`required <= current` 稳定帧为零水位状态突变 | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | 代码审计：`waterline.rs:273-275` pending 为空在 `registry_mut` 前返回 false；`needs_lift`（`:95-97`）只升不降；`apply_lift`（`:100-107`）不降；除 `fold_reset`/生命周期 clear 外无降低 `auto_high` 的路径；但无可测运行观测稳定帧内存突变/slot bump — 见 `behavior_unverified_items` |
| 10 | WAT-10 折叠重置：折叠把内存 `stored` 重置为 `max(5, required_at_fold)`（并入 `auto_high`）、清零 `auto_high`/`required`；重开从该基线加当前 required 渲染、无裸 5 反弹；零持久化写入 | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `waterline.rs:81-92` `fold_baseline`/`fold_reset` 精确；`:197-223` `fold` 从完整 `sessions_for` 切片 + tabs/active 计算 `required_at_fold`，仅在 `next != current` 时一次 `registry_mut` 内存插入；`actions.rs:166` 不可用守卫仍在首位，`:168-173` 仅在 `changed && !expanded`、`expanded_changed` 之后调用 `fold`；Story wl3 `fold_merged=12 auto_cleared=true reopen_effective=12 relift_below_baseline=false relift_above=true e_after_above=13 low_baseline=7`；运行时折叠/重开交互未观测（UAT 测试 3 skipped）— 见 `behavior_unverified_items` |
| 11 | WAT-11 内存专用按 scope 状态：永不序列化到 `workspace-registry.v1`（无 `waterline`/`watermark`/`revealed` 键）；hydrate/mode-off/切 scope/reconnect 重置；增量会话事件不重置；重启重置水位但 `expanded` 保留 | ✓ VERIFIED | `state.rs:54,76` `ScopeState.waterlines: RefCell<BTreeMap<String, WaterlineState>>` 初始化空；`:455-460` `waterline_for`；`model.rs:203-210` `to_json` 只有 entries/scrollTop/expanded/version，grep `waterline\|watermark\|revealed` 零命中；当前树 Story wl6 trace `keys=entries,expanded,scrollTop,version waterline_keys=false text_has_waterline=false`；清空在 `lib.rs:198`（hydrate ready）、`:376-379`（`clear_disabled_state` 空检查并置 `changed`）、`:495`（scope 切换前一个 scope）、`sessions.rs:355`（reconnect）；`session_event`/`expanded_changed` 无 `waterline`；`09-04` real-host `relaunch_five_rows_again`/`relaunch_expanded_persisted` 为 true |
| 12 | 共享选择谓词：唯一 `row_view::is_session_selected` 同时供 session 行高亮与 `required_for_sessions` 使用，无重复表达式；`focus.rs` 未改动 | ✓ VERIFIED | `row_view.rs:21-29` 唯一定义；原始表达式 `tab.active && tab.kind == OpenTabKind::Session` 全 feature src 计数=1（`row_view.rs:27`）；调用方 `row_view.rs:67` 与 `waterline.rs:186`；`focus.rs` `passive_position`（`:88`）不含 Show more 前缀，`rendered_session_owner`（`:260`）使用 `rendered_sessions_for` |
| 13 | WAT-12 Show more 契约/接线：元素 key `registry-waterline-more:<dir_key>`（无 `registry-row-` 前缀）、本地化可访问名称、仅在渲染时进入 `focus_order`、终次点击聚焦所属可见 header、非终次保持焦点、可键盘聚焦并带焦点环 | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `view.rs:51-60` `more_elem_key`/`more_logical_key`/`focus_elem_key`；`:512-518` `focus_order` 仅当 `sessions.len() < sessions_for.len()` 追加逻辑键；`:542` `on_row_key` 使用 `focus_elem_key`；`waterline.rs:311-375` `.role("button")`、`.label(label)`、`.focusable(true)`、`.press_on_return()`、`.focus_inset(p)`、`.hover_group_focus()`、`take_drag_press` 首位、`activate_show_more` `None` 不产生 tx、`Some` 调 `tx.instant()`、终次 `tx.focus(workspace_header_key(...), focus_visible())`、非终次 `scroll_into_view_in` 保持聚焦按钮可见、`on_key` 走 `on_row_key`；当前树 Story 运行观测到非终次点击后按钮 `focused=true` 且 rect 仍在 2400 高视口内、终次点击后焦点为 `registry-row-workspace:/work/wl-many`；键盘遍历/焦点环视觉/可访问描述无运行时观测 — 见 `behavior_unverified_items` |
| 14 | 内存专用/scope 禁止项：水位/lift/fold/activate_show_more 路径零 storage 写入/零持久化写入；`set_expanded` 仅存在于 fixture seed 辅助；无 `Show less`；`focus.rs`/`model.rs`/`host.rs`/`session_cache.rs` 等禁止面不变；零测试/债务标记/时钟 token | ✓ VERIFIED | `waterline.rs` `storage_write_json`/`storage_read_json`/`to_json(`/`set_scroll_top` 计数均为 0；`set_expanded` 计数=1 且在 `seed_sessions_for_fixture`（`:144`）；`show_more_row` 仅非终次点击显示层 `scroll_into_view_in`（`:355`，非持久化、非自动 lift 路径），`lift` 无 scroll/tx；`activate_show_more`/`fold` 无 storage/`set_expanded`/scroll；实现提交 diff（`bf02ded25c` 11 文件 + `f24b30a02d` 仅 `waterline.rs`）未触碰禁止面；当前 9 个相位源文件无 `#[test]`/`cfg(test)`/`use crate::*`/`std::time::Instant`/`SystemTime`/`allow(dead_code)`/`TBD`/`FIXME`/`XXX`；无 `Show less`/`showLess`；后续阶段对禁止面的有意改动不计入 Phase 9 偏差 |
| 15 | Story variant 9：追加式 `("Waterline", 9)`、`'w'` 触发、通过 `seed_sessions_for_fixture`（当前 stamp、`persists() == false`）播种 12 条会话、六条确定性纯 trace（index 49→50 / 50 不抬升、状态矩阵、fold 基线、Show more +5/tail/边界、单调/稳定、JSON 无水位键）、真实视图预览；variants 0..8 保持未变 | ✓ VERIFIED | `workspace_registry.rs:28` 变体、`:187` `'w'` trigger、`:346` dispatch `7 \| 8 \| 9 \| 10 \| 11`、`:352` `if variant == 9 { seed_fixture9 }`、`:553` 面板门禁含 9；`v11.rs:15,158,160-214` `WL_DEMO_STEP`/`reset9`/`terminals`/`wl1..wl6`/`panel9`（`registry-waterline-v11`/`-trace`/`-live-preview`/`-preview-box` h430）；当前树真实 Story 运行观测到六条 trace 摘要精确、默认 5 行 + `Show 7 more`、预览外框/按钮 key 与 role/focusable/height=28、`persists() == false` 证据行；variants 0..8 当前仅保留追加式 10/11 扩展，09-03 记录 non-side 9/9 匹配 |
| 16 | 构建/静态门禁与仓库卫生：feature check/clippy `-D warnings`、desktop check/build、guardrails 14/14、web 时钟检查、人工 untracked `.rs` 检查、行预算、未提交/暂存状态、临时目录清理 | ✓ VERIFIED | 当前工作树静态审计通过：行数 `waterline=375, view=707, actions=742, state=552, lib=662, row_view=147, sessions=581, main Story=705, v11=472` 均在目标/硬上限内（其中 shared 文件因 Phase 10–12 增长但 <=760 target、main Story <=720、v11 <=520、全部 <=800 hard）；`lib.rs:8` `#![forbid(unsafe_code)]`；无 `waterline_*.rs` 兄弟文件；当前 `git diff --cached --name-only` 为空；`waterline.rs`/`row_view.rs` 无未提交改动；实现提交 `bf02ded25c` + `f24b30a02d` 上 09-04 与上一版验证记录 cargo check/clippy/desktop build/guardrails 14/14/web clock 全部通过；当前树已有最新构建二进制且成功运行 Story variant 9；本次未重跑 cargo/guardrails（仅静态审计 + Story 运行），临时输出目录已清理 |
| 17 | Real-host 合成观测证据与诚实边界：Show more 5→10→12 行/标签且 settle 后客户端 `workspace-registry.v1` value/`updated_at` 不变，重启重置水位而 `expanded` 保留；`index=50` 仅由 Model/Story 证明；人工行 pending | ✓ VERIFIED | 记录证据（`09-04-SUMMARY` `[Real-host — synthetic-attendance]`）：schema `p9-waterline-real-host-v1`、`observed_checks_pass: true`、15 项观测布尔全 true（初始 5 行、`Show 7 more`、tap1 10 行/`Show 2 more`、tap2 12 行/按钮移除、离线客户端 value hex/`updated_at` 2100 ms settle 后不变、重启 5 行 + `Show 7 more` + 客户端 `expanded` 保留），`not_observed: [lift_real_host_not_observed]`，`quit_exit_codes [0,0,0]`，沙箱删除、隐私校验通过；`12-REAL-HOST-ACCEPTANCE` 另记录 real-host Show more 点击 5→7 行且 value/`updated_at` 不变、Waterline auto-lift `not_observed`；`index=50` 仅 Story wl1 证明；人工行 `pending (manual/human-attended)`；`09-UAT` 4 项 skipped；`09-SECURITY` `threats_open: 0` |

**Score:** 13/17 truths verified (4 present, behavior-unverified)

### Deferred Items

无失败项归属后续里程碑阶段（无 `gaps`）。四项 `PRESENT_BEHAVIOR_UNVERIFIED` 的运行时/人工观测在 `09-UAT.md` 记录为 skipped/deferred follow-ups，由 Phase 12 `ACC-03`/`ACC-04`/`ACC-05` 承接（`12-HUMAN-ATTENDED-CHECKLIST.md` 仍全部 `pending (manual/human-attended)`；`12-REAL-HOST-ACCEPTANCE` 记录 Waterline auto-lift `not_observed`）；水位行为本身已在本阶段实现。

### Advisory (New Scope, Unevidenced)

不适用 — 本次为过期验证报告重生成，无 Step 7 新范围阻塞项被降级。

### Required Artifacts

| Artifact | Expected    | Status | Details |
| -------- | ----------- | ------ | ------- |
| `packages/desktop/features/workspace-registry/src/waterline.rs` | 纯数学/状态 + 主机感知 `lift`/`fold`/`activate_show_more`/`show_more_row`/`seed_sessions_for_fixture` | ✓ VERIFIED | 375 原始行（<=560 target / <=760 hard）；`BASE_ROWS=5`、`MORE_STEP=5`、`LIFT_LIMIT=SESSION_LIMIT`(=50)；锁定公式精确；`required_for_sessions` 扫描完整 `take(50)` 切片；`lift` 单次 `registry_mut`、不写 `stored`；`seed_sessions_for_fixture` 使用当前 `session_stamp`/`ensure_server`/`index_session`/内存 `set_expanded`；零 storage/`to_json`/测试/债务 token；UI 修复（移除重复 description、加 `hover_group_focus`、非终次加 `scroll_into_view_in`）已包含 |
| `packages/desktop/features/workspace-registry/src/row_view.rs` | 共享 `is_session_selected`；`session_rows` 使用它 | ✓ VERIFIED | 147 原始行（<=180）；谓词唯一定义于 21-29；内联表达式已替换；行标记/token 未变 |
| `packages/desktop/features/workspace-registry/src/state.rs` | `ScopeState.waterlines`、`State::waterline_for`、水位切片 `rendered_sessions_for` | ✓ VERIFIED | 552 原始行（<=600；后续阶段增长）；`waterlines: RefCell<BTreeMap<String, WaterlineState>>` 在 54 初始化于 76；`waterline_for` 455-460；`rendered_sessions_for` 471-485 关闭返回空/按 `effective` 切片/`shown >= total` 复用完整 `Rc` |
| `packages/desktop/features/workspace-registry/src/lib.rs` | `mod waterline`、重导出、`after_stream` lift 阶段、生命周期清空 | ✓ VERIFIED | 662 原始行（<=760；后续阶段增长）；`mod waterline;` 27；重导出 41-43（不导出 `lift`）；`after_stream` 顺序 `sync_spelling` 446 → `waterline::lift` 447 → `add_open::poll` 448 → `scroll::drain` 449；清空 198/376-379/495；`#![forbid(unsafe_code)]` 保持 |
| `packages/desktop/features/workspace-registry/src/sessions.rs` | `session_reconnected` 水位清空 | ✓ VERIFIED | 581 原始行（<=760；后续阶段增长）；清空在 355，同一 `registry_mut` 块中 store 清空前；`session_event` 未改且无 waterline |
| `packages/desktop/features/workspace-registry/src/actions.rs` | `set_expanded_in` fold hook | ✓ VERIFIED | 742 原始行（<=760）；不可用守卫首位（166）；`changed` → `expanded_changed` → `if !expanded { fold }` 168-173；`remove_in`（134-137）仍不清 waterline（Phase 10 `add_open.rs:279` 已在 Restored 添加路径清除，部分缓解 WR-01） |
| `packages/desktop/features/workspace-registry/src/view.rs` | key helper、sidebar 切片 + Show more 行、`focus_order`、`on_row_key` | ✓ VERIFIED | 707 原始行（<=760；后续阶段增长）；helper 51-60；open 分支 `total`/`shown` + `show_more_row` 129-155；`focus_order` Show more 门禁 512-518；`on_row_key` `focus_elem_key` 542；无 Show less/cursor/link/selectable |
| `packages/desktop/crates/opencode-i18n/locales/rune/en.json` | `rune.registry.showMore.one`/`.other` 精确 | ✓ VERIFIED | 906-907：`Show 1 more` / `Show {{count}} more`；JSON 可解析；UTF-8 无 BOM（首字节 `7b 0a 20`） |
| `packages/desktop/crates/opencode-i18n/locales/rune/zh.json` | `rune.registry.showMore.other` 精确，无 `.one` | ✓ VERIFIED | 631：`显示更多 {{count}} 条`；无 `.one` 键（CLDR other）；JSON 可解析；UTF-8 无 BOM（首字节 `7b 0a 20`） |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | 追加式 variant 9 编辑 | ✓ VERIFIED | 705 原始行（<=720；Phase 10/11 追加 10/11）；variant 9 五处编辑仍在（28/187/346/352/553）；无新 mod/use 于 variant 9；`stories/shell/mod.rs`/`order.rs` 未改 |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` | variant 9 fixture/trace/panel helper | ✓ VERIFIED | 472 原始行（<=520）；`WL_DEMO_STEP`/`reset9`/`fixture9_value`/`seed_fixture9`/`advance_waterline`/`wl1..wl6`/`WL_LABELS`/`panel9`；variant 9 首行守卫；零禁止/断言 token；当前树 Story 运行通过 |

### Key Link Verification

| From | To  | Via | Status | Details |
| ---- | --- | --- | ------ | ------- |
| `view.rs` sidebar open 分支 | `waterline::show_more_row` → `activate_show_more` → 纯 `show_more` → 单次 `registry_mut` `waterlines` 插入 | `shown < total` 渲染切片 | ✓ WIRED | `view.rs:129-155`、`waterline.rs:291-308,311-375`；无 storage/collapse；非终次点击显示层 `scroll_into_view_in`；当前树 Story 单/双 tap 观测通过 |
| `actions.rs::set_expanded_in` | `waterline::fold` → `fold_reset` 内存插入 | `if changed` + `if !expanded` 内 `expanded_changed` 之后 | ✓ WIRED | `actions.rs:166-173`、`waterline.rs:197-223`；运行时折叠交互行为未验证 |
| `view.rs` `focus_order`/`on_row_key` | `more_logical_key`/`focus_elem_key`/`more_elem_key` 与终次 `workspace_header_key` focus | `focus_order` 仅渲染时追加 `waterline:<dir>`；`on_row_key` 经 `focus_elem_key` 映射 | ✓ WIRED | `view.rs:51-60,512-518,542`；`waterline.rs:325,342-363`；当前树 Story 观测非终次保持焦点、终次转到 workspace header；键盘遍历路径行为未验证 |
| `show_more_row` | `opencode_i18n::plural!("rune.registry.showMore", remaining)` → en/zh locale 键 | `remaining = total - shown` | ✓ WIRED | `waterline.rs:318`；`view.rs:130-131,153-154`；en/zh 键已验证 |
| `state.rs::rendered_sessions_for` | `crate::waterline::effective` + `State::waterline_for` + `State::row_open` → 7 个既有消费者 | 单一切片切换点，签名不变 | ✓ WIRED | `state.rs:471-485`；消费者 `view.rs`×2（129,513）、`state.rs::has_visible_time_rows`（535-549）、`lib.rs::nav_order`/`unread_uids`/`reveal_uid`（583-662）、`focus.rs::rendered_session_owner`（260）；`reveal_uid` 只扫描渲染切片并对隐藏/未匹配返回 false |
| `lib.rs::after_stream` | `waterline::lift` → 一次批量 `registry_mut` 写入 `ScopeState.waterlines`（仅 `auto_high`/`required`） | 位于 `sync_spelling` 后、`scroll::drain` 前（Phase 10 `add_open::poll` 插在二者之间） | ✓ WIRED | `lib.rs:446-449`；`waterline.rs:228-287`；运行时 lift 行为未验证 |
| 生命周期清空（`hydrate`/`clear_disabled_state`/scope 切换/reconnect） | `ScopeState.waterlines.clear()` | `lib.rs:198,376-379,495`；`sessions.rs:355` | ✓ WIRED | 增量 `session_event`/`expanded_changed` 从不提及 `waterline`；Phase 10 `add_open.rs:279` 在 Restored 添加时额外 `remove` 单键水位 |
| `v11.rs::seed_fixture9` | `opencode_feature_workspace_registry::seed_sessions_for_fixture`（当前 stamp、`ensure_server`、`index_session`、内存 `set_expanded`） | Story 预览 fixture | ✓ WIRED | `v11.rs:163-167`；`waterline.rs:124-169`；`persists() == false` 守卫；当前树 Story 默认/点击运行中种子 12 条存活 |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| `view.rs` sidebar 会话列表 | `sessions` | `Reg.rendered_sessions_for` 基于 `sessions_for`（`SessionStore::rows_for`）按 `effective` 切片 | Yes | ✓ FLOWING |
| `view.rs` Show more 计数 | `remaining = total - shown` | `sessions_for(...).len()` 与渲染切片长度之差，传给 `show_more_row` | Yes | ✓ FLOWING |
| `waterline.rs` `lift` | `auto_high`/`required` | `sessions_for` 完整切片 + `open_tabs_snapshot` + `active_session_id`，经共享谓词过滤 | Yes（运行时未观测） | ✓ FLOWING（运行时行为未验证） |
| `State` waterlines | 每 scope 映射 | `ScopeState.waterlines` 内存 `RefCell<BTreeMap>`（点击/fold/lift/lifecycle） | Yes | ✓ FLOWING |
| `model.rs`/`to_json()` | `workspace-registry.v1` JSON | 仅持久化文档；不含水位字段 | Yes（水位被排除） | ✓ VERIFIED |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| 当前工作树静态审计（formula/条件/键/谓词/清空/禁止 token/JSON/BOM/行数/禁止面/Show less） | 只读 shell grep/sed/node JSON 解析/git diff/status | 全部通过：formula 与锁定契约一致；9 文件无禁止 token；en/zh 精确且无 BOM；`is_session_selected` 单定义；`rendered_sessions_for` 7 调用点；`model.rs` 无水位键；`waterline.rs`/`row_view.rs` 无未提交改动；无 Show less；无 waterline_* 兄弟文件；无 staged 改动 | ✓ PASS |
| Story variant 9 默认视图（当前树二进制，macOS） | `target/debug/opencode-desktop --playground "Workspaces/Registry" --variant "Waterline" --size 1280x2400 --settle --at 1.0 --tree <tmp>` | exit 0；viewport `[1280,2400]`；readout `wl-many(expanded=true total=12 shown=5 remaining=7 stored=0 auto_high=0 required=0 json_waterline=false)`；5 个 `registry-row-session:/work/wl-many:ses_p9_wl_00..04`；`registry-waterline-more:/work/wl-many` role button/focusable=true/height 28、可访问名 `Show 7 more`；六条 trace 摘要精确匹配；`registry-waterline-v11` 元素存在 | ✓ PASS |
| Story variant 9 单次 tap（WAT-02 非终次焦点保持） | 同上 `--script` tap `(608,1733)` at t=0.6 `--at 1.0` | exit 0；readout `stored=10 shown=10 remaining=2`；10 行 `ses_p9_wl_00..09`；`Show 2 more`；Show more 按钮 `focused=true` 且 rect `[248,1873.5,712,28]` 在 2400 高视口内 | ✓ PASS |
| Story variant 9 二次 tap（WAT-03 终次焦点交接） | 同上 `--script` tap `(608,1733)` t=0.6 + tap `(604,1888)` t=1.4 `--at 2.0` | exit 0；readout `stored=12 shown=12 remaining=0`；12 行 `ses_p9_wl_00..11`；零 `registry-waterline-more:` 元素；`focused=registry-row-workspace:/work/wl-many`；仍在 `registry-waterline-v11` | ✓ PASS |
| Feature crate / desktop 编译与 clippy / guardrails / web clock | 本次未重跑（仅使用已构建二进制 SHA-256 `c945785b...` 运行 Story） | 未在当前会话重跑构建门禁；记录证据在实现提交 `bf02ded25c` + `f24b30a02d` 上通过（09-04 + 上一版验证） | ? SKIP（未重跑；已构建二进制晚于源文件并可运行） |
| Real-host 合成观测（记录证据，沙箱/临时目录已在原阶段清理） | `09-04-SUMMARY` / `12-REAL-HOST-ACCEPTANCE.md` 记录；`T/p9-*` 不存在 | `p9-real-host: OK`，`observed_checks_pass: true`，`lift_real_host_not_observed`；12-REAL-HOST 记录 Show more 5→7 行零写入、auto-lift `not_observed`；`index=50` 仅 Model/Story | ✓ PASS（记录证据，未重跑） |

### Probe Execution

无 — 本阶段没有 `scripts/*/tests/probe-*.sh` 或 PLAN 声明的 probe，未执行 probe。

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ---------- | ----------- | ------ | -------- |
| WAT-01 | 09-01, 09-02, 09-03, 09-04 | 前 5 条渲染 + 本地化复数 `Show more`，`N = total - effective`；超过 5 条不渲染 | ✓ SATISFIED | Truth 1、15、17；`state.rs:471-485`、`view.rs:129-155`、`waterline.rs:318`、en/zh 键；当前树 Story + real-host 记录 |
| WAT-02 | 09-01, 09-02, 09-03, 09-04 | +5 揭示、计数更新、不折叠、零存储写入 | ✓ SATISFIED | Truth 2；`waterline.rs:69-78,110-118,291-308`；当前树 Story single tap + 09-04/12 real-host 零写入 |
| WAT-03 | 09-01, 09-02, 09-03, 09-04 | tail <=5 揭示全部并移除按钮、无残留 | ✓ SATISFIED | Truth 3；`waterline.rs:73-74,307`；当前树 Story double tap + real-host tap2 |
| WAT-04 | 09-01, 09-02, 09-03, 09-04 | 总计 <=5 全部渲染（0 条空态），无按钮 | ✓ SATISFIED | Truth 4；`effective`；Story wl4 边界（当前树 trace 精确） |
| WAT-05 | 09-01, 09-02, 09-03, 09-04 | 无 `Show less`；只有折叠可收起 | ✓ SATISFIED | Truth 5；grep 零命中；仅 fold 路径 |
| WAT-06 | 09-01, 09-03, 09-04 | 完整切片 attention 抬升（working/approval/input）且 index <50，49→50，50 不抬升，不自动滚动视口 | ? NEEDS HUMAN | Truth 6 纯谓词/边界已验证；Truth 7 lift 运行时 + `lift_real_host_not_observed`（Phase 12 亦 not_observed）待人工/后续 |
| WAT-07 | 09-01, 09-03, 09-04 | 选中/打开会话 index <50 即使 idle/unread/failed 也抬升，共享谓词 | ? NEEDS HUMAN | Truth 6 共享谓词 + Story trace 已验证；Truth 7 运行时 lift 未观测 |
| WAT-08 | 09-01, 09-03, 09-04 | 非选中 unread/failed/idle 永不抬升 | ? NEEDS HUMAN | Truth 6 纯谓词/矩阵已验证（当前树 wl2 精确）；Truth 7 运行时 lift 未观测 |
| WAT-09 | 09-01, 09-02, 09-03, 09-04 | 公式、stored 仅点击/fold/lifecycle 变、永不自动下降、稳定帧零突变 & 零存储写 | ? NEEDS HUMAN | Truth 8 公式/存储已验证 + real-host 零写；Truth 9 稳定帧运行时不变量未观测 |
| WAT-10 | 09-02, 09-03, 09-04 | 折叠重置 stored 为 `max(5, required_at_fold)`；无裸 5 反弹；零持久化写 | ? NEEDS HUMAN | Truth 10 数学 + hook 已验证；运行时折叠/重开交互未观测（UAT #3 skipped，ACC-03-WATERLINE pending） |
| WAT-11 | 09-01, 09-02, 09-03, 09-04 | 内存专用按 scope，永不序列化，生命周期重置，增量事件不重置 | ✓ SATISFIED | Truth 11；`state.rs` 内存 map；model/to_json 干净；清空点；当前树 Story wl6 + real-host 重启重置 + expanded 保留 |
| WAT-12 | 09-01, 09-02, 09-03, 09-04 | 隐藏会话不在 focus/nav/unread/reveal；Show more 可聚焦/带 key/有序/焦点交接；无 `registry-row-` 前缀 | ? NEEDS HUMAN | Truth 12 nav/reveal/keys + Truth 13 当前树 Story 非终次焦点保持/终次 header 焦点已观测；键盘遍历/焦点环视觉/可访问描述人工待定（UAT #1 skipped，ACC-03/ACC-04 pending） |

**孤儿需求检查：** `REQUIREMENTS.md` 追溯表恰好把 WAT-01..WAT-12 映射到 Phase 9；12 个 ID 全部出现在 PLAN frontmatter `requirements` 中（09-01 覆盖全 12；09-02 覆盖 WAT-01..05/10/12；09-03/09-04 覆盖全 12）。无孤儿需求 ID。

### Decision Coverage

`09-CONTEXT.md` 的 D-01..D-09 / DC-13 / DC-18 / DC-19 决策在当前实现中均有对应代码（`waterline.rs` 单调 `auto_high`、fold 基线合并、共享谓词、生命周期清空、Show more 渲染/激活/焦点、locale 复数键、Story variant 9 与 fixture stamp）；D-06 的 `.append_control_description` 与 Show more 路径 `scroll_into_view` 项已按后续 UI 评审/UAT 有意修正（见当前工作树上下文与反模式表）。

### Anti-Patterns Found

无阻塞反模式。零 `TBD`/`FIXME`/`XXX` 债务标记，零测试（`#[test]`/`cfg(test)`），水位路径无 stub 实现，切片/Show more 流程无空返回/硬编码占位，无 `#[allow(dead_code)]`，无通配符导入，无 `std::time::Instant`/`SystemTime`。

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| `packages/desktop/features/workspace-registry/src/actions.rs` | 134-137 | `remove_in` 不清空 `ScopeState.waterlines`（09-REVIEW WR-01；Phase 10 `add_open.rs:279` 已对 Restored 添加路径单键清除，部分缓解） | ⚠️ Warning | 通过其他 register/remove 路径重新添加同一目录仍可能继承旧 `stored`/`auto_high`；不是 WAT-11 列举的 hydrate/mode/scope/reconnect 重置项，`09-REVIEW-DISPOSITION` 中为 open，已纳入人工验证项 4 |
| `packages/desktop/features/workspace-registry/src/waterline.rs` | 342-363 | Show more 非点击卸载（刷新/availability/lift）时的焦点恢复未纳入 ownership（09-REVIEW WR-02 / 09-UI-REVIEW Top Fix #1 仍开放） | ⚠️ Warning | 后台刷新/自动抬升使按钮消失时键盘焦点可能悬空；非终次点击的 `scroll_into_view_in`、`hover_group_focus` 与重复 description 已修复并在当前树 Story 观测到焦点保持，此卸载路径仍待人工验证 |
| `packages/desktop/features/workspace-registry/src/waterline.rs` | 327, 339, 354-359 | 相对 09-02 D-06 字面契约：移除 `.append_control_description(label.clone())`、新增 `.hover_group_focus()`、非终次新增显示层 `tx.scroll_into_view_in` | ℹ️ Info | 均为 `09-UI-REVIEW` / `09-UAT` 记录的有意代码修复；不影响 WAT-01..12 行为，自动 `lift` 仍零 scroll/零 tx、零持久化效果 |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` | 165-167 | `seed_fixture9` 调用 `session_menu::hydrate`/`session_viewed::poll` 稳定 stamp（09-REVIEW IN-06） | ℹ️ Info | 已记录偏差，保持 seeds 不被 `flush_loads` 覆盖；仅 Story 副作用，无生产影响 |

### Human Verification Required

1. **人工视觉/键盘 Show more 验收（09-UI-REVIEW；09-UAT #1 skipped；Phase 12 ACC-03/ACC-04 pending）**
   **Test:** 行显示 >5 条会话时，仅用键盘（Up/Down/Home/End、Tab、Enter/Space）驱动 Show more，验证焦点环、可访问名称/描述、hover/键盘文本样式、非终次焦点保持、非终次激活后滚入视口、终次焦点到所属 header、主题/RTL/reduced-motion。
   **Expected:** 可见焦点环；仅在渲染时可遍历到 Show more；隐藏会话不在 traversal/reveal 中；终次点击聚焦所属 workspace header；可访问名称与可见文本一致且不重复播报；键盘聚焦文本明显点亮（`hover_group_focus`）；非终次激活保持聚焦按钮在视口内。
   **Why human:** code-only UI 审计 + Story 指针 tap 观测（非终次/终次焦点已观测）不足以认证键盘遍历/可见焦点环/读屏描述；人工清单 ACC-03-WATERLINE / ACC-04-FOCUS / ACC-04-TRAVERSAL / ACC-04-UIA 仍 `pending (manual/human-attended)`。

2. **Real-host 自动抬升零写入观测（09-UAT #2 skipped；Phase 12 ACC-05 not_observed）**
   **Test:** 在 live 隔离行 >5 条会话中，把水位下方会话置为 working/approval/input 或在 index <50 选中；检查渲染切片与离线客户端 `workspace-registry.v1` value/`updated_at`。
   **Expected:** 不点击即揭示 `index+1` 行（49→50，50 不抬升）；settle 后客户端存储零写入；视口不自动滚动。
   **Why human:** `09-04-SUMMARY` 记录 `lift_real_host_not_observed`；Phase 12 ACC-05 也记录 Waterline auto-lift `not_observed`（无 live attention/selection 状态）。

3. **折叠/重开水位重置（09-UAT #3 skipped；Phase 12 ACC-03-WATERLINE pending）**
   **Test:** 展开 >5 条会话的行，抬升水位，折叠该行再重开；检查 stored 基线与 persisted `expanded`。
   **Expected:** stored 基线并入 `max(5, required_at_fold, auto_high)`，`auto_high`/`required` 清零；重开从基线渲染无裸 5 反弹且零持久化水位写入。
   **Why human:** 无 Story 或 real-host 交互对打开水位行做折叠再重开；仅有纯 `fold_reset` trace（wl3）与代码接线。

4. **非点击卸载焦点恢复与 remove/re-add 水位基线（09-UAT #4 skipped；Phase 12 ACC-04-FOCUS / ACC-05-INBOX pending）**
   **Test:** 当 Show more 聚焦时让后台会话刷新/availability/auto-lift 移除该按钮；以及抬升水位后移除再重新添加同一目录。
   **Expected:** 焦点移动到所属可见 header；重新添加的目录从基线水位（5/required）开始而非继承旧 `stored`/`auto_high`。
   **Why human:** 开放 review 警告（WR-01/WR-02；WR-01 仅 Restored 添加路径部分缓解）且交互路径未被 Story/real-host harness 覆盖，无法仅靠代码审计认证。

### Gaps Summary

无阻塞缺口（no blocking gaps）。11 个生产工件均存在、实质完备，并接入单一切片切换点（`rendered_sessions_for`，7 个消费者）、Show more 渲染/激活边、fold hook、`after_stream` lift 阶段（当前顺序 `sync_spelling` → `lift` → `add_open::poll` → `scroll::drain`）、生命周期清空与 Story variant 9 fixture/预览。锁定公式（`BASE_ROWS=5`、`MORE_STEP=5`、`LIFT_LIMIT=50`、`effective`、`next_waterline`、`fold_baseline`/`fold_reset`、`required_row`、`needs_lift`、`apply_lift`、`show_more`）与计划一致；locale 精确且有效；`model.rs`/`to_json` 无水印键。Phase 10–12 对共享文件的未提交改动未破坏 Phase 9 接缝，且当前树二进制成功运行 Story variant 9 默认/单 tap/双 tap 与六条 trace。

四项行为依赖真相保持 ⚠️ PRESENT_BEHAVIOR_UNVERIFIED：主机感知 `lift` 运行时、稳定帧零突变不变量、fold/reopen 运行时重置、Show more 键盘遍历/可见焦点环；原因是代码已存在并完成接线，但无 Story/real-host 观测覆盖这些路径，`09-04` 与 Phase 12 ACC-05 如实记录 `lift_real_host_not_observed` / `not_observed`，`09-UAT` 四项均 skipped 并延期，Phase 12 人工清单相关行仍 `pending (manual/human-attended)`。代码审查开放警告（WR-01、WR-02 及 UI-review 剩余 WARNING）与信息项（IN-01..IN-06）为质量/UX 跟进，不构成阶段目标阻塞。

本次为过期报告重生成：已按当前工作树（HEAD `1d67a967cb` + 未提交 Phase 10–12 / B1 scroll 修复）重新核查全部 Phase 9 源码接缝、行数、键位、locale、Story variant 9 接线与运行、禁止面与 git 状态，并用 `verification.fingerprint` 重算 `covered_files`/`covered_digest`（`v5:sha256:7494a801...`）。整体状态保持 `human_needed`（并修正上一版 frontmatter 的 `passed` 不一致）。

---

_Verified: 2027-01-01T22:59:36Z_
_Verifier: the agent (gsd-verifier)_
