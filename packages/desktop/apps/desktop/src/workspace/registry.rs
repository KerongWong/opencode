//! Desktop host adapter for `opencode-feature-workspace-registry`.
//!
//! This file only wires App/official primitives into the feature's host boundary: the per-scope
//! storage port, the official folder picker, open-session/draft flows, open-tab snapshots, the
//! official navigation status projection, popup menus, and dialog overlays. All registry rules and
//! UI live in the feature crate.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use opencode_feature_workspace_registry::dialog::{remove_view, rename_view};
use opencode_feature_workspace_registry::{
    ContextMenuPick, HostPlatform, OpenTabInfo, OpenTabKind, RegistrySession, RegistryStatus,
    REMOVE_OVERLAY_ID, RENAME_OVERLAY_ID, State as RegistryState, WorkspaceRegistryHost,
};
use opencode_kernel::{Feature, KernelBuilder, OverlayRegistration, Slot};
use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_ui::palette::Pal;
use opencode_ui::popup::{Menu, PopupAnchor};
use rune::{El, Tracked, Tx};
use serde_json::Value;

use crate::App;

pub(crate) static WORKSPACE_REGISTRY: Slot<RegistryState> = Slot::new();

impl App {
    /// Phase 2 limitation: the host platform is the compile target (`HostPlatform::current()`)
    /// because no active-server platform source exists in this codebase. Remote servers on another
    /// OS may normalize/reject paths differently; wiring an active-server platform is a Phase 4
    /// follow-up.
    pub(crate) fn host_platform(&self) -> HostPlatform {
        HostPlatform::current()
    }

    pub(crate) fn active_server_scope(&self) -> ServerScope {
        crate::servers::runtime::active(self).scope()
    }
}

pub(crate) fn registry_mode(s: &App) -> bool {
    s.settings.new_navigation.mode == crate::settings::new_navigation::NavMode::Registry
}

/// Syncs the registry hydration/persist gate after a settings/layout change or from startup.
pub(crate) fn sync(s: &mut App) {
    let _ = opencode_feature_workspace_registry::prepare(s);
}

pub(crate) fn view(s: &App, p: &Pal) -> El {
    opencode_feature_workspace_registry::view::sidebar(s, p)
}

pub(crate) fn nav_order(s: &App) -> Vec<String> {
    opencode_feature_workspace_registry::nav_order(s)
}

pub(crate) fn unread_uids(s: &App) -> std::collections::HashSet<String> {
    opencode_feature_workspace_registry::unread_uids(s)
}

pub(crate) fn reveal(s: &App, uid: &str, tx: &mut Tx) -> bool {
    opencode_feature_workspace_registry::reveal_uid(s, uid, tx)
}

/// Compact reactive stamp for the Registry sidebar region: registry state, open tabs/route,
/// active server, session projection, minute clock and draft titles. Streaming-only changes that
/// do not alter these inputs keep the region cached.
pub(crate) fn stamp(s: &App) -> u64 {
    let _ = s.kernel.slots.get(&WORKSPACE_REGISTRY);
    let _ = s.kernel.slots.get(&crate::tabs::pins::PINS);
    let _ = s.kernel.slots.get(&crate::tabs::sections::SECTIONS);
    let _ = &*s.tabs;
    let _ = &*s.route;
    let _ = &*s.settings;
    let _ = &*s.source;
    let server = crate::servers::runtime::active(s);
    let scope = s.active_server_scope();
    let mut h = DefaultHasher::new();
    (
        s.kernel.slots.cell_id(&WORKSPACE_REGISTRY),
        s.kernel.slots.version(&WORKSPACE_REGISTRY),
        s.nav_surface() as u8,
        server.as_str(),
        Tracked::version(&s.tabs),
        Tracked::version(&s.route),
        Tracked::version(&s.settings),
        Tracked::version(&s.source),
        s.now_minute_ms(),
        crate::shell::navigation::drafts::drafts_restore_stamp(s),
        // Registry scroller gutter is measured after layout, outside Tracked state; a scrollbar
        // appearing or disappearing must rebuild the sidebar region like the official gutters.
        opencode_ui::scroller::gutter(&opencode_feature_workspace_registry::view::scroll_key(&scope)) > 0.0,
    )
        .hash(&mut h);
    (
        s.kernel.slots.version(&crate::tabs::pins::PINS),
        s.kernel.slots.version(&crate::tabs::sections::SECTIONS),
        crate::servers::version(),
        crate::servers::runtime::version(),
        crate::projects::home::store_version(),
        crate::plugin_host::services::session::owners::version(s),
    )
        .hash(&mut h);
    session_stamp(s, server).hash(&mut h);
    h.finish()
}

