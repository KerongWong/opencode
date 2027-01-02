---
phase: 11-expanded-api-ui
plan: "03"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, maintenance, i18n, dialog, overlay]
requires:
  - phase: 11-expanded-api-ui
    provides: "maintenance.rs API (maintenance_ready, orphan_expanded_count, open_maintenance_dialog, confirm_maintenance), DialogState::MaintainExpanded + State::maintenance_dialog_open + MAINTAIN_OVERLAY_ID from 11-01"
provides:
  - "crates/opencode-i18n/locales/rune/en.json: 10 rune.registry.maintenance.* keys (action, actionCount.one/.other, title, description, count.one/.other, confirm, noOrphans, loading)"
  - "crates/opencode-i18n/locales/rune/zh.json: 8 rune.registry.maintenance.* keys (action, actionCount.other, title, description, count.other, confirm, noOrphans, loading)"
  - "dialog.rs: pub fn maintenance_card (non-destructive role('dialog') card, live orphan count, Contrast Confirm disabled at 0, .autofocus() Cancel) + pub fn maintenance_view (sized_modal DialogSize::Normal + Fit::Content)"
  - "apps/desktop/src/workspace/registry.rs: third overlay registration for MAINTAIN_OVERLAY_ID (.above(REMOVE_OVERLAY_ID), registry_mode + maintenance_dialog_open gate, cancel_dialog dismiss, ACTION_DIALOG render)"
  - "view.rs: persistent footer maintenance row (key registry-maintain-expanded) inside registry-list-content after the visible.is_empty() branch, locked enabled/disabled state matrix, aria_disabled + opacity(0.6) + not_allowed, dual on_press guards; add_folder_row _s param with meaningless let _ = s; removed"
affects: [11-04, 11-05, 11-06]

actuals:
  tokens: 82000
  basis: touched
  tasks: 2
  commits: 0
  plan_head_before: 1d67a967cb51bc663fc967067221d5e117628f5b
  plan_head_after: 1d67a967cb51bc663fc967067221d5e117628f5b

tech-stack:
  added: []
  patterns:
    - "Plural i18n keys (en .one/.other, zh .other-only) inserted at the locked rune.registry.* position with plural! base names checked at compile time and by tables-check"
    - "Non-destructive maintenance modal: role('dialog'), Contrast Confirm, no Danger/danger_surface/alertdialog, live orphan count computed per render (never stored in DialogState)"
    - "Footer row geometry mirrors add_folder_row (28pt, px 8, gap 8, radius 6, focus_inset, ic::RESET 16pt) with aria_disabled + opacity(0.6) + not_allowed instead of .disabled(true)"
    - "Dual activation guard: view on_press rechecks disabled/maintenance_ready/count>0 before open_maintenance_dialog; API layer repeats is_current + Ready + count gates"
    - "No git add/commit (commits: 0), no tests, no new App fields/dependencies/Cargo edits per global and packages/desktop AGENTS.md"

key-files:
  created: []
  modified:
    - packages/desktop/crates/opencode-i18n/locales/rune/en.json
    - packages/desktop/crates/opencode-i18n/locales/rune/zh.json
    - packages/desktop/features/workspace-registry/src/dialog.rs
    - packages/desktop/features/workspace-registry/src/view.rs
    - packages/desktop/apps/desktop/src/workspace/registry.rs

key-decisions:
  - "No git add/commit; all five touched files remain uncommitted in the working tree (commits: 0, HEAD 1d67a967cb51bc663fc967067221d5e117628f5b)"
  - "maintenance_card derives scope from DialogState::scope() falling back to active_scope() and computes the orphan count live via maintenance::orphan_expanded_count on every render (never stored in DialogState)"
  - "maintenance_view returns empty when registry_enabled() is false or dialog is not DialogState::MaintainExpanded, then wraps the shared maintenance_card in sized_modal('registry-maintain-dialog', DialogSize::Normal, Fit::Content)"
  - "Footer row appended once after the whole if visible.is_empty() branch and before the scroller (view.rs:161), so it mounts after registry-empty at 0 rows and after registry-add-folder-row when rows exist; not added to focus_order"
  - "requirements-completed kept [] because requirements.ready-ids reports ORM-05..ORM-09 blocked (shared across Phase 11 plans 11-01..11-06)"
  - "Platform adaptation: macOS bash/Node/cargo from packages/desktop; pwsh not installed, bash scripts/guardrails.sh is the canonical equivalent and was not swappable"

