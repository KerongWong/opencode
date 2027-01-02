//! Custom sidebar workspace/session rows, keyboard navigation and drag reorder. The sidebar chrome
//! and top actions stay official; this module only replaces the list area below them with the
//! registered workspace tree (no flat open-tabs strip).

use std::rc::Rc;

use opencode_i18n::t;
use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_ui::focus::FocusExt;
use opencode_ui::palette::{Pal, kit};
use opencode_ui::style::single_line_title;
use opencode_ui::widgets::button;
use rune::{Drag, El, Key, KeyEvent, Mods, Phase, PointerPress, ScrollPos, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::ButtonVariant;
use rune_theme_opencode::icons as ic;

use crate::host::{OpenTabInfo, WorkspaceRegistryHost};
use crate::ScrollInput;
use crate::{add_folder, open_draft_for, open_workspace_menu, reorder_for, set_expanded_for};
use crate::model::WorkspaceRegistry;
use crate::path::{default_title, directory_key};
use crate::state::{DragEffect, DragEvent, DragState, drag_step};

const ROW_GAP: f32 = 3.0;
const ROW_H: f32 = 28.0;
pub(crate) const UI_SMALL: TextStyle = TextStyle::new(11.0, 440.0).lh(16.0);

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

pub(crate) fn session_elem_key(directory_key: &str, session_id: &str) -> String {
    format!("registry-row-session:{directory_key}:{session_id}")
}

pub(crate) fn more_elem_key(dir_key: &str) -> String { format!("registry-waterline-more:{dir_key}") }

pub(crate) fn more_logical_key(dir_key: &str) -> String { format!("waterline:{dir_key}") }

fn focus_elem_key(row_key: &str) -> String {
    match row_key.strip_prefix("waterline:") {
        Some(dir_key) => more_elem_key(dir_key),
        None => row_elem_key(row_key),
    }
}

pub fn sidebar<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El {
    let scope = s.active_scope();
    let server = s.active_server();
    let platform = s.host_platform();
    let generation = s.registry().scope_generation(&scope).unwrap_or(0);
    s.registry().push_scroll_input(scope.clone(), generation, ScrollInput::Rendered);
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
    let mut now: Option<i64> = None;

    let mut content = col().key("registry-list-content").w_full().gap(ROW_GAP).pb(10.0);
    if visible.is_empty() {
        content = content.child(empty_state::<H>(s, p));
    } else {
        let drag = &s.registry().drag;
        let total = visible.len();
        for (index, entry) in visible.iter().enumerate() {
            let key = directory_key(&entry.directory, platform);
            let reg = s.registry();
            let open = reg.row_open(&scope, &key);
            let unavailable = reg.is_unavailable(&scope, &key);
            let has_active = tabs.iter().any(|tab| {
                tab.active
                    && !tab.directory.is_empty()
                    && directory_key(&tab.directory, platform) == key
            }) || s.active_session_id().is_some_and(|id| {
                s.registry().session_dir_key(&scope, id).as_deref() == Some(key.as_str())
                    || s.registry()
                        .sessions_for(&scope, &key)
                        .iter()
                        .any(|session| session.id == id)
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
                open,
                unavailable,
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
            if open {
                let sessions = reg.rendered_sessions_for(&scope, &key);
                let total = reg.sessions_for(&scope, &key).len();
                let shown = sessions.len();
                let row_now = if sessions.is_empty() {
                    0
                } else {
                    match now {
                        Some(value) => value,
                        None => {
                            let value = s.now_minute_ms();
                            now = Some(value);
                            value
                        }
                    }
                };
                content = content.child(crate::row_view::session_rows::<H>(
                    s,
                    p,
                    &server,
                    &key,
                    &sessions,
                    &tabs,
                    row_now,
                ));
                if shown < total {
                    content = content.child(crate::waterline::show_more_row::<H>(p, &scope, generation, &key, total - shown));
                }
            }
        }
        content = content.child(add_folder_row::<H>(s, p));
    }

    content = content.child(maintenance_row::<H>(s, p, &scope, generation));

    let scroll_inbox = Rc::clone(&s.registry().scroll_inbox);
    let scroll_scope = scope.clone();
    let scroll_generation = generation;
    let viewport = col()
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .on_scroll_offset(move |at: ScrollPos| {
            let offset = f64::from(at.offset[1]);
            if !offset.is_finite() || offset < 0.0 {
                return;
            }
            let max = f64::from(at.max[1]);
            let source = at.source;
            if let Ok(mut q) = scroll_inbox.try_borrow_mut() {
                q.push((
                    scroll_scope.clone(),
                    scroll_generation,
                    ScrollInput::Observed { offset, max, source },
                ));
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

fn add_folder_row<H: WorkspaceRegistryHost + 'static>(_s: &H, p: &Pal) -> El {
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

#[allow(clippy::too_many_arguments)]
fn workspace_row<H: WorkspaceRegistryHost + 'static>(
    s: &H,
    p: &Pal,
    scope: &ServerScope,
    generation: u64,
    server: &ServerKey,
    key: &str,
    directory: &str,
    title: &str,
    open: bool, unavailable: bool,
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
    let row_is_active = active || open;
    let title_for_label = title_text.clone();
    let row_unavailable = unavailable;
    let quick_disabled = crate::availability::quick_new_disabled(s, scope, server, key);
    let reason = if row_unavailable {
        t!("rune.registry.unavailable")
    } else {
        t!("session.error.unreachable")
    };
    let header_label = if unavailable {
        t!("rune.registry.sessionStatus", title = title_for_label.clone(), status = t!("rune.registry.unavailable"))
    } else {
        title_for_label.clone()
    };
    let header_base = row()
        .key(elem_key)
        .role("button")
        .label(header_label)
        .expanded(open)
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
            if unavailable {
                return;
            }
            let _ = set_expanded_for(s, &press_scope, press_generation, &press_key, !open);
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
                .icon_rotation(if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 })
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
        );
    let header_mid = if unavailable {
        header_base
            .help(t!("rune.registry.unavailable.description"))
            .append_control_description(t!("rune.registry.unavailable.description"))
            .child(
                icon(&ic::CIRCLE_EXCLAMATION, 14.0)
                    .color(p.warning)
                    .a11y_hidden()
                    .shrink_by(0.0),
            )
            .child(
                text(t!("rune.registry.unavailable"))
                    .font(UI_SMALL)
                    .color(p.warning)
                    .shrink()
                    .min_w(0.0)
                    .truncate_fade()
                    .dir(rune::Direction::Auto),
            )
    } else {
        header_base
    };
    let quick_el = el()
        .key(format!("registry-new-draft-{key}"))
        .role("button")
        .label(t!("rune.registry.newDraftIn", title = title_for_label.clone()))
        .help(if quick_disabled {
            reason.to_owned()
        } else {
            t!("rune.registry.newDraftIn", title = title_for_label.clone())
        })
        .focusable(true)
        .press_on_return()
        .size(22.0, 22.0)
        .shrink_by(0.0)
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
        .child(icon(&ic::EDIT, 14.0).color(p.icon_faint).group_color(p.icon));
    let quick_el = if quick_disabled {
        quick_el.disabled(true).opacity(0.6).append_control_description(reason)
    } else {
        quick_el
    };
    let quick_el = opencode_ui::widgets::not_allowed(quick_el, quick_disabled);
    header_mid
        .child(quick_el)
        .child(
            el()
                .key(menu_elem_key)
                .role("button")
                .label(t!("rune.registry.workspaceActions", title = title_for_label))
                .help(t!("rune.registry.workspaceActions", title = title_for_label))
                .focusable(true)
                .press_on_return()
                .size(22.0, 22.0)
                .shrink_by(0.0)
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

fn focus_order<H: WorkspaceRegistryHost>(s: &H) -> Vec<String> {
    let scope = s.active_scope();
    let platform = s.host_platform();
    let mut out = Vec::new();
    let reg = s.registry();
    let Some(doc) = reg.get(&scope) else {
        return out;
    };
    let visible = doc.visible();
    for entry in visible {
        let key = directory_key(&entry.directory, platform);
        out.push(format!("workspace:{key}"));
        if !reg.row_open(&scope, &key) {
            continue;
        }
        let sessions = reg.rendered_sessions_for(&scope, &key);
        for session in sessions.iter() {
            out.push(format!("session:{key}:{}", session.id));
        }
        if sessions.len() < reg.sessions_for(&scope, &key).len() {
            out.push(more_logical_key(&key));
        }
    }
    out
}

pub(crate) fn on_row_key<H: WorkspaceRegistryHost>(s: &mut H, ev: &KeyEvent, tx: &mut Tx, current: &str) -> bool {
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
    let elem = focus_elem_key(key);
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

pub(crate) fn take_drag_press<H: WorkspaceRegistryHost>(s: &mut H, key: &str) -> bool {
    if !matches!(s.registry().drag, DragState::Dropped { .. }) {
        return false;
    }
    let state = s.registry_mut();
    matches!(drag_step(&mut state.drag, DragEvent::Press { key }), DragEffect::Swallow)
}

fn maintenance_row<H: WorkspaceRegistryHost + 'static>(
    s: &H,
    p: &Pal,
    scope: &ServerScope,
    generation: u64,
) -> El {
    let ready = crate::maintenance::maintenance_ready(s, scope);
    let count = if ready {
        crate::maintenance::orphan_expanded_count(s, scope)
    } else {
        0
    };
    let disabled = !ready || count == 0;
    let label = if ready && count > 0 {
        opencode_i18n::plural!("rune.registry.maintenance.actionCount", count).to_owned()
    } else {
        t!("rune.registry.maintenance.action").to_owned()
    };
    let reason = if !ready {
        t!("rune.registry.maintenance.loading").to_owned()
    } else if count == 0 {
        t!("rune.registry.maintenance.noOrphans").to_owned()
    } else {
        opencode_i18n::plural!("rune.registry.maintenance.count", count).to_owned()
    };
    let press_scope = scope.clone();
    let press_generation = generation;
    let mut row_el = row()
        .key("registry-maintain-expanded")
        .role("button")
        .label(label.clone())
        .help(reason.clone())
        .append_control_description(reason)
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(28.0)
        .shrink_by(0.0)
        .px(8.0)
        .gap(8.0)
        .center_y()
        .radius(6.0)
        .focus_inset(p)
        .hover(p.hover)
        .press(p.pressed)
        .on_press(move |s: &mut H, tx: &mut Tx| {
            if disabled {
                return;
            }
            if !crate::maintenance::maintenance_ready(s, &press_scope) {
                return;
            }
            if crate::maintenance::orphan_expanded_count(s, &press_scope) == 0 {
                return;
            }
            crate::maintenance::open_maintenance_dialog(
                s,
                &press_scope,
                press_generation,
                Some("registry-maintain-expanded".to_owned()),
                tx,
            );
            tx.instant();
        })
        .child(icon(&ic::RESET, 16.0).color(p.icon_muted).shrink_by(0.0))
        .child(
            text(label)
                .font(opencode_ui::style::UI)
                .color(p.muted)
                .group_color(p.text)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .dir(rune::Direction::Auto)
                .truncate_fade(),
        );
    if disabled {
        row_el = row_el.aria_disabled(true).opacity(0.6);
    }
    opencode_ui::widgets::not_allowed(row_el, disabled)
}
