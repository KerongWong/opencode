# Phase 7: 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝 - Pattern Map

**Mapped:** 2026-12-31
**Files analyzed:** 8 (2 new, 6 modified — matches `07-CONTEXT.md` `<decisions>`/`<code_context>` and `07-UI-SPEC.md`)
**Analogs found:** 8 / 8
**Tracking note:** Every analog file cited below was verified git-tracked with `git ls-files -- <path>` (non-empty output). No `.gsd/capabilities/...` mirror paths are used. The two NEW files (`packages/desktop/features/workspace-registry/src/scroll.rs` and `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs`) will intentionally remain **untracked** in the working tree because `git add` / `git commit` are forbidden (`packages/desktop/AGENTS.md`, `ROADMAP.md:152`). All line numbers below were read directly from the current post-Phase-6 working tree on 2026-12-31 and match `07-CONTEXT.md` `<code_context>`.

**Path convention in excerpts:** File paths in headings are repo-root-relative. Commands and Cargo-relative paths in `Verification` are relative to `packages/desktop` (mandatory cwd for all Cargo and `scripts/*` commands per `packages/desktop/AGENTS.md:3,32`).

---

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `packages/desktop/features/workspace-registry/src/scroll.rs` (NEW) | service / explicit state machine + edge effect runner | event-driven (`scroll_inbox` + `Tick`/`UserInput` → pure `scroll_step` → `Vec<ScrollEffect>` executed on `tx`/`host`) | `packages/desktop/features/workspace-registry/src/focus.rs` (machine + wake effects + poll edge) + `packages/desktop/features/workspace-registry/src/lib.rs` (`drain_scroll` `Phase` persistence gate) | exact (machine structure from `focus.rs`; `Persist` write gate from `lib.rs:235-261` / `actions.rs`) |
| `packages/desktop/features/workspace-registry/src/state.rs` (MOD) | model / state types + exhaustive enum helpers | CRUD (in-memory `Phase` doc state, interior `RefCell`/`Cell` non-pixel bookkeeping, pure `DialogState` queries) | `packages/desktop/features/workspace-registry/src/state.rs` itself (`Phase::document`/`document_mut` exhaustive `match` at `:26-40`, `ScopeState` interior `RefCell`/`Cell` at `:59-95`) + `focus.rs:22-28` explicit enum style | exact |
| `packages/desktop/features/workspace-registry/src/lib.rs` (MOD) | service orchestrator / feature entry points (`poll`, `after_stream`, `prepare`, `hydrate_scope`, cleanup) | event-driven / batch frame orchestration + CRUD hydration | `packages/desktop/features/workspace-registry/src/lib.rs` itself (`poll` + `focus` wiring `:374-378`, `poll_host_steps` `:380-451`, `drain_picked` inbox drain `:264-292`, `hydrate_scope` block-scoped `registry_mut` + outside write `:93-113`) | exact |
| `packages/desktop/features/workspace-registry/src/view.rs` (MOD) | component (Rune `El` view builder + layout/scroll observer callbacks) | event-driven observation push (render/scroll callback → non-blocking `scroll_inbox` push; zero machine mutation during render) | `packages/desktop/features/workspace-registry/src/view.rs` itself (`scroll_sink.try_borrow_mut()` in `on_scroll_offset` `:155-163`, `rects.try_borrow_mut()` in `on_layout_tx` `:335-342`) | exact |
| `packages/desktop/features/workspace-registry/src/actions.rs` (MOD) | service / command & dialog actions (`apply_change`, `register_in`, `set_scroll_top`, close helpers) | CRUD (candidate doc clone → `changed` gate → single `registry_mut()` commit → outside-borrow `storage_write_json`) + command | `packages/desktop/features/workspace-registry/src/sessions.rs` (`flush_loads` read-only `needs_work` check before `registry_mut()` `:326-359`) + `focus.rs:406-422` (compare `next != before` before `registry_mut()`) + existing `actions.rs` `Phase`/`persists()` gate (`:211-228`) | exact |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` (MOD) | provider / thin adapter `Feature::register` scheduler & overlay wiring | request-response / lifecycle system registration (`builder.schedule` + `.after_all`) | `packages/desktop/apps/desktop/src/session/timeline/find.rs` (`Feature::register` `DERIVE_TIMELINE` `.schedule(...).after(...)` `:332-334`) + `packages/desktop/apps/desktop/src/kernel.rs` (`.schedule(...).after_all(...)` `:514-520,541-543`; `tick.stream` `:522-524`) | exact |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (MOD) | component / Story root (append-only variant 7 wiring into `VARIANTS`/`KEYS`/`reset`/`view`) | event-driven (Story key triggers + reset dispatch) + view composition | `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` itself (variant `6` append points: `VARIANTS` `:17-25`, `thread_local!` `:27-36` + `reset` `:214-217`, `'y'` `KEYS` tail `:170-178`, `6 =>` match arm `:326-335`, `variant == 6` view block `:520-535`, trailing `Evidence` `:536-539`) + `shell/panels.rs:3` (`mod dispatch;` in non-`mod.rs` file) | exact |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (NEW) | component / Story variant submodule (pure trace builders, `thread_local!` state, `panel` `El`) | transform (scripted `scroll_step` calls → formatted observation strings) + event-driven (`'v'` key `advance` → `thread_local` stage + fixture `set_scroll_top`) | `packages/desktop/apps/desktop/src/shell/panels/dispatch.rs` (child module in sibling subfolder with `pub(super) fn` API) + `packages/desktop/apps/desktop/src/stories/timeline/command_count.rs` (`thread_local!` `Cell` + reset/open mutation) + `workspace_registry.rs` `status_time_observations` (`:585-648`) | exact |

---

## Pattern Assignments

### 1. `packages/desktop/features/workspace-registry/src/scroll.rs` (NEW — service / explicit state machine + edge runner)

**Primary Analog:** `packages/desktop/features/workspace-registry/src/focus.rs` (structural template for explicit enum + pure step + keyed wake directive + `poll`/`drain` edge runner). `focus.rs` itself is **zero-diff** this phase — copy its *shape*, not edits to it.
**Secondary Analogs:** `packages/desktop/features/workspace-registry/src/lib.rs:183-262` (legacy `drain_scroll` `Phase` write gate being replaced), `packages/desktop/features/workspace-registry/src/view.rs:27-32` (`scroll_key`), `packages/desktop/features/workspace-registry/src/lib.rs:95-112` (block-scoped `registry_mut` → outside `storage_write_json`).

**Module style & constants pattern** (`focus.rs:4-19` — note `focus.rs` uses `pub(crate)` because no external crate drives it; `scroll.rs` pure types must be `pub` per `07-UI-SPEC.md:204`):
```rust
use opencode_kit::servers::ServerScope;
use rune::{Tx, WakeKey};

use crate::host::{RegistrySession, WorkspaceRegistryHost};
use crate::path::directory_key;
use crate::state::{DialogState, MenuState};

/// Bounded window (logical seconds from `poll`'s `now`) for restoring focus after a focused
/// session row disappears; the first ask is immediate and follow-ups use keyed wakes.
pub(crate) const SESSION_FOCUS_WINDOW_SECS: f64 = 1.5;
const SESSION_FOCUS_PROMPT_GRACE_SECS: f64 = 0.6;
const SESSION_FOCUS_MAX_ASKS: u8 = 4;
const FOCUS_EPS: f64 = 1e-6;

/// Runtime-unique keyed wake for the bounded post-removal focus-restore follow-ups.
pub(crate) const SESSION_FOCUS_WAKE_KEY: WakeKey = WakeKey::new(0x7773_6672_3030_3031);
```
Apply to `scroll.rs`:
- Imports: `use std::cell::RefCell;` (only if needed for local helpers — `ScopeState.scroll` field itself lives in `state.rs`), `use rune::{ScrollSource, Tx, WakeKey};` (`ScrollSource` is re-exported at `rune` root; `view.rs:13` already imports `ScrollPos` from `rune` root), `use opencode_kit::servers::ServerScope;`, `use crate::host::{STORAGE_NAMESPACE, WorkspaceRegistryHost, storage_key};`, `use crate::state::{Phase, State};`, `use crate::view::scroll_key;`.
- `pub(crate) const SCROLL_RESTORE_WAKE_KEY: WakeKey = WakeKey::new(0x7773_7372_3030_3031);` plus `const RESTORE_WINDOW_SECS: f64 = 2.0;`, `const RESTORE_RETRY_SECS: f64 = 0.1;`, `const MAX_RESTORE_RETRIES: u8 = 32;`, `const RESTORE_EPS: f64 = 0.5;` (`07-UI-SPEC.md:205-210`).
- Public pure surface (`pub` so Story `v11.rs` in `opencode-desktop` can construct/match them — avoids `private_interfaces` warning and needs zero `#[allow(dead_code)]`): `ScrollPhase` (`WaitingRender { target }`, `Restoring { target, started_at, due, deadline, retries, last_max_at_ask }`, `Landed { offset }`, `Idle` — all `pub` fields on variants/enums are implicit), `ScrollState { pub phase, pub saved, pub observed, pub max }` + `pub fn new(saved: f64) -> Self`, `ScrollInput` (`Rendered`, `Observed { offset, max, source }`), `ScrollEvent` (`Rendered`, `Observed`, `Tick`, `UserInput`, `Reset`, `SetSaved`, `Disabled`), `ScrollEffect` (`ScrollTo(f64)`, `WakeAt(f64)`, `CancelWake`, `Persist(f64)`), `pub fn scroll_step(state: &mut ScrollState, event: ScrollEvent) -> Vec<ScrollEffect>` (`07-UI-SPEC.md:213-238`). Keep `drain`, `push_scroll_input` (`impl State`), and `SCROLL_RESTORE_WAKE_KEY` `pub(crate)`.

**Explicit enum shape — variants carry only valid fields, zero `Cell` fields** (`focus.rs:22-28`):
```rust
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum SessionFocusRestore {
    #[default]
    Idle,
    Tracking { dir_key: String, row_elem_key: String },
    PendingRestore { dir_key: String, row_elem_key: String, started_at: f64, last_asked_at: f64, asks: u8 },
}
```
Copy this one-enum-per-machine style with `#[derive(Clone, Debug, PartialEq)]` on `ScrollPhase` and `ScrollState` (UI-SPEC `:214,222` specifies `PartialEq`; `ScrollPhase` has no `#[default]` — implement `ScrollState::new` explicitly rather than `Default`).

