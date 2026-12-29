# Phase 3: Registry Sidebar Interactions & Persistence - Context

**Gathered:** 2026-12-27
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can manage explicit workspace rows in Custom sidebar: add via native/remote folder picker, rename, remove/restore, drag-sort, collapse/scroll with persistence, quick-new draft, row menus/dialogs and accessible keyboard interactions, isolated per-server-scope Registry documents with hydration/write gates, and the early real-host persistence gate. Covers REG-03, REG-05, REG-06, REG-09, REG-11, UI-02, UI-04, UI-07, UI-08, ACT-01..06, X-02, X-03, X-05, VIS-01, VIS-02, VIS-04, REQ-workspace-per-directory, REQ-workspace-rename, REQ-workspace-remove, REQ-new-session-button. It fixes the known `set_scroll_top`/`sync_scroll` change-detection divergence carried from Phase 1 review. No new automated tests; evidence separates model/Story, build/check, and real-host observations.

</domain>

<decisions>
## Implementation Decisions

### Existing baseline & scope
- Retain existing uncommitted/baseline implementation (now tracked) and audit/fix Phase 3 gaps only; do not rewrite crate or disturb Phase 1/2 semantics beyond required fixes. Preserve locked ADR no-op removal and D-01..D-05 decisions.

### Workspace rows & actions (UI-02/04/07/08, ACT-01..06)
- Rows render folder icon, `dir="auto"` single-line truncated title, trailing low-emphasis quick-new-session and more-actions buttons (localized tooltip/aria-label, hover/focus emphasis, touch always visible, no width jump), current open/selected highlight, and menu via pointer/contextmenu/Shift+F10; row action clicks never fold or start drag. Expand/collapse is uniquely driven by Registry `expanded` (`aria-expanded`, chevron, content); rows default collapsed; add/restore auto-expands and persists.
- Add local folder uses existing native/remote folder picker; cancel no-op; completion only normalizes and registers/restores without calling official project registration or creating server sessions; duplicate visible directory reuses without write; removed directory restores original title/order/createdAt and clears removedAt.
- Rename dialog prefills and selects title, disables save on trim-empty, unchanged writes nothing, Enter submits/Escape cancels with no side effects, duplicate titles allowed, only local `title` changes; remove confirmation explains sidebar-only removal with default focus Cancel, danger styling, Escape/cancel no-op, confirm follows locked REG-07 removal; overlays use official Rune overlay layer, focus capture/restore, cleanup on close/server switch; quick new session calls official `open_draft_in(server, directory)` without creating a server session or mutating Registry/layout.
- All interactions keyboard operable with visible focus, semantic roles/names, color never sole carrier, semantic theme tokens, light/dark/high-contrast, reduced motion, RTL/LTR (`dir="auto"` title/content, LTR path semantics). Failures show non-blocking Toast feedback without half-updated UI; malformed inputs never panic.

### Persistence & scope isolation (REG-03/09/11, PLUGIN P1 gate)
- Per server scope use `opencode.global.dat`: local key `workspace-registry.v1`, non-local `<scope>\0workspace-registry.v1` (Web `localStorage` key `opencode.global.dat:<key>`); explicit hydration state `Waiting → Booted → BootedDirty → Ready`; writes only when changed && Ready && persists; no-op/unchanged never writes; one operation batch at most one write; scope switch rebuilds each scope's doc and discards old-scope/generation callbacks.
- Drag reorder writes `order` only for currently visible rows in final order; removed/unlisted records unchanged; inline actions do not start drag. Scroll writes coalesce per animation frame (≤1 write/frame) and restore only when current scrollTop == 0; no write when unchanged. Expand writes `true`; collapse deletes that directory's key (never persists false); removal clears own key; add/restore auto-expands; waterline not persisted. Fix `set_scroll_top`/`sync_scroll` divergence so scroll writes occur only on real changed values while preserving coalescing.
- Early real-host persistence gate: isolated `RUNE_DIRS_ROOT` native SQLite full exit/restart, served Web localStorage reload, real local + distinct non-local server scope isolation, cold-start existing doc not overwritten, no-change operations cause no storage write; record observations separately as real-host evidence and never upgrade Story/build evidence.

