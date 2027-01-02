# OpenCode Workspace Registry v2

## What This Is

A personal fork of OpenCode Desktop (OpenCode Rune, `packages/desktop`) that adds a default-off, isolated **Custom sidebar / 自定义侧边栏** layout mode. In that mode only the official sidebar's list content area is replaced by an explicit local workspace registry keyed by normalized directory, so the same Git repository cloned into different local folders appears as separate workspace rows with local-only rename, remove/restore, ordering, collapse/scroll persistence, quick draft creation, session status/relative time, session waterline/Show more, read-only directory availability with unavailable-row state, add/restore auto-open, independent orphan `expanded` maintenance, and official session copy/revert regression coverage. Nothing is changed in official Projects, session data, `packages/core`, Protocol, Server, or TUI, and the feature is isolated to keep upstream `dev` sync conflicts minimal.

**Target runtime:** OpenCode Rune / desktop (`packages/desktop`), including native (SQLite) and Web (localStorage) hosts.

**Developer-facing success metric:** workspace registry v2 requirements are implemented and verified on the real host.

## Core Value

Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state (title, order, removal, collapse, scroll) lives only in its own per-server-scope Registry document, while official projects, sessions, model input, and storage stay untouched.

<details>
<summary>✅ Shipped milestone: v1.1 Workspace Registry v2 收尾 (2027-01-02)</summary>

**Goal:** Closed out Workspace Registry v2 by delivering the four retained deferred capabilities (UI-05 waterline, UI-06 add-after-auto-open, REG-10 directory availability, and independent orphan `expanded` maintenance) under the Locked ADR, resolving all open Phase 04 review findings plus carried scroll/helper debt, completing bounded `BootedDirty`/Web/platform evaluations, and running separated real-host and human-attended acceptance.

**Target features delivered:**
- UI-05 session waterline (CR-02): 5 initial sessions, Show more +5, show all when remaining `<= 5` and hide button, auto-lift for `working`/`approval`/`input`/currently selected sessions at 0-based `index < 50` (`unread`/`failed`/`idle` do not lift), memory-only baseline `max(5, required)` derived from all loaded row sessions, fold reset without immediate re-lift, no Show less, zero persistence writes — Phases 9, 12
- UI-06 / A10 add-after-auto-open: explicit pure `idle → awaiting → opening / failed` state machine (`step` returns effects; `attempt` staleness, rapid consecutive add invalidation, `disposed` cleanup, 10s silent non-blocking timeout/open-failure, no error dialog), waiting for row session data ready then opening most recent session or official `open_draft_in` new draft with input focus — Phase 10
- REG-10 directory availability: read-only first-load/reconnect probe per row (local + remote server file-list API; bounded concurrency/cancellation, stale-scope results discarded, no re-probe on incremental events), missing/renamed rows kept and showing `Folder unavailable / 目录不可用` with expand disabled (`open = expanded && !unavailable`) and menu/drag/rename/remove retained, no path auto-follow or silent disappearance, plus restored deferred REG-10-linked clauses — Phase 8
- Independent orphan `expanded` key maintenance: feature-local maintenance API and UI entry that cleans only genuinely orphaned keys; ordinary `remove` Locked ADR no-op semantics and own-key-only clearing unchanged — Phase 11
- Tech debt & review cleanup: Phase 04 WR-01..WR-06 / IN-01..IN-04, `ScrollState` explicit machine and two-phase `after_stream`, remaining unused helpers, and review-disposition/`04-UAT.md`/gate bookkeeping reconciliation — Phases 6, 7, 11, 12
- Evaluations and layered acceptance: `BootedDirty`, Web Phase 4, and `HostPlatform` evaluations documented with separated evidence classes; 26 human-attended rows remain pending in `12-HUMAN-ATTENDED-CHECKLIST.md` — Phase 12

