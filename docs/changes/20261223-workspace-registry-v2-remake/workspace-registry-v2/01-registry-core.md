# 阶段 1：Registry 模型与持久化

**状态：实现已落地；真实持久化验收待补（立即关口）**  
**真实持久化关口：** 真实 native SQLite、Web localStorage、server scope 隔离与无变化不写使用现有阶段 2 入口立即补齐，不能等到后续阶段或新增 Registry UI；真实宿主证据记录见 [真实宿主持久化基线记录](01-live-persistence-baseline.md)。  
**行为来源：** [`../workspace-registry-v2.md`](../workspace-registry-v2.md) 第 3.1 节的数据模型、登记与默认标题、路径归一与目录身份、排序字段，以及第 3.7 节的存储容错；推荐切片一。

## 目标

在 Rust/Rune 架构中建立显式、按 server scope 隔离的 `workspace-registry.v1` 数据模型与纯变更逻辑，为后续侧栏提供唯一数据源。本阶段不接侧栏 UI，不查询会话，不写服务端项目数据。

## 范围

- 定义登记记录：`directory`、`title`、`order`、`createdAt`、`removedAt`。
- 定义持久化文档：`entries`、`scrollTop`、`expanded`；旧文档缺少后两者时使用安全默认值。
- 登记前执行目录归一；空、纯空白和相对路径不生成记录。
- 默认标题取目录最后一段，并处理 POSIX 根、Windows 盘符根和 UNC 共享根。
- 新目录以 `max(order) + 1` 追加；已移除记录仍参与序号占位。
- 重复登记（含已移除目录）复用原记录，清除 `removedAt`，保留标题与顺序。
- 本地重命名仅修改 Registry 标题；trim 后为空或内容未变化时不写。
- 移除采用 `removedAt` 掩码：仅对存在的可见记录（`removedAt` 为空）首次有效移除才设置 `removedAt`、删除该目录自身 `expanded` key、返回 changed 并写入；重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（含存在孤立 `expanded` key）全部完全 no-op，不修改时间戳或任何 key、不返回 changed、不写存储；恢复复用同一记录（见 [阶段 1 决策：移除 no-op 与孤立 expanded key](01-decision-remove-noop-expanded.md)）。
- 可见行按 `order` 升序；拖拽排序只重写传入可见行的顺序，其它记录保持不变。
- 支持滚动位置和逐行展开状态的读写；折叠为 `false` 时删除对应 key；有效移除仅清理该记录自身的 `expanded` key，普通 `remove` 永不清理孤立 `expanded` key（见 [阶段 1 决策：移除 no-op 与孤立 expanded key](01-decision-remove-noop-expanded.md)）。
- 解码容错：单个非法 `expanded` 值只丢弃该项；`expanded` 整体损坏不影响 `entries` 和 `scrollTop`；缺字段不丢已有数据。
- 明确 server scope 与存储 key 的映射，并复用现有原生/Web 持久化通道。

## 非目标

- 不新增导航模式、侧栏行、对话框或菜单。
- 不发起 `session.list` / `file.list`，不实现自动打开、水位线或 `@` 短路径。
- 不导入旧 Electron 数据；迁移路径如需实现，另行设计。
- 不处理符号链接、8.3 短名等原文已声明的已知身份限制。
- 不新增孤立 `expanded` key 的清理/维护 API 或 UI（清理仅作为未来另行设计维护修复的 Deferred 项）。

## 完成标准

- 核心操作均为可复用纯逻辑或清晰的存储边界，不依赖桌面 UI。
- 同一 server 的读写只作用于对应 Registry 文档，切换 server 不共享数据。
- 持久化写入仅在值实际变化时发生；无操作变更保持原数据语义。
- 代码符合显式状态机、文件大小、依赖方向和 `Tracked` 隔离约束。
- 证据等级分开：`模型/Story 证据`、`构建/检查证据`、`真实宿主证据` 不得互相升级，既有记录保持原证据等级。
- 通过对应 crate 构建，并用 story 观察状态变更与持久化 JSON（`模型/Story 证据`）；真实 native SQLite、Web localStorage、server scope 隔离与无变化不写使用现有阶段 2 入口立即补齐（`真实宿主证据`，见 [真实宿主持久化基线记录](01-live-persistence-baseline.md)），不能等到后续阶段或新 UI。不在 `packages/desktop` 添加测试。

## 验证入口

在 `packages/desktop` 运行：

```powershell
cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry"
```

- `Empty`：从空文档登记、重复登记、重命名和折叠。
- `Lifecycle`：移除首行、恢复 `beta`、反转顺序和修改滚动位置，直接观察待持久化 JSON。
- `Damaged document`：观察非法 entry、`removedAt`、`scrollTop` 和 `expanded` 的逐字段恢复。
- `No-op guard`：`t` 重复移除已移除的 `beta`、`b` 移除不可登记路径、`g`（原拟 `k`；Rune playground 保留 `j`/`k` 给故事导航，改用 `g`）移除无匹配但存在孤立 `expanded` key 的目录，待持久化 JSON 逐字节不变且显示 `Last changed: false`；`x` 首次有效移除 `alpha` 可观察 `removedAt` 写入、自身 `expanded` key 删除与 `Last changed: true`。
- Story 使用 fixture 内存态，只验证模型和编码，不冒充真实 SQLite/localStorage 重启证据。

## 验收重点

1. 两个目录登记后顺序稳定，重复登记不产生第二条记录。
2. 移除后记录仍在持久化文档中，重新登记恢复原标题和顺序。
3. 重命名不会调用项目更新接口，也不会修改目录或会话。
4. 空、相对路径被拒绝；Windows/UNC/POSIX 根路径标题不退化为空。
5. 旧文档、缺字段文档和部分损坏的 `expanded` 不导致 entries 或滚动位置丢失。

