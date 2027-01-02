# Phase 11 — UI Review

**Audited:** 2027-01-02
**Baseline:** 11-UI-SPEC.md (approved 2027-01-02)
**Screenshots:** not captured (no dev server on localhost:3000, 5173 or 8080 — native Rune desktop app, code-only audit)
**Interaction captures:** off (workflow.ui_interaction_capture is false)

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 4/4 | All locked `rune.registry.maintenance.*` en/zh keys and dialog/footer copy match the contract exactly; no hardcoded product sentences in production UI. |
| 2. Visuals | 3/4 | Footer and dialog follow the low-emphasis footer / centered-card hierarchy, but Story variant 11 renders the inline maintenance card and the real modal overlay simultaneously with the same dialog keys when open. |
| 3. Color | 4/4 | Semantic `Pal` tokens only; zero hex/rgb, zero accent/danger/warning use in maintenance surfaces; disabled state pairs opacity with `aria_disabled`, reason text, and `not_allowed`; Confirm is `Contrast`, not `Danger`. |
| 4. Typography | 4/4 | Only declared sizes (11/12/13/15) and weights (440/530) are used; footer is `UI` 13/440, dialog is `TITLE` 15/530 + `BODY` 13/440/lh20, Story readouts stay default `BODY` with no `.font`/`.mono`. |
| 5. Spacing | 3/4 | Footer/ dialog values match the declared 4/8/16 scale and existing 28pt geometry, but the new maintenance row lacks `add_folder_row`'s `.mt(6.0)`, leaving asymmetric vertical rhythm between the two footer action rows. |
| 6. Experience Design | 3/4 | Loading/empty/zero/many/dialog/dismiss/focus states and dual activation guards are covered, but variant 11's detail index can never reach scenario detail [4] and the open Story dialog produces duplicate dialog roles/keys. |

**Overall: 21/24**

---

## Top 3 Priority Fixes

1. **Variant 11 scenario detail [4] is unreachable** — `advance_maintenance` increments `MAINT_DEMO_STEP` modulo 4 (`v11.rs:386`) while `panel11` selects the detail block with `% 5` (`v11.rs:461`); the `remove no-op matrix` detail is never shown even though all five summaries render. Users/inspectors cannot inspect the fifth scenario's detail. Fix: decouple the detail selector from the 4-step dialog cycle, or advance the selector across all 5 details while dispatching steps 1–3 as today.
2. **Duplicate maintenance dialog role/keys in the Story when the dialog is open** — `panel11` mounts the inline `maintenance_card` whenever `open` is true (`v11.rs:469-470`) while the production overlay also renders `maintenance_view` (`apps/desktop/src/workspace/registry.rs:617-632`); both cards use key `registry-maintain-dialog` and reuse `registry-maintain-count` / `cancel` / `confirm` (`dialog.rs:209-261, 271-277`). Variant 11 therefore exposes two `role("dialog")` nodes and duplicate keys at once, duplicating the modal visually and muddying the accessibility/scripting tree. Fix: render the inline preview only when the dialog is closed, or isolate the preview with a distinct key/role while keeping the real modal as the single active dialog.
3. **Footer action rows have asymmetric vertical spacing** — `add_folder_row` carries `.mt(6.0)` (`view.rs:265`) while `maintenance_row` has none (`view.rs:654-671`); with the list `ROW_GAP = 3.0` (`view.rs:24, 81`) the gap above Add is 9pt but Add → maintenance is only 3pt. The two footer actions do not share a consistent rhythm. Fix: give the maintenance row the same `.mt(6.0)` treatment (reusing the existing literal) or intentionally document and verify the grouping at 0-row and populated states.

---

## Detailed Findings

### Pillar 1: Copywriting (4/4)

- Locked keys match the UI-SPEC exactly in both catalogs:
  - `crates/opencode-i18n/locales/rune/en.json:918-927` — 10 `rune.registry.maintenance.*` keys, including `actionCount.one/.other`, `count.one/.other`, `noOrphans`, `loading`.
  - `crates/opencode-i18n/locales/rune/zh.json:642-649` — 8 keys with `.other`-only plural siblings, matching the `showMore` precedent.
  - Insertion position is correct (after `rune.registry.remove.description`, before `rune.registry.notReady.title`); only en/zh locale files differ.