**Closed / won't do (condition not met):** `@` reference short paths (MENT-01..08 / A8) — pinned Rune `591bc516` spike `261230-jnp` proved no per-pill display-label/help API exists and length-changing replacements drop pill chip/icon/style (`rune-edit/src/display.rs:404-407`); recorded with blocker reason in Out of Scope, excluded from v1.1 implementation requirements/phases. Phase numbering continues at Phase 6 (no reset). Git rule: per global `AGENTS.md`, no `git add`/`git commit` during this workflow unless separately and explicitly authorized by the user; all artifacts remain in the working tree.

</details>

## Requirements

### Validated

- ✓ Isolated, buildable feature crate `opencode-feature-workspace-registry` with registry model, directory normalization, tolerant decoding, locked remove no-op semantics, and registered `Workspaces/Registry` Story — v1.0
- ✓ Default-off "Custom sidebar" layout mode, third settings card, search/persistence, official shell reuse, `NavSurface::Registry` navigation contract, A-1 Open tabs strip, and thin `WorkspaceRegistryHost` adapter — v1.0
- ✓ Registry sidebar: workspace rows, add/rename/remove/restore dialogs, drag sort, scroll/collapse persistence, quick new draft, per-scope storage isolation, and the early real-host persistence gate — v1.0
- ✓ Session projection (exact-directory root sessions), event refresh, official read-only status projection, status icons, and relative time — v1.0
- ✓ Retained-scope acceptance, HIST-01..05 regression-only verification over existing official copy/revert, and three-class evidence archive — v1.0
- ✓ Phase 6 tech-debt cleanup: session cache/focus extraction (`session_cache.rs`/`focus.rs`), ordered bounded cache/tombstone eviction, WR-05 expanded reload seam, WR-06 sync-guard cleanup, WR-04 zero-bump logical focus restore, WR-02 `form.created`/child-activity bridge, IN-02 shared mute-mask projection, IN-03 exact focus-key equality; 04-WR-01 `skipped` (`261229-w80`), 04-WR-02..06 / IN-02 / IN-03 `fixed` — Phase 6
- ✓ Phase 7 seam foundation: explicit pure `ScrollState` step machine with bounded `DC-14` Option A retry, two-phase `after_stream` scheduler, exhaustive `DialogState` helpers, and candidate-clone `apply_change` seam; `04-IN-04`/`03-IN-02`/`03-IN-03` closed `fixed` on real-host pass (`DBT-01`) — Phase 7
- ✓ Phase 9 UI-05 session waterline: memory-only per-scope `waterlines` in `ScopeState`, 5/+5/tail-show-all `Show more` with `N = total - effective` (DC-13), CR-02 `index < 50` attention/selection auto-lift, fold/lifecycle reset, consistent slice/nav/focus consumers, Story variant 9; human visual/keyboard and real-host lift observations deferred to Phase 12 ACC-02..05 — Phase 9
- ✓ Phase 8 REG-10 directory availability: read-only R-LOC `/api/fs/list` probe on first `Ready`/reconnect/scope re-entry/add, K=4 single-flight workers, tagged-404 unavailable classification with conservative inconclusive fallback, single `open = expanded && !unavailable` predicate, localized unavailable-row UI/a11y/menu/drag/rename/remove and quick-new disable, reconnect probe/reload split, Story variant 8 — Phase 8 (current-binary runtime re-probe pending W5)
- ✓ Phase 10 UI-06 add-after-auto-open: pure `transition_add_open` state machine (idle/awaiting/opening/failed) with explicit effects, Driver-A one-shot session fetch, truthful bool open dispatch, 10s logical deadline, rapid-add invalidation, intent-baseline cancellation, lifecycle disposal and anti-draft-hijack guards, Story variant 10 — Phase 10 (human focus/timeout rows pending ACC-02..05)
- ✓ Phase 11 independent orphan `expanded` maintenance: Definition A pre-`registrable` raw protection, pure count/removal preserving entries/removedAt/scrollTop/version, dedicated `Phase::Ready` single-write gate, footer entry reachable at 0 rows with disabled reason, confirmation dialog/focus helpers, Story variant 11; ordinary `remove` Locked ADR unchanged — Phase 11 (ORM-07/ORM-09 human rows pending)
- ✓ Phase 12 bounded evaluations and acceptance: `DC-27` BootedDirty promotion write-skip, `DC-15` Option B `platform_mismatch_entries` non-truncating write gate across all four whole-document write points, EVL-01/EVL-02/EVL-03 dated records, 61-requirement evidence-classed acceptance matrix, 26-row human-attendance checklist, ACC-06 single-owner bookkeeping reconciliation — Phase 12 (EVL-02 Web browser rows blocked; 12 requirements partial pending human verification)

