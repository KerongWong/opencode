---
status: complete
phase: 09-ui-05-show-more
source: [09-VERIFICATION.md]
started: 2027-01-01T05:45:00Z
updated: 2027-01-01T12:03:33.924Z
---

## Current Test

[testing complete]

## Tests

### 1. Human visual/keyboard Show more acceptance (09-UI-REVIEW): focus ring, keyboard traversal per DC-19, accessible name/description, hover/focus text state, themes/RTL/reduced-motion, and scroll-into-view after non-terminal activation
expected: Visible focus ring on Show more; Up/Down/Home/End reach it only when rendered; terminal click focuses owning header; accessible description adds context instead of duplicating the name; non-terminal activation keeps focused button in view; text visibly highlights on keyboard focus
result: skipped
reason: "Deferred follow-up: Requires human-attended visual/keyboard acceptance (focus ring, keyboard traversal, themes/RTL/reduced-motion, accessible name/description, non-terminal focus retention/scroll, focus text highlight); agent-run code fixes applied for 09-UI-REVIEW warnings (duplicate accessible description removed, hover_group_focus added, non-terminal scroll_into_view added) but human-attended visual/keyboard verification not performed; tracked under Phase 12 ACC-02..05 human-attended acceptance"

### 2. Real-host auto-lift zero-write observation: drive a working/approval/input or selected session below the waterline in an expanded row and verify index+1 reveal with client workspace-registry.v1 value/updated_at unchanged
expected: Row reveals index+1 without click; zero client storage write after settle; no viewport scroll
result: skipped
reason: "Deferred follow-up: Real-host auto-lift zero-write observation requires live runtime with working/approval/input or selected session below the waterline; 09-04 recorded lift_real_host_not_observed and Phase 12 ACC-05 owns the real-host auto-lift zero-write record"

### 3. Fold/reopen waterline reset: fold an expanded wl-many-style row and reopen it; verify stored baseline max(5, required_at_fold) and no bare-5 bounce or persisted write
expected: Reopened slice starts at merged baseline; persisted expanded toggles normally with zero waterline in storage
result: skipped
reason: "Deferred follow-up: Fold/reopen waterline runtime interaction observation requires human/real-host interaction (only pure fold_reset Story math wl3 and code audit exist); tracked under Phase 12 ACC-02..05 human-attended acceptance"

### 4. Non-click Show more unmount focus recovery (09-REVIEW WR-02) and remove/re-add waterline reset (09-REVIEW WR-01)
expected: If a background refresh/availability/lift removes the focused Show more button, keyboard focus lands on the owning visible header; removing then re-adding the same directory starts from baseline waterline
result: skipped
reason: "Deferred follow-up: Non-click Show more unmount focus recovery (09-REVIEW WR-02) and remove/re-add waterline reset (09-REVIEW WR-01) are unexercised human/keyboard interaction paths; open review warnings remain tracked and verification is covered by Phase 12 ACC-02..05 human-attended acceptance"

## Summary

total: 4
passed: 0
issues: 0
pending: 0
skipped: 4
blocked: 0

## Deferred Follow-Ups

```yaml
- test: 1
  idea: "Human visual/keyboard Show more acceptance (focus ring, keyboard traversal, themes/RTL/reduced-motion, accessible description, non-terminal focus retention/scroll, focus text highlight); code fixes for 09-UI-REVIEW warnings applied but human visual/keyboard acceptance remains pending. Covered by Phase 12 ACC-02..05 human-attended acceptance."
  deferred_at: 2027-01-01
- test: 2
  idea: "Real-host auto-lift zero-write observation requires live runtime attention/selection below the waterline; 09-04 recorded lift_real_host_not_observed. Owned by Phase 12 ACC-05."
  deferred_at: 2027-01-01
- test: 3
  idea: "Fold/reopen waterline runtime reset observation requires human/real-host interaction; only pure fold_reset Story math and code audit exist. Covered by Phase 12 ACC-02..05 / ACC-05."
  deferred_at: 2027-01-01
- test: 4
  idea: "Non-click Show more unmount focus recovery (WR-02) and remove/re-add waterline reset (WR-01) are unexercised interaction paths; covered by Phase 12 ACC-02..05."
  deferred_at: 2027-01-01
```

## Gaps
