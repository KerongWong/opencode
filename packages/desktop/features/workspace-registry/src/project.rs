//! Session row projection (UI-03): exact normalized directory, root sessions only, active server,
//! non-archived, newest activity first, at most 50 rows per workspace. Ties break on session id
//! so equal timestamps stay deterministic.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use opencode_kit::servers::ServerKey;

use crate::host::RegistrySession;
use crate::path::{HostPlatform, directory_key};

pub const SESSION_LIMIT: usize = 50;

/// Feature-owned UI-03 per-row filter: active server, root (`parent_id == None`), not archived.
pub fn is_visible_row(row: &RegistrySession, active_server: &ServerKey, platform: HostPlatform) -> bool {
    row.server == *active_server
        && row.parent_id.is_none()
        && !row.archived
        && !directory_key(&row.directory, platform).is_empty()
}

/// Groups the host's read-only session projection by the visible workspace keys. Only root,
/// non-archived rows on `active_server` whose normalized directory exactly matches a visible
/// workspace reach the grouped slices; rows are sorted by `activity` desc then `id` asc and
/// capped at `SESSION_LIMIT` per directory. Each group is an `Rc` slice so render/projection
/// helpers reuse it without cloning rows.
pub fn group_for_directories(
    rows: &[RegistrySession],
    directories: &HashSet<String>,
    active_server: &ServerKey,
    platform: HostPlatform,
) -> HashMap<String, Rc<[RegistrySession]>> {
    let mut grouped: HashMap<String, Vec<RegistrySession>> = HashMap::new();
    for row in rows {
        if row.server != *active_server || row.parent_id.is_some() || row.archived {
            continue;
        }
        let key = directory_key(&row.directory, platform);
        if key.is_empty() || !directories.contains(&key) {
            continue;
        }
        grouped.entry(key).or_default().push(row.clone());
    }
    let mut out = HashMap::with_capacity(grouped.len());
    for (key, mut sessions) in grouped {
        sessions.sort_by(|left, right| {
            right
                .activity
                .cmp(&left.activity)
                .then_with(|| left.id.cmp(&right.id))
        });
        sessions.truncate(SESSION_LIMIT);
        out.insert(key, Rc::from(sessions));
    }
    out
}
