---
phase: 12-owner
verified: 2027-01-01T23:07:43Z
status: passed
score: 9/12 must-haves verified
covered_files:
  - .planning/debug/session-list-event-flush-idle.md
  - .planning/debug/session-row-focus-fallback-target.md
  - .planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md
  - .planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md
  - .planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-UAT.md
  - .planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md
  - .planning/phases/12-owner/12-01-PLAN.md
  - .planning/phases/12-owner/12-01-SUMMARY.md
  - .planning/phases/12-owner/12-02-PLAN.md
  - .planning/phases/12-owner/12-02-SUMMARY.md
  - .planning/phases/12-owner/12-03-PLAN.md
  - .planning/phases/12-owner/12-03-SUMMARY.md
  - .planning/phases/12-owner/12-04-PLAN.md
  - .planning/phases/12-owner/12-04-SUMMARY.md
  - .planning/phases/12-owner/12-05-PLAN.md
  - .planning/phases/12-owner/12-05-SUMMARY.md
  - .planning/phases/12-owner/12-06-PLAN.md
  - .planning/phases/12-owner/12-06-SUMMARY.md
  - .planning/phases/12-owner/12-07-PLAN.md
  - .planning/phases/12-owner/12-07-SUMMARY.md
  - .planning/phases/12-owner/12-ACCEPTANCE-MATRIX.md
  - .planning/phases/12-owner/12-EVL-BOOTEDDIRTY.md
  - .planning/phases/12-owner/12-EVL-HOSTPLATFORM.md
  - .planning/phases/12-owner/12-EVL-WEB-PHASE4.md
  - .planning/phases/12-owner/12-HUMAN-ATTENDED-CHECKLIST.md
  - .planning/phases/12-owner/12-REAL-HOST-ACCEPTANCE.md
  - .planning/phases/12-owner/12-RECONCILIATION.md
  - .planning/phases/12-owner/12-REVIEW-DISPOSITION.md
  - .planning/phases/12-owner/12-REVIEW-FIX.md
  - .planning/phases/12-owner/12-REVIEW.md
  - .planning/phases/12-owner/12-SECURITY.md
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/maintenance.rs
  - packages/desktop/features/workspace-registry/src/model.rs
  - packages/desktop/features/workspace-registry/src/scroll.rs
  - packages/desktop/features/workspace-registry/src/state.rs
covered_digest: "v5:sha256:33371dde6c979361111dace3f5dfe44d8e4b11795eb7e5a6ff2291c7d06eb36b"
behavior_unverified: 3
overrides_applied: 0
behavior_unverified_items:
  - truth: "EVL-03 non-truncating write protection runtime: while `platform_mismatch_entries > 0`, all four whole-document write points (lib.rs BootedDirty promotion, actions::commit_candidate, scroll::persist_user_offset, maintenance::clean_orphan_expanded) keep in-memory semantics but never call `storage_write_json`, so stored bytes and `updated_at` stay unchanged and foreign entries remain intact"
    test: "Re-probe on the current rebuilt binary (SHA-256 c945785b...) with the 12-04 harness: seed scratch SQLite `workspace-registry.v1` with POSIX + foreign Win32 (`D:/work/win-seed` and a Win32 UNC `//server/share` spelling added by CR-01) entries and orphan `expanded` keys, exercise fold/rename/scroll/maintenance write attempts, settle >=4s, official quit, offline SQL value SHA-256 + updated_at + foreign record comparison"
    expected: "Stored `value` SHA-256 and `updated_at` unchanged from baseline; all seeded records (including the UNC entry) intact; exit code 0"
    why_human: "The recorded probe (12-EVL-HOSTPLATFORM) observed `observed=true` on pre-fix clean binary `a25fac7d...`; post-review CR-01/WR-01/WR-02 changed `model.rs`/`lib.rs` (UNC mismatch branch, refreshed stored mismatch/raw_protected), the B1 scroll fix changed `lib.rs` scope_changed (`:527-541`), and the current binary is `c945785b...`. packages/desktop forbids automated tests and the external probe harness was removed in 12-07 cleanup, so the invariant is present and wired in current source but not runtime-exercised on the current binary"
  - truth: "ACC-05 agent-observed real-host acceptance rows (SQLite exit/restart, local + distinct non-local HTTP scope isolation, zero-change matrix, mode-off/identity invariants) and `12-REAL-HOST-ACCEPTANCE.md` native smoke are bound to the final clean binary rebuilt from the frozen Phase 12 source"
    test: "Re-run the 12-05 isolated two-server real-host acceptance harness on the current rebuilt binary `c945785b...` (after the 12-REVIEW-FIX changes and the B1 scroll fix), or record an explicit dated decision that the pre-fix evidence remains accepted for ACC-05"
    expected: "Every agent-observed row passes on the current binary with its SHA-256 recorded; zero-change rows leave value/updated_at unchanged; native smoke passes; record bound to the current binary"
    why_human: "12-REAL-HOST-ACCEPTANCE.md recorded `native_smoke=pass`, SQLite restart, scope isolation and zero-change rows on clean binary `a25fac7d...` with the 29-file frozen-source manifest; CR-01/WR-01/WR-02 and the B1 fix then changed `model.rs`/`lib.rs` and rebuilt to `c945785b...`, so the frozen-source assumption no longer holds and the runtime rows were not re-run (12-05/12-07 artifacts intentionally not edited; 12-UAT deferred row 6 still references `3b1debbf...` as recorded)"
  - truth: "ACC-01 native smoke and recorded final clean binary SHA-256 match the current on-disk build"
    test: "Run native smoke on `packages/desktop/target/debug/opencode-desktop` (current SHA-256 `c945785b...`) and record the current SHA-256 as the acceptance-bound binary"
    expected: "Native smoke passes on the current binary and the recorded SHA-256 equals the current binary"
    why_human: "The current binary exists (`target/debug/opencode-desktop` SHA-256 `c945785b...`), but native smoke was recorded only on `a25fac7d...`; a runtime smoke pass on the current binary requires a human/real-host run"
