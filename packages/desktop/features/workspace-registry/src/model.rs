use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use crate::path::{HostPlatform, default_title, directory_key, normalize_directory, registrable};

/// Version marker written into each scope's `workspace-registry.v1` document. Decoding tolerates
/// old documents without the marker; unknown/missing values never discard recoverable data.
pub const DOCUMENT_VERSION: &str = "workspace-registry.v1";

#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceEntry {
    pub directory: String,
    pub title: String,
    pub order: f64,
    pub created_at: f64,
    pub removed_at: Option<f64>,
}

impl WorkspaceEntry {
    fn from_json(value: &Value) -> Option<Self> {
        let directory = value.get("directory")?.as_str()?.to_owned();
        if directory.trim().is_empty() || directory.contains('\0') {
            return None;
        }
        let title = value.get("title")?.as_str()?.to_owned();
        let order = value.get("order")?.as_f64().filter(|v| v.is_finite())?;
        let created_at = value.get("createdAt")?.as_f64().filter(|v| v.is_finite())?;
        // Damaged `removedAt` (wrong type or non-finite) is treated as absent instead of dropping
        // the record: the rest of the entry is recoverable (REG-04).
        let removed_at = value
            .get("removedAt")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite());
        Some(Self {
            directory,
            title,
            order,
            created_at,
            removed_at,
        })
    }

    fn to_json(&self) -> Value {
        let mut entry = Map::new();
        entry.insert("directory".into(), json!(self.directory));
        entry.insert("title".into(), json!(self.title));
        entry.insert("order".into(), json!(self.order));
        entry.insert("createdAt".into(), json!(self.created_at));
        if let Some(removed_at) = self.removed_at {
            entry.insert("removedAt".into(), json!(removed_at));
        }
        Value::Object(entry)
    }
}

/// Protection keys from the raw persisted JSON: every `WorkspaceEntry::from_json`-valid record
/// normalized to its platform key, collected BEFORE any `registrable` filter (DC-20 Definition A).
pub fn raw_protected_keys(value: &Value, platform: HostPlatform) -> BTreeSet<String> {
    value
        .get("entries")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(WorkspaceEntry::from_json)
        .map(|entry| directory_key(&entry.directory, platform))
        .filter(|key| !key.is_empty())
        .collect()
}

/// Count of structurally valid raw entries that are foreign to `platform`: either unregistrable
/// on `platform` while registrable on another `HostPlatform` variant, or a Win32-normalized UNC
/// spelling (`//server/share`) that POSIX `registrable` accepts but POSIX normalization would
/// rewrite into a form Win32 drops. Garbage rejected on every platform
/// (relative/empty/whitespace/device/pseudo-UNC) is excluded.
pub fn platform_mismatch_entries(value: &Value, platform: HostPlatform) -> usize {
    value
        .get("entries")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(WorkspaceEntry::from_json)
        .filter(|entry| platform_mismatch(&entry.directory, platform))
        .count()
}

fn platform_mismatch(directory: &str, platform: HostPlatform) -> bool {
    if !registrable(directory, platform) {
        return other_platforms(platform)
            .into_iter()
            .any(|other| registrable(directory, other));
    }
    // Win32 `to_json` stores UNC paths as `//server/share`. POSIX `registrable`
    // accepts any leading `/`, and `normalize_posix` rewrites it to
    // `/server/share`, which Win32 then drops — treat as a cross-platform entry.
    platform != HostPlatform::Win32
        && directory.starts_with("//")
        && registrable(directory, HostPlatform::Win32)
}

fn other_platforms(platform: HostPlatform) -> [HostPlatform; 2] {
    match platform {
        HostPlatform::Win32 => [HostPlatform::Darwin, HostPlatform::Linux],
        HostPlatform::Darwin => [HostPlatform::Win32, HostPlatform::Linux],
        HostPlatform::Linux => [HostPlatform::Win32, HostPlatform::Darwin],
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegisterResult {
    /// The existing, restored, or newly registered entry. Rejected input returns `None`.
    pub entry: Option<WorkspaceEntry>,
    /// Whether persistence must be written. Reusing a visible entry is deliberately not a write.
    pub changed: bool,
}

/// The complete `workspace-registry.v1` value for one server scope.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceRegistry {
    entries: Vec<WorkspaceEntry>,
    scroll_top: f64,
    /// Row fold state by `directory_key`; only `true` means expanded.
    expanded: BTreeMap<String, bool>,
}

impl Default for WorkspaceRegistry {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            scroll_top: 0.0,
            expanded: BTreeMap::new(),
        }
    }
}

