# Phase 2: Custom Sidebar Layout Mode & Navigation Surface - Pattern Map

**Mapped:** 2026-12-27
**Files analyzed:** 9 modified/target files (plus verification-only surfaces)
**Analogs found:** 9 / 9 (baseline files are being retained and patched; no new files)
**Mode:** retain/audit/fix existing uncommitted Phase 2 baseline (G1–G6); no rewrite, no new abstractions, no automated tests.

> Tracking note: `features/workspace-registry/*` and `apps/desktop/src/workspace/registry.rs` are untracked working-tree baseline files (`git status` `??`), not gitignored mirrors; they are the Phase 2 edits themselves. All advisory analogs below (`shell/*`, `features/settings/*`, i18n) are git-tracked (`git ls-files` confirmed for `pages/sidebar_nav.rs`; other listed files are `M` in the index). Never reference `.gsd/capabilities/...` mirror paths.

## File Classification

| Target File | Role | Data Flow | Closest Analog / Current Pattern Source | Match Quality |
|---|---|---|---|---|
| `packages/desktop/features/settings/src/pages/sidebar_nav.rs` (G1) | component / settings hook | request-response | `shell/nav/layout_state.rs:339-354` `sync_tab_layout`; `shell/tabs/actions.rs:385-398` `toggle_sidebar` | role-match |
| `packages/desktop/features/settings/src/lib.rs` (G4 `home_search`) | model/domain predicate | CRUD/read | `new_navigation.rs:160-174` `recent_list()`/`registry_list()`; `features/settings/src/lib.rs:439-443` | exact (same file patch) |
| `packages/desktop/apps/desktop/src/shell/tabs/actions.rs` (G4 `uses_drafts_section`, nav dispatch) | shell model/dispatch | event-driven / request-response | `shell/tabs/navigation.rs:117-169` exhaustive `NavSurface` match | exact |
| `packages/desktop/apps/desktop/src/workspace/system/notifications.rs` (keep reveal, G4 effect) | shell service | event-driven | own `open_session_from_notification` lines 373-395 | exact |
| `packages/desktop/apps/desktop/src/shell/view/composer.rs` (G4 composer predicate) | shell view helper | request-response | `shell/view/sidebar.rs:281-291` `sidebar_sessions_stamp` | role-match |
| `packages/desktop/apps/desktop/src/shell/view/sidebar.rs` (X-01 region inputs / gutter) | shell view/region cache | streaming/cache | own `region_inputs` lines 296-345; `workspace/registry.rs:62-99` | exact |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` (G2 gutter in stamp, G3 title fallback, G5 thinness) | adapter (object-safe host) | projection / CRUD | `features/settings/src/host.rs:33-65` (trait boundary); `features/workspace-registry/src/host.rs:78-120` | role-match |
| `packages/desktop/features/workspace-registry/src/view.rs` (G3 fallback target, G6 both-empty container) | view/component | CRUD/list render | own `sidebar()` lines 45-174; `mode_card.rs:36-66` focus/a11y conventions | exact |
| `packages/desktop/features/workspace-registry/src/lib.rs` / `actions.rs` (audit only) | service / state machine | CRUD + hydration gate | `state.rs:11-40` `Phase` explicit state machine | exact |
| i18n `crates/opencode-i18n/locales/rune/{en,zh}.json` (verify only) | config | transform | existing `navigation.setting.mode.registry*` / `rune.registry.*` keys | exact |

## Pattern Assignments

### 1. Settings selection hook — `features/settings/src/pages/sidebar_nav.rs` (G1, SET-03)

**Analog:** `apps/desktop/src/shell/nav/layout_state.rs` + `apps/desktop/src/shell/tabs/actions.rs`.
Current call order (`sidebar_nav.rs:16-23`):

```rust
fn pick_mode(host: &mut dyn SettingsHost, mode: NavMode, tx: &mut Tx) {
    let previous = host.settings().new_navigation.mode;
    change_settings(host, |x| x.new_navigation.mode = mode);
    if mode == NavMode::Registry && previous != NavMode::Registry {
        host.open_sidebar(tx);
    }
    host.sync_tab_layout(tx);
}
```

Why broken: `open_sidebar` (`layout_state.rs:330-335`) calls `toggle_sidebar`, which early-returns while `shows_sidebar()` is false (`tabs/actions.rs:385-389`, `shows_sidebar = tab_layout().has_sidebar() && !narrow`); the layout only becomes Vertical inside `sync_tab_layout` (`layout_state.rs:339-354`). `change_settings` (`features/settings/src/lib.rs:676-681`) persists only touched keys and calls `host.on_settings_changed()`, so the settings side is already correct.

**Target pattern (fix order):** `change_settings` → `host.sync_tab_layout(tx)` → `host.open_sidebar(tx)` when entering `Registry` from another mode. No change to `SettingsHost` trait defaults (`features/settings/src/host.rs:62-65`) or `new_navigation.rs` serialization.

### 2. Non-`NavSurface` predicates — G4

**Analog:** exhaustive `NavSurface` dispatch (`shell/tabs/navigation.rs:117-134`) vs. legacy `recent_list()` predicates.

- `features/settings/src/lib.rs:439-443`: doc says "the sidebar has no Search button"; Registry keeps top actions (`shell/view/sidebar.rs:356-359` `show_actions = nav_surface() != Sessions`), so `home_search` should return `self.new_navigation.recent_list()` only. Keep `effective_tab_layout` Registry→Vertical mapping (`lib.rs:445-451`) untouched.
- `shell/tabs/actions.rs:430-434`: `uses_drafts_section` drives empty-draft reuse/pruning (`open_draft_tab`, lines 465-485) and notification eligibility (`workspace/system/notifications.rs:498-504`). A-1 requires all open drafts (including blank) to stay visible; revert to `recent_list()` only.
- **Keep**: `notifications.rs:388-394` Registry reveal branch; `session/meta/status.rs:502-505` `needs_inbox_requests`; `workspace/servers/adapter.rs:310-313` sidebar snapshot gate.
- **Include Registry**: `shell/view/composer.rs:164-169` `sidebar_shows_draft_title` — add `|| s.nav_surface() == NavSurface::Registry` so draft title typing refreshes the A-1 strip (`matches!(s.nav_surface(), NavSurface::Sessions | NavSurface::Registry)`).

**Pattern to copy for every predicate audit:** match the explicit `NavSurface` shape (`tabs/actions.rs:769-773`, `tabs/navigation.rs:117-134`) and prefer official Tabs behavior when ambiguous; do not hide Registry in `recent_list()`/`manual_list()`.

### 3. Registry sidebar stamp + scroller gutter — `shell/view/sidebar.rs` / `workspace/registry.rs` (G2, X-01)

**Analog:** existing native gutter tuple in `sidebar.rs:340-344`:

```rust
[crate::shell::navigation::list::SCROLL_KEY, crate::tabs::sections::SCROLL_KEY, "plugin-sidebar-footer-scroll"]
    .map(|key| opencode_ui::scroller::gutter(key) > 0.0),