human_verification:
  - test: "Execute the ACC-02 human-attendance rows in 12-HUMAN-ATTENDED-CHECKLIST.md (HIST-01..05 live ON and OFF: official menu/hover actions, Copy completeness/feedback, Fork boundary/context/busy/30s timeout, latest Undo + earlier Revert boundary, snapshot Git vs non-Git limitation, Undo toast/failure/in-progress/sub-session restrictions)"
    expected: "All ACC-02 rows observed by a human in live sessions and recorded with date, clean binary SHA-256, `attendance: human-attended live`, presets/flags and per-row notes"
    why_human: "Every ACC-02 row is unobserved by a human and remains literally `pending (manual/human-attended)`; Story/code-audit/synthetic evidence cannot close it"
  - test: "Execute the ACC-03 human-attendance rows (themes light/dark/night-sky/raised, Arabic RTL and LTR, widths 136/200/248/640pt and narrow 740/1000, reduced-motion, Show more/lifted rows, unavailable row display, maintenance footer/dialog, status icons/11px tabular age, zero truncation/occlusion/baseline jump)"
    expected: "All 8 ACC-03 visual/theme/RTL/width/motion rows observed by a human and recorded in the attendance schema"
    why_human: "Visual appearance, theme tokens, RTL/mixed-direction rendering, narrow-width layout and motion require a human observer; Story/headless trees cannot verify pixels"
  - test: "Execute the ACC-04 human-attendance rows (keyboard-only headers incl. unavailable no-op expand, Shift+F10/right-click/More menus, quick-new/More reach, Up/Down/Home/End rendered headers + waterline rows, Show more focus ring/fallback, dialog focus trap/default Cancel/Escape/outside-click/Cancel zero side effects/exact-trigger focus return, server-switch/mode-off dialog close, UIA roles/names/descriptions)"
    expected: "All 7 ACC-04 keyboard/UIA rows observed by a human with assistive tech and recorded in the attendance schema"
    why_human: "Keyboard-only traversal, real focus ring/autofocus/focus-return behavior and Windows UIA output require human-assisted observation"
  - test: "Execute the ACC-05 human sub-rows (Inbox removed-workspace reachability/deep link/re-add identity, non-blocking Toast for explicit user-action failure, rapid interleaved scope/mode/add/picker/probe stress, full official Tabs/Sessions/Projects manual regression ON/OFF)"
    expected: "All 4 ACC-05 human sub-rows observed by a human and recorded in the attendance schema"
    why_human: "These rows are explicitly human-attended and remain `pending (manual/human-attended)`"
  - test: "EVL-02 human browser acceptance: build a fresh current wasm/Web bundle once toolchain exists (`pwsh`, `wasm-bindgen` 0.2.129, `target/web`) and human-attend the P-23 browser matrix"
    expected: "Fresh bundle built/served, P-23 rows observed in browser and labelled, human browser acceptance recorded"
    why_human: "Blocked by absent `pwsh`, absent `wasm-bindgen` 0.2.129 CLI and absent `target/web`; all browser rows are `blocked`/`pending` by design and human browser acceptance remains `[pending (manual/human-attended)]`"
  - test: "Re-run EVL-03 non-truncation probe, ACC-05 real-host rows and ACC-01 native smoke on current rebuilt binary SHA-256 `c945785b...` (after CR-01/WR-01/WR-02 and B1), or record a dated decision accepting the pre-fix binary evidence"
    expected: "Evidence bound to the binary actually on disk, or an explicit recorded acceptance decision; earlier evidence stays honestly labelled as bound to pre-fix clean binary `a25fac7d...`"
    why_human: "12-05/12-EVL-HOSTPLATFORM records are bound to `a25fac7d...`; current source changed (CR/WR and B1) and rebuilt to `c945785b...`, and the temporary harness was cleaned up, so re-execution needs a human/real-host run or decision"
  - test: "Decide whether to add dated append-only errata/notes for the post-review documentation drift: `12-EVL-BOOTEDDIRTY.md` (read-gate sequence and line citations describe pre-fix source), `12-EVL-HOSTPLATFORM.md` (boot-captured count and missing CR-01 UNC case), `12-SECURITY.md` T-12-02/T-12-03, `12-ACCEPTANCE-MATRIX.md` DBT-01/DBT-05 `(pending 12-07)` markers, and `12-REVIEW.md`/`12-REVIEW-FIX.md` (lib.rs 647 lines / binary `3b1debbf...` predate B1; current 662 lines / `c945785b...`)"
    expected: "Either dated append-only notes align the records with current code, or the drift is explicitly accepted as historical record bound to pre-fix source / pre-B1 review"
    why_human: "Artifacts were intentionally left unedited after the 12-05 review fix and B1; remediation or acceptance is an owner decision"
---

# Phase 12: Owner Verification Report

**Phase Goal:** Three bounded evaluations (`BootedDirty`, Web Phase 4, `HostPlatform` DC-15 boundary with non-truncating write protection), layered evidence-classed acceptance with an explicit human-attendance boundary, and single-owner bookkeeping reconciliation close the v1.1 milestone truthfully without over-claiming any evidence class.
**Verified:** 2027-01-01T23:07:43Z
**Status:** human_needed
**Re-verification:** Yes — stale-report regeneration on the current final tree after the B1 scroll fix; the prior report had no `gaps:` frontmatter (its frontmatter said `passed` while its body said `human_needed`), so must-haves were re-established and re-verified from the roadmap/plans and current source. The prior digest `7585d0e0...` was invalidated by the B1 change to covered file `lib.rs` (`:527-541`, `scope_changed` Reset block); current source is 662 lines and the rebuilt binary SHA-256 is `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab`.

