//! Custom sidebar list, open-tabs strip, workspace/session rows, keyboard navigation and drag
//! reorder. The sidebar chrome and top actions stay official; this module only replaces the list
//! area below them.

use std::collections::HashSet;
use std::rc::Rc;

use opencode_i18n::t;
use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_ui::focus::FocusExt;
use opencode_ui::palette::{Pal, kit};
use opencode_ui::style::{activity_ring_sized, activity_ring_static, single_line_title};
use opencode_ui::widgets::button;
use rune::{Drag, El, Key, KeyEvent, Mods, Phase, PointerPress, ScrollPos, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::ButtonVariant;
use rune_theme_opencode::icons as ic;

use crate::host::{
    OpenTabInfo, OpenTabKind, RegistrySession, RegistryStatus, WorkspaceRegistryHost,
};
use crate::{add_folder, open_draft_for, open_workspace_menu, reorder_for, set_expanded_for};
use crate::model::WorkspaceRegistry;
use crate::path::{default_title, directory_key};
use crate::state::{DragEffect, DragEvent, DragState, ScrollState, drag_step};

const ROW_GAP: f32 = 3.0;
const ROW_H: f32 = 28.0;
const UI_SMALL: TextStyle = TextStyle::new(11.0, 440.0).lh(16.0);

pub fn scroll_key(scope: &ServerScope) -> String {
    let mut key = String::with_capacity("workspace-registry-scroll:".len() + scope.as_str().len());
    key.push_str("workspace-registry-scroll:");
    key.push_str(scope.as_str());
    key
}

fn row_elem_key(row_key: &str) -> String {
    format!("registry-row-{row_key}")
}

fn menu_key(directory_key: &str) -> String {
    format!("registry-menu-{directory_key}")
}

pub(crate) fn workspace_header_key(directory_key: &str) -> String {
    row_elem_key(&format!("workspace:{directory_key}"))
}

pub fn sidebar<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El {
    let scope = s.active_scope();
    let server = s.active_server();
    let platform = s.host_platform();
    let generation = s.registry().scope_generation(&scope).unwrap_or(0);
    s.registry().note_rendered(&scope);
    let doc = s
        .registry()
        .get(&scope)
        .cloned()
        .unwrap_or_else(WorkspaceRegistry::default);
    let visible: Vec<_> = doc.visible().into_iter().cloned().collect();
    let tabs: Vec<OpenTabInfo> = s
        .open_tabs_snapshot()
        .into_iter()
        .filter(|tab| tab.server == server)
        .collect();
    let directory_keys: HashSet<String> = visible
        .iter()
        .map(|entry| directory_key(&entry.directory, platform))
        .collect();
    let rows = s.registry().cached_sessions(s, &scope, &server);
    let grouped = crate::project::group_for_directories(&rows, &directory_keys, platform);
    let now = s.now_minute_ms();

    let mut content = col().key("registry-list-content").w_full().gap(ROW_GAP).pb(10.0);
    if !tabs.is_empty() {
        content = content.child(open_tabs_strip::<H>(s, p, &tabs));
    }
    if visible.is_empty() {
        content = content.child(empty_state::<H>(s, p));
    } else {
        let drag = &s.registry().drag;
        let total = visible.len();
        for (index, entry) in visible.iter().enumerate() {
            let key = directory_key(&entry.directory, platform);
            let expanded = doc.expanded(&key);
            let has_active = tabs.iter().any(|tab| {
                tab.active
                    && !tab.directory.is_empty()
                    && directory_key(&tab.directory, platform) == key
            }) || s.active_session_id().is_some_and(|id| {
                grouped
                    .get(&key)
                    .is_some_and(|sessions| sessions.iter().any(|session| session.id == id))
            });
            let offset = drag.offset(&key);
            let lifted = drag.lifted(&key);
            let header_key = format!("workspace:{key}");
            let mut header = workspace_row::<H>(
                s,
                p,
                &scope,
                generation,
                &server,
                &key,
                &entry.directory,
                &entry.title,
                expanded,
                has_active,
                index,
                total,
                &header_key,
            );
            if lifted {
                header = header.raise().offset(0.0, offset);
            } else if offset != 0.0 {
                header = header.offset(0.0, offset);
            }
            content = content.child(header);
            if expanded {
                content = content.child(session_rows::<H>(
                    s,
                    p,
                    &scope,
                    &server,
                    &key,
                    grouped.get(&key).map(Vec::as_slice).unwrap_or(&[]),
                    &tabs,
                    now,
                ));
            }
        }
        content = content.child(add_folder_row::<H>(s, p));
    }

    let scroll = s
        .registry()
        .scopes
        .get(&scope)
        .map(|state| Rc::clone(&state.scroll))
        .unwrap_or_else(|| Rc::new(ScrollState::default()));
    let scroll_scope = scope.clone();
    let scroll_sink = Rc::clone(&s.registry().scroll_sink);
    let observed = Rc::clone(&scroll);
    let viewport = col()
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .on_scroll_offset(move |at: ScrollPos| {
            let offset = f64::from(at.offset[1]);
            if offset.is_finite() && offset >= 0.0 {
                observed.observed.set(offset);
            }
            if let Ok(mut sink) = scroll_sink.try_borrow_mut() {
                *sink = Some((scroll_scope.clone(), offset));
            }
        });
    let scroller = opencode_ui::scroller::scroller(scroll_key(&scope))
        .build::<H>(p, viewport, content)
        .grow(1.0);
    col()
        .key("workspace-registry")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(
            col()
                .key("registry-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(scroller),
        )
}

fn empty_state<H: WorkspaceRegistryHost + 'static>(_s: &H, p: &Pal) -> El {
    let add = button(t!("rune.registry.addFolder"), ButtonVariant::Neutral)
        .on_press(|s: &mut H, tx: &mut Tx| {
            add_folder(s, tx);
            tx.instant();
        })
        .build(&kit(p))
        .key("registry-add-folder-empty");
    col()
        .key("registry-empty")
        .w_full()
        .py(28.0)
        .px(12.0)
        .gap(8.0)
        .center()
        .child(
            text(t!("rune.registry.empty.title"))
                .font(opencode_ui::style::UI_MED)
                .color(p.muted),
        )
        .child(
            text(t!("rune.registry.empty.description"))
                .font(UI_SMALL)
                .color(p.faint)
                .wrap(),
        )
        .child(add)
}

fn add_folder_row<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El {
    let _ = s;
    row()
        .key("registry-add-folder-row")
        .role("button")
        .label_static(t!("rune.registry.addFolder"))
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(ROW_H)
        .px(8.0)
        .gap(8.0)
        .center_y()
        .radius(6.0)
        .focus_inset(p)
        .hover(p.hover)
        .press(p.pressed)
        .on_press(|s: &mut H, tx: &mut Tx| {
            add_folder(s, tx);
            tx.instant();
        })
        .child(icon(&ic::FOLDER_ADD_LEFT, 16.0).color(p.icon_muted))
        .child(
            text(t!("rune.registry.addFolder"))
                .font(opencode_ui::style::UI)
                .color(p.muted)
                .group_color(p.text)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .dir(rune::Direction::Auto)
                .truncate_fade(),
        )
        .mt(6.0)
}

fn open_tabs_strip<H: WorkspaceRegistryHost + 'static>(
    _s: &H,
    p: &Pal,
    tabs: &[OpenTabInfo],
) -> El {
    let heading = row()
        .key("registry-open-tabs-heading")
        .w_full()
        .h(20.0)
        .px(8.0)
        .center_y()
        .child(
            text(t!("rune.registry.openTabs"))
                .font(TextStyle::new(11.0, 530.0).lh(16.0).tracking(0.05))
                .color(p.faint),
        );
    let mut strip = col().key("registry-open-tabs").w_full().gap(ROW_GAP).child(heading);
    for tab in tabs {
        let row_key = format!("open-tab:{}", tab.tab_id);
        let elem_key = row_elem_key(&row_key);
        let fallback = match tab.kind {
            OpenTabKind::Draft => t!("command.session.new"),
            OpenTabKind::Session => t!("rune.session.untitled"),
        };
        let title = single_line_title(&tab.title, fallback).into_owned();
        let tab_id = tab.tab_id.clone();
        let tab_id_key = tab_id.clone();
        let focus_key = row_key.clone();
        let glyph = match tab.kind {
            OpenTabKind::Draft => &ic::EDIT,
            OpenTabKind::Session => &ic::COMMENT,
        };
        let active = tab.active;
        let tab_row = row()
            .key(elem_key)
            .role("button")
            .label(title.clone())
            .focusable(true)
            .press_on_return()
            .w_full()
            .h(ROW_H)
            .px(8.0)
            .gap(8.0)
            .center_y()
            .radius(6.0)
            .focus_inset(p)
            .hover_group_focus()
            .fill(if active { p.pressed } else { rune::Color::TRANSPARENT })
            .hover(if active { p.pressed } else { p.hover })
            .press(p.pressed)
            .on_press(move |s: &mut H, tx: &mut Tx| {
                if take_drag_press(s, &focus_key) {
                    return;
                }
                s.focus_open_tab(&tab_id, tx);
            })
            .on_key(move |s: &mut H, ev: &KeyEvent, tx: &mut Tx| {
                on_row_key(s, ev, tx, &row_key_moved(&tab_id_key))
            })
            .child(icon(glyph, 14.0).color(if active { p.icon } else { p.icon_muted }))
            .child(
                text(title)
                    .font(opencode_ui::style::UI)
                    .color(if active { p.text } else { p.muted })
                    .group_color(p.text)
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .dir(rune::Direction::Auto)
                    .truncate_fade(),
            );
        strip = strip.child(tab_row);
    }
    strip.child(el().key("registry-open-tabs-rule").w_full().h(0.5).my(4.0).fill(p.border_muted))
}

