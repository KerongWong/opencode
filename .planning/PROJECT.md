# OpenCode Workspace Registry v2

## What This Is

A personal fork of OpenCode Desktop (OpenCode Rune, `packages/desktop`) that adds a default-off, isolated **Custom sidebar / 自定义侧边栏** layout mode. In that mode only the official sidebar's list content area is replaced by an explicit local workspace registry keyed by normalized directory, so the same Git repository cloned into different local folders appears as separate workspace rows with local-only rename, remove/restore, ordering, collapse/scroll persistence, quick draft creation, session status/relative time, and official session copy/revert regression coverage. Nothing is changed in official Projects, session data, `packages/core`, Protocol, Server, or TUI, and the feature is isolated to keep upstream `dev` sync conflicts minimal.

**Target runtime:** OpenCode Rune / desktop (`packages/desktop`), including native (SQLite) and Web (localStorage) hosts.

**Developer-facing success metric:** workspace registry v2 requirements are implemented and verified on the real host.

## Core Value

Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state (title, order, removal, collapse, scroll) lives only in its own per-server-scope Registry document, while official projects, sessions, model input, and storage stay untouched.

## Current Milestone: v1.0 Custom Sidebar Core

**Goal:** Deliver the default-off, directory-keyed Custom sidebar workspace registry on OpenCode Rune with isolated feature crate, third layout mode, explicit workspace lifecycle and per-server-scope persistence, session projection with official read-only status/time, retained-scope acceptance, and HIST copy/revert regression coverage.

**Target features:**
- Isolated buildable `opencode-feature-workspace-registry` crate: registry model, path normalization, tolerant decoding, locked remove no-op semantics, and registered `Workspaces/Registry` Story
- Default-off "Custom sidebar" layout mode: third settings card, search/persistence, official shell reuse, `NavSurface::Registry` navigation contract, A-1 Open tabs strip, and thin `WorkspaceRegistryHost` adapter
- Registry sidebar interactions and persistence: workspace rows, add/rename/remove/restore dialogs, drag sort, scroll/collapse persistence, quick new draft, per-server-scope isolation, and early real-host persistence gate
- Session projection, status & relative time: exact-directory root sessions, event refresh, official read-only status projection, status icons, and relative time
- Retained-scope acceptance: HIST-01..05 regression-only checks over existing official copy/revert and separated three-class evidence archive

**Deferred to future round (v2 requirements, not in current phases):** `@` reference short paths (MENT-01..08 / A8), add-after-auto-open (UI-06 / A10), session waterline (UI-05 / A11 part), directory availability probe/unavailable state (REG-10 / A11 part), and orphan `expanded` key cleanup/maintenance.

## Requirements

### Validated

- ✓ Isolated, buildable feature crate `opencode-feature-workspace-registry` with registry model, directory normalization, tolerant decoding, locked remove no-op semantics, and registered `Workspaces/Registry` Story — v1.0
- ✓ Default-off "Custom sidebar" layout mode, third settings card, search/persistence, official shell reuse, `NavSurface::Registry` navigation contract, A-1 Open tabs strip, and thin `WorkspaceRegistryHost` adapter — v1.0
- ✓ Registry sidebar: workspace rows, add/rename/remove/restore dialogs, drag sort, scroll/collapse persistence, quick new draft, per-scope storage isolation, and the early real-host persistence gate — v1.0
- ✓ Session projection (exact-directory root sessions), event refresh, official read-only status projection, status icons, and relative time — v1.0
- ✓ Retained-scope acceptance, HIST-01..05 regression-only verification over existing official copy/revert, and three-class evidence archive — v1.0

### Active

(None — all 68 current-round v1 requirements verified; plan the next milestone with `/gsd-new-milestone`.)

### Out of Scope

- **Deferred to a future round (recorded as v2 requirements, not mapped to current phases):**
  - `@` reference short paths — MENT-01..08 / A8 (original `REQ-file-mention-short-path`), deferred by D2/CR-01 with pinned Rune `TextEdit` spike gate
  - Add-after-auto-open — UI-06 / A10 (original `REQ-add-open-auto-flow`, `REQ-add-open-state-machine`), deferred by D3/CR-01 (add/restore auto-expand + persistence retained)
  - Session waterline — UI-05 / A11 part, deferred by D4/CR-01 (expanded rows render loaded sessions up to 50 directly); when restored, attention-lift boundary is `index < 50` per CR-02
  - Directory availability probe / unavailable state — REG-10 / A11 part, deferred by D5/CR-01 (rows render normally; host failure feedback remains)
  - Orphan `expanded` key cleanup/maintenance API/UI — deferred by the locked ADR, never mixed into ordinary `remove`
