# workspace-registry → 最新 dev 迁移交接文档

> 生成日期：2026-12-16
> 用途：旧分支 `workspace-registry` 无法直接合并/重放到最新 `dev` 时，作为新分支重新实现的功能规格、改动清单和验证参考。
> 本文档是旧分支侧栏功能与新 `dev` 架构之间的唯一交接入口；不要把旧 `.planning/` 整体搬到新分支。

## 0. 分支快照与结论

| 项 | 值 |
|---|---|
| 旧分支 | `workspace-registry` |
| 旧分支 HEAD | `164b8ba15bbaf31fa9c020f06c4f002afc267c18` |
| 旧分支 merge-base（当时的 `upstream/dev`） | `da234d3560a7cac731e2a0609d38e0b8dc69910e`（2026-12-07） |
| 本文档生成时的 `dev` | `42a9d64699`（2026-12-16，约 5987 个提交之后） |
| 旧分支相对 merge-base | 187 个文件改动：151 新增、36 修改、0 删除；约 +22,782/-62 行 |
| 其中代码/配置（`packages/`、`script/`、`.gitignore`） | 57 个文件，约 +4,174/-62 行；大量新增位于 `packages/app/src/workspace-sidebar/` |
| 其余 130 个文档/技能文件 | `.planning/` 122 个、`docs/` 5 个、`.opencode/skills/` 2 个、根目录 `debug-file-picker-popup.md` 1 个（约 +18,608 行） |
| 当前 `dev` 仍存在的旧分支改动文件 | 仅 4 个：`.gitignore`、`packages/client/src/solid/data.ts`、`packages/client/test/solid-data.test.ts`、`script/check-greys.ts` |
| 合并预演 | `git merge-tree --write-tree HEAD dev` 冲突 32 个文件，集中在已被 `dev` 删除的旧 `packages/app`/`session-ui` 路径 |
| 未跟踪本地文件 | 除本文档目录 `.planning/handoff/` 外，已有未跟踪文件 `script/package-desktop.ts`（约 17.6 KB，一键打包脚本，未提交；见 §7） |

**结论**：`dev` 已进行架构级替换（旧 `packages/app`、`packages/session-ui` 等消失，`packages/desktop` 接入 Rune 新桌面），旧分支的 UI 实现、上游接缝、测试宿主和大部分文档路径全部失效。不要在 `workspace-registry` 上继续 merge/rebase 旧提交；应保留旧分支作为参考与测试来源，从最新 `dev` 新开分支，按本文档的功能规格重新实现，并只单独移植少量仍适用的独立修复。

---

## 1. 功能改动总览（按功能域）

### 1.1 Workspace Registry 侧栏核心（v2.0）

**用户可见行为**

- 侧栏行**只来自用户显式登记的本地文件夹**，不再从会话/git worktree 推导；不登记就不出现，也没有 `Ungrouped`/「其它」兜底分组。
- 同一 git 仓库的两份本地拷贝登记后是两行；每行只显示本目录的会话（服务端 `session.list({ directory })` 等值过滤，**不含子目录**）。
- 空登记表只显示空态和一个 `Add local folder` 动作，不自动创建工作区。
- 登记表持久化于 `Persist.serverGlobal(serverScope, "workspace-registry.v1")`（桌面端经 IPC 落 `drafts.sqlite`，Web 用 `localStorage`）。
- 行操作：
  - **注册/重复登记**：复用已有记录（包括已移除记录），清除 `removedAt`，保留标题和顺序；新行追加到末尾（`max(order)+1`，已移除记录也占位）。
  - **默认标题**：目录最后一段；根目录、Windows 盘符根、UNC 共享有专门处理（`/`、`C:`、`//server/share`）。
  - **重命名**：只写 `title`；trim 后为空或未变化不写；允许重名；不写 `project.name`/`project.icon`，不碰目录、git、会话。
  - **移除**：二次确认后只写 `removedAt`；不删除记录、不删目录、不删会话；重新登记恢复原记录、原顺序、原标题。
  - **排序**：dnd-kit 拖拽写 `order`；已移除记录不占回可见位置。
  - **目录缺失/改名**：行保留并标记 `Folder unavailable`，禁用展开但保留菜单/拖拽，可移除或重命名；不自动跟随新路径，不静默消失。
- 路径归一（`normalizeDirectory` / `directoryKey`）：
  - 折叠重复分隔符、去尾分隔符；
  - Windows（仅 `win32`）额外：`\`→`/`、盘符大写、盘符根保留 `C:/`、UNC `//` 保留；Linux/macOS 保持大小写和反斜杠语义；
  - 空字符串/纯空格/相对路径被拒绝（返回原列表，不抛错，不伪造根目录）；
  - 已知残留：客户端无 `fs.realpath`，符号链接别名、8.3 短名、Linux/macOS 大小写不敏感文件系统仍可能登记成两行。
- Web/桌面平台检测：桌面取 `Platform["os"]`；Web 新增 `detectHostPlatform(navigator.platform)`，避免 Windows 浏览器误判成 linux 导致 register/remove 静默失效（`62fb6cbabb`）。
- UI 交互细节（`sidebar.tsx` / `dialogs.tsx`）：
  - Add 使用系统目录选择器 `useDirectoryPicker`；成功后先 `register`、`probeSpelling` 校准服务端拼写并 `adoptDirectory`，再触发自动展开/打开流程。
  - 行菜单支持指针点击、右键 `contextmenu`、键盘 `Shift+F10`；行头菜单提供重命名/移除。`WorkspaceRenameDialog` 在 trim 后为空时禁用 Save；`WorkspaceRemoveDialog` 默认聚焦 Cancel、危险按钮执行移除，文案明确说明目录/git/会话不动且会话仍可在 Inbox 查看。
  - 展开后的会话点击通过 `openProjectSession(conn, directory, session, { preview: true })` 以预览 tab 打开；侧栏挂载时调用 `createSidebarActivityListener()` 保留上游「preview tab 在会话产生活动后升级」行为。
  - 拖拽使用 dnd-kit `DragDropProvider`/`useSortable`，`[data-workspace-action]` 元素不触发拖拽；滚动位置按 server 持久化 `scrollTop`，滚动事件用 `requestAnimationFrame` 每帧最多写一次，挂载后一帧及 `registry.ready` 水合后恢复（仅当当前 `scrollTop === 0` 时，避免覆盖用户滚动）。
  - `<Show when={connection()} keyed>` 按 server 连接重建持久化 registry 实例，切换 server 不会串行数据；首帧同步读取 persisted store，不使用 `createResource`/`Suspense`，`Loader` 仅作加载指示。
  - 移除只影响侧栏：被移除工作区的会话仍可从 Inbox、命令面板会话搜索、会话深链接等其它入口访问（ROW-05）。

