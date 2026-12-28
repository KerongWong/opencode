# Roadmap: OpenCode Workspace Registry v2

## Overview

This milestone delivers the current round of the **Custom sidebar** workspace registry on OpenCode Rune (`packages/desktop`) following Approach B and the approved D2–D5 deferrals. It starts from a buildable, isolated feature crate whose registry model, directory normalization, tolerant decoding, and locked remove no-op semantics are observable through the registered `Workspaces/Registry` Story; then enables the default-off third layout mode, navigation surface contract, Open tabs strip (A-1), and thin host adapter; then delivers the full workspace sidebar lifecycle (add/rename/remove/restore, drag sort, scroll/collapse persistence, quick new draft, per-server-scope isolation) with an early real-host persistence gate; then adds session projection, official-read-only status icons, and relative time; and finishes with retained-scope acceptance, HIST-01..05 regression-only checks over existing official copy/revert, and a separated three-class evidence archive. Deferred items (`@` short paths/A8, add-after-auto-open/A10, session waterline, directory availability probe) are recorded in `.planning/REQUIREMENTS.md` v2 Requirements and are not part of any current phase.

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3, 4, 5): Planned milestone work
- Decimal phases (x.1, x.2): Urgent insertions (marked with INSERTED)

- [x] **Phase 1: Feature Crate Foundation & Registry Model** - Buildable isolated crate, path normalization, tolerant decode, locked remove no-op semantics, and registered Story. (completed 2026-12-27)
- [x] **Phase 2: Custom Sidebar Layout Mode & Navigation Surface** - Default-off third layout mode, settings search/persistence, official shell reuse, `NavSurface::Registry` contract, A-1 Open tabs strip, and thin host adapter. (completed 2026-12-27)
- [x] **Phase 3: Registry Sidebar Interactions & Persistence** - Workspace rows, add/rename/remove/restore dialogs, drag sort, scroll/collapse persistence, quick new draft, server-scope isolation, and early real-host persistence gate. (completed 2026-12-27)
- [ ] **Phase 4: Session Projection, Status & Relative Time** - Exact-directory root sessions, event refresh, official read-only status projection/icons, and relative time.
- [ ] **Phase 5: Retained-Scope Acceptance & HIST Regression** - Verify retained A1–A7/A9/A12–A14/A11 fold-scroll + A-1, HIST regression-only, three evidence classes, and deferred record.

## Phase Details

