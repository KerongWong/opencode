# Synthesis Summary

Workspace Registry v2 documentation ingest (MODE: new). This file is the single entry point for `gsd-roadmapper`.

## Docs synthesized
- Total classifications consumed: 16
- ADR: 1
- SPEC: 9
- PRD: 3
- DOC: 3
- UNKNOWN / low-confidence: 0

## Decisions locked
- Locked decisions: 1
  - ADR: `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md` — first valid removal of existing visible record only; repeat removal, unregistrable path, no matching record (including orphan `expanded` key) fully no-op; ordinary `remove` never cleans orphan `expanded` keys; no new orphan cleanup API/UI this phase.

## Requirements extracted
- Total requirements: 82
  - `docs/changes/20261225-workspace-registry-v2-remake/requirement.md` (PRD): 10 requirements (REQ-plugin-isolation … REQ-message-copy-undo)
  - `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/04-add-open.md` (PRD): 2 requirements (REQ-add-open-auto-flow, REQ-add-open-state-machine)
  - `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` (PRD): 70 requirements (REQ-PLUGIN-01..08, REQ-SET-01..06, REQ-REG-01..11, REQ-UI-01..08, REQ-STAT-01..07, REQ-ACT-01..06, REQ-MENT-01..08, REQ-HIST-01..05, REQ-X-01..07, REQ-VIS-01..04)

## Constraints extracted
- Total constraints: 24
  - api-contract: 13
  - protocol: 4
  - schema: 3
  - nfr: 4
- Sources: `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md`, stage docs 01/02/03/05/06/07/08 under `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/`, and `docs/designs/workspace-registry-v2-staged-implementation.md`.

## Context topics
- Total topics: 20 (from `01-live-persistence-baseline.md`, `README.md`, and `docs/designs/workspace-registry-v2-stage1-review.md`): isolated RUNE_DIRS_ROOT verification environment, native SQLite inspection, Web localStorage inspection, write-behind flush, scrollable list setup, observation rules, REG-04/05/06/07 pending real-host baselines, acceptance conclusion, phase execution index/rules/overall gates, stage 1 design review problem/constraints/approach/evidence matrix/spec conflict/success criteria, reviewer concerns.

## Conflicts
- Blockers: 0
- Competing-variants / warnings: 6
  - Waterline scope deferred vs required
  - Add-after-auto-open scope deferred vs required
  - Directory availability probe/unavailable state deferred vs required
  - `@` mention short paths deferred vs required
  - Independent channel packaging included vs excluded
  - Implementation status contradiction across docs
- Auto-resolved (INFO): 3
  - LOCKED ADR wins over baseline removal/expanded-key statements
  - A-1 Open tabs strip exception over requirement-v2 REG-05/UI-01
  - Waterline attention boundary `index <= 50` vs `index < 50`

Detail: `../INGEST-CONFLICTS.md`

## Cross-reference cycle check
- Graph built from per-doc `cross_refs` with resolved source-doc paths and DFS three-color cycle detection.
- Substantive ADR/SPEC/PRD cross-reference dependencies are acyclic.
- Reference-only loops exist solely through DOC context/index pages (`README.md` ↔ `01-decision-remove-noop-expanded.md`; decision ↔ `docs/designs/workspace-registry-v2-stage1-review.md` ↔ decision); these are documentation cross-links, not content-dependency cycles for synthesis, and were not treated as synthesis blockers.

## Per-type intel files
- Decisions: `decisions.md`
- Requirements: `requirements.md`
- Constraints: `constraints.md`
- Context: `context.md`
- Conflicts report: `../INGEST-CONFLICTS.md`
