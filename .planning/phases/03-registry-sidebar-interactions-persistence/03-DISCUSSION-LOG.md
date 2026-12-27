# Phase 3: Registry Sidebar Interactions & Persistence - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-27
**Phase:** 3-registry-sidebar-interactions-persistence
**Areas discussed:** None requiring user preference; all grey areas were reversible technical choices governed by locked requirements/UI contracts/existing baseline.

---

## Decided autonomously

| Area | Question | Decision | Why cheap to undo |
|------|----------|----------|-------------------|
| Baseline | Treat existing working-tree implementation? | Retain/audit/fix Phase 3 gaps only | Localized audit/patch |
| UI primitives | Row/menu/dialog implementation? | Reuse official Rune overlay, DialogSize, semantic tokens, i18n keys | Local UI wiring |
| Persistence | Write gate? | Existing StoragePort + hydration gate + changed && Ready && persists | Internal coordination |
| Scroll | rAF coalescing/restore? | ≤1 write/frame; restore only scrollTop==0; fix set_scroll_top/sync_scroll ordering | Internal scroll flow |
| Evidence | Verification split? | Separate model/Story, build/check, real-host; record pending if blocked | Verification discipline |

## the agent's Discretion

- Dialog copy layout, menu item ordering, focus trap details, exact Story trigger keys, and implementation ordering within the locked requirements/UI contracts.

## Deferred Ideas

- No new deferred items; D2–D5 and orphan expanded-key cleanup remain deferred; session projection/status/time is Phase 4; retained-scope acceptance/HIST is Phase 5.
