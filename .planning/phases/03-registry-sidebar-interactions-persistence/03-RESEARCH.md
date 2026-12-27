<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### Existing baseline & scope
- Retain existing uncommitted/baseline implementation (now tracked) and audit/fix Phase 3 gaps only; do not rewrite crate or disturb Phase 1/2 semantics beyond required fixes. Preserve locked ADR no-op removal and D-01..D-05 decisions.

#### Workspace rows & actions (UI-02/04/07/08, ACT-01..06)
- Rows render folder icon, `dir="auto"` single-line truncated title, trailing low-emphasis quick-new-session and more-actions buttons (localized tooltip/aria-label, hover/focus emphasis, touch always visible, no width jump), current open/selected highlight, and menu via pointer/contextmenu/Shift+F10; row action clicks never fold or start drag. Expand/collapse is uniquely driven by Registry `expanded` (`aria-expanded`, chevron, content); rows default collapsed; add/restore auto-expands and persists.
- Add local folder uses existing native/remote folder picker; cancel no-op; completion only normalizes and registers/restores without calling official project registration or creating server sessions; duplicate visible directory reuses without write; removed directory restores original title/order/createdAt and clears removedAt.
- Rename dialog prefills and selects title, disables save on trim-empty, unchanged writes nothing, Enter submits/Escape cancels with no side effects, duplicate titles allowed, only local `title` changes; remove confirmation explains sidebar-only removal with default focus Cancel, danger styling, Escape/cancel no-op, confirm follows locked REG-07 removal; overlays use official Rune overlay layer, focus capture/restore, cleanup on close/server switch; quick new session calls official `open_draft_in(server, directory)` without creating a server session or mutating Registry/layout.
- All interactions keyboard operable with visible focus, semantic roles/names, color never sole carrier, semantic theme tokens, light/dark/high-contrast, reduced motion, RTL/LTR (`dir="auto"` title/content, LTR path semantics). Failures show non-blocking Toast feedback without half-updated UI; malformed inputs never panic.

#### Persistence & scope isolation (REG-03/09/11, PLUGIN P1 gate)
- Per server scope use `opencode.global.dat`: local key `workspace-registry.v1`, non-local `<scope>\0workspace-registry.v1` (Web `localStorage` key `opencode.global.dat:<key>`); explicit hydration state `Waiting → Booted → BootedDirty → Ready`; writes only when changed && Ready && persists; no-op/unchanged never writes; one operation batch at most one write; scope switch rebuilds each scope's doc and discards old-scope/generation callbacks.
- Drag reorder writes `order` only for currently visible rows in final order; removed/unlisted records unchanged; inline actions do not start drag. Scroll writes coalesce per animation frame (≤1 write/frame) and restore only when current scrollTop == 0; no write when unchanged. Expand writes `true`; collapse deletes that directory's key (never persists false); removal clears own key; add/restore auto-expands; waterline not persisted. Fix `set_scroll_top`/`sync_scroll` divergence so scroll writes occur only on real changed values while preserving coalescing.
- Early real-host persistence gate: isolated `RUNE_DIRS_ROOT` native SQLite full exit/restart, served Web localStorage reload, real local + distinct non-local server scope isolation, cold-start existing doc not overwritten, no-change operations cause no storage write; record observations separately as real-host evidence and never upgrade Story/build evidence.

#### i18n/theme/design & validation
- New copy added to `crates/opencode-i18n/locales/rune/{en,zh}.json` (en base + zh), no hardcoded Chinese/colors; dialogs use `DialogSize` preset and official button order/danger styling; follow official sidebar visual design language (VIS-01/02/04).
- No automated tests under `packages/desktop`; verify via build/check/guardrails/web + Story/fixture + real-host manual observation where environment permits; record blocked/unobserved real-host items explicitly.

### Decided autonomously
- [Baseline] Q: "How to treat existing working-tree implementation?" → Selected: "Retain and audit/fix Phase 3 gaps only" — reversible: localized audit/patch of existing code.
- [Baseline] Q: "Use existing row/menu/dialog primitives?" → Selected: "Reuse existing official Rune overlay primitives, DialogSize, semantic tokens, and existing i18n keys" — reversible: localized UI wiring.
- [Persistence] Q: "How to gate writes?" → Selected: "Existing StoragePort + per-scope hydration gate + changed && Ready && persists" — reversible: internal write coordination.
- [Scroll] Q: "How to handle rAF scroll writes?" → Selected: "Coalesce per animation frame; restore only when current scrollTop == 0; fix set_scroll_top/sync_scroll ordering before change gate" — reversible: internal scroll state flow.
- [Evidence] Q: "How to split verification?" → Selected: "Separate model/Story, build/check, and real-host evidence; record real-host items as pending if not executable" — reversible: verification discipline.

### The Agent's Discretion
No separate `the agent's Discretion` section appears in `03-CONTEXT.md`; within the locked decisions and approved `03-UI-SPEC.md`, localized implementation ordering and small presentation/equivalent implementation details remain planning discretion.

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope. Existing deferred items (D2–D5 and orphan expanded-key cleanup) remain deferred; session projection/status/time belongs to Phase 4, retained-scope acceptance/HIST to Phase 5.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| REG-03 | Per-scope storage keys (`opencode.global.dat`; local `workspace-registry.v1`, non-local `<scope>\0workspace-registry.v1`; Web `opencode.global.dat:<key>`), hydration gate, no-op/no-change zero writes, scope switching isolation | Key rule verified in `host.rs:122-132` + `key.rs:67-107`; hydration gate in `lib.rs:54-157`; write gate in `actions.rs:181-227`; gaps G1/G2/G4/G8 |
| REG-05 | Visible rows only from current scope `removedAt == null`, sorted by `order` with stable tie-breaker; icon/title/actions/highlight; menu; empty state | `model.rs:185-203`, `view.rs:45-174,358-474`; mostly present; polish gaps G5/G6/G7 |
| REG-06 | Add via existing native/remote picker; cancel no-op; normalize; no official project registration or session creation; append `order=max+1`; default title roots; duplicate reuse; removed restore original | `actions.rs:231-250,309-343`, `model.rs:220-267`, `path.rs:99-130`, `view.rs:172-235`; present; stale-pick/menu cleanup G4; platform risk G9 |
| REG-09 | Drag reorder writes `order = index` only for visible final order; removed/unlisted unchanged; inline actions do not drag; scroll coalesced ≤1/frame, restore only at scrollTop 0, no unchanged writes; expanded true / collapse delete key; add/restore auto-expand; waterline memory only | `model.rs:311-396`, `state.rs:126-265`, `view.rs:677-736`, `lib.rs:159-204`; scroll fixes G1/G2/G8; drag guard G7 |
| REG-11 | No half-updated UI; one operation batch at most one write; stale scope operations never write new scope; malformed input never panics | `actions.rs:181-227,231-250`, `model.rs` tolerant/sanitized, `lib.rs:289-333`; gaps G2/G3/G4/G7/G8 |
| UI-02 | Workspace row visuals/actions/a11y: folder icon, `dir=auto` single-line truncated local title, quick-new and more buttons with tooltip/label/focus, touch-visible, no width jump, active/expanded highlight, row menu via pointer/right-click/Shift+F10, row actions never fold/drag | `view.rs:358-474,592-613`, `03-UI-SPEC.md` row contract; Shift+F10 via Rune `on_secondary_press` verified; gaps G5/G6/G7 |
| UI-04 | Expand/collapse uniquely driven by Registry `expanded` for `aria-expanded`, chevron rotation and content visibility; default collapsed; no ghost session rows | `view.rs:81-126,362,409-413`, `model.rs:209-211`, `state.rs` / `model.rs:387-396`; code-audited present |
| UI-07 | Workspace menu pointer click/right-click/Shift+F10, Rename + danger Remove; row action clicks do not fold/drag; overlays/dialogs official Rune layer, outside/Escape close, focus capture/restore, cleanup on close/server switch | `actions.rs:396-551`, `dialog.rs:16-176`, `workspace/registry.rs:414-462`; gaps G3/G4 |
| UI-08 | Accessible names/descriptions; color not sole carrier; status icons hidden from redundant reading; empty/unavailable states; dialogs labeled | `view.rs:358-613`, i18n keys `en.json:895-919`, `zh.json:620-644`; gap G5 |
| ACT-01 | Rename dialog prefills/selects title; trim-empty disables Save; unchanged no write; Enter submits; Escape/cancel no-op; immediate UI update; duplicate titles allowed; only local title | `actions.rs:358-369,396-420,465-494`, `dialog.rs:16-98`, `model.rs:292-307`; present; focus gap G3, long-title edge G6 |
| ACT-02 | Rename never calls official project update or modifies directory/files/git/session title; official project name/icon unchanged; persists | `model.rs:292-307`, adapter is projection-only; verified no project writes in Registry actions |
| ACT-03 | Remove confirmation explains sidebar-only removal, Cancel default focus, danger styling, Escape/cancel no data change, confirm hides row and follows locked REG-07 | `dialog.rs:100-176`, `actions.rs:422-441,496-511`, `model.rs:269-290`; present; focus fallback gap G3 |
| ACT-04 | Removed directory sessions remain reachable via official search/Inbox/deep links; re-add restores title/order/createdAt without duplicate | `model.rs:220-290`, `actions.rs:231-250`; model/ADR verified; official host untouched |
| ACT-05 | Quick new-session calls official `open_draft_in(server, directory)`, no server session/Registry/layout mutation; keyboard/touch; no fold/drag; failures non-blocking | `view.rs:427-446`, `projects.rs:307-337`; present; stale guard/drag swallow G7 |
| ACT-06 | Rapid repeat/server switch/sidebar close/window blur produce no stale writes or wrong-scope operations; failures Toast and retryable state | scope/generation checks in `actions.rs`, `lib.rs:292-333`; gaps G2/G3/G4/G7/G8 |
| X-02 | Full keyboard operation and visible focus; semantic roles/names; reduced motion; color never sole info | `view.rs:652-675`, `dialog.rs`, `FocusExt`/tokens; gaps G3/G5 |
| X-03 | Semantic theme tokens only; light/dark/high-contrast; RTL/LTR `dir=auto` titles, path LTR semantics, mirrored chevrons | `view.rs` tokens/`dir(Auto)`/`mirror_in_rtl`; long-title fallback gap G6; visual matrix pending |
| X-05 | Non-blocking Toast on failures; tolerant decode/storage errors; never silently delete records; no panic on malformed paths/titles/scroll; no half-updated UI | `model.rs:88-158`, `actions.rs:174-179`, `dialog.rs`; scroll/picker gaps G1/G2/G3/G4/G8 |
| VIS-01 | Official Rune sidebar/settings visual language, spacing, 14/16pt icons, radii, dividers, semantic tokens; no reskin | `03-UI-SPEC.md` tokens/geometry; `view.rs`/`dialog.rs` use official primitives; live theme observation pending |
| VIS-02 | Clear workspace/session hierarchy; low-emphasis actions strengthen on hover/focus without layout jump; concise empty/unavailable states | `view.rs:358-579`; gap G5/G6; measure/observe live |
| VIS-04 | Official `DialogSize` presets, button order, danger styling; consistent drag/fold/hover feedback; reduced motion; no truncation/occlusion/baseline misalignment; theme matrix | `dialog.rs` uses `Normal`+`Fit::Content`; `03-UI-SPEC.md`; real visual matrix pending |
| REQ-workspace-per-directory | Same repo in different local directories appears as separate rows keyed by normalized directory | `path.rs`, `model.rs:185-218`; Story path-boundary coverage; present |
| REQ-workspace-rename | Sidebar local rename without modifying project directory contents | `model.rs:292-307`, rename dialog; present; focus gap G3 |
| REQ-workspace-remove | Sidebar remove only; session records/content unaffected; re-add restores | `model.rs:269-290`, remove confirm; present; focus gap G3 |
| REQ-new-session-button | Each workspace row has quick new-conversation button | `view.rs:427-446`, `projects.rs:307-337`; present; G7 stale/drag guard |
</phase_requirements>

