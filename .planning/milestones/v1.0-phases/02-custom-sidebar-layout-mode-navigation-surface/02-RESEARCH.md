<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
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

### The Agent's Discretion
No separate Discretion section appears in `02-CONTEXT.md`; implementation details consistent with the locked decisions (card preview geometry details, Story/live observation placement, small local edits, audit findings below) are research/planning discretion.

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope. 既有延后项（`@` 短路径、add-after-auto-open、session waterline、目录可用性探测、孤立 `expanded` key 清理）继续按 PROJECT/REQUIREMENTS 保持延后；真实宿主持久化验收关口由 Phase 3/5 承担.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PLUGIN-01 | Default-off; when Custom sidebar is not selected, official sidebar/list/Project state/settings/storage/shortcuts have zero change and zero Registry reads/writes | `registry_enabled()` gates `hydrate_scope`/`sync_spelling`; `drain_scroll` and picker callbacks check enabled; `settings/new_navigation` default `Tabs`. Audit that `registry::stamp`/view never run outside Registry; verify with fixture/live storage observation. |
| PLUGIN-03 | Thin object-safe `WorkspaceRegistryHost` adapter projecting active scope/platform/clock/persists/route/tab/StoragePort/picker/open-draft/open-session/focus-open-tab/snapshot/UI capabilities, no business rules | `host.rs:78-120`, `workspace/registry.rs:178-344`; current adapter has filtering/title-fallback/flow-duplication issues (`G5`) to audit or move into feature. |
| PLUGIN-04 | Do not change official project/session state machines or existing settings semantics; only setting change is SET-02; Registry mutations write only independent document | `new_navigation.rs:9-15` adds value; `lib.rs:445-451` maps layout; Registry writes isolated via `storage_key`; audit non-nav `home_search`/`uses_drafts_section` changes (`G4`). |
| PLUGIN-05 | Minimal existing-file touch surface; do not copy/fork official `shell/navigation` list/session row/status/modal/routing into feature | Feature crate view owns only Registry rows/strip/dialogs; App adapter delegates official projection/actions; keep fixes local to `features/settings`, `shell` match branches, `workspace/registry.rs`, `features/workspace-registry/src/{view,lib}.rs`. |
| SET-01 | Third Layout card named Custom sidebar / 自定义侧边栏 alongside Tabs/Sidebar with same card/selection/keyboard/focus | `mode_card.rs:22-23,100-112,146-158`, `sidebar_nav.rs:30-44`; use existing `card`/`group`, `Sketch::Registry`, `NavMode::ALL`. |
| SET-02 | Persist `newNavigation.mode = "registry"`; existing values unchanged; unknown/missing fallback to official default; do not overwrite `sidebar_sort`/settings; Registry -> vertical layout | `new_navigation.rs:9-15` value; `prefs.rs:56-65` parse default; `new_navigation.rs:236-265` legacy decode; `lib.rs:445-451` layout. |
| SET-03 | Selecting Custom sidebar enters vertical sidebar (expands collapsed); switching away restores official view; switching back retains Registry state | `pick_mode`/`open_sidebar` ordering is currently broken from Tabs with collapsed sidebar (`G1`); fix ordering then verify switch away/back. |
| SET-04 | Search finds layout option via title/description/keywords and reveals/scroll-centers layout row | `search/mod.rs:296-301` keywords; i18n `navigation.setting.mode.registry.keywords`; `sidebar_nav.rs:45-55` row key `settings-navigation-mode` maps to `setting-settings-navigation-mode`; verify en/zh queries. |
| SET-05 | Reuse official sidebar shell (top actions, drag/collapse/hover peek, titlebar, window controls); only list content below actions replaced | `sidebar.rs:358` shows actions for Registry; `sidebar.rs:485-492` replaces only `list`; `sidebar.rs:285-291` keeps official stamp boundary. Verify top actions/search and Home behavior (`G4`). |
| SET-06 | Narrow layout/window keeps official narrow path; standard width with Registry shows custom list | `tabs/actions.rs:769-773` narrow precedes Registry; `narrow.rs:480-481`; `sidebar.rs:485-492` Registry branch only at standard width. Verify resize/narrow path live. |
| UI-01 | Custom mode replaces list content with Registry list, preserves top actions; A-1 Open tabs strip as compact vertical rows at top; empty-state with strip/Add local folder; no auto workspace/Ungrouped; row keyboard/focus | `view.rs:45-174` empty/strip/list order; `view.rs:241-318` strip; `view.rs:629-689` focus order/keys; `lib.rs:303-342` UID order. See `G2`, `G3`, `G6`, and pass checklist below. |
| VIS-03 | New card preview distinguishable; three cards align/squeeze correctly at narrow widths; existing card size/state/focus reused | `mode_card.rs:100-112` folder+indented-session preview; `mode_card.rs:146-158` `flex_wrap`/`rows_wrap`; `card` at 39-65 uses narrow padding; verify narrow tree/live. |
| X-01 | Avoid whole-list rebuild on streaming/other-server changes; bounded caches; no extra polling/wakeups; sidebar/tab switching instant | Registry `stamp` in `workspace/registry.rs:62-99` and `sidebar.rs:294-345`; missing Registry scroller gutter (`G2`); audit stamp inputs and verify streaming/other-server non-invalidation. |
| X-04 | New copy in en base + zh keys, no hardcoded Chinese, preserve official key values | `crates/opencode-i18n/locales/rune/{en,zh}.json` additions; all `t!` references in `features/workspace-registry`/settings; `tables-check` guardrail verifies locale consistency. |
| REQ-layout-settings-entry | Settings → Preferences → General → Layout entry at marked location | `sidebar_nav.rs:27-55` rendered via General preferences; `setting_at` key; verify General page Story/live and search reveal. |
</phase_requirements>

# Phase 2: Custom Sidebar Layout Mode & Navigation Surface - Research

**Researched:** 2026-12-27
**Domain:** OpenCode Rune desktop (Rust) — settings layout mode, sidebar navigation surface, feature-crate host adapter
**Confidence:** MEDIUM-HIGH for code-audited gaps; build check observed; no real-host persistence or visual observation run in this research.

## Summary

The working tree already contains a **large uncommitted Phase 2+ baseline** (working tree `git diff HEAD`/status): `features/settings` gained `NavMode::Registry`, `Sketch::Registry`, search keywords and `open_sidebar`; shell gained `NavSurface::Registry` dispatch across sidebar/tabs/selection/pinned/navigation; `features/workspace-registry` and `apps/desktop/src/workspace/registry.rs` implement the Registry view, A-1 Open tabs strip, host trait adapter and hydration gate; i18n keys exist in `en`/`zh`. Phase 1's committed files remain the model/path/Story baseline. Per locked decision, **retain and patch this baseline, do not rewrite it**.