impl WorkspaceRegistry {
    /// Tolerant decode of a persisted document (REG-04). Individual entries are validated
    /// independently; `scrollTop` and `expanded` fall back without affecting recoverable data.
    pub fn from_json(value: &Value) -> Self {
        Self::decode(value, None)
    }

    /// Like [`Self::from_json`], also normalizing each accepted directory spelling and each
    /// `expanded` key to its platform `directory_key`, and enforcing one record per normalized
    /// directory key for the host platform (first valid record wins).
    pub fn from_json_for(value: &Value, platform: HostPlatform) -> Self {
        Self::decode(value, Some(platform))
    }

    fn decode(value: &Value, platform: Option<HostPlatform>) -> Self {
        let mut entries: Vec<WorkspaceEntry> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        for raw in value
            .get("entries")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(mut entry) = WorkspaceEntry::from_json(raw) else {
                continue;
            };
            if let Some(platform) = platform {
                if !registrable(&entry.directory, platform) {
                    continue;
                }
                let directory = normalize_directory(&entry.directory, platform);
                let key = directory_key(&directory, platform);
                if key.is_empty() || seen.contains(&key) {
                    continue;
                }
                seen.push(key);
                entry.directory = directory;
            }
            entries.push(entry);
        }
        let scroll_top = value
            .get("scrollTop")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite() && *v >= 0.0)
            .unwrap_or_default();
        let expanded = value
            .get("expanded")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter(|(_, value)| value.as_bool() == Some(true))
            .map(|(key, _)| {
                let key = match platform {
                    Some(platform) => directory_key(key, platform),
                    None => key.clone(),
                };
                (key, true)
            })
            .collect();
        Self {
            entries,
            scroll_top,
            expanded,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "version": DOCUMENT_VERSION,
            "entries": self.entries.iter().map(WorkspaceEntry::to_json).collect::<Vec<_>>(),
            "scrollTop": self.scroll_top,
            "expanded": self.expanded.iter().filter(|(_, expanded)| **expanded).collect::<BTreeMap<_, _>>(),
        })
    }

    pub fn entries(&self) -> &[WorkspaceEntry] {
        &self.entries
    }

    pub fn visible(&self) -> Vec<&WorkspaceEntry> {
        let mut entries: Vec<_> = self
            .entries
            .iter()
            .filter(|entry| entry.removed_at.is_none())
            .collect();
        entries.sort_by(|left, right| {
            left.order
                .partial_cmp(&right.order)
                .unwrap_or(Ordering::Equal)
                .then_with(|| {
                    left.created_at
                        .partial_cmp(&right.created_at)
                        .unwrap_or(Ordering::Equal)
                })
                .then_with(|| left.directory.cmp(&right.directory))
        });
        entries
    }

    pub fn scroll_top(&self) -> f64 {
        self.scroll_top
    }

    pub fn expanded(&self, key: &str) -> bool {
        self.expanded.get(key) == Some(&true)
    }

    /// Registry lookup by normalized key (first matching record).
    pub fn entry_for_key(&self, key: &str, platform: HostPlatform) -> Option<&WorkspaceEntry> {
        self.entries
            .iter()
            .find(|entry| directory_key(&entry.directory, platform) == key)
    }

    pub fn register(
        &mut self,
        directory: &str,
        platform: HostPlatform,
        now_ms: i64,
    ) -> RegisterResult {
        if !registrable(directory, platform) {
            return RegisterResult::default();
        }
        let key = directory_key(directory, platform);
        if let Some(index) = self.find(&key, platform) {
            if self.entries[index].removed_at.is_none() {
                return RegisterResult {
                    entry: Some(self.entries[index].clone()),
                    changed: false,
                };
            }
            self.entries[index].removed_at = None;
            return RegisterResult {
                entry: Some(self.entries[index].clone()),
                changed: true,
            };
        }

        let directory = normalize_directory(directory, platform);
        // New entries append after every existing record, including removed ones that still hold
        // their original order slot (REG-06).
        let order = self
            .entries
            .iter()
            .fold(0.0_f64, |next, item| next.max(item.order + 1.0));
        let created_at = if now_ms as f64 >= 0.0 && (now_ms as f64).is_finite() {
            now_ms as f64
        } else {
            0.0
        };
        self.entries.push(WorkspaceEntry {
            title: default_title(&directory),
            directory,
            order,
            created_at,
            removed_at: None,
        });
        RegisterResult {
            entry: self.entries.last().cloned(),
            changed: true,
        }
    }

    /// Masks the first matching visible record and prunes only its own fold state.
    /// Already-removed, unregistrable, and unmatched inputs are complete no-ops, including any
    /// orphan keys in `expanded` (REG-07).
    pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
        if !registrable(directory, platform) {
            return false;
        }
        let key = directory_key(directory, platform);
        let Some(index) = self.entries.iter().position(|entry| {
            entry.removed_at.is_none() && directory_key(&entry.directory, platform) == key
        }) else {
            return false;
        };
        let removed_at = if now_ms as f64 >= 0.0 && (now_ms as f64).is_finite() {
            now_ms as f64
        } else {
            0.0
        };
        self.entries[index].removed_at = Some(removed_at);
        self.expanded.remove(&key);
        true
    }

    /// Renames only the local registry title, including for an already removed entry.
    pub fn rename(&mut self, directory: &str, title: &str, platform: HostPlatform) -> bool {
        let title = title.trim();
        if title.is_empty() {
            return false;
        }
        let key = directory_key(directory, platform);
        let Some(index) = self.find(&key, platform) else {
            return false;
        };
        if self.entries[index].title == title {
            return false;
        }
        self.entries[index].title = title.to_owned();
        true
    }

    /// Writes contiguous `order = index` (from 0) for currently visible records present in the
    /// final ordered list, leaving removed and unlisted records unchanged.
    pub fn apply_order(&mut self, ordered_directories: &[String], platform: HostPlatform) -> bool {
        let visible_keys: BTreeSet<String> = self
            .entries
            .iter()
            .filter(|entry| entry.removed_at.is_none())
            .map(|entry| directory_key(&entry.directory, platform))
            .collect();
        let mut positions = BTreeMap::new();
        let mut next = 0.0_f64;
        for directory in ordered_directories {
            if !registrable(directory, platform) {
                continue;
            }
            let key = directory_key(directory, platform);
            if !visible_keys.contains(&key) || positions.contains_key(&key) {
                continue;
            }
            positions.insert(key, next);
            next += 1.0;
        }
        let mut changed = false;
        for entry in &mut self.entries {
            if entry.removed_at.is_some() {
                continue;
            }
            let Some(position) = positions
                .get(&directory_key(&entry.directory, platform))
                .copied()
            else {
                continue;
            };
            if entry.order != position {
                entry.order = position;
                changed = true;
            }
        }
        changed
    }

    /// Adopts the server's spelling only when it resolves to the same directory key.
    pub fn adopt_directory(
        &mut self,
        directory: &str,
        server_directory: &str,
        platform: HostPlatform,
    ) -> bool {
        if !registrable(server_directory, platform) {
            return false;
        }
        let key = directory_key(directory, platform);
        if key.is_empty() {
            return false;
        }
        let spelling = normalize_directory(server_directory, platform);
        if directory_key(&spelling, platform) != key {
            return false;
        }
        let Some(index) = self.find(&key, platform) else {
            return false;
        };
        if self.entries[index].directory == spelling {
            return false;
        }
        self.entries[index].directory = spelling;
        true
    }

    pub fn set_scroll_top(&mut self, value: f64) -> bool {
        let value = sanitize_scroll(value);
        if self.scroll_top == value {
            return false;
        }
        self.scroll_top = value;
        true
    }

    pub fn set_expanded(&mut self, key: &str, value: bool) -> bool {
        if value {
            if self.expanded(key) {
                return false;
            }
            self.expanded.insert(key.to_owned(), true);
            return true;
        }
        self.expanded.remove(key).is_some()
    }

    /// Number of `expanded` keys that no `protected` key covers (empty keys are always orphan).
    pub fn orphan_expanded_count(&self, protected: &BTreeSet<String>) -> usize {
        self.expanded
            .keys()
            .filter(|key| is_orphan_key(key, protected))
            .count()
    }

    /// Removes orphan `expanded` keys only, leaving `entries`, `scroll_top` and every other field
    /// untouched; returns how many keys were removed.
    pub fn remove_orphan_expanded_keys(&mut self, protected: &BTreeSet<String>) -> usize {
        let before = self.expanded.len();
        self.expanded.retain(|key, _| !is_orphan_key(key, protected));
        before - self.expanded.len()
    }

    fn find(&self, key: &str, platform: HostPlatform) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| directory_key(&entry.directory, platform) == key)
    }
}

/// Single orphan predicate shared by count and removal: empty keys and keys with no matching
/// protected record are orphans.
fn is_orphan_key(key: &str, protected: &BTreeSet<String>) -> bool {
    key.is_empty() || !protected.contains(key)
}

fn sanitize_scroll(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 { value } else { 0.0 }
}
