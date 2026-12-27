//! Session row projection (UI-03): exact normalized directory, root sessions only, newest
//! activity first, at most 50 rows per workspace. Ties break on session id so equal timestamps
//! stay deterministic.

use std::collections::{HashMap, HashSet};

use crate::host::RegistrySession;
use crate::path::{HostPlatform, directory_key};

pub const SESSION_LIMIT: usize = 50;

/// Groups the host's read-only session projection by the visible workspace keys. Hidden rows,
/// other directories, subdirectories and other servers never reach this function.
pub fn group_for_directories(
    rows: &[RegistrySession],
    directories: &HashSet<String>,
    platform: HostPlatform,
) -> HashMap<String, Vec<RegistrySession>> {
    let mut grouped: HashMap<String, Vec<RegistrySession>> = HashMap::new();
    for row in rows {
        let key = directory_key(&row.directory, platform);
        if key.is_empty() || !directories.contains(&key) {
            continue;
        }
        grouped.entry(key).or_default().push(row.clone());
    }
    for sessions in grouped.values_mut() {
        sessions.sort_by(|left, right| {
            right
                .activity
                .cmp(&left.activity)
                .then_with(|| left.id.cmp(&right.id))
        });
        sessions.truncate(SESSION_LIMIT);
    }
    grouped
}
