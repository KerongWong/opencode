---
phase: 03-registry-sidebar-interactions-persistence
verified: 2026-12-27T09:14:02Z
status: human_needed
score: 1/7 must-haves verified
covered_files:
  - .planning/phases/03-registry-sidebar-interactions-persistence/03-01-PLAN.md
  - .planning/phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/dialog.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/view.rs
covered_digest: "v4:sha256:db2587d7ffb7d3dac372a6e7810702465d8ec81edcfaa9ef9aab29cff815f537"
behavior_unverified: 6
overrides_applied: 0
gaps: [] # no code gaps found; required real-host validation is pending/blocked and listed under human_verification
behavior_unverified_items:
  - truth: "Per-scope persistence and scroll correctness: per-scope storage keys, writes only when changed && Ready && persists(), seeded cold-start preservation, set_scroll_top change detection, mount-scoped scroll restore, BootedDirty scroll retention, and stale scope/mode cleanup."
    test: "Run the native SQLite full-exit/restart gate with a seeded Registry document, a real scroll offset, scope switch A→B→A, Custom-sidebar leave/re-entry, and a mode switch off before ready; repeat on a served Web host with localStorage reload."
    expected: "Seeded document is unchanged before a real user change; cold start has no write; real scroll changes persist once after Ready; restore happens only at current scrollTop 0; old-scope callbacks/menu/picks/dialog/drag/scroll-sink state leave no writes."
    why_human: "No automated tests exist under packages/desktop (repository policy); Story exercises only the in-memory model and cannot exercise real hydration, viewport scrolling, host storage timing, or real scope switches."
  - truth: "Visible workspace rows and interactions: current-scope removedAt-empty rows sorted by order with stable tie-break, no Ungrouped fallback, row visuals, quick-new/more actions, menu via pointer/contextmenu/Shift+F10, action clicks not folding/dragging, Registry-driven expand/collapse."
    test: "In the running fixture/live app, observe rows, keyboard Up/Down/Home/End/Enter/Space/Shift+F10, pointer quick-new/more/right-click, drag start from row vs inline actions, expand/collapse, and width/touch behavior."
    expected: "Rows match model order and visuals; menu opens from all three entry points; inline buttons neither fold nor drag; expand/collapse follows only Registry expanded; no width/row-height jump."
    why_human: "No live UI harness exists; Story reports model JSON only, not actual rendered sidebar elements or pointer/keyboard routing."
  - truth: "Add/rename/remove/restore lifecycle: picker cancel no-op and no official project/session writes, order max+1 including removed, non-empty root/UNC titles, duplicate reuse without write, restore original fields, local-only rename dialog semantics, Remove confirm/cancel/focus/danger semantics, restore without duplicate."
    test: "Use the real native/remote folder picker and the Rename/Remove dialogs in a running app: cancel, cancel picker, duplicate add, restore removed row, Enter/Escape/outside click, trim-empty/unchanged save, confirm remove, and verify official project/session state remains untouched."
    expected: "Cancel is a no-op; visible duplicate writes nothing; restore restores title/order/createdAt and auto-expands; rename changes only local title; remove confirm hides row and follows locked ADR; no official project/session mutation."
    why_human: "Picker completion, dialog focus/selection/keyboard, and official project/session side effects require attended native/Web host interaction; Story covers only model operations."
  - truth: "Menus, dialogs, quick-new, accessibility and failures: official overlay layer/DialogSize/roles/described_by/danger/autofocus/button order, focus restore on every close path, stale/scope-invalid no-focus close, quick-new via official open_draft_in, a11y status hiding/labels, Toast/no-half-update failures, semantic tokens, light/dark/high-contrast, RTL/LTR and reduced motion."
    test: "Exercise every dialog close path and subsequent visible focus target after rename/remove/stale server switch, then run the light/dark/high-contrast, RTL/LTR, reduced-motion, a11y-tree, and failure-material paths."
    expected: "Focus returns to the correct row/more trigger or the visible fallback row/empty Add button; stale closes never focus old scope; quick-new opens/focuses a draft without Registry/layout mutation; a11y names/roles and theme/RTL visuals hold."
    why_human: "Visual appearance, focus routing, a11y semantics, RTL, high-contrast, and failure feedback are runtime UI behaviors not observable through Story/build checks."
  - truth: "Scope isolation and single-write integrity: each scope reads/writes only its own document, late picker/dialog/menu/drag/scroll/spelling callbacks from old scope/generation are dropped, one batch at most one write, no-op/unchanged/invalid zero writes, Custom sidebar off has zero Registry reads/writes."
    test: "With a real local scope and a distinct non-local server scope, interleave add/rename/remove/sort/scroll and rapid scope switches/mode switches; inspect both storage documents and a clean off-mode session before/after."
    expected: "Two isolated documents with independent rows/titles/order/expanded/scrollTop; no cross-scope writes; one write per operation batch; no-op operations leave values/updated_at unchanged; off-mode performs no Registry reads/writes."
    why_human: "Requires real storage inspection (SQLite/localStorage) and two distinct real server scopes; no automated cross-scope harness exists."
  - truth: "Early real-host persistence gate: native SQLite full-exit/restart, Web localStorage reload, and real local + distinct non-local server scope isolation cover cold-start seeded preservation, register/rename/remove/restore/sort/collapse/scroll persistence, no-change zero writes, and separate evidence classes."
    test: "Complete 03-REAL-HOST-GATE.md sections 3.1–3.3 in attended native and served Web hosts using isolated neutral RUNE_DIRS_ROOT/directories; record observed SQLite hex(key)/value/updated_at and localStorage values before/after normal exit/restart/reload."
    expected: "Seeded document preserved on cold start with no write; all mutations persist across full exit/restart/reload; no-change operations cause no storage write after ~2s settle; local and non-local scope documents stay isolated."
    why_human: "Native GUI/scope attendance was not performed; Web gate is blocked by missing wasm-bindgen CLI and packages/desktop/target/web bundle; no claim may be upgraded from Story/build/Web-Check evidence."
