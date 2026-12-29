# Phase 2: Custom Sidebar Layout Mode & Navigation Surface - Context

**Gathered:** 2026-12-27
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can enable the default-off third layout mode “Custom sidebar / 自定义侧边栏” in Settings → Preferences → General → Layout, persisted as `newNavigation.mode = "registry"`, entering the vertical sidebar shell with the current active server's A-1 Open tabs strip and empty Registry list state. Phase 2 also establishes the explicit `NavSurface::Registry` navigation contract across all existing consumption points, the thin object-safe `WorkspaceRegistryHost` desktop adapter, scoped Registry storage/hydration gating, and en/zh i18n copy. Official Tabs/Sessions behavior, settings fields, storage reads/writes, and shortcuts remain unchanged when Custom sidebar is not selected. This phase covers PLUGIN-01, PLUGIN-03, PLUGIN-04, PLUGIN-05, SET-01..06, UI-01, VIS-03, X-01, X-04, REQ-layout-settings-entry. It does not deliver the full workspace lifecycle interactions/session projection (Phase 3/4) or real-host persistence acceptance archive (Phase 3/5).

</domain>

<decisions>
## Implementation Decisions

### 现有实现基线与范围
- 保留工作区中已有的未提交实现（settings/new_navigation、mode_card、sidebar/nav dispatch、workspace-registry host adapter、Open tabs strip 等）作为 Phase 2 基线，逐项核对需求并修补本阶段缺口；不重写、不丢弃现有工作，不扰动 Phase 1 已验证的模型/Story 语义与 Phase 3+ 的会话/交互实现。

### 布局模式与设置入口（SET / VIS）
- 第三个布局卡片沿用官方 `NavMode::ALL` 卡片尺寸、选中态、焦点样式与预览语言，名称“自定义侧边栏” / `Custom sidebar`；预览图必须与 Tabs/Sidebar 明确可区分，三卡在窄宽度下仍对齐不挤压（SET-01、VIS-03、REQ-layout-settings-entry）。
- 持久化值固定为 `newNavigation.mode = "registry"`；默认 off，未知/缺失值回退官方默认布局；不覆盖 `sidebar_sort` 或其他官方 settings 字段；选择该模式使 `effective_tab_layout` 使用垂直侧栏布局，切入时若侧栏折叠则展开，切回官方模式恢复对应官方视图并保留 Registry 自身视图状态（SET-02、SET-03）。
- 设置搜索通过标题/描述/关键词（自定义侧边栏、工作区、自定义侧栏、custom sidebar、workspace registry 等）找到并定位该布局行；新文案至少提供 `en` 基础键与 `zh` 中文键，无硬编码中文（SET-04、X-04）。

### A-1 Open tabs strip（用户选择）
- 视觉形态采用**纵向紧凑行首段**：列表区顶部在 “Open tabs / 已打开标签” 小标题下逐行显示当前活跃 server 的打开标签（图标 + 单行标题 + 当前标签高亮），与下方工作区/会话行的列表视觉语言一致，窄侧栏下不需要横向滚动。
- 语义按 A-1 锁定：仅当前活跃 server 的全部打开草稿（含空白/有内容）与打开已保存会话标签，按官方渲染顺序排列；始终可见，不因工作区折叠/移除/未登记而消失；刷新响应打开标签集合/标题/route/server 变化；激活复用官方标签聚焦/打开流程，不创建 server session、不写官方 projects、不修改 Registry 顺序/折叠/标题。
- 空态修订：Registry 无可见行且存在打开标签时，同时显示 Open tabs strip 与空提示/“Add local folder”动作；无打开标签时仅显示空提示/动作（UI-01、A-1）。