The baseline is buildable (`cargo check -p opencode-desktop --offline` passed this session) and most A-1/Registry core behavior is present and consistent with `UI-SPEC`. However, the audit found **two definite user-visible/contract bugs** worth fixing before declaring Phase 2 complete:

1. **G1 (High):** `pick_mode` calls `host.open_sidebar(tx)` **before** `host.sync_tab_layout(tx)`. Coming from top Tabs with the sidebar collapsed, `toggle_sidebar` no-ops because `shows_sidebar()` is still false; `sync_tab_layout` then switches to vertical layout but leaves the sidebar collapsed. This violates SET-03 (and Phase 2 criterion 1).
2. **G2 (Medium):** The Registry region stamp does not include the Registry scroller's native gutter state (`scroller::gutter(view::scroll_key(scope))`), unlike the existing sidebar gutter inputs; scrollbar appear/disappear can miss a rebuild boundary required by X-01/UI-SPEC.

Additional medium/low findings: A-1 blank session title fallback currently prefers stale `tab.title` over `rune.session.untitled` (`G3`); two non-`NavSurface` predicate changes (`home_search` and `uses_drafts_section`) likely over-apply Sessions semantics to Registry (`G4`); the thin adapter contains filtering/title fallback and duplicates official `open_session` flow (`G5`); the both-empty branch skips the `registry-list-content` container (`G6`). Everything else required by Phase 2 is already wired or needs verification rather than redesign.

**Primary recommendation:** Plan three small, reviewable workstreams: (a) settings selection hook + predicate audit (`finished` after G1/G4 decisions), (b) Registry stamp/A-1 projection refinements (G2/G3/G6), (c) adapter-thinness + evidence pass. Do not introduce new abstractions, tests, dependencies or Phase 3 lifecycle changes; leave real-host persistence gate to Phase 3/5.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| Layout mode values, serialization, search keywords, third card | Settings feature crate (`features/settings`) | Desktop Settings host (`dialogs/settings`, `shell/nav/layout_state`) | Existing settings domain owns `NavMode`, cards, search index; App host applies layout/open-sidebar effects. |
| Shell layout transition, sidebar open/collapse, top actions, narrow path | Desktop shell (`apps/desktop/src/shell`) | Settings feature via `SettingsHost` callbacks | Official shell owns `TabLayout`, sidebar chrome, actions and width/peek; Registry only replaces list content. |
| `NavSurface` dispatch, nav order/current/visit/selection, pinned shortcut suppression | Desktop shell (`shell/tabs`, `shell/view/sidebar`, `shell/navigation`) | Registry feature helpers (`nav_order`, `unread_uids`, `reveal_uid`) | `NavSurface` is an App-level navigation contract; feature provides Registry-specific order/reveal, shell dispatches exhaustively. |
| A-1 Open tabs strip data (active-server tabs, official order, titles, active flag) | Desktop adapter (`workspace/registry.rs` `open_tabs_snapshot`) | Feature view (`workspace-registry/src/view.rs`) renders compact rows | Adapter projects official tab state (`Tab`, pins/sections, route/active tab); feature owns strip presentation and no Registry writes on activation. |
| Registry document, path identity, hydration state machine, mutation/projection rules | Feature crate (`features/workspace-registry`) | Desktop adapter (`workspace/registry.rs`) | All Registry rules and per-scope phase state live in isolated crate; adapter only binds `StateSlots` and official capabilities. |
| Official storage reads/writes, per-scope keys and scope switching | Desktop adapter + feature `State` / `host.rs` | Official `crate::storage` / `StoragePort` | Key naming and gating are shared boundary; adapter exposes read/write, feature enforces waiting/booted/dirty/ready and scope/generation checks. |
| Sidebar row status/time projection and session rows | Feature crate projection/view | Desktop adapter projects official read-only status DTO | P2/D7: host uses official `cached_or_collect_input`; feature maps `RegistryStatus`/time and renders rows; avoid duplicating official status derivation. |
| Settings search index and locale keys | Settings feature crate (`features/settings/src/search`) | Rune i18n locale JSON | Existing search/index/reveal mechanism; no separate Registry settings page or search UI. |
| Evidence/Story and build checks | `stories/*` modules + build scripts | Real host (Phase 3/5 only) | `packages/desktop` forbids automated tests; model/Story and build/check evidence are Phase 2, real-host persistence is deferred. |

## Standard Stack

### Core
| Library / crate | Version | Purpose | Why Standard |
|-----------------|---------|---------|--------------|
| `opencode-feature-workspace-registry` | path crate `0.0.1` | Isolated Registry model, state, host trait, view, dialogs, time projection, actions | Phase 1/2 isolated feature crate; only existing layer/Rune dependencies. `[VERIFIED: packages/desktop/features/workspace-registry/Cargo.toml:1-17]` quote: `opencode-i18n`, `opencode-kernel`, `opencode-kit`, `opencode-ui`, `rune.workspace`, `rune-kit.workspace`, `rune-theme-opencode.workspace`, `serde_json.workspace`. |
| `rune` / `rune-kit` / `rune-theme-opencode` | pinned workspace deps (unchanged) | UI primitives, Kit widgets, palette/icons | Existing desktop UI stack; no version changes allowed. |
| `opencode-ui` | workspace path | `Pal`/`kit`, `FocusExt`, widgets, `scroller`, `DialogSize`, toasts/popup | Existing design system; Registry view must stay on semantic tokens and shared primitives. |
| Existing `opencode-i18n` locales | `crates/opencode-i18n/locales/rune/{en,zh}.json` | New `navigation.setting.mode.registry*` and `rune.registry.*` copy | At least `en` base + `zh` keys; `tables-check` protects key consistency. |

### Supporting
| Library / crate | Version | Purpose | When to Use |
|-----------------|---------|---------|-------------|
| Desktop shell (`apps/desktop`) | workspace | `NavSurface::Registry` dispatch, `SettingsHost::open_sidebar`, layout sync, App adapters | Put App-owned dispatch/host wiring here; only small local edits. |
| Settings feature (`features/settings`) | workspace | Third card, `NavMode::Registry`, search entry, settings persistence | Settings-only behavior and search index. |
| Existing `opencode-ui::scroller` | workspace | Registry list scrolling | Only vertical scroll container; no hand-rolled scroll. |
| Existing fixture/Story harness | workspace | Model/Story evidence | No automated tests under `packages/desktop`. |

