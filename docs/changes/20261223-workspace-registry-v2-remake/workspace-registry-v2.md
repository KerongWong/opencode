# Workspace Registry v2 功能总览与迁移规格

> 记录日期：2026-12-21
> 来源分支：`workspace-registry`（`b0b597a8d6`）
> 目标分支：`workspace-registry-v2`（基于 `origin/dev` `955c8e29cd`）
> 目标：把旧分支 `workspace-registry` 已经做过的全部功能行为完整收集到一份文档中，作为新 Rust/Rune 架构上行为一致实现的唯一功能总览。

## 1. 背景与目标

旧 `workspace-registry` 分支在旧版 `packages/app`（TypeScript + SolidJS + Electron）中实现了一套自定义工作区侧栏，并附带 `@` 引用短路径、会话行状态/时间、添加目录自动打开、会话水位线、行折叠持久化、独立桌面渠道打包以及若干独立修复。

当前 `dev` 已经发生架构替换：

- 旧 `packages/app`、`packages/session-ui`、`packages/gui-plugins`、`packages/lab` 和旧 Electron 版 `packages/desktop` 已移除；
- 新桌面端在 `packages/desktop`，采用 Rust + Rune（`features/*`、`crates/*`、`apps/desktop`）；
- 新官方桌面已有自己的项目列表、Sessions 侧栏、项目分组、状态分组、置顶/隐藏、用户自定义分区、项目关闭/隐藏等能力，但其项目排序与数据来源不是旧 `workspace-registry` 的显式登记表模型。

本项目的目标不是把旧代码复制到新架构，而是：

- 以旧分支最终行为为准，在新架构上重新实现并保持行为一致；
- 采用独立的 `Workspaces` / `Registry` 导航模式，保留官方现有 `Tabs` 和 `Sessions` 模式；
- 侧栏行、排序、登记/移除/恢复、重命名、不可用目录、展开折叠、水位线、添加后自动打开等全部由本地 registry 数据控制；
- 不复用新官方项目活跃时间排序作为 registry 行排序。

## 2. 行为来源与收集范围

旧分支相对 merge-base `da234d3560a7cac731e2a0609d38e0b8dc69910e` 的改动已核对：

- 代码/配置改动：57 个文件；
- 文档/规划改动：130 个文件；
- 旧 `.planning/`：123 个文件（包含项目、需求、路线图、里程碑、phase 计划/总结/评审/UAT/验证、quick task、debug 记录和交接文档）；
- 旧 `docs/`：设计文档与旧打包文档 5 个文件；
- 旧分支额外 skill：`opencode-packaging`（旧 Electron 打包，已过时）和 `upstream-sync`（已迁移到新分支并更新分支名）；
- 根目录旧调试记录：`debug-file-picker-popup.md`（旧文件选择器弹窗排查记录，仅历史参考）。

本文档的行为依据优先级：

1. 旧分支最终 HEAD 的代码和测试；
2. 旧交接文档 `.planning/handoff/workspace-registry-to-dev.md`；
3. 旧权威设计文档 `docs/designs/workspace-registry-sidebar.md`；
4. 旧 `.planning/` 中最终阶段的需求、UAT、验证和用户定向修正记录；
5. 旧早期 phase 仅作为历史背景，已被后续阶段替换的语义不进入最终需求。

旧来源参考文件：

- `.planning/PROJECT.md`
- `.planning/REQUIREMENTS.md`
- `.planning/ROADMAP.md`
- `.planning/MILESTONES.md`
- `.planning/STATE.md`
- `.planning/handoff/workspace-registry-to-dev.md`
- `.planning/milestones/v2.0-phases/`
- `.planning/milestones/v2.1-*`
- `.planning/milestones/v2.2-*`
- `.planning/phases/08-fold-persistence/`
- `.planning/quick/20261118-queue-slow-class/`
- `.planning/quick/261130-onz-workspace-sidebar-session-rows-refresh-o/`
- `.planning/debug/add-local-folder-draft-hang.md`
- `.planning/todos/completed/add-open-draft-hang.md`
- `debug-file-picker-popup.md`（旧调试记录，仅历史参考）
- `docs/designs/workspace-registry-sidebar.md`
- `docs/designs/project-grouped-sessions-sidebar.md`（旧方案，仅历史参考）
- `docs/designs/build-desktop.md`、`docs/packaging.md`（旧 Electron 打包，仅历史参考）

## 3. 完整功能规格

### 3.1 工作区登记表与侧栏核心

#### 数据模型

每个工作区登记记录包含：

- `directory`：归一后的绝对目录路径，同时作为记录主键；
- `title`：仅用于侧栏显示，默认为目录最后一段；
- `order`：用户排序序号；
- `createdAt`：创建时间；
- `removedAt`：存在表示该行已从侧栏隐藏，不删除记录；
- 同一 server scope 的持久化文档还包含：
  - `entries`：登记记录列表；
  - `scrollTop`：侧栏滚动位置；
  - `expanded`：行折叠状态映射（`Record<rowKey, boolean>`）。