### 导航契约（NavSurface::Registry）
- 使用显式 `NavSurface::Registry` 变体并在所有 `NavSurface` 消费点穷举分派（sidebar 列表/顶部动作显示、nav surface/order/current、visit/adjacent/selection、pinned split、composer、rows、hide、tabs sections/recently closed、shell view 等）；保留官方 Tabs/Sessions/Narrow 行为不变（PLUGIN-04/05、X-01）。
- Registry 模式可见/焦点顺序：A-1 Open tabs strip（官方标签顺序）→ 按 `order` 稳定排序的工作区行，工作区行及其展开时渲染的会话行按顺序交错；键盘 Up/Down/Home/End 在可见行间移动焦点，Enter/Space 激活，Shift+F10/ContextMenu 打开工作区菜单，行内按钮不触发展开/拖拽；官方 UID 在 `nav_order` 中至多出现一次，`nav_current`/`nav_select_now`/`nav_select_uid` 解析官方 UID，多选/pinned 快捷键编号在 Registry 模式关闭。
- Registry 侧栏 region 使用紧凑输入摘要（Registry 版本、可见行摘要、打开标签摘要、活跃 server scope、会话/状态/时间桶版本）避免流式内容或其他 server 变化导致整表重建（X-01）。

### 宿主适配与持久化门控
- 使用现有 object-safe `WorkspaceRegistryHost` trait 与薄适配器（`apps/desktop/src/workspace/registry.rs` 等），通过 `StateSlots` 保存运行期状态，不新增 `struct App` 字段；适配器只投影官方能力（active scope/platform/clock/persists/route/active tab、StoragePort 读写、目录选择器、open_draft_in/open_session/focus_open_tab/open_tabs_snapshot、UI 弹窗/toast/主题/i18n），不承载业务规则（PLUGIN-03、PLUGIN-05）。
- Registry 存储使用现有 `StoragePort` 的 `opencode.global.dat` 命名空间：local scope key `workspace-registry.v1`，非本地 scope key `<scope>\0workspace-registry.v1`；显式水合状态 `Waiting → Booted → BootedDirty → Ready`，仅 Ready 且 persists 时写入；persists=false 不读写真实存储；未选 Registry 时零 Registry 读写；切换 server 加载/重建对应 scope 文档并丢弃旧 scope 迟到回调（PLUGIN-01、REG-03、P1 决策）。
- 窄布局/窄窗口保持官方窄路径（不把自定义列表塞入窄抽屉）；回到标准宽度且模式为 Registry 时显示自定义列表；官方侧栏顶部动作、宽度拖拽/折叠/hover peek、标题栏与窗口控制保持不变（SET-05、SET-06）。

### Decided autonomously
- [现有实现基线] Q: "如何处理工作区中已有的未提交实现？" → Selected: "保留并逐项核对/补齐 Phase 2 缺口" — reversible: 仅审计与局部修补，可随时调整。
- [导航抽象] Q: "如何接入自定义列表导航？" → Selected: "复用 `NavSurface::Registry` 并在所有消费点穷举分派" — reversible: 局部枚举/分支改动，避免新导航抽象。
- [设置预览] Q: "第三卡片预览如何设计？" → Selected: "复用官方卡片预览样式并绘制可区分的 mini custom-sidebar 图示" — reversible: 仅视觉布局，可随时调整。
- [宿主适配] Q: "宿主接入采用什么结构？" → Selected: "现有薄 object-safe WorkspaceRegistryHost + StateSlots slot + 现有官方能力注入" — reversible: 适配层局部实现，不改核心数据模型。
- [存储门控] Q: "持久化如何实现？" → Selected: "现有 StoragePort + 每 scope 显式水合门（Waiting→Booted→BootedDirty→Ready），未选模式零读写" — reversible: 内部协调逻辑，后续阶段可基于同一接口扩展。
- [测试与证据] Q: "Phase 2 如何验证？" → Selected: "不新增 packages/desktop 自动化测试；记录模型/Story 与 build/check 证据，真实宿主持久化关口留给 Phase 3/5" — reversible: 验证流程约定，可复用现有 Story/构建证据。

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `packages/desktop/features/settings/src/new_navigation.rs`：`NavMode { Tabs, Sessions, Registry }`、`sidebar_sort`、`registry_list()`、序列化/解析回退与布局判断已存在
- `packages/desktop/features/settings/src/mode_card.rs`、`pages/sidebar_nav.rs`、`search/mod.rs`：三卡布局与搜索入口已接入
- `packages/desktop/features/settings/src/host.rs`、`lib.rs`：`SettingsHost` 与布局同步/open-sidebar 钩子
- `packages/desktop/apps/desktop/src/shell/tabs/actions.rs`、`navigation.rs`、`shell/view/sidebar.rs`、`shell/view/sidebar/selection/*`、`shell/view/mod.rs`：`NavSurface::Registry` 已加入并分派，含 `nav_order`/`nav_current`/选择/键盘导航/reveal 分支
- `packages/desktop/features/workspace-registry/src/view.rs`：Registry 列表视图、空态、A-1 `open_tabs_strip`、工作区/会话行、拖拽与键盘交互
- `packages/desktop/features/workspace-registry/src/lib.rs`、`host.rs`、`actions.rs`：`WorkspaceRegistryHost`、`storage_key(scope)`、`StateSlots` 状态、显式水合门与 scope generation 回调保护
- `packages/desktop/apps/desktop/src/workspace/registry.rs`、`kernel.rs`、`exports.rs`：桌面薄适配器、slot 注册与视图入口
- `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json`：新增文案键

