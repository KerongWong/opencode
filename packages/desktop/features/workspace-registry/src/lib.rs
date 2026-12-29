//! Workspace Registry v2: local, directory-keyed workspaces for the custom sidebar layout.
//!
//! All registry domain logic lives here; the desktop adapter only projects official state through
//! [`WorkspaceRegistryHost`]. Storage is per server scope in `opencode.global.dat`, gated by the
//! explicit `Waiting -> Booted -> BootedDirty -> Ready` hydration state so early changes are
//! never lost and writes only happen once storage is ready and the window persists.

#![forbid(unsafe_code)]

pub mod dialog;
pub mod host;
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
pub use actions::*;

pub use host::{
    ContextMenuPick, OpenTabInfo, OpenTabKind, RegistrySession, RegistryStatus,
    WorkspaceRegistryHost, storage_key,
};
pub use model::{DOCUMENT_VERSION, RegisterResult, WorkspaceEntry, WorkspaceRegistry};
pub use path::{
    HostPlatform, default_title, directory_key, normalize_directory, registrable,
};
pub use sessions::{SessionEvent, session_event, session_reconnected};
pub use state::{State, has_expanded_rows, has_visible_time_rows};
pub use status::RegistryStatusCandidates;

use std::collections::HashSet;
use std::rc::Rc;

use opencode_kit::servers::ServerScope;
use rune::Tx;
use serde_json::Value;

use crate::actions::{bump_generation, close_dialog_without_focus, sync_spelling};
use crate::host::STORAGE_NAMESPACE;
use crate::state::{
    DialogState, DragEvent, DragState, MenuState, Phase, ScopeState, SessionFocusRestore, drag_step,
};

pub const RENAME_OVERLAY_ID: &str = "dialog.workspace_registry.rename";
pub const REMOVE_OVERLAY_ID: &str = "dialog.workspace_registry.remove";
pub const REGISTRY_ID: &str = "feature.workspace_registry";
/// Prefix of the popup menu tag owned by this feature, so the host can dismiss only its own menu.
pub const REGISTRY_MENU_TAG_PREFIX: &str = "workspace_registry.menu";

