# Phase 9 — UI Review

**Audited:** 2027-01-01（RE-AUDIT）
**Baseline:** abstract 6-pillar standards（Phase 9 无 `UI-SPEC.md`，按抽象 6-pillar 标准审计）
**Screenshots:** not captured（no dev server：`localhost:3000` / `5173` / `8080` 均返回 `000`；`packages/desktop` 为原生 Rune 桌面应用，本次为 code-only 静态审计）
**Interaction captures:** off（`interaction_capture: false`；全部交互结论由代码推导）

> 本次为 **RE-AUDIT**。上一版 `09-UI-REVIEW.md` 审计的是修复前的工作树（10 个未提交文件）。当前工作树状态：实现已在提交 `bf02ded25c feat(desktop): implement session waterline and Show more` 落地（HEAD `2b6f736c`），当前唯一 tracked 修改是未提交的 `packages/desktop/features/workspace-registry/src/waterline.rs`（`git diff` 显示 3 处修复）。已核对当前工作树内容，而非上一版报告。
>
> 修复确认（`git diff -- packages/desktop/features/workspace-registry/src/waterline.rs`）：
> 1. **已修复** — 删除 `show_more_row` 中重复的 `.append_control_description(label.clone())`（现 `waterline.rs:326-328` 仅 `.role("button")` + `.label(label.clone())`）。
> 2. **已修复** — 新增 `.hover_group_focus()`（`waterline.rs:339`，位于 `.focus_inset(p)` 之后，与 session 行 `row_view.rs:98-99`、header `view.rs:340-341` 对齐）。
> 3. **部分修复** — 非终次点击新增 `tx.scroll_into_view_in(crate::view::scroll_key(&press_scope), crate::view::more_elem_key(&handoff_key))`（`waterline.rs:354-359`）；但 **自动抬升导致按钮卸载时的焦点交接仍未实现**（见 Pillar 6 / Top Fix #1）。
>
> Evidence boundary：本次审计基于当前 working tree 的静态代码。`cargo check -p opencode-feature-workspace-registry --offline` 在本审计环境无法执行（pinned `rune` git 依赖未在本地缓存，`--offline` 拉取失败，非代码缺陷）；3 处未提交修复经代码核对仅使用既有公开 helper（`view::scroll_key` 为 `pub fn`，`view::more_elem_key` 为 `pub(crate)`），未引入新 API。`.planning/ui-reviews/.gitignore` 已含全部 8 个必需模式（`*.png` `*.webp` `*.jpg` `*.jpeg` `*.gif` `*.bmp` `*.tiff` `interaction/`），无截图产生。`components.json` 不存在（shadcn 未初始化，Registry Safety 审计不适用，不设该节）。无像素/主题/RTL/UIA/真实键盘观测；human visual/keyboard/screen-reader 行保持 `pending (manual/human-attended)`。

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 4/4 | 复数文案与 en/zh 键精确锁定并全部走 `plural!`；上一版的重复 accessible description 已移除，名称与可见文本一致，无重复播报。 |
| 2. Visuals | 4/4 | 结构/层级/键位隔离正确；上一版缺失的 `.hover_group_focus()` 已补齐，键盘聚焦态文字变亮与相邻 session/header 行一致。 |
| 3. Color | 4/4 | 仅用 `Pal` 语义 token（`p.hover`/`p.pressed`/`p.muted`/`p.text`），零硬编码颜色、零 accent 新增/滥用。 |
| 4. Typography | 4/4 | Show more 复用 `opencode_ui::style::UI`（13/440），无新增字号/字重；全特性 2 字号 2 字重。 |
| 5. Spacing | 4/4 | Show more 行沿用既有行度量（h 28 / pl 30 / pr 8 / radius 6），父容器 `ROW_GAP=3.0` 一致；零 arbitrary 值。 |
| 6. Experience Design | 3/4 | 非终次点击现已滚动保持聚焦按钮（已修复）；但自动抬升（`waterline::lift`）卸载当前聚焦的 Show more 按钮时仍无焦点交接（代码推导，未运行观测）。 |

**Overall: 23/24**

---

## Top 3 Priority Fixes

