# Requirements: OpenCode Workspace Registry v2

**Defined:** 2026-12-27
**Core Value:** Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state lives only in its own per-server-scope Registry document, while official projects, sessions, model input, and storage stay untouched.

**Scope note:** `v1 Requirements` below are the current-round scope (68 requirements, governed by the staged-implementation D2–D5 deferrals and conflict resolutions CR-01..CR-03). `v2 Requirements` are deferred to a future round (14 requirements) and are intentionally not mapped to current roadmap phases. ADR-locked decisions live in `.planning/PROJECT.md` `<decisions>`.

## v1 Requirements

### Plugin Isolation (PLUGIN)

- [x] **PLUGIN-01**: New capability is default-off; when "Custom sidebar" is not selected, official sidebar, session list, Project state, existing settings fields, storage document reads/writes, and shortcuts behave with zero change (PRD §6.1 A13; no Registry reads/writes).
- [x] **PLUGIN-02**: Registry model, path normalization, state machines, persistence coordination, view-data building, and UI helpers live in isolated crate `packages/desktop/features/workspace-registry` (`opencode-feature-workspace-registry`) satisfying `#![forbid(unsafe_code)]`, zero cross-feature dependencies, single file ≤800 lines; runtime state in `StateSlots`, no new `struct App` fields.
- [x] **PLUGIN-03**: Thin adapters under `apps/desktop/src` implement object-safe `WorkspaceRegistryHost` trait wiring: active server scope, platform, clock, persistence switch, official `StoragePort`, `open_draft_in`, dialog/theme/feedback capabilities; adapters carry no business rules.
- [x] **PLUGIN-04**: Do not change official project/session state machines or existing settings field semantics; only setting change is SET-02's layout value; Registry mutations write only the independent storage document; `@` short paths only change display and do not touch `packages/core`, Protocol, Server, model prompt input, or TUI (`@` implementation itself is deferred per CR-01).
- [x] **PLUGIN-05**: Core existing-file changes stay at the minimal touch surface (registration, dispatch, setting item, i18n increments only); do not copy/fork official `shell/navigation` list, session row, status derivation, modal, and routing code into the feature.
- [x] **PLUGIN-06**: Behavior does not rely on private environment variables or local absolute paths; do not log personal paths/credentials/real session IDs to diagnostics or logs.
- [x] **PLUGIN-07**: Provide a registered interactive fixture/Story (e.g. `Workspaces/Registry`) covering registration, rename, remove, restore, sort, collapse, status, time, unavailable, empty states; do not treat Story as real-host persistence evidence. (Unavailable-state fixture is deferred with REG-10.)
- [x] **PLUGIN-08**: No new third-party dependencies in the core crate; feature depends only on existing kernel/platform/kit/ui layer crates; any generic editor/label display capability must be a separate minimal reusable interface; pinned `anomalyco/rune` version unchanged.
- [x] **REQ-plugin-isolation**: New custom sidebar is added in a plugin-like isolated way so existing functionality is not broken and merge conflicts are minimized when syncing official upstream `dev`.

### Settings & Layout (SET)

- [x] **SET-01**: Add third layout option in Settings → Preferences → General → Layout named “自定义侧边栏” / `Custom sidebar`, alongside “标签页” and “侧边栏”, with same group title, card size, selected state, keyboard, and focus interaction (PRD §6.1 A1).
- [x] **SET-02**: Option persists as third layout value `newNavigation.mode = "registry"` (existing `tabs`/`sessions` values unchanged, old config compatible; unknown value or missing field falls back to official default layout), default off; does not overwrite `sidebar_sort` or other official settings; selecting this mode makes `effective_tab_layout` use vertical sidebar layout.
- [x] **SET-03**: Selecting "Custom sidebar" enters vertical sidebar layout (same geometry as `Sessions`) and shows sidebar (expands if previously collapsed); official `Tabs`/`Sessions` branches unchanged and restore their corresponding official view when switched away; switching back retains its Registry and view state.
- [x] **SET-04**: Settings search finds the option via title/description/keywords such as “自定义侧边栏”, “工作区”, “自定义侧栏”, `custom sidebar`, `workspace registry`, and locates the layout row after selection.
- [x] **SET-05**: Custom mode reuses official sidebar shell: top actions (new session, home, search sessions, automations), sidebar width drag/collapse/hover peek, title bar, and window controls unchanged; only the list content area below top actions is replaced.
- [x] **SET-06**: Narrow window/layout still uses official narrow path (do not force custom list into narrow drawer); when window returns to standard width and mode is Custom sidebar, show custom list; touch/mobile narrow layout follows existing official behavior.
- [x] **REQ-layout-settings-entry**: Add a custom sidebar settings entry in Desktop Settings → Preferences → General → Layout at the marked location (`sidebar-settings-place.png`).

