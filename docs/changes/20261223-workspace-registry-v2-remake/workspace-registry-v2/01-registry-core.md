# 阶段 1：Registry 模型与持久化

**状态：已完成；真实存储重启验收转入阶段 2**  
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
- 移除采用 `removedAt` 掩码，重复移除保留首次时间戳；恢复复用同一记录。
- 可见行按 `order` 升序；拖拽排序只重写传入可见行的顺序，其它记录保持不变。
- 支持滚动位置和逐行展开状态的读写；折叠为 `false` 时删除对应 key，移除目录时清理其展开 key。
- 解码容错：单个非法 `expanded` 值只丢弃该项；`expanded` 整体损坏不影响 `entries` 和 `scrollTop`；缺字段不丢已有数据。
- 明确 server scope 与存储 key 的映射，并复用现有原生/Web 持久化通道。

## 非目标

- 不新增导航模式、侧栏行、对话框或菜单。
- 不发起 `session.list` / `file.list`，不实现自动打开、水位线或 `@` 短路径。
- 不导入旧 Electron 数据；迁移路径如需实现，另行设计。
- 不处理符号链接、8.3 短名等原文已声明的已知身份限制。

## 完成标准

- 核心操作均为可复用纯逻辑或清晰的存储边界，不依赖桌面 UI。
- 同一 server 的读写只作用于对应 Registry 文档，切换 server 不共享数据。
- 持久化写入仅在值实际变化时发生；无操作变更保持原数据语义。
- 代码符合显式状态机、文件大小、依赖方向和 `Tracked` 隔离约束。
- 通过对应 crate 构建，并用 story 观察状态变更与持久化 JSON；真实原生/Web 重启恢复在阶段 2 首批真实 Registry 操作接入后验收。不在 `packages/desktop` 添加测试。

## 验证入口

在 `packages/desktop` 运行：

```powershell
cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry"
```

- `Empty`：从空文档登记、重复登记、重命名和折叠。
- `Lifecycle`：移除首行、恢复 `beta`、反转顺序和修改滚动位置，直接观察待持久化 JSON。
- `Damaged document`：观察非法 entry、`removedAt`、`scrollTop` 和 `expanded` 的逐字段恢复。
- Story 使用 fixture 内存态，只验证模型和编码，不冒充真实 SQLite/localStorage 重启证据。

## 验收重点

1. 两个目录登记后顺序稳定，重复登记不产生第二条记录。
2. 移除后记录仍在持久化文档中，重新登记恢复原标题和顺序。
3. 重命名不会调用项目更新接口，也不会修改目录或会话。
4. 空、相对路径被拒绝；Windows/UNC/POSIX 根路径标题不退化为空。
5. 旧文档、缺字段文档和部分损坏的 `expanded` 不导致 entries 或滚动位置丢失。

## 验证记录

- `cargo build -p opencode-feature-workspace-registry`：通过。
- `cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --list-stories`：通过，`Workspaces/Registry`、8 个操作触发器和 3 个场景均注册。
- 无头 Story 交互：`Empty`、`Lifecycle`、`Damaged document` 均完成；元素树确认无重复登记、恢复保留原标题/时间/顺序、重命名/排序/滚动/折叠正确，非法 entry 被丢弃且其它字段保留。
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings`：通过。
- `pwsh scripts/web.ps1 -Check`：通过；`web clock` 检查通过。
- `bun scripts/guardrails/arch-check.mjs`：通过。完整 guardrails 的 `tables-check` 仅扫描 Git 已跟踪文件，因此把尚未 stage 的新 story 误报为未注册；运行期 `--list-stories` 已证明注册成功。`private-strings` 的 2 项告警来自用户已有未跟踪 `out/` 构建产物，本次未修改或清理该目录。
- 真实存储重启验收尚未完成，留到阶段 2 首批真实 Registry 操作接入后执行。
