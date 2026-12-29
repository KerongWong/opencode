# Phase 04 — UI Review

**Audited:** 2026-12-28
**Baseline:** 04-UI-SPEC.md (approved 2026-12-27)
**Screenshots:** not captured (no dev server on localhost:3000/5173/8080; Rust/Rune desktop sidebar has no web dev server, and no attended live native render was performed)
**Interaction captures:** off (workflow.ui_interaction_capture is false)

**Audit mode:** code/evidence-based audit only. This review does not claim a live visual audit. Existing model/Story evidence is the `Workspaces/Registry` Status & time observations recorded in `04-01-SUMMARY.md` (in-memory, `persists() == false`); it is not rendered-sidebar or real-host evidence. Phase 04 live rendered sidebar, real-host, and theme/RTL/narrow/reduced-motion matrices remain pending/blocked per `03-REAL-HOST-GATE.md`.

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 4/4 | All product copy reuses existing `rune.registry.*` / `rune.session.untitled` en/zh keys; neutral Story fixtures and explicit model/Story labeling. |
| 2. Visuals | 3/4 | Row structure/hierarchy/status marks match the contract in code, but there is no rendered sidebar/session-row visual evidence (Story renders an observation panel, not the sidebar rows). |
| 3. Color | 3/4 | Semantic tokens only, zero hex/accent in Phase 4 modules; light/dark/high-contrast contrast matrix is unobserved. |
| 4. Typography | 3/4 | Sizes/weights/tabular-nums/Auto direction match the contract; rendered truncation, bidi time and zh typography are unobserved. |
| 5. Spacing | 3/4 | Row/empty-row geometry matches declared values exactly; rendered 136–640pt/narrow layout measurements are pending. |
| 6. Experience Design | 3/4 | Strong code and model/Story coverage of states/keyboard/focus/reduced motion, but live interaction, event refresh, and read-clear are pending; working ring relies on parent a11y hiding. |

**Overall: 19/24**

---

## Top 3 Priority Fixes