human_verification:
  - test: "Native SQLite full-exit/restart gate (03-REAL-HOST-GATE.md §3.1): isolated neutral RUNE_DIRS_ROOT + neutral directories, pre-seeded state row, normal complete quit, inspect state table via hex(key), verify cold-start Waiting→Booted→Ready/direct Ready with no write, BootedDirty only after early edit, register/auto-expand, rename, remove/restore, drag sort, collapse/expand keys, scrollTop > 0 across restart and scope re-entry, and no-change zero writes after ~2s settle."
    expected: "All table rows observed as pending checklist describes; seeded value/updated_at unchanged on no-change cold start; mutations and scroll persist; one batch at most one write; no-change operations do not change value/updated_at."
    why_human: "Requires an attended native window, official picker/menu/dialog interaction, normal complete quit, and real SQLite inspection; current gate record is pending (manual/human-attended)."
  - test: "Web localStorage reload gate (03-REAL-HOST-GATE.md §3.2): install a wasm-bindgen CLI matching Cargo.lock and build the served bundle, open it in a browser with an isolated origin/neutral dirs, verify localStorage keys opencode.global.dat:workspace-registry.v1 and opencode.global.dat:<scope>\\u0000workspace-registry.v1 across ~2s write-behind or pagehide/visibilitychange flush and reload, plus cold-start/no-change checks."
    expected: "Seeded value not overwritten on cold start; register/rename/remove/restore/sort/collapse/scroll persist across reload; no-change operations leave localStorage byte-identical; scope keys isolated. Windows/wasm HostPlatform fallback risk is explicitly observed or documented."
    why_human: "Blocked/pending: wasm-bindgen CLI is not on PATH, packages/desktop/target/web is absent, and no toolchain was installed; Web real-host observation requires an attended browser session. web.ps1 -Check passed only as a build/check diagnostic (wasm32 target is present in the 1.99.1 toolchain)."
  - test: "Real local + distinct non-local server scope isolation gate (03-REAL-HOST-GATE.md §3.3): prepare one local scope and one real non-local server scope (never two local/sidecars), repeat mutations per scope, switch servers, and inspect both native SQLite rows / Web localStorage keys."
    expected: "Two distinct storage documents exist (local workspace-registry.v1; non-local <scope>\\0workspace-registry.v1); rows/titles/order/expanded/scrollTop are independent, switching back restores each, and no cross-scope writes occur."
    why_human: "Requires a second real non-local server and attended scope switching; current gate record is pending."
  - test: "Live interaction matrix: pointer click on quick-new/more, right-click contextmenu, Shift+F10 keyboard menu, row fold, drag sort with >1 rows, inline action clicks not folding/dragging, Enter/Space activation, Tab focus order, Up/Down/Home/End and scroll-into-view, dialog Rename prefill/select/Save-disabled/Enter/Escape/outside, Remove Cancel autofocus/danger/confirm/focus fallback, server-switch/mode-leave cleanup."
    expected: "All interactions match the UI-SPEC/ACT requirements; focus returns to explicit row/more trigger or visible fallback; stale closes never focus old-scope keys; failures show non-blocking Toast with no half-updated UI."
    why_human: "Live pointer/keyboard/focus routing and dialog behavior were code-audited but not attended; Story does not exercise the rendered sidebar or dialogs. Rune's on_secondary_press source confirms Menu/Shift+F10 routing, but live observation remains pending."
  - test: "Visual/theme/RTL/narrow/reduced-motion backstops: observe sidebar at narrow and standard widths (136–640pt and standard↔narrow transition), light/dark/high-contrast themes, RTL/LTR titles/chevron/padding/help/path semantics, and reduced motion (static ring, instant scroll, dialog transition fallback)."
    expected: "No overflow, occlusion, clipping, or baseline jump; semantic tokens readable in all themes; logical padding and mirrored chevron correct; color never sole carrier; reduced-motion static behavior holds."
    why_human: "Visual and RTL/high-contrast/narrow matrices require attended observation; headless Story used only the default appearance and does not render the sidebar."
  - test: "Scroll restore boundary observation (IN-03): in the real native/Web host with saved scrollTop > 0 and enough neutral rows, ensure content height is initially insufficient/clamped while rows/sessions load, then observe restore and subsequent reload/scroll behavior."
    expected: "Saved nonzero offset is restored once content height suffices; a clamped mount offset is not persisted as a smaller scrollTop; user scroll remains authoritative."
    why_human: "Boundary depends on real async content height and viewport clamping; code audit alone cannot confirm it, and the review left IN-03 open for real-host follow-up."
  - test: "Removal reachability and official isolation: after Remove workspace, open that directory's sessions through official session search/Inbox/deep links, confirm history/project state and official project name/icon/directory/git/session data are untouched, then re-add the directory to restore the original record."
    expected: "Sessions remain reachable through official flows; no directory/session/project/database deletion; re-add restores original title/order/createdAt without a duplicate row."
    why_human: "Requires attended official navigation flows and real host project/session state; Story/model evidence covers only the local registry document."
