# Constraints

## Registry 数据模型与持久化文档（历史行为基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: schema
- content: 每条登记记录包含 `directory`（归一绝对目录，主键）、`title`（仅侧栏显示，默认目录最后一段）、`order`、`createdAt`、`removedAt`（存在表示已从侧栏隐藏但不删除记录）；每个 server scope 持久化文档包含 `entries`、`scrollTop`、`expanded`（`Record<rowKey, boolean>`），持久化 key 为 server scope 下的 `workspace-registry.v1`；旧 `workspace-sidebar-ui.v1` 零读零写；会话水位不持久化。

## Registry 核心行为契约（历史行为基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: api-contract
- content: 侧栏行只来自登记表中未移除条目并按 `order` 升序；未登记目录不出现，不提供 `Ungrouped` 兜底，不从会话历史或 git worktree 推导行；同一 git 仓库的不同本地目录登记后为两行；行内会话按 `session.list({ directory, limit: 50, parentID: null, order: "desc", archived: false })` 精确等值目录过滤（不含子目录会话），无会话行仍保留；目录已存在（含已移除）复用原记录并清 `removedAt`、保留原标题/原顺序；新目录 `order = max(order) + 1`（已移除记录占位）；路径归一折叠重复/尾部分隔符，Windows `\`→`/`、盘符大写、盘符根 `C:/`、UNC `//`，POSIX 保持大小写敏感；空/纯空白/相对路径拒绝且不伪造根目录；重命名只写 `title`，trim 空/未变化不写，不改 `project.name`/`project.icon`/目录/git/会话；移除只写 `removedAt`，重复移除保留首次时间戳，已移除/不可登记目录 no-op；拖拽只按传入可见行写 `order = index`，已移除/未出现记录不变，`[data-workspace-action]` 不触发拖拽；滚动按 server 持久化 `scrollTop`，rAF 每帧最多写一次，仅在当前 `scrollTop === 0` 时恢复；每次 `load`/重连逐行用只读 `file.list` 探测目录可用性，事件刷新不再探测，不可用目录显示 `Folder unavailable` 并禁用展开但保留菜单/拖拽/重命名/移除；服务端拼写校准只接受同目录 key 的 `location.directory` 归一结果，不跨行串用，空列表回退本地归一；`session.created` 按 `location.directory` 匹配可见行，归档/恢复/删除/重命名经 `sessionID → rowKey` 映射只刷新相关行，未命中纯 ID 事件忽略，`session.deleted` 先删除行内会话再刷新，活动事件微任务合并单行单飞并忽略 `reason === "shutdown"`，重连整表加载，展开无数据行懒触发一次 refresh；行菜单支持指针、`contextmenu`、`Shift+F10`；会话以预览 tab 打开并保留预览升级。

## Interface Mode Projects 模式与默认渠道（旧 Electron 基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: api-contract
- content: 旧分支 `appearance.tabLayout` 增加 `"projects"` 第四模式；`VITE_OPENCODE_CHANNEL === "projects"` 时 `defaultTabLayout` 为 `"projects"`，否则 `"horizontal"`；保留 `general.sidebarOrganize` 的 `"projects"` 并在选项加入 `"projects"`；`tabLayout() === "projects"` 或 `sidebarOrganize() === "projects"` 时在原 `SidebarCustomized` 分支之前渲染 `<SidebarWorkspaces />`；`--sidebar-divider-bleed` 条件包含 `tabLayout() === "projects"`；`SeedInput`、`env.d.ts`、`vite.js` channel 联合允许 `"projects"`；旧测试验证 `tabLayout` 四值往返与 `resolveSidebarOrganize("projects", ...) === "projects"`。（旧 Electron 行为记录，新目标架构见 requirement-v2 SET 与阶段 2 文档。）

## 会话状态、相对时间与双粒度时钟（历史行为基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: api-contract
- content: 状态集合 `failed`、`approval`、`input`、`working`、`unread`、`idle`，优先级 `failed > approval > input > working > unread > idle`，`failed` 不要求 `unread`；标记 `failed`=close/danger、`approval`=circle-exclamation/warning、`input`=help/warning、`working`=`ActivityRing`/info（`var(--v2-state-fg-info)`）、`unread`=check/success、`idle`=无；颜色只用语义 token；相对时间 `elapsedBucket` 基于 `session.time.updated`：`<60s`→`now`、`<60m`→`Nm`、`<24h`→`Nh`、否则 `Nd`，边界 59/60、3599/3600、86399/86400，未来时间钳制；状态来源与 tab 头像一致（pending request/family busy/unread/outcome）；body 常驻分钟 interval，仅至少一个可见行 `working` 时启用秒级 interval；行标题/内容 `dir="auto"` 截断，相对时间 11px `tabular-nums` 与 sr-only 状态名。