持久化 key 为 server scope 下的 `workspace-registry.v1`。旧 Electron 桌面端经 IPC 落到 `drafts.sqlite`，旧 Web 端落到 `localStorage`。旧 `workspace-sidebar-ui.v1` 已被废弃，零读零写；会话水位不持久化。

#### 行来源与可见性

- 侧栏行**只来自登记表中未移除的条目**，按 `order` 升序排列。
- 未登记的目录即使存在历史会话也不出现。
- 不提供 `Ungrouped` / `其它` 等兜底分组。
- 不从会话历史或 git worktree 清单推导行。
- 同一 git 仓库的两份不同本地目录登记后是两行，各自显示各自目录的会话；同一分支也允许。
- 行内会话按服务端 `session.list({ directory, limit: 50, parentID: null, order: "desc", archived: false })` 精确等值目录过滤；**不包含子目录会话**。
- 行内没有会话时行仍保留，显示空会话状态。

#### 登记与默认标题

- 添加使用系统目录选择器，返回绝对路径后先做目录归一。
- 目录已存在（包括已移除记录）时静默复用既有记录：清除 `removedAt`，保留原标题和原顺序。
- 新目录追加到列表末尾，`order = max(order) + 1`；已移除记录也占位。
- 默认标题取目录最后一段；根目录、Windows 盘符根、UNC 共享路径有专门处理（如 `/`、`C:`、`//server/share`）。
- 用户重命名过的标题不随目录改名自动变化。
- 空登记表只显示空提示和 `Add local folder` 动作，不自动创建工作区。
- 文件夹选择器允许登记不存在的路径；登记后按目录可用性探测显示为不可用状态。
- 同一目录重复登记静默复用，不产生第二行。

#### 路径归一与目录身份

- 折叠重复分隔符、去掉末尾分隔符。
- Windows 路径额外处理：`\` 统一为 `/`、盘符大写、盘符根保留 `C:/`、UNC 共享保留 `//`；Linux/macOS 保持大小写敏感和原有反斜杠语义。
- 空字符串、纯空白和相对路径被拒绝，不伪造根目录、不抛错。
- 已知限制：客户端没有 `fs.realpath`，符号链接别名、Windows 8.3 短名、Linux/macOS 大小写不敏感文件系统可能被登记成两行。
- 平台判断：桌面端由 `Platform["os"]` 经 `hostPlatform` 映射到 `win32`/`linux`/`darwin`；Web 端通过 `detectHostPlatform(navigator.platform)` 推断，修复过 Windows 浏览器被误判为 linux 导致 register/remove 静默失效的问题（旧提交 `62fb6cbabb`）。
- 服务端拼写校准：非空会话列表返回的 `location.directory` 经归一后作为该行存储拼写；只接受同一目录 key 的拼写，不跨行串用；空列表回退本地归一；旧记录首次非空加载自愈。

#### 重命名

- 只写登记记录的 `title`，允许与其他行重名。
- trim 后为空或未变化时不写。
- 不修改 `project.name`、`project.icon`、目录、git 状态或任何会话数据。
- 重启后保持。
- 重命名对话框在输入 trim 后为空时禁用 Save。
- 未变化或非法输入保持原引用，不触发持久化写入。

#### 移除与恢复

- 移除前二次确认，危险按钮执行移除，默认焦点在 Cancel。
- 移除只写 `removedAt`，不删除记录、不删除目录、不删除会话；重复移除保留第一次写入的时间戳，已移除或不可登记目录的移除为 no-op。
- 移除后行在侧栏不可见，但该目录的会话仍可从 Inbox、命令面板会话搜索、会话深链接等其它入口访问。
- 重新登记同一目录时清空 `removedAt`，恢复原记录、原标题和原顺序。

#### 排序与滚动

- 拖拽行写 `order`：对当前可见行按传入顺序写入 `order = index`，已移除和未出现在列表中的记录保持不变；`[data-workspace-action]` 元素不触发拖拽。
- 已移除记录不占回可见位置；新登记追加到末尾。
- 侧栏滚动位置按 server 持久化 `scrollTop`。
- 滚动事件使用 `requestAnimationFrame`，每帧最多写一次。
- 挂载后一帧及 `registry.ready` 水合后恢复滚动位置；仅当当前 `scrollTop === 0` 时恢复，避免覆盖用户滚动。

#### 目录不可用

- 每次 `load` / 重连逐行使用只读 `file.list` 探测可用性，不靠会话数推断。
- 事件刷新不再额外探测。
- 目录缺失或改名后行保留并显示 `Folder unavailable`。
- 不可用行禁用展开，但保留菜单和拖拽，可重命名或移除。
- 不自动跟随新路径、不静默消失。

#### 会话事件与刷新

