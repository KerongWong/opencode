# 阶段 1 真实宿主持久化基线记录

**证据等级：真实宿主证据（待人工验收填写）**  
**用途：** 关闭阶段 2 的 `立即前置关口`：在继续阶段 3 或新增 Registry UI 之前，使用现有阶段 2 侧栏入口取得真实 native 桌面宿主（SQLite）重启、真实 Web 宿主（localStorage）重载、真实 server scope 隔离与真实宿主无变化不写存储的基线证据。

**证据等级声明：** 本记录只承载 `真实宿主证据`。本记录不升级既有 `模型/Story 证据`（`Workspaces/Registry` Story 的 fixture 内存态输出）与 `构建/检查证据`（`cargo build`、`cargo clippy`、`pwsh scripts/web.ps1 -Check`、guardrails、无头 Story 运行记录）的等级，也不得用它们填充本记录的观察表。本记录不修改原行为基线 [`../workspace-registry-v2.md`](../workspace-registry-v2.md)。

## 验证环境与检查规范

### 隔离环境（RUNE_DIRS_ROOT）

- 真实宿主验收优先使用隔离的 `RUNE_DIRS_ROOT` scratch 根启动；scratch 根与登记的测试目录必须位于用户个人 profile 之外的中性路径，例如 `D:\rune-verify\scratch` 与 `D:\rune-verify\folder-a`、`D:\rune-verify\folder-b`。
- 禁止使用 `C:\Users\<name>`、`%USERPROFILE%` 或任何含用户名的路径作为 scratch 根或登记目录；避免触碰用户真实应用数据，不改写或删除用户已有文件。验收结束后的清理仅限该隔离 scratch 根。
- debug 构建的默认数据目录名为 `rune-opencode.debug`；设置 `RUNE_DIRS_ROOT` 后应用目录名固定为 `rune-opencode`，不再附加 `.debug` 后缀，以实际 `dirs::data()` 解析结果为准。记录数据库路径时只写相对于 `RUNE_DIRS_ROOT` 的路径（如 `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`），或脱敏 profile 前缀；不得写入个人绝对路径、用户名、hostname、真实 session ID 或凭据。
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

## Native 全流程重启（REG-04）

**证据等级：真实宿主证据（待人工验收填写）**  
**当前执行状态：未执行（待人工验收）**——执行本任务的 executor 无法自动驱动真实 native 桌面窗口（`packages/desktop` 无自动化测试与 live UI harness）；下列实际观察值与 `验收状态` 须由 attended 宿主上的人工验收填写并确认。人工验收通过前 REG-04 不得计为通过。

### 步骤

1. 在 `packages/desktop` 目录以隔离 `RUNE_DIRS_ROOT` 启动真实 native 桌面宿主：`cargo run -p opencode-desktop -- --live`（scratch 根与登记目录均位于用户 profile 之外的中性路径，见「隔离环境」）。
2. 先按「可滚动列表设置」预创建并临时登记 N 个中性滚动目录（如 `D:\rune-verify\scroll-01` … `scroll-N`）使列表溢出侧栏视口可滚动；记录所用方案、N 与全部临时目录名单，并保持临时行不动。
3. 通过现有阶段 2 侧栏 `Add local folder` 登记两个位于用户 profile 之外中性路径的目标测试目录：`D:\rune-verify\folder-a` 与 `D:\rune-verify\folder-b`。
4. 对其中一个可见目标目录重复登记一次，确认 `entries` 中该目录仍只出现一次、总条目数不增加。
5. 对一条目标记录执行本地重命名（不改服务端项目名）。
6. 移除一个可见目标行后重新登记恢复，确认恢复原标题与在所有行中的原相对顺序。
7. 对目标记录执行一次改变结果的拖拽排序，记录完整可见行顺序。
8. 将已可滚动的列表滚动到非零偏移并确认界面滚动位置。
9. 正常完全退出应用（不要强制结束进程），让 write-behind flush。
10. 用「Native SQLite 存储检查」的 SQL 检查 `state` 行，记录相对 `RUNE_DIRS_ROOT` 的数据库路径（或脱敏 profile 前缀，不写个人绝对路径）、`hex(key)`、`value`（确认 JSON 中 `scrollTop` > 0）与 `updated_at`。
11. 在同一隔离环境重新启动真实 native 桌面宿主，核对界面与存储 JSON。

