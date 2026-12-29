# Project Retrospective

*A living document updated after each milestone. Lessons feed forward into future planning.*

## Milestone: v1.0 — Custom Sidebar Core

**Shipped:** 2026-12-29
**Phases:** 5 | **Plans:** 6 | **Sessions:** 1 autonomous completion session

### What Was Built
- Isolated `opencode-feature-workspace-registry` crate with model, path normalization, tolerant decoding, locked remove no-op semantics, and `Workspaces/Registry` Story.
- Default-off Custom sidebar layout mode: third settings card, `newNavigation.mode = "registry"`, official shell reuse, `NavSurface::Registry`, A-1 Open tabs strip, and thin desktop host adapter.
- Registry sidebar interactions and persistence: add/rename/remove/restore, drag sort, collapse/scroll, quick-new drafts, per-server-scope storage isolation and real-host gate evidence.
- Session projection, official read-only status projection/icons, relative time, event/reconnect refresh, and focus restoration after focused-row removal.
- Retained-scope acceptance matrix, HIST-01..05 regression-only evidence, separated evidence archive, and continuation real-host gate.

### What Worked
- Evidence classes (Model/Story, Build/check, Code audit, Real-host with synthetic-attendance caveat) kept separate prevented over-claiming.
- Story/fixture probes + guardrails + desktop Cargo checks gave fast, repeatable verification despite no automated tests under `packages/desktop`.
- Explicit `SessionFocusRestore` state machine closed the real-host focus-loss gap (G-04-4).
- Agent-driven real-host checks covered Web/local+remote scope switching, native restart persistence, removal reachability, and theme/RTL/width/a11y matrices.

### What Was Inefficient
- Phase 5 plan was authored before Phase 4 execution, then needed replanning after Phase 4 passed; keep planning docs current when phase prerequisites change.
- Several verification reports became stale after later cross-phase source edits; refreshing them cost extra verifier passes.
- The workflow prompted for verification decisions that could be automated with agent-driven checks when evidence was available.

### Patterns Established
- Explicit state machines in feature-owned `ScopeState` with bounded logical-clock keyed wakes (no `std::time` timers).
- Thin host adapter projection over official read-only session/status snapshots; no duplicated official business logic.
- Milestone audit `tech_debt` acceptance with documented pending real-host/manual items and advisory code-review warnings.

### Key Lessons
1. Keep Phase N+1 plans synchronized with actual Phase N execution/verification state before autonomous runs.
2. Gate milestones on recorded evidence classes; never upgrade Story/build/code-audit evidence into real-host acceptance.
3. Run targeted agent-driven real-host verification for real gaps instead of defaulting to manual confirmation prompts.

### Cost Observations
- Model mix: orchestrator + subagents within single OpenCode session; multiple verifier/planner/executor passes (exact token accounting unavailable).
- Sessions: 1
- Notable: uncommitted working tree preserved per project no-commit rule; all evidence/docs archived in `.planning/milestones/v1.0-*`.

---

## Cross-Milestone Trends

### Process Evolution

| Milestone | Sessions | Phases | Key Change |
|-----------|----------|--------|------------|
| v1.0 | 1 | 5 | Initial autonomous milestone completion with evidence-class discipline |

### Cumulative Quality

| Milestone | Tests | Coverage | Zero-Dep Additions |
|-----------|-------|----------|-------------------|
| v1.0 | 0 automated (`packages/desktop` policy); build/guardrails/Story/real-host records | manual-only PARTIAL (5/5 validated) | 0 new dependencies |

### Top Lessons (Verified Across Milestones)

1. Preserve strict evidence-class separation and explicit pending/blocked statuses.
2. Sync dependent-phase plans and verification digests before milestone close.
