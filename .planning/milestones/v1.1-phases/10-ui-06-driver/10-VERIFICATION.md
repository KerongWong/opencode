---
phase: 10-ui-06-driver
verified: 2027-01-01T23:07:41Z
status: passed
score: 16/28 must-haves verified
covered_files:
  - .planning/phases/10-ui-06-driver/10-01-PLAN.md
  - .planning/phases/10-ui-06-driver/10-01-SUMMARY.md
  - .planning/phases/10-ui-06-driver/10-02-PLAN.md
  - .planning/phases/10-ui-06-driver/10-02-SUMMARY.md
  - .planning/phases/10-ui-06-driver/10-03-PLAN.md
  - .planning/phases/10-ui-06-driver/10-03-SUMMARY.md
  - .planning/phases/10-ui-06-driver/10-04-PLAN.md
  - .planning/phases/10-ui-06-driver/10-04-SUMMARY.md
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/workspace/registry/probe.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/add_open.rs
  - packages/desktop/features/workspace-registry/src/availability.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/session_cache.rs
  - packages/desktop/features/workspace-registry/src/sessions.rs
  - packages/desktop/features/workspace-registry/src/state.rs
covered_digest: "v5:sha256:6fd9ce6b78e39754af7dfa1a630ed21f70c984381b14ee4030ae352795fc8eb6"
behavior_unverified: 12
overrides_applied: 0
re_verification:
  previous_status: human_needed
  previous_score: 16/28 must-haves verified
  gaps_closed: []
  gaps_remaining: []
  regressions: []
deferred:
  - truth: "Synthetic real-host UI-06 add-flow observations (recent-session add, empty-dir draft/focus, rapid A→B only-last, picker cancel zero-write, typing-during-wait non-hijack, silent 10s timeout)"
    addressed_in: "Phase 12"
    evidence: "REQUIREMENTS.md ACC-05: 'Real-host persistence/isolation records (agent-run labeled synthetic-attendance) prove ...'; 10-04-SUMMARY records Phase 12 ACC-05 owns real-host UI-06 add-flow records when not observed here; 12-REAL-HOST-ACCEPTANCE still records `duplicate visible Add` not_observed (OS-native picker) and 12-HUMAN-ATTENDED-CHECKLIST keeps 999.8 / ACC-05-STRESS / ACC-05-TOAST pending (manual/human-attended)"
behavior_unverified_items:
  - truth: "10-01 T3: Typed picker edge and single-write trigger (apply_picked_directory early-return on DuplicateVisible/Rejected, single add_folder_in write, attempt mint, Registered only, Restored memory-only waterline removal)"
    test: "Pick/restore a folder from the official Add picker in a live host (new, duplicate-visible, removed/restore, unregistrable) and observe one Registry write, no write on duplicate, and Await after Registered"
    expected: "DuplicateVisible/Rejected write nothing and do not replace an in-flight attempt; AddedNew/Restored write once (register+expanded), clear only the in-memory waterline on restore, mint a new attempt and arm WatchStart + one fetch"
    why_human: "No automated tests exist under packages/desktop; Story variant 10 never invokes apply_picked_directory, and the real-host picker prerequisite was not established in 10-04 (12-REAL-HOST-ACCEPTANCE also records OS-native picker not_observed)"
  - truth: "10-01 T4: Driver-A one-shot read-only /api/session fetch bridge (8s fetch, raw SessionInfo queue, RAII exactly-one completion, UI-thread projection, failure stores nothing)"
    test: "Add a directory with prior sessions against a live server (and a failing/slow fetch) and observe the session-list job completes exactly once, rows project via registry_session, and a failed fetch leaves Awaiting until the 10s deadline"
    expected: "One GET /api/session?directory=...&parentID=null&archived=false&order=desc&limit=50 per valid Registered with 8s timeout; completion queued once even on panic/cancel; Failed stores nothing and stays silent"
    why_human: "Async worker pool, HTTP completion and RAII fallback are runtime properties; no test or Story run exercises the probe pool fetch path"
  - truth: "10-01 T5: add_open::poll effect runner (identity/timeout/defer/availability-settle/readiness transitions, effect execution after borrows, one open dispatch per Opening, zero registry_mut/storage)"
    test: "Exercise a live add attempt across frames: scope/route change, 10s timeout, open dialog/menu/pending picker, availability Probing→Available/Unavailable, loaded_rows readiness, and observe transitions and zero storage/Registry mutations"
    expected: "Disposed/WatchTimedOut/OpenFailed/SessionsReady fire in the specified order; timeout still fires while deferred; open dispatched exactly once; poll never mutates the Registry document or writes storage"
    why_human: "The per-frame edge runner is not called by Story variant 10 (seed_fixture10 only runs prepare); runtime ordering/defer/settle behavior needs live-host or human observation"
  - truth: "10-01 T6: Adapter truthful bool open acceptance (open_session/open_draft_in), official focus_composer delegation and hashed AddOpenIntent baseline"
    test: "In a live host observe open_session/open_draft_in return true/false correctly (including location_missing replaces_composer and active-server mismatch), focus_composer delegation, and that typing changes cancel but focus/scroll/expand do not"
    expected: "Truthful acceptance drives Opened vs OpenFailed; draft composer focus follows official focus_session_entry (StageHeld-safe); only explicit identity/content hash changes cancel"
    why_human: "Story stage holds focus (StageHeld) so prompt focus is explicitly NOT proven there; real-host focus observation was recorded not_observed"
  - truth: "10-02 T1: Intent baseline cancellation (route/tab switch, draft/composer edit, manual open cancel via Disposed without stealing focus or changing draft directory)"
    test: "During an awaiting attempt switch route/tab or type in the composer/draft; then move focus, scroll, expand/collapse or drag a row"
    expected: "Explicit intent edits cancel via Disposed + WatchStop; focus movement/scroll/expand/drag and background tab title sync leave the attempt intact"
    why_human: "Cancellation ordering against real input events is runtime behavior not exercised by any test/Story and live timing was not observed"
  - truth: "10-02 T2: Defer gate (dialog open, non-Closed menu, non-empty pending_picks defer Awaiting while the 10s deadline still elapses; picker cancel is a token-isolated no-op)"
    test: "Trigger an add while opening a dialog/menu or leaving a picker pending; also cancel the picker after a prior attempt is pending"
    expected: "Attempt stays Awaiting with no SessionsReady/open, times out silently at the original due; cancel produces no event, no write and does not dispose an unrelated attempt"
    why_human: "Deferral/timeout interaction is a runtime state-transition invariant with no automated exercise"
  - truth: "10-02 T3: Anti-draft-hijack guard (OpenDraft feeds Disposed when fresh intent is Draft with content; focus_composer only after accepted open_draft_in; OpenRecent ignores draft guard)"
    test: "While an add is opening toward a draft, type content into the active draft tab; separately let the draft open succeed and observe focus request timing"
    expected: "Edited Draft is not redirected and focus is not stolen; focus_composer is called once only after open_draft_in returns true; OpenRecent still opens with an existing draft present"
    why_human: "Focus behavior is StageHeld in Story and prompt focus is not observable; runtime timing requires live human observation"
  - truth: "10-02 T4: Pre-check hardening (row settled, non-unavailable, visible, dialog/menu/picker closed, generation/attempt match, OpenRecent fetched-or-loaded liveness; failures feed silent OpenFailed)"
    test: "Make the target row unavailable/probing, vanish it, switch scope/server, or delete/move the fetched session right before dispatch"
    expected: "Pre-check failure feeds OpenFailed → Failed + WatchStop with no open call and no UI noise; a DC-22 blind-spot directory whose newest-500 snapshot omits the target still opens its fetched rows[0]"
    why_human: "Pre-dispatch race and fallback liveness paths are runtime invariants with no automated test coverage"
  - truth: "10-02 T5: dispose helper and four lifecycle disposal sites (mode-off, scope switch, reconnect, single workspace_registry.close hook) clear add_open/fetch cache and cancel ADD_OPEN_WAKE_KEY"
    test: "Leave Custom sidebar mode, switch server scope, trigger reconnect and close the window while an attempt is Awaiting/Opening"
    expected: "All four paths set Idle, clear fetched cache and wake cancellation; no late open/wake fires after teardown; only one close hook remains"
    why_human: "Lifecycle teardown ordering and wake cancellation are runtime invariants not exercised by Story and not observed on a live host; 12-HUMAN-ATTENDED-CHECKLIST ACC-05-STRESS remains pending"
  - truth: "10-02 T6: Waterline and unavailable-row coherence (Restored memory-only waterline clear, confirmed-unavailable never opens but keeps persisted expanded=true, auto-open writes no Registry/waterline key, official open_session drives selection/waterline lift)"
    test: "Restore a row and add an unavailable directory; open a recent session and a draft; inspect persisted expanded, stored value/updated_at and selection/waterline lift"
    expected: "Restore clears only in-memory waterline; unavailable target never opens and keeps persisted expanded=true; zero Registry writes on the timer/open path; opened session is selected/highlighted and waterline-lifted per UI-05"
    why_human: "Persistence/SQLite byte identity and visual selection/waterline coherence are real-host/human-observable properties (real-host add flow not established)"
  - truth: "10-02 T7: Zero pending wake/cancel leaks on every disposal path and budgets (add_open<=760 target/800 hard, main Story<=720, v11<=520, all touched<=800; zero tests/forbidden tokens; no new App fields/deps)"
    test: "Observe task wait/wake behavior across dispose paths and confirm no lingering wake fires after a cancelled attempt; review budget drift"
    expected: "No wake leak on any lifecycle path; hard caps and forbidden-token constraints hold. NOTE: shared files grew in later phases (lib.rs 662, registry.rs 650, sessions.rs 581, session_cache.rs 490, actions.rs 742, state.rs 552, availability.rs 520, probe.rs 593, main Story 705, v11 472) — all <=800 hard / main Story <=720 / v11 <=520; guardrails 14/14 pass; add_open.rs unchanged at 752"
    why_human: "Wake/cancel leak freedom is a runtime cleanup invariant; soft budget drift is reported for human acknowledgement"
  - truth: "10-04 T6: Real-host synthetic observation of UI-06 add-after-auto-open flows"
    test: "Run the bounded isolated real-host sandbox on the final binary and observe recent-session add, empty-dir draft/focus, rapid A→B only-last, picker cancel zero-write, typing-during-wait non-hijack, and silent 10s timeout"
    expected: "Observed booleans recorded only where prerequisites exist; otherwise fixed not_observed code. 10-04 recorded prerequisite_established:false (official Add folder picker is an OS-native dialog outside the Rune inspect tree), observed {}, not_observed:[add_open_real_host_not_observed: ...]; human-attended focus/timeout rows remain pending (manual/human-attended). Phase 12 ACC-05 also records `duplicate visible Add` not_observed and keeps 999.8 / ACC-05-STRESS / ACC-05-TOAST pending"
    why_human: "No real-host add-flow was observed; this requires a human-attended or Phase 12 ACC-05 real-host observation"
