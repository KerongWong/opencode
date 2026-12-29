---
phase: 02-custom-sidebar-layout-mode-navigation-surface
verified: 2026-12-28T17:27:47Z
status: passed
score: 8/8 must-haves verified
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: passed
  previous_score: 8/8
  gaps_closed: []
  gaps_remaining: []
  regressions: []
decision_coverage:
  honored: 0
  total: 0
  not_honored: []
deferred:
  - truth: "Real-host persistence, full-exit/restart or localStorage reload, and real server-scope isolation evidence for Registry storage/gating"
    addressed_in: "Phase 3"
    evidence: "ROADMAP Phase 3 success criteria 5 early real-host persistence gate (native SQLite full exit/restart, Web localStorage reload, local + distinct non-local scope isolation); Phase 5 real-host evidence archive"
  - truth: "Live workspace-row pointer/keyboard/context-menu interactions and full theme/RTL/high-contrast/reduced-motion visual matrix"
    addressed_in: "Phase 5"
    evidence: "ROADMAP Phase 5 success criteria 1 and 4 retained-scope acceptance and separated three-class evidence archive; workspace-row lifecycle interactions are Phase 3 UI-02/UI-07/ACT-01..04 work"
covered_files:
  - .planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-01-PLAN.md
  - .planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-01-SUMMARY.md
  - packages/desktop/Cargo.lock
  - packages/desktop/Cargo.toml
  - packages/desktop/apps/desktop/Cargo.toml
  - packages/desktop/apps/desktop/src/dialogs/settings/mod.rs
  - packages/desktop/apps/desktop/src/exports.rs
  - packages/desktop/apps/desktop/src/kernel.rs
  - packages/desktop/apps/desktop/src/session/meta/status.rs
  - packages/desktop/apps/desktop/src/shell/nav/layout_state.rs
  - packages/desktop/apps/desktop/src/shell/tabs/actions.rs
  - packages/desktop/apps/desktop/src/shell/tabs/navigation.rs
  - packages/desktop/apps/desktop/src/shell/view/composer.rs
  - packages/desktop/apps/desktop/src/shell/view/mod.rs
  - packages/desktop/apps/desktop/src/shell/view/sidebar.rs
  - packages/desktop/apps/desktop/src/shell/view/sidebar/pinned_area/split.rs
  - packages/desktop/apps/desktop/src/shell/view/sidebar/selection/mod.rs
  - packages/desktop/apps/desktop/src/shell/view/sidebar/selection/model.rs
  - packages/desktop/apps/desktop/src/stories/order.rs
  - packages/desktop/apps/desktop/src/stories/shell/mod.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/workspace/mod.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/workspace/servers/adapter.rs
  - packages/desktop/apps/desktop/src/workspace/system/notifications.rs
  - packages/desktop/apps/desktop/src/workspace/windows/settings_sync.rs
  - packages/desktop/crates/opencode-i18n/locales/rune/en.json
  - packages/desktop/crates/opencode-i18n/locales/rune/zh.json
  - packages/desktop/features/settings/src/host.rs
  - packages/desktop/features/settings/src/lib.rs
  - packages/desktop/features/settings/src/mode_card.rs
  - packages/desktop/features/settings/src/new_navigation.rs
  - packages/desktop/features/settings/src/pages/sidebar_nav.rs
  - packages/desktop/features/settings/src/search/mod.rs
  - packages/desktop/features/workspace-registry/Cargo.toml
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/dialog.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/project.rs
  - packages/desktop/features/workspace-registry/src/row_view.rs
  - packages/desktop/features/workspace-registry/src/sessions.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/status.rs
  - packages/desktop/features/workspace-registry/src/time.rs
  - packages/desktop/features/workspace-registry/src/view.rs
covered_digest: "v4:sha256:25d96e962354cc12c2ff166f45e01d8eb0f6a6233481e1f89e5de35db8634732"
---

# Phase 2: Custom Sidebar Layout Mode & Navigation Surface Verification Report

**Phase Goal:** Users can enable the default-off "Custom sidebar / 自定义侧边栏" layout mode in settings, which persists as `newNavigation.mode = "registry"`, switches to the vertical sidebar shell with the current active server's Open tabs strip and an empty Registry list state, and leaves official Tabs/Sessions behavior and Registry storage untouched when disabled.
**Verified:** 2026-12-28T17:27:47Z
**Status:** passed
**Re-verification:** Yes — stale-fingerprint re-verification after Phase 3/4 work modified workspace-registry feature files and the desktop adapter/story. Phase 2-specific settings/shell/i18n code is unchanged since the prior verification (`b3a7c3de04`); the changed Registry feature/adapter/story code was re-audited and re-exercised headlessly and does not regress Phase 2 behavior (Phase 3/4 changes are additive).

## Goal Achievement

### Observable Truths

Must-haves merged from `02-01-PLAN.md` frontmatter and ROADMAP Phase 2 success criteria (plan must-haves add detail; they do not remove any roadmap criterion).

