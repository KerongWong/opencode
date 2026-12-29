# Phase 1: Feature Crate Foundation & Registry Model - Pattern Map

**Mapped:** 2026-12-27
**Files analyzed:** 4 target files (+1 manifest preserved, 2 story-index entries already wired)
**Analogs found:** 4 / 4

> D-01 baseline: the uncommitted working tree already contains the implementation. Phase 1 edits these files in place; it does not rewrite or restructure them. `model.rs` and `stories/shell/workspace_registry.rs` are tracked/modified; `path.rs` and `lib.rs` are new untracked working-tree files (verified not gitignored, not runtime mirrors). All analog paths named below are git-tracked (`git ls-files` verified).

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `packages/desktop/features/workspace-registry/src/model.rs` | model (pure document domain) | transform + CRUD-like mutations returning `changed`/`RegisterResult`; tolerant JSON decode | Itself (tracked baseline) + `features/restore/src/draft_doc.rs` (`decode`, tolerant `Value`) | exact (baseline) |
| `packages/desktop/features/workspace-registry/src/path.rs` | utility (path identity / titles) | pure transform (no filesystem, no I/O) | `crates/opencode-kit/src/path.rs` (`basename`, `root_len`, `windows`) + `crates/opencode-kit/src/servers/fs.rs` (`normalize`, `normalize_drive`) | role-match (keyed target baseline is `path.rs` itself) |
| `packages/desktop/features/workspace-registry/src/lib.rs` | library root / module exports + polling coordinator | request-response actions + per-frame event-driven poll | `features/projects/src/lib.rs`, `features/tips/src/lib.rs` (crate root pattern) | role-match |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | component (interactive Story fixture) | event-driven triggers -> model actions -> rendered JSON/view state | Itself (tracked baseline) + `apps/desktop/src/stories/shell/keycaps.rs` (`thread_local!`, `Trigger`, `replay`, `rune_register::register!`) | exact (baseline) |
| `packages/desktop/features/workspace-registry/Cargo.toml` | config (manifest, preserve — no edit expected) | n/a | `features/tips/Cargo.toml`, `features/projects/Cargo.toml` | role-match |

**Unchanged existing wiring (do not modify per D-01):** `apps/desktop/src/stories/shell/mod.rs:17` (`pub(crate) mod workspace_registry;`), `apps/desktop/src/stories/order.rs:152` (`"Workspaces/Registry",`), `packages/desktop/Cargo.toml` workspace member, `apps/desktop/Cargo.toml` dependency, `apps/desktop/src/kernel.rs`, `apps/desktop/src/exports.rs`, `apps/desktop/src/workspace/mod.rs`, `apps/desktop/src/workspace/registry.rs` (later-phase adapter wiring). These are already in the working tree; Phase 1 must not disturb them.

## Pattern Assignments

### `packages/desktop/features/workspace-registry/src/model.rs` (model, transform/CRUD)

**Analog:** tracked baseline `features/workspace-registry/src/model.rs`; tolerant-decode secondary analog `features/restore/src/draft_doc.rs:521-575`.

**Imports pattern** (lines 1-6):
```rust
use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::path::{HostPlatform, default_title, directory_key, normalize_directory, registrable};
```

**Version marker and entry decode** (lines 8-43):
```rust
/// Version marker written into each scope's `workspace-registry.v1` document. ...
pub const DOCUMENT_VERSION: &str = "workspace-registry.v1";

impl WorkspaceEntry {
    fn from_json(value: &Value) -> Option<Self> {
        let directory = value.get("directory")?.as_str()?.to_owned();
        if directory.trim().is_empty() || directory.contains('\0') {
            return None;
        }
        let title = value.get("title")?.as_str()?.to_owned();
        let order = value.get("order")?.as_f64().filter(|v| v.is_finite())?;
        let created_at = value.get("createdAt")?.as_f64().filter(|v| v.is_finite())?;
        // Damaged `removedAt` (wrong type or non-finite) is treated as absent instead of dropping
        // the record: the rest of the entry is recoverable (REG-04).
        let removed_at = value
            .get("removedAt")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite());
        Some(Self { directory, title, order, created_at, removed_at })
    }
```
Follow: per-record `Option` rejection only for missing/invalid required fields; damaged optional `removedAt` becomes `None` instead of dropping the entry. No `unwrap`/`expect`/panic in decode.

