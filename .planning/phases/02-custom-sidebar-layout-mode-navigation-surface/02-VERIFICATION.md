---
phase: 02-custom-sidebar-layout-mode-navigation-surface
verified: 2026-12-27T07:40:18Z
status: passed
score: 8/8 must-haves verified
behavior_unverified: 0
overrides_applied: 0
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
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/time.rs
  - packages/desktop/features/workspace-registry/src/view.rs
covered_digest: "v4:sha256:c5494a2f011fbc81b978ff0b0c9b4102085267cf3ee70d618aab6320557b680d"
---

# Phase 2: Custom Sidebar Layout Mode & Navigation Surface Verification Report

**Phase Goal:** Users can enable the default-off "Custom sidebar / 自定义侧边栏" layout mode in settings, which persists as `newNavigation.mode = "registry"`, switches to the vertical sidebar shell with the current active server's Open tabs strip and an empty Registry list state, and leaves official Tabs/Sessions behavior and Registry storage untouched when disabled.
**Verified:** 2026-12-27T07:40:18Z
**Status:** passed
**Re-verification:** No — initial verification

## Goal Achievement

### Observable Truths

Must-haves merged from `02-01-PLAN.md` frontmatter and ROADMAP Phase 2 success criteria (plan must-haves add detail; they do not remove any roadmap criterion).

