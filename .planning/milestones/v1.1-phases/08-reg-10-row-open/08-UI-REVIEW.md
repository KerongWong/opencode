# Phase 8 — UI Review

**Audited:** 2026-12-31 (fresh re-audit after plans 08-08/08-09 gap closures)
**Baseline:** 08-UI-SPEC.md (approved design contract)
**Screenshots:** not captured (no dev server; ports 3000/5173/8080 unreachable; native Rune desktop app in `packages/desktop`, code-only static audit)
**Interaction captures:** off (`workflow.ui_interaction_capture=false`; no dev server — interaction findings are code-derived)

> Evidence boundary: code-only static review against the approved `08-UI-SPEC.md` on the current working tree (HEAD `cf72f7af`, uncommitted Phase 8 edits; `availability.rs` and `probe.rs` untracked). The `.planning/ui-reviews/.gitignore` gate was executed before capture detection; no captures were produced. `components.json` is absent (shadcn not initialized; not applicable to this Rust/Rune desktop project), so the registry safety audit is skipped. No pixel/theme/RTL/UIA/keyboard screenshots exist; those rows remain `pending (manual/human-attended)`.

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 4/4 | Exact locked en/zh keys, sessionStatus header label, help/description, folder-precedence reason, and verbatim Story fixed strings verified in current code. |
| 2. Visuals | 4/4 | Header child order, warning icon + label placement, chevron/expanded state, and variant-8 panel structure match the contract (code-verified; no rendered screenshots exist). |
| 3. Color | 4/4 | Only `Pal` semantic tokens; new `p.warning` limited to the two declared unavailable markers (with icon + text non-color cue); accent unused; `p.danger` untouched. |
| 4. Typography | 4/4 | Only declared sizes/weights (`UI_SMALL` 11/440/16, `UI`/`BODY` 13/440/20); Story readouts use default `text` with no `.font()`/`.mono()`/`.truncate_fade()`. |
| 5. Spacing | 4/4 | Variant-8 panel uses only `gap(8.0)` and `h(240.0)`; unavailable header adds zero new spacing literals; shrink/fixed-size rules implemented with `.shrink_by(0.0)`. |
| 6. Experience Design | 3/4 | Prior SingleRows/pending_single/LResolved/stale_l defects are fixed; remaining deferred items (`request_added_row` raw spelling, `open_keys` platform, stale-L wake cancel) plus unobserved unavailable-row menu/drag/rename interactions. |

**Overall: 23/24**

---

## Top 3 Priority Fixes

1. **Added/restored row probe queues raw caller spelling instead of the stored row directory** — `request_added_row` (`availability.rs:261-271`) stores the raw `directory` passed from `register_in`/`add_folder_in` (`actions.rs:129`, `actions.rs:285`), while `WorkspaceRegistry::register` normalizes new entries (`model.rs:244` `normalize_directory`: Win32 drive-letter case/backslashes/trailing separators, POSIX duplicate/trailing slashes). The `path=` probe target can therefore differ from the row's stored `entry.directory`, violating the exact-row-directory contract (UI-SPEC §2.4 m-3) and risking a false `Folder unavailable` fold on normalization-differing adds on a strict server. Fix: resolve the committed entry by `directory_key(directory, host.host_platform())` and queue `entry.directory.clone()`, falling back to the raw argument only when no entry is found.
2. **`State::open_keys` uses compile-target platform instead of host platform** — `state.rs:374` computes keys with `HostPlatform::current()`, while its callers build `visible_set`/`open_ordered`/`protected` with `host.host_platform()` (`sessions.rs:300`, `sessions.rs:91`). Today the adapter's `host_platform()` returns `HostPlatform::current()` (`registry.rs:35-36`) so both agree, but once per-server platform is wired (the documented Phase 1 follow-up in `path.rs:22-39`) an open row can fall outside `open_keys`, so `flush_loads` cancels its request and never lazy-loads/renders it. Fix: pass `platform: HostPlatform` into `State::open_keys` and call it with `host.host_platform()` from `sessions.rs`.
3. **Stale-`L` invalidation can leave an old `PROBE_WAKE_KEY` armed when no rows are visible** — after `armed_wake_due = None` in the stale-L branch (`availability.rs:396-399`), if the visible list is empty the idle path does not mint a fresh `FetchingL`, `desired_wake` is `None`, the comparison at `availability.rs:454` is equal, and no `CancelWake` is emitted; the previously armed runtime wake stays live and fires a stray later frame. Fix: preserve the prior `armed_wake_due` when deciding cancel, or emit `CancelWake` explicitly in the stale branch when no replacement fetch deadline will be scheduled.

