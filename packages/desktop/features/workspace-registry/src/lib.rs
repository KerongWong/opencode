//! Workspace Registry v2: local, directory-keyed workspaces for the custom sidebar layout.
//!
//! All registry domain logic lives here; the desktop adapter only projects official state through
//! [`WorkspaceRegistryHost`]. Storage is per server scope in `opencode.global.dat`, gated by the
//! explicit `Waiting -> Booted -> BootedDirty -> Ready` hydration state so early changes are
//! never lost and writes only happen once storage is ready and the window persists.

#![forbid(unsafe_code)]

pub mod dialog;
pub mod host;
pub mod maintenance;
pub mod model;
pub mod path;
pub mod project;
pub mod row_view;
pub mod sessions;
pub mod state;
pub mod status;
pub mod time;
pub mod view;

mod actions;
mod add_open;
mod availability;
mod scroll;
mod waterline;
pub(crate) mod focus;
pub(crate) mod session_cache;
pub use actions::*;
pub use availability::{
    AvailabilityEffect, AvailabilityEvent, AvailabilityState, KnownAvailability, MAX_CONCURRENT_PROBES,
    ProbeAnswer, ProbeBatch, ProbeCompletion, ProbeControl, ProbeFailKind, ProbeItem, ProbeTag,
    RowAvailability, availability_step, seed_availability_for_fixture,
};
pub use add_open::{
    ADD_OPEN_TIMEOUT_SECS, AddOpenEffect, AddOpenEvent, AddOpenState, AddOutcome, classify_add,
    dispose, transition_add_open,
};
pub use scroll::{ScrollEffect, ScrollEvent, ScrollInput, ScrollPhase, ScrollState, scroll_step};
pub use waterline::{BASE_ROWS, LIFT_LIMIT, MORE_STEP, WaterlineState, apply_lift, effective,
    fold_baseline, fold_reset, needs_lift, next_waterline, remaining_hidden, required_row,
    required_waterline, seed_sessions_for_fixture, show_more};

pub use host::{
    AddOpenFetchCompletion, AddOpenFetchRequest, AddOpenIntent, ContextMenuPick, FetchedRows,
    OpenTabInfo, OpenTabKind, RegistrySession, RegistryStatus, WorkspaceRegistryHost, storage_key,
};
pub use maintenance::{
    clean_orphan_expanded, confirm_maintenance, maintenance_generation, maintenance_ready,
    open_maintenance_dialog, orphan_expanded_count,
};
pub use model::{
    DOCUMENT_VERSION, RegisterResult, WorkspaceEntry, WorkspaceRegistry, platform_mismatch_entries,
    raw_protected_keys,
};
pub use path::{
    HostPlatform, default_title, directory_key, normalize_directory, registrable,
};
pub use sessions::{SessionEvent, session_event, session_reconnected};
pub use state::{State, has_expanded_rows, has_visible_time_rows};
pub use status::RegistryStatusCandidates;

use std::collections::HashSet;

use opencode_kit::servers::ServerScope;
use rune::Tx;
use serde_json::Value;

use crate::actions::{bump_generation, close_dialog_without_focus, sync_spelling};
use crate::host::STORAGE_NAMESPACE;
use crate::state::{
    DragEvent, DragState, MenuState, Phase, ScopeState, SessionFocusRestore, drag_step,
};

pub const RENAME_OVERLAY_ID: &str = "dialog.workspace_registry.rename";
pub const REMOVE_OVERLAY_ID: &str = "dialog.workspace_registry.remove";
pub const MAINTAIN_OVERLAY_ID: &str = "dialog.workspace_registry.maintain_expanded";
pub const REGISTRY_ID: &str = "feature.workspace_registry";
/// Prefix of the popup menu tag owned by this feature, so the host can dismiss only its own menu.
pub const REGISTRY_MENU_TAG_PREFIX: &str = "workspace_registry.menu";

/// Story/scene helper: installs a decoded document as the ready in-memory value for `scope`
/// without touching storage. Live hosts reach documents only through [`poll`].
pub fn install(host: &mut dyn WorkspaceRegistryHost, scope: ServerScope, value: &Value) {
    let platform = host.host_platform();
    let doc = WorkspaceRegistry::from_json_for(value, platform);
    let mut scope_state = ScopeState::new(Phase::Ready(doc));
    scope_state.raw_protected = raw_protected_keys(value, platform);
    scope_state.platform_mismatch_entries = platform_mismatch_entries(value, platform);
    let state = host.registry_mut();
    state.scopes.insert(scope, scope_state);
}