# Phase 3: Registry Sidebar Interactions & Persistence - Research

**Researched:** 2026-12-27
**Domain:** OpenCode Rune desktop (Rust) — Registry sidebar lifecycle, per-server-scope persistence, dialogs/menu/drag/scroll, early real-host persistence gate
**Confidence:** MEDIUM-HIGH for code-audited gaps and build/Story CLI feasibility; real-host native/Web UI observations were **not** performed in this research session.

## Summary

The tracked baseline already contains nearly all Phase 3 mechanics: the isolated feature crate has the Registry model, path normalization, tolerant decoding, locked remove no-op semantics, per-scope `Waiting → Booted → BootedDirty → Ready` hydration gate, row/session/open-tab view, drag/dialog/scroll state machines, and the host adapter. i18n keys `rune.registry.*` exist in both `en` and `zh`; dialogs already use `DialogSize::Normal`, `Fit::Content`, official overlay layers, danger styling, and non-blocking Toast feedback. `Workspaces/Registry` is registered and confirmed by a headless `--list-stories` probe this session (no scratch files created). Per the locked decision, the phase should **audit and locally patch gaps**, not rewrite the crate.

The audit found concrete correctness gaps that matter to Phase 3 acceptance:

1. **G1 (High) — `set_scroll_top` change detection is broken by pre-writing `scroll.saved`.** `actions.rs::set_scroll_top` updates `scroll.saved` before `apply_change`; `apply_change` then calls `sync_scroll()`, which copies the already-updated saved value into the doc, so `doc.set_scroll_top(value)` reports unchanged even for a real change. This is the known Phase 1 divergence, now in Phase 3 scope.
2. **G2 (High) — Scroll restore state leaks across scope switches/mode re-entry.** `note_rendered` arms restore but never resets per-scope `observed`; `take_scroll_restore` cancels restore when `observed > 0`; `clear_disabled_state` does not clear `last_rendered`. Returning to a previously scrolled scope (A→B→A) or leaving/re-entering Custom sidebar can cancel restore and potentially let a mount at 0 overwrite saved `scrollTop` with 0.
3. **G3 (High) — Dialog focus restore is incomplete/fragile.** Escape restores focus through `shell/input/escape.rs` overlay effects, but Cancel/Save/outside-click/confirm/stale-server closes call `cancel_dialog` → `AppOverlays::on_overlay_closed`, which discards `step_overlay(Close)` effects. Additionally, `return_focus` is captured with `tx.focused()` inside a popup pick callback, which can be a transient menu item key rather than the row/menu trigger. Removed-row focus fallback is absent.
4. **G4 (Medium/High) — Registry menu state is never cleaned up on server switch or leaving Registry mode.** Menus are owned by the official popup layer; the feature only checks `is_current` in the pick callback, so a stale menu can remain visible while its selection becomes a no-op. Pending picks also survive scope switches until their callbacks arrive or mode turns off.
5. **G5 (Medium) — Working status mark is not hidden from accessibility.** Other status icons use `a11y_hidden()`, but `activity_ring_sized`/`activity_ring_static` do not, and Rune's busy glyph exposes progressbar/loading semantics; the row accessible name already carries status, so this can duplicate announcements.
6. **G6 (Medium) — IN-04 remains open.** Path-derived fallback title is not passed through `single_line_title`, so a POSIX directory basename containing newline/tab can render multi-line in a 28pt row/menu/dialog context.
7. **G7 (Medium) — Inline action hardening.** Quick-new/more button callbacks capture scope/generation at render but do not guard with `is_current`; a stale click could open a draft/menu after server switch. They also do not call `take_drag_press` to swallow a post-drop press like row/session/tab presses do. Drag exclusion for child buttons should be verified live.
8. **G8 (Medium) — Scroll observed while `Booted` is lost on `Ready`.** `hydrate_scope` re-reads storage and overwrites `scroll.saved` at the Ready transition; `drain_scroll` does not mark `BootedDirty` for scroll-only changes, so an early scroll while storage is still booting is silently discarded.
9. **G9 (High for gate feasibility, not code bug) — Evidence/tooling constraints.** Native debug binary, `sqlite3`, Chrome/Edge, and `opencode serve` are present; the Web served gate is blocked by missing `wasm32-unknown-unknown` target and `wasm-bindgen` CLI, and on this Windows dev host the Web adapter's `HostPlatform::current()` falls back to Linux on wasm32, which can reject Windows server paths. The untracked design doc contains an “Implementation Evidence” section claiming prior native real-host observations, while `.planning` Phase 1/2 records still mark real-host verification pending; treat those claims as historical/unverified, not current-round evidence.

**Primary recommendation:** Plan four localized workstreams: (a) persistence/scroll correctness (G1/G2/G8), (b) overlay/menu/focus lifecycle (G3/G4), (c) row/a11y/long-text/quick-action hardening (G5/G6/G7) with watch on the 800-line limit (`view.rs` is already 744 lines), and (d) evidence pass with separate model/Story, build/check, and real-host records; record Web/attended real-host items as pending or blocked unless the toolchain and attended host are available.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| Registry document, path identity, tolerant decode, remove/rename/order/expanded/scroll mutation rules | Isolated feature crate `opencode-feature-workspace-registry` (`model.rs`, `path.rs`, `actions.rs`) | Desktop adapter (`apps/desktop/src/workspace/registry.rs`) | All Registry domain rules live in the feature crate; adapter only projects host state and forwards official actions. |
| Per-scope hydration `Waiting → Booted → BootedDirty → Ready`, write gate, generation invalidation | Feature crate `lib.rs` / `state.rs` + host `StateSlots` | Existing desktop storage service (`workspace/lifecycle/storage.rs`) and `opencode-storage` | Feature owns phase/scope state and write decisions; storage backend owns readiness, write-behind coalescing, flush and media. |
| Registry row/dialog/drag/scroll view construction | Feature crate `view.rs` / `dialog.rs` | Official `opencode-ui` primitives (`Pal`, `FocusExt`, widgets, `scroller`, popup/Toast) | Only list content is replaced; official chrome and raw UI primitives stay untouched. |
| Sidebar list mount, region stamp, overlay layer registration, feature setup/poll scheduling | Desktop shell (`shell/view/sidebar.rs`, `kernel.rs`, `workspace/registry.rs`) | Feature crate view and adapter trait | App-level shell owns mounting, region caching, overlay stack and schedule registration; feature supplies small helpers. |
| Official active scope/server/platform/clock/readiness, folder picker, `open_draft_in`, open-session/focus-tab, open-tab snapshot, status projection, popup/toast | Desktop adapter implementing object-safe `WorkspaceRegistryHost` | `opencode-kit::servers`, `opencode-feature-projects`, `shell/navigation` read-only projection | Adapter is projection/wiring only; no Registry business rules; no App fields added (runtime state in `StateSlots`). |
| Storage key namespace and flush semantics | `opencode.global.dat` via `StoragePort`/host storage; native `state(name,key)` row or Web `localStorage` `<name>:<key>` | Native SQLite writer / Web write-behind + `pagehide`/`visibilitychange` | Existing storage owns persistence; Registry must only call host read/write under gate and use correct per-scope key. |
| i18n, theme tokens, dialog sizing, icons | `opencode-i18n` locales; `opencode-ui` palette/style/dialog; `rune-theme-opencode` icons | Settings/nav surface registration | Reuse existing keys/tokens/presets; no hardcoded Chinese/hex; no new dependencies. |
| Evidence and verification | Model/Story/fixture (`Workspaces/Registry` + headless Story CLI), build/check scripts, real-host attended observation | `packages/desktop/scripts` and real host storage | Three classes kept separate; Story/build cannot substitute for native SQLite/Web reload/scope-isolation records. |

## Standard Stack

### Core

| Library / crate | Version | Purpose | Why Standard |
|-----------------|---------|---------|--------------|
| `opencode-feature-workspace-registry` | path crate `0.0.1` | Registry model, state machines, view, dialogs, actions, host trait | Isolated Phase 1/2 feature crate; `#![forbid(unsafe_code)]`; only existing workspace layer crates. `[VERIFIED: packages/desktop/features/workspace-registry/Cargo.toml:1-17]` lists `opencode-i18n`, `opencode-kernel`, `opencode-kit`, `opencode-ui`, `rune.workspace`, `rune-kit.workspace`, `rune-theme-opencode.workspace`, `serde_json.workspace`. |
| `rune` / `rune-kit` / `rune-theme-opencode` | workspace git rev `591bc516d500b169855c176a50eab40f38c11dec` | UI runtime, widgets, icons | Pinned in `packages/desktop/Cargo.toml:131-153`; must not change. |
| `opencode-ui` | workspace path | `Pal`/`kit`, `FocusExt`, widgets, `DialogSize`, `scroller`, popup/Toast | Design-system foundation; Registry UI must use these tokens/primitives rather than a parallel widget set. |
| `opencode-kit::servers` | workspace path | `ServerScope`, `SCOPE_SEPARATOR` | Authoritative per-server scope identity (`key.rs:67-107`). |
| `opencode-storage` | workspace path | Native SQLite + Web localStorage state backend, boot packet, write-behind/flush | Existing persistence infrastructure; `state` table and Web `<name>:<key>` mapping verified. |

### Supporting