### Phase 1: Feature Crate Foundation & Registry Model
**Goal**: A buildable, isolated `opencode-feature-workspace-registry` crate whose registry model, directory normalization, tolerant decoding, and locked remove no-op semantics are correct and observable through the registered `Workspaces/Registry` Story.
**Depends on**: Nothing (first phase)
**Requirements**: PLUGIN-02, PLUGIN-06, PLUGIN-07, PLUGIN-08, REG-01, REG-02, REG-04, REG-07, REG-08, REQ-plugin-isolation
**Success Criteria** (what must be TRUE):
  1. `opencode-feature-workspace-registry` builds as a workspace feature crate with `#![forbid(unsafe_code)]`, zero cross-feature dependencies, single files ≤800 lines, only existing kernel/platform/kit/ui layer dependencies, pinned Rune unchanged, runtime state in `StateSlots`, and no new `struct App` fields.
  2. Directory normalization and identity follow REG-02: duplicate/trailing separators collapse, Windows `\`→`/` and drive-letter uppercase with `C:/`/UNC roots preserved, POSIX stays case-sensitive, empty/whitespace/relative paths are silently rejected without fabricating a root or writing storage, and same normalized key maps to one record (same repo in different folders/POSIX case differences are separate records; symlink/8.3/case-insensitive aliases documented as known limitations).
  3. Registry document decoding is tolerant (REG-04): malformed `entries` drop invalid records while keeping valid ones, invalid `scrollTop` falls back to default, malformed `expanded` degrades per-entry or to empty mapping without affecting `entries`/`scrollTop`, and legacy documents missing `expanded` decode collapsed by default while preserving entries and scroll position.
  4. Removal follows the locked ADR: only the first valid removal of an existing visible record sets `removedAt`, deletes that directory's own `expanded` key, reports changed, and writes storage; repeated removal, unregistrable path, or no matching record (including an orphan `expanded` key) is a complete no-op with no timestamp/key change and no write; rename model updates only `title` (trim-empty/unchanged/not-found stay unchanged with no write, duplicate titles allowed).
  5. `Workspaces/Registry` Story is registered in the stories index and interactively demonstrates empty, lifecycle (register/reuse/restore/rename/remove), damaged document, no-op guard (including orphan expanded key not cleaned), path boundaries, and sorting/fold/scroll states using neutral fixture paths; Story is documented as model/Story evidence only.
**Plans**: 1/1 plans complete
- [x] 01-01-PLAN.md

### Phase 2: Custom Sidebar Layout Mode & Navigation Surface
**Goal**: Users can enable the default-off "Custom sidebar / 自定义侧边栏" layout mode in settings, which persists as `newNavigation.mode = "registry"`, switches to the vertical sidebar shell with the current active server's Open tabs strip and an empty Registry list state, and leaves official Tabs/Sessions behavior and Registry storage untouched when disabled.
**Depends on**: Phase 1
**Requirements**: PLUGIN-01, PLUGIN-03, PLUGIN-04, PLUGIN-05, SET-01, SET-02, SET-03, SET-04, SET-05, SET-06, UI-01, VIS-03, X-01, X-04, REQ-layout-settings-entry
**Success Criteria** (what must be TRUE):
  1. Settings → Preferences → General → Layout shows a third “自定义侧边栏” / `Custom sidebar` card with existing card size/selection/focus styling and a distinguishable preview; selecting it persists `newNavigation.mode = "registry"`, enters the vertical sidebar layout (opening the sidebar if collapsed), restores official Tabs/Sessions views when switched away, retains Registry view state when switched back, and settings search finds it via the configured keywords and locates the layout row (SET-01..04, VIS-03, REQ-layout-settings-entry).
  2. With Custom sidebar not selected (default), the official sidebar, session list, Project state, existing settings fields, storage document reads/writes, and shortcuts show zero Registry reads/writes and no behavior change; unknown/missing `newNavigation.mode` falls back to the official default layout; existing `tabs`/`sessions` values and `sidebar_sort` are unaffected (PLUGIN-01, SET-02).
  3. Custom mode reuses the official sidebar shell and top actions (new session, home, search sessions, automations, width drag/collapse/hover peek, title bar, window controls) and replaces only the list content area; narrow layouts keep the official narrow path and return to the custom list at standard width; empty registry shows only the empty hint and “Add local folder” action (SET-05, SET-06, UI-01).
  4. `NavSurface::Registry` is explicitly dispatched across all navigation consumption points: visible/focus order is A-1 Open tabs strip (current active server's open drafts and saved session tabs in official rendered order, active highlight, always visible regardless of workspace state, refreshed on tab/route/server changes) → workspace rows; keyboard Up/Down/Home/End/Enter/Space and Shift+F10 work; each official UID appears at most once in `nav_order`; `nav_current`/`nav_select_now`/`nav_select_uid` resolve official UIDs; multi-select/pinned shortcut numbering is disabled in Registry mode; Open tabs activation uses official focus/open flow without creating server sessions or writing Registry; sidebar region cache/stamp inputs prevent whole-list rebuilds on streaming or other-server changes (UI-01, X-01, PLUGIN-05).
  5. Host integration is a thin object-safe `WorkspaceRegistryHost` adapter (active scope/platform/clock/persists/route/active tab, StoragePort hydration gate `Waiting → Booted → BootedDirty → Ready`, folder picker, `open_draft_in`, `open_session`, `focus_open_tab`, open-tabs snapshot, UI host capabilities) carrying no business rules; new custom copy has at least `en` and `zh` i18n keys; official semantics remain unchanged and core touch surface stays at registration/dispatch/settings/i18n increments (PLUGIN-03, PLUGIN-04, PLUGIN-05, X-04).
**Plans**: 1/1 plans complete
- [x] 02-01-PLAN.md
**UI hint**: yes

### Phase 3: Registry Sidebar Interactions & Persistence
**Goal**: Users can manage explicit workspace rows in the Custom sidebar — add, rename, remove/restore, drag-sort, collapse/scroll, and quick-create drafts — with per-server-scope persistence that survives restart and passes the early real-host persistence gate.
**Depends on**: Phase 2
**Requirements**: REG-03, REG-05, REG-06, REG-09, REG-11, UI-02, UI-04, UI-07, UI-08, ACT-01, ACT-02, ACT-03, ACT-04, ACT-05, ACT-06, X-02, X-03, X-05, VIS-01, VIS-02, VIS-04, REQ-workspace-per-directory, REQ-workspace-rename, REQ-workspace-remove, REQ-new-session-button
**Success Criteria** (what must be TRUE):
  1. Visible workspace rows come only from the current server scope's registry records with empty `removedAt`, sorted by `order` ascending with a stable tie-breaker; same repo in different local directories appears as two rows; unregistered directories never display and there is no `Ungrouped` fallback; row shows folder icon, `dir="auto"` single-line truncated local title, quick new-session button, more-actions menu with tooltip/aria-label/focus ring, and current open/selected highlight; clicking header toggles expand/collapse driven only by Registry `expanded` (`aria-expanded`, chevron, content) with row actions not triggering fold/drag; empty registry shows empty hint plus Add local folder (REG-05, UI-02, UI-04, REQ-workspace-per-directory).
  2. Add/Rename/Remove/Restore: folder picker cancel is a no-op and registration never calls official project registration or creates sessions; new directory appends with `order = max(order) + 1` (removed records count) and safe non-empty default title for roots/UNC; duplicate visible directory silently reuses without write; removed directory clears `removedAt` restoring original title/order/createdAt; rename modal prefills/selects text, disables trim-empty save, `Enter`/`Escape` semantics, unchanged writes nothing, duplicate titles allowed, only local `title` changes and official project name/icon/directory/git/session stay untouched; remove confirm dialog explains sidebar-only removal with default focus Cancel and danger styling, `Escape`/cancel changes nothing, confirmed removal hides row, keeps directory/sessions reachable via official search/Inbox/deep link, and obeys the locked ADR no-op/own-expanded-key cleanup rule (REG-06, REG-07, REG-08, ACT-01..04, REQ-workspace-rename, REQ-workspace-remove).
  3. Persistence & quick draft: drag reorder writes `order = index` only for visible rows; `scrollTop` saves per server scope with rAF coalescing (≤1 write/frame) and restores only when current `scrollTop == 0`; `expanded` persists `true` on expand and deletes the key on collapse, add/restore auto-expands and persists, untouched rows default collapsed, no-op/invalid paths never write; storage uses `opencode.global.dat` with local key `workspace-registry.v1` and non-local `<scope>\0workspace-registry.v1` (Web `localStorage` `opencode.global.dat:<key>`); switching server loads/rebuilds its own document with no shared rows/titles/order/scroll/collapse; quick new-session calls official `open_draft_in(server, directory)` (create/focus draft, no server session, no Registry/layout mutation); late old-scope callbacks are discarded (REG-03, REG-09, REG-11, ACT-05, ACT-06, REQ-new-session-button).
  4. Menus, dialogs, a11y and failures: workspace menu supports pointer click, right-click `contextmenu`, `Shift+F10`, containing Rename and Remove workspace; overlays/dialogs use official Rune overlay layer, close on outside click/Escape, capture/restore focus, and clean up uncommitted state on close/server switch; all interactions keyboard operable with visible focus and accessible names/descriptions, color never sole carrier; semantic theme tokens adapt light/dark/high-contrast and RTL/LTR; failures give non-blocking Toast feedback without half-updated UI; malformed path/title/scroll input never panics (UI-07, UI-08, X-02, X-03, X-05, VIS-01, VIS-02, VIS-04).
  5. Early real-host persistence gate: in an isolated real native host (SQLite, full exit/restart) and Web host (localStorage reload), a seeded existing Registry document is not overwritten on cold start (`Waiting → Booted → BootedDirty → Ready`), register/rename/remove/restore/sort/collapse(`expanded`)/scroll persist across restart/reload, no-change operations cause no storage write, and a real local + distinct non-local server scope show isolated documents with no cross-scope writes; observations are recorded separately as real-host evidence (not Story/build) (REG-03, REG-11).
**Plans**: 1/1 plans complete
- [x] 03-01-PLAN.md
**UI hint**: yes

### Phase 4: Session Projection, Status & Relative Time
**Goal**: Expanded workspace rows show up to 50 matching root sessions with accurate status icons, relative timestamps, event-driven refresh, and official session opening.
**Depends on**: Phase 3
**Requirements**: UI-03, STAT-01, STAT-02, STAT-03, STAT-04, STAT-05, STAT-06, STAT-07, REQ-session-status-icons, REQ-session-relative-time
**Success Criteria** (what must be TRUE):
  1. Expanded workspace rows show only root sessions whose directory exactly equals the workspace directory (`parentID == null`, non-archived, same server, no sub-session/subdirectory sessions), ordered by recent activity/update descending, max 50, no cursor pagination; no-session rows remain with empty state; expanding a row with no data and an available directory lazy-loads once without blocking render; collapsed rows keep no active polling; clicking/Enter on a session opens it via official tab/preview-upgrade/selected-highlight/read-clear flow; no-session rows render no clickable ghost items (UI-03, STAT-07).
  2. Each row displays at most one primary status from the official read-only status projection with strict priority `failed > approval > input > working > unread > idle`; failed does not require unread; permission approval maps to `approval`, user-input interactions map to `input`; unread shows the single success completion check (✓) shared with completed-unread and disappears to idle after read/open; working ring overrides the checkmark and becomes the check after finish; muted sessions follow official mute semantics; icons/semantic colors follow STAT-02 and remain clear in light/dark/high-contrast/reduced-motion; status reflects in real time on visible rows (STAT-01..04, REQ-session-status-icons).
  3. Event refresh is incremental: `session.created` matches visible rows by directory; archive/unarchive/delete/rename refresh only related rows via `sessionID → rowKey`; unmatched pure-ID events are ignored without global rescan; `session.deleted` removes row session before refresh; activity events coalesce per microtask/batch and single-flight per row, ignoring `reason == "shutdown"`; reconnect reloads the full table; stale async query responses cannot revive deleted items (UI-03, STAT-04).
  4. Relative time uses four buckets (`<60s` now, `<60m` Nm, `<24h` Nh, else Nd floor with no 7-day week/month/year extension); exact boundaries 59/60s, 3599/3600s, 86399/86400s fall into the next bucket; future timestamps clamp to now and never show negative; copy is i18n-localized with tabular-nums ~11px muted text; the shared minute clock/quantized buckets avoid per-row timers and global second refresh for plain text, while working rings use the existing animation pipeline and global frame throttle; collapsed/hidden views consume no extra polling (STAT-05, STAT-06, REQ-session-relative-time).
**Plans**: 1/1 plans executed
- [x] 04-01-PLAN.md
**UI hint**: yes

### Phase 5: Retained-Scope Acceptance & HIST Regression
**Goal**: The retained v2 scope (A1–A7, A9, A12–A14, A11 fold/scroll part, and A-1) is verified with three separated evidence classes, HIST-01..05 copy/revert flows are regression-verified with no reimplementation, and deferred items are recorded out of the current round.
**Depends on**: Phase 1, Phase 2, Phase 3, Phase 4
**Requirements**: HIST-01, HIST-02, HIST-03, HIST-04, HIST-05, X-06, X-07, REQ-message-copy-undo
**Success Criteria** (what must be TRUE):
  1. Every retained requirement-v2 §6.1 scenario (A1–A7, A9, A12–A14, A11 fold/scroll part) and A-1 has a recorded observation labeled model/Story evidence, build/check evidence, or real-host evidence; no class is upgraded into another; deferred A8/MENT, A10/UI-06, UI-05 waterline, and REG-10 availability probe (plus orphan expanded-key maintenance) are explicitly marked not delivered and recorded as deferred (X-07, X-06).
  2. HIST regression-only complete: official message menu actions “Copy message”, “Fork from here”, “Revert to this message/Undo” work for user and assistant messages; copy content is complete (user message includes full `@path`) with lightweight feedback and empty-message guard; fork inherits context per official parent/subagent/busy restrictions; revert restores messages + draft and, in snapshot-enabled Git workspaces, restores snapshot-tracked files, while non-Git/non-snapshot directories only roll back messages/draft with that limitation stated; Undo toast, failure/timeout UI restore, in-progress disable, and sub-session fork/revert restrictions hold; no second copy/undo implementation is added and the custom sidebar does not bypass or break these flows (HIST-01..05, REQ-message-copy-undo).
  3. Isolation and hygiene checks: with Custom sidebar off there are zero Registry storage reads/writes and no UI/behavior changes; official Tabs/Sessions/Projects regression passes; `git diff` core touch surface stays within the agreed minimal surface and request baseline files (`requirement-v2.md`, `requirement.md`, images) are unmodified; `cargo build -p opencode-desktop`, feature clippy, `pwsh scripts/web.ps1 -Check`, and `pwsh scripts/guardrails.ps1` (including arch-check, file-size, i18n, Story order) pass; privacy checks confirm no personal paths/credentials/real session IDs in docs/Story/logs; no automated tests were added under `packages/desktop` (X-06, X-07).
  4. Evidence archive separates model/Story, build/check, and real-host evidence; real native SQLite full-exit restart, Web localStorage reload, and real local + distinct non-local server scope isolation have real-host records; any unverified real-host items (e.g. remote picker interaction, full theme/RTL/high-contrast visual matrix not yet observed) are explicitly listed as pending rather than assumed (X-07).
**Plans**: TBD

## Deferred (Not in Current Round)

Tracked in `.planning/REQUIREMENTS.md` v2 Requirements and `.planning/STATE.md` Deferred Items:

- `@` reference short paths — MENT-01..08 / A8 (incl. `REQ-file-mention-short-path`), D2 / CR-01
- Add-after-auto-open — UI-06 / A10 (incl. `REQ-add-open-auto-flow`, `REQ-add-open-state-machine`), D3 / CR-01
- Session waterline — UI-05 / A11 part, D4 / CR-01 (boundary `index < 50` per CR-02 when restored)
- Directory availability probe / unavailable state — REG-10 / A11 part, D5 / CR-01
- Orphan `expanded` key cleanup/maintenance API/UI — locked ADR Deferred

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3 → 4 → 5

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Feature Crate Foundation & Registry Model | 1/1 | Complete    | 2026-12-27 |
| 2. Custom Sidebar Layout Mode & Navigation Surface | 1/1 | Complete    | 2026-12-27 |
| 3. Registry Sidebar Interactions & Persistence | 1/1 | Complete    | 2026-12-27 |
| 4. Session Projection, Status & Relative Time | 1/1 | In Progress | - |
| 5. Retained-Scope Acceptance & HIST Regression | 0/TBD | Not started | - |
