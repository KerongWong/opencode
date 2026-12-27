<user_constraints>

> **Update (2026-12-27, Phase 3 gate §6):** Subsequent agent-driven real-host observations changed some environment facts in this pre-extension research: `wasm-bindgen-cli 0.2.129` was installed, `packages/desktop/target/web` was built and served, Web local-scope localStorage reload/scroll/fold/rename/remove/mode-off were observed with neutral POSIX fixtures, the Windows/wasm `HostPlatform::current()` fallback path rejection was actually reproduced, native local + distinct non-local HTTP server scope isolation was observed (`opencode serve` on port 8799), native mode-off rows remained unchanged, and the native 1000px narrow path was observed. Still pending/blocked: Web non-local scope switching, full visual/theme/RTL/narrow/reduced-motion matrix, remaining no-op/focus/reachability/quick-new checks, Phase 4 execution/verification, and full Phase 3/5 sign-off. Cite `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` §6 and keep evidence classes separate. Statements below about "Web blocked/missing wasm-bindgen" describe the earlier probe only and are superseded by §6 for environment status while retaining the platform caveat.
## User Constraints (from 05-CONTEXT.md)

### Locked Decisions

#### Acceptance scope and evidence
- Build the retained-scope acceptance matrix from the requirement-v2 §6.1 scenarios A1–A7, A9, A12–A14, A11 fold/scroll part, and A-1, mapping every row to observed evidence or an explicit pending/blocked status; never infer a pass from a different evidence class.
- Evidence classes stay strictly separated: model/Story observations (`Workspaces/Registry`, `persists() == false`), build/check observations (feature/desktop cargo checks, feature clippy, desktop build, guardrails, `web.ps1 -Check` diagnostic), code audit, and real-host observations (native SQLite full-exit/restart, served Web localStorage reload, real local + distinct non-local server scope, live pointer/keyboard/focus/theme/RTL/narrow/reduced-motion matrix).
- Phase 3 `03-REAL-HOST-GATE.md` observations already recorded (including the extended agent-driven native session) may be referenced with their exact caveats; items still pending/blocked (Web served localStorage, non-local scope isolation, full visual/theme/RTL/narrow/reduced-motion matrix, remaining no-op/focus/reachability checks) stay pending/blocked. No evidence class is upgraded.

#### HIST-01..05 regression-only verification
- Treat official Rune message menu / message actions (`Copy message`, `Fork from here`, `Revert to here` / `Undo`) and message bottom actions as existing official functionality. Verify behavior completeness and no regression with Custom sidebar enabled/disabled; do not add a second copy/undo implementation, do not port the historical branch implementation, and do not introduce new dependencies/tests/i18n keys.
- Verify user and assistant copy content completeness (user includes full `@path`, assistant text portion), lightweight success feedback and empty-message guard; fork boundary/context and parent/child/busy restrictions; revert/Undo behavior including draft restore and focus, snapshot-enabled Git file restore versus non-Git/non-snapshot message/draft-only limitation, failure/timeout UI restoration, in-progress disable, and sub-session fork/revert restrictions.
- Where official flow behavior can only be confirmed on a real host or by live UI interaction, record code-audit findings separately and mark live/real-host acceptance as pending rather than claiming a live pass without observation.

#### Isolation, hygiene, and deferred record
- Verify with Custom sidebar off: zero Registry storage reads/writes and no UI/behavior changes; official Tabs/Sessions/Projects and HIST flows remain unchanged; the custom sidebar does not bypass or break official actions.
- Run build/check verification: `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline`, `cargo check -p opencode-desktop --offline`, `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`, `cargo build -p opencode-desktop --offline`, `pwsh scripts/guardrails.ps1`, and `pwsh scripts/web.ps1 -Check` as diagnostic only (no toolchain install; Web served bundle remains blocked/pending).
- Privacy/hygiene: neutral fixture paths and titles only (e.g. `D:/work/alpha`, `/work/alpha`); no personal directories, usernames, hostnames, real session IDs, credentials, tokens, or large private logs in docs/Story/evidence; no automated tests under `packages/desktop`; no production-code changes unless a clear regression is found and explicitly scoped; no new App fields/dependencies/Cargo/core/protocol/server/TUI/pinned Rune changes.

#### Baseline, dependency and audit constraints
- Phase 5 depends on Phases 1–4 and is an acceptance/regression phase: Phase 4 code execution and verification remain a prerequisite before final retained-scope sign-off; if Phase 4 is not yet executed, the plan records that blocker and keeps affected retained rows pending rather than marking them passed.
- Preserve Phase 1–3 persisted semantics/documents/hydration/dialog/scroll behavior; known `03-REVIEW` IN-02/IN-03 carryovers remain listed as non-blocking unless the acceptance audit observes a real defect.
- The output is an evidence archive/acceptance report and HIST regression record, not new product behavior; deferred items are recorded as not delivered.

### the agent's Discretion
From 05-DISCUSSION-LOG.md: "Exact matrix/table layout, evidence reference wording, and command execution order within Phase 5 documentation; official implementation file audit paths and observation grouping." [VERIFIED: .planning/phases/05-retained-scope-acceptance-hist-regression/05-DISCUSSION-LOG.md:23-25]