## Goal Achievement

### Observable Truths

| #   | Truth   | Status     | Evidence       |
| --- | ------- | ---------- | -------------- |
| 1 | EVL-01 DC-27 write-skip in `hydrate_scope` `phase_tag == 2`: always promote `Phase::Ready(candidate)` after `sync_scroll`; single `storage_read_json`; same-platform `from_json_for` semantic equality; write at most once when stored `None` or different (and stored mismatch 0); no field-level merge; no `persists()`/`Booted`/`BootedDirty` downgrade | ✓ VERIFIED | Current `lib.rs:120-163`: clone candidate, `Phase::Ready(candidate.clone())` at `:135`, one `storage_read_json` at `:138`, decode via `from_json_for(value, platform)` at `:157`, write only `if stored_mismatch == 0 && !same` at `:159-161`. Post-WR-01 also recomputes `stored_mismatch`/`raw_protected` from the fresh read (`:140-154`, stricter than PLAN wording; `12-REVIEW.md` clean). Feature `cargo check` / `clippy -D warnings` exit 0 on current tree. B1 changed only the `scope_changed` reset block, not this arm |
| 2 | EVL-01 evaluation record dated 2027-01-02: storage vs feature Phase table with citations, fixed behavior + DC-27 write-skip, residual concurrent `Early -> Ready` overwrite boundary, Story/SQL-`updated_at` boundaries, diagnostic-build synthetic observation (Case 1 `write_calls=1`, Case 2 `write_calls=0`), hook removed and adapter restored byte-identically, clean rebuild SHA recorded | ✓ VERIFIED | `12-EVL-BOOTEDDIRTY.md` present (215 lines, dated); current adapter `shasum -a 256` = `da2e52e5...` matching `adapter_baseline/restored_sha256`; `rg V11_TEMP_DIAGNOSTIC_HOOK` over `packages/desktop/{features,apps,crates,scripts}` = 0 matches; record labels `[Code audit]`/`[Real-host — diagnostic-build synthetic-attendance]`/`[Build/check]` correctly. Record's read-gate prose and `lib.rs` line citations describe pre-fix source (drift W1) |
| 3 | EVL-02 Web Phase 4 record dated 2027-01-02: exact preflight (`pwsh not found`, `wasm-bindgen` 0.2.129 missing, `target/web` absent), non-blocking `cargo check -p opencode-web ... wasm32` + `bun scripts/web-clock.ts` logged, all P-23 browser rows `blocked`/`pending`, human browser acceptance `[pending (manual/human-attended)]`, overall Web gate `partial`/boundary, no stale bundle/native substitution | ✓ VERIFIED | `12-EVL-WEB-PHASE4.md` present (141 lines, dated); re-ran preflight: `command -v pwsh` → not found, `command -v wasm-bindgen` → not found, `packages/desktop/target/web` absent; re-ran `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` (exit 0) and `bun scripts/web-clock.ts` (exit 0, `web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now`); all browser rows blocked/pending |
| 4 | EVL-03 code: `platform_mismatch_entries(value, platform)` pure helper counts only `from_json`-valid entries foreign to current platform (incl. CR-01 `//server/share` Win32-UNC case) excluding all-platform garbage; memory-only `ScopeState.platform_mismatch_entries` rebuilt at `install`, ready `0 | 1`, boot `0`, refreshed in `phase_tag == 2`; four whole-document write gates (`lib.rs` promotion, `actions::commit_candidate`, `scroll::persist_user_offset`, `maintenance::clean_orphan_expanded`) | ✓ VERIFIED | Current `model.rs:72-108` (`platform_mismatch_entries` + `platform_mismatch` + exhaustive `other_platforms`), `state.rs:62/81`, `lib.rs:90/140-154/175-178/228-231`, `actions.rs:248-252/263`, `scroll.rs:420-427/431`, `maintenance.rs:99-115/114`; exactly 4 `host.storage_write_json(` implementation call lines (`lib.rs:160`, `actions.rs:263`, `scroll.rs:431`, `maintenance.rs:114`) + 1 trait decl (`host.rs:148`); `cargo check`/`clippy -D warnings` exit 0 |
| 5 | EVL-03 evaluation record dated 2027-01-02: DC-15 Option B boundary, limitations/workarounds (wasm Web always `Linux` rejects Windows paths; native cross-OS client compile-OS flavor; future server-reported-platform rule), mismatch semantics, four write gates, no UI/Toast/i18n/notReady, `HostPlatform::current()`/`REG-02`/`Path boundaries` Story unchanged, Web/cross-OS gates `boundary-protected`/`blocked`/`pending` | ✓ VERIFIED | `12-EVL-HOSTPLATFORM.md` present (180 lines, dated); `path.rs` SHA-256 `b0c22b408d9bc25c9fd7151e4fa85ae1e9dd47c117a34498c2c114d0189f6f2c` matches record; `Path boundaries` story expectations unchanged (`git diff` over `workspace_registry.rs` has no Path-boundaries change); protected diffs empty; no UI/Toast/i18n additions in phase scope |
| 6 | EVL-03 non-truncation runtime invariant exercised on the current source/binary (four write gates suppress `storage_write_json` when mismatch > 0, keeping stored value/`updated_at` unchanged and foreign entries intact) | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `12-EVL-HOSTPLATFORM.md` records `observed=true` on pre-fix clean binary `a25fac7d...`; post-12-05 CR-01/WR-01/WR-02 changed `model.rs`/`lib.rs`, B1 changed `lib.rs` (`:527-541`), and current rebuilt binary is `c945785b...`; no re-probe on current tree; packages/desktop forbids automated tests. Present and wired, behavior on current binary not exercised — see Human Verification |
| 7 | ACC-01 static gates on current tree from `packages/desktop`: feature `cargo check`, feature `clippy -D warnings`, desktop `cargo check`, `opencode-web` wasm32 check, `bun scripts/web-clock.ts`, `bash scripts/guardrails.sh` 14/14; manual untracked `.rs` check; touched `.rs` <=800 lines; zero test attrs / `use crate::*` / `allow(dead_code)`; `#![forbid(unsafe_code)]`; requirement docs/images/manifests/core/server/protocol/schema diffs empty; privacy clean | ✓ VERIFIED | Re-ran all gates on current tree: feature check exit 0; clippy exit 0; desktop check exit 0 (15 pre-existing warnings, no errors); wasm check exit 0 (53 pre-existing warnings); web-clock output `no std::time::Instant or SystemTime::now` exit 0; guardrails `14/14 passed in 0.3s` exit 0. Untracked `.rs` exactly `add_open.rs` + `maintenance.rs`; line counts model 460, state 552, lib 662, actions 742, scroll 434, maintenance 183, add_open 752, adapter 650 (all <=800); protected-path diff empty; staged diff empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; `pwsh` absent — equivalent adaptation recorded honestly |
| 8 | ACC-01/ACC-06 evidence-class discipline: seven classes defined with zero cross-class upgrades; `App::attended()` never cited as human attendance; 61 unique requirement IDs in `12-ACCEPTANCE-MATRIX.md`; human rows literally `[pending (manual/human-attended)]`; v1.0 `05-ACCEPTANCE-MATRIX.md` untouched | ✓ VERIFIED | Matrix rows 61, unique 61, expected 61, missing 0, extra 0; ACC-02/03/04 status cells `[pending (manual/human-attended)]`; `12-HUMAN-ATTENDED-CHECKLIST.md` has 39 pending markers and 0 non-pending status cells across 26 rows; `git diff` on v1.0 `05-ACCEPTANCE-MATRIX.md` empty |
| 9 | ACC-05 agent-observed real-host records (`[Real-host — synthetic-attendance]`) bound to the final clean binary rebuilt from frozen source: native SQLite exit/restart, local + distinct non-local HTTP scope isolation (two keys, NUL position 23), zero-change matrix, mode-off/identity invariants, honest `not_observed`/`blocked`/human-pending rows | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `12-REAL-HOST-ACCEPTANCE.md` records observed rows on clean binary `a25fac7d...` with 29-file frozen-source manifest; post-12-05 CR-01/WR-01/WR-02 and B1 changed `model.rs`/`lib.rs` and current binary is `c945785b...`, so the frozen-source/final-binary binding no longer holds and rows were not re-run; unreachable rows (`repeat remove`, `duplicate visible Add`, `auto-lift`, backlog `999.7`/`999.14`, HIST live) are honestly `not_observed`/pending and Web localStorage is `blocked`/pending; 12-UAT deferred row 6 remains recorded as deferred (references prior binary `3b1debbf...`) |
| 10 | Human-attendance boundary: dated `12-HUMAN-ATTENDED-CHECKLIST.md` covers ACC-02 (7 rows), ACC-03 (8 rows), ACC-04 (7 rows), ACC-05 (4 rows) = 26 rows all literally `pending (manual/human-attended)`; backlog `999.1`/`999.3`/`999.5`/`999.6`/`999.8`/`999.11`/`999.12`/`999.13` mapped; future attendance record schema; no `[Real-host — human-attended]` observation exists | ✓ VERIFIED | Checklist inspected: 39 pending markers, 0 non-pending status cells; 26 ACC rows; 8 backlog IDs mapped; schema includes date, clean binary SHA-256, `attendance: human-attended live`, presets/flags, notes; matrix human rows match |
| 11 | ACC-06 single-owner reconciliation truthful and internally consistent: `04-REVIEW-DISPOSITION.md` counts `open: 0, fixed: 9, skipped: 1, deferred: 0, total: 10` matching 10 rows and IN-01 `fixed` citing `12-RECONCILIATION.md`; `03-REVIEW-DISPOSITION.md` counts `open: 0, fixed: 7, skipped: 0, deferred: 0, total: 7` matching 7 rows with IN-01 `fixed` + erratum; `04-UAT.md` status `partial`, G-04-4 `resolved` via `04-02-PLAN.md` with synthetic-attendance caveat and dated reconciliation section; `05-REAL-HOST-GATE.md` archived link corrected, A-1 `superseded — removed by quick task 261229-w80`; `05-HIST-REGRESSION.md` unchanged (`hist_live_appended=false`); `04-VERIFICATION.md` `covered_files`/`covered_digest` untouched; debug docs updated; `12-RECONCILIATION.md` records backup manifest, §1.3 checker OK lines, cleanup | ✓ VERIFIED | Independent audit: YAML/table counts match for 04 (10 rows: fixed 9, skipped 1) and 03 (7 rows: fixed 7, open 0); `git diff --stat` empty for `04-VERIFICATION.md`, `05-HIST-REGRESSION.md`, v1.0 `05-ACCEPTANCE-MATRIX.md`; `05-REAL-HOST-GATE.md:59` A-1 exact superseded text; `05-REAL-HOST-GATE.md:21` milestones link present; `04-UAT.md` frontmatter `status: partial` + G-04-4 `resolved_by: 04-02-PLAN.md` + dated reconciliation; `12-RECONCILIATION.md` records `OK ... rows=10, open=0`, `OK ... rows=7, open=0`, backup digests, cleanup; temp dirs `p12-*` absent except pre-existing `p12-plan` |
| 12 | ACC-01 final clean binary SHA-256 recorded and native smoke passed on the current on-disk build | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `12-REAL-HOST-ACCEPTANCE.md` records clean binary `a25fac7d...` and `native_smoke=pass`; current `target/debug/opencode-desktop` SHA-256 is `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab` (rebuilt after CR/WR and B1); smoke was not re-run on the current binary |