### 观察配置记录（人工验收填写）

| 项目 | 记录 |
| --- | --- |
| 可滚动方案与视口 | 待人工验收填写 |
| 临时登记目录数量 N | 待人工验收填写 |
| 临时目录名单 | 待人工验收填写（如 `scroll-01` … `scroll-N`） |
| 数据库路径（相对 `RUNE_DIRS_ROOT` 或脱敏） | 待人工验收填写（如 `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`） |
| `state` 行 `hex(key)` | 待人工验收填写 |
| `updated_at`（退出前 / 重启后） | 待人工验收填写 |

### 观察表

| 检查项 | 退出前观察 | 重启后观察 | 验收状态 | 结论 |
| --- | --- | --- | --- | --- |
| 两条目标记录的标题（`folder-a`、`folder-b`） | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 原始顺序 / 移除后恢复顺序 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 拖拽排序结果（完整可见行顺序） | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| `scrollTop`（存储文档读出的非零值及重启后同值恢复） | 待人工验收填写（须 > 0） | 待人工验收填写（须同值） | 待人工验收 | 待人工验收 |
| 无重复记录（全部 `2 + N` 条登记目录：`entries` 总数与登记数一致、每个目录只出现一次） | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |

核对范围说明：标题、重命名、移除后恢复、拖拽排序只核对两条目标记录（`folder-a`、`folder-b`），N 条临时滚动行保持不动；无重复记录检查覆盖全部 `2 + N` 条登记目录；滚动观察必须记录由存储文档读出的非零 `scrollTop`（> 0）以及重启后的同值恢复。实际观察值不得包含个人绝对路径、用户名、hostname、真实 session ID 或凭据。

### 人工验收

```xml
<human-check>
  <test>按「Native 全流程重启（REG-04）」与「可滚动列表设置」的步骤，在隔离 RUNE_DIRS_ROOT 的真实 native 桌面宿主先临时登记 N 条目录使列表溢出可滚动，再登记两目标目录并重复登记一次、本地重命名、移除后重新登记、拖拽排序，并把可滚动列表滚动到非零偏移，正常完全退出后查询 opencode.sqlite 的 state 行（确认 value JSON 中 scrollTop > 0），再重启核对界面与文档。</test>
  <expected>重启后两条目标记录标题、原始顺序与恢复顺序、排序结果及非零 scrollTop 与退出前一致，全部 2 + N 条登记目录无重复记录；实际观察值填入观察表并经人工验收确认后标记通过，确认前 REG-04 不计通过。</expected>
  <why_human>真实桌面窗口交互、完全退出写回与 SQLite 持久化无法由 executor 自动驱动（packages/desktop 无自动化测试与 live UI harness）。</why_human>
</human-check>
```

## Native 无变化不写（REG-07）

**证据等级：真实宿主证据（待人工验收填写）**  
**当前执行状态：未执行（待人工验收）**——执行本任务的 executor 无法自动驱动真实 native 桌面窗口并完成 write-behind settle 前后的 SQLite 行对比；下列实际观察值与 `验收状态` 须由 attended 宿主上的人工验收填写并确认。人工验收通过前 REG-07 不得计为通过。

### 步骤