- **Explicitly excluded (from requirement-v2 §3.2 and governing design):**
  - Literal Psychoscript JS plugin or new `contract.json` engine node — "plugin-like" means isolated Rust feature crate
  - Any change to official Tabs/Sessions behavior, Project identity/merging, `usedProjectIDs` / `closedProjectIDs` / project hide state machine
  - Deleting or modifying directories, session history, server Project rows, database schema; new server/protocol/core fields; changing model-visible input
  - Migration of old Electron `drafts.sqlite` or `workspace-sidebar-ui.v1` data
  - `Ungrouped`/fallback groups, deriving rows from session history or git worktrees, auto-following directory rename
  - Cold-start auto-open, global workspace disambiguation, `Show less` button, persisted waterline, cursor pagination, subdirectory sessions assigned to parent workspace
  - New automated tests under `packages/desktop`; independent channel packaging (`projects` / `test`); new third-party dependencies in the core crate; modifying the pinned `anomalyco/rune` version
  - Rewriting `requirement.md`, `requirement-v2.md`, or the reference images

## Context

- **Governing design:** `docs/designs/workspace-registry-v2-staged-implementation.md` (Approach B staged slices; D2–D5 deferrals; P1/D6 hydration gate; P2/D7 official read-only status projection; approved exception A-1 Open tabs strip). Behavior baseline: `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md`.
- **Current branch baseline:** `workspace-registry-v2` now implements milestone v1.0 (shipped 2026-12-29): isolated feature crate, default-off layout mode, Registry sidebar interactions/persistence, Phase 4 session projection/status/time, and Phase 5 acceptance/HIST regression evidence. All five phase VERIFICATION reports passed; milestone audit status `tech_debt` with no blockers. Historical `docs/changes/20261223-workspace-registry-v2-remake/` phase docs, the old Electron `workspace-registry` branch, and `../deepseek-harness` remain references only.
- **Relevant explicit contract revision (superseded):** A-1 Open tabs strip — was a compact strip at the top of the Registry list area; it displaced the workspace tree on an empty registry and did not match `requirement.md`/reference images. Quick task `261229-w80` (2026-12-29) removed it from the custom sidebar; the custom list now renders only the registered workspace → session tree (empty state + `Add local folder` directly visible).
- **Real-host persistence baseline:** isolated `RUNE_DIRS_ROOT` scratch root with neutral directories; native database `<data>/opencode.sqlite`, `state` table primary key `(name, key)`; Registry namespace `name='opencode.global.dat'`, local key `workspace-registry.v1`, non-local key `'<scope>' || char(0) || 'workspace-registry.v1'`; Web key `opencode.global.dat:<key>`. Write-behind coalesces ~2 s; native must exit completely to flush, Web flushes on `pagehide`/`visibilitychange`; no-change checks compare `updated_at`/`value` after the previous write settles. Scroll acceptance requires enough neutral temp directories to make the list actually scroll.
- **Evidence discipline:** three evidence classes — model/Story evidence (`Workspaces/Registry` fixture in-memory), build/check evidence (`cargo build -p opencode-desktop`, feature clippy, `pwsh scripts/web.ps1 -Check`, `pwsh scripts/guardrails.ps1`), real-host evidence (native SQLite exit/restart, Web localStorage reload, real local + distinct non-local server scope). Never upgrade one class into another; Story/build results must not fill real-host observation records.
- **Known limitations (v1):** no `fs.realpath`; symlink aliases, Windows 8.3 short names, and case-insensitive filesystem aliases may register as two rows — document, do not silently merge.
- **Project skills / conventions in this repo:** `rtl-aware-development` (logical CSS, `dir="auto"`/`<bdi>`, direction-aware scrolling/keyboard, RTL/LTR test matrix) and `focus-states` (visible focus ring, roving focus, overlay focus restore, selection ≠ focus, High Contrast) inform UI/QoL requirements; `focus-states` is written for web/DOM surfaces while `packages/desktop` is Rune, so its interaction principles apply to the Rune UI semantics rather than as DOM CSS rules. `upstream-sync` records fork flow: `origin` = `KerongWong/opencode`, `upstream` = `anomalyco/opencode`, `dev` mirrors upstream, work stays on `workspace-registry-v2`; old `workspace-registry` branch is read-only reference. `unit-tests` and project AGENTS rules reinforce no new automated tests under `packages/desktop` and no direct `tsc`.

