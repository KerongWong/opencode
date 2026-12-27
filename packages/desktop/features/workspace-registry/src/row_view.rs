//! Expanded-row session list rendering (UI-03, STAT-01..07): single priority status marker,
//! title, relative age with tabular numerals and accessible description, official open flow and
//! non-interactive empty row.

use opencode_i18n::t;
use opencode_kit::servers::ServerKey;
use opencode_ui::focus::FocusExt;
use opencode_ui::palette::Pal;
use opencode_ui::style::single_line_title;
use rune::{El, KeyEvent, Tx, col, el, row, text};

use crate::host::{OpenTabInfo, OpenTabKind, RegistrySession, WorkspaceRegistryHost};
use crate::path::directory_key;
use crate::state::{DialogState, MenuState};
use crate::status::{status_label, status_mark};
use crate::time;
use crate::view::{UI_SMALL, on_row_key, session_elem_key, take_drag_press};

pub(crate) const SESSION_ROW_H: f32 = 28.0;
const SESSION_ROW_GAP: f32 = 3.0;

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
    for session in sessions {
        let row_key = format!("session:{dir_key}:{}", session.id);
        let elem_key = session_elem_key(dir_key, &session.id);
        let uid = session.uid.clone();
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

/// Restores focus when a focused session row disappears (delete/refresh/collapse/scope switch):
/// moves to the owning visible workspace header, else the first visible workspace header, else
/// the empty-state Add button. Never steals focus while a Registry dialog or menu is open.
pub(crate) fn restore_focus(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) -> bool {
    let Some(focused) = tx.focused().map(str::to_owned) else {
        return false;
    };
    if !focused.starts_with("registry-row-session:") {
        return false;
    }
    if !matches!(host.registry().dialog, DialogState::Closed)
        || !matches!(host.registry().menu, MenuState::Closed)
    {
        return false;
    }
    let scope = host.active_scope();
    let platform = host.host_platform();
    let Some(doc) = host.registry().get(&scope) else {
        if tx.focused() != Some(focused.as_str()) {
            return false;
        }
        tx.focus("registry-add-folder-empty", tx.focus_visible());
        return true;
    };
    let visible = doc.visible();
    let mut owner: Option<(String, bool)> = None;
    for entry in &visible {
        let key = directory_key(&entry.directory, platform);
        if key.is_empty() {
            continue;
        }
        let prefix = format!("registry-row-session:{key}:");
        if let Some(session_id) = focused.strip_prefix(&prefix) {
            let present = doc.expanded(&key)
                && host
                    .registry()
                    .sessions_for(&scope, &key)
                    .iter()
                    .any(|session| session.id == session_id);
            owner = Some((key, present));
            break;
        }
    }
    if owner.as_ref().is_some_and(|(_, present)| *present) {
        return false;
    }
    let target = match owner {
        Some((key, _)) => crate::view::workspace_header_key(&key),
        None => visible
            .first()
            .and_then(|entry| {
                let key = directory_key(&entry.directory, platform);
                (!key.is_empty()).then(|| crate::view::workspace_header_key(&key))
            })
            .unwrap_or_else(|| "registry-add-folder-empty".to_owned()),
    };
    if tx.focused() != Some(focused.as_str()) {
        return false;
    }
    tx.focus(target, tx.focus_visible());
    true
}
