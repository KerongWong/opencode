# Architecture Research

**Domain:** OpenCode Rune Workspace Registry v2 — milestone v1.1 wrap-up integration (UI-05 waterline, UI-06 add-after-auto-open, REG-10 directory availability, independent orphan `expanded` maintenance, and scoped Phase 04/03 review-debt closure)
**Researched:** 2026-12-30
**Confidence:** HIGH (all structural, tick, `StateSlots`, Rune `Tx`/scroll/a11y/wake, `/api/fs/list`, picker, open/focus, and guardrail claims verified directly against live repository source and the pinned Rune rev `591bc51` checkout; product-interpretation choices reserved for discuss-phase are explicitly isolated in [Open Questions](#open-questions-for-discuss-phase))

---

## Reading Guide & Verification Basis

This document is the concrete integration blueprint for roadmap creation (`/gsd-new-milestone` Phase 7) and phase planners. It answers where each v1.1 feature and review fix lives, what modules are new versus modified, exact post-change line budgets against the hard `<= 800` cap, pure state-machine shapes and effect lists, `StateSlots`/stamp discipline (no WR-04 regressions), adapter/host boundaries across native, remote, and `wasm32`, Story/fixture model evidence without `#[test]`, and a dependency- and file-contention-aware Phase 6–12 build order.

**Measured line-count basis:** every "Now (lines)" number below was measured on disk with the exact algorithm of `countLines` in `packages/desktop/scripts/guardrails/rust-scan.mjs:442-447` (newline count, equal to `arch-check.mjs` Rule 8 at `scripts/guardrails/arch-check.mjs:523-530`). These differ slightly from older review/SUMMARY citations — use these numbers, not stale ones:

- Feature files already larger than the prompt's earlier estimates: `actions.rs` is **734** (not 698), `model.rs` **407**, `state.rs` **717**, `sessions.rs` **789** (only **11** lines headroom), `lib.rs` **535**, `view.rs` **551**, `host.rs` **145**, `row_view.rs` **312**, `dialog.rs` **176**, `path.rs` **213**, `project.rs` **57**, `status.rs` **95**, `time.rs` **42**.
- Adapter, Story, and official neighbors measured now:
  - `apps/desktop/src/workspace/registry.rs`: **553**
  - `apps/desktop/src/stories/shell/workspace_registry.rs`: **633**
  - `apps/desktop/src/session/events/react.rs`: **612** (needs **zero** edits in our plan)
  - `apps/desktop/src/session/events/incoming.rs`: **762** (needs **zero** edits — reconnect hook already present)
  - `apps/desktop/src/session/events/mod.rs`: **688** (needs **zero** edits — `form.created` sid fixed in adapter bridge)
  - `apps/desktop/src/shell/view/sidebar.rs`: **677** (needs **zero** edits — `NavSurface::Registry` dispatch already present)
  - `apps/desktop/src/shell/tabs/actions.rs`: **800** — **AT the hard cap (0 headroom)** and an official file; **must not be touched**.

**StateSlots facts verified in `packages/desktop/crates/opencode-kernel/src/slots.rs` (not assumed):**

| API | Code path in `slots.rs` | Effect on `WORKSPACE_REGISTRY` version | Subscription effect inside `sidebar-contents` region |
|---|---|---|---|
| `slots.get(&SLOT)` (via `host.registry()`) | `get` (`:327-329`) → `require_ref` (`:506-508`) → `value_ref_tracked` (`:167-178`) → `record_read(cell.token())` + `cell.value_ref()` (`:142-143` = `Tracked::untracked`) | **Never bumps version** | Calls `record_read` (subscribes active `rune` region/tracked scope to the cell) |
| `slots.get_mut(&SLOT)` (via `host.registry_mut()`) | `get_mut` (`:334-336`) → `require_mut` (`:532-538`) → `value_mut_touch` (`:187-195`) → `cell.value_mut()` (`:145-148` = `&mut **self` `DerefMut`) | **Bumps version on every call**, even if caller writes nothing back | Invalidates every region that read the slot (including `stamp` via version hash and `view` via `s.registry()`) |
| `slots.untracked(&SLOT)` | `untracked` (`:390-392`) → `value_ref_untracked` (`:180-185`) | **Never bumps version** | **Does not call `record_read`** (no subscription) |
| `slots.touch(&SLOT)` | `touch` (`:413-415`) → `touch_meta` (`:641-646`) | **Bumps version** without borrowing `&mut T` | Invalidates subscribers like `get_mut` |
| `Slot::new_untracked_mut()` | `SlotMeta` flag (`:43-55`) → `SlotEntry::Split { value, track }` (`:161-164`, `:187-195`); requires `try_get_mut_untracked`/`get_or_default_mut_untracked` (`:353-375`), panics otherwise (`:546-553`) | `try_get_mut_untracked` mutates without bump; `get_mut` still bumps via `touch` | Split storage cannot use `slots.tracked()` (`:216-220`, `:436-438` panic on Split) |

**Recommendation on `Slot` kind:** keep `WORKSPACE_REGISTRY` as `Slot::new()` (`apps/desktop/src/workspace/registry.rs:26`). Do **not** switch to `new_untracked_mut()` (WR-04 review mentioned it as an alternative): a blanket untracked-mut slot makes it easy for future editors to mutate `phase`/document/waterlines without notifying the view, and `view`/`overlay` code relies on `slots.get` reactivity. Instead keep `Slot::new()` and enforce strict call-site discipline: non-visual machines live in `RefCell` fields reached through `host.registry()` (`&State`, zero version bump), and `host.registry_mut()` is called **only** after a read-only pre-check proves a version-visible value actually changed.

---

## Standard Architecture

### System Overview

```text
┌─────────────────────────────────────────────────────────────────────────────────────┐
│ Tier 4 Host Shell: opencode-desktop (`apps/desktop/src`) — official primitives intact│
├─────────────────────────────────────────────────────────────────────────────────────┤
│ Official shell dispatch (UNCHANGED — already wired for NavSurface::Registry):        │
│  • shell/view/sidebar.rs:290 `NavSurface::Registry => (4, registry::stamp(s), 0)`     │
│  • shell/view/sidebar.rs:489 `NavSurface::Registry => registry::view(s, p)`           │
│  • shell/tabs/actions.rs:771,780 `nav_surface`/`nav_order` (800-line cap: DO NOT EDIT)│
│  • shell/tabs/navigation.rs:128,188,249,414 `nav_order`/`reveal`/`unread_uids`        │
│  • shell/nav/layout_state.rs:348 `registry::sync` on settings layout change           │
│ Official event hooks (UNCHANGED files):                                               │
│  • session/events/react.rs:346 `registry::on_session_event(s, ty, data, sid)` (SSE)   │
│  • session/events/incoming.rs:215 `registry::on_reconnected(s)` (`Incoming::Reconnected`)│
├─────────────────────────────────────────────────────────────────────────────────────┤
│ Thin adapter (feature-facing, `crate::registry` via `exports.rs`):                    │
│  • workspace/registry.rs (~595 lines budget) — `impl WorkspaceRegistryHost for App`, │
│    `RegistryFeature::register` (slots, 3 overlays, 2 scheduled polls, setup/close),   │
│    narrow `stamp`, WR-02 sid/root mapping, official open/tab/session/status projection│
│  • workspace/registry/probe.rs (NEW ~155 lines) — non-blocking `list_server_dir` probe│
│    runner via `opencode_kit::async_task` + `App::deliverer()` completions             │
│  • Stories (Story `App` IS the host — `persists() == false`, no separate fixture host):│
│    stories/shell/workspace_registry.rs (~705 lines) + workspace_registry/v11.rs (NEW) │
├─────────────────────────────────────────────────────────────────────────────────────┤
│ Kernel / Platform / Kit / Rune runtime primitives (used, never modified):             │
│  • StateSlots `Slot<RegistryState>` (`WORKSPACE_REGISTRY`, `Slot::new()`, tracked)    │
│  • Storage `crate::storage::{json, set_json, is_ready, boot_packet}` `opencode.global.dat`│
│  • Jobs `App::deliverer()` (`window_tx` + `waker`), drained at `jobs.poll` `INGEST_PAGES`│
│  • HTTP fs `opencode_kit::servers::fs::list_server_dir` (streaming, `fresh=true`)     │
│  • Official `ProjectsHost::open_draft_in`, `App::open`/`open_mode`, `focus_session_entry`│
│  • Rune `Tx::{wake_at_key, cancel_wake, scroll_to_instant_f64, scroll_into_view_in,    │
│    focus, return_focus}`, `ScrollPos { offset, max, source }`                         │
└───────────────────────────────────▲─────────────────────────────────────────────────┘
                                    │ object-safe, non-generic `&mut dyn WorkspaceRegistryHost`
                                    │ (`WorkspaceRegistryHost: AppEnv + AppFeedback + AppOverlays + 'static`)
┌───────────────────────────────────┴─────────────────────────────────────────────────┐
│ Tier 2 Feature Crate: `opencode-feature-workspace-registry` (`features/workspace-registry`)│
│ `#![forbid(unsafe_code)]` · zero cross-feature deps · zero new third-party deps · ≤800/file│
├─────────────────────────────────────────────────────────────────────────────────────┤
│ Pure domain & explicit transition functions (NO `Tx`, NO host I/O inside `step`):     │
│  • model.rs — `WorkspaceRegistry` doc (`entries`, `scroll_top`, `expanded`),          │
│    `remove` Locked ADR untouched, pure orphan key computation/removal                 │
│  • waterline.rs — `WaterlineState` + `waterline_step` (UI-05, CR-02 `index < 50`)     │
│  • add_open.rs — `AddOpenState` (`idle/awaiting/opening/failed`) + `add_open_step`    │
│  • availability.rs — `AvailabilityState`/`RowProbe` + `availability_step` (REG-10)    │
│  • scroll.rs — `ScrollState { phase: ScrollPhase, .. }` + `scroll_step` (03-IN-03)    │
│  • maintenance.rs — pure orphan plan + `DialogState::MaintainExpanded` orchestration │
│  • focus.rs — `SessionFocusRestore` + `session_focus_step` (moved from state.rs)      │
├─────────────────────────────────────────────────────────────────────────────────────┤
│ Feature edge / coordination layer (executes `Effects` via host / `Tx` AFTER `step`):  │
│  • lib.rs — `poll` (`INGEST_HYDRATE`) + `after_stream` (`DERIVE_TIMELINE`), `prepare`,│
│    `hydrate_scope` (`Waiting→Booted→BootedDirty→Ready`), `install`, `nav_order`,      │
│    `reveal_uid` (`&mut dyn`)                                                         │
│  • sessions.rs / session_cache.rs — `SessionStore` per scope, `RowLoad`, dirty        │
│    coalescing, recency eviction, `flush_loads` over `open` rows                       │
│  • actions.rs — `apply_change` hydration/`persists()` write gate (no-op stamp-free)   │
│  • UI: view.rs (headers, footer, `focus_order`), row_view.rs (session rows),          │
│    dialog.rs (Rename/Remove/Maintain cards & modal wrappers)                          │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

### Component Responsibilities

| Component (exact path) | New / Modify | Current lines → Budget | Responsibility | Communicates With |
|---|---|---|---|---|
| `packages/desktop/features/workspace-registry/src/waterline.rs` | **New** | — → **≤ 260** (target ~230–260) | UI-05 pure waterline state (`WaterlineState`/`RowWaterline`), `waterline_step`, CR-02 `index < 50` lift requirement over full loaded row slice, `next_watermark`, `remaining_hidden`, `visible_len`, edge `show_more` / `poll_lifts` / `on_fold` / `show_more_row` (`El`) | `State` waterline map, `SessionStore` `rows_for`, `RegistryStatus`, `AppEnv::active_session_id`, `Tx` (only `instant()` at press edge) |
| `packages/desktop/features/workspace-registry/src/add_open.rs` | **New** | — → **≤ 310** | UI-06 pure `AddOpenState`/`AddOpenEvent`/`AddOpenEffect` + `add_open_step` (`10.0s` timeout, `attempt`, `disposed`); `ADD_OPEN_WAKE_KEY`; edge `apply_picked_directory` (shared by picker callback and Story), `poll` (checks `RowLoad::Loaded` after `flush_loads`, dialog/menu non-steal), effect runner calling `host.open_session` / `host.open_draft_in` + `host.focus_composer` | `WorkspaceRegistryHost`, `SessionStore` `loaded_rows`, `State.next_token`, `Tx::{wake_at_key, cancel_wake}` |
| `packages/desktop/features/workspace-registry/src/availability.rs` | **New** | — → **≤ 350** | REG-10 `Availability` (`Available`/`Unavailable`), `RowProbe` explicit lifecycle (`Never`/`Queued`/`Running`/`Done`), `AvailabilityState` (`pass` enum + `rows` + `next_attempt`), `availability_step`, edge `poll` (concurrency `4`, deadline ticks, queue prune), `complete_probe` (called from adapter `deliverer` `Apply`), fixture seed helper, `is_unavailable`/`row_open` helpers | `WorkspaceRegistryHost::probe_directory`, `ScopeState.availability` `RefCell`, `host.registry_mut()` once only when settled `unavailable` set changes |
| `packages/desktop/features/workspace-registry/src/scroll.rs` | **New** | — → **≤ 370** | Explicit `ScrollPhase` (`WaitingRender`/`Restoring`/`Landed`/`Idle`) + `ScrollState` (`saved`/`observed`/`max` measurements, zero bool `Cell`s), `ScrollInput`/`ScrollEvent`/`ScrollEffect`, `scroll_step` (03-IN-03 late-growth retry via `ScrollPos.max` growth + bounded retry wake; cancel on `Direct`/`Momentum` user scroll, scope switch, mode disable), `SCROLL_RESTORE_WAKE_KEY`, `impl State` `scroll_inbox` push/drain helpers, `drain` edge runner | `rune::Tx::{scroll_to_instant_f64, wake_at_key, cancel_wake}`, `scroll_key(scope)`, `Phase` doc `set_scroll_top` + `storage_write_json` via hydration gate |
| `packages/desktop/features/workspace-registry/src/focus.rs` | **New (extracted)** | — → **≤ 440** | Move `SessionFocusRestore`, `FocusFrame`, `SessionFocusEvent`, `WakeDirective`, `SessionFocusEffect`, `session_focus_step` and helpers out of `state.rs:142-377`; move `rendered_session_owner`, `visible_directory_keys`, `apply_focus_effect`, `poll_focus_restore`, `row_focus_lost`, `SESSION_FOCUS_WAKE_KEY` out of `row_view.rs`. Apply WR-04 (`tx.clock()`/`tx.input_waiting()`, clone+`next != current` single `registry_mut()`, `acted` return on effect application) | `WorkspaceRegistryHost` (`&State` reads, `registry_mut` only on transition), `Tx` focus/wake APIs |
| `packages/desktop/features/workspace-registry/src/session_cache.rs` | **New (extracted)** | — → **≤ 390** | Move `RowLoad` (drop `Requested.attempt`), `ReloadState`, `SessionStore` out of `sessions.rs`; WR-03 recency metadata (`lru_seq`, `dir_lru`, `row_index` per-entry seq) and recency eviction with protected `open` set and batch hysteresis; `loaded_rows` (`RowLoad::Loaded` only) for UI-06 readiness; `dir_for_session` lookup | Used by `sessions.rs` and `ScopeState.sessions: RefCell<SessionStore>` |
| `packages/desktop/features/workspace-registry/src/maintenance.rs` | **New** | — → **≤ 190** | Independent orphan `expanded` maintenance: public `orphan_expanded_count` / `clean_orphan_expanded(host, scope, generation) -> usize` non-dialog API (guarded by `is_current`, writes via `apply_change` gate), `open_maintenance_dialog`, `confirm_maintenance`. Never called by `remove` | `model` pure orphan methods, `actions::{apply_change, is_current, cancel_dialog, close_dialog_without_focus}` (all `pub(crate)`), `host.on_overlay_opened(MAINTAIN_OVERLAY_ID, None)` |
| `packages/desktop/features/workspace-registry/src/state.rs` | Modify (extract focus & scroll) | **717** → **≤ 560** | `Phase`, `ScopeState` (updated field set below), `MenuState`, `DialogState` (+`MaintainExpanded` variant + pure helper methods), `DragState`/`drag_step` (moved verbatim), `State` struct/`Default`/getters/`row_open`/`unavailable`, `has_expanded_rows`/`has_visible_time_rows` (`open`-aware). Delete `ScrollState`, `focus_clock`/`focus_user_input`, `note_rendered`, `take_scroll_restore` (moved to `scroll.rs`/inbox) | `session_cache`, `scroll`, `focus`, `availability`, `add_open`, `waterline` types |
| `packages/desktop/features/workspace-registry/src/sessions.rs` | Modify (extract store, debt fixes) | **789** → **≤ 520** | Keep `SessionEvent` DTO, `expanded_changed` (available rows only), `session_event`, `session_reconnected` (+ waterline reset + availability `Reconnect` inside existing `registry_mut` borrow), `flush_loads` (WR-05 `open`-key reload + collapsed cancellation on reload frames, WR-06 unreachable guard removal, `open`-set lazy load per UI-03). `pub(crate) use crate::session_cache::SessionStore;` re-export so `state.rs` import path stays valid | `session_cache::SessionStore`, `project::group_for_directories`, `availability`, `waterline` |
| `packages/desktop/features/workspace-registry/src/actions.rs` | Modify (bounded) | **734** → **≤ 750** (target ≤745) | `apply_change` candidate-clone commit (no-op `change` never calls `registry_mut` → no-op stamp neutral), make `apply_change`/`is_current`/`add_folder_in` `pub(crate)`; `add_folder` `done` closure delegates to `apply_picked_directory`; `set_expanded_in` blocks expand of unavailable row and triggers waterline `on_fold` on collapse; `open_draft_for` unavailable no-op guard; `cancel_dialog`/`close_dialog_without_focus` simplified via `DialogState` helpers (net line reduction) | `model`, `add_open`, `availability`, `waterline`, `host.storage_write_json` via existing gate |
| `packages/desktop/features/workspace-registry/src/lib.rs` | Modify | **535** → **≤ 640** | Module declarations + `MAINTAIN_OVERLAY_ID`; `hydrate_scope` scroll resets via `scroll` inbox (no `Cell` bools); `clear_disabled_state`/scope-change cancel wakes & dispose add-open/probes/scroll; `poll` slimmed to `INGEST_HYDRATE` pre-stream duties; `after_stream` added for post-`INGEST_STREAM` duties; `prepare(host, now: f64)`; `nav_order` `open`+waterline-aware; `unread_uids` `open`-aware; `reveal_uid(&mut dyn, ...)` waterline-reveal aware; `pub fn dispose(&mut dyn WorkspaceRegistryHost)` | `host`, `scroll`, `availability`, `waterline`, `add_open`, `focus`, `sessions` |
| `packages/desktop/features/workspace-registry/src/view.rs` | Modify | **551** → **≤ 665** | `sidebar` uses `open` (`row_open`), waterline-sliced session slices, pushes `ScrollInput::{Rendered, Observed}` to `scroll_inbox` (no `note_rendered`, no `Rc<ScrollState>`); `workspace_row` unavailable icon/badge/help/`open`/guarded expand/quick-new `.disabled`+`not_allowed`; footer maintenance entry button; `focus_order` = `open` headers + visible waterline sessions + visible `more:<dir>` buttons | `waterline`, `availability` via `State` helpers, `maintenance::open_maintenance_dialog`, `scroll_inbox` `Rc<RefCell<..>>` |
| `packages/desktop/features/workspace-registry/src/row_view.rs` | Modify (focus moved out) | **312** → **≤ 175** | Keep `SESSION_ROW_H`, `session_rows` (reads shared `is_session_selected` for highlight; session row `on_press`/`on_key`/`on_focus_change` delegate to `focus::row_focus_lost`); extract `is_session_selected` `pub(crate)` pure helper shared with waterline. Focus helpers removed to `focus.rs` | `focus::row_focus_lost`, `status`, `time`, `view::{on_row_key, take_drag_press, session_elem_key}` |
| `packages/desktop/features/workspace-registry/src/dialog.rs` | Modify | **176** → **≤ 300** | Add `maintenance_view` (`sized_modal` `DialogSize::Normal` `Fit::Content`, `role("dialog")`, `described_by`, Cancel `.autofocus()`, Confirm `not_allowed` disabled at `count == 0`) and `maintenance_card` (inner card extracted so Story can render the real production card without `Cx`) | `maintenance::{confirm_maintenance, orphan_count_for_dialog}`, `actions::cancel_dialog`, semantic `Pal` tokens |
| `packages/desktop/features/workspace-registry/src/host.rs` | Modify | **145** → **≤ 195** | Add `ProbeOutcome` (`Available`/`Missing`/`Inconclusive`), `ProbeRequest` (`server`, `scope`, `dir_key`, `directory`, `attempt`), `ProbeCompletion` (`request`, `outcome`); trait `probe_directory`, `focus_composer`; `open_draft_in`/`open_session` return `bool` | Implemented only by `App` in `workspace/registry.rs` (verified: sole `impl WorkspaceRegistryHost for` in repo) |
| `packages/desktop/features/workspace-registry/src/model.rs` | Modify | **407** → **≤ 415** | Delete unused `with_scroll_top`, `entry_for_key`, `version()` + `version` field/local (derive `Default`); add pure `orphan_expanded_keys(platform)` and `remove_orphan_expanded_keys(platform) -> usize` touching only `expanded` map. `remove`/`register`/`rename`/`apply_order` semantics byte-identical | Pure model — never touches storage or host |
| `packages/desktop/features/workspace-registry/src/project.rs` | Modify (tiny) | **57** → **≤ 56** | `group_for_directories` calls `is_visible_row` (IN-01 — eliminates duplicate filter condition, keeps `is_visible_row` used) | Called by `sessions::flush_loads` |
| `packages/desktop/features/workspace-registry/src/status.rs` | Modify (tiny) | **95** → **≤ 115** | Add pure `RegistryStatusCandidates::project(failed, approval, input, working, unread, muted)` applying `!muted` to `failed`/`unread` only (IN-02 shared by adapter and Story so Story runs the real mask function) | Adapter `session_rows` and Story `status_time_observations` |
| `packages/desktop/features/workspace-registry/src/path.rs`, `time.rs` | Untouched | **213**, **42** | Path normalization and 4-bucket relative time stay as-is (`HostPlatform` wasm evaluation handled separately, not changed here) | — |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | Modify | **553** → **≤ 660** | `mod probe;`; `sync` passes `s.clock()` into `prepare`; `stamp` code unchanged (`has_expanded_rows` now `open`-aware); WR-02 `on_session_event` (mode-off early return, `form.created` sid fallback, `s.root_of` activity root id); `on_reconnected` mode-off guard & updated comment; `open_draft_in`/`open_session` return `bool`; `focus_composer`; `probe_directory` → `probe::start`; `session_rows` mute via `RegistryStatusCandidates::project`; `RegistryFeature::register` adds `after_stream` poll at `DERIVE_TIMELINE`, maintenance overlay registration (`.above(REMOVE_OVERLAY_ID)`), and `add_close` dispose; `reveal` takes `&mut App` | Feature crate public API, `crate::servers`, `crate::storage`, `crate::projects`, `OverlayRegistration`, `tick::stage` |
| `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` | **New** | — → **≤ 170** | Adapter-only non-blocking probe transport: resolves `Server` client for `request.server` via `crate::servers::registry::list` + `server_for` (+ sidecar `own_server` fallback); non-live fixture returns deterministic `Inconclusive` via `App::later` with **zero** fs/network I/O; live spawns `opencode_kit::async_task::spawn_boxed_background` running `list_server_dir(&client, None, &dir, true)` (`fresh=true`), maps result to `ProbeOutcome`, delivers via `App::deliverer()` `Apply` calling `availability::complete_probe`; spawn failure falls back to `App::later` `Inconclusive` | `opencode_kit::servers::fs`, `opencode_kit::async_task`, `App::{deliverer, later}`, feature `availability::complete_probe` |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | Modify | **633** → **≤ 720** | `mod v11;`, append variants `7..=11` to `VARIANTS` (indices `0..=6` untouched), append new variant-guarded triggers on unused keys (`i/j/k/p/v/w/z`), delegate `reset`/`view` extras to `v11` for variants `>= 7`, render real `crate::registry::view` preview panel for UI variants, IN-02 scenarios call shared `RegistryStatusCandidates::project` with truthful labels | Feature crate public API, `v11` submodule |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` | **New** | — → **≤ 520** | v1.1 variant seed docs, availability fixture seeding via feature helper, deterministic pure `step` trace tables computed on local variables inside `view` (synthetic `now: f64` — zero mutation of `App`/slots during render), live fixture trigger handlers (`apply_picked_directory`, `show_more`, `clean_orphan_expanded`, maintenance dialog open/confirm), inline `maintenance_card` preview | Feature crate public API (`pub` exports for Story), `App` slot reads |
| `packages/desktop/crates/opencode-i18n/locales/rune/en.json` | Modify | JSON keys | Add new `rune.registry.*` keys (`unavailable`, `unavailable.description`, `showMore.one`, `showMore.other`, `maintenance.*` incl. plural `count.one`/`count.other`) | Compile-time `t!`/`plural!` codegen + `tables-check` |
| `packages/desktop/crates/opencode-i18n/locales/rune/zh.json` | Modify | JSON keys | Exact filename is `zh.json` (simplified Chinese; `zht.json` is traditional and untouched). Add matching `zh` values (`showMore.other`, `maintenance.count.other` are valid CLDR siblings of `en` stem) | `tables-check` unknown-key gate |

---

## Recommended Project Structure

```text
packages/desktop/
├── features/workspace-registry/src/
│   ├── lib.rs               # module decls, MAINTAIN_OVERLAY_ID, install, hydrate_scope, poll (INGEST_HYDRATE),
│   │                        #   after_stream (DERIVE_TIMELINE), prepare, nav_order/unread_uids/reveal_uid, dispose (~625)
│   ├── host.rs              # WorkspaceRegistryHost (object-safe) + Probe DTOs (~195)
│   ├── state.rs             # Phase, ScopeState, DialogState (+ helpers & MaintainExpanded), MenuState,
│   │                        #   DragState + drag_step, State fields/getters, open-aware helpers (~550)
│   ├── model.rs             # WorkspaceRegistry pure document model + pure orphan key ops (~415); remove() untouched
│   ├── path.rs              # unchanged (213)
│   ├── project.rs           # UI-03 filter; is_visible_row used by group_for_directories (~56)
│   ├── status.rs            # RegistryStatusCandidates (+ shared `project` mute mapping), icons/labels (~115)
│   ├── time.rs              # unchanged (42)
│   ├── session_cache.rs     # NEW: RowLoad, ReloadState, SessionStore + recency eviction (~390)
│   ├── sessions.rs          # SessionEvent, expanded_changed, session_event, session_reconnected, flush_loads (~510)
│   ├── focus.rs             # NEW (extracted): SessionFocusRestore + step + poll_focus_restore/row_focus_lost (~440)
│   ├── scroll.rs            # NEW: explicit ScrollPhase machine + scroll_inbox + drain + retry (~365)
│   ├── waterline.rs         # NEW: UI-05 WaterlineState + step + lift/show-more/fold edge & Show more row (~260)
│   ├── add_open.rs          # NEW: UI-06 AddOpenState + step + picker-completion/add-picked & open effect runner (~305)
│   ├── availability.rs      # NEW: REG-10 RowProbe/AvailabilityState + step + dispatch/completion edge (~345)
│   ├── maintenance.rs       # NEW: orphan maintenance pure plan API + dialog open/confirm (~185)
│   ├── actions.rs           # apply_change gate + register/rename/remove/order/expand + dialogs/menu (~745)
│   ├── dialog.rs            # Rename/Remove + Maintain modal views & cards (~295)
│   ├── row_view.rs          # session rows + shared is_session_selected (~170)
│   └── view.rs              # workspace tree, unavailable/quick-new chrome, footer, focus_order (~660)
├── apps/desktop/src/workspace/
│   ├── registry.rs          # App host impl + RegistryFeature (unchanged path; mod probe;) (~645)
│   └── registry/
│       └── probe.rs         # NEW: adapter probe runner (Server client + background list_server_dir + deliverer) (~165)
├── apps/desktop/src/stories/shell/
│   ├── workspace_registry.rs # existing Story entry; VARIANTS 0..6 preserved, 7..11 appended; mod v11 (~715)
│   └── workspace_registry/
│       └── v11.rs           # NEW: v1.1 variant seeds + deterministic trace panels + triggers (~500)
└── crates/opencode-i18n/locales/rune/
    ├── en.json              # add all new `rune.registry.*` keys (base catalog)
    └── zh.json              # exact filename `zh.json` — matching Chinese keys (other 60 locale files untouched)
```

### Line-Budget Ledger (Post-Change Totals, All `<= 760` Target and `<< 800` Hard Cap)

| File | Now (exact) | Key removals / extractions | Key additions | Projected end | Hard-cap margin |
|---|---:|---|---|---:|---:|
| `sessions.rs` | 789 | `RowLoad`/`ReloadState`/`SessionStore` moved to `session_cache.rs` (~272 lines incl. blank/impl blocks), WR-06 unreachable post-fetch guards + duplicate tombstone filter removed (~35 lines) | `open`-set logic, availability/waterline hooks on reconnect, `SessionStore` re-export | **~505** | 295 |
| `session_cache.rs` | new | — | `RowLoad`/`ReloadState`/`SessionStore` (~272) + recency `lru_seq`/`dir_lru`/LRU trim helpers (~90) | **~370** | 430 |
| `state.rs` | 717 | `SessionFocusRestore` machine block `state.rs:142-377` (~236 lines) → `focus.rs`; `ScrollState` bool struct (`:40-55`, ~16 lines) → `scroll.rs`; `note_rendered`+`take_scroll_restore` (`:570-617`, ~48 lines) deleted | `ScopeState` new fields + `new()` (~15), `DialogState::MaintainExpanded` + helper `impl` (~45), `row_open`/`unavailable`/`maintenance_dialog_open` (~20) | **~490** | 310 |
| `focus.rs` | new | — | Moved pure focus machine (~236) + moved focus edge helpers (`row_view.rs:25`, `:148-312` ~167) + WR-04 adjustments (~25) | **~430** | 370 |
| `row_view.rs` | 312 | Focus const & helpers `row_view.rs:25,148-312` (~168 lines) → `focus.rs` | `is_session_selected` shared helper (+8), delegate `on_focus_change` (+2) | **~155** | 645 |
| `lib.rs` | 535 | `drain_scroll` (`lib.rs:181-260`, 80 lines) → `scroll.rs`; old scroll `Cell` reset blocks in `hydrate_scope` (~20 lines) replaced by short `scroll` calls; `take_scroll_restore` block removed (4 lines) | `pub mod` decls (7), `after_stream` (~40), expanded disable/scope cleanup (~18), waterline-aware `nav_order`/`reveal_uid` (~25), `MAINTAIN_OVERLAY_ID` (1) | **~560** | 240 |
| `scroll.rs` | new | — | `ScrollPhase`/`ScrollState`/`ScrollInput`/`ScrollEvent`/`ScrollEffect` (~95), pure `scroll_step` & helpers (~140), `impl State` inbox (~30), `drain` edge + `Persist` gate (~95) | **~365** | 435 |
| `actions.rs` | 734 | `cancel_dialog` + `close_dialog_without_focus` compressed via `DialogState` helpers (~-24 net), candidate-clone `apply_change` (~same/slightly shorter) | `set_expanded_in` guard + fold hook (+8), `open_draft_for` guard (+3), `add_folder` closure delegation to `apply_picked_directory` (~0 net, calls `pub(crate) add_folder_in`), `pub(crate)` visibility edits (0) | **~722–745** | ≥55 |
| `view.rs` | 551 | `note_rendered`/`Rc<ScrollState>` plumbing (~12 lines simplified) | `open`/unavailable row chrome & quick-new state (~35), waterline slice + Show more append in `sidebar` (~20), footer maintenance button (~45), `focus_order` waterline/`more` entries (~15) | **~650** | 150 |
| `workspace/registry.rs` | 553 | `session_rows` mute block simplified via `RegistryStatusCandidates::project` (-2 net) | `mod probe` (1), `on_session_event` WR-02 + mode guards (~+12), `bool` returns & `focus_composer`/`probe_directory` (~+14), `reveal` `&mut App` (0), maintenance overlay registration (~18), `after_stream` schedule + `add_close` (~7) | **~605** | 195 |
| `stories/shell/workspace_registry.rs` | 633 | IN-02 strings replaced by shared `project` calls (net ~0) | `mod v11` (1), `VARIANTS` +5 rows (+5), appended guarded keys (~35), `reset`/`view` delegation + sidebar preview panel (~45) | **~715** | 85 |

### Structure & Folder-Shape Rationale (Verified Against `folder-shape.mjs`)

`packages/desktop/scripts/folder-shape.mjs:73-101` computes each Rust file's family prefix as the substring **before the first `_`** (`stem.slice(0, at)` where `at` is the first `_`; files with no `_` are skipped entirely). A prefix family errors when `n >= 2` and `prefix` is anchored (`prefix.rs` or `prefix/` exists) or `n >= 3` when unanchored. Folder breadth warns `> 40` and errors `> 60` non-test files in the same directory (`:10-11`, `:56-60`). All proposed names were checked against these exact rules:

- **Feature `src/` (13 existing → 20 `.rs` files total):** breadth is 20, far below 40.
  - Single-word stems with **no underscore** (`availability.rs`, `focus.rs`, `maintenance.rs`, `scroll.rs`, `waterline.rs`) are **never** counted in prefix families (`at == -1` is skipped). Also do not create `availability_*.rs`, `scroll_*.rs`, etc. next to them.
  - `add_open.rs` has prefix `add` → `n = 1` (`add.rs` and `add/` do not exist, and no other `add_*.rs` is added) → passes.
  - `session_cache.rs` has prefix `session` → `n = 1` (`sessions.rs` has **no underscore**, so `sessions.rs` is skipped and does **not** count toward prefix `session` or `sessions`; `session.rs` and `session/` do not exist → unanchored → threshold 3) → passes. **Rule for executors:** never add a second `session_*.rs` without checking `session` anchoring, and never create 3 `session_*.rs` files in `src/`.
  - Existing `row_view.rs` has prefix `row` → `n = 1` (`row.rs`/`row/` absent) → unchanged and clean.
- **Adapter `workspace/registry.rs` + `workspace/registry/probe.rs` (no move of `registry.rs`):**
  - Rust 2018 resolves submodule `mod probe;` inside `workspace/registry.rs` to `workspace/registry/probe.rs` — `workspace/mod.rs`, `exports.rs`, and `kernel.rs` need **zero** changes.
  - In `workspace/`, `probe.rs` lives in subfolder `workspace/registry/` (not counted as a direct file of `workspace/`), `registry.rs` has no `_`, and there are no `registry_*.rs` siblings → `registry` family count in `workspace/` is **0**. Inside `workspace/registry/`, only `probe.rs` (no `_`) exists → family count **0**, breadth **1**.
- **Story `stories/shell/workspace_registry.rs` + `stories/shell/workspace_registry/v11.rs` (no second `workspace_*.rs` file):**
  - Avoids naming a second sibling `workspace_registry_*.rs` in `stories/shell/` (prefix `workspace` count would rise from 1 to 2–3). Putting Story helpers in `workspace_registry/v11.rs` keeps `stories/shell/` direct `.rs` count at **18** and gives the subfolder a single `v11.rs` file (stem `v11` has no `_` → clean).
  - `stories/shell/mod.rs:17` already declares `pub(crate) mod workspace_registry;` and `stories/order.rs:152` already lists `"Workspaces/Registry"`. Keeping **one** Story path with appended variants means **no `stories/order.rs` or `stories/shell/mod.rs` edit** and `tables-check` story table stays green.

---

## Architectural Patterns

### Pattern 1: Explicit Pure State Machines at Feature Edge (`step(&mut State, Event) -> Effects`)

**What:** Every lifecycle/phase behavior is one explicit `enum` whose variants carry only fields valid in that state, plus a pure `step(&mut State, Event) -> Vec<Effect>` (or `Effect` return) with **no `Tx`, no `WorkspaceRegistryHost`, no `storage_*`, and no `std::time::Instant`/`SystemTime`** inside `step`. The caller (edge runner in `poll`/`after_stream`, a UI `on_press` closure, or an adapter `deliverer` `Apply` callback) executes returned effects after dropping `RefCell` borrows, and re-enters `step` with completion/timer events (`Opened`, `OpenFailed`, `Completed`, `Tick`).

**Why:** Directly enforces `packages/desktop/AGENTS.md` "Explicit state machines" ("No encoded state... One `enum State`... `step(&mut State, Event) -> Effects`... Timers and async completions arrive as events"). Pure functions also make deterministic Story trace observations trivial without `#[test]` and without mutating slots during render.

**Trade-offs:** Cloning a small state enum out of `&State` to compute `next` before a conditional `registry_mut()` write costs one small `String` clone on transition checks, but eliminates double `get_mut` version bumps and keeps borrows short. Machines that mutate through `RefCell` via `host.registry()` avoid even that clone.

#### 1A. UI-05 Waterline (`waterline.rs`) — CR-02 `index < 50`, memory-only, zero persistence

Exact semantics reconciled from `requirement-v2.md:187-190`, `05-waterline-expanded.md:13-20`, CR-02 (`PROJECT.md:102,123`), and old branch `sessions.ts`/`sidebar.tsx` inspected via `git show workspace-registry`:

- Constants: `WATERLINE_BASE: usize = 5`, `WATERLINE_STEP: usize = 5`, `WATERLINE_LIFT_INDEX_LIMIT: usize = 50` — lift applies only at **0-based `index < 50`** (i.e. `sessions.iter().take(50).enumerate()`, indices `0..=49`, max lift `50`). Old branch `index <= SESSION_WATERMARK_AUTO_MAX` was the exact off-by-one CR-02 overrides.
- Lift statuses: `RegistryStatus::Working | Approval | Input` **or currently selected session** (`is_session_selected`, same predicate as row highlight). `Failed`, `Unread`, `Idle` never lift.
- Requirement derives from **all loaded rows of the row's slice** (`sessions_for(scope, key)`, already capped at 50 and including below-waterline unmounted sessions) — never from mounted row callbacks. Rows with no loaded data contribute `required = 0` (`Never`/`Requested` with empty rows → 0).
- Monotonic while open: auto-lift and Show more only ever increase the effective stored waterline; a falling attention requirement does **not** lower it while open.
- Fold reset: on collapsing (`expanded: true -> false`), set waterline to `FoldReset` with `count = max(5, required_at_fold)` (or remove map entry when `count == 5` → `Baseline`). While folded (`!open`), the lift pass **skips** the row so hidden attention sessions never push it back up while collapsed. Re-expanding derives `max(stored_baseline, required_now)`: if it was reset to `max(5, required_at_fold)`, still-attention sessions already fit inside the reset baseline, so there is no drop-to-5-then-jump flicker ("不会被立即顶回").
- Memory-only lifecycle: stored in `ScopeState.waterlines: WaterlineState` inside `StateSlots` memory only; **never** a field of `WorkspaceRegistry` and never serialized into `to_json()`. Reset to baseline on fold (rule above), fresh document hydration (`ScopeState::new` / fresh `Ready` hydrate), `session_reconnected` full reload ("刷新/重载/重启回基线"), and restart. Retained per scope in memory across server scope switches and mode toggles (consistent with SET-03 view-state retention). Never touches `storage_write_json`.
- Show more rule: `next_watermark(current, total)`:
  - if `current >= total` → `current` (monotonic, never drops);
  - if `total <= 5` → `total`;
  - `remaining = total - current`: if `remaining <= 5` → `total` (one click shows all remaining `<= 5`, and since `remaining == 0` afterwards the button hides); else `current + 5` (mathematically `min(total, current + 5)` for `current < total`).
  - Button rendered iff `open && remaining_hidden(total, effective_waterline) > 0` (so `total = 6` starts folded at 5 with `Show 1 more`; `total <= 5` never renders a button; no `Show less` exists anywhere in code). Label count uses `remaining` (`plural!("rune.registry.showMore", remaining)`), matching old branch `sidebar.tsx:642` verbatim — see Open Question Q2 for the `min(5, remaining)` alternative.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowWaterline {
    /// Not stored in map: effective baseline 5.
    Baseline,
    /// Reset on fold to `max(5, required_at_fold)` (`count > 5`); stable baseline for re-expand.
    FoldReset { count: usize },
    /// Raised by Show more click or auto-lift (`count > 5`), monotonic while open.
    Raised { count: usize },
}

impl RowWaterline {
    pub fn effective(self) -> usize {
        match self { Self::Baseline => 5, Self::FoldReset { count } | Self::Raised { count } => count }
    }
}

#[derive(Default)]
pub struct WaterlineState {
    pub(crate) rows: std::collections::BTreeMap<String, RowWaterline>, // absent key == Baseline
}

pub enum WaterlineEvent {
    ShowMore { dir_key: String, total: usize },
    FoldReset { dir_key: String, required: usize },
    AttentionLift { dir_key: String, required: usize },
    Reveal { dir_key: String, index: usize }, // reveal below-waterline session at 0-based `index`
    ClearScope,
}

pub enum WaterlineEffect {
    None,    // steady state: caller MUST NOT touch `registry_mut()` or call `tx` (zero stamp change)
    Changed, // stored waterline value changed: caller writes via one `registry_mut()` (or commits batch) and updates view
}

fn effective_of(state: &WaterlineState, key: &str) -> usize {
    state.rows.get(key).copied().unwrap_or(RowWaterline::Baseline).effective()
}

pub fn waterline_step(state: &mut WaterlineState, event: WaterlineEvent) -> WaterlineEffect {
    match event {
        WaterlineEvent::ClearScope => {
            if state.rows.is_empty() {
                return WaterlineEffect::None;
            }
            state.rows.clear();
            WaterlineEffect::Changed
        }
        WaterlineEvent::FoldReset { dir_key, required } => {
            // Fold reset is the ONLY transition allowed to lower a previously Raised waterline.
            let count = WATERLINE_BASE.max(required.min(WATERLINE_LIFT_INDEX_LIMIT));
            let next = if count == WATERLINE_BASE { None } else { Some(RowWaterline::FoldReset { count }) };
            if state.rows.get(&dir_key).copied() == next {
                WaterlineEffect::None
            } else {
                match next {
                    Some(value) => { state.rows.insert(dir_key, value); }
                    None => { state.rows.remove(&dir_key); }
                }
                WaterlineEffect::Changed
            }
        }
        WaterlineEvent::ShowMore { dir_key, total } => {
            let current = effective_of(state, &dir_key);
            let next = next_watermark(current, total);
            if next == current {
                WaterlineEffect::None
            } else {
                state.rows.insert(dir_key, RowWaterline::Raised { count: next });
                WaterlineEffect::Changed
            }
        }
        WaterlineEvent::AttentionLift { dir_key, required } => {
            let current = effective_of(state, &dir_key);
            let target = required.min(WATERLINE_LIFT_INDEX_LIMIT);
            if target <= current {
                WaterlineEffect::None
            } else {
                state.rows.insert(dir_key, RowWaterline::Raised { count: target });
                WaterlineEffect::Changed
            }
        }
        WaterlineEvent::Reveal { dir_key, index } => {
            let current = effective_of(state, &dir_key);
            let target = index.saturating_add(1);
            if target <= current {
                WaterlineEffect::None
            } else {
                state.rows.insert(dir_key, RowWaterline::Raised { count: target });
                WaterlineEffect::Changed
            }
        }
    }
}
```

Where `next_watermark` is the pure batch rule (`current` is effective current waterline `>= 5`):
`if current >= total { current } else if total <= 5 || total - current <= 5 { total } else { current + 5 }`. Put `WaterlineState` inside `ScopeState.waterlines: WaterlineState` (plain field). Edge helpers:
> - `show_more(host, scope, generation, key)`: read-only check `is_current` (`registry_enabled`, `active_scope == scope`, `scope_generation == generation`), compute next waterline via pure `next_watermark` from `host.registry()` `waterline_for` first; if `next == current` return `false` without touching `registry_mut()`. Only if different, call `host.registry_mut()` once to insert `Raised { count: next }` (only for an `open` row) and return `true`. Story presses also call `tx.instant()` in the view `on_press` closure.
> - `poll_lifts(host)` in `after_stream` after `flush_loads`: with read-only `host.registry()` iterate visible `open` rows (`row_open`), compute `required = required_waterline(&sessions, is_selected)` (`Working`/`Approval`/`Input`/selected at `index < 50`), collect `(dir_key, required)` where `required > current_effective` and `required > stored_effective` into a small `Vec`. If `Vec` is **empty** → return `false` without touching `registry_mut()`. Otherwise call `host.registry_mut()` **once** and apply all lifts → **at most one slot version bump per frame with real lifts, zero on steady frames**.
> - `on_fold(host, scope, key)` called from `set_expanded_in` only when `set_expanded` actually changed (`expanded` became `false`): compute `required` from current `sessions_for` (all loaded rows, not just visible prefix), commit fold reset inside the **same** `registry_mut()` already performed for the fold mutation (or one additional mutation on real fold event — zero steady-state cost). Resetting to baseline during fold changes sidebar content anyway (fold rebuilds region legitimately).

#### 1B. UI-06 Add-After-Auto-Open (`add_open.rs`) — `idle/awaiting/opening/failed`, `attempt`, `disposed`, 10s timeout

Matches `requirement-v2.md:191-195`, `04-add-open.md`, `A10` (`requirement-v2.md:310`), and old branch `add-open-machine.ts` (inspected verbatim via `git show`), adapted to Rune `wake_at_key` and synchronous `SessionStore` loading.

```rust
pub const ADD_OPEN_TIMEOUT_SECS: f64 = 10.0;
pub(crate) const ADD_OPEN_WAKE_KEY: rune::WakeKey = rune::WakeKey::new(0x7773_616f_3030_3031); // "wsao0001", unique (grep-verified)

#[derive(Clone, Debug, PartialEq)]
pub enum AddOpenState {
    Idle,
    Awaiting {
        attempt: u64,
        scope: opencode_kit::servers::ServerScope,
        server: opencode_kit::servers::ServerKey,
        generation: u64,
        dir_key: String,
        due: f64, // logical seconds (`Tx::clock` / poll `now` domain), set to now + 10.0 on entry
    },
    Opening {
        attempt: u64,
        scope: opencode_kit::servers::ServerScope,
        server: opencode_kit::servers::ServerKey,
        generation: u64,
        dir_key: String,
    },
    Failed { attempt: u64 },
}

pub enum AddOpenEvent {
    Registered { attempt: u64, scope: opencode_kit::servers::ServerScope, server: opencode_kit::servers::ServerKey,
        generation: u64, dir_key: String, now: f64 },
    SessionsReady { attempt: u64, scope: opencode_kit::servers::ServerScope, generation: u64,
        recent_session_id: Option<String> },
    Tick { now: f64 }, // timer input arrives as event; step compares `now + 1e-6 >= due`
    Opened { attempt: u64 },
    OpenFailed { attempt: u64 },
    DirectoryUnavailable { attempt: u64 }, // optional fail-fast when target settles unavailable (Open Question Q4)
    Disposed,
}

pub enum AddOpenEffect {
    ArmWake { due: f64 },  // edge: tx.wake_at_key(ADD_OPEN_WAKE_KEY, due)
    CancelWake,            // edge: tx.cancel_wake(ADD_OPEN_WAKE_KEY)
    OpenRecent { attempt: u64, server: opencode_kit::servers::ServerKey, session_id: String },
    OpenDraft { attempt: u64, server: opencode_kit::servers::ServerKey, directory: String },
}
// NOTE: AddOpenEffect has NO toast/dialog/persist/scroll variant by construction — silent failure is statically unrepresentable
// inside `step` to violate UI-06. Machine transitions are non-visual and live in `ScopeState.add_open: RefCell<AddOpenState>`,
// mutated via `host.registry()` (`&State`) so `add_open` transitions NEVER bump `WORKSPACE_REGISTRY` slot version.
```

**Transition table (pure `add_open_step(&mut AddOpenState, AddOpenEvent) -> Vec<AddOpenEffect>`):**

| Current state | Event | Guard | Next state | Effects |
|---|---|---|---|---|
| Any | `Disposed` | — | `Idle` | `[CancelWake]` if previous was `Awaiting` (emitting unconditionally when `previous != Idle` is also safe — `cancel_wake` on unarmed key is a documented no-op) |
| `Idle` / `Failed` | `Registered` | — | `Awaiting { attempt, ..., due: now + 10.0 }` | `[ArmWake { due: now + 10.0 }]` |
| `Awaiting { .. }` / `Opening { .. }` | `Registered` (rapid consecutive Add) | fresh monotonic `attempt` (minted from `State.next_token`, never reused) | new `Awaiting { new attempt, ..., due: now + 10.0 }` | `[ArmWake { due: now + 10.0 }]` — `wake_at_key` **replaces** deadline under same key (`wake.rs:77-82`), so no extra wake accumulation |
| `Awaiting` | `Tick { now }` | `attempt` n/a (single active), `now + 1e-6 >= due` | `Failed { attempt }` | `[CancelWake]` |
| `Awaiting` | `Tick { now }` | `now + 1e-6 < due` | unchanged | `[]` (**zero `Tx` calls**, and if applied through `RefCell` `borrow_mut` after comparing first, zero state mutation on non-due ticks — use `borrow()` read-only check first or pure `step` returning `Unchanged` — recommended pattern: compute on cloned small `AddOpenState` outside borrow and write back to `RefCell` **only if `next != current`**) |
| `Awaiting` | `SessionsReady { attempt: ev, scope, generation, recent_session_id }` | `*ev == self.attempt && *scope == self.scope && *generation == self.generation` | `Opening { attempt, scope, server, generation, dir_key }` | `[CancelWake]` + `[OpenRecent { attempt, server, session_id }]` if `Some(id)`, else `[OpenDraft { attempt, server, directory: dir_key }]` (i.e. `vec![CancelWake, open_effect]`) |
| `Awaiting` | `DirectoryUnavailable { attempt }` (if adopted per Q4) | `attempt == self.attempt` | `Failed { attempt }` | `[CancelWake]` |
| `Opening` | `Opened { attempt: ev }` | `*ev == self.attempt` | `Idle` | `[]` (wake already cancelled on entering `Opening`) |
| `Opening` | `OpenFailed { attempt: ev }` | `*ev == self.attempt` | `Failed { attempt }` | `[]` |
| Any non-matching variant/event | stale `attempt`/`scope`/`generation`, `Opened` in `Awaiting`, `Tick` in `Opening`, etc. | — | unchanged (`std::mem::take` then restore, or match by value returning `(current, vec![])`) | `[]` |

**Session-data-ready detection (no re-polling loop):**
- Add a `pub(crate) fn loaded_rows(&self, server: &ServerKey, key: &str) -> Option<Rc<[RegistrySession]>>` on `SessionStore` (in `session_cache.rs`) that returns `Some(rows)` **only** for `Some(RowLoad::Loaded { rows, .. })` and when `self.server.as_ref() == Some(server)`. It deliberately returns `None` for `RowLoad::Requested { .. }` even though `Requested` retains a previous `rows` snapshot (`sessions.rs:48-71` comment) — opening a stale pre-refresh snapshot would violate "等待该行会话数据就绪".
- `add_folder_in` already auto-expands the added/restored row in one storage write and calls `sessions::expanded_changed` (`actions.rs:253-256`), which sets `RowLoad::Requested`. `flush_loads` (running in `after_stream` after `INGEST_STREAM`) resolves synchronous `host.session_rows` into `RowLoad::Loaded` in the **same call**. `add_open::poll` runs **immediately after `flush_loads`** inside `after_stream`, so on the first pass after registration it already sees `RowLoad::Loaded` (typically the very first `after_stream` frame after picker completion — no wake loop needed).
- Additional prompt wake on relevant events without polling: in `after_stream`, `add_open::poll` checks readiness every time it runs (and `after_stream` runs on every non-fast-exit poll tick, including frames woken by SSE `tick.stream`, `jobs.poll`, user input, or the 10s `ADD_OPEN_WAKE_KEY`). When `Awaiting` is active and no transition occurs on a frame, `add_open` schedules **no** follow-up per-frame wake — only the single pre-armed `ADD_OPEN_WAKE_KEY` at `due` remains. If a future async `session_rows` host leaves `Requested` pending across frames, readiness checks still run on every stream/jobs/notification wake and land on `Loaded` without ever spinning per frame (optionally also call `tx.request_poll()` from `on_session_event` only when `Awaiting` targets that row and `dirty` was set — cheap one-line bridge improvement if desired, not required for synchronous host).
- **Scope/server/attempt re-verification at edge before opening:** effect runner (`&mut dyn WorkspaceRegistryHost`, outside `step`) re-checks `host.registry_enabled()`, `host.active_scope() == scope`, `host.active_server() == server`, and `scope_generation(scope) == generation` (for `Awaiting`-captured generation). If any mismatches → feed `Event::Disposed` (or drop effects silently without opening wrong-scope target) and cancel wake. For `OpenRecent`, also verify `session_id` is still present in `loaded_rows(server, dir_key)` — if absent, feed `Event::OpenFailed { attempt }` (mirrors old `sidebar.tsx` driver which re-checked session presence and dispatched `open.failed`).
- **`open_session` / `open_draft_in` and input focus (`OpenDraft`):**
  - `host.open_session(server, session_id, tx)` calls existing `with_server` + `clear_home_search(false)` + `s.open` (`workspace/registry.rs:323-331`), which runs `open_with_mode` → `focus_opened_entry` (`session/meta/open.rs:525`) → `focus_session_entry` (focuses `"prompt"` or active dock). Pass **raw `session.id`** (NOT `session.uid` — `open` takes raw session id; `uid` is only for official `nav_order`/`Tab` identity). Return `true` from `App`'s `open_session` after dispatch (`false` if adapter guard rejects cross-server mismatch).
  - `host.open_draft_in(server, directory, tx)` reuses official `ProjectsHost::open_draft_in` (`workspace/projects.rs:307-337` — reuses current draft or calls `new_draft_tab`, switches directory via official flow, sets `composer.focused` when eligible). Then call new `host.focus_composer(tx)` implemented on `App` as `let _ = self.focus_session_entry(true, tx.focus_visible(), tx);` (`session/timeline/question.rs:109-156` — sets `composer.focused = true` and calls `tx.focus("prompt", ring)` respecting touch-controls `auto_focus_composer` and question/permission dock priority, not duplicating official focus rules).
  - Feed `Event::Opened { attempt }` back into `step` immediately after dispatching effects (`Idle` terminal) or `Event::OpenFailed { attempt }` when host returns `false` (→ `Failed`, silent).
- **Dialog/menu non-steal while `awaiting`:** in `add_open::poll`, only emit `SessionsReady` into `step` when `matches!(host.registry().dialog, DialogState::Closed)` and `matches!(host.registry().menu, MenuState::Closed)`. While a dialog or menu is open, leave machine in `Awaiting` (its 10s timeout still bounds the wait silently to `Failed` if user never closes it). Prevents auto-open from yanking focus out of a Rename dialog or context menu (same non-steal principle verified in G-04-4 Case D).
- **`disposed` cleanup:** call `Disposed` (cancelling `ADD_OPEN_WAKE_KEY` via `tx.cancel_wake`) on:
  - mode disable (`clear_disabled_state` — once on transition),
  - server scope switch (`poll` scope-change branch — dispose every scope's non-`Idle` `add_open` and cancel key once),
  - server reconnect if generation invalidates the wait? `session_reconnected` bumps `scope_state.generation` (`sessions.rs:537`) — `add_open::poll` generation guard then ignores `SessionsReady` for old generation; cleanest is `session_reconnected` also transitions `add_open` to `Idle` + cancels `ADD_OPEN_WAKE_KEY` (or sends `Disconnected` event → `Failed` silently — recommend `Disposed` → `Idle` on reconnect so a dead wait never blocks, silent, no auto-open after reconnect storm),
  - window close: `builder.add_close("workspace_registry.close", |s| opencode_feature_workspace_registry::dispose(s))` (`CloseFn<S> = fn(&mut S)` at `scheduler/types.rs:48` — no `Tx` param: `dispose` transitions `add_open` to `Idle`, bumps `next_token`/generation on scopes, and clears availability in-flight `Running`/`Queued` rows so any late completion before teardown is discarded; runtime drops keyed wakes on window close).

#### 1C. REG-10 Availability Probe Lifecycle (`availability.rs`) — explicit per-row enum, bounded concurrency, typed outcomes

`ProbeOutcome` (host DTO in `host.rs`) vs `RowProbe` (feature state in `availability.rs`):

```rust
// host.rs DTOs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeOutcome {
    Available,     // directory listed OK (even if empty!)
    Missing,       // server 404 on /api/fs/list (FileNotFoundError: missing path OR not-a-directory)
    Inconclusive,  // timeout, transport, 401/403, 503 UnavailableError, intercepted, body/parse failure, no client
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeRequest {
    pub server: opencode_kit::servers::ServerKey,
    pub scope: opencode_kit::servers::ServerScope,
    pub dir_key: String,   // normalized directory key (identity in availability map & `open` computation)
    pub directory: String, // path spelling sent to probe (`entry.directory`, server-adopted spelling when calibrated)
    pub attempt: u64,      // per-row attempt token minted by AvailabilityState.next_attempt
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeCompletion {
    pub request: ProbeRequest,
    pub outcome: ProbeOutcome,
}
```

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    Available,
    Unavailable,
}

/// Explicit per-row lifecycle. While Queued/Running, `last` carries the prior settled availability so transient
/// re-checks NEVER flicker `open` off/on and never bump the tracked slot version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowProbe {
    Never,
    Queued { attempt: u64, last: Availability },
    Running { attempt: u64, last: Availability, deadline: f64 }, // deadline = logical `now` + PROBE_TIMEOUT_SECS
    Done(Availability),
}

impl RowProbe {
    pub fn is_unavailable(&self) -> bool {
        match self {
            Self::Done(Availability::Unavailable) => true,
            Self::Queued { last: Availability::Unavailable, .. } | Self::Running { last: Availability::Unavailable, .. } => true,
            Self::Never | Self::Queued { .. } | Self::Running { .. } | Self::Done(_) => false,
        }
    }
    fn attempt(&self) -> Option<u64> { ... } // Some for Queued/Running, None for Never/Done
}

/// Only tracks whether automatic first-load enqueue of `Never` rows has already happened for this scope lifetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvailabilityPass {
    BeforeFirstLoad,
    Started,
}

pub struct AvailabilityState {
    pub(crate) pass: AvailabilityPass,
    pub(crate) rows: std::collections::BTreeMap<String, RowProbe>, // pruned to visible keys each poll; empty entries removed
    pub(crate) next_attempt: u64,
}

pub const MAX_IN_FLIGHT_PROBES: usize = 4;
pub const PROBE_TIMEOUT_SECS: f64 = 8.0; // logical feature deadline < HTTP LIST_TIMEOUT (15s) so slots free before workers time out

pub enum AvailabilityEvent {
    Hydrated, // scope document first exists (`Phase::Booted` or `Ready`, or Story `install`) — caller passes `visible` in Poll
    Reconnect, // enqueue ALL visible rows (incl. previously `Done`) for fresh probe on reconnect
    Added { dir_key: String }, // newly registered/restored row (REG-06 line 154: "登记后按目录可用性探测显示不可用状态")
    Poll { now: f64, visible: Vec<(String, String)> }, // visible `(dir_key, directory)` pairs of active scope
    Completed { attempt: u64, dir_key: String, outcome: ProbeOutcome },
    Cancel,   // mode disable / scope leave: abort Queued/Running to `Done(last)` (or clear), keep settled `Done` where useful
    Reset,    // hard reset on dispose: clear map, pass = BeforeFirstLoad
}

pub enum AvailabilityEffect {
    Start(ProbeRequest), // caller (outside `step` and outside `RefCell` borrow) calls `host.probe_directory(req, tx)`
    ViewChanged,         // `is_unavailable` changed for >=1 row: caller bumps tracked slot once (`host.registry_mut()`) so `stamp`/region rebuild
}
```

**Pure `availability_step` rules (no `Tx`, no host):**
1. `Poll { now, visible }`:
   - Prune `rows` with `retain` to keys present in `visible` (removes map keys for removed/hidden rows so map size is bounded by visible registry rows; BTreeMap nodes deallocate on removal — no stale capacity lock).
   - If `pass == BeforeFirstLoad` (and `Hydrated`/doc-present precondition checked by caller or via event): enqueue every visible `RowProbe::Never` (or missing key) as `Queued { attempt: mint, last: Availability::Available }` and set `pass = Started`.
   - Handle logical timeouts on `Running { deadline, last, .. }` where `now + 1e-6 >= deadline`: transition to `Done(last)` (timeout is `Inconclusive` — preserves previous availability, does **not** mark folder missing). Collect slot before/after `is_unavailable` (identical for timeout → no `ViewChanged` from timeouts alone).
   - Dispatch: `running = count(RowProbe::Running)`; `free = MAX_IN_FLIGHT_PROBES.saturating_sub(running)`. If `free > 0` and `Queued` entries exist: collect `Queued` `(dir_key, attempt, last)` sorted by `attempt` ascending (FIFO fairness, deterministic), take `free` entries, transition each to `Running { attempt, last, deadline: now + PROBE_TIMEOUT_SECS }`, and look up each key's `directory` in `visible` to emit `AvailabilityEffect::Start(ProbeRequest { server, scope, dir_key, directory, attempt })` (pass `server`/`scope` in `Poll` or store on `AvailabilityState` — passing in `Event::Poll { scope, server, now, visible }` keeps `AvailabilityState` free of redundant identity fields). Recompute nothing per-frame once `Queued` is empty and no deadline is due: pure `step` returns **empty** `effects` vec → caller performs **zero** host calls and **zero** `registry_mut()`.
2. `Reconnect`: for every `(dir_key, _)` in `visible`: transition `Never`/`Done`/`Queued` to `Queued { attempt: mint, last: current_availability_or_available }`; for `Running` rows also re-queue with a fresh `attempt` (old worker completion now fails the `attempt` match below and is discarded cleanly; new dispatch still respects `MAX_IN_FLIGHT_PROBES` among current `Running` rows — brief bounded overlap of abandoned workers that finish on their own 15s HTTP timeout, feature slots bounded by 4 active rows). Set `pass = Started`. No `ViewChanged` emitted (prior `last` preserved while probing).
3. `Added { dir_key }`: if key is visible, set `Queued { attempt: mint, last: current }` (unless already `Queued`/`Running` for a newer add). Do **not** reset `pass`. REG-06 explicitly requires nonexistent folders to be registered and then probed (`requirement-v2.md:154`).
4. `Completed { attempt, dir_key, outcome }`:
   - Find `rows.get_mut(&dir_key)`. Apply **only** when `matches!(row, RowProbe::Running { attempt: cur, .. } if *cur == attempt)` — otherwise return `vec![]` (stale completion from before reconnect, before a newer add, or after cancel → dropped silently, zero state change).
   - Compute `unavailable_before = row.is_unavailable()`, then:
     - `ProbeOutcome::Available` → `*row = RowProbe::Done(Availability::Available)`
     - `ProbeOutcome::Missing` → `*row = RowProbe::Done(Availability::Unavailable)`
     - `ProbeOutcome::Inconclusive` → `*row = RowProbe::Done(last_availability)` (extract `last` from old `Running` variant; generic failure never proves folder missing — aligns with `location_missing/sync.rs:156` principle and X-05 "失败时不污染 UI 状态", fixing old branch's catch-all `unavailable` flaw).
   - If `is_unavailable()` changed vs `unavailable_before` → include `AvailabilityEffect::ViewChanged` in return vector (and `complete_probe` edge calls `host.registry_mut()` once to bump tracked version and `tx.instant()`). When `unavailable` flips `Unavailable -> Available` on a row with persisted `expanded = true`, `open` becomes `true` → `flush_loads` (immediately after `availability::poll` / next `after_stream`) lazy-loads its sessions per `RowLoad` and `view` shows its rows again — persisted `expanded` was never deleted during unavailability.

**Trigger sources (and non-triggers) — summary:**

| Trigger | Path into `availability` | Re-probes on incremental session events? |
|---|---|---|
| First load of scope (document becomes available in `Booted`/`Ready` or Story `install`) | `after_stream` calls `availability::poll` which passes `doc_present: bool` / `Hydrated` event once (`BeforeFirstLoad` → `Started`); only `Never` rows enqueued, so Story-preseeded `Done(Unavailable)` rows are NOT overwritten | No |
| Reconnect (`Incoming::Reconnected`) | Existing adapter `on_reconnected` → `session_reconnected` (`sessions.rs:527`, already `registry_mut()` and bumping `scope_state.generation`) → set `availability` reconnect queue (via `availability` helper on `&mut ScopeState` inside the **same** borrow, zero extra slot bump) + `sessions` reload over `open` keys | Only on real reconnect |
| New folder registered/restored (`add`) | `add_folder_in` (after `changed == true` on `register`) calls `availability::on_row_added` → `Added { dir_key }` event | Single row probe; `AlreadyVisible` no-op add does not re-probe unless Q1 decides otherwise |
| Incremental `session.created`/`renamed`/`archived`/`deleted`/activity events | `session_event` — **never calls `availability`** | **Never** (REG-10 line 169: "事件增量刷新不再重复探测") |
| User fold/unfold or `session.renamed`/`moved` on a row | **No** re-probe (`Moved` updates session cache rows only; persisted workspace directory key never auto-follows per REG-10) | **No** |

**Persisted `expanded` vs `open` contract (critical for UI-02/03/04/ACT-05/REG-09):**
- `open = doc.expanded(key) && !is_unavailable(scope, key)` is the single predicate (implement once as `State::row_open(&self, scope, dir_key) -> bool` and `State::unavailable(&self, scope, dir_key) -> bool`).
- **`expanded` in the persisted document is NEVER cleared by a failed probe.** Unavailable only suppresses `open` (`aria-expanded=false`, chevron closed, content hidden, expand click no-op). When reconnect restores availability, persisted `expanded` is still `true` → row re-expands automatically.
- `set_expanded_in` (`actions.rs:164`) returns `false` without write when `expanded == true` and row `is_unavailable` (defense-in-depth behind view `on_press` guard), and skips `expanded_changed` when rejected. `set_expanded(key, false)` (collapse) is still allowed (and cleans own `expanded` key + resets waterline per fold rules — note unavailable row with `open == false` pressing header is a no-op per REG-10 "禁用展开", so collapse toggle is simply disabled for unavailable rows; explicit programmatic `set_expanded(key, false)` still cleans key safely).
- `flush_loads` (`sessions.rs`) builds `open_keys` instead of `expanded` set for lazy loading and stamp gating (UI-03 `requirement-v2.md:184`: "展开行时若尚无数据且目录可用，懒加载一次" — unavailable rows do **not** lazy-load or stay hot on session queries). Collapsed or unavailable cached `Loaded` rows keep cached data without polling (existing `SessionStore` cache retention by `visible_set` is fine).
- `has_expanded_rows` and `has_visible_time_rows` (`state.rs:687,701`) use `row_open` instead of `doc.expanded` → collapsed-or-unavailable sidebars don't hash `session_stamp` or `now_minute_ms` in `registry::stamp` (`workspace/registry.rs:81-82,106-110`).
- `nav_order` and `unread_uids` (`lib.rs`) iterate `open` rows (plus waterline slicing in `nav_order`).

#### 1D. Refactored `ScrollState` (`scroll.rs`) — explicit enum + `step`, 03-IN-03 late growth, byte-identical stored `scrollTop`

Rune `ScrollPos` (`rune-el/src/el/layout_watch.rs:56-65`) provides more than `offset`: it carries `max: [f32; 2]` (maximum scroll extent), `viewport: [f32; 2]`, and `source: ScrollSource`. `ScrollSource` variants (`layout_watch.rs:27-46`) are:
- `Direct`: "Direct user input: touch drag, wheel or trackpad scroll, wheel notch ease, scroll keys, middle-click autoscroll, selection edge-scroll, or scroll-bar drag" — **one variant covers user wheel, drag, scrollbar drag, and scroll keys**.
- `Momentum`: post-release coasting (trackpad/touch/flings — our machine never initiates flings because it uses `scroll_to_instant_f64`).
- `Programmatic`: `Tx::scroll_*` instant jumps/glides/reveals, stick/anchor compensation, caret follow.
- `None`: no scroll motion this frame (initial layout, resize, rebuilt handler).
- `EdgeReturn`: elastic rubber-band return (layout-driven).

And `on_scroll_offset` is invoked whenever **offset or extent (`max`) moved**, or element/handler is new (`rune-runtime/src/runtime/scroll/watch.rs:128-130` doc: "whose offset or extent moved, that is new, or whose handler/driver is"). So late content growth that increases `max` fires `on_scroll_offset` **even while `offset` stays `0`** — no polling needed to learn content grew!

This replaces all six `Cell` fields (`saved`, `observed`, `restore_pending`, `restore_issued`, `restore_armed`, `restore_ignore`) with pure machine state updated **only** in `step`:

```rust
use rune::ScrollSource; // re-exported at rune root (verified layout_watch.rs doc example)

pub(crate) const SCROLL_RESTORE_WAKE_KEY: rune::WakeKey = rune::WakeKey::new(0x7773_7372_3030_3031); // "wssr0001", unique (grep-verified)
const RESTORE_WINDOW_SECS: f64 = 2.0;  // bounded retry window (~2s) after restore becomes eligible
const RESTORE_RETRY_SECS: f64 = 0.12;  // retry cadence during window (also wakes to check growth)
const RESTORE_EPS: f64 = 0.5;          // f32 pixel rounding tolerance (never written back to stored scrollTop)

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ScrollPhase {
    /// Hydrated / scope mounted; waiting for view render notification before restoring (respects REG-09 mount order).
    WaitingRender { target: f64 },
    /// Restore armed/issued; retrying while content max < target or settling; bounded by `deadline` and `retries`.
    Restoring { target: f64, retries: u8, due: f64, deadline: f64, last_max_at_ask: f64 },
    /// Restore settled (landed on target or clamped at max after budget exhausted); non-user offsets never overwrite `saved`.
    Landed { offset: f64 },
    /// Steady state (or restore skipped because user already scrolled / target == 0).
    Idle,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ScrollState {
    pub(crate) phase: ScrollPhase,
    pub(crate) saved: f64,     // last persisted/known saved offset (synced into doc before non-scroll writes via sync_scroll)
    pub(crate) observed: f64,  // latest viewport offset reported by observer
    pub(crate) max: f64,       // latest max scroll extent reported by observer
}

/// Raw input queued from render/observer closures through `State.scroll_inbox` (`Rc<RefCell<Vec<(ServerScope, ScrollInput)>>>`)
/// — render and layout callbacks NEVER mutate `ScrollState` or call `registry_mut()`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ScrollInput {
    Rendered,
    Observed { offset: f64, max: f64, source: ScrollSource },
}

pub(crate) enum ScrollEvent {
    Rendered { now: f64 },
    Observed { now: f64, offset: f64, max: f64, source: ScrollSource },
    Tick { now: f64 },
    Reset { target: f64, observed: f64 }, // hydrate/scope-switch reset; `observed` carries 0 on fresh mount or live non-zero offset
    SetSaved { offset: f64 },            // from `actions::set_scroll_top` (explicit API/Story `s` key)
    Disabled,                            // leaving Registry mode
}

pub(crate) enum ScrollEffect {
    ScrollTo(f64),      // edge: tx.scroll_to_instant_f64(scroll_key(scope), 0.0, y) (instant jump — no spring, reduced-motion friendly)
    WakeAt(f64),        // edge: tx.wake_at_key(SCROLL_RESTORE_WAKE_KEY, due)
    CancelWake,         // edge: tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)
    Persist(f64),       // edge: apply to `phase` doc through hydration gate and write storage iff `persists()` (never when !persists)
}
```

**Transition rules of `scroll_step(state: &mut ScrollState, event: ScrollEvent) -> Vec<ScrollEffect>`:**

| Event | Condition on current `phase` / measurements | Next `phase` & `saved`/`observed` | Effects |
|---|---|---|---|
| `Reset { target, observed }` | any | `phase = WaitingRender { target }` (if `target <= 0.0` → `Idle` immediately with `saved = target`), `saved = target` sanitized (`>=0`, finite, else `0.0`), `observed = observed` sanitized | `[CancelWake]` if leaving `Restoring` (else `[]`; `[CancelWake]` unconditionally is also fine/idempotent) |
| `Disabled` | any | `phase = Idle`, `saved` unchanged (in-memory), `observed` kept | `[CancelWake]` if `Restoring`/`WaitingRender` had pending work |
| `Rendered { now }` | `WaitingRender { target }` and (`target <= 0.0` or `state.observed > RESTORE_EPS` — user already scrolled) | `phase = Idle` | if `observed > 0.0 && observed != saved` → `[Persist(observed)]` (`saved` updated to `observed`), else `[]` |
| `Rendered { now }` | `WaitingRender { target }`, `target > 0.0`, `state.observed <= RESTORE_EPS` | `phase = Restoring { target, retries: 1, due: now + RESTORE_RETRY_SECS, deadline: now + RESTORE_WINDOW_SECS, last_max_at_ask: state.max }` | `[ScrollTo(target), WakeAt(now + RESTORE_RETRY_SECS)]` — first ask immediate (instant jump), also recorded `last_max_at_ask = max` |
| `Rendered { .. }` | other phases (`Idle`/`Restoring`/`Landed`) | unchanged | `[]` (re-render of region does NOT re-arm restore — replaces `restore_armed` bool cleanly) |
| `Observed { now, offset, max, source }` | update `state.observed = offset`, `state.max = max` first (finite `>= 0` guard) | — | see branches below |
| ↳ `source` is `Direct` or `Momentum` | `Restoring` or `WaitingRender` or `Landed` or `Idle` | `phase = Idle`; if `offset != saved` set `saved = offset` | `Persist` (only if `offset != old saved`) + `CancelWake` if leaving `Restoring`/`WaitingRender`. **User scroll/drag/key always cancels retry and wins.** |
| ↳ non-user (`Programmatic`/`None`/`EdgeReturn`) | `Restoring { target, .. }` and `(offset - target).abs() <= RESTORE_EPS` | `phase = Idle` | `[CancelWake]`, **NO `Persist`** (`target == saved`, landed cleanly) |
| ↳ non-user | `Restoring { target, .. }` and not yet at target AND `max > last_max_at_ask + RESTORE_EPS` (content grew since last ask!) AND (`offset <= RESTORE_EPS` or `(offset - max).abs() <= RESTORE_EPS` — at top or clamped at previous max, not user-moved) | stay `Restoring` with updated `last_max_at_ask = max`, `retries += 1`, `due = now + RESTORE_RETRY_SECS` | `[ScrollTo(target), WakeAt(due)]` — **immediate retry on growth frame**, no wait for next timer! |
| ↳ non-user | `Restoring { .. }` otherwise (e.g. clamped settle frame at `max = 519.83` when `target = 99999`) | stay `Restoring` unchanged fields | `[]` — **this is the IN-03 fix without `restore_ignore` Option**: `Programmatic` clamp offset never emits `Persist`, so `99999` is never overwritten by `519.83` |
| ↳ non-user | `Landed { .. }` | update `Landed { offset }` (`saved` untouched) | `[]` — repeated clamp/layout settle frames never write storage |
| ↳ non-user | `Idle` | if `offset != saved` set `saved = offset` | `[Persist(offset)]` only when `offset != old saved` (no-write-when-unchanged preserved) |
| ↳ non-user | `WaitingRender { .. }` | measurements updated; if `offset > RESTORE_EPS` (and not our scroll — we haven't scrolled in `WaitingRender`) → `phase = Idle` without overwriting `saved`? Keep simple: stay `WaitingRender` until `Rendered` which then sees `observed > EPS` and skips restore | `[]` (mount/layout `0.0` noise ignored cleanly) |
| `Tick { now }` | `Restoring { target, retries, due, deadline, last_max_at_ask }` | — | see below |
| ↳ | `(offset - target).abs() <= RESTORE_EPS` | `Idle` | `[CancelWake]` (no `Persist`) |
| ↳ | `now + 1e-6 < due` or `now <= last_asked` guard via `due` check (`now < due` covers same-frame `pollCount=2` second tick because `due` was pushed past `now` on last step!) | unchanged | `[]` (idempotent on same-frame duplicate polls — key property: never mutate `due` unless emitting a new wake/ask) |
| ↳ | `now >= due` and `now < deadline` and `retries < MAX_RESTORE_RETRIES` (e.g. `MAX_RESTORE_RETRIES = 16`, window `2.0s` bounds it tighter anyway) | update `due = now + RESTORE_RETRY_SECS`, `retries += 1`, and if `max > last_max_at_ask + EPS` also update `last_max_at_ask = max` and emit `ScrollTo(target)` (if content still too short `max < target`, just re-arm timer to wait for growth) | `[ScrollTo(target)?, WakeAt(due)]` — only scrolls again when `max` grew or first retry |
| ↳ | `now >= due` and (`now >= deadline` or `retries >= MAX_RESTORE_RETRIES`) — budget exhausted, `max` still `< target` (oversize saved like `99999`) | `phase = Landed { offset: state.observed }`, `saved` **unchanged** (`99999` preserved byte-identically!) | `[CancelWake]`, **NO `Persist`** |

**Why this preserves both `§7` (`99999` clamp preservation) and `§8.3` (`420` late growth restore) observed in `03-REAL-HOST-GATE.md`:**
- `§8.3` case: saved `420`, at t=0 only 3 headers mounted (`max` ≈ small `< 420` or 0). Machine issues `ScrollTo(420)` once → viewport lands at clamped `0` (or small max) with `Programmatic`/`None` source → `Observed` does **not** persist `0` → `saved` in doc stays `420` byte-identical (never writes SQLite!). At t≈0.228s session rows mount and `max` grows above `420` → `on_scroll_offset` fires on extent change → `Observed` sees `max > last_max_at_ask` and `offset <= EPS` → emits `ScrollTo(420)` immediately → lands at `420` → `Observed` at `|offset - 420| <= 0.5` → `Idle` + `CancelWake` + zero `Persist`. Stored document remains `420` and `updated_at` untouched.
- `§7` case: saved `99999`, max caps at `519.83`. Initial `ScrollTo(99999)` clamps to `519.83` (`Programmatic` source) → `Observed` at `519.83` does not match `target` and does not `Persist`. Retry ticks see `max (519.83) < target (99999)` and `max` not growing → do not spam `ScrollTo`, just bounded `WakeAt` until `2.0s` deadline → transition `Landed { offset: 519.83 }` with `[CancelWake]` and **no `Persist`**. SQLite `scrollTop: 99999` and `updated_at` remain byte-identical (same protection as today's `restore_ignore`, now with zero `Cell` bools and no state-machine ambiguity). Later real user wheel/key/drag scroll (`Direct`) transitions `Landed -> Idle` and emits `Persist(user_offset)` if `!= 99999`.
- **`!persists()` (Story fixture) behavior parity:** current `drain_scroll` on `!persists` only updates `scroll.saved` and does **not** write `doc.scroll_top` or storage (`lib.rs:229-232`), while explicit `actions::set_scroll_top` DOES update in-memory `doc.scroll_top` (`actions.rs:39-50`). Preserve this: `ScrollEffect::Persist(y)` edge runner checks `host.persists()` — when `true`, applies `doc.set_scroll_top` + phase gate (`Ready` → write JSON via `storage_write_json`, `Booted`/`BootedDirty` → `BootedDirty` without storage write, `Waiting` → skip) inside one `registry_mut()` only when `doc.set_scroll_top(y)` returns `true`; when `false` (`!persists`), do nothing further (machine `saved` was already updated in `step`, `doc` untouched, `WORKSPACE_REGISTRY` version untouched!). `SetSaved` (from `actions::set_scroll_top`) explicitly updates doc through existing `apply_change` and syncs machine `saved` — Story `'s'` trigger output stays identical to Phase 3 gate table (`scrollTop: 17.0` in Lifecycle).
- **`sync_scroll()` on `ScopeState`:** keep `ScopeState::sync_scroll(&self)` working with `scroll: RefCell<ScrollState>`: read `let saved = self.scroll.borrow().saved;` (drop borrow) and `doc.set_scroll_top(saved)` — so `apply_change`, `register_in`, and `BootedDirty` promotion still fold the latest saved scroll offset into single atomic document writes without calling `registry_mut()` just to read `scroll`.
- **`scroll_inbox` on `State`:** replace `scroll_sink: Rc<RefCell<Option<(ServerScope, f64)>>>` with `scroll_inbox: Rc<RefCell<Vec<(ServerScope, ScrollInput)>>>` (bounded drain per frame — drain all into a local `Vec` or process up to e.g. 64 per frame, `drain(..)` to empty so Vec capacity reuses without unbounded growth). Add `pub(crate) fn push_scroll_input(&self, scope: ServerScope, input: ScrollInput)` on `State` (in `impl State` block inside `scroll.rs`) using `if let Ok(mut q) = self.scroll_inbox.try_borrow_mut() { q.push((scope, input)); }` — non-panicking inside render/observer callbacks.
  - `view::sidebar` pushes `ScrollInput::Rendered` instead of `s.registry().note_rendered(&scope)` (deleting `note_rendered` removes render-phase mutation of scroll cells AND `last_rendered` `RefCell` mutation during build — note `hydrate_scope` used `state.rendered(scope)` to preserve `observed` when re-hydrating an already-rendered scope; replace with `scroll.observed` value read from `ScopeState.scroll.borrow().observed` — the machine already knows latest observed offset, no `last_rendered` field needed at all! Delete `last_rendered` from `State` too).
  - `view`'s `on_scroll_offset` closure captures only `Rc` clones (`scroll_inbox` `Rc` and `scope` `ServerScope`) and pushes `ScrollInput::Observed { offset: f64::from(at.offset[1]), max: f64::from(at.max[1]), source: at.source }` — zero `Cell` writes in callback.
  - `scroll::drain(host, now, tx)` runs **once per `after_stream`** (not also in `INGEST_HYDRATE` `poll` — running it post-stream means `ScrollTo` issues on the same frame `flush_loads` loaded session rows, giving Rune the tallest content on first restore and letting `tx.scroll_to_instant_f64` apply in that frame's scroll pass). Drain `scroll_inbox` for `active_scope` (discard entries for non-active scopes so stale scope offsets never persist cross-scope — `REG-03`/`REG-11`), stamp each with `now` into `ScrollEvent`, step machine via `RefCell` borrow scoped per batch (collect effects into local `Vec`), drop borrow, then execute `ScrollTo`/`WakeAt`/`CancelWake` on `tx` and `Persist` through hydration write gate. Afterwards, if `Restoring` with future `due`, ensure wake is armed via `WakeAt` effects (already emitted on every transition that enters/updates `Restoring` due — and on non-event steady `after_stream` frames `scroll_step` returns `[]` because `Rendered` in `Restoring` returns `[]` and no repeated `Tick` needed — keyed wake at `due` already armed in Rune!). Verify: `wake_at_key` stays scheduled in Rune until it fires or is cancelled — it is NOT a one-frame-only request. Confirm from `wake.rs:152-156` ("Cancels any pending wake armed under `key`... Cancelling a key that was never armed or has already fired is a no-op") — armed wakes persist until they fire. So re-arming on every frame is unnecessary (and we never do per-frame `wake_at_key` calls on idle frames).
  - Scope switch: in `poll` scope-change branch, for each `ScopeState` (or previous scope) send `ScrollEvent::Disabled`/`Reset` via machine helper and call `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` once — a stale scope's pending scroll restore wake cannot fire into new scope. Hydration (`hydrate_scope` `Booted` and `BootedDirty`→`Ready`) emits `scroll` reset directly through `ScopeState` `scroll` machine (`Reset` event helper that returns/cancels wake — hydration runs in `poll` where `tx` is available so `tx.cancel_wake` can run directly if replacing a pending restore; pass `tx` into `hydrate_scope` or drain a pending wake-cancel flag through `scroll_inbox` — cleanest: `hydrate_scope` pushes `ScrollInput` or calls `scroll::reset_scope(scope_state, target, observed)` which sets machine phase `WaitingRender`/`Idle` and if it was `Restoring` pushes a `CancelWake` into a tiny `pending_wake_cancel` or `poll` simply calls `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` on any hydration transition that reset scroll (`changed` true and scope was previously non-Waiting) — simple and zero extra fields).

#### 1E. Maintenance State (`maintenance.rs` + `DialogState`) — explicit enum dialog + pure model ops

**Pure model methods on `WorkspaceRegistry` (`model.rs`, in-memory only, never touch storage):**

```rust
/// Orphan `expanded` keys: keys in `expanded` whose key is NOT the `directory_key` of any visible (`removed_at.is_none()`)
/// record. Covers: keys with no entry at all, empty/unregistrable keys that survive decode (`""`, relative keys normalized),
/// and leftover keys belonging only to already-removed records that ordinary `remove` refuses to touch (see Open Question Q3).
/// Returns sorted keys (`expanded` is a `BTreeMap` so iteration order is already sorted and deterministic).
pub fn orphan_expanded_keys(&self, platform: HostPlatform) -> Vec<String>;

/// Pure in-memory removal of exactly those orphan keys from `expanded`. Never touches `entries`, `removed_at`,
/// `scroll_top`, or non-orphan `expanded` keys. Returns number of keys removed (0 => complete no-op).
pub fn remove_orphan_expanded_keys(&mut self, platform: HostPlatform) -> usize {
    let live: std::collections::BTreeSet<String> = self.visible().into_iter()
        .map(|entry| directory_key(&entry.directory, platform))
        .filter(|k| !k.is_empty())
        .collect();
    let before = self.expanded.len();
    self.expanded.retain(|key, _| !key.is_empty() && live.contains(key));
    before - self.expanded.len()
}
```
Note `self.visible()` returns only `removed_at.is_none()` entries sorted; `directory_key` of every visible valid entry is non-empty (decode/register only accept `registrable` entries with non-empty `directory_key` — `model.rs:118-122` filters `key.is_empty()` on decode and `register` rejects non-registrable input via `registrable` which rejects empty/blank). The extra `!key.is_empty()` guard explicitly removes `""` orphan keys even on platform-`None` decode paths. `orphan_expanded_keys` simply returns `self.expanded.keys().filter(|k| k.is_empty() || !live.contains(*k)).cloned().collect()` — single predicate shared by count/plan/remove so UI preview count and applied count can never disagree.

**Ordinary `remove` stays byte-identical:** `model.rs:272-290` `remove` and `actions.rs` `remove`/`remove_in`/`remove_for` are **not edited at all**. Ordinary `remove` keeps setting `removedAt`, removing only the effectively removed visible record's own `key`, and full no-op (`false`, no timestamps, no key changes, no storage write) on repeated remove / unregistrable / no visible match even when orphan `expanded` keys exist.

**Dialog integration without bloating `actions.rs`:**
- `DialogState` (`state.rs`) adds one variant:
  ```rust
  MaintainExpanded {
      scope: ServerScope,
      generation: u64,
      return_focus: Option<String>,
  }
  ```
  (`orphan_count` is **not** stored in the variant — view computes current count live via `doc.orphan_expanded_keys(platform).len()` so confirm dialog count and confirm result reflect current document, and variant carries no redundant count that can go stale.)
- Put pure helper methods on `DialogState` (in `state.rs`, implemented in **Phase 7** before maintenance lands):
  - `pub(crate) fn scope(&self) -> Option<&ServerScope>` (`None` for `Closed`)
  - `pub(crate) fn scope_generation(&self) -> Option<(&ServerScope, u64)>`
  - `pub(crate) fn return_focus(&self) -> Option<String>` (`None` for `Closed`)
  - `pub(crate) fn overlay_id(&self) -> Option<&'static str>` (`Some(RENAME_OVERLAY_ID)` / `Some(REMOVE_OVERLAY_ID)` / `Some(MAINTAIN_OVERLAY_ID)`, `None` for `Closed`)
- Then in Phase 7 refactor `actions.rs` functions to use those helpers once:
  - `clear_dialog_state`: `if let Some(edit) = state.rename_edit_mut() { edit.focused = false; } state.dialog = DialogState::Closed;` (or keep `if let DialogState::Rename` — works for all variants untouched).
  - `close_dialog_without_focus(host)` (~8 lines instead of 14):
    read `overlay_id` via `host.registry().dialog.overlay_id()` → return if `None` → `clear_dialog_state(host)` → `host.on_overlay_closed(id)`. Automatically closes maintenance overlay on scope switch and mode disable (`lib.rs` `close_stale_dialog` uses `dialog.scope().is_some_and(|s| s != active_scope)` and `clear_disabled_state` calls `close_dialog_without_focus` whenever `dialog` is not `Closed` — both automatically cover `MaintainExpanded` with **zero later edits**).
  - `cancel_dialog(host, tx)` (~24 lines instead of 46): clones `dialog`, reads `overlay_id` (`None` → return), computes `target` via `scope_generation` + `is_current` guard + `return_focus()`, calls `clear_dialog_state` + `host.on_overlay_closed(overlay_id)`, then `tx.return_focus(target, tx.focus_visible())` if `target` is `Some` and `tx.focused() != Some(target)`. Preserves 03-REVIEW WR-03 fix (`return_focus` never handed to generic overlay stack; validated by `is_current` on all close paths). Covers all 3 variants.
- Maintenance public API and actions in `maintenance.rs` (no `actions.rs` additions):
  - `pub fn orphan_expanded_count(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> usize` — read-only pure doc query (returns 0 if `!registry_enabled` or no doc).
  - `pub fn clean_orphan_expanded(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64) -> usize`:
    1. Guard `is_current(host, scope, generation)` (`pub(crate)` in `actions.rs`) and `host.registry_enabled()`; else `0`.
    2. Compute current removed count and perform in-memory mutation + hydration write via `pub(crate) apply_change` (`actions.rs:184`) — `apply_change` returns `bool changed`, so capture `removed` in a `Cell<usize>`/`usize` out-param closure (`let mut removed = 0usize; let changed = apply_change(host, scope, |doc, platform| { removed = doc.remove_orphan_expanded_keys(platform); removed > 0 });`) — closure runs inside `apply_change` once; return if `changed { removed } else { 0 }`. Because `apply_change` uses our Phase 7 candidate-clone pattern (`change` runs on cloned doc before `registry_mut()`), `removed == 0` produces **zero `registry_mut()` call, zero slot bump, zero `to_json`, zero `storage_write_json`** and `scope_state` untouched.
    3. `apply_change` itself already enforces:
       - `host.registry_enabled()` guard,
       - hydration rejection when `persists() && doc not yet loaded` (though maintenance UI isn't reachable before doc exists; API still safely refuses & returns 0),
       - `phase` transitions `Booted -> BootedDirty`, `BootedDirty` keep, `Ready -> Ready + to_json`, `Waiting` no-op, and only writes `host.storage_write_json(STORAGE_NAMESPACE, &storage_key(scope), &value)` when `changed && persists()`!
       Note `apply_change` checks `persists()` for storage write, but does it update in-memory `phase` when `persists() == false`? Look at `actions.rs:204-224`: `change(doc, platform)` runs BEFORE `let write = if persists { ... } else { None }` — so `doc` IS mutated in memory in both `persists()` true and false cases (Story fixture updates in-memory doc and skips storage write!). Verify and preserve that exact behavior — Story `clean_orphan_expanded` sees in-memory doc cleaned while `persists() == false` and real storage untouched.
  - `open_maintenance_dialog(host, scope, generation, return_focus: Option<String>, _tx: &mut Tx)` — `is_current` guard → set `state.dialog = DialogState::MaintainExpanded { scope, generation, return_focus }` via `host.registry_mut()` (legitimate single version bump — opens modal overlay) → `host.on_overlay_opened(MAINTAIN_OVERLAY_ID, None)` (pass `None` per WR-03 pattern so overlay stack doesn't restore unvalidated focus).
  - `confirm_maintenance(host, tx)` — extract `(scope, generation, return_focus)` from `DialogState::MaintainExpanded` (else return) → if `!is_current` → `close_dialog_without_focus(host)` and return → `close_dialog_without_focus(host)` (closes overlay & clears dialog state without restoring focus yet, matching `confirm_remove` order at `actions.rs:599` so row/layout rebuild happens cleanly) → `let removed = clean_orphan_expanded(host, &scope, generation);` (returns `removed`, harmless if 0 because apply gate skips write) → restore focus to validated `return_focus` (`if is_current(...) && let Some(target) = return_focus && tx.focused() != Some(target.as_str()) { tx.return_focus(target, tx.focus_visible()); }`) — maintenance removes no visible rows so original footer trigger button stays mounted (footer maintenance button is **always rendered**, never unmounted when count hits 0!). If focus is currently already valid inside sidebar (e.g. pointer click kept focus) `tx.focused() != target` check avoids redundant focus calls; explicit `return_focus` is still deterministic for keyboard.

**Maintenance UI entry placement (inside feature-owned list area, zero official chrome edits):**
- In `view.rs`, below `add_folder_row` (or as a compact trailing secondary button beside `Add local folder` at the bottom footer column — recommend a **footer column** containing existing `add_folder_row` plus a slim low-emphasis maintenance row directly beneath it, `.mt(2.0)` or `0.0` within `ROW_GAP`):
  - Key `"registry-maintain-expanded"` (stable element key; not in `focus_order` so `End` still lands on last tree row — reachable by Tab like `add_folder_row`; explicitly note `add_folder_row` is also not in `focus_order` today).
  - `.role("button")`, `.label(t!("rune.registry.maintenance.action"))`, `.help(t!("rune.registry.maintenance.action"))`, `.focusable(true)`, `.press_on_return()`, `.w_full()`, `.h(ROW_H)` (28pt), `.pl(30.0)` (aligns under tree text with logical start inset, RTL-mirrored like other rows), `.focus_inset(p)` (2pt semantic ring), `.hover(p.hover)`, `.press(p.pressed)`, semantic `p.icon_faint`/`p.muted` icon+text, text `t!("rune.registry.maintenance.action")` (`UI_SMALL` or `UI` `p.muted`, `Direction::Auto`, `.truncate_fade()`).
  - Always rendered (even when count == 0) so `return_focus` target always stays mounted and Story/real-host UIA can always find `registry-maintain-expanded`. Confirm button inside dialog is disabled when `count == 0` (mirrors Rename Save disabled on empty title — clean, discoverable, zero accidental writes).
  - Optional `overlay` badge text with count on button? Not needed — keep button label clean and put count in dialog body via `plural!("rune.registry.maintenance.count", count)`. Avoid adding tooltips that duplicate label unless useful — `.help` with localized tooltip is consistent with other rows.
- Dialog view in `dialog.rs`:
  - `maintenance_view<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal, cx: &Cx<H>) -> Vec<El>` — identical shell to `remove_view`: early return `Vec::new()` if `!s.registry_enabled()` or `!matches!(s.registry().dialog, DialogState::MaintainExpanded { .. })`, `sized_modal("registry-maintain-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), card)` with `.above(REMOVE_OVERLAY_ID)` registration in adapter.
  - `maintenance_card<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> Option<El>` — returns the inner `col()` card (`.key("registry-maintain-dialog")`, `.role("dialog")`, `.label_static(title)`, `.described_by("registry-maintain-desc")`, `.radius(6.0)`, `.fill(p.layer1)`, `.elevate(p.overlay)`, `.clip_soft(0.0)`, `.modal_tx(true, ...)` calling `cancel_dialog`) so `maintenance_view` wraps `Some(card)` in `sized_modal` and Story `v11` renders `maintenance_card(s, p)` directly inside its inline preview frame (since Story `stage` does not render kernel overlays — verified `stories/mod.rs:397-399,434-436`). Padding literals stay `16.0`/`8.0`/`4.0` (well below `dialog-size.mjs` `>= 380` check — `dialog-size.mjs:13-18` regex only flags `.w/.h/.max_w/.max_h(>=380)` or matching `W/H/WIDTH/HEIGHT` consts or `win_w/win_h` subtraction literals in files containing `role("dialog")`).

#### 1F. `SessionFocusRestore` WR-04 Fix (`focus.rs`) — zero per-frame `registry_mut()`

Move existing `SessionFocusRestore` enum, `FocusFrame`, `SessionFocusEvent`, `WakeDirective`, `SessionFocusEffect`, `session_focus_step`, and pure helpers (`restored_target`, `next_check_at`, `passive_position`, etc.) unchanged into `focus.rs` (they are already a pure explicit machine with `started_at`/`last_asked_at`/`asks` inside `PendingRestore` variant only). Update `poll_transition` line `Some(key) if focus_in_sidebar && ...` stays `state.rs` logic (`key.starts_with("registry-row-")` is an element-key prefix for sidebar position class, NOT directory `:` splitting — unrelated to closed IN-03).

Remove `focus_clock: f64` and `focus_user_input: bool` from `ScopeState` (`state.rs:65-66`, `:87-88`) and all writes to them in `lib.rs` (`clear_disabled_state` `:345-346` and scope-change loop `:425-426` — scope-change loop still resets `focus_restore` to `Idle` if non-`Idle` and calls `tx.cancel_wake(SESSION_FOCUS_WAKE_KEY)` when any reset, inside scope-change branch which is already rare).

Rewrite `poll_focus_restore` and `row_focus_lost` in `focus.rs`:

```rust
// poll_focus_restore(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool
// 1. Read-only clone of current focus_restore via host.registry() (slots.get -> NO version bump):
//      let Some(current) = host.registry().scopes.get(&scope).map(|s| s.focus_restore.clone()) else { return false };
// 2. Build frame inputs from `now` (poll arg), `tx.focused()`, `tx.focus_within("workspace-registry")`, `tx.input_waiting()`,
//    read-only `rendered_session_owner` / `visible_directory_keys` (which use `host.registry()` `&State` + `sessions.borrow()` — drop Rc/Ref borrows before step/write).
// 3. let mut next = current.clone();
//    let effect = session_focus_step(&mut next, SessionFocusEvent::Poll { frame, tracked_present });
// 4. if next != current {
//        if let Some(scope_state) = host.registry_mut().scopes.get_mut(&scope) { scope_state.focus_restore = next; }
//    }  // <-- AT MOST ONE registry_mut(), and ONLY when state machine state actually changed!
// 5. return apply_focus_effect(tx, effect);

// row_focus_lost(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx, captured_scope: &ServerScope, dir_key: &str, row_elem_key: &str)
// - Same pattern, but `let now = tx.clock(); let user_input = tx.input_waiting();` read directly from `tx` at commit time!
//   `Tx::clock()` is public (`rune-el/src/el/tx.rs:505`) and documented as the exact logical clock that `wake_at_key` `due`
//   deadlines compare against (`wake.rs:76` doc: "logical clock reaches `due` (seconds on `Tx::clock`)") and `poll` `now`.
//   More accurate than cached `focus_clock` from a previous poll, with ZERO stored clock/input fields.
```

Also tighten `apply_focus_effect` return value (`row_view.rs:185-200` currently returns `true` even when `focus` is `None` and `wake` is `Keep`):
```rust
fn apply_focus_effect(tx: &mut Tx, effect: SessionFocusEffect) -> bool {
    let SessionFocusEffect::Transition { focus, wake } = effect else { return false };
    let mut acted = false;
    if let Some(target) = focus && tx.focused() != Some(target.as_str()) {
        tx.focus(target, tx.focus_visible());
        acted = true;
    }
    match wake {
        WakeDirective::Keep => {}
        WakeDirective::At(due) => { tx.wake_at_key(SESSION_FOCUS_WAKE_KEY, due); acted = true; }
        WakeDirective::Cancel => { tx.cancel_wake(SESSION_FOCUS_WAKE_KEY); acted = true; }
    }
    acted
}
```
Result for code audit: on an idle window frame where `focus_restore` is `Idle` and no session row is focused, `current` is `Idle`, `next` is `Idle`, `next != current` is `false` → **zero `registry_mut()` calls**, `effect` is `None` → `apply_focus_effect` returns `false` → `poll` returns `false` (`CURRENT_FRAME_CHANGED` not set by Registry poll). On `Tracking` steady frames (`focused_row` unchanged, row present): `session_focus_step` returns `(Tracking unchanged, SessionFocusEffect::None)` (`state.rs:327-330`) → `next == current` → zero `registry_mut()`. Slot version only bumps on genuine focus state transitions (`Idle→Tracking`, `Tracking→PendingRestore`, `Tracking→Idle`, `PendingRestore→Idle` — each at most once per real focus lifecycle, never per frame).

`SESSION_FOCUS_WAKE_KEY` moves to `focus.rs` as `pub(crate) const` (`pub` re-export from `lib.rs` or `pub use focus::SESSION_FOCUS_WAKE_KEY` not needed externally — update `lib.rs` references at old `:354,429` to `crate::focus::SESSION_FOCUS_WAKE_KEY`, and `state.rs` re-export `pub(crate) use crate::focus::SessionFocusRestore;` if `state.rs`/`lib.rs` want to keep path convenience).

### Pattern 2: Narrow Stamp / Memo Isolation and Non-Visual `RefCell` Discipline

**What:** `registry::stamp` (`apps/desktop/src/workspace/registry.rs:71-113`) hashes `slots.version(&WORKSPACE_REGISTRY)` (`:86`), and `view::sidebar` calls `s.registry()` (`slots.get`) many times inside `rune::region_with("sidebar-contents", ...)` (`sidebar.rs:351`), which subscribes the region to `WORKSPACE_REGISTRY` via `record_read` (`slots.rs:170`). Therefore **every** `host.registry_mut()` call invalidates the whole sidebar contents region, even if no rendered pixel changed. Conversely, mutating fields inside a `RefCell` reached via `host.registry()` (`&State`) never bumps slot version — which is why **only** visual/document state may be written via `registry_mut()` (or followed by an explicit touch), while non-visual machines use `RefCell` via `host.registry()`.

**Authoritative field-mutation policy for `State` / `ScopeState`:**

| State field (final layout) | Storage kind on `ScopeState`/`State` | Mutated via | Allowed to bump `WORKSPACE_REGISTRY` version? | Why / Trigger |
|---|---|---|---|---|
| `ScopeState.phase` (`Phase` doc `entries`/`title`/`order`/`expanded`/`scroll_top`, hydration stage) | plain field on `ScopeState` | `host.registry_mut()` — only inside `apply_change`/`register_in` after `change`/`register` on candidate doc returns `changed == true`, `hydrate_scope` on real hydration transition, or `drain_scroll` `Persist` when `set_scroll_top` returns `true` | **Yes, only on real document/hydration change** | Drives row set, titles, order, fold content (`view` reads `doc`), overlays |
| `ScopeState.waterlines: WaterlineState` | plain field on `ScopeState` | `host.registry_mut()` only when `waterline` pure step reports `Changed` (compute first via read-only `host.registry()` or local candidate `WaterlineState`, commit only on `Changed`) | **Yes, ONLY when waterline changes** | Rendered visible session count, Show more button presence, `focus_order`, `nav_order` depend on it. Satisfies "stamp invalidation ONLY when waterline changes" verbatim. `session_reconnected` clears it inside its existing `registry_mut()` borrow (0 extra bump) |
| `ScopeState.availability: RefCell<AvailabilityState>` | `RefCell` | `host.registry()` (`&State`) `.availability.borrow_mut()` for `Queued`/`Running`/timeout bookkeeping; after `step`, **only if `ViewChanged` emitted** call `host.registry_mut()` once (to bump slot version) and/or `tx.instant()` | **Only when settled `unavailable` visibility of a row actually flips** | `Queued`→`Running`, timeout retries, and `Done` transitions with unchanged `is_unavailable` never rebuild sidebar. `unavailable` flip changes `open`, badge, chevron, `aria-expanded` → bumps once |
| `ScopeState.add_open: RefCell<AddOpenState>` | `RefCell` | `host.registry()` `.add_open.borrow_mut()` (scoped short borrows, dropped before running effects) | **Never for `AddOpen` transitions** | Pure non-visual flow state — opening sessions/drafts changes official `route`/`tabs`/`composer` slots (already hashed by `stamp` and official regions), not Registry doc |
| `ScopeState.focus_restore: SessionFocusRestore` | plain field on `ScopeState` | clone → `session_focus_step` outside host borrow → `host.registry_mut()` write **iff `next != current`** | **Only on real focus-machine state transition** | WR-04 fix: 0 bumps on idle/tracking steady frames. (`Transition` effects like `tx.focus`/`wake` also apply regardless via `apply_focus_effect`) |
| `ScopeState.scroll: RefCell<ScrollState>` | `RefCell` | `host.registry()` `.scroll.borrow_mut()` inside `scroll::drain` only; `scroll` machine phase/`max`/`observed` updates never call `registry_mut()` | **Never for `scroll` machine state itself** (only `Persist` effect touches `phase` doc above when actual scroll offset changes) | Retry timers, `Rendered` events, non-user observer updates never rebuild sidebar. User scrolling emits `Persist` → `doc.set_scroll_top` changes (pre-existing behavior persists `scrollTop`); bounded to actual scroll offset changes, zero on stationary frames |
| `ScopeState.sessions: RefCell<SessionStore>` | `RefCell` (existing) | `host.registry()` `.sessions.borrow_mut()` inside `flush_loads`/`session_event` (use `&State` + `RefCell` where possible, then explicitly touch slot **once** only when cached rows actually changed) OR keep existing `registry_mut()` blocks that only run after `needs_work`/matched event — **must tighten `flush_loads` `needs_work` so it doesn't acquire `registry_mut()` on frames where no load/cancel/cleanup actually happens** | **Yes only when session rows actually load/change (`applied_keys` non-empty, `entries` pruned, `cancel_request` changes state, or `remove_from_rows` removes row)** | Rendered session rows/titles/status/age read from `SessionStore`. Note today `session_event` calls `registry_mut()` for matched events (`sessions.rs:414,441,473,504`) — those are real dirty/event signals that should refresh sidebar. For `flush_loads`, compute planned mutations first or track local `changed` and touch slot once at end only when `changed` true |
| `State.dialog` / `State.menu` / `State.drag` | plain fields on `State` | `host.registry_mut()` only when variant actually changes (`next != current` or explicit open/close) | **Yes on real transitions** | `with_is_open` overlay predicates and drag offsets read them; non-visual `pending_picks`/`picked`/`rects`/`scroll_inbox` are `RefCell`/`Rc<RefCell>` (already non-bumping) |
| `State.picked`, `pending_picks` (existing `RefCell` queue + plain Vec), `scroll_inbox`, `rects` | `Rc<RefCell<...>>` / `RefCell` / plain Vec via scoped borrows | `host.registry()` (`&State`) for `picked`/`rects`/`scroll_inbox` `RefCell`s; `pending_picks` via `registry_mut()` only when non-empty add/remove occurs (user pick open/cancel — rare) | `scroll_inbox`/`rects`/`picked` queue pushes **never** bump slot version | Replaces `scroll_sink` (`RefCell`) and removes `note_rendered` (`RefCell` `last_rendered` writes during render) |

**Additional stamp refinements (no broad `session_stamp`):**
- Keep `registry::stamp` structure exactly as `workspace/registry.rs:71-113` (hashes slot version + `PINS`/`SECTIONS` versions + `tabs`/`route`/`settings`/`source` + `drafts_restore_stamp` + scroller gutter + `now_minute_ms` when `has_visible_time_rows` + `session_stamp` only when `has_expanded_rows` which is now `row_open`-aware). No new unconditional session sources added → collapsed/all-unavailable sidebars still do **not** subscribe session sources or minute clock.
- `view::sidebar` `doc` clone at `view.rs:56-60` clones `WorkspaceRegistry` on each region build — region builds now happen only when stamp/slot version changes, not per frame. Keep as-is (don't refactor `view` signature away from `&H`).

### Pattern 3: REG-10 Non-Blocking Read-Only Probe Transport (Native, Remote, `wasm32`)

**What:** One uniform, object-safe host method on `WorkspaceRegistryHost`:
`fn probe_directory(&mut self, request: ProbeRequest, tx: &mut Tx);`

Adapter (`workspace/registry/probe.rs`) executes **one** read-only probe per `ProbeRequest` off the UI thread and delivers completion back to the UI thread via `App::deliverer()`.

**Exact verified transport: `opencode_kit::servers::fs::list_server_dir(&client, None, &request.dir_key_or_directory, true)`**

Why this exact function and parameters (verified end-to-end in client and server code):

1. **Read-only and does not switch locations:** `GET /api/fs/list` protocol description (`packages/protocol/src/groups/fs.ts:63-64`): *"List direct children using an absolute path or a path relative to the requested location, including parents and siblings outside its directory... listing does not switch locations."* Core implementation (`packages/core/src/filesystem.ts:197-202`) runs only `environment.files.list(directory)` where `directory = envPath.resolve(location.directory, input.path ?? ".")` — comment at `:199`: `"Navigation can leave the cwd without activating another Location."` Unlike `read`, `list` has **no `FSUtil.contains` root-confinement rejection** (`filesystem.ts:179-180` is in `read`, not `list`) → an absolute workspace path outside the server's default cwd lists fine.
2. **Pass `location = None`, never `Some(row_dir)` per row:** `list_server_dir(server, None, path, fresh)` builds query with only `path` (`fs.rs:121` — `location.map(...)` is `None` so `location%5Bdirectory%5D` is omitted; `location.ts:13` says omitting uses server's default location). Passing `location[directory]=row_dir` per row would resolve/boot a distinct server `Location` for every workspace row — the exact trap `remote_picker` avoids (`features/projects/src/remote_picker/mod.rs:431-434` warns to vary only `path` so browsing never boots a new Location per directory). Passing `location = None` uses the server's existing default location context and supplies the absolute `path`.
3. **Exact error taxonomy from server handler:**
   - `filesystem.ts:101` doc on `list`: *"Fails with `NotFoundError` when the path is missing or is not a directory."* `mapMissing` maps `Environment.NotFound` AND `Environment.WrongKind` to `FileSystem.NotFoundError` (`filesystem.ts:118-119`), and NUL byte also maps to `NotFoundError` (`:177`).
   - Server handler (`packages/server/src/handlers/fs.ts:38-46`) maps `"FileSystem.NotFoundError"` → HTTP **404 `FileNotFoundError`** (`message: "Directory not found: ..."`). It maps `"FileSystem.UnavailableError"` (location environment cannot serve fs) → `ServiceUnavailableError` (503).
   - Client `fs.rs` `finish_list_server`/`list_server_inner` streams bytes via `wire::parse_listing_bytes` (no `serde_json::Value` DOM) and returns `Result<Listing, RequestError>` (`RequestError` at `opencode-kit/src/servers/probe.rs:402-413`: `Status(u16)`, `Timeout`, `Transport`, `Intercepted`, `Body`).
   - **Mapping rule in adapter:**
     - `Ok(_listing)` → `ProbeOutcome::Available` — **even when `_listing.entries.is_empty()`** (empty existing directory is available; never infer availability from session count or entry count, matching old `needsAvailabilityProbe` principle).
     - `Err(RequestError::Status(404))` → `ProbeOutcome::Missing` — `/api/fs/list`'s declared 404 error is `FileNotFoundError` for missing path or non-directory (`fs.ts:56`, `handlers/fs.ts:40-43`). Treating `Status(404)` as missing is exact for OpenCode servers.
     - `Err(_)` (all other `RequestError`: `Timeout`, `Transport`, `Status(401|403|503|...)`, `Intercepted`, `Body`) → `ProbeOutcome::Inconclusive` — server offline/unauthorized/unavailable/proxy or timeout does **not** prove folder missing (X-05). Row keeps last availability (`last`).
4. **`fresh = true` bypasses negative-404 cache (critical!):** `opencode-kit/src/servers/fs/cache.rs` caches `FileNotFoundError` misses for **120 s** and `LocationNotFoundError` for **300 s** (`cache.rs:26-27`). `list_entries` (`fs.rs:345`) hardcodes `fresh = false` (`cache::acquire(..., false, ...)` at `fs.rs:204`) — using `list_entries` or `list_directory` would return cached 404s up to 2–5 minutes after a folder is restored! `list_server_dir(server, None, path, true)` passes `fresh = true` → `cache::acquire` `bypass_cache = true` branch (`cache.rs:493-495` native, `:528-531` wasm32) skips the cached miss lookup immediately. Successful listings also call `clear_on_ok` (`cache.rs:383-385`) clearing overlapping cached misses.
5. **Runs off UI thread on native AND without blocking browser thread on `wasm32`:**
   - `list_server_dir` (`fs.rs:274-281`) is `pub async fn`, outlined through `list_server_inner` `BoxFuture` (`fs.rs:283-305`) so `Server` HTTP future code is not duplicated in callers. On **native**, `get_json_within_with` calls `fetch_json_body_sync` (`client/http.rs:513,483`) synchronously inside the future — therefore **must** run on a background worker via `opencode_kit::async_task::spawn_boxed_background(name, fut)` (`async_task.rs:203` → `rune_core::task::spawn_background`), never `block_on` on UI thread and never plain UI `App::job_async` if target server differs from `Source::Live` server.
   - On **`wasm32`**, `get_json_within_with` calls `fetch_json_body_boxed` (`http.rs:514,487`) → browser `fetch` `call_async` (`http.rs:276-286`), and `spawn_boxed_background` (`async_task.rs:211`) runs on `wasm_bindgen_futures::spawn_local` → non-blocking microtask execution, zero `std::fs` or `std::time::Instant` (uses `rune_core::time` internally in `fs` — `web-clock.ts` clean).
   - `Server` is `Send + 'static` on native (cloned `Arc` handles inside `client.rs`) and `BoxFuture<'static, ()>` is `+ Send` on native / non-`Send` on `wasm32` (`async_task.rs:25-30`). Our spawned future captures only `Server` (Send), `String` path, and `deliver` (`impl Fn(Apply) + Send + 'static`) — satisfies both native `+ Send` and `wasm32` bounds with **no `Rc` crossing threads**.
   - `spawn_boxed_background` returns `std::io::Result<()>`: handle `Err(_)` by delivering `Inconclusive` via `app.later(...)` so feature `Running` slot never leaks on pool spawn failure.

**Why uniform `/api/fs/list` for local native too (instead of client `std::fs::read_dir`):**
- Server-side `file.list` is what old branch used for **all** rows (`sessions.ts` `probeAvailability` → `ctx.sdk.api.file.list`), and it checks the **same filesystem that `session.directory` and `open_draft_in` will use** for that `ServerKey`. Client-side `std::fs` on a local-loopback server can disagree for WSL/SSH-tunnel loopback mounts, sandboxed server processes, or path namespaces, and a dead network drive `std::fs` stat would block a client worker (whereas server-side HTTP probe is isolated and timed out). Uniform `list_server_dir` also means **one** transport code path for native local, native remote, and `wasm32` (no `#[cfg]` fork in probe logic, ~155 lines adapter helper total).
- If discuss-phase explicitly requires native local `std::fs` for speed: it must live in adapter `probe.rs` behind `#[cfg(not(target_arch = "wasm32"))]` and `client.is_local()` (`client.rs:421`), executed **inside** `spawn_boxed_background` worker thread with `std::fs::read_dir(&dir)` (one lazy `.into_iter().next()` at most — never full iteration of huge dirs), mapping `ErrorKind::NotFound` → `Missing`, `Ok` → `Available`, other `Err` → `Inconclusive`. Default recommendation remains uniform server `/api/fs/list`.

**How completion reaches UI thread without stalling or extra wakes (verified `jobs.rs` mechanics):**
- `App::deliverer()` (`workspace/lifecycle/jobs.rs:427-442`) clones `self.jobs.window_tx`, `window_has_mail`, and `(*self.waker).clone()` into a `Fn(Apply) + Send + 'static`. When worker calls `deliver(apply)`:
  1. Sends `QueuedJob` to `window_tx` (sets `window_has_mail` `SeqCst`).
  2. Calls `w()` (`waker`) → wakes window runtime even if idle/covered.
  3. Window's `jobs.poll` runs at stage **`INGEST_PAGES`** (`kernel.rs:514`, verified) and `drain_window_jobs` (`jobs.rs:577-608`) executes `apply(self, tx)` on the UI thread. Because `window_*` lives on `Jobs` (not `ServerJobs`), `swap_server` on server checkout switches (`jobs.rs:262-264`) **never drops or strands** these window deliveries — so scope guard in `complete_probe` is mandatory and sufficient.
  4. Inside `apply(s: &mut App, tx: &mut Tx)` (`Apply` type = `Box<dyn FnOnce(&mut App, &mut Tx) + Send>` at `jobs.rs:69`), call `opencode_feature_workspace_registry::availability::complete_probe(s, completion, tx)` (coerces `s` to `&mut dyn WorkspaceRegistryHost`).
  5. `complete_probe` guards in order:
     a. `if !host.registry_enabled() { return false; }` (mode off → discard immediately, zero reads/writes).
     b. `if host.active_scope() != completion.request.scope { return false; }` (old scope completion arriving after server switch → discard).
     c. Look up `scope_state` in `host.registry().scopes` (must exist and have document) and run `availability_step` `Event::Completed` on scoped `availability.borrow_mut()`; step's per-row `RowProbe::Running.attempt` equality check discards stale/reconnect/superseded `attempt`s and already-cancelled probes (absent from map or no longer `Running` → no-op).
     d. Drop `borrow_mut`; only if `AvailabilityEffect::ViewChanged` was emitted → `let _ = host.registry_mut();` (single tracked version bump) + `tx.instant()` (immediate non-animated commit).
  6. Timing: `complete_probe` runs inside `jobs.poll` at **`INGEST_PAGES`**, which is **before `DERIVE_TIMELINE` `workspace_registry.after_stream`** in the **same frame**. So a completion delivered into that frame's `jobs.poll` already updated availability before `after_stream` runs `flush_loads`/`waterline`/`add_open`/`view` — **same-frame application, zero extra frame of latency, zero extra wake needed** (`deliverer`'s `w()` already woke the window for `jobs.poll`, and `after_stream` runs later in that same tick!). Even if a window job runs during a non-scheduler path, `drain_window_jobs` sets `changed |= !job_live` when callback doesn't call `tx.live_only()`, so window update is guaranteed.
- **No global cache/transport side effects:** never call `opencode_kit::servers::fs::invalidate_server` / `invalidate_dir` (would evict official folder picker cache entries — cross-feature interference) and never call `Server::invalidate_inflight_gets` (`client/http.rs:247` — affects official single-flight GETs). Logical cancellation via machine state + `attempt` guard is completely isolated to our feature.

**Fixture (`Story` / `--fixture`) probe behavior in adapter (`!app.is_live()` or `!app.persists()`):**
- Never spawn threads and never touch `std::fs` or HTTP in fixture mode.
- In `probe::start`, if `!app.is_live()`: deliver `ProbeOutcome::Inconclusive` deterministically via `app.later(Box::new(move |s: &mut App, tx: &mut Tx| { ... complete_probe ... }))` (`App::later` at `jobs.rs:415` enqueues on `window_tx` and wakes `waker`; Story `--settle` runs ticks and drains window jobs deterministically).
- Because `Inconclusive` resolves `RowProbe` to `Done(last)`, and `BeforeFirstLoad` auto-enqueue only enqueues `Never` rows, Story-preseeded `Done(Unavailable)` rows **stay unavailable forever** in Story while unprobed rows settle `Done(Available)` through the **real** probe state machine. Pure `availability_step` trace tables in Story additionally simulate `Missing`, `Available`, `Inconclusive`, stale `attempt`, and reconnect completions synchronously with explicit values for exact boundary evidence.

### Pattern 4: Two-Stage Tick Scheduling Around `INGEST_STREAM` (G-04-4 Lesson Applied Systematically)

**Verified tick facts:**
- Stages run in declared order `Phase::Ingest`: `INGEST_HYDRATE` → `INGEST_SERVERS` → `INGEST_LOCAL` → `INGEST_DISPATCH` → `INGEST_SESSION_PRE` → `INGEST_PAGES` → `INGEST_STREAM`; then `Phase::Derive`: `DERIVE_TIMELINE` → `DERIVE_SEARCH` → `DERIVE_COMPOSER`; then `Phase::React`, then `Phase::Persist` (`apps/desktop/src/tick.rs:64-70`).
- `jobs.poll` runs at `INGEST_PAGES` (`kernel.rs:514-520`) → drains `App::deliverer`/`App::later` callbacks on UI thread **before** `INGEST_STREAM`.
- `tick.stream` runs at `INGEST_STREAM` (`kernel.rs:522-529`) → `poll_stream` → `incoming` drain → `react_live` → `react_with` → `crate::registry::on_session_event` (`react.rs:346`) and `Incoming::Reconnected` → `message` → `crate::registry::on_reconnected` (`incoming.rs:215`). `on_session_event` mutates `SessionStore` `dirty`/`row_index`/`tombstones` synchronously during `INGEST_STREAM`.
- Session mutations from SSE also update `App.sessions` via `write_session_meta_at`/`self.sessions[idx]` (`events/mod.rs:392-409`), bumping `Tracked::version(&s.sessions)`. Stream drain is budget-sliced (`incoming/batch.rs` `800 µs` slice machine) so bursts can span multiple frames.
- All scheduler stages complete inside `tick::poll` **before** view build/commit (`tick.rs:637-687`), so any state written by either stage is rendered in the same frame's view.
- `LifecycleScheduler::schedule` system entries get `system_skip_flags(name)` from `features/tick-cadence/src/skip_flags.rs:146-213`, whose fallback is `_ => 0` (`:212`). `should_skip_system` returns `false` when `flags & mask == 0` (`skip_flags.rs:107-111`) → any unlisted system name (`workspace_registry.poll` today, and `workspace_registry.after_stream`) is **never skipped** by `skip_mask` on Quiet/Drag frames.
- Fast-exit check `take_skip_plan` (`tick.rs:302-309`) ANDs `is_fast_exit_covered_system(name, f)` across all systems; `workspace_registry.poll` is **already** unflagged and absent from `FAST_EXIT_KNOWN_UNFLAGGED` (`skip_flags.rs:58-75`) → `fast_exit_ok` is **already `false`** today. Adding `workspace_registry.after_stream` (also unflagged) leaves `fast_exit_ok` `false` (no change) and never fails startup validation (it is a precomputed bool, not a `KernelBuilder` panic). Do **not** edit `features/tick-cadence` skip tables.

**Recommended registration in `RegistryFeature::register` (`apps/desktop/src/workspace/registry.rs`):**

| Scheduled system name | Stage & ordering edges | Responsibility (exact order inside function) |
|---|---|---|
| `"workspace_registry.poll"` (existing name) | `crate::tick::stage::INGEST_HYDRATE` (keep existing schedule entry unchanged — pre-stream hygiene & hydration before new-scope SSE events) | 1. `if !host.registry_enabled()`: if `!state.mode_enabled` return `false` (mode-off steady fast path — one in-memory bool read via `slots.get`, **zero `registry_mut`**, **zero storage read/write**); else run `clear_disabled_state` (dialog close without focus, owned menu dismiss, drag reset, `pending_picks`/`picked`/`scroll_inbox` clear, `focus_restore`→`Idle` + `SESSION_FOCUS_WAKE_KEY` cancel, `add_open` `Disposed` + `ADD_OPEN_WAKE_KEY` cancel, `availability` `Reset` + clear in-flight, `scroll` `Disabled` + `SCROLL_RESTORE_WAKE_KEY` cancel, `sessions` `store.clear()`), set `mode_enabled = false`, return `changed`. 2. If `!state.mode_enabled` → set true via one `registry_mut()`. 3. `close_stale_dialog` (`dialog.scope() != active_scope`, via `DialogState::scope()` helper). 4. Scope-change block (`last_scope != active_scope`): `bump_generation` on previous scope, clear previous scope `sessions`, reset `drag`, dismiss owned menu, `prune_pending_picks`, clear `scroll_inbox` entries for non-active scope, reset all scopes' `focus_restore` to `Idle` and cancel `SESSION_FOCUS_WAKE_KEY` once, dispose non-`Idle` `add_open` and cancel `ADD_OPEN_WAKE_KEY` once, `availability` `Cancel` on previous scope, reset active scope `scroll` via `scroll` `Disabled` + `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` once, set `last_scope`, `changed = true`. 5. `hydrate_scope` (storage reads/writes **only** inside `persists()` branches as today — verify `lib.rs:65-75` non-persist path touches no storage: confirmed lines 65-75 only read/insert in-memory `scopes`). Push scroll reset through `scroll` machine (`Reset` event with `saved` and observed preserved logic). 6. `drain_picked` (folder picker completions → `pending_picks` callback → `apply_picked_directory` → single-write register+expand, availability `Added` probe, UI-06 `AddOpen` `Registered` + `ArmWake` on `tx`). 7. Flush `DragState::Dropped` (`drag_step` `Flush` → `Idle` via one `registry_mut()` only if currently `Dropped`). 8. `focus::poll_focus_restore(host, now, tx)` (keep at its 04-02-verified `INGEST_HYDRATE` stage — now stamp-neutral thanks to WR-04). |
| `"workspace_registry.after_stream"` (**new name**) | `crate::tick::stage::DERIVE_TIMELINE`, chained `.after_all(&["tick.stream", "jobs.poll"])` (both are in earlier `Ingest` stages → valid `after` targets, `KernelBuilder` cross-stage rule satisfied per `ARCHITECTURE.md:186`, acyclic because neither references `workspace_registry.*`) | Runs **once per poll tick** after SSE drain and job completions: 1. Early `if !host.registry_enabled() { return false; }`. 2. `availability::poll(host, now, tx)` (dispatch queued probes up to 4 in-flight, process logical timeouts; `complete_probe` completions from `jobs.poll` already applied earlier this frame). 3. `sessions::flush_loads(host)` (loads/refreshes `open` = expanded & available rows after same-frame SSE `session_event` dirties/deletions/renames and reconnect reload — sees tombstones recorded earlier this same frame). 4. `sync_spelling` (now after `flush_loads` so `loaded_directories` is fresh rather than one frame stale — `pub(crate)` helper called directly). 5. `waterline::poll_lifts(host)` (batched single `registry_mut` only if ≥1 row's waterline rises). 6. `add_open::poll(host, now, tx)` (checks `RowLoad::Loaded` right after `flush_loads`, steps `Tick { now }` for 10s timeout, runs edge open/focus effects outside `step` and feeds `Opened`/`OpenFailed`). 7. `scroll::drain(host, now, tx)` (drains `scroll_inbox` + `Tick` retry events; issues `scroll_to_instant_f64`, keyed wakes, cancellation, and gated `Persist` writes). Return OR of real `changed` results. |

**Why moving `flush_loads` (and session/tile derivation helpers) to `after_stream` while keeping `poll_focus_restore` at `INGEST_HYDRATE` is the lowest-risk split:**
- At `INGEST_HYDRATE`, `flush_loads` ran before `INGEST_STREAM` marked dirty rows, so SSE-triggered refreshes and `session_reconnected` `ReloadState::Pending` (`incoming.rs:215` inside stream handling) waited an extra frame (and an extra wake on covered windows). Running `flush_loads` after `INGEST_STREAM` applies same-frame dirties, tombstones, and reconnect flags in one pass before view build, and also ensures `scroll::drain` restores scroll after newly loaded session rows are present in the model (taller content on first restore — helps 03-IN-03).
- For G-04-4, 04-02's real-host-verified `af4baad807` placement had `poll_focus_restore` at `INGEST_HYDRATE` **plus** commit-time `.on_focus_change(false)` → `row_focus_lost` plus 1.5s keyed wakes. Once WR-04 makes `poll_focus_restore` touch `registry_mut()` only on real transitions, running it at `INGEST_HYDRATE` causes **zero** per-frame stamp bumps, so there is **no reason to move its stage** and risk a focus-timing regression. Keep `poll_focus_restore` as the last item of `INGEST_HYDRATE` `poll` (called via `focus::poll_focus_restore`), keep `.on_focus_change` on session rows unchanged, and keep deadlines on `now: f64` (`poll` argument) and `tx.clock()` (commit callback) — both in the same logical clock domain as `wake_at_key` (`wake.rs:76`). On frames where `INGEST_STREAM` removes a row after `INGEST_HYDRATE`, `row_focus_lost` catches the unmount at commit and subsequent keyed wakes re-verify `tracked_present` (now including rows refreshed by `after_stream`'s `flush_loads`).
- `tabs.navigation` at `INGEST_HYDRATE` (`shell/tabs/navigation.rs:567`) reads `crate::registry::nav_order` — it already ran before `workspace_registry.poll` (`"tabs.navigation" < "workspace_registry.poll"` lexicographically within `INGEST_HYDRATE`). Keeping `nav_order` read-only (`&State` reading already-loaded `SessionStore` + waterlines) means `tabs.navigation` continues to work on settled cache rows and updates on next frame if a row just loaded — no new cross-stage cycle (`tabs.navigation` must NOT add an `.after` edge from `workspace_registry.after_stream` since that would point from an earlier stage to a later stage and panic `KernelBuilder::build()` — **explicitly warn planner: never add `.after("workspace_registry.after_stream")` to any `INGEST_*` system**).
- `prepare(host, now: f64)` (`lib.rs`) changes signature from `prepare(host)` calling `poll(host, 0.0, &mut Tx::default())` (verified sole caller is adapter `sync` at `workspace/registry.rs:48`): adapter `sync` becomes `let now = s.clock(); let _ = opencode_feature_workspace_registry::prepare(s, now);` (two statements avoid two-phase borrow error on `s` in `prepare(s, s.clock())`). Passing real `s.clock()` instead of `0.0` prevents `Tick` timers in `poll` from ever seeing backwards `now = 0.0` (`now` in `prepare` only affects `INGEST_HYDRATE` `poll` items; `after_stream` timers aren't run by `prepare`).
- **Keyed wake mechanics (verified `rune-el/src/el/tx/wake.rs`):**
  - `tx.wake_at_key(key, due)` arms an absolute logical deadline (seconds on `Tx::clock`, same domain as scheduler `poll` `now` — `tick.rs:621` `*s.clock = now` confirms `poll` `now` is the runtime clock). Same `key` + different `due` replaces old deadline in place (`:81-82`); same `key` + same `due` is a no-op with no re-sort (`:79-80`); `due <= 0` wakes next frame; non-finite `due` cancels (`:86-87,98`).
  - `tx.cancel_wake(key)` cancels pending wake under that key; cancelling unarmed/fired key is a no-op; last op for `key` in the same turn wins (`:152-160`).
  - Per-window static `WakeKey` constants (each window has its own runtime wake table and own `State` in `StateSlots`) — no per-attempt `AtomicU64` allocation needed (unlike multi-machine `LocationMissing` which needs per-instance keys for multiple concurrent sync machines). Within one window sidebar there is at most **one** `AddOpen` flow (per-scope stored, only active scope stepped in `after_stream`) and **one** active-scope scroll restore (`scroll::drain` processes only `active_scope` — ignore/clear non-active scope scroll events). Single `WakeKey` per machine per window is sufficient and deterministic.
  - **No per-frame wakes:** `ArmWake`/`WakeAt` effects are emitted **only on transitions into a timed state or due retry ticks**, never on steady `Idle`/`Done` frames. Timeout effect lists always pair with `CancelWake` so firing wake isn't re-armed after completion/failure/landing/cancel. On scope switch and mode disable we call `cancel_wake` for all three feature keys that are active (`SESSION_FOCUS_WAKE_KEY`, `ADD_OPEN_WAKE_KEY`, `SCROLL_RESTORE_WAKE_KEY`).

### Pattern 5: Rune A11y, Cursor, Modal Overlay, i18n, and Default-Off Isolation Rules (Source-Verified)

#### 5A. Why you must NOT put `.disabled(true)` or `.aria_disabled(true)` on the unavailable workspace row header

Verified in pinned Rune `591bc51`:
- Both `El::disabled(true)` (`properties.rs:460-479`) and `El::aria_disabled(true)` (`properties.rs:103-105` via macro setter `a11y.disabled`) set the **same** `node.a11y.disabled` field.
- `node_disabled(i)` checks `focus::ancestor_indices(&self.tree, Some(i)).any(|k| self.tree.node(k).a11y.disabled)` (`rune-runtime/src/runtime/input/secondary.rs:75-80`).
- `node_disabled` blocks:
  - **right-click / `on_secondary_press` context menus**: `secondary_target_for` explicitly skips any node where `self.node_disabled(index)` (`secondary.rs:132`), walking ancestors — if the **header itself** is disabled, its `on_secondary_press` is skipped and no ancestor owns the workspace menu → context menu breaks.
  - **drag sort (`on_drag` / pointer drag start)**: `input/app_drag/pointer.rs:53` filters `!self.node_disabled(i)` → drag breaks.
  - **press dispatch**: `input/action/dispatch.rs:108,200` filters `!self.node_disabled(i)`.
  - Also `aria_disabled_pressable(true)` "suppress[es] hover/press visual feedback, drags, and secondary/double/middle presses" (`properties.rs:106-112`) — still breaks drag and secondary press!
  - And `.disabled(true)` additionally removes keyboard focus (`focus.enabled = false`, `opt_out = true` at `properties.rs:470-476`).

Therefore, to satisfy REG-10 ("禁用展开，但保留菜单和拖拽，可重命名或移除"), UI-02, UI-04, and UI-07 simultaneously:
- **Workspace header outer `row()` (`view.rs:294`) — NO `.disabled(...)` and NO `.aria_disabled(...)` and NO `aria_disabled_pressable`:**
  - Keep `.role("button")`, `.focusable(true)`, `.press_on_return()`, `.focus_inset(p)` (visible 2pt focus ring), `.on_secondary_press(...)` (unchanged → right-click and Shift+F10 menu keep working; UAT verified both at `03-REAL-HOST-GATE` §5 and `03-REVIEW`/`03-REAL-HOST-GATE` §8.4), `.on_drag(...)` (unchanged → drag sort works), `.on_layout_tx(...)` (rects for drag unchanged).
  - `.expanded(open)` where `open = expanded && !unavailable` — drives `aria-expanded` to `false` when unavailable (`UI-04`: "`open = expanded && !unavailable` 唯一驱动 `aria-expanded`、chevron 朝向与内容显隐"). Note `.expanded(bool)` is an existing working method on `El` (`view.rs:298` uses it today).
  - Chevron icon rotation `.icon_rotation(if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 }).mirror_in_rtl()` uses `open` (not persisted `expanded`) so chevron visually points closed when unavailable (`view.rs:349` currently uses `expanded` — change to `open`!).
  - `on_press` guard first line: `if unavailable { return; }` (before `take_drag_press` or after — return immediately without calling `set_expanded_for` or writing anything). Since `on_press` is suppressed by our own guard and `set_expanded_in` also guards unavailable, click, Enter, and Space on header are all expand-no-ops while right-click/Shift+F10/drag remain live.
  - Visible unavailable indicator (non-color-only, `X-02`/`UI-08`):
    - Folder icon replaced or accompanied by warning marker: use existing verified icon constant `ic::CIRCLE_EXCLAMATION` (`status.rs:80` proves it exists in `rune_theme_opencode::icons`) at `14.0` with `.color(p.warning)` and `.a11y_hidden()` (status icon decorative because accessible text carries reason) alongside folder or in place of chevron's neighbor — simplest: keep chevron (closed) + folder icon tinted `p.icon_faint` (or normal `p.icon_muted`) + append warning icon `CIRCLE_EXCLAMATION` or show compact localized text badge:
      Render a compact text badge `<text>` with `.font(UI_SMALL)` (11pt, matching relative-time meta font), `.color(p.warning)` (semantic warning token, also check contrast — `p.warning` on `p.bg_base` used for `Approval`/`Input` icons in `status.rs`; for text badge legibility in high contrast use `p.text` or `p.warning` — `p.warning` token is semantic; verify light/dark/forced contrast in human-attended matrix), text `t!("rune.registry.unavailable")` = `"Folder unavailable"` / `"目录不可用"`, `.shrink()` and `.max_w(...)` avoided (no fixed widths) — put badge **before** title with `.shrink()` or **after** title? UI-02 says long title must not squeeze trailing action/status buttons and narrow 136pt min width must not overflow. Safest layout at 136pt: put warning icon (fixed 14pt) next to folder icon and put `"Folder unavailable"` text **as trailing compact meta label** between title (`grow(1.0).shrink().min_w(0.0)`) and action buttons with `.shrink()` disabled? To prevent title being crushed to zero by a long badge at 136pt, give badge `.shrink()` and `.min_w(0.0)` and title `.grow(1.0).shrink().min_w(0.0)` — both can shrink, or simpler and guaranteed clean at 136pt: **show warning icon `CIRCLE_EXCLAMATION` (`p.warning`) + tooltip `.help` + accessible description with `"Folder unavailable"` always, and show the visible text `"Folder unavailable"` badge only when sidebar width permits?** Don't branch on width in JS-style media queries inside Rune rows without existing helpers. Better deterministic layout that never crowds 136pt: replace the folder icon with warning icon `CIRCLE_EXCLAMATION` colored `p.warning` (same 16pt slot, zero extra horizontal width!) and render the visible `"Folder unavailable"` text **in place of relative status or as a compact `UI_SMALL` label with `.shrink()`**? REG-10 explicitly says "显示 `Folder unavailable` / 目录不可用" (`requirement-v2.md:170` and prompt: 'missing/renamed rows kept and showing `Folder unavailable / 目录不可用`'). So visible localized text `"Folder unavailable"` MUST render (icon alone is insufficient).
      Concrete non-crowding layout: title text gets `.grow(1.0).shrink().min_w(0.0)` and unavailable badge text gets `.shrink()` + `.truncate_fade()` (or `.shrink(2.0)` so badge truncates before title — check Rune `shrink()` signature — existing `.shrink()` takes no args in `view.rs:130,238`; `.shrink()` default factor works on both title and badge so flexbox distributes overflow proportionally). Put badge **after** title and **before** quick-new/more buttons: `.child(text(t!("rune.registry.unavailable")).font(UI_SMALL).color(p.warning).shrink().min_w(0.0).dir(rune::Direction::Auto).truncate_fade())` — both title and badge shrink/fade cleanly at narrow widths, 22pt quick-new & more buttons never change width (UI-02), and at normal 248pt width both title (or truncated title) and `"目录不可用"` (6 CJK chars ≈ 66pt) fit comfortably. Flag exact 136pt visual geometry verification to human-attended/automation visual matrix.
  - Accessible name & description expose reason without setting `a11y.disabled`:
    - `.label(...)` includes unavailable status via existing key `t!("rune.registry.sessionStatus", title = title_for_label.clone(), status = t!("rune.registry.unavailable"))` → `"Alpha (Folder unavailable)"` / `"Alpha（目录不可用）"` (reuses existing `rune.registry.sessionStatus` key — zero new composite key!), or keep `.label(title_for_label.clone())` and `.append_control_description(t!("rune.registry.unavailable.description"))` + `.append_control_description`? Check `El::append_control_description` usage at `row_view.rs:87` — exists on `El`. Use `.label(...)` with `sessionStatus` format (matches session rows pattern so UIA `Name` contains reason) and `.help(t!("rune.registry.unavailable.description"))` for tooltip + accessible description. Add a second `.help`? One `.help` call (`help` overrides previous) — use `t!("rune.registry.unavailable.description")` as `.help` when unavailable, else `None`/existing (headers didn't set `.help` before — only set `.help` on unavailable rows conditionally by building `header` mutable `let mut header = ...; header = if unavailable { header.help(...) } else { header };`).
  - Document explicitly in plan/UAT notes: **UIA `is_enabled` / `aria-disabled` is intentionally NOT set on the workspace header because pinned Rune couples `aria-disabled` to blocking secondary press and drag** (`secondary.rs:75-80,132`). Screen readers and UIA inspect `aria-expanded="false"` plus accessible Name/Help/Description containing localized `"Folder unavailable / 目录不可用"`, plus visible text + warning icon (color not sole carrier). If a reviewer asks for `aria-disabled`, cite these exact Rune lines — changing Rune is forbidden.

- **Quick-new button on unavailable row (inner child `el()` at `view.rs:365`, leaf action button with no `on_secondary_press` or `on_drag` of its own):**
  - Can safely use `.disabled(unavailable)` + `opencode_ui::widgets::not_allowed(..., unavailable)` (exact pattern of Rename Save at `dialog.rs:43-53`):
    - `.disabled(true)` on inner child blocks press and removes from Tab order (appropriate for a disabled action button per ACT-05 "按钮禁用"), cursor handled by `not_allowed` → `Cursor::NotAllowed` (matches official disabled button cursor per `widgets.rs:38-43` citing `button.css`!).
    - Cursor allow-list safety: `not_allowed` calls `.cursor(rune::Cursor::NotAllowed)` **inside `crates/opencode-ui/src/widgets.rs:43`**, not in our file. `cursor-allow.mjs` scans each file's own `.cursor(` calls — calling `not_allowed` adds **zero** `.cursor`/`.link`/`.selectable` calls to `view.rs`. Verify `widgets.rs` already has its `NotAllowed` line in `scripts/cursor-allow.txt` (it ships today and passes 14/14 guardrails).
    - If a user right-clicks directly over the disabled quick-new child, `secondary_target_for` (`secondary.rs:129-134`) skips the disabled child and continues up `ancestor_indices` to the enabled workspace header's `on_secondary_press` → context menu still opens! Verified behavior of `node_disabled` ancestor loop.
  - ACT-05 defense in depth in `actions.rs` `open_draft_for`: if row `is_unavailable` for `directory_key(directory, host.host_platform())` → `return` before `host.open_draft_in` (no-op, no toast spam, no crash).
  - Tooltip/help on quick-new when disabled: `.help(if unavailable { t!("rune.registry.unavailable.description").to_owned() } else { t!("rune.registry.newDraftIn", title = title_for_label.clone()) })` — note `.help` takes `impl Into<String>` so both arms convert cleanly to `String` (use `.to_owned()` or `.into()` consistently so `if/else` types match `String`).

#### 5B. Waterline Show More Row & Focus/Keyboard Contract

- Element key single source of truth: add `pub(crate) fn more_row_key(dir_key: &str) -> String { format!("more:{dir_key}") }` in `view.rs`, and element key = `row_elem_key(&more_row_key(dir_key))` = `"registry-row-more:<dir_key>"`. `focus_order` pushes `more_row_key(&key)` strings alongside `"workspace:{key}"` and `"session:{key}:{id}"`; existing `on_row_key` (`view.rs:469`) already maps any entry through `row_elem_key(key)` → produces exact `registry-row-more:<dir_key>` with **zero changes to `on_row_key` body** (except `focus_order` content)! Also `more` row key starting with `registry-row-` makes `focus::passive_position` (`key.starts_with("registry-row-")` inside sidebar) recognize it as a passive sidebar row position — safe for focus restore.
- Show more `El` (`waterline::show_more_row` or helper in `row_view.rs` — put in `waterline.rs` taking `p: &Pal, dir_key: &str, remaining: usize, scope: &ServerScope, generation: u64`):
  - `row()` (or `el()`) `.key(elem_key)` `.role("button")` `.label(label.clone())` (label = `opencode_i18n::plural!("rune.registry.showMore", remaining)` — localized `"Show {{count}} more"` / `"显示更多 {{count}} 条"`) `.focusable(true)` `.press_on_return()` `.w_full()` `.h(crate::row_view::SESSION_ROW_H)` (`28.0` — reuses session row height so list rhythm and `A11` visual parity hold) `.pl(30.0).pr(8.0).center_y()` `.radius(6.0)` `.focus_inset(p)` `.hover(p.hover)` `.press(p.pressed)` — zero `.cursor()` call (arrow cursor like all Registry controls).
  - RTL verified layout: `.pl(30.0).pr(8.0)` is logical start/end padding in Rune — proven on live host by `04-UAT.md:102` ("session row slot 30.0 pt from row right... mirroring LTR `pl 30`" in Arabic `--language ar`). So Show more label starts at exact same 30pt logical inset as session row text slot, mirrored correctly in RTL. Title/label text uses `.dir(rune::Direction::Auto)` and semantic `p.muted` color (with `.group_color(p.text)` if `.hover_group_focus()` added like session rows).
  - `on_press` closure: `if take_drag_press(s, &press_key) { return; } let _ = crate::waterline::show_more(s, &scope, generation, &dir_key); tx.instant();` — no fold toggle, no row drag trigger, no `expanded` write, no storage write. (`take_drag_press` guards post-drop click swallow consistent with other rows.)
  - `on_key` closure: `on_row_key(s, ev, tx, &more_row_key_for_key)` — Up/Down/Home/End navigate the full tree focus order including Show more button and variable visible session count (`focus_order` only includes session rows in the rendered waterline slice and Show more button only when it is actually rendered).
  - Show more disappearance focus edge: when clicking Show more reveals remaining `<= 5`, button unmounts (`remaining` becomes 0). `focus_restore` never tracks it (`rendered_session_owner` matches only `session_elem_key` — Show more key `registry-row-more:` does not match session rows) → Rune default focus fallback moves focus to adjacent focusable sibling inside sidebar. Waterline never lowers while open, so **waterline updates themselves never unmount a previously visible session row** — zero new `SessionFocusRestore` invocations from waterline lifts/clicks. (Only session deletion/collapse unmount session rows — already handled and verified in G-04-4.)

#### 5C. Modal Overlay Registration, Default-Off Guards, i18n & Theming

- **Maintenance overlay registration** in `RegistryFeature::register` (`workspace/registry.rs`), mirroring existing `REMOVE_OVERLAY_ID` registration (`:528-543`):
  ```rust
  builder.register_overlay(
      OverlayRegistration::<App>::new(MAINTAIN_OVERLAY_ID) // "dialog.workspace_registry.maintain_expanded"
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
  - Uses `crate::overlays::layer::ACTION_DIALOG` and `.above(REMOVE_OVERLAY_ID)` matching the existing feature's Rename/Remove overlays (`OverlayRegistration::new` with `.with_is_open` + `.with_render` + `.with_dismiss` — note `ARCHITECTURE.md` suggests `OverlayRegistration::dialog(...)` helper or explicit `.with_key` for `default_key_band`; existing `RENAME_OVERLAY_ID`/`REMOVE_OVERLAY_ID` work in production and UAT without `.with_key` — keep exact parity with the sibling overlays in the same `register` function so behavior is identical). Do **not** call `.on_overlay_opened` without `.with_dismiss` — `.with_dismiss` is wired so `OverlayStack` Escape pops invoke `cancel_dialog` (verified in 03-REVIEW WR-03 discussion and live Escape observations `03-REAL-HOST-GATE` §4/§8.4).
- **Default-off zero storage read/write guard ordering (audit table of every entry point):**

| Entry point | First guard | Proof of zero Registry storage read/write when `mode != registry` |
|---|---|---|
| Feature `poll` (`INGEST_HYDRATE`) (`lib.rs`) | `if !host.registry_enabled() { ... clear_disabled_state (in-memory only) ... }` | `clear_disabled_state` calls **no** `storage_read_json`/`storage_write_json` and `hydrate_scope` is never reached while disabled (already true at `lib.rs:375-382`). Subsequent disabled frames return before `registry_mut()` |
| Feature `after_stream` (`DERIVE_TIMELINE`) | Line 1 `if !host.registry_enabled() { return false; }` | Returns before `availability`, `flush_loads` (`host.session_rows` reads — zero), waterline, `add_open`, `scroll`, `focus` — also zero storage calls |
| `prepare` (called by `registry::sync` from `layout_state.rs:348` and `add_setup`) | Delegates to `poll`, which checks `registry_enabled()` first | Only `sync` runs on settings layout changes — when mode != registry and already disabled, immediate return, no storage calls |
| `registry::stamp` (`workspace/registry.rs:71`) | Called only from `sidebar.rs:290` on `NavSurface::Registry` arm; `nav_surface()` returns `Registry` only when `!narrow() && settings.new_navigation.registry_list()` (`tabs/actions.rs:770-771`) | Never called when mode != registry. Also `stamp` itself only hashes memory (`slots.version`, `Tracked::version`) — performs no storage I/O |
| `registry::view` (`workspace/registry.rs:51` → feature `view::sidebar`) | Called only from `sidebar.rs:489` on `NavSurface::Registry` arm; feature `view` also checks/assumes enabled (add explicit `registry_enabled()` guard at top of `view::sidebar` returning an empty `col().key("workspace-registry")` if false for defense-in-depth — ~3 lines, zero cost) | Never called when mode off; even if called, performs no `storage_*` calls (`view` never calls storage) |
| `on_session_event` (`workspace/registry.rs`) | Add line 1 `if !registry_mode(s) { return false; }` before `sid` check and before `match ty` (which calls `s.session_untracked` for `created`/`moved`) | Avoids even adapter DTO lookups when mode off; `feature::session_event` also retains its own `registry_enabled()` first guard (`sessions.rs:389`) |
| `on_reconnected` (`workspace/registry.rs`) | Add line 1 `if !registry_mode(s) { return; }` (feature `session_reconnected` also retains `registry_enabled()` guard at `sessions.rs:528`) | Zero feature/probe/session work when off |
| All public actions (`register`/`remove`/`rename`/`reorder`/`set_expanded`/`set_scroll_top`/`apply_change`/`add_folder`/`apply_picked_directory`/`show_more`/`clean_orphan_expanded`/`open_maintenance_dialog`/`open_*_dialog`/`confirm_*`/`open_draft_for`) | Existing `registry_enabled()` checks at `apply_change:189`, `register_in:94`, `set_scroll_top:40`, `add_folder:326`, `is_current:260-263`; add explicit `if !host.registry_enabled() { return ...; }` first line in new `show_more`, `clean_orphan_expanded`, `apply_picked_directory`, `waterline::poll_lifts` | New helpers refuse before touching `registry_mut` or `storage_*` |
| `availability::complete_probe` & `probe::start` | `registry_enabled()` checked first in both adapter `probe::start` and feature `complete_probe` | Disabled mode never dispatches probes and discards late completions without touching `State` |

  Note what "zero Registry storage reads/writes" means precisely: `opencode.global.dat` keys `workspace-registry.v1` and `<scope>\0workspace-registry.v1` (native SQLite `state` rows, Web `localStorage` `opencode.global.dat:...`) — verified by `crate::storage::json` / `set_json` call sites (`hydrate_scope` only) and `storage_write_json` (`hydrate_scope`, `apply_change`, `register_in`, `scroll` `Persist`). All four are gated behind `registry_enabled() && phase allows && changed` and `persists()` for writes.

- **i18n (`crates/opencode-i18n/locales/rune/{en,zh}.json`):**
  - Exact filenames verified on disk: `en.json` and `zh.json` (plus `zht.json` traditional — do not touch `zht.json` or the other 60 files).
  - `en.json` holds flat dotted string keys (`en.json:895-919` existing `"rune.registry.*"` block); `zh.json` holds matching flat dotted keys (`zh.json:620-644`).
  - `tables-check.mjs:175-253` checks for every non-`en.json` file in `locales/rune/`: valid JSON object, **all values are strings**, and **every key exists in `en.json`** except CLDR plural siblings matching `\.(zero|one|two|few|many|other)$` whose stem exists among `en.json` keys ending in a plural suffix. Low coverage in other locales is reported as a summary percentage only — **not an error** (`tables-check.mjs:236-251`). Therefore adding keys to `en.json` and `zh.json` together passes, while adding a `zh.json` key first without `en.json` fails.
  - `opencode-i18n` compile-time codegen (`crates/opencode-i18n/src/lib.rs:11-17,24`): `t!` fails the build on unknown key; `plural!("key", count)` uses `rune_i18n` plural category lookup against keys `"key.one"`, `"key.other"` (etc.) — include `.one` and `.other` in `en.json` (precedent `en.json:455` `"rune.sections.closeAll.one"` with `.other` and `zh.json:364` `"rune.sections.closeAll.other"`).
  - Placeholder style is `{{count}}` and `{{title}}` (`t!("rune.registry.newDraftIn", title = ...)` and `t!("rune.registry.time.minutes", count = count)` proven in live feature code). Use `plural!("rune.registry.showMore", remaining)` (positional count per `features/settings/src/pages/worktrees.rs:328` `plural!("settings.workspaces.count", list.len())` and `features/inbox/.../label.rs:162` `plural!("session.queue.moreQuotes", quotes)`).
  - Exact new key table (all under `rune.registry.`):

| Key | `en.json` value | `zh.json` value | Used by |
|---|---|---|---|
| `rune.registry.showMore.one` | `"Show {{count}} more"` | — (`zh` uses `.other`) | `plural!("rune.registry.showMore", remaining)` |
| `rune.registry.showMore.other` | `"Show {{count}} more"` | `"显示更多 {{count}} 条"` | Show more button label & a11y label |
| `rune.registry.unavailable` | `"Folder unavailable"` | `"目录不可用"` | Row visible badge, row label status fragment (exact spec wording) |
| `rune.registry.unavailable.description` | `"This folder was moved, renamed, or deleted. The workspace stays listed; expand and quick new session are unavailable, but you can still reorder, rename, or remove it."` | `"该文件夹已被移动、重命名或删除。工作区仍会保留；暂不可展开或快捷新建对话，但仍可排序、重命名或移除。"` | Row `.help` tooltip & description |
| `rune.registry.maintenance.action` | `"Clean unused fold states"` | `"清理未使用的折叠状态"` | Footer maintenance button label/tooltip |
| `rune.registry.maintenance.title` | `"Clean unused fold states"` | `"清理未使用的折叠状态"` | Dialog title (`label_static` / header) |
| `rune.registry.maintenance.description` | `"Remove saved expand/collapse entries that no longer belong to a visible workspace in this sidebar. Folders, sessions, titles, order, and scroll position are not changed."` | `"移除不再属于当前侧边栏可见工作区的已保存展开/折叠记录。文件夹、会话、标题、顺序和滚动位置均不会改变。"` | Dialog body explanation (explains why different from Remove workspace) |
| `rune.registry.maintenance.count.one` | `"{{count}} unused fold entry to clean"` | — | `plural!("rune.registry.maintenance.count", count)` |
| `rune.registry.maintenance.count.other` | `"{{count}} unused fold entries to clean"` | `"待清理 {{count}} 个未使用的折叠记录"` | Count line in dialog |
| `rune.registry.maintenance.confirm` | `"Clean up"` | `"清理"` | Dialog confirm button (Cancel reuses `common.cancel` already proven in `dialog.rs:35`) |

  Note `en.json`/`zh.json` still contain legacy `"rune.registry.openTabs"` (`en.json:899`, `zh.json:624`) — leave it untouched (minimal diff, not referenced by our changes).

- **Theme & motion tokens:** use only `Pal` semantic fields already used in sibling feature files: `p.layer1`, `p.overlay`, `p.bg_base`, `p.hover`, `p.pressed`, `p.pressed` (selection fill — pre-existing convention in `view.rs:310`), `p.text`, `p.muted`, `p.faint`, `p.icon_faint`, `p.icon_muted`, `p.warning`, `p.danger` (not needed for non-destructive maintenance confirm — use `ButtonVariant::Contrast` not `Danger`), `focus_inset(p)` (2pt semantic focus ring). Zero hex literals (`arch-check.mjs:540-547` hex-format lint and hardcoded color review both clean). Show more / maintenance entries use `.press` / `.focus_inset` static transitions (no custom springs added, `reduced_motion()` respected automatically since we use instant scroll restore and no custom animated elements). Maintenance dialog takes `DialogSize::Normal` and `Fit::Content` via `sized_modal` (never custom `.w(480)`/`.h(...)` dimensions).

---

## Data Flow

### Request Flow

Below are the six critical end-to-end flows. Every side effect (storage read/write, host session snapshot, HTTP/fs probe, opening session/draft, focus move, scroll command, keyed wake) is executed **outside** pure `step` functions by the marked edge runner.

#### (a) REG-10 Probe Trigger → Bounded Requests → Completions → Stale Guards → Availability Map → Consumers

```text
Triggers (feature policy, feature crate)
┌────────────────────┐  ┌──────────────────────┐  ┌──────────────────────────┐
│ First doc present  │  │ Incoming::Reconnected│  │ New/restored add         │
│ (Booted/Ready/install)│ (incoming.rs:215 →    │  │ (`add_folder_in` changed)│
│                    │  │  on_reconnected)      │  │                          │
└─────────┬──────────┘  └──────────┬───────────┘  └────────────┬─────────────┘
          │ Hydrated (pass BeforeFirstLoad→Started, only `Never` rows)
          │                        │ Reconnect (all visible rows, preserve `last`)
          │                        │                           │ Added { dir_key }
          ▼                        ▼                           ▼
   ┌───────────────────────────────────────────────────────────────────────────┐
   │ ScopeState.availability: RefCell<AvailabilityState>                       │
   │  rows: BTreeMap<dir_key, RowProbe>  (`Never`/`Queued`/`Running`/`Done`)    │
   │  Pruned to current `visible` keys each Poll (no unbounded growth)         │
   └───────────┬───────────────────────────────────────────────────────────────┘
               │ after_stream `availability::poll(host, now, tx)`:
               │  pure `availability_step(Event::Poll { scope, server, now, visible })`
               │  → timeout `Running` past 8.0s logical deadline → `Done(last)` (no `ViewChanged`)
               │  → dispatch up to `4 - running_count` oldest `Queued` (by `attempt`) → `Running`
               │  → returns `Vec<AvailabilityEffect>` (empty on steady frame!)
               ▼
     `AvailabilityEffect::Start(ProbeRequest)`  (drop `RefCell` borrow first!)
               │
               ▼  `host.probe_directory(request, tx)` (object-safe `&mut dyn` call)
   ┌───────────────────────────────────────────────────────────────────────────┐
   │ ADAPTER EDGE: workspace/registry/probe.rs `start(app, request)`           │
   │ • Guard `registry_mode(app)` (default-off)                                 │
   │ • Resolve `Server` client for `request.server` (registry `server_for` / sidecar)│
   │ • If `!app.is_live()` (Story/fixture): `app.later(...)` delivers            │
   │   `ProbeOutcome::Inconclusive` — ZERO threads, ZERO fs, ZERO network        │
   │ • Live: `spawn_boxed_background` worker task:                               │
   │     list_server_dir(&client, None, &request.directory, true /*fresh!*/).await│
   │     Ok(_) → Available | Status(404) → Missing | other → Inconclusive        │
   │   completion sent via `app.deliverer()` (mpsc to window_tx + `waker.wake()`)│
   └───────────┬───────────────────────────────────────────────────────────────┘
               │ (async worker completion; NO thread touches `State` or `RefCell`)
               ▼  next frame wake → `tick::poll` `INGEST_PAGES` `jobs.poll`
   `drain_window_jobs` runs `Apply` closure on UI thread:
      `availability::complete_probe(s, completion, tx)`
               │
               ▼  Guards (ALL must pass, else drop silently with zero slot/state writes):
      1. `host.registry_enabled()` (mode still enabled)
      2. `host.active_scope() == completion.request.scope` (not old scope after switch)
      3. `ScopeState` still in `state.scopes`
      4. Pure `availability_step(Event::Completed)` checks `RowProbe::Running.attempt`
         equals `completion.request.attempt` (discards pre-reconnect/pre-cancel/superseded `attempt`)
               │
               ▼
      `RowProbe::Done(Available | Unavailable | last-on-Inconclusive)`
               │
               ├─ `is_unavailable` unchanged (incl. all `Inconclusive`/timeouts) → NO `registry_mut()`, NO slot bump
               └─ `is_unavailable` flipped for >=1 row → ONE `host.registry_mut()` touch + `tx.instant()`
                             │
                             ▼  Same frame, later stage `DERIVE_TIMELINE` (`after_stream` after `jobs.poll`):
        ┌────────────────────┴─────────────────────────────────────────────────────┐
        ▼                                                                          ▼
  `flush_loads` uses `open` set                                              `view::sidebar` reads `State::row_open`
  (`open = expanded && !unavailable`):                                       (`open = expanded && !unavailable`):
  • `open` row lazy-loads/refreshes rows                                    • `.expanded(open)` → `aria-expanded`
  • unavailable row NOT fetched/polled                                       • chevron rotation by `open`
  • UI-03 "目录可用才懒加载" honored                                         • `if open` renders session rows + Show more
                                                                             • warning icon + `Folder unavailable` text
                                                                             • header `on_press` no-op, `set_expanded_in` rejects
                                                                             • quick-new `.disabled` + `not_allowed` + `open_draft_for` guard
                                                                             • header keeps `.on_secondary_press` (right-click/Shift+F10) & `.on_drag`
                                                                             • `has_expanded_rows`/`nav_order`/`unread_uids` use `row_open`
                                                                             • waterline `poll_lifts` skips `!open` rows

Incremental `session_event` path (SSE `INGEST_STREAM` → `on_session_event`): NEVER calls `availability` — zero re-probes.
```

#### (b) UI-06 Add → `registered` → `awaiting` → Session-Ready → `opening` → Open + Focus → Terminal (`idle` / `failed`) + 10s Wake

```text
User clicks `Add local folder` (`view` empty state or footer row)
   │
   ▼ `actions::add_folder` (feature edge — guards `registry_enabled`, hydrated doc)
Mint token `state.next_token`, push `PendingPickEntry { token, scope, generation, done }`
Call `host.pick_folder(&server, title, token, tx)` (official `pick_settling` native/remote picker)
   │
   ▼ User picks path (cancel returns `(token, None)` → callback returns immediately, no-op, zero writes)
Adapter `on_pick` pushes `(token, Some(dir))` into `State::picked_queue()` (`Rc<RefCell>` — NO slot version bump)
   │
   ▼ Next `INGEST_HYDRATE` `poll` → `drain_picked` (`lib.rs:262`)
Validates `token` in `pending_picks`, `registry_enabled()`, `active_scope == pending.scope`,
         `scope_generation == pending.generation` (stale picks dropped without side effects)
Runs `pending.done` closure → `crate::add_open::apply_picked_directory(host, &directory, tx)` (edge fn in `add_open.rs`)
   │
   ▼ `apply_picked_directory` (outside any `step`):
  1. Read-only disposition from `doc.entries()` before mutation:
     `AddedNew` | `Restored` (`removedAt` present) | `AlreadyVisible` | `Rejected` (`!registrable`)
  2. Call `actions::add_folder_in(host, scope, directory)` (existing single-atomic-write path):
     `register` + `set_expanded(key, true)` in ONE `apply_change`-equivalent write (`persists()`/phase-gated),
     `expanded_changed(..., true)` requests session row; `availability::on_row_added` enqueues `Added` probe
     (for `AddedNew`/`Restored` — `AlreadyVisible` returns `changed=false` and performs **no storage write** per REG-06)
  3. Decide auto-open arming per discuss Q1 (recommended default: `AddedNew` and `Restored` arm auto-open;
     `AlreadyVisible` silent reuse → do not arm; single parameter at this one call site).
     If armed:
       mint fresh monotonic `attempt` from `state.next_token` (distinct from pick token or same counter),
       step `add_open_step(Registered { attempt, scope, server, generation, dir_key, now: host.clock() })`
       on `ScopeState.add_open` (`RefCell` via `host.registry()` — NO `WORKSPACE_REGISTRY` slot bump!),
       execute `[ArmWake { due: now + 10.0 }]` → `tx.wake_at_key(ADD_OPEN_WAKE_KEY, now + 10.0)`
   │
   ▼ Same frame `DERIVE_TIMELINE` `workspace_registry.after_stream` (or next after-stream tick):
   `flush_loads` resolves `open` row's `RowLoad::Requested` → `RowLoad::Loaded { stamp, rows }` from `host.session_rows`
   (sorted `activity` desc, `id` asc, root/non-archived/exact-dir/cap 50 — `rows.first()` is most recent session)
   │
   ▼ `add_open::poll` right after `flush_loads`:
   Checks machine `Awaiting` (via `RefCell` borrow; if `now` timeout `now+1e-6 >= due` → `step(Tick)` → `Failed` + `CancelWake`):
   - Directory unavailable settled (`Q4` default yes)? → `Event::DirectoryUnavailable` → `Failed` silent
   - Dialog or menu open? → defer `SessionsReady` emission (stay `Awaiting` until closed or 10s timeout)
   - `SessionStore::loaded_rows(server, dir_key)` returns `Some(rows)` (`RowLoad::Loaded` ONLY, never stale `Requested` rows):
       `recent_session_id = rows.first().map(|r| r.id.clone())` (`None` when empty → draft branch)
       `step(Event::SessionsReady { attempt, scope, generation, recent_session_id })`
         → `Opening { attempt, ... }` + `[CancelWake, OpenRecent{...} | OpenDraft{...}]`
   - Else (`Requested`/`Unloaded` — not ready yet): emit NO effects, leave `Awaiting` with original single 10s wake armed.
     NO per-frame wake scheduling.
   │
   ▼ Drop `RefCell` borrow; run returned effects at adapter edge (`add_open` effect runner, outside `step`):
   Re-verify `registry_enabled()`, `active_scope == scope`, `active_server == server`, `generation` matches:
   • `OpenRecent { session_id }`: confirm `session_id` still in `loaded_rows` →
       `let ok = host.open_session(&server, &session_id, tx);`
       (`App::open_session` → `with_server` + `clear_home_search` + `s.open` → official tab open, preview upgrade,
        read-clear, `focus_opened_entry`/`focus_session_entry`; returns `true` on dispatch, `false` on guard rejection)
       `step` fed `Opened { attempt }` (`ok == true` → `Idle`) or `OpenFailed { attempt }` (`ok == false` → `Failed`)
   • `OpenDraft { directory }`:
       `let ok = host.open_draft_in(&server, &directory, tx);`
       (official `ProjectsHost::open_draft_in` — reuses current draft or opens new draft in directory, no server session created)
       `if ok { host.focus_composer(tx); }` (`App::focus_composer` → `focus_session_entry(true, tx.focus_visible(), tx)`
        → `composer.focused = true` + `tx.focus("prompt", ring)` respecting official dock/touch rules)
       feed `Opened` (`→ Idle`) or `OpenFailed` (`→ Failed { attempt }`, silent)
   │
   ▼ Parallel wake / external events on later frames:
   • 10s `ADD_OPEN_WAKE_KEY` fires → window wakes → `after_stream` → `add_open::poll` sends `Tick { now }`:
       if still `Awaiting` and `now >= due` → `step` → `Failed { attempt }` + `[CancelWake]` — NO toast, NO dialog, NO block.
   • Rapid consecutive Add #2 while #1 `Awaiting`/`Opening`:
       `Registered` with new `attempt` → `Awaiting` #2, `wake_at_key` replaces old deadline under same key.
       Any late `SessionsReady`/`Opened`/`OpenFailed` carrying attempt #1 fails `attempt` guard → ignored with `[]`.
   • Scope switch / mode disable / window close:
       `Event::Disposed` → `Idle` + `[CancelWake]` (in `add_close` without `Tx`, machine reset + generation bump makes
       any late callback/timeout harmless, runtime destroys wakes with window).

`failed` never blocks future Add: next `Registered` from `Failed { .. }` → new `Awaiting` with fresh `attempt`.
Waterline/auto-expand of target row already persisted by `add_folder_in` per REG-09 (one storage write for register+expand;
waterline itself never written to storage).
```

#### (c) Independent Orphan Maintenance: Trigger → Pure Computation → Confirm → Conditional Write → Focus Return

```text
Pure model layer (model.rs — in-memory `WorkspaceRegistry` only, never calls storage)
   orphan_keys = doc.orphan_expanded_keys(platform)
   Rule: every key in `doc.expanded` that is `""` OR not equal to `directory_key(entry.directory, platform)`
         of ANY visible (`removed_at.is_none()`) entry.
         (Keys belonging ONLY to already-removed records, nonexistent records, empty/unregistrable keys —
          exactly the leftover keys ordinary `remove` refuses to clean under Locked ADR.)
   Non-orphan `expanded` entries for visible rows, `entries`, `removedAt`, `scrollTop` NEVER touched.

UI entry (always available, feature-owned footer in `view.rs` — NOT inside ordinary row `remove` menu)
  `registry-maintain-expanded` button pressed
     → `maintenance::open_maintenance_dialog(host, scope, generation, Some("registry-maintain-expanded".into()), tx)`
     → guard `is_current` → `host.registry_mut().dialog = DialogState::MaintainExpanded { scope, generation, return_focus }`
     → `host.on_overlay_opened(MAINTAIN_OVERLAY_ID, None)` (validated focus restore handled by feature, not overlay stack)
     → Overlay renders `maintenance_view` → `sized_modal(DialogSize::Normal, Fit::Content, ...)` wrapping `maintenance_card`
        • `role("dialog")`, label = title, `described_by` body desc, semantic `p.layer1`/`p.text`/`p.muted` tokens
        • Live `count = orphan_expanded_count` from current doc; body text + `plural!("...maintenance.count", count)`
        • Default focus on Cancel (`.autofocus()` on `registry-maintain-cancel`)
        • Confirm `registry-maintain-confirm` (`ButtonVariant::Contrast`, `not_allowed(..., count == 0)` when count==0)
        • Outside press (`.modal_tx`) / Escape (`OverlayStack` → `.with_dismiss`) → `cancel_dialog` → no data change

Cancel / Escape / outside click                          Confirm (`confirm_maintenance`)
        │                                                    │
        ▼                                                    ▼
  `cancel_dialog` (generic via `DialogState` helpers):    1. Extract `(scope, generation, return_focus)` from
    validate `is_current(scope, generation)` →               `DialogState::MaintainExpanded` (else return)
    if stale → close WITHOUT focusing old scope key          2. If `!is_current` → `close_dialog_without_focus` & return
    clear `dialog = Closed`, `on_overlay_closed(MAINTAIN_ID)`3. `close_dialog_without_focus` (close overlay + `Closed`)
    if valid `return_focus` → `tx.return_focus`              4. `removed = clean_orphan_expanded(host, &scope, generation)`
                                                             (feature public non-dialog API — same code path API callers use!)
        (zero `apply_change`, zero `to_json`, zero storage)      │
                                                              ▼
                                              `clean_orphan_expanded` calls `apply_change` (hydration gate):
                                              • `registry_enabled()` guard
                                              • `is_current` guard at public API entry
                                              • pure `doc.remove_orphan_expanded_keys(platform)` runs on candidate doc:
                                                  • removed == 0 (nothing to clean / keys now valid) → `changed=false`
                                                    → **ZERO `registry_mut()`, ZERO slot bump, ZERO `to_json`, ZERO storage write**
                                                  • removed > 0 → single `registry_mut()` commit into `phase`:
                                                      `persists()==true`:
                                                        - `Phase::Ready(doc)` → one `storage_write_json("opencode.global.dat", storage_key(scope), json)` immediately
                                                        - `Phase::Booted` → `BootedDirty` (write once when Ready in `hydrate_scope`)
                                                        - `Phase::BootedDirty` → stays `BootedDirty` (coalesced)
                                                        - `Phase::Waiting` → no write
                                                      `persists()==false` (Story/fixture): in-memory `doc` updated,
                                                        **ZERO `storage_write_json`**
                                              • Writes ONE JSON serialization for whole batch — never per-key writes
                                              • Bumps slot version once on real cleanup → sidebar overlay/region update

                                                              5. Focus return after close:
                                                                 `is_current` still true and `return_focus` Some(key) and
                                                                 `tx.focused() != key` → `tx.return_focus(key, tx.focus_visible())`
                                                                 (`registry-maintain-expanded` footer button is always rendered,
                                                                  so target remains mounted even when `removed` cleared all orphans)

LOCKED ADR PROTECTION (never violated):
  • `model::remove` body unchanged; `actions::remove`/`remove_in`/`remove_for` unchanged.
  • Ordinary `remove` still no-ops on missing/already-removed/unregistrable paths EVEN IF orphan `expanded` keys exist,
    returning `changed=false` and writing nothing. Orphan maintenance is never invoked from `remove`.
```

#### (d) Waterline Derivation, Show More Press, Fold Reset, and Auto-Lift (No Persistence, No Per-Frame Stamp Bumps)

```text
Inputs (read-only per poll/render):
  doc.visible() rows + `row_open(scope, key)` (`doc.expanded(key) && !unavailable`)
  `sessions_for(scope, key)` → full loaded row slice (`Rc<[RegistrySession]>`, root/non-archived/exact-dir, activity desc/id asc, ≤50)
  `is_selected(session)` (shared helper with row highlight: active session tab UID or `active_session_id`)
  Stored `ScopeState.waterlines: WaterlineState` (`rows: BTreeMap<dir_key, RowWaterline>`; absent = Baseline = 5)

Requirement derivation (pure function `required_waterline(sessions, is_selected) -> usize`):
  `max` over `(index, session)` in `sessions.iter().take(50).enumerate()`   // enforces 0-based `index < 50` (CR-02)
  of `(index + 1)` when `session.status.resolve()` is `Working | Approval | Input` OR `is_selected(session)`; else 0.
  (`unread`/`failed`/`idle` contribute 0 unless session itself is selected — selected always lifts per spec.)
  Uses ALL loaded sessions in row slice — including indices below current waterline that never mount a row widget.

Event A — Render (`view::sidebar`, read-only `s.registry()` — NO `registry_mut`, NO `note_rendered` mutation):
  `stored = waterlines.rows.get(&key).copied().unwrap_or(Baseline).effective()`
  `visible_count = min(sessions.len(), max(5, stored))`   // Baseline/FoldReset/Raised all have effective >= 5
  `remaining = sessions.len().saturating_sub(visible_count)` (`remaining_hidden`)
  Render `sessions[..visible_count]` via `row_view::session_rows`
  If `open && remaining > 0` → append `show_more_row(...)` with `plural!("rune.registry.showMore", remaining)`
  (`total <= 5` → `visible_count == total` → `remaining == 0` → no button, no Show less)

Event B — Show more button press (`waterline::show_more` edge):
  Compute `next_wm = next_watermark(current, total)` (`remaining <= 5` → `total` → button disappears; else `current + 5`)
  Only if `next_wm != current`: call ONE `host.registry_mut()` to store `RowWaterline::Raised { count: next_wm }`
    (or `FoldReset`/map update) → bumps `WORKSPACE_REGISTRY` version ONCE → `stamp` and region update once
  `tx.instant()` for immediate paint. ZERO `storage_write_json` — `doc` `WorkspaceRegistry` struct not touched.

Event C — Attention/selected auto-lift (`after_stream` `waterline::poll_lifts` after `flush_loads`):
  Read-only pass over `open` rows:
    collect `(key, required)` where `required > max(5, stored_effective)` (strictly raises effective stored waterline)
  If collection empty → return `false` immediately:
    • ZERO `registry_mut()` calls
    • ZERO `slots.version(WORKSPACE_REGISTRY)` bumps
    • `registry::stamp` hash unchanged → `sidebar-contents` region NOT rebuilt on streaming/minute-tick frames when nothing lifts
  Else → ONE `host.registry_mut()` applies all collected `Raised { count }` updates → version bumps once for the batch.

Event D — Fold row (`set_expanded_in` sets `expanded=false`, `changed == true`):
  Inside fold flow, compute `required` from full loaded row slice and `waterline_step(FoldReset { dir_key, required })`:
    set `rows[dir_key]` to baseline `max(5, required.min(50))` (removing map key if result == 5 so map stays sparse).
  `expanded` key deleted from doc & persisted per REG-09 (`expanded` map never stores `false`).
  While row is folded (`!open`), `poll_lifts` skips it → fold reset is NOT immediately pushed back up by hidden attention rows.
  Re-expand: starts at stored fold-reset baseline (`max(5, required_at_fold)`), and `poll_lifts` lifts only if NEW/current
  `required_now` exceeds that baseline — no drop-to-5-then-jump and no double write.

Event E — Full reload / reconnect / fresh hydrate:
  `ScopeState` starts `waterlines` empty (`Baseline` → 5); `session_reconnected` clears `waterlines` inside its existing
  `registry_mut()` borrow → waterlines return to baseline on full reload/reconnect/restart, while persisted `expanded` restores folds.
  Never serialized: `model::to_json()` has only `version`/`entries`/`scrollTop`/`expanded` (unchanged shape — verified schema).

Navigation consistency (must be updated in same phase as waterline so official UID nav matches mounted rows):
  • `lib::nav_order` — for `open` rows, iterate `sessions[..visible_count]` UIDs (dedup via `seen: HashSet` as today) so
    Alt+Down / numbered nav / `adjacent_nav_uid` never target unmounted below-waterline session rows.
  • `lib::unread_uids` — `open` rows (intersected with `nav_order` inside `navigation.rs:416-420` anyway).
  • `view::focus_order` — per visible workspace: `workspace:<key>` then for `open` rows its `session:<key>:<id>` entries
    for `sessions[..visible_count]` and `more:<key>` iff `remaining > 0`. Up/Down/Home/End in `on_row_key` use this exact list
    → focus order == rendered tree, `scroll_into_view_in` target always mounted.
  • `lib::reveal_uid` (now `&mut dyn WorkspaceRegistryHost` — callers `navigation.rs:249` and `notifications.rs:393` both pass
    `&mut self`, so ZERO caller edits needed): find session `(dir_key, pos, session.id)` in an `open` row's loaded `sessions_for`:
      - if `pos < visible_count` → `tx.scroll_into_view_in(scroll_key(scope), session_elem_key(dir_key, id))` (+ `tx.instant()`)
      - if `pos >= visible_count` (e.g. notification target below waterline) → one `registry_mut()` lift waterline to `pos + 1`
        (`RowWaterline::Raised` — a genuine waterline change so stamp updates!), then `scroll_into_view_in` on the element key
        that view builds this frame, plus `tx.instant()`. If session not loaded or row `!open` → return false as today.
  • `State::has_visible_time_rows` — `row_open` rows with non-empty `sessions_for` (since waterline ≥ 5, non-empty slice always
    renders ≥1 row) → minute clock hashed only when relative time text is actually visible.
```

#### (e) Scroll Restore & Late-Growth Retry (`scroll.rs`) — End-to-End Signal Path

```text
view::sidebar (render, read-only `s.registry()`):
  push `(scope, ScrollInput::Rendered)` into `State.scroll_inbox` (`Rc<RefCell<Vec<...>>>`, `try_borrow_mut`) — NO cell mutations
  viewport `.on_scroll_offset(move |at: ScrollPos| { ... })` closure:
    push `(scope, ScrollInput::Observed { offset: at.offset[1] as f64, max: at.max[1] as f64, source: at.source })`
    — zero `Cell` writes, zero `registry_mut()`, non-panicking `try_borrow_mut`
     (Rune fires this whenever offset OR max extent moves or handler/node is new — `watch.rs:128-130`)

`after_stream` (`DERIVE_TIMELINE`, after `flush_loads` & waterline) → `scroll::drain(host, now, tx)`:
  1. Drain `scroll_inbox` into local Vec (take all entries; keep only entries whose scope == `active_scope()`).
  2. Feed each as `ScrollEvent::Rendered { now }` / `ScrollEvent::Observed { now, .. }` into pure `scroll_step`
     on `ScopeState.scroll` (`RefCell` via `host.registry()`), collect `Vec<ScrollEffect>` (drop `RefCell` borrow).
  3. Feed `ScrollEvent::Tick { now }` once per `after_stream` — cheap no-op `[]` unless current phase is `Restoring` with `now >= due`.
     (Because `step` only returns `Tick` effects on `now >= due` and pushes `due` forward or exits `Restoring`, same-frame
      `pollCount = 2` second poll with identical `now` returns `[]` — idempotent.)
  4. Apply effects outside borrow:
     • `ScrollTo(y)` → `tx.scroll_to_instant_f64(scroll_key(&scope), 0.0, y)` (instant, byte-precise target request, clamped by runtime)
     • `WakeAt(due)` → `tx.wake_at_key(SCROLL_RESTORE_WAKE_KEY, due)`
     • `CancelWake` → `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)`
     • `Persist(y)` → only when `host.persists()` AND active scope matches AND `Phase` not `Waiting`:
         update `phase` doc via `doc.set_scroll_top(y)` (`false` → skip write & skip `registry_mut` touch? `doc.set_scroll_top`
         returns false when equal — compute on candidate or check `doc.scroll_top() != y` via `host.registry()` first so
         `registry_mut()` called ONLY when value differs!), then:
           - `Phase::Ready` → write one `storage_write_json` (write-behind coalesces ~2s in storage engine)
           - `Phase::Booted` → set `Phase::BootedDirty` (no storage write yet)
           - `Phase::BootedDirty` → keep `BootedDirty` (no storage write yet)
         On `!persists()` → skip entirely (machine `saved` already updated in `step`; in-memory `doc` and storage untouched,
         matching v1.0 `drain_scroll` behavior at `lib.rs:229-232`).

Hydration transitions (`hydrate_scope` in `INGEST_HYDRATE` `poll`):
  • Non-persist (`!host.persists()`): insert `Phase::Ready(doc)` for scope if absent (existing behavior) with `scroll` initialized
    from `ScopeState::new` (`saved = doc.scroll_top()`, `phase` -> reset via `ScrollEvent::Reset { target: saved, observed: 0.0 }`).
  • `Waiting`→`Booted`: `saved = doc.scroll_top()`, `Reset { target: saved, observed: if was_observed_gt0_keep_else_0 }` — preserves
    post-mount non-zero observation rule from old `lib.rs:163-165` without `Cell` flags.
  • `BootedDirty`→`Ready` (promotion): `sync_scroll` into doc, write once after `persists()`+ready, `phase = Ready`, scroll `phase`
    preserved if `Restoring` (so early edit scroll survives — do NOT `Reset` when already `Restoring`; only sync `saved`/`target` stays).
  • `Booted`/`Waiting`→`Ready` fresh read: if document differs from `Booted` doc bump `generation` (existing), reset `sessions` store
    (existing), reset `availability` via generation/added rules, scroll `Reset { target: saved, observed }` preserving restore target
    if already `Restoring` (mirrors `lib.rs:137` `restoring` preservation).

Scope switch / mode disable:
  `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` once on switch/disable; non-active scope `Observed` inputs ignored by `scroll::drain`;
  machine `Disabled` event on leaving mode leaves stored doc scroll untouched.
```

#### (f) Session Event Bridge (WR-02), Reconnect (WR-05), and Cache Eviction (WR-03) Data Flow

```text
SSE / stream arrives at `INGEST_STREAM` (`tick.stream` → `poll_stream` → `apply_shared` / `react_live` → `react_with`):
  • `events/mod.rs:392-397` handles `session.renamed` title write into `s.sessions` (`done.renamed = true`) BEFORE `react_with` hook.
  • `react.rs:346` calls `crate::registry::on_session_event(self, ty, data, sid)` (`sid` = `StreamEvent.session_id` =
    `data["sessionID"]`, empty for `form.created` because schema is `{ form: Info }` with `Info.sessionID`).

`workspace/registry.rs::on_session_event` (ADAPTER — thin bridge, all rules stay in feature):
  1. `if !registry_mode(s) { return false; }` — default-off immediate return (zero feature calls, zero session lookups).
  2. Resolve effective sid locally:
     `let sid = if ty == "form.created" && sid.is_empty() { data["form"]["sessionID"].as_str().unwrap_or("") } else { sid };`
     (Verified schema `packages/schema/src/form.ts:173-175`: `form.created` = `{ form: Info }` nested `sessionID` — can be `"global"`
      sentinel for MCP elicitation which matches no workspace row and is safely ignored; `form.replied`/`form.cancelled` already have
      top-level `sessionID`, leave them as-is.)
     `if sid.is_empty() { return false; }`
  3. Build `SessionEvent` DTO (existing mapping unchanged):
     • `session.created` → `Created { id: sid, parent_id, directory }` (feature drops `parent_id.is_some()` — child sessions never listed)
     • `session.archived`/`unarchived`/`deleted`/`renamed`/`moved` → existing variants
     • activity arm (`is_registry_activity_event`, ignoring `reason == "shutdown"` interrupts via existing `is_shutdown_interrupt`):
         WR-02 child activity attribution → resolve root id via official lineage helper on `App`:
           `let root_id = s.root_of(sid).to_owned();`
           (`App::root_of` at `shell/tabs/actions.rs:268-278` walks `parent_here` via `session_untracked` + `known_parent_here`
            cycle-safe; for a root session returns `sid` unchanged; for child/subagent returns root session id.)
           pass `SessionEvent::Activity { id: root_id }` to feature.
         Why adapter-side `root_of` instead of a new child→root map in `SessionStore`:
           • Zero new map and zero extra memory in `SessionStore` (keeps `sessions.rs`/`session_cache.rs` small and memory bounded).
           • Reuses official lineage resolution rather than duplicating parent-chain state in feature.
           • `row_index` already indexes all root sessions in host snapshot for loaded rows (`sessions.rs:722-731` builds
             `snapshot_index` from `filtered` root rows before `project` 50-row cap, inserted for `applied_keys` — so even roots
             ranked 51+ within a loaded directory are indexed!). Root `row_index` hit marks that root's directory row `dirty`.
           • Feature's `session_rows` adapter already computes per-row status from family root (`workspace/registry.rs:408` `let root = self.root_of(info.id.as_str());` + `marks.family_requests(root)` + `marks.family_busy(root)`) — so refreshing root row's directory refreshes the aggregated family status on that root row. Child sessions themselves are NEVER inserted as sidebar rows.
           • `Deleted` of a child session is NOT routed through `apply_deleted` with root id (that would tombstone the root!):
             leave `Deleted` using original `sid` (if child not in `row_index`, returns false — official `s.sessions` version bump from deletion already moves `session_stamp` and refreshes expanded rows via `flush_loads` stamp comparison). Apply `root_of` mapping **ONLY** in the `Activity` arm (and optionally `Renamed`? No — child rename does not change root row title; keep `Activity` only — narrowest, safest fix).

`feature::session_event` (`sessions.rs`):
  • First guard `registry_enabled()`, then `visible_keys` match via `directory_key(directory, platform)` — unmatched events return
    `false` (no global table rescan, no `registry_mut()`).
  • `Activity` / `Renamed` / `Archived` / `Unarchived`: look up `store.dir_for_session(&id)` (`row_index` lookup respecting
    recency LRU — read-only phase first, then only if key matched & `visible` enter `borrow_mut`/`registry_mut` to insert into `dirty`
    and touch LRU seq). `dirty` is `BTreeSet<dir_key>` → burst of events for same row coalesces to ONE dirty flag per batch/frame.
  • `Deleted`: records tombstone BEFORE refresh (`apply_deleted` bumps `epoch`, inserts `id -> epoch`, trims tombstones by OLDEST
    `epoch` via `min_by_key` — WR-03 fix, never lexical id), removes from `row_index`, removes from cached `rows` immediately
    (`remove_from_rows`), marks `dirty` + bumps `rows_generation` → stale snapshot cannot resurrect deleted session.
  • `Moved`: updates index and marks old/new visible directory keys `dirty` only.

`flush_loads` (`after_stream`, after `INGEST_STREAM` and `jobs.poll`):
  • Computes `visible` and `open` (`doc.expanded && !unavailable`) sets from current hydrated document.
  • `needs_work` evaluated read-only over `store` — tightened to check only actionable conditions:
      server mismatch, `reload == Pending`, non-visible `entries`/`dirty`/`row_index` cleanup needed, non-`open` `Requested`
      needing cancel, `dirty` ∩ `open` non-empty, `open` keys missing/`Unloaded`, or `open` `Loaded.stamp != current_stamp`.
    (Remove unconditional `Some(RowLoad::Requested { .. })` from the `open.iter().any(...)` `needs_work` disjunct at `sessions.rs:601-603`
     so a pending `Requested` that is NOT dirty does not force `registry_mut()` every frame — `Requested` non-dirty is already in-flight!)
  • If `!needs_work` → return `false` (zero `registry_mut()`).
  • Mutate `SessionStore` via `RefCell` borrow (`host.registry()` `&State` — no slot bump during bookkeeping!):
      - `ensure_server` (clears on server change), retain `entries`/`dirty`/`row_index` to `visible` keys,
      - if `reload == Pending` (`ReloadState::Pending`):
          set `reload = Idle`, `dirty.clear()`, `row_index.clear()` (rebuilt below only for applied `open` keys — collapsed rows
          do NOT enter `row_index` and do NOT cause spurious dirty redraws, fixing WR-05's second half too),
          request_row for every `key` in `open` (**NOT** `visible` — WR-05 core fix);
      - ALWAYS run collapsed `Requested` cancellation loop (also on reload frames — closes WR-05 cancellation bypass),
      - request `open` keys needing load/refresh (`Unloaded`, `dirty`, or `Loaded.stamp != current_stamp`).
  • Collect `request_keys: BTreeSet<String>` of keys currently `RowLoad::Requested` (or simply the set of keys we just requested /
    found `Requested` and non-cancelled — with synchronous host, collect `Requested` keys after mutation block).
  • If `request_keys` non-empty: `let fetch_stamp = current_stamp.unwrap_or_else(|| host.session_stamp(&server));`
    `let rows = host.session_rows(&server);` (synchronous `&self` pure read — no callbacks, no threads, cannot re-enter `State`).
  • Group with `project::group_for_directories(&filtered_without_tombstones, &visible_set, &server, platform)` (`HashSet` tombstone
    membership used once — delete the duplicate per-row tombstone re-filter closure at `sessions.rs:754-767`).
  • Apply `RowLoad::Loaded { stamp: fetch_stamp, rows }` for each requested key into `store` via `RefCell` (with `dir_lru` update),
    rebuild `row_index` for `applied_keys` from root `snapshot_index` (skipping tombstoned ids) with LRU seqs, bump `rows_generation`
    once when `applied_keys` non-empty.
  • If rows/caches actually changed (`applied_keys` non-empty or removed entries/cancelled requests) → call `host.registry_mut()`
    **once** (or touch slot) to bump tracked version for sidebar region refresh; otherwise **zero `registry_mut()`**.
  • Comment updated at `flush_loads` header (WR-06): *"Host `session_rows` is a synchronous, non-reentrant `&self` read; scope/server/epoch/attempt re-checks after it are intentionally absent because no interleaving can occur. If the host snapshot ever becomes asynchronous, re-introduce scope/generation/server/attempt checks and `RowLoad` attempt tokens before applying completions."*

`session_reconnected` (`sessions.rs`, called from `on_reconnected` on active scope):
  One `host.registry_mut()` block:
  • bump `scope_state.generation`, reset `spelling_checked`/`spelling_stamp` (existing),
  • `store.clear()`, `store.server = Some(server)`, `store.reload = ReloadState::Pending` (existing),
  • `scope_state.waterlines` reset to empty `WaterlineState` ("重载回基线"),
  • `scope_state.add_open` `Disposed` (reset `Awaiting` to `Idle`; cancel wake in adapter/edge — `session_reconnected` has no `tx`
    param, so set machine to `Idle` and `add_open::poll` on next `after_stream` sends `CancelWake` when it detects state transitioned
    or adapter `on_reconnected` (`workspace/registry.rs` signature has `s: &mut App` — can create `Tx`? Better: `on_reconnected(s: &mut App)`
    doesn't have `tx` (`incoming.rs:215` calls `crate::registry::on_reconnected(s)` without `tx` even though `message` HAS `tx` — we are
    NOT editing `incoming.rs`! So inside feature `session_reconnected` set `add_open` `Awaiting`→`Idle`; its old `ADD_OPEN_WAKE_KEY` remains
    scheduled once and fires harmlessly at most once later when `add_open` is `Idle` (`step` ignores `Tick` in `Idle`, returns `[]`, and
    `after_stream` does not re-arm -> one harmless wake firing, zero loop, or cancel it cleanly from `add_open::poll` first branch:
    track `wake_armed`? Avoid bool field — simpler: leave wake to fire once at deadline; `wake_at_key` doc says `cancel_wake` not strictly
    needed to avoid idle loop because one isolated wake with `Idle` step emits nothing and schedules no further wake. Acceptable, but even
    cleaner: in `add_open::poll` when machine is `Idle` or `Failed` AND previous poll tracked wake? Skip — document honestly that at most
    one already-armed keyed wake may fire once post-reconnect/dispose and is a pure no-op `Idle`/`Failed` tick with zero re-arm. On mode
    disable/scope switch we DO have `tx` in `poll`, so those paths call `tx.cancel_wake` immediately!).).
  • `availability` `Reconnect` event (re-queue all visible rows with fresh `attempt`s so pre-reconnect `Running` completions
    with old `attempt` are discarded; next `after_stream` `availability::poll` dispatches up to 4).

WR-03 Recency Eviction in `session_cache.rs` (`SessionStore`):
  Constants unchanged: `MAX_SESSION_INDEX = 4096`, `MAX_TOMBSTONES = 256`, `MAX_DIRECTORY_ENTRIES = 256`.
  • `tombstones: BTreeMap<String, u64>` (`id -> epoch` where `epoch` already increments monotonically on each `apply_deleted`):
      `trim_tombstones` evicts `min_by_key(|(_, seq)| **seq)` while `len > MAX_TOMBSTONES` — evicts OLDEST deleted tombstone,
      never smallest lexicographic session id. `MAX_TOMBSTONES` is only 256 so O(256) min scan on overflow is negligible and
      needs ZERO extra queue fields.
  • `row_index: BTreeMap<String, IndexEntry>` where `struct IndexEntry { dir: String, seq: u64 }`:
      `lru_seq: u64` counter incremented on `index_session` insert/reinsert and on `session_event` matched lookups (inside existing
      mutation block — touches `entry.seq = next_lru_seq()` so actively referenced sessions stay fresh). On overflow beyond
      `MAX_SESSION_INDEX`, batch-trim oldest by `seq` down to `MAX_SESSION_INDEX - INDEX_LRU_HYSTERESIS` (e.g. hysteresis `64`) using
      `Vec` of `(seq, key)` + `sort_unstable_by_key` once per overflow batch (amortized tiny, deterministic tie-break by key on equal seq).
  • `entries` directory cache + `dir_lru: BTreeMap<String, u64>`:
      `request_row` and `Loaded` insert update `dir_lru[key] = next_lru_seq()`.
      `trim_directory_entries(protected: &BTreeSet<String> /* `open` keys */)` removes oldest-`dir_lru` keys **among non-`protected`
      keys** until non-protected count fits budget (`entries.len() <= max(MAX_DIRECTORY_ENTRIES, protected.len())`):
      - Keys in `open` (currently expanded & available rows) are NEVER evicted while open — a just-`request_row`'d open directory
        can never be immediately evicted and re-requested in a fetch→evict self-oscillation loop (core WR-03 failure mode).
      - Non-protected cached entries (collapsed rows' cached snapshots and removed/leftover entries) stay bounded to 256 with
        LRU eviction + hysteresis; `dir_lru` keys removed together with `entries` (and both cleared in `clear()`).
```

### State Management

```text
App (struct App fields unchanged — 93/94 effective fields preserved, ZERO new fields)
 └── kernel.slots: opencode_kernel::StateSlots
      └── Slot::new() WORKSPACE_REGISTRY → Tracked<RegistryState> (bump version ONLY per Pattern 2 table)
           └── State (`pub struct State` in state.rs)
                ├── scopes: BTreeMap<ServerScope, ScopeState>
                │    ├── phase: Phase                  (tracked-version-visible: Waiting / Booted(doc) / BootedDirty(doc) / Ready(doc))
                │    ├── generation: u64               (scope generation — bumped on scope switch away, hydrate mismatch, reconnect)
                │    ├── scroll: RefCell<ScrollState>  (non-bumping machine state; `saved` synced into doc on writes)
                │    ├── sessions: RefCell<SessionStore> (session cache — touched slot version once when rows actually change)
                │    ├── spelling_checked: Cell<bool>  (existing spelling calibration — unchanged)
                │    ├── spelling_stamp: Cell<Option<u64>> (existing — unchanged)
                │    ├── focus_restore: SessionFocusRestore (plain field; `registry_mut` iff `next != current` — WR-04)
                │    │    └── Idle | Tracking { dir_key, row_elem_key } | PendingRestore { dir_key, row_elem_key, started_at, last_asked_at, asks }
                │    ├── waterlines: WaterlineState    (plain field `rows: BTreeMap<dir_key, RowWaterline>`; `registry_mut` iff waterline changed)
                │    ├── availability: RefCell<AvailabilityState> (`pass: BeforeFirstLoad|Started`, `rows: BTreeMap<dir_key, RowProbe>`, `next_attempt`; bump slot only on `ViewChanged`)
                │    └── add_open: RefCell<AddOpenState>  (`Idle`/`Awaiting`/`Opening`/`Failed` — never bumps slot version)
                │      (REMOVED from ScopeState: `focus_clock`, `focus_user_input` — WR-04)
                ├── dialog: DialogState            (`Closed` | `Rename { ... }` | `Remove { ... }` | `MaintainExpanded { scope, generation, return_focus }`)
                ├── menu: MenuState                (`Closed` | `Owned { scope, generation, token }` — unchanged)
                ├── picked: Rc<RefCell<Vec<(u64, Option<String>)>>>      (existing picker completion queue — unchanged)
                ├── pending_picks: Vec<PendingPickEntry>                  (existing — unchanged)
                ├── next_token: u64                                        (existing monotonic token counter — reused to mint add-open `attempt`s & availability attempts via scope-local counters)
                ├── drag: DragState                                        (existing `Idle`/`Pressed`/`Lifted`/`Dropped` + `drag_step` — unchanged)
                ├── last_scope: Option<ServerScope>                        (existing active scope tracker — unchanged)
                ├── mode_enabled: bool                                     (existing one-shot transition latch for default-off cleanup — unchanged)
                └── scroll_inbox: Rc<RefCell<Vec<(ServerScope, ScrollInput)>>>  (replaces `scroll_sink` + `last_rendered`; render/observer closures push only)
                  (REMOVED from State: `scroll_sink`, `last_rendered` and `note_rendered`/`take_scroll_restore` methods)
```

**Cross-feature / `StateSlots` rules respected:**
- All per-window state remains inside the existing `WORKSPACE_REGISTRY` slot (`State` `Default` extended with new fields — `State::default()` initializes `waterlines: WaterlineState::default()`, `scroll_inbox: Rc::new(RefCell::new(Vec::new()))`, and `ScopeState::new(phase)` initializes `availability` `BeforeFirstLoad`/empty `rows`/`next_attempt: 1`, `add_open: RefCell::new(AddOpenState::Idle)`, `waterlines: WaterlineState::default()`, `scroll: RefCell::new(ScrollState { phase: ScrollPhase::Idle, saved, observed: 0.0, max: 0.0 })`).
- No new static `Slot` needed in `apps/desktop` and no new `App` fields (probe completions ride `App.jobs` window queue via existing `deliverer()`/`later()`, not a new `App` field).
- `ScopeState` is `pub(crate)` — Story does not construct `ScopeState` directly (it uses public `install(...)` and Story fixture helpers), so adding fields to `ScopeState` breaks no external struct literal. Verify with grep: `ScopeState::new` is the only constructor inside crate (`lib.rs:61,73,124,160`, `actions.rs:78` all call `ScopeState::new(phase)` — all get new fields automatically via `ScopeState::new`!). Story never constructs `ScopeState` (`grep` confirmed `ScopeState` used only inside feature crate).
- `install(host, scope, value)` (`lib.rs:58`) inserts `ScopeState::new(Phase::Ready(doc))` — new fields initialize cleanly; `install` sets `waterlines` empty, `add_open` `Idle`, `scroll` `Reset` target `doc.scroll_top()` (or `ScopeState::new` already sets `saved` from `phase.document()` — make `ScopeState::new` initialize `scroll` with `ScrollEvent::Reset`-equivalent initial `WaitingRender`/`Idle` so `install` and `hydrate_scope` both behave consistently). For `install` in Story, note `ScopeState::new` sets `phase` `WaitingRender` when `saved > 0` — Story `"Lifecycle"` doc has `scrollTop: 12`, `view` preview in Story pushes `Rendered` → machine restores `12` in Story preview (nice — real scroll restore also observable in Story sidebar preview!), and `doc.to_json()` `scrollTop` stays `12`.

### Story / Fixture Model-Observation Data Flow (No `#[test]`, No `App` Focus Theft Claims, Separated Evidence)

**Verified Story host architecture:**
- There is **no separate fixture host struct** in this codebase. `grep` across `packages/desktop` found exactly **one** `impl WorkspaceRegistryHost for App` (`workspace/registry.rs:258`), and `apps/desktop/src/stories/shell/workspace_registry.rs` passes `s: &App` / `s: &mut App` (`crate::App`) directly into `install`, `register`, `remove`, `rename`, `set_expanded`, `set_scroll_top`, `reorder` (`:44-157,332`).
- `persists()` on `App` returns `self.live() && attended()` (`app.rs:594`). In Story/fixture `Source::Fixture`, `live()` is false → `persists() == false`. And feature `install` (`lib.rs:58`) directly inserts `ScopeState::new(Phase::Ready(doc))` without any `storage_read_json` or `storage_write_json`.
- Therefore all new `WorkspaceRegistryHost` methods (`probe_directory`, `focus_composer`, `bool`-returning `open_session`/`open_draft_in`) must be implemented on `App` such that they behave safely and deterministically in fixture mode:
  - `probe_directory` on `App`: non-live (`!self.is_live()`) path delivers deterministic `Inconclusive` via `self.later(...)` — zero fs, zero HTTP, zero threads (already specified in Pattern 3).
  - `open_session`/`open_draft_in` on `App` already operate on `App` fixture state (official flows run in fixture mode — e.g. Story scripts can open fixture sessions via `s.open`/`open_draft_in`); for pure model traces in Story we do NOT rely on route side effects at all.

**Story layout constraint (verified `stories/mod.rs:397-399,434-436`):**
- `stage(s, view)` sets `fixture_run.stage = Some(Stage { view, watch: false })` and `stories::page` renders `(st.view)(s, p)` **alone on the story stage** — kernel overlays (`OverlayDispatcher.render_all`) are **not** part of `stories::page`. That is why existing `Workspaces/Registry` Story never displayed Rename/Remove overlays and instead rendered `status_mark` and model text.
- Consequences for v1.1 Story design:
  1. **Unavailable & waterline real sidebar UI CAN be rendered directly in Story `view`** by embedding `crate::registry::view(s, p)` (`pub fn view::sidebar` — already public at `view.rs:50`) inside a fixed-size container panel (e.g. `row()` two columns: left panel `.w(248.0).h(360.0)` rendering real feature sidebar `crate::registry::view(s, p)`, right column rendering `v11` observation text panel). This renders real production `workspace_row`, chevron, `expanded` aria property, Show more `role("button")` with label, unavailable badge text and quick-new disabled state — inspectable via headless `--tree` runs and interactive Storybook clicks (header click calls real `set_expanded_for`; Show more press calls real `waterline::show_more`!).
  2. **Maintenance dialog card** is rendered inline in Story via `dialog::maintenance_card(s, p)` (the real production card component shared with `maintenance_view`) — real `on_press` handlers for Cancel/Confirm work on `App` in Story with `persists() == false`. Opening maintenance dialog via Story trigger calls real `maintenance::open_maintenance_dialog` (`dialog` variant `MaintainExpanded` is set; `with_is_open` overlays aren't shown by Story stage, so Story `view` renders `maintenance_card` when `matches!(s.registry().dialog, DialogState::MaintainExpanded { .. })` — also add `pub fn maintenance_dialog_snapshot` or make `DialogState` visible? `DialogState` is `pub(crate)` in `state.rs`, and `State.dialog` is `pub(crate)`. Story is in `opencode-desktop` crate (outside feature crate) so Story cannot match `State.dialog` directly unless feature exposes a public getter!
     - **Public getters needed on `State` for Story (and clean API):** `State` already has `pub fn rename_dialog_open(&self) -> bool` and `pub fn remove_dialog_open(&self)` (`state.rs:619-625`). Add `pub fn maintenance_dialog_open(&self) -> bool` — Story uses `s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY).maintenance_dialog_open()` (exact pattern Story already uses at `stories/shell/workspace_registry.rs:107,121,141,152` to read `WORKSPACE_REGISTRY` slot!). Then Story renders `maintenance_card(s, p)` whenever `maintenance_dialog_open()` is true. Zero new type visibility needed.
  3. **`fixture_run.stage` composer-focus caveat (must be documented honestly):** `focus_session_entry` explicitly returns `SessionEntryFocus::StageHeld` when `self.fixture_run.stage.is_some()` (`question.rs:126-135`) and `ProjectsHost::open_draft_in` checks `fixture_run.stage.is_none()` before setting `composer.focused = true` (`projects.rs:325-330`). Therefore **Story must never claim to prove composer input focus landing for UI-06** — Story proves:
     - pure `add_open_step` emits `OpenDraft` effect (or `OpenRecent`) and transitions `Awaiting → Opening → Idle` on `Opened` (or `Failed` on `OpenFailed`/timeout) with no dialog/toast effects;
     - live `App` fixture trigger executes `apply_picked_directory` and `after_stream` `add_open::poll` runs real `open_draft_in`/`open_session` host methods on fixture `App` (route/tab/draft directory can be observed in Story text panel as model/Story state!), while input focus landing on `"prompt"` is verified by **real-host** evidence (native live host focus inspector, synthetic-attendance labeled, plus human-attended item where applicable).

**Deterministic logical clock for timeout / retry / 1.5s focus Story observations:**
- Pure `step` functions take `now: f64` inside their event structs (`AddOpenEvent::Registered { now, .. }` and `Tick { now }`, `AvailabilityEvent::Poll { now, .. }`, `ScrollEvent::Rendered { now }`/`Observed { now, .. }`/`Tick { now }`, `SessionFocusEvent` `FocusFrame.now` — already `now` in `FocusFrame` at `state.rs:159`!). None of them read `host.clock()` or `Instant::now()` internally.
- In `v11::view` observation builders, compute trace tables on **local stack variables**:
  ```rust
  // Pure local trace — does NOT touch `s` (App), slots, or storage during render.
  let mut st = AddOpenState::Idle;
  let t0 = 100.0_f64;
  let mut trace = Vec::new();
  for (label, ev) in [
      ("add A", AddOpenEvent::Registered { attempt: 1, scope: scope.clone(), server: server.clone(), generation: 1, dir_key: "/work/a".into(), now: t0 }),
      ("add B 0.3s later", AddOpenEvent::Registered { attempt: 2, ..., now: t0 + 0.3 }),
      ("stale ready attempt 1", AddOpenEvent::SessionsReady { attempt: 1, ..., recent_session_id: Some("ses_fixture_old".into()) }),
      ("ready attempt 2", AddOpenEvent::SessionsReady { attempt: 2, ..., recent_session_id: None }),
      ("opened attempt 2", AddOpenEvent::Opened { attempt: 2 }),
  ] { ... push format!("{label}: state={:?} effects={:?}", st_after, effects) ... }
  ```
  (For timeout boundary cases use separate local fresh machines: `t0 + 9.999` `Tick` → still `Awaiting` vs `t0 + 10.0` `Tick` → `Failed` + `CancelWake`.)
- Computed from fixed inputs on a fresh local `st` each render → 100% deterministic, zero mutation of `StateSlots`, zero `Tracked` invalidation, and prints explicit observed states/effects into Story `text` nodes — the exact precedent of `status_time_observations` and `time_boundaries` in existing Story (`workspace_registry.rs:490-629`).
- For interactive staged Story flows in live `State` on `App` (not just local traces), Story triggers (`&mut App, &mut Tx`) can also use `tx.after(seconds, callback)` (verified pattern `stories/mod.rs:506-509` — schedules callbacks on fixture logical playback clock, e.g. `tx.after(0.3, ...)` for rapid consecutive adds or simulated step progression) — label observations as Story/fixture playback.

**Story variant & key discipline (prevents breaking v1.0 Story scripts):**
- `VARIANTS` currently indices `0..=6` (`Empty` 0, `Lifecycle` 1, `Damaged document` 2, `No-op guard` 3, `Sorting, fold and scroll` 4, `Path boundaries` 5, `Status & time` 6 — `workspace_registry.rs:17-25`, matched by integer `*s.fixture_run.variant` in `reset` and `view`). Archived Phase 3/4 real-host/Story scripts invoke `--variant 0..6` by index.
- **Append-only rule:** append new variants at indices **7, 8, 9, 10, 11** (never insert/reorder existing entries): e.g.
  - Canonical append-only variant mapping (`0..=6` legacy indices and contents preserved; new entries appended in phase-landing order — **7** Scroll (Phase 7), **8** Availability (Phase 8), **9** Waterline (Phase 9), **10** Add auto-open (Phase 10), **11** Orphan maintenance (Phase 11)):
  - `7`: `"Scroll restore & retry"` — saved `scrollTop` values + pure `scroll_step` trace tables covering §8.3 late growth (`max: 0 → 1200` with `Observed` `source: None` → `ScrollTo(420)` emitted on growth and `Persist` NEVER emitted during programmatic settle), §7 oversized `99999` clamp (`max = 519.83` → `Landed`, `Persist` count 0, stored `99999` intact), user `Direct` scroll cancel (`Persist(user_offset)` emitted once when changed, retry cancelled), and real scroll preview panel if desired.
  - `8`: `"Availability"` — Alpha (available empty dir), Beta (pre-seeded `Done(Unavailable)` via feature `seed_availability_for_fixture`, persisted `expanded: { beta: true }` so Story proves `open == false` while `expanded` key stays `true` in `doc.to_json()`!), Gamma (also unavailable with menu/drag retained); pure availability machine trace panel (4-concurrency cap, `Inconclusive` preserves last, stale `attempt` ignored, cancel/scope guards).
  - `9`: `"Waterline"` — seeded 20 root sessions in Alpha (statuses at various indices incl. working at index 20, unread at index 6, failed at index 7; plus pure trace panel with synthetic `RegistrySession` slices showing exact `index 49` lifts to 50 vs `index 50` does not lift CR-02 boundary, `unread`/`failed`/`idle` no-lift, selected lift, monotonic non-decrease, and fold reset `max(5, required)`). Rendered sidebar preview embeds real `view` with feature fixture helper `pub fn seed_sessions_for_fixture(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, key: &str, rows: Vec<RegistrySession>)` that sets `store.server = Some(server)`, sets `RowLoad::Loaded { stamp: host.session_stamp(&server), rows }` (**must** use current `host.session_stamp(&server)` so `flush_loads`'s `Loaded.stamp != current_stamp` check does not overwrite seeded rows on frame 2 — see Phase 9 note), and adds seeded sessions' ids to `row_index` so event/navigation helpers see them without `host.session_rows` overwriting them.
  - `10`: `"Add auto-open"` — empty/seeded folders + pure `add_open` trace panel + live fixture `apply_picked_directory` triggers showing doc `expanded`/entries and `persists() == false`.
  - `11`: `"Orphan maintenance"` — reuse No-op guard style seed (`alpha` visible, `beta` removed with orphan `beta` key, `gamma` orphan, `""`, `relative/path` keys in `expanded`) + real maintenance UI (`registry-maintain-expanded` in embedded sidebar + `maintenance_card` preview + triggers to open/cancel/confirm via real feature functions) + pure orphan diff summary showing `entries`/`scrollTop`/non-orphan `expanded` unchanged and `remove(beta)`/`remove(gamma)` still byte-identical no-ops.
- Story `KEYS` shared across variants: existing keys used are `r` (`replay`), `a, d, x, t, b, g, u, n, f, h, m, q, o, e, s, c, l, y` (`workspace_registry.rs:40-176`). Append new `Trigger::key` entries only on **unused** chars (`'i'`, `'j'`, `'k'`, `'p'`, `'v'`, `'w'`, `'z'` — or digits `'1'..'9'` which are unused — check `Trigger::key` accepts arbitrary `char` at `stories/mod.rs:139` — yes `pub fn key` takes `char`; prefer letters `'i','j','k','p','v','w','z'` consistent with existing style), and **guard every new trigger body by target variant(s)**:
  `if !matches!(*s.fixture_run.variant, 7..=11) { return; }` (and specific variants per key) so new keys never alter variants `0..=6` and existing v1.0 keys (`a,d,x,t,...`) are never pressed by new tests — existing keys still run on new variants if pressed, which is fine because they only perform standard model ops.
- Story lines: keep `stories/shell/workspace_registry.rs` ≤720 lines by delegating all `>= 7` seed builders, trace formatters, and key handlers to `workspace_registry/v11.rs` (`pub(super)` functions `pub(super) fn reset_v11(s: &mut App, variant: usize)`, `pub(super) fn observation_view(s: &App, p: &Pal, variant: usize) -> El`, `pub(super) fn trigger_for_key(s: &mut App, tx: &mut Tx, ch: char)` or individual small `pub(super)` trigger fns referenced in `KEYS` — passing `v11::key_j` etc. as `fn(&mut App, &mut Tx)` function pointers to `Trigger::key` keeps `KEYS` entries 1 line each: `Trigger::key('i', "v1.1: ...", v11::key_i)` — zero closure line bloat in `workspace_registry.rs`!). Check `Trigger::key` accepts `fn(&mut App, &mut Tx)` item path: `Step<App>` type alias is a fn pointer (`stories/mod.rs:147` `pub const fn replay(run: Step<App>)`) — function items coerce to `fn` pointers in `const`/`static` context, and `KEYS` is already a `const KEYS: &[Trigger]` (`workspace_registry.rs:40`) → `Trigger::key('i', "label", v11::key_i)` in a `const` array works identically to existing closures that capture nothing (non-capturing closures coerce to fn pointers in consts too, as proven by existing `Trigger::key` const array).

---

## Scaling Considerations

Domain scale here is workspaces per scope (tens typical, up to hundreds extreme), root sessions per workspace (hard cap 50 loaded), server scopes per window (handful), and concurrent probes (bounded by design).

| Concern | At ≤10 workspaces (typical) | At 50–256 workspaces / expanded rows | At >256 open workspaces or >4096 sessions (stress boundary) |
|---|---|---|---|
| Registry slot version / `sidebar-contents` rebuilds | Only on real doc/title/fold/waterline/availability-settled/session-row-load changes | Batched: `waterline::poll_lifts` touches `registry_mut()` at most **once** per frame for all lifts; `availability` touches at most once per batch flush | Same — no per-row `registry_mut()` loop and zero touches on steady frames |
| Probe concurrency & workers | ≤4 in-flight HTTP/fs requests at once; most settle in 1 frame via loopback HTTP | Queue derived from `BTreeMap` `Queued` rows sorted by `attempt` (O(n) scan of visible keys per poll **only when `Queued` non-empty** — short-circuit: check `rows.values().any(Queued)` first or track `has_queued` locally from `poll` work detection so steady `after_stream` frames don't scan/take `RefCell` when idle) | Still ≤4 active feature `Running` probes; reconnect abandoned workers finish under `list_server_dir` 15s HTTP timeout while their stale `attempt` completions are discarded; logical 8s feature deadline frees slots even if a worker hangs past 8s |
| `SessionStore.entries` cache memory | ≤50 `RegistrySession` per loaded row, `Rc` shared slices | `MAX_DIRECTORY_ENTRIES` (256) non-protected cap with recency (`dir_lru`) eviction and hysteresis; `open` rows protected from eviction so zero fetch→evict thrash | Soft budget `max(256, open_count)`: protected open rows keep one snapshot each (bounded by user's own open row count — never cached beyond that), non-open cache bounded to 256 and `shrink` via `BTreeMap` node removal |
| `row_index` map (`session_id` → dir) | Only loaded `open` directory roots | Bounded `MAX_SESSION_INDEX` = 4096, LRU seq eviction in batches of 64 with deterministic tie-break (never lexical id eviction dropping active mapping) | Collapsed/unloaded rows pruned from `row_index` on visibility cleanup (`retain` by `visible`/`open` loaded dirs — keep existing `visible_set` retention plus `applied_keys` rebuild on reload); reconnect only rebuilds for `open` rows (WR-05) so collapsed directories never populate `row_index` |
| `tombstones` map | Bounded 256 deleted-id guards | Oldest `epoch` eviction at 256 (`min_by_key` on monotonic epoch — 256-element scan only on insert above cap, <microsecond) | Bounded 256 constant; no `Vec` growth, no unbounded tombstone retention |
| `waterlines` map per scope | Only non-baseline entries stored (map key removed on `Baseline`) | Bounded by non-baseline visible rows (≤ visible workspace count); `ClearScope`/fresh hydrate/reconnect resets map | `BTreeMap` releases nodes on removal; cleared on reconnect/reload — cannot accumulate dead directory keys across folder churn |
| `availability.rows` map per scope | Bounded by visible rows | Pruned with `retain` to visible `dir_key` set every `availability::poll` | Map never exceeds visible row count; emptied on mode disable (`Reset`) |
| Idle CPU / wakes when sidebar hidden or all rows idle | Zero feature-scheduled wakes in `Idle`/`Done`/`Settled` (only pre-existing per-poll execution of unflagged systems that were already running) | `add_open` arms one 10s `wake_at_key` per attempt only while `Awaiting` (0 after open/fail/cancel); `scroll` arms `SCROLL_RESTORE_WAKE_KEY` only while `Restoring` and cancels on `Idle`/`Landed`; focus wake only during bounded 1.5s `PendingRestore` | No new timers/intervals/file watchers created — REG-10 uses one-shot first-load/reconnect/added probes, explicitly **not** fs watches (matches `X-01` "无持久高开销特效 / 空闲零额外轮询" and `location_missing` no-file-watch precedent) |

**Memory & performance guardrail alignment (`packages/desktop/AGENTS.md` + `ARCHITECTURE.md`):**
- No hot struct gained unboxed cold fields on `App` (`App` untouched — 93/94 fields). `ScopeState` lives inside `StateSlots` per scope (not in `Tracked` hot structs on `App`), holds bounded collections above, and no `size_of` locks exist on feature `State`/`ScopeState` (verify no `size_of` assert exists in feature crate — none in `grep` of sources read).
- No new third-party dependencies: feature `Cargo.toml` already has `opencode-i18n`, `opencode-kernel`, `opencode-kit`, `opencode-ui`, `rune`, `rune-kit`, `rune-theme-opencode`, `serde_json` — every proposed module uses only those and `std` (`BTreeMap`, `BTreeSet`, `Vec`, `Rc`, `RefCell`, `Cell`). Adapter `probe.rs` uses `opencode-kit` (`async_task`, `servers::fs`) and `rune` — both already in `apps/desktop` dependencies. `arch-check` Rule 1/2 dependency graph and `Rule 11` `rune` rev pin unchanged.
- Cross-crate compile isolation: pure machine modules use `pub` types/functions (feature is a `lib` crate, so `pub` items never trigger `dead_code` lints under `clippy -D warnings`), and `WorkspaceRegistryHost` entrypoints stay non-generic `&mut dyn` / `&dyn` (`ARCHITECTURE.md:340` non-generic crate boundary convention — generic `H: WorkspaceRegistryHost + 'static` retained only where already present on view builders `view::sidebar<H>`, `row_view::session_rows<H>`, `dialog::*_view<H>` because `rune::El` callbacks/downcasts use them; edge runner functions that only call host methods take `&mut dyn WorkspaceRegistryHost`).

---

## Anti-Patterns

### Anti-Pattern 1: Calling `host.registry_mut()` in steady polls, before checking whether anything changed, or for non-visual state
**What people do:** mutate via `registry_mut()` to write `focus_clock = now` or write back an unchanged `restore` state each frame (WR-04), or call `registry_mut()` at the start of `apply_change`/`flush_loads` before learning `change`/`needs_work` is a no-op, or put waterline/add-open timer bookkeeping through `registry_mut()`.
**Why it's wrong:** `StateSlots::get_mut` → `value_mut_touch` (`slots.rs:187-195,334-336`) bumps `Tracked` version on **every** `get_mut()` call even if you write the identical value back. Both `registry::stamp` (`workspace/registry.rs:86` hashing `slots.version`) and `slots.get` read subscriptions inside `sidebar-contents` (`sidebar.rs:351`) invalidate the whole sidebar region per frame.
**Do this instead:**
- Compute `next` on a cloned local machine state outside host borrows and call `host.registry_mut()` **only** when `next != current` (waterline/focus; batched once for `poll_lifts`).
- Keep non-visual machine state (`add_open`, in-flight `availability` transitions, `scroll` observer/retry phase) in `RefCell` fields mutated via `host.registry()` (`&State`, no version bump) and only touch slot version once when a visual flag (`is_unavailable` for a row) actually changes.
- Run `apply_change` domain mutation on a cloned candidate doc (`WorkspaceRegistry: Clone`) before acquiring `registry_mut()` so `changed == false` (no-op remove/rename/expand/orphan cleanup) never bumps slot version.

### Anti-Pattern 2: Putting `.disabled(true)`, `.aria_disabled(true)`, or `.aria_disabled_pressable(true)` on the workspace row header to show REG-10 unavailable
**What people do:** reach for standard disabled styling on the row header so expand is disabled.
**Why it's wrong:** In pinned Rune, all of those set `a11y.disabled` (`properties.rs:103-105,460-479`), which makes `node_disabled` true (`secondary.rs:75-80`). `node_disabled` blocks `on_secondary_press` (`secondary.rs:132` — breaks right-click and context menu), blocks drag initiation (`app_drag/pointer.rs:53` — breaks drag sort), and `aria_disabled_pressable` explicitly suppresses drags and secondary presses (`properties.rs:106-112`). `.disabled(true)` also removes keyboard focus. Directly violates REG-10/UI-07 ("保留菜单/拖拽，可重命名或移除").
**Do this instead:** Leave header `a11y.disabled` false; drive `.expanded(open)` with `open = expanded && !unavailable` (`aria-expanded=false`, closed chevron, hidden content), early-return in header `on_press` and in `set_expanded_in`, render visible localized `Folder unavailable / 目录不可用` text + `CIRCLE_EXCLAMATION` `p.warning` icon + `.help(description)` + accessible `.label` with status, and apply `.disabled(unavailable)` + `not_allowed` only to the leaf quick-new button (whose disabled ancestors loop in `secondary_target_for` skips it and still finds the header's `on_secondary_press`).

### Anti-Pattern 3: Probing availability with cached listings, per-row `location[directory]`, or catch-all `unavailable`
**What people do:**
- Use `fs::list_entries` or `fs::list_directory` (which pass `fresh=false`/`list_from_server` cached path) → gets process-cached 404 misses for **120s/300s** (`cache.rs:26-27`), marking restored folders unavailable long after they exist.
- Pass `location = Some(dir)` per row → `/api/fs/list?location[directory]=<row>` resolves/boots a server `Location` per workspace (violates read-only spirit and `remote_picker` warning `mod.rs:431-434`).
- Treat any error as `unavailable` like old `probeAvailability` `catch {}` (`sessions.ts`) → server offline / 401 / 503 / timeout marks every folder "Folder unavailable", polluting UI and blocking expand (`X-05` violation).
- Call `opencode_kit::servers::fs::invalidate_server` or `server.invalidate_inflight_gets()` on scope switch/reconnect → evicts official picker caches / invalidates official single-flight GETs (cross-feature interference).
**Do this instead:** `list_server_dir(&client, None, &dir, true)` (`location = None`, `fresh = true`), background execution via `spawn_boxed_background`, map `Ok` (including empty entries) → `Available`, `RequestError::Status(404)` → `Missing`, all other errors/timeouts → `Inconclusive` keeping `last` availability, and never call global fs/transport invalidation functions.

### Anti-Pattern 4: Detecting UI-06 readiness via `sessions_for` non-empty or `RowLoad::rows()` or polling every frame
**What people do:**
- Treat `rows_for(key)` non-empty (which returns previous cached snapshot even during `RowLoad::Requested` — `sessions.rs:159-166`) as "session data ready" → opens stale session immediately on restore/add before fresh load completes.
- Treat `RowLoad::Loaded` before `flush_loads` has run post-registration as ready → could read pre-registration stale `Loaded` row.
- Arm a `wake_after(50ms)` poll loop while `awaiting` → violates "no extra polling when idle" and causes continuous sidebar polling for 10s.
- Pass `session.uid` to `host.open_session` → `open` expects raw session id (`session.uid` is `Tab::uid` string used for `nav_order`).
**Do this instead:** check `RowLoad::Loaded` specifically via `SessionStore::loaded_rows` (with `store.server == active_server`) **after `flush_loads`** in the same `after_stream` pass; pick `rows.first().map(|r| r.id.clone())` (raw session `id`); schedule exactly one `wake_at_key(ADD_OPEN_WAKE_KEY, now + 10.0)` on entering `Awaiting` and re-arm/cancel only on transitions; check readiness on already-occurring `after_stream` frames without scheduling per-frame wakes.

### Anti-Pattern 5: Executing `open_session`/`open_draft_in`/`Tx`/`storage_write_json` inside `step` or adding bool flags to machines
**What people do:** pass `&mut Tx` or `&mut dyn WorkspaceRegistryHost` into `step`, or model add-open/scroll/probe with `loading: bool`, `disposed: bool`, `restore_pending: bool`, `restore_issued: bool`, `restore_armed: bool`, `restore_ignore: Option<f64>` combinations.
**Why it's wrong:** Violates `packages/desktop/AGENTS.md` explicit state machine rules ("No encoded state... Effects (I/O, timers, redraws, focus moves) are returned for the caller to run, not performed inside the transition"), makes illegal combinations representable (e.g. `disposed=true` with active timer), and breaks pure Story trace determinism.
**Do this instead:** pure `step(&mut State, Event) -> Vec<Effect>` with variant-scoped payloads (`Awaiting { due, attempt, scope, generation, ... }`, `ScrollPhase::Restoring { due, deadline, retries, last_max_at_ask, target }`, `RowProbe::Running { deadline, attempt, last }`). Edge functions run effects after dropping borrows and feed completion events back into `step`.

### Anti-Pattern 6: Letting waterline slice diverge from `focus_order`/`nav_order`/`reveal_uid` or mounting rows by index before slicing
**What people do:** slice only the visual loop in `view.rs` while leaving `lib::nav_order`, `view::focus_order`, `has_expanded_rows`, or `flush_loads` iterating unsliced `sessions_for` or raw `doc.expanded`.
**Why it's wrong:** official UID navigation (`navigation.rs:128,188,414`) or keyboard `ArrowDown` then targets unmounted elements (`scroll_into_view_in`/`tx.focus` no-op or focus jumps), or unavailable rows still lazy-load sessions and subscribe `session_stamp`, and waterline `selected` highlight disagrees with lift predicate.
**Do this instead:** one `row_open` predicate for all four (`view` content visibility, `nav_order`, `flush_loads` lazy-load set, `has_expanded_rows`/`unread_uids`), one `visible_count` helper for `view` render slice + `nav_order` + `focus_order` session iteration, shared `is_session_selected` helper for row highlight and `required_waterline`, and single `more_row_key`/`row_elem_key` helper for Show more element key in both view and `focus_order`. Make `reveal_uid` lift waterline (one `registry_mut` on real change) when asked to reveal a below-waterline session.

### Anti-Pattern 7: Cramming features into `sessions.rs` (789), `state.rs` (717), `actions.rs` (734), or touching `shell/tabs/actions.rs` (800)
**What people do:** append `probe`/`waterline`/`add_open` state or helpers directly into `sessions.rs` (11 lines headroom!) or `actions.rs` (66 lines headroom, before dialog cleanup), or edit `shell/tabs/actions.rs` (`nav_surface` dispatch "looks nearby") or `incoming.rs`/`react.rs` for hooks that already exist.
**Why it's wrong:** `arch-check.mjs` Rule 8 hard-fails on `> 800` lines with **no exceptions** (`arch-check-exceptions.txt` is NOT used for line cap — `file-size-exceptions.txt` only affects `file-size.sh` 1500-line ratchet, not `arch-check` 800 hard cap, `ARCHITECTURE.md:316,323`). Touching `shell/tabs/actions.rs` also violates official-file isolation and upstream-sync minimal surface.
**Do this instead:** use the new/extracted module map (`session_cache.rs`, `focus.rs`, `scroll.rs`, `waterline.rs`, `add_open.rs`, `availability.rs`, `maintenance.rs`, adapter `registry/probe.rs`, Story `workspace_registry/v11.rs`), keep every file ≤760 projected (all projected ≤715 in ledger above), add availability hooks inside `session_reconnected`'s existing `registry_mut` borrow, and leverage Phase 7 `DialogState` generic helpers so maintenance adds **zero** lines to `actions.rs`. `react.rs`, `incoming.rs`, `events/mod.rs`, `sidebar.rs`, `tabs/actions.rs`, `tabs/navigation.rs`, `layout_state.rs` stay **byte-untouched**.

### Anti-Pattern 8: Guardrail footguns — folder-shape prefix families, cursor calls, i18n locale order, clocks, and test attributes
**What people do:**
- Add 3 `session_*.rs` files (or 2 if `session.rs` added) in feature `src/`, or 2+ `workspace_*.rs` when `workspace` is anchored, tripping `folder-shape.mjs` `x_*.rs` rule (`x.rs` or `x/` plus `x_*` family).
- Add `.cursor(Cursor::...)` (e.g. hand cursor on Show more) or `.link(...)`/`.selectable(...)` without updating `cursor-allow.txt`, or put `not_allowed` cursor manually with `.cursor`.
- Add new keys to `zh.json` without `en.json` (or add non-string value to any locale JSON) → `tables-check` fails; or guess plural macro key (`t!` on `.other` instead of `plural!` stem) → build/codegen failure.
- Use `std::time::Instant::now()` / `SystemTime::now()` for 10s/8s/scroll timers → fails `web-clock.ts` and panics on wasm; or use `std::env::var` in feature code → disallowed by `clippy.toml:2`.
- Write `#[test]`/`#[cfg(test)]` or name a file `foo_tests.rs` → `arch-check` Rule 7 fails (`arch-check.mjs:519-522`).
- Add `use crate::*;` in adapter files → `arch-check` Rule 10 fails (`arch-check.mjs:535-538`).
**Do this instead:**
- Use single-word module names or the verified non-anchored single `add_open.rs`/`session_cache.rs` names; keep subfolder helpers in `registry/probe.rs` and `workspace_registry/v11.rs`.
- Never call `.cursor`, `.link`, `.selectable` in feature/adapter code → `scripts/cursor-allow.txt` stays **untouched**. Use `not_allowed` from `opencode-ui` when NotAllowed cursor is needed on disabled leaf controls.
- Add `en.json` + `zh.json` in the **same** edit, string values only, `en` `.one`+`.other` for plural stems and `zh` `.other` (`tables-check.mjs` plural sibling regex `\.(zero|one|two|few|many|other)$` accepts `zh` `.other` once `en` stem has `.one`/`.other`).
- Drive all timers from logical `now: f64` (`poll`/`after_stream` `now`, `tx.clock()`), use `rune::time` only if an Instant is ever needed (not needed at all in pure machines), never `std::time::Instant`/`SystemTime`/`std::env::var`.
- Story/model verification via headless `--playground "Workspaces/Registry" --variant ... --tree ...` observations, real builds, and separated real-host checks — zero `#[test]`/`#[cfg(test)]` anywhere.

### Anti-Pattern 9: Upgrading Story/build evidence into real-host persistence or human-attended visual proof (or mutating `boot` desync when seeding SQLite)
**What people do:** record Story `persists() == false` JSON output as SQLite/localStorage persistence proof; mark `BootedDirty` or theme/RTL/night-sky/Dialog UIA human gates passed from code audit; edit `state` row in SQLite without clearing `boot` table so boot packet restores stale scroll (`03-REAL-HOST-GATE.md:368` initial invalid clamp observation); use two local sidecars as "local + non-local" server scopes (`03-REAL-HOST-GATE.md:154` warns they both map to `ServerScope::LOCAL`).
**Do this instead:** keep three evidence classes explicitly labeled in every SUMMARY/gate table; real native checks use isolated `RUNE_DIRS_ROOT`, clear `DELETE FROM boot` when directly seeding `state` rows (`03-REAL-HOST-GATE` §7 lesson), complete normal quit (`退出`) to flush write-behind, use NUL `hex(key)` and `updated_at`/SHA-256 comparison paired with code write-gate audit (SQL skips same-value updates); non-local scope uses a real separate `opencode serve --port <port>` HTTP server key; label agent UI-driving as `real-host evidence with synthetic-attendance caveat` and keep genuine human visual/keyboard/HIST attendance items `pending (manual/human-attended)` until attended.

---

## Integration Points

### External Services & Official Platform Primitives (Used Read-Only / Via Public APIs — Never Modified)

| Service / Primitive | Location (verified) | Integration Pattern | Gotchas to Avoid |
|---|---|---|---|
| Registry storage (`opencode.global.dat` namespace) | `crate::storage::{json, set_json, is_ready, boot_packet}` (`workspace/registry.rs:283-297`); keys `storage_key(scope)` = `"workspace-registry.v1"` local, `"<scope>\0workspace-registry.v1"` non-local via `SCOPE_SEPARATOR` (`host.rs:136-145`) | Per-scope `Phase` hydration gate `Waiting → Booted → BootedDirty → Ready`, writes only when `persists()` and value changed (`StoragePort::write_json` returns `()` — P1/D6 no disk-failure rollback promise) | Write-behind ~2s on native — real-host checks need normal complete quit; `boot` table holds boot cache — clear `boot` when directly seeding `state` in SQLite (`03-REAL-HOST-GATE` §7 lesson); Web flushes on `pagehide`/`visibilitychange`; zero storage calls when mode off or `persists()==false` |
| Folder picker (native + remote) | `crate::projects::remote_picker::pick_settling` (`workspace/registry.rs:299-317`, `workspace/projects.rs:56-65`) | Existing `WorkspaceRegistryHost::pick_folder` pushes `(token, Option<String>)` into `State::picked_queue()`; feature `drain_picked` matches `pending_picks` token + scope + generation | Cancel pushes `(token, None)` — complete no-op; never call official project registration writes (`REG-06`); stale tokens pruned on scope switch (`prune_pending_picks`) |
| Official open session | `App::open` (`session/meta/open.rs:326`) via `with_server` + `clear_home_search(false)` (`workspace/registry.rs:323-331`); `open_with_mode` calls `focus_opened_entry` (`open.rs:525`) | Feature `host.open_session(server, session.id, tx)` with **raw session id** (`session.id`, not `uid`) | `open` initiates page load asynchronously (`Opening` page machine when transcript not warm — `open.rs:385-408`); synchronous `bool` return reports dispatch acceptance on matching server, not future network page-load result; page failures are handled by official `open`/`LookupMissing` flows without dialogs from us |
| Official open draft (`open_draft_in`) | `impl ProjectsHost for App::open_draft_in` (`workspace/projects.rs:307-337`) | Reuses current `Route::Draft` tab (updates directory via `set_draft_project` / `set_server`) or switches server + `new_draft_tab`; sets `composer.focused` when `auto_focus_composer(tx)` & not `location_missing` | On `Route::Draft` branch it sets `composer.focused` flag but does not call `tx.focus("prompt")` and `reveal_draft` is a no-op on `NavSurface::Registry` (`list.rs:136-140`) → follow with `host.focus_composer` for guaranteed input focus; `new_draft_tab` sets `composer.focused` when `!fixture_run.stage.is_some()` (`tabs/actions.rs:498`) |
| Official composer/dock focus | `App::focus_session_entry` (`session/timeline/question.rs:109-156`) | New `WorkspaceRegistryHost::focus_composer` → `let _ = self.focus_session_entry(true, tx.focus_visible(), tx);` | Respects `auto_focus_composer` touch policy, active permission/question dock priority, `location_missing` replacement, and `fixture_run.stage` (`StageHeld` in Story — so Story never proves prompt focus landing) |
| Server client resolution for probe | `crate::servers::registry::list` + `crate::servers::registry::server_for(&e.conn)` (`workspace/servers/registry.rs:543-569`, `pub mod registry` in `servers/mod.rs:17`); sidecar fallback `crate::servers::runtime::own_server()` (`runtime.rs:201`) | `server_for` builds/reuses authenticated `Server` with `.with_scope(key)` and `.with_remote_files()` for non-local servers (exact connection folder picker and probes use — `registry.rs:541` doc) | Do not use `App::job_async` for probes of a specific `ServerKey` — `job_async` binds `Source::Live`'s server handle (`jobs.rs:314`), which can mismatch a specific scope if checkout changed; resolve `Server` explicitly by `request.server` and spawn with `opencode_kit::async_task::spawn_boxed_background` |
| `/api/fs/list` client | `opencode_kit::servers::fs::list_server_dir` (`crates/opencode-kit/src/servers/fs.rs:274-281`) | `list_server_dir(&client, None, &dir, true)` — streaming bytes decoder, `fresh=true` negative-cache bypass, 15s HTTP `LIST_TIMEOUT` | `RequestError::Status(404)` carries only status (tag dropped in `RequestError::from` `probe.rs:435-456`) — acceptable because `/api/fs/list` declares only `FileNotFoundError` 404 (`fs.ts:56`, `handlers/fs.ts:40-43`); never pass `Some(row_dir)` as `location` |
| Async background spawn (native + wasm32) | `opencode_kit::async_task::spawn_boxed_background` (`crates/opencode-kit/src/async_task.rs:203,211`) | Runs `BoxFuture<'static, ()>` on `rune_core::task` background pool natively (`block_on_fast` parks worker threads between polls) and `spawn_local` on wasm32 | Returns `std::io::Result<()>` — handle `Err` by immediate `Inconclusive` completion so feature slot never leaks; never capture `Rc`/`RefCell` inside future (only `Server`, `String`, `deliver`) |
| Off-thread → UI-thread completion delivery | `App::deliverer()` (`workspace/lifecycle/jobs.rs:427-442`), `App::later()` (`:415`), `drain_window_jobs` (`:577-608`), `jobs.poll` at `INGEST_PAGES` (`kernel.rs:514`) | `deliverer` pushes `Apply` into window-scoped `window_tx` (survives checkout swaps — `jobs.rs:262`) and calls `waker`; `jobs.poll` applies on UI thread before `DERIVE_TIMELINE` | `Apply` must be `Send` — capture only `ProbeCompletion` (all `String`/`u64`/enum — `Send`), not `Rc`; `complete_probe` guards `registry_enabled` + `active_scope` + per-row `attempt`; Story fixture uses `app.later` to stay deterministic and avoid threads |
| Reconnect & SSE hooks | `incoming.rs:215` `crate::registry::on_reconnected(s)`; `react.rs:346` `crate::registry::on_session_event(self, ty, data, sid)` | Existing adapter functions forward to feature `session_reconnected` / `session_event`; no edits to `incoming.rs` or `react.rs` | `on_session_event` `StreamEvent.session_id` is `data["sessionID"]` (`events/mod.rs:232`) — adapter resolves `form.created` sid from `data["form"]["sessionID"]` and maps activity child sid via `s.root_of(sid)` |
| Kernel overlays & Escape/focus stack | `builder.register_overlay(OverlayRegistration)` (`workspace/registry.rs:513-543`), `AppOverlays::{on_overlay_opened, on_overlay_closed}` (`kernel.rs:205-215`) | 3 feature overlays in `layer::ACTION_DIALOG` (`Rename`, `Remove` `.above(Rename)`, `MaintainExpanded` `.above(Remove)`), `.with_dismiss` → `cancel_dialog` | Pass `None` as `return_focus` to `on_overlay_opened` and use `cancel_dialog` validated `tx.return_focus` (`03-REVIEW` WR-03 fix); `.with_is_open` gated on `registry_mode(s)` so overlays never render when mode off |
| Lifecycle scheduler & keyed wakes | `builder.schedule`, `builder.add_setup`, `builder.add_close` (`CloseFn<S> = fn(&mut S)` `scheduler/types.rs:48`), `rune::Tx::{wake_at_key, cancel_wake}` | `poll` at `INGEST_HYDRATE`, `after_stream` at `DERIVE_TIMELINE` with `.after_all(&["tick.stream", "jobs.poll"])`; single static `WakeKey` per timer machine per window | `add_close` closure receives no `Tx` → do pure state cleanup/generation bump there; never add `.after("workspace_registry.after_stream")` on an `INGEST_*` system (cross-stage backward edge → `KernelBuilder::build()` panic) |

### Internal Boundaries

#### `WorkspaceRegistryHost` — Exact Object-Safe Method Surface After v1.1 Changes

`WorkspaceRegistryHost: AppEnv + AppFeedback + AppOverlays + 'static` (`host.rs:84`). Object safety check: every method has no generic type parameters, uses `Self` nowhere in argument/return position except `registry(&self) -> &State` (concrete `State`), and takes/returns concrete owned types or borrowed slices/`&` refs — `&dyn WorkspaceRegistryHost` and `&mut dyn WorkspaceRegistryHost` remain dyn-compatible. `AppEnv` supertrait provides `clock() -> f64`, `now_ms() -> i64`, `now_minute_ms() -> i64`, `persists() -> bool`, `is_live() -> bool`, `active_session_id() -> Option<&str>`, `reduced_motion() -> bool`, `waker()` (verified `crates/opencode-kernel/src/host.rs:7-81`, implemented for `App` at `apps/desktop/src/kernel.rs:177-196`). `AppFeedback` provides `toast_say`/`toast_succeed`/`toast_fail` (`host.rs:84-88`) and `AppOverlays` `on_overlay_opened`/`on_overlay_closed` (`:91-94`).

| Trait method (signature) | Status | `App` adapter implementation (`apps/desktop/src/workspace/registry.rs`) | Story / fixture (`App` with `persists()==false`) |
|---|---|---|---|
| `registry(&self) -> &State` / `registry_mut(&mut self) -> &mut State` | Existing unchanged | `slots.get` / `slots.get_mut(&WORKSPACE_REGISTRY)` | Same (`slots.get` used for all read paths and non-visual `RefCell` borrows so slot version never bumps on them) |
| `host_platform() -> HostPlatform`, `active_scope() -> ServerScope`, `active_server() -> ServerKey`, `registry_enabled() -> bool` | Existing unchanged | Existing (`HostPlatform::current()`, runtime active scope/key, `registry_mode`) | Same (Story `reset` sets `settings.new_navigation.mode = Registry` so `registry_enabled()` true) |
| `storage_ready()`, `storage_boot_readable()`, `storage_read_json(...)`, `storage_write_json(...)` | Existing unchanged | Existing (`crate::storage`) — called **only** inside `hydrate_scope`/`apply_change` gated on `persists()` (except `storage_ready`/`storage_boot_readable` read in `hydrate_scope` only after `if !persists` early branch — verified `lib.rs:65-78` checks `persists` at line 65 before any storage helper at lines 77-78!). Note `hydrate_scope` lines 65-75 non-persist branch returns before touching `storage_ready()` — preserve that exact guard order | `persists()==false` → never called; Story `install` bypasses storage entirely |
| `pick_folder(&mut self, server: &ServerKey, title: String, token: u64, tx: &mut Tx)` | Existing unchanged | Official `remote_picker::pick_settling` → `State::picked_queue()` | Story triggers call `apply_picked_directory` directly (picker UI cannot run headlessly); feature still exposes `add_folder` unchanged for interactive Story manual pick |
| `open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx) -> bool` | **Return type `()` → `bool`** (body otherwise unchanged; only caller ignoring result `actions.rs:634` compiles unchanged because plain `bool` is not `#[must_use]`) | `<Self as crate::projects::ProjectsHost>::open_draft_in(self, server, directory, tx); true` | Same on fixture `App` — updates fixture route/tabs/draft directory in memory; Story reports those state changes with `persists()==false` label |
| `open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx) -> bool` | **Return type `()` → `bool`** (`row_view.rs:106` ignores return — compiles unchanged) | Keep body (`with_server` + `clear_home_search(false)` + `s.open`) and return `true` at end (add early `false` only if server not resolvable in runtime — `with_server` already no-ops if missing; check `crate::servers::runtime::listed()` or simply return `true` after dispatch for minimal change — recommend minimal: return `true` after dispatch and let `add_open` pre-verify `active_server == server`) | Row click in embedded Story sidebar works against fixture session ids; Story does not claim network page-load completion |
| `focus_composer(&mut self, tx: &mut Tx)` | **New** (give default empty body `{}` in trait OR required — recommend required or default `{}`; `App` implements explicitly) | `let _ = self.focus_session_entry(true, tx.focus_visible(), tx);` | `focus_session_entry` returns `StageHeld` in Story stage → safe no-op on focus, `add_open` still records `Opened` because `open_draft_in` succeeded. Real-host verifies prompt focus |
| `focus_open_tab(&mut self, tab_id: &str, tx: &mut Tx)`, `open_tabs_snapshot(&self) -> Vec<OpenTabInfo>` | Existing unchanged (`OpenTabInfo` struct unchanged — `title` now unused by feature view but keep field for minimal churn, or leave as-is) | Existing | Existing |
| `session_stamp(&self, server: &ServerKey) -> u64`, `session_rows(&self, server: &ServerKey) -> Vec<RegistrySession>` | Existing signatures unchanged (only `session_rows` mute lines refactored to shared `RegistryStatusCandidates::project(..., muted)` for IN-02 — identical output) | Existing; `session_stamp` still hashed by `registry::stamp` only when `has_expanded_rows` (now `open`-aware) | Feature fixture seed helper `seed_sessions_for_fixture` lets Story install deterministic `RowLoad::Loaded` rows directly in `SessionStore` so Story sidebar preview doesn't depend on real HTTP session list |
| `probe_directory(&mut self, request: ProbeRequest, tx: &mut Tx)` | **New** (`ProbeRequest` owned struct keeps args count small & object-safe; `tx` kept per `pick_folder` convention — adapter uses `app.later`/`deliverer` so `tx` may be unused with `_tx` name if unused; use `let _ = tx;` or name `_tx` to avoid unused warning under clippy `-D warnings`!) | Delegates to `probe::start(self, request)` (`probe.rs`) — background `list_server_dir` + `deliverer` `complete_probe` | `!self.is_live()` branch in `probe::start` delivers `Inconclusive` via `app.later` — no threads/fs/network. Note `tx` param unused if unused → name `_tx` in trait declaration (`fn probe_directory(&mut self, request: ProbeRequest, _tx: &mut Tx);` — trait param names don't constrain impl names) |
| `open_context_menu(...)`, `dismiss_registry_menu(&mut self, tx: &mut Tx) -> bool` | Existing unchanged | Existing | Existing |

#### Component / Module Communication Matrix (No Cross-Feature Imports)

| Caller module → Callee module | Call type | Direction / dependency rule |
|---|---|---|
| `view.rs` / `row_view.rs` / `dialog.rs` → pure `state`, `waterline`, `availability` (via `State` getters), `focus`, `actions`/`maintenance`/`waterline` action fns | Read-only `&State` getters + UI event closures calling feature action fns with `(&mut H, &mut Tx)` | Views never touch `storage_*` or `SessionStore` mutation directly; views never call `host.session_rows` |
| `lib.rs` `poll` / `after_stream` → `availability`, `sessions`, `waterline`, `add_open`, `scroll`, `focus` edge fns | Sequential orchestrator calls passing `&mut dyn WorkspaceRegistryHost`, `now: f64`, `&mut Tx` | Single orchestrator per stage — internal fixed order documented in Pattern 4 (availability → flush_loads → spelling → waterline lift → add-open → scroll → focus). Pure `step` fns called inside each module's edge runner, never called directly by `view` during render except pure read-only helpers (`visible_len`, `remaining_hidden`, `required_waterline`) |
| `maintenance.rs` / `add_open.rs` → `actions` `pub(crate)` helpers (`apply_change`, `is_current`, `add_folder_in`, `cancel_dialog`, `close_dialog_without_focus`) | Direct crate-internal fn calls | Keeps `actions.rs` from growing maintenance/add-open bodies (those live in their own modules) |
| `sessions.rs` ↔ `session_cache.rs` | `sessions.rs` `pub(crate) use crate::session_cache::SessionStore;` re-export + `use crate::session_cache::{RowLoad, ReloadState};` | `session_cache.rs` never imports `sessions.rs` (one-way dependency → zero module cycle) |
| `focus.rs` / `scroll.rs` → `state::{State, ScopeState}` types + `view` key helpers (`workspace_header_key`, `scroll_key`, `session_elem_key`) | `focus.rs` defines `SessionFocusRestore` (re-exported `pub(crate) use` in `state.rs` for compatibility); `scroll.rs` implements `impl State` inbox methods (same crate — allowed) | `state.rs` uses types from `focus`/`scroll` (`ScopeState` fields) while `focus`/`scroll` reference `ScopeState`/`State` fields via `&State` — Rust module items are order-independent within a crate, so mutual type references between sibling modules compile fine (no crate cycle). Keep it clean by having `focus.rs` take `&dyn WorkspaceRegistryHost` and read `scope_state.focus_restore` field |
| Adapter `workspace/registry.rs` + `registry/probe.rs` → feature `opencode_feature_workspace_registry::*` | Feature public exports only (`pub mod` / `pub use`) | Adapter never reaches `pub(crate)` items — Story is also outside feature crate, so **any type/function Story touches directly must be `pub`** (and reachable via `pub mod` or `pub use` in `lib.rs`) |
| Feature → other `features/*` crates | **NONE** (enforced by `arch-check` Rule 2 transitively via `cargo metadata`) | Status/menu/dialog/open helpers used are `opencode-ui`, `rune-kit`, `rune-theme-opencode`, `opencode-kit`, `opencode-i18n`, `opencode-kernel` — all already in feature `Cargo.toml` |

**Exports for Story (`lib.rs` / `pub` visibility checklist for planners):**
Story (`apps/desktop`) can only call `pub` items on `opencode_feature_workspace_registry`:
- Already `pub` and reusable: `install`, `WorkspaceRegistry`, `RegisterResult`, `WorkspaceEntry`, `RegistrySession`, `RegistryStatus`, `RegistryStatusCandidates` (`status` module also `pub mod`), `time`, `path` helpers, `HostPlatform`, `State` methods `get`, `picked_queue`, `rename_dialog_open`, `remove_dialog_open`, `open_context_menu` etc., `add_folder`, `register`, `remove`, `rename`, `reorder`, `set_expanded`, `set_scroll_top`, `view::sidebar` (via `pub mod view`).
- New `pub` exports needed for Story & adapter (`lib.rs` re-export list):
  - `pub mod waterline;` with `pub use` or direct paths: `waterline::{WaterlineState, RowWaterline, WaterlineEvent, WaterlineEffect, waterline_step, required_waterline, next_watermark, remaining_hidden, visible_len, show_more}` (`show_more(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64, dir_key: &str) -> bool` public — Story triggers can call directly!).
  - `pub mod add_open;` with `add_open::{AddOpenState, AddOpenEvent, AddOpenEffect, add_open_step, apply_picked_directory, ADD_OPEN_TIMEOUT_SECS}` (`apply_picked_directory` `pub`).
  - `pub mod availability;` with `availability::{Availability, RowProbe, AvailabilityState, AvailabilityPass, AvailabilityEvent, AvailabilityEffect, availability_step, complete_probe, seed_availability_for_fixture}` (`complete_probe(host: &mut dyn WorkspaceRegistryHost, completion: ProbeCompletion, tx: &mut Tx) -> bool` `pub` — adapter `probe.rs` calls it from `Apply`!). `RowAvailability` naming: use single name `Availability` (`Available`/`Unavailable`) exported from `availability` (don't clash with `AvailabilityState`/`AvailabilityEvent` — distinct names, no conflict).
  - `pub mod scroll;` — pure types `pub` for Story trace tables: `ScrollState` (`pub` struct — note current `state::ScrollState` is `pub(crate)`; making new `scroll::ScrollState` and `ScrollPhase`, `ScrollInput`, `ScrollEvent`, `ScrollEffect`, `scroll_step` `pub` lets Story drive pure scroll traces directly without host access!). `scroll_step` `pub fn scroll_step(state: &mut ScrollState, event: ScrollEvent) -> Vec<ScrollEffect>` — pure, self-contained, zero `ScopeState` dependency (pass scope in `drain` edge, not inside `ScrollState`!). Keep `ScrollEvent`/`ScrollEffect` fields/types `pub` so external Story crate can construct them and match returned effects! (Important: `pub fn` cannot expose `pub(crate)` types in signature without `private_interfaces` warning — make all types appearing in public `step`/Event/Effect signatures `pub`.)
  - `pub mod maintenance;` with `maintenance::{orphan_expanded_count, clean_orphan_expanded, open_maintenance_dialog, confirm_maintenance}` `pub` and taking `&mut dyn WorkspaceRegistryHost` (or `&dyn` for count) — pure `maintenance` types `pub` where in signatures. Also `State::maintenance_dialog_open(&self) -> bool` `pub` (like `rename_dialog_open`).
  - `pub mod focus;` (or `pub(crate) mod focus;` if Story doesn't call focus internals — Story can observe `focus` via pure trace only if `pub`; making `focus` module `pub` with `pub` pure types `SessionFocusRestore`/`FocusFrame`/`SessionFocusEvent`/`SessionFocusEffect`/`session_focus_step` lets Story render a 1.5s focus-window deterministic trace table too — `FocusFrame` has `&'a [String]` and `Option<&'a str>` lifetimes — construct local `String`/`Vec` buffers on stack in Story `view` and pass refs into `FocusFrame` -> compiles cleanly! Note `FocusFrame`/`SessionFocusEvent` must be `pub` with `pub` fields to construct from Story crate — currently fields are `pub(crate)` (`state.rs:159-166`), so either make fields `pub` in `focus.rs` OR simpler: `FocusFrame` provide `pub fn new(...)` constructor or keep Story focus trace at module-internal tests? No tests allowed — provide `pub` fields on pure DTO structs (`FocusFrame` fields `pub`, `SessionFocusRestore`/`Event`/`Effect` `pub`) — clean public pure machine API, zero harm, `forbid(unsafe_code)` unaffected. Recommend making pure machine DTO fields `pub` so Story trace tables can construct them directly without wrapper boilerplate.)
  - `ProbeRequest`, `ProbeOutcome`, `ProbeCompletion` `pub` in `host.rs` and re-exported from `lib.rs` `pub use host::{...}` alongside existing `ContextMenuPick, OpenTabInfo, ...`.
  - Pure orphan methods `orphan_expanded_keys` / `remove_orphan_expanded_keys` on `WorkspaceRegistry` `pub` (model methods are already `pub`).

### Modified vs Untouched Official / Adapter Touchpoints

#### Files Modified (Complete Allowed List for This Architecture)

| File | Domain | Exact nature of change |
|---|---|---|
| `packages/desktop/features/workspace-registry/src/{state.rs, lib.rs, actions.rs, host.rs, model.rs, project.rs, sessions.rs, row_view.rs, view.rs, dialog.rs, status.rs}` | Feature crate (existing files) | Changes detailed in Component Responsibilities and Patterns 1–5 above. `path.rs` and `time.rs` untouched. `model::remove` and ordinary remove actions untouched |
| New feature modules: `focus.rs`, `session_cache.rs`, `scroll.rs`, `waterline.rs`, `add_open.rs`, `availability.rs`, `maintenance.rs` | Feature crate (`src/*.rs`, flat) | New focused modules keeping every file ≤760 target (projected ≤745 max) |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | Thin adapter (domain folder `workspace/`) | `mod probe;`, `sync` `now`, WR-02 bridge (`on_session_event`), `on_reconnected` guard, `open_session`/`open_draft_in` `bool` return, `focus_composer`, `probe_directory`, `session_rows` `project` mute helper, maintenance overlay registration, `after_stream` schedule + `add_close`, `reveal` `&mut App` |
| `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` | Thin adapter (submodule of `registry.rs`, no `mod.rs` needed) | Non-blocking probe transport runner (`start`) only — no business rules beyond outcome mapping |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | Story/fixture adapter for `App` | `mod v11;`, append variants 7..11, append variant-guarded keys, delegate `reset`/`view` extras to `v11`, embed real `crate::registry::view` preview for UI variants, IN-02 shared `project` labels |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` | Story v1.1 helper submodule | Seed builders, deterministic pure `step` trace panels, variant-guarded `fn(&mut App, &mut Tx)` key handlers, `maintenance_card` preview composition |
| `packages/desktop/crates/opencode-i18n/locales/rune/en.json` and `zh.json` | i18n catalogs | Add the 10 `en` keys and 8 `zh` keys listed in Pattern 5C table (other 60 locale JSONs untouched) |
| `.planning/milestones/...` review/UAT/gate records (`04-REVIEW` disposition / `04-UAT.md` reconciliation note / `03-REAL-HOST-GATE.md` appended cross-reference section / new v1.1 phase artifacts under `.planning/phases/06-...`..`12-...`) | Planning & evidence records only (Phase 12 single owner) | Append-only / clearly labeled supersession reconciliation — never rewrite v1.0 historical observations as new evidence; mark A-1 strip rows superseded by `261229-w80`, correct stale `.planning/phases/...` paths to `.planning/milestones/v1.0-phases/...` in new reconciliation notes, keep human items `pending (manual/human-attended)` |

`stories/order.rs` and `stories/shell/mod.rs` and `apps/desktop/src/kernel.rs` and `apps/desktop/src/exports.rs` and `packages/desktop/Cargo.toml` and feature `Cargo.toml` and `apps/web/Cargo.toml` require **zero** edits (feature already registered as `RegistryFeature` in kernel, exported in `exports.rs`, workspace member and app dependency already declared, Story path `"Workspaces/Registry"` already ordered). Verify `RegistryFeature` registration in `kernel.rs` with grep during Phase 6 baseline (`b.with_feature(&crate::workspace::registry::RegistryFeature)` or `crate::registry::RegistryFeature` — already active in v1.0 since `workspace_registry.poll` runs today; no change needed).

#### Already-Wired Files Intentionally Left UNTOUCHED (With Proof and Line Counts)

| File (exact measured lines) | Why no edit is needed |
|---|---|
| `apps/desktop/src/session/events/react.rs` (612) | Already calls `crate::registry::on_session_event(self, ty, data, sid)` at `:346` before notifications/status blocks. WR-02 sid/root mapping is done inside adapter `on_session_event`. WR-01 needs **no** `note_tab_titles()` hook because Open tabs strip is gone and session row titles flow via `SessionStore` + `session_stamp` when expanded |
| `apps/desktop/src/session/events/incoming.rs` (762) | Already calls `crate::registry::on_reconnected(s)` at `:215` inside `Incoming::Reconnected` `message` handler (and `reply` `Incoming::Reconnected` delegates to `message` at `:664-668`). Availability reconnect re-probe hangs off `session_reconnected` |
| `apps/desktop/src/session/events/mod.rs` (688) | `StreamEvent` and `apply_event_shared` (`:232`, `:392-397`) untouched — adapter bridge resolves nested sid from `data` passed into `on_session_event` |
| `apps/desktop/src/shell/view/sidebar.rs` (677) | `NavSurface::Registry` stamp arm at `:290` and view arm at `:489` already dispatch to `crate::registry::{stamp, view}` and `NavSurface` computed from `registry_list()` at `tabs/actions.rs:771` |
| `apps/desktop/src/shell/tabs/actions.rs` (**800 — at cap**) | Official file at hard line ceiling; `nav_surface`/`nav_order` `Registry` arms already at `:771,780`; `root_of` at `:268` used read-only by adapter |
| `apps/desktop/src/shell/tabs/navigation.rs` | Calls `crate::registry::{nav_order, reveal, unread_uids}` at `:128,188,249,414` — adapter keeps those fn names, and changing `reveal` `s: &App` → `s: &mut App` is call-compatible because both call sites (`navigation.rs:249` in `commit_navigation(&mut self)` and `notifications.rs:393` in `&mut self` method) already pass `&mut App` |
| `apps/desktop/src/shell/nav/layout_state.rs` | `sync_tab_layout` already calls `crate::registry::sync(self)` at `:348`; adapter `sync` keeps signature `pub(crate) fn sync(s: &mut App)` |
| `apps/desktop/src/workspace/system/notifications.rs` | Calls `crate::registry::reveal(self, &key, tx)` at `:393` inside `&mut self` method — compatible with `&mut App` parameter without editing `notifications.rs` |
| `crates/opencode-kernel/src/slots.rs`, `crates/opencode-i18n/**` code, `crates/opencode-kit/**` code, `crates/opencode-ui/**` code | Kernel slots, i18n macros/codegen, kit `/api/fs` and `async_task`, and `opencode-ui` `not_allowed`/`DialogSize`/`sized_modal`/`not_allowed` already provide every primitive needed |
| `scripts/cursor-allow.txt`, `scripts/file-size-exceptions.txt`, `scripts/folder-shape-exceptions.txt`, `scripts/arch-check-exceptions.txt`, `features/tick-cadence/**` skip tables | No new `.cursor`/`.link`/`.selectable` calls; no file-size/folder-shape/arch exceptions needed or allowed to grow; unflagged feature polls behave identically to today |
| `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md`, `requirement.md`, reference images | Read-only baseline documents (explicit constraint) |

#### Forbidden Files / Surfaces (Must Not Be Touched)

- `packages/core/**`, `packages/protocol/**`, `packages/server/**`, `packages/schema/**`, `packages/tui/**`, `packages/client/**`, `packages/ui/**` (SolidJS/web UI package — Rune UI crate is `packages/desktop/crates/opencode-ui` and is also untouched).
- Pinned `anomalyco/rune` git revision or `[patch]` entries in `packages/desktop/Cargo.toml` (`arch-check` Rule 11 enforces single rev) and any source under Rune checkout.
- Official Tabs/Sessions/Projects/state machines: `shell/navigation/**` (`source.rs`, `row.rs`, `list.rs`, `view_model.rs`), `shell/tabs/actions.rs`, `shell/tabs/navigation.rs`, `shell/view/sidebar/**` (project heads, selection, pinned area), `features/projects/**` (including `open_draft_in` — only call it through host), `features/settings/**` (SET-02 already shipped; no new settings fields/values), official session DB/schema (`session_v2`, `project`, `project.name`, `project.icon`), official `Write`/`Request` protocol (`Request` enum has no directory-list request — we deliberately do NOT add one because Protocol/Server/Core are off-limits and `/api/fs/list` is already served).
- No `Ungrouped` groups, no cold-start auto-open (UI-06 only on user-initiated Add flow — never on `hydrate_scope`/`install` startup), no `Show less` button, no waterline persistence, no cursor pagination, no child sessions listed as rows, no `fs.realpath`/symlink alias merging, no migration of Electron `workspace-sidebar-ui.v1`/`drafts.sqlite`, no third-party deps, no `unsafe` (`#![forbid(unsafe_code)]` kept), no `#[test]`/`#[cfg(test)]`.

### Suggested Build Order (Phases 6–12)

**Sequencing principles (logical and file-level):**
1. **WR-04 stamp storm must die first (Phase 6):** until `poll_focus_restore` stops calling `registry_mut()` twice per frame, `registry::stamp` changes every frame and every "stamp invalidation only when X changes" assertion for UI-05/UI-06/REG-10 is unmeasurable and broken.
2. **Shrink hot files before adding features (Phases 6–7):** `sessions.rs` is at 789 (11 headroom) and `state.rs` at 717 before additions. Moving `SessionStore` → `session_cache.rs`, `SessionFocusRestore` → `focus.rs`, and `ScrollState` → `scroll.rs` drops them to ~505 / ~490 / ~155 (`row_view.rs`) before feature phases touch them. Doing `DialogState` generic helpers and no-op-free `apply_change` in Phase 7 means Phase 11 maintenance touches **zero** `actions.rs` lines.
3. **REG-10 `open` predicate before UI-05 and UI-06 (Phase 8 before Phases 9–10):** REG-10 introduces `open = expanded && !unavailable` in `row_open`, `view` content/`nav_order`/`has_expanded_rows`/`flush_loads` lazy-load set. Landing REG-10 first means UI-05 waterline slices *inside* `if open` blocks and `nav_order` and UI-06 readiness/`RowLoad` checks use the final `open` semantics without two rewrites.
4. **UI-05 before UI-06 (Phase 9 before Phase 10):** UI-06 `OpenRecent` opens `sessions.first()` (index 0 — always within waterline), `after_stream` runs `add_open::poll` after `waterline::poll_lifts` so selection lift and row cache are settled before opening, and waterline focus/`nav_order` work is already in place when auto-open triggers selection changes. (UI-05 and UI-06 are logically independent enough to swap order if product priority prefers A10 earlier — both orders build cleanly if sequential; only parallel worktree execution would conflict on `lib.rs`/`state.rs`/`view.rs`.)
5. **Orphan maintenance independent of features (Phase 11, swappable with Phase 9 or 10 in sequential schedule):** depends only on Phase 7 `DialogState` helpers and `model` pure methods. Keeping it after feature phases avoids interleaving `view.rs`/`lib.rs` edits; sequential phases on one branch have no cross-phase merge conflicts.
6. **Within-phase parallel waves must never share a file and must compile at wave boundary:**
   - **Wave 1 (parallel):** pure self-contained machine modules (new files only — `state.rs` types NOT referenced inside pure core!), plus i18n JSON additions (`en.json`/`zh.json` in one task — never two tasks editing `en.json` concurrently!). Pure modules written in Wave 1 either (a) are not yet declared with `mod` in `lib.rs` so rustc ignores them during Wave 1 build (zero `dead_code` errors, guaranteed Wave 1 green build because no tracked source file changed), or (b) if `lib.rs` `pub mod` declaration is added, `lib.rs` edit is owned by ONE task and types are `pub`. Option (a) — pure files created in Wave 1, wired into `lib.rs` in Wave 2 — is simplest and 100% compile-safe.
   - **Wave 2 (sequential single wiring task or non-overlapping single-owner hot files):** one integration task owns `state.rs` + `lib.rs` + `host.rs` (declares modules, adds `ScopeState` fields, wires `poll`/`after_stream`/orchestration order), and a second non-overlapping task in same wave can own `view.rs` + `row_view.rs` + `dialog.rs` **only if** interfaces with Wave 1/`state.rs` are fixed up front — safest default is **one wiring task per feature phase** (wiring diffs are ~100–180 lines total with exact steps specified in PLAN.md) followed by a disjoint **Wave 3** with Story files in one task and adapter `probe.rs`/docs in another (adapter `workspace/registry.rs` edited in Wave 2 wiring task so Wave 3 Story only touches Story files → zero overlap).
   - **Wave 4:** verification & build/check evidence (feature check/clippy, desktop check/build, guardrails 14/14, web `-Check` + `web-clock`, Story headless runs) — never run concurrently with source-editing tasks.

#### Cross-Worktree Parallelism Note (Only If Orchestrator Uses Worktrees)
- Sequential phases on branch `workspace-registry-v2` are the default GSD flow and have no merge-conflict risk.
- If roadmapper chooses parallel workstreams/worktrees: **never** run Phases 6–11 concurrently as whole worktrees — they all touch `state.rs`, `lib.rs`, `view.rs`, `workspace/registry.rs`, `en.json`/`zh.json`. Instead parallelize only **explicitly file-partitioned lanes**: e.g. Lane A = pure feature modules (`waterline.rs`/`add_open.rs`/`availability.rs` pure cores), Lane B = adapter `probe.rs` + `workspace/registry.rs`, Lane C = `en.json`/`zh.json` + Story `v11` prep — and merge serially through one integration owner. Simplest and safest recommendation: **sequential phases 6 → 7 → 8 → 9 → 10 → 11 → 12** with parallel Wave 1 pure-module tasks inside phases.

#### Phase-by-Phase Slices

**Phase 6 — Session Cache, Event Bridge & Focus-Restore Tech-Debt Closure (WR-02, WR-03, WR-04, WR-05, WR-06, IN-01, IN-02, WR-01 closure, IN-03 verified disposition)**
- **Why this phase first:** WR-04 is actively invalidating `sidebar-contents` on every frame whenever Registry mode is on (`poll_focus_restore` called from `poll` at `INGEST_HYDRATE` every frame → 2 `registry_mut()` calls per frame → `slots.version` bumps → stamp changes). Fixing it before adding features is mandatory for X-01 and for measuring any later stamp isolation. Also `sessions.rs` (789) and `state.rs` (717) get immediate headroom relief.
- **New files:** `session_cache.rs` (~370 lines), `focus.rs` (~430 lines).
- **Modified files (projected end lines):**
  - `sessions.rs` (~505): extract `RowLoad`/`ReloadState`/`SessionStore` to `session_cache.rs`; drop `attempt` field & `next_attempt` counter (eliminates `let _ = attempt` IN-01 part); `RowLoad::Requested { stamp, rows }`; WR-03 eviction moved into `session_cache` (`min_by_key` epoch tombstones, `dir_lru` LRU with `protected` `expanded` keys — note in Phase 6 `protected` = `expanded` set from `flush_loads`, updated to `open` in Phase 8 —, `row_index` `IndexEntry { dir, seq }` LRU with 64 hysteresis + `dir_for_session` accessor); WR-05 reconnect branch requests `expanded` (in Phase 6; `open` in Phase 8) instead of `visible` and runs collapsed `Requested` cancellation on reload frames too; WR-06 remove unreachable post-fetch guards (`registry_enabled`/`active_scope`/`active_server` rechecks after `session_rows`, `scope_state.generation`/`store.epoch` rechecks, `current_attempt != Some` check), remove duplicate per-key tombstone re-filter, add synchronous-host doc comment, tighten `needs_work` so non-dirty `Requested` doesn't force work every frame and avoid `registry_mut()` when nothing changed (touch slot once at end only if real changes applied). Keep `session_reconnected`/`session_event` logic intact otherwise.
  - `state.rs` (~480 after focus machine removal): move `SessionFocusRestore`/`FocusFrame`/`SessionFocusEvent`/`WakeDirective`/`SessionFocusEffect`/`session_focus_step` & pure helpers to `focus.rs`; remove `focus_clock`/`focus_user_input` fields and `ScopeState::new` initializers; keep `pub(crate) use crate::focus::SessionFocusRestore;` so `lib.rs` imports keep working.
  - `row_view.rs` (~150): move `SESSION_FOCUS_WAKE_KEY` and focus helpers (`rendered_session_owner` — keep `pub(crate)` or move to `focus` and update callers; grep showed `rendered_session_owner` used only in `row_view.rs` — verify via grep during plan; `visible_directory_keys`, `apply_focus_effect`, `poll_focus_restore`, `row_focus_lost`) to `focus.rs`; keep `.on_focus_change` on session row calling `crate::focus::row_focus_lost` (now `pub(crate) fn row_focus_lost(host: &mut dyn WorkspaceRegistryHost, ...)` non-generic — closure `s: &mut H` coerces). `lib.rs` `SESSION_FOCUS_WAKE_KEY` refs updated to `crate::focus::SESSION_FOCUS_WAKE_KEY`.
  - `lib.rs` (~528): update `focus::SESSION_FOCUS_WAKE_KEY` refs, remove `focus_clock`/`focus_user_input` resets in `clear_disabled_state` and scope-switch loop, update `poll_focus_restore` call path `crate::focus::poll_focus_restore`.
  - `status.rs` (~112) + `workspace/registry.rs` (~580) + `stories/shell/workspace_registry.rs` (~635): IN-02 `RegistryStatusCandidates::project(failed, approval, input, working, unread, muted)` pure helper used by adapter `session_rows` AND Story `status_time_observations` muted scenarios (pass raw `failed=true`/`unread=true` with `muted=true` so Story actually exercises the masking function, plus truthful label explaining adapter preference lookup is outside model helper). Also adapter `on_session_event` WR-02 (mode-off early return, `form.created` sid from `data["form"]["sessionID"]`, `Activity` arm `id: s.root_of(sid).to_owned()`), adapter `on_reconnected` mode-off guard.
  - **Do NOT touch `view.rs` for waterline in Phase 6**, except if `rendered_session_owner` moving affects imports — `view.rs` doesn't call `rendered_session_owner` (only `row_view.rs` does — verified in full read of `view.rs`). So `view.rs` untouched in Phase 6.
- **Hard dependencies:** none (baseline is clean `packages/desktop` per `PROJECT.md:78`).
- **Within-phase waves:**
  - Wave 1 (parallel, disjoint files):
    - Task A: `session_cache.rs` (new) + `sessions.rs` (`pub(crate) use` re-export keeps `state.rs` compiling without touching `state.rs`). Self-contained wave compiles green on its own.
    - Task B: `focus.rs` pure machine types moved (`pub` items so no dead_code even before wiring) — file only (do not edit `state.rs`/`row_view.rs`/`lib.rs` in Wave 1; can create `focus.rs` without declaring in `lib.rs` so Wave 1 compiles green).
  - Wave 2 (sequential tasks):
    - Task C (single owner of hot files `state.rs`, `row_view.rs`, `lib.rs`): finish focus extraction + WR-04 rewrite + re-point imports/calls → run feature `cargo check` + clippy immediately.
    - Task D (disjoint files from Task C if parallel, or sequential after Task C): `status.rs`, `workspace/registry.rs` (`on_session_event`, `session_rows`), Story `workspace_registry.rs` (`status_time_observations` — note `workspace/registry.rs` depends on `status::project` so `status.rs` + `workspace/registry.rs` + Story in one task is cleanest and fast). Task D touches zero files Task C owns → Task C and Task D CAN run in parallel in Wave 2 safely (all cross-references are public `status::RegistryStatusCandidates::project` created by Task D itself and used by Task D's two callers — Task C doesn't touch `status.rs` or `workspace/registry.rs` or Story!). Verify `state.rs`/`row_view.rs` don't call `status::project` — they don't (`status_mark`/`status_label` only in `row_view` unchanged). So Wave 2 can run Task C and Task D **in parallel** with zero shared files!
  - Wave 3: verification (build/check/clippy/guardrails/web-check + Story headless smoke on variants 0 and 6; feature line-count audit `<= 760`).
- **Evidence produced in phase:** build/check class + code-audit dispositions (WR-04 slot version audit showing `registry_mut()` count = 0 on unchanged poll; WR-02 `form.created` sid path and child root mapping code path; WR-03/05/06 line citations; IN-01/IN-02 shared helper; WR-01 and IN-03 code-audit evidence summaries passed to Phase 12 bookkeeping owner). Do not claim real-host pass from build checks — real-host WR-04 stamp idle verification and event/reconnect smoke run in real-host acceptance (can include an early agent-driven native smoke in phase or in Phase 12; record class honestly).

**Phase 7 — Explicit `ScrollState` Machine, 03-IN-03 Late-Growth Retry, Two-Stage Poll Split & No-Op Stamp Helpers (IN-04, 03-IN-02, 03-IN-03, foundation for UI & maintenance)**
- **New files:** `scroll.rs` (~365); `apps/desktop/src/stories/shell/workspace_registry/v11.rs` (created with scroll pure trace section first, ~180 initial — grows in later phases to ≤500 total).
- **Modified files (projected lines):**
  - `state.rs` (~495 after both Phase 6 focus removal and Phase 7 scroll removal + `DialogState` helpers): remove `ScrollState` struct, `ScopeState.scroll: Rc<ScrollState>` → `RefCell<ScrollState>` from `scroll.rs`, `note_rendered`/`take_scroll_restore`/`last_rendered` (also `rendered()`/`clear_rendered()` if `last_rendered` removed — `clear_disabled_state` calls `state.clear_rendered()` at `lib.rs:320` and `hydrate_scope` uses `state.rendered(scope)` at `:120,156` → update those `lib.rs` call sites to use `scroll.observed` and remove `clear_rendered` call from `lib.rs`); add `scroll_inbox: Rc<RefCell<Vec<(ServerScope, ScrollInput)>>>` to `State` (replacing `scroll_sink`); add `DialogState` helper methods (`scope`, `scope_generation`, `return_focus`, `overlay_id` — with `RENAME`/`REMOVE` variants now, `MaintainExpanded` arm added in Phase 11 by extending these 4 small match blocks in `state.rs` only) and `ScopeState::sync_scroll` updated to read `self.scroll.borrow().saved`.
  - `lib.rs` (~535): remove `drain_scroll` (80 lines) and `take_scroll_restore` block from `poll`; add `pub fn after_stream(host, now, tx) -> bool`; move `flush_loads` and `sync_spelling` and `scroll::drain` into `after_stream` in the Pattern 4 order (availability/waterline/add-open slots inserted into `after_stream` in later phases at clearly marked positions); **keep `focus::poll_focus_restore` at the end of `poll` (`INGEST_HYDRATE`)** exactly as proven in 04-02; `hydrate_scope` scroll `Cell` resets replaced by `scroll` machine reset helper (`hydrate_scope` gains `tx: &mut Tx` param so it can apply `ScrollEffect` wake cancels if replacing an active restore — `hydrate_scope` is a private fn in `lib.rs` called only from `poll` at old `lib.rs:433`, so signature change is completely local); `prepare(host, now: f64)` signature change (sole external caller adapter `sync` updated in same phase); `clear_disabled_state` and scope-switch call `scroll` `Disabled`/`Reset` + `tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)` and `close_stale_dialog` uses `dialog.scope()` helper.
  - `view.rs` (~525): remove `note_rendered` call and `Rc<ScrollState>` clone; `on_scroll_offset` pushes `ScrollInput::Observed` with `offset`/`max`/`source` to `scroll_inbox` (capture `Rc` clone of `scroll_inbox`); push `ScrollInput::Rendered` at start of `sidebar` (guarded by `s.registry_enabled()` if adding defense-in-depth early check). `focus_order` unchanged in Phase 7.
  - `actions.rs` (~705–715 after Phase 7 cleanups — great headroom before feature hooks!):
    - `cancel_dialog` and `close_dialog_without_focus` refactored onto `DialogState` helpers (net ~-26 lines).
    - `apply_change` candidate-clone pattern: check `registry_enabled()`, `ensure_scope_exists`, hydrated check first; read current doc via `host.registry()` and clone into `candidate`, apply `candidate.set_scroll_top(scroll_saved)` and `let changed = change(&mut candidate, platform)`; if `!changed` return `false` with **zero** `registry_mut()`; if `changed` commit `candidate` into `scope_state.phase` via one `registry_mut()` and compute `write` JSON, then `storage_write_json` after borrow ends. Also `set_scroll_top` syncs `scroll` machine `saved` via `RefCell` (not `Cell`).
    - `register_in` similar no-op candidate pattern for `AlreadyVisible` reuse (avoids slot bump on duplicate visible add no-op) and make `add_folder_in` `pub(crate)`, `apply_change` `pub(crate)`, `is_current` `pub(crate)` (preparation for `maintenance.rs`/`add_open.rs`).
  - `workspace/registry.rs` (~590): `sync` uses `let now = s.clock(); prepare(s, now)`; register `"workspace_registry.after_stream"` at `crate::tick::stage::DERIVE_TIMELINE` with `.after_all(&["tick.stream", "jobs.poll"])` calling `opencode_feature_workspace_registry::after_stream`.
  - `stories/shell/workspace_registry.rs` (~675): `mod v11;` and append `"Scroll restore & retry"` at variant index **7** (`0..=6` untouched). **Variant index allocation (append-only across phases — never reorder already-present entries so earlier phases' Story scripts and v1.0 indices stay valid):** `0..6` legacy variants unchanged, **7** `"Scroll restore & retry"` (Phase 7), **8** `"Availability"` (Phase 8), **9** `"Waterline"` (Phase 9), **10** `"Add auto-open"` (Phase 10), **11** `"Orphan maintenance"` (Phase 11).
- **Hard dependencies:** Phase 6 (`focus.rs` extraction done — `poll_focus_restore` moved to `focus` module path, `state.rs` smaller).
- **Within-phase waves:**
  - Wave 1: create `scroll.rs` pure core (`ScrollPhase`/`ScrollState`/`ScrollInput`/`ScrollEvent`/`ScrollEffect`/`scroll_step` self-contained — not yet declared in `lib.rs`) — single task (can run parallel with Story `v11` pure trace helper prep if Story doesn't reference undeclared `scroll` yet — keep Story for Wave 3 so it compiles against landed exports).
  - Wave 2: single wiring task (`state.rs`, `lib.rs`, `view.rs`, `actions.rs`, `workspace/registry.rs`, `scroll.rs` edge `drain` section) → feature check/clippy + desktop check.
  - Wave 3: Story scroll traces & variant 7 (`stories/shell/workspace_registry.rs` + `v11.rs`) + run Story headless checks.
  - Wave 4: build/clippy/guardrails/web-check (`web-clock` clean — uses `rune::ScrollSource` and `f64` only).
- **Verification focus:** 03-IN-03 pure Story traces + code audit for byte-identical `99999`/`420` non-overwrite; real-host late-growth/clamp verification scheduled in Phase 12 real-host matrix (or an agent-driven native spot-check recorded as synthetic-attendance real-host if run early — keep class labels separate). G-04-4 focus restoration stage placement is **unchanged** from the verified `af4baad807` tree (`poll_focus_restore` stays in `INGEST_HYDRATE` `poll` and `row_focus_lost` stays on session rows' commit-time `on_focus_change`); a quick native focus smoke is still good hygiene after moving `flush_loads` to `after_stream` (to confirm session row mount timing still pairs cleanly with `SessionFocusRestore`), labeled with its actual evidence class.

**Phase 8 — REG-10 Directory Availability Probe, Unavailable Row State & Restored Linked Clauses (REG-10, UI-02/03/04, ACT-05, Story unavailable fixture, REG-06 nonexistent path clause)**
- **New files:** `availability.rs` (~345 total: pure core ~200 + edge `poll`/`complete_probe`/fixture seed ~145), `apps/desktop/src/workspace/registry/probe.rs` (~165).
- **Modified files (projected lines):**
  - `host.rs` (~185): `ProbeOutcome`, `ProbeRequest`, `ProbeCompletion` `pub` DTOs; `probe_directory` trait method (`_tx` param name to avoid unused warning).
  - `state.rs` (~530): `ScopeState.availability: RefCell<AvailabilityState>` + `ScopeState::new` init; `State::unavailable(&self, scope, dir_key) -> bool` and `State::row_open(&self, scope, dir_key) -> bool` (doc `expanded` && `!unavailable`) `pub` methods; `has_expanded_rows` & `has_visible_time_rows` use `row_open`.
  - `lib.rs` (~580): `pub mod availability;` + `pub use` Probe DTOs from `host`; `after_stream` runs `availability::poll` **before** `flush_loads` (so newly `Available` rows enter `open` set for immediate lazy load in same pass); `clear_disabled_state` and scope-switch call `availability` `Reset`/`Cancel` helpers (inside existing `RefCell` via `registry()` — zero extra slot bump; set `changed` only if visual `unavailable` set changed); `hydrate_scope` fresh document load resets availability pass to `BeforeFirstLoad` when document first created (or `ScopeState::new` default already `BeforeFirstLoad` for new scopes; on re-hydration of existing `ScopeState` after generation bump call `availability` generation reset so `Never`/`Done` first-load policy re-evaluates cleanly — specify `availability::on_scope_hydrated_reset` keeping prior `Done` or resetting `pass = BeforeFirstLoad` with `Done` rows not `Never` so only `Never` re-queued — document exact choice: fresh `ScopeState` starts `BeforeFirstLoad`; subsequent `Ready` hydration does not reset pass (reconnect handles re-probe)).
  - `sessions.rs` (~505): `flush_loads` `open` set built as `doc.expanded(&key) && !unavailable` (via `host.registry().unavailable(scope, &key)` read-only while building set — avoid nested `RefCell` borrow of `sessions` while borrowing `availability` — build `open` set from `phase.document()` + `unavailable()` BEFORE borrowing `sessions` `RefCell`, which current code structure at `sessions.rs:556-576` already does cleanly because `scope_state.sessions.borrow()` happens later at `:588`); `expanded_changed` checks `!unavailable` when `expanded` true (via `host.registry().unavailable`); `session_reconnected` calls `availability` reconnect enqueue helper inside its existing `registry_mut` block (note `availability` is `RefCell` inside `ScopeState` — borrowing `scope_state.availability.borrow_mut()` while `scope_state.sessions.borrow_mut()` also borrowed is fine — distinct `RefCell`s, no aliasing! Just avoid `host.registry_mut()` while holding `RefCell` borrows? `host.registry_mut()` borrows `&mut App` — in Rust `scope_state` reference came from `host.registry_mut().scopes.get_mut` — holding `&mut ScopeState` from `registry_mut()` prevents calling `host` again until `scope_state` borrow ends per NLL! So borrow `scope_state.availability` and `scope_state.sessions` inside the same block using `scope_state` ref and drop before any `host` call — compiles cleanly with NLL as long as `store`/`avail` borrows dropped before next `host.*` call).
  - `actions.rs` (~725 — still <=760!): `set_expanded_in` unavailable expand guard (+4 lines) and `open_draft_for` unavailable guard (+3 lines) and `add_folder_in` new/restored hook `crate::availability::on_row_added(host, scope, &key)` (+1 line after `expanded_changed` — compute `key` once before/after and pass `result.entry` directory key so server-adopted key correct: `directory_key(&entry_dir, platform)`).
  - `view.rs` (~600): `sidebar` computes `open = s.registry().row_open(&scope, &key)` for each entry (`expanded` raw `doc.expanded` still used where needed — header `.expanded(open)`, chevron `open`, `if open` content, `has_active`/`row_is_active` uses `open` for fold-highlight or `active || open`); `workspace_row` gains `unavailable: bool` and `open: bool` (or compute `open` from `expanded && !unavailable` inside `workspace_row` from passed flags — pass `expanded: bool` and `unavailable: bool` and compute `let open = expanded && !unavailable;` inside `workspace_row` so signature adds only 1 param `unavailable: bool` — cleaner, fewer args!). Header `on_press` guard `if unavailable { return; }`, warning icon `ic::CIRCLE_EXCLAMATION` (`p.warning`, `a11y_hidden`) + unavailable badge text `.font(UI_SMALL).color(p.warning).shrink().min_w(0.0).dir(rune::Direction::Auto).truncate_fade()`, `.label` with `sessionStatus` unavailable fragment, `.help` description, quick-new `.disabled(unavailable)` + `not_allowed` + conditional `.help` text; `focus_order` iterates `row_open` rows (`s.registry().row_open`) instead of `doc.expanded`.
  - `workspace/registry.rs` (~615): `mod probe;` declaration (submodule of `workspace/registry.rs` — resolves to `workspace/registry/probe.rs`), `probe_directory` impl delegating `probe::start(self, request, tx)` (pass `_tx` or `tx` — if `probe::start` doesn't need `tx` omit param from `start` and ignore `_tx` in impl). `stamp` code untouched (now benefits from `has_expanded_rows`/`has_visible_time_rows` `row_open` awareness).
  - `probe.rs` (new adapter submodule, ~165): as specified in Pattern 3 — note `RequestError` import path `opencode_kit::servers::probe::RequestError`, `list_server_dir` import `opencode_kit::servers::fs::list_server_dir`, `spawn_boxed_background` from `opencode_kit::async_task`. No `std::fs`, no `std::time::Instant`, compiles on `wasm32` (avoid `cfg(not(wasm32))` entirely because transport is uniform HTTP).
  - `en.json` / `zh.json`: add `unavailable` and `unavailable.description` keys (2 each) — single i18n task owns both files together.
  - Story: variant **8** `"Availability"` appended at end of `VARIANTS` (indices 0..7 unchanged), seeded `Done(Unavailable)` rows via new `pub fn availability::seed_availability_for_fixture(host, scope, keys: &[String], value: Availability)` (or bulk map helper `pub fn seed_availability_for_fixture(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, map: &[(String, Availability)])` — clean slice of tuples avoids BTreeMap type exposure and is simple to call from Story) and seeded doc with `expanded` containing unavailable key so Story proves `expanded` stays `true` in `to_json()` while `open` is false; embed `crate::registry::view` preview + pure `availability_step` trace table (concurrency cap 4, `Inconclusive` preserves `Unavailable` or `Available` last, stale `attempt` ignored after reconnect/new attempt, `Cancel` clears in-flight, `Added` probes single row).
- **Hard dependencies:** Phases 6 & 7 (`after_stream` stage exists, `state.rs`/`sessions.rs`/`view.rs` have headroom, `row_open` extension points clean).
- **Waves:** Wave 1 parallel: Task A `availability.rs` pure core only; Task B `host.rs` DTOs + `probe.rs` adapter helper? `probe.rs` references `availability::complete_probe` which is written in Wave 1 pure core? Keep `complete_probe` in Wave 1 `availability.rs` written to take `&mut dyn WorkspaceRegistryHost` and access `scope_state.availability` — that DOES reference `ScopeState.availability` field not yet in `state.rs` → wouldn't compile if `availability` declared in `lib.rs` in Wave 1, **but since file is not declared in `lib.rs` until Wave 2 it isn't compiled by rustc in Wave 1 anyway**! So Wave 1 tasks can write complete new files (`availability.rs` full, `probe.rs` full) without declaring `mod` in `lib.rs`/`registry.rs` yet — rustc ignores undeclared `.rs` files completely, Wave 1 compiles trivially because zero existing files touched (except `host.rs` DTOs in `host.rs` which are self-contained and compile cleanly!). Nice — state this rule explicitly: **Wave 1 new files are left un-declared in parent `mod` tree until Wave 2 wires them, so Wave 1 tasks can write full module contents (pure + edge helpers) in parallel and existing crate compiles untouched.**
  - Wave 1 (parallel): Task A `availability.rs` (new file, full) + `host.rs` (DTO additions only — `host.rs` not declaring new mod) ; Task B `registry/probe.rs` (new file, full — references feature crate `opencode_feature_workspace_registry::ProbeRequest` etc. which Task A adds to `host.rs`! Cross-file type references across parallel Wave 1 tasks compile at wave end if `host.rs` DTO definitions are specified verbatim in PLAN.md — even safer: put `ProbeOutcome`/`ProbeRequest`/`ProbeCompletion` in `availability.rs` and `pub use availability::{...}` from `host.rs`? `host.rs` method signature `probe_directory` references `ProbeRequest` — `host.rs` owned by ONE Wave 1 task (Task A) and Task B's `probe.rs` isn't compiled in Wave 1 (not declared in `registry.rs` until Wave 2) so Task B can reference types Task A is writing concurrently — at end of Wave 1 `host.rs` is written and `probe.rs` still undeclared so Wave 1 build passes 100%!). Also Task C in Wave 1 can own `en.json` + `zh.json` keys (parallel, disjoint files). Zero shared files across Tasks A/B/C!
  - Wave 2: single wiring task (`state.rs`, `lib.rs`, `sessions.rs`, `actions.rs`, `view.rs`, `workspace/registry.rs` declaring `mod availability`/`pub use` and `mod probe;` and `probe_directory` impl — `probe.rs` already complete from Wave 1!). Everything compiles together.
  - Wave 3: Story variant 8 + `v11` availability traces + fixture seed helper call (`Story` files only). Then Wave 4 verification.

**Phase 9 — UI-05 Session Waterline & Show More (UI-05 / A11 waterline, CR-02 `index < 50`)**
- **New file:** `waterline.rs` (~260).
- **Modified files (projected lines):**
  - `state.rs` (~545): `ScopeState.waterlines: WaterlineState` + `ScopeState::new` init + `State` waterline getter (`pub fn waterline_for(&self, scope: &ServerScope, key: &str) -> usize` returning effective stored waterline — read-only helper).
  - `lib.rs` (~600): `pub mod waterline;`, `waterline::poll_lifts` in `after_stream` after `flush_loads` and before `add_open` slot; `nav_order` waterline-sliced `sessions[..visible_count]` on `open` rows; `reveal_uid` `&mut dyn` + waterline lift for below-waterline index (`reveal` adapter wrapper `s: &mut App` updated in `workspace/registry.rs`); waterline reset inside `session_reconnected` (actually edit `session_reconnected` in `sessions.rs` to clear `waterlines` inside its existing `registry_mut` block — +2 lines in `sessions.rs` ~507); `clear_disabled_state` — keep `waterlines` (per-scope memory retention across mode toggle per SET-03; clear only on reconnect/fresh hydrate/restart — state this explicitly).
  - `view.rs` (~635): in `if open` block compute `sessions` `Rc` and `let wm = s.registry().waterline_for(&scope, &key); let shown = waterline::visible_len(&sessions, wm);` pass `&sessions[..shown]` to `row_view::session_rows` (and `row_now` computed from `&sessions[..shown]` — `sessions.is_empty()` check equivalent to `shown == 0` since `shown > 0` iff `sessions` non-empty); append `waterline::show_more_row` when `waterline::remaining_hidden(sessions.len(), wm) > 0`; add `more_row_key` helper and `focus_order` pushing `more_row_key` after visible session slice when `remaining > 0`. `row_view.rs` untouched in Phase 9 (only `is_session_selected` extracted as `pub(crate)` helper in `row_view.rs` — +6 lines to ~160).
  - `waterline.rs` pure core + edge helpers (`show_more`, `poll_lifts`, `on_fold`, `required_waterline`, `show_more_row` UI helper).
  - `actions.rs` (~735 — <=760 target): in `set_expanded_in` after `expanded_changed` when `changed && !expanded` call `crate::waterline::on_fold(host, scope, key)` (+3 lines — `on_fold` can do its own single `registry_mut()` on fold event which already bumped slot version same frame -> region rebuilds at most once that frame because Rune renders once per frame!). Note `on_fold` must run only when fold actually changed (`changed` true and `!expanded`) and use current loaded rows (`sessions_for`) for `required`. Budget: `actions.rs` Phase 8 end ~725 + 3 = **~728** — safely <=760!
  - `en.json` / `zh.json`: `showMore.one`+`.other` in `en`, `showMore.other` in `zh` (one i18n task owns both).
  - Story: variant **9** `"Waterline"` appended; `seed_sessions_for_fixture` helper (in `sessions.rs` or `lib.rs` `pub fn seed_sessions_for_fixture(host, scope, key, rows: Vec<RegistrySession>)` setting `SessionStore` `entries` to `RowLoad::Loaded { stamp: current session_stamp? use `0`/host stamp — note `flush_loads` checks `Loaded.stamp != current_stamp` and would refresh from `host.session_rows` on next `after_stream` overwriting seeded rows! **CRITICAL CATCH**: if Story seeds `SessionStore` `Loaded` with `stamp` unequal to `host.session_stamp(&server)`, `flush_loads` `needs_work` sees `Some(*stamp) != current_stamp` (`sessions.rs:608`) and refreshes seeded rows from `host.session_rows` (which in Story fixture returns real `App.sessions` projection — overwriting seeded fake rows!). So `seed_sessions_for_fixture` MUST set `RowLoad::Loaded { stamp: host.session_stamp(&host.active_server()), rows }` — matching current stamp so `flush_loads` sees `stamp == current_stamp` and keeps seeded rows unless a real event dirties them! Set `store.server = Some(server)` too. And seeded sessions' `server` field = `host.active_server()`. Also `has_expanded_rows` requires `expanded` true on seeded rows. Excellent catch — include in plan so Story preview rows don't vanish on frame 2!). Also Story pure trace panel for `index=49` vs `index=50` CR-02 boundary (synthetic `RegistrySession` slices of length 51 with `Working` at index 49 -> required 50; at index 50 -> required 0 — note `sessions.iter().take(50)` never even inspects index 50 -> exact CR-02!). Plus live embedded `view::sidebar` preview showing initial 5 rows + `Show N more` button in `--tree` and interactive press on Show more via synthetic input or Story key calling `waterline::show_more`.
- **Hard dependencies:** Phase 8 (`open` set, `row_open` helper in `State`, `has_expanded_rows` `open` aware).
- **Waves:** Wave 1 `waterline.rs` new file + i18n JSON (parallel, disjoint; new file undeclared until Wave 2); Wave 2 single wiring task (`state.rs`, `lib.rs`, `sessions.rs` tiny hook, `actions.rs` tiny hook, `row_view.rs` `is_session_selected` helper, `view.rs`, `workspace/registry.rs` `reveal` signature); Wave 3 Story variant 9 + `seed_sessions_for_fixture` (if helper added in Wave 2 `sessions.rs`/`lib.rs` by wiring task, Wave 3 Story only touches Story files); Wave 4 verification.

**Phase 10 — UI-06 Add-After-Auto-Open Explicit Machine (UI-06 / A10, ACT-05 preserved)**
- **New file:** `add_open.rs` (~305).
- **Modified files (projected lines):**
  - `host.rs` (~192): `open_draft_in`/`open_session` return `bool`, add `focus_composer`.
  - `state.rs` (~555): `ScopeState.add_open: RefCell<AddOpenState>` + `ScopeState::new` init (`RefCell::new(AddOpenState::Idle)`).
  - `lib.rs` (~620 — <=760): `pub mod add_open;` + `pub use` `apply_picked_directory` (or call `add_open::apply_picked_directory` path from `actions.rs`), `after_stream` calls `add_open::poll(host, now, tx)` right after `waterline::poll_lifts`, `clear_disabled_state` sends `Disposed` on `add_open` + `tx.cancel_wake(ADD_OPEN_WAKE_KEY)` (in disable branch `tx` available), scope-change block disposes `add_open` on all scopes + `tx.cancel_wake(ADD_OPEN_WAKE_KEY)` once, add `pub fn dispose(host: &mut dyn WorkspaceRegistryHost)` (`&mut dyn` no `Tx` for `add_close` — resets `add_open` machines via `RefCell`, bumps `next_token` and scope generations so late callbacks discarded, clears `availability` in-flight via `RefCell` — zero storage calls). `hydrate_scope` uses `add_open` untouched (no auto-open on cold start/hydrate — explicitly out of scope).
  - `actions.rs` (~740 — <=760 hard margin 60): `add_folder_in` made `pub(crate)` (Phase 7 already did); `add_folder` `done` closure body replaces `add_folder_in(host, &callback_scope, &directory);` with `let _ = crate::add_open::apply_picked_directory(host, &callback_scope, &directory, tx_or_arg);` — note existing closure signature at `actions.rs:347` is `Box::new(move |host, directory, _tx| { ... })` (`_tx` unused today). Change `_tx` to `tx` and pass `tx` into `apply_picked_directory(host, &callback_scope, &directory, tx)` (closure param name edit + call edit = ~2 lines changed, 0 net line growth). `apply_picked_directory` calls `actions::add_folder_in` (`pub(crate)`) so auto-expand + single-write persistence + `expanded_changed` stay in `actions.rs` untouched in body!
  - `sessions.rs` (~512): ensure `SessionStore::loaded_rows` is `pub(crate)` in `session_cache.rs` (add `loaded_rows` method there — `session_cache.rs` ~380 <=760) and `session_reconnected` also disposes `add_open` (`*scope_state.add_open.borrow_mut() = AddOpenState::Idle;` inside its existing `registry_mut` block — note borrow of `add_open` `RefCell` inside `registry_mut` block drops at statement end before `store` use — clean NLL; wake left to fire once harmlessly at deadline or cancelled by next `poll`? `session_reconnected` has no `tx` — adapter `on_reconnected` also has `s: &mut App` without `tx` — one-shot leftover wake firing on `Idle` does nothing and schedules no follow-up, as documented).
  - `workspace/registry.rs` (~630): `open_draft_in` returns `bool` (`...; true`), `open_session` returns `bool` (`...; true`), `focus_composer` impl, `add_close("workspace_registry.close", ...)` registration calling `opencode_feature_workspace_registry::dispose`.
  - Story: variant **10** `"Add auto-open"` appended + deterministic `add_open_step` trace table (pure, `now` explicit) + live fixture triggers calling `apply_picked_directory` via `Trigger::key` (passing `tx`) + Story display of in-memory doc `expanded` and `entries` plus `persists() == false` banner and `App.route` summary string for `OpenRecent` vs `OpenDraft` effect verification (explicit caveat about `StageHeld` composer focus — real-host verifies focus).
  - i18n: **zero** new keys for UI-06 (silent flow, no new strings — verify no `Toast` added).
- **Hard dependencies:** Phases 8 (`availability`/`open` semantics and `add_folder_in` probe hook) and 9 (`after_stream` ordering slot after waterline lift). Uses `host.rs` `open_session` signature — no other module changes to `host.rs`.
- **Waves:** Wave 1 `add_open.rs` full new file (undeclared until Wave 2 — compiles only once wired, or write pure core Wave 1 and edge helpers Wave 2 — recommend **pure core Wave 1 undeclared** and full edge written Wave 2 OR Wave 1 full file undeclared works too because `state.rs` fields `ScopeState.add_open` accessed via `pub(crate)` inside crate resolve once Wave 2 adds field — since file undeclared in Wave 1, even cross-references to `ScopeState.add_open` don't break Wave 1 build! State this explicitly — it's a very clean property). Wave 2 single wiring task (`host.rs`, `state.rs`, `lib.rs`, `actions.rs`, `sessions.rs`, `workspace/registry.rs`). Wave 3 Story variant 10 (`Story` files only — disjoint from any parallel doc/code-audit task on `.planning` phase notes). Wave 4 verification.

**Phase 11 — Independent Orphan `expanded` Maintenance API & UI Entry (Outside Locked ADR `remove`)**
- **New file:** `maintenance.rs` (~185).
- **Modified files (projected lines):**
  - `model.rs` (~415): pure `orphan_expanded_keys` + `remove_orphan_expanded_keys` methods only; `remove` untouched.
  - `state.rs` (~565): `DialogState::MaintainExpanded { scope, generation, return_focus }` variant + extend the 4 `DialogState` helper methods (`scope`, `scope_generation`, `return_focus`, `overlay_id`) with one match arm each + `pub fn maintenance_dialog_open(&self) -> bool`. **`actions.rs` UNTOUCHED** (thanks to Phase 7 generic `cancel_dialog`/`close_dialog_without_focus` and Phase 7 `close_stale_dialog`/`clear_disabled_state` generic `dialog` handling in `lib.rs` — verify `lib.rs` `clear_disabled_state` checks `!matches!(host.registry().dialog, DialogState::Closed)` at `lib.rs:309` — already generic! And `close_stale_dialog` was switched to `dialog.scope()` in Phase 7 — generic!). Zero `actions.rs` edits in Phase 11 -> **zero merge contention with add-open/waterline action hooks**.
  - `lib.rs` (~630): `pub mod maintenance;`, `pub const MAINTAIN_OVERLAY_ID: &str = "dialog.workspace_registry.maintain_expanded";` (~3 lines). `close_stale_dialog` generic via `dialog.scope()`.
  - `dialog.rs` (~295): `maintenance_view` + `maintenance_card` (`pub` — Story calls `maintenance_card`). `maintenance_card` needs live count: use `maintenance::orphan_expanded_count(s, &scope)` or read `doc` directly via `s.registry().get(&scope)` + `doc.orphan_expanded_keys(s.host_platform()).len()` — `doc.orphan_expanded_keys` is `pub` on `WorkspaceRegistry` -> compute directly from `doc` (no host call needed beyond `s.registry()`). Extract `scope` from `DialogState::MaintainExpanded` via public or crate-visible helper — `dialog.rs` is in crate so `DialogState` match works directly (`let DialogState::MaintainExpanded { .. } = &s.registry().dialog else { return None };` inside `maintenance_card` — `dialog.rs` already matches `DialogState::Remove` at `:104`!). Clean.
  - `view.rs` (~660): footer maintenance button `"registry-maintain-expanded"` below `add_folder_row` (wrap footer rows in a `col()` or append second child to `content` — `content` is a `col` so just `content = content.child(add_folder_row...)` and `content = content.child(maintenance_row...)` when non-empty `visible` — or also show on empty state? Show footer maintenance row below `add_folder_row` inside non-empty branch AND on empty state? If registry has no visible rows, `expanded` could still have orphans (all rows removed) — so show maintenance row below empty state too OR always append maintenance row at bottom of `content` outside `if visible.is_empty()` (`content` gets maintenance row in both empty and non-empty cases!). Recommend always rendering `maintenance_row` at bottom of `content` (after `if visible.is_empty() { ... } else { ... }` block, before scroller build) so orphan cleanup is reachable even when all workspaces were removed and orphan `expanded` keys remain! Very thoughtful edge case — an orphan `expanded` key after removing all workspaces is the classic maintenance case and empty-state-only layout would hide it if gated on `!visible.is_empty()`. Explicitly place outside the `else`.)
  - `workspace/registry.rs` (~650): register third `OverlayRegistration` `MAINTAIN_OVERLAY_ID` `.above(REMOVE_OVERLAY_ID)` with `registry_mode` + `maintenance_dialog_open()` `is_open`, `maintenance_view` render on `ACTION_DIALOG`, `cancel_dialog` dismiss.
  - `en.json` / `zh.json`: maintenance keys (`maintenance.action`, `title`, `description`, `count.one`, `count.other`, `confirm` in `en`; corresponding `zh` keys) — one task owns both JSON files.
  - Story: variant **11** `"Orphan maintenance"` appended — seed with visible alpha, removed beta (`removedAt`) + orphan `beta`/`gamma`/`""`/`relative/path` `expanded` keys; embedded `view::sidebar` preview (shows `registry-maintain-expanded` footer button in tree!) + inline `maintenance_card` preview when `maintenance_dialog_open()` + triggers calling real `open_maintenance_dialog` / `confirm_maintenance` / `cancel_dialog` / `clean_orphan_expanded` and `remove` no-op checks, printing exact JSON before/after comparisons (`entries` & `scrollTop` unchanged true/false, non-orphan keys preserved true/false, `persists() == false`).
- **Hard dependencies:** Phase 7 (`DialogState` helpers and `apply_change` candidate no-op commit); independent of Phases 9–10 (can run sequentially after 10 or earlier after Phase 8 if prioritized — recommend after Phase 10 for clean sequential wave flow). Since it touches `view.rs` footer and `lib.rs` mods, sequential phase after 10 has zero conflicts.
- **Waves:** Wave 1 parallel: Task A `maintenance.rs` + `model.rs` pure methods? `model.rs` is disjoint from i18n JSON task — Task A `maintenance.rs` (undeclared new file) + `model.rs` pure methods (adds methods on existing `model.rs`, compiles standalone because pure methods on `WorkspaceRegistry` use existing fields!). Task B `en.json` + `zh.json` keys (disjoint files). Wave 2 single wiring task (`state.rs`, `lib.rs`, `dialog.rs`, `view.rs`, `workspace/registry.rs`). Wave 3 Story variant 11. Wave 4 verification.

**Phase 12 — Bounded Evaluations, Three-Class Layered Acceptance & Review/UAT/Gate Bookkeeping Reconciliation**
- **Scope (no new feature architecture — runs all code/evidence layers and closes paperwork honestly):**
  1. **Bounded evaluations (`PROJECT.md:25` — documented decision/boundary outcomes; land code only if achievable inside `packages/desktop` without touching pinned Rune/Core/Protocol/Server):**
     - `BootedDirty` timing: deterministic code-audit + Story/unit-free harness observation via feature helper if available + real-host attempt with early edit injection during boot window (documented honestly if only code-audit/Story-observable — `PROJECT.md` explicitly allows bounded documented decision/boundary).
     - Web Phase 4 projection (and v1.1 additions: `open` availability probe on Web, waterline Show more, add-open open flows on Web POSIX paths): build served Web bundle with existing toolchain (`pwsh scripts/web.ps1 -Dev -NoServe` — toolchain `1.99.1` has `wasm32-unknown-unknown` and `wasm-bindgen-cli 0.2.129` was installed per `03-REAL-HOST-GATE` §6; verify present rather than assuming, never install/upgrade without user approval), isolated headless Edge via CDP on isolated origin, localStorage `opencode.global.dat:workspace-registry.v1` and `<scope>\0workspace-registry.v1` checks, `pagehide`/`visibilitychange` or ~2–4s write-behind wait, reload byte-identity.
     - Windows/wasm `HostPlatform` limitation evaluation: inspect whether active server's platform info is already available inside `packages/desktop` (`ServerInfo` `/api/info` fields — `probe.rs:238-245` fields are `version`/`pid`/`hostname`/`urls`/`tmp`/`capabilities` — no OS platform field! Location info `/api/location` or environment info — evaluate what is available without Protocol/Server changes). Document decision/boundary; do NOT change `HostPlatform::current()` or `path.rs` speculatively (path.rs untouched in this blueprint).
  2. **Layered acceptance (kept strictly separate in records):**
     - *Class A — Model/Story evidence:* `--list-stories` includes `Workspaces/Registry`; headless runs for every variant `0..=11` (`0..6` regression comparison against `03-REAL-HOST-GATE.md` §1 expected rows where behavior intentionally unchanged — note A-1 strip already removed earlier; `--fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant <n> --settle --at 1.0 --tree <temp>/<name>.json` and key scripts); every table labeled `Model/Story evidence only (persists() == false)`. Never assert that Story proved native SQLite/localStorage write or composer focus landing (`StageHeld`).
     - *Class B — Build/check evidence:* from `packages/desktop` (`cd packages/desktop` required — never cargo check/run tests from repo root, and never run `cargo test`):
       - `cargo check -p opencode-feature-workspace-registry --offline`
       - `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` (also clippy for `opencode-desktop` if time budget allows / `scripts/clippy.sh` expectations — run `scripts/clippy.sh` if required by phase plan, noting duration)
       - `cargo check -p opencode-desktop --offline` and `cargo build -p opencode-desktop --offline`
       - `pwsh scripts/guardrails.ps1` (expect `14/14 passed`, arch-check `<=800` 0 files over cap, `93/94` effective `App` fields, `folder-shape` 0 errors, `dialog-size` 0, `tables-check` ok en/zh keys, `cursor-allow` errors 0)
       - `pwsh scripts/web.ps1 -Check` (`opencode-web` check + `web-clock` clean)
       - Zero `#[test]`/`#[cfg(test)]` (`arch-check` Rule 7), `#![forbid(unsafe_code)]` in feature `lib.rs`, no `Cargo.toml` dep changes (`git diff -- packages/desktop/*/Cargo.toml packages/desktop/Cargo.toml`).
     - *Class C — Agent-observed real-host evidence* (`real-host observations with synthetic-attendance caveat` — isolated `RUNE_DIRS_ROOT`, neutral `D:\rune-verify\...` paths, isolated local server + distinct non-local `opencode serve` on separate port, normal full quit, offline read-only SQLite queries with `hex(key)` and `updated_at`/SHA-256 comparisons paired with code write-gate audit):
       - Default-off zero Registry storage reads/writes (`A13`) and official Tabs/Sessions/Projects/`session_v2` untouched (`project` rows SHA unchanged).
       - Native SQLite full-exit/restart with new features enabled (waterline memory-only: press Show more -> `workspace-registry.v1` value and `updated_at` unchanged after >2.5s settle and after normal quit; `entries`/`expanded`/`scrollTop` still persist normally).
       - UI-05 A11 waterline real-host: 5 → +5 → remaining `<=5` show all & button disappears; no Show less; CR-02 `index < 50` working/selected lift vs unread/failed/idle no lift (seed sessions via isolated server fixture API — e.g. create sessions in scratch directory via local server API so index positions known); fold reset `max(5, required)` and no immediate re-lift while folded.
       - UI-06 A10 real-host: add folder with existing sessions → auto-expands and opens most recent session; add empty folder → auto-expands and opens draft with composer input focused (`prompt` focus verified via inspector); rapid consecutive Adds → only last opens; next Add after failure/timeout works.
       - REG-10 real-host: register folder, then rename/remove folder on disk before launch (or reconnect) → row retained with `Folder unavailable` / `目录不可用`, `aria-expanded=false`, content hidden, quick-new disabled, expand click/Enter no-op & no storage `expanded` deletion, right-click & Shift+F10 menu works (Rename/Remove accessible), drag sort works; reconnect with folder restored → row becomes available and persisted `expanded` re-opens automatically; incremental `session.created` in another row does not re-probe unavailable/available rows (code audit + probe count observation if instrumented via neutral debug only — no private path logging).
       - Orphan maintenance real-host: pre-seed SQLite `state` with orphan `expanded` keys AND `DELETE FROM boot` (`03-REAL-HOST-GATE` §7 lesson) → open maintenance UI → Cancel/Escape leaves row byte-identical → reopen → Confirm removes only orphan keys in one write (`updated_at` changes once), focus returns to maintenance trigger; ordinary `remove` on missing/already-removed path with remaining orphan keys (or fresh orphan seed) still no-op; confirm persisted `expanded` keys surviving match visible rows only.
       - Scroll 03-IN-03 real-host: late-growth `420` case auto-restores to `420` after session rows mount without overwriting stored `420` before landing; oversize `99999` clamp preserves `99999` after settle and normal quit; user wheel scroll during restore cancels retry and persists user's offset.
       - WR-04 stamp check on native host: idle frames / collapsed rows produce zero `WORKSPACE_REGISTRY` version bumps attributable to Registry poll (code-audit + inspector/perf stamp evidence where available; label method honestly).
       - HIST-01..05 regression-only verification using official copy/fork/revert/undo paths (`features/history` untouched — verify no interference from `NavSurface::Registry` open flows and that session open/tab switch behaves officially).
     - *Human-attended acceptance (strictly `pending (manual/human-attended)` until a human attends — never filled from Story/build/synthetic agent runs):*
       - Human live HIST-01..05 interactive session flows (human judgment).
       - Visual/theme/high-contrast matrix: light, dark, Windows night-sky (`RUNE_CONTRAST=night-sky`) / forced contrast, Increase Contrast (`RUNE_INCREASE_CONTRAST=1`), light/dark selected/unavailable/Show more/maintenance dialog states.
       - RTL/LTR matrix (Arabic `--language ar` + LTR with Arabic title): Show more button position/inset, unavailable badge + title + quick-new/more non-overlap and logical mirroring, maintenance dialog layout/focus order, unavailable label direction.
       - Reduced motion (instant scroll restore / no spring animation / static states), narrow/standard transitions (`< 768` narrow official path, `740px` & `1000px` windows) and 136–640pt sidebar resize with unavailable badge and Show more visible (no title/action occlusion or baseline jump).
       - Windows UIA / screen-reader inspection: workspace header `aria-expanded=false` on unavailable & content hidden, accessible Name/HelpText containing `Folder unavailable / 目录不可用` (explicitly note design rationale that `a11y.disabled` is not set on header to preserve context menu/drag in Rune — human/AT reviewer confirms acceptability), Show more `role=button` name `Show N more` and visible focus ring via keyboard traversal, maintenance dialog role/name/description, Cancel default focus, confirm disabled at 0 count, focus return on close. No status-icon/ring leaks into UIA (`a11y_hidden` retained).
       - Inbox / official search / Toast / menu / dialog / stress flows (ACT-04 removal reachability via official search and Inbox after remove, non-blocking feedback, rapid scope/mode switching stress).
  3. **Bookkeeping reconciliation (single owner task — only files in `.planning/`, never source files concurrently with verification):**
     - Append v1.1 reconciliation sections to archived `04-UAT.md` and `03-REAL-HOST-GATE.md` (never edit original historical rows' recorded timestamps/results in place — mark superseded items explicitly with pointers to v1.1 evidence):
       - `04-UAT.md` G-04-4 (`G-04-4` gap) marked closed by `04-02` (`af4baad807` real-host `focus02` evidence at 368ms/378ms already archived in `04-02-SUMMARY.md`), Test 4 `open tabs ->` wording marked superseded by `261229-w80` (workspace tree only), Test 6 carried Web/BootedDirty items linked to Phase 12 bounded outcomes.
       - Review findings dispositions (in a v1.1 review-disposition doc or appended disposition block): WR-01 closed as superseded by `261229-w80` with code evidence (`view.rs` no strip, `row_view` uses `session.title` from `SessionStore` and `session_stamp` hashes `s.sessions` when `open` rows exist); WR-02..WR-06 fixed (Phase 6/8 refs); IN-01 fixed (Phase 6/7); IN-02 fixed via shared `project` helper (Phase 6); IN-03 closed as already exact-matched since `04-02` (`focus.rs` `visible_keys.iter().any(|key| key == dir_key)` and `session_elem_key` equality, no `:` splitting); IN-04/03-IN-02 fixed by `scroll.rs` enum machine (Phase 7); 03-IN-03 implemented & verified with evidence class specified (Phase 7/12); 03-IN-01 doc-reference drift noted and archive paths corrected in new references.
       - Correct stale `.planning/phases/...` references in new records to `.planning/milestones/v1.0-phases/...` (never rewrite `requirement-v2.md`).
- **Dependencies:** all implementation Phases 6–11 complete and build green. Within Phase 12, parallelize only tasks touching **disjoint output/evidence files**: e.g. Task E = native real-host runs (writes reports outside repo in temp + its own section file or one assigned `.md`), Task W = Web/evaluation runs (separate temp reports & separate record file), Task B = bookkeeping reconciliation on archived `.planning` docs — merge evidence into final SUMMARY/UAT sequentially by orchestrator to avoid two tasks editing the same `.md` concurrently. Never run source edits during acceptance runs.

---

## Open Questions for Discuss-Phase

These four items are genuine product/interpretation choices where `requirement-v2.md` and Locked ADR do not uniquely pin one answer. Each is isolated behind one narrow parameter or helper so discuss-phase can lock it **without changing the module layout or state machine shapes**. Recommended defaults are provided so roadmap/plan phases can proceed immediately if discuss confirms them.

### Q1 — UI-06 auto-open scope: which Add outcomes arm the machine (`AddedNew`, `Restored`, `AlreadyVisible`)?

- **Tension in sources:**
  - `requirement-v2.md:153` (REG-06): already-visible directory add = "静默复用，不产生第二行，不写存储".
  - `requirement-v2.md:166` (REG-09): "仅新登记/恢复后按添加流程自动展开并持久化" (auto-expand + persist explicitly scoped to new registration / restore).
  - Old branch `sidebar.tsx` `add` handler: `registry.register` returned `entry` for already-visible too and `add` called `setExpanded` + `dispatchAddOpen(registered)` for every valid pick.
  - `PROJECT.md:21` explicitly marks this for discuss: *"(add flow per requirement-v2 UI-06; restore behavior confirmed at discuss-phase while keeping REG-09 add/restore auto-expand persistence)"*.
- **Recommended default:** arm `AddOpen` for `AddedNew` **and** `Restored` (both change the doc and already auto-expand + persist `expanded` in the single `add_folder_in` write — unambiguously "添加成功" with auto-expand); for `AlreadyVisible` keep REG-06 silent reuse (**no storage write, no auto-open**). If discuss wants old-branch behavior for `AlreadyVisible` re-add, still respect REG-06 "不写存储" when row is already expanded (or only expand without write? No — REG-06 says don't write on duplicate visible add, so recommend **not** arming on `AlreadyVisible` unless user explicitly prioritizes old-branch re-add over REG-06 no-write/no-expand). Implementation is a single boolean predicate on `AddDisposition` in `apply_picked_directory` (`match disposition { AddedNew | Restored => true, AlreadyVisible | Rejected => false }`) — changing it later touches ~3 lines in `add_open.rs` only.

### Q2 — Show more button label `N`: `remaining` hidden count (old branch) vs `min(5, remaining)` per click

- **Tension in sources:** `requirement-v2.md:188` says `"显示更多 N 条 / Show N more"每次点击增加 5 条；剩余隐藏数 <= 5 时一次显示全部并隐藏按钮`, and old branch (`sidebar.tsx:642`) passed `remainingHidden(...)` into `Show {{count}} more` (so with 15 hidden it says `"Show 15 more"` while that click reveals 5). Some readers of "每次点击增加 5 条" expect the label to show how many will appear (`5`).
- **Recommended default:** use `remaining` (`plural!("rune.registry.showMore", remaining)` → `"Show {{count}} more"` / `"显示更多 {{count}} 条"`) — exact old-branch parity ("沿用旧分支行为" per UI-05 heading). State visibility and click count behavior are identical under both (`remaining <= 5` click shows all and hides button). Changing label `N` is a 1-line argument change (`remaining` vs `remaining.min(5)`) in one helper — pure `next_watermark` state machine unaffected.

### Q3 — Exact definition of "orphan" `expanded` key in independent maintenance

- **Two defensible definitions:**
  - **(A) No matching VISIBLE entry (recommended):** key `k` is orphan iff `k` is empty or `k` is not in `{ directory_key(e.directory, platform) | e in visible entries }`. This removes:
    - keys with no entry at all (`gamma`), empty/unregistrable keys (`""`, relative keys that survive decode), AND
    - leftover `expanded` keys belonging only to an already-removed (`removedAt` set) record (`beta`).
    **Rationale:** Locked ADR's `remove` itself only matches `removed_at.is_none()` records ("仅对存在的可见记录... 无匹配记录（含存在孤立 `expanded` key）... 不修改... 任何 key" — `01-decision-remove-noop-expanded.md:22`). Under `remove`'s own matching semantics, a key for an already-removed record is a "无匹配记录" leftover key that `remove` refuses to clean. Also `03-REAL-HOST-GATE.md:32` explicitly listed `beta` (removed record) alongside `gamma`, `""`, `relative/path` when describing orphan `expanded` keys in the No-op guard fixture. And normal `remove` deletes own `expanded` key on valid removal anyway, so healthy removed records never have `expanded` keys — cleaning them in maintenance breaks nothing and `ACT-04` restore even specifies "清理后的折叠状态".
  - **(B) Strict no-entry-at-all:** key `k` is orphan iff no entry in `entries` at all (visible or removed) has `directory_key == k`. This would preserve `expanded` keys for already-removed records (letting a later re-register inherit expanded state via old orphan key — the side effect noted in `01-decision-remove-noop-expanded.md:34`).
- **Recommended default:** **(A)** — `k.is_empty() || !visible_keys.contains(k)`. Locked into single pure predicate shared by `orphan_expanded_keys` and `remove_orphan_expanded_keys` (and Confirm dialog live count uses the same predicate so preview count == deleted count). Ordinary `remove` is untouched under both options.

### Q4 — UI-06 while `awaiting` and target row settles `unavailable` (REG-10 `Missing` probe returns 404)

- **Tension:** `session.list`/host `session_rows` reads session DB rows (which can still exist for a deleted directory — old `sessions.ts:86` noted `session.list` keeps returning history after folder deletion) while `/api/fs/list` returns 404 `Missing`. Opening a draft via `open_draft_in` into a deleted folder would point the composer at a nonexistent path (and `location_missing` card may then replace composer — which also blocks focus per `focus_session_entry`!). Waiting full 10s on a known-missing directory adds pointless delay.
- **Recommended default:** fail fast silently when `RowProbe` for target row settles `Unavailable` during `Awaiting` (`DirectoryUnavailable` event → `Failed { attempt }` + `CancelWake`, no dialog/toast). If `RowProbe` is still probing (`Queued`/`Running`) do not block session-ready open unless settled `Unavailable` has arrived — i.e. check `is_unavailable(key)` (which reflects prior settled `last` — careful: if `last` was `Available` and re-probe is `Running`, `is_unavailable` false so it opens; if `Done(Unavailable)` settled, `is_unavailable` true so fail-fast). Narrow helper predicate in `add_open::poll` (`is_unavailable` check) so Q4 is a 1-line toggle (`if availability::unavailable_settled(...)`) without touching `add_open_step` enum shapes (`DirectoryUnavailable` event can remain in enum or be gated by caller policy).

---

## Confidence Assessment

| Area | Confidence | Basis & Honest Limits |
|---|---|---|
| Module split & line budgets (`<= 800` hard cap, folder-shape, dialog-size, cursor-allow) | **HIGH** | Exact line counts measured on disk with `arch-check.mjs` `countLines` algorithm; `folder-shape.mjs` first-underscore/anchoring rules read directly (`:73-101`); `dialog-size.mjs` regex (`:12-18`) and `cursor-allow.mjs` per-file scan (`:36-55`) read directly. Projected post-change counts are engineering estimates with 55–430 lines margin below 800 (all projected `<= 715`); planners must re-measure after edits. Note guardrail scripts use `git ls-files` (tracked files) — new files must obey budgets regardless of staging, and this workflow performs **no `git add`/`git commit`** without explicit user authorization |
| `StateSlots` version/subscription mechanics & WR-04 stamp fix | **HIGH** | Verified directly in `crates/opencode-kernel/src/slots.rs` (`get` `:327-329` → `value_ref_tracked` `:167-178` `record_read` + `untracked`; `get_mut` `:334-336` → `value_mut_touch` `:187-195` `DerefMut` bump; `touch` `:413-415`), and dual invalidation paths in `workspace/registry.rs:86` and `shell/view/sidebar.rs:350-351` |
| Tick stages, `INGEST_STREAM` ordering, `jobs.poll` completion timing & fast-exit flags | **HIGH** | Verified in `tick.rs:24-71,293-310,616-688`, `kernel.rs:513-544`, `jobs.rs:415-442,577-608` (`window_tx` not swapped on `swap_server` `:263`), `features/tick-cadence/src/skip_flags.rs:58-75,107-111,146-213`. Pre-existing `fast_exit_ok` already `false` with `workspace_registry.poll` unflagged — adding `after_stream` unflagged changes nothing about fast-exit |
| Rune `wake_at_key`/`cancel_wake`, `ScrollPos` `max`/`ScrollSource`, `on_scroll_offset` extent trigger, `node_disabled` a11y/menu/drag behavior | **HIGH** | Verified in pinned Rune checkout `C:\Users\theso\.cargo\git\checkouts\rune-c9b805e9ed8a3730\591bc51` (`rune-el/src/el/tx/wake.rs:77-160`, `tx.rs:505` `clock()`, `tx/scroll.rs:474` `scroll_to_instant_f64`, `el/layout_watch.rs:27-65`, `rune-runtime/src/runtime/scroll/watch.rs:128-130`, `el/a11y/properties.rs:84-115,457-480`, `runtime/input/secondary.rs:75-80,129-134`, `input/app_drag/pointer.rs:53`) |
| REG-10 `/api/fs/list` read-only semantics, cache TTL/fresh bypass, error tags & native/wasm execution | **HIGH** | Verified in `crates/opencode-kit/src/servers/fs.rs:234-305`, `fs/cache.rs:1-30,480-533`, `fs/wire.rs:20-114`, `client/http.rs:500-516` (native sync vs wasm boxed fetch), `async_task.rs:200-215,240-280` and server/protocol/core TypeScript read-only sources (`packages/protocol/src/groups/fs.ts:9-14,53-67`, `location.ts:6-15`, `packages/server/src/handlers/fs.ts:34-49`, `packages/core/src/filesystem.ts:101-102,115-120,197-215`). `RequestError::Status(404)` on `/api/fs/list` treated as `FileNotFoundError` (declared endpoint 404); non-OpenCode proxy HTML 404 risk noted and mapped only on `Status(404)` (Content-Type/body failures surface as `Body` → `Inconclusive` if non-status — slight residual proxy ambiguity bounded to weird non-OpenCode endpoints, and `Inconclusive` never deletes rows) |
| UI-05 / UI-06 behavior semantics & old-branch parity | **HIGH** for rules derived; **product choice on Q1–Q4 defaults pending discuss lock** | `requirement-v2.md` UI-05/UI-06/REG-10/ACT-05/UI-02/03/04 and CR-02 in `PROJECT.md` read; old branch `add-open-machine.ts`, `sessions.ts`, `sidebar.tsx` read via read-only `git show workspace-registry:...`. Old `add-open-machine.ts` and waterline formulas match proposed machines with CR-02 `index < 50` applied. `session_rows` data source boundary documented: official `self.sessions` comes from `SESSION_INDEX_PATH` `limit=500` root sessions (`worker.rs:38`) plus retained/tab rows (`recent_page.rs`) — `RowLoad::Loaded` is the architecture's defined row-data readiness (`host.rs:114-118` Phase 4 contract); a workspace whose historical sessions all fall outside official loaded `App.sessions` can show `Loaded` empty and open a draft — inherited UI-03 host snapshot limitation, documented here honestly rather than hidden (no cursor pagination or new per-directory HTTP query added, per Out of Scope) |
| WR-01 post-`261229-w80` disposition | **HIGH** (code-verified closure recommendation) | Verified `view.rs` renders only workspace tree + Add (`view.rs:1-3` comment, `:69-139`), `OpenTabInfo.title` read nowhere in feature view (`view.rs:62-88` uses `active`/`directory`/`server`; `row_view.rs:64-70` uses `active`/`kind`/`tab_id` and `session.title` from `SessionStore`), `session.renamed` writes `s.sessions` (`events/mod.rs:392-397`) which both marks row dirty when indexed (`sessions.rs:452-483`) and changes `session_stamp` via `Tracked::version(&s.sessions)` (`workspace/registry.rs:118,136`) hashed when rows `open` (`:109-111`) and compared in `Loaded.stamp` (`sessions.rs:605-610,663-669`). Recommend evidence-backed closure with **no `react.rs` edit** and **no broad `session_stamp`** |
| `SessionFocusRestore` WR-04 fix & G-04-4 non-regression | **HIGH** | `row_view.rs` and `state.rs` read in full; `tx.clock()` and `tx.input_waiting()` replace stored fields; `next != current` guard makes steady frames `registry_mut`-free; keeping `poll_focus_restore` at `INGEST_HYDRATE` + `row_focus_lost` commit callback preserves exact `af4baad807` stage placement that passed real-host `focus02` cases A–F (`04-02-SUMMARY.md`) |
| Real-host / human-attended acceptance outcomes | **Not claimed by research (by design)** | This is an architecture/code-integration research report — zero source files were built or run for this report. All real-host persistence, visual, UIA, focus landing on live prompt, `BootedDirty` real timing, and human-attended HIST/visual gates remain to be executed under Phase 12 with their proper evidence class labels (`pending (manual/human-attended)` for human items until attended) |

---

## Sources

All sources below are local repository or pinned dependency sources read directly during this research (no external web sources were needed — pinned Rune rev `591bc51` and exact OpenCode protocol/server/core implementations are present on disk, which are strictly more authoritative for this pinned fork than generic web docs). Confidence tiers: **HIGH** = claim directly verified against the cited lines of source in this session; **MEDIUM** = product-interpretation recommendation awaiting discuss-phase confirmation (Q1–Q4).

### Project & Requirement Records (HIGH for documented contracts)

- `.planning/PROJECT.md` — Constraints, Key Decisions (`ADR-阶段1-移除-noop-与孤立-expanded-key`, `CR-02 index < 50`, `CR-03`), v1.1 Current Milestone target features & tech debt lists, Out of Scope, git rule (no `git add`/`git commit` without explicit authorization).
- `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` — REG-01..11 (`:133-171`), UI-01..08 (`:175-199`, esp. UI-02 `:176-180`, UI-03 `:181-185`, UI-04 `:186`, UI-05 `:187-190`, UI-06 `:191-195`), STAT-01..07 (`:201-218`), ACT-01..06 (`:222-232`), X-01..07 (`:261-269`), A10/A11/A12/A13/A14 acceptance (`:310-314`).
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md` (`:139-145` directory unavailable, `:200-230` add-open & waterline baseline behavior) and `workspace-registry-v2/01-decision-remove-noop-expanded.md`, `04-add-open.md`, `05-waterline-expanded.md`.
- `docs/designs/workspace-registry-v2-staged-implementation.md` — navigation behavior contract, host capability contract, P1/D6 hydration gate, P2/D7 official status projection, D3–D5 deferral records (superseded in scope by v1.1 per `PROJECT.md:122`).
- `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW.md` — WR-01..WR-06, IN-01/IN-02/IN-04 findings & proposed fixes (note its line citations predate current tree slightly; all re-verified live).
- `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-02-SUMMARY.md` — `SessionFocusRestore` 04-02 design, keyed wake deadlines (`0.12/0.35/0.80/1.5s`, max 4 asks, 1.5s window), real-host Case A–F verification.
- `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-UAT.md` — G-04-4 root cause (`INGEST_HYDRATE` before `INGEST_STREAM`), Test 4–6 results and carry-over limits, RTL slot `pl 30` mirroring evidence (`:102`).
- `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW.md` — 03-IN-02/IN-03 ScrollState findings and 03-WR-02/03/04 fixes (menu token, `return_focus` validation, generation check).
- `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` — §1 Story evidence tables, §7 `boot` table seeding lesson & `99999` clamp preservation, §8.3 late-content-growth (`420`) non-retry observation, §8.4 ACT-04 reachability, Windows/wasm `HostPlatform` caveat.
- `packages/desktop/AGENTS.md` and `packages/desktop/ARCHITECTURE.md` — feature crate rules, `#![forbid(unsafe_code)]`, explicit state machine rule, memory/narrow-stamp rules, `StateSlots` usage, `Feature::register` overlay/schedule conventions, guardrail rules.

### Live Code & Guardrail Scripts (HIGH — read directly)

- Feature crate (`packages/desktop/features/workspace-registry/`): `Cargo.toml`, and all of `src/{lib,host,state,model,path,project,row_view,sessions,status,time,view,actions,dialog}.rs`.
- Adapter & Story (`packages/desktop/apps/desktop/src/`):
  - `workspace/registry.rs` (host impl, `stamp`, `on_session_event`, `on_reconnected`, `RegistryFeature::register`)
  - `stories/shell/workspace_registry.rs` (`App` fixture usage, `VARIANTS`/`KEYS`/`reset`/`view`), `stories/shell/mod.rs:17`, `stories/order.rs:152`, `stories/mod.rs:133-148,390-437` (`stage` renders only story view)
  - `kernel.rs:177-216,490-544` (`AppEnv`/`AppFeedback`/`AppOverlays` impls, `jobs.poll` and `tick.stream` schedules)
  - `tick.rs:24-71,293-310,551-705`; `workspace/lifecycle/jobs.rs:149-160,260-290,339-442,577-608`; `workspace/lifecycle/restore.rs` (draft/show references); `workspace/lifecycle/launch` (not modified)
  - `session/events/mod.rs:200-279,375-414` (`StreamEvent.session_id`, `session.renamed` title update), `session/events/react.rs` (full), `session/events/incoming.rs` (full), `session/events/incoming/batch.rs:1-60` (sliced stream drain)
  - `session/meta/open.rs:323-419,473-537` (`open`, `open_mode_with_focus`, `open_with_mode` → `focus_opened_entry`), `session/timeline/question.rs:100-179` (`focus_session_entry`, `focus_opened_entry`), `app.rs:200-212,594` (`auto_focus_composer`, `persists`)
  - `workspace/projects.rs:56-76,286-362` (`pick_settling`, `open_draft_in`, `open_session`), `features/projects/src/remote_picker/mod.rs` (`read_dirs`, `read_local_dirs`, location avoidance comments), `features/projects/src/jobs.rs` (off-thread job pattern reference)
  - `workspace/servers/registry.rs:1-120,500-569` (`Entry`, `list`, `server_for`), `workspace/servers/mod.rs:8-22` (`pub mod registry`), `workspace/servers/runtime.rs:201,480-495` (`own_server`, `server_for`), `workspace/search/recent_page.rs:60-109` & `crates/opencode-kit/src/client/worker.rs:38` (`SESSION_INDEX_PATH` limit 500)
  - `shell/view/sidebar.rs:277-352` (`sidebar_sessions_stamp`, `region_inputs`, `contents_region`), `shell/tabs/actions.rs` (full — `root_of`, `sync_tab_titles`, `note_tab_titles`, `open_draft_tab`, `select_tab`, `nav_surface`/`nav_order`), `shell/tabs/navigation.rs:80-274,400-444,553-575` (`adjacent_from`, `visit_nav_uids`, `reveal` calls, `tabs.navigation` stage), `shell/nav/layout_state.rs:330-361`, `workspace/system/notifications.rs:375-404`, `shell/nav` other files untouched.
- Kernel / Kit / UI crates (`packages/desktop/crates/`):
  - `opencode-kernel/src/slots.rs` (full), `opencode-kernel/src/host.rs` (full — `AppEnv`/`AppFeedback`/`AppOverlays`), `opencode-kernel/src/scheduler/mod.rs:200-279` and `scheduler/types.rs:48` (`CloseFn`)
  - `opencode-kit/src/async_task.rs:1-60,180-310,424-627` (`spawn_boxed_background`, `BoxFuture` Send bounds, `AsyncLatest`), `opencode-kit/src/client.rs:380-439` (`with_remote_files`, `is_local`), `opencode-kit/src/client/http.rs:247-290,480-526` (`get_within`, `get_json_within_with` native sync vs wasm fetch, `invalidate_inflight_gets`), `opencode-kit/src/client/wire.rs:225-342` (`Request` enum — no directory-list variant), `opencode-kit/src/client/mentions.rs` (mention list usage), `opencode-kit/src/servers/fs.rs` (full), `fs/cache.rs` (full), `fs/wire.rs` (full), `servers/probe.rs:400-460` (`RequestError`), `servers/mod.rs` (`pub mod fs/probe`)
  - `opencode-ui/src/widgets.rs:35-45` (`not_allowed` uses `.cursor(NotAllowed)` internally), `opencode-i18n/src/lib.rs:1-50` (catalog layering and `t!`/`plural!` docs).
- Protocol / Server / Schema read-only verification (never modified):
  - `packages/protocol/src/groups/fs.ts` (full — `ListQuery` & `fs.list` description "listing does not switch locations"), `packages/protocol/src/groups/location.ts:6-30` (`location[directory]` omit semantics)
  - `packages/server/src/handlers/fs.ts:16-50` (`FileSystem.NotFoundError` → `FileNotFoundError` 404; `UnavailableError` → `ServiceUnavailableError`)
  - `packages/core/src/filesystem.ts:101-102,115-120,156-215` (`list` `NotFoundError` on missing OR wrong kind; `Environment.NotFound`/`WrongKind` mapping; `list` resolves path without `FSUtil.contains` confinement and without switching Location) and `filesystem/error.ts` (read-only — `packages/core/AGENTS.md` rules apply to edits, none made)
  - `packages/schema/src/form.ts:125-175` (`Info.sessionID` string incl. `"global"` sentinel note, `form.created` `{ form: Info }`, `form.replied`/`form.cancelled` top-level `sessionID`).
- Pinned Rune rev `591bc51` source (`C:\Users\theso\.cargo\git\checkouts\rune-c9b805e9ed8a3730\591bc51\crates` — read-only):
  - `rune-el/src/el/tx/wake.rs:60-179` (`wake_at_key` replace/no-resort/non-finite cancel, `cancel_wake` semantics), `rune-el/src/el/tx.rs:505` (`clock()`), `rune-el/src/el/tx/scroll.rs:255-284,365-414,474` (`scroll_into_view_in`, `scroll_to_instant_f64`), `rune-el/src/el/tx/rects.rs:12-80` (`read_layout`/`read_presented`)
  - `rune-el/src/el/layout_watch.rs:1-95` (`ScrollSource` variants incl. `Direct` scope, `ScrollPos` `offset`/`max`/`viewport`/`source`), `rune-runtime/src/runtime/scroll/watch.rs:10-140` (`on_scroll_offset` fires on offset or extent change), `rune-el/src/el/scroll.rs` / `handlers` (`on_scroll_offset`)
  - `rune-el/src/el/a11y/properties.rs:80-124,440-481` (`aria_disabled`, `aria_disabled_pressable` side effects, `disabled` focus removal and pointer to `aria_disabled`), `rune-el/src/runtime/cx.rs:435-469` (cursor defaults on disabled/aria_disabled controls), `rune-runtime/src/runtime/input/secondary.rs:74-149` (`node_disabled` = `a11y.disabled`, blocks `on_secondary_press`), `rune-runtime/src/runtime/input/action/dispatch.rs`, `input/app_drag/pointer.rs`, `input/arena/dispatch.rs` (grep-confirmed `node_disabled` gates press/drag dispatch).
- Guardrail scripts & config (`packages/desktop/`):
  - `scripts/arch-check.sh`, `scripts/guardrails/arch-check.mjs:505-549` (Rule 8 `countLines` `<= 800`, Rule 7 test ban, Rule 10 wildcard ban, hex check), `APP_FIELD_CEILING = 94` (`:27`)
  - `scripts/guardrails/rust-scan.mjs:442-447` (`countLines` exact algorithm — used to measure all line counts in this report)
  - `scripts/folder-shape.sh`, `scripts/guardrails/folder-shape.mjs` (full — prefix before first `_`, anchored `n>=2` vs unanchored `n>=3`, breadth `>40` warn / `>60` error)
  - `scripts/tables-check.sh`, `scripts/guardrails/tables-check.mjs:173-254` (rune JSON value-string and unknown-key checks vs `en.json`, CLDR plural sibling regex; coverage informational) and story/command order checks (`:49-171`)
  - `scripts/dialog-size.sh`, `scripts/guardrails/dialog-size.mjs:1-40` (`role("dialog")`/`role("alertdialog")` file-scoped literal regex)
  - `scripts/guardrails/cursor-allow.mjs` (full — `.cursor(`/`link`/`selectable` per-file exact match with `cursor-allow.txt`; 0 existing Registry entries)
  - `scripts/web-clock.ts:1-60` (walks wasm32 `cargo metadata` closure and rejects `std::time::Instant`/`SystemTime::now`), `clippy.toml` (disallowed `std::env::var`, `std::time::SystemTime::now`).
- Old branch reference (read-only `git show`/`git grep` on `workspace-registry` branch — behavior reference only, never ported code):
  - `packages/app/src/workspace-sidebar/add-open-machine.ts` (full `AddOpenState`/`Event`/`Effect`/`transitionAddOpen` with `10_000`ms timeout and attempt guards)
  - `packages/app/src/workspace-sidebar/sessions.ts` (watermark functions, `probeAvailability`, `fetchRow`, `load`, event subscriptions, reconnect `load`)
  - `packages/app/src/workspace-sidebar/sidebar.tsx` (add driver, watch effect, fold reset `watermarkBaseline(rowRequirement)`, monotonic render lift skipping folded rows, `open = expanded && !unavailable`, `Show N more` with `remainingHidden`)
  - `packages/app/src/workspace-sidebar/registry.ts` (`register` returning existing entry for visible duplicates)
  - `packages/app/src/runtime/i18n/en.ts` (`"Folder unavailable"`, `"Show {{count}} more"` strings — re-authored into new `rune.registry.*` keys, not old key names).
- Locale filenames (`packages/desktop/crates/opencode-i18n/locales/rune/`): verified `en.json` and `zh.json` exist (`zht.json` separate), existing `rune.registry.*` blocks at `en.json:895-919` and `zh.json:620-644`, plural precedent `rune.sections.closeAll.one` (`en.json:455`) / `.other` (`zh.json:364`).

---

*Architecture research for: Workspace Registry v2 milestone v1.1 wrap-up (feature crate + thin adapter + StateSlots + Story integration)*
*Researched: 2026-12-30 — read-only source audit; no source files modified, no `git add`/`git commit` performed.*
