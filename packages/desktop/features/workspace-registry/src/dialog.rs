//! Rename and remove-confirmation dialogs (ACT-01/ACT-03), rendered as kernel overlays.

use opencode_i18n::t;
use opencode_ui::dialog::TITLE;
use opencode_ui::palette::{Elevate as _, Pal, kit};
use opencode_ui::widgets::{
    BODY, DialogSize, Fit, button, danger_surface, dialog_window, sized_modal,
};
use rune::{Cx, El, Tx, col, row, spacer, text};
use rune_kit::{ButtonVariant, TextInput};

use crate::host::WorkspaceRegistryHost;
use crate::state::DialogState;
use crate::{cancel_dialog, confirm_remove, submit_rename};

pub fn rename_view<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal, cx: &Cx<H>) -> Vec<El> {
    if !s.registry_enabled() {
        return Vec::new();
    }
    let Some(edit) = s.registry().rename_edit() else {
        return Vec::new();
    };
    let empty = edit.text.trim().is_empty();
    let k = kit(p);
    let title = t!("rune.registry.rename.title");
    let input = TextInput::new(edit)
        .large()
        .width(None)
        .label(title.to_owned())
        .selection_style(p.field_selection)
        .on_edit_opt(|s: &mut H| s.registry_mut().rename_edit_mut())
        .on_submit(|s: &mut H, tx: &mut Tx| submit_rename(s, tx))
        .build(&k)
        .key("registry-rename-input");
    let cancel_btn = button(t!("common.cancel"), ButtonVariant::Ghost)
        .on_press(|s: &mut H, tx: &mut Tx| {
            cancel_dialog(s, tx);
            tx.instant();
        })
        .build(&k)
        .key("registry-rename-cancel");
    let save_disabled = empty;
    let save_btn = opencode_ui::widgets::not_allowed(
        button(t!("common.save"), ButtonVariant::Contrast)
            .disabled(save_disabled)
            .on_press(|s: &mut H, tx: &mut Tx| {
                submit_rename(s, tx);
                tx.instant();
            })
            .build(&k)
            .key("registry-rename-save"),
        save_disabled,
    );
    let card = col()
        .key("registry-rename-dialog")
        .role("dialog")
        .label_static(title)
        .radius(6.0)
        .fill(p.layer1)
        .elevate(p.overlay)
        .clip_soft(0.0)
        .modal_tx(true, |s: &mut H, tx: &mut Tx| {
            cancel_dialog(s, tx);
            tx.instant();
        })
        .child(
            row()
                .key("registry-rename-header")
                .w_full()
                .padding(16.0)
                .child(text(title).font(TITLE).color(p.text)),
        )
        .child(
            col()
                .key("registry-rename-body")
                .w_full()
                .px(16.0)
                .child(input),
        )
        .child(
            row()
                .key("registry-rename-footer")
                .w_full()
                .padding(16.0)
                .gap(8.0)
                .child(spacer())
                .child(cancel_btn)
                .child(save_btn),
        );
    sized_modal(
        "registry-rename-dialog",
        p,
        DialogSize::Normal,
        Fit::Content,
        dialog_window(cx, s.zoom()),
        card,
    )
}

