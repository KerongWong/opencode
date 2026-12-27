---
phase: "04"
slug: "session-projection-status-relative-time"
status: approved
reviewed_at: "2026-12-27"
shadcn_initialized: false
preset: none
created: "2026-12-27"
---

# Phase 4 — UI Design Contract

> 本文件是 Phase 4“Session Projection, Status & Relative Time”的视觉与交互契约，供 planner、executor、`gsd-ui-checker` 与后续 `gsd-ui-auditor` 消费。项目为 Rust/Rune 桌面端（`packages/desktop`），不是 React/shadcn 项目；Registry = none。Phase 2/3 已批准的侧栏外壳、行几何、工作区行、A-1 Open tabs strip、菜单/对话框基线继续有效；本阶段聚焦展开工作区行内的会话行投影（精确目录、根会话、倒序、最多 50 条）、行内状态图标与语义色、相对时间四桶与边界、事件驱动刷新、只读官方状态投影、键盘/焦点/已读清除、主题/高对比度/减弱动态/RTL 以及 Story 边界观察。本文件不修改任何源码。

---

## Design System

| Property | Value |
|----------|-------|
| Tool | none（Rust/Rune 桌面端；无 `components.json`、无 Tailwind/PostCSS；不初始化 shadcn；Registry = none） |
| Preset | not applicable |
| Component library | 仓库内既有 `opencode-ui` 设计系统原语（`Pal`/`kit`、`FocusExt`、`style`、`scroller`、`popup`、`dialog`、`widgets`、`toast`）与 Rune/rune-kit 控件；不新增第三方组件库 |
| Icon library | `rune_theme_opencode::icons`（14pt 线性状态符号：`CIRCLE_X`、`CIRCLE_EXCLAMATION`、`HELP`、`CHECK_SMALL`；行内既有 `CHEVRON_DOWN`、`FOLDER`、`FOLDER_ADD_LEFT`、`EDIT`、`COMMENT`、`OUTLINE_DOTS`）及既有 `activity_ring_sized`/`activity_ring_static` |
| Font | Inter variable（UI 字重 440/530）与 IBM Plex Mono（代码/等宽；本阶段无新增字体族） |

补充约束：
- 复用官方侧栏外壳、行几何、官方状态来源（只读投影）、既有语义 token 与 i18n；不复制官方 `shell/navigation` 列表、会话行、状态派生、模态或路由代码到 feature crate。
- 唯一允许的契约修订仍是 A-1 Open tabs strip；其余视觉与交互基线沿用 `requirement-v2.md`、`docs/designs/workspace-registry-v2-staged-implementation.md` 与现有官方 Rune 观感（VIS-01/02）。
- Custom sidebar 未选中时零 Registry 读写、官方 Tabs/Sessions/Projects 侧栏零视觉或行为变化；Registry 只替换列表内容区，顶部动作与侧栏 chrome 不变。
- 保留 Phase 1–3 已批准基线，本阶段只审计/修复 Phase 4 缺口；不重写 crate、不改动 Phase 1–3 语义（`04-CONTEXT.md`）。
- 已推迟项不属本阶段：UI-05 会话水位线（直接渲染已加载会话上限 50，不做 Show-more/自动抬升）、REG-10 目录可用性探测/不可用态、UI-06 添加后自动打开、`@` 短路径、孤立 `expanded` key 维护。

---

## Component Inventory

> 下表是 Phase 4 使用的已知良好组件，不是封闭 allowlist；执行器可使用 `opencode-ui` 其余导出与 Rune 原语，检查其他组件是预期路径。

Enumerated by `(Select-String -Path packages/desktop/crates/opencode-ui/src/widgets.rs,packages/desktop/crates/opencode-ui/src/dialog.rs,packages/desktop/crates/opencode-ui/src/toast/mod.rs,packages/desktop/crates/opencode-ui/src/popup/mod.rs,packages/desktop/crates/opencode-ui/src/scroller.rs,packages/desktop/crates/opencode-ui/src/focus.rs,packages/desktop/crates/opencode-ui/src/style.rs -Pattern '^pub (fn|struct|enum|trait|const|static) ').Count` — 195 public UI primitives/APIs — opencode-ui@0.0.1 — 2026-12-27. 交叉核对：`(Get-ChildItem packages/desktop/crates/opencode-ui/src -Recurse -Filter *.rs).Count` = 70 files（指标不同：公开符号 vs 源文件，未发现工具报告为空而文件存在的不一致）。

Enumerated by `(Select-String -Path packages/desktop/features/workspace-registry/src/*.rs -Pattern '^pub (fn|struct|enum|trait|const|static) ').Count` — 54 public items — opencode-feature-workspace-registry@0.0.1 — 2026-12-27. 交叉核对：`(Select-String -Path packages/desktop/features/workspace-registry/src/view.rs,packages/desktop/features/workspace-registry/src/dialog.rs -Pattern '^pub fn ').Count` = 4（当前 `view.rs`/`dialog.rs` 的公开视图入口；与公开符号总数口径不同，无不一致）。

