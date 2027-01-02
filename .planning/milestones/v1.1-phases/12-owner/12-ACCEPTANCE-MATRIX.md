---
phase: 12-owner
artifact: acceptance-matrix
created: "2027-01-02"
status: partial
---

# Phase 12: v1.1 Layered Acceptance Matrix (61 Requirement IDs)

Dated, layered acceptance matrix for the v1.1 milestone. It maps every v1.1 requirement ID
(WAT-01..WAT-12, AOP-01..AOP-12, AVL-01..AVL-14, ORM-01..ORM-09, DBT-01..DBT-05,
EVL-01..EVL-03, ACC-01..ACC-06 = 61 IDs) to an explicit evidence class, an existing
verifiable source record, and a truthful status. It is a documentation record only: no
production source, historical record, or v1.0 matrix is modified.

## Evidence classes (never upgraded)

| Class | Meaning | What it never proves |
|---|---|---|
| `[Model/Story — persists()==false]` | Headless `Workspaces/Registry` / `Timeline/*` Story fixtures whose host reports `persists() == false` (in-memory only, model/Story notice). | Persisted storage writes, live runtime UI, or human attendance. |
| `[Fixture/model — persists()==false]` | Pure model/helper/fixture-level behavior observed under a `persists() == false` fixture host. | Storage persistence, real-host runtime behavior, or human attendance. |
| `[Build/check]` | Build, `cargo check`, clippy `-D warnings`, guardrails, wasm32 check, `web-clock` marker, grep/diff/hygiene checks. | Runtime behavior, visual/pixel, keyboard/focus, or human attendance. |
| `[Code audit]` | `file:line` inspection, grep, diff/status audit against the working tree. | Live runtime observation, real-host timing, or human attendance. |
| `[Real-host — synthetic-attendance]` | Isolated scratch native/real-host observation driven programmatically by the agent, bound to a recorded clean binary SHA-256. | Human attendance, manual visual judgment, or attended keyboard/UIA verification. |
| `[Real-host — diagnostic-build synthetic-attendance]` | Bounded isolated observation on a temporary diagnostic build marked `V11_TEMP_DIAGNOSTIC_HOOK` (hook removed and clean binary rebuilt afterwards, new SHA recorded). | Clean-binary acceptance or human attendance. |
| `[Real-host — human-attended]` | A real human actually attended the observation. | No `[Real-host — human-attended]` record exists for any v1.1 row at matrix authoring. |

Binding rules for every row below:

- **Zero cross-class upgrades.** A lower class never becomes a higher class; `[Build/check]`
  / `[Code audit]` / `[Model/Story — persists()==false]` / `[Fixture/model — persists()==false]`
  / `[Real-host — synthetic-attendance]` never substitute for `[Real-host — human-attended]`.
- **`App::attended()` is a storage-write permission flag only** (`self.live() && attended()`
  in the adapter) and is **never** human attendance; it must never be cited as proof that a
  human observed a row.
- Every human-attended item that has not actually been observed by a human remains literally
  `[pending (manual/human-attended)]`, and its overall gate stays `partial` / `human_needed`.
- **No row is closed by Story, code audit, or synthetic-attendance evidence.**
- Status vocabulary: `Verified` (requirement satisfied by the classes cited, as recorded by the
  source, never all-pass across human attendance), `Partial` (part of the requirement is
  recorded satisfied while a clause/behavior remains unobserved or pending), `Blocked`/
  `Pending` (blocked by a documented toolchain/environment blocker or awaiting a later plan),
  `pending (manual/human-attended)` (human row not observed).
- Neutral paths/IDs only. No personal paths, tailnet hostnames, credentials, real session IDs
  or unredacted credential values appear in this record.

## Relationship to v1.0 matrix

- The historical v1.0 matrix
  `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-ACCEPTANCE-MATRIX.md`
  (created 2026-12-29) is **read-only and not rewritten**. Its historical claims
  (`Observed`, `Partially observed`, `Pending (manual/human-attended)`, `Blocked`,
  `Not delivered (deferred)`) are neither rewritten nor upgraded; `git diff` on
  `05-ACCEPTANCE-MATRIX.md` is empty and no historical claim, SHA, or date in it is altered.