### Established Patterns
- 官方 Tabs/Sessions 列表与侧栏外壳不复制到 feature crate；feature 只负责 Registry 列表内容与导航辅助，官方打开会话/草稿/标签流程通过 host 回调复用
- 运行期状态放 `Slot`/`StateSlots`（`WORKSPACE_REGISTRY`），`struct App` 字段数保持现有上限
- 设置持久化沿用 `settings.v3` 的 `navigation` 文档，仅新增 `mode = "registry"` 取值，不改其他字段
- 侧栏与设置视觉使用官方语义 token、现有卡片/icon/排版与 `DialogSize` 预设，无硬编码颜色或中文

### Integration Points
- `packages/desktop/apps/desktop/src/kernel.rs`：feature 注册、slot 与启动水合/事件 poll
- `packages/desktop/apps/desktop/src/shell/view/sidebar.rs`：顶部动作/侧栏 chrome 与 Registry 列表内容区接入
- `packages/desktop/apps/desktop/src/shell/tabs/{actions,navigation}.rs` 与 `shell/navigation/*`：官方导航 UID、焦点与选择分派
- `packages/desktop/apps/desktop/src/dialogs/settings/mod.rs` 与 `features/settings/src/host.rs`：布局卡选择、搜索定位、侧栏展开钩子与布局同步
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` 与 Story 索引/顺序：模型/Story 证据入口（Phase 1 已更新）
- `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json`：设置/侧栏/空态/Open tabs 文案

</code_context>

<specifics>
## Specific Ideas

- 用户选择 Open tabs strip 采用“纵向紧凑行首段”（小标题 + 紧凑行），不做横向 chip 条
- 设置卡片预览需与现有 Tabs/Sessions 卡片风格一致但图示明显不同，三张卡窄宽下不溢出
- 当 Custom sidebar 未选中时，官方 sidebar、session list、Project state、既有设置字段、存储读写与快捷键必须零变化；Registry 模式不落入 Tabs 语义
- 官方 `newNavigation.recent_list()/manual_list()` 的非导航调用点（通知、状态读取、分支/子代理、customize 等）需审计，避免 Registry 被默认当作 Tabs

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope. 既有延后项（`@` 短路径、add-after-auto-open、session waterline、目录可用性探测、孤立 `expanded` key 清理）继续按 PROJECT/REQUIREMENTS 保持延后；真实宿主持久化验收关口由 Phase 3/5 承担。

</deferred>

---

*Phase: 2-Custom Sidebar Layout Mode & Navigation Surface*
*Context gathered: 2026-12-27*