**Installation:** No new packages or manifests. `features/workspace-registry/Cargo.toml` already lists existing workspace/path crates only. `[VERIFIED: packages/desktop/features/workspace-registry/Cargo.toml:9-17]` quote above.

### Package Legitimacy Audit

No external packages are added or changed in Phase 2; and the feature crate depends only on existing workspace/path crates. Package Legitimacy Gate is **not triggered**. If any implementation proposes a new third-party crate, reject it: PLUGIN-08/PLUGIN-04/05 forbid new dependencies in this core feature.

## Codebase Baseline (Observed Working Tree)

- HEAD contains Phase 1 commits (latest `030bf97c6c`); current working tree has uncommitted modifications in `features/settings`, `shell/tabs`, `shell/view`, `shell/nav`, `workspace/system/notifications.rs`, `workspace/servers/adapter.rs`, i18n, and untracked `features/workspace-registry/*` plus `apps/desktop/src/workspace/registry.rs` and planning/design docs. Retain these; do not reimplement.
- Observed build check this session: `cargo check -p opencode-desktop --offline` passed with only pre-existing warnings. This is build/check evidence, **not** real-host persistence or visual evidence.
- Baseline is consistent with the Phase 1 model/path/Story contract; Phase 2 changes required by this research are small edits in existing baseline files, not rewrites.

## Concrete Findings, Gaps & Audit

### G1 — High: `pick_mode` opens the sidebar before the layout target switches to Vertical

**Files:** `features/settings/src/pages/sidebar_nav.rs:16-23`, `apps/desktop/src/shell/tabs/actions.rs:385-389`, `apps/desktop/src/shell/narrow.rs:478-482`, `apps/desktop/src/shell/nav/layout_state.rs:330-344`.

`pick_mode` order is currently:

```rust
let previous = host.settings().new_navigation.mode;
change_settings(host, |x| x.new_navigation.mode = mode);
if mode == NavMode::Registry && previous != NavMode::Registry {
    host.open_sidebar(tx);
}
host.sync_tab_layout(tx);
```
`[VERIFIED: packages/desktop/features/settings/src/pages/sidebar_nav.rs:16-23]`

`open_sidebar` delegates to `toggle_sidebar`, which returns early while `shows_sidebar()` is false:

```rust
pub fn open_sidebar(&mut self, tx: &mut Tx) {
    if !*self.sidebar_open {
        self.toggle_sidebar(tx);
    }
}
```
`[VERIFIED: packages/desktop/apps/desktop/src/shell/nav/layout_state.rs:330-335]`

```rust
pub(crate) fn toggle_sidebar(&mut self, tx: &mut Tx) -> bool {
    if !self.shows_sidebar() {
        return false;
    }
```
`[VERIFIED: packages/desktop/apps/desktop/src/shell/tabs/actions.rs:385-389]`

```rust
pub fn shows_sidebar(s: &App) -> bool {
    s.tab_layout().has_sidebar() && !narrow(s)
}
```
`[VERIFIED: packages/desktop/apps/desktop/src/shell/narrow.rs:478-482]`

`sync_tab_layout` is what calls `self.layout.motion.switch(layout, ...)` after `crate::registry::sync(self)`:

```rust
pub fn sync_tab_layout(&mut self, tx: &mut Tx) {
    crate::model_prefs::ensure_layout_stores(self);
    crate::registry::sync(self);
    let layout = self.settings.effective_tab_layout();
    if !self.layout.motion.switch(layout, *self.clock) {
        return;
    }
    ...
}
```
`[VERIFIED: packages/desktop/apps/desktop/src/shell/nav/layout_state.rs:339-354]`

**Impact:** selecting Custom sidebar from Tabs with `sidebar_open == false` leaves the sidebar collapsed; `open_sidebar` no-ops while current layout is still Horizontal, then `sync_tab_layout` switches to Vertical without reopening. From Sessions (already Vertical) it happens to work. Violates SET-03 and Phase 2 success criterion 1.

**Recommended fix:** switch layout target first, then open if needed:
```rust
change_settings(host, |x| x.new_navigation.mode = mode);
host.sync_tab_layout(tx);
if mode == NavMode::Registry && previous != NavMode::Registry {
    host.open_sidebar(tx);
}
```
Verify from Tabs (sidebar collapsed), Sessions (collapsed), and when `sync_tab_layout` takes its early-return same-layout path.

---

### G2 — Medium: Registry stamp omits the Registry scroller gutter input

**Files:** `apps/desktop/src/workspace/registry.rs:62-99`, `apps/desktop/src/shell/view/sidebar.rs:281-345`.

Registry stamp hashes Registry state, nav surface, server, tabs/route/settings/source versions, minute clock, drafts restore stamp, pins/sections, servers/runtime/home/owners and session inputs:

```rust
pub(crate) fn stamp(s: &App) -> u64 {
    let _ = s.kernel.slots.get(&WORKSPACE_REGISTRY);
    ...
    let server = crate::servers::runtime::active(s);
    let mut h = DefaultHasher::new();
    (
        s.kernel.slots.cell_id(&WORKSPACE_REGISTRY),
        s.kernel.slots.version(&WORKSPACE_REGISTRY),
        s.nav_surface() as u8,
        server.as_str(),
        Tracked::version(&s.tabs),
        Tracked::version(&s.route),
        Tracked::version(&s.settings),
        Tracked::version(&s.source),
        s.now_minute_ms(),
        crate::shell::navigation::drafts::drafts_restore_stamp(s),
    )
        .hash(&mut h);
    ...
}
```
`[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:65-98]`

The sidebar `region_inputs` hashes native gutters only for the official list, sections and plugin footer keys:

```rust
[crate::shell::navigation::list::SCROLL_KEY, crate::tabs::sections::SCROLL_KEY, "plugin-sidebar-footer-scroll"]
    .map(|key| opencode_ui::scroller::gutter(key) > 0.0),
```
`[VERIFIED: packages/desktop/apps/desktop/src/shell/view/sidebar.rs:342-343]`

Registry's scroller key is `view::scroll_key(scope)` (`workspace-registry-scroll:<scope>`) and is not in that fixed list; `registry::stamp` also never hashes its gutter. `sidebar_sessions_stamp` uses that stamp for the sidebar region: `NavSurface::Registry => (4, crate::registry::stamp(s), 0)` `[VERIFIED: packages/desktop/apps/desktop/src/shell/view/sidebar.rs:285-291]`.

