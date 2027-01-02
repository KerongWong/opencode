//! Explicit add-after-auto-open state machine (UI-06) and once-per-frame edge runner.
//!
//! `transition_add_open` is pure: it reads only `state` and the event payload (including logical
//! `now`), returns `AddOpenEffect` directives, and performs zero I/O, storage, timer, `Tx`, clock
//! or host reads. `poll` runs in `after_stream`, steps the machine and executes effects after
//! dropping borrows.

use std::collections::HashSet;

use opencode_kit::servers::{ServerKey, ServerScope};
use rune::{Tx, WakeKey};

use crate::host::{
    AddOpenFetchCompletion, AddOpenFetchRequest, AddOpenIntent, FetchedRows, WorkspaceRegistryHost,
};
use crate::model::WorkspaceRegistry;
use crate::path::{HostPlatform, directory_key, registrable};
use crate::project::group_for_directories;
use crate::state::MenuState;

/// Logical deadline for one add attempt, measured from a valid `registered` event.
pub const ADD_OPEN_TIMEOUT_SECS: f64 = 10.0;
/// Unique bounded add-open keyed wake (`0x7773_616f_3030_3031`).
pub(crate) const ADD_OPEN_WAKE_KEY: WakeKey = WakeKey::new(0x7773_616f_3030_3031);

/// Explicit add-open phase; each variant carries only the data valid in that phase.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum AddOpenState {
    #[default]
    Idle,
    Awaiting {
        attempt: u64,
        scope: ServerScope,
        server: ServerKey,
        generation: u64,
        dir_key: String,
        directory: String,
        query_directory: String,
        intent: AddOpenIntent,
        due: f64,
    },
    Opening {
        attempt: u64,
        scope: ServerScope,
        server: ServerKey,
        generation: u64,
        dir_key: String,
        directory: String,
        due: f64,
    },
    Failed {
        attempt: u64,
    },
}

/// Pure machine event; time always comes from the payload in logical seconds.
pub enum AddOpenEvent {
    Registered {
        attempt: u64,
        scope: ServerScope,
        server: ServerKey,
        generation: u64,
        dir_key: String,
        directory: String,
        query_directory: String,
        intent: AddOpenIntent,
        now: f64,
    },
    SessionsReady {
        attempt: u64,
        recent_session_id: Option<String>,
    },
    WatchTimedOut {
        attempt: u64,
        now: f64,
    },
    Opened {
        attempt: u64,
    },
    OpenFailed {
        attempt: u64,
    },
    Disposed,
}

/// Exactly four variants: auto-open can never emit UI-overlay or persistence effects.
#[derive(Clone, Debug, PartialEq)]
pub enum AddOpenEffect {
    WatchStart { due: f64 },
    WatchStop,
    OpenRecent {
        attempt: u64,
        server: ServerKey,
        session_id: String,
    },
    OpenDraft {
        attempt: u64,
        server: ServerKey,
        directory: String,
    },
}

/// Applies one event to `state` and returns the effects the caller must execute after dropping
/// borrows. Stale or inapplicable events leave `state` unchanged and return no effects.
pub fn transition_add_open(state: &mut AddOpenState, event: AddOpenEvent) -> Vec<AddOpenEffect> {
    match (std::mem::take(state), event) {
        (
            _,
            AddOpenEvent::Registered {
                attempt,
                scope,
                server,
                generation,
                dir_key,
                directory,
                query_directory,
                intent,
                now,
            },
        ) => {
            let due = now + ADD_OPEN_TIMEOUT_SECS;
            *state = AddOpenState::Awaiting {
                attempt,
                scope,
                server,
                generation,
                dir_key,
                directory,
                query_directory,
                intent,
                due,
            };
            vec![AddOpenEffect::WatchStart { due }]
        }
        (
            AddOpenState::Awaiting {
                attempt,
                scope,
                server,
                generation,
                dir_key,
                directory,
                due,
                ..
            },
            AddOpenEvent::SessionsReady {
                attempt: event_attempt,
                recent_session_id,
            },
        ) if event_attempt == attempt => {
            *state = AddOpenState::Opening {
                attempt,
                scope,
                server: server.clone(),
                generation,
                dir_key,
                directory: directory.clone(),
                due,
            };
            let effect = match recent_session_id {
                Some(session_id) => AddOpenEffect::OpenRecent {
                    attempt,
                    server,
                    session_id,
                },
                None => AddOpenEffect::OpenDraft {
                    attempt,
                    server,
                    directory,
                },
            };
            vec![effect]
        }
        (
            AddOpenState::Awaiting { attempt, due, .. }
            | AddOpenState::Opening { attempt, due, .. },
            AddOpenEvent::WatchTimedOut {
                attempt: event_attempt,
                now,
            },
        ) if event_attempt == attempt && now >= due => {
            *state = AddOpenState::Failed { attempt };
            vec![AddOpenEffect::WatchStop]
        }
        (
            AddOpenState::Awaiting { attempt, .. } | AddOpenState::Opening { attempt, .. },
            AddOpenEvent::OpenFailed {
                attempt: event_attempt,
            },
        ) if event_attempt == attempt => {
            *state = AddOpenState::Failed { attempt };
            vec![AddOpenEffect::WatchStop]
        }
        (
            AddOpenState::Opening { attempt, .. },
            AddOpenEvent::Opened {
                attempt: event_attempt,
            },
        ) if event_attempt == attempt => {
            *state = AddOpenState::Idle;
            vec![AddOpenEffect::WatchStop]
        }
        (previous, AddOpenEvent::Disposed) => {
            let was_active = matches!(
                previous,
                AddOpenState::Awaiting { .. } | AddOpenState::Opening { .. }
            );
            *state = AddOpenState::Idle;
            if was_active {
                vec![AddOpenEffect::WatchStop]
            } else {
                Vec::new()
            }
        }
        (previous, _) => {
            *state = previous;
            Vec::new()
        }
    }
}

