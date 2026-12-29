---
phase: 03-registry-sidebar-interactions-persistence
plan: 01
subsystem: ui
tags:
  - rust
  - rune
  - desktop
  - workspace-registry
  - sidebar
  - persistence
  - scroll
  - dialogs
requires:
  - phase: 02-custom-sidebar-layout-mode-navigation-surface
    provides: Custom sidebar layout mode, NavSurface::Registry, A-1 Open tabs strip, thin WorkspaceRegistryHost adapter
provides:
  - Localized Phase 3 gap fixes G1-G8 in the workspace-registry feature crate and desktop adapter
  - Separated model/Story, build/check, code-audit and real-host gate evidence (with real-host items pending/blocked)
affects:
  - 04-session-projection-status-relative-time
  - 05-retained-scope-acceptance-hist-regression
tech-stack:
  added: []
  patterns:
    - Explicit MenuState ownership with tagged Registry popup and adapter-only dismissal
    - Mount-scoped scroll restore state and BootedDirty scroll promotion through the hydration gate
    - Explicit DialogState return_focus with no-focus stale/scope-invalid close helper
    - Normalized single-line display fallback and guarded quick-new action helper
key-files:
  created:
    - .planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md
  modified:
    - packages/desktop/features/workspace-registry/src/actions.rs
    - packages/desktop/features/workspace-registry/src/state.rs
    - packages/desktop/features/workspace-registry/src/lib.rs
    - packages/desktop/features/workspace-registry/src/host.rs
    - packages/desktop/features/workspace-registry/src/dialog.rs
    - packages/desktop/features/workspace-registry/src/view.rs
    - packages/desktop/apps/desktop/src/workspace/registry.rs
key-decisions:
  - Registry popup ownership is an explicit MenuState in StateSlots; the adapter dismisses only the popup whose tag starts with REGISTRY_MENU_TAG_PREFIX.
  - Scroll restore resets observed/restore flags per fresh mount, preserves a live observed offset across hydration, and promotes Booted scroll changes to BootedDirty without writing until Ready.
  - Dialog focus restoration uses an explicit row/more return target stored in DialogState; stale/scope-invalid closes use close_dialog_without_focus and never focus old-scope keys.
  - Path-derived fallback titles are normalized at the view boundary through single_line_title (with a non-empty fallback), without changing path/model semantics.
  - Quick-new and more actions swallow post-drop presses using the normalized directory key and check scope/generation/enabled before opening drafts or menus.
actuals:
  tokens: 8806
  tasks: 3
  commits: 3
requirements-completed:
  - REG-03
  - REG-05
  - REG-06
  - REG-09
  - REG-11
  - UI-02
  - UI-04
  - UI-07
  - UI-08
  - ACT-01
  - ACT-02
  - ACT-03
  - ACT-04
  - ACT-05
  - ACT-06
  - X-02
  - X-03
  - X-05
  - VIS-01
  - VIS-02
  - VIS-04
  - REQ-workspace-per-directory
  - REQ-workspace-rename
  - REQ-workspace-remove
  - REQ-new-session-button
coverage:
  - id: D1
    description: "Scroll persistence/restore change detection, mount-scoped re-arm, and BootedDirty retention (G1/G2/G8)"
    requirement: REG-09
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings"
        status: pass
    human_judgment: true
    rationale: "No automated tests under packages/desktop; live scroll/restart behavior still requires attended native/Web real-host gate."
  - id: D2
    description: "Menu ownership/tag cleanup, stale pending-pick pruning, dialog focus restore/fallback, a11y status slot, normalized fallback, quick-new/more guards (G3/G4/G5/G6/G7)"
    requirement: UI-07
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings"
        status: pass
      - kind: manual_procedural
        ref: "Workspaces/Registry headless Story observations (model/Story evidence only)"
        status: unknown
    human_judgment: true
    rationale: "Live pointer/keyboard/Shift+F10/drag/focus/dialog/theme/RTL/narrow-width observations are not attended; code-audited with manual visual backstops pending."
  - id: D3
    description: "Three-class evidence records and early real-host persistence gate checklists"
    requirement: REG-11
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1 && pwsh scripts/web.ps1 -Check"
        status: pass
    human_judgment: true
    rationale: "Real-host native SQLite, served Web localStorage, scope isolation and visual matrices remain pending/blocked; never claimed from Story/build."