## 证据矩阵

证据类别：`模型/Story 证据`、`构建/检查证据`、`真实宿主证据`；不得互相升级。真实宿主基线观察记录见 [真实宿主持久化基线记录](01-live-persistence-baseline.md)；no-op 语义决策见 [阶段 1 决策：移除 no-op 与孤立 expanded key](01-decision-remove-noop-expanded.md)。

| 项目 | 目前证据 | 目前能得出的结论 | 关闭条件 |
| --- | --- | --- | --- |
| crate 构建、clippy、Web 检查（`构建/检查证据`） | 阶段 1 与阶段 2 验证记录；本计划重新运行 `cargo build -p opencode-desktop`、clippy、`pwsh scripts/web.ps1 -Check` 与 `node scripts/guardrails/arch-check.mjs` | 实现检查通过；不构成真实重启或持久化证明 | 保持记录原证据等级，不当作真实宿主验收 |
| 路径、登记、恢复、重命名、排序、滚动与折叠纯逻辑（`模型/Story 证据`） | Story fixture 与无头 Story 观察（含 `No-op guard` 的 `t`/`b`/`g`/`x`） | 模型逻辑与 fixture 交互可观察；真实宿主写入仍未证明 | 立即用现有阶段 2 入口补齐阶段 2 已接线行为（见基线记录） |
| JSON 编码、解码与逐字段容错（`模型/Story 证据`） | `Workspaces/Registry` 的 `Empty`、`Lifecycle`、`Damaged document` 场景 | 内存文档的编码、解码与逐字段容错结果可观察 | 首个真实存储读写入口；真实重启时重查关键字段 |
| native SQLite 写入及完全退出后恢复（`真实宿主证据`待补） | 无；Story fixture 宿主 `persists() == false` | 真实 native 重启未验证 | 继续阶段 3 前用现有阶段 2 入口在 [真实宿主持久化基线记录](01-live-persistence-baseline.md) 完成并人工验收 |
| Web localStorage 水合及重载后恢复（`真实宿主证据`待补） | 无；Story 不触达真实存储 | 真实 Web 恢复未验证 | 继续阶段 3 前用现有阶段 2 入口在 [真实宿主持久化基线记录](01-live-persistence-baseline.md) 完成并人工验收 |
| server scope 切换隔离（`真实宿主证据`待补） | `storage_key` 的静态阅读 | key 规则区分 local 与远端 scope，但无真实切换证据 | 立即在两个真实 server scope 完成登记和操作并记录于 [真实宿主持久化基线记录](01-live-persistence-baseline.md) |
| 真实宿主按变化写入（`真实宿主证据`待补） | 模型 `changed` 与 fixture 行为 | 模型没有变化时不写；`persists == true` 的宿主分支未执行 | 通过现有阶段 2 操作核对 no-op 与真实变化写入并记录于 [真实宿主持久化基线记录](01-live-persistence-baseline.md) |
| `expanded` 的真实持久化与移除清理（`模型/Story 证据`） | 纯逻辑与 Story 编码 | 文档结构可编码；真实写入链路未验证 | 留给阶段 5 首个真实折叠写入入口，不晚于依赖该字段的 UI 验收 |

## 验证记录

- `cargo build -p opencode-feature-workspace-registry`：通过。`构建/检查证据`。
- `cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --list-stories`：通过，`Workspaces/Registry`、11 个操作触发器和 4 个场景均注册。`构建/检查证据`。
- 无头 Story 交互：`Empty`、`Lifecycle`、`Damaged document` 均完成；元素树确认无重复登记、恢复保留原标题/时间/顺序、重命名/排序/滚动/折叠正确，非法 entry 被丢弃且其它字段保留。`模型/Story 证据`。
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings`：通过。`构建/检查证据`。
- `pwsh scripts/web.ps1 -Check`：通过；`web clock` 检查通过。`构建/检查证据`。
- `bun scripts/guardrails/arch-check.mjs`：通过。完整 guardrails 的 `tables-check` 仅扫描 Git 已跟踪文件，因此把尚未 stage 的新 story 误报为未注册；运行期 `--list-stories` 已证明注册成功。`private-strings` 的 2 项告警来自用户已有未跟踪 `out/` 构建产物，本次未修改或清理该目录。`构建/检查证据`。
- 真实存储重启验收尚未完成，使用现有阶段 2 入口立即补齐（立即前置关口）；真实宿主证据仍待 [真实宿主持久化基线记录](01-live-persistence-baseline.md) 人工验收填写并确认。
- 本计划重新运行结果（仅 `构建/检查证据`，不升级为重启/持久化证明）：
  - `cargo build -p opencode-desktop`：通过（exit 0；既有警告不阻塞）。
  - `cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings`：通过（exit 0）。
  - `cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --list-stories`：通过（exit 0），注册 `Workspaces/Registry`、`No-op guard` 变体、`Repeat removal of the removed row`、`Remove an unregistrable path`、`Remove an unregistered directory` 触发器；11 个操作触发器、4 个场景。
  - `pwsh scripts/web.ps1 -Check`：通过（exit 0），`web clock: 2026 files in 60 crates, no std::time::Instant or SystemTime::now`。
  - `node scripts/guardrails/arch-check.mjs`：通过（exit 0），`arch check: ok (40 features, 32 crates, 6 apps/desktop/src root files, 93/94 effective App fields ..., 0 cycles, 0 files >800 in desktop/features/crates, 0 crate::* wildcards)`。
- 真实宿主证据仍待 [真实宿主持久化基线记录](01-live-persistence-baseline.md) 人工验收填写并确认；上述构建/检查与 Story 记录保持各自原证据等级。
