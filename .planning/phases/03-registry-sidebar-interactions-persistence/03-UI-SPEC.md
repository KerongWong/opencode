---
phase: "03"
slug: "registry-sidebar-interactions-persistence"
status: approved
reviewed_at: "2026-12-27"
shadcn_initialized: false
preset: none
created: "2026-12-27"
---

# Phase 3 — UI Design Contract

> 本文件是 Phase 3“Registry Sidebar Interactions & Persistence”的视觉与交互契约，供 planner、executor、`gsd-ui-checker` 与后续 `gsd-ui-auditor` 消费。项目为 Rust/Rune 桌面端（`packages/desktop`），不是 React/shadcn 项目；Registry = none。Phase 2 已批准的视觉基线（Design System、行几何、A-1 Open tabs strip、设置卡片）继续有效，本阶段聚焦显式工作区行的完整生命周期（新增/重命名/移除/恢复/拖动排序/折叠/滚动持久化）、行内快捷新建草稿、菜单/对话框、Toast、键盘与焦点可访问性、主题/RTL/减弱动态以及早期真实宿主持久化关口。本文件不修改任何源码。

---

## Design System

| Property | Value |
|----------|-------|
| Tool | none（Rust/Rune 桌面端；无 `components.json`、无 Tailwind/PostCSS；不初始化 shadcn；Registry = none） |
| Preset | not applicable |
| Component library | 仓库内既有 `opencode-ui` 设计系统原语（`Pal`/`kit`、`FocusExt`、`widgets`、`dialog`、`popup`、`scroller`、`style`、`toast`）与 Rune/rune-kit 控件；不新增第三方组件库 |
| Icon library | `rune_theme_opencode::icons`（14/16pt 线性图标：`CHEVRON_DOWN`、`FOLDER`、`FOLDER_ADD_LEFT`、`EDIT`、`COMMENT`、`OUTLINE_DOTS`、`OUTLINE_TRASH`、`CIRCLE_X`、`CIRCLE_EXCLAMATION`、`HELP`、`CHECK_SMALL`、`MAGNIFYING_GLASS`）及既有 `activity_ring_sized`/`activity_ring_static` |
| Font | Inter variable（UI 字重 440/530）与 IBM Plex Mono（代码/等宽；本阶段无新增字体族） |

补充约束：
- 复用官方侧栏外壳、行几何、`DialogSize` 预设、官方 Overlay/Popup/Toast、主题语义 token 与 i18n；不复制官方 `shell/navigation` 列表、会话行、状态派生、模态或路由代码到 feature crate。
- 唯一允许的契约修订是 A-1 Open tabs strip（Phase 2 已批准）；其余视觉与交互基线沿用 `requirement-v2.md`、`docs/designs/workspace-registry-v2-staged-implementation.md` 与现有官方 Rune 观感（VIS-01/02/04）。
- Custom sidebar 未选中时零 Registry 读写、官方 Tabs/Sessions/Projects 侧栏零视觉或行为变化；Registry 只替换列表内容区，顶部动作与侧栏 chrome 不变。
- 保留 Phase 2 已批准基线；本阶段只审计/修复 Phase 3 缺口，不重写 crate、不改动 Phase 1/2 语义（`03-CONTEXT.md`）。

---

## Component Inventory

> 下表是 Phase 3 使用的已知良好组件，不是封闭 allowlist；执行器可使用 `opencode-ui` 其余导出与 Rune 原语，检查其他组件是预期路径。

Enumerated by `(Select-String -Path packages/desktop/crates/opencode-ui/src/widgets.rs,packages/desktop/crates/opencode-ui/src/dialog.rs,packages/desktop/crates/opencode-ui/src/toast/mod.rs,packages/desktop/crates/opencode-ui/src/popup/mod.rs,packages/desktop/crates/opencode-ui/src/scroller.rs,packages/desktop/crates/opencode-ui/src/focus.rs,packages/desktop/crates/opencode-ui/src/style.rs -Pattern '^pub (fn|struct|enum|trait|const|static) ').Count` — 195 public UI primitives/APIs — opencode-ui@0.0.1 — 2026-12-27. 交叉核对：`(Get-ChildItem packages/desktop/crates/opencode-ui/src -Recurse -Filter *.rs).Count` = 70 files（指标不同：公开符号 vs 源文件，未发现工具报告为空而文件存在的不一致）。

Enumerated by `(Select-String -Path packages/desktop/features/workspace-registry/src/*.rs -Pattern '^pub (fn|struct|enum|trait|const|static) ').Count` — 52 public items（其中 `view.rs`/`dialog.rs` 共 4 个 `pub fn` 视图入口） — opencode-feature-workspace-registry@0.0.1 — 2026-12-27. 交叉核对：`(Select-String -Path packages/desktop/features/workspace-registry/src/view.rs,packages/desktop/features/workspace-registry/src/dialog.rs -Pattern '^pub fn ').Count` = 4。

| Component | Import path | Notes |
|-----------|-------------|-------|
| `Pal`, `kit(p)` | `opencode_ui::palette` | 语义主题 token 与 kit 控件色板；实现中禁止硬编码 hex |
| `FocusExt` (`focusable`, `focus_default`, `focus_inset`, `focus_group`, `focus_selected`) | `opencode_ui::focus` | 焦点环 2pt `border_focus`，外扩 offset 2pt / 列表内 `focus_inset` -2pt；选择态不得使用焦点色 |
| `button`, `not_allowed`, `danger_surface` | `opencode_ui::widgets` | `button-v2` 28pt 高、6pt 圆角；变体 `Ghost`/`Contrast`/`Neutral`/`Danger`；禁用时 `not_allowed`；危险按钮静置 `layer2` 表面、hover 叠 `danger_bg` |
| `sized_modal`, `sized`, `dialog_window`, `DialogSize`, `Fit`, `BODY` | `opencode_ui::widgets` | 对话框必须取 `DialogSize` 预设（`Normal` 480×368）；本阶段 Rename/Remove 用 `Normal` + `Fit::Content` |
| `TITLE` | `opencode_ui::dialog` | 对话框标题 15/530/20；`dialog::transition` 在减弱动态下退化为无位移/缩放过渡 |
| `TextInput` | `rune_kit::TextInput` | Rename 对话框输入框；`.large()`、全宽、预填并全选、`on_submit` 处理 Enter |
| `UI`, `UI_MED`, `UI_SMALL`, `single_line_title`, `activity_ring_sized`, `activity_ring_static` | `opencode_ui::style` | 行/标签排版 token、单行标题清洗、working 状态圆环（reduced-motion 用静态环） |
| `scroller` | `opencode_ui::scroller` | 侧栏列表唯一纵向滚动容器；overlay 滚动条（4pt `border_muted` → hover `border_strong`）；提供 scroll offset 回调 |
| `Menu`, `Item`, `PopupAnchor` | `opencode_ui::popup` | 工作区操作菜单（`Rename` / `Remove workspace`，danger item）、锚定弹层与键盘/焦点管理 |
| `AppFeedback::toast_say`（`opencode_ui::toast` 管线） | `opencode_kernel` / `opencode_ui::toast` | 非阻塞 Toast（notReady 等）；无阻塞式错误对话框 |
| `AppEnv::reduced_motion`, `now_ms`, `now_minute_ms`, `persists` | `opencode_kernel` | 减弱动态、时钟、持久化开关；Registry 不新增能力 |
| `AppOverlays::{on_overlay_opened, on_overlay_closed}` | `opencode_kernel` | Rename/Remove 模态的焦点捕获、恢复与 Escape 栈 |
| `col`, `row`, `el`, `text`, `icon`, `spacer` | `rune` | Rune 布局/文本/图标原语；线性图标 14/16pt；Drag/Key/Tx 交互 |
| `mode_card::{card, group, Sketch}` | `opencode-feature-settings`（feature 本地组件） | Phase 2 既有三布局卡片（含 `Sketch::Registry`）；本阶段不新增卡片 |
| `sidebar`, `empty_state`, `add_folder_row`, `open_tabs_strip`, `workspace_row`, `session_rows`, `scroll_key` | `opencode-feature-workspace-registry::view`（feature 本地组件） | Registry 列表区块与行几何；只替换官方侧栏列表内容区 |
| `rename_view`, `remove_view` | `opencode-feature-workspace-registry::dialog`（feature 本地组件） | 使用共享 `DialogSize::Normal`、`sized_modal`、`danger_surface` 与官方 overlay 层 |
| `DragState`, `DragEvent`, `drag_step`, `DialogState`, `Phase`, `ScopeState` | `opencode-feature-workspace-registry::state`（feature 本地状态机） | 显式拖拽/对话框/水合/滚动状态机；不以 bool 组合编码状态 |