fn hydrate_scope(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope) -> bool {
    let persists = host.persists();
    if !persists {
        if host.registry().scopes.contains_key(scope) {
            return false;
        }
        let state = host.registry_mut();
        state
            .scopes
            .insert(scope.clone(), ScopeState::new(Phase::Ready(WorkspaceRegistry::default())));
        return true;
    }
    let exists = host.registry().scopes.contains_key(scope);
    let ready = host.storage_ready();
    let boot = ready || host.storage_boot_readable();
    let phase_tag = host.registry().scopes.get(scope).map_or(0u8, |state| match state.phase {
        Phase::Waiting => 0,
        Phase::Booted(_) => 1,
        Phase::BootedDirty(_) => 2,
        Phase::Ready(_) => 3,
    });
    let key = storage_key(scope);
    if phase_tag == 3 {
        return false;
    }
    if ready {
        match phase_tag {
            2 => {
                // Early boot-packet edits win; promote always, then read stored once and skip the
                // write when the decoded document is already semantically equal (DC-27).
                let candidate = {
                    let state = host.registry_mut();
                    let Some(scope_state) = state.scopes.get_mut(scope) else {
                        return false;
                    };
                    scope_state.sync_scroll();
                    let candidate = match &scope_state.phase {
                        Phase::BootedDirty(doc) => doc.clone(),
                        _ => return false,
                    };
                    scope_state.phase = Phase::Ready(candidate.clone());
                    candidate
                };
                let stored = host.storage_read_json(STORAGE_NAMESPACE, &key);
                let platform = host.host_platform();
                let stored_mismatch = stored
                    .as_ref()
                    .map(|value| platform_mismatch_entries(value, platform))
                    .unwrap_or_default();
                let raw_protected = stored
                    .as_ref()
                    .map(|value| raw_protected_keys(value, platform))
                    .unwrap_or_default();
                {
                    let state = host.registry_mut();
                    if let Some(scope_state) = state.scopes.get_mut(scope) {
                        scope_state.platform_mismatch_entries = stored_mismatch;
                        scope_state.raw_protected = raw_protected;
                    }
                }
                let same = stored
                    .as_ref()
                    .map(|value| WorkspaceRegistry::from_json_for(value, platform) == candidate)
                    .unwrap_or(false);
                if stored_mismatch == 0 && !same {
                    host.storage_write_json(STORAGE_NAMESPACE, &key, &candidate.to_json());
                }
                return true;
            }
            0 | 1 => {
                let raw = host.storage_read_json(STORAGE_NAMESPACE, &key);
                let platform = host.host_platform();
                let doc = raw
                    .as_ref()
                    .map(|value| WorkspaceRegistry::from_json_for(value, platform))
                    .unwrap_or_default();
                let raw_protected = raw
                    .as_ref()
                    .map(|value| raw_protected_keys(value, platform))
                    .unwrap_or_default();
                let mismatch = raw
                    .as_ref()
                    .map(|value| platform_mismatch_entries(value, platform))
                    .unwrap_or_default();
                let state = host.registry_mut();
                let rendered = state.rendered(scope);
                let (generation, cancel_wake) = {
                    let scope_state = state
                        .scopes
                        .entry(scope.clone())
                        .or_insert_with(|| ScopeState::new(Phase::Ready(WorkspaceRegistry::default())));
                    if phase_tag == 1 && scope_state.phase.document() != Some(&doc) {
                        scope_state.generation = scope_state.generation.wrapping_add(1).max(1);
                        scope_state.spelling_checked.set(false);
                        scope_state.spelling_stamp.set(None);
                    }
                    let target_arg = doc.scroll_top();
                    let prev_obs = scope_state.scroll.borrow().observed;
                    let observed_arg = if rendered && prev_obs > 0.0 { prev_obs } else { 0.0 };
                    scope_state.phase = Phase::Ready(doc);
                    scope_state.raw_protected = raw_protected;
                    scope_state.platform_mismatch_entries = mismatch;
                    scope_state.sessions.borrow_mut().clear();
                    scope_state.waterlines.borrow_mut().clear();
                    let fx = {
                        let mut m = scope_state.scroll.borrow_mut();
                        scroll_step(&mut m, ScrollEvent::Reset { target: target_arg, observed: observed_arg })
                    };
                    let cancel_wake = fx.iter().any(|e| matches!(e, ScrollEffect::CancelWake));
                    (scope_state.generation, cancel_wake)
                };
                if cancel_wake {
                    state.pending_scroll_wake_cancel.set(true);
                }
                if rendered {
                    state.push_scroll_input(scope.clone(), generation, ScrollInput::Rendered);
                }
                return true;
            }
            _ => return false,
        }
    }
    if boot && phase_tag == 0 {
        let raw = host.storage_read_json(STORAGE_NAMESPACE, &key);
        let platform = host.host_platform();
        let doc = raw
            .as_ref()
            .map(|value| WorkspaceRegistry::from_json_for(value, platform))
            .unwrap_or_default();
        let raw_protected = raw
            .as_ref()
            .map(|value| raw_protected_keys(value, platform))
            .unwrap_or_default();
        let mismatch = raw
            .as_ref()
            .map(|value| platform_mismatch_entries(value, platform))
            .unwrap_or_default();
        let target_arg = doc.scroll_top();
        let state = host.registry_mut();
        let rendered = state.rendered(scope);
        let (generation, cancel_wake) = {
            let scope_state = state
                .scopes
                .entry(scope.clone())
                .or_insert_with(|| ScopeState::new(Phase::Booted(WorkspaceRegistry::default())));
            let prev_obs = scope_state.scroll.borrow().observed;
            let observed_arg = if rendered && prev_obs > 0.0 { prev_obs } else { 0.0 };
            scope_state.phase = Phase::Booted(doc);
            scope_state.raw_protected = raw_protected;
            scope_state.platform_mismatch_entries = mismatch;
            let fx = {
                let mut m = scope_state.scroll.borrow_mut();
                scroll_step(&mut m, ScrollEvent::Reset { target: target_arg, observed: observed_arg })
            };
            let cancel_wake = fx.iter().any(|e| matches!(e, ScrollEffect::CancelWake));
            (scope_state.generation, cancel_wake)
        };
        if cancel_wake {
            state.pending_scroll_wake_cancel.set(true);
        }
        if rendered {
            state.push_scroll_input(scope.clone(), generation, ScrollInput::Rendered);
        }
        return true;
    }
    if phase_tag == 0 && !exists {
        let state = host.registry_mut();
        state
            .scopes
            .insert(scope.clone(), ScopeState::new(Phase::Waiting));
        return true;
    }
    false
}

