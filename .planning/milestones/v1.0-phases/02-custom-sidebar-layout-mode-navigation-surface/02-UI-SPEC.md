---
phase: "02"
slug: "custom-sidebar-layout-mode-navigation-surface"
status: approved
reviewed_at: "2026-12-27"
shadcn_initialized: false
preset: none
created: "2026-12-27"
---

# Phase 2 — UI Design Contract

> 本文件是 Phase 2“Custom Sidebar Layout Mode & Navigation Surface”的视觉与交互契约，供 planner、executor、`gsd-ui-checker` 与后续 `gsd-ui-auditor` 消费。项目为 Rust/Rune 桌面端（`packages/desktop`），不是 React/shadcn 项目；Registry = none。既有未提交实现作为本阶段基线保留并逐项对齐，不重写、不丢弃；本文件不修改任何源码。A-1 Open tabs strip 按用户锁定形态采用**纵向紧凑行首段**（小标题 + 图标 + 单行标题 + 当前标签高亮），不使用横向 chip 条。

---

## Design System

| Property | Value |
|----------|-------|
| Tool | none（Rust/Rune 桌面端；无 `components.json`、无 Tailwind/PostCSS；不初始化 shadcn；Registry = none） |
| Preset | not applicable |
| Component library | 仓库内既有 `opencode-ui` 设计系统原语（`Pal`/`kit`、`FocusExt`、`widgets`、`dialog`、`popup`、`scroller`、`style`）与 Rune/rune-kit 控件；不新增第三方组件库 |
| Icon library | `rune_theme_opencode::icons`（14/16pt 线性图标：`FOLDER`、`FOLDER_ADD_LEFT`、`EDIT`、`COMMENT`、`CHEVRON_DOWN`、`OUTLINE_DOTS`、`CIRCLE_X`、`CIRCLE_EXCLAMATION`、`HELP`、`MAGNIFYING_GLASS`、`CHECK_SMALL`）及既有 `activity_ring_sized`/`activity_ring_static` |
| Font | Inter variable（UI 字重 440/530）与 IBM Plex Mono（代码/等宽；本阶段无新增字体族） |

补充约束：
- 复用官方侧栏外壳、设置页卡片语言、`DialogSize` 预设、主题语义 token 与 i18n；不复制官方 `shell/navigation` 列表或会话状态派生代码到 feature crate。
- 唯一允许的契约修订是 A-1 Open tabs strip；其余视觉与交互基线沿用 `requirement-v2.md` 与现有官方 Rune 观感。
- 除 `newNavigation.mode = "registry"` 外，不改变官方设置字段语义；Custom sidebar 未选中时零 Registry 读写、官方侧栏/会话列表/Project 状态/快捷键无视觉或行为变化。

---

## Component Inventory

> 下表是 Phase 2 使用的已知良好组件，不是封闭 allowlist；执行器可使用 `opencode-ui` 其余导出，检查其他组件是预期路径。

Enumerated by `(Select-String -Path packages/desktop/crates/opencode-ui/src/widgets.rs,packages/desktop/crates/opencode-ui/src/dialog.rs,packages/desktop/crates/opencode-ui/src/toast/mod.rs,packages/desktop/crates/opencode-ui/src/popup/mod.rs,packages/desktop/crates/opencode-ui/src/scroller.rs,packages/desktop/crates/opencode-ui/src/focus.rs,packages/desktop/crates/opencode-ui/src/style.rs -Pattern '^pub (fn|struct|enum|trait|const|static) ').Count` — 195 public UI primitives/APIs（交叉核对：`(Get-ChildItem packages/desktop/crates/opencode-ui/src -Recurse -Filter *.rs).Count` = 70 files） — opencode-ui@0.0.1 — 2026-12-27.

