//! Interactive Registry model story: model/Story evidence only. The fixture is in-memory
//! (`persists() == false`) and the displayed JSON is the value a live host would save; no story
//! write reaches real storage, and this is not real-host SQLite/localStorage persistence evidence.

use opencode_feature_workspace_registry::{
    HostPlatform, RegistryStatus, RegistryStatusCandidates, SessionEvent, WorkspaceRegistry,
    default_title, directory_key, install, normalize_directory, registrable, time,
};
use opencode_kit::servers::ServerScope;
use rune::{El, col, el, row, text};
use serde_json::json;

use crate::App;
use crate::palette::Pal;
use crate::stories::{Story, Trigger, replay, stage};
mod v11;

const VARIANTS: &[(&str, usize)] = &[
    ("Empty", 0),
    ("Lifecycle", 1),
    ("Damaged document", 2),
    ("No-op guard", 3),
    ("Sorting, fold and scroll", 4),
    ("Path boundaries", 5),
    ("Status & time", 6),
    ("Scroll restore & retry", 7),
    ("Availability", 8),
    ("Waterline", 9),
    ("Add auto-open", 10),
    ("Orphan maintenance", 11),
];

thread_local! {
    /// The last model operation label and `changed` result this story observed, cleared on reset.
    static LAST_OPERATION: std::cell::Cell<Option<(&'static str, bool)>> =
        const { std::cell::Cell::new(None) };
    /// Story-only transition fixture: 0 working, 1 unread after finish, 2 idle after read-clear.
    static STATUS_STAGE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    /// Variant-6 feature `session_event` trace: root Created, child Created, root Activity, child Activity.
    static ACTIVITY_DIRTY_TRACE: std::cell::Cell<Option<[bool; 4]>> =
        const { std::cell::Cell::new(None) };
}

fn record_operation(label: &'static str, changed: bool) -> bool {
    LAST_OPERATION.set(Some((label, changed)));
    changed
}

const KEYS: &[Trigger] = &[
    replay(|s, _| reset(s)),
    Trigger::key('a', "Register the gamma directory", |s, _| {
        let dir = sample(s, "gamma");
        let changed = opencode_feature_workspace_registry::register(s, &dir);
        record_operation("Register the gamma directory", changed);
    }),
    Trigger::key('d', "Register the alpha directory", |s, _| {
        let dir = sample(s, "alpha");
        let changed = opencode_feature_workspace_registry::register(s, &dir);
        record_operation("Register the alpha directory", changed);
    }),
    Trigger::key('x', "Remove the first visible row", |s, _| {
        let changed = first_visible(s)
            .is_some_and(|dir| opencode_feature_workspace_registry::remove(s, &dir));
        record_operation("Remove the first visible row", changed);
    }),
    Trigger::key('t', "Remove the beta directory", |s, _| {
        let dir = normalized(s, "beta");
        let changed = opencode_feature_workspace_registry::remove(s, &dir);
        record_operation("Remove the beta directory", changed);
    }),
    Trigger::key('b', "Remove an unregistrable path", |s, _| {
        let changed = ["", "   ", "relative/path"]
            .into_iter()
            .fold(false, |changed, directory| {
                opencode_feature_workspace_registry::remove(s, directory) || changed
            });
        record_operation("Remove an unregistrable path", changed);
    }),
    Trigger::key('g', "Remove the gamma directory", |s, _| {
        let dir = normalized(s, "gamma");
        let changed = opencode_feature_workspace_registry::remove(s, &dir);
        record_operation("Remove the gamma directory", changed);
    }),
    Trigger::key('u', "Register the beta directory", |s, _| {
        let dir = sample(s, "beta");
        let changed = opencode_feature_workspace_registry::register(s, &dir);
        record_operation("Register the beta directory", changed);
    }),
    Trigger::key('n', "Rename the first visible row", |s, _| {
        let changed = first_visible(s).is_some_and(|dir| {
            opencode_feature_workspace_registry::rename(s, &dir, " Renamed locally ")
        });
        record_operation("Rename the first visible row", changed);
    }),
    Trigger::key('f', "Rename with a trim-empty title", |s, _| {
        let changed = first_visible(s)
            .is_some_and(|dir| opencode_feature_workspace_registry::rename(s, &dir, "   "));
        record_operation("Rename with a trim-empty title", changed);
    }),
    Trigger::key('h', "Rename to the unchanged title", |s, _| {
        let changed = first_visible_entry(s).is_some_and(|(dir, title)| {
            opencode_feature_workspace_registry::rename(s, &dir, &title)
        });
        record_operation("Rename to the unchanged title", changed);
    }),
    Trigger::key('m', "Rename a missing directory", |s, _| {
        let dir = sample(s, "missing");
        let changed = opencode_feature_workspace_registry::rename(s, &dir, "Missing");
        record_operation("Rename a missing directory", changed);
    }),
    Trigger::key('q', "Duplicate the first title on the second row", |s, _| {
        let scope = active_scope(s);
        let pair = s
            .kernel
            .slots
            .get(&crate::registry::WORKSPACE_REGISTRY)
            .get(&scope)
            .and_then(|registry| {
                let visible = registry.visible();
                let (first, second) = (visible.first()?, visible.get(1)?);
                Some((second.directory.clone(), first.title.clone()))
            });
        let changed = pair.is_some_and(|(directory, title)| {
            opencode_feature_workspace_registry::rename(s, &directory, &title)
        });
        record_operation("Duplicate the first title on the second row", changed);
    }),
    Trigger::key('o', "Reverse the visible order", |s, _| {
        let scope = active_scope(s);
        let state = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY);
        let mut order = state
            .get(&scope)
            .map(WorkspaceRegistry::visible)
            .unwrap_or_default()
            .into_iter()
            .map(|entry| entry.directory.clone())
            .collect::<Vec<_>>();
        order.reverse();
        let changed = opencode_feature_workspace_registry::reorder(s, &order);
        record_operation("Reverse the visible order", changed);
    }),
    Trigger::key('e', "Toggle the first row's fold", |s, _| {
        let changed = first_visible(s).is_some_and(|dir| {
            let platform = s.host_platform();
            let key = directory_key(&dir, platform);
            let scope = active_scope(s);
            let expanded = s
                .kernel
                .slots
                .get(&crate::registry::WORKSPACE_REGISTRY)
                .get(&scope)
                .is_some_and(|registry| registry.expanded(&key));
            opencode_feature_workspace_registry::set_expanded(s, &key, !expanded)
        });
        record_operation("Toggle the first row's fold", changed);
    }),
    Trigger::key('s', "Advance the saved scroll position", |s, _| {
        let scope = active_scope(s);
        let top = s
            .kernel
            .slots
            .get(&crate::registry::WORKSPACE_REGISTRY)
            .get(&scope)
            .map_or(0.0, WorkspaceRegistry::scroll_top);
        let changed = opencode_feature_workspace_registry::set_scroll_top(s, top + 5.0);
        record_operation("Advance the saved scroll position", changed);
    }),
    Trigger::key('c', "Damaged: whole-corrupt expanded", |s, _| {
        install_damaged_expanded(s);
        LAST_OPERATION.set(None);
    }),
    Trigger::key('l', "Damaged: legacy missing expanded", |s, _| {
        install_legacy_document(s);
        LAST_OPERATION.set(None);
    }),
    Trigger::key('y', "Advance status transition (working -> unread -> idle)", |_, _| {
        let next = match STATUS_STAGE.get() {
            0 => 1,
            1 => 2,
            _ => 0,
        };
        STATUS_STAGE.set(next);
        LAST_OPERATION.set(None);
    }),
    Trigger::key('v', "Run scroll restore scenarios", |s, _| v11::advance(s)),
    Trigger::key('p', "Step availability observation", |s, _| v11::advance_availability(s)),
    Trigger::key('w', "Step waterline scenarios", |s, _| v11::advance_waterline(s)),
    Trigger::key('i', "Step add-open scenarios", |s, _| v11::advance_add_open(s)),
    Trigger::key('z', "Run orphan maintenance scenarios", |s, _| v11::advance_maintenance(s)),
];

