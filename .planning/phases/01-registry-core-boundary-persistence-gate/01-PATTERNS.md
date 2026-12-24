# Phase 01: Registry 核心边界与真实持久化关口 - Pattern Map

**Mapped:** 2026-12-24
**Files analyzed:** 7（2 个代码文件 + 5 个文档文件，其中 1 个新建、4 个修订；另有 1 个可选 live 证据记录位置）
**Analogs found:** 7 / 7（代码文件均为“自身最小修改”，文档以既有阶段文档 + 设计评审 + UI-SPEC 文案表为模板）

> **跟踪状态说明（tracked-source gate）：** `packages/desktop/features/workspace-registry/`、`packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`、`packages/desktop/apps/desktop/src/workspace/registry.rs` 当前是工作区未跟踪文件（`git status` 显示 `??`，`git check-ignore` 无匹配），不是 gitignored 镜像。它们是阶段 1/2 尚未提交的实现，本阶段要继续编辑；`git ls-files` 对它们为空是未提交状态导致，并非 mirror。文档与 `stories/mod.rs`、`stories/timeline/command_count.rs`、`packages/desktop/AGENTS.md` 均已跟踪。

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `packages/desktop/features/workspace-registry/src/model.rs`（EDIT：仅 `remove`） | model（纯 Rust 模型函数） | transform（内存状态变更，返回 `changed: bool`，不直接写存储） | 同文件 `rename` / `register` / `set_scroll_top`（`model.rs:119-190,241-247`）；写入门 `lib.rs:133-156`（只读参照） | exact（同文件内早期返回风格） |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`（EDIT：新增 variant 3 + 触发器） | story / fixture（Rune Storybook 表面） | event-driven（Trigger → feature adapter → 内存 registry → `view()` 渲染 JSON） | 同文件既有 `VARIANTS` / `KEYS` / `reset` / `view`（`workspace_registry.rs:16-183`）；`thread_local!` 先例 `stories/timeline/command_count.rs:20-25`；Story/Trigger API `stories/mod.rs:133-162,310-322` | exact（同文件扩展） |
| `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md`（CREATE） | doc（阶段决策记录） | static documentation | 既有阶段文档头部与章节结构（`01-registry-core.md:1-4,61-69`）；设计评审冲突与推荐语义（`docs/designs/workspace-registry-v2-stage1-review.md:82-93`）；UI-SPEC 文案表（`01-UI-SPEC.md:142-152`）；README 执行规则 7（`README.md:30`） | role-match（无既有“decision record”先例，按阶段文档格式 + 规则 7） |
| `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md`（EDIT：状态、证据矩阵、验证记录） | doc（阶段 1 文档） | static documentation | 自身版本头/章节（`01-registry-core.md:1-4,32-69`）；证据矩阵来源 `docs/designs/workspace-registry-v2-stage1-review.md:58-68` | exact（自身 + 评审矩阵） |
| `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md`（EDIT：状态 + 立即 live 关口） | doc（阶段 2 文档） | static documentation | 自身状态行/待 live 验收（`02-workspaces-navigation.md:1-5,45-65`）；设计评审立即关口 `docs/designs/workspace-registry-v2-stage1-review.md:70-78` | exact（自身 + 评审） |
| `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md`（EDIT：阶段 1 行 + 证据措辞） | doc（任务索引） | static documentation | 自身阶段表与执行规则（`README.md:9-30`）；UI-SPEC 固定文案 `01-UI-SPEC.md:144-152` | exact |
| Live 验证证据记录（位置 planner 决定：追加到 `02-workspaces-navigation.md` 验证记录/待 live 验收，或新建阶段验证记录文档） | doc（人工验收记录） | static documentation | `02-workspaces-navigation.md:45-65` 验证记录与待 live 验收条目；`01-registry-core.md:61-69` | role-match |

**只读参照（不修改，planner/executor 不得改）：**
- `packages/desktop/features/workspace-registry/src/lib.rs` — `mutate` 写入门（`lib.rs:133-156`）、`storage_key`、`install`（`lib.rs:158-164`）
- `packages/desktop/features/workspace-registry/src/path.rs` — `registrable`（`path.rs:75-84`）、`directory_key`（`:55-62`）
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — host adapter
- `packages/desktop/apps/desktop/src/stories/order.rs:103` — `"Workspaces/Registry"` 已登记（扩展 variant 无需改此文件）
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md` — 原行为基线，**禁止修改**
- `docs/designs/workspace-registry-v2-stage1-review.md` — 设计评审，只读来源