---

## Detailed Findings

### Pillar 1: Copywriting (4/4)

Evidence (contract-exact):
- New locale keys exist with exact locked values in both `en.json` and `zh.json` only:
  - `packages/desktop/crates/opencode-i18n/locales/rune/en.json:903-904` — `Folder unavailable` / `Folder is unavailable on its server. You can still rename, reorder, or remove this workspace.`
  - `packages/desktop/crates/opencode-i18n/locales/rune/zh.json:628-629` — `目录不可用` / `该目录在服务器上不可用，仍可重命名、排序或移除工作区。`
- Unavailable header accessible name composes `rune.registry.sessionStatus` with the title and `t!("rune.registry.unavailable")` (`view.rs:305-309`; title first so label-in-name holds). Header `.help` + `.append_control_description` use `rune.registry.unavailable.description` only when unavailable (`view.rs:383-386`).
- Quick-new disabled reason precedence is folder → official `session.error.unreachable` without a `rune.` prefix (`view.rs:300-304`); `.help` and description at `view.rs:409-413`, `view.rs:439`. `.label` stays `rune.registry.newDraftIn` (`view.rs:408`). Menu, Rename, Remove, empty-state and Add-folder copy unchanged.
- Story fixed observation strings match `08-UI-SPEC.md` verbatim: scenario labels and summary templates (`v11.rs:386`, `321`, `347`, `368`, `382`); detail prefix `Availability step trace` (`v11.rs:392`); initial note and `Last p step:` prefix (`v11.rs:397-398`); safety note (`v11.rs:398`); `VARIANTS` entry `("Availability", 8)` and `'p'` trigger label `Step availability observation` (`workspace_registry.rs:27`, `workspace_registry.rs:183`).
- No hardcoded product copy in feature code; Story diagnostic English strings only.

Minor non-user-visible note: `reason` is computed at `view.rs:300-304` even when `quick_disabled == false` (unused on the enabled branch). No copy defect.

### Pillar 2: Visuals (4/4)

Evidence:
- Header visual order matches contract: chevron → folder → title → [unavailable warning icon + localized label] → quick-new → More (`view.rs:365-445`).
- `workspace_row` takes `open`/`unavailable` (`view.rs:261`), `row_is_active = active || open` (`view.rs:296`), `.expanded(open)` (`view.rs:314`), chevron `icon_rotation(if open { 0.0 } else { -FRAC_PI_2 }).mirror_in_rtl()` (`view.rs:366-369`). Header never carries `.disabled`/`.aria_disabled`/`.aria_disabled_pressable`; only `quick_el` gets `.disabled(true)` (`view.rs:439`).
- Warning icon `ic::CIRCLE_EXCLAMATION` 14pt `.color(p.warning).a11y_hidden().shrink_by(0.0)` (`view.rs:388-391`); visible unavailable label `UI_SMALL` `.color(p.warning).shrink().min_w(0.0).truncate_fade().dir(Auto)` (`view.rs:393-401`); folder icon stays 16pt `p.icon_muted` (`view.rs:371`), chevron 14pt `p.icon_faint` (`view.rs:366-367`).
- Unavailable row renders zero body/session rows because body mount is `if open` and `open = row_open = expanded && !unavailable` (`view.rs:79-80`, `view.rs:117-118`).
- Story variant-8 panel structure: outer `registry-availability-v11` gap 8 (`v11.rs:399`), trace section `registry-availability-trace` (`v11.rs:387-392`), preview section `registry-availability-live-preview` with real production sidebar preview in `registry-availability-preview-box` (`v11.rs:398`); no duplicate `Evidence` (main Story `workspace_registry.rs:548`); Story root `workspace-registry-story` unchanged (`workspace_registry.rs:500-504`).
- Observation: `view.rs:326` retains pre-Phase-8 `rune::Color::TRANSPARENT` for the inactive fill; not a new literal. No screenshots exist, so pixel-level visual verification remains pending human attendance.

