//! Interactive Registry model story: model/Story evidence only. The fixture is in-memory
//! (`persists() == false`) and the displayed JSON is the value a live host would save; no story
//! write reaches real storage, and this is not real-host SQLite/localStorage persistence evidence.

use opencode_feature_workspace_registry::{
    HostPlatform, RegistryStatus, WorkspaceRegistry, default_title, directory_key, install,
    normalize_directory, time,
};
use opencode_kit::servers::ServerScope;
use rune::{El, col, text};
use serde_json::json;

use crate::App;
use crate::palette::Pal;
use crate::stories::{Story, Trigger, replay, stage};

const VARIANTS: &[(&str, usize)] = &[
    ("Empty", 0),
    ("Lifecycle", 1),
    ("Damaged document", 2),
    ("No-op guard", 3),
    ("Sorting, fold and scroll", 4),
    ("Path boundaries", 5),
];

thread_local! {
    /// The last `remove` result this story observed, cleared on every reset.
    static LAST_CHANGED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

const KEYS: &[Trigger] = &[
    replay(|s, _| reset(s)),
    Trigger::key('a', "Register a new directory", |s, _| {
        let dir = sample(s, "gamma");
        opencode_feature_workspace_registry::register(s, &dir);
    }),
    Trigger::key('d', "Register the same directory", |s, _| {
        let dir = sample(s, "alpha");
        opencode_feature_workspace_registry::register(s, &dir);
    }),
    Trigger::key('x', "Remove the first visible row", |s, _| {
        let Some(dir) = first_visible(s) else {
            LAST_CHANGED.set(Some(false));
            return;
        };
        let changed = opencode_feature_workspace_registry::remove(s, &dir);
        LAST_CHANGED.set(Some(changed));
    }),
    Trigger::key('t', "Repeat removal of the removed row", |s, _| {
        let dir = normalized(s, "beta");
        let changed = opencode_feature_workspace_registry::remove(s, &dir);
        LAST_CHANGED.set(Some(changed));
    }),
    Trigger::key('b', "Remove an unregistrable path", |s, _| {
        let changed = ["", "   ", "relative/path"]
            .into_iter()
            .fold(false, |changed, directory| {
                opencode_feature_workspace_registry::remove(s, directory) || changed
            });
        LAST_CHANGED.set(Some(changed));
    }),
    Trigger::key('g', "Remove an unregistered directory", |s, _| {
        let dir = normalized(s, "gamma");
        let changed = opencode_feature_workspace_registry::remove(s, &dir);
        LAST_CHANGED.set(Some(changed));
    }),
    Trigger::key('u', "Restore the removed directory", |s, _| {
        let dir = sample(s, "beta");
        opencode_feature_workspace_registry::register(s, &dir);
    }),
    Trigger::key('n', "Rename the first visible row", |s, _| {
        let Some(dir) = first_visible(s) else { return };
        opencode_feature_workspace_registry::rename(s, &dir, " Renamed locally ");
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
        opencode_feature_workspace_registry::reorder(s, &order);
    }),
    Trigger::key('e', "Toggle the first row's fold", |s, _| {
        let Some(dir) = first_visible(s) else { return };
        let platform = s.host_platform();
        let key = directory_key(&dir, platform);
        let scope = active_scope(s);
        let expanded = s
            .kernel
            .slots
            .get(&crate::registry::WORKSPACE_REGISTRY)
            .get(&scope)
            .is_some_and(|registry| registry.expanded(&key));
        opencode_feature_workspace_registry::set_expanded(s, &key, !expanded);
    }),
    Trigger::key('s', "Advance the saved scroll position", |s, _| {
        let scope = active_scope(s);
        let top = s
            .kernel
            .slots
            .get(&crate::registry::WORKSPACE_REGISTRY)
            .get(&scope)
            .map_or(0.0, WorkspaceRegistry::scroll_top);
        opencode_feature_workspace_registry::set_scroll_top(s, top + 5.0);
    }),
    Trigger::key('c', "Damaged: whole-corrupt expanded", |s, _| {
        install_damaged_expanded(s);
    }),
    Trigger::key('l', "Damaged: legacy missing expanded", |s, _| {
        install_legacy_document(s);
    }),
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

fn first_visible(s: &App) -> Option<String> {
    let scope = active_scope(s);
    s.kernel
        .slots
        .get(&crate::registry::WORKSPACE_REGISTRY)
        .get(&scope)
        .and_then(|registry| {
            registry
                .visible()
                .first()
                .map(|entry| entry.directory.clone())
        })
}

fn reset(s: &mut App) {
    LAST_CHANGED.set(None);
    let platform = s.host_platform();
    let alpha = normalized(s, "alpha");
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
                ],
                "expanded": { (alpha_key): true, (directory_key("relative/path", platform)): true },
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
                ],
                "expanded": { (alpha_key): true, (directory_key("relative/path", platform)): true },
            }),
        },
        _ => json!({ "version": "workspace-registry.v1", "entries": [], "scrollTop": 0 }),
    };
    let scope = active_scope(s);
    install(s, scope, &value);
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
    let last_changed = match LAST_CHANGED.get() {
        Some(true) => "Last changed: true",
        Some(false) => "Last changed: false",
        None => "Last changed: none",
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
    let path_boundaries = format!(
        "Win32: c:\\work\\ → {win_work} (default title {})\nWin32: C:/ → {win_root} (default title {})\nWin32: \\\\server\\share → {unc} (default title {})\nWin32: d:\\work\\\\alpha\\ → {win_nested} (default title {})\nPOSIX: /work//alpha/ → {posix_alpha} (default title {}); /work/Alpha and /work/alpha stay distinct\nPOSIX: / → {posix_root} (default title {})\nRejected: relative/path, empty, whitespace-only; duplicate normalized key keeps the first valid record",
        default_title(&win_work),
        default_title(&win_root),
        default_title(&unc),
        default_title(&win_nested),
        default_title(&posix_alpha),
        default_title(&posix_root),
    );
    col()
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
            text(format!("Persisted value\n{last_changed}\n{document}")).color(p.muted),
        )
        .child(text(format!("Path boundaries\n{path_boundaries}")).color(p.faint))
        .child(
            text(format!("Relative time\nnow..30m..1h..1d = {ages}\nStatus priority\n{priorities}"))
                .color(p.faint),
        )
        .child(text(format!("Storage keys\n{storage}")).color(p.faint))
        .child(
            text("Evidence\nModel/Story evidence only — in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.")
                .color(p.faint),
        )
}

rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story { path: "Workspaces/Registry", scene: |s| { reset(s); stage(s, view); }, knobs: &[], keys: KEYS, variants: VARIANTS },
]);
