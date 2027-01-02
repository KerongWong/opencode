use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use opencode_kit::servers::ServerScope;
use rune::{TextEdit, Tx};

use crate::add_open::{AddOpenFetched, AddOpenState};
use crate::availability::ScopeAvailability;
use crate::host::{RegistrySession, WorkspaceRegistryHost};
use crate::model::WorkspaceRegistry;
use crate::path::directory_key;
use crate::scroll::{ScrollInput, ScrollState};
use crate::sessions::SessionStore;
use crate::waterline::WaterlineState;

pub(crate) use crate::focus::SessionFocusRestore;

pub(crate) enum Phase {
    Waiting,
    /// Hydrated from the boot packet; storage is not ready yet and writes are still suppressed.
    Booted(WorkspaceRegistry),
    /// Changed by the user while booted; the change is kept and written once after storage is
    /// ready without clobbering the live edit.
    BootedDirty(WorkspaceRegistry),
    /// Reconciled with fully ready storage; per-scope writes are allowed when `persists()`.
    Ready(WorkspaceRegistry),
}

impl Phase {
    pub(crate) fn document(&self) -> Option<&WorkspaceRegistry> {
        match self {
            Self::Waiting => None,
            Self::Booted(doc) | Self::BootedDirty(doc) | Self::Ready(doc) => Some(doc),
        }
    }

    pub(crate) fn document_mut(&mut self) -> Option<&mut WorkspaceRegistry> {
        match self {
            Self::Waiting => None,
            Self::Booted(doc) | Self::BootedDirty(doc) | Self::Ready(doc) => Some(doc),
        }
    }
}

pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    pub(crate) scroll: RefCell<ScrollState>,
    pub(crate) sessions: RefCell<SessionStore>,
    pub(crate) availability: RefCell<ScopeAvailability>,
    pub(crate) add_open: RefCell<AddOpenState>,
    pub(crate) add_open_fetched: RefCell<Option<AddOpenFetched>>,
    pub(crate) waterlines: RefCell<BTreeMap<String, WaterlineState>>,
    pub(crate) spelling_checked: Cell<bool>,
    pub(crate) spelling_stamp: Cell<Option<u64>>,
    pub(crate) focus_restore: SessionFocusRestore,
    /// Raw pre-`registrable` protection keys rebuilt at every decode site; memory-only.
    pub(crate) raw_protected: BTreeSet<String>,
    /// Raw entries registrable only on another `HostPlatform`; rebuilt at every decode site,
    /// memory-only and never persisted.
    pub(crate) platform_mismatch_entries: usize,
}

impl ScopeState {
    pub(crate) fn new(phase: Phase) -> Self {
        let saved = phase.document().map_or(0.0, WorkspaceRegistry::scroll_top);
        Self {
            phase,
            generation: 1,
            scroll: RefCell::new(ScrollState::new(saved)),
            sessions: RefCell::new(SessionStore::default()),
            availability: RefCell::new(ScopeAvailability::default()),
            add_open: RefCell::new(AddOpenState::Idle),
            add_open_fetched: RefCell::new(None),
            waterlines: RefCell::new(BTreeMap::new()),
            spelling_checked: Cell::new(false),
            spelling_stamp: Cell::new(None),
            focus_restore: SessionFocusRestore::Idle,
            raw_protected: BTreeSet::new(),
            platform_mismatch_entries: 0,
        }
    }