- This `12-ACCEPTANCE-MATRIX.md` is a **separate v1.1 layered acceptance record**. The v1.0
  matrix maps the v1.0 retained-scope requirement-v2 §6.1 scenarios (A1..A14, A-1) against
  Phases 1–5 evidence; this v1.1 matrix maps the 61 v1.1 requirement IDs (WAT/AOP/AVL/ORM/DBT/
  EVL/ACC) against Phase 6–11 verification/summary/review/UAT records plus the Phase 12
  evaluation/acceptance records. It neither supersedes nor edits any v1.0 row; it does not
  upgrade any v1.0 `Partially observed`/`Pending` claim.

## Phase 6–12 source records (gate status as recorded)

| Record | Recorded status | Notes |
|---|---|---|
| `06-VERIFICATION.md` | `passed`, 12/12 must-haves | Phase 6 (DBT-02..DBT-05, `04-WR-*`); no `06-UAT.md` |
| `07-VERIFICATION.md` | `passed`, 43/43 must-haves | Phase 7 (DBT-01, `03-IN-02`, `03-IN-03`, `04-IN-04`); no `07-UAT.md` |
| `08-VERIFICATION.md` | `passed`, 16/17 must-haves, 1 behavior-unverified | AVL-11 keyboard menu/drag/rename runtime unobserved; `human_needed` boundary recorded |
| `08-UAT.md` | `status: complete` (1 pass / 2 skipped) | Human visual/UIA (Test 2) and optional real-host scenarios (Test 3) skipped |
| `09-VERIFICATION.md` | `passed`, 13/17 must-haves, 4 behavior-unverified | WAT-06/07/08, WAT-09, WAT-10, WAT-12 runtime rows unobserved |
| `09-UAT.md` | `status: complete` (4 skipped) | Human visual/keyboard, auto-lift, fold/reopen, unmount focus deferred |
| `10-VERIFICATION.md` | `passed`, 16/28 must-haves, 12 behavior-unverified | AOP-01..AOP-12 satisfied at Story/code-audit level; runtime flags pending |
| `10-UAT.md` | `status: complete` (5 skipped) | Real-host add-flow and human focus/timeout/lifecycle deferred |
| `11-VERIFICATION.md` | `passed`, 12/14 must-haves, 2 behavior-unverified | ORM-07 human focus/visual, ORM-09 focus pending |
| `11-UAT.md` | `status: complete` (3 skipped) | Maintenance focus, visual pass, post-WR-01 re-run deferred |
| `12-EVL-BOOTEDDIRTY.md` | `status: partial` | EVL-01 `[Code audit]` + `[Real-host — diagnostic-build synthetic-attendance]` + `[Build/check]` |
| `12-EVL-WEB-PHASE4.md` | `status: partial` (blocked) | EVL-02 `[Build/check]` preflight + blocked/pending browser rows |
| `12-EVL-HOSTPLATFORM.md` | `status: partial` | EVL-03 `[Code audit]` + isolated native `[Real-host — synthetic-attendance]` probe |
| `12-HUMAN-ATTENDED-CHECKLIST.md` | `status: pending` | 26 ACC-02..ACC-05 human rows, all literally `pending (manual/human-attended)` |
| `12-REAL-HOST-ACCEPTANCE.md` | `status: partial` | ACC-01 native smoke + ACC-05 agent-run `[Real-host — synthetic-attendance]`, clean binary SHA-256 `a25fac7d...`, `build_skew=false` |
| `12-RECONCILIATION.md` | not authored at matrix authoring | Owned by 12-07 (ACC-06 reconciliation); memory index updated after reconciliation |

## Acceptance Matrix (one row per v1.1 requirement ID)