| Library / crate | Version | Purpose | When to Use |
|-----------------|---------|---------|-------------|
| `opencode-i18n` locales | existing | `rune.registry.*` copy in `en`/`zh` | All new/used UI copy; existing keys already present; no new keys needed unless implementation adds text. |
| `opencode-feature-projects` remote picker + `open_draft_in` | existing | Native/remote folder picker and official draft creation | Already wired through adapter; do not reimplement picker/draft mechanics. |
| `opencode-kernel` overlay/state/scheduler | existing | `StateSlots`, overlay stack, scheduled poll, `AppOverlays` | Runtime state and frame poll live here; no new `struct App` fields. |
| `Workspaces/Registry` Story + headless CLI | existing | Model/Story evidence for registry variants/triggers | `--list-stories` confirmed; use `--playground ... --variant ... --settle --tree <tmp>` like Phase 1 evidence; never use as real-host proof. |

**Installation:** No new packages or manifest changes. All dependencies are existing workspace/path crates; `packages/desktop` skips automated tests by policy.

### Package Legitimacy Audit

No external packages are added or upgraded in Phase 3; the feature crate depends only on existing workspace/path crates. Package Legitimacy Gate is **not triggered**.

| Package | Registry | Verdict | Disposition |
|---------|----------|---------|-------------|
| — | — | N/A | No new packages; if any new third-party crate is proposed, reject it (PLUGIN-08 / Cargo constraints). |

## Codebase Baseline (Observed This Session)

- Working tree source under `packages/desktop` matches tracked baseline (`git status --short` shows only `.planning`/doc artifacts, no `packages/desktop` source modifications). Baseline commits include `80b3a0f697` (`chore(workspace-registry): commit existing desktop baseline`) and the Phase 2 fixed commits.
- Feature crate sizes are below the 800-line guardrail, but `view.rs` is **744 lines**, leaving only ~56 lines of headroom before adding any helper code. `[VERIFIED: shell `Get-ChildItem ... Length` + line-count; view.rs read at lines 1-744]`
- `Workspaces/Registry` is present in the Story list: headless probe `packages/desktop/target/debug/opencode-desktop.exe --list-stories` output included `"path": "Workspaces/Registry", "group": "Workspaces"`; no scratch files were created by the probe. `[VERIFIED: shell probe]`
- Native debug binary exists at `packages/desktop/target/debug/opencode-desktop.exe` (built 2026-12-27); `opencode --version` reports `2.6.7` with `opencode serve`; `sqlite3.exe` is on PATH; Chrome and Edge exist in standard install locations. `[VERIFIED: shell probe]`
- `rustup target list --installed` returned only `x86_64-pc-windows-msvc`; `wasm-bindgen` was not found on PATH; `packages/desktop/target/web` has no built bundle. `[VERIFIED: shell probe]`

## Concrete Findings, Gaps & Audit

### G1 — High: `set_scroll_top` pre-writes `scroll.saved`, defeating change detection

**Files:** `packages/desktop/features/workspace-registry/src/actions.rs:39-52`

`[VERIFIED: packages/desktop/features/workspace-registry/src/actions.rs:39-52]` quote:

```rust
pub fn set_scroll_top(host: &mut dyn WorkspaceRegistryHost, value: f64) -> bool {
    if !host.registry_enabled() {
        return false;
    }
    let scope = host.active_scope();
    if let Some(scope_state) = host.registry().scopes.get(&scope) {
        scope_state.scroll.saved.set(if value.is_finite() && value > 0.0 { value } else { 0.0 });
    }
    let changed = apply_change(host, &scope, |doc, _| doc.set_scroll_top(value));
    if changed && let Some(scope_state) = host.registry().scopes.get(&scope) {
        let saved = scope_state.phase.document().map_or(0.0, WorkspaceRegistry::scroll_top);
        scope_state.scroll.saved.set(saved);
    }
    changed
}
```

`apply_change` calls `scope_state.sync_scroll()` before running the mutation (`actions.rs:196-204`), and `sync_scroll` copies `scroll.saved` into the doc (`state.rs:89-93`). Because the function pre-writes `saved`, `doc.set_scroll_top(value)` sees the value already present and returns `false` for genuine changes. Story trigger `s` (“Advance the saved scroll position”) therefore reports `changed: false` and storage is not written; this is the known Phase 1 carryover.

**Recommended approach:** Do not modify `saved` before `apply_change`. Let `apply_change` sync the old saved value into the doc, run `doc.set_scroll_top(value)` (which sanitizes finite/non-negative), and only after `changed` update `scroll.saved` from the resulting doc value. This preserves coalesced scroll writes and no-op detection. Verify Story trigger `s` returns `true`/increments JSON and a same-value call returns `false` with unchanged storage.

### G2 — High: Scroll restore state leaks across scope switches/mode leave-reentry

**Files:** `state.rs:42-54,339-374`; `lib.rs:258-287`; `view.rs:131-156`

`[VERIFIED: packages/desktop/features/workspace-registry/src/state.rs:339-374]` relevant quote:

```rust
pub(crate) fn note_rendered(&self, scope: &ServerScope) {
    let changed = self
        .last_rendered
        .borrow_mut()
        .replace(scope.clone())
        .as_ref()
        != Some(scope);
    if let Some(state) = self.scopes.get(scope) {
        if changed {
            state.scroll.restore_pending.set(true);
            state.scroll.restore_issued.set(false);
        }
        state.scroll.restore_armed.set(true);
    }
}

pub(crate) fn take_scroll_restore(&self, scope: &ServerScope) -> Option<f64> {
    let state = self.scopes.get(scope)?;
    let scroll = &state.scroll;
    if !scroll.restore_armed.get() || !scroll.restore_pending.get() || scroll.restore_issued.get() {
        return None;
    }
    if scroll.observed.get() > 0.0 {
        scroll.restore_pending.set(false);
        return None;
    }
    ...
}
```

`observed` is only initialized to `0.0` in `ScopeState::new` (`state.rs:76-82`) and is set by the scroll observer (`view.rs:145-153`); it is never reset when a scope is re-mounted. `clear_disabled_state` (`lib.rs:261-287`) clears dialog, drag, pending picks, picked queue and scroll sink but does not clear `last_rendered` or the restore flags. Consequences:

- Switching A (scrolled to e.g. 400) → B → A: A's `observed` remains > 0. On re-render `note_rendered` arms restore, but `take_scroll_restore` immediately cancels it because `observed > 0`; the newly mounted scroller is at 0 and does not get the saved offset.
- Worse, when the mount supplies offset 0, `drain_scroll` (`lib.rs:159-204`) has `restore_pending == false`, sees `saved (400) != offset (0)`, sets `saved = 0` and, if `Ready && persists`, writes `scrollTop: 0`, clobbering the persisted value.
- Leaving Registry mode and re-entering the same scope: `last_rendered` still equals the scope, so `note_rendered` treats it as unchanged and never re-arms restore; the remounted scroller starts at 0.

**Recommended approach:** Make scroll restore explicitly mount-scoped: when a scope becomes the rendered scope (including re-entry after leaving Registry mode), reset `observed = 0.0` and `restore_issued = false` before arming `restore_pending`; clear `last_rendered` in `clear_disabled_state`; ensure `drain_scroll` never persists 0 while restore is pending/armed solely because the new scroller mounted at 0; check the real current viewport offset (rather than stale `observed`) before restoring. Do not overwrite saved scroll on scope switch.

### G3 — High: Dialog focus capture/restore is incomplete and uses a potentially transient target

**Files:** `actions.rs:396-441,443-494,496-511`; `dialog.rs:16-176`; `kernel.rs:204-216`; `shell/input/escape.rs:24-31`

`[VERIFIED: packages/desktop/features/workspace-registry/src/actions.rs:443-463]` quote:

```rust
pub fn cancel_dialog(host: &mut dyn WorkspaceRegistryHost) {
    let was_rename = matches!(&host.registry().dialog, DialogState::Rename { .. });
    let was_remove = matches!(&host.registry().dialog, DialogState::Remove { .. });
    if !was_rename && !was_remove {
        return;
    }
    {
        let state = host.registry_mut();
        if let DialogState::Rename { editor, .. } = &mut state.dialog {
            editor.focused = false;
        }

        state.dialog = DialogState::Closed;
    }
    if was_rename {
        host.on_overlay_closed(RENAME_OVERLAY_ID);
    }
    if was_remove {
        host.on_overlay_closed(REMOVE_OVERLAY_ID);
    }
}
```

`[VERIFIED: packages/desktop/apps/desktop/src/kernel.rs:204-216]` quote:

```rust
impl AppOverlays for App {
    fn on_overlay_opened(&mut self, id: &'static str, return_focus: Option<String>) {
        let mut entry = OverlayEntry::new(id, OverlayKind::Dialog);
        if let Some(focus) = return_focus {
            entry = entry.with_return_focus(focus);
        }
        let _ = self.kernel.step_overlay(OverlayEvent::Push(entry));
    }

    fn on_overlay_closed(&mut self, id: &'static str) {
        let _ = self.kernel.step_overlay(OverlayEvent::Close(id));
    }
}
```

`step_overlay(Close)` returns `OverlayEffect::Dismissed { restore_focus }`; official Escape handling applies effects (`shell/input/escape.rs:24-31`), but `cancel_dialog`/`on_overlay_closed` discards them. Therefore:

- Escape works because `escape.key` steps overlay, calls `dispatcher.apply_effects` (restores focus), then dispatches `with_dismiss` → `cancel_dialog`.
- Cancel button (`dialog.rs:35-41`), Save unchanged/empty path, outside click (`modal_tx` `dialog.rs:62-65`), Remove confirm, and stale-server close call `cancel_dialog` directly and do **not** restore focus.
- `open_rename_dialog` / `open_remove_dialog` capture `let return_focus = tx.focused().map(str::to_owned);` (`actions.rs:411,433`) inside a popup menu pick callback. Popup close runs `begin_close` → pick callback → `end_close` (`opencode-ui/src/popup/state.rs:394-427`), so `tx.focused()` may be a transient menu item key rather than the row/header/menu button trigger. Storing that key in the overlay stack makes restoration unreliable even on Escape.

**Additional focus gaps:** After confirming Remove, the target row/menu button disappears; there is no fallback focus to the next visible workspace row, add-folder row, or empty-state Add button. After stale-server close, restoring an old-scope focus key would violate “do not leave focus on removed/hidden node”; a safe landing or explicit blur/fallback is needed.

**Recommended approach:** Pass an explicit `return_focus` target from the workspace row into `open_workspace_menu` and dialog open state (menu more-button key for button-triggered paths, row header key for row/context/Shift+F10 paths), store it in `DialogState`, and restore it on every close path (cancel, Save, outside click, Escape, server switch). Either use Rune's `.focus_return(trigger)` on the dialog root or extend the host adapter with a close-overlay helper that applies `OverlayEffect` focus restoration with `tx`; for Remove confirm, choose and focus a valid fallback (next visible row → add-folder row → empty Add button) instead of the removed row's key. For server switch/mode-off stale closes, avoid targeting old-scope keys. Verify Escape does not produce conflicting/duplicate focus targets.

### G4 — Medium/High: Registry menu is not cleaned up on scope switch or mode leave; pending picks linger

