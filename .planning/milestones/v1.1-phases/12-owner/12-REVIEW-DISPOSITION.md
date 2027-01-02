---
phase: 12
review: 12-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "Normalized Windows UNC paths bypass `platform_mismatch_entries` and are silently rewritten/dropped cross-platform"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "`phase_tag == 2` promotion gates on a stale boot-time mismatch count instead of the fresh stored value"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "Impossible-state guard — redundant `other != platform` check in `platform_mismatch`"
open: 0
total: 3
recorded: 2027-01-01T22:36:16Z
---

# Phase 12: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | 12-REVIEW-FIX.md (not in the current review) |
| WR-01 | warning | fixed | 12-REVIEW-FIX.md (not in the current review) |
| WR-02 | warning | fixed | 12-REVIEW-FIX.md (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
