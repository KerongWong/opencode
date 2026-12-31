//! Session focus tracking and bounded restoration: the pure `SessionFocusRestore` machine plus
//! the poll/commit edges that observe rendered session rows and apply focus/wake effects.

use opencode_kit::servers::ServerScope;
use rune::{Tx, WakeKey};

use crate::host::{RegistrySession, WorkspaceRegistryHost};
use crate::path::directory_key;
use crate::state::{DialogState, MenuState};

/// Bounded window (logical seconds from `poll`'s `now`) for restoring focus after a focused
/// session row disappears; the first ask is immediate and follow-ups use keyed wakes.
pub(crate) const SESSION_FOCUS_WINDOW_SECS: f64 = 1.5;
const SESSION_FOCUS_PROMPT_GRACE_SECS: f64 = 0.6;
const SESSION_FOCUS_MAX_ASKS: u8 = 4;
const FOCUS_EPS: f64 = 1e-6;

/// Runtime-unique keyed wake for the bounded post-removal focus-restore follow-ups.
pub(crate) const SESSION_FOCUS_WAKE_KEY: WakeKey = WakeKey::new(0x7773_6672_3030_3031);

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

pub(crate) fn rendered_session_owner(
    host: &dyn WorkspaceRegistryHost,
    elem_key: &str,
) -> Option<(String, String)> {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let reg = host.registry();
    let doc = reg.get(&scope)?;
    for entry in doc.visible() {
        let key = directory_key(&entry.directory, platform);
        if key.is_empty() || !reg.row_open(&scope, &key) {
            continue;
        }
        let sessions = reg.rendered_sessions_for(&scope, &key);
        for session in sessions.iter() {
            if session_elem_matches(elem_key, &key, session) {
                return Some((key, elem_key.to_owned()));
            }
        }
    }
    None
}

/// Borrowed exact full-key comparison for a rendered session row element key: fixed prefix,
/// exact directory key (which may itself contain colons), one separator, exact session id.
fn session_elem_matches(elem_key: &str, dir_key: &str, session: &RegistrySession) -> bool {
    let Some(rest) = elem_key.strip_prefix("registry-row-session:") else {
        return false;
    };
    let Some(rest) = rest.strip_prefix(dir_key) else {
        return false;
    };
    let Some(rest) = rest.strip_prefix(':') else {
        return false;
    };
    rest == session.id
}

fn visible_directory_keys(host: &dyn WorkspaceRegistryHost) -> Vec<String> {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let Some(doc) = host.registry().get(&scope) else {
        return Vec::new();
    };
    doc.visible()
        .into_iter()
        .filter_map(|entry| {
            let key = directory_key(&entry.directory, platform);
            (!key.is_empty()).then_some(key)
        })
        .collect()
}

fn apply_focus_effect(tx: &mut Tx, effect: SessionFocusEffect) -> bool {
    let SessionFocusEffect::Transition { focus, wake } = effect else {
        return false;
    };
    let mut acted = false;
    if let Some(target) = focus
        && tx.focused() != Some(target.as_str())
    {
        tx.focus(target, tx.focus_visible());
        acted = true;
    }
    match wake {
        WakeDirective::Keep => {}
        WakeDirective::At(due) => {
            tx.wake_at_key(SESSION_FOCUS_WAKE_KEY, due);
            acted = true;
        }
        WakeDirective::Cancel => {
            tx.cancel_wake(SESSION_FOCUS_WAKE_KEY);
            acted = true;
        }
    }
    acted
}

