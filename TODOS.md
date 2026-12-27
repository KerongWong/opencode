# TODOS

## CEO Review deferred items

### Slice 3 `@` short path and mention display/copy contract

**What:** Add `@` path shortening in composer pills and sent-message mention badges while keeping full paths on the wire, in persistence, tooltips, copy, Undo/Redo, IME and cursor selections.

**Why:** Long `@` paths crowd the composer; original requirement.md §2.4 asks for shorter display without changing model input or stored messages.

**Context:** Deferred from the workspace-registry-v2 plan by CEO review decision D2 (user chose Defer). The plan Stage 3 remains the behavioral source: MENT-01..08, requirement-v2 A8. Re-entry gate: first run the pinned Rune `TextEdit` display-replacement / `pill_copy_text` / `pill_style` spike on `anomalyco/rune` rev `591bc516d500b169855c176a50eab40f38c11dec`; verify full-path wire/submit/copy/Undo/IME/cursor behavior and message selection-copy atomicity before full implementation. Do not weaken data integrity or write short labels to protocol/server state.

**Effort:** L
**Priority:** P2
**Depends on:** Pinned Rune spike Go decision; Slice 0–2 core sidebar stable

### UI-06 add-after-auto-open state machine

**What:** After adding or restoring a workspace, automatically expand it and open its most recent session, or a new draft in that directory when there are no sessions.

**Why:** Saves a click after adding a folder and matches requirement-v2 UI-06/A10.

**Context:** Deferred by CEO review decision D3 (user chose Defer). Keep REG-09 add/restore auto-expand and persistence in the core plan. When resumed, implement the explicit `idle → awaiting → opening` state machine with `failed` reset, 10-second timeout, `attempt` staleness guard, `disposed` cleanup, and invalidation of previous pending opens on rapid consecutive adds; failure stays silent and non-blocking.

**Effort:** M
**Priority:** P3
**Depends on:** Slice 0–2 session projection and host `open_draft_in`/`open_session`

### UI-05 session waterline (5/+5/auto-lift)

**What:** Expanded workspace rows show 5 sessions initially, reveal 5 more per click, expand all when 5 or fewer remain hidden, and auto-lift for working/approval/input or currently selected sessions within the first 50.

**Why:** Keeps long session lists compact and surfaces attention/current sessions; matches requirement-v2 UI-05/A11.

**Context:** Deferred by CEO review decision D4 (user chose Defer). Core fallback renders loaded sessions up to the 50-item projection limit directly in the row scroll container, with no Show-more button, auto-lift, Show-less, or persistence. If resumed, implement memory-only waterline derived from the whole row's loaded sessions, collapse reset to baseline, and no persistent writes.

**Effort:** M
**Priority:** P3
**Depends on:** Slice 2 session projection and status derivation

### REG-10 directory availability probe and unavailable state

**What:** Probe each workspace directory read-only on initial load/reconnect, keep missing/renamed directories visible as unavailable, disable expand while keeping menu/drag/rename/remove.

**Why:** Prevents confusing open/new-draft failures for deleted or renamed folders; matches requirement-v2 REG-10/A11.

**Context:** Deferred by CEO review decision D5 (user chose Defer). Core fallback renders rows normally with no per-row probe or unavailable flag; open/new-draft failures use host non-blocking feedback. When resumed, use a read-only directory listing (including remote servers via the server file-list API), probe once per load/reconnect with bounded concurrency/cancellation, discard stale scope results, and keep event refresh from re-probing.

**Effort:** M
**Priority:** P2
**Depends on:** Slice 0–2 host directory listing capability and server-scope lifecycle
