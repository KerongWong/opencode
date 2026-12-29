---
phase: 02-custom-sidebar-layout-mode-navigation-surface
fixed_at: 2026-12-27T07:16:00Z
review_path: .planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-REVIEW.md
iteration: 1
findings_in_scope: 5
fixed: 5
skipped: 0
status: all_fixed
---

# Phase 02: Code Review Fix Report

**Fixed at:** 2026-12-27T07:16:00Z
**Source review:** `.planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-REVIEW.md`
**Iteration:** 1

**Summary:**
- Findings in scope: 5 (`CR-01`, `WR-01`, `WR-02`, `WR-03`, `WR-04`)
- Fixed: 5
- Skipped: 0

## Fixed Issues

### CR-01: Phase 2 commit range was not self-contained and clean HEAD could not compile

**Files modified:** 25 modified tracked files under `packages/desktop` plus the 8 untracked `packages/desktop/features/workspace-registry` crate files (`Cargo.toml`, `src/{actions,dialog,host,lib,project,state,time}.rs`); no `.planning` deletions or unrelated docs were included.
**Commit:** `80b3a0f6975c4b1aacfa15ea106f56db48e425ab`
**Applied fix:** Created a single prerequisite commit `chore(workspace-registry): commit existing desktop baseline` containing the required baseline manifests, workspace-registry crate files, navigation/layout shell wiring, settings/i18n additions, and stories. Verified HEAD from a clean temporary worktree: `cargo check -p opencode-feature-workspace-registry --offline` and `cargo check -p opencode-desktop --offline` both passed (pre-existing warnings only); the temporary worktree was removed afterwards.

### WR-01: Selecting Custom sidebar from another window or narrow window did not expand the sidebar

**Files modified:** `packages/desktop/apps/desktop/src/workspace/windows/settings_sync.rs`, `packages/desktop/apps/desktop/src/shell/nav/layout_state.rs`
**Commit:** `4e1c3e0ce2685cd75375c14c3172273d063ead0e`
**Applied fix:** `apply_settings_diff` now opens the sidebar after `sync_tab_layout` on a `prev.mode != Registry && next.mode == Registry` transition, so synced main/session windows expand the sidebar when Settings is changed in another window. `open_sidebar` now handles narrow windows by persisting `sidebar_open = true` when the target layout has a sidebar but it is hidden by narrow mode, so widening back to the standard layout shows the Registry list. Non-narrow behavior still delegates to `toggle_sidebar` and preserves layout-switch animation flags.

### WR-02: `registry-scroll` contract key was overwritten by `Scroller::prepare_viewport`

**Files modified:** `packages/desktop/features/workspace-registry/src/view.rs`
**Commit:** `e288a53be7e6ab2204569edf78609fc005ac2177`
**Applied fix:** Removed the misleading viewport `.key("registry-scroll")` and wrapped the scroller in an outer `col().key("registry-scroll").w_full().grow(1.0).min_h(0.0)` container. The inner scroller continues to own `scroll_key(&scope)` for actual scrolling, restoring `registry-scroll > ... > registry-list-content` in the rendered tree.

### WR-03: Registry rows and open-tab strip rendered raw titles without single-line normalization

**Files modified:** `packages/desktop/features/workspace-registry/src/view.rs`
**Commit:** `fc0eb0dbf29f8997dcf31c069d37985708f20280`
**Applied fix:** Replaced blank-only checks with `opencode_ui::style::single_line_title` for:
- open-tab rows (`command.session.new` for drafts, `rune.session.untitled` for saved sessions),
- workspace rows (`default_title(directory)` fallback),
- session rows (`rune.session.untitled` fallback).
Normalized titles are used for visible text, accessible labels, menu titles, and secondary-press context data.

### WR-04: Registry dialogs could survive leaving Registry mode and confirmed mutations could still write storage

**Files modified:** `packages/desktop/features/workspace-registry/src/lib.rs`, `packages/desktop/features/workspace-registry/src/actions.rs`, `packages/desktop/features/workspace-registry/src/dialog.rs`, `packages/desktop/features/workspace-registry/src/state.rs`, `packages/desktop/apps/desktop/src/workspace/registry.rs`, `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`
**Commit:** `fc150aea79376c210babe476319e08f4b64dcc7d`
**Applied fix:** Added an explicit `mode_enabled` transition state. When Registry mode turns off, `poll` closes an open rename/remove dialog through `cancel_dialog` (clearing uncommitted input and notifying overlay closure), resets drag state, clears pending folder picks and the picked queue, and discards the pending scroll sink. While disabled, subsequent polls return `false` without touching scope tracking/generation (also covering IN-01). Overlay registration and render views now guard on `registry_mode(s)` / `registry_enabled()`. Mutation gates in `apply_change`, `register_in`, `set_scroll_top`, `add_folder`, and `is_current` now refuse to read/write when Registry mode is off, including rename/remove confirmation paths. The `Workspaces/Registry` story resets into `NavMode::Registry` so its model actions remain valid under the new gate.

## Verification

**Environment:** All main checks ran in the repository main checkout at `packages/desktop` with the working tree matching HEAD `fc150aea79`. Clean-tree checks ran in a temporary detached worktree outside the repo (shared Cargo target dir) and the worktree was removed afterward.

- **Baseline clean HEAD (`80b3a0f697`), clean temp worktree:** `cargo check -p opencode-feature-workspace-registry --offline` passed; `cargo check -p opencode-desktop --offline` passed (pre-existing warnings only). No untracked files remain under `packages/desktop`.
- **Final clean HEAD (`fc150aea79`), clean temp worktree:** `cargo check -p opencode-feature-workspace-registry --offline` passed (9.34s); `cargo check -p opencode-desktop --offline` passed (1m 01s, pre-existing warnings only).
- **Final HEAD / main checkout:** `cargo check -p opencode-feature-workspace-registry --offline` passed; `cargo check -p opencode-desktop --all-targets --offline` passed (pre-existing warnings only).
- **Clippy:** `cargo clippy --no-deps -p opencode-feature-workspace-registry --all-targets --offline -- -D warnings` passed. `cargo clippy --no-deps -p opencode-desktop --all-targets --offline` reported only pre-existing diagnostics; the touched `workspace/registry.rs` lines and the other touched files added no new warnings (the only hit in `workspace/registry.rs` was the pre-existing baseline line 122 `borrow_deref_ref`).
- **Guardrails:** `pwsh scripts/guardrails.ps1` passed 14/14 checks (evidence above; file-size 0 errors, arch-check ok, tables-check ok).
- **Web check:** `pwsh scripts/web.ps1 -Check` passed (wasm32 `opencode-web` check finished; `web clock: 2083 files in 60 crates, no std::time::Instant or SystemTime::now`).
- **Story / fixture observation:** Per `packages/desktop/AGENTS.md` no automated tests were added. The `Workspaces/Registry` story compiles and its reset enters `NavMode::Registry` so the story's model actions exercise the gated feature. A-1 strip title normalization, scroll-key container shape, and mode-off dialog/write cleanup were verified by code audit. No interactive GUI run was performed in this non-interactive session; live cross-window sync, narrow-to-wide sidebar restore, and Registry dialog close-on-mode-switch observation remain for the verification/UAT step.

## Notes

- `IN-01` is addressed as part of WR-04: disabled polls return `false` once already disabled rather than updating `last_scope`/generation or reporting `changed = true`.
- `IN-02` and `IN-03` were not changed; they remain documented in `02-REVIEW.md` for follow-up.

---

_Fixed: 2026-12-27T07:16:00Z_
_Fixer: the agent (gsd-code-fixer)_
_Iteration: 1_
