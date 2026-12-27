# 自定义侧边栏（Workspace Registry v2）需求规格

> 文档日期：2026-12-26  
> 来源：`docs/changes/20261225-workspace-registry-v2-remake/requirement.md` 与同目录三张参考图  
> 基线：`workspace-registry-v2` 分支（已合并 `upstream/dev`，HEAD `c354bbb1ab`）  
> 参考工程：`../deepseek-harness`（DeepSeek Harness）  
> 历史参考：`workspace-registry` 旧分支；`docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md`；`.planning/`  
> 只读约束：原始 `requirement.md` 与本目录图片保持原样，不修改。

## 1. 结论摘要

在 OpenCode Desktop（Rune）中新增一个默认关闭、行为隔离的“自定义侧边栏”布局模式：以本地文件夹（规范化目录）为键维护一份显式工作区登记表，替代官方按 Project 聚合的侧栏列表，只替换侧栏的列表内容区，保留官方侧栏外壳和既有 `Tabs` / `Sessions` 模式。

核心结论：

- **采用独立 Rust feature crate + 极薄宿主适配层**，不采用字面意义上的 Psychoscript JS 插件：JS 插件无法替换原生会话列表、扩展原生 composer pill/消息渲染，也不适合本需求的性能与原生交互约束；插件化目标落实为“功能隔离、默认关闭、核心接入面最小、上游合并冲突最少”。
- **侧栏行只来自本地登记表，键是规范化本地目录**。官方 OpenCode 的 Project 身份由 Git 远端/根提交等派生，同一仓库的两个不同目录 clone 会归到同一 Project（官方按项目分组/项目视图时合并为一项，一个 canonical + 多个 checkout/sandbox）；自定义侧边栏不改变官方 Project 模型，而是在本地按目录区分，两个目录即两行。
- **重命名、移除只写本地 Registry**。不修改官方 `project.name` / `project.icon`，不删除目录、不删除会话、不删除服务端数据；重新登记同一目录恢复原记录、原标题和原顺序。
- **每个工作区行提供快捷“新建对话”按钮**，复用官方 `open_draft_in(server, directory)` 语义，直接以该工作区目录创建/聚焦草稿，不立即创建服务端会话。
- **会话行状态图标与相对时间**沿用旧 `workspace-registry` 的行为集合，并复用 Rune 既有语义 token、状态来源和组件；状态单槽互斥，明确“已完成未读”与“已读空闲”的显示规则。
- **`@` 引用短路径**用于 composer 中的文件/目录引用 pill 与已发送消息中的 mention 徽标：只缩短显示，完整路径始终用于 wire、提交、模型请求、tooltip 和复制。
- **会话复制/回滚已经由当前 Rune 官方实现提供**（`features/history/src/rewind`、消息右键菜单、服务端快照回滚（快照启用时恢复文件）与 Undo toast）；本次不重复实现，只纳入回归验收并确保与自定义侧边栏兼容。
- **当前分支实现基线不完整**：`packages/desktop/features/workspace-registry/src/model.rs` 仅是一个模型草稿，目录中缺少可编译 crate 的其他文件与清单接线，相关 Story 也未注册；本规格以该模型语义和历史文档为参考，要求新一轮实现补齐完整接线。

## 2. 现状与参考分析

### 2.1 当前 Rune 桌面端基线

> 本节中 `features/...`、`apps/desktop/...`、`crates/...` 均相对 `packages/desktop/`；涉及 Core 时写全 `packages/core/...`。

- **布局与设置入口**：
  - 旧 `packages/app`（TypeScript + SolidJS + Electron）已不在 `dev` 中；当前桌面端是 Rust/Rune 架构的 `packages/desktop`，应用主体在 `apps/desktop`，可插拔功能在 `features/*`。
  - 设置页“偏好设置”（`features/settings/src/pages/general.rs`）顶部调用 `pages/sidebar_nav.rs` 渲染“布局”行，数据模型在 `features/settings/src/new_navigation.rs`。
  - 当前布局只有 `NavMode::Tabs`（标签页）与 `NavMode::Sessions`（侧边栏）两张卡片；`Settings::effective_tab_layout` 把两者映射为 `TabLayout::Horizontal` / `TabLayout::Vertical`，设置持久化在 `settings` 文档的 `navigation`（flat 字段 `newNavigation`）中。
- **官方 Project 为什么合并同仓库多目录**：
  - `packages/core/src/project.ts` 的 Project 身份由 `remoteID(origin URL)` 的哈希、`.git/opencode` 缓存 ID、或 Git 根提交派生；不同本地 clone 的同一仓库得到同一 `project.id`，`Project.canonical` 指向主 checkout，其余目录作为 `sandboxes`/worktree 关联。因此以 Project 为单位的官方项目视图/分组会把同仓库多目录合并在一个 Project 下。
  - 官方 Sessions 列表默认是平铺会话行；只有选择“按项目分组”（`GroupBy::Project`，`apps/desktop/src/shell/navigation/view_model.rs` 按 `(server, project_id)` 分桶）或查看项目列表时才体现为一个 Project 条目。自定义侧边栏需要的是按本地目录独立分组，这不修改官方任何分组行为。
  - 会话自身带有精确的 `directory` 字段，按目录归组在服务端与客户端数据上都是天然可行的——这正是自定义 Registry 应以目录为键的原因。
- **官方侧栏已具备的基础能力，可直接复用**：
  - 侧栏外壳：宽度拖拽、折叠/hover peek、顶部动作（新建会话/主页/搜索会话/自动化）、窗口缩放与窄布局（`shell/view/sidebar.rs`）。
  - 会话状态来源与样式：`shell/navigation/source.rs` 从 pending 请求、运行中 family、未读与 outcome 派生状态；`shell/navigation/row.rs`、`row/items.rs` 使用 `ActivityRing`、状态点与语义 token 绘制。
  - 相对时间：`row.rs` 的 `AgeBucket` 使用共享分钟时钟并做量化缓存。
  - 项目组“新建对话”：`shell/view/sidebar/project_head.rs::new_session` 调用 `ProjectsHost::open_draft_in(server, directory, tx)`，实际实现（`workspace/projects.rs`）会复用当前草稿标签页或新开草稿并把草稿目录设为该目录。
- **`@` 引用的当前表现**：
  - `features/mentions/src/index.rs` 中文件搜索项的 `content` 是 `"@" + 相对路径`，`lib.rs::pick` 直接以 `item.content` 写入编辑器 pill；
  - 已发送消息的 mention 徽标在 `session-view/src/timeline/user_markdown.rs`、`user_parts.rs`、`opencode-kit/src/mention.rs` 中渲染，当前显示的是 mention 原文去掉 `@` 后的路径，没有最短后缀缩短。
  - `features/mentions/src/wire.rs` 目前从可见文本推导文件 `file://` URI，若引入短标签显示，必须显式保留“显示短标签、数据全路径”的分离。