**Files:** `actions.rs:309-343,513-551`; `lib.rs:236-287,292-333`; `state.rs:267-297`; `workspace/registry.rs:347-357`

`open_workspace_menu` checks `is_current` in the pick callback (`actions.rs:540-549`), so a stale pick cannot mutate the new scope. But there is no menu state in `State` and no call that dismisses the official popup on server switch or when leaving Registry mode. `poll` only closes stale **dialogs** (`close_stale_dialog`, `lib.rs:236-256`) and `clear_disabled_state` does not touch popup menus. Official popup remains open over the changed view until the user dismisses it; menu state requirement says cleanup on server switch/leaving mode.

`pending_picks` entries for a previous scope also remain in the vector until the picker returns (then dropped by active-scope/generation check) or mode turns off; switching scopes should prune them alongside drag/menu state. `picked` queue is cleared on disable but not necessarily old-scope entries queued while disabled; drain ignores pending tokens.

**Recommended approach:** Track Registry menu ownership in feature state (scope + generation + open state), clear it in the pick callback for both picked and dismissed (`None`) outcomes, and on scope change/mode disable ask the host to dismiss the Registry context menu (host adapter can call existing `popup::dismiss` only when Registry owns the open menu). Prune `pending_picks` for non-active scopes during scope switch. Keep the existing `is_current` guard as defense in depth.

### G5 — Medium: Working status mark and status slot are not hidden from accessibility

**Files:** `view.rs:477-613`; `style.rs:674-690`

`[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:592-613]` quote:

```rust
fn status_mark<H: WorkspaceRegistryHost>(s: &H, p: &Pal, status: RegistryStatus) -> Option<El> {
    match status {
        RegistryStatus::Idle => None,
        RegistryStatus::Failed => Some(icon(&ic::CIRCLE_X, 14.0).color(p.danger).a11y_hidden()),
        RegistryStatus::Approval => Some(
            icon(&ic::CIRCLE_EXCLAMATION, 14.0)
                .color(p.warning)
                .a11y_hidden(),
        ),
        RegistryStatus::Input => Some(icon(&ic::HELP, 14.0).color(p.warning).a11y_hidden()),
        RegistryStatus::Working => Some(if s.reduced_motion() {
            activity_ring_static(p, 14.0)
        } else {
            activity_ring_sized(p, 14.0)
        }),
        RegistryStatus::Unread => Some(
            icon(&ic::CHECK_SMALL, 14.0)
                .color(p.success)
                .a11y_hidden(),
        ),
    }
}
```

`activity_ring_sized` builds a `rune_kit::Spinner` (`style.rs:674-676`), and `activity_ring_static` builds `el().role("progressbar").label(...)` (`style.rs:678-681`), neither hidden. The session row already sets its accessible label to `rune.registry.sessionStatus` (`view.rs:515-528`) so status text is carried by the row; nested progressbar/loading announcements are duplicate/noisy and violate the UI-SPEC rule that status icons are `a11y_hidden` with row name/description carrying status.

**Recommended approach:** Mark the status slot container (`.a11y_hidden()` at `view.rs:551-557`) or wrap every mark in `a11y_hidden()` including working ring; keep the row label `sessionStatus`.

### G6 — Medium: IN-04 path-derived fallback title is not single-line normalized

**Files:** `view.rs:340-342`; `opencode-ui/src/style.rs:787-798`

`[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:340-342]` quote:

```rust
let fallback_title = default_title(directory);
let title_text = single_line_title(title, &fallback_title).into_owned();
```

`single_line_title` (`opencode-ui/src/style.rs:787-798`) returns `fallback` unchanged when the raw title is blank/whitespace. A POSIX directory basename can contain `\n`/`\t`, so `default_title` fallback can put a newline into a 28pt single-line row label/menu title/dialog context. Also `open_workspace_menu`/`open_rename_dialog` carry the display title captured from the row; normalizing the fallback at the view boundary closes this edge.

**Recommended approach:** Normalize the fallback itself (e.g. `let fallback = single_line_title(&default_title(directory), ""); let title_text = single_line_title(title, fallback.as_ref()).into_owned();`) and verify row, menu title and rename/remove dialog text use the normalized display title. Do not alter `default_title` model semantics unless separately required by path tests.

### G7 — Medium: Quick-new/more actions lack stale-scope guard and drop-press swallow

**Files:** `view.rs:318-474` (quick-new `427-446`, more `447-473`, signature/captured scope/generation `318-357`)

`[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:441-445]` quote:

```rust
.on_press(move |s: &mut H, tx: &mut Tx| {
    tx.instant();
    s.open_draft_in(&draft_server, &draft_directory, tx);
})
```

`[VERIFIED: packages/desktop/features/workspace-registry/src/view.rs:461-470]` quote:

```rust
.on_press(move |s: &mut H, tx: &mut Tx| {
    open_workspace_menu(
        s,
        &menu_scope,
        menu_generation,
        &menu_directory,
        &menu_title,
        rune::PopupAnchor::Key(menu_anchor.clone()),
        tx,
    );
})
```

The row receives `scope` and `generation` (`view.rs:320-323`), but quick-new/more handlers do not check `is_current` before navigating/opening a menu; late events after server switch can call `open_draft_in` on the captured old server (official `open_draft_in` may switch server) or open a stale menu. Row/button clicks generally use Rune child press ownership so inline actions should not fold; however `take_drag_press` is only called in workspace header (`view.rs:377-383`), open-tab row (`287-292`), and session row (`542-547`), not in quick-new/more buttons, so a post-drop press on a child button is not swallowed.

**Recommended approach:** Add a small guarded helper (e.g. `open_quick_draft_for(host, scope, generation, server, directory, tx)` / `open_menu_for(...)`) that checks `is_current` and registry mode before calling host; call `take_drag_press` with the row key in inline button presses to swallow same-row presses after a drop. Verify with live/Story interaction that pressing quick-new/more does not fold or start drag.

### G8 — Medium: Scroll observed while `Booted` is discarded on Ready

**Files:** `lib.rs:54-157,159-204`; `state.rs:42-54`; `actions.rs:118-135,181-227`

`[VERIFIED: packages/desktop/features/workspace-registry/src/lib.rs:103-125]` Ready path excerpt:

```rust
0 | 1 => {
    let raw = host.storage_read_json(STORAGE_NAMESPACE, &key);
    let doc = raw
        .as_ref()
        .map(|value| WorkspaceRegistry::from_json_for(value, host.host_platform()))
        .unwrap_or_default();
    ...
    let saved = doc.scroll_top();
    scope_state.phase = Phase::Ready(doc);
    scope_state.scroll.saved.set(saved);
    ...
}
```

`[VERIFIED: packages/desktop/features/workspace-registry/src/lib.rs:188-203]` excerpt:

```rust
if scroll.saved.get() == offset {
    return;
}
scroll.saved.set(offset);
if persists && scope_state.phase.is_ready() {
    scope_state
        .phase
        .document()
        .map(|doc| (storage_key(&scope), doc.with_scroll_top(offset).to_json()))
} else {
    None
}
```

`drain_scroll` updates `scroll.saved` while `Booted` (storage not ready) but does not promote to `BootedDirty`; when storage becomes ready, the phase `0 | 1` branch re-reads storage and overwrites `scroll.saved` with the persisted value, losing the early user scroll. P1 says early valid changes must be kept in memory and written once after Ready (BootedDirty promotion). Also `drain_scroll` writes `doc.with_scroll_top(offset).to_json()` without updating the live `Phase::Ready` doc's `scroll_top`; this works only because the next `apply_change` calls `sync_scroll`, a fragile invariant.

**Recommended approach:** When a scroll offset actually changes while phase is `Booted` and `persists()`, promote to `BootedDirty` while preserving the synced doc so hydration writes it once at Ready (without writing before ready); or preserve the in-memory saved offset in the Ready transition and write once only if it differs from storage. Update the live doc's scroll value consistently (or document/enforce saved-as-authority) so later operations include the latest offset. Keep no-change/no-write behavior; do not overwrite a seeded doc unless a real change occurred.

### G9 — High (gate feasibility): Evidence conflict and environment blockers

**Files/docs:** `docs/designs/workspace-registry-v2-staged-implementation.md:1004-1036` (untracked design doc); `.planning/phases/02-.../02-VERIFICATION.md:245-259`; Phase 1 verification in git HEAD; environment probes above.

- The untracked design doc contains an **“Implementation Evidence (Retained Scope)”** section dated 2026-12-26 claiming prior native real-host observations (seeded cold start, default-off, fold persistence, rename/remove, quick draft, 30-row scroll). It explicitly lists Web localStorage reload, distinct non-local server scope switching, native/remote picker interaction, HIST and full visual matrix as **not verified**.
- Those claimed observations are not recorded in the Phase 1/2 verification/evidence artifacts; Phase 1 verification marks real-host items pending and Phase 2 verification says real-host persistence remains Phase 3/5. Per evidence-class discipline, **do not treat the design-doc section as current-round real-host evidence**; use it only as scenario reference and re-observe (or record pending/blocked).
- **Web served gate is currently blocked in this environment:** `rustup target list --installed` shows only `x86_64-pc-windows-msvc`; `wasm-bindgen` CLI absent; no `target/web` build. `pwsh scripts/web.ps1 -Check`/served Web would require installing `wasm32-unknown-unknown` and matching `wasm-bindgen-cli` (network/toolchain step), then a manual browser run. Chrome/Edge are present but not sufficient alone.
- **Cross-platform normalization risk for Web on Windows:** `path.rs:22-39` says `HostPlatform::current()` fallback is compile target, with a wasm32 browser build falling back to `Linux`; adapter comment `workspace/registry.rs:28-31` repeats that no active-server platform source exists. On a Windows server, Web server-side folder paths may be Windows-style (`C:/...`) and be rejected by `registrable` under Linux rules. This can block Web picker registration/restore in the real-host gate even after toolchain is installed. Needs an explicit decision (provide platform source/minimal adapter fix, use a POSIX server for Web gate, or record the Web gate blocked/pending).
- **Native gate:** `target/debug/opencode-desktop.exe` exists, `sqlite3`/`opencode serve`/Chrome/Edge exist; actual native window interaction, complete exit, and SQLite inspection are attended-manual tasks (no test harness / no automated tests). Evidence must record neutral scratch paths, SQLite `state` rows (`name`, `hex(key)`, `value`, `updated_at`), and observation values separately. Note storage native SQL only updates a row when `value != excluded.value` (`opencode-storage/src/native/sql.rs:228`), so a same-value write is invisible in `updated_at`; real-host no-change checks must be paired with code-audit/write-gate evidence rather than claiming call-level proof.

## A-1 / Interaction Baseline Pass Checklist