fn row_key_moved(tab_id: &str) -> String {
    format!("open-tab:{tab_id}")
}

#[allow(clippy::too_many_arguments)]
fn workspace_row<H: WorkspaceRegistryHost + 'static>(
    _s: &H,
    p: &Pal,
    scope: &ServerScope,
    generation: u64,
    server: &ServerKey,
    key: &str,
    directory: &str,
    title: &str,
    expanded: bool,
    active: bool,
    index: usize,
    total: usize,
    row_key: &str,
) -> El {
    let elem_key = row_elem_key(row_key);
    let row_return_focus = elem_key.clone();
    let press_key = key.to_owned();
    let press_scope = scope.clone();
    let press_generation = generation;
    let ctx_scope = scope.clone();
    let ctx_generation = generation;
    let ctx_directory = directory.to_owned();
    let fallback_title = display_fallback(directory);
    let title_text = single_line_title(title, &fallback_title).into_owned();
    let ctx_title = title_text.clone();
    let drag_key = key.to_owned();
    let drag_scope = scope.clone();
    let drag_generation = generation;
    let layout_key = format!("dir:{key}");
    let key_handler_row = row_key.to_owned();
    let draft_server = server.clone();
    let draft_directory = directory.to_owned();
    let draft_scope = scope.clone();
    let draft_generation = generation;
    let draft_key = key.to_owned();
    let menu_elem_key = menu_key(key);
    let more_return_focus = menu_elem_key.clone();
    let more_key = key.to_owned();
    let menu_scope = scope.clone();
    let menu_generation = generation;
    let menu_directory = directory.to_owned();
    let menu_title = title_text.clone();
    let menu_anchor = menu_elem_key.clone();
    let row_is_active = active || expanded;
    let title_for_label = title_text.clone();
    row()
        .key(elem_key)
        .role("button")
        .label(title_for_label.clone())
        .expanded(expanded)
        .focusable(true)
        .press_on_return()
        .position_in_set(index + 1, total)
        .w_full()
        .h(ROW_H)
        .px(6.0)
        .gap(5.0)
        .center_y()
        .radius(6.0)
        .focus_inset(p)
        .hover_group_focus()
        .fill(if row_is_active { p.pressed } else { rune::Color::TRANSPARENT })
        .hover(if row_is_active { p.pressed } else { p.hover })
        .press(p.pressed)
        .on_press(move |s: &mut H, tx: &mut Tx| {
            if take_drag_press(s, &press_key) {
                return;
            }
            let _ = set_expanded_for(s, &press_scope, press_generation, &press_key, !expanded);
            tx.instant();
        })
        .on_secondary_press(move |s: &mut H, press: PointerPress, tx: &mut Tx| {
            open_workspace_menu(
                s,
                &ctx_scope,
                ctx_generation,
                &ctx_directory,
                &ctx_title,
                press.into(),
                row_return_focus.clone(),
                tx,
            );
        })
        .on_drag(move |s: &mut H, drag: &mut Drag, tx: &mut Tx| {
            on_workspace_drag(s, &drag_scope, drag_generation, &drag_key, drag, tx);
        })
        .on_layout_tx(move |s: &mut H, rect: [f32; 4], tx: &mut Tx| {
            if rect.iter().all(|value| value.is_finite())
                && let Ok(mut rects) = s.registry().rects.try_borrow_mut()
            {
                rects.insert(layout_key.clone(), rect);
            }
            tx.live_only();
        })
        .on_key(move |s: &mut H, ev: &KeyEvent, tx: &mut Tx| {
            on_row_key(s, ev, tx, &key_handler_row)
        })
        .child(
            icon(&ic::CHEVRON_DOWN, 14.0)
                .color(p.icon_faint)
                .icon_rotation(if expanded { 0.0 } else { -std::f32::consts::FRAC_PI_2 })
                .mirror_in_rtl(),
        )
        .child(icon(&ic::FOLDER, 16.0).color(p.icon_muted))
        .child(
            text(title_text)
                .font(opencode_ui::style::UI)
                .color(if row_is_active { p.text } else { p.muted })
                .group_color(p.text)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .dir(rune::Direction::Auto)
                .truncate_fade(),
        )
        .child(
            el()
                .key(format!("registry-new-draft-{key}"))
                .role("button")
                .label(t!("rune.registry.newDraftIn", title = title_for_label.clone()))
                .help(t!("rune.registry.newDraftIn", title = title_for_label))
                .focusable(true)
                .press_on_return()
                .size(22.0, 22.0)
                .radius(4.0)
                .center()
                .focus_inset(p)
                .hover(p.hover)
                .press(p.pressed)
                .on_press(move |s: &mut H, tx: &mut Tx| {
                    if take_drag_press(s, &draft_key) {
                        return;
                    }
                    tx.instant();
                    open_draft_for(
                        s,
                        &draft_scope,
                        draft_generation,
                        &draft_server,
                        &draft_directory,
                        tx,
                    );
                })
                .child(icon(&ic::EDIT, 14.0).color(p.icon_faint).group_color(p.icon)),
        )
        .child(
            el()
                .key(menu_elem_key)
                .role("button")
                .label(t!("rune.registry.workspaceActions", title = title_for_label))
                .help(t!("rune.registry.workspaceActions", title = title_for_label))
                .focusable(true)
                .press_on_return()
                .size(22.0, 22.0)
                .radius(4.0)
                .center()
                .focus_inset(p)
                .hover(p.hover)
                .press(p.pressed)
                .on_press(move |s: &mut H, tx: &mut Tx| {
                    if take_drag_press(s, &more_key) {
                        return;
                    }
                    tx.instant();
                    open_workspace_menu(
                        s,
                        &menu_scope,
                        menu_generation,
                        &menu_directory,
                        &menu_title,
                        rune::PopupAnchor::Key(menu_anchor.clone()),
                        more_return_focus.clone(),
                        tx,
                    );
                })
                .child(icon(&ic::OUTLINE_DOTS, 14.0).color(p.icon_faint).group_color(p.icon)),
        )
}

