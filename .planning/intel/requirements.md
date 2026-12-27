# Requirements

## REQ-plugin-isolation
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 新增的自定义侧边栏尽量以类似插件的方式加入，不破坏原有功能与代码，以减少后续同步官方 upstream dev 时的合并冲突。
- acceptance: absent
- scope: 插件形式; 上游同步; 自定义侧边栏

## REQ-layout-settings-entry
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 在 Desktop 应用“设置 → 偏好设置 → 常规 → 布局”中新增自定义侧边栏的设置入口（参考 sidebar-settings-place.png 标红位置）。
- acceptance: absent
- scope: 设置位置; 布局

## REQ-workspace-per-directory
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 侧边栏按工作区（项目）分类对话；同一 git 工程在不同本地文件夹中的 clone 应作为多个并列 item 显示，而不是相互替换。
- acceptance: absent
- scope: workspace 分类; 同仓库多目录

## REQ-workspace-rename
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 侧边栏支持项目重命名，仅在本桌面端侧边栏显示生效，不修改工程目录中的内容。
- acceptance: absent
- scope: workspace 重命名; 本地显示

## REQ-workspace-remove
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 侧边栏提供 remove workspace 功能，仅从侧边栏移除显示，不影响会话记录等其它内容。
- acceptance: absent
- scope: workspace 移除; 本地显示

## REQ-new-session-button
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 侧边栏中每个 workspace 旁提供可开启新对话（new session）的快捷按钮。
- acceptance: absent
- scope: new session 快捷按钮

## REQ-session-status-icons
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 会话行需显示进行中（类似 progress bar）、完成、已有提问等内容的状态标志，并处理未读消息显示是否与已完成冲突。
- acceptance: absent
- scope: 会话状态图标; 未读

## REQ-session-relative-time
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 每个对话显示最后一次对话时间（如 30m、1h、1d 之类）。
- acceptance: absent
- scope: 对话时间

## REQ-file-mention-short-path
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: `@` 引用文件当前显示全路径、占用较长 prompt，应参考 workspace-registry 实现文件缩写。
- acceptance: absent
- scope: 文件缩写; @ 引用

## REQ-message-copy-undo
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement.md
- description: 对话中支持撤回消息并撤回操作，同时支持复制对话（参考 undo-and-copy.png 与 workspace-registry 分支已有实现）。
- acceptance: absent
- scope: 对话复制; 回滚

## REQ-add-open-auto-flow
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/04-add-open.md
- description: 把“添加目录”延伸为显式、可取消、不会阻塞侧栏的自动流程：登记后展开该行，等待会话数据，打开最近会话或创建草稿。
- acceptance: 添加有历史会话的目录后自动展开并打开最近会话；添加空目录后自动展开并创建、打开草稿；快速连续 Add 只有最后一次 attempt 能触发打开；超时、失败和侧栏销毁均无陈旧副作用，之后仍可再次 Add；使用构建及 fixture/story/live 验证，不新增桌面自动化测试。
- scope: 添加目录后自动打开; sidebar; session opening

## REQ-add-open-state-machine
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/04-add-open.md
- description: 实现纯状态机 `transitionAddOpen`（状态 `idle`/`awaiting`/`opening`/`failed`，事件 `registered`/`sessions.ready`/`watch.timed-out`/`opened`/`open.failed`/`disposed`）；每次 Add 递增 attempt，后续 attempt 使先前异步结果失效；driver 只在侧栏边缘执行副作用；10 秒超时和打开失败均静默进入终止状态，不弹错、不阻塞下一次 Add；`disposed` 清理观察与等待资源；`failed` 不影响后续操作；不恢复旧 `workspace-sidebar-ui.v1` 持久化展开模型。
- acceptance: 快速连续 Add 只有最后一次 attempt 能触发打开；10 秒超时或打开失败静默终止且不影响后续 Add；disposed 清理观察与等待资源。
- scope: transitionAddOpen; 10s timeout; attempt staleness; workspace-sidebar-ui.v1

## REQ-PLUGIN-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 新增能力必须默认关闭；未选择“自定义侧边栏”时，官方侧栏、会话列表、Project 状态、设置文件既有字段、存储文档读写与快捷键行为不得有任何变化。
- acceptance: PRD §6.1 A13（关闭时无 Registry 存储读写、无 UI/行为变化）。
- scope: 插件式隔离; 默认关闭

## REQ-PLUGIN-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: Registry 的模型、路径归一、状态机、持久化协调、视图数据构建与 UI 辅助逻辑集中在独立 crate `packages/desktop/features/workspace-registry`（`opencode-feature-workspace-registry`），满足 `#![forbid(unsafe_code)]`、零跨 feature 依赖、单文件 ≤800 行；运行期状态放 `StateSlots`，不增加 `struct App` 字段。
- acceptance: PRD §6.2 构建/检查证据（cargo build、feature clippy、web.ps1 -Check、scripts/guardrails.ps1）。
- scope: feature crate; 代码约束