- `session.created` 按 `location.directory` 匹配可见登记行。
- `session.archived`、`session.unarchived`、`session.deleted`、`session.renamed` 通过内存中的 `sessionID → rowKey` 映射只刷新相关行；未命中的纯 ID 事件忽略，不做全局重扫。
- `session.deleted` 先从行内移除再刷新，避免失败响应复活已删除会话。
- 活动事件 `session.inbox.enqueued`、`session.execution.succeeded`、`session.execution.failed`、`session.execution.interrupted`（忽略 `reason === "shutdown"`）触发所在行刷新，使行内年龄与排序跟随会话活动；事件用微任务合并，单行单飞（`inflight` / `dirty` / `pendingProbe`）。
- 重连 `connected` 时整表 `load`；`untrack` 隔离自身 store 写入。
- 展开行时若该行尚无数据且不是不可用状态，懒触发一次 `refreshRow`，不阻塞渲染。
- 会话列表首屏最多 50 条，无真正 cursor 分页（延期项）。

#### 交互细节

- 行菜单支持指针点击、右键 `contextmenu`、键盘 `Shift+F10`。
- 行头菜单提供重命名和移除。
- 点击会话通过 `openProjectSession(conn, directory, session, { preview: true })` 以预览 tab 打开；侧栏挂载时调用 `createSidebarActivityListener()` 保留预览 tab 升级行为。
- 连接变化时使用 `<Show when={connection()} keyed>` 重建持久化 registry 实例，切换 server 不串数据；首帧同步读取 persisted store，不使用 `createResource`/`Suspense`，`Loader` 仅作加载指示。

### 3.2 Interface Mode 的 Projects 模式与默认渠道

- `appearance.tabLayout` 增加 `"projects"` 第四模式。
- 新增 `defaultTabLayout`：`VITE_OPENCODE_CHANNEL === "projects"` 时默认 `"projects"`，否则 `"horizontal"`。
- 保留并允许 `general.sidebarOrganize` 的 `"projects"`；在 `sidebarOrganizeOptions` 的原型和普通列表中加入 `"projects"`。
- Interface mode 选项新增 `Projects`，预览图支持 `projects`。
- 当 `tabLayout() === "projects"` 或 `sidebarOrganize() === "projects"` 时渲染 `<SidebarWorkspaces />`，位于原 `SidebarCustomized` 分支之前。
- `--sidebar-divider-bleed` 条件包含 `tabLayout() === "projects"`。
- `SeedInput` 类型、`env.d.ts`、`vite.js` 的 channel 联合允许 `"projects"`。
- 旧测试验证 `tabLayout` 四值往返、`resolveSidebarOrganize("projects", ...) === "projects"`，其它选项列表回退 `consolidated` / `customize`。

### 3.3 会话行状态与相对时间

- 状态集合：`failed`、`approval`、`input`、`working`、`unread`、`idle`。
- 优先级：`failed > approval > input > working > unread > idle`；`failed` 不要求 `unread`。
- 状态标记：
  - `failed`：close / danger；
  - `approval`：circle-exclamation / warning；
  - `input`：help / warning；
  - `working`：`ActivityRing` / info，使用 `var(--v2-state-fg-info)`；
  - `unread`：check / success；
  - `idle`：无标记。
- 颜色只使用语义 token（`text-v2-state-fg-*`）。
- 相对时间 `elapsedBucket` 基于 `session.time.updated`：
  - `< 60s` → `now`；
  - `< 60m` → `Nm`；
  - `< 24h` → `Nh`；
  - 否则 `Nd`；
  - 边界：59/60、3599/3600、86399/86400；未来时间钳制。
- 行组件保留原有菜单、重命名、删除、导出、Toast 等行为；新增状态标记、11px `tabular-nums` 相对时间、sr-only 状态名；复用既有 `sidebar.inbox.time.now` / `elapsed.*` / `status.*` i18n key；行标题/内容使用 `dir="auto"` 截断。
- 双粒度时钟：
  - body 常驻分钟级 interval；
  - 仅当至少一个可见行处于 `working` 时启用秒级 interval，行通过 `onWorkingChange` 注册/注销；
  - 无 working 会话时不运行秒级定时器。
- 状态来源与 tab 头像一致：pending request（permission/form）、family busy、unread、outcome。

### 3.4 添加文件夹后自动展开并打开会话

- 纯状态机 `transitionAddOpen`：
  - 状态：`idle`、`awaiting`、`opening`、`failed`；
  - 事件：`registered`、`sessions.ready`、`watch.timed-out`、`opened`、`open.failed`、`disposed`；
  - `attempt` 递增防陈旧：第二次 Add 使前一次结果失效；
  - `disposed` 终止并清理；
  - 10 秒超时静默失败；
  - `failed` 不阻塞下一次 Add。
- driver 在侧栏边缘执行副作用：
  - Add 成功后自动展开该行；
  - 等待行数据就绪；
  - 有会话则打开最近一个；
  - 无会话则新建并打开草稿；
  - 打开失败落到 `failed` 静默停止，不弹错、不阻塞侧栏。
- 旧 v2.1 的持久化展开态 `workspace-sidebar-ui.v1` 已被 v2.2 水位模型替换，不再复活。

### 3.5 会话列表水位线