1. 在用户 profile 之外的隔离 `RUNE_DIRS_ROOT` 与中性登记目录中，按「可滚动列表设置」临时登记 N 条目录，并用 `Add local folder` 登记至少两个目标目录使列表溢出可滚动；记录 N 与全部临时目录名单，临时行保持不动。
2. 将可滚动列表滚到某一端边界（顶部 0 或底部最大偏移），等待这次真实变化写入经 write-behind settle（或正常退出后重启）；写下本步骤使用的边界偏移。
3. 用「Native SQLite 存储检查」的 SQL 记录 `state` 行的 `updated_at` 与 `value` 作为基线（`value` 以脱敏摘要记录，不含个人绝对路径、用户名、hostname、真实 session ID 或凭据）。
4. 在真实 native 宿主中依次执行四种无变化操作：
   - 重复登记一个已可见目录；
   - 空或未变化的重命名；
   - 未改变顺序的拖拽；
   - 未改变值的滚动提交：在已稳定的边界偏移处继续向边界外滚动，或拖动滚动条到头后继续拖动，使滚动回调提交的偏移量与已存 `scrollTop` 相同；观察是否出现同值滚动提交并如实记录，若宿主未发出滚动回调则记为「未触发同值滚动提交」而非已验证。
5. 再次正常退出/等待 settle 后查询同一 `state` 行，确认 `updated_at` 与 `value` 与基线完全一致。

### 观察表

| 无变化操作 | 操作前 updated_at | 操作后 updated_at | 操作前 value 摘要 | 操作后 value 摘要 | 验收状态 | 是否写入 |
| --- | --- | --- | --- | --- | --- | --- |
| 重复登记已可见目录 | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 空或未变化的重命名 | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 未改变顺序的拖拽 | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 未改变值的滚动提交（边界偏移：待人工验收填写；同值滚动提交是否观察到：待人工验收填写） | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |

判定规则：逐项比较操作前后的 `updated_at` 与 `value`；若任何一项引起 `updated_at` 或 `value` 变化，即记为真实宿主写入缺陷，不得按无变化通过。滚动行必须记录所用边界偏移及是否观察到同值滚动提交。观察记录使用中性 scratch 目录与脱敏 `value` 摘要，不包含个人绝对路径、用户名、hostname、真实 session ID 或凭据。

### 人工验收

```xml
<human-check>
  <test>在隔离 RUNE_DIRS_ROOT 的真实 native 桌面宿主中按「可滚动列表设置」建立可滚动列表并把列表滚到一端的稳定边界偏移，记录前次真实写入 settle 后的 state 行 updated_at 与 value，再执行重复登记可见目录、空或未变化重命名、未改变顺序拖拽、未改变值滚动提交（边界外继续滚动产生同值提交），正常退出/等待 settle 后重查同一行。</test>
  <expected>四种无变化操作后 state 行的 updated_at 与 value 与操作前完全一致，无真实存储写入；观察值填入观察表并经人工验收确认后标记通过，确认前 REG-07 不计通过。</expected>
  <why_human>需要真实宿主无变化操作与 SQLite 行前后对比；无 live UI harness 可自动驱动，且必须在 write-behind 稳定后观察。</why_human>
</human-check>
```

## Web 全流程恢复（REG-05）

**证据等级：真实宿主证据（待人工验收填写）**  
**当前执行状态：未执行（待人工验收）**——执行本任务的 executor 无法自动驱动真实浏览器 WebGPU 宿主并完成 localStorage 重载观察；下列实际观察值与 `验收状态` 须由 attended 宿主上的人工验收填写并确认。人工验收通过前 REG-05 不得计为通过。

### 步骤