## REQ-PLUGIN-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 通过 `apps/desktop/src` 下的薄适配器实现 Host trait 接入：读取活跃 server scope、平台、时钟、持久化开关，调用官方 `StoragePort`、`open_draft_in`、弹窗/主题/反馈能力；适配器只做接线，不承载业务规则。
- acceptance: absent
- scope: 宿主适配; 最小接入面

## REQ-PLUGIN-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 不修改官方项目、会话状态机及设置中既有字段的语义；唯一设置改动是 SET-02 新增的布局模式值；Registry 增删改只写独立存储文档；`@` 短路径只改显示，不改 `packages/core`、Protocol、Server、模型提示输入或 TUI。
- acceptance: PRD §6.1 A13。
- scope: 官方语义不变; 隔离

## REQ-PLUGIN-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 核心既有文件改动必须是最小接入面，只做注册、分派、设置项和 i18n 增量；不复制/分叉官方 `shell/navigation` 列表、会话行、状态派生、弹窗和路由代码到 feature 中。
- acceptance: PRD §6.1 A13（触及面范围检查）。
- scope: 最小核心接入面

## REQ-PLUGIN-06
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 行为不依赖私有环境变量或本地绝对路径；不记录个人路径/凭据/真实会话 ID 到日志或诊断。
- acceptance: 见 X-06 与 PRD §6.2 证据边界。
- scope: 隐私; 诊断

## REQ-PLUGIN-07
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 提供 fixture/Story（如 `Workspaces/Registry`）可交互查看登记、重命名、移除、恢复、排序、折叠、状态、时间、不可用、空态等关键状态，并注册到 stories 索引；不把 Story 当作真实宿主持久化证据。
- acceptance: Story 可交互且已注册；证据等级分开记录（PRD §6.2）。
- scope: Story; fixture; 证据等级

## REQ-PLUGIN-08
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 不引入新的第三方依赖到核心 crate；feature 仅依赖已有 kernel/platform/kit/ui 等层级内的 crate；若需要通用编辑器/标签显示能力，应作为独立、可复用的最小接口设计，不修改 pinned `anomalyco/rune` 版本。
- acceptance: absent
- scope: 依赖方向; Rune pinned 版本

## REQ-SET-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 在“设置 → 偏好设置 → 常规 → 布局”分组内新增第三个布局选项，中文名称“自定义侧边栏”，英文 `Custom sidebar`；与现有“标签页”“侧边栏”并列，保持同一分组标题、卡片尺寸、选中态、键盘与焦点交互。
- acceptance: PRD §6.1 A1。
- scope: 设置布局入口; 第三选项

## REQ-SET-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 选项作为布局第三值持久化到 `newNavigation.mode = "registry"`（现有 `tabs`/`sessions` 值不变，旧配置兼容；未知值或缺失字段回退官方默认布局），默认关闭；与 `sidebar_sort` 等官方设置互不覆盖；选择该模式时 `effective_tab_layout` 使用垂直侧栏布局。
- acceptance: PRD §6.1 A1。
- scope: newNavigation.mode; 布局持久化

## REQ-SET-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 选择“自定义侧边栏”后进入垂直侧栏布局（与 `Sessions` 布局几何一致）并显示侧栏（若此前折叠则展开）；官方 `Tabs` 与 `Sessions` 分支不变，切换离开后恢复对应官方视图；再次切回自定义侧边栏时保留其 Registry 与视图状态。
- acceptance: PRD §6.1 A1。
- scope: 布局切换; sidebar open; 状态保留

## REQ-SET-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 设置搜索能通过“自定义侧边栏”“工作区”“自定义侧栏”“custom sidebar”“workspace registry”等标题/说明/关键词找到该选项，并在选择后定位到布局行。
- acceptance: PRD §6.1 A1。
- scope: 设置搜索

## REQ-SET-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 自定义模式复用官方侧栏外壳：顶部动作（新建会话、主页、搜索会话、自动化）、侧栏宽度拖拽/折叠/hover peek、标题栏与窗口控制不变；只替换顶部动作下方的列表内容区。
- acceptance: PRD §6.1 A1/A14。
- scope: 官方侧栏外壳复用; 列表内容区替换

## REQ-SET-06
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 窄窗口/窄布局仍走官方 narrow 路径（不强行在窄抽屉内实现自定义列表）；当窗口恢复到标准宽度且布局为自定义侧边栏时显示自定义列表；触屏/移动端的窄布局沿用官方既有行为。
- acceptance: absent
- scope: 窄布局; narrow 路径