**数据与事件路径（`sessions.ts` / `store.ts`）**

- 每个可见行一个 `session.list({ directory, limit: 50, parentID: null, order: "desc", archived: false })`；行 key 始终是 `directoryKey`。
- `REG-04` 服务端拼写校准：非空会话列表返回的 `location.directory` 经归一后作为该行存储拼写（`adoptEntryDirectory` 只接受同 key 拼写）；空列表回退本地归一；旧记录首次非空加载自愈；不跨行串用拼写。
- 可用性来自只读 `file.list` 探测（每次 `load`/重连逐行探测，不靠会话数推断；事件刷新不再加探测）。
- 事件订阅：
  - `session.created` 按 `location.directory` 匹配可见登记行；
  - `session.archived`/`unarchived`/`deleted`/`renamed` 通过内存 `sessionID → rowKey` 映射只刷新相关行；未命中的纯 id 事件忽略，不做全局重扫；`deleted` 先从行内移除再刷新，避免失败响应复活；
  - 新增（quick `261130-onz`，提交 `112657e190`）：`session.inbox.enqueued`、`session.execution.succeeded`、`session.execution.failed`、`session.execution.interrupted`（忽略 `reason === "shutdown"`）触发所在行刷新，使行内年龄与排序跟随会话活动；事件用微任务合并（`schedule`），单行单飞（`inflight`/`dirty`/`pendingProbe`）。
- 重连 `connected` 时整表 `load`（`untrack` 隔离自身 store 写入）。
- 关键纯函数：`rowKeyFor`、`rowKeyOf`、`queryDirectoryFor`、`attributeSessions`、`matchCreated`、`serverSpelling`、`needsAvailabilityProbe`、`sessionsOf`。
- 关键文件：
  - 新增：`packages/app/src/workspace-sidebar/{registry.ts,registry.test.ts,sessions.ts,sessions.test.ts,store.ts,store.test.ts,sidebar.tsx,dialogs.tsx,index.ts,session-row.tsx,add-open-machine.ts,add-open-machine.test.ts,session-status.ts,session-status.test.ts}`
  - 旧架构接缝修改：`shell/titlebar/titlebar.tsx`（仅 import + `<SidebarWorkspaces />`）、`shell/titlebar/sidebar-customized.tsx`（导出 `createSidebarActivityListener` 供复用）、`runtime/i18n/en.ts`（`sidebar.workspace.*` 连续块与 `interfaceMode.projects` 文案）。

---

### 1.2 Interface layout 第四模式与默认模式（quick `261114-lht`）

- `settings/model.tsx`：`appearance.tabLayout` 增加 `"projects"`；新增 `defaultTabLayout`：`VITE_OPENCODE_CHANNEL === "projects"` 时默认 `"projects"`，否则 `"horizontal"`；保留并允许 `general.sidebarOrganize` 的 `"projects"`（旧上游会重定向到 `consolidated`/`customize`，本 fork 保留并作为 `SidebarWorkspaces` 入口）；`sidebarOrganizeOptions` 在 prototype 与普通列表都加入 `"projects"`。
- `settings/general/interface-mode.tsx`：Interface mode 选项新增 `Projects`，预览图 `ModeSketch` 支持 `projects`。
- `shell/titlebar/titlebar.tsx`：`tabLayout() === "projects"` 与 `sidebarOrganize() === "projects"` 两个 Match 都渲染 `<SidebarWorkspaces />`（位于原 `SidebarCustomized` 分支之前，命中唯一生效）。
- `shell/shell.tsx`：`--sidebar-divider-bleed` 条件包含 `tabLayout() === "projects"`。
- `shell/navigation/model.ts`：`SeedInput` 类型补 `"projects"`。
- `app/src/env.d.ts`、`app/vite.js`：channel 联合允许 `"projects"`。
- 测试：`settings/model.test.ts` 新增 `tabLayout` 四值往返表测试，并断言 `resolveSidebarOrganize("projects", ["list","projects","customize"]) === "projects"`，其它选项列表仍回退 `consolidated`/`customize`。
- 提交：`92eaa5ae9e`（app 侧第四模式）、`e5513f38c2`（渠道 fork→projects）、`38275f199b`（默认打包渠道 projects）。

---

### 1.3 SessionRow 会话行状态与相对时间（v2.1 Phase 4）

- 纯函数模块 `session-status.ts`：
  - 状态集合：`failed` / `approval` / `input` / `working` / `unread` / `idle`；
  - 优先级：`failed > approval > input > working > unread > idle`；`failed` 不要求 `unread`；
  - `statusMark`：`failed`→close/danger，`approval`→circle-exclamation/warning，`input`→help/warning，`working`→`ActivityRing`/info（内联 `var(--v2-state-fg-info)`，因为上游 ring CSS 无 layer），`unread`→check/success，`idle`→无标记；颜色只用 `text-v2-state-fg-*` 语义 token；
  - `elapsedBucket` 基于 `session.time.updated`：`<60s → now`、`<60m → Nm`、`<24h → Nh`、否则 `Nd`（边界 59/60、3599/3600、86399/86400，未来时间钳制）。
- `session-row.tsx`：从上游 `ProjectSessionRow` 派生，完整保留既有菜单/重命名/删除/导出/Toast 行为；新增状态标记、11px `tabular-nums` 相对时间、sr-only 状态名；复用既有 `sidebar.inbox.time.now`/`sidebar.inbox.elapsed.*`/`sidebar.inbox.status.*` i18n key，零新增 key。
- 双粒度时钟 driver：
  - body 常驻分钟级 interval；
  - 仅当至少一个可见行 `working` 时启用秒级 interval，并由行通过 `onWorkingChange` 注册/注销；
  - 无 working 会话时不运行秒级定时器。
- 状态来源与 tab 头像一致：pending request（permission/form）、family busy、unread、outcome。
- 测试：`session-status.test.ts` 25 个用例（状态优先级组合、时间边界、标记映射）。
- 提交：`652068b7a7`、`1ccdc13928`、`c5085ab689`、`f81607ccda`、`ffdfdf34eb`（行文件 readable-spacing lint 格式化，无行为变化）。

---

### 1.4 Add folder 自动展开并打开会话（v2.1 Phase 5）