### Pillar 3: Color (4/4)

Evidence:
- New `p.warning` usage in the touched UI is limited to exactly the two contract points: `view.rs:389` (warning icon) and `view.rs:396` (unavailable label); both are paired with a distinct icon shape + readable text (non-color cue). Pre-existing `status.rs:100,103` approval/input warning icons are unchanged. No `p.warning` in Story readouts (`v11.rs` scan clean).
- Quick-new icon kept `p.icon_faint` + `.group_color(p.icon)` (`view.rs:437`); disabled styling is `.disabled(true).opacity(0.6)` + `opencode_ui::widgets::not_allowed` (`view.rs:438-443`), wrapper from `crates/opencode-ui/src/widgets.rs`; no warning recolor.
- No `p.accent`/`p.bg_accent` in Phase-8 touched feature/Story files; `p.danger` remains only pre-existing `status.rs:97` failed icon and menu Remove item (`actions.rs:665-670`). Grep over `features/workspace-registry/src` found no `#hex`/`rgb()` literal.
- Dominant/secondary distribution unchanged: list ground `p.bg_base`, header hover/press `p.hover`/`p.pressed`, icons `p.icon_muted`/`p.icon_faint`, text `p.text`/`p.muted`; variant-8 Story text uses only `p.text`/`p.muted`/`p.faint` (`v11.rs:387-398`).

### Pillar 4: Typography (4/4)

Evidence:
- Feature `UI_SMALL` remains `11.0/440/lh 16.0` (`view.rs:26`), used for the unavailable label; title uses `opencode_ui::style::UI` 13/440 (`view.rs:374`); empty-state title uses existing `UI_MED` 13/530 (`view.rs:203`). No new text size/weight introduced.
- Story variant-8 readouts use default `rune::text` (`BODY` 13/440/lh 20) with no `.font()`, `.mono()`, `.single_line()`, `.truncate_fade()`, or `.selectable()` (grep of `v11.rs` clean); every readout is `.wrap().w_full()` (`v11.rs:387-398`).
- Story scenario detail uses fixed short labels/booleans only; no user paths in readout text (`v11.rs:310-383`).

### Pillar 5: Spacing (4/4)

Evidence:
- Variant-8 panel uses only `gap(8.0)`: outer col `v11.rs:399`, trace col/rows/readout `v11.rs:387-392`, preview col/rows/box wrapper `v11.rs:398`; preview height `h(240.0)` (multiple of 4, not a spacing value); no `.padding`, `.mt`, `.fill`, `.border`, `.radius`, `.clip_soft` added to variant-8 panel. Variant-8 sections are not `.focusable(true)`.
- Existing Story root `workspace_registry.rs:500-504` unchanged (`padding(20.0)`, `gap(12.0)`).
- Unavailable header adds zero new margin/padding/gap literals: warning icon and label are direct header children inheriting the existing `gap(5.0)` (`view.rs:321`, `383-401`); header keeps `h(ROW_H=28.0)`, `px(6.0)`, `radius(6.0)` (`view.rs:319-323`).
- Flex/shrink contract implemented: title `.grow(1.0).shrink().min_w(0.0).truncate_fade()` (`view.rs:377-381`), label `.shrink().min_w(0.0).truncate_fade()` (`view.rs:397-400`), warning icon `.shrink_by(0.0)` (`view.rs:391`), quick-new & More `.size(22.0,22.0).shrink_by(0.0)` (`view.rs:416-417`, `454-455`). No `.shrink(0.0)` present.

### Pillar 6: Experience Design (3/4)