    pub(crate) fn sync_scroll(&mut self) {
        let saved = self.scroll.borrow().saved;
        if let Some(doc) = self.phase.document_mut() {
            doc.set_scroll_top(saved);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum MenuState {
    #[default]
    Closed,
    Owned {
        scope: ServerScope,
        generation: u64,
        token: u64,
    },
}

#[derive(Clone, Default)]
pub(crate) enum DialogState {
    #[default]
    Closed,
    Rename {
        scope: ServerScope,
        generation: u64,
        directory: String,
        original: String,
        editor: Box<TextEdit>,
        return_focus: Option<String>,
    },
    Remove {
        scope: ServerScope,
        generation: u64,
        directory: String,
        title: String,
        return_focus: Option<String>,
    },
    MaintainExpanded {
        scope: ServerScope,
        generation: u64,
        return_focus: Option<String>,
    },
}

impl DialogState {
    pub(crate) fn scope(&self) -> Option<&ServerScope> {
        match self {
            Self::Closed => None,
            Self::Rename { scope, .. }
            | Self::Remove { scope, .. }
            | Self::MaintainExpanded { scope, .. } => Some(scope),
        }
    }

    pub(crate) fn generation(&self) -> Option<u64> {
        match self {
            Self::Closed => None,
            Self::Rename { generation, .. }
            | Self::Remove { generation, .. }
            | Self::MaintainExpanded { generation, .. } => Some(*generation),
        }
    }

    pub(crate) fn return_focus(&self) -> Option<String> {
        match self {
            Self::Closed => None,
            Self::Rename { return_focus, .. }
            | Self::Remove { return_focus, .. }
            | Self::MaintainExpanded { return_focus, .. } => return_focus.clone(),
        }
    }

    pub(crate) fn overlay_id(&self) -> Option<&'static str> {
        match self {
            Self::Closed => None,
            Self::Rename { .. } => Some(crate::RENAME_OVERLAY_ID),
            Self::Remove { .. } => Some(crate::REMOVE_OVERLAY_ID),
            Self::MaintainExpanded { .. } => Some(crate::MAINTAIN_OVERLAY_ID),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        match self {
            Self::Closed => false,
            Self::Rename { .. } | Self::Remove { .. } | Self::MaintainExpanded { .. } => true,
        }
    }

    pub(crate) fn rename_edit(&self) -> Option<&TextEdit> {
        match self {
            Self::Rename { editor, .. } => Some(editor.as_ref()),
            Self::Closed | Self::Remove { .. } | Self::MaintainExpanded { .. } => None,
        }
    }

    pub(crate) fn rename_edit_mut(&mut self) -> Option<&mut TextEdit> {
        match self {
            Self::Rename { editor, .. } => Some(editor.as_mut()),
            Self::Closed | Self::Remove { .. } | Self::MaintainExpanded { .. } => None,
        }
    }
}

pub(crate) type PendingPick =
    Box<dyn FnOnce(&mut dyn WorkspaceRegistryHost, Option<String>, f64, &mut Tx) + 'static>;
pub type PickedQueue = Rc<RefCell<Vec<(u64, Option<String>)>>>;

pub(crate) struct PendingPickEntry {
    pub(crate) token: u64,
    pub(crate) scope: ServerScope,
    pub(crate) generation: u64,
    pub(crate) done: PendingPick,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum DragState {
    #[default]
    Idle,
    Pressed {
        key: String,
    },
    Lifted {
        key: String,
        keys: Vec<String>,
        slots: Vec<[f32; 2]>,
        from: usize,
        to: usize,
        dy: f32,
    },
    Dropped {
        key: String,
    },
}

impl DragState {
    pub(crate) fn lifted(&self, key: &str) -> bool {
        matches!(self, Self::Lifted { key: lifted, .. } if lifted == key)
    }

    pub(crate) fn offset(&self, key: &str) -> f32 {
        let Self::Lifted { key: lifted, keys, slots, from, to, dy } = self else {
            return 0.0;
        };
        if key == lifted {
            return *dy;
        }
        let Some(index) = keys.iter().position(|k| k == key) else {
            return 0.0;
        };
        let step = slots[*from][1] + 3.0;
        if *from < index && index <= *to {
            -step
        } else if *to <= index && index < *from {
            step
        } else {
            0.0
        }
    }
}

pub(crate) enum DragEvent<'a> {
    Down { key: &'a str },
    Move { dx: f32, dy: f32, rows: &'a [(String, [f32; 2])] },
    Up { cancelled: bool },
    Press { key: &'a str },
    Flush,
}

pub(crate) enum DragEffect {
    None,
    Redraw,
    Reorder(Vec<String>),
    Swallow,
}

pub(crate) fn drag_step(state: &mut DragState, event: DragEvent<'_>) -> DragEffect {
    const SLOP: f32 = 4.0;
    match (std::mem::take(state), event) {
        (_, DragEvent::Down { key }) => {
            *state = DragState::Pressed { key: key.to_owned() };
            DragEffect::None
        }
        (DragState::Pressed { key }, DragEvent::Move { dx, dy, rows }) => {
            let from = rows.iter().position(|(row_key, _)| *row_key == key);
            let valid = from.filter(|_| {
                rows.len() > 1 && dx.is_finite() && dy.is_finite() && dx.hypot(dy) >= SLOP
            });
            let Some(from) = valid else {
                *state = DragState::Pressed { key };
                return DragEffect::None;
            };
            let (keys, slots): (Vec<String>, Vec<[f32; 2]>) =
                rows.iter().cloned().unzip();
            *state = DragState::Lifted {
                key,
                keys,
                slots,
                from,
                to: from,
                dy: 0.0,
            };
            drag_step(state, DragEvent::Move { dx, dy, rows })
        }
        (
            DragState::Lifted { key, keys, slots, from, .. },
            DragEvent::Move { dy, .. },
        ) => {
            let (first, last, own) = (slots[0], slots[slots.len() - 1], slots[from]);
            let min_dy = first[0] - own[0];
            let max_dy = ((last[0] + last[1]) - (own[0] + own[1])).max(min_dy);
            let dy = if dy.is_finite() && min_dy.is_finite() && max_dy.is_finite() {
                dy.clamp(min_dy, max_dy)
            } else {
                0.0
            };
            let mid = |slot: &[f32; 2]| slot[0] + slot[1] / 2.0;
            let to = if dy < 0.0 {
                let top = own[0] + dy;
                from - slots[..from].iter().filter(|slot| top < mid(slot)).count()
            } else {
                let bottom = own[0] + own[1] + dy;
                from + slots[from + 1..].iter().filter(|slot| bottom > mid(slot)).count()
            };
            *state = DragState::Lifted { key, keys, slots, from, to, dy };
            DragEffect::Redraw
        }
        (DragState::Lifted { key, mut keys, from, to, .. }, DragEvent::Up { cancelled }) => {
            if cancelled {
                *state = DragState::Idle;
                return DragEffect::Redraw;
            }
            *state = DragState::Dropped { key };
            if from == to {
                return DragEffect::Redraw;
            }
            let moved = keys.remove(from);
            keys.insert(to, moved);
            DragEffect::Reorder(keys)
        }
        (DragState::Pressed { .. }, DragEvent::Up { .. }) => DragEffect::None,
        (DragState::Dropped { key }, DragEvent::Press { key: pressed }) => {
            if key == pressed {
                DragEffect::Swallow
            } else {
                DragEffect::None
            }
        }
        (DragState::Dropped { .. }, DragEvent::Flush) => DragEffect::None,
        (previous, _) => {
            *state = previous;
            DragEffect::None
        }
    }
}

pub struct State {
    pub(crate) scopes: BTreeMap<ServerScope, ScopeState>,
    pub(crate) dialog: DialogState,
    pub(crate) menu: MenuState,
    pub(crate) picked: PickedQueue,
    pub(crate) pending_picks: Vec<PendingPickEntry>,
    pub(crate) next_token: u64,
    pub(crate) scroll_inbox: Rc<RefCell<Vec<(ServerScope, u64, ScrollInput)>>>,
    pub(crate) pending_scroll_wake_cancel: Cell<bool>,
    pub(crate) pending_add_open_wake_cancel: Cell<bool>,
    pub(crate) rects: Rc<RefCell<HashMap<String, [f32; 4]>>>,
    pub(crate) drag: DragState,
    pub(crate) last_scope: Option<ServerScope>,
    pub(crate) mode_enabled: bool,
    last_rendered: RefCell<Option<ServerScope>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            scopes: BTreeMap::new(),
            dialog: DialogState::Closed,
            menu: MenuState::Closed,
            picked: Rc::new(RefCell::new(Vec::new())),
            pending_picks: Vec::new(),
            next_token: 0,
            scroll_inbox: Rc::new(RefCell::new(Vec::new())),
            pending_scroll_wake_cancel: Cell::new(false),
            pending_add_open_wake_cancel: Cell::new(false),
            rects: Rc::new(RefCell::new(HashMap::new())),
            drag: DragState::Idle,
            last_scope: None,
            mode_enabled: false,
            last_rendered: RefCell::new(None),
        }
    }
}

impl State {
    /// The loaded document for `scope`, if hydration has reached at least the boot-packet stage
    /// (or a story installed one).
    pub fn get(&self, scope: &ServerScope) -> Option<&WorkspaceRegistry> {
        self.scopes.get(scope).and_then(|state| state.phase.document())
    }

    /// Whether the runtime availability machine currently forces `key` closed.
    pub fn is_unavailable(&self, scope: &ServerScope, key: &str) -> bool {
        self.scopes
            .get(scope)
            .is_some_and(|ss| ss.availability.borrow().row_forces_closed(key))
    }

    /// Single effective open rule: persisted `expanded` and not forced closed by availability.
    pub fn row_open(&self, scope: &ServerScope, key: &str) -> bool {
        self.get(scope).is_some_and(|doc| doc.expanded(key)) && !self.is_unavailable(scope, key)
    }

    /// Keys of visible rows whose effective open state is true.
    pub fn open_keys(&self, scope: &ServerScope) -> HashSet<String> {
        self.get(scope).map_or_else(HashSet::new, |doc| {
            let platform = crate::path::HostPlatform::current();
            doc.visible()
                .into_iter()
                .map(|entry| directory_key(&entry.directory, platform))
                .filter(|key| !key.is_empty() && self.row_open(scope, key))
                .collect()
        })
    }

    /// Shared queue receiving picked folder paths from the host picker callback.
    pub fn picked_queue(&self) -> PickedQueue {
        Rc::clone(&self.picked)
    }

    pub(crate) fn scope_generation(&self, scope: &ServerScope) -> Option<u64> {
        self.scopes.get(scope).map(|state| state.generation)
    }

    pub(crate) fn mark_rendered(&self, scope: &ServerScope) {
        *self.last_rendered.borrow_mut() = Some(scope.clone());
    }

    pub(crate) fn clear_rendered(&self) {
        self.last_rendered.borrow_mut().take();
    }

    pub(crate) fn rendered(&self, scope: &ServerScope) -> bool {
        self.last_rendered.borrow().as_ref() == Some(scope)
    }

    pub fn rename_dialog_open(&self) -> bool {
        self.dialog.overlay_id() == Some(crate::RENAME_OVERLAY_ID)
    }

    pub fn remove_dialog_open(&self) -> bool {
        self.dialog.overlay_id() == Some(crate::REMOVE_OVERLAY_ID)
    }

    pub fn maintenance_dialog_open(&self) -> bool {
        self.dialog.overlay_id() == Some(crate::MAINTAIN_OVERLAY_ID)
    }

    pub(crate) fn rename_edit(&self) -> Option<&TextEdit> {
        self.dialog.rename_edit()
    }

    pub(crate) fn rename_edit_mut(&mut self) -> Option<&mut TextEdit> {
        self.dialog.rename_edit_mut()
    }
}

/// State helpers used by view/projection/poll without host session queries.
impl State {
    /// Memory-only waterline state for one normalized row key; default when never lifted/clicked.
    pub fn waterline_for(&self, scope: &ServerScope, dir_key: &str) -> WaterlineState {
        self.scopes
            .get(scope)
            .and_then(|ss| ss.waterlines.borrow().get(dir_key).copied())
            .unwrap_or_default()
    }

    pub(crate) fn sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]> {
        let Some(scope_state) = self.scopes.get(scope) else {
            return Rc::from(Vec::new());
        };
        scope_state.sessions.borrow().rows_for(dir_key)
    }

    /// Waterline-visible session slice for an open workspace row (`row_open`): the first
    /// `effective` sessions of the full cached slice, empty when collapsed or forced closed.
    pub(crate) fn rendered_sessions_for(&self, scope: &ServerScope, dir_key: &str) -> Rc<[RegistrySession]> {
        if !self.row_open(scope, dir_key) {
            return Rc::from(Vec::new());
        }
        let all = self.sessions_for(scope, dir_key);
        let total = all.len();
        let state = self.waterline_for(scope, dir_key);
        let shown = crate::waterline::effective(total, state.stored, state.auto_high, state.required);
        if shown >= total {
            all
        } else {
            Rc::from(&all[..shown])
        }
    }

    pub(crate) fn session_dir_key(&self, scope: &ServerScope, id: &str) -> Option<String> {
        self.scopes
            .get(scope)?
            .sessions
            .borrow()
            .dir_for_session(id)
    }

    pub(crate) fn session_rows_generation(&self, scope: &ServerScope) -> u64 {
        self.scopes.get(scope).map_or(0, |scope_state| {
            scope_state.sessions.borrow().rows_generation
        })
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

/// Whether any visible workspace row of the active scope is open (`row_open`). Used by the adapter
/// stamp so collapsed-only sidebars do not hash or subscribe to session sources.
pub fn has_expanded_rows(host: &dyn WorkspaceRegistryHost) -> bool {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let reg = host.registry();
    let Some(doc) = reg.get(&scope) else {
        return false;
    };
    doc.visible().into_iter().any(|entry| {
        let key = directory_key(&entry.directory, platform);
        !key.is_empty() && reg.row_open(&scope, &key)
    })
}

/// Whether any open visible row currently renders at least one cached session (and therefore
/// relative-time text). Read-only: never calls a host session query.
pub fn has_visible_time_rows(host: &dyn WorkspaceRegistryHost) -> bool {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let reg = host.registry();
    let Some(doc) = reg.get(&scope) else {
        return false;
    };
    for entry in doc.visible() {
        let key = directory_key(&entry.directory, platform);
        if !key.is_empty()
            && reg.row_open(&scope, &key)
            && !reg.rendered_sessions_for(&scope, &key).is_empty()
        {
            return true;
        }
    }
    false
}