- 纯状态机 `add-open-machine.ts`（`transitionAddOpen`）：
  - 状态：`idle` / `awaiting` / `opening` / `failed`；
  - 事件：`registered`、`sessions.ready`、`watch.timed-out`、`opened`、`open.failed`、`disposed`；
  - `attempt` 递增防陈旧：第二次 Add 使前一次结果失效；`disposed` 终止并清理；
  - 10 秒超时静默失败（`ADD_OPEN_WATCH_TIMEOUT_MS = 10_000`）；`failed` 不阻塞下一次 Add（`689ecfa745` 修复）。
- driver 在 `sidebar.tsx` 边缘执行副作用（while 循环/状态驱动嵌套 effect + timeout 自动清理）：
  - Add 成功后自动展开该行 → 等待行数据就绪 → 有会话则打开最近一个，无会话则新建并打开草稿；
  - 打开失败落到 `failed` 静默停止，不弹错、不阻塞侧栏。
- 旧 v2.1 `COLL-01/02` 的「持久化展开态 `workspace-sidebar-ui.v1`」已在 v2.2 被水位模型替换（模块删除）；不要再复活 `ui-state.ts` / `revealed`。
- 提交：`3b51b3c279`、`2e432cf6f3`、`cf231a7471`、`689ecfa745`。

---

### 1.5 会话列表水位线（v2.2 Phase 7，最终语义）

- 纯函数（`sessions.ts`）：
  - `SESSION_WATERMARK_BASE = 5`，`SESSION_WATERMARK_AUTO_MAX = 50`；
  - `nextWatermark(current, total)`：基线 5，点击 `Show N more` 每次 +5；剩余隐藏数 `<= 5` 时一步展开到总数；`total <= 5` 不折叠；只增不减；
  - `remainingHidden(total, watermark)`：按钮显示剩余隐藏数（clamp 0）；
  - `shownByWatermark(sessions, watermark)`：显示前缀；
  - `requiredWatermark(index, status, isActive)`：前 50 条内（`index <= 50`，0-based）`working`/`approval`/`input` 或当前 active 会话返回 `index + 1`；**unread 不抬升**，`failed`/`idle` 不抬升；
  - `watermarkBaseline(required) = max(5, required)`；
  - `raisedWatermark(current, required)`：只升不降；
  - `requiredRowWatermark`：从整行会话数据（含水位以下未挂载的行）派生需求，不依赖已挂载 `SessionRow` 回调。
- 行为：
  - 每行默认显示 5 条，底部显示 `Show N more`；剩余 ≤5 一步展开全部，按钮消失；**没有 `Show less` 按钮**，收起只通过折叠工作区行；
  - running/待审批/待输入/当前会话自动可见；水位在渲染期单调抬升，完成不回落；稳态零写入（`untrack` 隔离读写）；
  - 折叠行时水位重置为 `max(5, 注意力要求)`，不会立即被单调抬升顶回；
  - 水位为**内存态**，折叠行、刷新/重载/重启即回基线；**不持久化**（旧的 `workspace-sidebar-ui.v1` 读写为零、文件已删）。
- 用户定向修正（2026-11-18，原任务简报优先）：`adb828a864`（未读不抬）、`6f8627c257`（无 Show less）、`ff1b92d019`（折叠重置 max(5, attention)）。
- 其他：`204f1b1490`（状态从行数据派生）、`fb76d54715`（删除持久化层）、`7162220722`、`bb0c65671b`、`70d4b9eb20`、`f7beb44eea`（移除孤立的 `sidebar.workspace.sessions.less` i18n key）。
- 测试：`sessions.test.ts` 水位/注意力表驱动用例。

---

### 1.6 @ 引用短路径（v2.2 Phase 6）

**核心语义**：显示缩短，数据/协议永远全路径；仅在同一 draft（composer）或同一消息内消歧，不做全局同名消歧。

- `packages/session-ui/src/message/mention-label.ts`（新增，导出 `@opencode/session-ui/mention-label`）：
  - `mentionLabels(paths)`：同 basename 唯一时返回 basename；同作用域多个同名文件时返回**最短可区分后缀**（按段窗口增长，支持多级同名链、混合分隔符、根路径回退、尾分隔符修剪）；大小写不折叠。
  - 单测 `mention-label.test.ts`（9+ 条契约矩阵 + 尾分隔符回归）。
- 已发消息渲染（`session-ui/src/message/message-content.tsx`）：
  - `data-highlight="file"` segment 显示缩短 label，外层 span `title` 和 `data-path` 为完整路径（不含 `@`）；agent/link 分支、正文、wire 不变；
  - 查不到 label 回退原文；file 片段身份源是 `file.mention.text.slice(1)`；`data-path` 供复制时恢复完整 `@路径`。
- 复制/选区（`session-ui/src/components/markdown-session-links.ts`）：
  - 复制包含 file mention 的选区时原子替换为完整的 `@路径`（从 `data-highlight="file"` + `data-path`），即使选区从缩短 label 中间开始/结束也复制整段；session reference 逻辑保持。
- Composer（`packages/app/src/composer/editor/editor.tsx`、`dom.ts`）：
  - file pill 显示 `@` + 缩短 label，`title` 为完整路径；label 作用域是整个 draft 的非 attachment file parts；
  - `parseComposerEditor` 对 file 片段优先用 `original.content`（完整 `@path`），确保 wire/正文/提交仍为全路径；
  - `matchMention` 对 file 片段跳过 label 比较，以 `dataset.path/mime/filename` 判定身份；
  - `mentionParts` WeakMap（导出到 `dom.ts`）记录 pill → 原 part，`getNodeLength` 中 file pill 按 `part.content.length` 计算，光标位置按完整 `@path` 语义；原生 undo 重新插入丢失 part 时用 `dataset.path.length + 1` 回退；
  - `ComposerEditor` 新增 `onCopy`：选区内的 file pill 通过 `composerClipboardText` 写回完整 `@path`（若选区只在 editor 内），修复复制缩短 label 丢失路径；
  - 相关测试：`packages/app/src/composer/editor/dom.test.ts`、`editor.test.ts`（part 丢失回退）、`packages/app/e2e/regression/composer.spec.ts`（端到端光标回归）、`packages/session-ui/src/message/mention-label.test.ts`、`packages/session-ui/src/components/markdown-session-links.test.ts`（复制完整路径）。
- 约束：正文、wire、请求序列化、模型、提交、TUI/core/server 均不改；`session-ui/package.json` 仅新增 exports 一条。
- review 修复：`75a6d2f749`（CR-01 复制/选区带完整 @path 并新增 `data-path`）、`0e7e8a69db`（WR-01 从 dataset 恢复丢失 part）、`aaa9fbf5ef`（IN-01 缩短窗口前修剪尾分隔符）、`4bc47d75c6`（光标按完整 @path 长度计算）。
- 提交：`10088e4480`、`83509dfd20`、`2cbc218ac7`、`64c0d42438`、`90978532dc`、`a067c8acf9`、`75a6d2f749`、`0e7e8a69db`、`aaa9fbf5ef`、`4bc47d75c6`。