Verified coverage (contract met, improvements since prior audit confirmed):
- **Prior-audit defects fixed:** `RoundTarget::SingleRows` no longer calls `BeginRound`; pending pairs flow through the shared ReadyL `sync_identity` + `EnqueueRow` flush preserving other rows' prior availability (`availability.rs:377-379`, `424-435`); `pending_single.retain(|(k, _)| visible_key_set.contains(k))` filters removed rows before use (`availability.rs:356`); `ProbeItem::FetchL`/`ProbeCompletion::LResolved` carry originating `scope` + `generation` + `batch_epoch` and the poll guard validates all four terms before any cycle/machine/batch mutation (`availability.rs:109`, `114`, `362-366`; `probe.rs:153`, `181`, `212-217`, `241-246`, `408-412`); pool `stale_l` is scope-keyed and cleared on Disabled/CancelQueued/Enabled FetchL/close/non-empty LResolved (`probe.rs:96-109`, `376`, `383`, `409`, `463`); empty-pending SingleRows stays `Idle(SingleRows)` and the idle gate splits AllVisible/visible vs pending (`availability.rs:377-379`, `419`).
- **No probing noise / prior carry:** `forces_closed` returns prior-known carry for `Probing`/`Inconclusive` (`availability.rs:37-39`); `Complete` maps `Inconclusive` preserving `last` (`availability.rs:156`); `Tick` expiry yields `Inconclusive(Timeout, last)` (`availability.rs:169`). No per-row spinner/banner/Toast/modal paths in `view.rs`.
- **Guards & disabled states:** header never disabled; `.on_press` order is `take_drag_press` → `if unavailable { return; }` → `set_expanded_for` → `tx.instant()` (`view.rs:329-338`); `set_expanded_in` early-returns before `apply_change` for both directions (`actions.rs:166`); `open_draft_for` early-returns via shared `quick_new_disabled` (`actions.rs:630-633`, `availability.rs:274-276`); `server_unavailable_for_draft` reads only cached health (`registry.rs:299-302`); `stamp` includes `health::version()` (`registry.rs:107`); quick-new `not_allowed` + conditional `.disabled(true).opacity(0.6).append_control_description(reason)` (`view.rs:438-443`).
- **Persistence isolation & row_open domain:** availability/probe paths contain no `apply_change`/`set_expanded`/`to_json`/`storage_write_json`/`adopt_directory`; `poll` has one gated `host.registry_mut()` (`availability.rs:462-464`); no `doc.expanded(` outside `State::row_open` (`state.rs:368`) and `model.rs`; 10/10 consumers switched (`view.rs:79-80,117-118,493-499`; `focus.rs:261-264`; `state.rs:474-506`; `lib.rs:479-483,503-506,533-536`; `sessions.rs:66,300-312`); `after_stream` runs availability poll before `flush_loads` without short-circuit (`lib.rs:353-358`).
- **Empty / mode-off / reconnect domain:** `poll` idles with zero work when no visible/pending rows (`availability.rs:418-423`); mode-off/non-live/non-Ready guards (`availability.rs:305`, `316-337`); `after_stream` flushes probe wake cancels on all three paths (`lib.rs:337-353`); `session_event` has no probe hook (`sessions.rs:120-252`); `session_reconnected` requests one reconnect round inside its existing single `registry_mut` (`sessions.rs:256-275`).
- **Empty/error states & confirmation:** empty state and Add-folder row unchanged; Rename/Remove dialogs unchanged (`DialogState` still 3 variants, exhaustive helpers untouched); unavailable rows keep More/right-click/`Shift+F10` menu, drag, Rename, Remove wiring (`view.rs:339-353`, `actions.rs:638-715`) with no availability branch.
- **Story variant 8:** 4-row neutral fixture and 5-stage machine (`v11.rs:273-308`), deterministic pure trace (`v11.rs:312-384`), real production sidebar preview at 240pt (`v11.rs:398`); `'p'` no-op outside variant 8 (`v11.rs:291`), `'v'` remains variant-7-only (`v11.rs:53`).