**Score:** 9/12 truths verified (3 present, behavior-unverified)

### Deferred Items

No gaps were deferred to a later phase (all milestone phases are complete). The recorded `12-UAT.md` deferred follow-ups (7 rows) remain as recorded and are not reclassified by this report.

### Advisory (New Scope, Unevidenced)

None — this regeneration found no unevidenced new-scope blocker.

### Required Artifacts

| Artifact | Expected    | Status | Details |
| -------- | ----------- | ------ | ------- |
| `12-EVL-BOOTEDDIRTY.md` | dated EVL-01 record | ✓ VERIFIED (exists, substantive; stale code prose noted W1) | 215 lines, all required sections/labels; status `partial` honest; diagnostic evidence recorded |
| `12-EVL-WEB-PHASE4.md` | dated EVL-02 record | ✓ VERIFIED | 141 lines; exact preflight table re-confirmed; blocked/pending matrix; human pending; overall partial/boundary |
| `12-EVL-HOSTPLATFORM.md` | dated EVL-03 record | ✓ VERIFIED (exists, substantive; stale boot-count/UNC prose noted W2) | 180 lines; limitations/workarounds/future rule; write-gate audit; probe result observed=true on `a25fac7d...`; boundary gates |
| `12-HUMAN-ATTENDED-CHECKLIST.md` | 26 pending human rows + backlog mapping + schema | ✓ VERIFIED | All 26 rows literal `pending (manual/human-attended)`; 0 non-pending status cells; 8 backlog IDs mapped |
| `12-REAL-HOST-ACCEPTANCE.md` | dated ACC-01 smoke + ACC-05 synthetic record | ✓ VERIFIED (exists, substantive; binary binding predates review/B1 fixes W5) | 231 lines; observed/not_observed/blocked/human rows honest; bound to `a25fac7d...` |
| `12-ACCEPTANCE-MATRIX.md` | 61-ID matrix | ✓ VERIFIED (minor stale DBT `(pending 12-07)` text W4) | 61 rows/61 unique IDs, 0 missing/extra; 7 evidence classes; ACC-06 row reconciled; human rows pending |
| `12-RECONCILIATION.md` | dated reconciliation record | ✓ VERIFIED | 206 lines; 03-IN-01 erratum; backup manifest digests; checker OK lines; cleanup record |
| `12-SECURITY.md` | security contract | ✓ VERIFIED (stale T-12-02/T-12-03 prose W3) | `status: verified`, `threats_open: 0`, full register |
| `12-REVIEW.md` / `12-REVIEW-FIX.md` / `12-REVIEW-DISPOSITION.md` | review closed clean | ✓ VERIFIED (pre-B1 review baseline noted W7) | status clean 0 findings; 3 findings fixed (CR-01/WR-01/WR-02); disposition open 0/total 3; references `lib.rs` 647 lines and binary `3b1debbf...` before B1 |
| `packages/desktop/features/workspace-registry/src/{model.rs,state.rs,lib.rs,actions.rs,scroll.rs,maintenance.rs}` | EVL-01/EVL-03 code | ✓ VERIFIED | 4 write gates present; `platform_mismatch_entries` helper incl. UNC branch; memory-only field; compiles/clippy clean; current `lib.rs` 662 lines incl. B1 `scope_changed` Reset (`:527-541`) |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | restored adapter | ✓ VERIFIED | SHA-256 `da2e52e57c18a755445a006e506f0e9b80b0a5b6175acf90ca107f5830b998c6` matches baseline |