fn active_scope(s: &App) -> ServerScope {
    s.active_server_scope()
}

fn sample(s: &App, leaf: &str) -> String {
    match s.host_platform() {
        HostPlatform::Win32 => format!("D:\\work\\{leaf}"),
        HostPlatform::Darwin | HostPlatform::Linux => format!("/work/{leaf}"),
    }
}

fn normalized(s: &App, leaf: &str) -> String {
    normalize_directory(&sample(s, leaf), s.host_platform())
}

fn first_visible_entry(s: &App) -> Option<(String, String)> {
    let scope = active_scope(s);
    s.kernel
        .slots
        .get(&crate::registry::WORKSPACE_REGISTRY)
        .get(&scope)
        .and_then(|registry| {
            registry
                .visible()
                .first()
                .map(|entry| (entry.directory.clone(), entry.title.clone()))
        })
}

fn first_visible(s: &App) -> Option<String> {
    first_visible_entry(s).map(|(directory, _)| directory)
}

fn reset(s: &mut App) {
    LAST_OPERATION.set(None);
    STATUS_STAGE.set(0);
    ACTIVITY_DIRTY_TRACE.set(None);
    v11::reset(s);
    s.settings.new_navigation.mode = crate::settings::new_navigation::NavMode::Registry;
    let platform = s.host_platform();
    let alpha = normalized(s, "alpha");
    let alpha_for_trace = alpha.clone();
    let beta = normalized(s, "beta");
    let gamma = normalized(s, "gamma");
    let alpha_key = directory_key(&alpha, platform);
    let duplicate_alpha = match platform {
        HostPlatform::Win32 => format!("{}\\", sample(s, "alpha")),
        HostPlatform::Darwin | HostPlatform::Linux => "/work//alpha/".to_owned(),
    };
    let unnormalized_delta = match platform {
        HostPlatform::Win32 => "d:\\work\\\\delta\\".to_owned(),
        HostPlatform::Darwin | HostPlatform::Linux => "/work//delta/".to_owned(),
    };
    let beta_key = directory_key(&beta, platform);
    let gamma_key = directory_key(&gamma, platform);
    let empty_key = directory_key("", platform);
    let blank_key = directory_key("   ", platform);
    let relative_key = directory_key("relative/path", platform);
    let value = match *s.fixture_run.variant {
        1 => json!({
            "entries": [
                { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                { "directory": beta, "title": "Custom beta", "order": 1, "createdAt": 20, "removedAt": 30 },
            ],
            "scrollTop": 12,
            "expanded": { (alpha_key): true },
        }),
        2 => json!({
            "entries": [
                { "directory": alpha, "title": "Recovered alpha", "order": 0, "createdAt": 10, "removedAt": "invalid" },
                { "directory": beta, "order": 1, "createdAt": 20 },
            ],
            "scrollTop": "invalid",
            "expanded": { (alpha_key): true, "invalid": "no", "legacy": false },
        }),
        3 => json!({
            "entries": [
                { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                { "directory": beta, "title": "Custom beta", "order": 1, "createdAt": 20, "removedAt": 30 },
            ],
            "scrollTop": 12,
            "expanded": {
                (alpha_key): true,
                (beta_key): true,
                (gamma_key): true,
                (empty_key): true,
                (blank_key): true,
                (relative_key): true,
            },
        }),
        4 => json!({
            "version": "workspace-registry.v1",
            "entries": [
                { "directory": gamma, "title": "Gamma", "order": 2, "createdAt": 30 },
                { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                { "directory": beta, "title": "Beta", "order": 0, "createdAt": 5 },
            ],
            "scrollTop": 40,
            "expanded": { (alpha_key): true },
        }),
        5 => match platform {
            HostPlatform::Win32 => json!({
                "version": "workspace-registry.v1",
                "entries": [
                    { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                    { "directory": duplicate_alpha, "title": "Duplicate key", "order": 1, "createdAt": 20 },
                    { "directory": "c:\\work\\", "title": "Win work", "order": 2, "createdAt": 30 },
                    { "directory": "C:/", "title": "Drive root", "order": 3, "createdAt": 40 },
                    { "directory": "\\\\server\\share", "title": "UNC share", "order": 4, "createdAt": 50 },
                    { "directory": "relative/path", "title": "Relative", "order": 5, "createdAt": 60 },
                    { "directory": "", "title": "Empty", "order": 6, "createdAt": 70 },
                    { "directory": "   ", "title": "Blank", "order": 7, "createdAt": 80 },
                    { "directory": unnormalized_delta, "title": "Normalized delta", "order": 8, "createdAt": 90 },
                    { "directory": " C:\\work", "title": "Leading space", "order": 9, "createdAt": 100 },
                    { "directory": "c:\\work \\", "title": "Trailing space", "order": 10, "createdAt": 110 },
                    { "directory": "\\\\?\\C:\\work", "title": "Extended path", "order": 11, "createdAt": 120 },
                    { "directory": "\\\\.\\pipe", "title": "Device path", "order": 12, "createdAt": 130 },
                    { "directory": "//C:/work", "title": "Pseudo UNC", "order": 13, "createdAt": 140 },
                ],
                "expanded": {
                    (alpha_key): true,
                    (directory_key("relative/path", platform)): true,
                    (unnormalized_delta.clone()): true,
                },
            }),
            HostPlatform::Darwin | HostPlatform::Linux => json!({
                "version": "workspace-registry.v1",
                "entries": [
                    { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                    { "directory": duplicate_alpha, "title": "Duplicate key", "order": 1, "createdAt": 20 },
                    { "directory": "/work/Alpha", "title": "Upper Alpha", "order": 2, "createdAt": 30 },
                    { "directory": "/", "title": "Root", "order": 3, "createdAt": 40 },
                    { "directory": "relative/path", "title": "Relative", "order": 4, "createdAt": 50 },
                    { "directory": "", "title": "Empty", "order": 5, "createdAt": 60 },
                    { "directory": "   ", "title": "Blank", "order": 6, "createdAt": 70 },
                    { "directory": unnormalized_delta, "title": "Normalized delta", "order": 7, "createdAt": 80 },
                    { "directory": "/work/alpha ", "title": "Trailing space", "order": 8, "createdAt": 90 },
                    { "directory": " /work/alpha", "title": "Leading space", "order": 9, "createdAt": 100 },
                ],
                "expanded": {
                    (alpha_key): true,
                    (directory_key("relative/path", platform)): true,
                    (unnormalized_delta.clone()): true,
                },
            }),
        },
        6 => json!({
            "version": "workspace-registry.v1",
            "entries": [
                { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                { "directory": beta, "title": "Beta", "order": 1, "createdAt": 20 },
            ],
            "expanded": { (alpha_key): true },
        }),
        7 | 8 | 9 | 10 | 11 => v11::fixture_value(s),
        _ => json!({ "version": "workspace-registry.v1", "entries": [], "scrollTop": 0 }),
    };
    let scope = active_scope(s);
    install(s, scope, &value);
    if *s.fixture_run.variant == 8 { v11::seed_fixture(s); }
    if *s.fixture_run.variant == 9 { v11::seed_fixture9(s); }
    if *s.fixture_run.variant == 10 { v11::seed_fixture10(s); }
    if *s.fixture_run.variant == 11 { v11::seed_fixture11(s); }
    if *s.fixture_run.variant == 6 {
        let root_created = opencode_feature_workspace_registry::session_event(
            s,
            SessionEvent::Created {
                id: "ses_p6_trace_root".to_owned(),
                parent_id: None,
                directory: alpha_for_trace.clone(),
            },
        );
        let child_created = opencode_feature_workspace_registry::session_event(
            s,
            SessionEvent::Created {
                id: "ses_p6_trace_child".to_owned(),
                parent_id: Some("ses_p6_trace_root".to_owned()),
                directory: alpha_for_trace.clone(),
            },
        );
        let activity_root = opencode_feature_workspace_registry::session_event(
            s,
            SessionEvent::Activity {
                id: "ses_p6_trace_root".to_owned(),
            },
        );
        let activity_child = opencode_feature_workspace_registry::session_event(
            s,
            SessionEvent::Activity {
                id: "ses_p6_trace_child".to_owned(),
            },
        );
        ACTIVITY_DIRTY_TRACE.set(Some([
            root_created,
            child_created,
            activity_root,
            activity_child,
        ]));
    }
}

fn install_damaged_expanded(s: &mut App) {
    let alpha = normalized(s, "alpha");
    let beta = normalized(s, "beta");
    let value = json!({
        "version": "workspace-registry.v1",
        "entries": [
            { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
            { "directory": beta, "title": "Beta", "order": 1, "createdAt": 20 },
        ],
        "scrollTop": 32,
        "expanded": ["whole-corrupt", "value"],
    });
    let scope = active_scope(s);
    install(s, scope, &value);
}

fn install_legacy_document(s: &mut App) {
    let alpha = normalized(s, "alpha");
    let beta = normalized(s, "beta");
    let value = json!({
        "entries": [
            { "directory": alpha, "title": "Legacy alpha", "order": 0, "createdAt": 10 },
            { "directory": beta, "title": "Legacy beta", "order": 1, "createdAt": 20 },
        ],
        "scrollTop": 24,
    });
    let scope = active_scope(s);
    install(s, scope, &value);
}

fn view(s: &App, p: &Pal) -> El {
    let scope = active_scope(s);
    let registry = s
        .kernel
        .slots
        .get(&crate::registry::WORKSPACE_REGISTRY)
        .get(&scope)
        .cloned()
        .unwrap_or_default();
    let visible = registry
        .visible()
        .into_iter()
        .map(|entry| {
            format!(
                "{} · {} · order {}",
                entry.directory, entry.title, entry.order
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let document = serde_json::to_string_pretty(&registry.to_json()).unwrap_or_default();
    let last_operation = match LAST_OPERATION.get() {
        Some((label, changed)) => format!("Last operation: {label} changed: {changed}"),
        None => "Last operation: none changed: none".to_owned(),
    };
    let now = 10 * 86_400_000_i64;
    let ages = [0_i64, 30 * 60_000, 60 * 60_000, 86_400_000]
        .into_iter()
        .map(|ago| time::label(now, now - ago))
        .collect::<Vec<_>>()
        .join(" / ");
    let mut statuses = [
        ("failed", RegistryStatus::Failed),
        ("approval", RegistryStatus::Approval),
        ("input", RegistryStatus::Input),
        ("working", RegistryStatus::Working),
        ("unread", RegistryStatus::Unread),
        ("idle", RegistryStatus::Idle),
    ];
    statuses.sort_by_key(|(_, status)| std::cmp::Reverse(status.priority()));
    let priorities = statuses
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(" > ");
    let remote_scope = ServerScope::from_key(
        &opencode_kit::servers::ServerKey::new("http://127.0.0.1:4096"),
        None,
    );
    let storage = format!(
        "local={:?} remote={:?}",
        opencode_feature_workspace_registry::storage_key(&ServerScope::local()),
        opencode_feature_workspace_registry::storage_key(&remote_scope),
    );
    let win_work = normalize_directory("c:\\work\\", HostPlatform::Win32);
    let win_root = normalize_directory("C:/", HostPlatform::Win32);
    let unc = normalize_directory("\\\\server\\share", HostPlatform::Win32);
    let win_nested = normalize_directory("d:\\work\\\\alpha\\", HostPlatform::Win32);
    let posix_alpha = normalize_directory("/work//alpha/", HostPlatform::Linux);
    let posix_root = normalize_directory("/", HostPlatform::Linux);
    let win_trailing = normalize_directory("c:\\work \\", HostPlatform::Win32);
    let posix_trailing = normalize_directory("/work/alpha ", HostPlatform::Linux);
    let posix_trailing_distinct = directory_key("/work/alpha ", HostPlatform::Linux)
        != directory_key("/work/alpha", HostPlatform::Linux);
    let leading_space_rejected = !registrable(" /work/alpha", HostPlatform::Linux)
        && !registrable(" C:\\work", HostPlatform::Win32);
    let expanded_win_raw = "d:\\work\\\\delta\\";
    let expanded_posix_raw = "/work//delta/";
    let expanded_win = directory_key(expanded_win_raw, HostPlatform::Win32);
    let expanded_posix = directory_key(expanded_posix_raw, HostPlatform::Linux);
    let device_paths_rejected = !registrable("\\\\?\\C:\\work", HostPlatform::Win32)
        && !registrable("\\\\.\\pipe", HostPlatform::Win32)
        && !registrable("//C:/work", HostPlatform::Win32)
        && !registrable("\\\\?\\UNC\\server\\share", HostPlatform::Win32);
    let path_boundaries = format!(
        "Win32: c:\\work\\ → {win_work} (default title {})\nWin32: C:/ → {win_root} (default title {})\nWin32: \\\\server\\share → {unc} (default title {})\nWin32: d:\\work\\\\alpha\\ → {win_nested} (default title {})\nWin32: c:\\work \\ → {win_trailing} (default title [{}] keeps trailing space)\nPOSIX: /work//alpha/ → {posix_alpha} (default title {}); /work/Alpha and /work/alpha stay distinct\nPOSIX: /work/alpha  → {posix_trailing} (default title [{}]); distinct key from /work/alpha: {posix_trailing_distinct}\nPOSIX: / → {posix_root} (default title {})\nLeading-space paths rejected (not absolute): {leading_space_rejected}\nWin32 device/extended/pseudo UNC rejected: {device_paths_rejected}\nExpanded raw keys normalized: Win32 {expanded_win_raw} → {expanded_win}; POSIX {expanded_posix_raw} → {expanded_posix}\nRejected: relative/path, empty, whitespace-only; duplicate normalized key keeps the first valid record",
        default_title(&win_work),
        default_title(&win_root),
        default_title(&unc),
        default_title(&win_nested),
        default_title(&win_trailing),
        default_title(&posix_alpha),
        default_title(&posix_trailing),
        default_title(&posix_root),
    );
    let mut root = col()
        .key("workspace-registry-story")
        .w(760.0)
        .padding(20.0)
        .gap(12.0)
        .fill(p.bg_base)
        .child(
            text(format!(
                "Visible rows\n{}",
                if visible.is_empty() {
                    "(empty)"
                } else {
                    &visible
                }
            ))
            .color(p.text),
        )
        .child(
            text(format!(
                "Candidate document (in-memory, persists() == false)\n{last_operation}\n{document}"
            ))
            .color(p.muted),
        )
        .child(text(format!("Path boundaries\n{path_boundaries}")).color(p.faint))
        .child(
            text(format!("Relative time\nnow..30m..1h..1d = {ages}\nStatus priority\n{priorities}"))
                .color(p.faint),
        )
        .child(text(format!("Storage keys\n{storage}")).color(p.faint));
    if *s.fixture_run.variant == 6 {
        let [root_created, child_created, activity_root, activity_child] =
            ACTIVITY_DIRTY_TRACE.get().unwrap_or([false; 4]);
        root = root
            .child(status_time_observations(s, p))
            .child(
                text(format!("Relative time boundaries\n{}", time_boundaries(now)))
                    .color(p.faint),
            )
            .child(
                text(format!(
                    "Session event dirty trace\nroot created: {root_created}; child created: {child_created}; activity root (dirty owning root row): {activity_root}; activity child (not indexed): {activity_child}\nFeature session_event on an in-memory fixture (persists() == false); adapter root_of child-to-root mapping is covered separately by code audit and real-host observation."
                ))
                .color(p.faint),
            );
    }
    if *s.fixture_run.variant == 7 || *s.fixture_run.variant == 8 || *s.fixture_run.variant == 9 || *s.fixture_run.variant == 10 || *s.fixture_run.variant == 11 {
        root = root.child(v11::panel(s, p));
    }
    root.child(
        text("Evidence\nModel/Story evidence only — in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.")
            .color(p.faint),
    )
}

fn status_time_observations(s: &App, p: &Pal) -> El {
    let scenarios: [(&str, RegistryStatusCandidates); 10] = [
        (
            "failed alone (no unread)",
            RegistryStatusCandidates::new(true, false, false, false, false),
        ),
        (
            "failed over approval/input/working/unread",
            RegistryStatusCandidates::new(true, true, true, true, true),
        ),
        (
            "approval + input + working + unread",
            RegistryStatusCandidates::new(false, true, true, true, true),
        ),
        (
            "input + working",
            RegistryStatusCandidates::new(false, false, true, true, false),
        ),
        (
            "working + unread",
            RegistryStatusCandidates::new(false, false, false, true, true),
        ),
        (
            "unread",
            RegistryStatusCandidates::new(false, false, false, false, true),
        ),
        (
            "idle (no candidates)",
            RegistryStatusCandidates::new(false, false, false, false, false),
        ),
        (
            "muted projection: raw failed + unread masked",
            RegistryStatusCandidates::project(true, false, false, false, true, true),
        ),
        (
            "muted projection: approval preserved (raw approval)",
            RegistryStatusCandidates::project(false, true, false, false, false, true),
        ),
        (
            "muted projection: working preserved (raw working)",
            RegistryStatusCandidates::project(false, false, false, true, false, true),
        ),
    ];
    let mut panel = col()
        .key("registry-status-time")
        .w_full()
        .gap(6.0)
        .child(
            text("Status & time observations (model/Story evidence only — in-memory fixture)")
                .color(p.text),
        );
    for (name, candidates) in scenarios {
        let resolved = candidates.resolve();
        let label = opencode_feature_workspace_registry::status::status_label(resolved)
            .unwrap_or_else(|| "none".to_owned());
        let mark = opencode_feature_workspace_registry::status::status_mark(s, p, resolved);
        panel = panel.child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(el().size(16.0, 16.0).center().children(mark))
                .child(
                    text(format!(
                        "{name} -> {resolved:?} ({label}) · {}",
                        status_mark_tokens(resolved)
                    ))
                    .color(p.muted),
                ),
        );
    }
    let stage = STATUS_STAGE.get();
    let (stage_name, stage_candidates) = match stage {
        0 => (
            "working",
            RegistryStatusCandidates::new(false, false, false, true, false),
        ),
        1 => (
            "unread after finish",
            RegistryStatusCandidates::new(false, false, false, false, true),
        ),
        _ => (
            "idle after read-clear/open",
            RegistryStatusCandidates::new(false, false, false, false, false),
        ),
    };
    let resolved = stage_candidates.resolve();
    let mark = opencode_feature_workspace_registry::status::status_mark(s, p, resolved);
    panel = panel.child(
        row()
            .w_full()
            .gap(8.0)
            .center_y()
            .child(el().size(16.0, 16.0).center().children(mark))
            .child(
                text(format!(
                    "transition [y]: stage {stage} -> {stage_name} -> {resolved:?} · {}",
                    status_mark_tokens(resolved)
                ))
                .color(p.muted),
            ),
    );
    panel.child(
        text("Muted scenarios call the shared pure `RegistryStatusCandidates::project(..., muted=true)` with raw failed/unread candidates; the adapter's official preference lookup is outside Story; approval/input/working follow official semantics preserved by the helper.")
            .color(p.faint),
    )
}

fn status_mark_tokens(status: RegistryStatus) -> &'static str {
    match status {
        RegistryStatus::Failed => "CIRCLE_X 14pt p.danger",
        RegistryStatus::Approval => "CIRCLE_EXCLAMATION 14pt p.warning",
        RegistryStatus::Input => "HELP 14pt p.warning",
        RegistryStatus::Working => "activity_ring 14pt (static on reduced_motion/settled_software)",
        RegistryStatus::Unread => "CHECK_SMALL 14pt p.success",
        RegistryStatus::Idle => "no mark (16x16 slot retained)",
    }
}

fn time_boundaries(now: i64) -> String {
    let cases: [(i64, &str); 8] = [
        (0, "0s"),
        (59, "59s"),
        (60, "60s"),
        (3599, "3599s"),
        (3600, "3600s"),
        (86399, "86399s"),
        (86400, "86400s"),
        (-60, "future now+60s"),
    ];
    cases
        .into_iter()
        .map(|(seconds, name)| {
            let then = now - seconds * 1_000;
            let age = time::RelativeAge::of(now, then);
            format!("{name} -> {} ({age:?})", time::label(now, then))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story { path: "Workspaces/Registry", scene: |s| { reset(s); stage(s, view); }, knobs: &[], keys: KEYS, variants: VARIANTS },
]);