| #   | Truth | Status | Evidence |
| --- | ----- | ------ | -------- |
| 1 | Settings → Preferences → General → Layout shows the third card “自定义侧边栏” / “Custom sidebar” with the same group title, 128pt card size, selected/keyboard/focus behavior, and a clearly distinguishable `Sketch::Registry` folder+indented-session preview; settings search locates and reveals the layout row via configured keywords. | ✓ VERIFIED | Settings paths (`features/settings/**`, `search/mod.rs`, `rune/{en,zh}.json`) are unchanged since prior verification. Current code: `pages/sidebar_nav.rs:31-58` renders `NavMode::ALL` cards incl. `new-nav-mode-registry` with `Sketch::Registry`; `mode_card.rs:23,36-66,100-112,146-158`; `search/mod.rs:297-301`; `new_navigation.rs:9-15`; `rune/en.json:893-894` + `rune/zh.json:618-619` mode label/keywords (all registry keys present in both locales). Current headless `--scene settings-preferences --size 1200x860`: three `role="radio"` cards each 128pt wide (`680/818/956,225,128,78`) and focusable; registry card preview renders folder + indented session child structure (`body/sketch-box/sketch/list/#0..#3` with two children each). Prior narrow 560/420 wrap and search `custom sidebar` observations remain valid on the unchanged code. |
| 2 | Selecting Custom sidebar persists only `newNavigation.mode = "registry"`, maps `effective_tab_layout` to vertical sidebar geometry, switches layout before expanding a collapsed sidebar (Tabs/Sessions collapsed → Custom sidebar opens sidebar), restores official Tabs/Sessions views when switched away, retains Registry view state when switched back, and unknown/missing mode falls back to official Tabs default. | ✓ VERIFIED | Unchanged since prior verification: `pages/sidebar_nav.rs:16-25` (`change_settings → sync_tab_layout → conditional open_sidebar` only on entry); `features/settings/src/lib.rs:441-451,676-695` (`effective_tab_layout` Registry→Vertical; `persist_settings_diff` writes only changed top-level keys); `new_navigation.rs:9-15,214-265` (`NavMode` default Tabs, unknown parses to Tabs, `sidebarSort` preserved); `shell/nav/layout_state.rs:330-361`; `workspace/windows/settings_sync.rs:145-158`. Current headless run: `--scene settings --sidebar-closed` + script tap `new-nav-mode-registry` + Escape renders open sidebar `[0,0,248,800]` with Registry nodes (collapsed baseline was 8pt wide). Prior switch-away/back headless evidence remains valid on unchanged dispatch/settings code. |
| 3 | With Custom sidebar not selected, official sidebar, session list, Project state, settings fields, storage reads/writes, and shortcuts have zero behavior change and zero Registry reads/writes; `home_search` and `uses_drafts_section` use `recent_list()` only; required Registry status/notification/snapshot gates remain. | ✓ VERIFIED | Gates preserved after Phase 3/4 changes: `features/workspace-registry/src/lib.rs:374-382` `poll` early-returns when `!registry_enabled()` (one-time `clear_disabled_state` then `mode_enabled=false`, no subsequent reads); `actions.rs:40-42,94-96,189-191,260-264,325-327`; `dialog.rs:17,101`; Phase 4's `sessions.rs:388-391` `session_event` and `527-529` `session_reconnected` both return false unless `registry_enabled()` (adapter `workspace/registry.rs:163-218` is notification-only and never touches storage); `features/settings/src/lib.rs:441-443` `home_search` recent-list only; `shell/tabs/actions.rs:432-434` `uses_drafts_section` recent-list only; retained gates `session/meta/status.rs:504`, `workspace/system/notifications.rs:390-394`, `workspace/servers/adapter.rs:310-313`. Current headless mode-off baseline (`--scene settings-sidebar-closed`): 0 `workspace-registry`/`registry-open-tabs`/`registry-empty`/`registry-row-open-tab` nodes; official `sidebar-list` present. |
| 4 | Custom mode reuses official sidebar shell/top actions, replaces only list content, keeps official narrow path, returns to custom list at standard width, renders A-1 Open tabs strip as vertical compact first section with all active-server open drafts/saved tabs in official order, active highlight, strip+empty coexistence, both-empty inside `registry-list-content`. | ✓ VERIFIED | `shell/view/sidebar.rs:285-290,358,486-491` (unchanged; Registry selects `registry::view`/`stamp`, top actions shown); `workspace/registry.rs:337-387` (official pinned/section/remaining order, dedupe, active uid) and `462-502` (closing filter, empty-title projection); `features/workspace-registry/src/view.rs:50-183` (`registry-list-content` always wraps, strip when tabs exist, empty when visible empty, rows+add row otherwise), `250-324` (A-1 vertical strip: heading `rune.registry.openTabs`, 28pt rows, EDIT/COMMENT icons, `single_line_title`, `Direction::Auto`, active `p.pressed`, trailing rule); `row_view.rs` (session rows split out). Current headless: tree path `sidebar-list/workspace-registry/registry-scroll/workspace-registry-scroll:local-scroll-area/workspace-registry-scroll:local/#0/registry-list-content` contains `registry-open-tabs` (8 saved rows in official order, first active fill `#ffffff1a`), `registry-open-tabs-heading`, and `registry-empty` coexisting; strip row key `registry-row-open-tab:ses_...`. Narrow 600×800 current headless: 241 `narrow` path occurrences, 0 Registry nodes (`workspace-registry`/`registry-open-tabs`/`registry-empty`/`registry-list-content`), sidebar 8pt wide. |
| 5 | `NavSurface::Registry` is explicitly dispatched at every consumption point with Narrow precedence; visible/focus order is strip → workspace rows with expanded sessions; keyboard Up/Down/Home/End/Enter/Space and Shift+F10/ContextMenu work; `nav_order` dedupes official UIDs; `nav_current`/`nav_select_now`/`nav_select_uid` resolve official UIDs; multi-select/pinned shortcut numbering disabled; strip activation uses official focus/open without creating server sessions or writing Registry. | ✓ VERIFIED | Unchanged dispatch: `shell/tabs/actions.rs:11-18,769-799` (4 variants, Narrow first, Registry explicit, `nav_order` mapping + `without_closing`); `shell/tabs/navigation.rs:117-228,241-254,388-428` (visit/adjacent/reveal/select_unread, reveal calls `registry::reveal`); `shell/view/sidebar.rs:285-290,486-491`; `shell/view/mod.rs:775-783` (`registry-row-open-tab:{uid}` matches strip row key); `selection/mod.rs:106-111,288-292`; `selection/model.rs:140-145`; `pinned_area/split.rs:129-134` (Registry empty); `features/workspace-registry/src/lib.rs:460-552` (`nav_order` UID dedupe, `unread_uids`, `reveal_uid`); `view.rs:511-564` (`focus_order`, `on_row_key` Up/Down/Home/End, PressOnReturn/Space); strip `on_press` → `focus_open_tab` (`view.rs:300-305`) → adapter `App::select_tab` (`workspace/registry.rs:333-335`). Current headless strip activation: tap `registry-row-open-tab:ses_fx0003…` kept 8 rows, moved active fill (`#ffffff1a`) to clicked row, focus returned to `prompt`. |
| 6 | Registry sidebar region inputs remain narrow and correct: `registry::stamp` includes Registry state/version, nav surface, active server scope, tabs/route/settings/source versions, minute clock, drafts restore, pins/sections, session/status inputs, and the active-scope Registry scroller gutter; streaming or other-server changes do not rebuild whole list; no extra polling/wakeups; empty saved-session titles fall back to `rune.session.untitled`. | ✓ VERIFIED | `workspace/registry.rs:67-113` current stamp includes slot cell/version, `nav_surface`, active server, tabs/route/settings/source Tracked versions, drafts restore stamp, active-scope scroller gutter boolean (`view::scroll_key(&scope)`), pins/sections versions, servers/runtime versions; no transcript content hashes. Phase 4 narrowed the conditional parts: minute clock only when `has_visible_time_rows` (`state.rs:701-717`, expanded + cached session rows rendering relative time), `session_stamp` only when `has_expanded_rows` (`687-697`); the required inputs are present whenever they affect rendered output, and the conservative Phase 2 over-invalidation was tightened rather than widened. No idle polling added: `lib.rs:374-448` poll remains the single feature poll; Phase 4 keyed focus-restore wakes (`row_view.rs:24-25`, `state.rs` `SessionFocusRestore`) arm only inside a bounded 1.5s `PendingRestore` window after a focused row disappears and are canceled on mode-off/scope change. `workspace/registry.rs:481-493` projects loaded session titles even when empty so `view.rs:274`/`row_view.rs:70` fallback `rune.session.untitled` applies; closing tabs filtered in `open_tab_info` (`468-473`) consistent with navigation `without_closing`. |
| 7 | Thin object-safe `WorkspaceRegistryHost` adapter remains projection-only with per-scope hydration gate `Waiting → Booted → BootedDirty → Ready`, `persists=false` suppresses storage, stale-scope callbacks dropped, accepted adapter boundaries documented as Phase 4 follow-ups without new business rules. | ✓ VERIFIED | `host.rs:84-145` object-safe trait + `storage_key` (`workspace-registry.v1` local / `<scope>\0workspace-registry.v1` non-local); `lib.rs:64-179` hydration gate same 4 phases, `!persists()` installs in-memory Ready without storage; writes only `Ready && persists()` (`actions.rs:117-134,211-228`, `lib.rs:229-259`); stale scope/generation dropped (`lib.rs:189,280-285`, `actions.rs:260-264,351-355`). Adapter boundaries documented: `host_platform` (`workspace/registry.rs:29-35`), `open_session` (`323-326`), `session_rows` (`398-401`, now includes children/archived/closed-project rows and explicitly documents feature-owned UI-03 filtering per Phase 4 follow-up). No new `struct App` fields (guardrails 93/94). |
| 8 | New copy has en base + zh keys with no hardcoded Chinese/hex colors; semantic tokens/official primitives/RTL/reduced-motion preserved; files ≤800 lines, `struct App` unchanged ceiling, `StateSlots` used, no new third-party dependencies or automated tests; verification records model/Story, build/check, and code-audit evidence separately and makes no real-host persistence claim. | ✓ VERIFIED | All 27 `navigation.setting.mode.registry*` / `rune.registry.*` keys present in both `rune/en.json` and `rune/zh.json`; `rune/en.json:893-894`, `zh.json:618-619` keywords include `自定义侧边栏`, `自定义侧栏`, `工作区`, `custom sidebar`, `workspace registry`; `rg` for CJK characters and `#[0-9a-fA-F]{6}` in phase components returned no matches. Current file sizes: `tabs/actions.rs` 800, `workspace/registry.rs` 553, `view.rs` 642, `lib.rs` 552, `actions.rs` 734, `state.rs` 717, `sessions.rs` 789, `row_view.rs` 312, `settings/lib.rs` 783, `composer.rs` 750; all ≤800. `features/workspace-registry/Cargo.toml` adds only existing path/workspace crates + `serde_json`; no `#[test]`/`#[cfg(test)]`/test files found in Phase 2 paths; guardrails 14/14 passed (0 files >800, 0 tests, 93/94 App fields, pinned Rune unchanged). |