- 常量：基线 5，自动最大 50。
- 每行默认显示 5 条，底部显示 `Show N more`；每次点击增加 5 条；剩余隐藏数 `<= 5` 时一步展开到总数，按钮消失。
- `total <= 5` 不折叠。
- 没有 `Show less` 按钮；收起只通过折叠工作区行。
- `working`、`approval`、`input` 或当前 active 会话在首 50 条内（`index <= 50`，0-based）自动抬升水位到 `index + 1`。
- `unread` 不抬升；`failed`、`idle` 不抬升。
- 水位基线 `max(5, required)`；水位只升不降。
- 需求从整行会话数据（包括水位以下未挂载的行）派生，不依赖已挂载 `SessionRow` 回调。
- 自动抬升 driver 只处理已展开且数据就绪的行，对每行已加载的全部会话（每行最多 50 条）计算需求；状态从实时数据读取，而不是从已挂载行上报。
- 渲染期单调抬升，完成后不回落；稳态零写入；`untrack` 隔离读写。
- 折叠行时水位重置为 `max(5, 注意力要求)`，避免立即被单调抬升顶回。
- 水位是内存态，不持久化；刷新、重载、重启回基线。

### 3.6 `@` 引用短路径

核心语义：显示缩短，数据/协议永远使用全路径；只做同一 draft（composer）或同一消息内消歧，不做全局同名消歧。

- `mentionLabels(paths)` 纯函数：
  - 同一 basename 唯一时返回 basename；
  - 同一作用域多个同名文件时返回最短可区分后缀，按段窗口增长；
  - 支持多级同名链、混合分隔符、根路径回退、尾分隔符修剪；
  - 大小写不折叠。
- 已发送消息渲染：
  - `data-highlight="file"` segment 显示缩短 label；
  - 外层 span 的 `title` 和 `data-path` 为完整路径（不含 `@`）；
  - agent/link 分支、正文、wire 不变；
  - 查不到 label 时回退原文；
  - file 片段身份源是 `file.mention.text.slice(1)`；
  - `data-path` 供复制时恢复完整 `@路径`。
- 复制/选区：
  - 复制包含 file mention 的选区时原子替换为完整的 `@路径`，即使选区从缩短 label 中间开始或结束也复制整段；
  - session reference 逻辑保持。
- Composer：
  - file pill 显示 `@` + 缩短 label，`title` 为完整路径；
  - label 作用域是整个 draft 的非 attachment file parts；
  - `parseComposerEditor` 对 file 片段优先使用 `original.content`（完整 `@path`），确保 wire/正文/提交仍为全路径；
  - `matchMention` 对 file 片段跳过 label 比较，以 `dataset.path` / `mime` / `filename` 判定身份；
  - `mentionParts` WeakMap 记录 pill → 原 part；`getNodeLength` 中 file pill 按 `part.content.length` 计算；光标位置按完整 `@path` 语义；
  - 原生 undo 重新插入丢失 part 时按 `stored part → dataset.path → label text` 回退：`dataset.path` 存在时 content 取 `"@" + dataset.path`，否则才用 label 文本，保证 offsets 仍按完整路径计算；
  - `ComposerEditor` 的 `onCopy` 将选区内 file pill 通过 `composerClipboardText` 写回完整 `@path`：克隆选区并把 `[data-mention="file"]`、`[data-mention="reference"]` pill 重写为 `"@" + dataset.path`；没有 file pill 命中时返回 `undefined` 让浏览器默认复制；仅当选区在 editor 内生效。