/// Story/scene helper: installs a decoded document as the ready in-memory value for `scope`
/// without touching storage. Live hosts reach documents only through [`poll`].
pub fn install(host: &mut dyn WorkspaceRegistryHost, scope: ServerScope, value: &Value) {
    let doc = WorkspaceRegistry::from_json_for(value, host.host_platform());
    let state = host.registry_mut();
    state.scopes.insert(scope, ScopeState::new(Phase::Ready(doc)));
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
            0 | 1 => {
                let raw = host.storage_read_json(STORAGE_NAMESPACE, &key);
                let doc = raw
                    .as_ref()
                    .map(|value| WorkspaceRegistry::from_json_for(value, host.host_platform()))
                    .unwrap_or_default();
                let state = host.registry_mut();
                let rendered = state.rendered(scope);
                let scope_state = state
                    .scopes
                    .entry(scope.clone())
                    .or_insert_with(|| ScopeState::new(Phase::Ready(WorkspaceRegistry::default())));
                if phase_tag == 1 && scope_state.phase.document() != Some(&doc) {
                    scope_state.generation = scope_state.generation.wrapping_add(1).max(1);
                    scope_state.spelling_checked.set(false);
                    scope_state.spelling_stamp.set(None);
                }
                let saved = doc.scroll_top();
                let restoring = scope_state.scroll.restore_issued.get();
                scope_state.phase = Phase::Ready(doc);
                scope_state.scroll.saved.set(saved);
                if !(rendered && scope_state.scroll.observed.get() > 0.0) {
                    scope_state.scroll.observed.set(0.0);
                }
                if !restoring {
                    scope_state.scroll.restore_pending.set(true);
                    scope_state.scroll.restore_issued.set(false);
                }
                scope_state.scroll.restore_armed.set(false);
                scope_state.sessions.borrow_mut().clear();
                return true;
            }
            _ => return false,
        }
    }
    if boot && phase_tag == 0 {
        let raw = host.storage_read_json(STORAGE_NAMESPACE, &key);
        let doc = raw
            .as_ref()
            .map(|value| WorkspaceRegistry::from_json_for(value, host.host_platform()))
            .unwrap_or_default();
        let saved = doc.scroll_top();
        let state = host.registry_mut();
        let rendered = state.rendered(scope);
        let scope_state = state
            .scopes
            .entry(scope.clone())
            .or_insert_with(|| ScopeState::new(Phase::Booted(WorkspaceRegistry::default())));
        scope_state.phase = Phase::Booted(doc);
        scope_state.scroll.saved.set(saved);
        if !(rendered && scope_state.scroll.observed.get() > 0.0) {
            scope_state.scroll.observed.set(0.0);
        }
        scope_state.scroll.restore_pending.set(true);
        scope_state.scroll.restore_issued.set(false);
        scope_state.scroll.restore_armed.set(false);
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

fn drain_scroll(host: &mut dyn WorkspaceRegistryHost) {
    if !host.registry_enabled() {
        return;
    }
    let pending = host.registry().scroll_sink.borrow_mut().take();
    let Some((scope, offset)) = pending else {
        return;
    };
    if !offset.is_finite() || offset < 0.0 || host.active_scope() != scope {
        return;
    }
    let persists = host.persists();
    let write = {
        let Some(scope_state) = host.registry().scopes.get(&scope) else {
            return;
        };
        let scroll = Rc::clone(&scope_state.scroll);
        scroll.observed.set(offset);
        if scroll.restore_pending.get() {
            if offset > 0.0 {
                let restored = scroll.restore_issued.get();
                scroll.restore_pending.set(false);
                scroll.restore_issued.set(false);
                // The one-shot restore may be clamped by the current viewport/content height;
                // that clamped mount offset is not a user scroll and must not overwrite the saved
                // offset. Several observer frames at the same landed offset can follow; ignore
                // them until the user scrolls to a different offset (IN-03).
                if restored {
                    let saved = scroll.saved.get();
                    scroll.restore_ignore.set((offset != saved).then_some(offset));
                    return;
                }
            } else if scroll.saved.get() == 0.0 {
                scroll.restore_pending.set(false);
                return;
            } else {
                return;
            }
        }
        if let Some(ignored) = scroll.restore_ignore.get() {
            if offset == ignored {
                return;
            }
            scroll.restore_ignore.set(None);
        }
        if scroll.saved.get() == offset {
            return;
        }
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
}

fn drain_picked(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) -> bool {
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
        (pending.done)(host, directory, tx);
        changed = true;
    }
    changed
}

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

/// Drops every Registry interaction artifact when leaving Registry mode: open dialogs close
/// (clearing uncommitted rename input), drags reset, pending folder picks and scroll writes are
/// discarded so the disabled mode cannot resurrect stale UI or persist later.
fn clear_disabled_state(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) -> bool {
    let mut changed = false;
    if !matches!(host.registry().dialog, DialogState::Closed) {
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
    let has_scroll = state.scroll_sink.borrow().is_some();
    if has_scroll {
        state.scroll_sink.borrow_mut().take();
        changed = true;
    }
    let mut focus_reset = false;
    for scope_state in state.scopes.values_mut() {
        if !matches!(scope_state.focus_restore, SessionFocusRestore::Idle) {
            scope_state.focus_restore = SessionFocusRestore::Idle;
            focus_reset = true;
        }
        scope_state.focus_clock = 0.0;
        scope_state.focus_user_input = false;
        let mut store = scope_state.sessions.borrow_mut();
        if !store.is_empty() {
            store.clear();
            changed = true;
        }
    }
    if focus_reset {
        tx.cancel_wake(crate::row_view::SESSION_FOCUS_WAKE_KEY);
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

/// Per-frame coordination: hydration gate, spelling adoption, folder-picker completions and
/// coalesced scroll persistence. Also closes dialogs/drag state on a server switch, and closes
/// every Registry artifact when the layout leaves Registry mode (no state reads/writes while off).
pub fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if !host.registry_enabled() {
        if !host.registry().mode_enabled {
            return false;
        }
        let changed = clear_disabled_state(host, tx);
        host.registry_mut().mode_enabled = false;
        return changed;
    }
    let mut changed = false;
    if !host.registry().mode_enabled {
        host.registry_mut().mode_enabled = true;
        changed = true;
    }
    let active_scope = host.active_scope();
    changed |= close_stale_dialog(host, &active_scope);
    let scope_changed = host.registry().last_scope.as_ref() != Some(&active_scope);
    if scope_changed {
        let previous = host.registry_mut().last_scope.replace(active_scope.clone());
        if let Some(previous) = previous.filter(|previous| previous != &active_scope) {
            bump_generation(host, &previous);
            if let Some(scope_state) = host.registry_mut().scopes.get_mut(&previous) {
                let mut store = scope_state.sessions.borrow_mut();
                if !store.is_empty() {
                    store.clear();
                }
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
        let scroll_stale = host
            .registry()
            .scroll_sink
            .borrow()
            .as_ref()
            .is_some_and(|(scope, _)| scope != &active_scope);
        if scroll_stale {
            host.registry().scroll_sink.borrow_mut().take();
        }
        let mut focus_reset = false;
        for scope_state in host.registry_mut().scopes.values_mut() {
            if !matches!(scope_state.focus_restore, SessionFocusRestore::Idle) {
                scope_state.focus_restore = SessionFocusRestore::Idle;
                focus_reset = true;
            }
            scope_state.focus_clock = 0.0;
            scope_state.focus_user_input = false;
        }
        if focus_reset {
            tx.cancel_wake(crate::row_view::SESSION_FOCUS_WAKE_KEY);
        }
        changed = true;
    }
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
    changed |= crate::row_view::poll_focus_restore(host, now, tx);
    changed
}

/// Runs the hydration/persist poll with an empty transaction, for startup/setup hooks where no
/// frame transaction exists yet.
pub fn prepare(host: &mut dyn WorkspaceRegistryHost) -> bool {
    let mut tx = Tx::default();
    poll(host, 0.0, &mut tx)
}

/// Official UID order for NavSurface::Registry: each rendered workspace's session UIDs in tree
/// order. Each official UID appears at most once.
pub fn nav_order(host: &dyn WorkspaceRegistryHost) -> Vec<String> {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let mut order = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let Some(doc) = host.registry().get(&scope) else {
        return order;
    };
    let visible = doc.visible();
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        if !doc.expanded(&key) {
            continue;
        }
        let sessions = host.registry().sessions_for(&scope, &key);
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
    let Some(doc) = host.registry().get(&scope) else {
        return unread;
    };
    let visible = doc.visible();
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        if !doc.expanded(&key) {
            continue;
        }
        let sessions = host.registry().sessions_for(&scope, &key);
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
    let Some(doc) = host.registry().get(&scope) else {
        return false;
    };
    let visible = doc.visible();
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        if !doc.expanded(&key) {
            continue;
        }
        let sessions = host.registry().sessions_for(&scope, &key);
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
