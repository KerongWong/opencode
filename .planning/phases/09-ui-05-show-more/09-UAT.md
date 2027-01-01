---
status: testing
phase: 09-ui-05-show-more
source: [09-VERIFICATION.md]
started: 2027-01-01T05:45:00Z
updated: 2027-01-01T05:45:00Z
---

## Current Test

number: 1
name: Human visual/keyboard Show more acceptance (09-UI-REVIEW): focus ring, keyboard traversal per DC-19, accessible name/description, hover/focus text state, themes/RTL/reduced-motion, and scroll-into-view after non-terminal activation
expected: |
  Visible focus ring on Show more; Up/Down/Home/End reach it only when rendered; terminal click focuses owning header; accessible description adds context instead of duplicating the name; non-terminal activation keeps focused button in view; text visibly highlights on keyboard focus
awaiting: user response

## Tests

### 1. Human visual/keyboard Show more acceptance (09-UI-REVIEW): focus ring, keyboard traversal per DC-19, accessible name/description, hover/focus text state, themes/RTL/reduced-motion, and scroll-into-view after non-terminal activation
expected: Visible focus ring on Show more; Up/Down/Home/End reach it only when rendered; terminal click focuses owning header; accessible description adds context instead of duplicating the name; non-terminal activation keeps focused button in view; text visibly highlights on keyboard focus
result: [pending]

### 2. Real-host auto-lift zero-write observation: drive a working/approval/input or selected session below the waterline in an expanded row and verify index+1 reveal with client workspace-registry.v1 value/updated_at unchanged
expected: Row reveals index+1 without click; zero client storage write after settle; no viewport scroll
result: [pending]

### 3. Fold/reopen waterline reset: fold an expanded wl-many-style row and reopen it; verify stored baseline max(5, required_at_fold) and no bare-5 bounce or persisted write
expected: Reopened slice starts at merged baseline; persisted expanded toggles normally with zero waterline in storage
result: [pending]

### 4. Non-click Show more unmount focus recovery (09-REVIEW WR-02) and remove/re-add waterline reset (09-REVIEW WR-01)
expected: If a background refresh/availability/lift removes the focused Show more button, keyboard focus lands on the owning visible header; removing then re-adding the same directory starts from baseline waterline
result: [pending]

## Summary

total: 4
passed: 0
issues: 0
pending: 4
skipped: 0
blocked: 0

## Gaps
