---
phase: 09-ui-05-show-more
plan: "04"
subsystem: ui
tags: [rune, desktop, workspace-registry, waterline, show-more, verification, real-host]

# Dependency graph
requires:
  - phase: 09-ui-05-show-more
    plan: "01"
    provides: "waterline.rs pure math/state, ScopeState.waterlines, waterline-slicing rendered_sessions_for, lift pass, lifecycle clears"
  - phase: 09-ui-05-show-more
    plan: "02"
    provides: "showMore locales, fold reset hook, activate_show_more/show_more_row, view.rs slice/Show more/focus_order/on_row_key wiring"
  - phase: 09-ui-05-show-more
    plan: "03"
    provides: "Workspaces/Registry Story variant 9 (Waterline) fixture, pure trace, real-view Show more preview and v0..v8 baseline"
provides:
  - "Final Windows static gate evidence on the final uncommitted tree (feature check/clippy -D warnings, desktop check/build, guardrails 14/14, web clock marker)"
  - "Read-only final code audit + manual untracked .rs check covering formulas, 7 slice consumers, shared selection predicate, lifecycle clears, zero storage writes, key/focus/locale contracts, line budgets and forbidden surfaces"
  - "Final-binary Story variant 9 full matrix re-run at --size 1280x2400 with viewport/stage/preview-box containment before every tap and variants 0..8 non-side regression"
  - "Bound synthetic real-host observation evidence for waterline Show more (5/10/12 rows, labels Show 7 more/Show 2 more/removed, workspace-registry.v1 value/updated_at unchanged offline, relaunch reset with expanded persisted) plus lift_real_host_not_observed"
  - "All Phase 9 external temp artifacts cleaned; repository untouched (zero edits by 09-04, commits 0, HEAD unchanged)"
affects: [10-ui-06-add-auto-open, 11-reg-expanded-maintenance, 12-bounded-evaluations]

# Actuals (#2632) — read-only verification plan: zero repository files changed, so realized-diff tokens = 0
actuals:
  tokens: 0
  tasks: 2
  commits: 0
plan_head_before: 0b1597ca003c99954645c2e501b9c36da4ba5c45
plan_head_after: 0b1597ca003c99954645c2e501b9c36da4ba5c45

tech-stack:
  added: []
  patterns:
    - "Read-only final verification: external temp audits under T only, zero repository edits, zero git staging/commits"
    - "Evidence recorded in strictly separate classes: [Build/check], [Code audit], [Model/Story — persists()==false], [Real-host — synthetic-attendance]"
    - "Real-host isolated sandbox: fresh temp root, scratch OPENCODE_DB, isolated RUNE_DIRS_ROOT/HOME/APPDATA/LOCALAPPDATA/TEMP, ephemeral loopback server, inspect named-pipe RPC, offline readOnly client SQLite after clean quit + 2100 ms settle, verified-PID server stop, sandbox deletion"
    - "index=50 boundary claimed only via Model/Story; human visual/keyboard rows left literally pending (manual/human-attended)"

key-files:
  created:
    - .planning/phases/09-ui-05-show-more/09-04-SUMMARY.md
  modified: []

key-decisions:
  - "All gates executed on the final uncommitted tree with final binary SHA-256 3875c58043a98121b2baf953e5903b86004c94dea6efbb1850040864bf3661ba; zero repository edits by 09-04 and commits: 0"
  - "Task 1/Task 2 verbatim PowerShell gates hit two pre-existing harness-only PowerShell issues (gitq relative pathspec; case-insensitive $d overwriting $D); adapted minimal harness runs with identical checks exited 0"
  - "Real-host client SQLite reads were performed offline (readOnly) after clean quit + 2100 ms settle because mid-run readOnly hit database-locked; Tap 1 was observed in Boot 1 and the relaunch + two-tap terminal flow in Boot 2 with the same sandbox/RUNE_DIRS_ROOT"
  - "Auto-lift not drivable in the bounded sandbox (no active model execution / hidden-row selection); record lift_real_host_not_observed and leave the real-host auto-lift zero-write record to Phase 12 ACC-05"
  - "No human-attended claims; human visual/keyboard waterline rows remain pending (manual/human-attended)"

patterns-established:
  - "Final static gate set on final tree: feature check + clippy -D warnings (0 diagnostics), desktop check/build, guardrails 14/14, web clock marker, manual read-only untracked check, final audit"
  - "Story variant 9 tall-stage full matrix re-run (baseline flags including --size 1280x2400; viewport [1280,2400]; 2400pt stage rect; preview-box/Show more containment before every tap)"
  - "Sanitized real-host result schema p9-waterline-real-host-v1 with observed booleans, observed_checks_pass, not_observed, failed_observed_checks, cleanup flags, privacy verification"