---

# Phase 3: Registry Sidebar Interactions & Persistence Verification Report

**Phase Goal:** Users can manage explicit workspace rows in the Custom sidebar — add, rename, remove/restore, drag-sort, collapse/scroll, and quick-create drafts — with per-server-scope persistence that survives restart and passes the early real-host persistence gate.
**Verified:** 2026-12-27T09:14:02Z
**Status:** human_needed
**Re-verification:** No — initial verification

## Goal Achievement

### Observable Truths

Merged must-haves: the 7 `must_haves.truths` from `03-01-PLAN.md` frontmatter (which restate ROADMAP Phase 3 success criteria 1–5) plus the plan-constraint truth. All 6 behavior-dependent truths remain present and wired but lack behavioral/real-host observation; only the code/build constraint truth is independently verified.

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Per-scope persistence and scroll correctness: per-scope `workspace-registry.v1` / `<scope>\0workspace-registry.v1` keys, writes only when changed && Ready && persists, seeded cold-start preservation, `set_scroll_top` change detection, mount-scoped restore A→B→A and mode re-entry only at scrollTop 0, Booted→BootedDirty retention and one write after Ready, stale scope/mode cleanup. | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Code present and wired: `host.rs:129-138`, `lib.rs:57-169,171-234,266-384`, `state.rs:85-90,350-394`, `actions.rs:39-50,180-226`; Story Lifecycle `s` shows changed:true scrollTop 12→17 and entries/expanded unchanged (model/Story only). No automated test/live host exercises hydration timing, viewport scroll, or scope switches; live/real-host pending. |
| 2 | Visible workspace rows and interactions: current-scope `removedAt`-empty rows sorted by `order`/createdAt/directory, two local clones = two rows, no `Ungrouped`, folder icon + single-line Auto truncated normalized fallback title + fixed 22×22 quick-new/more buttons with labels/help/focus, pointer/contextmenu/Shift+F10 menu, inline actions never fold/drag, expand/collapse uniquely driven by Registry `expanded`, add/restore auto-expand. | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Model/Story verified: `model.rs:185-203,220-267,387-396`; Story Sorting shows order tie-break beta→alpha→gamma, `e` expands beta, `ee` deletes beta key (never false), `o` reverses visible order; Path boundaries/Empty/No-op guard observations reproduced. Rendered UI wiring present: `view.rs:49-174,322-500,765-780`; Rune `on_secondary_press` supports Menu/Shift+F10 (`press_drag.rs:178`). Live pointer/keyboard/visual behavior not attended. |
| 3 | Add/rename/remove/restore lifecycle: picker cancel no-op, no official project/session write, order=max+1 incl removed, non-empty root/drive/UNC titles, duplicate visible reuse without write, removed restore clears `removedAt` keeping title/order/createdAt + auto-expand single write, local-only rename dialog semantics, Remove confirmation/focus/danger/locked ADR no-op own-key rule, restore without duplicate. | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Model/Story verified: `model.rs:220-307`; Story Lifecycle/No-op guard show remove sets `removedAt`, removes only alpha's own expanded key, keeps orphan keys, repeated remove changed:false byte-identical, path boundaries reject invalid roots and keep root/UNC titles; code audits `actions.rs:89-152,228-249,306-346,399-604`, `dialog.rs:16-176`, adapter picker/draft paths. Live picker/dialog/form behavior and official-project isolation observation pending. |
| 4 | Menus/dialogs/quick-new/a11y/failures: official overlay layer + `DialogSize::Normal`/`Fit::Content` + role/described_by/danger/autofocus/button order; focus restore on every close path; stale/scope-invalid no-focus close; Remove fallback to visible row header or empty Add; quick-new official `open_draft_in` without Registry/layout mutation; status slot a11y_hidden with row status label; non-blocking Toast/no half-update; malformed input never panics; semantic tokens/theme/RTL/reduced motion. | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Code present and wired: `dialog.rs:16-176`, `actions.rs:399-717`, `view.rs:382-639,642-702,774-780`, adapter overlay registration `workspace/registry.rs:433-469`; quick-new delegates `ProjectsHost::open_draft_in` (`workspace/projects.rs:307-337`); focus/fallback logic at `actions.rs:460-604`. No live dialog/menu/a11y/theme/RTL/reduced-motion observation; all live visual/interaction backstops pending. |
| 5 | Scope isolation and single-write integrity: each scope reads/writes only its own document and rebuilds independently; late picker/dialog/menu/drag/scroll/spelling callbacks from old scope/generation dropped; one batch ≤1 write; no-op/unchanged/invalid zero writes; server switch closes menus/dialogs, prunes pending picks, resets drag/scroll arming; Custom sidebar off = zero Registry reads/writes. | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Code present and wired: per-scope keys `host.rs:129-138`; write gate `actions.rs:180-226`; scope/generation guards `actions.rs:251-255,306-346`, `lib.rs:57-169,236-264,266-384`; `SCOPE_SEPARATOR` is NUL (`opencode-kit/src/servers/key.rs:107`); off-mode early return `lib.rs:330-338`. Real cross-scope/off-mode storage observation pending (requires distinct non-local server + storage inspection). |
| 6 | Early real-host persistence gate: native SQLite full-exit/restart, Web localStorage reload, real local + distinct non-local scope isolation cover seeded cold-start preservation, mutation/scroll persistence, no-change zero writes, and separate evidence classes; pending/blocked observations never claimed passed. | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `03-REAL-HOST-GATE.md` exists with separated model/Story, build/check and real-host checklists; all real-host observations are explicitly `pending (manual/human-attended)` or `blocked/pending`. Current environment confirms blockers: `wasm-bindgen` not on PATH, `packages/desktop/target/web` absent, `wasm32-unknown-unknown` present in 1.99.1 toolchain. Native SQLite/real non-local scope attendance not performed. Not verified; see Human Verification items 1–3. |
| 7 | Plan constraints: only G1–G8 patches in 7 planned files; runtime state in StateSlots (no new App fields); files ≤800 lines; no new i18n keys/DialogSize/dependencies/tests; no core/protocol/server/TUI/pinned Rune changes; baseline requirement docs/reference images unmodified. | ✓ VERIFIED | `git diff --name-only bbb22becbb..HEAD -- packages/desktop` = exactly the 7 source files; line counts actions 717, state 417, lib 511, host 138, dialog 176, view 780, adapter 475; guardrails 14/14 incl. arch-check 93/94 App fields + 0 files >800; no `#[test]`/`#[cfg(test)]` in features/desktop/crates; no Cargo/i18n diffs; baseline docs are untracked files with mtime 2026-12-26 (predating Phase 3); `git status --short -- packages/desktop` clean. |

