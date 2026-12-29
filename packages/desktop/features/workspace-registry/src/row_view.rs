//! Expanded-row session list rendering (UI-03, STAT-01..07): single priority status marker,
//! title, relative age with tabular numerals and accessible description, official open flow and
//! non-interactive empty row.

use opencode_i18n::t;
use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_ui::focus::FocusExt;
use opencode_ui::palette::Pal;
use opencode_ui::style::single_line_title;
use rune::{El, KeyEvent, Tx, WakeKey, col, el, row, text};

use crate::host::{OpenTabInfo, OpenTabKind, RegistrySession, WorkspaceRegistryHost};
use crate::path::directory_key;
use crate::state::{
    DialogState, FocusFrame, MenuState, SessionFocusEffect, SessionFocusEvent,
    SessionFocusRestore, WakeDirective, session_focus_step,
};
use crate::status::{status_label, status_mark};
use crate::time;
use crate::view::{UI_SMALL, on_row_key, session_elem_key, take_drag_press};

pub(crate) const SESSION_ROW_H: f32 = 28.0;
const SESSION_ROW_GAP: f32 = 3.0;
/// Runtime-unique keyed wake for the bounded post-removal focus-restore follow-ups.
pub(crate) const SESSION_FOCUS_WAKE_KEY: WakeKey = WakeKey::new(0x7773_6672_3030_3031);

#[allow(clippy::too_many_arguments)]
pub(crate) fn session_rows<H: WorkspaceRegistryHost + 'static>(
    s: &H,
    p: &Pal,
    server: &ServerKey,
    dir_key: &str,
    sessions: &[RegistrySession],
    tabs: &[OpenTabInfo],
    now: i64,
) -> El {
    if sessions.is_empty() {
        return row()
            .key(format!("registry-empty-{dir_key}"))
            .w_full()
            .h(24.0)
            .pl(30.0)
            .pr(8.0)
            .center_y()
            .child(
                text(t!("rune.registry.noSessions"))
                    .font(UI_SMALL)
                    .color(p.faint)
                    .dir(rune::Direction::Auto),
            );
    }
    let mut list = col()
        .key(format!("registry-sessions-{dir_key}"))
        .w_full()
        .gap(SESSION_ROW_GAP);
    let row_scope = s.active_scope();
    for session in sessions {
        let row_key = format!("session:{dir_key}:{}", session.id);
        let elem_key = session_elem_key(dir_key, &session.id);
        let uid = session.uid.clone();
        let focus_scope = row_scope.clone();
        let focus_dir = dir_key.to_owned();
        let focus_elem = elem_key.clone();
        let selected = tabs.iter().any(|tab| {
            tab.active && tab.kind == OpenTabKind::Session && tab.tab_id == uid
        }) || s.active_session_id() == Some(session.id.as_str());
        let open_server = server.clone();
        let open_id = session.id.clone();
        let focus_key = row_key.clone();
        let title = single_line_title(&session.title, t!("rune.session.untitled")).into_owned();
        let resolved = session.status.resolve();
        let mark = status_mark(s, p, resolved);
        let age = time::label(now, session.activity);
        let label_status = status_label(resolved);
        let row_label = match label_status {
            Some(status) => t!(
                "rune.registry.sessionStatus",
                title = title.clone(),
                status = status
            ),
            None => title.clone(),
        };
        let row_el = row()
            .key(elem_key)
            .role("button")
            .label(row_label)
            .append_control_description(age.clone())
            .focusable(true)
            .press_on_return()
            .w_full()
            .h(SESSION_ROW_H)
            .pl(30.0)
            .pr(8.0)
            .gap(6.0)
            .center_y()
            .radius(6.0)
            .focus_inset(p)
            .hover_group_focus()
            .fill(if selected { p.pressed } else { rune::Color::TRANSPARENT })
            .hover(if selected { p.pressed } else { p.hover })
            .press(p.pressed)
            .on_press(move |s: &mut H, tx: &mut Tx| {
                if take_drag_press(s, &focus_key) {
                    return;
                }
                s.open_session(&open_server, &open_id, tx);
            })
            .on_key(move |s: &mut H, ev: &KeyEvent, tx: &mut Tx| {
                on_row_key(s, ev, tx, &row_key)
            })
            .on_focus_change(move |s: &mut H, focused: bool, tx: &mut Tx| {
                if !focused {
                    row_focus_lost(s, tx, &focus_scope, &focus_dir, &focus_elem);
                }
            })
            .child(
                el()
                    .key(format!("registry-status-{}", session.id))
                    .size(16.0, 16.0)
                    .center()
                    .a11y_hidden()
                    .children(mark),
            )
            .child(
                text(title)
                    .font(opencode_ui::style::UI)
                    .color(if selected { p.text } else { p.muted })
                    .group_color(p.text)
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .dir(rune::Direction::Auto)
                    .truncate_fade(),
            )
            .child(
                text(age)
                    .key(format!("registry-age-{}", session.id))
                    .font(UI_SMALL.features("\"tnum\""))
                    .color(if selected { p.muted } else { p.faint })
                    .shrink()
                    .dir(rune::Direction::Auto),
            );
        list = list.child(row_el);
    }
    list
}