---

## Pattern Assignments

### `packages/desktop/features/workspace-registry/src/model.rs` (model, transform)

**Analog:** 同文件既有方法（`register`、`rename`、`set_scroll_top`、`set_expanded`）的早期返回 + `bool` changed 风格；`lib.rs::mutate` 作为写入门参照。

**Imports pattern（`model.rs:1-6`，无需新增 import）：**
```rust
use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::path::{HostPlatform, default_title, directory_key, normalize_directory, registrable};
```

**当前缺陷（`model.rs:161-173`，逐字）：**
```rust
/// Masks the first matching record and prunes its fold state without deleting any user data.
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    let key = directory_key(directory, platform);
    let mut changed = false;
    if registrable(directory, platform)
        && let Some(index) = self.find(&key, platform)
        && self.entries[index].removed_at.is_none()
    {
        self.entries[index].removed_at = Some(now_ms as f64);
        changed = true;
    }
    self.expanded.remove(&key).is_some() || changed
}
```

**目标形状（与同文件早期返回风格一致，参考 `rename` `model.rs:176-190` 与 `set_scroll_top` `model.rs:241-247`）：**
```rust
/// Masks the first matching visible record and prunes only its own fold state.
/// Already-removed, unregistrable, and unmatched inputs are complete no-ops.
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    if !registrable(directory, platform) {
        return false;
    }
    let key = directory_key(directory, platform);
    let Some(index) = self.find(&key, platform) else {
        return false;
    };
    if self.entries[index].removed_at.is_some() {
        return false;
    }
    self.entries[index].removed_at = Some(now_ms as f64);
    self.expanded.remove(&key);
    true
}
```

**早期返回先例（`model.rs:176-190`，逐字）：**
```rust
/// Renames only the local registry title, including for an already removed entry.
pub fn rename(&mut self, directory: &str, title: &str, platform: HostPlatform) -> bool {
    let title = title.trim();
    if title.is_empty() {
        return false;
    }
    let key = directory_key(directory, platform);
    let Some(index) = self.find(&key, platform) else {
        return false;
    };
    if self.entries[index].title == title {
        return false;
    }
    self.entries[index].title = title.to_owned();
    true
}
```

**不可登记判定边界（`path.rs:75-84`，逐字，只读）：**
```rust
pub(crate) fn registrable(input: &str, platform: HostPlatform) -> bool {
    if input.trim().is_empty() {
        return false;
    }
    let normalized = normalize_directory(input, platform);
    if platform != HostPlatform::Win32 {
        return normalized.starts_with('/');
    }
    is_drive_root_prefix(&normalized) || normalized.starts_with("//")
}
```

**写入门（`lib.rs:133-156`，逐字，只读，不得修改）：**
```rust
fn mutate<R>(
    host: &mut dyn WorkspaceRegistryHost,
    change: impl FnOnce(&mut WorkspaceRegistry, HostPlatform, i64) -> (R, bool),
) -> R {
    load(host);
    let scope = host.active_server_scope();
    let platform = host.host_platform();
    let now = host.now_ms();
    let persists = host.persists();
    let mut registry = host
        .workspace_registry_state()
        .get(&scope)
        .cloned()
        .unwrap_or_default();
    let (result, changed) = change(&mut registry, platform, now);
    if !changed {
        return result;
    }
    if persists && let Some(key) = storage_key(&scope) {
        storage::write_json(NAMESPACE, &key, &registry.to_json());
    }
    *host.workspace_registry_state_mut() = WorkspaceRegistryState::Loaded { scope, registry };
    result
}
```
要点：`!changed` 时在替换内存状态前直接返回，因此严格 no-op 既不写存储也不改内存状态；`remove` 返回 `false` 即可满足 D-01/D-03。

**约束：** 不新增公开 API、不重构模块、不加 `#[test]`（arch-check 禁止）；`BTreeMap::remove` 的 `Option` 可被忽略，不触发 `-D warnings`（RESEARCH 已验证）。

---

### `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (story/fixture, event-driven)

**Analog:** 同文件既有 Story 结构；`thread_local! { static X: Cell<...> }` 先例；`stories/mod.rs` 的 `Trigger`/`Story` API。