- **会话复制与回滚现状（已实现）**：
  - 消息菜单与底部操作：`features/history/src/rewind/mod.rs` 的 `message_items` / `user_actions` 提供 `Copy message`（复制消息）、`Fork from here`（从此消息创建新会话）、`Revert to here`（撤销此消息）及最新消息的 `Undo`（撤销）；右键菜单在 `apps/desktop/src/shell/menus/popup/context.rs` 组装，支持文本选区复制与消息复制。
  - 中文官方文案已经存在且与参考图一致：`ui.message.copyMessage` = “复制消息”、`ui.message.forkMessage` = “从此消息创建新会话”、`ui.message.revertMessage` = “撤销此消息”、`ui.message.undoMessage` = “撤销”。
  - 回滚会恢复会话可见消息、草稿（提示词/pills/附件/行内引用）；在启用快照的 Git 工作区（`Snapshot` 仅在本地 Git 项目且非根目录/主目录/OpenCode 数据目录等过宽目录时启用）还会基于快照恢复文件改动（`packages/core/src/session/revert.ts`）。失败/超时回滚 UI；成功后提供 Undo toast。子会话（subagent）不提供 fork/revert。
- **当前分支遗留的 v2 草稿**：
  - `packages/desktop/features/workspace-registry/src/model.rs` 存在注册/恢复/重命名/移除/排序/滚动/折叠的纯模型草稿（含“仅首个有效移除写入、其余 no-op”的语义）；
  - 该 feature 目录缺少 `Cargo.toml`、`lib.rs` 等接线文件，不在 workspace member 中；`apps/desktop/src/stories/shell/workspace_registry.rs` 引用了尚未存在的符号且未在 stories 索引注册。后续实现应把该模型作为语义起点，但必须补齐可构建的独立 crate、宿主适配和 Story 注册。
- **`packages/desktop` 工程约束（必须遵守）**：
  - 不新增任何自动化测试（无 `#[test]`/`#[cfg(test)]`/测试文件），通过构建、`--fixture`、Story、live 交互与人工观察验收；
  - 新功能状态放 `opencode_kernel::StateSlots`，不增加 `struct App` 字段；`features/*` 零跨 feature 依赖、`#![forbid(unsafe_code)]`；单文件不超过 800 行；通过 `scripts/guardrails.ps1`（内部运行 `scripts/guardrails/arch-check.mjs` 等）结构检查。

### 2.2 旧分支与 DeepSeek Harness 参考结论

- **DeepSeek Harness（`../deepseek-harness`）**：
  - `docs/subsystems/workspace.md` 把 Workspace 定义为持久化会话分组：稳定 id、可重复的显示标题、按 id 记录会话成员，以及默认环境中的目录资源；明确“多个 workspace 可以共享同一目录”、“删除 workspace 不删除目录、用户文件、live sessions 或持久日志，相关会话变为 Ungrouped”。
  - `packages/client/ui-workspace/src/client/rows/Rows.tsx` 提供可参考的交互：工作区行文件夹图标、展开箭头、悬停出现上下文菜单按钮与“新建会话”按钮、新建按钮 aria 为“在 {name} 中新建会话”；会话行左侧主状态图标（状态点）+ 右侧相对时间/Tab 提示；`state` 状态点区分 warning/error/ongoing/done/idle。
  - `packages/client/ui-workspace/src/client/path-suffix.ts` 的 `distinguishingPathSuffixes` 用于同名 Workspace 的最短后缀区分，可作为 `@` 短路径算法参考；但 DSH 是全局 workspace 消歧，本需求按旧分支限定在“同一 draft / 同一消息”内，不做全局消歧。
  - DSH 的 Workspace 使用 UUID 是因为其会话按 workspace 成员归属；OpenCode 的会话按目录存储与过滤，服务端 Project 又按 Git 身份合并，因此**不能照搬 UUID 成员模型**，而应使用“本地目录登记表”模型：同一目录不会重复成行，不同目录（即使同一仓库）各自成行。
- **旧 `workspace-registry` 分支（旧 Electron/SolidJS 实现）**：
  - 提供完整的可迁移行为规范：显式 registry 数据模型、路径归一、默认标题、重命名/移除/恢复、排序/滚动/折叠持久化、目录不可用探测、按精确目录投影会话、状态优先级与相对时间、水位线、添加后自动打开、`@` 引用短路径等。
  - 旧实现直接修改旧 `packages/app`/`packages/session-ui`，在 Rune 架构下不能照搬代码；本规格只继承其行为结论并对齐 Rune 的组件与数据流。

### 2.3 设计原则

1. **插件式隔离**：所有自定义域逻辑、存储文档、状态机与视图构建集中在 `features/workspace-registry`；核心只保留少量显式、稳定的接入点；关闭时对官方行为与存储零影响。
2. **目录身份优先**：Registry 行 key 是规范化本地目录，不是 Git 仓库、不是官方 Project ID、不是会话历史推断。
3. **只影响本地侧栏显示**：重命名、移除、折叠、排序、滚动都不改写官方项目/会话/任务状态，不写服务端业务数据。
4. **显示与数据分离**：`@` 短路径、重命名等只改变显示层；wire、模型请求、完整路径、复制内容保持原始语义。
5. **复用官方原语**：状态来源、会话打开、新建草稿、弹窗层级、主题 token、滚动/折叠动画和 i18n 机制优先复用；不复制一套平行的官方会话逻辑。
6. **默认关闭、渐进启用**：未在布局设置中选择“自定义侧边栏”时，应用与未修改官方版本完全一致。

### 2.4 术语

- **自定义侧边栏**：布局设置中的新模式（英文 `Custom sidebar`），其列表内容区由 Registry 渲染。
- **工作区（Workspace / Registry 行）**：自定义侧边栏中的一条本地登记记录，对应一个规范化目录与本地显示标题。
- **官方 Project / 项目**：OpenCode 服务端 Project 实体及官方 Sessions 侧栏按 Project 分组的概念；与本规格的工作区不是同一层级，本规格不修改它。
- **官方侧栏（Sessions 模式）**：`NavMode::Sessions` 下的官方会话列表，继续原样提供。

## 3. 范围

### 3.1 范围内

- 设置 → 偏好设置 → 常规 → 布局中新增“自定义侧边栏”选项及持久化。
- 自定义 Registry：登记本地/服务器目录、恢复、重命名、移除、排序、滚动、折叠、目录可用性探测、局部持久化与跨 server scope 隔离。
- 自定义侧边栏列表 UI：工作区行、展开/折叠、行内会话列表、状态图标、相对时间、水位线、空态、不可用态、添加目录后自动打开。
- 工作区行快捷“新建对话”按钮与重命名/移除交互。
- `@` 引用在 composer 与已发送消息中的短路径显示、完整路径 wire/复制/提示。
- 会话复制/回滚（复制消息、从此消息创建新会话、撤销此消息及 Undo toast）的既有能力回归验收。
- 可访问性、主题/语义颜色、RTL/截断、性能与上游同步最小侵入约束。

### 3.2 不在范围内