**Score:** 8/8 truths verified (0 present, 0 behavior-unverified)

**Reduced-scope/roadmap criteria mapping:** ROADMAP Phase 2 success criteria 1–5 are all covered by truths 1–8 (SC1→1/2, SC2→3, SC3→4, SC4→5/6, SC5→7/8).

### Deferred Items

Items not yet met but explicitly addressed in later milestone phases (not actionable Phase 2 gaps).

| # | Item | Addressed In | Evidence |
|---|------|-------------|----------|
| 1 | Real-host persistence/restart/localStorage and real server-scope isolation evidence for Registry storage/gating | Phase 3 | ROADMAP Phase 3 success criteria 5 early real-host persistence gate; Phase 5 real-host evidence archive |
| 2 | Live workspace-row pointer/keyboard/context-menu interactions and full theme/RTL/high-contrast/reduced-motion visual matrix | Phase 5 (UI interactions Phase 3) | ROADMAP Phase 5 success criteria 1 & 4; Phase 3 requirements UI-02/UI-07/ACT-01..04 |

### Advisory (New Scope, Unevidenced)

None — no new-scope findings were raised during this re-verification. The Phase 3/4 changes to Registry feature/adapter/story are additive and were exercised headlessly and audited against the Phase 2 invariants without regressions.

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `packages/desktop/features/settings/src/pages/sidebar_nav.rs` | Third layout card + G1 `pick_mode` ordering | ✓ EXISTS + SUBSTANTIVE + WIRED | 59 lines unchanged; renders `NavMode::ALL` cards incl. `new-nav-mode-registry`, `pick_mode` persists mode then `sync_tab_layout` then conditional `open_sidebar`. |
| `packages/desktop/features/settings/src/lib.rs` | `home_search` recent-only, Registry→Vertical layout mapping, settings persistence diff | ✓ EXISTS + SUBSTANTIVE + WIRED | 783 lines unchanged; `effective_tab_layout` Registry→Vertical; `home_search` recent_list only; `change_settings`/`persist_settings_diff` writes only changed keys. |
| `packages/desktop/features/settings/src/mode_card.rs` | Distinct `Sketch::Registry` preview and shared card behavior | ✓ EXISTS + SUBSTANTIVE + WIRED | 159 lines unchanged; `Sketch` has `Registry`; preview folder+indented sessions; shared 128pt/radius/focus/border logic; current headless cards verified. |
| `packages/desktop/apps/desktop/src/shell/tabs/actions.rs` | `NavSurface::Registry`, nav_order mapping, `uses_drafts_section` recent-only | ✓ EXISTS + SUBSTANTIVE + WIRED | 800 lines (≤800 guardrail); explicit match arms; `uses_drafts_section` recent_list only. |
| `packages/desktop/apps/desktop/src/shell/view/composer.rs` | `sidebar_shows_draft_title` includes Registry | ✓ EXISTS + SUBSTANTIVE + WIRED | 750 lines; `matches!(nav_surface, Sessions \| Registry)` at 168. |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | Thin adapter, stamp gutter, closing-tab/title projection, overlay feature registration | ✓ EXISTS + SUBSTANTIVE + WIRED | 553 lines; adapter implements `WorkspaceRegistryHost`; `stamp` includes gutter (96); `open_tab_info` closing/title (462-502); overlays gated by `registry_mode`; feature registered in `kernel.rs:259`. |
| `packages/desktop/features/workspace-registry/src/view.rs` | Registry list, strip, rows, container, keyboard/focus | ✓ EXISTS + SUBSTANTIVE + WIRED | 642 lines; `registry-list-content` always inside `registry-scroll` scroller; `open_tabs_strip`, `empty_state`, `workspace_row`, `add_folder_row`; headless tree keys verified. |
| `packages/desktop/features/workspace-registry/src/row_view.rs` + `sessions.rs` + `status.rs` | Phase 3/4 additive session-row rendering/event/cache/status helpers | ✓ EXISTS + SUBSTANTIVE + WIRED | 312/789/95 lines; session rows rendered from cached projection, event handling guarded by `registry_enabled()`; no fallback/static stubs. |
| `packages/desktop/features/workspace-registry/src/lib.rs` | Hydration gate, nav_order/unread/reveal, poll gating/cleanup | ✓ EXISTS + SUBSTANTIVE + WIRED | 552 lines; explicit Phase transitions, `registry_enabled` gates, `mode_enabled` cleanup; feature `#![forbid(unsafe_code)]`. |
| `packages/desktop/features/workspace-registry/src/{actions,dialog,host,project,state,time}.rs` | Feature rules, dialogs, host trait, projection, state machines, time | ✓ EXISTS + SUBSTANTIVE + WIRED | All present; feature manifest only existing workspace/path deps; no tests; no `std::fs`/`unsafe`; dialog views use `DialogSize::Normal`. |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | Registered `Workspaces/Registry` Story | ✓ EXISTS + SUBSTANTIVE + WIRED | Registered in `stories/order.rs:152` and `stories/shell/mod.rs:17`; `--list-stories` current binary includes `Workspaces/Registry`, `Settings/Page`, `Settings/Layout switch`. |
| `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json` | en base + zh keys for new copy, official keys unchanged | ✓ EXISTS + SUBSTANTIVE + WIRED | All registry/mode keys present in both locales; guardrails tables-check 14/14. |