```

and `sidebar_sessions_stamp` (`sidebar.rs:281-292`) which routes Registry to `crate::registry::stamp(s)`. Registry's scroller key is `view::scroll_key(scope)` (`features/workspace-registry/src/view.rs:30-35`, `workspace-registry-scroll:<scope>`).

**Target pattern:** add the active-scope Registry gutter boolean (`opencode_ui::scroller::gutter(view::scroll_key(&scope)) > 0.0`, via a small helper in `workspace/registry.rs`) to `registry::stamp` (or the sidebar `region_inputs` tuple) without hashing streaming content. Keep tracked reads in `stamp`/`session_stamp` (`workspace/registry.rs:65-169`) narrow; do not add polls/wakeups.

### 4. Adapter projection — `workspace/registry.rs` (G3, G5, PLUGIN-03)

**Analog:** `WorkspaceRegistryHost` trait boundary (`features/workspace-registry/src/host.rs:78-120`); adapter header comment (`workspace/registry.rs:1-6`).

- **G3 title fallback** (lines 356-371): when `session_untracked(&tab.id)` returns `Some(session)`, project `session.title.to_string()` even if empty/whitespace so feature view (`features/workspace-registry/src/view.rs:261-268`) picks `rune.session.untitled`; only use `tab.title` when session metadata is absent. Directory fallback stays as is.
- **G5 thinness**: keep adapter projection-only. `session_rows` filter (lines 317-329) and `open_session` (lines 243-248) are documented accepted boundaries for Phase 2 (record as Phase 4 follow-up; do not add new business rules). `host_platform` keeps `HostPlatform::current()` (`path.rs:22-39` known limitation) — document, do not claim cross-OS path correctness.
- **A-1 snapshot** (`open_tabs_snapshot`, lines 254-304) is approved official projection; keep ordering/dedup. If the strip can render a closing tab absent from keyboard nav, filter consistently in the snapshot (`tab_visible` already used) or record non-blocking.

### 5. Registry view container and strip — `features/workspace-registry/src/view.rs` (G6, G3, UI-01)

**Analog:** existing `sidebar()` body (`view.rs:45-174`) and UI-SPEC §4 list container `registry-list-content` (`col` gap 3 pb 10).

Current both-empty branch (`view.rs:70-78`) returns bare `empty_state`, skipping `registry-list-content`:

```rust
let content = if visible.is_empty() && tabs.is_empty() {
    empty_state::<H>(s, p)
} else {
    let mut body = col().key("registry-list-content").w_full().gap(ROW_GAP).pb(10.0);
```

**Target pattern:** always build the `registry-list-content` column (`gap(ROW_GAP) pb(10.0)`); inside it render strip (if tabs non-empty) → `empty_state` when `visible.is_empty()` (strip + empty state coexist when tabs exist) → workspace rows + `session_rows` → `add_folder_row` only when list non-empty. Keep `registry-empty` key and `registry-scroll` `opencode_ui::scroller::scroller(scroll_key(&scope))` (`view.rs:141-174`).

Row/interaction/a11y patterns to preserve: `row().role("button").label(...).focusable(true).press_on_return().focus_inset(p)` (`open_tabs_strip` 277-314, `workspace_row` 368-483, `session_rows` 538-589); status icons + `a11y_hidden` + `sessionStatus` label (595-627); `focus_order`/`on_row_key` keyboard traversal with `scroll_into_view_in` (629-689); drag via `drag_step` (691-758). No visual/token changes needed.

### 6. Hydration gate / actions audit — `features/workspace-registry/src/lib.rs`, `actions.rs` (PLUGIN-01/03, read-only)

**Analog:** explicit state machine `Phase` (`state.rs:11-40`) and scope generation guards (`actions.rs:243-246`, `lib.rs:206-234`).

Preserve: `poll` gates `hydrate_scope`/`sync_spelling`/scroll restore on `host.registry_enabled()` (`lib.rs:276-283`); `drain_scroll` checks enabled + `persists && is_ready` (`lib.rs:159-204`); `apply_change`/`register_in` write only `Ready` when `persists` and bump `BootedDirty` (`actions.rs:87-131,175-218`); picker callback rechecks scope/generation/enabled (`actions.rs:312-326`). No source edits expected here beyond audit.

## Shared Patterns

### Object-safe thin host + `StateSlots`
**Source:** `features/settings/src/host.rs:33-65` trait conventions; `apps/desktop/src/workspace/registry.rs:25,178-344,395-442` (`WORKSPACE_REGISTRY` slot, `Feature::register`).
**Apply to:** any adapter edit. No new `struct App` fields (guardrail `<= 94`); state lives in `Slot`/`StateSlots`; feature crate owns rules, app projects official state/actions.

### Exhaustive `NavSurface` dispatch
**Source:** `shell/tabs/actions.rs:769-785`, `shell/tabs/navigation.rs:117-169,241-254`, `shell/view/sidebar.rs:281-292,485-493`, `shell/view/mod.rs:775-799`.
**Apply to:** any touched match. Keep `Narrow` first; `Registry` explicit; selection/pinned shortcut suppression unchanged (`selection/mod.rs:106-111,291`, `selection/model.rs:140-144`, `pinned_area/split.rs:133`).

### Semantic tokens, focus, RTL, reduced motion, i18n
**Source:** `mode_card.rs:36-66,146-158`; `view.rs` rows; i18n `en.json:893-919`, `zh.json:618-619`.
**Apply to:** any UI touch. `Pal`/`kit` only (no hex), `FocusExt` (`focus_default`/`focus_inset`/`focus_group`/`focus_selected`), `Direction::Auto`, `mirror_in_rtl`, `s.reduced_motion()` static ring, `t!` keys only (no hardcoded Chinese; en base + zh parity). Existing keys match UI-SPEC copy; search keywords wired at `search/mod.rs:297-301` and `sidebar_nav.rs:45-55` (`settings-navigation-mode` ↔ `setting-settings-navigation-mode`).

### Explicit state machines and thin feature boundary
**Source:** `state.rs:11-40,126-265`; `host.rs:1-6`; `AGENTS.md` "Explicit state machines".
**Apply to:** don't encode new booleans/flags; reuse `Phase`, `DragState`, `DialogState`; keep App edits small local branches.

## Shared Constraints (planner/executor)

- **No automated tests**: no `#[test]`, `#[cfg(test)]`, test files, mocks; verify with `cargo check -p opencode-feature-workspace-registry --offline`, `cargo check -p opencode-desktop --offline`, clippy/build, `pwsh scripts/guardrails.ps1`, existing Story (`Workspaces/Registry` at `stories/order.rs:152`, `Settings/Page` / `Layout switch` Story), `--fixture`/live observation only. Real-host persistence gate deferred to Phase 3/5.
- **Guardrails**: `<= 800` lines in `apps/desktop`/`features` (all touched files currently under cap; watch `view.rs` ~758 and `actions.rs` ~538), `struct App <= 94` fields, no `use crate::*;` wildcards, dialogs use `DialogSize` presets, i18n `tables-check` key coverage (`en.json` base), no private paths/hostnames, no `#[allow]` creep.
- **Zero change when Registry not selected**: official Tabs/Sessions/Narrow behavior/settings/storage/shortcuts untouched; Registry storage only via `storage_key(scope)` + hydration gate; no new dependencies or settings fields (`newNavigation.mode = "registry"` only).
- **Don't hand-roll**: no copied official sidebar/list/status derivation; no custom scroller; no new settings page/search UI; no session lifecycle work (Phase 3/4) in this phase.

## No Analog Found

| File | Role | Data Flow | Reason / Disposition |
|---|---|---|---|
| `HostPlatform::current()` source for remote server OS (`workspace/registry.rs:27-30`) | host capability | projection | No active-server platform source exists in repo; documented Phase 2 limitation, keep as is |

## Metadata

**Analog search scope:** `packages/desktop/apps/desktop/src/{shell,workspace,stories,dialogs}`, `packages/desktop/features/{settings,workspace-registry}/src`, `packages/desktop/crates/opencode-i18n/locales/rune`
**Files scanned:** ~20 (targeted reads; large files read by offset)
**Pattern extraction date:** 2026-12-27

## PATTERN MAPPING COMPLETE
