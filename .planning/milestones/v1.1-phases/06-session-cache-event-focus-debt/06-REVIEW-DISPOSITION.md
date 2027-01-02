---
phase: 06
review: 06-REVIEW.md
titles: json
findings:
  - id: WR-05
    severity: warning
    disposition: open
    title: "Impossible-state guard — `current_stamp.unwrap_or_else` fallback is unreachable after the `expanded` domain switch (prior WR-04, still present)"
  - id: IN-02
    severity: info
    disposition: open
    title: "Cargo-culted pattern — `shrink_caches_after_bulk_change` remains a no-op on `BTreeMap`/`BTreeSet` (prior IN-01, still present)"
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "`trim_directory_entries` target formula non-converges and forces perpetual per-frame `WORKSPACE_REGISTRY` slot bumps"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "`prepare` steps focus restoration with the real clock on a discarded `Tx::default()`, stranding `PendingRestore` wakes and dropping `Tracking` state"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "`row_index` bulk rebuild assigns recency `seq` in reverse-chronological `BTreeMap` key order, so `trim_row_index` evicts the newest sessions first"
  - id: WR-03
    severity: warning
    disposition: fixed
    title: "`expanded_changed` passes a singleton `protected` set, letting `request_row` evict other expanded rows' cached snapshots"
  - id: WR-04
    severity: warning
    disposition: open
    title: "Impossible-state guard — `current_stamp.unwrap_or_else` fallback is unreachable after the `expanded` domain switch"
  - id: IN-01
    severity: info
    disposition: open
    title: "Cargo-culted pattern — `shrink_caches_after_bulk_change` is a no-op on `BTreeMap`/`BTreeSet`"
open: 4
total: 8
recorded: 2026-12-30T17:03:53.165Z
---

# Phase 06: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-05 | warning | open | - |
| IN-02 | info | open | - |
| CR-01 | critical | fixed | 06-REVIEW-FIX.iter2.md (not in the current review) |
| WR-01 | warning | fixed | 06-REVIEW-FIX.iter2.md (not in the current review) |
| WR-02 | warning | fixed | 06-REVIEW-FIX.iter2.md (not in the current review) |
| WR-03 | warning | fixed | 06-REVIEW-FIX.iter2.md (not in the current review) |
| WR-04 | warning | open | - (not in the current review) |
| IN-01 | info | open | - (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