### Active

(None — v1.1 shipped 2027-01-02; next milestone requirements are defined by `/gsd-new-milestone`. Residual human-attended verification remains explicitly pending under `.planning/milestones/v1.1-phases/12-owner/12-HUMAN-ATTENDED-CHECKLIST.md` and backlog phases `999.1`–`999.21`.)

### Out of Scope

- **`@` reference short paths — Closed / won't do (blocked by pinned Rune `591bc516`):** MENT-01..08 / A8 (original `REQ-file-mention-short-path`); spike `261230-jnp` proved pinned Rune lacks per-pill display-label and per-pill help/title APIs and `display_pills` drops length-changing pill ranges (`rune-edit/src/display.rs:404-407`), losing pill chip/icon/style and violating MENT-02/03. Excluded from v1.1 implementation; requires an upstream Rune capability and separate approved project.
- **Orphan cleanup inside ordinary `remove`:** still forbidden by Locked ADR — ordinary `remove` only sets `removedAt` and deletes the first-validly-removed record's own `expanded` key, with all no-op cases leaving timestamps/keys/storage untouched. Orphan cleanup in v1.1 is strictly an independent maintenance operation.
- **Reintroducing A-1 Open tabs flat strip, Show less button, persisted waterline, or waterline persistence:** A-1 strip superseded by quick task `261229-w80` (workspace tree only); UI-05 explicitly forbids Show less and persistence; CR-02 fixes lift boundary at `index < 50`.
- **Explicitly excluded (from requirement-v2 §3.2 and governing design):**
  - Literal Psychoscript JS plugin or new `contract.json` engine node — "plugin-like" means isolated Rust feature crate
  - Any change to official Tabs/Sessions behavior, Project identity/merging, `usedProjectIDs` / `closedProjectIDs` / project hide state machine
  - Deleting or modifying directories, session history, server Project rows, database schema; new server/protocol/core fields; changing model-visible input
  - Migration of old Electron `drafts.sqlite` or `workspace-sidebar-ui.v1` data
  - `Ungrouped`/fallback groups, deriving rows from session history or git worktrees, auto-following directory rename
  - Cold-start auto-open at app launch (distinct from user-initiated UI-06 add-after-auto-open), global workspace disambiguation, cursor pagination, subdirectory sessions listed/grouped under parent workspace rows (UI-03 row membership stays exact-directory root sessions)
  - New automated tests under `packages/desktop`; independent channel packaging (`projects` / `test`); new third-party dependencies in the core crate; modifying the pinned `anomalyco/rune` version
  - Rewriting `requirement.md`, `requirement-v2.md`, or the reference images

## Context

