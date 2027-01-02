---
phase: 08
review: 08-REVIEW.md
titles: json
findings:
  - id: WR-01
    severity: warning
    disposition: open
    title: "Non-visible row completions are dropped without freeing their in-flight flight, and removed rows are still probed"
  - id: WR-02
    severity: warning
    disposition: open
    title: "Reconnect / scope-switch FetchL can miss its 12 s logical deadline behind already-running 10 s probe jobs"
  - id: WR-03
    severity: warning
    disposition: open
    title: "`State::open_keys` still uses the compile-target platform instead of the host platform"
  - id: IN-01
    severity: info
    disposition: open
    title: "Added/restored row probe queues raw caller spelling instead of the committed row directory"
  - id: IN-02
    severity: info
    disposition: open
    title: "Inconsistent `ProbeFailKind` for empty-`l` and pool fallback paths"
  - id: IN-03
    severity: info
    disposition: open
    title: "Stale-L invalidation can skip `CancelWake` when no replacement FetchL is scheduled"
  - id: IN-04
    severity: info
    disposition: open
    title: "Duplicate `Fixture` guard and redundant `ready` re-check in `availability::poll`"
  - id: IN-05
    severity: info
    disposition: open
    title: "Unreachable not-ready invalidation branch in `availability::poll`"
  - id: IN-06
    severity: info
    disposition: open
    title: "Pool `stale_l` remains a single-slot `(scope, l)` that any FetchL can clear for all scopes"
  - id: CR-01
    severity: critical
    disposition: open
    title: "Single-row round after `LFailed` wipes other rows' prior availability"
  - id: CR-02
    severity: critical
    disposition: open
    title: "`LocationNotFoundError` short-circuits all probes and never re-resolves `L`"
open: 11
total: 11
recorded: 2026-12-31T08:25:20.739Z
---

# Phase 08: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-01 | warning | open | - |
| WR-02 | warning | open | - |
| WR-03 | warning | open | - |
| IN-01 | info | open | - |
| IN-02 | info | open | - |
| IN-03 | info | open | - |
| IN-04 | info | open | - |
| IN-05 | info | open | - |
| IN-06 | info | open | - |
| CR-01 | critical | open | - (not in the current review) |
| CR-02 | critical | open | - (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