1. 在 `packages/desktop` 目录启动 served Web 构建：`pwsh scripts/web.ps1`；该脚本按 `scripts/web.ps1` 说明构建 `wasm32-unknown-unknown` 页面并 serve 到 `http://127.0.0.1:<Port>`（默认 8790），用 Chrome 或 Edge（WebGPU）打开并用 `?server=<url>` 或页面输入连接一个真实 server（server 须允许该 localhost 来源）。若环境缺少 `wasm-bindgen-cli`（版本须与 `Cargo.lock` 的 `wasm-bindgen` 一致，`scripts/web.ps1` 会校验）等原因无法完成 served 构建，须在本记录写明环境阻塞原因与失败命令摘要，保持「未执行（待人工验收）」，不得标记通过，也不得以 `web.ps1 -Check` 的构建/检查证据代替真实宿主恢复证据。
2. 使用用户 profile 之外的隔离浏览器 origin 与中性登记目录（见「验证环境与检查规范」）；`localStorage` 键 `opencode.global.dat:workspace-registry.v1` 仅用于该隔离 origin。
3. 先按「### 可滚动列表设置」临时登记 N 条中性目录（记录 N、所用方案与全部临时目录名单，临时行保持不动），使当前 scope 的 `workspaces-list` 真实溢出侧栏视口并可在浏览器中滚动到非零偏移。
4. 通过现有阶段 2 侧栏 `Add local folder` 登记两个位于用户 profile 之外中性路径的目标测试目录（如 `D:\rune-verify\folder-a` 与 `D:\rune-verify\folder-b`）。
5. 对其中一个可见目标目录重复登记一次，确认 `entries` 中该目录仍只出现一次、总条目数不增加。
6. 对一条目标记录执行本地重命名（不改服务端项目名）；移除一个可见目标行后重新登记恢复，确认恢复原标题与在所有行中的原相对顺序。
7. 对目标记录执行一次改变结果的拖拽排序，记录完整可见行顺序。
8. 将已可滚动的列表滚动到非零偏移，确认界面滚动位置。
9. 等待 state write-behind（`opencode-storage` 约 2 秒 coalesce），或关闭/重载页面触发 `pagehide`/`visibilitychange` 立即 flush。
10. 在浏览器 DevTools 执行 `localStorage.getItem("opencode.global.dat:workspace-registry.v1")` 读取 value 字符串；确认 JSON 中 `scrollTop` > 0，并记录脱敏摘要（键名、`scrollTop`、条目数与标题/顺序摘要，不复制个人绝对路径、用户名、hostname、真实 session ID 或凭据）。
11. 重载或重开页面，等待加载完成，核对 `workspace-registry.v1` 文档与界面行状态：两条目标记录的标题、原顺序/移除后恢复顺序、拖拽排序结果、非零 `scrollTop` 同值恢复，以及全部 `2 + N` 条登记目录无重复。
12. 在重载后再次在 DevTools 读取同一 localStorage 键并记录摘要，对照重载前值。

### 观察配置记录（人工验收填写）

| 项目 | 记录 |
| --- | --- |
| served Web 构建方式（`pwsh scripts/web.ps1` 参数 / 端口 / 浏览器） | 待人工验收填写 |
| 环境阻塞原因（若无法 served） | 待人工验收填写（若可 served 填「无」） |
| 可滚动方案与视口 | 待人工验收填写 |
| 临时登记目录数量 N | 待人工验收填写 |
| 临时目录名单 | 待人工验收填写（如 `scroll-01` … `scroll-N`） |
| localStorage 键 | `opencode.global.dat:workspace-registry.v1` |

### 观察表

| 检查项 | 重载前 localStorage 摘要 | 重载后 localStorage 摘要 | 界面结果 | 验收状态 | 结论 |
| --- | --- | --- | --- | --- | --- |
| 两条目标记录的标题（`folder-a`、`folder-b`） | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 原始顺序 / 移除后恢复顺序 | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 拖拽排序结果（完整可见行顺序） | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 非零 `scrollTop`（> 0）及重载后同值恢复 | 待人工验收填写（须 > 0） | 待人工验收填写（须同值） | 待人工验收填写 | 待人工验收 | 待人工验收 |
| 无重复记录（全部 `2 + N` 条登记目录：`entries` 总数与登记数一致、每个目录只出现一次） | 待人工验收填写 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 |