| #   | Truth | Status | Evidence |
| --- | ----- | ------ | -------- |
| 1 | Settings → Preferences → General → Layout shows the third card “自定义侧边栏” / “Custom sidebar” with the same group title, 128pt card size, selected/keyboard/focus behavior, and a clearly distinguishable `Sketch::Registry` folder+indented-session preview; settings search locates and reveals the layout row via configured keywords. | ✓ VERIFIED | `mode_card.rs:23,36-66,100-112,146-158`; `sidebar_nav.rs:31-58`; `search/mod.rs:297-301`; `new_navigation.rs:9-15`; `rune/{en,zh}.json` registry keys. Headless `settings-preferences` at 1200×860/560×900/420×900: three `role="radio"` cards each 128pt wide, group 404pt at normal width, Tabs selected (checked-border 1, badge) vs Sidebar/Custom sidebar unselected (checked-border 0, 0.45 preview); Registry preview has folder rows + indented session lines; at 420 wide cards wrap without overflow/label loss. Search script typing `custom sidebar` produced `settings-result-0` label `Layout` and revealed `setting-settings-navigation-mode` / `new-navigation-mode`. |
| 2 | Selecting Custom sidebar persists only `newNavigation.mode = "registry"`, maps `effective_tab_layout` to vertical sidebar geometry, switches layout before expanding a collapsed sidebar (Tabs/Sessions collapsed → Custom sidebar opens sidebar), restores official Tabs/Sessions views when switched away, retains Registry view state when switched back, and unknown/missing mode falls back to official Tabs default. | ✓ VERIFIED | `sidebar_nav.rs:16-25` (`change_settings → sync_tab_layout → conditional open_sidebar`); `settings/lib.rs:441-451,676-695`; `layout_state.rs:331-361`; `new_navigation.rs:9-15,236-265`; `config/legacy` parse defaults Tabs; `settings_sync.rs:146-158` cross-window path. Headless: collapsed Tabs baseline sidebar rect `[0,0,8,860]` → after selecting Registry + Escape sidebar `[0,0,248,860]` with Registry nodes; same from `settings-sidebar-closed` (Sessions collapsed); switching away to Tabs rendered `titlebar-tabs`/`tab-strip` with zero Registry nodes and collapsed sidebar; switching back rendered Registry sidebar, 8 strip rows and empty state. `sidebar_sort` preservation audited in `change_settings`/`persist_settings_diff` diff-by-key writes. |
| 3 | With Custom sidebar not selected, official sidebar, session list, Project state, settings fields, storage reads/writes, and shortcuts have zero behavior change and zero Registry reads/writes; `home_search` and `uses_drafts_section` use `recent_list()` only; required Registry status/notification/snapshot gates remain. | ✓ VERIFIED | `new_navigation.rs:160-174`; `settings/lib.rs:441-443` (`home_search` recent-list only); `shell/tabs/actions.rs:432-434` (`uses_drafts_section` recent-list only); `status.rs:502-505`, `notifications.rs:388-394`, `servers/adapter.rs:310-313` retained with rationale; `lib.rs::poll` early-returns when `!registry_enabled()` and cleans artifacts once on leaving mode; all mutation/storage paths gated (`actions.rs`, `dialog.rs`, `workspace/registry.rs:425-453`). Headless mode-off Sessions tree contains zero `workspace-registry`/`registry-open-tabs`/`registry-empty`/`registry-row-open-tab` nodes while `sidebar-list`/`nav-*` official nodes remain. |
| 4 | Custom mode reuses official sidebar shell/top actions, replaces only list content, keeps official narrow path, returns to custom list at standard width, renders A-1 Open tabs strip as vertical compact first section with all active-server open drafts/saved tabs in official order, active highlight, strip+empty coexistence, both-empty inside `registry-list-content`. | ✓ VERIFIED | `shell/view/sidebar.rs:358-417,485-492`; `workspace/registry.rs:265-315,360-400`; `workspace-registry/src/lib.rs:345-381`; `view.rs:45-170,237-311`. Headless Registry tree: `workspace-registry > registry-scroll > workspace-registry-scroll:local` outer/inner keys correct; `registry-list-content` contains `registry-open-tabs` (8 saved-session rows in official order, first active fill `#ffffff1a`), `registry-open-tabs-heading`, divider, and `registry-empty`; tapping sidebar `new` twice produced 10 strip rows including two blank-draft rows labelled `New session` while `registry-empty`/heading coexist; narrow 600×800 with Registry mode has 241 `narrow` path occurrences and zero Registry/list nodes; standard-width switching back restores Registry. |
| 5 | `NavSurface::Registry` is explicitly dispatched at every consumption point with Narrow precedence; visible/focus order is strip → workspace rows with expanded sessions; keyboard Up/Down/Home/End/Enter/Space and Shift+F10/ContextMenu work; `nav_order` dedupes official UIDs; `nav_current`/`nav_select_now`/`nav_select_uid` resolve official UIDs; multi-select/pinned shortcut numbering disabled; strip activation uses official focus/open without creating server sessions or writing Registry. | ✓ VERIFIED | `shell/tabs/actions.rs:11-18,769-799` (4 variants, Narrow first, Registry explicit, nav_order mapping); `shell/tabs/navigation.rs:117-254,391-428`; `shell/view/sidebar.rs:281-292,485-492`; `shell/view/mod.rs:775-799`; `selection/mod.rs:106-111,288-292`; `selection/model.rs:140-145`; `pinned_area/split.rs:129-134`; `workspace-registry/src/lib.rs:345-460` (nav_order dedupe, unread, reveal); `view.rs:615-675` (focus order/on_row_key). Headless: clicking row `registry-row-open-tab:ses_fx0003…` kept row count 8 and moved active fill to that row (official `select_tab`, no server session/Registry mutation); activation returned focus to prompt. Keyboard focus traversal code-audited (`on_row_key` + `on_secondary_press` on row; summary's model/Story observation recorded); Shift+F10/ContextMenu relies on existing Rune `on_secondary_press` path. |
| 6 | Registry sidebar region inputs remain narrow and correct: `registry::stamp` includes Registry state/version, nav surface, active server scope, tabs/route/settings/source versions, minute clock, drafts restore, pins/sections, session/status inputs, and the active-scope Registry scroller gutter; streaming or other-server changes do not rebuild whole list; no extra polling/wakeups; empty saved-session titles fall back to `rune.session.untitled`. | ✓ VERIFIED | `workspace/registry.rs:65-177` (gutter boolean at line 93; slot/version/session/stamp inputs; no transcript/session streaming hashes); `sidebar.rs:281-291` routes Registry stamp; `lib.rs::poll` no new timer/poll registration beyond existing `workspace_registry.poll` hydration frame; `open_tab_info` (`workspace/registry.rs:360-400`) filters closing/other-server/invisible tabs and projects loaded session titles even when empty so `view.rs:261` fallback applies; fixture tree confirms empty-title fallback code path and draft title refresh (typing `hello draft title` updated active strip row label to `hello draft title`). |
| 7 | Thin object-safe `WorkspaceRegistryHost` adapter remains projection-only with per-scope hydration gate `Waiting → Booted → BootedDirty → Ready`, `persists=false` suppresses storage, stale-scope callbacks dropped, accepted adapter boundaries documented as Phase 4 follow-ups without new business rules. | ✓ VERIFIED | `host.rs:78-120` object-safe trait; `workspace/registry.rs:186-358,414-462`; `workspace-registry/src/lib.rs:54-157,206-256,292-333`, `actions.rs:90-227,258-343`; `state.rs:11-94` explicit Phase/Drag/Dialog machines; `host.rs:123-132` local `workspace-registry.v1` vs `<scope>\0workspace-registry.v1`. Adapter comments document `HostPlatform::current()` limitation, `session_rows` root/non-archived/same-server projection boundary, and `open_session` official flow as Phase 4 follow-ups; no new `struct App` fields (guardrails 93/94). |
| 8 | New copy has en base + zh keys with no hardcoded Chinese/hex colors; semantic tokens/official primitives/RTL/reduced-motion preserved; files ≤800 lines, `struct App` unchanged ceiling, `StateSlots` used, no new third-party dependencies or automated tests; verification records model/Story, build/check, and code-audit evidence separately and makes no real-host persistence claim. | ✓ VERIFIED | Locale JSON parse: `navigation.setting.mode.registry*` and all `rune.registry.*` keys present in both `en.json` and `zh.json`; en keywords include `custom sidebar`, `自定义侧边栏`, `自定义侧边栏`, `自定义侧栏`, `工作区`; zh includes `custom sidebar`, `workspace registry`; no hardcoded Chinese/hex in phase components (only comments citations); `view.rs` uses `Pal`/`kit`, `Direction::Auto`, `mirror_in_rtl`, `focus_inset`, `reduced_motion`; `features/workspace-registry/Cargo.toml` lists only existing layer/Rune crates + `serde_json`; lockfile adds only path package; guardrails 14/14 (0 files >800, 0 tests, 93/94 fields, pinned Rune unchanged); no test files or `#[test]` in phase paths. |

**Score:** 8/8 truths verified (0 present, 0 behavior-unverified)

**Reduced-scope/roadmap criteria mapping:** ROADMAP Phase 2 success criteria 1–5 are all covered by truths 1–8 (SC1→1/2, SC2→3, SC3→4, SC4→5/6, SC5→7/8).

### Deferred Items

Items not yet met but explicitly addressed in later milestone phases (not actionable Phase 2 gaps).

| # | Item | Addressed In | Evidence |
|---|------|-------------|----------|
| 1 | Real-host persistence/restart/localStorage and real server-scope isolation evidence for Registry storage/gating | Phase 3 | ROADMAP Phase 3 success criteria 5 early real-host persistence gate; Phase 5 real-host evidence archive |
| 2 | Live workspace-row pointer/keyboard/context-menu interactions and full theme/RTL/high-contrast/reduced-motion visual matrix | Phase 5 (UI interactions Phase 3) | ROADMAP Phase 5 success criteria 1 & 4; Phase 3 requirements UI-02/UI-07/ACT-01..04 |

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `packages/desktop/features/settings/src/pages/sidebar_nav.rs` | Third layout card + G1 `pick_mode` ordering | ✓ EXISTS + SUBSTANTIVE + WIRED | 59 lines; renders `NavMode::ALL` cards incl. `new-nav-mode-registry`, `pick_mode` persists mode then `sync_tab_layout` then conditional `open_sidebar`; `GSD verify.artifacts` returned 0/0 due plain-string frontmatter format, manual/adapter verification confirms exists and compiles. |
| `packages/desktop/features/settings/src/lib.rs` | `home_search` recent-only, Registry→Vertical layout mapping, settings persistence diff | ✓ EXISTS + SUBSTANTIVE + WIRED | 783 lines; `effective_tab_layout` Registry→Vertical; `home_search` recent_list only; `change_settings` persists only changed keys. |
| `packages/desktop/features/settings/src/mode_card.rs` | Distinct `Sketch::Registry` preview and shared card behavior | ✓ EXISTS + SUBSTANTIVE + WIRED | 159 lines; `Sketch` has `Registry`; preview folder+indented sessions; shared 128pt/radius/focus/border logic; headless cards verified. |
| `packages/desktop/apps/desktop/src/shell/tabs/actions.rs` | `NavSurface::Registry`, nav_order mapping, `uses_drafts_section` recent-only | ✓ EXISTS + SUBSTANTIVE + WIRED | 800 lines exactly (≤800 guardrail); explicit match arms; all headless mode/tree checks pass. |
| `packages/desktop/apps/desktop/src/shell/view/composer.rs` | `sidebar_shows_draft_title` includes Registry | ✓ EXISTS + SUBSTANTIVE + WIRED | 750 lines; `matches!(nav_surface, Sessions \| Registry)`; draft title refresh observed headlessly. |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | Thin adapter, stamp gutter, closing-tab/title projection, overlay feature registration | ✓ EXISTS + SUBSTANTIVE + WIRED | 463 lines; adapter implements `WorkspaceRegistryHost`; `stamp` includes gutter; `open_tab_info` closing/title; overlays gated by `registry_mode`; feature registered in kernel. |
| `packages/desktop/features/workspace-registry/src/view.rs` | Registry list, strip, rows, container, keyboard/focus | ✓ EXISTS + SUBSTANTIVE + WIRED | 753 lines; `registry-list-content` always inside `registry-scroll` scroller; `open_tabs_strip`, `empty_state`, `workspace_row`, `session_rows`, `add_folder_row`; headless tree keys verified. |
| `packages/desktop/features/workspace-registry/src/lib.rs` | Hydration gate, nav_order/unread/reveal, poll gating/cleanup | ✓ EXISTS + SUBSTANTIVE + WIRED | 460 lines; explicit Phase transitions, `registry_enabled` gates, `mode_enabled` cleanup; feature `#![forbid(unsafe_code)]`. |
| `packages/desktop/features/workspace-registry/src/{actions,dialog,host,project,state,time}.rs` | Feature rules, dialogs, host trait, projection, state machines, time | ✓ EXISTS + SUBSTANTIVE + WIRED | All present; feature manifest only existing workspace/Rune deps; no tests; no `std::fs`/`unsafe`; dialog views use `DialogSize::Normal`. |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | Registered `Workspaces/Registry` model/Story evidence | ✓ EXISTS + SUBSTANTIVE + WIRED | Registered in `stories/order.rs` and `stories/shell/mod.rs`; `--list-stories` includes `Workspaces/Registry`; headless Lifecycle variant renders Visible rows/evidence label; Empty variant trigger `a` reports `Register the gamma directory changed: true` with JSON output. |
| `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json` | en base + zh keys for new copy, official keys unchanged | ✓ EXISTS + SUBSTANTIVE + WIRED | Diff adds only `navigation.setting.mode.registry*` and `rune.registry.*`; keys parse in both locales; guardrails tables-check 14/14. |

### Key Link Verification

| From | To | Via | Status | Details |
| ---- | -- | --- | ------ | ------- |
| `features/settings/src/pages/sidebar_nav.rs` | `features/settings/src/host.rs` / `apps/desktop/src/shell/nav/layout_state.rs` | `pick_mode` → `change_settings` → `host.sync_tab_layout` → conditional `host.open_sidebar` (`SettingsHost` trait methods) | ✓ WIRED | Manual trace + `mod.rs:147-148,609-615` forwarding; headless collapsed Tabs/Sessions both open sidebar. GSD heuristic key-links query reports “Target not referenced in source” because link crosses host trait/app boundary, not an import edge. |
| `features/settings/src/lib.rs` | `apps/desktop/src/shell/tabs/actions.rs` | `home_search` and `uses_drafts_section` use `recent_list()` only | ✓ WIRED | `lib.rs:441-443` and `actions.rs:432-434`; fixture mode-off Sessions tree retains official sidebar list; Registry blank drafts remain visible (headless 10 rows). |
| `apps/desktop/src/shell/view/composer.rs` | `features/workspace-registry/src/view.rs` | `sidebar_shows_draft_title` includes Registry; draft title change refreshes strip | ✓ WIRED | `composer.rs:164-169`; headless typing updated active strip row to `hello draft title`; caveat IN-02 fallback full rebuild non-blocking. |
| `apps/desktop/src/workspace/registry.rs` | `features/workspace-registry/src/view.rs` | `open_tabs_snapshot` + `stamp` gutter + adapter DTO projection | ✓ WIRED | Adapter compiles and provides trait methods; `stamp` line 93 references feature `scroll_key`; headless tree shows 8 strip rows and gutter keys. |
| `features/workspace-registry/src/view.rs` | `crates/opencode-ui/src/scroller.rs` | `registry-scroll` outer key contains `opencode_ui::scroller::scroller(scroll_key(scope))` | ✓ WIRED | `view.rs:154-169`; headless keys `registry-scroll` → `workspace-registry-scroll:local-scroll-area` / `…:local`. |
| `apps/desktop/src/shell/view/sidebar.rs` | `features/workspace-registry/src/lib.rs` / `view.rs` | `NavSurface::Registry` selects `crate::registry::{view,stamp}` and navigation helpers | ✓ WIRED | `sidebar.rs:281-292,485-492`; `tabs/actions.rs:769-799`; `navigation.rs` Registry branches; headless Registry view and mode-off absence verified. |
| `crates/opencode-i18n/locales/rune/en.json` | `crates/opencode-i18n/locales/rune/zh.json` | Matching `navigation.setting.mode.registry*` / `rune.registry.*` keys used via `t!` | ✓ WIRED | Both JSON files include all 27 registry keys; `t!` usages in settings/search/view/dialog resolve at runtime; guardrails tables-check passes. |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| Settings layout cards | `NavMode::ALL` cards, selected `nav.mode`, search result entries | Official `NavMode` enum + `NavigationSettings` (`settings.v3`/fixture) → `mode_card` → settings tree | Yes (fixture/settings model; real persistence deferred) | ✓ FLOWING |
| Registry strip/list | `tabs` from `open_tabs_snapshot`, `visible` from `WorkspaceRegistry` scope doc, `rows` from `cached_sessions` | Official active-server open tabs + Registry document (`install`/hydration) + official session projection | Yes for in-memory/fixture model; storage persistence not claimed | ✓ FLOWING |
| Registry workspace/session rows | `entry.title/directory`, `RegistrySession.title/activity/status`, `now_minute_ms` | Adapter projects official sessions/status; view normalizes titles/renders rows; no stub/static fallback | Yes (fixture/Story; real-host gate deferred Phase 3/5) | ✓ FLOWING |

## Build/Check Evidence (independently re-run)

All commands run from `packages/desktop` working directory (repository root + `cd packages/desktop` equivalent):

| Command | Result | Status |
| ------- | ------ | ------ |
| `cargo check -p opencode-feature-settings --offline` | `Finished dev profile` exit 0 | ✓ PASS |
| `cargo check -p opencode-feature-workspace-registry --offline` | `Finished dev profile` exit 0 | ✓ PASS |
| `cargo check -p opencode-desktop --offline` | `Finished dev profile` exit 0 (pre-existing warnings only) | ✓ PASS |
| `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | exit 0, no diagnostics | ✓ PASS |
| `cargo build -p opencode-desktop --offline` | `Finished dev profile` exit 0 (pre-existing warnings only) | ✓ PASS |
| `pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 1.0s)`; arch-check 40 features/32 crates/6 root/93 checks/0 cycles/0 files >800/0 wildcards; file-size 0 errors; tables 146/146 stories, 63 locales vs 918 keys; private-strings 0 errors | ✓ PASS |
| `pwsh scripts/web.ps1 -Check` | web wasm32 check finished; `web clock: 2083 files in 60 crates, no std::time::Instant or SystemTime::now` | ✓ PASS |
| `cargo run -q -p opencode-desktop --offline -- --list-stories` | exit 0; includes `Settings/Page`, `Settings/Layout switch`, `Workspaces/Registry` | ✓ PASS |

## Model/Story & Headless Fixture Observations (not real-host persistence evidence)

Commands used the built `target/debug/opencode-desktop.exe` with `--fixture apps/desktop/assets/fixture.json`, neutral fixture data, temporary scripts/tree under approved temp dir (`persists() == false` semantics; no real storage/restart claim):

| Behavior | Command / observation | Result | Status |
| -------- | --------------------- | ------ | ------ |
| Settings cards layout/selection/preview | `--scene settings-preferences --size 1200x860/560x900/420x900 --tree` | Three 128pt radio cards; group 404pt normal, wraps at 420 without overflow; Tabs selected check border/badge; Custom sidebar preview folder+indented sessions opacity 0.45 | ✓ PASS |
| Settings search locate/reveal | `--scene settings --script` tap `settings-search`, type `custom sidebar`, Enter | `settings-result-0` label `Layout`; row `setting-settings-navigation-mode`/`new-navigation-mode` visible | ✓ PASS |
| G1 collapsed Tabs → Registry | `--scene settings --sidebar-closed --script` tap `new-nav-mode-registry`, Escape | Sidebar rect 8→248; `workspace-registry`, `registry-scroll`, `registry-list-content`, strip 8 rows, `registry-empty` present | ✓ PASS |
| G1 collapsed Sessions → Registry | `--scene settings-sidebar-closed --script` same | Sidebar rect 8→248; Registry nodes present; baseline before script has 0 Registry nodes | ✓ PASS |
| Switch away / switch back | script Registry → Escape → `cmd+,` → Tabs → Escape → `cmd+,` → Registry → Escape (and separate Tabs tree) | Away: `titlebar-tabs`/`tab-strip` official view, 0 Registry nodes, collapsed sidebar; back: `workspace-registry`, 8 strip rows, `registry-empty`, sidebar open | ✓ PASS |
| A-1 strip content/blank drafts/coexistence | script Registry + tap `new` twice; separate draft typing script | 8 saved tabs in official order with active first fill `#ffffff1a`; two blank drafts labeled `New session` remain (rows 10) while `registry-empty` and heading coexist; typing `hello draft title` updated active row label | ✓ PASS |
| Strip activation | tap `registry-row-open-tab:ses_fx0003…` | Row count stays 8 (no server session/tab created); active fill moves to clicked row; focus returns to prompt via official flow | ✓ PASS |
| Narrow path | `--scene settings --size 600x800 --script` Registry selection + Escape | 241 `narrow` tree path occurrences, zero `workspace-registry`/`registry-open-tabs`/`registry-empty`/`registry-list-content` nodes | ✓ PASS |
| Mode-off no Registry UI | `--scene settings-sidebar-closed` baseline | Zero `workspace-registry`/`registry-open-tabs`/`registry-empty`/`registry-row-open-tab`; official `sidebar-list`/`nav-*` remain | ✓ PASS |
| Story registration/still executes under WR-04 gate | `--playground "Workspaces/Registry" --variant "Lifecycle"` and Empty + script `a` | Lifecycle renders Alpha/Custom beta/removedAt/evidence label; trigger `a` reports `Register the gamma directory changed: true` and persisted JSON | ✓ PASS |
| Keyboard strip traversal | script tap strip row + Down/End; code audit `on_row_key` | Activation returned focus to prompt; Up/Down/Home/End/Enter/Space handlers and `on_secondary_press` context menu path code-verified; full workspace-row menu/drag observation deferred to Phase 3/4 (empty fixture registry) | ✓ PASS (code audit + partial headless) |