- 不实现字面意义上的 Psychoscript JS 插件；不新增 `contract.json` 引擎节点。
- 不改变官方 `Tabs` / `Sessions` 模式的既有行为、官方 Project 身份/合并规则、`usedProjectIDs` / `closedProjectIDs` / 项目隐藏状态机。
- 不删除或修改目录、会话历史、服务端 Project 记录、数据库 schema；不新增服务端/协议/Core 字段；不改模型可见输入。
- 不迁移旧 Electron `drafts.sqlite` 或旧 `workspace-sidebar-ui.v1` 数据（如需迁移另行设计）。
- 不提供 `Ungrouped` / 其它兜底分组，不从历史会话或 git worktree 推导工作区行，不自动跟随目录改名。
- 不做冷启动自动打开最近会话、全局 workspace 同名消歧、`Show less` 按钮、会话水位持久化、cursor 分页、子目录会话归入父工作区。
- 不新增 `packages/desktop` 自动化测试。
- 不包含独立渠道打包（`projects` / `test` 渠道身份、独立安装包等）；沿用现 fork 的同步与打包流程。

## 4. 功能需求

### 4.1 插件式边界与上游同步（PLUGIN）

- **PLUGIN-01** 新增能力必须默认关闭。未选择“自定义侧边栏”时，官方侧栏、会话列表、Project 状态、设置文件既有字段、存储文档读写与快捷键行为不得有任何变化。
- **PLUGIN-02** Registry 的模型、路径归一、状态机、持久化协调、视图数据构建与 UI 辅助逻辑集中在独立 crate `packages/desktop/features/workspace-registry`（`opencode-feature-workspace-registry`），满足 `#![forbid(unsafe_code)]`、零跨 feature 依赖、单文件 ≤800 行；运行期状态放 `StateSlots`，不增加 `struct App` 字段。
- **PLUGIN-03** 通过 `apps/desktop/src` 下的薄适配器实现 Host trait 接入：读取活跃 server scope、平台、时钟、持久化开关，调用官方 `StoragePort`、`open_draft_in`、弹窗/主题/反馈能力；适配器只做接线，不承载业务规则。
- **PLUGIN-04** 不修改官方项目、会话状态机及设置中既有字段的语义；唯一设置改动是 SET-02 新增的布局模式值；Registry 的增删改只写独立存储文档；`@` 短路径只改显示，不改 `packages/core`、Protocol、Server、模型提示输入或 TUI。
- **PLUGIN-05** 核心既有文件改动必须是最小接入面（预期见第 5 节），只做注册、分派、设置项和 i18n 增量；不复制/分叉官方 `shell/navigation` 列表、会话行、状态派生、弹窗和路由代码到 feature 中。
- **PLUGIN-06** 行为不依赖私有环境变量或本地绝对路径；不记录个人路径/凭据/真实会话 ID 到日志或诊断。
- **PLUGIN-07** 提供 fixture/Story（如 `Workspaces/Registry`）可交互查看登记、重命名、移除、恢复、排序、折叠、状态、时间、不可用、空态等关键状态，并注册到 stories 索引；不把 Story 当作真实宿主持久化证据。
- **PLUGIN-08** 不引入新的第三方依赖到核心 crate；feature 仅依赖已有 kernel/platform/kit/ui 等层级内的 crate；若需要通用编辑器/标签显示能力，应作为独立、可复用的最小接口设计，不修改 pinned `anomalyco/rune` 版本。

### 4.2 布局设置入口（SET）

- **SET-01** 在“设置 → 偏好设置 → 常规 → 布局”分组内新增第三个布局选项，中文名称“自定义侧边栏”，英文 `Custom sidebar`；与现有“标签页”“侧边栏”并列，保持同一分组标题、卡片尺寸、选中态、键盘与焦点交互。
- **SET-02** 选项作为布局第三值持久化到 `newNavigation.mode = "registry"`（现有 `tabs` / `sessions` 值不变，旧配置兼容；未知值或缺失字段回退官方默认布局），默认关闭；与 `sidebar_sort` 等官方设置互不覆盖；选择该模式时 `effective_tab_layout` 使用垂直侧栏布局。
- **SET-03** 选择“自定义侧边栏”后应用进入垂直侧栏布局（与 `Sessions` 布局几何一致）并显示侧栏（若侧栏此前折叠则展开）；官方 `Tabs` 与 `Sessions` 分支不变，切换离开后恢复对应官方视图；再次切回自定义侧边栏时保留其 Registry 与视图状态。
- **SET-04** 设置搜索能通过“自定义侧边栏”“工作区”“自定义侧栏”“custom sidebar”“workspace registry”等标题/说明/关键词找到该选项，并在选择后定位到布局行。
- **SET-05** 自定义模式复用官方侧栏外壳：顶部动作（新建会话、主页、搜索会话、自动化）、侧栏宽度拖拽/折叠/hover peek、标题栏与窗口控制不变；只替换顶部动作下方的列表内容区。
- **SET-06** 窄窗口/窄布局仍走官方 narrow 路径（不强行在窄抽屉内实现自定义列表）；当窗口恢复到标准宽度且布局为自定义侧边栏时显示自定义列表。触屏/移动端的窄布局沿用官方既有行为。

### 4.3 工作区登记表、目录身份与持久化（REG）

- **REG-01 数据模型**：每个工作区登记记录包含 `directory`（规范化后的绝对路径，记录主键）、`title`（仅本地显示标题）、`order`（排序号）、`createdAt`、`removedAt`（存在表示已从自定义侧边栏移除）。每个 server scope 的持久化文档包含 `entries`、`scrollTop`、`expanded`（`目录 key → true` 的折叠映射）与文档版本标识；`expanded` 的 key 使用规范化目录 key（与 REG-02 的目录身份同源，不因服务端拼写校准而变化）；沿用 `workspace-registry.v1` 形状与旧模型语义。
- **REG-02 目录归一与身份**：
  - 折叠重复分隔符、去掉末尾分隔符；Windows 下 `\` 统一为 `/`、盘符大写、盘符根保留 `C:/`、UNC 保留 `//` 前缀；POSIX 保持大小写敏感与原有分隔符语义。
  - 空字符串、纯空白、相对路径不可登记：静默拒绝、不伪造根目录、不抛错、不写存储。
  - 同一目录（按上述归一 key 相等）只能对应一条记录；同一 Git 仓库不同本地目录、同一分支不同 clone、大小写不同的 POSIX 路径均为不同记录；v1 不要求解析符号链接别名、Windows 8.3 短名或大小写不敏感文件系统别名（这些情况可能产生两行，作为已知限制写入文档，不静默猜测合并）。
  - 服务端返回的会话 `location.directory` 若与某行目录归一后为同一 key，可校准该行存储拼写；仅同 key 才接受，不跨行串用，空列表回退本地归一。
- **REG-03 持久化与隔离**：
  - 使用 `opencode_platform::storage`（`StoragePort`）的 `opencode.global.dat` 命名空间：local scope 键为 `workspace-registry.v1`；非本地 server scope 键为 `<scope>\0workspace-registry.v1`（`SCOPE_SEPARATOR` 为 NUL，复用 `opencode-kit::servers` 规则）。Web 宿主对应 `localStorage` 的 `opencode.global.dat:<key>`。
  - 每个 server scope 只读写自己的文档；切换 server 时必须加载/重建对应 Registry，行、标题、顺序、scrollTop、折叠状态互不共享；切换回来恢复各自状态。
  - 除 SET-02 新增的布局模式值外，不修改官方设置文档（`settings.v3` / `rune.settings`）中的既有内容；不修改官方 Project/会话数据库；Registry 行数据仅写自身的文档键；fixture / 非持久宿主下不写真实存储。
  - 仅当值真实变化时才写存储；无变化操作不产生写入。
