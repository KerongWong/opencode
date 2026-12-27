//! Feature-owned session projection cache, lazy per-row loading, incremental event handling and
//! focus-loss restoration (UI-03, STAT-04/06/07). No Rune widgets live here; render only reads
//! cached `Rc` slices and never calls `host.session_rows`.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::rc::Rc;

use opencode_kit::servers::{ServerKey, ServerScope};

use crate::host::{RegistrySession, WorkspaceRegistryHost};
use crate::path::{HostPlatform, directory_key};
use crate::project;
use crate::state::State;

const MAX_SESSION_INDEX: usize = 4096;
const MAX_TOMBSTONES: usize = 256;
const MAX_DIRECTORY_ENTRIES: usize = 256;

/// Read-only session event DTO mapped by the thin adapter from official stream events. All
/// matching/coalescing/deletion ordering lives in the feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEvent {
    Created {
        id: String,
        parent_id: Option<String>,
        directory: String,
    },
    Archived {
        id: String,
    },
    Unarchived {
        id: String,
    },
    Deleted {
        id: String,
    },
    Renamed {
        id: String,
    },
    Moved {
        id: String,
        directory: String,
    },
    Activity {
        id: String,
    },
}

/// Explicit per-directory lazy-load state. `Requested` keeps the previous snapshot (empty before
/// the first load) so render stays non-blocking while the single in-flight request resolves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowLoad {
    Unloaded,
    Requested {
        attempt: u64,
        stamp: u64,
        rows: Rc<[RegistrySession]>,
    },
    Loaded {
        stamp: u64,
        rows: Rc<[RegistrySession]>,
    },
}