- 约束：正文、wire、请求序列化、模型、提交、TUI/core/server 均不改；`session-ui/package.json` 仅新增 exports 一条。
- `mentionLabels` 尾分隔符修正：`/a/b/` 与 `/x/b` 应得到 `a/b` / `x/b` 而不是 `b/`；但 `/`、`C:\`、`C:/` 这类根路径或裸盘符保留原路径，避免标签退化成空或 `C:` 冲突。
- 旧 e2e `packages/app/e2e/regression/composer.spec.ts` 回归：文件夹中的 file mention 后继续输入正文不会重新打开 `@` 菜单，pill 显示 basename，最终提交仍为完整 `@路径`。
- 明确排除：dsh `distinguishingPathSuffixes()` 的全局 workspace 消歧不移植。

### 3.7 工作区行折叠状态持久化

- `workspace-registry.v1` 增加 `expanded: Record<rowKey, boolean>`，初值 `{}`；缺字段视为折叠。
- store 新增 `expanded(key)` / `setExpanded(key, value)`：
  - 挂载在同一个 persisted registry 实例上有序水合，避免第二个 store 首帧闪烁；
  - 折叠写入 `false` 时实际删除 key（不持久化 `false`）；
  - `remove()` 同时清理该目录的折叠 key；
  - 逐条容错：`expanded` 每个值使用 `Schema.catchDecoding(() => Option.none())`，单个非法值只丢该条，合法兄弟保留；整表损坏只回退 `expanded = {}`，`entries` / `scrollTop` 不丢；
  - 旧文档无 `expanded` 时解码后 entries / scrollTop 保留，`expanded` 回退 `{}`。
- 侧栏：
  - 删除组件内 `ui.expanded`；
  - 行展开/折叠与 Add 后自动展开全部走 registry store；
  - `open = expanded && !unavailable` 唯一驱动 `aria-expanded`、chevron 和内容显示；
  - 未操作过的行默认折叠；新登记行自动展开并持久化为展开；
  - 水位仍为内存态，语义不变；
  - 旧 e2e `packages/app/e2e/regression/home.spec.ts` 包含真实点击折叠 → `page.reload` 回归（展开的行仍展开、其它行仍折叠、折叠后 reload 仍折叠）。

### 3.8 打包、渠道身份与上游同步工具

旧架构下把 fork 做成可与官方安装并存的独立桌面应用，相关改动需要在 Rune 架构重新评估落点：

- 渠道 `projects`（原 `fork`，quick task 改名）：
  - productName `OpenCode Projects`；
  - appId `ai.opencode.desktop.projects`；
  - protocol scheme `opencode-projects`；
  - 无自动更新源；
  - CLI 编译期 channel 自动派生 `service-projects.json`、端口 `10000 + hash("projects") % 50000`、数据库 `opencode-projects.db`。
- 渠道 `test`：
  - `OpenCode Test` / `ai.opencode.desktop.test`；
  - 独立身份、无更新源，用于人工验证。
- 默认打包渠道：`resolveChannel()` 未设置或无法识别时返回 `projects`，确保本机不误产出 dev 身份。
- 构建期守护：
  - `copyCliToResources` 启动 `opencode --version` 校验实际版本与 `package.json` 一致；
  - `registration-file.ts` 镜像 CLI `filename()` 规则（`latest` / `dev` / `beta` / `next` → `service.json`，其它 → `service-<channel>.json`）；
  - `background-service.ts` / `sidecar-probe.ts` 按当前 channel 探测注册文件；
  - 无 `publish` 配置时不写 `app-update.yml`；
  - `copy-icons.ts` 将 `projects` 显式映射到 dev 图标源目录（没有独立 projects 图标目录）；
  - `electron.vite.config.ts` 的 `resolveChannel` 将 `local` 归到 `dev`，其余放行 `projects`；
  - 捆绑的 `opencode-cli` 本身也必须以 `OPENCODE_CHANNEL=projects` 构建，否则会打开官方数据库、无法做到后台服务隔离；
  - 旧打包顺序：先构建 12 个目标 CLI，再 desktop build、pack 出免安装目录，复制到仓库外后再用 `OPENCODE_DESKTOP_APP` 跑 NSIS（`pack` 会先清空 `dist/`）；
  - `project` 表的 `name`/`icon` 不得被 registry 重命名写入（旧验证要求在 DB 中核对无写入）。
- 涉及旧文件：`packages/desktop` 的 Electron 配置/脚本/主进程常量/身份/服务探测，`packages/plugin/src/gui/core.ts` 的 `Channel` 联合，旧 `script/package-desktop.ts`（未提交本地脚本，依赖旧打包链，不作为新实现依据）。
- 文档/skill：旧 `docs/designs/build-desktop.md`、`docs/packaging.md`、旧 `opencode-packaging` skill 均绑定旧 Electron 架构，只作为历史参考。

### 3.9 独立修复与维护项

- Client location alias 修复：
  - 旧修复给 `locationResource` 增加 canonical→requested 别名注册表，`agent` / `vcs` 加 `{ alias: true }`；
  - 解决客户端目录正斜杠拼写与服务端 canonical 反斜杠拼写分叉导致 agent 缺失、分支不显示的问题，具体表现为 Add-folder 自动打开的草稿发送时 `agentMissing` 永不翻转、提交闸门永挂、无网络请求转圈；
  - 旧提交 `40c930a6c7`，回归测试在 `packages/client/test/solid-data.test.ts`；
  - 当前新 `dev` 的 `packages/client/src/solid/data.ts` 只有简化 alias 发布，没有完整注册表，`agent` / `vcs` 仍未启用 alias；
  - 旧分支记录但未处理的遗留：`command`、`integration`、`mcpServer`、`reference`、`shell`、`usageLimits`、`config`、`websearch` 同样没有 alias；`location.syncInfo` 的 `info` 仍只发布 canonical key；文件夹选择器允许登记不存在路径。
- Request queue 慢分类：
  - 旧修复把 `/api/location`（首次项目解析可能执行 git）和 `/api/file`（可用性探测遍历文件系统）列为 slow 请求，使其占用 slow slots（上限 2）而不是普通预算（上限 4），避免首次解析/探测风暴阻塞 `session.create` 等用户发送；
  - 旧 `packages/app/src/runtime/server/request-queue-machine.ts` 已随旧 app 删除，新 Rune 架构没有找到等价 fast/slow 队列，需要重新评估而不是直接移植。
- `script/check-greys.ts` Windows 路径归一：新 `dev` 已包含 `path.sep` 归一，无需迁移。
- `.gitignore` 忽略 `.bun-cache`：旧分支已添加；新分支当前缺失，可按需补。
- 旧插件宿主 fixture 同步、旧 app e2e/composer 回归、旧调试脚本 `packages/app/repro.debug.ts`：绑定旧架构，新 `packages/desktop/AGENTS.md` 禁止在桌面端添加自动化测试，需要改为 Rune fixture/story/实机验证或留在旧分支作为参考。
- 旧 `docs/`、`.planning/` 归档和旧 skill 不整体迁移；`upstream-sync` 已更新分支名并迁移到新分支，旧 `opencode-packaging` 不迁移。

### 3.10 明确排除、延期与废弃项

旧 `.planning` 中明确排除或延期的行为，不应在新实现中复活：

- 从会话历史推导工作区行（v1.0 旧模型）；
- 任何 `Ungrouped` / `其它` 兜底分组；
- 按 git worktree 清单自动成行；
- 子目录会话归入父行；
- 自动跟随目录改名；
- 冷启动自动打开最近修改的会话；
- 消息级“撤销 + 复制”入口（旧上游 App 已有，不重复实现）；
- 全局 workspace 同名消歧；
- `@` wire/正文格式变更；
- 会话水位持久化；
- 恢复 `workspace-sidebar-ui.v1` 或 `revealed` 旧字段；
- 整条侧栏的收起/展开；
- 旧版真正的 cursor 分页（首屏最多 50 条）；
- 行级中间操作（归档会话、显示文件数量等）；
- `@opencode/ui/activity-ring` 无 layer CSS 根因修复；
- `Working {{duration}}` 等待时长标签、悬停、进度环；
- TUI / core / server 的无关改动；
- 旧 Electron 打包脚本与旧 Electron 版桌面代码。

## 4. 旧分支改动文件索引

旧分支相对 merge-base 的代码/配置改动共 57 个文件，按范围归类如下，作为完整性核对清单：

### Workspace Sidebar 新模块（14 个）

`packages/app/src/workspace-sidebar/`：

- `packages/app/src/workspace-sidebar/index.ts`
- `packages/app/src/workspace-sidebar/registry.ts`
- `packages/app/src/workspace-sidebar/registry.test.ts`
- `packages/app/src/workspace-sidebar/sessions.ts`
- `packages/app/src/workspace-sidebar/sessions.test.ts`
- `packages/app/src/workspace-sidebar/store.ts`
- `packages/app/src/workspace-sidebar/store.test.ts`
- `packages/app/src/workspace-sidebar/sidebar.tsx`
- `packages/app/src/workspace-sidebar/dialogs.tsx`
- `packages/app/src/workspace-sidebar/session-row.tsx`
- `packages/app/src/workspace-sidebar/session-status.ts`
- `packages/app/src/workspace-sidebar/session-status.test.ts`
- `packages/app/src/workspace-sidebar/add-open-machine.ts`
- `packages/app/src/workspace-sidebar/add-open-machine.test.ts`

### 旧 App 其余改动（19 个）

- `packages/app/src/composer/editor/editor.tsx`
- `packages/app/src/composer/editor/dom.ts`
- `packages/app/src/composer/editor/dom.test.ts`
- `packages/app/src/composer/editor/editor.test.ts`
- `packages/app/src/env.d.ts`
- `packages/app/src/runtime/i18n/en.ts`
- `packages/app/src/runtime/server/request-queue-machine.ts`
- `packages/app/src/runtime/server/request-queue.test.ts`
- `packages/app/src/settings/model.tsx`
- `packages/app/src/settings/model.test.ts`
- `packages/app/src/settings/general/interface-mode.tsx`
- `packages/app/src/shell/navigation/model.ts`
- `packages/app/src/shell/shell.tsx`
- `packages/app/src/shell/titlebar/titlebar.tsx`
- `packages/app/src/shell/titlebar/sidebar-customized.tsx`
- `packages/app/vite.js`
- `packages/app/e2e/regression/composer.spec.ts`
- `packages/app/e2e/regression/home.spec.ts`
- `packages/app/repro.debug.ts`

### Client（2 个）

- `packages/client/src/solid/data.ts`
- `packages/client/test/solid-data.test.ts`

### 旧 Desktop 打包与渠道（13 个）

- `packages/desktop/electron-builder.config.ts`
- `packages/desktop/electron.vite.config.ts`
- `packages/desktop/script/copy-icons.ts`
- `packages/desktop/script/pack.ts`
- `packages/desktop/script/utils.ts`
- `packages/desktop/script/utils.test.ts`
- `packages/desktop/src/main/constants.ts`
- `packages/desktop/src/main/identity.ts`
- `packages/desktop/src/main/service/background-service.ts`
- `packages/desktop/src/main/service/cli-version.ts`
- `packages/desktop/src/main/service/registration-file.ts`
- `packages/desktop/src/main/service/registration-file.test.ts`
- `packages/desktop/src/main/service/sidecar-probe.ts`

### 旧 Plugin（1 个）

- `packages/plugin/src/gui/core.ts`

### 旧 Session UI（6 个）

- `packages/session-ui/package.json`
- `packages/session-ui/src/components/markdown-session-links.ts`
- `packages/session-ui/src/components/markdown-session-links.test.ts`
- `packages/session-ui/src/message/mention-label.ts`
- `packages/session-ui/src/message/mention-label.test.ts`
- `packages/session-ui/src/message/message-content.tsx`

### 根目录与脚本（2 个）

- `.gitignore`
- `script/check-greys.ts`

### 文档、规划与技能

- `.planning/` 共 123 个文件，包含项目文档、需求、路线图、里程碑归档、phase 计划/总结/评审/UAT/验证、quick task、debug 记录、交接文档和旧代码库地图；
- `docs/designs/build-desktop.md`
- `docs/designs/project-grouped-sessions-sidebar.md`
- `docs/designs/projects-sidebar-wireframe.png`
- `docs/designs/workspace-registry-sidebar.md`
- `docs/packaging.md`
- `.opencode/skills/opencode-packaging/SKILL.md`
- `.opencode/skills/upstream-sync/SKILL.md`
- `debug-file-picker-popup.md`（根目录旧调试记录）

## 5. 新架构落点与当前状态

### 新架构相关代码位置

- `packages/desktop/apps/desktop/src/shell/navigation/`：新的 Sessions 侧栏运行时、视图模型、行、分区、拖拽、隐藏、搜索等；
- `packages/desktop/apps/desktop/src/shell/view/sidebar/`：侧栏渲染、行组件、标题、折叠、置顶区域等；
- `packages/desktop/features/projects/`：项目列表、跨服务器 Home、项目添加、项目隐藏/关闭、目录选择器；
- `packages/desktop/features/settings/src/new_navigation.rs`：新导航设置（Tabs / Sessions、排序、分组、行操作、行布局等）；
- `packages/desktop/features/mentions/`：`@` 提及搜索、附件标签、wire 编码；
- `packages/desktop/crates/session-view/`：已发送消息渲染、composer、附件/提及显示；
- `packages/desktop/crates/opencode-kit/`：HTTP 客户端、会话/项目/路径模型、事件流；
- `packages/desktop/crates/opencode-servers/`：多服务器、Home 状态机、项目目录 key；
- `packages/desktop/crates/opencode-storage/`：SQLite / localStorage 持久化；
- `packages/desktop/features/settings/src/pages/appearance.rs` 与字体相关代码：现有外观设置；
- `packages/client/src/solid/data.ts`：仍保留的 TS client location 资源实现。

### 当前已具备或部分具备的能力

- 路径归一：新 Rust 已有 `comparable_path`、`same_directory_key`、`same_directory`，覆盖 Windows 盘符、分隔符、尾斜杠、UNC、大小写规则；
- 会话实时刷新：新导航已基于会话、运行、未读、请求、Inbox、项目事件刷新；
- 会话相对时间：新导航有 `AgeBucket`（now / 分钟 / 小时 / 天 / 周 / 月 / 年）和显示开关；
- 状态标记：新导航已有运行中、审批/问题、失败、未读、空闲状态标记及 Rune 主题 token；
- 项目添加/隐藏/关闭：新架构有 Add project、文件夹对话框、远程目录选择、项目隐藏/关闭记录、项目重命名（写入服务端项目名）；
- 导航设置与用户分区：新架构有 Tabs / Sessions 模式、排序、分组、置顶、隐藏、用户自定义分区、手动分组折叠持久化等；
- `@` 提及基础：新架构有 `@` 搜索、附件标签、agent/skill/file/session 提及和 wire 处理，但没有最短路径后缀消歧；
- 独立修复：`script/check-greys.ts` 已包含路径分隔符归一。

### 需要在新架构补齐的核心缺口

- 显式 workspace registry 数据模型与 `workspace-registry.v1` 持久化；
- 独立 `Workspaces` / `Registry` 导航模式及侧栏渲染；
- 精确目录会话投影、行级事件刷新、目录可用性探测；
- 本地重命名、移除掩码、恢复原记录/标题/顺序、拖拽排序、滚动位置恢复；
- 不可用目录行、空登记表空态；
- 添加文件夹后自动展开并打开最近会话或新建草稿；
- 会话行状态优先级/标记按旧规格复刻，以及双粒度时间刷新；
- 会话水位线整套行为；
- `@` 短路径纯函数、消息渲染、composer pill、复制完整路径和光标语义；
- registry 行折叠持久化与旧文档/脏数据容错；
- `projects` / `test` 渠道身份、默认渠道打包、无自动更新与构建期校验（如仍需要独立安装包）；
- `packages/client` location alias 注册表修复；`.bun-cache` 忽略配置。

### 新架构实现约束

- `packages/desktop/AGENTS.md` 禁止在 `packages/desktop` 内添加自动化测试（`#[test]`、测试文件、mock、golden/snapshot、测试基准等）；验证通过构建、运行、`--fixture`、story 或 live 完成；
- 新功能必须使用显式状态机，避免用多个布尔值/时间戳/计数器组合表示状态；
- 遵守文件大小上限、目录结构、性能/内存、`Tracked` 隔离、motion/disclosure 等 guardrail；
- 修改公共 Protocol / Server `HttpApi` 时需在 `packages/client` 运行 `bun run generate`，同时生成 Rust client API 文件（需要 `rustfmt`）；
- 新分支不迁移旧 `packages/app`、`packages/session-ui`、`packages/gui-plugins`、`packages/lab` 及旧 Electron 桌面代码。