---

### 1.7 工作区行折叠状态持久化（v2.3 Phase 8）

- `workspace-registry.v1` 文档 schema 增加 `expanded: Record<rowKey, boolean>`（`registry.ts`），初值 `{}`；缺字段视为折叠。
- `store.ts` 新增 `expanded(key)` / `setExpanded(key, value)`：
  - 挂载在同一个 persisted registry 实例上有序水合，避免第二个 store 首帧闪烁；
  - 折叠写入 `false` 时实际**删除 key**（不持久化 `false`），`remove()` 同时清理该目录的折叠 key；
  - 逐条容错：`expanded` 的每个值用 `Schema.catchDecoding(() => Option.none())`，单个非法值只丢该条，合法兄弟保留；整表损坏只回退 `expanded = {}`，`entries`/`scrollTop` 不丢；
  - 旧文档（无 `expanded`）解码后 entries/scrollTop 保留，`expanded` 回退 `{}`。
- `sidebar.tsx`：
  - 删除组件内 `ui.expanded`，行展开/折叠与 Add 后自动展开全部走 registry store；
  - `open = expanded && !unavailable` 唯一驱动 `aria-expanded`、chevron 和内容显示（不可用行重启后不会出现“声明展开但内容隐藏且按钮禁用”）；
  - 未操作过的行默认折叠；新登记行自动展开并持久化为展开。
- 水位仍为内存态，语义不变（COLL-05 不回退）。
- 测试：`registry.test.ts` 增加 round-trip/初始形状/旧文档/脏表回退；`home.spec.ts` 增加真实点击折叠→page.reload 回归（expanded 仍展开、另一行仍折叠、折叠后 reload 仍折叠）。
- 提交：`a2bede4347`（代码）、`414dec3297`、`182fa4c0d0`、`6e6d784d86`（文档/验证）。
- 残留：桌面端异步 IPC 水合路径复用同一文档，e2e 在 Web 同步 localStorage 路径；桌面重启需用户自行观察确认。

---

### 1.8 打包、渠道身份与上游同步工具

旧架构下把 fork 做成可与官方安装并存的独立桌面应用。**新 `dev` 已换 Rune 桌面架构，以下改动需重新评估落点，不要盲搬。**

- 渠道 `projects`（原 `fork`，quick `261114-lht` 改名）：
  - productName `OpenCode Projects`，appId `ai.opencode.desktop.projects`，protocol scheme `opencode-projects`，无自动更新源；
  - CLI 编译期 channel 自动派生 `service-projects.json`、`10000 + hash("projects") % 50000` 端口、`opencode-projects.db`；
  - `packages/desktop/src/main/identity.ts`/`constants.ts`、`electron-builder.config.ts`、`electron.vite.config.ts`、`script/utils.ts`、`script/copy-icons.ts`（回退 dev 图标）、`script/pack.ts`、`main/service/cli-version.ts`、`plugin/src/gui/core.ts` 的 `Channel` 联合均支持。
- 渠道 `test`：`e61ec7b98c` 新增 `OpenCode Test` / `ai.opencode.desktop.test`，独立身份、无更新源，用于人工验证。
- 默认打包渠道：`packages/desktop/script/utils.ts` 的 `resolveChannel()` 未设置（或无法识别）时返回 `projects`（`38275f199b`，含 `script/utils.test.ts` 表驱动测试），确保本机不误产出 dev 身份。
- 构建期守护：
  - `a6c01760a7`：`copyCliToResources` 启动 `opencode --version` 校验实际版本与 `package.json` 一致，否则报错退出；防止 `opencode-cli.version` 不一致导致后台服务反复重启/超时。
  - `41f3254010`：新增 `registration-file.ts` 镜像 CLI `filename()` 规则（`latest/dev/beta/next → service.json`，其他 → `service-<channel>.json`），新增 `registration-file.test.ts` 渠道表测试；`background-service.ts`/`sidecar-probe.ts` 按当前 channel 探测，避免桌面端等不到自定义渠道注册文件或误杀其他渠道服务。
  - `2b65f5e5d2`：`electron.vite.config.ts` 的 `resolveChannel()` 也识别渠道；`electron-builder.config.ts` 补渠道分支；`script/pack.ts` 在无 `publish` 配置时**不写** `app-update.yml`；`appNames`/`appIDs` 的类型修正（避免 anti-slop lint）。
- 文档与 skills：
  - `docs/designs/build-desktop.md`（Windows 打包步骤、坑 1 CLI 版本、坑 2 镜像超时、坑 3 注册文件不一致、故障史）；
  - `docs/packaging.md`（完整打包指南：版本来自 channel/分支、appId 表、CLI baseline 目标、Windows NSIS、macOS DMG、Linux；含 `projects`/`test` 渠道说明）；
  - `.opencode/skills/opencode-packaging/SKILL.md`、`.opencode/skills/upstream-sync/SKILL.md`；
  - 本地产物/临时说明：`.gitignore` 忽略 CLI `.bun-cache`（`617794e3b2`）。
- 提交：`349211ff0e`、`2b65f5e5d2`、`a6c01760a7`、`41f3254010`、`92eaa5ae9e`、`e5513f38c2`、`38275f199b`、`e61ec7b98c`、`b851930db2`、`87a1f5a5fb`、`bb46a2d011`、`29af99f59c`、`6e6d784d86`、`617794e3b2`。

---

### 1.9 独立缺陷修复与维护性改动（可优先评估移植）

