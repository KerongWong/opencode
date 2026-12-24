---
phase: "01"
slug: "registry-core-boundary-persistence-gate"
status: approved
shadcn_initialized: false
preset: none
created: "2026-12-24"
reviewed_at: "2026-12-24"
---

# Phase 01 — UI Design Contract

> 本阶段不新增 Registry 产品 UI、不新增侧栏行/对话框/菜单/快捷键，也不向 `packages/desktop` 添加自动化测试。唯一需要改动的视觉表面是现有 `Workspaces/Registry` Story（补充 no-op 可观察场景、触发器与 D-04 要求的 changed 结果指示）；现有阶段 2 `Workspaces` 侧栏只作为真实持久化基线的人工验收对象，其外观、布局与交互冻结。本文件同时固定该 Story 的视觉 token、文案与交互观察口径，以及 live 基线所使用的现有侧栏文案（不得改动）。修订（按 D-04 与 checker 反馈）：授权在现有 `Persisted value` 文本块首行增加单行 `Last changed: true|false|none`，作为 changed 的唯一新增可观察输出。

---

## Design System

| Property | Value |
|----------|-------|
| Tool | none（Rust/Rune 桌面应用；仓库无 `components.json`、Tailwind/PostCSS 配置；本阶段不初始化 shadcn） |
| Preset | not applicable |
| Component library | 无新增组件库；仅使用现有 `opencode-ui` 调色板 token 与 Rune `col()` / `text()` 原语；修改限定在现有 `Workspaces/Registry` Story，阶段 2 `Workspaces` 侧栏仅作验收对象、保持不变 |
| Icon library | 现有 `rune-theme-opencode` 的 `ic` 图标常量（侧栏现有 `FOLDER`、`FOLDER_ADD_LEFT`、`OUTLINE_DOTS` 等）；本阶段不新增图标 |
| Font | 现有 OpenCode UI 主题字体：Inter variable（权重 440/530），代码/等宽场景 IBM Plex Mono；Story 文本块继续使用 Rune `text(...)` 默认样式 |

---

## Spacing Scale

Declared values (must be multiples of 4):

| Token | Value | Usage |
|-------|-------|-------|
| xs | 4px | 图标与文字间隙、行内边距（现有侧栏 `section_head::GAP = 4`，冻结） |
| sm | 8px | 紧凑元素间距（现有侧栏 `PAD_START = 8`、列表 `px(8)`，冻结） |
| md | 16px | 默认元素间距（现有对话框 padding 16，冻结） |
| lg | 24px | 区域内边距（现有 Story 舞台 `padding(24)`，冻结） |
| xl | 32px | 布局间隙（本阶段无新增） |
| 2xl | 48px | 大区块间隔（本阶段无新增） |
| 3xl | 64px | 页面级间距（本阶段无新增） |

Exceptions: 无。本阶段不新增任何 spacing 值或例外。以上冻结值均为 4 的倍数；现有 `workspace-registry-story` 面板保留 `w(760.0)`、`.padding(20.0)`、`.gap(12.0)`（均为 4 的倍数，本阶段不改为 24/16）。现有阶段 2 `Workspaces` 侧栏的既有内部几何（行内间距、行高与圆角等）属于冻结的既有表面，本阶段不改动，也不属于本阶段声明的 spacing 契约范围。

---

## Typography

字体族：Inter variable（UI）与 IBM Plex Mono（代码/等宽，本阶段无新增）；仅使用现有 2 个权重：**440**（regular）与 **530**（medium）。

| Role | Size | Weight | Line Height |
|------|------|--------|-------------|
| Body | 13pt | 440 | 1.23 (16pt) |
| Label | 12pt | 440 | 1.33 (16pt) |
| Heading | 15pt | 530 | 1.33 (20pt) |
| Display | — | — | 本阶段不使用 Display 级文字 |

- Body = `opencode_ui::style::UI`（经 `section_head::LABEL` 复用）：现有侧栏行标题与标签，不修改。
- Label = `opencode_ui::style::UI_SMALL`：现有紧凑标签/计数，不修改。
- Heading = `opencode_ui::dialog::TITLE`：现有 Rename / Remove 对话框标题，不修改。
- Story 面板文本继续使用 Rune 默认 `text(...)` 样式，不新增 `.font(...)` 覆盖；新增触发器仅出现在 Storybook chrome，由 `Trigger::key` 现有样式渲染。
- 不新增字号或字重；不引入新的字体族。