## 添加文件夹后自动展开并打开会话（历史行为基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: api-contract
- content: 纯状态机 `transitionAddOpen` 状态 `idle`/`awaiting`/`opening`/`failed`，事件 `registered`/`sessions.ready`/`watch.timed-out`/`opened`/`open.failed`/`disposed`；`attempt` 递增使前一次 Add 失效；`disposed` 终止清理；10 秒超时静默失败；`failed` 不阻塞下一次 Add；driver 在侧栏边缘执行副作用：Add 成功后自动展开行、等待行数据就绪、有会话打开最近一个、无会话新建并打开草稿；打开失败静默停止不弹错不阻塞侧栏；不复活 `workspace-sidebar-ui.v1`。

## 会话列表水位线（历史行为基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: api-contract
- content: 基线 5、自动最大 50；每行默认显示 5 条，底部 `Show N more` 每次 +5，剩余隐藏数 `<= 5` 一次展开到总数并隐藏按钮；`total <= 5` 不折叠；无 `Show less`，收起只通过折叠工作区行；`working`/`approval`/`input` 或当前 active 会话在首 50 条内（原文 `index <= 50` 0-based；requirement-v2 UI-05 纠正为 `index < 50`）自动抬升水位到 `index + 1`；`unread`/`failed`/`idle` 不抬升；基线 `max(5, required)`，只升不降，稳态零写入；需求从整行会话数据（含未挂载行）派生；折叠行重置为 `max(5, 注意力要求)`；水位仅内存态，不持久化。

## `@` 引用短路径契约（历史行为基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: protocol
- content: 显示缩短、数据与协议永远全路径；仅同一 draft（composer）或同一消息内消歧，不做全局同名消歧；`mentionLabels(paths)` 纯函数：basename 唯一返回 basename，多个同名返回最短可区分后缀，支持多级同名链、混合分隔符、根路径回退、尾分隔符修剪、不折叠大小写；已发送消息 `data-highlight="file"` segment 显示缩短 label，外层 `title`/`data-path` 完整路径（不含 `@`），身份源 `file.mention.text.slice(1)`，查不到 label 回退原文，agent/link 分支与正文/wire 不变；复制包含 file mention 的选区原子替换为完整 `@路径`（即使选区从短标签中间开始/结束）；composer file pill 显示 `@`+缩短 label、`title` 完整路径，label 作用域为当前 draft 非 attachment file parts；`parseComposerEditor` 对 file 片段优先使用 `original.content` 完整路径；`matchMention` 对 file 片段按 `dataset.path`/`mime`/`filename` 判定身份；`mentionParts` WeakMap 记录 pill→part；`getNodeLength` 按 `part.content.length`；原生 undo 按 stored part→`dataset.path`→label text 回退（`dataset.path` 存在取 `"@" + dataset.path`）；`ComposerEditor` `onCopy` 将选区内 `[data-mention="file"]`/`[data-mention="reference"]` pill 重写为 `"@" + dataset.path`，无命中返回 undefined 用浏览器默认，仅编辑器内选区生效；不改变请求格式、模型、提交、TUI/core/server。

## 渠道身份与打包契约（历史行为基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: protocol
- content: 旧架构渠道 `projects`：productName `OpenCode Projects`、appId `ai.opencode.desktop.projects`、protocol scheme `opencode-projects`、无自动更新源；CLI 编译期 channel 派生 `service-projects.json`、端口 `10000 + hash("projects") % 50000`、数据库 `opencode-projects.db`。渠道 `test`：`OpenCode Test`、`ai.opencode.desktop.test`，独立身份且无更新源。默认渠道未设置或无法识别返回 `projects`。构建期守护：`copyCliToResources` 运行 `opencode --version` 校验与 `package.json` 一致；`registration-file.ts` 镜像 CLI `filename()` 规则（`latest`/`dev`/`beta`/`next`→`service.json`，其它→`service-<channel>.json`）；`background-service`/`sidecar-probe` 按当前 channel 探测；无 `publish` 配置不写 `app-update.yml`；`copy-icons` 将 `projects` 映射到 dev 图标源；`electron.vite.config.ts` 的 `resolveChannel` 将 `local` 归到 `dev`；捆绑 `opencode-cli` 必须以 `OPENCODE_CHANNEL=projects` 构建；旧打包顺序先构建 12 目标 CLI 再 desktop build/pack 到仓库外跑 NSIS；`project` 表 `name`/`icon` 不得被 registry 重命名写入；旧 `opencode-packaging` skill/docs 绑定旧 Electron 仅历史参考。