### Registry Model & Persistence (REG)

- [x] **REG-01**: Workspace record contains `directory` (normalized absolute path, primary key), `title` (local display only), `order`, `createdAt`, `removedAt`; per-server-scope persisted document contains `entries`, `scrollTop`, `expanded` (directory key → true map), and document version identifier; `expanded` keys use normalized directory key (same source as REG-02, unaffected by server spelling calibration); follows `workspace-registry.v1` shape and legacy model semantics (PRD §6.1 A2/A11).
- [x] **REG-02**: Directory normalization: collapse duplicate separators, strip trailing separator; on Windows unify `\` to `/`, uppercase drive letter, preserve `C:/` drive root and `//` UNC prefix; on POSIX keep case sensitivity and original separator semantics. Empty string, whitespace-only, and relative paths are unregistrable: silently reject, do not fabricate root, do not throw, do not write storage. Same normalized key maps to only one record; same Git repo in different local directories/clones or POSIX case differences are different records; v1 does not resolve symlink aliases, Windows 8.3 short names, or case-insensitive filesystem aliases (documented known limitation). Server-returned session `location.directory` matching a row's normalized key may calibrate that row's stored spelling (same key only, never cross-row, empty list falls back to local normalization).
- [x] **REG-03**: Use `opencode_platform::storage` (`StoragePort`) `opencode.global.dat` namespace: local scope key `workspace-registry.v1`; non-local server scope key `<scope>\0workspace-registry.v1` (`SCOPE_SEPARATOR` NUL, reusing `opencode-kit::servers` rules); Web host maps to `localStorage` key `opencode.global.dat:<key>`. Each server scope only reads/writes its own document; switching server loads/rebuilds corresponding Registry with rows, titles, order, `scrollTop`, collapse states not shared; switching back restores each state. Besides SET-02 layout value, do not modify existing content of official settings documents (`settings.v3` / `rune.settings`); do not modify official Project/session database; Registry row data writes only its own document key; fixture/non-persistent host never writes real storage; write storage only when value actually changes.
- [x] **REG-04**: Corrupted document or illegal field types must not crash or drop recoverable data; `entries` tolerant per-record (drop invalid, keep valid); invalid `scrollTop` falls back to default; `expanded` tolerant per-entry and overall corruption falls back to empty map without affecting `entries`/`scrollTop`; legacy documents missing `expanded` decode as collapsed by default while preserving existing entries and scroll position.
- [x] **REG-05**: Visible rows in custom sidebar come only from current server scope registry records whose `removedAt` is empty, sorted by `order` ascending (stable tie-breaker such as createdAt/directory for equal order); unregistered directories never display even with history; no `Ungrouped`/fallback group; do not derive rows from server Project list, session history, or worktree list; empty registry shows only empty hint and “Add local folder / 添加本地文件夹” action and never auto-creates a workspace. (A-1 revises empty state: when open tabs exist, Open tabs strip may appear alongside empty hint/action; without open tabs only empty hint/add action.)
- [x] **REG-06**: Use existing native/remote folder picker; cancel is no-op; registration must not call official project registration write or create sessions. Normalize returned absolute path; new directory appends at end with `order = max(order) + 1` (removed records also count for ordering); default title takes last directory segment with stable non-empty defaults for `/`, Windows drive root `C:`, UNC share `//server/share`; existing visible directory silently reuses without second row or storage write; existing removed directory clears `removedAt` restoring original title, original `order`, and `createdAt` without creating a new record. May register currently nonexistent paths; availability probing/unavailable display is deferred with REG-10.
- [x] **REG-07**: Only the first valid removal of an existing visible record (`removedAt` null) sets `removedAt`, deletes that directory's own `expanded` key, reports changed, and writes storage; repeated removal of removed record, unregistrable path (empty/whitespace/relative), or no matching record (even when orphan `expanded` key exists) is fully no-op: no timestamp/key changes, no changed result, no storage write (locked ADR). Removal never deletes directory, sessions, or official Project, and does not affect other official entries; removed directory sessions remain reachable via official session search, Inbox, deep links.
- [x] **REG-08**: Rename only modifies registry record `title`; duplicate titles across rows allowed and may differ from official project name; trim-empty, unchanged, or record-not-found keeps original value and writes nothing. Does not modify server `project.name`/`project.icon`, official project state, directory, git state, or session data; persists across restart via local Registry document (local SQLite/localStorage independent key), not a directory-content or server business DB change. User-customized title does not change on directory rename or server spelling calibration.
- [x] **REG-09**: Drag reorder writes `order = index` only for currently visible rows in final order; removed records and records not in list unchanged; inline action buttons (`[data-workspace-action]` etc.) do not trigger drag. Sidebar scroll position saved per server scope as `scrollTop`; scroll writes coalesced per animation frame at most once per frame; restored after mount/hydration only when current `scrollTop == 0` to avoid overwriting user scroll; no write when unchanged. Row expand/collapse persisted in `expanded`: expand writes `true`; collapse deletes that directory's key (never persists `false`); untouched rows default collapsed; removal clears own key; only new add/restore auto-expands and persists; unavailable directories disable expansion (unavailable part deferred with REG-10); waterline not persisted.
- [x] **REG-11**: Any failed operation leaves no half-updated UI state; one operation batch produces at most one storage write; after server switch, late operations from old scope must not write to new scope; abnormal path/title/scroll inputs must not panic.

