# Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver - Pattern Map

**Mapped:** 2027-01-01
**Files analyzed:** 12（1 个新 `.rs` + 11 个修改 `.rs`）
**Analogs found:** 12 / 12（每个 primary analog 均经 `git ls-files -- <path>` 验证为 git-tracked；未使用任何 `.gsd`/capability 镜像路径）
**Citation base:** 以下 `file:line` 均相对 `packages/desktop/`（除非以 `packages/` 或 `.planning/` 开头），为 2027-01-01 在**当前工作树**用 `Read` 实测；行数为 `[System.IO.File]::ReadAllLines($f).Length` 实测值。`add_open.rs` 新文件目前未 tracked（`git ls-files -- .../add_open.rs` 为空），属预期；所有被引用 analog 均已 tracked。

---

## 0. How the Planner Uses This Map

- **范围仅 `packages/desktop`**：不改 `packages/core`/Protocol/Server/Schema/TUI/`crates/*`/pinned Rune/官方 Projects/Tabs/Sessions；零新依赖；零新 `struct App` 字段（用 `StateSlots`/既有槽）；零新 i18n 键/Toast/Dialog。
- **零自动化测试**、零 `#[allow(dead_code)]`、零 `git add`/`git commit`。验证走 build / feature clippy `-D warnings` / `scripts/web.ps1 -Check` / `scripts/guardrails.ps1` 14/14 / 手动只读 untracked `.rs` 检查 / Story 与真机合成观测。
- **单字模块**：新文件固定为 `packages/desktop/features/workspace-registry/src/add_open.rs`（无 `_`，不建 `add.rs`/`add/`/其它 `add_*.rs`）；`lib.rs` 增加 `mod add_open;` 与 crate-root re-export（Story 需要 `pub` 的类型/函数）。
- **核心纯机 + 边缘 runner 拆分**（照抄 `scroll.rs` 模式）：`transition_add_open` 零 I/O/`Tx`/clock/storage；`add_open::poll` 在 `after_stream` 内运行，effects 在 drop `RefCell` borrow 后执行。
- **修正点（相对旧 ARCHITECTURE.md）**：`Awaiting + SessionsReady → Opening` **不发 `WatchStop`**，wake 保持 armed 至原 `due`（DC-08/AOP-07）；`OpenFailed` 在 `Awaiting` 与 `Opening` 都匹配当前 attempt；`Registered` 在任意态重置为新 `Awaiting`。
- **行预算（实测，2027-01-01）**：`scroll.rs` 434、`availability.rs` 510、`state.rs` 524、`lib.rs` 559、`host.rs` 153、`sessions.rs` 492、`session_cache.rs` 433、`actions.rs` 737、`focus.rs` 488、`waterline.rs` 375、`model.rs` 407、`project.rs` 57、`workspace/registry.rs` 591、`workspace/registry/probe.rs` 464、`stories/shell/workspace_registry.rs` 699（cap ≤720）、`stories/shell/workspace_registry/v11.rs` 504（cap ≤520）。触及 `.rs` 目标 ≤760 / 硬顶 ≤800。
- **建议 waves（文件不重叠）**：
  - **Wave A — 纯机 + 状态/缓存/可用性接缝**：新建 `add_open.rs`（纯 `AddOpenState`/`AddOpenEvent`/`AddOpenEffect`/`transition_add_open` + `ADD_OPEN_WAKE_KEY` + 边缘 `apply_picked_directory`/`poll`/`dispose`），`state.rs` 加 `ScopeState.add_open` + `State.pending_add_open_wake_cancel`，`session_cache.rs` 加 `loaded_rows`，`availability.rs` 加 `row_settled`，`lib.rs` 声明/re-export + `after_stream` 调用 + `dispose`。同 wave 保证每个 `pub(crate)` 新 helper 有 caller（clippy `-D warnings` 无 dead_code）。
  - **Wave B — adapter + host trait + 生命周期接线**：`host.rs`（`open_* -> bool`、`focus_composer`、`AddOpenIntent`、fetch 桥 DTO），`workspace/registry.rs`（真实 bool 接受、intent DTO、`SessionInfo` 映射helper 提取、合并 close hook），`workspace/registry/probe.rs`（`SessionList` job + raw 完成队列），`actions.rs`（picker 闭包 `_tx -> tx` 委托 `apply_picked_directory`），`sessions.rs`（`session_reconnected` 既有块 dispose），`lib.rs` 剩余清理分支。
  - **Wave C — Story variant 10**：先仅空白/换行合并且证明 token/树等价（variants 0..9 non-side SHA 9/9），再加 `workspace_registry.rs` + `v11.rs` variant 10；绝不 `cargo fmt`/`rustfmt` Story 文件。

---

## 1. File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality | Line Budget (current → target / cap) |
|---|---|---|---|---|---|
| `features/workspace-registry/src/add_open.rs` (NEW) | state machine + edge driver | event-driven (pure transitions) + request-response edge | `scroll.rs`（纯机 + once-per-frame runner）；`availability.rs`（纯机 + wake + bridge DTO）；`lib.rs`（`after_stream`/生命周期） | exact（role + flow） | new → ≤310 / ≤800 |
| `features/workspace-registry/src/state.rs` | state container | n/a（内存簿记） | 自身 `ScopeState`/`State`；字段风格对照 `scroll: RefCell<ScrollState>`、`pending_scroll_wake_cancel: Cell<bool>` | exact（in-place extension） | 524 → ≤545 / ≤800 |
| `features/workspace-registry/src/lib.rs` | scheduler / wiring | event-driven（per-frame poll/after_stream） | 自身 `after_stream`、`poll_host_steps` scope-change、`clear_disabled_state`、`scroll::drain` call | exact | 559 → ≤600 / ≤800 |
| `features/workspace-registry/src/actions.rs` | action handler / controller | request-response | 自身 `add_folder`（picker 闭包）、`add_folder_in`、`open_draft_for` | exact | 737 → ≤760 / ≤800（净 ~2 行） |
| `features/workspace-registry/src/host.rs` | host boundary trait + DTO | request-response | 自身 `run_probe_work`/`drain_probe_completions` 默认方法 + `open_*`；DTO 风格对照 `RegistrySession` | exact | 153 → ≤220 / ≤800 |
| `features/workspace-registry/src/sessions.rs` | event handler / loader | event-driven | 自身 `session_reconnected`、`flush_loads`、`expanded_changed` | exact | 492 → ≤510 / ≤800 |
| `features/workspace-registry/src/session_cache.rs` | cache / store | CRUD (read-only slice) | 自身 `SessionStore`、`RowLoad`、`rows_for`、`ReloadState` | exact | 433 → ≤450 / ≤800 |
| `features/workspace-registry/src/availability.rs` | state machine + runtime shell | event-driven | 自身 `AvailabilityState`、`RowAvailability`、`ScopeAvailability`、`row_forces_closed` | exact | 510 → ≤525 / ≤800 |
| `apps/desktop/src/workspace/registry.rs` | adapter / service | request-response | 自身 `impl WorkspaceRegistryHost for App`、`session_rows`、`stamp`、`RegistryFeature::register` | exact | 591 → ≤640 / ≤800 |
| `apps/desktop/src/workspace/registry/probe.rs` | transport worker / job pool | batch / async job queue | 自身 `JobKind`/`JobSpec`、`execute_native_job`、`run_work`、`drain_done`、`close_window` | exact | 464 → ≤600 / ≤800 |
| `apps/desktop/src/stories/shell/workspace_registry.rs` | story driver | event-driven（key triggers） | 自身 variant 7/8/9 接线（`VARIANTS`/`KEYS`/`reset`/`panel gate`） | exact | 699 → ≤705 / **≤720** |
| `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | story fixtures / panels | event-driven（trace/panel） | 自身 variant 8/9 区（`fixture9_value`、`seed_fixture9`、`panel9`、`a1..a4`） | exact | 504 → 先压缩再 ≤520 / **≤520** |

---

## 2. Pattern Assignments

### `features/workspace-registry/src/add_open.rs` (NEW — state machine + edge driver, event-driven)

**Analog 1:** `scroll.rs`（纯机 + per-frame edge runner）

**Imports / 模块头模式**（`scroll.rs:1-8`）：
```rust
//! Explicit scroll restoration state machine (`DC-14` Option A) and once-per-frame edge runner.
//!
//! Transition logic is pure: `scroll_step` reads only `state` and the event payload (including
//! logical `now` in seconds), returns `ScrollEffect` directives, and performs zero I/O, timer,
//! or storage side effects. `drain` steps the machine and executes effects after dropping borrows.

use opencode_kit::servers::ServerScope;
use rune::{ScrollSource, Tx, WakeKey};

