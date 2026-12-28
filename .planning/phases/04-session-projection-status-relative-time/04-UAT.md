---
status: testing
phase: 04-session-projection-status-relative-time
source: [04-VERIFICATION.md]
started: 2026-12-28T06:15:00.000Z
updated: 2026-12-28T06:15:00.000Z
---

## Current Test

number: 1
name: Live expanded-row session projection & lazy loading on the real host
expected: |
  Expanded rows show only exact-directory root non-archived sessions of the active server sorted activity desc + id asc capped at 50; no-session rows remain non-interactive empty copy with no ghost items; unloaded rows load once on expand without blocking; cached rows clear on scope/server switch; collapsed rows issue no session query/polling; server switch isolates rows.
awaiting: user response

## Tests

### 1. Live expanded-row session projection & lazy loading on the real host
expected: Expanded rows show only exact-directory root non-archived sessions of the active server sorted activity desc + id asc capped at 50; no-session rows remain non-interactive empty copy with no ghost items; unloaded rows load once on expand without blocking; cached rows clear on scope/server switch; collapsed rows issue no session query/polling; server switch isolates rows.
result: [pending]

### 2. Live official status parity and real-time status refresh
expected: One strict-priority mark per row with exact STAT-02 glyphs/tokens and static working ring on reduced motion/settled software; failed independent of unread; approval/input distinct; muted suppresses misleading failed/unread; visible rows update in real time; read/open clears unread to idle; collapsed rows show latest status when expanded.
result: [pending]

### 3. Live incremental event refresh, deletion, reconnect and staleness behavior
expected: Only related rows refresh; unmatched events do not trigger a full-table rescan; deleted sessions disappear immediately and are not revived; activity events coalesce/single-flight per row; shutdown interrupts are ignored; reconnect clears tombstones/caches and reloads the visible table once; stale/old-scope completions are discarded.
result: [pending]

### 4. Live keyboard/pointer session opening, focus and accessibility
expected: Session rows are role=button focusable with a 2pt focus ring and open via official open_session without creating duplicate sessions; no-session rows have no role/focus/press; focus order walks open tabs -> workspace headers -> rendered session rows with scroll-into-view; disappearing focused rows move focus to owning visible workspace header/next header/empty Add without stealing from dialogs/menus; status slot is a11y_hidden (including working ring) and row label/description expose status/title/age.
result: [pending]

### 5. Visual/theme/RTL/narrow/reduced-motion matrix for Phase 4 session rows
expected: Semantic tokens remain legible in all themes; status glyphs/time are readable and non-color-only; no overflow/occlusion/time wrapping/baseline jump at any width; RTL/LTR truncation, status slot, time and focus order remain correct; working ring is static under reduced motion/settled software and hover/focus/selection do not move status/time.
result: [pending]

### 6. Carried real-host persistence/scope gate (03-REAL-HOST-GATE.md)
expected: Seeded documents preserved; Registry documents persist/restore per scope with no cross-scope writes; Phase 4 session rows/status/time/events behave per scope; any blocked/unattended item (e.g., Web Windows/wasm platform caveat, full visual matrix) stays explicitly pending rather than assumed.
result: [pending]

## Summary

total: 6
passed: 0
issues: 0
pending: 6
skipped: 0
blocked: 0

## Gaps
