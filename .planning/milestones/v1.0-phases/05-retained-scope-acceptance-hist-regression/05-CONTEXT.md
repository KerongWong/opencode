# Phase 5: Retained-Scope Acceptance & HIST Regression - Context

**Gathered:** 2026-12-27
**Status:** Ready for planning

<domain>
## Phase Boundary

Close the retained v2 scope (A1–A7, A9, A12–A14, A11 fold/scroll part, and A-1) with a traceable acceptance matrix, and verify the official HIST-01..05 message copy / fork / revert / Undo flows as regression-only (no reimplementation). Record model/Story evidence, build/check evidence, and real-host evidence separately, archive deferred items explicitly, and keep X-06/X-07 privacy and evidence discipline. Deferred A8/MENT `@` short paths, A10/UI-06 add-after-auto-open, UI-05 session waterline, REG-10 directory availability probe, and orphan expanded-key maintenance are not delivered in this round.

</domain>

<decisions>
## Implementation Decisions

### Acceptance scope and evidence
- Build the retained-scope acceptance matrix from the requirement-v2 §6.1 scenarios A1–A7, A9, A12–A14, A11 fold/scroll part, and A-1, mapping every row to observed evidence or an explicit pending/blocked status; never infer a pass from a different evidence class.
- Evidence classes stay strictly separated: model/Story observations (`Workspaces/Registry`, `persists() == false`), build/check observations (feature/desktop cargo checks, feature clippy, desktop build, guardrails, `web.ps1 -Check` diagnostic), code audit, and real-host observations (native SQLite full-exit/restart, served Web localStorage reload, real local + distinct non-local server scope, live pointer/keyboard/focus/theme/RTL/narrow/reduced-motion matrix).
- Phase 3 `03-REAL-HOST-GATE.md` observations already recorded (including extended native §§4–6) may be referenced with exact caveats: native SQLite partial observations, Web local-scope localStorage partial observation with confirmed Windows/wasm `HostPlatform` path-rejection caveat, native local + non-local server scope isolation observed with a separate HTTP server, mode-off rows unchanged observed, and 1000px Narrow path observed. Still pending/blocked: Web non-local scope switching, full visual/theme/RTL/narrow/reduced-motion matrix, remaining no-op/focus/reachability/quick-new checks, and Web full pass. No evidence class is upgraded.

### HIST-01..05 regression-only verification
- Treat official Rune message menu / message actions (`Copy message`, `Fork from here`, `Revert to here` / `Undo`) and message bottom actions as existing official functionality. Verify behavior completeness and no regression with Custom sidebar enabled/disabled; do not add a second copy/undo implementation, do not port the historical branch implementation, and do not introduce new dependencies/tests/i18n keys.
- Verify user and assistant copy content completeness (user includes full `@path`, assistant text portion), lightweight success feedback and empty-message guard; fork boundary/context and parent/child/busy restrictions; revert/Undo behavior including draft restore and focus, snapshot-enabled Git file restore versus non-Git/non-snapshot message/draft-only limitation, failure/timeout UI restoration, in-progress disable, and sub-session fork/revert restrictions.
- Where official flow behavior can only be confirmed on a real host or by live UI interaction, record code-audit findings separately and mark live/real-host acceptance as pending rather than claiming a live pass without observation.

### Isolation, hygiene, and deferred record
- Verify with Custom sidebar off: zero Registry storage reads/writes and no UI/behavior changes; official Tabs/Sessions/Projects and HIST flows remain unchanged; the custom sidebar does not bypass or break official actions.
- Run build/check verification: `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline`, `cargo check -p opencode-desktop --offline`, `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`, `cargo build -p opencode-desktop --offline`, `pwsh scripts/guardrails.ps1`, and `pwsh scripts/web.ps1 -Check` as diagnostic only (the served Web debug bundle and `wasm-bindgen-cli 0.2.129` were produced during Phase 3 gate §6 work; do not install/upgrade further toolchains).
- Privacy/hygiene: neutral fixture paths and titles only (e.g. `D:/work/alpha`, `/work/alpha`); no personal directories, usernames, hostnames, real session IDs, credentials, tokens, or large private logs in docs/Story/evidence; no automated tests under `packages/desktop`; no production-code changes unless a clear regression is found and explicitly scoped; no new App fields/dependencies/Cargo/core/protocol/server/TUI/pinned Rune changes.

### Baseline, dependency and audit constraints
- Phase 5 depends on Phases 1–4 and is an acceptance/regression phase: Phase 4 code execution and verification remain a prerequisite before final retained-scope sign-off; if Phase 4 is not yet executed, the plan records that blocker and keeps affected retained rows pending rather than marking them passed.
- Preserve Phase 1–3 persisted semantics/documents/hydration/dialog/scroll behavior; known `03-REVIEW` IN-02/IN-03 carryovers remain listed as non-blocking unless the acceptance audit observes a real defect.
- The output is an evidence archive/acceptance report and HIST regression record, not new product behavior; deferred items are recorded as not delivered.

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md`: separated evidence classes, native SQLite observations (§4–§5), and explicit pending/blocked real-host/visual items.
- Phase 1–3 verification/review/security artifacts under `.planning/phases/01-*`, `02-*`, `03-*`: requirement coverage, Story commands, guardrails, and known open observations.
- Official Rune message menu / history / rewind implementation and Story fixture harness (`Workspaces/Registry`, headless `--fixture`/`--variant`/`--script`/`--tree` observations).
- `packages/desktop/AGENTS.md` and `scripts/guardrails.ps1` constraints: no automated tests under `packages/desktop`, <=800-line file budgets, architecture checks, i18n tables, privacy checks.

### Established Patterns
- Evidence separation and explicit pending/blocked labels; never upgrade model/Story or build/check evidence into real-host proof.
- Feature-owned Registry rules with thin desktop adapter; no duplicate official copy/undo/status implementations.
- Documentation-only acceptance artifacts with neutral paths and exact command/observation records.

### Integration Points
- `.planning/ROADMAP.md`, `.planning/REQUIREMENTS.md`, `.planning/STATE.md`, `TODOS.md`: retained/deferred requirement mapping and phase progress.
- `.planning/phases/05-retained-scope-acceptance-hist-regression/`: acceptance matrix, HIST regression record, evidence archive and final verification.
- `packages/desktop/apps/desktop/src/features/history` / message menu / session view official flows and `packages/desktop` Story/check commands: audit/observation targets only.

</code_context>

<specifics>
## Specific Ideas

- Acceptance matrix rows should identify scenario, requirement ID(s), evidence class, exact command/observation reference, observed outcome, and pending/blocked status; no row may claim real-host acceptance without a recorded observation.
- HIST verification should cite official file/behavior evidence and distinguish code-audit observations from live host observations; snapshot file restore only applies to snapshot-enabled local Git workspaces and must state the non-Git/non-snapshot limitation.
- Final acceptance should explicitly enumerate deferred items and remaining pending/blocked real-host items, including the Web Windows/wasm `HostPlatform` path-rejection caveat, Web non-local scope switching, full visual matrix, and any Phase 4-dependent rows.

</specifics>

<deferred>
## Deferred Ideas

None new within Phase 5; deferred items A8/MENT, A10/UI-06, UI-05 waterline, REG-10 availability probe, and orphan expanded-key maintenance remain out of scope and are recorded in `TODOS.md` / `STATE.md`.

</deferred>

---

*Phase: 5-Retained-Scope Acceptance & HIST Regression*
*Context gathered: 2026-12-27*