## 6. 推荐实施切片

按行为依赖拆成以下可独立验证的切片，便于后续在 `.planning` 或计划文档中展开：

- **切片一：Registry 模型与持久化**
  - 数据 schema、路径归一、默认标题、登记/复用/移除恢复、排序字段、`expanded` / `scrollTop` 文档容错、server scope 存储映射；
  - 先实现纯逻辑与存储，不接 UI。
- **切片二：独立导航模式与侧栏行**
  - 新增 `Workspaces` / `Registry` 导航模式；
  - 行渲染、空态、不可用态、重命名/移除对话框、右键/键盘菜单、拖拽排序、滚动恢复；
  - 保留官方 `Tabs` / `Sessions` 不受影响。
- **切片三：会话投影与事件**
  - 按登记目录查询会话、精确目录过滤、行内 50 条限制；
  - session 创建/归档/恢复/删除/重命名/活动事件刷新、重连全量刷新、会话可用性探测；
  - 会话行状态/时间、双粒度刷新、预览 tab 打开。
- **切片四：添加文件夹自动流程**
  - 系统目录选择器、登记、自动展开、等待数据、打开最近会话或新建草稿、10 秒超时状态机。
- **切片五：水位线与行折叠持久化**
  - 水位线模型、注意力抬升、折叠重置、无 `Show less`、内存态；
  - 行展开状态持久化与旧文档/脏数据容错。