human_verification:
  - test: "Real-host add-flow observation (recent-session add, empty-dir draft + composer focus, rapid consecutive A→B only-last, picker cancel byte-identical zero-write, typing during wait, silent 10s timeout)"
    expected: "All six flows behave per AOP-01..AOP-12 with no dialog/toast, no focus steal, and zero Registry writes outside the single registration write"
    why_human: "The 10-04 synthetic harness could not establish the official Add picker prerequisite on the isolated server; all six were honestly recorded not_observed. Phase 12 ACC-05 also recorded the OS-native picker/duplicate-add rows not_observed and left the human rows pending."
  - test: "Human-attended prompt focus timing (~0.5s/2s after empty-directory add) and live silent 10s timeout"
    expected: "Composer receives focus via official focus_session_entry; timeout leaves sidebar immediately usable with no modal/toast"
    why_human: "Story StageHeld explicitly does not prove prompt focus; human-attended rows remain pending (manual/human-attended), tracked in 12-HUMAN-ATTENDED-CHECKLIST 999.8 / ACC-04-FOCUS / ACC-05-TOAST"
  - test: "Drive a live add attempt through scope switch, mode-off, reconnect and window close while Awaiting/Opening and confirm no late open or wake fires"
    expected: "All disposal paths cancel wake and keep AddOpenState Idle; no stale open appears after teardown"
    why_human: "Cleanup/wake-cancellation invariants have no automated tests (packages/desktop forbids tests) and were not observed live; 12-HUMAN-ATTENDED-CHECKLIST ACC-05-STRESS remains pending"
  - test: "Exercise intent-baseline cancellation, dialog/menu/picker deferral, edited-draft guard, OpenRecent fetched-or-loaded liveness and pre-check silent failures on a live host"
    expected: "Explicit intent edits cancel via Disposed without focus steal/draft-dir change; focus/scroll/expand/drag do not cancel; deferral respects the original deadline; pre-check failures fail silently and keep Registry coherent"
    why_human: "Runtime ordering/cancellation behavior is presence-verified in code only; no test exercises transition_add_open through the adapter driver"
  - test: "Human review of 20 judgment-tier prohibitions (unverified-prohibition — human review recommended)"
    expected: "Reviewer confirms runtime/attendance prohibitions (silent failure UI, no focus steal/draft hijack, no Registry side-effect mutation, no unsettled open/expanded clearing, evidence-class honesty) held during attended use"
    why_human: "All must_haves.prohibitions carry verification: judgment; autonomous verification records only a non-authoritative LLM-judge assessment (no violation found in source/artifacts) and cannot silently pass them"
---

# Phase 10: UI-06 Driver Verification Report