impl RowLoad {
    fn rows(&self) -> Option<&Rc<[RegistrySession]>> {
        match self {
            Self::Unloaded => None,
            Self::Requested { rows, .. } | Self::Loaded { rows, .. } => Some(rows),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ReloadState {
    #[default]
    Idle,
    Pending,
}

pub(crate) struct SessionStore {
    pub(crate) server: Option<ServerKey>,
    pub(crate) entries: BTreeMap<String, RowLoad>,
    /// Bounded `session_id -> directory_key` index for pure-ID and activity events.
    pub(crate) row_index: BTreeMap<String, String>,
    /// Bounded deleted-ID tombstones recorded before scheduling a refresh.
    pub(crate) tombstones: BTreeMap<String, u64>,
    /// Coalesced pending dirty rows for the current frame/batch.
    pub(crate) dirty: BTreeSet<String>,
    pub(crate) next_attempt: u64,
    pub(crate) epoch: u64,
    /// Bumped whenever cached rows change so spelling adoption retries on new data.
    pub(crate) rows_generation: u64,
    pub(crate) reload: ReloadState,
    empty: Rc<[RegistrySession]>,
}

impl Default for SessionStore {
    fn default() -> Self {
        Self {
            server: None,
            entries: BTreeMap::new(),
            row_index: BTreeMap::new(),
            tombstones: BTreeMap::new(),
            dirty: BTreeSet::new(),
            next_attempt: 1,
            epoch: 1,
            rows_generation: 1,
            reload: ReloadState::Idle,
            empty: Rc::from(Vec::new()),
        }
    }
}

impl SessionStore {
    pub(crate) fn is_empty(&self) -> bool {
        self.server.is_none()
            && self.entries.is_empty()
            && self.row_index.is_empty()
            && self.tombstones.is_empty()
            && self.dirty.is_empty()
            && self.reload == ReloadState::Idle
    }

    pub(crate) fn clear(&mut self) {
        self.server = None;
        self.entries.clear();
        self.row_index.clear();
        self.tombstones.clear();
        self.dirty.clear();
        self.next_attempt = self.next_attempt.wrapping_add(1).max(1);
        self.epoch = self.epoch.wrapping_add(1).max(1);
        self.rows_generation = self.rows_generation.wrapping_add(1).max(1);
        self.reload = ReloadState::Idle;
    }

    fn empty_rows(&self) -> Rc<[RegistrySession]> {
        Rc::clone(&self.empty)
    }

    fn bump_rows(&mut self) {
        self.rows_generation = self.rows_generation.wrapping_add(1).max(1);
    }

    fn next_attempt(&mut self) -> u64 {
        let attempt = self.next_attempt;
        self.next_attempt = self.next_attempt.wrapping_add(1).max(1);
        attempt
    }

    fn ensure_server(&mut self, server: &ServerKey) -> bool {
        if self.server.as_ref() == Some(server) {
            return false;
        }
        self.clear();
        self.server = Some(server.clone());
        true
    }

    pub(crate) fn rows_for(&self, key: &str) -> Rc<[RegistrySession]> {
        match self.entries.get(key) {
            Some(RowLoad::Requested { rows, .. }) | Some(RowLoad::Loaded { rows, .. }) => {
                Rc::clone(rows)
            }
            _ => self.empty_rows(),
        }
    }

    fn request_row(&mut self, key: &str) {
        let state = self.entries.get(key).cloned().unwrap_or(RowLoad::Unloaded);
        match state {
            RowLoad::Unloaded => {
                let attempt = self.next_attempt();
                let rows = self.empty_rows();
                self.entries.insert(
                    key.to_owned(),
                    RowLoad::Requested {
                        attempt,
                        stamp: 0,
                        rows,
                    },
                );
                self.dirty.remove(key);
            }
            RowLoad::Loaded { stamp, rows } => {
                let attempt = self.next_attempt();
                self.entries.insert(
                    key.to_owned(),
                    RowLoad::Requested {
                        attempt,
                        stamp,
                        rows,
                    },
                );
                self.dirty.remove(key);
            }
            RowLoad::Requested { attempt, stamp, rows } => {
                if self.dirty.remove(key) {
                    let attempt = self.next_attempt();
                    self.entries.insert(
                        key.to_owned(),
                        RowLoad::Requested {
                            attempt,
                            stamp,
                            rows,
                        },
                    );
                } else {
                    let _ = attempt;
                }
            }
        }
        self.trim_directory_entries();
    }

    fn cancel_request(&mut self, key: &str) {
        let Some(load) = self.entries.get(key).cloned() else {
            return;
        };
        let RowLoad::Requested { stamp, rows, .. } = load else {
            return;
        };
        if rows.is_empty() {
            self.entries.insert(key.to_owned(), RowLoad::Unloaded);
        } else {
            self.entries.insert(key.to_owned(), RowLoad::Loaded { stamp, rows });
            self.dirty.insert(key.to_owned());
        }
    }

    fn trim_directory_entries(&mut self) {
        while self.entries.len() > MAX_DIRECTORY_ENTRIES {
            let Some(first) = self.entries.keys().next().cloned() else {
                break;
            };
            self.entries.remove(&first);
        }
    }

    fn trim_tombstones(&mut self) {
        while self.tombstones.len() > MAX_TOMBSTONES {
            let Some(first) = self.tombstones.keys().next().cloned() else {
                break;
            };
            self.tombstones.remove(&first);
        }
    }

    fn index_session(&mut self, id: &str, key: &str) {
        if id.is_empty() || key.is_empty() {
            return;
        }
        self.row_index.insert(id.to_owned(), key.to_owned());
        while self.row_index.len() > MAX_SESSION_INDEX {
            let Some(first) = self.row_index.keys().next().cloned() else {
                break;
            };
            self.row_index.remove(&first);
        }
    }

    fn remove_from_rows(&mut self, key: &str, id: &str) -> bool {
        let Some(load) = self.entries.get(key).cloned() else {
            return false;
        };
        match load {
            RowLoad::Loaded { stamp, rows } => {
                if !rows.iter().any(|row| row.id == id) {
                    return false;
                }
                let filtered: Vec<RegistrySession> =
                    rows.iter().filter(|row| row.id != id).cloned().collect();
                self.entries.insert(
                    key.to_owned(),
                    RowLoad::Loaded {
                        stamp,
                        rows: Rc::from(filtered),
                    },
                );
                self.bump_rows();
                true
            }
            RowLoad::Requested { attempt, stamp, rows } => {
                if !rows.iter().any(|row| row.id == id) {
                    return false;
                }
                let filtered: Vec<RegistrySession> =
                    rows.iter().filter(|row| row.id != id).cloned().collect();
                self.entries.insert(
                    key.to_owned(),
                    RowLoad::Requested {
                        attempt,
                        stamp,
                        rows: Rc::from(filtered),
                    },
                );
                self.bump_rows();
                true
            }
            RowLoad::Unloaded => false,
        }
    }

    fn apply_created(&mut self, id: &str, key: &str) {
        self.tombstones.remove(id);
        self.index_session(id, key);
        self.dirty.insert(key.to_owned());
    }

    fn apply_deleted(&mut self, id: &str, key: &str) {
        self.epoch = self.epoch.wrapping_add(1).max(1);
        self.tombstones.insert(id.to_owned(), self.epoch);
        self.trim_tombstones();
        self.row_index.remove(id);
        self.remove_from_rows(key, id);
        self.dirty.insert(key.to_owned());
        self.bump_rows();
    }
}

/// State helpers used by view/projection/poll without host session queries.
impl State {
    pub(crate) fn sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]> {
        let Some(scope_state) = self.scopes.get(scope) else {
            return Rc::from(Vec::new());
        };
        scope_state.sessions.borrow().rows_for(dir_key)
    }

    pub(crate) fn session_dir_key(&self, scope: &ServerScope, id: &str) -> Option<String> {
        self.scopes
            .get(scope)?
            .sessions
            .borrow()
            .row_index
            .get(id)
            .cloned()
    }

    pub(crate) fn session_rows_generation(&self, scope: &ServerScope) -> u64 {
        self.scopes
            .get(scope)
            .map_or(0, |scope_state| scope_state.sessions.borrow().rows_generation)
    }

    pub(crate) fn loaded_directories(&self, scope: &ServerScope) -> Vec<String> {
        let mut out = Vec::new();
        let Some(scope_state) = self.scopes.get(scope) else {
            return out;
        };
        let store = scope_state.sessions.borrow();
        for load in store.entries.values() {
            let Some(rows) = load.rows() else {
                continue;
            };
            for row in rows.iter() {
                out.push(row.directory.clone());
            }
        }
        out
    }

}

fn visible_keys(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, platform: HostPlatform) -> Option<HashSet<String>> {
    let doc = host.registry().get(scope)?;
    Some(
        doc.visible()
            .into_iter()
            .map(|entry| directory_key(&entry.directory, platform))
            .filter(|key| !key.is_empty())
            .collect(),
    )
}

/// Whether any visible workspace row of the active scope is expanded. Used by the adapter stamp so
/// collapsed-only sidebars do not hash or subscribe to session sources.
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

/// Whether any expanded visible row currently renders at least one cached session (and therefore
/// relative-time text). Read-only: never calls a host session query.
pub fn has_visible_time_rows(host: &dyn WorkspaceRegistryHost) -> bool {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let Some(doc) = host.registry().get(&scope) else {
        return false;
    };
    for entry in doc.visible() {
        let key = directory_key(&entry.directory, platform);
        if !key.is_empty()
            && doc.expanded(&key)
            && !host.registry().sessions_for(&scope, &key).is_empty()
        {
            return true;
        }
    }
    false
}

/// Expand/collapse transition hook: expanding an unloaded/collapsed-dirty row schedules exactly
/// one lazy load; collapsing cancels a pending request and keeps any loaded snapshot cached.
pub(crate) fn expanded_changed(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    key: &str,
    expanded: bool,
) {
    if key.is_empty() || !host.registry().scopes.contains_key(scope) {
        return;
    }
    let server = host.active_server();
    let needs_mutation = {
        let Some(scope_state) = host.registry().scopes.get(scope) else {
            return;
        };
        let store = scope_state.sessions.borrow();
        if store.server.as_ref() != Some(&server) {
            true
        } else if expanded {
            match store.entries.get(key) {
                None | Some(RowLoad::Unloaded) => true,
                Some(RowLoad::Requested { .. }) => store.dirty.contains(key),
                Some(RowLoad::Loaded { .. }) => store.dirty.contains(key),
            }
        } else {
            matches!(store.entries.get(key), Some(RowLoad::Requested { .. }))
        }
    };
    if !needs_mutation {
        return;
    }
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(scope) else {
        return;
    };
    let mut store = scope_state.sessions.borrow_mut();
    let server_changed = store.ensure_server(&server);
    if expanded {
        let should_request = if server_changed {
            true
        } else {
            match store.entries.get(key) {
                None | Some(RowLoad::Unloaded) => true,
                Some(RowLoad::Requested { .. }) => store.dirty.contains(key),
                Some(RowLoad::Loaded { .. }) => store.dirty.contains(key),
            }
        };
        if should_request {
            store.request_row(key);
        }
    } else if matches!(store.entries.get(key), Some(RowLoad::Requested { .. })) {
        store.cancel_request(key);
    }
}

/// Incremental event refresh (notification-only; never touches storage or official state).
pub fn session_event(host: &mut dyn WorkspaceRegistryHost, event: SessionEvent) -> bool {
    if !host.registry_enabled() {
        return false;
    }
    let scope = host.active_scope();
    let server = host.active_server();
    let platform = host.host_platform();
    let Some(visible) = visible_keys(host, &scope, platform) else {
        return false;
    };
    if !host.registry().scopes.contains_key(&scope) {
        return false;
    }
    match event {
        SessionEvent::Created {
            id,
            parent_id,
            directory,
        } => {
            if parent_id.is_some() {
                return false;
            }
            let key = directory_key(&directory, platform);
            if key.is_empty() || !visible.contains(&key) {
                return false;
            }
            let state = host.registry_mut();
            let Some(scope_state) = state.scopes.get_mut(&scope) else {
                return false;
            };
            let mut store = scope_state.sessions.borrow_mut();
            store.ensure_server(&server);
            store.apply_created(&id, &key);
            true
        }
        SessionEvent::Deleted { id } => {
            let matched = {
                let Some(scope_state) = host.registry().scopes.get(&scope) else {
                    return false;
                };
                let store = scope_state.sessions.borrow();
                if store.server.as_ref() != Some(&server) {
                    return false;
                }
                store
                    .row_index
                    .get(&id)
                    .filter(|key| visible.contains(*key))
                    .cloned()
            };
            let Some(key) = matched else {
                return false;
            };
            let state = host.registry_mut();
            let Some(scope_state) = state.scopes.get_mut(&scope) else {
                return false;
            };
            let mut store = scope_state.sessions.borrow_mut();
            if store.ensure_server(&server) {
                return false;
            }
            store.apply_deleted(&id, &key);
            true
        }
        SessionEvent::Archived { id }
        | SessionEvent::Unarchived { id }
        | SessionEvent::Renamed { id }
        | SessionEvent::Activity { id } => {
            let matched = {
                let Some(scope_state) = host.registry().scopes.get(&scope) else {
                    return false;
                };
                let store = scope_state.sessions.borrow();
                if store.server.as_ref() != Some(&server) {
                    return false;
                }
                store
                    .row_index
                    .get(&id)
                    .filter(|key| visible.contains(*key))
                    .cloned()
            };
            let Some(key) = matched else {
                return false;
            };
            let state = host.registry_mut();
            let Some(scope_state) = state.scopes.get_mut(&scope) else {
                return false;
            };
            let mut store = scope_state.sessions.borrow_mut();
            if store.ensure_server(&server) {
                return false;
            }
            store.dirty.insert(key);
            true
        }
        SessionEvent::Moved { id, directory } => {
            let new_key = directory_key(&directory, platform);
            let old_key = {
                let Some(scope_state) = host.registry().scopes.get(&scope) else {
                    return false;
                };
                let store = scope_state.sessions.borrow();
                if store.server.as_ref() != Some(&server) {
                    None
                } else {
                    store.row_index.get(&id).cloned()
                }
            };
            let old_visible = old_key
                .as_ref()
                .is_some_and(|key| visible.contains(key));
            let new_visible = !new_key.is_empty() && visible.contains(&new_key);
            if old_key.is_none() && !new_visible {
                return false;
            }
            let state = host.registry_mut();
            let Some(scope_state) = state.scopes.get_mut(&scope) else {
                return false;
            };
            let mut store = scope_state.sessions.borrow_mut();
            store.ensure_server(&server);
            if !new_key.is_empty() {
                store.index_session(&id, &new_key);
            }
            if old_visible && let Some(old) = old_key {
                store.dirty.insert(old);
            }
            if new_visible {
                store.dirty.insert(new_key);
            }
            store.bump_rows();
            true
        }
    }
}

/// Reconnect notification: clears active-scope session caches/maps/tombstones and schedules one
/// full-table reload of all visible workspace directories without any availability probe.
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

/// Flushes requested/dirty row loads once per frame with scope/generation/server/attempt/tombstone
/// guards. The host snapshot is synchronous today; the guards keep an async reply path safe.
pub(crate) fn flush_loads(host: &mut dyn WorkspaceRegistryHost) -> bool {
    let scope = host.active_scope();
    let server = host.active_server();
    let platform = host.host_platform();
    let Some(scope_generation) = host.registry().scope_generation(&scope) else {
        return false;
    };
    let Some(doc) = host.registry().get(&scope).cloned() else {
        return false;
    };
    if !host.registry().scopes.contains_key(&scope) {
        return false;
    }
    let visible: Vec<String> = {
        let mut keys = Vec::new();
        for entry in doc.visible() {
            let key = directory_key(&entry.directory, platform);
            if !key.is_empty() && !keys.contains(&key) {
                keys.push(key);
            }
        }
        keys
    };
    let visible_set: HashSet<String> = visible.iter().cloned().collect();
    let expanded: HashSet<String> = visible
        .iter()
        .filter(|key| doc.expanded(key))
        .cloned()
        .collect();
    let current_stamp = if expanded.is_empty() {
        None
    } else {
        Some(host.session_stamp(&server))
    };

    let needs_work = {
        let Some(scope_state) = host.registry().scopes.get(&scope) else {
            return false;
        };
        let store = scope_state.sessions.borrow();
        store.server.as_ref() != Some(&server)
            || matches!(store.reload, ReloadState::Pending)
            || store.entries.keys().any(|key| !visible_set.contains(key))
            || store.dirty.iter().any(|key| !visible_set.contains(key))
            || store.row_index.values().any(|dir| !visible_set.contains(dir))
            || store
                .entries
                .iter()
                .any(|(key, load)| !expanded.contains(key) && matches!(load, RowLoad::Requested { .. }))
            || store.dirty.iter().any(|key| expanded.contains(key))
            || expanded.iter().any(|key| {
                matches!(
                    store.entries.get(key),
                    None | Some(RowLoad::Unloaded) | Some(RowLoad::Requested { .. })
                )
            })
            || expanded.iter().any(|key| {
                matches!(
                    store.entries.get(key),
                    Some(RowLoad::Loaded { stamp, .. }) if Some(*stamp) != current_stamp
                )
            })
    };
    if !needs_work {
        return false;
    }

    let mut changed = false;
    {
        let state = host.registry_mut();
        let Some(scope_state) = state.scopes.get_mut(&scope) else {
            return false;
        };
        let mut store = scope_state.sessions.borrow_mut();
        if store.ensure_server(&server) {
            changed = true;
        }
        if store.entries.keys().any(|key| !visible_set.contains(key)) {
            store.entries.retain(|key, _| visible_set.contains(key));
            changed = true;
        }
        if store.dirty.iter().any(|key| !visible_set.contains(key)) {
            store.dirty.retain(|key| visible_set.contains(key));
            changed = true;
        }
        if store.row_index.values().any(|dir| !visible_set.contains(dir)) {
            store.row_index.retain(|_, dir| visible_set.contains(dir));
            changed = true;
        }
        if matches!(store.reload, ReloadState::Pending) {
            store.reload = ReloadState::Idle;
            store.dirty.clear();
            store.row_index.clear();
            for key in &visible {
                store.request_row(key);
            }
            changed = true;
        } else {
            let collapsed: Vec<String> = store
                .entries
                .iter()
                .filter_map(|(key, load)| {
                    (!expanded.contains(key) && matches!(load, RowLoad::Requested { .. }))
                        .then(|| key.clone())
                })
                .collect();
            for key in collapsed {
                store.cancel_request(&key);
                changed = true;
            }
            for key in &expanded {
                let needs_request = match store.entries.get(key) {
                    None | Some(RowLoad::Unloaded) => true,
                    Some(RowLoad::Requested { .. }) => store.dirty.contains(key),
                    Some(RowLoad::Loaded { .. }) => {
                        store.dirty.contains(key)
                            || matches!(
                                store.entries.get(key),
                                Some(RowLoad::Loaded { stamp, .. }) if Some(*stamp) != current_stamp
                            )
                    }
                };
                if needs_request {
                    store.request_row(key);
                    changed = true;
                }
            }
        }
    }

    let (request_attempts, fetch_epoch) = {
        let Some(scope_state) = host.registry().scopes.get(&scope) else {
            return changed;
        };
        let store = scope_state.sessions.borrow();
        if store.server.as_ref() != Some(&server) {
            return changed;
        }
        let mut attempts = BTreeMap::new();
        for (key, load) in &store.entries {
            if let RowLoad::Requested { attempt, .. } = load {
                attempts.insert(key.clone(), *attempt);
            }
        }
        (attempts, store.epoch)
    };
    if request_attempts.is_empty() {
        return changed;
    }
    let fetch_stamp = current_stamp.unwrap_or_else(|| host.session_stamp(&server));
    let rows = host.session_rows(&server);
    if !host.registry_enabled()
        || host.active_scope() != scope
        || host.active_server() != server
    {
        return changed;
    }
    let tombstone_ids: HashSet<String> = {
        let Some(scope_state) = host.registry().scopes.get(&scope) else {
            return changed;
        };
        scope_state
            .sessions
            .borrow()
            .tombstones
            .keys()
            .cloned()
            .collect()
    };
    let filtered: Vec<RegistrySession> = rows
        .into_iter()
        .filter(|row| !tombstone_ids.contains(&row.id))
        .collect();
    let mut snapshot_index: BTreeMap<String, String> = BTreeMap::new();
    for row in &filtered {
        if row.server != server || row.parent_id.is_some() {
            continue;
        }
        let key = directory_key(&row.directory, platform);
        if !key.is_empty() && visible_set.contains(&key) {
            snapshot_index.entry(row.id.clone()).or_insert(key);
        }
    }
    let grouped = project::group_for_directories(&filtered, &visible_set, &server, platform);
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(&scope) else {
        return changed;
    };
    if scope_state.generation != scope_generation {
        return changed;
    }
    let mut store = scope_state.sessions.borrow_mut();
    if store.server.as_ref() != Some(&server) || store.epoch != fetch_epoch {
        return changed;
    }
    let mut applied_keys: BTreeSet<String> = BTreeSet::new();
    for (key, attempt) in &request_attempts {
        let current_attempt = match store.entries.get(key) {
            Some(RowLoad::Requested { attempt, .. }) => Some(*attempt),
            _ => None,
        };
        if current_attempt != Some(*attempt) || !visible_set.contains(key) {
            continue;
        }
        let rows_for_key = grouped.get(key).cloned().unwrap_or_else(|| store.empty_rows());
        let rows_for_key = if rows_for_key
            .iter()
            .any(|row| store.tombstones.contains_key(&row.id))
        {
            Rc::from(
                rows_for_key
                    .iter()
                    .filter(|row| !store.tombstones.contains_key(&row.id))
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        } else {
            rows_for_key
        };
        store.entries.insert(
            key.clone(),
            RowLoad::Loaded {
                stamp: fetch_stamp,
                rows: rows_for_key,
            },
        );
        store.dirty.remove(key);
        applied_keys.insert(key.clone());
    }
    if !applied_keys.is_empty() {
        store.row_index.retain(|_, dir| !applied_keys.contains(dir));
        for (id, dir) in &snapshot_index {
            if applied_keys.contains(dir) && !store.tombstones.contains_key(id) {
                store.index_session(id, dir);
            }
        }
        store.bump_rows();
        changed = true;
    }
    changed
}