### Deferred Ideas (OUT OF SCOPE)
None new within Phase 5; deferred items A8/MENT, A10/UI-06, UI-05 waterline, REG-10 availability probe, and orphan expanded-key maintenance remain out of scope and are recorded in `TODOS.md` / `STATE.md`. [VERIFIED: .planning/phases/05-retained-scope-acceptance-hist-regression/05-CONTEXT.md:68-72]
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| HIST-01 | Official message menu / message actions and bottom actions already exist; verify completeness and no custom-sidebar regression; do not build a second copy/undo implementation. | Official implementation audited in `features/history/src/{rewind,fork}`, `crates/session-view/src/timeline/{parts,parts_ui,tail/settled}.rs`, `apps/desktop/src/{session/timeline/{rewind,fork},shell/menus/popup/context}.rs`; Registry feature has no rewind/fork/copy code; sidebar dispatch only replaces list content. |
| HIST-02 | User and assistant copy complete readable text (user includes full `@path`, assistant text parts), lightweight feedback, empty-message disabled/no anomalous content. | `message_items`/`run_message_item` (`copy`), `message_body`/`reply_body`, `has_copyable_message_text`/`copyable_message_text`, bottom hover Copy buttons + `copied` tick + live-region announcement; menu Copy feedback nuance recorded as open question. |
| HIST-03 | Fork from specified user-message boundary inherits context up to boundary; official child/parent/busy restrictions. | `fork_target`/`create_fixture_fork`, `is_root_session`, `can_fork_session`, runtime fork machine one-at-a-time + 30 s timeout; menu items omit fork/revert on sub-sessions and disable on rewind busy. |
| HIST-04 | Latest-message Undo withdraws message and later messages, restores prompt (text, pills, attachments, references) to draft and focus; Revert to here on earlier message sets boundary; snapshot-enabled local Git restores files; non-Git/non-snapshot only messages/draft with explicit limitation. | `rewind_to`, `draft_from_message_with`/`restore_pills`, `apply_draft` focus path; server `SessionRevert.stage/clear` + `Snapshot` enable/tooBroad/restore; `RevertStage` settle mapping; non-Git/no-snapshot yields no `original`/no file restore. |
| HIST-05 | Undo toast restores timeline/draft and snapshot-tracked files; server rejection/timeout restores UI and shows failure; repeat operations disabled while in progress; sub-sessions no fork/revert; custom sidebar does not bypass/break flows. | `toast_rewound`/`UndoRewind` dispatch; runtime rewind machine 30 s timeout + `DOUBT_SECS` + `Effect::Undo` rollback; `revert_settled`/`revert_timeouts`; `busy_on` guards/inert controls; root-only rewinds; Registry feature no override. |
| X-06 | Privacy/security: no real local paths in telemetry/diagnostics/log defaults; copy only on explicit user action; no new untrusted network; Registry storage only; neutral paths in docs/tests/Story; no personal directories/session IDs/credentials/tailnet hostnames. | Acceptance matrix/evidence records must use neutral fixture paths; Phase 5 is documentation/evidence-only; rerun/guardrail private-strings check; no new implementation/network/storage. |
| X-07 | No automated tests under `packages/desktop`; verify via build, `--fixture`/Story, live interaction, real-host observation; distinguish model/Story, build/check, real-host; real SQLite restart, Web localStorage reload, server scope isolation require real-host records. | Validation Architecture below; Phase 3 gate §1–§5 references and pending/blocked items; Phase 4 not executed; no test files may be added. |
| REQ-message-copy-undo | Conversation withdraws a message and undoes the operation and copies conversation (reference `undo-and-copy.png`); per CR-03 satisfied by HIST-01..05 regression-verify-only. | Trace to HIST-01..05; no separate implementation; `undo-and-copy.png` is reference baseline and must remain unmodified. |
| A1 / SET-01..04, VIS-03 | Layout switch settings entry, persist `newNavigation.mode="registry"`, vertical sidebar, switch back restores official, old config compatible, search finds entry. | Phase 2 model/Story + build/check (`02-VERIFICATION.md`); Phase 3 native §4 observed mode selected/persisted and restart restored Registry sidebar; full visual/narrow matrix pending. |
| A2 / REG-01/02/05/06, UI-03 | Same Git repo in two different local clone directories appears as two rows; sessions filtered per directory; repeat add no duplicate row. | Phase 1 Story path boundaries/two-key model; Phase 3 native §4/§5 duplicate visible add observed; session-per-directory filtering requires Phase 4 UI-03 code, not executed yet → blocked/pending. |
| A3 / REG-08, ACT-01/02 | Rename two rows locally different; local display only; persists restart; official project settings/name unchanged; empty/unchanged no write. | Phase 1 model/Story rename; Phase 3 native §4/§5 rename persisted across restart and unchanged save no change; official project/server unchanged code-audited only; live official-project assertion pending. |
| A4 / REG-07, ACT-03/04, UI-07 | Remove confirmation default Cancel; only row disappears; directory/sessions/history reachable via official search/Inbox; re-add restores original title/order without duplicate; repeat/invalid/no-match no write. | Phase 1 no-op Story; Phase 3 native §4/§5 remove/restore/re-add, Escape cancel, clean no-change session; official search/Inbox/deep-link reachability and remaining no-op probes pending. |
| A5 / ACT-05, REG-11 | Quick-new opens/focuses draft in directory; does not change order/collapse; no server session until send; after send appears in row. | Official `open_draft_in` forwarding code-audited; Phase 2 headless strip blank-draft creation; workspace-row quick-new live observation pending; after-send projection blocked on Phase 4. |
| A6 / STAT-01..04, REQ-session-status-icons | Six statuses with single primary mark/colors, unread check cleared on open, working ring, parity with official tab avatar, reduced-motion/high-contrast. | Phase 4 code not yet executed/verified (no `status.rs`/`sessions.rs`/`row_view.rs`, no 04 SUMMARY); retained row blocked/pending until Phase 4 + live visual parity. |
| A7 / STAT-05/06, REQ-session-relative-time | Relative time 30m/1h/1d, exact boundaries 59/60s, 3599/3600s, 86399/86400s, future now, minute update without jank. | Phase 4 not yet executed/verified; baseline `time.rs` exists but Phase 4 Story boundary observations/verification pending → blocked/pending until Phase 4 + live. |
| A9 / HIST-01..05, REQ-message-copy-undo | Message menu displays copy/fork/revert(/Undo latest); copy complete; snapshot Git revert restores files/messages/prompt; Undo toast restores timeline/files; non-snapshot limitation; failure/timeout no residue. | Code audit completed this session; `Timeline/Rewind` and `Timeline/Fork` Stories exist as model/Story targets; live/real-host snapshot Git/non-Git/Undo/failure/timeout acceptance pending. |
| A11 fold/scroll only / UI-04, REG-09 | Expand/collapse, drag sort, scroll position persist restart/reload; waterline and unavailable-state parts deferred. | Phase 1 Sorting/fold/scroll Story; Phase 3 native §4/§5 collapse key delete, `scrollTop > 0` write/restore across restart, focus/scroll; `03-REVIEW` IN-03 boundary and full visual matrix pending; UI-05/REG-10 deferred. |
| A-1 / approved design exception | Open tabs strip only when active server has open tabs; all drafts + saved session tabs in official order, active highlight; visible regardless of workspace state; activation official flow without server session/Registry mutation. | Phase 2 headless observations recorded in `02-VERIFICATION.md` (strip order/blank drafts/coexistence/active highlight/activation/narrow); code audit; live real-host observation pending. |
| A12 / REG-03 | Real local + distinct non-local server scope with separate rows/titles/order/scroll and real storage keys; no cross-scope writes. | Local native Registry document observed in Phase 3 §4–§5; distinct non-local scope pending; Web keys blocked by missing wasm-bindgen/served bundle. |
| A13 / PLUGIN-01, X-06, X-07 | Custom mode off: zero Registry reads/writes and no UI/behavior change; official Tabs/Sessions/Projects regression; git touch surface bounded; guardrails/build/clippy/Web check pass. | Phase 2 headless mode-off zero Registry nodes + code gates; Phase 3 prior build/check/guardrails 14/14; Phase 5 must rerun at current HEAD and audit diff/requirements baseline; real-host off-mode zero-write and full official flows pending. |
| A14 / VIS-01..04, X-02, X-03 | Light/dark/high-contrast + standard/narrow visual checks; three settings cards; custom sidebar hierarchy; dialogs; status/time/mention alignment; reduced motion. | Headless partial (settings cards/Registry trees); native partial (Rename/Remove dialogs); full theme/high-contrast/RTL/narrow/sidebar-resize/reduced-motion matrix pending; mention short labels deferred (A8). |
</phase_requirements>

# Phase 5: Retained-Scope Acceptance & HIST Regression - Research

**Researched:** 2026-12-27
**Domain:** OpenCode Rune desktop acceptance/evidence archive and official message history (HIST) regression verification (Rust/Rune + TypeScript server revert/snapshot semantics)
**Confidence:** HIGH for existing evidence inventory and code-audited HIST flows; live/real-host behavioral acceptance remains pending/blocked and is not claimed.

## Summary

This phase is a documentation/evidence phase: build the retained-v2 acceptance matrix, record HIST-01..05 regression verification over existing official Rune functionality, keep the three evidence classes strictly separated, and archive the deferred items. It must not add a second copy/fork/revert implementation or change production code unless a real regression is found and explicitly scoped. Nothing was modified in this research pass. [VERIFIED: .planning/phases/05-retained-scope-acceptance-hist-regression/05-CONTEXT.md:6-36; .planning/ROADMAP.md:74-83]

**Current baseline status is the main blocker.** Phase 4 is planned but **not executed**: HEAD is the `docs(04): plan session projection status and relative time` commit, `packages/desktop/features/workspace-registry/src` still contains only the Phase 1–3 baseline files (no `status.rs`, `sessions.rs`, `row_view.rs`), and there is no `04-01-SUMMARY.md` or Phase 4 verification report. Retained rows that depend on Phase 4 output (A6 status icons, A7 relative time, the session-filtering portion of A2, after-send row appearance in A5, and any Phase 4-augmented Story/build evidence) must stay pending/blocked until Phase 4 executes and verifies. [VERIFIED: git log/status and `packages/desktop/features/workspace-registry/src` listing; .planning/STATE.md:7-10; .planning/phases/04-session-projection-status-relative-time/04-01-PLAN.md:40-92,404-471]

Existing evidence usable with exact caveats:
- **Model/Story evidence:** Phase 1–3 `Workspaces/Registry` headless runs (recorded in `03-REAL-HOST-GATE.md §1`), Phase 2 settings/Registry headless observations (`02-VERIFICATION.md`), and the existing `Timeline/Rewind` + `Timeline/Fork` Story registrations (available as HIST model/Story targets; not yet executed for Phase 5). This class is `persists() == false` fixture evidence only.
- **Build/check evidence:** Phase 3 recorded feature/desktop checks, feature clippy, desktop build, guardrails 14/14, and `web.ps1 -Check` as a diagnostic (`03-REAL-HOST-GATE.md §2`). These are prior-phase records; Phase 5 should rerun the listed commands on the current HEAD and record fresh outcomes.
- **Real-host evidence:** native SQLite partial observations in `03-REAL-HOST-GATE.md §4–§5` (agent-driven synthetic input, exact caveat), including mode persistence, add/auto-expand, rename, remove/restore, drag reorder, collapse key delete, full-exit/restart restore, `scrollTop > 0` write/restore, duplicate add, unchanged rename, remove cancel, right-click/Shift+F10 menus, fold, and no-change cold-start/no-write observations. Web localStorage gate is **blocked/pending** (missing `wasm-bindgen` CLI and absent `packages/desktop/target/web` served bundle; re-probed this session); distinct non-local server scope isolation is **pending**; full visual/theme/high-contrast/RTL/narrow/reduced-motion matrix is **pending**; mode-off zero Registry read/write and several no-op/focus/reachability checks remain **pending**. No evidence class may be upgraded.