---

## Color

颜色一律使用主题解析 token（`opencode-ui` `Pal`），不得硬编码 hex。下表默认值仅为内置 `oc-2` 主题 light / dark 解析结果，用于核对，不构成硬编码要求。

| Role | Value | Usage |
|------|-------|-------|
| Dominant (60%) | `p.bg_base` (`background-bg-base`) — light `#ffffff` / dark `#161616` | `workspace-registry-story` 面板表面；现有侧栏对话框表面 |
| Secondary (30%) | `p.bg_deep` (`background-bg-deep`) — light `#fafafa` / dark `#080808` | Story 舞台地面（`story-stage`）；现有侧栏背景 |
| Accent (10%) | `p.accent` (`text-text-accent`) — light `#3b5cf6` / dark `#a2bcff` | 仅沿用现有侧栏既有焦点/选中语义；本阶段 Story 与新触发器不使用 accent，不新增 accent 元素 |
| Destructive | `p.danger` (`state-fg-danger`) — light `#b82d35` / dark `#f17471` | 仅现有侧栏 `Folder unavailable` 文本与 Remove 对话框危险按钮；本阶段不新增破坏性操作 |

辅助文字 token（全部沿用，不新增）：

- `p.text`（`text-text-base`，light `#161616` / dark `#fafafa`）：Story `Visible rows` 文本块。
- `p.muted`（`text-text-muted`，light `#5c5c5c` / dark `#aeaeae`）：Story `Persisted value` 文本块。
- `p.faint`（`text-text-faint`，light `#808080` / dark `#808080`）：Story `Path boundaries` 文本块；侧栏空态与加载文案。

Accent reserved for: 现有侧栏的既有焦点环、选中/激活行语义与对话框对比主操作；不用于 Story 的任何文本块、JSON 输出、变体标签或触发器标签，也不用于本阶段任何新增元素。60/30/10 在本阶段维持：主表面 `p.bg_base` 60%，侧栏/舞台 `p.bg_deep` 30%，accent/danger 10% 仅沿用既有语义。

---

## Interaction Contract

### `Workspaces/Registry` Story（唯一改动表面）

保留现有面板结构：`col().key("workspace-registry-story").w(760.0).padding(20.0).gap(12.0).fill(p.bg_base)`，三个文本块顺序固定为 `Visible rows`（`p.text`）→ `Persisted value`（`p.muted`）→ `Path boundaries`（`p.faint`）；不新增第四个文本块、状态徽章、Toast 或布局位移。

在现有 `Persisted value` 文本块首行加入一行 changed 指示：`Last changed: true` / `Last changed: false` / `Last changed: none`（仍属该 `Persisted value` 文本块，不新增第四个文本块、徽章、Toast 或布局位移）。所有操作触发器（`t`/`b`/`g` 与现有 `x`）将最近一次 `remove` 返回的 bool 聚合写入 Story 局部 `LAST_CHANGED`（`x` 无可见行时写 `false`）；初始与 `r` Replay 重置后为 `Last changed: none`。Rune playground 保留 `j`/`k` 用于故事导航，因此第三个触发器使用键 `g`。该单行是 D-04 要求的 changed 可观察输出。

新增变体 `No-op guard`（variant 3），fixture 初始文档包含：

- 一条可见记录 `alpha`（`order: 0`、`createdAt: 10`、标题 `Alpha`），并在 `expanded` 中拥有自身 key `true`；
- 一条已移除记录 `beta`（`removedAt: 30`），并在 `expanded` 中保留该目录的孤立 key `true`；
- 空、纯空白、相对路径三个不可登记目录 key 与一个无匹配记录的目录 key 各作为孤立 `expanded: true`；
- `scrollTop: 12`，使 no-op 期间滚动位置保持不变也可观察。

新增触发器（`Trigger::key`）：

