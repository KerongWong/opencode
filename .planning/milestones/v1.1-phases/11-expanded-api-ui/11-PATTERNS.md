# Phase 11: 独立孤立 expanded 维护 API 与 UI 入口 - Pattern Map

**Mapped:** 2027-01-02
**Files analyzed:** 12（1 个新 `.rs` + 9 个修改 `.rs` + 2 个修改 locale JSON）
**Analogs found:** 12 / 12（每个已存在 analog 均用 `git ls-files -- <path>` 验证为 git-tracked；未引用任何 `.gsd`/capability 镜像路径）
**Citation base:** 以下 `file:line` 均相对 `packages/desktop/`（除非以 `packages/` 或 `.planning/` 开头），为 2027-01-02 在**当前工作树**（HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`，含未提交 Phase 10 改动）用 `Read`/`rg`/`wc -l` 实测。`maintenance.rs` 为新文件（`git ls-files -- .../maintenance.rs` 为空，属预期）；`add_open.rs` 未 tracked（Phase 10），本阶段不改。

---

## 0. How the Planner Uses This Map

- **范围仅 `packages/desktop`**：不改 `packages/core`/Protocol/Server/Schema/TUI/`crates/*`（除 `crates/opencode-i18n/locales/rune/{en,zh}.json`）/pinned Rune/官方 Projects/Tabs/Sessions；零新依赖（`Cargo.toml`/`Cargo.lock` 零 diff）；零新 `struct App` 字段（用既有 `WORKSPACE_REGISTRY` slot）。
- **明确不改的文件（byte-identical）**：`features/workspace-registry/src/actions.rs`（738 行，维护不新增/修改此文件；普通 `remove`/`remove_in`/`confirm_remove`/`open_remove_dialog` 不动）、`model::remove`（`model.rs:269-290`）、`add_open.rs`、`availability.rs`、`sessions.rs`、`session_cache.rs`、`host.rs`、`path.rs`、`scroll.rs`、`waterline.rs`、`focus.rs`、`row_view.rs`、`workspace/registry/probe.rs`、`stories/mod.rs`、`stories/order.rs`、其余 locale/`zht.json`/`official/*.json`（62 个其它 rune locale 零 diff）。
- **单字模块**：新文件固定为 `features/workspace-registry/src/maintenance.rs`（无 `_`，不建 `maintenance_*` 兄弟文件/子目录；folder-shape 前缀家族安全）；`lib.rs` 增加 `pub mod maintenance;` 与 crate-root 重导出（origin: `CONTEXT.md:29`, `11-UI-SPEC.md:73`）。
- **硬性流程规则（必须写入每个 PLAN 的 guardrails）**：
  - 全局 `AGENTS.md`：**禁止 `git add` / `git commit`**（产物全部留工作树，SUMMARY 记录 `commits: 0`）。
  - `packages/desktop/AGENTS.md`：**零自动化测试**（无 `#[test]`/`#[cfg(test)]`/`tests.rs`/`*_tests.rs`/mock；不跑 `cargo test`/`bun test`）；cargo 与 `scripts/*` 命令**必须以 `packages/desktop` 为 cwd**（不得从仓库根传 `--manifest-path`）。
  - 不使用 `#[allow(dead_code)]`；feature crate 保持 `#![forbid(unsafe_code)]`（`lib.rs:8`）；`apps/desktop/src` 零 `use crate::*;` 通配；`struct App <= 94` 有效字段；所有已 tracked `.rs <= 800` 硬顶（`arch-check` Rule 8），目标 `<= 760`。
  - 不跑 `cargo fmt`/`rustfmt` 于 Story 两文件（`workspace_registry.rs`、`v11.rs`）；Story 压缩只用空白/换行合行并证明等价。
- **Researcher 关键修正（相对 CONTEXT 简写，已验证源码）**：
  1. **`entry_for_key` 不得删除**：`add_open.rs` 有 4 个活跃调用（`add_open.rs:243`、`:284`、`:431`、`:576`；`rg -n 'entry_for_key'` 实测）。04-IN-01 清理范围仅为 `with_scroll_top`、`version()` getter + 私有 `version` 字段 + decode 局部、`project::is_visible_row`（已实测零调用者）、`view.rs:232` 的 `let _ = s;`。
  2. **`State::scope_generation` 是 `pub(crate)`**（`state.rs:398-400`）：Story 位于 `apps/desktop`，不能直接调用；`open_maintenance_dialog` 需要 `generation: u64`。Planner 必须二选一并记录：(a) 推荐——在 `maintenance.rs` 增加只读公开 helper（如 `pub fn maintenance_generation(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> u64`，返回 `scope_generation(scope).unwrap_or(0)`），Story 与 view 使用真实捕获值；或 (b) 把 `State::scope_generation` 放宽为 `pub`。回退：`install` 新装的 `ScopeState::new` 固定 `generation: 1`（`state.rs:65`），可在 fixture 注释说明；但优先 (a)。
  3. **跨平台保护样本 key 必须用 `directory_key` 计算**：`normalize_posix` 不重写反斜杠（`path.rs:132` 起），POSIX 上 raw `D:\work\win-entry` 的 key 是 `D:\work\win-entry`（不是 UI-SPEC 示例字面 `D:/work/win-entry`）；Win32 上 raw `/work/posix-entry` 的 key 保持 `/work/posix-entry`。`fixture11_value` 的 `entries` 与 `expanded` 键都经 `directory_key(raw, platform)` 生成，禁止硬编码 UI-SPEC 示例串，否则孤立数变 4。
  4. **macOS 无 `pwsh`**（`command -v pwsh` 空）：canonical `pwsh scripts/guardrails.ps1` 用 `bash scripts/guardrails.sh`（`scripts/guardrails.sh` 与 `scripts/guardrails/run.mjs` 均已 tracked，14 检查）；`pwsh scripts/web.ps1 -Check`（`scripts/web.ps1:182-199`：`cargo check -p opencode-web --lib --target wasm32-unknown-unknown [--cfg rune_wasm_split]` + `bun scripts/web-clock.ts`）用 Phase 10 既有等价 `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts`（`scripts/web-clock.ts` 已 tracked；默认 package `opencode-web`）。记录为平台适配，绝不声称 `pwsh` 已运行。
  5. **Story 预算压缩顺序**：先仅空白/换行合并且证明 variants 7..10 `--tree`/readout 等价（必须在加入生产 footer 行**之前**做，否则 variants 7..10 内嵌 sidebar 预览会多出该 footer 行；见 P8）。若在 Wave B 之后做，则基线改为：variants 0..6 必须字节等价，7..10 只允许恰好新增一个 `registry-maintain-expanded` 禁用行的 delta 并诚实记录。之后再加 variant 11 helpers；保持 `v11.rs <= 520`、主 Story `<= 720`。
- **行预算（实测 2027-01-02）**：`model.rs` 407、`state.rs` 531、`lib.rs` 592、`actions.rs` 738（不动）、`view.rs` 624、`dialog.rs` 176、`project.rs` 57、`add_open.rs` 752（untracked，不动）、`workspace/registry.rs` 634、主 Story 702（**硬顶 ≤720**）、`v11.rs` 450（**硬顶 ≤520**）、`en.json` 924、`zh.json` 648。所有 touched `.rs` 目标 ≤760 / 硬顶 ≤800（新 `maintenance.rs` 建议 ≤240）。
- **建议 waves（文件不重叠）**：
  - **Wave A — 纯模型 + 保护集 + 维护门 + DialogState/overlay（feature + adapter）**：新建 `maintenance.rs`；`model.rs`（`raw_protected_keys`、`orphan_expanded_count`、`remove_orphan_expanded_keys`、IN-01 清理）；`state.rs`（`ScopeState.raw_protected`、`DialogState::MaintainExpanded` + 穷尽 helper、`State::maintenance_dialog_open`、可选 generation 公开 helper）；`lib.rs`（3 个 decode 点重建 `raw_protected`、`pub mod maintenance;` + `MAINTAIN_OVERLAY_ID` + re-export、`pub use model::{..., raw_protected_keys}`）；`project.rs`（删 `is_visible_row`）；`apps/desktop/src/workspace/registry.rs`（第三 overlay）。同 wave 保证每个 `pub(crate)` 新 helper 有 caller（clippy `-D warnings` 无 dead_code）。
  - **Wave B — UI + i18n**：`dialog.rs`（`maintenance_card` + `maintenance_view`）、`view.rs`（footer 维护入口 + `add_folder_row` 的 `let _ = s;` 清理）、`crates/opencode-i18n/locales/rune/en.json` + `zh.json`（新键必须与引用它们的 Rust 代码同 wave，因为 `t!`/`plural!` 走编译期生成的 `KEYS`/`PLURALS` 表，见 `crates/opencode-i18n/src/lib.rs:63-110`）。
  - **Wave C — Story variant 11**：先 `v11.rs` 空白/换行合行压缩 + 等价证明，再 `workspace_registry.rs` + `v11.rs` variant 11（fixture/seed/panel/trigger）；绝不 `cargo fmt`/`rustfmt`。

---

## 1. File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality | Line Budget (current → target / cap) |
|---|---|---|---|---|---|
| `features/workspace-registry/src/maintenance.rs` (NEW) | action handler / gate + dialog controller | CRUD（单次 `expanded` 键清理）+ request-response | `actions.rs` 的 `is_current`/`open_remove_dialog`/`confirm_remove`/`cancel_dialog` + `section` 风格；模块头对照 `scroll.rs` | exact（role + flow） | new → ≤240 / ≤800 |
| `features/workspace-registry/src/model.rs` | domain model / pure functions | pure transform | 自身 `decode`（`registrable` 前循环）、`remove`、`to_json`、`set_expanded` | exact（in-place extension） | 407 → ≤470 / ≤800 |
| `features/workspace-registry/src/state.rs` | state container | n/a（内存簿记）+ 穷尽 helper | 自身 `ScopeState`、`DialogState`（`state.rs:97-170`）、`rename_dialog_open`/`remove_dialog_open` | exact | 531 → ≤570 / ≤800 |
| `features/workspace-registry/src/lib.rs` | wiring / decode boundary | request-response（hydration/decode） | 自身 `install`、`hydrate_scope`（`:132-136`、`:174-178`）、模块/re-export 区（`:10-54`） | exact | 592 → ≤630 / ≤800 |
| `features/workspace-registry/src/view.rs` | component / view builder | pure render + event callback | 自身 `add_folder_row`（`:231-265`）、`quick_el` 禁用态（`:454-459`）、`sidebar` 列表内容（`:81-160`） | exact | 624 → ≤695 / ≤800 |
| `features/workspace-registry/src/dialog.rs` | component / modal card | request-response（overlay） | 自身 `remove_view`（`:100-176`）、`rename_view`（`:16-98`） | exact | 176 → ≤285 / ≤800 |
| `features/workspace-registry/src/project.rs` | utility / projection | pure filter | 自身内联过滤（`project.rs:36-42`） | exact（删除） | 57 → ≤52 / ≤800 |
| `apps/desktop/src/workspace/registry.rs` | adapter / feature registration | request-response（overlay hosting） | 自身 `RegistryFeature::register` 第二 overlay（`:601-616`）、导入区（`:11-17`） | exact | 634 → ≤660 / ≤800 |
| `apps/desktop/src/stories/shell/workspace_registry.rs` | story driver | event-driven（key triggers） | 自身 variant 10 接线（`VARIANTS:29`、`KEYS:187`、`reset:227/344/351`、panel gate `:550`） | exact | 702 → ≤706 / **≤720** |
| `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | story fixtures / panels | event-driven（trace/panel） | 自身 variant 10 区（`v11.rs:281-450`）、variant 8 seed（`:136-150`）、variant 9/10 单行密度 | exact | 450 → 先压缩再 ≤515 / **≤520** |
| `crates/opencode-i18n/locales/rune/en.json` | config / i18n catalog | static resource | 自身 `rune.registry.*` 块（`:895-923`）、`showMore.one/.other`（`:906-907`） | exact | 924 → ≤934 |
| `crates/opencode-i18n/locales/rune/zh.json` | config / i18n catalog | static resource | 自身 `rune.registry.*` 块（`:620-647`）、`showMore.other`（`:631`） | exact | 648 → ≤656 |

---

## 2. Pattern Assignments

### `features/workspace-registry/src/maintenance.rs` (NEW — gate + API + dialog controller)

**Analog 1:** `actions.rs` 的 `is_current` / `close_dialog_without_focus` / `cancel_dialog` / `open_remove_dialog` / `confirm_remove`（`actions.rs:293-297`, `:479-501`, `:514-540`, `:572-621`）

**`is_current` 读用（不要重写）**（`actions.rs:293-297`）：
```rust
pub(crate) fn is_current(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64) -> bool {
    host.registry_enabled()
        && host.active_scope() == *scope
        && host.registry().scope_generation(scope).is_some_and(|current| current == generation)
}
```

**打开弹窗单写模式（`open_remove_dialog` 先例，`actions.rs:479-501`）**：
```rust
pub fn open_remove_dialog(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64, /* ... */ return_focus: Option<String>, _tx: &mut Tx) {
    if !is_current(host, scope, generation) { return; }
    host.registry_mut().dialog = DialogState::Remove { scope: scope.clone(), generation, /* ... */ return_focus };
    // No overlay-stack focus restore: `cancel_dialog` validates scope and generation before
    // restoring `DialogState::return_focus`, including when Escape dismisses the overlay.
    host.on_overlay_opened(REMOVE_OVERLAY_ID, None);
}
```
`open_maintenance_dialog(host, scope, generation, return_focus, _tx)` 完全同序，前加 `if !maintenance_ready(host, scope) { return; }` 与 `if orphan_expanded_count(host, scope) == 0 { return; }`，设置 `DialogState::MaintainExpanded { scope: scope.clone(), generation, return_focus }` 并 `host.on_overlay_opened(MAINTAIN_OVERLAY_ID, None)`。

**写入门（`DC-10`）— 唯一写路径，绝不复用 `apply_change`**（`actions.rs:184-216` 是**禁止**调用/模仿的陷阱：`reject_until_hydrated` 会弹 `notReady` Toast、`candidate.set_scroll_top(machine_saved)`、`commit_candidate` 接受 `Booted`/`BootedDirty`）：
```rust
pub fn clean_orphan_expanded(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64) -> usize {
    if !is_current(host, scope, generation) { return 0; }                          // 1) mode off / wrong scope / stale gen
    let platform = host.host_platform();
    let persists = host.persists();                                                 // read before registry_mut (borrow)
    let (count, ready) = {                                                          // 2) read-only, NO registry_mut
        let reg = host.registry();
        let Some(ss) = reg.scopes.get(scope) else { return 0; };
        let Phase::Ready(doc) = &ss.phase else { return 0; };                       // Waiting/Booted/BootedDirty -> 0, no Toast
        let protected = protected_keys(&ss.raw_protected, doc, platform);
        (doc.orphan_expanded_count(&protected), true)
    };
    if !ready || count == 0 { return 0; }                                           // 3) 0 orphans returns BEFORE registry_mut
    let (removed, write) = {                                                        // 4) single registry_mut block
        let state = host.registry_mut();
        let Some(ss) = state.scopes.get_mut(scope) else { return 0; };
        if !matches!(ss.phase, Phase::Ready(_)) { return 0; }                       // recheck Ready
        let raw = ss.raw_protected.clone();                                         // clone before phase borrow
        let Some(doc) = ss.phase.document_mut() else { return 0; };
        let protected = protected_keys(&raw, doc, platform);                        // union live entries keys
        let removed = doc.remove_orphan_expanded_keys(&protected);                  // no sync_scroll, scroll_top untouched
        let write = if removed > 0 && persists { Some((storage_key(scope), doc.to_json())) } else { None };
        (removed, write)
    };
    if let Some((key, value)) = write { host.storage_write_json(STORAGE_NAMESPACE, &key, &value); } // 5) once, captured scope
    removed
}
```
`protected_keys(raw: &BTreeSet<String>, doc: &WorkspaceRegistry, platform: HostPlatform) -> BTreeSet<String>`：克隆 `raw`，extend `doc.entries()` 经 `directory_key(&entry.directory, platform)` 过滤非空。`orphan_expanded_count(host, scope)` 只读：`!host.registry_enabled()` → 0；`scopes.get(scope)` + `phase.document()` → `None` 返回 0；同样 `protected_keys` 后调用 `doc.orphan_expanded_count(&protected)`；不碰 `registry_mut()`/storage/slot。`maintenance_ready(host, scope)`：`host.registry_enabled()` 且 `scopes.get(scope)` 的 `phase` 为 `Phase::Ready(_)`。

**`confirm_maintenance` 顺序（照 `confirm_remove` `actions.rs:572-621`）**（`actions.rs:599-620`）：
```rust
let DialogState::MaintainExpanded { scope, generation, return_focus } = host.registry().dialog.clone() else { return; };
if !is_current(host, &scope, generation) { close_dialog_without_focus(host); return; }
close_dialog_without_focus(host);                                   // close overlay first, no focus restore yet
let _ = clean_orphan_expanded(host, &scope, generation);            // single cleanup write (0 if non-Ready/0 orphans)
let platform = host.host_platform();
let target = if is_current(host, &scope, generation) {
    match host.registry().get(&scope) {
        Some(doc) => doc.visible().first()
            .map(|entry| crate::view::workspace_header_key(&directory_key(&entry.directory, platform)))
            .or_else(|| Some("registry-add-folder-empty".to_owned())),
        None => return_focus,
    }
} else { return_focus };
if let Some(target) = target && tx.focused() != Some(target.as_str()) {
    tx.return_focus(target, tx.focus_visible());
}
```
`cancel_dialog`（`actions.rs:522-540`）已通用覆盖 Cancel/Escape/outside/Enter-on-Cancel：克隆 dialog → `dialog.overlay_id()` 早退 → `is_current` 时取 `return_focus` → `clear_dialog_state` + `on_overlay_closed` → 非当前聚焦才 `tx.return_focus`。新变体只需扩展 `DialogState` 穷尽 helper，无需改 `cancel_dialog`。

**模块头/导入风格（Analog 2：`scroll.rs:1-8` 模块文档先例；`lib.rs:56-66` 内部导入）**：不 alias、不 star import；使用 `crate::actions::{close_dialog_without_focus, is_current}`、`crate::host::{STORAGE_NAMESPACE, WorkspaceRegistryHost, storage_key}`、`crate::model::{HostPlatform, WorkspaceRegistry, directory_key, raw_protected_keys}`、`crate::state::{DialogState, Phase, ScopeState}`、`crate::{MAINTAIN_OVERLAY_ID}`、`opencode_kit::servers::ServerScope`、`rune::Tx`。无 `unwrap`/`expect`/`panic`/`assert`；无 `#[allow(dead_code)]`；无 `std::time::*`。