**Imports pattern（`workspace_registry.rs:4-14`）：**
```rust
use opencode_feature_workspace_registry::{
    HostPlatform, WorkspaceRegistry, WorkspaceRegistryHost, directory_key, install,
    normalize_directory,
};
use opencode_kit::servers::ServerScope;
use rune::{El, col, text};
use serde_json::json;

use crate::App;
use crate::palette::Pal;
use crate::stories::{Story, Trigger, replay, stage};
```

**现有 variants 声明（`workspace_registry.rs:16`，逐字）：**
```rust
const VARIANTS: &[(&str, usize)] = &[("Empty", 0), ("Lifecycle", 1), ("Damaged document", 2)];
```
需按 UI-SPEC 增加 variant 3：`("No-op guard", 3)`（`01-UI-SPEC.md:93,130-140`）。

**触发器模式（`workspace_registry.rs:18-31`，逐字节选）：**
```rust
const KEYS: &[Trigger] = &[
    replay(|s, _| reset(s)),
    Trigger::key('a', "Register a new directory", |s, _| {
        let dir = sample(s, "gamma");
        opencode_feature_workspace_registry::register(s, &dir);
    }),
    Trigger::key('d', "Register the same directory", |s, _| {
        let dir = sample(s, "alpha");
        opencode_feature_workspace_registry::register(s, &dir);
    }),
    Trigger::key('x', "Remove the first visible row", |s, _| {
        let Some(dir) = first_visible(s) else { return };
        opencode_feature_workspace_registry::remove(s, &dir);
    }),
```
已有 `x` 保留并在 `No-op guard` 中作为首次有效移除（对 `alpha`）。新增触发器键位/文案按 UI-SPEC：
- `t` — `Repeat removal of the removed row`（`beta`）
- `b` — `Remove an unregistrable path`（`""`、`"   "`、`"relative/path"`）
- `k` — `Remove an unregistered directory`（无匹配但存在孤立 `expanded` key 的 `gamma`）
- 既有 `r` Replay 重置 fixture，不新增重置按钮。

**`reset(s)` 按 variant 安装 fixture 文档（`workspace_registry.rs:107-132`，逐字）：**
```rust
fn reset(s: &mut App) {
    let alpha = normalized(s, "alpha");
    let beta = normalized(s, "beta");
    let alpha_key = directory_key(&alpha, s.host_platform());
    let value = match *s.fixture_run.variant {
        1 => json!({
            "entries": [
                { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                { "directory": beta, "title": "Custom beta", "order": 1, "createdAt": 20, "removedAt": 30 },
            ],
            "scrollTop": 12,
            "expanded": { (alpha_key): true },
        }),
        // 现有 variant 2（Damaged document）...
        _ => json!({ "entries": [], "scrollTop": 0 }),
    };
    let scope = active_scope(s);
    install(s, scope, &value);
}
```
variant 3 初始文档按 `01-UI-SPEC.md:93-98`：
- 可见 `alpha`（`order: 0`、`createdAt: 10`、标题 `Alpha`）+ `expanded[alpha_key] = true`
- 已移除 `beta`（`removedAt: 30`）+ `expanded[beta_key] = true`（孤立 key）
- 无匹配目录 `gamma` 的 key 作为孤立 `expanded: true`
- `scrollTop: 12`

**last-result 可观察机制先例（`stories/timeline/command_count.rs:7,20-25`，逐字）：**
```rust
use std::cell::Cell;

thread_local! {
    /// Bumped on each replay so every run's message and call ids are new: ...
    static RUN: Cell<u64> = const { Cell::new(0) };
}
```
本 Story 可用同形 `thread_local! { static LAST_CHANGED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) }; }`，新触发器记录 `remove(...)` 返回值，`reset` 时清空；`view()` 中展示。注意 UI-SPEC 约束（`01-UI-SPEC.md:91,140`）：保留三个文本块顺序 `Visible rows` → `Persisted value` → `Path boundaries`，**不新增第四个文本块/徽章/Toast**；可将 changed 指示并入现有文本块内容（以 UI-SPEC 文案为准，不新造面板结构）。