1. **自动抬升卸载聚焦的 Show more 按钮时无焦点交接（WARNING，仍未修复）** — 当 `waterline::lift`（`waterline.rs:228-287`）把 `auto_high`/`required` 抬到 `total` 时，`shown < total` 变假，`view.rs:153` 停止渲染按钮；若此时按钮持有键盘焦点，只有“终次点击”路径（`waterline.rs:352-353`）会显式 `tx.focus(workspace_header_key(...), tx.focus_visible())`。现有恢复逻辑 `focus.rs:347` 只跟踪 `registry-row-session:` 前缀，`focus.rs:88-95` `passive_position` 只认 `registry-row-`/`registry-add-folder-row`，因此焦点可能落到未定义处 — 修复：在 `waterline::show_more_row` 行上增加 `on_focus_change`（类似 `row_view.rs:112-116` 的 `row_focus_lost`），或在 `waterline::lift` 检测到“当前聚焦的是 `registry-waterline-more:<key>` 且该行抬升后 `remaining == 0`”时 `tx`/焦点恢复路径把焦点交给 `workspace_header_key(dir_key)`；并加人工键盘验证行。
2. **Show more 缺少补充上下文描述（INFO，可选增强）** — 修复#1 为消除重复播报直接删除了 `.append_control_description(...)`，可访问名称现为 “Show N more”；D-06 文案契约原列 `append_control_description` 作为上下文描述 — 影响：按钮本身自解释且与 `add_folder_row`（label-only）一致，非缺陷；如需更佳读屏上下文，可加**不与名称重复**的补充描述（例如“reveals 5 at a time”）— 修复：`waterline.rs:327` 后加 `.append_control_description(...)` 唯一补充文案（或保持现状并在契约中记录该偏离）。
3. **Show more 可点击性提示偏弱（INFO，设计决策 D-06 已锁定）** — 纯 muted 文本行，无图标/尾部 chevron/计数徽标，也无 `fill` 状态（与 `add_folder_row` `view.rs:231-265` 相同）；在会话行与下一 header 之间可能被误读为普通文本 — 影响：可发现性一般 — 修复（可选）：加尾部 chevron 或 `p.faint` 的计数短语，但需同步更新 D-06 契约；当前不构成缺陷。

> 说明：上一版 Top 3 中的 #1（重复 description）与 #3（缺 `hover_group_focus`）已完全修复；#2 的前半（非终次滚动）已修复，仅后半（自动抬升卸载焦点交接）仍开放，故本版 Top 3 仅保留 1 个 WARNING + 2 个 INFO 可选增强。

---

## Detailed Findings

### Pillar 1: Copywriting (4/4)

正向证据（当前工作树）：
- 复数键精确落地且仅改两个 locale（commit diff stat：`en.json` +2、`zh.json` +1）：
  - `en.json:906` `"rune.registry.showMore.one": "Show 1 more"`
  - `en.json:907` `"rune.registry.showMore.other": "Show {{count}} more"`
  - `zh.json:631` `"rune.registry.showMore.other": "显示更多 {{count}} 条"`（zh 无 `.one`，符合 CLDR other；UTF-8 读取正常）
  - 两文件 UTF-8 无 BOM。
- 唯一渲染入口 `waterline.rs:318` `opencode_i18n::plural!("rune.registry.showMore", remaining)`；`remaining` 来自精确整数 `total - shown`（`view.rs:130-131,153-154`），`.one` 仅在剩余 1 时使用；无硬编码产品文案。
- 上一版缺陷已修复：`waterline.rs:327` 仅 `.label(label.clone())`，已删除重复的 `.append_control_description(label.clone())`；可见文本 `text(label)` 与 accessible name 一致（label-in-name），读屏不再重复播报计数。
- `Show less` / `showLess` 在 `view.rs`、`waterline.rs`、Story 文件中 grep 为空；generic label（`Submit`/`Click Here`/`Show less`/`went wrong`/`error occurred`）扫描为 0 命中。
- Story variant-9 固定字符串（`v11.rs:493-503`）为诊断英文并标注 `persists() == false` / `model-only`，非产品文案。