- 键 `t` — `Repeat removal of the removed row`：对已移除的 `beta` 再次执行移除；待持久化 JSON 必须逐字节保持不变，`removedAt`、孤立 `expanded` key 与 `scrollTop` 均不变，不返回 changed、不进入写入路径；`Last changed: false`。
- 键 `b` — `Remove an unregistrable path`：对空/纯空白/相对路径执行移除；待持久化 JSON 完全不变，包括任何孤立 `expanded` key；`Last changed: false`。
- 键 `g` — `Remove an unregistered directory`（Rune 保留 `j`/`k` 给故事导航）：对无匹配记录、但存在孤立 `expanded` key 的目录执行移除；待持久化 JSON 完全不变，孤立 key 保留；`Last changed: false`。
- 复用现有键 `x`（`Remove the first visible row`）：在 `No-op guard` 场景中对 `alpha` 执行首次有效移除，可观察到 `removedAt` 写入、`alpha` 自身 `expanded` key 被删除且 JSON 更新；该触发器同时把返回的 changed 写入 `LAST_CHANGED`，显示 `Last changed: true`（无可见行时写入 `false`）。
- `r` Replay 将 fixture 重置回上述初始文档并清空 `LAST_CHANGED`（`Last changed: none`）；不新增重置文案或按钮。
- 现有 `Empty`（0）、`Lifecycle`（1）、`Damaged document`（2）场景以及现有 8 个触发器的键位、文案和既有行为保持不变；唯一授权增补是：共享 `Persisted value` 文本块首行显示 `Last changed: none`（初始/reset 后），且触发器 `x` 额外把返回的 changed 写入 `LAST_CHANGED`（D-04）。

### 现有阶段 2 `Workspaces` 侧栏（冻结，仅用于真实宿主基线）

- 无任何视觉、文案、布局或交互改动；不使用新组件、新图标、新动效、新快捷键。
- Native 基线：通过现有 `Add local folder` 登记两个目录并重复登记一次，执行重命名、移除后重新登记、拖拽排序与滚动；完全退出并重启后核对标题、原顺序/恢复顺序、排序结果、滚动位置且无重复记录。
- Web 基线：执行同一组操作并重载/重开页面，核对 `workspace-registry.v1` 文档与界面状态从 localStorage 恢复。
- Server scope 隔离：在两个真实 server scope 下分别执行登记与阶段 2 写入；来回切换后各 scope 只恢复自身文档，记录/标题/顺序/滚动位置不共享。
- 无变化不写：重复登记可见目录、空或未变化重命名、未改变顺序的拖拽、未改变值的滚动提交均不得产生真实存储写入；观察真实存储文档，而不是仅观察 Story。
- `expanded` 的真实交互（展开写入、折叠删除、移除清理、跨 server 隔离及孤立 key 组合）仍留给阶段 5 首个真实折叠入口；本阶段不新增折叠 UI 或维护入口。

---

## Copywriting Contract

| Element | Copy |
|---------|------|
| Primary CTA | `Add local folder`（`rune.workspaces.add`，现有唯一主操作，不改动；本阶段不新增 CTA） |
| Empty state heading | `No registered workspaces`（`rune.workspaces.empty`，现有空态单行文案，不改动；Story `Empty` 变体的 `Visible rows` 继续显示 `(empty)`） |
| Empty state body | 无；现有侧栏在空态文案下直接显示 `Add local folder`，不新增说明段 |
| Error state | `Folder unavailable`（`rune.workspaces.unavailable`，现有行内 `p.danger` 文案；不新增错误对话框、Toast 或重试按钮） |
| Destructive confirmation | `Remove workspace` — `Remove workspace "{{title}}"? Only the sidebar entry is hidden; the folder and sessions are kept.`；按钮 `Cancel`（默认焦点）与 `Delete`（危险） |

### Phase 1 Story 新增文案（仅此三项触发器、一个变体名与 changed 指示行）