- **Governing design:** `docs/designs/workspace-registry-v2-staged-implementation.md` (Approach B staged slices; P1/D6 hydration gate; P2/D7 official read-only status projection; D2–D5 deferrals — in v1.1, D3 UI-06, D4 UI-05, and D5 REG-10 plus orphan maintenance are restored, while D2 `@` short paths are closed/blocked on pinned Rune; approved exception A-1 Open tabs strip superseded by `261229-w80`). Behavior baseline: `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` (never modified).
- **Current branch baseline:** `workspace-registry-v2` implements milestone v1.1 (shipped 2027-01-02): isolated feature crate with session cache/focus extraction, explicit `ScrollState` + two-phase `after_stream`, REG-10 availability probing, UI-05 waterline/Show more, UI-06 add-after-auto-open driver, independent orphan `expanded` maintenance, and Phase 12 evaluations/acceptance. v1.0 shipped 2026-12-29 (isolated crate, default-off mode, sidebar interactions/persistence, Phase 4 session projection/status/time, Phase 5 acceptance/HIST regression). All seven v1.1 phase VERIFICATION reports passed at audit; milestone audit status `tech_debt` (49/61 requirements satisfied, 12 partial human-pending, 0 blockers). Historical `docs/changes/20261223-workspace-registry-v2-remake/` phase docs, the old Electron `workspace-registry` branch, and `../deepseek-harness` remain references only.
- **Relevant explicit contract revision (superseded):** A-1 Open tabs strip — was a compact strip at the top of the Registry list area; it displaced the workspace tree on an empty registry and did not match `requirement.md`/reference images. Quick task `261229-w80` (2026-12-29) removed it from the custom sidebar; the custom list now renders only the registered workspace → session tree (empty state + `Add local folder` directly visible).
- **Real-host persistence baseline:** isolated `RUNE_DIRS_ROOT` scratch root with neutral directories; native database `<data>/opencode.sqlite`, `state` table primary key `(name, key)`; Registry namespace `name='opencode.global.dat'`, local key `workspace-registry.v1`, non-local key `'<scope>' || char(0) || 'workspace-registry.v1'`; Web key `opencode.global.dat:<key>`. Write-behind coalesces ~2 s; native must exit completely to flush, Web flushes on `pagehide`/`visibilitychange`; no-change checks compare `updated_at`/`value` after the previous write settles. Scroll acceptance requires enough neutral temp directories to make the list actually scroll.
- **Evidence discipline:** three evidence classes — model/Story evidence (`Workspaces/Registry` fixture in-memory), build/check evidence (`cargo build -p opencode-desktop`, feature clippy, `pwsh scripts/web.ps1 -Check`, `pwsh scripts/guardrails.ps1`), real-host evidence (native SQLite exit/restart, Web localStorage reload, real local + distinct non-local server scope). Never upgrade one class into another; Story/build results must not fill real-host observation records.
- **Known limitations (v1):** no `fs.realpath`; symlink aliases, Windows 8.3 short names, and case-insensitive filesystem aliases may register as two rows — document, do not silently merge.
- **Project skills / conventions in this repo:** `rtl-aware-development` (logical CSS, `dir="auto"`/`<bdi>`, direction-aware scrolling/keyboard, RTL/LTR test matrix) and `focus-states` (visible focus ring, roving focus, overlay focus restore, selection ≠ focus, High Contrast) inform UI/QoL requirements; `focus-states` is written for web/DOM surfaces while `packages/desktop` is Rune, so its interaction principles apply to the Rune UI semantics rather than as DOM CSS rules. `upstream-sync` records fork flow: `origin` = `KerongWong/opencode`, `upstream` = `anomalyco/opencode`, `dev` mirrors upstream, work stays on `workspace-registry-v2`; old `workspace-registry` branch is read-only reference. `unit-tests` and project AGENTS rules reinforce no new automated tests under `packages/desktop` and no direct `tsc`.

## Current State