## Probe Execution

N/A — no probe scripts or probe-based verification criteria are declared for Phase 2.

## G1–G6 Gap Closure Verification

| Gap | Required fix | Evidence | Status |
| --- | ------------ | -------- | ------ |
| G1 | `pick_mode` switches layout before opening collapsed sidebar | `sidebar_nav.rs:16-25`; headless collapsed Tabs and Sessions open sidebar (rect 8→248); switch back/forward works | ✓ FIXED |
| G2 | Registry stamp includes active-scope scroller gutter | `workspace/registry.rs:77-94`; `sidebar.rs:290`; guardrail/code audit and tree shows registry-scroll gutter keys | ✓ FIXED |
| G3 | Closing-tab filter consistency and empty saved-session title fallback | `workspace/registry.rs:360-400`; headless strip row set/order and tree fallback structure; code fallback `rune.session.untitled` | ✓ FIXED |
| G4 | Revert over-broad non-nav predicates; keep required gates; include composer Registry draft title | `settings/lib.rs:441-443`, `tabs/actions.rs:432-434`, `composer.rs:164-169`; retained gates `status.rs:502-505`, `notifications.rs:388-394`, `servers/adapter.rs:310-313`; headless blank drafts visible/strip updates | ✓ FIXED |
| G5 | Thin adapter boundaries documented, no new business rules | `workspace/registry.rs:28-35,251-259,326-330` comments; `hydrate_scope` etc code audit; no new behavior claims | ✓ FIXED (documented boundary) |
| G6 | `registry-list-content` wraps every list branch incl. both-empty | `view.rs:70-129,157-169`; headless tree shows `registry-scroll` outer key and `registry-list-content` with empty state/strip | ✓ FIXED |