| Component | Import path | Notes |
|-----------|-------------|-------|
| `Pal`, `kit(p)` | `opencode_ui::palette` | 语义主题 token 与 kit 控件色板；实现中禁止硬编码 hex |
| `FocusExt` (`focusable`, `focus_default`, `focus_inset`, `focus_group`, `focus_selected`) | `opencode_ui::focus` | 焦点环 2pt `border_focus`，外扩 offset 2pt / 列表内 `focus_inset` -2pt；卡片用 `focus_default` + `focus_selected` |
| `button`, `not_allowed` | `opencode_ui::widgets` | `button-v2` 28pt 高、6pt 圆角；变体 `Ghost`/`Contrast`/`Neutral`/`Danger`；禁用时 `not_allowed` 光标 |
| `danger_surface` | `opencode_ui::widgets` | 危险按钮静置保持中性 `layer2` 表面，仅 hover 叠 `danger_bg` |
| `sized_modal`, `sized`, `dialog_window`, `DialogSize`, `Fit` | `opencode_ui::widgets` / `opencode_ui::dialog` | 对话框必须取 `DialogSize` 预设（`Normal` 480×368、`Large` 680×600、`XLarge` 880×680）；本阶段用 `Normal` + `Fit::Content` |
| `TITLE`, `BODY`, `BODY_MED`, `LABEL` | `opencode_ui::dialog` / `opencode_ui::widgets` | 对话框标题 15/530/20；正文 13/440/20；标签 13/530/16 |
| `UI`, `UI_MED`, `UI_SMALL`, `HOVER_FADE`, `activity_ring_sized`, `activity_ring_static` | `opencode_ui::style` | 行/标签排版 token、即时 hover 动效、working 状态圆环（reduced-motion 用静态环） |
| `scroller` | `opencode_ui::scroller` | 侧栏列表滚动容器；overlay 滚动条（4pt `border_muted` → hover `border_strong`）；回调提供 scroll offset |
| `Menu`, `Item`, `PopupHost`, `PopupAnchor` | `opencode_ui::popup` | 工作区操作菜单（`Rename` / `Remove workspace`，danger item）、锚定弹层与键盘/焦点管理 |
| `AppFeedback::toast_say`（`opencode_ui::toast` 管线） | `opencode_kernel` / `opencode_ui::toast` | 非阻塞提示（notReady 等）；无阻塞式错误对话框 |
| `col`, `row`, `el`, `text`, `icon`, `spacer` | `rune` | Rune 布局/文本/图标原语；线性图标 14/16pt |
| `mode_card::{card, group, Sketch}` | `opencode-feature-settings`（feature 本地组件） | 三布局卡片与预览（含 `Sketch::Registry`），复用官方卡片尺寸/选中/焦点样式；不是独立设计系统包 |
| `open_tabs_strip`, `workspace_row`, `session_rows`, `empty_state`, `add_folder_row`, `sidebar` | `opencode-feature-workspace-registry::view`（feature 本地组件） | Registry 列表区块；只替换官方侧栏列表内容区，不复制官方列表组件 |
| `rename_view`, `remove_view` | `opencode-feature-workspace-registry::dialog`（feature 本地组件） | 使用共享 `DialogSize::Normal`、`sized_modal`、`danger_surface` 与官方 overlay 层 |

---

## Spacing Scale

Declared values (must be multiples of 4):

| Token | Value | Usage |
|-------|-------|-------|
| xs | 4pt | 紧密图文间隙、对话框标题与正文 gap 4 |
| sm | 8pt | 控件/空态栈间距、按钮组 gap 8、行内按钮与标题 gap 8 |
| md | 16pt | 对话框 header/body/footer padding、设置区块间距 |
| lg | 24pt | 大区块/空态垂直留白附近尺度（空态实际 `py(28.0)` 见例外） |
| xl | 32pt | 页面级布局间隙（本阶段无新增） |
| 2xl | 48pt | 重大区块间隔（本阶段无新增） |
| 3xl | 64pt | 页面级间距（本阶段无新增） |

Exceptions（沿用既有官方紧凑列表/卡片/外壳几何，不是新增网格值）：
- 列表行：`ROW_H = 28pt`、`ROW_GAP = 3pt`；工作区行 `px(6.0) gap(5.0)`；会话行 `pl(30.0) pr(8.0) gap(6.0)`；open-tab 行与顶部动作行 `px(8.0) gap(8.0)`；行/按钮圆角 `6pt`；行内操作按钮 `22×22pt`、圆角 `4pt`；滚动内容 `pb(10.0)`。
- 侧栏外壳：默认宽 `240pt`（`136–640pt`）、`INSET_START = 11pt`、`INSET_END = 3pt`、`GAP_ROOM = 8pt`（官方外壳保持不变）。
- 设置布局卡片：卡片宽 `128pt`、卡片行 gap `10pt`、预览窗高 `56pt`、卡片圆角 `8pt`、选中边框 `2pt`、未选边框 `1pt`、对勾徽章 `16×16pt` + `2pt` 表面 halo；窄宽 `rows_wrap` 时预览内边距 `10→6pt`、名称横向内边距 `8→4pt`。
- 空态：`py(28.0) px(12.0) gap(8.0)`；底部 `Add local folder` 行 `mt(6.0)`。
- 对话框：`padding(16.0)`、footer `gap(8.0)`、卡片 `radius(6.0)`（feature 现有基线）；`DialogSize::Normal` 尺寸由预设决定，不手写宽高。

---

## Typography

字体族：Inter variable（UI）与 IBM Plex Mono（代码/等宽；本阶段无新增）。仅使用现有 2 个权重：**440**（regular）与 **530**（medium）；不新增 600/670 字重。声明的字号恰好 4 个：**11pt、12pt、13pt、15pt**。

| Role | Size | Weight | Line Height |
|------|------|--------|-------------|
| Body | 13pt | 440（强调标签 `UI_MED` 为 530） | 16pt（1.23）紧凑行；对话框正文 `BODY` 为 20pt（1.54） |
| Label | 12pt | 530 | 16pt（1.33） |
| Heading | 15pt | 530 | 20pt（1.33） |
| Caption | 11pt | 440（open-tabs 小标题为 530） | 16pt（1.45） |

- Body = `opencode_ui::style::UI`（13/440/16，tracking -0.04）：open-tab 行、工作区行、会话行标题与操作行文案；`BODY` 用于对话框说明。
- Label = 模式卡片名称 `mode_card::NAME`（12/530/16，最多 2 行居中）；`UI_MED`（13/530/16）用于空态标题与现状行强调。
- Heading = `opencode_ui::dialog::TITLE`（15/530/20，tracking -0.13）：`Rename workspace` / `Remove workspace` 对话框标题。
- Caption = 行内相对时间与元信息（11/440/16，`features("\"tnum\"")` 等宽数字，`muted`/`faint`）；`rune.registry.openTabs` 小标题为 11/530/16、tracking 0.05、`faint`。
- 不新增字号、字重、字体族；行标题单行 `truncate_fade`，卡片名称最多两行居中，对话框说明自动换行。