| Component | Import path | Notes |
|-----------|-------------|-------|
| `Pal`, `kit(p)` | `opencode_ui::palette` | 语义主题 token 与 kit 控件色板；状态色仅用 `p.danger`/`p.warning`/`p.success` 等 token，实现中禁止硬编码 hex |
| `FocusExt` (`focusable`, `focus_inset`, `focus_default`, `focus_group`, `focus_selected`) | `opencode_ui::focus` | 会话行 2pt `border_focus` 焦点环（`focus_inset` -2pt）；选择态不得使用焦点色 |
| `UI`, `UI_MED`, `UI_SMALL`, `single_line_title`, `activity_ring_sized`, `activity_ring_static` | `opencode_ui::style` | 行标题 13/440/16、单行标题清洗/自动方向、working 状态 `<ActivityRing>`（reduced-motion/settled software 用静态环） |
| `row`, `col`, `el`, `text`, `icon`, `Direction`, `Key`, `KeyEvent`, `ScrollPos` | `rune` | 行布局/文本/图标与键盘原语；状态槽 `16×16`、图标 14pt、`Direction::Auto`、`features("\"tnum\"")` |
| `scroller` | `opencode_ui::scroller` | 侧栏唯一纵向滚动容器（沿用 Phase 3；会话行不创建独立滚动容器） |
| `t!` / `opencode_i18n` | `opencode_i18n` | 状态/时间/行可访问名称与空态文案；`rune.registry.*` 现有 en/zh 键 |
| `WorkspaceRegistryHost`, `RegistryStatus`, `RegistrySession`, `OpenTabInfo` | `opencode_feature_workspace_registry::host` | 只读宿主边界；`RegistryStatus` 含 `Failed/Approval/Input/Working/Unread/Idle`，`priority()` 固定 `failed > approval > input > working > unread > idle` |
| `workspace_registry::view::sidebar`（内部含 `session_rows` / `status_mark` / `status_label`） | `opencode-feature-workspace-registry::view`（feature 本地组件） | Registry 列表与会话行渲染；只替换官方侧栏列表内容区，不复制官方列表/会话行 |
| `RelativeAge`, `time::label`, `RelativeAge::of` | `opencode-feature-workspace-registry::time`（feature 本地） | 四桶相对时间纯函数（floor、future clamp、无周/月/年扩展）与 i18n 格式化 |
| `group_for_directories`, `SESSION_LIMIT` | `opencode-feature-workspace-registry::project`（feature 本地） | 精确规范化目录分组、按 activity 倒序 + id tie-break、上限 50 |
| `WorkspaceRegistryHost` App 适配器（`session_rows`, `session_stamp`, `registry_status`） | `apps/desktop/src/workspace/registry.rs` | 官方只读状态投影、活动时间、UID、事件/stamp；不承载 Registry 业务规则 |
| 官方状态/时间/静音来源（`shell/navigation/source.rs`、`view_model.rs`、`row.rs`、`row/items.rs`、`session/meta/status.rs`、`session_menu::preferences::muted`、`session_viewed`） | 只读复用，不复制 | 与官方会话行/标签页头像同一状态来源；muted、审批/提问、运行 family、outcome failed、未读/已查看均由官方派生后投影为 DTO |

---

## Spacing Scale

Declared values (must be multiples of 4):

| Token | Value | Usage |
|-------|-------|-------|
| xs | 4pt | 紧密图文间隙、图标与文本基线间隙、行内 gap 基准单位 |
| sm | 8pt | 行/列表边距、控件间距、状态/操作按钮间距 |
| md | 16pt | 对话框/区块内边距（本阶段无新增对话框） |
| lg | 24pt | 大区块垂直留白（本阶段无新增） |
| xl | 32pt | 页面级布局间隙（本阶段无新增） |
| 2xl | 48pt | 重大区块间隔（本阶段无新增） |
| 3xl | 64pt | 页面级间距（本阶段无新增） |

Exceptions（沿用既有官方/Phase 2–3 紧凑列表几何，不是新增网格值）：
- 会话行：`h 28pt / pl 30pt / pr 8pt / gap 6pt / radius 6pt / focus_inset -2pt`；状态槽固定 `16×16pt`（图标或 `<ActivityRing>` 14pt）；标题与时间之间的 `gap 6pt`。
- 状态槽在 **所有** 会话行始终占位（`Idle`/无标记也保留 `16×16`），确保 idle 与有标记行的标题起点、时间位置一致，不因状态出现/消失跳动。
- 相对时间文本固定于行尾（逻辑 end）、`pr 8pt`、`shrink()` 不压缩；长标题先截断。
- 无会话空行：`h 24pt / pl 30pt / pr 8pt / center_y`；无 hover/press 填充、无聚焦环。
- 列表内容区：`gap 3pt / pb 10pt`（Phase 3 既有）；工作区行 `h 28 / px 6 / gap 5 / radius 6`、会话行缩进 `pl 30`（层级来自缩进与弱化时间，不新增卡片背景/分隔线）。
- 工作区行尾按钮仍为 `22×22pt`、圆角 `4pt`、图标 `14pt`（Phase 3 既有，不在本阶段改动）。
- 焦点环：`2pt` 宽，行/按钮 `focus_inset(p)`（-2pt）；状态槽本身不可聚焦。
- 窄宽/侧栏尺寸沿用：默认 240pt、`136–640pt`；窄窗口走官方 `NavSurface::Narrow`，本阶段不改变。

---

## Typography

字体族：Inter variable（UI）与 IBM Plex Mono（代码/等宽；本阶段无新增）。仅使用现有 2 个权重：**440**（regular）与 **530**（medium）；不新增 600/670 字重。声明的字号恰好 4 个：**11pt、12pt、13pt、15pt**。

| Role | Size | Weight | Line Height |
|------|------|--------|-------------|
| Body | 13pt | 440（强调标签/行标题 `UI`；空态标题 `UI_MED` 为 530） | 16pt（1.23）紧凑行；对话框正文 `BODY` 为 20pt（1.54） |
| Label | 12pt | 530 | 16pt（1.33） |
| Heading | 15pt | 530 | 20pt（1.33） |
| Caption | 11pt | 440（open-tabs 小标题为 530） | 16pt（1.45） |