INFO（不影响评分）：
- D-06 文案契约原列 `.append_control_description(...)` 上下文描述；本修复选择“删除”而非“换成非重复补充文案”。按钮名 “Show N more” 自解释且与既有 `add_folder_row`（`.label_static(...)` + 可见文本同串，`view.rs:236,254`）一致，故不算缺陷；如要更佳读屏上下文见 Top Fix #2。

### Pillar 2: Visuals (4/4)

正向证据：
- 结构：`view.rs:128-156` 在 `if open` 分支用 `rendered_sessions_for` 切片走既有 `row_view::session_rows` 标记，并在其后、同一 workspace 块内、下一个 header 之前追加 Show more（`shown < total` 才渲染，`view.rs:153-155`）；既有 empty-state / add-folder / header / drag 标记未改动。
- 行结构：`waterline.rs:324-374` 单个 `row()` + 单个 `text(label)` 子元素，`.role("button")`、`.label`、`.focusable(true)`、`.press_on_return()`、`.focus_inset(p)`、`.hover(p.hover)`、`.press(p.pressed)`、`h(28.0)`、`radius(6.0)`，语义 token；无 `.cursor`、无自定义动画、无 `.disabled`。
- 上一版缺陷已修复：`waterline.rs:339` 现含 `.hover_group_focus()`（紧跟 `.focus_inset(p)`），与子文本 `.group_color(p.text)`（`:368`）配合后键盘聚焦会点亮文字，行为对齐 session 行（`row_view.rs:98-99`）与 workspace header（`view.rs:340-341`）。
- 焦点键位隔离：元素 key 前缀 `registry-waterline-more:`（`view.rs:51`），不满足 `registry-row-` 前缀，因此不被 `focus.rs:92` `passive_position` 当作可覆盖位次，也不被 `focus.rs:277` `rendered_session_owner`（仅 `registry-row-session:` 前缀）误认；`focus_elem_key`（`view.rs:55-60`）仅把 `waterline:` 逻辑键映射到 Show more。
- 层级：Show more 作为次级动作使用 `p.muted` 文本（与 session 标题/加文件夹行一致），没有用 accent 抢焦。

INFO（不影响评分）：
- 可点击性提示偏弱（无图标/chevron/fill），与 `add_folder_row` 既有风格一致，D-06 已锁定该形态（见 Top Fix #3）。
- Show more 文本左缘在 30pt（session 状态标记列 / “No sessions yet” 文本列），而非 session 标题列 52pt（`row_view.rs:92-95` 的 30 + 16 + 6）；与空态行一致，属设计选择。

### Pillar 3: Color (4/4)

- Show more 行仅使用语义 token：`p.hover`（`waterline.rs:340`）、`p.pressed`（`:341`）、`p.muted`（`:367`）、`p.text`（`:368`），焦点环由 `focus_inset(p)` 提供；无 `p.accent`/`bg_accent`/`p.danger`。
- 硬编码颜色扫描（`#[0-9a-fA-F]{3,8}`、`rgb()`/`rgba()`/`hsl()`）对 7 个受影响 feature 源文件为 0 命中。
- `p.warning` 仅出现在既有的不可用头部（`view.rs:405,412`，Phase 8 遗留，未改动）；accent 使用计数未增加；60/30/10 分布保持不变。
- Story panel9 仅用 `p.text`/`p.muted`/`p.faint`（`v11.rs:493-503`），无 warning/danger/accent。

未发现颜色缺陷（分数由以上 token 扫描与分布核验支撑）。

### Pillar 4: Typography (4/4)

- Show more 标签字体 `opencode_ui::style::UI`（`waterline.rs:366`，13/440），与 session 标题（`row_view.rs:127`）、加文件夹标签（`view.rs:255`）、header 标题（`view.rs:390`）一致；未新增 `TextStyle`。
- 受影响特性的字号/字重分布：`UI` 13/440、`UI_MED` 13/530（仅既有空态标题 `view.rs:219`）、`UI_SMALL` 11/440/lh16（`view.rs:26`，含 `"tnum"` 变体用于时间 `row_view.rs:139`）；共 2 字号 / 2 字重，在抽象阈值（≤4 字号、≤2 字重）内，且 Phase 9 未增加新值。
- Show more 文本具备 `.grow(1.0).shrink().min_w(0.0).dir(rune::Direction::Auto).truncate_fade()`（`waterline.rs:369-373`），长本地化文案（如 zh）会截断而非撑破；无 `.mono()`/`.single_line()`。
- Story panel9 读出文本使用默认 `text` + `.wrap().w_full()`，无 `.font()`/`.mono()`/`.truncate_fade()`（`v11.rs:493-503`）。