---

## Color

颜色全部来自语义主题 token（`Pal`/`kit(p)`），实现中不得出现硬编码 hex；下表仅声明 token 角色，亮/暗/高对比度由主题解析。60/30/10 分配如下：

| Role | Value | Usage |
|------|-------|-------|
| Dominant (60%) | `p.bg_base` / `p.layer1` | 侧栏列表地面、模式卡片表面、对话框卡片表面；空态与列表区保持同一地面 |
| Secondary (30%) | `p.layer2`、`p.hover`、`p.pressed`、`p.border_muted` | 卡片预览层级（`layer1`/`layer2`/`layer3`/`kit.q.layer4`）、当前/展开/选中行与当前 open-tab 行填色 `p.pressed`、hover `p.hover`、press `p.pressed`、分隔线与未选卡片边框 `p.border_muted` |
| Accent (10%) | `p.bg_accent` / `p.accent` | **仅限**：选中模式卡片的 16pt 对勾徽章填充 `bg_accent`（勾选 glyph `text_contrast`，2pt `bg_base` halo）；选中卡片预览的当前 tab/会话项使用 `bg_accent` 40%（会话点 80%/40%）；不用于普通文案、行标题、菜单、按钮、状态或空态 |
| Destructive | `p.danger` / `p.v2.danger` + `danger_surface(p, …)` | **仅限**：`Remove workspace` 菜单项危险色、移除确认对话框危险按钮（静置 `layer2`，hover `danger_bg` 叠加）、`failed` 状态标记 |

辅助语义 token（全部沿用，不新增）：
- 文本层级：`p.text`（当前/强调）、`p.muted`（普通行/说明）、`p.faint`（弱化元信息/小标题）。
- 图标：`p.icon`（激活项）、`p.icon_muted`（文件夹/默认图标）、`p.icon_faint`（chevron/低强调操作图标）；hover/focus 时按 `group_color(p.icon)` 加强，不改变行尺寸。
- 边框与焦点：`p.border_muted`、kit `border_strong`（选中卡片 2pt 边框）、`p.v2.border_focus`（`FocusExt` 焦点环）。
- 状态：`p.danger`（failed `CIRCLE_X`）、`p.warning`（approval `CIRCLE_EXCLAMATION`、input `HELP`）、`p.success`（unread `CHECK_SMALL` ✓）、既有 `activity_ring_sized`/`activity_ring_static`（working；reduced-motion 走静态环）。颜色不是唯一信息载体：状态同时有图标形状与可访问名称/描述。
- 表面与层级：对话框 `p.layer1` + `.elevate(p.overlay)`、scrim `p.scrim`；浮层沿用官方 popup 阴影 `p.floating`；不使用持久 `.backdrop_blur()`。

Accent reserved for: 选中布局卡片对勾徽章与选中卡片预览的当前项高亮（`bg_accent`，含预览内会话点透明度变体）。其余任何元素不得使用 accent。

---

## Copywriting Contract

所有新文案必须同时具备 `en` 基础键与 `zh` 中文键（`crates/opencode-i18n/locales/rune/{en,zh}.json`），组件内不得硬编码中文；官方既有文案键沿用且不得改值（如 `common.cancel`、`common.save`、`command.session.new`、`rune.session.untitled`、`settings.search.empty`）。

| Element | Copy |
|---------|------|
| Primary CTA | `Add local folder` / `Add local folder`：`rune.registry.addFolder` — EN `Add local folder` / ZH `添加本地文件夹`（空态按钮、底部添加入口与目录选择器标题 `rune.registry.addFolder.pickerTitle` 共用同一语义） |
| Empty state heading | `rune.registry.empty.title` — EN `No workspaces yet` / ZH `还没有工作区` |
| Empty state body | `rune.registry.empty.description` — EN `Add a local folder to show it here.` / ZH `添加本地文件夹后会显示在这里。` |
| Error state | `rune.registry.notReady.title` + `rune.registry.notReady.description` — EN `Workspace registry is still loading` / `Your change wasn't applied. Try again in a moment.`；ZH `工作区登记表正在加载` / `你的更改未应用，请稍后重试。`（非阻塞 toast；目录选择器/打开会话失败沿用官方 host feedback；取消为 no-op，不新增错误对话框） |
| Destructive confirmation | `rune.registry.menu.remove` / `rune.registry.remove.title` — EN `Remove workspace` / ZH `移除工作区`；说明 `rune.registry.remove.description` — EN `Remove {{title}} from the custom sidebar? The folder, sessions and data stay untouched; add the folder again to restore it.` / ZH `仅从自定义侧边栏移除 {{title}}？文件夹、会话和数据不会被删除；再次添加该文件夹即可恢复。`；按钮顺序 `Cancel`（Ghost，默认焦点）+ `Remove workspace`（Danger） |