**Tolerant document decode — current baseline and G1 change** (lines 101-149):
```rust
fn decode(value: &Value, platform: Option<HostPlatform>) -> Self {
    let mut entries: Vec<WorkspaceEntry> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for raw in value.get("entries").and_then(Value::as_array).into_iter().flatten() {
        let Some(entry) = WorkspaceEntry::from_json(raw) else { continue; };
        if let Some(platform) = platform {
            if !registrable(&entry.directory, platform) { continue; }
            let key = directory_key(&entry.directory, platform);
            if key.is_empty() || seen.contains(&key) { continue; }
            seen.push(key);
        }
        entries.push(entry);
    }
    let scroll_top = value.get("scrollTop").and_then(Value::as_f64)
        .filter(|v| v.is_finite() && *v >= 0.0).unwrap_or_default();
    let expanded = value.get("expanded").and_then(Value::as_object)
        .into_iter().flatten()
        .filter(|(_, value)| value.as_bool() == Some(true))
        .map(|(key, _)| (key.clone(), true)).collect();
    let version = value.get("version").and_then(Value::as_str)
        .filter(|v| !v.is_empty())
        .map_or_else(|| DOCUMENT_VERSION.to_owned(), str::to_owned);
    Self { entries, scroll_top, expanded, version }
}
```
**G1 required adjustment (REG-01):** normalize the decoded `directory` only in the platform-aware branch, preserving D-05 (invalid records filtered before `seen`; first valid record wins) and D-03 (never drop recoverable data):
```rust
// Proposed shape for model.rs:110-123
let Some(mut entry) = WorkspaceEntry::from_json(raw) else { continue; };
if let Some(platform) = platform {
    if !registrable(&entry.directory, platform) { continue; }
    let directory = normalize_directory(&entry.directory, platform);
    let key = directory_key(&directory, platform);
    if key.is_empty() || seen.contains(&key) { continue; }
    seen.push(key);
    entry.directory = directory;
}
entries.push(entry);
```
Keep `from_json` (lines 91-93) as the documented platform-less raw variant (A2); only `from_json_for` (lines 95-99) applies platform normalization/dedup. Do not change `to_json` version output (lines 151-158 fixed `DOCUMENT_VERSION`).

**Tolerant-decode analog** (`features/restore/src/draft_doc.rs:521-541`, tracked):
```rust
pub fn decode(d: &Value) -> Decoded {
    let text = d.as_str().or(d["text"].as_str()).unwrap_or_default().to_owned();
    let pills = d["pills"].as_array().into_iter().flatten()
        .filter_map(|p| Some((p[0].as_u64()? as usize..p[1].as_u64()? as usize, p[2].as_str()?.to_owned())))
        .filter(|(r, _): &(Range<usize>, String)| r.start < r.end)
        .collect();
```
Use this style (`as_array`/`as_object` + `into_iter().flatten()`, `filter_map`, per-field filters) for any decode additions — never all-or-nothing `serde_json::from_value::<T>`.

**Pure mutation contract — do not alter semantics:**
- `register` (lines 211-258): unregistrable -> `RegisterResult::default()`; existing visible -> `changed: false`; existing removed -> clears `removedAt`, `changed: true`; new entry gets `default_title`, appended order after every record including removed.
- `remove` locked ADR (lines 260-281): early-return `false` before touching `expanded` for unregistrable/absent/repeat; only first visible match sets `removedAt` and removes its own normalized key:
```rust
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    if !registrable(directory, platform) { return false; }
    let key = directory_key(directory, platform);
    let Some(index) = self.entries.iter().position(|entry| {
        entry.removed_at.is_none() && directory_key(&entry.directory, platform) == key
    }) else { return false; };
    let removed_at = if now_ms as f64 >= 0.0 && (now_ms as f64).is_finite() { now_ms as f64 } else { 0.0 };
    self.entries[index].removed_at = Some(removed_at);
    self.expanded.remove(&key);
    true
}
```
- `rename` (lines 283-298): `trim()`, reject empty, `find`, reject unchanged title, update only `title`; no uniqueness check:
```rust
let title = title.trim();
if title.is_empty() { return false; }
let key = directory_key(directory, platform);
let Some(index) = self.find(&key, platform) else { return false; };
if self.entries[index].title == title { return false; }
self.entries[index].title = title.to_owned();
true
```
- `apply_order` (300-328), `adopt_directory` (330-356), `set_scroll_top`/`set_expanded` (358-376), `visible` deterministic sort + tie-breakers (176-194), `sanitize_scroll` (385-387): keep existing behavior; only touch if required by the gap fixes.