fn drain_picked(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    let picked: Vec<(u64, Option<String>)> = host.registry().picked.borrow_mut().drain(..).collect();
    if picked.is_empty() {
        return false;
    }
    let mut changed = false;
    for (token, directory) in picked {
        let pending = {
            let state = host.registry_mut();
            state
                .pending_picks
                .iter()
                .position(|entry| entry.token == token)
                .map(|index| state.pending_picks.remove(index))
        };
        let Some(pending) = pending else {
            continue;
        };
        if !host.registry_enabled()
            || host.active_scope() != pending.scope
            || host.registry().scope_generation(&pending.scope) != Some(pending.generation)
        {
            continue;
        }
        (pending.done)(host, directory, now, tx);
        changed = true;
    }
    changed
}

fn close_stale_dialog(host: &mut dyn WorkspaceRegistryHost, active_scope: &ServerScope) -> bool {
    let stale = host.registry().dialog.scope().is_some_and(|scope| scope != active_scope);
    if !stale {
        return false;
    }
    close_dialog_without_focus(host);
    true
}

/// Drops every Registry interaction artifact when leaving Registry mode: open dialogs close
/// (clearing uncommitted rename input), drags reset, pending folder picks and queued scroll
/// observations are discarded so the disabled mode cannot resurrect stale UI or persist later.
fn clear_disabled_state(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) -> bool {
    crate::availability::on_mode_disabled_cleanup(host);
    let mut changed = false;
    if host.registry().dialog.is_open() {
        close_dialog_without_focus(host);
        changed = true;
    }
    let menu_dismissed = host.dismiss_registry_menu(tx);
    let menu_owned = !matches!(host.registry().menu, MenuState::Closed);
    if menu_dismissed || menu_owned {
        changed = true;
    }
    let state = host.registry_mut();
    state.menu = MenuState::Closed;
    state.clear_rendered();
    if !matches!(state.drag, DragState::Idle) {
        state.drag = DragState::Idle;
        changed = true;
    }
    if !state.pending_picks.is_empty() {
        state.pending_picks.clear();
        changed = true;
    }
    let has_picked = !state.picked.borrow().is_empty();
    if has_picked {
        state.picked.borrow_mut().clear();
        changed = true;
    }
    let has_scroll = !state.scroll_inbox.borrow().is_empty();
    if has_scroll {
        state.scroll_inbox.borrow_mut().clear();
        changed = true;
    }
    let mut focus_reset = false;
    let mut scroll_cancel = false;
    let mut add_open_cancel = false;
    for scope_state in state.scopes.values_mut() {
        let scroll_running = !matches!(scope_state.scroll.borrow().phase, ScrollPhase::Idle);
        if scroll_running {
            let fx = {
                let mut m = scope_state.scroll.borrow_mut();
                scroll_step(&mut m, ScrollEvent::Disabled)
            };
            if fx.iter().any(|e| matches!(e, ScrollEffect::CancelWake)) {
                scroll_cancel = true;
            }
            changed = true;
        }
        if !matches!(scope_state.focus_restore, SessionFocusRestore::Idle) {
            scope_state.focus_restore = SessionFocusRestore::Idle;
            focus_reset = true;
        }
        let add_open_active = !matches!(*scope_state.add_open.borrow(), AddOpenState::Idle);
        if add_open_active || scope_state.add_open_fetched.borrow().is_some() {
            *scope_state.add_open.borrow_mut() = AddOpenState::Idle;
            scope_state.add_open_fetched.replace(None);
            add_open_cancel = true;
            changed = true;
        }
        let mut store = scope_state.sessions.borrow_mut();
        if !store.is_empty() {
            store.clear();
            changed = true;
        }
        let mut waterlines = scope_state.waterlines.borrow_mut();
        if !waterlines.is_empty() {
            waterlines.clear();
            changed = true;
        }
    }
    if scroll_cancel {
        state.pending_scroll_wake_cancel.set(true);
        changed = true;
    }
    if add_open_cancel {
        tx.cancel_wake(crate::add_open::ADD_OPEN_WAKE_KEY);
        changed = true;
    }
    if focus_reset {
        tx.cancel_wake(crate::focus::SESSION_FOCUS_WAKE_KEY);
        changed = true;
    }
    changed
}

