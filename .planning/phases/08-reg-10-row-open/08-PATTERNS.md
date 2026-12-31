# Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句 - Pattern Map

**Mapped:** 2026-12-31
**Files analyzed:** 16 (2 new `.rs`, 12 modified `.rs`, 2 modified `.json`)
**Analogs found:** 16 / 16 (every primary analog verified git-tracked via `git ls-files`; no `.gsd`/capability mirrors used)
**Citation base:** All `file:line` citations below are relative to `packages/desktop/` unless they begin with `packages/`. All line numbers were re-read against the **current post-Phase-7 working tree** during pattern mapping.

---

## 0. How the Planner Uses This Map

- **Batch order is a hard gate** (`08-UI-SPEC.md:595-600`, `08-CONTEXT.md:16-25`):
  - **Batch 8A (non-visual transport + pure machine + runtime trigger wiring + `State` non-visual seam):** `availability.rs` (pure `availability_step` + types + `ScopeAvailability` + `poll` driver + fixture seed + DTOs), `registry/probe.rs` (transport + K=4 pools + `probe_client` + classification), `host.rs` (3 methods), `registry.rs` (`mod probe;`, `PROBE_POOL` slot, `add_close`, probe trait delegations), `state.rs` (`ScopeState.availability` + `pending_probe_wake_cancel` + `is_unavailable`/`row_open`/`open_keys`), `lib.rs` (`mod availability;` + `pub use` + `after_stream` insertion + wake cancel flush + mode-off/scope-leave cleanup), `sessions.rs` (`session_reconnected` re-probe hook + stale comment — session load domain stays `expanded` in 8A so Gate G measures transport cleanly), `actions.rs` (post-add/restore single-row probe hook ONLY — `set_expanded_in`/`open_draft_for` guards are 8B). **8A must NOT mount unavailable icon/label, must NOT disable quick-new visually, and must NOT add Story variant 8.**
  - **Early Real-Host Gate G (isolated external harness, zero repo files):** must PASS on the exact 8A binary/transport before ANY Batch 8B edit. Never use `git checkout`/`git reset` to revert on failure (zero git mutations) — fix transport in place and re-run Gate G.
  - **Batch 8B (ONLY after Gate G PASS):** 10 `row_open` consumers + `rendered_sessions_for` + `flush_loads`/`expanded_changed` `open_keys` M-04 switch, `set_expanded_in` & `open_draft_for` guards + shared quick-new predicate, unavailable header visuals/a11y, quick-new `.disabled`/`not_allowed`/`.opacity(0.6)`/`stamp` `health::version()`, 2 i18n keys in `en.json`/`zh.json`, `server_unavailable_for_draft` impl on `App` (may land in 8A with trait or 8B with UI — if `host.rs` adds `server_unavailable_for_draft` without default in 8A, `App` MUST implement it in the same 8A wave or `registry.rs` fails to compile!), Story variant 8 (`workspace_registry.rs` + `v11.rs`).
  - **Cross-batch compile consistency rule:** every trait method without a default body added to `WorkspaceRegistryHost` (`host.rs`) must be implemented on its sole implementor `App` (`apps/desktop/src/workspace/registry.rs:271` — `impl WorkspaceRegistryHost for App`) in the **same wave**. Give `server_unavailable_for_draft` a default `false` or implement it on `App` in the same task.

### 0.1 Authoritative Reconciliations (Locked `CONTEXT.md` Overrides Older Prose)

Read this table before writing any `PLAN.md` action — it resolves conflicts found between `08-CONTEXT.md`, `08-UI-SPEC.md`, and `08-RESEARCH.md`:

| Topic | Authoritative decision (use in plan) | Superseded / conflicting prose to ignore |
|---|---|---|
| `WireError` → `ProbeAnswer` classification location | Put a **private pure `fn classify(result: Result<Option<usize>, WireError>) -> ProbeAnswer`** (name `classify` or `classify_probe_answer` locally) **inside adapter `registry/probe.rs`** per `08-CONTEXT.md:35` ("pure mapping function inside adapter `probe.rs`") and `08-CONTEXT.md:65`. Keeps `WireError`/`message`/`path` strings completely out of the feature crate. Match arms verbatim from `08-RESEARCH.md:281-315` (exhaustive over all 11 `WireKind` variants). | `08-RESEARCH.md:255,278-315` placing `pub fn classify_probe_answer` in feature `availability.rs` and `08-RESEARCH.md:1813` adding it to crate-root `pub use`. (`08-CONTEXT.md:43` exact `pub use` list does NOT include it.) |
| Bridge DTO visibility & derives | `ProbeControl` (`#[derive(Clone, Copy, Debug, PartialEq, Eq)]` fieldless), `ProbeBatch`, `ProbeItem`, `ProbeCompletion` are **`pub` types with `pub` fields**, re-exported at feature crate root via `lib.rs` `pub use availability::{...}` (zero `private_interfaces` on `pub trait`). `ProbeBatch`/`ProbeItem`/`ProbeCompletion` **omit `Debug` and `Clone`** and move by value (`ProbeTag` cloned explicitly with `.clone()` where needed). `ProbeControl`/`ProbeBatch` shapes in `08-RESEARCH.md:731-767`. | `08-UI-SPEC.md:74` "内部批次/worker 类型保持 `pub(crate)`" — superseded by `08-CONTEXT.md:43,67` and `08-RESEARCH.md:769`. |
| `RowAvailability` fields & derives | `#[derive(Clone, Debug, PartialEq)]` (**NO `Eq`** — `Probing.deadline: f64` is not `Eq`; Story script 3 uses `st == before` which only needs `PartialEq`). Variants: `Unprobed`, `Probing { attempt: u64, last: KnownAvailability, deadline: f64 }`, `Available`, `Unavailable`, `Inconclusive { kind: ProbeFailKind, last: KnownAvailability }`. `forces_closed(&self) -> bool` per `08-UI-SPEC.md:249-257` / `08-RESEARCH.md:589-608`. | `08-UI-SPEC.md:244,532` omitting `deadline` on `Probing` (explicitly corrected by `08-CONTEXT.md:119`); adding `Eq` to `RowAvailability`. |
| `ProbeTag` derives | `#[derive(Clone, Debug, PartialEq, Eq)]` (**NOT `Copy`** — `ServerScope(pub Arc<str>)` is `Clone` only, `08-RESEARCH.md:550`). Story and adapter use `.clone()` / `.cloned()`. Fields: `pub scope: ServerScope, pub generation: u64, pub batch_epoch: u64, pub row_attempt: u64`. | Any `*tag` deref-copy of a `ProbeTag`. |
| `SessionChanged` event shape | **`AvailabilityEvent::SessionChanged` unit variant (NO `now` field)** — explicit no-op returning `vec![]` and leaving `state` untouched (`08-CONTEXT.md:119`). | `08-UI-SPEC.md:561` "① `SessionChanged`（`now: 5.1`）" prose. |
| `State::open_keys` name & visibility | `pub fn open_keys(&self, scope: &ServerScope) -> std::collections::HashSet<String>` on `State` (`pub` name unified to `open_keys`, `08-CONTEXT.md:49,67`). `is_unavailable`, `row_open` also `pub`; `rendered_sessions_for` `pub(crate)` returning `std::rc::Rc<[RegistrySession]>` (`08-UI-SPEC.md:75`). | `08-RESEARCH.md:538` tentative `open_keys_for`. |
| `seed_availability_for_fixture` signature | `pub fn seed_availability_for_fixture(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, rows: Vec<(String, RowAvailability)>) -> bool` — **`Vec` by value** (`08-CONTEXT.md:57,122`, `08-RESEARCH.md:1200-1205`). Called by `v11::seed_fixture` **AFTER** main `install`. | `08-UI-SPEC.md:520` `&rows` by-reference prose. |
| `server_unavailable_for_draft` App body | Exact `h.as_ref()` in both operands (`08-CONTEXT.md:54,121`): `let h = crate::servers::health::get(server);` then `matches!(h.as_ref(), Some(opencode_servers::health::Health::Stopped)) || opencode_servers::health::is_failed(h.as_ref())`. `Health` is NOT `Copy` (`crates/opencode-servers/src/health.rs:18-27`). Standalone `Health::Auth` stays `false`. | `08-UI-SPEC.md:428` `matches!(h, ...)` without `.as_ref()`; adding `Health::Auth` to disabled set. |
| Where `State` fields live | `State` struct and its `Default` impl live in **`state.rs:313-347`** (`pending_probe_wake_cancel: Cell<bool>` goes next to `pending_scroll_wake_cancel` at `state.rs:321`); `ScopeState` lives at `state.rs:43-65`. `lib.rs` gets `mod`/`pub use` and scheduler/call-site wiring only. | `08-UI-SPEC.md:613` mentioning "`lib.rs` ... `State` 字段配套" — `State` is defined in `state.rs`, never `lib.rs`. |
| `session_cache.rs` | **Zero diff (SHA-256 baseline protected)** per `08-UI-SPEC.md:616` — current `cancel_request` (`session_cache.rs:190-202`) never touches `dirty` and `trim_directory_entries`/`directory_trim_needed` (`:218-250`) share one candidate predicate, so all M-04 pairings live in `sessions.rs`. | `08-CONTEXT.md:102` fallback permission to edit `session_cache.rs` if needed — current source already satisfies M-04 without touching it. |
| `actions.rs` budget arithmetic | Current **726** lines. Hard budget `<=760`, phase target `<=746` (`08-UI-SPEC.md:611`), CONTEXT ceiling net add `<= ~25` (`<=751`). Putting the **one shared quick-new-disabled helper in `availability.rs`** (called by both `view.rs` and `open_draft_for`) costs **0 lines in `actions.rs`**, yielding net `+4` to `+8` lines (~730–734 total). Helper in `actions.rs` as a compact `pub(crate)` fn (analog `actions.rs:286-290` `is_current`) also fits if net `<= +20`. | `08-RESEARCH.md:1869` looser `~755` estimate — aim `<=746` to leave margin for later waves. |
| `availability.rs` / `probe.rs` line budgets | Project rule: target `<=760`, absolute cap `<=800` (`ROADMAP.md:158`). Tighter Phase-8 caps in `08-UI-SPEC.md:608,618`: each phase-capped at **`<=520`** raw lines (`availability.rs` SUMMARY target `<=350`, `probe.rs` SUMMARY target `<=170`). Treat `<=520` as the binding phase check and `<=350`/`<=170` as stretch goals — two full cfg-gated pools + codecs + `probe_client` realistically need ~400–490 compact lines in `probe.rs` and ~450–515 in `availability.rs`. Use compact idiomatic enum/match style (`pool.rs:27-57`), single-line `pub use` groups where reasonable, never `#[allow(dead_code)]`. | Assuming `170` lines suffices for `probe.rs` or `350` lines for pure machine + `ScopeAvailability` + `poll` driver + DTOs + `seed` without planning compact code. |
| Dead-code under `clippy -D warnings` | Feature has **no `#[allow(dead_code)]`** allowed. `pub` items inside private `mod availability;` (`lib.rs` private module like `mod scroll;` at `lib.rs:23`) are ONLY `dead_code`-exempt if re-exported by `pub use` in `lib.rs` or used inside the crate. `pub(crate)` fns/fields/variants must each be called/read in the **same batch** they are introduced. `pub fn` methods on `pub struct State` (`pub use state::{State, ...}` at `lib.rs:38`) are externally reachable and exempt. **Practical consequence:** define `pub(crate) fn rendered_sessions_for` and all 8B-only helpers (`quick_new_disabled`, view-only helpers) **in Batch 8B together with their callers**, OR ensure an 8A caller exists; never add an uncalled `pub(crate)` helper in 8A before Gate G. | Adding 8B-only `pub(crate)` helpers in 8A and running feature clippy before Gate G (fails `dead_code` → `-D warnings`).

### 0.2 Module & Folder Paths (Pinned — Never Deviate)

- Feature new file: `packages/desktop/features/workspace-registry/src/availability.rs` — single-word stem `availability` (no `_`, skips `folder-shape` prefix families per `PITFALLS` rule verified in `08-RESEARCH.md:509`). Declared `mod availability;` (private) in `features/workspace-registry/src/lib.rs` next to `mod scroll;` (`lib.rs:23`) + `pub use availability::{...};` next to `lib.rs:27`. NO `availability_*` or `avail_*` siblings.
- Adapter new file: `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` — declared **`mod probe;` inside `apps/desktop/src/workspace/registry.rs`**. Verified `apps/desktop/src/workspace/mod.rs:3` already has `pub mod registry;`, so Rust 2018 resolves `registry.rs`'s child module `probe` to `workspace/registry/probe.rs`. **NEVER** create `workspace/registry/mod.rs`, NEVER create `workspace/registry_probe.rs` or `probe_*.rs`, NEVER edit `workspace/mod.rs` or `exports.rs`. Create ONLY the directory `apps/desktop/src/workspace/registry/` containing `probe.rs`.
- Story: ONLY existing `apps/desktop/src/stories/shell/workspace_registry.rs` + `apps/desktop/src/stories/shell/workspace_registry/v11.rs` (`mod v11;` already at `workspace_registry.rs:16`). NEVER create `v11_*.rs` siblings, NEVER edit `stories/shell/mod.rs` or `stories/order.rs`. **NEVER run `cargo fmt` or `rustfmt` on either Story file** (`08-UI-SPEC.md:492`).
- Line counts verified by `wc -l` this session match `08-UI-SPEC.md:606-620` (`lib.rs` 531, `state.rs` 467, `view.rs` 552, `actions.rs` 726, `sessions.rs` 497, `focus.rs` 487, `host.rs` 145, adapter `registry.rs` 573, main Story 693, `v11.rs` 421).

---

## 1. File Classification

Paths below use `feature/` = `packages/desktop/features/workspace-registry/src/`, `adapter/` = `packages/desktop/apps/desktop/src/workspace/`, `app/` = `packages/desktop/apps/desktop/src/`, `i18n/` = `packages/desktop/crates/opencode-i18n/locales/rune/`. Every `Closest Analog` is git-tracked (`git ls-files` verified non-empty).

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality | Batch & Line Budget (current → target / cap) |
|---|---|---|---|---|---|
| `feature/availability.rs` (**new**) | service (pure state machine + runtime cycle driver + bridge DTOs) | event-driven / transform (`&mut State, Event -> Vec<Effect>`) + request-response dispatch effects | `feature/scroll.rs` (Phase 7 pure `scroll_step` + `drain` runner) | exact | 8A (+8B helpers): UI-SPEC target `<=350`, **phase cap `<=520`**, outer `<=760`/`<=800` |
| `adapter/registry/probe.rs` (**new**) | service (adapter HTTP probe transport + K=4 worker pool/lanes + server resolution) | request-response (`GET` JSON) over bounded worker-queue / thread pool | `app/session/pages/worker/pool.rs` (native threads/Condvar) + `features/files/src/ops.rs` (RAII guard + waker) | role-match (composite: thread pool + HTTP client) | 8A: SUMMARY target `<=170` (stretch), **phase cap `<=520`** (hard `<=520`), outer `<=760`/`<=800` |
| `feature/lib.rs` | route/scheduler wiring + facade exports + nav projections | event-driven (frame poll / `after_stream` scheduler) + transform (`nav_order`/`unread_uids`/`reveal_uid`) | `feature/lib.rs` (own `after_stream`, `pending_scroll_wake_cancel`, `mod scroll;` pattern) | exact (self-pattern) | 8A core, 8B nav consumers: 531 → target `<=585`, hard `<=760` |
| `feature/host.rs` | model / interface (object-safe host trait + DTOs) | request-response (sync trait calls, DTO return) | `feature/host.rs` (own default-body methods `:96-98,130-132`) | exact (self-pattern) | 8A: 145 → target `<=185` (`<=195`), outer `<=760` |
| `feature/state.rs` | model / store (`ScopeState`, `State` predicates & caches) | CRUD (in-memory read/transform) / derived-state projection | `feature/state.rs` (`ScopeState` `RefCell` fields `:43-65`, `State` `Cell` `:321`, `sessions_for` `:396-401`) | exact (self-pattern) | 8A fields/`row_open`, 8B `rendered_sessions_for`/stamps: 467 → target `<=540`, hard `<=760` |
| `feature/sessions.rs` | service (session load/reload scheduling & cache-domain pairing) | batch (frame flush load/dirty/cancel/reload) + event-driven reconnect | `feature/sessions.rs` (`flush_loads` M-04 pairs `:326-422`, `session_reconnected` `:266-284`) | exact (self-pattern) | 8A reconnect hook only; 8B `open_keys` domain: 497 → target `<=530`, hard `<=760` |
| `feature/actions.rs` | controller (user action handlers & guards) | request-response (action → guard → host effect/storage write) | `feature/actions.rs` (`is_current` guard `:286-290`, `set_expanded_in` `:158-169`, `apply_change` `:178-210`) | exact (self-pattern) | 8A add-row hook; 8B guards: 726 → target `<=746` (CONTEXT `<=751`), **hard `<=760`** (abs `<=800`) |
| `feature/view.rs` | component (Rune sidebar list, header, quick-new leaf) | event-driven (press/key/drag handlers) + render transform (`State` → `El`) | `feature/view.rs` + `feature/row_view.rs` (a11y label/description) + `feature/status.rs` (`CIRCLE_EXCLAMATION`) | exact (in-feature UI patterns) | 8B ONLY: 552 → target `<=665`, hard `<=760` (abs `<=800`) |
| `feature/focus.rs` | service / pure machine helper (`rendered_session_owner`) | request-response lookup (element key → owning row) | `feature/focus.rs` (`rendered_session_owner` `:251-271`) | exact (self-pattern) | 8B ONLY: 487 → target `<=495`, hard `<=760` |
| `adapter/registry.rs` | adapter / controller wiring (`WorkspaceRegistryHost` impl + `Feature::register`) | request-response bridge + scheduler registration | `adapter/registry.rs` (`registry_mut` `:276-278`, `registry_enabled` `:292-294`, `Feature::register` `:524-572`) + `location_missing/mod.rs:554-561` (`add_close`) | exact (self-pattern) | 8A `mod probe;`/slot/close/probe impl; 8B health `stamp`: 573 → target `<=645`, hard `<=760` |
| `app/stories/shell/workspace_registry.rs` | Story component / fixture harness | event-driven (`Trigger::key`) + render transform | `app/stories/shell/workspace_registry.rs` (variant 7 wiring `:26,181,338,342,541-543`) | exact (self-pattern) | 8B ONLY: 693 → **696** (+3 net; target `<=700`, **hard `<=720`**); no `cargo fmt` |
| `app/stories/shell/workspace_registry/v11.rs` | Story component helpers (pure trace + fixture preview) | transform (`availability_step` trace) + render transform (`El`) + event-driven `'p'` stage | `app/stories/shell/workspace_registry.rs` (tracked parent Story harness; plus current working-tree `v11.rs` variant-7 helpers modified in place — untracked Phase-7 source mandated by `ROADMAP.md:154,157`, never staged) | exact (self-pattern inside file + tracked parent) | 8B ONLY: 421 → compact variant 7 to ~275–300, then add variant 8 to **goal `<=400` / phase check `<=430`**, shared hard **`<=520`** forever; no `cargo fmt` |
| `i18n/en.json` | config (locale catalog) | CRUD (static key-value string lookup) | `i18n/en.json` (`rune.registry.*` `:895-914`, dotted-child precedent `:895-896`) | exact | 8B ONLY: insert 2 keys after `:902` |
| `i18n/zh.json` | config (locale catalog) | CRUD (static key-value string lookup) | `i18n/zh.json` (`rune.registry.*` `:620-639`) | exact | 8B ONLY: insert 2 keys after `:627` |

---

## 2. Pattern Assignments

### 2.1 `packages/desktop/features/workspace-registry/src/availability.rs` (**new**, service / pure machine + runtime driver, event-driven + transform)

**Analog:** `packages/desktop/features/workspace-registry/src/scroll.rs` (secondary compact-style analog: `packages/desktop/apps/desktop/src/session/pages/worker/pool.rs:27-57`)

**Module doc & imports pattern** (`features/workspace-registry/src/scroll.rs:1-12` — pure boundary stated up front, `rune::{... Tx, WakeKey}` via `rune` facade, NO `rune_core` or `futures` crate):
```rust
//! Explicit directory availability state machine (REG-10) and once-per-frame edge runner.
//! Transition logic is pure: `availability_step` reads only `state`, the event payload and logical
//! `now`, and returns effects. `poll` executes effects after dropping `RefCell` borrows.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use opencode_kit::servers::{ServerKey, ServerScope};
use rune::{Tx, WakeKey};

use crate::host::WorkspaceRegistryHost;
use crate::path::directory_key;
use crate::state::Phase;
```
- Do NOT import `opencode_kit::client::Server`, `ureq`, `std::fs`, `std::thread`, `std::time` (`Instant`/`SystemTime` banned on wasm; `clippy.toml:3` bans `SystemTime::now`). `WireError` import is ONLY needed if planner overrides §0.1 to put `classify_probe_answer` in feature — default recommendation keeps `WireError` in adapter `probe.rs` so `availability.rs` needs zero `WireError` import.
- `ServerKey` used in `ProbeItem::{FetchL, Row}` (`08-RESEARCH.md:743-755`), `ServerScope` in `ProbeTag` and `BeginRound`.

**Explicit machine enum & compact pure transition pattern** (`features/workspace-registry/src/scroll.rs:19-37,66-115` and `features/workspace-registry/src/state.rs:233-265` `std::mem::take` match):
```rust
/// Pure machine event; time always comes from the event payload in logical seconds.
#[derive(Clone, Debug, PartialEq)]
pub enum AvailabilityEvent {
    BeginRound { scope: ServerScope, generation: u64, batch_epoch: u64, rows: Vec<(String, String)>, now: f64 },
    EnqueueRow { key: String, directory: String, now: f64 },
    Complete { tag: ProbeTag, key: String, answer: ProbeAnswer, now: f64 },
    Tick { now: f64 },
    Invalidate,
    SessionChanged, // unit variant — CONTEXT:119 (never add `now` here)
}
```
Follow `08-RESEARCH.md` §2.4 exact event/effect field names where already hand-traced against the 4 Story summaries (`08-RESEARCH.md:772` onward): `BeginRound`, `Complete { tag, key, answer, now }`, `Tick { now }`, `Invalidate`, `SessionChanged`, plus `EnqueueRow` (verify exact `EnqueueRow` fields against `08-RESEARCH.md` event enum around lines 690–724 when writing plan — CONTEXT:37 names `AvailabilityEvent::EnqueueRow` for add/restore single-row enqueue; include `now` if the locked RESEARCH variant carries `now`, and keep Story pure scripts unaffected by never emitting `EnqueueRow` in scripts 1–4). Keep pure step idioms from `scroll.rs:101-123` (`match event { ... => { if ... { return vec![...]; } Vec::new() } }`), early returns over `else` chains, `const` over `let mut` where possible.

**Compact formatting reference that passes clippy `-D warnings`** (`apps/desktop/src/session/pages/worker/pool.rs:27-34,40-50`):
```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum WorkerPoolState { #[default] Dormant, Active { live: usize, idle: usize } }
// ...
match (*state, event) {
    (S::Dormant, E::Demand(n)) if n > 0 => { ... }
```
- Use deterministic `BTreeMap`/`BTreeSet`/`VecDeque` (never `HashMap` iteration to produce `StartProbe` order — `08-UI-SPEC.md:566`); `queue` order follows `rows` input order.
- `row_attempt` mints deterministically via `wrapping_add(1).max(1)` (`08-UI-SPEC.md:566`, matching `lib.rs`/`actions.rs` generation counters `wrapping_add(1).max(1)` at `actions.rs:90`).
- `in_flight` promotion cap: `while state.in_flight.len() < MAX_CONCURRENT_PROBES { ... }` (`MAX_CONCURRENT_PROBES: usize = 4`, `08-RESEARCH.md:559,1769`). `BeginRound` emits `StartProbe` directly for up to 4 slots (Story scripts 1–4 hand-traced to `08-UI-SPEC.md:558-561` expected summaries).
- Pure `AvailabilityState` query methods required by Story: `pub fn in_flight_count(&self) -> usize`, `pub fn queued_count(&self) -> usize`, `pub fn row_forces_closed(&self, key: &str) -> bool` (`08-UI-SPEC.md:543`); `AvailabilityState` implements `Default` + `Clone + Debug + PartialEq` and keeps collection fields private (`08-UI-SPEC.md:542`). `seed_row` (`pub(crate)`) upserts a single `(key, RowAvailability)` without touching other rows (used by `seed_availability_for_fixture`, see `08-RESEARCH.md:1207`). `clear_rows` (`pub(crate)`) empties `rows` on scope leave / mode-off (`08-RESEARCH.md:1779`).

**Runtime `ScopeAvailability` wrapper + `Default` (explicit `ScopeCycle` state machine, no bool-encoded phase)**:
`ScopeCycle::{Idle(RoundTarget), FetchingL { generation: u64, batch_epoch: u64, target: RoundTarget, deadline: f64 }, ReadyL { l: String, generation: u64, batch_epoch: u64 }, LFailed, Fixture}` (exact variant payload shapes from `08-RESEARCH.md` §2.4 `ScopeCycle` block — keep `Idle(RoundTarget::AllVisible)` as `Default` per `08-CONTEXT.md:12,92` and `08-RESEARCH.md:532`).
- `ScopeCycle` and `ScopeAvailability` are `pub(crate)` (never in `pub` trait signatures or crate-root `pub use`, avoiding `private_interfaces`, `08-RESEARCH.md:507`).
- Fields on `ScopeAvailability` (keep minimal): `machine: AvailabilityState`, `cycle: ScopeCycle`, `active_l: String` (`String::new()` on non-`ReadyL`), `pending_single: VecDeque<(String, String)>` (`(dir_key, exact_directory)` deduped), `batch_counter: u64` (`mint_batch_epoch()` `wrapping_add(1).max(1)`), `armed_l_wake: Option<f64>` only if driver needs `FetchingL` one-shot backstop dedup (`08-RESEARCH.md:1801`).
- `ScopeCycle::Fixture` is an explicit enum variant (NOT a `bool`), set ONLY by `seed_availability_for_fixture`; `poll` returns `false` early on `Fixture` or `!host.registry_enabled() || !host.is_live()` so Story fixture seed is never overwritten by `after_stream` (`08-UI-SPEC.md:410,521`).

