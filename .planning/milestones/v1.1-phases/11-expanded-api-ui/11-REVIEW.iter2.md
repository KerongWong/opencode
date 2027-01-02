---
phase: 11-expanded-api-ui
reviewed: 2027-01-01T20:10:30Z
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
  warning: 1
  info: 2
  total: 3
  necessity: 0
status: issues_found
---

# Phase 11: Code Review Report

**Reviewed:** 2027-01-01T20:10:30Z
**Depth:** standard
**Files Reviewed:** 12
**Status:** issues_found

## Summary

Reviewed the Phase 11 orphan-`expanded` maintenance implementation across the model (`raw_protected_keys`, `orphan_expanded_count`, `remove_orphan_expanded_keys`, dead `version`/`with_scroll_top` cleanup), the dedicated `Phase::Ready` write gate (`maintenance.rs`), per-scope `raw_protected` hydration/rebuilds, the exhaustive `DialogState::MaintainExpanded` wiring, the sidebar footer entry and confirmation dialog, the desktop overlay registration, Story variant 11 and the en/zh locale additions.

The core maintenance path is consistent with DC-10 / DC-20 / DC-21 and ORM-01..ORM-09: Definition A protection is computed from raw `from_json`-valid entries ∪ live entries, cleanup reads only the captured scope, returns before `registry_mut()` at zero orphans, re-checks `Phase::Ready` inside the single mutable block, writes storage once only when `removed > 0 && persists()`, and never touches `scrollTop`/`entries`/ordinary `remove`. The 0-orphan/not-ready footer states, non-destructive dialog (Cancel autofocus, Contrast Confirm, `disabled` + `not_allowed`, zero-write dismissal paths), overlay ordering, focus fallbacks, and en/zh plural keys match the UI contract. `entry_for_key` was correctly retained because `add_open.rs` (Phase 10) consumes it; `test`/story/check artifacts were inspected against source rather than trusted from summaries (read-only `bash scripts/guardrails.sh` passed 14/14, feature clippy `-D warnings` and `cargo check -p opencode-desktop` were clean for touched files).

No critical defects were found. One minor logic bug remains in Story variant 11's detail cycling and two minor quality issues are noted below.

## Warnings

### WR-01: Variant 11 detail index never reaches `m5` ("remove no-op matrix")

**File:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs:461` (with `:386`)
**Issue:** `advance_maintenance` advances `MAINT_DEMO_STEP` with `(prev + 1) % 4` (`v11.rs:386`), so the counter only ever holds `0..=3`. `panel11` computes its detail selector with `let idx = MAINT_DEMO_STEP.get() % 5;` (`v11.rs:461`) and indexes the five-element `b = [m1, m2, m3, m4, m5]` array (`v11.rs:457`). Because `get()` can never be 4, `b[4].1` (the detailed `remove` no-op matrix lines for `m5`) is unreachable through the Story trigger; only the one-line summary row shown in the labels loop is ever visible. This is a Story observation correctness defect (inconsistent modulo ranges between producer and consumer).

**Fix:** Keep the two bounds consistent and make all five scenarios reachable. For example, advance a dedicated 5-step cycle and map only the applicable steps to actions:

```rust
// v11.rs:386
let step = (MAINT_DEMO_STEP.get() + 1) % 5;
MAINT_DEMO_STEP.set(step);
// ... keep open/confirm/clean guarded to steps 1/2/3 (step 4 is a follow-up no-op)
```

Alternatively track the detail scenario with its own 5-step index so `panel11` can select `b[0..=4]` without changing the dialog action sequence.

## Info

### IN-01: Stale `v11.rs` module documentation still describes only variant 7

**File:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs:1`
**Issue:** The module doc comment still says `//! Story variant 7 (\`Scroll restore & retry\`)...`, although the file now implements variant 7 through variant 11 (including Phase 10's add auto-open and Phase 11's orphan maintenance panels). This is misleading for maintainers navigating the compressed file.
**Fix:** Update the header to describe the file as shared story panels for variants 7–11, and optionally refresh the stale `0..6` range comments on the `WL_DEMO_STEP`/`ADD_OPEN_DEMO_STEP` thread locals to match the actual `% 6` (`0..=5`) ranges.

### IN-02: Hard-coded maintenance element key duplicated between `.key(...)` and focus-return target

**File:** `packages/desktop/features/workspace-registry/src/view.rs:655` and `packages/desktop/features/workspace-registry/src/view.rs:686`
**Issue:** The element key `"registry-maintain-expanded"` is spelled as a literal twice: once in `.key("registry-maintain-expanded")` and again as the `return_focus` string passed to `open_maintenance_dialog`. If either literal is edited independently, `cancel_dialog` will attempt to restore focus to a non-existent key after Cancel/Escape. The dialog overlay and Story both rely on this key.
**Fix:** Introduce a crate-visible constant (for example `pub(crate) const MAINTAIN_ROW_KEY: &str = "registry-maintain-expanded";` near `UI_SMALL`/`ROW_H`) and use it for both `.key(MAINTAIN_ROW_KEY)` and `Some(MAINTAIN_ROW_KEY.to_owned())` (and, if desired, in Story/audit references), so the trigger key and focus-restore target cannot drift.

---

_Reviewed: 2027-01-01T20:10:30Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
