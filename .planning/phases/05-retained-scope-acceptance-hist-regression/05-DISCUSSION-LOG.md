# Phase 5: Retained-Scope Acceptance & HIST Regression - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-27
**Phase:** 5-retained-scope-acceptance-hist-regression
**Areas discussed:** No new user-preference questions; retained scope, HIST regression-only, evidence classes, deferred record, and isolation/hygiene constraints come from locked roadmap/requirements and earlier user decisions.

---

## Decided autonomously

| Area | Question | Decision | Why cheap to undo |
|------|----------|----------|-------------------|
| Retained acceptance | Scope of acceptance matrix? | A1–A7, A9, A12–A14, A11 fold/scroll, A-1 from requirement-v2 §6.1 | Documentation/evidence mapping only |
| HIST verification | Reimplement or verify official? | Regression-only verification of official copy/fork/revert/Undo; no second implementation | No code change |
| Evidence classes | How to handle unresolved real-host items? | Keep model/Story, build/check, code audit, and real-host separate; pending/blocked items stay explicit | Evidence discipline |
| Dependency | How to handle Phase 4 not yet executed? | Record blocker and keep affected retained rows pending until Phase 4 execution/verification | Plan can be executed after Phase 4 |
| Deferred record | Where do deferred items go? | Record A8/MENT, A10/UI-06, UI-05, REG-10, orphan expanded-key cleanup as not delivered/deferred | Documentation only |
| Hygiene | How to verify build/check/privacy? | Existing commands/guardrails with neutral paths; no tests/toolchain/deps/code changes absent a clear scoped regression fix | Reversible if a defect is found |

## the agent's Discretion

- Exact matrix/table layout, evidence reference wording, and command execution order within Phase 5 documentation; official implementation file audit paths and observation grouping.

## Deferred Ideas

- No new deferred items; existing deferred list remains unchanged and must be explicitly archived as not delivered in the acceptance record.