## REQ-REG-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 每个工作区登记记录包含 `directory`（规范化后的绝对路径，主键）、`title`（仅本地显示标题）、`order`（排序号）、`createdAt`、`removedAt`；每个 server scope 持久化文档包含 `entries`、`scrollTop`、`expanded`（目录 key → true 的折叠映射）与文档版本标识；`expanded` 的 key 使用规范化目录 key（与 REG-02 同源，不因服务端拼写校准变化）；沿用 `workspace-registry.v1` 形状与旧模型语义。
- acceptance: PRD §6.1 A2/A11。
- scope: 数据模型; 持久化文档 schema

## REQ-REG-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 目录归一：折叠重复分隔符、去掉末尾分隔符；Windows 下 `\` 统一为 `/`、盘符大写、盘符根保留 `C:/`、UNC 保留 `//` 前缀；POSIX 保持大小写敏感与原有分隔符语义。空字符串、纯空白、相对路径不可登记：静默拒绝、不伪造根目录、不抛错、不写存储。同一归一 key 目录只能对应一条记录；同仓库不同本地目录/clone/POSIX 大小写差异为不同记录；v1 不要求解析符号链接别名、Windows 8.3 短名或大小写不敏感文件系统别名（已知限制写入文档）。服务端返回的会话 `location.directory` 与某行目录归一 key 相同时可校准该行存储拼写；仅同 key 接受，不跨行串用，空列表回退本地归一。
- acceptance: PRD §6.1 A2/A4。
- scope: 路径归一; 目录身份; 服务端拼写校准

## REQ-REG-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 使用 `opencode_platform::storage`（`StoragePort`）的 `opencode.global.dat` 命名空间：local scope 键为 `workspace-registry.v1`；非本地 server scope 键为 `<scope>\0workspace-registry.v1`（`SCOPE_SEPARATOR` 为 NUL，复用 `opencode-kit::servers` 规则）；Web 宿主对应 `localStorage` 的 `opencode.global.dat:<key>`。每个 server scope 只读写自己的文档；切换 server 时加载/重建对应 Registry，行、标题、顺序、scrollTop、折叠状态互不共享，切换回来恢复各自状态。除 SET-02 新增布局模式值外，不修改官方设置文档（`settings.v3` / `rune.settings`）既有内容；不修改官方 Project/会话数据库；Registry 行数据仅写自身文档键；fixture/非持久宿主不写真实存储；仅当值真实变化时才写存储。
- acceptance: PRD §6.1 A12/A13。
- scope: 持久化; server scope 隔离; 写入一致性

## REQ-REG-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 文档损坏或字段类型非法时不得崩溃、不得丢弃可恢复数据；`entries` 逐条容错（非法记录丢弃、合法记录保留）；`scrollTop` 非法回退默认值；`expanded` 逐条容错且整体损坏时回退空映射，但不影响 `entries`/`scrollTop`；缺少 `expanded` 的旧文档解码后默认折叠且保留已有条目与滚动位置。
- acceptance: PRD §6.1 A11。
- scope: 容错解码

## REQ-REG-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 自定义侧边栏的可见行只来自当前 server scope 登记表中 `removedAt` 为空的记录，按 `order` 升序（同 order 按稳定 tie-breaker 如 createdAt/directory 排序）；未登记目录即使有历史会话也不显示；不提供 `Ungrouped`/其它兜底分组；不从服务端 Project 列表、会话历史或 worktree 列表生成行；空登记表只显示空提示与“添加本地文件夹 / Add local folder”动作，不自动创建工作区。
- acceptance: PRD §6.1 A2/A4；另见设计文档 A-1 Open tabs strip 修订（冲突报告 INFO）。
- scope: 行来源; 可见性; 空态

## REQ-REG-06
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 使用现有原生/远程文件夹选择器，取消选择为 no-op；不得因登记动作调用官方项目注册写或创建会话。返回绝对路径后先归一；新目录追加到末尾，`order = max(order) + 1`（已移除记录也参与占位计算）。默认标题取目录最后一段；根目录 `/`、Windows 盘符根 `C:`、UNC 共享 `//server/share` 等有稳定非空默认值。目录已存在且可见：静默复用，不产生第二行，不写存储；已存在但已移除：清除 `removedAt` 恢复原记录，保留原标题、原 `order` 与 `createdAt`，不创建新记录。允许登记当前不存在的路径，登记后按目录可用性探测显示不可用状态。
- acceptance: PRD §6.1 A2/A4。
- scope: 添加文件夹; 默认标题; 恢复

## REQ-REG-07
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 只对“存在且未移除的可见记录”的首次有效移除设置 `removedAt`、删除该目录自身的 `expanded` key、报告 changed 并写存储；重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（即使存在孤立 `expanded` key）均为完全 no-op：不修改时间戳或任何 key、不写存储。移除不删除目录、不删除会话、不删除官方 Project、不影响官方其他入口；被移除目录的会话仍可经官方会话搜索、Inbox、深链接等访问。
- acceptance: PRD §6.1 A4。
- scope: 移除语义; no-op; 孤立 expanded key