**Edge runner (`drain`/`poll`) borrow-and-effect pattern** (`features/workspace-registry/src/scroll.rs:282-335,361-375` — copy the scoped borrow → effects-outside-block structure):
```rust
pub(crate) fn drain(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if host.registry().pending_scroll_wake_cancel.replace(false) {
        tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY);
    }
    if !host.registry_enabled() {
        let mut q = host.registry().scroll_inbox.borrow_mut();
        q.clear();
        return false;
    }
    // ...
    let (effects, saw_rendered, still_restoring) = {
        let mut effects: Vec<ScrollEffect> = Vec::new();
        // ...
        let state = host.registry();
        let Some(ss) = state.scopes.get(&active_scope) else {
            return false;
        };
        let mut m = ss.scroll.borrow_mut();
        // ... pure steps collect into `effects` ...
        (effects, saw_rendered, matches!(m.phase, ScrollPhase::Restoring { .. }))
    }; // ALL RefCell borrows dropped HERE before host/Tx effects below
```
Copy this shape for `pub(crate) fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool`:
1. Flush pending wake cancel on real `tx` first (mirror `scroll.rs:283-285` with `PROBE_WAKE_KEY` — AND also flush in `lib.rs` `after_stream` early-return arms so mode-off/missing-doc paths never drop it).
2. Early return `false` when `!host.registry_enabled()` or `!host.is_live()` (Story/fixture zero network, zero threads) or active scope `ScopeState` missing / `!matches!(ss.phase, Phase::Ready(_))` (strict `Phase::Ready`, because `Phase::document()` also returns `Some` for `Booted`/`BootedDirty` at `state.rs:28-33` — `08-RESEARCH.md:1818`). Check `ScopeCycle::Fixture` before any cycle transition and return `false`.
3. Drain `host.drain_probe_completions()` into a local `Vec<ProbeCompletion>` via `host.registry()` read scope, fold events through `availability_step` inside a scoped `ss.availability.borrow_mut()` block, compute `before_closed` / `after_closed` for currently `doc.visible()` `dir_key`s, collect `StartProbe` items → `ProbeBatch` (`ProbeControl::Enabled`), collect desired wake `Option<f64>` from `WakeAt`/`CancelWake` effects + `FetchingL` one-shot deadline (`now + 12.0` backstop only, never repeating).
4. **Outside** all `RefCell` borrows: send `host.run_probe_work(batch)` batches (control `CancelQueued`/`Disabled` first if emitted, then `Enabled`), execute `tx.cancel_wake(PROBE_WAKE_KEY)` / `tx.wake_at_key(PROBE_WAKE_KEY, due)` on real `tx` ONLY when armed deadline actually changed (`WakeAt` when non-None, single `CancelWake` when transitioning to None — zero idle wake/polling, `08-RESEARCH.md:1798-1801`).
5. **Commit slot at most once and ONLY when visible `forces_closed` changed:** `if forces_closed_changed { let _ = host.registry_mut(); }` — verified zero storage/phase/`to_json` effect (see Shared Pattern §3.4 with `slots.rs:331-336` and `actions.rs:252-254` proof). Never touch `scope_state.phase`, never call `apply_change`/`storage_write_json`/`set_expanded`/`sync_spelling` from availability code.

**Trigger & fixture helpers in `availability.rs`** (each `pub(crate)` except exported `seed_availability_for_fixture`; each called from real feature sites so `dead_code` stays silent):
- `request_reconnect_round(sa: &mut ScopeAvailability)` — calls `availability_step(&mut sa.machine, AvailabilityEvent::Invalidate)`, sets `sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible)` (preserves settled `machine.rows` priors so next `BeginRound` carries `last` — do NOT `clear_rows()` on reconnect), keeps `active_l` cleared. Called from `sessions.rs:272-283` existing `registry_mut` block (`08-RESEARCH.md:1826`).
- `request_added_row(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, directory: &str)` — guard `host.registry_enabled() && host.is_live()`, non-empty `key = directory_key(directory, host.host_platform())`; push untrimmed `directory` into `sa.pending_single` (dedup by `key`) via `host.registry()` `RefCell` borrow (zero `registry_mut`), if `LFailed` move `cycle` to `Idle(RoundTarget::SingleRows)`; never overwrite `Fixture`. `poll` later dispatches single-row enqueue through `ReadyL` without touching existing rows' settled states (`08-RESEARCH.md:1827`).
- `on_scope_leave(host: &mut dyn WorkspaceRegistryHost)` (or `(host, tx)` setting pending cancel flag — see §3.3): clears all `ScopeState.availability` via `invalidate_scope_availability` (machine `Invalidate` + `clear_rows` + `cycle = Idle(AllVisible)` + `pending_single.clear()` + `active_l.clear()` — pure interior `RefCell`, zero `registry_mut` bump, zero storage I/O) + `host.registry().pending_probe_wake_cancel.set(true)` + `host.run_probe_work(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() })`. **Use `pending_probe_wake_cancel.set(true)` rather than `tx.cancel_wake` directly inside helpers reachable from `prepare`'s `Tx::default()`** (see §3.3).
- `on_mode_disabled_cleanup(host: &mut dyn WorkspaceRegistryHost)` — same `invalidate_scope_availability` on each scope + `pending_probe_wake_cancel.set(true)` + `host.run_probe_work(ProbeBatch { control: ProbeControl::Disabled, items: Vec::new() })` (sets adapter pool `enabled=false` and clears unstarted queue, `08-RESEARCH.md:1828`).
- `seed_availability_for_fixture(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, rows: Vec<(String, RowAvailability)>) -> bool`:
  - Guard `if host.persists() || host.registry().scopes.get(scope).is_none() { return false; }` (`08-RESEARCH.md:1206`).
  - Compute `before` visible `forces_closed` vector from current machine, upsert `seed_row` for each `(key, row)` inside scoped `borrow_mut`, set `cycle = ScopeCycle::Fixture`, `pending_single.clear()`, `active_l.clear()` (and machine `Invalidate` to clear any queue/`in_flight`, ignoring its `CancelWake` effect since fixture never armed `PROBE_WAKE_KEY`), compute `after` visible `forces_closed` vector after borrow drops; if `before != after` do one in-memory `let _ = host.registry_mut();` (zero `to_json`/storage write since `persists()==false` and doc untouched), return `changed` (`08-RESEARCH.md:1207`).
  - Remember: `seed_row` upserts per key (do NOT wipe unpassed keys inside `seed_availability_for_fixture` itself unless intended — `v11::seed_fixture` passes all 4 rows at seed; `apply_avl_stage` can then pass `vec![(k0_key, stage_row)]` to update only `k0` while leaving `k1..k3` untouched per `08-UI-SPEC.md:529`).

**Pure DTO & type exports block (mirror `lib.rs` `pub use scroll::{...}` style):**
- `lib.rs` `pub use availability::{...}` MUST include every `pub` item Story or `host.rs` needs and that is not `pub(crate)`:
  `KnownAvailability, RowAvailability, ProbeAnswer, ProbeFailKind, ProbeTag, AvailabilityState, AvailabilityEvent, AvailabilityEffect, ProbeControl, ProbeBatch, ProbeItem, ProbeCompletion, availability_step, seed_availability_for_fixture` (and `MAX_CONCURRENT_PROBES` if declared `pub` — or keep `MAX_CONCURRENT_PROBES` `pub(crate)` and used inside `promote`; `PROBE_WAKE_KEY` stays `pub(crate)` per `08-RESEARCH.md:564,1813`).
- All 7 `ProbeFailKind` variants (`Timeout, Transport, Auth, Forbidden, ServerError, BadBody, Other`) are constructed in adapter `probe.rs` (not in feature crate!) — **CRITICAL `dead_code` CHECK**: `ProbeFailKind` is re-exported at crate root via `pub use` and referenced in `pub enum ProbeAnswer::Inconclusive(ProbeFailKind)`, so crate-root `pub` visibility exempts its variants from feature `dead_code` even when constructed in adapter (`08-RESEARCH.md:508` reasoning). Still, double-check `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` after 8A.
- Pure error/cancel rules inside `availability_step`:
  - `Complete` applies ONLY when `tag.scope == state.scope`, `tag.generation == state.generation`, `tag.batch_epoch == state.batch_epoch`, `state.in_flight.get(&key)` has matching `flight.tag == tag` (compares `row_attempt` too since `ProbeTag` derives `PartialEq`) and row still present — otherwise return `Vec::new()` with **zero field mutation** (Story script 3 checks `st == before && fx.is_empty()`).
  - `Tick { now }` only releases `in_flight` entries with fixed `flight.deadline <= now` into `Inconclusive { kind: ProbeFailKind::Timeout, last: prior }` and promotes queued replacements; idle `Tick` returns `vec![]` unchanged (`08-UI-SPEC.md:403`).
  - `SessionChanged` and unknown/duplicate `EnqueueRow` return `Vec::new()` with zero probe start.
  - `AvailabilityEffect` has **exactly 3 variants**: `StartProbe { key: String, directory: String, tag: ProbeTag }`, `WakeAt(f64)`, `CancelWake` (`08-UI-SPEC.md:550`).

---

### 2.2 `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` (**new**, service / adapter transport + K=4 pools, request-response + bounded worker queue)

**Primary analogs:**
- Native threads/Condvar/poison/catch_unwind: `packages/desktop/apps/desktop/src/session/pages/worker/pool.rs`
- RAII fallback + waker delivery + `block_on_fast` HTTP on worker: `packages/desktop/features/files/src/ops.rs` + `packages/desktop/apps/desktop/src/workspace/servers/health.rs`
- HTTP/auth/WireError/encoding primitives: `crates/opencode-kit` (`http.rs`, `wire_error.rs`, `async_task.rs`) + `crates/opencode-search/src/query.rs`

