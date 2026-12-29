---
phase: 02-custom-sidebar-layout-mode-navigation-surface
plan: "01"
subsystem: desktop-feature-settings-navigation
tags:
  - rust
  - rune
  - settings
  - navigation
  - workspace-registry
  - open-tabs-strip
  - guardrails
requires:
  - phase: 01-feature-crate-foundation-registry-model
    provides: "WorkspaceRegistry model, path identity helpers, tolerant decode, locked remove no-op semantics, and Workspaces/Registry model Story"
provides:
  - "Retained Phase 2 baseline patched for G1-G6: settings pick_mode layout-before-open order, home_search/uses_drafts_section reverted to recent_list only, Registry draft-title refresh in composer, Registry scroller gutter in registry stamp, closing-tab filter and loaded-title projection in open-tabs snapshot, and registry-list-content wrapper in every list branch"
  - "Settings General Layout third card Custom sidebar / 自定义侧边栏 with distinguishable folder+indented-session preview, keyboard focus/selection parity, settings search discoverability, and Registry mode entering vertical sidebar with sidebar expanded from both Tabs and Sessions collapsed"
  - "Custom sidebar A-1 vertical compact Open tabs strip as first list section, active highlight, blank-draft visibility, draft title refresh, official open-tab activation without creating sessions, and strip + empty / both-empty / rows list states inside registry-scroll > registry-list-content"
  - "Exhaustively audited NavSurface::Registry dispatch, Registry sidebar region inputs (including scroller gutter), Phase 2 adapter boundary documentation, and en/zh i18n copy coverage; no automated tests under packages/desktop"
affects:
  - "03-registry-sidebar-interactions-persistence"
  - "04-session-projection-status-relative-time"
  - "05-retained-scope-acceptance-hist-regression"
actuals:
  tokens: 12360
  tasks: 3
  commits: 2
plan_head_before: 9eb7332c3ed1137e2668bda072d0e1542ea5daca
plan_head_after: 24881d6419d9d8d98c4c670c21a6cb705dd1b25b
tech-stack:
  added: []
  patterns:
    - "Settings pick_mode persists only newNavigation.mode, switches layout via sync_tab_layout, then opens a collapsed sidebar only when entering Registry from another mode"
    - "Registry open-tabs snapshot filters active-server, tab_visible, and strip_motion::closing tabs, preserves official pinned/section/remaining order, dedupes by official tab UID, and leaves empty saved titles for the feature's rune.session.untitled fallback"
    - "Registry list always renders inside registry-scroll > registry-list-content, with Open tabs strip first when present and empty state/bottom add row composed inside the same column"
    - "Registry region stamp includes the active-scope Registry scroller gutter boolean alongside narrow tracked/version/session/stamp inputs without streaming content hashes or new wakeups"
key-files:
  created:
    - packages/desktop/apps/desktop/src/workspace/registry.rs
    - packages/desktop/features/workspace-registry/src/view.rs
  modified:
    - packages/desktop/features/settings/src/pages/sidebar_nav.rs
    - packages/desktop/features/settings/src/lib.rs
    - packages/desktop/apps/desktop/src/shell/tabs/actions.rs
    - packages/desktop/apps/desktop/src/shell/view/composer.rs
key-decisions:
  - "G1: pick_mode now calls change_settings -> sync_tab_layout -> conditional open_sidebar only for Registry entry from another mode, so opening a collapsed sidebar works from Tabs and Sessions while same-layout re-selection stays a no-op."
  - "G4: reverted home_search and uses_drafts_section to recent_list() only; Home search keeps official Tabs/Sidebar semantics and Registry retains all open drafts in A-1 instead of Sessions draft pruning/notification eligibility."
  - "Composer draft-title refresh includes Registry (NavSurface::Sessions | NavSurface::Registry), verified by typing in a new Registry draft and observing the A-1 row label change."
  - "G2/G3/G6: registry stamp hashes the active-scope scroller gutter; open_tab_info filters closing tabs and projects loaded session titles so empty saved titles fall back to rune.session.untitled; view.rs always wraps content in registry-list-content including both-empty."
  - "Adapter boundaries documented as Phase 4 follow-ups without behavior changes: HostPlatform::current(), session_rows root/non-archived/same-server filter, and open_session's official with_server + clear_home_search + open flow."
  - "mode_card.rs left unchanged: shared card builder focus/selection and shell-wide cx.web_focus() satisfy Return/Space activation for all three layout cards (A2 resolved without press_on_return)."
  - "Shift+F10/ContextMenu workspace-row menu relies on the existing on_secondary_press path (rune runtime secondary.rs handles Menu key and Shift+F10); no extra key handler added (A1 resolved)."