- [x] Row source only visible records in current scope, sorted by order + tie-breaker (`model.rs:185-203`; code audit).
- [x] Row geometry/icon/title/single-line/quick-new/more/hover/focus/active highlight present (`view.rs:358-474`); fix G5/G6/G7.
- [x] Expand/collapse unique `expanded` driver + `aria-expanded` + chevron + content visibility (`view.rs:81-126,410-413`; code audit).
- [x] Menu pointer/right-click/Shift+F10; Rune `on_secondary_press` handles keyboard context-menu trigger when focused and key unconsumed (`rune@591bc51 crates/rune-el/src/el/handlers/press_drag.rs:176-180`: “The Menu key and Shift+F10 call it too, while this element, one inside it, or a container naming it with `El::active_descendant` is focused and no key handler took the key”); verify live.
- [x] Rename/Remove dialog geometry/copy/default Cancel/autofocus/danger button/Escape/outside behavior present (`dialog.rs:16-176`); fix focus restore/fallback G3.
- [x] Add folder picker uses official `pick_settling`, cancel no-op, register+expand single batch, restore original record (`actions.rs:231-250,309-343`); fix stale pick/menu cleanup G4.
- [x] Drag state machine, threshold, slot offset, drop cancel, visible-only reorder, Dropped flush (`state.rs:187-265`, `view.rs:677-736`); verify inline actions and expanded-row visual behavior live.
- [x] Collapse persistence true/delete key, removal clears own key, orphan key no-op preserved (`model.rs:269-290,387-396`); code audit + Story.
- [x] Quick draft delegates official `open_draft_in` without Registry mutation (`view.rs:441-444`, `projects.rs:307-337`); fix G7 guard.
- [x] Open tabs strip A-1 preserved from Phase 2; no new strip work required beyond keeping row IDs/focus order intact.
- [x] Existing i18n keys en/zh present (`en.json:895-919` quote e.g. `"rune.registry.addFolder": "Add local folder"`, `"rune.registry.remove.description": "Remove {{title}} from the custom sidebar? The folder, sessions and data stay untouched; add the folder again to restore it."`; `zh.json:620-644` corresponding Chinese keys); no new keys required.
- [ ] Real-host native/Web/scope-isolation evidence: pending manual attended gate (G9).

## Recommended Approach

### Workstream A — Persistence & scroll correctness (G1/G2/G8)

**Files (localized patches only):** `features/workspace-registry/src/{actions.rs,state.rs,lib.rs}` (and `view.rs` scroll observer/mount cleanup if needed).

1. Remove the `scroll.saved.set(...)` pre-write from `set_scroll_top`; rely on `apply_change` + post-change save update. Keep sanitize rules (`finite && >0`, else 0) and no-op detection.
2. Make scroll restore remount-safe: reset per-scope `observed`/`restore_issued` when arming a render mount; clear `last_rendered` (and restore flags as appropriate) in `clear_disabled_state`; make `drain_scroll` not treat the initial scroller mount at 0 as a user change while restore is pending; restore only when the current viewport offset is still 0. Preserve `restore_issued` one-shot and instant `scroll_to_instant_f64` behavior.
3. Fix Booted-scroll retention: either promote to `BootedDirty` on a real scroll change while `Booted && persists` (writing only after Ready) or carry the in-memory saved offset across the Ready re-read and write once if changed. Keep seeded-doc cold start write-free when no user change occurred.
4. Keep `drain_scroll` coalescing: one sink drain per poll/frame (`≤1 write/frame`), scope-active check, no write on equal value. Consider updating the live Ready doc's scroll value after write or documenting saved-as-authority to avoid future divergence.
5. On scope change, prune old-scope `pending_picks`; on mode disable, clear all interaction artifacts (already dialog/drag/picks/picked/scroll sink) plus `last_rendered`/menu state.

### Workstream B — Overlay, dialog, menu & focus lifecycle (G3/G4)

**Files:** `features/workspace-registry/src/{actions.rs,dialog.rs,state.rs,view.rs,lib.rs}`; `apps/desktop/src/workspace/registry.rs` (host adapter only if a focus/dismiss helper is needed); avoid official shell/kernel semantic changes.

1. Store an explicit `return_focus` target in DialogState when opening from a workspace row/menu; pass the menu trigger/row header key from `view.rs` instead of relying on `tx.focused()` inside the popup pick callback. Use Rune `.focus_return(...)` on the unmounting dialog root and/or a host adapter close-overlay helper that applies `step_overlay(Close)` effects with `tx`.
2. Restore focus on Cancel, Save (including unchanged), outside click, Escape (no double-conflict), and Remove confirm; on Remove confirm pick a valid fallback target (next visible workspace row → add-folder row → empty Add button) rather than the removed row's key. On server switch/mode-off close, do not focus stale old-scope keys.
3. Track Registry menu ownership; dismiss it on server switch and mode disable, and clear menu state on pick/dismiss (`None`). Keep `is_current` guards.
4. Verify with live/Story interactions: no focus left on unmounted nodes; dialog input focused/selected on open; Remove Cancel focused; Escape closes top overlay only.

### Workstream C — Row/a11y/long-text/quick-action hardening (G5/G6/G7)

**Files:** `features/workspace-registry/src/view.rs` (currently 744/800 lines — keep additions compact; if needed add a small feature-local submodule rather than exceeding 800), maybe `actions.rs` for guarded helpers.

1. Mark status slot/marks `a11y_hidden()` including working ring; keep `sessionStatus` row label.
2. Normalize the fallback title through `single_line_title` at the view boundary; consider normalizing `default_title` output where used for display only (do not change path/model semantics).
3. Guard quick-new and more callbacks with scope/generation/mode check; call `take_drag_press` in inline button presses; verify inline actions never fold/drag (Rune child press ownership + live check).
4. Do not add new UI/story keys or styles; continue using existing `opencode-ui` tokens/DialogSize/i18n.

### Workstream D — Evidence & early real-host persistence gate (G9)

**Evidence classes (never upgraded across classes):**

- **Model/Story evidence:** Headless `--list-stories` (already confirmed), headless Story variants/trees (`--fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant ... --settle --tree <tmp>` per Phase 1 evidence) and `--script` key taps for Story triggers; record as model/fixture only, `persists() == false`.
- **Build/check evidence:** `cargo check/build -p opencode-desktop`, `cargo clippy --no-deps --all-targets -p opencode-feature-workspace-registry -- -D warnings`, desktop clippy, `pwsh scripts/web.ps1 -Check` (blocked until wasm32 target installed), `pwsh scripts/guardrails.ps1` (14 checks including arch-check, file-size, tables-check, dialog-size, private strings). Re-run at phase gates; no automated tests created.
- **Real-host evidence (manual/attended):**
  - Native: isolated `RUNE_DIRS_ROOT` scratch root outside the user profile with neutral directories (e.g. `D:\rune-verify\scratch`, `folder-a`, `folder-b`, plus N neutral scroll dirs); launch native debug app (e.g. `packages/desktop/target/debug/opencode-desktop.exe --live` or `cargo run -p opencode-desktop -- --live`), perform add/duplicate/rename/remove/restore/reorder/collapse/scroll, normal complete quit, inspect `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` `state` rows with `SELECT name, hex(key), key, value, updated_at FROM state WHERE name='opencode.global.dat';`; restart and compare UI/JSON; verify seeded cold-start doc unchanged when no user operation, expanded key behavior, no-change operations after write-behind settle, and no zero-clobber.
  - Web: once `wasm32-unknown-unknown` + matching `wasm-bindgen-cli` are available, `pwsh scripts/web.ps1` and manual Chrome/Edge; seed/read `localStorage` keys `opencode.global.dat:workspace-registry.v1` (local) and `opencode.global.dat:<scope>\u0000workspace-registry.v1` (non-local); wait ~2s write-behind or trigger `pagehide`/`visibilitychange` flush; reload/reopen and compare; verify `scrollTop > 0` persisted/restored and no-change values byte-identical. If blocked, record exact blocker and mark pending (do not claim pass).
  - Non-local scope: use real local sidecar (scope `"local"`) plus a distinct non-local server key (e.g. `opencode serve --port <port>` connected by URL; never two local/sidecar endpoints), check both native `state` rows / Web localStorage keys separately, rows/titles/order/scroll independent, switch back restores each; record relative/redacted values only.
  - Record paths relative to `RUNE_DIRS_ROOT` or redacted, never personal profile paths/usernames/hostnames/session IDs/credentials. Update/append observations in phase verification/evidence artifact, not in source.

## Architecture Patterns

### Pattern: Feature-owned domain logic, adapter projection only

`WorkspaceRegistryHost` (`features/workspace-registry/src/host.rs:78-120`) is object-safe and exposes `registry()/registry_mut()`, active scope/server, clock/persists/enabled, storage read/write/readiness, folder picker, `open_draft_in`/`open_session`/`focus_open_tab`/`open_tabs_snapshot`, session projection/stamp, context menu, Toast/overlays. `App` implements it in `apps/desktop/src/workspace/registry.rs:186-358`; `RegistryFeature` registers `WORKSPACE_REGISTRY` slot, overlays, setup and `INGEST_HYDRATE` poll (`registry.rs:414-462`). Keep all new rules in the feature; adapter only adds thin host capability if needed.

### Pattern: Per-scope explicit hydration and write gate

`Phase` (`state.rs:11-20`) is `Waiting | Booted | BootedDirty | Ready`; `hydrate_scope` (`lib.rs:54-157`) reads boot/live storage and transitions without writing on cold start; `apply_change` (`actions.rs:181-227`) computes `changed` before checking `Ready`, promotes `Booted → BootedDirty` (no write yet), and writes only `changed && Ready && persists`. `[VERIFIED: packages/desktop/features/workspace-registry/src/state.rs:11-20]` quote:

```rust
pub(crate) enum Phase {
    Waiting,
    /// Hydrated from the boot packet; storage is not ready yet and writes are still suppressed.
    Booted(WorkspaceRegistry),
    /// Changed by the user while booted; the change is kept and written once after storage is
    /// ready without clobbering the live edit.
    BootedDirty(WorkspaceRegistry),
    /// Reconciled with fully ready storage; per-scope writes are allowed when `persists()`.
    Ready(WorkspaceRegistry),
}
```

Use `apply_change`/`register_in` batches for every mutation; do not add side-channel `storage_write_json` calls.

### Pattern: Explicit operation batch (add/restore + auto-expand)

`[VERIFIED: packages/desktop/features/workspace-registry/src/actions.rs:231-250]` quote:

```rust
fn add_folder_in(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    directory: &str,
) -> bool {
    let now = host.now_ms();
    apply_change(host, scope, |doc, platform| {
        let result = doc.register(directory, platform, now);
        if !result.changed {
            return false;
        }
        let key = result
            .entry
            .as_ref()
            .map(|entry| directory_key(&entry.directory, platform))
            .unwrap_or_else(|| directory_key(directory, platform));
        doc.set_expanded(&key, true);
        true
    })
}
```

Keep this single-batch shape when touching picker/restore logic; one operation batch = one write.

