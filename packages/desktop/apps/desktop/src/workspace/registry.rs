//! Desktop host adapter for `opencode-feature-workspace-registry`.
//!
//! This file only wires App/official primitives into the feature's host boundary: the per-scope
//! storage port, the official folder picker, open-session/draft flows, open-tab snapshots, the
//! official navigation status projection, popup menus, and dialog overlays. All registry rules and
//! UI live in the feature crate.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use opencode_feature_workspace_registry::dialog::{maintenance_view, remove_view, rename_view};
use opencode_feature_workspace_registry::{
    AddOpenFetchCompletion, AddOpenFetchRequest, AddOpenIntent, ContextMenuPick, HostPlatform,
    OpenTabInfo, OpenTabKind, ProbeBatch, ProbeCompletion, RegistrySession,
    RegistryStatusCandidates, MAINTAIN_OVERLAY_ID, REMOVE_OVERLAY_ID, RENAME_OVERLAY_ID, SessionEvent,
    State as RegistryState, WorkspaceRegistryHost,
};
use opencode_kernel::{AppEnv, Feature, KernelBuilder, OverlayRegistration, Slot};
use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_ui::palette::Pal;
use opencode_ui::popup::{Menu, PopupAnchor};
use rune::{El, Tracked, Tx};
use serde_json::Value;

use crate::App;

mod probe;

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
    let now = s.clock();
    let _ = opencode_feature_workspace_registry::prepare(s, now);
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
/// active server, scroller gutter and draft titles always; session projection and the minute clock
/// only while expanded rows actually need them, so collapsed-only sidebars do not rebuild on
/// minute ticks or unrelated session updates.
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
    let expanded = opencode_feature_workspace_registry::has_expanded_rows(s);
    let timed = expanded && opencode_feature_workspace_registry::has_visible_time_rows(s);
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
        crate::servers::health::version(),
    )
        .hash(&mut h);
    if timed {
        s.now_minute_ms().hash(&mut h);
    }
    if expanded {
        session_stamp(s, server).hash(&mut h);
    }
    h.finish()
}

fn session_stamp(s: &App, server: &ServerKey) -> u64 {
    // These reads also subscribe the view region to the official session/status sources.
    let _ = &*s.source;
    let _ = &*s.sessions;
    let _ = &*s.running;
    let _ = &*s.requests;
    let _ = &*s.pending;
    let _ = &*s.inboxes;
    let _ = &*s.recent_page;
    let _ = &*s.queue.starts;
    let _ = &*s.unsent;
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
        Tracked::version(&s.running),
        Tracked::version(&s.requests),
        Tracked::version(&s.pending),
        Tracked::version(&s.inboxes),
    )
        .hash(&mut h);
    (
        Tracked::version(&s.recent_page),
        Tracked::version(&s.queue.starts),
        Tracked::version(&s.unsent),
        s.kernel.slots.cell_id(&crate::subagents::WORKING_JOBS),
        s.kernel.slots.version(&crate::subagents::WORKING_JOBS),
        s.kernel.slots.cell_id(&crate::session_menu::MENUS),
        s.kernel.slots.version(&crate::session_menu::MENUS),
        s.kernel.slots.version(&crate::session_viewed::VIEWING),
        s.kernel.slots.version(&crate::permission::PERMISSION_SENT),
        Tracked::version(&s.settings),
    )
        .hash(&mut h);
    opencode_feature_session_menu_generation().hash(&mut h);
    h.finish()
}

