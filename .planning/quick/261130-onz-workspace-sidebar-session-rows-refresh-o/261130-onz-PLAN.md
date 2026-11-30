---
quick: 261130-onz
date: 2026-11-30
mode: quick-full
type: execute
wave: 1
depends_on: []
files_modified:
  - packages/app/src/workspace-sidebar/sessions.ts
  - packages/app/src/workspace-sidebar/sessions.test.ts
autonomous: true

estimate:
  tokens: 18000
  raw_tokens: 12000
  tasks: 2
  confidence: high

must_haves:
  truths:
    - An admitted prompt (`session.inbox.enqueued`) refetches the owning row's `session.list`, so the row's relative age and session order follow the server.
    - A finished run (`session.execution.succeeded`, `session.execution.failed`, or a non-shutdown `session.execution.interrupted`) refetches the owning row.
    - A shutdown interruption (`session.execution.interrupted` with `reason === "shutdown"`) does NOT refetch, because the server does not advance `time.updated` there.
    - The five existing lifecycle handlers (`session.created`/`archived`/`unarchived`/`deleted`/`renamed`) are unchanged.
    - Events for sessions not mapped to a row (subagent/child sessions) are ignored.
  artifacts:
    - packages/app/src/workspace-sidebar/sessions.ts — `SESSION_ACTIVITY_EVENTS` set plus per-type `ctx.data.on(...)` subscriptions that call the existing coalesced `schedule(key)`.
    - packages/app/src/workspace-sidebar/sessions.test.ts — mock event emitter (`handlers` map + `emit`) and a regression test covering admitted prompt, shutdown interruption, and finished run.
  key_links:
    - SESSION_ACTIVITY_EVENTS loop → `ctx.data.on(type, …)` → `sessionRows.get(event.data.sessionID)` → `schedule(key)` → `refreshRow` → `fetchRow` → `session.list`
    - shutdown guard (`event.type === "session.execution.interrupted" && event.data.reason === "shutdown"`) short-circuits before `schedule`, mirroring packages/app/src/runtime/server/data.ts
    - sessions.test.ts `emit` → mocked `ctx.data.on` handler set → same production handler path
---

<objective>
Make each workspace-sidebar row's `session.list` snapshot follow server-side session activity. The row list is currently refreshed only by lifecycle events (`created`/`archived`/`unarchived`/`deleted`/`renamed`), so a conversation's relative time freezes and its order never changes after a prompt runs.

Purpose: The server advances `Session.Info.time.updated` on prompt admission (`session.inbox.enqueued`) and at run end (`session.execution.succeeded`/`failed`/`interrupted`). Subscribing to those events and reusing the existing coalesced `schedule(key)` keeps each row's age and ordering correct, and the shutdown interruption is skipped because the server does not advance time there.

Output: Activity-event subscriptions in `createWorkspaceSessions` plus a regression test proving admitted-prompt and finished-run refetch and shutdown-interruption non-refetch.

Note: A candidate implementation already exists uncommitted in the working tree (`git diff -- packages/app/src/workspace-sidebar`). This plan reviews and finalizes that candidate; it does not rewrite from scratch. It has been reviewed and matches the contract with no required corrections.
</objective>

<context>
@.planning/STATE.md
packages/app/src/workspace-sidebar/sessions.ts
packages/app/src/workspace-sidebar/sessions.test.ts
packages/app/src/runtime/server/data.ts
packages/client/src/promise/generated/types.ts
</context>

<tasks>