## 独立修复、维护项与已知限制（历史行为基线）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md
- type: nfr
- content: Client location 修复：`locationResource` 增加 canonical→requested 别名注册表，`agent`/`vcs` 启用 `{ alias: true }`，解决客户端正斜杠与服务端 canonical 反斜杠分叉导致 agent 缺失/分支不显示/提交阻塞，回归测试 `packages/client/test/solid-data.test.ts`；`command`/`integration`/`mcpServer`/`reference`/`shell`/`usageLimits`/`config`/`websearch` 未启用 alias；旧 `request-queue-machine.ts` 已随旧 app 删除需重新评估；`script/check-greys.ts` 已含 `path.sep` 归一无需迁移；`.gitignore` 需忽略 `.bun-cache`；`packages/desktop` 禁止自动化测试；已知限制：无 `fs.realpath`，符号链接别名、Windows 8.3 短名、大小写不敏感文件系统可能登记成两行；不迁移旧 `packages/app`/`packages/session-ui`/`packages/gui-plugins`/`packages/lab` 及旧 Electron 代码；明确排除项含会话历史推导行、`Ungrouped`、worktree 自动成行、子目录会话归父行、自动跟随目录改名、冷启动自动打开、消息级撤销+复制重复实现、全局 workspace 同名消歧、`@` wire/正文格式变更、水位持久化、恢复 `workspace-sidebar-ui.v1`/`revealed`、整条侧栏收起/展开、cursor 分页、行级中间操作、`Working {{duration}}` 进度环、TUI/core/server 无关改动、旧 Electron 打包链。

## 阶段 1 Registry 模型与持久化 schema
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md
- type: schema
- content: 登记记录字段 `directory`、`title`、`order`、`createdAt`、`removedAt`；持久化文档 `entries`、`scrollTop`、`expanded`；旧文档缺少后两者使用安全默认值；`workspace-registry.v1` 按 server scope 隔离存储；复制纯逻辑与清晰存储边界，不依赖桌面 UI。

## 阶段 1 Registry 变更与容错边界
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md
- type: api-contract
- content: 登记前目录归一；空/纯空白/相对路径不生成记录；默认标题取最后一段并处理 POSIX 根、Windows 盘符根、UNC 共享根；新目录 `max(order) + 1`（已移除记录参与占位）；重复登记（含已移除）复用原记录、清 `removedAt`、保留标题与顺序；本地重命名仅改标题，trim 空或未变化不写；移除采用 `removedAt` 掩码，仅对存在的可见记录首次有效移除设置 `removedAt`、删除自身 `expanded` key、返回 changed 并写入，重复移除已移除记录/不可登记路径/无匹配记录（含孤立 expanded key）全部完全 no-op、不修改时间戳或任何 key、不返回 changed、不写存储；恢复复用同一记录；可见行按 `order` 升序；拖拽只重写传入可见行顺序；滚动与逐行展开读写；折叠 `false` 时删除对应 key；有效移除仅清理该记录自身 `expanded` key，普通 `remove` 永不清理孤立 key；解码容错：单个非法 `expanded` 值只丢弃该项，整体损坏不影响 `entries`/`scrollTop`，缺字段不丢已有数据；不新增导航模式/侧栏行/对话框/菜单，不发起 `session.list`/`file.list`，不导入旧 Electron 数据，不处理符号链接/8.3 短名限制，不新增孤立 expanded key 清理 API/UI。

## 阶段 2 navigation.mode 与设置迁移
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md
- type: schema
- content: 在 General › Preferences 的 `navigation.mode` 新增 `"registry"`（卡片 Workspaces）及预览和序列化支持，几何布局复用 Vertical；旧 `appearance.tabLayout: "projects"` 与 `general.sidebarOrganize: "projects"` 仅在运行期读取迁移和原生导入时映射到 `navigation.mode: "registry"`，不恢复为另一套可写开关；不修改官方项目活跃时间排序、`usedProjectIDs`、`closedProjectIDs` 或项目重命名语义。