requirements-completed:
  - PLUGIN-01
  - PLUGIN-03
  - PLUGIN-04
  - PLUGIN-05
  - SET-01
  - SET-02
  - SET-03
  - SET-04
  - SET-05
  - SET-06
  - UI-01
  - VIS-03
  - X-01
  - X-04
  - REQ-layout-settings-entry
coverage:
  - id: D1
    description: "Settings Layout third Custom sidebar card, preview distinctness, normal/narrow alignment, settings search keywords/reveal, and persistence defaults"
    requirement: "SET-01, SET-02, SET-04, VIS-03, REQ-layout-settings-entry"
    verification:
      - kind: manual_procedural
        ref: "headless fixture --scene settings-preferences at 1200x860, 560x900, 420x900 (--snap/--tree)"
        status: pass
      - kind: manual_procedural
        ref: "headless fixture --scene settings --script typing custom sidebar / 自定义侧边栏 / workspace registry / 工作区 then Enter (--tree result0=Layout, new-navigation-mode row present)"
        status: pass
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-settings --offline && pwsh scripts/guardrails.ps1"
        status: pass
    human_judgment: true
    rationale: "Visual card alignment/preview and search reveal were observed through headless Story/fixture captures and code audit; packages/desktop forbids automated UI tests and no real-host restart is claimed in Phase 2."
  - id: D2
    description: "Selecting Custom sidebar switches vertical layout before opening collapsed sidebar (G1), restores official Tabs/Sessions views on switch-away, and re-enters Registry on switch-back"
    requirement: "SET-02, SET-03, PLUGIN-04"
    verification:
      - kind: manual_procedural
        ref: "headless fixture --scene settings --sidebar-closed --script tap new-nav-mode-registry + Escape (screenshot/tree show vertical Registry sidebar with Open tabs + empty state)"
        status: pass
      - kind: manual_procedural
        ref: "headless fixture --scene settings-sidebar-closed --script tap new-nav-mode-registry + Escape; and registry -> tabs -> registry script (tree: 8 open-tab rows + registry-empty; switch-away tree has 0 registry nodes and official titlebar tabs)"
        status: pass
      - kind: other
        ref: "code audit sidebar_nav.rs::pick_mode, lib.rs::change_settings/persist_settings_diff, new_navigation.rs parse/default"
        status: pass
    human_judgment: true
    rationale: "Layout/sidebar transitions were observed headlessly and audited in code; persisted-mode JSON and real-host restart retention are not claimed in Phase 2."
  - id: D3
    description: "Custom mode reuses official shell/top actions, keeps official narrow path, and renders A-1 vertical compact Open tabs strip with blank drafts, draft title refresh, strip+empty coexistence, and both-empty inside registry-list-content"
    requirement: "SET-05, SET-06, UI-01, X-01"
    verification:
      - kind: manual_procedural
        ref: "headless fixture --scene settings --sidebar-closed --script Registry + new + new (tree: strip rows include two blank drafts labeled New session while registry-empty remains; Open tabs heading/rule present)"
        status: pass
      - kind: manual_procedural
        ref: "headless fixture draft typing script (tree: draft strip row label becomes 'hello draft title'); strip click/Enter script (8 rows stay, target active fill #ffffff1a, focus moves to prompt)"
        status: pass
      - kind: manual_procedural
        ref: "headless fixture --size 600x800 Registry script (tree: narrow nodes present, 0 workspace-registry/registry-open-tabs nodes; screenshot shows official narrow Session/Changes/More layout)"
        status: pass
      - kind: other
        ref: "cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline"
        status: pass
    human_judgment: true
    rationale: "A-1 visuals/refresh/activation/narrow path were observed via headless fixture captures and code audit; no automated UI assertions and no real-host persistence evidence."
  - id: D4
    description: "NavSurface::Registry explicit dispatch, keyboard focus movement/activation, official UID nav_order dedupe, disabled multi-select/pinned numbering, and Registry stamp gutter inputs"
    requirement: "UI-01, PLUGIN-05, X-01"
    verification:
      - kind: manual_procedural
        ref: "headless fixture strip keyboard script (Tab focuses row1; Down/Down/Up/Home/End move focus to rows 2/3/2/1/8; Enter activates row8 active fill and returns focus to prompt)"
        status: pass
      - kind: other
        ref: "rg 'NavSurface' audit across shell/view, shell/tabs, selection, pinned split, composer, rows, sections, recently_closed; code audit nav_order/nav_current/nav_select/multi-select/shortcut suppression"
        status: pass
    human_judgment: true
    rationale: "Strip keyboard behavior was observed headlessly; empty fixture Registry has no workspace rows so workspace-row pointer/Shift+F10 menu observation is pending, with on_secondary_press/on_row_key verified by code audit."
  - id: D5
    description: "Thin projection adapter, zero Registry access when off, scoped hydration gate, en/zh copy parity, semantic tokens, and build/guardrail evidence"
    requirement: "PLUGIN-01, PLUGIN-03, X-04"
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-settings --offline && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline"
        status: pass
      - kind: other
        ref: "cd packages/desktop && pwsh scripts/guardrails.ps1 (14/14 passed) && pwsh scripts/web.ps1 -Check"
        status: pass
      - kind: other
        ref: "code audit registry_enabled gating, storage_key, hydrate_scope, drain_scroll/drain_picked, i18n en/zh keys, no hardcoded Chinese/hex"
        status: pass
    human_judgment: true
    rationale: "Build/check and guardrails passed; zero-access-when-off was observed via fixture trees in Tabs/Sessions and audited in code, but real-host persistence/scope-isolation acceptance is deferred to Phase 3/5."