use crate::host::{STORAGE_NAMESPACE, WorkspaceRegistryHost, storage_key};
use crate::state::{Phase, State};
use crate::view::scroll_key;
```
`add_open.rs` 对应写成 `use opencode_kit::servers::{ServerKey, ServerScope}; use rune::{Tx, WakeKey}; use crate::host::WorkspaceRegistryHost; use crate::path::directory_key; use crate::state::{Phase, ScopeState, State};`（实际需要的类型以实现为准；不 alias、不用 star import）。

**状态/事件/效果三枚举模式**（`scroll.rs:19-84`）：
```rust
/// Explicit restoration phase; each variant carries only the data valid in that phase.
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollPhase {
    WaitingRender { target: f64 },
    Restoring { target: f64, started_at: f64, due: f64, deadline: f64, retries: u8, last_max_at_ask: f64 },
    Landed { offset: f64 },
    Idle,
}
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollEvent {
    Rendered { now: f64 },
    Observed { now: f64, offset: f64, max: f64, source: ScrollSource },
    Tick { now: f64 },
    UserInput { now: f64 },
    Reset { target: f64, observed: f64 },
    SetSaved { offset: f64 },
    Disabled,
}
/// Side-effect directive returned for the caller to execute after releasing borrows.
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollEffect { ScrollTo(f64), WakeAt(f64), CancelWake, Persist(f64) }
```
`add_open.rs` 对应：`AddOpenState { Idle, Awaiting{..due,..}, Opening{..due,..}, Failed{attempt} }`（恰 4 变体）、`AddOpenEvent { Registered{..now}, SessionsReady{attempt,recent_session_id}, WatchTimedOut{attempt,now}, Opened{attempt}, OpenFailed{attempt}, Disposed }`（恰 6 变体）、`AddOpenEffect { WatchStart{due}, WatchStop, OpenRecent{attempt,server,session_id}, OpenDraft{attempt,server,directory} }`（恰 4 变体，无 Toast/Dialog/Persist/Scroll）。`#[derive(Clone, Debug, PartialEq)]` 使 Story 可直接 `state == before` 并 clone（见 `v11.rs:362,380`）。

**纯 transition 的 `match (state, event)` + guard 风格**（`state.rs:239-317` `drag_step` 的 `std::mem::take` 模式，及 `availability.rs:148-162` 的 stale guard）：
```rust
pub(crate) fn drag_step(state: &mut DragState, event: DragEvent<'_>) -> DragEffect {
    match (std::mem::take(state), event) {
        (_, DragEvent::Down { key }) => { *state = DragState::Pressed { key: key.to_owned() }; DragEffect::None }
        (DragState::Pressed { key }, DragEvent::Move { dx, dy, rows }) => { /* ... */ }
        (previous, _) => { *state = previous; DragEffect::None }
    }
}
```
`transition_add_open` 用同款 `match (std::mem::take(state), event)`：`(_, Registered{..})` 任意态 → `Awaiting` + `[WatchStart{due}]`；`(Awaiting{attempt,..}, SessionsReady{attempt: ev, recent}) if ev == attempt` → `Opening`（**保留原 `due`，不发 `WatchStop`**）+ `[OpenRecent|OpenDraft]`；`(Awaiting|Opening{attempt,..}, WatchTimedOut{attempt: ev, now}) if ev == attempt && now >= due` → `Failed` + `[WatchStop]`；`(Awaiting|Opening{attempt}, OpenFailed{attempt: ev}) if ev == attempt` → `Failed` + `[WatchStop]`；`(Opening{attempt}, Opened{attempt: ev}) if ev == attempt` → `Idle` + `[WatchStop]`；`(previous, Disposed)` → `Idle` +（`previous` 为 `Awaiting|Opening` 时 `[WatchStop]`，`Idle|Failed` 时 `[]`）；`(previous, _)` → unchanged + `[]`。

**Wake key 常量 + once-per-frame runner**（`scroll.rs:267-268, 282-376`）：
```rust
/// Bounded scroll-restore keyed wake (`0x7773_7372_3030_3031`), independent of session focus wake.
pub(crate) const SCROLL_RESTORE_WAKE_KEY: WakeKey = WakeKey::new(0x7773_7372_3030_3031);

pub(crate) fn drain(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if host.registry().pending_scroll_wake_cancel.replace(false) {
        tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY);
    }
    if !host.registry_enabled() { /* clear inbox, return false */ }
    // ... step machine inside a block so RefCell borrow drops ...
    let (effects, saw_rendered, still_restoring) = { /* borrow_mut; scroll_step(...); */ };
    // execute effects outside the borrow:
    if requested_cancel { tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY); }
    if still_restoring && let Some(due) = last_wake_due { tx.wake_at_key(SCROLL_RESTORE_WAKE_KEY, due); }
    // ... only real visible/doc changes set changed = true ...
    changed
}
```
`add_open::poll` 采用同结构：每帧先 flush `pending_add_open_wake_cancel` → `tx.cancel_wake(ADD_OPEN_WAKE_KEY)`；在短 `RefCell` borrow 内读取状态/构造事件并调用 `transition_add_open`，drop borrow 后执行 `WatchStart{due} -> tx.wake_at_key(ADD_OPEN_WAKE_KEY, due)`、`WatchStop -> tx.cancel_wake(ADD_OPEN_WAKE_KEY)`、`OpenRecent/OpenDraft` 的 pre-check + `host.open_session`/`host.open_draft_in`。`ADD_OPEN_WAKE_KEY = WakeKey::new(0x7773_616f_3030_3031)`（本会话 `rg "0x7773_"` 确认全仓无冲突：现有仅 `0x7773_7372_...`/`0x7773_6672_...`/`0x7773_7072_...` 与 4 个 `0x7773_5f...`）。

**Analog 2:** `availability.rs`（bridge DTO 字段无 Debug/Clone、无字符串泄漏 + wake 取消）

**Fieldless bridge DTO 模式**（`availability.rs:100-116`）：
```rust
// Bridge DTOs exchanged with the adapter probe pool: owned types moved by value and
// deliberately without `Debug`/`Clone` so directory and `l` strings are never logged or cloned.
pub enum ProbeCompletion {
    LResolved { scope: ServerScope, generation: u64, batch_epoch: u64, directories: Vec<String> },
    Row { tag: ProbeTag, key: String, answer: ProbeAnswer },
}
```
`add_open.rs` 的 `AddOpenFetchRequest` / `AddOpenFetchCompletion`（feature 侧 DTO）沿用：只带 `attempt/scope/generation/dir_key/directory` 与 `FetchedRows::{Rows(Vec<RegistrySession>), Failed}`（失败变体 fieldless，无 URL/路径/错误字符串，无 `Debug`/`Clone` on request/completion；`RegistrySession` 自身已 derive `Clone, Debug, PartialEq, Eq`，见 `host.rs:67`）。

**默认空实现 bridge 方法**（`host.rs:96-101`）：
```rust
/// Read-only official cached server health for quick-new disable; never issues HTTP or polls.
fn server_unavailable_for_draft(&self, _server: &ServerKey) -> bool { false }
/// Dispatches owned probe work items to the adapter's bounded probe pool; never exposes Server types on this trait.
fn run_probe_work(&self, _batch: ProbeBatch) {}
/// Drains completed probe answers accumulated by the adapter probe pool.
fn drain_probe_completions(&self) -> Vec<ProbeCompletion> { Vec::new() }
```

**错误处理模式**：无 `unwrap`/`expect`/`panic`/`assert`；`if let`/`let Some(..) else`/early return（照 `scroll.rs`、`availability.rs`、`sessions.rs` 风格）；不 `eprintln!` 路径/凭据；`unwrap_used`/`expect_used` 在 `-D warnings` 下生效。

---

### `features/workspace-registry/src/state.rs` (state container)

**Analog:** 自身 `ScopeState` / `State`。

**字段与单构造器模式**（`state.rs:45-71`）：
```rust
pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    pub(crate) scroll: RefCell<ScrollState>,
    pub(crate) sessions: RefCell<SessionStore>,
    pub(crate) availability: RefCell<ScopeAvailability>,
    pub(crate) waterlines: RefCell<BTreeMap<String, WaterlineState>>,
    pub(crate) spelling_checked: Cell<bool>,
    pub(crate) spelling_stamp: Cell<Option<u64>>,
    pub(crate) focus_restore: SessionFocusRestore,
}
impl ScopeState {
    pub(crate) fn new(phase: Phase) -> Self {
        let saved = phase.document().map_or(0.0, WorkspaceRegistry::scroll_top);
        Self { phase, generation: 1, scroll: RefCell::new(ScrollState::new(saved)), /* ... */ focus_restore: SessionFocusRestore::Idle }
    }
}
```
新增 `pub(crate) add_open: RefCell<AddOpenState>`（初始 `RefCell::new(AddOpenState::Idle)`）；并可在 `ScopeState` 内紧邻放置 attempt-keyed fetch cache（如 `RefCell<Option<AddOpenFetch { attempt, recent }>>`，不序列化），或专用 `RefCell<AddOpenDriver>`。