## REQ-REG-08
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 只修改登记记录的 `title`；允许不同行重名，也允许与官方项目名不同；`trim` 后为空、未变化或找不到记录时保持原值且不写存储。不修改服务端 `project.name`/`project.icon`、官方项目状态、目录、git 状态或任何会话数据；重启后保持。标题写入应用本地 Registry 文档（本地 SQLite / localStorage 独立存储键），不属于对目录内容或服务端业务数据库的修改。用户自定义标题不随目录改名或服务端拼写校准自动变化。
- acceptance: PRD §6.1 A3。
- scope: 重命名模型语义; 本地标题

## REQ-REG-09
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 拖拽重排只对当前可见行按最终顺序写 `order = index`；已移除记录与未出现在列表中的记录保持不变；`[data-workspace-action]` 等行内操作按钮不触发拖拽。侧栏滚动位置按 server scope 保存 `scrollTop`；滚动写入按动画帧合并，每帧最多一次；挂载/水合后仅在当前 `scrollTop == 0` 时恢复，避免覆盖用户已发生的滚动；未变化不写。行展开/折叠状态写入 `expanded` 映射并持久化：展开写 `true`；折叠删除该目录 key（不持久化 `false`）；未操作过的行默认折叠；移除时清理自身 key；仅新登记/恢复后按添加流程自动展开并持久化；不可用目录禁用展开；水位线不持久化。
- acceptance: PRD §6.1 A11。
- scope: 排序; 滚动; 折叠持久化

## REQ-REG-10
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 每次首次加载/重连时逐行用只读文件列表探测（复用现有平台/fs 目录探测能力，不改目录），事件增量刷新不再重复探测。目录缺失或改名后行保留并显示“目录不可用 / Folder unavailable”状态；禁用展开、保留菜单/拖拽，可重命名或移除；不自动跟随新路径、不静默消失。
- acceptance: PRD §6.1 A11。
- scope: 目录可用性; 不可用态

## REQ-REG-11
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 任一操作失败时 UI 不留下半更新状态；同一操作批量只产生一次存储写；server 切换后旧 scope 的迟发操作不得写入新 scope；路径/标题/滚动等异常输入不得导致 panic。
- acceptance: absent
- scope: 写入一致性; 边界; 失败处理

## REQ-UI-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 自定义模式下官方侧栏列表区替换为 Registry 列表（悬停/焦点/滚动/虚拟化/间距沿用官方列表视觉规范）；顶部官方动作区与侧栏元结构保留；无登记行时显示空态说明与“添加本地文件夹”按钮。
- acceptance: PRD §6.1 A1/A14；另见 A-1 Open tabs strip 修订（冲突报告 INFO）。
- scope: 侧栏列表内容区; 空态

## REQ-UI-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 工作区行显示文件夹图标（区分展开/折叠或不可用）、本地显示标题（`dir="auto"`、单行截断、长标题不挤压尾部动作/状态）、可选数量/活动概览；行右侧提供快捷“新建对话”图标按钮与更多操作菜单按钮（低强调、悬停/聚焦强化、触屏常显）并具备本地化 tooltip、aria-label 与焦点环且不改变行宽布局；当前打开/选中会话给出一致高亮或祖先指示；不可用目录有警示图标/文案/tooltip；点击行头切换展开/折叠（不可用禁用展开但保留菜单/拖拽/重命名/移除）；行头支持键盘聚焦与激活。
- acceptance: PRD §6.1 A2/A5/A14。
- scope: 工作区行 UI; 快捷新建对话; 可访问性

## REQ-UI-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 每行会话按精确等值目录匹配：只包含该工作区目录下的根会话（`parentID == null`，不含子会话、子目录会话、跨 server、归档会话）；按最近活动/更新时间倒序，最多 50 条；不实现 cursor 分页；无会话行保留并显示空态。行数据复用现有会话快照/事件通道或等价只读查询，不修改官方会话状态机；切换 server 只显示对应 server 会话。展开行时若尚无数据且目录可用，懒加载一次，不阻塞行渲染；折叠行不保持活跃轮询。事件增量刷新：`session.created` 按目录匹配可见行；归档/恢复/删除/重命名只刷新相关行；未命中纯 ID 事件忽略，不做全局全表重扫；`session.deleted` 先移除行内会话再刷新；活动事件合并同一微任务/批次刷新对应行，忽略 `reason == "shutdown"` 中断；重连时整表重新加载并探测可用性。
- acceptance: PRD §6.1 A2。
- scope: 会话投影; 事件刷新; 懒加载

## REQ-UI-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 展开/折叠由 Registry `expanded` 唯一驱动 `aria-expanded`、chevron 朝向与内容显隐；不可用时始终不展开；`open = expanded && !unavailable`。
- acceptance: PRD §6.1 A11。
- scope: 展开/折叠持久化; aria

