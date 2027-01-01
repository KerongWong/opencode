//! Pure session waterline math (UI-05) and memory-only per-row waterline state.
//!
//! Every pure helper here performs zero I/O, host, `Tx`, clock, session-cache or document reads:
//! it only transforms passed values (`WaterlineState`, statuses, selection flags, counts).
//! `WaterlineState` lives exclusively in `ScopeState` memory (`ScopeState::waterlines`) and never
//! becomes part of `workspace-registry.v1`, `WorkspaceRegistry`, `PartialEq` or the document JSON.

use std::rc::Rc;

use opencode_kit::servers::ServerScope;
use opencode_ui::focus::FocusExt;
use opencode_ui::palette::Pal;
use rune::{El, KeyEvent, Tx, row, text};

use crate::host::{OpenTabInfo, RegistrySession, RegistryStatus, WorkspaceRegistryHost};
use crate::row_view::is_session_selected;
use crate::session_cache::RowLoad;
use crate::view::take_drag_press;

/// Initial visible row count before any Show more activation or lift.
pub const BASE_ROWS: usize = 5;
/// Number of rows revealed by one Show more activation (a tail `<= MORE_STEP` reveals all).
pub const MORE_STEP: usize = 5;
/// Auto-lift bound: only 0-based session indices below this limit contribute (CR-02 `index < 50`).
pub const LIFT_LIMIT: usize = crate::project::SESSION_LIMIT;

/// Memory-only waterline state for one normalized workspace key. `stored` changes only on Show
/// more, fold reset or lifecycle reset; `auto_high`/`required` are written by the lift pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WaterlineState {
    pub stored: usize,
    pub auto_high: usize,
    pub required: usize,
}

/// Whether 0-based `index` contributes a lift: below the lift limit and either selected or in an
/// attention status (`Working`, `Approval`, `Input`).
pub fn required_row(index: usize, status: RegistryStatus, selected: bool) -> bool {
    index < LIFT_LIMIT
        && (selected
            || matches!(
                status,
                RegistryStatus::Working | RegistryStatus::Approval | RegistryStatus::Input
            ))
}

/// Highest `index + 1` among contributing rows within the lift limit, `0` when none contributes.
pub fn required_waterline(rows: &[(RegistryStatus, bool)]) -> usize {
    rows.iter()
        .enumerate()
        .take(LIFT_LIMIT)
        .filter(|(index, row)| required_row(*index, row.0, row.1))
        .map(|(index, _)| index + 1)
        .max()
        .unwrap_or(0)
}

/// Locked effective visible count: `min(total, max(BASE_ROWS, stored, auto_high, required))`.
pub fn effective(total: usize, stored: usize, auto_high: usize, required: usize) -> usize {
    total.min(BASE_ROWS.max(stored).max(auto_high).max(required))
}

/// Hidden session count after the effective waterline.
pub fn remaining_hidden(total: usize, effective: usize) -> usize {
    total.saturating_sub(effective)
}

/// Next `stored` waterline after one Show more activation; a tail `<= MORE_STEP` reveals all.
pub fn next_waterline(stored: usize, effective: usize, auto_high: usize, total: usize) -> usize {
    let base = stored.max(effective).max(auto_high);
    if total <= base {
        base
    } else if total - base <= MORE_STEP {
        total
    } else {
        (base + MORE_STEP).min(total)
    }
}

/// Fold baseline (D-02): merges the pre-fold lift high-water into the reopened baseline.
pub fn fold_baseline(required_at_fold: usize, auto_high: usize) -> usize {
    BASE_ROWS.max(required_at_fold).max(auto_high)
}

/// Fold reset (D-02): `stored` becomes the merged baseline and `auto_high`/`required` clear.
pub fn fold_reset(state: &WaterlineState, required_at_fold: usize) -> WaterlineState {
    WaterlineState {
        stored: fold_baseline(required_at_fold, state.auto_high),
        auto_high: 0,
        required: 0,
    }
}

/// Whether `required` must raise the monotonic auto-lift high-water above the current floor.
pub fn needs_lift(state: &WaterlineState, required: usize) -> bool {
    required > state.stored.max(state.auto_high).max(BASE_ROWS)
}