| 项 | 文件 | 提交 | 说明 | 新 `dev` 适用性 |
|---|---|---|---|---|
| Client location alias 修复 | `packages/client/src/solid/data.ts`、`packages/client/test/solid-data.test.ts` | `40c930a6c7` | `locationResource` 新增 canonical→requested 别名注册表；`agent`、`vcs` 加 `{ alias: true }`。根治 add-folder 草稿：客户端正斜杠 registry 拼写 vs 服务端 canonical 反斜杠拼写导致 `agent` 缺失（提交闸门永 held）、分支不显示；回归测试覆盖两症状。 | **文件仍存在**，优先核对新 `dev` 是否仍存在同一 alias 缺失并移植/确认已修 |
| Request queue 慢分类 | `packages/app/src/runtime/server/request-queue-machine.ts`、`request-queue.test.ts` | `e9bb437559`、`a3f18c8d5f` | `/api/location`、`/api/file` 列为 slow 请求，避免首次 git 解析/文件探测的同步风暴占满 fast slots 饿死 `session.create`。注意：这是真实队列缺陷修复，但**不是** add-folder 发送挂起的根因（后由 client alias 修复根治）。 | 旧 `packages/app` 已删；若新架构有等价请求队列/慢路径分类，迁移语义 |
| check-greys Windows 路径 | `script/check-greys.ts` | `d3b9b8cbae` | `Bun.Glob` 返回平台分隔符，统一 `replaceAll(path.sep, "/")` 后再匹配例外和输出。 | **文件仍存在**，可移植/核对 |
| `.gitignore` | `.gitignore` | `617794e3b2` | 忽略 `.bun-cache` | **文件仍存在**，可移植/核对 |
| Plugin host fixture 同步 | `packages/core/test/plugin/session-update.test.ts` | `54892bebfb` | 上游合并后适配测试 signature，2 行。 | 旧架构适配，基本不可复用 |
| e2e 导入修复 | `packages/app/e2e/regression/home.spec.ts` | `1d397edc9a` | 修复上游合并损坏的 Home e2e imports；另该文件含侧栏 e2e 回归。 | 旧 app e2e 已删，仅作测试场景参考 |
| Composer/e2e 回归 | `packages/app/e2e/regression/composer.spec.ts`、`packages/app/src/composer/editor/*` | 见 §1.6 | 缩短 pill 的编辑/光标/复制回归 | 旧 app 已删；行为参考 |
| 调试脚本/文档 | `packages/app/repro.debug.ts`、`debug-file-picker-popup.md`、`.planning/debug/add-local-folder-draft-hang.md` | `46de3df606` 等 | Playwright CDP 复现 add-open 草稿挂起、证据链与误判纠正记录。`repro.debug.ts` 是调试脚本，**不要当生产代码移植**；注意它用 PowerShell `SendKeys` 会向真实桌面应用输入消息。 | 仅作为诊断方法/问题记录参考 |
| 文档与规划归档 | `.planning/**`、`docs/**`、`.opencode/skills/**` | 多处 | GSD 里程碑、设计、UAT/验证、review、quick task、skill 文档 | 保留在旧分支；按需查阅，不整体搬入新分支 |

### 1.10 代码/配置改动文件全量索引（57 个，确保无遗漏）

- `packages/app/src/workspace-sidebar/`（14，全部新增）：`index.ts`、`registry.ts`、`registry.test.ts`、`sessions.ts`、`sessions.test.ts`、`store.ts`、`store.test.ts`、`sidebar.tsx`、`dialogs.tsx`、`session-row.tsx`、`session-status.ts`、`session-status.test.ts`、`add-open-machine.ts`、`add-open-machine.test.ts`。
- 其余 `packages/app/`（19）：`src/composer/editor/{editor.tsx,dom.ts,dom.test.ts}`（修改）、`editor.test.ts`（新增）、`src/env.d.ts`、`src/runtime/i18n/en.ts`、`src/runtime/server/{request-queue-machine.ts,request-queue.test.ts}`、`src/settings/{model.tsx,model.test.ts}`、`src/settings/general/interface-mode.tsx`、`src/shell/navigation/model.ts`、`src/shell/shell.tsx`、`src/shell/titlebar/{titlebar.tsx,sidebar-customized.tsx}`、`vite.js`、`e2e/regression/{composer.spec.ts,home.spec.ts}`、`repro.debug.ts`（新增调试脚本）。
- `packages/client/`（2）：`src/solid/data.ts`、`test/solid-data.test.ts`。
- `packages/desktop/`（13）：`electron-builder.config.ts`、`electron.vite.config.ts`、`script/copy-icons.ts`、`script/pack.ts`、`script/utils.ts`、`script/utils.test.ts`（新增）、`src/main/constants.ts`、`src/main/identity.ts`、`src/main/service/background-service.ts`、`src/main/service/cli-version.ts`、`src/main/service/registration-file.ts`（新增）、`src/main/service/registration-file.test.ts`（新增）、`src/main/service/sidecar-probe.ts`。
- `packages/plugin/`（1）：`src/gui/core.ts`（`App.channel` 联合放宽）。
- `packages/session-ui/`（6）：`package.json`、`src/components/markdown-session-links.ts`、`src/components/markdown-session-links.test.ts`、`src/message/mention-label.ts`（新增）、`src/message/mention-label.test.ts`（新增）、`src/message/message-content.tsx`。
- 根目录/脚本（2）：`.gitignore`、`script/check-greys.ts`。
- 说明：除此之外的 130 个改动文件均为 `.planning/`（122）、`docs/`（5）、`.opencode/skills/`（2）、根目录 `debug-file-picker-popup.md`（1）；`packages/core` 等其余包在旧分支相对 merge-base 无代码改动。

---

## 2. 旧架构的上游接缝（重新实现时不必复刻路径，只需理解挂载方式）

- 新模块目录：`packages/app/src/workspace-sidebar/`（全部自包含；对外唯一入口 `index.ts` 导出 `SidebarWorkspaces`）。
- 修改的旧上游文件（36 个修改中的 app 侧核心）：
  - `shell/titlebar/titlebar.tsx`：原逻辑在 `sidebarOrganize == "projects"`/`tabLayout == "projects"` 处挂载 `<SidebarWorkspaces />`；
  - `shell/titlebar/sidebar-customized.tsx`：仅导出 `createSidebarActivityListener`；
  - `shell/shell.tsx`：`--sidebar-divider-bleed` 条件；
  - `settings/model.tsx`：`tabLayout` schema 加 `"projects"`、`projects` channel 默认 `tabLayout`、`sidebarOrganize` 保留 `projects` 选项与解析；
  - `settings/general/interface-mode.tsx`：第四个模式选项/预览；
  - `runtime/i18n/en.ts`：新增连续 `sidebar.workspace.*` 块与 `interfaceMode.projects`；
  - `runtime/i18n` 零新增 key 复用原有 inbox 时间/状态文案；
  - `shell/navigation/model.ts`、`env.d.ts`、`vite.js`：类型/channel 放宽；
  - `composer/editor/{editor.tsx,dom.ts,dom.test.ts}`：@ 短路径接线；
  - `runtime/server/request-queue-machine.ts`：慢分类；
  - `packages/session-ui/src/message/{mention-label.ts,mention-label.test.ts,message-content.tsx}`、`components/markdown-session-links.ts`、`package.json`：@ 短路径渲染/复制。
- 旧 `packages/app`、`packages/session-ui` 在最新 `dev` 均不存在；上述接缝需要在新 UI 架构中寻找等价位置。

---

## 3. 验证证据与已知残留（来自 GSD 记录）