**Impact:** when the Registry list's native scrollbar appears/disappears after layout, the sidebar region may not rebuild; UI-SPEC explicitly lists scrollbar gutter among Registry region inputs and X-01 requires correct recycling/cache boundaries. Also confirm reduced-motion/pointer mode inputs (if not already propagated through tracked reads) while touching this tuple.

**Recommended fix:** include `opencode_ui::scroller::gutter(view::scroll_key(&scope)) > 0.0` (using active scope) in `registry::stamp`/sidebar region inputs. Keep the stamp narrow: do not hash full streaming content.

---

### G3 — Medium: Open-tab session empty title falls back to stale `tab.title`, not `rune.session.untitled`

**Files:** `apps/desktop/src/workspace/registry.rs:356-371`, `features/workspace-registry/src/view.rs:261-268`.

Adapter currently does:

```rust
let info = app.session_untracked(&tab.id);
let title = info
    .map(|session| session.title.to_string())
    .filter(|title| !title.trim().is_empty())
    .unwrap_or_else(|| tab.title.clone());
```
`[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:361-366]`

Feature strip expects an empty title to select the fallback based on kind:

```rust
let title = if tab.title.trim().is_empty() {
    match tab.kind {
        OpenTabKind::Draft => t!("command.session.new").to_owned(),
        OpenTabKind::Session => t!("rune.session.untitled").to_owned(),
    }
} else {
    tab.title.clone()
};
```
`[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:261-268]`

**Impact:** if a loaded saved session has an empty/whitespace title while its tab still carries a non-empty cached `tab.title`, the strip displays the stale tab title instead of `rune.session.untitled`, contradicting UI-SPEC copy contract (empty saved session title → `rune.session.untitled`).

**Recommended fix:** when `session_untracked` returns `Some(session)`, use `session.title.to_string()` (leave empty for feature fallback); only use `tab.title` when session metadata is absent. Draft handling can keep `draft_title` (it already resolves blank to `command.session.new`). Verify with a blank-title saved session fixture/live observation.

---

### G4 — Medium: Non-`NavSurface` predicate audit — two Registry additions look broader than "only list content changes"

**Files:** `features/settings/src/lib.rs:439-443`, `shell/tabs/actions.rs:430-434,460-485`, `workspace/system/notifications.rs:494-504`.

`home_search` was changed to include Registry:

```rust
pub fn home_search(&self) -> bool {
    self.new_navigation.recent_list() || self.new_navigation.registry_list()
}
```
`[VERIFIED: packages/desktop/features/settings/src/lib.rs:439-443]`

Its own doc says this mode exists because **“the sidebar has no Search button”**. But Registry keeps top actions (`show_actions = s.nav_surface() != NavSurface::Sessions` `[VERIFIED: packages/desktop/apps/desktop/src/shell/view/sidebar.rs:356-359]`), including the Search sessions action. Enabling `home_search` in Registry changes official Home search UI/behavior outside the replaced list area. **Recommendation:** revert `home_search` to `recent_list()` only unless the planner/user explicitly wants Home search in Registry; verify SET-05 “only list content replaced”.

`uses_drafts_section` was changed to include Registry:

```rust
pub(crate) fn uses_drafts_section(&self) -> bool {
    self.settings.new_navigation.recent_list() || self.settings.new_navigation.registry_list()
}
```
`[VERIFIED: packages/desktop/apps/desktop/src/shell/tabs/actions.rs:430-434]`

It is not just cosmetic: `open_draft_tab` reuses/prunes empty drafts when true (doc lines 460-485 `[VERIFIED: packages/desktop/apps/desktop/src/shell/tabs/actions.rs:460-485]`), and notifications use it to choose session-list eligibility (`session_alert_title`: `if !self.uses_drafts_section() { ... }` `[VERIFIED: packages/desktop/apps/desktop/src/workspace/system/notifications.rs:498-504]`). A-1 explicitly requires **all** open drafts including blank/contentful tabs to remain visible in the strip, unlike Sessions list which omits inactive empty drafts. **Recommendation:** revert Registry out of `uses_drafts_section` (use `recent_list()` only) unless the user explicitly approves Sessions-like draft pruning/notification semantics for Registry; verify repeated “New session” keeps/showcases blank drafts in A-1 strip and notifications follow Tabs semantics.

Other audited non-nav call sites:
- **Keep / needed:** `session/meta/status.rs:502-505` `needs_inbox_requests = nav.recent_list() || nav.registry_list()` supports status/inbox projection for Registry rows. `[VERIFIED: packages/desktop/apps/desktop/src/session/meta/status.rs:502-505]`
- **Keep / needed:** `workspace/system/notifications.rs:390-393` opens Registry reveal after notification click. `[VERIFIED: packages/desktop/apps/desktop/src/workspace/system/notifications.rs:388-394]`
- **Keep / verify:** `workspace/servers/adapter.rs:310-313` `nav_recent_list_sidebar_shown` includes Registry so sidebar snapshot updates while shown. `[VERIFIED: packages/desktop/apps/desktop/src/workspace/servers/adapter.rs:310-313]`
- **Audit:** `shell/view/composer.rs:164-169` `sidebar_shows_draft_title` is Sessions-only `[VERIFIED: packages/desktop/apps/desktop/src/shell/view/composer.rs:164-169]`. Because A-1 strip shows the draft title in Registry, decide whether this predicate should also include Registry or remain false; verify draft typing/title refresh and composer cached region behavior.
- **Sessions-only branches intentionally exclude Registry:** `shell/tabs/sections`, `shell/navigation/list.rs`, `shell/navigation/hide.rs`, `shell/view/sidebar/rows.rs`, official selection `collect_items` (confirmed disabled for Registry in `selection/model.rs:140-145` and `selection/mod.rs:106-111`). `recently_closed` falls to `"new"` anchor because Registry != Sessions and Registry has the `new` top action. Do not change these unless live evidence shows a regression.

---

### G5 — Medium/Low: Thin adapter business-rule audit

The trait boundary is object-safe and slot-backed (`StateSlots` `WORKSPACE_REGISTRY`), and `store_key` follows REG-03 (`workspace-registry.v1` vs `<scope>\0workspace-registry.v1`):

```rust
pub fn storage_key(scope: &ServerScope) -> String {
    if scope.as_str() == ServerScope::LOCAL {
        return "workspace-registry.v1".to_owned();
    }
    let mut key = String::with_capacity(scope.as_str().len() + 1 + "workspace-registry.v1".len());
    key.push_str(scope.as_str());
    key.push(opencode_kit::servers::key::SCOPE_SEPARATOR);
    key.push_str("workspace-registry.v1");
    key
}
```
`[VERIFIED: packages/desktop/features/workspace-registry/src/host.rs:123-132]`

