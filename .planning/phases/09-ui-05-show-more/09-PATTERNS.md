# Phase 9: UI-05 会话水位线与 Show more - Pattern Map

**Mapped:** 2027-01-01
**Files analyzed:** 14 (1 new `.rs` + 1 new exported helper, 10 modified `.rs`, 2 modified `.json`)
**Analogs found:** 14 / 14 (every primary analog verified git-tracked via `git ls-files -- <path>`; no `.gsd`/capability mirrors used)
**Citation base:** All `file:line` citations below are relative to `packages/desktop/` unless they begin with `packages/` or `.planning/`. All line numbers were read against the **current post-Phase-8 working tree** during pattern mapping (2027-01-01).
**No RESEARCH.md:** Roadmap Phase 9 research flag is explicitly "Skip `--research-phase`"; file list and behavior are derived from `09-CONTEXT.md` (code_context + Integration Points + D-01..D-09) and `REQUIREMENTS.md` WAT-01..WAT-12 / DC-13 / DC-18 / DC-19.

---

## 0. How the Planner Uses This Map

- **Scope is `packages/desktop` only.** Never edit `packages/core`, Protocol, Server, Schema, TUI, `crates/*` (except `crates/opencode-i18n/locales/rune/{en,zh}.json`), pinned Rune, `react.rs`, `shell/tabs/actions.rs`, `incoming.rs`. No new dependencies, no new `struct App` fields, no `#[allow(dead_code)]`.
- **Zero automated tests** (`#[test]` / `#[cfg(test)]` / test files / mocks) under `packages/desktop`. Verified via build, feature clippy `-D warnings`, `pwsh scripts/web.ps1 -Check`, `pwsh scripts/guardrails.ps1` (14/14), manual read-only untracked `.rs` check, Story/fixture observation, and real-host observations. Zero `git add` / `git commit`.
- **Single slice switch point:** `state.rs:432` `rendered_sessions_for` is the ONLY place the waterline becomes a visible slice. Phase 9 replaces its body; the 7 existing call sites keep the same signature and call pattern (see §3.1). Do not add a parallel slice helper.
- **Suggested waves (non-overlapping files, consistency-first):**
  - **Wave A — pure module + state model:** create `feature/waterline.rs` (pure math/state/seed + render-contract helpers), declare/re-export in `lib.rs`, add `ScopeState.waterlines` + `waterline_for` accessors + replace `rendered_sessions_for` in `state.rs`, extract shared `is_session_selected` in `row_view.rs`. (Compiles only if every `pub(crate)` helper added has a caller in the same wave — see §3.6.)
  - **Wave B — driven consumers + edges:** `lib.rs` `after_stream` lift pass + lifecycle clears (`hydrate`, `clear_disabled_state`, scope leave) + `nav_order`/`unread_uids`/`reveal_uid` untouched signature; `sessions.rs` reconnect clear + `expanded_changed` if needed; `actions.rs` fold reset hook in `set_expanded_in`; `focus.rs` verify-only consumer.
  - **Wave C — UI + i18n:** `view.rs` render slice + Show more row + `focus_order` + `on_row_key` mapping; `en.json`/`zh.json` plural keys; `stories/shell/workspace_registry.rs` + `v11.rs` variant 9.
- **Module & folder paths (pinned — never deviate):**
  - New feature file: `packages/desktop/features/workspace-registry/src/waterline.rs` — single-word stem `waterline` (no `_`; skips `folder-shape` prefix families). Declared `mod waterline;` next to `mod scroll;` (`lib.rs:23-24`) with `pub use waterline::{...};` next to `pub use scroll::{...};` (`lib.rs:33`). **Never** add `waterline_*` / `waterline_foo.rs` siblings.
  - Story helpers stay ONLY in existing `stories/shell/workspace_registry.rs` (`mod v11;` at line 16) + `stories/shell/workspace_registry/v11.rs`. **Never** run `cargo fmt`/`rustfmt` on either Story file. Main Story `<= 720` raw lines; `v11.rs <= 520` raw lines.
  - Every touched `.rs` file: target `<= 760` raw lines, hard cap `<= 800` (arch-check Rule 8). Current line counts (verified this session via PowerShell `Measure-Object -Line`):
    `waterline.rs` new; `lib.rs` 525; `state.rs` 458; `view.rs` 584; `row_view.rs` 135; `actions.rs` 697; `sessions.rs` 478; `focus.rs` 461; `availability.rs` 467; `scroll.rs` 418; `model.rs` 377; `project.rs` 51; `status.rs` 107; `host.rs` 134; `stories/shell/workspace_registry.rs` 677; `stories/shell/workspace_registry/v11.rs` 371; `workspace/registry.rs` 546; `en.json` 922; `zh.json` 647.

### 0.1 Authoritative Reconciliations (Locked `CONTEXT.md` Overrides Older Prose)

Read this table before writing any `PLAN.md` action — it resolves points where older research prose conflicts with `09-CONTEXT.md`:

| Topic | Authoritative decision (use in plan) | Superseded / conflicting prose to ignore |
|---|---|---|
| Auto-lift monotonicity | **Independent memory high-water `auto_high`** per normalized `dir_key` in `ScopeState.waterlines`. `effective = min(total, max(5, stored, auto_high, required))`. Once auto-revealed while a row stays open, a row never shrinks back when attention/selection clears. `stored` still changes only on Show more click / fold reset / lifecycle reset. `auto_high` rises only on a real auto-lift (`required > max(stored, auto_high)` and row `open`); a frame's lifts commit in **at most one batched `registry_mut()`**; steady frames have zero state mutation, zero slot bump, zero storage write. (D-01) | Any "purely derived, no stored high-water" formula from `.planning/research/SUMMARY.md`; old `ARCHITECTURE.md` "derived effective". |
| Fold reset baseline | **Merge into baseline max:** on folding a workspace row, `stored = max(5, required_at_fold, auto_high)`, then clear that row's `auto_high`. Reopening starts from that baseline + current `required` (no bare-5 bounce). (D-02, extends WAT-10 literal) | WAT-10 literal `stored = max(5, required_at_fold)` alone. |
| Required source & bound | `required` derives from the **whole loaded slice** (`State::sessions_for`, max 50, incl. below-waterline/unmounted sessions). Only 0-based `index < 50` (`take(50)`, max lift 50) participates. A session contributes `index + 1` iff resolved primary status is `Working`/`Approval`/`Input` **or** shared `is_session_selected` is true. Non-selected `Unread`/`Failed`/`Idle` never contribute. Auto-lift never calls `scroll_into_view` / scrolls the viewport. (D-03) | `<= 50` inclusive boundary (CR-02 conflict, old branch); "only `working` flag"; selection excluding `Idle`/`Failed`. |
| Show more formula & button | `effective = min(total, max(5, stored, auto_high, required))`; `remaining_hidden = total.saturating_sub(effective)`; button iff `open && effective < total` (`total <= 5` naturally no button). Click `next_waterline`: `base = max(stored, effective, auto_high)`; if `total <= base` → `base`; else if `total - base <= 5` → `total`; else `(base + 5).min(total)`. Update `stored = next` and `tx.instant()` only when `next != stored` (otherwise zero slot touch). Tail `<= 5` reveals all in one click and hides the button immediately. Never collapses visible rows; zero Registry storage writes; never a `Show less` control. (D-05) | Clicking `base = stored` raw (P-02); hiding button when `remaining > 5`; persisting waterline. |
| Lifecycle / flip boundaries | Waterline state (`stored` + `auto_high`) is **memory-only, per server scope**. Reset to baseline on: new `ScopeState` / new-document hydrate, reload (incl. full reload / `session_reconnected` cache clear), app refresh/restart, leaving Custom sidebar mode (`clear_disabled_state`), leaving a scope (non-active scope cleared for bounded memory). Plain incremental session events (`session.created` / activity / etc.) **never** reset raised `stored`/`auto_high`. `unavailable` flip only sets `open=false` (hides content), does NOT clear `stored`/`auto_high`; recovering availability resumes via monotonic `max`. Standard↔Narrow shell fold within the same scope preserves waterline. (D-04, WAT-11) | `.planning/research/ARCHITECTURE.md` "preserve across mode/scope" old claim. |
| Slice consumers / keyboard = focus | `rendered_sessions_for` is the single entry (Phase 8 seam). `view.rs` `if open` passes `&sessions[..shown]` to existing `row_view::session_rows` (do NOT write new row markup; keep lifted-row status `a11y_hidden`, age description, official open flow). `focus_order` contains all visible headers + shown session keys of open rows + actually-rendered Show more button (after that row's visible sessions). `nav_order`/`unread_uids`/`reveal_uid` handle only the rendered slice; `reveal_uid` returns `false`/no-op for unmounted keys and never calls `scroll_into_view`. Extract shared `is_session_selected` in `row_view.rs` (used by row highlight AND waterline). Show more element key = `registry-waterline-more:<dir_key>` (helper `more_elem_key`, single source; deliberately no `registry-row-` prefix so `focus::passive_position` never steals focus). Button a11y/style per D-06: `.role("button")`, `.label(...)` matching visible text, `.append_control_description(...)`, `.focusable(true).press_on_return().focus_inset(p)`, `.h(28.0)`, logical `.pl(30.0).pr(8.0)`, `.dir(rune::Direction::Auto)`, semantic `p.muted`/`p.text`, no `.cursor`/custom animation; non-terminal click keeps focus; terminal click uninstalls the row and explicitly `tx.focus(workspace_header_key(dir_key), tx.focus_visible())`. `focus.rs::rendered_session_owner` matches only within the current rendered waterline slice (exact string equality, IN-03). (D-06) | `registry-row-...` prefixed Show more key; new row markup; adding `nav_order`/`unread_uids`/`reveal_uid` slice logic changes. |
| Render/steady discipline | Read-only on `host.registry()` + existing `ScopeState` `RefCell` bookkeeping. Steady frames (`required <= current`) = zero waterline mutation, zero `registry_mut()`/slot bump, zero `to_json`/storage write. Change visible slice / Show more button add-remove / real lift → one batched slot commit. `has_visible_time_rows` keeps using `rendered_sessions_for` (open row non-empty slice === true). `model.rs`/`to_json` must never contain `waterline`/`watermark`/`revealed` keys (WAT-11). (D-07) | Calling `registry_mut()` per frame or per row; writing `now`/timestamps into tracked state each frame (m-4). |
| Story variant 9 | Append `("Waterline", 9)` at end of `VARIANTS` (keep `0..8` byte-identical, `KEYS` existing bytes unchanged); trigger uses an unused char + first-line variant guard; pure trace uses `>= 51` synthetic slice (exact fixed labels/summaries) covering `index 49 → 50`, `index 50 → no lift`, selected/non-selected status matrix, fold baseline (incl. merged max), monotonic/steady zero-mutation, JSON without `waterline`/`watermark`/`revealed` keys; real-view preview click runs real `waterline::show_more` edge without leaving Story; fixture uses `seed_sessions_for_fixture` with the **current `host.session_stamp(&server)`** and sets `store.server`, row `server`, `row_index`, `doc.expanded = true` so next-frame `flush_loads` does not overwrite seeds; no assertion macros / no network / no real storage write; label `persists() == false` / model-only; all helpers in `v11.rs`; `v11.rs <= 520`, main Story `<= 720`. (D-08) | Seeding `Loaded` with a stale/hardcoded stamp; assertions; network; `persists() == true`. |
| Evidence grading | Strictly separated: `[Model/Story — persists()==false]`, `[Build/check]`, `[Code audit]`, `[Real-host — synthetic-attendance]`. `index=50` claimed only via Model/Story, never live. Human visual/keyboard rows stay `pending (manual/human-attended)`. (D-09) | Any cross-class upgrade. |

### 0.2 Open Seam the Planner Must Lock (Host-Dependent `required` vs `&self` Slice)

`State::rendered_sessions_for(&self, scope, dir_key)` (`state.rs:432`) is `pub(crate)`, takes NO host, and is called via `host.registry()` at **7 call sites** (`view.rs:118`, `view.rs:496`, `state.rs:500`, `lib.rs:482`, `lib.rs:506`, `lib.rs:536`, `focus.rs:264`). Its signature must stay (D-06 "Phase 9 only replaces its implementation").

But `required` includes the shared `is_session_selected` predicate (`row_view.rs:57-59`), which needs host state: `open_tabs_snapshot()` (`host.rs:117`) and `active_session_id()` (`AppEnv`, used at `row_view.rs:59`, `view.rs:85`). `State` cannot read the host. **Lock one of these in the plan:**

- **Recommended:** refresh a per-row `required` (or a `selected_lift`) snapshot in the host-aware per-frame lift pass (`lib.rs::after_stream`, `DERIVE_TIMELINE`, which runs before render), and store it in `ScopeState.waterlines`; `rendered_sessions_for` reads `max(5, stored, auto_high, required)` from that snapshot. Steady frames skip the write when `required` did not change.
- **Alternative:** compute the status-only `required` inside `rendered_sessions_for` (status is on `RegistrySession.status.resolve()`), and store only the host-derived selection lift in `WaterlineState`.

Whichever is chosen: (a) the selection predicate must be one shared function (`row_view::is_session_selected`) used by both row highlight and the lift pass; (b) `required` must scan the **full** `sessions_for` slice (`take(50)`), never only the mounted/visible rows; (c) pure formula helpers stay in `waterline.rs` and are unit-inspectable by Story.

---

## 1. File Classification

Paths use `feature/` = `packages/desktop/features/workspace-registry/src/`, `adapter/` = `packages/desktop/apps/desktop/src/workspace/`, `app/` = `packages/desktop/apps/desktop/src/`, `i18n/` = `packages/desktop/crates/opencode-i18n/locales/rune/`. Every Closest Analog is git-tracked (`git ls-files` verified non-empty).

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality | Line Budget (current → target / cap) |
|---|---|---|---|---|---|
| `feature/waterline.rs` (**new**) | service (pure waterline math + per-row state + pure `step`/helper functions + fixture seed + Show more render contract) | transform (`state, inputs -> effective/next/state`) + event-driven edge (Show more / lift) | `feature/availability.rs` (pure state machine + `pub` exports + `seed_availability_for_fixture`) + `feature/scroll.rs` (plain-field state + pure `step` + runner) | role-match (exact role, new domain) | new file; aim `<= 260`, hard `<= 760`/`<= 800` |
| `feature/lib.rs` | route/scheduler wiring + facade exports + nav projections | event-driven (`after_stream` frame pass) + transform (`nav_order`/`unread_uids`/`reveal_uid`) | `feature/lib.rs` (own `mod scroll;`/`pub use`, `after_stream`, `clear_disabled_state`, `poll_host_steps` scope leave) | exact (self-pattern) | 525 → target `<= 585`, hard `<= 760` |
| `feature/state.rs` | model/store (`ScopeState`, `State` predicates, slice switch) | CRUD (in-memory read/transform) + derived-state projection | `feature/state.rs` (`ScopeState` `RefCell` fields `:44-76`, `sessions_for`/`rendered_sessions_for` `:423-438`) | exact (self-pattern) | 458 → target `<= 520`, hard `<= 760` |
| `feature/row_view.rs` | component + shared predicate (`session_rows` markup; extract `is_session_selected`) | render transform (`State`/props → `El`) | `feature/row_view.rs` (row element `:76-108`, selection predicate `:57-59`) | exact (self-pattern) | 135 → target `<= 145`, hard `<= 760` |
| `feature/view.rs` | component (sidebar list, Show more row, `focus_order`, `on_row_key`) | event-driven (`on_press`/`on_key`) + render transform | `feature/view.rs` (`add_folder_row` `:215-249`, `if open` branch `:117-140`, `focus_order` `:481-502`, `on_row_key` `:504-527`, key helpers `:35-49`) | exact (self-pattern) | 584 → target `<= 650`, hard `<= 760` |
| `feature/actions.rs` | controller (fold edge in `set_expanded_in`) | request-response (action → guard → host effect/storage write) | `feature/actions.rs` (`set_expanded_in` `:160-172`, `apply_change` `:181+`, `set_expanded_for` `:421-432`) | exact (self-pattern) | 697 → target `<= 730`, hard `<= 760` (abs `<= 800`) |
| `feature/sessions.rs` | service (reconnect reload clear / lifecycle hook) | batch (frame flush) + event-driven reconnect | `feature/sessions.rs` (`session_reconnected` `:254-276`, `expanded_changed` `:55-118`) | exact (self-pattern) | 478 → target `<= 495`, hard `<= 760` |
| `feature/focus.rs` | service lookup (`rendered_session_owner` consumer; verify no change) | request-response lookup (element key → owning row) | `feature/focus.rs` (`rendered_session_owner` `:251-272`, `passive_position` `:88-95`) | exact (self-pattern; likely verify-only) | 461 → target `<= 461` (no edit expected), hard `<= 760` |
| `adapter/registry.rs` | adapter wiring (read-only consumer of `rendered_sessions_for` via `has_visible_time_rows`; `session_stamp` for fixture) | request-response bridge + scheduler registration | `adapter/registry.rs` (`session_stamp` `:119-162`, `Feature::register` `:533-591`) | exact (self-pattern; likely verify-only) | 546 → target `<= 546` (no edit expected), hard `<= 760` |
| `app/stories/shell/workspace_registry.rs` | Story component / fixture harness (append variant 9) | event-driven (`Trigger::key`) + render transform | `app/stories/shell/workspace_registry.rs` (variant 7/8 wiring `:18-28`, `:30-39`, `:46-184`, `:244-346`, `:544-546`, `:694`) | exact (self-pattern) | 677 → **hard `<= 720`** |
| `app/stories/shell/workspace_registry/v11.rs` | Story component helpers (variant 9 pure trace + real-view preview) | transform (`waterline::*` trace) + render transform (`El`) + event-driven trigger | `app/stories/shell/workspace_registry/v11.rs` (variant 8 helpers `:273-400`, thread_local `:19-28`, reset/advance `:46-58`) | exact (self-pattern) | 371 → **hard `<= 520`** |
| `i18n/en.json` | config (locale catalog) | CRUD (static key-value string lookup) | `i18n/en.json` (`rune.registry.*` `:895-921`, plural sample `rune.sections.closeAll.*` `:455-456`) | exact | insert `rune.registry.showMore.one` + `.other` |
| `i18n/zh.json` | config (locale catalog) | CRUD (static key-value string lookup) | `i18n/zh.json` (`rune.registry.*` `:620-646`, plural sample `rune.sections.closeAll.*` `:363-364`) | exact | insert `rune.registry.showMore.other` |
| `feature/waterline.rs` exported helper `seed_sessions_for_fixture` (in `waterline.rs` or `state.rs`, `pub`) | utility (fixture seed; `persists()==false` only) | CRUD (in-memory seed of `SessionStore` + `row_index` + `expanded`) | `feature/availability.rs::seed_availability_for_fixture` `:483-510` | role-match (exact pattern, new target type) | `<= ~30` lines inside existing budget |

---

## 2. Pattern Assignments

### 2.1 `packages/desktop/features/workspace-registry/src/waterline.rs` (**new**, service / pure waterline math + state + seed + render contract)

**Primary analog:** `features/workspace-registry/src/availability.rs`
**Secondary analog:** `features/workspace-registry/src/scroll.rs`

**Module doc & purity boundary** (`availability.rs:1-3` / `scroll.rs:1-5`):
```rust
//! Explicit directory availability state machine (REG-10) and host probe bridge DTOs.
//! `availability_step` is pure: it reads only `state`, the event payload and logical `now`,
//! returns `AvailabilityEffect` directives, and performs zero I/O, host, `Tx`, storage or clock reads.
```
Write the same header: `waterline` math is pure (no I/O, no host, no `Tx`, no clock, no storage); the render-contract helper builds `El` only from passed `Pal`/state/labels and never touches `host.registry_mut()`.

**Pure state struct + `Default` + helper query methods** (`scroll.rs:19-56` + `availability.rs:57-78`):
```rust
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollState {
    pub phase: ScrollPhase,
    pub saved: f64,
    pub observed: f64,
    pub max: f64,
}
impl ScrollState {
    pub fn new(saved: f64) -> Self { ... }
}
```
and `availability.rs:57-78` (struct -> `Default` -> `impl` query helpers + `pub(crate) seed_row/clear_rows`). Use this shape for `WaterlineState`:
- Fields (per normalized `dir_key`): `stored: usize`, `auto_high: usize`, plus any locked snapshot field from §0.2 (`required` or selection lift). Keep collection fields private; derive `Clone, Debug, PartialEq, Eq` (all `usize`, no `f64`).
- Pure functions (names/constants are the planner's choice; formulas are locked by D-01/D-03/D-05):
  - constants: base `5`, step `+5`, lift bound `50` (from `project.rs:13` `SESSION_LIMIT = 50` — reuse the same constant source so the 50 cap and `< 50` boundary stay consistent).
  - `required_row(index: usize, status: RegistryStatus, selected: bool) -> bool` (or `Option<usize>` lift) — `index < 50 && (matches!(status, Working | Approval | Input) || selected)`.
  - `required(...)` — max `index + 1` over contributing rows in the full slice (0 if none).
  - `effective(total, stored, auto_high, required) -> usize` = `total.min(5.max(stored).max(auto_high).max(required))`.
  - `remaining_hidden(total, effective) -> usize` = `total.saturating_sub(effective)`.
  - `next_waterline(stored, effective, auto_high, total) -> usize` = `base = stored.max(effective).max(auto_high)`; `if total <= base { base } else if total - base <= 5 { total } else { (base + 5).min(total) }`.
  - fold helper: `fold_baseline(required_at_fold, auto_high) -> usize` = `5.max(required_at_fold).max(auto_high)` (D-02), returns cleared `auto_high`.
  - Show more edge `step`-style or helper: `show_more(state: &mut WaterlineState, effective, total) -> bool` (returns whether `stored` changed) — pure, so Story can call it in a deterministic trace. Mirrors `scroll_step`'s pure `state + event -> change` (`scroll.rs:100-115`) style.

**Status resolution source** (`status.rs:14-78`): use `session.status.resolve()` (candidates `:62-77`, strict priority `failed > approval > input > working > unread > idle`; `RegistryStatus` variants at `host.rs:41-48`). Do NOT re-derive priority.

**Fixture seed analog** (`availability.rs:482-510`):
```rust
/// Story fixture availability seed: only non-persistent in-memory fixture hosts may be seeded.
pub fn seed_availability_for_fixture(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, rows: Vec<(String, RowAvailability)>) -> bool {
    if host.persists() || !host.registry().scopes.contains_key(scope) { return false; }
    ...
    let changed = before != after;
    if changed { let _ = host.registry_mut(); }
    changed
}
```
Mirror with `seed_sessions_for_fixture` (if the planner places it here rather than `state.rs`): guard `host.persists()`; populate `scope_state.sessions` (`store.server`, `RowLoad::Loaded { stamp: host.session_stamp(&server), rows: Rc<[...]> }`, `row_index`, `dir_lru`), set `doc.expanded` true; use the **current** `host.session_stamp(&server)` (D-08) so the next-frame `flush_loads` (`sessions.rs:285+`, `:340-345`) does not invalidate the seed. Note `SessionStore` fields are `pub(crate)` (`session_cache.rs:58-74`) and `RowLoad` (`:22-33`) is `pub(crate)` — available inside the crate; `stamp` must be current. Register `pub use watermark...` only what Story needs, or expose via `pub use` in `lib.rs`.

**Show more render contract helper** (if placed here): build using the row/button patterns in §2.5 (`view.rs:215-249` `add_folder_row` + `row_view.rs:76-108`), with the locked key helper `more_elem_key` and label via `opencode_i18n::plural!` (§2.12). Do not add `.cursor(...)` (guardrail `cursor-allow.mjs`) or custom animations.

**Pure exports pattern** (`lib.rs:22-33`): declare `mod waterline;` next to `mod scroll;` and re-export the pure types/functions Story imports, exactly like `pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};` and `pub use availability::{..., availability_step, seed_availability_for_fixture};`.

---

### 2.2 `packages/desktop/features/workspace-registry/src/state.rs` (model/store, `ScopeState.waterlines` + `rendered_sessions_for`)

**Analog:** `feature/state.rs` (self-pattern).

**`ScopeState` interior `RefCell` fields + single constructor** (`state.rs:44-76`):
```rust
pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    pub(crate) scroll: RefCell<ScrollState>,
    pub(crate) sessions: RefCell<SessionStore>,
    pub(crate) availability: RefCell<ScopeAvailability>,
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
            availability: RefCell::new(ScopeAvailability::default()),
            spelling_checked: Cell::new(false),
            spelling_stamp: Cell::new(None),
            focus_restore: SessionFocusRestore::Idle,
        }
    }
```
- Add `pub(crate) waterlines: RefCell<BTreeMap<String, WaterlineState>>` (deterministic like `availability.rs:59` `BTreeMap`; keyed by normalized `dir_key`, never raw directory). Initialize in `ScopeState::new` (`BTreeMap::new()`). **Memory-only:** never add fields to `WorkspaceRegistry` (`model.rs:68`), never emit in `to_json` (`model.rs:160`), never include in doc `PartialEq`; never call `storage_write_json`/`set_expanded`/`set_scroll_top` from waterline code (WAT-11, D-07).
- Add small `pub(crate)` (or `pub` if Story needs) readers: e.g. `waterline_for(scope, key)` returning a copy of `(stored, auto_high, required/effective...)`, and `waterline_effective(scope, key, total, required)`.

**The single slice switch point to replace** (`state.rs:423-438`):
```rust
pub(crate) fn sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]> {
    let Some(scope_state) = self.scopes.get(scope) else {
        return Rc::from(Vec::new());
    };
    scope_state.sessions.borrow().rows_for(dir_key)
}

/// Full cached session slice for an open workspace row (`row_open`), empty when collapsed or
/// forced closed. Phase 9 replaces only this helper for waterline slices.
pub(crate) fn rendered_sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]> {
    if self.row_open(scope, dir_key) {
        self.sessions_for(scope, dir_key)
    } else {
        Rc::from(Vec::new())
    }
}
```
Replace the body so an `open` row returns the first `effective` sessions of the full `sessions_for` slice (`effective = min(total, max(5, stored, auto_high, required))`), and collapsed/unavailable/non-active rows return empty. Keep the signature exactly (`&self, &ServerScope, &str -> Rc<[RegistrySession]>`), because all 7 consumers call it via `host.registry()` (§3.1). Minimize per-frame allocation: if `shown == total` reuse the fetched `Rc<[RegistrySession]>` as-is; only allocate a new `Rc` for a strict prefix (`Rc::from(&all[..shown])`), and consider returning a cloned `Rc` slice. `total` is `sessions_for(...).len()`. Note `view.rs:88-91` already calls `sessions_for` separately for `has_active`, so view can compute `total` without a new helper.

**`row_open` / `open_keys` predicates (unchanged, consumed)** (`state.rs:359-381`):
```rust
pub fn row_open(&self, scope: &ServerScope, key: &str) -> bool {
    self.get(scope).is_some_and(|doc| doc.expanded(key)) && !self.is_unavailable(scope, key)
}
```
`rendered_sessions_for` keeps gating on `self.row_open(scope, dir_key)` per AVAIL (`AVL-08`).

**Existing consumers to keep working unchanged** (`state.rs:474-506`):
- `has_expanded_rows` (`:474-485`) and `has_visible_time_rows` (`:489-506`) — the latter uses `rendered_sessions_for(...).is_empty()` (`:500`). With the waterline slice, an open row with a non-empty visible slice still yields `true` (D-07). No edit required unless helper names change.

---

### 2.3 `packages/desktop/features/workspace-registry/src/lib.rs` (scheduler wiring + facade + lifecycle clears)

**Analog:** `feature/lib.rs` (self-pattern).

**Module declaration + `pub use`** (`lib.rs:10-33`):
```rust
pub mod dialog;
pub mod host;
...
pub mod view;
mod actions;
mod availability;
mod scroll;
pub(crate) mod focus;
pub(crate) mod session_cache;
pub use actions::*;
pub use availability::{ ... availability_step, seed_availability_for_fixture };
pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};
```
Add `mod waterline;` (private like `mod scroll;`) + `pub use waterline::{...};` with the pure types/functions/seed Story needs.

**Per-frame stage order (`after_stream`)** (`lib.rs:334-360`):
```rust
/// Post-stream pass at `DERIVE_TIMELINE` (once per frame on real `tx`): drains availability first,
/// then session loads, adopts server spelling and drains scroll machine effects.
pub fn after_stream(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    ...
    let mut changed = crate::availability::poll(host, now, tx);
    changed |= crate::sessions::flush_loads(host);
    let server = host.active_server();
    changed |= sync_spelling(host, &scope, &server);
    changed |= scroll::drain(host, now, tx);
    changed
}
```
Insert the waterline lift pass here (CONTEXT says after `sync_spelling`, before `scroll::drain`; or same-frame after `flush_loads`). Follow the non-short-circuit `|=` style and the 07 fixed order. **Batching discipline (D-01/D-07):** read `host.registry()` first, compute pending lifts across open rows; only if non-empty AND some row has `required > max(stored, auto_high)` take **one** `registry_mut()` and apply all lifts. Never call `registry_mut()` per row or per steady frame. Adapter registration is already `.after_all(&["tick.stream", "jobs.poll"])` on `DERIVE_TIMELINE` (`adapter/registry.rs:583-589`) — no scheduler wiring change needed.

**Lifecycle reset points (D-04) already present:**
- Hydrate new/reloaded doc: `hydrate_scope` clears `scope_state.sessions` at `lib.rs:144` (and sets `Phase::Ready` at `:143`) — clear `waterlines` in the same mutation block. Also the `phase_tag == 1 && document changed` generation bump at `:135-139`.
- Leaving Custom mode: `clear_disabled_state` (`lib.rs:244-313`) loops `for scope_state in state.scopes.values_mut()` (`:282-303`) clearing `sessions`/`focus_restore` — clear `waterlines` there too (this is the handler for `!registry_enabled()` branch at `:362-370`).
- Scope switch: `poll_host_steps` (`lib.rs:362-453`), scope-changed branch `:393-446`; it clears previous scope `sessions` (`:397-405`) — clear previous scope `waterlines` there. Availability has its own `on_scope_leave` (`availability.rs:292-296`, called at `lib.rs:396`) — do not thread waterline state through availability; clear it directly in the `scope_state` block.
- Also `hydrate_scope` early returns: non-persistent `install` path (`lib.rs:67-71`) creates a fresh `ScopeState::new` (empty waterlines) — no extra work.

**Nav / unread / reveal consumers (unchanged signature, now waterline-sliced through the helper)** (`lib.rs:465-546`):
```rust
pub fn nav_order(host: &dyn WorkspaceRegistryHost) -> Vec<String> {
    ...
        let sessions = reg.rendered_sessions_for(&scope, &key);
        for session in sessions.iter() { ... }
```
`unread_uids` (`:492-520`) and `reveal_uid` (`:523-546`) follow the same `rendered_sessions_for` loop. `reveal_uid` already returns `false` when no key matches (`:545`) and does NOT call `scroll_into_view` unless found (`:538-542`) — a hidden/unmounted session key naturally returns `false` (DC-18). No logic change expected here beyond the helper's new slice; verify each consumer uses `rendered_sessions_for` and not `sessions_for`.

**Purity / dead-code note:** `pub` items inside a private `mod waterline;` are only dead-code-exempt if re-exported by `pub use` in `lib.rs` or used in-crate; `pub(crate)` helpers must have a caller in the same wave. Never add `#[allow(dead_code)]`. (Same constraint recorded in Phase 8 §0.1.)

---

### 2.4 `packages/desktop/features/workspace-registry/src/row_view.rs` (extract shared `is_session_selected`)

**Analog:** `feature/row_view.rs` (self-pattern).

**Current inline selection predicate to extract** (`row_view.rs:57-59`):
```rust
let selected = tabs.iter().any(|tab| {
    tab.active && tab.kind == OpenTabKind::Session && tab.tab_id == uid
}) || s.active_session_id() == Some(session.id.as_str());
```
Extract into one shared function used by row highlight AND the waterline lift pass (D-06). Recommended host-light signature:
```rust
pub(crate) fn is_session_selected(
    session: &RegistrySession,
    tabs: &[OpenTabInfo],
    active_session_id: Option<&str>,
) -> bool {
    tabs.iter().any(|tab| {
        tab.active && tab.kind == OpenTabKind::Session && tab.tab_id == session.uid
    }) || active_session_id == Some(session.id.as_str())
}
```
Then replace the inline expression at `row_view.rs:57-59` with `let selected = is_session_selected(session, tabs, s.active_session_id());`. The lift pass (host-aware, §0.2) builds `tabs = host.open_tabs_snapshot()` and `active = host.active_session_id()` once and calls the same helper for every session in the full slice. Do not duplicate the predicate in `waterline.rs`.

**Existing markup path to keep** (`row_view.rs:21-29`, `:76-135`): `session_rows` receives `&[RegistrySession]`; Phase 9 passes `&sessions[..shown]` from `view.rs` (D-06) — keep `SESSION_ROW_H = 28.0` (`:17`), `SESSION_ROW_GAP = 3.0` (`:18`), `.pl(30.0).pr(8.0)` (`:85-86`), status `a11y_hidden` (`:109-116`), age `append_control_description` (`:80`), `.on_key` → `on_row_key` (`:101-103`), `row_focus_lost` on blur (`:104-108`).

---

### 2.5 `packages/desktop/features/workspace-registry/src/view.rs` (render slice + Show more row + `focus_order` + `on_row_key`)

**Analog:** `feature/view.rs` (self-pattern).

**Key helpers (single source — add `more_elem_key` next to these)** (`view.rs:35-49`):
```rust
fn row_elem_key(row_key: &str) -> String {
    format!("registry-row-{row_key}")
}
fn menu_key(directory_key: &str) -> String {
    format!("registry-menu-{directory_key}")
}
pub(crate) fn workspace_header_key(directory_key: &str) -> String {
    row_elem_key(&format!("workspace:{directory_key}"))
}
pub(crate) fn session_elem_key(directory_key: &str, session_id: &str) -> String {
    format!("registry-row-session:{directory_key}:{session_id}")
}
```
Add `pub(crate) fn more_elem_key(dir_key: &str) -> String { format!("registry-waterline-more:{dir_key}") }` (locked key shape; NO `registry-row-` prefix so `focus.rs::passive_position` `:92` never treats it as passive). Use it as the single source for both the button element key and the terminal focus handoff.

**`if open` render branch — currently passes the whole slice** (`view.rs:117-140`):
```rust
if open {
    let sessions = reg.rendered_sessions_for(&scope, &key);
    let row_now = if sessions.is_empty() { 0 } else { ... s.now_minute_ms() ... };
    content = content.child(crate::row_view::session_rows::<H>(
        s, p, &server, &key, &sessions, &tabs, row_now,
    ));
}
```
Change only the slice input: `&sessions[..shown]` (where `sessions` is the visible waterline slice, `shown = sessions.len()`), and compute `total = reg.sessions_for(&scope, &key).len()`. When `open && shown < total`, append the localized Show more row after `session_rows` (within the same per-row block, inside the `for` loop, after the `session_rows` child). `remaining = total - shown`. Label via plural macro (§2.12). `now` handling: keep the `now` minute cache (`:68`, `:119-130`) so no clock read occurs unless needed; the Show more row must not read a clock every frame.

**Show more button element contract** — mirror `add_folder_row` (`view.rs:215-249`) + session row (`row_view.rs:76-108`):
```rust
fn add_folder_row<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El {
    let _ = s;
    row()
        .key("registry-add-folder-row")
        .role("button")
        .label_static(t!("rune.registry.addFolder"))
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(ROW_H)
        .px(8.0)
        .gap(8.0)
        .center_y()
        .radius(6.0)
        .focus_inset(p)
        .hover(p.hover)
        .press(p.pressed)
        .on_press(|s: &mut H, tx: &mut Tx| { add_folder(s, tx); tx.instant(); })
        .child(icon(&ic::FOLDER_ADD_LEFT, 16.0).color(p.icon_muted))
        .child(
            text(t!("rune.registry.addFolder"))
                .font(opencode_ui::style::UI)
                .color(p.muted)
                .group_color(p.text)
                .grow(1.0).shrink().min_w(0.0)
                .dir(rune::Direction::Auto)
                .truncate_fade(),
        )
        .mt(6.0)
}
```
Show more per D-06: `.key(more_elem_key(&key))`, `.role("button")`, `.label(label)` (same text as visible), `.append_control_description(...)` (localized context), `.focusable(true).press_on_return().focus_inset(p)`, `.shrink_by(0.0)`, `.h(28.0)`, `.pl(30.0).pr(8.0)` (logical inset, RTL-mirrored — 04-UAT line 102), `.dir(rune::Direction::Auto)`, semantic `p.muted`/`p.text`, no `.cursor`/animation. Press handler: call the pure `waterline::show_more` edge; only when `next != stored` update the row waterline and `tx.instant()`. On non-terminal click, focus stays on the button (no focus call). On the terminal click (button will no longer render, `next == total`), call `tx.focus(workspace_header_key(&key), tx.focus_visible())` after the state update (D-06/DC-19). Because the button is built per-row in the loop, capture owned `key`/`scope`/`generation` clones exactly like `press_key`/`press_scope` in `workspace_row` (`view.rs:269-271`). Guard with `is_current`-style scope/generation checks as needed (the row elements already capture `scope`/`generation`; follow the same closure capture idiom).

**`focus_order` (must include the rendered Show more button)** (`view.rs:481-502`):
```rust
fn focus_order<H: WorkspaceRegistryHost>(s: &H) -> Vec<String> {
    let scope = s.active_scope();
    let platform = s.host_platform();
    let mut out = Vec::new();
    let reg = s.registry();
    let Some(doc) = reg.get(&scope) else { return out; };
    let visible = doc.visible();
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        out.push(format!("workspace:{key}"));
        if !reg.row_open(&scope, &key) { continue; }
        let sessions = reg.rendered_sessions_for(&scope, &key);
        for session in sessions.iter() {
            out.push(format!("session:{key}:{}", session.id));
        }
    }
    out
}
```
Append a Show more logical key after the session keys **only when rendered** (`open && shown < total`, using `sessions_for` for total). Note `focus_order` pushes **logical** keys (`workspace:...`, `session:...`) that `on_row_key` maps to element keys via `row_elem_key`; since the Show more element key must NOT be `registry-row-`-prefixed, `on_row_key` must special-case it or use a single mapping helper (see below). Do not push the raw element key into `focus_order` unless `on_row_key`'s mapping understands it.

**`on_row_key` logical→element mapping divergence** (`view.rs:504-527`):
```rust
let key = &order[index];
let elem = row_elem_key(key);
tx.scroll_into_view_in(scroll_key(&s.active_scope()), elem.clone());
tx.focus(elem, true);
return true;
```
Because `row_elem_key(show_more_logical)` would yield `registry-row-<show_more_logical>`, introduce one mapping function (e.g. `focus_elem_key(logical_key) -> String`) that returns `more_elem_key(dir_key)` for the Show more logical key and `row_elem_key(key)` otherwise. Keep `on_row_key`'s Up/Down/Home/End logic (`:512-518`) unchanged. Verify the per-row `on_key` closures (`workspace_row` `:362-364`, session row `row_view.rs:101-103`) pass their logical keys, and that Show more's own `.on_key` routes through `on_row_key` with its logical key so keyboard traversal reaches it (WAT-12, DC-19).

**Empty-state and add-folder row remain untouched** (`view.rs:71-72`, `:142`, `:186-249`).

---

### 2.6 `packages/desktop/features/workspace-registry/src/actions.rs` (fold reset hook in `set_expanded_in`)

**Analog:** `feature/actions.rs` (self-pattern).

**Existing fold write entry point** (`actions.rs:160-172`):
```rust
fn set_expanded_in(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    key: &str,
    expanded: bool,
) -> bool {
    if host.registry().is_unavailable(scope, key) { return false; }
    let changed = apply_change(host, scope, |doc, _| doc.set_expanded(key, expanded));
    if changed {
        crate::sessions::expanded_changed(host, scope, key, expanded);
    }
    changed
}
```
On a real fold (`changed && !expanded`), apply D-02: `stored = max(5, required_at_fold, auto_high)`, clear `auto_high`. Compute `required_at_fold` from the full slice via the shared helper (`host.registry().sessions_for(scope, key)` + status/selected; host is available here). Keep `actions.rs` under budget by placing the math in `waterline.rs` and calling a short helper (`waterline::fold_reset(...)`), or fold the waterline write into the same `registry_mut` pass to avoid an extra slot bump (preferable; a fold is a real visible change so one bump is allowed, but avoid double bumps). Note `apply_change` (`actions.rs:181-...`) already clones a candidate doc and commits via `registry_mut` only when `changed`; waterline state lives in `ScopeState`, not the doc, so it must be mutated in the scope state (after `apply_change` or by an extended `apply_change` helper). Do NOT write `expanded` differently, do NOT change `set_expanded` (`:35-38`) / `set_expanded_for` (`:421-432`) guards.

**Adjacent lifecycle helpers for reference:**
- `bump_generation` (`actions.rs:88-94`) — resets generation/spelling on scope change; if a generation bump is also a lifecycle reset point, clear the waterline there consistently with `lib.rs` scope-leave.
- `set_expanded_for` / `is_current` (`:421-432`, `:290-294`).

---

### 2.7 `packages/desktop/features/workspace-registry/src/sessions.rs` (reconnect reset + `expanded_changed` check)

**Analog:** `feature/sessions.rs` (self-pattern).

**Reconnect clear point** (`sessions.rs:254-276`):
```rust
pub fn session_reconnected(host: &mut dyn WorkspaceRegistryHost) -> bool {
    if !host.registry_enabled() || !host.registry().scopes.contains_key(&host.active_scope()) {
        return false;
    }
    let scope = host.active_scope();
    let server = host.active_server();
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(&scope) else { return false; };
    scope_state.generation = scope_state.generation.wrapping_add(1).max(1);
    scope_state.spelling_checked.set(false);
    scope_state.spelling_stamp.set(None);
    let mut store = scope_state.sessions.borrow_mut();
    store.clear();
    ...
```
Clear `scope_state.waterlines.borrow_mut().clear()` inside this same `scope_state` mutation block on reconnect (D-04/WAT-11: reload clears cache). The existing `store.clear()` (`:270`) and reload pending (`:272`) already perform the reload; just add the waterline clear in the same `registry_mut` pass.

**`expanded_changed`** (`sessions.rs:55-118`) schedules lazy load on expand / cancels on collapse. It must NOT reset waterline (only `set_expanded_in` fold edge does D-02). Verify `expanded_changed`'s `effective_open` logic (`:66` `expanded && host.registry().row_open(...)`) is untouched. Plain incremental events (`session_event` `:120-252`) must NOT touch waterlines (D-04).

---

### 2.8 `packages/desktop/features/workspace-registry/src/focus.rs` (verify-only consumer; `passive_position` invariant)

**Analog:** `feature/focus.rs` (self-pattern).

**`rendered_session_owner` already consumes `rendered_sessions_for`** (`focus.rs:251-272`):
```rust
let sessions = reg.rendered_sessions_for(&scope, &key);
for session in sessions.iter() {
    if session_elem_matches(elem_key, &key, session) {
        return Some((key, elem_key.to_owned()));
    }
}
```
No code change is required — the waterline slice flows through automatically, so waterline-hidden sessions are never matched as rendered owners (D-06, DC-18). Keep exact string equality (`session_elem_matches` `:276-287`, IN-03). Verify nothing else in focus.rs bypasses the slice.

**`passive_position` must NOT treat Show more as passive** (`focus.rs:88-95`):
```rust
fn passive_position(focused: Option<&str>, focus_in_sidebar: bool, elapsed: f64) -> bool {
    match focused {
        None => true,
        Some("prompt") => elapsed <= SESSION_FOCUS_PROMPT_GRACE_SECS + FOCUS_EPS,
        Some(key) if focus_in_sidebar && (key.starts_with("registry-row-") || key == "registry-add-folder-row") => true,
        Some(_) => false,
    }
}
```
The locked Show more key `registry-waterline-more:<dir_key>` deliberately does not start with `registry-row-`, so focus restore will not overwrite focus on it. Do NOT add the Show more prefix to `passive_position`.

**Session focus restore wake key** (`focus.rs:19`) and `poll_focus_restore` (`:332-424`) / `row_focus_lost` (`:426-488`) — untouched.

---

### 2.9 `packages/desktop/apps/desktop/src/workspace/registry.rs` (adapter — verify-only)

**Analog:** adapter self-pattern.

- `Feature::register` (`:533-591`): `poll` at `INGEST_HYDRATE` (`:578-582`) and `after_stream` at `DERIVE_TIMELINE` with `.after_all(&["tick.stream", "jobs.poll"])` (`:583-589`). No new schedule entry is needed for waterline; the lift pass runs inside existing `after_stream` in `lib.rs`.
- `session_stamp` (`:119-162`) and trait impl `session_stamp` (`:418-420`) — Story fixture MUST use this current stamp when seeding `Loaded` rows (D-08). `session_stamp` hashes `source`, `sessions`, `running`, `requests`, `pending`, `inboxes`, `recent_page`, `queue.starts`, `unsent`, subagent/session-menu/session-viewed/permission slots, settings, and session-menu generation; it is the value `flush_loads` compares against (`sessions.rs:314-318`, `:340-345`).
- `has_visible_time_rows` stamp use (`:85`) — no change (D-07 keeps `rendered_sessions_for`).
- `App` implements `WorkspaceRegistryHost` (`:274+`); `registry()` (`:275-277`) returns `&RegistryState` via `slots.get`, `registry_mut()` (`:279-281`) via `slots.get_mut`. No new trait methods are expected for Phase 9 (unlike Phase 8's probe methods). If you add a trait method anyway, implement it on `App` in the SAME wave (cross-batch compile rule).
- `open_tabs_snapshot` (`:366+`) and `active_session_id()` are the host inputs for `is_session_selected`; the lift pass should call `host.open_tabs_snapshot()` once per frame, not per session.

---

### 2.10 `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (Story harness — append variant 9)

**Analog:** Story self-pattern (variant 7/8 wiring).

**Append variant 9 to `VARIANTS` (keep `0..8` byte-identical)** (`:18-28`):
```rust
const VARIANTS: &[(&str, usize)] = &[
    ("Empty", 0),
    ...
    ("Scroll restore & retry", 7),
    ("Availability", 8),
];
```
Add `("Waterline", 9)`. Do NOT change existing entries. `Story::register!` at `:694-696` registers the single `"Workspaces/Registry"` path; no `stories/order.rs` edit needed (single story registration unchanged).

**KEYS (append only, existing bytes unchanged)** (`:46-184`): existing triggers include `'v'` (`:182`, scroll) and `'p'` (`:183`, availability). Add a new `Trigger::key('<unused char>', "...", |s, _| v11::advance_waterline(s))` that is NOT already in `KEYS` (`a,d,x,t,b,g,u,n,f,h,m,q,o,e,s,c,l,y,v,p` used; pick an unused char such as `'w'`). First line of the handler should guard on variant (`if *s.fixture_run.variant != 9 { return; }`) like `v11::advance` (`v11.rs:52-58`).

**`thread_local!` block** (`:30-39`): variant helpers' new statics belong in `v11.rs` (like `AVL_DEMO_STEP`/`AVL_LAST_NOTE` `v11.rs:19-28`) and must be cleared in `v11::reset` (`v11.rs:46-51`). Do not add statics to the parent unless necessary.

**`reset` fixture dispatch** (`:219-382`):
```rust
let value = match *s.fixture_run.variant {
    ...
    7 | 8 => v11::fixture_value(s),
    _ => json!({ "version": "workspace-registry.v1", "entries": [], "scrollTop": 0 }),
};
let scope = active_scope(s);
install(s, scope, &value);
if *s.fixture_run.variant == 8 { v11::seed_fixture(s); }
```
Add `9` to the `7 | 8 => v11::fixture_value(s)` arm and call a variant-9 seed after `install` (like `v11::seed_fixture(s)` for variant 8; guard the variant inside the helper first line). The seed must set `Loaded` rows with current `host.session_stamp(&server)` plus `store.server`, row `server`, `row_index`, `doc.expanded = true` (D-08). Existing variant-6/8 post-install blocks (`:345-381`) untouched.

**Panel/readouts dispatch** (`:544-546`):
```rust
if *s.fixture_run.variant == 7 || *s.fixture_run.variant == 8 {
    root = root.child(v11::panel(s, p));
}
```
Add `|| *s.fixture_run.variant == 9`. Keep the shared `Evidence` notice (`:547-550`) intact.

---

### 2.11 `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (variant 9 helpers)

**Analog:** `v11.rs` (self-pattern — variant 8 helpers `:273-400`; variant 7 helpers `:30-272`).

**Existing helper dispatch guards** (`v11.rs:32-58`, `:60-61`):
```rust
pub(super) fn fixture_value(s: &App) -> serde_json::Value {
    if *s.fixture_run.variant == 8 { return fixture8_value(s); }
    ...
}
pub(super) fn panel(s: &App, p: &Pal) -> El {
    if *s.fixture_run.variant == 8 { return panel8(s, p); }
    ...
}
pub(super) fn reset(_s: &App) {
    PREVIEW_STAGE.set(0);
    LAST_PREVIEW_CHANGED.set(None);
    reset8();
}
```
Add `if *s.fixture_run.variant == 9 { return fixture9_value(s); }` / `{ return panel9(s, p); }` first lines, a `reset9()` called from `reset`, and a `pub(super) fn advance_waterline(s: &mut App)` (or fold into availability advance guard) triggered from `KEYS`.

**Variant 8 helper pattern to mirror** (`v11.rs:273-308`, `:385-400`):
- thread_local demo stage + last-note static (`:19-28`), cleared in `reset8` (`:273`).
- `seed_fixture` (`:283-289`): `let _ = opencode_feature_workspace_registry::prepare(s, 0.0);` then `seed_availability_for_fixture(...)`; set stage/note.
- `fx_tag` helper (`:309`) and `avl_ev` trace line builder (`:310`) formatting exact summary strings; `a1..a4` pure trace cases returning `(String, Vec<String>)` (`:312-384`); `panel8` (`:385-400`) composing `col().key(...).w_full().gap(8.0).role("group").label(...)` + `text(...).wrap().w_full().color(p.text/p.muted/p.faint)` + a preview box `col().key(...).w_full().h(240.0).child(crate::registry::view(s, p))` + an observation-only footer with `persists() == false` and "never click ..." guidance.

**Required variant 9 coverage (D-08):**
- Pure trace on `>= 51` synthetic slice (fixed labels/summaries) using the pure `waterline` helpers:
  - `index 49 → 50` lift; `index 50 → no lift`;
  - selected `idle`/`failed` lift vs non-selected `unread`/`failed`/`idle` no lift (`required_row` matrix);
  - fold baseline (including merged `auto_high` max per D-02);
  - monotonic/steady zero-mutation (no `stored`/`auto_high` change when `required <= current`);
  - document JSON has no `waterline`/`watermark`/`revealed` keys.
- Real-view preview with `seed_sessions_for_fixture` (current stamp), where clicking the real Show more row runs the real `waterline::show_more` edge and stays inside the Story (no `open_session`/`open_draft_in` navigation).
- No assertion macros/`panic!`/`unwrap`/`expect` in helpers; `.wrap().w_full()`; only `p.text`/`p.muted`/`p.faint`; label `persists() == false` / model-only / no-network.
- Keep `v11.rs <= 520` raw lines; if needed compact existing variant 7/8 formatting, but never change variant 7/8 observable strings/summaries (append-only).

**Import list** (`v11.rs:7-14`): Story imports pure APIs from the feature crate root, e.g.:
```rust
use opencode_feature_workspace_registry::{
    AvailabilityEffect, AvailabilityEvent, AvailabilityState, HostPlatform, KnownAvailability, ProbeAnswer,
    ProbeFailKind, ProbeTag, RowAvailability, ScrollEffect, ScrollEvent, ScrollPhase, ScrollState, WorkspaceRegistry,
    availability_step, directory_key, scroll_step, seed_availability_for_fixture,
};
```
Add the waterline pure exports there (`waterline_step`/`show_more`, `WaterlineState`, `required_row`, `effective`, `next_waterline`, `fold_baseline`, `seed_sessions_for_fixture`, etc.) only if `lib.rs` re-exports them — keep the list compact for line budget.

---

### 2.12 i18n plural keys — `crates/opencode-i18n/locales/rune/en.json` and `zh.json`

**Analog:** existing plural pair `rune.sections.closeAll.*`.

`en.json:455-456`:
```json
  "rune.sections.closeAll.one": "Close tab",
  "rune.sections.closeAll.other": "Close all {{count}} tabs",
```
`zh.json:363-364`:
```json
  "rune.sections.closeAll.one": "关闭标签页",
  "rune.sections.closeAll.other": "关闭全部 {{count}} 个标签页",
```
`en.json` registry block end (`:895-921`) — insert `rune.registry.showMore.one` + `rune.registry.showMore.other` near the other `rune.registry.*` keys (e.g., after `rune.registry.noSessions` `:902`, or before `"rune.registry.time.now"` `:918`), keeping valid JSON and trailing comma correctness. `zh.json` registry block (`:620-646`) — insert `rune.registry.showMore.other` only (Chinese CLDR only has `other`; D-05/DC-13 explicitly `zh` `.other`). Other locales are untouched and fall back to `en` (CONTEXT Integration Points); do not edit `locales/fill/*` or other `locales/rune/*`.

**Callsite rendering** (`opencode-i18n/src/lib.rs:81-95` `plural!`): base key has no `rune.` auto-prefix — pass the full key:
```rust
let label = opencode_i18n::plural!("rune.registry.showMore", remaining);
```
Existing usage examples: `features/windows/src/taskbar.rs:61`, `crates/session-view/src/tools/trigger_inner.rs:251`. `plural!` takes a literal base key and casts the count to `u64`. Wording guide (planner/UI-SPEC may finalize exact copy): en `.one` "Show 1 more" / `.other` "Show {{count}} more"; zh `.other` "显示更多 {{count}} 条" (requirement-v2 wording "Show N more" / "显示更多 N 条", `N = remaining_hidden = total - effective`, DC-13).

**Guardrail:** `scripts/tables-check.sh` checks `locales/rune/*.json` translation coverage and unknown keys against `en.json` (missing coverage is reported; unknown keys fail). Add both keys to `en.json` and the `zh.json` `.other` sibling together; the `plural_key!` compile check validates `.one`/`.other` coverage for the keys used in code.

---

## 3. Shared Patterns (Cross-Cutting — Apply Across Plans)

### 3.1 The Single Slice Switch Point & its 7 Consumers
Verified call sites of `rendered_sessions_for` (all via `host.registry()`):
1. `view.rs:118` — sidebar render (`if open` branch)
2. `view.rs:496` — `focus_order`
3. `state.rs:500` — `has_visible_time_rows`
4. `lib.rs:482` — `nav_order`
5. `lib.rs:506` — `unread_uids`
6. `lib.rs:536` — `reveal_uid`
7. `focus.rs:264` — `rendered_session_owner`

Keep `pub(crate) fn rendered_sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]>` signature and return type. Every consumer then automatically sees only the waterline-visible slice (WAT-12, DC-18). `view.rs:88-91` and `state.rs:423-428` (`sessions_for`) remain the **full** loaded slice source (needed for `total` and for the lift pass). Do not switch `sessions_for` itself to the waterline slice.

### 3.2 Memory-only, non-reactive state (`ScopeState` `RefCell`), never in the document
Follow `ScopeState` (`state.rs:44-53`) precedent: `scroll`, `sessions`, `availability` are all `RefCell<...>` interior state inside `ScopeState`, never serialized, never part of `WorkspaceRegistry`/`PartialEq`/`to_json`. Add `waterlines: RefCell<...>` the same way (D-01/D-07/WAT-11). Consequence: no schema field, no `WorkspaceRegistry` `PartialEq` change, no `to_json` key (`waterline`/`watermark`/`revealed` must never appear). Keep waterline mutations inside `State` (`registry()` read path); mutating it requires `registry_mut()` only when a real visible change occurs (see §3.4).

### 3.3 Pure helper module + crate-root `pub use` (Story reuse pattern)
`availability.rs` and `scroll.rs` both hold pure machines and are re-exported from `lib.rs:28-33` so the Story (`v11.rs`) can drive deterministic traces. Do the same for `waterline.rs`: pure, host-free functions/types that Story imports via the crate root. `availability.rs` additionally holds the host-aware `poll` driver and `seed_availability_for_fixture`; `scroll.rs` holds `drain`. Mirror that split: pure math in `waterline.rs` + host-aware lift/refresh edge in `lib.rs::after_stream` + fixture seed helper.

### 3.4 Single-`registry_mut()` / zero-storage-write discipline (WR-04 / DBT-05 / D-07)
- `registry_mut()` maps to `slots.get_mut(&WORKSPACE_REGISTRY)` (`adapter/registry.rs:279-281`) and is the reactive write path. Do NOT call it per frame or per row. Compute pending work on `&State` first, then commit all changes (all lifted rows + any stored update) in **one** `registry_mut()` block only when something actually changes.
- Steady frames (`required <= current`, no click, no fold, no lifecycle event): zero state mutation, zero slot bump, zero `to_json`, zero `storage_write_json`.
- Show more click never writes storage: it updates memory `stored` only when `next != stored`, then `tx.instant()` (a redraw, not a storage write). No `set_expanded`/`set_scroll_top`/`storage_write_json`.
- Follow the existing `changed` accumulation style (`changed |= ...`) in `after_stream`/`poll_host_steps` (`lib.rs:328-453`) and the `before != after` compare pattern (`availability.rs:323-332`, `:455-464`, `:483-510`) before committing.

### 3.5 Lifecycle reset points (D-04 / WAT-11) — verified locations
Reset (clear) `ScopeState.waterlines` at exactly these real sites:
| Trigger | Site | How |
|---|---|---|
| New scope / new doc hydrate / reload | `lib.rs:122-159` (`hydrate_scope`, `phase=Ready`, `sessions.clear()` at `:144`; also `phase_tag==1` doc-change bump `:135-139`) | clear `waterlines` in same `registry_mut` block |
| Reconnect cache reload | `sessions.rs:254-276` (`session_reconnected`; `store.clear()` `:270`) | clear in same `scope_state` mutation |
| App refresh/restart | process restart naturally drops memory; full reload path above | — |
| Leaving Custom sidebar mode | `lib.rs:244-313` `clear_disabled_state` (`:282-303` scope loop) | clear in loop |
| Leaving a scope (non-active cleared) | `lib.rs:362-453` `poll_host_steps` scope-changed branch (`:397-405` previous scope) + `bump_generation` (`actions.rs:88-94`) | clear previous scope |
| `install` (Story) | `lib.rs:67-71` new `ScopeState::new` | fresh empty map |
**Never reset** on incremental `session_event` (`sessions.rs:120-252`), on availability flips (only `row_open` gates content), or on Standard↔Narrow shell fold within the same scope.

### 3.6 Dead-code / clippy hygiene (no `#[allow(dead_code)]`)
Public items inside a private `mod waterline;` are dead-code-exempt only if re-exported by `pub use` in `lib.rs` or used in-crate; `pub(crate)` items must have real callers in the same wave. Plan waves so every added helper is wired to its caller in the same compile unit. Feature clippy is `-D warnings`; zero `#[allow(dead_code)]`.

### 3.7 Element key / focus architecture
- Element key space: `row_elem_key("workspace:{key}")` = `registry-row-workspace:{key}` (`workspace_header_key`), `session_elem_key(dir, id)` = `registry-row-session:{dir}:{id}`, menu key = `registry-menu-{dir}`. Show more = `registry-waterline-more:{dir}` (helper `more_elem_key`, single source).
- Logical keys in `focus_order` (`workspace:...`, `session:...`, plus the new Show more logical key) are mapped to element keys in `on_row_key` (`view.rs:522-525`). Add a mapping helper so the Show more logical key yields `more_elem_key`, not `row_elem_key(...)`.
- Focus handoff on terminal click: `tx.focus(workspace_header_key(dir_key), tx.focus_visible())` (`workspace_header_key` at `view.rs:43-45`, exact pattern of `apply_focus_effect` `focus.rs:309-313`).
- Do NOT add `.cursor(...)` to the Show more button (guardrail `cursor-allow.mjs` requires every cursor call allowlisted) and do NOT add animations (D-06).

### 3.8 UI tokens & a11y (`view.rs` / `row_view.rs` / `status.rs` conventions)
- Use semantic tokens only: `p.text`, `p.muted`, `p.faint`, `p.hover`, `p.pressed`, `p.icon_faint`. No raw colors/hues.
- Row a11y idioms: `.role("button")`, `.label(...)` / `.label_static(...)`, `.append_control_description(...)`, `.focusable(true).press_on_return()`, `.focus_inset(p)`, `.hover(...)`, `.press(...)` (`row_view.rs:76-108`, `view.rs:310-382`, `:405-443`).
- Text: `.dir(rune::Direction::Auto)`; `single_line_title` for titles (`view.rs:276`, `row_view.rs:63`); `.truncate_fade()`; `.wrap().w_full()` for readout text in Story.
- Status primary resolution: `RegistryStatusCandidates::resolve()` (`status.rs:62-77`); do not reorder priority. Show more row carries `.append_control_description(...)` context (e.g. remaining count / "shows N more sessions" localized) per D-06.

### 3.9 Story variant append-only contract
- `VARIANTS` `0..8` stay byte-identical; append `("Waterline", 9)`.
- `KEYS` existing entries stay byte-identical; append a new trigger with a previously unused char and a variant guard as the first statement (see `v11::advance` `v11.rs:52-58`).
- `fixture_value`/`panel`/`reset`/`seed_fixture` dispatch by `*s.fixture_run.variant` first line (see `v11.rs:32-33`, `:60-61`) — add variant 9 branch at top or to the dispatch match.
- Reset all new `thread_local!` statics in `reset` (`v11.rs:46-51`).
- Fixture must be `persists() == false`; no assertion macros; no network; no real storage writes; evidence labeled `[Model/Story — persists()==false]`.
- Raw-line budgets: `v11.rs <= 520`, main Story `<= 720`; never run `cargo fmt`/`rustfmt` on Story files.
- Fixture seed trap: `Loaded` rows MUST use the current `host.session_stamp(&server)` (`adapter/registry.rs:119-162`, `:418-420`) plus `store.server`, row `server`, `row_index`, and `doc.expanded = true`, or next-frame `flush_loads` (`sessions.rs:285-345`) will overwrite the seed.

### 3.10 Verification / evidence discipline (D-09 / ACC-01 / no tests)
- No `#[test]`/`#[cfg(test)]`/test files/mocks; no `cargo test`.
- From `packages/desktop` cwd: `cargo build -p opencode-desktop`; feature clippy `-D warnings`; `pwsh scripts/web.ps1 -Check`; `pwsh scripts/guardrails.ps1` (14/14); manual read-only untracked `.rs` check (raw line cap `<=800`, zero test attributes/paths, zero `use crate::*;`, `#![forbid(unsafe_code)]` in feature `lib.rs:8`, folder-shape family, `rg` for test attrs + `std::time::Instant`/`SystemTime`); confirm `git diff --cached --name-only` is empty.
- No `std::time::Instant` / `SystemTime::now` (banned on wasm by `web.ps1 -Check`); use logical `now`/`tx.clock()` and `rune::time::Instant` if ever needed (AGENTS.md Rust best practices).
- Evidence classes recorded separately with zero cross-class upgrade; `index=50` only Model/Story; human visual/keyboard rows stay `pending (manual/human-attended)`.
- No `git add`/`git commit`.

---

## 4. Zero-Diff & Forbidden Surfaces (Do Not Assign Edits Here)

- `features/workspace-registry/src/model.rs` — do NOT add waterline fields/keys; `WorkspaceRegistry` `to_json` (`:160`) and `PartialEq` must remain waterline-free (D-07/WAT-11).
- `features/workspace-registry/src/session_cache.rs` — no waterline changes; keep `SessionStore`/`RowLoad` shapes (only read/seed via `seed_sessions_for_fixture` with current stamp).
- `features/workspace-registry/src/host.rs` — no new trait methods expected for Phase 9 (unlike Phase 8); if none added, `App` (`adapter/registry.rs:274+`) needs no trait-impl edit.
- `packages/desktop/crates/opencode-i18n/locales/fill/*.json` and other `locales/rune/*.json` — do not edit; fall back to `en`.
- `apps/desktop/src/stories/order.rs`, `stories/shell/mod.rs`, `shell/tabs/actions.rs`, `react.rs`, `incoming.rs` — do not edit.
- `packages/core`, Protocol, Server, Schema, TUI, pinned `anomalyco/rune`, `packages/desktop/Cargo.toml` (no new deps), `struct App` (no new fields).
- `scripts/*-exceptions.txt` — never add exceptions; `folder-shape`, `file-size`, `arch-check` exceptions stay empty.
- `features/workspace-registry/src/view.rs` existing row markup: do NOT rewrite session row markup for lifted rows; pass `&sessions[..shown]` through existing `row_view::session_rows` (D-06, m-2).
- `packages/desktop/features/workspace-registry/src/lib.rs::reveal_uid` (`:523-546`) / `focus_order` must not call `scroll_into_view` for unmounted keys; `reveal_uid` already returns `false` when unmatched.

---

## 5. No Analog Found

No file is without a role analog. Two items are new *concepts* with strong structural analogs:

| Item | Role | Data Flow | Reason / Closest Analog |
|---|---|---|---|
| `waterline.rs` pure math (waterline formula/state) | service | transform | No existing waterline module exists; closest structural analog is `availability.rs` (pure state machine + `pub` exports + fixture seed) and `scroll.rs` (plain-field state + pure `step` + runner). Follow their module shape; formulas are locked by D-01/D-03/D-05. |
| `seed_sessions_for_fixture` | utility | CRUD (in-memory seed) | No existing session fixture seed helper; closest is `availability.rs::seed_availability_for_fixture` (`:483-510`) for the `persists()` guard + before/after commit pattern. Must use current `host.session_stamp(&server)` (`adapter/registry.rs:119-162`). |
| Show more row/button builder | component | render transform | No waterline button exists; closest is `view.rs::add_folder_row` (`:215-249`) and `row_view.rs:76-108` for row element/a11y + `view.rs:405-443` quick-new for `.append_control_description`. |

---

## 6. Metadata

**Analog search scope:** `packages/desktop/features/workspace-registry/src/`, `packages/desktop/apps/desktop/src/workspace/`, `packages/desktop/apps/desktop/src/stories/shell/`, `packages/desktop/crates/opencode-i18n/`.
**Files scanned:** 17 workspace-registry feature `.rs` + 1 adapter `registry.rs` + 2 Story `.rs` + 2 locale JSON + i18n macro sources + `workspace_registry.rs` + `v11.rs` + `08-PATTERNS.md` (format reference).
**Tracked-source gate:** all cited analog files verified git-tracked (`git ls-files -- <path>` non-empty): `features/workspace-registry/src/{actions,availability,dialog,focus,host,lib,model,path,project,row_view,scroll,session_cache,sessions,state,status,time,view}.rs`, `apps/desktop/src/stories/shell/workspace_registry.rs`, `apps/desktop/src/stories/shell/workspace_registry/v11.rs`, `apps/desktop/src/workspace/registry.rs`, `crates/opencode-i18n/locales/rune/{en,zh}.json`, `crates/opencode-i18n/src/lib.rs`, `apps/desktop/src/stories/order.rs`. No `.gsd`/capability mirror paths used.
**Analog search date:** 2027-01-01

---

*Phase: 9-UI-05 会话水位线与 Show more*
*Pattern map gathered: 2027-01-01*