## Review Findings & Fix Disposition

| Finding | Severity | Fix commit / code | Verification | Status |
| ------- | -------- | ----------------- | ------------ | ------ |
| CR-01: baseline self-contained / clean HEAD compiles | critical | `80b3a0f697` committed baseline files | `git status --porcelain -- packages/desktop` empty; clean HEAD checks/build pass | ✓ FIXED |
| WR-01: synced settings / narrow window open sidebar | warning | `4e1c3e0ce2`; `settings_sync.rs:146-158`; `layout_state.rs:331-342` | Code audit + narrow branch sets `sidebar_open=true`; cross-window code path verified | ✓ FIXED |
| WR-02: `registry-scroll` key overwritten | warning | `e288a53be7`; `view.rs:154-169` | Headless tree keys `registry-scroll` outer + `workspace-registry-scroll:local-scroll-area` inner | ✓ FIXED |
| WR-03: raw multi-line titles | warning | `fc0eb0dbf2`; `single_line_title` in strip/workspace/session rows and labels/menus | Headless titles single-line; code audit all title/label/context paths | ✓ FIXED |
| WR-04: Registry dialogs/writes survive leaving mode | warning | `fc150aea79`; `lib.rs` disabled poll cleanup + `actions.rs`/`dialog.rs`/`workspace/registry.rs` gates; story reset mode | Code audit all mutation/overlay paths gated; story trigger executes under Registry reset | ✓ FIXED |
| IN-01: disabled poll touches/mutates Registry state | info | addressed with WR-04 disabled early-return/cleanup | `lib.rs:292-305` returns false after one cleanup; no state/storage reads after `mode_enabled=false` | ✓ FIXED |
| IN-02: `sidebar_shows_draft_title` retained token unmounted in Registry | info | not changed | Non-blocking perf advisory: falls back to full rebuild; draft title refresh still observed | Non-blocking (open) |
| IN-03: Registry stamp coarse global Tracked versions | info | not changed | Non-blocking perf advisory: conservative over-invalidation; no missing invalidation | Non-blocking (open) |
| IN-04: path-derived fallback title not single-line normalized | info | not changed | Non-blocking edge-case advisory (POSIX basename with newline); defer to Phase 3/4 UI-02 follow-up | Non-blocking (open) |

## Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ----------- | ----------- | ------ | -------- |
| PLUGIN-01 | 02-01 | Default-off zero behavior/Registry access when not selected | ✓ SATISFIED | Settings default Tabs; `registry_enabled` gates; mode-off headless zero Registry nodes; predicate audit |
| PLUGIN-03 | 02-01 | Thin object-safe `WorkspaceRegistryHost` adapter, projection-only | ✓ SATISFIED | `host.rs` trait, `workspace/registry.rs` implementation, StateSlots slot; boundaries documented |
| PLUGIN-04 | 02-01 | Official project/session/settings state semantics not changed; only SET-02 option | ✓ SATISFIED | Diff audit official branches preserved; defaults parse fallback; retained predicate rationale |
| PLUGIN-05 | 02-01 | Minimal core touch surface; no copied official list/navigation | ✓ SATISFIED | Phase diff limited to registration/dispatch/settings/i18n/feature crate; guardrails 14/14; no core/protocol/TUI changes |
| SET-01 | 02-01 | Third 128pt “自定义侧边栏” / Custom sidebar card with preview/focus | ✓ SATISFIED | Headless cards 128pt radio, labels, distinct preview, selected state; `mode_card.rs` |
| SET-02 | 02-01 | Persist only `newNavigation.mode="registry"`, preserve `sidebar_sort`, unknown fallback Tabs | ✓ SATISFIED | `new_navigation.rs` parse/serialize; `settings/lib.rs` diff persistence; code audit |
| SET-03 | 02-01 | Enter vertical layout, expand collapsed sidebar, restore official views, retain Registry state | ✓ SATISFIED | Headless G1 Tabs/Sessions, switch away/back; `pick_mode`/`settings_sync`/`layout_state` |
| SET-04 | 02-01 | Settings search keywords find/reveal layout row | ✓ SATISFIED | Headless search `custom sidebar` → result Layout; keys in both locales include required Chinese/English keywords |
| SET-05 | 02-01 | Reuse official sidebar shell/top actions/width drag/collapse/peek/titlebar; replace only list | ✓ SATISFIED | `sidebar.rs` official shell; Registry branch only in `list`; headless official actions present |
| SET-06 | 02-01 | Narrow path stays official; returns to custom list at standard width | ✓ SATISFIED | `nav_surface` Narrow precedence; headless 600×800 zero Registry nodes + narrow path; standard width Registry list observed |
| UI-01 | 02-01 | Registry list content, A-1 strip, empty/rows states, keyboard/focus, no `Ungrouped`/fallback | ✓ SATISFIED | `view.rs` list/strip/empty/add row; headless tree; keyboard/menu code audit; no fallback |
| VIS-03 | 02-01 | Card style/preview distinct, three cards align/wrap narrow | ✓ SATISFIED | Headless 1280/560/420 settings trees; preview structure distinct; no overflow |
| X-01 | 02-01 | No whole-list rebuild on streaming/other server; bounded stamp; no idle polling/wakeups | ✓ SATISFIED | `stamp` inputs narrow + gutter; no new timers; polling architecture audited; non-blocking IN-02/IN-03 advisories noted |
| X-04 | 02-01 | en base + zh keys, no hardcoded Chinese, official keys unchanged | ✓ SATISFIED | Locale JSON diff additions only; both locales parse; guardrails tables-check/private-strings pass |
| REQ-layout-settings-entry | 02-01 | Custom sidebar entry in Settings General Layout | ✓ SATISFIED | `sidebar_nav.rs` third card; headless settings tree/search |

