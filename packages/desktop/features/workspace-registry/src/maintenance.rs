//! Independent orphan `expanded` key maintenance (DC-10 / DC-20 / DC-21).
//!
//! Cleanup runs only through the dedicated `Phase::Ready` single-write gate here and never
//! reuses the ordinary change path or touches ordinary remove semantics.

use std::collections::BTreeSet;

use opencode_kit::servers::ServerScope;
use rune::Tx;

use crate::MAINTAIN_OVERLAY_ID;
use crate::actions::{close_dialog_without_focus, is_current};
use crate::host::{STORAGE_NAMESPACE, WorkspaceRegistryHost, storage_key};
use crate::model::WorkspaceRegistry;
use crate::path::{HostPlatform, directory_key};
use crate::state::{DialogState, Phase};

/// Definition A protection set: pre-`registrable` raw keys union the live document record keys.
fn protected_keys(
    raw: &BTreeSet<String>,
    doc: &WorkspaceRegistry,
    platform: HostPlatform,
) -> BTreeSet<String> {
    let mut keys = raw.clone();
    keys.extend(
        doc.entries()
            .iter()
            .map(|entry| directory_key(&entry.directory, platform))
            .filter(|key| !key.is_empty()),
    );
    keys
}

/// Read-only: registry mode is on and `scope` currently holds a `Phase::Ready` document.
pub fn maintenance_ready(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> bool {
    host.registry_enabled()
        && host
            .registry()
            .scopes
            .get(scope)
            .is_some_and(|state| matches!(&state.phase, Phase::Ready(_)))
}

/// Read-only orphan count for `scope`; 0 when disabled or no document exists.
pub fn orphan_expanded_count(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> usize {
    if !host.registry_enabled() {
        return 0;
    }
    let reg = host.registry();
    let Some(state) = reg.scopes.get(scope) else {
        return 0;
    };
    let Some(doc) = state.phase.document() else {
        return 0;
    };
    let protected = protected_keys(&state.raw_protected, doc, host.host_platform());
    doc.orphan_expanded_count(&protected)
}

/// Read-only public wrapper for the `scope` generation used by the dialog and view.
pub fn maintenance_generation(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> u64 {
    host.registry().scope_generation(scope).unwrap_or(0)
}

/// Single cleanup write gate: removes orphan `expanded` keys only from the captured `scope`,
/// writing storage once only when something was removed and the host persists.
pub fn clean_orphan_expanded(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
) -> usize {
    if !is_current(host, scope, generation) {
        return 0;
    }
    let platform = host.host_platform();
    let persists = host.persists();
    let count = {
        let reg = host.registry();
        let Some(state) = reg.scopes.get(scope) else {
            return 0;
        };
        let Phase::Ready(doc) = &state.phase else {
            return 0;
        };
        let protected = protected_keys(&state.raw_protected, doc, platform);
        doc.orphan_expanded_count(&protected)
    };
    if count == 0 {
        return 0;
    }
    let (removed, write) = {
        let state = host.registry_mut();
        let Some(scope_state) = state.scopes.get_mut(scope) else {
            return 0;
        };
        if !matches!(&scope_state.phase, Phase::Ready(_)) {
            return 0;
        }
        let blocked = scope_state.platform_mismatch_entries > 0;
        let raw = scope_state.raw_protected.clone();
        let Some(doc) = scope_state.phase.document_mut() else {
            return 0;
        };
        let protected = protected_keys(&raw, doc, platform);
        let removed = doc.remove_orphan_expanded_keys(&protected);
        let write = if removed > 0 && persists && !blocked {
            Some((storage_key(scope), doc.to_json()))
        } else {
            None
        };
        (removed, write)
    };
    if let Some((key, value)) = write {
        host.storage_write_json(STORAGE_NAMESPACE, &key, &value);
    }
    removed
}

/// Opens the confirmation dialog only when the captured scope is current, ready and has orphans.
pub fn open_maintenance_dialog(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    return_focus: Option<String>,
    _tx: &mut Tx,
) {
    if !is_current(host, scope, generation) {
        return;
    }
    if !maintenance_ready(host, scope) {
        return;
    }
    if orphan_expanded_count(host, scope) == 0 {
        return;
    }
    host.registry_mut().dialog = DialogState::MaintainExpanded {
        scope: scope.clone(),
        generation,
        return_focus,
    };
    // No overlay-stack focus restore: `cancel_dialog` validates scope and generation before
    // restoring `DialogState::return_focus`, including when Escape dismisses the overlay.
    host.on_overlay_opened(MAINTAIN_OVERLAY_ID, None);
}

/// Confirms the maintenance dialog: closes it, runs the single cleanup write, then focuses a
/// surviving visible workspace header (or the empty-state add button / trigger entry).
pub fn confirm_maintenance(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
    let DialogState::MaintainExpanded {
        scope,
        generation,
        return_focus,
    } = host.registry().dialog.clone()
    else {
        return;
    };
    if !is_current(host, &scope, generation) {
        close_dialog_without_focus(host);
        return;
    }
    close_dialog_without_focus(host);
    let _ = clean_orphan_expanded(host, &scope, generation);
    let platform = host.host_platform();
    let target = if is_current(host, &scope, generation) {
        match host.registry().get(&scope) {
            Some(doc) => doc
                .visible()
                .first()
                .map(|entry| {
                    crate::view::workspace_header_key(&directory_key(&entry.directory, platform))
                })
                .or_else(|| Some("registry-add-folder-empty".to_owned())),
            None => return_focus,
        }
    } else {
        return_focus
    };
    if let Some(target) = target
        && tx.focused() != Some(target.as_str())
    {
        tx.return_focus(target, tx.focus_visible());
    }
}