- 会话行标题 = `opencode_ui::style::UI`（13/440/16，tracking -0.04）：`Direction::Auto` + `truncate_fade()`；普通 `p.muted`，选中 `p.text`，hover/focus 经 `group_color(p.text)` 加强，不改变字号/位置。
- 相对时间 = 行内 `UI_SMALL`（`view.rs` 本地 11/440/16，与官方 `row/items.rs` 的 `SUB_META` 11/440/16 一致）+ `features("\"tnum\"")` 等宽数字；`p.faint`，选中 `p.muted`；不换行、不缩放。注意共享 `opencode_ui::style::UI_SMALL` 为 12/440/16（用于空态说明等），会话行时间/无会话空行使用 11/440/16 caption 样式。
- 无会话空行文案 = 11/440/16 `p.faint`、`Direction::Auto`（`rune.registry.noSessions`）。
- 状态图标由 14pt 符号/圆环承载，不渲染文字标签在行内；本地化状态文本进入行可访问名称（`rune.registry.sessionStatus`）。
- 工作区标题/对话框/菜单/空态说明沿用 Phase 2–3 排版；不新增字号、字重、字体族；超长会话标题不挤压固定状态槽（16pt）与相对时间。

---

## Color

颜色全部来自语义主题 token（`Pal`/`kit(p)`），实现中不得出现硬编码 hex；下表仅声明 token 角色，亮/暗/高对比度/可读性由主题解析。60/30/10 分配如下：

| Role | Value | Usage |
|------|-------|-------|
| Dominant (60%) | `p.bg_base` / `p.bg_deep` / `p.layer1` | 侧栏列表地面与空态地面；会话行不叠加独立背景或换皮卡片 |
| Secondary (30%) | `p.layer2`、`p.hover`、`p.pressed`、`p.border_muted` | 选中会话行/工作区行填充 `p.pressed`；hover `p.hover`；press `p.pressed`；分隔线/滚动条静置 `p.border_muted`；滚动条 hover `p.border_strong`（Phase 3 既有） |
| Accent (10%) | `p.bg_accent` / `p.accent` | **本阶段状态/时间/会话行不使用 accent**；仅保留 Phase 2 已声明的设置布局选中卡片对勾徽章与选中卡片预览高亮。Unread 用成功完成勾选（`p.success`），不使用官方行里的 accent 未读圆点 |
| Destructive | `p.danger` + `danger_surface(p, …)` | **仅限**：`failed` 状态标记（`CIRCLE_X`）；Phase 3 既有 `Remove workspace` 菜单项/确认对话框。状态色不是危险操作，不触发确认流程 |

状态 token 映射（STAT-02，全部语义 token，禁止 hex）：

| Status | Glyph | Token | 规则 |
|--------|-------|-------|------|
| `failed` | `CIRCLE_X` 14pt | `p.danger` | 优先级最高；`failed` 不要求同时 unread；每行只显示这一个主标记 |
| `approval` | `CIRCLE_EXCLAMATION` 14pt | `p.warning` | 权限审批（pending permission、未自动批准、非 busy 回复中）映射而来 |
| `input` | `HELP` 14pt | `p.warning` | 待回答问题/表单/计划确认等用户输入交互统一映射为 `input` |
| `working` | `activity_ring_sized(p, 14.0)`；reduced-motion/`settled_software` 用 `activity_ring_static(p, 14.0)` | 既有共享 busy glyph 的语义 ink（`busy_ink`/主题解析，不硬编码） | 走既有动画管线与全局帧节流；圆环覆盖完成勾选，结束后才转 unread 勾选 |
| `unread` | `CHECK_SMALL` 14pt | `p.success` | 唯一成功完成勾选（✓）；完成未读与 unread 共用同一标记；无独立 unread 圆点 |
| `idle` | 无标记（`None`） | — | 仍保留 `16×16` 状态槽位；行可访问名称仅标题 |
| muted | 无自定义标记 | — | 沿用官方静音语义（通过官方只读投影）；不显示误导性 unread/attention 标记；本阶段不新增静音铃铛/独立状态 |

辅助语义 token（全部沿用，不新增）：
- 文本层级：`p.text`（选中/激活）、`p.muted`（普通会话标题、无会话说明）、`p.faint`（相对时间、弱化元信息）；hover/focus 用 `group_color(p.text)` 加强但不变尺寸。
- 边框与焦点：`p.border_muted`（分隔线/滚动条）、`p.v2.border_focus`（`FocusExt` 2pt 焦点环）；选中态用 `p.pressed` 填色 + 文本墨色，不用焦点色。
- 状态形状 + 文本：`failed`/`approval`/`input`/`unread` 同时有不同图标形状与行可访问状态文本（`rune.registry.status.*`）；working 有圆环形状 + 状态文本；颜色从不是唯一信息载体。
- 表面与层级：保持 Phase 3 列表地面；不新增卡片、遮罩或持久 `.backdrop_blur()`。

Accent reserved for: Phase 2 设置布局选中卡片对勾徽章（`bg_accent`）与选中卡片预览当前项高亮。Phase 4 会话行、状态标记、相对时间、无会话空行均不得使用 `accent`/`bg_accent`。

---

## Copywriting Contract

所有文案复用现有 `crates/opencode-i18n/locales/rune/{en,zh}.json` 实际键；本阶段不需要新增 key。若实现确需新增键，必须同批提供 `en` 基础键与 `zh` 中文键并通过 `tables-check`，不得修改官方既有键值（如 `rune.session.untitled`、`rune.registry.noSessions`、`rune.registry.status.*`、`rune.registry.time.*`）。组件内不得硬编码中文。