**`State` 字段 / `Default` / 清理标志**（`state.rs:319-353`）：
```rust
pub struct State {
    pub(crate) scopes: BTreeMap<ServerScope, ScopeState>,
    pub(crate) dialog: DialogState,
    pub(crate) menu: MenuState,
    pub(crate) picked: PickedQueue,
    pub(crate) pending_picks: Vec<PendingPickEntry>,
    pub(crate) next_token: u64,
    pub(crate) scroll_inbox: Rc<RefCell<Vec<(ServerScope, u64, ScrollInput)>>>,
    pub(crate) pending_scroll_wake_cancel: Cell<bool>,
    pub(crate) rects: Rc<RefCell<HashMap<String, [f32; 4]>>>,
    pub(crate) drag: DragState,
    pub(crate) last_scope: Option<ServerScope>,
    pub(crate) mode_enabled: bool,
    last_rendered: RefCell<Option<ServerScope>>,
}
```
新增 `pub(crate) pending_add_open_wake_cancel: Cell<bool>`（`Default` 中 `Cell::new(false)`），仿 `pending_scroll_wake_cancel: Cell::new(false)`（`state.rs:345`）。`State.next_token` 已存在（`state.rs:325,343`）。

**只读 helper 风格**（`state.rs:356-393`）：
```rust
pub fn get(&self, scope: &ServerScope) -> Option<&WorkspaceRegistry> {
    self.scopes.get(scope).and_then(|state| state.phase.document())
}
pub fn is_unavailable(&self, scope: &ServerScope, key: &str) -> bool {
    self.scopes.get(scope).is_some_and(|ss| ss.availability.borrow().row_forces_closed(key))
}
pub(crate) fn scope_generation(&self, scope: &ServerScope) -> Option<u64> {
    self.scopes.get(scope).map(|state| state.generation)
}
```
新增只读 helper（如 `add_open_state`/`add_open_is_active` 或 `scope_state` getter 供 `add_open::poll` 与 Story）照此 `get` + `borrow()` 模式；需要写时用 `pub(crate)` 字段直接 `borrow_mut()`，不调用 `registry_mut()`。

**`ScopeState::new` 唯一构造器**：`install`（`lib.rs:71-75`）与 hydrate 都走 `ScopeState::new(...)`，故新字段只需在 `new` 初始化。

---

### `features/workspace-registry/src/actions.rs` (action handler / picker edge)

**Analog:** 自身 `add_folder` / `add_folder_in` / `apply_change` / `open_draft_for`。

**Imports**（`actions.rs:1-13`）：既有 `use crate::state::{DialogState, MenuState, PendingPickEntry, Phase, ScopeState};` 等；新增调用直接写 `crate::add_open::apply_picked_directory(...)`（避免改动 import 区）。

**单次 `apply_change` + candidate clone / `!changed` 零写**（`actions.rs:184-262`）：
```rust
pub(crate) fn apply_change(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    change: impl FnOnce(&mut WorkspaceRegistry, HostPlatform) -> bool,
) -> bool {
    if !host.registry_enabled() { return false; }
    let persists = host.persists();
    let platform = host.host_platform();
    ensure_scope_exists(host, scope);
    if persists && host.registry().get(scope).is_none() { reject_until_hydrated(host); return false; }
    let (mut candidate, machine_saved) = { /* clone current doc + scroll saved */ };
    candidate.set_scroll_top(machine_saved);
    let changed = change(&mut candidate, platform);
    if !changed { return false; }
    commit_candidate(host, scope, candidate)
}
```
`commit_candidate`（`218-262`）只在 `Phase::Ready` 且 `persists()` 时 `candidate.to_json()` 后 `host.storage_write_json(...)` 一次。

**`add_folder_in`（保持单写，不改签名）**（`actions.rs:264-291`）：
```rust
/// Registers (or restores) a picked folder and auto-expands it in a single storage write.
/// Existing visible records, invalid paths, and cancelled picks are complete no-ops.
pub(crate) fn add_folder_in(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    directory: &str,
) -> bool {
    let now = host.now_ms();
    let changed = apply_change(host, scope, |doc, platform| {
        let result = doc.register(directory, platform, now);
        if !result.changed { return false; }
        let key = result.entry.as_ref().map(|entry| directory_key(&entry.directory, platform))
            .unwrap_or_else(|| directory_key(directory, platform));
        doc.set_expanded(&key, true);
        true
    });
    if changed {
        let key = directory_key(directory, host.host_platform());
        crate::sessions::expanded_changed(host, scope, &key, true);
        crate::availability::request_added_row(host, scope, directory);
    }
    changed
}
```
Phase 10 保持 `add_folder_in -> bool` 不变（Open Question 6 推荐）；typed outcome 在 `add_open::apply_picked_directory` 里先读 `doc.entry_for_key(...)`（`model.rs:213-218`）+ `registrable`（`path.rs`）推导，再调 `add_folder_in`。

**Picker `done` 闭包（唯一 `actions.rs` 改动，约 +2 行）**（`actions.rs:356-396`）：
```rust
pub fn add_folder(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
    if !host.registry_enabled() { return; }
    let scope = host.active_scope();
    ensure_scope_exists(host, &scope);
    if host.persists() && host.registry().get(&scope).is_none() { reject_until_hydrated(host); return; }
    let generation = host.registry().scope_generation(&scope).unwrap_or(0);
    let token = {
        let state = host.registry_mut();
        state.next_token = state.next_token.wrapping_add(1).max(1);
        state.next_token
    };
    let callback_scope = scope.clone();
    let callback_generation = generation;
    host.registry_mut().pending_picks.push(PendingPickEntry {
        token, scope: scope.clone(), generation,
        done: Box::new(move |host, directory, _tx| {
            let Some(directory) = directory else { return; };
            if host.active_scope() != callback_scope
                || !host.registry_enabled()
                || host.registry().scope_generation(&callback_scope) != Some(callback_generation)
            { return; }
            add_folder_in(host, &callback_scope, &directory);
        }),
    });
    let server = host.active_server();
    let title = t!("rune.registry.addFolder.pickerTitle").to_owned();
    host.pick_folder(&server, title, token, tx);
}
```
改动：`_tx` → `tx`；把 `add_folder_in(...)` 一行替换为 `crate::add_open::apply_picked_directory(host, &callback_scope, callback_generation, tx)`（若 `now` 通过 `pending.done` 签名/`tx.clock()` 传入，签名以 plan 锁定；不要用 `Tx::default()` 的 0.0 作为 `registered` 时间）。`None` 取消分支保持早退 no-op（D-02 token 隔离）。

**打开调用的现有调用点（`open_draft_in` 改为返回 bool 后的兼容）**（`actions.rs:622-638`, `row_view.rs:107`）：
```rust
pub fn open_draft_for(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64, server: &ServerKey, directory: &str, tx: &mut Tx) {
    if !is_current(host, scope, generation) { return; }
    let key = directory_key(directory, host.host_platform());
    if crate::availability::quick_new_disabled(host, scope, server, &key) { return; }
    host.open_draft_in(server, directory, tx);
}
```
普通 `bool` 非 `must_use`，忽略返回值不产生 `unused_must_use` 诊断（与 `bool` 返回值无冲突）；保持这些调用点不动即可。

---

### `features/workspace-registry/src/lib.rs` (scheduler / wiring)

**Analog:** 自身 `after_stream`、`poll_host_steps`、`clear_disabled_state`、`drain_picked`。

**模块声明与 re-export**（`lib.rs:10-49`）：
```rust
pub mod dialog;
pub mod host;
...
mod actions;
mod availability;
mod scroll;
mod waterline;
pub(crate) mod focus;
pub(crate) mod session_cache;
pub use actions::*;
pub use availability::{ /* ... */ };
pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};
```
加 `mod add_open;`（与 `mod scroll;` 同区）并在 `pub use scroll::{...};` 附近加 `pub use add_open::{ADD_OPEN_TIMEOUT_SECS, AddOpenEffect, AddOpenEvent, AddOpenState, transition_add_open};`（Story 需构造 trace；`ADD_OPEN_WAKE_KEY` 保持 `pub(crate)`）。