## REQ-UI-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 展开行默认显示前 5 条，底部“显示更多 N 条 / Show N more”每次点击增加 5 条；剩余隐藏数 `<= 5` 时一次显示全部并隐藏按钮；总条数 `<= 5` 不折叠；不提供 `Show less`，收起只通过折叠工作区行。若行内会话处于 `working`、`approval`、`input` 或为当前选中会话，且位于行内前 50 条（0-based `index < 50`；旧分支代码 `index <= 50` 属边界偏差，本规格以“前 50 条”为准），自动把水位抬升到 `index + 1`；`unread`、`failed`、`idle` 不抬升。水位基线 `max(5, required)`，运行期只升不降、稳态零写入；需求从整行已加载会话数据（包括未挂载行）派生，不依赖已挂载会话行回调；折叠行时重置为 `max(5, 注意力要求)` 且不会被立即顶回；水位为内存态，刷新/重载/重启回基线。
- acceptance: PRD §6.1 A11。
- scope: 会话水位线; Show N more; 注意力抬升

## REQ-UI-06
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 由显式状态机管理（状态 `idle → awaiting → opening`，失败/超时进 `failed` 并可被下一次添加重置；`attempt` 防陈旧；`disposed` 清理）；添加成功后自动展开该行并持久化展开，等待该行会话数据就绪：有会话则打开最近一个会话；无会话则以该目录打开新建会话草稿并聚焦输入框。10 秒超时或打开失败静默进入 `failed`：不弹错误对话框、不阻塞侧栏、不阻止下一次添加；连续添加新目录使前一次 `awaiting/opening` 结果失效；页面/窗口销毁清理等待与观察资源。
- acceptance: PRD §6.1 A10。
- scope: 添加后自动打开; 状态机; 超时

## REQ-UI-07
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 工作区行菜单支持指针点击、右键 `contextmenu`、键盘 `Shift+F10`；包含“重命名”和“移除工作区”（可本地化英文 `Remove workspace`）；危险动作用语义危险色/确认流程。行内按钮点击不得触发行折叠/展开或拖拽；弹层/对话框使用 Rune 官方 overlay 层级、点击外部/Escape 关闭、焦点捕获与关闭后焦点恢复；关闭/切换 server 时清理未提交的对话框状态。
- acceptance: PRD §6.1 A4。
- scope: 菜单; 对话框; 焦点

## REQ-UI-08
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 状态文案、空态按钮、不可用原因、折叠状态、错误反馈均有可访问名称/描述；不以颜色作为唯一信息载体。
- acceptance: PRD §6.1 A14。
- scope: 无障碍

## REQ-STAT-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 状态取 `failed`、`approval`、`input`、`working`、`unread`（已完成未读）、`idle`；优先级严格为 `failed > approval > input > working > unread > idle`。`failed` 不要求同时 unread；任一时刻每行只显示一个主状态标记。
- acceptance: PRD §6.1 A6。
- scope: 状态集合; 状态优先级

## REQ-STAT-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 图标与语义色：`failed` 用危险色失败/关闭符号；`approval` 用警告色审批/感叹符号；`input` 用警告色提问/需要输入符号；`working` 用语义 info token 的 `ActivityRing`；`unread` 用语义 success token 的完成勾选符号（✓）；`idle` 无状态标记。仅使用语义主题 token，禁止硬编码颜色；亮/暗主题、高对比度、减弱动态下均清晰可辨。
- acceptance: PRD §6.1 A6。
- scope: 状态图标; 语义颜色; 主题

## REQ-STAT-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 没有独立“未读圆点”状态；会话完成一轮执行但尚未被用户查看（未读）显示唯一的成功完成标记（✓），因此未读与完成共用同一标记不冲突。已读/当前打开/已查看后标记消失回 idle；`working` 时由进行中圆环覆盖完成标记，完成后转为完成标记；`failed`/`approval`/`input` 按优先级覆盖；静音会话沿用官方静音语义，不显示误导性 unread/attention 标记。
- acceptance: PRD §6.1 A6。
- scope: 完成与未读冲突规则; muted

## REQ-STAT-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 与官方会话行/标签页头像使用同一真实状态来源（pending 请求、自动批准设置、运行中 family、outcome failed、未读/已查看、当前 active 会话、静音设置等）；权限审批映射为 `approval`，待回答问题/表单/计划确认等需用户输入的交互统一映射为 `input`。不得仅凭会话条数、标题或本地猜测推断；状态事件应实时反映到可见行，折叠行下的会话在展开/水位计算时使用最新状态。
- acceptance: PRD §6.1 A6。
- scope: 状态来源; 官方状态一致性