requirements-completed: [WAT-01, WAT-02, WAT-03, WAT-04, WAT-05, WAT-06, WAT-07, WAT-08, WAT-09, WAT-10, WAT-11, WAT-12]

coverage:
  - id: D1
    description: "Final Windows static gates and repo hygiene on the final tree (feature check/clippy -D warnings, desktop check/build, guardrails 14/14, web clock marker, tracked diff = 10 allowed files, untracked = waterline.rs, staged empty, HEAD unchanged)"
    requirement: "WAT-12"
    verification:
      - kind: other
        ref: "Task 1 verbatim gate (all genuine checks passed; harness gitq failure) + adapted gate exit 0; Task 2 verbatim gate (harness $D/$d collision) + adapted gate exit 0; p09_final_audit.cjs OK; p09_manual_untracked.cjs OK; p09_story_audit.cjs OK"
        status: pass
    human_judgment: false
  - id: D2
    description: "Read-only code audit of locked formulas/boundaries, 7 rendered_sessions_for consumers, single is_session_selected predicate, lifecycle clears, zero storage writes, no waterline keys in model/to_json, key/focus/locale contracts, line budgets and unchanged forbidden surfaces"
    requirement: "WAT-11"
    verification:
      - kind: other
        ref: "p09_final_audit.cjs: formula=ok consumers=ok predicate=ok lifecycle=ok writes=ok keys=ok locale=ok; caps waterline=370 view=624 actions=737 state=524 lib=559 row_view=147 sessions=492 mainStory=699 v11=504"
        status: pass
    human_judgment: false
  - id: D3
    description: "Story variant 9 full deterministic matrix at --size 1280x2400 plus variants 0..8 non-side regression on final binary SHA-256 3875c580...; Model/Story only (persists()==false)"
    requirement: "WAT-05"
    verification:
      - kind: other
        ref: "node p09_story_v9.cjs --mode full: p09-story-v9-full: OK trace_sha256=3ed70bfb... nonSide_sha256=19726ecd... passB_sha256=9875892e... passC_sha256=b784fdd1... focused=registry-row-workspace:D:/work/wl-many variants_match=9/9"
        status: pass
    human_judgment: false
  - id: D4
    description: "Bounded real-host synthetic-attendance observation of Show more click/rows/labels, zero workspace-registry.v1 value/updated_at change offline after 2100 ms settle, relaunch waterline reset with expanded persisted"
    requirement: "WAT-12"
    verification:
      - kind: other
        ref: "run_p9_real_host.mjs p9_real_host_result.json: schema p9-waterline-real-host-v1, observed_checks_pass true, observed_count 15, failed_observed_checks [], not_observed [lift_real_host_not_observed], result_privacy_verified true, quit_exit_codes [0,0,0], sandbox_deleted true"
        status: pass
    human_judgment: false
  - id: D5
    description: "Human visual/keyboard waterline behavior (focus ring, keyboard traversal, screen-reader announcements, theme/RTL/motion acceptance) and real-host auto-lift zero-write record"
    verification: []
    human_judgment: true
    rationale: "Synthetic Story and agent-driven real-host synthetic-attendance evidence cannot replace human-attended visual/keyboard acceptance; rows remain literally pending (manual/human-attended), and Phase 12 ACC-05 owns the real-host auto-lift record when lift_real_host_not_observed applies."

duration: ~21min
completed: 2027-01-01
status: complete
---

# Phase 9 Plan 04: UI-05 Final Windows Gates, Code Audit, Story Matrix Re-run, Real-Host Synthetic Observation and Cleanup Summary

**Final tree passed all Windows static/audit/Story gates on binary `3875c58043a98121b2baf953e5903b86004c94dea6efbb1850040864bf3661ba`, bounded real-host synthetic observation reproduced 5/10/12 Show more rows with byte-identical `workspace-registry.v1` value/updated_at offline and waterline reset on relaunch, `lift_real_host_not_observed` recorded honestly, all `p9-*` temp artifacts removed, and zero repository files were edited or committed.**

## Performance

- **Duration:** ~21 min
- **Started:** 2027-01-01T12:56+08:00 (approx.)
- **Completed:** 2027-01-01T13:17+08:00
- **Tasks:** 2/2
- **Files modified:** 0 repository files (read-only verification plan; only this SUMMARY written)
- **Commits:** 0 — `HEAD` `0b1597ca003c99954645c2e501b9c36da4ba5c45` unchanged; `git diff --cached --name-only` empty
- **Final binary SHA-256:** `3875c58043a98121b2baf953e5903b86004c94dea6efbb1850040864bf3661ba` (`packages/desktop/target/debug/opencode-desktop.exe`)