- **切片六：`@` 短路径**
  - 最短可区分后缀纯函数、消息渲染、composer pill、复制/选区恢复完整路径、光标与 undo 语义；
  - 新架构中需分别改 `features/mentions`、`session-view`、composer 相关模块。
- **切片七：独立修复与打包**
  - client location alias 修复、`.gitignore` `.bun-cache`；
  - 如仍需要独立渠道安装包，按 Rune 打包链重新设计 `projects` / `test` 渠道身份、无自动更新和默认渠道逻辑。

## 7. 验收方式

由于新 `packages/desktop` 禁止自动化测试，验收采用：

- 构建与运行桌面端：`cd packages/desktop` 下使用 Rune 构建/运行命令，通过 `--fixture`、story 或 live 模式观察；
- 旧分支已有的行为用例（旧单测/e2e/UAT 场景）只作为人工验收步骤参考，不把测试代码搬入 `packages/desktop`；
- 重点验收场景：
  - 两个 clone 登记为两行，各自只显示本目录会话；
  - 未登记目录不出现，无兜底分组；
  - 重命名不写服务端 project 名，重启保持；
  - 移除后行消失、会话仍可从其它入口访问，重新登记恢复原标题和顺序；
  - 拖拽排序与滚动位置重启保持；
  - 目录缺失显示不可用、不自动跟随；
  - 添加文件夹后自动展开并打开最近会话或草稿；
  - 水位线默认 5、+5、剩余不超过 5 全部展开、无 Show less、注意力抬升且未读不抬；
  - `@` 引用显示短路径、title 完整路径、复制/提交/wire 保持完整路径；
  - 行折叠状态重启保持、旧文档/脏数据不丢 entries/scrollTop；
  - 官方 `Tabs` / `Sessions` 模式行为不被破坏；
  - 如启用打包渠道，安装身份、服务文件、端口、数据库、无更新源均符合预期。