fn session_stamp(s: &App, server: &ServerKey) -> u64 {
    // These reads also subscribe the view region to the official session/status sources.
    let _ = &*s.source;
    let _ = &*s.sessions;
    let _ = &*s.projects;
    let _ = &*s.running;
    let _ = &*s.requests;
    let _ = &*s.pending;
    let _ = &*s.inboxes;
    let _ = &*s.recent_page;
    let _ = &*s.queue.starts;
    let _ = &*s.unsent;
    let _ = &*s.project_state.closed;
    let _ = &*s.sidebar_inbox.state_tracked();
    let _ = &*s.sidebar_inbox.branches;
    let checkout = s.checkout.tracked();
    let _ = &**checkout;
    let _ = s.kernel.slots.get(&crate::subagents::WORKING_JOBS);
    let _ = s.kernel.slots.get(&crate::session_menu::MENUS);
    let _ = s.kernel.slots.get(&crate::session_viewed::VIEWING);
    let _ = s.kernel.slots.get(&crate::permission::PERMISSION_SENT);
    let mut h = DefaultHasher::new();
    (
        server.as_str(),
        Tracked::id(&s.source),
        Tracked::version(&s.source),
        Tracked::id(&s.sessions),
        Tracked::version(&s.sessions),
        Tracked::id(&s.projects),
        Tracked::version(&s.projects),
        Tracked::version(&s.running),
        Tracked::version(&s.requests),
        Tracked::version(&s.pending),
    )
        .hash(&mut h);
    (
        Tracked::version(&s.inboxes),
        Tracked::version(&s.recent_page),
        Tracked::version(&s.queue.starts),
        Tracked::version(&s.unsent),
        Tracked::version(&s.project_state.closed),
        Tracked::version(s.sidebar_inbox.state_tracked()),
        s.kernel.slots.cell_id(&crate::subagents::WORKING_JOBS),
        s.kernel.slots.version(&crate::subagents::WORKING_JOBS),
        s.kernel.slots.cell_id(&crate::session_menu::MENUS),
        s.kernel.slots.version(&crate::session_menu::MENUS),
    )
        .hash(&mut h);
    (
        s.kernel.slots.version(&crate::session_viewed::VIEWING),
        s.kernel.slots.version(&crate::permission::PERMISSION_SENT),
        Tracked::version(&s.settings),
        Tracked::version(&s.tabs),
        Tracked::version(&s.route),
        Tracked::version(s.checkout.tracked()),
        Tracked::version(&s.sidebar_inbox.branches),
        crate::servers::version(),
        crate::servers::runtime::version(),
        crate::projects::home::store_version(),
    )
        .hash(&mut h);
    (
        crate::plugin_host::services::session::owners::version(s),
        crate::shell::view::sidebar::list_stamp::stamp(s),
    )
        .hash(&mut h);
    opencode_feature_session_menu_generation().hash(&mut h);
    h.finish()
}

fn opencode_feature_session_menu_generation() -> (u64, u64) {
    (
        opencode_feature_session_menu::unread::current_generation(),
        opencode_feature_session_menu::preferences::current_generation(),
    )
}

impl WorkspaceRegistryHost for App {
    fn registry(&self) -> &RegistryState {
        self.kernel.slots.get(&WORKSPACE_REGISTRY)
    }

    fn registry_mut(&mut self) -> &mut RegistryState {
        self.kernel.slots.get_mut(&WORKSPACE_REGISTRY)
    }

    fn host_platform(&self) -> HostPlatform {
        App::host_platform(self)
    }

    fn active_scope(&self) -> ServerScope {
        App::active_server_scope(self)
    }

    fn active_server(&self) -> ServerKey {
        crate::servers::runtime::active(self).clone()
    }

    fn registry_enabled(&self) -> bool {
        registry_mode(self)
    }

    fn storage_ready(&self) -> bool {
        crate::storage::is_ready()
    }

    fn storage_boot_readable(&self) -> bool {
        crate::storage::is_ready() || crate::storage::boot_packet().is_some()
    }

    fn storage_read_json(&self, namespace: &str, key: &str) -> Option<Value> {
        crate::storage::json(namespace, key)
    }

    fn storage_write_json(&mut self, namespace: &str, key: &str, value: &Value) {
        crate::storage::set_json(namespace, key, value);
    }