/// Typed outcome of one picked directory before any write: only `AddedNew`/`Restored` proceed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddOutcome {
    AddedNew { key: String },
    Restored { key: String },
    DuplicateVisible { key: String },
    Rejected,
}

pub fn classify_add(
    registry: Option<&WorkspaceRegistry>,
    directory: &str,
    platform: HostPlatform,
) -> AddOutcome {
    let Some(doc) = registry else {
        return AddOutcome::Rejected;
    };
    let key = directory_key(directory, platform);
    if !registrable(directory, platform) || key.is_empty() {
        return AddOutcome::Rejected;
    }
    match doc.entry_for_key(&key, platform) {
        Some(entry) if entry.removed_at.is_none() => AddOutcome::DuplicateVisible { key },
        Some(_) => AddOutcome::Restored { key },
        None => AddOutcome::AddedNew { key },
    }
}

pub(crate) struct AddOpenFetched {
    pub(crate) attempt: u64,
    pub(crate) recent_session_id: Option<String>,
    pub(crate) fetched_session_ids: HashSet<String>,
}

pub(crate) fn apply_picked_directory(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    server: &ServerKey,
    raw_directory: &str,
    now: f64,
    tx: &mut Tx,
) {
    if !host.registry_enabled() || !crate::actions::is_current(host, scope, generation) {
        return;
    }
    let platform = host.host_platform();
    let outcome = classify_add(host.registry().get(scope), raw_directory, platform);
    let (key, restored) = match outcome {
        AddOutcome::AddedNew { key } => (key, false),
        AddOutcome::Restored { key } => (key, true),
        AddOutcome::DuplicateVisible { .. } | AddOutcome::Rejected => return,
    };
    if !crate::actions::add_folder_in(host, scope, raw_directory) {
        return;
    }
    if restored && let Some(scope_state) = host.registry().scopes.get(scope) {
        scope_state.waterlines.borrow_mut().remove(&key);
    }
    let directory = host
        .registry()
        .get(scope)
        .and_then(|doc| doc.entry_for_key(&key, platform))
        .map_or_else(|| raw_directory.to_owned(), |entry| entry.directory.clone());
    let attempt = {
        let state = host.registry_mut();
        state.next_token = state.next_token.wrapping_add(1).max(1);
        state.next_token
    };
    let intent = host.add_open_intent();
    let event = AddOpenEvent::Registered {
        attempt,
        scope: scope.clone(),
        server: server.clone(),
        generation,
        dir_key: key.clone(),
        directory,
        query_directory: raw_directory.to_owned(),
        intent,
        now,
    };
    let effects = match host.registry().scopes.get(scope) {
        Some(scope_state) => {
            let mut machine = scope_state.add_open.borrow_mut();
            let effects = transition_add_open(&mut machine, event);
            scope_state.add_open_fetched.replace(None);
            scope_state.sessions.borrow_mut().moved.clear();
            effects
        }
        None => Vec::new(),
    };
    for effect in effects {
        match effect {
            AddOpenEffect::WatchStart { due } => tx.wake_at_key(ADD_OPEN_WAKE_KEY, due),
            AddOpenEffect::WatchStop => tx.cancel_wake(ADD_OPEN_WAKE_KEY),
            AddOpenEffect::OpenRecent { .. } | AddOpenEffect::OpenDraft { .. } => {}
        }
    }
    host.request_add_open_fetch(AddOpenFetchRequest {
        attempt,
        server: server.clone(),
        scope: scope.clone(),
        generation,
        dir_key: key,
        query_directory: raw_directory.to_owned(),
    });
}