### 3.1 需求 ID 追溯（v2.0 / v2.1 / v2.2 / v2.3）

| 需求 ID | 含义/验收点 | 文档覆盖 |
|---|---|---|
| REG-01 | 显式登记表唯一行源，重复登记复用既有记录 | §1.1 |
| REG-02 | 登记记录字段/路径身份，移除 mask 不删数据 | §1.1、§1.7（expanded 字段） |
| REG-03 | 平台显式路径归一（Windows 盘符/分隔符/尾斜杠/UNC/大小写规则） | §1.1 |
| REG-04 | 服务端 `location.directory` 拼写校准/自愈 | §1.1 |
| ROW-01 | 未登记目录不出现，行只来自 `visible(entries)` | §1.1 |
| ROW-02 | 同一仓库不同本地拷贝各一行、互不影响 | §1.1 |
| ROW-03 | 行内只显示该目录等值会话（不含子目录） | §1.1 |
| ROW-04 | 无兜底分组，移除项在侧栏不可见 | §1.1 |
| ROW-05 | Inbox 等其它入口不受登记表影响 | §1.1 |
| ROW-06 | 行会话取全/刷新策略；活动事件刷新 | §1.1、§3.2 残留说明 |
| UX-01 | 重命名只写 `title`，不写 project/git/会话 | §1.1 |
| UX-02 | 移除只写 `removedAt`，重新登记恢复原名/顺序 | §1.1 |
| UX-03 | 拖拽写 `order`，新登记追加末尾 | §1.1 |
| UX-04 | 空态仅空提示 + Add action，无自动默认工作区 | §1.1 |
| UX-05 | 不可用目录保留、标记且禁止展开 | §1.1 |
| PST-01 | 登记列表/标题/顺序/移除/滚动/折叠持久化 | §1.1、§1.7 |
| PST-02 | server scope 的 `workspace-registry.v1` 目标 | §1.1、§1.7 |
| SYNC-01 | 上游触点收敛（旧架构 app 仅 2 个上游文件 + 新模块） | §2 |
| SYNC-02 | v1.0 会话派生行源不在本分支 diff 中（模型已弃用） | §4.1 |
| SYNC-03 | fork/`projects` 渠道隔离身份、服务文件/端口/DB/无更新源可并存 | §1.8 |
| TIME-01 / TIME-02 | 相对更新时间桶 + 双粒度自动刷新（working 秒级，其余分钟级） | §1.3 |
| STAT-01 / STAT-02 / STAT-03 | 五态+idle 状态标记、优先级裁决纯函数、语义 token 图标配色 | §1.3 |
| NAV-01 | Add folder 注册成功后自动展开并打开最近/新建会话（纯状态机 + attempt 防陈旧 + 10s 超时） | §1.4 |
| COLL-01 / COLL-02 | 旧 v2.1 每行默认 5 条 + Show more/less + `workspace-sidebar-ui.v1` 持久化展开 | §1.4（已在 v2.2 被水位线替换，旧层删除） |
| MENT-01 / MENT-02 | composer chip 与已发消息 @ 文件引用 basename/最短区分后缀，title 全路径，wire/正文不变 | §1.6 |
| COLL-03 / COLL-04 / COLL-05 | 水位 +5/剩余≤5 全展开/无 Show less；注意力自动抬升（未读不抬）；折叠重置与内存态不持久化 | §1.5 |
| FOLD-01 / FOLD-02 | 行展开/折叠跨重启持久化；未操作行默认折叠，新登记行自动展开并持久化 | §1.7 |

**明确延期 / 排除项**（未实现，不要误认为本分支已完成）：`UIX-02` 真分页（首屏限制 50 条）；`UIX-03` 行级中间操作（归档会话、文件数等）；`STY-01` `@opencode/ui/activity-ring` 颜色图层修复（本分支用内联色）；`STAT-04` "Working {{duration}}" 等待时长标签/悬停/进度环；消息级撤销+复制入口（上游 App 已存在，故不重复实现）；dsh 基础设施 fork；全局 workspace 同名消歧；`@` wire/正文格式变更；会话水位持久化；恢复 `workspace-sidebar-ui.v1`/`revealed`；整条侧栏收起/展开；TUI/core/server 改动。

### 3.2 验证记录

| 里程碑 / 任务 | 结果 | 关键验证 |
|---|---|---|
| v2.0 Phase 01 registry model | passed | 36 tests；`registry.test.ts` 归一等值/重复登记复用/移除恢复/默认标题/持久化 shape；UAT 4/4 |
| v2.0 Phase 02 sidebar render | passed（UAT 12/12） | 80 tests；UAT 覆盖只显示登记行、双 clone 两行、子目录不算、无 Ungrouped、重命名不碰 project/git、移除只 mask、不可用态、拖拽顺序、重启保持、REG-04 校准；发现并修 Web 平台误判（`62fb6cbabb`）、服务端拼写归一（`bdc8015f93`） |
| v2.0 Phase 03 seams & package | UAT/产物记录 pass（roadmap 标注归档未正式验收） | `fork`/`projects` 渠道 build+pack 产出安装包、无 `app-update.yml`、构建期 CLI 版本校验、注册文件镜像 CLI；见 `03-SUMMARY.md`、`03-UAT.md`、`03-VERIFICATION.md` |
| v2.1 Phase 04 row status/time | passed | 25 个纯函数用例；人工视觉项记录为随日常使用确认 |
| v2.1 Phase 05 add-open/collapse | passed | add-open 纯状态机测试；133 单测全绿；review 抓出 failed 可重入 BLOCKER 并修复 |
| v2.1 milestone audit | passed 8/8 | 审计 `.planning/milestones/v2.1-MILESTONE-AUDIT.md` |
| v2.2 Phase 06 @ 短路径 | passed（人工 UAT 通过） | `mention-label.test.ts`、composer/dom 测试、session-ui 628 pass、app composer 264 pass；review 修复 CR-01/WR-01/IN-01 |
| v2.2 Phase 07 水位线 | passed（人工 UAT 通过） | 9+8 水位/注意力表测试；最终模块 146 tests；三条用户修正落地；负门确认 `ui-state`/`workspace-sidebar-ui` 零命中 |
| v2.2 milestone audit | passed 5/5 | 集成 11/11、E2E 6/6；`.planning/v2.2-MILESTONE-AUDIT.md` |
| v2.3 Phase 08 fold persistence | passed 2/2（7/7 must-haves） | 模块 148 pass；`home.spec.ts` 真实 reload e2e 1 pass；旧文档/脏表恢复单测 |
| Quick `261130-onz` 行活动刷新 | passed | workspace-sidebar 149 pass；新增活动事件回归（enqueue 刷新一次、shutdown 中断不刷新、succeeded 刷新一次） |
| Quick `20261118-queue-slow-class` | passed | 21 pass；RED 3 个慢分类失败→实现后全绿 |
| Client alias 修复 | 已验证 | Web 端到端复现→修复→复验；`packages/client` 259 pass / 0 fail；详见 `.planning/debug/add-local-folder-draft-hang.md` |
| check-greys / 打包脚本等 | 通过各自 lint/typecheck/单测 | 见对应提交与 `docs/designs/build-desktop.md` |

