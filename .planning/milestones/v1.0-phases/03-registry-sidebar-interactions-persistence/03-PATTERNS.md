# Phase 3: Registry Sidebar Interactions & Persistence - Pattern Map

**Mapped:** 2026-12-27
**Files analyzed:** 9 (7 existing files to audit/patch + 2 boundary files read-only unless host hook is needed)
**Analogs found:** 9 / 9 (all tracked source)

Scope: localized audit/patch of tracked baseline for gaps G1–G7. No crate rewrite, no Phase 1/2 semantic changes, no automated tests.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `packages/desktop/features/workspace-registry/src/actions.rs` | controller / feature actions | CRUD + persistence write gate | itself (`apply_change`, `register_in`, `open_workspace_menu`) | exact |
| `packages/desktop/features/workspace-registry/src/state.rs` | store / state machines | request-response + batch | itself (`DragState`/`drag_step`, `DialogState`, `ScrollState`) | exact |
| `packages/desktop/features/workspace-registry/src/lib.rs` | service / poll coordinator | batch + event-driven | itself (`poll`, `hydrate_scope`, `drain_scroll`, `clear_disabled_state`) | exact |
| `packages/desktop/features/workspace-registry/src/view.rs` | component / view builder | UI event handling | itself (`workspace_row`, `status_mark`, `take_drag_press`, `on_row_key`) | exact |
| `packages/desktop/features/workspace-registry/src/dialog.rs` | component / dialog view | request-response | itself (`rename_view`, `remove_view`) | exact |
| `packages/desktop/features/workspace-registry/src/host.rs` | boundary trait | request-response | itself (`WorkspaceRegistryHost`, `AppEnv/AppFeedback/AppOverlays`) | exact (extend only if needed) |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | adapter / projection | request-response + overlay/menu wiring | itself + `kernel.rs:204-216,731-735` + `shell/menus/popup/mod.rs` | exact |
| `packages/desktop/apps/desktop/src/shell/view/sidebar.rs` | shell view mount | region cache + scroll | itself (`sidebar_sessions_stamp`, `list`) | role-match |
| `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json` | config / copy | static | existing `rune.registry.*` keys | exact (no new keys expected) |

All listed analog paths pass `git ls-files`.

## Pattern Assignments

### G1 — `actions.rs` scroll change detection (`set_scroll_top`)

**Analog:** `packages/desktop/features/workspace-registry/src/actions.rs:39-53,181-227` + `state.rs:89-93` + `model.rs:378-385`

Current bug: lines 44-46 pre-write `scope_state.scroll.saved` before `apply_change`; `apply_change` calls `sync_scroll()` (state.rs:89-93), copying that value into the doc before `doc.set_scroll_top(value)`, so genuine changes report unchanged.

Pattern to copy (from `apply_change`, actions.rs:181-227):
```rust
let state = host.registry_mut();
let Some(scope_state) = state.scopes.get_mut(scope) else { return false; };
scope_state.sync_scroll();
let changed = match scope_state.phase.document_mut() {
    Some(doc) => change(doc, platform),
    None => false,
};
if !changed { return false; }
// Ready -> Some(doc.to_json()); Booted -> BootedDirty; only then storage_write_json
```
Fix shape: remove the pre-write at 44-46; let `apply_change` sync the previous `saved` and run `doc.set_scroll_top(value)`; only when `changed`, set `scroll.saved` from the resulting doc value (lines 48-51). `sanitize_scroll` in model.rs:378-385 provides finite/non-negative normalization. Preserve coalescing in `drain_scroll`; same value => `false`, no write.

### G2 / G8 — Scroll mount/restore state and Booted retention (`state.rs`, `lib.rs`, `view.rs`)

**Analogs:** `state.rs:42-54,339-374`; `lib.rs:54-157,159-204,258-333`; `view.rs:131-169`