fn apply_fetch_completions(
    host: &mut dyn WorkspaceRegistryHost,
    active_scope: &ServerScope,
    server: &ServerKey,
    platform: HostPlatform,
    completions: Vec<AddOpenFetchCompletion>,
) {
    for completion in completions {
        let matches_awaiting = {
            let state = host.registry();
            let Some(scope_state) = state.scopes.get(active_scope) else {
                continue;
            };
            let machine = scope_state.add_open.borrow();
            matches!(
                &*machine,
                AddOpenState::Awaiting { attempt, scope, generation, dir_key, .. }
                    if *attempt == completion.attempt
                        && *scope == completion.scope
                        && *generation == completion.generation
                        && *dir_key == completion.dir_key
            )
        };
        if !matches_awaiting {
            continue;
        }
        let AddOpenFetchCompletion { attempt, dir_key, rows, .. } = completion;
        let fetched = match rows {
            FetchedRows::Rows(rows) => {
                let filtered: Vec<_> = {
                    let state = host.registry();
                    let Some(scope_state) = state.scopes.get(active_scope) else {
                        continue;
                    };
                    let store = scope_state.sessions.borrow();
                    rows.into_iter()
                        .filter(|row| {
                            !store.tombstones.contains_key(&row.id)
                                && store
                                    .moved_dir(&row.id)
                                    .is_none_or(|dir| dir == dir_key)
                                && store
                                    .dir_for_session(&row.id)
                                    .is_none_or(|dir| dir == dir_key)
                        })
                        .collect()
                };
                let dirs = HashSet::from([dir_key.clone()]);
                let grouped = group_for_directories(&filtered, &dirs, server, platform);
                let slice = grouped.get(&dir_key);
                let recent_session_id = slice.and_then(|s| s.first()).map(|row| row.id.clone());
                let fetched_session_ids = slice
                    .map(|s| s.iter().map(|row| row.id.clone()).collect::<HashSet<String>>())
                    .unwrap_or_default();
                Some(AddOpenFetched {
                    attempt,
                    recent_session_id,
                    fetched_session_ids,
                })
            }
            FetchedRows::Failed => None,
        };
        let Some(fetched) = fetched else {
            continue;
        };
        if let Some(scope_state) = host.registry().scopes.get(active_scope) {
            scope_state.add_open_fetched.replace(Some(fetched));
        }
    }
}

fn next_event(
    host: &dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    server: &ServerKey,
    now: f64,
) -> Option<AddOpenEvent> {
    let state = host.registry();
    let scope_state = state.scopes.get(scope)?;
    let machine = scope_state.add_open.borrow().clone();
    match machine {
        AddOpenState::Awaiting {
            attempt,
            scope: target_scope,
            server: target_server,
            generation,
            dir_key,
            intent,
            due,
            ..
        } => {
            if !host.registry_enabled()
                || host.active_scope() != target_scope
                || host.active_server() != target_server
                || state.scope_generation(&target_scope) != Some(generation)
            {
                return Some(AddOpenEvent::Disposed);
            }
            let platform = host.host_platform();
            let row_visible = state
                .get(&target_scope)
                .and_then(|doc| doc.entry_for_key(&dir_key, platform))
                .is_some_and(|entry| entry.removed_at.is_none());
            if !row_visible {
                return Some(AddOpenEvent::Disposed);
            }
            if host.add_open_intent() != intent {
                return Some(AddOpenEvent::Disposed);
            }
            if now >= due {
                return Some(AddOpenEvent::WatchTimedOut { attempt, now });
            }
            if state.dialog.is_open()
                || !matches!(state.menu, MenuState::Closed)
                || !state.pending_picks.is_empty()
            {
                return None;
            }
            let settled = {
                let availability = scope_state.availability.borrow();
                if availability.row_settled(&dir_key) == Some(false) {
                    return Some(AddOpenEvent::OpenFailed { attempt });
                }
                availability.row_settled(&dir_key) == Some(true)
            };
            if !settled {
                return None;
            }
            if !scope_state
                .sessions
                .borrow()
                .loaded_rows(server, &dir_key)
                .is_some()
            {
                return None;
            }
            let fetched = scope_state.add_open_fetched.borrow();
            let fetched = fetched.as_ref().filter(|fetched| fetched.attempt == attempt)?;
            let recent_session_id = fetched.recent_session_id.clone();
            Some(AddOpenEvent::SessionsReady {
                attempt,
                recent_session_id,
            })
        }
        AddOpenState::Opening { attempt, due, .. } => {
            if now >= due {
                Some(AddOpenEvent::WatchTimedOut { attempt, now })
            } else {
                None
            }
        }
        AddOpenState::Idle | AddOpenState::Failed { .. } => None,
    }
}

