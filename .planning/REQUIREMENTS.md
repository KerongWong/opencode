# Requirements: OpenCode Workspace Registry v2 — v1.1 收尾

**Defined:** 2026-12-30
**Milestone:** v1.1 Workspace Registry v2 收尾 (Phases 6+; continues from v1.0 archived Phases 1–5)
**Core Value:** Workspace identity is the local directory: every explicitly registered directory is a first-class sidebar row whose local display state (title, order, removed state, collapse, scroll, plus in-memory-only waterline/availability) lives only in its own per-server-scope Registry document, while official projects, sessions, model input, storage, and pinned Rune stay untouched.

**Scope note:** v1.1 restores the four v1.0-deferred capabilities under their locked contracts (UI-05, UI-06/A10, REG-10 with all linked deferred clauses, independent orphan `expanded` maintenance), clears Phase 04/03 review debt, completes three bounded evaluations, and runs layered evidence-classed acceptance with human-attended gates explicit. `@` reference short paths (MENT-01..08 / A8) remain **Closed / won't do** (pinned Rune `591bc516` blocker; spike `261230-jnp`) and are excluded from implementation. All 8 open product/spec-ambiguous decisions from research are now resolved and reflected as single-valued requirements below.

**Resolved decision summary (locked from user choices, 2026-12-30):**
- `DC-13` Show more label: `N = remaining_hidden = total - effective` (total hidden sessions); each click reveals 5, tail `<= 5` reveals all and hides the button.
- `DC-14` / `03-IN-03`: bounded content-growth-aware auto-retry (`max`/`source` gated, <= 2.0s logical window and finite attempts, hard cancel on user `Direct`/`Momentum`/input, programmatic/clamp offsets never persisted), landed together with explicit `ScrollState` state machine.
- `DC-15` HostPlatform: document-only boundary + `platform_mismatch_entries` non-truncating write protection; do **not** change `HostPlatform::current()`; Web Windows-path/cross-OS gates remain boundary-protected/blocked, never claimed passed.
- `DC-16` ACT-05 unavailable quick-new: disabled with localized reason tooltip + accessible description (server-unavailable via cached read-only health); available rows keep official `open_draft_in`.
- `DC-20` orphan `expanded` key: Definition A — no matching `from_json`-valid record in `entries()` (with pre-`registrable` raw protection incl. cross-platform/removed records); remove unmatched/no-record relative/empty keys only; ordinary `remove` untouched.
- `DC-24` UI-06 trigger: new Add (`AddedNew`) + Restore of removed record (`Restored`), i.e. `changed == true` cases; restore keeps original title/order/createdAt and auto-expand persistence.
- `DC-25` duplicate-visible Add: silent reuse, no UI-06 trigger, no `expanded` change, zero storage write, does not invalidate an in-flight attempt.
- `DC-26` UI-06 unavailable target: `awaiting` waits for availability settle + session ready within shared 10s deadline; confirmed `Unavailable` feeds `open.failed` -> silent `Failed` without calling open; persisted `expanded=true` retained for later self-heal.
- Planner defaults (fixed in research, no user ask): `DC-17` probe first on `Phase::Ready` + re-probe on scope re-entry; `DC-18` nav/unread/reveal only rendered slice; `DC-19` Show more included in `focus_order` when rendered, terminal click focuses owning visible header; `DC-21` zero-orphan entry visible disabled with reason; `DC-22` UI-06 driver prefers one-shot `session.list` per directory (transport-neutral requirements below); `DC-23` deterministic pre-check + host open acceptance result; `DC-27` BootedDirty evaluation includes evidence-based redundant-write skip check, no field-level merge.

## v1.1 Requirements

Requirements for milestone v1.1. Every requirement maps to exactly one roadmap phase (see Traceability).

### Session Waterline (WAT) — maps to UI-05 / CR-02 / A11