- Footer uses `plural!("rune.registry.maintenance.actionCount", count)` for N>0, `action` for disabled, and `plural!("rune.registry.maintenance.count", count)` / `noOrphans` / `loading` for `.help` + description (`view.rs:640-651, 657-659`).
- Dialog uses `title`, `description` ("...Workspace rows, folders, sessions, titles, order, and remove history are not deleted."), live plural `count`, `common.cancel`, and `maintenance.confirm` (`dialog.rs:187-208`); the non-destructive distinction from Remove workspace is explicit.
- No hardcoded product sentences in production components; Story readouts/safety text use the contract's fixed English observation strings (`v11.rs:459, 468, 471`).
- Minor observation (non-blocking): `maintenance.action` and `maintenance.title` intentionally share "Clean unused fold entries"; the Confirm verb "Remove unused fold entries" is sufficiently distinct and non-destructive.

### Pillar 2: Visuals (3/4)

- Footer is a low-emphasis trailing action row: 28pt height, 16pt `ic::RESET` in `p.icon_muted`, single-line `UI` text in `p.muted` with `group_color(p.text)`, `truncate_fade`, no accent/danger decoration (`view.rs:654-702`). It mounts once after both empty and populated branches (`view.rs:161`), so it remains present at zero visible rows.
- Dialog hierarchy matches the contract: centered `p.layer1` card with `.elevate(p.overlay)`, `role("dialog")`, `label_static(title)`, `described_by("registry-maintain-desc")`, title `TITLE`, description/count `BODY`, right-aligned Cancel/Confirm with `spacer`, default focus on Cancel (`.autofocus()`), Confirm non-danger `Contrast` and disabled at 0 with `not_allowed` (`dialog.rs:178-278`).
- `DialogSize::Normal` + `Fit::Content` preset is used (`dialog.rs:271-277`); no custom width/height literals.
- Defect: in variant 11, opening the dialog makes the inline card preview (`v11.rs:469-470`) and the real overlay card (`apps/desktop/src/workspace/registry.rs:617-632`, `dialog.rs:264-278`) render together. Both share keys `registry-maintain-dialog`, `registry-maintain-count`, `registry-maintain-cancel`, `registry-maintain-confirm` and both carry `role("dialog")`, producing a duplicated dialog surface in the Story's visual/a11y tree.
- Minor observation: disabled footer rows still declare `.hover(p.hover)` / `.press(p.pressed)` (`view.rs:670-671`); this is contract-specified geometry, but hover/press visual feedback on a disabled control should be visually verified in the human-attended pass.

### Pillar 3: Color (4/4)

- Hardcoded color scan over `view.rs`, `dialog.rs`, `maintenance.rs`, Story main and `v11.rs` returns zero `#hex`/`rgb(` literals.
- Maintenance surfaces use only semantic `Pal` roles: footer `p.icon_muted`, `p.muted`, `p.text` group color, `p.hover`, `p.pressed`; dialog `p.layer1`, `p.overlay`, `p.text`, `p.muted`; Story `p.text`/`p.muted`/`p.faint`; button `Ghost`/`Contrast` resolve through `kit(p)`.
- Accent usage in Phase 11 surfaces is zero; `p.danger`/`danger_surface`/`alertdialog`/`p.warning`/`ButtonVariant::Danger` are absent from the maintenance slice; destructive red remains confined to existing Remove workspace and failed-session paths.
- Disabled footer state is not color-only: `.aria_disabled(true)` + `.opacity(0.6)` + `not_allowed` plus localized `.help`/description reason (`view.rs:703-706`); focus ring uses `focus_inset(p)` / official FocusExt on the 2pt focus token.

### Pillar 4: Typography (4/4)

- Declared 4 sizes/2 weights only: maintenance footer text uses `opencode_ui::style::UI` (13/440/lh16) (`view.rs:694`); dialog title `TITLE` (15/530/lh20) and description/count `BODY` (13/440/lh20) (`dialog.rs:228-249`); buttons inherit the existing `button` typography.
- Story variant 11 readouts use default `text(...)` styling with `.wrap().w_full()` and no `.font(...)`, `.mono()`, `.single_line()`, `.clip_soft(0.0)`, or tracking overrides (`v11.rs:459-471`); no new 15pt/530 instances are introduced there.
- Existing row/empty-state typography (`UI`, `UI_MED`, local `UI_SMALL = 11/440`) is untouched; no 14pt or 500/600 weights appear.
- Minor observation (non-blocking): the dialog's count line is differentiated from the description by `p.text` vs `p.muted` at the same `BODY` size/weight, which is exactly the declared contract; hierarchy is adequate but color-only within the body.