核对范围说明：标题、重命名、移除后恢复、拖拽排序只核对两条目标记录（`folder-a`、`folder-b`），N 条临时滚动行保持不动；无重复记录检查覆盖全部 `2 + N` 条登记目录；滚动观察必须记录由存储文档读出的非零 `scrollTop`（> 0）以及重载后的同值恢复。实际观察值不得包含个人绝对路径、用户名、hostname、真实 session ID 或凭据。

### 人工验收

```xml
<human-check>
  <test>在 packages/desktop 用 pwsh scripts/web.ps1 启动 served Web 构建（缺 wasm-bindgen-cli 等无法 served 时如实记录阻塞），在真实浏览器 Web 宿主按「### 可滚动列表设置」临时登记 N 条中性目录使列表溢出可滚动，再登记两目标目录并重复登记一次、本地重命名、移除后重新登记、拖拽排序，并把可滚动列表滚动到非零偏移，等待写回或触发关闭/重载 flush，检查 localStorage 的 opencode.global.dat:workspace-registry.v1（确认 scrollTop > 0），再重载或重开页面核对文档与界面恢复。</test>
  <expected>重载/重开页面后 workspace-registry.v1 文档与界面状态（两条目标记录的标题、原顺序/恢复顺序、排序结果、非零 scrollTop 同值恢复及全部 2 + N 条登记目录无重复）从 localStorage 完整恢复；实际观察值经人工验收确认后填入观察表并标记通过，确认前 REG-05 不计通过。</expected>
  <why_human>真实浏览器 WebGPU 宿主与 localStorage 重载/flush 行为无法由 executor 自动驱动；无 served Web 自动化 live harness。</why_human>
</human-check>
```

## Web 无变化不写（REG-07）

**证据等级：真实宿主证据（待人工验收填写）**  
**当前执行状态：未执行（待人工验收）**——执行本任务的 executor 无法在真实浏览器 Web 宿主执行 write-behind settle 前后的 localStorage 值对比；下列实际观察值与 `验收状态` 须由 attended 宿主上的人工验收填写并确认。人工验收通过前 REG-07 不得计为通过。

### 步骤

1. 按「Web 全流程恢复（REG-05）」的 served Web 构建与隔离浏览器 origin/中性 scratch 目录准备真实 Web 宿主。
2. 按「### 可滚动列表设置」临时登记 N 条中性目录（记录 N 与全部临时目录名单，临时行保持不动），再用 `Add local folder` 登记至少两个目标目录使列表溢出可滚动。
3. 将可滚动列表滚到一端的稳定边界偏移（顶部 0 或底部最大偏移），等待该次真实写入经 state write-behind（约 2 秒）settle，或关闭/重载页面触发 `pagehide`/`visibilitychange` flush 后重新打开；记录本次边界偏移。
4. 在浏览器 DevTools 读取 `localStorage.getItem("opencode.global.dat:workspace-registry.v1")`，记录操作前该值的脱敏摘要（不复制个人绝对路径、用户名、hostname、真实 session ID 或凭据）。
5. 依次执行四种无变化操作：
   - 重复登记一个已可见目录；
   - 空或未变化的重命名；
   - 未改变顺序的拖拽；
   - 未改变值的滚动提交：在已稳定的边界偏移处继续向边界外滚动，或拖动滚动条到头后继续拖动，使滚动回调提交与已存 `scrollTop` 相同的值；观察是否出现同值滚动提交并如实记录，若宿主未发出滚动回调则记为「未触发同值滚动提交」而非已验证。
6. 再次等待 state write-behind settle（约 2 秒）或触发 `pagehide`/`visibilitychange` flush，然后读取同一 localStorage 键，确认该值字符串与操作前逐字节完全一致（无真实写入）。
7. 逐项比较操作前后同一 localStorage 值；若任何一项导致值字符串变化，即记为真实宿主写入缺陷，不得按无变化通过。

### 观察表

