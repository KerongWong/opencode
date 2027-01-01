# Phase 9 — UI Review

**Audited:** 2027-01-01
**Baseline:** abstract 6-pillar standards（Phase 9 无 `UI-SPEC.md`，按抽象 6-pillar 标准审计）
**Screenshots:** not captured（no dev server：`localhost:3000` / `5173` / `8080` 均返回 `000`；`packages/desktop` 为原生 Rune 桌面应用，本次为 code-only 静态审计）
**Interaction captures:** off（`interaction_capture: false`；全部交互结论由代码推导）

> Evidence boundary：本次审计基于当前 working tree 的静态代码（10 个已修改文件 + 未跟踪 `packages/desktop/features/workspace-registry/src/waterline.rs`）。`.planning/ui-reviews/.gitignore` 在截图探测前已存在并含全部 8 个必需模式（`*.png` `*.webp` `*.jpg` `*.jpeg` `*.gif` `*.bmp` `*.tiff` `interaction/`），且未产生任何截图文件（遵守“仅写 `09-UI-REVIEW.md`”约束）。`components.json` 不存在（shadcn 未初始化，Registry Safety 审计不适用，不设该节）。无像素/主题/RTL/UIA/真实键盘观测；human visual/keyboard/screen-reader 行保持 `pending (manual/human-attended)`。

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 3/4 | 可见文案与 en/zh 复数键精确锁定且完全走 `plural!`；但 Show more 的 accessible description 与 accessible name 完全相同，屏幕阅读器会重复播报计数。 |
| 2. Visuals | 3/4 | 结构/层级/键位隔离正确（按钮位于可见会话行之后、同块内、key 无 `registry-row-` 前缀）；但 Show more 行缺少 `.hover_group_focus()`，键盘聚焦时不像相邻 session/header 行那样点亮文字。 |
| 3. Color | 4/4 | 仅用 `Pal` 语义 token（`p.hover`/`p.pressed`/`p.muted`/`p.text`），零硬编码颜色、零 accent 新增/滥用；`p.warning` 仅保留 Phase 8 不可用头部。 |
| 4. Typography | 4/4 | Show more 复用 `opencode_ui::style::UI`（13/440），无新增字号/字重；全特性仅 2 字号 2 字重（UI 系列 + 既有 `UI_SMALL`/`UI_MED`），无 `.mono()`/`single_line()`。 |
| 5. Spacing | 4/4 | Show more 行沿用既有行度量（h 28 / pl 30 / pr 8 / radius 6），父容器 `ROW_GAP=3.0` 与行间距一致；零 arbitrary 值；仅一处惰性 `.gap(6.0)`（单子元素，无视觉影响）。 |
| 6. Experience Design | 3/4 | 空态、total≤5 隐藏、尾部移除+焦点回所属 header、stale 点击 no-op、键盘顺序与生命周期清空均已覆盖；但非终次点击后按钮下移 ~155pt 未主动滚动（聚焦按钮可移出视口），且自动抬升在按钮聚焦时卸载按钮缺少焦点交接。 |

**Overall: 21/24**

---

## Top 3 Priority Fixes

1. **Show more 的 accessible description 与名称相同导致重复播报（WARNING）** — 屏幕阅读器会读成 "Show 7 more, button, Show 7 more"，且违背既有行“description 只放补充信息”的约定（session 行放相对时间、unavailable 行放解释、disabled 按钮放原因） — 修复：删除 `packages/desktop/features/workspace-registry/src/waterline.rs:328` 的 `.append_control_description(label.clone())`，或改为真正补充上下文（例如可见/隐藏条数说明，如 "reveals 5 at a time"），不重复名称。
2. **非终次点击后聚焦按钮可移出视口，且自动抬升卸载按钮时无焦点交接（WARNING）** — 点击一次揭示 5 行（约 +155pt），焦点留在按钮上但未发 `scroll_into_view_in`（`waterline.rs:342-355`），短侧栏视口下聚焦控件会落到可见区以下；另外当 `waterline::lift`（`waterline.rs:276-286`）把 `effective` 抬到 `total` 时，`view.rs:153` 停止渲染按钮，而现有 focus-restore 只跟踪 `registry-row-session:`（`focus.rs:347`），无交接路径 — 修复：非终次激活后对 `more_elem_key(dir_key)` 发 `tx.scroll_into_view_in(scroll_key(&scope), ...)`（或在 Rune 默认行为上显式验证并记录），并在抬升使剩余归零且按钮当前聚焦时 `tx.focus(workspace_header_key(dir_key), ...)`。
3. **Show more 行缺少 `.hover_group_focus()`，键盘聚焦态文字不变亮（WARNING）** — 子文本使用 `.group_color(p.text)`（`waterline.rs:363`），但该行未调用 `.hover_group_focus()`（对比 workspace header `view.rs:341`、session 行 `row_view.rs:99`）；Rune 只在节点带 hover-group 标志时让键盘焦点点亮组样式，因此指针 hover 会变亮、键盘聚焦不会（仅剩 focus ring） — 修复：在 `waterline.rs:324-343` 的行上补 `.hover_group_focus()`（与相邻 session 行对齐），或移除 `group_color` 仅依赖 `focus_inset(p)`。

