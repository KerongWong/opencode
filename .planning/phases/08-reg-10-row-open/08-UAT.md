---
status: complete
phase: 08-reg-10-row-open
source: [08-VERIFICATION.md]
started: 2026-12-31T08:30:00Z
updated: 2026-12-31T20:36:39.017Z
---

## Current Test

[testing complete]

## Tests

### 1. AVL-11 keyboard context menu, drag reorder, and rename on unavailable rows
expected: Menu lists Rename/Remove workspace; Rename changes local title only; reorder persists only visible order; Escape/Cancel has zero side effects
result: pass
note: Agent-run headless Story (Workspaces/Registry variant Availability, persists()==false) via --script/--tree on the built opencode-desktop.exe. Observed Shift+F10 on unavailable row opens menu with Rename and Remove workspace; rename via dialog changed only title (directory unchanged); menu Escape and rename-dialog Escape left document unchanged; dragging an unavailable row onto the first row reordered visible rows and rewrote only the visible entries' order values (0..3). Real-host menu/remove evidence remains the existing post8b observations; real SQLite persistence was not exercised by the Story fixture.

### 2. Human-attended visual/UIA acceptance (Phase 12 ACC-02..05)
expected: Per 08-UI-SPEC: themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip; remains pending (manual/human-attended)
result: skipped
reason: "Deferred follow-up: Requires human-attended visual/UIA acceptance across themes, RTL/LTR, widths, reduced-motion, focus, UIA tree and tooltips; agent runtime evidence cannot substitute for human visual review. User deferred UI acceptance for now (low UI requirements); tracked under Phase 12 ACC-02..05 human-attended acceptance"

### 3. Optional real-host scenarios not observed in 08-08/08-09 gap rounds (cross-scope late LResolved discard, scope-keyed stale_l clear, empty-pending SingleRows idle)
expected: A stale LResolved from a previous scope is discarded with zero state effect and the active scope's own LResolved is accepted; a same-string l from another scope does not short-circuit row probes; added-then-removed row produces no AllVisible probe round
result: skipped
reason: "Deferred follow-up: Optional isolated real-host synthetic harness was not run; these scenarios remain code-audit-only (08-09 recorded not_drivable codes) and require the isolated proxy/inspect harness on the final binary"

## Summary

total: 3
passed: 1
issues: 0
pending: 0
skipped: 2
blocked: 0

## Deferred Follow-Ups

```yaml
- test: 2
  idea: "Human-attended visual/UIA acceptance (themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip) deferred by user; low UI requirements. Covered by Phase 12 ACC-02..05 human-attended acceptance."
  deferred_at: 2027-01-01
- test: 3
  idea: "Optional real-host synthetic scenarios (cross-scope late LResolved discard, scope-keyed stale_l clear, empty-pending SingleRows idle) require an isolated proxy/inspect harness on the final binary; code-audit-only evidence recorded in 08-09."
  deferred_at: 2027-01-01
```

## Gaps