## Accomplishments

- **Task 1** — final static gates, code audits, manual untracked check and Story full matrix all passed on the final uncommitted tree without editing any repository file.
- **Task 2** — bounded isolated real-host synthetic observation on the final binary completed in a fresh `p9-gate-run-*` sandbox with 12 scratch server sessions, clean inspect quit exit codes `[0,0,0]`, verified-PID server stop and sandbox deletion; sanitized result recorded 15 observed booleans all true and `lift_real_host_not_observed`.
- All external Phase 9 temp artifacts (`p9-story-base`, `p9-verify`, any `p9-story-run-*`/`p9-gate-run-*`) removed before the final gate; unrelated temp dirs untouched.
- Repository hygiene verified: tracked diff under `packages/desktop` exactly the 10 allowed Wave 1–3 files, untracked production `.rs` list exactly `features/workspace-registry/src/waterline.rs`, staged diff empty, HEAD unchanged, zero git mutations by this plan.

## Actual line counts vs budgets

| File | Raw lines | Target | Hard cap |
|---|---:|---:|---:|
| `features/workspace-registry/src/waterline.rs` (untracked new file) | 370 | 560 | 760 |
| `features/workspace-registry/src/view.rs` | 624 | 700 | 760 |
| `features/workspace-registry/src/actions.rs` | 737 | 760 | 760 |
| `features/workspace-registry/src/state.rs` | 524 | — | 600 |
| `features/workspace-registry/src/lib.rs` | 559 | — | 620 |
| `features/workspace-registry/src/row_view.rs` | 147 | — | 180 |
| `features/workspace-registry/src/sessions.rs` | 492 | — | 520 |
| `apps/desktop/src/stories/shell/workspace_registry.rs` | 699 | — | 720 |
| `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | 504 | — | 520 |

## Task Commits

No commits were made (plan + global AGENTS.md prohibit `git add`/`git commit`):

1. **Task 1: Run full Windows static gates, code audit, manual untracked check and Story full matrix on final binary** — read-only verification (no repository edits)
2. **Task 2: Real-host synthetic observation attempt, cleanup of all p9-* temp artifacts and final repo hygiene gate** — external-temp harness only (no repository edits)

**HEAD:** `0b1597ca003c99954645c2e501b9c36da4ba5c45` (unchanged; `git diff --cached --name-only` empty)

## Files Created/Modified

- No repository source, Story, locale, planning/historical file was edited or created by 09-04 except this `09-04-SUMMARY.md` (not committed).
- External temp artifacts created/used during verification and then deleted before the final gate: `T/p9-verify/{p09_final_audit.cjs,p09_manual_untracked.cjs,run_p9_real_host.mjs,p09_real_host_result.json,quit_pipe.cjs}` (+ retained 09-03 `p09_story_base.cjs`, `p09_story_audit.cjs`, `p09_story_v9.cjs`, `T/p9-story-base/*`), and `T/p9-gate-run-*` sandboxes. Confirmed none remain under `T`.

---

## [Build/check]

Final tree commands (from `packages/desktop` cwd, serial, `--offline`):

- `cargo check -p opencode-feature-workspace-registry --offline` — exit 0 (`Finished dev profile ... in 0.85s`)
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` — exit 0 (`Finished ... in 0.88s`, zero diagnostics)
- `cargo check -p opencode-desktop --offline` — exit 0 (`Finished ... in 1.21s`; only pre-existing unrelated warnings: session-view recall, opencode-plugin-runtime deprecated atomic, timeline-extras visibility, 16 pre-existing desktop warnings)
- `cargo build -p opencode-desktop --offline` — exit 0 (`Finished ... in 1.10s`; same pre-existing unrelated warnings only); final binary SHA-256 `3875c58043a98121b2baf953e5903b86004c94dea6efbb1850040864bf3661ba`
- `pwsh -NoProfile -File scripts/guardrails.ps1` — exit 0, output contains `guardrails: ok (14/14 passed in 7.3s)`; arch check `0 files >800 in desktop/features/crates, 0 crate::* wildcards, 93/94 effective App fields`; tables check ok; cursor allow-list 91 entries/101 calls/0 errors; private strings 1632 files/0 errors; motion-check 253 files ok; text clip 0 errors
- `pwsh -NoProfile -File scripts/web.ps1 -Check` — exit 0; `web clock: 2092 files in 60 crates, no std::time::Instant or SystemTime::now`
- `node --check` on `p09_final_audit.cjs`, `p09_manual_untracked.cjs`, `p09_story_audit.cjs`, `p09_story_v9.cjs`, `run_p9_real_host.mjs` — all exit 0
- `node p09_story_audit.cjs` — `p09-story-audit: OK main_lines=699 v11_lines=504`
- `node p09_final_audit.cjs` — `p09-final-audit formula=ok consumers=ok predicate=ok lifecycle=ok writes=ok keys=ok locale=ok caps={"waterline.rs":370,"view.rs":624,"actions.rs":737,"state.rs":524,"lib.rs":559,"row_view.rs":147,"sessions.rs":492,"main Story":699,"v11.rs":504}` then `p09-final-audit: OK`
- `node p09_manual_untracked.cjs` — `packages/desktop/features/workspace-registry/src/waterline.rs: 370 raw lines`, `waterline-family scan: waterline.rs`, `manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)`
- Task 1 verbatim PowerShell gate: all genuine checks (scripts, baseline meta flags `--size 1280x2400`, tall-stage checks present, cargo checks/build, guardrails 14/14, web clock marker, story audit/final audit/manual untracked, Story full, scratch cleanup) passed; failed only at the known pre-existing `gitq` PowerShell harness step (`fatal: ambiguous argument 'packages/desktop'`). Minimal harness adaptation (`git -C $R` + quoted `'--'`) exited 0 including tracked diff = 10 allowed files, untracked = `waterline.rs`, forbidden surfaces unchanged, staged empty, HEAD unchanged.
- Task 2 verbatim PowerShell gate: failed at a pre-existing PowerShell case-insensitive variable collision (`$d` tracked-diff array overwrote `$D` desktop path before `Join-Path $D`); minimal harness adaptation (rename `$d` to `$trackedDiff`) exited 0. No check was weakened or skipped.
- Hygiene confirmation: zero `p9-*` dirs/files remain under `T`; `git diff --name-only -- packages/desktop` exactly the 10 allowed files; `git ls-files --others --exclude-standard -- packages/desktop` exactly `packages/desktop/features/workspace-registry/src/waterline.rs`; `git diff --cached --name-only` empty; HEAD `0b1597ca003c99954645c2e501b9c36da4ba5c45`.

## [Code audit]

Produced by read-only `p09_final_audit.cjs` + `p09_manual_untracked.cjs` (all checks passed; no `#[allow(dead_code)]`, `#[test]`, `cfg(test)`, `use crate::*`, `std::time::Instant`, `SystemTime` in any of the 11 touched production paths):

| Area | Audit result |
|---|---|
| Formula / boundary | `BASE_ROWS: usize = 5`, `MORE_STEP: usize = 5`, `LIFT_LIMIT: usize = crate::project::SESSION_LIMIT` (=50, `project.rs` `SESSION_LIMIT: usize = 50`); `effective = total.min(BASE_ROWS.max(stored).max(auto_high).max(required))`; `remaining_hidden = total.saturating_sub(effective)`; `next_waterline` base `stored.max(effective).max(auto_high)`, branches `total <= base`, `total - base <= MORE_STEP`, `(base + MORE_STEP).min(total)`; `fold_baseline = BASE_ROWS.max(required_at_fold).max(auto_high)`; `fold_reset` clears `auto_high`/`required`; `required_row` has `index < LIFT_LIMIT` + `Working|Approval|Input` + `selected`; `needs_lift` uses `state.stored.max(state.auto_high).max(BASE_ROWS)`; `apply_lift` sets `auto_high`/`required` only when `needs_lift`; `show_more` compares `next == state.stored` before mutating; `lift` has one `registry_mut()` call, `needs_lift(`/`open_tabs_snapshot(`/`active_session_id(`/`sessions_for(`/`row_open(`, no `stored =`/`tx.`/`scroll_into_view`. `index < 50` boundary (index 49 lifts, index 50 never) verified at Model/Story level only. |
| Slice / consumers | `fn rendered_sessions_for` defined once in `state.rs` (body calls `row_open`, `sessions_for`, `effective`); call counts: `view.rs=2`, `state.rs=1`, `lib.rs=3`, `focus.rs=1` (7 calls + 1 definition); `nav_order`/`unread_uids`/`reveal_uid` contain `rendered_sessions_for` and zero `sessions_for`; `focus_order` contains `rendered_sessions_for` and its only `sessions_for` read is `sessions_for(&scope, &key).len()` Show more gate, session keys pushed only from rendered slice; `reveal_uid` calls `scroll_into_view_in` only in matched branch and returns `false` otherwise. |
| Shared predicate | `fn is_session_selected` defined exactly once across feature src (`row_view.rs`); called by `row_view.rs` (`is_session_selected(session, tabs, s.active_session_id())`) and `waterline.rs`; duplicate raw expression `tab.active && tab.kind == OpenTabKind::Session` count = 1. |
| Lifecycle clears | `lib.rs` hydrate ready path clears `waterlines` immediately beside `sessions.clear()`; `clear_disabled_state` empty-check clear sets `changed = true`; `poll_host_steps` previous-scope block clears; `sessions.rs::session_reconnected` clears `scope_state.waterlines`; `session_event` and `expanded_changed` bodies contain zero `waterline`; `actions.rs::set_expanded_in` keeps `is_unavailable` guard first, `if changed { expanded_changed ... if !expanded { crate::waterline::fold(...) } }` order verified. |
| Write discipline | `waterline.rs` zero `storage_write_json`/`storage_read_json`/`set_scroll_top`/`scroll_into_view`; `set_expanded` occurrences only inside `seed_sessions_for_fixture`; `view.rs` Show more call site and `show_more_row`/`activate_show_more` bodies zero `storage_`/`set_expanded`/`scroll_into_view`; `model.rs` and `to_json` zero `waterline`/`watermark`/`revealed`; no `Show less`/`showLess` in view/waterline/Story; `focus.rs` zero `registry-waterline-more` and `passive_position` contains exact `key.starts_with("registry-row-") || key == "registry-add-folder-row"` unchanged. |
| Keys / focus / locale | `view.rs` exact `more_elem_key` `registry-waterline-more:{dir_key}`, `more_logical_key` `waterline:{dir_key}`, `focus_elem_key` mapping (`waterline:` → `more_elem_key`, else `row_elem_key`); `on_row_key` uses `focus_elem_key(key)` and not `row_elem_key(key)`; `en.json` exactly `rune.registry.showMore.one` = `Show 1 more` and `.other` = `Show {{count}} more`; `zh.json` exactly `.other` = `显示更多 {{count}} 条` (no `.one`); both parse; locale diff exactly the two locale files. |
| Budgets / forbidden surfaces | All line caps pass (table above). Feature `lib.rs` contains `#![forbid(unsafe_code)]`; no `waterline_*.rs` sibling. `git diff --name-only` empty for packages/core, packages/server, packages/protocol, packages/schema, packages/tui, requirement-v2.md/requirement.md, packages/desktop/Cargo.toml, Cargo.lock, session/events/react.rs, shell/tabs/actions.rs, session/events/incoming.rs, stories/shell/mod.rs, stories/order.rs, packages/desktop/scripts, feature model.rs/focus.rs/host.rs/session_cache.rs/availability.rs/scroll.rs/dialog.rs/project.rs/path.rs/status.rs/time.rs, adapter workspace/registry.rs and workspace/registry/probe.rs. Staged diff empty; HEAD unchanged. |

## [Model/Story — persists()==false]

Final-binary Story variant 9 full matrix re-run (`node p09_story_v9.cjs --mode full`, from `packages/desktop`, binary SHA `3875c58043a98121b2baf953e5903b86004c94dea6efbb1850040864bf3661ba`):

- Baseline `meta.flags`: `["--playground","Workspaces/Registry","--size","1280x2400"]`; every variant tree viewport equals `[1280,2400]` and `story-stage` / `playground-stage-1` rect heights equal 2400 within 0.05; before each tap the 430pt preview box `(248,1532.5,720,430)` and tapped Show more rect `(248,1718.5,720,28)` are asserted fully inside the preview box and both clipped stage rects (tap centre `(608,1733)`).
- Default variant 9 (two-run determinism): trace SHA-256 `3ed70bfb0079958c2e1ae9178b14b78e150af04c13ebd7703de554acd93210a4`, non-side tree SHA-256 `19726ecd4060f6828fc3adfefc986ec1fd5525f301d6256a7618e3c2fd5978a5`; initial readout `wl-many(expanded=true total=12 shown=5 remaining=7 stored=0 auto_high=0 required=0 json_waterline=false)`, 5 session rows, Show more `registry-waterline-more:D:/work/wl-many` role button/focusable label+description `Show 7 more`; `'w'` step detail `[0] -> [1]` (one `w`) and `[2]` (two `w`), readout unchanged.
- Pass B (tap 1, two fresh runs equal): readout `wl-many(expanded=true total=12 shown=10 remaining=2 stored=10 auto_high=0 required=0 json_waterline=false)`, 10 rows `ses_p9_wl_00..09`, label `Show 2 more`, `Last operation: none changed: none`; post-tap Show more rect centre `(604,1888)` re-checked contained in preview box and both stage rects before tap 2; trace SHA-256 `9875892e0a4a00afed9caf6fea9a45c70c5515fd51a63aac309d439b6a045f3a`.
- Pass C (tap 2 terminal, two fresh runs equal): readout `wl-many(expanded=true total=12 shown=12 remaining=0 stored=12 auto_high=0 required=0 json_waterline=false)`, 12 rows `ses_p9_wl_00..11`, zero `registry-waterline-more:` elements, still inside `registry-waterline-v11`, `Last operation: none changed: none`; trace SHA-256 `b784fdd1994cb9b6daae1236f7e1236ba432e634bea158808078e8be2a407a27`; tree exposes focused element `registry-row-workspace:D:/work/wl-many` (terminal focus handoff observed; `story_focus_tree_not_observable` not applicable).
- Variants 0..8 non-side trees equal pre-edit baseline at same tall-stage flags (match=true):
  - 0 Empty `8b18126fe9770e3e294e9e87df3f5bede74f8fc849e1ba43591c4937e0b70e72`
  - 1 Lifecycle `af3e5fac274f8fe726c313049f29e6299742cf60865ba175f0185dd3923e0209`
  - 2 Damaged document `97fc2e92a12f981d52d1973bf9fa9e75c3af6dd56fa9896593fcead9f6328c9f`
  - 3 No-op guard `d29fd0fc47feb48c8a7dc572371ab6aad0dc51706080451836cf5f7ae6372136`
  - 4 Sorting, fold and scroll `760899ede6deb54f12b0812b2e2208ecf6d49b63b513a5d5f211d4206e94cf06`
  - 5 Path boundaries `91982be331f27189c8584a366c393a9d197c2cb6e088cc269d17833f37025d30`
  - 6 Status & time `50b99974d7a7d79d96df17a7da6067541687e18c84a370a1c0259446eacd2f5a`
  - 7 Scroll restore & retry `bbc51b458bc0416b89f2e520302c54c7da3dccb4aded84a407b42c9e1056aa1f`
  - 8 Availability `282cc22d97c557ba38365ddbbce7eb033a131dddf67a9ff23adaa52f2ceec1e0`
- `'w'` no-op on variants 0..8 at `--settle --at 1.0`: all match (variant 7 settled SHA `7f5fb6b9a6c7c736d650da36be6ba66a8b6bf0167f430c7671c34d6f49505750`; others equal their baseline hashes).
- Static checks: `main_lines=699` (<=720), `v11_lines=504` (<=520), `forbid_unsafe_code=true`, `waterline_family=false`.
- **Evidence boundary:** in-memory Story fixture only (`persists() == false`); `index=49 -> 50` lift and `index=50` no-lift are proven only at this Model/Story level and never claimed live. Final line: `p09-story-v9-full: OK ... variants_match=9/9`.

## [Real-host — synthetic-attendance]

Bounded isolated sandbox (`T/p9-gate-run-*`) on final binary SHA-256 `3875c58043a98121b2baf953e5903b86004c94dea6efbb1850040864bf3661ba`; fresh `RUNE_DIRS_ROOT`, explicit scratch `OPENCODE_DB` (`opencode.db`), isolated USERPROFILE/APPDATA/LOCALAPPDATA/HOME/TEMP/TMP, ephemeral loopback `opencode serve`, raw Basic token in memory only, desktop launched with `--live --server <loopback> --directory <anchor> --inspect-socket`, clean quit only via inspect `quit {confirm:true}`, verified-PID server stop (`taskkill /T /F`), sandbox deleted, sanitized result JSON (`schema: p9-waterline-real-host-v1`, `attendance: Real-host — synthetic-attendance`, `result_privacy_verified: true`, zero personal paths/tokens).

Prerequisite established: 12 neutral scratch sessions (`ses_p9_rh_00..11`) created through the isolated server API (HTTP 200) for the expanded `wl-many` `workspace-registry.v1` row; client SQLite seeded offline (settings navigation mode registry, `workspace-registry.v1` with `expanded[wl-many]=true`, fixed `updated_at`) and verified by readOnly read before observation.

Observed checks (`observed_checks_pass: true`, `observed_count: 15`, `failed_observed_checks: []`) — all true:

| Observed check | Result |
|---|---|
| `initial_five_session_rows` | true (exactly 5 session row elements in expanded `wl-many`) |
| `initial_show_more_present` | true (`registry-waterline-more:<wl-key>` present) |
| `initial_show_more_label_show_7_more` | true (label `Show 7 more`, remaining count 7) |
| `after_tap1_ten_rows` | true (tap revealed next 5 -> 10 rows) |
| `after_tap1_label_show_2_more` | true (label `Show 2 more`) |
| `after_tap1_client_value_hex_unchanged` | true (offline readOnly client SQLite after 2100 ms settle equals pre-observation seed bytes) |
| `after_tap1_client_updated_at_unchanged` | true (equals seed `updated_at`) |
| `relaunch_expanded_persisted` | true (client `expanded` still has `wl-many: true`) |
| `relaunch_five_rows_again` | true (clean quit + relaunch renders 5 rows again: waterline reset in memory) |
| `relaunch_show_more_label_show_7_more` | true |
| `after_tap2_twelve_rows` | true (second tap reveals tail -> 12 rows) |
| `after_tap2_button_removed` | true (no `registry-waterline-more:` element) |
| `after_tap2_client_value_hex_unchanged` | true (offline readOnly client SQLite after 2100 ms settle equals seed bytes) |
| `after_tap2_client_updated_at_unchanged` | true |
| `observation_completed` | true |

- `not_observed`: `["lift_real_host_not_observed"]` — auto-lift was not drivable in the bounded sandbox (no active model execution status change and no way to select a hidden below-waterline session); the real-host auto-lift zero-write record is left to Phase 12 `ACC-05`.
- Cleanup/process: `quit_exit_codes: [0,0,0]`, `spawned_desktop_pids_gone: true`, `server_pid_gone: true`, `sandbox_deleted: true`, `runner_errors: []`.
- **`index=50` not claimed live:** only Model/Story proves the `index=49 -> 50` lift and `index=50` no-lift boundary; the real-host synthetic run never observed or claimed `index=50`.
- **Human visual/keyboard waterline rows:** `pending (manual/human-attended)`.
- Harness note: client SQLite checks were taken offline (readOnly) after clean quit + 2100 ms settle because mid-run readOnly hit `database is locked`; Tap 1 was observed in Boot 1 with its offline read, and the relaunch reset + two-tap terminal flow with its offline read in Boot 2 using the same sandbox/`RUNE_DIRS_ROOT`. This is harness-only adaptation, not product behavior change.

## Cleanup confirmation

- All `T/p9-*` entries removed before the final gate: `T/p9-story-base`, `T/p9-verify` (including `p09_*` scripts and `p9_real_host_result.json`), and all `T/p9-story-run-*`/`T/p9-gate-run-*` scratch dirs; confirmed `count=0` under `T`.
- Unrelated temp directories under `T` were not touched.
- Final repo state: tracked diff under `packages/desktop` exactly the 10 allowed files (8 Wave 1–2 modified `.rs`/locale files + `workspace_registry.rs` + `v11.rs`), untracked production `.rs` list exactly `packages/desktop/features/workspace-registry/src/waterline.rs`, `git diff --cached --name-only` empty, HEAD `0b1597ca003c99954645c2e501b9c36da4ba5c45`, zero repository edits by 09-04 (`commits: 0`).

## Decisions Made

- Ran all gates on the final uncommitted tree with zero repository edits; recorded `commits: 0`, `plan_head_before`/`plan_head_after` both `0b1597ca003c99954645c2e501b9c36da4ba5c45`, and realized-diff `actuals.tokens: 0`.
- Treated Task 1/Task 2 verbatim PowerShell failures as pre-existing harness-only issues (gitq relative pathspec; `$d`/`$D` case-insensitive collision), applied minimal adaptations with identical checks, and required exit 0 from the adapted gates.
- Recorded honest evidence classes with zero cross-class upgrade; `index=50` Model/Story-only; `lift_real_host_not_observed` recorded instead of over-claiming live auto-lift; human visual/keyboard rows left `pending (manual/human-attended)`.

## Deviations from Plan

### Verification harness adaptations (no repository code or behavior change)

**1. [Rule 3 - Blocking] Task 1 verbatim gate `gitq` harness failure**
- **Found during:** Task 1 automated gate run
- **Issue:** `function gitq { & 'git' @args ... }` with `Set-Location $D` drops/quotes `--` and resolves `packages/desktop` relative to `packages/desktop`, failing with `fatal: ambiguous argument 'packages/desktop'` (same known issue recorded in 09-01/09-02/09-03). All genuine checks before that step passed.
- **Fix:** Ran the same gate checks with harness-only adaptation `git -C $R` and quoted `'--'`; no check weakened or skipped.
- **Files modified:** none (harness-only)
- **Verification:** Adapted Task 1 gate exited 0 (cargo checks/build, guardrails 14/14, web clock marker, story/final/manual audits, Story full, scratch cleanup, 10-file/untracked diff, forbidden surfaces, staged empty, HEAD unchanged).
- **Committed in:** n/a (no commits)

**2. [Rule 3 - Blocking] Task 2 verbatim gate `$d` overwriting `$D` variable**
- **Found during:** Task 2 automated gate run
- **Issue:** PowerShell variable names are case-insensitive; assigning `$d=@(gitq ... diff ...)` overwrote `$D` (desktop path) before `Join-Path $D 'features/workspace-registry/src/...'`, producing a malformed path error independent of repository state.
- **Fix:** Harness-only rename of the tracked-diff array variable to `$trackedDiff`; all checks identical.
- **Files modified:** none (harness-only)
- **Verification:** Adapted Task 2 gate exited 0 (`TASK2-ADAPTED-GATE: PASSED`).
- **Committed in:** n/a (no commits)

**3. [Rule 3 - Blocking] Real-host harness timing/SQLite access adaptations**
- **Found during:** Task 2 real-host `run_p9_real_host.mjs` runs
- **Issue:** (a) reading client SQLite `readOnly` while the desktop was running returned `database is locked` persistently; (b) one synthetic tap did not register when issued before layout/input settled.
- **Fix (external harness only):** performed client SQLite verification offline (readOnly) after clean quit + 2100 ms settle; split Tap 1 into Boot 1 and relaunch + Tap 1/Tap 2 terminal flow into Boot 2 on the same sandbox/`RUNE_DIRS_ROOT` (also strengthening the relaunch reset evidence); added rect-stability wait and bounded tap retry in the harness. Final run: `observed_checks_pass: true`, `failed_observed_checks: []`, `runner_errors: []`.
- **Files modified:** none (external temp harness only; removed during cleanup)
- **Verification:** `p9-real-host: OK`; sanitized result `T/p9-verify/p9_real_host_result.json` (deleted during cleanup; values recorded above).
- **Committed in:** n/a (no commits)

**Total deviations:** 0 code deviations; 3 verification harness adaptations (Rule 3, no repository source changes).
**Impact on plan:** All planned checks executed and passed; real-host evidence includes `lift_real_host_not_observed` honestly and the note that Phase 12 `ACC-05` owns the auto-lift real-host zero-write record.

## Issues Encountered

- Pre-existing PowerShell `gitq` harness limitation (Task 1) and `$D`/`$d` case-insensitive variable collision (Task 2), both resolved with minimal harness-only adaptations.
- Mid-run `database is locked` on client SQLite and one missed synthetic tap in the real-host harness; resolved by offline post-quit readOnly reads after 2100 ms settle, two-boot tap split and rect-stability/retry logic (external harness only).

## User Setup Required

None - no external service configuration required.

## Known Stubs

None.

## Threat Flags

None (no new network/auth/file-access surface in repository code; real-host sandbox was isolated scratch with sanitized, privacy-verified result JSON; all temp artifacts deleted; T-09-16..T-09-20/T-09-SC mitigations verified by final audit, Story full matrix and real-host result).

## Next Phase Readiness

- Phase 9 final tree verified read-only with all static gates green, code audit OK, Story variant 9 full matrix OK at tall stage, and bounded real-host synthetic evidence recorded; all Wave 1–3 changes remain uncommitted (`commits: 0`) on HEAD `0b1597ca003c99954645c2e501b9c36da4ba5c45`.
- `lift_real_host_not_observed` is recorded honestly and Phase 12 `ACC-05` owns the real-host auto-lift/zero-write record; human visual/keyboard waterline rows remain `pending (manual/human-attended)`.
- External temp cleanup complete (`T/p9-*` absent); Phase 10 can proceed on the verified waterline/Show more seams.

---

## Self-Check: PASSED

- Created file exists: `.planning/phases/09-ui-05-show-more/09-04-SUMMARY.md`.
- Final binary SHA-256 bound: `3875c58043a98121b2baf953e5903b86004c94dea6efbb1850040864bf3661ba`.
- HEAD unchanged `0b1597ca003c99954645c2e501b9c36da4ba5c45`; `git diff --cached --name-only` empty; tracked diff under `packages/desktop` exactly 10 allowed files; untracked production `.rs` only `packages/desktop/features/workspace-registry/src/waterline.rs`; zero repository edits by 09-04.
- `T/p9-*` absent (count 0); unrelated temp preserved.
- Evidence classes recorded separately with zero cross-class upgrade; `index=50` Model/Story only; human visual/keyboard rows literally `pending (manual/human-attended)`; `lift_real_host_not_observed` recorded.

---
*Phase: 09-ui-05-show-more*
*Completed: 2027-01-01*