| 无变化操作 | 操作前 localStorage 摘要 | 操作后 localStorage 摘要 | 是否逐字节一致 | 验收状态 | 结论 |
| --- | --- | --- | --- | --- | --- |
| 重复登记已可见目录 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |
| 空或未变化的重命名 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |
| 未改变顺序的拖拽 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |
| 未改变值的滚动提交（边界偏移：待人工验收填写；同值滚动提交是否观察到：待人工验收填写） | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |

判定规则：逐项比较操作前后的同一 `localStorage` 键值字符串；任何一项变化即记为真实宿主写入缺陷，不得按无变化通过。滚动行必须记录所用边界偏移及是否观察到同值滚动提交。观察记录使用中性 scratch 目录与脱敏摘要。

### 人工验收

```xml
<human-check>
  <test>在 served Web 构建的真实浏览器宿主按「### 可滚动列表设置」建立可滚动列表并滚到稳定边界偏移，等待写回 settle 或触发 pagehide/visibilitychange flush 后记录 localStorage opencode.global.dat:workspace-registry.v1 的值，再执行重复登记可见目录、空/未变化重命名、未改变顺序拖拽、未改变值滚动提交（边界外继续滚动产生同值提交），再次 settle/flush 后重读同一值。</test>
  <expected>四种无变化操作前后同一 localStorage 值逐字节保持一致（无真实写入）；实际观察值经人工验收确认后填入观察表并标记通过，确认前 REG-07 不计通过。</expected>
  <why_human>需要真实浏览器 Web 宿主的无变化操作与 localStorage 值前后对比；写回 coalesce 与 pagehide/visibilitychange flush 无法由 executor 自动驱动。</why_human>
</human-check>
```

## 真实 server scope 隔离（REG-06）

**证据等级：真实宿主证据（待人工验收填写）**  
**当前执行状态：未执行（待人工验收）**——执行本任务的 executor 无法自动驱动真实宿主完成两个 server scope 的切换与存储文档核对；下列实际观察值与 `验收状态` 须由 attended 宿主上的人工验收填写并确认。人工验收通过前 REG-06 不得计为通过。

### 隔离边界与存储键

- 本项必须使用两个真实 server scope：一个是 local scope（`ServerScope::LOCAL` / `"local"`，来自 sidecar 或 canonical local server），另一个是确定的非本地 server（distinct `ServerKey`，即 non-local server，下文记为 `<second-server-scope>`）。
- 第二个 scope 优先使用独立端口的真实 server，例如单独启动 `opencode serve --port <port>` 并在客户端连接 `http://127.0.0.1:<port>`；若使用远端或 tailnet 主机，记录时脱敏为 `<second-server-scope>`，不得提交 tailnet/个人 hostname、个人绝对路径、用户名、真实 session ID 或凭据。
- **不可使用两个 local/sidecar 端点**：`ServerScope::from_key` 将 `key.is_sidecar()` 或 canonical local 都映射为 `"local"`（`ServerScope::LOCAL`），两个 local 端点会共享同一 `"local"` scope 与同一 Registry 文档，无法证明 REG-06 的隔离。
- `opencode-feature-workspace-registry` 的 `lib.rs::storage_key`（配合 `opencode_kit::servers::key::SCOPE_SEPARATOR = '\u{0}'`）决定存储键：
  - local scope：native SQLite 行 `name='opencode.global.dat'`、`key='workspace-registry.v1'`；Web `localStorage` 键 `opencode.global.dat:workspace-registry.v1`；
  - 非本地 scope：native `key='<scope>' || char(0) || 'workspace-registry.v1'`（即 NUL 分隔的 `<scope>\0workspace-registry.v1`）；Web 键 `opencode.global.dat:<scope>\u0000workspace-registry.v1`。
- `expanded` 的跨 server 隔离随阶段 5 首个真实折叠入口核对；本阶段不新增折叠 UI 或维护入口。

### 步骤