pub(crate) fn rendered_session_owner(
    host: &dyn WorkspaceRegistryHost,
    elem_key: &str,
) -> Option<(String, String)> {
    let scope = host.active_scope();
    let platform = host.host_platform();
    let doc = host.registry().get(&scope)?;
    for entry in doc.visible() {
        let key = directory_key(&entry.directory, platform);
        if key.is_empty() || !doc.expanded(&key) {
            continue;
        }
        let sessions = host.registry().sessions_for(&scope, &key);
        for session in sessions.iter() {
            if session_elem_key(&key, &session.id) == elem_key {
                return Some((key, elem_key.to_owned()));
            }
        }
    }
    None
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
    if let Some(target) = focus
        && tx.focused() != Some(target.as_str())
    {
        tx.focus(target, tx.focus_visible());
    }
    match wake {
        WakeDirective::Keep => {}
        WakeDirective::At(due) => tx.wake_at_key(SESSION_FOCUS_WAKE_KEY, due),
        WakeDirective::Cancel => tx.cancel_wake(SESSION_FOCUS_WAKE_KEY),
    }
    true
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
    let focused = tx.focused().map(str::to_owned);
    let focus_in_sidebar = tx.focus_within("workspace-registry");
    let user_input = tx.input_waiting();
    let dialog_closed = matches!(host.registry().dialog, DialogState::Closed);
    let menu_closed = matches!(host.registry().menu, MenuState::Closed);
    let (mut restore, tracked_key) = {
        let Some(scope_state) = host.registry_mut().scopes.get_mut(&scope) else {
            return false;
        };
        scope_state.focus_clock = now;
        scope_state.focus_user_input = user_input;
        let restore = std::mem::replace(&mut scope_state.focus_restore, SessionFocusRestore::Idle);
        let tracked_key = match &restore {
            SessionFocusRestore::Tracking { row_elem_key, .. } => Some(row_elem_key.clone()),
            _ => None,
        };
        (restore, tracked_key)
    };
    let tracked_present = tracked_key
        .as_deref()
        .is_some_and(|key| rendered_session_owner(host, key).is_some());
    let focused_row = focused
        .as_deref()
        .and_then(|key| rendered_session_owner(host, key));
    let visible_keys = visible_directory_keys(host);
    let frame = FocusFrame {
        now,
        dialog_closed,
        menu_closed,
        user_input,
        focused: focused.as_deref(),
        focus_in_sidebar,
        focused_row: focused_row
            .as_ref()
            .map(|(dir, row)| (dir.as_str(), row.as_str())),
        visible_keys: &visible_keys,
    };
    let effect = session_focus_step(
        &mut restore,
        SessionFocusEvent::Poll { frame, tracked_present },
    );
    if let Some(scope_state) = host.registry_mut().scopes.get_mut(&scope) {
        scope_state.focus_restore = restore;
    }
    apply_focus_effect(tx, effect)
}

fn row_focus_lost<H: WorkspaceRegistryHost>(
    host: &mut H,
    tx: &mut Tx,
    captured_scope: &ServerScope,
    dir_key: &str,
    row_elem_key: &str,
) {
    if !host.registry_enabled() || host.active_scope() != *captured_scope {
        return;
    }
    let dialog_closed = matches!(host.registry().dialog, DialogState::Closed);
    let menu_closed = matches!(host.registry().menu, MenuState::Closed);
    let (mut restore, now, user_input) = {
        let Some(scope_state) = host.registry_mut().scopes.get_mut(captured_scope) else {
            return;
        };
        (
            std::mem::replace(&mut scope_state.focus_restore, SessionFocusRestore::Idle),
            scope_state.focus_clock,
            scope_state.focus_user_input,
        )
    };
    let focused = tx.focused().map(str::to_owned);
    let focus_in_sidebar = tx.focus_within("workspace-registry");
    let focused_row = focused
        .as_deref()
        .and_then(|key| rendered_session_owner(host, key));
    let row_still_rendered = rendered_session_owner(host, row_elem_key).is_some();
    let visible_keys = visible_directory_keys(host);
    let frame = FocusFrame {
        now,
        dialog_closed,
        menu_closed,
        user_input,
        focused: focused.as_deref(),
        focus_in_sidebar,
        focused_row: focused_row
            .as_ref()
            .map(|(dir, row)| (dir.as_str(), row.as_str())),
        visible_keys: &visible_keys,
    };
    let effect = session_focus_step(
        &mut restore,
        SessionFocusEvent::RowLost {
            frame,
            dir_key,
            row_elem_key,
            row_still_rendered,
        },
    );
    if let Some(scope_state) = host.registry_mut().scopes.get_mut(captured_scope) {
        scope_state.focus_restore = restore;
    }
    let _ = apply_focus_effect(tx, effect);
}