## REQ-STAT-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 基于会话最后活动/更新时间，四桶：`< 60s` 为“刚刚/now”；`< 60m` 为 `Nm`；`< 24h` 为 `Nh`；其余为 `Nd`（向下取整，持续显示天数；不采用官方 `AgeBucket` 的 7 天转周/月/年扩展）。边界精确：59/60 秒、3599/3600 秒、86399/86400 秒分别落入下一桶；未来时间戳按 0 差值钳制为 `now`，不得显示负数。文案经 i18n 本地化；使用与官方行协调的等宽数字/字号（如 11px `tabular-nums`）与弱化文本色；状态标记与相对时间可见时布局稳定。
- acceptance: PRD §6.1 A7。
- scope: 相对时间; 边界; i18n

## REQ-STAT-06
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 使用共享的分钟级时钟/量化桶（不逐行创建计时器）；跨桶边界在秒级内及时更新即可，不为纯文本时间开启全局秒级刷新循环；进行中圆环动画由既有动画管线和全局帧节流驱动；折叠行与不可见侧栏不消耗额外轮询。
- acceptance: PRD §6.1 A7。
- scope: 时钟; 性能

## REQ-STAT-07
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 点击/键盘 Enter 在行内会话上打开该会话，沿用官方标签页打开、预览升级、选中高亮与已读清除流程；无会话的行不渲染可点击幽灵项。
- acceptance: PRD §6.1 A2/A5。
- scope: 会话打开; 预览升级

## REQ-ACT-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 通过工作区菜单“重命名”打开模态对话框，输入框预填当前标题并选中文本；`trim` 后为空时禁用保存，未变化时保存不写存储，`Enter` 提交有效值、`Escape`/取消关闭且无副作用；保存后行标题即时更新并持久化，重复标题允许。
- acceptance: PRD §6.1 A3。
- scope: 重命名对话框; 输入校验

## REQ-ACT-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 重命名确定后不得调用官方项目更新、不得修改目录名/目录内文件/git 元数据/会话标题；官方项目设置页看到的名称与图标保持不变；重启后仍显示本地标题。
- acceptance: PRD §6.1 A3。
- scope: 重命名仅本地

## REQ-ACT-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 通过工作区菜单“移除工作区”打开确认对话框，说明“仅从自定义侧边栏移除，不删除文件夹、会话或数据，重新添加可恢复”；危险确认按钮执行移除，默认焦点在“取消”，`Escape`/取消不改任何数据；确认后行立即消失并按 REG-07 写入。
- acceptance: PRD §6.1 A4。
- scope: 移除确认对话框; 默认焦点取消

## REQ-ACT-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 移除后该目录会话仍可从官方会话搜索、Inbox、深链接等入口打开；不删除历史；再次通过添加文件夹登记同一目录时静默恢复原记录（原标题、原顺序、清理后的折叠状态），不产生重复行。
- acceptance: PRD §6.1 A4。
- scope: 移除后可达性; 恢复

## REQ-ACT-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 每个可见工作区行提供快捷“新建对话”按钮；点击后复用官方 `ProjectsHost::open_draft_in(server, directory)`（或等价既有入口），以该工作区目录创建/聚焦草稿标签页并聚焦输入框。不直接创建服务端会话（首次发送时才创建）；若当前已在草稿标签页按官方语义复用并切换其目录，否则新开草稿；不修改 Registry 顺序、折叠状态或标题，不切换布局模式；目录不可用（或对应 server 不可用）时按钮禁用并给出原因/tooltip 或按官方失败反馈处理，不崩溃；按钮不触发行折叠、拖拽或选中；支持键盘焦点与激活，触屏常显。
- acceptance: PRD §6.1 A5。
- scope: 快捷新建对话; open_draft_in; 草稿

## REQ-ACT-06
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 重命名/移除/新增/新建对话在快速重复操作、切换 server、侧栏关闭或窗口失焦时不产生陈旧写入或错 scope 操作；失败时以非阻塞 Toast 反馈并保留可重试状态。
- acceptance: 描述内已含验收条件；无独立 §6.1 场景编号。
- scope: 并发; 陈旧写入; 错 scope

## REQ-MENT-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 实现作用域内路径显示标签纯函数（如 `mention_labels(paths)`）：basename 唯一时显示 basename（不含路径分隔符）；多个路径 basename 相同时返回能与其他同名路径区分的最短“尾部若干段 + 原分隔符”后缀，按段数逐级扩大，支持多级同名链、混合 `/` 与 `\` 分隔符；比较大小写不折叠；尾部分隔符修剪（`/a/b/` 按 `/a/b` 处理），根/裸盘符保留原拼写；段窗口耗尽仍无法区分时回退整条路径并保留原分隔符；根/共享路径保留非空、不歧义回退显示，不得输出空串或裸 `C:`；同一路径重复出现可显示相同标签；查不到/非法路径回退原文；作用域严格限定为当前 draft 或单条消息，不做全局 workspace 消歧、不跨 draft/跨消息比较。
- acceptance: PRD §6.1 A8。
- scope: mentionLabels 纯函数; 短路径规则

