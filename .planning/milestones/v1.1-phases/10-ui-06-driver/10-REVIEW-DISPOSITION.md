---
phase: 10
review: 10-REVIEW.md
titles: json
findings:
  - id: WR-08
    severity: warning
    disposition: fixed
    title: "`SessionStore::moved` overrides outlive the attempt and become stale on later moves, dropping a live recent session"
  - id: WR-09
    severity: warning
    disposition: fixed
    title: "Fetched-hit deletion/move of any fetched session aborts the entire add attempt, not only the selected recent session"
  - id: WR-05
    severity: warning
    disposition: fixed
    title: "`StaleLocation` pending cancel flag cancels the replacement probe wake armed in the same poll"
  - id: WR-06
    severity: warning
    disposition: fixed
    title: "`CancelQueued` drops queued add-open session jobs without producing a completion"
  - id: WR-07
    severity: warning
    disposition: fixed
    title: "Deletion or move arriving before the Driver-A fetch completion is untracked and can be reintroduced by the stale snapshot"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "`ProbeControl::CancelQueued` discards completed add-open fetch completions"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "`OpenRecent` liveness accepts a deleted or moved session from the stale fetch snapshot"
  - id: WR-03
    severity: warning
    disposition: fixed
    title: "`open_draft_in` adapter checks `replaces_composer` after official state mutation"
  - id: WR-04
    severity: warning
    disposition: fixed
    title: "`StaleLocation` reset drops the pending probe wake cancel"
open: 0
total: 9
recorded: 2027-01-01T17:43:06.755Z
---

# Phase 10: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-08 | warning | fixed | 10-REVIEW-FIX.md |
| WR-09 | warning | fixed | 10-REVIEW-FIX.md |
| WR-05 | warning | fixed | 10-REVIEW-FIX.iter3.md (not in the current review) |
| WR-06 | warning | fixed | 10-REVIEW-FIX.iter3.md (not in the current review) |
| WR-07 | warning | fixed | 10-REVIEW-FIX.iter3.md (not in the current review) |
| WR-01 | warning | fixed | 10-REVIEW-FIX.iter2.md (not in the current review) |
| WR-02 | warning | fixed | 10-REVIEW-FIX.iter2.md (not in the current review) |
| WR-03 | warning | fixed | 10-REVIEW-FIX.iter2.md (not in the current review) |
| WR-04 | warning | fixed | 10-REVIEW-FIX.iter2.md (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