### Pillar 5: Spacing (3/4)

- Dialog uses the declared scale: header `padding(16.0).gap(4.0)`, body `px(16.0)`, footer `padding(16.0).gap(8.0)`, card `radius(6.0)` (`dialog.rs:214, 226-227, 242, 256-257`).
- Footer row uses the existing compact sidebar geometry: `.h(28.0)`, `.px(8.0)`, `.gap(8.0)`, `.radius(6.0)` (`view.rs:663-668`), matching `add_folder_row` and the spec exception list.
- Story panel uses `.gap(8.0)` sections and fixed `.h(240.0)` preview box (`v11.rs:468`), a multiple of 4 below the dialog-size threshold; no new non-4 spacing literals were introduced.
- Defect (minor): the maintenance row omits `add_folder_row`'s `.mt(6.0)` (`view.rs:265`). Because the list container gap is `ROW_GAP = 3.0`, the visual gap above the Add row is 9pt while the gap between Add and maintenance is 3pt, so the two footer actions are asymmetric. Add the same `.mt(6.0)` to `maintenance_row` or document the intentional grouping; verify visually in both empty and populated sidebar states.

### Pillar 6: Experience Design (3/4)

- State coverage is strong:
  - Loading/non-Ready: footer stays visible, disabled with localized `loading` reason, no `notReady` Toast, zero write (`view.rs:633-651`).
  - Zero orphans: visible disabled `action` label with `noOrphans` reason, `aria_disabled` preserving keyboard focusability, and closure-level early return (`view.rs:672-690`).
  - N>0: plural count label/reason; on_press rechecks ready + count>0 before `open_maintenance_dialog`, layered over API guards (`view.rs:672-690`).
  - Dialog: live count computed per render (`dialog.rs:185`), Cancel default focus and Escape/outside dismissal via `modal_tx`/overlay dismiss, Confirm disabled at 0 with `not_allowed`, focus restoration wired through existing `cancel_dialog`/`confirm_maintenance` flows.
  - Empty/populated: entry mounts outside the `visible.is_empty()` branch (`view.rs:161`), covered by existing Story observations.
- Defect 1: variant 11's scenario detail selector is capped at 4 values. `advance_maintenance` stores `(MAINT_DEMO_STEP + 1) % 4` (`v11.rs:386`) while `panel11` reads `MAINT_DEMO_STEP % 5` (`v11.rs:461`); detail block `[4]` (remove no-op matrix) can never be selected. The trace summary line for m5 still renders, but its detail is unreachable. Fix by using a dedicated 5-state detail cycle or letting the observation step cover 5 details.
- Defect 2: when the Story dialog is open, both the inline `maintenance_card` preview and the real modal overlay render the same keys/`role("dialog")` (`v11.rs:469-470`, `dialog.rs:209-261`, `dialog.rs:264-278`). This creates two simultaneous dialog surfaces in the Story tree and duplicate `registry-maintain-*` keys, which can confuse keyboard/accessibility inspection and scripted observation. Fix by showing the inline preview only when closed or giving the inline preview a distinct key/container.
- Coverage caveat: screenshots and interaction captures were not available (native Rune app; no localhost dev server; interaction capture off). E1/E2/E3 long-text (narrow 136pt/RTL truncation, dialog wrap across themes/RTL) and E4 partial ledger inspection remain code-only findings and require human-attended visual confirmation.

---

## Files Audited

- `packages/desktop/features/workspace-registry/src/view.rs` (707 lines)
- `packages/desktop/features/workspace-registry/src/dialog.rs` (279 lines)
- `packages/desktop/features/workspace-registry/src/maintenance.rs` (182 lines, UI-facing API references)
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (705 lines)
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (472 lines)
- `packages/desktop/apps/desktop/src/workspace/registry.rs` (650 lines, overlay registration)
- `packages/desktop/crates/opencode-i18n/locales/rune/en.json`
- `packages/desktop/crates/opencode-i18n/locales/rune/zh.json`
- `.planning/phases/11-expanded-api-ui/11-UI-SPEC.md`
- `.planning/phases/11-expanded-api-ui/11-01-SUMMARY.md` through `11-06-SUMMARY.md`
- `.planning/phases/11-expanded-api-ui/11-CONTEXT.md`