Audit items that conflict with PLUGIN-03/05 “adapter carries no business rules” or duplicate official flow:

1. **Filtering lives in adapter:** `session_rows` filters in `workspace/registry.rs`:
   ```rust
   .filter(|row| row.server == *server && row.parent_id.is_none() && !row.archived)
   ```
   `[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:317-329]`
   The feature `project.rs` already owns directory grouping/sort/cap; the root/non-archived/same-server rule (UI-03) should either be moved into feature projection or explicitly documented as accepted official-shape projection. Note this is Phase 3/4 session projection scope; do not expand Phase 2 work into session interactions, but avoid adding new business rules to the adapter.
2. **Duplicated official open flow:** adapter `open_session` manually does `with_server` + `clear_home_search` + `open`:
   ```rust
   fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx) {
       crate::servers::runtime::with_server(self, server, |s| {
           s.clear_home_search(false, tx);
           s.open(session_id, tx);
       });
   }
   ```
   `[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:243-248]`
   Official `ProjectsHost::open_session` already performs the `with_server` + `open` flow; prefer delegating to `ProjectsHost::open_session` if `clear_home_search` is not a required official step, or document why the extra call is needed. This is a thinness cleanup, not a Phase 2 blocker.
3. **Known platform limitation:** `host_platform` still returns `HostPlatform::current()` `[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:27-30]`, whose path docs explicitly call it a Phase 1 compile-target fallback for missing per-server platform source `[VERIFIED: packages/desktop/features/workspace-registry/src/path.rs:22-39]`. No active-server platform source was found in this research; keep the known limitation documented and do not claim remote cross-OS path correctness in Phase 2 evidence.
4. **Open-tabs projection is acceptable host projection:** comment documents official order — pinned sessions/groups, then section-listed, then remaining tabs `[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:266-268]`. Keep this in adapter; only fix G3 title fallback and consider shared closing-tab filter consistency.

**Hydration/scope gate audit (looks correct at code level):**
- `hydrate_scope` implements `Waiting → Booted → BootedDirty → Ready`; `!persists()` creates in-memory `Ready` without reading; BootedDirty promotes and writes once when storage becomes ready `[VERIFIED: packages/desktop/features/workspace-registry/src/lib.rs:54-157]`.
- `poll` only hydrates/syncs spelling when `host.registry_enabled()`; `drain_scroll` checks `registry_enabled()` and only writes when `persists && scope_state.phase.is_ready()` `[VERIFIED: packages/desktop/features/workspace-registry/src/lib.rs:159-204,260-294]`.
- Picker callbacks check active scope, generation and `registry_enabled()` `[VERIFIED: packages/desktop/features/workspace-registry/src/actions.rs:312-324]`; `drain_picked` drops pending completions whose scope/generation is stale `[VERIFIED: packages/desktop/features/workspace-registry/src/lib.rs:206-233]`.
- These are code-audit observations only; **real-host persistence/restart proof remains Phase 3/5**.

---

### G6 — Low: Both-empty branch bypasses `registry-list-content` container

`view.rs` wraps normal content in `.key("registry-list-content")`, but returns bare `empty_state` when both visible rows and tabs are empty:

```rust
let content = if visible.is_empty() && tabs.is_empty() {
    empty_state::<H>(s, p)
} else {
    let mut body = col().key("registry-list-content").w_full().gap(ROW_GAP).pb(10.0);
```
`[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:70-78]`

UI-SPEC §4 describes `registry-list-content` as the list content column with `gap(3.0) pb(10.0)`. For Rune tree parity and UI checker keys, wrap the both-empty state in the same `registry-list-content` column (or confirm UI checker only requires `registry-empty`). Not functional, but cheap to align.

## A-1 / Navigation Baseline Pass Checklist

These requirements are already satisfied in the working tree (keep them while patching G1–G6):

- **A-1 placement/visibility:** strip renders first in `registry-list-content`, only when `tabs` non-empty; empty rows + tabs renders strip + `empty_state`; no tabs + rows renders rows + bottom add row; both empty renders empty state only `[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:70-138]`.
- **A-1 tab projection:** adapter snapshots active server's visible tabs in official order with tab UID, kind, directory, title, active flag; pinned groups/sections included; all tabs filtered by active server `[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:254-304,346-381]`.
- **A-1 row visuals/activation:** compact 28pt rows with 14pt EDIT/COMMENT icons, 13/440 title `Direction::Auto` + `truncate_fade`, active `p.pressed`, `focus_inset`/`hover_group_focus`; row key `registry-row-open-tab:<tab_id>`; click calls `focus_open_tab` (dev ⇒ `App::select_tab`) `[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:241-318]`, `[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:250-252]`.
- **Open-tab active main key:** `active_main_tab_key` maps Registry current tab to `registry-row-open-tab:{uid}` `[VERIFIED: packages/desktop/apps/desktop/src/shell/view/mod.rs:775-785]`, matching the strip's row key (`view.rs:37-39`).
- **Nav surface precedence & order:** `nav_surface` returns `Narrow` first, then `Registry`, otherwise official Sessions/Tabs; `nav_order` maps Registry to `crate::registry::nav_order`; `App::nav_order` strips closing UIDs `[VERIFIED: packages/desktop/apps/desktop/src/shell/tabs/actions.rs:769-785]`. `registry::nav_order` puts strip tabs first, then expanded workspace session UIDs with `seen` dedupe so each official UID enters at most once `[VERIFIED: packages/desktop/features/workspace-registry/src/lib.rs:303-342]`.
- **Navigation visits/reveal/current:** Registry branches exist in `visit_nav_uids`, `adjacent_nav_uid`, `commit_navigation` reveal, `select_unread`; `nav_current` resolves Root session/session UID and handles settings/narrow `[VERIFIED: packages/desktop/apps/desktop/src/shell/tabs/navigation.rs:117-134,187-194,241-254,391-428]`, `[VERIFIED: packages/desktop/apps/desktop/src/shell/tabs/actions.rs:788-799]`.
- **Multi-select/pinned shortcut suppression:** selection `enabled` excludes Registry; `collect_items` returns empty for Registry; pinned `owned_shortcut_uids` returns empty for Registry `[VERIFIED: packages/desktop/apps/desktop/src/shell/view/sidebar/selection/mod.rs:106-111]`, `[VERIFIED: packages/desktop/apps/desktop/src/shell/view/sidebar/selection/model.rs:140-145]`, `[VERIFIED: packages/desktop/apps/desktop/src/shell/view/sidebar/pinned_area/split.rs:86-134]`.
- **Row focus order/keys:** `focus_order` is panel-open-tabs → each visible workspace header → its expanded session rows; `on_row_key` handles Home/End/Up/Down with `scroll_into_view_in` and focus; Enter/Space from `press_on_return`; row keys match `workspace:{key}` / `session:{key}:{id}` / `open-tab:{tab_id}` `[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:629-689]`.
- **Settings persistence/fallback:** `NavMode::Registry => "registry"`; `parse` defaults unknown/missing to Tabs; `from_json` preserves legacy side-tabs migration and only changes mode/sidebar_sort for that legacy shape `[VERIFIED: packages/desktop/features/settings/src/new_navigation.rs:9-15]`, `[VERIFIED: packages/desktop/features/settings/src/prefs.rs:56-65]`, `[VERIFIED: packages/desktop/features/settings/src/new_navigation.rs:236-265]`; `effective_tab_layout` maps Registry to Vertical `[VERIFIED: packages/desktop/features/settings/src/lib.rs:445-451]`.
- **Settings search/copy:** search entry `settings-navigation-mode` adds keywords including `custom sidebar`, `custom-sidebar`, `workspace registry`, `workspace-registry` plus `navigation.setting.mode.registry.keywords` `[VERIFIED: packages/desktop/features/settings/src/search/mod.rs:296-301]`; i18n keys exist in en/zh with required labels/fallbacks/states (verified via `crates/opencode-i18n/locales/rune/{en,zh}.json` diff).