1. 在用户 profile 之外的隔离 `RUNE_DIRS_ROOT` 与中性测试目录中启动真实宿主（native 或 served Web，环境与检查规范见本记录前文），并准备一个与 local 不同的真实非本地 server（distinct `ServerKey`，例如独立端口 `http://127.0.0.1:<port>` 的 `opencode serve`）。
2. 在 local scope 下按「### 可滚动列表设置」临时登记 N_local 条中性目录（记录 N_local 与全部临时目录名单，临时行保持不动），再用 `Add local folder` 登记两个位于用户 profile 之外中性路径的目标目录，使该 scope 的列表溢出可滚动；执行阶段 2 写入（登记目标目录、重命名、移除恢复、排序、滚动到非零偏移），等待 write-behind settle 或正常退出/关闭触发 flush。
3. 切换到非本地 server scope（distinct `ServerKey`）后，按「### 可滚动列表设置」临时登记 N_nonlocal 条中性目录（记录 N_nonlocal 与全部临时目录名单，临时行保持不动），并登记该 scope 的两个目标目录，执行目标记录重命名、移除恢复、排序与滚动到非零偏移；记录该 scope 的写入结果。
4. 在 local 与非本地 scope 之间来回切换，核对每个 scope 只读写自己的 Registry 文档：记录、标题、顺序、非零 `scrollTop` 互不共享；切回后各自恢复自己的条目与非零 `scrollTop`，且各 scope 的全部 `2 + N` 条登记目录各自唯一无重复（local 为 `2 + N_local`，非本地为 `2 + N_nonlocal`）。
5. 分别记录 native SQLite 两个 `state` 行（`hex(key)` 分别为 `workspace-registry.v1` 的十六进制与 `<scope>\0workspace-registry.v1`）或 Web `localStorage` 两个键（`opencode.global.dat:workspace-registry.v1` 与 `opencode.global.dat:<scope>\u0000workspace-registry.v1`）的脱敏实际观察值（键名、`scrollTop`、条目数与标题/顺序摘要）。
6. 若当前环境缺少第二个真实非本地 server，记录为未执行并写明阻塞原因；不得用同一 local scope 或两个 local/sidecar 端点代替。

### 观察配置记录（人工验收填写）

| 项目 | 记录 |
| --- | --- |
| 真实非本地 server 来源（loopback 端口或脱敏 `<second-server-scope>`） | 待人工验收填写 |
| local scope `ServerKey` / 存储键 | 待人工验收填写（native `workspace-registry.v1` / Web `opencode.global.dat:workspace-registry.v1`） |
| 非本地 scope `ServerKey` / 存储键 | 待人工验收填写（`<scope>\0workspace-registry.v1` / `opencode.global.dat:<scope>\u0000workspace-registry.v1`） |
| local 临时登记目录数量 N_local 与名单 | 待人工验收填写 |
| 非本地 scope 临时登记目录数量 N_nonlocal 与名单 | 待人工验收填写 |
| 环境阻塞原因（若缺少第二个真实 server） | 待人工验收填写（若无阻塞填「无」） |

### 观察表

| 对比项 | local scope 观察 | 非本地 scope 观察 | 是否共享 | 验收状态 | 结论 |
| --- | --- | --- | --- | --- | --- |
| 记录与标题（目标目录与重命名结果） | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |
| 顺序与拖拽排序结果 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |
| 非零 `scrollTop` 及切换后独立恢复 | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |
| 条目数与无重复性（`2 + N_local` / `2 + N_nonlocal`，各自唯一无重复） | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |
| 存储键与文档（native `hex(key)` 或 Web localStorage 两键） | 待人工验收填写 | 待人工验收填写 | 待人工验收 | 待人工验收 | 待人工验收 |

判定规则：逐项比较两个 scope 的观察值；任一记录、标题、顺序或 `scrollTop` 跨 scope 共享，或切换后未独立恢复，即不得按隔离通过。观察记录使用中性 scratch 目录与脱敏摘要，不包含个人绝对路径、用户名、tailnet/个人 hostname、真实 session ID 或凭据。