### Key Link Verification

| From | To | Via | Status | Details |
| ---- | -- | --- | ------ | ------- |
| `features/settings/src/pages/sidebar_nav.rs` | `features/settings/src/host.rs` / `apps/desktop/src/shell/nav/layout_state.rs` | `pick_mode` → `change_settings` → `host.sync_tab_layout` → conditional `host.open_sidebar` | ✓ WIRED | Manual trace + `mod.rs` forwarding; current headless collapsed Tabs run opens sidebar (8→248). |
| `features/settings/src/lib.rs` | `apps/desktop/src/shell/tabs/actions.rs` | `home_search` and `uses_drafts_section` use `recent_list()` only | ✓ WIRED | `lib.rs:441-443` and `actions.rs:432-434`; mode-off baseline shows official `sidebar-list`. |
| `apps/desktop/src/shell/view/composer.rs` | `features/workspace-registry/src/view.rs` | `sidebar_shows_draft_title` includes Registry; draft title change refreshes strip | ✓ WIRED | `composer.rs:164-169`; strip reads live `open_tab_info` draft title (`workspace/registry.rs:475-479`). |
| `apps/desktop/src/workspace/registry.rs` | `features/workspace-registry/src/view.rs` | `open_tabs_snapshot` + `stamp` gutter + adapter DTO projection | ✓ WIRED | `stamp` line 96 references feature `scroll_key`; headless tree shows 8 strip rows and scroller gutter keys. |
| `features/workspace-registry/src/view.rs` | `crates/opencode-ui/src/scroller.rs` | `registry-scroll` outer key contains `opencode_ui::scroller::scroller(scroll_key(scope))` | ✓ WIRED | `view.rs:144-182`; headless path `registry-scroll` → `workspace-registry-scroll:local-scroll-area` / `…:local`. |
| `apps/desktop/src/shell/view/sidebar.rs` | `features/workspace-registry/src/lib.rs` / `view.rs` | `NavSurface::Registry` selects `crate::registry::{view,stamp}` and navigation helpers | ✓ WIRED | `sidebar.rs:285-290,486-491`; `tabs/actions.rs:769-799`; headless Registry view and mode-off absence verified. |
| `crates/opencode-i18n/locales/rune/en.json` | `crates/opencode-i18n/locales/rune/zh.json` | Matching `navigation.setting.mode.registry*` / `rune.registry.*` keys used via `t!` | ✓ WIRED | Both JSON files include all 27 registry keys; `t!` usages resolve; guardrails tables-check passes. |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| Settings layout cards | `NavMode::ALL` cards, selected `nav.mode`, search result entries | Official `NavMode` enum + `NavigationSettings` (`settings.v3`/fixture) → `mode_card` → settings tree | Yes (fixture/settings model; real persistence deferred) | ✓ FLOWING |
| Registry strip/list | `tabs` from `open_tabs_snapshot`, `visible` from `WorkspaceRegistry` scope doc, `rows` from `cached_sessions` | Official active-server open tabs + Registry document (`install`/hydration) + official session projection | Yes for in-memory/fixture model; storage persistence not claimed | ✓ FLOWING |
| Registry workspace/session rows | `entry.title/directory`, `RegistrySession.title/activity/status`, `now_minute_ms` | Adapter projects official sessions/status; view normalizes titles/renders rows; no stub/static fallback | Yes (fixture/Story; real-host gate deferred Phase 3/5) | ✓ FLOWING |