### Sidebar & Session Projection (UI)

- [x] **UI-01**: In custom mode, official sidebar list area is replaced by Registry list (hover/focus/scroll/virtualization/spacing follow official list visual spec); top official action area and sidebar chrome preserved; with no registered rows show empty-state explanation and “Add local folder” button. (A-1 Open tabs strip exception: a compact strip at the top of the list area, shown only when current active server has open tabs, showing all open drafts incl. blank/contentful and all open saved session tabs in official rendered order with active highlight; visible regardless of workspace collapsed/removed/unregistered; refreshes on open-tab set/title/route/server changes; activation uses official focus/open flow without creating server session, writing official projects, or mutating Registry order/collapse/title.)
- [x] **UI-02**: Workspace row shows folder icon (distinguishes expand/collapse or unavailable), local display title (`dir="auto"`, single-line truncation, long title not squeezing trailing actions/status), optional count/activity overview; right side provides low-emphasis quick new-session icon button and more-actions menu button with hover/focus emphasis, touch always visible, localized tooltip, aria-label, focus ring, without changing row width; consistent highlight/ancestor indicator for currently open/selected session; unavailable warning icon/text/tooltip (deferred with REG-10); clicking header toggles expand/collapse (unavailable disables expand but keeps menu/drag/rename/remove); header supports keyboard focus and activation.
- [x] **UI-03**: Row sessions match exact directory equality: only root sessions under that workspace directory (`parentID == null`, no sub-sessions, no subdirectory sessions, no cross-server, no archived sessions); sorted by recent activity/update desc, max 50, no cursor pagination; rows with no sessions remain with empty state. Reuse existing session snapshot/event channel or equivalent read-only query, no official session state machine modification; server switch shows only corresponding server sessions. Lazy load once on expanding a row with no data and available directory without blocking row render; collapsed rows keep no active polling. Event incremental refresh: `session.created` matches visible rows by directory; archive/unarchive/delete/rename refresh only related rows; unmatched pure-ID events ignored with no global full-table rescan; `session.deleted` removes row session before refresh; activity events coalesce same microtask/batch refresh per row and ignore `reason == "shutdown"` interrupts; reconnect reloads full table and probes availability (probe deferred with REG-10).
- [x] **UI-04**: Expand/collapse is uniquely driven by Registry `expanded` for `aria-expanded`, chevron direction, and content visibility; unavailable never expands; `open = expanded && !unavailable` (unavailable clause deferred with REG-10; current round uses `open = expanded`).
- [x] **UI-07**: Workspace row menu supports pointer click, right-click `contextmenu`, keyboard `Shift+F10`; includes “Rename” and “Remove workspace” (localizable English `Remove workspace`); dangerous action uses semantic danger color/confirmation flow. Row action clicks must not trigger row fold/expand or drag; overlays/dialogs use official Rune overlay layer, close on outside click/Escape, focus capture and focus restore after close; clean up uncommitted dialog state on close or server switch.
- [x] **UI-08**: Status copy, empty-state button, unavailable reason, collapse state, and error feedback all have accessible names/descriptions; color is never the only information carrier.
- [x] **REQ-workspace-per-directory**: Sidebar groups conversations by workspace (project); the same Git project cloned into different local folders displays as multiple parallel items instead of replacing each other.
- [x] **REQ-workspace-rename**: Sidebar supports project rename effective only in this desktop sidebar display, without modifying project directory contents.
- [x] **REQ-workspace-remove**: Sidebar provides remove workspace that only removes display from sidebar, leaving session records and other content unaffected.
- [x] **REQ-new-session-button**: Each workspace in sidebar provides a quick button to start a new conversation.