## Architecture Patterns

### Pattern: Feature-owned logic, App-owned official projection
Keep Registry document/mutations/view/strip rendering in `features/workspace-registry`. Keep App-specific state exposure in `apps/desktop/src/workspace/registry.rs` implementing `WorkspaceRegistryHost` and registering overlays/slot/poll exactly as current `RegistryFeature::register`. Do not add `struct App` fields or feature imports.

### Pattern: `NavSurface` exhaustive dispatch
Every match on `NavSurface` must explicitly handle `Narrow`, `Tabs`, `Sessions`, `Registry`. Registry branches call `crate::registry::{view, stamp, nav_order, unread_uids, reveal}` or explicitly suppress official-only behavior (selection, pinned numbering). Preserve `Narrow` precedence. Check non-`NavSurface` predicates (`recent_list`/`manual_list`) as `G4`.

### Pattern: Stable official UID navigation
Registry row/focus keys:
- `open-tab:<official tab UID>` (rendered key `registry-row-open-tab:<uid>`)
- `workspace:<directory_key>`
- `session:<directory_key>:<session id>` (rendered key `registry-row-session:<dir_key>:<id>`)

`directory_key` is REG-02 normalized key; official UIDs are `Tab::uid` / `session_uid`; `nav_order` dedupes so strip position wins and duplicate workspace session rows stay focusable-but-not-UID-navigable.

### Pattern: Per-scope hydration gate
`State.scopes` stores `ScopeState` per `ServerScope`; `Phase` is `Waiting/Booted/BootedDirty/Ready`; scope switch bumps old generation, closes stale dialogs, drops stale pending picks; writes occur only in `Ready && persists()`. Keep `StateSlots` `WORKSPACE_REGISTRY`; no new App fields.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Sidebar shell/top actions/width drag/peek/titlebar | Custom sidebar chrome or copy of official sidebar | Existing `shell/view/sidebar.rs` + `NavSurface::Registry` list branch only | SET-05/06/PLUGIN-05; official behavior must remain untouched. |
| Settings card/radio/focus/search/reveal | New Registry settings page/custom radio/search | Existing `mode_card`, `NavSwitcher`, `search` index/reveal | Existing card sizing/focus/reveal semantics; search keywords/config already wired. |
| Open tabs activation/tab ordering | Custom tab open/focus/session creation | Adapter `open_tabs_snapshot` + official `App::select_tab` via `focus_open_tab`; official tab order | A-1 no session/project/Registry mutation; official UID semantics. |
| Session status derivation | Recompute failed/approval/input/working/unread from session counts/titles | Official read-only `cached_or_collect_input` → `RegistrySession.status` | P2/D7 approved; avoid copying official status machine. |
| Storage/hydration/writes | `std::fs`, custom global store, per-row writes | Feature hydration gate + adapter `crate::storage`/`StoragePort` per `storage_key(scope)` | REG-03/P1 gate and isolation; fixture no writes. |
| Path identity | `std::path`/filesystem canonicalization | Existing `path.rs` syntactic `normalize_directory`/`directory_key` | REG-02 alias/case/whitespace contract; Phase 1 verified. |
| Scrolling | Manual scroll math/scrollbar | `opencode_ui::scroller` + `scroll_key(scope)` + existing scroll restore/coalescing | UI-SPEC/X-01; avoid duplicate scroll state. |

## Common Pitfalls

1. **Calling `open_sidebar` before layout target updates (G1).** Fix order and test from Tabs with collapsed sidebar, Sessions with collapsed sidebar, and same-layout switch.
2. **Over-broad non-nav predicates (G4).** Adding Registry to `uses_drafts_section`/`home_search` changes official behavior outside list content and can prune blank drafts that A-1 expects to show; audit each predicate and prefer official Tabs behavior when ambiguous.
3. **Missing untracked region inputs (G2).** Native gutter measurements happen after layout; include Registry scroller gutter in stamp/region inputs or scrollbar appearance can stale the list.
4. **Projection fallbacks that mask empty data (G3).** Do not substitute stale tab metadata for a loaded session with an empty title; let feature fallback choose `rune.session.untitled` / `command.session.new`.
5. **Accidentally treating Registry as Sessions in navigation.** `nav_surface` Registry branch must be explicit; `Narrow` must win; do not let Registry fall into `Tabs` paths (`nav_current`, `nav_order`, `selection`, `sections`) or copy official list code.
6. **Writing Registry when disabled or pre-hydration.** `registry_enabled()`, `persists()`, `phase.is_ready()`, and active scope/generation checks must remain at every write path; real storage gate is Phase 3/5 evidence, not a reason to weaken code gating.
7. **Editing Phase 3/4/5 baseline or adding tests/packages.** Do not modify `model.rs`/`path.rs` semantics, session event/status/time implementations, dialogs unless a Phase 2 bug requires it, and never add automated test files or new dependencies under `packages/desktop`.
8. **Hardcoded colors/Chinese/absolute personal paths.** Use `Pal`/`kit` tokens, `t!` keys, and neutral fixture paths (`D:\work\alpha`, `/work/alpha`).