**`after_stream` 固定顺序（插入 `add_open::poll`）**（`lib.rs:344-372`）：
```rust
pub fn after_stream(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if !host.registry_enabled() {
        if host.registry().pending_scroll_wake_cancel.replace(false) { tx.cancel_wake(scroll::SCROLL_RESTORE_WAKE_KEY); }
        crate::availability::flush_probe_wake_cancels(host, tx);
        return false;
    }
    let scope = host.active_scope();
    let has_doc = host.registry().scopes.get(&scope).is_some_and(|ss| ss.phase.document().is_some());
    if !has_doc {
        if host.registry().pending_scroll_wake_cancel.replace(false) { tx.cancel_wake(scroll::SCROLL_RESTORE_WAKE_KEY); }
        crate::availability::flush_probe_wake_cancels(host, tx);
        return false;
    }
    crate::availability::flush_probe_wake_cancels(host, tx);
    let mut changed = crate::availability::poll(host, now, tx);
    changed |= crate::sessions::flush_loads(host);
    let server = host.active_server();
    changed |= sync_spelling(host, &scope, &server);
    changed |= crate::waterline::lift(host);
    changed |= scroll::drain(host, now, tx);
    changed
}
```
在 `waterline::lift` 后、`scroll::drain` 前插入 `changed |= crate::add_open::poll(host, now, tx);`（非短路 `|=`；早退分支也可 flush pending wake cancel，或依赖 `add_open::poll` 只在 after_stream 中执行——注意早退分支会跳过 `add_open::poll`，故两者择一并写入 plan）。`after_stream` 不调用 `apply_change`，timer 路径不触发 `notReady` toast。

**`drain_picked` / `Poll` 的 `now` 传递**（`lib.rs:210-238, 336-342, 468-476`）：
```rust
pub fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    let mut changed = poll_host_steps(host, tx);
    changed |= crate::focus::poll_focus_restore(host, now, tx);
    changed
}
...
pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64) -> bool {
    let _ = now;
    let mut tx = Tx::default();
    poll_host_steps(host, &mut tx)
}
```
`poll_host_steps(host, tx)` 目前丢 `now`；`drain_picked(host, tx)` 与 `PendingPick` 闭包（`state.rs:167-168`）当前不带 `now`。为了让 `registered` 的 deadline 用真实 logical `now`，需把 `now` 从 `poll`/`prepare` 传入 `poll_host_steps`/`drain_picked`/`PendingPick`，或在 `add_open::apply_picked_directory` 用真实 `tx.clock()` 代替 `Tx::default()` 的 0.0（RESEARCH Pattern 2 / P-04；plan 必须明确选一种）。

**`clear_disabled_state` 清理点**（`lib.rs:249-323`，关键摘录）：
```rust
fn clear_disabled_state(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) -> bool {
    crate::availability::on_mode_disabled_cleanup(host);
    let mut changed = false;
    if host.registry().dialog.is_open() { close_dialog_without_focus(host); changed = true; }
    ...
    for scope_state in state.scopes.values_mut() {
        let scroll_running = !matches!(scope_state.scroll.borrow().phase, ScrollPhase::Idle);
        if scroll_running { /* scroll_step Disabled; scroll_cancel = true */ }
        if !matches!(scope_state.focus_restore, SessionFocusRestore::Idle) { scope_state.focus_restore = SessionFocusRestore::Idle; focus_reset = true; }
        let mut store = scope_state.sessions.borrow_mut();
        if !store.is_empty() { store.clear(); changed = true; }
        ...
    }
    if scroll_cancel { state.pending_scroll_wake_cancel.set(true); changed = true; }
    if focus_reset { tx.cancel_wake(crate::focus::SESSION_FOCUS_WAKE_KEY); changed = true; }
    changed
}
```
在 scope 循环内对 `scope_state.add_open` 置 `Idle`（或 feed `Disposed`）并记录 `add_open_cancel`，末尾 `tx.cancel_wake(crate::add_open::ADD_OPEN_WAKE_KEY)`（已有真实 `tx`）。

**scope-change 清理块**（`lib.rs:405-459`）：进入 `if scope_changed { ... }` 后对 `add_open` 做 dispose（所有 scope 或 previous/active），设置 `pending_add_open_wake_cancel`；`on_scope_leave` 已发 `ProbeControl::CancelQueued`（`availability.rs:292-296`）。末尾 `focus_reset` 处的 `tx.cancel_wake(...)` 旁可同时 `tx.cancel_wake(crate::add_open::ADD_OPEN_WAKE_KEY)`。

**新增 `pub fn dispose(host)`**（供 `add_close` 调用，无 `Tx`）：遍历 `scopes.values_mut()` 把 `add_open` 置 `Idle`，bump 每 scope `generation`（`scope_state.generation = scope_state.generation.wrapping_add(1).max(1)`，照 `session_reconnected` `sessions.rs:266`）并可选清 driver fetch cache；不触碰 `registry_mut()` 以外的新字段（`host` 本身就是 `&mut App`，经 `registry_mut()` 拿 `State` 即可，仅改变内存状态，无存储写）。

---

### `features/workspace-registry/src/host.rs` (host boundary trait + DTO)

**Analog:** 自身 `run_probe_work`/`drain_probe_completions` 默认方法 + `open_*` + DTO 结构。

**Trait 现有桥**（`host.rs:85-117`）：
```rust
pub trait WorkspaceRegistryHost: AppEnv + AppFeedback + AppOverlays + 'static {
    fn registry(&self) -> &State;
    fn registry_mut(&mut self) -> &mut State;
    fn host_platform(&self) -> HostPlatform;
    fn active_scope(&self) -> ServerScope;
    fn active_server(&self) -> ServerKey;
    fn registry_enabled(&self) -> bool;
    fn server_unavailable_for_draft(&self, _server: &ServerKey) -> bool { false }
    fn run_probe_work(&self, _batch: ProbeBatch) {}
    fn drain_probe_completions(&self) -> Vec<ProbeCompletion> { Vec::new() }
    ...
    fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx);
    fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx);
```
Phase 10 变更：
- `open_draft_in(... ) -> bool`、`open_session(... ) -> bool`（`host.rs:114-115`）。
- 新增 `fn focus_composer(&mut self, tx: &mut Tx) { let _ = tx; }` 或让 adapter 必需实现（默认空实现便于 Story fixture 复用；plan 决定）。
- 新增意图基线只读方法：`fn add_open_intent(&self) -> AddOpenIntent { AddOpenIntent::default() }`（adapter 用 `&App` 读 route/tabs/composer/draft；`Copy` DTO 仅含 `u8`/`u64`/`bool`，绝无 `String`/prompt 文本）。
- 新增 Driver-A 窄桥：`fn request_add_open_fetch(&self, _request: AddOpenFetchRequest) {}` 与 `fn drain_add_open_fetches(&self) -> Vec<AddOpenFetchCompletion> { Vec::new() }`（feature DTO，`Server`/`SessionInfo`/`probe_client` 不上 trait）。

**DTO 风格**（`host.rs:20-36, 63-80`）：
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenTabKind { Draft, Session }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistrySession {
    pub id: String,
    pub uid: String,
    pub server: ServerKey,
    pub parent_id: Option<String>,
    pub archived: bool,
    pub directory: String,
    pub title: String,
    pub activity: i64,
    pub status: RegistryStatusCandidates,
}
```
`AddOpenIntent` 用 `#[derive(Clone, Copy, Debug, PartialEq, Eq)]`（全 `u8`/`u64`/`bool` 字段）；`AddOpenFetchRequest`/`AddOpenFetchCompletion` 不 derive `Debug`/`Clone`（照 `availability.rs:100-102` 注释理由）。`lib.rs:43-49` 的 `pub use host::{...};` 需同步导出新 DTO（feature 外 Story 若不需要则保持 `pub(crate)` 或经 `lib.rs` 导出；`host` 是 `pub mod`，Story 可通过 `opencode_feature_workspace_registry::host::...` 引用）。

---

### `features/workspace-registry/src/sessions.rs` (event handler / loader)

**Analog:** 自身 `session_reconnected`、`expanded_changed`、`flush_loads`。