duration: 19 min
completed: 2026-12-27
status: complete
---

# Phase 02 Plan 01: Custom Sidebar Layout Mode & Navigation Surface Summary

**Retained Phase 2 baseline patched for G1–G6: Custom sidebar settings entry, vertical layout/sidebar entry order, official predicate reverts, A-1 vertical compact Open tabs strip with draft refresh, Registry stamp gutter, closing-tab/title projection, and always-containerized Registry list, verified by headless Story/fixture captures, code audit, and build/check/guardrails.**

## Performance

- **Duration:** 19 min (pre-edit manifest at 2026-12-27T06:09:35Z to summary completion ~2026-12-27T06:28Z)
- **Started:** 2026-12-27T06:09:35Z
- **Completed:** 2026-12-27T06:28:30Z
- **Tasks:** 3 (Task 3 audit/verification, no source edits beyond Tasks 1–2)
- **Files modified/created:** 6 source files in scope plus this SUMMARY (`mode_card.rs` audited unchanged)

## Accomplishments

- Retained the existing uncommitted Phase 2 baseline (D-01) and applied only audited fixes: `pick_mode` now switches layout via `sync_tab_layout` before conditionally opening a collapsed sidebar when entering Registry from another mode (`change_settings → sync_tab_layout → open_sidebar`, G1); `home_search` and `uses_drafts_section` are back to `recent_list()` only (G4); `sidebar_shows_draft_title` includes `NavSurface::Registry` so draft typing refreshes the A-1 strip.
- `registry::stamp` now hashes the active-scope Registry scroller gutter boolean alongside the existing narrow tracked/version/session/stamp inputs (G2); `open_tab_info` filters closing tabs consistently with navigation and projects loaded session titles so empty saved titles reach the feature's `rune.session.untitled` fallback (G3); the adapter documents `HostPlatform::current()`, `session_rows` filtering, and `open_session` flow as accepted Phase 2 boundaries / Phase 4 follow-ups without adding business rules.
- `view.rs` always builds the `registry-list-content` column inside `registry-scroll` for every branch, including both-empty (G6); A-1 Open tabs strip remains a vertical compact first section with heading, 14pt EDIT/COMMENT icons, single-line auto-direction truncated titles, active `p.pressed` highlight, and trailing divider; strip + empty state coexist when rows are absent and tabs exist.
- Headless Story/fixture observations confirmed the third layout card, distinguishable folder+indented-session preview, normal/narrow alignment/wrap, settings search keywords/reveal, G1 open-sidebar from collapsed Tabs and Sessions, switch-away/switch-back, A-1 strip with saved tabs and blank drafts, draft title refresh, strip activation/keyboard navigation, narrow path preservation, and zero Registry nodes when mode is off.
- Code audits confirmed exhaustive `NavSurface::Registry` dispatch with Narrow precedence, official predicate retention/exclusion rationale, PLUGIN-01 zero Registry access when off plus scoped hydration gate, i18n en+zh parity, semantic tokens/no hardcoded Chinese/hex, and post-edit structural scope.