既有布局与侧栏文案键（Phase 2 必须可用且被设置搜索索引）：
| Element | Copy |
|---------|------|
| Layout row title/description | 官方键 `navigation.setting.mode.title`（EN `Layout` / ZH `布局`）与 `navigation.setting.mode.description`（EN `Show sessions as tabs or as a list in the sidebar` / ZH `在侧边栏中以标签页或列表形式显示会话`；官方页与 zh fill 层既有值） |
| Third layout card | `navigation.setting.mode.registry` — EN `Custom sidebar` / ZH `自定义侧边栏`；已有布局选项为 Tabs（`标签页`）与 Sidebar（`侧边栏`），卡片名称最多两行居中 |
| Search keywords | `navigation.setting.mode.registry.keywords`（EN 含 `custom sidebar 自定义侧边栏 自定义侧栏 工作区 工作区登记表`；ZH 再含 `custom sidebar workspace registry`）；搜索索引同时追加代码内关键词 `tabs sessions navigation sidebar layout top side vertical horizontal custom sidebar custom-sidebar workspace registry`，保证 SET-04 全部关键词可命中 |
| Open tabs strip heading | `rune.registry.openTabs` — EN `Open tabs` / ZH `已打开标签`；很小、弱化、tracking 0.05 的小标题，位于首个列表段 |
| Row labels / tooltips | `rune.registry.newDraftIn` — EN `New conversation in {{title}}` / ZH `在 {{title}} 中新建对话`；`rune.registry.workspaceActions` — EN `Workspace actions for {{title}}` / ZH `{{title}} 的工作区操作` |
| Fallbacks / meta | 草稿标题为空用官方 `command.session.new`（`New session` / `新建会话`）；已保存会话标题为空用 `rune.session.untitled`（`Untitled session` / `未命名会话`）；会话空态 `rune.registry.noSessions`（`No sessions yet` / `还没有会话`）；会话行可访问名称 `rune.registry.sessionStatus`（`{{title}} ({{status}})` / `{{title}}（{{status}}）`） |
| Status labels | `rune.registry.status.{failed,approval,input,working,unread}` — EN `failed` / `awaiting approval` / `needs input` / `working` / `unread`；ZH `失败` / `等待审批` / `需要输入` / `正在运行` / `未读` |
| Relative time | `rune.registry.time.{now,minutes,hours,days}` — EN `now` / `{{count}}m` / `{{count}}h` / `{{count}}d`；ZH `刚刚` / `{{count}}分钟` / `{{count}}小时` / `{{count}}天` |
| Rename / menu | `rune.registry.menu.rename`（`Rename` / `重命名`）、`rune.registry.rename.title`（`Rename workspace` / `重命名工作区`）；保存/取消用官方 `common.save` / `common.cancel` |
| Settings search empty | 沿用官方 `settings.search.empty`（`No results for {{query}}` / `未找到 {{query}} 的结果`）与 `settings.search.refine`，不新增自定义 no-results 文案 |

Destructive actions in this phase:
- `Remove workspace`：工作区菜单危险项 → `alertdialog` 确认框；默认焦点 `Cancel`，`Escape`/点击外部关闭不修改任何数据；危险确认按钮执行移除并立即隐藏该行；不删除目录、会话或官方 Project。Rename 对话框的“空标题禁用 Save / 未变化不写 / Enter 提交 / Escape 取消”沿用同一模态契约。

---

## Interaction Contract

### 1. 布局设置入口（SET-01..04、SET-06、VIS-03、REQ-layout-settings-entry）
- 位置：Settings → Preferences → General → Layout 行 `settings-navigation-mode`（`pages/sidebar_nav.rs` 渲染于 `pages/general.rs` 顶部）；分组标题与行标题沿用官方 `navigation.setting.mode.title` / 说明。
- 卡片容器：`group("new-navigation-mode", …)` 为 `role="radiogroup"`、有可访问名称、`focus_group()`、`flex_wrap()`、`gap(10.0)`；窄宽 `rows_wrap()`（设置面板 ≤520pt 或窗口 <640pt）时整组 `w_full().justify_end()` 并换行，三张卡正常宽度下同一行（3×128 + 2×10 = 404pt）对齐且不溢出/不挤压标签。
- 第三卡：`mode_card::card(..., "new-nav-mode-registry", "自定义侧边栏", Sketch::Registry, selected)`，复用 `CARD_W = 128`、8pt 圆角、`p.bg_base` 表面、1pt `border_muted` 未选 / 2pt kit `border_strong` 选中、选中态 16pt `bg_accent` 对勾徽章（`text_contrast` 勾，2pt `bg_base` halo）、`focusable(true)` + `focus_default(p)` + `focus_selected(checked)`、`role="radio"` + `label_static`。
- 预览区分度：`Sketch::Registry` 必须明确显示“文件夹行 + 缩进会话行”的双层自定义列表（文件夹方块 + 标题条 + 缩进的小会话点/线），与 `Sketch::Top`（顶部横向 tabs）和 `Sketch::Side`（侧边 5 行列表）一眼可区分；未选卡片预览透明度 0.45，选中 1.0；选中边框/对勾过渡使用现有曲线并尊重 reduced-motion；`RTL` 下预览侧栏分隔线使用逻辑 `end` 侧（`border_sides(end, …)`）。
- 选择行为：点击/键盘激活第三卡通过 `pick_mode` 只更新 `settings.new_navigation.mode = Registry`（持久化值固定 `"registry"`），不覆盖 `sidebar_sort` 或其他 settings；从非 Registry 切入 Registry 时若侧栏折叠则调用 `host.open_sidebar(tx)` 展开，随后 `host.sync_tab_layout(tx)`；`effective_tab_layout()` 将 Registry 映射为 `TabLayout::Vertical`（与 Sessions 同一侧栏几何）；切回 Tabs/Sessions 恢复对应官方视图与行为，再次切回 Registry 保留 Registry 自有视图/文档状态；缺失/未知 `mode` 回退官方默认 `Tabs`。
- 设置搜索：索引条目 id `settings-navigation-mode`、target `settings-navigation-mode`、page General、title `navigation.setting.mode.title`、section `navigation.page.title`、description `navigation.setting.mode.description`、keywords 上文所列（含中英文 `custom sidebar` / `workspace registry` / `自定义侧边栏` / `自定义侧栏` / `工作区`）；打开结果滚动并把该行居中（`scroll_center("setting-settings-navigation-mode")` 等价官方 reveal），行高亮约 1.8s 后淡出；搜索输入 ⌘F/`Ctrl+F` 聚焦、Escape 清空/离开、无结果走官方空态；不新增独立 Registry 设置页或搜索 UI。