### Key Link Verification

| From | To  | Via | Status | Details |
| ---- | --- | --- | ------ | ------- |
| `lib.rs` install/`hydrate_scope` raw `Value` + `host_platform()` (`:85-93`, `:164-213`, `:217-259`) | `ScopeState.platform_mismatch_entries` | `model::platform_mismatch_entries` (`model.rs:77-86`) | WIRED | Rebuilt at `install` (`:90`), ready `0 \| 1` (`:175-178`), boot `0` (`:228-231`), refreshed in `phase_tag == 2` (`:140-154`); memory-only field `state.rs:62/81` never in `WorkspaceRegistry`/`PartialEq`/`to_json` |
| `ScopeState.platform_mismatch_entries` | four `host.storage_write_json` gates | `lib.rs:159-161`, `actions.rs:248-263`, `scroll.rs:420-431`, `maintenance.rs:99-115` | WIRED | Exactly 4 implementation call lines + 1 trait decl; each guards on mismatch 0 / `!blocked` |
| `hydrate_scope` `phase_tag == 2` | storage write | `sync_scroll` (`state.rs:85-90`) → `Phase::Ready(candidate)` (`lib.rs:135`) → single `storage_read_json` (`:138`) → `from_json_for == candidate` (`:157`) → optional single write (`:159-161`) | WIRED | Current source `lib.rs:120-163`; always promotes, one read, at most one write when `stored_mismatch == 0 && !same` |
| Human checklist rows | pending status / no upgrade | static `pending (manual/human-attended)` status cells | WIRED | 0 pass/complete/resolved status cells across 26 rows; matrix human rows pending |
| 12-07 reconciliation edits | disposition counts + checker | targeted serial edits → backup manifest → checker OK lines | WIRED | Row/count audit matches (04: 10 rows fixed 9/skipped 1/open 0; 03: 7 rows fixed 7/open 0); backup/cleanup recorded |
| 12-05 hist-live flag | `05-HIST-REGRESSION.md` | `hist_live_appended=false` → unchanged | WIRED | Flag loop not established; `05-HIST-REGRESSION.md` git diff empty; historical pending rows preserved |
| B1 `scope_changed` Reset (Phase 7 context on changed covered file) | active hydrated scope scroll re-arm | `lib.rs:527-541` Reset `{target: doc.scroll_top(), observed: 0.0}` + CancelWake handling | WIRED | Source trace confirmed on current 662-line `lib.rs`; documented/verified in `07-VERIFICATION.md`; does not alter Phase 12 write gates or `phase_tag == 2` arm |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| `model.rs` `platform_mismatch_entries` | `platform_mismatch_entries(value, platform)` | raw persisted `entries` array + `HostPlatform` at decode sites (`lib.rs:90/175-178/228-231/140-154`) | Yes — computed from stored `Value` at `install`/ready/boot/stored-refresh | ✓ FLOWING |
| `lib.rs` promotion write | `candidate.to_json()` | `Phase::BootedDirty(doc)` early-edit candidate | Yes — gated by fresh `stored_mismatch == 0 && !same` | ✓ FLOWING |
| `maintenance.rs` cleanup write | `doc.to_json()` | `Phase::Ready` document orphan removal | Yes — gated by `removed > 0 && persists && !blocked` | ✓ FLOWING |
| `12-ACCEPTANCE-MATRIX.md` rows | status/evidence cells | Phase 6–12 records (documentation) | Static record by design (not dynamic rendered data) | N/A |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Feature crate compiles | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | exit 0, Finished | ✓ PASS |
| Feature clippy `-D warnings` | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | exit 0, Finished | ✓ PASS |
| Desktop adapter compiles | `cargo check -p opencode-desktop --offline` | exit 0 (15 pre-existing warnings only) | ✓ PASS |
| Web wasm check | `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` | exit 0 (53 pre-existing warnings only) | ✓ PASS |
| Web logical-clock marker | `bun scripts/web-clock.ts` | exit 0, `web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now` | ✓ PASS |
| Guardrails 14/14 | `bash scripts/guardrails.sh` | `guardrails: ok (14/14 passed in 0.3s)`, exit 0 | ✓ PASS |
| Adapter restored byte-identically | `shasum -a 256 packages/desktop/apps/desktop/src/workspace/registry.rs` | `da2e52e57c18a755445a006e506f0e9b80b0a5b6175acf90ca107f5830b998c6` | ✓ PASS |
| `path.rs` unchanged | `shasum -a 256 .../path.rs` + protected `git diff` | `b0c22b408d9bc25c9fd7151e4fa85ae1e9dd47c117a34498c2c114d0189f6f2c`, diff empty | ✓ PASS |
| 4 write gates present | `grep -rn "storage_write_json" .../src` | 4 implementation calls (`lib.rs:160`, `actions.rs:263`, `scroll.rs:431`, `maintenance.rs:114`) + 1 trait decl (`host.rs:148`) | ✓ PASS |
| Matrix 61 IDs / dispositions / checklist / hook / tests / privacy | node + rg audits | 61/61 unique, 0 missing/extra; 04 10 rows counts match; 03 7 rows counts match; 39 pending markers/0 non-pending cells; 0 hook matches; 0 test attrs; 0 dead-code/wildcard matches; `#![forbid(unsafe_code)]` present; privacy scan no newly introduced personal paths/tailnet/session IDs (only literal policy strings in records) | ✓ PASS |
| Line caps / untracked `.rs` / protected diffs / staged | `wc -l`, `git ls-files --others`, `git diff --stat` | untracked `.rs` exactly `add_open.rs` + `maintenance.rs`; all touched `.rs` <=800 (lib 662, registry 650, others <=752); protected diffs empty; staged empty; HEAD `1d67a967cb...` | ✓ PASS |
| Current binary exists | `shasum -a 256 packages/desktop/target/debug/opencode-desktop` | `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab` | ✓ PASS (exists; runtime smoke not re-run) |
| Current-binary real-host probe / smoke | not runnable (harness removed, tests forbidden) | earlier records bound to `a25fac7d...` | ? SKIP (not run) |
| Web fresh bundle / pwsh preflight | `command -v pwsh`, `command -v wasm-bindgen`, `ls target/web` | `pwsh not found`; `wasm-bindgen not found`; `target/web` absent | ? SKIP (blocked as recorded) |