---

### `features/workspace-registry/src/model.rs` (domain model / pure functions)

**Analog:** 自身 `decode`（`:102-127`）、`remove`（`:272-290`）、`to_json`（`:160-167`）、`set_expanded`（`:387-396`）。

**pre-`registrable` 采集点（researcher 已核实，`registrable` 过滤在 `model.rs:114-117`）**：
```rust
// model.rs:105-126
for raw in value.get("entries").and_then(Value::as_array).into_iter().flatten() {
    let Some(mut entry) = WorkspaceEntry::from_json(raw) else { continue; };
    if let Some(platform) = platform {
        if !registrable(&entry.directory, platform) { continue; }   // <-- cross-platform records dropped here
        ...
```
新增纯函数（放 `impl WorkspaceRegistry` 外、复用私有 `WorkspaceEntry::from_json` `:22-43`；不经 `registrable`、不做 `to_json` 往返、不循环 `entry_for_key`）：
```rust
pub fn raw_protected_keys(value: &Value, platform: HostPlatform) -> BTreeSet<String> {
    value.get("entries").and_then(Value::as_array).into_iter().flatten()
        .filter_map(|raw| WorkspaceEntry::from_json(raw))
        .map(|entry| directory_key(&entry.directory, platform))
        .filter(|key| !key.is_empty())
        .collect()
}
```
`BTreeSet` 已在 `model.rs:2` import；`HostPlatform`/`directory_key` 已在 `:6` import。