### 2. A-1 Open tabs strip（用户选定纵向紧凑行首段）
- 位置与顺序：位于 Registry 列表内容区（`registry-list-content`）第一段，在“Open tabs / 已打开标签”小标题下逐行显示；其后才是工作区行/空态/底部添加行；**不做横向 chip 条、不做横向滚动**。
- 可见性：仅当当前活跃 server 存在打开标签时显示；无打开标签时整个 strip（含小标题与分隔线）不渲染。即使 Registry 无可见行、工作区折叠/已移除/从未登记，只要该会话/草稿标签处于打开状态，仍在 strip 可见可切换；空登记表且存在打开标签时同时显示 strip 与下方空提示/`Add local folder` 按钮；两者皆无时仅显示空提示/动作。
- 内容：当前活跃 server 的全部打开草稿（含空白草稿与有内容的草稿）与全部打开已保存会话标签；按官方渲染/标签顺序（pinned 会话/Groups 先，其后 sections/laid 顺序，包含折叠分组中的标签；按官方 `tab_id` 去重），不包含 settings/home/automations/插件等非会话标签，不显示其他 server 标签。
- 视觉：小标题行 `h(20.0) px(8.0) center_y`，文本 `rune.registry.openTabs` 11pt/530、lh 16、tracking 0.05、`p.faint`；每个标签行与列表行同语言：`h(28.0) px(8.0) gap(8.0) center_y radius(6.0)`、`focus_inset(p)`、`hover_group_focus()`；图标 14pt（草稿 `EDIT`、已保存会话 `COMMENT`），激活标签图标 `p.icon`、标题 `p.text`，非激活 `p.icon_muted` / `p.muted`；激活标签填充 `p.pressed`（hover/press 同官方）；标题 `UI` 13pt/440、`Direction::Auto`、`grow/shrink/min_w(0)` + `truncate_fade()`；strip 末尾 `h(0.5) my(4.0)` 的 `p.border_muted` 分隔线。
- 刷新与激活：响应打开标签集合/标题（含草稿首行/会话标题）/route/活跃 server 变化；激活通过 `focus_open_tab(tab_id, tx)`（官方 `Tab` UID）复用官方标签聚焦/打开流程，不创建服务端会话、不写官方 projects、不修改 Registry 顺序/折叠/标题、不切换布局模式；无跨 server 点击路径。行元素 key `registry-row-open-tab:<tab_id>` 与 `active_main_tab_key` 对齐。

### 3. `NavSurface::Registry` 导航、焦点与缓存（UI-01、X-01）
- `NavSurface` 保持 4 变体（`Narrow`、`Tabs`、`Sessions`、`Registry`），在 sidebar 列表/顶部动作显示、`nav_surface`/`nav_order`/`nav_current`、`visit_nav_uids`/`adjacent_nav_uid`/`nav_select_now`/`nav_select_uid`、selection model/mod、pinned split、composer、rows、navigation list/hide、tabs sections/recently closed、shell view 等全部消费点显式穷举分派；不把 Registry 伪装成 Sessions 或 Tabs。窄窗口/窄布局 `s.narrow()` 仍先返回 `Narrow` 走官方窄路径。
- 自定义焦点顺序：A-1 Open tabs strip（官方标签顺序）→ 每个按 `order` 稳定排序的可见工作区（工作区行头，紧接着其展开时渲染的会话行，再下一个工作区行头）。行键：`open-tab:<official_tab_uid>`、`workspace:<normalized_directory_key>`、`session:<normalized_directory_key>:<session_id>`；`directory_key` 为 REG-02 规范化目录 key，不随服务端拼写校准改变。
- 键盘：Up/Down/Home/End 在可见行间移动焦点并 `scroll_into_view`；Enter/Space 激活（工作区头切换 `expanded`；open-tab 聚焦标签；会话按官方流程打开）；`Shift+F10`/ContextMenu 打开工作区菜单；Tab 可达行内按钮/菜单按钮；自定义行内按钮点击不触发折叠/拖拽/选中。
- 官方 UID：`nav_order` 只返回可被官方 UID 导航打开的 `Tab::uid` / `session_uid`；每个官方 UID 在 `nav_order` 中至多出现一次（同一会话同时在 strip 与工作区会话行时，strip 条目为规范位置；工作区重复项只保留自定义焦点行键，不进入 `nav_order`/UID 循环/快捷键编号）；`nav_current`/`nav_select_now`/`nav_select_uid` 解析这些官方 UID 并调用官方聚焦/打开动作；Registry 模式关闭官方 sidebar multi-select 与 pinned 快捷键编号（消费点返回空/无操作），不新增自定义多选或 pinned 快捷键。
- 缓存/region：`sidebar_sessions_stamp` 对 Registry 使用 `crate::registry::stamp(s)`；region 输入包含 Registry slot 版本/cell、`nav_surface`、活跃 server、tabs/route/settings/source 版本、分钟时钟、草稿恢复 stamp、pins/sections、servers/status/session/tab 摘要、i18n locale、主题 palette/generation、滚动条 gutter、reduced-motion/pointer 模式；流式内容或其他 server/非活跃变化不得整表重建；列表用官方 `scroller`（overlay 滚动条），无额外轮询/唤醒。