---

## Spacing Scale

Declared values (must be multiples of 4):

| Token | Value | Usage |
|-------|-------|-------|
| xs | 4pt | 紧密图文间隙、菜单项内间隙、对话框标题与正文 gap 4 |
| sm | 8pt | 控件/空态栈间距、footer 按钮组 gap 8、行内动作与标题 gap 8、菜单标题/项间距 |
| md | 16pt | 对话框 header/body/footer padding、对话框卡片内边距 |
| lg | 24pt | 大区块/空态垂直留白附近尺度（空态实际 `py(28.0)` 见例外） |
| xl | 32pt | 页面级布局间隙（本阶段无新增） |
| 2xl | 48pt | 重大区块间隔（本阶段无新增） |
| 3xl | 64pt | 页面级间距（本阶段无新增） |

Exceptions（沿用既有官方紧凑列表/对话框/外壳几何，不是新增网格值）：
- 侧栏列表：`ROW_H = 28pt`、`ROW_GAP = 3pt`、列表内容 `gap(3.0) pb(10.0)`；工作区行 `h 28 / px 6 / gap 5 / radius 6`；会话行 `h 28 / pl 30 / pr 8 / gap 6 / radius 6`；无会话空行 `h 24 / pl 30 / pr 8`；open-tab 行与底部添加行 `h 28 / px 8 / gap 8 / radius 6`；底部添加行 `mt 6`。
- 行内操作按钮：`22×22pt`、圆角 `4pt`、图标 `14pt`；状态槽 `16×16`（图标 14pt）；行头 chevron 14pt、folder 16pt。
- 侧栏外壳：默认宽 `240pt`（`136–640pt`）、`INSET_START = 11pt`、`INSET_END = 3pt`、`GAP_ROOM = 8pt`（官方外壳保持不变）。
- 空态：`py(28.0) px(12.0) gap(8.0)` 居中；空态按钮为 `button(Neutral)`。
- 对话框：卡片 `radius(6.0)`、header/body/footer `padding(16.0)`、Remove header 内标题与说明 `gap(4.0)`、footer `gap(8.0)`；`DialogSize::Normal` 尺寸由预设决定，不手写宽高。
- 工作区菜单：`min_width(160.0)`；菜单内边距/圆角/阴影沿用官方 popup 预设（不手写）。
- 拖拽：起拖阈值 `4pt`（`dx.hypot(dy) >= 4.0`）；被跨越行位移步长 = 槽高 + `3pt`（标准行 `31pt`）；被拖行 `.raise()` + `offset(0, dy)`。
- 焦点环：`2pt` 宽；列表行/按钮 `focus_inset`（`-2pt`）；对话框/菜单按钮沿用官方默认环（外扩 `2pt`）。

---

## Typography

字体族：Inter variable（UI）与 IBM Plex Mono（代码/等宽；本阶段无新增）。仅使用现有 2 个权重：**440**（regular）与 **530**（medium）；不新增 600/670 字重。声明的字号恰好 4 个：**11pt、12pt、13pt、15pt**。

| Role | Size | Weight | Line Height |
|------|------|--------|-------------|
| Body | 13pt | 440（强调标签 `UI_MED` 为 530） | 16pt（1.23）紧凑行；对话框正文 `BODY` 为 20pt（1.54） |
| Label | 12pt | 530 | 16pt（1.33） |
| Heading | 15pt | 530 | 20pt（1.33） |
| Caption | 11pt | 440（open-tabs 小标题为 530） | 16pt（1.45） |

- Body = `opencode_ui::style::UI`（13/440/16，tracking -0.04）：工作区行标题、会话行标题、open-tab 行标题、添加行文案与行内操作行文案；对话框说明使用 `BODY`（13/440/20）。
- Label = `UI_SMALL`（12/440/16）：空态说明、无会话空行；行内时间等元信息使用 11/440/16（`features("\"tnum\"")` 等宽数字）。`UI_MED`（13/530/16）用于空态标题与强调标签。
- Heading = `opencode_ui::dialog::TITLE`（15/530/20，tracking -0.13）：`Rename workspace` / `Remove workspace` 对话框标题。
- Caption = 行内相对时间与元信息（11/440/16，等宽数字，`p.faint`；选中行 `p.muted`）；`rune.registry.openTabs` 小标题为 11/530/16、tracking 0.05、`p.faint`。
- 不新增字号、字重、字体族；行标题单行 `Direction::Auto` + `truncate_fade()`；对话框说明自动换行；菜单标题/项沿用官方 popup 字体；超长本地标题不挤压尾部固定 22pt 操作按钮、状态槽或时间。

---

## Color

颜色全部来自语义主题 token（`Pal`/`kit(p)`），实现中不得出现硬编码 hex；下表仅声明 token 角色，亮/暗/高对比度由主题解析。60/30/10 分配如下：

| Role | Value | Usage |
|------|-------|-------|
| Dominant (60%) | `p.bg_base` / `p.bg_deep` / `p.layer1` | 侧栏列表地面、空态地面、菜单与对话框卡片表面；列表区保持同一地面，不叠加独立背景或换皮 |
| Secondary (30%) | `p.layer2`、`p.hover`、`p.pressed`、`p.border_muted` | 当前/展开/选中行与当前 open-tab 行填色 `p.pressed`；hover `p.hover`；press `p.pressed`；分隔线/未选边框/滚动条静置 `p.border_muted`；滚动条 hover `p.border_strong`；open-tab strip 尾部 0.5pt 分隔线 `p.border_muted` |
| Accent (10%) | `p.bg_accent` / `p.accent` | **本阶段新增表面不使用 accent**；仅保留 Phase 2 已声明的设置布局选中卡片对勾徽章与选中卡片预览当前项高亮（`bg_accent`）；Registry 行、菜单、对话框、Toast 不得使用 accent |
| Destructive | `p.danger` / `p.v2.danger` + `danger_surface(p, …)` | **仅限**：`Remove workspace` 菜单项危险色/图标、移除确认对话框危险按钮（静置 `layer2`，hover 叠 `danger_bg`）、`failed` 状态标记 |

