use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use opencode_kit::servers::ServerScope;
use rune::{TextEdit, Tx};

use crate::host::{RegistrySession, WorkspaceRegistryHost};
use crate::model::WorkspaceRegistry;
use crate::path::directory_key;
use crate::sessions::SessionStore;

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

#[derive(Default)]
pub(crate) struct ScrollState {
    /// Last persisted scroll offset for this scope.
    pub(crate) saved: Cell<f64>,
    /// Last observed viewport offset, as reported by the scroll observer.
    pub(crate) observed: Cell<f64>,
    /// Set on first mount after hydration/switch so the scroller can restore once if still at 0.
    pub(crate) restore_pending: Cell<bool>,
    /// Whether the one-shot restore scroll request was already issued for the pending mount.
    pub(crate) restore_issued: Cell<bool>,
    /// Set by a render of the scope's view, cleared when hydration arms a fresh restore.
    pub(crate) restore_armed: Cell<bool>,
    /// Clamped offset reported by the one-shot restore; repeated observer frames at this same
    /// offset are restore settling, not user scrolling, and must not overwrite the saved offset.
    pub(crate) restore_ignore: Cell<Option<f64>>,
}

pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    pub(crate) scroll: Rc<ScrollState>,
    pub(crate) sessions: RefCell<SessionStore>,
    pub(crate) spelling_checked: Cell<bool>,
    pub(crate) spelling_stamp: Cell<Option<u64>>,
    pub(crate) focus_restore: SessionFocusRestore,
    pub(crate) focus_clock: f64,
    pub(crate) focus_user_input: bool,
}

impl ScopeState {
    pub(crate) fn new(phase: Phase) -> Self {
        let saved = phase.document().map_or(0.0, WorkspaceRegistry::scroll_top);
        Self {
            phase,
            generation: 1,
            scroll: Rc::new(ScrollState {
                saved: Cell::new(saved),
                observed: Cell::new(0.0),
                restore_pending: Cell::new(true),
                restore_issued: Cell::new(false),
                restore_armed: Cell::new(false),
                restore_ignore: Cell::new(None),
            }),
            sessions: RefCell::new(SessionStore::default()),
            spelling_checked: Cell::new(false),
            spelling_stamp: Cell::new(None),
            focus_restore: SessionFocusRestore::Idle,
            focus_clock: 0.0,
            focus_user_input: false,
        }
    }

    pub(crate) fn sync_scroll(&mut self) {
        if let Some(doc) = self.phase.document_mut() {
            doc.set_scroll_top(self.scroll.saved.get());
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
}

pub(crate) type PendingPick =
    Box<dyn FnOnce(&mut dyn WorkspaceRegistryHost, Option<String>, &mut Tx) + 'static>;
pub type PickedQueue = Rc<RefCell<Vec<(u64, Option<String>)>>>;

pub(crate) struct PendingPickEntry {
    pub(crate) token: u64,
    pub(crate) scope: ServerScope,
    pub(crate) generation: u64,
    pub(crate) done: PendingPick,
}

/// Bounded window (logical seconds from `poll`'s `now`) for restoring focus after a focused
/// session row disappears; the first ask is immediate and follow-ups use keyed wakes.
pub(crate) const SESSION_FOCUS_WINDOW_SECS: f64 = 1.5;
const SESSION_FOCUS_PROMPT_GRACE_SECS: f64 = 0.6;
const SESSION_FOCUS_MAX_ASKS: u8 = 4;
const FOCUS_EPS: f64 = 1e-6;

/// Feature-local focus tracking and restoration for a focused session row that disappears.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum SessionFocusRestore {
    #[default]
    Idle,
    Tracking { dir_key: String, row_elem_key: String },
    PendingRestore { dir_key: String, row_elem_key: String, started_at: f64, last_asked_at: f64, asks: u8 },
}

pub(crate) struct FocusFrame<'a> {
    pub(crate) now: f64,
    pub(crate) dialog_closed: bool,
    pub(crate) menu_closed: bool,
    pub(crate) user_input: bool,
    pub(crate) focused: Option<&'a str>,
    pub(crate) focus_in_sidebar: bool,
    pub(crate) focused_row: Option<(&'a str, &'a str)>,
    pub(crate) visible_keys: &'a [String],
}

