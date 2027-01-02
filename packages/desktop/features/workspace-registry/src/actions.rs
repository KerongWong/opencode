//! Registry actions, folder picker completion, dialogs, workspace menu and spelling adoption.

use opencode_i18n::t;
use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_ui::popup::{Item, Menu, PopupAnchor};
use rune::Tx;

use crate::host::{STORAGE_NAMESPACE, WorkspaceRegistryHost, storage_key};
use crate::model::{RegisterResult, WorkspaceRegistry};
use crate::path::{HostPlatform, directory_key};
use crate::scroll::{ScrollEffect, ScrollEvent, scroll_step};
use crate::state::{DialogState, MenuState, PendingPickEntry, Phase, ScopeState};
use crate::{REGISTRY_MENU_TAG_PREFIX, REMOVE_OVERLAY_ID, RENAME_OVERLAY_ID};

pub fn register(host: &mut dyn WorkspaceRegistryHost, directory: &str) -> bool {
    let scope = host.active_scope();
    register_in(host, &scope, directory).changed
}

pub fn remove(host: &mut dyn WorkspaceRegistryHost, directory: &str) -> bool {
    let scope = host.active_scope();
    remove_in(host, &scope, directory)
}

pub fn rename(host: &mut dyn WorkspaceRegistryHost, directory: &str, title: &str) -> bool {
    let scope = host.active_scope();
    rename_in(host, &scope, directory, title)
}

pub fn reorder(host: &mut dyn WorkspaceRegistryHost, ordered: &[String]) -> bool {
    let scope = host.active_scope();
    reorder_in(host, &scope, ordered)
}

pub fn set_expanded(host: &mut dyn WorkspaceRegistryHost, key: &str, expanded: bool) -> bool {
    let scope = host.active_scope();
    set_expanded_in(host, &scope, key, expanded)
}

pub fn set_scroll_top(host: &mut dyn WorkspaceRegistryHost, value: f64) -> bool {
    if !host.registry_enabled() {
        return false;
    }
    let scope = host.active_scope();
    let changed = apply_change(host, &scope, |doc, _| doc.set_scroll_top(value));
    if changed && let Some(scope_state) = host.registry().scopes.get(&scope) {
        let saved = scope_state.phase.document().map_or(0.0, WorkspaceRegistry::scroll_top);
        let fx = {
            let mut m = scope_state.scroll.borrow_mut();
            scroll_step(&mut m, ScrollEvent::SetSaved { offset: saved })
        };
        if fx.iter().any(|e| matches!(e, ScrollEffect::CancelWake)) {
            host.registry().pending_scroll_wake_cancel.set(true);
        }
    }
    changed
}

/// Server spelling calibration (REG-02): adopt a server's spelling only when it normalizes to the
/// same directory key as an existing record.
pub fn adopt_directory(
    host: &mut dyn WorkspaceRegistryHost,
    directory: &str,
    server_directory: &str,
) -> bool {
    let scope = host.active_scope();
    apply_change(host, &scope, |doc, platform| {
        doc.adopt_directory(directory, server_directory, platform)
    })
}

fn ensure_scope_exists(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope) {
    if host.registry().scopes.contains_key(scope) {
        return;
    }
    // Never invent a default document over existing storage while hydration is pending: a
    // persistent scope waits for `hydrate_scope` to read its own document first.
    let phase = if host.persists() {
        Phase::Waiting
    } else {
        Phase::Ready(WorkspaceRegistry::default())
    };
    host.registry_mut()
        .scopes
        .insert(scope.clone(), ScopeState::new(phase));
}

pub(crate) fn bump_generation(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope) {
    if let Some(scope_state) = host.registry_mut().scopes.get_mut(scope) {
        scope_state.generation = scope_state.generation.wrapping_add(1).max(1);
        scope_state.spelling_checked.set(false);
        scope_state.spelling_stamp.set(None);
    }
}

