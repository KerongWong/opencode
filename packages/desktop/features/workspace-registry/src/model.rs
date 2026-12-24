use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::path::{HostPlatform, default_title, directory_key, normalize_directory, registrable};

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
        Some(Self {
            directory: value.get("directory")?.as_str()?.to_owned(),
            title: value.get("title")?.as_str()?.to_owned(),
            order: value.get("order")?.as_f64()?,
            created_at: value.get("createdAt")?.as_f64()?,
            removed_at: value.get("removedAt").and_then(Value::as_f64),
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegisterResult {
    /// The existing, restored, or newly registered entry. Rejected input returns `None`.
    pub entry: Option<WorkspaceEntry>,
    /// Whether persistence must be written. Reusing a visible entry is deliberately not a write.
    pub changed: bool,
}

/// The complete `workspace-registry.v1` value for one server scope.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkspaceRegistry {
    entries: Vec<WorkspaceEntry>,
    scroll_top: f64,
    /// Row fold state by `directory_key`; only `true` means expanded.
    expanded: BTreeMap<String, bool>,
}

impl WorkspaceRegistry {
    pub fn from_json(value: &Value) -> Self {
        let entries = value
            .get("entries")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(WorkspaceEntry::from_json)
            .collect();
        let scroll_top = value
            .get("scrollTop")
            .and_then(Value::as_f64)
            .unwrap_or_default();
        let expanded = value
            .get("expanded")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(key, value)| Some((key.clone(), value.as_bool()?)))
            .collect();
        Self {
            entries,
            scroll_top,
            expanded,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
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
        });
        entries
    }

    pub fn scroll_top(&self) -> f64 {
        self.scroll_top
    }

    pub fn expanded(&self, key: &str) -> bool {
        self.expanded.get(key) == Some(&true)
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
        let order = self
            .entries
            .iter()
            .fold(0.0_f64, |next, item| next.max(item.order + 1.0));
        self.entries.push(WorkspaceEntry {
            title: default_title(&directory),
            directory,
            order,
            created_at: now_ms as f64,
            removed_at: None,
        });
        RegisterResult {
            entry: self.entries.last().cloned(),
            changed: true,
        }
    }

    /// Masks the first matching visible record and prunes only its own fold state.
    /// Already-removed, unregistrable, and unmatched inputs are complete no-ops.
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
        self.entries[index].removed_at = Some(now_ms as f64);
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

    /// Writes visible rows' `order = index`, leaving removed and unlisted records unchanged.
    pub fn apply_order(&mut self, ordered_directories: &[String], platform: HostPlatform) -> bool {
        let mut positions = BTreeMap::new();
        for (index, directory) in ordered_directories.iter().enumerate() {
            positions
                .entry(directory_key(directory, platform))
                .or_insert(index as f64);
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
        let key = directory_key(directory, platform);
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

    fn find(&self, key: &str, platform: HostPlatform) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| directory_key(&entry.directory, platform) == key)
    }
}