#[allow(clippy::too_many_arguments)]
fn session_rows<H: WorkspaceRegistryHost + 'static>(
    s: &H,
    p: &Pal,
    _scope: &ServerScope,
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
    let mut list = col().key(format!("registry-sessions-{dir_key}")).w_full().gap(ROW_GAP);
    for session in sessions {
        let row_key = format!("session:{dir_key}:{}", session.id);
        let elem_key = row_elem_key(&row_key);
        let uid = session.uid.clone();
        let selected = tabs.iter().any(|tab| tab.active && tab.kind == OpenTabKind::Session && tab.tab_id == uid)
            || s.active_session_id() == Some(session.id.as_str());
        let open_server = server.clone();
        let open_id = session.id.clone();
        let focus_key = row_key.clone();
        let title = single_line_title(&session.title, t!("rune.session.untitled")).into_owned();
        let mark = status_mark(s, p, session.status);
        let age = crate::time::label(now, session.activity);
        let status_label = status_label(session.status);
        let row_label = match status_label {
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
            .focusable(true)
            .press_on_return()
            .w_full()
            .h(ROW_H)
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
                    .shrink(),
            );
        list = list.child(row_el);
    }
    list
}

fn status_label(status: RegistryStatus) -> Option<String> {
    match status {
        RegistryStatus::Idle => None,
        RegistryStatus::Failed => Some(t!("rune.registry.status.failed").to_owned()),
        RegistryStatus::Approval => Some(t!("rune.registry.status.approval").to_owned()),
        RegistryStatus::Input => Some(t!("rune.registry.status.input").to_owned()),
        RegistryStatus::Working => Some(t!("rune.registry.status.working").to_owned()),
        RegistryStatus::Unread => Some(t!("rune.registry.status.unread").to_owned()),
    }
}