Key state excerpt (state.rs:42-54):
```rust
pub(crate) struct ScrollState {
    pub(crate) saved: Cell<f64>,
    pub(crate) observed: Cell<f64>,
    pub(crate) restore_pending: Cell<bool>,
    pub(crate) restore_issued: Cell<bool>,
    pub(crate) restore_armed: Cell<bool>,
}
```
Patterns/constraints to preserve:
- `note_rendered` (state.rs:339-353) arms one restore when rendered scope changes; must also reset mount-scoped `observed`/`restore_issued` so A→B→A and leave/re-enter re-arm cleanly.
- `take_scroll_restore` (state.rs:357-374) restores only while live viewport is 0 and saved is finite `> 0.0`; one-shot via `restore_issued`. Do not use stale `observed` from a previous mount to cancel restore.
- `clear_disabled_state` (lib.rs:261-287) clears dialog/drag/pending picks/picked/scroll sink; add `last_rendered` (and menu state) so mode leave/re-entry re-arms restore.
- `poll` (lib.rs:306-326): scope change bumps previous generation, resets drag, prunes stale pending picks; hydrate → spelling → `take_scroll_restore` (`tx.scroll_to_instant_f64`) → picked → `drain_scroll`.
- `drain_scroll` (lib.rs:159-204): scope-active guard, finite/`>=0`, `saved == offset` => no write, write only `persists && phase.is_ready()`. Must not treat the scroller mount offset 0 as a user change while restore is pending, and must not lose an early scroll observed during `Booted` (promote to `BootedDirty` or carry saved into Ready, write once after Ready).
- `hydrate_scope` Ready branch (lib.rs:103-126) re-reads stored doc and overwrites `scroll.saved`; keep cold-start seeded doc write-free when no user change occurred.
- View observer (view.rs:131-169): `on_scroll_offset` records finite non-negative `observed` and writes per-scope `(scope, offset)` into `scroll_sink`; keep single sink, no polling, no extra writes.

### G3 — Dialog focus capture/restore and overlays (`actions.rs`, `dialog.rs`, `state.rs`, adapter)

**Analogs:** `actions.rs:396-511`; `dialog.rs:16-176`; `apps/desktop/src/workspace/registry.rs:414-453`; `apps/desktop/src/kernel.rs:204-216`; `crates/opencode-kernel/src/overlay/dispatcher.rs:614-629`; `apps/desktop/src/shell/input/escape.rs:24-31`

Current path: `open_rename_dialog` / `open_remove_dialog` capture `tx.focused()` inside a popup pick callback (actions.rs:411,433), and `cancel_dialog` calls `host.on_overlay_closed` (actions.rs:443-463) whose adapter implementation discards `OverlayEvent::Close` effects (kernel.rs:213-215). Escape works because escape.rs:24-31 applies `dispatcher.apply_effects` (dispatcher.rs:617-629 → `tx.return_focus`). Cancel/Save/outside/confirm/stale closes do not restore focus.

Patterns to copy:
- Pass explicit `return_focus` key from `view.rs` (row header / more button trigger) through open helpers and store in `DialogState` (state.rs:96-113), not `tx.focused()` in popup callback.
- Restore on every close path (cancel, Save, outside click, Escape, remove confirm, stale server close). Options already in repo: adapter close helper that applies `OverlayEffect` focus restoration with `tx` (same as dispatcher.rs:617-629), or Rune focus-return on dialog root (`focus_return(...)` usage in `shell/navigation/list.rs:522,548`).
- Overlay registration pattern (adapter `workspace/registry.rs:421-453`): `OverlayRegistration::new(id).with_is_open(...).with_render(ACTION_DIALOG, ...).with_dismiss(|s,_tx| cancel_dialog(s))`; Remove `.above(RENAME_OVERLAY_ID)`.
- Dialog visual pattern (dialog.rs:54-97,129-175): `DialogSize::Normal` + `Fit::Content`, `sized_modal`, `fill(p.layer1)`, `.elevate(p.overlay)`, `.clip_soft(0.0)`, `TITLE`, `BODY`, `danger_surface`, Cancel Ghost default `autofocus()`.
- After Remove confirm, fallback focus to next visible workspace row → add-folder row → empty Add button; stale-server/mode-off closes must not focus old-scope keys.

### G4 — Menu ownership, scope/mode cleanup, pending picks (`actions.rs`, `state.rs`, `lib.rs`, adapter)