fn step(
    host: &dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    event: AddOpenEvent,
) -> Vec<AddOpenEffect> {
    let terminal = matches!(
        &event,
        AddOpenEvent::WatchTimedOut { .. }
            | AddOpenEvent::Opened { .. }
            | AddOpenEvent::OpenFailed { .. }
            | AddOpenEvent::Disposed
    );
    let state = host.registry();
    let Some(scope_state) = state.scopes.get(scope) else {
        return Vec::new();
    };
    let effects = {
        let mut machine = scope_state.add_open.borrow_mut();
        transition_add_open(&mut machine, event)
    };
    if terminal {
        scope_state.add_open_fetched.replace(None);
        scope_state.sessions.borrow_mut().moved.clear();
    }
    effects
}

fn execute_watch_effect(effect: AddOpenEffect, tx: &mut Tx) -> Option<AddOpenEffect> {
    match effect {
        AddOpenEffect::WatchStart { due } => {
            tx.wake_at_key(ADD_OPEN_WAKE_KEY, due);
            None
        }
        AddOpenEffect::WatchStop => {
            tx.cancel_wake(ADD_OPEN_WAKE_KEY);
            None
        }
        other => Some(other),
    }
}

fn feed_terminal(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    event: AddOpenEvent,
    tx: &mut Tx,
) {
    for effect in step(host, scope, event) {
        let _ = execute_watch_effect(effect, tx);
    }
}

fn opening_precheck(
    host: &dyn WorkspaceRegistryHost,
    active_scope: &ServerScope,
    attempt: u64,
    server: &ServerKey,
) -> Option<String> {
    if !host.registry_enabled()
        || host.active_scope() != *active_scope
        || host.active_server() != *server
    {
        return None;
    }
    let state = host.registry();
    let scope_state = state.scopes.get(active_scope)?;
    let (generation, dir_key) = {
        let machine = scope_state.add_open.borrow();
        match &*machine {
            AddOpenState::Opening {
                attempt: open_attempt,
                scope,
                server: open_server,
                generation,
                dir_key,
                ..
            } if *open_attempt == attempt
                && *scope == *active_scope
                && *open_server == *server =>
            {
                (*generation, dir_key.clone())
            }
            _ => return None,
        }
    };
    if state.scope_generation(active_scope) != Some(generation) {
        return None;
    }
    let platform = host.host_platform();
    let doc = state.get(active_scope)?;
    if doc
        .entry_for_key(&dir_key, platform)
        .is_none_or(|entry| entry.removed_at.is_some())
    {
        return None;
    }
    if scope_state.availability.borrow().row_settled(&dir_key) != Some(true) {
        return None;
    }
    if state.is_unavailable(active_scope, &dir_key)
        || state.dialog.is_open()
        || !matches!(state.menu, MenuState::Closed)
        || !state.pending_picks.is_empty()
    {
        return None;
    }
    Some(dir_key)
}

fn target_live(
    host: &dyn WorkspaceRegistryHost,
    active_scope: &ServerScope,
    attempt: u64,
    server: &ServerKey,
    dir_key: &str,
    session_id: &str,
) -> bool {
    let state = host.registry();
    let Some(scope_state) = state.scopes.get(active_scope) else {
        return false;
    };
    let loaded = scope_state.sessions.borrow();
    if loaded.tombstones.contains_key(session_id) {
        return false;
    }
    if loaded
        .moved_dir(session_id)
        .is_some_and(|dir| dir != dir_key)
    {
        return false;
    }
    if loaded
        .dir_for_session(session_id)
        .is_some_and(|dir| dir != dir_key)
    {
        return false;
    }
    let in_fetched = scope_state
        .add_open_fetched
        .borrow()
        .as_ref()
        .filter(|fetched| fetched.attempt == attempt)
        .is_some_and(|fetched| fetched.fetched_session_ids.contains(session_id));
    if in_fetched {
        return true;
    }
    let Some(rows) = loaded.loaded_rows(server, dir_key) else {
        return false;
    };
    rows.iter().any(|row| row.id == session_id)
}