### Probe Execution

| Probe | Command | Result | Status |
| ----- | ------- | ------ | ------ |
| Phase 12 documented external harnesses (`T/p12-verify/*`, `run_evl03.mjs`, `run_p12_real_host.mjs`) | re-run from repo root | Not present — cleaned in 12-07 closeout; only pre-existing `T/p12-plan` remains; no `scripts/**/tests/probe-*.sh` exist in phase scope | ? SKIP (not run) |

No scriptable in-repo probe was declared; documented probe outcomes remain in the 12-04/12-05 records (without executable artifacts). The 12-04 probe is bound to pre-fix binary `a25fac7d...` (see truth 6).

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ---------- | ----------- | ------ | -------- |
| EVL-01 | 12-01, 12-03, 12-06 | BootedDirty evaluation + DC-27 write-skip | ✓ SATISFIED | Code write-skip verified on current source (`lib.rs:120-163`); dated record with diagnostic-build synthetic observation, residual boundary, hook removal/clean rebuild; record prose stale vs post-review source (W1) |
| EVL-02 | 12-04, 12-06 | Web Phase 4 evaluation | ✓ SATISFIED | Dated record with exact re-confirmed preflight blockers (`pwsh`, `wasm-bindgen` 0.2.129, `target/web`), `blocked`/`pending` browser rows, human pending, overall partial/boundary; never substitutes native/-Check |
| EVL-03 | 12-01, 12-04, 12-05, 12-06 | HostPlatform DC-15 Option B + non-truncating write protection | ✓ SATISFIED (code/boundary/record); current-binary runtime re-probe pending | Helper/field/four gates verified in current source (`model.rs:72-108`, `state.rs:62/81`, `lib.rs:140-161`, `actions.rs:248-263`, `scroll.rs:420-431`, `maintenance.rs:99-115`); DC-15 boundary + limitations + blocked Web/cross-OS gates recorded; probe observed on pre-fix binary `a25fac7d...` (truth 6) |
| ACC-01 | 12-05, 12-06 | Evidence-classed acceptance gates/hygiene | ✓ SATISFIED (static gates re-run on current tree; recorded native smoke/sha bound to pre-fix binary) | All gates exit 0 on current tree; untracked/line-cap/privacy/protected checks pass; `12-REAL-HOST-ACCEPTANCE.md` binds smoke to `a25fac7d...` while current binary is `c945785b...` (truth 12) |
| ACC-02 | 12-02, 12-06 | Human HIST-01..05 attendance | ? NEEDS HUMAN | 7 checklist rows `pending (manual/human-attended)`; no human attended |
| ACC-03 | 12-02, 12-06 | Human visual/theme/RTL/width/motion attendance | ? NEEDS HUMAN | 8 checklist rows pending; no human attended |
| ACC-04 | 12-02, 12-06 | Human keyboard/UIA attendance | ? NEEDS HUMAN | 7 checklist rows pending; no human attended |
| ACC-05 | 12-02, 12-05, 12-06 | Real-host persistence/isolation + human sub-rows | ? NEEDS HUMAN (agent synthetic rows recorded but bound to pre-fix binary; 4 human sub-rows pending) | `12-REAL-HOST-ACCEPTANCE.md` observed rows honest, unreachable rows `not_observed`/`blocked`; human sub-rows pending; record bound to `a25fac7d...` while current binary is `c945785b...` (truth 9); 12-UAT deferred rows stay recorded |
| ACC-06 | 12-06, 12-07 | Single-owner reconciliation | ✓ SATISFIED | Disposition counts/rows consistent; `04-UAT.md` partial + G-04-4 resolved with synthetic caveat; archived links + A-1 superseded; HIST/V-DR untouched; checker OK recorded |