---

## Detailed Findings

### Pillar 1: Copywriting (3/4)

正向证据：
- 复数键精确落地且仅改两个 locale：`en.json:906-907` = `Show 1 more` / `Show {{count}} more`，`zh.json:631` = `显示更多 {{count}} 条`（zh 无 `.one`，符合 CLDR other）；两文件 UTF-8 无 BOM（首字节 `123 10 32`）。
- 唯一渲染入口 `waterline.rs:318` `opencode_i18n::plural!("rune.registry.showMore", remaining)`；`remaining` 来自精确整数 `total - shown`（`view.rs:130,153-154`），`.one` 仅在剩余 1 时使用；无硬编码产品文案。
- `Show less` / `showLess` 在 `view.rs`、`waterline.rs`、Story 文件中均不存在（grep 为空）。
- Story 固定字符串（`v11.rs:407-410`、`493-502`）为诊断英文并标注 `persists() == false` / `model-only`，非产品文案。

缺陷：
- **WARNING — accessible description 与 accessible name 重复**（`waterline.rs:327-328`）：`.label(label.clone())` 设置名称，`.append_control_description(label.clone())` 把同一字符串写入描述。Rune 将二者分开（`rune-el/src/el/a11y/describe.rs:9-11,27-33`，description 作为补充文本被读屏器追加播报），因此屏幕阅读器会重复计数。既有约定是 description 只放额外信息：`row_view.rs:88` 放相对时间、`view.rs:402` 放不可用解释、`view.rs:455` 放禁用原因；`D-06` 本身也要求“上下文描述”。见 Top Fix #1。

### Pillar 2: Visuals (3/4)

正向证据：
- 结构：`view.rs:128-156` 在 `if open` 分支用 `rendered_sessions_for` 的切片走既有 `row_view::session_rows` 标记，并在其后、同一 workspace 块内、下一个 header 之前追加 Show more（`shown < total` 才渲染）；既有 empty-state / add-folder / header / drag 标记未改动。
- 行结构：`waterline.rs:324-369` 单个 `row()` + 单个 `text(label)` 子元素，`.role("button")`、`.label`、`.focusable(true)`、`.press_on_return()`、`.focus_inset(p)`、`.hover(p.hover)`、`.press(p.pressed)`、`h(28.0)`、`radius(6.0)`，语义 token；无 `.cursor`、无自定义动画、无 `.disabled`。
- 焦点键位隔离：元素 key 前缀 `registry-waterline-more:`（`view.rs:51`），不满足 `registry-row-` 前缀，因此不被 `focus.rs:92` `passive_position` 当作可覆盖位次，也不被 `focus.rs:264,277` `rendered_session_owner` 误认；`focus_elem_key`（`view.rs:55-60`）仅把 `waterline:` 逻辑键映射到 Show more，其余保持 `row_elem_key`。
- 层级：Show more 作为次级动作使用 `p.muted` 文本（与 session 标题/加文件夹行一致），没有用 accent 抢焦；focal 仍是工作区/会话列表。

缺陷：
- **WARNING — 键盘聚焦视觉状态与相邻行不一致**（`waterline.rs:324-343` 缺 `.hover_group_focus()`；子文本 `.group_color(p.text)` 见 `:363`）。Rune 仅在节点带 hover-group 标志时由键盘焦点点亮组样式（`rune-runtime .../input/hover/hold.rs:602`；指针 hover 可点亮追踪 hover 绘制的节点）。结果：鼠标 hover 时文字由 `p.muted` 变 `p.text`，键盘聚焦时文字不变（仅 focus ring）。与 `view.rs:341`、`row_view.rs:99` 不一致（与既有 `add_folder_row` `view.rs:231-265` 相同的旧模式）。见 Top Fix #3。
- **INFO — 可点击性提示偏弱**：Show more 为纯 muted 文本行，无图标/尾部 chevron/计数徽标，也没有 `fill` 状态（与加文件夹行的既有风格一致）；在会话行与下一 header 之间可能被误读为普通文本。设计决策 D-06 已锁定该形态，作为可选改进记录（例如尾部 chevron 或 `p.faint` 的计数短语）。
- 说明：Show more 文本左缘在 30pt（session 状态标记列 / “No sessions yet” 文本列），而非 session 标题列 52pt（`row_view.rs:92-95` 的 30 + 16 + 6）；与空态行一致，属设计选择。

### Pillar 3: Color (4/4)