fn prune_pending_picks(state: &mut State, active_scope: &ServerScope) -> bool {
    let before = state.pending_picks.len();
    state.pending_picks.retain(|entry| &entry.scope == active_scope);
    let pruned = state.pending_picks.len() != before;
    let tokens: HashSet<u64> = state.pending_picks.iter().map(|entry| entry.token).collect();
    let mut picked = state.picked.borrow_mut();
    let picked_before = picked.len();
    picked.retain(|(token, _)| tokens.contains(token));
    pruned || picked.len() != picked_before
}

/// Per-frame coordination on the real frame transaction: hydration gate, folder-picker
/// completions, dialog/scope/drag cleanup, and session focus restoration last on real `tx`.
pub fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    let mut changed = poll_host_steps(host, now, tx);
    changed |= crate::focus::poll_focus_restore(host, now, tx);
    changed
}

/// Post-stream pass at `DERIVE_TIMELINE` (once per frame on real `tx`): drains availability first,
/// then session loads, adopts server spelling, lifts waterline row state and drains scroll machine
/// effects.
pub fn after_stream(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if !host.registry_enabled() {
        if host.registry().pending_scroll_wake_cancel.replace(false) {
            tx.cancel_wake(scroll::SCROLL_RESTORE_WAKE_KEY);
        }
        if host.registry().pending_add_open_wake_cancel.replace(false) {
            tx.cancel_wake(crate::add_open::ADD_OPEN_WAKE_KEY);
        }
        crate::availability::flush_probe_wake_cancels(host, tx);
        return false;
    }
    let scope = host.active_scope();
    let has_doc = host.registry().scopes.get(&scope).is_some_and(|ss| ss.phase.document().is_some());
    if !has_doc {
        if host.registry().pending_scroll_wake_cancel.replace(false) {
            tx.cancel_wake(scroll::SCROLL_RESTORE_WAKE_KEY);
        }
        if host.registry().pending_add_open_wake_cancel.replace(false) {
            tx.cancel_wake(crate::add_open::ADD_OPEN_WAKE_KEY);
        }
        crate::availability::flush_probe_wake_cancels(host, tx);
        return false;
    }
    crate::availability::flush_probe_wake_cancels(host, tx);
    let mut changed = crate::availability::poll(host, now, tx);
    changed |= crate::sessions::flush_loads(host);
    let server = host.active_server();
    changed |= sync_spelling(host, &scope, &server);
    changed |= crate::waterline::lift(host);
    changed |= crate::add_open::poll(host, now, tx);
    changed |= scroll::drain(host, now, tx);
    changed
}