**Score:** 1/7 must-haves verified (6 present, behavior-unverified)

### Roadmap Success Criteria Mapping

| Roadmap SC | Status | Mapping / evidence |
|------------|--------|--------------------|
| SC1: workspace rows/visual actions/expand-collapse/empty | ⚠️ Not fully verified | Truth 2; model/Story verified, live rendered UI pending |
| SC2: Add/Rename/Remove/Restore lifecycle | ⚠️ Not fully verified | Truth 3; model/Story verified, live picker/dialog pending |
| SC3: persistence & quick draft (drag/scroll/expanded/per-scope/quick-new) | ⚠️ Not fully verified | Truths 1/5; code/Story model only, real-host pending |
| SC4: menus/dialogs/a11y/failures/theme/RTL | ⚠️ Not fully verified | Truth 4; code-audited, live visual/interaction pending |
| SC5: early real-host persistence gate | ⚠️ Pending/blocked | Truth 6; all real-host observations pending (native/scope) or blocked (Web toolchain) |
| Plan constraints | ✓ Verified | Truth 7; build/check/guardrails/git evidence |

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `packages/desktop/features/workspace-registry/src/actions.rs` | Registry actions, picker, dialogs, menu, spelling | ✓ EXISTS + SUBSTANTIVE + WIRED | 717 lines; `set_scroll_top`, `apply_change`, `add_folder_in`, focus/dialog/menu/quick-new guards |
| `packages/desktop/features/workspace-registry/src/state.rs` | Phase/scroll/menu/dialog/drag StateSlots state | ✓ EXISTS + SUBSTANTIVE + WIRED | 417 lines; MenuState token, DialogState return_focus, mount-scoped ScrollState |
| `packages/desktop/features/workspace-registry/src/lib.rs` | Hydration/poll/scroll/pick/cleanup coordinator | ✓ EXISTS + SUBSTANTIVE + WIRED | 511 lines; hydrate_scope, drain_scroll, clear_disabled_state, poll scope cleanup |
| `packages/desktop/features/workspace-registry/src/host.rs` | Host boundary + per-scope keys | ✓ EXISTS + SUBSTANTIVE + WIRED | 138 lines; `SCOPE_SEPARATOR` NUL key; dismiss_registry_menu hook |
| `packages/desktop/features/workspace-registry/src/dialog.rs` | Rename/Remove official overlay dialogs | ✓ EXISTS + SUBSTANTIVE + WIRED | 176 lines; DialogSize::Normal/Fit::Content, roles, autofocus, danger_surface |
| `packages/desktop/features/workspace-registry/src/view.rs` | Registry sidebar rows/actions/navigation | ✓ EXISTS + SUBSTANTIVE + WIRED | 780 lines (≤800); rows, open-tabs, scroller, menu/keyboard/drag wiring |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | Thin desktop host adapter | ✓ EXISTS + SUBSTANTIVE + WIRED | 475 lines; trait impl, overlay registration, storage projection, picker/open_draft_in forwarding |
| `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` | Separated evidence classes + gate checklists | ✓ EXISTS + SUBSTANTIVE (gate observations pending/blocked) | Sections 1–3 present; all real-host observations pending/blocked, not claimed passed |
| `.planning/phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md` | Plan summary/evidence map | ✓ EXISTS + SUBSTANTIVE (some line refs/command drift; see IN-01) | Records evidence classes separately; real-host pending noted |