**共享单谓词 + 两个纯方法**（放 `impl WorkspaceRegistry` 内，紧邻 `set_expanded` `:387-396`；`expanded` 只存 `true` 键，`:165`）：
```rust
pub fn orphan_expanded_count(&self, protected: &BTreeSet<String>) -> usize {
    self.expanded.keys().filter(|key| is_orphan_key(key, protected)).count()
}
pub fn remove_orphan_expanded_keys(&mut self, protected: &BTreeSet<String>) -> usize {
    let before = self.expanded.len();
    self.expanded.retain(|key, _| !is_orphan_key(key, protected));
    before - self.expanded.len()
}
fn is_orphan_key(key: &str, protected: &BTreeSet<String>) -> bool {
    key.is_empty() || !protected.contains(key)
}
```
只碰 `expanded`；不动 `entries`/`scroll_top`；0 时 no-op。

**`04-IN-01` 精确删除点（已实测零调用者）**：
- `with_scroll_top`：`model.rs:169-175`（`rg -n 'with_scroll_top' features apps` 仅定义处）。
- `version()` getter：`model.rs:177-179`；私有字段 `version: String` + 注释：`model.rs:73-74`；`Default` 初始化 `version: DOCUMENT_VERSION.to_owned()`：`model.rs:83`；`decode` 局部 `let version = value...` 与 struct init：`model.rs:147-151` 与 `:156`。
- **保留**：`DOCUMENT_VERSION` literal `model.rs:10`；`to_json` 的 `"version": DOCUMENT_VERSION` `model.rs:162`（JSON 输出字节不变）。`decode` 继续容忍缺失/旧/未知 version 值（删除局部后直接不读取）。
- **保留**：`entry_for_key` `model.rs:213-218`（`add_open.rs:243,284,431,576` 活跃调用）。`remove` `model.rs:269-290` byte-identical。
- 删除后 `rg -n '\bversion\b' features/workspace-registry/src` 应只剩 `DOCUMENT_VERSION` 与 `"version": DOCUMENT_VERSION`（以及 `path.rs` 等无关词如无）。

---

### `features/workspace-registry/src/state.rs` (state container)

**Analog:** 自身 `ScopeState`（`:46-84`）、`DialogState` + 穷尽 helper（`:97-170`）、`State::rename_dialog_open`/`remove_dialog_open`（`:414-420`）、`scope_generation`（`:398-400`）。

**`ScopeState` 内存字段（`state.rs:46-76`）**：
```rust
pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    // ... existing fields ...
    pub(crate) raw_protected: BTreeSet<String>,   // NEW: memory only; NOT on WorkspaceRegistry/PartialEq/to_json
}
// ScopeState::new: raw_protected: BTreeSet::new()
```
`state.rs:2` 为 `use std::collections::{BTreeMap, HashMap, HashSet};` → 加 `BTreeSet`。`WorkspaceRegistry` 派生 `PartialEq`（`model.rs:67`），`ScopeState`/`State` 无 `PartialEq`，故仅放 `ScopeState`。

**`DialogState::MaintainExpanded`（`:97-116`）+ 全部 7 个穷尽 helper（`:118-170`）**：
```rust
MaintainExpanded { scope: ServerScope, generation: u64, return_focus: Option<String> },
```
- `scope`（`:119-124`）、`generation`（`:126-131`）、`return_focus`（`:133-140`）：与 `Rename|Remove` 同臂加 `MaintainExpanded { scope, .. }` 等；
- `overlay_id`（`:142-148`）：`Self::MaintainExpanded { .. } => Some(crate::MAINTAIN_OVERLAY_ID)`；
- `is_open`（`:150-155`）：`Rename | Remove | MaintainExpanded => true`；
- `rename_edit`（`:157-162`）/`rename_edit_mut`（`:164-169`）：`None` 臂加 `Self::MaintainExpanded { .. }`。**不得用 `_` 通配**。

**`State` 公开只读 helper（`state.rs:414-420` 先例）**：
```rust
pub fn maintenance_dialog_open(&self) -> bool {
    self.dialog.overlay_id() == Some(crate::MAINTAIN_OVERLAY_ID)
}
```
**generation 访问（P9）**：`scope_generation` 在 `:398-400` 是 `pub(crate)`；推荐在 `maintenance.rs` 加 `pub fn maintenance_generation(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> u64`（内部调用 `host.registry().scope_generation(scope).unwrap_or(0)`），不改 `State::scope_generation` 可见性；若选择放宽为 `pub`，也须写入 plan/SUMMARY。

**`Phase` 只读用法（`:19-44`）**：`maintenance.rs` 用 `matches!(ss.phase, Phase::Ready(_))`；`phase.document()`（`:31-36`）用于计数，`document_mut()`（`:38-43`）用于 `registry_mut` 块内。

---

### `features/workspace-registry/src/lib.rs` (decode boundary + wiring)

**Analog:** 自身 `install`（`:76-80`）、`hydrate_scope`（`:82-213`）、模块/re-export 区（`:10-54`）、`close_stale_dialog`/`clear_disabled_state`（`:245-252`、`:257-340`）。

