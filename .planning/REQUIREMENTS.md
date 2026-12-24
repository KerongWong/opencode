# Requirements: Workspace Registry v2

**Defined:** 2026-12-24
**Core Value:** 显式 Registry 登记表在真实 native（SQLite）与 Web（localStorage）宿主中可靠持久、按 server scope 隔离，并且不干扰官方项目状态。

## v1 Requirements

Requirements for the current milestone. Each maps to exactly one roadmap phase.

### Registry 核心边界与持久化 (REG)

- [x] **REG-01**: Registry 数据模型与纯变更逻辑保留在独立 `opencode-feature-workspace-registry` 边界内，经薄 host adapter、`ServerScope` 与 `StoragePort` 接入；不修改官方项目状态机
- [x] **REG-02**: 只有对存在的可见记录执行首次有效移除时，才设置 `removedAt`、清理该目录的 `expanded` key、报告 changed 并写入；重复移除已移除记录、不可登记路径（空/纯空白/相对路径）和无匹配记录（即使存在孤立 `expanded` key）全部完全 no-op，不修改时间戳或 key、不返回 changed、不写存储
- [x] **REG-03**: 阶段 1、阶段 2 文档与任务索引的状态准确区分模型/Story 证据、构建/检查证据与真实宿主证据，并把 no-op 语义决策记录到独立阶段决策记录
- [x] **REG-04**: 通过真实 native 桌面宿主使用现有阶段 2 入口（Add local folder、重命名、移除/重新登记、拖拽排序、滚动）完成操作后完全退出并重启，标题、原顺序/恢复顺序、排序结果与滚动位置保持且不出现重复记录
- [x] **REG-05**: 通过真实 Web 宿主执行同一组操作并重载/重开页面，`workspace-registry.v1` 文档与界面状态从 localStorage 恢复
- [x] **REG-06**: 在两个真实 server scope 下分别执行阶段 2 写入并来回切换，各 scope 只读写自己的 Registry 文档，记录/标题/顺序/滚动位置互不共享，切回后各自恢复
- [x] **REG-07**: 在真实宿主上执行无变化操作（重复登记可见目录、空或未变化重命名、未改变顺序的拖拽、未改变值的滚动提交）确认不产生真实存储写入

### 会话投影、事件与行状态 (PROJ)

- [ ] **PROJ-01**: 每个可见 Registry 行按归一目录精确查询 `session.list({ directory, limit: 50, parentID: null, order: "desc", archived: false })`，不含子目录会话；无会话的行仍保留并显示空态，首屏最多 50 条且不新增 cursor 分页
- [ ] **PROJ-02**: 非空会话响应使用同一目录 key 的服务端 `location.directory` 拼写校准本地显示；空响应回退本地归一；不跨行串用，旧记录首次非空加载可自愈
- [ ] **PROJ-03**: `session.created` 按 `location.directory` 匹配可见行；归档/恢复/删除/重命名通过内存 `sessionID → rowKey` 映射只刷新相关行；未命中事件忽略且不做全局重扫；`session.deleted` 先移除行内会话再刷新，避免失败响应复活已删除项
- [ ] **PROJ-04**: 活动事件（`session.inbox.enqueued`、`session.execution.succeeded`、`session.execution.failed`、`session.execution.interrupted`，忽略 `reason === "shutdown"`）触发所在行刷新并按微任务合并、单行单飞；重连整表加载；展开尚无数据的可用行时懒加载且不阻塞渲染
- [ ] **PROJ-05**: 会话行状态集合与优先级为 `failed > approval > input > working > unread > idle`，按基线显示对应图标、语义颜色与 sr-only 文案；相对时间按 `now` / `Nm` / `Nh` / `Nd` 分桶，覆盖 59/60、3599/3600、86399/86400 边界并钳制未来时间
- [ ] **PROJ-06**: 常驻分钟级时钟，仅当至少一个可见行处于 `working` 时启用秒级时钟，无 `working` 行时停止；点击会话以预览 tab 打开并保留现有预览升级行为，既有行菜单/重命名/删除/导出/Toast 行为不回归

### 添加目录后自动打开 (ADD)

- [ ] **ADD-01**: 实现纯状态机 `transitionAddOpen`，状态为 `idle`、`awaiting`、`opening`、`failed`，事件覆盖 `registered`、`sessions.ready`、`watch.timed-out`、`opened`、`open.failed`、`disposed`；每次 Add 递增 attempt 使先前异步结果失效
- [ ] **ADD-02**: 登记成功后 driver 自动展开该行并等待行数据就绪：有会话则打开最近会话，无会话则新建并打开草稿
- [ ] **ADD-03**: 10 秒超时与打开失败静默进入 `failed`，不弹错、不阻塞下一次 Add；`disposed` 清理观察与等待资源，之后无陈旧副作用