fn register_in(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    directory: &str,
) -> RegisterResult {
    if !host.registry_enabled() {
        return RegisterResult::default();
    }
    let persists = host.persists();
    let platform = host.host_platform();
    let now = host.now_ms();
    ensure_scope_exists(host, scope);
    if persists && host.registry().get(scope).is_none() {
        reject_until_hydrated(host);
        return RegisterResult::default();
    }
    let (mut candidate, machine_saved) = {
        let state = host.registry();
        let Some(ss) = state.scopes.get(scope) else {
            return RegisterResult::default();
        };
        let saved = ss.scroll.borrow().saved;
        let Some(doc) = ss.phase.document() else {
            return RegisterResult::default();
        };
        (doc.clone(), saved)
    };
    candidate.set_scroll_top(machine_saved);
    let result = candidate.register(directory, platform, now);
    if !result.changed {
        return result;
    }
    if commit_candidate(host, scope, candidate) {
        crate::availability::request_added_row(host, scope, directory);
    }
    result
}

fn remove_in(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, directory: &str) -> bool {
    let now = host.now_ms();
    apply_change(host, scope, |doc, platform| doc.remove(directory, platform, now))
}

fn rename_in(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    directory: &str,
    title: &str,
) -> bool {
    apply_change(host, scope, |doc, platform| {
        doc.rename(directory, title, platform)
    })
}

fn reorder_in(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    ordered: &[String],
) -> bool {
    apply_change(host, scope, |doc, platform| {
        doc.apply_order(ordered, platform)
    })
}

fn set_expanded_in(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    key: &str,
    expanded: bool,
) -> bool {
    if host.registry().is_unavailable(scope, key) { return false; }
    let changed = apply_change(host, scope, |doc, _| doc.set_expanded(key, expanded));
    if changed {
        crate::sessions::expanded_changed(host, scope, key, expanded);
        if !expanded {
            let _ = crate::waterline::fold(host, scope, key);
        }
    }
    changed
}

fn reject_until_hydrated(host: &mut dyn WorkspaceRegistryHost) {
    host.toast_say(
        t!("rune.registry.notReady.title").to_owned(),
        t!("rune.registry.notReady.description").to_owned(),
    );
}

pub(crate) fn apply_change(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    change: impl FnOnce(&mut WorkspaceRegistry, HostPlatform) -> bool,
) -> bool {
    if !host.registry_enabled() {
        return false;
    }
    let persists = host.persists();
    let platform = host.host_platform();
    ensure_scope_exists(host, scope);
    if persists && host.registry().get(scope).is_none() {
        reject_until_hydrated(host);
        return false;
    }
    let (mut candidate, machine_saved) = {
        let state = host.registry();
        let Some(ss) = state.scopes.get(scope) else {
            return false;
        };
        let saved = ss.scroll.borrow().saved;
        let Some(doc) = ss.phase.document() else {
            return false;
        };
        (doc.clone(), saved)
    };
    candidate.set_scroll_top(machine_saved);
    let changed = change(&mut candidate, platform);
    if !changed {
        return false;
    }
    commit_candidate(host, scope, candidate)
}

fn commit_candidate(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    candidate: WorkspaceRegistry,
) -> bool {
    let persists = host.persists();
    if !host.registry_enabled() {
        return false;
    }
    let (commit_ok, write) = {
        let state = host.registry_mut();
        let Some(scope_state) = state.scopes.get_mut(scope) else {
            return false;
        };
        let prev = std::mem::replace(&mut scope_state.phase, Phase::Waiting);
        match prev {
            Phase::Booted(_) => {
                if persists {
                    scope_state.phase = Phase::BootedDirty(candidate);
                    (true, None)
                } else {
                    scope_state.phase = Phase::Booted(candidate);
                    (true, None)
                }
            }
            Phase::BootedDirty(_) => {
                scope_state.phase = Phase::BootedDirty(candidate);
                (true, None)
            }
            Phase::Ready(_) => {
                let value = if persists && scope_state.platform_mismatch_entries == 0 {
                    Some(candidate.to_json())
                } else {
                    None
                };
                scope_state.phase = Phase::Ready(candidate);
                (true, value)
            }
            Phase::Waiting => {
                scope_state.phase = Phase::Waiting;
                (false, None)
            }
        }
    };
    if commit_ok && let Some(value) = write {
        host.storage_write_json(STORAGE_NAMESPACE, &storage_key(scope), &value);
    }
    commit_ok
}