**模块声明与导出（`lib.rs:10-54`）**：
```rust
pub mod dialog;
pub mod host;
pub mod maintenance;      // NEW (UI-SPEC path `opencode_feature_workspace_registry::maintenance`)
pub mod model;
// ...
pub use maintenance::{
    MAINTAIN_OVERLAY_ID, clean_orphan_expanded, confirm_maintenance, maintenance_generation,
    maintenance_ready, open_maintenance_dialog, orphan_expanded_count,
};
pub use model::{DOCUMENT_VERSION, RegisterResult, WorkspaceEntry, WorkspaceRegistry, raw_protected_keys};
```
`MAINTAIN_OVERLAY_ID = "dialog.workspace_registry.maintain_expanded"` 可定义在 `maintenance.rs` 并重导出（或 `lib.rs:68-70` 常量区；保持 `RENAME_OVERLAY_ID`/`REMOVE_OVERLAY_ID` 不动）。`RENAME_OVERLAY_ID`/`REMOVE_OVERLAY_ID` 在 `lib.rs:68-69`。

**`install`（`lib.rs:76-80`）**：
```rust
pub fn install(host: &mut dyn WorkspaceRegistryHost, scope: ServerScope, value: &Value) {
    let platform = host.host_platform();
    let doc = WorkspaceRegistry::from_json_for(value, platform);
    let mut scope_state = ScopeState::new(Phase::Ready(doc));
    scope_state.raw_protected = raw_protected_keys(value, platform);
    let state = host.registry_mut();
    state.scopes.insert(scope, scope_state);
}
```
**`hydrate_scope` 两个持久化 decode 点**：
- Ready 路径 `lib.rs:131-136`（`phase_tag` `0 | 1`）：在 `host.registry_mut()` 之前算 `platform` 与 `raw_protected = raw.as_ref().map(|v| raw_protected_keys(v, platform)).unwrap_or_default()`；在 `:152` `scope_state.phase = Phase::Ready(doc);` 旁赋 `scope_state.raw_protected = raw_protected;`。
- Boot 路径 `lib.rs:173-178`（`boot && phase_tag == 0`）：同样在 `:189` `scope_state.phase = Phase::Booted(doc);` 旁赋 `scope_state.raw_protected = raw_protected;`。
- 非持久路径 `lib.rs:84-93`：无 raw `Value` → `ScopeState::new` 默认空集即可；`phase_tag == 2`（`:109-130`）`BootedDirty → Ready` 保留 boot decode 已写入的 `raw_protected`，不覆盖。
- 注意 borrow：`platform` 在 `host.registry_mut()` 前读取（`host.host_platform()` 借 `&self`）；`raw` 在 `registry_mut` 前已读入（`:132`/`:174`）。

**生命周期自动覆盖**：`close_stale_dialog`（`:245-252`）用 `dialog.scope()`；`clear_disabled_state`（`:257-340`）用 `dialog.is_open()` + `close_dialog_without_focus`；`poll_host_steps` scope-change（`:430-493`）不直接碰 drift；均经穷尽 helper 自动覆盖 `MaintainExpanded`。`after_stream`（`:364-396`）不变。

---

### `features/workspace-registry/src/view.rs` (footer maintenance entry)

**Analog:** 自身 `sidebar`（`:62-200`）、`empty_state`（`:202-229`）、`add_folder_row`（`:231-265`）、quick-new 禁用模式（`:454-459`）。

**插入位置（`view.rs:81-160`）**：`content` 在 `:81` 创建；`if visible.is_empty() { ... } else { ... content = content.child(add_folder_row::<H>(s, p)); }` 在 `:82-159`；在 `:159` 之后、构造 scroller（`:161`）之前追加唯一一行：
```rust
content = content.child(maintenance_row::<H>(s, p, &scope, generation));
```
（或把 `scope`/`generation` 在 helper 内重读；`sidebar` 已有 `scope` `:63` 与 `generation` `:66`）。这样 0 可见行时排在 `registry-empty`（含 `registry-add-folder-empty`）之后，有行时排在 `registry-add-folder-row` 之后；不加入 `focus_order`（`:497-521`）。

**footer 行几何与禁用（镜像 `add_folder_row` `:231-265` + `quick_el` `:454-459`）**：
```rust
let ready = crate::maintenance::maintenance_ready(s, &scope);
let count = if ready { crate::maintenance::orphan_expanded_count(s, &scope) } else { 0 };
let disabled = !ready || count == 0;
let label = if ready && count > 0 {
    opencode_i18n::plural!("rune.registry.maintenance.actionCount", count).to_owned()
} else { t!("rune.registry.maintenance.action").to_owned() };
let reason = if !ready { t!("rune.registry.maintenance.loading").to_owned() }
    else if count == 0 { t!("rune.registry.maintenance.noOrphans").to_owned() }
    else { opencode_i18n::plural!("rune.registry.maintenance.count", count).to_owned() };
let press_scope = scope.clone();
let mut row_el = row().key("registry-maintain-expanded").role("button")
    .label(label.clone()).help(reason.clone()).append_control_description(reason)
    .focusable(true).press_on_return()
    .w_full().h(28.0).shrink_by(0.0).px(8.0).gap(8.0).center_y().radius(6.0)
    .focus_inset(p).hover(p.hover).press(p.pressed)
    .on_press(move |s: &mut H, tx: &mut Tx| {
        if disabled { return; }
        if !crate::maintenance::maintenance_ready(s, &press_scope) { return; }
        if crate::maintenance::orphan_expanded_count(s, &press_scope) == 0 { return; }
        crate::maintenance::open_maintenance_dialog(
            s, &press_scope, press_generation, Some("registry-maintain-expanded".to_owned()), tx);
        tx.instant();
    })
    .child(icon(&ic::RESET, 16.0).color(p.icon_muted).shrink_by(0.0))
    .child(text(label).font(opencode_ui::style::UI).color(p.muted).group_color(p.text)
        .grow(1.0).shrink().min_w(0.0).dir(rune::Direction::Auto).truncate_fade());
if disabled { row_el = row_el.aria_disabled(true).opacity(0.6); }
opencode_ui::widgets::not_allowed(row_el, disabled)   // same fully-qualified style as :459
```
- **不要用 `.disabled(true)`**（pinned Rune 会移除键盘/辅助技术焦点）：footer 用 `.aria_disabled(true)`（保留 focusable）+ `.opacity(0.6)` + `not_allowed`。
- **不要调用 `.cursor(...)`/`.link`/`.selectable`**；`scripts/cursor-allow.txt` 对 `workspace-registry` 与 `stories/shell/workspace_registry*` 当前 0 条。
- **不加 `hover_group_focus()` 与 `.mt(6.0)`**（按 `CONTEXT.md:36` 锁定几何；参考 P16；`content` 已有 `gap(ROW_GAP)`）。
- `plural!` 用全限定 `opencode_i18n::plural!`（`view.rs:7` 只 import `t`）；`Direction` 用 `rune::Direction::Auto`（同 `:261`）。
- `04-IN-01` cleanup in this file：`add_folder_row` 的 `let _ = s;` `view.rs:231-232` → 参数改为 `_s` 并删该行；唯一 call site `view.rs:158`。不改其它既有视觉/几何。
- `focus_order` `:497-521` 不变；键 `registry-maintain-expanded` 无 `registry-row-` 前缀，与 `add_folder_row` 一致。

---

### `features/workspace-registry/src/dialog.rs` (confirmation card/view)

**Analog:** 自身 `remove_view`（`dialog.rs:100-176`）、`rename_view`（`:16-98`）、`not_allowed` + `.disabled(...)`（`:42-53`）。

**导入区（`dialog.rs:3-14`）**：现有 `opencode_i18n::t`、`TITLE`、`kit`、`BODY`/`DialogSize`/`Fit`/`button`/`dialog_window`/`sized_modal`、`rune::{Cx, El, Tx, col, row, spacer, text}`、`ButtonVariant`、`crate::{cancel_dialog, confirm_remove, submit_rename}`。新增可用全限定 `opencode_i18n::plural!`、`opencode_ui::widgets::not_allowed` 或把新符号加入现有 use（不 alias / 不 star import）。