**Error handling / validation pattern:** all fallible inputs return `bool` / `RegisterResult` / `Option`; invalid values sanitize to defaults (`scrollTop` finite && >= 0; finite numbers; `registrable` rejects empty/whitespace/NUL/relative). No panics in decode/mutations.

---

### `packages/desktop/features/workspace-registry/src/path.rs` (utility, pure transform)

**Target baseline:** `features/workspace-registry/src/path.rs` (untracked new working-tree file, not a mirror). **Tracked analogs:** `crates/opencode-kit/src/path.rs` and `crates/opencode-kit/src/servers/fs.rs`.

**Module doc — G3 known-limitations wording** (path.rs lines 1-6, currently):
```rust
//! Directory identity for the workspace registry (REG-02).
//!
//! A registry row is keyed by the normalized local directory string, never by project or
//! repository identity. Normalization is deliberately syntactic: no filesystem lookups, symlink
//! resolution, Windows 8.3 expansion, or case folding (POSIX paths stay case-sensitive).
```
Append an explicit sentence (doc-only, no behavior change): symlink/8.3/case-insensitive filesystem aliases may yield two separate rows and are not silently merged (REG-02 known limitation).

**Platform + normalization pattern** (lines 7-43):
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HostPlatform { Win32, Darwin, Linux }

impl HostPlatform {
    pub fn current() -> Self {
        if cfg!(target_os = "windows") { Self::Win32 }
        else if cfg!(target_os = "macos") { Self::Darwin }
        else { Self::Linux }
    }
}

pub fn normalize_directory(raw: &str, platform: HostPlatform) -> String { ... }
pub fn directory_key(raw: &str, platform: HostPlatform) -> String {
    normalize_directory(raw, platform)
}
```
`registrable` (lines 45-72) rejects empty/whitespace/NUL; Win32 accepts drive-absolute `X:/` (or bare `X:`) and UNC `//server/share`; POSIX requires leading `/`. `default_title` (lines 74-105) yields last segment, `/`, `C:`, or UNC last segment (D-04). `normalize_win32` (132-171) folds `\` -> `/`, uppercases drive letter, preserves `C:/` root and `//` UNC; `normalize_posix` (107-130) preserves case and collapses duplicate `/`. Keep all of these; do not `std::path::Path`, `PathBuf`, `canonicalize`, or any filesystem call.

**Tracked analog — root/basename semantics** (`crates/opencode-kit/src/path.rs:14-23`):
```rust
pub fn basename(path: &str) -> &str {
    let path = trim(path);
    let root = root_len(path);
    if path.len() <= root {
        return if unc(path) { path[2..].rsplit(SEPARATORS).next().unwrap_or(path) } else { path };
    }
    path[root..].rsplit(SEPARATORS).next().unwrap_or(path)
}
```
Also `drive`/`unc`/`root_len` (`path.rs:463-489`) show the repo's existing syntactic drive/UNC detection pattern.

**Tracked analog — slash collapse / drive root** (`crates/opencode-kit/src/servers/fs.rs:420-442`):
```rust
fn normalize(input: &str) -> String {
    let value = input.replace('\\', "/");
    let collapse = |s: &str| {
        let mut out = String::with_capacity(s.len());
        for c in s.chars() { if !(c == '/' && out.ends_with('/')) { out.push(c); } }
        out
    };
    if value.starts_with("//") && !value.starts_with("///") {
        return format!("//{}", collapse(&value[2..]));
    }
    collapse(&value)
}
fn normalize_drive(input: &str) -> String {
    let value = normalize(input);
    if is_drive(&value) { format!("{value}/") } else { value }
}
```
Analog only for syntactic technique; registry `path.rs` must stay `HostPlatform`-explicit and POSIX case-sensitive (do not copy picker-specific behavior blindly).

---