**Imports & crate/module visibility pattern** (`apps/desktop/src/session/pages/worker/pool.rs:4-10`, `features/files/src/ops.rs:4-7` — std sync, explicit imports, no `use crate::*;`, no `rune_core`, no `futures`):
```rust
//! Adapter-only REG-10 probe transport and fixed K=4 worker pool/lanes.
//! Resolved `Server` handles and HTTP errors stay inside this module and never cross the host trait.

use std::cell::RefCell;
use std::collections::{BTreeSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use opencode_feature_workspace_registry::{
    ProbeAnswer, ProbeBatch, ProbeCompletion, ProbeControl, ProbeFailKind, ProbeItem, ProbeTag,
};
use opencode_kernel::{AppEnv, Slot};
use opencode_kit::client::Server;
use opencode_kit::servers::ServerKey;
use opencode_kit::wire_error::WireKind;

use crate::App;
```
- Gate target-specific imports/functions with `#[cfg(not(target_arch = "wasm32"))]` (`std::sync::Condvar`, `std::thread`, `std::task::Waker` lane loops) and `#[cfg(target_arch = "wasm32")]` (`wasm_bindgen_futures`, lane `poll_fn` helpers, optional `ureq_web`) so `web-clock.ts` and wasm build never see native-only items (`08-RESEARCH.md:103-104,506`). `Duration` (`std::time::Duration`) is allowed on both targets (`web-clock.ts` only rejects `Instant` and `SystemTime::now` — `packages/desktop/AGENTS.md:44`).
- `pub(super) static PROBE_POOL: Slot<ProbePoolSlot> = Slot::new();` (private `static PROBE_POOL` also works from parent `registry.rs` by Rust module privacy, `pub(super)` is explicit). `ProbePoolSlot` holds `inner: RefCell<Option<Arc<PoolShared>>>` (or per-target handle struct inside `RefCell`) and `Default` (`Slot` default seeding? — verify: `builder.register_slot(&SLOT)` registers an **unpopulated** slot unless `T: Default` inserted via `get_or_default*` — check `StateSlots::get` docs at `slots.rs:323-328`: "Panics if `slot` has not been registered in this `StateSlots`" and `register_slot` registers slot metadata; **safer pattern:** access `PROBE_POOL` via `app.kernel.slots.get_or_default_untracked(&PROBE_POOL)`? — that needs `&mut StateSlots`. With `&App` in `run_work(&self)`/`drain_done(&self)` use `app.kernel.slots.try_untracked(&PROBE_POOL)` (`slots.rs:395-397`)! If `try_untracked` returns `None` because slot value wasn't inserted, handle gracefully — see registration note below).

**Slot registration seeding — verified at `crates/opencode-kernel/src/lib.rs:252-256`:**
`pub fn register_slot<T: Default + 'static>(&mut self, slot: &'static Slot<T>) -> &mut Self` calls `self.kernel.slots.insert(slot, T::default());` before the window starts. Therefore **`ProbePoolSlot` must implement `Default`** (e.g. `#[derive(Default)] struct ProbePoolSlot { inner: RefCell<Option<...>> }` since `RefCell<Option<_>>: Default`). Once `builder.register_slot(&probe::PROBE_POOL)` runs in `registry.rs:525` vicinity, `app.kernel.slots.untracked(&PROBE_POOL)` / `try_untracked(&PROBE_POOL)` (`slots.rs:390-397`) always find the seeded value and never panic.

**Native worker spawn & stack size pattern — copy from `pool.rs:16-19,112-132` WITH selective omissions:**
```rust
// pool.rs:16-19 — copy stack sizing so ureq + rustls + serde_json have dev/release stack headroom:
#[cfg(debug_assertions)]
const WORKER_STACK_BYTES: usize = 2 * 1024 * 1024;
#[cfg(not(debug_assertions))]
const WORKER_STACK_BYTES: usize = 1024 * 1024;
```
```rust
// pool.rs:116-131 — copy Builder::new().name(...).stack_size(...).spawn(...) + explicit Err handling + lock recovery:
if let Err(e) = std::thread::Builder::new()
    .name(name.clone())
    .stack_size(WORKER_STACK_BYTES)
    .spawn(move || worker_loop(foreground))
{
    eprintln!("opencode-rune: couldn't spawn {name} thread: {e}");
    let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner);
    // ... mark lane spawn failed ...
    pool.cv.notify_all();
}
```
- **DO NOT COPY from `pool.rs`:** `rune::task::spawn_after` retry timer at `pool.rs:133-141` (probe forbids retry timers), `wait_timeout` + `IDLE_EXIT_DELAY` + `Instant` idle retirement at `pool.rs:24,315-380` (probe workers are fixed 4 resident threads for window lifetime, blocking on **untimed** `cv.wait(state)` predicate loop, exiting only when pool status != Running, zero `rune::time::Instant` / `now()` imports needed).
- Partial spawn failure (`08-CONTEXT.md:41`): spawn loop creates up to 4 threads once per live window; if `.spawn(...)` returns `Err` for index `i`, mark pool `Failed` (or record spawned count `0..=i` and mark `Failed` so remaining unstarted threads that DID spawn exit cleanly via shared `Running` → `Failed` status transition + `cv.notify_all()`), park no half-initialized worker logic, never panic. Thread loop predicate checks shared status enum (`enum PoolStatus { Running, Closed, Failed }` inside `Mutex<PoolState>` — explicit state machine, not bool soup). On failure, queued unstarted items are discarded or completed `Inconclusive` so feature `in_flight` never hangs (machine 12s logical deadline is backstop anyway).

**Native Condvar worker loop & HTTP execution pattern — synthesize `pool.rs:328-399` (loop/catch_unwind) + `health.rs:786-788` (`block_on_fast`) + `async_task.rs:44-57`:**
- Copy lock discipline from `pool.rs:335,380`: `.lock().unwrap_or_else(PoisonError::into_inner)` on both `Mutex::lock` and `Condvar::wait` — **zero `.unwrap()` on locks** (`unwrap_used = "warn"` becomes error under `-D warnings`).
- Wait predicate loop (untimed):
  - `let mut guard = shared.state.lock().unwrap_or_else(PoisonError::into_inner);`
  - inner `while` loop: if `guard.status != PoolStatus::Running` { `return;` } ; if let Some(job) = `guard.queue.pop_front()` (also check job's pool `queue_epoch == guard.epoch` and `guard.enabled` — skip stale-epoch or disabled jobs before HTTP, `08-RESEARCH.md:1828`) { `break job;` } ; `guard = cv.wait(guard).unwrap_or_else(PoisonError::into_inner);`
  - **All `MutexGuard` bindings are scoped inside `{ ... }` or shadowed and dropped before leaving the block** (`pool.rs:334-384` block pattern). Worker thread captures `Arc<PoolShared>` (and resolved work params or resolves `Server` — see below).
- **Critical thread-affinity constraint on `probe_client`:**
  `probe_client(app: &App, server_key: &ServerKey) -> Option<Server>` takes `&App`, which is **NOT `Send`** (`App` holds `Rc`/`RefCell` UI state). Native worker threads **cannot capture `Arc<App>` or call `probe_client(&App, ...)` off the UI thread**!
  **Copy `health.rs:737-742,760` pattern instead** — resolve `Server` (or `ServerConn`) on the **UI thread** when `run_work` builds adapter jobs and move only `Server` (proven `Clone` + `Send + 'static` per `08-RESEARCH.md:1226-1228`: `Server` wraps `String`, `Option<String>`, `Arc<str>`, `Arc<OnceLock<...>>`, `Arc<TransportState>`) or `ServerKey` + resolved handle into the worker job struct:
  - Look at `health.rs:741-760`: UI side resolves `let server = super::registry::server_for(&conn)?;` (`health.rs:742`) BEFORE spawning/moving into background closure (`health.rs:760-765` moves `server` by value into worker closure; `health.rs:786-788` then runs `block_on_fast` HTTP on that worker thread). Also `Server` inside `health.rs` is resolved per job before dispatch.
  - So `probe_client(app: &App, server_key: &ServerKey) -> Option<Server>` (private `fn` in `probe.rs`) IS called in adapter `run_work(app: &App, batch: ProbeBatch)` on the UI thread when converting `ProbeItem::{FetchL, Row}` into internal native/wasm jobs (or `probe_client` result resolved for each `FetchL`/`Row` item right there and `Server` clone moved into job). This keeps `Server` off `host.rs` and off thread boundaries except as owned `Server` values, and means when `probe_client` returns `None` you can **immediately push a fallback `ProbeCompletion`** into `done` (and wake waker) without spawning threads at all!
  - **Double guard for Story/headless lazy thread spawn:** in `run_work`, check `if !app.is_live() { ... return; }` (`App::is_live` / `AppEnv::is_live` at `kernel.rs:185`, `app.rs:592`) and `if matches!(app.source..., Source::Fixture)` via `app.is_live()` before `ensure_pool_started` lazy-spawns threads/lanes — `Source::Fixture` yields `app.is_live() == false` (`app.rs:592`, `kernel.rs:15-18`), so fixture runs never spawn OS threads (`08-CONTEXT.md:59`).
- Per-job execution on native worker thread with panic/early-exit fallback:
  - Prebuild fallback `ProbeCompletion` (`ProbeCompletion::Row { tag: tag.clone(), key: key.clone(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::Transport) }` for `Row`; `ProbeCompletion::LResolved { batch_epoch, directories: Vec::new() }` for `FetchL` — empty `directories` maps to `LFailed`/`Inconclusive`, never `Available`).
  - Wrap job body in `catch_unwind(AssertUnwindSafe(|| { ... }))` per `pool.rs:389-391` so a single job panic never kills a resident thread (keeps exactly 4 threads alive), AND arm a RAII `Drop` guard (like `DirBatchGuard`) holding `Option<ProbeCompletion>` fallback that pushes into `done` and wakes waker if job scope exits before normal completion replaces `guard.completion = None`. Pure RAII `Drop` needs NO `UnwindSafe` bound (`ops.rs:49-58`).
  - Panic profile verified: `packages/desktop/Cargo.toml` `[profile.dev]` (`:172-173`), `[profile.release]` (`:405-408`) and all custom profiles (`:414-436`) have **NO `panic =` override** → Cargo default `panic = "unwind"` in dev and release. Still document machine 12s logical fallback deadline as independent backstop.
  - Inside native HTTP closure:
    - `FetchL`: `block_on_fast(server.get_json_within_with("/api/debug/location", Duration::from_secs(10), decode_debug_location_dirs))` → `Ok(dirs)` sorted/deduped/non-empty `L` selection: decode closure collects non-empty `directory` strings (`08-RESEARCH.md:238-251`), then sort `dirs.sort(); dirs.dedup();` (deterministic byte order, no `.trim()`) and pass `directories` in `ProbeCompletion::LResolved { batch_epoch, directories: dirs }` (feature `poll` picks `dirs.first().cloned()` — or adapter picks `[dirs.first().cloned()]` non-empty deterministic `L` so feature gets exactly 0 or 1 `L` candidate per `08-CONTEXT.md:34`; **choose one owner of "pick one deterministic L" — recommend adapter returns sorted+deduped non-empty `Vec<String>` in `LResolved.directories` and feature `poll` takes `.first().cloned()` when non-empty, else `LFailed`** — document this exact contract in plan so both sides agree).
    - `Row`: build URL `format!("/api/fs/list?location%5Bdirectory%5D={}&path={}", percent_encode(&l), percent_encode(&directory))` (never trim `l` or `directory`, never pass `key`/`dir_key` as `path` — `08-RESEARCH.md:479`), call `block_on_fast(server.get_json_within_with(&url, Duration::from_secs(10), decode_fs_list))` and map to `ProbeAnswer` via private `classify(...)` before storing in `ProbeCompletion` (`WireError` dropped inside job scope, never retained in `done` or logs, never `eprintln!("{:?}", err)`).

**RAII fallback + waker delivery pattern — copy `features/files/src/ops.rs:41-58` and `health.rs:617-625`:**
```rust
// ops.rs:43-58 — verbatim structure to copy (swap mpsc::Sender for Arc<Mutex<Vec<ProbeCompletion>>>):
struct DirBatchGuard {
    sender: std::sync::mpsc::Sender<DirBatch>,
    waker: Option<rune::Waker>,
    pending: Option<DirBatch>,
}

impl Drop for DirBatchGuard {
    fn drop(&mut self) {
        if let Some(batch) = self.pending.take()
            && self.sender.send(batch).is_ok()
            && let Some(w) = self.waker.take()
        {
            w();
        }
    }
}
```
```rust
// health.rs:617-625 — waker invoked AFTER delivery, never while holding a lock:
fn deliver(send: &Sender<Answer>, has_answers: &AtomicBool, wake: Option<&rune::Waker>, answer: Answer) {
    if send.send(answer).is_ok() {
        has_answers.store(true, Ordering::Release);
    }
    if let Some(w) = wake {
        w();
    }
}
```
Adapted `ProbeReplyGuard` (in `probe.rs`):
- Fields: `done: Arc<Mutex<Vec<ProbeCompletion>>>`, `waker: Option<rune::Waker>` (obtained via `app.waker()` — `AppEnv::waker` at `opencode-kernel/src/host.rs:53-55`, `App` override at `apps/desktop/src/kernel.rs:188` returns `Option<rune::Waker>` where `rune::Waker = Arc<dyn Fn() + Send + Sync>`), `pending: Option<ProbeCompletion>` initialized to `Some(fallback_inconclusive_completion)`.
- Completion method `fn finish(mut self, answer: ProbeCompletion)` (or normal block): lock `done` in a standalone `let` block `{ let mut q = self.done.lock().unwrap_or_else(PoisonError::into_inner); q.push(real_completion); }` — **block ends and `MutexGuard` drops here**, then `self.pending = None;` and `if let Some(w) = &self.waker { w(); }` (`w()` called with no lock held).
- `impl Drop` fallback: `if let Some(fallback) = self.pending.take()` → same `{ lock; push; }` block → `if let Some(w) = &self.waker { w(); }`. Every popped `ProbeItem` produces **exactly one** `ProbeCompletion` on every path (HTTP `Ok`, `Err`, decode failure, early `return` when `!probe_client`/disabled, panic unwind, normal scope drop) — never silently drop a job and rely on 12s timer.
- `drain_done(app: &App) -> Vec<ProbeCompletion>`: get pool handle via `slots` (no lock on slot), `let mut q = done.lock().unwrap_or_else(PoisonError::into_inner);` `std::mem::take(&mut *q)` (leaves fresh `Vec` so capacity 0 retained automatically — `08-RESEARCH.md:1782`), guard drops at end of block, return `Vec`. No waker needed on drain (caller is already running on UI thread frame).

**Private `probe_client(app: &App, server_key: &ServerKey) -> Option<Server>` — verified current-source resolution chain** (never `Server::new`, never `encode_component`, never reverse-map `ServerScope` strings to `ServerKey`):
- Never call `Server::new(...)`: `clippy.toml:2` disallows `std::env::var` (`-D warnings` via `Cargo.toml:456` `disallowed_methods = "warn"`) and `Server::new` reads `OPENCODE_SERVER_PASSWORD` (`08-RESEARCH.md:102`), breaking per-server credentials.
- Resolve in this exact order (verified signatures in Shared Pattern §3.7):
  1. `if !app.is_live() || crate::servers::runtime::signed_out(server_key)` → `return None;` (`app.rs:592` `live()`, `runtime.rs:378` `signed_out`).
  2. Active live server: if `let Some(live) = app.live_server_cloned()` (`kernel.rs:21-23` returns `Some` only for `Source::Live`, `None` for `Fixture`), check `app.active_server()`? For adapter `&App` use active server key via `crate::servers::runtime::active(app)` (returns `&ServerKey`, precedent `registry.rs:80,288-289`) — if `server_key == active_key || crate::servers::runtime::same_peer_key(server_key, active_key)` (`runtime.rs:313`) and `!signed_out(server_key)`, return `Some(live)` (`with_scope` optional — HTTP-inert when `location[directory]` query present, `08-CONTEXT.md:85`).
  3. Own local/sidecar server: `crate::servers::runtime::own_server()` (`runtime.rs:201` `pub fn own_server() -> Option<Server>`) — match sidecar/local alias keys via `same_peer_key` or `server_key.is_sidecar()` / `ServerScope` matching used by runtime (check how `runtime` keys `own_server` — `active(app)` + `same_peer_key` covers active sidecar; for explicit sidecar `server_key.is_sidecar()` handle consistently with `health.rs` or `registry::server_for` builtin branch `servers/registry.rs:545-547` which maps builtin conn to `own_server().map(|s| s.with_scope(key.as_str()))` — reusing `registry::server_for` via `registry::list(app)` at step 4 already covers builtin `conn.builtin()` cleanly!).
  4. Registry entries: `for entry in crate::servers::registry::list(app)` (re-exported at `servers/registry.rs:18-22` → `registry_list(s: &App) -> Vec<registry::Entry>` at `servers/adapter.rs:686-688`; `entry.key()` at `servers/registry.rs:32-35` returns `conn.key()`): if `!entry_signed_out` and (`entry.key() == *server_key` or `crate::servers::runtime::same_peer_key(&entry.key(), server_key)`), return `crate::servers::registry::server_for(&entry.conn)` (`servers/registry.rs:543-569` — attaches auth via `http.apply_auth(...)`, `.with_scope(key.as_str())`, `.with_remote_files()` when non-local). Note `server_for` returns `Option<Server>` (`None` for non-builtin `conn.http() == None`) → propagate `None` cleanly.
  - Also cross-check signed-out peer aliases like `location_missing/split/pending.rs:279-286` `server_key_allowed` if desired (checks `l.signed_out || signed_out(&l.key)` on `crate::servers::runtime::listed()` — `Listed` fields `pub key`, `pub signed_out` at `runtime.rs:57-68`). Simple `signed_out(server_key)` + `signed_out(&entry.key())` is sufficient and compact.
  - **Never branch probe transport on `server.is_local()` or `ServerScope::LOCAL`** (`08-CONTEXT.md:85`, `08-RESEARCH.md` §3.4: loopback explicit `--server` and Web main server also report `is_local() == true`).

**Decode closures & URL encoding (verbatim pure parsers from `08-RESEARCH.md:226-251` — cfg-free, both targets):**
```rust
fn decode_fs_list(bytes: &[u8]) -> Result<Option<usize>, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "invalid json".to_owned())?;
    if value.get("data").is_some_and(serde_json::Value::is_array) {
        return Ok(Some(1)); // data=[] empty dir ALSO returns Some(1) -> Available
    }
    Err("missing data array".to_owned())
}

fn decode_debug_location_dirs(bytes: &[u8]) -> Result<Vec<String>, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "invalid json".to_owned())?;
    let arr = value.as_array().ok_or_else(|| "not array".to_owned())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(dir) = item.get("directory").and_then(serde_json::Value::as_str)
            && !dir.is_empty()
        {
            out.push(dir.to_owned());
        }
    }
    Ok(out)
}
```
- Edition 2024 `let` chains supported (`08-RESEARCH.md:253`, `packages/desktop/Cargo.toml` edition `"2024"`; precedent `sessions.rs:252` `if old_visible && let Some(old) = old_key`).
- `T = Option<usize>` and `T = Vec<String>` both implement `Default` (`08-RESEARCH.md:225,237`) satisfying `get_json_within_with<T: Default>` (`http.rs:507`).
- Why `Ok(None)` on 204/empty JSON body: `finish_json_body` maps `PreparedJson::Empty` to `T::default()` (`None` for `Option<usize>`) — classified as `Inconclusive(BadBody)`, NEVER `Available` (`08-RESEARCH.md:220`). Decode `Err(String)` becomes `WireKind::NotOpenCode` (not `Status`) → `Inconclusive(BadBody)` (`08-RESEARCH.md:220`).
- `percent_encode` from `opencode_search::query::percent_encode` (`crates/opencode-search/src/query.rs:11-26` — RFC 3986 unreserved `A-Za-z0-9-._~` only, uppercase hex; `opencode-search` direct dep at `apps/desktop/Cargo.toml:96`) OR `crate::switcher::encode` (`apps/desktop/src/workspace/search/switcher.rs:12-15` re-export of `features/switcher/src/lib.rs:554-556` which is verbatim `opencode_search::query::percent_encode(s)`). Use `opencode_search::query::percent_encode` directly in `probe.rs` (unambiguous, zero feature dependency coupling). Bracket query key `location%5Bdirectory%5D=` format precedent: `location_missing/mod.rs:377` (`format!("/api/location?location%5Bdirectory%5D={}", ...)` — copy the **encoding format only**, NEVER its `/api/location` path or `job_async` dispatch).
- NEVER call `list_server_dir` / `list_entries` / `machine_files` (reads/writes shared 120s/300s negative cache and loses `_tag`) or bare `/api/location` or `/api/location/reload` or `DELETE /api/debug/location` or `/api/debug/heap-dump` (`08-CONTEXT.md:33-34`, `08-RESEARCH.md:114`).

**Strict classification (`classify` private fn in `probe.rs` — verbatim match from `08-RESEARCH.md:281-315`):**
```rust
// DC-07: ONLY 404 with tag == Some("FileNotFoundError") -> Missing. Everything else -> Inconclusive.
match err.kind {
    WireKind::Status { status: 404, tag, .. } if tag.as_deref() == Some("FileNotFoundError") => ProbeAnswer::Missing,
    WireKind::TimedOut => ProbeAnswer::Inconclusive(ProbeFailKind::Timeout),
    WireKind::Status { status: 401, .. } => ProbeAnswer::Inconclusive(ProbeFailKind::Auth),
    WireKind::Status { status: 403, .. } => ProbeAnswer::Inconclusive(ProbeFailKind::Forbidden),
    WireKind::Status { status, .. } if (500..600).contains(&status) => ProbeAnswer::Inconclusive(ProbeFailKind::ServerError),
    WireKind::Unreachable(_) | WireKind::Dropped(_) | WireKind::Tls(_) => ProbeAnswer::Inconclusive(ProbeFailKind::Transport),
    WireKind::NotOpenCode { .. } | WireKind::Shape(_) => ProbeAnswer::Inconclusive(ProbeFailKind::BadBody),
    WireKind::Redirected { .. } | WireKind::Status { .. } | WireKind::TooLarge { .. }
        | WireKind::PartialOutput { .. } | WireKind::Other(_) => ProbeAnswer::Inconclusive(ProbeFailKind::Other),
}
```
- All 11 `WireKind` variants at `crates/opencode-kit/src/wire_error.rs:22-49` covered with NO `_` wildcard and NO `String` retained (`err.kind` matched by value, dropped at end of arm; `ProbeAnswer` is fieldless `Copy`).
- `LocationNotFoundError` (e.g. fixed `L` evicted/expired server-side) hits `WireKind::Status { .. }` catch arm → `Inconclusive(Other)`, NEVER `Missing` (`tag` ≠ `"FileNotFoundError"`). Prior state preserved by machine (`Inconclusive` keeps `last`); cached round `L` is naturally re-resolved on next round trigger because reconnect/scope-leave/`LFailed` reset `ScopeCycle` to `Idle` → fresh `FetchingL` (`GET /api/debug/location`) (`08-CONTEXT.md:35-36`). If adapter caches `L` inside pool state, clear that adapter `L` cache on `ProbeControl::CancelQueued`/`Disabled` and on any `LocationNotFoundError` or `FetchL` failure so cold `[]` or stale `L` never sticks across rounds; feature `ReadyL` holds fixed `L` only for the current round.

**`run_work` control-batch handling (`pub(super) fn run_work(app: &App, batch: ProbeBatch)`):**
- Match `batch.control`:
  - `ProbeControl::Disabled` → set shared `enabled` false (or `PoolStatus`/atomic `enabled` flag checked by workers pre-HTTP), bump pool `queue_epoch` (`wrapping_add(1)`), `queue.clear()`, shrink hysteresis (`if queue.capacity() > 64 { queue.shrink_to(16); }`, `08-RESEARCH.md:1781`), `cv.notify_all()`; return without HTTP.
  - `ProbeControl::CancelQueued` → keep enabled as-is, bump `queue_epoch`, clear unstarted `queue` + hysteresis, `cv.notify_all()` (never spawn extra threads on cancel/reconnect!). Do not early-return if `batch.items` non-empty unless control semantics say cancel-only (feature sends `CancelQueued` with empty `items`, `08-RESEARCH.md:1825`).
  - `ProbeControl::Enabled` → if `!app.is_live()` return (never lazy-spawn in fixture/non-live); lazily ensure fixed 4 workers exist (once per window per pool), push mapped jobs tagged with current `queue_epoch` into shared `VecDeque`, `cv.notify_all()`. For `ProbeItem` with `probe_client` returning `None`, push its fallback `Inconclusive` completion immediately via `done` + waker instead of enqueuing.

**Wasm32 K=4 cooperative lanes pattern (strictly `#[cfg(target_arch = "wasm32")]`, zero timers/threads/`Condvar`):**
- Spawn 4 lanes once via `wasm_bindgen_futures::spawn_local(async move { ... })` — precedent `location_missing/split/pending.rs:400-405` (`wasm_bindgen_futures::spawn_local(async move { ... })`, non-`Send` `'static` future OK per `08-RESEARCH.md:117`). `wasm-bindgen-futures` direct cfg dep at `apps/desktop/Cargo.toml:170`.
- Waker-slot wait using `std::future::poll_fn` + `Mutex` slot with wake OUTSIDE lock — copy `crates/terminal/src/inbox.rs:166-169,177-217` pattern:
```rust
// inbox.rs:166-169 — state shape:
pub(crate) struct SocketWait {
    woken: std::sync::atomic::AtomicBool,
    task: std::sync::Mutex<Option<std::task::Waker>>,
}
// inbox.rs:177-185 — take waker under lock, drop lock via statement end, wake AFTER:
pub(crate) fn notify(&self) {
    if self.woken.swap(true, std::sync::atomic::Ordering::AcqRel) { return; }
    let task = self.task.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(task) = task { task.wake(); }
}
// inbox.rs:204-217 — poll_fn registers waker inside lock, drops replaced waker outside lock, double-checks flag:
let (ready, prev) = {
    let mut slot = self.task.lock().unwrap_or_else(|e| e.into_inner());
    // ... check queue/pending under lock, else store cx.waker().clone() into slot ...
};
drop(prev);
if ready { return Poll::Ready(()); }
Poll::Pending
```
  Use either a 4-element array `[LaneSignal; 4]` (each lane has its own `Mutex<Option<std::task::Waker>>` + queue has shared `Mutex<LaneQueue>` and pushing a job wakes all idle lane signals — simplest and zero lost wakeups: on job enqueue, collect/take lane wakers into a small local array `let wakers = { let g = lock(); ... }` then loop `if let Some(w) = w { w(); }` after drop) or one `Mutex<LaneShared { queue: VecDeque<WasmJob>, wakers: [Option<std::task::Waker>; 4] }>` where `poll_fn` closure pops a job under lock and returns `Poll::Ready(Some(job))` (waker left cleared while lane is busy on HTTP, re-registered on next idle `poll_fn` poll). Never hold `MutexGuard` across `.await` (`await_holding_lock = "deny"`, `Cargo.toml:447`): bind `let next = { let mut g = shared.lock().unwrap_or_else(PoisonError::into_inner); ... };` in a block first, then `.await` outside.
- Wasm HTTP: `.await` `server.get_json_within_with(&url, Duration::from_secs(10), decode_fs_list)` directly on lane future (non-blocking browser `fetch` branch at `http.rs:514` `fetch_json_body_boxed(...).await`), pass result to same private `classify(...)`, push completion into `Arc<Mutex<Vec<ProbeCompletion>>>` `done` under short lock, drop lock, call `waker` after lock release. Wrap `.await` body or post-completion state so panic/early exit also resolves lane job (`catch_unwind` around sync pushes or plain sequential steps — on wasm panic unwinds lane future; guard `Drop` on a lane-local `ProbeReplyGuard` works for wasm too if `ProbeCompletion` and `done`/`waker` types are shared cfg-free!). **Put `ProbeReplyGuard`, `decode_*`, `classify`, URL builder, and `done` queue types in cfg-free shared `probe.rs` code** so native and wasm share one completion/RAII implementation (saves ~80–120 lines toward the `<=520` budget!). Only queue `Mutex` + Condvar vs lane wakers and `block_on_fast` vs `.await` execution differ per cfg.
- Optional hard abort `ureq_web::with_abort_tag_async` (omit if budget tight — explicitly allowed by `08-CONTEXT.md:42`):
  - Verified available without `Cargo.toml` edit: `ureq-web = { path = ... }` at `apps/desktop/Cargo.toml:167` (lib crate `ureq_web`), exported at `crates/ureq-web/src/lib.rs:26` (`pub use abort::{abort_tag, abort_tag_prefix, with_abort_tag_async};`).
  - **Signature trap:** `pub async fn with_abort_tag_async<F: Future>(tag: &str, fut: F) -> (F::Output, bool)` (`crates/ureq-web/src/abort.rs:99-110`) returns a **2-tuple `(result, aborted)`**, NOT `Result` — destructure `let (res, _aborted) = ...await;` and classify `res` (aborted/stale jobs are discarded by tag or yield `Inconclusive`).
  - **Cfg trap:** `crates/ureq-web/src/lib.rs:9` is crate-level `#![cfg(target_arch = "wasm32")]` — every reference to `ureq_web::...` must be inside `#[cfg(target_arch = "wasm32")]` items only. `abort_tag_prefix(prefix)` at `abort.rs:118-120` cancels by tag prefix (e.g. per-pool generation tag `"wsreg-probe-<pool_id>-"` with per-round epoch appended) on `CancelQueued`/`Disabled`.

**`drain_done` & `close_window` signatures:**
- `pub(super) fn run_work(app: &App, batch: ProbeBatch)` and `pub(super) fn drain_done(app: &App) -> Vec<ProbeCompletion>` — `&App` matches trait `&self` methods (`08-RESEARCH.md:543`).
- `pub(super) fn close_window(_app: &mut App)` — `CloseFn<S> = fn(&mut S)` at `opencode-kernel/src/scheduler/types.rs:48` requires `&mut App` parameter. Sets pool `PoolStatus::Closed` (or lane closed flag + lane wakers taken and woken outside lock) + `cv.notify_all()` (native), clears unstarted `queue` + hysteresis, **zero `Tx` and zero Registry storage writes** (`08-RESEARCH.md:544`).

---

### 2.3 `packages/desktop/features/workspace-registry/src/lib.rs` (scheduler/facade, event-driven + transform)

**Analog:** `packages/desktop/features/workspace-registry/src/lib.rs` (self) + `packages/desktop/features/workspace-registry/src/scroll.rs:282-376`

**Module declarations & crate-root re-exports pattern** (`features/workspace-registry/src/lib.rs:8,22-39`):
```rust
#![forbid(unsafe_code)] // line 8 — keep byte-identical

pub mod dialog; // ...
mod actions;
mod scroll;
pub(crate) mod focus;
pub(crate) mod session_cache;
pub use actions::*;
pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};
```
- Insert `mod availability;` right after `mod actions;` (`:22`, or adjacent to `mod scroll;` at `:23`), private module declaration (`08-CONTEXT.md:12`, `08-UI-SPEC.md:74` — matches `mod scroll;` precedent).
- Add one compact `pub use availability::{...};` near `pub use scroll::{...}` (`:27`) re-exporting the exact list from §2.1 (`KnownAvailability, RowAvailability, ProbeAnswer, ProbeFailKind, ProbeTag, AvailabilityState, AvailabilityEvent, AvailabilityEffect, ProbeControl, ProbeBatch, ProbeItem, ProbeCompletion, availability_step, seed_availability_for_fixture` + `MAX_CONCURRENT_PROBES` only if `pub`). Keep line length reasonable (rustfmt allowed on `lib.rs` if run selectively, but multi-line brace list like `pub use host::{...}` at `:29-32` is also fine — budget `531 → <=585` has ~54 lines of room, `pub use` takes ≤8 lines).
- `pub use state::{State, has_expanded_rows, has_visible_time_rows};` already exists at `lib.rs:38` — `State` is ALREADY exported at crate root (`State::row_open` etc. callable via `State` or `&dyn WorkspaceRegistryHost::registry()`). Do NOT duplicate `pub use state::State`.

**`after_stream` insertion & non-short-circuit composition pattern** (`features/workspace-registry/src/lib.rs:329-349` — current verbatim body):
```rust
pub fn after_stream(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if !host.registry_enabled() {
        if host.registry().pending_scroll_wake_cancel.replace(false) {
            tx.cancel_wake(scroll::SCROLL_RESTORE_WAKE_KEY);
        }
        return false;
    }
    let scope = host.active_scope();
    let has_doc = host.registry().scopes.get(&scope).is_some_and(|ss| ss.phase.document().is_some());
    if !has_doc {
        if host.registry().pending_scroll_wake_cancel.replace(false) {
            tx.cancel_wake(scroll::SCROLL_RESTORE_WAKE_KEY);
        }
        return false;
    }
    let mut changed = crate::sessions::flush_loads(host);
    let server = host.active_server();
    changed |= sync_spelling(host, &scope, &server);
    changed |= scroll::drain(host, now, tx);
    changed
}
```
Exact Phase 8 edit (budget +12 to +18 lines max):
- Mode-off early arm (`:330-335`): alongside existing `pending_scroll_wake_cancel` flush, add `if host.registry().pending_probe_wake_cancel.replace(false) { tx.cancel_wake(crate::availability::PROBE_WAKE_KEY); }` (or combine both flags into one small helper `flush_pending_wake_cancels(host, tx)` in `lib.rs` called on all 3 paths so all 3 arms stay ≤3 lines each and never drift — helper called 3 times → zero `dead_code`, saves repeated lines). Keep returning `false` on mode-off early return (mode-off does no Registry/storage work).
- Missing-doc early arm (`:338-343`): flush BOTH `pending_scroll_wake_cancel` and `pending_probe_wake_cancel` on real `tx` before `return false;`.
- Normal body: replace `let mut changed = crate::sessions::flush_loads(host);` (`:344`) with:
  - `let mut changed = crate::availability::poll(host, now, tx);` (or `let av_changed = crate::availability::poll(host, now, tx); let mut changed = crate::sessions::flush_loads(host); changed |= av_changed;` — either runs `poll` BEFORE `flush_loads` unconditionally). **NEVER** `let mut changed = crate::availability::poll(host, now, tx) || crate::sessions::flush_loads(host);` (`||` short-circuits `flush_loads` when `poll` is true, and `flush_loads() || poll()` short-circuits `poll` — `08-CONTEXT.md:44`).
  - Keep `changed |= sync_spelling(host, &scope, &server);` and `changed |= scroll::drain(host, now, tx);` (`|=` is non-short-circuit bitwise-or on `bool`, already used at `:346-347`).
- Order after edit: `availability::poll` (also flushes pending probe wake cancel internally or via local helper before work) → `sessions::flush_loads` → `sync_spelling` → `scroll::drain`. This guarantees a row flipped available in this frame's drained completions lazy-loads in the **same frame's** `flush_loads`, and a row flipped unavailable is excluded from `open_keys` immediately (`AVL-09`/`AVL-12`).
- Do NOT call `availability::poll` from `poll` / `prepare` (`prepare` at `:447-451` uses `Tx::default()` at `:449` — running HTTP dispatch or wake effects on throwaway `Tx` risks drops/double dispatch; all probe `poll` execution stays in `after_stream`, once per frame on real `tx`). Keep `poll` (`:321-325`) with `focus::poll_focus_restore` at end untouched. `PROBE_WAKE_KEY` visibility: `pub(crate) const PROBE_WAKE_KEY` in `availability.rs` (`08-RESEARCH.md:564`) is accessible from `lib.rs` as `crate::availability::PROBE_WAKE_KEY` without adding it to crate-root `pub use`.

**Mode-off and scope-switch cleanup hooks (`clear_disabled_state` & `poll_host_steps`)** (`features/workspace-registry/src/lib.rs:241-252,382-435`):
- Existing pattern in `lib.rs` for deferring wake cancels out of `poll_host_steps` (which also runs under `prepare`'s `Tx::default()`):
  - `:146-148` `if cancel_wake { state.pending_scroll_wake_cancel.set(true); }`
  - `:376-378` `if fx.iter().any(...) { host.registry().pending_scroll_wake_cancel.set(true); }`
  - `:420-422` `if scroll_cancel { host.registry().pending_scroll_wake_cancel.set(true); }`
- Copy that exact deferred-cancel idiom for probe:
  - In `clear_disabled_state` (`:241-242`, before `let state = host.registry_mut();` at `:252` so no overlapping `State`/`RefCell` borrow): call `crate::availability::on_mode_disabled_cleanup(host);` which sets `host.registry().pending_probe_wake_cancel.set(true)`, clears scope availability maps via `RefCell` (zero `registry_mut` bump, zero storage I/O), and calls `host.run_probe_work(ProbeBatch { control: ProbeControl::Disabled, items: Vec::new() })`. Since `after_stream` mode-off arm flushes `pending_probe_wake_cancel` on real `tx` every frame (`after_stream` runs on real `tx` from scheduler), the cancel is guaranteed delivered even when `clear_disabled_state` ran inside `prepare` (`Tx::default()`). Also `poll_host_steps` mode-off steady state (`:353-355` `if !host.registry().mode_enabled { return false; }`) keeps subsequent off frames zero-work (`08-RESEARCH.md:1828`).
  - In `poll_host_steps` `if scope_changed` block (`:383-434`, e.g. right after previous scope `sessions` cleanup at `:392` or next to `:402` `scroll_inbox` clear): call `crate::availability::on_scope_leave(host);` (resets all scopes' `ScopeAvailability` via interior `RefCell` to fresh `Idle(AllVisible)`, clears `pending_single`/`active_l`/`rows`, sets `pending_probe_wake_cancel`, sends `ProbeControl::CancelQueued` batch to adapter). Also send `ProbeControl::Enabled` on mode re-enable naturally via next `poll`'s `run_probe_work` (`ProbeControl::Enabled` re-enables pool in adapter) — note after `Disabled`, adapter pool `enabled` flag must be set back to `true` by the next `ProbeControl::Enabled` batch (`08-RESEARCH.md:733` "`Enabled` — enqueue work; pool stays enabled", define adapter `Enabled` as also setting `enabled = true` so re-enabling Custom mode after `Disabled` works — document this in `probe.rs` `run_work`!).
  - Scope re-entry then naturally starts a fresh probe cycle on next `after_stream` (`ScopeCycle::Idle(AllVisible)` + `Phase::Ready` + `is_live()` → `FetchingL`) without needing extra state in `hydrate_scope`.

**`nav_order` / `unread_uids` / `reveal_uid` `row_open` switch (Batch 8B only — consumers #6, #7, #8)** (`features/workspace-registry/src/lib.rs:455-531`):
Current repeated pattern in all three functions (`:460-470`, `:483-493`, `:512-522`):
```rust
let Some(doc) = host.registry().get(&scope) else {
    return order; // or `return unread;` / `return false;`
};
let visible = doc.visible();
for entry in visible {
    let key = directory_key(&entry.directory, platform);
    if !doc.expanded(&key) {
        continue;
    }
    let sessions = host.registry().sessions_for(&scope, &key);
```
- Change to `let reg = host.registry();` once before `let Some(doc) = reg.get(&scope) else { ... };` (do not hold `reg` borrow across `tx` use in `reveal_uid` if borrow checker complains — `reg` is `&State` borrowed from `host: &dyn`, `tx` is an unrelated parameter so holding `&State` while calling `tx.scroll_into_view_in` is fine), keep `let visible = doc.visible();`, inside loop replace `if !doc.expanded(&key)` with `if !reg.row_open(&scope, &key)` and `sessions_for` with `reg.rendered_sessions_for(&scope, &key)` (both `pub`/`pub(crate)` on `State` accessible in `lib.rs`).
- Leave `seen` dedup (`:470-473`), `status.resolve()` `Approval | Input | Unread | Failed` match (`:494-500`), and `tx.scroll_into_view_in(view::scroll_key(&scope), format!("registry-row-session:{key}:{}", session.id))` + `return true` (`:523-527`) byte-identical (`DC-18` waterline lift stays Phase 9).
- `install` (`:61-65`) stays untouched — it constructs `ScopeState::new(Phase::Ready(doc))` which initializes fresh `ScopeAvailability::default()`, and Story variant 8 seeds availability AFTER `install` (`08-RESEARCH.md:1209`).

---

### 2.4 `packages/desktop/features/workspace-registry/src/host.rs` (interface, object-safe trait request-response)

**Analog:** `packages/desktop/features/workspace-registry/src/host.rs` (self — default-body methods & object safety)

**Existing trait shape & default-method pattern** (`features/workspace-registry/src/host.rs:7-15,84-99,128-133`):
```rust
use opencode_kernel::{AppEnv, AppFeedback, AppOverlays};
use opencode_kit::servers::{ServerKey, ServerScope}; // ServerKey already imported at line 8!
use rune::Tx;
// ...
pub trait WorkspaceRegistryHost: AppEnv + AppFeedback + AppOverlays + 'static {
    fn registry(&self) -> &State;
    fn registry_mut(&mut self) -> &mut State;
    // ...
    fn registry_enabled(&self) -> bool;

    fn storage_ready(&self) -> bool;
    fn storage_boot_readable(&self) -> bool {
        self.storage_ready()
    }
    // ...
    fn dismiss_registry_menu(&mut self, _tx: &mut Tx) -> bool {
        false
    }
}
```
Add right after `registry_enabled` (`host.rs:93`) with concise doc comments (`08-CONTEXT.md:14,43`, `08-UI-SPEC.md:423`):
```rust
    /// Read-only official cached server health for quick-new disable; never issues HTTP or polls.
    fn server_unavailable_for_draft(&self, server: &ServerKey) -> bool {
        let _ = server;
        false
    }
    /// Dispatches owned probe work items to the adapter's bounded probe pool; never on `Server` types here.
    fn run_probe_work(&self, batch: ProbeBatch) {
        let _ = batch;
    }
    /// Drains completed probe answers accumulated by the adapter probe pool.
    fn drain_probe_completions(&self) -> Vec<ProbeCompletion> {
        Vec::new()
    }
```
- Giving `server_unavailable_for_draft` a default `false` body too means 8A and 8B can land trait and `App` impl independently without compile breakage, while `App` explicitly overrides all three (`08-CONTEXT.md:14` explicitly allows default no-op on `run_probe_work` and default empty vec on `drain_probe_completions`, and permits default `false` health method cleanly). Underscore-prefixed `_server`/`_batch` parameter names avoid unused-variable warnings without `let _ = ...` lines (saves 2 lines): `fn server_unavailable_for_draft(&self, _server: &ServerKey) -> bool { false }`, `fn run_probe_work(&self, _batch: ProbeBatch) {}`, `fn drain_probe_completions(&self) -> Vec<ProbeCompletion> { Vec::new() }` — single-line bodies matching `dismiss_registry_menu` compact style → whole addition ~14 lines including doc comments → `145 + 14 = ~159` lines, well under `<=185` target.
- Import DTOs at top with `use crate::availability::{ProbeBatch, ProbeCompletion};` (sibling private module accessible within crate; types themselves are `pub` AND re-exported at crate root via `lib.rs` `pub use` so effective visibility is public → **zero `private_interfaces`** on `pub trait`, `08-RESEARCH.md:528`). Alternatively `use crate::{ProbeBatch, ProbeCompletion};` — both compile; `use crate::availability::{ProbeBatch, ProbeCompletion};` matches `host.rs:13-15` existing `use crate::{path,state,status}::...` style.
- `host.waker()` comes free from `AppEnv` supertrait (`host.rs:84` `WorkspaceRegistryHost: AppEnv + ...`; `AppEnv::waker` at `opencode-kernel/src/host.rs:53-55`) — adapter `probe.rs` calls `app.waker()` directly; feature never sees `Server` or `Waker` on trait.

---

### 2.5 `packages/desktop/features/workspace-registry/src/state.rs` (model/store, derived predicates & interior caches)

**Analog:** `packages/desktop/features/workspace-registry/src/state.rs` (self)

**`ScopeState` `RefCell` field & single-constructor initialization pattern** (`features/workspace-registry/src/state.rs:43-65`):
```rust
pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    pub(crate) scroll: RefCell<ScrollState>,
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
            scroll: RefCell::new(ScrollState::new(saved)),
            sessions: RefCell::new(SessionStore::default()),
            spelling_checked: Cell::new(false),
            spelling_stamp: Cell::new(None),
            focus_restore: SessionFocusRestore::Idle,
        }
    }
```
- Add `pub(crate) availability: RefCell<ScopeAvailability>,` after `scroll`/`sessions` (e.g. after `sessions` at `:47`) and `availability: RefCell::new(crate::availability::ScopeAvailability::default()),` in `Self { ... }` (or import `ScopeAvailability` alongside `use crate::scroll::{ScrollInput, ScrollState};` at `:11` as `use crate::availability::ScopeAvailability;`).
- `ScopeState` has NO `#[derive(...)]` today (`:43`) — keep it derive-free (never `PartialEq`). `ScopeState::new` is the single constructor used everywhere (`lib.rs:64,76,128,170,193`, `actions.rs:85` — all call `ScopeState::new`, verified across reads), so one init line covers `install`, hydration, and `ensure_scope_exists`.
- **Pre-`registrable` protection set check (ROADMAP Phase 8 hygiene):** `ScopeState` fields at `state.rs:43-51` are ONLY those 7 fields — **no pre-`registrable` protection set exists today**. Per `08-CONTEXT.md:115`, leave it absent in Phase 8 (do NOT touch `model.rs` or decode truncation); record in plan/SUMMARY that Phase 11 must capture pre-`registrable` raw JSON keys from `from_json_for` input before `model.rs` decode drops unregistrable entries.

**`State` `Cell<bool>` pending wake-cancel flag & `Default` pattern** (`features/workspace-registry/src/state.rs:321,339`):
```rust
pub(crate) pending_scroll_wake_cancel: Cell<bool>, // field in State struct (line 321)
// ... inside impl Default for State { fn default() -> Self { Self { ... } } }:
pending_scroll_wake_cancel: Cell::new(false),      // init (line 339)
```
- Add `pub(crate) pending_probe_wake_cancel: Cell<bool>,` right after `:321` and `pending_probe_wake_cancel: Cell::new(false),` right after `:339` (+2 lines).

**`State` read-only seam methods (`is_unavailable`, `row_open`, `open_keys`, `rendered_sessions_for`)** — model after `State::get` (`state.rs:352-354`) and `State::sessions_for` (`state.rs:396-401`):
```rust
// state.rs:352-354:
pub fn get(&self, scope: &ServerScope) -> Option<&WorkspaceRegistry> {
    self.scopes.get(scope).and_then(|state| state.phase.document())
}
// state.rs:396-401:
pub(crate) fn sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]> {
    let Some(scope_state) = self.scopes.get(scope) else {
        return Rc::from(Vec::new());
    };
    scope_state.sessions.borrow().rows_for(dir_key)
}
```
Inside `impl State` (e.g. right after `get` at `:354`):
- `pub fn is_unavailable(&self, scope: &ServerScope, key: &str) -> bool`:
  `self.scopes.get(scope).is_some_and(|ss| ss.availability.borrow().row_forces_closed(key))` — have `ScopeAvailability` expose a tiny `pub(crate) fn row_forces_closed(&self, key: &str) -> bool` (delegating to `self.machine.row_forces_closed(key)`) so `state.rs` does not reach into `ScopeAvailability` private fields. Returns `false` when scope or row missing/`Unprobed` (via `forces_closed` logic).
- `pub fn row_open(&self, scope: &ServerScope, key: &str) -> bool`:
  `self.get(scope).is_some_and(|doc| doc.expanded(key)) && !self.is_unavailable(scope, key)` — single formula (`DC-04`), read-only, never `registry_mut`. (`self.get(...)` returns `&WorkspaceRegistry` borrowing `self` immutably; closure ends before `is_unavailable` borrows `availability` `RefCell` — disjoint fields anyway.)
- `pub fn open_keys(&self, scope: &ServerScope) -> std::collections::HashSet<String>`:
  Iterate `doc.visible()` (via `if let Some(doc) = self.get(scope)`), compute `key = directory_key(&entry.directory, platform)` — note `State::open_keys` signature per `08-UI-SPEC.md:262` uses scope document and current `platform` `directory_key`: `State` doesn't hold `platform`, so `open_keys` taking only `(scope)` would need platform — check `08-UI-SPEC.md:75,262`! UI-SPEC 75 signature: `pub fn open_keys(&self, scope: &ServerScope) -> HashSet<String>`, while UI-SPEC 262 prose says "遍历 `doc.visible()`（`scope` 文档与当前 `platform` 的 `directory_key`）". Since `State` has no `platform` field, how to get platform inside `State::open_keys`? Options:
  - `HostPlatform::current()` is available as associated fn on `HostPlatform` (crate type in `crate::path`, `HostPlatform` imported? `state.rs` imports `use crate::path::directory_key;` at `:10` — `HostPlatform::current()` is pure compile-target getter, see `registry.rs:33-35` `HostPlatform::current()`). Call `crate::path::HostPlatform::current()` inside `open_keys` (same target platform `host.host_platform()` returns — `registry.rs:33-35` literally `pub(crate) fn host_platform(&self) -> HostPlatform { HostPlatform::current() }`), OR take `platform: HostPlatform` param — but CONTEXT/UI-SPEC lock signature `open_keys(&self, scope: &ServerScope)`. Use `HostPlatform::current()` inside `open_keys` and cite `apps/desktop/src/workspace/registry.rs:33-35` proving `host_platform()` is `HostPlatform::current()`. Filter `!key.is_empty() && self.row_open(scope, &key)` and `.collect()` into `HashSet<String>` (import `HashSet` in `state.rs:2` `use std::collections::{BTreeMap, HashMap};` → add `HashSet`).
  - Where used by `sessions.rs` `flush_loads`, prefer `reg.open_keys(scope)` after ensuring `doc` exists (computed BEFORE borrowing `sessions` `RefCell` — `open_keys` only touches `phase`/`availability` `RefCell`, never `sessions` `RefCell`, so borrow-safe even if computed before `store` borrow).
- `pub(crate) fn rendered_sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]>` (**add in Batch 8B with its callers** to avoid 8A `dead_code`):
  `if self.row_open(scope, dir_key) { self.sessions_for(scope, dir_key) } else { Rc::from(Vec::new()) }` — `Rc` already imported at `state.rs:3`, `RegistrySession` imported at `:8`. Full `sessions_for` slice in Phase 8 (Phase 9 swaps only this body for waterline slice).

**`has_expanded_rows` & `has_visible_time_rows` predicate switch (Batch 8B, consumers #4 and #5)** (`features/workspace-registry/src/state.rs:437-467`):
```rust
// state.rs:437-447 (verbatim current):
pub fn has_expanded_rows(host: &dyn WorkspaceRegistryHost) -> bool {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let Some(doc) = host.registry().get(&scope) else {
        return false;
    };
    doc.visible().into_iter().any(|entry| {
        let key = directory_key(&entry.directory, platform);
        !key.is_empty() && doc.expanded(&key)
    })
}
```
- Rewrite keeping fn names/signatures byte-identical (`lib.rs:38` export and adapter `registry.rs:82-83` callers unchanged):
  `let reg = host.registry(); let Some(doc) = reg.get(&scope) else { return false; };` then `doc.visible().into_iter().any(|entry| { let key = directory_key(&entry.directory, platform); !key.is_empty() && reg.row_open(&scope, &key) })` (note `doc.visible()` returns `Vec<&WorkspaceEntry>` — `.into_iter()` works identically).
- `has_visible_time_rows` (`:451-467`): same `let reg = host.registry();` binding before `get`, `!key.is_empty() && reg.row_open(&scope, &key) && !reg.rendered_sessions_for(&scope, &key).is_empty()` (`:460-461`). Update doc comment at `:435` and `:449` wording from "expanded" to "open (`row_open`)" (`has_expanded_rows` name unchanged per `08-UI-SPEC.md:279`).

**Do NOT touch in `state.rs`:** `Phase` (`:16-41`), `DialogState` + all 7 exhaustive helpers (`:86-159` — `08-UI-SPEC.md:609` zero diff), `MenuState`, `DragState`/`drag_step`, `rename_edit*` helpers.

---

### 2.6 `packages/desktop/features/workspace-registry/src/sessions.rs` (service, batch load domain & reconnect event)

**Analog:** `packages/desktop/features/workspace-registry/src/sessions.rs` (self) + `packages/desktop/features/workspace-registry/src/session_cache.rs:165-250` (read-only M-04 proof — `session_cache.rs` itself 0 diff)

**Reconnect hook (`session_reconnected`, 8A trigger wiring + comment update)** (`features/workspace-registry/src/sessions.rs:264-284`):
```rust
/// Reconnect notification: clears active-scope session caches/maps/tombstones and schedules a
/// reload of the active scope's expanded rows without any availability probe.   // <-- :264-265 STALE
pub fn session_reconnected(host: &mut dyn WorkspaceRegistryHost) -> bool {
    if !host.registry_enabled() || !host.registry().scopes.contains_key(&host.active_scope()) {
        return false;
    }
    let scope = host.active_scope();
    let server = host.active_server();
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(&scope) else {
        return false;
    };
    scope_state.generation = scope_state.generation.wrapping_add(1).max(1);
    scope_state.spelling_checked.set(false);
    scope_state.spelling_stamp.set(None);
    let mut store = scope_state.sessions.borrow_mut();
    store.clear();
    store.server = Some(server);
    store.reload = ReloadState::Pending;
    true
}
```
- Inside the EXISTING single `registry_mut` block (`:272-283`), after `store.reload = ReloadState::Pending;` (and before/after `store` use — `scope_state.availability` is a disjoint field from `scope_state.sessions` so borrowing `scope_state.availability.borrow_mut()` while `store` guard alive is allowed, or `drop(store);` first for clarity — `drop(store)` adds 1 line and keeps guards crisp):
  `crate::availability::request_reconnect_round(&mut scope_state.availability.borrow_mut());`
  This bumps machine invalidation epoch, invalidates old `in_flight` tags, resets cycle to `Idle(AllVisible)` preserving settled prior `rows`, so next `after_stream` `poll` fetches `L` and re-probes ALL `doc.visible()` rows (collapsed and previously unavailable included) once (`AVL-02`), while `scope_state.generation` bump at `:276` also makes old-generation `ProbeTag`s fail equality (`08-RESEARCH.md:1826`).
- Also note `generation` bump means `request_reconnect_round` doesn't need to know generation now; next `poll` mints fresh `batch_epoch` and uses current `scope_state.generation` in `BeginRound` (`08-RESEARCH.md:1826`).
- Update stale doc comment `:264-265` to remove `"without any availability probe"` and state: clears session caches and schedules one availability re-probe over all visible rows plus session reload for open rows (`UI-SPEC.md:658` greps that `"without any availability probe"` is gone from both `sessions.rs` and adapter `registry.rs`).
- Trigger chain already exists — DO NOT edit `incoming.rs`: `incoming.rs` `Incoming::Reconnected` → adapter `registry.rs:257-262` `on_reconnected` (guards `registry_mode(s)`, calls `session_reconnected`) → here. `Incoming::Opened` is first stream open, NOT reconnect — leave untouched.

**`expanded_changed` (`sessions.rs:57-127` — Batch 8B only):**
- After `key.is_empty() || !host.registry().scopes.contains_key(scope)` guard at `:63`, compute:
  `let effective_open = expanded && host.registry().row_open(scope, key);`
  (plus early return `if expanded && !effective_open { return; }` defense-in-depth per `08-RESEARCH.md:1846` — for `expanded == true` on unavailable row, `effective_open` is false and returning early also prevents cancelling non-open `Requested` loads incorrectly; compute `let effective_open = expanded && host.registry().row_open(scope, key);` then branch on `effective_open` throughout).
- Replace `expanded` with `effective_open` in branch conditions at `:74` (`} else if expanded {` → `} else if effective_open {`), `:89` (`let protected: HashSet<String> = if effective_open {`), `:111` (`if effective_open {`).
- Inside `protected` loop (`:90-100`), replace `:96` `if !dir_key.is_empty() && doc.expanded(&dir_key)` with `if !dir_key.is_empty() && reg.row_open(scope, &dir_key)` (`reg` already bound at `:90` `let reg = host.registry();`).
- Keep parameter `expanded: bool` name or rename to `requested_expanded` — all callers inside feature (`actions.rs:166,281`) positional so rename optional; keeping parameter name `expanded` with local `effective_open` minimizes diff lines (budget target `<=530`).

**`flush_loads` `open_keys` domain switch & M-04 pairings (Batch 8B only — consumer #10)** (`features/workspace-registry/src/sessions.rs:293-497`):
- Seam comment at `:297-299` currently says `"Phase 8 will switch this seam to `open`/`row_open`."` — update to state load domain is now `open` (`row_open` = `expanded && !unavailable`) while retention domain remains `visible_set`.
- Set construction block (`:300-319`) — compute `open_keys` without borrowing `sessions` `RefCell`:
  Current:
  ```rust
  let (visible_set, expanded) = {
      let Some(scope_state) = host.registry().scopes.get(&scope) else { return false; };
      let Some(doc) = scope_state.phase.document() else { return false; };
      let mut visible_set: HashSet<String> = HashSet::new();
      let mut expanded: HashSet<String> = HashSet::new();
      for entry in doc.visible() {
          let key = directory_key(&entry.directory, platform);
          if key.is_empty() || !visible_set.insert(key.clone()) { continue; }
          if doc.expanded(&key) { expanded.insert(key); }
      }
      (visible_set, expanded)
  };
  ```
  Change local set name `expanded` → `open_keys` and `:314` check to `if host.registry().row_open(&scope, &key) { open_keys.insert(key); }` (`host.registry()` returns `&State` — `scope_state` borrow above came from `host.registry().scopes.get(&scope)` in `let Some(scope_state) = ...` temporary; binding `let reg = host.registry();` before `reg.scopes.get(&scope)` and using `reg.row_open(...)` inside loop avoids re-borrowing and avoids borrowing `sessions` `RefCell` because `row_open` only borrows `availability` `RefCell`). Alternatively `reg.open_keys(&scope)` — using explicit loop with `row_open` reuses existing `visible_set` dedupe loop cleanly and avoids extra `HashSet` pass.
- `current_stamp` at `:320-324`: `let current_stamp = if open_keys.is_empty() { None } else { Some(host.session_stamp(&server)) };` (all collapsed/unavailable rows → do not even query `session_stamp`).
- Exact M-04 pairing table from current source lines (BOTH `needs_work` predicate AND repair/loop MUST use the same set on the same row):

| Concern | `needs_work` disjunct (current lines) → new predicate set | Repair / loop (current lines) → new action set |
|---|---|---|
| server bind change | `:331` unchanged | `:362` unchanged |
| reconnect reload pending | `:332` unchanged (`ReloadState::Pending`) | `:384-392` sets `reload = Idle` at `:385`; `:388` `for key in &open_keys { store.request_row(key, &open_keys); }` (BOTH `&open_keys`) |
| `entries`/`dir_lru` retention | `:333` **KEEP `visible_set`** | `:365-368` (`retain(visible_set)` + `dir_lru.retain`) **KEEP `visible_set`** |
| `dirty` retention | `:334` **KEEP `visible_set`** | `:370-373` `dirty.retain(visible_set)` **KEEP `visible_set`** (non-open `dirty` stays pending until row becomes open; `needs_work` does NOT test non-open `dirty` so no spin) |
| `row_index` retention | `:335-338` **KEEP `visible_set`** | `:374-383` `row_index.retain(visible_set)` **KEEP `visible_set`** |
| non-load-domain `Requested` cancel | `:339-341` `!open_keys.contains(key) && matches!(load, RowLoad::Requested { .. })` | `:393-404` rename local `collapsed` → `non_open` (or keep name), filter `:397` `!open_keys.contains(*key)` + `store.cancel_request(&key)` at `:402` — **BOTH sides `open_keys`** |
| open-row dirty refresh | `:342` `store.dirty.iter().any(|key| open_keys.contains(key))` | `:405` `for key in &open_keys`, `:406-412` `needs_request` body unchanged (`store.dirty.contains(key)`), `request_row(key, &open_keys)` at `:414` |
| open-row lazy-load | `:343-345` `open_keys.iter().any(... None \| Some(RowLoad::Unloaded))` | same loop `:405-417` (`None \| Some(RowLoad::Unloaded) => true` at `:407`) — recovered `Unavailable → Available` `expanded=true` row auto-loads with zero `set_expanded` call |
| open-row stamp mismatch | `:346-351` `open_keys.iter().any(...)` | same loop `:405-417` `Loaded` branch `Some(*stamp) != current_stamp` at `:410` |
| directory LRU trim protect | `:352` `store.directory_trim_needed(&open_keys)` | `:418` `store.trim_directory_entries(&open_keys)` — **BOTH `&open_keys`** (shared predicate at `session_cache.rs:218-228` guarantees convergence) |
| fetch/group/apply filters | — | `:436` `open_keys.contains(*key)`, `:463` `project::group_for_directories(&filtered, &open_keys, &server, platform)` (`&HashSet<String>` matches `project.rs` signature per `08-UI-SPEC.md:305`), `:471` `!open_keys.contains(key)`; `:447-462` tombstone pre-filter and `:469-495` `applied_keys`/`reindex_directories`/`dirty.remove` unchanged |

- Why M-04 cannot loop infinitely (`session_cache.rs` evidence — read-only):
  - `request_row` removes `key` from `self.dirty` in all three `RowLoad` match arms (`session_cache.rs:171,178,181`) — requesting an open dirty row clears its `dirty` flag, so `:342` disjunct becomes false until a new event re-dirties it.
  - `cancel_request` (`session_cache.rs:188-202`) converts `Requested` to `Loaded { stamp, rows }` (non-empty rows, `:200`) or `Unloaded` (empty rows, `:198`) and **never inserts into `self.dirty`** — so after cancelling non-open `Requested` rows, both `!open_keys.contains` predicate and `:397` filter stop matching (`matches!(load, RowLoad::Requested)` is false). No re-insert loop!
  - `trim_directory_entries` (`session_cache.rs:226-249`) trims down to `MAX_DIRECTORY_ENTRIES - DIRECTORY_LRU_HYSTERESIS` below cap counted by `directory_trim_needed` (`:218-220`) using identical `protected` predicate — passing the same `&open_keys` to both calls guarantees the next `needs_work` check is false.

---

### 2.7 `packages/desktop/features/workspace-registry/src/actions.rs` (controller, guards & add/restore probe triggers)

**Analog:** `packages/desktop/features/workspace-registry/src/actions.rs` (self) — plus `crate::availability` helpers for shared predicate & single-row enqueue to protect line budget.

**Current anchors to edit (minimal line growth — net `+4` to `+8` with shared helpers in `availability.rs`):**

1. **`set_expanded_in` both-direction unavailable guard (Batch 8B, before `apply_change`)** (`features/workspace-registry/src/actions.rs:158-169`):
   ```rust
   fn set_expanded_in(
       host: &mut dyn WorkspaceRegistryHost,
       scope: &ServerScope,
       key: &str,
       expanded: bool,
   ) -> bool {
       let changed = apply_change(host, scope, |doc, _| doc.set_expanded(key, expanded)); // :164
       if changed {
           crate::sessions::expanded_changed(host, scope, key, expanded);
       }
       changed
   }
   ```
   Insert as the **very first line of the body** (line `:164` position, BEFORE `apply_change` and before any `ensure_scope_exists`/`notReady` toast inside `apply_change`):
   `if host.registry().is_unavailable(scope, key) { return false; }` (**1 raw line**, matching `08-UI-SPEC.md:363` single-line form).
   - Covers BOTH `expanded == true` and `expanded == false` (never deletes `expanded` key via `model.rs` `set_expanded(false)` removal and never rewrites `true`).
   - All callers funnel through `set_expanded_in`: `pub fn set_expanded` (`:35-38`), `pub fn set_expanded_for` (`:417-428` → `is_current` then `set_expanded_in` at `:427`). Story `'e'` on available rows in variants `0..7` has `is_unavailable == false` → byte-identical behavior.

2. **`open_draft_for` action guard (Batch 8B — mandatory because Rune `Action::Press` bypasses `node_disabled`)** (`features/workspace-registry/src/actions.rs:615-627`):
   ```rust
   pub fn open_draft_for(
       host: &mut dyn WorkspaceRegistryHost,
       scope: &ServerScope,
       generation: u64,
       server: &ServerKey,
       directory: &str,
       tx: &mut Tx,
   ) {
       if !is_current(host, scope, generation) { // :623
           return;
       }
       host.open_draft_in(server, directory, tx); // :626
   }
   ```
   Insert between `is_current` guard and `host.open_draft_in`:
   - Shared tiny `pub(crate)` predicate `quick_new_disabled(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, server: &ServerKey, dir_key: &str) -> bool` defined in `availability.rs` (`pub(crate)` called by both `actions.rs` and `view.rs` → zero `dead_code` in 8B; add in 8B):
     ```rust
     pub(crate) fn quick_new_disabled(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, server: &ServerKey, dir_key: &str) -> bool {
         host.registry().is_unavailable(scope, dir_key) || host.server_unavailable_for_draft(server)
     }
     ```
     (If planner prefers it in `actions.rs` right under `is_current` at `:286-290` as `pub(crate)` to mirror `is_current` visibility/style, it costs ~3 compact lines in `actions.rs` and `view.rs` calls `crate::actions::quick_new_disabled` or `crate::quick_new_disabled` via `pub use actions::*` — `lib.rs:26` has `pub use actions::*;`, so a `pub(crate) fn` in `actions.rs` is ALSO visible via `crate::quick_new_disabled(...)` inside the crate! Putting it in `availability.rs` still saves the 3 lines in `actions.rs`.)
   - In `open_draft_for` (compact 2–3 lines):
     ```rust
     let key = directory_key(directory, host.host_platform());
     if crate::availability::quick_new_disabled(host, scope, server, &key) {
         return;
     }
     ```
     `directory_key` already imported at `actions.rs:10` (`use crate::path::{HostPlatform, directory_key};`). Zero `open_draft_in`/`apply_change`/`registry_mut`/Toast/route/focus side effects on early return; available healthy rows (including `health == None` or `Health::Auth`) fall through to `host.open_draft_in` unchanged.

3. **Post-add / post-restore single-row probe enqueue (Batch 8A non-visual trigger — ONLY genuine `changed == true` insert/restore)**:
   - `register_in` (`features/workspace-registry/src/actions.rs:96-130`) — current tail:
     ```rust
     let result = candidate.register(directory, platform, now); // :124
     if !result.changed {                                      // :125 — duplicate visible returns early!
         return result;
     }
     commit_candidate(host, scope, candidate);                 // :128
     result
     ```
     Change `:128` to compact `if commit_candidate(host, scope, candidate) {` block:
     ```rust
     if commit_candidate(host, scope, candidate) {
         crate::availability::request_added_row(host, scope, directory);
     }
     ```
     (net `+2` lines). `commit_candidate` returns `bool` (`actions.rs:212-216`). Because `!result.changed` already returned at `:125-127` (duplicate visible Add returns `changed: false` at `model.rs` per `08-RESEARCH.md:1827`), single-row probe enqueue fires ONLY on genuine new insert or restore — never on duplicate silent reuse (`DC-25` principle, `08-CONTEXT.md:103`). `RegisterResult` return unchanged.
   - `add_folder_in` (`features/workspace-registry/src/actions.rs:260-284`) — leave `apply_change` closure (`:266-278`) and `doc.set_expanded(&key, true)` (`:276`) **byte-identical** (REG-09 direct document auto-expand persistence intentionally does NOT go through `set_expanded_in` and is NOT blocked by availability, `08-UI-SPEC.md:370`). Inside existing `if changed` block at `:279-282`, add ONE line after `expanded_changed`:
     ```rust
     if changed {
         let key = directory_key(directory, host.host_platform());
         crate::sessions::expanded_changed(host, scope, &key, true);
         crate::availability::request_added_row(host, scope, directory);
     }
     ```
     (net `+1` line). `request_added_row` itself guards `registry_enabled` and `is_live()` and ignores `Fixture` cycle, so Story variants `0..8` and non-live fixtures never enqueue HTTP from `register_in`/`add_folder_in`.

**Budget summary for `actions.rs`:** `+1` (`set_expanded_in` in 8B) `+3` (`open_draft_for` `if` block form in 8B, or `+2` single-line `if` → keep 2–3 lines) `+2` (`register_in`) `+1` (`add_folder_in`) = **net `+7` lines → 733 raw lines** (`<=746` phase target, well under `<=760` hard and CONTEXT `<=751` cap). Do NOT reformat surrounding code, do NOT create `actions_*.rs` sibling (banned by `folder-shape` rule, `08-CONTEXT.md:103`).

**Explicitly untouched in `actions.rs` (AVL-07 / AVL-11 / Phase 7 locks):**
- Menu construction & items `open_workspace_menu` (`:630-707`) — exact 2 items `rename`/`remove` (`:657-662`) with `.danger(true)` on remove and `REGISTRY_MENU_TAG_PREFIX` tag format — zero availability branches.
- `open_rename_dialog` (`:442-469`), `submit_rename` (`:534-562`), `rename_in` (`:137-146`) — local title rename on unavailable rows keeps working with local `title` (never `Folder unavailable` string).
- `open_remove_dialog` (`:471-493`), `confirm_remove` (`:564-613`), `cancel_dialog` (`:514-532`), `close_dialog_without_focus` (`:506-512`) — unchanged Remove cancel/focus semantics (`return_focus` to unavailable header `workspace_header_key` at `:598` still mounted/focusable).
- `adopt_directory` (`:61-70`) and `sync_spelling` (`:292-347`) — probe never calls `adopt_directory` or feeds `sync_spelling`; `sync_spelling` remains only called from `after_stream` on `loaded_directories` (`lib.rs:346`, `actions.rs:308`).
- `apply_change` (`:178-210`) / `commit_candidate` (`:212-256`) — candidate clone + `commit_candidate` once on `changed`, explicit `storage_write_json` ONLY when `persists()` and `Phase::Ready` produced `write` (`:241-254`). Availability code NEVER calls `apply_change` or `commit_candidate`.

---

### 2.8 `packages/desktop/features/workspace-registry/src/view.rs` (component, Rune UI + a11y + guards — Batch 8B only)

**Primary analog:** `packages/desktop/features/workspace-registry/src/view.rs` (self) — with concrete sub-analogs in `status.rs`, `row_view.rs`, `dialog.rs` (all git-tracked).

**Imports & constants (`features/workspace-registry/src/view.rs:5-26`):**
- Reuse existing imports: `t` (`:7`), `ServerKey, ServerScope` (`:8`), `FocusExt` (`:9`), `Pal, kit` (`:10`), `single_line_title` (`:11`), `rune::{Drag, El, ..., icon, ..., text}` (`:13` — `icon` and `text` already imported!), `ic` (`:15`).
- `opencode_ui::widgets::button` already imported at `:12`; call `opencode_ui::widgets::not_allowed(...)` fully qualified exactly like `dialog.rs:43` (`dialog.rs` line 43: `let save_btn = opencode_ui::widgets::not_allowed(`) — avoids editing import line, or extend `:12` to `use opencode_ui::widgets::{button, not_allowed};` (1-line edit, clean). Either is idiomatic; fully qualified matches `dialog.rs:43` and saves touching imports.
- Reuse `pub(crate) const UI_SMALL: TextStyle = TextStyle::new(11.0, 440.0).lh(16.0);` at `view.rs:26` — **never define a second `UI_SMALL`** (`collectStyleConsts` ambiguity warning, `08-UI-SPEC.md:68`).
- Do NOT add `.cursor(...)`, `.link`, `.selectable` anywhere in `view.rs` (`cursor-allow.txt` has 0 entries for this feature, `packages/desktop/AGENTS.md:40`).

**Warning icon analog (`features/workspace-registry/src/status.rs:98-103`) — copy exact arg types (`&ic::CIRCLE_EXCLAMATION`):**
```rust
RegistryStatus::Approval => Some(
    icon(&ic::CIRCLE_EXCLAMATION, 14.0)
        .color(p.warning)
        .a11y_hidden(),
),
```
For header unavailable child: `icon(&ic::CIRCLE_EXCLAMATION, 14.0).color(p.warning).a11y_hidden().shrink_by(0.0)` (compact one-line child in `view.rs` style like `:353`). `.shrink_by(0.0)` is the correct Rune API (`place.rs:191` — `.shrink()` takes zero args at `place.rs:159`, `.shrink(0.0)` does NOT exist — `08-UI-SPEC.md:69`).

**Unavailable label & title flex pattern (`features/workspace-registry/src/view.rs:354-364` and `row_view.rs:39-43,118-134`):**
- Title stays byte-identical (`:355-363`): `text(title_text).font(opencode_ui::style::UI).color(if row_is_active { p.text } else { p.muted }).group_color(p.text).grow(1.0).shrink().min_w(0.0).dir(rune::Direction::Auto).truncate_fade()`. `title_text` still from `single_line_title(title, &fallback_title)` (`:273`) — local title never replaced by unavailable copy.
- Unavailable label: `text(t!("rune.registry.unavailable")).font(UI_SMALL).color(p.warning).shrink().min_w(0.0).truncate_fade().dir(rune::Direction::Auto)` — NO `.grow(1.0)` so on wide/medium widths it keeps full intrinsic width while title takes spare space (`08-UI-SPEC.md:331`).

**Accessible label (`sessionStatus`) & description precedents (`features/workspace-registry/src/row_view.rs:67-80`):**
```rust
// row_view.rs:67-80:
let label_status = status_label(resolved);
let row_label = match label_status {
    Some(status) => t!(
        "rune.registry.sessionStatus",
        title = title.clone(),
        status = status
    ),
    None => title.clone(),
};
let row_el = row()
    .key(elem_key)
    .role("button")
    .label(row_label)
    .append_control_description(age.clone())
```
- Header label: `let header_label = if unavailable { t!("rune.registry.sessionStatus", title = title_for_label.clone(), status = t!("rune.registry.unavailable")) } else { title_for_label.clone() };` (`title_for_label` already bound at `view.rs:294`).
- Header description/help (only when `unavailable == true`): `t!("rune.registry.unavailable.description")` passed to both `.help(...)` and `.append_control_description(...)` (`t!` no-arg returns `&'static str` which implements `Into<String>` and `AsRef<str>` — `opencode-i18n/src/lib.rs:61,64-66`). Conditionally attach via `if unavailable { header_el = header_el.help(desc).append_control_description(desc); }` so available rows do not call `append_control_description` at all (`08-UI-SPEC.md:185`).
- Official server-unavailable key: `t!("session.error.unreachable")` directly — `t!` does exact `Key::named` lookup with NO `rune.` auto-prefix (`opencode-i18n/src/lib.rs:63-78`, `t!` uses `$crate::key!($key)` → `Key::named(KEYS, $key)`). Official-key usage precedent inside this feature: `dialog.rs:35` `button(t!("common.cancel"), ...)` and `dialog.rs:44` `t!("common.save")` (both `locales/official/` keys, no `rune.` prefix). NEVER write `t!("rune.session.error.unreachable")` (would panic/fail compile-time `Key::named` lookup).

**Child insertion order trap — CRITICAL Rune `El` builder detail (`view.rs:295-426`):**
`El::child(...)` **appends** children in call order. Current chain order is chevron (`:347`) → folder (`:353`) → title (`:354`) → quick-new (`:365`) → More (`:395`).
To place `[warning icon, unavailable label]` **between title and quick-new** (`08-UI-SPEC.md:321` item 4, Interaction §0 visual order), you MUST split the chain BEFORE quick-new:
- Build `let header_base = row().key(elem_key).role("button").label(header_label)...on_key(...).child(chevron).child(folder_icon).child(title_text_el);`
- Then `let header_mid = if unavailable { header_base.help(desc).append_control_description(desc).child(warn_icon).child(unavail_label) } else { header_base };`
- Then chain `header_mid.child(quick_new_wrapped).child(more_el)` (or `let mut header_mid = header_base; if unavailable { header_mid = header_mid.help(desc).append_control_description(desc).child(warn_icon).child(unavail_label); } header_mid.child(quick_new_wrapped).child(more_el)`).
Appending icon/label after More (if simply added to the end of current chain) would put them to the RIGHT of More and fail UI-SPEC 321. Also preserves `.expanded(open)` (`:299`) + `.focusable(true)` (`:300`) + `.press_on_return()` (`:301`) + `.position_in_set(index + 1, total)` (`:302`, original visible index & total unchanged) + `.focus_inset(p)` (`:309`) + `.hover_group_focus()` (`:310`).
- **NEVER add `.disabled` / `.aria_disabled` / `.aria_disabled_pressable` to header** (`08-UI-SPEC.md:334-343` — they set `a11y.disabled`/`focus.disabled`, breaking right-click/`Shift+F10` menu, drag, and focus). `row_is_active` at `:293` becomes `active || open` (on available rows `open == expanded` so identical; `active` computation in `sidebar` `:79-89` unchanged).

**Header `on_press` guard order (`view.rs:314-320` + `take_drag_press` at `:546-552`):**
Current:
```rust
.on_press(move |s: &mut H, tx: &mut Tx| {
    if take_drag_press(s, &press_key) { // :315
        return;
    }
    let _ = set_expanded_for(s, &press_scope, press_generation, &press_key, !expanded); // :318
    tx.instant();
})
```
Required exact order (`08-UI-SPEC.md:348-358`):
```rust
.on_press(move |s: &mut H, tx: &mut Tx| {
    if take_drag_press(s, &press_key) {
        return;
    }
    if unavailable {
        return;
    }
    let _ = set_expanded_for(s, &press_scope, press_generation, &press_key, !open);
    tx.instant();
})
```
(`unavailable: bool` is `Copy` so `move` closure captures it freely; `take_drag_press` stays FIRST per M-05.)

**`sidebar` row loop (`view.rs:76-137`, consumer #1):**
- Replace `let expanded = doc.expanded(&key);` (`:78`) with `let reg = s.registry(); let open = reg.row_open(&scope, &key); let unavailable = reg.is_unavailable(&scope, &key);` (or read from `s.registry()` twice — `reg` bound inside loop or before loop; careful: `s.registry()` returns `&State` borrowed from `s`, holding `let reg = s.registry();` before loop is fine since `s` is `&H` in `sidebar`).
- Pass `open` (instead of `expanded` at `:102`) and `unavailable` into `workspace_row` (`workspace_row` params at `:258`: change `expanded: bool` to `open: bool, unavailable: bool` — `#[allow(clippy::too_many_arguments)]` already present at `:248`).
- Change `:114` `if expanded {` → `if open {`, and `:115` `let sessions = s.registry().sessions_for(&scope, &key);` → `let sessions = s.registry().rendered_sessions_for(&scope, &key);`. When `open == false` (unavailable OR collapsed), ZERO body mounts — neither session rows nor `registry-empty-<key>` `noSessions` (`row_view.rs:30-44` `noSessions` is inside `session_rows` which is only called inside `if open` — `08-UI-SPEC.md:177,519`).
- Leave `chevron` (`:348-351`, change `if expanded` → `if open` keeping `.mirror_in_rtl()`), `folder` (`:353`), `row_is_active` fill/hover (`:311-313`), More button attributes/handlers (`:395-426`, ADD `.shrink_by(0.0)` to `.size(22.0, 22.0)` per `08-UI-SPEC.md:327`), `on_secondary_press` (`:321-332`), `on_drag` (`:333-335`), `on_layout_tx` (`:336-343`), `on_key` (`:344-346`) untouched.

**`focus_order` (consumer #3, `view.rs:429-449`):**
Bind `let reg = s.registry(); let Some(doc) = reg.get(&scope) else { return out; };`, keep `out.push(format!("workspace:{key}"));` (`:439`) for **ALL** visible headers including unavailable (they remain focusable and keyboard-traversable), change `:440` to `if !reg.row_open(&scope, &key) { continue; }` and `:443` to `let sessions = reg.rendered_sessions_for(&scope, &key);`. Leave `on_row_key` (`:451-474`) untouched — `if ev.mods != Mods::NONE { return false; }` at `:452-454` preserves `Shift+F10` native menu (`AVL-11`).

**Quick-new leaf `DC-16` Option A construction (`view.rs:365-394`, analogs `dialog.rs:42-53`, `widgets.rs:42-44`, `home/projects.rs:47-53`):**
Copy `not_allowed` wrapper pattern from `dialog.rs:42-53`:
```rust
// dialog.rs:42-53:
let save_disabled = empty;
let save_btn = opencode_ui::widgets::not_allowed(
    button(t!("common.save"), ButtonVariant::Contrast)
        .disabled(save_disabled)
        .on_press(|s: &mut H, tx: &mut Tx| {
            submit_rename(s, tx);
            tx.instant();
        })
        .build(&k)
        .key("registry-rename-save"),
    save_disabled,
);
```
Copy conditional `.opacity(0.6).disabled(true)` branch pattern from `home/projects.rs:48-53`:
```rust
// home/projects.rs:48-53 — copy the CONDITIONAL SHAPE ONLY (NOT line 37's inline .cursor(...)):
let add = nav_row(p, "home-add-project-empty", &ic::FOLDER_ADD_LEFT, t!("home.project.add")).w_full();
rows = rows.child(if failed {
    add.opacity(0.6).disabled(true)
} else {
    add.on_press(|s: &mut App, tx: &mut Tx| add_project(s, tx))
});
```
`not_allowed` body (`crates/opencode-ui/src/widgets.rs:42-44`): `if disabled { control.hit().cursor(rune::Cursor::NotAllowed) } else { control }` — already approved in `cursor-allow.txt` internally, so `view.rs` adds zero `.cursor` calls and right-click on disabled quick-new walks ancestors to header menu (`08-UI-SPEC.md:339,444`).

In `workspace_row`, compute before building chain:
- `let row_unavailable = unavailable;` (already param `unavailable`); server cached health via `_s` param (`workspace_row` first param currently `_s: &H` at `:250` — rename to `s: &H` and use `s`):
  `let server_unavailable = s.server_unavailable_for_draft(server);`
  `let quick_disabled = crate::availability::quick_new_disabled(s, scope, server, key);` — using the ONE shared `quick_new_disabled` helper from `availability.rs` guarantees view disabled state and `open_draft_for` guard cannot drift (`08-CONTEXT.md:54,121`).
- Reason with folder-unavailable precedence: `let reason = if row_unavailable { t!("rune.registry.unavailable") } else { t!("session.error.unreachable") };` (type `&'static str`).
- Build `let quick_el = el().key(format!("registry-new-draft-{key}")).role("button").label(t!("rune.registry.newDraftIn", title = title_for_label.clone())) .focusable(true).press_on_return().size(22.0, 22.0).shrink_by(0.0).radius(4.0).center().focus_inset(p).hover(p.hover).press(p.pressed) .help(if quick_disabled { reason.to_owned() } else { t!("rune.registry.newDraftIn", title = title_for_label.clone()) }) .on_press(...unchanged closure with take_drag_press + open_draft_for...) .child(icon(&ic::EDIT, 14.0).color(p.icon_faint).group_color(p.icon));` (keep `title_for_label` clones consistent so borrow/move order compiles — compute `new_draft_help = t!("rune.registry.newDraftIn", title = title_for_label.clone())` into a local `String` before closures to avoid moving `title_for_label` twice: current code at `:369-370` relies on `t!` macro borrowing `title_for_label` by ref for `format` — `$value as &dyn Display` in `i18n/src/lib.rs:68` borrows `title_for_label` without moving, so existing double use works; keep same pattern).
- Then `let quick_el = if quick_disabled { quick_el.disabled(true).opacity(0.6).append_control_description(reason) } else { quick_el };` — when `!quick_disabled` this adds **zero** `.disabled(false)`, **zero** `.opacity`, **zero** `.append_control_description` changes and keeps original `newDraftIn` `.help` (`08-UI-SPEC.md:42,441`).
- Wrap with `let quick_el = opencode_ui::widgets::not_allowed(quick_el, quick_disabled);` and `.child(quick_el)` in `header_mid` chain before `.child(more_el)`.
- Note on icon hover: keep `.child(icon(&ic::EDIT, 14.0).color(p.icon_faint).group_color(p.icon))` byte-identical (`08-UI-SPEC.md:140` — quick-new icon never turns `p.warning`). Only TWO new `p.warning` sites in whole header: warning icon and unavailable label.

---

### 2.9 `packages/desktop/features/workspace-registry/src/focus.rs` (service lookup — Batch 8B only, consumer #9)

**Analog:** `packages/desktop/features/workspace-registry/src/focus.rs` (self — `rendered_session_owner` and untouched helpers)

**Current verbatim block (`features/workspace-registry/src/focus.rs:251-286`):**
```rust
pub(crate) fn rendered_session_owner(
    host: &dyn WorkspaceRegistryHost,
    elem_key: &str,
) -> Option<(String, String)> {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let doc = host.registry().get(&scope)?; // :257
    for entry in doc.visible() {
        let key = directory_key(&entry.directory, platform);
        if key.is_empty() || !doc.expanded(&key) { // :260
            continue;
        }
        let sessions = host.registry().sessions_for(&scope, &key); // :263
        for session in sessions.iter() {
            if session_elem_matches(elem_key, &key, session) {
                return Some((key, elem_key.to_owned()));
            }
        }
    }
    None
}
```
Exact minimal edit inside `rendered_session_owner` ONLY (net `0` lines):
- `:257` → `let reg = host.registry(); let doc = reg.get(&scope)?;` (or two lines — budget target `<=495` allows +1 line).
- `:260` → `if key.is_empty() || !reg.row_open(&scope, &key) {`
- `:263` → `let sessions = reg.rendered_sessions_for(&scope, &key);`

**Zero-diff neighbors to cite in plan so executor doesn't touch them:**
- `session_elem_matches` (`focus.rs:275-286`) — exact `strip_prefix("registry-row-session:")` → `strip_prefix(dir_key)` → `strip_prefix(':')` → `rest == session.id` string equality, **NO `split(':')`** (`IN-03` stays closed — byte-identical).
- `visible_directory_keys` (`focus.rs:288-301`) — iterates ALL `doc.visible()` `dir_key`s without any `expanded`/`row_open` filter (`:294-300`), so when a focused session row's body unmounts on availability flip, the owning unavailable header (`registry-row-workspace:<dir_key>`) IS in `visible_keys` and remains a valid focus-restore target. Leave byte-identical.
- Wake execution style reference if needed: `focus.rs:314-324` `WakeDirective::{Keep, At, Cancel}` → `tx.wake_at_key(SESSION_FOCUS_WAKE_KEY, due)` / `tx.cancel_wake(SESSION_FOCUS_WAKE_KEY)` (`SESSION_FOCUS_WAKE_KEY` at `focus.rs:19` is `0x7773_6672_3030_3031`, distinct from probe key `0x7773_7072_3030_3031`). Rest of `focus.rs` (`SessionFocusRestore` machine, `poll_focus_restore`, `row_focus_lost`) zero diff (`08-UI-SPEC.md:614`).

---

### 2.10 `packages/desktop/apps/desktop/src/workspace/registry.rs` (adapter bridge & registration wiring)

**Analog:** `packages/desktop/apps/desktop/src/workspace/registry.rs` (self) + `packages/desktop/apps/desktop/src/session/composer/location_missing/mod.rs:554-561` (`Feature::register` slot/close pattern — git-tracked verified)

**`mod probe;` declaration & imports:**
- Add `mod probe;` after `use crate::App;` (`registry.rs:24`) or right before `pub(crate) static WORKSPACE_REGISTRY` (`:26`) — 1 line. Private module `probe` items declared `pub(super)` (or private — parent `registry` can access child's private items in Rust) are called as `probe::PROBE_POOL`, `probe::run_work`, `probe::drain_done`, `probe::close_window`. Resolves to `apps/desktop/src/workspace/registry/probe.rs` because `workspace/mod.rs:3` is `pub mod registry;`.
- Extend existing crate-root import brace list (`registry.rs:12-16`) with `ProbeBatch, ProbeCompletion` (DTOs come from feature crate root `pub use` — never import `Server` into `registry.rs` for trait).

**`registry_mut` verified semantics — read and confirmed for `08-CONTEXT.md:45` evidence:**
```rust
// apps/desktop/src/workspace/registry.rs:271-278:
impl WorkspaceRegistryHost for App {
    fn registry(&self) -> &RegistryState {
        self.kernel.slots.get(&WORKSPACE_REGISTRY)
    }

    fn registry_mut(&mut self) -> &mut RegistryState {
        self.kernel.slots.get_mut(&WORKSPACE_REGISTRY)
    }
```
- `registry_mut()` is literally `self.kernel.slots.get_mut(&WORKSPACE_REGISTRY)` (`StateSlots::get_mut` at `crates/opencode-kernel/src/slots.rs:331-336`: returns `&mut T` and bumps `Tracked` cell version via `require_mut`). **There is NO `Drop` on `State` (`state.rs` full read — zero `impl Drop`) and ZERO storage write inside `registry_mut()`/`get_mut()`.**
- Storage write on `App` happens ONLY inside `storage_write_json` (`registry.rs:308-310` `crate::storage::set_json(namespace, key, value)`), which feature code invokes explicitly in `commit_candidate` (`actions.rs:252-254`, only when `persists()` and `Phase::Ready` `Some(value)` from `candidate.to_json()`) and `persist_user_offset` (`scroll.rs:430-432`).
- Therefore mutating `ScopeState.availability` (an interior `RefCell` inside `State` in the slot, NOT inside `WorkspaceRegistry` doc `phase`) NEVER changes `doc.to_json()` / `workspace-registry.v1` `value` / `updated_at` in storage, and a bare `let _ = host.registry_mut();` executed once per batch (only when visible `forces_closed` set flipped) performs a pure slot version bump to repaint sidebar with zero storage write and zero `phase` mutation (`Booted`/`BootedDirty` never promoted/touched). Record this verified chain in plan/SUMMARY as required by `08-CONTEXT.md:45`.

**`stamp` cached-health reactivity addition (Batch 8B)** (`apps/desktop/src/workspace/registry.rs:72-114`, tuple at `:100-105`):
Current:
```rust
    (
        s.kernel.slots.version(&crate::tabs::pins::PINS),
        s.kernel.slots.version(&crate::tabs::sections::SECTIONS),
        crate::servers::version(),
        crate::servers::runtime::version(),
    )
        .hash(&mut h);
```
Append `crate::servers::health::version()` as 5th tuple element (1-line in-place change or +1 line if multi-line — fits `<=645` budget easily):
`crate::servers::health::version(),` — `pub fn version() -> u64` at `apps/desktop/src/workspace/servers/health.rs:200-201` (pure thread-local counter read, `u64: Hash`).
Official precedent in sidebar stamp tuple: `apps/desktop/src/shell/view/sidebar.rs:325-333` includes `crate::servers::health::version()` at `:328`. `shell/view/sidebar.rs` itself stays **zero diff** (it already calls `crate::registry::stamp` at `:290` per `08-UI-SPEC.md:432`).
Leave `stamp` lines `:82-83` (`has_expanded_rows(s)` / `has_visible_time_rows(s)`) and conditional `:107-112` hashing unchanged — they automatically narrow via `row_open` from `state.rs`. Do NOT add `availability` map hashing into `stamp` (`08-RESEARCH.md:545`).

**Stale reconnect comment update (`registry.rs:255-256`):**
Current:
```rust
/// Notification-only reconnect hook: clears the active scope's session cache/tombstones and
/// schedules one full visible-table reload without any availability probe.
```
Update to remove `"without any availability probe"` and state: reconnect schedules one availability re-probe over all visible rows and reloads session data for open (`row_open`) rows only. `on_reconnected` body (`:257-262`) itself stays unchanged (`if !registry_mode(s) { return; }` then `let _ = opencode_feature_workspace_registry::session_reconnected(s);`).

**`WorkspaceRegistryHost` impl additions (`registry.rs:292-295` — insert right after `registry_enabled`):**
```rust
    fn registry_enabled(&self) -> bool {
        registry_mode(self)
    }
```
Add:
```rust
    fn server_unavailable_for_draft(&self, server: &ServerKey) -> bool {
        let h = crate::servers::health::get(server);
        matches!(h.as_ref(), Some(opencode_servers::health::Health::Stopped)) || opencode_servers::health::is_failed(h.as_ref())
    }

    fn run_probe_work(&self, batch: ProbeBatch) {
        probe::run_work(self, batch);
    }

    fn drain_probe_completions(&self) -> Vec<ProbeCompletion> {
        probe::drain_done(self)
    }
```
- `crate::servers::health::get` resolves via `exports.rs:59` (`pub(crate) use crate::workspace::{... servers ...}` — verified `exports.rs:51-65` line 59 is `servers,`) to `apps/desktop/src/workspace/servers/health.rs`; `get` at `health.rs:178` is pure thread-local `HEALTH` `RefCell` read (`pub fn get(key: &ServerKey) -> Option<Health> { HEALTH.with_borrow(|h| h.state.health(h.resolve(key))) }`), zero HTTP/timer. `opencode_servers` direct dep at `apps/desktop/Cargo.toml:92`; `is_failed` at `crates/opencode-servers/src/health.rs:451-453` matches `Health::Probe(ProbeResult::Unreachable | ProbeResult::Unauthorized) | Health::Incompatible`. `Health` enum variants at `crates/opencode-servers/src/health.rs:18-27` (`Probe`, `Checking`, `Incompatible`, `Starting`, `Auth`, `Stopped`) — `None`/`Checking`/`Starting`/`Auth` all return `false`.

**`Feature::register` slot + close registration (`registry.rs:524-525,557-559`):**
Current:
```rust
    fn register(&self, builder: &mut KernelBuilder<App>) {
        builder.register_slot(&WORKSPACE_REGISTRY); // :525
```
Add immediately after `:525`:
`builder.register_slot(&probe::PROBE_POOL);` (+1 line).
After `builder.add_setup("workspace_registry.prepare", ...)` at `:557-559`, add (unconditional — NOT cfg-gated, so native closes pool threads too):
`builder.add_close("workspace_registry.close", probe::close_window);` (+1 line; `KernelBuilder::add_close` returns `&mut Self` at `crates/opencode-kernel/src/lib.rs:205-208` so chaining after `add_setup` or standalone statement both work).
- `add_close` analog in another feature: `session/composer/location_missing/mod.rs:554-561` (`builder.register_slot` → `builder.add_setup` → `builder.add_close` → `builder.schedule` — note `location_missing`'s `add_close` is cfg-gated for wasm split, ours MUST be unconditional).
- Leave overlay registrations (`:526-556`) and both `schedule` blocks (`:560-571`, including `INGEST_HYDRATE` `poll` and `DERIVE_TIMELINE` `workspace_registry.after_stream` `.after_all(&["tick.stream", "jobs.poll"])`) **byte-identical** — scheduler topology already exists, zero new `.after` edges (`08-RESEARCH.md:1814`).

---

### 2.11 `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (Story harness — Batch 8B only)

**Analog:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (git-tracked self — Phase 7 variant 7 append precedent)

**Current exact anchors (verified by full Read this session — `wc -l` = 693):**
- `VARIANTS` (`:18-27`):
  ```rust
  const VARIANTS: &[(&str, usize)] = &[
      ("Empty", 0),
      // ... indices 1..6 byte-identical ...
      ("Scroll restore & retry", 7),
  ];
  ```
  Insert after line `:26` (`    ("Scroll restore & retry", 7),`): **`    ("Availability", 8),`** (+1 line, `VARIANTS` index 8). `VARIANTS[0..=7]` byte-identical.
- `KEYS` (`:45-182` — 20 existing items byte-identical):
  Line `:181` is `    Trigger::key('v', "Run scroll restore scenarios", |s, _| v11::advance(s)),` (single-line `Trigger::key` style to copy!). Insert after `:181` (before `];` at `:182`):
  `    Trigger::key('p', "Step availability observation", |s, _| v11::advance_availability(s)),` (+1 line, single line).
  `'p'` is verified unused among existing chars `{'r'}` (`replay` at `:46`) ∪ `{'a','d','x','t','b','g','u','n','f','h','m','q','o','e','s','c','l','y','v'}` (`:47-181`) — note `'u'` is taken at `:80` (`Register the beta directory`) and `'a'` at `:47` (`Register the gamma directory`).
- Match arm in `reset` (`:338`, in-place edit +0 lines):
  Replace `        7 => v11::fixture_value(s),` with `        7 | 8 => v11::fixture_value(s),`. All `1..6` arms and `_ =>` (`:339`) byte-identical.
- Seed AFTER `install` (`:341-342`, insert +1 line):
  Current:
  ```rust
  let scope = active_scope(s);
  install(s, scope, &value);
  ```
  Immediately after `    install(s, scope, &value);` insert:
  `    if *s.fixture_run.variant == 8 { v11::seed_fixture(s); }`
  Why AFTER `install`: `install` (`lib.rs:61-65`) runs `state.scopes.insert(scope, ScopeState::new(Phase::Ready(doc)))` which **replaces the entire `ScopeState`** (wiping `availability`), so seeding inside `v11::reset` or `fixture_value` (before `install`) would be erased on reset/replay (`08-UI-SPEC.md:477`).
- Panel render gate in `view` (`:541`, in-place edit +0 lines):
  Current:
  ```rust
  if *s.fixture_run.variant == 7 {
      root = root.child(v11::panel(s, p));
  }
  root.child(
      text("Evidence\nModel/Story evidence only — in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.")
          .color(p.faint),
  )
  ```
  Replace `:541` with `    if *s.fixture_run.variant == 7 || *s.fixture_run.variant == 8 {` — keep `:542` `root = root.child(v11::panel(s, p));` (which internally dispatches variant 8 to `panel8`), `:543` `}` and `Evidence` `:544-547` **byte-identical** (never duplicate `Evidence` inside `panel8`). Do NOT add a second `if variant == 8` block.
- **Do NOT add** any `use` or `mod` in main Story (`mod v11;` already at `:16`, all new types used in `v11.rs` imported there).

**Line math:** 3 single-line insertions (`+3`) + 2 single-line in-place edits (`+0`) = **net +3 → 696 raw lines** (target `<=700`, hard `<=720`; `08-UI-SPEC.md:474-479` exact 5-edit contract). Even if line 4 is expanded to a 3-line `if` block it is 698 (`<=700`), but single line matches `v11.rs:54` guard style and 696 target. Never run `cargo fmt`/`rustfmt` on this file (`cargo fmt` would explode multi-line `json!` blocks and blow past 720).

---

### 2.12 `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (Story helpers — Batch 8B only)

**Analog:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (git-tracked parent Story harness — read-only slot reads at `Story:108-118,126-133,143-148`, `json!` fixtures at `:243-340`); also modify current working-tree `v11.rs` (Phase-7 file, untracked under no-`git add` rule — NOT a gitignored mirror — mandated by `ROADMAP.md:154,157`) in place using its own variant-7 patterns below.

**Existing `v11.rs` patterns to preserve/copy (current pre-edit `file:line` — read directly this session):**
- Imports (`v11.rs:5-14`) — crate-root imports from `opencode_feature_workspace_registry` ONLY (extend this block with `AvailabilityEffect, AvailabilityEvent, AvailabilityState, KnownAvailability, ProbeAnswer, ProbeFailKind, RowAvailability, availability_step, directory_key, seed_availability_for_fixture` + `KnownAvailability`; `WorkspaceRegistry` already imported at `:8` for `.scroll_top()`/`visible()` or drop unused imports — careful: keep every existing import still used by compacted variant 7 so zero `unused_imports` warning!). Add `use opencode_kit::servers::ServerScope;` (matches `Story:9`) and extend `use std::cell::Cell;` (`:5`) to `use std::cell::{Cell, RefCell};` for `AVL_LAST_NOTE` (`RefCell<String>`). No star imports, no import aliases.
- `thread_local!` + `const { ... }` initializer pattern (`v11.rs:16-21`):
  ```rust
  thread_local! {
      static PREVIEW_STAGE: Cell<usize> = const { Cell::new(0) };
      static LAST_PREVIEW_CHANGED: Cell<Option<bool>> = const { Cell::new(None) };
  }
  ```
  Add collision-free statics in their own or same `thread_local!` block (names locked by `08-UI-SPEC.md:497`, no clash with `TraceRun`/`fx_tag`/`phase_tag`/`count_*`/`PREVIEW_STAGE`/`LAST_PREVIEW_CHANGED`/`b1..b6`):
  `static AVL_DEMO_STEP: Cell<usize> = const { Cell::new(0) };`
  `static AVL_LAST_NOTE: RefCell<String> = const { RefCell::new(String::new()) };` (`String::new()` is `const fn`, valid in `const { RefCell::new(...) }`).
- Pure static-only `reset8` (`08-UI-SPEC.md:501`):
  `fn reset8() { AVL_DEMO_STEP.set(0); AVL_LAST_NOTE.borrow_mut().clear(); }` (compact 1–3 lines, **no `App`/slot/`tx` parameter or access**).
  Existing `reset` (`v11.rs:48-51`) keeps its two static resets and appends `reset8();`:
  ```rust
  pub(super) fn reset(_s: &App) {
      PREVIEW_STAGE.set(0);
      LAST_PREVIEW_CHANGED.set(None);
      reset8();
  }
  ```
- Single-line variant guard precedent (`v11.rs:53-55` — already passed clippy/builds, do NOT run rustfmt):
  ```rust
  pub(super) fn advance(s: &mut App) {
      if *s.fixture_run.variant != 7 { return; }
      // ...
  ```
  Apply exact single-line guards:
  - `fixture_value` (`:25`) first body line: `if *s.fixture_run.variant == 8 { return fixture8_value(s); }` then existing variant 7 body.
  - `panel` (`:61`) first body line: `if *s.fixture_run.variant == 8 { return panel8(s, p); }` then existing variant 7 body.
  - `advance` (`:54`): keep `if *s.fixture_run.variant != 7 { return; }` UNCHANGED → `'v'` in variant 8 is a total no-op.
  - `pub(super) fn seed_fixture(s: &mut App)`: first line `if *s.fixture_run.variant != 8 { return; }`.
  - `pub(super) fn advance_availability(s: &mut App)`: first line `if *s.fixture_run.variant != 8 { return; }` (guarantees `'p'` in variants `0..7` touches zero statics, zero `App`, zero `LAST_OPERATION`/`record_operation`, zero slot).

**Pure trace builder patterns to copy (`v11.rs:175-188,209-227` and `b1..b6`):**
- Effect tag mapper with exhaustive 3 arms (no `_`, never `{:?}` Debug-format effects which contain `directory` strings in `StartProbe`):
  `fn avl_fx_tag(e: &[AvailabilityEffect]) -> String` — if `e.is_empty()` return `"-"` (`v11.rs:176-178`), else `.iter().map(|x| match x { AvailabilityEffect::StartProbe { .. } => "sp", AvailabilityEffect::WakeAt(_) => "w", AvailabilityEffect::CancelWake => "cw" }).collect::<Vec<_>>().join(",")` (`08-UI-SPEC.md:564`).
- Per-event detail line format (`08-UI-SPEC.md:565`): `format!("ev={} fx={} in_flight={} queued={}", tag, avl_fx_tag(&fx), st.in_flight_count(), st.queued_count())` — compact `push` helper on a small local `AvlTrace` struct (or local closure taking `&mut AvailabilityState, &mut Vec<String>, &str, AvailabilityEvent` — closure avoids struct boilerplate lines and never captures conflicting borrows; struct method modeled on `TraceRun::push` at `:209-227` also fine, keep compact).
- Safe tag extraction without `unwrap()`/`expect()` (`08-UI-SPEC.md:552,558`): `ProbeTag` is `Clone` not `Copy`, so use:
  `let tag0 = fx1.iter().find_map(|e| match e { AvailabilityEffect::StartProbe { tag, .. } => Some(tag.clone()), _ => None });`
  then feed next step conditionally:
  `let fx2 = if let Some(tag0) = tag0 { availability_step(&mut st, AvailabilityEvent::Complete { tag: tag0, key: key0, answer: ProbeAnswer::Available, now: 0.1 }) } else { Vec::new() };`
  where `key0` was also extracted via `.and_then`/`find_map` (`key.clone()`). For script 2 find `u1` and `a1` tags by `key == "u1"` / `key == "a1"` guard inside `find_map` (`Some((key.clone(), tag.clone()))` tuples avoid separate lookups).
- **Zero assertions / zero panics in Story** (`08-UI-SPEC.md:551-552`, `packages/desktop/AGENTS.md:28`): NO `assert!`/`assert_eq!`/`debug_assert!`/`unwrap()`/`expect()`/`panic!`/`unreachable!` anywhere. Script 3 compares `let before = st.clone(); ... st == before && fx.is_empty()` into a local `bool unchanged_all` and formats `unchanged={}` (`08-UI-SPEC.md:560`).
- Determinism: fixed `now` `f64` literals (`0.0, 0.1, 1.0, 2.0, ...` per `08-UI-SPEC.md:558-561`), pure machine internal `BTreeMap`/`VecDeque` → two runs produce byte-identical summary and detail strings.
- Four exact labels in fixed order (`08-UI-SPEC.md:196,575`) and exact `summary` format strings from `08-UI-SPEC.md:558-561` table:
  1. `"concurrency cap 4 over 6 rows"` → `format!("start_first={} start_next={} max_in_flight={} queued_after={}", sp1, sp2, max_flight, queued_2)` (expected values `start_first=4 start_next=1 max_in_flight=4 queued_after=1`).
  2. `"Inconclusive preserves prior known"` → `format!("probing_unavail_closed={} inconcl_unavail_kept={} probing_avail_open={} inconcl_avail_open={} first_inconcl_not_unavail={}", ...)` (all five booleans computed `true`).
  3. `"stale tag completions ignored"` → `format!("stale_ignored={} of=4 unchanged={} not_marked_unavailable={}", ignored, unchanged_all, !st.row_forces_closed("r0"))` — attacks use `ProbeAnswer::Missing` (malicious would-mark-unavailable answer) with mutated `row_attempt`/`batch_epoch`/`generation` (`wrapping_add(1)`), then `Invalidate` + late `base_tag` `Complete` (4 checks total, `of=4` literal). Expected `stale_ignored=4 of=4 unchanged=true not_marked_unavailable=true`.
  4. `"incremental and idle tick zero probe"` → `format!("events=3 effects={} starts={} state_unchanged={}", all.len(), starts_in(&all), st == before)` — setup begins round and completes `Available` FIRST, then `let before = st.clone();` snapshot, then feed ① `AvailabilityEvent::SessionChanged` (unit variant — NO `now` field per `08-CONTEXT.md:119`!), ② `AvailabilityEvent::Tick { now: 5.2 }`, ③ `AvailabilityEvent::Tick { now: 20.0 }`, count `StartProbe { .. }` via `matches!` into `starts_in`. Expected `events=3 effects=0 starts=0 state_unchanged=true`. Detail block is static concatenation of 4 scenarios' `detail` vectors (never depends on `'p'`).

**Fixture & `'p'` stage pattern (`08-UI-SPEC.md:511-538` + `08-CONTEXT.md:119-123`):**
- Neutral directories via `s.host_platform()` match (`v11.rs:28-31` precedent):
  Win32 `"D:\\work\\avl-missing"`, `"D:\\work\\avl-open"`, `"D:\\work\\avl-closed"`, `"D:\\work\\avl-missing-collapsed"`; POSIX `"/work/avl-missing"`, `"/work/avl-open"`, `"/work/avl-closed"`, `"/work/avl-missing-collapsed"`. Titles `"avl-missing"`, `"avl-open"`, `"avl-closed"`, `"avl-closed-unavail"` (`order` 0..3, `createdAt` 10/20/30/40). Neutral non-personal paths (no `/Users/`, no session ids).
- `fixture8_value(s: &App) -> serde_json::Value` (private `fn` — called by `fixture_value` in same module, zero `dead_code`): pure `json!` with `"version": "workspace-registry.v1"`, 4 entries (keys `directory`, `title`, `order`, `createdAt`), `"scrollTop": 0`, `"expanded": { (k0_key): true, (k1_key): true }` using `directory_key(&dir, s.host_platform())` for `k0_key`/`k1_key` (never raw path strings as map keys on Win32 — `directory_key` normalizes). Never call `install` inside `fixture8_value` (main Story `reset` calls `install` at `:342`).
- `seed_fixture(s: &mut App)` (`pub(super)`): variant 8 guard first line, compute 4 `(dir_key, RowAvailability)` pairs (`k0` `Unavailable`, `k1` `Available`, `k2` `Available`, `k3` `Unavailable`), call `let _ = seed_availability_for_fixture(s, &scope, rows_vec);` (`s: &mut App` coerces to `&mut dyn WorkspaceRegistryHost` exactly like `install(s, scope, &value)` at `Story:342` — `s` is `&mut App` parameter; `scope = s.active_server_scope()` computed into a local `let scope` before passing `s` so borrow of `s` ends before `&mut` move — `s.active_server_scope()` takes `&self` and returns owned `ServerScope`, statement ends before `seed_availability_for_fixture(s, ...)` so non-overlapping even inline `&s.active_server_scope()`? Use local `let scope = s.active_server_scope();` to be safe — 1 line). Then `AVL_DEMO_STEP.set(0); AVL_LAST_NOTE.borrow_mut().clear();` (`08-UI-SPEC.md:520`).
- `advance_availability` (`pub(super)`): guard variant `8`; `let next = (AVL_DEMO_STEP.get() + 1) % 5; AVL_DEMO_STEP.set(next); apply_avl_stage(s, next);` (`08-UI-SPEC.md:525`).
- `apply_avl_stage(s: &mut App, stage: usize)` — pure function of `stage`:
  - Compute `k0` raw directory by platform and `k0_key = directory_key(&dir0, s.host_platform())`, `scope = s.active_server_scope()`.
  - `last_change` string: stage `0`/`2`/`3`/`4` use `"none".to_owned()` (or `&'static str` — use `let mut last_change = "none".to_owned();` and `last_change = changed.to_string();` in stage 1, or `let last_change_str: &str` lifetime — simplest `String`: `let last_change = if stage == 1 { ... changed.to_string() } else { "none".to_owned() };` computed in a `let last_change = match stage { ... }` block returning `String` so `const`/no-`mut` style preserved).
  - Seed/update `k0` availability via `seed_availability_for_fixture(s, &scope, vec![(k0_key.clone(), row_for_stage)])` (per-key `seed_row` upsert preserves other rows):
    - `0` → `RowAvailability::Unavailable`
    - `1` → first ensure `k0` `Unavailable` (seed `Unavailable`), then read `let stored = ...` `doc.expanded(&k0_key)` (`true` normally) and call `let changed = opencode_feature_workspace_registry::set_expanded(s, &k0_key, !stored);` (real `pub set_expanded` → `set_expanded_in` guard returns `false` with zero write), set `last_change = changed.to_string()`.
    - `2` → `RowAvailability::Available` (recovery auto-opens `row_open` via stored `expanded=true` — NEVER call `set_expanded`)
    - `3` → `RowAvailability::Probing { attempt: 2, last: KnownAvailability::Available, deadline: 12.0 }` (**explicit `deadline` field per `08-CONTEXT.md:119`**, fixed literal — Story never feeds `Tick` to machine so it never expires in fixture)
    - `4` → `RowAvailability::Unavailable` (`_` default also `Unavailable` or exhaustive `match stage` over `0..=4` with `_` fallback safe).
  - After stage mutation, read real in-memory slot via **read-only** `let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY);` (precedent `v11.rs:94` and `Story:111-112,126,146` — NEVER `get_mut`/`registry_mut` in Story):
    - `let doc = reg.get(&scope);`
    - `let expanded0 = doc.is_some_and(|d| d.expanded(&k0_key));` (or `map_or(false, ...)`)
    - `let open0 = reg.row_open(&scope, &k0_key);`
    - `let unavail0 = reg.is_unavailable(&scope, &k0_key);`
    - `let json_expanded0 = doc.and_then(|d| d.to_json().get("expanded")...)` — careful temporary lifetime: `to_json()` returns owned `Value` temporary; bind `let json_value = doc.map(|d| d.to_json());` then `let json_expanded0 = json_value.as_ref().and_then(|v| v.get("expanded")).and_then(|m| m.get(&k0_key)).and_then(|v| v.as_bool()) == Some(true);` (safe Option chain, no `Index` on missing key, no `unwrap` — `08-UI-SPEC.md:536`).
  - Format and store `AVL_LAST_NOTE.replace(format!("stage={} expanded={} open={} unavail={} json_expanded={} last_change={}", stage, expanded0, open0, unavail0, json_expanded0, last_change));` (exact format string from `08-UI-SPEC.md:536` — note label `open=` in format string).

**`panel8(s: &App, p: &Pal) -> El` pattern — mirror `v11.rs:61-139` layout & tokens with `08-UI-SPEC.md:146-153,570-587` locks:**
- Outer: `col().key("registry-availability-v11").w_full().gap(8.0).child(trace_section).child(preview_section)` (mirror `v11.rs:133-139`, NO `Evidence`).
- A `trace_section`:
  - `col().key("registry-availability-trace").w_full().gap(8.0).role("group").label("Availability machine trace, model/Story fixture, persists() == false")`
  - `.child(text("Availability trace (model/Story evidence only)").wrap().w_full().color(p.text))`
  - `let b = [a1(), a2(), a3(), a4()];` + exact 4-label array (`08-UI-SPEC.md:196`); loop `.zip(b.iter())` pushing `.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted)))` — exact mirror of `v11.rs:78-86` (`for (label, (summary, _)) in labels.iter().zip(b.iter())`).
  - Detail block: `.child(text(format!("Availability step trace\n{}", details)).wrap().w_full().color(p.faint))` where `details` = `b.iter().flat_map(|(_, lines)| lines.iter()).cloned().collect::<Vec<String>>().join("\n")` (collect before `join`, avoid closure borrow issues — `08-UI-SPEC.md:576`).
- B `preview_section`:
  - `col().key("registry-availability-live-preview").w_full().gap(8.0).role("group").label("Live in-memory availability fixture preview, persists() == false")`
  - `.child(text("Live in-memory availability fixture preview (persists() == false)").wrap().w_full().color(p.text))`
  - Summary line from real read-only slot `reg`/`doc` with safe `Option` chains (compute booleans for `k0..k3` via `reg.row_open`/`reg.is_unavailable` and `doc.map_or(false, |d| d.expanded(...))`, `json_exp` via `d.to_json()` bound local then `.get("expanded").and_then(...)`), formatted into exact field-order string:
    `format!("r0(exp={} open={} unavail={} json_exp={}) r1(exp={} open={}) r2(exp={} open={} unavail={}) r3(exp={} open={} unavail={})", ...)` (`08-UI-SPEC.md:581`, initial expected values computed from real state: `r0(exp=true open=false unavail=true json_exp=true) r1(exp=true open=true) r2(exp=false open=false unavail=false) r3(exp=false open=false unavail=true)`). Render with `text(...).wrap().w_full().color(p.muted)`.
  - `'p'` observation line: `AVL_LAST_NOTE.with(|n| { let s = n.borrow(); if s.is_empty() { "none (press p to step header guard and availability)".to_owned() } else { s.clone() } })` (avoid holding `Ref` borrow across `El` construction — bind `note_text` in block first), render `text(format!("Last p step: {}", note_text)).wrap().w_full().color(p.muted)` (`08-UI-SPEC.md:583`).
  - Preview box: `col().key("registry-availability-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))` (exact `v11.rs:119-125` structure, real production `view::sidebar`, `240.0` is multiple of 4 and `<380` so `dialog-size` guard not triggered — and it's `col()` not dialog).
  - Safety note: exact fixed Copywriting string from `08-UI-SPEC.md:200` (`"Observation text only. In-memory fixture (persists() == false), model-only (probe transport disabled in fixture); not real-host persistence or human-attendance evidence. Story scripts use keys p, r, e only; never click quick-new on available rows (open_draft_in leaves Story) or session rows."`), `text(...).wrap().w_full().color(p.faint)` — **no `t!` call for Story strings**.
- Token/style prohibitions on `panel8` readouts (`08-UI-SPEC.md:121,144-153`): NO `.font(...)` (default `BODY` 13/440/20), NO `.mono()`, NO `.truncate_fade()`, NO `.single_line(`, NO `.clip_soft(0.0)`, NO `.selectable`, NO `.a11y_hidden()` on text, NO `.fill`/`.padding`/`.border`/`.radius`/`.shadow`, colors ONLY `p.text`/`p.muted`/`p.faint` (NEVER `p.warning`/`p.danger`/`p.accent` on Story text even in failure traces), sections no `.focusable(true)`. Avoid `.mono(`, `.single_line(`, `.clip_soft(` substrings anywhere in `v11.rs` too (`text-clip.mjs` `QUICK_RE` pre-filter `08-UI-SPEC.md:117` — keep `v11.rs` clean of all trigger words so `text-clip` never even scans it).

**Phase 1 mandatory whitespace-only compaction of variant 7 (`08-UI-SPEC.md:483-491`) — do this FIRST, land/verify line count BEFORE adding variant 8:**
Allowed join sites (tokens/strings/`El` order unchanged — reduce `421` → ~275–300):
- `fixture_value` (`:25-46`): `json!` object compact → ~8–10 lines (saves ~12–14 lines). Keep `"directory"` value expressions and `"scrollTop": 420` unchanged.
- `panel` chains (`:71-139`): join `.child(text(format!(...)).wrap().w_full().color(...))` chains (`:110-131` etc.) → saves ~25 lines. Keep all `.key` strings, `.label` strings, `.color`, `.h(240.0)` order identical. Keep long safety string (`:127`) on one line (already 1 line literal).
- `count_scroll_to`..`last_persist` (`:150-173`): five compact single-line bodies modeled on `v11.rs:151` (`fn count_scroll_to(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::ScrollTo(_))).count() }`) → saves ~19 lines.
- `fx_tag` (`:175-188`): join `.iter().map(...)` chain onto 2–3 lines → saves ~6–8 lines (keep `fn fx_tag` name — variant 8 uses separate `avl_fx_tag`).
- `TraceRun` `new`/`push` (`:190-228`): join field initializers and `match e` arms (one arm per line) → saves ~16 lines.
- `b1..b6` `format!` multi-line argument lists (`:238-246,260-269,298-307,329-337,364-374,405-417`): join `format!` args to 1–2 lines (already-single-line `r.push(...)` lines at `:232-237,252-258` etc. stay untouched) → saves ~65–80 lines.
- Total freed ~145–170 lines (gets pre-existing part to ~255–290). Never merge across statements changing evaluation order (e.g. keep `let m_a = ra.all.len();` before/after `r.push(...)` in exact same statement order).
- Verification (zero Rust asserts — external shell/Node comparison in temp dir outside repo, cleaned after): before edit run headless Story export on clean binary (or pre-compaction build) to dump variant 7 `--tree` and `'v'` script trace to external temp files; after compaction build and compare variant 7 non-`playground/playground-side` element array `JSON.stringify` byte-identical and `'v'` script trace SHA-256 identical. Also confirm for variants `0..7` non-side Story elements byte-identical (only `playground/playground-side` gains `playground-variant-8` and `playground-trigger-p` — record wrapper JSON honestly, never claim whole-file byte `cmp` on `--playground` wrapper JSON, `08-CONTEXT.md:58`).
- **Checkpoint line-cap lock:** `v11.rs` must NEVER exceed `520` raw lines at ANY intermediate wave/task boundary (never write all variant 8 first and compact later to get under cap — `08-UI-SPEC.md:490`). After adding variant 8 helpers (`fixture8_value`, `seed_fixture`, `advance_availability`, `reset8`, `apply_avl_stage`, `panel8`, `avl_fx_tag`, `a1`..`a4`, statics, dispatch lines), target `<=430` (goal `<=400`) so Phases 9–11 retain `>=90` lines below shared `<=520` cap. Keep `a1`..`a4` compact (`find_map` closures single-line where readable, compact `format!` single-line summaries — avoids `cargo fmt` expansion).

---

### 2.13 `packages/desktop/crates/opencode-i18n/locales/rune/en.json` (config — Batch 8B only)

**Analog:** `packages/desktop/crates/opencode-i18n/locales/rune/en.json` (self)

**Insertion anchor and surrounding pattern** (`crates/opencode-i18n/locales/rune/en.json:895-904` — 2-space indentation, double quotes, trailing comma on each line):
```json
  "rune.registry.addFolder": "Add local folder",
  "rune.registry.addFolder.pickerTitle": "Add local folder",
  "rune.registry.empty.title": "No workspaces yet",
  "rune.registry.empty.description": "Add a local folder to show it here.",
  "rune.registry.openTabs": "Open tabs",
  "rune.registry.newDraftIn": "New conversation in {{title}}",
  "rune.registry.workspaceActions": "Workspace actions for {{title}}",
  "rune.registry.noSessions": "No sessions yet",
  "rune.registry.sessionStatus": "{{title}} ({{status}})",
```
Insert immediately after line `:902` (`  "rune.registry.noSessions": "No sessions yet",`) these exact 2 lines:
```json
  "rune.registry.unavailable": "Folder unavailable",
  "rune.registry.unavailable.description": "Folder is unavailable on its server. You can still rename, reorder, or remove this workspace.",
```
- Flat `KEYS` map supports leaf `rune.registry.unavailable` and dotted child `rune.registry.unavailable.description` coexisting — precedent `rune.registry.addFolder` + `rune.registry.addFolder.pickerTitle` at `:895-896` and `empty.title` + `empty.description` at `:897-898`.
- Only 2 new keys total. Do NOT touch `rune.registry.openTabs` (`:899`), `rune.registry.sessionStatus` (`:903`), `rune.registry.notReady.*` (`:914-915`), or any other key. Other 62 `rune/*.json` locales fall back to English automatically — do NOT add keys to them (`08-CONTEXT.md:24,104`). `locales/official/*.json` zero diff (`session.error.unreachable` already exists at `official/en.json:1676`).

---

### 2.14 `packages/desktop/crates/opencode-i18n/locales/rune/zh.json` (config — Batch 8B only)

**Analog:** `packages/desktop/crates/opencode-i18n/locales/rune/zh.json` (self)

**Insertion anchor (`crates/opencode-i18n/locales/rune/zh.json:620-629`):**
```json
  "rune.registry.addFolder": "添加本地文件夹",
  "rune.registry.addFolder.pickerTitle": "添加本地文件夹",
  "rune.registry.empty.title": "还没有工作区",
  "rune.registry.empty.description": "添加本地文件夹后会显示在这里。",
  "rune.registry.openTabs": "已打开标签",
  "rune.registry.newDraftIn": "在 {{title}} 中新建对话",
  "rune.registry.workspaceActions": "{{title}} 的工作区操作",
  "rune.registry.noSessions": "还没有会话",
  "rune.registry.sessionStatus": "{{title}}（{{status}}）",
```
Insert immediately after line `:627` (`  "rune.registry.noSessions": "还没有会话",`) these exact 2 lines (UTF-8 without BOM):
```json
  "rune.registry.unavailable": "目录不可用",
  "rune.registry.unavailable.description": "该目录在服务器上不可用，仍可重命名、排序或移除工作区。",
```
- Note `zh.json:628` `sessionStatus` uses full-width parentheses `（{{status}}）` (already in existing catalog — reused verbatim via `t!("rune.registry.sessionStatus", ...)` without editing the file's existing line).
- Add both keys in the same wave as `en.json` (`tables-check.sh` requires every non-en key present in `en.json` with string values — `packages/desktop/AGENTS.md:37`). `build.rs` auto-generates `KEYS` into `OUT_DIR` at build time (`08-UI-SPEC.md:159`) — never edit generated files or `crates/opencode-i18n/src/**` or `build.rs`.

---

## 3. Shared Patterns (Cross-Cutting — Apply Across Plans)

### 3.1 Zero Tests, Zero Git Mutations, Lint & Privacy Hygiene

**Sources:** `packages/desktop/AGENTS.md:22-28,32-40,56-66`, `packages/desktop/Cargo.toml:438-457`, `packages/desktop/clippy.toml:1-6`, `features/workspace-registry/src/lib.rs:8`

**Apply to:** All 14 `.rs` files (new and touched).

**Workspace lint table verbatim** (`packages/desktop/Cargo.toml:438-457`):
```toml
[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "deny"
unused_must_use = "deny"
unsafe_code = "warn"

[workspace.lints.clippy]
await_holding_lock = "deny"
await_holding_refcell_ref = "deny"
dbg_macro = "deny"
disallowed_types = "deny"
expect_used = "warn"
todo = "warn"
unwrap_used = "warn"
let_underscore_must_use = "warn"
disallowed_methods = "warn"
```
With `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`, **every `"warn"` becomes a hard error**:
- Zero `.unwrap()` / `.expect()` anywhere (feature AND adapter `probe.rs` — run desktop clippy/build clean too). Use `let Some(x) = ... else { ... };`, `.unwrap_or*`, `.map_or*`, and `lock().unwrap_or_else(PoisonError::into_inner)` / `lock().unwrap_or_else(|e| e.into_inner())`.
- Zero `dbg!`, zero `todo!`, zero `#[allow(dead_code)]`.
- `disallowed-methods` (`clippy.toml:1-6`): `std::env::var` and `std::time::SystemTime::now` banned — never call `Server::new` (reads env) or `SystemTime::now`. `web-clock.ts` bans `std::time::Instant` anywhere not cfg'd out of wasm (`packages/desktop/AGENTS.md:44`) — probe code uses NO `Instant` at all (`std::time::Duration::from_secs(10)` for HTTP timeout is allowed on both targets).
- `#![forbid(unsafe_code)]` at feature `lib.rs:8` unchanged; `availability.rs` and `probe.rs` written in 100% safe Rust.
- Zero `.cursor(...)` / `.link` / `.selectable` in feature and Story files (`cursor-allow.txt` byte-identical — `packages/desktop/AGENTS.md:40` requires exact count match per file). Use `opencode_ui::widgets::not_allowed` for disabled quick-new cursor.
- Zero `use crate::*;` (`arch-check` ban, `packages/desktop/AGENTS.md:33`). No `import as` aliases / star imports. Keep `#![forbid(unsafe_code)]` and all `App` fields unchanged (`struct App` currently 93/94 — **add 0 fields**; all new state lives in `ScopeState`/`State` or `StateSlots` `Slot`).
- `folder-shape` (`packages/desktop/AGENTS.md:35`): `availability.rs` (no `_` in stem) and `workspace/registry/probe.rs` (only file in `workspace/registry/` dir, `probe` has no `_`) create zero prefix-family entries. Never add `availability_*`, `probe_*`, `v11_*`, `actions_*` files and never edit `folder-shape-exceptions.txt`/`file-size-exceptions.txt`/`arch-check-exceptions.txt`.
- Because `availability.rs` and `registry/probe.rs` are untracked without `git add`, `guardrails.sh` (uses `git ls-files`) misses them — run the manual untracked `.rs` check from `PITFALLS.md` §1.1 every wave (`<=800` raw lines, folder-shape family, zero `#[test]`/`#[cfg(test)]`/test paths, zero `use crate::*;`, feature `lib.rs` `#![forbid(unsafe_code)]`) plus `rg` for `std::time::Instant`/`SystemTime` and test attrs. Confirm `git diff --cached --name-only` stays empty and NEVER run `git add`/`git commit`.
- Zero automated tests (`packages/desktop/AGENTS.md:22-28`): never add `#[test]`, `#[cfg(test)]`, `tests/` dirs, mocks, snapshot files, or Story `assert!`/`assert_eq!`. Verify via build, feature clippy `-D warnings`, wasm check, guardrails, Story `--tree`/`--script` external observation, and Gate G / real-host observations (evidence classes labeled separately per `ROADMAP.md:160`, never upgrading `persists()==false` Story evidence to real-host claims; human-attended items stay `pending (manual/human-attended)`).

### 3.2 Lock & `RefCell` Borrow Discipline (No Deadlocks, No `await_holding_lock`, No Re-entrancy Panics)

**Sources:** `packages/desktop/apps/desktop/src/session/pages/worker/pool.rs:334-384`, `packages/desktop/crates/terminal/src/inbox.rs:177-217`, `packages/desktop/features/workspace-registry/src/scroll.rs:291-335`, `packages/desktop/AGENTS.md:110`

**Apply to:** `availability.rs`, `registry/probe.rs`, `state.rs`, `sessions.rs`, `lib.rs`.

Concrete rules:
1. Lift every `.lock()` / `.borrow()` / `.borrow_mut()` into standalone `let` bindings (or scoped blocks returning owned values) — NEVER put `.lock()` or `.borrow_mut()` inside an `if let` / `while let` / `match` scrutinee header where temporaries live for the whole body.
2. Poison-tolerant locks always: `m.lock().unwrap_or_else(PoisonError::into_inner)` and `cv.wait(g).unwrap_or_else(PoisonError::into_inner)`.
3. Drop guards before waking or calling out (`terminal/src/inbox.rs:181-185`):
   ```rust
   let task = self.task.lock().unwrap_or_else(|e| e.into_inner()).take();
   if let Some(task) = task {
       task.wake();
   }
   ```
   (`let task = ...;` statement ends its temporary `MutexGuard` before `if let`; for `Vec<Waker>` drain collect into local `Vec` inside `{ ... }` block and call `.wake()` in a loop after block closes.)
4. Never hold `MutexGuard` or `RefCell` borrow across `.await` (wasm lane HTTP) or across `host.registry_mut()`, `host.run_probe_work(...)`, or `tx.*` calls (`scroll.rs:304-335` computes `(effects, ...)` inside `{ ... }` block, then executes effects after block closes). In `availability::poll`, compute all completions/events/effects and `before`/`after` `forces_closed` snapshots inside short scoped `ss.availability.borrow()` / `borrow_mut()` blocks, drop borrow, THEN call `host.run_probe_work`, `host.registry_mut()` (only on visible `forces_closed` flip), `tx.wake_at_key`/`tx.cancel_wake`.

### 3.3 Two-Phase Scheduler & `Tx::default()` Safety (`prepare` Never Drops or Duplicates Wakes)

**Sources:** `features/workspace-registry/src/lib.rs:329-351,376-378,420-422,443-451`, `features/workspace-registry/src/scroll.rs:267-290,361-366`, `features/workspace-registry/src/focus.rs:18-19`

**Apply to:** `lib.rs`, `state.rs`, `availability.rs`.

- `prepare` runs `poll_host_steps(host, &mut tx)` with a **throwaway** `let mut tx = Tx::default();` (`lib.rs:447-451`) so startup/setup `poll_host_steps` does not observe real frame state. Any `tx.cancel_wake`/`tx.wake_at_key` called ONLY on that throwaway `Tx` is lost forever!
- Existing solution in codebase — `pending_scroll_wake_cancel: Cell<bool>`:
  - Set `true` in non-frame paths (`lib.rs:147,182,377,421`).
  - Flushed via `.replace(false)` on real `tx` in `after_stream` mode-off arm (`lib.rs:331`), `!has_doc` arm (`lib.rs:339`), and `scroll::drain` normal path (`scroll.rs:283-285`):
    ```rust
    if host.registry().pending_scroll_wake_cancel.replace(false) {
        tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY);
    }
    ```
- Copy 1:1 for probe with `pending_probe_wake_cancel: Cell<bool>` on `State` (`state.rs` next to `pending_scroll_wake_cancel`) and `PROBE_WAKE_KEY`:
  `pub(crate) const PROBE_WAKE_KEY: WakeKey = WakeKey::new(0x7773_7072_3030_3031);`
  - Uniqueness: existing feature wake keys are `SESSION_FOCUS_WAKE_KEY = WakeKey::new(0x7773_6672_3030_3031)` (`focus.rs:19`) and `SCROLL_RESTORE_WAKE_KEY = WakeKey::new(0x7773_7372_3030_3031)` (`scroll.rs:268`); `0x7773_7072_3030_3031` (`"wspr0001"`) is grep-verified 0 collisions (`08-RESEARCH.md:1788-1796`).
  - Flush `pending_probe_wake_cancel` on **all three** `after_stream` paths (mode-off early return, `!has_doc` early return, normal path — either inline or inside `availability::poll` which runs on normal path + explicit flush in the 2 early arms).
  - Inside `on_scope_leave` / `on_mode_disabled_cleanup` / reconnect invalidation helpers (reachable from `poll_host_steps` under `prepare`): set `pending_probe_wake_cancel.set(true)` rather than relying on `tx.cancel_wake` for cleanup; direct `tx.cancel_wake` is safe ONLY in `after_stream` / `availability::poll` executing on `after_stream`'s real `tx`.
- Wake arming discipline (`m-4`, `08-RESEARCH.md:1798-1801`): `tx.wake_at_key(PROBE_WAKE_KEY, due)` ONLY while logical work is in flight (`in_flight` non-empty or active `FetchingL` one-shot backstop) and `due` actually changed from last armed due (never `now + 12.0` re-armed every tick/frame — `Flight.deadline` fixed at promotion); single `CancelWake` when last work leaves flight. Zero idle polling timers. `after_stream` already scheduled at `DERIVE_TIMELINE` with `.after_all(&["tick.stream", "jobs.poll"])` (`registry.rs:565-571`) — do NOT add any `INGEST_*` → `after_stream` `.after` edge and do NOT run probe `poll` inside `INGEST_HYDRATE` `poll` (`lib.rs:321-325` keeps `focus::poll_focus_restore` at end only).

### 3.4 Slot Write & Storage Zero-Write Discipline (M-06 vs WR-04 / M-06 Repaint Without Persist)

**Sources:** `apps/desktop/src/workspace/registry.rs:271-278,304-310`, `packages/desktop/crates/opencode-kernel/src/slots.rs:327-355,386-415`, `features/workspace-registry/src/actions.rs:212-256`, `features/workspace-registry/src/lib.rs:241-306`

**Apply to:** `availability.rs`, `registry/probe.rs`, `lib.rs`.

- `WORKSPACE_REGISTRY` slot stores feature `State` (`ScopeState` map etc.), NOT `WorkspaceRegistry` doc directly; doc lives inside `ScopeState.phase` (`Phase::Ready(doc)` etc.).
- Non-pixel bookkeeping (queue promotion, `Probing` status without `forces_closed` flip, inbox drain, `pending_single` updates, `ScopeAvailability` cycle transitions) mutates `ScopeState.availability` via `host.registry()` `&State` + interior `RefCell` — **zero `registry_mut()`, zero slot version bump, zero `stamp` churn, zero `phase` touch** (`ROADMAP.md:159` StateSlots discipline).
- When at least one visible row's `forces_closed()` result changes: commit with **at most one** `host.registry_mut()` per batch that mutates NO `State`/`phase`/`doc` fields (`let _ = host.registry_mut();` or empty block scope). Verified: `registry_mut()` → `slots.get_mut` only bumps `Tracked` version (`slots.rs:331-336`); `State` has no `Drop`; storage write only occurs via explicit `host.storage_write_json` (`registry.rs:308-310` → `crate::storage::set_json`), which availability never calls and `to_json` is never invoked. Therefore `workspace-registry.v1` `value` and `updated_at` and `expanded` keys remain **byte-identical** across availability flips (`AVL-09`/`AVL-14`, Gate G client Registry check).
- For adapter `PROBE_POOL` slot (`Slot<ProbePoolSlot> = Slot::new()`):
  - `KernelBuilder::register_slot` (`crates/opencode-kernel/src/lib.rs:252-256`, verified) is `pub fn register_slot<T: Default + 'static>(&mut self, slot: &'static Slot<T>) -> &mut Self { self.kernel.slots.insert(slot, T::default()); self }` — so implement `Default` on `ProbePoolSlot` and the slot is seeded with `T::default()` before the window starts. `try_untracked`/`untracked` never return `None` after registration.
  - Read via `app.kernel.slots.try_untracked(&PROBE_POOL)` (`slots.rs:395-397` — takes `&self`, works with `&App` receiver in `run_work(&self)`/`drain_done(&self)` and records no `Tracked` read) or `untracked` (`slots.rs:390-392`, precedent `location_missing/mod.rs:359-361` `s.kernel.slots.untracked(&LOCATION_MISSING)`).
  - **NEVER call `try_get_mut_untracked` or `get_or_default_mut_untracked` on a `Slot::new()` slot:** `slots.rs:349-355` explicitly documents `"Panics if slot was not constructed with Slot::new_untracked_mut"` (`Slot::new()` sets `untracked_mut: false` at `slots.rs:79-81`), AND `ROADMAP.md:159` explicitly forbids `try_get_mut_untracked` on `Slot::new()`. Instead put all pool mutable state behind interior `RefCell` (UI thread handle) and `Arc<Mutex<...>>` (worker-shared state) inside `ProbePoolSlot`, accessed through `&ProbePoolSlot`.
  - Do NOT call `slots.get(&PROBE_POOL)` inside reactive sidebar `stamp` — pool state changes never need reactive slot subscription (completions wake window via `rune::Waker` → `after_stream` drains → `registry_mut` touch on visible flips).

### 3.5 Pure State Machines, Prior-Known Carry & Explicit Effect Execution

**Sources:** `features/workspace-registry/src/scroll.rs:66-115,220-265`, `features/workspace-registry/src/state.rs:233-265`, `apps/desktop/src/session/composer/location_missing/mod.rs:363-415`, `packages/desktop/AGENTS.md:56-66`

**Apply to:** `availability.rs` (machine + runtime wrapper), `view.rs`/`actions.rs` (never invent parallel bool mode flags).

Rules from `packages/desktop/AGENTS.md:58-64`: one `enum` per machine whose variants carry only data valid in that state; one pure transition fn `step(&mut State, Event) -> Effects`; timers and async completions arrive as events; effects executed by caller outside transition. No `is_loading && !failed && Option<due>` bool-soup encoding modes.

**Prior-known carry pattern (`RowAvailability::forces_closed`):**
- Modeled on official location-missing conservative failure handling: `Inconclusive` / transient failure never promotes an unconfirmed failure into `Unavailable`. Official adapter analog maps HTTP to fieldless `enum Answer { Found, Missing, Failed }` (`location_missing/mod.rs:363-367` — copies only the **fieldless enum** idea; `location_missing`'s tag matching at `:381` checks `"LocationNotFoundError"`, whereas OUR probe checks `"FileNotFoundError"` per locked `DC-07`!).
- `RowAvailability::forces_closed` (`08-UI-SPEC.md:250-256`):
  - `Unavailable` → `true`
  - `Probing { last, .. } | Inconclusive { last, .. }` → `*last == KnownAvailability::Unavailable` (prior-known carry)
  - `Unprobed | Available` → `false`
- Consequences guaranteed by type structure: first probe on `Unprobed` never flash-collapses `expanded=true` rows; reconnect `Probing { last: Unavailable }` never flash-expands a known unavailable row; `Inconclusive` preserves prior known `Available` or `Unavailable` without modal/Toast.

**Pure comparison / no-op detection patterns:**
- `state.rs:233-235` `drag_step` uses `match (std::mem::take(state), event)` for consuming state transitions cleanly (works well for `ScopeCycle` transitions inside `ScopeAvailability` where moving out of `cycle` via `std::mem::replace(&mut sa.cycle, ScopeCycle::Idle(...))` or `std::mem::take` avoids `Clone` of `L` strings).
- `location_missing/mod.rs:409-415` compares `before` vs `after` local `state` to skip no-op work — for `availability::poll` compare **visible `forces_closed` snapshot before vs after batch fold** (NOT `machine` full equality, because internal `in_flight`/`queue` bookkeeping changes every frame during active rounds and must NOT bump slot version!).

**Effect execution outside machine (`location_missing/mod.rs:369-387` shape — match effect enum exhaustively in caller loop, but NEVER copy `job_async`):**
```rust
// location_missing/mod.rs:369-372 pattern — caller iterates effects and executes side effects outside pure step:
fn run_sync(s: &mut App, effects: Effects<sync::Effect>, tx: &mut Tx) {
    for effect in effects {
        match effect {
            sync::Effect::WakeAt(at) => wake(s, at, tx),
```
For `availability::poll` execute the 3 `AvailabilityEffect` variants explicitly (`StartProbe { key, directory, tag }` → append `ProbeItem::Row` into batch vec; `WakeAt(d)` → record desired wake `Some(d)`; `CancelWake` → record desired wake cancel) and send `ProbeBatch` via `host.run_probe_work(batch)` once per batch after all `RefCell` borrows dropped.
- **DO NOT COPY `s.job_async` (`location_missing/mod.rs:374`)**: `job_async` is explicitly banned for probes (`08-CONTEXT.md:40` — binds to active `Source::Live` server, skips `Fixture` silently returning `()`, can inline `block_on_fast` on UI thread headless, uses unbounded pool).
- **DO NOT COPY `location_missing`'s `URL` (`/api/location`)** — probes MUST use `/api/fs/list` with fixed `L` (`location%5Bdirectory%5D=<enc L>`) and `path=<enc exact row dir>`. Only reuse the bracket-encoded query parameter formatting style `location%5Bdirectory%5D=` from `location_missing/mod.rs:377`.

### 3.6 HTTP `get_json_within_with`, Automatic Basic Auth & `WireError` Pipeline

**Sources:** `packages/desktop/crates/opencode-kit/src/client/http.rs:505-516,583-627`, `packages/desktop/crates/opencode-kit/src/wire_error.rs:22-49,58-60,393-418`, `packages/desktop/crates/opencode-kit/src/async_task.rs:35-57`, `packages/desktop/crates/opencode-search/src/query.rs:9-26`

**Apply to:** `registry/probe.rs` (all HTTP fetches on both native and wasm).

**`get_json_within_with` signature & cross-target body** (`crates/opencode-kit/src/client/http.rs:507-516` — verbatim):
```rust
pub async fn get_json_within_with<T: Default>(
    &self,
    path: &str,
    timeout: Duration,
    decode: impl FnOnce(&[u8]) -> Result<T, String>,
) -> Result<T, WireError> {
    #[cfg(not(target_arch = "wasm32"))] let prepared = self.fetch_json_body_sync(path, timeout)?;
    #[cfg(target_arch = "wasm32")] let prepared = self.fetch_json_body_boxed(path, timeout).await?;
    finish_json_body(prepared, "GET", path, |body| decode(&body)).map(|(v, _, _)| v)
}
```
- Native (`:513`) runs `fetch_json_body_sync` **synchronously inline when polled** — that is why native probes MUST run on our 4 dedicated worker OS threads and never on the UI thread. Wasm (`:514`) awaits non-blocking `fetch` (`fetch_json_body_boxed`) — runs directly on cooperative `spawn_local` lanes.
- `path` argument is the path+query string starting with `/api/...` (`Server` holds `base` origin; do NOT pass full `http://...` URLs or `Server.base`).

**Automatic Basic auth and 10s timeout (`http.rs:583-586,603-606`, wasm `:609-613`):**
```rust
// http.rs:583-586 — Server::dress automatically attaches stored Basic auth on both targets:
pub(crate) fn dress<B>(&self, mut req: ureq::RequestBuilder<B>, headers: &[(&str, &str)], timeout: Option<Duration>) -> ureq::RequestBuilder<B> {
    if let Some(a) = &self.auth {
        req = req.header("Authorization", a);
    }
// http.rs:603-605:
    match timeout {
        Some(t) => req.config().timeout_global(Some(t)).build(),
```
- `get_json_within_with` passes `headers = &[]` (no `x-opencode-directory` header — location comes exclusively from explicit `location[directory]` query param, `08-RESEARCH.md:175`). Resolved `Server` from `live_server_cloned()` / `registry::server_for(&conn)` / `own_server()` already carries its per-server `auth` (`Server::anonymous` + `http.apply_auth` in `server_for` at `servers/registry.rs:549`).

**`WireError` / `WireKind` structure & why `_tag` becomes `tag` only for JSON** (`wire_error.rs:22-49,393-398`):
- `WireKind` has **11 variants**: `Unreachable(String)`, `TimedOut`, `Dropped(String)`, `Tls(String)`, `Redirected { status, location }`, `NotOpenCode { status, what }`, `Status { status: u16, tag: Option<String>, message: Option<String> }`, `Shape(String)`, `TooLarge { limit, length }`, `PartialOutput { head, at_least }`, `Other(String)` (`wire_error.rs:22-49`).
- `explanation` (`wire_error.rs:393-398`) parses `_tag` only inside `if is_json(content_type)`:
  `if is_json(content_type) { let Ok(v) = ... else { return (None, None, false) }; ... let tag = v["_tag"].as_str()... }`
  Therefore non-JSON HTML 404 or empty-body route 404 yields `tag: None` (and non-JSON 200 yields `WireKind::NotOpenCode` before decode) → `Inconclusive`, NEVER `Missing`. Only server OpenCode error JSON with `_tag: "FileNotFoundError"` and HTTP 404 matches `WireKind::Status { status: 404, tag, .. }` with `tag.as_deref() == Some("FileNotFoundError")` → `Missing` (`WrongKind` file-as-directory is mapped server-side to `FileNotFoundError` — empirically verified on live `v2.7.0`, `08-RESEARCH.md:54,68`).
- Non-2xx short-circuits before `decode` (`self.refusal` in `prepare_json_body`, `08-RESEARCH.md:219`), so 404 never calls `decode_fs_list`.

**Blocking bridge `block_on_fast` (`crates/opencode-kit/src/async_task.rs:44-57`):**
```rust
/// Runs `fut` to completion on the current thread using a thread-local cached `park`/`unpark`
/// waker (zero per-call heap allocation on the non-reentrant fast path).
#[cfg(not(target_arch = "wasm32"))]
pub fn block_on_fast<F: Future>(fut: F) -> F::Output {
    let mut out = None;
    {
        let fut = std::pin::pin!(Some(fut));
        native_signal::block_on_dyn(&mut native_signal::Task { fut, out: &mut out });
    }
    let Some(value) = out else {
        native_signal::missing_output();
    };
    value
}
```
- `#[cfg(not(target_arch = "wasm32"))]` at `:46` — call ONLY inside `#[cfg(not(target_arch = "wasm32"))]` functions.
- No `Send` or `'static` bound on `F` — futures borrowing local `server` and local `url` strings on worker stack compile cleanly.
- NEVER use `try_block_on_ready` (`async_task.rs:35-42` — single `.poll` with noop waker returning `None` on `Poll::Pending`, dropping the future and leaking/abandoning the request). NEVER use `futures::executor::block_on` (`futures` is not a dependency).

**RFC 3986 `percent_encode` (`crates/opencode-search/src/query.rs:11-26`):**
- Only `b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~'` pass raw (`query.rs:15`); everything else (space → `%20`, `&` → `%26`, `=` → `%3D`, `#` → `%23`, `+` → `%2B`, `!`/`'`/`(` /`)`/`*`, `/` → `%2F`, non-ASCII UTF-8 bytes) becomes `%XX` uppercase hex.
- Never use private `opencode_kit::client::encode_component` (`pub(crate)` and leaves `!'()*` unencoded) or JS `encodeURIComponent` (`08-RESEARCH.md:474-478`).

### 3.7 `probe_client` ServerKey → `Server` Resolution (Verified Current-Source Call Chain)

**Sources:** `apps/desktop/src/kernel.rs:15-23,185-188`, `apps/desktop/src/app.rs:592`, `apps/desktop/src/workspace/servers/registry.rs:1-4,18-36,541-569`, `apps/desktop/src/workspace/servers/adapter.rs:686-688`, `apps/desktop/src/workspace/servers/runtime.rs:201,313-324,378`, `apps/desktop/src/workspace/servers/health.rs:741-742`, `apps/desktop/src/session/composer/location_missing/split/pending.rs:279-286`

**Apply to:** `registry/probe.rs` (private `fn probe_client`) and `run_work`.

Verified building blocks (all git-tracked, exact current line numbers):
- `App::live()` (`app.rs:592`): `pub fn live(&self) -> bool { matches!(*self.source, Source::Live { .. }) }`; `AppEnv for App` `fn is_live(&self) -> bool { self.live() }` (`kernel.rs:185`), `fn waker(&self) -> Option<rune::Waker>` (`kernel.rs:188`).
- `App::live_server_ref` (`kernel.rs:15-19`): matches `crate::Source::Live { server, .. } => Some(server)` / `crate::Source::Fixture => None`; `pub(crate) fn live_server_cloned(&self) -> Option<Server>` (`kernel.rs:21-23`).
- Active server key: `crate::servers::runtime::active(s)` returns `&ServerKey` (`registry.rs:80` `let server = crate::servers::runtime::active(s);` and `registry.rs:289` `crate::servers::runtime::active(self).clone()`).
- Peer alias comparison: `pub(crate) fn same_peer_key(a: &ServerKey, b: &ServerKey) -> bool` (`runtime.rs:313` — alias-aware on wasm32, accessible inside `apps/desktop` crate).
- Signed-out check: `pub fn signed_out(key: &ServerKey) -> bool` (`runtime.rs:378`). Listed entry signed-out cross-check pattern (`pending.rs:283-285`): `.any(|l| (l.key == *orig || same_peer_key(&l.key, orig)) && (l.signed_out || signed_out(&l.key)))` over `crate::servers::runtime::listed()` (`Listed` has `pub key`, `pub signed_out` at `runtime.rs:57-68`).
- Server registry list: `crate::servers::registry::list(app)` IS real and `pub` — re-exported in `pub use super::adapter::{ ... registry_list as list, ... }` at `servers/registry.rs:18-22`, implemented as `pub fn registry_list(s: &App) -> Vec<registry::Entry> { registry::list_host(s) }` at `servers/adapter.rs:686-688`. Module doc (`servers/registry.rs:1-4`) confirms list includes own `"sidecar"`, address-added servers, and plugin listed servers.
- `Entry` (`servers/registry.rs:26-36`): `pub struct Entry { pub conn: ServerConn, pub name: String }` with `pub fn key(&self) -> ServerKey { self.conn.key() }`.
- `server_for(conn)` (`servers/registry.rs:541-569` — verbatim key body):
  ```rust
  pub fn server_for(conn: &ServerConn) -> Option<opencode_kit::client::Server> {
      let key = conn.key();
      if conn.builtin() {
          return super::runtime::own_server().map(|s| s.with_scope(key.as_str()));
      }
      let http = conn.http()?;
      let expected = http.apply_auth(opencode_kit::client::Server::anonymous(&http.url));
      // ... reuses listed matching `Server` clone with `.with_scope(key.as_str())` and `.with_remote_files()` if !local ...
      // ... else returns `expected.with_scope(...)` with `.with_remote_files()` if non-local ...
  }
  ```
  - Handles auth application (`http.apply_auth`) and local vs remote headers; returns `None` if `!conn.builtin() && conn.http().is_none()`.
- Existing caller precedent of `registry::server_for(&conn)` for probes: `health.rs:742` (`let server = super::registry::server_for(&conn)?;` inside server health probe) and `health.rs:589,594`.
- `own_server()` (`runtime.rs:201`): `pub fn own_server() -> Option<Server>` — already used inside `server_for` for builtin (`:546`).

Resolution order in private `probe_client(app: &App, server_key: &ServerKey) -> Option<Server>`:
1. `if !app.is_live() || crate::servers::runtime::signed_out(server_key) { return None; }`
2. Active peer match: `let active_key = crate::servers::runtime::active(app);` if `server_key == active_key || crate::servers::runtime::same_peer_key(server_key, active_key)` → `if let Some(live) = app.live_server_cloned() { return Some(live); }` (fall through to `own_server()`/`registry` if `None`).
3. Registry lookup (also covers builtin sidecar via `server_for` `:545-547` and address/plugin entries): iterate `crate::servers::registry::list(app)`, find first `entry` where `(entry.key() == *server_key || same_peer_key(&entry.key(), server_key)) && !crate::servers::runtime::signed_out(&entry.key())`, return `crate::servers::registry::server_for(&entry.conn)`.
4. Optional sidecar fallback if sidecar key still unmatched: if `server_key.is_sidecar()` (method used at `health.rs:738,744`), `crate::servers::runtime::own_server()`; else `None`.
- Call `probe_client` on the **UI thread** inside `run_work(app: &App, batch)` (or per-item helper called from `run_work`) and move the returned owned `Server` (`Clone + Send + 'static` on native, `08-RESEARCH.md:1226-1228`) into worker jobs — never capture `&App` in a `std::thread` closure. When `probe_client` returns `None` for a job, immediately push its fieldless `Inconclusive` `ProbeCompletion` (via shared completion helper + waker) so machine slots never hang.

### 3.8 Native Worker Pool + RAII Fallback & Wasm Lane Waker Compositions

**Sources:** `apps/desktop/src/session/pages/worker/pool.rs:16-19,27-57,116-132,328-399`, `features/files/src/ops.rs:41-58`, `apps/desktop/src/workspace/servers/health.rs:617-625,756-794`, `crates/terminal/src/inbox.rs:164-169,177-226`, `crates/opencode-kit/src/async_task/web.rs:305-329`, `apps/desktop/src/session/composer/location_missing/split/pending.rs:400-405`

**Apply to:** `registry/probe.rs`.

Composed per-job completion guard (safe Rust, cfg-free — shared by native workers and wasm lanes so every job yields exactly one `ProbeCompletion` and wakes window after lock release):

```rust
// Composed from ops.rs:43-58 (Drop guard) + health.rs:617-625 (waker outside send/lock):
struct ProbeReplyGuard {
    done: Arc<Mutex<Vec<ProbeCompletion>>>,
    waker: Option<rune::Waker>,
    fallback: Option<ProbeCompletion>,
}

impl ProbeReplyGuard {
    fn deliver(mut self, completion: ProbeCompletion) {
        {
            let mut q = self.done.lock().unwrap_or_else(PoisonError::into_inner);
            q.push(completion);
        } // MutexGuard dropped BEFORE waker()
        self.fallback = None;
        if let Some(w) = &self.waker {
            w();
        }
    }
}

impl Drop for ProbeReplyGuard {
    fn drop(&mut self) {
        if let Some(fallback) = self.fallback.take() {
            {
                let mut q = self.done.lock().unwrap_or_else(PoisonError::into_inner);
                q.push(fallback);
            }
            if let Some(w) = &self.waker {
                w();
            }
        }
    }
}
```
Notes for planner:
- In `ProbeReplyGuard::deliver(mut self, ...)` returning normally, Rust then runs `Drop` on `self` after `deliver` body — since `self.fallback = None` was set BEFORE return and `deliver` already pushed + woke, `Drop` is a no-op. Even cleaner: make `fn finish(mut self, completion: ProbeCompletion)` (same body, `self.fallback.take();` to drop fallback without using it — note clippy `let_underscore_drop` not enabled; plain `self.fallback = None;` drops old value cleanly).
- Build `fallback` BEFORE any HTTP/early-return:
  - For `ProbeItem::Row { tag, key, .. }`: `ProbeCompletion::Row { tag: tag.clone(), key: key.clone(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::Other) }` (default fieldless fallback kind `Other` or `Transport` — fieldless `Copy` `ProbeAnswer`).
  - For `ProbeItem::FetchL { batch_epoch, .. }`: `ProbeCompletion::LResolved { batch_epoch, directories: Vec::new() }` (empty vec → feature settles `LFailed`, leaves prior row states untouched, never marks rows `Missing` — `08-CONTEXT.md:36`).
- Native worker loop wraps job execution in `catch_unwind(AssertUnwindSafe(|| { ... }))` (`pool.rs:389-391`) inside thread loop so one job panic never kills a resident thread. Because guard is moved/borrowed carefully, standard idiom: create guard inside a small `execute_native_job(job, done, waker)` function and call `catch_unwind(AssertUnwindSafe(|| execute_native_job(...)))` at worker loop level passing clones of `done`/`waker`/job into each closure invocation — if closure panics, guard's `Drop` runs during unwind and pushes fallback `Inconclusive` (guard lives INSIDE `execute_native_job` so unwind drops it before `catch_unwind` returns!). Do NOT wrap the loop itself once (that would exit thread on first panic); wrap per-job call (`pool.rs:388-396` comment: "Catch panics per job so a fault in one server fetch never kills a shared pool thread").
- Never log `WireError`/`directory`/`url`: the only permitted worker diagnostic is `eprintln!("opencode-rune: probe worker thread spawn failed: {e}")` for thread `spawn` `Err` (`pool.rs:121` precedent — OS thread spawn error contains no URL/path; avoid logging job errors altogether to satisfy `AVL-04` zero path/URL logs).
- Pool `enabled` flag: `ProbeControl::Enabled` sets `enabled = true` (re-enables after mode-off), `ProbeControl::Disabled` sets `enabled = false` and bumps `queue_epoch` + clears unstarted `queue`; workers also check `enabled` and job `queue_epoch == current_epoch` under lock before popping/running a queued item so queued jobs cancelled while workers were busy on old HTTP do not start new HTTP while mode off (`08-RESEARCH.md:1828`). Four worker loops never spawn replacement loops on reconnect/mode toggle (`08-CONTEXT.md:40`).

Wasm lane loop structure (`#[cfg(target_arch = "wasm32")]`, composed from `pending.rs:400` + `inbox.rs:166-225` + `async_task/web.rs:305-329`):
- Shared lane state in `Arc<Mutex<LaneShared>>` holding `{ queue: VecDeque<WasmJob>, epoch: u64, enabled: bool, closed: bool, wakers: Vec<Option<std::task::Waker>> }` (length 4, or `[Option<Waker>; 4]` via `std::array::from_fn(|_| None)` since `Option<Waker>` isn't `Copy` — `[Option<Waker>; 4]` initialized with `std::array::from_fn(|_| None)` compiles cleanly on stable Rust).
- Lane `i` loop (`wasm_bindgen_futures::spawn_local(async move { loop { ... } })`):
  1. Inner block pops next valid job (matching `epoch` and `enabled`, skipping stale/disabled by dropping them WITHOUT emitting fallback? Careful: feature `in_flight` expects completions or relies on 12s logical timeout. For jobs discarded by `CancelQueued`/`Disabled` (explicit invalidation), machine ALREADY cleared `in_flight` via `Invalidate`/`BeginRound` and bumped `batch_epoch`, so stale jobs dropped by adapter epoch check need **no** completion — any late completion is discarded by tag anyway. Dropping stale-epoch unstarted jobs silently is CORRECT and prevents pointless HTTP after reconnect/mode-off!). If job found, `break job` out of borrow block; else register `cx.waker()` into `wakers[i]` and return `Poll::Pending` inside `poll_fn` → `.await`.
  2. For found `job`, run async HTTP `.await` via `get_json_within_with` on owned `Server` (resolved on UI thread during `run_work` and moved into `WasmJob`) with guard/protection so completion is pushed into `done` and woken after lock release.
  3. Zero `std::thread`, zero `Condvar`, zero `block_on_fast`, zero timers, zero `.unwrap()` on locks (`PoisonError::into_inner`), zero `RefCell` across `.await` (`await_holding_refcell_ref = "deny"`).

### 3.9 Cached Server Health (`DC-16`) & Repaint Stamp

**Sources:** `apps/desktop/src/workspace/servers/health.rs:175-201`, `packages/desktop/crates/opencode-servers/src/health.rs:18-32,446-453`, `apps/desktop/src/shell/view/sidebar.rs:325-333`

**Apply to:** `registry.rs` (`server_unavailable_for_draft` impl and `stamp`), `availability.rs` (`quick_new_disabled` helper), `actions.rs`/`view.rs` (consumers).

- `health.rs:175,178` thread-local cache read (zero network, zero timers):
  `thread_local! { static HEALTH: RefCell<Runtime> = RefCell::default(); }`
  `pub fn get(key: &ServerKey) -> Option<Health> { HEALTH.with_borrow(|h| h.state.health(h.resolve(key))) }` — resolves peer aliases via `h.resolve(key)` so passing scope's `active_server()` `ServerKey` works directly (`view.rs:53` `let server = s.active_server();`).
- `health.rs:201` `pub fn version() -> u64 { HEALTH.with_borrow(|h| h.version) }` — bumped only when any server's health changes (`sidebar.rs:328` precedent uses it in official sidebar stamp tuple).
- `Health` enum (`crates/opencode-servers/src/health.rs:19-27`): `Probe(ProbeResult)`, `Checking { managed: bool }`, `Incompatible`, `Starting`, `Auth`, `Stopped`.
- `is_failed` (`:451-453` verbatim):
  `pub fn is_failed(health: Option<&Health>) -> bool { matches!(health, Some(Health::Probe(ProbeResult::Unreachable | ProbeResult::Unauthorized) | Health::Incompatible)) }`
  - Note `is_failed` matches `ProbeResult::Unauthorized` inside `Health::Probe(...)`, which is distinct from top-level `Health::Auth` (`:25`). Under locked `DC-16` predicate `Health::Stopped` || `is_failed` → standalone `Health::Auth` is `false` intentionally (do not "fix" predicate — `08-CONTEXT.md:54`).
  - Server-unavailable health **never** enters `is_unavailable` or `row_open` (`08-UI-SPEC.md:268`) — it ONLY disables quick-new when row itself is available. Row availability on server outage comes from `Inconclusive` probe preserving prior `last`.

### 3.10 UI Tokens, Disabled Wrapper, a11y & `t!` Macro Contract (Quick Reference)

**Sources:** `features/workspace-registry/src/status.rs:94-103`, `features/workspace-registry/src/row_view.rs:67-80`, `features/workspace-registry/src/dialog.rs:35-53`, `packages/desktop/crates/opencode-ui/src/widgets.rs:38-44`, `packages/desktop/crates/opencode-i18n/src/lib.rs:60-78`

**Apply to:** `view.rs` (8B). Full detailed markup rules and child-order instructions are in §2.8; core cross-file invariants:

- Semantic tokens only: `p.warning` ONLY on `ic::CIRCLE_EXCLAMATION` 14pt icon and `rune.registry.unavailable` visible label; never `p.danger`, never hex/rgb literals, never `p.accent`/`p.bg_accent` (`08-UI-SPEC.md:44,134,140`). `Pal` schema unchanged.
- `not_allowed` verbatim (`crates/opencode-ui/src/widgets.rs:42-44`):
  ```rust
  pub fn not_allowed(control: El, disabled: bool) -> El {
      if disabled { control.hit().cursor(rune::Cursor::NotAllowed) } else { control }
  }
  ```
  Wrap ONLY leaf quick-new `El` — never header, never outer list `col`/`row`.
- `t!` macro (`crates/opencode-i18n/src/lib.rs:63-78` verbatim core):
  ```rust
  macro_rules! t {
      ($key:literal) => {
          $crate::I18N.text($crate::key!($key))
      };
      ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
          $crate::I18N.format($crate::key!($key), &[$((stringify!($name), &$value as &dyn ::core::fmt::Display)),+])
      };
  }
  // key! ($key:literal) => Key::named($crate::KEYS, $key)
  ```
  - No-arg `t!("...")` → `&'static str`; parameterized `t!("...", title = x, status = y)` → `String` (borrows `$value` via `&$value as &dyn Display` — does NOT move `String` values, which is why `row_view.rs:71` and `view.rs:369` reuse `.clone()`/values safely).
  - Exact key lookup (`Key::named(KEYS, $key)`), NO automatic `rune.` prefix: `t!("rune.registry.unavailable")`, `t!("rune.registry.unavailable.description")`, `t!("rune.registry.sessionStatus", title = ..., status = ...)`, `t!("rune.registry.newDraftIn", title = ...)` and official `t!("session.error.unreachable")` (same `official/` pattern as `dialog.rs:35` `t!("common.cancel")`).
  - Placeholders in JSON use `{{title}}` / `{{status}}` double braces (existing `en.json:900` `"New conversation in {{title}}"`, `en.json:903` `"{{title}} ({{status}})"`). New 2 keys have NO placeholders.

### 3.11 Story Verification, Evidence Classes & External Gate G Harness Boundary

**Sources:** `packages/desktop/AGENTS.md:22-28,46`, `.planning/ROADMAP.md:80-81,154-161`, `08-CONTEXT.md:16,116-123`, `08-UI-SPEC.md:591-599,661,705-720`

**Apply to:** Story files (`workspace_registry.rs`, `v11.rs`) and planner `<verify>` commands.

- **Headless Story verification is external observation, not Rust assertions:**
  Run built desktop binary from `packages/desktop` (or per Phase 7 verified invocation flags recorded in `08-RESEARCH.md:2359` — check exact story id/path syntax `Workspaces/Registry`, `--variant` index / `--script` keys `p`, `e`, `r` — with `--tree` / `--playground` outputs written to **external temp directory** `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/...`), parse JSON in an external Node/bun `-e` script, assert externally in Node (never in Rust), and delete temp scripts/dumps/screenshots when finished (`08-UI-SPEC.md:593`, global `AGENTS.md` cleanup rule).
  - Expected variant 8 initial `--tree` checks (`08-CONTEXT.md:123`, `08-UI-SPEC.md` §2/§5): 4 headers present; `k0` and `k3` have `Folder unavailable` label and header `"expanded": false` (and header NOT `disabled`); `k1` mounts its `registry-empty-<k1>` body container (`No sessions yet` since no sessions seeded), `k0`/`k2`/`k3` mount zero body (`k0` unavailable-open false, `k2` collapsed, `k3` unavailable); `k0` persisted `to_json` still has `expanded[k0] == true`; More/quick-new/menu nodes present. Do NOT hardcode pixel height equality — assert presence of all 4 headers and expected labels/icons/body absence (`08-CONTEXT.md:123`).
  - Variant 8 `'p'` script (`p` × N) drives stages 1..4 and wraps to 0 deterministically (`AVL_LAST_NOTE` strings from real state). `'e'` on variant 8 first row (`k0` Unavailable) returns `changed=false` (`Last operation: Toggle the first row's fold changed: false`). `'v'` in variant 8 is total no-op; `'p'` in variants `0..7` is total no-op.
  - Never run `cargo build` / `cargo check` / clippy / Story binary concurrently with source edits (`08-CONTEXT.md:62`, `ROADMAP.md:161`). Run Cargo commands serially `--offline` with `cwd = packages/desktop`.
  - Canonical checks (`packages/desktop/AGENTS.md:32-44` and `08-CONTEXT.md:62`):
    - `bash scripts/guardrails.sh` (14/14) from `packages/desktop`
    - `bun scripts/web-clock.ts` + wasm32 `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` with the exact `CARGO_ENCODED_RUSTFLAGS` from `scripts/web.ps1` (flags listed at `08-CONTEXT.md:62`: `--cfg getrandom_backend="wasm_js"`, `-C target-feature=+simd128`, `--cfg rune_wasm_split`, `-C link-arg=-zstack-size=2097152`, remap flags — planner verifies verbatim from `scripts/web.ps1` at plan time, never from memory)
    - `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`
    - `cargo check -p opencode-desktop --offline` and `cargo build -p opencode-desktop --offline`
    - Manual untracked `.rs` check covering `availability.rs` and `registry/probe.rs` (and `v11.rs` if untracked) per `PITFALLS.md` §1.1 plus `rg` for `std::time::Instant`/`SystemTime` and test attrs, and `git diff --cached --name-only` empty.
- **Evidence classes (`ROADMAP.md:160`):** label separately `[Build/check]`, `[Code audit]`, `[Model/Story — persists()==false]` (`persists()==false` on Story fixture — `App::persists` is `self.live() && attended()` at `app.rs:594` so fixture is `false`), `[Fixture/model — persists()==false]`, `[Real-host — synthetic-attendance]`, `[Real-host — human-attended]`. Never upgrade Story or synthetic-attendance evidence to human-attended; unobserved human items stay literally `pending (manual/human-attended)`.
- **Gate G external harness (NO repo files created for Gate G):**
  - All harness code (Node built-ins `node:http`, `node:sqlite`, `node:child_process`, `node:crypto` — zero npm installs, `08-RESEARCH.md:87`), scratch DBs, offline Registry pre-seed scripts, proxy logs and SHA manifests live ONLY in an external fresh `mktemp` sandbox under `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/...` with isolated `RUNE_DIRS_ROOT`, explicit `OPENCODE_DB=<sandbox>/.../opencode.db` (server DB file `opencode.db`; client desktop DB is separate `opencode.sqlite` under `RUNE_DIRS_ROOT` — `08-CONTEXT.md:122`), never touching user's live `opencode` service or user profile (`opencode service ...` forbidden).
  - Server tables: `project` (`ORDER BY id`, verify PK via `PRAGMA table_info(project)` first, 14 columns), `worktree` (`ORDER BY project_id, directory` composite PK, 4 columns), `session_v2` (`ORDER BY id` — session table name is `session_v2`, NOT `session` — `08-CONTEXT.md:122`). Hash full-row canonical JSON/SQL row values with SHA-256; archived `time_archived` unchanged; `session_v2` unchanged only across probe-only windows (keep session-mutating actions outside `session_v2` equality window).
  - Two-boot mode-off quiesce baseline (`08-CONTEXT.md:16,122`): Boot 1 mode-off isolated desktop establishes official startup cwd Location/project/worktree baseline SHA + existing `project.updated` SSE count without misattributing desktop's own boot; offline pre-seed client Registry docs before Boot 2 so client `value`/`updated_at` baselines are settled; Boot 2 Custom mode on triggers probes.
  - Non-vacuity (`08-CONTEXT.md:117`): external read-only local HTTP forwarding/counting proxy on ephemeral loopback port between isolated desktop and scratch `opencode serve` backend (records method + path + query param names; redact/hash `path` query values in outputs — never print personal paths/tokens). Assert `probe_fs_list_request_count` matches expected visible-row count, `all_probe_requests_used_fixed_L == true`, `zero_row_dir_in_location_param == true`, `zero_debug_location_evict_or_heap_calls == true`, `debug.location` list identical before/after probes, zero attributable `project.updated` SSE during fixed-`L` probe windows, plus recreate (`404 → Available` on next reconnect without waiting 120s negative cache) and rename-away (`Available → Unavailable` on next probe) cases. Record server binary version (`opencode v2.7.0` installed CLI vs repo `2.6.7` note) and server/client binary SHA-256 with `<external-temp>` placeholders in summaries (`08-CONTEXT.md:116`). Never fake pass by SQL-deleting `project` rows — rebuild scratch sandbox instead (`08-UI-SPEC.md:599`).

---

## 4. Zero-Diff & Forbidden Surfaces (Do Not Assign Edits Here)

The following files/surfaces must have **zero diff** in Phase 8 (several are SHA-256 baseline protected per `08-UI-SPEC.md:616`, others explicitly forbidden by `ROADMAP.md:158` and `08-CONTEXT.md:62`). Some appear as read-only analogs above — **read/copy patterns only, never edit**.

| Path (relative to `packages/desktop/` unless noted) | Status / Reason |
|---|---|
| `features/workspace-registry/src/session_cache.rs` | **Zero diff (SHA-256 baseline protected)** per `08-UI-SPEC.md:616`. Current `cancel_request` (`:190-202`) and `trim`/`directory_trim_needed` (`:218-250`) already satisfy M-04 when `sessions.rs` pairs `open_keys` and `visible_set` correctly. |
| `features/workspace-registry/src/model.rs` | **Zero diff.** Pure `WorkspaceRegistry` doc model; `to_json`, `set_expanded` (`model.rs:387-396` per `08-UI-SPEC.md`), `adopt_directory`, `set_expanded` self-read must stay pure and untouched. Persisted `expanded` never touched by availability. |
| `features/workspace-registry/src/dialog.rs` | **Zero diff.** Used only as read-only analog (`:35-53` `t!` official key + `not_allowed` wrapper). `DialogState` Phase 7 exhaustive helpers untouched — no `MaintainExpanded` variant in Phase 8. |
| `features/workspace-registry/src/row_view.rs` | **Zero diff.** Read-only analog only (`:67-80` label/description, `:39-43` `UI_SMALL`). `session_rows` reused as-is via `rendered_sessions_for`. |
| `features/workspace-registry/src/scroll.rs` | **Zero diff.** Primary pattern analog (`scroll_step` + `drain`); `SCROLL_RESTORE_WAKE_KEY` and `drain` unchanged. |
| `features/workspace-registry/src/status.rs`, `time.rs`, `path.rs` | **Zero diff.** `status.rs` read-only icon analog (`CIRCLE_EXCLAMATION` at `:99`); `path.rs` `directory_key` called as-is; `HostPlatform` unchanged (`DC-15` boundary). |
| `apps/desktop/src/session/events/incoming.rs`, `session/events/react.rs`, `session/events/mod.rs` | Forbidden (`ROADMAP.md:158`). Reconnect already reaches `registry.rs` `on_reconnected` via existing `incoming.rs` wiring; `session_reconnected` already hooked. |
| `apps/desktop/src/shell/tabs/actions.rs` | Forbidden, at 800-line hard cap (`ROADMAP.md:158`). |
| `apps/desktop/src/shell/view/sidebar.rs` | **Zero diff** — read-only analog for `health::version()` stamp (`:328`) and existing `crate::registry::stamp`/`view` calls at `:290,489` (`08-UI-SPEC.md:432`). |
| `apps/desktop/src/stories/order.rs`, `apps/desktop/src/stories/shell/mod.rs` | **Zero diff** (`ROADMAP.md:154`, `08-UI-SPEC.md:471`). `Story` self-registers via existing `rune_register::register!` at `workspace_registry.rs:691-693`. |
| `apps/desktop/src/workspace/mod.rs`, `apps/desktop/src/exports.rs` | **Zero diff.** `workspace/mod.rs:3` `pub mod registry;` already routes `mod probe;` inside `registry.rs` to `workspace/registry/probe.rs`. `exports.rs` already re-exports `servers` (`:59`) and `switcher` (`:58`). |
| `packages/desktop/Cargo.toml`, `packages/desktop/Cargo.lock`, all nested `Cargo.toml` files | **Zero diff / zero new dependencies.** All needed deps (`opencode-kit`, `opencode-servers`, `opencode-search`, `serde_json`, `rune`, `wasm-bindgen-futures` at `apps/desktop/Cargo.toml:170`, `ureq-web` at `:167`) already exist. |
| All `scripts/*-allow.txt` / `*-exceptions.txt` (`cursor-allow.txt`, `folder-shape-exceptions.txt`, `file-size-exceptions.txt`, `arch-check-exceptions.txt`) | **Zero diff.** Forbidden to add exceptions to bypass guards (`ROADMAP.md:157-158`, `08-UI-SPEC.md:43`). |
| `packages/desktop/crates/opencode-i18n/src/**`, `packages/desktop/crates/opencode-i18n/build.rs`, `locales/official/*.json`, other 62 `locales/rune/*.json` (`zht.json` included) | **Zero diff.** Only `locales/rune/en.json` and `locales/rune/zh.json` each gain 2 keys; `build.rs` regenerates `KEYS` into `OUT_DIR`. |
| `struct App` definition (`shell/app_state.rs` etc.) | **Add ZERO fields** (`App` at 93/94 effective fields vs 94 guard cap, `packages/desktop/AGENTS.md:33`). Pool handle lives in `PROBE_POOL` `Slot`. |
| `packages/core`, `packages/server`, `packages/protocol`, `packages/schema`, TUI, `packages/app`, pinned Rune (`591bc516...`) | **Forbidden, zero diff** (`ROADMAP.md:158`, `packages/desktop/AGENTS.md:20`). Rune APIs verified read-only from pinned checkout only. |
| Repository root files outside `.planning/phases/08-reg-10-row-open/` | No drive-by edits, no `.changeset` files, no formatting sweeps. Gate G/temp scripts and dumps live outside repo and are deleted after verification. |

---

## 5. Pre-`registrable` Protection Set Finding (ROADMAP Phase 8 Hygiene — Verified)

`ROADMAP.md:78` lists Phase 8 hygiene: "`ScopeState` pre-`registrable` protection set kept for Phase 11". `08-CONTEXT.md:115` instructs to inspect `state.rs` and report whether it exists.

**Verified finding (`features/workspace-registry/src/state.rs:43-51`, full `state.rs` read):**
```rust
pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    pub(crate) scroll: RefCell<ScrollState>,
    pub(crate) sessions: RefCell<SessionStore>,
    pub(crate) spelling_checked: Cell<bool>,
    pub(crate) spelling_stamp: Cell<Option<u64>>,
    pub(crate) focus_restore: SessionFocusRestore,
}
```
`ScopeState` today holds ONLY those 7 fields — **no pre-`registrable` protection set exists on `ScopeState` or `State`**. Per `08-CONTEXT.md:115`, Phase 8 must **NOT** create one speculatively and must **NOT** touch `model.rs` decode truncation (`model.rs:115` raw-key drop noted by CONTEXT). Planner must explicitly record in `PLAN.md`/`SUMMARY.md` that:
1. Pre-`registrable` set is confirmed absent (not an accidental deletion in Phase 8).
2. Phase 11 (`ORM-*`) must capture pre-`registrable` raw `entries`/`expanded` keys from the raw JSON input **before** `WorkspaceRegistry::from_json_for` (`lib.rs:62` calls `WorkspaceRegistry::from_json_for(value, host.host_platform())`) decodes and drops unregistrable entries (`08-CONTEXT.md:115`).

---

## 6. No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| — (none) | — | — | All 16 repo files to create or modify have concrete, git-tracked (or in-place target-file self) analogs mapped in §2 with verified line excerpts. The Gate G orchestration harness is external ephemeral Node/built-in tooling outside the repository by design (not a repo source file), mapped to verification conventions in §3.11. |

---

## 7. Metadata

- **Analog search scope:** `packages/desktop/features/workspace-registry/src/`, `packages/desktop/features/files/src/`, `packages/desktop/features/switcher/src/`, `packages/desktop/apps/desktop/src/{workspace,session,shell,stories,kernel.rs,app.rs,exports.rs}`, `packages/desktop/crates/{opencode-kit,opencode-kernel,opencode-servers,opencode-search,opencode-ui,opencode-i18n,terminal,ureq-web}/`, `packages/desktop/{Cargo.toml,clippy.toml,AGENTS.md}`, plus pinned-Rune line citations cross-checked against `08-UI-SPEC.md` (Rune checkout itself never edited).
- **Files scanned:** ~75 candidate paths checked with `Glob`/`Grep`/`git ls-files`/`wc -l`; 45+ source files read via `Read` (full single-pass reads for files ≤2000 lines; disjoint non-overlapping `offset`/`limit` ranges for larger files such as `pool.rs`, `health.rs`, `inbox.rs`, `async_task/web.rs`, `http.rs`, `wire_error.rs`, `slots.rs`, `server/registry.rs` — zero re-read ranges).
- **Tracked-source verification:** Every `Closest Analog` and `**Analog:**` path in §1 and §2 was verified git-tracked with non-empty `git ls-files -- <path>` output (none under `.gsd/`, none gitignored runtime/capability mirrors). Secondary `**Source:**` citation paths in §3 were also checked with `git ls-files` (non-empty). The single untracked working-tree file cited for self-excerpts inside §2.12 is `apps/desktop/src/stories/shell/workspace_registry/v11.rs`, which is itself a locked Phase-8 modification target mandated by `ROADMAP.md:154,157` (Phase 7 created it under the no-`git add` rule); its primary `**Analog:**` in §2.12 is git-tracked `stories/shell/workspace_registry.rs`.
- **Git hygiene during mapping:** Zero git mutations run (`git ls-files`, `git diff --cached --name-only` read-only only). `git diff --cached --name-only` verified empty before and after writing. Only `08-PATTERNS.md` written, UTF-8 without BOM, left uncommitted/untracked.
- **Pattern extraction date:** 2026-12-31.