| Scenario / requirement | Req ID | Evidence class | Verifiable source | Status |
|---|---|---|---|---|
| Expanded row with more than 5 sessions renders the first 5 and a localized Show more showing total hidden count N | WAT-01 | `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `09-VERIFICATION.md` (truth 1; requirement table), `09-04-SUMMARY.md`, `09-REVIEW-DISPOSITION.md` | Verified for slicing/i18n/real-host render; human visual legibility pending via ACC-03 |
| Show more reveals the next 5 immediately, updates remaining count, collapses nothing, writes zero Registry storage | WAT-02 | `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `09-VERIFICATION.md` (truth 2), `09-04-SUMMARY.md` | Verified (Story Pass B + real-host tap1; stored value/updated_at unchanged) |
| 5 or fewer remaining hidden shows all at once and removes the Show more button with no stranded rows | WAT-03 | `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `09-VERIFICATION.md` (truth 3), `09-04-SUMMARY.md` | Verified (Story Pass C + real-host tap2, button removed) |
| Row with 5 or fewer sessions renders all (or non-interactive empty state at 0) and never shows Show more | WAT-04 | `[Model/Story — persists()==false]` | `09-VERIFICATION.md` (truth 4) | Verified (Story wl4 boundary) |
| No Show less control exists; only folding the row collapses revealed sessions | WAT-05 | `[Code audit]` | `09-VERIFICATION.md` (truth 5) | Verified (grep zero matches; fold path unchanged) |
| Working/approval/input session below waterline at index below 50 lifts waterline to index+1 without clicking (49 lifts to 50, 50 never) and never scrolls the viewport | WAT-06 | `[Model/Story — persists()==false]`; `[Code audit]` | `09-VERIFICATION.md` (truths 6-7; behavior_unverified), `09-UAT.md` Test 2 | Partial — predicate and boundary verified; runtime lift not observed (lift_real_host_not_observed); pending |
| Selected/open session at index below 50 lifts even when idle/unread/failed using the shared selection predicate | WAT-07 | `[Model/Story — persists()==false]`; `[Code audit]` | `09-VERIFICATION.md` (truths 6-7), `09-UAT.md` Test 2 | Partial — shared predicate verified; runtime lift unobserved; pending |
| Non-selected unread/failed/idle session does not lift the waterline | WAT-08 | `[Model/Story — persists()==false]`; `[Code audit]` | `09-VERIFICATION.md` (truths 6-7), `09-UAT.md` Test 2 | Partial — Story matrix exact; runtime lift unobserved; pending |
| Waterline never auto-decreases while open; steady frames perform zero waterline mutations and zero storage writes; effective waterline equals min(total, max(5, stored, required)) | WAT-09 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Real-host — synthetic-attendance]` | `09-VERIFICATION.md` (truths 8-9), `09-04-SUMMARY.md` | Partial — formula and storage behavior verified (real-host zero write); steady-frame runtime mutation not measured |
| Folding resets stored waterline to max(5, required_at_fold); reopening renders from that baseline without a bare-5 bounce | WAT-10 | `[Model/Story — persists()==false]`; `[Code audit]` | `09-VERIFICATION.md` (truth 10), `09-UAT.md` Test 3 | Partial — fold_reset math and hook verified; fold/reopen runtime interaction unobserved |
| Waterline state is memory-only per server scope, never serialized, resets on lifecycle, and incremental session events never reset it | WAT-11 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Real-host — synthetic-attendance]` | `09-VERIFICATION.md` (truth 11), `09-04-SUMMARY.md` | Verified (Story wl6 no waterline key + real-host relaunch reset with expanded preserved) |
| Waterline-hidden sessions absent from focus/nav/unread/reveal; Show more is focusable with visible ring, in focus_order when rendered, terminal click moves focus to owning header, no registry-row- prefix | WAT-12 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — human-attended]` (not yet attended) | `09-VERIFICATION.md` (truths 12-13), `09-UAT.md` Test 1 | Partial — nav/reveal/keys and terminal focus wiring recorded; keyboard traversal/focus ring/human attendance pending |
| One pure explicit Add-after-auto-open state machine with 4 states, 6 events, explicit effects, zero I/O/timers/Tx, stale events unchanged | AOP-01 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md` | Satisfied per record (Story ao1/ao2/ao3/ao6 + code audit); real-host add-flow not_observed |
| Only AddedNew/Restored start auto-open; duplicate visible add silently reuses with zero write and no invalidation; cancel/unregistrable/rejected never start; single registration write expands; restore preserves fields | AOP-02 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md`, `10-UAT.md` Test 1 | Satisfied at Story/code-audit level; runtime trigger aspect flagged human/pending |
| While awaiting, waits for genuinely ready sessions plus availability settle within the shared 10s; unavailable feeds silent open.failed; no same-call awaiting-to-opening | AOP-03 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md` | Satisfied per record (Story ao1/ao5 + gates); live runtime not observed |
| Sessions ready with at least one session opens rows[0] via official open_session flow using the raw session id, without creating a server session or mutating Registry | AOP-04 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md` | Satisfied per record (Story ao5 recent_once); runtime not observed |
| Sessions ready with zero sessions opens a draft in the exact directory with composer focus, without creating a server session until send and without Registry mutation | AOP-05 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md`, `10-UAT.md` Test 2 | Satisfied at Story/code-audit level; prompt focus timing human-attended pending |
| Matching opened while opening returns to idle with watch/wait resources stopped; stale opened ignored | AOP-06 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md` | Satisfied per record (Story ao5) |
| 10-second logical deadline from valid registered through awaiting/opening (not reset), silent failed with watch stop, no dialog/toast, sidebar usable | AOP-07 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md`, `10-UAT.md` Test 2 | Satisfied per record (Story 9.999/10.0); live silent timeout human-attended pending |
| Open failure for current attempt feeds silent open.failed with watch cleanup and coherent Registry state | AOP-08 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md`, `10-UAT.md` Test 4 | Satisfied at Story/code-audit level; runtime aspect flagged human/pending |
| Rapid consecutive adds invalidate prior in-flight work with new attempt/deadline and old events ignored | AOP-09 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md` | Satisfied per record (Story ao2 replace/stale); runtime not observed |
| Failed never blocks a subsequent Add or manual sidebar use; a new registered from failed restarts with fresh attempt and 10s watch | AOP-10 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md` | Satisfied per record (Story ao3 add_after_failed) |
| Disposed from any state cancels pending wakes and prevents later open across teardown/mode-off/scope switch/reconnect/picker cancel; intent change cancels without focus steal; no cold-start auto-open | AOP-11 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md`, `10-UAT.md` Test 3 | Satisfied at Story/code-audit level; live lifecycle disposal human-attended pending |
| Auto-open keeps selection/waterline coherent, never targets an unavailable row, and retained expanded=true persists for self-heal | AOP-12 | `[Model/Story — persists()==false]`; `[Code audit]`; `[Build/check]` | `10-VERIFICATION.md` (requirements table), `10-04-SUMMARY.md` | Satisfied structurally; real-host/human aspect pending |
| On first load each visible row (collapsed included) is probed once with a read-only file listing via the server API, K=4 fixed concurrency, zero Registry writes | AVL-01 | `[Code audit]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (requirement table AVL-01), `08-07-SUMMARY.md` | Verified (Gate G G8 45 probes/5 rounds, max inflight 4, fixed L, G7 client unchanged) |
| Incremental session events never re-probe; no idle polling; reconnect re-probes all visible rows once; new/restored rows probed once; scope re-entry re-probes | AVL-02 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-02), `08-07-SUMMARY.md` | Verified (variant 8 zero-probe trace + Gate G reconnect/re-entry rounds, post8b Scenario C) |
| Probe concurrency bounded single-flight; completions applied only while scope/generation/batch-epoch/visibility/attempt still match | AVL-03 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-03; gap closed in 08-09), `08-09-SUMMARY.md` | Verified (tagged FetchL/LResolved guard; 6 optional real-host scenarios not_drivable, code-audit only) |
| Probing performs zero writes to official records/Registry, uses non-booting cached base location, no shared negative cache, off UI thread, fieldless error kinds | AVL-04 | `[Code audit]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-04), `08-07-SUMMARY.md` | Verified (Gate G G2-G7 hashes/counts unchanged, zero project.updated SSE, 45 probes) |
| Only tagged 404 FileNotFoundError is confirmed missing; row keeps position/title with localized Folder unavailable text, distinct warning indicator, tooltip, accessible name/description | AVL-05 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-05), `08-07-SUMMARY.md` | Verified at code/Story/synthetic level; human visual/UIA pending via ACC-03/ACC-04 |
| Transient or non-confirmed outcomes never crash, never delete/rewrite rows, never show toast/modal, preserve prior known availability, settle inconclusive, re-probe on reconnect | AVL-06 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-06), `08-07-SUMMARY.md` | Verified (post8b Scenario D checks all true; variant 8 Inconclusive trace) |
| Rename/move on disk never auto-follows a new path or identity and never silently removes the row | AVL-07 | `[Code audit]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-07), `08-07-SUMMARY.md` | Verified for identity/auto-follow; local rename write path recorded rename_not_observed; human pending |
| Single effective-open predicate open = expanded && !unavailable drives a11y state, body content, focus/nav/unread/reveal, lazy-load and time checks across all consumers | AVL-08 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-08), `08-07-SUMMARY.md` | Verified (single doc.expanded( call at state row_open, 10/10 consumers; post8b preview states); human visual pending |
| Availability flips never delete/rewrite persisted expanded or touch Registry value/updated_at; a row that becomes available again auto-opens | AVL-09 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-09), `08-07-SUMMARY.md` | Verified (Gate G G7 byte-identical; post8b value_hex/updated_at/expanded unchanged + recovery auto-open) |
| Activating an unavailable header by mouse/keyboard does not expand, write, or load sessions; header stays focusable with visible ring and collapsed/unavailable a11y state | AVL-10 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-10), `08-07-SUMMARY.md` | Verified for no-op/no-write (post8b tap/Enter/Space checks); human focus ring/UIA pending |
| Unavailable row retains More/right-click/Shift+F10 menu, drag reorder, Rename and Remove with normal dialog cancel semantics; reorder persists visible order only | AVL-11 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]`; `[Real-host — human-attended]` (not yet attended) | `08-VERIFICATION.md` (AVL-11 behavior_unverified), `08-UAT.md` Test 1 (headless Story pass), `08-REVIEW-DISPOSITION.md` | Partial / needs human — More menu/Remove dialog observed; keyboard menu, drag, rename write path not_observed (keyboard_menu_not_observed, rename_not_observed, drag_not_observed); human pending |
| Expanding lazily loads sessions once only for open available rows; unavailable rows do not fetch on stamp changes; reconnect reloads only open available rows and recovery auto-loads | AVL-12 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-12), `08-07-SUMMARY.md` | Verified (post8b k1 body, k0/k3 no body, recovery auto-open; Gate G session table unchanged); human pending |
| Unavailable row quick-new disabled with localized reason and accessible description; cached server-unavailable reason; activation does nothing; available rows retain official quick-new | AVL-13 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-13), `08-07-SUMMARY.md` | Verified (post8b quick_new_disabled_on_unavailable / enabled_on_available); human visual/activation pending |
| Availability state memory-only per scope, never serialized, no cross-scope bleed, mode-off stops probing with zero Registry reads/writes; Story variant 8 fixture exists | AVL-14 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `08-VERIFICATION.md` (AVL-14), `08-07-SUMMARY.md` | Verified (post8b mode_off_zero_probe_requests, zero Registry reads/writes); human pending |
| Orphan expanded cleanup exists only as an explicit independent maintenance operation, never invoked by ordinary remove/remove_in/confirm_remove or Remove menu/dialog | ORM-01 | `[Code audit]`; `[Real-host — synthetic-attendance]` | `11-VERIFICATION.md` (ORM-01), `11-06-SUMMARY.md` | Verified (standalone maintenance.rs; model::remove diff identical to HEAD; real-host 29/29 observed) |
| Orphan classification (Definition A) uses raw pre-registrable protection union live entries; entries are never deleted | ORM-02 | `[Code audit]`; `[Model/Story — persists()==false]` | `11-VERIFICATION.md` (ORM-02), `11-01-SUMMARY.md`, `11-02-SUMMARY.md` | Verified (code audit + Story m3/m4) |
| Maintenance removes only qualifying orphan keys, leaving every entry field, scrollTop, version and non-orphan key byte-equivalent; 0 orphans returns changed=false/count 0 | ORM-03 | `[Code audit]`; `[Model/Story — persists()==false]` | `11-VERIFICATION.md` (ORM-03), `11-04-SUMMARY.md` | Verified (Story byte comparisons + code audit) |
| Ordinary remove keeps Locked ADR semantics including no matching record with orphan key; never removes unrelated orphan keys | ORM-04 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `11-VERIFICATION.md` (ORM-04), `12-REAL-HOST-ACCEPTANCE.md` (native smoke remove leaves orphan) | Verified (Story m5 matrix; native smoke remove left pre-existing orphan intact) |
| Maintenance writes real storage at most once per execution, active scope only, only when changed and Ready and persists; dedicated gate; fixture updates memory only; pre-Ready disabled with no toast | ORM-05 | `[Code audit]`; `[Real-host — synthetic-attendance]` | `11-VERIFICATION.md` (ORM-05), `11-06-SUMMARY.md`, `12-REAL-HOST-ACCEPTANCE.md` | Verified (single gated write in maintenance.rs; real-host cleanup/restart checks) |
| Maintenance affects only the active scope's document/orphans; other scopes untouched; mode-off cannot run and performs zero storage reads/writes | ORM-06 | `[Code audit]`; `[Real-host — synthetic-attendance]` | `11-VERIFICATION.md` (ORM-06), `11-06-SUMMARY.md`, `12-REAL-HOST-ACCEPTANCE.md` (scope isolation) | Verified (is_current scope guard; real-host scope-isolation/mode-off checks) |
| Persistent footer maintenance entry reachable at 0 rows and with rows; keyboard-focusable with visible ring, semantic role/label, en/zh copy; 0 orphans visible+disabled with reason; shows count; opens confirmation directly | ORM-07 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]`; `[Real-host — human-attended]` (not yet attended) | `11-VERIFICATION.md` (ORM-07 needs human), `11-UAT.md` Test 2, `11-REVIEW.md` | Partial / needs human — structurally satisfied; visible focus ring, real keyboard traversal and visual/RTL/narrow acceptance pending via ACC-03/ACC-04 |
| From 0-orphan state no interaction triggers a dialog or write; N>0 confirmation opens showing N and removes exactly N on Confirm | ORM-08 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `11-VERIFICATION.md` (ORM-08), `11-06-SUMMARY.md`, `12-REAL-HOST-ACCEPTANCE.md` | Verified (real-host 0-orphan no-dialog/zero-write + N=3 confirm; Story confirm removes 3) |
| Maintenance confirmation dialog uses official preset/semantic tokens with en/zh copy, default focus Cancel, all dismiss paths zero-change, Confirm single write and focus to surviving target, overlay traps focus and cleans up | ORM-09 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]`; `[Real-host — human-attended]` (not yet attended) | `11-VERIFICATION.md` (ORM-09 needs human), `11-UAT.md` Test 1, `11-REVIEW.md` | Partial / needs human — structurally satisfied; focus trap/autofocus/Cancel-default/focus-return unverified, pending via ACC-04 |
| Bounded growth-aware scroll auto-retry with explicit ScrollState + pure step; no persist of transient clamped/programmatic offsets; native 420 restores, 99999 byte-identical; dispositions close only after real-host verification | DBT-01 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Build/check]`; `[Real-host — synthetic-attendance]` | `07-VERIFICATION.md` (S1 and DBT-01 requirement rows), `07-04-SUMMARY.md`, `03-REVIEW-DISPOSITION.md`, `04-REVIEW-DISPOSITION.md`, `12-RECONCILIATION.md` (pending 12-07) | Satisfied for native SQLite A/B/C on binary `3bf471...`; Web localStorage and cross-scope matrices tracked under ACC-05 (Web blocked/pending); disposition closure via ACC-06 |
| form.created resolves session id from data.form.sessionID; child activity/permission dirties owning root row; root row reflects input/working and clears per STAT priority in real time without unrelated full rebuild | DBT-02 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Real-host — synthetic-attendance]` | `06-VERIFICATION.md` (truth 3 and DBT-02 row), `06-03-SUMMARY.md`, `06-04-SUMMARY.md`, `04-REVIEW-DISPOSITION.md` | Verified (code audit + Story trace + recorded synthetic real-host run on binary `8eafa711...`); human visual confirmation pending |
| Reconnect reloads only open rows with paired load/dirty/cancel/in-flight sets; collapsed rows stay collapsed with no hidden pre-fetch or stuck ghosts; lazy-load only on expand | DBT-03 | `[Code audit]`; `[Model/Story — persists()==false]` | `06-VERIFICATION.md` (truths 4-5 and DBT-03 row), `06-01-SUMMARY.md`, `06-04-SUMMARY.md` | Satisfied for Phase 6 scope (code audit + Story convergence); layered real-host reconnect rows belong to Phase 8/12 records (AVL-12, ACC-05); human pending |
| Bounded tombstone/row-index/directory-cache eviction in recency/epoch order with hysteresis; prevents fetch-evict flicker and deletion resurrection; unreachable sync guards removed | DBT-04 | `[Code audit]`; `[Build/check]` | `06-VERIFICATION.md` (truth 4 and DBT-04 row), `06-01-SUMMARY.md`, `04-REVIEW-DISPOSITION.md` | Satisfied (code audit + clippy clean; dedicated Story 0000-low trace not added under variants 0..6 immutability); human pending |
| Idle/unchanged frames do not bump WORKSPACE_REGISTRY version/stamp or rebuild sidebar-contents; focus polling reads logical clock/input; unused helpers removed with zero allow(dead_code) and clippy clean | DBT-05 | `[Code audit]`; `[Model/Story — persists()==false]`; `[Build/check]` | `06-VERIFICATION.md` (truths 2 and DBT-05 row), `06-02-SUMMARY.md`, `11-VERIFICATION.md` (helper cleanup), `04-REVIEW-DISPOSITION.md`, `12-RECONCILIATION.md` (pending 12-07) | Satisfied for Phase 6 idle-frame scope and Phase 11 helper/version cleanup; 04-IN-01 disposition closure pending in 12-07 (ACC-06); human pending |
| Dated BootedDirty evaluation: fixed behavior stated, evidence actually observed (staged transition/write count and/or diagnostic-build real-host timing), DC-27 redundant-write skip, no Story/SQL-updated_at-only claim, hook removed and clean rebuild | EVL-01 | `[Code audit]`; `[Real-host — diagnostic-build synthetic-attendance]`; `[Build/check]` | `12-EVL-BOOTEDDIRTY.md`, `12-01-SUMMARY.md`, `12-03-SUMMARY.md` | Partial — DC-27 write-skip observed in bounded diagnostic build (Case 1 early edit preserved with write_calls=1; Case 2 revert-to-boot write_calls=0 with stored bytes/updated_at equal baseline); concurrent Early-to-Ready whole-document overwrite boundary unresolved; clean real-host timing pending; Story never used as BootedDirty evidence |
| Dated Web Phase 4 evaluation on a freshly built current wasm/Web bundle observing projection/status/time/incremental/reconnect/localStorage key shapes; browser rows synthetic vs human; blockers documented; never native substitution | EVL-02 | `[Build/check]`; `[Real-host — synthetic-attendance]` (none occurred); `[Real-host — human-attended]` (not yet attended) | `12-EVL-WEB-PHASE4.md`, `12-04-SUMMARY.md` | Blocked / partial — exact blockers recorded (pwsh not found; wasm-bindgen CLI matching 0.2.129 missing; target/web absent); all browser observation rows blocked/pending; human browser acceptance `[pending (manual/human-attended)]`; overall Web gate partial/boundary; never browser pass from -Check/native |
| HostPlatform DC-15 Option B: limitations/workarounds documented; HostPlatform::current() and REG-02 unchanged; non-persistent platform_mismatch_entries blocks whole-document writes; Path boundaries expectations unchanged; Web Windows-path and cross-OS gates boundary-protected, never functional pass | EVL-03 | `[Code audit]`; `[Real-host — synthetic-attendance]` | `12-EVL-HOSTPLATFORM.md`, `12-01-SUMMARY.md`, `12-04-SUMMARY.md` | Partial — mismatch count and four write gates code-audited; isolated native non-truncation probe observed (stored value SHA-256 and updated_at unchanged, foreign entry intact, exit 0); Web localStorage non-truncation blocked; Web Windows-path and cross-OS gates boundary-protected/blocked/pending; Path boundaries unchanged; never functional pass |
| Every v1.1 requirement records an explicit evidence class with zero cross-class upgrades; final clean build, feature clippy, web check equivalent, guardrails 14/14, manual untracked .rs check, requirement/privacy hygiene, final binary SHA-256, native smoke | ACC-01 | `[Build/check]`; `[Code audit]`; `[Real-host — synthetic-attendance]` | `12-05-SUMMARY.md`, `12-REAL-HOST-ACCEPTANCE.md` | Satisfied for recorded gates on the frozen tree and final clean binary SHA-256 `a25fac7d...` (build_skew=false, conservative source manifest 29/29); pwsh absent — equivalent wasm32 check, web-clock marker and bash guardrails 14/14 recorded; native smoke pass; human attendance rows remain pending under ACC-02..ACC-05 |
| Human observer in live sessions with Custom sidebar ON and OFF verifies HIST-01..HIST-05 unimpeded and un-duplicated | ACC-02 | `[Real-host — human-attended]` (not yet attended) | `12-HUMAN-ATTENDED-CHECKLIST.md` (ACC-02 rows), `05-HIST-REGRESSION.md` (historical pending rows, not upgraded) | `[pending (manual/human-attended)]` |
| Human observer verifies themes, Arabic RTL/LTR, widths 136/200/248/640pt and narrow 740/1000, reduced-motion, waterline/Show more, unavailable row display, maintenance footer/dialog, status icons and tabular age, zero truncation/occlusion/baseline jump | ACC-03 | `[Real-host — human-attended]` (not yet attended) | `12-HUMAN-ATTENDED-CHECKLIST.md` (ACC-03 rows) | `[pending (manual/human-attended)]` |
| Human observer verifies keyboard-only and UIA flows (headers, menus, quick-new, traversal, Show more focus, dialog trap/default Cancel/Escape/outside-click/Cancel and exact-trigger focus return, server-switch/mode-off dialog close, UIA roles/names/descriptions) | ACC-04 | `[Real-host — human-attended]` (not yet attended) | `12-HUMAN-ATTENDED-CHECKLIST.md` (ACC-04 rows) | `[pending (manual/human-attended)]` |
| Real-host persistence/isolation records labeled synthetic-attendance prove SQLite full-exit/restart, Web localStorage reload within boundary, local plus distinct non-local HTTP scope isolation, zero-change matrix, mode-off; human sub-rows remain pending | ACC-05 | `[Real-host — synthetic-attendance]`; `[Real-host — human-attended]` (not yet attended) | `12-REAL-HOST-ACCEPTANCE.md`, `12-HUMAN-ATTENDED-CHECKLIST.md` (ACC-05 rows) | Partial — observed rows: SQLite exit/restart, local + distinct non-local HTTP scope isolation (two keys, NUL key at position 23, no cross-scope writes), zero-change matrix observed rows, mode-off/identity invariants; not_observed: repeat remove, duplicate visible Add, Waterline auto-lift, backlog 999.7/999.14 real-host, HIST live (pending); Web localStorage reload blocked/pending; human sub-rows remain `[pending (manual/human-attended)]` |
| Bookkeeping reconciliation truthful and internally consistent without rewriting historical truth (dispositions, UAT, active gate links, A-1 superseded, historical SHAs/timestamps preserved, human items pending, gates partial/human_needed) | ACC-06 | `[Code audit]` | `12-RECONCILIATION.md` (single-owner bookkeeping reconciliation, 2027-01-02), `REQUIREMENTS.md` | Reconciled in 12-07 — backup manifest + dated `03-IN-01` erratum recorded; `04-IN-01`/`03-IN-01` `fixed`; `04-UAT.md` status `partial` with `G-04-4` resolved via `04-02-PLAN.md` (synthetic-attendance caveat); active archived links fixed; A-1 `superseded — removed by quick task 261229-w80`; PITFALLS §1.3 Node consistency checker OK (`rows=10, open=0` and `rows=7, open=0`); human rows remain `[pending (manual/human-attended)]`; gates remain `partial`/`human_needed` |

## Human-attendance boundary

- No row above carries a `[Real-host — human-attended]` observation. `App::attended()` is only a
  storage-write permission flag and is never cited as human attendance anywhere in this matrix.
- ACC-02, ACC-03, ACC-04 and the ACC-05 human sub-rows remain in the pending manual/human-attended state, written literally `[pending (manual/human-attended)]` in the matrix status column (see `12-HUMAN-ATTENDED-CHECKLIST.md`, 26 rows). Their overall gates stay `partial` / `human_needed`.
- EVL-02 human browser acceptance also remains `[pending (manual/human-attended)]` and the Web
  gate stays `partial` / boundary.
- No row is closed by Story, code-audit, build/check, synthetic-attendance or diagnostic-build
  evidence.

## Probe accounting (restated, zero new items)

This plan owns **0 new edge-probe items** and upgrades nothing. Cumulative distribution across
the Phase 12 plan set:

- 11 unresolved items in `12-02-PLAN.md` (ACC-02 5, ACC-03 2, ACC-04 4)
- 2 unresolved items in `12-03-PLAN.md` (EVL-01 boundary, precision)
- 3 unresolved items in `12-04-PLAN.md` (EVL-02 unclassified 1, EVL-03 boundary/precision 2)
- 10 unresolved items in `12-05-PLAN.md` (ACC-01 6, ACC-05 4)
- 5 unresolved items in `12-07-PLAN.md` (ACC-06)
- Total: 11 + 2 + 3 + 10 + 5 = 31, zero drops; none upgraded to a plain truth or backstop.

The prohibitions recorded in the plan are descriptor-less flagged-unverified entries and remain
unresolved (not upgraded).

## Evidence-discipline notes

- Every row names at least one existing verifiable source file in `.planning/phases/` or
  `.planning/milestones/` (Phase 6–11 verification/summary/review/UAT records and Phase 12
  evaluation/acceptance records). `12-RECONCILIATION.md` is the only not-yet-authored record
  cited, and only on ACC-06, whose status is explicitly pending 12-07.
- No historical file (`05-ACCEPTANCE-MATRIX.md`, Phase 6–11 verification/summary/review/UAT
  prose, `04-VERIFICATION.md` `covered_files`/`covered_digest`) is modified by this matrix.
- No production source file is modified; no dependency or Cargo manifest is touched; no
  `git add`/`git commit` is run.