### `packages/desktop/features/workspace-registry/src/lib.rs` (library root, request-response/event-driven)

**Target baseline:** `features/workspace-registry/src/lib.rs` (untracked new working-tree file, not a mirror). **Tracked analogs:** `features/projects/src/lib.rs`, `features/tips/src/lib.rs`.

**Crate root pattern** (lib.rs lines 1-30, baseline):
```rust
//! Workspace Registry v2: local, directory-keyed workspaces for the custom sidebar layout.
//! ...
#![forbid(unsafe_code)]

pub mod dialog;
pub mod host;
pub mod model;
pub mod path;
pub mod project;
pub mod state;
pub mod time;
pub mod view;

mod actions;
pub use actions::*;

pub use host::{
    ContextMenuPick, OpenTabInfo, OpenTabKind, RegistrySession, RegistryStatus,
    WorkspaceRegistryHost, storage_key,
};
pub use model::{DOCUMENT_VERSION, RegisterResult, WorkspaceEntry, WorkspaceRegistry};
pub use path::{HostPlatform, default_title, directory_key, normalize_directory, registrable};
pub use state::State;
```
Tracked analog confirmation — `features/projects/src/lib.rs:9-16`:
```rust
#![forbid(unsafe_code)]

pub mod home;
pub mod host;
pub mod import;
pub mod jobs;
pub mod remote_picker;
mod seed;
```
and `features/tips/src/lib.rs:8-14` (`#![forbid(unsafe_code)]`, `pub mod queue;`, selective `pub use`).

**Story install / decode boundary** (lib.rs lines 46-52) — uses `from_json_for` with host platform:
```rust
pub fn install(host: &mut dyn WorkspaceRegistryHost, scope: ServerScope, value: &Value) {
    let doc = WorkspaceRegistry::from_json_for(value, host.host_platform());
    let state = host.registry_mut();
    state.scopes.insert(scope, ScopeState::new(Phase::Ready(doc)));
}
```
**Phase 1 scope for lib.rs:** no new architecture; if any change is needed, keep it to doc comment or re-export surface (e.g., `DOCUMENT_VERSION` already re-exported). Do not alter `poll`/hydration/persist semantics (lines 258-301) or `nav_order`/`unread_uids`/`reveal_uid` (lines 303-421), which are later-phase wiring already present. Keep non-generic `&mut dyn WorkspaceRegistryHost` boundary and `#![forbid(unsafe_code)]`.

**Baseline context (not an analog; untracked working tree, do not edit):** `features/workspace-registry/src/actions.rs:175-218` `apply_change` remains the single write gate (`changed` && `persists` && phase allows); `state.rs:11-40` explicit `Phase` machine. Model fixes must not add storage writes or bypass this gate.

---

### `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (component, event-driven Story)

**Analog:** tracked baseline `stories/shell/workspace_registry.rs`; tracked style analog `stories/shell/keycaps.rs`.

**Header / evidence framing** (lines 1-2, baseline):
```rust
//! Interactive Registry model and persistence document story. No story write reaches real storage:
//! fixture apps have `persists() == false`; the displayed JSON is the value a live host would save.
```
**G5:** make the label explicit in header/footer view text: model/Story evidence only — fixture in-memory (`persists() == false`), not real-host SQLite/localStorage persistence evidence (PLUGIN-07 / X-07).

**Imports** (lines 4-14):
```rust
use opencode_feature_workspace_registry::{
    HostPlatform, RegistryStatus, WorkspaceRegistry, directory_key, install, normalize_directory,
    time,
};
use opencode_kit::servers::ServerScope;
use rune::{El, col, text};
use serde_json::json;

use crate::App;
use crate::palette::Pal;
use crate::stories::{Story, Trigger, replay, stage};
```

**Variants + observability cell** (lines 16-28):
```rust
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
```
Keep the six variant names/order. **G4:** generalize `LAST_CHANGED` (or add a sibling cell) to record an operation label + `changed` so register/reuse/restore, rename (valid/trim-empty/unchanged/not-found/duplicate), reorder, fold, and scroll outcomes are visible. Existing trigger keys in use: `replay` plus `a,d,x,t,b,g,u,n,o,e,s`; avoid `j`/`k` (playground variant navigation) and collisions.