辅助语义 token（全部沿用，不新增）：
- 文本层级：`p.text`（当前/激活/强调）、`p.muted`（普通工作区/会话标题、说明）、`p.faint`（弱化元信息/小标题/未选中时间）；行 hover/focus 时按 `group_color(p.text)` 加强但不变尺寸。
- 图标：`p.icon`（激活项/悬停加强）、`p.icon_muted`（文件夹图标与未激活 open-tab 图标）、`p.icon_faint`（chevron 与低强调行内操作图标，hover/focus 经 `group_color(p.icon)` 加强）；不改变行尺寸或布局。
- 边框与焦点：`p.border_muted`（分隔线、滚动条）、kit `border_strong`（滚动条 hover 等）、`p.v2.border_focus`（`FocusExt` 2pt 焦点环）；选择/展开态用填色与文本，不用焦点色。
- 状态：`p.danger`（failed `CIRCLE_X`）、`p.warning`（approval `CIRCLE_EXCLAMATION`、input `HELP`）、`p.success`（unread `CHECK_SMALL` ✓）、既有 `activity_ring_sized`/`activity_ring_static`（working；reduced-motion 走静态环）。状态图标 `a11y_hidden()`，由行可访问名称/描述携带状态文本；颜色不是唯一信息载体。
- 表面与层级：对话框 `p.layer1` + `.elevate(p.overlay)` + scrim `p.scrim`；菜单/浮层沿用官方 popup 阴影 `p.floating`；不使用持久 `.backdrop_blur()`。
- Toast：沿用官方 toast 层与语义 token（info/warning/failure 由既有 toast 管线决定），不新增自定义 toast 样式。

Accent reserved for: Phase 2 设置布局选中卡片对勾徽章（`bg_accent`）与选中卡片预览的当前项高亮（含透明度变体）。本阶段 Registry 侧栏行、行内操作、菜单、对话框、Toast、拖拽反馈均不得使用 accent。

---

## Copywriting Contract

所有新文案必须同时具备 `en` 基础键与 `zh` 中文键（`crates/opencode-i18n/locales/rune/{en,zh}.json`），组件内不得硬编码中文；官方既有文案键沿用且不得改值（如 `common.cancel`、`common.save`、`command.session.new`、`rune.session.untitled`、`rune.status.folderPickerFailed`）。本阶段不需要新增 key；下表全部为现有实际键（若实现确需新增，必须同批提供 en+zh 并满足 `tables-check`，不得替代官方既有失败键）。

| Element | Copy |
|---------|------|
| Primary CTA | `Add local folder` / `Add local folder`：`rune.registry.addFolder` — EN `Add local folder` / ZH `添加本地文件夹`（空态按钮、底部添加入口共用；目录选择器标题 `rune.registry.addFolder.pickerTitle` 同文案） |
| Empty state heading | `rune.registry.empty.title` — EN `No workspaces yet` / ZH `还没有工作区` |
| Empty state body | `rune.registry.empty.description` — EN `Add a local folder to show it here.` / ZH `添加本地文件夹后会显示在这里。` |
| Error state | `rune.registry.notReady.title` + `rune.registry.notReady.description` — EN `Workspace registry is still loading` / `Your change wasn't applied. Try again in a moment.`；ZH `工作区登记表正在加载` / `你的更改未应用，请稍后重试。`（非阻塞 Toast）。目录选择器失败沿用官方 `rune.status.folderPickerFailed`（EN `Couldn't open the folder picker` / ZH `无法打开文件夹选择器`）与 `rune.status.openFolderFailed`（EN `Couldn't open the folder` / ZH `无法打开文件夹`）；打开会话/草稿失败沿用官方 host 失败反馈；不新增阻塞式错误对话框 |
| Destructive confirmation | `rune.registry.menu.remove` / `rune.registry.remove.title` — EN `Remove workspace` / ZH `移除工作区`；说明 `rune.registry.remove.description` — EN `Remove {{title}} from the custom sidebar? The folder, sessions and data stay untouched; add the folder again to restore it.` / ZH `仅从自定义侧边栏移除 {{title}}？文件夹、会话和数据不会被删除；再次添加该文件夹即可恢复。`；按钮顺序 `Cancel`（`common.cancel`，Ghost，默认焦点） + `Remove workspace`（Danger） |

扩展文案键（全部为现有键，Phase 3 必须正确渲染）：

| Element | Copy |
|---------|------|
| Rename dialog | `rune.registry.rename.title` — EN `Rename workspace` / ZH `重命名工作区`；输入框 label 同标题；按钮 `common.cancel`（EN `Cancel` / ZH `取消`，Ghost）+ `common.save`（EN `Save` / ZH `保存`，Contrast） |
| Workspace menu | `rune.registry.menu.rename` — EN `Rename` / ZH `重命名`（`EDIT` weak icon）；`rune.registry.menu.remove` — EN `Remove workspace` / ZH `移除工作区`（`OUTLINE_TRASH` weak icon，danger）；菜单标题 = 当前行显示标题 |
| Row action labels / tooltips | `rune.registry.newDraftIn` — EN `New conversation in {{title}}` / ZH `在 {{title}} 中新建对话`（快捷新建按钮 `label` + `help`）；`rune.registry.workspaceActions` — EN `Workspace actions for {{title}}` / ZH `{{title}} 的工作区操作`（更多按钮 `label` + `help`） |
| Fallbacks / meta | 草稿标题为空用官方 `command.session.new`（EN `New session` / ZH `新建会话`）；已保存会话标题为空用 `rune.session.untitled`（EN `Untitled session` / ZH `未命名会话`）；工作区空标题回退 `default_title(directory)`（最后一段或根/盘符/UNC 稳定非空默认值）；会话空态 `rune.registry.noSessions`（EN `No sessions yet` / ZH `还没有会话`）；会话行可访问名称 `rune.registry.sessionStatus`（EN `{{title}} ({{status}})` / ZH `{{title}}（{{status}}）`） |
| Open tabs strip | `rune.registry.openTabs` — EN `Open tabs` / ZH `已打开标签`（Phase 2 A-1 既有） |
| Status labels | `rune.registry.status.{failed,approval,input,working,unread}` — EN `failed` / `awaiting approval` / `needs input` / `working` / `unread`；ZH `失败` / `等待审批` / `需要输入` / `正在运行` / `未读` |
| Relative time | `rune.registry.time.{now,minutes,hours,days}` — EN `now` / `{{count}}m` / `{{count}}h` / `{{count}}d`；ZH `刚刚` / `{{count}}分钟` / `{{count}}小时` / `{{count}}天` |

Destructive actions in this phase:
- `Remove workspace`：工作区菜单危险项 → `alertdialog` 确认框；默认焦点 `Cancel`（`autofocus`），`Escape`/取消/点击外部关闭不修改任何数据；危险确认按钮执行移除并立即隐藏该行；不删除目录、会话或官方 Project；重复移除/不可登记路径/无匹配记录（含孤立 `expanded` key）按锁定 ADR 为完全 no-op，不写存储、不弹成功/失败提示。
- `Rename` 不算破坏性操作，但空标题禁用 Save、未变化保存不写、Escape/取消无副作用。

---

## Interaction Contract

### 1. 工作区行层级、行内快捷新建与高亮（UI-02/UI-04、ACT-05、REG-05/06、REQ-workspace-per-directory、REQ-new-session-button、VIS-01/02）