**Artifacts:** 9/9 exist + substantive; real-host evidence artifact records pending/blocked observations (not passed).

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|----|--------|---------|
| `actions.rs` | `state.rs` | `set_scroll_top` → `apply_change` sync_scroll → doc mutation → saved update only if changed | ✓ WIRED | `actions.rs:39-50,180-226`; no pre-write of `scroll.saved`; same value returns false/no write |
| `state.rs` | `lib.rs` | `note_rendered` mount reset/arming, `clear_rendered`, `take_scroll_restore` only at observed 0 | ✓ WIRED | `state.rs:350-394`; `lib.rs:281-314,374-376`; lifecycle re-arms on scope/mode change |
| `lib.rs` | `state.rs` | `drain_scroll` Booted→BootedDirty/all-ready write; hydrate Ready/Booted preserves live observed >0; cold start no write | ✓ WIRED | `lib.rs:57-169,171-234`; BootedDirty promoted/written once at Ready |
| `actions.rs` | `workspace/registry.rs` | Registry-tagged menu ownership; adapter dismisses only Registry popup; pending picks pruned | ✓ WIRED | `actions.rs:621-717`; `host.rs:121-126`; adapter `registry.rs:359-369`; `lib.rs:316-325,354-362` |
| `view.rs` | `actions.rs` | Explicit return_focus + scope/generation; drag-press swallow via normalized directory key; guarded quick-new/more/menu/dialog | ✓ WIRED | `view.rs:338-365,387-408,452-497,774-780`; `actions.rs:251-255,399-450,606-618,621-634` |
| `actions.rs` | `dialog.rs` | DialogState return_focus; cancel/save/outside/confirm restore only current valid target; stale no-focus; Remove fallback | ✓ WIRED | `actions.rs:452-604`; `dialog.rs:16-176`; adapter overlays pass tx (`registry.rs:448,464`) |
| `view.rs` | `opencode-ui/src/style.rs` | Status slot a11y_hidden with row sessionStatus label; path fallback normalized via single_line_title | ✓ WIRED | `view.rs:345-346,538-544,576-583,765-772`; `single_line_title` import line 12 |
| `03-REAL-HOST-GATE.md` | `03-01-SUMMARY.md` | Separate model/Story, build/check and real-host sections; pending/blocked checklists; no upgraded claims | ✓ WIRED | Both documents separate classes; real-host section explicitly pending/blocked. Actual gate execution remains pending (Truth 6) |

**Wiring:** 8/8 key links wired in code/docs; real-host behavior remains unverified.

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| `view.rs` workspace rows | `doc.visible()` | Per-scope Registry document hydrated via `host.storage_read_json` in `hydrate_scope` (`lib.rs:57-169`) | Yes in code path; real storage hydration unobserved | ✓ FLOWING (code path; real-host pending) |
| `view.rs` open tabs | `open_tabs_snapshot()` | Official App tabs/pins/sections (`workspace/registry.rs:265-315`) | Yes official data; live rendering unobserved | ✓ FLOWING (code path; live pending) |
| `view.rs` session rows | `cached_sessions` → `host.session_rows` | Official `cached_or_collect_input` projection (`workspace/registry.rs:321-345`) | Yes official read-only data; Phase 4/live pending | ✓ FLOWING (code path; live pending) |
| `dialog.rs` rename/remove content | `DialogState` title/editor | Registry state/row model; no hardcoded placeholder | Yes | ✓ FLOWING (code path; live pending) |
| `view.rs` storage writes | `apply_change`/`register_in`/`drain_scroll` | Real per-scope document JSON via `storage_write_json` only when changed && Ready && persists | Yes in code path; real-host write observation pending | ✓ FLOWING (code path; real-host pending) |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Feature crate check | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | Finished `dev`, exit 0 | ✓ PASS |
| Feature crate clippy | `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | Finished, exit 0, no diagnostics | ✓ PASS |
| Desktop check | `cd packages/desktop && cargo check -p opencode-desktop --offline` | Finished, exit 0 (pre-existing warnings only) | ✓ PASS |
| Desktop build | `cd packages/desktop && cargo build -p opencode-desktop --offline` | Finished, exit 0 | ✓ PASS |
| Guardrails | `cd packages/desktop && pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed)`; arch-check 93/94 App fields, 0 files >800; tables ok; 0 errors | ✓ PASS |
| Web check diagnostic | `cd packages/desktop && pwsh scripts/web.ps1 -Check` | exit 0; `web clock: 2083 files in 60 crates, no std::time::Instant or SystemTime::now` | ✓ PASS (diagnostic only; not served Web real-host evidence) |
| Story registry entry | `.\target\debug\opencode-desktop.exe --list-stories` | includes `"path": "Workspaces/Registry"` | ✓ PASS |
| Story fixture probes (15 runs) | `opencode-desktop.exe --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant <name> --settle --at 1.0 --tree <temp> --script <temp>` | all exit 0; model outputs matched expected (see Probe Execution) | ✓ PASS (model/Story only) |
| Diff/line/no-test audit | `git diff --name-only bbb22becbb..HEAD -- packages/desktop`; line counts; grep `#[test]`/debt markers | 7 planned files; max 780 lines; no tests; no debt markers | ✓ PASS |
| Working tree scope | `git status --short -- packages/desktop` | clean | ✓ PASS |

