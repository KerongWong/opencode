# Phase 4: Session Projection, Status & Relative Time - Context

**Gathered:** 2026-12-27
**Status:** Ready for planning

<domain>
## Phase Boundary

Expanded workspace rows show up to 50 matching root sessions from the current server scope with accurate official read-only status projection/icons, relative timestamps, event-driven incremental refresh, lazy loading, and official session opening. Covers UI-03, STAT-01..07, REQ-session-status-icons, REQ-session-relative-time. Deferred UI-05 waterline and REG-10 availability probe are NOT part of this phase. Evidence remains model/Story + build/check (+ code audit); real-host persistence/visual matrix stays pending from Phase 3/Phase 5, and no automated tests are added.

</domain>

<decisions>
## Implementation Decisions

### Session projection & events (UI-03, STAT-07)
- Visible row sessions come only from exact normalized-directory equality with the workspace (`parentID == null`, non-archived, same server, no sub-sessions/subdirectory/cross-server sessions), sorted by recent activity/update descending, max 50, no cursor pagination; no-session rows remain with empty state and no clickable ghost items; expanding a row with no data lazy-loads once without blocking render; collapsed rows keep no active polling.
- Event refresh is incremental: `session.created` matches visible rows by directory; archive/unarchive/delete/rename refresh only related rows via `sessionID → rowKey`; unmatched pure-ID events ignored without global rescan; `session.deleted` removes the row session before refresh; activity events coalesce per microtask/batch and single-flight per row, ignoring `reason == "shutdown"` interrupts; reconnect reloads full table; stale async query responses cannot revive deleted items; server switch shows only corresponding server sessions.
- Reuse official session snapshot/event channel or equivalent read-only query; no official session state machine modification; row click/keyboard Enter opens session via official tab/preview-upgrade/selected-highlight/read-clear flow; no-session rows render no clickable ghost items.

### Official read-only status projection (STAT-01..04)
- Use same real status source as official session row/tab avatar via App adapter read-only status DTO (P2 decision); feature maps priority `failed > approval > input > working > unread > idle` and icons/colors; permission approval maps to `approval`; user-input interactions map to `input`; failed does not require unread; at most one primary status marker per row; unread shows single success completion check (✓) shared with completed-unread and disappears to idle after read/open; working ring overrides checkmark and becomes check after finish; muted sessions follow official mute semantics; reflect in real time on visible rows; collapsed rows use latest status when expanded.
- Icons/semantic colors: failed danger close symbol; approval warning exclamation; input warning question icon; working semantic info `ActivityRing`; unread success check; idle none. Semantic theme tokens only, clear in light/dark/high-contrast/reduced motion; color never sole carrier; working ring animation uses existing animation pipeline/global frame throttle; row-level `a11y_hidden` on decorative status slot plus localized row label.

### Relative time (STAT-05, STAT-06)
- Four buckets based on session last activity/update: `<60s` now/刚刚, `<60m` Nm, `<24h` Nh, else Nd floor (no 7-day week/month/year extension); exact boundaries 59/60s, 3599/3600s, 86399/86400s fall into next bucket; future timestamps clamp to now (0 diff), never negative; localized copy, tabular-nums ~11px muted text coordinated with official row, stable layout.
- Use shared minute-level clock/quantized buckets, no per-row timers; cross-bucket updates within second-level acceptable; no global second-level refresh loop for plain text; working ring animation uses existing animation pipeline; collapsed/hidden views consume no extra polling.

### Baseline, constraints & evidence
- Retain existing baseline implementation and audit/fix Phase 4 gaps only; do not disturb Phase 1-3 semantics. No automated tests under `packages/desktop`; no new dependencies/core/protocol/server/TUI changes; StateSlots/no new App fields; <=800 lines; semantic tokens/i18n en+zh; neutral paths.
- Phase 4 verification records model/Story + build/check evidence separately; real-host persistence/visual matrices remain pending per 03-REAL-HOST-GATE.md/Phase 5 acceptance; do not upgrade Story/build evidence. Known carryover `03-REVIEW` IN-02/IN-03 performance/scroll observations remain listed as non-blocking where relevant.

### Decided autonomously
- [Baseline] Q: "How to treat existing implementation?" → Selected: "Retain/audit/fix Phase 4 gaps only" — reversible: local audit/patch.
- [Status source] Q: "Where does status derivation live?" → Selected: "Host adapter projects official read-only status DTO; feature only maps priority/icons/time" — reversible: adapter boundary change localized; approved P2 decision.
- [Session query] Q: "How to query row sessions?" → Selected: "Existing official session snapshot/event channel or equivalent read-only query with exact directory filter" — reversible: data-source wiring.
- [Time clock] Q: "How to update relative time?" → Selected: "Shared minute-level clock/quantized buckets, no per-row timers" — reversible: display scheduling.
- [Evidence] Q: "Validation scope?" → Selected: "Story/fixture observations + build/check/code audit; real-host items remain pending records" — reversible: verification discipline.

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `packages/desktop/features/workspace-registry/src/{view.rs,project.rs,time.rs,host.rs,lib.rs,actions.rs,state.rs}`: row/session rendering, grouping/projection (`group_for_directories`), time formatting, host DTO/event interfaces, cached sessions/stamps.
- `packages/desktop/apps/desktop/src/workspace/registry.rs`: host adapter `session_rows`, `session_stamp`, `open_session`, events/status projection, scroller/row keys.
- `packages/desktop/apps/desktop/src/shell/navigation/*`, `session/meta/status.rs`, `apps/desktop/src/workspace/*`: official session rows/status derivation, open flow, event handling, status tokens.
- `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json`: existing status/time/session copy keys.
- Phase 2/3 Story/headless fixture infrastructure (`Workspaces/Registry`) and guardrails/build commands.

### Established Patterns
- Feature crate owns mapping/formatting/projection; adapter projects official read-only state/DTOs without copying official derivation or official list/session-row code.
- Explicit event/stamp/cached session state in StateSlots; no per-row polling/timers; no new App fields; semantic tokens/i18n; no tests in `packages/desktop`.
- Story/fixture evidence is model/Story only; build/check and real-host evidence are separate classes.

### Integration Points
- `packages/desktop/apps/desktop/src/workspace/registry.rs` + `apps/desktop/src/workspace/mod.rs`: session query/event/status/open projection, scope/generation guards.
- `packages/desktop/features/workspace-registry/src/{view.rs,project.rs,time.rs,lib.rs,actions.rs,state.rs,host.rs}`: session rows, status icon mapping, relative time, click/keyboard/read-clear, lazy load/event refresh.
- `packages/desktop/apps/desktop/src/shell/tabs/*`, `shell/navigation/*`, `session/meta/status.rs`: official UID/session open/status/time source alignment.
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` + i18n locales: Story evidence and localized copy.

</code_context>

<specifics>
## Specific Ideas

- Status projection must not infer from session count/title/local guesses; use official App-layer read-only status derivation and map to feature DTO.
- Exact-directory filter and max 50/sort desc must be deterministic with a stable tie-breaker; deleted sessions removed before refresh; stale async responses dropped by scope/generation.
- Relative time boundary unit observations should be visible in Story/fixture evidence (59/60s, 3599/3600s, 86399/86400s, future clamp).

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope. Existing deferred items (UI-05 waterline, REG-10 probe, `@` short paths, add-after-auto-open, orphan expanded-key cleanup) remain outside this phase/round.

</deferred>

---

*Phase: 4-Session Projection, Status & Relative Time*
*Context gathered: 2026-12-27*