## Task Commits

Each source task was committed atomically (scoped files only; unrelated pre-existing working-tree modifications were left untouched):

1. **Task 1: End-to-end settings mode selection enters Custom sidebar and keeps official predicates intact** - `bf2d054214` (feat)
2. **Task 2: Refine Registry region stamp, A-1 projection, and list container for Phase 2 gaps** - `24881d6419` (feat)
3. **Task 3: Audit Phase 2 contracts and record Story/fixture and build/check evidence** - audit/verification only, no source commit

**Plan metadata:** created after this SUMMARY (see final docs commit).

## Files Created/Modified

| File | Lines (raw / non-blank) | Change |
|---|---:|---|
| `packages/desktop/features/settings/src/pages/sidebar_nav.rs` | 59 / 54 | `pick_mode` G1 ordering; Registry card entry retained |
| `packages/desktop/features/settings/src/lib.rs` | 783 / 735 | `home_search` reverted to `recent_list()`; `effective_tab_layout` Registry→Vertical retained |
| `packages/desktop/features/settings/src/mode_card.rs` | 159 / 144 | Audited unchanged (shared card builder + `cx.web_focus()` satisfy A2) |
| `packages/desktop/apps/desktop/src/shell/tabs/actions.rs` | 800 / 740 | `uses_drafts_section` reverted to `recent_list()`; `NavSurface::Registry` retained |
| `packages/desktop/apps/desktop/src/shell/view/composer.rs` | 750 / 720 | `sidebar_shows_draft_title` includes Registry |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | 461 / 423 | Stamp scroller gutter (G2), closing-tab filter + title projection (G3), boundary docs; newly tracked baseline file |
| `packages/desktop/features/workspace-registry/src/view.rs` | 753 / 730 | Always `registry-list-content` wrapper (G6); newly tracked baseline file (was 758 raw before edit) |

All touched files are ≤800 lines (`actions.rs` is exactly 800; guardrails arch-check reported 0 files >800).

## Model/Story and Fixture Observations (not real-host persistence evidence)

Headless native fixture/Story runs (`--fixture apps/desktop/assets/fixture.json`, `--snap`, `--tree`, `--script`) using neutral fixture data:

- **Stories discovered:** `cargo run -q -p opencode-desktop --offline -- --list-stories` contains `Settings/Page`, `Settings/Layout switch`, and `Workspaces/Registry`. `Workspaces/Registry` loaded its default Empty model-Story state (in-memory fixture, `persists() == false`; model semantics untouched); `Settings/Layout switch` rendered the Settings General page with the three cards and its existing S/T/L official-mode triggers.
- **Layout cards (SET-01/VIS-03):** `--scene settings-preferences` at 1200×860 showed three aligned 128pt cards: Tabs (selected, 2pt border + blue accent check badge), Sidebar, and Custom sidebar; Custom sidebar preview renders folder rows with indented session rows and is visually distinct from the top-tabs and plain list sketches. At 560×900 (`rows_wrap` active) cards stayed in one right-aligned row without overflow; at 420×900 they wrapped to two right-aligned rows (Tabs/Sidebar, then Custom sidebar) with full labels and no label squeeze.
- **Settings search (SET-04):** typing `custom sidebar`, `自定义侧边栏`, `workspace registry`, and `工作区` into the Settings search field and pressing Enter each produced `settings-result-0` = `Layout` and revealed the `settings-navigation-mode` row (`new-navigation-mode` rect visible, reveal state present in tree).
- **G1 from collapsed Tabs (SET-03):** `--scene settings --sidebar-closed` + script tap `new-nav-mode-registry` then Escape rendered vertical Registry sidebar: official top actions (New session, Home, Search, Automations), Open tabs heading + strip, empty state + Add local folder. Same from `settings-sidebar-closed` (Sessions collapsed): sidebar opened showing the Registry list.
- **Switch away / back (SET-03):** Registry → Tabs → Escape restored official top-tabs titlebar and removed all Registry nodes (`workspace-registry`/`registry-open-tabs`/`registry-open-tab` counts 0); Registry → Tabs → Registry → Escape rendered Registry again with 8 open-tab rows + `registry-empty`.
- **A-1 strip content/visibility (UI-01):** Registry mode showed active-server fixture saved session tabs in official rendered order with `COMMENT` icons, single-line truncated titles, active first row `p.pressed` highlight, `Open tabs` heading, and trailing 0.5pt divider. Tapping the sidebar New session action twice added two blank drafts that remained visible in the strip as rows labeled `New session` (draft fallback `command.session.new`) with the empty state still below (`registry-empty`) — strip + empty coexist and blank drafts are not pruned (G4 revert observed).
- **Draft title refresh:** typing `hello draft title` into a Registry-mode draft updated the strip row label to `hello draft title`, confirming `sidebar_shows_draft_title` Registry inclusion and A-1 refresh on draft title changes.
- **Strip activation/keyboard (UI-01):** Clicking a strip row left 8 rows (no server session created), moved active `#ffffff1a` fill to the clicked row. Keyboard script: Tab focused the first strip row; Down/Down/Up/Home/End moved focus to rows 2/3/2/1/8; Enter activated row 8 (active fill moved to it, focus returned to the prompt via the official open/focus flow).
- **Narrow path (SET-06):** At 600×800, Registry mode tree had `narrow` nodes and zero `workspace-registry`/`registry-open-tabs` nodes; screenshot showed the official narrow Session/Changes/More layout rather than the custom list.
- **Mode-off no Registry UI:** Tabs (`settings-preferences`) and Sessions (`settings-sidebar-closed`) trees contained zero `workspace-registry`, `registry-open-tabs`, `registry-empty`, or `registry-row-open-tab` nodes; Sessions tree retained `nav-*` / `sidebar-list` official nodes.
- **Third card keyboard focus/activation (A2):** Tab traversal reached the selected Tabs radio (roving group), arrow keys moved focus and auto-activated Tabs → Sidebar → Custom sidebar; final tree showed focus on `new-nav-mode-registry` with selected check and visible 2pt focus ring, and screenshot showed the Custom sidebar card selected with the Registry sidebar behind. `mode_card.rs` unchanged: all three cards share the same `card()` builder (`focusable(true)`, `focus_default(p)`, `focus_selected(checked)`, `on_press`); shell-wide `cx.web_focus()` (`shell/view/mod.rs:216`) makes Return activate focused controls with `on_press` and Space activates by default, matching the official card path.
- **Pending/not directly observed in fixture:** workspace rows in the real Registry shell (fixture registry is empty and the folder picker is not driven), including workspace-row click/Enter and Shift+F10/ContextMenu menu; G3 empty saved session title fallback (no empty-title saved tab in fixture). Both are covered by code audit below and recorded as pending observation, not claimed as runtime-observed.
- **Not performed:** live windowed interactive session, real-host native SQLite restart, Web localStorage reload, real server-scope isolation, remote-client cross-OS path check.

