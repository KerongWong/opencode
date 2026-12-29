# Phase 4: Session Projection, Status & Relative Time - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-27
**Phase:** 4-session-projection-status-relative-time
**Areas discussed:** No user-preference questions; requirements lock status/time/projection semantics, remaining choices are reversible technical decisions.

---

## Decided autonomously

| Area | Question | Decision | Why cheap to undo |
|------|----------|----------|-------------------|
| Baseline | Existing implementation handling? | Retain/audit/fix Phase 4 gaps only | Local audit/patch |
| Status source | Where derivation lives? | Host adapter projects official read-only status DTO; feature maps priority/icons/time (P2) | Localized adapter boundary |
| Session query | Query source? | Official snapshot/event channel or equivalent read-only query with exact-directory filter | Wiring change localized |
| Time clock | Update scheduling? | Shared minute-level clock/quantized buckets, no per-row timers | Display scheduling change |
| Evidence | Validation scope? | Model/Story + build/check/code audit; real-host pending records | Verification discipline |

## the agent's Discretion

- Story/fixture observation details, trigger keys, display formatting details within locked STAT/time/UI-SPEC requirements, and implementation ordering.

## Deferred Ideas

- No new deferred items; UI-05 waterline, REG-10 probe, `@` short paths, add-after-auto-open, orphan expanded-key cleanup remain deferred; real-host acceptance remains Phase 3/5 evidence.