**Primary recommendation:** Write the Phase 5 acceptance report / matrix / HIST regression record as documentation only, marking each row with its scenario, requirement IDs, evidence class, exact command/observation reference, observed outcome, and explicit `pending`/`blocked` status. Use the official HIST code audit below as the code-audit section, run model/Story + build/check commands where possible, and keep live/real-host acceptance (including snapshot Git file restore) explicitly pending unless actually observed. Record the Phase 4 blocker and the deferred items prominently.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Retained acceptance matrix, evidence archive, deferred record | `.planning/phases/05-*` documentation | `ROADMAP.md`, `REQUIREMENTS.md`, `STATE.md`, `TODOS.md` | Phase 5 output is an archive/acceptance report, not product behavior. |
| Registry persistence/actions/layout evidence | Feature crate `opencode-feature-workspace-registry` + thin desktop adapter `apps/desktop/src/workspace/registry.rs` | Desktop shell/settings wiring | Existing Phase 1–3 implementation; evaluated only through recorded Story/build/real-host evidence. |
| Session projection/status/time (A6, A7, A2 session filtering, A5 post-send) | Feature crate Phase 4 modules + desktop adapter + official session sources | Phase 4 Story/build/verification evidence | Phase 4 planned but not executed; retained rows remain blocked/pending until it is. |
| Message copy/fork/revert/Undo | Official `opencode-feature-history` (`features/history`) + `crates/session-view` timeline UI + official desktop host (`apps/desktop/src/session/timeline/{rewind,fork}.rs`) | Official desktop context menu (`shell/menus/popup/context.rs`) + toast (`shell/chrome/status_toast.rs`) | Official existing functionality; Phase 5 only audits/verifies and records no reimplementation. |
| Revert message deletion + snapshot file restore | Server/core `SessionRevert` + `Snapshot` (`packages/core/src/session/revert.ts`, `packages/core/src/snapshot.ts`, `packages/server/src/handlers/session.ts`) | Desktop write lane (`opencode-kit` client writes) | File restore is server-side snapshot behavior; non-Git/non-snapshot cannot restore files. |
| Real-host observation records | Attended/manual native and Web host sessions | Phase 3 gate record | Only actual real-host observations count; Story/build cannot fill this class. |

## Standard Stack

### Core (existing only — Phase 5 adds no dependencies)

| Component | Version/source | Purpose | Why Standard |
|-----------|----------------|---------|--------------|
| `opencode-feature-workspace-registry` | Local path crate | Registry feature under acceptance | Existing isolated feature crate; no new deps/Cargo changes. [VERIFIED: packages/desktop/features/workspace-registry/Cargo.toml:1-17] |
| `opencode-feature-history` | Local path crate (`features/history`) | Official rewind/fork/message action implementation to verify, not modify | Existing official HIST implementation: rewind/fork machines, menus, diagnostics. [VERIFIED: packages/desktop/features/history/src/lib.rs:1-20] |
| `session-view` | Workspace crate (`crates/session-view`) | Timeline rendering, bottom hover Copy actions, copy feedback | Official UI; unchanged by Registry. [VERIFIED: packages/desktop/crates/session-view/src/timeline/parts.rs:60-128,488-492; tail/settled.rs:98-179; copied.rs:1-9,22-30] |
| Official desktop app | `apps/desktop` | Host adapters for rewind/fork, context menu, toast, sidebar dispatch | Existing official integration points; no new `App` fields/tests. [VERIFIED: apps/desktop/src/session/timeline/rewind.rs:121-210; fork.rs:52-134; shell/menus/popup/context.rs:217-276,368-417; shell/view/sidebar.rs:485-492] |
| Server/core revert + snapshot | `packages/core`, `packages/server` | Revert stage/clear/commit, message rollback, Git snapshot restore | Official server semantics for HIST-04/05. [VERIFIED: packages/core/src/session/revert.ts:23-127; packages/core/src/snapshot.ts:82-150,231-248; packages/server/src/handlers/session.ts:510-557] |
| Verification commands | `cargo`, `pwsh`, built `opencode-desktop.exe` | Build/check + headless `--fixture`/Story observations | Existing repository tooling; no toolchain install permitted. [VERIFIED: 05-CONTEXT.md:28; packages/desktop/AGENTS.md:22-44] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Regression-only verification of official `features/history` + server revert/snapshot | Porting old branch copy/undo implementation | Explicitly forbidden by CR-03/HIST-01; would create a second implementation and risk regression/duplication. |
| Recording pending real-host rows honestly | Filling them from Story/build/diagnostic results | Explicitly forbidden by X-07 and 05-CONTEXT; evidence classes must not be upgraded. |
| Documentation-only acceptance archive | Editing production code/tests to add coverage | `packages/desktop` adds no automated tests; production changes only on a clear scoped regression and user/planner decision. |

**Package Legitimacy Audit:** Not triggered — Phase 5 adds no packages, no manifest/Cargo changes, and no toolchain installs. Web real-host gate remains blocked/pending; do not install `wasm-bindgen` or another bundle toolchain.

## Codebase Baseline & Existing Evidence (Observed This Session)

- **Repo state:** branch `workspace-registry-v2`, HEAD `b2ef31aea0` (`docs(04): plan session projection status and relative time`); working tree has no Phase 4 source execution artifacts under `packages/desktop` (only pre-existing planning/untracked docs in `git status`). [VERIFIED: `git status --short; git log -1 --oneline`; feature src listing]
- **Phase 4 not executed/verified:** Phase 4 feature files (`status.rs`, `sessions.rs`, `row_view.rs`) are absent; no `04-01-SUMMARY.md`; `STATE.md` reports Phase 4 context gathered and Phase 3 real-host verification deferred; `ROADMAP.md` marks Phase 4 `0/TBD`. [VERIFIED: packages/desktop/features/workspace-registry/src listing; .planning/phases/04-* listing; .planning/STATE.md:5-10,103-107; .planning/ROADMAP.md:100-106]
- **Phase 1–3 baseline files and line counts:** registry feature `view.rs` 780, `actions.rs` 717, `lib.rs` 511, `state.rs` 417; adapter `workspace/registry.rs` 475; `Workspaces/Registry` Story 463; official `features/history/src/rewind/mod.rs` 792 and `fork/mod.rs` 794 (both close to the 800-line guardrail; do not touch casually). [VERIFIED: shell line-count check this session; packages/desktop/AGENTS.md:30-34]
- **Official HIST code is present and untouched by Registry:** Registry feature contains no `rewind`/`fork`/`copyMessage`/`undoMessage`/`revert`/`tx.copy` implementation; sidebar dispatch selects `crate::registry::view` only for the Registry list content, so session timeline/message flows are the official ones. [VERIFIED: grep over `packages/desktop/features/workspace-registry/src` returned no matches; packages/desktop/apps/desktop/src/shell/view/sidebar.rs:485-492; .planning/REQUIREMENTS.md:81-86,109]

### Evidence Class 1 — Model/Story (not real-host evidence)

- `Workspaces/Registry` Story is registered and `persists() == false`; `03-REAL-HOST-GATE.md §1` records headless variant observations for Lifecycle, No-op guard, Sorting/fold/scroll, Damaged document, Path boundaries, and Empty. [VERIFIED: .planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md:21-48]
- Phase 2 headless settings/Registry observations recorded: three layout cards, search locate/reveal, collapsed Tabs/Sessions → Registry sidebar opens, switch away/back restores, A-1 strip content/blank drafts/coexistence/active highlight/activation without new server session, narrow path has zero Registry nodes, mode-off zero Registry nodes. [VERIFIED: .planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-VERIFICATION.md:154-170]
- HIST model/Story targets exist: `Timeline/Rewind` variants `Rewound`, `Message menu` (keys `u` undo last, `d` redo all, `z` undo on toast) and `Timeline/Fork` variants `Dialog`, `Forked session` (keys `o` open dialog, `f` fork latest), registered in canonical order. [VERIFIED: apps/desktop/src/stories/timeline/rewind.rs:10-24,80-82; apps/desktop/src/stories/order.rs:56-57] These have not yet been run/recorded for Phase 5 and remain model/Story only.

### Evidence Class 2 — Build/Check (not real-host evidence)