### Probe Execution

No `probe-*.sh` shell probe paths are declared in `03-01-PLAN.md`/`03-01-SUMMARY.md`; the phase's declared validation probes are headless `Workspaces/Registry` Story observations. All were re-run by the verifier and are **model/Story evidence only**.

| Probe | Command | Result | Status |
|-------|---------|--------|--------|
| Story registration + variants | `.\target\debug\opencode-desktop.exe --list-stories` | Workspaces/Registry present | PASS |
| Lifecycle initial / `s` | benchmark `--variant Lifecycle` ± script key `s` | initial scrollTop 12; `s` changed:true, scrollTop 17, entries/expanded same | PASS (model/Story) |
| No-op guard initial / `t` / `x` / `xx` | `--variant "No-op guard"` ± keys | `t` changed:false identical JSON; `x` changed:true, alpha removedAt set, alpha own expanded key removed, orphan keys untouched; `xx` changed:false identical to `x` | PASS (model/Story) |
| Sorting/fold/scroll initial / `e` / `ee` / `o` | `--variant "Sorting, fold and scroll"` ± keys | `e` expands beta; `ee` collapses beta (key removed, never false); `o` reverses visible order gamma 0/alpha 1/beta 2 | PASS (model/Story) |
| Damaged initial / `c` / `l` | `--variant "Damaged document"` ± keys | alpha recovers invalid removedAt; beta missing title dropped; scroll invalid→0; `c` preserves entries/scroll 32 with expanded {}; `l` preserves entries/scroll 24 with expanded {} | PASS (model/Story) |
| Path boundaries initial / Empty initial | `--variant "Path boundaries"` / `"Empty"` | duplicate key first-wins, drive-root/UNC titles, rejected invalid roots, trailing space distinct; empty `(empty)` no fallback | PASS (model/Story) |
| Real-host probes (native SQLite / Web / non-local scope) | Manual checklists in `03-REAL-HOST-GATE.md` | Native/scope pending (manual/human-attended); Web blocked (wasm-bindgen missing, target/web absent) | PENDING / BLOCKED (not executed) |

### Test Quality Audit

| Test File | Linked Req | Active | Skipped | Circular | Assertion Level | Verdict |
|-----------|-----------|--------|---------|----------|-----------------|---------|
| None — `packages/desktop` repository policy forbids automated tests | All Phase 3 | 0 | 0 | 0 | N/A (Story fixture is model/Story observation, not a requirement test) | N/A — no automated test evidence; real-host/human pending |

**Disabled tests on requirements:** 0 (none exist) → no blocker. **Circular patterns detected:** 0. **Insufficient assertions:** N/A (no test files). Verification relies on build checks, model/Story observations, code audit, and pending real-host/manual checklists.

### Decision Coverage

Decision coverage: **not evaluated** — the gate returned `could-not-parse` (warning only, non-blocking; CONTEXT.md `<decisions>` format was not parseable by the gate). Manual review: the recorded implementation decisions are reflected in `03-01-PLAN.md`, `03-01-SUMMARY.md`, and the modified feature/adapter code (retain baseline/localized G1–G8 patch, existing official primitives/i18n keys, StoragePort + hydration write gate, rAF scroll coalescing + `set_scroll_top` fix, separated model/Story/build/real-host evidence records).

### Requirements Coverage