## Current State

- **Milestone v1.0 Custom Sidebar Core shipped 2026-12-29** (5 phases, 6 plans, 14 tasks); archives under `.planning/milestones/v1.0-*` and `.planning/MILESTONES.md`.
- All five phase VERIFICATION reports passed; milestone audit status `tech_debt` (no critical blockers; documented advisories/deferred items in `.planning/v1.0-MILESTONE-AUDIT.md`).
- Working tree retains uncommitted 04-02 source changes (`state.rs`/`lib.rs`/`row_view.rs`), quick task 261229-w80 changes (`view.rs`/`lib.rs`), and planning/evidence artifacts; no git commits/tags were created.
- Quick task `261229-w80` (2026-12-29): removed the A-1 open-tabs strip and its focus/nav entries; rebuilt the isolated local Windows installer (`packages/desktop/dist/windows-local/OpenCode-Rune-2.6.7-windows-x64-setup.exe`, SHA-256 `1be5c9fe8c200aa2c94a3d7783ea7ab46797b05ef93c0c90b0232d99c84053ec`).
- Open tech debt/advisories: 04 review WR-01..WR-06/IN-01/IN-02/IN-04; manual real-host items pending (Web Windows/wasm path limitation, attended browser/visual/HIST live flows, `BootedDirty`, IN-03 late-growth auto-retry).

## Next Milestone Goals

- To be defined with `/gsd-new-milestone`; open tech debt and deferred v2 scope (`@` short paths, add-after-auto-open, waterline, availability probe) require explicit prioritization.

## Constraints

- **Tech stack / architecture:** independent Rust feature crate `packages/desktop/features/workspace-registry` (`opencode-feature-workspace-registry`) with `#![forbid(unsafe_code)]`, zero cross-feature dependencies, single file ≤800 lines; runtime state in `opencode_kernel::StateSlots`, no new `struct App` fields; thin adapters under `apps/desktop/src` implement object-safe `WorkspaceRegistryHost`; core file changes limited to registration, dispatch, setting item, and i18n increments; do not copy/fork official `shell/navigation` list, session row, status derivation, modal, or routing code into the feature.
- **Compatibility / isolation:** default off; when "Custom sidebar" is not selected there must be zero Registry storage reads/writes and no UI/behavior change; only setting change is SET-02 adding `newNavigation.mode = "registry"`; Registry mutations write only the independent document; do not touch `packages/core`, Protocol, Server, TUI, model prompt input, or pinned `anomalyco/rune`; no new third-party dependencies in the core crate; feature depends only on existing kernel/platform/kit/ui layer crates.
- **Data ownership:** Registry storage uses `opencode_platform::storage` / host read-write on `opencode.global.dat`; per-scope hydration `Waiting → Booted → BootedDirty → Ready` (writes only when ready and `persists()`; early mutations mark dirty and write once after ready; non-persistent/fixture hosts never write real storage); never write `project.name` / `project.icon`; never modify official Project/session DB; write storage only when a value actually changes; do not promise detection/rollback of unobservable async disk write failures.
- **Performance:** no whole-sidebar recompute on every streaming change; per-row/input stamp or memo isolation; bounded recyclable caches; no persistent high-cost effects; no extra polling/wakeups when idle; no unbounded fields on hot structures.
- **Accessibility / theming / i18n:** keyboard operable with visible focus; correct semantic roles and accessible names; color never sole information; semantic theme tokens only (no hardcoded colors); light/dark/high-contrast; reduced motion; RTL/LTR correct (title/content auto direction, path LTR semantics); en base + zh keys in `crates/opencode-i18n/locales/rune`; no hardcoded Chinese in components; official copy/revert copy keys unchanged.
- **Verification:** `packages/desktop` adds no automated tests; verify only via build, `--fixture`/Story, live interaction, real-host manual observation; three evidence classes kept separate; real native SQLite restart, Web localStorage reload, and server scope isolation must have real-host acceptance records; `requirement-v2.md`, `requirement.md`, and reference images stay unmodified; neutral paths in docs/tests/Story, no personal directories, real session IDs, credentials, tailnet hostnames, or personal paths in logs/diagnostics.

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Approach B staged slices (Slice 0 → 1 → 2 core → 4) | User selected full staged plan; each slice buildable/verifiable with Story + real-host gate | ✓ Delivered v1.0 |
| Locked ADR: remove no-op / orphan expanded key | Resolves SPEC contradiction and `model.rs::remove` cleaning orphan keys; outranks SPEC baseline | ✓ Locked (see `<decisions>`) |
| CR-01: D2–D5 deferrals govern this round | User-approved conflict resolution; deferred items recorded as v2, not mapped to current phases | ✓ Locked (see `<decisions>`) |
| CR-02: waterline attention-lift boundary `index < 50` | User-approved requirement-v2 correction over old `index <= 50`; applies when deferred UI-05 is restored | ✓ Locked (see `<decisions>`) |
| CR-03: HIST-01..05 regression-verify-only | User-approved; official Rune already provides copy/fork/revert/undo — verify and prevent regression, do not reimplement | ✓ Locked (see `<decisions>`) |
| A-1 Open tabs strip exception | Approved with staged design; keeps open drafts/multi-tabs visible/switchable in custom list; revises REG-05/UI-01 empty state | ✓ Superseded by quick task 261229-w80 (removed strip; workspace tree only) |
| P1 / D6: existing `StoragePort` + explicit per-scope hydration gate | `StoragePort::write_json` returns `()`; no unobservable disk-failure promise | ✓ Approved |
| P2 / D7: official read-only status projection | Avoids duplicating official status derivation in feature; feature only maps STAT priority/icons/time | ✓ Approved |
| Evidence classes: model/Story, build/check, real host | Verification discipline from requirement-v2 §6.2 and live baseline; prevents Story/build masquerading as real-host proof | ✓ Delivered v1.0 (documented pending limits) |