## Build/Check Evidence (separate from model/Story evidence)

All commands were run from the repository root with the explicit `cd packages/desktop && ...` prefix:

| Command | Outcome |
|---|---|
| `cd packages/desktop && cargo check -p opencode-feature-settings --offline` | PASS (`Finished dev profile`, Task 1) |
| `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | PASS (`Finished dev profile`) |
| `cd packages/desktop && cargo check -p opencode-desktop --offline` | PASS (`Finished dev profile`, 16 pre-existing warnings) |
| `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | PASS (exit 0) |
| `cd packages/desktop && cargo build -p opencode-desktop --offline` | PASS (`Finished dev profile`, 16 pre-existing warnings) |
| `cd packages/desktop && pwsh scripts/guardrails.ps1` | PASS 14/14 (arch-check: 40 features, 32 crates, 6 root files, 93/94 effective App fields, 0 cycles, 0 files >800, 0 `crate::*` wildcards; tables-check: 146 stories/146 ordered, 83 commands/83 slots, rune i18n 918 keys, plugin spec unchanged; dialog-size/text-clip/private-strings/motion-check/cursor-allow etc. 0 errors) |
| `cd packages/desktop && pwsh scripts/web.ps1 -Check` | PASS (`opencode-web` wasm32 check Finished; web clock 2083 files in 60 crates, no `std::time::Instant`/`SystemTime::now`) |
| `cd packages/desktop && cargo run -q -p opencode-desktop --offline -- --list-stories` | PASS; output includes `Workspaces/Registry`, `Settings/Page`, `Settings/Layout switch` |

No new automated tests were added. Pre-existing compiler warnings were not introduced or touched by this plan.

## Code-Audit Findings

### NavSurface dispatch (UI-01, PLUGIN-05)
- `NavSurface` has four variants (`Narrow`, `Sessions`, `Registry`, `Tabs`); `App::nav_surface()` returns `Narrow` first, then `Registry` explicitly, otherwise Sessions/Tabs (`shell/tabs/actions.rs:769-773`).
- Exhaustive match arms exist in `nav_order`/`nav_current` (`shell/tabs/actions.rs`), `visit_nav_uids`, `adjacent_nav_uid`, `commit_navigation` reveal, and `select_unread` (`shell/tabs/navigation.rs`), sidebar stamp/list (`shell/view/sidebar.rs`), selection model/mod (`selection/model.rs:144`, `selection/mod.rs:109,291`), pinned shortcut numbering (`pinned_area/split.rs:133` returns empty for Registry), and `active_main_tab_key` (`shell/view/mod.rs:782-783`). `composer.rs:164-169` includes Registry in `sidebar_shows_draft_title`.
- Equality-guarded official branches (`shell/navigation/list.rs`, `hide.rs`, `rows.rs`, `tabs/sections`, `tabs/recently_closed.rs`, `shell/view/sidebar.rs` action visibility) deliberately exclude Registry (Registry keeps top actions; official Sessions-only behavior does not leak into Registry; recently-closed falls to the `"new"` anchor).
- `registry::nav_order` emits active-server open-tab official UIDs first, then expanded workspace session UIDs, deduping every official UID to at most one entry; `focus_open_tab` calls `App::select_tab` (official tab activation); multi-select `enabled()` and `collect_items()` exclude Registry; pinned `owned_shortcut_uids` returns empty for Registry.