Defects (code-derived, WARNING-level — pillar scored 3/4 because these remain open/deferred and interaction retention is not runtime-verified):
1. **WARNING — added/restored row probe uses raw caller spelling, not stored `entry.directory`** (`availability.rs:261-271`; callers `actions.rs:129`, `actions.rs:285`). See Top Fix #1. The stored row directory may be normalized (`model.rs:244`), so the `path=` probe target can diverge from the row identity on normalization-differing adds (edge: false `Folder unavailable`/fold of a valid row, violating UI-SPEC §2.4 m-3 exact-row-directory).
2. **WARNING (latent) — `State::open_keys` uses compile-target platform** (`state.rs:374`) vs `host.host_platform()` in `sessions.rs:300,91`. Equivalent today (`registry.rs:35-36` returns `HostPlatform::current()`), but would desync the open load domain from `visible_set` if per-server platform lands (open rows could stop lazy-loading/rendering). See Top Fix #2.
3. **WARNING — stale-`L` branch can leave an old `PROBE_WAKE_KEY` armed when the visible list is empty** (`availability.rs:396-399`, `451-454`). Wake hygiene only; no row-state impact. See Top Fix #3.
4. **Minor (info) — `availability.rs` at 510/520 line hard cap** (UI-SPEC `08-UI-SPEC.md:608` target `<=350`, hard `<=520`); no headroom for Phase 9 waterline additions.
5. **Minor (info) — `availability.rs:312-315` duplicate `Fixture` guard and `:419` redundant `ready` re-check** (style/dead code only).
6. **Minor (info) — inconsistent `ProbeFailKind` for empty-`l`/pool fallbacks** (`probe.rs:419` Transport vs `:221`, `:250`, `:154` Other); fieldless diagnostics only, runtime behavior identical.
7. **Minor (doc drift) — `v11.rs:1-3` module doc still describes only "Story variant 7 (`Scroll restore & retry`)"** though the file now also hosts variant 8.
8. **Evidence gap — unavailable-row menu/drag/rename interactions are code-present but not runtime-observed** (`08-VERIFICATION.md` AVL-11 `PRESENT_BEHAVIOR_UNVERIFIED`; `08-07-SUMMARY.md` post8b `not_observed`: `keyboard_menu_not_observed`, `rename_not_observed`, `drag_not_observed`; 08-08/08-09 optional harness not driven). No synthetic/Story evidence is upgraded to human attendance here.

---

## Files Audited

- `packages/desktop/features/workspace-registry/src/availability.rs` (510 lines)
- `packages/desktop/features/workspace-registry/src/view.rs` (605 lines)
- `packages/desktop/features/workspace-registry/src/state.rs` (506 lines)
- `packages/desktop/features/workspace-registry/src/actions.rs` (734 lines)
- `packages/desktop/features/workspace-registry/src/sessions.rs` (491 lines)
- `packages/desktop/features/workspace-registry/src/focus.rs` (488 lines)
- `packages/desktop/features/workspace-registry/src/lib.rs` (546 lines)
- `packages/desktop/features/workspace-registry/src/host.rs` (153 lines)
- `packages/desktop/features/workspace-registry/src/model.rs` (register/normalize check)
- `packages/desktop/features/workspace-registry/src/path.rs` (platform/normalization check)
- `packages/desktop/apps/desktop/src/workspace/registry.rs` (591 lines)
- `packages/desktop/apps/desktop/src/workspace/registry/probe.rs` (464 lines)
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (696 lines)
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (400 lines)
- `packages/desktop/crates/opencode-i18n/locales/rune/en.json` (lines 895-918)
- `packages/desktop/crates/opencode-i18n/locales/rune/zh.json` (lines 620-643)
- `packages/desktop/crates/opencode-ui/src/widgets.rs` (`not_allowed` decision path, referenced)
- `.planning/phases/08-reg-10-row-open/08-UI-SPEC.md` (approved contract)
- `.planning/phases/08-reg-10-row-open/08-CONTEXT.md`
- `.planning/phases/08-reg-10-row-open/08-01..08-09-PLAN.md` and `08-01..08-09-SUMMARY.md`
- `.planning/phases/08-reg-10-row-open/08-VERIFICATION.md`, `08-REVIEW.md`, `08-REVIEW-DISPOSITION.md`, `08-08-REVIEW.md`
- `AGENTS.md`, `packages/desktop/AGENTS.md`
