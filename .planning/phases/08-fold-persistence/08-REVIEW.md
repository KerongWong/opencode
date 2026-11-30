---
phase: 08-fold-persistence
reviewed: 2026-11-30T16:49:00Z
depth: standard
files_reviewed: 2
files_reviewed_list:
  - packages/app/src/workspace-sidebar/sidebar.tsx
  - packages/app/e2e/regression/home.spec.ts
findings:
  critical: 1
  warning: 0
  info: 2
  total: 3
  necessity: 0
status: issues_found
---

# Phase 08: Code Review Report

**Reviewed:** 2026-11-30T16:49:00Z
**Depth:** standard
**Files Reviewed:** 2
**Status:** issues_found

## Summary

Scope was the two files changed after the previous verification: the sidebar (fold-state read/write and row open state) and the Home regression spec (cross-reload fold coverage). No structural-findings block was supplied for this run.

The phase-08 sidebar change is sound. Diffing `sidebar.tsx` against its pre-phase version (`70d4b9eb20..a2bede4347`) shows exactly the planned edit and nothing else: the component-local `ui.expanded` store is gone, `expanded()`/`toggle()`/`add()` go through `registry.expanded`/`registry.setExpanded`, and the IN-03 fix is intact — one derived `open = props.expanded && !props.unavailable` (line 533) drives `aria-expanded` (552), the chevron (574) and the content gate (606), so a restored-but-unavailable row announces folded and hides its content consistently. The only post-verification change to this file is an upstream import rename (`sidebar-organized` → `sidebar-customized`, which exists and exports `createSidebarActivityListener` at `sidebar-customized.tsx:719`). `bun check` reports no errors for this file.

The blocking problem is merge damage in `home.spec.ts`: the upstream merge `f165a893e1` took upstream's import block but kept this fork's call sites, leaving `tabKey` and `expectSessionTitle` referenced but not imported. The phase's own recorded gate command (`08-REVIEW-FIX.md:18`, `bun check --no-script ... e2e/regression/home.spec.ts`) now fails with four `TS2304` errors, and the three keeper tests that call those helpers throw `ReferenceError` at runtime. That is why phase 08 verification is stale: the fold case itself is fine, but the spec file no longer compiles.

The fold regression case (`home.spec.ts:306-352`) is intact and does what it claims for the expand direction: it asserts both seeded rows start folded, expands Alpha through the real row button, asserts the session row becomes visible, and after `page.reload()` asserts Alpha is still expanded while Beta is still folded — a write that only reached component memory would fail this. The collapse direction is weaker by construction (absence of a key and "never touched" both read as folded), but it still fails if a collapse leaves the persisted `true` behind, since the post-reload assertion would then read `true`.

Necessity was assessed against `necessity-review.md`; nothing qualified (the `!unavailable` gate and the fold-state reads all defend reachable states), so `necessity: 0`.

## Critical Issues

### CR-01: `home.spec.ts` uses `tabKey` and `expectSessionTitle` without importing them

**File:** `packages/app/e2e/regression/home.spec.ts:3-18` (imports), call sites at `:240`, `:255`, `:289`, `:294`
**Issue:** The import block no longer exports these two helpers, but the test bodies still call them. `git diff a2bede4347 HEAD -- packages/app/e2e/regression/home.spec.ts` shows the two import entries being removed while the call sites remain — the upstream merge took upstream's import list and kept this fork's tests. Consequences:

- `cd packages/app && bun check --no-script e2e/regression/home.spec.ts src/workspace-sidebar/sidebar.tsx` exits 1 with four `TS2304` errors (`Cannot find name 'expectSessionTitle'` at 240/255/294, `Cannot find name 'tabKey'` at 289). The same command is recorded as passing in `08-REVIEW-FIX.md:18`, so the phase's file-level gate no longer holds.
- Playwright transpiles without type-checking, so the suite still starts, but the three tests that reach these calls throw `ReferenceError` at runtime: "desktop Projects history opens the worktree session…" (240), "desktop Projects keeps the remote project as the next session's target…" (255), and "desktop Projects resumes the remembered tab when the window opens at Home" (289, 294).

The nested `storage` seed at 284-289 is also unreachable as a test because `tabKey` throws first, so a silent regression in the remembered-tab path would go unnoticed.

**Fix:** Restore both imports. Both symbols still exist and are imported this way by other specs (`waits.ts:10`, `app.ts:21`):

```ts
import {
  expectPath,
  holdRoute,
  NO_PROVIDER,
  project,
  REMOTE_SERVER,
  seed,
  SERVER,
  session,
  sessionHref,
  tabKey,
  T0,
} from "../utils/app"
// ...
import { APP_READY_TIMEOUT, expectAppVisible, expectSessionTitle } from "../utils/waits"
```

Then re-run `cd packages/app && bun check --no-script e2e/regression/home.spec.ts` and the three affected keeper tests before calling the phase verified.

## Info

### IN-01: FOLD-02's "new directory auto-expands and stays expanded after restart" has no automated coverage

**File:** `packages/app/e2e/regression/home.spec.ts:306-352`, `packages/app/src/workspace-sidebar/sidebar.tsx:340-344`
**Issue:** `08-01-SUMMARY.md:80` states "FOLD-01/FOLD-02 均有自动化证据", but the only fold test seeds its two rows directly into the persisted document and never exercises `add()`. The auto-expand after registering (`sidebar.tsx:343`, `registry.setExpanded(directoryKey(entry.directory, host), true)`) is the only place that behaviour is produced, and nothing tests it: `store.test.ts` covers only the pure `applyOrder`/`withTitle`/`adoptEntryDirectory` helpers, and `createWorkspaceRegistry` has no unit test anywhere (`createWorkspaceRegistry` appears only in `store.ts:88` and `sidebar.tsx:100`). Deleting that single `setExpanded` call would keep every test green while a newly added workspace stayed folded. This is a coverage gap, not a defect in the shipped logic.
**Fix:** Add a case that selects a folder through the Add-project picker on the sidebar, asserts the new row's `aria-expanded="true"` and one `page.reload()` later still `"true"`. If that flow cannot be driven with the current harness, record the add-then-restart half of FOLD-02 as manual verification instead of claiming automated evidence.

### IN-02: The fold test seeds only the local server's document, so the per-server isolation must-have is not exercised

**File:** `packages/app/e2e/regression/home.spec.ts:316`
**Issue:** The phase must-have is "折叠态按 rowKey 记录在 workspace-registry.v1 文档内，按 server scope 隔离". The test seeds `opencode.global.dat:workspace-registry.v1`, which is exactly the local scope's key: `servers.scope("sidecar")` resolves to `ServerScope.local` (`scope.ts:28`), and `Persist.serverGlobal` maps local scope to `Persist.global` (`storage.ts:456-458`). A regression that wrote fold state to the wrong scope (e.g. under a remote server's scoped document, `storage.ts:459`) would leave this test green. Low risk, and the scoping code is pre-existing, but the e2e does not prove the isolation claim it sits next to.
**Fix:** Extend the case with a remote server from `mockRemoteServer` plus its scoped registry document, and assert the two rows' fold state does not cross servers — or drop the isolation claim from this test's coverage and leave it to the scope unit tests.

---

_Reviewed: 2026-11-30T16:49:00Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