| Element | Copy |
|---------|------|
| Primary CTA | 本阶段无新 CTA；会话行本身是打开动作（点击/Enter/Space 打开会话）。Registry 空态仍用 `rune.registry.addFolder` — EN `Add local folder` / ZH `添加本地文件夹`（Phase 3 既有） |
| Empty state heading | 展开工作区无会话：`rune.registry.noSessions` — EN `No sessions yet` / ZH `还没有会话`（单行弱化文案，无额外标题/说明）；Registry 整表空态沿用 `rune.registry.empty.title` — EN `No workspaces yet` / ZH `还没有工作区` |
| Empty state body | 无会话行仅显示上述单行文案，不显示幽灵行/占位按钮；整表空态正文沿用 `rune.registry.empty.description` — EN `Add a local folder to show it here.` / ZH `添加本地文件夹后会显示在这里。` |
| Error state | 本阶段无新增错误文案；会话加载/刷新失败不崩溃、保留上次快照或空态并在重连/后续事件恢复，不弹阻塞式错误对话框；存储未就绪仍用现有 `rune.registry.notReady.title` — EN `Workspace registry is still loading` / ZH `工作区登记表正在加载` 与 `rune.registry.notReady.description` — EN `Your change wasn't applied. Try again in a moment.` / ZH `你的更改未应用，请稍后重试。`（非阻塞 Toast）；打开会话失败沿用官方 host 反馈 |
| Destructive confirmation | 本阶段无新增破坏性操作；Phase 3 `rune.registry.menu.remove` / `rune.registry.remove.title`（EN `Remove workspace` / ZH `移除工作区`）与说明 `rune.registry.remove.description` 保持不变 |

扩展文案键（全部为现有键，Phase 4 必须正确渲染）：

| Element | Copy |
|---------|------|
| Session row accessible label | `rune.registry.sessionStatus` — EN `{{title}} ({{status}})` / ZH `{{title}}（{{status}}）`；当状态为 `idle`（无标记）时行可访问名称就是标题（或标题回退值） |
| Status labels | `rune.registry.status.failed` — EN `failed` / ZH `失败`；`rune.registry.status.approval` — EN `awaiting approval` / ZH `等待审批`；`rune.registry.status.input` — EN `needs input` / ZH `需要输入`；`rune.registry.status.working` — EN `working` / ZH `正在运行`；`rune.registry.status.unread` — EN `unread` / ZH `未读`（`idle` 无状态文案） |
| Relative time | `rune.registry.time.now` — EN `now` / ZH `刚刚`；`rune.registry.time.minutes` — EN `{{count}}m` / ZH `{{count}}分钟`；`rune.registry.time.hours` — EN `{{count}}h` / ZH `{{count}}小时`；`rune.registry.time.days` — EN `{{count}}d` / ZH `{{count}}天`（不采用官方 `rune.navigation.age.*` 的周/月/年扩展） |
| Session title fallback | 空/空白/多行会话标题经 `single_line_title` 清洗后回退 `rune.session.untitled` — EN `Untitled session` / ZH `未命名会话`；工作区空标题仍回退 `default_title(directory)`（Phase 3 既有） |
| No-session row | `rune.registry.noSessions` — EN `No sessions yet` / ZH `还没有会话`（11/440/16、`p.faint`、`Direction::Auto`） |
| Story/fixture copy | 仅使用中性示例目录（如 `D:/work/alpha`、`/work/alpha`）、中性会话标题/ID；不出现个人目录、真实 session ID、凭据或 tailnet 主机名；Story 标注“Model/Story evidence only” |

本阶段破坏性操作：无新增。现有 `Remove workspace` 打开的 `alertdialog`、默认焦点 `Cancel`、`Escape`/外部点击无副作用、危险按钮 `danger_surface` 与锁定 ADR 的移除 no-op 语义保持 Phase 3 契约，不因本阶段改动。

---

## Interaction Contract

### 1. 会话行层级、几何与长标题（UI-03、VIS-01/02）

- **行结构**（工作区展开时紧随工作区行头之后渲染）：`row()`，`h 28pt / pl 30pt / pr 8pt / gap 6pt / radius 6pt / focus_inset(p) / hover_group_focus()`；元素顺序固定为：状态槽（16×16，居中）→ 标题（grow/shrink/min_w 0、`Direction::Auto`、`truncate_fade`）→ 相对时间（不 shrink、逻辑尾部、`pr 8`）。
- **状态槽始终占位**：每个会话行都渲染 `16×16` 状态槽（含 `Idle` 空槽），使选中/未选中、有状态/无状态行的标题起点与时间列稳定；状态槽 `a11y_hidden()`，不独立聚焦/点击。
- **层级表达**：工作区行头保持 Phase 2/3 基线（chevron 14 + folder 16 + 标题 + 快捷新建/更多按钮）；会话行通过 `pl 30` 缩进、无 folder/chevron、状态槽在左、弱化时间 `p.faint` 与标题 `p.muted` 建立清晰层级；不新增卡片背景、装饰引导线或换皮样式。
- **选中/悬停**：`selected` = 当前活跃 server 中活跃 open tab 的 UID 命中该会话 `uid`，或 `active_session_id == session.id`；选中行填充 `p.pressed`、标题 `p.text`、时间 `p.muted`；未选 hover `p.hover`、press `p.pressed`；hover/focus 用 `group_color(p.text)` 加强但字号/行高/宽度不变。
- **状态与时间始终可读**：会话行不放置 hover 操作按钮/浮动操作区（快捷新建与更多属于工作区行头），状态槽与时间在静止、hover、键盘聚焦时均保持可见且不跳动；状态槽和时间不响应行选中以外的布局变化。
- **长标题**：使用 `single_line_title(&session.title, t!("rune.session.untitled"))` 清洗换行/多余空白并处理空回退；单行 `Direction::Auto` + `truncate_fade()`；标题 `grow/shrink/min_w(0)`，尾部状态槽固定 16pt、时间 `shrink()`，长标题绝不挤压状态符号或时间列，行高不变化。
- **行键稳定**：焦点/行元素 key `registry-row-session:<directory_key>:<session_id>`；状态 key `registry-status-<session_id>`；时间 key `registry-age-<session_id>`；用于保持行身份、滚动/焦点稳定与事件增量刷新定位。

