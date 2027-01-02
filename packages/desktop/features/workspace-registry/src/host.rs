//! The single boundary between `opencode-feature-workspace-registry` and the desktop host.
//!
//! The feature owns the registry document, hydration state machine, row projection, status/time
//! mapping and views. The host adapter only projects existing App/official state into these
//! read-only DTOs and forwards actions to existing official primitives.

use opencode_kernel::{AppEnv, AppFeedback, AppOverlays};
use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_ui::popup::{Menu, PopupAnchor};
use rune::Tx;
use serde_json::Value;

use crate::availability::{ProbeBatch, ProbeCompletion};
use crate::path::HostPlatform;
use crate::state::State;
use crate::status::RegistryStatusCandidates;

pub const STORAGE_NAMESPACE: &str = "opencode.global.dat";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenTabKind {
    Draft,
    Session,
}

/// One open tab of the active server as the official tab surface holds it. `tab_id` is the
/// official navigation UID (`Tab::uid_str()`), not a raw session id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTabInfo {
    pub tab_id: String,
    pub server: ServerKey,
    pub directory: String,
    pub kind: OpenTabKind,
    pub title: String,
    pub active: bool,
}

/// Official status projected by the host from the App-layer navigation status source. The
/// feature only orders/renders this enum (STAT-01) and never re-derives official status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RegistryStatus {
    Failed,
    Approval,
    Input,
    Working,
    Unread,
    Idle,
}

impl RegistryStatus {
    pub fn priority(self) -> u8 {
        match self {
            Self::Failed => 6,
            Self::Approval => 5,
            Self::Input => 4,
            Self::Working => 3,
            Self::Unread => 2,
            Self::Idle => 1,
        }
    }
}

/// One session in the host's read-only projection. `activity` is the single official activity
/// timestamp used for ordering and relative time; ties break on `id`. The feature owns the UI-03
/// filter (`server`, `parent_id`, `archived`, exact normalized directory) and resolves status
/// priority from the read-only candidates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistrySession {
    pub id: String,
    /// Official navigation UID for this `(server, id)` (`Tab::uid` / `tabs::session_uid`),
    /// projected by the host so the feature never duplicates official UID derivation.
    pub uid: String,
    pub server: ServerKey,
    pub parent_id: Option<String>,
    pub archived: bool,
    pub directory: String,
    pub title: String,
    pub activity: i64,
    pub status: RegistryStatusCandidates,
}

pub type ContextMenuPick =
    Box<dyn FnOnce(&mut dyn WorkspaceRegistryHost, Option<&str>, &mut Tx) + 'static>;

/// Read-only intent baseline captured when a valid Add registers: identity and content hashes
/// only, never prompt or draft text and no whole-tab-list revision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AddOpenIntent {
    pub route_tag: u8,
    pub route_id: u64,
    pub tab_uid: u64,
    pub composer_text: u64,
    pub draft_dir: u64,
    pub draft_has_content: bool,
}

pub struct AddOpenFetchRequest {
    pub attempt: u64,
    pub server: ServerKey,
    pub scope: ServerScope,
    pub generation: u64,
    pub dir_key: String,
    pub query_directory: String,
}

pub struct AddOpenFetchCompletion {
    pub attempt: u64,
    pub scope: ServerScope,
    pub generation: u64,
    pub dir_key: String,
    pub rows: FetchedRows,
}

pub enum FetchedRows {
    Rows(Vec<RegistrySession>),
    Failed,
}

pub trait WorkspaceRegistryHost: AppEnv + AppFeedback + AppOverlays + 'static {
    fn registry(&self) -> &State;
    fn registry_mut(&mut self) -> &mut State;

    fn host_platform(&self) -> HostPlatform;
    fn active_scope(&self) -> ServerScope;
    fn active_server(&self) -> ServerKey;
    /// Whether the layout setting currently selects the custom Registry sidebar. When false the
    /// feature performs no storage reads or writes.
    fn registry_enabled(&self) -> bool;

    /// Read-only official cached server health for quick-new disable; never issues HTTP or polls.
    fn server_unavailable_for_draft(&self, _server: &ServerKey) -> bool { false }
    /// Dispatches owned probe work items to the adapter's bounded probe pool; never exposes Server types on this trait.
    fn run_probe_work(&self, _batch: ProbeBatch) {}
    /// Drains completed probe answers accumulated by the adapter probe pool.
    fn drain_probe_completions(&self) -> Vec<ProbeCompletion> { Vec::new() }
    /// Requests one bounded read-only session-list fetch for a registered Add attempt.
    fn request_add_open_fetch(&self, _request: AddOpenFetchRequest) {}
    /// Drains completed session-list fetch results accumulated by the adapter bridge.
    fn drain_add_open_fetches(&self) -> Vec<AddOpenFetchCompletion> { Vec::new() }
    /// Read-only intent baseline of the current route/tab/composer/draft facts.
    fn add_open_intent(&self) -> AddOpenIntent { AddOpenIntent::default() }

    fn storage_ready(&self) -> bool;
    fn storage_boot_readable(&self) -> bool {
        self.storage_ready()
    }
    fn storage_read_json(&self, namespace: &str, key: &str) -> Option<Value>;
    fn storage_write_json(&mut self, namespace: &str, key: &str, value: &Value);

    /// Opens the host's official local/remote folder picker for `server`, presenting `title`.
    /// Completion enqueues `(token, Option<absolute directory>)` in `State::picked`.
    fn pick_folder(&mut self, server: &ServerKey, title: String, token: u64, tx: &mut Tx);

    fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx) -> bool;
    fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx) -> bool;
    fn focus_composer(&mut self, _tx: &mut Tx) {}
    fn focus_open_tab(&mut self, tab_id: &str, tx: &mut Tx);
    fn open_tabs_snapshot(&self) -> Vec<OpenTabInfo>;

    /// Stamp of every host input that can change the session projection (sessions, status marks,
    /// unread/preferences generations, active server). The feature caches rows until it moves.
    fn session_stamp(&self, server: &ServerKey) -> u64;
    /// All loaded rows of `server` in the host's read-only projection, including children,
    /// archived sessions and sessions whose official project is closed. The feature owns the
    /// UI-03 filter (root, non-archived, active server, exact normalized directory), sorts by
    /// `activity` desc then `id`, and caps each directory at 50 rows.
    fn session_rows(&self, server: &ServerKey) -> Vec<RegistrySession>;

    fn open_context_menu(
        &mut self,
        menu: Menu,
        anchor: PopupAnchor,
        tx: &mut Tx,
        on_pick: ContextMenuPick,
    );

    /// Dismisses the open popup only when its tag is owned by this feature, so scope switches
    /// and leaving the custom sidebar never leave a stale Registry menu open.
    fn dismiss_registry_menu(&mut self, _tx: &mut Tx) -> bool {
        false
    }
}

/// Scope-isolated storage key for the registry document (REG-03).
pub fn storage_key(scope: &ServerScope) -> String {
    if scope.as_str() == ServerScope::LOCAL {
        return "workspace-registry.v1".to_owned();
    }
    let mut key = String::with_capacity(scope.as_str().len() + 1 + "workspace-registry.v1".len());
    key.push_str(scope.as_str());
    key.push(opencode_kit::servers::key::SCOPE_SEPARATOR);
    key.push_str("workspace-registry.v1");
    key
}