**`session_reconnected` 既有清理块（在此 dispose `add_open`）**（`sessions.rs:254-277`）：
```rust
pub fn session_reconnected(host: &mut dyn WorkspaceRegistryHost) -> bool {
    if !host.registry_enabled() || !host.registry().scopes.contains_key(&host.active_scope()) { return false; }
    let scope = host.active_scope();
    let server = host.active_server();
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(&scope) else { return false; };
    scope_state.generation = scope_state.generation.wrapping_add(1).max(1);
    scope_state.spelling_checked.set(false);
    scope_state.spelling_stamp.set(None);
    scope_state.waterlines.borrow_mut().clear();
    let mut store = scope_state.sessions.borrow_mut();
    store.clear();
    store.server = Some(server);
    store.reload = ReloadState::Pending;
    drop(store);
    crate::availability::request_reconnect_round(&mut scope_state.availability.borrow_mut());
    true
}
```
在 `let Some(scope_state)` 块内同时 `*scope_state.add_open.borrow_mut() = AddOpenState::Idle;`（纯状态，无 `Tx`）并 `state.pending_add_open_wake_cancel.set(true)`（`state` 已在 `registry_mut()` 借用中；若 `scope_state` 借用阻止访问 `state`，则在 borrow 结束/字段访问后设标志；注意 `state` 与 `scope_state` 的借用关系——`scope_state` 从 `state.scopes.get_mut` 借出，`state` 其余字段不可在同 scope 借用未结束时访问，照现有代码 `scope_state` 用完后 `crate::availability` 仍用 `scope_state`；可在 `get_mut` 之前/之后单独块设置 `pending_add_open_wake_cancel`）。由下一真实 `tx` 帧的 `add_open::poll`/`after_stream` flush `cancel_wake`。

**`expanded_changed` 触发模式**（`sessions.rs:57-66`）：add/restore 后 `add_folder_in` 已调 `expanded_changed` 与 `request_added_row`（`actions.rs:285-289`），Phase 10 不改该路径（duplicate 零调用）。

**`flush_loads` 写 `Loaded` 位置**（`sessions.rs:437-490`）：`RowLoad::Loaded { stamp: fetch_stamp, rows: rows_for_key }` 在 `475-481` 插入；`add_open::poll` 位于 `flush_loads` 之后（`lib.rs:366`），故同一帧先落地 `Loaded` 再评估 `loaded_rows`。

---

### `features/workspace-registry/src/session_cache.rs` (cache / store)

**Analog:** 自身 `SessionStore` / `RowLoad` / `ReloadState` / `rows_for`。

**`RowLoad` / `ReloadState` / `SessionStore` 定义**（`session_cache.rs:20-74`）：
```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowLoad {
    Unloaded,
    Requested { stamp: u64, rows: Rc<[RegistrySession]> },
    Loaded { stamp: u64, rows: Rc<[RegistrySession]> },
}
impl RowLoad {
    pub(crate) fn rows(&self) -> Option<&Rc<[RegistrySession]>> {
        match self {
            Self::Unloaded => None,
            Self::Requested { rows, .. } | Self::Loaded { rows, .. } => Some(rows),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ReloadState { #[default] Idle, Pending }
pub(crate) struct SessionStore {
    pub(crate) server: Option<ServerKey>,
    pub(crate) entries: BTreeMap<String, RowLoad>,
    /* row_index, tombstones, dirty, epoch, rows_generation, reload, dir_lru, empty */
}
```
**新增 `loaded_rows`（放 `impl SessionStore` 内，紧邻 `rows_for` `139-146`）**：
```rust
/// Readiness guard: only a `Loaded` row on the matching server with no pending reload.
pub(crate) fn loaded_rows(&self, server: &ServerKey, key: &str) -> Option<Rc<[RegistrySession]>> {
    if self.server.as_ref() != Some(server) || self.reload != ReloadState::Idle { return None; }
    match self.entries.get(key) {
        Some(RowLoad::Loaded { rows, .. }) => Some(Rc::clone(rows)),
        _ => None,
    }
}
```
禁止用 `rows_for`/`rows().is_some()`/`sessions_for(...).is_empty()` 判断就绪；不比较 `stamp == host.session_stamp`。`use std::rc::Rc;` 已存在（`session_cache.rs:8`）；`ServerKey` 已 import（`:10`）。

---

### `features/workspace-registry/src/availability.rs` (state machine + runtime shell)

**Analog:** 自身 `AvailabilityState` / `RowAvailability` / `ScopeAvailability` / `row_forces_closed`。

**字段与现有公开只读器**（`availability.rs:50-78`）：
```rust
pub struct AvailabilityState {
    scope: ServerScope, generation: u64, batch_epoch: u64, next_attempt: u64, armed_deadline: Option<f64>,
    in_flight: BTreeMap<String, Flight>, queue: VecDeque<(String, String)>, rows: BTreeMap<String, RowAvailability>,
}
impl AvailabilityState {
    pub fn in_flight_count(&self) -> usize { self.in_flight.len() }
    pub fn queued_count(&self) -> usize { self.queue.len() }
    pub fn row_forces_closed(&self, key: &str) -> bool { self.rows.get(key).is_some_and(RowAvailability::forces_closed) }
    pub(crate) fn seed_row(&mut self, key: String, row: RowAvailability) { self.rows.insert(key, row); }
    ...
}
```
**新增 `row_settled`（DC-26）**，与 `row_forces_closed` 并列（`pub` 以便 Story/feature 读取；`pub(crate)` 若无 Story 直接调用——Story variant 10 会直接调 `transition_add_open`，但也可展示 settle 分类，建议 `pub`）：
```rust
/// None = not settled yet (queued / in-flight / Unprobed / Probing);
/// Some(true) = openable (Available, or Inconclusive preserving prior Available);
/// Some(false) = blocked (Unavailable, or Inconclusive preserving prior Unavailable) -> open.failed.
pub fn row_settled(&self, key: &str) -> Option<bool> {
    if self.in_flight.contains_key(key) || self.queue.iter().any(|(k, _)| k == key) { return None; }
    match self.rows.get(key) {
        None | Some(RowAvailability::Unprobed) | Some(RowAvailability::Probing { .. }) => None,
        Some(RowAvailability::Available) => Some(true),
        Some(RowAvailability::Unavailable) => Some(false),
        Some(RowAvailability::Inconclusive { last, .. }) => Some(*last == KnownAvailability::Available),
    }
}
```
必须同时检查 `in_flight` 与 `queue`，因 `EnqueueRow` 先写 `settled_of(prior)` 再入队（`availability.rs:137-147`），`promote` 仅把前 K=4 改 `Probing`（`availability.rs:189-204`，P-12）。`ScopeAvailability`（`227-247`）可加转发 `pub(crate) fn row_settled(&self, key: &str) -> Option<bool> { self.machine.row_settled(key) }`，供 `add_open::poll` 经 `scope_state.availability.borrow()` 读取；`State::is_unavailable`/`row_open` 语义不改（`state.rs:362-372`）。

---

### `apps/desktop/src/workspace/registry.rs` (adapter / service)

**Analog:** 自身 `impl WorkspaceRegistryHost for App`。

**Imports / 入口风格**（`registry.rs:11-28`）：已有 `use std::hash::{DefaultHasher, Hash, Hasher}; use std::rc::Rc; use rune::{El, Tracked, Tx};`；`registry_mode(s)` 在 `:44-46`；`App::active_server_scope` 在 `:39-41`。新增 feature DTO 经 `use opencode_feature_workspace_registry::{...}` 导入区扩展。

**`stamp` 订阅模式**（`registry.rs:74-117`）：region stamp 通过解引用 `Tracked` 字段订阅；Driver-A 完成队列变化若要触发重绘，可能需在 `stamp` 中纳入 driver 桥状态/generation（`WORKSPACE_REGISTRY` slot version 已覆盖 feature 内 `RefCell` 之外的改动？注意 `ScopeState.add_open` 是 `RefCell`，不自动 bump slot；若 `add_open::poll` 只改 `RefCell` 且 `changed=false` 不触发重绘，Story/fixture 展示需靠 `panel` 每次按键后重绘或 `tx.instant()`；plan 须明确是否需要在 `stamp` 中加窄 driver 版本事实。`stamp` 当前已含 `Tracked::version(&s.route)`/`tabs`/`sessions` 等，不新增 `App` 字段是硬约束）。