pub fn remove_view<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal, cx: &Cx<H>) -> Vec<El> {
    if !s.registry_enabled() {
        return Vec::new();
    }
    let DialogState::Remove { title, .. } = &s.registry().dialog else {
        return Vec::new();
    };
    let title = title.clone();
    let k = kit(p);
    let dialog_title = t!("rune.registry.remove.title");
    let description = t!("rune.registry.remove.description", title = title);
    let cancel_btn = button(t!("common.cancel"), ButtonVariant::Ghost)
        .on_press(|s: &mut H, tx: &mut Tx| {
            cancel_dialog(s, tx);
            tx.instant();
        })
        .build(&k)
        .key("registry-remove-cancel")
        .autofocus();
    let remove_btn = danger_surface(
        p,
        button(t!("rune.registry.menu.remove"), ButtonVariant::Danger)
            .on_press(|s: &mut H, tx: &mut Tx| {
                confirm_remove(s, tx);
                tx.instant();
            })
            .build(&k)
            .key("registry-remove-confirm"),
    );
    let card = col()
        .key("registry-remove-dialog")
        .role("alertdialog")
        .label_static(dialog_title)
        .described_by("registry-remove-desc")
        .radius(6.0)
        .fill(p.layer1)
        .elevate(p.overlay)
        .clip_soft(0.0)
        .modal_tx(true, |s: &mut H, tx: &mut Tx| {
            cancel_dialog(s, tx);
            tx.instant();
        })
        .child(
            col()
                .key("registry-remove-header")
                .w_full()
                .padding(16.0)
                .gap(4.0)
                .child(text(dialog_title).font(TITLE).color(p.text))
                .child(
                    text(description)
                        .key("registry-remove-desc")
                        .font(BODY)
                        .color(p.muted)
                        .wrap()
                        .w_full(),
                ),
        )
        .child(
            row()
                .key("registry-remove-footer")
                .w_full()
                .padding(16.0)
                .gap(8.0)
                .child(spacer())
                .child(cancel_btn)
                .child(remove_btn),
        );
    sized_modal(
        "registry-remove-dialog",
        p,
        DialogSize::Normal,
        Fit::Content,
        dialog_window(cx, s.zoom()),
        card,
    )
}

pub fn maintenance_card<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El {
    let scope = s
        .registry()
        .dialog
        .scope()
        .cloned()
        .unwrap_or_else(|| s.active_scope());
    let count = crate::maintenance::orphan_expanded_count(s, &scope);
    let k = kit(p);
    let title = t!("rune.registry.maintenance.title");
    let description = t!("rune.registry.maintenance.description");
    let count_text = opencode_i18n::plural!("rune.registry.maintenance.count", count);
    let cancel_btn = button(t!("common.cancel"), ButtonVariant::Ghost)
        .on_press(|s: &mut H, tx: &mut Tx| {
            cancel_dialog(s, tx);
            tx.instant();
        })
        .build(&k)
        .key("registry-maintain-cancel")
        .autofocus();
    let confirm_btn = opencode_ui::widgets::not_allowed(
        button(t!("rune.registry.maintenance.confirm"), ButtonVariant::Contrast)
            .disabled(count == 0)
            .on_press(|s: &mut H, tx: &mut Tx| {
                crate::maintenance::confirm_maintenance(s, tx);
                tx.instant();
            })
            .build(&k)
            .key("registry-maintain-confirm"),
        count == 0,
    );
    col()
        .key("registry-maintain-dialog")
        .role("dialog")
        .label_static(title)
        .described_by("registry-maintain-desc")
        .radius(6.0)
        .fill(p.layer1)
        .elevate(p.overlay)
        .clip_soft(0.0)
        .modal_tx(true, |s: &mut H, tx: &mut Tx| {
            cancel_dialog(s, tx);
            tx.instant();
        })
        .child(
            col()
                .key("registry-maintain-header")
                .w_full()
                .padding(16.0)
                .gap(4.0)
                .child(text(title).font(TITLE).color(p.text))
                .child(
                    text(description)
                        .key("registry-maintain-desc")
                        .font(BODY)
                        .color(p.muted)
                        .wrap()
                        .w_full(),
                ),
        )
        .child(
            col()
                .key("registry-maintain-body")
                .w_full()
                .px(16.0)
                .child(
                    text(count_text)
                        .key("registry-maintain-count")
                        .font(BODY)
                        .color(p.text)
                        .wrap()
                        .w_full(),
                ),
        )
        .child(
            row()
                .key("registry-maintain-footer")
                .w_full()
                .padding(16.0)
                .gap(8.0)
                .child(spacer())
                .child(cancel_btn)
                .child(confirm_btn),
        )
}

pub fn maintenance_view<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal, cx: &Cx<H>) -> Vec<El> {
    if !s.registry_enabled() {
        return Vec::new();
    }
    if !matches!(&s.registry().dialog, DialogState::MaintainExpanded { .. }) {
        return Vec::new();
    }
    sized_modal(
        "registry-maintain-dialog",
        p,
        DialogSize::Normal,
        Fit::Content,
        dialog_window(cx, s.zoom()),
        maintenance_card(s, p),
    )
}