/// Applies a lift when `required` exceeds the current floor; returns whether it changed.
pub fn apply_lift(state: &mut WaterlineState, required: usize) -> bool {
    if !needs_lift(state, required) {
        return false;
    }
    state.auto_high = required;
    state.required = required;
    true
}

/// One Show more activation: returns true only when `stored` actually changed.
pub fn show_more(state: &mut WaterlineState, total: usize) -> bool {
    let shown = effective(total, state.stored, state.auto_high, state.required);
    let next = next_waterline(state.stored, shown, state.auto_high, total);
    if next == state.stored {
        return false;
    }
    state.stored = next;
    true
}

/// Story fixture session seed for non-persistent in-memory hosts only: writes `Loaded` rows with
/// the current host session stamp (so the next load flush does not overwrite the seed), marks
/// each seeded row expanded in memory, indexes every seeded session and clears the scope's
/// waterline state. Never writes host storage or the document JSON.
pub fn seed_sessions_for_fixture(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    rows: Vec<(String, Vec<RegistrySession>)>,
) -> bool {
    if host.persists() || !host.registry().scopes.contains_key(scope) {
        return false;
    }
    let server = host.active_server();
    let stamp = host.session_stamp(&server);
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(scope) else {
        return false;
    };
    scope_state.waterlines.borrow_mut().clear();
    for (key, _) in &rows {
        if key.is_empty() {
            continue;
        }
        if let Some(doc) = scope_state.phase.document_mut() {
            doc.set_expanded(key, true);
        }
    }
    let mut store = scope_state.sessions.borrow_mut();
    let _ = store.ensure_server(&server);
    let mut seeded = false;
    for (key, sessions) in rows {
        if key.is_empty() {
            continue;
        }
        for session in &sessions {
            store.index_session(&session.id, &key);
        }
        store.entries.insert(
            key.clone(),
            RowLoad::Loaded {
                stamp,
                rows: Rc::from(sessions),
            },
        );
        store.dirty.remove(&key);
        store.touch_directory(&key);
        seeded = true;
    }
    seeded
}

/// Highest `index + 1` over the full loaded row slice (`take(LIFT_LIMIT)`) whose resolved primary
/// status is an attention status or whose row is selected by the shared predicate.
pub(crate) fn required_for_sessions(
    sessions: &[RegistrySession],
    tabs: &[OpenTabInfo],
    active_session_id: Option<&str>,
) -> usize {
    sessions
        .iter()
        .take(LIFT_LIMIT)
        .enumerate()
        .filter(|(index, session)| {
            required_row(
                *index,
                session.status.resolve(),
                is_session_selected(session, tabs, active_session_id),
            )
        })
        .map(|(index, _)| index + 1)
        .max()
        .unwrap_or(0)
}

/// Fold reset edge (D-02): computes `required_at_fold` over the full loaded row slice and writes
/// the merged baseline into memory only when it differs from the current row state. Never writes
/// persisted `expanded`, scroll or storage.
pub(crate) fn fold(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, dir_key: &str) -> bool {
    if !host.registry().scopes.contains_key(scope) {
        return false;
    }
    let current = host.registry().waterline_for(scope, dir_key);
    let required_at_fold = {
        let server = host.active_server();
        let tabs: Vec<OpenTabInfo> = host
            .open_tabs_snapshot()
            .into_iter()
            .filter(|tab| tab.server == server)
            .collect();
        let active = host.active_session_id().map(str::to_owned);
        let sessions = host.registry().sessions_for(scope, dir_key);
        required_for_sessions(&sessions, &tabs, active.as_deref())
    };
    let next = fold_reset(&current, required_at_fold);
    if next == current {
        return false;
    }
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(scope) else {
        return false;
    };
    scope_state.waterlines.borrow_mut().insert(dir_key.to_owned(), next);
    true
}