### 2. 行内会话投影与懒加载（UI-03）

- **数据来源**：宿主边界只返回只读 `RegistrySession { id, uid, directory, title, activity, status }`（`host.rs`）；feature 用 `project::group_for_directories` 按当前可见工作区目录键分组，不直接访问 App/官方状态机，不修改官方会话数据。
- **精确目录匹配**：仅包含 `directory_key(session.directory) == directory_key(workspace.directory)` 的会话；只取根会话（`parentID == null`，无子会话）、非归档、同一 server；不含子目录会话、不跨 server、不把子目录会话归属父工作区。
- **排序与上限**：按唯一官方 `activity` 时间戳降序，时间相同以 `id` 升序 tie-break（确定性）；每个工作区最多 `SESSION_LIMIT = 50` 条；不实现 cursor 分页；**不实现水位线**（UI-05 已推迟）：展开行直接渲染已加载会话至多 50 条，无 Show-more/自动抬升。
- **server 切换**：切换 server 只显示对应 server 的会话与状态；切回各自恢复；旧 scope 的异步会话响应按 scope/generation 丢弃，不能复活已删除项或写入新 scope。
- **懒加载**：展开一个尚无会话数据且目录可用的工作区行时，触发一次懒加载（读取本行 root sessions）；不阻塞该行渲染，不显示阻塞式 spinner/骨架；加载前该行保持空快照（渲染 `rune.registry.noSessions`）或在刷新期间保留上次快照，数据到达后以会话行替换；已加载且 stamp 未变时不重复请求；折叠行不保持活跃轮询、不发起额外请求。
- **性能与缓存**：会话列表以 host `session_stamp` + scope 缓存；流式内容/其它 server 变化不重建整表/整行；只订阅会话投影与状态/时间所需输入；折叠行与不可见侧栏不消耗额外轮询/计时器（X-01）。
- **事件增量刷新**：
  - `session.created`：按目录精确匹配可见工作区行，仅刷新命中行；
  - 归档/取消归档/删除/重命名：通过 `sessionID → rowKey` 只刷新相关行；
  - 未命中的纯 ID 事件直接忽略，不做全局全表重扫；
  - `session.deleted`：先从行内移除该会话再刷新，避免失败/迟到响应复活已删除项；
  - 活动事件（inbox enqueued、execution succeeded/failed/interrupted）：同一微任务/批次合并，按行 single-flight 刷新；忽略 `reason == "shutdown"` 的中断；
  - 重连：整表重新加载（不做可用性探测，REG-10 已推迟）；陈旧异步查询响应按 scope/generation 丢弃；折叠行保持无活跃轮询。
- **失败/边界**：查询失败不崩溃、不留半更新状态、不静默删除登记记录；保留上次快照或空态，并在下次重连/事件时恢复；不新增阻塞式错误对话框；畸形标题/缺失字段按回退处理不 panic。

### 3. 官方只读状态投影与状态标记（STAT-01..04、REQ-session-status-icons）

- **只读投影（P2/D7）**：App 适配器（`workspace/registry.rs`）从官方 App 层 `shell/navigation/source.rs` / `view_model.rs` 状态派生投影 `RegistryStatus` DTO；feature 只按优先级映射图标/语义色/时间，**不复制、不重推**官方状态规则，不凭会话条数/标题/本地猜测推断；状态事件实时反映到可见行，折叠行在展开时使用最新状态。
- **状态来源覆盖**：与官方会话行/标签页头像同一来源——pending 请求、自动批准设置、运行中 family、outcome failed、未读/已查看、当前 active 会话、静音设置等；权限审批（permission）→ `approval`；用户输入交互（待回答问题、表单、计划确认等）→ `input`。
- **优先级与单槽互斥**：严格 `failed > approval > input > working > unread > idle`；`failed` 不要求 unread；任一时刻每行**至多一个**主状态标记（只占同一个 16×16 状态槽，不叠加、不并列多个图标）。若投影携带多个候选，显示必须按该优先级取一个。
- **标记映射**：按 `## Color` 状态表：`failed`→`CIRCLE_X` `p.danger`；`approval`→`CIRCLE_EXCLAMATION` `p.warning`；`input`→`HELP` `p.warning`；`working`→既有 `ActivityRing`（14pt）；`unread`→`CHECK_SMALL` `p.success`；`idle`→无标记。全部符号 14pt，状态槽 `a11y_hidden()`。
- **完成/未读冲突规则**：不存在独立“未读圆点”；完成一轮执行但未查看（unread）显示唯一的成功完成勾选 ✓；已读/当前打开/已查看后该标记消失回到 `idle`（由官方已读流程清除，不本地伪造）；`working` 圆环覆盖完成勾选，结束后才转完成勾选；`failed`/`approval`/`input` 按优先级覆盖；`muted` 沿用官方静音语义，不显示误导性 unread/attention 标记（本阶段不新增静音状态/图标）。
- **working 动画**：使用既有 `activity_ring_sized(p, 14.0)` 动画管线与全局帧节流；`reduced_motion()` 或 settled software 使用 `activity_ring_static(p, 14.0)`（零动画唤醒）；不创建逐行计时器/自定义 loop；折叠行和隐藏侧栏不产生额外轮询；working 行状态更新即时。
- **可访问性输出**：状态槽仅图标、`a11y_hidden()`；本地化状态文本进入行可访问名称：有状态时 `rune.registry.sessionStatus`（`{{title}} ({{status}})` / `{{title}}（{{status}}）`），`idle` 时标题本身；状态文案来自 `rune.registry.status.{failed,approval,input,working,unread}`；颜色不是唯一载体（形状 + 文本）。