- **Milestone v1.1 Workspace Registry v2 收尾 shipped 2027-01-02** (7 phases, 38 plans, 86 tasks); archives under `.planning/milestones/v1.1-*` (including `v1.1-phases/`) and `.planning/MILESTONES.md`. Milestone audit status `tech_debt`: 7/7 phases passed, 49/61 requirements satisfied, 12 partial pending human-attended verification, 0 unsatisfied/orphaned; integration 18/18, flows 10/10.
- **Milestone v1.0 Custom Sidebar Core shipped 2026-12-29** (5 phases, 6 plans, 14 tasks); archives under `.planning/milestones/v1.0-*` (including `v1.0-phases/`). Both audits archived at `.planning/milestones/v1.0-MILESTONE-AUDIT.md` and `.planning/milestones/v1.1-MILESTONE-AUDIT.md`; `.planning/phases/` is currently empty.
- v1.1 shipped capabilities: session cache/focus extraction and zero-bump steady-state polling; explicit `ScrollState` + two-phase `after_stream` seam; REG-10 read-only directory availability probe and unavailable-row UX; UI-05 memory-only session waterline/Show more; UI-06 add/restore auto-open state machine and driver; independent orphan `expanded` maintenance API/UI; bounded `BootedDirty`/Web Phase 4/`HostPlatform` evaluations; evidence-classed acceptance matrix and explicit human-attendance boundary.
- Human-attended boundary remains open: 26 rows in `.planning/milestones/v1.1-phases/12-owner/12-HUMAN-ATTENDED-CHECKLIST.md` stay `pending (manual/human-attended)`; the 12 partial requirements are `WAT-06`, `WAT-07`, `WAT-08`, `WAT-09`, `WAT-10`, `WAT-12`, `ORM-07`, `ORM-09`, `ACC-02`, `ACC-03`, `ACC-04`, `ACC-05`.
- Accepted v1.1 tech debt: integration warnings W1–W8, open review dispositions (Phases 06/08/09/11), frontmatter/body `human_needed` mismatches (Phases 08–12), evidence binding drift (pre-fix binary `a25fac7d...` vs current `c945785b...`), documentation drift, EVL-02 Web browser rows blocked by missing `pwsh`/`wasm-bindgen 0.2.129`/`target/web`; tracked in backlog phases `999.1`–`999.21` and `12-HUMAN-ATTENDED-CHECKLIST.md`.
- Git state: branch `workspace-registry-v2` at HEAD `1d67a967`; all v1.1 planning/artifact changes remain uncommitted in the working tree per project no-`git add`/no-`git commit` rule; no commit or tag was created for the v1.1 close.
- Quick task `261229-w80` (2026-12-29): removed the A-1 open-tabs strip and its focus/nav entries (custom list renders only registered workspaces and nested sessions); rebuilt the isolated local Windows installer (`packages/desktop/dist/windows-local/OpenCode-Rune-2.6.7-windows-x64-setup.exe`, SHA-256 `1be5c9fe8c200aa2c94a3d7783ea7ab46797b05ef93c0c90b0232d99c84053ec`).

## Next Milestone Goals