### 水位线与折叠持久化 (WATER)

- [ ] **WATER-01**: 会话列表默认 5 条，底部 `Show N more` 每次点击增加 5；剩余隐藏数 `<= 5` 时一次显示全部并隐藏按钮；`total <= 5` 不折叠；不提供 `Show less`，收起只通过折叠工作区行
- [ ] **WATER-02**: `working`、`approval`、`input` 或当前 active 会话位于首 50 条内时，把需求水位抬升到 `index + 1`；`unread`、`failed`、`idle` 不抬升；基线为 `max(5, required)`，运行期只升不降，稳态零写入；注意力需求从整行已加载会话数据派生，不依赖已挂载行回调
- [ ] **WATER-03**: 折叠行时水位重置为 `max(5, 注意力要求)` 且不会被立即顶回；水位为内存态不持久化，刷新/重载/重启回基线
- [ ] **WATER-04**: 删除组件私有展开状态，所有展开/折叠与 Add 后自动展开使用 Registry store 的 `expanded` 映射；`open = expanded && !unavailable` 唯一驱动 `aria-expanded`、chevron 与内容显示；折叠写入 `false` 时删除对应 key；新登记行自动展开并持久化；同一 persisted 实例多 store 按顺序水合避免首帧闪烁
- [ ] **WATER-05**: `expanded` 首个真实写入入口接入时完成真实宿主验收：展开写入、折叠删除 key、移除清理、跨 server 隔离；存在孤立 key 时对已移除、不可登记、无匹配记录的移除完全 no-op 且不写
- [ ] **WATER-06**: `expanded` 逐条容错：单个非法值只丢弃该项并保留合法兄弟；整体损坏只回退 `expanded = {}`，不丢 `entries` / `scrollTop`；旧文档缺字段使用安全默认值且保留既有数据

### `@` 引用短路径 (MENT)

- [ ] **MENT-01**: 实现 `mentionLabels(paths)` 纯函数：basename 在同一作用域唯一时返回 basename，同名时逐级扩大到最短可区分后缀；处理多级同名链、混合分隔符、尾分隔符与根路径，不折叠大小写，不做全局 workspace 消歧
- [ ] **MENT-02**: 已发送消息的 file segment 显示短标签，`title` 与 `data-path` 保留完整路径；file 片段身份来自原 mention 完整路径；agent/link、正文与 wire 分支保持不变；查不到标签时回退原文
- [ ] **MENT-03**: 复制包含 file mention 的消息选区时原子恢复完整 `@path`，即使选区从短标签中间开始或结束；session reference 逻辑保持不变
- [ ] **MENT-04**: Composer file pill 显示 `@` + 短标签且 `title` 为完整路径；消歧作用域为当前 draft 的非附件 file parts；解析、序列化、part 匹配、长度计算与光标偏移均使用完整路径语义
- [ ] **MENT-05**: 原生 undo 按 stored part → `dataset.path` → label text 顺序恢复，避免短标签进入内容或破坏 offsets；composer 复制将选区内 file/reference pill 恢复为完整路径，无命中时使用浏览器默认行为且仅处理编辑器内选区

### 独立客户端修复 (CLIENT)

- [ ] **CLIENT-01**: 在 `packages/client` 的 location 资源中补齐 canonical → requested alias 注册表，为 `agent` / `vcs` 启用 alias，使客户端与服务端路径拼写分叉时仍能解析资源；未启用 alias 的资源行为与公开接口保持不变
- [ ] **CLIENT-02**: 保留并适配回归测试，覆盖 canonical/requested 双向场景，包括 Add-folder 自动打开草稿后 agent 可解析、分支可显示、提交不被 `agentMissing` 永久阻塞
- [ ] **CLIENT-03**: 根 `.gitignore` 补充 `.bun-cache` 忽略；`script/check-greys.ts` 的路径归一保持现状不重复迁移

### 独立渠道与打包 (PKG)