**Coverage:** 15/15 Phase 2 requirements satisfied. Real-host persistence/restart/scope isolation remains explicitly deferred to Phase 3/5; no Phase 2 evidence is upgraded across classes.

### Decision Coverage

No trackable decisions in CONTEXT.md (GSD `check.decision-coverage-verify` skipped with `reason: "no trackable decisions"`, `total: 0`, `honored: 0`, `not_honored: []`).

### Test Quality Audit

N/A — `packages/desktop/AGENTS.md` forbids automated tests and Phase 2 added no `#[test]`, test files, mocks, snapshots, or CI test steps; guardrails zero-tests check passed. Verification relies on build/check, headless Story/fixture observations, and code audit as declared.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| Phase 2 touched paths | — | `TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/placeholder/empty return/console-log-only stubs | ℹ️ None | No debt markers or stub implementations found; component files use `t!` keys and semantic tokens; no hardcoded Chinese/hex outside comments/citations |
| Phase 2 touched paths | — | `#![forbid(unsafe_code)]` / `std::fs` / new tests / wildcard imports | ℹ️ None | Feature crate forbids unsafe; no filesystem access or automated tests; guardrails pass |
| `features/workspace-registry/src/lib.rs` | 95 | `unreachable!()` in `hydrate_scope` branch after phase match | ℹ️ Info (safe) | Phase is unchanged between two matches and `_` branch already returned; no malformed input panic path identified |