fn status_mark<H: WorkspaceRegistryHost>(s: &H, p: &Pal, status: RegistryStatus) -> Option<El> {
    match status {
        RegistryStatus::Idle => None,
        RegistryStatus::Failed => Some(icon(&ic::CIRCLE_X, 14.0).color(p.danger).a11y_hidden()),
        RegistryStatus::Approval => Some(
            icon(&ic::CIRCLE_EXCLAMATION, 14.0)
                .color(p.warning)
                .a11y_hidden(),
        ),
        RegistryStatus::Input => Some(icon(&ic::HELP, 14.0).color(p.warning).a11y_hidden()),
        RegistryStatus::Working => Some(if s.reduced_motion() {
            activity_ring_static(p, 14.0)
        } else {
            activity_ring_sized(p, 14.0)
        }),
        RegistryStatus::Unread => Some(
            icon(&ic::CHECK_SMALL, 14.0)
                .color(p.success)
                .a11y_hidden(),
        ),
    }
}

fn focus_order<H: WorkspaceRegistryHost>(s: &H) -> Vec<String> {
    let scope = s.active_scope();
    let server = s.active_server();
    let platform = s.host_platform();
    let mut out = Vec::new();
    for tab in s
        .open_tabs_snapshot()
        .into_iter()
        .filter(|tab| tab.server == server)
    {
        out.push(format!("open-tab:{}", tab.tab_id));
    }
    let Some(doc) = s.registry().get(&scope) else {
        return out;
    };
    let visible = doc.visible();
    let directory_keys: HashSet<String> = visible
        .iter()
        .map(|entry| directory_key(&entry.directory, platform))
        .collect();
    let rows = s.registry().cached_sessions(s, &scope, &server);
    let grouped = crate::project::group_for_directories(&rows, &directory_keys, platform);
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        out.push(format!("workspace:{key}"));
        if !doc.expanded(&key) {
            continue;
        }
        if let Some(sessions) = grouped.get(&key) {
            for session in sessions {
                out.push(format!("session:{key}:{}", session.id));
            }
        }
    }
    out
}