**Analogs:** `actions.rs:309-343,513-551`; `lib.rs:258-333`; `apps/desktop/src/kernel.rs:731-735`; `crates/opencode-ui/src/popup/state.rs:360-368,397-427`; `crates/opencode-ui/src/popup/mod.rs:308-343`; `crates/opencode-ui/src/popup/menu.rs:429-432`

Tagged-menu dismissal pattern (kernel.rs:731-735):
```rust
if let Some(id) = s.popup.tag_str().and_then(|tag| tag.strip_prefix(crate::permission::MENU_TAG))
    && s.dock_face_str() != Some(id)
{
    crate::popup::dismiss(s, tx);
}
```
Apply to Registry: tag the workspace menu (e.g. prefix + scope) in `open_workspace_menu`; track Registry menu ownership/open state in feature `State`; clear on pick and dismissed (`None`) callback. On server switch / mode disable / stale poll, dismiss only when the open popup is Registry-owned (`tag_str()`/`Popup::open_at(key)`), then prune old-scope `pending_picks`. Keep existing `is_current` guard (actions.rs:252-256) as defense. `Popup::is_open`/`tag_str`/`open_at` are at popup/mod.rs:308-343; `dismiss` at popup/state.rs:361-363. Host adapter already forwards `crate::popup::open` (workspace/registry.rs:347-357); any dismiss/focus helper stays a thin adapter hook, runtime state in `StateSlots` (`WORKSPACE_REGISTRY`, workspace/registry.rs:25).

### G5 — Working status ring hidden from a11y (`view.rs`)

**Analog:** `view.rs:551-557,592-613`; `crates/opencode-ui/src/style.rs:674-690`

Current `status_mark` hides Failed/Approval/Input/Unread with `.a11y_hidden()`, but Working returns `activity_ring_sized`/`activity_ring_static` without hiding. `activity_ring_static` builds `role("progressbar")` (style.rs:678-681); row label already carries `rune.registry.sessionStatus` (view.rs:516-523). Mark the status slot container (view.rs:551-557) or each mark `.a11y_hidden()` including the ring; keep `sessionStatus` label and `reduced_motion()` switch.

### G6 — Path fallback title single-line normalization (`view.rs`)

**Analogs:** `view.rs:340-342`; `crates/opencode-ui/src/style.rs:787-798`; `path.rs:101-130`

Bug: `single_line_title(title, &fallback_title)` returns fallback unchanged when raw title is blank (style.rs:789-798), so `default_title` basename containing `\n`/`\t` can render multi-line. Normalize fallback through `single_line_title` at the display boundary before passing to row/menu/dialog, e.g. normalize `default_title(directory)` then use as fallback. Do not change `default_title` model/path semantics. Menu title and rename/remove dialog title use the same normalized display title passed from the row (`view.rs:340-354`).

### G7 — Inline quick-new/more guards and drag-press swallow (`view.rs`, `actions.rs`)

**Analogs:** `view.rs:377-383,427-473,542-547,738-744`; `actions.rs:252-256`

Row/header/open-tab/session presses call `take_drag_press`; quick-new (view.rs:441-444) and more (461-471) do not, and capture scope/generation without checking `is_current`. Add small guarded helpers (or `is_current` + `take_drag_press` at callbacks) that verify registry enabled/active scope/generation before `open_draft_in` or `open_workspace_menu`, and swallow same-row post-drop press. Keep row button press ownership so inline actions never fold/drag; use `tx.instant()`. Keep additions compact: `view.rs` is 744/800 lines; if needed put helpers in a small feature-local submodule or `actions.rs`.

## Shared Patterns

### Write gate & hydration
**Source:** `actions.rs:181-227` (`apply_change`), `actions.rs:90-137` (`register_in`), `lib.rs:54-157` (`hydrate_scope`), `host.rs:122-132` (`storage_key`)
Apply to all mutations: changed && Ready && persists; Booted → BootedDirty without write; one operation batch at most one write; `ensure_scope_exists` never fabricates a default over pending storage; `reject_until_hydrated` uses `toast_say` (actions.rs:174-179).

### Explicit state machines
**Source:** `state.rs:11-40` (`Phase`), `state.rs:96-113` (`DialogState`), `state.rs:126-265` (`DragState`/`drag_step`), `lib.rs:292-333` (`poll`)
Apply to new menu/restore state: enum variants carry only valid data, transitions return effects; avoid bool-flag combinations.