**Pure `step` transition & effect-vector pattern** (`focus.rs:59-69,97-111` — pure state→next-state + effect, no `tx`/`host`/storage/clock I/O inside; `cancel` only emitted when leaving an armed phase):
```rust
pub(crate) fn session_focus_step(state: &mut SessionFocusRestore, event: SessionFocusEvent<'_>) -> SessionFocusEffect {
    let current = std::mem::take(state);
    let (next, effect) = match event {
        SessionFocusEvent::Poll { frame, tracked_present } => poll_transition(current, frame, tracked_present),
        SessionFocusEvent::RowLost { frame, dir_key, row_elem_key, row_still_rendered } => {
            row_lost_transition(current, frame, dir_key, row_elem_key, row_still_rendered)
        }
    };
    *state = next;
    effect
}
```
`focus.rs:97-111` (`cancel_to_idle` / `idle_keep` / `cancel_pending` — the exact rule for "`CancelWake` only when leaving `Restoring`, never in steady `Idle`"):
```rust
fn cancel_to_idle(current: SessionFocusRestore) -> (SessionFocusRestore, SessionFocusEffect) {
    match current {
        SessionFocusRestore::Idle => (SessionFocusRestore::Idle, SessionFocusEffect::None),
        SessionFocusRestore::PendingRestore { .. } => cancel_pending(),
        SessionFocusRestore::Tracking { .. } => idle_keep(),
    }
}

fn idle_keep() -> (SessionFocusRestore, SessionFocusEffect) {
    (SessionFocusRestore::Idle, SessionFocusEffect::Transition { focus: None, wake: WakeDirective::Keep })
}

fn cancel_pending() -> (SessionFocusRestore, SessionFocusEffect) {
    (SessionFocusRestore::Idle, SessionFocusEffect::Transition { focus: None, wake: WakeDirective::Cancel })
}
```
For `scroll_step(&mut ScrollState, ScrollEvent) -> Vec<ScrollEffect>` implement the **exact transition table in `07-UI-SPEC.md:244-268`** (authoritative over older draft table in `ARCHITECTURE.md:611-630` where they differ — notably UI-SPEC: non-user `Observed` in `Idle` emits `[]`, `UserInput` never emits `Persist`, `Rendered` with pre-nonzero `observed` emits `[]`, `SetSaved` invalid `offset` is no-op). Match `(phase, event)` exhaustively or use guarded arms with explicit catch-all returning `Vec::new()` **without mutating** (avoid `std::mem::take(state)` if `ScrollState` doesn't impl `Default` — either destructure `state.phase` via `std::mem::replace(&mut state.phase, ScrollPhase::Idle)` after matching, or match `(&state.phase, &event)` and assign `state.phase = next_phase` — keeping `ScrollState` non-`Default` is fine since `UI-SPEC:230` specifies `ScrollState::new(saved)`).

**Bounded retry & idempotent `Tick` guards** (`focus.rs:142-161` — same-window + `due` idempotence + retry-cap guards to mirror for `deadline`/`due`/`MAX_RESTORE_RETRIES`):
```rust
    if !elapsed.is_finite() || elapsed + FOCUS_EPS >= SESSION_FOCUS_WINDOW_SECS {
        return cancel_pending();
    }
    let target = restored_target(&dir_key, frame.visible_keys);
    if frame.focused == Some(target.as_str()) {
        return cancel_pending();
    }
    if frame.user_input || !passive_position(frame.focused, frame.focus_in_sidebar, elapsed) {
        return cancel_pending();
    }
    let due = next_check_at(started_at, asks);
    if frame.now <= last_asked_at || frame.now + FOCUS_EPS < due {
        return (
            SessionFocusRestore::PendingRestore { dir_key, row_elem_key, started_at, last_asked_at, asks },
            SessionFocusEffect::None,
        );
    }
    if asks >= SESSION_FOCUS_MAX_ASKS {
        return cancel_pending();
    }
```
Note `ScrollSource` is `#[non_exhaustive]` (pinned Rune `rune-el/src/el/layout_watch.rs:27-45`: `None` default, `Direct`, `Momentum`, `EdgeReturn`, `Programmatic`; `rune/src/lib.rs:335` re-exports both `ScrollPos` and `ScrollSource`) — always write `is_user_source(s) = matches!(s, ScrollSource::Direct | ScrollSource::Momentum)` or a `match` with a `_ => false` non-user arm; never exhaustively match `ScrollSource` without `_`.

**Effect runner on `tx` (after dropping borrows)** (`focus.rs:303-326`):
```rust
fn apply_focus_effect(tx: &mut Tx, effect: SessionFocusEffect) -> bool {
    let SessionFocusEffect::Transition { focus, wake } = effect else {
        return false;
    };
    let mut acted = false;
    if let Some(target) = focus
        && tx.focused() != Some(target.as_str())
    {
        tx.focus(target, tx.focus_visible());
        acted = true;
    }
    match wake {
        WakeDirective::Keep => {}
        WakeDirective::At(due) => {
            tx.wake_at_key(SESSION_FOCUS_WAKE_KEY, due);
            acted = true;
        }
        WakeDirective::Cancel => {
            tx.cancel_wake(SESSION_FOCUS_WAKE_KEY);
            acted = true;
        }
    }
    acted
}
```
Adaptation for `scroll::drain` (`pub(crate) fn drain(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool`, `07-UI-SPEC.md:276-289`):
1. Flush `host.registry().pending_scroll_wake_cancel.replace(false)` first → one `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` if true.
2. Drain inbox in its own statement (`lib.rs:265` pattern below), keep only entries where `scope == host.active_scope()` and `state.scope_generation(&scope) == Some(generation)`. Also drain/clear entries for non-active scopes so the inbox never accumulates.
3. If `tx.input_waiting()` (`rune` `keys.rs:181`), feed `ScrollEvent::UserInput { now }` into active scope machine **before** inbox events.
4. Inside a scoped `RefCell` borrow on `scope_state.scroll` (accessed via read-only `host.registry()` — **never** `host.registry_mut()` for machine state, unlike `focus.rs:412` which stores `focus_restore` directly on `ScopeState` without `RefCell`): feed mapped `Rendered`/`Observed` events in order, collect `Vec<ScrollEffect>` into a local `Vec`, and feed a trailing self-healing `ScrollEvent::Tick { now }` when still `Restoring` and `now >= due - 1e-6`. Update `last_rendered` only if a `Rendered` input was consumed (UI-SPEC `:283,288`). **Drop the `Ref`/`RefMut` before any `tx`/`host` call.**
5. Coalesce effects outside borrow (UI-SPEC `:276,289`): at most one `CancelWake` then one `WakeAt` if frame ends in `Restoring` with a new `due` (Rune `wake_at_key` replaces due in place for the same key and `cancel_wake` is a no-op if unarmed; within one turn last call per key wins — pinned Rune `rune-el/src/el/tx/wake.rs:75-81,152-158`), at most one `tx.scroll_to_instant_f64(scroll_key(&scope), 0.0, target)` (signature verified at `rune-el/src/el/tx/scroll.rs:474`: `pub fn scroll_to_instant_f64(&mut self, key: impl Into<String>, x: f64, y: f64)`), and at most one `Persist(y)` executed via the gate below.

**`Persist(y)` write gate — `!persists()` parity and `Phase` match** (`lib.rs:231-261` — keep exact `std::mem::replace` phase match and write outside slot borrow; add pre-check before `registry_mut()` per UI-SPEC `:278`):
```rust
        if !persists {
            scroll.saved.set(offset);
            return;
        }
        let Some(scope_state) = host.registry_mut().scopes.get_mut(&scope) else {
            return;
        };
        let phase = std::mem::replace(&mut scope_state.phase, Phase::Waiting);
        let (next, write) = match phase {
            Phase::Waiting => (Phase::Waiting, None),
            Phase::Booted(mut doc) => {
                doc.set_scroll_top(offset);
                (Phase::BootedDirty(doc), None)
            }
            Phase::BootedDirty(mut doc) => {
                doc.set_scroll_top(offset);
                (Phase::BootedDirty(doc), None)
            }
            Phase::Ready(mut doc) => {
                doc.set_scroll_top(offset);
                let value = doc.to_json();
                (Phase::Ready(doc), Some((storage_key(&scope), value)))
            }
        };
        scope_state.phase = next;
        scroll.saved.set(offset);
        write
    };
    if let Some((key, value)) = write {
        host.storage_write_json(STORAGE_NAMESPACE, &key, &value);
    }
```
For the new `scroll.rs` `Persist(y)` edge runner:
- `if !host.persists() { return false; }` — machine `saved` was already updated by `scroll_step` in the user branch; never touch `phase.document_mut()`, `registry_mut()`, `to_json()`, or `storage_write_json` (`UI-SPEC:277`).
- Read-only pre-check via `host.registry()` (`slots.get` — zero version bump): scope matches `host.active_scope()`, `scope_state` exists, `!matches!(scope_state.phase, Phase::Waiting)`, and `scope_state.phase.document().is_some_and(|doc| doc.scroll_top() != y)`. If not → return `false` with **zero** `registry_mut()` (`UI-SPEC:278`).
- Single scoped `let write = { let state = host.registry_mut(); ... };` block using `std::mem::replace(&mut scope_state.phase, Phase::Waiting)` with `doc.set_scroll_top(y)` checked (`Ready` → `doc.to_json()` only when `true`; `Booted` → `BootedDirty` with `value = None`; `BootedDirty` → `BootedDirty` with `None`; `Waiting` → `Phase::Waiting`, `None`); machine `saved` is NOT modified here (already `y` from `step`).
- After block ends: `if let Some(value) = write { host.storage_write_json(STORAGE_NAMESPACE, &storage_key(&scope), &value); true } else { false }` (mirror `lib.rs:259-261` / `lib.rs:95-113` block-outside write).

**`impl State` inbox push helper** (`view.rs:160-162` non-panicking `try_borrow_mut` + UI-SPEC `:283`):
```rust
pub(crate) fn push_scroll_input(&self, scope: ServerScope, generation: u64, input: ScrollInput) {
    if let Ok(mut q) = self.scroll_inbox.try_borrow_mut() {
        q.push((scope, generation, input));
    }
}
```
Put `impl State { pub(crate) fn push_scroll_input(...) }` in `scroll.rs` (allowed: same crate, inherent impl on `crate::state::State`); `State` fields `scroll_inbox` and `pending_scroll_wake_cancel` stay `pub(crate)` in `state.rs`.

---

### 2. `packages/desktop/features/workspace-registry/src/state.rs` (MOD — model / state types + exhaustive `DialogState` helpers)

**Primary Analog:** `state.rs` itself (`Phase` exhaustive `match` helpers at `:26-40` and `ScopeState` interior mutability at `:59-95`).
**Cross-module analog:** `focus.rs:13` (`pub(crate) use` / sibling type sharing) and `state.rs:13` (`pub(crate) use crate::focus::SessionFocusRestore;` — proves `state.rs` referencing a sibling module's types that in turn references `state` compiles cleanly in Rust).

**Exhaustive `match` helper style — no wildcard `_` on field access** (`state.rs:26-40`):
```rust
impl Phase {
    pub(crate) fn document(&self) -> Option<&WorkspaceRegistry> {
        match self {
            Self::Waiting => None,
            Self::Booted(doc) | Self::BootedDirty(doc) | Self::Ready(doc) => Some(doc),
        }
    }

    pub(crate) fn document_mut(&mut self) -> Option<&mut WorkspaceRegistry> {
        match self {
            Self::Waiting => None,
            Self::Booted(doc) | Self::BootedDirty(doc) | Self::Ready(doc) => Some(doc),
        }
    }
}
```
**Current `State` dialog methods that MUST be rewritten to delegate to `DialogState` helpers** (currently contain `_ => None` / `matches!` at `state.rs:380-400`):
```rust
    pub fn rename_dialog_open(&self) -> bool {
        matches!(self.dialog, DialogState::Rename { .. })
    }

    pub fn remove_dialog_open(&self) -> bool {
        matches!(self.dialog, DialogState::Remove { .. })
    }

    pub(crate) fn rename_edit(&self) -> Option<&TextEdit> {
        match &self.dialog {
            DialogState::Rename { editor, .. } => Some(editor),
            _ => None,
        }
    }

    pub(crate) fn rename_edit_mut(&mut self) -> Option<&mut TextEdit> {
        match &mut self.dialog {
            DialogState::Rename { editor, .. } => Some(editor),
            _ => None,
        }
    }
```
Per `07-UI-SPEC.md:330-347`:
- Keep `DialogState` (`state.rs:108-127`) variants, field names/types, and `#[derive(Clone, Default)]` **byte-identical** — add `impl DialogState` below it with **all `pub(crate)`** helpers: `scope() -> Option<&ServerScope>`, `generation() -> Option<u64>`, `return_focus() -> Option<String>`, `overlay_id() -> Option<&'static str>` (`Self::Rename { .. } => Some(crate::RENAME_OVERLAY_ID)`, `Self::Remove { .. } => Some(crate::REMOVE_OVERLAY_ID)`, `Self::Closed => None` — constants live at `lib.rs:52-53` and adapter imports them from the feature crate, `workspace/registry.rs:14`), `is_open() -> bool` (`self.overlay_id().is_some()`), `rename_edit() -> Option<&TextEdit>` (`Some(editor.as_ref())` on `Rename`, explicit `Self::Closed | Self::Remove { .. } => None` — **never `_ => None`** so Phase 11 `MaintainExpanded` forces a compile error), `rename_edit_mut() -> Option<&mut TextEdit>` (`Some(editor.as_mut())`, same explicit non-`_` `None` arm).
- Rewrite the four `State` methods above as thin delegations (preserving `pub` on `rename_dialog_open`/`remove_dialog_open` because adapter `.with_is_open` calls them at `workspace/registry.rs:533,548`):
  - `rename_dialog_open` → `self.dialog.overlay_id() == Some(crate::RENAME_OVERLAY_ID)`
  - `remove_dialog_open` → `self.dialog.overlay_id() == Some(crate::REMOVE_OVERLAY_ID)`
  - `rename_edit` → `self.dialog.rename_edit()`
  - `rename_edit_mut` → `self.dialog.rename_edit_mut()`

**`ScopeState.scroll` conversion (`Rc<ScrollState>` → `RefCell<ScrollState>`)** — current code at `state.rs:59-95`:
```rust
pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    pub(crate) scroll: Rc<ScrollState>,
    pub(crate) sessions: RefCell<SessionStore>,
    pub(crate) spelling_checked: Cell<bool>,
    pub(crate) spelling_stamp: Cell<Option<u64>>,
    pub(crate) focus_restore: SessionFocusRestore,
}

impl ScopeState {
    pub(crate) fn new(phase: Phase) -> Self {
        let saved = phase.document().map_or(0.0, WorkspaceRegistry::scroll_top);
        Self {
            phase,
            generation: 1,
            scroll: Rc::new(ScrollState {
                saved: Cell::new(saved),
                observed: Cell::new(0.0),
                restore_pending: Cell::new(true),
                restore_issued: Cell::new(false),
                restore_armed: Cell::new(false),
                restore_ignore: Cell::new(None),
            }),
            sessions: RefCell::new(SessionStore::default()),
            spelling_checked: Cell::new(false),
            spelling_stamp: Cell::new(None),
            focus_restore: SessionFocusRestore::Idle,
        }
    }

    pub(crate) fn sync_scroll(&mut self) {
        if let Some(doc) = self.phase.document_mut() {
            doc.set_scroll_top(self.scroll.saved.get());
        }
    }
}
```
Required edits per `07-UI-SPEC.md:234,291,616` (Assumption 4 resolves CONTEXT's `&self`/`&mut self` ambiguity by keeping `&mut self`):
- Delete legacy `ScrollState` struct (`state.rs:42-57`) and `pub(crate) use crate::focus::SessionFocusRestore;` stays at `:13`. Add `use crate::scroll::ScrollState;` (sibling module reference — same as `state.rs:13` referencing `crate::focus`).
- `ScopeState.scroll` becomes `pub(crate) scroll: RefCell<ScrollState>` (drop `Rc` here; `Rc` is still used for `picked`/`rects`/`scroll_inbox` so keep `use std::rc::Rc;` at `state.rs:3`). `ScopeState` must **not** derive `PartialEq` (it currently does not).
- `ScopeState::new`: `let saved = phase.document().map_or(0.0, WorkspaceRegistry::scroll_top);` then `scroll: RefCell::new(ScrollState::new(saved))` (`saved > 0.0` → `WaitingRender { target: saved }`, else `Idle` inside `ScrollState::new`).
- `sync_scroll(&mut self)` — **borrow order matters**: bind `let saved = self.scroll.borrow().saved;` (statement ends → `Ref` dropped) BEFORE `if let Some(doc) = self.phase.document_mut() { doc.set_scroll_top(saved); }`.
- `State` fields (`state.rs:281-313`): replace `pub(crate) scroll_sink: Rc<RefCell<Option<(ServerScope, f64)>>>` with `pub(crate) scroll_inbox: Rc<RefCell<Vec<(ServerScope, u64, crate::scroll::ScrollInput)>>>` plus `pub(crate) pending_scroll_wake_cancel: Cell<bool>`; initialize in `Default` with `Rc::new(RefCell::new(Vec::new()))` and `Cell::new(false)`.
- Keep `last_rendered: RefCell<Option<ServerScope>>` (`state.rs:293`), `clear_rendered` (`:351-353`), `rendered` (`:355-357`) — they are now touched ONLY by `scroll::drain` and `clear_disabled_state`/`hydrate_scope`, never from `view()` (`UI-SPEC:283,618`). Delete `note_rendered` (`:333-349`) and `take_scroll_restore` (`:361-378`) once callers in `view.rs`/`lib.rs` are removed in the same phase.
- Do NOT touch `MenuState`, `DragState`/`drag_step` (`:97-279`), or `sessions_for`/`has_expanded_rows`/`has_visible_time_rows` (`:403-476`).

---

### 3. `packages/desktop/features/workspace-registry/src/lib.rs` (MOD — service orchestrator, module wiring, `poll`/`after_stream`/`prepare`)

**Primary Analog:** `lib.rs` itself (`focus` module wiring + `poll`/`poll_host_steps` split + `drain_picked` drain-into-Vec + `hydrate_scope` block-scoped `registry_mut`).

**Module declaration & re-export pattern — private module + explicit root `pub use`** (`lib.rs:22-25` + `lib.rs:52-53`):
```rust
mod actions;
pub(crate) mod focus;
pub(crate) mod session_cache;
pub use actions::*;
```
and (`lib.rs:52-53` — used by `DialogState::overlay_id()`):
```rust
pub const RENAME_OVERLAY_ID: &str = "dialog.workspace_registry.rename";
pub const REMOVE_OVERLAY_ID: &str = "dialog.workspace_registry.remove";
```
Add near `mod actions;` / `pub(crate) mod focus;`:
```rust
mod scroll;
```
and near the other `pub use` lines (`lib.rs:27-37`):
```rust
pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};
```
(`mod scroll;` private + named `pub use` exposes only the pure machine to external crates while keeping `scroll::drain`, `SCROLL_RESTORE_WAKE_KEY`, and `push_scroll_input` crate-internal — exactly per `07-UI-SPEC.md:204`.) Keep `#![forbid(unsafe_code)]` at `lib.rs:8` untouched.

**`poll` keeps `focus::poll_focus_restore` last on real `tx`** (`lib.rs:374-378` — keep these 5 lines structurally unchanged):
```rust
pub fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    let mut changed = poll_host_steps(host, tx);
    changed |= crate::focus::poll_focus_restore(host, now, tx);
    changed
}
```

**Current `poll_host_steps` tail — exact lines to remove vs keep** (`lib.rs:437-450`):
```rust
    changed |= hydrate_scope(host, &active_scope);
    let server = host.active_server();
    changed |= sync_spelling(host, &active_scope, &server);
    if let Some(saved) = host.registry().take_scroll_restore(&active_scope) {
        tx.scroll_to_instant_f64(crate::view::scroll_key(&active_scope), 0.0, saved);
        changed = true;
    }
    changed |= drain_picked(host, tx);
    changed |= crate::sessions::flush_loads(host);
    drain_scroll(host);
    if matches!(host.registry().drag, DragState::Dropped { .. }) {
        let _ = drag_step(&mut host.registry_mut().drag, DragEvent::Flush);
    }
    changed
```
- **Keep in `poll_host_steps`** (in order): mode-off early return / `clear_disabled_state` + `mode_enabled = false` (`lib.rs:381-388`), mode-on `mode_enabled = true` edge (`:389-393` — also re-arm active scope via `ScrollEvent::Reset` from `doc.scroll_top()` so re-enabling mode restores cleanly per `UI-SPEC:312`), `close_stale_dialog` (`:395`), scope-switch cleanup (`:396-436`), `hydrate_scope` (`:437`), `drain_picked` (`:444`), drag `Dropped` flush (`:447-449`).
- **Remove from `poll_host_steps`** (moving to `after_stream`): `sync_spelling` (`:438-439`), `take_scroll_restore` + `scroll_to_instant_f64` block (`:440-443`, delete entirely — replaced by `scroll` machine), `sessions::flush_loads` (`:445`), `drain_scroll(host)` call (`:446`) and delete `fn drain_scroll` (`:183-262` — logic moves to `scroll::drain`).
- **Scope-switch cleanup replacements inside `poll_host_steps` (`:416-424`):** replace `scroll_sink` stale check/take with `scroll_inbox` retain/clear (`q.retain(|(s, _, _)| s == &active_scope)` or clear inbox for non-active scope — UI-SPEC `:312` allows clearing non-active/all inbox items) and feed `ScrollEvent::Disabled` (or `Reset` for active on mode-on edge) to non-`Idle` scroll machines collecting `CancelWake` into `pending_scroll_wake_cancel.set(true)`. Keep `SESSION_FOCUS_WAKE_KEY` `tx.cancel_wake` at `:433` (`UI-SPEC:392`).
- **Critical `pending_scroll_wake_cancel` rule (`UI-SPEC:322`):** `poll_host_steps` runs on `prepare`'s throwaway `Tx::default()` (`lib.rs:457-461`) as well as `poll`'s real `tx`. Therefore `hydrate_scope`, `Reset`, `Disabled`, and `actions::set_scroll_top` NEVER call `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` directly — they set `pending_scroll_wake_cancel.set(true)` and the flag is flushed on real `tx` only in `after_stream` (`scroll::drain` step 1 for mode-on; `after_stream` mode-off step 1 and scope-skip step 2 for early returns). `focus`'s `SESSION_FOCUS_WAKE_KEY` `tx.cancel_wake` stays where it is because `poll_host_steps` already calls it today — do not refactor focus wake behavior.

**`after_stream` new public function (placed next to `poll`, before `prepare`):**
Follow `07-UI-SPEC.md:314-320` exact order (note authoritative order here is `flush_loads` → `sync_spelling` → `scroll::drain` per `07-CONTEXT.md:36` & `UI-SPEC:317-319`, NOT the future-phase order in `ARCHITECTURE.md:851`):
1. `if !host.registry_enabled() { if host.registry().pending_scroll_wake_cancel.replace(false) { tx.cancel_wake(scroll::SCROLL_RESTORE_WAKE_KEY); } return false; }` — zero `registry_mut()`, zero storage, zero inbox consumption.
2. `let scope = host.active_scope();` read-only consistency check `host.registry().scopes.get(&scope).is_some_and(|ss| ss.phase.document().is_some())`; if false → same `pending_scroll_wake_cancel.replace(false)` flush then `return false`. Never call `ensure_scope_exists`.
3. `let mut changed = crate::sessions::flush_loads(host);`
4. `let server = host.active_server(); changed |= actions::sync_spelling(host, &scope, &server);` (`sync_spelling` is already `pub(crate)` at `actions.rs:266`, signature `(host, &ServerScope, &ServerKey)`).
5. `changed |= scroll::drain(host, now, tx); changed`
Do **not** add empty placeholder calls to future Phase 8–10 modules (`availability`/`waterline`/`add_open`) (`UI-SPEC:319`). `scroll::drain` is called **only** here, never from `poll`/`poll_host_steps`/`prepare`.

**`prepare` stays unchanged (`lib.rs:453-461`):**
```rust
/// Runs the hydration/persist poll with an empty transaction, for startup/setup hooks where no
/// frame transaction exists yet. Focus restoration is intentionally left to `poll`: stepping it
/// on a throwaway `Tx` would read `focused() == None` and drop its focus/wake/cancel effects after
/// mutating real state, stranding `PendingRestore` wakes or clobbering `Tracking`.
pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64) -> bool {
    let _ = now;
    let mut tx = Tx::default();
    poll_host_steps(host, &mut tx)
}
```
Because `flush_loads`, `sync_spelling`, `scroll::drain`, and `focus::poll_focus_restore` are all outside `poll_host_steps`, nothing `tx`-effectful is dropped on `Tx::default()` (`UI-SPEC:321-323`).

**`hydrate_scope` scroll `Reset` wiring (`lib.rs:93-172`)** — preserve storage read/write structure and `!persists` early return (`:67-77`), and preserve `BootedDirty → Ready` promotion (`:93-114`) which calls `scope_state.sync_scroll()` and returns early WITHOUT scroll `Reset` (`UI-SPEC:292`). For the two branches that used to reset scroll (`0 | 1` Ready branch `:115-146` and `boot && phase_tag == 0` Boot branch `:150-172`), replace the six `Cell` assignments (`:132-143` / `:164-170`) with:
- Read `let prev_obs = scope_state.scroll.borrow().observed;` (statement ends borrow immediately), compute `observed_arg = if rendered && prev_obs > 0.0 { prev_obs } else { 0.0 }` (using `let rendered = state.rendered(scope);` already computed at `lib.rs:122` / `:158`), `target_arg = doc.scroll_top()`.
- After assigning `scope_state.phase = Phase::Ready(doc)` / `Phase::Booted(doc)` (drop any borrow of `doc` first since `doc` moved into `phase` — read `target_arg` BEFORE moving `doc`!), run `let fx = scroll_step(&mut scope_state.scroll.borrow_mut(), ScrollEvent::Reset { target: target_arg, observed: observed_arg });` in a short scope; if `fx.iter().any(|e| matches!(e, ScrollEffect::CancelWake))` → `state.pending_scroll_wake_cancel.set(true)`.
- If `rendered` is `true`, push `(scope.clone(), scope_state.generation, ScrollInput::Rendered)` into `scroll_inbox` (via `state.push_scroll_input(...)` or `try_borrow_mut` — note `state` here is `&mut State` from `registry_mut()`, and pushing into interior `RefCell` queue inside an already-needed hydration `registry_mut()` block is fine, or push after block via `host.registry().push_scroll_input(...)` so `view` is guaranteed to see it) so next `after_stream` sees `Rendered` after `flush_loads` (`UI-SPEC:292`).
- Keep `BootedDirty` promotion's block-scoped `registry_mut()` + outside `storage_write_json` (`lib.rs:95-113`):
```rust
            2 => {
                // Early boot-packet edits win; promote and write once now that storage is ready.
                let value = {
                    let state = host.registry_mut();
                    let Some(scope_state) = state.scopes.get_mut(scope) else {
                        return false;
                    };
                    scope_state.sync_scroll();
                    let value = match &scope_state.phase {
                        Phase::BootedDirty(doc) => doc.to_json(),
                        _ => return false,
                    };
                    let current = match &scope_state.phase {
                        Phase::BootedDirty(doc) => doc.clone(),
                        _ => unreachable!(),
                    };
                    scope_state.phase = Phase::Ready(current);
                    value
                };
                host.storage_write_json(STORAGE_NAMESPACE, &key, &value);
                return true;
            }
```
(Keep promotion logic unchanged apart from `sync_scroll()` now reading `RefCell`; new `scroll.rs` code must not add new `unreachable!()`/`unwrap()`/`expect()` per `UI-SPEC:204`.)

**Inbox drain statement pattern — release `RefMut` immediately** (`lib.rs:264-268`):
```rust
fn drain_picked(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) -> bool {
    let picked: Vec<(u64, Option<String>)> = host.registry().picked.borrow_mut().drain(..).collect();
    if picked.is_empty() {
        return false;
    }
```
Use the same single-statement `let drained: Vec<(ServerScope, u64, ScrollInput)> = { let mut q = host.registry().scroll_inbox.borrow_mut(); q.drain(..).collect() };` in `scroll::drain` (`UI-SPEC:286`).

**`close_stale_dialog` and `clear_disabled_state` via `DialogState` helpers** — current code (`lib.rs:294-304` and `:309-358`):
```rust
fn close_stale_dialog(host: &mut dyn WorkspaceRegistryHost, active_scope: &ServerScope) -> bool {
    let stale = matches!(
        &host.registry().dialog,
        DialogState::Rename { scope, .. } | DialogState::Remove { scope, .. } if scope != active_scope
    );
    if !stale {
        return false;
    }
    close_dialog_without_focus(host);
    true
}
```
and (`lib.rs:311-314,331-340`):
```rust
    if !matches!(host.registry().dialog, DialogState::Closed) {
        close_dialog_without_focus(host);
        changed = true;
    }
```
```rust
    let has_picked = !state.picked.borrow().is_empty();
    if has_picked {
        state.picked.borrow_mut().clear();
        changed = true;
    }
    let has_scroll = state.scroll_sink.borrow().is_some();
    if has_scroll {
        state.scroll_sink.borrow_mut().take();
        changed = true;
    }
```
Note `lib.rs:331-335` is also the in-repo **lift `RefCell` `borrow()` out of `if` condition before `borrow_mut()`** pattern — copy this pattern for `scroll_inbox` and `scroll` borrows.
Replacement per `UI-SPEC:365-370`:
- `close_stale_dialog`: `let stale = host.registry().dialog.scope().is_some_and(|scope| scope != active_scope); if !stale { return false; } close_dialog_without_focus(host); true` (`dialog.scope()` returns `None` for `Closed` → zero `registry_mut()`).
- `clear_disabled_state`: `if host.registry().dialog.is_open() { close_dialog_without_focus(host); changed = true; }` (never restores focus). Replace `scroll_sink` block with `scroll_inbox` non-empty check + `.borrow_mut().clear()` (lift `is_empty` check into a `let` first as at `:331`), feed `ScrollEvent::Disabled` to scroll machines and set `pending_scroll_wake_cancel.set(true)` (plus on real-`tx` mode-off path ensure one `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` or rely on `pending_scroll_wake_cancel` flushed by `after_stream` mode-off step 1 — prefer the flag so `prepare` cannot double-cancel or drop cancel; note `clear_disabled_state` already receives real `tx` in `poll` mode-off branch, and `UI-SPEC:370` allows setting `pending_scroll_wake_cancel` and flushing once — do both safely by setting flag and letting `after_stream` flush once per frame so there is zero double-cancel). Keep `state.clear_rendered()`, menu/drag/picks/`focus_restore`/`sessions` cleanup and `SESSION_FOCUS_WAKE_KEY` cancel (`:341-356`) intact. Never clear `ScopeState.phase` docs or write storage here.

---

### 4. `packages/desktop/features/workspace-registry/src/view.rs` (MOD — component, render-pure scroll observation push)

**Primary Analog:** `view.rs` itself (`scroll_sink.try_borrow_mut()` callback `:148-163` and `rects.try_borrow_mut()` `.on_layout_tx` callback `:335-342`).

**Non-mutating render & callback `try_borrow_mut` pattern** — current code at `view.rs:50-56` and `:141-166`:
```rust
pub fn sidebar<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El {
    let scope = s.active_scope();
    let server = s.active_server();
    let platform = s.host_platform();
    let generation = s.registry().scope_generation(&scope).unwrap_or(0);
    s.registry().note_rendered(&scope);
    let doc = s
        .registry()
        .get(&scope)
        .cloned()
        .unwrap_or_else(WorkspaceRegistry::default);
```
```rust
    let scroll = s
        .registry()
        .scopes
        .get(&scope)
        .map(|state| Rc::clone(&state.scroll))
        .unwrap_or_else(|| Rc::new(ScrollState::default()));
    let scroll_scope = scope.clone();
    let scroll_sink = Rc::clone(&s.registry().scroll_sink);
    let observed = Rc::clone(&scroll);
    let viewport = col()
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .on_scroll_offset(move |at: ScrollPos| {
            let offset = f64::from(at.offset[1]);
            if offset.is_finite() && offset >= 0.0 {
                observed.observed.set(offset);
            }
            if let Ok(mut sink) = scroll_sink.try_borrow_mut() {
                *sink = Some((scroll_scope.clone(), offset));
            }
        });
    let scroller = opencode_ui::scroller::scroller(scroll_key(&scope))
        .build::<H>(p, viewport, content)
        .grow(1.0);
```
Existing `.on_layout_tx` non-panicking `try_borrow_mut` callback pattern (`view.rs:335-342`):
```rust
        .on_layout_tx(move |s: &mut H, rect: [f32; 4], tx: &mut Tx| {
            if rect.iter().all(|value| value.is_finite())
                && let Ok(mut rects) = s.registry().rects.try_borrow_mut()
            {
                rects.insert(layout_key.clone(), rect);
            }
            tx.live_only();
        })
```
**Critical closure signature fact:** `on_scroll_offset` at `view.rs:155` is `move |at: ScrollPos| ...` — it receives **only `ScrollPos`**, NOT `s: &H` and NOT `tx: &mut Tx` (`ScrollPos` is imported at `view.rs:13`, has `offset: [f32; 2]`, `max: [f32; 2]`, `source: ScrollSource` — `at.source` is `Copy`). Therefore `on_scroll_offset` cannot call `s.registry().push_scroll_input(...)`; it MUST capture the `Rc` of `scroll_inbox` cloned before building `viewport` (just as current code captures `Rc::clone(&s.registry().scroll_sink)` at `:148`) plus `scope` clone and `generation` (already at `:54`).

**Required minimal `view.rs` edits (`07-UI-SPEC.md:195-198,542`):**
- Remove `use crate::state::{..., ScrollState, ...}`'s `ScrollState` import at `view.rs:21` (keep `DragEffect, DragEvent, DragState, drag_step`); import `crate::scroll::ScrollInput` (or `crate::ScrollInput`).
- Replace `s.registry().note_rendered(&scope);` (`:55`) with `s.registry().push_scroll_input(scope.clone(), generation, ScrollInput::Rendered);` (non-blocking `try_borrow_mut` inside `push_scroll_input`, never `registry_mut()`, never machine `borrow_mut()` during render).
- Delete the `scroll` / `Rc::clone(&state.scroll)` block (`:141-146`) and `let observed = Rc::clone(&scroll);` (`:149`).
- Replace `scroll_sink` capture (`:148`) with `let scroll_inbox = Rc::clone(&s.registry().scroll_inbox);` and `let scroll_generation = generation;` (plus `scroll_scope = scope.clone()` as today).
- In `on_scroll_offset`: read `let offset = f64::from(at.offset[1]);` — if `!offset.is_finite() || offset < 0.0` return early (ignore invalid observation per `UI-SPEC:197`); read `let max = f64::from(at.max[1]);` and `let source = at.source;`; push via `if let Ok(mut q) = scroll_inbox.try_borrow_mut() { q.push((scroll_scope.clone(), scroll_generation, ScrollInput::Observed { offset, max, source })); }`. Do not capture `ScopeState.scroll`, do not write any `Cell` or `observed`, do not call `tx`/`registry_mut()` inside the closure.
- Leave `scroller` construction (`:164-166`), all row markup (`:69-139`, `workspace_row`, `empty_state`, `add_folder_row`), tokens, `.cursor` (zero), `focus_order`, `on_row_key`, and drag handlers byte-identical. `view.rs` net change is ~0 to slightly negative (551 baseline, budget `<= 760`).

---

### 5. `packages/desktop/features/workspace-registry/src/actions.rs` (MOD — candidate-clone `apply_change`/`register_in`, `SetSaved`, dialog helpers, `pub(crate)`)

**Primary Analogs:**
- `packages/desktop/features/workspace-registry/src/sessions.rs:326-359` — read-only `needs_work` computed from `host.registry()` (and interior `RefCell`), early `return false` when `!needs_work`, then `if needs_work { let state = host.registry_mut(); ... }`.
- `packages/desktop/features/workspace-registry/src/focus.rs:406-422` — clone `before`, compute `next` off-slot, compare `next != before` before calling `host.registry_mut()`.
- `packages/desktop/features/workspace-registry/src/actions.rs` itself — existing `Phase`/`persists()` write matrix (`:117-130`, `:211-228`), `ensure_scope_exists` (`:65-79`), `reject_until_hydrated` (`:177-182`), focus return (`:535-539`).

**Read-only `needs_work` before `registry_mut()` pattern** (`sessions.rs:326-359` — copy this control-flow skeleton for candidate-first `apply_change`/`register_in`):
```rust
    let needs_work = {
        let Some(scope_state) = host.registry().scopes.get(&scope) else {
            return false;
        };
        let store = scope_state.sessions.borrow();
        store.server.as_ref() != Some(&server)
            || matches!(store.reload, ReloadState::Pending)
            || store.entries.keys().any(|key| !visible_set.contains(key))
```
```rust
    let mut changed = false;
    if needs_work {
        let state = host.registry_mut();
        let Some(scope_state) = state.scopes.get_mut(&scope) else {
            return false;
        };
```
And `focus.rs:406-422` (`if next != before` gate before `registry_mut()`):
```rust
    let mut next = before.clone();
    let effect = session_focus_step(
        &mut next,
        SessionFocusEvent::Poll { frame, tracked_present },
    );
    let wrote = if next != before {
        match host.registry_mut().scopes.get_mut(&scope) {
            Some(scope_state) => {
                scope_state.focus_restore = next;
                true
            }
            None => false,
        }
    } else {
        false
    };
```
(`focus.rs` writes `focus_restore` directly on `ScopeState` via `registry_mut()`; for `scroll.rs` machine state we use `RefCell` instead so `focus.rs`'s `registry_mut()` writeback is NOT copied to `scroll.rs` — it IS the right shape to copy for candidate-vs-committed gating.)

**Current `apply_change` (`actions.rs:184-230`) and `register_in` (`:89-136`) — what changes:**
Current `apply_change` mutates the real doc inside `registry_mut()` before knowing `changed`:
```rust
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(scope) else {
        return false;
    };
    scope_state.sync_scroll();
    let changed = match scope_state.phase.document_mut() {
        Some(doc) => change(doc, platform),
        None => false,
    };
    if !changed {
        return false;
    }
    let write = if persists {
        match &mut scope_state.phase {
            Phase::Booted(doc) => {
                let current = doc.clone();
                scope_state.phase = Phase::BootedDirty(current);
                None
            }
            Phase::BootedDirty(_) => None,
            Phase::Ready(doc) => Some(current.to_json()),
            Phase::Waiting => None,
        }
    } else {
        None
    };
    if let Some(value) = write {
        let key = storage_key(scope);
        host.storage_write_json(STORAGE_NAMESPACE, &key, &value);
    }
    true
```
Note: `WorkspaceRegistry` derives `Clone` (`model.rs:67`: `#[derive(Clone, Debug, PartialEq)] pub struct WorkspaceRegistry`) and `set_scroll_top` returns `bool` (`model.rs:378-385`: returns `false` when `self.scroll_top == sanitize_scroll(value)`).

**Target candidate-clone `apply_change` sequence** (exact per `07-UI-SPEC.md:397-410`):
1. Keep `:189-198` unchanged: `registry_enabled()` early false; `persists`, `platform`, `ensure_scope_exists(host, scope)`; `if persists && host.registry().get(scope).is_none() { reject_until_hydrated(host); return false; }` (keeps `notReady` toast ONLY for explicit user actions — scroll `Persist` never calls `apply_change` so it never toasts).
2. Build candidate **outside** `registry_mut()` using read-only `host.registry()`:
   - Clone `doc`: `let mut candidate = match host.registry().get(scope) { Some(doc) => doc.clone(), None => return false };` (uses `State::get`, `state.rs:318`).
   - Read `machine_saved` from `scope_state.scroll` `RefCell` in a short scope (`let machine_saved = { let b = ss.scroll.borrow(); b.saved };` — handle `scopes.get(scope)` `None` → `return false`) and fold into candidate BEFORE `change`: `candidate.set_scroll_top(machine_saved);` (**never** `sync_scroll()` on the real `ScopeState` before `change`, and never `sync_scroll()` after `change` which would overwrite `set_scroll_top`'s new value — `UI-SPEC:408,411`).
   - `let changed = change(&mut candidate, platform);` — closure signature `impl FnOnce(&mut WorkspaceRegistry, HostPlatform) -> bool` stays identical (all 7 existing call sites compile unchanged).
3. `if !changed { return false; }` — **zero `registry_mut()`, zero slot version bump, zero `to_json()`, zero `storage_write_json`, real `ScopeState`/`spelling_checked`/`spelling_stamp` untouched** (the candidate pre-fold is discarded on early return — `UI-SPEC:402`).
4. Single scoped commit block on `changed == true` (borrow-scoped `let ... = { let state = host.registry_mut(); ... };` — do NOT call `host.storage_write_json` while holding the block's `registry_mut` borrow; `lib.rs:95-112` shows the block + outside write shape):
   - Re-check `host.registry_enabled()`, `state.scopes.get_mut(scope)` `Some`, and `phase.document().is_some()` — if any fails, return `false` (`commit_ok = false`) without `to_json`/write (for `Phase::Waiting` restore `Phase::Waiting`).
   - Commit `candidate` into `phase` by matching the previous variant tag cleanly without `unreachable!()` (e.g. `let prev = std::mem::replace(&mut scope_state.phase, Phase::Waiting); match prev { Phase::Booted(_) => { if persists { scope_state.phase = Phase::BootedDirty(candidate); (true, None) } else { scope_state.phase = Phase::Booted(candidate); (true, None) } }, Phase::BootedDirty(_) => { scope_state.phase = Phase::BootedDirty(candidate); (true, None) }, Phase::Ready(_) => { let value = if persists { Some(candidate.to_json()) } else { None }; scope_state.phase = Phase::Ready(candidate); (true, value) }, Phase::Waiting => { scope_state.phase = Phase::Waiting; (false, None) } }`) → yields `(commit_ok, write: Option<Value>)`. Preserves exact `!persists()` in-memory variant parity (`Booted` stays `Booted`, `BootedDirty` stays `BootedDirty`, `Ready` stays `Ready` with `write = None` — `UI-SPEC:404-406`).
5. Outside block: `if commit_ok && let Some(value) = write { host.storage_write_json(STORAGE_NAMESPACE, &storage_key(scope), &value); } commit_ok` (uses existing `let`-chain style, `storage_write_json` returns `()` — do not wrap in `try`/`Ok`).
6. Visibility: change `fn apply_change` (`:184`) to `pub(crate) fn apply_change`. `lib.rs:22` has `mod actions;` and `lib.rs:25` `pub use actions::*;` — glob re-export only exports `pub` items, so `pub(crate)` fns do **not** leak outside the feature crate, while sibling modules inside the feature crate (`scroll.rs`, later `maintenance.rs`) can call `crate::actions::apply_change` even with private `mod actions;` (`UI-SPEC:396`).

**`register_in` (`actions.rs:89-136`):**
- Keep `fn register_in` **private** (do NOT make `pub(crate)` — `UI-SPEC:396` explicitly says `register_in` stays private `fn`).
- Same candidate-clone flow: run guards (`:94-104`), clone `candidate` from `host.registry().get(scope)` + pre-fold `machine_saved` via `candidate.set_scroll_top(machine_saved)`, run `let result = candidate.register(directory, platform, now);`, `if !result.changed { return result; }`, then the same single `registry_mut()` `Phase`/`persists()` commit matrix + outside `storage_write_json`, returning original `result` (`RegisterResult` unchanged).

**`set_scroll_top` (`actions.rs:39-50`) — route machine sync through `SetSaved` via `scroll_step`:**
Current code:
```rust
pub fn set_scroll_top(host: &mut dyn WorkspaceRegistryHost, value: f64) -> bool {
    if !host.registry_enabled() {
        return false;
    }
    let scope = host.active_scope();
    let changed = apply_change(host, &scope, |doc, _| doc.set_scroll_top(value));
    if changed && let Some(scope_state) = host.registry().scopes.get(&scope) {
        let saved = scope_state.phase.document().map_or(0.0, WorkspaceRegistry::scroll_top);
        scope_state.scroll.saved.set(saved);
    }
    changed
}
```
Per `07-UI-SPEC.md:279`: keep `pub fn set_scroll_top(host: &mut dyn WorkspaceRegistryHost, value: f64) -> bool` signature; `apply_change` updates in-memory doc (and persists when `persists()`), so Story `'s'` still yields `changed: true`, `scrollTop: 17.0` on variant 1 (`12 + 5` from `workspace_registry.rs:151-161,244`). Replace `scope_state.scroll.saved.set(saved)` with `let fx = scroll_step(&mut scope_state.scroll.borrow_mut(), ScrollEvent::SetSaved { offset: saved });` (in its own scoped block / `let` so `RefMut` drops before touching `pending_scroll_wake_cancel` on `state`) and if `fx` contains `ScrollEffect::CancelWake` → `host.registry().pending_scroll_wake_cancel.set(true)` (never call `tx` here — `set_scroll_top` has no `tx` parameter).

**Visibility changes on `add_folder_in` and `is_current`:**
- `actions.rs:234` `fn add_folder_in(` → `pub(crate) fn add_folder_in(` (body unchanged — delegates to `apply_change`, then `sessions::expanded_changed` only on `changed`).
- `actions.rs:260` `fn is_current(` → `pub(crate) fn is_current(` (body unchanged — `host.registry_enabled() && host.active_scope() == *scope && host.registry().scope_generation(scope).is_some_and(|current| current == generation)`).

**Dialog close consumers — `DialogState` helpers ONLY** — current `clear_dialog_state` / `close_dialog_without_focus` / `cancel_dialog` (`actions.rs:469-540`):
```rust
fn clear_dialog_state(host: &mut dyn WorkspaceRegistryHost) {
    let state = host.registry_mut();
    if let DialogState::Rename { editor, .. } = &mut state.dialog {
        editor.focused = false;
    }
    state.dialog = DialogState::Closed;
}

/// Closes the dialog overlay and clears uncommitted dialog state without restoring focus to any
/// key. Used for stale/scope-invalid closes and for mode-off cleanup where old-scope targets must
/// never be focused.
pub(crate) fn close_dialog_without_focus(host: &mut dyn WorkspaceRegistryHost) {
    let was_rename = matches!(&host.registry().dialog, DialogState::Rename { .. });
    let was_remove = matches!(&host.registry().dialog, DialogState::Remove { .. });
    if !was_rename && !was_remove {
        return;
    }
    clear_dialog_state(host);
    if was_rename {
        host.on_overlay_closed(RENAME_OVERLAY_ID);
    }
    if was_remove {
        host.on_overlay_closed(REMOVE_OVERLAY_ID);
    }
}
```
(`cancel_dialog` current body is at `actions.rs:495-540` — clones `dialog`, matches `Rename`/`Remove` into `(was_rename, was_remove, target)` tuple of duplicated `is_current` blocks, then `clear_dialog_state`, two `if was_*` `on_overlay_closed`, and `if let Some(target) = target && tx.focused() != Some(target.as_str()) { tx.return_focus(target, tx.focus_visible()); }` at `:535-539`.)

Target per `07-UI-SPEC.md:351-364` (compact — saves ~25 lines in `actions.rs`, offsetting candidate-clone growth against the `734` baseline / `<=760` target):
- `clear_dialog_state`: single `host.registry_mut()` block: `if let Some(edit) = state.rename_edit_mut() { edit.focused = false; } state.dialog = DialogState::Closed;` (uses `State::rename_edit_mut` which delegates to `DialogState::rename_edit_mut`; keep `if let Some(...)` binding on the returned `Option<&mut TextEdit>`, NOT `if let DialogState::...`).
- `close_dialog_without_focus`:
  ```rust
  let Some(overlay_id) = host.registry().dialog.overlay_id() else { return; };
  clear_dialog_state(host);
  host.on_overlay_closed(overlay_id);
  ```
  (`Closed` → `None` → early return with zero `registry_mut()`; closes exactly one overlay; never touches `return_focus` or `tx`.)
- `cancel_dialog`:
  ```rust
  let dialog = host.registry().dialog.clone();
  let Some(overlay_id) = dialog.overlay_id() else { return; };
  let target = match (dialog.scope(), dialog.generation()) {
      Some((scope, generation)) if is_current(host, scope, generation) => dialog.return_focus(),
      _ => None,
  };
  clear_dialog_state(host);
  host.on_overlay_closed(overlay_id);
  if let Some(target) = target
      && tx.focused() != Some(target.as_str())
  {
      tx.return_focus(target, tx.focus_visible());
  }
  ```
  (Keep `actions.rs:535-539` `let`-chain + `tx.return_focus(target, tx.focus_visible())` verbatim — `focus_visible()` not bare `true`.)
- Keep `RENAME_OVERLAY_ID`/`REMOVE_OVERLAY_ID` imports if still used elsewhere in `actions.rs` (`open_rename_dialog:442` and `open_remove_dialog:466` use them — yes, keep `use crate::{REGISTRY_MENU_TAG_PREFIX, REMOVE_OVERLAY_ID, RENAME_OVERLAY_ID};` at `:12` untouched!).
- **Leave `submit_rename` (`actions.rs:542-570`) and `confirm_remove` (`actions.rs:572-621`) variant destructuring and focus fallback logic byte-untouched** (`UI-SPEC:381-384,617`): they need `directory`/`original`/`title` fields and `confirm_remove`'s explicit surviving-header / `"registry-add-folder-empty"` focus placement (`:599-620`). Code audit for "no `if let DialogState::` / `matches!(... DialogState::`" applies ONLY to `clear_dialog_state`, `close_dialog_without_focus`, `cancel_dialog`, `close_stale_dialog`, `clear_disabled_state` — scope `rg` to those function bodies, and note `focus.rs` also keeps its own `matches!(..., DialogState::Closed)` (`focus.rs:337,437`) untouched (`focus.rs` zero-diff).
- Remove `Phase, ScopeState` unused imports if no longer referenced in `actions.rs` after edits? Check: `ensure_scope_exists` (`:65-79`) still uses `Phase` and `ScopeState::new`, so `Phase, ScopeState` at `actions.rs:11` remain used — run `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` to confirm zero unused-import warnings (zero `#[allow(dead_code)]` / `#[allow(unused_imports)]`).

---

### 6. `packages/desktop/apps/desktop/src/workspace/registry.rs` (MOD — adapter `Feature::register` adding `after_stream`)

**Primary Analogs:**
- `packages/desktop/apps/desktop/src/session/timeline/find.rs:332-334` (`Feature::register` scheduling on `DERIVE_TIMELINE` with builder chaining)
- `packages/desktop/apps/desktop/src/kernel.rs:514-524,541-543` (`jobs.poll`, `tick.stream`, and `.after_all(...)` examples)
- `packages/desktop/crates/opencode-kernel/src/scheduler/types.rs:44,106-120` (`SystemFn` type and `Scheduled::after_all` signature)
- `packages/desktop/crates/opencode-kernel/src/scheduler/resolve.rs:90-105` (cross-stage dependency legality rule)

**Existing `RegistryFeature::register` tail (`workspace/registry.rs:557-565` — keep lines 557-564 byte-identical and append `after_stream` right after `:564` inside `register`):**
```rust
        builder.add_setup("workspace_registry.prepare", |s, _waker| {
            sync(s);
        });
        builder.schedule(
            crate::tick::stage::INGEST_HYDRATE,
            "workspace_registry.poll",
            |s, now, tx| opencode_feature_workspace_registry::poll(s, now, tx),
        );
    }
}
```
Also keep `sync(s)` (`:47-50`) unchanged (already uses `let now = s.clock(); let _ = opencode_feature_workspace_registry::prepare(s, now);`) and overlay registrations (`:526-556`, `.with_is_open`, `ACTION_DIALOG`, `.above(RENAME_OVERLAY_ID)`, `.with_dismiss(... cancel_dialog)`) unchanged.

**`Feature::register` `DERIVE_TIMELINE` schedule with chained dependency — analog from `find.rs:332-334` and `narrow.rs:739-741`:**
`packages/desktop/apps/desktop/src/session/timeline/find.rs:332-334`:
```rust
        builder
            .schedule(crate::tick::stage::DERIVE_TIMELINE, "find.poll", |s, _, tx| split::poll_find(s, tx))
            .after("timeline.projection");
```
`packages/desktop/apps/desktop/src/shell/narrow.rs:739-741` (non-capturing `|s, now, tx|` closure forwarding `now` and `tx` to feature `poll(host, now, tx)` — exact signature analog for `after_stream`):
```rust
        builder
            .schedule(crate::tick::stage::REACT_SHELL, "narrow.poll", |s, now, tx| poll(s, now, tx))
            .after("layout_state.poll");
```

**`.after_all` examples and target system definitions (`kernel.rs`):**
`kernel.rs:514-524` (`jobs.poll` at `INGEST_PAGES` with `.after_all`, `tick.stream` at `INGEST_STREAM`):
```rust
    b.schedule(stage::INGEST_PAGES, "jobs.poll", |s, _, tx| crate::shell::navigation::list::poll_jobs(s, tx))
        .after_all(if cfg!(target_arch = "wasm32") {
            &["context_window.poll", "inbox.outbox"]
        } else {
            &["context_window.poll", "inbox.outbox", "open_in.poll"]
        })
        .per_server(|s, _, tx| { s.poll_server_jobs(tx); false });

    b.schedule(stage::INGEST_STREAM, "tick.stream", |s, now, tx| {
        crate::shell::navigation::list::animate_moves(s, tx, |s, tx| crate::tick::poll_stream(s, now, tx))
    })
```
`kernel.rs:541-543` (`session_viewed.poll` `.after_all(&["tick.stream", ...])` — literal array of string names):
```rust
    b.schedule(stage::INGEST_STREAM, "session_viewed.poll", |s, _, tx| crate::shell::navigation::list::poll_viewed(s, tx))
        .after_all(&["tick.stream", "tick.submit"])
        .per_server(|s, _, tx| { crate::session_viewed::poll_retries(s, tx); false });
```

**Exact block to append after `workspace/registry.rs:564`:**
```rust
        builder
            .schedule(
                crate::tick::stage::DERIVE_TIMELINE,
                "workspace_registry.after_stream",
                |s, now, tx| opencode_feature_workspace_registry::after_stream(s, now, tx),
            )
            .after_all(&["tick.stream", "jobs.poll"]);
```
(~7 lines; adapter grows from 566 to ~573 lines, well under `<= 760`.)

**Why `.after_all(&["tick.stream", "jobs.poll"])` cannot panic — verified kernel contracts:**
- `SystemFn<S>` is `fn(&mut S, f64, &mut rune::Tx) -> bool` (`packages/desktop/crates/opencode-kernel/src/scheduler/types.rs:44`), matching `after_stream(&mut dyn WorkspaceRegistryHost, f64, &mut Tx) -> bool` via non-capturing closure `|s, now, tx| ...` (where `s: &mut App` coerces to `&mut dyn WorkspaceRegistryHost` because `impl WorkspaceRegistryHost for App` exists at `workspace/registry.rs:271` — identical to `poll` at `:563`). `Scheduled::after_all(self, deps: &[&'static str]) -> Self` is defined at `types.rs:117`.
- Stage ordering (`packages/desktop/apps/desktop/src/tick.rs:30-46,64-70`): `INGEST_PAGES` (`:40`, `Phase::Ingest`) and `INGEST_STREAM` (`:42`, `Phase::Ingest`) both precede `DERIVE_TIMELINE` (`:46`, `Phase::Derive`) in `stage::ALL` (`:65-70`).
- Resolver rule (`packages/desktop/crates/opencode-kernel/src/scheduler/resolve.rs:90-105`):
  ```rust
            if ranks[dep_idx] > ranks[idx] {
                let target = &pending[dep_idx];
                panic!(
                    "scheduler: system '{}' ({:?}/{}) cannot run after '{}' in later stage ({:?}/{})",
  ```
  and `resolve.rs:102-105`:
  ```rust
            if ranks[dep_idx] == ranks[idx] && seen_deps.insert(dep) {
                outgoing[dep_idx].push(idx);
                in_degree[idx] += 1;
            }
  ```
  Because `tick.stream` and `jobs.poll` have strictly smaller `ranks` (`INGEST` < `DERIVE`), `ranks[dep_idx] > ranks[idx]` is false (no panic) and they already run before `DERIVE_TIMELINE` by stage rank (no intra-stage Kahn edge needed).
- **Forbidden reverse edge:** never add `.after("workspace_registry.after_stream")` or `.after_all(... "workspace_registry.after_stream" ...)` to any `INGEST_*` system (`tabs.navigation` at `INGEST_HYDRATE` etc.) — that would put `ranks[dep_idx] > ranks[idx]` and panic `KernelBuilder` resolve.
- `tick-cadence` skip flags: unlisted `"workspace_registry.after_stream"` falls back to flags `0` (`features/tick-cadence/src/skip_flags.rs:212`), so it is never skipped on Quiet/Drag; do **not** edit `features/tick-cadence` or `tick.rs` or `kernel.rs`.

---

### 7. `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (MOD — append-only Story root wiring, `<= 720` lines hard budget)

**Primary Analog:** `workspace_registry.rs` itself (variant 6 append points and Story chrome conventions).
**Module path analog:** `packages/desktop/apps/desktop/src/shell/panels.rs:3` (`mod dispatch;` inside non-`mod.rs` `shell/panels.rs` resolving to `shell/panels/dispatch.rs`).

**Current `VARIANTS` (`workspace_registry.rs:17-25` — existing 7 lines stay byte-identical):**
```rust
const VARIANTS: &[(&str, usize)] = &[
    ("Empty", 0),
    ("Lifecycle", 1),
    ("Damaged document", 2),
    ("No-op guard", 3),
    ("Sorting, fold and scroll", 4),
    ("Path boundaries", 5),
    ("Status & time", 6),
];
```
- Add `mod v11;` right after the `use` block (`:15`) and before `const VARIANTS` (`:17`) — `UI-SPEC:435` locks this placement so every `VARIANTS` line keeps its position/text.
- Append `    ("Scroll restore & retry", 7),` right after `    ("Status & time", 6),` (`:24`).

**`mod v11;` resolves to `workspace_registry/v11.rs` without `#[path]` or `mod.rs` edits — verified analogs:**
`packages/desktop/apps/desktop/src/shell/panels.rs:3` (non-`mod.rs` parent file declaring child module that lives at `shell/panels/dispatch.rs`):
```rust
mod dispatch;
```
Same pattern in `packages/desktop/apps/desktop/src/shell/narrow.rs:14` (`mod split;` → `shell/narrow/split.rs`, which itself declares `mod wake;` at `shell/narrow/split.rs:15` → `shell/narrow/split/wake.rs`).
Therefore plain `mod v11;` in `stories/shell/workspace_registry.rs` resolves to `stories/shell/workspace_registry/v11.rs` under Rust 2018 module rules. Do **not** use `#[path = ...]` (used redundantly by `stories/timeline/tool_group.rs:13`), and do **not** edit `stories/shell/mod.rs` or `stories/order.rs` (forbidden surfaces; `stories/shell/mod.rs` already declares `workspace_registry`).

**Current `thread_local!` + `reset` clearing pattern (`workspace_registry.rs:27-36,214-218`):**
```rust
thread_local! {
    /// The last model operation label and `changed` result this story observed, cleared on reset.
    static LAST_OPERATION: std::cell::Cell<Option<(&'static str, bool)>> =
        const { std::cell::Cell::new(None) };
    /// Story-only transition fixture: 0 working, 1 unread after finish, 2 idle after read-clear.
    static STATUS_STAGE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    /// Variant-6 feature `session_event` trace: root Created, child Created, root Activity, child Activity.
    static ACTIVITY_DIRTY_TRACE: std::cell::Cell<Option<[bool; 4]>> =
        const { std::cell::Cell::new(None) };
}
```
```rust
fn reset(s: &mut App) {
    LAST_OPERATION.set(None);
    STATUS_STAGE.set(0);
    ACTIVITY_DIRTY_TRACE.set(None);
    s.settings.new_navigation.mode = crate::settings::new_navigation::NavMode::Registry;
```
- Add `    v11::reset(s);` immediately after `    ACTIVITY_DIRTY_TRACE.set(None);` (`:217`). `v11::reset` must touch ONLY `v11`'s own `thread_local!` statics — never `App`, slots, `install`, `set_scroll_top`, or `tx` (`UI-SPEC:448,463`) — so `variant != 7` resets stay byte-identical in behavior.

**Current `KEYS` tail (`workspace_registry.rs:170-179` — all existing entries unchanged; append `'v'` after `'y'`):**
```rust
    Trigger::key('y', "Advance status transition (working -> unread -> idle)", |_, _| {
        let next = match STATUS_STAGE.get() {
            0 => 1,
            1 => 2,
            _ => 0,
        };
        STATUS_STAGE.set(next);
        LAST_OPERATION.set(None);
    }),
];
```
Append before `];`:
```rust
    Trigger::key('v', "Run scroll restore scenarios", |s, _| v11::advance(s)),
```
(`replay(|s, _| reset(s))` at `:44` stays element 0; `'v'` is unused — existing used set is `{r, a, d, x, t, b, g, u, n, f, h, m, q, o, e, s, c, l, y}`, `UI-SPEC:163`.)

**Current `reset` fixture `match` tail (`workspace_registry.rs:326-335` — add `7 =>` arm between `6` and `_`):**
```rust
        6 => json!({
            "version": "workspace-registry.v1",
            "entries": [
                { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                { "directory": beta, "title": "Beta", "order": 1, "createdAt": 20 },
            ],
            "expanded": { (alpha_key): true },
        }),
        _ => json!({ "version": "workspace-registry.v1", "entries": [], "scrollTop": 0 }),
    };
```
Insert `        7 => v11::fixture_value(s),` between `6 => ...` and `_ => ...`. Keep `install(s, scope, &value);` (`:337`) and `if *s.fixture_run.variant == 6 { ... }` (`:338-373`) unchanged.

**Current `view` tail (`workspace_registry.rs:520-540` — append `variant == 7` block before trailing `Evidence`):**
```rust
    if *s.fixture_run.variant == 6 {
        let [root_created, child_created, activity_root, activity_child] =
            ACTIVITY_DIRTY_TRACE.get().unwrap_or([false; 4]);
        root = root
            .child(status_time_observations(s, p))
            .child(
                text(format!("Relative time boundaries\n{}", time_boundaries(now)))
                    .color(p.faint),
            )
            .child(
                text(format!(
                    "Session event dirty trace\nroot created: {root_created}; child created: {child_created}; activity root (dirty owning root row): {activity_root}; activity child (not indexed): {activity_child}\nFeature session_event on an in-memory fixture (persists() == false); adapter root_of child-to-root mapping is covered separately by code audit and real-host observation."
                ))
                .color(p.faint),
            );
    }
    root.child(
        text("Evidence\nModel/Story evidence only — in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.")
            .color(p.faint),
    )
```
Insert between `}` (closing `variant == 6`) and `root.child(` (`:536`):
```rust
    if *s.fixture_run.variant == 7 {
        root = root.child(v11::panel(s, p));
    }
```
Reuse existing `let mut root` (`:491`) — do not shadow `root`. Keep root `col().key("workspace-registry-story").w(760.0).padding(20.0).gap(12.0).fill(p.bg_base)` (`:491-496`) and the final `Evidence` `text` (`:536-539`) byte-identical.

---

### 8. `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (NEW — Story variant 7 submodule, `<= 520` lines hard budget)

**Primary Analogs:**
- `packages/desktop/apps/desktop/src/shell/panels/dispatch.rs` — child module under sibling directory exposing only `pub(super)` functions to its parent module.
- `packages/desktop/apps/desktop/src/stories/timeline/command_count.rs` — `thread_local!` `Cell` declaration (`const { ... }`) and reset/advance pattern.
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` — `status_time_observations` (`:542-648`) for scenario rows, `Pal` tokens, and neutral English observation strings.

**Submodule `use` + `pub(super)` API surface** — analog from `packages/desktop/apps/desktop/src/shell/panels/dispatch.rs:4-13`:
```rust
use opencode_feature_panels::{
    ClosedTabInfo, PanelLauncherDesc, PanelRegistration, PanelSessionCtx, PanelTabDesc,
    PanelViewCtx, SessionPane,
};
use rune::{El, Tx};
use session_view::palette::Pal;

use crate::App;

pub(super) fn providers(app: &App) -> Vec<PanelRegistration> {
```
Also Story submodule analog `packages/desktop/apps/desktop/src/stories/timeline/tool_group/explored_stream.rs:7-16`:
```rust
use serde_json::json;

use crate::App;

const MSG_ID: &str = "msg_fold_a0";
...
pub(super) fn scene(s: &mut App) {
```
For `v11.rs` (child of `workspace_registry` module → `pub(super)` is visible to `workspace_registry.rs` and to nothing else):
- Exact four `pub(super)` functions (`07-UI-SPEC.md:454-458`):
  - `pub(super) fn fixture_value(s: &App) -> serde_json::Value`
  - `pub(super) fn reset(_s: &App)` (or `s: &App` if used; `UI-SPEC:456` allows `_s` since main `reset(s)` passes `s: &mut App` which coerces to `&App`)
  - `pub(super) fn advance(s: &mut App)`
  - `pub(super) fn panel(s: &App, p: &Pal) -> El`
- Imports (`use` only — no `use crate::*;`, no glob imports): `use std::cell::Cell;` (or `std::cell::Cell` fully qualified like `workspace_registry.rs:29`), `use opencode_feature_workspace_registry::{HostPlatform, ScrollEffect, ScrollEvent, ScrollPhase, ScrollState, WorkspaceRegistry, scroll_step};`, `use rune::{El, ScrollSource, col, row, text};`, `use serde_json::{Value, json};`, `use crate::App;`, `use crate::palette::Pal;` (verify `Pal` import path: main Story uses `use crate::palette::Pal;` at `workspace_registry.rs:14` — use that).

**`thread_local!` `Cell` with `const` initializer + explicit reset pattern** — `command_count.rs:7,20-25,93-98`:
```rust
use std::cell::Cell;
```
```rust
thread_local! {
    /// Bumped on each replay so every run's message and call ids are new: the label caches
    /// (`opencode_ui::inline`, the group's seen set) outlive the stage, and a reused id would
    /// replay last run's plural fade or car wipe.
    static RUN: Cell<u64> = const { Cell::new(0) };
}
```
```rust
fn open(s: &mut App, _: &mut Play<App>) {
    if s.fixture_run.fixture["stream"]["played"] != true {
        s.finish_stream();
    }
    RUN.set(RUN.get() + 1);
```
For `v11.rs` (`UI-SPEC:460-466`):
- `thread_local!` with `const { Cell::new(...) }`: `PREVIEW_STAGE: Cell<usize>` (`const { Cell::new(0) }`), `LAST_PREVIEW_CHANGED: Cell<Option<bool>>` (`const { Cell::new(None) }`).
- `reset`: `PREVIEW_STAGE.set(0); LAST_PREVIEW_CHANGED.set(None);` only (zero `App`/`registry_mut`/`install`/`set_scroll_top` calls).
- `advance`: **first line** `if *s.fixture_run.variant != 7 { return; }` (mandatory variant guard so `'v'` is a complete no-op in variants `0..6` — `UI-SPEC:449,464`); then `PREVIEW_STAGE.set((PREVIEW_STAGE.get() + 1) % 6);`, pick `target` from `const PREVIEW_OFFSETS: [f64; 6] = [40.0, 120.0, 40.0, 0.0, 40.0, 0.0];`, call `let changed = opencode_feature_workspace_registry::set_scroll_top(s, target);`, `LAST_PREVIEW_CHANGED.set(Some(changed));`. Never call `open_session`, `open_draft_in`, `register`, `remove`, or open dialogs.

**Cross-crate boundary rule (CRITICAL — `v11.rs` is in `opencode-desktop`, not the feature crate):**
`State.scopes`, `ScopeState`, `DialogState`, `Phase`, and `scroll::drain` are all `pub(crate)` inside `opencode_feature_workspace_registry` — `v11.rs` CANNOT access or name them. `v11.rs` may only use:
- Crate-root `pub` re-exports: `scroll_step`, `ScrollState`, `ScrollPhase`, `ScrollEvent`, `ScrollEffect` (and `ScrollInput` is exported too, not needed by trace).
- Public feature APIs: `install` (called by main `reset`, not `fixture_value`), `set_scroll_top`, `HostPlatform`, `State::get(&scope)` (`state.rs:318` `pub fn get(&self, scope: &ServerScope) -> Option<&WorkspaceRegistry>`), `WorkspaceRegistry::scroll_top` (`model.rs:205`) and `WorkspaceRegistry::visible` (`pub`).
- Adapter-internal (same crate `opencode-desktop`): `s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY)` (read-only `slots.get` — never `get_mut`/`registry_mut` from render), `s.active_server_scope()` (`workspace/registry.rs:37`), and `crate::registry::view(s, p)` (`workspace/registry.rs:52-54`, thin `pub(crate)` wrapper over `view::sidebar`).

**Fixture JSON pattern (`fixture_value`)** — mirror `workspace_registry.rs` variant 1/6 `json!` keys (`:239-246,326-333`) and `sample` platform match (`:185-190`):
- Generate 30 entries `(0..30)` with `s.host_platform()` match `HostPlatform::Win32 => format!("D:\\work\\scroll-{i:02}")`, `HostPlatform::Darwin | HostPlatform::Linux => format!("/work/scroll-{i:02}")` (neutral paths only, no `/Users/...`), short titles like `format!("Scroll {i:02}")`, `"order": i`, `"createdAt": 10 + i * 10`, `"directory"` — exact field names `directory`, `title`, `order`, `createdAt` (`UI-SPEC:473`).
- Top-level `json!({ "version": "workspace-registry.v1", "entries": entries, "scrollTop": 420, "expanded": {} })` (`expanded` all `{}` → collapsed rows only, zero session rows seeded → `~930pt` content in `240pt` preview viewport gives `max ≈ 690 > 420`, `UI-SPEC:475`).
- Pure `json!` construction only — do NOT call `install` inside `fixture_value` (main `reset` already calls `install(s, scope, &value)` at `workspace_registry.rs:337`).

**Pure trace builders (stack-local `ScrollState` + fixed monotonic `now` + observation strings, ZERO assertions):**
- Follow `07-UI-SPEC.md:480-499` **exact scripts and summary format strings** for the 6 scenarios (labels in fixed order: `restore 420 on late growth`, `99999 cap byte-identical`, `Direct user scroll cancel + persist once`, `unchanged offset zero persist`, `input cancel`, `mode-off/scope-switch wake cancel`).
- Every `now` is a hardcoded `f64` literal monotonically increasing per script (never `s.clock()`, `tx.clock()`, `Instant`, `SystemTime`).
- Helpers per `UI-SPEC:485-487`:
  - `fn phase_tag(p: &ScrollPhase) -> &'static str` — exhaustive `match` over the 4 variants → `"waiting_render"` / `"restoring"` / `"landed"` / `"idle"` (no `{:?}` on `phase`).
  - Count helpers with `.iter().filter(...).count()` on `ScrollEffect::{ScrollTo(_), WakeAt(_), CancelWake, Persist(_)}` and `last_persist` via `.filter_map(...).next_back()`.
  - Track local `let mut sim_stored = initial_saved;` and `let mut wake_armed = false;` updated from effects (`Persist(v)` → `sim_stored = v`; `WakeAt(_)` → `true`; `CancelWake` → `false`) — pure local simulation, zero host state.
  - Format floats with `{:?}` (`420.0`, `99999.0`, `519.83` deterministic).
  - Detail lines per step: `format!("ev={} phase={} saved={:?} fx={}", ev_tag, phase_tag(&st.phase), st.saved, fx_tag)` where `fx_tag` maps `ScrollTo(_)`→`"st"`, `WakeAt(_)`→`"w"`, `CancelWake`→`"cw"`, `Persist(_)`→`"p"` joined by `","` or `"-"` when empty (`UI-SPEC:509`).
- **Hard ban inside `v11.rs`:** zero `#[test]`/`#[cfg(test)]`, zero `assert!`/`assert_eq!`/`assert_ne!`/`debug_assert!`/`panic!`/`unreachable!`, zero `.unwrap()`/`.expect()` (note `workspace_registry.rs:426` has `.unwrap_or_default()` and `:522` `.unwrap_or([false; 4])` — `unwrap_or*` non-panicking combinators are fine, `.unwrap()` is not), zero `std::time`, zero `.mono()` / `.font(...)` / `.cursor(` / `.link` / `.selectable`.

**`panel` layout & `Pal` token pattern** — analog `status_time_observations` (`workspace_registry.rs:585-612` and caveat `:644-647`):
```rust
    let mut panel = col()
        .key("registry-status-time")
        .w_full()
        .gap(6.0)
        .child(
            text("Status & time observations (model/Story evidence only — in-memory fixture)")
                .color(p.text),
        );
    for (name, candidates) in scenarios {
        let resolved = candidates.resolve();
        let label = opencode_feature_workspace_registry::status::status_label(resolved)
            .unwrap_or_else(|| "none".to_owned());
        let mark = opencode_feature_workspace_registry::status::status_mark(s, p, resolved);
        panel = panel.child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(el().size(16.0, 16.0).center().children(mark))
                .child(
                    text(format!(
                        "{name} -> {resolved:?} ({label}) · {}",
                        status_mark_tokens(resolved)
                    ))
                    .color(p.muted),
                ),
        );
    }
```
Adapt strictly to `07-UI-SPEC.md:503-515` (which locks exact keys, labels, gaps, and tokens):
- Outer `col().key("registry-scroll-v11").w_full().gap(8.0)` (not `6.0` — variant 7 locks `gap(8.0)` per `UI-SPEC:79,134,504`).
- Section A `col().key("registry-scroll-trace").w_full().gap(8.0).role("group").label("Scroll restore and retry trace, model/Story fixture, persists() == false")`:
  - Title: `text("Scroll restore & retry (model/Story evidence only)").wrap().w_full().color(p.text)`
  - 6 rows (no icons — omit the `el().size(16.0,16.0)` slot from `status_time_observations`): `row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted))`
  - Detail block: `text(format!("Selected scenario detail\n{detail}")).wrap().w_full().color(p.faint)` where `stage = PREVIEW_STAGE.get() % 6` and `detail = details[stage].join("\n")`.
- Section B `col().key("registry-scroll-live-preview").w_full().gap(8.0).role("group").label("Live in-memory fixture preview, persists() == false")`:
  - Title: `text("Live in-memory fixture preview (persists() == false)").wrap().w_full().color(p.text)`
  - Summary: read-only `s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY).get(&s.active_server_scope())` → `doc_top` (`doc.map_or(0.0, WorkspaceRegistry::scroll_top)`), `visible_count` (`doc.map_or(0, |d| d.visible().len())`), `changed_text` (`match LAST_PREVIEW_CHANGED.get() { Some(true) => "true", Some(false) => "false", None => "none" }`) → `text(format!("doc_scrollTop={doc_top:?} visible_rows={visible_count} last_set_changed={changed_text} preview_stage={}", PREVIEW_STAGE.get())).wrap().w_full().color(p.muted)` (write `doc_top` via `{:?}` in positional arg `format!("doc_scrollTop={:?} ...", doc_top, ...)` matching UI-SPEC:513).
  - Live preview box: `col().key("registry-scroll-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))` (no `role("dialog")`, no `.clip_soft`, no `.padding`).
  - Caveat: `text("Observation text only. In-memory fixture (persists() == false), not real-host persistence or human-attendance evidence. Story scripts drive keys v, s, r, e only; never click quick-new buttons (they open official drafts/routes).").wrap().w_full().color(p.faint)` — exact copy from `UI-SPEC:164,515`.
- Do NOT render another `Evidence` block inside `panel` — main `view` already renders the shared `Evidence` last (`UI-SPEC:504`).
- All `text(...)` on variant 7 carry `.wrap().w_full()` and NO `.font`/`.mono`/`.color(p.danger|p.warning|p.success|p.accent)` — keeps default `BODY` 13/440/lh20 and passes `text-clip` and `cursor-allow` guards (`UI-SPEC:108-109,136,654`).

---

## Shared Patterns

### A. `StateSlots` Version Bumps & `Slot::new()` Discipline (never `try_get_mut_untracked`)

**Source:** `packages/desktop/apps/desktop/src/workspace/registry.rs:26,272-278` and `packages/desktop/crates/opencode-kernel/src/slots.rs:326-337,544-550`

`WORKSPACE_REGISTRY` is declared `pub(crate) static WORKSPACE_REGISTRY: Slot<RegistryState> = Slot::new();` (`workspace/registry.rs:26`). Host accessors:
```rust
    fn registry(&self) -> &RegistryState {
        self.kernel.slots.get(&WORKSPACE_REGISTRY)
    }

    fn registry_mut(&mut self) -> &mut RegistryState {
        self.kernel.slots.get_mut(&WORKSPACE_REGISTRY)
    }
```
`slots.rs:331-337` documents `get_mut` explicitly:
```rust
    /// Returns a mutable reference to the value in `slot`, bumping its [`Tracked`] cell version.
    ///
    /// Panics if `slot` has not been registered in this `StateSlots`.
    pub fn get_mut<T: 'static>(&mut self, slot: &'static Slot<T>) -> &mut T {
        downcast_mut(self.require_mut(&slot.meta))
    }
```
And `slots.rs:545-549` shows why `try_get_mut_untracked` panics on a `Slot::new()` slot (`untracked_mut == false` → `split_slot_required`):
```rust
    fn entry_mut_untracked(&mut self, meta: &SlotMeta) -> Option<&mut dyn Any> {
        if !meta.untracked_mut {
            split_slot_required((meta.name)());
        }
```
**Apply to:** all feature files (`state.rs`, `lib.rs`, `scroll.rs`, `actions.rs`, `view.rs`) and Story `v11.rs`.
- `host.registry()` / `slots.get(...)` (`slots.rs:327-329`) never bumps slot version → use freely for pre-checks, candidate clones, and `ScopeState.scroll` / `scroll_inbox` `RefCell` access.
- `host.registry_mut()` bumps `WORKSPACE_REGISTRY` version on **call** (not on assignment) and invalidates `registry::stamp` (`workspace/registry.rs:86-87` hashes `version(&WORKSPACE_REGISTRY)`). Call it ONLY on real document/hydration/UI-state transitions (`changed == true`, real dialog open/close, real hydration edge). Never call `registry_mut()` to write machine phase/`observed`/`max`/`saved` or drain inbox.
- **Never** call `try_get_mut_untracked` (panics at runtime) and never change `Slot::new()` to `new_untracked_mut()` (banned by CONTEXT/ARCHITECTURE and changes `slots.get`/`tracked` semantics).
- Story `panel` reads use `s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY)` — never `get_mut` or `registry_mut()`.

### B. `RefCell` Borrow Scoping Before `tx` / `host` Calls & Non-Panicking Render Push

**Sources:** `lib.rs:331-334` (lift `borrow()` into `let` before `borrow_mut()`), `lib.rs:95-112` (scoped `registry_mut()` block → `storage_write_json` outside), `view.rs:160-162,336-341` (`try_borrow_mut` non-panicking callbacks), `focus.rs:407-422` (`session_focus_step` result applied outside state clone).

- Lift `RefCell` borrows into standalone statements so temporaries drop before mutable borrows or host callbacks (`lib.rs:331-334`):
  ```rust
      let has_picked = !state.picked.borrow().is_empty();
      if has_picked {
          state.picked.borrow_mut().clear();
          changed = true;
      }
  ```
- When stepping `ScopeState.scroll`: step `scroll_step` inside a narrow block and collect `Vec<ScrollEffect>` into a local `Vec`, then end the block before running `tx.scroll_to_instant_f64`, `tx.wake_at_key`, `tx.cancel_wake`, `host.registry_mut()`, or `host.storage_write_json` (prevents `RefCell` double-borrow panic if a `tx`/`host` call re-enters registry code).
- `storage_write_json` always runs **outside** the `registry_mut()` block (`lib.rs:112` after block `:95-111` closes; `lib.rs:259-261` after `write` block closes).
- In render/observer callbacks (`view.rs` `sidebar` and `on_scroll_offset`): use ONLY `push_scroll_input` (`try_borrow_mut`) — never `borrow_mut()` on machine state, never `registry_mut()`, never `Cell::set` on machine fields.

### C. Effect/Runner Separation & Keyed Wake Contract (`rune`)

**Source:** `focus.rs:13-19,59-69,303-326` + `AGENTS.md` "Explicit state machines" (`packages/desktop/AGENTS.md:56-66`).

- Pure `scroll_step` touches zero `Tx`, zero `WorkspaceRegistryHost`, zero `storage_*`, zero `registry_mut`, zero wall clocks (`std::time` banned; no `Instant`/`SystemTime`; `clippy.toml:3` also disallows `std::time::SystemTime::now` and `clippy.toml:2` disallows `std::env::var`). Time comes ONLY from event `now: f64` (`after_stream`'s `now` is in the same logical-second domain as `tx.clock()` and `wake_at_key` due — `focus.rs:11-12` doc and `lib.rs:374-376` pass the same `now`).
- Keyed wake behavior (pinned Rune `rune-el/src/el/tx/wake.rs:75-81,152-158`, invoked in repo at `focus.rs:317,321`):
  - `tx.wake_at_key(key, due)` replaces any earlier wake under `key` in place; re-arming identical `due` is a no-op. Armed wakes persist until they fire or are cancelled — so do **not** re-arm on steady frames (`Tick` with `now + 1e-6 < due` returns `vec![]`).
  - `tx.cancel_wake(key)` is a no-op if never armed or already fired, and within the same turn the last call for `key` wins. Still, follow `scroll_step`/`drain` coalescing to emit `CancelWake` only on leaving `Restoring` and at most one `cancel_wake`/`wake_at_key` pair per frame.
- `SCROLL_RESTORE_WAKE_KEY` (`0x7773_7372_3030_3031`) and `SESSION_FOCUS_WAKE_KEY` (`0x7773_6672_3030_3031`, `focus.rs:19`) are independent — cancel both on mode-off/scope-switch via their own mechanisms (scroll via `pending_scroll_wake_cancel` on real `tx` in `after_stream`/`drain`, focus via existing `lib.rs:354,433`).

### D. `Phase` / `persists()` Storage Write Gate (Never Bypass for Docs)

**Source:** `actions.rs:117-135,211-228` and `lib.rs:238-261`.

- Three storage-touching sites exist after Phase 7: `hydrate_scope` (storage reads + `BootedDirty → Ready` promotion write), `apply_change`/`register_in` (user/doc actions), and `scroll::drain` `Persist` (user scroll offset). All storage writes go through `host.storage_write_json(STORAGE_NAMESPACE, &storage_key(scope), &value)` gated on `persists` (`host.persists()`).
- `Phase::Waiting` → never write (`None`); `Phase::Booted` → becomes `Phase::BootedDirty` when `persists()` and changed (`value = None`); `Phase::BootedDirty` → stays `BootedDirty` (`value = None`); `Phase::Ready` → stays `Ready` with `Some(doc.to_json())` only when `persists()` and `set_scroll_top`/change returned changed.
- `!persists()` fixtures: `apply_change`/`register_in` DO update in-memory `doc` (`Ready` stays `Ready` with `value = None`; `Booted` stays `Booted` per `UI-SPEC:404`); scroll observer `Persist` does **not** touch `doc` (`step` updates machine `saved` only — preserves `lib.rs:231-233` and `'s'` vs user-scroll distinction).
- `BootedDirty → Ready` promotion in `hydrate_scope` (`lib.rs:93-114`) keeps `sync_scroll()` so latest machine `saved` folds into the single promotion write (`state.rs` `sync_scroll` reads `self.scroll.borrow().saved`).

### E. Code & Naming Conventions (Hard Guardrails for Every Touched `.rs` File)

- **File sizes (`07-UI-SPEC.md:535-547`):**
  - `scroll.rs` ≤ 520 target / ≤ 760 budget (hard ≤ 800)
  - `state.rs` ≤ 760 (baseline 476)
  - `lib.rs` ≤ 760 (baseline 541)
  - `view.rs` ≤ 760 (baseline 551)
  - `actions.rs` ≤ 760 target / ≤ 800 hard (baseline 734 — keep close-helper compression compact; if a tiny shared candidate-commit helper is needed keep it a **private fn inside `actions.rs`**, never a new `dialog_*`/`apply_*` module)
  - `workspace/registry.rs` ≤ 760 (baseline 566)
  - `stories/shell/workspace_registry.rs` **≤ 720 hard** (baseline 685 → net add ≤ 35 lines; UI-SPEC targets ~8–12 added lines; keep `Trigger::key` and `7 =>` lines compact)
  - `stories/shell/workspace_registry/v11.rs` **≤ 520 hard** (target ~350–450)
- **Module names & folder-shape:** `scroll.rs` and `v11.rs` have **no underscore** in their stems — `PITFALLS.md:1447-1461` skips stems without `_` (`if (at <= 0 || at >= s.length - 1) continue;`), so zero `folder-shape` prefix families are created. `session_cache.rs` remains the only `session_*.rs` file (`features/workspace-registry/src/` currently has `actions, dialog, focus, host, lib, model, path, project, row_view, session_cache, sessions, state, status, time, view` — verified via `ls`). Do NOT create `scroll_*.rs` (`scroll` anchor + `scroll_*` would be `>= 2` anchored family!).
- **Forbidden tokens/patterns in new/modified code:** zero `use crate::*;`, zero `#[allow(dead_code)]` (and zero new `#[allow(...)]` to silence warnings — fix imports/types), zero `#[test]`/`#[cfg(test)]`/test files, zero `std::time::Instant`/`std::time::SystemTime`, zero new `.cursor(`/`.link`/`.selectable`, zero hex colors, zero new i18n keys, zero `Cargo.toml`/`Cargo.lock` changes, zero `App` struct field changes (`App` already at 93/94 fields per Phase 6 verification — state lives in `WORKSPACE_REGISTRY` slot/`State`).
- **Literal-token hygiene (`07-CONTEXT.md:92`):** do **not** write removed legacy `Cell` field names (`restore_pending`, `restore_issued`, `restore_armed`, `restore_ignore`, `scroll_sink`, `note_rendered`, `take_scroll_restore`) in new comments inside `.rs` files — comment only new symbols (`RefCell<ScrollState>`, `scroll_step`, `ScrollInput`, `SCROLL_RESTORE_WAKE_KEY`, `after_stream`).
- **Zero-diff files (verified via `git diff`):** `features/workspace-registry/src/focus.rs` and `dialog.rs`, `stories/shell/mod.rs`, `stories/order.rs`, `kernel.rs`, `tick.rs`, `features/tick-cadence/*`, `shell/tabs/actions.rs` (never confuse with feature `actions.rs`!), `session/events/{react,incoming,mod}.rs`, `shell/view/sidebar.rs`, `scripts/*exceptions*.txt`, `scripts/cursor-allow.txt`, locale JSONs.
- **Style conventions (root `AGENTS.md` Style Guide applied to existing codebase Rust):** `let ... else { return ... }` early returns (`focus.rs:276-284`, `actions.rs:200-202`), avoid `else` in favor of early return, `let`-chains (`if let Some(x) = opt && cond { ... }` as at `actions.rs:535-538`), `const` preferred over `let mut` unless reassigned, no glob imports (`use crate::foo::Bar` explicit — root `AGENTS.md` "never star imports" matches existing files).

---

## Verification Patterns (Repository-Specific: ZERO Automated Tests)

**Rule (`packages/desktop/AGENTS.md:22-28`):** `packages/desktop` has **no automated tests**. Never add or run `#[test]`, `#[cfg(test)]`, `tests/`/`tests.rs`/`*_test.rs`/`*_tests.rs`, mocks, or `cargo test`. Stories are app features for looking at, **not** assertions — no `assert!` macros inside Story files. Evidence classes must be reported **separately** (`[Build/check]`, `[Code audit]`, `[Model/Story — persists()==false]`, `[Real-host — synthetic-attendance]`) and never cross-upgraded; human-attended checks remain `pending (manual/human-attended)` (`07-UI-SPEC.md:531-605`).

All Cargo and `scripts/*` commands below run with **cwd = `packages/desktop`** on macOS (bash/zsh, `pwsh` is absent — use documented macOS equivalents). Git mutations (`git add`, `git commit`) are forbidden; all git checks below are read-only.

### 1. `[Build/check]` (run once on final clean source after code-review fixes)

1. Feature clippy (0 diagnostics):
   ```bash
   cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings
   ```
2. Desktop build:
   ```bash
   cargo build -p opencode-desktop --offline
   ```
3. Guardrails (14 checks — `arch-check`, `file-size`, `folder-shape`, `dialog-size`, `tables-check`, `cursor-allow`, `text-clip`, etc.; `scripts/guardrails.sh` is the official macOS equivalent of `guardrails.ps1`):
   ```bash
   bash scripts/guardrails.sh
   ```
   Expect `guardrails: ok (14/14 passed...)`.
4. `pwsh scripts/web.ps1 -Check` macOS equivalents (two parts):
   - Clock static check: `bun scripts/web-clock.ts` (must report no `std::time::Instant` or `SystemTime::now`).
   - wasm32 `cargo check` with exact flags from `scripts/web.ps1:65-127` (`CARGO_ENCODED_RUSTFLAGS` joined by `0x1F` containing `--cfg` / `getrandom_backend="wasm_js"`, `-C` / `target-feature=+simd128`, `-C` / `link-arg=-zstack-size=2097152` if not already present, `--remap-path-prefix=<repo packages/desktop>=/app`, plus `/cargo/reg`, `/cargo/git`, `/rustc` remap prefixes — mirror `web.ps1:65-127`, with `RUSTFLAGS` and `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS` unset/empty):
     ```bash
     cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline
     ```
     (Phase 6 `06-04-SUMMARY.md:106` verified this exact recipe on this machine — reuse the Phase 6 invocation snippet from `06-04-SUMMARY.md` when planning `<verify>`.)

5. **Manual read-only untracked `.rs` guard** — REQUIRED because `arch-check`/`file-size`/`folder-shape` enumerate via `git ls-files` (without `--others`) and the new `scroll.rs` and `v11.rs` stay untracked (`PITFALLS.md:1392-1471`, `ROADMAP.md:152`). Run on macOS from `packages/desktop` via `node -e` (pure read-only, writes zero files, needs no `git add`, no PowerShell):
   ```bash
   node -e '
   const { execFileSync } = require("node:child_process");
   const fs = require("node:fs");
   const path = require("node:path");
   const untrackedZ = execFileSync("git", ["ls-files", "--others", "--exclude-standard", "-z"], { encoding: "utf8" });
   const tracked = execFileSync("git", ["ls-files", "-z"], { encoding: "utf8" }).split("\0").filter(Boolean);
   const allFiles = new Set([...tracked, ...untrackedZ.split("\0").filter(Boolean)]);
   const newRs = untrackedZ.split("\0").filter(f => /^(apps|crates|features)\//.test(f) && f.endsWith(".rs"));
   const TEST_PATH_RE = /(^|\/)(tests\.rs|[^/]+_tests?\.rs|tests\/)/;
   const TEST_ATTR_RE = /#\[\s*(?:test\b|cfg\s*\([^)]*\btest\b)/;
   function countLines(t) { if (t.length === 0) return 0; let n = 1, pos = -1; while ((pos = t.indexOf("\n", pos + 1)) !== -1) n++; return t.charCodeAt(t.length - 1) === 10 ? n - 1 : n; }
   let errors = 0;
   const fail = (m) => { console.error("FAIL:", m); errors++; };
   for (const f of newRs) {
     const raw = fs.readFileSync(f, "utf8");
     const lines = countLines(raw);
     console.log(`${f}: ${lines} raw lines`);
     if (lines > 800) fail(`${f}: ${lines} > 800 hard cap`);
     if (TEST_PATH_RE.test(f)) fail(`${f}: test file path forbidden`);
     if (raw.includes("test") && raw.includes("#[") && TEST_ATTR_RE.test(raw)) fail(`${f}: #[test]/cfg(test) pattern`);
     if (/use\s+crate\s*::\s*\*\s*;/.test(raw)) fail(`${f}: wildcard use crate::*`);
     if (/\.(cursor)\s*\(|\.link\b|\.selectable\b/.test(raw)) console.log(`WARN-REVIEW-CURSOR: ${f}`);
     if (f.startsWith("features/") && f.endsWith("/src/lib.rs") && !raw.includes("#![forbid(unsafe_code)]")) fail(`${f}: missing forbid unsafe`);
   }
   const byDir = new Map();
   for (const f of allFiles) { if (!/^(apps|crates|features)\/.*\.rs$/.test(f) || !fs.existsSync(f)) continue; const dir = path.dirname(f), stem = path.basename(f, ".rs"); if (!byDir.has(dir)) byDir.set(dir, []); byDir.get(dir).push(stem); }
   for (const dir of new Set(newRs.map(f => path.dirname(f)))) {
     const stems = byDir.get(dir) || [], newStems = new Set(newRs.filter(f => path.dirname(f) === dir).map(f => path.basename(f, ".rs"))), fams = new Map();
     for (const s of stems) { const at = s.indexOf("_"); if (at <= 0 || at >= s.length - 1) continue; const p = s.slice(0, at); if (!fams.has(p)) fams.set(p, []); fams.get(p).push(s); }
     for (const [p, members] of fams) { if (!members.some(s => newStems.has(s))) continue; const anchored = stems.includes(p) || fs.existsSync(path.join(dir, p)); if (members.length >= (anchored ? 2 : 3)) fail(`family ${dir}/${p}_*`); }
   }
   if (errors) process.exit(1);
   console.log("manual-untracked-check: OK");
   '
   ```
   Also assert explicit per-file line budgets (`wc -l` — note `wc -l` counts newlines, equal to `countLines` for newline-terminated files; check `scroll.rs <= 760`, `state.rs <= 760`, `lib.rs <= 760`, `view.rs <= 760`, `actions.rs <= 760`, `workspace/registry.rs <= 760`, `workspace_registry.rs <= 720`, `v11.rs <= 520`) and confirm `scroll.rs` and `v11.rs` appear in the printed `newRs` list (do not accept a `NOTE: 0 untracked` pass for Phase 7!). Check staged area and manifests read-only:
   ```bash
   test -z "$(git diff --cached --name-only)"
   test -z "$(git diff --name-only -- Cargo.toml Cargo.lock)"
   ```

### 2. `[Code audit]` (read-only structural checks — never report as runtime evidence)

- **Purity & `RefCell` shape (`scroll.rs`):** `ScrollState` has no `Cell` fields; `scroll_step` body contains no `Tx`, `host`, `registry_mut`, `storage_`, `tx.clock()`, `now_ms`, or `std::time`. `SCROLL_RESTORE_WAKE_KEY` equals `0x7773_7372_3030_3031` and is distinct from `SESSION_FOCUS_WAKE_KEY` (`0x7773_6672_3030_3031`).
- **Render purity (`view.rs`):** `view.rs` `sidebar`/`on_scroll_offset` path contains no `registry_mut()`, no `scroll.borrow_mut()`, no `push_scroll_input` removal regression — positive check `rg -n 'push_scroll_input|ScrollInput::(Rendered|Observed)' features/workspace-registry/src/view.rs`; `scroll::drain` is called from exactly one place (`after_stream` in `lib.rs`) and zero times in `poll`/`poll_host_steps`/`prepare` (`rg -n 'scroll::drain|drain_scroll' packages/desktop/features/workspace-registry/src`).
- **`DialogState` exhaustive helpers & consumers:** each of `scope`, `generation`, `return_focus`, `overlay_id`, `rename_edit`, `rename_edit_mut` in `state.rs` explicitly names `Self::Closed` / `Self::Rename` / `Self::Remove` with **zero `_ =>`** inside `impl DialogState` (read `impl DialogState` block manually or awk-range grep). The five consumers (`clear_dialog_state`, `close_dialog_without_focus`, `cancel_dialog` in `actions.rs`; `close_stale_dialog`, `clear_disabled_state` in `lib.rs`) contain no `DialogState::Rename` / `DialogState::Remove` variant patterns (`rg -n 'DialogState::(Rename|Remove)' packages/desktop/features/workspace-registry/src/actions.rs packages/desktop/features/workspace-registry/src/lib.rs` — only expected remaining hits are `submit_rename` at `actions.rs:546` and `confirm_remove` at `actions.rs:573` which are explicitly allowed to keep destructuring!). `focus.rs` is not part of this grep (`focus.rs` must be zero-diff).
- **Scheduling:** `rg -n 'after_stream|\.after_all\(&\["tick\.stream", "jobs\.poll"\]\)' apps/desktop/src/workspace/registry.rs features/workspace-registry/src/lib.rs`; `focus::poll_focus_restore` still appears at end of `poll` (`lib.rs:376` area) and nowhere in `after_stream` or `prepare`; zero `.after` edge targeting `"workspace_registry.after_stream"` from `INGEST_*`.
- **Zero-diff & forbidden-surface checks (`git diff -- <paths>` empty for tracked files):**
  ```bash
  git diff --name-only -- \
    features/workspace-registry/src/focus.rs \
    features/workspace-registry/src/dialog.rs \
    apps/desktop/src/shell/tabs/actions.rs \
    apps/desktop/src/session/events/react.rs \
    apps/desktop/src/session/events/incoming.rs \
    apps/desktop/src/session/events/mod.rs \
    apps/desktop/src/shell/view/sidebar.rs \
    apps/desktop/src/tick.rs \
    apps/desktop/src/kernel.rs \
    apps/desktop/src/stories/shell/mod.rs \
    apps/desktop/src/stories/order.rs \
    features/tick-cadence \
    scripts/cursor-allow.txt \
    scripts/folder-shape-exceptions.txt \
    scripts/file-size-exceptions.txt \
    scripts/arch-check-exceptions.txt \
    Cargo.toml Cargo.lock
  ```
  Also verify `lib.rs:8` still has `#![forbid(unsafe_code)]` and zero new `#[allow(dead_code)]` across touched files (`rg -n '#\[allow\(dead_code' features/workspace-registry/src/scroll.rs ...` → exit 1 on new files).
- **Token hygiene:** `rg -n '#\[\s*(test\b|cfg\s*\([^)]*\btest\b)|std::time::(Instant|SystemTime)|unwrap\(\)|expect\(' features/workspace-registry/src/scroll.rs apps/desktop/src/stories/shell/workspace_registry/v11.rs` must produce **no matches (exit 1)** (note `v11.rs` may also be checked for `assert!`/`assert_eq!`/`debug_assert!` → exit 1).

### 3. `[Model/Story — persists()==false]` (headless Story observation — NOT real persistence evidence)

Working precedent from Phase 6 on this machine (`06-04-SUMMARY.md:238-239`, run from `packages/desktop`):
- `--variant` is parsed as a string (`rune-cli/src/preview/cli_args.rs:103`) and accepts **both display name and numeric index** (pinned Rune tests use both `"wide"` and `"2"`); Phase 6 used the **name** (`--variant "Status & time"`). Using `--variant "Scroll restore & retry"` is the proven path (numeric `--variant 7` also works).
- Write all `--tree` output to an external temp dir under `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/` (never inside the repo) and delete temp dirs when done:
  ```bash
  TEMP_DIR=$(mktemp -d /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p7-story-XXXXXX)
  # Run BEFORE editing workspace_registry.rs (baseline tree export for variants 0..=6):
  for v in "Empty" "Lifecycle" "Damaged document" "No-op guard" "Sorting, fold and scroll" "Path boundaries" "Status & time"; do
    ./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json \
      --playground "Workspaces/Registry" --variant "$v" --settle --at 1.0 \
      --tree "$TEMP_DIR/before-$v.json"
  done
  # After editing + rebuilding `cargo build -p opencode-desktop --offline`, export after-* and compare:
  # cmp "$TEMP_DIR/before-$v.json" "$TEMP_DIR/after-$v.json"  (expect 0 byte diff for all 7 legacy variants)
  # Variant 7 default frame:
  ./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json \
    --playground "Workspaces/Registry" --variant "Scroll restore & retry" --settle --at 1.0 \
    --tree "$TEMP_DIR/v7-a.json"
  # Run a second identical command to "$TEMP_DIR/v7-b.json" and cmp -> pure trace text is deterministic.
  ```
- Variant 7 `--tree` assertions (parse JSON `elements`/`accessibility` strings, e.g. with `node -e`, not `assert!` in `.rs`): all 6 fixed scenario labels appear in contract order; `"Scroll restore & retry (model/Story evidence only)"` and `"Live in-memory fixture preview (persists() == false)"` present; trailing `"Evidence"` string unchanged.
- Variant 1 Lifecycle `'s'` step still yields `scrollTop: 17.0` / `changed: true` (verify via existing Story key script path if `--script` supports key triggers, otherwise code-audit `workspace_registry.rs:151-161` unchanged + candidate `set_scroll_top` logic and state plainly what was observed vs audited — `07-UI-SPEC.md:579` forbids fabricating script-click evidence).

### 4. `[Real-host — synthetic-attendance]` (`03-IN-03` / `DBT-01` Option A real-machine gate)

Required before marking `03-IN-03` `fixed` (`07-UI-SPEC.md:582-597`, `07-CONTEXT.md:89-90`):
- Read `.planning/phases/06-session-cache-event-focus-debt/06-04-SUMMARY.md` real-host harness procedure and `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` §7/§8.3 (~lines 411-428) **before** writing a real-host runner. Reuse Phase 6's macOS native `--live` + `--inspect-socket` (`headless.rs:70-74` confirms `--inspect-socket` supported) + synthetic input harness.
- Isolation: isolated `RUNE_DIRS_ROOT`, isolated server DB and ports in external temp dirs, neutral workspace/session folders sufficient to make sidebar genuinely scrollable; clean full app exit (not `SIGKILL`) before offline SQLite inspection of `state` row `name='opencode.global.dat'`, `key='workspace-registry.v1'` (`value` bytes and `updated_at` after ~2s native write-behind settles).
- Scenarios A–D on **one final clean post-review binary** (record binary path, `shasum -a 256`, timestamp):
  - **A (`420` late growth):** viewport reaches `420` (`±0.5`) automatically within `<= 2.0s` window and stays there without second jumps; SQLite `scrollTop` remains `420`.
  - **B (`99999` cap):** retries stop within `<= 2.0s` and retry cap; post-exit SQLite `value` **byte-identical** to seed (`99999` preserved, never `519.83`/`max`) and `updated_at` unchanged.
  - **C (user `Direct` scroll / input cancel mid-retry):** no automatic pull-back to `420` after cancel; user's final offset persisted `<= 1` time per frame.
  - **D (reduced-motion):** instant `scroll_to_instant_f64` arrival at `420` without tween frames.
- Disposition rules: never mark `03-IN-03` `skipped` (Option B superseded); mark `03-IN-03` `fixed` **only** if A+B+C all pass on the final binary's real-host runs, otherwise leave `open` with truthful pending note. If updating `03-REVIEW-DISPOSITION.md`, back it up to external temp first, update YAML frontmatter counts + Markdown table + Source cells together, and run `PITFALLS.md` §1.3 checker; leave `03-IN-01` `open` for Phase 12 and human-attended items `pending (manual/human-attended)`.

---

## No Analog Found

None — all 8 new and modified files have close, git-tracked analogs in this repository.

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| (none) | — | — | Every Phase 7 file maps to existing in-crate or in-repo patterns (`focus.rs`, `state.rs`, `lib.rs`, `view.rs`, `sessions.rs`, `actions.rs`, `kernel.rs`/`find.rs`, `workspace_registry.rs`, `shell/panels/dispatch.rs`, `command_count.rs`). |

---

## Metadata

**Analog search scope:** `packages/desktop/features/workspace-registry/src/`, `packages/desktop/apps/desktop/src/workspace/`, `packages/desktop/apps/desktop/src/kernel.rs`, `packages/desktop/apps/desktop/src/tick.rs`, `packages/desktop/apps/desktop/src/shell/` (`narrow.rs`, `panels.rs`, `panels/dispatch.rs`, `diag/adapter.rs`, `tabs/navigation.rs`), `packages/desktop/apps/desktop/src/session/timeline/` (`find.rs`, `todos.rs`), `packages/desktop/apps/desktop/src/stories/` (`shell/workspace_registry.rs`, `timeline/command_count.rs`, `timeline/tool_group.rs`, `timeline/tool_group/explored_stream.rs`, `mod.rs`), `packages/desktop/crates/opencode-kernel/src/` (`slots.rs`, `scheduler/types.rs`, `scheduler/resolve.rs`), `packages/desktop/scripts/` (`web.ps1`), `packages/desktop/AGENTS.md`, `packages/desktop/clippy.toml`, `.planning/research/` (`ARCHITECTURE.md`, `PITFALLS.md`), `.planning/phases/06-session-cache-event-focus-debt/06-04-SUMMARY.md`. External pinned Rune API facts (read-only, never edited) were spot-checked in the pinned cargo checkout `591bc516` (`layout_watch.rs`, `tx/wake.rs`, `tx/scroll.rs`, `tx/keys.rs`, `rune/src/lib.rs`, `rune-cli/src/preview/cli_args.rs`) — only used as API contract notes, never listed as codebase file analogs.

**Files scanned:** 25+ repository source files (all named analogs verified via `git ls-files` to be git-tracked, non-mirror files).
**Pattern extraction date:** 2026-12-31