未发现排印缺陷（分数由以上分布核验支撑）。

### Pillar 5: Spacing (4/4)

- Show more 行度量：`.h(28.0)`（`waterline.rs:331`）、`.pl(30.0)`（`:333`）、`.pr(8.0)`（`:334`）、`.radius(6.0)`（`:337`），与 session 行度量（`row_view.rs:17,92-97`：`SESSION_ROW_H=28.0`、`pl 30`、`pr 8`、`gap 6`、`radius 6`）及空态行缩进（`row_view.rs:45-47` `h(24.0) pl(30.0) pr(8.0)`）一致。
- 与上方 `registry-sessions-<key>` 列的间距：外层 `registry-list-content` 使用 `ROW_GAP = 3.0`（`view.rs:24,81`），与 session 行间 `SESSION_ROW_GAP = 3.0`（`row_view.rs:18`）一致，无额外大间距/贴边。
- 受影响 feature 文件中无非尺度 arbitrary 间距值（仅既有 dialog/button 度量）；Story panel9 仅 `gap(8.0)` 与 `.h(430.0)`（`v11.rs:502`），沿用 variant-7/8 面板 `h(240.0)` 的既有约定。
- INFO：`waterline.rs:335` `.gap(6.0)` 对单子元素行无效（照搬 session 行属性的无害残留），不影响视觉；可选的清理项。

### Pillar 6: Experience Design (3/4)

已覆盖的状态与交互（正向，均代码核对）：
- 空态/边界：可见列表为空保留 `registry-empty`；open 且 0 会话渲染 “No sessions yet” 行且无按钮（`row_view.rs:41-54`、`view.rs:153` `shown < total` 为假）；`total <= 5` 时 `effective` 下限 5 导致 `shown == total` 无按钮；尾部 `<= 5` 一次揭示全部后按钮卸载（`waterline.rs:59-61,69-78,110-118`）。
- 点击语义：`activate_show_more` 先校验 `is_current` + `row_open`（`waterline.rs:297`），stale/collapsed 返回 `None` 且无 `tx`（`:346-350`）；`take_drag_press` 在首位（`:343`）；仅 `show_more` 真正改变 `stored` 才一次 `registry_mut` 写内存（`:303-305`），零 storage/`set_expanded`/`scroll_into_view`；非终次保持焦点并 `tx.instant()`（`:351`）；终次移焦到 `workspace_header_key(dir_key)`（`:352-353`）。
- **上一版缺陷已部分修复**：非终次点击后按钮下移时，现于 `waterline.rs:354-359` 发 `tx.scroll_into_view_in(scroll_key(&press_scope), more_elem_key(&handoff_key))`，与 `on_row_key`（`view.rs:543`）使用同一 scroller key（`view.rs:28-33,184`）与按钮 key，保持聚焦按钮在视口内。
- 键盘：`focus_order` 仅当 `sessions.len() < sessions_for(...).len()` 追加 `waterline:<key>`（`view.rs:516-518`），顺序在该行可见 session 之后、下一 header 之前；`on_row_key` 经 `focus_elem_key`（`view.rs:55-60`）映射并可到 Show more（`view.rs:542-544`）；Up/Down/Home/End 逻辑未改。
- 生命周期与折叠：折叠时 `waterline::fold` 按 D-02 并入基线（`waterline.rs:197-223`、`actions.rs:170-172`）；hydrate/clear_disabled/切 scope/reconnect 清空 `waterlines`（`lib.rs:149,308-310,416`、`sessions.rs:269`）；增量事件不清空；不产生持久化写。
- 非视觉交互证据（引用既往 SUMMARY，不跨级升级）：Story variant 9 在 1280×2400 高舞台校验过盒内/舞台内包含关系后执行 5→10→12 行点击与终次焦点交接（`09-03-SUMMARY.md`）；隔离 real-host 合成观测 15 项布尔为真，`lift_real_host_not_observed` 如实记录（`09-04-SUMMARY.md`）。