**`impl WorkspaceRegistryHost for App`**（`registry.rs:274-489`）：
- `registry`/`registry_mut` 经 `self.kernel.slots.get(&WORKSPACE_REGISTRY)`（`:275-281`）。
- `run_probe_work`/`drain_probe_completions` 转发 `probe::run_work(self, batch)` / `probe::drain_done(self)`（`:304-310`）——新增 `request_add_open_fetch`/`drain_add_open_fetches` 照此转发到 `probe::`。
- `open_draft_in`/`open_session` 当前返回 `()`（`:348-360`）：
```rust
fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx) {
    <Self as crate::projects::ProjectsHost>::open_draft_in(self, server, directory, tx);
}
fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx) {
    crate::servers::runtime::with_server(self, server, |s| {
        s.clear_home_search(false, tx);
        s.open(session_id, tx);
    });
}
```
Phase 10 改为返回真实接受 `bool`：
- `open_session`: 先 `if *crate::servers::runtime::active(self) != *server { return false; }`，再 `crate::servers::runtime::with_server(self, server, |s| { s.clear_home_search(false, tx); s.open(session_id, tx); }).is_some()`（`with_server` 仅在 active/parked 执行闭包，`checkout.rs:381-432`）。
- `open_draft_in`: `if *crate::servers::runtime::active(self) != *server || !registry_mode(self) { return false; }`，调官方 `<Self as ProjectsHost>::open_draft_in`，返回 `matches!(&*self.route, crate::Route::Draft(_)) && !crate::location_missing::replaces_composer(self)`（`Location` 接管返回 false，静默失败）。
- `focus_composer`: `let _ = self.focus_session_entry(true, tx.focus_visible(), tx);`（委托官方 `session/timeline/question.rs:109-156`；不复制 touch/dock 规则）。
- `add_open_intent`: 用现有只读来源构造 `AddOpenIntent`（`Route` `shell/nav/route.rs`、`self.current_tab_str()` 当前 tab 标识、`self.composer.text.as_str()` 的 `DefaultHasher` 哈希、`self.draft_dir()`、`draft_has_content`；不取整个 `self.tabs` 集合版本，避免 `sync_tab_titles` 后台标题/目录同步误取消）；仅 `u64`/`u8`/`bool`；`DefaultHasher` 已在 `registry.rs:8` import，同款用法见 `registry.rs:86-116`。

**`session_rows` 的 `SessionInfo -> RegistrySession` 映射（提取共享 helper）**（`registry.rs:422-464`）：
```rust
fn session_rows(&self, server: &ServerKey) -> Vec<RegistrySession> {
    let active = crate::servers::runtime::active(self);
    if active != server { return Vec::new(); }
    let sessions = Tracked::untracked(&self.sessions);
    let recent = Tracked::untracked(&self.recent_page);
    let marks = self.marks_snapshot();
    sessions.iter().map(|info| {
        let root = self.root_of(info.id.as_str());
        let (permission, form) = marks.family_requests(root);
        let muted = crate::session_menu::preferences::muted(server, info.id.as_str());
        let manual_unread = crate::session_menu::unread::manual(self, server, info.id.as_str());
        /* approval/input/working/raw_failed/raw_unread */
        RegistrySession { id: info.id.to_string(), uid: crate::tabs::session_uid(server, info.id.as_str()), /* ... */ }
    }).collect()
}
```
把闭包体提取为私有 `fn registry_session(app: &App, server: &ServerKey, info: &SessionInfo, marks: &MarksSnapshot, recent: &RecentPage) -> RegistrySession`，供 `session_rows` 与 `drain_add_open_fetches`（UI 线程映射）共用；避免 worker 线程碰 `&App`。

**Feature 注册与 close hook**（`registry.rs:533-590`）：
```rust
builder.add_setup("workspace_registry.prepare", |s, _waker| { sync(s); });
builder.add_close("workspace_registry.close", probe::close_window);
builder.schedule(
    crate::tick::stage::INGEST_HYDRATE,
    "workspace_registry.poll",
    |s, now, tx| opencode_feature_workspace_registry::poll(s, now, tx),
);
builder.schedule(
    crate::tick::stage::DERIVE_TIMELINE,
    "workspace_registry.after_stream",
    |s, now, tx| opencode_feature_workspace_registry::after_stream(s, now, tx),
).after_all(&["tick.stream", "jobs.poll"]);
```
`add_close` 仅 `push`（`crates/opencode-kernel/src/scheduler/mod.rs:200-203`），同名重复会跑两次；因此只保留 `:577` 这一处，把 `probe::close_window` 扩展为在关闭池后调用 `opencode_feature_workspace_registry::dispose(app)`（或改为 wrapper；`CloseFn = fn(&mut S)` 无 `Tx`，`dispose` 只做纯状态 + bump generation/token）。

---

### `apps/desktop/src/workspace/registry/probe.rs` (transport worker / job pool)

**Analog:** 自身 `JobKind`/`JobSpec`、`execute_native_job`/`execute_wasm_job`、`ProbeReplyGuard`、`run_work`/`drain_done`/`close_window`。

**连接池/队列/完成守卫**（`probe.rs:32-38, 130-156, 181-205`）：
```rust
pub(super) static PROBE_POOL: Slot<ProbePoolSlot> = Slot::new();
pub(super) struct ProbePoolSlot { handle: RefCell<Option<PoolHandle>> }

struct ProbeReplyGuard {
    done: Arc<Mutex<Vec<ProbeCompletion>>>,
    waker: Option<rune::Waker>,
    fallback: Option<ProbeCompletion>,
}
impl ProbeReplyGuard { fn finish(mut self, completion: ProbeCompletion) { push_and_wake(...); self.fallback = None; } }
impl Drop for ProbeReplyGuard {
    fn drop(&mut self) { if let Some(fallback) = self.fallback.take() { push_and_wake(&self.done, &self.waker, fallback); } }
}

enum JobKind { FetchL { scope: ServerScope, generation: u64, batch_epoch: u64 }, Row { l: String, tag: ProbeTag, key: String, directory: String } }
struct JobSpec { server: Server, kind: JobKind, queue_epoch: u64, fallback: ProbeCompletion }
```
Driver-A 加一个 job kind（如 `JobKind::SessionList { directory, query_tag }` 或 `SessionList { request: AddOpenFetchRequest }`）及 raw 完成队列（在 `PoolShared` 增加 `done_sessions: Arc<Mutex<Vec<RawSessionFetch>>>`，或独立完成队列；不新增 `App` 字段）。worker 只 push `(request tag, Result<Vec<SessionInfo>, fieldless fail>)`；UI 线程 `drain` 后映射为 feature DTO（`RegistrySession` 需 `&App` 的 marks/recent/status，见上）。

**HTTP 调用模式**（`probe.rs:207-234`，native 分支；wasm 对照 `236-263`）：
```rust
let res = opencode_kit::async_task::block_on_fast(server.get_json_within_with("/api/debug/location", Duration::from_secs(10), decode_debug_location_dirs));
...
let url = build_fs_list_url(&l, &directory);
let res = opencode_kit::async_task::block_on_fast(server.get_json_within_with(&url, Duration::from_secs(10), decode_fs_list));
```
Driver-A 对照（RESEARCH Pattern 4）：URL `/api/session?directory={}&parentID=null&archived=false&order=desc&limit=50`，`percent_encode` 来自 `opencode_search::query::percent_encode`（`probe.rs:61-67`），timeout `Duration::from_secs(8)`（严格 `<10s`），decode `opencode_kit::model::SessionInfo::parse_sessions_bytes`；`get_json_within_with` 的 `T: Default` 要求 `Vec<SessionInfo>: Default`；失败只留 fieldless 失败类，不保留 URL/错误字符串。

**提交/取消/排空/关闭模式**（`probe.rs:369-464`）：`run_work(app, batch)` 按 `ProbeControl::{Disabled, CancelQueued, Enabled}` 处理；`drain_done(app)` 用 `std::mem::take(&mut *q)`；`close_window(app)` 清 `status`/`enabled`/`epoch`/`queue` 并清 `stale_l`。Driver-A 复用 `CancelQueued`（scope 切换 / 新 attempt）/`Disabled`（mode off）/close，并新增 `drain_add_open_fetches(app)` 或扩展 `drain_done` 的 raw 完成队列。`probe.rs` 已经 `use core::time::Duration;`（`:8`）。

---

### `apps/desktop/src/stories/shell/workspace_registry.rs` (story driver)

**Analog:** 自身 variant 7/8/9 接线。

**`VARIANTS` 与 `KEYS`**（`workspace_registry.rs:18-29, 47-186`）：
```rust
const VARIANTS: &[(&str, usize)] = &[
    ("Empty", 0),
    /* ... */
    ("Scroll restore & retry", 7),
    ("Availability", 8),
    ("Waterline", 9),
];
const KEYS: &[Trigger] = &[
    replay(|s, _| reset(s)),
    /* a,d,x,t,b,g,u,n,f,h,m,q,o,e,s,c,l,y,v,p,w ... */
    Trigger::key('v', "Run scroll restore scenarios", |s, _| v11::advance(s)),
    Trigger::key('p', "Step availability observation", |s, _| v11::advance_availability(s)),
    Trigger::key('w', "Step waterline scenarios", |s, _| v11::advance_waterline(s)),
];
```
追加 `("Add auto-open", 10)`（保持 0..9 字节不变）；追加 `Trigger::key('i', "Step add-open scenarios", |s, _| v11::advance_add_open(s))`（未占用字符 `i/j/k/z` 中选 `i`；现有字符：`a,d,x,t,b,g,u,n,f,h,m,q,o,e,s,c,l,y,v,p,w` + replay `r`）。