patterns-established:
  - "Non-destructive confirmation dialog token vocabulary (role dialog + Contrast + live count + default Cancel) distinct from destructive Remove (alertdialog + Danger)"
  - "i18n plural sibling keys verified both by compile-time plural! and tables-check; only rune/en.json and rune/zh.json changed"
  - "Disabled-but-focusable footer control via aria_disabled(true) + opacity(0.6) + widgets::not_allowed and closure-level + API-level activation guards"

requirements-completed: []

coverage:
  - id: D1
    description: "en/zh rune.registry.maintenance.* catalogs (10 en keys + 8 zh keys) inserted between rune.registry.remove.description and rune.registry.notReady.title, consumed via t!/plural!"
    requirement: "ORM-07"
    verification:
      - kind: other
        ref: "packages/desktop: node maintenance-i18n check (10 en + 8 zh keys and locked values) -> maintenance-i18n: OK; bash scripts/guardrails.sh -> tables check: ok, 14/14 passed"
        status: pass
    human_judgment: true
    rationale: "Build/tables-check prove key presence, plural sibling rules and compile-time plural!/t! lookups; actual localized rendering at narrow width/RTL is a visual backstop (E1/E2/E3 long-text rows) left to human-attended acceptance."
  - id: D2
    description: "dialog.rs maintenance_card (role dialog, live count, Contrast Confirm disabled at 0 + not_allowed, autofocus Cancel, zero Danger tokens) and maintenance_view (sized_modal DialogSize::Normal + Fit::Content)"
    requirement: "ORM-09"
    verification:
      - kind: other
        ref: "packages/desktop: node maintenance-dialog-audit (no danger_surface/Danger/alertdialog/p.danger/p.warning/apply_change, no >=380 width/height literal in maintenance region) -> maintenance-dialog-audit: OK; cargo check -p opencode-feature-workspace-registry --offline; cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings; bash scripts/guardrails.sh -> dialog-size/text-clip 14/14"
        status: pass
    human_judgment: true
    rationale: "No automated UI tests under packages/desktop; compile + static audit prove structure/tokens only. Focus/Cancel/Escape/Confirm flow, wrapping of long en/zh copy and RTL/theme visuals remain runtime/human-attended acceptance."
  - id: D3
    description: "Adapter registers the third overlay for MAINTAIN_OVERLAY_ID above REMOVE_OVERLAY_ID gated by registry_mode + maintenance_dialog_open() with cancel_dialog dismiss and ACTION_DIALOG maintenance_view render"
    requirement: "ORM-09"
    verification:
      - kind: other
        ref: "packages/desktop: rg static checks on apps/desktop/src/workspace/registry.rs (maintenance_view, MAINTAIN_OVERLAY_ID, maintenance_dialog_open(), .above(REMOVE_OVERLAY_ID), maintenance_view(s, p, cx)); cargo check -p opencode-desktop --offline exit 0"
        status: pass
    human_judgment: true
    rationale: "Overlay lifecycle (focus trap, server-switch/mode-off close, dismiss zero side effects) is a runtime kernel/overlay behavior not exercised by compile; validated by later Story/real-host/manual acceptance."
  - id: D4
    description: "view.rs persistent footer entry registry-maintain-expanded outside the visible.is_empty() branch with state matrix (enabled N>0 / disabled noOrphans / disabled loading), aria_disabled + opacity(0.6) + not_allowed, guarded on_press, ic::RESET 16pt, UI font tokens; add_folder_row _s cleanup"
    requirement: "ORM-07"
    verification:
      - kind: other
        ref: "packages/desktop: node maintenance-footer-audit (single 4-space call after add_folder_row before let scroll_inbox, no .disabled(true)/.cursor/.link/.selectable/hover_group_focus/.mt(6.0) in maintenance_row) -> maintenance-footer-audit: OK; cargo check/clippy feature + desktop check exit 0; bash scripts/guardrails.sh 14/14; view.rs 707 <= 760 lines"
        status: pass
    human_judgment: true
    rationale: "Static/build checks prove placement, geometry calls and token usage; keyboard focus ring, 0-orphan no-op interaction, narrow/RTL truncation and sidebar visuals are runtime/human-attended acceptance (E3 long-text backstop stays pending manual/human-attended)."