**view 结构与样式（`workspace_registry.rs:134-183`，逐字节选）：**
```rust
fn view(s: &App, p: &Pal) -> El {
    let scope = active_scope(s);
    let registry = s
        .kernel
        .slots
        .get(&crate::registry::WORKSPACE_REGISTRY)
        .get(&scope)
        .cloned()
        .unwrap_or_default();
    let visible = registry
        .visible()
        .into_iter()
        .map(|entry| {
            format!(
                "{} · {} · order {}",
                entry.directory, entry.title, entry.order
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let document = serde_json::to_string_pretty(&registry.to_json()).unwrap_or_default();
    col()
        .key("workspace-registry-story")
        .w(760.0)
        .padding(20.0)
        .gap(12.0)
        .fill(p.bg_base)
        .child(text(format!("Visible rows\n{}", ...)).color(p.text))
        .child(text(format!("Persisted value\n{document}")).color(p.muted))
        .child(text(format!("Path boundaries\n...")).color(p.faint))
}
```
颜色 token 固定：`p.text` / `p.muted` / `p.faint`；不使用 accent；间距 `w(760.0)`、`padding(20.0)`、`gap(12.0)` 不改（`01-UI-SPEC.md:43,91`）。Story 注册行（`:185-187`）不改 path，无需修改 `stories/order.rs`。

**Trigger / Story API 参照（`stories/mod.rs:132-162`，逐字）：**
```rust
/// A trigger beside a story: its letter, what it does, and its step.
pub struct Trigger {
    pub key: char,
    pub label: &'static str,
    pub run: Step<App>,
}

impl Trigger {
    pub const fn key(key: char, label: &'static str, run: Step<App>) -> Self {
        Self { key, label, run }
    }
}

pub const fn replay(run: Step<App>) -> Trigger {
    Trigger::key('r', "Replay", run)
}
```
`Story.variants` 注释（`stories/mod.rs:160`）：每个变体展示名和 `App::variant` 值（1–9 可选）；`playground()` 循环注册 `keys` 和 `variants`（`:310-316`）。

**注意：** Story 是 fixture 证据（fixture host `persists() == false`），不得在文案或文档中升级为真实持久化证明。

---

### `docs/changes/.../workspace-registry-v2/01-decision-remove-noop-expanded.md` (doc, static)

**Analog:** 阶段文档格式（`01-registry-core.md`）+ 设计评审冲突解决（`docs/designs/workspace-registry-v2-stage1-review.md:82-93`）+ UI-SPEC 固定文案（`01-UI-SPEC.md:142-152`）+ README 规则 7。

**文档头/状态行格式（`01-registry-core.md:1-4`，逐字）：**
```markdown
# 阶段 1：Registry 模型与持久化

**状态：已完成；真实存储重启验收转入阶段 2**  
**行为来源：** [`../workspace-registry-v2.md`](../workspace-registry-v2.md) 第 3.1 节的数据模型、登记与默认标题、路径归一与目录身份、排序字段，以及第 3.7 节的存储容错；推荐切片一。
```

**规则依据（`README.md:30`，逐字）：**
```markdown
7. 不修改原需求文档；若确需澄清行为，另写阶段决策记录并明确待用户确认项。
```

**必须写入的语义（来自 D-01/D-02/D-05 + UI-SPEC 固定文案，`01-UI-SPEC.md:150-151`）：**
- 标题：`阶段 1 决策：移除 no-op 与孤立 expanded key`
- 建议路径：`docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md`
- No-op 规则：`仅对存在的可见记录（removedAt 为空）首次有效移除才设置 removedAt、删除该目录自身 expanded key、返回 changed 并写入；重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（含存在孤立 expanded key）全部完全 no-op：不修改时间戳或任何 key、不返回 changed、不写存储`
- 普通 `remove` 永不清理孤立 `expanded` key；不新增清理 API/UI；孤立 key 清理仅列为未来另行设计的 Deferred 项。
- 正常使用时的影响说明：孤立 key 仅来自文档损坏、手工编辑或异常数据遗留，正常 UI 流程不会产生；不影响登记、重命名、排序、滚动、会话、持久化或 server 隔离；未来折叠 UI 接入后仅可能同目录重新登记沿用旧展开状态。
- 明确标注未修改原基线 `workspace-registry-v2.md`；区分证据等级。

**冲突原文参照（`workspace-registry-v2.md:127,270`，不可修改）：**
- 第 127 行附近（移除与恢复）：`重复移除、找不到或不可登记目录，移除为 no-op`
- 第 270 行（3.7 持久化）：`remove() 同时清理该目录的折叠 key`
（决策记录引用二者冲突时以只读引用形式出现，不改原文件。）

---

### `docs/changes/.../workspace-registry-v2/01-registry-core.md` (doc, static)

**Analog:** 自身章节结构与验证记录；证据矩阵来自设计评审。

