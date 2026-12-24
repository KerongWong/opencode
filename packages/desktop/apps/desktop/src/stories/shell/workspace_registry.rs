//! Interactive Registry model and persistence document story. No story write reaches real storage:
//! fixture apps have `persists() == false`; the displayed JSON is the value a live host would save.

use opencode_feature_workspace_registry::{
    HostPlatform, WorkspaceRegistry, WorkspaceRegistryHost, directory_key, install,
    normalize_directory,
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
        _ => json!({ "entries": [], "scrollTop": 0 }),
    };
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
        .child(
            text(format!(
                "Path boundaries\nWin32: {} → {}\nPOSIX: {} → {}",
                "D:\\work\\alpha\\",
                normalize_directory("D:\\work\\alpha\\", HostPlatform::Win32),
                "/work//alpha/",
                normalize_directory("/work//alpha/", HostPlatform::Linux),
            ))
            .color(p.faint),
        )
}

rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story { path: "Workspaces/Registry", scene: |s| { reset(s); stage(s, view); }, knobs: &[], keys: KEYS, variants: VARIANTS },
]);