/// Notification-only bridge from the official event stream to the Registry feature: maps raw
/// `ty`/`data` into the read-only feature DTO and never alters official event application or
/// storage. Returns whether Registry feature state changed (so the window redraws).
pub(crate) fn on_session_event(s: &mut App, ty: &str, data: &Value, sid: &str) -> bool {
    if !registry_mode(s) {
        return false;
    }
    let sid = if sid.is_empty() && ty == "form.created" {
        data["form"]["sessionID"].as_str().unwrap_or("")
    } else {
        sid
    };
    if sid.is_empty() || sid == "global" {
        return false;
    }
    let event = match ty {
        "session.created" => {
            let parent_id = data["parentID"]
                .as_str()
                .filter(|parent| !parent.is_empty())
                .map(str::to_owned)
                .or_else(|| {
                    s.session_untracked(sid)
                        .and_then(|info| info.parent.as_deref().map(str::to_owned))
                });
            let directory = data["location"]["directory"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| {
                    s.session_untracked(sid)
                        .map(|info| info.directory.to_string())
                })
                .unwrap_or_default();
            SessionEvent::Created {
                id: sid.to_owned(),
                parent_id,
                directory,
            }
        }
        "session.archived" => SessionEvent::Archived { id: sid.to_owned() },
        "session.unarchived" => SessionEvent::Unarchived { id: sid.to_owned() },
        "session.deleted" => SessionEvent::Deleted { id: sid.to_owned() },
        "session.renamed" => SessionEvent::Renamed { id: sid.to_owned() },
        "session.moved" => {
            let directory = data["location"]["directory"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| {
                    s.session_untracked(sid)
                        .map(|info| info.directory.to_string())
                })
                .unwrap_or_default();
            SessionEvent::Moved {
                id: sid.to_owned(),
                directory,
            }
        }
        t if is_registry_activity_event(t) => {
            if crate::session::events::is_shutdown_interrupt(ty, data) {
                return false;
            }
            let root_sid = s.root_of(sid).to_owned();
            SessionEvent::Activity { id: root_sid }
        }
        _ => return false,
    };
    opencode_feature_workspace_registry::session_event(s, event)
}

fn is_registry_activity_event(ty: &str) -> bool {
    matches!(
        ty,
        "session.inbox.enqueued"
            | "session.inbox.delivered"
            | "session.inbox.cancelled"
            | "session.inbox.delivery.changed"
            | "session.execution.started"
            | "session.execution.succeeded"
            | "session.execution.failed"
            | "session.execution.interrupted"
            | "permission.asked"
            | "permission.replied"
            | "form.created"
            | "form.replied"
            | "form.cancelled"
            | "session.viewed"
            | "session.idle"
            | "session.retry.scheduled"
            | "session.step.started"
            | "session.step.failed"
            | "session.synthetic"
    )
}