/// Per-frame focus tracking and bounded restoration for a disappearing focused session row.
/// Tracking updates happen once poll sees the focused row; restoration is armed when the tracked
/// row is no longer rendered (delete/refresh/collapse) and stepped on keyed wake follow-ups.
pub(crate) fn poll_focus_restore(
    host: &mut dyn WorkspaceRegistryHost,
    now: f64,
    tx: &mut Tx,
) -> bool {
    let scope = host.active_scope();
    let dialog_closed = matches!(host.registry().dialog, DialogState::Closed);
    let menu_closed = matches!(host.registry().menu, MenuState::Closed);
    let before = {
        let Some(scope_state) = host.registry().scopes.get(&scope) else {
            return false;
        };
        if matches!(scope_state.focus_restore, SessionFocusRestore::Idle)
            && (!dialog_closed
                || !menu_closed
                || !tx.focused().is_some_and(|key| key.starts_with("registry-row-session:")))
        {
            return false;
        }
        scope_state.focus_restore.clone()
    };
    let focused = tx.focused().map(str::to_owned);
    let focus_in_sidebar = tx.focus_within("workspace-registry");
    let user_input = tx.input_waiting();
    let overlays_closed = dialog_closed && menu_closed;

    let mut tracked_owner: Option<(String, String)> = None;
    let mut tracked_focused = false;
    let mut scanned: Option<(String, String)> = None;
    let mut needs_visible_keys = false;
    match &before {
        SessionFocusRestore::Idle => {
            if overlays_closed {
                scanned = focused.as_deref().and_then(|key| rendered_session_owner(host, key));
            }
        }
        SessionFocusRestore::Tracking { row_elem_key, .. } => {
            if overlays_closed {
                tracked_owner = rendered_session_owner(host, row_elem_key);
                if tracked_owner.is_none() {
                    needs_visible_keys = true;
                } else if focused.as_deref() == Some(row_elem_key.as_str()) {
                    tracked_focused = true;
                } else {
                    scanned = focused.as_deref().and_then(|key| rendered_session_owner(host, key));
                }
            }
        }
        SessionFocusRestore::PendingRestore { .. } => {
            if overlays_closed {
                needs_visible_keys = true;
            }
        }
    }
    let tracked_present = tracked_owner.is_some();
    let visible_keys = if needs_visible_keys {
        visible_directory_keys(host)
    } else {
        Vec::new()
    };
    let focused_row = tracked_owner
        .as_ref()
        .filter(|_| tracked_focused)
        .or(scanned.as_ref())
        .map(|(dir, row)| (dir.as_str(), row.as_str()));
    let frame = FocusFrame {
        now,
        dialog_closed,
        menu_closed,
        user_input,
        focused: focused.as_deref(),
        focus_in_sidebar,
        focused_row,
        visible_keys: &visible_keys,
    };
    let mut next = before.clone();
    let effect = session_focus_step(
        &mut next,
        SessionFocusEvent::Poll { frame, tracked_present },
    );
    let wrote = if next != before {
        match host.registry_mut().scopes.get_mut(&scope) {
            Some(scope_state) => {
                scope_state.focus_restore = next;
                true
            }
            None => false,
        }
    } else {
        false
    };
    wrote | apply_focus_effect(tx, effect)
}

pub(crate) fn row_focus_lost<H: WorkspaceRegistryHost>(
    host: &mut H,
    tx: &mut Tx,
    captured_scope: &ServerScope,
    dir_key: &str,
    row_elem_key: &str,
) {
    if !host.registry_enabled() || host.active_scope() != *captured_scope {
        return;
    }
    let now = tx.clock();
    let user_input = tx.input_waiting();
    let dialog_closed = matches!(host.registry().dialog, DialogState::Closed);
    let menu_closed = matches!(host.registry().menu, MenuState::Closed);
    let before = match host.registry().scopes.get(captured_scope) {
        Some(scope_state) => scope_state.focus_restore.clone(),
        None => return,
    };
    let focused = tx.focused().map(str::to_owned);
    let focus_in_sidebar = tx.focus_within("workspace-registry");
    let mut row_still_rendered = false;
    let mut scanned: Option<(String, String)> = None;
    let mut needs_visible_keys = false;
    if dialog_closed && menu_closed {
        row_still_rendered = rendered_session_owner(host, row_elem_key).is_some();
        if row_still_rendered {
            scanned = focused.as_deref().and_then(|key| rendered_session_owner(host, key));
        } else {
            needs_visible_keys = match &before {
                SessionFocusRestore::Idle | SessionFocusRestore::PendingRestore { .. } => true,
                SessionFocusRestore::Tracking { dir_key: tracked_dir, row_elem_key: tracked_row } => {
                    tracked_row == row_elem_key && tracked_dir == dir_key
                }
            };
        }
    }
    let visible_keys = if needs_visible_keys {
        visible_directory_keys(host)
    } else {
        Vec::new()
    };
    let frame = FocusFrame {
        now,
        dialog_closed,
        menu_closed,
        user_input,
        focused: focused.as_deref(),
        focus_in_sidebar,
        focused_row: scanned.as_ref().map(|(dir, row)| (dir.as_str(), row.as_str())),
        visible_keys: &visible_keys,
    };
    let mut next = before.clone();
    let effect = session_focus_step(
        &mut next,
        SessionFocusEvent::RowLost { frame, dir_key, row_elem_key, row_still_rendered },
    );
    if next != before
        && let Some(scope_state) = host.registry_mut().scopes.get_mut(captured_scope)
    {
        scope_state.focus_restore = next;
    }
    let _ = apply_focus_effect(tx, effect);
}