fn poll_host_steps(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if !host.registry_enabled() {
        if !host.registry().mode_enabled {
            return false;
        }
        let changed = clear_disabled_state(host, tx);
        host.registry_mut().mode_enabled = false;
        return changed;
    }
    let mut changed = false;
    let active_scope = host.active_scope();
    if !host.registry().mode_enabled {
        host.registry_mut().mode_enabled = true;
        changed = true;
        let reset_target = host.registry().get(&active_scope).map_or(0.0, WorkspaceRegistry::scroll_top);
        if host.registry().scopes.get(&active_scope).is_some_and(|ss| ss.phase.document().is_some()) {
            let fx = {
                let state = host.registry();
                if let Some(ss) = state.scopes.get(&active_scope) {
                    let mut m = ss.scroll.borrow_mut();
                    scroll_step(&mut m, ScrollEvent::Reset { target: reset_target, observed: 0.0 })
                } else {
                    Vec::new()
                }
            };
            if fx.iter().any(|e| matches!(e, ScrollEffect::CancelWake)) {
                host.registry().pending_scroll_wake_cancel.set(true);
            }
        }
    }
    changed |= close_stale_dialog(host, &active_scope);
    let scope_changed = host.registry().last_scope.as_ref() != Some(&active_scope);
    if scope_changed {
        let previous = host.registry_mut().last_scope.replace(active_scope.clone());
        crate::availability::on_scope_leave(host);
        if let Some(previous) = previous.filter(|previous| previous != &active_scope) {
            bump_generation(host, &previous);
            if let Some(scope_state) = host.registry_mut().scopes.get_mut(&previous) {
                let mut store = scope_state.sessions.borrow_mut();
                if !store.is_empty() {
                    store.clear();
                }
                scope_state.waterlines.borrow_mut().clear();
            }
        }
        if !matches!(host.registry().drag, DragState::Idle) {
            host.registry_mut().drag = DragState::Idle;
        }
        host.dismiss_registry_menu(tx);
        if !matches!(host.registry().menu, MenuState::Closed) {
            host.registry_mut().menu = MenuState::Closed;
        }
        prune_pending_picks(host.registry_mut(), &active_scope);
        host.registry().scroll_inbox.borrow_mut().clear();
        let scroll_cancel = {
            let state = host.registry();
            let mut cancel = false;
            for ss in state.scopes.values() {
                let running = !matches!(ss.scroll.borrow().phase, ScrollPhase::Idle);
                if running {
                    let fx = {
                        let mut m = ss.scroll.borrow_mut();
                        scroll_step(&mut m, ScrollEvent::Disabled)
                    };
                    if fx.iter().any(|e| matches!(e, ScrollEffect::CancelWake)) {
                        cancel = true;
                    }
                }
            }
            cancel
        };
        if scroll_cancel {
            host.registry().pending_scroll_wake_cancel.set(true);
        }
        let reset_target = host.registry().get(&active_scope).map_or(0.0, WorkspaceRegistry::scroll_top);
        if host.registry().scopes.get(&active_scope).is_some_and(|ss| ss.phase.document().is_some()) {
            let fx = {
                let state = host.registry();
                if let Some(ss) = state.scopes.get(&active_scope) {
                    let mut m = ss.scroll.borrow_mut();
                    scroll_step(&mut m, ScrollEvent::Reset { target: reset_target, observed: 0.0 })
                } else {
                    Vec::new()
                }
            };
            if fx.iter().any(|e| matches!(e, ScrollEffect::CancelWake)) {
                host.registry().pending_scroll_wake_cancel.set(true);
            }
        }
        let mut focus_reset = false;
        let mut add_open_reset = false;
        for scope_state in host.registry_mut().scopes.values_mut() {
            if !matches!(scope_state.focus_restore, SessionFocusRestore::Idle) {
                scope_state.focus_restore = SessionFocusRestore::Idle;
                focus_reset = true;
            }
            let add_open_active = !matches!(*scope_state.add_open.borrow(), AddOpenState::Idle);
            if add_open_active || scope_state.add_open_fetched.borrow().is_some() {
                *scope_state.add_open.borrow_mut() = AddOpenState::Idle;
                scope_state.add_open_fetched.replace(None);
                add_open_reset = true;
            }
        }
        if focus_reset {
            tx.cancel_wake(crate::focus::SESSION_FOCUS_WAKE_KEY);
        }
        if add_open_reset {
            tx.cancel_wake(crate::add_open::ADD_OPEN_WAKE_KEY);
        }
        changed = true;
    }
    changed |= hydrate_scope(host, &active_scope);
    changed |= drain_picked(host, now, tx);
    if matches!(host.registry().drag, DragState::Dropped { .. }) {
        let _ = drag_step(&mut host.registry_mut().drag, DragEvent::Flush);
    }
    changed
}