## 阶段 2 Workspaces 侧栏交互与可用性探测
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md
- type: api-contract
- content: 仅显示未移除登记行按 `order` 排序，不提供 `Ungrouped` 兜底；空登记表只显示空提示和 `Add local folder`，不自动登记工作区；系统目录选择器与登记流程接入阶段 1，允许登记当前不存在的路径；行头菜单支持重命名/移除，覆盖指针、右键与 `Shift+F10`；重命名对话框 trim 空禁用 Save；移除前确认，危险按钮执行且默认焦点 Cancel；移除只隐藏 Registry 行（首次有效移除写 `removedAt` 并清理自身 `expanded` key，其余 no-op）；拖拽更新可见行顺序，交互控件不触发拖拽，已移除记录不占可见位置；按 server 恢复/保存 `scrollTop`，滚动写入按动画帧合并且不覆盖用户已发生滚动；每次全量加载/重连只读 `file.list` 探测目录可用性，事件刷新不额外探测；不可用目录保留行显示 `Folder unavailable`，禁止展开但保留菜单/拖拽/重命名/移除；server 切换重建对应 Registry 实例；不实现行内会话列表/状态/时间/水位线，不实现自动展开/自动打开（阶段 4），不实现渠道打包（阶段 8），不实现折叠持久化 UI 维护入口。

## 阶段 3 会话投影与事件刷新
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/03-session-projection.md
- type: api-contract
- content: 行内会话使用 `session.list({ directory, limit: 50, parentID: null, order: "desc", archived: false })` 语义，按归一后目录精确匹配，不包含子目录；无会话登记行仍保留；首屏最多 50 条，不新增 cursor 分页；非空会话响应可用同目录 key 的服务端拼写校准本地显示，空响应回退本地归一，不跨行串用；`session.created` 只匹配对应可见行；归档/恢复/删除/重命名通过 `sessionID → rowKey` 映射定向刷新；删除事件先移除行内会话再刷新，避免失败响应复活已删除项；未命中 ID 的事件不做全局重扫；活动事件驱动所在行刷新并合并微任务，单行单飞；`shutdown` 中断不触发活动刷新；重连执行整表加载；展开未加载且可用行时懒加载，不阻塞渲染；会话点击以预览 tab 打开并保留现有预览升级行为。

## 阶段 3 状态优先级、相对时间与时钟
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/03-session-projection.md
- type: api-contract
- content: 状态集合与优先级固定为 `failed > approval > input > working > unread > idle`，图标、语义颜色与 sr-only 文案遵循原文；相对时间按 `now`/`Nm`/`Nh`/`Nd` 分桶，未来时间钳制，覆盖 59/60、3599/3600、86399/86400 边界；使用常驻分钟时钟和仅 working 行存在时启用的秒级时钟；无 working 行时停止秒级刷新；不实现添加目录后自动打开、水位线或折叠持久化；不增加 `Working {{duration}}`、进度环或行级归档；不通过会话数推断目录可用性，不为事件刷新增加额外目录探测。

## 阶段 5 水位线与折叠持久化
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/05-waterline-expanded.md
- type: api-contract
- content: 水位基线 5、自动最大 50；底部 `Show N more` 每次 +5，剩余不超过 5 时一次显示全部并隐藏按钮；总数不超过 5 不折叠；不提供 `Show less`；`working`/`approval`/`input` 和当前 active 会话在首 50 条内时抬升至 `index + 1`，`unread`/`failed`/`idle` 不抬升；基线 `max(5, required)`，运行期只升不降、稳态不重复写入；注意力需求从整行已加载会话数据派生不依赖已挂载行回调；折叠时重置为 `max(5, 注意力要求)`；水位不持久化；删除组件私有展开源，所有展开/折叠和 Add 后自动展开均使用 Registry store；`open = expanded && !unavailable` 唯一控制 aria/chevron/内容；未操作行默认折叠；新登记行自动展开并持久化；折叠删除对应 key；移除目录同步清理自身 key；水合顺序避免多 store 首帧闪烁；旧文档与部分非法值按阶段 1 容错规则；水位不得混入 `workspace-registry.v1`；不实现 cursor 分页、文件数量行级值、`workspace-sidebar-ui.v1`/`revealed`、整条侧栏收起展开。