### Non-NavSurface predicate audit (PLUGIN-01/04/05)
- Reverted to official `recent_list()` only: `Settings::home_search()` (`features/settings/src/lib.rs:441-442`, consumed by `workspace/search/home_search.rs:84`) and `App::uses_drafts_section()` (`shell/tabs/actions.rs:432-434`, consumed by `open_draft_tab` and notifications eligibility).
- Deliberately retained Registry branches with rationale: `needs_inbox_requests` (`session/meta/status.rs:502-505`) for Registry row status/inbox projection; notification-click registry reveal (`workspace/system/notifications.rs:390-394`); sidebar snapshot `nav_recent_list_sidebar_shown` (`workspace/servers/adapter.rs:310-313`) so sidebar snapshots update while Registry is shown; `sidebar_shows_draft_title` includes Registry so A-1 draft titles refresh.
- Other `recent_list()`/`manual_list()` predicates (`customize.rs`, `subagents.rs`, `source/branches.rs`, `section_head.rs`, `pinned_area/split.rs recent flag`, `tabs/sections`) are equality-based and exclude Registry rather than treating it as Tabs or Sessions.

### PLUGIN-01 zero access when off & hydration gate (PLUGIN-03)
- `registry_enabled()` gates `hydrate_scope`, `sync_spelling`, and scroll restore in `features/workspace-registry/src/lib.rs:276-283`; `drain_scroll` checks `registry_enabled()` and active scope, writing only when `persists && phase.is_ready()` (`lib.rs:159-204`); `drain_picked` checks active scope and scope generation (`lib.rs:206-234`); folder-picker callback re-checks active scope and `registry_enabled()` (`actions.rs:317-325`).
- `hydrate_scope` implements `Waiting → Booted → BootedDirty → Ready` (`lib.rs:54-157`); `!persists()` inserts in-memory `Ready(default)` with no storage access; `apply_change`/`register_in` only write when Ready/BootedDirty and `persists()` (`actions.rs:87-131,175-218`); `storage_key` uses `workspace-registry.v1` for local and `<scope>\0workspace-registry.v1` for non-local (`host.rs:123-132`).
- `registry::view`/`registry::stamp` are reached only under `NavSurface::Registry` (`sidebar.rs:290,489`); default `new_navigation.mode` is `Tabs` and unknown/missing parses to `Tabs`; `pick_mode` changes only `new_navigation.mode` and `persist_settings_diff` writes only changed JSON keys (preserving `sidebar_sort` and other official fields).

### Registry stamp / X-01 and A-1 projection
- `registry::stamp` (`workspace/registry.rs:65-104`) hashes Registry slot cell/version, `nav_surface`, active server, tabs/route/settings/source versions, minute clock, drafts restore stamp, **active-scope Registry scroller gutter boolean** (`opencode_ui::scroller::gutter(&view::scroll_key(&scope)) > 0.0`), pins/sections versions, servers/runtime/home/owners versions, and `session_stamp`; it does not hash streaming transcript content and adds no timers, polls, or wakeups.
- `open_tab_info` (`workspace/registry.rs:355-390`) rejects other-server tabs, `!tab_visible`, and `strip_motion::closing`; saved session tabs project the loaded `session.title` even when empty/whitespace (so feature falls back to `rune.session.untitled`), using `tab.title` only when session metadata is absent; directory falls back to `tab.directory`; drafts keep `draft_title`. `open_tabs_snapshot` preserves pinned sessions/groups (including collapsed), section-listed tabs (including folded), then remaining tabs as safety net; dedupes by official tab UID; active from `current_tab_str()`.
- Adapter boundary documentation added only (no behavior change): `host_platform()` keeps `HostPlatform::current()` as Phase 2 limitation; `session_rows()` root/non-archived/same-server filter documented as accepted projection boundary with Phase 4 follow-up; `open_session()` documents Phase 4 delegation review.
- `view.rs` always places content in `registry-list-content` (`w_full().gap(3).pb(10)`) inside `registry-scroll` (`opencode_ui::scroller::scroller(scroll_key(&scope))`), appending strip when tabs exist, empty state when no visible rows, otherwise rows + expanded sessions + bottom add-folder row.