duration: 17 min
completed: 2026-12-27
started: 2026-12-27T16:28:00+08:00
finished: 2026-12-27T16:45:22+08:00
plan_head_before: bbb22becbb
status: complete
---

# Phase 3 Plan 1: Registry Sidebar Interactions & Persistence Summary

**Localized G1-G8 patches make scroll changes/re-arm/Booted retention, Registry-owned menu cleanup, dialog focus restore, status a11y, fallback title normalization and quick-new guards correct, with separated model/Story, build/check, code-audit and pending real-host evidence.**

## Performance

- **Duration:** ~17 min (task commits 2026-12-27T16:38:18+08:00 and 2026-12-27T16:40:11+08:00; evidence audit finished 2026-12-27T16:45:22+08:00)
- **Started:** 2026-12-27T16:28:00+08:00 (approx., session start)
- **Completed:** 2026-12-27T16:45:22+08:00
- **Tasks:** 3/3 completed (Task 3 audit/evidence commit recorded in follow-up metadata commit)
- **Files modified:** 7 source files + evidence/gate docs

## Accomplishments

- **Task 1 (G1/G2/G4/G8):** Fixed `set_scroll_top` ordering/change detection (`actions.rs:39-51`); made scroll restore mount-scoped with `clear_rendered`/`rendered` and re-arm on scope switch/mode re-entry (`state.rs:349-370`, `lib.rs:281-314`); preserved Booted scroll changes as `BootedDirty` and wrote once at Ready (`lib.rs:170-232`, `lib.rs:77-101`); tracked/tagged Registry menu ownership and dismissed only Registry-owned popups on scope/mode cleanup (`state.rs:93-100`, `actions.rs:616-697`, `host.rs:123-126`, adapter `workspace/registry.rs:359-369`); pruned old-scope pending picks and stale picked tokens (`lib.rs:316-326`); strengthened pending-pick guards with scope/generation/enabled checks (`actions.rs:306-344`, `lib.rs:235-263`).
- **Task 2 (G3/G5/G6/G7):** Added explicit `return_focus` to `DialogState` and dialog open/menu threading (`state.rs:103-124`, `actions.rs:398-444`, `view.rs:366-496`); `cancel_dialog(host, tx)` restores valid current-scope focus targets on all close paths while `close_dialog_without_focus` handles stale/scope-invalid closes (`actions.rs:429-517`, `lib.rs:266-279`, `lib.rs:281-286`); Remove confirm falls back to next/nearest visible row header or `registry-add-folder-empty` when list empty (`actions.rs:550-598`); adapter overlay `.with_dismiss` closures pass `tx` (`workspace/registry.rs:448,464`); status slot is `a11y_hidden` while row label keeps `sessionStatus` (`view.rs:544,576-583`); path fallback goes through `single_line_title` with non-empty fallback (`view.rs:345-346,765-772`); quick-new/more swallow post-drop presses with directory key and guard via `open_draft_for`/`open_workspace_menu` `is_current` (`actions.rs:601-614`, `view.rs:449-496`).
- **Task 3:** Ran build/check/guardrails/Web diagnostic, headless `Workspaces/Registry` Story probes, code audit with file:line evidence, structural/manifest audit, and recorded the separated early real-host gate in `03-REAL-HOST-GATE.md` (no source edits in Task 3).

## Task Commits

1. **Task 1: End-to-end per-scope persistence and scroll correctness with scope/mode cleanup (G1/G2/G4/G8)** — `b6a44316b4` (feat)
2. **Task 2: Dialog focus restore, row/a11y/fallback hardening and quick-new/more guards (G3/G5/G6/G7)** — `9df43142ef` (feat)
3. **Task 3: Audit requirements, build/check/Story evidence and early real-host gate** — `6d03ffb32a` (docs: this file + `03-REAL-HOST-GATE.md`)

**Plan metadata:** final docs commit with SUMMARY/STATE/ROADMAP/REQUIREMENTS/state bookkeeping.

## Files Created/Modified