### Scope/generation isolation
**Source:** `actions.rs:252-256`, `lib.rs:306-319`, `lib.rs:206-234`
Apply to callbacks, dialog confirm, menu pick, drag/reorder, scroll sink, spelling sync: check `is_current` (enabled + active scope + generation); stale callbacks dropped; no write to new scope.

### i18n, theme, focus, a11y
**Sources:** `features/.../view.rs:8,10-16`, `dialog.rs:3-10`, `crates/opencode-i18n/locales/rune/en.json:895-919`, `zh.json:620-644`, `opencode-ui/src/style.rs:787-798`, `opencode-ui/src/dialog.rs:72-90`
Apply to all UI: `opencode_i18n::t!` existing keys only (`rune.registry.*`, `common.cancel`, `common.save`, `rune.session.untitled`, `command.session.new`); no hardcoded Chinese/hex; semantic `Pal`/`kit` tokens; `FocusExt::focus_inset`, `truncate_fade`, `Direction::Auto`, `mirror_in_rtl`; `a11y_hidden` on decorative status; DialogSize presets; reduce-motion paths.

### Popup/menu lifecycle
**Source:** `kernel.rs:731-735`, `shell/menus/popup/mod.rs:46-52`, `crates/opencode-ui/src/popup/state.rs:397-427`
Apply to workspace menu: tag menu, dismiss own menu on scope/mode change, clear state on pick/dismiss; popup close already handles focus restore for trigger paths.

### Sidebar mount/region
**Source:** `shell/view/sidebar.rs:280-292,414-415,483-493`; `workspace/registry.rs:69-107`
Apply to Registry sidebar: keep official sidebar chrome and region stamp, gutter in stamp (registry.rs:93), only list content replaced (`NavSurface::Registry => crate::registry::view(s, p)`), no new App fields.

## No Analog Found

| File/Work | Role | Data Flow | Reason |
|-----------|------|-----------|--------|
| Early real-host persistence gate (native SQLite exit/restart, Web localStorage reload, distinct non-local scope) | verification/evidence | manual operated | No automated harness; no tests allowed under `packages/desktop`; record separate real-host observations or pending/blocked (G9) |

Partial analog: Registry-owned popup dismissal/tag tracking has no direct feature-crate precedent; use the adapter-side `kernel.rs:731-735` tag/dismiss pattern.

## Constraints

- **No tests** under `packages/desktop`; verify via build/check/guardrails/web + `Workspaces/Registry` Story/fixture (model/Story evidence only) and separate real-host manual observations.
- **File size:** hard <=800 lines for `apps/desktop`, `features/`, hand-written workspace crates; `view.rs` is 744 lines, so keep additions small or add a feature-local small module. No unsafe; `#![forbid(unsafe_code)]`.
- **No new dependencies / no new App fields:** runtime state in `StateSlots` (`WORKSPACE_REGISTRY`); feature owns rules, adapter only projects host state/forwards actions.
- **Guardrails:** `scripts/guardrails.ps1` (no tests, line caps, dialog-size, i18n tables-check, no private paths, cursor-allow). New copy only if unavoidable: add same-batch `en` + `zh` keys and pass `tables-check`; do not replace official existing failure keys.
- **Do not rewrite** baseline crate or disturb Phase 1/2 semantics; preserve locked ADR remove no-op and D-01..D-05; do not edit generated client or unrelated official shell/navigation code.
- **Write rule:** changed && Ready && persists; no-op/unchanged zero writes; one operation batch at most one write; collapse deletes own `expanded` key (never persist false); removal clears own key only.

## Metadata

**Analog search scope:** `packages/desktop/features/workspace-registry/src`, `packages/desktop/apps/desktop/src/{workspace,shell,kernel.rs}`, `packages/desktop/crates/opencode-ui/src/{popup,style,dialog,scroller}`, `packages/desktop/crates/opencode-kernel/src/overlay`, `packages/desktop/crates/opencode-i18n/locales/rune`
**Files scanned:** 10 feature files + 6 adapter/shell files + UI/kernel primitives + en/zh locales
**Pattern extraction date:** 2026-12-27

## PATTERN MAPPING COMPLETE