- Show more 行仅使用语义 token：`p.hover`（`waterline.rs:340`）、`p.pressed`（`:341`）、`p.muted`（`:362`）、`p.text`（`:363`），焦点环由 `focus_inset(p)` 提供；无 `p.accent`/`bg_accent`/`p.danger`。
- 硬编码颜色扫描（`#[0-9a-fA-F]{3,8}`、`rgb()/rgba()/hsl()`）对 8 个受影响源文件为 0 命中。
- `p.warning` 仅出现在既有的不可用头部（`view.rs:405,412`，Phase 8 遗留，未改动）；accent 使用计数未增加（远低于 >10 阈值）；60/30/10 分布保持不变（底色/`p.hover`/`p.pressed` + `p.muted`/`p.text` 文本）。
- Story variant-9 面板仅用 `p.text`/`p.muted`/`p.faint`（`v11.rs:493-503`），无 warning/danger/accent。

未发现颜色缺陷（分数由以上 token 扫描与分布核验支撑）。

### Pillar 4: Typography (4/4)

- Show more 标签字体 `opencode_ui::style::UI`（`waterline.rs:361`，13/440），与 session 标题（`row_view.rs:127`）、加文件夹标签（`view.rs:255`）一致；未新增 `TextStyle`。
- 受影响特性的字号/字重分布：`UI` 13/440、`UI_MED` 13/530（仅既有空态标题 `view.rs:219`）、`UI_SMALL` 11/440/lh16（`view.rs:26`，含 `"tnum"` 变体用于时间）；共 2 字号 / 2 字重，在抽象阈值（≤4 字号、≤2 字重）内，且 Phase 9 未增加新值。
- Show more 文本具备 `.grow(1.0).shrink().min_w(0.0).dir(rune::Direction::Auto).truncate_fade()`（`waterline.rs:364-368`），长本地化文案（如 zh）会截断而非撑破；无 `.mono()`/`.single_line()`。
- Story panel9 读出文本使用默认 `text` + `.wrap().w_full()`，无 `.font()`/`.mono()`/`.truncate_fade()`（`v11.rs:493-503`）。

未发现排印缺陷（分数由以上分布核验支撑）。

### Pillar 5: Spacing (4/4)

- Show more 行度量：`.h(28.0)`（`waterline.rs:332`）、`.pl(30.0)`（`:334`）、`.pr(8.0)`（`:335`）、`.radius(6.0)`（`:338`），与 session 行度量（`row_view.rs:17,92-97`：`SESSION_ROW_H=28.0`、`pl 30`、`pr 8`、`gap 6`、`radius 6`）及空态行缩进（`row_view.rs:44-47` `h(24.0) pl(30.0) pr(8.0)`）一致。
- 与上方 `registry-sessions-<key>` 列的间距：外层 `registry-list-content` 使用 `ROW_GAP = 3.0`（`view.rs:24,81`），与 session 行间 `SESSION_ROW_GAP = 3.0`（`row_view.rs:18`）一致，无额外大间距/贴边。
- 受影响文件中无 `[..px]`/`[..rem]` arbitrary 间距值；Story 面板仅 `gap(8.0)` 与 `.h(430.0)`（`v11.rs:493-502`），沿用 variant-8 面板 `h(240.0)` 的既有约定。
- INFO：`waterline.rs:336` `.gap(6.0)` 对单子元素行无效（照搬 session 行属性的无害残留），不影响视觉；可选的清理项。

### Pillar 6: Experience Design (3/4)

已覆盖的状态与交互（正向，均代码核对）：
- 空态/边界：可见列表为空保留 `registry-empty`；open 且 0 会话渲染 “No sessions yet” 行且无按钮（`row_view.rs:41-54`、`view.rs:153` `shown < total` 为假）；`total <= 5` 时 `effective` 下限 5 导致 `shown == total` 无按钮；尾部 `<= 5` 一次揭示全部后按钮卸载（`waterline.rs:69-78,110-118`）。
- 点击语义：`activate_show_more` 先校验 `is_current` + `row_open`（`waterline.rs:297-299`），stale/collapsed 返回 `None` 且无 `tx`（`:346-350`）；`take_drag_press` 在首位（`:343`）；仅 `show_more` 真正改变 `stored` 才一次 `registry_mut` 写内存（`:302-305`），零 storage/`set_expanded`/`scroll_into_view`；非终次保持焦点并 `tx.instant()`（`:351`）；终次移焦到 `workspace_header_key(dir_key)`（`:352-354`）。
- 键盘：`focus_order` 仅当 `sessions.len() < sessions_for(...).len()` 追加 `waterline:<key>`（`view.rs:512-518`），顺序在该行可见 session 之后、下一 header 之前；`on_row_key` 经 `focus_elem_key` 映射并可到 Show more（`view.rs:542-544`）；Up/Down/Home/End 逻辑未改。
- 生命周期与折叠：折叠时 `waterline::fold` 按 D-02 并入基线（`waterline.rs:197-223`、`actions.rs:166-173`）；hydrate/clear_disabled/切 scope/reconnect 清空 `waterlines`（`lib.rs:149,308-310,416`、`sessions.rs:269`）；增量事件不清空；不产生持久化写。
- 非视觉交互证据：Story variant 9 在 1280×2400 高舞台校验过盒内/舞台内包含关系后执行 5→10→12 行点击与终次焦点交接（`09-03-SUMMARY.md:126-128`）；隔离 real-host 合成观测 15 项布尔为真（5/10/12 行、`Show 7 more`/`Show 2 more`、客户端 `workspace-registry.v1` value/`updated_at` 不变、重启回到 5 行且 `expanded` 保留），`lift_real_host_not_observed` 如实记录（`09-04-SUMMARY.md:210-239`）。