| Element | Copy |
|---------|------|
| Variant 3 name | `No-op guard` |
| Trigger `t` | `Repeat removal of the removed row` |
| Trigger `b` | `Remove an unregistrable path` |
| Trigger `g` | `Remove an unregistered directory` |
| Changed indicator (inside existing `Persisted value` block, first line) | `Last changed: true|false|none` |
| Existing headings | `Visible rows`、`Persisted value`、`Path boundaries`（保持不变） |
| Existing empty marker | `(empty)`（保持不变） |
| New panel copy | 仅在现有 `Persisted value` 文本块首行新增 `Last changed: true|false|none` 一行以观察 changed（D-04）；不新增状态徽章、Toast、独立提示行或第四个文本块，no-op 的 JSON 前后一致性仍通过现有 `Persisted value` 观察 |

### 证据状态与决策记录文案（非 UI，供文档与验收记录统一）

| Element | Copy |
|---------|------|
| Stage 1 status | `实现已落地；真实持久化验收待补（立即关口）` |
| Stage 2 status | `实现完成，live 验收待补`，并明确真实 native SQLite、Web localStorage、server scope 隔离与无变化不写是立即前置关口 |
| README 阶段 1 行 | `实现完成，真实持久化验收待补` |
| Evidence classes | `模型/Story 证据`、`构建/检查证据`、`真实宿主证据`；不得互相升级 |
| Decision record（默认） | 新建于 `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/`（建议文件名 `01-decision-remove-noop-expanded.md`），标题 `阶段 1 决策：移除 no-op 与孤立 expanded key`；不修改原 `workspace-registry-v2.md` |
| No-op rule wording | 仅对存在的可见记录（`removedAt` 为空）首次有效移除才设置 `removedAt`、删除该目录自身 `expanded` key、返回 changed 并写入；重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（含存在孤立 `expanded` key）全部完全 no-op：不修改时间戳或任何 key、不返回 changed、不写存储 |

---

## UI Considerations

Applicable state considerations resolved: 8 covered, 0 backstop, 0 unresolved

| Category | Element(s) | Status | Resolution / Reason |
|----------|------------|--------|---------------------|
| empty | Story `Visible rows` / 侧栏空态 | ✅ covered | 空文档时 `Visible rows` 精确渲染 `(empty)`；侧栏渲染 `No registered workspaces` 并在下方直接显示 `Add local folder`。 |
| populated | Story `Visible rows` 与 `Persisted value` | ✅ covered | `No-op guard` 变体显示可见行 `alpha` 与完整 `workspace-registry.v1` JSON（含已移除 `beta` 和全部 `expanded` key）；`Persisted value` 文本块首行显示 `Last changed: true|false|none`。 |
| partial | `No-op guard` 的待持久化 JSON | ✅ covered | 已移除 `beta` 仍保留在 `entries` 且带 `removedAt`；孤立 `expanded` key 在每次 no-op 触发器后仍原样保留。 |
| overflow | Story `Persisted value` JSON 块 | ✅ covered | JSON 保持在现有 760px Story 面板内；本阶段不新增滚动容器、不改变既有溢出表现。 |
| long-text | Story 路径与标题文本 | ✅ covered | 现有路径边界与 JSON 文本按原样渲染；本阶段不新增截断或省略规则。 |
| loading | 侧栏 Registry 加载态 | ✅ covered | 现有 `Loading…`（`p.faint`）保持不变，不新增加载 UI。 |
| error | 侧栏不可用行 | ✅ covered | 现有 `Folder unavailable`（`p.danger`）保持不变，不新增错误 UI。 |
| zero-one-many | 侧栏 Registry 行 | ✅ covered | 零行显示空态；一行/多行沿用现有 `workspaces-list` 既有行布局（冻结，不属于本阶段 spacing 契约）；已移除记录不可见。 |

---

## Registry Safety

| Registry | Blocks Used | Safety Gate |
|----------|-------------|-------------|
| none（`Tool: none`） | none | not applicable — 未初始化 shadcn，无预设与第三方 registry |

---

## Checker Sign-Off

- [x] Dimension 1 Copywriting: PASS
- [x] Dimension 2 Visuals: PASS
- [x] Dimension 3 Color: PASS
- [x] Dimension 4 Typography: PASS
- [x] Dimension 5 Spacing: PASS
- [x] Dimension 6 Registry Safety: PASS
- [x] Dimension 7 Inventory Provenance: PASS

**Approval:** approved