## Recommended Plan Decomposition

1. **Plan 02-01 — Settings selection hook + predicate audit (G1, G4, search/i18n verification).**
   - Files: `features/settings/src/pages/sidebar_nav.rs`, `features/settings/src/lib.rs`, `shell/tabs/actions.rs`, possibly `features/settings/src/search/mod.rs`, i18n JSON only if needed.
   - Fix `pick_mode` ordering; revert/justify `home_search` and `uses_drafts_section` Registry additions; keep `needs_inbox_requests`/notification reveal additions; verify search keywords/reveal row key, three-card narrow layout and persistence.
2. **Plan 02-02 — Navigation/stamp/A-1 refinement (G2, G3, G6, focus/keyboard checks).**
   - Files: `apps/desktop/src/workspace/registry.rs`, `features/workspace-registry/src/view.rs`, maybe `shell/view/mod.rs`/composer predicate.
   - Add Registry scroller gutter to stamp; fix open-tab session title projection; wrap both-empty state in `registry-list-content`; verify A-1 strip visibility/refresh/activation and focus/keyboard/UID dedupe invariants.
3. **Plan 02-03 — Adapter thinness + evidence pass (G5 notes, build/Story/live checks).**
   - Files: `apps/desktop/src/workspace/registry.rs` only for small thinness fixes (delegate `open_session` if justified, avoid new business rules); audit hydration gate/scope switch code; no session feature expansion.
   - Evidence: run quick/full checks, fixture/Story (`Workspaces/Registry`, `Settings/Page`/`Settings/Layout switch`) and live fixture observation for mode-off zero write, mode-on open tabs/empty state, sidebar collapsed→open, search reveal, narrow path; record model/Story vs build/check classes separately; leave real-host persistence gate to Phase 3/5.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | None under `packages/desktop` — repo policy forbids automated tests (`packages/desktop/AGENTS.md:22-28`); verification is Cargo build/check/clippy, guardrails, fixture/Story and live observation |