- **行来源与顺序**：可见工作区行只来自当前 server scope 登记表中 `removedAt` 为空的记录，按 `order` 升序、稳定 tie-breaker（`createdAt`、再 `directory`）排序；同一仓库在不同本地目录是两行；未登记目录永不显示；无 `Ungrouped`/兜底分组；出现/消失动画不改变顺序与间距。
- **工作区行头视觉**（沿用 Phase 2 基线，不改几何）：`h(28.0) px(6.0) gap(5.0) center_y radius(6.0) focus_inset(p) hover_group_focus()`；子元素顺序为 chevron → folder → title → quick-new → more：
  - chevron：`CHEVRON_DOWN` 14pt、`p.icon_faint`，展开 0°、折叠 `-90°`（`icon_rotation`），`mirror_in_rtl()`；只由 Registry `expanded` 驱动。
  - folder：`FOLDER` 16pt、`p.icon_muted`。
  - title：`UI` 13/440、`Direction::Auto`、`grow(1.0).shrink().min_w(0.0)` + `truncate_fade()`；当前打开/展开行 `p.text`，否则 `p.muted`；`group_color(p.text)` 在行 hover/focus 时自然加强；文本单行渐隐截断，永不挤压尾部按钮。
  - 行高亮：`row_is_active = active || expanded`；active 定义为当前活跃 server 中该目录存在 active open tab，或 `active_session_id()` 命中该目录下会话；激活/展开行填充 `p.pressed`，hover 同 `p.pressed`，否则 hover `p.hover`、press `p.pressed`。
  - 行可访问语义：`role="button"`、`label` 为显示标题、`expanded(expanded)`（aria-expanded）、`position_in_set(index+1, total)`、`focusable(true)`、`press_on_return()`；点击行头或 Enter/Space 切换展开/折叠（调用 `set_expanded_for`）。
- **快捷新建会话按钮**（每个可见行都渲染，固定 `22×22`、圆角 `4`、`EDIT` 14pt；`px` 固定，不因 hover 改变宽度/行高）：
  - 静置低强调：`p.icon_faint`，`group_color(p.icon)` 在行 hover/键盘聚焦（`hover_group_focus`）时加强；触屏/无 hover 时保持可见可点；独立 `focus_inset(p)` 焦点环；`role="button"` + `label`/`help` 为 `rune.registry.newDraftIn`（含标题）。
  - 激活：`open_draft_in(server, directory, tx)` 复用官方 `ProjectsHost::open_draft_in` 流程（创建/聚焦该目录草稿标签并聚焦输入框；已在草稿标签时按官方语义复用并切换目录）；不创建服务端会话、不写官方 projects、不修改 Registry 的 `order`/`expanded`/`title`、不切换布局模式。
  - 该按钮点击仅触发快捷新建，**不得**触发行展开/折叠、拖拽、选中或菜单；键盘焦点/Enter/Space 可用；失败按官方 host 非阻塞反馈（可重试），不崩溃；目录不可用时的禁用态按 D5 推迟，本轮不逐行探测。
- **会话行层级**（Phase 4 数据投影沿用现有展示，本阶段保证容器/层级稳定）：`h(28.0) pl(30.0) pr(8.0) gap(6.0) radius(6.0) focus_inset(p) hover_group_focus()`；状态槽 `16×16`（图标 14pt，`a11y_hidden`）+ 标题 `UI` 13/440 `Direction::Auto` `truncate_fade()` + 相对时间 `UI_SMALL`(11/440/16) `features("\"tnum\"")` `p.faint`（选中 `p.muted`）；选中定义 = 活跃 open tab 的 UID 命中该会话或 `active_session_id == session.id`；选中行填充 `p.pressed`、标题 `p.text`；行可访问名称为 `sessionStatus`（无状态时标题）。无会话的展开行渲染 `h(24.0) pl(30.0) pr(8.0)` 的 `rune.registry.noSessions` 弱化文案，不渲染可点击幽灵项。
- **层级表达**：工作区头（chevron+folder+标题+操作）与会话行通过缩进（`pl 30`）、标题墨色（工作区 `UI 13/440`；会话同字号但缩进）、弱化时间/操作与 `p.faint`/`p.muted` 区分；不新增独立装饰线、卡片背景或换皮风格；展开/折叠由 Registry `expanded` 唯一驱动 `aria-expanded`、chevron 与内容显隐（`open = expanded`，unavailable 条款按 D5 推迟）。
- **底部添加行**（非空列表）：`h(28.0) px(8.0) gap(8.0) radius(6.0)`、`FOLDER_ADD_LEFT` 16pt `p.icon_muted`、`UI` 13/440 `p.muted` 经 `group_color(p.text)` 加强、`mt(6.0)`；`role="button"`、`press_on_return()`、`focus_inset(p)`、hover `p.hover`/press `p.pressed`；不可与空态按钮重复出现。
- **A-1 Open tabs strip**：保留 Phase 2 已批准形态（纵向紧凑行首段、小标题 11/530/16 tracking 0.05 `p.faint`、每行 `h 28/px 8/gap 8/radius 6`、激活 `p.pressed`、尾部 0.5pt 分隔线）；存在打开标签时始终显示，包括 Registry 为空时与其下方 empty state 共存；不因工作区折叠/移除/未登记消失。

### 2. 工作区菜单与 Rename / Remove 对话框（UI-07、ACT-01..04、VIS-04、REG-07/08）

- **更多操作按钮**（固定 `22×22`、圆角 `4`、`OUTLINE_DOTS` 14pt；低强调/ hover-focus 加强/触屏常显与快捷新建按钮一致）：`label`/`help` = `rune.registry.workspaceActions`；点击锚定 `PopupAnchor::Key(menu_elem_key)` 打开菜单；`focus_inset(p)`。
- **菜单打开方式**：行内更多按钮点击；工作区行右键 `contextmenu`（`on_secondary_press`，锚点为指针 `PopupAnchor`）；行聚焦时 `Shift+F10` 键。所有入口使用官方 `open_context_menu` / popup 层；行内按钮点击不得触发折叠/拖拽。
- **菜单内容与视觉**：`Menu::new(row_title)`、`min_width(160.0)`；项顺序固定：`Rename`（`EDIT` weak icon，`rune.registry.menu.rename`）→ `Remove workspace`（`OUTLINE_TRASH` weak icon，danger，`rune.registry.menu.remove`）；官方 popup 表面/圆角/阴影/键盘焦点；危险项用语义 danger 色 + 文本标签，不只靠颜色；`Escape`/点击外部关闭，关闭后焦点回到触发按钮/行；切换 server 或离开模式时清理菜单状态。
- **Rename 对话框**（`rename_view`）：
  - 结构：`role="dialog"`、`label_static(rune.registry.rename.title)`、`DialogSize::Normal` + `Fit::Content`、`dialog_window` + `sized_modal`、卡片 `radius(6.0)` + `p.layer1` + `.elevate(p.overlay)` + `.clip_soft(0.0)`；header/body/footer `padding(16.0)`，footer `gap(8.0)`，`spacer()` 前置使按钮右对齐，顺序 `Cancel`（Ghost）→ `Save`（Contrast）。
  - 输入框：`TextInput::new(editor).large().width(None)`、label 为标题、全宽；打开时预填当前标题并全选文本（`anchor = 0`、`focus = len`、`focused = true`）；选区 `p.field_selection`；输入 trim 后为空时 Save 禁用（`not_allowed` + disabled，视觉/光标禁用）。
  - 行为：`Enter`（`on_submit`）提交有效值；空/纯空白不提交；未变化标题保存关闭且不写存储、不刷新 UI；有效保存后关闭并立即更新行标题（允许重复标题）；`Escape`/取消/点击外部关闭且无副作用；关闭恢复触发点焦点并清理未提交输入；server 切换/关闭模式强制关闭并丢弃草稿；只写本地 `title`，不触碰官方 Project 名称/图标/目录/会话（ACT-02）。