/// Registers (or restores) a picked folder and auto-expands it in a single storage write.
/// Existing visible records, invalid paths, and cancelled picks are complete no-ops.
pub(crate) fn add_folder_in(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    directory: &str,
) -> bool {
    let now = host.now_ms();
    let changed = apply_change(host, scope, |doc, platform| {
        let result = doc.register(directory, platform, now);
        if !result.changed {
            return false;
        }
        let key = result
            .entry
            .as_ref()
            .map(|entry| directory_key(&entry.directory, platform))
            .unwrap_or_else(|| directory_key(directory, platform));
        doc.set_expanded(&key, true);
        true
    });
    if changed {
        let key = directory_key(directory, host.host_platform());
        crate::sessions::expanded_changed(host, scope, &key, true);
        crate::availability::request_added_row(host, scope, directory);
    }
    changed
}

pub(crate) fn is_current(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64) -> bool {
    host.registry_enabled()
        && host.active_scope() == *scope
        && host.registry().scope_generation(scope).is_some_and(|current| current == generation)
}

pub(crate) fn sync_spelling(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, server: &ServerKey) -> bool {
    let platform = host.host_platform();
    let (entry_dirs, row_dirs, all_found) = {
        let Some(scope_state) = host.registry().scopes.get(scope) else {
            return false;
        };
        if scope_state.spelling_checked.get() {
            return false;
        }
        let Some(doc) = scope_state.phase.document() else {
            return false;
        };
        if doc.entries().is_empty() {
            scope_state.spelling_checked.set(true);
            return false;
        }
        let row_dirs = host.registry().loaded_directories(scope);
        if row_dirs.is_empty() {
            return false;
        }
        let rows_gen = host.registry().session_rows_generation(scope);
        let stamp = host
            .session_stamp(server)
            .wrapping_add(rows_gen.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        if scope_state.spelling_stamp.get() == Some(stamp) {
            return false;
        }
        scope_state.spelling_stamp.set(Some(stamp));
        let entry_dirs: Vec<String> = doc.entries().iter().map(|entry| entry.directory.clone()).collect();
        let all_found = entry_dirs.iter().all(|directory| {
            let key = directory_key(directory, platform);
            row_dirs
                .iter()
                .any(|row_dir| directory_key(row_dir, platform) == key)
        });
        (entry_dirs, row_dirs, all_found)
    };
    let changed = apply_change(host, scope, |doc, platform| {
        let mut changed = false;
        for directory in &entry_dirs {
            let key = directory_key(directory, platform);
            if let Some(row_dir) = row_dirs
                .iter()
                .find(|row_dir| directory_key(row_dir, platform) == key)
                && doc.adopt_directory(directory, row_dir, platform)
            {
                changed = true;
            }
        }
        changed
    });
    if all_found && let Some(scope_state) = host.registry().scopes.get(scope) {
        scope_state.spelling_checked.set(true);
    }
    changed
}

/// Schedules the official folder picker; its completion registers/restores the directory and
/// auto-expands it once. Stale results from another scope/generation are discarded.
pub fn add_folder(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
    if !host.registry_enabled() {
        return;
    }
    let scope = host.active_scope();
    ensure_scope_exists(host, &scope);
    if host.persists() && host.registry().get(&scope).is_none() {
        reject_until_hydrated(host);
        return;
    }
    let generation = host.registry().scope_generation(&scope).unwrap_or(0);
    let token = {
        let state = host.registry_mut();
        state.next_token = state.next_token.wrapping_add(1).max(1);
        state.next_token
    };
    let server = host.active_server();
    let callback_server = server.clone();
    let callback_scope = scope.clone();
    let callback_generation = generation;
    host.registry_mut().pending_picks.push(PendingPickEntry {
        token,
        scope: scope.clone(),
        generation,
        done: Box::new(move |host, directory, now, tx| {
            let Some(directory) = directory else {
                return;
            };
            if host.active_scope() != callback_scope
                || !host.registry_enabled()
                || host.registry().scope_generation(&callback_scope) != Some(callback_generation)
            {
                return;
            }
            crate::add_open::apply_picked_directory(host, &callback_scope, callback_generation, &callback_server, &directory, now, tx);
        }),
    });
    let title = t!("rune.registry.addFolder.pickerTitle").to_owned();
    host.pick_folder(&server, title, token, tx);
}

/// Removes a workspace in the captured scope if it is still the current generation.
pub fn remove_for(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    directory: &str,
) -> bool {
    if !is_current(host, scope, generation) {
        return false;
    }
    remove_in(host, scope, directory)
}

pub fn rename_for(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    directory: &str,
    title: &str,
) -> bool {
    if !is_current(host, scope, generation) {
        return false;
    }
    rename_in(host, scope, directory, title)
}

pub fn set_expanded_for(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    key: &str,
    expanded: bool,
) -> bool {
    if !is_current(host, scope, generation) {
        return false;
    }
    set_expanded_in(host, scope, key, expanded)
}

pub fn reorder_for(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    ordered: &[String],
) -> bool {
    if !is_current(host, scope, generation) {
        return false;
    }
    reorder_in(host, scope, ordered)
}

pub fn open_rename_dialog(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    directory: &str,
    title: &str,
    return_focus: Option<String>,
    _tx: &mut Tx,
) {
    if !is_current(host, scope, generation) {
        return;
    }
    let mut editor = rune::TextEdit::new(title);
    editor.anchor = 0;
    editor.focus = editor.text.len();
    editor.focused = true;
    host.registry_mut().dialog = DialogState::Rename {
        scope: scope.clone(),
        generation,
        directory: directory.to_owned(),
        original: title.to_owned(),
        editor: Box::new(editor),
        return_focus,
    };
    // No overlay-stack focus restore: `cancel_dialog` validates scope and generation before
    // restoring `DialogState::return_focus`, including when Escape dismisses the overlay.
    host.on_overlay_opened(RENAME_OVERLAY_ID, None);
}

pub fn open_remove_dialog(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    directory: &str,
    title: &str,
    return_focus: Option<String>,
    _tx: &mut Tx,
) {
    if !is_current(host, scope, generation) {
        return;
    }
    host.registry_mut().dialog = DialogState::Remove {
        scope: scope.clone(),
        generation,
        directory: directory.to_owned(),
        title: title.to_owned(),
        return_focus,
    };
    // No overlay-stack focus restore: `cancel_dialog` validates scope and generation before
    // restoring `DialogState::return_focus`, including when Escape dismisses the overlay.
    host.on_overlay_opened(REMOVE_OVERLAY_ID, None);
}

fn clear_dialog_state(host: &mut dyn WorkspaceRegistryHost) {
    let state = host.registry_mut();
    if let Some(edit) = state.rename_edit_mut() {
        edit.focused = false;
    }
    state.dialog = DialogState::Closed;
}

/// Closes the dialog overlay and clears uncommitted dialog state without restoring focus to any
/// key. Used for stale/scope-invalid closes and for mode-off cleanup where old-scope targets must
/// never be focused.
pub(crate) fn close_dialog_without_focus(host: &mut dyn WorkspaceRegistryHost) {
    let Some(overlay_id) = host.registry().dialog.overlay_id() else {
        return;
    };
    clear_dialog_state(host);
    host.on_overlay_closed(overlay_id);
}

pub fn cancel_dialog(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
    let dialog = host.registry().dialog.clone();
    let Some(overlay_id) = dialog.overlay_id() else {
        return;
    };
    let target = match (dialog.scope(), dialog.generation()) {
        (Some(scope), Some(generation)) if is_current(host, scope, generation) => {
            dialog.return_focus()
        }
        _ => None,
    };
    clear_dialog_state(host);
    host.on_overlay_closed(overlay_id);
    if let Some(target) = target
        && tx.focused() != Some(target.as_str())
    {
        tx.return_focus(target, tx.focus_visible());
    }
}

pub fn submit_rename(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
    let Some(draft) = host.registry().rename_edit().map(|edit| edit.text.clone()) else {
        return;
    };
    let DialogState::Rename {
        scope,
        generation,
        directory,
        original,
        ..
    } = host.registry().dialog.clone()
    else {
        return;
    };
    let title = draft.trim();
    if title.is_empty() {
        return;
    }
    if !is_current(host, &scope, generation) {
        close_dialog_without_focus(host);
        return;
    }
    if title == original {
        cancel_dialog(host, tx);
        return;
    }
    cancel_dialog(host, tx);
    let _ = rename_in(host, &scope, &directory, title);
}

pub fn confirm_remove(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
    let DialogState::Remove {
        scope,
        generation,
        directory,
        return_focus,
        ..
    } = host.registry().dialog.clone()
    else {
        return;
    };
    if !is_current(host, &scope, generation) {
        close_dialog_without_focus(host);
        return;
    }
    let platform = host.host_platform();
    let fallback_index = host
        .registry()
        .get(&scope)
        .map(|doc| {
            let key = directory_key(&directory, platform);
            doc.visible()
                .iter()
                .position(|entry| directory_key(&entry.directory, platform) == key)
                .unwrap_or(0)
        })
        .unwrap_or(0);
    close_dialog_without_focus(host);
    let removed = remove_in(host, &scope, &directory);
    let target = if !removed {
        return_focus
    } else if let Some(doc) = host.registry().get(&scope) {
        let visible = doc.visible();
        if let Some(entry) = visible.get(fallback_index).or_else(|| visible.last()) {
            Some(crate::view::workspace_header_key(&directory_key(
                &entry.directory,
                platform,
            )))
        } else {
            Some("registry-add-folder-empty".to_owned())
        }
    } else {
        None
    };
    if let Some(target) = target
        && tx.focused() != Some(target.as_str())
    {
        tx.return_focus(target, tx.focus_visible());
    }
}

pub fn open_draft_for(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    server: &ServerKey,
    directory: &str,
    tx: &mut Tx,
) {
    if !is_current(host, scope, generation) {
        return;
    }
    let key = directory_key(directory, host.host_platform());
    if crate::availability::quick_new_disabled(host, scope, server, &key) {
        return;
    }
    host.open_draft_in(server, directory, tx);
}

#[allow(clippy::too_many_arguments)]
pub fn open_workspace_menu(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    directory: &str,
    title: &str,
    anchor: PopupAnchor,
    return_focus: String,
    tx: &mut Tx,
) {
    if !is_current(host, scope, generation) {
        return;
    }
    let token = {
        let state = host.registry_mut();
        state.next_token = state.next_token.wrapping_add(1).max(1);
        state.next_token
    };
    let menu = Menu::new(title.to_owned())
        .tag(format!(
            "{}:{}:{}:{}",
            REGISTRY_MENU_TAG_PREFIX,
            scope.as_str(),
            generation,
            token
        ))
        .min_width(160.0)
        .item(Item::new("rename", t!("rune.registry.menu.rename")).weak_icon(&rune_theme_opencode::icons::EDIT))
        .item(
            Item::new("remove", t!("rune.registry.menu.remove"))
                .weak_icon(&rune_theme_opencode::icons::OUTLINE_TRASH)
                .danger(true),
        );
    let scope = scope.clone();
    let directory = directory.to_owned();
    let title = title.to_owned();
    host.registry_mut().menu = MenuState::Owned {
        scope: scope.clone(),
        generation,
        token,
    };
    host.open_context_menu(
        menu,
        anchor,
        tx,
        Box::new(move |host, picked, tx| {
            clear_menu_owner(host, &scope, generation, token);
            if !is_current(host, &scope, generation) {
                return;
            }
            match picked {
                Some("rename") => {
                    open_rename_dialog(
                        host,
                        &scope,
                        generation,
                        &directory,
                        &title,
                        Some(return_focus.clone()),
                        tx,
                    )
                }
                Some("remove") => {
                    open_remove_dialog(
                        host,
                        &scope,
                        generation,
                        &directory,
                        &title,
                        Some(return_focus.clone()),
                        tx,
                    )
                }
                _ => {}
            }
        }),
    );
}

fn clear_menu_owner(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    token: u64,
) {
    let owned = matches!(
        &host.registry().menu,
        MenuState::Owned {
            scope: owned_scope,
            generation: owned_generation,
            token: owned_token,
        } if owned_scope == scope && *owned_generation == generation && *owned_token == token
    );
    if owned {
        host.registry_mut().menu = MenuState::Closed;
    }
}