### i18n/theme/design & validation
- New copy added to `crates/opencode-i18n/locales/rune/{en,zh}.json` (en base + zh), no hardcoded Chinese/colors; dialogs use `DialogSize` preset and official button order/danger styling; follow official sidebar visual design language (VIS-01/02/04).
- No automated tests under `packages/desktop`; verify via build/check/guardrails/web + Story/fixture + real-host manual observation where environment permits; record blocked/unobserved real-host items explicitly.

### Decided autonomously
- [Baseline] Q: "How to treat existing working-tree implementation?" → Selected: "Retain and audit/fix Phase 3 gaps only" — reversible: localized audit/patch of existing code.
- [Baseline] Q: "Use existing row/menu/dialog primitives?" → Selected: "Reuse existing official Rune overlay primitives, DialogSize, semantic tokens, and existing i18n keys" — reversible: localized UI wiring.
- [Persistence] Q: "How to gate writes?" → Selected: "Existing StoragePort + per-scope hydration gate + changed && Ready && persists" — reversible: internal write coordination.
- [Scroll] Q: "How to handle rAF scroll writes?" → Selected: "Coalesce per animation frame; restore only when current scrollTop == 0; fix set_scroll_top/sync_scroll ordering before change gate" — reversible: internal scroll state flow.
- [Evidence] Q: "How to split verification?" → Selected: "Separate model/Story, build/check, and real-host evidence; record real-host items as pending if not executable" — reversible: verification discipline.

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `packages/desktop/features/workspace-registry/src/view.rs`: rows, open-tabs strip, drag state machine, quick new-session button, context menu, focus/keyboard handling, scroller, add-folder row.
- `packages/desktop/features/workspace-registry/src/actions.rs`: register/remove/rename/reorder/set_scroll_top/set_expanded/add_folder/picker callbacks/dialog open/cancel/mutations, `apply_change` write gate, scope/generation checks.
- `packages/desktop/features/workspace-registry/src/lib.rs`, `state.rs`, `host.rs`, `dialog.rs`, `project.rs`, `model.rs`, `path.rs`: host boundary, scope state, hydration phases, dialog state models, persistence key/write helper, pure model.
- `packages/desktop/apps/desktop/src/workspace/registry.rs` and `apps/desktop/src/shell/view/sidebar.rs`: host adapter/projection, scroller/scroll sink, overlay registration, menu/picker hooks.
- `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json`: existing copy keys for registry/labels/dialogs/toasts.

### Established Patterns
- Feature crate owns business rules; adapter only projects official state/actions; runtime state in `StateSlots`; write gate centralized in `apply_change`/`register_in`; no new `struct App` fields.
- Explicit state machines for drag/dialog/scroll; Story/fixture in-memory evidence (`persists() == false`) never real-host proof; no tests in `packages/desktop`.
- Dialogs use Rune overlay layer + `DialogSize`, focus restore; UI uses semantic tokens and i18n keys; guardrails enforce <=800 lines, no unsafe, no tests, no new deps.

### Integration Points
- `packages/desktop/apps/desktop/src/workspace/registry.rs`: WorkspaceRegistryHost implementation, scope/clock/platform, picker, open_draft_in/open_session/focus_open_tab, overlay hooks, toast/i18n.
- `packages/desktop/apps/desktop/src/shell/view/sidebar.rs` + `kernel.rs`: view mounting, scroll sink, events/polls, registry slot registration.
- `packages/desktop/apps/desktop/src/shell/tabs/*`, `shell/navigation/*`, settings dialogs: row actions, quick draft, removal reachability, focus/keyboard flows.
- `packages/desktop/features/workspace-registry/src/{view,actions,dialog,state,lib}.rs`: interaction, persistence, and dialog logic.

</code_context>

<specifics>
## Specific Ideas

- `set_scroll_top` must not pre-update saved state before `apply_change`; preserve coalesced rAF writes and no-op detection.
- Add/restore auto-expands row and persists; collapse deletes own key; removal clears own key only; orphan keys untouched.
- Real-host gate must use isolated `RUNE_DIRS_ROOT` scratch root, neutral directories, native SQLite exit/restart, Web localStorage reload, and local + distinct non-local scope; observations recorded separately from Story/build evidence.

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope. Existing deferred items (D2–D5 and orphan expanded-key cleanup) remain deferred; session projection/status/time belongs to Phase 4, retained-scope acceptance/HIST to Phase 5.

</deferred>

---

*Phase: 3-Registry Sidebar Interactions & Persistence*
*Context gathered: 2026-12-27*