- **Remove 确认对话框**（`remove_view`）：
  - 结构：`role="alertdialog"`、`label_static(rune.registry.remove.title)`、`described_by("registry-remove-desc")`；同为 `DialogSize::Normal` + `Fit::Content`、卡片 `radius(6.0)` + `p.layer1` + `.elevate(p.overlay)` + `.clip_soft(0.0)`；header 含标题 `TITLE` 15/530/20 与说明 `BODY` 13/440/20 `p.muted` 自动换行（`gap(4.0)`），footer `padding(16.0) gap(8.0)` 右对齐 `Cancel` → `Remove workspace`。
  - 默认焦点：`Cancel`（Ghost）带 `autofocus()`；危险确认 `button(Danger)` 包 `danger_surface(p, …)`（静置 `layer2` 表面，hover 叠 `danger_bg`）；按钮文案 `rune.registry.menu.remove`；说明文案明确“仅从自定义侧边栏移除；文件夹、会话与数据不删除；重新添加可恢复”。
  - 行为：`Escape`/取消/点击外部不改任何数据；确认调用 `confirm_remove`（scope/generation 校验后 `remove_for`），关闭对话框并立即隐藏该行；成功写入遵循锁定 ADR（仅首次有效移除设置 `removedAt`、删除自身 `expanded` key、一次写入；重复/不可登记/无匹配为 no-op 不写）；移除不删除目录/会话/官方 Project；被移除目录会话仍可经官方搜索、Inbox、深链接打开；再次 Add local folder 同一目录静默恢复原记录（原标题、原 `order`、原 `createdAt`，清 `removedAt`，清理后的折叠状态并自动展开）且不产生重复行。
- **浮层/焦点/清理**：两对话框以 overlay id `dialog.workspace_registry.rename` / `dialog.workspace_registry.remove` 注册在官方 `ACTION_DIALOG` 层（Remove `above` Rename），使用 `AppOverlays::{on_overlay_opened, on_overlay_closed}` 记录 `return_focus` 并恢复；`modal_tx(true, …)` 处理点击外部；Escape 走官方 overlay dismiss → `cancel_dialog`；对话框过渡走 `dialog::transition`（缩放 0.96 弹入），减弱动态下退化为短淡入/瞬时；离场/切换 server 时清理未提交输入与对话框状态；对话框不阻塞后台 Toast。

### 3. Add local folder 与恢复流程（REG-06、ACT-04、X-05）

- **入口**：空态 `button(Neutral)` `rune.registry.addFolder`（key `registry-add-folder-empty`）与列表底部 `add_folder_row`；点击调用 `add_folder(host, tx)`。
- **水合/模式门控**：进入 Registry 模式且当前 scope 持久化但未水合时，先拒绝并弹 `notReady` Toast（不打开 picker、不写存储）；非持久 fixture 以默认就绪文档工作且不写真实存储；Custom sidebar 未选中时零 Registry 读写、点击入口不存在（列表未挂载）。
- **选择器**：复用官方 `pick_folder(server, pickerTitle, token, tx)`（现有原生/远端目录选择器，与官方项目添加一致的本地/远端能力）；标题 `rune.registry.addFolder.pickerTitle`；官方 picker 自身失败/取消沿用官方原语与 `rune.status.folderPickerFailed` 反馈。
- **取消/无效/重复**：取消回调 `None` → 完全 no-op（不写存储、不新增行、不弹提示）；返回空/空白/相对路径在归一后静默拒绝（不伪造根、不写、不 panic）；已存在且可见目录静默复用（不产生第二行、不写存储、不改变当前折叠）；已存在但已移除目录清 `removedAt` 恢复原记录（保留原标题/原 `order`/原 `createdAt`），恢复后自动展开并持久化（一次写入）。
- **新目录**：归一后追加到末尾，`order = max(order) + 1`（已移除记录也参与占位计算）；默认标题取最后一段，`/`、Windows 盘符根 `C:`、UNC `//server/share` 有稳定非空默认值；新目录与新展开在同一个 `apply_change` 批次内完成（一次存储写入）；登记不得调用官方项目注册写、不得创建会话、不得修改官方 Project/会话数据库。
- **界面反馈**：成功后新行立即出现在列表末尾并展开，无阻塞 spinner/对话框；列表为空时切换为非空（strip 若有 → 工作区行 → 底部添加行）；失败不留半更新 UI（不发生注册却未展开、或半行状态）。

### 4. 拖拽排序反馈（REG-09、UI-02、VIS-04）

- **起拖条件**：仅工作区行头主指针按下可起拖；`tx.button()` 必须为 Primary 且无 cmd/shift/alt 修饰；行内快捷新建/更多/折叠操作不进入拖拽；仅一个可见行时不可起拖（不进入 Lifted）；起拖阈值 `4pt`（`dx.hypot(dy) >= 4.0`），移动不足阈值仍为 Pressed。
- **显式状态机**：`Idle → Pressed → Lifted → Dropped/Idle`（`DragState` + `drag_step`，事件 `Down/Move/Up/Press/Flush`，效果 `None/Redraw/Reorder/Swallow`）；服务器切换、离开模式、窗口 blur/指针取消/取消拖拽均回到 `Idle` 且不写存储。
- **提升反馈**：被拖行 `.raise()`（抬升阴影/层级）+ `.offset(0.0, dy)` 跟随指针；`dy` 钳制在首行顶部与末行底部范围内（非有限值回退 0）；跨越其他行时其他行以 `槽高 + 3pt`（标准 `31pt`）即时让位；目标序按行中点判定（`to`）；反馈即时（`tx.instant()`/无 spring），减弱动态下同样可用；行高/字号/尾部按钮不因拖拽改变。
- **释放/取消**：取消（cancelled/Up 取消）回到 `Idle` 并恢复原顺序、不写；释放且 `from != to` 生成可见行最终顺序并调用 `reorder_for` 写入 `order = index` **仅对当前可见行**；已移除与未出现在列表中的记录 `order` 不变；一次重排一次写入；`from == to` 不写；Dropped 状态吞掉同一行随后的 press/click（`take_drag_press`），避免拖拽结束误触发折叠/选中。
- **失败/一致性**：scope/generation 过期或非当前 scope 的释放被丢弃，不写新 scope；失败不留下半更新 UI/半重排内存状态（文档仅在实际变更时写入一次）。

### 5. 展开/折叠与滚动持久化（REG-09、UI-04、X-01）

