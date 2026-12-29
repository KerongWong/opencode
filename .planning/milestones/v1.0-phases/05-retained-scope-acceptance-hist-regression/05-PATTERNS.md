# Phase 5: Retained-Scope Acceptance & HIST Regression - Pattern Map

**Mapped:** 2026-12-27
**Files analyzed:** 11 planned new/modified artifacts (documentation, evidence records and bookkeeping only; no production source edits planned)
**Analogs found:** 11 / 11 (all docs/evidence analogs; 0 new product-code files)

Scope: acceptance matrix, HIST-01..05 regression-only record, separated evidence archive, real-host continuation record, and deferred record. No production-code edits, no new dependencies/i18n keys/tests. All cited `packages/**` source paths pass `git ls-files` (1 each).

**Prerequisite state to record (current, do not paper over):**
- **Update (2026-12-29, current state):** Phases 1–4 are implemented and verified — `01-VERIFICATION.md`, `02-VERIFICATION.md`, `04-VERIFICATION.md` passed; `03-VERIFICATION.md` passed after `03-REAL-HOST-GATE.md §8`. Phase 4 has `04-01-SUMMARY.md`, `04-02-SUMMARY.md`, `04-VERIFICATION.md` status passed 10/10 with deferred items; `04-UAT.md` remains `status: diagnosed`/unreconciled (Tests 1–3 and 5 pass; Test 4 issue G-04-4 with gap status failed, closed per `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F; Test 6 blocked/deferred for Web/BootedDirty carryovers). HEAD is `dae1c7f3ba`; uncommitted 04-02 files `state.rs`/`lib.rs`/`row_view.rs` are part of the verified working tree and must remain uncommitted. `wasm-bindgen-cli 0.2.129` and `packages/desktop/target/web` (existing bundle built 2026-12-27, predates IN-03/Phase 4, not rebuilt) exist; `03-REAL-HOST-GATE.md` §8 records current-build Web local+non-local scope switching, native persistence/scope isolation, IN-03 saved-offset preservation without auto-retry, ACT-04 removal reachability, and §8.5 visual/focus cross-reference. Remaining pending/blocked items are the manual/live ones listed in `03-REAL-HOST-GATE.md` §8 and `04-UAT.md` Test 6, not a Phase 4 blocker. Earlier statements below describing Phase 4 as unexecuted or `wasm-bindgen`/served bundle as absent describe the pre-extension environment only.
- `.planning/TODOS.md` **does not exist** on disk (`Test-Path` false) although 05-CONTEXT line 53 and ROADMAP line 87 mention it. The tracked deferred-record analog is `.planning/STATE.md:91-101` (Deferred Items table) plus `.planning/REQUIREMENTS.md:105-137`.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `.planning/phases/05-.../05-ACCEPTANCE-MATRIX.md` (NEW) | acceptance matrix / report | requirement → evidence mapping (transform) | `.planning/phases/03-.../03-01-SUMMARY.md:199-229` (code-audit requirement table) + `03-VERIFICATION.md:82-103,191-219` (truth/coverage tables) + `03-REAL-HOST-GATE.md:28-46,190-197`; scenario source `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md:299-320` | role-match (no prior acceptance matrix exists) |
| `.planning/phases/05-.../05-EVIDENCE-ARCHIVE.md` (NEW) | evidence archive | separated evidence classes | `03-REAL-HOST-GATE.md:1-17,188-197,201-299`; `03-01-SUMMARY.md:154-196` | exact |
| `.planning/phases/05-.../05-REAL-HOST-GATE.md` (NEW; Phase 5 continuation, references `03-REAL-HOST-GATE.md` with caveats) | real-host gate record | manual/attended checklist + observation tables | `03-REAL-HOST-GATE.md` whole file | exact |
| `.planning/phases/05-.../05-HIST-REGRESSION.md` (NEW) | regression-only audit record | UI/request-response audit + Story + real-host checklist | `03-01-SUMMARY.md:199-229`; `03-REAL-HOST-GATE.md:112-123,142-150`; audit targets below | role-match (no HIST record exists) |
| `.planning/phases/05-.../05-VALIDATION.md` (NEW) | validation contract | manual/Story/build sampling | `03-VALIDATION.md:1-84`; `04-VALIDATION.md:1-73` | exact |
| `.planning/phases/05-.../05-SECURITY.md` (NEW) | security contract | threat register | `03-SECURITY.md:1-68`; `02-SECURITY.md:1-45` | exact |
| `.planning/phases/05-.../05-01-SUMMARY.md` (NEW) | summary + evidence map | report | `03-01-SUMMARY.md:116-303` | exact |
| `.planning/REQUIREMENTS.md` (reference only; NOT written by Phase 5 executor) | requirements traceability | doc update owned by close-out workflow | HIST lines 81-86, X-06/X-07 lines 95-96, Traceability lines 219-226, v2 deferred lines 105-137/232 | exact |
| `.planning/ROADMAP.md` (reference only; NOT written by Phase 5 executor) | Phase 5 checkbox + progress row | doc update owned by close-out workflow | Phase 5 block lines 74-83; progress table lines 100-106 | exact |
| `.planning/STATE.md` (reference only; NOT written by Phase 5 executor) | state + deferred/blocker record | doc update owned by close-out workflow | Deferred Items lines 91-101; Blockers/Concerns lines 87-89 | exact |
| `.planning/phases/05-.../05-VERIFICATION.md` (produced by verifier, not executor) | verification report | verification | `03-VERIFICATION.md:1-67` (YAML frontmatter), `:69-263` | exact |

**Scope note for the file classification table:** This Phase 5 plan executes/writes **only the five output documents** (`05-ACCEPTANCE-MATRIX.md`, `05-HIST-REGRESSION.md`, `05-EVIDENCE-ARCHIVE.md`, `05-REAL-HOST-GATE.md`, `05-01-SUMMARY.md`). Bookkeeping files (`REQUIREMENTS.md`, `ROADMAP.md`, `STATE.md`) and the validation/security/verification artifacts (`05-VALIDATION.md`, `05-SECURITY.md`, `05-VERIFICATION.md`) are reference inputs owned by close-out/verification workflows, not by the Phase 5 executor; `05-VALIDATION.md` and `05-SECURITY.md` are not modified by this plan.

## Pattern Assignments

### `05-ACCEPTANCE-MATRIX.md` — retained-scope acceptance matrix

**Analogs:** `03-01-SUMMARY.md:199-229`, `03-VERIFICATION.md:82-103,191-219`, `03-REAL-HOST-GATE.md:28-46,190-197`, `requirement-v2.md:299-320` (untracked baseline, read-only).

Copy the evidence-table shape from `03-REAL-HOST-GATE.md:28-46` (`| Scenario | Observed result | Class |` with every row ending `Model/Story only`) and the per-requirement audit shape from `03-01-SUMMARY.md:199-229` (`| Requirement | Code audit evidence (file:line) | Status |`). Recommended Phase 5 row columns (05-CONTEXT line 62):

```markdown
| Scenario | Req ID(s) | Evidence class | Exact command / observation reference | Observed outcome | Status |
```

Constrained vocabularies:
- **Evidence class**: `Model/Story`, `Build/check`, `Code audit`, `Real-host (attended)`, `Real-host (synthetic-attendance caveat)` (four-class separation per 05-CONTEXT lines 17-19; Phase 3 gate used three classes plus code audit, see `03-REAL-HOST-GATE.md:11-17`).
- **Status**: `Observed`, `Partially observed`, `Pending (manual/human-attended)`, `Blocked`, `Not delivered (deferred)` — copy status wording from `03-REAL-HOST-GATE.md:81-83,294-299`.

Scenario source rows to map (do not invent new scenarios):

| Scenario | Source | Requirement ID(s) / scope | Existing observed evidence to cite (with class) | Must stay pending/blocked in Phase 5 |
|---|---|---|---|---|
| A1 layout toggle | requirement-v2.md:301 | SET-01..06, VIS-03, PLUGIN-01 | `02-VERIFICATION.md` (Model/Story + Build/check); `03-REAL-HOST-GATE.md` §4/§6/§8.2 mode `registry` persisted/restarted | full visual/narrow manual matrix + switch-back official manual check |
| A2 same repo, two directories | :302 | REG-01/02/05/06, UI-03 | Path boundaries/Damaged Story §1; duplicate add §4/§5; `04-VERIFICATION.md` truth 1 + `04-UAT.md` Test 1 exact-directory root projection | two real same-repo clone dirs registered + manual attendance |
| A3 rename | :303 | ACT-01/02, REG-08 | Story; `03-REAL-HOST-GATE.md` §4/§5/§7 native synthetic incl. unchanged-save and empty/whitespace Save-disabled; §8.4 official rows untouched | attended dialog keyboard/focus + official project UI assertion |
| A4 remove & restore | :304 | ACT-03/04, REG-07, UI-07 | No-op guard Story §1; §4/§5/§7 remove/restore/re-add/cancel; §8.4 official search/open reachability + official session/project SHAs unchanged | Inbox path + manual attendance |
| A5 quick new draft | :305 | ACT-05, REG-06, REG-11 | code audit `open_draft_in`; §7 quick-new draft with folder selector/no Registry mutation; `04-UAT.md` Test 1 projection | draft reuse/directory-switch/focus remainder + after-send attribution + manual |
| A6 status icons | :306 | STAT-01..04, REQ-session-status-icons | Phase 4 verified passed (`04-VERIFICATION.md` truth 3; `04-01-SUMMARY.md` Story `Status & time`); `04-UAT.md` Test 2 pass + Test 5 contrast/reduced-motion (synthetic-attendance caveat) | manual visual attendance |
| A7 relative time | :307 | STAT-05/06, REQ-session-relative-time | Phase 4 verified passed (`04-VERIFICATION.md` truth 4; `04-01-SUMMARY.md` Story boundaries); `04-UAT.md` Test 5 typography/RTL/width + Test 6 times (synthetic-attendance caveat) | manual visual attendance |
| A9 copy & revert | :309 | HIST-01..05, REQ-message-copy-undo | see `05-HIST-REGRESSION.md` row assignments below (Code audit + Model/Story only) | Git snapshot restore + full live flows pending (not covered by 04-UAT/04-02) |
| A11 fold/scroll part (exclude UI-05 waterline, REG-10 unavailable) | :311 | UI-04, REG-09 | Story Sorting/fold/scroll §1; §4/§5/§6/§7/§8.2 collapse key delete/scrollTop>0 restore; §8.3 IN-03 saved offset preserved without auto-retry | full fold visual matrix + auto-retry limitation + manual attendance; UI-05/REG-10 deferred |
| A12 server isolation | :312 | REG-03 | §8.1 Web served local+non-local NUL keys/mutations/reload on existing bundle; §8.2 native current-build two-key isolation; `04-UAT.md` Test 6 native | Web Windows/wasm path limitation, Web Phase 4 projection, attended browser acceptance, manual |
| A13 isolation | :313 | PLUGIN-01/02, X-06, X-07, REG-11 | `02-VERIFICATION.md` mode-off headless zero Registry nodes; §6 native mode-off zero writes/restart; Phase 5 current-tree build/check (Task 3) | full official Tabs/Sessions/Projects manual flow regression + rapid stress |
| A14 visual & interaction | :314 | VIS-01..04, X-02/03 | §8.5 cross-referenced `04-UAT.md` Test 5 (light/dark/night-sky/raised contrast, RTL/LTR, widths 136/200/248/640, narrow, reduced-motion ring, a11y/UIA) + `04-02-SUMMARY.md` Cases A–F | dialog/high-contrast workspace states, dialog/menu RTL, reduced-motion scroll/dialog transition, workspace header UIA, manual visual attendance; A8 deferred |
| A-1 Open tabs strip | REQUIREMENTS.md:47 | UI-01 exception, REG-05 | `02-VERIFICATION.md` headless Registry tree (Model/Story); code audit | live activation/focus pending |

Rules to restate on the matrix header (copy wording from `03-REAL-HOST-GATE.md:11-17`): never upgrade a row's class; a row may only claim real-host acceptance when a dated observation is recorded; pending/blocked rows cite their blocker explicitly (attended manual visual matrix, Windows/wasm path limitation, `BootedDirty` timing, IN-03 late-growth auto-retry, Inbox removal path, ACT-05 remainder, HIST live flows; no Phase 4 blocker remains).

### `05-EVIDENCE-ARCHIVE.md` + `05-REAL-HOST-GATE.md` — evidence classes and real-host record

**Analog:** `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` (frontmatter lines 1-7, class preamble lines 11-17).

Reuse this structure and wording:

1. **Frontmatter** (`03-REAL-HOST-GATE.md:1-7`):
```markdown
---
phase: 05-retained-scope-acceptance-hist-regression
plan: 01
gate: retained-scope-acceptance
status: partial
created: "2026-12-27"
---
```
2. **Evidence-class preamble** (`:11-17`) — keep the numbered list "This record keeps the three evidence classes separate and never upgrades one into another", with `persists() == false` caveat and the no-automated-test sentence; add "Code audit" as a fourth listed record (05-CONTEXT line 18).
3. **§1 Model/Story evidence** (`:21-48`): command shape copied verbatim:
   - `cargo run -q -p opencode-desktop --offline -- --list-stories` includes `"path": "Workspaces/Registry"` (`03-REAL-HOST-GATE.md:25`; registration also `apps/desktop/src/stories/order.rs:152`, `tables-check` enforced).
   - `--fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant <name> --settle --at 1.0 --tree <temp>/<name>.json` with `--script <temp>/key-<x>.json` (`:26`).
   - Existing variants (`apps/desktop/src/stories/shell/workspace_registry.rs`): `Empty`, `Lifecycle`, `Damaged document`, `No-op guard`, `Sorting, fold and scroll`, `Path boundaries`, and `Status & time` (Phase 4 executed; recorded in `04-01-SUMMARY.md` and re-run in `04-VERIFICATION.md`).
   - HIST Story surfaces (model/Story only): `Timeline/Rewind` variants `Rewound`/`Message menu` with keys `u` (undo last), `d` (redo all), `z` (undo on toast); `Timeline/Fork` variants `Dialog`/`Forked session` with keys `o` (open fork dialog), `f` (fork from latest) — `apps/desktop/src/stories/timeline/rewind.rs:10-24,80-83`. Record command + output in the same table + class suffix.
4. **§2 Build/check evidence** (`:52-65`): table `| Command | Outcome | Class |`; use the six commands fixed by 05-CONTEXT line 28:
```markdown
| Command | Outcome | Class |
|---|---|---|
| `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | <exit/result> | Build/check |
| `cd packages/desktop && cargo check -p opencode-desktop --offline` | <exit/result> | Build/check |
| `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | <exit/result> | Build/check |
| `cd packages/desktop && cargo build -p opencode-desktop --offline` | <exit/result> | Build/check |
| `cd packages/desktop && pwsh scripts/guardrails.ps1` | <expected `guardrails: ok (14/14 passed)`> | Build/check |
| `cd packages/desktop && pwsh scripts/web.ps1 -Check` | <diagnostic only> | Build/check diagnostic |
```
   Follow with the guardrails-confirmation paragraph style (`:65`: arch-check counts, file-size 0 errors, tables-check, plugin-props/external-open/private-strings/motion-check) and the current Web environment facts: `wasm-bindgen-cli 0.2.129` installed in Phase 3 §6; `packages/desktop/target/web` present as the debug bundle built 2026-12-27 (predates IN-03/Phase 4, not rebuilt; §8.1 observed on it); no further toolchain install/upgrade; `HostPlatform::current()`→Linux wasm path-rejection caveat remains.
5. **§3 Real-host checklists** (`:85-184`): use `| Check | Status | Observation / expected evidence |` tables with status labels `pending (manual/human-attended)` and `blocked/pending`; do not duplicate §3.1–§3.4 content — cite `03-REAL-HOST-GATE.md:85-184` and list only Phase 5 residual rows (05-CONTEXT line 19, 64). Key reusable anchors: SQLite DB `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` (`:87`), `state` query with `hex(key)` (`:91-95`), "SQL only updates a row when `value` differs" pairing note (`:97`), scope key shapes (`:154-160`), visual backstop table (`:174-184`).
6. **§4/§5 Dated real-host sessions** (`:201-299`): additive dated sections with `| Observed check | Result |` tables; include the synthetic-attendance caveat verbatim in spirit (`:225`, `:270`): "real-host evidence with synthetic-attendance caveat, not manual/human-attended evidence and not Story/build evidence." Neutral scratch setup to copy (`:87,203,228-229,274`): `D:\rune-verify\scratch`, `folder-a`, `folder-b`, `scroll-01`…`scroll-12` — no personal paths/usernames/hostnames/real session IDs.
7. **Gate Summary table** (`:188-197`) `| Evidence class | Result |` and the explicit "Still pending / blocked" list (`:219`, `:294-299`) carried forward unchanged into Phase 5 with exact caveats.

### `05-HIST-REGRESSION.md` — HIST-01..05 regression-only record

**Analogs:** `03-01-SUMMARY.md:199-229` (audit table), `03-REAL-HOST-GATE.md:112-123,142-150,174-184` (checklist table), `03-VERIFICATION.md:191-219` (requirement coverage).

Proposed checklist columns:

```markdown
| HIST ID | Check | Evidence class | Audit target / observation ref | Expected / observed | Status |
```

Audit targets (tracked source; cite `file:line`, never re-implement anything):

| HIST / claim | Audit target (tracked source) | Observed pattern |
|---|---|---|
| Official menu items & order | `packages/desktop/features/history/src/rewind/mod.rs:637-673` (`message_items`) | Reply: time group + `copy` (`ui.message.copyMessage`) `enabled(!reply.trim().is_empty())` (`:643`); delivered user: copy (`:657`), child sessions return after copy only (`:658-661`, cites official `timeline-actions.ts:36-45`), fork `enabled(!busy)` (`:665`), latest user → `ui.message.undoMessage` / older → `ui.message.revertMessage` (`:666-670`), separator + revert item; pending steer: queue/delete + copy (`:650-664`) |
| Menu dispatch | `rewind/mod.rs:676-694` (`run_message_item`) | `copy` → `tx.copy(body)` (`:679-683`); `fork` → `host.fork_from_message` (`:684`); `revert` → `tx.animated()` + `rewind_to` (`:685-690`); `delete` → `withdraw_pending` |
| Copy content (user) | `crates/session-view/src/timeline/parts.rs:89-128` (`copy_prompt_button`); `rewind/mod.rs:720+` (`message_body`); `parts.rs` user text source | Lazy transcript lookup of `Message::User { text }` (`:110-121`), `tx.copy(copied)` + `copied::mark_copied_str` (`:122-125`); user copy is stored prompt text (which carries full `@path` tokens) — confirm via Story/real-host observation, do not infer from code alone |
| Copy content (assistant) | `rewind/mod.rs:697-709` (`reply_body`); `crates/session-view/src/timeline/tail/settled.rs:100-112,133-178` (`copy_button`/`copy_press`) | Joins only `Part::Text` non-blank parts with blank line (`:697-709`); footer Copy button label `ui.message.copyResponse` / `ui.message.copied` (`:134`), `tx.copy(body)` + tick (`:174-177`), inert hidden when disabled (`:108-111`), skips while draining/waiting (`:143`) |
| Copy empty guard | `rewind/mod.rs:643,657`; `tail/settled.rs:100-112`; context `has_copyable_message_text` `apps/desktop/src/shell/menus/popup/context.rs:181-229` | Menu items disabled when trimmed body empty; footer button inert when `enabled` false; menu fallback copy item guarded |
| Lightweight copy feedback | `crates/session-view/src/copied.rs:25-27,34-56` (`SHOW = 2.0`, `Feedback::Copied` tick state machine); `parts.rs:101,124`; `tail/settled.rs:104-106,176`; `status_toast` not involved | Icon swaps to tick ~2 s for bottom hover buttons; menu copy path (`context.rs:379-383`) calls `tx.copy` only — record actual observed behavior, do not claim a toast that does not exist |
| Touch context menu copy fallback | `apps/desktop/src/shell/menus/popup/context.rs:30,177-178,244-272,379-383` | `COPY_MESSAGE = "message-copy"`; `rewind::message_items` already includes `"copy"` (`:251-255`); `copyable_message_text` → `tx.copy` |
| Official i18n keys unchanged (X-04) | `crates/opencode-i18n/locales/official/en.json:2543,2546,2548,2554,2557-2562,2570,1812-1813` | `ui.message.copyMessage`, `copyResponse`, `copied`, `forkMessage`, `moreActions`, `moveToQueue`, `pending`, `revertMessage`, `undoMessage`; `session.rewind.toast.title/undo`; no rune locale key edits required |
| Fork boundary/context + root/busy restriction | `packages/desktop/features/history/src/fork/mod.rs:40,140,252-269,274-330`; `apps/desktop/src/session/timeline/fork.rs:157-170`; `apps/desktop/src/session/timeline/fork/split.rs:99,131,261,500` | `FORK_OVERLAY_ID = "dialog.fork"`; `is_root_session` (`:252-254`), `can_fork_session` (`:266-269`), `fork_target` returns false for child (`:280-284`); one in-flight fork state (`:140`); `PendingAction::ForkFrom` deferred replay guard (`fork/split.rs:99,131`) |
| Revert/Undo + draft restore | `rewind/mod.rs:210-238` (`draft_from_message_with`), `:243-282` (`rewind_to`), `:286-295` (`undo_last`), `:298-308` (`redo_revert`), `:312-333` (`undo_rewind`) | Restores prompt text/pills/attachments/paths/context/quotes (`SavedDraft` fields; `mention::user_path_attachments`, `mention::user_mentions`, `model::user_file_mentions`, `mention::session_tokens` `:733-760`); bad state/toast failure at `:332` (`common.requestFailed` / `rune.send.disconnected`); stale attempt guard `:316-327` |
| Undo Toast & footer actions | `rewind/mod.rs:533-562` (`user_actions`); `apps/desktop/src/session/timeline/rewind.rs:73-95,186,225-235`; `apps/desktop/src/shell/chrome/status_toast.rs:147-150,187-189,318-322` | Footer buttons Fork / Undo (`latest`) or Revert to here; busy renders inert + 0.5 opacity (`:549-553`); subagent returns `None` (`:538`); `toast_rewound` → `status_toast::rewound` ("Reverted" + "Undo") |
| Failure/timeout UI restore & in-progress disable | `packages/desktop/crates/opencode-runtime/src/machines/rewind.rs` (`TIMEOUT_SECS = 30.0` :150, `DOUBT_SECS = 60.0` :153, `State::Doubtful`, `Rollback`, `Effect::Undo`); `rewind/mod.rs:8-11` header; `:94-106` (`busy`/`busy_on`); `:198-206` (`can_undo_session`/`can_redo_session`); `apps/desktop/src/session/timeline/rewind.rs:105-120,456-480` | 30 s timeout rolls back timeline/running/draft + failure toast; busy disables menu items and `/undo`/`/redo`; `session.revert.staged/cleared/committed` event projection; deferred replay snapshot skip if state/draft changed across chunk load |
| Sub-session fork/revert restriction | `rewind/mod.rs:174-175` (`can_rewind_session`: root only), `:538`; `fork/mod.rs:252-254,266-269,280-284`; menu `:658-661` | Root-only via `parent.is_none()`; child sessions omit fork/revert/pending |
| Snapshot file restore vs non-Git limitation | `packages/core/src/session/revert.ts:24-69` (`stage`), `:51` restore, `:54-58` diff, `:76-88` (`clear` restores files), `:106` `files === false` bypass, `:118-126` assistant snapshot rows after boundary; `packages/core/src/snapshot.ts:131,133-143,242-247` | Snapshot enabled only `location.vcs?.type === "git" && state.get().enabled` (`:131`); root/home "too broad" capture skipped (`:133-143`); `restore` errors "Snapshots are disabled" when disabled (`:242-247`); non-Git/non-snapshot dirs roll back messages/draft only — state this limitation explicitly, never claim files always restore |
| Custom sidebar does not bypass/break | grep audit (observed: zero matches) — `rg -n -i 'rewind|fork_from|message_items|copyMessage|undo' packages/desktop/features/workspace-registry packages/desktop/apps/desktop/src/workspace/registry.rs packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` → empty; plus `git diff` proving no edits under `features/history`, `crates/session-view`, `shell/menus/popup/context.rs`, `session/timeline/rewind.rs`, `machines/rewind.rs` | Registry feature has no coupling to history/menu flows; record the empty-grep command + output and clean diff as **Code Audit** evidence |

Evidence-class rules for HIST rows: code-audit and Story rows are `Code audit` / `Model/Story`; live UI behavior (copy content on real message, Git snapshot file restore, timeout rollback, focus after draft restore) that needs a real host stays `Pending (manual/human-attended)` / `Pending (real host)` (05-CONTEXT line 24). Never add a second copy/undo implementation, port the old branch, add i18n keys/dependencies/tests (05-CONTEXT line 22).

### `05-VALIDATION.md` — validation strategy

**Analog:** `03-VALIDATION.md:1-84` (also `04-VALIDATION.md:1-73` as a not-yet-executed precedent with `status: draft`, pending map).

Copy structure: frontmatter (`phase`, `slug`, `status`, `nyquist_compliant: false`, `wave_0_complete: true`, `created`), `## Test Infrastructure` table (`Framework` = "None under `packages/desktop` (repo rule: no automated tests); verification via ..."; `Config file: none`; `Quick run command`; `Full suite command`; `Estimated runtime`), `## Sampling Rate` bullets, `## Per-Task Verification Map` (Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status with `? pending` legend `:45`), `## Wave 0 Requirements` (existing infra covers all — no test files added), `## Manual-Only Verifications` (Behavior | Requirement | Why Manual | Test Instructions), `## Validation Sign-Off` checkboxes with `nyquist_compliant: false` kept for manual-only phase, `## Validation Audit` metric table.

### `05-SECURITY.md` — security contract

**Analog:** `03-SECURITY.md:1-68` (and `01-SECURITY.md`, `02-SECURITY.md` for threat-register row style).

Copy frontmatter (`phase`, `slug`, `status`, `threats_open`, `asvs_level: 1`, `created`), `## Trust Boundaries` table (`Boundary | Description | Data Crossing`), `## Threat Register` (`Threat ID | Category | Component | Severity | Disposition | Mitigation | Status`), `## Accepted Risks Log`, `## Security Audit Trail`, `## Sign-Off`. Phase 5 relevant boundary/row analog: evidence records → verification trust and docs/fixtures privacy (`03-SECURITY.md:25,38` T-03-06; `01-SECURITY.md` T-01-04); supply-chain/no-toolchain-install row analog T-03-SC (`03-SECURITY.md:39`); use `T-05-xx` / `T-05-SC` numbering following the existing pattern.

### `05-01-SUMMARY.md` — summary and evidence map

**Analog:** `03-01-SUMMARY.md` headings (`:116-303`): Performance, Accomplishments, Task Commits, Files Created/Modified, `Evidence — Class 1: Model/Story (not real-host evidence)`, `Evidence — Class 2: Build/Check (not real-host evidence)`, `Evidence — Class 3: Real-Host Gate Status (pending/blocked, never claimed passed)`, `Code Audit — <requirements>` table, `Code Audit — Constraints and Structural/Manifest Confirmation`, Decisions Made, Deviations from Plan, Issues Encountered, Outstanding Pending Items, Next Phase Readiness, Self-Check: PASSED. Keep the class-separated headings verbatim so downstream verification can grep them.

### Bookkeeping updates (`.planning/REQUIREMENTS.md`, `.planning/ROADMAP.md`, `.planning/STATE.md`)

- `REQUIREMENTS.md`: HIST-01..05 (`:81-85`) and X-06/X-07 (`:95-96`) checkboxes; Traceability rows (`:219-226`) currently `Pending`; `REQ-message-copy-undo` (`:86`) traced to HIST-01..05 per CR-03 (`STATE.md:73`). Leave v2 deferred items (`:105-137`) unmapped and referenced as not delivered (`:232`).
- `ROADMAP.md`: Phase 5 success criteria (`:78-82`), Phase 5 checkbox (`:17`), progress row (`:106` currently `0/TBD Not started`).
- `STATE.md`: Deferred Items table (`:91-101`) must list A8/MENT-01..08, UI-06/A10, UI-05, REG-10, orphan expanded-key maintenance as deferred/not delivered; Blockers/Concerns (`:87-89`) carries the carried real-host limits. Phase 5 does not edit bookkeeping (`REQUIREMENTS.md`, `ROADMAP.md`, `STATE.md`); those updates belong to close-out/verification workflows.
- Evidence-discipline warning to honor: `03-VERIFICATION.md:229,258` flags the Phase 3 drift where ROADMAP/REQUIREMENTS marked Phase 3 complete/`[x]` while Traceability was `Pending` and the real-host gate was still pending. Phase 5 must not repeat that: mark only rows whose evidence class supports them, and keep pending/blocked items explicit (`ROADMAP.md:82`).

## Shared Patterns

### Privacy / neutral paths (X-06)
**Source:** `packages/desktop/AGENTS.md:46`; `REQUIREMENTS.md:95`; `03-REAL-HOST-GATE.md:87,203,228-229,274`; guardrail `scripts/guardrails/private-strings.mjs` (`AGENTS.md:38`).
**Apply to:** every Phase 5 doc, evidence table, Story command output.
- Neutral fixture/scratch paths/titles only: `D:/work/alpha`, `/work/alpha`, `D:\rune-verify\scratch`, `folder-a`/`folder-b`, `scroll-01`…`scroll-NN`.
- Never record personal directories, usernames, hostnames, real session IDs, credentials, tokens, or large private logs (05-CONTEXT line 29; `03-REAL-HOST-GATE.md:168`).
- Redact DB path as `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` (`03-REAL-HOST-GATE.md:87,106`).
- Byte-identical documents/SHA-256 hashes are acceptable evidence (e.g. `03-REAL-HOST-GATE.md:288`), but do not paste large private logs.

### No tests / no production changes / line budgets
**Source:** `packages/desktop/AGENTS.md:22-28,33-38,41-44`; `REQUIREMENTS.md:96,150`; `03-VALIDATION.md:49-51`; `03-SECURITY.md:37,39`.
**Apply to:** all Phase 5 work.
- No automated tests under `packages/desktop` (no `#[test]`/`#[cfg(test)]`, `tests.rs`, fixtures-as-assertions); Story is observation only (`persists() == false` for Registry).
- Documentation-only phase: no production-code edits unless a clear scoped regression is found and explicitly approved (05-CONTEXT line 29); no new App fields (`struct App <= 94` effective), no new dependencies/Cargo/lock/core/protocol/server/TUI/pinned Rune/i18n changes.
- If a regression fix is ever forced: `<= 800`-line hard cap in `apps/desktop/`, `features/`, hand-written `crates/`; 1,500-line repo ratchet (`AGENTS.md:33-34`); `StateSlots` + `Feature::register` pattern (`AGENTS.md:13`).
- Story variants kept in `apps/desktop/src/stories/order.rs` (`tables-check`, `AGENTS.md:37`); `Workspaces/Registry` at `order.rs:152`; `stories/shell/workspace_registry.rs` is 463 lines (has headroom if needed, but Phase 5 should not edit it).

### Build/check command set
**Source:** `05-CONTEXT.md:28`; `03-REAL-HOST-GATE.md:54-65`; `03-VALIDATION.md:20-24`; `03-01-SUMMARY.md:175-186`.
**Apply to:** `05-EVIDENCE-ARCHIVE.md`/`05-REAL-HOST-GATE.md` §2, `05-01-SUMMARY.md`, `05-VALIDATION.md`; run from repo root with explicit `cd packages/desktop && ...` prefix (never pass `--manifest-path` from root, `packages/desktop/AGENTS.md:3`).
- Feature check, desktop check, feature clippy `-D warnings`, desktop build, `pwsh scripts/guardrails.ps1`, `pwsh scripts/web.ps1 -Check` (diagnostic only; no toolchain install).
- Record exact command + outcome + class in a table; do not silently "fix" by installing `wasm-bindgen` or the wasm target (`03-REAL-HOST-GATE.md:73,133`).
- Known pre-existing desktop check warnings are acceptable to note as warnings (`03-REAL-HOST-GATE.md:59`).

### Evidence discipline (never upgrade classes)
**Source:** `03-REAL-HOST-GATE.md:11-17,188-197,264,299`; `REQUIREMENTS.md:96,316-320`; `03-VERIFICATION.md:258`.
**Apply to:** every acceptance/HIST/evidence table.
- Model/Story (`persists() == false`) ≠ real-host; build/check ≠ real-host; code audit ≠ live UI.
- Pending/blocked wording: `pending (manual/human-attended)`, `blocked/pending`, `real-host evidence with synthetic-attendance caveat` (keep these phrases for grepable consistency).
- Phase 3 observations may be cited with exact caveats from `03-REAL-HOST-GATE.md:201-299`; do not re-label them as attended or passed (05-CONTEXT line 19).

### Deferred record (not delivered)
**Source:** `STATE.md:91-101`; `REQUIREMENTS.md:105-137,232`; `ROADMAP.md:85-93`; `05-CONTEXT.md:71`.
**Apply to:** `05-ACCEPTANCE-MATRIX.md`, `05-01-SUMMARY.md`, `STATE.md`/`REQUIREMENTS.md` updates.
- Archive explicitly: `@` short paths MENT-01..08/A8 (REQUIREMENTS:109-119), add-after-auto-open UI-06/A10 (:121-125), session waterline UI-05/A11 part (:127-129), directory availability REG-10/A11 part (:131-133), orphan `expanded` key maintenance (:135-137).
- Mark as `Not delivered (deferred)`; do not create new deferred items (05-DISCUSSION-LOG line 29).

### HIST regression-only (no second implementation)
**Source:** `STATE.md:73` (CR-03); `REQUIREMENTS.md:81-86`; `requirement-v2.md:255-259,291`; 05-CONTEXT lines 21-24.
**Apply to:** `05-HIST-REGRESSION.md`, `05-ACCEPTANCE-MATRIX.md` A9/A14 rows, `05-01-SUMMARY.md`.
- Verify completeness/no-regression over existing official flows only; never add alternative copy/undo or port old branch; keep `features/history`, `crates/session-view`, `session/timeline/rewind`, `fork`, `context.rs`, `core/session/revert.ts`, `core/snapshot.ts` unmodified.

## No Analog Found

| Artifact / Need | Role | Data Flow | Reason / Substitute |
|---|---|---|---|
| `05-ACCEPTANCE-MATRIX.md` retained-scope matrix | acceptance report | requirement → evidence mapping | No prior acceptance matrix exists; compose from `03-01-SUMMARY.md:199-229` audit table + `03-VERIFICATION.md` coverage tables + untracked `requirement-v2.md:299-315` scenario table |
| `05-HIST-REGRESSION.md` | regression record | UI/request-response audit | No prior HIST record; use combined `03-01-SUMMARY.md` code-audit table + `03-REAL-HOST-GATE.md` checklist table |
| `.planning/TODOS.md` deferred ledger | register | — | File absent on disk and untracked; use `.planning/STATE.md:91-101` Deferred Items + `.planning/REQUIREMENTS.md:105-137` |
| Phase 4 model/Story evidence (A6/A7) | evidence source | — | Phase 4 executed/verified (`04-01-SUMMARY.md`, `04-02-SUMMARY.md`, `04-VERIFICATION.md` passed 10/10, `04-UAT.md` Tests 1–3/5 pass, Test 4 G-04-4 closed by 04-02 Cases A–F, Test 6 blocked/deferred); cite those and keep manual/live portions pending |

## Metadata

**Analog search scope:** `.planning/**` (all Phase 1–4 artifacts), `packages/desktop/AGENTS.md`, `packages/desktop/features/history/**`, `packages/desktop/features/workspace-registry/**`, `packages/desktop/apps/desktop/src/{session/timeline,shell/menus/popup,shell/chrome,stories,workspace}/**`, `packages/desktop/crates/{session-view,opencode-runtime,opencode-i18n}/**`, `packages/core/src/{session/revert.ts,snapshot.ts,session/revert.ts}`, `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md`.
**Files scanned:** ~30 planning artifacts + ~20 tracked source files (line-targeted greps/reads, no re-reads of ranges).
**Tracked-source check:** `git ls-files -- <path>` returns 1 for every cited `.planning/` artifact and `packages/**` source path; `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` returns 0 (untracked read-only baseline doc, per `03-VERIFICATION.md:90`); `.planning/TODOS.md` absent/untracked.
**Pattern extraction date:** 2026-12-27