<task type="auto">
  <name>Task 1: Finalize activity-event refresh in createWorkspaceSessions</name>
  <files>packages/app/src/workspace-sidebar/sessions.ts</files>
  <action>
    Confirm and retain the uncommitted implementation in `packages/app/src/workspace-sidebar/sessions.ts`; edit only if the working tree deviates from this contract.

    Contract:
    - Import type `OpenCodeEvent` from `@opencode/client/promise` alongside `SessionInfo`.
    - Declare `SESSION_ACTIVITY_EVENTS` as a `const` tuple of `"session.inbox.enqueued"`, `"session.execution.succeeded"`, `"session.execution.failed"`, `"session.execution.interrupted"`, typed `as const satisfies OpenCodeEvent["type"][]`. Use a comment explaining why prompt admission and run end are read while step-level events are not.
    - Inside the existing `createEffect` that subscribes to server events, after the five unchanged lifecycle handlers (`session.created`, `session.archived`, `session.unarchived`, `session.deleted`, `session.renamed`), iterate `SESSION_ACTIVITY_EVENTS` and for each register `onCleanup(ctx.data.on(type, handler))`.
    - Handler: return early when `event.type === "session.execution.interrupted" && event.data.reason === "shutdown"` (the server does not advance `time.updated` here); otherwise resolve `const key = sessionRows.get(event.data.sessionID)` and call the existing coalesced `schedule(key)` when `key !== undefined`.
    - Do not modify `schedule`, `refreshRow`, `fetchRow`, the lifecycle handlers, or any other behavior. Do not add new state.

    Rationale: `session.inbox.enqueued` and the execution-end events are exactly the points the server advances `time.updated`; `schedule` already coalesces bursts per row. The shutdown guard mirrors `packages/app/src/runtime/server/data.ts`.
  </action>
  <verify>
    <automated>bun run --cwd packages/app typecheck</automated>
  </verify>
  <done>
    `sessions.ts` subscribes to the four activity events via `ctx.data.on`, skips only the shutdown interruption, resolves the session's mapped row through `sessionRows`, and calls `schedule(key)`; the five lifecycle handlers are byte-for-byte unchanged; `bun run --cwd packages/app typecheck` reports no type errors.
  </done>
</task>

<task type="auto">
  <name>Task 2: Finalize the regression test in sessions.test.ts</name>
  <files>packages/app/src/workspace-sidebar/sessions.test.ts</files>
  <action>
    Confirm and retain the uncommitted test changes in `packages/app/src/workspace-sidebar/sessions.test.ts`; edit only if the working tree deviates from this contract.

    Contract:
    - Import type `OpenCodeEvent` from `@opencode/client/promise`.
    - In `setup()`, add a `handlers` map (`Map<string, Set<(event: OpenCodeEvent) => void>>`). Replace the mocked `ctx.data` with a `data.on(type, handler)` that registers the handler in the map and returns a cleanup that removes it (use the existing SAFETY-comment style for the erased handler type).
    - Add an `emit(type, data)` helper that constructs an `OpenCodeEvent` (`{ id: "evt_test", type, created: Date.now(), data }`) and invokes the registered handlers for that type.
    - Add one regression test under `describe("createWorkspaceSessions")` that: loads a row with two sessions (`ses_old`, `ses_one`); clears `listCalls` and reorders the mock server list to `[ses_one, ses_old]`; emits `session.inbox.enqueued` for `ses_one` and asserts exactly one refetch of the row (`["D:/code/app"]`) and that the row's sessions reorder to `["ses_one", "ses_old"]`; clears `listCalls` and emits `session.execution.interrupted` with `reason: "shutdown"` and asserts no refetch; emits `session.execution.succeeded` and asserts exactly one refetch. Use the existing `await tick()` pattern.
    - Do not test-only seams in production code; do not assert values the production code merely echoes beyond the observable row state and the number of `session.list` calls.
  </action>
  <verify>
    <automated>bun test --cwd packages/app --conditions=browser --isolate --preload ../ui/test/solid-jsx.ts --preload ./happydom.ts src/workspace-sidebar</automated>
  </verify>
  <done>
    The new test fails against the old (unsubscribed) implementation and passes with the fix: admitted prompt refetches and reorders the row, shutdown interruption does not refetch, and a finished run refetches; the full `src/workspace-sidebar` suite is green (149 pass, 0 fail).
  </done>
</task>

</tasks>

<verification>
Run from the repository root:

- `bun test --cwd packages/app --conditions=browser --isolate --preload ../ui/test/solid-jsx.ts --preload ./happydom.ts src/workspace-sidebar`
- `bun run --cwd packages/app typecheck`

Both must pass. Confirm the diff touches only `packages/app/src/workspace-sidebar/sessions.ts` and `packages/app/src/workspace-sidebar/sessions.test.ts`.
</verification>

<success_criteria>
- A prompt admission and a finished run each refetch the owning row's `session.list` once per burst; a shutdown interruption does not.
- The row's age and ordering track the server after a conversation.
- Existing lifecycle refresh behavior is unchanged and no new production state is introduced.
- Both verification commands pass and only the two scoped files are modified.
</success_criteria>

<output>
Executor: after both checks pass, commit the two scoped files with a conventional message (for example `fix(app): refresh workspace sidebar rows on session activity`). Do not modify files outside the two scoped paths.
</output>
