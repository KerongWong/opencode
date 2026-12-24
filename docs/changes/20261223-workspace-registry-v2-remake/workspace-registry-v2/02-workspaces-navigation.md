# 阶段 2：Workspaces 导航与侧栏

**状态：实现完成，live 验收待补**  
**依赖：阶段 1**  
**行为来源：** [`../workspace-registry-v2.md`](../workspace-registry-v2.md) 第 3.1 节的行来源与可见性、重命名、移除与恢复、排序与滚动、目录不可用、交互细节，以及第 3.2 节；推荐切片二。

## 目标

新增独立 `Workspaces` / `Registry` 导航模式，以阶段 1 的 Registry 为唯一行来源，完成不依赖会话投影的侧栏结构和交互，同时保持官方 `Tabs` / `Sessions` 模式不变。

## 范围

- 在 General › Preferences 的现有 `navigation.mode` 中新增 `"registry"`（卡片显示 Workspaces）及预览和序列化支持，几何布局复用 Vertical。
- 旧 `appearance.tabLayout: "projects"` 与 `general.sidebarOrganize: "projects"` 只在运行期读取迁移和原生导入时映射到 `navigation.mode: "registry"`，不恢复为另一套可写开关。
- 仅显示未移除的登记行，按 `order` 排序；不提供 `Ungrouped` 等兜底分组。
- 空登记表只显示空提示和 `Add local folder`，不自动登记工作区。
- 系统目录选择器与登记流程接入阶段 1；允许登记当前不存在的路径。
- 行头菜单支持重命名和移除，覆盖指针、右键和 `Shift+F10`。
- 重命名对话框 trim 后为空时禁用 Save；移除前确认，危险按钮执行且默认焦点为 Cancel。
- 移除只隐藏 Registry 行，不删除目录、记录或会话；重新登记恢复原行。（仅首次有效移除存在的可见记录时写入 `removedAt` 并清理自身 `expanded` key；重复移除、不可登记路径或无匹配记录全部完全 no-op，见 [阶段 1 决策：移除 no-op 与孤立 expanded key](01-decision-remove-noop-expanded.md)）
- 拖拽更新可见行顺序；交互控件不触发拖拽；已移除记录不占可见位置。
- 按 server 恢复和保存 `scrollTop`，滚动写入按动画帧合并且不覆盖用户已发生的滚动。
- 每次全量加载/重连通过只读 `file.list` 探测目录可用性；事件刷新不额外探测。
- 不可用目录保留行并显示 `Folder unavailable`，禁止展开但保留菜单、拖拽、重命名和移除。
- server 切换重建对应 Registry 实例，避免跨 server 数据串用。

## 非目标

- 不实现行内会话列表、状态/时间和水位线。
- 不实现添加后的自动展开/自动打开（阶段 4）。
- 不修改官方项目活跃时间排序、`usedProjectIDs`、`closedProjectIDs` 或项目重命名语义。
- 不自动跟随目录改名，不从 git worktree 或历史会话生成行。
- 不实现 `projects` / `test` 渠道身份或渠道默认导航策略；这些与 Rune 打包链一起在阶段 8 评估，不能只改一个默认枚举就宣称支持渠道。

## 完成标准与验收

- Registry 模式可与官方模式来回切换，官方模式现有行为无变化。
- 未登记目录即使存在历史会话也不出现；两个本地 clone 可登记为两行。
- 重命名重启后保持且不写服务端 `project.name` / `project.icon`。
- 移除后行消失，重新登记恢复原标题和原顺序；会话仍能从其它入口访问。
- 拖拽顺序和滚动位置重启保持。
- 目录缺失显示不可用，不自动改路径或静默消失。
- 使用构建及 fixture/story/live 完成上述验收，不新增桌面自动化测试。

## 验证记录

- `cargo build -p opencode-feature-settings -p opencode-storage`：通过。`构建/检查证据`。
- `cargo build -p opencode-desktop`：通过。`构建/检查证据`。
- `pwsh scripts/web.ps1 -Check`：通过，`web clock` 通过。`构建/检查证据`。
- `bun scripts/guardrails/arch-check.mjs`：通过。`构建/检查证据`。
- 真实生产 Story（`模型/Story 证据`，使用 fixture 内存态，不升级为真实宿主持久化证明）：
  - 空登记表只显示空提示和 `Add local folder`；两个 clone 显示为两行；移除后重新登记恢复。
  - Registry → Sessions → Tabs → Registry 可往返，未复用官方 Session 行。
  - 指针菜单和 Shift+F10 均打开同一 Rename/Delete 菜单；行焦点问题已修复。
  - Rename 的空白 Save 禁用，有效新标题可保存。
  - Remove 默认焦点为 Cancel；Cancel 保留两行，危险确认才隐藏目标行。
  - 真实拖拽将 Clone A 排到 Clone B 后，顺序写回 Registry。
  - 长列表恢复保存的滚动位置；不可用目录显示 `Folder unavailable` 且菜单仍可用。

既有构建/检查与生产 Story 记录保持原证据等级，不升级为真实宿主重启或持久化证明；真实宿主证据见 [真实宿主持久化基线记录](01-live-persistence-baseline.md)。

## 立即前置关口

真实 native SQLite、Web localStorage、server scope 隔离与无变化不写是继续阶段 3 或新增 Registry UI 前的立即前置关口；观察规范、检查 SQL/localStorage 键与人工验收观察表见 [真实宿主持久化基线记录](01-live-persistence-baseline.md)。本阶段不新增折叠或维护 UI。

原「待 live 验收」整理为 5 项立即关口：

1. **Native 全流程重启：** 登记两个目录并重复登记一次，执行本地重命名、移除后重新登记、拖拽排序与滚动；完全退出重启后标题、原顺序/恢复顺序、排序结果、滚动位置保持且无重复记录。
2. **Web 全流程恢复：** 执行同一组操作后重载/重开页面，从 localStorage 恢复 `workspace-registry.v1` 文档与界面状态。
3. **Server 隔离：** 两个真实 server scope 使用与 `local` 不同的第二个非本地 server（不能用两个 local 侧车）；切换后各 scope 只读写自身文档，记录/标题/顺序/滚动位置互不共享，切回后各自恢复。
4. **真实按变化写入：** 重复登记可见目录、空或未变化的重命名、未改变顺序的拖拽、未改变值的滚动提交均不产生真实存储写入；观察真实存储文档。
5. **既有 `expanded` 与孤立 key 后置入口：** `expanded` 的真实折叠写入、折叠删除、移除清理、跨 server 隔离及孤立 key 组合留给阶段 5 首个真实折叠写入入口；本阶段不新增折叠或维护 UI。

其余待 live 验收项：

- 原生系统目录选择器和远端目录选择器的实际交互。
- 真实 `file.list` 的目录缺失、空目录可用和断线重连探测。

既有 guardrails 说明：完整 guardrails 的 `tables-check` 只扫描已跟踪文件，新增 story 未 stage 时仍会误报；`private-strings` 的 2 项仍来自用户已有 `out/` 构建产物。