- **折叠唯一驱动**：`expanded` 映射（key = REG-02 规范化目录 key，不随服务端拼写校准改变）唯一决定 `aria-expanded`、chevron 朝向（展开 0° / 折叠 -90°）与内容显隐；未操作过的行默认折叠；点击行头或 Enter/Space 切换：展开写入 `true`；折叠删除该目录的 key（**绝不持久化 `false`**）；仅新 Add / 恢复自动展开并持久化（与登记同一写入）；移除清理该目录自身 key（锁定 ADR：孤立 key 不清理）；无变化/无效路径不写。
- **展开/折叠即时性**：切换立即反映到 `aria-expanded`、chevron 与内容行；`tx.instant()`；不依赖动画表达状态；折叠时子会话行不渲染（无可点击/可聚焦残留）。
- **滚动容器**：Registry 列表使用唯一纵向 `opencode_ui::scroller`（`scroll_key(scope)`，`Bar::Overlay` 默认 4pt `border_muted` → hover `border_strong`）；`registry-scroll` `w_full().grow(1.0).min_h(0.0)`；无横向滚动；`registry-list-content` `gap(3.0).pb(10.0)`。
- **滚动保存**：`on_scroll_offset` 仅接受有限且 `>= 0` 的纵向偏移，记录 `observed` 并写入 per-scope `scroll_sink`；每帧 `drain_scroll` 至多一次写入（rAF 合并、≤1 write/frame）；仅当偏移真实变化（`saved != offset`）且 scope 为当前活跃 scope 且阶段 `Ready && persists()` 时写 `scrollTop`；无变化不写；未就绪时只保留内存偏移，`BootedDirty` 在就绪提升时随同一次写入落盘。
- **滚动恢复**：水合/挂载后仅当当前 `scrollTop == 0` 时一次性恢复保存的 `scrollTop`（`take_scroll_restore` + `tx.scroll_to_instant_f64`，**瞬时**不带动画）；若用户已滚动（observed > 0）则取消恢复并保留用户滚动；`saved <= 0`/非有限视为无恢复；scope 切换/重新 hydration 重新布防一次恢复；恢复不覆盖已有用户滚动、不写入新值（除非之后真实滚动变化）。
- **回归修复**：`set_scroll_top` 不得在 `apply_change` 前预写 `scroll.saved`（Phase 1 已知 `set_scroll_top`/`sync_scroll` 检测分歧）；`sync_scroll` 在变更前把已保存偏移同步进文档；`changed` 必须基于文档真实变化，仅 changed 时更新 `scroll.saved`/写存储；保持 coalesced 写入语义。
- **持久化字段**：文档 `scrollTop` 按 scope 独立保存；`expanded` 仅存 `true` 键；waterline/会话水位不持久化（D4 推迟）；换 server 后各自 `scrollTop`/`expanded` 独立，不串用。

### 6. Toast、失败、并发与作用域隔离（ACT-06、REG-03/11、X-05）

- **水合门（P1/D6）界面语义**：每 scope 显式 `Waiting → Booted → BootedDirty → Ready`；启动先读启动快照/当前值；就绪前不写；用户早期有效改动进入 `BootedDirty`（保留内存修改并在 Ready 后只写一次，不覆盖早期编辑）；就绪后与存储对账（若 boot 文档与存储不一致，提升 generation 并重新同步拼写/行）；未就绪时操作被拒绝并弹非阻塞 `notReady` Toast；列表在等待水合时按默认空文档渲染（无阻塞 spinner/骨架），不覆盖已有存储文档；`persists() == false` 的 fixture/Story 读为空且写被完全抑制；Custom sidebar 未选中时零 Registry 读写。
- **单批一次写入**：一次用户操作批次至多一次存储写：Add/恢复+自动展开、Remove+清理自身 `expanded`、Rename 单字段、Reorder 全表顺序、Scroll 单帧合并；未变化/无效/重复操作零写入；写入只在 changed && Ready && persists。
- **作用域/世代**：每个 server scope 读写自己的文档；key：`opencode.global.dat` 命名空间、local `workspace-registry.v1`、非本地 `<scope>\0workspace-registry.v1`（`SCOPE_SEPARATOR` NUL），Web 映射 `localStorage` `opencode.global.dat:<key>`；切换 server 重建/加载对应 Registry（行/标题/顺序/折叠/滚动不共享），旧 scope 迟到的 picker 回调、对话框确认、菜单选择、拖拽、scroll sink、拼写校准按 scope/generation 丢弃，绝不写入新 scope；打开中的菜单/对话框关闭并清理未提交状态；拖拽重置；pending picks 清空。
- **失败反馈**：用户可见失败一律非阻塞 Toast（官方 toast 层/管线，自动消失、不抢焦点、不阻塞侧栏）；不新增阻塞式错误对话框；目录选择器/打开会话/打开草稿失败沿用官方 host 反馈（如 `rune.status.folderPickerFailed`）；存储读失败按 REG-04 容错（损坏 `entries` 逐条丢弃、非法 `scrollTop` 回退、损坏 `expanded` 逐项回退空映射），绝不静默删除登记记录；不因畸形路径/标题/滚动值 panic；server 断开/窗口 blur 不崩溃、不产生陈旧写入；`StoragePort::write_json` 返回 `()`，不承诺检测/回滚不可观测的异步磁盘写失败（P1 决策），内存 UI 保持一致且不留半更新状态；失败后可重试。
- **Toast 视觉**：沿用官方 toast 卡片表面/圆角/阴影/语义色与位置；文案使用上文既有键；不自定义 Registry toast 组件。

### 7. 键盘、焦点与可访问性（X-02、UI-07/08、VIS-02）

- **可见焦点**：所有可交互元素键盘可达并有可见焦点：行/行内按钮使用 `focus_inset(p)` 2pt `border_focus`；对话框/菜单控件沿用官方 `focus_default`/`focus_inset`；选择/展开态不以焦点色表示；焦点不因 hover 隐藏。
- **行导航**：工作区行与 open-tab/会话行支持 roving 焦点：`Up`/`Down` 在可见行间移动到前/后一项（到边界钳制，不回绕），`Home`/`End` 到首/末项，移动时 `scroll_into_view_in(scroll_key, elem)`；可见焦点顺序：Open tabs strip（官方顺序）→ 每个按 `order` 排序的可见工作区（行头，紧接着展开时渲染的会话行，再下一个行头）；Tab 可达每个行内按钮、菜单按钮、添加行与对话框控件；折叠/移除后若焦点所在的子会话行消失，焦点回到工作区行头或下一可见行。
- **激活键**：行/按钮 `press_on_return()`（Enter/Space）：工作区头切换展开/折叠；open-tab 行聚焦该标签；会话行打开会话；快捷新建打开草稿；更多按钮打开菜单；底部添加行/空态按钮打开 picker；`Shift+F10`/ContextMenu/右键在工作区行打开菜单；菜单内方向键/Enter/Escape 与菜单焦点返回沿用官方 popup。拖拽排序为指针交互（本阶段不新增键盘重排快捷键；所有其余交互均键盘可完成）。
- **语义角色与可访问名称**：工作区行 `role="button"` + `label(title)` + `expanded` + `position_in_set`；快捷新建 `role="button"` + `label`/`help` `newDraftIn`；更多 `role="button"` + `label`/`help` `workspaceActions`；添加行 `role="button"` + `label(rune.registry.addFolder)`；会话行 `role="button"` + `label`（标题或 `sessionStatus` 含状态）；状态图标 `a11y_hidden`（由行名称/描述承载状态）；空态标题/说明可朗读，按钮有名称；对话框 `dialog`/`alertdialog` + `label_static` + `described_by`（Remove）；菜单项有文本标签与 danger 语义；图标按钮不依赖纯图标含义。
- **焦点捕获/恢复**：Rename/Remove 打开时捕获焦点（Rename 输入框聚焦并全选；Remove 默认焦点 Cancel）；关闭（取消/Escape/外部点击/保存/确认）通过 `AppOverlays` 恢复到触发行/按钮；离场/切换 server 关闭对话框并恢复/安全落点；不把焦点留在已移除/隐藏节点。
- **颜色非唯一载体**：选中/展开 = 填色 + 文本墨色 + chevron 朝向/`aria-expanded`；危险 = danger 色 + 文本标签 + 确认流程；状态 = 图标形状 + 语义色 + 可访问状态文案；焦点 = 2pt 环；不依赖单一颜色区分任何状态。

### 8. 主题、高对比度、RTL 与减弱动态（X-03、VIS-01/02/04）