### Pattern: Storage key isolation

`[VERIFIED: packages/desktop/features/workspace-registry/src/host.rs:122-132]` quote:

```rust
pub fn storage_key(scope: &ServerScope) -> String {
    if scope.as_str() == ServerScope::LOCAL {
        return "workspace-registry.v1".to_owned();
    }
    let mut key = String::with_capacity(scope.as_str().len() + 1 + "workspace-registry.v1".len());
    key.push_str(scope.as_str());
    key.push(opencode_kit::servers::key::SCOPE_SEPARATOR);
    key.push_str("workspace-registry.v1");
    key
}
```

`SCOPE_SEPARATOR` is `'\u{0}'` (`opencode-kit/src/servers/key.rs:106-107`); Web storage maps state rows to `localStorage` `<name>:<key>` (`opencode-storage/src/web.rs:4-7`: “`localStorage` holds `state` (`<name>:<key>`, as Desktop's web `persisted()` does) ... `pagehide`/`visibilitychange` flush immediately”). Keep this key rule untouched.

### Pattern: Official overlay/dialog/popup primitives + Rune focus return

Dialogs use `DialogSize::Normal`/`Fit::Content`, `dialog_window`, `sized_modal`, `modal_tx(true, ...)`, danger surface, and Copy keys; overlays register in `ACTION_DIALOG` with `REMOVE_OVERLAY_ID.above(RENAME_OVERLAY_ID)` (`workspace/registry.rs:423-453`). Rune's documented `.focus_return(trigger)` (“Return focus to this keyed trigger (or its first focusable child) when removed” `[VERIFIED: rune@591bc51 crates/rune-el/src/el/focus.rs:655-658]`) and `on_secondary_press` keyboard trigger (`press_drag.rs:176-180`) are available; use official primitives instead of custom focus/menu layers.

### Pattern: Drag state machine + scroll sink

`drag_step` (`state.rs:187-265`) transitions `Idle → Pressed → Lifted → Dropped/Idle`, emits `Reorder` only on a non-cancelled drop with `from != to`, and `Dropped` swallows a same-row press. Scroll observation writes only the latest `(scope, offset)` to the shared sink; `poll` drains it once per frame (`lib.rs:159-204`). Preserve explicit state; fix restore/mount state rather than adding timers.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Folder selection (native + remote) | Custom file browser or path input | Host `pick_folder` → official `remote_picker::pick_settling` | Existing native/remote dialog, cancel/failure semantics, and official folder results. |
| Draft creation / session open | New draft/session state machine | Official `ProjectsHost::open_draft_in(server, directory)` / official open session flow | Must not create server sessions or alter official tabs/projects; official flow reuses/switches drafts. |
| Per-scope storage / boot hydration / flush | New file/localStorage writer, timers, or custom flush | Existing `StoragePort`/host storage + `Waiting→Booted→BootedDirty→Ready` gate + official write-behind/flush | Prevents data loss on cold start, preserves write-behind/pagehide behavior and platform portability. |
| Modal/dialog/menu/Toast/focus layer | Custom modal, popup, focus trap, or toast | `opencode_ui::{widgets::sized_modal, DialogSize, popup, toast}`, `FocusExt`, Rune overlay stack/focus_return | Official focus, Escape/outside dismissal, theme/geometry and platform behavior already audited. |
| Scroll container / rAF loop | Custom scroll view or per-scroll timer | `opencode_ui::scroller` with scroll observer + existing per-frame `poll` sink | Keeps official scrollbar/overlay/gutter and ≤1 write/frame coalescing. |
| Status/time projection | Duplicate attempt/status derivation | Adapter read-only `cached_or_collect_input` projection / feature `RegistryStatus` mapping | P2/D7; Phase 4 owns full projection/events; no cross-feature copy. |
| Title/path formatting | Custom truncation/newline cleanup | `single_line_title`, `Direction::Auto`, `truncate_fade`, existing path normalize/default_title | Consistent official visual/accessibility behavior; path identity semantics stay in model. |

## Common Pitfalls

1. **Fixing `set_scroll_top` by updating `saved` before or inside the closure.** `sync_scroll` runs before the mutation; keep ordering: sync old saved → closure changes doc → check `changed` → update saved. Test Story trigger and coalesced scroll separately.
2. **Assuming `observed == 0` on a freshly mounted scroller.** Per-scope `ScrollState.observed` survives scope switching/mode unmount; reset/arm restore on mount or stale values cancel restoration and may write 0 over saved scroll.
3. **Treating `tx.focused()` inside a popup pick callback as the dialog return target.** Menus are still inside their close transaction; capture an explicit row/menu-trigger key and restore that. Removed rows require a fallback target; server switch/mode-off must not focus stale keys.
4. **Clearing dialog only, not menu/pending picks, on scope change/mode disable.** `is_current` prevents writes but leaves stale UI/interaction artifacts and stale pending callbacks.
5. **Using `Cancel`/`Save` focus restore only via Escape.** Escape applies overlay effects; button/outside/confirm/stale-close paths bypass that; wire every close path.
6. **Status ring hidden pitfall.** Marking the container hidden is required; individual icon `a11y_hidden` does not cover `activity_ring_sized/static` (progressbar semantics).
7. **`view.rs` file-size guardrail.** It is 744 lines with hard 800 cap; add helpers compactly or in a new feature-local submodule, not by expanding existing blocks blindly.
8. **Writing on cold start/no-op.** Do not write defaults while `Waiting`; do not promote/write when `changed == false`; ensure ready transition does not re-write seeded storage without user change. Note native `state` upsert only bumps `updated_at` when value differs (`opencode-storage/src/native/sql.rs:228`), so real-host unchanged `updated_at` alone does not prove no write call; combine with code gate evidence.
9. **Booted vs BootedDirty.** Early edits while booted must be preserved and written once after Ready; scroll-only changes currently lose that protection (G8).
10. **Rune drag/child press assumption.** Inline action handlers should not fold/drag, and `Dropped` should swallow post-drop presses. Existing official row pattern suggests child press ownership; still verify quick-new/more/drag live and add `take_drag_press` guards where missing.
11. **Deferred-scope creep.** Do not implement REG-10 availability probe/unavailable state, UI-05 waterline, UI-06 auto-open, `@` short paths, or orphan `expanded` key cleanup; keep D2–D5 deferred and `expanded` only true keys.
12. **Evidence promotion.** Headless Story tree/snapshots, `--list-stories`, build/clippy/web checks cannot fill real-host native SQLite/Web localStorage/scope-isolation observations; record blockers/pending explicitly.
13. **Web/Windows platform mismatch.** `HostPlatform::current()` on wasm32 falls back to Linux; remote/local Windows server Windows paths may fail normalization on served Web. Resolve or record blocked before claiming Web gate pass.

## Code Examples

### Verified: operation batch + auto-expand (existing, keep pattern)

```rust
// Source: packages/desktop/features/workspace-registry/src/actions.rs:231-249
fn add_folder_in(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, directory: &str) -> bool {
    let now = host.now_ms();
    apply_change(host, scope, |doc, platform| {
        let result = doc.register(directory, platform, now);
        if !result.changed {
            return false;
        }
        let key = result
            .entry
            .as_ref()
            .map(|entry| directory_key(&entry.directory, platform))
            .unwrap_or_else(|| directory_key(directory, platform));
        doc.set_expanded(&key, true);
        true
    })
}
```

### Verified: locked remove no-op semantics (do not alter)

`[VERIFIED: packages/desktop/features/workspace-registry/src/model.rs:272-290]`:

```rust
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    if !registrable(directory, platform) {
        return false;
    }
    let key = directory_key(directory, platform);
    let Some(index) = self.entries.iter().position(|entry| {
        entry.removed_at.is_none() && directory_key(&entry.directory, platform) == key
    }) else {
        return false;
    };
    let removed_at = if now_ms as f64 >= 0.0 && (now_ms as f64).is_finite() {
        now_ms as f64
    } else {
        0.0
    };
    self.entries[index].removed_at = Some(removed_at);
    self.expanded.remove(&key);
    true
}
```

### Verified: dialog modal setup pattern

`[VERIFIED: packages/desktop/features/workspace-registry/src/dialog.rs:54-97]` uses `role("dialog")`/`label_static`, `radius(6.0)`, `fill(p.layer1)`, `.elevate(p.overlay)`, `.clip_soft(0.0)`, `.modal_tx(true, ...)`, `sized_modal("registry-rename-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), card)`. Remove dialog uses `role("alertdialog")`, `.described_by("registry-remove-desc")`, `.autofocus()` on Cancel, and `danger_surface(p, button(..., ButtonVariant::Danger))`.

### Official Rune behavior relied upon (not custom code)

- `on_secondary_press` handles pointer secondary click and keyboard Menu/Shift+F10 while focused/no key handler took it (`rune@591bc51 crates/rune-el/src/el/handlers/press_drag.rs:176-180`).
- `focus_return` returns focus to a keyed trigger when the element is removed (`rune@591bc51 crates/rune-el/src/el/focus.rs:655-658`).
- Popup close restores focus after pick callback, which is why dialog return target should be explicit rather than `tx.focused()` captured during pick (`opencode-ui/src/popup/state.rs:394-427`).

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Old Electron/SolidJS `workspace-sidebar-ui.v1` / synchronous drafts | Isolated Rust feature crate + `StateSlots` + `WorkspaceRegistryHost` adapter + `opencode.global.dat` per-scope key | Phase 1/2 | Registry stays upstream-isolated; no official project/session state changes. |
| Settings `newNavigation.mode` only tabs/sessions | Third `registry` mode + `NavSurface::Registry` + A-1 open tabs strip | Phase 2 | Custom list replaces only list content; default off zero reads/writes; writes gated. |
| Synchronous/local writes or ad-hoc persistence | Per-scope `Waiting→Booted→BootedDirty→Ready` hydration gate with write-behind storage and explicit Ready/persists/changed writes | Phase 1/Phase 3 | Early edits preserved; cold-start seeded docs not overwritten; native/gated boot and Web localStorage readiness handled. |
| Implicit UI state / ad-hoc drag-close-focus | Explicit `Phase`/`DragState`/`DialogState`/scroll state + official overlays/popup/focus/Toast + DialogSize | Phase 1/2 baseline; Phase 3 hardening | Auditable state transitions; remaining gaps are specific lifecycle/accessibility fixes above. |
| Automated tests under desktop | No automated tests; separate model/Story, build/check, real-host evidence classes | Project policy | Verification must be recorded as observations; real-host gate remains pending until attended run. |

**Deprecated/outdated:** Old `workspaces-list`/`workspaces/mod.rs` naming from historical baseline docs; current Registry list keys are `registry-scroll`, `registry-list-content`, `registry-open-tabs`, `registry-row-*` (`view.rs`). Do not copy old container names into current verification steps.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `return_focus` captured inside popup pick callback is/ can be a transient menu item key rather than the row trigger; explicit row/menu-trigger target is needed | G3 | If popup already restored focus before callback, explicit target remains safer; verify live focus after Cancel/outside/Escape. |
| A2 | Rune's `focus_return`/host overlay effects can restore focus for dialog close without custom focus loop; missing trigger fallback is non-panicking | G3 | If missing trigger leaves focus unset, explicit fallback target must be assigned; verify live. |
| A3 | Browser/Web served build requires `wasm32-unknown-unknown` + matching `wasm-bindgen-cli`; installing them is allowed/possible only if environment/network permits | G9 / Validation | Web real-host gate remains pending/blocked if toolchain cannot be installed. |
| A4 | On Windows served Web, `HostPlatform::current()` falling back to Linux may reject Windows-style server paths; actual server path style not observed this session | G9 / Open Questions | Web picker add/restore may fail; must test or resolve platform source before claiming Web gate. |
| A5 | Design doc "Implementation Evidence (Retained Scope)" claims are historical/unverified and not current-round real-host proof | Summary/G9 | Accepting them would violate evidence-class discipline; re-observe or record pending. |
| A6 | List scrolling needs enough visible rows (e.g. N≈20–40 neutral temp directories) to actually overflow the sidebar viewport; N not measured this session | G9 / Validation | Scroll gate may observe scrollTop 0 if list is not scrollable. |
| A7 | Existing Rune child press ownership prevents inline action clicks from starting row drag; still needs live/Story confirmation | G7 | If parent drag receives child pointer down, add explicit guard to exclude inline action controls. |

## Open Questions (RESOLVED)

1. **Q: Should `set_scroll_top` fix change detection or change scroll API?**
   - **RESOLVED:** Remove pre-write of `scroll.saved`; update saved only after `apply_change` reports `changed`; preserve sanitize/no-op and coalesced `drain_scroll` path. Keep public API shape.
2. **Q: How to handle scroll restore on scope switch/mode re-entry?**
   - **RESOLVED (design):** Make restore mount-scoped: reset `observed`/`restore_issued` when re-arming a rendered scope; clear `last_rendered` on mode leave; don't write 0 while restore pending; check current viewport at restore. Add regression observations via Story/live and real-host restart/re-entry.
3. **Q: How should dialog/menu focus restore work given overlay effects?**
   - **RESOLVED (design):** Store explicit return target from row/menu trigger; restore on all close paths using Rune `focus_return` or host close-overlay effects with `tx`; remove confirm uses next-visible-row/fallback; stale scope closes avoid old keys. Keep existing Escape path and avoid dual-focus conflict.
4. **Q: Does Phase 3 need new i18n keys, dialog presets, or tests?**
   - **RESOLVED:** No new copy keys needed (all `rune.registry.*` keys present in en/zh), no new `DialogSize`, no new deps, no automated tests; use existing primitives and evidence classes.
5. **Q: Can Web real-host persistence gate run on this machine?**
   - **RESOLVED / BLOCKED RECORD:** Do not install toolchain dependencies automatically; record Web real-host gate as blocked/pending with exact evidence (missing `wasm32-unknown-unknown` target, `wasm-bindgen-cli`, served bundle; plus Windows/WASM platform mismatch risk). Do not claim pass from `web.ps1 -Check` or Story; list pending manual item.
6. **Q: What to do with prior design-doc real-host evidence claim?**
   - **RESOLVED for planning:** Treat as historical/unverified reference only; not current `.planning` real-host evidence. Re-run native attended gate for Phase 3 and record observations separately; note Web and distinct non-local scope were listed as not verified in that document anyway.
7. **Q: When Booted scroll changes before Ready, should it write after Ready or remain memory-only?**
   - **RESOLVED:** Preserve the offset as a real user change and write once after Ready (treat as dirty) while cold-start no-change remains write-free; do not silently drop a user scroll during boot.
8. **Q: Remove confirm focus destination after the row disappears?**
   - **RESOLVED (recommendation):** Next visible workspace row header → add-folder row → empty-state Add button; if none, safe blur; never focus removed row key.

## Environment Availability

| Dependency | Required By | Available | Version / Evidence | Fallback |
|------------|-------------|-----------|--------------------|----------|
| Rust/Cargo | Build, Story binary, checks | ✓ | `cargo 1.93.1`, `rustc 1.93.1` | — |
| PowerShell 7 | Guardrails/web script | ✓ | `7.7.1` | — |
| Node.js / Bun | Guardrails, web helpers | ✓ | `node v24.21.0`, `bun 1.4.4` | — |
| Native debug binary | Native real-host gate | ✓ binary present | `packages/desktop/target/debug/opencode-desktop.exe` (built 2026-12-27) | `cargo run -p opencode-desktop --` rebuilds; attended GUI still required |
| SQLite CLI | Native `state` inspection | ✓ | `sqlite3.exe` on PATH (Android platform-tools) | Bun `bun:sqlite` / Node sqlite for queries |
| `opencode` CLI server | Distinct non-local server scope | ✓ | `opencode v2.6.7`, `opencode serve [--hostname] [--port] [--cors]` | manual attended server/scope switch |
| Chrome / Edge | Web real-host gate | ✓ installed | Chrome & Edge found in standard install dirs | manual attended browser |
| `wasm32-unknown-unknown` target | Web check/build/gate | ✗ | `rustup target list --installed` only `x86_64-pc-windows-msvc` | install target (network) or mark Web gate blocked/pending |
| `wasm-bindgen` CLI | `pwsh scripts/web.ps1` served build | ✗ | not found on PATH; version must match `Cargo.lock` wasm-bindgen | `cargo install wasm-bindgen-cli --version <lock> --locked` if permitted |
| Built `target/web` assets | Served Web host | ✗ | `target/web` empty/not present | build after toolchain; otherwise Web gate pending |
| Attended GUI interaction | Native/Web real-host gate | ✗ for automated subagent | No live UI harness under `packages/desktop`; manual human needed | record pending/blocked if no attended session |

**Missing dependencies with no fallback:**
- Attended native/Web UI interaction for real-host observations (cannot be driven by automated tests/harness by policy).
- Web served build toolchain (`wasm32` target + matching `wasm-bindgen`) if the Web persistence gate must run on this machine; otherwise Web gate is explicitly pending/blocked.

**Missing dependencies with fallback:**
- If toolchain installation is approved, browser + CLI server + sqlite3 already exist to run both native and Web gates manually; platform mismatch (A4) still needs decision.

## Validation Architecture

> `workflow.nyquist_validation` is absent from config (no `.planning/config.json` found), so validation architecture is included. Project policy explicitly forbids automated tests under `packages/desktop`; do not add test files/frameworks.

### Test Framework

| Property | Value |
|----------|-------|
| Framework | None — policy forbids automated tests under `packages/desktop` (`#[test]`, `tests/`, mocks, fixtures-as-tests) |
| Config file | None — do not create |
| Quick run command | `cargo check -p opencode-feature-workspace-registry --offline` / `cargo check -p opencode-desktop --offline`; headless Story: `packages/desktop/target/debug/opencode-desktop.exe --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant <name> --settle --tree <tmp>` |
| Full suite command | `cargo build -p opencode-desktop`; `cargo clippy --no-deps --all-targets -p opencode-feature-workspace-registry -- -D warnings`; desktop clippy; `pwsh scripts/web.ps1 -Check` (toolchain required); `pwsh scripts/guardrails.ps1`; headless Story observations; manual real-host gate |

### Phase Requirements → Verification Map

| Req ID | Behavior to verify | Evidence Type | Command / Observation | File Exists? |
|--------|--------------------|---------------|-----------------------|--------------|
| REG-03 | Per-scope keys, hydration gate, writes only changed/Ready/persists, no-op/scope isolation | Code audit + Story/Model + Real-host | Inspect `host.rs:122-132`/`lib.rs:54-157`; Story variants/key taps; native SQLite `name='opencode.global.dat'` rows `hex(key)`/`updated_at`; Web localStorage two keys | N/A (no tests) |
| REG-05 | Visible rows only current scope unremoved, order/tie-break, empty state | Code audit + Story/Model | `model.rs:185-203`; `Workspaces/Registry` Lifecycle/Path variants `--tree`; verify same repo two dirs | N/A |
| REG-06 | Picker cancel/reject/duplicate/restore/new order/title; no project registration/session | Code audit + Story/Model + Real-host | `actions.rs:231-250,309-343`; picker manual native/remote cancel/add/duplicate/restore; inspect `entries` JSON | N/A |
| REG-09 | Drag order visible-only; scroll coalesced/restore at 0; expanded true/delete; auto-expand; waterline not persisted | Code audit + Story/Model + Real-host | `model.rs:311-396`, `state.rs`, `view.rs`; Story `s/e/o/x/g`; live drag/scroll/collapse; restart/scope re-entry | N/A |
| REG-11 | No half UI; one write/op batch; stale scope no write; malformed no panic | Code audit + Story + Real-host | `apply_change`/`register_in`; malformed `--fixture` variants; rapid/menu/dialog actions; storage diff after settle | N/A |
| UI-02 | Row visuals/actions/quick-new/more/focus/highlight/menu/Shift+F10/right-click/no fold/drag | Headless Story + Live visual/a11y | `view.rs:358-474`; live pointer/keyboard/Shift+F10/right-click; inspect accessibility tree/tree output | N/A |
| UI-04 | `expanded` drives aria/chevron/content, default collapsed, no ghost rows | Story + Code audit + Live | `view.rs:81-126,362,410-413`; Story collapse/expand variants | N/A |
| UI-07 | Menu entries/order/danger; overlays Escape/outside/focus restore/cleanup on scope/mode | Code audit + Live interactive | `actions.rs:396-551`, `dialog.rs`; live Rename/Remove cancel/Escape/outside/confirm; switch server/mode | N/A |
| UI-08 | Accessible names/roles/status hidden/color not sole carrier | Code audit + accessibility tree | `view.rs`, i18n keys; Story `--tree` + live a11y inspection | N/A |
| ACT-01 | Rename prefill/select/trim-empty disabled/unchanged no write/Enter/Escape/duplicate/local | Code audit + Live + Story | `dialog.rs:16-98`, `actions.rs:465-494`; live rename flows; SQLite value before/after for unchanged | N/A |
| ACT-02 | Rename touches only local title; no official project/files/git changes | Code audit + Real-host | Model/actions audit; inspect official project UI/DB unaffected; storage only Registry doc | N/A |
| ACT-03 | Remove confirm default Cancel/danger/sidebar-only message; Escape no-op; confirm hides | Code audit + Live + Real-host | `dialog.rs:100-176`; live remove cancel/confirm; SQLite `removedAt`/expanded key | N/A |
| ACT-04 | Removed directory sessions reachable; re-add restores title/order/createdAt no duplicate | Code audit + Real-host | Official search/Inbox/deep-link check; picker re-add same dir; compare JSON | N/A |
| ACT-05 | Quick-new opens/focuses official draft, no server session/Registry/layout mutation | Code audit + Live | `view.rs:427-446`/`projects.rs:307-337`; click multiple rows, inspect Registry doc unchanged/routes/draft dir | N/A |
| ACT-06 | Rapid repeats/switch/blur no stale writes/wrong scope; non-blocking Toast retry | Code audit + Live + Real-host | Scope switch with picker/dialog/menu open; rapid actions; Toast observation; no stale storage rows | N/A |
| X-02 | Keyboard operation/visible focus/roles/names/reduced-motion | Code audit + Live + Story | Tab/Up/Down/Home/End/Enter/Space/Shift+F10; reduced-motion Story/live; focus ring observations | N/A |
| X-03 | Semantic tokens/light-dark-high-contrast/RTL/LTR | Code audit + Live visual matrix | Pal tokens in view/dialog; `dir(Auto)`, `mirror_in_rtl`; live theme/RTL check | N/A |
| X-05 | Non-blocking failures/tolerant decode/no silent delete/no panic | Story/model + Code audit | Damaged-document Story variants, malformed actions; immutable records; Toast observation | N/A |
| VIS-01/02/04 | Official visual language, hierarchy, DialogSize/button/danger, truncation/no overlap | Code audit + Live visual | `03-UI-SPEC.md`; live light/dark/high-contrast/narrow/RTL/reduced-motion; Dialog screenshots/observation | N/A |
| REQ-workspace-per-directory | Same repo different directories = two rows | Story/Model + Real-host | Path-boundary Story; two neutral dirs registration; two rows/no duplicate key | N/A |
| REQ-workspace-rename | Local rename only | Story/Model + Live | Rename key flow; official project unchanged | N/A |
| REQ-workspace-remove | Sidebar-only remove; content remains | Model/Story + Real-host | Remove/re-add; official session search/Inbox | N/A |
| REQ-new-session-button | Per-row quick new conversation | Story/Live | Click each row quick-new; official draft focused with directory | N/A |

### Sampling Rate

- **Per task/commit:** compile-check affected crate (`cargo check -p opencode-feature-workspace-registry --offline` then `cargo check -p opencode-desktop --offline`), inspect diff for official touch surface; no test files.
- **Per plan wave:** headless Story `--list-stories` / relevant variant tree observation; `pwsh scripts/guardrails.ps1`; feature clippy.
- **Phase gate:** full build/clippy (feature + desktop), web check if toolchain available, headless model/Story evidence recorded, attended real-host native/Web/scope-isolation gate observed or explicitly pending/blocked. Max feedback latency: incremental cargo check is fast; full desktop build/clippy/web check are slower and should run at wave/phase gates.

### Wave 0 Gaps

- [ ] Do **not** create automated test files/frameworks under `packages/desktop`; Wave 0 needs only existing Story/headless CLI checks and evidence records.
- [ ] Ensure `Workspaces/Registry` Story coverage stays valid after model/action patches (headless `--list-stories` + variant `--tree`; add Story trigger only if new model behavior needs fixture observation; no `#[test]`).
- [ ] Evidence record template/checklist for model/Story vs build/check vs real-host observations (neutral paths, SQL/localStorage observations, pending statuses) — create/update in planning/evidence docs, not source.
- [ ] Attended native scratch setup + SQLite queries; Web toolchain decision/install if Web gate to be run; otherwise explicit pending/blocked record.
- [ ] No framework install required; `sqlite3`/Bun/Node available for inspection; `wasm32`/`wasm-bindgen` missing.

## Security Domain

> `.planning/config.json` is absent; `security_enforcement` defaults to enabled. This phase adds no network, auth, server, or cryptographic surface; security focus is local data isolation, input validation, privacy, and stale-state safety.

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | no | No auth/credential changes; official server auth untouched. |
| V3 Session Management | no | No server session creation/state machine changes; quick draft reuses official draft flow; remove does not delete sessions. |
| V4 Access Control | yes (data isolation) | Per-`ServerScope` storage key and active-scope/generation checks prevent cross-scope writes; stale async callbacks discarded; no new privilege boundary beyond existing host adapter. |
| V5 Input Validation | yes | `registrable`/`normalize_directory` reject empty/whitespace/relative/control/device paths; title trim/empty rules; scroll finite/clamp; tolerant JSON decode keeps valid data; `single_line_title`/truncation for display. |
| V6 Cryptography | no | No crypto/secret changes; existing storage/platform handles persistence; never log credentials or personal paths. |

### Known Threat Patterns for registry sidebar stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Malformed/corrupt storage JSON causes panic or drops valid records | Tampering / Denial of Service | Tolerant decode per field (`model.rs:88-158`): drop invalid entries, invalid scroll fallback, expanded per-entry fallback; never delete registry records; Story damaged variants. |
| Path confusion/relative/Windows device/UNC aliases register incorrectly | Tampering / Elevation of Privilege | `registrable` + platform normalize (`path.rs:46-97`); reject invalid silently; source platform host-provided; documented symlink/8.3 limitations; known Web platform risk tracked. |
| Stale picker/menu/dialog callback writes into new server scope | Tampering | Scope + generation checks on callbacks and `is_current`; prune pending picks/menu/dialog on scope/mode change; no writes when Registry disabled. |
| Corrupt/control-character titles or alert dialog text spoofing | Spoofing / UI redress | `single_line_title`, `Direction::Auto`/LTR path handling, fixed dialog role/labels/descriptions, no raw HTML; focus trap/modal official overlay. |
| Unbounded pending queues/menus/caches on repeated scope switch | Denial of Service | Prune `pending_picks`/menu/dialog/drag/scroll sink on scope change/mode off; bounded session cache by stamp; no extra polling. |
| Privacy leakage of personal paths/session IDs via diagnostics/docs | Information Disclosure | Neutral fixture/scratch paths, relative `RUNE_DIRS_ROOT` paths or redacted summaries; no logs of personal paths/credentials; private-strings guardrail. |
| Unobservable disk-write failure mistaken for success/rollback | Repudiation/Integrity | P1 policy: `StoragePort::write_json` returns `()`; keep in-memory state consistent, no failure-detection promise; document limitations and test retry behavior on non-blocking feedback where applicable. |

## Sources

### Primary (HIGH confidence — read this session)

- `.planning/phases/03-registry-sidebar-interactions-persistence/03-CONTEXT.md` — locked constraints/decisions.
- `.planning/phases/03-registry-sidebar-interactions-persistence/03-UI-SPEC.md` — approved interaction/visual contract.
- `.planning/REQUIREMENTS.md`, `.planning/ROADMAP.md`, `.planning/PROJECT.md`, `.planning/STATE.md` — phase scope/requirements.
- `packages/desktop/features/workspace-registry/src/{actions.rs,lib.rs,view.rs,state.rs,model.rs,dialog.rs,host.rs,path.rs,project.rs,time.rs}` — read full relevant files this session; quotes line-tagged above.
- `packages/desktop/features/workspace-registry/Cargo.toml`.
- `packages/desktop/apps/desktop/src/workspace/registry.rs`, `.../workspace/projects.rs` (picker/open_draft_in excerpts), `.../shell/view/sidebar.rs` (grep dispatch lines), `.../kernel.rs` (AppOverlays lines), `.../shell/input/escape.rs`, `.../shell/menus/popup/mod.rs`.
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` — Story variants/triggers/evidence note.
- `packages/desktop/crates/opencode-ui/src/{style.rs,widgets.rs,dialog.rs,popup/state.rs}` — dialog/token/focus behavior excerpts.
- `packages/desktop/crates/opencode-kit/src/servers/key.rs` — `ServerScope`/`SCOPE_SEPARATOR`.
- `packages/desktop/crates/opencode-storage/src/{web.rs,native/schema.rs,native/sql.rs}` — localStorage `state` mapping and SQLite schema/upsert.
- `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json` — `rune.registry.*` keys.
- `packages/desktop/features/projects/src/remote_picker/mod.rs` — picker cancel/failure semantics excerpts.
- `packages/desktop/AGENTS.md`, `ARCHITECTURE.md` — no-tests/guardrails conventions.
- `rune@591bc51 crates/rune-el/src/el/handlers/press_drag.rs:176-180`, `crates/rune-el/src/el/focus.rs:655-658` — keyboard context menu/focus return docs from pinned Rune checkout.

### Secondary (MEDIUM confidence — docs/planning references)

- `.planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-REVIEW.md` / `02-REVIEW-DISPOSITION.md` / `02-VERIFICATION.md` — known IN-02/03/04 advisories and Phase 2 boundaries; Phase 2 verification explicitly says real-host persistence remains pending.
- Phase 1 verification (git HEAD `.planning/phases/01-registry-core-boundary-persistence-gate/01-VERIFICATION.md`) — real-host items marked pending; headless Story CLI command pattern (`--fixture ... --playground ... --variant ... --settle --tree ...`, `--script`).
- `docs/designs/workspace-registry-v2-staged-implementation.md` (untracked DRAFT) — Slice 1 contract/A-1/P1/P2; its appended “Implementation Evidence (Retained Scope)” claims are treated as historical/unverified (G9).
- `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` — behavioral baseline and §6.2 evidence classes.
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md` — locked ADR remove no-op/orphan key rule.
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md` — real-host scratch/SQL/Web localStorage observation procedure (adapt old container names).
- `TODOS.md` — D2–D5 deferred items (do not implement in Phase 3).

### Tertiary (LOW confidence / unverified in this session)

- Attended native/Web real-host observations, live pointer/keyboard/drag/focus/theme/RTL/high-contrast behavior, and actual Windows served-Web platform path behavior were not executed in this research session; see Assumptions Log and Open Questions.

## Metadata

**Confidence breakdown:**
- Standard stack/baseline: **HIGH** — manifests, feature crate, adapter, Web/Native storage mapping, Story registration, and tool availability audited/probed.
- Architecture/navigation contract: **HIGH** for code-audited dispatch/host gate/model rules; **MEDIUM** for live visual/keyboard/focus behavior not executed.
- Gaps: **HIGH** for G1/G2/G3/G4/G5/G6/G7/G8 code-level contradictions; **HIGH** for G9 environment blockers; **MEDIUM/LOW** for unobserved live focus/Web platform behavior.
- Real-host persistence evidence: **PENDING / BLOCKED** for attended native/Web/scope-isolation observations; design-doc historical claim not upgraded.

**Research date:** 2026-12-27
**Valid until:** 2027-01-26 (30 days for stable desktop code; re-check if baseline commits land or toolchain/environment changes)

## RESEARCH COMPLETE

Phase 3 研究完成：基线实现已覆盖大部分交互与持久化，需按 G1–G8 做局部修复，并按 G9 的证据纪律记录真实宿主关口（原生/Web 工具链与平台风险可能使部分项为 pending/blocked）。