## Build/Check Evidence (independently re-run on current tree)

Run from `packages/desktop` working directory:

| Command | Result | Status |
| ------- | ------ | ------ |
| `cargo check -p opencode-feature-settings -p opencode-feature-workspace-registry -p opencode-desktop --offline` | `Finished dev profile` exit 0 (16 pre-existing warnings only) | ✓ PASS |
| `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | exit 0, no diagnostics | ✓ PASS |
| `pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 1.0s)`; arch-check 40 features/32 crates/6 root/93 checks/0 cycles/0 files >800/0 wildcards; file-size 0 errors; tables 146/146 stories, 63 locales vs 918 keys; private-strings 0 errors; dialog-size 0 errors; motion-check ok | ✓ PASS |
| `./target/debug/opencode-desktop.exe --list-stories` | exit 0; includes `Settings/Page`, `Settings/Layout switch`, `Workspaces/Registry` | ✓ PASS |

Prior verification additionally recorded `cargo build -p opencode-desktop --offline`, `pwsh scripts/web.ps1 -Check`, and `cargo check -p opencode-feature-settings --offline` at `fc150aea79`; those were not re-run here. Current-tree checks above compile the changed crates and pass guardrails.

## Model/Story & Headless Fixture Observations (current tree, not real-host persistence evidence)

Run with `./target/debug/opencode-desktop.exe --fixture apps/desktop/assets/fixture.json` and temporary scripts/tree output under the approved temp directory (`persists() == false` semantics; no real storage/restart claim):

| Behavior | Command / observation | Result | Status |
| -------- | --------------------- | ------ | ------ |
| Settings cards layout/preview | `--scene settings-preferences --size 1200x860 --tree` | Three 128pt `role=radio` cards (`new-nav-mode-tabs/sessions/registry`), focusable; Registry preview has folder + indented session structure | ✓ PASS |
| G1 collapsed Tabs → Registry | `--scene settings --sidebar-closed --script` tap `new-nav-mode-registry`, Escape | Sidebar `[0,0,248,800]`; tree contains `sidebar-list/workspace-registry/registry-scroll/workspace-registry-scroll:local-scroll-area/workspace-registry-scroll:local/#0/registry-list-content` with `registry-open-tabs` (8 saved rows in official order, first active fill `#ffffff1a`), `registry-open-tabs-heading`, `registry-empty` | ✓ PASS |
| Strip activation | same script + tap `registry-row-open-tab:ses_fx0003aaaaaaaaaaaaaaaaaa` | 8 rows remain; active fill `#ffffff1a` moves to clicked row; focused element `prompt` | ✓ PASS |
| Narrow path | same G1 script with `--size 600x800` | 241 `narrow` path occurrences; 0 `workspace-registry`/`registry-open-tabs`/`registry-empty`/`registry-list-content` nodes; sidebar 8pt wide | ✓ PASS |
| Mode-off no Registry UI | `--scene settings-sidebar-closed --tree` baseline | 0 `workspace-registry`/`registry-open-tabs`/`registry-empty`/`registry-row-open-tab` nodes; official `sidebar-list` present | ✓ PASS |