- **REG-04 容错解码**：文档损坏或字段类型非法时不得崩溃、不得丢弃可恢复数据。`entries` 逐条容错（非法记录丢弃、合法记录保留）；`scrollTop` 非法回退默认值；`expanded` 逐条容错且整体损坏时回退空映射，但不影响 `entries` / `scrollTop`；缺少 `expanded` 的旧文档解码后默认折叠且保留已有条目与滚动位置。
- **REG-05 行来源与可见性**：
  - 自定义侧边栏的可见行**只来自当前 server scope 登记表中 `removedAt` 为空的记录**，按 `order` 升序（同 order 按稳定 tie-breaker 如 createdAt/directory 排序）。
  - 未登记目录即使有历史会话也不显示；不提供 `Ungrouped`/其它兜底分组；不从服务端 Project 列表、会话历史或 worktree 列表生成行。
  - 空登记表只显示空提示与“添加本地文件夹 / Add local folder”动作，不自动创建工作区。
- **REG-06 添加文件夹**：
  - 使用现有原生/远程文件夹选择器（与官方项目添加一致的本地/远端能力），取消选择为 no-op；不得因登记动作调用官方项目注册写或创建会话。
  - 返回绝对路径后先归一；新目录追加到末尾，`order = max(order) + 1`（已移除记录也参与占位计算）。
  - 默认标题取目录最后一段；根目录 `/`、Windows 盘符根 `C:`、UNC 共享 `//server/share` 等有稳定非空默认值。
  - 目录已存在且可见：静默复用，不产生第二行，不写存储；已存在但已移除：清除 `removedAt` 恢复原记录，保留原标题、原 `order` 与 `createdAt`，不创建新记录。
  - 允许登记当前不存在的路径（选择器/输入可得），登记后按目录可用性探测显示不可用状态。
- **REG-07 移除语义（本地隐藏）**：
  - 只对“存在且未移除的可见记录”的首次有效移除设置 `removedAt`、删除该目录自身的 `expanded` key、报告 changed 并写存储。
  - 重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（即使存在孤立 `expanded` key）均为完全 no-op：不修改时间戳或任何 key、不写存储。
  - 移除不删除目录、不删除会话、不删除官方 Project、不影响官方其他入口；被移除目录的会话仍可经官方会话搜索、Inbox、深链接等访问。
- **REG-08 重命名模型语义**：
  - 只修改登记记录的 `title`；允许不同行重名，也允许与官方项目名不同；`trim` 后为空、未变化或找不到记录时保持原值且不写存储。
  - 不修改服务端 `project.name` / `project.icon`、官方项目状态、目录、git 状态或任何会话数据；重启后保持。标题会写入应用本地的 Registry 文档（本地 SQLite / localStorage 的独立存储键）以跨重启生效，但这不属于对目录内容或服务端业务数据库的修改。
  - 用户自定义过的标题不随目录改名或服务端拼写校准自动变化。
- **REG-09 排序、滚动、折叠**：
  - 拖拽重排只对当前可见行按最终顺序写 `order = index`；已移除记录与未出现在列表中的记录保持不变；`[data-workspace-action]` 等行内操作按钮不触发拖拽。
  - 侧栏滚动位置按 server scope 保存 `scrollTop`；滚动写入按动画帧合并，每帧最多一次；挂载/水合后仅在当前 `scrollTop == 0` 时恢复，避免覆盖用户已发生的滚动；未变化不写。
  - 行展开/折叠状态写入 `expanded` 映射并持久化：展开写入 `true`；折叠删除该目录 key（不持久化 `false`）；未操作过的行默认折叠；移除时清理自身 key；仅新登记/恢复后按添加流程自动展开并持久化。不可用目录禁用展开。
  - 水位线不持久化（见 UI-05）。
- **REG-10 目录可用性**：
  - 每次首次加载/重连时逐行用只读文件列表探测（复用现有平台/fs 目录探测能力，不改目录），事件增量刷新不再重复探测。
  - 目录缺失或改名后行保留并显示“目录不可用 / Folder unavailable”状态；禁用展开、保留菜单/拖拽，可重命名或移除；不自动跟随新路径、不静默消失。
- **REG-11 写入一致性与边界**：任一操作失败时 UI 不留下半更新状态；同一操作批量只产生一次存储写；server 切换后旧 scope 的迟发操作不得写入新 scope；路径/标题/滚动等异常输入不得导致 panic。

### 4.4 自定义侧边栏界面与会话投影（UI）

- **UI-01 列表内容区**：自定义模式下官方侧栏列表区替换为 Registry 列表（悬停/焦点/滚动/虚拟化/间距沿用官方列表视觉规范）；顶部官方动作区与侧栏元结构保留。无登记行时显示空态说明与“添加本地文件夹”按钮。
- **UI-02 工作区行**：
  - 每行显示文件夹图标（可区分展开/折叠或不可用）、本地显示标题（自动方向 `dir="auto"`、单行截断渐隐、长标题不挤压尾部动作/状态）、可选会话数量/活动概览（如与视觉规范一致）。
  - 行右侧提供快捷“新建对话”图标按钮与更多操作菜单按钮：每个可见行都展示低强调的新建图标，悬停/键盘聚焦时强化显示，触屏（无 hover）常显；按钮具备本地化 tooltip、aria-label（如“在 {title} 中新建对话”/“工作区操作”）与焦点环，且不改变行宽布局。
  - 行内包含当前打开/选中的会话时给出一致的高亮或祖先指示；不可用目录有明确警示图标/文案与 tooltip 说明。
  - 点击行头切换展开/折叠（不可用行禁用展开，但仍可打开菜单、拖拽排序、重命名、移除）；全部行头支持键盘聚焦与激活。
- **UI-03 行内会话投影**：
  - 每行会话按“精确等值目录”匹配：只包含该工作区目录下的根会话（`parentID == null`，不含子会话、不含子目录会话、不跨 server、不含归档会话）；按最近活动/更新时间倒序，最多 50 条；不实现 cursor 分页；无会话的行保留并显示空态。
  - 行数据应复用 Rune 现有会话快照/事件通道或其等价只读查询，不修改官方会话状态机；切换 server 只显示对应 server 会话。
  - 展开行时若尚无数据且目录可用，懒加载一次，不阻塞行渲染；折叠行不保持活跃轮询。
  - 事件增量刷新：`session.created` 按目录匹配可见行；归档/恢复/删除/重命名只刷新相关行；未命中的纯 ID 事件忽略，不做全局全表重扫；`session.deleted` 先从行内移除再刷新，避免失败响应复活已删除项；活动事件（入队、执行成功/失败/中断）合并同一微任务/批次刷新对应行，忽略 `reason == "shutdown"` 的中断；重连时整表重新加载并探测可用性。
