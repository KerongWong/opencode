//! Feature-owned session projection cache (UI-03, STAT-04/06/07).
//!
//! Kept separate from `sessions.rs` so the bounded cache types, recency metadata and eviction
//! rules stay in one place while `sessions.rs` owns event routing, reconnect handling and the
//! per-frame load flush. Eviction follows epoch and recency sequence order, never map key order.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use opencode_kit::servers::ServerKey;

use crate::host::RegistrySession;

const MAX_SESSION_INDEX: usize = 4096;
const MAX_TOMBSTONES: usize = 256;
const MAX_DIRECTORY_ENTRIES: usize = 256;
const INDEX_LRU_HYSTERESIS: usize = 64;
const DIRECTORY_LRU_HYSTERESIS: usize = 32;

/// Explicit per-directory lazy-load state. `Requested` keeps the previous snapshot (empty before
/// the first load) so render stays non-blocking while the single in-flight request resolves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowLoad {
    Unloaded,
    Requested {
        stamp: u64,
        rows: Rc<[RegistrySession]>,
    },
    Loaded {
        stamp: u64,
        rows: Rc<[RegistrySession]>,
    },
}

impl RowLoad {
    pub(crate) fn rows(&self) -> Option<&Rc<[RegistrySession]>> {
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

/// Bounded `session_id -> directory_key` mapping with a recency sequence for ordered eviction.
#[derive(Clone, Debug)]
pub(crate) struct IndexEntry {
    pub(crate) dir: String,
    pub(crate) seq: u64,
}

pub(crate) struct SessionStore {
    pub(crate) server: Option<ServerKey>,
    pub(crate) entries: BTreeMap<String, RowLoad>,
    /// Bounded `session_id -> directory_key` index for pure-ID and activity events.
    pub(crate) row_index: BTreeMap<String, IndexEntry>,
    /// Bounded deleted-ID tombstones recorded before scheduling a refresh (`id -> epoch`).
    pub(crate) tombstones: BTreeMap<String, u64>,
    /// Bounded moved-session directory overrides (`id -> directory_key`) for rejecting stale
    /// fetched snapshots while an add-open attempt awaits completion.
    pub(crate) moved: BTreeMap<String, IndexEntry>,
    /// Coalesced pending dirty rows for the current frame/batch.
    pub(crate) dirty: BTreeSet<String>,
    pub(crate) epoch: u64,
    /// Bumped whenever cached rows change so spelling adoption retries on new data.
    pub(crate) rows_generation: u64,
    pub(crate) reload: ReloadState,
    lru_seq: u64,
    pub(crate) dir_lru: BTreeMap<String, u64>,
    empty: Rc<[RegistrySession]>,
}

impl Default for SessionStore {
    fn default() -> Self {
        Self {
            server: None,
            entries: BTreeMap::new(),
            row_index: BTreeMap::new(),
            tombstones: BTreeMap::new(),
            moved: BTreeMap::new(),
            dirty: BTreeSet::new(),
            epoch: 1,
            rows_generation: 1,
            reload: ReloadState::Idle,
            lru_seq: 1,
            dir_lru: BTreeMap::new(),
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
            && self.moved.is_empty()
            && self.dirty.is_empty()
            && self.reload == ReloadState::Idle
    }

    pub(crate) fn clear(&mut self) {
        self.server = None;
        self.entries.clear();
        self.row_index.clear();
        self.tombstones.clear();
        self.moved.clear();
        self.dirty.clear();
        self.dir_lru.clear();
        self.epoch = self.epoch.wrapping_add(1).max(1);
        self.rows_generation = self.rows_generation.wrapping_add(1).max(1);
        self.reload = ReloadState::Idle;
        self.shrink_caches_after_bulk_change();
    }

    pub(crate) fn empty_rows(&self) -> Rc<[RegistrySession]> {
        Rc::clone(&self.empty)
    }

    pub(crate) fn bump_rows(&mut self) {
        self.rows_generation = self.rows_generation.wrapping_add(1).max(1);
    }

    fn next_lru_seq(&mut self) -> u64 {
        self.lru_seq = self.lru_seq.wrapping_add(1).max(1);
        self.lru_seq
    }

    pub(crate) fn ensure_server(&mut self, server: &ServerKey) -> bool {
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

    /// Readiness guard: only a `Loaded` row on the matching server with no pending reload.
    pub(crate) fn loaded_rows(&self, server: &ServerKey, key: &str) -> Option<Rc<[RegistrySession]>> {
        if self.server.as_ref() != Some(server) || self.reload != ReloadState::Idle {
            return None;
        }
        let load = self.entries.get(key)?;
        match load {
            RowLoad::Loaded { rows, .. } => Some(Rc::clone(rows)),
            _ => None,
        }
    }

    pub(crate) fn dir_for_session(&self, id: &str) -> Option<String> {
        self.row_index.get(id).map(|entry| entry.dir.clone())
    }

    pub(crate) fn moved_dir(&self, id: &str) -> Option<String> {
        self.moved.get(id).map(|entry| entry.dir.clone())
    }

    pub(crate) fn record_moved(&mut self, id: &str, key: &str) {
        if id.is_empty() {
            return;
        }
        let seq = self.next_lru_seq();
        self.moved.insert(
            id.to_owned(),
            IndexEntry {
                dir: key.to_owned(),
                seq,
            },
        );
        while self.moved.len() > MAX_TOMBSTONES {
            let Some(oldest) = self
                .moved
                .iter()
                .min_by(|(left_id, left), (right_id, right)| {
                    left.seq
                        .cmp(&right.seq)
                        .then_with(|| left_id.cmp(right_id))
                })
                .map(|(id, _)| id.clone())
            else {
                break;
            };
            self.moved.remove(&oldest);
        }
        self.shrink_caches_after_bulk_change();
    }

    pub(crate) fn touch_row_index(&mut self, id: &str) {
        if !self.row_index.contains_key(id) {
            return;
        }
        let seq = self.next_lru_seq();
        if let Some(entry) = self.row_index.get_mut(id) {
            entry.seq = seq;
        }
    }

    pub(crate) fn request_row(&mut self, key: &str, protected: &HashSet<String>) {
        let state = self.entries.get(key).cloned().unwrap_or(RowLoad::Unloaded);
        match state {
            RowLoad::Unloaded => {
                let rows = self.empty_rows();
                self.entries.insert(
                    key.to_owned(),
                    RowLoad::Requested { stamp: 0, rows },
                );
                self.dirty.remove(key);
            }
            RowLoad::Loaded { stamp, rows } => {
                self.entries.insert(
                    key.to_owned(),
                    RowLoad::Requested { stamp, rows },
                );
                self.dirty.remove(key);
            }
            RowLoad::Requested { .. } => {
                self.dirty.remove(key);
            }
        }
        self.touch_directory(key);
        self.trim_directory_entries(protected);
    }

    /// Collapsed cancelled requests keep cached snapshots as `Loaded` without re-entering the
    /// dirty set; re-opening refreshes through the stamp comparison or a later real dirty event.
    pub(crate) fn cancel_request(&mut self, key: &str) {
        let Some(load) = self.entries.get(key).cloned() else {
            return;
        };
        let RowLoad::Requested { stamp, rows } = load else {
            return;
        };
        if rows.is_empty() {
            self.entries.insert(key.to_owned(), RowLoad::Unloaded);
        } else {
            self.entries.insert(key.to_owned(), RowLoad::Loaded { stamp, rows });
        }
    }

    pub(crate) fn touch_directory(&mut self, key: &str) {
        let seq = self.next_lru_seq();
        self.dir_lru.insert(key.to_owned(), seq);
    }

    fn evictable_directory_count(&self, protected: &HashSet<String>) -> usize {
        self.entries
            .iter()
            .filter(|(key, load)| {
                !protected.contains(*key) && !matches!(load, RowLoad::Requested { .. })
            })
            .count()
    }

    pub(crate) fn directory_trim_needed(&self, protected: &HashSet<String>) -> bool {
        self.evictable_directory_count(protected) > MAX_DIRECTORY_ENTRIES
    }

    /// Evicts the least-recently-touched unlocked directory entries in one batch, protecting the
    /// `protected` open rows and any in-flight `Requested` rows. `directory_trim_needed` and
    /// `candidates` count the same non-protected, non-`Requested` set, so trimming that count to
    /// `MAX_DIRECTORY_ENTRIES - DIRECTORY_LRU_HYSTERESIS` always converges below the cap.
    pub(crate) fn trim_directory_entries(&mut self, protected: &HashSet<String>) -> bool {
        if !self.directory_trim_needed(protected) {
            return false;
        }
        let target = MAX_DIRECTORY_ENTRIES.saturating_sub(DIRECTORY_LRU_HYSTERESIS);
        let mut candidates: Vec<(u64, String)> = self
            .entries
            .iter()
            .filter(|(key, load)| {
                !protected.contains(*key) && !matches!(load, RowLoad::Requested { .. })
            })
            .map(|(key, _)| (self.dir_lru.get(key).copied().unwrap_or(0), key.clone()))
            .collect();
        candidates.sort_unstable();
        let remove = candidates.len().saturating_sub(target);
        if remove == 0 {
            return false;
        }
        for (_, key) in candidates.into_iter().take(remove) {
            self.entries.remove(&key);
            self.dir_lru.remove(&key);
        }
        self.shrink_caches_after_bulk_change();
        true
    }

    /// Evicts the oldest tombstone epoch first so fresh deletions can never be pushed out by
    /// lexicographically smaller session ids.
    pub(crate) fn trim_tombstones(&mut self) {
        while self.tombstones.len() > MAX_TOMBSTONES {
            let Some(oldest) = self
                .tombstones
                .iter()
                .min_by(|(left_id, left_epoch), (right_id, right_epoch)| {
                    left_epoch
                        .cmp(right_epoch)
                        .then_with(|| left_id.cmp(right_id))
                })
                .map(|(id, _)| id.clone())
            else {
                break;
            };
            self.tombstones.remove(&oldest);
        }
        self.shrink_caches_after_bulk_change();
    }

    /// Batch-trims the least-recently-touched session index entries back under the cap with
    /// hysteresis and a deterministic id tie-break.
    pub(crate) fn trim_row_index(&mut self) {
        if self.row_index.len() <= MAX_SESSION_INDEX {
            return;
        }
        let target = MAX_SESSION_INDEX.saturating_sub(INDEX_LRU_HYSTERESIS);
        let mut entries: Vec<(u64, String)> = self
            .row_index
            .iter()
            .map(|(id, entry)| (entry.seq, id.clone()))
            .collect();
        entries.sort_unstable();
        let remove = self.row_index.len().saturating_sub(target);
        for (_, id) in entries.into_iter().take(remove) {
            self.row_index.remove(&id);
        }
        self.shrink_caches_after_bulk_change();
    }

    pub(crate) fn index_session(&mut self, id: &str, key: &str) {
        if id.is_empty() || key.is_empty() {
            return;
        }
        let seq = self.next_lru_seq();
        self.row_index.insert(
            id.to_owned(),
            IndexEntry {
                dir: key.to_owned(),
                seq,
            },
        );
        self.trim_row_index();
    }

    /// Rebuilds `row_index` for refreshed `applied` directories from their rendered `grouped`
    /// rows only (never uncapped tail rows beyond the display limit). Sessions still rendered
    /// in the same directory keep their existing recency `seq`; newly indexed rows receive `seq`
    /// in ascending `activity` order (oldest first, newest last) so `trim_row_index` evicts
    /// least-recently-active rows first and keeps newest/displayed rows longest.
    pub(crate) fn reindex_directories(
        &mut self,
        applied: &BTreeSet<String>,
        grouped: &HashMap<String, Rc<[RegistrySession]>>,
    ) {
        let mut rendered: BTreeMap<String, (String, i64)> = BTreeMap::new();
        for dir in applied {
            if let Some(rows) = grouped.get(dir) {
                for row in rows.iter() {
                    if !row.id.is_empty() && !self.tombstones.contains_key(&row.id) {
                        rendered.insert(row.id.clone(), (dir.clone(), row.activity));
                    }
                }
            }
        }
        self.row_index.retain(|id, entry| match rendered.get(id) {
            Some((dir, _)) => dir == &entry.dir,
            None => !applied.contains(&entry.dir),
        });
        let mut ordered: Vec<(&String, &String, i64)> = rendered
            .iter()
            .map(|(id, (dir, activity))| (id, dir, *activity))
            .collect();
        // `descending()` session ids sort newest-first lexicographically, so equal-activity ties
        // order by id descending to give newer ids the larger `seq`.
        ordered.sort_unstable_by(|left, right| {
            left.2.cmp(&right.2).then_with(|| right.0.cmp(left.0))
        });
        for (id, dir, _) in ordered {
            if !self.row_index.contains_key(id) {
                let seq = self.next_lru_seq();
                self.row_index.insert(
                    id.clone(),
                    IndexEntry {
                        dir: dir.clone(),
                        seq,
                    },
                );
            }
        }
        self.trim_row_index();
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
            RowLoad::Requested { stamp, rows } => {
                if !rows.iter().any(|row| row.id == id) {
                    return false;
                }
                let filtered: Vec<RegistrySession> =
                    rows.iter().filter(|row| row.id != id).cloned().collect();
                self.entries.insert(
                    key.to_owned(),
                    RowLoad::Requested {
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

    pub(crate) fn apply_created(&mut self, id: &str, key: &str) {
        self.tombstones.remove(id);
        self.moved.remove(id);
        self.index_session(id, key);
        self.dirty.insert(key.to_owned());
    }

    pub(crate) fn apply_deleted(&mut self, id: &str, key: &str) {
        self.epoch = self.epoch.wrapping_add(1).max(1);
        self.tombstones.insert(id.to_owned(), self.epoch);
        self.trim_tombstones();
        self.moved.remove(id);
        self.row_index.remove(id);
        self.remove_from_rows(key, id);
        self.dirty.insert(key.to_owned());
        self.bump_rows();
    }

    /// BTree collections have no bulk capacity API, so releasing an emptied map after a
    /// clear/retain/trim pass is the allocation-shrink equivalent; non-empty working sets stay
    /// bounded by the hysteresis caps below their limits.
    pub(crate) fn shrink_caches_after_bulk_change(&mut self) {
        if self.entries.is_empty() {
            self.entries = BTreeMap::new();
        }
        if self.dir_lru.is_empty() {
            self.dir_lru = BTreeMap::new();
        }
        if self.row_index.is_empty() {
            self.row_index = BTreeMap::new();
        }
        if self.tombstones.is_empty() {
            self.tombstones = BTreeMap::new();
        }
        if self.moved.is_empty() {
            self.moved = BTreeMap::new();
        }
        if self.dirty.is_empty() {
            self.dirty = BTreeSet::new();
        }
    }
}