Prior headless observations for unchanged code (narrow card wrap at 560/420, settings search keywords/reveal, collapsed Sessions entry, switch-away/back, blank draft rows/draft-title refresh) remain valid because the corresponding settings/shell/tabs/composer/i18n files are unchanged since `b3a7c3de04`.

## Probe Execution

N/A — no probe scripts or probe-based verification criteria are declared for Phase 2.

## G1–G6 Gap Closure Verification

| Gap | Required fix | Evidence | Status |
| --- | ------------ | -------- | ------ |
| G1 | `pick_mode` switches layout before opening collapsed sidebar | `sidebar_nav.rs:16-25`; current headless collapsed Tabs opens sidebar (8→248) | ✓ FIXED |
| G2 | Registry stamp includes active-scope scroller gutter | `workspace/registry.rs:96`; tree shows `registry-scroll` / `workspace-registry-scroll:local-scroll-area` keys | ✓ FIXED |
| G3 | Closing-tab filter consistency and empty saved-session title fallback | `workspace/registry.rs:462-502`; `view.rs:274` / `row_view.rs:70` fallback `rune.session.untitled` | ✓ FIXED |
| G4 | Revert over-broad non-nav predicates; keep required gates; include composer Registry draft title | `settings/lib.rs:441-443`, `tabs/actions.rs:432-434`, `composer.rs:168`; retained gates `status.rs:504`, `notifications.rs:390-394`, `adapter.rs:310-313`; mode-off headless zero Registry nodes | ✓ FIXED |
| G5 | Thin adapter boundaries documented, no new business rules | `workspace/registry.rs:29-35,323-326,398-401`; `host.rs:84-145`; `lib.rs:64-179` | ✓ FIXED (documented boundary; Phase 4 followed up on projection) |
| G6 | `registry-list-content` wraps every list branch incl. both-empty | `view.rs:69-142,153-182`; headless tree shows `registry-list-content` inside scroller with strip/empty | ✓ FIXED |

## Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ----------- | ----------- | ------ | -------- |
| PLUGIN-01 | 02-01 | Default-off zero behavior/Registry access when not selected | ✓ SATISFIED | Settings default Tabs; `registry_enabled` gates (incl. Phase 4 `session_event`/`session_reconnected`); mode-off headless zero Registry nodes; predicate audit |
| PLUGIN-03 | 02-01 | Thin object-safe `WorkspaceRegistryHost` adapter, projection-only | ✓ SATISFIED | `host.rs` trait, `workspace/registry.rs` implementation, StateSlots slot; boundaries documented; no new App fields (93/94) |
| PLUGIN-04 | 02-01 | Official project/session/settings state semantics not changed; only SET-02 option | ✓ SATISFIED | Official branches preserved; default/unknown mode falls back Tabs; retained predicate rationale; i18n official keys unchanged |
| PLUGIN-05 | 02-01 | Minimal core touch surface; no copied official list/navigation | ✓ SATISFIED | Phase diff limited to registration/dispatch/settings/i18n/feature crate; guardrails 14/14; no core/protocol/TUI changes |
| SET-01 | 02-01 | Third 128pt “自定义侧边栏” / Custom sidebar card with preview/focus | ✓ SATISFIED | Current headless three 128pt radio cards, labels, distinct preview, selected state; `mode_card.rs` |
| SET-02 | 02-01 | Persist only `newNavigation.mode="registry"`, preserve `sidebar_sort`, unknown fallback Tabs | ✓ SATISFIED | `new_navigation.rs`; `settings/lib.rs` diff persistence; code audit |
| SET-03 | 02-01 | Enter vertical layout, expand collapsed sidebar, restore official views, retain Registry state | ✓ SATISFIED | Current headless G1; prior switch-away/back on unchanged dispatch; `pick_mode`/`settings_sync`/`layout_state` |
| SET-04 | 02-01 | Settings search keywords find/reveal layout row | ✓ SATISFIED | `search/mod.rs:297-301` + both locale keyword values; prior headless search → result `Layout` |
| SET-05 | 02-01 | Reuse official sidebar shell/top actions/width drag/collapse/peek/titlebar; replace only list | ✓ SATISFIED | `sidebar.rs` official shell (`show_actions` true for Registry; list arm Registry only); headless official actions present |
| SET-06 | 02-01 | Narrow path stays official; returns to custom list at standard width | ✓ SATISFIED | `nav_surface` Narrow precedence; current headless 600×800 zero Registry nodes + narrow path; standard width Registry list observed |
| UI-01 | 02-01 | Registry list content, A-1 strip, empty/rows states, keyboard/focus, no `Ungrouped`/fallback | ✓ SATISFIED | `view.rs` list/strip/empty/add row; current headless tree + strip activation; keyboard/context-menu code audit |
| VIS-03 | 02-01 | Card style/preview distinct, three cards align/wrap narrow | ✓ SATISFIED | Current headless 1200 width; prior 560/420 wrap on unchanged `group`/`card` code; preview structure distinct |
| X-01 | 02-01 | No whole-list rebuild on streaming/other server; bounded stamp; no idle polling/wakeups | ✓ SATISFIED | `stamp` narrow inputs incl. gutter; no transcript content hash; no new timers/polls; Phase 4 keyed focus wakes bounded/non-idle; IN-02/IN-03 advisories remain non-blocking |
| X-04 | 02-01 | en base + zh keys, no hardcoded Chinese, official keys unchanged | ✓ SATISFIED | All registry/mode keys in both locales; no CJK/hex in components; guardrails tables-check/private-strings pass |
| REQ-layout-settings-entry | 02-01 | Custom sidebar entry in Settings General Layout | ✓ SATISFIED | `sidebar_nav.rs` third card; current headless settings tree |

**Coverage:** 15/15 Phase 2 requirements satisfied (PLUGIN-01, PLUGIN-03, PLUGIN-04, PLUGIN-05, SET-01..06, UI-01, VIS-03, X-01, X-04, REQ-layout-settings-entry). Real-host persistence/restart/scope isolation remains explicitly deferred to Phase 3/5; no Phase 2 evidence is upgraded across classes.

### Decision Coverage

No trackable decisions in CONTEXT.md (GSD `check.decision-coverage-verify` skipped previously with `reason: "no trackable decisions"`, `total: 0`, `honored: 0`, `not_honored: []`).

### Test Quality Audit

N/A — `packages/desktop/AGENTS.md` forbids automated tests and Phase 2 (and later additive phases) added no `#[test]`, test files, mocks, snapshots, or CI test steps; guardrails zero-tests check passed. Verification relies on build/check, headless Story/fixture observations, and code audit as declared.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| Phase 2 touched paths | — | `TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/placeholder/empty return/console-log-only stubs | ℹ️ None | No debt markers or stub implementations found; component files use `t!` keys and semantic tokens; no hardcoded CJK/hex in components |
| Phase 2 touched paths | — | `#![forbid(unsafe_code)]` / `std::fs` / new tests / wildcard imports | ℹ️ None | Feature crate forbids unsafe; no filesystem access or automated tests; guardrails pass |
| `features/workspace-registry/src/lib.rs` | 105 | `unreachable!()` in `hydrate_scope` branch after phase match | ℹ️ Info (safe) | Phase is unchanged between two matches and `_` branch already returned; no malformed input panic path identified |

### Non-Blocking Review Advisories (remaining INFO findings)

