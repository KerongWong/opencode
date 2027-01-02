---
status: complete
phase: 12-owner
source: [12-VERIFICATION.md]
started: 2027-01-01T22:45:00Z
updated: 2027-01-01T22:55:00Z
---

## Current Test

[testing complete]

## Tests

### 1. Execute the ACC-02 human-attendance rows in 12-HUMAN-ATTENDED-CHECKLIST.md (HIST-01..05 live ON and OFF)
expected: All ACC-02 rows observed by a human in live sessions and recorded with date, clean binary SHA-256, `attendance: human-attended live`, presets/flags and per-row notes
result: skipped
reason: "Deferred follow-up: Every ACC-02 row is unobserved by a human and remains literally pending (manual/human-attended); Story/code-audit/synthetic evidence cannot close it. Durable record lives in 12-HUMAN-ATTENDED-CHECKLIST.md and backlog 999.1/999.3/999.5/999.6."

### 2. Execute the ACC-03 human-attendance rows (themes, RTL/LTR, widths, narrow, reduced-motion, Show more/lifted rows, unavailable row, maintenance footer/dialog, status icons, zero truncation/occlusion)
expected: All 8 ACC-03 visual/theme/RTL/width/motion rows observed by a human and recorded in the attendance schema
result: skipped
reason: "Deferred follow-up: Visual appearance, theme tokens, RTL/mixed-direction rendering, narrow-width layout and motion require a human observer; Story/headless trees cannot verify pixels. Durable record lives in 12-HUMAN-ATTENDED-CHECKLIST.md and backlog 999.1/999.9/999.13."

### 3. Execute the ACC-04 human-attendance rows (keyboard-only headers, menus, quick-new/More reach, Up/Down/Home/End, Show more focus ring, dialog focus trap/return, server-switch/mode-off dialog close, UIA roles/names/descriptions)
expected: All 7 ACC-04 keyboard/UIA rows observed by a human with assistive tech and recorded in the attendance schema
result: skipped
reason: "Deferred follow-up: Keyboard-only traversal, real focus ring/autofocus/focus-return behavior and Windows UIA output require human-assisted observation. Durable record lives in 12-HUMAN-ATTENDED-CHECKLIST.md and backlog 999.1/999.12."

### 4. Execute the ACC-05 human sub-rows (Inbox removed-workspace reachability/deep link/re-add identity, non-blocking Toast, rapid interleaved scope/mode/add/picker/probe stress, full official Tabs/Sessions/Projects manual regression ON/OFF)
expected: All 4 ACC-05 human sub-rows observed by a human and recorded in the attendance schema
result: skipped
reason: "Deferred follow-up: These rows are explicitly human-attended and remain pending (manual/human-attended). Durable record lives in 12-HUMAN-ATTENDED-CHECKLIST.md and backlog 999.7/999.9."

### 5. EVL-02 human browser acceptance: build a fresh current wasm/Web bundle once toolchain exists (`pwsh`, `wasm-bindgen` 0.2.129, `target/web`) and human-attend the P-23 browser matrix
expected: Fresh bundle built/served, P-23 rows observed in browser and labelled, human browser acceptance recorded
result: skipped
reason: "Deferred follow-up: Blocked by absent pwsh, absent wasm-bindgen 0.2.129 CLI and absent target/web; all browser rows are blocked/pending by design and human browser acceptance remains pending (manual/human-attended). Recorded in 12-EVL-WEB-PHASE4.md."

### 6. Re-run EVL-03 non-truncation probe, ACC-05 real-host rows and ACC-01 native smoke on current rebuilt binary SHA-256 `3b1debbf...` (after CR-01/WR-01/WR-02), or record a dated decision accepting the pre-fix binary evidence
expected: Evidence bound to the binary actually on disk, or an explicit recorded acceptance decision; earlier evidence stays honestly labelled as bound to pre-fix clean binary `a25fac7d...`
result: skipped
reason: "Deferred follow-up: 12-05/12-EVL-HOSTPLATFORM records are bound to pre-fix binary a25fac7d...; CR-01/WR-01/WR-02 fixed post-review source and rebuilt to 3b1debbf..., and temporary harness was cleaned up. Current source verified by code audit + feature/desktop build + Story runs; runtime re-execution deferred to backlog 999.15/999.16/999.17."

### 7. Decide whether to add dated append-only errata/notes for post-review documentation drift (12-EVL-BOOTEDDIRTY.md, 12-EVL-HOSTPLATFORM.md, 12-SECURITY.md, 12-ACCEPTANCE-MATRIX.md)
expected: Either dated append-only notes align the records with current code, or the drift is explicitly accepted as historical record bound to the pre-fix source
result: skipped
reason: "Deferred follow-up: Artifacts were intentionally left unedited after the 12-05 review fix; they remain honest historical records bound to pre-fix source, with post-fix source verification captured in 12-REVIEW-FIX.md and 12-VERIFICATION.md. Owner may add dated errata later (backlog 999.18)."

## Summary

total: 7
passed: 0
issues: 0
pending: 0
skipped: 7
blocked: 0

## Deferred Follow-Ups

```yaml
- test: 1
  idea: "ACC-02 human-attendance rows (HIST-01..05 live ON/OFF and related). Durable record in 12-HUMAN-ATTENDED-CHECKLIST.md."
  deferred_at: 2027-01-01
- test: 2
  idea: "ACC-03 human-attendance visual/theme/RTL/width/motion rows. Durable record in 12-HUMAN-ATTENDED-CHECKLIST.md."
  deferred_at: 2027-01-01
- test: 3
  idea: "ACC-04 human-attendance keyboard/UIA rows. Durable record in 12-HUMAN-ATTENDED-CHECKLIST.md."
  deferred_at: 2027-01-01
- test: 4
  idea: "ACC-05 human sub-rows (Inbox/Toast/rapid stress/official regression). Durable record in 12-HUMAN-ATTENDED-CHECKLIST.md."
  deferred_at: 2027-01-01
- test: 5
  idea: "EVL-02 human browser acceptance blocked on pwsh/wasm-bindgen 0.2.129/target/web; P-23 browser matrix pending."
  deferred_at: 2027-01-01
- test: 6
  idea: "Re-run EVL-03 non-truncation probe / ACC-05 real-host rows / ACC-01 native smoke on post-review binary 3b1debbf... or record dated acceptance of pre-fix evidence."
  deferred_at: 2027-01-01
- test: 7
  idea: "Add dated append-only errata for post-review documentation drift or accept historical records bound to pre-fix source."
  deferred_at: 2027-01-01
```

## Gaps