1. **No rendered-sidebar visual evidence** — the session-row hierarchy, status-mark alignment, truncation, and time column have never been visually observed in the rendered sidebar (Story only renders an observation panel); a real layout/contrast/truncation defect could ship undetected — run an attended native pass over the rendered sidebar with neutral sessions covering all six statuses and time buckets, plus light/dark/high-contrast, RTL and 136–640pt/narrow widths, and record the results in the Phase 04 verification/gate record.
2. **Working ring relies on parent `a11y_hidden` cascade** — `activity_ring_sized`/`activity_ring_static` build a `role("progressbar")` labelled Loading (`crates/opencode-ui/src/style.rs:679`) and `status_mark` does not self-hide the working ring, unlike every other status mark (`features/workspace-registry/src/status.rs:77-93`), so it depends on the enclosing slot's `.a11y_hidden()` (`row_view.rs:102-108`) to avoid a nested progressbar competing with the row's localized `title (working)` label — add `.a11y_hidden()` on the working-ring `El` (or verify the renderer's cascade and record it).
3. **Row-level Story/interaction coverage gap** — the `Status & time` Story only renders a 16x16 mark panel and text (`apps/desktop/src/stories/shell/workspace_registry.rs:490-596`), not `row_view::session_rows` or the sidebar, and muted masking is represented by an all-false fixture (`:520-523`) rather than the adapter projection; keyboard open/Enter/Space, read-clear, focus-loss restoration, lazy load/event refresh, and reduced-motion static ring remain live-pending — add a Story variant rendering actual session rows with neutral fixtures and/or record attended live interaction observations.

---

## Detailed Findings

### Pillar 1: Copywriting (4/4)

- Status labels come from existing keys via `status_label`: `rune.registry.status.{failed,approval,input,working,unread}` (`status.rs:61-70`); idle has no label (`status.rs:63`).
- Row accessible name uses `rune.registry.sessionStatus` (`{{title}} ({{status}})` / zh) when a status exists and the cleaned title otherwise (`row_view.rs:65-73`); title fallback is `rune.session.untitled` through `single_line_title` (`row_view.rs:61`).
- Relative time copy uses `rune.registry.time.{now,minutes,hours,days}` with no week/month/year extension (`time.rs:28-37`).
- Empty row copy is the single `rune.registry.noSessions` line (`row_view.rs:41-44`) with no extra heading or ghost action; full-empty state and add-folder copy are unchanged Phase 2/3 keys (`view.rs:185-248`).
- Existing en/zh keys verified present (`crates/opencode-i18n/locales/rune/en.json:541,902-908,916-919`; `zh.json:403,627-633,641-644`); no new i18n keys and no hardcoded Chinese/hex in the Phase 4 modules.
- Story fixtures use neutral paths/titles/IDs (`D:/work/alpha`, `/work/alpha`; `stories/shell/workspace_registry.rs:182-187,321-328`) and label the class as `Model/Story evidence only` (`:485,538`).
- Finding: no copy issues found in code or Story-observed strings. Evidence limitation (not a copy defect): rendered zh glyphs/truncation were not visually observed.

### Pillar 2: Visuals (3/4)

- Contract-aligned row structure in code: fixed 16x16 status slot -> title (`grow/shrink/min_w 0`, `Direction::Auto`, `truncate_fade`) -> non-shrinking row-end time (`row_view.rs:74-129`, slot at `:102-109`, title at `:110-120`, time at `:121-128`). Single resolved mark per row (`row_view.rs:62-63,102-109`; `status.rs:74-94`).
- Selection/hover/press presentation matches the contract: selected fill `p.pressed`, selected title `p.text`, selected time `p.muted`; unselected title `p.muted` with `group_color(p.text)`, time `p.faint`; hover `p.hover` / press `p.pressed` (`row_view.rs:55-57,90-92,113,125`).
- Empty state is a non-interactive 24pt row with no hover/press/role/time (`row_view.rs:32-46`), consistent with the declared hierarchy (no card background/divider/ghost items).
- **WARNING — no rendered visual evidence for session rows:** the `Workspaces/Registry` Story renders document text and the Status & time observation panel only (`stories/shell/workspace_registry.rs:365-488,490-596`); the panel draws a bare 16x16 slot plus text (`:546-558`), not the 28pt sidebar row or empty row. The actual sidebar render (`view::sidebar` / `row_view::session_rows`) has screenshots: not captured and no attended native observation in Phase 04.
- **WARNING — backstop matrices pending:** theme/high-contrast, RTL/LTR, narrow width and reduced-motion visuals remain pending per `03-REAL-HOST-GATE.md` and `04-01-SUMMARY.md` Class 4.

### Pillar 3: Color (3/4)

- Grep over `status.rs`, `row_view.rs`, `view.rs`, `time.rs`, `project.rs`, `host.rs`, adapter `workspace/registry.rs` and the Story found 0 hardcoded hex/rgb, `p.accent`/`bg_accent` or Tailwind-style accent usages in Phase 4 code.
- Status token mapping matches the contract (`status.rs:77-93`): failed `CIRCLE_X` `p.danger`; approval `CIRCLE_EXCLAMATION` `p.warning`; input `HELP` `p.warning`; working `activity_ring_*` (existing semantic busy ink, static on `reduced_motion() || settled_software()`, `:84-88`); unread `CHECK_SMALL` `p.success`; idle none.
- Unread uses the single success check, not an accent dot; no accent use in Phase 4 rows/marks/time (`status.rs:89-93`, `row_view.rs:102-109`).
- Color is not the sole carrier: distinct glyph shapes plus localized status text in the row accessible name (`status.rs:61-93`, `row_view.rs:65-73,102-109`).
- **WARNING — unobserved contrast matrix:** light/dark/high-contrast (`p.forced`) legibility of status tokens, selected fill vs text, and faint/muted time is verified only by token choice; approval and input intentionally share `p.warning` and rely on glyph shape plus label, which needs high-contrast visual confirmation.

### Pillar 4: Typography (3/4)

- Sizes/weights are limited to the declared set: title `opencode_ui::style::UI` (13/440/16) at `row_view.rs:112`, time and empty row `UI_SMALL` (local 11/440/16, `view.rs:25`) at `row_view.rs:42,124`, open-tabs heading 11/530 unchanged (`view.rs:263`); no new font sizes, weights, or families.
- Relative time uses tabular numerals `features("\"tnum\"")` (`row_view.rs:124`) and `Direction::Auto` (`row_view.rs:127`); titles use `Direction::Auto` + `truncate_fade()` (`row_view.rs:118-119`). Status text is not rendered inline; it is carried in the accessible name (`row_view.rs:65-73`, `status.rs:61-70`).
- **WARNING — unobserved typography rendering:** long-title truncation fade, tabular digit alignment/stability, RTL/bidi behavior of `30m`/`30分钟`, and zh font/copy rendering were not visually observed; the Story time panel is plain text (`stories/shell/workspace_registry.rs:609-629`) and does not render the row fonts.

### Pillar 5: Spacing (3/4)

- Session row geometry matches the declared values: `SESSION_ROW_H = 28.0` (`row_view.rs:19,82`), `pl(30)` (`:83`), `pr(8)` (`:84`), `gap(6)` (`:85`), `radius(6)` (`:87`), `focus_inset(p)` (`:88`), 16x16 status slot (`:105`), list gap 3 (`:20,50`).
- Empty row matches `h 24 / pl 30 / pr 8 / center_y` with no hover/press/focus (`row_view.rs:33-45`).
- Title uses `grow(1.0).shrink().min_w(0.0)` and time uses `shrink()`, so the fixed 16pt slot and time column are not squeezed (`row_view.rs:115-127`).
- **WARNING — unobserved layout measurements:** no rendered measurement or capture exists at 136–640pt sidebar widths or standard/narrow desktop widths; stable title/time alignment between idle and marked rows, no time wrapping, and no overflow are code-audited only.

### Pillar 6: Experience Design (3/4)

- State and priority coverage is implemented in code: six statuses with strict `failed > approval > input > working > unread > idle` (`host.rs:50-59`, `status.rs:42-57`); idle retains the 16x16 slot (`row_view.rs:102-109`); working ring is static on reduced motion or settled software (`status.rs:84-88`); empty row is not a button/focusable and has no time placeholder (`row_view.rs:32-46`).
- Interaction contract is implemented in code: session row `role("button")`, `label`, `append_control_description(age)`, `focusable(true)`, `press_on_return()`, 2pt `focus_inset`, drag-press swallow, official `open_session` call (`row_view.rs:74-101`; adapter `workspace/registry.rs:323-331`); selected state from active open tab UID or active session id (`row_view.rs:55-57`); visible focus order with Up/Down/Home/End and scroll-into-view (`view.rs:511-563`); focus-loss restoration to owner visible header/first visible header/empty Add (`row_view.rs:137-194`, wired per SUMMARY).
- Shared clock/perf is gated: `now_minute_ms` is read once per build only when an expanded row has cached sessions (`view.rs:117-136`), and the adapter stamp includes session/minute inputs only when expanded/time rows exist (`workspace/registry.rs:71-113`). No per-row timers in the Phase 4 feature code.
- Model/Story evidence recorded in `04-01-SUMMARY.md` observes candidate priority combinations, muted candidate sets, mark tokens, working -> unread -> idle stage text, and time boundaries `0/59/60/3599/3600/86399/86400s` + future clamp (`stories/shell/workspace_registry.rs:490-629`); it is model/Story evidence only, not rendered-row or live behavior.
- **WARNING — working ring a11y hiding is indirect:** `activity_ring_sized`/`activity_ring_static` produce a `role("progressbar")` element labelled `Label::Loading` (`crates/opencode-ui/src/style.rs:679`), while `status_mark` self-hides failed/approval/input/unread but not the working ring (`status.rs:77-93`). Hiding currently depends on the enclosing status slot `.a11y_hidden()` (`row_view.rs:102-108`). Confirm the renderer hides descendants or add `.a11y_hidden()` to the ring for parity with the other marks.
- **WARNING — live interaction evidence pending:** click/Enter/Space open + official read-clear, keyboard Tab/Up/Down/Home/End, focus-loss restoration after delete/collapse/scope switch, lazy expand load and incremental event/reconnect refresh, reduced-motion static ring, and live working -> unread -> idle transitions remain pending per `03-REAL-HOST-GATE.md` and `04-01-SUMMARY.md` Class 4. The Story muted scenario is an all-false candidate fixture (`stories/shell/workspace_registry.rs:520-523`), so adapter muted masking is code-audit only; no async host reply path exists, so stale-discard/tombstone guards are defensive and unexercised.

---

## Registry Safety

Registry audit skipped: no `components.json` present, UI-SPEC Registry = none (`04-UI-SPEC.md` Registry Safety).

---

## Files Audited

- `.planning/phases/04-session-projection-status-relative-time/04-UI-SPEC.md`
- `.planning/phases/04-session-projection-status-relative-time/04-01-PLAN.md`
- `.planning/phases/04-session-projection-status-relative-time/04-01-SUMMARY.md`
- `.planning/phases/04-session-projection-status-relative-time/04-CONTEXT.md`
- `.planning/phases/04-session-projection-status-relative-time/04-VALIDATION.md`
- `.planning/phases/04-session-projection-status-relative-time/04-SECURITY.md`
- `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md`
- `packages/desktop/features/workspace-registry/src/status.rs`
- `packages/desktop/features/workspace-registry/src/row_view.rs`
- `packages/desktop/features/workspace-registry/src/view.rs`
- `packages/desktop/features/workspace-registry/src/time.rs`
- `packages/desktop/features/workspace-registry/src/project.rs`
- `packages/desktop/features/workspace-registry/src/host.rs`
- `packages/desktop/apps/desktop/src/workspace/registry.rs`
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`
- `packages/desktop/crates/opencode-ui/src/style.rs` (activity ring / static ring definitions)
- `packages/desktop/crates/opencode-i18n/locales/rune/en.json` and `zh.json` (key presence check)