    fn pick_folder(&mut self, server: &ServerKey, title: String, token: u64, tx: &mut Tx) {
        let queue = self.kernel.slots.untracked(&WORKSPACE_REGISTRY).picked_queue();
        let picked = Rc::clone(&queue);
        let on_pick = Rc::new(move |_host: &mut dyn crate::projects::ProjectsHost, dir: String, _tx: &mut Tx| {
            picked.borrow_mut().push((token, Some(dir)));
        });
        let cancelled = Rc::clone(&queue);
        let on_cancel = Rc::new(move |_host: &mut dyn crate::projects::ProjectsHost, _tx: &mut Tx| {
            cancelled.borrow_mut().push((token, None));
        });
        crate::projects::remote_picker::pick_settling(
            self,
            server,
            title,
            tx,
            on_pick,
            Some(on_cancel),
        );
    }

    fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx) {
        <Self as crate::projects::ProjectsHost>::open_draft_in(self, server, directory, tx);
    }

    fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx) {
        // Phase 4 follow-up: delegate to official `ProjectsHost::open_session` once its
        // `clear_home_search` handling is confirmed equivalent; for now keep the official
        // `with_server` + `clear_home_search` + `open` flow.
        crate::servers::runtime::with_server(self, server, |s| {
            s.clear_home_search(false, tx);
            s.open(session_id, tx);
        });
    }

    fn focus_open_tab(&mut self, tab_id: &str, tx: &mut Tx) {
        App::select_tab(self, tab_id, tx);
    }

    fn open_tabs_snapshot(&self) -> Vec<OpenTabInfo> {
        let here = crate::servers::runtime::active(self).clone();
        let active_uid = self.current_tab_str().map(str::to_owned);
        let mut seen = rustc_hash::FxHashSet::default();
        let mut out = Vec::new();
        let mut consider = |tab: &crate::tabs::Tab| {
            if let Some(info) = open_tab_info(self, tab, &here, active_uid.as_deref())
                && seen.insert(info.tab_id.clone())
            {
                out.push(info);
            }
        };
        // All open tabs of the active server in official tab order: every pinned session
        // (including collapsed groups), then every unpinned tab in section-canonical order
        // (including folded sections), then any remaining tab as a safety net.
        let mut pinned = Vec::new();
        for item in &crate::tabs::pins::state(self).doc.items {
            match item {
                crate::tabs::pins::PinItem::Session(r) => {
                    if r.server == here {
                        pinned.push((r.server.clone(), r.session_id.clone()));
                    }
                }
                crate::tabs::pins::PinItem::Group(g) => {
                    for r in &g.sessions {
                        if r.server == here {
                            pinned.push((r.server.clone(), r.session_id.clone()));
                        }
                    }
                }
            }
        }
        for (server, id) in pinned {
            if let Some(tab) = self
                .tabs
                .iter()
                .find(|tab| !tab.is_draft() && tab.server == server && tab.id == id)
            {
                consider(tab);
            }
        }
        for uid in crate::tabs::sections::listed_uids(self) {
            if let Some(tab) = self.tabs.iter().find(|tab| tab.uid_str() == uid.as_str()) {
                consider(tab);
            }
        }
        for tab in self.tabs.iter() {
            consider(tab);
        }
        out
    }

    fn session_stamp(&self, server: &ServerKey) -> u64 {
        session_stamp(self, server)
    }

    fn session_rows(&self, server: &ServerKey) -> Vec<RegistrySession> {
        let active = crate::servers::runtime::active(self);
        if active != server {
            return Vec::new();
        }
        // Official read-only status projection (P2): collect_input derives every status from
        // the same source/view_model rules as the official Sessions list and tabs.
        // Accepted Phase 2 projection boundary: root (`parent_id.is_none()`), non-archived rows
        // from the active server only. Moving this filtering rule into the feature is a Phase 4
        // session-projection follow-up; the adapter adds no new business rules in Phase 2.
        let input = crate::shell::navigation::cached_or_collect_input(self);
        input
            .sessions
            .iter()
            .filter(|row| row.server == *server && row.parent_id.is_none() && !row.archived)
            .map(|row| RegistrySession {
                id: row.id.to_string(),
                uid: row.uid.to_string(),
                directory: row.directory.to_string(),
                title: row.title.to_string(),
                activity: row.activity,
                status: registry_status(row.status),
            })
            .collect()
    }

    fn open_context_menu(
        &mut self,
        menu: Menu,
        anchor: PopupAnchor,
        tx: &mut Tx,
        on_pick: ContextMenuPick,
    ) {
        crate::popup::open(self, menu, anchor, tx, move |app: &mut App, picked, tx| {
            on_pick(app, picked, tx);
        });
    }

    fn dismiss_registry_menu(&mut self, tx: &mut Tx) -> bool {
        if !self
            .popup
            .tag_str()
            .is_some_and(|tag| tag.starts_with(opencode_feature_workspace_registry::REGISTRY_MENU_TAG_PREFIX))
        {
            return false;
        }
        crate::popup::dismiss(self, tx);
        true
    }
}