**Trigger pattern** (lines 30-73, representative):
```rust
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
        let Some(dir) = first_visible(s) else { LAST_CHANGED.set(Some(false)); return; };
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
    ...
];
```
`Trigger::key` returns the action's `bool` (`register/remove/rename/reorder/set_expanded/set_scroll_top` all return `bool`); capture it in the observability cell. Add triggers for rename trim-empty / unchanged / missing directory / duplicate title across two visible rows, register-reuse false and restore true with preserved title/order/createdAt, and scroll/fold; never assert.

**Tracked style analog** (`stories/shell/keycaps.rs:23-30, 100-102`):
```rust
const KEYS: &[Trigger] = &[
    replay(|_, _| ACTIVE.set(2)),
    Trigger { key: 'n', label: "Step highlighted row", run: step_row },
];
thread_local! {
    static ACTIVE: Cell<usize> = const { Cell::new(2) };
}
...
rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story { path: "Components/Keycaps", scene: |s| stage(s, view), knobs: &[], keys: KEYS, variants: VARIANTS },
]);
```

**Fixture helpers — neutral paths only** (lines 112-125):
```rust
fn sample(s: &App, leaf: &str) -> String {
    match s.host_platform() {
        HostPlatform::Win32 => format!("D:\\work\\{leaf}"),
        HostPlatform::Darwin | HostPlatform::Linux => format!("/work/{leaf}"),
    }
}
fn normalized(s: &App, leaf: &str) -> String {
    normalize_directory(&sample(s, leaf), s.host_platform())
}
```
Never introduce real user paths, env vars, logs, or credentials (PLUGIN-06; `private-strings` guardrail).

**Fixture construction** (lines 141-214) uses `reset(s)` -> `json!({...})` -> `install(s, scope, &value)`; variant 5 (Path boundaries, lines 199-209) currently seeds duplicate/trailing spelling plus relative/empty/blank entries and orphan expanded keys. **G2:** extend displayed evidence to cover Win32 `c:\work\` -> `C:/work`, `C:/` root + title `C:`, `\\server\share` -> `//server/share` + title `share`, POSIX `/` title `/`, POSIX case-distinct `/work/Alpha` vs `/work/alpha`, and (after G1) a unique unnormalized decoded entry showing normalized persisted spelling. Keep fixtures consistent with the current host platform because `from_json_for` filters by `HostPlatform`. **G5:** add/extend damaged fixture with whole-corrupt `expanded` (non-object -> `{}` fallback while `entries`/`scrollTop` survive; REG-04).

**View pattern** (lines 216-306): reads `s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY)` for active scope, renders `Visible rows`, `Persisted value` (includes `Last changed` + pretty `registry.to_json()`), `Path boundaries` (lines 291-300), relative time/status priority, storage keys. Update path-boundary text and last-operation line here; keep `col()`/`text()` layout and `serde_json::to_string_pretty(...).unwrap_or_default()` tolerance.

**Registration** (lines 308-310, unchanged):
```rust
rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story { path: "Workspaces/Registry", scene: |s| { reset(s); stage(s, view); }, knobs: &[], keys: KEYS, variants: VARIANTS },
]);
```
Story order entry `stories/order.rs:152` already contains `"Workspaces/Registry"`; keep it aligned (`tables-check`).

## Shared Patterns

### Pure model + gated persistence (do not regress)
**Source:** `model.rs` returns `bool`/`RegisterResult.changed`; `actions.rs:175-218` writes only when `changed` && `persists()` && phase ready (baseline context, untracked working tree, do not edit).
**Apply to:** all model decode/mutation changes. No storage writes or `to_json()` calls inside pure model methods.

### No tests / no assertions
**Source:** `packages/desktop/AGENTS.md:22-28`; `ARCHITECTURE.md:315` (arch-check Rule 7).
**Apply to:** Phase 1 changes — no `#[test]`, `#[cfg(test)]`, `tests.rs`/`*_tests.rs`, `tests/` dirs, mocks, snapshots, or assertions in the Story. Verification is commands + manual Story walkthrough only; no test/validation artifacts are added.