**variant 分派 / `reset` / `panel` 门禁**（`workspace_registry.rs:221-226, 342-348, 547-549`）：
```rust
fn reset(s: &mut App) {
    LAST_OPERATION.set(None);
    STATUS_STAGE.set(0);
    ACTIVITY_DIRTY_TRACE.set(None);
    v11::reset(s);
    ...
}
...
        7 | 8 | 9 => v11::fixture_value(s),
...
    if *s.fixture_run.variant == 8 { v11::seed_fixture(s); }
    if *s.fixture_run.variant == 9 { v11::seed_fixture9(s); }
...
    if *s.fixture_run.variant == 7 || *s.fixture_run.variant == 8 || *s.fixture_run.variant == 9 {
        root = root.child(v11::panel(s, p));
    }
```
改动：`:342` 改为 `7 | 8 | 9 | 10 => v11::fixture_value(s),`（同处编辑不增行）；`:547` 条件加 `|| *s.fixture_run.variant == 10`（同处编辑）；如需 seeded fixture 在 `:349` 附近加 `if *s.fixture_run.variant == 10 { v11::seed_fixture10(s); }`（可选，+1 行）；`reset` 的 `v11::reset(s)` 已存在无需改。加上 `VARIANTS` 1 行、`KEYS` 1 行 → 699 + ~3 ≤ 705 ≤ 720。

**注意**：`:547-549` 的 `panel` 门禁、`:342` fixture gate 与 `:183-185` key 注册都在现有行内编辑/append；不得改既有 `VARIANTS[0..=9]` 或既有 `KEYS` 字节。

---

### `apps/desktop/src/stories/shell/workspace_registry/v11.rs` (story fixtures / panels)

**Analog:** 自身 variant 8/9 区块（`v11.rs:278-504`）。

**先做空白/换行 only 压缩（不带任何 token 变化）**：候选块见 RESEARCH Pattern 9/Open Question 7（`thread_local!` 19-30、`fixture_value` 34-47、`reset` 49-54、`advance` 56-62、`panel` 64-90、`phase_tag` 92-99、counters/fx_tag 101-112、`TraceRun` 114-140、`b1..b6` 142-277）。压缩后须证明：
1. 去除空白/换行的 token 流与原始逐字节等价（保留字符串/字符字面量内空白）；
2. Story variants 0..9 的 non-side tree/脚本 SHA 9/9 与压缩前基线一致（09-04 先例）；
3. **绝不 `cargo fmt`/`rustfmt`**。
压缩后总行数须留给 variant 10 足够空间，最终 `v11.rs <= 520`。

**新增 variant 10 结构（对照 variant 8/9 风格）**：
- `thread_local!`（`v11.rs:19-30`）新增如 `static ADD_OPEN_DEMO_STEP: Cell<usize> = const { Cell::new(0) };`；`reset`（`49-54`）追加 `ADD_OPEN_DEMO_STEP.set(0);`（或专用 `reset10()`）。
- `fixture_value`（`34-47`）前置 `if *s.fixture_run.variant == 10 { return fixture10_value(s); }`（与 `9`/`8` 同款首行分派）。
- `panel`（`64-66`）前置 `if *s.fixture_run.variant == 10 { return panel10(s, p); }`。
- 新增 `pub(super) fn advance_add_open(s: &mut App)`（body 首行 `if *s.fixture_run.variant != 10 { return; }`，照 `advance` `56-57` / `advance_waterline` `433-434`）；可选 `seed_fixture10`（照 `seed_fixture9` `420-432`：`prepare(s, 0.0)`；fixture 下无需网络/真实存储），`fixture10_value`（照 `fixture9_value` `413-419`，用中性 `D:\work\...`/`/work/...` 路径）。
- 纯 trace 助手：照 `a1..a4`（`v11.rs:317-389`）与 `wl1..wl6`（`437-490`）的返回 `(String, Vec<String>)` 模式——用 `transition_add_open(&mut state, event)` 构造：
  - `9.999s` 不超时 / `10.0s` 超时（覆盖 `Awaiting` 与 `Opening`）；
  - 新 `Registered` 替换 `Awaiting` 与 `Opening`（新 attempt/新 due；旧 attempt 的迟到 `SessionsReady`/`Opened`/`OpenFailed`/`WatchTimedOut` 均 `state unchanged && effects.is_empty()`，对照 `a3` `355-374` 的 `st == before && fx.is_empty()` 计数）；
  - `Disposed -> Idle` 后新 Add 可用；`Failed` 后新 Add 可用；
  - `AddedNew`/`Restored`/`DuplicateVisible`/`Rejected` 分流摘要、availability unavailable 静默 `open.failed`、effects tag 集合无 Toast/Dialog（由类型构造；展示 `WatchStart`/`WatchStop`/`OpenRecent`/`OpenDraft` 标签 + 说明）。
  - 效果 tag helper 照 `avl_fx_tag`（`314`）/`fx_tag`（`109-112`）单行密集风格。
- `panel10(s, p)`：照 `panel8`（`390-405`）/`panel9`（`491-504`）：
  - trace group `.key("registry-add-open-trace")` `.role("group")` `.label("Add auto-open trace, model/Story fixture, persists() == false")`，head `p.text`，rows `p.muted`，detail `p.faint`；
  - fixture add/restore 摘要读内存 `doc`/`entries`/`expanded`/route（`crate::registry::WORKSPACE_REGISTRY` + `active_server_scope()`），展示 `last_outcome`/`last_attempt` 等；显式 `persists() == false`（照 `v11.rs:87, 403, 502` 文案）；
  - 明确 `StageHeld` caveat：`Story stage holds focus (StageHeld) so prompt focus is NOT proven here`（Story stage 使官方 `focus_session_entry` 返回 `StageHeld`，`question.rs:126-135`）；
  - preview `.h(240.0)` 包 `crate::registry::view(s, p)`（照 `v11.rs:87,403,502`）；footer 声明 `not real-host persistence or human-attendance evidence` 与 script keys（`p`/`i`/`r`/`e` 等，绝不点击 quick-new/session rows）。
- 约束：无断言宏/`panic!`/`unwrap`/`expect`/`unreachable!`；无网络/真实存储写；无 `.cursor`/`.link`/`.selectable`；只用 `p.text`/`p.muted`/`p.faint`（`El`/`col`/`row`/`text` 已 import，`v11.rs:13`）。

---

## 3. Shared Patterns（跨文件横切）

### 3.1 Explicit pure state machine（纯机 + 外部 runner）
**Source:** `scroll.rs:1-5, 19-84, 100-123, 282-376`；`drag_step` `state.rs:239-317`。
**Apply to:** `add_open.rs`（`transition_add_open` + `poll`）、Story trace。
- 一个 `enum AddOpenState`，变体只带合法字段（`due` 必须在 `Awaiting`/`Opening` 中携带）。
- 一个纯 `transition_add_open(&mut AddOpenState, AddOpenEvent) -> Vec<AddOpenEffect>`；`now` 来自事件 payload（logical seconds），零 host/`Tx`/clock/storage 访问。
- effects 在 caller drop `RefCell` borrow 后执行；不 `unwrap`/`expect`/`panic`。

### 3.2 Keyed wake 单 key 替换 + pending cancel flag
**Source:** `scroll.rs:267-268, 282-285, 339-366`；`availability.rs:17-18, 278-286, 451-469`；`state.rs:326-327`。
**Apply to:** `add_open.rs`、`state.rs`、`lib.rs`、`sessions.rs`。
```rust
pub(crate) const SCROLL_RESTORE_WAKE_KEY: WakeKey = WakeKey::new(0x7773_7372_3030_3031);
// poll start:
if host.registry().pending_scroll_wake_cancel.replace(false) { tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY); }
// execute:
if requested_cancel { tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY); }
if still_restoring && let Some(due) = last_wake_due { tx.wake_at_key(SCROLL_RESTORE_WAKE_KEY, due); }
```
`ADD_OPEN_WAKE_KEY = WakeKey::new(0x7773_616f_3030_3031)` 同 key `wake_at_key` 覆盖旧 deadline；`pending_add_open_wake_cancel: Cell<bool>` 供无 `Tx` 路径（`session_reconnected`）在下一真实 `tx` 帧取消 wake。

### 3.3 非 borrow 的效果执行 / 仅真实可见变化才 `registry_mut()` bump
**Source:** `scroll.rs:304-375`；`availability.rs:351-471`（`pixel_changed` 才 `let _ = host.registry_mut();`）；`lib.rs:347-372`。
**Apply to:** `add_open::poll`、`apply_picked_directory`。
- 纯 phase/`RefCell` 簿记得稳态不 `registry_mut()`/不 slot bump；只有真实 document/可见变化（open effect 之外的 Registry 写已由 `add_folder_in` 完成）才返回 `changed = true`。
- `after_stream` 各阶段非短路 `|=`；`add_open::poll` 在 `waterline::lift` 后、`scroll::drain` 前。