### 4. 相对时间（STAT-05、STAT-06、REQ-session-relative-time）

- **时间来源**：仅使用 `RegistrySession.activity`（与官方行同一活动/更新时间来源；单一字段同时用于排序与相对时间），同分按 `id` tie-break；不另取 `created`/`updated` 猜测，不依赖本地时钟在没有事件时重排。
- **四桶与精确边界**（纯函数 `RelativeAge::of(now_ms, then_ms)`；`delta = max(0, now_ms - then_ms)`；先向下取整秒再桶判断，不采用官方 `AgeBucket` 的 7 天→周/月/年扩展）：

| Delta（秒，向下取整） | Bucket | 显示（EN / ZH） |
|-----------------------|--------|-----------------|
| `0..=59`（`< 60`），含未来时间钳制为 0 | `Now` | `now` / `刚刚` |
| `60..=3599`（`< 3600`），`floor(delta/60)` | `Minutes(n)`，`1..=59` | `{{count}}m` / `{{count}}分钟` |
| `3600..=86399`（`< 86400`），`floor(delta/3600)` | `Hours(n)`，`1..=23` | `{{count}}h` / `{{count}}小时` |
| `>= 86400`，`floor(delta/86400)` | `Days(n)`，`1..` | `{{count}}d` / `{{count}}天` |

- **边界验收**：`59s → now`、`60s → 1m`；`3599s → 59m`、`3600s → 1h`；`86399s → 23h`、`86400s → 1d`；`then > now`（未来时间戳）→ 0 差值 → `now`，绝不显示负数；`then == now` → `now`。Story/fixture 必须显式展示这些边界（含未来钳制）作为 model/Story 证据。
- **共享时钟与性能**：读取共享 `host.now_minute_ms()`（分钟粒度、反应式、不会每帧订阅），每次列表构建读取一次并传给所有行；不逐行创建定时器；不为纯文本时间开启全局秒级刷新循环；跨桶更新在下一次共享分钟时钟 tick 生效（允许量化延迟）；折叠行/隐藏侧栏无额外轮询；纯函数可在任意精确 `now` 下评估边界。
- **排版与稳定**：`UI_SMALL` 11/440/16 + `features("\"tnum\"")` 等宽数字；`p.faint`（选中 `p.muted`）；行尾 `shrink()`、单行、不换行；`Direction::Auto`/数值按 bidi 隔离，RTL 下不反转；状态槽与时间同屏时布局稳定，hover/focus 不隐藏或移动时间；时间文本保持可读（不 `a11y_hidden`）；如行 `label` 覆盖子文本可访问性，需以可访问描述暴露格式化时间（不新增文案 key）。
- **无时间行**：无会话空行不显示时间；不创建占位时间文本。

### 5. 键盘、焦点、会话打开与已读清除（STAT-07、X-02）

- **可打开行**：有会话的会话行 `role="button"`、`focusable(true)`、`press_on_return()`（Enter/Space）、`focus_inset(p)` 2pt `border_focus`；点击或 Enter/Space 调用宿主 `open_session(server, session.id)`，复用官方打开流程（标签页打开、预览升级、选中高亮、已读清除）；不直接修改官方会话状态机，不创建重复会话。
- **选中高亮**：与官方流程一致的 selected 状态（活跃 open tab UID 或 active session id 命中）；`p.pressed` 填充 + `p.text` 标题；打开后官方已读流程清除 unread 勾选 → `idle`（不本地伪造已读）。
- **焦点顺序**：沿用 Registry 行的焦点顺序（Open tabs strip → 每个按 `order` 的工作区行头 → 展开时其渲染的会话行）；`Up`/`Down`/`Home`/`End` 在可见行间移动并 `scroll_into_view`；`Tab` 可达工作区行内按钮/添加行；会话行内无可聚焦子按钮。
- **空行不可交互**：无会话空行不是 `role="button"`、不 `focusable`、无 `hover/press`、无点击/键盘处理器、不进入焦点顺序；不渲染任何可点击幽灵项或选中占位。
- **焦点丢失恢复**：会话行被删除/刷新消失、折叠工作区或 server 切换时，焦点回到所属工作区行头或下一可见行/安全落点，不留在已移除节点；沿用 Phase 3 清理语义。
- **行可访问名称**：有状态时 `rune.registry.sessionStatus`（EN `{{title}} ({{status}})` / ZH `{{title}}（{{status}}）`）；`idle` 时标题（或 `rune.session.untitled` 回退）；状态槽 `a11y_hidden()`；图标形状 + 文本状态 + 颜色共同表达，不只靠颜色；无会话空行文案可朗读但不带 button 语义。