### 人工验收

```xml
<human-check>
  <test>准备一个与 local 不同的真实非本地 server（distinct ServerKey，非第二个 local/sidecar），在两个真实 scope 各按「### 可滚动列表设置」临时登记 N 条目录使列表溢出可滚动，再分别登记目标目录并执行重命名、移除恢复、排序、滚动到非零偏移，来回切换后分别检查 native SQLite 两个 state 行（确认各自 scrollTop > 0）或 Web localStorage 两个 scope 键的文档，并核对界面恢复。</test>
  <expected>两个 scope 各自只读写自己的 Registry 文档；记录、标题、顺序、非零 scrollTop 互不共享；切回各 scope 后各自文档与界面恢复自身条目与非零 scrollTop，且各 scope 全部 2 + N 条登记目录无重复；观察值写入对比表并经人工验收确认后标记通过，确认前 REG-06 不计通过。</expected>
  <why_human>需要第二个真实非本地 server 身份与 attended scope 切换；两个 local 端点会共享 local scope，无法由静态检查或 Story 代替。</why_human>
</human-check>
```

## 验收结论

**证据等级：真实宿主证据（待人工验收填写）**  
**当前执行状态：未执行（待人工验收）**——下表汇总本基线记录各真实宿主证据章节；所有观察值与 `验收状态` 由人工验收填写并确认，人工验收确认前不得将任何需求标记为通过。本记录不升级既有 `模型/Story 证据`（`Workspaces/Registry` Story fixture 内存态）与 `构建/检查证据`（`cargo build`、`cargo clippy`、`pwsh scripts/web.ps1 -Check`、guardrails、无头 Story 运行记录）的证据等级，也不以它们填充本表。

| 需求 | 证据等级 | 验收状态 | 记录位置 |
| --- | --- | --- | --- |
| REG-04（Native 全流程重启） | 真实宿主证据 | 待人工验收 | 本记录 `## Native 全流程重启（REG-04）` |
| REG-05（Web 全流程恢复） | 真实宿主证据 | 待人工验收 | 本记录 `## Web 全流程恢复（REG-05）` |
| REG-06（真实 server scope 隔离） | 真实宿主证据 | 待人工验收 | 本记录 `## 真实 server scope 隔离（REG-06）` |
| REG-07（真实宿主无变化不写） | 真实宿主证据 | 待人工验收 | 本记录 `## Native 无变化不写（REG-07）` 与 `## Web 无变化不写（REG-07）` |

说明：REG-04、REG-07（Native 侧）章节由 `01-03` 建立；REG-05、REG-06 与 REG-07（Web 侧）章节由 `01-04` 追加，四者均指向本基线记录对应章节并均为真实宿主证据。各章节未执行的观察表保持「待人工验收填写」与「待人工验收」，不得以空表、占位文案或 Story/构建检查证据充当已通过；任一需求在人工验收确认前均保持未通过状态。若某章节因缺少 served Web 构建环境或缺少第二个真实非本地 server 而未执行，按该章节记录的原因保留未执行并写明阻塞原因，不得伪造观察值，也不得以同一 local scope 或两个 local/sidecar 端点替代。

### 人工验收

```xml
<human-check>
  <test>人工阅读并核对本记录 REG-04、REG-05、REG-06、REG-07 各章节的步骤、观察表与上述验收结论表，确认每项观察值来自真实 attended 宿主并按各章节口径填写完整。</test>
  <expected>REG-04、REG-05、REG-06、REG-07 的真实宿主证据均有人工验收确认的实际观察值；未执行项如实标注阻塞原因；本记录未升级既有模型/Story 证据与构建/检查证据等级。</expected>
  <why_human>验收结论需人工确认观察值真实、完整且证据等级未被升级。</why_human>
</human-check>
```