## 阶段 6 `@` 引用短路径实现契约
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/06-mention-labels.md
- type: protocol
- content: 实现 `mentionLabels(paths)` 纯函数：basename 唯一时 basename，同名时逐级扩大到最短可区分后缀；覆盖多级同名链、混合分隔符、尾分隔符和根路径；不折叠大小写，不做全局 workspace 消歧；已发送消息 file segment 显示短标签，`title`/`data-path` 保留完整路径，查不到标签回退原文；file 片段身份来自原 mention 完整路径；agent/link、正文和 wire 分支不变；消息选区复制命中 file mention 时原子恢复完整 `@路径`（即使选区从短标签中间开始或结束）；Composer file pill 显示 `@`+短标签，`title` 为完整路径，作用域为当前 draft 非附件 file parts；解析/序列化/part 匹配/长度/光标偏移使用完整路径语义；原生 undo 按 stored part、`dataset.path`、label text 顺序恢复；Composer 复制将选区内 file/reference pill 恢复为完整路径，无命中用浏览器默认，仅处理编辑器内选区；分别落到 mentions、session-view、composer 模块；非目标：不改请求格式/模型输入/提交协议/TUI/core/server，不移植 `distinguishingPathSuffixes()` 全局消歧，不把缩短 label 作为文件身份或持久化数据。

## 阶段 7 Client location alias 修复
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/07-client-fixes.md
- type: api-contract
- content: 在 `packages/client` 的 location 资源中补齐 canonical → requested alias 注册表；为 `agent`/`vcs` 启用 alias，使客户端路径拼写与服务端 canonical 拼写分叉时仍能解析资源；保留并适配旧 `solid-data` 回归测试，验证 Add-folder 自动打开草稿后 agent 可解析、分支可显示、提交不被 `agentMissing` 永久阻塞；不扩大 alias 到其它未处理资源；不移植旧 `request-queue-machine.ts`；不改公共 Protocol/Server `HttpApi`（预期无需重新生成 client）。

## 阶段 7 仓库卫生与脚本
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/07-client-fixes.md
- type: nfr
- content: 在根 `.gitignore` 补充 `.bun-cache` 避免本地缓存进入版本控制；核对 `script/check-greys.ts` 已含 `path.sep` 归一不做重复迁移；不迁移旧 app e2e、调试脚本或旧插件宿主 fixture；`.bun-cache` 被 git 正确忽略且不删除已有用户文件。

## 阶段 8 独立渠道与打包契约
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/08-packaging.md
- type: protocol
- content: `projects` 渠道：`OpenCode Projects`、`ai.opencode.desktop.projects`、`opencode-projects`，无自动更新源；`test` 渠道：`OpenCode Test`、`ai.opencode.desktop.test`，独立身份且无更新源；默认渠道未设置或无法识别时选 `projects`；CLI 编译期按 channel 派生注册文件、端口和数据库，捆绑 CLI 必须使用同一 channel 构建；构建期校验实际 CLI 版本与预期一致，注册文件和服务探测遵循同一命名规则；无 publish 配置时不生成更新配置；图标、安装器、协议注册和包产物使用当前渠道身份；在新 Rune 脚本和 Windows installer 中确定对应落点；验证 Registry 重命名不会写 `project` 表 `name`/`icon`；不恢复 Electron 配置/脚本/主进程或旧 12 目标 CLI 打包顺序，不迁移旧 `opencode-packaging` skill/文档，未经用户确认不改发布流程/更新源/生产签名配置。