| ID | File | Advisory | Disposition |
| -- | ---- | -------- | ----------- |
| IN-02 | `apps/desktop/src/shell/view/composer.rs:117-119` / `view.rs` | `sidebar_shows_draft_title` includes Registry but official `sidebar_draft_region` is not mounted in Registry; draft title edits can fall back to a full composer rebuild rather than isolated retained update | Non-blocking perf follow-up (draft title refresh behavior observed working) |
| IN-03 | `apps/desktop/src/workspace/registry.rs:67-113` | Registry stamp hashes coarse global Tracked versions, so unrelated session/server changes may over-invalidate Registry region | Non-blocking perf follow-up (conservative; no stale invalidation gap; Phase 4 tightened minute/session inputs) |
| IN-04 | `features/workspace-registry/src/view.rs:627-634` | Path-derived `default_title` fallback is now normalized through `single_line_title` in `display_fallback` for workspace rows; session row title fallback is normalized via `single_line_title` in `row_view.rs:70` | Follow-up hardening applied in later work; non-blocking |

### Human Verification Required

None required within Phase 2's declared evidence contract (model/Story/fixture + build/check + code audit; no automated tests). Real-host persistence/restart/scope-isolation observation and the full theme/RTL/high-contrast visual matrix are explicitly deferred to Phase 3 (early real-host persistence gate) and Phase 5 (retained-scope acceptance archive); pending workspace-row pointer/keyboard/context-menu interactions are deferred to Phase 3/4 live/Story work.

### Limitations & Evidence Class Separation

- **Build/check evidence (independently re-run at current working tree):** `cargo check` (settings + workspace-registry + desktop), feature clippy `-D warnings`, guardrails 14/14, and `--list-stories` all passed.
- **Model/Story evidence (independently re-run headless on current tree):** settings cards/preview, G1 collapsed-Tabs entry with strip+empty Registry sidebar, strip activation without row/session mutation, narrow path preservation, and mode-off absence were observed in-memory with neutral fixture data (`persists() == false` semantics where applicable). This is **not** real-host SQLite/localStorage persistence/restart evidence. Earlier settings-preferences narrow wrap/search, collapsed Sessions entry, switch-away/back and draft-title refresh observations remain valid on unchanged code.
- **Code-audit evidence:** NavSurface exhaustive dispatch, non-nav predicate audit, hydration/scope gating, stamp inputs (incl. Phase 4 conditional gating and bounded focus-restore wakes), adapter boundaries, i18n/token parity, and review fixes WR-01..04/IN-01 remain present on the current tree; `git diff b3a7c3de04..HEAD` and uncommitted changes are confined to workspace-registry feature/adapter/story/row files and do not alter Phase 2 settings/shell dispatch/settings/i18n contracts.
- **No real-host claim:** native SQLite full-exit restart, Web localStorage reload, and real local + distinct non-local server scope isolation remain Phase 3/5.
- **Pending observations:** empty fixture Registry does not drive workspace rows/folder picker, so workspace-row click/Enter, Shift+F10/ContextMenu, drag, and empty saved-session-title runtime rendering were not directly exercised headlessly; they are code-audited and explicitly deferred to Phase 3/4 live/Story work.
- **Documentation drift note (non-blocking):** `02-UI-SPEC.md` interaction contract text still mentions `open_sidebar` before `sync_tab_layout` in one sentence, while the approved PLAN/G1 fix and shipped code correctly order `change_settings → sync_tab_layout → open_sidebar`; behavior follows the corrected requirement.

### Gaps Summary

**No gaps found** for Phase 2 within its declared scope and evidence classes. Phase goal is achieved on the current on-disk codebase: settings card/search/persistence contract, default-off isolation, vertical shell/narrow reuse, `NavSurface::Registry` dispatch and navigation contract, A-1 vertical Open tabs strip, thin projection adapter, hydration/scope gating, en/zh copy, and guardrail constraints are all present, wired, and verified. Phase 3/4 changes to the Registry feature/adapter/story are additive and do not regress Phase 2 behavior; G1–G6 and review fixes CR-01/WR-01..04/IN-01 remain closed.

## Verification Metadata

**Verification approach:** Goal-backward (phase goal + ROADMAP success criteria + PLAN must-haves/requirements) re-run against current on-disk codebase
**Must-haves source:** `02-01-PLAN.md` frontmatter (8 truths, 7 artifacts, 7 key links) merged with ROADMAP Phase 2 success criteria and 15 requirement IDs
**Automated checks:** 4 build/check/guardrails/Story-list commands passed, 0 failed; 5 current headless fixture observations passed
**Probe execution:** N/A (no probes declared)
**Human checks required:** 0 within declared Phase 2 evidence classes (real-host/visual matrix deferred Phase 3/5)
**Re-verification trigger:** stale fingerprint — covered files changed by Phase 3/4 commits and uncommitted Phase 4 working-tree changes; re-verified with updated covered_files/covered_digest
**Source changes made:** none (verification only; no commit)
**Total verification time:** ~20 min

---
_Verified: 2026-12-28T17:27:47Z_
_Verifier: the agent (gsd-verifier)_