- Phase 3 `03-REAL-HOST-GATE.md §2` records prior successful outcomes: feature check, desktop check, feature clippy, desktop build, guardrails 14/14, and `web.ps1 -Check` diagnostic (web clock clean); Web toolchain probe: `wasm-bindgen` absent, `target/web` absent, `wasm32-unknown-unknown` present in `packages/desktop` 1.99.1 toolchain; no toolchain installed. [VERIFIED: 03-REAL-HOST-GATE.md:52-75]
- Current environment re-probe this session: `wasm-bindgen` not found; `packages/desktop/target/web` absent; `packages/desktop/target/debug/opencode-desktop.exe` present. These are environment facts only, not current build results; Phase 5 must rerun the build/check command list at current HEAD. [VERIFIED: shell probe this session; 05-CONTEXT.md:28]

### Evidence Class 3 — Real-Host (partial/pending/blocked only)

- **Native SQLite partial observations (agent-driven synthetic input caveat)** in `03-REAL-HOST-GATE.md §4–§5`: mode card selected and `settings.v3.navigation.mode = "registry"` persisted with `sidebarSort` preserved; add via official picker + auto-expand; rename persisted; remove/restore restores original title/order/createdAt; drag reorder persisted; collapse deletes key (never `false`); normal full quit/restart restored title/order/expanded; no-change cold-start and clean no-change session kept `updated_at`/JSON identical; `scrollTop > 0` persisted and restored across full exit/restart; duplicate visible add no duplicate row; unchanged rename save no change; remove dialog Escape cancel no change; right-click and `Shift+F10` menus opened; row click fold changed chevron/key. [VERIFIED: 03-REAL-HOST-GATE.md:201-299]
- **Still pending/blocked (do not upgrade):** repeated remove of an already-removed row, malformed/invalid path selection, exact same-value scroll/collapse triggers, whitespace-only rename Save-disabled visual confirmation, official project/session untouched assertions beyond Registry doc, quick-new draft opening (ACT-05), removal reachability via official search/Inbox/deep links (ACT-04), `03-REVIEW` IN-03 scroll-restore boundary, mode-off zero Registry read/write on real host, official Tabs/Sessions/Projects full-flow regression, Web served localStorage reload (blocked: missing `wasm-bindgen` + served bundle; Windows/wasm `HostPlatform::current()` fallback caveat unverified), real local + distinct non-local server scope isolation (pending; never substitute two local/sidecar scopes), and full narrow/sidebar-resize, theme/high-contrast, RTL/LTR, reduced-motion visual matrix. [VERIFIED: 03-REAL-HOST-GATE.md:257-264,294-299; 03-VERIFICATION.md:242-252]
- **No Phase 5 real-host acceptance is claimed.** Any row without an actual observation stays `pending` or `blocked` in the acceptance matrix.

## HIST Official Audit Targets (Read This Session — Code Audit Only)

### HIST-01 — Official functionality and no second implementation

- Official message menu construction and item dispatch live in `features/history/src/rewind/mod.rs`; messages include reply-only `"copy"` (assistant), user/pending `"copy"` then `"fork"`/`"revert"` (root delivered), `"queue"`/`"delete"` for pending, and sub-session omission of fork/revert/pending. [VERIFIED: packages/desktop/features/history/src/rewind/mod.rs:637-694]
- Bottom prompt actions: user hover footer has Copy (`copy_prompt_button`) + `user_actions` (Fork + Undo/Revert) + sent time (`prompt_footer`); reply footer has the Copy button (`copy_button`/`copy_press`). [VERIFIED: packages/desktop/crates/session-view/src/timeline/parts.rs:91-128,488-492; parts_ui.rs:189-235; tail/settled.rs:98-112,131-179]
- Right-click context menu for a message merges selected-text/image items and the same `rewind::message_items`, plus plugin slots; it explicitly avoids duplicating Copy when `message_items` returns it. [VERIFIED: apps/desktop/src/shell/menus/popup/context.rs:177-214,217-276,368-417]
- Host wiring: `RewindHost::open_message_popup` opens the popup with pick callback → `on_message_menu_picked`; `fork_from_message` → `App::fork_from`; `ForkHost`/`RewindHost` implemented on `App`; split-chunk bridges map to same functions. [VERIFIED: apps/desktop/src/session/timeline/rewind.rs:121-210; fork.rs:52-134; fork/split.rs:265-300]
- Regression boundary: custom sidebar only swaps list content (`shell/view/sidebar.rs:485-492`); Registry feature has no copy/fork/revert implementation (grep no matches). Do not add a second implementation/deps/i18n keys. [VERIFIED: packages/desktop/apps/desktop/src/shell/view/sidebar.rs:485-492; feature grep]

### HIST-02 — Copy completeness, feedback, empty guard

- Menu item definition/execution (quoted verbatim):
  - Reply branch: `menu.item(Item::new("copy", opencode_i18n::t!("ui.message.copyMessage")).icon(&ic::OUTLINE_COPY).enabled(!reply.trim().is_empty()))` [VERIFIED: features/history/src/rewind/mod.rs:643]
  - User/pending branch: `menu.item(Item::new("copy", opencode_i18n::t!("ui.message.copyMessage")).icon(&ic::OUTLINE_COPY).enabled(!body.trim().is_empty()))` [VERIFIED: features/history/src/rewind/mod.rs:657]
  - Execution: `"copy" => { if let Some(body) = message_body(host, sid, mid).or_else(|| pending_body(host, sid, mid)).or_else(|| reply_body(host, sid, mid)) { tx.copy(body); } }` [VERIFIED: features/history/src/rewind/mod.rs:679-683]
- Content:
  - User message `message_body` returns `Some(text.as_cow().into_owned())` from `Message::User { id, text }` in visible transcript (full original prompt text, including full `@path`; `@` short path display is deferred MENT/A8 so full path remains). [VERIFIED: features/history/src/rewind/mod.rs:720-728; .planning/REQUIREMENTS.md:109-119]
  - Assistant reply `reply_body` filters non-blank `Part::Text` parts and trims each, joining with `"\n\n"`; non-text parts excluded. [VERIFIED: features/history/src/rewind/mod.rs:697-713]
- Bottom hover actions:
  - User Copy button resolves transcript prompt text lazily, calls `tx.copy(copied)` then `mark_copied_str` on press. [VERIFIED: crates/session-view/src/timeline/parts.rs:91-128]
  - Reply Copy (`copy_response`) joins all `Part::Text` parts with `"\n\n"`, only copies landed reply while not draining/waiting; calls `tx.copy(body)` + `mark_copied`. [VERIFIED: crates/session-view/src/timeline/tail/settled.rs:131-179]
- Feedback:
  - Copy buttons show a tick for `pub const SHOW: f64 = 2.0;` seconds and call `tx.announce(opencode_i18n::t!("ui.message.copied"), LiveRegion::Polite)` when marking copied; button label switches to `ui.message.copied` ("Copied"). [VERIFIED: crates/session-view/src/copied.rs:1-30,306-320,595-603; timeline/tail/settled.rs:133-141]
  - **Nuance:** menu `"copy"` calls `tx.copy(body)` only, with no tick/toast/announce in `run_message_item`; right-click menu likewise calls `tx.copy(text)`. Acceptance must record actual behavior and decide whether clipboard-only menu action satisfies HIST-02 "lightweight feedback" (see Open Questions), without changing official code under regression-only scope. [VERIFIED: features/history/src/rewind/mod.rs:679-683; shell/menus/popup/context.rs:379-383]
- Empty guard: menu items use `.enabled(!...trim().is_empty())`; right-click has `has_copyable_message_text`/`copyable_message_text` returning `None` for blank text; user hover Copy only rendered when `has_body`; reply copy only enabled when landed reply text exists. [VERIFIED: features/history/src/rewind/mod.rs:643,657; shell/menus/popup/context.rs:181-214; crates/session-view/src/timeline/parts.rs:489; tail/settled.rs:98-112,131-179]

### HIST-03 — Fork boundary, context, restrictions