## 阶段设计导航契约与 A-1 Open tabs strip
- source: docs/designs/workspace-registry-v2-staged-implementation.md
- type: api-contract
- content: 新增第三布局模式 `newNavigation.mode = "registry"`（中文“自定义侧边栏”/英文 `Custom sidebar`），未知或缺失回退 `Tabs`；新增 `NavSurface::Registry`（仅 Registry 模式且非 narrow 时由 `nav_surface()` 返回，窄布局走官方 `Narrow`），并覆盖所有 `NavSurface` 消费点：`shell/view/sidebar.rs`、`shell/tabs/actions.rs`、`shell/tabs/navigation.rs`、`shell/view/sidebar/selection/{model,mod}.rs`、`shell/view/sidebar/pinned_area/split.rs`、`shell/view/composer.rs`、`shell/view/sidebar/rows.rs`、`shell/navigation/list.rs`、`shell/navigation/hide.rs`、`shell/tabs/sections/mod.rs`、`shell/tabs/recently_closed.rs`、`shell/view/mod.rs`；审计 `new_navigation.recent_list()/manual_list()` 非导航调用点；行键 `open-tab:<tab_id>`、`workspace:<directory_key>`、`session:<directory_key>:<session_id>`；可见/焦点顺序：A-1 Open tabs strip（官方标签顺序）→ 每个按 `order` 排序的工作区（行头紧接其已展开时已渲染会话行）→ 下一工作区行头；`Up/Down/Home/End` 在可见行间移动焦点；`Enter/Space` 激活（工作区头切换展开/折叠、open-tab 行聚焦标签、session 行按官方流程打开会话）；`Shift+F10`/ContextMenu 打开工作区菜单；行内按钮不触发行折叠/拖拽；官方 UID `nav_order` 每 UID 至多出现一次（同会话在 strip 与工作区行时以 strip 为规范条目，工作区重复位置仅自定义焦点行键）；`nav_current`/`nav_select_now`/`nav_select_uid` 只解析这些 UID；Registry 模式下官方 sidebar multi-select 与 pinned shortcut 编号关闭；缓存输入摘要包含 Registry 版本、可见行摘要、打开标签摘要、当前活跃 server scope、会话/状态/时间桶版本；A-1 Open tabs strip：仅在存在打开标签时显示，只显示当前活跃 server 的全部打开草稿（含空白与有内容）和全部打开已保存会话标签，不含非会话标签/其它 server 标签；按官方标签顺序排列并高亮活动标签；可见性不依赖工作区状态（折叠/移除/未登记会话只要打开即显示）；打开标签集合/标题/首行/会话标题/route/server 变化时刷新；激活复用官方标签聚焦/打开流程，不创建服务端会话、不写官方项目、不改 Registry 顺序/折叠/标题；A-1 修订 REG-05/UI-01（Registry 为空但存在打开标签时可同时显示 strip 与空提示/Add local folder，无打开标签时仍只显示空提示/添加动作）。

## 宿主能力契约 WorkspaceRegistryHost
- source: docs/designs/workspace-registry-v2-staged-implementation.md
- type: api-contract
- content: `opencode-feature-workspace-registry` 只通过 object-safe `WorkspaceRegistryHost` trait 与 App 通信，薄适配器位于 `apps/desktop/src/workspace/registry.rs` 等域文件，不承载业务规则、不产生跨 feature 依赖；能力分组：(1) 环境与作用域：活跃 `ServerKey`/scope、`HostPlatform`、`AppEnv` 时钟（分钟/毫秒/now）、`persists()`、当前 route/active tab id、窄布局/侧栏开关状态；server 切换切换对应 scope 的 Registry 与视图状态；(2) 持久化：现有 `opencode_platform::storage::StoragePort`/宿主读写 `opencode.global.dat`，key 规则 local=`workspace-registry.v1`、非本地=`<scope>\0workspace-registry.v1`，每 scope 显式水合状态 `Waiting → Booted → BootedDirty → Ready`（参考 `features/session-menu/src/unread.rs`），存储就绪后协调一次，就绪前不写、早期改动记 dirty 并在就绪后只写一次，`persists() == false` 读空且抑制写，默认关闭/未选 Registry 时不得发生 Registry 读写，解码失败按 REG-04 容错，未就绪或不可持久时拒绝修改并给非阻塞提示，不承诺检测/回滚不可观测的原生异步磁盘写失败；(3) 目录选择器：`pick_folder(server, callback)` 复用官方 folder dialog/remote picker，回调只返回 `Option<String>`，feature 只做归一与登记/恢复，绝不调用官方项目注册/更新或会话创建，取消为 no-op；(4) 打开流程与打开标签：`open_draft_in(server, directory)`、`open_session(server, session_id)`、`focus_open_tab(tab_id)`、`open_tabs_snapshot() -> Vec<OpenTabInfo>`，`OpenTabInfo { tab_id: official tab UID, server, directory, kind: Draft | Session, title, active }` 只读取自官方 tabs/route 最新状态，顺序对齐官方渲染标签顺序并保留 pinned/折叠 section 中全部打开标签；feature 按活跃 server 过滤并构建 A-1 strip；(5) Slice 2 会话、状态与事件：按目录查询根会话快照（等价 `session.list`：精确 directory、parent=null、非归档、desc、limit 50）或等价只读投影，事件订阅（created、archived/unarchived、deleted、renamed、inbox enqueued、execution succeeded/failed/interrupted 含 reason），官方状态由 App 适配器使用官方 `shell/navigation/source.rs`/`view_model.rs` 派生并投影只读状态 DTO，feature 仅按 STAT 优先级映射图标/语义色/相对时间，不复制状态派生（P2）；目录可用性探测本轮推迟（D5），重连触发整表重载不做重新探测；(6) UI 宿主能力：弹窗/overlay 注册与关闭、焦点恢复、危险确认、toast 非阻塞反馈、主题 palette/语义 token、i18n、滚动容器与行尺寸原语；trait 不暴露 `&mut App`，能力按切片补齐但 trait 形状一次性预留。