---

# Phase 11 Plan 03: Orphan maintenance dialog, i18n catalogs, adapter overlay and persistent footer entry Summary

**Locked en/zh `rune.registry.maintenance.*` catalogs, a non-destructive `role("dialog")` maintenance card/view with live orphan count and default Cancel, the third adapter overlay for `MAINTAIN_OVERLAY_ID`, and a persistent `registry-maintain-expanded` footer entry mounted in both empty and populated sidebar states with dual activation guards**

## Performance

- **Duration:** ~3 min (single sequential execution)
- **Started:** 2027-01-01T19:09Z (Phase 11 execution)
- **Completed:** 2027-01-01T19:12Z
- **Tasks:** 2/2
- **Files modified:** 5 tracked (`en.json`, `zh.json`, `dialog.rs`, `view.rs`, adapter `registry.rs`); 0 new repo files
- **Commits:** 0 (per project AGENTS.md)
- **HEAD:** `1d67a967cb51bc663fc967067221d5e117628f5b` (unchanged)

## Accomplishments

- Task 1: Inserted the exact 10 `rune.registry.maintenance.*` keys into `rune/en.json` (lines 918–927, after `rune.registry.remove.description` and before `rune.registry.notReady.title`) and the exact 8 keys into `rune/zh.json` (lines 642–649, same position); JSON valid, UTF-8 without BOM, no other locale file changed.
- Task 1: Appended `maintenance_card<H>` (dialog.rs:178) and `maintenance_view<H>` (dialog.rs:264) after `remove_view`; `maintenance_view` returns empty when `!s.registry_enabled()` or the dialog is not `DialogState::MaintainExpanded`, otherwise wraps the shared card in `sized_modal("registry-maintain-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), card)`.
- Task 1: Registered the third adapter overlay `OverlayRegistration::<App>::new(MAINTAIN_OVERLAY_ID)` after the Remove registration (adapter registry.rs:617–633) with `registry_mode(s) && ...maintenance_dialog_open()` gate, `ACTION_DIALOG` render through `maintenance_view(s, p, cx)`, `.above(REMOVE_OVERLAY_ID)` and `cancel_dialog` dismiss; imports `maintenance_view` and `MAINTAIN_OVERLAY_ID`.
- Task 2: Appended exactly one `content = content.child(maintenance_row::<H>(s, p, &scope, generation));` (view.rs:161) after the `if visible.is_empty() { ... } else { ... }` block and before `let scroll_inbox`, so the entry mounts after `registry-empty` at 0 visible rows and after `registry-add-folder-row` when rows exist; not added to `focus_order`.
- Task 2: Added `fn maintenance_row<H>` (view.rs:627) with the locked state matrix (ready && N>0: plural actionCount label + plural count reason, enabled; ready && N==0: action label + noOrphans reason, disabled; not ready: action label + loading reason, disabled), `.aria_disabled(true).opacity(0.6)` + `not_allowed` only when disabled, guarded `on_press` rechecking disabled/ready/count>0 before `open_maintenance_dialog(..., Some("registry-maintain-expanded".to_owned()), tx)` + `tx.instant()`.
- Task 2: `04-IN-01` cleanup: `add_folder_row` now takes `_s: &H` and the `let _ = s;` line is deleted; the call site `add_folder_row::<H>(s, p)` is unchanged.

## Task Results