**`maintenance_card`（供 Story 复用真实生产卡片）**：
```rust
pub fn maintenance_card<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El {
    let scope = s.registry().dialog.scope().cloned().unwrap_or_else(|| s.active_scope());
    let count = crate::maintenance::orphan_expanded_count(s, &scope);   // live, never stored in DialogState
    let k = kit(p);
    let title = t!("rune.registry.maintenance.title");
    let description = t!("rune.registry.maintenance.description");
    let count_text = opencode_i18n::plural!("rune.registry.maintenance.count", count);
    let cancel = button(t!("common.cancel"), ButtonVariant::Ghost)
        .on_press(|s: &mut H, tx: &mut Tx| { cancel_dialog(s, tx); tx.instant(); })
        .build(&k).key("registry-maintain-cancel").autofocus();
    let confirm = opencode_ui::widgets::not_allowed(
        button(t!("rune.registry.maintenance.confirm"), ButtonVariant::Contrast)
            .disabled(count == 0)
            .on_press(|s: &mut H, tx: &mut Tx| { crate::maintenance::confirm_maintenance(s, tx); tx.instant(); })
            .build(&k).key("registry-maintain-confirm"),
        count == 0,
    );
    col().key("registry-maintain-dialog").role("dialog")
        .label_static(title).described_by("registry-maintain-desc")
        .radius(6.0).fill(p.layer1).elevate(p.overlay).clip_soft(0.0)
        .modal_tx(true, |s: &mut H, tx: &mut Tx| { cancel_dialog(s, tx); tx.instant(); })
        .child(col().key("registry-maintain-header").w_full().padding(16.0).gap(4.0)
            .child(text(title).font(TITLE).color(p.text))
            .child(text(description).key("registry-maintain-desc").font(BODY).color(p.muted).wrap().w_full()))
        .child(col().key("registry-maintain-body").w_full().px(16.0)
            .child(text(count_text).key("registry-maintain-count").font(BODY).color(p.text).wrap().w_full()))
        .child(row().key("registry-maintain-footer").w_full().padding(16.0).gap(8.0)
            .child(spacer()).child(cancel).child(confirm))
}
```
**`maintenance_view`**：`if !s.registry_enabled() { return Vec::new(); }`；`if !matches!(&s.registry().dialog, DialogState::MaintainExpanded { .. }) { return Vec::new(); }`；`sized_modal("registry-maintain-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), maintenance_card(s, p))`（照 `remove_view` `:168-175`）。
- **非破坏性语义**：`role("dialog")` 而非 `alertdialog`；Confirm `ButtonVariant::Contrast`、**不用** `danger_surface`/`Danger`/`p.danger`/`p.warning`；不设 `.mono()`/`.single_line()`；不手写 `.w/.h` ≥380（`dialog.rs` 含 `role("dialog")`，`dialog-size.mjs` 全文件扫描 `.w/.h/.max_w/.max_h(>=380)` 与 `const *_W/_H/_WIDTH/_HEIGHT: f32 >=380` 及 `win_w - N` 字面量——新字面量仅 28/16/6/4/8，安全）。
- `DialogState` 与 `Pal`/`TITLE` 已在 `dialog.rs:3-14` import；`DialogState` 当前未 import 到 `dialog.rs`？`remove_view` `:104` 使用 `DialogState::Remove` 且 `:13` 已 `use crate::state::DialogState;`，可直接用。
- `remove_view`/`rename_view` 字节不变；`cancel_dialog`/`confirm_remove` 仍被 import，保持。

---

### `features/workspace-registry/src/project.rs` (cleanup)

**Analog:** 自身 `group_for_directories` 内联过滤（`project.rs:36-42`）。

- 删除 `pub fn is_visible_row`（`project.rs:15-21`）——`rg -n 'is_visible_row' features apps` 仅命中定义处（零调用者）。`group_for_directories` 保持自己的内联过滤 `:35-43`；imports `RegistrySession`、`HostPlatform`、`directory_key`、`ServerKey` 仍被使用，不需改 `:5-11`。

---

### `apps/desktop/src/workspace/registry.rs` (adapter overlay registration)

**Analog:** 自身 `RegistryFeature::register` 的第二 overlay（`:601-616`）、导入区（`:11-17`）、`registry_mode`（`:45-47`）、`WORKSPACE_REGISTRY` slot（`:29`）。

**导入（`:11-17`）**：`dialog::{maintenance_view, remove_view, rename_view}`；根导入列表加 `MAINTAIN_OVERLAY_ID`（与 `REMOVE_OVERLAY_ID, RENAME_OVERLAY_ID` 同组；注意保持不 alias、不 star）。
**在 `:616` Remove overlay 之后追加第三注册（`RegistryFeature::register` `:583-633`）**：
```rust
builder.register_overlay(
    OverlayRegistration::<App>::new(MAINTAIN_OVERLAY_ID)
        .with_is_open(|s| {
            registry_mode(s)
                && s.kernel.slots.get(&WORKSPACE_REGISTRY).maintenance_dialog_open()
        })
        .with_render(crate::overlays::layer::ACTION_DIALOG, |s, cx| {
            let p = &crate::palette::pal(s.dark(cx));
            maintenance_view(s, p, cx)
        })
        .above(REMOVE_OVERLAY_ID)
        .with_dismiss(|s, tx| opencode_feature_workspace_registry::cancel_dialog(s, tx)),
);
```
不新增 `App` 字段；不改 `add_setup`/`add_close`/`schedule`（`:617-632`）；不改 `probe.rs`。

---

### `apps/desktop/src/stories/shell/workspace_registry.rs` (story driver)

**Analog:** 自身 variant 10 接线。

- `VARIANTS`（`:18-30`）在 `("Add auto-open", 10),`（`:29`）后追加 `("Orphan maintenance", 11),`（+1；索引 0..=10 字节不变）。
- `KEYS`（`:45-188`）在 `'i'` 行（`:187`）后追加：
  ```rust
  Trigger::key('j', "Run orphan maintenance scenarios", |s, _| v11::advance_maintenance(s)),
  ```
  `'j'` 未占用（现有 `r` replay + `a,d,x,t,b,g,u,n,f,h,m,q,o,e,s,c,l,y,v,p,w,i`；见 `:45-188`）。+1。
- `fn reset`（`:223` 起）：`v11::reset(s);` 在 `:227`（已有，不改）；value match `:248` 的 arm `:344` 原位改 `7 | 8 | 9 | 10 | 11 => v11::fixture_value(s),`（+0）；`install` 在 `:348`；seed 调用在 `:349-351`（8/9/10），在 `:351` 后加 `if *s.fixture_run.variant == 11 { v11::seed_fixture11(s); }`（+1；或与 variant 10 合行省 1 行，但保持既有 8/9/10 行字节不变更安全）。
- panel gate `:550` 原位扩为 `... || *s.fixture_run.variant == 11 {`（+0）；`:551` `v11::panel` 不变；`Evidence` 文本 `:553-557`（`text("Evidence\nModel/Story evidence only — in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.")` 位于 `:554`）字节不变，在 `v11::panel` 之后渲染。
- 总计净增约 +3（`VARIANTS` +1、`KEYS` +1、seed +1）→ 702 + 3 = 705 ≤ 706 ≤ 720。若需继续压缩只做仅空白/换行合并并证明 `0..10` 等价；不 `cargo fmt`/`rustfmt`。
- 不得修改 `VARIANTS[0..=10]` 与现有 `KEYS` 字节；`stories/mod.rs`/`stories/order.rs` 零 diff。

---

### `apps/desktop/src/stories/shell/workspace_registry/v11.rs` (story fixtures / panels)

**Analog:** 自身 variant 10 区（`v11.rs:281-450`）、variant 9 区（`:208-280`）、variant 8 seed（`:136-150`）、`thread_local!` 块（`:7-22`）、dispatch（`:26-50`）。

**先空白/换行 only 压缩（加 variant 11 之前）**：
- 现有文件 450 行、17 空行、大量单行密集 helper（`:30-130`、`:281-450`）。压缩只允许合并空白/换行（字符串/字符字面量内部不变），并用同一命令导出 variants 7..10 的 `--tree`/readout 等价证明（在 footer 加入前做，见 §0 P8；若在 Wave B 后做则记录仅 footer 行 delta）。
- 绝不运行 `cargo fmt`/`rustfmt`；不新建兄弟 helper 文件（全部留在 `v11.rs`）；最终 `v11.rs <= 520`（建议 ≤510）。
- 压缩后 `reset`（`:34`）等现有行保持语义/输出不变。