### Structural guardrails
**Source:** `packages/desktop/AGENTS.md:32-44`, `ARCHITECTURE.md:299-344`.
**Apply to:** all touched files — `#![forbid(unsafe_code)]` stays (`lib.rs:8`), every `.rs` file `<= 800` lines, zero cross-feature deps, no new third-party crates (feature manifest keeps only existing layer crates + Rune + `serde_json`), pinned Rune rev unchanged, per-window state in `StateSlots` (`WORKSPACE_REGISTRY`), no `struct App` fields, no `use crate::*;`, no `std::path`/fs in `path.rs`. Run from `packages/desktop`: `pwsh scripts/guardrails.ps1`.

### Tolerant decode / no panics
**Source:** `model.rs:22-43,101-149`; `features/restore/src/draft_doc.rs:521-575` (tracked analog).
**Apply to:** `model.rs` decode — per-record/per-field recovery via `Option`/`filter`/`unwrap_or_default`; missing/non-string/unknown `version` never blocks `entries`/`scrollTop`/`expanded` (D-02/D-03); invalid records filtered before duplicate `seen` bookkeeping (D-05).

### Evidence classification
**Source:** `.planning/phases/01-feature-crate-foundation-registry-model/01-CONTEXT.md`; `01-RESEARCH.md` §Validation; Story header lines 1-2.
**Apply to:** Story text and phase verification — label as model/Story evidence (in-memory fixture, `persists() == false`) vs build/check evidence; never claim real-host persistence evidence in Phase 1.

### Explicit state machines & determinism
**Source:** `packages/desktop/AGENTS.md:56-66`; existing `state.rs:11-40` `Phase` machine (preserve, do not edit).
**Apply to:** do not introduce implicit bool/timestamp state or new state machines; keep sorting tie-breakers deterministic (`model.rs:182-192`).

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| Automated tests / validation artifacts (`tests/`, `#[test]`, snapshots) | test | n/a | Deliberately not created: `packages/desktop/AGENTS.md` "No tests" and arch-check Rule 7; Phase 1 evidence is build/check output + manual Story walkthrough only |

All 4 target files have a direct baseline and/or tracked analog.

## Metadata

**Analog search scope:** `packages/desktop/features/`, `packages/desktop/crates/opencode-kit/src/`, `packages/desktop/apps/desktop/src/stories/`, `packages/desktop/AGENTS.md`, `packages/desktop/ARCHITECTURE.md`
**Files scanned:** 4 target files + 7 tracked analog/reference files (`features/restore/src/draft_doc.rs`, `features/annotations/src/line_comments/saved.rs`, `crates/opencode-kit/src/path.rs`, `crates/opencode-kit/src/servers/fs.rs`, `features/projects/src/lib.rs`, `features/tips/src/lib.rs`, `apps/desktop/src/stories/shell/keycaps.rs`)
**Tracking check:** tracked analogs confirmed with `git ls-files`; no gitignored mirror paths emitted. Target baseline files `features/workspace-registry/src/{path,lib}.rs` and `Cargo.toml` are new untracked working-tree files (not ignored); `model.rs` and `stories/shell/workspace_registry.rs` are tracked and modified.
**Pattern extraction date:** 2026-12-27

## PATTERN MAPPING COMPLETE

**Phase:** 1 - Feature Crate Foundation & Registry Model
**Files classified:** 4 (+1 manifest preserved)
**Analogs found:** 4 / 4
- Exact / baseline: `model.rs`, `stories/shell/workspace_registry.rs`
- Role-match: `path.rs`, `lib.rs`
- No analog (by design): test/validation artifacts are not added

**Key patterns identified:**
- Pure model returns `changed`/`RegisterResult`; decode/mutations never touch storage; `actions.rs` write gate stays authoritative.
- Tolerant per-record/per-field `serde_json::Value` decode with no panics; G1 normalizes decoded `directory` in `from_json_for` while preserving D-05 first-valid-wins.
- `path.rs` stays pure syntactic `HostPlatform` normalization (no `std::path`/fs); add crate-local doc note for alias limitation (G3).
- Story remains an in-memory (`persists() == false`) interactive fixture with neutral paths, six variants, `Trigger::key` + `thread_local!` observability; no assertions/tests.
- Structural/safety constraints: `#![forbid(unsafe_code)]`, <=800 lines, no new deps, no later-phase wiring edits, evidence classes labeled separately.

Ready for planning.