- No post-v1.1 milestone is defined yet; start `/gsd-new-milestone` to establish goals and fresh requirements. Residual human-attended acceptance and deferred items in backlog (`999.1`–`999.21`) remain explicitly open under their own gates and are not new feature scope.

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
| Phase 6 session/focus module split & zero-bump focus polling | Extract `session_cache.rs` and `focus.rs` (all touched files <=760 lines); focus restore reads `tx.clock()`/`tx.input_waiting()` and writes slot only when `next != before`; `poll` steps focus on real frame `tx` while `prepare(host, now)` runs focus-free host steps only (no effects dropped on throwaway `Tx`) | ✓ Phase 6 verified (passed) |
| Phase 6 bounded eviction & event bridge contract | Tombstones evict oldest epoch; `row_index` rebuilt from rendered `grouped` rows preserving recency `seq` and assigning new `seq` by ascending activity; directory LRU trims only non-protected non-`Requested` candidates to 224 matching `directory_trim_needed`; `form.created` sid from `data.form.sessionID` ignoring `""`/`global`; only Activity maps child→root via `root_of`; shared `RegistryStatusCandidates::project` mute mask | ✓ Phase 6 verified (passed) |
| Phase 7 `DC-14` Option A `ScrollState` machine & two-stage scheduler | Explicit enum + pure `scroll_step` (`scroll.rs`); `RESTORE_EPS = 0.5` only for landed/max while user `Direct`/`Momentum` persist uses exact `offset != state.saved`; `after_stream` (`DERIVE_TIMELINE` `.after_all(&["tick.stream", "jobs.poll"])`) runs `flush_loads` → `sync_spelling` → `scroll::drain` once per frame on real `tx`; `poll` keeps hydration/focus on real `tx`; `DialogState` 7 exhaustive non-`_` helpers; `apply_change`/`register_in` candidate-clone pre-fold `machine_saved` with `!changed` zero-write early return | ✓ Phase 7 verified (passed, `DBT-01` complete, real-host A/B/C pass) |
| Phase 9 UI-05 waterline contract | Memory-only per-scope `waterlines` in `ScopeState` (never in `to_json`/`PartialEq`); `effective = min(total, max(5, stored, required))`; lift for `working`/`approval`/`input`/selected at `index < 50`; `Show more` +5/tail-show-all with `N = total - effective`, `DC-18` rendered-slice consumers, `DC-19` focus contract, zero Registry writes | ✓ Phase 9 verified (passed; 4 human-attendance rows deferred to Phase 12 ACC-02..05) |
| Phase 8 REG-10 availability probe contract | Read-only R-LOC `/api/fs/list` under one fixed cached server base location `L`, explicit absolute row path; K=4 single-flight workers, stale scope/generation/epoch discard, only tagged 404 `FileNotFoundError` marks `Unavailable`, conservative inconclusive preserves prior; no re-probe on incremental events; single `open = expanded && !unavailable` predicate across all consumers | ✓ Phase 8 verified (passed; W1/W7 debt recorded) |
| Phase 10 UI-06 add-after-auto-open contract | Pure `transition_add_open` (idle/awaiting/opening/failed) with explicit effects; Driver-A one-shot session fetch, truthful bool open acceptance, 10s logical deadline, rapid-add invalidation, intent-baseline cancellation, lifecycle disposal, no Toast/dialog effects | ✓ Phase 10 verified (passed; human focus/timeout rows pending ACC-02..05) |
| Phase 11 orphan `expanded` maintenance contract | Definition A pre-`registrable` raw protection plus live entries; dedicated `Phase::Ready` single-write API; footer entry reachable at 0 rows, disabled with localized reason when 0 orphans/preconditions fail; `DialogState::MaintainExpanded`; ordinary `remove` Locked ADR unchanged | ✓ Phase 11 verified (passed; ORM-07/ORM-09 human rows pending) |
| Phase 12 evaluations and acceptance boundary | `DC-27` BootedDirty promotion write-skip; `DC-15` Option B `platform_mismatch_entries` blocks all four whole-document writes; EVL-01/02/03 dated records; `App::attended()` is storage-write permission only; evidence classes kept separate with 26 human rows pending; ACC-06 single-owner reconciliation | ✓ Phase 12 verified at audit (passed; 12 requirements partial human-pending; EVL-02 browser blocked) |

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
- **CR-01 (D2–D5 deferrals):** The deferral decisions in `docs/designs/workspace-registry-v2-staged-implementation.md` govern this round. `@` short paths (MENT-01..08 / A8, including original `REQ-file-mention-short-path`) were deferred by D2 but are now **closed / won't do** after the pinned Rune spike 261230-jnp; add-after-auto-open (UI-06 / A10, including `REQ-add-open-auto-flow` and `REQ-add-open-state-machine`), session waterline (UI-05 / A11), and directory availability probe/unavailable state (REG-10 / A11) remain out of the current round and recorded as deferred/v2 requirements, not mapped to current phases. Slice 0, Slice 1 (settings/nav/sidebar/persistence), Slice 2 core (sessions/status/time), and Slice 4 (retained-scope acceptance/HIST regression/evidence) remain the current delivery scope.
  - **Scope supersession note (v1.1, 2026-12-30):** "Current round" above means v1.0. In v1.1 the user explicitly restores UI-06, UI-05, and REG-10 (with CR-02 `index < 50` still governing UI-05) and separately authorizes an independent orphan `expanded` maintenance API/UI entry outside ordinary `remove`. `@` short paths remain Closed / won't do under pinned Rune `591bc516`. The Locked ADR rule itself (ordinary `remove` no-op semantics and own-key-only clearing) is unchanged.
- **CR-02 (waterline boundary):** Waterline attention-lift boundary uses requirement-v2 UI-05's 0-based `index < 50` (the old branch's `index <= 50` is a boundary deviation). Applies to the deferred UI-05 specification when it is restored; recorded here as the resolved variant.
- **CR-03 (HIST semantics):** Copy/undo uses requirement-v2 HIST-01..05 regression-verify-only semantics over the existing official capability; no second copy/undo implementation is added. The original `REQ-message-copy-undo` is traced to HIST-01..05.

</decisions>

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---

*Last updated: 2027-01-02 after v1.1 milestone*
