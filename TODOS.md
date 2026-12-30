# TODOS

## CEO Review deferred items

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

## Closed / won't do

### Slice 3 `@` short path and mention display/copy contract — closed 2026-12-30

**Decision:** Won't do under the pinned Rune `591bc516d500b169855c176a50eab40f38c11dec` constraint; not deferred to a future round.

**Reason (spike 261230-jnp):** Pinned Rune `591bc51` lacks a per-pill display-label and per-pill help/title API. `display_pills` drops a `Mark::Pill` when its displayed byte length differs from the model range (`rune-edit/src/display.rs:404-407`), so replacing a full `@path` with a shorter label removes the existing pill chip/icon/style and violates MENT-02/03. A compromise (short label as pill text, full path kept in pill id) would make draft offsets short-label-relative and still lacks per-pill tooltip/data-path; strict compliance needs an upstream Rune capability.

**Report:** `.planning/quick/261230-jnp-short-path-display-layer-feasibility-spi/261230-jnp-SUMMARY.md`

**Status:** Closed / won't do; no implementation started.