- `fork_target` requires root session (`is_root_session`: `host.session(session).is_none_or(|i| i.parent.is_none())`) and a `Target::Before(message_id)` user message body; builds a `SavedDraft` from that message via `draft_from_message_with`; `Boundary::Before { message, draft }`. [VERIFIED: features/history/src/fork/mod.rs:252-309]
- Fixture fork copies visible history strictly before boundary (`t.visible_len(before_message.or(revert))`) excluding incomplete assistant/note and running compaction; creates new root session (`parent: OptParentId::NONE`) with `fork_title` (`"Title (fork #N)"` increment), opens it and applies draft. [VERIFIED: features/history/src/fork/mod.rs:242-250,334-338,351-407]
- Server route documented as `POST /api/session/:id/fork` with `{"before": messageID}` creating a new root session holding settled history strictly before `messageID`; real host server response pending live/code-path observation. [VERIFIED: features/history/src/fork/mod.rs:1-7]
- Busy/one-at-a-time: runtime fork machine allows `Requested` only from `Idle`, sets `State::Forking` with `TIMEOUT_SECS = 30.0`; second request ignored while forking; `Failed`/`Due` produce `Effect::Fail` (toast failure); `Left` cancels; dialog stays open/pending until success then closes, inline opens directly. [VERIFIED: packages/desktop/crates/opencode-runtime/src/machines/fork.rs:1-5,11,127-165; features/history/src/fork/mod.rs:312-349]
- Menu restrictions: root delivered user message shows `"fork"` enabled `!busy`; sub-session (`!root`) returns after Copy (no fork/revert/pending); pending user message shows queue/delete, no fork; assistant reply only copy. [VERIFIED: features/history/src/rewind/mod.rs:637-673]
- Host rejection: `App::fork_from` rejects `i.parent.is_some()` before enqueue; `ForkHost::fork_from_message` calls `App::fork_from`. [VERIFIED: apps/desktop/src/session/timeline/fork.rs:157-177; timeline/rewind.rs:209]
- **Nuance:** menu/revert `busy` is `host.rewind().busy_on(...)` (rewind in-flight), not `ForkState::is_pending()`; repeated fork presses while a fork is already in flight are refused by the fork machine (`step` only accepts `Requested` from `Idle`), and the dialog disables/ignores navigation while pending (`host.fork().is_pending()`). Live visual disabled-state observation pending; do not modify official UI under regression-only unless scoped. [VERIFIED: features/history/src/rewind/mod.rs:99-102,648-672; fork/mod.rs:312-314,547-592; runtime/machines/fork.rs:127-165]

### HIST-04 — Revert/Undo, draft restore/focus, snapshot file restore vs limitation

- Root restriction: `pub fn can_rewind_session(host: &dyn RewindHost, session: &str) -> bool { host.session(session).is_none_or(|i| i.parent.is_none()) }`; sub-session message menus omit fork/revert, `user_actions` returns `None` for non-root. [VERIFIED: features/history/src/rewind/mod.rs:174-175,537-539,637-661]
- Latest vs earlier: `is_latest_user` selects newest visible user message before staged boundary; `message_items` uses `ui.message.undoMessage` for latest and `ui.message.revertMessage` for earlier; both dispatch `"revert"`. [VERIFIED: features/history/src/rewind/mod.rs:586-596,624,666-672]
- `rewind_to`: rejects non-root/busy; undelivered inbox item becomes `Operation::Withdraw` (returns prompt to composer via `RestoreMessage`); delivered message captures prior revert boundary, prior draft, builds restored draft, stops running family, sets revert boundary immediately, applies draft, shows `UndoRewind` toast, then sends stage request (`Write::RevertStage { settle: true }`). [VERIFIED: features/history/src/rewind/mod.rs:241-282,346-363; runtime/machines/rewind.rs:115-150]
- Draft restore content/focus: `draft_from_message_with` restores paths from `mention::user_path_attachments`, removes attached-file suffix lines, rebuilds pills via `restore_pills` (recorded mentions, session mentions, file/image/directory attachments), copies files, paths, and quotes, with context empty and caret at end; `apply_draft` on App writes composer draft and sets `self.composer.focused = focused` (focused when composer currently focused or has composer). [VERIFIED: features/history/src/rewind/mod.rs:214-239,730-789; apps/desktop/src/session/timeline/rewind.rs:305-331]
- Server snapshot restore path:
  - Client write mapping: `Write::RevertStage { settle: true }` → `server.revert_to(...)` (`interrupt` + `wait` + `revert_stage`); `settle: false` → `server.revert_stage(...)`; `Write::RevertClear` → `revert_clear`. [VERIFIED: crates/opencode-kit/src/session_ops.rs:110-133,115-127; crates/opencode-kit/src/client/worker/writes.rs:191-203,497-501]
  - Server `SessionRevert.stage`: `const revertFiles = input.files !== false`; `const original = revertFiles ? (input.session.revert?.snapshot ?? (yield* snapshot.capture())) : input.session.revert?.snapshot`; builds restore map from prior revert files + new plan `(assistant messages after boundary with snapshot start/files)`; calls `snapshot.restore`; computes files diff; emits `RevertEvent.Staged` with `{messageID, snapshot, files}`. `clear` restores from `session.revert.snapshot` and publishes `Cleared`. [VERIFIED: packages/core/src/session/revert.ts:23-88,98-127]
  - Snapshot enable/scope: `const enabled = () => location.vcs?.type === "git" && state.get().enabled`; layer returns `noop` outside local environment; `tooBroad` treats filesystem root, home folder, and folder containing OpenCode data as snapshots-off; capture returns `undefined` when disabled/too broad; `restore` throws `Snapshots are disabled` if `enabled()` false (stage only calls when `original` exists). [VERIFIED: packages/core/src/snapshot.ts:82-150,164-179,242-248]
  - **Explicit limitation:** non-Git or snapshot-unavailable/too-broad directories yield no `original` snapshot; `restore` map is empty, so only messages/draft/rollback UI state change, and `revert.files` is `[]`; acceptance must state "files are not restored" and never claim files always restore. Snapshot-enabled local Git workspaces restore tracked files modified/added/deleted by the message and later tool operations within snapshot scope. [VERIFIED: packages/core/src/session/revert.ts:35-64; packages/core/src/snapshot.ts:131-150]
- `UndoRewind` and `redo_revert`: `undo_rewind` matches current session's `Restored`/`Running` state and `attempt`; stale toast or replaced boundary does nothing; it restores prior boundary and draft (and server RevertStage/clear with prior boundary so snapshot restore runs when available); `redo_revert` clears revert boundary via `RevertClear`. [VERIFIED: features/history/src/rewind/mod.rs:298-334; runtime/machines/rewind.rs:194-209; status_toast.rs:180-190,318-325]

### HIST-05 — Undo toast, failure/timeout restore, in-progress disable, sub-session

- Toast: `status_toast::rewound` shows `opencode_i18n::t!("session.rewind.toast.title")` ("Reverted") with `DesktopToastAction::UndoRewind(undo)`; `on_custom_action` dismisses toast then calls `self.undo_rewind(undo, tx)`. [VERIFIED: apps/desktop/src/shell/chrome/status_toast.rs:180-190,318-325; official en.json:1812]
- Failure/timeout machine:
  - `TIMEOUT_SECS: f64 = 30.0`, `DOUBT_SECS: f64 = 60.0`; one operation at a time (`Requested` ignored while `Running`); failure/timeout emits `Effect::Undo { rollback: Some(...), why }`, puts state into `Doubtful` for rewind; late server report/read can land (`Effect::Land`); echoed boundary turns failure into success; stale attempt ignored. [VERIFIED: packages/desktop/crates/opencode-runtime/src/machines/rewind.rs:1-17,149-153,186-345]
  - `revert_effect` handles `Effect::Undo`: restores revert boundary, stopped running sessions, dismisses toast, restores prior draft only if composer still holds what the press left (`same_words`), and shows failure toast via `toast_fail`; `revert_settled` maps ticket `Ok`/`Err` to `Succeeded`/`Failed`; `revert_timeouts` polls due operations; incoming `TicketKind::Revert` dispatches settlement. [VERIFIED: features/history/src/rewind/mod.rs:364-412,414-433; apps/desktop/src/session/events/incoming.rs:286; apps/desktop/src/session/timeline/fork/split.rs:284-285]
  - Server rejection paths: stage/clear/commit handlers catch `Session.NotFoundError`, `Session.MessageNotFoundError`, `Session.BusyError`, `Snapshot.Error`, locations; server `stage`/`clear`/`commit` reject with `BusyError` when `execution.isActive(sessionID)`. [VERIFIED: packages/server/src/handlers/session.ts:510-557; packages/core/src/session/session.ts:323-356]