**现状状态行（`01-registry-core.md:3`，需修正）：**
```markdown
**状态：已完成；真实存储重启验收转入阶段 2**  
```
按 UI-SPEC 固定文案（`01-UI-SPEC.md:146`）改为：`实现已落地；真实持久化验收待补（立即关口）`。

**现有验证记录（`01-registry-core.md:61-69`，逐字节选，保留不升级）：**
```markdown
## 验证记录

- `cargo build -p opencode-feature-workspace-registry`：通过。
- `cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --list-stories`：通过，`Workspaces/Registry`、8 个操作触发器和 3 个场景均注册。
- 无头 Story 交互：`Empty`、`Lifecycle`、`Damaged document` 均完成；...
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings`：通过。
- `pwsh scripts/web.ps1 -Check`：通过；`web clock` 检查通过。
- `bun scripts/guardrails/arch-check.mjs`：通过。...
- 真实存储重启验收尚未完成，留到阶段 2 首批真实 Registry 操作接入后执行。
```

**必须做的修订（D-05 + 设计评审 `docs/designs/workspace-registry-v2-stage1-review.md:48-68`）：**
- 状态行按上；将“真实持久化验收待补，使用现有阶段 2 入口立即补齐”。
- 在范围/完成标准/验证记录中区分三类证据：`模型/Story 证据`、`构建/检查证据`、`真实宿主证据`（`01-UI-SPEC.md:149`），不得互相升级。
- 增加证据矩阵（模板直接来自 `docs/designs/workspace-registry-v2-stage1-review.md:58-68`，列：项目 / 目前证据 / 目前能得出的结论 / 关闭条件）。
- 更新 no-op 规则表述并链接新建决策记录；移除/折叠章节写明“仅首次有效移除清理自身 `expanded` key”。
- 保留既有 build/clippy/Web/Story 记录原样及原证据等级；不删除“Story 使用 fixture 内存态，只验证模型和编码，不冒充真实 SQLite/localStorage 重启证据”（`:51`）。
- 若新增 variant 与触发器，验证记录需更新“8 个操作触发器和 3 个场景”为实际数量，并标注为模型/fixture 证据。

---

### `docs/changes/.../workspace-registry-v2/02-workspaces-navigation.md` (doc, static)

**Analog:** 自身状态行、验证记录与待 live 验收；设计评审立即关口。

**现状状态行（`02-workspaces-navigation.md:3`，逐字）：**
```markdown
**状态：实现完成，live 验收待补**  
```
保留该状态（`01-UI-SPEC.md:147`），并明确真实 native SQLite、Web localStorage、server scope 隔离与无变化不写是继续阶段 3 或新增 Registry UI 前的**立即前置关口**。

**现有待 live 验收（`02-workspaces-navigation.md:60-65`，逐字节选）：**
```markdown
## 待 live 验收