/// Host-aware per-frame lift pass: computes pending lifts read-only and commits at most one
/// batched write when at least one row's `required` exceeds its current floor. Steady frames,
/// disabled modes and scopes without a document or candidates return false with no mutation.
pub(crate) fn lift(host: &mut dyn WorkspaceRegistryHost) -> bool {
    if !host.registry_enabled() {
        return false;
    }
    let scope = host.active_scope();
    let platform = host.host_platform();
    let candidates: Vec<(String, Rc<[RegistrySession]>)> = {
        let reg = host.registry();
        let Some(doc) = reg.get(&scope) else {
            return false;
        };
        let mut out = Vec::new();
        for entry in doc.visible() {
            let key = crate::path::directory_key(&entry.directory, platform);
            if key.is_empty() || !reg.row_open(&scope, &key) {
                continue;
            }
            let sessions = reg.sessions_for(&scope, &key);
            if sessions.len() > BASE_ROWS {
                out.push((key, sessions));
            }
        }
        out
    };
    if candidates.is_empty() {
        return false;
    }
    let server = host.active_server();
    let tabs: Vec<OpenTabInfo> = host
        .open_tabs_snapshot()
        .into_iter()
        .filter(|tab| tab.server == server)
        .collect();
    let active = host.active_session_id().map(str::to_owned);
    let pending: Vec<(String, usize)> = {
        let reg = host.registry();
        candidates
            .into_iter()
            .filter_map(|(key, sessions)| {
                let required = required_for_sessions(&sessions, &tabs, active.as_deref());
                let state = reg.waterline_for(&scope, &key);
                needs_lift(&state, required).then_some((key, required))
            })
            .collect()
    };
    if pending.is_empty() {
        return false;
    }
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(&scope) else {
        return false;
    };
    let mut map = scope_state.waterlines.borrow_mut();
    for (key, required) in pending {
        let entry = map.entry(key).or_default();
        entry.auto_high = required;
        entry.required = required;
    }
    true
}

/// Show more activation edge (D-05): reveals the next step in memory only. Returns `None` for a
/// stale scope/generation or collapsed row, otherwise `Some(button_still_rendered)`.
pub(crate) fn activate_show_more(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    dir_key: &str,
) -> Option<bool> {
    if !crate::actions::is_current(host, scope, generation) || !host.registry().row_open(scope, dir_key) {
        return None;
    }
    let total = host.registry().sessions_for(scope, dir_key).len();
    let mut state = host.registry().waterline_for(scope, dir_key);
    let changed = show_more(&mut state, total);
    if changed && let Some(scope_state) = host.registry_mut().scopes.get_mut(scope) {
        scope_state.waterlines.borrow_mut().insert(dir_key.to_owned(), state);
    }
    let shown = effective(total, state.stored, state.auto_high, state.required);
    Some(shown < total)
}

/// Render the localized bottom Show more row for an open workspace row with hidden sessions.
pub(crate) fn show_more_row<H: WorkspaceRegistryHost + 'static>(
    p: &Pal,
    scope: &ServerScope,
    generation: u64,
    dir_key: &str,
    remaining: usize,
) -> El {
    let label = opencode_i18n::plural!("rune.registry.showMore", remaining);
    let press_key = dir_key.to_owned();
    let press_scope = scope.clone();
    let press_generation = generation;
    let handoff_key = dir_key.to_owned();
    let nav_key = crate::view::more_logical_key(dir_key);
    row()
        .key(crate::view::more_elem_key(dir_key))
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(28.0)
        .shrink_by(0.0)
        .pl(30.0)
        .pr(8.0)
        .gap(6.0)
        .center_y()
        .radius(6.0)
        .focus_inset(p)
        .hover_group_focus()
        .hover(p.hover)
        .press(p.pressed)
        .on_press(move |s: &mut H, tx: &mut Tx| {
            if take_drag_press(s, &press_key) {
                return;
            }
            let Some(still_rendered) =
                activate_show_more(s, &press_scope, press_generation, &press_key)
            else {
                return;
            };
            tx.instant();
            if !still_rendered {
                tx.focus(crate::view::workspace_header_key(&handoff_key), tx.focus_visible());
            } else {
                tx.scroll_into_view_in(
                    crate::view::scroll_key(&press_scope),
                    crate::view::more_elem_key(&handoff_key),
                );
            }
        })
        .on_key(move |s: &mut H, ev: &KeyEvent, tx: &mut Tx| {
            crate::view::on_row_key(s, ev, tx, &nav_key)
        })
        .child(
            text(label)
                .font(opencode_ui::style::UI)
                .color(p.muted)
                .group_color(p.text)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .dir(rune::Direction::Auto)
                .truncate_fade(),
        )
}