- In-progress disable: `RewindState::busy_on` true while session revert state `Running`; menu items use `.enabled(!busy)`; `user_actions` sets `b.inert().opacity(0.5)` when busy; `rewind_to`/`undo_last`/`redo_revert`/`can_undo_session`/`can_redo_session` return early/disabled when busy. [VERIFIED: features/history/src/rewind/mod.rs:93-102,197-207,243-246,284-291,298-302,537-553,648-672]
- Sub-session restrictions: `can_rewind_session` + `is_root_session` parent-none checks; child sessions omit fork/revert/pending in menu, no bottom Fork/Revert actions, host rejects fork for child session, `undo_last` requires root; undo target/latest-user calculations only for root sessions. [VERIFIED: features/history/src/rewind/mod.rs:174-175,537-539,637-661; fork/mod.rs:252-309; apps/desktop/src/session/timeline/fork.rs:157-177]
- Custom sidebar isolation: official HIST host/UI code paths do not reference Registry; Registry mode only changes sidebar list rendering and keyboard/nav dispatch; no new Registry code intercepts message menu/timeline actions. Live verification with Custom sidebar on/off remains pending real-host. [VERIFIED: feature grep; shell/view/sidebar.rs:485-492; 05-CONTEXT.md:21-24]

## Validation & Evidence Recommendations

### Recommended Phase 5 Plan Shape (documentation-only)

1. **Write the retained acceptance matrix** with one row per retained scenario (A1–A7, A9, A12–A14, A11 fold/scroll, A-1), mapping scenario → requirement IDs → evidence class → exact reference (file:line / command / observation record) → observed outcome → status. Include the deferred rows explicitly marked "not delivered" (A8/MENT, A10/UI-06, UI-05 waterline, REG-10 availability probe, orphan `expanded` key maintenance). [VERIFIED: 05-CONTEXT.md:9-34; ROADMAP.md:74-93]
2. **Record the HIST regression section** using the official audit targets above, clearly labeled `code audit`; where live host/UI is required, list it as pending live/host verification. Include model/Story runs separately if executed.
3. **Run current-HEAD build/check verification** (build/check class) and record outcomes without upgrading:
   - `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline`
   - `cd packages/desktop && cargo check -p opencode-desktop --offline`
   - `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`
   - `cd packages/desktop && cargo build -p opencode-desktop --offline`
   - `cd packages/desktop && pwsh scripts/guardrails.ps1`
   - `cd packages/desktop && pwsh scripts/web.ps1 -Check` (diagnostic only; record pass/fail honestly; no toolchain install; Web real-host remains blocked/pending)
4. **Model/Story evidence probes (optional but recommended, separate class, `persists()==false`):**
   - `--list-stories` includes `Workspaces/Registry`, `Timeline/Rewind`, `Timeline/Fork`.
   - `Workspaces/Registry` variants Lifecycle, No-op guard, Sorting/fold/scroll, Damaged document, Path boundaries, Empty (as in 03 gate §1) — re-observe or reference recorded Phase 1–3 outputs.
   - `Timeline/Rewind` variants `Rewound`/`Message menu` and keys `u`/`d`/`z`, and `Timeline/Fork` variants `Dialog`/`Forked session` and keys `o`/`f` — record observed fixture outputs only; neutral fixture paths/IDs; never real-host proof. [VERIFIED: apps/desktop/src/stories/timeline/rewind.rs:10-24,80-82]
5. **Code audit / hygiene checks:** verify no production code changed beyond scoped documentation; `git diff --name-only` confined to Phase 5 docs (unless a clear regression fix is separately approved/scoped); `requirement-v2.md`, `requirement.md`, and reference images including `undo-and-copy.png` unmodified; no `#[test]`/`#[cfg(test)]`/test files added under `packages/desktop`; no new Cargo deps/App fields/i18n keys; neutral paths/privacy audit (no personal paths, usernames, real session IDs, credentials, tailnet hostnames); use guardrails `private-strings`/`tables-check`/`file-size`/`arch-check` results. [VERIFIED: 05-CONTEXT.md:28-29; packages/desktop/AGENTS.md:22-44; requirement-v2.md:295-320]
6. **Real-host checklist (attended/manual; keep pending/blocked unless actually observed):** itemize exact commands/observations and status for native SQLite full-exit/restart mode-off zero-write, quick-new draft, removal reachability, full visual matrix; Web localStorage reload (blocked: missing `wasm-bindgen`, served bundle absent); distinct non-local server scope; HIST live flows with Custom sidebar on/off (copy completeness incl. `@path`, menu/bottom actions, fork boundary/restrictions, revert/Undo draft+focus, snapshot-enabled local Git file restore vs non-Git/non-snapshot limitation, failure/timeout UI restore, in-progress disable, sub-session restrictions). [VERIFIED: 05-CONTEXT.md:18-24; 03-REAL-HOST-GATE.md:79-184,257-299]

### HIST Live Acceptance Rows (pending unless observed)

| Check | Required observation | Status |
|-------|----------------------|--------|
| Menu actions and bottom actions visible for user and assistant messages; Custom sidebar on/off | Live UI observation in running native host with neutral fixture sessions; no second copy/undo implementation present | pending (live) |
| Copy user message includes full `@path`; assistant copies text parts; empty disabled; feedback | Live copy observation/clipboard+UI feedback; note menu copy vs bottom-action tick/live-region feedback nuance | pending (live); code audit recorded |
| Fork from specified user message boundary, context up to boundary, opens new session with draft; sub-session omitted; busy restriction | Live fork action with real server; observe new session title/messages/draft and restrictions | pending (real-host) |
| Latest Undo withdraws message/later messages, restores prompt (text/pills/files/paths/quotes) to draft and focuses; earlier Revert sets boundary | Live session interaction; snapshot-enabled local Git workspace vs non-Git/non-snapshot directory; observe file restore vs message/draft-only limitation | pending (real-host); code audit recorded |
| Undo toast restores timeline/draft/files; server rejection/timeout restores UI and shows failure; in-progress controls disabled | Live + failure/timeout scenario (or controlled server rejection) on real host; sub-session no fork/revert | pending (real-host); code audit recorded |
| Custom sidebar does not bypass/break HIST flows | Live with Custom sidebar on and off; official message actions still route to official host | pending (live/real-host) |

## Deferred Items (Explicitly Not Delivered)

| Item | Requirement(s) | Status/Reference |
|------|----------------|------------------|
| `@` reference short paths (A8) | MENT-01..08, `REQ-file-mention-short-path` | Deferred by D2/CR-01; recorded in `REQUIREMENTS.md` v2, `STATE.md`, `TODOS.md`; full `@path` remains in copy/wire this round. [VERIFIED: .planning/REQUIREMENTS.md:109-119; TODOS.md:5-15] |
| Add-after-auto-open (A10) | UI-06, `REQ-add-open-auto-flow`, `REQ-add-open-state-machine` | Deferred by D3/CR-01; add/restore auto-expand + persistence retained; no automatic open. [VERIFIED: .planning/REQUIREMENTS.md:121-125; TODOS.md:17-27] |
| Session waterline (A11 part) | UI-05 | Deferred by D4/CR-01; when restored boundary `index < 50`; current round renders loaded sessions up to 50 directly. [VERIFIED: .planning/REQUIREMENTS.md:127-129; TODOS.md:29-39] |
| Directory availability probe / unavailable state (A11 part) | REG-10 | Deferred by D5/CR-01; rows render normally with host failure feedback; no per-row probe. [VERIFIED: .planning/REQUIREMENTS.md:131-133; TODOS.md:41-51] |
| Orphan `expanded` key cleanup/maintenance | ADR maintenance note | Deferred by locked ADR; never mixed into ordinary `remove`. [VERIFIED: .planning/PROJECT.md:98-104; .planning/REQUIREMENTS.md:135-137] |

## Open Questions