Phase 3 IDs from `REQUIREMENTS.md` (25). Code/model evidence is present; real-host/visual/live interaction items remain human-pending and are not upgraded from Story/build evidence.

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| REG-03 | 03-01 | Per-scope storage keys/isolation/hydration gate/off-mode no writes | ? NEEDS HUMAN | Keys/gate wired (`host.rs:129-138`, `lib.rs:57-169`); real native SQLite/Web/scope observation pending/blocked |
| REG-05 | 03-01 | Visible rows only current-scope unremoved, order sort, no fallback/empty state | ✓ SATISFIED | Model/Story visible/sort/empty/path observations; `model.rs:185-203`, `view.rs:79-132,176-243` |
| REG-06 | 03-01 | Picker cancel no-op, order max+1, default titles, reuse/restore | ✓ SATISFIED | Model/Story path/register/restore evidence; `model.rs:220-267`, `path.rs:101-130`, `actions.rs:228-249,306-346`; live picker observation pending |
| REG-09 | 03-01 | Drag order, rAF scroll coalescing/restore at 0, expanded true/delete, untouched collapsed | ? NEEDS HUMAN | Code/Story fold/scroll model (`actions.rs:39-50,164-171`, `model.rs:378-396`); live drag/scroll/real-host observation pending |
| REG-11 | 03-01 | No half-updated UI, one batch ≤1 write, stale scope callbacks, malformed input safe | ? NEEDS HUMAN | Code guards/cleanup audited (`actions.rs:180-226,251-255`, `lib.rs:236-384`); real-host stress/scope observation pending |
| UI-02 | 03-01 | Row visuals/actions/title/chevron/labels/keyboard/menu | ? NEEDS HUMAN | Code wired (`view.rs:322-500,765-772`); live visual/pointer/keyboard/touch observation pending |
| UI-04 | 03-01 | Expand/collapse uniquely Registry `expanded` | ✓ SATISFIED | Code + model/Story fold evidence (`view.rs:81,410-437`, `model.rs:387-396`); live fold observation pending |
| UI-07 | 03-01 | Menu pointer/contextmenu/Shift+F10, Rename/Remove, overlay/focus cleanup | ? NEEDS HUMAN | Code wired (`view.rs:394-404,466-498`, `actions.rs:621-717`, `dialog.rs`); live menu/focus pending; Rune Shift+F10 source confirmed |
| UI-08 | 03-01 | Accessible names/descriptions, status a11y hidden, color not sole carrier | ? NEEDS HUMAN | Code labels/status slot a11y_hidden (`view.rs:538-544,576-639`); live a11y-tree/visual observation pending |
| ACT-01 | 03-01 | Rename modal prefill/select/disabled/Enter/Escape/unchanged/duplicates local-only | ? NEEDS HUMAN | Model/code (`dialog.rs:16-98`, `actions.rs:525-553`); live dialog keyboard/focus pending |
| ACT-02 | 03-01 | Rename never official project/files/session writes | ✓ SATISFIED | `model.rs:293-307`, `actions.rs:143-152,520-553`; no official project write in Registry |
| ACT-03 | 03-01 | Remove confirm explains sidebar-only, Cancel default focus/danger, Escape/cancel no-op | ? NEEDS HUMAN | Code/dialog (`dialog.rs:100-176`, `actions.rs:555-604`); live dialog/focus observation pending |
| ACT-04 | 03-01 | Removed sessions remain reachable; re-add restores original record | ? NEEDS HUMAN | Model restore/no session delete (`model.rs:220-290`); official search/Inbox/deep-link reachability pending live |
| ACT-05 | 03-01 | Quick new calls official `open_draft_in`, no Registry/layout mutation | ? NEEDS HUMAN | Wired `view.rs:449-465`, `actions.rs:606-618`, `workspace/projects.rs:307-337`; live draft behavior pending |
| ACT-06 | 03-01 | Rapid ops/scope switch/blur no stale writes; Toast failure feedback | ? NEEDS HUMAN | Guards/Toast code (`actions.rs:173-178,251-255,306-346`, `lib.rs:236-384`); real-host stress pending |
| X-02 | 03-01 | Keyboard operation/visible focus/roles/names/color not sole/reduced motion | ? NEEDS HUMAN | Code keyboard/focus/a11y (`view.rs:382,449-497,563-639,664-702`, `dialog.rs`); live keyboard/a11y/reduced-motion pending |
| X-03 | 03-01 | Semantic theme tokens, light/dark/high-contrast, RTL/LTR, path semantics | ? NEEDS HUMAN | Code uses Pal tokens/Auto/mirror_in_rtl (`view.rs`); visual theme/RTL matrices pending |
| X-05 | 03-01 | Failures non-blocking Toast/no crash/no silent record deletion/no UI pollution | ? NEEDS HUMAN | Tolerant decode/path guards/write gate (`model.rs:102-158`, `path.rs:46-130`, `actions.rs:173-226`); real-host failure observation pending |
| VIS-01 | 03-01 | Official sidebar design language, spacing/icons/radii/tokens, no separate reskin | ? NEEDS HUMAN | Code tokens/DialogSize/widgets audited; live visual observation pending |
| VIS-02 | 03-01 | Header/session hierarchy, low-emphasis actions, empty state spacing | ? NEEDS HUMAN | Code layout audited (`view.rs:176-243,322-615`); live visual observation pending |
| VIS-04 | 03-01 | Dialog DialogSize/button order/danger/feedback/theme/RTL/reduced motion | ? NEEDS HUMAN | Code `dialog.rs:54-97,129-175`; live theme/narrow/RTL visual pending |
| REQ-workspace-per-directory | 03-01 | Same repo in different local folders = separate rows | ✓ SATISFIED | Directory-key identity `path.rs:46-97`, `model.rs:185-218`; Path boundaries Story + model |
| REQ-workspace-rename | 03-01 | Sidebar rename local-only without modifying directory | ✓ SATISFIED | `model.rs:293-307`, `actions.rs:520-553`; local-only field update |
| REQ-workspace-remove | 03-01 | Remove only from sidebar, sessions/content unaffected | ✓ SATISFIED | Locked ADR remove no-op/own-key `model.rs:272-290`; Story no-op guard reproduced |
| REQ-new-session-button | 03-01 | Each row quick new-conversation button | ? NEEDS HUMAN | Wired `view.rs:438-465`, `actions.rs:606-618`, adapter `registry.rs:247-249`; live draft creation/focus pending |