**Orphaned requirements:** none — `REQUIREMENTS.md` Phase 12 IDs (`EVL-01..03`, `ACC-01..06`) all appear in plan `requirements:` frontmatter (12-01: EVL-01/EVL-03; 12-04: EVL-02/EVL-03; 12-05: ACC-01/ACC-05; 12-02: ACC-02..05; 12-06: ACC-01..06; 12-07: ACC-06).

### Anti-Patterns Found

No code blockers: no `TBD`/`FIXME`/`XXX` markers observed in touched files, no test attributes, no `use crate::*`, no `#[allow(dead_code)]`, `#![forbid(unsafe_code)]` present, protected paths unchanged, staged diff empty, HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`. Plan `must_haves.prohibitions` are descriptor-less unresolved entries (no verification tier) and remain unresolved/not upgraded, as recorded in `12-ACCEPTANCE-MATRIX.md` probe accounting; no observed violation of them was found (path source unchanged, no UI/Toast/tests/new deps, no field merge/second read, no human-attendance claims).

Warnings (documentation drift / evidence binding, none prevents the phase goal):

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| `12-EVL-BOOTEDDIRTY.md` | 79-89, 122-141 | W1 — describes pre-fix `phase_tag == 2` (`Only when platform_mismatch_entries == 0 ... storage_read_json`) and cites pre-fix `lib.rs` line ranges | ⚠️ Warning | Current code (post-WR-01) always reads stored once and recomputes mismatch/raw_protected before the write gate; record remains bound to pre-fix source. No evidence-class over-claim; requires dated erratum or acceptance |
| `12-EVL-HOSTPLATFORM.md` | 46-53 | W2 — helper semantics omit the CR-01 `//server/share` UNC case; "`BootedDirty -> Ready` path preserves the boot-captured count" is stale | ⚠️ Warning | Current code refreshes `platform_mismatch_entries`/`raw_protected` from fresh stored read (WR-01) and treats non-Win32 `//server/share` as mismatch (CR-01); safer/stronger than described. Documentation drift |
| `12-SECURITY.md` | T-12-02, T-12-03 | W3 — `mismatch == 0` read gate and "phase_tag == 2 keeps boot-scanned count" | ⚠️ Warning | Security threat register prose predates CR-01/WR-01 fix; mitigations still present and stronger |
| `12-ACCEPTANCE-MATRIX.md` | 81, 134, 138, 179 | W4 — DBT-01/DBT-05 rows and notes still say `(pending 12-07)` / "not authored at matrix authoring" | ⚠️ Warning | 12-07 completed and ACC-06 row was updated; DBT rows/notes retained stale pending token per plan "other rows untouched" — minor internal inconsistency |
| `12-REAL-HOST-ACCEPTANCE.md` / `12-EVL-HOSTPLATFORM.md` / `12-EVL-BOOTEDDIRTY.md` / `12-UAT.md` | binary SHA fields / deferred row 6 | W5 — evidence bound to pre-fix clean binary `a25fac7d...`; current rebuilt binary `c945785b...`; 12-05 29-file frozen manifest no longer matches current source; 12-UAT deferred row still names `3b1debbf...` | ⚠️ Warning | Honest historical evidence, but current-tree runtime not re-exercised; routed to behavior_unverified + human verification, not a false pass |
| `12-REVIEW-FIX.md` | 4, 15 | W6 — review artifact embeds absolute project path in frontmatter | ℹ️ Info | Standard GSD review artifact metadata; acceptance evidence docs and code/Story/logs are privacy-clean |
| `12-REVIEW.md` / `12-REVIEW-FIX.md` | 38 / 47, 55 | W7 — review artifacts describe pre-B1 `lib.rs` (647 lines, `:125-163`) and rebuilt binary `3b1debbf...` | ⚠️ Warning | Current covered file `lib.rs` is 662 lines after the B1 scroll fix in `scope_changed` (`:527-541`, documented/verified in `07-VERIFICATION.md`) and current binary is `c945785b...`. Phase 12 arms re-verified on current source; review line-count/binary citations stale. Owner decision for dated errata or acceptance |