### Session Status & Relative Time (STAT)

- [x] **STAT-01**: Status set is `failed`, `approval`, `input`, `working`, `unread` (completed-unread), `idle`; strict priority `failed > approval > input > working > unread > idle`; `failed` does not require unread; at most one primary status marker displayed per row at a time.
- [x] **STAT-02**: Icons and semantic colors: `failed` danger-color failure/close symbol; `approval` warning-color approval/exclamation symbol; `input` warning-color question/needs-input symbol; `working` semantic info token `ActivityRing`; `unread` semantic success token completion check (✓); `idle` no marker. Use semantic theme tokens only, no hardcoded colors; clear in light/dark, high-contrast, and reduced-motion.
- [x] **STAT-03**: No independent "unread dot" status; session completed a run but not yet viewed by user (unread) shows the single success completion mark (✓), so unread and completed share one mark without conflict. After read/currently open/viewed, mark disappears to idle; `working` ring overrides completion mark and becomes completion mark after finish; `failed`/`approval`/`input` override by priority; muted sessions follow official mute semantics and show no misleading unread/attention mark.
- [x] **STAT-04**: Use same real status source as official session row/tab avatar (pending requests, auto-approve settings, running family, outcome failed, unread/viewed, current active session, mute settings, etc.); permission approval maps to `approval`; user-input interactions (pending question/answer, forms, plan confirmation, etc.) map to `input`. Do not infer from session count, title, or local guesses; status events reflect in real time on visible rows; sessions under collapsed rows use latest status when expanded/waterline computed.
- [x] **STAT-05**: Relative time based on session last activity/update in four buckets: `< 60s` “now/刚刚”; `< 60m` `Nm`; `< 24h` `Nh`; otherwise `Nd` (floor, keep showing days; do not adopt official `AgeBucket`'s 7-day→week/month/year extension). Exact boundaries: 59/60s, 3599/3600s, 86399/86400s fall into next bucket; future timestamps clamp to 0 diff = now, never negative. Copy i18n-localized; use tabular-nums ~11px muted text coordinated with official row; layout stable while status mark and relative time visible.
- [x] **STAT-06**: Use shared minute-level clock/quantized buckets (no per-row timers); cross-bucket updates within second-level acceptable, no global second-level refresh loop for plain text; working ring animation driven by existing animation pipeline and global frame throttle; collapsed rows and hidden sidebar consume no extra polling.
- [x] **STAT-07**: Click/keyboard Enter on row session opens that session, reusing official tab opening, preview upgrade, selected highlight, and read-clear flow; rows with no sessions do not render clickable ghost items.
- [x] **REQ-session-status-icons**: Session rows show status indicators for in-progress (progress-bar-like), completed, has-question, etc., and handle whether unread display conflicts with completed.
- [x] **REQ-session-relative-time**: Each conversation shows last conversation time (e.g. 30m, 1h, 1d).

### Workspace Actions & Dialogs (ACT)

- [x] **ACT-01**: Workspace menu “Rename” opens modal dialog with current title prefilled and text selected; Save disabled when trim-empty; unchanged save writes nothing; `Enter` submits valid value, `Escape`/cancel closes with no side effects; after save row title updates immediately and persists; duplicate titles allowed.
- [x] **ACT-02**: Confirming rename must not call official project update or modify directory name/files inside directory/git metadata/session title; official project settings page name and icon remain unchanged; local title persists across restart.
- [x] **ACT-03**: Workspace menu “Remove workspace” opens confirmation dialog explaining “removed from custom sidebar only; folder, sessions, and data are not deleted; re-adding restores”; danger confirm button executes removal, default focus on Cancel, `Escape`/cancel modifies no data; after confirm row disappears immediately and writes per REG-07.
- [x] **ACT-04**: After removal, that directory's sessions remain openable from official session search, Inbox, deep links, etc.; history not deleted; re-adding same directory via Add local folder silently restores original record (original title, original order, cleaned collapse state) without duplicate row.
- [x] **ACT-05**: Each visible workspace row provides quick new-session button; clicking reuses official `ProjectsHost::open_draft_in(server, directory)` (or equivalent existing entry) to create/focus a draft tab in that workspace directory and focus input. Does not directly create a server session (created on first send); if currently on a draft tab, reuses and switches its directory per official semantics, otherwise opens a new draft; does not modify Registry order, collapse state, or title, and does not switch layout mode; when directory unavailable (or corresponding server unavailable), button disabled with reason/tooltip or official failure feedback, no crash; button does not trigger row fold/drag/selection; supports keyboard focus/activation, touch always visible. (Availability-based disable is deferred with REG-10; current round uses official failure feedback.)
- [x] **ACT-06**: Rename/remove/add/new-session under rapid repeat operations, server switch, sidebar close, or window blur produce no stale writes or wrong-scope operations; failures show non-blocking Toast feedback and preserve retryable state.

### Session History Regression (HIST)

- [ ] **HIST-01**: Official Rune already provides message context menu “Copy message / 复制消息”, “Fork from here / 从此消息创建新会话”, “Revert to here / 撤销此消息” and “Undo / 撤销”, plus message bottom hover actions; this round only verifies behavior completeness and prevents regression from custom sidebar changes; do not build another copy/undo implementation.
- [ ] **HIST-02**: User messages and assistant replies both copyable via menu/action button; copied content is complete readable text (user message includes full `@path`, assistant reply text portion); success has lightweight feedback; empty message disabled or no anomalous content written when nothing to copy.
- [ ] **HIST-03**: Create/fork new session from specified user message boundary inheriting context up to that boundary, following official child/parent session restrictions and busy-disable behavior.
- [ ] **HIST-04**: “Undo” on latest user message withdraws that message and all after it, restoring its prompt (text, pills, attachments, references, etc.) to draft and focusing it; “Revert to here / undo this message” on earlier message sets revert boundary to that message. For snapshot-enabled Git workspaces (server `Snapshot` enabled only for local Git projects and not overly broad dirs like root/home), restore files modified/added/deleted by that message and later tool operations within snapshot tracking scope to pre-message state; non-Git or snapshot-unavailable directories cannot restore file changes and only roll back messages/draft — state this explicitly in behavior description/acceptance, never claim files always restore.
- [ ] **HIST-05**: Successful rollback shows Toast with “Undo”; clicking Undo restores timeline and draft and restores corresponding file changes in snapshot-enabled Git workspaces; server rejection or timeout restores UI to pre-operation state within time limit and shows failure; disable repeat operations while rollback in progress; sub-sessions do not provide fork/revert; custom sidebar display does not bypass/break these flows.
- [ ] **REQ-message-copy-undo**: Conversation supports withdrawing a message and undoing the operation, and copying the conversation (reference `undo-and-copy.png`). Per CR-03 this is satisfied by HIST-01..05 regression-verify-only over the existing official capability; no port of the old branch implementation.

### Cross-Cutting (X)

- [x] **X-01**: Follow `packages/desktop` performance guardrails: do not recompute entire sidebar on every streaming content change; isolate by row/input stamp or memo; bounded recyclable caches; no persistent high-cost effects; no extra polling/wakeups when idle; sidebar/tab switching stays instant; no unbounded fields on hot structures.
- [x] **X-02**: All interactions support keyboard operation and visible focus; menus, dialogs, collapse, status, time, empty state, unavailable state have correct semantic roles and accessible names; color not sole information; reduced-motion mode usable.
- [x] **X-03**: Semantic theme tokens only (background, text, border, status colors); adapt to light/dark/high-contrast themes; RTL/LTR direction correct for layout, truncation, icon flipping, path/title direction (title/content auto direction, path LTR semantics).
- [x] **X-04**: New custom copy added to supported languages under `crates/opencode-i18n/locales/rune` (at least `en` base keys + `zh` Chinese keys); session copy/revert reuses official existing copy keys without changing values; params/plurals follow existing i18n mechanism; no hardcoded Chinese in components.
- [x] **X-05**: User operation failures give non-blocking feedback; storage read/write failures, directory probe failures, missing sessions, server disconnect do not crash; never silently delete registry records; failures do not pollute UI state.
- [ ] **X-06**: Do not record real local paths in telemetry/diagnostics/log default output; copy only responds to explicit user action; no new untrusted network requests; local storage saves only Registry-needed fields; docs/tests/Story examples use neutral paths (e.g. `D:\work\alpha`, `/work/alpha`), with no personal directories, real session IDs, credentials, or tailnet hostnames.
- [ ] **X-07**: `packages/desktop` adds no automated tests; verify only via build, `--fixture`/Story, live interaction, real-host manual observation; distinguish “model/Story evidence”, “build/check evidence”, and “real-host evidence” and never upgrade across classes; real native SQLite restart, Web localStorage reload, and server scope isolation must be proven by real-host acceptance records.

### Visual & Interaction Quality (VIS)

- [x] **VIS-01**: Follow official Rune sidebar and settings design language (spacing, font sizes, 14/16pt linear icon style, radii, dividers, theme tokens); workspace rows, session rows, menus, and dialogs match official UI look, no separate reskin style.
- [x] **VIS-02**: Clear hierarchy between workspace header and session rows (indent/guide lines/title weight/muted time and secondary actions); status icons small and clear; action buttons low-emphasis and strengthen naturally on hover/focus without row-height or text-position jump; empty/unavailable states well-spaced with concise explanation.
- [x] **VIS-03**: New “Custom sidebar” card reuses existing card size, selected state, and focus style; preview diagram is clearly distinct from Tabs/Sidebar; three cards align in same layout row without overflow or label squeezing at narrow widths.
- [x] **VIS-04**: Dialogs use official `DialogSize` preset, unified button order and danger styling; hover/press/selected/drag/collapse feedback consistent with official and smooth, respecting reduced motion; clear in light/dark/high-contrast themes with no truncation, occlusion, or baseline misalignment.

## v2 Requirements (Deferred — Not in Current Roadmap)

Deferred by user-approved CR-01 (D2–D5) and the locked ADR. Tracked for a future round; not mapped to current phases.

### Deferred — `@` Reference Short Paths (A8; D2 / CR-01)

- **MENT-01**: Implement scoped path display-label pure function (e.g. `mention_labels(paths)`): basename when unique; when basenames collide, shortest distinguishing “trailing segments + original separators” suffix by expanding segment count; supports multi-level same-name chains and mixed `/`/`\` separators; case-sensitive comparison; trim trailing separator before compare (keep root/drive spelling); fall back to full path with original separators if segment window exhausted; roots/shares keep non-empty non-ambiguous fallback (never empty or bare `C:`); repeated same path may share label; unknown/invalid falls back to original; scope strictly current draft or single message (no global workspace disambiguation).
- **MENT-02**: Keep existing `@` mention type icons/styles; path-class `file` pills inserted from `@` file search (normal files, image paths, directories; `reference` path references) display `@` + shortened label with full path in `title`/help; `@` search results keep full relative paths; attachment cards and `attachment:` mentions keep existing label logic; `agent`/`skill`/`session` mentions keep original text.
- **MENT-03**: Sent-message file/image/directory mention badges display shortened labels; keep existing Rune message mention icon/`@` prefix presentation (no added/removed elements), replace only path text; toolbar/hover tooltip (`title`/help) and `data-path` keep full path; `agent`/`skill`/`session`, normal links, and body keep existing rendering; unknown label falls back to original.
- **MENT-04**: Wire, submit requests, `files` attachment URIs, body text, model requests, server persistence, and TUI continue using complete `@path`/full paths; no new server fields, no protocol or `packages/core` changes; local echo/message mark byte ranges map by full wire-text contract; display layer projects full-path ranges to short-label ranges; never write short labels to server session records or wire.
- **MENT-05**: Copying selection or whole message in sent messages outputs complete `@path` atomically for file mentions (even when selection starts/ends mid-short-label); normal selection copy unchanged. In composer, copying a selection outputs full `@path` for selected path pills; if no path pill hit use browser/editor default copy; only editor-internal selection handled. Message “Copy message” copies complete original body (including full `@paths`).
- **MENT-06**: Cursor, selection, backspace/delete, select-all, paste, native Undo/Redo preserve full-path semantics: Undo reinserted pill restores full-path identity; never submit short label as path or corrupt subsequent offsets; IME composition and continued typing (including space/plain text after mention) must not reopen `@` menu; own-pill paste/copy logic compatible with existing attachment pill mechanism.
- **MENT-07**: Prefer display-layer/editor pill-label capability with minimal changes to existing `features/mentions`, `session-view`, composer, and `opencode-kit::mention`; if generic editor display-label capability is needed, design a reusable minimal interface and keep pinned Rune dependency version unchanged (otherwise evaluate as separate project).
- **MENT-08**: Label computation cached by draft/message content changes, no per-frame full path recomputation; path lists usually small but guarantee no O(n²) explosion or abnormal long-path truncation issues; no panic for empty short label, control characters, non-UTF-8 boundaries, Windows paths, or long paths.
- **REQ-file-mention-short-path**: `@` file references should display shortened paths like workspace-registry instead of full path consuming long prompt space (same feature as MENT-01..08; deferred by CR-01).

### Deferred — Add-After-Auto-Open (A10; D3 / CR-01)

- **UI-06**: Explicit state machine manages add-after-auto-open (states `idle → awaiting → opening`, failure/timeout → `failed` resettable by next add; `attempt` prevents staleness; `disposed` cleans up): after successful add, auto-expand row and persist expansion, wait for row session data ready; if sessions exist open most recent one; if none open a new-session draft for that directory and focus input. 10 s timeout or open failure silently enters `failed`: no error dialog, no blocking sidebar, no blocking next add; consecutive adds invalidate previous `awaiting/opening` result; page/window destroy cleans wait and observation resources. (Add/restore auto-expand + persistence remains in current round via REG-09.)
- **REQ-add-open-auto-flow**: Extend “add directory” into explicit, cancellable, non-blocking automatic flow: register then expand row, wait for session data, open recent session or create draft; verified via build and fixture/Story/live, no new desktop automation tests (same feature as UI-06; deferred by CR-01).
- **REQ-add-open-state-machine**: Implement pure state machine `transitionAddOpen` (`idle`/`awaiting`/`opening`/`failed`; events `registered`/`sessions.ready`/`watch.timed-out`/`opened`/`open.failed`/`disposed`); each add increments `attempt`, later add invalidates previous async result; driver runs side effects at sidebar edge; 10 s timeout and open failure silently enter terminal state without error dialog or blocking next add; `disposed` cleans watch/wait resources; `failed` does not affect subsequent ops; do not revive old `workspace-sidebar-ui.v1` persisted expansion model (same feature as UI-06; deferred by CR-01).

### Deferred — Session Waterline (A11 part; D4 / CR-01)

- **UI-05**: Expanded row shows first 5 sessions by default; bottom “Show N more / 显示更多 N 条” adds 5 each click; when remaining hidden count `<= 5` show all at once and hide button; total `<= 5` not collapsed; no `Show less` (collapse only by folding workspace row). If a row session is `working`, `approval`, `input`, or is the currently selected session, and is within the first 50 sessions (0-based `index < 50`; old branch `index <= 50` is a boundary deviation — requirement-v2 governs per CR-02), auto-lift waterline to `index + 1`; `unread`, `failed`, `idle` do not lift. Waterline baseline `max(5, required)`, runtime only rises, steady-state zero writes; required derived from whole row loaded session data (including unmounted rows), not from mounted session-row callbacks; folding row resets to `max(5, attention required)` without immediate re-lift; waterline in memory only, refresh/reload/restart returns to baseline. (Current round: expanded rows render loaded sessions up to 50 directly without Show-more/auto-lift.)

### Deferred — Directory Availability (A11 part; D5 / CR-01)

- **REG-10**: On each first load/reconnect probe per-row with read-only file listing (reuse existing platform/fs directory probe, do not modify directory); event incremental refresh does not re-probe. Missing/renamed directory keeps row and shows “Folder unavailable / 目录不可用” state; disable expand, keep menu/drag, allow rename/remove; do not auto-follow new path, do not silently disappear. (Current round: rows render normally without per-row probe/unavailable state; open/new failures use host non-blocking feedback.)

### Deferred — Orphan `expanded` Key Maintenance (ADR maintenance note, not an ingested requirement ID)

- **Orphan `expanded` key cleanup API/UI**: Independent cleanup/maintenance entry for orphan `expanded` keys is only a possible future maintenance fix, listed as Deferred by the locked ADR; never mixed into ordinary `remove`.

## Out of Scope

| Feature | Reason |
|---------|--------|
| Literal Psychoscript JS plugin / new `contract.json` engine node | "Plugin-like" is clarified as isolated Rust feature crate; JS plugin cannot replace native session list or composer pills with required native constraints |
| Independent channel packaging (`projects` / `test` identities, installers) | requirement-v2 §3.2 and staged design exclude packaging from this round; historical phase 8 is conditional/superseded |
| Changing official Tabs/Sessions behavior, Project identity/merging, `usedProjectIDs`/`closedProjectIDs`/hide state machine | Official behavior must remain untouched; custom mode only replaces sidebar list content |
| Deleting/modifying directories, session history, server Project rows, DB schema; new server/protocol/core fields | Only local Registry storage document may be written; core/protocol/server/TUI untouched |
| Migrating old Electron `drafts.sqlite` or `workspace-sidebar-ui.v1` | Explicitly excluded (and old `revealed` expansion model must not be revived) |
| `Ungrouped`/fallback groups, deriving rows from session history or git worktrees, auto-following directory rename | Registry rows only come from explicit registration |
| Cold-start auto-open, global workspace disambiguation, `Show less`, persisted waterline, cursor pagination, subdirectory sessions assigned to parent workspace | Explicitly excluded in requirement-v2 §3.2 |
| New automated tests under `packages/desktop` | Repository rule and requirement-v2 X-07; verification via build/Story/live/real-host observation |
| New third-party dependencies in core crate; modifying pinned `anomalyco/rune`; modifying `requirement.md`/`requirement-v2.md`/reference images | Isolation/upstream-sync constraints; requirement baseline stays unmodified (only A-1 documented exception) |

## Traceability

All 68 current-round v1 requirements map to exactly one phase. Deferred v2 requirements are intentionally unmapped.

| Requirement | Phase | Status |
|-------------|-------|--------|
| PLUGIN-02 | Phase 1 | Complete |
| PLUGIN-06 | Phase 1 | Complete |
| PLUGIN-07 | Phase 1 | Complete |
| PLUGIN-08 | Phase 1 | Complete |
| REG-01 | Phase 1 | Complete |
| REG-02 | Phase 1 | Complete |
| REG-04 | Phase 1 | Complete |
| REG-07 | Phase 1 | Complete |
| REG-08 | Phase 1 | Complete |
| REQ-plugin-isolation | Phase 1 | Complete |
| PLUGIN-01 | Phase 2 | Complete |
| PLUGIN-03 | Phase 2 | Complete |
| PLUGIN-04 | Phase 2 | Complete |
| PLUGIN-05 | Phase 2 | Complete |
| SET-01 | Phase 2 | Complete |
| SET-02 | Phase 2 | Complete |
| SET-03 | Phase 2 | Complete |
| SET-04 | Phase 2 | Complete |
| SET-05 | Phase 2 | Complete |
| SET-06 | Phase 2 | Complete |
| UI-01 | Phase 2 | Complete |
| VIS-03 | Phase 2 | Complete |
| X-01 | Phase 2 | Complete |
| X-04 | Phase 2 | Complete |
| REQ-layout-settings-entry | Phase 2 | Complete |
| REG-03 | Phase 3 | Pending |
| REG-05 | Phase 3 | Pending |
| REG-06 | Phase 3 | Pending |
| REG-09 | Phase 3 | Pending |
| REG-11 | Phase 3 | Pending |
| UI-02 | Phase 3 | Pending |
| UI-04 | Phase 3 | Pending |
| UI-07 | Phase 3 | Pending |
| UI-08 | Phase 3 | Pending |
| ACT-01 | Phase 3 | Pending |
| ACT-02 | Phase 3 | Pending |
| ACT-03 | Phase 3 | Pending |
| ACT-04 | Phase 3 | Pending |
| ACT-05 | Phase 3 | Pending |
| ACT-06 | Phase 3 | Pending |
| X-02 | Phase 3 | Pending |
| X-03 | Phase 3 | Pending |
| X-05 | Phase 3 | Pending |
| VIS-01 | Phase 3 | Pending |
| VIS-02 | Phase 3 | Pending |
| VIS-04 | Phase 3 | Pending |
| REQ-workspace-per-directory | Phase 3 | Pending |
| REQ-workspace-rename | Phase 3 | Pending |
| REQ-workspace-remove | Phase 3 | Pending |
| REQ-new-session-button | Phase 3 | Pending |
| UI-03 | Phase 4 | Complete |
| STAT-01 | Phase 4 | Complete |
| STAT-02 | Phase 4 | Complete |
| STAT-03 | Phase 4 | Complete |
| STAT-04 | Phase 4 | Complete |
| STAT-05 | Phase 4 | Complete |
| STAT-06 | Phase 4 | Complete |
| STAT-07 | Phase 4 | Complete |
| REQ-session-status-icons | Phase 4 | Complete |
| REQ-session-relative-time | Phase 4 | Complete |
| HIST-01 | Phase 5 | Pending |
| HIST-02 | Phase 5 | Pending |
| HIST-03 | Phase 5 | Pending |
| HIST-04 | Phase 5 | Pending |
| HIST-05 | Phase 5 | Pending |
| X-06 | Phase 5 | Pending |
| X-07 | Phase 5 | Pending |
| REQ-message-copy-undo | Phase 5 | Pending |

**Coverage:**
- v1 requirements: 68 total
- Mapped to phases: 68
- Unmapped: 0 ✓
- v2 deferred requirements: 14 (MENT-01..08, UI-05, UI-06, REG-10, REQ-file-mention-short-path, REQ-add-open-auto-flow, REQ-add-open-state-machine) — intentionally not mapped

---

*Requirements defined: 2026-12-27*
*Last updated: 2026-12-27 after ingest routing and roadmap phase mapping*