fn on_row_key<H: WorkspaceRegistryHost>(s: &mut H, ev: &KeyEvent, tx: &mut Tx, current: &str) -> bool {
    if ev.mods != Mods::NONE {
        return false;
    }
    let order = focus_order(s);
    let Some(position) = order.iter().position(|key| key == current) else {
        return false;
    };
    let next = match ev.key {
        Key::Home => Some(0),
        Key::End => Some(order.len().saturating_sub(1)),
        Key::Up => Some(position.saturating_sub(1)),
        Key::Down => Some((position + 1).min(order.len().saturating_sub(1))),
        _ => None,
    };
    let Some(index) = next else {
        return false;
    };
    let key = &order[index];
    let elem = row_elem_key(key);
    tx.scroll_into_view_in(scroll_key(&s.active_scope()), elem.clone());
    tx.focus(elem, true);
    true
}

fn on_workspace_drag<H: WorkspaceRegistryHost>(
    s: &mut H,
    scope: &ServerScope,
    generation: u64,
    key: &str,
    drag: &mut Drag,
    tx: &mut Tx,
) {
    if drag.phase == Phase::Down {
        let mods = tx.mods();
        if tx.button() != rune::PointerButton::Primary || mods.cmd || mods.shift || mods.alt {
            return;
        }
    }
    let effect = match drag.phase {
        Phase::Down => {
            let state = s.registry_mut();
            drag_step(&mut state.drag, DragEvent::Down { key })
        }
        Phase::Move => {
            let rows = workspace_drag_rows(s, scope);
            let state = s.registry_mut();
            drag_step(&mut state.drag, DragEvent::Move { dx: drag.dx, dy: drag.dy, rows: &rows })
        }
        Phase::Up => {
            let state = s.registry_mut();
            let effect = drag_step(&mut state.drag, DragEvent::Up { cancelled: drag.cancelled() });
            if let DragEffect::Reorder(keys) = &effect {
                let keys = keys.clone();
                let _ = reorder_for(s, scope, generation, &keys);
            }
            effect
        }
    };
    if !matches!(effect, DragEffect::None) {
        tx.instant();
    }
}

fn workspace_drag_rows<H: WorkspaceRegistryHost>(
    s: &H,
    scope: &ServerScope,
) -> Vec<(String, [f32; 2])> {
    let platform = s.host_platform();
    let Some(doc) = s.registry().get(scope) else {
        return Vec::new();
    };
    let rects = s.registry().rects.borrow();
    doc.visible()
        .into_iter()
        .map(|entry| {
            let key = directory_key(&entry.directory, platform);
            let slot = rects
                .get(&format!("dir:{key}"))
                .map(|rect| [rect[1], rect[3]])
                .unwrap_or([0.0, ROW_H]);
            (key, slot)
        })
        .collect()
}

fn display_fallback(directory: &str) -> String {
    let fallback = single_line_title(&default_title(directory), "").into_owned();
    if fallback.is_empty() {
        single_line_title(directory, "").into_owned()
    } else {
        fallback
    }
}

fn take_drag_press<H: WorkspaceRegistryHost>(s: &mut H, key: &str) -> bool {
    if !matches!(s.registry().drag, DragState::Dropped { .. }) {
        return false;
    }
    let state = s.registry_mut();
    matches!(drag_step(&mut state.drag, DragEvent::Press { key }), DragEffect::Swallow)
}
