//! STAT-01..STAT-04 status projection: read-only candidates resolved into one priority-ordered
//! primary status, plus the icon/token mapping for that single status marker.

use opencode_i18n::t;
use opencode_ui::palette::Pal;
use rune::{El, icon};
use rune_theme_opencode::icons as ic;

use crate::host::{RegistryStatus, WorkspaceRegistryHost};

/// Read-only candidate set projected by the host adapter from the official App-layer sources.
/// `Idle` is the absence of every candidate; the feature resolves strict priority
/// `failed > approval > input > working > unread > idle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RegistryStatusCandidates {
    pub failed: bool,
    pub approval: bool,
    pub input: bool,
    pub working: bool,
    pub unread: bool,
}

impl RegistryStatusCandidates {
    pub const fn new(
        failed: bool,
        approval: bool,
        input: bool,
        working: bool,
        unread: bool,
    ) -> Self {
        Self {
            failed,
            approval,
            input,
            working,
            unread,
        }
    }

    /// Shared pure mute-mask helper used by the adapter projection and Story observations.
    /// Muting only masks the failed and unread candidates; approval, input and working pass
    /// through unchanged. The official preference lookup lives outside this pure helper.
    pub const fn project(
        failed: bool,
        approval: bool,
        input: bool,
        working: bool,
        unread: bool,
        muted: bool,
    ) -> Self {
        Self {
            failed: failed && !muted,
            approval,
            input,
            working,
            unread: unread && !muted,
        }
    }

    /// Picks the highest-priority candidate (`failed > approval > input > working > unread`) or
    /// `Idle` when none are present.
    pub fn resolve(&self) -> RegistryStatus {
        let candidates = [
            (self.failed, RegistryStatus::Failed),
            (self.approval, RegistryStatus::Approval),
            (self.input, RegistryStatus::Input),
            (self.working, RegistryStatus::Working),
            (self.unread, RegistryStatus::Unread),
        ];
        let mut resolved = RegistryStatus::Idle;
        for (present, status) in candidates {
            if present && status.priority() > resolved.priority() {
                resolved = status;
            }
        }
        resolved
    }
}

/// Localized status label for the row's accessible name. `Idle` has no status label.
pub fn status_label(status: RegistryStatus) -> Option<String> {
    match status {
        RegistryStatus::Idle => None,
        RegistryStatus::Failed => Some(t!("rune.registry.status.failed").to_owned()),
        RegistryStatus::Approval => Some(t!("rune.registry.status.approval").to_owned()),
        RegistryStatus::Input => Some(t!("rune.registry.status.input").to_owned()),
        RegistryStatus::Working => Some(t!("rune.registry.status.working").to_owned()),
        RegistryStatus::Unread => Some(t!("rune.registry.status.unread").to_owned()),
    }
}

/// One primary status mark for `status` (all 14 pt, semantic tokens only, no accent/hex). The
/// working ring is static on reduced motion or settled software.
pub fn status_mark<H: WorkspaceRegistryHost>(s: &H, p: &Pal, status: RegistryStatus) -> Option<El> {
    match status {
        RegistryStatus::Idle => None,
        RegistryStatus::Failed => Some(icon(&ic::CIRCLE_X, 14.0).color(p.danger).a11y_hidden()),
        RegistryStatus::Approval => Some(
            icon(&ic::CIRCLE_EXCLAMATION, 14.0)
                .color(p.warning)
                .a11y_hidden(),
        ),
        RegistryStatus::Input => Some(icon(&ic::HELP, 14.0).color(p.warning).a11y_hidden()),
        RegistryStatus::Working => Some(if s.reduced_motion() || opencode_ui::style::settled_software() {
            opencode_ui::style::activity_ring_static(p, 14.0)
        } else {
            opencode_ui::style::activity_ring_sized(p, 14.0)
        }),
        RegistryStatus::Unread => Some(
            icon(&ic::CHECK_SMALL, 14.0)
                .color(p.success)
                .a11y_hidden(),
        ),
    }
}