### 3.4 `State.next_token` mint attempt
**Source:** `actions.rs:369-373, 654-658`；`state.rs:325,343`。
**Apply to:** `add_open::apply_picked_directory`。
```rust
let token = {
    let state = host.registry_mut();
    state.next_token = state.next_token.wrapping_add(1).max(1);
    state.next_token
};
```
`attempt` 用 `next_token`，独立于 `scope.generation`；每次新 `Registered` 递增。

### 3.5 `apply_change` 单写 / 零写 + typed outcome 预读
**Source:** `actions.rs:184-216, 218-262, 264-291`；`model.rs:213-218 (entry_for_key), 220-267 (register)`。
**Apply to:** `add_open::apply_picked_directory`、`add_folder_in`（不改签名）。
- `DuplicateVisible`（`entry_for_key` 命中且 `removed_at.is_none()`）与 `Rejected`（`!registry_enabled()`/`get(scope).is_none()`/`!registrable`/空 key）在调 `add_folder_in` 前早退：零写、不改 `expanded`、不失效 in-flight attempt。
- `Restored`（命中且 `removed_at.is_some()`）成功后清内存 `ScopeState.waterlines.borrow_mut().remove(&key)`（D-04，零存储写）。
- 仅 `AddedNew`/`Restored` 且 `add_folder_in` 返回 `true`（`changed`）才进入 `Registered` 流程并 arm wake。

### 3.6 就绪守卫 + availability settle
**Source:** `session_cache.rs:22-49, 58-74, 139-146`；`availability.rs:32-78, 137-147, 189-204, 227-247`；`state.rs:362-372, 434-456`。
**Apply to:** `add_open::poll`、`session_cache.rs`、`availability.rs`。
- 就绪 = `SessionStore::loaded_rows(server, key) == Some(rows)`（`RowLoad::Loaded` + server 匹配 + `ReloadState::Idle`）；不比较 `stamp == host.session_stamp`、不用 `rows_for`/`sessions_for().is_empty()`。
- 行可用性 = `AvailabilityState::row_settled(key)`（同时查 `in_flight`/`queue`/`rows`）；`Some(false)` → `open.failed` 静默 `Failed`；`Some(true)` 才继续评估 session ready。
- 数据切片过滤/排序/cap 复用 `project::is_visible_row`/`group_for_directories` 的规则（`project.rs:13-57`，activity desc + id asc + `SESSION_LIMIT = 50`），Driver-A rows 不写入 `SessionStore`（避免 `flush_loads` 的 `stamp` 冲突）。

### 3.7 Dialog/Menu/Picker 延后门
**Source:** `focus.rs:338-339, 356`：
```rust
let dialog_closed = matches!(host.registry().dialog, DialogState::Closed);
let menu_closed = matches!(host.registry().menu, MenuState::Closed);
let overlays_closed = dialog_closed && menu_closed;
```
**Apply to:** `add_open::poll` 的 `SessionsReady`/open pre-check：`dialog.is_open() || !matches!(menu, MenuState::Closed) || !pending_picks.is_empty()` 时仅延后（保持 `Awaiting`，deadline 照走）；终态/取消仍由 deadline/`Disposed` 处理。

### 3.8 Fieldless bridge DTO + UI-thread 状态映射
**Source:** `availability.rs:100-116`；`host.rs:96-101, 114-115`；`registry.rs:304-310, 348-360, 422-464`；`probe.rs:369-443`。
**Apply to:** `host.rs`、`workspace/registry.rs`、`workspace/registry/probe.rs`。
- `Server`/`SessionInfo`/`probe_client` 永不进 feature trait；feature DTO 不带 URL/路径/错误串。
- `SessionInfo -> RegistrySession` 映射在 UI 线程用 `marks_snapshot()`/`recent_page.time(info)`/`root_of`/`session_menu` 投影（与 `session_rows` 完全一致）。

### 3.9 Story 证据/标签 / `persists()==false`
**Source:** `v11.rs:69, 87, 392, 403, 493, 502`；主 Story `:551`；`v11.rs:278-504`（variant 8/9 单行密度）。
**Apply to:** `v11.rs` variant 10、主 Story variant 10 接线。
- `thread_local!` 状态在 `reset` 清；`thread_local!` 不新增未清 static。
- 无网络/真实存储写；不点击 quick-new/session rows；`p.text`/`p.muted`/`p.faint` 语义着色；显式 `persists() == false` + `StageHeld` prompt-focus 不证明 + `not real-host persistence or human-attendance evidence`。
- 主 Story `<= 720`、`v11.rs <= 520`；append-only；绝不 `cargo fmt`/`rustfmt`。

### 3.10 门禁 / 构建命令（cwd = `packages/desktop`）
- `cargo check -p opencode-feature-workspace-registry --offline`
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`
- `cargo check -p opencode-desktop --offline`
- `cargo build -p opencode-desktop --offline`
- `pwsh -NoProfile -File scripts/guardrails.ps1`（14/14）
- `pwsh -NoProfile -File scripts/web.ps1 -Check`
- 手动只读 untracked `.rs` 检查（`add_open.rs` 未 tracked 不在 guardrails 的 `git ls-files` 扫描内）：`<=800` 行、无 `#[test]`/`cfg(test)`、无 `use crate::*`、`lib.rs` 保持 `#![forbid(unsafe_code)]`、无 `std::time::Instant`/`SystemTime`、无 `#[allow(dead_code)]`。

---

## 4. Partial Matches / New Constructs With No Direct Analog

这些是子构造而非新文件；各自已有强 analog，但目标没有现成同形代码，planner 应按 analog 组合，不要凭空发明模式：

| Construct | File | Nearest Analog | Reason / 组合方式 |
|---|---|---|---|
| `AddOpenIntent` 只读意图 DTO | `host.rs` + adapter `registry.rs` | `RegistrySession` DTO（`host.rs:67-80`）+ `DefaultHasher` 用法（`registry.rs:8, 86-116`）+ `drafts.rs` 文本 hash 先例 | 仓库目前没有 intent snapshot 方法；组合 route/tab/composer hash/draft_dir/draft_has_content 为 `Copy` DTO（仅 `u8`/`u64`/`bool`，无 prompt 文本） |
| `focus_composer` host 方法 | `host.rs` + adapter `registry.rs` | `host.rs:116` `focus_open_tab` 转发模式 + 官方 `focus_session_entry`（`session/timeline/question.rs:109-156`） | 仓库内无薄 `focus_composer`；照 `focus_open_tab` 形状委托官方，不复制 touch/dock 规则 |
| `JobKind::SessionList` + raw `SessionInfo` 完成队列 | `apps/desktop/.../registry/probe.rs` | `JobKind::FetchL`/`Row`（`probe.rs:181-183`）+ `ProbeReplyGuard` + `execute_native_job`/`execute_wasm_job`（`207-263`） | 现有池只做 `FetchL`/`Row`；新增 job kind 与 raw 完成队列（不写 `SessionStore`），复用 `ProbeControl` 取消/关闭语义与 `get_json_within_with` |
| `AddOutcome` typed outcome enum | `add_open.rs` | `availability.rs` 枚举风格；`model::RegisterResult { entry, changed }`（`model.rs:58-64`） | `RegisterResult` 无 `Restored` 类型；通过变异前读 `entry_for_key` + `removed_at` + `registrable` 在 edge 推导，不改 `model.rs` 公共签名 |

---

## 5. Metadata

**Analog search scope:** `packages/desktop/features/workspace-registry/src/`（全部 16 个模块）、`packages/desktop/apps/desktop/src/workspace/registry/`、`packages/desktop/apps/desktop/src/stories/shell/workspace_registry/`、`packages/desktop/crates/opencode-kernel/src/scheduler/`（close hook 语义）。
**Files scanned:** 16（feature）+ 2（adapter）+ 2（Story）+ 1（scheduler 类型）；所有被引用 analog 路径经 `git ls-files -- <path>` 验证 tracked（16/16 非空）。
**Pattern extraction date:** 2027-01-01
**Line counts:** 实测 `ReadAllLines`（见 §0）；当前 `actions.rs` 737、`availability.rs` 510、`state.rs` 524、`lib.rs` 559、`host.rs` 153、`sessions.rs` 492、`session_cache.rs` 433、`workspace/registry.rs` 591、`probe.rs` 464、主 Story 699、`v11.rs` 504。
**Wake key check:** `rg "0x7773_"` 全仓仅命中 scroll `0x7773_7372_3030_3031`、focus `0x7773_6672_3030_3031`、probe `0x7773_7072_3030_3031` 与 4 个 `0x7773_5f...`；`0x7773_616f_3030_3031` 无冲突。
