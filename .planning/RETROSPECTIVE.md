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

## Milestone: v1.1 — Workspace Registry v2 收尾

**Shipped:** 2027-01-02
**Phases:** 7 | **Plans:** 38 | **Tasks:** 86 | **Sessions:** autonomous multi-phase completion session

### What Was Built
- Session cache/focus extraction with zero-bump steady-state polling, explicit `ScrollState` `DC-14` Option A machine, two-phase `after_stream`, exhaustive `DialogState` helpers, and candidate-clone `apply_change`.
- REG-10 read-only directory availability probing (R-LOC `/api/fs/list`, K=4 single-flight workers, tagged-404 classification) with unavailable-row UI/a11y/menu/rename/remove and quick-new disablement.
- UI-05 memory-only session waterline with Show more +5/tail-show-all and CR-02 `index < 50` attention/selection lift.
- UI-06 add/restore auto-open pure state machine and Driver-A driver with 10s logical deadline, rapid-add invalidation, intent cancellation, and lifecycle disposal.
- Independent orphan `expanded` maintenance (Definition A protection, `Phase::Ready` single-write API, footer entry reachable at 0 rows) leaving ordinary `remove` unchanged.
- Phase 12 bounded `BootedDirty`/Web Phase 4/`HostPlatform` evaluations, evidence-classed 61-requirement acceptance matrix, 26-row human-attendance checklist, and ACC-06 bookkeeping reconciliation.

### What Worked
- Explicit evidence-class labels (`Model/Story`, `Build/check`, `Code audit`, `Real-host — synthetic-attendance`, `Real-host — human-attended`) prevented over-claiming; human rows stayed pending.
- Pure feature state machines with deterministic Stories (`v11.rs` variants 7–11) and headless checks caught regressions without automated tests in `packages/desktop`.
- Phase-by-phase verification refresh plus final milestone audit surfaced the cross-phase B1 scroll re-arm fix and closed it before close.

### What Was Inefficient
- Verification `covered_digest` went stale repeatedly as later phases edited shared files; final audit still recorded frontmatter/body `human_needed` mismatches and evidence binding drift to pre-fix binaries.
- Close-time audit-open acknowledgment of archived `04-UAT.md` changed a covered file and made Phase 12 verification stale again, requiring an accepted override.
- No git commits were allowed, so the entire v1.1 working tree remained uncommitted and binary/SHA evidence went stale after later fixes.

### Patterns Established
- Trimmed explicit requirement traceability (61 IDs) with three-source cross-reference and an evidence-class acceptance matrix (`12-ACCEPTANCE-MATRIX.md`).
- Single-owner dated bookkeeping reconciliation and append-only errata instead of rewriting historical evidence.
- Document-only platform-boundary handling with non-truncating write protection (`platform_mismatch_entries`) rather than cross-OS merge.

### Key Lessons
1. Refresh verification digests only after all shared-file edits are final, and avoid mutating covered artifacts during close unless re-verification will run.
2. Keep binary/evidence binding current when a review fix rebuilds the artifact, or record an explicit dated acceptance boundary.
3. Human-attended acceptance cannot be substituted by Story/build/synthetic evidence; keep it pending until a dated human session.

### Cost Observations
- Model mix: orchestrator + subagents within OpenCode session (exact token accounting unavailable).
- Sessions: autonomous multi-phase execution/verification attempts (exact count unavailable).
- Notable: 7 phases / 38 plans / 86 tasks; all source and planning changes left uncommitted per no-git rule.

---

## Cross-Milestone Trends

### Process Evolution

| Milestone | Sessions | Phases | Key Change |
|-----------|----------|--------|------------|
| v1.0 | 1 | 5 | Initial autonomous milestone completion with evidence-class discipline |
| v1.1 | autonomous multi-phase | 7 | Three-source requirement traceability, evidence-class acceptance matrix, dated reconciliation |

### Cumulative Quality

| Milestone | Tests | Coverage | Zero-Dep Additions |
|-----------|-------|----------|-------------------|
| v1.0 | 0 automated (`packages/desktop` policy); build/guardrails/Story/real-host records | manual-only PARTIAL (5/5 validated) | 0 new dependencies |
| v1.1 | 0 automated (`packages/desktop` policy); build/guardrails/Story/synthetic real-host records | 7/7 phases passed; 49/61 requirements satisfied, 12 partial human-pending | 0 new dependencies |

### Top Lessons (Verified Across Milestones)

1. Preserve strict evidence-class separation and explicit pending/blocked statuses.
2. Sync dependent-phase plans and verification digests before milestone close.
3. Finalize source changes before binding verification/acceptance evidence to binary SHAs; record explicit dated boundaries when drift is accepted.