**新增 variant 11 接线**：
- `thread_local!`（`:7-22`）：新增如 `static MAINT_DEMO_STEP: Cell<usize> = const { Cell::new(0) };`（及可选 note）；`reset`（`:34`）追加 `reset11();`（或 `MAINT_DEMO_STEP.set(0);`），全部新 static 必须在 `reset11()` 清理。
- `fixture_value`（`:26-32`）：首行分派区加 `if *s.fixture_run.variant == 11 { return fixture11_value(s); }`（与 10/9/8 同款）。
- `panel`（`:38-50`）：加 `if *s.fixture_run.variant == 11 { return panel11(s, p); }`。
- `pub(super) fn advance_maintenance(s: &mut App)`：首行 `if *s.fixture_run.variant != 11 { return; }`（其他 variant 按 `'j'` 完全 no-op）；循环 stage（如 0..=2）：0 初始 N=3 closed dialog；1 调真实 `open_maintenance_dialog(s, &scope, generation, Some("registry-maintain-expanded".to_owned()), &mut tx)`；2 调真实 `confirm_maintenance(s, &mut tx)`（count→0、footer disabled、dialog 关闭、焦点回 header/empty add）；用 `let mut tx = rune::Tx::default();`（Story stage 持有焦点；不依赖真实焦点断言）。
- `seed_fixture11(s)`：首行 `if *s.fixture_run.variant != 11 { return; }`；`let scope = s.active_server_scope();`；**先** `let _ = opencode_feature_workspace_registry::prepare(s, 0.0);` **再** `seed_availability_for_fixture(s, &scope, vec![(unav_key, RowAvailability::Unavailable)])`（顺序照 `seed_fixture` `:139-140`；P13）；`unav_key = directory_key(&unav_dir, platform)`；`reset11();`。
- `fixture11_value(s)`（照 `fixture10_value` `:283-289` / `fixture9_value` `:216-217`）：`let platform = s.host_platform();` 所有 key 经 `directory_key(raw, platform)` 计算：
  - 可见 `alpha`（POSIX `/work/alpha`，Win32 `D:\work\alpha`；`order: 0, createdAt: 10`）→ 保留；
  - 已移除 `beta`（`order: 1, createdAt: 20, "removedAt": 30`）→ 保留（Definition A 证明）；
  - 可见 `unav`（`order: 2, createdAt: 30`，由 `seed_fixture11` 置 `RowAvailability::Unavailable`）→ 保留；
  - 跨平台 raw 记录：POSIX raw `"D:\\work\\win-entry"`（合法 `from_json`、`registrable` false on Darwin/Linux），Win32 raw `"/work/posix-entry"`（`registrable` false on Win32），`order: 3, createdAt: 40` → decode 丢弃但 `raw_protected_keys` 保留其 `directory_key`；`expanded` 键用该计算值（**不要硬编码 `D:/work/win-entry`**，P1）；
  - 真孤立 `gamma` 键、`""` 键、无记录 `"relative/path"` 键 → 均 `true`，预期计数 3；`"scrollTop": 12`；`"version": "workspace-registry.v1"`；
  - 通过 `install(s, scope, &value)` 安装（主 Story `reset` 的 `:348` 已做），确保 `raw_protected` 从 raw 建立（P13）。
- 纯 trace helpers（照 `ao1..ao6` `:323-437` 与 `wl1..wl6`）：本地 `WorkspaceRegistry::from_json_for(&raw, platform)` + `raw_protected_keys(&raw, platform)` + union live `doc.entries()` keys，展示：
  1. 保留 vs 移除键列表（retained 含 `alpha`/`beta`/`unav`/跨平台 key；removed 含 `gamma`/`""`/`relative/path`）；
  2. 跨平台 pre-`registrable` 保护样本（raw 记录被 `registrable` 丢弃但 key 保留在 `expanded`）；
  3. 执行前后 `entries`/`removedAt`/`scrollTop`/`version` JSON 字符串字节等价；
  4. 第二次运行 `changed=false`（count 0 / removed 0）且文档字节等价；
  5. 普通 `remove` no-op 矩阵（在包含孤立键的副本上以**显式 directory 参数**调用真实 `remove`：`beta` 已移除 → false、`""`/`"   "`/`"relative/path"` → false、`gamma` 无匹配 → false 且孤立 `gamma` key 保留、首次 `alpha` → true 只设 `alpha.removedAt` 并只删 `alpha` expanded key、再次 `alpha` → false 且字节等价；**不要依赖主 Story `'x'` 连按两次**，见 P10）。
  无 `unwrap()`/`expect()`/`panic!`/`assert!`；只读内存 fixture；不点击 quick-new/session 行。
- `panel11(s, p)`（照 `panel10` `:438-450` / `panel8` `:199-207`）：根 `col().key("registry-maintenance-v11").w_full().gap(8.0).child(trace).child(preview)`；trace group `col().key("registry-maintenance-trace").w_full().gap(8.0).role("group").label("Orphan maintenance trace, model/Story fixture, persists() == false")` + 标题 `"Orphan maintenance trace (model/Story evidence only)"`（`p.text`）；row 读数 `.wrap().w_full().color(p.muted)`，detail `.color(p.faint)`；live preview group `.key("registry-maintenance-live-preview")...label("Live in-memory maintenance fixture preview, persists() == false")` + 标题 `"Live in-memory maintenance fixture preview (persists() == false)"`；sidebar 预览 `col().key("registry-maintenance-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))`（不带 `role("dialog")`）；内联卡片预览容器 `col().key("registry-maintenance-dialog-preview").w_full().gap(8.0)` 在 `s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY).maintenance_dialog_open()` 为 true 时渲染 `opencode_feature_workspace_registry::dialog::maintenance_card(s, p)`（真实生产卡片，不画副本；容器自身不带 `role("dialog")`）；安全提示文本精确用 `11-UI-SPEC.md:198` 固定串，`p.faint`。全部观察文本不 `.mono()`、不 `.font(...)`、不加 `.clip_soft(0.0)`。
- `open_maintenance_dialog` 所需 generation 经 `maintenance::maintenance_generation(s, &scope)`（推荐）或 `State::scope_generation` 放宽后读取；不要硬编码 fixture 常量除非 plan 记录回退理由（P9）。

---

### `crates/opencode-i18n/locales/rune/en.json` / `zh.json` (i18n catalogs)

**Analog:** 既有 `rune.registry.*` 块（`en.json:895-923`、`zh.json:620-647`）；plural 先例 `en.json:906-907`（`showMore.one`/`showMore.other`）与 `zh.json:631`（仅 `showMore.other`）。

- 插入位置：`en.json:917`（`"rune.registry.remove.description"`）之后、`:918`（`"rune.registry.notReady.title"`）之前；`zh.json:641` 之后、`:642` 之前。保留合法 JSON 逗号；UTF-8 no BOM。
- 精确值（`11-UI-SPEC.md:161-172`，逐字不差）：
  - en 10 keys：`rune.registry.maintenance.action`、`.actionCount.one`、`.actionCount.other`、`.title`、`.description`、`.count.one`、`.count.other`、`.confirm`、`.noOrphans`、`.loading`。
  - zh 8 keys：`action`、`actionCount.other`、`title`、`description`、`count.other`、`confirm`、`noOrphans`、`loading`。
- `plural!` 权威语义（`crates/opencode-i18n/src/lib.rs:83-110`）：`plural!("base", count)` → `plural_key!("base")`（`PluralKey::named(PLURALS, key)`）+ `plural_text`；传基础键名（无 `.one`/`.other`）；`t!` 编译期 `key!` 检查（`:63-71`）。`tables-check`（`scripts/guardrails/tables-check.mjs:196-242`）校验每个非 en 键要么存在 `en.json`，要么是 en 中 plural stem 的合法 `.zero|one|two|few|many|other` 兄弟键——因此 zh 只写 `.other` 合法，en 必须 `.one` + `.other`。
- 其余 62 个 rune locale、`zht.json`、`locales/official/*.json` 零 diff；组件内无硬编码中英文产品句。

---

## 3. Shared Patterns（跨文件横切）

### 3.1 纯模型谓词 + pre-`registrable` 保护集（DC-20 / ORM-02/03）
**Source:** `model.rs:22-43`（私有 `WorkspaceEntry::from_json`）、`model.rs:102-127`（`decode` 的 `registrable` 过滤点）、`model.rs:133-146`（`expanded` decode 只留 true 并 normalize key）。
**Apply to:** `model.rs`、`maintenance.rs`、`lib.rs`（raw 重建）、Story variant 11。
- `protected = raw_protected ∪ live doc.entries() keys`；孤立谓词唯一：`key.is_empty() || !protected.contains(key)`；计数/弹窗显示/实际移除共享同一谓词。
- 禁止用 `doc.entries()`/`visible()` 单独做差集；禁止把保护集放进 `WorkspaceRegistry`/`PartialEq`/`to_json`；禁止用 `entry_for_key` 逐键 O(K×E) 分类。

### 3.2 内存-only `ScopeState` 字段 + decode 点重建
**Source:** `state.rs:46-76`（`ScopeState` + 单构造器 `ScopeState::new`，`generation: 1` `:65`）；`lib.rs:76-80`、`:131-136`/`:152`、`:173-178`/`:189`。
**Apply to:** `state.rs`、`lib.rs`。
- 仅 3 个 decode 点重建：`install`、hydrate ready、hydrate boot；非持久/`Waiting` 空集；`BootedDirty→Ready`（`:109-130`）保留 boot 已捕获值；新 `register` 记录键执行时由 live union 保护，不逐 action 同步。