fn open_tab_info(
    app: &App,
    tab: &crate::tabs::Tab,
    here: &ServerKey,
    active_uid: Option<&str>,
) -> Option<OpenTabInfo> {
    if tab.server != *here
        || !app.tab_visible(tab)
        || crate::tabs::strip_motion::closing(app, tab)
    {
        return None;
    }
    let uid = tab.uid();
    let (title, directory, kind) = if tab.is_draft() {
        let title = crate::tabs::draft_title(
            crate::shell::navigation::drafts::draft_text_untracked(app, &tab.id),
        );
        (title, tab.directory.clone(), OpenTabKind::Draft)
    } else {
        let info = app.session_untracked(&tab.id);
        // Project the loaded session's title even when empty/whitespace so the feature falls back
        // to `rune.session.untitled`; only fall back to the cached tab title when session metadata
        // is absent.
        let title = info
            .map(|session| session.title.to_string())
            .unwrap_or_else(|| tab.title.clone());
        let directory = info
            .map(|session| session.directory.to_string())
            .filter(|directory| !directory.is_empty())
            .unwrap_or_else(|| tab.directory.clone());
        (title, directory, OpenTabKind::Session)
    };
    Some(OpenTabInfo {
        server: tab.server.clone(),
        kind,
        title,
        directory,
        active: active_uid == Some(uid.as_str()),
        tab_id: uid,
    })
}

fn registry_status(status: crate::shell::navigation::view_model::Status) -> RegistryStatus {
    use crate::shell::navigation::view_model::Status;
    match status {
        Status::Failed => RegistryStatus::Failed,
        Status::Approval => RegistryStatus::Approval,
        Status::Question => RegistryStatus::Input,
        Status::Working => RegistryStatus::Working,
        Status::Unread => RegistryStatus::Unread,
        Status::Idle => RegistryStatus::Idle,
    }
}

pub(crate) struct RegistryFeature;

impl Feature<App> for RegistryFeature {
    fn id(&self) -> &'static str {
        opencode_feature_workspace_registry::REGISTRY_ID
    }

    fn register(&self, builder: &mut KernelBuilder<App>) {
        builder.register_slot(&WORKSPACE_REGISTRY);
        builder.register_overlay(
            OverlayRegistration::<App>::new(RENAME_OVERLAY_ID)
                .with_is_open(|s| {
                    registry_mode(s)
                        && s.kernel
                            .slots
                            .get(&WORKSPACE_REGISTRY)
                            .rename_dialog_open()
                })
                .with_render(crate::overlays::layer::ACTION_DIALOG, |s, cx| {
                    let p = &crate::palette::pal(s.dark(cx));
                    rename_view(s, p, cx)
                })
                .with_dismiss(|s, tx| opencode_feature_workspace_registry::cancel_dialog(s, tx)),
        );
        builder.register_overlay(
            OverlayRegistration::<App>::new(REMOVE_OVERLAY_ID)
                .with_is_open(|s| {
                    registry_mode(s)
                        && s.kernel
                            .slots
                            .get(&WORKSPACE_REGISTRY)
                            .remove_dialog_open()
                })
                .with_render(crate::overlays::layer::ACTION_DIALOG, |s, cx| {
                    let p = &crate::palette::pal(s.dark(cx));
                    remove_view(s, p, cx)
                })
                .above(RENAME_OVERLAY_ID)
                .with_dismiss(|s, tx| opencode_feature_workspace_registry::cancel_dialog(s, tx)),
        );
        builder.add_setup("workspace_registry.prepare", |s, _waker| {
            sync(s);
        });
        builder.schedule(
            crate::tick::stage::INGEST_HYDRATE,
            "workspace_registry.poll",
            |s, now, tx| opencode_feature_workspace_registry::poll(s, now, tx),
        );
    }
}