/// Notification-only reconnect hook: schedules one availability re-probe over all visible rows
/// and reloads session data only for open (`row_open`) rows.
pub(crate) fn on_reconnected(s: &mut App) {
    if !registry_mode(s) {
        return;
    }
    let _ = opencode_feature_workspace_registry::session_reconnected(s);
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

    fn server_unavailable_for_draft(&self, server: &ServerKey) -> bool {
        let h = crate::servers::health::get(server);
        matches!(h.as_ref(), Some(opencode_servers::health::Health::Stopped)) || opencode_servers::health::is_failed(h.as_ref())
    }

    fn run_probe_work(&self, batch: ProbeBatch) {
        probe::run_work(self, batch);
    }

    fn drain_probe_completions(&self) -> Vec<ProbeCompletion> {
        probe::drain_done(self)
    }

    fn request_add_open_fetch(&self, request: AddOpenFetchRequest) { probe::request_session_list(self, request); }
    fn drain_add_open_fetches(&self) -> Vec<AddOpenFetchCompletion> { probe::drain_session_lists(self) }

    fn add_open_intent(&self) -> AddOpenIntent {
        let route_tag = match &*self.route {
            crate::Route::Home => 0, crate::Route::Automations => 1,
            crate::Route::Session { .. } => 2, crate::Route::Draft(_) => 3,
        };
        let route_id = match &*self.route {
            crate::Route::Session { id, .. } | crate::Route::Draft(id) => intent_hash(id),
            crate::Route::Home | crate::Route::Automations => 0,
        };
        let tab_uid = self.current_tab_str().map_or(0, intent_hash);
        let composer_text = intent_hash(Tracked::untracked(&self.composer).text.as_str());
        let draft_dir = intent_hash(self.draft_dir());
        let draft_has_content = matches!(&*self.route, crate::Route::Draft(id) if self.draft_has_content(id));
        AddOpenIntent { route_tag, route_id, tab_uid, composer_text, draft_dir, draft_has_content }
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

    fn open_draft_in(&mut self, server: &ServerKey, directory: &str, tx: &mut Tx) -> bool {
        if crate::servers::runtime::active(self) != server || !registry_mode(self) {
            return false;
        }
        let replaced = crate::location_missing::replaces_composer(self);
        <Self as crate::projects::ProjectsHost>::open_draft_in(self, server, directory, tx);
        matches!(&*self.route, crate::Route::Draft(_)) && !replaced
    }

    fn open_session(&mut self, server: &ServerKey, session_id: &str, tx: &mut Tx) -> bool {
        if crate::servers::runtime::active(self) != server {
            return false;
        }
        // Confirmed parity with official `SessionMenuHost::open_session`: same `with_server` +
        // `clear_home_search(false)` + `open` flow (tab open, preview upgrade, selected highlight
        // and official read-clear), without duplicating or mutating official session state.
        crate::servers::runtime::with_server(self, server, |s| {
            s.clear_home_search(false, tx);
            s.open(session_id, tx);
        })
        .is_some()
    }

    fn focus_composer(&mut self, tx: &mut Tx) { let _ = self.focus_session_entry(true, tx.focus_visible(), tx); }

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
        // Read-only projection of the loaded official session snapshot of the active server,
        // including children, archived sessions and sessions whose official project is closed
        // (do not inherit `collect_server`'s closed-project suppression). The feature owns the
        // UI-03 filtering; status candidates come from official App-layer sources only.
        let sessions = Tracked::untracked(&self.sessions);
        let recent = Tracked::untracked(&self.recent_page);
        let marks = self.marks_snapshot();
        sessions
            .iter()
            .map(|info| registry_session(self, server, info, &marks, &recent))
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

fn intent_hash(value: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn registry_session(
    app: &App,
    server: &ServerKey,
    info: &opencode_kit::model::SessionInfo,
    marks: &crate::session::meta::status::MarksSnapshot<'_>,
    recent: &crate::recent_page::Page,
) -> RegistrySession {
    let root = app.root_of(info.id.as_str());
    let (permission, form) = marks.family_requests(root);
    let muted = crate::session_menu::preferences::muted(server, info.id.as_str());
    let manual_unread = crate::session_menu::unread::manual(app, server, info.id.as_str());
    let approval = permission.is_some();
    let input = form.is_some();
    let working =
        marks.family_busy(root) || marks.working_job(root).is_some() || app.run_expected(root);
    let raw_failed = info.outcome_str() == Some("failed");
    let raw_unread = info.unread() || manual_unread;
    RegistrySession {
        id: info.id.to_string(),
        uid: crate::tabs::session_uid(server, info.id.as_str()),
        server: server.clone(),
        parent_id: info.parent.as_deref().map(str::to_owned),
        archived: info.is_archived(),
        directory: info.directory.to_string(),
        title: info.title.to_string(),
        activity: recent.time(info),
        status: RegistryStatusCandidates::project(
            raw_failed, approval, input, working, raw_unread, muted,
        ),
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

pub(crate) struct RegistryFeature;

impl Feature<App> for RegistryFeature {
    fn id(&self) -> &'static str {
        opencode_feature_workspace_registry::REGISTRY_ID
    }

    fn register(&self, builder: &mut KernelBuilder<App>) {
        builder.register_slot(&WORKSPACE_REGISTRY);
        builder.register_slot(&probe::PROBE_POOL);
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
        builder.register_overlay(
            OverlayRegistration::<App>::new(MAINTAIN_OVERLAY_ID)
                .with_is_open(|s| {
                    registry_mode(s)
                        && s.kernel
                            .slots
                            .get(&WORKSPACE_REGISTRY)
                            .maintenance_dialog_open()
                })
                .with_render(crate::overlays::layer::ACTION_DIALOG, |s, cx| {
                    let p = &crate::palette::pal(s.dark(cx));
                    maintenance_view(s, p, cx)
                })
                .above(REMOVE_OVERLAY_ID)
                .with_dismiss(|s, tx| opencode_feature_workspace_registry::cancel_dialog(s, tx)),
        );
        builder.add_setup("workspace_registry.prepare", |s, _waker| {
            sync(s);
        });
        builder.add_close("workspace_registry.close", probe::close_window);
        builder.schedule(
            crate::tick::stage::INGEST_HYDRATE,
            "workspace_registry.poll",
            |s, now, tx| opencode_feature_workspace_registry::poll(s, now, tx),
        );
        builder
            .schedule(
                crate::tick::stage::DERIVE_TIMELINE,
                "workspace_registry.after_stream",
                |s, now, tx| opencode_feature_workspace_registry::after_stream(s, now, tx),
            )
            .after_all(&["tick.stream", "jobs.poll"]);
    }
}