### 6. 主题、高对比度、减弱动态、RTL 与窄宽（X-03、VIS-01/02）

- **主题/高对比度**：全部使用 `Pal`/`kit(p)` 语义 token（无硬编码 hex）；亮/暗、`p.forced`/高对比度、可读性主题由既有解析生效；状态图标形状 + 状态文本 + 语义色，选中行同时有 `p.pressed` 填色与文本墨色，焦点环 2pt `border_focus`；时间文本保持可辨对比；不依赖低对比度纯色区分状态。
- **减弱动态**：`reduced_motion()` 下 working 使用 `activity_ring_static`（静态环，零持续动画）；不新增动画；hover/press 即时；状态/选中/时间信息不依赖动画即可理解；时间更新不播放过渡动画。
- **RTL/LTR**：会话标题与行标签 `Direction::Auto`；时间文本/数值按自动方向或 bidi 隔离（不反转 `30m`/`30分钟`）；状态槽位于逻辑 start、时间位于逻辑 end、`pl/pr` 使用逻辑方向；长标题截断渐隐跟随逻辑尾部；状态符号本身无方向性（不镜像）；工作区 chevron 仍 `mirror_in_rtl()`；路径/目录类字符串（help/对话框）保持 LTR 语义隔离（Phase 3 基线）；焦点顺序与视觉顺序一致。
- **窄宽/侧栏尺寸**：状态槽固定 16pt、时间不压缩、标题 `truncate_fade`；在 136–640pt 侧栏宽度与标准/窄桌面宽度下无溢出、遮挡、基线错位或时间换行；`s.narrow()` 仍走官方 `NavSurface::Narrow`，标准宽度恢复 Registry 列表（Phase 2 基线）。
- **无新增浮层/对话框**：Phase 4 不新增菜单、对话框、Toast 样式或 overlay；沿用 Phase 3 的菜单/对话框契约与官方非阻塞失败反馈。

### 7. Story 与证据边界（X-07、PLUGIN-07）

- `Workspaces/Registry` Story 需能通过 fixture/键控观察：六种状态（`failed`、`approval`、`input`、`working`、`unread`、`idle`）对应的主标记与优先级（覆盖失败不依赖 unread、working→unread 完成后勾选、read-clear 后 idle、muted 不误报）；以及相对时间 0/59/60/3599/3600/86399/86400 秒边界与未来时间戳钳制为 `now` 的显示。
- Story 仅作 **model/Story evidence**：内存 fixture（`persists() == false`）、中性路径/标题/ID；不等同真实宿主持久化或真实主题/窄宽/RTL 视觉矩阵；不得把 Story/build 结果升级为 real-host 证据。
- `packages/desktop` 不新增自动化测试；验证通过构建、`--fixture`/Story、live 交互与人工观察；real-host 视觉/主题/RTL 矩阵仍按 Phase 3 `03-REAL-HOST-GATE.md` 与 Phase 5 记录为 pending，不假设通过。

---

## UI Considerations

Applicable state considerations resolved: 20 covered, 4 backstop, 0 unresolved.