/// Runs the hydration/persist poll with an empty transaction, for startup/setup hooks where no
/// frame transaction exists yet. Focus restoration is intentionally left to `poll`: stepping it
/// on a throwaway `Tx` would read `focused() == None` and drop its focus/wake/cancel effects after
/// mutating real state, stranding `PendingRestore` wakes or clobbering `Tracking`.
pub fn prepare(host: &mut dyn WorkspaceRegistryHost, now: f64) -> bool {
    let mut tx = Tx::default();
    poll_host_steps(host, now, &mut tx)
}

/// Official UID order for NavSurface::Registry: each rendered workspace's session UIDs in tree
/// order. Each official UID appears at most once.
pub fn nav_order(host: &dyn WorkspaceRegistryHost) -> Vec<String> {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let mut order = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let reg = host.registry();
    let Some(doc) = reg.get(&scope) else {
        return order;
    };
    let visible = doc.visible();
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        if !reg.row_open(&scope, &key) {
            continue;
        }
        let sessions = reg.rendered_sessions_for(&scope, &key);
        for session in sessions.iter() {
            if seen.insert(session.uid.clone()) {
                order.push(session.uid.clone());
            }
        }
    }
    order
}

pub fn unread_uids(host: &dyn WorkspaceRegistryHost) -> HashSet<String> {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let mut unread = HashSet::new();
    let reg = host.registry();
    let Some(doc) = reg.get(&scope) else {
        return unread;
    };
    let visible = doc.visible();
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        if !reg.row_open(&scope, &key) {
            continue;
        }
        let sessions = reg.rendered_sessions_for(&scope, &key);
        for session in sessions.iter() {
            if matches!(
                session.status.resolve(),
                RegistryStatus::Approval
                    | RegistryStatus::Input
                    | RegistryStatus::Unread
                    | RegistryStatus::Failed
            ) {
                unread.insert(session.uid.clone());
            }
        }
    }
    unread
}

/// Scrolls the visible workspace-session row for official UID `uid` into view.
pub fn reveal_uid(host: &dyn WorkspaceRegistryHost, uid: &str, tx: &mut Tx) -> bool {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let reg = host.registry();
    let Some(doc) = reg.get(&scope) else {
        return false;
    };
    let visible = doc.visible();
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        if !reg.row_open(&scope, &key) {
            continue;
        }
        let sessions = reg.rendered_sessions_for(&scope, &key);
        if let Some(session) = sessions.iter().find(|session| session.uid == uid) {
            tx.scroll_into_view_in(
                view::scroll_key(&scope),
                format!("registry-row-session:{key}:{}", session.id),
            );
            return true;
        }
    }
    false
}