缺陷（code-derived）：
- **WARNING — 非终次点击后按钮下移但无滚动保持**（`waterline.rs:342-355`）：一次激活新增 5 行（≈ 5 × (28+3) = 155pt），按钮元素下移而焦点仍在它上面；只有键盘方向导航才调用 `scroll_into_view_in`（`view.rs:543`），点击路径没有。短侧栏视口中聚焦按钮可能落到可见区之外。Story 使用 2400pt 超高舞台所以未暴露该问题；真实侧栏视口未被人工验证（human 行 pending）。见 Top Fix #2。
- **WARNING — 自动抬升使按钮卸载时无焦点交接**（`waterline.rs:276-286`、`view.rs:153`）：if 按钮当前聚焦，且 `lift` 将 `auto_high`/`required` 抬到 `total`（`remaining` 归零→按钮不再渲染），唯一显式交接只在“终次点击”路径（`waterline.rs:352-354`）；既有 focus-restore 仅跟踪 `registry-row-session:`（`focus.rs:347`），`registry-waterline-more:` 不在其中。可能出现焦点落到未定义处。修复建议同 Top Fix #2；该路径未被运行观测，需人工键盘验证。
- **INFO — 证据边界**：无截图/无 UI-SPEC；人类视觉/键盘/屏幕阅读器/RTL/主题行仍为 `pending (manual/human-attended)`；真实主机 auto-lift 零写入记录留给 Phase 12 `ACC-05`（`09-04-SUMMARY.md:236,239,305`）。`index=50` 仅 Model/Story 证明，不宣称 live。

---

## Files Audited

- `packages/desktop/features/workspace-registry/src/waterline.rs`（370 行，新文件；重点 `show_more_row` 311-370、`activate_show_more` 291-308、`lift` 228-287）
- `packages/desktop/features/workspace-registry/src/view.rs`（624 行；键 helper 51-60、open 分支 128-156、`focus_order` 497-521、`on_row_key` 523-546）
- `packages/desktop/features/workspace-registry/src/row_view.rs`（147 行；共享选择谓词 21-29、会话行标记 84-143）
- `packages/desktop/features/workspace-registry/src/state.rs`（524 行；`ScopeState.waterlines` 45-71、`waterline_for`/`rendered_sessions_for` 424-456）
- `packages/desktop/features/workspace-registry/src/lib.rs`（559 行；模块/导出 25-37、生命周期清空 149/308-310/416、`after_stream` 345-371）
- `packages/desktop/features/workspace-registry/src/actions.rs`（737 行；`set_expanded_in` 160-175、`is_current` 293-297）
- `packages/desktop/features/workspace-registry/src/sessions.rs`（492 行；`session_reconnected` 256-277）
- `packages/desktop/features/workspace-registry/src/focus.rs`（仅核对未改动：`passive_position` 88-95、`rendered_session_owner` 264/277、`poll_focus_restore` 329-379）
- `packages/desktop/crates/opencode-i18n/locales/rune/en.json`（895-910 行）
- `packages/desktop/crates/opencode-i18n/locales/rune/zh.json`（620-635 行）
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`（699 行；variant 9 接线 27-28、185、342、348 等）
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs`（504 行；variant 9 helper 406-504）
- `.planning/phases/09-ui-05-show-more/09-CONTEXT.md`、`09-01..09-04-PLAN.md`、`09-01..09-04-SUMMARY.md`
- `.planning/phases/08-reg-10-row-open/08-UI-REVIEW.md`（相邻阶段审计口径参考）
- `AGENTS.md`、`packages/desktop/AGENTS.md`
- Rune 语义核对（只读）：`rune-el/src/el/a11y/describe.rs`、`rune-el/src/el/visuals/interaction.rs`、`rune-runtime/src/runtime/motion/props.rs`、`rune-runtime/src/runtime/input/hover/*`
- `.planning/ui-reviews/.gitignore`（gate 检查）