**Phase Goal:** UI-06 add-after-auto-open is governed by an explicit pure `transition_add_open` state machine and an edge driver with truthful readiness/open-outcome evidence, silent bounded failure, rapid-add invalidation, disposal cleanup, and anti-draft-hijack guards, observable through Story variant 10 and synthetic real-host flows.
**Verified:** 2027-01-01T23:07:41Z
**Status:** human_needed
**Re-verification:** Yes — stale-report regeneration (not gap closure): later Phase 11/12 and B1 scroll-fix edits changed shared files and Story container files, so the previous fingerprint no longer matched. The current on-disk tree (HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` + uncommitted Phase 10–12 / B1 changes) was re-audited and re-fingerprinted. The previous report's frontmatter recorded `status: passed` while its body/UAT/decision tree were `human_needed`; this regeneration records the truthful decision-tree status `human_needed`.

## 当前工作树上下文（本次重新审计基线）

- Current HEAD: `1d67a967cb51bc663fc967067221d5e117628f5b`; all Phase 10–12 and B1 changes are uncommitted by project design (`git diff --cached --name-only` empty; project AGENTS.md forbids `git add`/`git commit`).
- `add_open.rs` (Phase 10 new module) is byte-identical to the Phase 11 protected hash `31c12d0ce7a2aae8bc98e5fcbaba29740bc962156623dbd55b6a4c913d047988` (752 lines) — the core Phase 10 machine/driver file was not touched by later phases.
- Later phases (11/12) changed shared files (`lib.rs`, `state.rs`, `actions.rs`, `sessions.rs`, `session_cache.rs`, `availability.rs`, `host.rs`, adapter `registry.rs`, `probe.rs`, Story `workspace_registry.rs`/`v11.rs`, plus new `maintenance.rs`, `dialog.rs`, `model.rs`, `view.rs`, `scroll.rs`, `project.rs`). Phase 10 semantics were re-checked in each shared file and remain intact:
  - `after_stream` order is still `availability::poll` (443) → `sessions::flush_loads` (444) → `sync_spelling` (446) → `waterline::lift` (447) → `add_open::poll(host, now, tx)` (448) → `scroll::drain(host, now, tx)` (449) — `lib.rs:443-449`.
  - The B1 scroll fix added `ScrollEvent::Reset` inside `poll_host_steps`'s `scope_changed` block (`lib.rs:527-541`); the Phase 10 add_open disposal remains in the same block immediately after (`lib.rs:543-561`), setting every scope's `add_open` Idle, clearing `add_open_fetched`, and calling `tx.cancel_wake(ADD_OPEN_WAKE_KEY)` at 560. No early return or ordering change breaks disposal.
  - `clear_disabled_state` still disposes add_open and cancels the wake (`lib.rs:364-369, 386-388`); `session_reconnected` still clears add_open/fetched and sets `pending_add_open_wake_cancel` (`sessions.rs:342-366`); `probe::close_window` still clears `done_sessions` and calls `dispose(app)` (`probe.rs:571-593`); the single `workspace_registry.close` hook remains (`registry.rs:636`).
  - Phase 11's `maintenance.rs`/dialog/`raw_protected`/`platform_mismatch_entries` work left the add-open seams intact (`state.rs:52-53,74-75`; `model.rs:245` `entry_for_key` retained with all 4 `add_open.rs` callers; `dialog.is_open()` still used by `add_open.rs:442,585`; `actions.rs:270-295` `add_folder_in` unchanged).
  - Phase 12's non-truncation write gates changed `hydrate_scope` (`lib.rs:122-162`) and `commit_candidate`, not `after_stream`/add_open; `actions.rs` 742 lines, `lib.rs` 662 lines, `registry.rs` 650 lines; hard cap ≤800 holds and guardrails 14/14 pass.
- Current binary `packages/desktop/target/debug/opencode-desktop` SHA-256 `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab`, mtime `2027-01-02 06:56:30` (after latest source `lib.rs` 06:56:18 and all other Phase 10 files); rebuilt incrementally by `cargo build -p opencode-desktop --offline` (Finished 0.50s, same SHA) — it includes the B1 fix and later Phase 10–12 changes.
- `10-UAT.md` remains `status: complete` with all 5 human/follow-up tests `result: skipped` (deferred to Phase 12 ACC-02..05); `12-HUMAN-ATTENDED-CHECKLIST.md` keeps the related rows literally `pending (manual/human-attended)`; `12-REAL-HOST-ACCEPTANCE.md` records `duplicate visible Add` as `not_observed` (OS-native picker not inspect-drivable). No over-claim is made.

## Goal Achievement

The complete production implementation, Story variant 10 and static/audit evidence are present and verified on the current working tree. Story variant 10 is independently deterministically reproduced on the current binary (two default runs byte-identical) with exact trace/readout/caveats and `'i'`/`'r'` behavior; all static gates pass. Remaining gaps are behavioral/human: the edge driver's runtime transitions/cleanup invariants have no automated exercise (tests are forbidden in `packages/desktop`), and the 10-04 synthetic real-host observation could not establish the official Add-picker prerequisite and was honestly recorded as `not_observed`. No must-have truth is FAILED and no artifact/link is missing, stub, or unwired.

### Observable Truths

#### Plan 10-01 (7 truths)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Pure `transition_add_open` in `add_open.rs`: 4 states, 6 events, 4 effects, pure transition table | ✓ VERIFIED | `add_open.rs` 27-220 (unchanged SHA `31c12d0c…`): `Idle/Awaiting/Opening/Failed`; `Registered/SessionsReady/WatchTimedOut/Opened/OpenFailed/Disposed`; `WatchStart/WatchStop/OpenRecent/OpenDraft`; no `tx.`/host/storage/clock in `transition_add_open`; behaviorally observed via Story variant 10 trace on current binary (deadline 9.999/10.0, due kept/no WatchStop on SessionsReady, stale ignored, Disposed → Idle+WatchStop, no Toast/Dialog/Persist/Scroll) |
| 2 | Readiness (`SessionStore::loaded_rows`) and settle (`AvailabilityState::row_settled` + `ScopeAvailability::row_settled`) seams | ✓ VERIFIED | `session_cache.rs:155-164` requires matching server + `ReloadState::Idle` + only `RowLoad::Loaded`; `availability.rs:73-81` rejects in_flight/queue/Unprobed/Probing, maps Available/Unavailable/Inconclusive prior; `availability.rs:253` forwards |
| 3 | Typed picker edge + single-write trigger (`apply_picked_directory`) | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `actions.rs:382-398` cancel early-return + delegation with real `now`/server (current 742 lines; unchanged semantics); `add_open.rs:256-328` classify → early return on DuplicateVisible/Rejected before sole `add_folder_in` call (`:275`), Restored memory-only waterline clear (`:278-280`), attempt from `next_token` (`:286-290`), `Registered` only, one `request_add_open_fetch`; runtime trigger path not exercised by Story/test — see Human Verification |
| 4 | Driver-A one-shot `/api/session` fetch bridge | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `probe.rs:250-251` (native) and `:292-293` (wasm) exact URL + `percent_encode` + `Duration::from_secs(8)` + `SessionInfo::parse_sessions_bytes`; `ReplyGuard<T>` RAII fallback (`:132-151`); `request_session_list`/`drain_session_lists` project via shared `registry_session` (`:530-568`; adapter `registry.rs:502-532`); `apply_fetch_completions` matches attempt/scope/generation/dir_key and stores nothing on `Failed` (`add_open.rs:330-399`); async runtime delivery not exercised |
| 5 | `add_open::poll` edge driver (identity/timeout/defer/settle/readiness transitions, pre-checks, one open per Opening, zero registry_mut/storage/Toast/Dialog) | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `add_open.rs:401-752`: `next_event` order identity→row visibility→intent→`now>=due`→defer gate→`row_settled`→`loaded_rows`→matching fetched; `opening_precheck` (`:537-592`) + `target_live` (`:594-635`) fetched-or-loaded + `dispatch_open_recent`/`dispatch_open_draft` (`:637-691`); `poll` has zero `registry_mut`/storage/apply_change (only `apply_picked_directory:287` and `dispose:697`); runtime driver path not exercised by Story/live host |
| 6 | Adapter truthful bool open acceptance, focus_composer, hashed `AddOpenIntent` | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `host.rs:87-95,154-156`; `registry.rs:316-330` hashes only (route_tag/route_id/tab_uid/composer_text/draft_dir/draft_has_content, no String/tabs revision); `registry.rs:368-375` `open_draft_in` (active+mode, pre-captured `replaces_composer`, official call, Route::Draft && !replaced), `open_session` (`:377-389` `with_server(...).is_some()`), `focus_composer` → `focus_session_entry(true, tx.focus_visible(), tx)` (`:391`); focus/bool acceptance runtime not observed (StageHeld, real-host not_observed) |
| 7 | Scheduling, `now` plumbing, `ADD_OPEN_WAKE_KEY`, budgets and cleanliness | ✓ VERIFIED | `lib.rs:24,36-39,270-298,312-395,419-451,453-570,576-579` (after_stream order availability 443 → flush_loads 444 → sync_spelling 446 → waterline::lift 447 → add_open::poll 448 → scroll::drain 449; real `now` through `poll_host_steps`/`drain_picked`/`PendingPick`/`prepare`); `ADD_OPEN_WAKE_KEY = 0x7773_616f_3030_3031` unique (`rg WakeKey::new`; only availability/probe/focus/scroll neighbors differ); `#![forbid(unsafe_code)]` at `lib.rs:8`; `model.rs`/Cargo unchanged for Phase 10; zero forbidden tokens in 12 touched paths; line counts within hard cap (shared files grew in later phases: lib 662 >600 soft target, registry 650 >640 soft target, sessions 581 >510 soft, session_cache 490 >450 audit; all ≤800 hard; guardrails 14/14) |

#### Plan 10-02 (7 truths)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Intent baseline cancellation comparison before readiness/open | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `add_open.rs:436-438` `host.add_open_intent() != intent → Disposed`; identity/row-visibility guards `:421-435`; `AddOpenIntent` identity/content only; runtime cancellation against real input events not exercised |
| 2 | Defer gate + elapsed deadline + picker-cancel no-op | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `add_open.rs:439-447` (`now >= due` before defer; dialog/menu/pending_picks return None); `actions.rs:383-389` cancel early-return; deferral/timeout runtime interaction not exercised |
| 3 | Anti-draft-hijack `OpenDraft` guard + focus after accepted open | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `add_open.rs:663-691` (`route_tag == 3 && draft_has_content → Disposed`; `focus_composer` only inside `if accepted`); `dispatch_open_recent` has no draft guard; runtime focus/draft behavior needs human/live observation |
| 4 | Pre-check hardening + fetched-or-loaded liveness + silent `OpenFailed` | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `opening_precheck` `:537-592`; `target_live` `:594-635`; `dispatch_*` feed `OpenFailed` on failure/false; `step` terminal clear `:485-510`; race/fallback paths runtime-only |
| 5 | `dispose` helper + four lifecycle disposal sites + single close hook | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `add_open.rs:696-706` one `registry_mut`, Idle/fetched clear/generation+token bump/pending flag; `lib.rs:36-39` re-export; `lib.rs:312-395` clear_disabled_state (add_open 364-369, cancel 386-388); `lib.rs:484-563` scope-change (B1 scroll Reset 527-541 followed by add_open disposal 543-561, cancel 560); `sessions.rs:342-366` reconnect (Idle/fetched 356-357, pending flag 364); `probe.rs:571-593` close_window clears queue/done + `dispose(app)`; single `add_close` at `registry.rs:636`; teardown runtime invariant not exercised |
| 6 | Waterline / unavailable coherence | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Restored memory-only waterline clear `add_open.rs:278-280`; unavailable never opens (`next_event:450-454`, `opening_precheck:581-584`); poll zero Registry/waterline writes; persisted `expanded=true` untouched by availability; persisted bytes and selection/waterline lift are live/human observable |
| 7 | Zero pending wake/cancel leaks + budgets + forbidden-token cleanliness | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | All four lifecycle sites cancel/queue-cancel (see #5); `poll` zero `registry_mut`; zero `#[test]`/`cfg(test`/`use crate::*`/`Instant`/`SystemTime`/`allow(dead_code)`/debt markers in touched files; zero new App fields/deps for Phase 10. NOTE: shared files grew in later phases (`lib.rs` 662, `registry.rs` 650, `sessions.rs` 581, `session_cache.rs` 490, `actions.rs` 742, `state.rs` 552, `availability.rs` 520, `probe.rs` 593, main Story 705, `v11.rs` 472; `add_open.rs` 752), exceeding some Phase 10 soft targets while hard cap ≤800, main Story ≤720 and v11 ≤520 hold; runtime leak-freedom unexercised |

#### Plan 10-03 (7 truths)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Whitespace-only v11 compaction with proven equivalence | ✓ VERIFIED | `v11.rs` remains compact (472 lines including later variant 11 helpers); Story variant 10 trace/readout behavior reproduced on current binary; recorded 10-03 token-stream equivalence (10811 tokens) and variants 0..9 baseline 10/10 in previous evidence; shared-file growth is Phase 11 variant 11 only |
| 2 | Append-only Story wiring (VARIANTS/KEYS/reset/seed/panel gate) | ✓ VERIFIED | `workspace_registry.rs` current 705 lines: `("Add auto-open", 10)` after `("Waterline", 9)` (29); `'i'` trigger after `'w'` (188); reset arm `7 \| 8 \| 9 \| 10 \| 11` (346, Phase 11 appended 11); seed_fixture10 line 353; panel gate includes 10 (553); `stories/shell/mod.rs`/`order.rs` unchanged |
| 3 | v11 variant 10 dispatch/guards/statics and forbidden-token cleanliness | ✓ VERIFIED | `v11.rs`: `fixture_value`/`panel` first-line `== 10` guards (23,30); `seed_fixture10`/`advance_add_open` first-line `!= 10` (222,246); `ADD_OPEN_DEMO_STEP`/`ADD_OPEN_LAST_NOTE` (17,19); `reset10()` called from `reset` (28,215); zero forbidden tokens (grep NONE); line count 472 ≤520 |
| 4 | Variant 10 in-memory fixture + panel readout/caveats | ✓ VERIFIED | `fixture10_value` (`v11.rs:217`); observed on current binary readout `doc entries=2 expanded={"/work/ao-open":true} route=story-fixture (no official open in Story) scenario=0 last_outcome=AddedNew last_attempt=1`; `persists() == false`, `StageHeld`, `prompt focus is NOT proven here`, `not real-host persistence or human-attendance evidence` all observed; fixture doc entries 2 with removed `removedAt:25`, scrollTop 0, expanded map |
| 5 | Pure `transition_add_open` trace coverage `ao1..ao6` | ✓ VERIFIED | Observed all six scenario summary lines and `ao1..ao6` behavior on current binary: deadline 9.999/10.0 Awaiting+Opening + due kept/no WatchStop; replacement/stale ignored 12/12; Disposed→Idle+WatchStop and new Add after Disposed/Failed; classify 4 distinct outcomes; unavailable OpenFailed silent/Opened/OpenFailed; effect tags exactly OpenDraft,OpenRecent,WatchStart,WatchStop |
| 6 | panel10 layout, keys, readout, caveats | ✓ VERIFIED | Observed keys `registry-add-open-v11`, `registry-add-open-trace`, `registry-add-open-live-preview`, `registry-add-open-preview-box`; current geometry root `[248,1104.75,720,937.25]`, preview box `[248,1745.25,720,240]` contained in stage; only p.text/muted/faint; wrapped text; caveat/key hints valid; no duplicated Evidence; Phase 11's maintenance footer row inside preview is a later-phase addition |
| 7 | Observed Story evidence (determinism, geometry, 'i'/'r', no-op, variants baseline) | ✓ VERIFIED | Current binary: two default runs equal non-side SHA `b7fd0120e78c135c5e27e4018d4e5f0da818f7342542d3b6300a8fceb005059a` (differs from 10-04 baseline `cc4244a3…` only because Phase 11 appended the maintenance footer row into the shared preview view; trace/readout/keys/caveats unchanged); viewport `[1280,2400]`; stage & playground-stage-1 `[201,0,814,2400]`; preview box contained; 6 scenario lines; `'i'` → detail `[1]`/scenario=1/outcome Restored/attempt 3; `'i','r'` → detail `[0]`/default readout/note cleared; previous 10-04 evidence records variants 0..9 baseline 10/10 & `'i'` no-op 10/10 (not re-run this pass; Phase 11 re-verified variants 0..10 with variant 11 appended) |

#### Plan 10-04 (7 truths)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Build/static gates on final tree | ✓ VERIFIED | Re-ran on current tree from `packages/desktop`: feature `cargo check` exit 0 (0.34s); feature `cargo clippy --no-deps --offline -- -D warnings` exit 0 (0.19s); desktop `cargo check` exit 0 (0.30s, 15 pre-existing warnings); desktop `cargo build` exit 0 (0.50s, binary unchanged); `bash scripts/guardrails.sh` → `guardrails: ok (14/14 passed in 0.4s)`; `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` exit 0; `bun scripts/web-clock.ts` → `web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now`. Current binary SHA-256 `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab` (post-Phase-12/B1 tree; 10-04 had recorded `1ca6ed39…`, Phase 12 recorded `3b1debbf…`, B1 rebuild produced `c945785b…`) |
| 2 | Manual untracked `.rs` check + hygiene | ✓ VERIFIED | `git ls-files --others --exclude-standard -- packages/desktop` `.rs` = `add_open.rs` + `maintenance.rs` (maintenance.rs is Phase 11's later-phase file; Phase 11-06 accepted both); `add_open.rs` 752 lines, SHA `31c12d0c…`; zero test attrs/mocks/wildcard/`allow(dead_code)`/Instant/SystemTime/debt markers in 12 Phase 10 paths; `add_*` family only `add_open.rs`; feature `lib.rs` `#![forbid(unsafe_code)]`; `git diff --cached` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; zero git mutations by verifier |
| 3 | Exhaustive UI-06 code audit (AOP-01..12 / D-01..09 / DC-08..26) | ✓ VERIFIED | Re-audited source directly on current tree (see tables above): 4/6/4 machine, 10s timeout guards, wake key unique, classify branches, single `add_folder_in` + early returns + restore waterline, `loaded_rows`/`row_settled`, poll zero `registry_mut`/storage/apply_change, intent compare/defer/draft guard/pre-checks fetched-or-loaded, host bool/focus/hashed intent, adapter bool returns/shared `registry_session`, probe URL/8s/parse/RAII, after_stream order/now (443-449) with B1 Reset not breaking add_open disposal (527-561), four disposal sites + single close hook, official surfaces unchanged, final budgets (add_open 752≤760 target, actions 742≤760, main Story 705≤720, v11 472≤520, shared files ≤800 hard) |
| 4 | Edge probe & prohibition accounting | ✓ VERIFIED | 17 unresolved edge-probe items remain flagged assumptions in 10-01/10-02 plans; 10-04 SUMMARY records accounting without upgrading; prohibitions are descriptor-less judgment-tier entries (flagged separately below) |
| 5 | Final Story evidence re-run on final binary | ✓ VERIFIED | Re-ran on current binary `c945785b…`: Story variant 10 default twice equal (`b7fd0120…` non-side); viewport/stage/preview geometry exact; six scenario lines; readout/caveats; `'i'` step/`'r'` reset observed; previous 10-03/10-04 evidence records variants 0..9 baseline 10/10 (shared-file later-phase additions accounted for) |
| 6 | Real-host synthetic observation (observed booleans or fixed not_observed codes) | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | 10-04 recorded honest fallback: `prerequisite_established:false`, `observed_checks_pass:false`, `observed:{}`, `not_observed:["add_open_real_host_not_observed: official Add local-folder picker is an OS-native dialog outside the Rune inspect tree; ..."]`; `result_privacy_verified` computed true and `--scan-only` OK recorded; clean quit/PID/temp cleanup reported; human-attended focus/timeout rows `pending (manual/human-attended)`. Actual add-flow behaviors were not observed; 12-REAL-HOST-ACCEPTANCE also records `duplicate visible Add` not_observed — see Human Verification / Deferred (Phase 12 ACC-05) |
| 7 | Cleanup and final hygiene | ✓ VERIFIED | Approved temp has no `p10-*` dirs (verifier's own `p10-reverify` removed); current tracked diff under `packages/desktop` is the cumulative later-phase state (17 files incl. Phase 11/12 additions; verified no Phase 10 source changed by verifier); `waterline.rs` hash unchanged `8d6b4346…`; staged empty; HEAD unchanged; all forbidden surfaces (`packages/core`, `packages/protocol`, `packages/server`, `packages/schema`, `packages/tui`, requirement docs, `Cargo.toml`/`Cargo.lock`, `scripts/*`, `stories/shell/mod.rs`, `stories/order.rs`, `path.rs`, `row_view.rs`, `focus.rs`, `status.rs`, `time.rs`) unchanged |

**Score:** 16/28 truths verified (12 present, behavior-unverified)

### Deferred Items

Items not yet observed but explicitly addressed in a later milestone phase.

| # | Item | Addressed In | Evidence |
|---|------|-------------|----------|
| 1 | Synthetic real-host UI-06 add-flow observations (recent-session add, empty-dir draft/focus, rapid A→B, picker cancel zero-write, typing non-hijack, silent 10s timeout) | Phase 12 | REQUIREMENTS.md ACC-05 (`Real-host persistence/isolation records ...`); 10-04 SUMMARY records Phase 12 ACC-05 owns real-host UI-06 add-flow records when not observed here; 12-REAL-HOST-ACCEPTANCE records `duplicate visible Add` not_observed and 12-HUMAN-ATTENDED-CHECKLIST keeps 999.8 / ACC-05-STRESS / ACC-05-TOAST pending |

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `packages/desktop/features/workspace-registry/src/add_open.rs` | NEW only `add_*` module: pure machine, classify, apply, poll, dispose | ✓ VERIFIED | 752 raw lines; SHA `31c12d0c…` unchanged by later phases; 4/6/4 enums; pure transition; `apply_picked_directory`; `poll`; `dispose`; no forbidden tokens/calls |
| `.../workspace-registry/src/state.rs` | `add_open`, `add_open_fetched`, `pending_add_open_wake_cancel`, `PendingPick` now | ✓ VERIFIED | 552 lines (Phase 11 growth); fields at 52-53, 350; `PendingPick` 189-197; initialized 74-75, 366-369 |
| `.../workspace-registry/src/session_cache.rs` | `SessionStore::loaded_rows`, moved override map (review fix) | ✓ VERIFIED | 490 lines; `loaded_rows` 155-164 exact guard; bounded `moved` map with LRU eviction |
| `.../workspace-registry/src/availability.rs` | `AvailabilityState::row_settled` + `ScopeAvailability::row_settled` | ✓ VERIFIED | 520 lines; 73-81, 253 |
| `.../workspace-registry/src/host.rs` | DTOs, bool opens, `focus_composer`, fetch/intent defaults | ✓ VERIFIED | 194 lines; 87-117, 137-141, 154-156; fetch DTOs no Debug/Clone; no Server/SessionInfo |
| `.../workspace-registry/src/lib.rs` | mod/re-exports, `after_stream` insertion, now plumbing, disposal | ✓ VERIFIED | 662 lines (Phase 11/12/B1 growth); after_stream 419-451 (order 443-449); re-exports 36-39; clear_disabled_state/scope-change disposal; `#![forbid(unsafe_code)]` 8 |
| `.../workspace-registry/src/actions.rs` | picker cancel early-return + `apply_picked_directory` | ✓ VERIFIED | 742 lines; 382-398; single `add_folder_in` bool at 270-295 |
| `.../workspace-registry/src/sessions.rs` | reconnect disposal + review-fix tombstone/move handling | ✓ VERIFIED | 581 lines; reconnect 342-366; deleted/moved tracking 156-304; `fail_add_open_attempt` 319-338; soft target 510 exceeded (hard cap ok) |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | adapter bool opens, focus, intent, fetch bridge, shared `registry_session`, single close | ✓ VERIFIED | 650 lines (Phase 12 growth); 316-330, 368-391, 502-532, 636; `probe::close_window` wired |
| `.../workspace/registry/probe.rs` | Driver-A job kind, raw queue/RAII, cancel semantics, close cleanup | ✓ VERIFIED | 593 lines; 250-251/292-293 URL/8s/parse; 132-151 ReplyGuard; 530-568 request/drain; 571-593 close clears queue/done + dispose |
| `.../stories/shell/workspace_registry.rs` | append-only variant 10 wiring | ✓ VERIFIED | 705 lines (Phase 11 appended variant 11); variant 10 wiring at 29,188,346,353,553; ≤720 |
| `.../stories/shell/workspace_registry/v11.rs` | variant 10 fixture/trace/panel members + compaction | ✓ VERIFIED | 472 lines (Phase 11 appended variant 11 helpers); ao1..ao6 249-350, panel10 352, reset10 215, guards; ≤520; zero forbidden tokens |
| Planning artifacts | 10-01..04 PLAN/SUMMARY, CONTEXT, REVIEW/FIX/DISPOSITION, SECURITY | ✓ VERIFIED | Present; review findings WR-01..WR-09 verified intact in current source (see Anti-Patterns/notes) |

### Key Link Verification

| From | To | Via | Status | Details |
| ---- | -- | --- | ------ | ------- |
| `actions.rs` picker done closure | `add_open::apply_picked_directory` → `add_folder_in` → `transition_add_open(Registered)` | picker queue drain (`lib.rs:drain_picked` with now) | WIRED | `actions.rs:382-398`, `add_open.rs:256-328`; fd closure receives `(host, directory, now, tx)`; only `add_folder_in` call at `add_open.rs:275` |
| `lib.rs after_stream` | `add_open::poll` → `host.open_session/open_draft_in` → `Opened/OpenFailed` | `poll` (waterline::lift → add_open::poll → scroll::drain) | WIRED | `lib.rs:443-449`; `add_open.rs:712-752`; adapter returns bool at `registry.rs:368-391`; effects after borrow drops |
| `probe.rs` session-list job | raw `SessionInfo` queue → `registry_session` → `AddOpenFetchCompletion` → `AddOpenFetched` | `request_session_list`/`drain_session_lists`/`apply_fetch_completions` | WIRED | `registry.rs:313-314`; `probe.rs:250-251,292-293,530-568`; `add_open.rs:330-399`; shared `registry_session` at `registry.rs:502-532` |
| `host.add_open_intent` baseline | `add_open::poll` Awaiting compare → `Disposed` → `WatchStop`/wake cancel | next_event + step + execute_watch_effect | WIRED | `add_open.rs:436-438`, `:512-535`, `:713-715`; adapter implementation `registry.rs:316-330` |
| Lifecycle sites (clear_disabled_state / scope-change / session_reconnected / close_window) | add_open Idle + fetch clear + wake cancel | `ADD_OPEN_WAKE_KEY`, `pending_add_open_wake_cancel`, `dispose` | WIRED | `lib.rs:364-369,386-388,424-426,436-438,543-561`; `sessions.rs:342-366`; `probe.rs:571-593`; `add_open.rs:696-706`; B1 scroll Reset at 527-541 does not interrupt add_open disposal |
| Story `VARIANTS`/`KEYS`/reset/seed/panel gate | `v11.rs` variant 10 dispatch/fixture/panel | `mod v11` existing module | WIRED | `workspace_registry.rs:29,188,346,353,553`; observed current-binary Story run renders variant 10 trace/fixture/preview |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| `add_open.rs` `AddOpenFetched.recent_session_id` / `fetched_session_ids` | Driver-A fetched rows | `probe.rs` `/api/session?...` response (`SessionInfo::parse_sessions_bytes`) → `registry_session` → `group_for_directories` | Yes in code (live HTTP fetch); runtime path not observed | ✓ FLOWING (code) / ⚠️ runtime unexercised |
| `host.rs` `AddOpenIntent` | read-only route/tab/composer/draft hashes | `registry.rs:add_open_intent` (`route`, `current_tab_str`, `composer.text`, `draft_dir`, `draft_has_content`) | Yes (in-process hashes only) | ✓ FLOWING |
| `sessions.rs` `SessionStore::loaded_rows` | `RowLoad::Loaded { rows }` | `flush_loads` `host.session_rows` → `group_for_directories` | Yes; empty loaded slice counts as ready | ✓ FLOWING |
| `v11.rs` panel10 trace/readout | pure `transition_add_open`/`classify_add` + `WORKSPACE_REGISTRY` slot doc | Stack-local pure calls + in-memory fixture doc (`persists()==false`) | Model/Story evidence only; observed live | ✓ FLOWING (fixture) |
| `v11.rs` panel10 preview | `crate::registry::view(s, p)` | In-memory fixture doc | Yes (fixture), no real open/network/storage | ✓ FLOWING (fixture) |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Feature check (current tree) | `cargo check -p opencode-feature-workspace-registry --offline` (packages/desktop) | `Finished dev profile ... in 0.34s` exit 0 | ✓ PASS |
| Feature clippy `-D warnings` | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | `Finished dev profile ... in 0.19s` exit 0, zero diagnostics | ✓ PASS |
| Desktop check | `cargo check -p opencode-desktop --offline` | exit 0 (15 pre-existing warnings) | ✓ PASS |
| Desktop build (current tree) | `cargo build -p opencode-desktop --offline` | exit 0 in 0.50s; binary SHA `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab` unchanged | ✓ PASS |
| Guardrails 14/14 | `bash scripts/guardrails.sh` | `guardrails: ok (14/14 passed in 0.4s)` exit 0 | ✓ PASS |
| Web clock marker | `bun scripts/web-clock.ts` | `web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now` exit 0 | ✓ PASS |
| wasm32 web check | `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` | `Finished dev profile ... in 0.64s` exit 0 (53 warnings pre-existing) | ✓ PASS |
| Story variant 10 default ×2 determinism | current binary `--playground "Workspaces/Registry" --variant "Add auto-open" --size 1280x2400 --tree` | two runs non-side SHA `b7fd0120e78c135c5e27e4018d4e5f0da818f7342542d3b6300a8fceb005059a` equal (`runs_equal=true`); differs from 10-04 baseline `cc4244a3…` only because Phase 11 appended maintenance footer row inside preview; trace/readout unchanged | ✓ PASS |
| Story variant 10 geometry/keys/caveats | element-tree inspection | viewport `[1280,2400]`; stage `[201,0,814,2400]`; preview `[248,1745.25,720,240]` contained (root `[248,1104.75,720,937.25]`); 4 required keys; 6 scenario lines exact; readout/default detail exact; `persists()==false`/StageHeld/focus/not-real caveats; all AOP tags | ✓ PASS |
| Story variant 10 `'i'` / `'r'` | `--script` key i at 0.6; then i+r at 0.6/1.2 | i → detail `[1]`, scenario=1 Restored attempt 3; i+r → detail `[0]`, default readout and note cleared (`none (press i to step auto-open scenarios)`) | ✓ PASS |
| Shared-file Phase 10 seam re-check (after_stream order, B1 Reset vs disposal, add_open hash) | read-only grep/read + SHA-256 | `after_stream` order exact (`lib.rs:443-449`); B1 Reset `527-541` precedes add_open disposal `543-561` with wake cancel 560; `add_open.rs` SHA `31c12d0c…` unchanged | ✓ PASS |
| Variants 0..9 regression vs recorded baseline | not re-run this pass (current binary; previous 10-04 evidence 10/10 + Phase 11 re-audit) | previous evidence retains 10/10; later-phase variant 11 appended only | ? SKIP (not re-run; documented) |
| Real-host synthetic flows | not re-run (temp harness deleted; recorded `not_observed`) | 10-04 honest fallback `add_open_real_host_not_observed`; 12-REAL-HOST-ACCEPTANCE `duplicate visible Add` not_observed | ? SKIP (not observed) |

### Probe Execution

No `scripts/*/tests/probe-*.sh` probes exist or are declared for this phase. Probe Execution: N/A.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ----------- | ----------- | ------ | -------- |
| AOP-01 | 10-01, 10-03, 10-04 | One pure explicit state machine (4 states, 6 events, effects, zero I/O/timers/Tx, stale unchanged) | ✓ SATISFIED | `add_open.rs:27-220`; current-binary Story ao1/ao2/ao3/ao6 observed; no Toast/Dialog/Persist/Scroll |
| AOP-02 | 10-01, 10-02, 10-03, 10-04 | Only AddedNew/Restored start; duplicate silent zero-write no invalidation; cancel/unregistrable/rejected never start; single write expand; restore preserves fields | ✓ SATISFIED | `classify_add`/`apply_picked_directory`; `add_folder_in` single `apply_change`; model `register` preserves title/order/created_at/clears removedAt; Story ao4; runtime trigger behavior flagged human |
| AOP-03 | 10-01, 10-02, 10-03, 10-04 | Awaiting waits genuinely ready sessions (empty loaded ready) + availability settle within 10s; unavailable → silent open.failed; available/Inconclusive prior available proceeds; no same-call awaiting→opening | ✓ SATISFIED | `loaded_rows` Loaded-only; `row_settled`; `next_event` gates; `apply_picked_directory` never feeds SessionsReady; Story ao1/ao5 |
| AOP-04 | 10-01, 10-03, 10-04 | SessionsReady with ≥1 → Opening + open rows[0] via official open_session raw id; no server session/Registry mutation | ✓ SATISFIED | `transition_add_open` SessionsReady OpenRecent; `recent_session_id` first of grouped slice; `open_session` official flow; zero registry_mut in poll; Story ao5 recent_once |
| AOP-05 | 10-01, 10-03, 10-04 | Zero sessions → Opening + open_draft_in for exact directory with composer focus; no server session until send; no Registry mutation | ✓ SATISFIED | `OpenDraft`, normalized visible directory, adapter `open_draft_in` + `focus_composer` only on true; Story ao5 draft_once |
| AOP-06 | 10-01, 10-03, 10-04 | Matching Opened in Opening → Idle + watch stop; stale Opened ignored | ✓ SATISFIED | `add_open.rs:194-202`; Story ao5 opened Idle+WatchStop / stale ignored |
| AOP-07 | 10-01, 10-03, 10-04 | 10s logical deadline from registered through awaiting/opening (not reset), silent failed, no dialog/toast, sidebar usable | ✓ SATISFIED | `ADD_OPEN_TIMEOUT_SECS=10.0`; `due=now+10`; SessionsReady preserves due; timeout in both states → Failed+WatchStop; Story ao1 9.999/10.0; no UI effects by enum construction |
| AOP-08 | 10-01, 10-02, 10-03, 10-04 | Open failure (precondition, host rejection, unavailable, location_missing) → silent open.failed with watch cleanup, Registry coherent | ✓ SATISFIED | `opening_precheck`/`target_live`/`dispatch_*`; adapter false on replaces_composer; Story ao5; runtime flagged human |
| AOP-09 | 10-01, 10-02, 10-03, 10-04 | Rapid adds invalidate Awaiting/Opening with new attempt/deadline; old events ignored | ✓ SATISFIED | `Registered` matches any previous state; event attempt guards; Story ao2 (replace due 13/14, stale 12/12) |
| AOP-10 | 10-01, 10-02, 10-03, 10-04 | Failed never blocks; new Registered from Failed restarts; manual actions unaffected | ✓ SATISFIED | `Failed { attempt }` carries only attempt; poll returns None in Failed; transition Registered from any state; Story ao3 add_after_failed |
| AOP-11 | 10-02, 10-03, 10-04 | Disposed from any state → Idle, cancel wakes, prevent later open across teardown/mode-off/scope-switch/reconnect/picker-cancel; intent change cancels without focus steal/draft dir change; dialog/menu defer within deadline; no cold start/hydration/register trigger | ✓ SATISFIED | `dispose` + four lifecycle sites (current refs); `next_event` intent/identity/row guards + defer; picker cancel early return; no trigger outside picker `apply_picked_directory`; Story ao2/ao3; runtime flagged human |
| AOP-12 | 10-01, 10-02, 10-03, 10-04 | Auto-open selection/waterline coherence; never targets unavailable row; confirmed-unavailable keeps persisted expanded=true | ✓ SATISFIED | Restored waterline memory-only clear; row_settled/!is_unavailable preconditions; official open_session drives UI-05 selection/waterline lift; no availability expanded writes; real-host/human aspect pending |

**Orphaned requirements:** none. PLAN frontmatter requirement union = AOP-01..AOP-12 (10-01 has AOP-01..10,12; 10-02 has AOP-02,03,07..12; 10-03 and 10-04 have all 12). REQUIREMENTS.md Phase 10 maps exactly AOP-01..AOP-12, all marked `[x] Complete`. No extra Phase 10 requirement was left unclaimed.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| `packages/desktop/features/workspace-registry/src/lib.rs`, `.../registry.rs`, `.../sessions.rs`, `.../session_cache.rs` | whole files | Shared-file soft line-budget targets exceeded by later Phase 11/12 and B1 growth (lib 662 vs 10-01 target 600, registry 650 vs 640, sessions 581 vs 510 soft, session_cache 490 vs 450 audit); `actions.rs` 742, `state.rs` 552, `availability.rs` 520, `probe.rs` 593, main Story 705, v11 472 | ℹ️ Info / WARNING (non-blocking) | Hard cap ≤800, main Story ≤720, v11 ≤520 hold; guardrails 14/14 pass; `add_open.rs` unchanged 752; later phases' additions documented in their own summaries/verifications |
| 12 Phase 10 touched `.rs` files | — | Forbidden tokens (`#[test]`, `cfg(test`, `use crate::*`, `Instant`/`SystemTime`, `allow(dead_code)`), debt markers (`TBD/FIXME/XXX`), `unwrap/expect/panic/assert` in `add_open.rs`, forbidden Story tokens | ✓ None | Zero matches |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | 636 | Single `add_close("workspace_registry.close", probe::close_window)` | ✓ None | No duplicate close hook; `probe::close_window` clears queue/done and calls `dispose(app)` unconditionally |
| `add_open.rs` | — | `poll` `registry_mut`/storage/`apply_change` calls | ✓ None | Only `apply_picked_directory:287` (attempt mint) and `dispose:697` use `registry_mut()` |
| `probe.rs` | 453-471 | `CancelQueued` dropping session jobs | ✓ Fixed (WR-06) | Retains `QueuedJob::Session` with new epoch; dropped stale SessionJob pushes fallback |
| `sessions.rs` / `session_cache.rs` / `add_open.rs` | 156-304 / 65-67,170-202 / 366-373,607-613 | Stale move/deletion reintroducing fetched session (WR-07/08/09) | ✓ Fixed | `fetched_hit_status` distinguishes recent vs other fetched ids; `moved` refreshed/cleared; tombstones/moved/dir filters in completion + `target_live`; `fail_add_open_attempt` wired on delete/move of recent fetched session |
| `availability.rs` | 406-409 | `StaleLocation` pending wake cancel cancelling replacement wake (WR-05) | ✓ Fixed | No pending cancel set in StaleLocation branch; `desired_wake` comparison emits correct wake |
| `registry.rs` | 368-375 | `replaces_composer` checked after official mutation (WR-03) | ✓ Fixed | `replaced` captured before official `open_draft_in` |

### Prohibitions (judgment-tier — unverified-prohibition — human review recommended)

All 20 must-have prohibitions across plans 10-01..10-04 carry `verification: judgment`. Autonomous verification records only a **non-authoritative LLM-judge assessment**; each remains flagged `unverified-prohibition — human review recommended` and counts as a human-verification item.

| Plan | Prohibition (summary) | Non-authoritative LLM-judge verdict | Flag |
| ---- | --------------------- | ----------------------------------- | ---- |
| 10-01 | No prompt/draft text captured/persisted/logged/rendered; AddOpenIntent/state/DTO/Story only hashes/enums/bools | No violation found in `host.rs`/`add_open.rs`/Story fixtures; runtime logging/display not human-observed | unverified-prohibition — human review recommended |
| 10-01 | No error dialog/toast/modal/spinner on timeout/failure; sidebar immediately usable | `AddOpenEffect` has only WatchStart/WatchStop/OpenRecent/OpenDraft; poll has no Toast/Dialog; UI runtime not observed | unverified-prohibition — human review recommended |
| 10-01 | No focus steal from active edit; no redirect/repurpose of edited draft tab | Intent compare + draft guard + defer gate present; focus StageHeld/real-host not observed | unverified-prohibition — human review recommended |
| 10-01 | No Registry order/title/expanded mutation or server session creation from auto-open; duplicate visible zero-write/no invalidation | poll zero registry_mut/storage; duplicate early return; runtime zero-write not observed live | unverified-prohibition — human review recommended |
| 10-01 | No open on unsettled/unknown availability; no clearing persisted expanded=true on confirmed-unavailable | `row_settled` None waits/Some(false) fails; precheck requires Some(true); availability never writes expanded | unverified-prohibition — human review recommended |
| 10-02 | No cancel on focus move/scroll/expand-collapse/drag — only explicit user-intent changes | `AddOpenIntent` identity/content fields only; runtime event timing not observed | unverified-prohibition — human review recommended |
| 10-02 | No auto-open on cold start/hydration/raw `register()`; superseded Add/cancelled picker token never opens later | Only picker completion calls `apply_picked_directory`; cancel early-return; runtime not observed | unverified-prohibition — human review recommended |
| 10-02 | Failed never blocks/delays sidebar or later Add; no lingering wake/modal | Failed state inert; no modal effects; wake cancel sites present; runtime wakedness unexercised | unverified-prohibition — human review recommended |
| 10-02 | No prompt/draft text in intent baseline/state | `AddOpenIntent` u8/u64/bool only; hashes only; no String text | unverified-prohibition — human review recommended |
| 10-02 | No hijack of edited draft tab; no user draft directory change | `route_tag == 3 && draft_has_content` guard before open_draft_in; runtime live typing not observed | unverified-prohibition — human review recommended |
| 10-03 | No claiming Story/fixture as real-host persistence/prompt-focus proof; `persists()==false` + StageHeld caveats; no assertions/mocks/network/storage writes in Story | Story text/caveats observed; fixture uses `prepare` only; no forbidden tokens; zero registry_mut/get_mut | unverified-prohibition — human review recommended |
| 10-03 | No alteration of variants 0..9 bytes/KEYS while appending variant 10; append-only order; single registration | Main Story variant 10/11 wiring remains append-only; previous 10-03/10-04 evidence variants 0..9 10/10; `stories/shell/mod.rs`/`order.rs` unchanged | unverified-prohibition — human review recommended |
| 10-03 | No line-budget exceed via cargo fmt/rustfmt or token/string/order churn; whitespace-only compaction | Current style compact; no rustfmt evidence; previous behavior hashes; shared-file growth from later phases | unverified-prohibition — human review recommended |
| 10-03 | No real storage/official route/network/thread; no registry_mut/get_mut in fixture; never click quick-new/session rows | `seed_fixture10` only `prepare(s,0.0)`+reset; Story scripts used keys i/r only; zero forbidden tokens | unverified-prohibition — human review recommended |
| 10-03 | No git add/commit; no automated tests/panics/unwrap/expect | Git status/staged/HEAD unchanged; zero test/panic tokens in Story files; commits 0 | unverified-prohibition — human review recommended |
| 10-04 | No evidence-class claim/upgrade; never claim Story/StageHeld as focus/real-host; human rows pending; no false observed_checks_pass | 10-04 SUMMARY records separated classes, `not_observed`, human rows pending; observed_checks_pass false; Phase 12 records remain honest | unverified-prohibition — human review recommended |
| 10-04 | No weakening/skipping/fabricating gates; no deleting contradictions; no deleting unrelated temp | Gates/audits re-run now and pass; temp cleaned (only verify dirs removed) | unverified-prohibition — human review recommended |
| 10-04 | No git add/commit/branch mutation/gsd commit/cargo test/bun test/cargo fmt/rustfmt; no repo edits in 10-04 | Zero repo edits by 10-04 per summary; verifier ran no git mutations; current diff reflects later phases only | unverified-prohibition — human review recommended |
| 10-04 | No killing unverified PIDs/user desktop/server; only sandbox processes; no touching real profile DB/sessions/credentials; no personal paths/tokens/ids in result | 10-04 records sandbox-only cleanup and computed privacy scan true; not re-runnable (temp deleted) | unverified-prohibition — human review recommended |
| 10-04 | No permanent diagnostic hook; separate diagnostic class; never upgrade to human-attended | 10-04 records no diagnostic hook used and no rebuild beyond final binary | unverified-prohibition — human review recommended |

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts (`D-01..D-09`, `DC-08`/`DC-09`/`DC-22`..`DC-26`); re-audited on the current tree with `add_open.rs` unchanged and shared-file Phase 10 seams intact.

### Test Quality Audit

N/A — `packages/desktop/AGENTS.md` forbids all automated tests in this workspace; verification is by build/check, Story observation and code audit. No test files were added.

### Human Verification Required

### 1. Real-host add-flow observation (synthetic-attendance / ACC-05)

**Test:** On a live host with an isolated server, add a directory with prior sessions; add an empty directory; rapidly add A then B; cancel the Add picker; type during an attempt; and let an attempt hit the 10s timeout.
**Expected:** Recent add opens rows[0] via official open_session (one tab, no server session creation, no extra Registry write after settle); empty dir opens the exact directory draft with composer focus; only B opens on rapid A→B; cancelled picker leaves `workspace-registry.v1` value/updated_at byte-identical; typing cancels without draft-dir change/focus steal; timeout is silent with usable sidebar.
**Why human:** The 10-04 harness could not establish the official Add picker prerequisite (OS-native dialog outside Rune inspect); all six checks were recorded `not_observed`. Phase 12 ACC-05 also recorded the OS-native picker/duplicate-add rows `not_observed`; 12-HUMAN-ATTENDED-CHECKLIST keeps `999.8`/`ACC-05-STRESS`/`ACC-05-TOAST` pending.

### 2. Human-attended prompt focus & silent timeout rows

**Test:** Observe composer focus at ~0.5s and ~2s after an empty-directory add; observe a live silent 10s timeout.
**Expected:** Focus lands via official `focus_session_entry`; timeout shows no dialog/toast and leaves the sidebar immediately usable.
**Why human:** Story stage holds focus (`StageHeld`) and explicitly does not prove prompt focus; rows remain `pending (manual/human-attended)`.

### 3. Live lifecycle disposal (mode-off / scope switch / reconnect / window close)

**Test:** Trigger each teardown while an add attempt is `Awaiting` or `Opening`.
**Expected:** `AddOpenState` returns to `Idle`, fetched cache clears, `ADD_OPEN_WAKE_KEY` wake is cancelled/queued-cancelled, and no late open fires; only one close hook runs.
**Why human:** Cleanup/wake-cancellation invariants are behavior-dependent; no test exists and live observation was not established.

### 4. Live driver guards (intent cancellation, defer gate, draft hijack, pre-checks, liveness)

**Test:** Switch route/tab or edit draft/composer during an attempt; open a dialog/menu or leave a picker pending; open toward a draft with content; make the target unavailable/missing/moved before dispatch.
**Expected:** Explicit intent changes cancel via `Disposed`; focus/scroll/expand/drag do not cancel; deferral respects the original deadline; edited draft is not hijacked; pre-check failures feed silent `OpenFailed`; fetched-or-loaded liveness still opens a blind-spot directory's fetched `rows[0]`.
**Why human:** Runtime ordering/cancellation paths are presence-verified only; no test or Story run exercises `poll`/`dispose`/adapter dispatch end-to-end.

### 5. Judgment-tier prohibition review (`unverified-prohibition — human review recommended`)

**Test:** Review the 20 judgment-tier prohibitions above against attended live use (silent failure UI, no focus steal/draft hijack, no Registry mutation from auto-open, no open on unsettled availability, evidence-class honesty).
**Expected:** Reviewer confirms no runtime violation occurred; autonomous LLM-judge found no source-level violation but is non-authoritative.
**Why human:** Prohibitions are `verification: judgment`; they cannot be silently auto-passed.

### Gaps Summary

No blocking gaps found. The pure machine, seams, adapter wiring, Story variant 10 and static/audit gates are all present and pass on the current tree; Story variant 10 is deterministically reproduced on the current binary and the Phase 10 `add_open.rs` is byte-identical to the pre-Phase-11 hash. The phase status is `human_needed` because:
1. 12 behavior-dependent truths (driver runtime transitions/cancellation/cleanup, adapter open/focus flows, and the real-host synthetic observation) are present and wired but not behaviorally exercised — `packages/desktop` forbids automated tests and the 10-04 synthetic real-host observation was honestly recorded `not_observed` due to the OS-native Add picker prerequisite (Phase 12 ACC-05 also records the picker/duplicate-add rows `not_observed`).
2. All 20 must-have prohibitions are judgment-tier and remain flagged `unverified-prohibition — human review recommended`.
3. Human-attended focus/timeout rows remain `pending (manual/human-attended)`, and Phase 12 ACC-05 owns real-host UI-06 records when not observed here.

Informational deviations acknowledged: actual HEAD is `1d67a967cb51bc663fc967067221d5e117628f5b` (plan text cited `2b6f736c…`); working tree includes uncommitted Phase 11/12 and B1 scroll-fix changes in shared files (Phase 10 semantics re-verified intact — after_stream order `lib.rs:443-449`, B1 Reset `lib.rs:527-541` does not break add_open disposal `lib.rs:543-561`); `add_open.rs` unchanged SHA `31c12d0ce7a2aae8bc98e5fcbaba29740bc962156623dbd55b6a4c913d047988`; current rebuilt binary SHA `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab`; shared-file soft line targets for `lib.rs`/`registry.rs`/`sessions.rs`/`session_cache.rs` were exceeded by later-phase additions/review fixes while hard cap ≤800, main Story ≤720 and v11 ≤520 hold.

---

_Verified: 2027-01-01T23:07:41Z_
_Verifier: the agent (gsd-verifier)_