| Config file | none (no changesets/config); workspace manifests under `packages/desktop` |
| Quick run command | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline` |
| Full suite command | `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1 && pwsh scripts/web.ps1 -Check` |

### Phase Requirements → Verification Map
| Req ID | Behavior to verify | Verification Type | Command / Observation | Exists? |
|--------|--------------------|-------------------|-----------------------|---------|
| PLUGIN-01 | Mode off: zero Registry reads/writes, official Tabs/Sessions unchanged | code audit + fixture/live observation | Inspect `registry_enabled` gates; launch fixture/live with mode Tabs/Sessions; confirm no Registry storage access/rows; check `new_navigation` default | ✅ baseline; verify after fixes |
| PLUGIN-03 | Thin object-safe adapter, no business rules | code audit + build | Review `host.rs`/`workspace/registry.rs`; quick/full commands above | ✅ baseline; audit G5 |
| PLUGIN-04/05 | Minimal official touch, isolated feature, no copied official list/state | `git diff` audit + guardrails | `pwsh scripts/guardrails.ps1` (arch/file-size/dialog/tables/private strings); inspect touched paths | ✅ baseline; keep delta minimal |
| SET-01/SET-02/SET-03 | Third card, persistence/fallback, vertical layout + sidebar opens, switch back retains state | Story/live + code audit | `Settings/Page` / `Settings/Layout switch` fixture/Story; live mode switch from collapsed Tabs/Sessions; inspect `newNavigation.mode` persisted JSON | ❌ G1 must fix; verify live |
| SET-04 | Search finds/reveals layout row via keywords/title/description | Story/live observation | Search `custom sidebar`, `workspace registry`, `自定义侧边栏`, `工作区`; confirm reveal scroll/highlight to `setting-settings-navigation-mode` | ✅ wiring; verify live/Story |
| SET-05/SET-06/REQ-layout-settings-entry | Official shell/top actions/narrow unchanged; General layout entry present | live observation + guardrails | Launch standard + narrow window; inspect sidebar chrome/actions; check narrow path returns to Registry at standard width | ✅ wiring; verify live; G4 decision affects Home search |
| UI-01 (A-1 inclusive) | Registry list/empty state/strip rows, activation, focus order, official UID navigation, multi-select disabled | fixture/Story + live observation + code audit | Walk `Workspaces/Registry` model Story + fixture/live Registry shell: empty, with open tabs including blank drafts, collapsed/removed/unregistered workspace tab still in strip, click activation, arrows/Home/End/Enter/Space, Shift+F10/menu; inspect nav order dedupe | ✅ baseline largely; fix G2/G3/G6 and verify |
| VIS-03 | Registry preview distinguishable; three cards align/narrow | Story/live observation | `Settings/Page` General Layout row at normal/narrow widths; compare Tabs/Sidebar/Registry sketches | ✅ code; needs visual observation |
| X-01 | No whole-list rebuild on streaming/other-server changes; stamp inputs correct; no polling | code audit + perf/live observation | Inspect `registry::stamp`/`sidebar::region_inputs`; add gutter; observe streaming tab with Registry sidebar; confirm no idle wakeups/no rebuild | ❌ G2 fix; verify |
| X-04 | en + zh keys, no hardcoded Chinese, official keys unchanged | guardrail + grep/live | `pwsh scripts/guardrails.ps1` (tables-check/locale coverage); inspect `t!` references; switch locale live/fixture | ✅ keys present; verify guardrail |

### Sampling Rate
- **Per task commit:** quick feature/desktop check in affected crate; inspect diff for official touch surface.
- **Per plan wave:** `cargo check -p opencode-desktop --offline` + `pwsh scripts/guardrails.ps1`.
- **Phase gate:** all full-suite commands green + `Settings/Registry` fixture/Story/live observations recorded; no automated tests added.
- **Max feedback latency:** ~90 seconds (incremental check observed 1.53s this session; full build/clippy longer).

### Wave 0 Gaps
- No automated test files — do not add any (`packages/desktop` policy; Phase 2 locked decision “不新增 packages/desktop 自动化测试”).
- Evidence scaffolding: existing `Workspaces/Registry` model Story and `Settings/Page`/`Settings/Layout switch` Story are available; optionally extend a Story trigger or use `--fixture` live observation, but do not treat Story/fixture as real-host persistence evidence.
- Real-host persistence/restart gate is intentionally **not** a Phase 2 gap; it belongs to Phase 3/5.

## Security Domain

Phase 2 has no new network/auth/server/database surface; only local settings/storage document reads/writes and UI navigation.

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | no | No auth changes; official session/server auth untouched. |
| V3 Session Management | no | No server session state machine changes; A-1 activation reuses official tab/session open flow. |
| V4 Access Control | no | Local desktop settings; no new permission boundary beyond `SettingsHost`/adapter traits. |
| V5 Input Validation | yes | Validate/trim path/title/scroll inputs; reject empty/whitespace/relative paths in `path.rs`; avoid panics on corrupt JSON; keep storage keys normalized. |
| V6 Cryptography | no | No crypto/secret changes; never log credentials or personal paths. |

Privacy constraints: maintain neutral fixture paths and never emit personal directories, real session IDs, credentials, tailnet hostnames or private paths to docs/logs/tests (`X-06`). No new external network requests; no new third-party deps.

## Environment Availability

Phase 2 has no new external dependencies beyond the existing Rust workspace and repo build tools. Observed this session: `cargo check -p opencode-desktop --offline` passed (incremental; 16 pre-existing warnings). Full build/clippy/guardrails/web check are expected from Phase 1 verification but should be re-run at task/phase gates; real-host native SQLite/Web localStorage persistence is not part of this research or Phase 2 gate.

## Open Questions (RESOLVED)

1. **`home_search` / `uses_drafts_section` intent (G4).** RESOLVED: preserve official Tabs/Home semantics for these non-nav consumers — revert Registry additions in both predicates to `recent_list()` only, consistent with “only list content replaced” and A-1 blank drafts.
2. **Composer draft title predicate.** RESOLVED: include Registry in `sidebar_shows_draft_title` (official cached-region refresh hook) so A-1 strip refreshes when a draft title changes; verify with draft typing Story/live observation.
3. **Adapter session-row filtering ownership (G5).** RESOLVED: do not expand Phase 2 scope; record existing root/non-archived filtering as documented official-projection boundary / Phase 4 session-projection follow-up, and add no new business rules to the adapter in Phase 2.
4. **Platform source.** RESOLVED: keep `HostPlatform::current()` as a documented Phase 2 limitation; do not claim remote-client cross-OS path handling; later host wiring can source active-server platform.
5. **Closing-tab animation consistency.** RESOLVED: audit snapshot vs rendered rows; filter closing tabs consistently if the strip would otherwise show a tab absent from keyboard nav, otherwise record as non-blocking in Phase 2 verification.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `El::on_secondary_press` handles keyboard Shift+F10/ContextMenu as well as pointer right-click, matching existing official sidebar row usage | A-1/nav pass checklist | Workspace menu may not open via Shift+F10; verify live/Story and add explicit key handling if needed. |
| A2 | Existing `on_press` on `mode_card` radio cards supports keyboard Enter/Space activation/focus_group behavior | SET-01/02 | Third card may only respond to pointer; verify keyboard activation live and add `press_on_return` if required. |
| A3 | Current `registry::stamp` tracked reads already invalidate on reduced-motion/pointer-mode changes; only the untracked scroller gutter is missing | G2/X-01 | Reduced-motion/pointer-style changes may stale Registry rows; include explicit inputs if live/Story shows it. |
| A4 | `HostPlatform::current()` remains the accepted Phase 2 adapter fallback because no active-server platform source exists in this codebase | G5/Open Questions | Remote servers on another OS may normalize/reject paths incorrectly; document limitation, do not claim full cross-OS support. |

## Sources

### Primary (HIGH confidence)
- `.planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-CONTEXT.md` — locked decisions and deferred scope.
- `.planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-UI-SPEC.md` — approved visual/interaction contract.
- `.planning/REQUIREMENTS.md` / `.planning/ROADMAP.md` — Phase 2 requirement IDs and success criteria.
- Source files read with `Read` this session:
  - `packages/desktop/features/settings/src/{new_navigation.rs,prefs.rs,mode_card.rs,pages/sidebar_nav.rs,lib.rs}`
  - `packages/desktop/features/settings/src/search/mod.rs` (targeted lines)
  - `packages/desktop/apps/desktop/src/shell/{nav/layout_state.rs,tabs/actions.rs,tabs/navigation.rs,narrow.rs,view/sidebar.rs,view/mod.rs,view/composer.rs,view/sidebar/pinned_area/split.rs,view/sidebar/selection/{mod.rs,model.rs}}`
  - `packages/desktop/apps/desktop/src/workspace/{registry.rs,system/notifications.rs,servers/adapter.rs}`
  - `packages/desktop/features/workspace-registry/src/{host.rs,state.rs,lib.rs,actions.rs,view.rs,path.rs,project.rs,time.rs}`
  - `packages/desktop/apps/desktop/src/session/meta/status.rs` (targeted)
  - `packages/desktop/features/workspace-registry/Cargo.toml`
  - `packages/desktop/AGENTS.md`, `packages/desktop/ARCHITECTURE.md` (project conventions/guardrails)

### Secondary (MEDIUM confidence)
- Phase 1 verification report `.planning/phases/01-feature-crate-foundation-registry-model/01-VERIFICATION.md` — baseline build/Story evidence and deferred scroll finding (`actions.rs::set_scroll_top` deferred to Phase 3).
- `docs/designs/workspace-registry-v2-staged-implementation.md` — Slice 1 / A-1 / P1 hydration gate decisions (requirement baseline; design doc encoding partially garbled in shell output, context/requirements used for exact contract).
- Existing Story modules: `apps/desktop/src/stories/shell/workspace_registry.rs`, `apps/desktop/src/dialogs/settings/stories.rs`.

### Tertiary (LOW confidence)
- Live visual/keyboard/narrow/RTL/high-contrast observations and real-host persistence are **not** performed in this research; assumptions A1–A4 need fixture/Story/live confirmation during execution or Phase 3/5 host gate.

## Metadata

**Confidence breakdown:**
- Standard stack/baseline: HIGH — manifests and working-tree code audited; crate compiles.
- Architecture/navigation contract: HIGH for dispatch/UID/gating code; MEDIUM for UI visual/narrow/keyboard (not observed live).
- Pitfalls/gaps: HIGH for G1/G2/G3/G6 (code-level contradictions); MEDIUM for G4 predicate intent (needs product/planner confirmation); MEDIUM/LOW for G5 adapter ownership (some items are Phase 3/4 carryover).

**Research date:** 2026-12-27
**Valid until:** 2027-01-26 (30 days for stable desktop code; re-check if baseline commits land)