1. **Task 1: i18n keys + maintenance dialog card/view + adapter third overlay** — `maintenance-i18n: OK`, `maintenance-dialog-audit: OK`, static adapter checks pass; feature check/clippy `-D warnings` and desktop check exit 0.
2. **Task 2: footer maintenance entry + view.rs IN-01 cleanup + Wave 3 guardrails** — `maintenance-footer-audit: OK`; feature check/clippy `-D warnings`, desktop check, and `bash scripts/guardrails.sh` (`14/14 passed`) all exit 0.

## [Build/check]

Run from `packages/desktop`:

- `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile [unoptimized + debuginfo] target(s) in 1.57s` exit 0
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile [unoptimized + debuginfo] target(s) in 0.11s` exit 0
- `cargo check -p opencode-desktop --offline` → `Finished dev profile [unoptimized + debuginfo] target(s) in 8.10s` exit 0 (15 pre-existing unrelated warnings, none in touched files)
- `bash scripts/guardrails.sh` → `guardrails: ok (14/14 passed in 0.4s)` exit 0, including `tables check: ok` (63 locales vs en.json 932 keys), `cursor allow-list: 91 entries, 101 calls, errors: 0`, `text clip: errors: 0`, `motion-check: ok (253 files scanned)`
- Task 1 automated verify block → `maintenance-i18n: OK`, `maintenance-dialog-audit: OK`, static checks pass
- Task 2 automated verify block → `maintenance-footer-audit: OK`, static checks pass
- JSON no-BOM/parse check (`node -e` reading `rune/en.json` and `rune/zh.json`) → `json-no-bom: OK`
- **Platform note:** macOS checkout has no `pwsh`; `bash scripts/guardrails.sh` is the canonical equivalent here and was run instead. `pwsh` was not run and is not claimed.

## [Code audit]

**Raw line counts (targets ≤760 / hard cap ≤800):** `dialog.rs` 279 (≤285 target), `view.rs` 707 (≤720 target), adapter `apps/desktop/src/workspace/registry.rs` 650 (≤660 target), `rune/en.json` 934 (from 924), `rune/zh.json` 656 (from 648). All within target.

**i18n key/copy table (exact UI-SPEC Copywriting Contract values):**

| Key | en (line 918–927) | zh (line 642–649) |
|-----|-------------------|-------------------|
| `rune.registry.maintenance.action` | Clean unused fold entries | 清理未使用的折叠记录 |
| `rune.registry.maintenance.actionCount.one` | Clean {{count}} unused fold entry | — |
| `rune.registry.maintenance.actionCount.other` | Clean {{count}} unused fold entries | 清理 {{count}} 个未使用的折叠记录 |
| `rune.registry.maintenance.title` | Clean unused fold entries | 清理未使用的折叠记录 |
| `rune.registry.maintenance.description` | Remove saved expand/collapse entries that no longer match any saved workspace record. Workspace rows, folders, sessions, titles, order, and remove history are not deleted. | 移除已保存的展开/折叠记录中不再匹配任何已保存工作区记录的条目。不会删除工作区行、文件夹、会话、标题、顺序或移除历史。 |
| `rune.registry.maintenance.count.one` | {{count}} unused fold entry to clean | — |
| `rune.registry.maintenance.count.other` | {{count}} unused fold entries to clean | 待清理 {{count}} 个未使用的折叠记录 |
| `rune.registry.maintenance.confirm` | Remove unused fold entries | 移除未使用的折叠记录 |
| `rune.registry.maintenance.noOrphans` | No orphaned fold entries to clean | 没有可清理的孤立折叠记录 |
| `rune.registry.maintenance.loading` | Unused fold entries can be cleaned after the workspace list finishes loading | 工作区列表加载完成后可清理未使用的折叠记录 |

Placement verified: `en.json` lines 917 (remove.description) → 918–927 (10 maintenance keys) → 928 (notReady.title); `zh.json` lines 641 (remove.description) → 642–649 (8 maintenance keys) → 650 (notReady.title). Only these two locale files differ under `crates/opencode-i18n/locales`; `zht.json` and `locales/official/*` untouched; UTF-8 without BOM; valid JSON. `plural!` base keys `rune.registry.maintenance.actionCount` and `rune.registry.maintenance.count` used fully qualified (`opencode_i18n::plural!`) in `view.rs`/`dialog.rs`; en has `.one` + `.other` and zh only `.other` (same as `showMore` precedent). No hardcoded product sentences in components.

**Dialog structure / non-destructive tokens (`dialog.rs`):**
- `maintenance_card` computes `scope = s.registry().dialog.scope().cloned().unwrap_or_else(|| s.active_scope())` and `count = crate::maintenance::orphan_expanded_count(s, &scope)` on every render (never stored in `DialogState`), `title = t!("rune.registry.maintenance.title")`, `description = t!("rune.registry.maintenance.description")`, `count_text = opencode_i18n::plural!("rune.registry.maintenance.count", count)`.
- Root `col().key("registry-maintain-dialog").role("dialog").label_static(title).described_by("registry-maintain-desc").radius(6.0).fill(p.layer1).elevate(p.overlay).clip_soft(0.0).modal_tx(true, cancel_dialog + tx.instant())`; header `registry-maintain-header` `padding(16.0).gap(4.0)` with `text(title).font(TITLE).color(p.text)` and `text(description).key("registry-maintain-desc").font(BODY).color(p.muted).wrap().w_full()`; body `registry-maintain-body` `px(16.0)` with `text(count_text).key("registry-maintain-count").font(BODY).color(p.text).wrap().w_full()`; footer `registry-maintain-footer` `padding(16.0).gap(8.0)` with `spacer()` + Cancel (`ButtonVariant::Ghost`, `common.cancel`, `key("registry-maintain-cancel").autofocus()`) + Confirm (`opencode_ui::widgets::not_allowed(button(t!("rune.registry.maintenance.confirm"), ButtonVariant::Contrast).disabled(count == 0).on_press(confirm_maintenance + tx.instant()), count == 0)`, `key("registry-maintain-confirm")`).
- `maintenance_view`: early `Vec::new()` when `!s.registry_enabled()`, early `Vec::new()` when dialog is not `DialogState::MaintainExpanded { .. }`, then `sized_modal("registry-maintain-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), maintenance_card(s, p))`.
- Audit script over the maintenance segment: no `danger_surface`, `ButtonVariant::Danger`, `alertdialog`, `p.danger`, `p.warning`, `apply_change`, no `.w/.h/.max_w/.max_h` literal ≥380 (`maintenance-dialog-audit: OK`); `remove_view`/`rename_view` byte-identical (untouched).

**Adapter overlay registration (`apps/desktop/src/workspace/registry.rs`):**
- Import line 11 now `dialog::{maintenance_view, remove_view, rename_view}`; root import list line 15 adds `MAINTAIN_OVERLAY_ID` next to `REMOVE_OVERLAY_ID, RENAME_OVERLAY_ID`.
- Third registration (lines 617–633) immediately after the Remove block: `OverlayRegistration::<App>::new(MAINTAIN_OVERLAY_ID)` with `.with_is_open(|s| registry_mode(s) && s.kernel.slots.get(&WORKSPACE_REGISTRY).maintenance_dialog_open())`, `.with_render(crate::overlays::layer::ACTION_DIALOG, |s, cx| { let p = &crate::palette::pal(s.dark(cx)); maintenance_view(s, p, cx) })`, `.above(REMOVE_OVERLAY_ID)`, `.with_dismiss(|s, tx| opencode_feature_workspace_registry::cancel_dialog(s, tx))`; existing Rename/Remove registrations untouched; no new `struct App` field, close hook, setup hook, schedule change, or `probe.rs` edit.

**Footer placement / state matrix / dual guard (`view.rs`):**
- Single insertion at view.rs:161 inside `registry-list-content` (`let mut content`), after the closing brace of `if visible.is_empty() { ... } else { ... }` and before `let scroll_inbox = Rc::clone(...)`; exactly one occurrence (4-space indent); mounted after `registry-empty` (with its `registry-add-folder-empty` button) at 0 visible rows and after `registry-add-folder-row` / `add_folder_row::<H>(s, p)` when rows exist; not added to `focus_order`.
- `fn maintenance_row<H>` (view.rs:627): `ready = maintenance_ready(s, scope)`, `count = if ready { orphan_expanded_count(s, scope) } else { 0 }`, `disabled = !ready || count == 0`.
  - `ready && count > 0`: label `plural!("rune.registry.maintenance.actionCount", count)`, reason `plural!("rune.registry.maintenance.count", count)`, enabled.
  - `ready && count == 0`: label `t!("rune.registry.maintenance.action")`, reason `t!("rune.registry.maintenance.noOrphans")`, disabled.
  - `!ready`: label `t!("rune.registry.maintenance.action")`, reason `t!("rune.registry.maintenance.loading")`, disabled.
- Geometry/roles: `row().key("registry-maintain-expanded").role("button").label(label.clone()).help(reason.clone()).append_control_description(reason).focusable(true).press_on_return().w_full().h(28.0).shrink_by(0.0).px(8.0).gap(8.0).center_y().radius(6.0).focus_inset(p).hover(p.hover).press(p.pressed)`; children `icon(&ic::RESET, 16.0).color(p.icon_muted).shrink_by(0.0)` and `text(label).font(opencode_ui::style::UI).color(p.muted).group_color(p.text).grow(1.0).shrink().min_w(0.0).dir(rune::Direction::Auto).truncate_fade()`. No `.cursor`, `.link`, `.selectable`, `hover_group_focus`, or `.mt(6.0)` in the maintenance region.
- Disabled state: `.aria_disabled(true).opacity(0.6)` applied conditionally and `opencode_ui::widgets::not_allowed(row_el, disabled)` wraps the row; never `.disabled(true)`.
- Dual guard: `on_press` closure captures cloned `press_scope`, `press_generation = generation`, `disabled`; first returns on `disabled`, then on `!maintenance_ready(s, &press_scope)`, then on `orphan_expanded_count(s, &press_scope) == 0`; only then calls `open_maintenance_dialog(s, &press_scope, press_generation, Some("registry-maintain-expanded".to_owned()), tx)` + `tx.instant()`. API layer (`open_maintenance_dialog`/`confirm_maintenance`/`clean_orphan_expanded` from 11-01) repeats `is_current` + `Ready` + count gates. Mode off never renders the component (feature sidebar render unchanged).
- `04-IN-01` cleanup: `fn add_folder_row<H: WorkspaceRegistryHost + 'static>(_s: &H, p: &Pal) -> El` (view.rs:233); `let _ = s;` deleted; call site unchanged at view.rs:158; existing empty state, workspace rows, session rows, Show more, and `focus_order` unchanged.

**Forbidden surfaces:** zero `#[test]`/`#[cfg(test)]`/`use crate::*`/`#[allow(dead_code)]`/`std::time::Instant`/`SystemTime` in `dialog.rs`, `view.rs`, adapter `registry.rs`; no tests added; no dependencies/`Cargo.toml`/`Cargo.lock` edits; no new `struct App` fields; no `apply_change`/`sync_scroll`/`danger_surface`/`Danger`/`alertdialog`/`p.danger`/`p.warning` in maintenance UI; no `router`/`settings`/official chrome/menu changes; no `cargo fmt`/`rustfmt` run.

**Edge probe accounting:** the 9 unresolved spec-less edge-probe items for ORM-07..ORM-09 remain surfaced as flagged assumptions in `11-03-PLAN.md` (16 ORM-01..ORM-06 items in `11-01-PLAN.md`; 16 + 9 = 25, zero drops); this execution upgrades none to a plain truth or backstop.

## [UI]

- Covered UI considerations implemented: E1 loading/error (footer stays visible with `aria_disabled` + `opacity(0.6)` + `not_allowed`, localized loading/noOrphans `.help` + `.append_control_description`, no Toast, zero write); E2 empty/loading/error/partial (dialog cannot open at 0 orphans or non-Ready/stale scope; open dialog at live count 0 shows plural 0 count line and disabled Confirm via `.disabled(true)` + `not_allowed`; every dismissal/Confirm-zero is zero-write; count computed live per render); E3 empty/loading/error/populated/partial/overflow/zero-one-many (entry mounts after empty state at 0 visible rows and after Add row when rows exist; one orphan uses `actionCount.one`; unavailable rows keep their labels and are never deleted).
- Backstop rows remain visual checks: E1 long-text (narrow 136pt / RTL `truncate_fade`), E2 long-text (long en/zh descriptions wrapping inside `DialogSize::Normal` in light/dark/high-contrast/RTL), E3 long-text (narrow/RTL 28pt row not pushing 22pt actions). These are NOT claimed as automated or human-attended evidence; manual/human-attended visual acceptance stays `pending (manual/human-attended)`.
- No screenshot/manual visual observation claimed in this plan.

## Repo diff confirmation

- Tracked modifications added by this plan: `rune/en.json` (+10/−0 → 934), `rune/zh.json` (+8/−0 → 656), `dialog.rs` (+103/−0 → 279), `view.rs` (+85/−2 → 707), adapter `registry.rs` (this plan: import line + third overlay block ≈ +22 lines; numstat over the file is +92/−33 because pre-existing Phase 10 uncommitted changes are included → 650). Pre-existing uncommitted Phase 10 and plans 11-01/11-02 working-tree changes preserved untouched.
- No new repository files; external verification logs only in `/tmp` (`/tmp/p11_03_clippy.log`, `/tmp/p11_03_desktop_check.log`).
- `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` unchanged; zero `git add`/`git commit`; `commits: 0`.

## Deviations from Plan

- None affecting behavior. Implementation notes:
  1. The adapter root-import line reflowed slightly (`AddOpenFetchCompletion, AddOpenFetchRequest, AddOpenIntent,` were already in the pre-existing Phase 10 uncommitted diff; `MAINTAIN_OVERLAY_ID` added to the same use list on line 15).
  2. Shared requirements not marked complete: `requirements.ready-ids` reported ORM-05..ORM-09 `blocked` (shared across plans 11-01..11-06), so `requirements-completed: []` and no `requirements.mark-complete` was run.
  3. `commits: 0`: per plan output and global AGENTS.md, no task or metadata commits were made.

## Issues Encountered

- None blocking. No checkpoint reached; no auth gate; no package installation. All static audits and cargo/guardrail checks passed on the first run (no auto-fix iterations needed).

## Next Phase Readiness

- Ready for Plan 11-04/11-05 (Story variant 11 fixture/trace/panel using the real `maintenance_card`, `view::sidebar` footer entry, and `open_maintenance_dialog`/`confirm_maintenance` APIs; `T/p11-story-base/*` pre-UI baseline retained read-only in external temp; note variants 7..10 sidebar previews will now include the new footer row).
- Maintained surfaces: `dialog::maintenance_card`/`maintenance_view`, adapter third overlay, footer `registry-maintain-expanded` entry, and locked en/zh keys are in place and compiling.

---

*Phase: 11-expanded-api-ui*
*Completed: 2027-01-02*

## Self-Check: PASSED

- Touched files exist: `rune/en.json` (934 lines), `rune/zh.json` (656), `dialog.rs` (279), `view.rs` (707), adapter `registry.rs` (650); `11-03-SUMMARY.md` exists.
- `uat.classify-coverage` returned `missing_block: false`, `errors: []`, total 4 deliverables (D1–D4 all `human_judgment: true` with rationale).
- Feature `cargo check`, feature `cargo clippy --no-deps --offline -- -D warnings`, `cargo check -p opencode-desktop --offline`, and `bash scripts/guardrails.sh` (`14/14 passed`) all exit 0; `maintenance-i18n: OK`, `maintenance-dialog-audit: OK`, `maintenance-footer-audit: OK`, `json-no-bom: OK`.
- `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; `commits: 0`; no git add/commit performed.
- STATE.md and ROADMAP.md updated via `gsd_run query` state/roadmap verbs.