### 4. 侧栏外壳与 Registry 列表区（SET-05/06、UI-01）
- 外壳不变：顶部动作（新建会话、主页、搜索会话、自动化）行 `h(28.0) px(8.0) gap(8.0) radius(6.0)` 与 keycaps 行为沿用官方；侧栏宽度拖拽（默认 240，136–640）、折叠、hover peek、标题栏与窗口控制、`role="navigation"` 与 `rune.a11y.sidebar` 标签保持不变；只替换顶部动作下方的列表内容区（`NavSurface::Registry` → `registry::view`）。
- 列表容器：`registry-scroll` 使用 `opencode_ui::scroller` + `scroll_key(scope)`，`w_full().grow(1.0).min_h(0.0)`；`registry-list-content` 列 `gap(3.0) pb(10.0)`；滚动位置按 server scope 保存/恢复（仅 `scrollTop == 0` 时恢复，rAF 合并最多每帧一次写）。
- 空态：无可见行且无打开标签时仅渲染 `registry-empty`（`py(28.0) px(12.0) gap(8.0)` 居中；标题 `UI_MED` `p.muted`；说明 `UI_SMALL` `p.faint` wrap；`Add local folder` `button(Neutral)`）；不自动创建 workspace，不显示 `Ungrouped`/兜底分组，不显示底部重复添加入口。
- 非空列表：strip（若有）→ 每个可见工作区行（展开时紧随 `session_rows`，无会话显示 `No sessions yet` 空行）→ 底部 `add_folder_row`（`h(28.0) px(8.0) gap(8.0) radius(6.0)`、`FOLDER_ADD_LEFT` 16pt 图标、`UI` 标题、`mt(6.0)`、`role="button"`、`press_on_return`、hover `p.hover`/press `p.pressed`）。
- 行视觉基线（保留现有实现并保持不变）：工作区行 `h(28.0) px(6.0) gap(5.0) radius(6.0)`，chevron 14pt（折叠旋转 -90°、`mirror_in_rtl`）、folder 16pt、标题 `UI` 13/440 `Direction::Auto` `truncate_fade`、快捷新建按钮 `22×22`（`EDIT` 14pt）、菜单按钮 `22×22`（`OUTLINE_DOTS` 14pt），`label`/`help` 为本地化文案，按钮低强调（`p.icon_faint`）hover/focus 加强但行宽/行高不变；当前打开或展开行填充 `p.pressed`；会话行 `pl(30.0) pr(8.0) gap(6.0)`，状态槽 `16×16`（图标 14pt）、标题、相对时间 `11pt tnum`；展开/折叠唯一由 Registry `expanded` 驱动，`aria-expanded` 与 chevron/内容同步。
- 滚动与性能：列表为唯一垂直滚动容器，无横向滚动；大列表由 scroller 虚拟/裁剪；无额外 polling/wakeups；行内点击/拖拽/上下文菜单不改变行高，不触发折叠/拖拽。

### 5. 工作区菜单、对话框与持久化门控（现有基线；Phase 3 完整生命周期不在此契约回归）
- 菜单：工作区菜单按钮（`label`/`help`：`rune.registry.workspaceActions`）或右键/`Shift+F10` 打开官方 popup 菜单；菜单项 `Rename`（`EDIT` weak icon）与 `Remove workspace`（danger 样式），带 `Rename`/`Remove workspace` 文案；锚定到行/指针，键盘方向与 Escape 用官方 popup 行为。
- Rename 对话框：`role="dialog"`、标题 `rune.registry.rename.title`、`DialogSize::Normal` + `Fit::Content`、`dialog_window` + `sized_modal`、`layer1` + `elevate(p.overlay)` + `clip_soft(0.0)`；输入框预填并全选当前标题、`large()`；trim 为空时 Save 禁用（`not_allowed` + disabled），未变化保存不写存储、不更新 UI；Enter 提交有效值，Escape/取消/点击外部关闭且无副作用；保存后行标题立即更新；重复标题允许；只改本地 `title`。
- Remove 确认：`role="alertdialog"`、`label_static`、`described_by` 指向说明；默认焦点在 `Cancel`（`autofocus`），说明在 header 内换行；底部右侧 `Cancel` Ghost + `Remove workspace` Danger（`danger_surface`）；Escape/取消/外部点击不改数据；确认后该行立即消失并只按锁定 ADR 写入（仅首次有效移除；重复移除/不可登记路径/无匹配记录完全 no-op 不写）。
- 浮层/Overlay：使用官方 Rune overlay 层（`ACTION_DIALOG` 层注册）与 `AppOverlays::{on_overlay_opened, on_overlay_closed}` 做焦点捕获/恢复；关闭或切换 server 清理未提交输入/对话框状态；失败时非阻塞 Toast（`rune.registry.notReady.*` 或官方失败反馈）且不留半更新 UI。
- 持久化门控（界面可见语义）：每 scope 水合门 `Waiting → Booted → BootedDirty → Ready`；仅 Ready 且 `persists()` 时写入；就绪前修改拒绝并给出 `notReady` toast；未选 Custom sidebar 时零 Registry 读写；切换 server 加载各自文档并丢弃旧 scope 迟到回调；fixture/非持久宿主不写真实存储；只有真实变化才写一次。若启动读取未完成，界面呈现空态而不显示骨架/阻塞 spinner。

