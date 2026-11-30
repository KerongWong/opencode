---
phase: 08-fold-persistence
review: 08-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "`home.spec.ts` uses `tabKey` and `expectSessionTitle` without importing them"
  - id: IN-01
    severity: info
    disposition: open
    title: "FOLD-02's \"new directory auto-expands and stays expanded after restart\" has no automated coverage"
  - id: IN-02
    severity: info
    disposition: open
    title: "The fold test seeds only the local server's document, so the per-server isolation must-have is not exercised"
open: 2
total: 3
recorded: 2026-12-01T00:00:00.000Z
---

# Phase 08: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | Restored `tabKey` (`../utils/app`) and `expectSessionTitle` (`../utils/waits`) imports; `bun check --no-script e2e/regression/home.spec.ts` now reports no type errors. |
| IN-01 | info | open | - |
| IN-02 | info | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
