---
quick: 261130-onz
phase: quick
plan: 261130-onz
title: Refresh workspace sidebar rows on session activity
status: complete
date: 2026-11-30
type: execute
wave: 1
subsystem: workspace-sidebar
tags: [sidebar, sessions, events, refresh]
requires:
  - packages/app/src/workspace-sidebar/sessions.ts
provides:
  - workspace-sidebar rows refetch on prompt admission and run end
affects:
  - packages/app/src/workspace-sidebar/sessions.ts
tech-stack:
  added: []
  patterns:
    - per-type ctx.data.on subscriptions guiding the existing coalesced schedule(key)
key-files:
  created: []
  modified:
    - packages/app/src/workspace-sidebar/sessions.ts
    - packages/app/src/workspace-sidebar/sessions.test.ts
decisions:
  - Subscribe only to prompt admission and run-end events; step-level events are skipped because the admitted prompt is already recent and the run end settles the final time.
  - Skip `session.execution.interrupted` when `reason === "shutdown"` because the server does not advance `time.updated` there, mirroring packages/app/src/runtime/server/data.ts.
metrics:
  duration: ~10min
  completed: 2026-11-30
actuals:
  tokens: 1362
  tasks: 2
  commits: 1
  plan_head_before: f165a893e10ba277b042c0a89ae63d3757296097
  plan_head_after: 112657e190c3e6794c75ccb111c949f40f0dace4
---

# Quick 261130-onz: Refresh workspace sidebar rows on session activity

Each workspace-sidebar row's `session.list` snapshot now follows server-side session activity: the row refetches on prompt admission and on run end, so its relative age and ordering stop freezing after a conversation.

## Tasks

### Task 1: Finalize activity-event refresh in createWorkspaceSessions

- `SESSION_ACTIVITY_EVENTS` is a `const` tuple of `session.inbox.enqueued`, `session.execution.succeeded`, `session.execution.failed`, `session.execution.interrupted`, typed `as const satisfies OpenCodeEvent["type"][]`.
- Inside the existing event-subscription `createEffect`, after the five unchanged lifecycle handlers, each activity type registers `onCleanup(ctx.data.on(type, …))`.
- The handler returns early for a shutdown interruption, resolves the session's row through `sessionRows`, and calls the existing coalesced `schedule(key)`.
- `schedule`, `refreshRow`, `fetchRow`, and all lifecycle handlers are unchanged; no new state.

### Task 2: Finalize the regression test in sessions.test.ts

- `setup()` now carries a `handlers` map and a `ctx.data.on` that registers handlers and returns a cleanup, replacing the previous empty `ctx.data`.
- An `emit(type, data)` helper builds an `OpenCodeEvent` and dispatches to the registered handlers.
- One regression test loads two sessions, emits `session.inbox.enqueued` and asserts a single refetch plus the server-ordered row, emits a shutdown `session.execution.interrupted` and asserts no refetch, then emits `session.execution.succeeded` and asserts one refetch.

## Verification

- `bun test --cwd packages/app --conditions=browser --isolate --preload ../ui/test/solid-jsx.ts --preload ./happydom.ts src/workspace-sidebar` → **149 pass, 0 fail** (235 expect calls, 5 files).
- `bun run --cwd packages/app typecheck` → **no type errors in 2,566 files**.
- Falsifiability check: temporarily disabling the activity loop made the new test fail (`listCalls` stayed `[]`), then the loop was restored exactly before the real run.
- The commit touches only the two scoped files; no deletions.

## Deviations from Plan

None — the pre-existing candidate matched the contract with no corrections required.

## Known Stubs

None.

## Self-Check: PASSED

- `packages/app/src/workspace-sidebar/sessions.ts` — present, committed.
- `packages/app/src/workspace-sidebar/sessions.test.ts` — present, committed.
- Commit `112657e190` is an ancestor of HEAD.