## 8. 风险与已知限制

- 新架构与旧架构差异很大，所有旧 TS/Solid 实现都需要重写，不能直接 cherry-pick 旧代码；
- 旧 `workspace-registry.v1` 数据若要导入新存储，需要额外设计迁移路径（旧 Electron localStorage/drafts.sqlite → 新 Rune 存储）；
- 旧折叠 e2e 走的是 Web 同步 `localStorage` 路径；桌面端同一 `workspace-registry.v1` 文档经 IPC 异步水合，旧分支没有桌面 shell 端到端测试，只保留用户重启观察项；
- 新官方项目的 `usedProjectIDs`、`closedProjectIDs`、项目排序和关闭项目逻辑会与自定义 registry 并存，必须明确只在 `Workspaces` / `Registry` 模式使用 registry 数据，避免状态串用；
- 客户端无 `fs.realpath` 的旧限制在新架构同样存在或需要额外解决，符号链接/8.3 短名/大小写不敏感文件系统可能产生重复登记；
- 新桌面端禁止自动化测试，验证成本主要在人工/交互场景和 story/fixture 场景；
- 新 Rune 打包链没有旧 Electron 的 `projects` / `test` 渠道常量与脚本，打包隔离需要按新架构重新实现；
- `packages/desktop` 的文件大小、显式状态机、内存与性能 guardrail 会限制实现拆分方式，需按模块拆分而不是集中大文件。