- **UI-04 展开/折叠持久化**：展开/折叠由 Registry `expanded` 唯一驱动 `aria-expanded`、chevron 朝向与内容显隐；不可用时始终不展开；`open = expanded && !unavailable`。
- **UI-05 会话水位线（沿用旧分支行为）**：
  - 展开行默认显示前 5 条，底部“显示更多 N 条 / Show N more”每次点击增加 5 条；剩余隐藏数 `<= 5` 时一次显示全部并隐藏按钮；总条数 `<= 5` 不折叠；不提供 `Show less`，收起只通过折叠工作区行。
  - 若行内会话处于 `working`、`approval`、`input` 或为当前选中会话，且位于行内前 50 条（0-based `index < 50`；旧分支代码的 `index <= 50` 属边界偏差，本规格以“前 50 条”为准），自动把水位抬升到 `index + 1`；`unread`、`failed`、`idle` 不抬升。
  - 水位基线 `max(5, required)`，运行期只升不降、稳态零写入；需求从整行已加载会话数据（包括未挂载行）派生，不依赖已挂载会话行回调；折叠行时重置为 `max(5, 注意力要求)` 且不会被立即顶回；水位为内存态，刷新/重载/重启回基线。
- **UI-06 添加后自动打开（沿用旧分支状态机语义）**：
  - 由显式状态机管理（状态 `idle → awaiting → opening`，失败/超时进 `failed` 并可被下一次添加重置；`attempt` 防陈旧；`disposed` 清理）；添加成功后自动展开该行并持久化展开，等待该行会话数据就绪：
    - 有会话则打开最近一个会话；
    - 无会话则以该目录打开新建会话草稿并聚焦输入框；
  - 10 秒超时或打开失败静默进入 `failed`：不弹错误对话框、不阻塞侧栏、不阻止下一次添加；连续添加新目录使前一次 `awaiting/opening` 结果失效；页面/窗口销毁清理等待与观察资源。
- **UI-07 菜单与交互**：
  - 工作区行菜单支持指针点击、右键 `contextmenu`、键盘 `Shift+F10`；包含“重命名”和“移除工作区”（可本地化英文 `Remove workspace`）；危险动作用语义危险色/确认流程。
  - 行内按钮点击不得触发行折叠/展开或拖拽；弹层/对话框使用 Rune 官方 overlay 层级、点击外部/Escape 关闭、焦点捕获与关闭后焦点恢复；关闭/切换 server 时清理未提交的对话框状态。
- **UI-08 不可用与空态无障碍**：状态文案、空态按钮、不可用原因、折叠状态、错误反馈均有可访问名称/描述；不以颜色作为唯一信息载体。

### 4.5 会话行状态与相对时间（STAT）

- **STAT-01 状态集合与优先级**：状态取 `failed`、`approval`、`input`、`working`、`unread`（已完成未读）、`idle`；优先级严格为 `failed > approval > input > working > unread > idle`。`failed` 不要求同时 unread；任一时刻每行只显示一个主状态标记。
- **STAT-02 图标与语义颜色**：
  - `failed`：危险色（语义 danger token）的失败/关闭符号；
  - `approval`：警告色（warning token）的审批/感叹符号（如 circle-exclamation）；
  - `input`：警告色（warning token）的提问/需要输入符号（如 question/help）；
  - `working`：语义 info token 的 `ActivityRing`（动画进行中指示/进度环，优先复用现有 `activity_ring_sized` 或等价组件）；
  - `unread`：语义 success token 的完成勾选符号（✓）；`idle` 无状态标记；
  - 仅使用语义主题 token，禁止硬编码颜色；亮/暗主题、高对比度、减弱动态（静态环/无旋转动画）下均清晰可辨；动画遵守 Rune 动效与刷新率约束。
- **STAT-03 完成与未读的冲突规则**：没有独立的“未读圆点”状态；会话完成一轮执行但尚未被用户查看（未读）即显示唯一的成功完成标记（✓），因此未读与完成共用同一标记，不会冲突。会话已读/当前打开/已查看后该标记消失并回到 idle；`working` 时由进行中圆环覆盖完成标记，完成后才转为完成标记；`failed`/`approval`/`input` 按优先级覆盖。若会话处于静音（muted）沿用官方静音语义，不显示误导性 unread/attention 标记。
- **STAT-04 状态来源**：与官方会话行/标签页头像使用同一真实状态来源（pending 请求、自动批准设置、运行中 family、outcome failed、未读/已查看、当前 active 会话、静音设置等）；其中权限审批映射为 `approval`，待回答问题、表单、计划确认等需要用户输入的交互统一映射为 `input`（提问标志）。不得仅凭会话条数、标题或本地猜测推断；状态事件应实时反映到可见行，折叠行下的会话在展开/水位计算时使用最新状态。
- **STAT-05 相对时间**：
  - 基于会话最后活动/更新时间，沿用旧分支四桶语义：`< 60s` 为“刚刚/now”；`< 60m` 为 `Nm`；`< 24h` 为 `Nh`；其余为 `Nd`（向下取整，持续显示天数；不采用官方 `AgeBucket` 的 7 天转周/月/年扩展）。
  - 边界精确：59/60 秒、3599/3600 秒、86399/86400 秒分别落在下一桶；未来时间戳按 0 差值钳制为 `now`；不得显示负数。
  - 文案经 i18n 本地化（中文可用“刚刚/30分钟/1小时/1天”等本地化形式，英文可用 `now/30m/1h/1d`），使用与官方行协调的等宽数字/字号（如 11px `tabular-nums`）与弱化文本色，不抢占标题；状态标记与相对时间都可见时布局稳定（同一行静止时可见；悬停操作区不得导致状态/时间不可读或跳动）。
- **STAT-06 时钟与性能**：使用共享的分钟级时钟/量化桶（不逐行创建计时器）；跨桶边界在秒级内及时更新即可，不为纯文本时间开启全局秒级刷新循环；进行中圆环动画由既有动画管线和全局帧节流驱动；折叠行与不可见侧栏不消耗额外轮询。
- **STAT-07 会话打开**：点击/键盘 Enter 在行内会话上打开该会话，沿用官方标签页打开、预览升级、选中高亮与已读清除流程；无会话的行不渲染可点击幽灵项。

### 4.6 重命名、移除与新建对话交互（ACT）