- `packages/desktop/features/workspace-registry/src/actions.rs` (699 lines) — G1 scroll fix, G4 menu ownership/tag/cleanup + pending-pick guard, G3 dialog focus/return_focus/no-focus close/remove fallback, G7 `open_draft_for`, menu return_focus threading.
- `packages/desktop/features/workspace-registry/src/state.rs` (416 lines) — `MenuState`, DialogState `return_focus`, mount-scoped `note_rendered` reset, `clear_rendered`/`rendered`; removed now-unused `Phase::is_ready`.
- `packages/desktop/features/workspace-registry/src/lib.rs` (511 lines) — `REGISTRY_MENU_TAG_PREFIX`, hydrate observed preservation, drain_scroll BootedDirty/Ready rewrite, drain_picked enabled guard, close_stale_dialog/clear_disabled_state no-focus + menu/rendered cleanup, poll scope-change menu/pick/scroll-sink cleanup.
- `packages/desktop/features/workspace-registry/src/host.rs` (138 lines) — `dismiss_registry_menu` default hook.
- `packages/desktop/features/workspace-registry/src/dialog.rs` (176 lines) — pass `tx` to `cancel_dialog` call sites (Cancel/outside close); layout/copy contract unchanged.
- `packages/desktop/features/workspace-registry/src/view.rs` (780 lines) — row/more return targets, directory-key drag-press swallowing + guarded quick-new, status slot `a11y_hidden`, `display_fallback` normalization, `workspace_header_key` helper.
- `packages/desktop/apps/desktop/src/workspace/registry.rs` (475 lines) — adapter `dismiss_registry_menu` tag check + popup dismiss; overlay `.with_dismiss` passes `tx`.
- `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` — separated model/Story, build/check, and real-host gate checklists/observations.
- `.planning/phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md` — this summary.

## Evidence — Class 1: Model/Story (not real-host evidence)

Headless command shape from `packages/desktop` (`persists() == false`, fixture in-memory; output under approved temp dir):

- `cargo run -q -p opencode-desktop --offline -- --list-stories` → includes `"path": "Workspaces/Registry"`, `"group": "Workspaces"`.
- `.\target\debug\opencode-desktop.exe --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant <name> --settle --at 1.0 --tree <temp>/<name>.json [--script <temp>/key-<x>.json]`

| Observation | Result |
|-------------|--------|
| Lifecycle initial → `s` | `changed: true`; `scrollTop: 12.0 → 17.0`; entries/expanded unchanged (G1) |
| No-op guard `t` / `b` / `g` | each `changed: false`; document JSON byte-identical to initial; orphan expanded keys untouched |
| No-op guard first `x` | `changed: true`; alpha gets `removedAt`; alpha's own expanded key removed; other/orphan expanded keys untouched |
| No-op guard repeated `x` (`xx`) | `changed: false`; document JSON byte-identical to single-`x` state |
| Sorting `e` → `ee` | first `e` expands beta (`expanded.beta=true`); second `e` collapses (key deleted, never persists false) |
| Sorting `o` | `changed: true`; visible-only reversal sets gamma order 0, alpha 1, beta 2; visible rows follow order |
| Damaged initial / `c` / `l` | invalid `removedAt` recovered as absent; missing-title entry dropped; invalid `scrollTop` → 0; whole-corrupt expanded → `{}` with entries/scroll preserved; legacy missing expanded → `{}` with entries/scroll (`24.0`) preserved |
| Path boundaries | duplicate normalized key first-valid-wins; relative/empty/blank/device/extended/pseudo-UNC rejected; trailing-space key distinct; root/drive/UNC default titles non-empty; expanded raw keys normalized |
| Empty initial | visible `(empty)`, entries `[]`, no fallback group |

Same-value `set_scroll_top` false/write-free branch: code audit only (`actions.rs:39-51`, `model.rs:378-385`); no Story trigger emits a same-value call. Live pointer/keyboard/Shift+F10/drag/focus/dialog/menu observations are not claimed (pending manual/human-attended).

## Evidence — Class 2: Build/Check (not real-host evidence)

All run from repo root with the explicit `cd packages/desktop && ...` prefix:

| Command | Result |
|---------|--------|
| `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | Finished, exit 0 |
| `cd packages/desktop && cargo check -p opencode-desktop --offline` | Finished, exit 0 (pre-existing warnings only) |
| `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | Finished, exit 0, no diagnostics |
| `cd packages/desktop && cargo build -p opencode-desktop --offline` | Finished `dev`, exit 0 |
| `cd packages/desktop && pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed)`, exit 0 |
| `cd packages/desktop && pwsh scripts/web.ps1 -Check` | Finished `opencode-web` check; `web clock: 2083 files in 60 crates, no std::time::Instant or SystemTime::now`; exit 0 |

Web probe facts recorded separately: default root toolchain `x86_64-pc-windows-msvc` only; `packages/desktop` `rust-toolchain.toml` selects 1.99.1 whose targets include `wasm32-unknown-unknown`; `wasm-bindgen` CLI not found; `packages/desktop/target/web` absent. Hence `web.ps1 -Check` is a pass diagnostic, while the served Web real-host gate remains blocked/pending (missing `wasm-bindgen` + served bundle; Windows/wasm `HostPlatform::current()` → Linux fallback risk unverified; no toolchain installed).

## Evidence — Class 3: Real-Host Gate Status (pending/blocked, never claimed passed)

Full checklists/observations are in `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md`:

- Native SQLite full-exit/restart (seeded cold-start preservation, `Waiting→Booted→BootedDirty→Ready`, register/auto-expand, rename, remove/restore, drag sort, collapse/expand keys, `scrollTop>0` across restart/re-entry, no-change zero writes after ~2s settle, normal complete quit): **pending (manual/human-attended)**.
- Web localStorage reload (`opencode.global.dat:workspace-registry.v1` and `opencode.global.dat:<scope>\u0000workspace-registry.v1`, same scenarios + flush/pagehide): **blocked/pending** — missing `wasm-bindgen` CLI and `target/web` served bundle; Windows/wasm fallback risk caveat; no toolchain install performed.
- Real local + distinct non-local server scope isolation (never two local/sidecars; two SQLite rows/hex keys or two localStorage keys; independent rows/titles/order/expanded/scrollTop; no cross-scope writes): **pending (manual/human-attended)**.
- Visual/attended backstops: narrow-width/sidebar resize 136–640pt and standard↔narrow transition, theme/high-contrast matrix, RTL/LTR matrix, reduced motion, live pointer/keyboard/Shift+F10/drag/focus/dialog/menu: **pending (manual/human-attended)**.

## Code Audit — Phase 3 Requirements (file:line evidence, code-audited status)

Residual real-host/live-visual items remain pending as above; code-level evidence:

| Requirement | Code audit evidence (file:line) | Status |
|-------------|---------------------------------|--------|
| REG-03 | `host.rs:129-138` per-scope keys (`workspace-registry.v1`; `<scope>\0workspace-registry.v1`); `lib.rs:57-165` hydration gate/Ready write-once; `actions.rs:178-225` write gate `changed && Ready && persists`; `lib.rs:330-389` scope change/drain/poll; `state.rs:349-370` mount-scoped restore; `lib.rs:170-232` scroll retention | Code-audited; native/Web/scope real-host pending/blocked |
| REG-05 | `model.rs:185-203` visible filter/sort/tie-break; `view.rs:79-132` rows only visible current scope, no Ungrouped; `view.rs:176-243` empty state + Add folder; `view.rs:322-499` row visual/actions/labels | Code-audited; live visual pending |
| REG-06 | `actions.rs:306-344` official picker, cancel no-op, disabled/off guard; `actions.rs:228-247` register + auto-expand single batch; `model.rs:220-267` order max+1 incl removed, restore original, roots/UNC default titles; `path.rs:46-130` normalization/registrable/default title; `actions.rs:171-176` notReady Toast | Code-audited; live picker/real-host pending |
| REG-09 | `actions.rs:39-51` set_scroll_top fix; `state.rs:349-395` restore only at observed 0/saved >0/not issued; `lib.rs:374-376` instant restore; `lib.rs:170-232` coalesced scroll drain; `actions.rs:162-169` expand true/collapse delete key; `model.rs:387-396`; `view.rs:406-412` drag start guards; `state.rs:195-273` drag state machine/visible reorder; `actions.rs:152-160,384-396` reorder_for; `view.rs:774-780` drag-press swallow | Code-audited; live drag/scroll pending |
| REG-11 | `actions.rs:178-225` single-write gate; `actions.rs:252-256` is_current; `lib.rs:235-263` stale picked drop; `lib.rs:266-326` stale dialog/menu/pick cleanup; `model.rs:102-158,378-396` tolerant decode/sanitize/no panic; `host.rs:123-126` dismiss hook; `actions.rs:306-344` pick guard | Code-audited; real-host pending |
| UI-02 | `view.rs:322-499` row geometry/chevron/folder/title/actions; `view.rs:345-346,765-772` single-line normalized title; `view.rs:449-499` fixed 22×22 quick-new/more low-emphasis + labels/help/focus; `view.rs:394-407` contextmenu/Shift+F10 + drag; `view.rs:149-159` single vertical scroller | Code-audited; live visual/matrix pending |
| UI-04 | `view.rs:81,410-437` expanded uniquely drives chevron/aria-expanded/content; `model.rs:209-211,387-396` default collapsed/true-only; `actions.rs:228-247` add/restore auto-expand; `actions.rs:162-169` collapse deletes key | Code-audited; live fold pending |
| UI-07 | `view.rs:394-404,466-496` menu open paths; `actions.rs:616-697` tagged menu + Rename/danger Remove + min_width + return_focus; `dialog.rs:16-176` official overlay/dialog contract; `actions.rs:473-517,550-598` close/focus; `lib.rs:266-314,354-362` scope/mode cleanup; `workspace/registry.rs:448,464` dismiss tx | Code-audited; live menu/dialog focus pending |
| UI-08 | `view.rs:371,442-443,472-473,544` accessible names/help/status; `view.rs:576-583` status slot `a11y_hidden` incl working ring; `view.rs:619-639` hidden status marks; `dialog.rs:56-57,131-133` dialog/alertdialog labels/described_by | Code-audited; live a11y pass pending |
| ACT-01 | `dialog.rs:23-53,56-97` prefill/select/disabled/Enter/Cancel/Save; `actions.rs:520-548` trim-empty/unchanged no-write/local-only; `model.rs:293-307` rename title only | Code-audited; live dialog pending |
| ACT-02 | `actions.rs:141-150,520-548` only `rename_in` local model; `model.rs:293-307` updates only `title`; adapter `open_draft_in`/session flows untouched; no official project write in Registry | Code-audited |
| ACT-03 | `dialog.rs:100-176` alertdialog/description/Cancel autofocus/danger_surface; `actions.rs:550-598` Confirm/remove + focus fallback; `dialog.rs:111-164` Escape/outside cancel no data change | Code-audited; live dialog pending |
| ACT-04 | `model.rs:220-267,272-290` restore original record/no duplicate; sessions/data untouched; adapter session rows official read-only (`workspace/registry.rs:321-345`); `view.rs:503-579` session rows from official projection | Code-audited; real-host reachability pending |
| ACT-05 | `view.rs:449-465` quick-new calls `open_draft_for`; `actions.rs:601-614` official `open_draft_in` only; no Registry/order/expanded/title/layout mutation; `view.rs:453` drag-press swallow; `workspace/registry.rs:247-249` official flow | Code-audited; live quick-new pending |
| ACT-06 | `actions.rs:171-176` non-blocking Toast; `lib.rs:235-263` stale picks dropped; `actions.rs:252-256,306-344` scope/generation/enabled guards; `view.rs:149-159` scroll sink scope; `lib.rs:281-326` mode/scope cleanup | Code-audited; real-host stress pending |
| X-02 | `view.rs:382,449,479,563,566-571` focus/aria/keyboard; `view.rs:664-699` roving Up/Down/Home/End + scroll-into-view; `view.rs:453,483,569` Enter/Space; `actions.rs:473-517` focus restore; `dialog.rs:32,118` Enter/autofocus; `view.rs:619-639` reduced-motion static ring | Code-audited; keyboard/live pending |
| X-03 | `view.rs` uses `Pal`/`kit` semantic tokens only; `view.rs:424` `mirror_in_rtl`; `view.rs:235,309,435,525,593` `Direction::Auto`; logical padding in row/session/dialog; path strings/help LTR isolation baseline (`view.rs:442-443,472-473` labels) | Code-audited; theme/RTL visual matrices pending |
| X-05 | `actions.rs:171-176` notReady Toast; `model.rs:102-158,378-385` tolerant decode/sanitized scroll; `path.rs:46-130` rejects malformed paths; `actions.rs:178-225` no half-update single write gate; `lib.rs:235-263` stale callbacks dropped; `workspace/registry.rs:223-225` host write port (no disk-failure promise) | Code-audited; real-host failures pending |
| VIS-01 | `view.rs` row geometry/design tokens; `dialog.rs:54-97,129-175` `DialogSize::Normal`/`Fit::Content`/`sized_modal`/`p.layer1`/`elevate`/`clip_soft`; `view.rs:149-159` official scroller; no custom reskin | Code-audited; live visual pending |
| VIS-02 | `view.rs:322-499` hierarchy/low-emphasis actions strengthen via `group_color`/`hover_group_focus` without geometry change; `view.rs:503-615` session rows; `view.rs:176-243` concise empty state | Code-audited; live visual pending |
| VIS-04 | `dialog.rs:93-94,171-172` official DialogSize/Fit; `dialog.rs:43-53,111-164` button order/Cancel default/danger_surface; reduced-motion dialog transition official; hover/press/drag tokens | Code-audited; theme/narrow/RTL visual pending |
| REQ-workspace-per-directory | `path.rs:46-97` normalized directory identity; `model.rs:185-218` entries keyed by directory key; `view.rs:79-132` visible rows; Story path-boundaries observation | Code-audited + model/Story |
| REQ-workspace-rename | `model.rs:293-307`; `actions.rs:520-548`; `dialog.rs:16-97`; duplicate titles allowed; local-only | Code-audited; live dialog pending |
| REQ-workspace-remove | `model.rs:272-290` locked ADR no-op own-key-only; `dialog.rs:100-176`; `actions.rs:550-598`; `model.rs:220-267` restore | Code-audited + Story no-op guard |
| REQ-new-session-button | `view.rs:438-465` per-row quick-new button; `actions.rs:601-614`; adapter `workspace/registry.rs:247-249` | Code-audited; live pending |