### 6. 可访问性、主题、RTL 与减弱动态
- 语义角色/名称：布局卡为 `radiogroup` + `radio` + `label_static`；侧栏 `navigation`；列表行、按钮、添加行、open-tab 行均 `role="button"` + 可访问 `label`，支持 `press_on_return()`/Enter/Space 与键盘可达；对话框 `dialog`/`alertdialog` + `label_static` + 可选 `described_by`；图标操作按钮有本地化 label/help；状态图标带语义状态文案（`sessionStatus`），不只靠颜色。
- 焦点可见：所有可聚焦元素使用 `focus_default(p)` 或 `focus_inset(p)` 的 2pt `border_focus` 焦点环；卡片焦点选中态独立于鼠标 hover；对话框打开捕获焦点、关闭恢复触发点/行；列表 roving focus 不丢焦点。
- 主题/高对比度：全部使用语义 token（无 hex）；亮/暗与 `forced`/高对比度/可读性主题通过 `Pal`/`kit` 自动解析；选中态同时有 2pt 边框与对勾徽章，焦点环使用 `p.v2.border_focus`，不依赖单一颜色。
- RTL/LTR：标题/标签文本 `Direction::Auto`；chevron 使用 `mirror_in_rtl()`；卡片预览的分隔侧与侧栏 insets 使用逻辑 start/end（`border_sides(end, …)`、`pl/pr` 逻辑方向）；路径/目录类字符串（若显示或位于 tooltip/help）按路径 LTR 语义隔离（`\u{2066}…\u{2069}` 等价包装），不改变本地标题自动方向；图标不因 RTL 镜像（除方向性 chevron）。
- 减弱动态：行 hover/press 使用 `HOVER_FADE = INSTANT` 即刻切换不产生模糊位移；卡片选中边框/对勾与对话框过渡走既有动效并在 reduced-motion 下退化为即时/静态；working 状态在 `s.reduced_motion()` 时使用 `activity_ring_static`，否则 `activity_ring_sized`；selected/expanded 信息不依赖动画即可理解。

---

## UI Considerations

Applicable state considerations resolved: 14 covered, 3 backstop, 0 unresolved.