- [ ] **PKG-01**: 在确认仍需要独立安装包后，以新 Rune 打包链为前提定义 `projects`（`OpenCode Projects` / `ai.opencode.desktop.projects` / `opencode-projects`）与 `test`（`OpenCode Test` / `ai.opencode.desktop.test`）渠道身份，无自动更新源；默认渠道未设置或无法识别时选择 `projects`
- [ ] **PKG-02**: CLI 编译期按 channel 派生注册文件、端口与数据库，捆绑 CLI 使用同一 channel 构建；构建期校验实际 CLI 版本与预期一致，服务探测遵循同一命名规则
- [ ] **PKG-03**: 无 publish 配置时不生成更新配置；图标、安装器、协议注册与包产物使用当前渠道身份；验证 Registry 重命名不写 `project` 表 `name` / `icon`
- [ ] **PKG-04**: 在新 Rune 打包链支持的平台完成构建与安装/启动人工验收；若阶段 8 未获确认或新链接尚不支持，明确标记未实施/未验证，不以旧 Electron 结果替代

## v2 Requirements

Deferred to future release. Tracked but not in current roadmap.

### 迁移与后续评估

- **MIGR-01**: 如需把旧 Electron `workspace-registry.v1` 数据导入新 Rune 存储，另行设计并实现迁移路径
- **QUEU-01**: 评估新 Rune 架构是否存在 request slow queue 等价需求（旧 `request-queue-machine.ts` 不直接移植）
- **ALIA-01**: 评估是否把 client location alias 扩展到 `command`、`integration`、`mcpServer`、`reference`、`shell`、`usageLimits`、`config`、`websearch` 等其它资源（需单独需求确认）

## Out of Scope

Explicitly excluded. Documented to prevent scope creep.

| Feature | Reason |
|---------|--------|
| 从会话历史或 git worktree 推导行 | 原文第 3.10 节明确排除；行只来自显式 Registry |
| `Ungrouped` / 其它兜底分组 | 原文明确排除 |
| 子目录会话归入父行 | 按归一目录精确等值过滤 |
| 自动跟随目录改名 | 仅标记 `Folder unavailable`，不自动改路径 |
| 冷启动自动打开最近会话 | 明确排除；仅添加目录后自动打开 |
| 全局 workspace 同名消歧 | 只在同一 draft/消息内消歧 |
| `@` wire/正文格式变更 | 提交/正文/wire 必须保持完整 `@path` |
| 会话水位持久化 | 水位为内存态 |
| 恢复 `workspace-sidebar-ui.v1` / `revealed` / 整条侧栏收起展开 | 已废弃 |
| 游标分页、行级中间操作、`Working {{duration}}`、进度环 | 明确延期/排除 |
| 迁移旧 app / session-ui / 旧 Electron 实现 | 新架构不以旧代码为依据 |
| 向 `packages/desktop` 添加自动化测试 | `packages/desktop/AGENTS.md` 禁止 |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| REG-01 | Phase 1 | Complete |
| REG-02 | Phase 1 | Complete |
| REG-03 | Phase 1 | Complete |
| REG-04 | Phase 1 | Complete |
| REG-05 | Phase 1 | Complete |
| REG-06 | Phase 1 | Complete |
| REG-07 | Phase 1 | Complete |
| PROJ-01 | Phase 2 | Pending |
| PROJ-02 | Phase 2 | Pending |
| PROJ-03 | Phase 2 | Pending |
| PROJ-04 | Phase 2 | Pending |
| PROJ-05 | Phase 2 | Pending |
| PROJ-06 | Phase 2 | Pending |
| ADD-01 | Phase 3 | Pending |
| ADD-02 | Phase 3 | Pending |
| ADD-03 | Phase 3 | Pending |
| WATER-01 | Phase 4 | Pending |
| WATER-02 | Phase 4 | Pending |
| WATER-03 | Phase 4 | Pending |
| WATER-04 | Phase 4 | Pending |
| WATER-05 | Phase 4 | Pending |
| WATER-06 | Phase 4 | Pending |
| MENT-01 | Phase 5 | Pending |
| MENT-02 | Phase 5 | Pending |
| MENT-03 | Phase 5 | Pending |
| MENT-04 | Phase 5 | Pending |
| MENT-05 | Phase 5 | Pending |
| CLIENT-01 | Phase 6 | Pending |
| CLIENT-02 | Phase 6 | Pending |
| CLIENT-03 | Phase 6 | Pending |
| PKG-01 | Phase 7 | Pending |
| PKG-02 | Phase 7 | Pending |
| PKG-03 | Phase 7 | Pending |
| PKG-04 | Phase 7 | Pending |

**Coverage:**
- v1 requirements: 34 total
- Mapped to phases: 34
- Unmapped: 0 ✓

---
*Requirements defined: 2026-12-24*
*Last updated: 2026-12-24 after initial definition*