缺陷（code-derived）：
- **WARNING — 自动抬升卸载聚焦的 Show more 按钮时无焦点交接**（`waterline.rs:228-287`、`view.rs:153`、`focus.rs:88-95,347`）：当 `waterline::lift` 把 `auto_high`/`required` 抬到 `total`，`remaining` 归零后按钮不再渲染；若按钮当前持有键盘焦点，唯一显式交接只在“终次点击”路径（`waterline.rs:352-353`）。既有 `poll_focus_restore`（`focus.rs:347`）只跟踪 `registry-row-session:` 前缀，Show more key `registry-waterline-more:` 不在其中；`passive_position`（`focus.rs:88-95`）也只覆盖 `registry-row-`/`registry-add-folder-row`。可能出现焦点落到未定义处。未在运行中观测，需人工键盘验证。见 Top Fix #1。
- **INFO — 证据边界**：无截图/无 UI-SPEC；人类视觉/键盘/屏幕阅读器/RTL/主题行仍为 `pending (manual/human-attended)`；真实主机 auto-lift 零写入记录留给 Phase 12 `ACC-05`；`index=50` 仅 Model/Story 证明，不宣称 live。

---

## Files Audited

- `packages/desktop/features/workspace-registry/src/waterline.rs`（当前 375 行，未提交修复所在；重点 `show_more_row` 311-375、`activate_show_more` 291-308、`lift` 228-287、`fold` 197-223、`seed_sessions_for_fixture` 124-169；`git diff` 确认 3 处修复：删除重复 description、加 `hover_group_focus`、加非终次 `scroll_into_view_in`）
- `packages/desktop/features/workspace-registry/src/view.rs`（624 行；键 helper 51-60、`scroll_key` 28-33、open 分支 128-156、`focus_order` 497-521、`on_row_key` 523-546）
- `packages/desktop/features/workspace-registry/src/row_view.rs`（147 行；共享选择谓词 21-29、会话行标记 84-143、`hover_group_focus` 99、`on_focus_change` 112-116）
- `packages/desktop/features/workspace-registry/src/state.rs`（524 行；`ScopeState.waterlines` 51/66、`waterline_for`/`rendered_sessions_for` 426-456）
- `packages/desktop/features/workspace-registry/src/lib.rs`（559 行；模块/导出 35、生命周期清空 149/308-310/416、`after_stream` 344-372）
- `packages/desktop/features/workspace-registry/src/actions.rs`（737 行；`set_expanded_in` 160-175）
- `packages/desktop/features/workspace-registry/src/sessions.rs`（492 行；`session_reconnected` 269）
- `packages/desktop/features/workspace-registry/src/focus.rs`（仅核对未改动：`passive_position` 88-95、`rendered_session_owner` 251-277、`poll_focus_restore` 332-352/347）
- `packages/desktop/crates/opencode-i18n/locales/rune/en.json`（906-907 行）
- `packages/desktop/crates/opencode-i18n/locales/rune/zh.json`（631 行）
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`（variant 9 接线）
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs`（panel9 493-503）
- `.planning/phases/09-ui-05-show-more/09-CONTEXT.md`、`09-01..09-04-PLAN.md`、`09-01..09-04-SUMMARY.md`、上一版 `09-UI-REVIEW.md`
- `AGENTS.md`、`packages/desktop/AGENTS.md`
- `.planning/ui-reviews/.gitignore`（gate 检查：8 个模式齐全）
- 命令证据：`git status`/`git diff`（仅 `waterline.rs` 为 tracked 修改，HEAD `2b6f736c`）、`git diff --stat 0b1597ca..HEAD`、端口探测（3000/5173/8080 → 000）、`components.json`（不存在）、`cargo check -p opencode-feature-workspace-registry --offline`（禁联网环境无法拉取 pinned `rune` git 依赖，exit 101，非代码缺陷）