- **主题一致性**：只用 `Pal`/`kit(p)` 语义 token（无硬编码 hex/字号/字重）；亮/暗、系统高对比度（`p.forced`）、可读性主题按既有解析自动生效；行 hover/press/selected/drag/fold 视觉与官方列表一致（同 radius、间距、图标风格、分隔线、弱化操作），不做独立换皮；对话框 `DialogSize` 预设、统一按钮顺序（Cancel 左、主操作/危险在右）与危险样式；无截断、遮挡或基线错位。
- **高对比度**：焦点环、选中填充、危险按钮 hover 叠加、状态图标、滚动条、分隔线在 `p.forced`/高对比度下保持可辨（选中同时有填色与文本/ARIA；危险同时有标签；状态同时有图标形状与文案）；不依赖低对比度纯色。
- **RTL/LTR**：标题/菜单标题/会话标题/空态文案 `Direction::Auto`；行 chevron `mirror_in_rtl()`，仅方向性 chevron 镜像（folder/edit/dots/trash 等不镜像）；行内 leading（chevron/folder/状态槽/缩进）用逻辑 start，尾部操作按钮位于逻辑 end；`pl/pr` 与 `px` 按 Rune 逻辑方向；路径/目录字符串（tooltip/help/错误/选择器）按 LTR 语义隔离（如 U+2066…U+2069 等价包装），本地显示标题保持自动方向；长标题截断、拖拽方向（纵向）在 RTL 下同样正确，无镜像错位；键盘焦点顺序与视觉顺序一致。
- **减弱动态**：hover/press 即时（`HOVER_FADE = INSTANT`）；拖拽位置反馈即时；对话框过渡在 reduced-motion/`settled_software` 下退化为短淡入或瞬时（无缩放/位移）；滚动恢复使用 `scroll_to_instant_f64` 瞬时无动画；working 状态在 `reduced_motion()` 使用 `activity_ring_static`；展开/折叠、选中、危险与状态信息不依赖动画即可理解；不新增持续高开销动画。
- **窄宽/侧栏尺寸**：官方侧栏宽度拖拽/折叠/hover peek 不变；默认 240pt、136–640pt；窄窗口走官方 `NavSurface::Narrow` 不强制塞入 Registry；标准宽度恢复 Registry 列表；行尾部按钮固定 22pt，标题在任意宽度 `truncate_fade`，无溢出/重叠/遮挡。

### 9. 早期真实宿主持久化关口（REG-03/11，界面可见验收；不计入 Story/构建证据）

- **环境**：隔离 `RUNE_DIRS_ROOT` 临时根目录 + 中性目录（如 `D:/work/alpha`、`/work/alpha`）；native 使用真实 SQLite（`<data>/opencode.sqlite`，`state` 表 `(name,key)`）并**完整退出重启**；Web 使用 `localStorage` 并在 reload（或 `pagehide`/`visibilitychange` flush）后观察。
- **场景**：预置已存在的 Registry 文档在冷启动不被覆盖（`Waiting → Booted → BootedDirty → Ready`，早期读取不写回默认文档）；登记（含自动展开）/重命名/移除/恢复/排序/折叠（`expanded` 仅 true 键；collapse 删除 key）/滚动位置跨重启/重载保持；无变化操作（重复 Add 可见目录、未变化 Rename、重复 Remove、非法路径、相同滚动/折叠）不产生存储写；本地 scope 与一个不同非本地 server scope（不以两个 local 侧车替代）各自文档隔离（行/标题/顺序/折叠/滚动不共享、无跨 scope 写入）；滚动验收准备足够中性临时目录使列表真实可滚动；native 写延迟约 2s，需等待写完成并完整退出再比较 `updated_at`/`value`；Web 依赖 `pagehide`/`visibilitychange` flush。
- **证据纪律**：真实宿主观察单独记录，不得用 Story/fixture 或构建/检查结果替代；若本机环境无法执行某真实宿主项，明确记为 pending 而非假设通过；Story 只作模型/Story 证据。
- **观察映射**：界面层记录对应现象——行出现/消失、标题更新、顺序变化、折叠 chevron/内容、滚动位置、Toast 不出现于无变化操作、无半更新 UI；不把存储字段当 UI 唯一证据，二者分开记录。

---

## UI Considerations

Applicable state considerations resolved: 20 covered, 4 backstop, 0 unresolved.