### 3.3 专用 `Phase::Ready` 单写门 + 禁止 `apply_change`（DC-10 / ORM-05/06）
**Source:** `actions.rs:293-297`（`is_current`）、`actions.rs:184-262`（**禁止**复用的 `apply_change`/`commit_candidate`：`reject_until_hydrated` Toast + `set_scroll_top` + `Booted`/`BootedDirty` deferred）、`actions.rs:514-520`（`close_dialog_without_focus`）、`host.rs:185-194`（`storage_key`，lib 重导出 `lib.rs:46`）。
**Apply to:** `maintenance.rs`、`dialog.rs`、Story。
- 读取 `persists()`/`host_platform()` 在 `registry_mut()` 前（P5）；块内 clone `raw_protected` 再借 `phase.document_mut()`；`(removed, write)` 移出块后单次 `storage_write_json`；不调用 `sync_scroll`、不动 `scroll_top`/`scroll` machine；0 孤立在 `registry_mut()` 前返回（零 slot bump）；`persists()==false` 仅内存 doc 更新；永不遍历其它 scope。

### 3.4 `DialogState` 穷尽 helper + overlay 生命周期
**Source:** `state.rs:97-170`（7 个穷尽 helper）、`state.rs:414-420`（`*_dialog_open`）、`actions.rs:522-540`（`cancel_dialog`）、`lib.rs:245-252`（`close_stale_dialog`）、`lib.rs:257-340`（`clear_disabled_state`）、`add_open.rs:442,585`、`focus.rs:338,438` 读 `is_open`/`Closed`。
**Apply to:** `state.rs`、`maintenance.rs`、adapter。
- 新变体 `MaintainExpanded { scope, generation, return_focus }`（**不存 count**）；不写 `_` 通配；`is_open`/`overlay_id`/`scope`/`generation`/`return_focus` 在所有消费点自动生效；`MAINTAIN_OVERLAY_ID = "dialog.workspace_registry.maintain_expanded"`；overlay `.above(REMOVE_OVERLAY_ID)`、`registry_mode` gate、`.with_dismiss(cancel_dialog)`、`on_overlay_opened(MAINTAIN_OVERLAY_ID, None)`（不把焦点交给 overlay 栈，`cancel_dialog` 校验 scope/generation 后恢复 `return_focus`）。

### 3.5 Footer 动作行几何 + `aria_disabled` 禁用语义（ORM-07/08 / DC-21）
**Source:** `view.rs:231-265`（`add_folder_row` 几何/文字样式）、`view.rs:454-459`（`disabled`/`opacity(0.6)`/`append_control_description`/`not_allowed` 模式）、`view.rs:497-521`（`focus_order` 不包含 footer）。
**Apply to:** `view.rs` 新 `maintenance_row`。
- `row().key("registry-maintain-expanded").role("button")`、`.focusable(true).press_on_return()`、`.focus_inset(p)`、`.hover(p.hover).press(p.pressed)`、`.w_full().h(28.0).shrink_by(0.0).px(8.0).gap(8.0).center_y().radius(6.0)`；图标 `ic::RESET` 16pt `p.icon_muted`；文字 `opencode_ui::style::UI` `p.muted`/`group_color(p.text)` `.grow(1.0).shrink().min_w(0.0).dir(Direction::Auto).truncate_fade()`。
- 禁用：`.aria_disabled(true)` + `.opacity(0.6)` + `not_allowed(row, disabled)`；**不用 `.disabled(true)`**；`.on_press` 回调首行重检 `disabled`/`maintenance_ready`/`orphan_expanded_count > 0`（Rune 辅助功能 press 可能绕过 disabled），与 API 层双保险；不新增 `.cursor`。

### 3.6 模态卡片 + 非破坏性 Confirm（ORM-09）
**Source:** `dialog.rs:100-176`（`remove_view` 卡片结构/`sized_modal`/`dialog_window`）、`dialog.rs:35-53`（Cancel Ghost + `.autofocus()`、Save `.disabled(...)` + `not_allowed`）、`dialog.rs:3-14`（导入）。
**Apply to:** `dialog.rs` `maintenance_card`/`maintenance_view`、Story 内联卡片。
- `sized_modal("registry-maintain-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), card)`；`role("dialog")`、`label_static(title)`、`described_by("registry-maintain-desc")`、`.radius(6.0).fill(p.layer1).elevate(p.overlay).clip_soft(0.0).modal_tx(true, cancel)`；Cancel Ghost `.autofocus()`；Confirm Contrast、count==0 `.disabled(true)` + `not_allowed`；无 `danger_surface`/`Danger`/`alertdialog`/`p.danger`/`p.warning`；无自定义宽高 ≥380（`dialog-size.mjs` 正则）。

### 3.7 i18n `t!` / `plural!` 与 catalog 检查
**Source:** `crates/opencode-i18n/src/lib.rs:63-110`；`en.json:906-907`、`zh.json:631`；`scripts/guardrails/tables-check.mjs:196-242`。
**Apply to:** `en.json`、`zh.json`、`view.rs`、`dialog.rs`。
- 新产品句全部 `t!`/`plural!`；仅 en/zh；plural base 传无后缀键；en 必须有 `.one` + `.other`，zh 可仅 `.other`；未知键/sibling 规则由 `tables-check` 强制。

### 3.8 Story append-only + 压缩 + `thread_local!` reset + 证据标签
**Source:** 主 Story `:18-30`（`VARIANTS`）、`:45-188`（`KEYS`）、`:223-227`（`reset`）、`:248/344/348-351`（fixture/seed）、`:550-557`（panel gate + `Evidence`）；`v11.rs:5-50`（导入/`thread_local!`/dispatch）、`:136-150`（variant 8 seed 顺序）、`:281-450`（variant 10 单行 trace/panel）。
**Apply to:** 主 Story、`v11.rs`。
- 只在末尾追加；`VARIANTS[0..=10]`/现有 `KEYS`/`Evidence` 字节不变；`advance_maintenance`/`seed_fixture11`/`fixture_value`/`panel` 首行 variant 守卫；全部新 `thread_local!` 在 `reset(s)`/`reset11()` 清；无断言/无 `unwrap`/`expect`/`panic`/`unreachable`/无网络/无真实存储写；读数与标签显式 `persists() == false` + model/Story only；不点击 quick-new/session 行；不 `.mono()`/`.font(...)`/`.clip_soft(0.0)`；预览 `.h(240.0)`；`v11.rs <= 520`、主 Story `<= 720`；不 `cargo fmt`/`rustfmt`；不新增 Story 文件/`order.rs` 条目。

### 3.9 验证命令（cwd = `packages/desktop`；macOS 无 `pwsh`）
- `cargo build -p opencode-desktop --offline`（或 `cargo check -p opencode-desktop --offline` 迭代；最终 build 一次）
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`（零 `#[allow(dead_code)]`；`unwrap_used`/`expect_used` 生效）
- `bash scripts/guardrails.sh`（替代 `pwsh scripts/guardrails.ps1`；14/14；已 tracked，含 arch-check/file-size/folder-shape/dialog-size/tables-check/cursor-allow/text-clip/private-strings 等）
- `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts`（替代 `pwsh scripts/web.ps1 -Check`；见 `scripts/web.ps1:182-199` 与 `scripts/web-clock.ts:1-5`；记录平台适配）
- 手动只读 untracked `.rs` 检查（`maintenance.rs` 新文件不在 guardrails 的 `git ls-files` 扫描内）：`wc -l <= 800`、无 `#[test]`/`cfg(test)`、无 `use crate::*`、无 `#[allow(dead_code)]`、无 `std::time::Instant`/`SystemTime::now`、单字文件名无 `maintenance_*` 兄弟、`rg` 复核 `entry_for_key` 仅 `model.rs`+`add_open.rs` 命中、`with_scroll_top`/`is_visible_row`/WorkspaceRegistry `.version()` 零命中。
- 不跑 `cargo test`/`bun test`；不 `git add`/`git commit`；`git diff --cached --name-only` 保持空。

### 3.10 Forbidden tokens（planner 写入每个 PLAN 的禁止清单）
`#[allow(dead_code)]`、`#[test]`、`#[cfg(test)]`、`use crate::*;`、`as` 导入别名、star import、`.cursor(`、`.link`、`.selectable`、`.mono()`、hex/`rgb`/`rgba` 颜色字面量、`std::time::Instant`/`SystemTime::now`、`p.danger`/`danger_surface`/`ButtonVariant::Danger`/`role("alertdialog")`（维护 UI）、footer 入口 `.disabled(true)`、维护路径的 `apply_change`/`sync_scroll`/`commit_candidate`、组件内硬编码中英文产品句、`unwrap`/`expect`/`panic`/`assert`/`todo`/`dbg`（Story 与 feature 新代码）、新建 `struct App` 字段、`Cargo.toml`/`Cargo.lock` 改动。

---

## 4. Partial Matches / New Constructs With No Direct Analog

