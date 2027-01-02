---
phase: 11-expanded-api-ui
reviewed: 2027-01-01T20:17:00Z
depth: standard
files_reviewed: 12
files_reviewed_list:
  - packages/desktop/features/workspace-registry/src/maintenance.rs
  - packages/desktop/features/workspace-registry/src/model.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/dialog.rs
  - packages/desktop/features/workspace-registry/src/view.rs
  - packages/desktop/features/workspace-registry/src/project.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs
  - packages/desktop/crates/opencode-i18n/locales/rune/en.json
  - packages/desktop/crates/opencode-i18n/locales/rune/zh.json
findings:
  critical: 0
  warning: 0
  info: 2
  total: 2
  necessity: 0
status: issues_found
---

# Phase 11: Code Review Report

**Reviewed:** 2027-01-01T20:17:00Z
**Depth:** standard
**Files Reviewed:** 12
**Status:** issues_found

## Summary

Re-reviewed all 12 files in the current working tree after the WR-01 fix. WR-01 is resolved: `advance_maintenance` now advances `MAINT_DEMO_STEP` with `(prev + 1) % 5` (`v11.rs:386`), matching `panel11`'s `MAINT_DEMO_STEP % 5` detail selector (`v11.rs:461`) and the five-entry `b = [m1..m5]` array (`v11.rs:457`), so every detail scenario including `m5` ("remove no-op matrix") is reachable; the open/confirm/clean actions remain guarded to steps 1/2/3 (`v11.rs:389-391`), and step 4/0 only observe state.

The maintenance feature remains consistent with DC-10 / DC-20 / DC-21 and ORM-01..ORM-09: `raw_protected_keys` collects pre-`registrable` `from_json`-valid raw keys and is rebuilt at `install` and both persistent `hydrate_scope` decode arms (`lib.rs:86,149,197`); `protected_keys` unions raw + live entry keys; `clean_orphan_expanded` returns before any `registry_mut()` at zero orphans, re-checks `Phase::Ready` inside its single mutable block, writes storage once only when `removed > 0 && persists`, and never touches `entries`/`scrollTop`/ordinary remove semantics; `open_maintenance_dialog` / `confirm_maintenance` / `cancel_dialog` handle stale scope/generation, focus fallback, and overlay lifecycle; the sidebar footer, confirmation dialog, third overlay registration, Story variant 11, and en/zh locale keys are present and match the locked contract.

No critical or warning defects were found, and no necessity findings were identified (`necessity: 0`; `/Users/kerong/.config/opencode/gsd-core/references/necessity-review.md` was read). The two prior Info items are still present and are re-listed below; nothing new was introduced by the WR-01 fix.

## Info

### IN-01: Stale `v11.rs` module documentation still describes only variant 7

**File:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs:1`
**Issue:** The module doc comment still says `//! Story variant 7 (\`Scroll restore & retry\`)...`, although the file now implements variants 7 through 11 (scroll restore, availability, waterline, add auto-open, and Phase 11's orphan maintenance panels). The new `MAINT_DEMO_STEP` thread local (`v11.rs:20`) also lacks the range/trigger doc comment that its sibling step counters carry. This is misleading for maintainers navigating the compressed file.
**Fix:** Update the header to describe the file as shared story panels for variants 7–11, and add a brief `/// Variant-11 orphan-maintenance demo scenario index \`0..5\` cycled by \`'z'\`.` comment for `MAINT_DEMO_STEP` (and optionally normalize the `0..6` range comments on `WL_DEMO_STEP`/`ADD_OPEN_DEMO_STEP` to match their `% 6` = `0..=5` cycle).

### IN-02: Hard-coded maintenance element key duplicated between `.key(...)` and focus-return targets

**File:** `packages/desktop/features/workspace-registry/src/view.rs:655` and `packages/desktop/features/workspace-registry/src/view.rs:686` (also `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs:389`)
**Issue:** The element key `"registry-maintain-expanded"` is spelled as a literal in three places: the row's `.key("registry-maintain-expanded")`, the `return_focus` string passed to `open_maintenance_dialog`, and the Story's `open_maintenance_dialog` call. If the row key is edited independently of either return-focus string, `cancel_dialog` will try to restore focus to a non-existent element after Cancel/Escape, and the Story preview will target a missing key.
**Fix:** Introduce a crate-visible constant (for example `pub(crate) const MAINTAIN_ROW_KEY: &str = "registry-maintain-expanded";` near `UI_SMALL`/`ROW_H`) and use it for the `.key(...)`, the `return_focus` argument, and (if exported or mirrored) the Story call so the trigger key and focus-restore target cannot drift.

---

_Reviewed: 2027-01-01T20:17:00Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