## 实施切片范围与推迟项
- source: docs/designs/workspace-registry-v2-staged-implementation.md
- type: nfr
- content: 采用 Approach B 分阶段实现：Slice 0（可构建 crate 与模型对齐、Story 注册）、Slice 1（设置第三模式、导航契约、Registry 侧栏、折叠/滚动/持久化、A-1、早期真实宿主持久化关口）、Slice 2 核心（会话投影、事件刷新、官方只读状态投影、相对时间）、Slice 4（保留范围验收、HIST 回归与三类证据归档）；用户决定 D2–D5 将 Slice 3 `@` 短路径（MENT-01..08/A8，带 Rune `TextEdit` spike 门槛）、UI-06 添加后自动打开（A10，保留添加/恢复自动展开与持久化）、UI-05 水位线（A11 部分，回退为展开行直接渲染最多 50 条已加载会话并滚动）、REG-10 目录可用性探测/不可用态（A11 部分，行正常渲染，打开/新建失败用宿主非阻塞反馈）推迟到 `TODOS.md`；不新增独立渠道打包（`projects`/`test` 不属于本轮）；不修改需求基线 `requirement-v2.md`、原始 `requirement.md` 与图片，唯一显式契约修订为 A-1；`packages/desktop` 不新增自动化测试；`StateSlots` 保存运行期状态、不新增 `struct App` 字段、零跨 feature 依赖、`#![forbid(unsafe_code)]`、单文件 ≤800 行；不改 `packages/core`、Protocol、Server、TUI 或 pinned `anomalyco/rune` 版本；三类证据（模型/Story、构建/检查、真实宿主）分开记录不得互相升级；`pinned Rune` spike 与 `@` 实现不属本轮。

## 验证、构建与证据要求
- source: docs/designs/workspace-registry-v2-staged-implementation.md
- type: nfr
- content: 保留范围验收覆盖 requirement-v2 §6.1 A1–A7、A9、A12–A14、A11 折叠/滚动部分与 A-1；推迟项明确标注未交付并记录 `TODOS.md`；构建/检查证据包括 `cargo check -p opencode-desktop --lib`、`cargo build -p opencode-desktop`、`cargo clippy --no-deps --all-targets -p opencode-feature-workspace-registry -- -D warnings`、`pwsh scripts/web.ps1 -Check`、`pwsh scripts/guardrails.ps1`（含 `arch-check`、file-size、folder-shape、tables-check 等）；模型/Story 证据覆盖 Empty、Lifecycle、Damaged document、No-op guard、Sorting/fold/scroll、Path boundaries 等 `Workspaces/Registry` 变体；真实宿主证据要求 native SQLite 完全退出重启、Web localStorage 重载、真实 local + 独立非本地 server scope 隔离、冷启动已有文档不被覆盖、无变化不写、expanded 跨重启保持与 server 切换无串写；已记录真实宿主证据包含冷启动读取 seeded 文档不覆盖、默认关闭无 Registry 行/无 UI、折叠写入 `expanded` 并重启恢复、重命名持久化、移除确认写 `removedAt` 并清理自身 expanded key、快捷新建草稿、30 行列表 scrollTop 407.5/400 重启恢复；本轮未在真实宿主验证 Web localStorage 重载、独立非本地 server scope 切换、原生/远程文件夹选择器交互、HIST 手工回归与完整主题/RTL/高对比度视觉矩阵；不新增 `packages/desktop` 自动化测试。