- [ ] **WAT-01**: When a user expands an available workspace row with more than 5 loaded root sessions, the first 5 sessions render (existing activity-desc, id-asc projection) and a localized bottom button shows the total hidden count `N` (`N = total - effective`) using plural-safe i18n (`en` `.one`/`.other`, `zh` `.other`); sessions beyond position 5 are not rendered.
- [ ] **WAT-02**: Activating `Show more` while more than 5 sessions remain hidden reveals the next 5 sessions immediately (raising stored waterline by 5, or to `total` for the tail case in WAT-03), updates the remaining count, collapses nothing already visible, and writes zero Registry storage.
- [ ] **WAT-03**: When 5 or fewer sessions remain hidden below the current waterline (and at least 1 remains hidden), one activation reveals all remaining sessions at once and removes/hides the `Show more` button completely; no hidden rows are stranded when the button disappears.
- [ ] **WAT-04**: When an expanded available row has 5 or fewer loaded sessions in total, all render (or the row's non-interactive empty state at 0) and no `Show more` button ever renders.
- [ ] **WAT-05**: No `Show less` control exists on workspace rows; the only way to collapse revealed session rows is folding the workspace row itself (persisted per REG-09).
- [ ] **WAT-06**: A session in an expanded (`open`) row's whole loaded session slice — including sessions below the waterline and unmounted as widgets — whose resolved primary status is `working`, `approval`, or `input` and whose 0-based index is `< 50` lifts that row's waterline to at least `index + 1` without clicking; `index = 49` lifts to 50, `index = 50` does not lift (CR-02), and auto-lift never scrolls the viewport on its own.
- [ ] **WAT-07**: The currently selected/open session of an expanded (`open`) row at 0-based `index < 50` lifts the waterline to at least `index + 1` even when its status is `idle`, `unread`, or `failed`, using the same selection predicate as the session row's active highlight.
- [ ] **WAT-08**: A non-selected session whose status is `unread`, `failed`, or `idle` does not lift the waterline above its current level.
- [ ] **WAT-09**: While a row stays open its waterline never decreases automatically when attention/selection clears or sessions refresh; steady-state frames with `required <= current` perform zero waterline state mutations and zero storage writes. Effective waterline is `min(total, max(5, stored, required))`; stored waterline changes only on click/fold reset/lifecycle reset.
- [ ] **WAT-10**: Folding an expanded row resets its stored waterline in memory to `max(5, required_at_fold)` and it is not lifted while folded; reopening renders from that baseline plus current `required` without a bare-5 reset immediately pushed back (no multi-write bounce).
- [ ] **WAT-11**: Waterline state is memory-only and per server scope: never serialized into `workspace-registry.v1` (no `waterline`/`watermark`/`revealed` key); refresh/reload/restart, leaving Custom sidebar mode and returning, and switching to another server scope and back reset rows to baseline `max(5, required)`; ordinary incremental session events (`session.created`/activity/etc.) never reset an already-raised waterline.
- [ ] **WAT-12**: Waterline-hidden sessions are absent from rendered keyboard traversal (`focus_order`: Up/Down/Home/End), `nav_order`, `unread_uids`, and `reveal_uid` (`reveal_uid` returns no-op/false for unmounted keys); `Show more` is keyboard-focusable/activatable with a visible focus ring and localized accessible name, participates in `focus_order` when rendered, keeps focus on non-terminal clicks, and on the terminal click moves focus to the owning visible workspace header; its element key does not use the `registry-row-` prefix.

### Add-After-Auto-Open (AOP) — maps to UI-06 / REQ-add-open-auto-flow / REQ-add-open-state-machine / A10

- [ ] **AOP-01**: Add-after-auto-open is governed by one explicit pure state machine (`transitionAddOpen` / Rust `transition_add_open`) with states exactly `idle`, `awaiting` (with `attempt`/row key), `opening` (with `attempt`), `failed` (with `attempt`), handling only events `registered`, `sessions.ready`, `watch.timed-out`, `opened`, `open.failed`, `disposed`, and returning explicit effects (`watch.start`/`watch.stop`/`open.recent`/`open.new` equivalents); the transition performs zero I/O, storage writes, timers, `Tx`, or open calls; inapplicable or stale-attempt events return unchanged state and empty effects.
- [ ] **AOP-02**: Only qualifying Add flow outcomes start auto-open — new registration (`AddedNew`) and restore of a removed record (`Restored`), both `changed == true`; duplicate re-add of an already-visible row (`changed == false`) silently reuses with no UI-06 trigger, no `expanded` change, zero storage write, and does not invalidate an in-flight attempt; picker cancel (`None`), unregistrable path, and pre-hydration rejected registration never start the machine. Successful add/restore auto-expands and persists `expanded` together with registration in one Registry document write (REG-09), and restore preserves original `title`/`order`/`createdAt` while clearing `removedAt`.
- [ ] **AOP-03**: While `awaiting`, the machine waits for target-row session data to be genuinely ready for the current load — legitimately loaded-empty counts as ready, unloaded/requested/placeholder/stale-server snapshots do not — and, per `DC-26`, also waits for the target row's availability probe to settle within the same 10s deadline; confirmed `Unavailable` feeds `open.failed` and transitions silently to `failed` without opening; `available` (or `Inconclusive` carrying prior available) proceeds to session-ready evaluation. A successful add/restore must not auto-open before at least one settle frame (no same-poll-call `awaiting -> opening`).
- [ ] **AOP-04**: When `sessions.ready` arrives for the current attempt with at least one session, the machine enters `opening` and emits the open-most-recent effect; the user lands in `rows[0]` (activity-desc, id-asc) via official `open_session` flow (official tab/read-clear/selection), using the raw session id, without creating a server session or mutating Registry order/title/expanded.
- [ ] **AOP-05**: When `sessions.ready` arrives for the current attempt with zero sessions, the machine enters `opening` and emits the open-new-draft effect; the user gets a new-session draft for that exact directory via official `open_draft_in` with the composer input focused (non-touch desktop; touch follows official `auto_focus_composer` policy), without creating a server session until first send and without changing Registry order/title/layout mode.
- [ ] **AOP-06**: Matching `opened` while in `opening` returns the machine cleanly to `idle` with watch/wait resources stopped and no lingering timer/observer; stale `opened` from any other attempt changes nothing.
- [ ] **AOP-07**: A 10-second timeout measured from valid `registered` on the logical clock covers the flow through `awaiting` (and `opening`; the deadline is not reset by `sessions.ready`), transitioning silently to `failed` and stopping the watch: no error dialog, no error toast, sidebar immediately usable, no Registry field rolled back or corrupted.
- [ ] **AOP-08**: An open failure for the current attempt (deterministic precondition failure such as target session vanished / server or scope changed, host dispatch rejection, confirmed unavailable per AOP-03, or `location_missing` replacement) feeds `open.failed`, transitions silently to `failed` with watch cleanup, shows no error dialog/toast, and leaves Registry rows/titles/order/`expanded` coherent.
- [ ] **AOP-09**: Rapid consecutive Adds invalidate prior in-flight work: `registered` arriving while `awaiting` **or** `opening` increments `attempt`, replaces the target, and restarts the 10s watch for the new attempt; late `sessions.ready`/`watch.timed-out`/`opened`/`open.failed` from older attempts are ignored, so only the last qualifying add can auto-open.
- [ ] **AOP-10**: `failed` never blocks a subsequent Add or sidebar use: a new qualifying `registered` from `failed` starts a fresh `awaiting` with a higher attempt and new 10s watch; while `failed`, manual expand/open/quick-new/rename/remove all work without delay or blocking modal.
- [ ] **AOP-11**: `disposed` from any state returns to `idle`, cancels pending timeout wakes and session-ready observation resources, and prevents any later open; page/window teardown, leaving Custom sidebar mode, server-scope switch, reconnect invalidation, and picker-cancel token isolation are covered. If the user changes intent during the flow (switches route/tab, edits the current draft/composer, or otherwise takes over), the driver cancels via `disposed` without stealing focus or changing the user's draft directory; open dialogs/menus defer focus-stealing steps within the remaining deadline; cold start, hydration completion, and model-level `register()` never auto-open.
- [ ] **AOP-12**: Auto-open keeps focus and selection coherent with REG-10/UI-05: an auto-opened recent session or draft appears highlighted/selected in the owning open row, respects waterline lift/selection rules (WAT-07), and never targets an unavailable row; a confirmed-unavailable row keeps persisted `expanded=true` for future self-heal.

### Directory Availability (AVL) — maps to REG-10 and linked deferred clauses (UI-02/03/04, REG-06, REG-09, ACT-05, PLUGIN-07, UI-08, X-05)

- [ ] **AVL-01**: On a scope's Registry first load (per `DC-17`: when document is hydrated/`Ready`, or non-persistent install ready), every visible workspace row — including collapsed rows — is probed once with a read-only file listing; local and remote servers alike use the target server's file-listing HTTP API (no client `std::fs`, works on native and wasm32) under one fixed cached server base location per round and an absolute row `path`, never passing the row directory as `location[directory]`; probes do not block row render, are bounded to a small fixed concurrency (K=4 workers), never infer availability from session count, and perform zero Registry storage writes as a side effect.
- [ ] **AVL-02**: Incremental session events (`created`/`deleted`/`archived`/`unarchived`/`renamed`/`moved`/activity/inbox) refresh sessions without re-probing availability; no idle background probe polling timer exists; on stream reconnect availability is re-probed once for all visible rows (collapsed and previously unavailable included); newly registered/restored rows are probed once after add (so nonexistent paths show unavailable without waiting for reconnect); returning to a server scope re-probes visible rows once (fresh load cycle per `DC-17`).
- [ ] **AVL-03**: Probe concurrency is bounded and single-flight per row/round; any completion is applied only if captured server scope, generation, batch epoch, row visibility, attempt, and Registry-enabled state still match; late replies from an old scope/generation, before reconnect, for removed rows, or while mode is off are discarded with zero effect.
- [ ] **AVL-04**: Probing performs zero writes to official Project rows/names/icons/worktrees, session records, server Project DB, or official settings; never switches active server, layout, route, or open tabs; never boots/creates a server `Location` instance or persists `project` rows per probed directory (uses non-booting cached base location lookup + absolute `path`); does not read/pollute the shared 120s/300s negative-404 cache and does not clear official caches; native probing runs off the UI thread; probe outcomes stored at runtime are fieldless error kinds with no URLs/paths/error strings logged or persisted.
- [ ] **AVL-05**: Confirmed-missing classification is strictly a tagged 404 `FileNotFoundError` (missing path or non-directory `WrongKind`); when confirmed, the row remains in its existing position with local title unchanged and displays localized `Folder unavailable` / `目录不可用` text, a distinct warning/unavailable folder indicator, a localized tooltip, and accessible name/description conveying unavailability (never color alone).
- [ ] **AVL-06**: Transient or non-confirmed probe outcomes (timeout, transport/offline, 401/403, untagged 404, 500 including permission/IO failure, 503, non-JSON/auth wall, failed base-location resolution) never crash, never delete/rewrite the row, never emit modal or per-row toast noise, and never falsely mark the row `Folder unavailable`; they preserve prior known availability (first-probe unknown stays not-unavailable), settle conservatively as inconclusive, and re-probe on next reconnect. Probe errors carry no persisted strings and add no hot retry timer (optional bounded immediate retry within a round only).
- [ ] **AVL-07**: Renaming/moving a folder on disk or session move never auto-follows the new path, never changes the row's directory identity key, and never silently removes the row; only a server spelling variant normalizing to the same key may calibrate stored `directory` spelling, leaving `expanded` keys unchanged.
- [ ] **AVL-08**: `open = expanded && !unavailable` is the single effective-open condition consistently driving `aria-expanded`, chevron orientation, and body content across all consumers (render, focus_order, nav_order/unread/reveal, stamp/expanded-row/time-row checks, rendered-session focus owner, lazy-load/dirty/reload sets); an unavailable row always presents collapsed with zero session rows or row empty-state body mounted regardless of stored `expanded`.
- [ ] **AVL-09**: Availability flips never delete, rewrite, or persist changes to `expanded` in `workspace-registry.v1`: a row with `expanded=true` retains `true` in storage with Registry `value`/`updated_at` unchanged by availability transitions alone; when a later probe (e.g. reconnect) finds the directory available again the row automatically becomes `open=true` and displays its sessions without re-adding.
- [ ] **AVL-10**: Activating an unavailable row's header by mouse click or keyboard Enter/Space does not expand, does not toggle/write `expanded`, and does not trigger session loading; the header stays keyboard-focusable with a visible focus ring and exposes collapsed/unavailable state to assistive tech (must not be implemented with disabled/aria-disabled semantics that break menu/drag/focus).
- [ ] **AVL-11**: An unavailable row retains More-button menu, right-click/`Shift+F10` menu, drag reorder, Rename, and Remove workspace with normal dialog defaults/Escape/no-side-effect cancel; reorder persists only visible `order = index` positions while removed records stay unchanged; Rename changes local title only.
- [ ] **AVL-12**: Expanding a row lazily loads sessions once only when it has no session data and is available (`open`), non-blocking and without polling on collapsed rows; unavailable rows do not fetch/cache/reload session batches on `session_stamp` changes; reconnect reloads sessions only for open available rows (not collapsed/unavailable rows, WR-05), and a previously unavailable `expanded=true` row that becomes available on reconnect loads and renders its current sessions automatically.
- [ ] **AVL-13**: On an unavailable directory row, quick-new is disabled and communicates its localized reason via tooltip and accessible description, activation does nothing (no crash, no fold/drag/selection, zero Registry mutation); when the server itself is cached unavailable, quick-new disables with a server-unavailable reason using read-only cached health (no new polling); available rows retain full official quick-new behavior (draft reuse/directory switch, composer focus, no server session until send, no Registry mutation/layout switch).
- [ ] **AVL-14**: Availability state is memory-only, strictly per server scope, never serialized into `workspace-registry.v1`, never bleeds across same-named directories in another scope, and stops all probing with zero Registry reads/writes when Custom sidebar mode is off; the registered `Workspaces/Registry` Story provides an interactive unavailable-state fixture alongside normal rows (neutral paths, `persists() == false` label, model/Story notice) with consistent order tables/guardrails passing.

### Independent Orphan `expanded` Maintenance (ORM) — ADR deferred maintenance note + v1.1 authorization

- [ ] **ORM-01**: Orphan `expanded` cleanup exists only as an explicit, independent feature maintenance operation (model/API + feature action + UI entry) and is never invoked by, merged into, or run as a side effect of ordinary `remove`, `remove_in`, `confirm_remove`, or the `Remove workspace` menu/dialog flow.
- [ ] **ORM-02**: Orphan classification (Definition A, `DC-20`) is: an `expanded` key with `true` value and non-empty normalized key for which there is **no matching `from_json`-valid record anywhere in `entries()`** (visible, removed, or cross-platform record whose `registrable` check fails under current platform); protection is computed from raw `entries` before `registrable` filtering plus live registry entries, so cross-platform/unavailable/removed record keys are never falsely classified orphan; keys with no matching record (including unmatched relative/empty keys) are orphan; no valid existing record's key is ever removed, and `entries` records are never deleted.
- [ ] **ORM-03**: Executing maintenance removes only the qualifying orphan keys from `expanded`, leaving all other `expanded` entries untouched, and returns a changed result plus removed count; every `WorkspaceEntry` field (directory/title/order/createdAt/removedAt), `scrollTop`, document `version`, and all non-orphan keys remain byte-equivalent; 0 orphans returns changed=false/count 0.
- [ ] **ORM-04**: Ordinary `remove` keeps Locked ADR semantics after v1.1: first valid removal of existing visible record (`removedAt` null) sets `removedAt`, deletes only its own `expanded` key, reports changed, writes once; repeated removal of an already-removed record, unregistrable path (empty/whitespace/relative), and no matching record **even when an orphan `expanded` key exists for that path** all return unchanged/false with zero timestamp/key/storage mutation; removing a row never removes unrelated orphan keys.
- [ ] **ORM-05**: Maintenance writes real storage at most once per execution, only for the active scope, only when at least one orphan was actually removed (`changed == true`), and only when the scope is `Phase::Ready` and `persists()` is true; it uses a dedicated `Ready`-gated API (never generic `BootedDirty` deferral and never mutating `scrollTop`/`sync_scroll`); 0 orphans or non-persistent/fixture hosts never write real storage (`updated_at`/value unchanged) while `persists() == false` fixtures still update in-memory state for Story inspection; before `Ready` the UI entry is disabled/not executable with no `notReady` toast and zero writes.
- [ ] **ORM-06**: Maintenance affects only the currently active server scope's document and orphan keys; other scopes' documents/orphans (even identical key strings) are untouched; when Custom sidebar mode is off it cannot run and performs zero storage reads/writes.
- [ ] **ORM-07**: A persistent feature-owned footer maintenance entry inside the Custom sidebar list area is reachable both with **0 visible workspace rows** (empty state) and with rows (collapsed/unavailable included); it is keyboard-focusable/activatable with visible focus ring, semantic role/label, and localized en/zh copy; with 0 orphans it remains visible and disabled with localized "no orphaned keys" reason tooltip/accessible description (`DC-21` default), disabled whenever preconditions (`Phase::Ready`, mode on) fail, and shows count when orphans exist; activation opens the confirmation dialog directly (no Settings/official chrome/row-only menu).
- [ ] **ORM-08**: From the 0-orphan state, no interaction (click/keyboard/programmatic entry) can trigger a destructive dialog or storage write; when enabled with N>0, activating opens the confirmation dialog showing N and removes exactly N only on Confirm.
- [ ] **ORM-09**: Confirmation dialog uses an official `DialogSize` preset and semantic tokens with en/zh copy explaining how many orphan keys will be removed and that no workspace rows, folders, sessions, titles, order, or remove history are deleted; default keyboard focus lands on `Cancel`; `Enter` on default Cancel, `Escape`, outside-click, or `Cancel` closes with zero data/key/storage change; Confirm performs the single cleanup write, closes, and moves focus to a sensible surviving visible target (exact trigger on Cancel/Escape; surviving entry/Add/header on Confirm); overlay traps focus, cleans up on server switch or leaving mode, and has zero side effects when dismissed.

### User-Facing Debt Outcomes & Scroll Decision (DBT)

- [x] **DBT-01**: Scroll restoration follows the chosen bounded auto-retry policy (`DC-14` Option A) landed with an explicit `ScrollState` enum + pure `step`: after cold start/reload with saved `scrollTop > 0`, if content is initially too short and later grows (`ScrollPos.max`/`source` aware), retry to the saved offset within a bounded logical window (<= 2.0s / finite attempts, keyed wakes only while in flight) without jumping if the user has scrolled (`Direct`/`Momentum`/input immediately cancels) and without ever persisting transient clamped/programmatic offsets; `420` restores once height suffices, `99999` stays byte-identical in storage, unchanged offsets write nothing, writes coalesce <= 1/frame; `03-IN-03`, `04-IN-04`, `03-IN-02` close as fixed only after real-host verification.
- [x] **DBT-02**: `WR-02`: `form.created` resolves its session id from `data.form.sessionID` (ignoring empty/`global` sentinels), and activity/permission events on a child session dirty the owning root row without listing child sessions as rows or stuffing `Deleted` onto root; owning root session row reflects current `input`/`working` status and clears correctly per STAT priority in real time matching official tab/session status, without relying on unrelated full sidebar rebuild and without modifying non-Registry modes.
- [x] **DBT-03**: `WR-05`: after reconnect and reload, collapsed workspace rows stay collapsed with no pre-fetched/hidden session batches, no stuck loading ghosts, and lazy-load only when expanded; open available rows reload once; repeated fold/unfold and scope switching keep load/dirty/cancel/in-flight sets correctly paired (including cancelled non-empty rows not re-entering `dirty`).
- [x] **DBT-04**: `WR-03`/`WR-06`: bounded tombstone/row-index/directory-cache eviction removes by recency/epoch order (never lexicographically smallest keys) with bounded caps and hysteresis, prevents fetch-evict flicker on newly expanded rows, and keeps deleted sessions non-resurrected; unreachable synchronous-host guards are removed while preserving live pre-group tombstone filtering, epoch values, and deletion non-resurrection.
- [x] **DBT-05**: `WR-04`/`X-01`: idle or unchanged frames do not bump `WORKSPACE_REGISTRY` slot version or `registry::stamp` and do not rebuild `sidebar-contents`; focus-restore polling reads logical clock/input state without stored implicit fields, fast-exits non-session focus without allocations, and writes the slot only on real state transition; new waterline/availability/add-open scroll bookkeeping follows the same rule (interior non-reactive state for bookkeeping, single reactive commit only on visible change); unused helpers (`with_scroll_top`, unused `entry_for_key`, `version` getter/field keeping JSON `"version"`, duplicate `project::is_visible_row`) and meaningless bindings are removed after verifying zero callers, with zero `#[allow(dead_code)]` and clippy clean.

### Bounded Evaluations (EVL)

- [ ] **EVL-01**: A dated `BootedDirty` evaluation record states the fixed behavior (pre-Ready mutations between `Booted` and `Ready` are held as `BootedDirty`, not overwritten by pre-edit storage, persisted once on `Ready`) and the exact evidence actually observed: model/Story staged transition/write-count observation and/or diagnostic-build real-host pre-Ready timing with hook removal and clean rebuild; if real-host timing remains non-deterministically reachable via normal UI, record that boundary explicitly and never claim real-host timing from Story/code audit; the evaluation also records whether the `BootedDirty -> Ready` promotion skips redundant writes when final value equals stored (and Windows/Web `boot_packet` behavior), never using SQL `updated_at` alone as write-call proof.
- [ ] **EVL-02**: A dated Web Phase 4 evaluation runs on a freshly built current wasm/Web bundle (not the old pre-Phase-4 bundle; `web.ps1 -Check` is build/check only) and observes exact-directory root filtering, status marks/tokens, 4-bucket relative time, incremental events, reconnect reload+probe, and per-scope `localStorage` keys; browser observations are labeled synthetic-attendance vs human-attended, human browser acceptance stays `pending (manual/human-attended)` until attended, blockers are documented with rows `blocked`/`pending`, and native SQLite results never substitute.
- [ ] **EVL-03**: `HostPlatform` evaluation delivers the chosen documented boundary + non-truncating write protection (`DC-15` Option B): `HostPlatform::current()` identity behavior and `REG-02` source remain unchanged; docs state the limitations (wasm/Web rejects Windows drive paths for Windows-hosted servers; native cross-OS remote scopes use client compile-OS flavor) and supported workarounds; decode records non-persistent `platform_mismatch_entries` when raw valid entries are absolute-valid for another platform but rejected only by current platform `registrable`, and while such mismatch/unverified state exists the scope's whole-document `to_json` storage writes (scroll/fold/cleanup) are blocked so stored bytes are never truncated; `Path boundaries` Story garbage-rejection expectations remain unchanged; Web Windows-path and cross-OS gates are explicitly `boundary-protected`/`blocked`/pending, never claimed functional pass.

### Layered Acceptance & Human Attendance (ACC)

- [ ] **ACC-01**: Every requirement records explicit evidence class (`Model/Story — persists()==false`, `Build/check`, `Code audit`, `Real-host — synthetic-attendance`, `Real-host — diagnostic-build synthetic-attendance`, `Real-host — human-attended`) with zero cross-class upgrades; in `packages/desktop` cwd, `cargo build -p opencode-desktop`, feature clippy `-D warnings`, `pwsh scripts/web.ps1 -Check`, and `pwsh scripts/guardrails.ps1` (14/14) pass, plus a manual read-only untracked `.rs` guard check (line cap <=800, zero `#[test]`/`#[cfg(test)]`/test paths, no `use crate::*`, forbid unsafe, folder-shape family) because global no-`git add` keeps new files invisible to `git ls-files` guard checks; `requirement-v2.md`, `requirement.md`, and reference images remain unmodified; no personal paths, real session IDs, credentials, or tailnet hostnames appear in code/Story/logs.
- [ ] **ACC-02**: `[pending (manual/human-attended)]` A human observer in live sessions with Custom sidebar ON and OFF verifies HIST-01..05 unimpeded and un-duplicated: message menu & hover actions present/routed official; Copy completeness & feedback nuance (user full `@path`, assistant text joined per official behavior, disabled blank, bottom Copy tick vs menu clipboard-only); Fork boundary/context/child omission/busy/30s timeout; latest Undo withdraw+draft restore+focus and earlier Revert boundary; snapshot-enabled local Git file restore vs non-Git/non-snapshot documented limitation; Undo Toast/failure timeout restore/in-progress disable/sub-session restrictions; no second copy/revert implementation added.
- [ ] **ACC-03**: `[pending (manual/human-attended)]` A human observer verifies light/dark/night-sky high-contrast/raised themes; Arabic RTL and LTR (sidebar mirror, title auto-direction, path LTR, chevron mirror, dialog/menu order); widths 136/200/248/640pt and narrow 740/1000 paths; reduced-motion (static ring, instant dialog/scroll); third card alignment, row hierarchy, Show more & lifted rows, unavailable icon/text/tooltip without squeezing actions, maintenance footer/dialog, status icons/11px tabular age legibility without color-only meaning, zero truncation/occlusion/baseline jump (MENT short labels excluded).
- [ ] **ACC-04**: `[pending (manual/human-attended)]` A human observer verifies keyboard-only & UIA flows: headers operable (unavailable headers no-op expand and stay focused); Shift+F10/right-click/More menus with Rename/Remove; quick-new/More keyboard reach; Up/Down/Home/End exactly rendered headers + waterline-visible rows with `scroll_into_view`; Show more focus ring + focus placement when hidden; dialogs trap focus, Rename preselects title and disables Save on trim-empty, default focus Cancel in Remove & maintenance dialogs, Escape/outside-click/Cancel zero side effects and exact-trigger focus return, server-switch/mode-off closes uncommitted dialogs; Windows UIA roles/names/descriptions incl. unavailable reason and expanded state, status slot hidden, zero waterline-hidden/unavailable session nodes.
- [ ] **ACC-05**: Real-host persistence/isolation records (agent-run labeled `synthetic-attendance`) prove native SQLite full-exit/restart, Web localStorage reload within documented boundary, and local + distinct non-local HTTP scope isolation: per-scope keys (`workspace-registry.v1` vs `<scope>\NUL workspace-registry.v1`) read/write only own scope; persisted `expanded` and orphan-cleanup results survive restart; cleanup preserves entries/removedAt/scrollTop; zero-change operations (0-orphan cleanup, repeat remove, duplicate add, unchanged rename, Remove Cancel, unavailable probe transition, waterline click/lift) leave value byte-identical and `updated_at` unchanged after settle; pre-hydration seeds not overwritten; mode-off zero Registry reads/writes with official Tabs/Sessions/Projects untouched; **human-attended sub-rows remain `pending (manual/human-attended)`**: Inbox removed-workspace reachability & deep link + re-add identity restore, non-blocking Toast for explicit user-action failure (distinct from silent UI-06), rapid interleaved scope/mode/add/picker/probe stress with zero cross-scope writes or stale auto-opens, full official Tabs/Sessions/Projects manual regression ON/OFF.
- [ ] **ACC-06**: Bookkeeping reconciliation is truthful and internally consistent without rewriting historical truth: `04-REVIEW-DISPOSITION.md` / `03-REVIEW-DISPOSITION.md` use allowed tokens (`open`/`fixed`/`skipped`/`deferred`) with frontmatter counts matching table rows and verifiable Source/evidence per closed row; `04-UAT.md` records G-04-4 closure via `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F with synthetic-attendance caveat while leaving Test 6/Web rows aligned to actual EVL outcomes (`blocked`/boundary, never all-pass); archived `.planning/phases/...` links in active gate docs are corrected to `.planning/milestones/v1.0-phases/...` without editing `04-VERIFICATION.md` `covered_files` (digest-hashed) or historical claims; A-1 Open-tabs pending rows (`05-REAL-HOST-GATE.md:59`) marked `superseded — removed by quick task 261229-w80`, not pass/pending; all genuinely unobserved human-attended items stay `pending (manual/human-attended)` and overall gates remain `partial`/`human_needed` unless dated human attendance actually occurred; historical SHAs/timestamps/observations preserved verbatim.

## Internal Code-Hygiene & Bookkeeping Closure (Non-Feature — Tracked as Phase Must-Haves)

These items are required by `PROJECT.md` / repo rules but are internal structure, dead code, or Story precision. They are not turned into fake user features; roadmapper must map each to a phase's must-haves/verification, and Phase 12 reconciles dispositions (only after the owning code lands).

| Item | Scope | Non-automated verification | Owning phase |
|---|---|---|---|
| `04-WR-01` (post-`261229-w80`) | Verify no rendered element displays `OpenTabInfo.title`; titles flow via `SessionStore` + `session_stamp` on open rows; no broad `session_stamp`, no `react.rs`/`shell/tabs/actions.rs` edits | Code audit + live `session.renamed` check on expanded row; close disposition as `skipped` (finding moot after strip removal) with Source citing `261229-w80` | Phase 6 |
| `04-WR-02` | Adapter `on_session_event`: `form.created` sid from `data.form.sessionID`, ignore `""`/`global`, `Activity` child->root via `root_of`, keep shutdown filter, mode-off early return | Code audit + Story `session_event(Activity)` dirty trace + real-host form/question status update with synthetic-attendance label | Phase 6 |
| `04-WR-03` | Recency/epoch-ordered bounded eviction for tombstones/index/directory cache; caps + hysteresis; no lexical self-eviction / tombstone resurrection | Code audit + Story deterministic IDs (`"0000-low"` latest) + clippy `-D warnings` | Phase 6 |
| `04-WR-04` | Remove per-frame `registry_mut()` / stored `focus_clock`/`focus_user_input`; read `tx.clock()`/`tx.input_waiting()`; write slot only when `next != before`; zero-alloc `Idle` fast exit | Code audit + real-host idle/stamp/perf observations + clippy | Phase 6 |
| `04-WR-05` | Reconnect reload only `open` rows, cancellation guards during reload frames, `row_index` built from loaded open keys | Code audit + real-host reconnect collapse/expand observation | Phase 6 (seam) / Phase 8 (`open` switch) |
| `04-WR-06` | Remove unreachable synchronous async-reply guards and dead attempt fields; keep epoch + pre-group tombstone filtering and update sync contract comment | Code audit + real-host delete non-resurrection + clippy | Phase 6 |
| `04-IN-01` + unused helpers | Delete only zero-caller helpers after features land (`with_scroll_top`, `entry_for_key` may be used by orphan maintenance, `version` getter + private field keeping JSON `"version"`); merge/delete `project::is_visible_row` duplicate; remove meaningless binding | `rg` zero-callers + clippy `-D warnings` + guardrails | Phase 6 (`attempt` binding) / Phase 11 (helpers after features) / Phase 12 disposition |
| `04-IN-02` | Shared pure mute mask helper used by adapter and Story so Story `muted` observations genuinely exercise masking; labels truthful | Code audit + Story output check + real-host mute visual check (human part in ACC-03) | Phase 6 |
| `04-IN-03` (colon focus prefix) | `rendered_session_owner` already compares exact `session_elem_key == elem_key` since 04-02; verify no `split(':')`/prefix parsing remains | Code audit + close disposition `fixed` citing current lines | Phase 6 |
| `04-IN-04` + `03-IN-02` | Convert `ScrollState` bool/Cell fields (`saved`/`observed`/`restore_pending`/`restore_issued`/`restore_armed`/`restore_ignore`) to explicit enum + pure `step` returning effects | Code audit + clippy + Story trace + real-host 99999/420/user-scroll checks | Phase 7 |
| `03-IN-01` | Archived `03-01-SUMMARY.md` reference drift: add dated erratum note in current v1.1 gate doc with correct command/path; fix active gate links to archived paths; do not rewrite archived SUMMARY prose | Doc/link check + disposition `fixed`/`skipped` with Source note | Phase 12 |
| `03-IN-03` scroll late-growth | Implemented per `DC-14` Option A bounded retry with explicit state machine; real-host `420` restore + `99999` preserved; disposition `fixed` after verification (never mark fixed before) | Real-host §8.3 protocol + SQLite byte check + Story trace | Phase 7 / Phase 12 disposition |
| Disposition/UAT/gate bookkeeping | Update disposition YAML/table/frontmatter counts, `04-UAT.md` reconciliation, active archived path fixes, A-1 `superseded` row, single-owner final reconciliation; historical SHAs/claims untouched; `04-VERIFICATION.md covered_files` untouched | Node consistency check + `Test-Path` link checks + schema check | Phase 12 |

## Future Requirements (Post-v1.1 — Not Committed)

- No committed post-v1.1 feature list exists; post-v1.1 goals are defined only after v1.1 acceptance closes.
- Residual human-attended observations still pending at v1.1 close remain open under their own gates (`pending (manual/human-attended)`), not new feature scope; closing them requires a dated human-attended session on the shipped build.
- Optional future hardening only if v1.1 real-host use surfaces a concrete need: e.g., manual user-triggered "retry availability check" (requires explicit user approval beyond REG-10's first-load/reconnect probing), or cosmetic row polish deferred from UI-SPEC.

## Out of Scope

| Feature | Reason |
|---|---|
| `@` reference short paths (`MENT-01..08`, `REQ-file-mention-short-path`, A8) | **Closed / won't do**, not a future backlog item: pinned Rune `591bc516` has no per-pill display-label/help APIs and `display_pills` drops length-changing pill ranges (`rune-edit/src/display.rs:404-407`), losing pill chip/icon/style (violates MENT-02/03); spike `261230-jnp`. Requires upstream Rune capability + separately approved project. |
| A-1 Open tabs flat strip | Superseded/removed by quick task `261229-w80`; custom list renders only registered workspaces + nested sessions. Existing pending gate row must be marked `superseded`, not re-tested. |
| `Show less` control; persisted waterline / `revealed` / legacy `workspace-sidebar-ui.v1` migration | Explicitly excluded by UI-05 / REG-09 / requirement-v2 §3.2; waterline is memory-only. |
| Cold-start auto-open at app launch | Explicitly excluded by requirement-v2 §3.2; distinct from user-initiated UI-06 add/restore auto-open. |
| Orphan cleanup inside ordinary `remove` or merged into Remove flow | Locked ADR forbids it; cleanup is a separate explicit maintenance operation only. |
| Settings entry / official chrome for maintenance, or per-row-only menu entry | Zero cross-feature dependency (`features/settings` cannot depend on workspace-registry); must be reachable at 0 visible rows inside feature list area. |
| Deleting/modifying directories, sessions, server Project rows, DB schema; new server/protocol/core fields; model-visible input changes | Core isolation constraints (PROJECT.md constraints; requirement-v2 §3.2). |
| Cursor pagination / fetching beyond 50 sessions; subdirectory/child sessions listed under parent workspace rows; `Ungrouped` fallback groups; auto-follow directory rename; deriving rows from session/git worktrees | Explicit exclusions (requirement-v2 §3.2); child events only dirty existing root rows (WR-02). |
| `fs.realpath` symlink/8.3/case alias merging | Documented v1 limitation (`PROJECT.md:71`); never silently merged. |
| New automated tests under `packages/desktop` (`#[test]`, `#[cfg(test)]`, test files/mocks) | Repo policy; verification only via build, Story/fixture, real-host/manual observations; no speculative hardening. |
| New third-party dependencies; modifying pinned `anomalyco/rune` rev; touching `packages/core`/Protocol/Server/TUI/official Projects/Tabs/Sessions/HIST | Hard constraints; MENT would need separate approved project; no schema field additions. |
| Rewriting `requirement.md`, `requirement-v2.md`, reference images, or historical v1.0 evidence claims | Specs and historical records are immutable; only dated append-only reconciliation notes in current v1.1 artifacts. |
| Cross-OS field-level storage merge / BootedDirty multi-window merge | Not committed; evaluation records boundary only unless separately approved. |

## Traceability

Which phases cover which requirements. Every v1.1 requirement maps to exactly one primary phase.

| Requirement | Phase | Status |
|---|---|---|
| WAT-01 | Phase 9 | Pending |
| WAT-02 | Phase 9 | Pending |
| WAT-03 | Phase 9 | Pending |
| WAT-04 | Phase 9 | Pending |
| WAT-05 | Phase 9 | Pending |
| WAT-06 | Phase 9 | Pending |
| WAT-07 | Phase 9 | Pending |
| WAT-08 | Phase 9 | Pending |
| WAT-09 | Phase 9 | Pending |
| WAT-10 | Phase 9 | Pending |
| WAT-11 | Phase 9 | Pending |
| WAT-12 | Phase 9 | Pending |
| AOP-01 | Phase 10 | Pending |
| AOP-02 | Phase 10 | Pending |
| AOP-03 | Phase 10 | Pending |
| AOP-04 | Phase 10 | Pending |
| AOP-05 | Phase 10 | Pending |
| AOP-06 | Phase 10 | Pending |
| AOP-07 | Phase 10 | Pending |
| AOP-08 | Phase 10 | Pending |
| AOP-09 | Phase 10 | Pending |
| AOP-10 | Phase 10 | Pending |
| AOP-11 | Phase 10 | Pending |
| AOP-12 | Phase 10 | Pending |
| AVL-01 | Phase 8 | Gaps Found |
| AVL-02 | Phase 8 | Gaps Found |
| AVL-03 | Phase 8 | Gaps Found |
| AVL-04 | Phase 8 | Gaps Found |
| AVL-05 | Phase 8 | Gaps Found |
| AVL-06 | Phase 8 | Gaps Found |
| AVL-07 | Phase 8 | Gaps Found |
| AVL-08 | Phase 8 | Gaps Found |
| AVL-09 | Phase 8 | Gaps Found |
| AVL-10 | Phase 8 | Gaps Found |
| AVL-11 | Phase 8 | Gaps Found |
| AVL-12 | Phase 8 | Gaps Found |
| AVL-13 | Phase 8 | Gaps Found |
| AVL-14 | Phase 8 | Gaps Found |
| ORM-01 | Phase 11 | Pending |
| ORM-02 | Phase 11 | Pending |
| ORM-03 | Phase 11 | Pending |
| ORM-04 | Phase 11 | Pending |
| ORM-05 | Phase 11 | Pending |
| ORM-06 | Phase 11 | Pending |
| ORM-07 | Phase 11 | Pending |
| ORM-08 | Phase 11 | Pending |
| ORM-09 | Phase 11 | Pending |
| DBT-01 | Phase 7 | Complete |
| DBT-02 | Phase 6 | Complete |
| DBT-03 | Phase 6 | Complete |
| DBT-04 | Phase 6 | Complete |
| DBT-05 | Phase 6 | Complete |
| EVL-01 | Phase 12 | Pending |
| EVL-02 | Phase 12 | Pending |
| EVL-03 | Phase 12 | Pending |
| ACC-01 | Phase 12 | Pending |
| ACC-02 | Phase 12 | Pending |
| ACC-03 | Phase 12 | Pending |
| ACC-04 | Phase 12 | Pending |
| ACC-05 | Phase 12 | Pending |
| ACC-06 | Phase 12 | Pending |

**Coverage:**
- v1.1 requirements: 61 total (WAT 12, AOP 12, AVL 14, ORM 9, DBT 5, EVL 3, ACC 6)
- Mapped to phases: 61
- Unmapped: 0

### Non-Feature Hygiene & Bookkeeping Mapping (Tracked as Phase Must-Haves/Verification)

These rows are internal structure/debt/bookkeeping, not user-feature requirements, and do not change the 61/61 feature-requirement coverage above.

| Item | Owning phase(s) | Mapping note |
|---|---|---|
| `04-WR-01` (post-`261229-w80`) | Phase 6 | Verify tree and close `skipped` (moot after A-1 strip removal); Source cites quick task `261229-w80` |
| `04-WR-02` | Phase 6 | Delivered with DBT-02 |
| `04-WR-03` | Phase 6 | Delivered with DBT-04 |
| `04-WR-04` | Phase 6 | Delivered with DBT-05 |
| `04-WR-05` | Phase 6 (seam) / Phase 8 (`open` switch) | Phase 6 reload/open seam; Phase 8 completes `row_open` reload domain (AVL-12) |
| `04-WR-06` | Phase 6 | Delivered with DBT-04 |
| `04-IN-01` + unused helpers | Phase 6 (`attempt` binding) / Phase 11 (remaining helpers) / Phase 12 (final disposition) | `with_scroll_top`, `entry_for_key`, `version` getter/field, duplicate `project::is_visible_row` removed only after zero-caller `rg`; close `fixed` only after verified |
| `04-IN-02` | Phase 6 | Shared pure mute mask helper used by adapter and Story; truthful labels |
| `04-IN-03` (colon focus prefix) | Phase 6 | Verify exact `session_elem_key == elem_key` with no `split(':')`; close `fixed` |
| `04-IN-04` + `03-IN-02` | Phase 7 | Explicit `ScrollState` enum + pure `step` (DBT-01) |
| `03-IN-01` | Phase 12 | Dated erratum/reference closure without rewriting archived SUMMARY prose |
| `03-IN-03` (scroll late growth) | Phase 7 / Phase 12 disposition | Per `DC-14`: Option A `fixed` only after real-host verification; Option B `skipped`, never `fixed` |
| Disposition/UAT/gate bookkeeping | Phase 12 | Single-owner reconciliation of disposition YAML/table/counts, `04-UAT.md`, superseded A-1 row, and active archived-path links |

---

*Requirements defined: 2026-12-30*
*Last updated: 2026-12-30 after roadmap creation (Phases 6–12; traceability 61/61 mapped, 0 unmapped)*
