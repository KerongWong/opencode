# 阶段 1 真实宿主持久化基线记录

**证据等级：真实宿主证据（待人工验收填写）**  
**用途：** 关闭阶段 2 的 `立即前置关口`：在继续阶段 3 或新增 Registry UI 之前，使用现有阶段 2 侧栏入口取得真实 native 桌面宿主（SQLite）重启、真实 Web 宿主（localStorage）重载、真实 server scope 隔离与真实宿主无变化不写存储的基线证据。

**证据等级声明：** 本记录只承载 `真实宿主证据`。本记录不升级既有 `模型/Story 证据`（`Workspaces/Registry` Story 的 fixture 内存态输出）与 `构建/检查证据`（`cargo build`、`cargo clippy`、`pwsh scripts/web.ps1 -Check`、guardrails、无头 Story 运行记录）的等级，也不得用它们填充本记录的观察表。本记录不修改原行为基线 [`../workspace-registry-v2.md`](../workspace-registry-v2.md)。

## 验证环境与检查规范

### 隔离环境（RUNE_DIRS_ROOT）

- 真实宿主验收优先使用隔离的 `RUNE_DIRS_ROOT` scratch 根启动；scratch 根与登记的测试目录必须位于用户个人 profile 之外的中性路径，例如 `D:\rune-verify\scratch` 与 `D:\rune-verify\folder-a`、`D:\rune-verify\folder-b`。
- 禁止使用 `C:\Users\<name>`、`%USERPROFILE%` 或任何含用户名的路径作为 scratch 根或登记目录；避免触碰用户真实应用数据，不改写或删除用户已有文件。验收结束后的清理仅限该隔离 scratch 根。
- debug 构建的默认数据目录名为 `rune-opencode.debug`；设置 `RUNE_DIRS_ROOT` 后以实际 `dirs::data()` 解析结果为准。记录数据库路径时只写相对于 `RUNE_DIRS_ROOT` 的路径（如 `<RUNE_DIRS_ROOT>/data/opencode.sqlite`），或脱敏 profile 前缀；不得写入个人绝对路径、用户名、hostname、真实 session ID 或凭据。
- native 数据库为 `<data>/opencode.sqlite`。

### Native SQLite 存储检查

- `state` 表结构：`state(name TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL, updated_at INTEGER NOT NULL, PRIMARY KEY (name, key)) WITHOUT ROWID`。
- Registry 命名空间为 `name='opencode.global.dat'`；`opencode-feature-workspace-registry` 的 `lib.rs::storage_key` 决定 scope key 规则：
  - local scope（`ServerScope::LOCAL = "local"`）：`key='workspace-registry.v1'`；
  - 远端 scope：`key='<scope>' || char(0) || 'workspace-registry.v1'`，分隔符为 `SCOPE_SEPARATOR`（`\u{0}`，即 NUL 字节）；该规则对应 `lib.rs::storage_key` 与 `opencode_kit::servers::key::SCOPE_SEPARATOR`。
- 检查 SQL（NUL key 用 `hex(key)` 辨认，不要把 NUL 当普通字符直接比较）：

```sql
SELECT name, hex(key) AS key_hex, key, value, updated_at
FROM state
WHERE name = 'opencode.global.dat';
```

- 观察时记录 `hex(key)`、`value`（JSON）与 `updated_at`，并与相对 `RUNE_DIRS_ROOT` 的数据库路径一起写入本记录。

### Web localStorage 存储检查（供 Plan 01-04 使用）

- Web 后端把 state 以 `<name>:<key>` 存进 `localStorage`。
- local scope 键：`opencode.global.dat:workspace-registry.v1`。
- 远端 scope 键：`opencode.global.dat:` + scope + `\u0000` + `workspace-registry.v1`（同 `SCOPE_SEPARATOR` 规则）。
- 在浏览器 DevTools 读取 `localStorage.getItem(...)`，记录键与 value 字符串。

### 写回与 flush 注意事项

- `opencode-storage` 的 `state`（含 Registry 的 `workspace-registry.v1`）与 window 写入采用约 2 秒的 write-behind coalesce；native 正常退出/关闭应用会触发 flush，Web 由 `pagehide`/`visibilitychange` 触发立即 flush。
- 禁止强制杀进程（force-kill）后即取观察值；必须正常退出/关闭（或等待 settle 后再读取）。
- 无变化不写检查必须先等前一次真实写入 settle，记录该 `state` 行的 `updated_at` 与 `value`，再执行无变化操作，确认二者完全不变；不得在写入写出前抢先读取。

### 可滚动列表设置

- 阶段 2 `Workspaces` 侧栏只渲染当前 scope 的可见登记行（`shell/view/sidebar/workspaces/mod.rs` 的 `workspaces-list`）；仅登记两条目录不会溢出侧栏视口、无法滚动，`scrollTop` 会保持 0。因此所有涉及滚动持久化、`scrollTop` 恢复或同值滚动提交的验收步骤必须先让列表真实可滚动。
- 做法：在隔离 scratch 根（如 `D:\rune-verify\`）下预创建 N 个中性空目录（如 `scroll-01` … `scroll-N`，不在用户 profile 内），通过现有 `Add local folder` 逐个临时登记，N 取让列表实际溢出侧栏视口并可滚动到非零偏移的数量（例如 20–40，以实际溢出为准）；也可记录改用缩小窗口使列表溢出视口的等价方案及实际视口大小。
- 验收记录必须写明所用方案、N 与全部临时目录名单。所有观察表区分两条目标记录（`folder-a`、`folder-b`）与 N 条临时滚动行：标题、重命名、移除后恢复、拖拽排序只针对目标记录核对，临时行保持不动；无重复记录检查覆盖全部 `2 + N` 条登记目录（`entries` 总数与登记数一致、每个目录只出现一次，重复登记目标目录不新增条目）。滚动观察必须记录退出/重载前由存储文档读出的非零 `scrollTop`（> 0）以及重启/重载后的同值恢复。
- 临时行可保留在隔离 scratch 环境直至验收结束；清理仅限该 scratch 根。

## 观察规则

- 本记录只记录实际观察值；未执行项必须明确标记「未执行」并写明阻塞原因，不得以空观察表、占位文案或推测值充当已通过。
- 观察表中的实际观察值必须由人工验收填写并标记 `验收状态`；人工验收确认前，对应 REG 不得计为通过。
- 不得用 Story 的 fixture 内存态 JSON、`cargo build`/clippy/Web 检查结果或静态推理填充真实宿主证据；`模型/Story 证据` 与 `构建/检查证据` 保持各自等级，不因进入本记录而升级。
- 记录中的路径统一使用相对于 `RUNE_DIRS_ROOT` 的写法或脱敏形式；不得包含个人绝对路径、用户名、hostname、真实 session ID 或凭据。