## REQ-MENT-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 保留现有 `@` 提及类型图标/样式；由 `@` 文件搜索插入的路径类 `file` pill（普通文件、图片路径与目录；`reference` 路径引用）显示 `@` + 缩短标签，`title/help` 保留完整路径。`@` 搜索结果列表继续显示完整相对路径；附件卡片及 `attachment:` 附件 mention 保持现有标签逻辑；`agent`、`skill`、`session` mention 保持原文。
- acceptance: PRD §6.1 A8。
- scope: composer 显示; file/reference pill

## REQ-MENT-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 已发送消息中的文件/图片/目录 mention 徽标显示缩短标签；沿用当前 Rune 消息 mention 的图标/`@` 前缀等既有展示形式（不新增或删除原有元素），仅将路径文本替换为缩短标签。工具栏/悬停提示（title/help）与 `data-path` 保留完整路径；`agent`、`skill`、`session`、普通链接与正文保持现有渲染；查不到对应路径标签时回退原文。
- acceptance: PRD §6.1 A8。
- scope: 消息显示; mention 徽标

## REQ-MENT-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: wire、提交请求、`files` 附件 URI、正文、模型请求、服务端持久化与 TUI 全部继续使用完整 `@路径` / 完整路径；不新增服务端字段、不修改协议或 `packages/core`。本地回声/消息 marks 的字节范围必须按完整 wire 文本契约正确映射，显示层负责把全路径范围投影为短标签范围，不得把短标签写入服务端会话记录或 wire。
- acceptance: PRD §6.1 A8。
- scope: 数据完整性; wire; 协议不变

## REQ-MENT-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 在已发送消息中复制选区或整条消息时，包含文件 mention 的部分原子输出完整 `@路径`（即使选区从短标签中间开始或结束也复制完整 mention），普通选区复制行为不变；在 composer 中复制选区时，选区内路径 pill 输出完整 `@路径`，没有命中路径 pill 时使用浏览器/编辑器默认复制，仅处理编辑器内选区；消息“复制消息”功能复制完整原始正文（含完整 `@路径`）。
- acceptance: PRD §6.1 A8。
- scope: 复制; 选区; 完整路径

## REQ-MENT-06
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 光标、选区、退格/删除、全选、粘贴、原生命中 Undo/Redo 必须保持完整路径语义：Undo 重新插入的 pill 仍恢复完整路径身份，不得把短标签当作路径提交或破坏后续 offset；输入法组合输入、继续输入正文（包括插入 mention 后输入空格/普通文本）不得重新误弹 `@` 菜单；粘贴/复制自有 pill 逻辑与现有附件 pill 机制兼容。
- acceptance: PRD §6.1 A8。
- scope: 编辑器交互; Undo/Redo; IME

## REQ-MENT-07
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 优先作为显示层/编辑器 pill 标签能力实现，最小化对既有 `features/mentions`、`session-view`、composer 与 `opencode-kit::mention` 的改动；若需要通用编辑器显示标签能力，按可复用最小接口设计并保持不修改 pinned Rune 依赖版本（无法避免时单独立项评估）。
- acceptance: 见 PRD §6.2 构建/检查证据与 A8。
- scope: 实现边界; 最小改动

## REQ-MENT-08
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 标签计算按 draft/消息内容变化缓存，不在每帧重复全量路径计算；路径列表通常很小但需保证无 O(n²) 爆炸或异常长路径截断问题；短标签为空、控制字符、非 UTF-8 边界、Windows 路径与长路径不 panic。
- acceptance: absent
- scope: 性能; 稳定性

## REQ-HIST-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 当前官方 Rune 已提供消息上下文菜单“复制消息”“从此消息创建新会话”“撤销此消息/撤销”及消息底部悬停操作；本次只验证其行为完整并防止被自定义侧边栏改动回归，不新建另一套复制/撤销实现。
- acceptance: PRD §6.1 A9。
- scope: 既有能力; 不重复实现

## REQ-HIST-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 用户消息与助手回复均可复制（菜单/操作按钮），复制内容为完整可读文本（用户消息含完整 `@路径`，助手回复为文本部分），成功有轻量反馈；空消息禁用或无可复制内容不写入异常内容。
- acceptance: PRD §6.1 A9。
- scope: 复制消息

## REQ-HIST-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 从指定用户消息边界创建/分叉新会话并继承截至该边界的上下文，沿用官方子会话/父会话限制与忙碌禁用行为。
- acceptance: PRD §6.1 A9。
- scope: 从此消息创建新会话; fork

## REQ-HIST-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 对最新用户消息执行“撤销”时撤回该消息及之后的所有消息，把该提示词（文本、pills、附件、引用等）恢复到草稿并聚焦；对更早消息执行“撤销此消息/回滚到此”时回滚边界设到该消息。对启用快照的 Git 工作区（服务端 Snapshot 仅在本地 Git 项目且非根目录/主目录等过宽目录时启用），同时把该消息及其后工具操作修改/新增/删除的、处于快照跟踪范围内的文件恢复到消息前状态；非 Git 或快照不可用时无法恢复文件改动，只回滚消息与草稿，应在行为说明/验收中明确。
- acceptance: PRD §6.1 A9。
- scope: 撤销/回滚; 快照文件恢复