这些是子构造/新入口，目标无同形现成代码；planner 按 analog 组合，不凭空发明：

| Construct | File | Nearest Analog | 组合方式 |
|---|---|---|---|
| `raw_protected_keys(&Value, HostPlatform)` 自由函数 | `model.rs` + `lib.rs` re-export | 私有 `WorkspaceEntry::from_json`（`model.rs:22-43`）+ `decode` 循环（`model.rs:105-126`）+ `apply_order` 的 `visible_keys` 收集（`model.rs:312-317`） | 必须在 `model.rs` 内以访问私有 `from_json`；不经 `registrable`；结果 `BTreeSet<String>`；`lib.rs` `pub use model::{..., raw_protected_keys}` 供 Story/lib 使用 |
| `maintenance.rs` 支持集/门 API | `maintenance.rs`（新） | `actions.rs` `is_current`/`open_remove_dialog`/`confirm_remove`/`cancel_dialog` + `availability.rs` 只读 helper 风格（`availability.rs:544-549`） | 私有 `protected_keys` helper；公开 `maintenance_ready`/`maintenance_generation`/`orphan_expanded_count`/`clean_orphan_expanded`/`open_maintenance_dialog`/`confirm_maintenance`；不复制 `apply_change`；所有 `registry_mut()` 仅单次且在 read-only 计数 >0 之后 |
| Story 读取 scope generation 的公开路径 | `state.rs` 或 `maintenance.rs` | `State::scope_generation`（`state.rs:398-400`，`pub(crate)`）+ `State::*_dialog_open`（`:414-420`） | 推荐 `maintenance_generation(host, scope)` 公开只读包装；次选放宽 `State::scope_generation` 为 `pub`；Story `advance_maintenance` 用它传 `open_maintenance_dialog`（P9） |
| 第三 overlay 注册 | `apps/desktop/src/workspace/registry.rs` | 第二 overlay `REMOVE_OVERLAY_ID`（`:601-616`） | 同形复制，改 ID、`maintenance_dialog_open()`、`maintenance_view`、`.above(REMOVE_OVERLAY_ID)`；`registry_mode` gate 与 `cancel_dialog` dismiss 同前 |
| footer 维护行 | `view.rs` | `add_folder_row`（`:231-265`）+ quick-new 禁用（`:454-459`） | 常驻在 if/else 之外；`aria_disabled` + `opacity(0.6)` + `not_allowed`；`plural!` 计数文案；on_press 重检 + API 双保险；无 `hover_group_focus`/`.mt(6.0)`（P16） |
| `maintenance_card` 独立可复用卡片 | `dialog.rs` | `remove_view` 卡片 `col()`（`:129-167`）与 `sized_modal`（`:168-175`） | 从 `remove_view` 结构抽出；`maintenance_card` 返回卡片 `El`，`maintenance_view` 包 `sized_modal`；Story 直接调用 `maintenance_card`（唯一真实卡片，无副本） |
| Variant 11 纯 trace + live preview | `v11.rs` + 主 Story | variant 10 `ao1..ao6`/`panel10`（`v11.rs:281-450`）+ variant 8 `seed_fixture` 顺序（`:136-150`）+ variant 9 trace | 全部放 `v11.rs`；`fixture11_value` 跨平台 key 计算；seed 先 `prepare` 再 `seed_availability_for_fixture`；trace 用真实 `raw_protected_keys`/`orphan_expanded_count`/`remove_orphan_expanded_keys`/`remove` 显式目录；panel 渲染真实 `view::sidebar`（`h(240.0)`）与条件 `maintenance_card` |

---

## 5. Assumptions Recorded（planner 应在 PLAN/SUMMARY 中保留或显式裁决）

1. **模块可见性**：采用 `pub mod maintenance;` + crate-root `pub use maintenance::{...};`（满足 `11-UI-SPEC.md:73` 的 `opencode_feature_workspace_registry::maintenance` 路径与 CONTEXT 的根重导出）。若 planner 选择私有 `mod maintenance;` 仅根重导出，需确认 Story 不直接走 `::maintenance::` 路径。
2. **generation 访问**：新增公开 `maintenance_generation(host, scope) -> u64`（推荐），不改 `State::scope_generation` 可见性；若放宽为 `pub`，记录为内部 API 调整。Story 不依赖硬编码 generation，除非记录回退理由（P9）。
3. **`maintenance.rs` 内部 helper 精确命名/签名**（`maintenance_ready(host, scope)`、`orphan_expanded_count(host, scope)`、`clean_orphan_expanded(host, scope, generation)`、`open_maintenance_dialog(..., _tx)`、`confirm_maintenance(host, tx)`、`maintenance_generation`）为 planner 裁量；行为边界由 CONTEXT/UI-SPEC 锁定。
4. **跨平台 fixture raw 路径**：POSIX raw `"D:\\work\\win-entry"`（Rust 字符串字面），Win32 raw `"/work/posix-entry"`；所有 `expanded` key 经 `directory_key(raw, platform)`；不硬编码 UI-SPEC 示例 `D:/work/win-entry`。预期孤立数 3（`gamma`/`""`/`relative/path`），可见行 2（`alpha`/`unav`）。
5. **footer 几何**：按 `CONTEXT.md:36` 不加 `hover_group_focus()`、不加 `.mt(6.0)`；`content` 的 `gap(ROW_GAP)` 提供间距；视觉人工验收保持 `pending (manual/human-attended)`（P16）。
6. **Story variant 11 内联卡片预览时机**：默认首帧渲染 trace + sidebar 预览；`maintenance_card` 在 `maintenance_dialog_open()` 为 true（`'j'` stage 1）时渲染；Story 用 `Tx::default()` 调真实 API，不依赖真实焦点；P15 证据分级（`persists() == false`、model/Story only）。
7. **`pwsh` 缺失**：用 `bash scripts/guardrails.sh` 与 wasm `cargo check --offline` + `bun scripts/web-clock.ts`；记录为平台适配；不声称 `pwsh` 运行。
8. **`version` 字段清理**：删除私有字段后 `WorkspaceRegistry::PartialEq` 不再比较 decoded version（JSON 输出仍 `"version": "workspace-registry.v1"`）；`from_json` 继续容忍 missing/old/unknown version。
9. **`entry_for_key` 保留**：Phase 10 `add_open.rs` 有 4 处调用；SUMMARY 记录其不在 04-IN-01 删除范围。
10. **未 tracked 文件盲区**：`maintenance.rs` 与 `add_open.rs` 不在 `git ls-files` 的 guardrail 扫描内，必须跑手动只读检查（§3.9）。

---

## 6. Metadata

**Analog search scope:** `packages/desktop/features/workspace-registry/src/`（全部 20 个模块文件）、`packages/desktop/apps/desktop/src/workspace/registry.rs`、`packages/desktop/apps/desktop/src/stories/shell/workspace_registry.{rs, /v11.rs}`、`packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json`、`packages/desktop/crates/opencode-i18n/src/lib.rs`、`packages/desktop/scripts/{guardrails.sh,web.ps1,web-clock.ts,guardrails/}`。
**Files scanned:** 20（feature）+ 1（adapter）+ 2（Story）+ 2（locale）+ 1（i18n lib）+ 5（scripts/guardrails 入口）；已存在 analog 路径全部经 `git ls-files -- <path>` 验证 tracked（`add_open.rs` 除外，Phase 10 untracked；`maintenance.rs` 尚不存在）。
**Pattern extraction date:** 2027-01-02
**Line counts（实测 `wc -l`）:** `model.rs` 407、`state.rs` 531、`lib.rs` 592、`actions.rs` 738（不动）、`view.rs` 624、`dialog.rs` 176、`project.rs` 57、`add_open.rs` 752（untracked，不动）、`workspace/registry.rs` 634、主 Story 702、`v11.rs` 450、`en.json` 924、`zh.json` 648。
**Tracking verification:** `model.rs`/`state.rs`/`lib.rs`/`actions.rs`/`view.rs`/`dialog.rs`/`project.rs`/`actions.rs`/`registry.rs`/Story 两文件/`en.json`/`zh.json`/`scripts/*` 均 `git ls-files` 非空；`maintenance.rs` 新文件待创建；`add_open.rs` untracked（Phase 10）。
**Key source check results (rg):** `entry_for_key` → `model.rs:214` + `add_open.rs:243,284,431,576`（保留）；`with_scroll_top` → 仅 `model.rs:171`；`is_visible_row` → 仅 `project.rs:16`；`\.version\(\)` 在 feature 内仅 `model.rs:177`（capability 无关命中在其它 crate，非 `WorkspaceRegistry`）；`scope_generation` 定义 `state.rs:398`（`pub(crate)`）。