## Code Audit — G1-G8 Closure Map

| Gap | Closure evidence (file:line) | Evidence class |
|-----|------------------------------|----------------|
| G1 | `actions.rs:39-51`: removed pre-write of `scroll.saved`; `apply_change` syncs previous saved then mutates; saved updated only when changed; `model.rs:378-385` equality/sanitize; Lifecycle Story `s` changed true 12→17 | Code audit + model/Story |
| G2 | `state.rs:349-370`: `note_rendered` resets observed/restore_pending/restore_issued on scope change and arms; `clear_rendered`; `lib.rs:107-130,138-151` preserves live observed >0 and resets fresh mount; `lib.rs:281-314` clears rendered on mode disable; `state.rs:376-395` restore only at observed 0/saved>0/not issued; `lib.rs:374-376` instant restore; drain_scroll mount-0 guard `lib.rs:184-203` | Code audit |
| G3 | `state.rs:103-124` explicit `return_focus`; `actions.rs:398-444` dialog open stores/passes it; `view.rs:366,394-404,466-496` row/more targets; `actions.rs:473-517` cancel restores valid current-scope target (`tx.focused() != target`, `tx.return_focus`, Escape no duplicate conflict); `actions.rs:458-471` no-focus close; `actions.rs:538-543,561-565` stale submit/confirm no-focus; `actions.rs:550-598` confirm remove closes without focusing removed row and falls back to next/nearest visible row header or `registry-add-folder-empty` (never `registry-add-folder-row` on empty); `lib.rs:266-279,281-286` stale/mode-off use no-focus; adapter `workspace/registry.rs:448,464` pass tx | Code audit |
| G4 | `state.rs:93-100` explicit `MenuState`; `lib.rs:47` tag prefix; `actions.rs:616-697` tags menu + records ownership + clears on pick/dismiss (Some/None) before is_current; `host.rs:123-126` host hook; `workspace/registry.rs:359-369` dismiss only Registry-tagged popup; `lib.rs:354-362` scope change dismiss/clear + `prune_pending_picks` (`lib.rs:316-326`); `lib.rs:281-314` mode-off dismiss/clear; `actions.rs:306-344,235-263` pick guard enabled/scope/generation | Code audit |
| G5 | `view.rs:576-583` status slot `.a11y_hidden()` covers all marks incl `activity_ring_sized`/`activity_ring_static`; `view.rs:619-639` ring switch/reduced-motion; `view.rs:538-544` row label `rune.registry.sessionStatus` retained | Code audit |
| G6 | `view.rs:345-346,765-772` `display_fallback` normalizes `default_title` through `single_line_title` (non-empty fallback) then normalizes stored title; same `title_text` used for row label/title, menu title (`view.rs:366-368`), rename prefill/remove description via menu threading (`actions.rs:616-697`); `path.rs:101-130` model default_title unchanged | Code audit |
| G7 | `actions.rs:601-614` `open_draft_for` guards is_current/enabled then official `open_draft_in` without Registry/layout mutation; `view.rs:449-465,483-496` quick-new/more call `take_drag_press` with normalized directory key `draft_key`/`more_key`; `view.rs:774-780` compare `Dropped.key`; `view.rs:388,569` row/session presses swallow; row `on_drag` primary/no-mod guard `view.rs:406-418`; inline actions never fold/drag (child press ownership + guarded handlers) | Code audit |
| G8 | `lib.rs:170-232` drain_scroll: scope/enabled/finite>=0/equality guards; Booted -> update doc scroll + promote BootedDirty no write; BootedDirty update doc no write; Ready update live doc scroll + single `(storage_key, doc.to_json())` write; `!persists` only in-memory saved; `lib.rs:77-101` ready phase 2 writes BootedDirty once after sync_scroll; cold start `0|1` read no write; `lib.rs:184-203` mount-0/restore-pending no clobber | Code audit |