fn dispatch_open_recent(
    host: &mut dyn WorkspaceRegistryHost,
    active_scope: &ServerScope,
    attempt: u64,
    server: ServerKey,
    session_id: String,
    tx: &mut Tx,
) -> bool {
    let Some(dir_key) = opening_precheck(host, active_scope, attempt, &server) else {
        feed_terminal(host, active_scope, AddOpenEvent::OpenFailed { attempt }, tx);
        return false;
    };
    if !target_live(host, active_scope, attempt, &server, &dir_key, &session_id) {
        feed_terminal(host, active_scope, AddOpenEvent::OpenFailed { attempt }, tx);
        return false;
    }
    let accepted = host.open_session(&server, &session_id, tx);
    let event = if accepted {
        AddOpenEvent::Opened { attempt }
    } else {
        AddOpenEvent::OpenFailed { attempt }
    };
    feed_terminal(host, active_scope, event, tx);
    true
}

fn dispatch_open_draft(
    host: &mut dyn WorkspaceRegistryHost,
    active_scope: &ServerScope,
    attempt: u64,
    server: ServerKey,
    directory: String,
    tx: &mut Tx,
) -> bool {
    if opening_precheck(host, active_scope, attempt, &server).is_none() {
        feed_terminal(host, active_scope, AddOpenEvent::OpenFailed { attempt }, tx);
        return false;
    }
    let now_intent = host.add_open_intent();
    if now_intent.route_tag == 3 && now_intent.draft_has_content {
        feed_terminal(host, active_scope, AddOpenEvent::Disposed, tx);
        return false;
    }
    let accepted = host.open_draft_in(&server, &directory, tx);
    if accepted {
        host.focus_composer(tx);
    }
    let event = if accepted {
        AddOpenEvent::Opened { attempt }
    } else {
        AddOpenEvent::OpenFailed { attempt }
    };
    feed_terminal(host, active_scope, event, tx);
    true
}

/// Resets every scope's add-open attempt, clears its cached fetch rows, bumps each scope
/// generation once, bumps `next_token` and marks the pending wake cancel. Pure state cleanup on
/// one `registry_mut()`: no `Tx`, no storage, no document/phase/waterline mutation.
pub fn dispose(host: &mut dyn WorkspaceRegistryHost) {
    let state = host.registry_mut();
    for scope_state in state.scopes.values_mut() {
        *scope_state.add_open.borrow_mut() = AddOpenState::Idle;
        *scope_state.add_open_fetched.borrow_mut() = None;
        scope_state.sessions.borrow_mut().moved.clear();
        scope_state.generation = scope_state.generation.wrapping_add(1).max(1);
    }
    state.next_token = state.next_token.wrapping_add(1).max(1);
    state.pending_add_open_wake_cancel.set(true);
}

/// Once-per-frame add-open edge runner on `after_stream`'s real `tx`: drains fetch completions,
/// steps the active scope machine in logical seconds `now`, then executes effects after dropping
/// borrows. Never calls `registry_mut`, `apply_change` or storage; returns `true` only when an
/// open effect was dispatched in this poll.
pub(crate) fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if host.registry().pending_add_open_wake_cancel.replace(false) {
        tx.cancel_wake(ADD_OPEN_WAKE_KEY);
    }
    if !host.registry_enabled() {
        return false;
    }
    let active_scope = host.active_scope();
    let active_server = host.active_server();
    let platform = host.host_platform();
    let completions = host.drain_add_open_fetches();
    apply_fetch_completions(host, &active_scope, &active_server, platform, completions);
    let Some(event) = next_event(host, &active_scope, &active_server, now) else {
        return false;
    };
    let effects = step(host, &active_scope, event);
    let mut opened = false;
    for effect in effects {
        let Some(effect) = execute_watch_effect(effect, tx) else {
            continue;
        };
        match effect {
            AddOpenEffect::OpenRecent {
                attempt,
                server,
                session_id,
            } => {
                opened |= dispatch_open_recent(host, &active_scope, attempt, server, session_id, tx);
            }
            AddOpenEffect::OpenDraft {
                attempt,
                server,
                directory,
            } => {
                opened |= dispatch_open_draft(host, &active_scope, attempt, server, directory, tx);
            }
            AddOpenEffect::WatchStart { .. } | AddOpenEffect::WatchStop => {}
        }
    }
    opened
}