1. **Phase 4 execution ordering and final sign-off.** What we know: Phase 4 code is not executed/verified; current HEAD is the Phase 4 planning commit; Phase 4 affects A6, A7, A2 session filtering, A5 post-send row, and Phase 4 Story/build outputs. What's unclear: whether Phase 5 plan will execute after Phase 4 or produce a matrix with blocked rows now. Recommendation: keep affected rows explicitly `pending (blocked on Phase 4)`; after Phase 4 executes/verifies, rerun Phase 5 evidence steps and update rows; never mark them passed early. [VERIFIED: 05-CONTEXT.md:31-34; ROADMAP.md:62-83,100-106]
2. **Menu "Copy message" feedback vs bottom Copy feedback.** What we know: bottom Copy buttons show a 2 s tick + polite live-region announcement; menu/right-click Copy calls `tx.copy` only (no tick/toast/announce in code). What's unclear: whether the clipboard-only menu action satisfies HIST-02 "lightweight feedback" acceptance or should be recorded as an observed behavior boundary. Recommendation: record exact behavior in the matrix/HIST audit, mark live observation pending, and do not alter official UI under regression-only scope without explicit user approval. [VERIFIED: features/history/src/rewind/mod.rs:679-683; session-view/src/copied.rs:22-30,595-603; shell/menus/popup/context.rs:379-383]
3. **Fork busy disabled-state parity.** What we know: rewind busy disables fork/revert menu items and makes prompt actions inert; fork machine rejects a second request while a fork is in flight and dialog controls hold still; menu fork enablement checks rewind busy, not fork pending. What's unclear: whether live UI shows a disabled fork menu item during an in-flight fork. Recommendation: record as code-audit nuance and pending live observation; do not add a second implementation or change official behavior unless a concrete regression is confirmed. [VERIFIED: features/history/src/rewind/mod.rs:99-102,648-672; fork/mod.rs:312-314,547-592; runtime/machines/fork.rs:127-165]
4. **Snapshot-enabled Git file-restore observation.** What we know: server `Snapshot` is enabled only for local Git with state enabled and not filesystem root/home/OpenCode data folder; non-Git/no-snapshot restores messages/draft only. What's unclear: whether an attended local Git workspace with assistant file changes and snapshot enabled is available for live acceptance in this round. Recommendation: if not observed, mark the file-restore portion `pending (real-host)` and state the limitation explicitly; never claim file restore from code audit/Story. [VERIFIED: packages/core/src/session/revert.ts:35-64; packages/core/src/snapshot.ts:131-150; 05-CONTEXT.md:23-24]
5. **Web served localStorage gate and distinct non-local scope.** What we know: `wasm-bindgen` absent, `packages/desktop/target/web` absent; no toolchain install allowed; scope isolation requires a real non-local server (never two local/sidecar endpoints). What's unclear: whether these can be provided before final acceptance. Recommendation: leave blocked/pending with exact blockers; no substitution or upgrade. [VERIFIED: shell probe this session; 03-REAL-HOST-GATE.md:125-168,257-261; 05-CONTEXT.md:18-19,28]

## Assumptions Log

| # | Claim | Section | Risk If Wrong |
|---|-------|---------|---------------|
| A1 | Phase 5 executes as a documentation/evidence-only phase; no production source changes unless a clear scoped regression is found and explicitly decided. | Summary, Validation | If executor edits code/tests to satisfy rows, violates 05-CONTEXT/X-07 and widens touch surface. |
| A2 | Prior Phase 3 build/check results are historical records, not current Phase 5 proof; Phase 5 should rerun the exact command list at current HEAD. | Evidence Class 2, Validation | If not rerun, Phase 5 build/check evidence is stale/upgraded from prior phase; must label accordingly. |
| A3 | Existing `Timeline/Rewind` and `Timeline/Fork` Story variants are runnable without modification for model/Story HIST observations. | Evidence Class 1 | If a Story fixture is missing/changed, record model/Story unavailability and rely on code audit + pending live; do not add tests. |
| A4 | Menu Copy feedback can be recorded as actual official behavior (clipboard-only) without being treated as a defect requiring code change, pending user/planner confirmation. | Open Question 2 | If user requires visible feedback for menu Copy, that is a behavior gap needing explicit scoped decision; do not silently alter official code. |
| A5 | Live leave-out items (snapshot Git file restore, Web localStorage, distinct non-local scope, full visual matrix) may remain pending/blocked in the Phase 5 archive. | Summary, Open Questions | If acceptance requires all rows passed, work is blocked by missing toolchain/attended host; must not fake passes. |
| A6 | Phase 4 plan may change feature/adapter files before Phase 5 acceptance; rows depending on Phase 4 cannot be finalized earlier. | Summary, Open Question 1 | If Phase 5 is marked complete before Phase 4, retained acceptance is incomplete/blocked. |

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| `cargo` / Rust toolchain | Build/check/clippy/build commands | ✓ (PATH; workspace pinned in `packages/desktop/rust-toolchain.toml`) | repo toolchain | — |
| `pwsh` | `scripts/guardrails.ps1`, `scripts/web.ps1 -Check` | ✓ (PATH) | — | Run equivalent scripts only if available; do not silently skip guardrails |
| Built `opencode-desktop.exe` | Headless `--fixture`/Story probes | ✓ present at `packages/desktop/target/debug/opencode-desktop.exe` | debug | `cargo build -p opencode-desktop --offline` if stale/missing |
| `wasm-bindgen` CLI | Served Web localStorage real-host gate | ✗ (not found) | — | Web gate remains blocked/pending; do not install |
| `packages/desktop/target/web` served bundle | Served Web localStorage real-host gate | ✗ (absent) | — | Same; `web.ps1 -Check` is diagnostic only |
| Real native SQLite host + attended input | Native real-host acceptance observations | ✓ binary present; attended observation pending | — | Use recorded Phase 3 §4–§5 observations with caveats; new rows remain pending |
| Real distinct non-local server | Scope isolation real-host acceptance | pending (manual/human-attended) | — | Keep pending; never substitute two local/sidecar endpoints |

**Missing dependencies with no fallback (for full sign-off):** `wasm-bindgen` CLI + served `target/web` bundle for Web localStorage real-host gate; real distinct non-local server for A12; attended full visual/interaction matrix and live HIST/snapshot observations.
**Missing dependencies with fallback:** Web check can still run as build/check diagnostic; native Story/build checks remain available; pending real-host rows can be archived as pending rather than claimed passed.

## Validation Architecture

> `workflow.nyquist_validation` is not configured `false` (no `.planning/config.json` present), so this section is included. `packages/desktop` has **no automated test framework** and no automated tests may be added (repository policy). Validation is therefore documentation/evidence verification: model/Story observations + build/check/guardrails + code audit + separated real-host checklists.

### Test Framework
| Property | Value |
|----------|---------|
| Framework | None — automated tests forbidden under `packages/desktop`; Stories/`--fixture` are app features, not assertion tests. [VERIFIED: packages/desktop/AGENTS.md:22-28; 03-VERIFICATION.md:175-181] |
| Config file | none — `--fixture apps/desktop/assets/fixture.json` / `--playground` Story runner uses headless flags; evidence temp output stays under approved temp dir. |
| Quick run command | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` + targeted code audit of official HIST files |
| Full suite command | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1 && pwsh scripts/web.ps1 -Check` (last is build/check diagnostic only, not served Web real-host evidence) |

### Phase Requirements → Test/Evidence Map
| Req ID | Behavior to verify | Verification type | Automated/manual command or evidence | File exists? |
|--------|--------------------|-------------------|--------------------------------------|--------------|
| HIST-01 | No second implementation; official message menu/bottom actions remain official and unchanged by custom sidebar | Code audit + git/diff audit + pending live on/off observation | grep Registry feature for rewind/fork/copy/tx.copy (none); inspect official host wiring; diff scope audit | ✓ official code exists; no test file |
| HIST-02 | User/assistant copy complete (`@path`, text parts), empty guard, feedback | Code audit + model/Story optional + pending live | Inspect `message_items`/`run_message_item`/`message_body`/`reply_body` + hover Copy + `copied.rs`; live clipboard/UI pending | ✓ code audit; live ❌ pending |
| HIST-03 | Fork boundary/context, child/busy restrictions | Code audit + model/Story `Timeline/Fork` + pending real-host | Inspect `fork_target`/`create_fixture_fork`/machine/host; optional Story `Forked session`; live server fork pending | ✓ code audit; live ❌ pending |
| HIST-04 | Revert/Undo draft restore+focus, snapshot Git file restore vs non-snapshot limitation | Code audit + model/Story `Timeline/Rewind` + pending real-host | Inspect `rewind_to`/`draft_from_message_with`/`apply_draft`, server `SessionRevert.stage/clear`, `Snapshot.enabled/tooBroad/restore`; live Git/non-Git pending | ✓ code audit; live ❌ pending |
| HIST-05 | Undo toast, failure/timeout restore, in-progress disable, sub-session restrictions, no sidebar bypass | Code audit + model/Story + pending real-host | Inspect `status_toast::rewound`, runtime rewind machine, `revert_settled`/`revert_timeouts`, busy/root guards, Registry isolation; live failure/timeout/sub-session pending | ✓ code audit; live ❌ pending |
| X-06 | Privacy neutral paths/no secrets; copy explicit action; no new network/storage | Docs/Story grep + guardrails private-strings + acceptance review | Inspect Phase 5 docs/commands/observations for neutral paths; run guardrails; no new deps/network/storage | ✓ audit checklist; rerun guardrails ❌ pending |
| X-07 | No tests; evidence classes separated; real-host proof where required | Doc/audit + command record | `#[test]`/test-file grep; `git diff --stat`; build/check command outcomes; verify pending/blocked labels | ✓ audit checklist; rerun current HEAD ❌ pending |
| REQ-message-copy-undo | Withdraw message/undo + copy conversation | Traced to HIST-01..05 | Same evidence as HIST rows; no separate implementation | ✓ code audit; live ❌ pending |
| Retained A1–A7, A9, A12–A14, A11 fold/scroll, A-1 | Acceptance matrix rows per scenario | Model/Story + build/check + real-host records; Phase 4 blocked rows pending | Use existing `03-REAL-HOST-GATE.md` §1–§5 + `02-VERIFICATION.md` + `01-VERIFICATION.md`; run current build/check/Story; update only with actual observations | Existing records ✓; Phase 4-dependent rows ❌ blocked; pending real-host rows ❌ pending |