- 原生系统目录选择器和远端目录选择器的实际交互。
- 真实 `file.list` 的目录缺失、空目录可用和断线重连探测。
- 原生 SQLite / Web localStorage 的重命名、排序、滚动、移除恢复和 Registry 文档重启保持。
- 完整 guardrails 的 `tables-check` 只扫描已跟踪文件，新增 story 未 stage 时仍会误报；`private-strings` 的 2 项仍来自用户已有 `out/` 构建产物。
```

**必须补齐的立即关口（`docs/designs/workspace-registry-v2-stage1-review.md:70-78`）：**
1. Native 全流程重启（完全退出后核对标题、顺序、恢复顺序、滚动、无重复记录）
2. Web 全流程恢复（reload/重开，localStorage 文档与界面）
3. Server 隔离（两个真实 server scope，用非 local 的第二个 server；不可用两个 local 侧车）
4. 真实按变化写入（重复登记可见目录、空/未变化重命名、未改变顺序的拖拽、未改变值滚动均不写真实存储；观察真实存储文档）
5. `expanded` 与孤立 key 后置入口说明（留给阶段 5 首个真实折叠入口；本阶段不新增折叠/维护 UI）

同时保留既有构建/Story 记录及其证据等级（`:45-58` 原样保留）。

---

### `docs/changes/.../workspace-registry-v2/README.md` (doc, static)

**Analog:** 自身阶段表与规则。

**现状阶段表（`README.md:11-20`，逐字）：**
```markdown
| 阶段 | 文档 | 核心交付 | 依赖 | 状态 |
| --- | --- | --- | --- | --- |
| 1 | [Registry 模型与持久化](01-registry-core.md) | 显式登记表、路径/标题规则、变更操作、容错持久化 | 无 | 已完成 |
| 2 | [Workspaces 导航与侧栏](02-workspaces-navigation.md) | 独立模式、行 UI、登记/移除/恢复、重命名、排序、滚动、不可用态 | 阶段 1 | 实现完成，live 验收待补 |
```

**修订要求（UI-SPEC `01-UI-SPEC.md:145,148`；评审 `docs/designs/workspace-registry-v2-stage1-review.md:50`）：**
- 阶段 1 状态行改为：`实现完成，真实持久化验收待补`（UI-SPEC 固定文案）。
- 阶段 2 保持 `实现完成，live 验收待补`，并确保与立即前置关口一致。
- 在阶段表或规则区注明证据等级区分（模型/Story 证据、构建/检查证据、真实宿主证据，不得互相升级），并可指向新建决策记录。
- 不触碰原基线 `../workspace-registry-v2.md`。

---

### Live 验证证据记录（doc，位置 planner 决定）

**Analog:** `02-workspaces-navigation.md:45-65` 的“验证记录 / 待 live 验收”格式，或 `01-registry-core.md:61-69`。

**建议记录形状（按现有条目风格，中文短句 + 实际观察值）：**
- 环境：`RUNE_DIRS_ROOT=<scratch>`（隔离 DB 路径）、debug 数据目录 `rune-opencode.debug`、Web 构建方式。
- 每项基线记录：执行的操作、存储 key（native `state` 表 `name='opencode.global.dat'`, `key='workspace-registry.v1'` 或 `<scope>\0workspace-registry.v1`；Web `opencode.global.dat:workspace-registry.v1`）、观察到的 `value` / `updated_at`、重启/重载后的 UI 结果、证据等级 = `真实宿主证据`。
- 明确注明未改变 Story/build/clippy 证据等级；REG-04..07 为人工 `checkpoint:human-verify` 证据（无自动化测试、无 live UI harness）。
- 关键约束：write-behind flush（native 正常退出、Web `pagehide`）；no-op 检查需先让前次真实写入 settle 并记录 `updated_at`，再执行无变化操作确认 `updated_at`/value 不变。

---

## Shared Patterns

### 1. `changed` 门控写入（单一写入路径）
**Source:** `packages/desktop/features/workspace-registry/src/lib.rs:133-156`（`mutate`）
**Apply to:** `model.rs::remove`（只返回 `bool`，不写存储）；Story 触发器（通过 `opencode_feature_workspace_registry::{remove, ...}` 走 `mutate`）
```rust
let (result, changed) = change(&mut registry, platform, now);
if !changed {
    return result;
}
if persists && let Some(key) = storage_key(&scope) {
    storage::write_json(NAMESPACE, &key, &registry.to_json());
}
```
规则：`model.rs` 永不调用 `storage::write_json`；严格 no-op 返回 `false` 即不写、不改内存态。

### 2. Rust 早期返回 / 无 `else` 风格
**Source:** `packages/desktop/features/workspace-registry/src/model.rs:176-190`（`rename`）、`241-247`（`set_scroll_top`）；`packages/desktop/AGENTS.md`（Rust 风格约定）
**Apply to:** `model.rs::remove` 修正
```rust
if self.scroll_top == value {
    return false;
}
self.scroll_top = value;
true
```
规则：`let Some(x) = ... else { return false; };`、`if ... { return false; }`，不使用 `else`；保留既有 doc comment 风格（一句说明语义）。

### 3. Story 变体 + 触发器 + fixture 可观察性
**Source:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs:16-76,107-132,134-183`；`stories/mod.rs:132-162,310-316`
**Apply to:** `stories/shell/workspace_registry.rs` 扩展
```rust
const VARIANTS: &[(&str, usize)] = &[("Empty", 0), ("Lifecycle", 1), ("Damaged document", 2)];
const KEYS: &[Trigger] = &[
    replay(|s, _| reset(s)),
    Trigger::key('x', "Remove the first visible row", |s, _| { ... }),
    ...
];
```
规则：新增 variant 追加到 `VARIANTS` 并分配 `variant = 3`；`reset` 按 variant 构造 fixture 文档并用 `install(s, scope, &value)` 安装；触发器通过 `Trigger::key` 调用 feature adapter；`view()` 显示 `to_json()` 的 pretty JSON；不修 `stories/order.rs`（path 不变）。文案、键位与面板结构严格按 `01-UI-SPEC.md:89-107,130-141`。