### Non-Blocking Review Advisories (remaining INFO findings)

The 3 remaining `02-REVIEW.md` Info findings are non-blocking and recorded in `02-REVIEW-DISPOSITION.md`:

| ID | File | Advisory | Disposition |
| -- | ---- | -------- | ----------- |
| IN-02 | `apps/desktop/src/shell/view/composer.rs:117-119` / `view.rs` | `sidebar_shows_draft_title` includes Registry but official `sidebar_draft_region` is not mounted in Registry; draft title edits can fall back to a full composer rebuild rather than isolated retained update | Non-blocking perf follow-up (draft title refresh behavior observed working) |
| IN-03 | `apps/desktop/src/workspace/registry.rs:69-177` | `registry::stamp` hashes coarse global Tracked versions, so unrelated session/server changes may over-invalidate Registry region | Non-blocking perf follow-up (conservative; no stale invalidation gap) |
| IN-04 | `features/workspace-registry/src/view.rs:340-341` | Path-derived `default_title` fallback is not itself passed through `single_line_title` when stored title blank; POSIX basename with newline could render multiline | Non-blocking edge-case follow-up (Phase 3/4 UI-02 hardening) |

### Human Verification Required

None required within Phase 2's declared evidence contract (model/Story/fixture + build/check + code audit; no automated tests). Real-host persistence/restart/scope-isolation observation and the full theme/RTL/high-contrast visual matrix are explicitly deferred to Phase 3 (early real-host persistence gate) and Phase 5 (retained-scope acceptance archive); pending workspace-row pointer/keyboard/context-menu interactions are deferred to Phase 3/4 live/Story work.