**Coverage:** 7/25 requirements satisfied on code/model evidence; 18/25 `? NEEDS HUMAN` (live UI/real-host validation pending/blocked); 0 ✗ BLOCKED.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| 7 modified source files | — | No `TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/`PLACEHOLDER` markers; no placeholder returns/stub handlers found | ℹ️ Info | No debt-marker blocker; code substantive |
| `state.rs` | 39–50, 350–394 | `ScrollState` uses multiple `Cell<bool>`/`Cell<f64>` flags (implicit state machine; REVIEW IN-02, open info) | ⚠️ Warning | Baseline structural debt; maintainability/illegal combinations possible, but no reproduced defect; not in review fix scope |
| `state.rs` / `lib.rs` | `state.rs:377-394`, `lib.rs:171-234,374-376` | One-shot `restore_issued` may lose/clamp saved offset when content height grows late (REVIEW IN-03, open info) | ⚠️ Warning | Scroll persistence boundary risk; must be observed in real-host gate (Human item 6) |
| `03-01-SUMMARY.md` | 205–246 | Evidence command/line-reference drift (REVIEW IN-01, open info): `git diff bbb22becbb..HEAD` scope omits `-- packages/desktop`; some line references stale | ℹ️ Info | Documentation precision only; verifier re-ran code/tests directly |
| `ROADMAP.md` / `REQUIREMENTS.md` / `03-VALIDATION.md` | Phase 3 rows / per-task map | ROADMAP marks Phase 3 completed and REQUIREMENTS Phase 3 checkboxes `[x]` while Traceability is `Pending` and real-host gate remains pending; VALIDATION per-task status shows `? pending` | ⚠️ Warning | Evidence-discipline/bookkeeping drift; these marks must not be treated as real-host acceptance evidence |

**Anti-patterns:** 0 blockers, 3 warnings, 2 info.

### Review Fix Verification

The 4 review warnings are fixed in HEAD and match the re-review report:
- **WR-01** (`d61bf671d4`): `lib.rs:118-122` resets `spelling_checked` and `spelling_stamp` on reconcile generation bump; `actions.rs:81-87` `bump_generation` clears both.
- **WR-02** (`2a49cdf88a`): `state.rs:93-101` `MenuState::Owned` carries token; `actions.rs:634-717` tags token and `clear_menu_owner` requires scope/generation/token match.
- **WR-03** (`f703687d0d`): `actions.rs:415-425,440-449` register overlays with `on_overlay_opened(id, None)`; `actions.rs:478-523` `cancel_dialog` validates `is_current` before `return_focus`.
- **WR-04** (`74feaf48e6`): `actions.rs:334-337` and `lib.rs:254-257` always compare `scope_generation` (no `generation != 0` skip).
- Re-review `03-REVIEW.md` status clean (0 critical/0 warning, 3 open info IN-01/02/03 noted above); `03-REVIEW-FIX.md` claims match inspected code; feature check/clippy/guardrails re-run pass.

### Human Verification Required

All items below are **pending**; Web real-host item is **blocked**. Detailed entries are also in frontmatter `human_verification` and `behavior_unverified_items`.

1. **Native SQLite full-exit/restart gate** (`03-REAL-HOST-GATE.md §3.1`) — pending (manual/human-attended): seeded cold-start preservation, `Waiting→Booted→Ready`/direct Ready no-write, BootedDirty early edit, register/auto-expand/rename/remove/restore/drag/collapse/scroll persistence, no-change zero writes after ~2s settle, normal complete quit, SQLite `state` inspection.
2. **Web localStorage reload gate** (`§3.2`) — blocked/pending: missing `wasm-bindgen` CLI, absent `packages/desktop/target/web` served bundle; wasm32 target present in 1.99.1; Windows/wasm `HostPlatform` fallback risk remains unverified; no toolchain installed in this round. `web.ps1 -Check` pass is build/check diagnostic only, not real-host proof.
3. **Real local + distinct non-local server scope isolation** (`§3.3`) — pending: two distinct scopes, independent documents/keys, no cross-scope writes; never substitute two local/sidecars.
4. **Live pointer/keyboard/menu/dialog/focus observation** — pending: quick-new, more/right-click/Shift+F10 menu, row fold, drag sort and inline action non-fold/non-drag, Rename/Remove dialog semantics/focus restore/fallback, stale scope/mode cleanup, Toast failure feedback.
5. **Visual/theme/RTL/narrow/reduced-motion matrices** — pending: 136–640pt sidebar and standard↔narrow, light/dark/high-contrast, RTL/LTR, reduced motion.
6. **Scroll restore boundary (IN-03)** — pending: saved scrollTop > 0 with late content growth/clamp; confirm clamped mount offset not persisted/one-shot restore not lost.
7. **Removal reachability and official isolation** — pending: sessions reachable via official search/Inbox/deep links after remove; official project name/icon/directory/git/session data untouched; re-add restores original record.

## Gaps Summary

**No code blockers/gaps found.** All planned source artifacts exist, are substantive and wired; the review's 4 warnings are fixed and verified in HEAD; feature/desktop checks, clippy, build, guardrails (14/14), Web `-Check` diagnostic, and 15 model/Story fixture probes pass.

**However, Phase 3 goal is not yet fully achieved:** ROADMAP SC5 / must-have Truth 6 requires actual real-host persistence evidence (native SQLite full-exit/restart, Web localStorage reload, real local + distinct non-local server scope, seeded cold-start preservation, no-change zero writes). `03-REAL-HOST-GATE.md` records every real-host observation as `pending (manual/human-attended)` or `blocked/pending` (Web blocked by missing `wasm-bindgen` CLI and `target/web` bundle; Windows/wasm platform fallback risk unverified). Live interaction/visual/a11y/theme/RTL matrices are likewise pending. Story/build evidence was not upgraded into real-host evidence. Therefore status is `human_needed`, not `passed`; do not treat the ROADMAP/REQUIREMENTS Phase 3 completion marks as real-host acceptance proof.

---

_Verified: 2026-12-27T09:14:02Z_
_Verifier: the agent (gsd-verifier)_