## Code Audit — Constraints and Structural/Manifest Confirmation

- **Touch surface:** `git diff --name-only bbb22becbb..HEAD` lists exactly the 7 planned source files; `git status --short -- packages/desktop` is clean; no changes in `packages/core`, protocol, server, TUI, `packages/desktop/Cargo.toml`, `packages/desktop/Cargo.lock`, or feature `Cargo.toml`.
- **Pre-edit manifest comparison:** SHA-256 manifest saved before Task 1 edits; all 7 planned files changed; `requirement-v2.md`, `requirement.md`, reference images (`sidebar-project-rename.png`, `sidebar-settings-place.png`, `undo-and-copy.png`), `Cargo.toml`, `Cargo.lock`, `en.json`, `zh.json` all hash-identical to manifest.
- **No tests:** no `#[test]`, `#[cfg(test)]`, `tests.rs`, or test files under `packages/desktop`; guardrails arch-check zero tests.
- **No new copy/DialogSize/deps/App fields:** en/zh registry keys unchanged (`rune.registry.*` still 25 keys in en; tables-check ok); `dialog.rs` still only `DialogSize::Normal` + `Fit::Content`; no dependency edits; runtime state remains in `StateSlots` (`WORKSPACE_REGISTRY`), guardrails reports 93/94 effective App fields; feature crate `#![forbid(unsafe_code)]` intact.
- **File-size cap:** actions.rs 699, state.rs 416, lib.rs 511, host.rs 138, dialog.rs 176, view.rs 780 (<=800), adapter registry.rs 475.
- **Boundary:** feature crate owns business rules; adapter remains projection/wiring only (picker/open_draft_in/open_context_menu/dismiss hook, overlay dismiss tx); no core/protocol/server/TUI changes; pinned Rune rev unchanged.
- **Task 3:** no source edits; only evidence/gate + summary planning docs written.

## Decisions Made