### X-04/VIS-03 i18n, tokens, and structure
- All `navigation.setting.mode.registry` / `.keywords` and `rune.registry.*` keys reference in touched views exist in both `en.json` and `zh.json` with matching placeholders; tables-check locale coverage passed; official keys (`command.session.new`, `rune.session.untitled`, etc.) unchanged; no hardcoded Chinese or color hex in components (greps only matched comments/citations).
- Components use semantic `Pal`/`kit` tokens (`p.bg_base`, `p.pressed`, `p.hover`, `p.border_muted`, `p.text/muted/faint`, `p.icon*`, status tokens), `Direction::Auto`, `mirror_in_rtl`, `focus_inset`/`focus_default`, reduced-motion branches; dialog code untouched and dialog-size guardrail passed; `#![forbid(unsafe_code)]` maintained; `struct App` 93/94 effective fields; no new deps; no automated tests.
- **Structural manifest audit:** pre-edit manifest (outside repo under temp) vs post-edit hashes shows only the 6 in-scope source files differ from the retained baseline (`sidebar_nav.rs`, `settings/lib.rs`, `tabs/actions.rs`, `composer.rs`, `workspace/registry.rs`, `workspace-registry/view.rs`); `mode_card.rs` and all other baseline/status files have identical hashes; no `Cargo.toml`/`Cargo.lock`, `packages/core`, Protocol, Server, TUI, pinned Rune rev, requirement docs/reference images, or unrelated official files changed. Remaining working-tree status count 92 vs 97 pre-edit reflects the 6 committed files (one previously clean, five previously modified/untracked).

## Explicitly Not Claimed in Phase 2

- **No real-host persistence/restart evidence:** no native SQLite full-exit restart, no Web localStorage reload, no real server-scope isolation, and no remote cross-OS path correctness claim (Phase 3/5 own real-host acceptance). Fixture/Story runs are in-memory (`persists() == false` where applicable) and are model/Story evidence only.
- **No automated tests** were added under `packages/desktop` (repository policy and Phase 2 locked decision); build/check, headless Story/fixture observations, and code audit are recorded as separate evidence classes and not upgraded into one another.
- **Pending observation items:** workspace-row shell interactions (click/Enter, Shift+F10/ContextMenu) and G3 empty-saved-session-title runtime rendering were not exercised by the empty fixture Registry; they are code-audited and should be observed in Phase 3/4 live/Story work.

## Deviations from Plan

None - plan executed exactly as written. Conditional items resolved without source change:
- `mode_card.rs` left unchanged because the shared card builder + shell `cx.web_focus()` satisfy keyboard/focus behavior (A2), confirmed by roving keyboard capture and code audit.
- Workspace-row key handling left unchanged because `on_secondary_press` is invoked by rune's `context_menu_key` for Menu/Shift+F10 and `on_row_key` covers arrows/Home/End (A1), confirmed by code audit.
- `registry::stamp` uses `&scroll_key(&scope)` borrow required by `gutter(&str)`; no semantic change.

## Issues Encountered

- `gsd_run` CLI was not available on PATH in this environment, so workflow state/roadmap/requirements updates were applied manually to mirror `roadmap.update-plan-progress`, `state.*`, and `requirements.mark-complete` actions; summary/planning commits use the same repo conventions.
- The fixture Registry is empty and the folder picker is not driven headlessly, so workspace-row shell interactions remain pending observation (documented above), while model `Workspaces/Registry` Story remains available.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Phase 2 plan 02-01 is complete; Phase 2 is ready for `/gsd-verify-work 2`.
- Phase 3 can proceed from the retained Registry sidebar baseline and persistence gate; real-host persistence/restart/scope-isolation acceptance remains the Phase 3/5 gate.
- Remember to keep `packages/desktop` free of automated tests and continue separating model/Story, build/check, and real-host evidence.

---

*Phase: 02-custom-sidebar-layout-mode-navigation-surface*
*Completed: 2026-12-27*

## Self-Check: PASSED

- Files verified present on disk: all 7 in-scope source files + `02-01-SUMMARY.md`.
- Commits verified ancestors of `HEAD`: `bf2d054214` (Task 1), `24881d6419` (Task 2).