### Sampling Rate
- **Per documentation commit:** check matrix row completeness/status labels and neutral-path/privacy audit; no production code diff unless explicitly scoped.
- **Per wave/merge:** rerun `cargo check -p opencode-feature-workspace-registry --offline`, `cargo check -p opencode-desktop --offline`; record build/check class separately.
- **Phase gate:** run full command list (feature/desktop check, feature clippy, desktop build, guardrails, web.ps1 -Check diagnostic); run/record optional model/Story probes; finalize acceptance matrix with exact statuses; verify deferred list and all pending/blocked caveats are present; no evidence upgraded.

### Wave 0 Gaps
- [ ] Retained acceptance matrix document with A1–A7, A9, A12–A14, A11 fold/scroll, A-1 rows; pending/blocked labels for Phase 4-dependent rows and unresolved real-host items.
- [ ] HIST regression record documenting official code audit targets, code-audit status, model/Story (if run), and pending live/real-host rows.
- [ ] Current-HEAD build/check outcomes (commands + results) recorded separately; `web.ps1 -Check` diagnostic status recorded honestly.
- [ ] Deferred items table with A8/MENT, A10/UI-06, UI-05 waterline, REG-10 probe, orphan expanded-key maintenance marked not delivered.
- [ ] Privacy/hygiene diff audit (neutral fixture paths only; no tests; baseline requirement docs/images unmodified).

## Security Domain

> Phase 5 adds no authentication, session management, cryptography, network, or storage code. Security focus is privacy of evidence, integrity of verification claims, and not introducing code/dependency/test changes during regression-only acceptance.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | No | No auth changes; official host/server identity untouched. |
| V3 Session Management | No | No new session state machine; official copy/fork/revert behavior only verified. |
| V4 Access Control | No | No permission model changes; server scope isolation remains existing behavior. |
| V5 Input Validation | Yes (verification/privacy) | Neutral paths/titles/session examples only; acceptance docs/commands reject personal paths, credentials, real session IDs, tailnet hostnames; official HIST code handles message text safely. |
| V6 Cryptography | No | No cryptographic changes; no new dependency or network request. |

### Known Threat Patterns for this Acceptance/Regression Stack
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Evidence upgrade (Story/build/check presented as real-host acceptance) | Repudiation / Integrity | Keep three classes separated with explicit status; every row cites evidence class and reference; pending/blocked left explicit. |
| Personal path/session ID/token leak into acceptance docs/Story/logs | Information Disclosure | Neutral fixture paths only (`D:/work/alpha`, `/work/alpha`); rerun guardrail private-strings; no raw logs/secrets; copy only on explicit user action. |
| Regression introduced into official HIST flows or duplication of implementation | Tampering | No production edits under regression-only scope; grep/diff audit confirms official `features/history`/server untouched; no second copy/undo implementation. |
| Added tests/dependencies/toolchain install changing repo surface | Tampering / Supply chain | No tests under `packages/desktop`; no Cargo/dep changes; do not install `wasm-bindgen`; guardrails arch-check/file-size/tables-check. |
| Snapshot Git restore claimed when non-Git/non-snapshot only rolls back messages/draft | Repudiation | State the limitation explicitly in matrix/HIST record; live observation required for snapshot Git file restore; code audit cites `Snapshot.enabled`/`tooBroad`/stage behavior. |

## Sources

### Primary (HIGH confidence)
- Phase 5 inputs read this session: `.planning/phases/05-retained-scope-acceptance-hist-regression/{05-CONTEXT.md,05-DISCUSSION-LOG.md}`; `.planning/{PROJECT.md,ROADMAP.md (Phase 5 lines 62-83),REQUIREMENTS.md,STATE.md,TODOS.md}`; `.planning/phases/03-registry-sidebar-interactions-persistence/{03-REAL-HOST-GATE.md,03-VERIFICATION.md,03-REVIEW.md,03-01-SUMMARY.md}`; `.planning/phases/02-custom-sidebar-layout-mode-navigation-surface/02-VERIFICATION.md`; `.planning/phases/01-feature-crate-foundation-registry-model/01-VERIFICATION.md`; `.planning/phases/04-session-projection-status-relative-time/{04-CONTEXT.md,04-RESEARCH.md,04-01-PLAN.md}`; `packages/desktop/AGENTS.md`; `docs/designs/workspace-registry-v2-staged-implementation.md`; `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md:253-320`.
- Official HIST source read this session: `packages/desktop/features/history/src/{lib.rs:1-20, rewind/mod.rs:1-792, fork/mod.rs:1-794, rewind/machine.rs, fork/machine.rs}`; `packages/desktop/crates/opencode-runtime/src/machines/{rewind.rs:1-355, fork.rs:1-166}`; `packages/desktop/crates/session-view/src/{copied.rs:1-732, timeline/parts.rs:1-560, timeline/parts_ui.rs:185-264, timeline/tail/settled.rs:75-179}`; `packages/desktop/apps/desktop/src/session/timeline/{rewind.rs:1-757, fork.rs:1-219, fork/split.rs:265-334}`; `packages/desktop/apps/desktop/src/shell/menus/popup/context.rs:1-432`; `packages/desktop/apps/desktop/src/shell/chrome/status_toast.rs:175-204,300-344`; `packages/desktop/apps/desktop/src/session/events/incoming.rs:286`; `packages/desktop/apps/desktop/src/stories/timeline/rewind.rs:1-83`; `packages/desktop/apps/desktop/src/stories/order.rs:56-57`.
- Server/core revert + snapshot read this session: `packages/core/src/session/revert.ts:1-127`; `packages/core/src/session/session.ts:310-356`; `packages/core/src/snapshot.ts:1-269`; `packages/server/src/handlers/session.ts:490-599`; `packages/desktop/crates/opencode-kit/src/session_ops.rs:100-179`; `packages/desktop/crates/opencode-kit/src/client/worker/writes.rs:160-229,490-505`.
- Environment/code probes this session: shell line counts for registry/HIST files; `git status --short`/`git branch --show-current`/`git log -1 --oneline`; `wasm-bindgen`/`target/web`/debug binary probe; feature src listing.

### Secondary (MEDIUM confidence)
- Prior-phase records (`03-REAL-HOST-GATE.md` §1–§5, `03-VERIFICATION.md`, `02-VERIFICATION.md`, `01-VERIFICATION.md`) are treated as recorded history with their stated caveats, not new observations in this session.
- Story variants `Timeline/Rewind`/`Timeline/Fork` are verified as registered from source, not executed in this research pass.

### Tertiary (LOW confidence / pending)
- No live real-host or attended visual/theme/RTL/narrow/reduced-motion observations were performed this session; Web localStorage gate remains blocked by missing `wasm-bindgen` and absent served bundle; non-local scope isolation pending; snapshot Git file-restore live behavior pending. None is claimed as passed.

## Metadata

**Confidence breakdown:**
- Existing evidence inventory and Phase 4 blocker state: HIGH — read planning records and probed repository/environment this session.
- Official HIST behavior/code audit: HIGH for read code paths and file:line references; MEDIUM for live parity/feedback UX nuances (menu copy feedback, fork pending visual disable) requiring live observation/user confirmation.
- Retained acceptance statuses: HIGH for what is recorded/pending/blocked; real-host/visual/live outcomes remain LOW/pending by design.

**Research date:** 2026-12-27
**Valid until:** 2027-01-05 (short-lived because Phase 4 execution may change feature/adapter/Story files and real-host blockers/toolchain availability may change; re-check after Phase 4 executes).
