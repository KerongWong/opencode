//! Feature-owned per-frame session loading, incremental event handling and reconnect reloads
//! (UI-03, STAT-04/06/07). Cache state and bounded eviction live in `session_cache.rs`; no Rune
//! widgets live here, and render only reads cached `Rc` slices without calling `host.session_rows`.

use std::collections::{BTreeSet, HashSet};

use opencode_kit::servers::ServerScope;

use crate::host::{RegistrySession, WorkspaceRegistryHost};
use crate::path::{HostPlatform, directory_key};
use crate::project;
pub(crate) use crate::session_cache::{ReloadState, RowLoad, SessionStore};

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
    // Protect every currently expanded visible directory, not just the toggled key, because
    // `request_row` runs `trim_directory_entries` and may evict non-protected `Loaded` rows.
    let protected: HashSet<String> = if expanded {
        let reg = host.registry();
        let platform = host.host_platform();
        let mut keys = HashSet::new();
        if let Some(doc) = reg.get(scope) {
            for entry in doc.visible() {
                let dir_key = directory_key(&entry.directory, platform);
                if !dir_key.is_empty() && doc.expanded(&dir_key) {
                    keys.insert(dir_key);
                }
            }
        }
        keys
    } else {
        HashSet::new()
    };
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
            store.request_row(key, &protected);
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
                    .dir_for_session(&id)
                    .filter(|key| visible.contains(key))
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
                    .dir_for_session(&id)
                    .filter(|key| visible.contains(key))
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
            store.touch_row_index(&id);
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
                    store.dir_for_session(&id)
                }
            };
            let old_visible = old_key
                .as_ref()
                .is_some_and(|key| visible.contains(key));
            let new_visible = !new_key.is_empty() && visible.contains(&new_key);
            if !old_visible && !new_visible {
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

/// Reconnect notification: clears active-scope session caches/maps/tombstones and schedules a
/// reload of the active scope's expanded rows without any availability probe.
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

/// Flushes requested/dirty row loads once per frame.
///
/// `session_rows` is a synchronous, non-reentrant `&self` read today, so only the pre-group
/// `tombstone_ids` filter and `epoch` tombstone values are live guards; direct guards after the
/// fetch are intentionally absent. If the host snapshot ever becomes asynchronous, restore
/// scope, generation, server and epoch re-checks plus request attempt tokens before applying
/// completions.
pub(crate) fn flush_loads(host: &mut dyn WorkspaceRegistryHost) -> bool {
    let scope = host.active_scope();
    let server = host.active_server();
    let platform = host.host_platform();
    // `visible_set` is the retention domain for cached entries/index rows; request, dirty-refresh,
    // stamp-refresh and collapsed-request cancellation use the load domain. Phase 6 keeps that
    // load domain on expanded visible rows; Phase 8 will switch this seam to `open`/`row_open`.
    let (visible_set, expanded) = {
        let Some(scope_state) = host.registry().scopes.get(&scope) else {
            return false;
        };
        let Some(doc) = scope_state.phase.document() else {
            return false;
        };
        let mut visible_set: HashSet<String> = HashSet::new();
        let mut expanded: HashSet<String> = HashSet::new();
        for entry in doc.visible() {
            let key = directory_key(&entry.directory, platform);
            if key.is_empty() || !visible_set.insert(key.clone()) {
                continue;
            }
            if doc.expanded(&key) {
                expanded.insert(key);
            }
        }
        (visible_set, expanded)
    };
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
            || store
                .row_index
                .values()
                .any(|entry| !visible_set.contains(&entry.dir))
            || store.entries.iter().any(|(key, load)| {
                !expanded.contains(key) && matches!(load, RowLoad::Requested { .. })
            })
            || store.dirty.iter().any(|key| expanded.contains(key))
            || expanded.iter().any(|key| {
                matches!(store.entries.get(key), None | Some(RowLoad::Unloaded))
            })
            || expanded.iter().any(|key| {
                matches!(
                    store.entries.get(key),
                    Some(RowLoad::Loaded { stamp, .. }) if Some(*stamp) != current_stamp
                )
            })
            || store.directory_trim_needed(&expanded)
    };

    let mut changed = false;
    if needs_work {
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
            store.dir_lru.retain(|key, _| visible_set.contains(key));
            changed = true;
        }
        if store.dirty.iter().any(|key| !visible_set.contains(key)) {
            store.dirty.retain(|key| visible_set.contains(key));
            changed = true;
        }
        if store
            .row_index
            .values()
            .any(|entry| !visible_set.contains(&entry.dir))
        {
            store
                .row_index
                .retain(|_, entry| visible_set.contains(&entry.dir));
            changed = true;
        }
        if matches!(store.reload, ReloadState::Pending) {
            store.reload = ReloadState::Idle;
            store.dirty.clear();
            store.row_index.clear();
            for key in &expanded {
                store.request_row(key, &expanded);
            }
            changed = true;
        }
        let collapsed: Vec<String> = store
            .entries
            .iter()
            .filter(|(key, load)| {
                !expanded.contains(*key) && matches!(load, RowLoad::Requested { .. })
            })
            .map(|(key, _)| key.clone())
            .collect();
        for key in collapsed {
            store.cancel_request(&key);
            changed = true;
        }
        for key in &expanded {
            let needs_request = match store.entries.get(key) {
                None | Some(RowLoad::Unloaded) => true,
                Some(RowLoad::Requested { .. }) => store.dirty.contains(key),
                Some(RowLoad::Loaded { stamp, .. }) => {
                    store.dirty.contains(key) || Some(*stamp) != current_stamp
                }
            };
            if needs_request {
                store.request_row(key, &expanded);
                changed = true;
            }
        }
        if store.trim_directory_entries(&expanded) {
            changed = true;
        }
        store.shrink_caches_after_bulk_change();
    }

    let requested_keys: Vec<String> = {
        let Some(scope_state) = host.registry().scopes.get(&scope) else {
            return changed;
        };
        let store = scope_state.sessions.borrow();
        if store.server.as_ref() != Some(&server) {
            return changed;
        }
        store
            .entries
            .iter()
            .filter(|(key, load)| {
                expanded.contains(*key) && matches!(load, RowLoad::Requested { .. })
            })
            .map(|(key, _)| key.clone())
            .collect()
    };
    if requested_keys.is_empty() {
        return changed;
    }

    let fetch_stamp = current_stamp.unwrap_or_else(|| host.session_stamp(&server));
    let rows = host.session_rows(&server);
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
    let grouped = project::group_for_directories(&filtered, &expanded, &server, platform);
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(&scope) else {
        return changed;
    };
    let mut store = scope_state.sessions.borrow_mut();
    let mut applied_keys: BTreeSet<String> = BTreeSet::new();
    for key in &requested_keys {
        if !expanded.contains(key)
            || !matches!(store.entries.get(key), Some(RowLoad::Requested { .. }))
        {
            continue;
        }
        let rows_for_key = grouped
            .get(key)
            .cloned()
            .unwrap_or_else(|| store.empty_rows());
        store.entries.insert(
            key.clone(),
            RowLoad::Loaded {
                stamp: fetch_stamp,
                rows: rows_for_key,
            },
        );
        store.dirty.remove(key);
        store.touch_directory(key);
        applied_keys.insert(key.clone());
    }
    if !applied_keys.is_empty() {
        store.reindex_directories(&applied_keys, &grouped);
        store.bump_rows();
        changed = true;
    }
    changed
}