**已知残留/约束（重新实现时应决定是否保留）**

- 会话列表每行首屏最多 50 条，无真正 cursor 分页（UIX-02 延期）。
- 行级操作仅新建/重命名/删除/导出等既有会话菜单；归档会话、文件数等 UIX-03 延期。
- ROW-06 历史说明：v2.0 UAT 曾发现 `session.created` 等实时订阅未生效，产品决定暂接受“首屏取全、不承诺实时刷新”；quick `261130-onz` 后续补充了入队/执行结束的活动事件刷新（`112657e190`）。`session.moved` 事件仍不处理，会话被移动到其它目录后需刷新/重载行才一致。可用性探测当前对任意 `file.list` 失败都标为 `unavailable`（review WR-02 的已知权衡/残留），网络/鉴权临时失败也会显示 Folder unavailable。
- `@` 短路径只做同 draft/同消息内消歧，不做全局同名消歧。
- 行折叠状态持久化后，桌面端异步 IPC 水合路径未有桌面 e2e，仅有 Web reload e2e。
- `workspace-registry` 客户端无 `fs`，符号链接/8.3 别名/大小写不敏感文件系统可能产生重复登记。
- 其他无 alias 的 location 资源（`command`、`integration`、`mcpServer`、`reference`、`shell`、`usageLimits`、`config`、`websearch`）存在同类潜在拼写风险，之前未动；`location.syncInfo` 的 `info` 也只发布 canonical key。
- 文件夹选择器允许登记不存在路径；旧 UI 中以 `Folder unavailable` 呈现。
- 旧 `docs/designs/build-desktop.md` 记录的环境坑（符号链接导致 `custom-elements.d.ts` 文本化、`pack` 先清空 `dist/`、Electron 镜像超时）仅对旧构建链有效，新 `dev` 需重新验证。

---

## 4. GSD / gstack 记录索引

### 4.1 GSD（`.planning/`，全部随旧分支保存）

- 项目总览：`.planning/PROJECT.md`、`.planning/REQUIREMENTS.md`、`.planning/ROADMAP.md`、`.planning/MILESTONES.md`、`.planning/RETROSPECTIVE.md`、`.planning/STATE.md`、`.planning/WINDOWS.md`。
- 归档里程碑：
  - `milestones/v1.0-phases/01-row-source-convergence/`、`02-checkout/`：早期「会话派生行/checkout 归属」模型，已被 `docs/designs/workspace-registry-sidebar.md` 决定**废弃**；保留历史与失败/经验记录。注意：v1.0 的实现代码并未带入本分支（本分支仅通过 `27e21b0e1d` carry 了 planning 文档与设计文档），因此 `SYNC-02` 在当前 diff 中体现为这些旧模型文件/改动不存在。
  - `milestones/v2.0-phases/01-registry-model/`、`02-sidebar-render/`、`03-seams-and-package/`：registry 模型、侧栏数据/渲染、接缝与打包；含 PLAN/SUMMARY/REVIEW/SECURITY/UAT/VERIFICATION。
  - `milestones/v2.1-phases/04-session-row-status-time/`、`05-add-open-and-collapse/`。
  - `milestones/v2.2-phases/06-composer/`、`07-watermark/`、`milestones/v2.2-quick/261114-lht-.../`。
  - `phases/08-fold-persistence/`（当前 v2.3）。
  - 审计：`milestones/v2.1-MILESTONE-AUDIT.md`、`v2.2-MILESTONE-AUDIT.md`、`v2.3-MILESTONE-AUDIT.md`。
  - 旧 v1.0/v2.0 归档与 `milestones/v2.2-*` 中的 REQUIREMENTS/ROADMAP 保留完整行为条目。
- Quick/Debug：
  - `.planning/quick/20261118-queue-slow-class/`（请求队列慢分类）；
  - `.planning/quick/261130-onz-workspace-sidebar-session-rows-refresh-o/`（行活动刷新）；
  - `.planning/debug/add-local-folder-draft-hang.md`（add-folder 挂起完整证据链与三次误判纠正）；
  - `.planning/todos/completed/add-open-draft-hang.md`（解决记录与遗留项）；
  - 根目录 `debug-file-picker-popup.md`（复现脚本误触发文件选择器的排查记录）。
- 旧代码架构快照：`.planning/codebase/{ARCHITECTURE,STRUCTURE,STACK,CONVENTIONS,TESTING,INTEGRATIONS,CONCERNS}.md`，映射于 2026-11-12 旧 `packages/app`，仅作历史参考。
- GSD 配置：`.planning/config.json`（`commit_docs: true`，评审/安全/验证开关等）。

### 4.2 gstack / 设计文档（仓库内可见记录）

- `docs/designs/project-grouped-sessions-sidebar.md`：**Generated by `/office-hours` 2026-11-03**（gstack，Mode: Builder，Status: APPROVED），配套线框图 `docs/designs/projects-sidebar-wireframe.png`。记录最初「Projects 第四模式 → 项目分组会话侧栏」的探索、方案 A/B/C 对比、GUI 插件 spike 失败结论、已知取舍、接缝清单与成功标准。后续 v2.0 设计已改为「显式 workspace registry」模型，本文档仅作需求来源/历史参考。
- `docs/designs/workspace-registry-sidebar.md`：当前功能的权威设计规格（路径归一、DSH 语义对照、持久化/事件方案、接缝预算、打包隔离、验证计划、风险清单、上游同步演练）。
- `docs/designs/build-desktop.md`、`docs/packaging.md`、`.opencode/skills/opencode-packaging/SKILL.md`、`.opencode/skills/upstream-sync/SKILL.md`：打包/同步操作记录（针对旧架构及 fork 渠道）。
- 本机 `~/.gstack` 未找到本仓库的 gstack 项目记录（仅有其他项目目录）；GSD 细节主要在 `.planning/`。其余 gstack 结论若存在，以上述设计文档中的 `Generated by /office-hours` 与评审/验证记录为准。

---

## 5. 从最新 `dev` 新分支的迁移步骤（建议）