### 4. Story 本地可观察状态（`thread_local! Cell`）
**Source:** `packages/desktop/apps/desktop/src/stories/timeline/command_count.rs:7,20-25`
**Apply to:** `workspace_registry.rs` 的 last-changed 指示
```rust
use std::cell::Cell;

thread_local! {
    static RUN: Cell<u64> = const { Cell::new(0) };
}
```
规则：Story 内用 `thread_local! { static LAST_CHANGED: Cell<Option<bool>> = const { Cell::new(None) }; }`；`replay/reset` 时清空；不在 `App` 上新增字段（`struct App` 有效字段上限 ≤ 94，arch-check 约束）。

### 5. 文档语义与证据等级文案
**Source:** `01-UI-SPEC.md:142-152`；`docs/designs/workspace-registry-v2-stage1-review.md:56-68`；`docs/changes/.../workspace-registry-v2/README.md:30`（规则 7）
**Apply to:** 新建决策记录 + 三个阶段文档修订 + live 证据记录
- 状态文案：阶段 1 `实现已落地；真实持久化验收待补（立即关口）`；阶段 2 `实现完成，live 验收待补`；README 阶段 1 行 `实现完成，真实持久化验收待补`。
- 证据类别：`模型/Story 证据`、`构建/检查证据`、`真实宿主证据`；保留既有记录，不升级等级。
- 规则 7：不修改原需求文档 `workspace-registry-v2.md`；澄清写独立阶段决策记录。
- 决策记录默认标题/文件名：`阶段 1 决策：移除 no-op 与孤立 expanded key` / `01-decision-remove-noop-expanded.md`。
- 文档编码：UTF-8 无 BOM（全局 AGENTS.md）。

### 6. `packages/desktop` 约束（禁止测试、cwd 规则）
**Source:** `packages/desktop/AGENTS.md`（“No tests”、“Working here”、“Explicit state machines”）
**Apply to:** 所有代码改动与验证
- 不新增 `#[test]`、`#[cfg(test)]`、`tests.rs`、mock、snapshot；arch-check 会失败。
- 所有 `cargo`/`scripts/*` 命令在 `packages/desktop` 目录执行，禁止从仓库根 `--manifest-path`。
- 改动不引入新隐式状态机；`model.rs` 现有纯函数保持 `changed: bool` 语义。
- 验证命令（RESEARCH Example D）：`cargo build -p opencode-feature-workspace-registry`、`cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings`、`cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --list-stories` / `--playground "Workspaces/Registry"`、`cargo build -p opencode-desktop`、`pwsh scripts/web.ps1 -Check`、`bun scripts/guardrails/arch-check.mjs`、`pwsh scripts/guardrails.ps1`。

---

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `docs/changes/.../workspace-registry-v2/01-decision-remove-noop-expanded.md` | doc（阶段决策记录） | static documentation | 仓库内无既有 “decision record” 文件先例；按 `README.md` 规则 7、阶段文档头格式、设计评审冲突解决与 UI-SPEC 固定文案创建 |

其余文件均有同文件或同类阶段文档作为直接模板。

## Metadata

**Analog search scope:** `packages/desktop/features/workspace-registry/src/`、`packages/desktop/apps/desktop/src/stories/`（`mod.rs`、`shell/workspace_registry.rs`、`timeline/command_count.rs`）、`packages/desktop/AGENTS.md`、`docs/changes/20261223-workspace-registry-v2-remake/`、`docs/designs/`、`.planning/phases/01-.../01-UI-SPEC.md`
**Files scanned:** 14（2 个待改代码文件 + 3 个 Rust 只读参照 + 3 个阶段文档 + 1 个基线文档 + 1 个设计评审 + 1 个 UI-SPEC + 2 个 Story 框架/先例文件 + 1 个 AGENTS.md 约束）
**Pattern extraction date:** 2026-12-24
**Tracked-source check:** `git ls-files -- <path>` 对阶段 1/2 私有实现文件（model.rs、lib.rs、path.rs、workspace_registry.rs、registry.rs）返回空——它们是未提交的 `??` 工作区文件且 `git check-ignore` 无匹配，不是 gitignored mirror；文档、`stories/mod.rs`、`stories/timeline/command_count.rs`、`packages/desktop/AGENTS.md` 均已跟踪。