## REQ-HIST-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 回滚成功后显示带“撤销”的 Toast；点击 Undo 恢复时间线与草稿，并在快照启用的 Git 工作区恢复对应文件改动；服务端拒绝或超时则在限时内恢复 UI 到操作前状态并提示失败；回滚进行中禁用重复操作；子会话不提供 fork/revert；自定义侧边栏显示不会绕过/破坏上述流程。
- acceptance: PRD §6.1 A9。
- scope: Undo toast; 失败处理; 子会话限制

## REQ-X-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 遵循 `packages/desktop` 性能护栏：不因每次流式内容变化重算整个侧栏；按行/输入 stamp 或 memo 隔离；缓存有上限且可回收；不使用持久高开销特效；空闲时不产生额外轮询/唤醒；侧栏/标签切换保持即时；不向热结构添加无界字段。
- acceptance: absent
- scope: 性能与内存

## REQ-X-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 所有交互支持键盘操作与 visible focus；菜单、对话框、折叠、状态、时间、空态、不可用态具备正确语义角色与可访问名称；颜色不作为唯一信息；减弱动态模式可用。
- acceptance: PRD §6.1 A14。
- scope: 可访问性

## REQ-X-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 仅使用语义主题 token（背景、文本、边框、状态色）；适配亮/暗/高对比度主题；方向 RTL/LTR 下布局、截断、图标翻转与路径/标题方向正确（标题/内容使用自动方向，路径使用 LTR 语义）。
- acceptance: PRD §6.1 A14。
- scope: 主题; RTL

## REQ-X-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 新增自定义文案加入 `crates/opencode-i18n/locales/rune` 的受支持语言（至少 en 基础键 + zh 中文键）；会话复制/回滚沿用官方既有文案键，不修改其值；参数/复数键遵循现有 i18n 机制；不把中文硬编码到组件。
- acceptance: PRD §6.1 A14。
- scope: i18n; 本地化

## REQ-X-05
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 用户操作失败非阻塞反馈；存储读写失败、目录探测失败、会话缺失、server 断开均不崩溃；不静默删除登记记录；失败时不污染 UI 状态。
- acceptance: PRD §6.1 A13。
- scope: 错误处理

## REQ-X-06
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 不记录真实本地路径到遥测/诊断/日志默认输出；复制仅响应用户显式操作；不新增未受信任网络请求；本地存储只保存 Registry 所需字段；文档/测试/Story 示例使用中性路径（如 `D:\work\alpha`、`/work/alpha`），不出现个人目录、真实会话 ID、凭据或 tailnet 主机名。
- acceptance: PRD §6.2 证据边界。
- scope: 隐私; 安全

## REQ-X-07
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: `packages/desktop` 不新增自动化测试；仅通过构建、`--fixture`/Story、live 交互、真实宿主人工观察验证；区分“模型/Story 证据”“构建/检查证据”“真实宿主证据”，不得互相升级；真实原生 SQLite 重启、Web localStorage 重载与 server scope 隔离必须由真实宿主验收记录证明。
- acceptance: PRD §6.2。
- scope: 验证纪律; 证据等级

## REQ-VIS-01
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 遵循官方 Rune 侧栏与设置页的设计语言（间距、字号、14/16pt 图标线性风格、圆角、分隔、主题 token）；工作区行、会话行、菜单与对话框与官方界面观感统一，不出现独立“换皮”风格。
- acceptance: PRD §6.1 A14。
- scope: 视觉一致性

## REQ-VIS-02
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 工作区头与会话行有清晰层级（缩进/引导线/标题权重/弱化时间与次要操作）；状态图标小而明确；操作按钮低强调并在悬停/聚焦时自然强化，不造成行高或文字位置跳动；空态/不可用态留白得体、说明简洁。
- acceptance: PRD §6.1 A14。
- scope: 视觉层级; 交互克制

## REQ-VIS-03
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 新增“自定义侧边栏”卡片复用现有卡片尺寸、选中态与焦点样式，预览示意能一眼区别于“标签页/侧边栏”；三张卡片在同一布局行内对齐，窄宽度下不溢出或挤压标签。
- acceptance: PRD §6.1 A1/A14。
- scope: 设置入口视觉

## REQ-VIS-04
- source: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md
- description: 对话框使用官方 `DialogSize` 预设、统一按钮顺序与危险样式；悬停/按下/选中/拖拽/折叠反馈与官方一致且平滑，遵守减弱动态；亮/暗/高对比度主题下均清晰，无截断、遮挡或基线错位。
- acceptance: PRD §6.1 A14。
- scope: 交互细节; 视觉品质