- Menu ownership modeled as `MenuState` enum (closed/owned scope+generation) instead of booleans; adapter checks `Popup::tag_str()` prefix and only dismisses its own menu.
- Scroll restore re-arms per rendered mount (scope change or mode re-entry) and hydration preserves a live observed offset; Booted scroll promotes to `BootedDirty` and writes once when Ready.
- Dialog focus restore target is explicit (`return_focus`) from row header or more button rather than `tx.focused()` inside popup callback; stale/scope-invalid closes use no-focus close.
- Path fallback display title uses normalized `default_title` and, if normalization trims it empty, falls back to normalized directory string to guarantee a non-empty single-line title without changing `default_title` semantics.
- Removed now-unused `Phase::is_ready` after drain_scroll rewrite so feature `clippy -D warnings` stays clean.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug/Cleanup] Removed now-unused `Phase::is_ready`**
- **Found during:** Task 1 (G8 `drain_scroll` rewrite removed the only use)
- **Issue:** `cargo check` reported dead-code warning for `Phase::is_ready`; Task 2 feature clippy uses `-D warnings` and would fail.
- **Fix:** Deleted the unused `Phase::is_ready` method in `state.rs`.
- **Files modified:** `packages/desktop/features/workspace-registry/src/state.rs`
- **Verification:** Task 1 cargo checks and Task 2 feature clippy (`-D warnings`) passed.
- **Committed in:** `b6a44316b4` (Task 1 commit)

---

**Total deviations:** 1 auto-fixed (cleanup required by G8/clippy).
**Impact on plan:** No scope creep; only dead code removed because its sole caller changed by the planned G8 fix.

## Issues Encountered

- Web toolchain probe observation differed from the plan's initial assumption: `packages/desktop/rust-toolchain.toml` selects Rust 1.99.1, which has `wasm32-unknown-unknown` installed, so `pwsh scripts/web.ps1 -Check` passed (build/check diagnostic). The served Web real-host gate remains blocked/pending by missing `wasm-bindgen` CLI and absent `packages/desktop/target/web` bundle; no toolchain installed.
- No automated tests exist or were added under `packages/desktop`; all runtime/visual/real-host behavior remains attended-manual evidence.

## Outstanding Pending Items

- **Native SQLite full-exit/restart real-host gate:** pending (manual/human-attended) — cold-start seeded doc preservation, BootedDirty early-change scenario, register/rename/remove/restore/drag/collapse/scroll persistence, no-change zero writes after ~2s settle.
- **Web localStorage reload real-host gate:** blocked/pending — missing `wasm-bindgen` CLI and `packages/desktop/target/web` served bundle; Windows/wasm `HostPlatform::current()` → Linux fallback risk unverified; no toolchain install performed.
- **Real local + distinct non-local server scope isolation gate:** pending (manual/human-attended) — requires second real non-local server; never two local/sidecars.
- **Visual/attended backstops:** narrow-width/sidebar-resize 136–640pt and standard↔narrow, theme/high-contrast matrix, RTL/LTR matrix, reduced-motion/live pointer/keyboard/Shift+F10/drag/focus/dialog observations: pending (manual/human-attended).
- **Requirement bookkeeping caveat:** REQUIREMENTS.md checkboxes follow plan completion per workflow; this summary does not upgrade pending real-host/visual items to passed, and Phase 3 verification/real-host gate must still confirm them.

## Next Phase Readiness

- Code/evidence for Phase 3 plan 1 is ready for phase verification; Phase 4 can build on the isolated Registry crate/adapter and unchanged Phase 1/2 semantics.
- Real-host persistence gate and visual matrices remain outstanding manual checklists (see `03-REAL-HOST-GATE.md`) and must be completed by an attended native/Web session before claiming real-host acceptance.

---

*Phase: 03-registry-sidebar-interactions-persistence*
*Plan: 01*
*Completed: 2026-12-27*

## Self-Check: PASSED

- Key files exist: `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md`, `.planning/phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md` — FOUND.
- Task commits on HEAD: `b6a44316b4`, `9df43142ef`, `6d03ffb32a` — FOUND (all ancestors of HEAD).
- Build/check evidence re-run: feature/desktop checks, feature clippy `-D warnings`, desktop build, guardrails 14/14, `web.ps1 -Check` — PASSED (real-host gate remains pending/blocked as recorded).
- No source edits in Task 3; only evidence/summary/state/roadmap/requirements docs changed in Task 3 and metadata follow-up.