pub(crate) enum SessionFocusEvent<'a> {
    Poll { frame: FocusFrame<'a>, tracked_present: bool },
    RowLost { frame: FocusFrame<'a>, dir_key: &'a str, row_elem_key: &'a str, row_still_rendered: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WakeDirective {
    Keep,
    At(f64),
    Cancel,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SessionFocusEffect {
    None,
    Transition { focus: Option<String>, wake: WakeDirective },
}

pub(crate) fn session_focus_step(state: &mut SessionFocusRestore, event: SessionFocusEvent<'_>) -> SessionFocusEffect {
    let current = std::mem::take(state);
    let (next, effect) = match event {
        SessionFocusEvent::Poll { frame, tracked_present } => poll_transition(current, frame, tracked_present),
        SessionFocusEvent::RowLost { frame, dir_key, row_elem_key, row_still_rendered } => {
            row_lost_transition(current, frame, dir_key, row_elem_key, row_still_rendered)
        }
    };
    *state = next;
    effect
}

fn restored_target(dir_key: &str, visible_keys: &[String]) -> String {
    // Owning visible workspace header, else next/fallback (first) visible header, else empty Add.
    if !dir_key.is_empty() && visible_keys.iter().any(|key| key == dir_key) {
        return crate::view::workspace_header_key(dir_key);
    }
    visible_keys
        .first()
        .map(|key| crate::view::workspace_header_key(key))
        .unwrap_or_else(|| "registry-add-folder-empty".to_owned())
}

fn next_check_at(started_at: f64, asks: u8) -> f64 {
    started_at + match asks { 0 | 1 => 0.12, 2 => 0.35, 3 => 0.80, _ => SESSION_FOCUS_WINDOW_SECS }
}

/// Framework/official relocation positions a pending restore may override: initial `None`,
/// registry row fallback inside the sidebar, and bounded early `prompt` focus after tab switch.
fn passive_position(focused: Option<&str>, focus_in_sidebar: bool, elapsed: f64) -> bool {
    match focused {
        None => true,
        Some("prompt") => elapsed <= SESSION_FOCUS_PROMPT_GRACE_SECS + FOCUS_EPS,
        Some(key) if focus_in_sidebar && (key.starts_with("registry-row-") || key == "registry-add-folder-row") => true,
        Some(_) => false,
    }
}

fn cancel_to_idle(current: SessionFocusRestore) -> (SessionFocusRestore, SessionFocusEffect) {
    match current {
        SessionFocusRestore::Idle => (SessionFocusRestore::Idle, SessionFocusEffect::None),
        SessionFocusRestore::PendingRestore { .. } => cancel_pending(),
        SessionFocusRestore::Tracking { .. } => idle_keep(),
    }
}

fn idle_keep() -> (SessionFocusRestore, SessionFocusEffect) {
    (SessionFocusRestore::Idle, SessionFocusEffect::Transition { focus: None, wake: WakeDirective::Keep })
}

fn cancel_pending() -> (SessionFocusRestore, SessionFocusEffect) {
    (SessionFocusRestore::Idle, SessionFocusEffect::Transition { focus: None, wake: WakeDirective::Cancel })
}

fn arm_pending(
    dir_key: String,
    row_elem_key: String,
    frame: FocusFrame<'_>,
    honor_input: bool,
) -> (SessionFocusRestore, SessionFocusEffect) {
    if honor_input && frame.user_input {
        return idle_keep();
    }
    let target = restored_target(&dir_key, frame.visible_keys);
    if frame.focused == Some(target.as_str()) || !passive_position(frame.focused, frame.focus_in_sidebar, 0.0) {
        return idle_keep();
    }
    let now = frame.now;
    (
        SessionFocusRestore::PendingRestore { dir_key, row_elem_key, started_at: now, last_asked_at: now, asks: 1 },
        SessionFocusEffect::Transition { focus: Some(target), wake: WakeDirective::At(next_check_at(now, 1)) },
    )
}

fn pending_poll(
    dir_key: String,
    row_elem_key: String,
    started_at: f64,
    last_asked_at: f64,
    asks: u8,
    frame: FocusFrame<'_>,
) -> (SessionFocusRestore, SessionFocusEffect) {
    let elapsed = frame.now - started_at;
    if !elapsed.is_finite() || elapsed + FOCUS_EPS >= SESSION_FOCUS_WINDOW_SECS {
        return cancel_pending();
    }
    let target = restored_target(&dir_key, frame.visible_keys);
    if frame.focused == Some(target.as_str()) {
        return cancel_pending();
    }
    if frame.user_input || !passive_position(frame.focused, frame.focus_in_sidebar, elapsed) {
        return cancel_pending();
    }
    let due = next_check_at(started_at, asks);
    if frame.now <= last_asked_at || frame.now + FOCUS_EPS < due {
        return (
            SessionFocusRestore::PendingRestore { dir_key, row_elem_key, started_at, last_asked_at, asks },
            SessionFocusEffect::None,
        );
    }
    if asks >= SESSION_FOCUS_MAX_ASKS {
        return cancel_pending();
    }
    let next_asks = asks + 1;
    (
        SessionFocusRestore::PendingRestore {
            dir_key,
            row_elem_key,
            started_at,
            last_asked_at: frame.now,
            asks: next_asks,
        },
        SessionFocusEffect::Transition {
            focus: Some(target),
            wake: WakeDirective::At(next_check_at(started_at, next_asks)),
        },
    )
}

fn poll_transition(
    current: SessionFocusRestore,
    frame: FocusFrame<'_>,
    tracked_present: bool,
) -> (SessionFocusRestore, SessionFocusEffect) {
    if !frame.dialog_closed || !frame.menu_closed {
        return cancel_to_idle(current);
    }
    match current {
        SessionFocusRestore::Idle => match frame.focused_row {
            Some((dir, row)) => (
                SessionFocusRestore::Tracking { dir_key: dir.to_owned(), row_elem_key: row.to_owned() },
                SessionFocusEffect::Transition { focus: None, wake: WakeDirective::Keep },
            ),
            None => (SessionFocusRestore::Idle, SessionFocusEffect::None),
        },
        SessionFocusRestore::Tracking { dir_key, row_elem_key } => {
            if !tracked_present {
                return arm_pending(dir_key, row_elem_key, frame, true);
            }
            match frame.focused_row {
                Some((dir, row)) if dir == dir_key && row == row_elem_key => (
                    SessionFocusRestore::Tracking { dir_key, row_elem_key },
                    SessionFocusEffect::None,
                ),
                Some((dir, row)) => (
                    SessionFocusRestore::Tracking { dir_key: dir.to_owned(), row_elem_key: row.to_owned() },
                    SessionFocusEffect::Transition { focus: None, wake: WakeDirective::Keep },
                ),
                None => cancel_to_idle(SessionFocusRestore::Tracking { dir_key, row_elem_key }),
            }
        }
        SessionFocusRestore::PendingRestore { dir_key, row_elem_key, started_at, last_asked_at, asks } => {
            pending_poll(dir_key, row_elem_key, started_at, last_asked_at, asks, frame)
        }
    }
}

fn row_lost_transition(
    current: SessionFocusRestore,
    frame: FocusFrame<'_>,
    dir_key: &str,
    row_elem_key: &str,
    row_still_rendered: bool,
) -> (SessionFocusRestore, SessionFocusEffect) {
    if !frame.dialog_closed || !frame.menu_closed {
        return cancel_to_idle(current);
    }
    if row_still_rendered {
        if let Some((dir, row)) = frame.focused_row {
            let next = SessionFocusRestore::Tracking { dir_key: dir.to_owned(), row_elem_key: row.to_owned() };
            if next == current {
                return (current, SessionFocusEffect::None);
            }
            return (next, SessionFocusEffect::Transition { focus: None, wake: WakeDirective::Keep });
        }
        return cancel_to_idle(current);
    }
    match current {
        SessionFocusRestore::Tracking { dir_key: tracked_dir, row_elem_key: tracked_row } => {
            if tracked_row == row_elem_key && tracked_dir == dir_key {
                arm_pending(dir_key.to_owned(), row_elem_key.to_owned(), frame, false)
            } else {
                (SessionFocusRestore::Tracking { dir_key: tracked_dir, row_elem_key: tracked_row }, SessionFocusEffect::None)
            }
        }
        SessionFocusRestore::Idle => arm_pending(dir_key.to_owned(), row_elem_key.to_owned(), frame, false),
        SessionFocusRestore::PendingRestore { dir_key, row_elem_key, started_at, last_asked_at, asks } => {
            pending_poll(dir_key, row_elem_key, started_at, last_asked_at, asks, frame)
        }
    }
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
    pub(crate) scroll_sink: Rc<RefCell<Option<(ServerScope, f64)>>>,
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
            scroll_sink: Rc::new(RefCell::new(None)),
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

    /// Shared queue receiving picked folder paths from the host picker callback.
    pub fn picked_queue(&self) -> PickedQueue {
        Rc::clone(&self.picked)
    }

    pub(crate) fn scope_generation(&self, scope: &ServerScope) -> Option<u64> {
        self.scopes.get(scope).map(|state| state.generation)
    }

    /// Marks `scope` as the scope the sidebar is rendering now and arms one scroll restore when
    /// the rendered scope changed.
    pub(crate) fn note_rendered(&self, scope: &ServerScope) {
        let changed = self
            .last_rendered
            .borrow_mut()
            .replace(scope.clone())
            .as_ref()
            != Some(scope);
        if let Some(state) = self.scopes.get(scope) {
            if changed {
                state.scroll.observed.set(0.0);
                state.scroll.restore_pending.set(true);
                state.scroll.restore_issued.set(false);
                state.scroll.restore_ignore.set(None);
            }
            state.scroll.restore_armed.set(true);
        }
    }

    pub(crate) fn clear_rendered(&self) {
        self.last_rendered.borrow_mut().take();
    }

    pub(crate) fn rendered(&self, scope: &ServerScope) -> bool {
        self.last_rendered.borrow().as_ref() == Some(scope)
    }

    /// Takes the one-shot scroll restore for a scope that has rendered since its mount or
    /// hydration, only while the live viewport is still at offset zero.
    pub(crate) fn take_scroll_restore(&self, scope: &ServerScope) -> Option<f64> {
        let state = self.scopes.get(scope)?;
        let scroll = &state.scroll;
        if !scroll.restore_armed.get() || !scroll.restore_pending.get() || scroll.restore_issued.get() {
            return None;
        }
        if scroll.observed.get() > 0.0 {
            scroll.restore_pending.set(false);
            return None;
        }
        let saved = scroll.saved.get();
        if !saved.is_finite() || saved <= 0.0 {
            scroll.restore_pending.set(false);
            return None;
        }
        scroll.restore_issued.set(true);
        Some(saved)
    }

    pub fn rename_dialog_open(&self) -> bool {
        matches!(self.dialog, DialogState::Rename { .. })
    }

    pub fn remove_dialog_open(&self) -> bool {
        matches!(self.dialog, DialogState::Remove { .. })
    }

    pub(crate) fn rename_edit(&self) -> Option<&TextEdit> {
        match &self.dialog {
            DialogState::Rename { editor, .. } => Some(editor),
            _ => None,
        }
    }

    pub(crate) fn rename_edit_mut(&mut self) -> Option<&mut TextEdit> {
        match &mut self.dialog {
            DialogState::Rename { editor, .. } => Some(editor),
            _ => None,
        }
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