| Category | Element(s) | Status | Resolution / Reason |
|----------|------------|--------|---------------------|
| empty | 展开工作区的无会话行 | ✅ covered | 渲染 `h 24/pl 30/pr 8` 的 `rune.registry.noSessions`（11/440/16、`p.faint`、`Direction::Auto`）；不是 button、不可聚焦、无 hover/press/点击、不渲染幽灵项；无时间占位。 |
| zero-one-many | 会话状态标记 | ✅ covered | 状态槽始终 `16×16`；任一时刻每行只渲染一个主标记（`failed > approval > input > working > unread > idle`）；`idle` 为空槽但保留占位；`failed` 不要求 unread；不叠加多个图标。 |
| loading | 展开行首次懒加载 | ✅ covered | 展开无数据且目录可用的行时懒加载一次，不阻塞渲染、不显示阻塞 spinner/骨架；加载前保持空态/上次快照，数据到达后渲染会话行；stamp 未变不重复请求。 |
| error | 会话查询/刷新失败、打开失败 | ✅ covered | 不崩溃、不静默删除登记或会话、不留半更新 UI；保留上次快照/空态并在重连或后续事件恢复；无阻塞错误对话框，打开失败沿用官方 host 非阻塞反馈。 |
| partial / stale | 增量事件、删除、重连、旧 scope | ✅ covered | `created` 按目录命中行；归档/恢复/删除/重命名仅刷新相关行；未命中纯 ID 忽略；`deleted` 先移除再刷新防复活；活动事件同微任务合并、单行单飞、忽略 `shutdown` 中断；重连整表重载；陈旧响应按 scope/generation 丢弃。 |
| overflow | 长会话列表滚动 | ✅ covered | 会话行位于 Phase 3 唯一纵向 `scroller` 内，无独立滚动容器/横向滚动；每工作区最多 50 条；无 cursor 分页、无水位线；折叠/隐藏时不轮询。 |
| long-text | 会话标题、状态行可访问文本 | ✅ covered | `single_line_title` + `Direction::Auto` + `truncate_fade`；标题 `grow/shrink/min_w(0)`；空标题回退 `rune.session.untitled`；固定 16pt 状态槽与不 shrink 的时间列不被挤压，行高不变。 |
| status markers / priority | 六态标记与优先级 | ✅ covered | 按状态表：failed `CIRCLE_X` danger、approval `CIRCLE_EXCLAMATION` warning、input `HELP` warning、working `ActivityRing` 14pt、unread `CHECK_SMALL` success、idle 无；严格优先级 `failed > approval > input > working > unread > idle`；标签来自 `rune.registry.status.*`。 |
| unread / completed | 完成未读与已读清除 | ✅ covered | 无独立 unread 圆点；完成未读与 unread 共用唯一成功勾选 `CHECK_SMALL`（`p.success`）；已读/打开/查看后由官方流程清除为 idle；working 覆盖勾选，结束后转勾选；failed/approval/input 按优先级覆盖；不把 accent 圆点用于 unread。 |
| working animation | 进行中圆环与节流 | ✅ covered | 使用既有 `activity_ring_sized(p,14)` 动画管线/全局帧节流；`reduced_motion()`/settled software 用 `activity_ring_static(p,14)`；不新增逐行计时器/动画 loop；状态槽 `a11y_hidden`，状态文本在行可访问名称。 |
| muted | 静音会话语义 | ✅ covered | 由官方只读状态投影处理静音偏好（经 `session_menu::preferences::muted`）；不显示误导性 unread/attention 标记；本阶段不新增自定义静音图标/状态，不本地猜测静音。 |
| row hierarchy | 工作区头 vs 会话行 | ✅ covered | 工作区行 `h 28/px 6/gap 5/radius 6`（chevron/folder/title/actions）沿用基线；会话行 `h 28/pl 30/pr 8/gap 6/radius 6`（状态槽/标题/时间）；通过缩进、弱化时间与墨色建立层级；无卡片背景/分隔线换皮；状态槽在左、时间在右。 |
| relative time buckets / boundaries | 四桶与精确边界 | ✅ covered | `<60s` now；`<3600s` `floor/60` m；`<86400s` `floor/3600` h；否则 `floor/86400` d；59/60s、3599/3600s、86399/86400s 分别落入下一桶；不采用官方周/月/年 AgeBucket；Story 显式观察这些边界。 |
| future clamp | 未来时间戳 | ✅ covered | `delta = max(0, now - then)`：未来/相等时间戳显示 `now`/`刚刚`，绝不显示负值；纯函数与 Story fixture 覆盖未来时间戳。 |
| tabular-nums / stable layout | 相对时间排版 | ✅ covered | 11/440/16 `UI_SMALL` + `features("\"tnum\"")`；`p.faint`（选中 `p.muted`）；`shrink()` 不换行；与 16pt 状态槽同时可见时固定不跳动；hover/focus 不隐藏时间；时间不 `a11y_hidden`。 |
| shared clock / performance | 分钟时钟、无逐行计时器 | ✅ covered | 每构建读一次 `host.now_minute_ms()`（分钟粒度反应式时钟），所有行共享；无逐行 timer、无全局秒级刷新循环；跨桶在下一共享 tick 更新；折叠/隐藏无额外轮询；仅按 stamp 失效缓存。 |
| projection | 精确目录/根会话/50 条/排序 | ✅ covered | 仅精确规范化目录相等；`parentID == null`、非归档、同 server；子会话/子目录/跨 server 排除；`activity` 降序 + `id` tie-break；上限 50；无 cursor 分页；不实现水位线；切换 server 隔离。 |
| keyboard / focus / read-clear | 会话行打开与焦点 | ✅ covered | 行 `role=button` + `label` + `focusable` + `press_on_return` + `focus_inset` 2pt；Up/Down/Home/End 焦点移动并滚动可见；点击/Enter（及 Space）经宿主 `open_session` 走官方打开/预览升级/选中高亮/已读清除；消失行焦点回到行头/相邻行；空行不进入焦点顺序。 |
| themes / high-contrast | 亮/暗/高对比度视觉矩阵 | 🧪 backstop | 只用 `Pal`/`kit(p)` 语义 token（无 hex），亮/暗、`p.forced`/高对比度自动解析；状态有形状+文本、选中填色+文本、焦点 2pt 环；需在亮/暗/高对比度下人工观察标记、时间、选中态对比与无遮挡。 |
| reduced-motion | working 环与状态过渡 | ✅ covered | `reduced_motion()` 用 `activity_ring_static`（零持续动画）；不新增动画；状态/选中/时间无需动画即可理解；hover/press 即时。 |
| RTL / LTR | 行、状态槽、时间、截断 | 🧪 backstop | 标题/时间 `Direction::Auto`/bidi 隔离；状态槽逻辑 start、时间逻辑 end；截断渐隐跟随逻辑尾；状态符号不镜像；需在 RTL 下人工观察布局、时间不反转、截断、轨迹与焦点顺序正确。 |
| narrow width | 侧栏 136–640pt、窄桌面 | 🧪 backstop | 状态槽 16pt 固定、时间不压缩、标题 `truncate_fade`；窄路径仍走官方 `Narrow`；需在标准/窄宽度及侧栏最小/最大宽度观察无溢出/遮挡/时间换行/跳动。 |
| Story / fixture evidence | 状态六态、优先级、时间边界 | ✅ covered | `Workspaces/Registry` fixture 需能观察六态标记与优先级、未读/已读清除、muted 降级、0/59/60/3599/3600/86399/86400s 与未来钳制；仅 model/Story evidence（in-memory、persists false、中性数据）。 |
| real-host / visual matrix | 真实主题/RTL/窄宽/持久化观察 | 🧪 backstop | 真实宿主视觉/主题/RTL/窄宽矩阵与持久化/重启观察仍按 `03-REAL-HOST-GATE.md` 与 Phase 5 记录为 pending/blocked；不得把 Story/build 证据升级为 real-host 证据。 |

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