- **ACT-01 重命名对话框**：通过工作区菜单“重命名”打开模态对话框，输入框预填当前标题并选中文本；`trim` 后为空时禁用保存，未变化时保存不写存储，`Enter` 提交有效值、`Escape`/取消关闭且无副作用；保存后行标题即时更新并持久化，重复标题允许。
- **ACT-02 重命名仅本地**：确定后不得调用官方项目更新、不得修改目录名/目录内文件/git 元数据/会话标题；官方项目设置页看到的名称与图标保持不变；重启后仍显示本地标题。
- **ACT-03 移除确认**：通过工作区菜单“移除工作区”打开确认对话框，说明“仅从自定义侧边栏移除，不删除文件夹、会话或数据，重新添加可恢复”；危险确认按钮执行移除，默认焦点在“取消”，`Escape`/取消不改任何数据；确认后行立即消失并按 REG-07 写入。
- **ACT-04 移除后的可达性与恢复**：移除后该目录会话仍可从官方会话搜索、Inbox、深链接等入口打开；不删除历史；再次通过添加文件夹登记同一目录时静默恢复原记录（原标题、原顺序、清理后的折叠状态），不产生重复行。
- **ACT-05 快捷新建对话**：每个可见工作区行提供快捷“新建对话”按钮。点击后复用官方 `ProjectsHost::open_draft_in(server, directory)`（或等价既有入口），以该工作区目录创建/聚焦草稿标签页，切换到该草稿并聚焦输入框，行为与官方项目组的“新建会话”一致：
  - 不直接创建服务端会话，首次发送时才按官方草稿流程创建；
  - 若当前已在草稿标签页，按官方语义复用并切换其目录；否则新开草稿；
  - 不修改 Registry 顺序、折叠状态或标题，不切换布局模式；
  - 目录不可用（或对应 server 不可用）时按钮禁用并给出原因/tooltip，或按官方失败反馈处理，不崩溃；
  - 按钮不触发行折叠、拖拽或选中；支持键盘焦点与激活，触屏常显。
- **ACT-06 并发/陈旧写入**：重命名/移除/新增/新建对话在快速重复操作、切换 server、侧栏关闭或窗口失焦时不产生陈旧写入或错 scope 操作；失败时以非阻塞 Toast 反馈并保留可重试状态。

### 4.7 `@` 引用短路径（MENT）