1. **保留旧分支**
   - `workspace-registry` 已推送在 `origin/workspace-registry`；建议在旧 HEAD 打备份 tag（如 `workspace-registry-archive-20261216`）。
   - 确认未跟踪文件 `script/package-desktop.ts` 是否需要保留/提交（当前 `package.json` 尚无 `package:desktop` script；它把多平台打包的坑和验证收进一条命令，见文件头注释，属于待决定的本地增强工具，不要误删）。
2. **新建分支**
   - 从最新 `origin/dev` 开新分支（短名、连字符，例如 `workspace-sidebar-v2` / `workspace-sidebar-v3`，遵循仓库分支命名规则）。
   - 不要 merge 旧分支，不要 rebase 旧 150 个提交；不要把旧 `.planning/` 整体带过去。需要查阅旧文档/旧代码时用 `git show workspace-registry:<path>`，或给旧分支开一个独立 worktree 目录直接浏览。
3. **先确认新架构对应能力**
   - 在新 `dev` 中排查是否已有等价/更成熟的能力：workspace/项目侧栏、会话行状态/时间、会话折叠、持久化层、Rune 桌面会话 UI、composer @ mention 渲染、请求队列、桌面打包渠道配置、client location 缓存。
   - 记录旧概念到新模块的落点映射（本节的映射待新分支第一步补充）。
4. **优先移植独立小修复**（先逐项验证是否仍需）
   - `packages/client/src/solid/data.ts` 的 `agent`/`vcs` alias 与 canonical→requested 注册表（若新 `dev` 仍有 locationResource 同类结构）；
   - `script/check-greys.ts` Windows glob 分隔符归一；
   - `.gitignore` 的 `.bun-cache`；
   - 其他 `packages/` 以外的文档/skills 仅在确认仍适用时保留。
5. **在新 UI 上按功能切片重新实现**（每片单独验证/提交）
   - 切片 A：Registry 模型 + 路径归一 + 持久化文档（纯逻辑与表驱动测试可直接参考 `registry.ts`/`registry.test.ts` 语义）；
   - 切片 B：行会话投影/事件刷新/可用性探测（参考 `sessions.ts` 语义，按新架构 API 重写）；
   - 切片 C：侧栏 UI（行、空态、重命名/移除、不可用、拖拽排序、滚动恢复、活动监听）与第四模式/默认模式入口；
   - 切片 D：会话行状态/相对时间/双粒度时钟；
   - 切片 E：Add folder 自动展开+打开状态机；
   - 切片 F：会话水位线（基线 5/+5/≤5 全展开/无 Show less/注意力只升不降/折叠重置/内存态）；
   - 切片 G：@ 引用短路径（纯函数 `mentionLabels` 可优先移植；再改新 composer 与消息渲染/复制/光标）；
   - 切片 H：行折叠持久化（并入 registry 文档，旧文档/脏表容错）；
   - 切片 I（如仍需）：桌面渠道/打包隔离（按新 Rune 构建链重新设计，不要照搬旧 `packages/desktop` 路径）。
6. **验收基线**
   - 用旧阶段 UAT/VERIFICATION 中的可观察行为作为验收对照（尤其是 v2.0 02-UAT 12 项、v2.1/v2.2 的 status/time、add-open、watermark、@ mention、v2.3 fold reload）。
   - 行为规格与历史评审决定记录在旧 `.planning/`；如新分支引入新决定，另写新规划文档，不要改写旧分支归档。

---

## 6. 关键提交速查

- Registry / sidebar core：`147e80e408`、`0a1a08a7dc`、`281ba0a770`、`77266b8e7e`、`84065d5195`、`a7a09dffcf`、`957cebe4ab`、`79f153ea71`、`6a573beb00`、`c5ac7d413a`、`65c34fd9b9`、`69b89d6681`、`07928e4c97`、`62fb6cbabb`、`7182db88a3`、`bdc8015f93`。
- 第四模式 / 渠道：`92eaa5ae9e`、`e5513f38c2`、`38275f199b`。
- Session row：`652068b7a7`、`1ccdc13928`、`c5085ab689`、`f81607ccda`。
- Add-open / 旧折叠：`3b51b3c279`、`2e432cf6f3`、`cf231a7471`、`689ecfa745`。
- @ 短路径：`10088e4480`、`83509dfd20`、`2cbc218ac7`、`64c0d42438`、`90978532dc`、`a067c8acf9`、`75a6d2f749`、`0e7e8a69db`、`aaa9fbf5ef`、`4bc47d75c6`。
- 水位线：`a09fca9c7c`、`6b4706b241`、`a69878cf17`、`fff6fd484b`、`e5137f36aa`、`fb76d54715`、`204f1b1490`、`7162220722`、`bb0c65671b`、`adb828a864`、`6f8627c257`、`ff1b92d019`。
- 折叠持久化：`a2bede4347`。
- 活动刷新：`112657e190`。
- Client alias：`40c930a6c7`。
- Queue slow：`e9bb437559`、`a3f18c8d5f`。
- 打包/桌面：`349211ff0e`、`2b65f5e5d2`、`a6c01760a7`、`41f3254010`、`e61ec7b98c`。
- 维护：`d3b9b8cbae`、`617794e3b2`、`54892bebfb`、`1d397edc9a`、`46de3df606`。

---

## 7. 文件与未跟踪项备注

- 当前工作区未跟踪项：本文档目录 `.planning/handoff/`（需后续提交到旧分支）与 `script/package-desktop.ts`。
  - `script/package-desktop.ts` 头部注释说明默认 `bun run package:desktop` 使用 `projects` 渠道构建当前平台安装包（Windows x64 NSIS / macOS arm64 DMG），并内置 preflight（Bun 版本、host/target 检查、Electron 镜像、Electron 运行时准备）、CLI/桌面构建、打包、产物断言等完整流程；
  - 支持 `--channel dev|beta|prod|projects|test`、`--target`、`--cli-only`、`--no-mirror`、`--skip-verify`、`--dry-run`、`--allow-bun-mismatch`；
  - 未在 `package.json` 声明 script，也未提交；若新 `dev` 仍需旧式打包流程，先评估它依赖的旧 `packages/cli`/`packages/desktop` script 是否还存在，再决定保留或按新架构改写。
- `packages/app/repro.debug.ts`：旧分支已提交的 Playwright CDP 复现脚本（依赖旧桌面/自动操作文件选择器），仅调试证据，不属于产品功能。
- `.planning/` 中 v1.0 的旧文档（row source convergence、checkout 归属）与 `docs/designs/project-grouped-sessions-sidebar.md` 的旧方案已被 v2.0 registry 模型取代，保留用于理解历史决策，不要据此复活旧数据模型。