<decisions>
## Locked Decisions

### ADR-阶段1-移除-noop-与孤立-expanded-key (LOCKED)
- **Status:** locked
- **Source:** `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md`
- **Rule (verbatim):** 仅对存在的可见记录（`removedAt` 为空）首次有效移除才设置 `removedAt`、删除该目录自身 `expanded` key、返回 changed 并写入；重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（含存在孤立 `expanded` key）全部完全 no-op：不修改时间戳或任何 key、不返回 changed、不写存储。
- **Clarifications:** Only first valid removal of an existing visible record (`removedAt` null) sets `removedAt`, deletes that directory's own `expanded` key, returns changed, and writes storage. Repeated removal of an already removed record, unregistrable path (empty/whitespace/relative), and no matching record (including when an orphan `expanded` key exists) are fully no-op: no timestamp or key changes, no changed result, no write. Ordinary `remove` never cleans orphan `expanded` keys; it only clears the effectively removed record's own `expanded` key. No orphan-key cleanup/maintenance API or UI is added this phase; orphan-key cleanup is listed as a possible future maintenance fix under Deferred.
- **Scope:** workspace registry; `expanded` key; `remove()`; `removedAt`; no-op semantics; persistence.
- **Why locked:** resolves the SPEC contradiction between "remove no-op" and "`remove()` also cleans collapse key"; cannot be auto-overridden (ADR outranks SPEC baseline).

### Approved conflict resolutions (LOCKED for this round)
- **CR-01 (D2–D5 deferrals):** The deferral decisions in `docs/designs/workspace-registry-v2-staged-implementation.md` govern this round. `@` short paths (MENT-01..08 / A8, including original `REQ-file-mention-short-path`), add-after-auto-open (UI-06 / A10, including `REQ-add-open-auto-flow` and `REQ-add-open-state-machine`), session waterline (UI-05 / A11), and directory availability probe/unavailable state (REG-10 / A11) are out of the current round and recorded as deferred/v2 requirements, not mapped to current phases. Slice 0, Slice 1 (settings/nav/sidebar/persistence), Slice 2 core (sessions/status/time), and Slice 4 (retained-scope acceptance/HIST regression/evidence) remain the current delivery scope.
- **CR-02 (waterline boundary):** Waterline attention-lift boundary uses requirement-v2 UI-05's 0-based `index < 50` (the old branch's `index <= 50` is a boundary deviation). Applies to the deferred UI-05 specification when it is restored; recorded here as the resolved variant.
- **CR-03 (HIST semantics):** Copy/undo uses requirement-v2 HIST-01..05 regression-verify-only semantics over the existing official capability; no second copy/undo implementation is added. The original `REQ-message-copy-undo` is traced to HIST-01..05.

</decisions>

---

*Last updated: 2026-12-29 after v1.0 milestone and quick task 261229-w80*