### Limitations & Evidence Class Separation

- **Build/check evidence (independently re-run):** feature/desktop checks, feature clippy, desktop build, guardrails 14/14, web wasm32/clock check, `--list-stories` all passed at HEAD `fc150aea79`.
- **Model/Story evidence (independently re-run headless):** settings cards/wrap/search, G1 Tabs/Sessions collapsed entry, switch away/back, A-1 strip saved tabs + blank drafts + coexistence, draft title refresh, strip activation, narrow path, mode-off absence, and `Workspaces/Registry` Lifecycle/action render were observed in-memory with neutral fixture data (`persists() == false` semantics where applicable). This is **not** real-host SQLite/localStorage persistence/restart evidence.
- **Code-audit evidence:** NavSurface exhaustive dispatch, non-nav predicate audit, hydration/scope gating, stamp inputs, adapter boundaries, i18n/token parity, and review fixes WR-01..04/IN-01 were verified by reading HEAD code directly; GSD `verify.key-links` heuristic reported target-not-referenced for cross-layer/indirect links (false negatives), manually traced as wired above.
- **No real-host claim:** native SQLite full-exit restart, Web localStorage reload, and real local + distinct non-local server scope isolation remain Phase 3/5.
- **Pending observations:** empty fixture Registry does not drive workspace rows/folder picker, so workspace-row click/Enter, Shift+F10/ContextMenu, drag, and empty saved-session-title runtime rendering were not directly exercised headlessly; they are code-audited and explicitly deferred to Phase 3/4 live/Story work.
- **Documentation drift note (non-blocking):** `02-UI-SPEC.md` interaction contract text still mentions `open_sidebar` before `sync_tab_layout` in one sentence, while the approved PLAN/G1 fix and shipped code correctly order `change_settings → sync_tab_layout → open_sidebar`; behavior follows the corrected requirement.

### Gaps Summary

**No gaps found** for Phase 2 within its declared scope and evidence classes. Phase goal is achieved: settings card/search/persistence contract, default-off isolation, vertical shell/narrow reuse, `NavSurface::Registry` dispatch and navigation contract, A-1 vertical Open tabs strip, thin projection adapter, hydration/scope gating, en/zh copy, and guardrail constraints are all present, wired, and verified. G1–G6 and review fixes CR-01/WR-01..04/IN-01 are closed; only the three non-blocking INFO advisories and declared Phase 3/5 deferred acceptance remain.

## Verification Metadata

**Verification approach:** Goal-backward (phase goal + ROADMAP success criteria + PLAN must-haves/requirements)
**Must-haves source:** `02-01-PLAN.md` frontmatter (8 truths, 7 artifacts, 7 key links) merged with ROADMAP Phase 2 success criteria and 15 requirement IDs
**Automated checks:** 8 build/check/guardrails/web/Story-list commands passed, 0 failed; headless fixture/Story observations passed as listed
**Probe execution:** N/A (no probes declared)
**Human checks required:** 0 within declared Phase 2 evidence classes (real-host/visual matrix deferred Phase 3/5)
**Review findings:** CR-01 + WR-01..04 fixed/verified; IN-01 fixed; IN-02/IN-03/IN-04 open non-blocking advisories
**Total verification time:** ~35 min

---
_Verified: 2026-12-27T07:40:18Z_
_Verifier: the agent (gsd-verifier)_