- **MENT-01 纯函数缩短规则**：实现作用域内路径显示标签函数（如 `mention_labels(paths)`）：
  - 同一作用域内 basename 唯一时显示 basename（不含路径分隔符）；
  - 多个路径 basename 相同时，返回能与其他同名路径区分的最短“尾部若干段 + 原分隔符”后缀；按段数逐级扩大，支持多级同名链、混合 `/` 与 `\` 分隔符；
  - 比较大小写不折叠（`Foo.ts` 与 `foo.ts` 视为不同）；尾部分隔符在比较前修剪（`/a/b/` 按 `/a/b` 处理），根/裸盘符保留原拼写；段窗口耗尽仍无法区分（自身路径是同名 peer 的后缀）时回退整条路径并保留原分隔符；`/`、`C:\`、`C:/`、`\\server\share` 等根/共享路径保留非空、不歧义的回退显示，不得输出空串或裸 `C:`；
  - 同一路径重复出现允许显示相同标签；查不到/非法路径回退原文；
  - 作用域严格限定：composer 为当前 draft 中的路径类引用，消息为单条消息内的路径类 mention；不做全局 workspace 消歧、不跨 draft/跨消息比较。
- **MENT-02 composer 显示**：保留现有 `@` 提及的类型图标/样式，由 `@` 文件搜索插入的路径类 pill（`file` 类型，含普通文件、图片路径与目录；`reference` 路径引用）在 pill 内显示 `@` + 缩短标签，`title/help` 保留完整路径。@ 搜索结果列表继续显示完整相对路径以便辨认选择，选中后 pill 使用缩短标签。附件卡片及 `attachment:` 附件 mention 保持现有标签逻辑，不参与路径缩短；`agent`、`skill`、`session` mention 保持原文。
- **MENT-03 消息显示**：已发送消息中的文件/图片/目录 mention 徽标显示缩短标签；沿用当前 Rune 消息 mention 的图标/`@` 前缀等既有展示形式（不新增或删除原有无障碍/视觉元素），仅将路径文本替换为缩短标签。工具栏/悬停提示（title/help）与 `data-path` 保留该 mention 的完整路径；`agent`、`skill`、`session`、普通链接与正文保持现有渲染；查不到对应路径标签时回退原文。
- **MENT-04 数据完整性**：wire、提交请求、`files` 附件 URI、正文、模型请求、服务端持久化与 TUI 全部继续使用完整 `@路径` / 完整路径；本次不新增服务端字段、不修改协议或 `packages/core`。本地回声/消息 marks 的字节范围必须按完整 wire 文本契约正确映射，显示层负责把全路径范围投影为短标签范围，不得把短标签写入服务端会话记录或 wire。
- **MENT-05 复制与选区**：
  - 在已发送消息中复制选区或整条消息时，包含文件 mention 的部分原子输出完整 `@路径`（即使选区从短标签中间开始或结束也复制完整 mention）；普通选区复制行为不变。
  - 在 composer 中复制选区时，选区内的路径 pill 输出完整 `@路径`；没有命中路径 pill 时使用浏览器/编辑器默认复制；仅处理编辑器内选区。
  - 消息“复制消息”功能复制完整原始正文（含完整 `@路径`）。
- **MENT-06 编辑器交互**：光标、选区、退格/删除、全选、粘贴、原生命中 Undo/Redo 必须保持完整路径语义：Undo 重新插入的 pill 仍恢复完整路径身份，不得把短标签当作路径提交，也不得破坏后续字符 offset；输入法组合输入、继续输入正文（包括插入 mention 后输入空格/普通文本）不得重新误弹 `@` 菜单；粘贴/复制自有 pill 逻辑与现有附件 pill 机制兼容。
- **MENT-07 实现边界**：优先作为显示层/编辑器 pill 标签能力实现，最小化对既有 `features/mentions`、`session-view`、composer 与 `opencode-kit::mention` 的改动；若需要通用编辑器显示标签能力，按可复用最小接口设计并保持不修改 pinned Rune 依赖版本（无法避免时单独立项评估）。
- **MENT-08 性能与稳定性**：标签计算按 draft/消息内容变化缓存，不在每帧重复全量路径计算；路径列表通常很小但需保证无 O(n²) 爆炸或异常长路径截断问题；短标签为空、控制字符、非 UTF-8 边界、Windows 路径与长路径不 panic。

### 4.8 会话复制与回滚（HIST，既有能力验收）

- **HIST-01 不重复实现**：当前官方 Rune 已提供消息上下文菜单“复制消息”“从此消息创建新会话”“撤销此消息/撤销”，以及消息底部悬停操作；本次只验证其行为完整并防止被自定义侧边栏改动回归，不新建另一套复制/撤销实现。
- **HIST-02 复制消息**：用户消息与助手回复均可复制（菜单/操作按钮），复制内容为完整可读文本（用户消息含完整 `@路径`，助手回复为文本部分），成功有轻量反馈；空消息禁用或无可复制内容不写入异常内容。
- **HIST-03 从此消息创建新会话**：从指定用户消息边界创建/分叉新会话并继承截至该边界的上下文，沿用官方子会话/父会话限制与忙碌禁用行为。
- **HIST-04 撤销/回滚消息**：对最新用户消息执行“撤销”时撤回该消息及之后的所有消息，把该提示词（文本、pills、附件、引用等）恢复到草稿并聚焦；对更早消息执行“撤销此消息 / 回滚到此”时将回滚边界设到该消息。文件操作回滚方面：对启用快照的 Git 工作区（服务端 `Snapshot` 仅在本地 Git 项目且非根目录/主目录等过宽目录时启用），同时把该消息及其后工具操作修改/新增/删除的、处于快照跟踪范围内的文件恢复到消息前状态；非 Git 目录或快照不可用时无法恢复文件改动，只回滚消息与草稿，应在行为说明/验收中明确，不得声称文件一定恢复。
- **HIST-05 可撤销与失败处理**：回滚成功后显示带“撤销”的 Toast；点击 Undo 后恢复时间线与草稿，并在快照启用的 Git 工作区恢复对应文件改动；服务端拒绝或超时则在限时内恢复 UI 到操作前状态并提示失败；回滚进行中禁用重复操作；子会话不提供 fork/revert；自定义侧边栏显示不会绕过/破坏上述流程。

### 4.9 跨领域约束（X）

- **X-01 性能与内存**：遵循 `packages/desktop` 性能护栏：不因每次流式内容变化重算整个侧栏；按行/输入 stamp 或 memo 隔离；缓存有上限且可回收；不使用持久高开销特效；空闲时不产生额外轮询/唤醒；侧栏/标签切换保持即时。不向热结构添加无界字段。
- **X-02 可访问性**：所有交互支持键盘操作与 visible focus；菜单、对话框、折叠、状态、时间、空态、不可用态具备正确语义角色与可访问名称；颜色不作为唯一信息；减弱动态模式可用。
- **X-03 主题与 RTL**：仅使用语义主题 token（背景、文本、边框、状态色）；适配亮/暗/高对比度主题；方向 RTL/LTR 下布局、截断、图标翻转与路径/标题方向正确（标题/内容使用自动方向，路径使用 LTR 语义）。
- **X-04 i18n**：新增自定义文案加入 `crates/opencode-i18n/locales/rune` 的受支持语言（至少 en 基础键 + zh 中文）；会话复制/回滚沿用官方既有文案键，不修改其值；参数/复数键遵循现有 i18n 机制；不把中文硬编码到组件。
- **X-05 错误处理**：用户操作失败非阻塞反馈；存储读写失败、目录探测失败、会话缺失、server 断开均不崩溃；不静默删除登记记录；失败时不污染 UI 状态。
- **X-06 隐私与安全**：不记录真实本地路径到遥测/诊断/日志默认输出；复制仅响应用户显式操作；不新增未受信任网络请求；本地存储只保存 Registry 所需字段；文档/测试/Story 示例使用中性路径（如 `D:\work\alpha`、`/work/alpha`），不出现个人目录、真实会话 ID、凭据或 tailnet 主机名。
- **X-07 验证纪律**：`packages/desktop` 不新增自动化测试；仅通过构建、`--fixture`/Story、live 交互、真实宿主人工观察验证；区分“模型/Story 证据”“构建/检查证据”“真实宿主证据”，不得互相升级；真实原生 SQLite 重启、Web localStorage 重载与 server scope 隔离必须由真实宿主验收记录证明。

### 4.10 视觉与交互品质（VIS）

- **VIS-01 视觉一致性**：遵循官方 Rune 侧栏与设置页的设计语言（间距、字号、14/16pt 图标线性风格、圆角、分隔、主题 token）；工作区行、会话行、菜单与对话框与官方界面观感统一，不出现独立“换皮”风格。
- **VIS-02 层级与克制**：工作区头与会话行有清晰层级（缩进/引导线/标题权重/弱化时间与次要操作）；状态图标小而明确；操作按钮低强调并在悬停/聚焦时自然强化，不造成行高或文字位置跳动；空态/不可用态留白得体、说明简洁。
- **VIS-03 设置入口**：新增“自定义侧边栏”卡片复用现有卡片尺寸、选中态与焦点样式，预览示意能一眼区别于“标签页/侧边栏”；三张卡片在同一布局行内对齐，窄宽度下不溢出或挤压标签。
- **VIS-04 交互细节**：对话框使用官方 `DialogSize` 预设、统一按钮顺序与危险样式；悬停/按下/选中/拖拽/折叠反馈与官方一致且平滑，遵守减弱动态；亮/暗/高对比度主题下均清晰，无截断、遮挡或基线错位。

## 5. 最小核心接入面（实现约束）

以下为预期核心触碰面，具体文件命名实现时可调整，但改动总量与范围应保持同级：

| 区域 | 现有位置 / 新增 | 改动性质 |
| --- | --- | --- |
| 独立 feature crate | 新增/补齐 `packages/desktop/features/workspace-registry/{Cargo.toml,src/...}` | 全部 Registry 逻辑、状态机、视图数据、存储协调与 Story 辅助 |
| workspace 注册 | `packages/desktop/Cargo.toml`、`apps/desktop/Cargo.toml` | 加入 feature member/依赖 |
| 宿主适配与注册 | 新增 `apps/desktop/src/workspace/registry.rs`（或同类域目录文件），在 `apps/desktop/src/kernel.rs` 的 `Feature::register` 注册 slot/调度/命令，`exports.rs` 导出 | 薄适配，只读 AppEnv/storage/open_draft_in 等 |
| 侧栏分派 | `apps/desktop/src/shell/view/sidebar.rs`（列表内容分支、stamp 输入）；必要时 `shell/navigation/list.rs` / `shell/tabs/actions.rs` 的可见行/导航顺序分派 | 仅增加自定义模式分支；官方 Tabs/Sessions 列表代码不复制 |
| 设置项 | `features/settings/src/new_navigation.rs`、`lib.rs`、`pages/sidebar_nav.rs`、`search/mod.rs` 等 | 增加第三布局模式 `registry`、卡片与设置搜索、布局同步 |
| 设置文案/i18n | `crates/opencode-i18n/locales/rune/{en,zh,...}.json` | 新增自定义侧边栏与 Registry 文案 |
| `@` 短路径 | `features/mentions`（标签纯函数/插入与 wire）、`session-view`（composer pill 显示、用户气泡徽标）、`apps/desktop/src/session/composer`（插入/复制/草稿/回声） | 显示层与数据层分离；不改 Core/Protocol/Server |
| 复制/回滚 | 无新增改动（仅回归验收） | 保持 `features/history`、消息菜单、服务端 revert 不变 |

禁止事项：不把官方 `shell/navigation` 列表/状态逻辑整体复制到 feature 后各自演化；不在 `features/projects` 中添加自定义 Registry 逻辑；不修改官方 Project 表、不写 `project.name/icon`；不改服务端会话存储格式；不新增 `App` 字段。

## 6. 验收标准

### 6.1 功能验收场景

| 编号 | 场景与预期结果 |
| --- | --- |
| A1 布局开关 | 设置 → 偏好设置 → 常规 → 布局出现“自定义侧边栏”；选择后进入垂直侧栏并保持重启；切回“标签页”“侧边栏”完全恢复官方行为；旧配置不受影响；设置搜索能找到。 |
| A2 同仓库多目录 | 准备同一 Git 仓库的两个不同 clone 目录（如 `D:\A` 与 `D:\01-project\A`），分别登记；自定义侧边栏出现两行/两个独立工作区，会话按各自目录过滤不串；再次登记同一目录不产生第二行。 |
| A3 重命名 | 将两行重命名为不同本地标题；仅本地显示变化，重启保持；官方项目设置/服务端项目名未变；空标题不可保存；未变化不写存储。 |
| A4 移除与恢复 | 移除一行需确认且默认焦点在取消；确认后仅该行消失，目录/会话/历史仍在且可从官方搜索/Inbox 打开；再次添加同目录恢复原标题与原顺序且不重复；重复移除/非法路径/无匹配记录不写存储。 |
| A5 新建对话 | 点击某工作区行快捷新建按钮，打开/聚焦以该目录为上下文的草稿标签页并聚焦输入框；不改变行顺序/折叠；不立即产生服务端会话；发送后会话归属该目录并出现在该行。 |
| A6 状态图标 | 分别制造运行中、等待审批、等待输入/提问、失败、完成未读、已读空闲会话，行仅显示对应主状态符号与语义色；完成未读显示成功勾选，打开后清除；进行中显示动画环；状态与官方标签页头像一致；减弱动态/高对比度可用。 |
| A7 相对时间 | `updated` 为 30 分钟前、1 小时前、1 天前分别显示约 30m/1h/1d；59/60s、3599/3600s、86399/86400s 边界正确；未来时间显示 now；分钟推进后自动更新且不卡顿。 |
| A8 `@` 短路径 | 草稿引用 `src/a/index.ts` 与 `src/b/index.ts` 时分别显示 `@a/index.ts`/`@b/index.ts`（或最短可区分后缀），唯一文件名显示 basename；消息发送后 wire/完整请求仍含完整 `@src/a/index.ts`；悬停显示全路径；复制选区/整条消息恢复完整 `@path`；Undo/继续输入/退格不破坏路径与光标。 |
| A9 复制与回滚 | 用户/助手消息菜单显示“复制消息”“从此消息创建新会话”“撤销此消息”（最新为“撤销”）；复制消息内容完整；在启用快照的 Git 工作区中，助手修改文件后回滚到此前用户消息：消息隐藏、文件恢复到修改前、提示词回到草稿；Undo Toast 可恢复时间线与文件；非快照目录只回滚消息/草稿且有明确说明；失败/超时无残留状态。 |
| A10 添加自动打开 | 添加已有会话的目录后自动展开并打开最近会话；添加无会话目录后自动展开并打开该目录草稿；10 秒超时/打开失败不阻塞侧栏与后续添加；快速连续 Add 只有最后一次生效。 |
| A11 水位线/折叠/滚动 | 默认 5 条，每次 +5，剩余 ≤5 一次展开；运行中/待处理会话自动抬升可见；折叠重置；展开/折叠、拖拽排序、滚动位置重启与重新加载后保持；不可用目录显示不可用且菜单可用。 |
| A12 Server 隔离 | 使用一个 local scope 与一个 distinct 非本地 server（如独立端口/远端 server；不以两个 local 侧车替代），各登记不同目录/标题/顺序/滚动；切换后只显示各自数据并各自恢复；真实存储键符合 REG-03 规则。 |
| A13 隔离性 | 关闭自定义模式时无 Registry 存储读写、无 UI/行为变化；官方 Tabs/Sessions/Projects 全流程回归通过；`git diff` 核心触碰面保持在约定范围；`scripts/guardrails.ps1`（含 `scripts/guardrails/arch-check.mjs`）、`cargo build`、feature clippy、Web 检查通过（按实际运行记录）。 |
| A14 视觉与交互 | 亮/暗/高对比度主题及标准/窄桌面宽度下检查：设置布局三张卡片对齐且预览可区分；自定义侧边栏层级清晰、无截断/遮挡/跳动；重命名与移除对话框通过 `DialogSize` 预设且焦点/危险样式正确；状态/时间/mention 短标签与官方视觉协调，减弱动态下无异常。 |

### 6.2 验证方式与证据边界

- **模型/Story 证据**：fixture 下的 Registry、重命名、移除、顺序、折叠、状态、时间展示与 `@` 标签纯逻辑演示；不等于真实存储或真实宿主证明。
- **构建/检查证据**：`packages/desktop` 下 `cargo build -p opencode-desktop`、feature clippy、`pwsh scripts/web.ps1 -Check`、`scripts/guardrails.ps1`（含 `scripts/guardrails/arch-check.mjs`）。
- **真实宿主证据**：真实 native SQLite 写入、完全退出后重启恢复、真实 Web localStorage 重载恢复、真实 server scope 切换隔离与“无变化不写入”观察；必须由实际运行/人工观察记录，不得以 Story/构建结果替代。真实宿主验收后再标记相关需求完成。

## 7. 参考索引

- 原始需求与本目录图片：`docs/changes/20261225-workspace-registry-v2-remake/requirement.md`、`sidebar-settings-place.png`、`sidebar-project-rename.png`、`undo-and-copy.png`
- 历史完整行为基线（旧 Electron 分支收集）：`docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md`
- 历史阶段文档与决策：`docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/`（尤其 `01-registry-core.md`、`01-decision-remove-noop-expanded.md`、`02-workspaces-navigation.md`、`04-add-open.md`、`05-waterline-expanded.md`、`06-mention-labels.md`）
- 当前工程关键位置：
  - 设置布局：`packages/desktop/features/settings/src/pages/sidebar_nav.rs`、`new_navigation.rs`、`lib.rs`、`pages/general.rs`
  - 官方侧栏与状态/时间：`packages/desktop/apps/desktop/src/shell/view/sidebar.rs`、`shell/navigation/{source.rs,view_model.rs,row.rs}`、`shell/view/sidebar/project_head.rs`
  - Project 身份：`packages/core/src/project.ts`、`packages/desktop/features/projects/src/lib.rs`
  - 新建草稿：`packages/desktop/features/projects/src/host.rs::open_draft_in`、`apps/desktop/src/workspace/projects.rs::open_draft_in`
  - `@` 引用：`packages/desktop/features/mentions/src/{index.rs,lib.rs,wire.rs}`、`packages/desktop/crates/opencode-kit/src/mention.rs`、`packages/desktop/crates/session-view/src/{timeline/user_markdown.rs,user_parts.rs,composer/pills.rs}`
  - 复制/回滚：`packages/desktop/features/history/src/rewind/mod.rs`、`apps/desktop/src/shell/menus/popup/context.rs`、`packages/core/src/session/revert.ts`
  - 当前草稿模型：`packages/desktop/features/workspace-registry/src/model.rs`、`apps/desktop/src/stories/shell/workspace_registry.rs`
- DeepSeek Harness 参考（相对本仓库 `../deepseek-harness`）：
  - `docs/subsystems/workspace.md`
  - `packages/workspace/workspace/src/types.ts`
  - `packages/client/ui-workspace/src/client/rows/Rows.tsx`
  - `packages/client/ui-workspace/src/client/EditProjectDialog.tsx`
  - `packages/client/ui-workspace/src/client/rows/WorkspaceDialogs.tsx`
  - `packages/client/ui-workspace/src/client/path-suffix.ts`
- 旧 `workspace-registry` 分支源码仅作行为参考：`git show workspace-registry:packages/app/src/workspace-sidebar/session-status.ts`、`session-row.tsx`、`packages/session-ui/src/message/mention-label.ts` 等；旧 Electron 代码不迁移到 Rune。