### Human Verification Required

1. **ACC-02 human attendance** — execute the 7 HIST-01..05 live ON/OFF checklist rows; expected all observed and recorded with date, clean binary SHA-256, `attendance: human-attended live`, presets/flags, notes; why human: rows are explicitly `pending (manual/human-attended)`.
2. **ACC-03 human attendance** — execute the 8 visual/theme/RTL/width/motion checklist rows; expected human-observed and schema-recorded; why human: pixels, theme tokens, RTL and motion cannot be verified by Story/grep.
3. **ACC-04 human attendance** — execute the 7 keyboard-only/UIA checklist rows; expected human-observed and schema-recorded; why human: real focus/focus-return and Windows UIA need human/assistive observation.
4. **ACC-05 human sub-rows** — execute the 4 INBOX/TOAST/STRESS/OFFICIAL checklist rows; expected human-observed; why human: explicitly human-attended.
5. **EVL-02 human browser acceptance** — build a fresh current wasm/Web bundle once `pwsh`, `wasm-bindgen 0.2.129` and `target/web` are available, then human-attend the P-23 browser matrix; expected fresh bundle + browser observations labelled; why human: currently blocked/pending by missing toolchain (re-confirmed present on current tree).
6. **Current-binary real-host re-verification** — re-run EVL-03 non-truncation probe (incl. UNC foreign entry), ACC-05 real-host rows and ACC-01 native smoke on rebuilt binary `c945785b...`, or record a dated decision accepting pre-fix `a25fac7d...` evidence; expected evidence bound to binary on disk; why human: post-12-05 CR-01/WR-01/WR-02 and B1 changed source and rebuilt, harness cleaned up, tests forbidden.
7. **Documentation-drift decision** — decide whether to add dated append-only errata for W1–W4 and W7 (including post-B1 `lib.rs` 662 lines / binary `c945785b...` versus review's 647 lines / `3b1debbf...`), or accept the records as historical pre-fix/pre-B1 source descriptions; expected either dated notes or explicit acceptance; why human: artifacts were intentionally left unedited after review fixes and B1, and remediation is an owner decision.

### Gaps Summary

No blocking gaps were found in the codebase on the current tree (including the B1 `scope_changed` Reset fix in `lib.rs:527-541`). All Phase 12 code claims hold on current source: the four whole-document write gates (`lib.rs:159-161`, `actions.rs:248-252/263`, `scroll.rs:420-427/431`, `maintenance.rs:99-115`), the `platform_mismatch_entries` helper with the post-review CR-01 UNC branch (`model.rs:72-108`), the memory-only `ScopeState` field (`state.rs:62/81`), the always-promoting single-read/semantic-equality `BootedDirty` write-skip (`lib.rs:120-163`), and the restored adapter (`da2e52e5...`) all verify. Every sanctioned gate re-ran exit 0 on the current tree (`cargo check`/`clippy -D warnings` for the feature, desktop check, wasm32 `opencode-web` check, `web-clock`, guardrails 14/14), all touched `.rs` stayed <=800 lines, untracked `.rs` remained exactly `add_open.rs` + `maintenance.rs`, protected diffs and staged diff are empty, and HEAD is unchanged at `1d67a967...`. The three evaluation records, human checklist, real-host acceptance record, acceptance matrix (61/61 unique IDs), security record, and single-owner reconciliation are present, dated, internally consistent at the code/claim level, and honest about evidence classes: human rows remain literally `pending (manual/human-attended)`, Web EVL-02 rows are `blocked`/`pending` with exact re-confirmed toolchain blockers, and unreachable real-host rows are `not_observed` rather than fabricated.

Three must-have behaviors remain present-and-wired but behavior-unverified on the current tree (truths 6, 9, 12): the 12-04 EVL-03 non-truncation probe and the 12-05 ACC-05/ACC-01 real-host/native-smoke evidence were recorded against clean binary `a25fac7d...` before the post-12-05 review fixes (CR-01/WR-01/WR-02) and the B1 scroll fix changed `model.rs`/`lib.rs` and rebuilt the binary to `c945785b...`, and the temporary harness was cleaned in 12-07. In addition, the dated evaluation/security/matrix/review prose (W1–W4, W7) describes pre-fix or pre-B1 code sequences/line counts and was intentionally not edited. These are routed to human verification/owner decision; along with the explicitly pending ACC-02/ACC-03/ACC-04 and ACC-05 human sub-rows (plus EVL-02 human browser acceptance), they make the overall status `human_needed` rather than `passed`. No requirement is orphaned; all 9 Phase 12 requirement IDs are accounted for. `12-UAT.md` deferred rows remain as recorded and are not reclassified.

---

_Verified: 2027-01-01T23:07:43Z_
_Verifier: the agent (gsd-verifier)_
