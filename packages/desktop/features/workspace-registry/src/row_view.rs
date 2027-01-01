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
use crate::status::{status_label, status_mark};
use crate::time;
use crate::view::{UI_SMALL, on_row_key, session_elem_key, take_drag_press};

pub(crate) const SESSION_ROW_H: f32 = 28.0;
const SESSION_ROW_GAP: f32 = 3.0;

/// Shared selection predicate for session row highlight and the waterline lift pass.
pub(crate) fn is_session_selected(
    session: &RegistrySession,
    tabs: &[OpenTabInfo],
    active_session_id: Option<&str>,
) -> bool {
    tabs.iter().any(|tab| {
        tab.active && tab.kind == OpenTabKind::Session && tab.tab_id == session.uid
    }) || active_session_id == Some(session.id.as_str())
}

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
        let focus_scope = row_scope.clone();
        let focus_dir = dir_key.to_owned();
        let focus_elem = elem_key.clone();
        let selected = is_session_selected(session, tabs, s.active_session_id());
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
                    crate::focus::row_focus_lost(s, tx, &focus_scope, &focus_dir, &focus_elem);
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