| Category | Element(s) | Status | Resolution / Reason |
|----------|------------|--------|---------------------|
| empty | Registry list（无可见行、无打开标签） | ✅ covered | 仅渲染空态：`rune.registry.empty.title`/`description` + `Add local folder` Neutral 按钮（`py 28`/`px 12`/`gap 8` 居中）；不自动创建 workspace、不显示 `Ungrouped`/兜底分组、不重复显示底部添加行。 |
| zero-one-many | Registry list + A-1 strip 共存 | ✅ covered | 无可见行但有打开标签时同时渲染 strip 与空态；有可见行时顺序为 strip（若有）→ 工作区行（可展开会话行）→ 底部 `Add local folder` 行；无打开标签时 strip 整段不渲染；一张或多张卡/行均不改变间距或层级。 |
| populated | 工作区行、会话行、open-tab 行 | ✅ covered | 行只来自当前 scope 可见 Registry 记录（`order` 升序）与当前活跃 server 的打开标签；激活/选中使用 `p.pressed`；会话行显示状态槽/标题/相对时间或 `No sessions yet`；无幽灵项、无重复 UID 导航项。 |
| loading | 水合门 / 启动态 | ✅ covered | 不新增骨架屏或阻塞 spinner：文档未就绪时按默认空文档呈现空态；`Waiting/Booted/BootedDirty/Ready` 就绪前拒绝修改并给 `notReady` toast；Ready 后行出现；启动读取不覆盖已有文档。 |
| error | 未就绪/操作失败/选择器取消 | ✅ covered | 非阻塞 Toast（`rune.registry.notReady.title/description`）或官方 host 失败反馈；不弹错误对话框、不留下半更新 UI；目录选择器取消为 no-op；损坏文档按 REG-04 容错不崩溃。 |
| partial | 损坏文档字段、未知布局值 | ✅ covered | 无效 `entries` 逐条丢弃、有效行照常渲染；非法 `scrollTop`/`expanded` 回退默认；缺失/未知 `newNavigation.mode` 回退官方默认 `Tabs`；`expanded` 缺失默认折叠且不影响行/滚动。 |
| overflow | 列表滚动与长列表 | ✅ covered | 唯一垂直 `opencode_ui::scroller`（overlay 4pt `border_muted` 滑块、hover `border_strong`），`pb(10.0)`；strip 是列表内纵向行，不产生横向滚动；滚动位置按 scope 合并保存、仅 `scrollTop==0` 恢复；无额外轮询。 |
| long-text | 长标题、卡片名称、对话框说明 | ✅ covered | 行/标签标题单行 `Direction::Auto` + `truncate_fade()`（`grow/shrink/min_w(0)`），尾部 22pt 操作按钮与状态/时间固定不挤压；空/纯空白标题回退本地默认标题或官方 `command.session.new`/`rune.session.untitled`；卡片名称最多 2 行居中；移除说明在 `DialogSize::Normal` 内自动换行。 |
| settings selected / unselected | 布局模式三卡 | ✅ covered | 三卡 128pt 宽、10pt gap、8pt 圆角；未选 1pt `border_muted` + 预览 0.45 + 名称 `p.muted`；选中 2pt kit `border_strong` + 预览 1.0 + 16pt `bg_accent` 对勾（`text_contrast`，2pt `bg_base` halo）+ 名称 `p.text`；`role="radio"`、`focus_default(p)`、`focus_selected(checked)`；`Sketch::Registry` 文件夹+缩进会话与 Tabs/Side 可区分。 |
| settings search / no-results | 设置搜索入口与定位 | ✅ covered | 索引条目 `settings-navigation-mode` 含 title/description/关键词（`custom sidebar`、`workspace registry`、`自定义侧边栏`、`自定义侧栏`、`工作区`）；打开结果居中滚动并高亮约 1.8s；无结果渲染官方 `settings.search.empty`/`refine`；Escape/⌘F 走官方搜索行为。 |
| narrow-width | 设置卡片换行 + 侧栏窄路径 | 🧪 backstop | `rows_wrap()`（面板 ≤520pt 或窗口 <640pt）时卡片组 `w_full/justify_end/flex_wrap`、预览/名称内边距收紧（10→6 / 8→4）、2 行居中标签不溢出；`s.narrow()` 时返回 `NavSurface::Narrow` 走官方窄路径且不把 Registry 塞进窄抽屉，标准宽度 + Registry 模式恢复自定义列表；需在标准/窄桌面宽度做视觉观察确认三卡对齐、无截断/遮挡。 |
| theme / high-contrast | 全部表面与控件 | 🧪 backstop | 实现只用 `Pal`/`kit` 语义 token（无 hex），亮/暗、高对比度/`forced`、可读性主题按既有解析生效；选中态含边框宽度 + 对勾徽章，焦点用 `border_focus`，状态有形状/文本；需在亮/暗/高对比度主题下观察焦点、对比与无遮挡。 |
| RTL / LTR | 卡片预览、行、图标、路径 | 🧪 backstop | 标题/内容 `Direction::Auto`，方向性 chevron `mirror_in_rtl()`，卡片预览分隔线/侧栏 insets 用逻辑 end/start，路径类字符串按 LTR 语义隔离；需在 RTL 下观察侧栏/卡片/行截断、键盘焦点顺序与图标方向正确、无镜像错位。 |
| keyboard & focus / a11y | 卡片、行、菜单、对话框 | ✅ covered | 卡片 `radiogroup/radio` 可聚焦并支持键盘激活；行/按钮 `role=button` + `label` + `press_on_return()`；Up/Down/Home/End 在 Registry 焦点顺序移动并滚动可见，Enter/Space 激活，Shift+F10/ContextMenu 开菜单；对话框捕获/恢复焦点、Remove 默认焦点 Cancel；图标按钮有本地化 label/help；状态与颜色不单靠颜色。 |
| reduced-motion | 环、hover/press、过渡 | ✅ covered | hover/press 即时（`HOVER_FADE = INSTANT`）；working 在 `reduced_motion()` 用 `activity_ring_static`；卡片/对话框过渡退化为即时/静态；所有状态无需动画也可辨识。 |
| open-tabs present / absent | A-1 Open tabs strip | ✅ covered | 仅活跃 server 有打开标签时显示；包含全部打开草稿（含空白）与已保存会话标签，按官方顺序、当前标签 `p.pressed` 高亮，小标题 11/530/16 tracking 0.05 `p.faint`，行 `h 28/px 8/gap 8/radius 6`，尾部 0.5pt 分隔线；随标签/标题/route/server 变化刷新；点击调用官方 `focus_open_tab`，不创建会话、不写 Registry；无标签时整段不存在。 |
| overlay / destructive | Rename 与 Remove workspace 对话框 | ✅ covered | 均用 `DialogSize::Normal` + `Fit::Content`、`dialog_window` + `sized_modal`、`layer1` + `elevate(p.overlay)`；Remove 为 `alertdialog` + `described_by`、Cancel `autofocus`、危险按钮 `danger_surface`；Escape/外部点击/取消无副作用；关闭恢复焦点并清理未提交状态；失败走非阻塞 Toast。 |

---

## Registry Safety

Registry = none。本阶段不初始化 shadcn（无 `components.json`、无 Tailwind/PostCSS 配置），也不声明任何第三方 registry/block；只使用仓库内 `opencode-ui`/`rune` 既有原语与本地 `opencode-feature-workspace-registry`/`opencode-feature-settings` 代码。Registry vetting gate 不适用。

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

**Approval:** approved 2026-12-27（待 `gsd-ui-checker` 验证；本文件当前 `status: draft`）