| Category | Element(s) | Status | Resolution / Reason |
|----------|------------|--------|---------------------|
| empty | Registry 列表（无可见行、无打开标签） | ✅ covered | 仅渲染 `registry-empty`：`rune.registry.empty.title`/`description` + `Add local folder`（Neutral）按钮（`py 28/px 12/gap 8` 居中）；不自动创建 workspace、不显示 `Ungrouped`/兜底分组、不重复显示底部添加入口。 |
| zero-one-many | Registry 列表 + A-1 strip 共存 | ✅ covered | 无可见行但有打开标签时 strip 与空态同时显示；有可见行时顺序 strip（若有）→ 工作区行（展开时紧随会话行/无会话空行）→ 底部 Add 行；无打开标签时 strip 整段不渲染；一行或多行间距/层级稳定；同仓库不同目录各占一行。 |
| populated | 工作区行、会话行、open-tab 行 | ✅ covered | 行只来自当前 scope 可见 Registry 记录（`order` 升序、稳定 tie-breaker）与当前活跃 server 打开标签；展开/当前/选中用 `p.pressed`；会话行显示状态槽/标题/时间或 `No sessions yet`；无幽灵项、无重复 UID 导航项。 |
| fold / expand | 工作区行折叠与展开 | ✅ covered | 默认折叠；`expanded` 唯一驱动 `aria-expanded`、chevron 旋转与子行显隐；展开写 true、折叠删除 key（不存 false）；Add/恢复自动展开并持久化；移除清自身 key（孤立 key 不动）；无变化不写；键盘 Enter/Space 可切换。 |
| no-session row | 展开行的空会话态 | ✅ covered | 渲染 `h 24/pl 30/pr 8` 的 `rune.registry.noSessions`（`UI_SMALL` 12/440 `p.faint`，`Direction::Auto`），无点击/焦点幽灵项，不引入占位计数。 |
| drag / reorder | 拖拽状态与反馈 | ✅ covered | `Idle→Pressed→Lifted→Dropped/Idle` 显式状态机；主指针无修饰起拖、4pt 阈值、单行不可拖；Lifted `.raise()`+`offset` 跟随、跨越行 31pt 让位；取消恢复不写；释放仅对可见行写 `order=index` 一次；Dropped 吞掉尾随点击防误折叠；行内按钮不触发拖拽；失败无半更新。 |
| menu states | 工作区更多菜单 | ✅ covered | 更多按钮点击 / 行右键 contextmenu / `Shift+F10` 打开；`min_width 160`、`Rename`（EDIT weak）+ `Remove workspace`（OUTLINE_TRASH weak，danger）；官方 popup 键盘/焦点/外部点击/Escape；危险项有文本标签；切换 server/离开模式清理。 |
| rename dialog states | Rename 对话框 | ✅ covered | `role=dialog` + `DialogSize::Normal` + `Fit::Content`；预填并全选；trim 空禁用 Save（`not_allowed`+disabled）；未变化/空不写；Enter 提交有效值；Escape/取消/外部点击无副作用；重复标题允许；保存后行即时更新；关闭/切换 server 清理输入并恢复焦点。 |
| remove confirm states | Remove 确认对话框 | ✅ covered | `role=alertdialog` + `described_by`；默认焦点 Cancel（`autofocus`）；说明仅侧栏移除且可恢复；危险按钮 `danger_surface`；Escape/取消/外部无操作；确认立即隐藏行并按锁定 ADR 单次写入；重复移除/非法路径/无匹配 no-op；移除后官方搜索/Inbox/深链接仍可达；再次 Add 恢复原记录。 |
| add folder states | 添加入口与 picker 结果 | ✅ covered | 空态按钮与底部添加行均调官方 picker（标题 `addFolder.pickerTitle`）；取消 no-op；空/空白/相对路径静默拒绝；可见重复目录静默复用不写；已移除目录恢复原标题/顺序/createdAt 并自动展开；新目录 `order=max+1`、默认标题含根/盘符/UNC 回退、与展开同批一次写入；不注册官方项目、不创建会话；picker 失败走官方非阻塞反馈。 |
| loading / hydration | 水合门（Waiting/Booted/BootedDirty/Ready） | ✅ covered | 不新增骨架/阻塞 spinner：未就绪按默认空文档显示空态；操作/选择被拒绝并弹 `notReady` Toast；BootedDirty 在 Ready 后补写一次不覆盖早期编辑；仅 Ready 且 `persists()` 写入；fixture/Story 不写真实存储；Custom sidebar 关闭时零读写；冷启动不覆盖已有文档。 |
| error / failure | 操作失败、picker 失败、打开失败、损坏输入 | ✅ covered | 非阻塞 Toast（notReady 或官方 `rune.status.folderPickerFailed`/open 失败反馈）；无阻塞错误对话框；不留半更新 UI；存储读按 REG-04 容错、绝不静默删除记录；畸形路径/标题/滚动不 panic；不承诺检测/回滚不可观测异步磁盘写失败；失败可重试。 |
| partial / damaged | 损坏文档字段与未知值 | ✅ covered | `entries` 逐条丢弃无效保留有效；非法 `scrollTop` 回退默认；损坏 `expanded` 逐项/整体回退空映射且不影响 `entries`/`scrollTop`；缺失 `expanded` 默认折叠且保留行与滚动。 |
| overflow / scroll | 列表滚动、长列表、滚动持久化 | ✅ covered | 唯一纵向 `opencode_ui::scroller`（overlay 4pt 滑块，hover `border_strong`），`pb 10`；无横向滚动；rAF 合并 ≤1 write/frame；仅真实变化且 Ready 时写；恢复仅 `scrollTop==0` 且瞬时，用户已滚动则放弃恢复；gutter 出现/消失纳入 region stamp；无额外轮询。 |
| long-text | 本地标题、菜单标题、对话框说明、空态说明 | ✅ covered | 行/标签标题 `Direction::Auto` + `truncate_fade()`（`grow/shrink/min_w(0)`），尾部 22pt 按钮/状态/时间不被挤压；空标题回退 `default_title` 或官方 `command.session.new`/`rune.session.untitled`；对话框说明自动换行；菜单 `min_width 160`；无正文裁切/基线错位。 |
| scope isolation / stale | server 切换、旧 scope 迟到回调、并发重复操作 | ✅ covered | 每 scope 独立文档与视图状态（行/标题/顺序/折叠/滚动不共享）；切换重建/加载并关闭菜单/对话框、清未提交输入、重置拖拽、清 pending picks/scroll sink；所有异步回调按 scope/generation 丢弃，绝不写新 scope；快速重复操作不产生陈旧写；离开模式清空全部交互 artifact。 |
| keyboard & focus / a11y | 行、按钮、菜单、对话框、状态 | ✅ covered | 行/按钮 `role=button` + `label` + `press_on_return` + `focus_inset` 2pt `border_focus`；Up/Down/Home/End 焦点移动并滚动可见，Enter/Space 激活，Shift+F10/右键开菜单，Tab 可达行内按钮/添加行；对话框捕获/恢复焦点、Remove 默认 Cancel；状态图标 `a11y_hidden` 由名称/描述承载；颜色非唯一载体。 |
| touch / no-hover | 行内快捷新建/更多按钮 | ✅ covered | 按钮始终渲染并保持低强调可见（`p.icon_faint`，无 hover 也能看见/点击），hover/键盘聚焦时经 `group_color(p.icon)` 加强；固定 `22×22` 不造成行宽/文字位置跳动。 |
| narrow-width / sidebar resize | 侧栏 136–640pt、窄窗口路径 | 🧪 backstop | 行尾按钮固定 22pt、标题 `truncate_fade` 不溢出；`s.narrow()` 仍走官方 `Narrow` 路径、标准宽度恢复 Registry 列表；需在标准/窄宽度及侧栏缩至最小/最大时观察无截断/遮挡/跳动。 |
| theme / high-contrast | 全部表面与控件 | 🧪 backstop | 实现只用 `Pal`/`kit` 语义 token（无 hex）；亮/暗、`p.forced`/高对比度、可读性主题按既有解析生效；选中/危险/状态/焦点均有非颜色载体；需在亮/暗/高对比度下观察焦点、对比与层叠无遮挡。 |
| RTL / LTR | 行、菜单、对话框、chevron、路径隔离 | 🧪 backstop | 标题/内容 `Direction::Auto`；chevron `mirror_in_rtl()`，其他图标不镜像；leading/trailing 与缩进用逻辑 start/end；路径类字符串 LTR 隔离；需在 RTL 下观察行截断、尾部按钮位置、菜单/对话框布局、键盘焦点顺序与拖拽反馈正确。 |
| reduced-motion | hover/press、拖拽、对话框、滚动恢复、working 环 | ✅ covered | hover/press 即时；拖拽位置即时；对话框过渡退化为短淡入/瞬时；滚动恢复 `scroll_to_instant_f64` 瞬时；working 状态用 `activity_ring_static`；所有状态无需动画可辨识。 |
| early real-host gate | native SQLite 重启、Web localStorage 重载、双 scope 隔离 | 🧪 backstop | 真实宿主人工观察项（隔离 `RUNE_DIRS_ROOT`、中性目录、native 完整退出重启、Web flush+reload、local+非本地 scope、无变化不写、冷启动不覆盖已有文档）；须单独记录 real-host 证据，不可用 Story/build 替代；无法执行时标 pending。 |

<!-- Status vocabulary:
     ✅ covered   → a plain truth string lifted into must_haves.truths
     🧪 backstop  → a flat scalar { statement, verification: backstop }; at verify time, no explicit
                    evidence → insufficient_spec → human_needed (never a silent pass)
     ⚠ unresolved → an explicit planner assumption (surfaced, never silently dropped) -->

---

## Registry Safety

Registry = none。本阶段不初始化 shadcn（无 `components.json`、无 Tailwind/PostCSS 配置），也不声明任何第三方 registry/block；只使用仓库内 `opencode-ui`/`rune`/`rune-kit` 既有原语与本地 `opencode-feature-workspace-registry` 代码。Registry vetting gate 不适用。

| Registry | Blocks Used | Safety Gate |
|----------|-------------|-------------|
| shadcn official | none | not applicable — 非 shadcn 项目，Tool = none |
| third-party | none | not applicable — 未声明第三方 block，无需 `shadcn view` 审查 |

---

## Checker Sign-Off

- [x] Dimension 1 Copywriting: PASS
- [x] Dimension 2 Visuals: PASS
- [x] Dimension 3 Color: PASS
- [x] Dimension 4 Typography: PASS
- [x] Dimension 5 Spacing: PASS
- [x] Dimension 6 Registry Safety: PASS
- [x] Dimension 7 Inventory Provenance: PASS

**Approval:** approved 2026-12-27
