---
phase: 09-ui-05-show-more
plan: "03"
subsystem: ui
tags: [rune, desktop, workspace-registry, waterline, show-more, story]

# Dependency graph
requires:
  - phase: 09-ui-05-show-more
    plan: "01"
    provides: "waterline.rs pure math/state (WaterlineState, required_row, required_waterline, effective, remaining_hidden, next_waterline, fold_reset, needs_lift, apply_lift, show_more), seed_sessions_for_fixture, ScopeState.waterlines/waterline_for"
  - phase: 09-ui-05-show-more
    plan: "02"
    provides: "show_more_row registry-waterline-more:<dir_key>, activate_show_more, view.rs waterline slice/Show more append/focus_order/on_row_key, en/zh showMore locale keys"
provides:
  - "Workspaces/Registry Story variant 9 (\"Waterline\", 9) with trigger 'w', seeded 12-row wl-many fixture (current host.session_stamp), wl-small collapsed, 6 deterministic pure-trace scenarios and real-view Show more preview"
  - "External temp p9-verify scripts p09_story_base.cjs/p09_story_audit.cjs/p09_story_v9.cjs and retained T/p9-story-base baseline v0..v8 at --size 1280x2400"
affects: [09-04]

# Actuals (#2632) — chars/4 over the 2 changed Story files (not a harness token count)
actuals:
  tokens: 18066
  tasks: 2
  commits: 0
plan_head_before: 0b1597ca003c99954645c2e501b9c36da4ba5c45
plan_head_after: 0b1597ca003c99954645c2e501b9c36da4ba5c45

tech-stack:
  added: []
  patterns:
    - "Append-only Story variant entry/trigger/reset dispatch/panel gate; variants 0..8 VARIANTS/KEYS and Story files untouched outside the 5 exact edits"
    - "Variant-9 fixture seeds Loaded rows through seed_sessions_for_fixture (current host.session_stamp, store.server, row_index, doc.expanded), persists()==false"
    - "Story variant 9 pure trace uses only crate-root waterline helpers on stack-local values with fixed labels/templates"
    - "Tall Story viewport --size 1280x2400 keeps the 430pt preview box and Show more button inside the clipped story-stage/playground-stage-* rect before every scripted tap"

key-files:
  created: []
  modified:
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs

key-decisions:
  - "seed_fixture9 calls existing crate::session_menu::hydrate(s) and crate::session_viewed::poll(s, &mut rune::Tx::default()) before seeding so host.session_stamp captures the stable post-first-frame stamp (MENUS 0->2, VIEWING 0->1); otherwise next-frame flush_loads overwrote seeded rows"
  - "All Story observations run at baseline flags ['--playground','Workspaces/Registry','--size','1280x2400'] (viewport [1280,2400], stage height 2400); tall stage keeps the 430pt preview box and Show more rect inside the clipped stage"
  - "Pass B/C tap coordinates are computed only after asserting preview box and Show more rect containment inside the preview box and both stage rects; taps use exact scripted element centre coordinates"
  - "No git add/commit/checkout/reset/stash, no cargo fmt/rustfmt, no tests, all edits uncommitted (commits: 0)"

patterns-established:
  - "Story variant 9 pure trace covers index 49->50 / index 50 no-lift, status/selection matrix, D-02 fold baseline merged auto_high, Show more +5/tail/boundaries 5/6/10/11, monotonic steady state, JSON without waterline keys"
  - "Story preview clicks Show more through real crate::registry::view -> waterline::activate_show_more/show_more in memory without leaving the Story, focus moves to workspace header on terminal click"

requirements-completed: [WAT-01, WAT-02, WAT-03, WAT-04, WAT-05, WAT-06, WAT-07, WAT-08, WAT-09, WAT-10, WAT-11, WAT-12]

coverage:
  - id: D1
    description: "Append-only Story variant 9 wiring (VARIANTS index 9, 'w' trigger, dispatch/reset/seed/panel gates) and byte-identical variants 0..8 non-side trees vs pre-edit baseline"
    requirement: "WAT-12"
    verification:
      - kind: other
        ref: "p09_story_audit.cjs OK; p09_story_v9.cjs --mode default/full variants 0..8 non-side SHA-256 match baseline"
        status: pass
    human_judgment: false
  - id: D2
    description: "Fixture 9 seeds 12 Loaded sessions for wl-many with current host.session_stamp and survives settle; wl-small collapsed; persists()==false; no storage/network writes"
    requirement: "WAT-01"
    verification:
      - kind: other
        ref: "p09_story_v9 default/full: 5/10/12 session elements, readout total=12, zero registry-empty-wl-many after scripted settle"
        status: pass
    human_judgment: false
  - id: D3
    description: "Six deterministic pure-trace scenarios with exact fixed labels and summary strings"
    requirement: "WAT-02"
    verification:
      - kind: other
        ref: "p09_story_v9 default/full exact 6 scenario lines/summaries and two-run trace SHA-256 3ed70bfb... match"
        status: pass
    human_judgment: false
  - id: D4
    description: "Real-view preview Show more tap flow: 5->10->12 rows, Show 7 more -> Show 2 more -> gone, stays in Story, terminal focus to workspace header"
    requirement: "WAT-05"
    verification:
      - kind: other
        ref: "p09_story_v9 --mode full Pass B/C readouts/rows/labels, containment asserted before each tap, focused=registry-row-workspace:D:/work/wl-many"
        status: pass
    human_judgment: false
  - id: D5
    description: "Real-host synthetic-attendance checks (workspace-registry.v1 value/updated_at unchanged after settle, restart resets waterline and expanded persists) and human visual/keyboard rows"
    requirement: "WAT-12"
    verification: []
    human_judgment: true
    rationale: "Owned by 09-04/Phase 12 (separate evidence classes); no real-host or human-attended claims are made in this plan."

duration: ~45min
completed: 2027-01-01
status: complete
---

# Phase 9 Plan 03: UI-05 Workspaces/Registry Story Variant 9 (Waterline) Summary

**Story variant 9 seeded 12-session waterline fixture with six deterministic pure traces and a real-view Show more click flow proving 5→10→12 rows at a tall 1280x2400 Story stage, with variants 0..8 byte-identical to the pre-edit baseline**

## Performance

- **Duration:** ~45 min
- **Tasks:** 2/2
- **Files modified:** 2 (main Story + `v11.rs`; all edits uncommitted, `commits: 0`)
- **HEAD:** `0b1597ca003c99954645c2e501b9c36da4ba5c45` (`git diff --cached --name-only` empty)

## Accomplishments

- Captured pre-edit baseline `T/p9-story-base/` from binary SHA-256 `28f81e2db702d5b20fb7cf5ce1c3f82f6ebfa8125f7eca0aeeae3f418abfa734` with flags `["--playground","Workspaces/Registry","--size","1280x2400"]` and variant names `[Empty,Lifecycle,Damaged document,No-op guard,Sorting, fold and scroll,Path boundaries,Status & time,Scroll restore & retry,Availability]`, saving `meta.json` + `v0.json`..`v8.json` (each tree viewport `[1280,2400]`, `story-stage`/`playground-stage-1` rect heights 2400).
- Main Story (`workspace_registry.rs`, 699 raw lines <=720) contains exactly the 5 append-only edits:
  - `VARIANTS` appends `("Waterline", 9),` immediately after `("Availability", 8),`; `VARIANTS[0..=8]` unchanged.
  - `KEYS` appends `Trigger::key('w', "Step waterline scenarios", |s, _| v11::advance_waterline(s)),` as the last trigger; existing entries unchanged.
  - Reset dispatch `7 | 8 | 9 => v11::fixture_value(s),`.
  - Post-install `if *s.fixture_run.variant == 9 { v11::seed_fixture9(s); }` immediately after the variant 8 seed line.
  - Panel gate `if *s.fixture_run.variant == 7 || *s.fixture_run.variant == 8 || *s.fixture_run.variant == 9 {`.
  - No new `mod`/`use`; `stories/shell/mod.rs` and `stories/order.rs` unchanged.
- `v11.rs` (504 raw lines <=505 goal / <=520 hard) adds `WL_DEMO_STEP`, `reset9()` (called from `reset` after `reset8()`), first-line variant-9 guards in `fixture_value`/`panel`/`seed_fixture9`/`advance_waterline`, `wl_dirs`/`wl_keys`/`fixture9_value`, `seed_fixture9` (12 `RegistrySession` rows `ses_p9_wl_00..11` for `D:/work/wl-many`, row 0 Working, rows 1..11 Idle, `crate::servers::runtime::active(s).clone()`, `seed_sessions_for_fixture`), pure trace `wl1`..`wl6`, fixed `WL_LABELS`, and `panel9` (outer `registry-waterline-v11`, trace group `registry-waterline-trace`, live preview group `registry-waterline-live-preview`, preview box `registry-waterline-preview-box` height 430 with real `crate::registry::view(s,p)`, exact readout template, safety note).
- External temp verification scripts written under `C:/Users/theso/AppData/Local/Temp/opencode/p9-verify` (retained for 09-04): `p09_story_base.cjs` (done once pre-edit, never recaptured), `p09_story_audit.cjs`, `p09_story_v9.cjs` supporting `--mode default|full`. All `p9-story-run-*` per-run scratch dirs removed; `p9-story-base` and `p9-verify` retained.
- `[Model/Story — persists()==false]` observations (no real-host or human-attended claims):
  - Two independent default Waterline runs: trace SHA-256 `3ed70bfb0079958c2e1ae9178b14b78e150af04c13ebd7703de554acd93210a4`, non-side tree SHA-256 `19726ecd4060f6828fc3adfefc986ec1fd5525f301d6256a7618e3c2fd5978a5`, equal.
  - Initial readout exact `wl-many(expanded=true total=12 shown=5 remaining=7 stored=0 auto_high=0 required=0 json_waterline=false)`; 5 seeded rows `ses_p9_wl_00..04`, Show more `registry-waterline-more:D:/work/wl-many` role button/focusable true/label+description `Show 7 more`/no disabled/height 28; `wl-small` header `registry-row-workspace:D:/work/wl-small` expanded false with no body/session/Show more elements; root Evidence line contains `persists() == false`.
  - `'w'` scripts: detail `[0] -> [1]` (one `w`) and `[2]` (two `w`), readout/rows/button otherwise unchanged; `'w'` in variants 0..8 is a no-op (non-side trees equal).
  - Real-view click Pass A tap `(608,1733)` from Show more rect `(248,1718.5,720,28)` inside preview box `(248,1532.5,720,430)` inside `story-stage`/`playground-stage-1` rects `(201,0,814,2400)`.
  - Pass B script `[{"t":0.6,"type":"tap","x":608,"y":1733}]` → readout `wl-many(expanded=true total=12 shown=10 remaining=2 stored=10 auto_high=0 required=0 json_waterline=false)`, label `Show 2 more`, 10 sessions `ses_p9_wl_00..09`, zero `10..11`, `Last operation: none changed: none`, trace SHA-256 `9875892e0a4a00afed9caf6fea9a45c70c5515fd51a63aac309d439b6a045f3a` (two fresh runs equal); post-tap Show more rect centre `(604,1888)` re-checked contained in box + both stage rects before second tap.
  - Pass C script `[{"t":0.6,"type":"tap","x":608,"y":1733},{"t":1.4,"type":"tap","x":604,"y":1888}]` → readout `wl-many(expanded=true total=12 shown=12 remaining=0 stored=12 auto_high=0 required=0 json_waterline=false)`, zero `registry-waterline-more:` elements, 12 sessions `ses_p9_wl_00..11`, still in `registry-waterline-v11`, trace SHA-256 `b784fdd1994cb9b6daae1236f7e1236ba432e634bea158808078e8be2a407a27` (two fresh runs equal), focused target `registry-row-workspace:D:/work/wl-many` (tree exposes focused boolean; not `story_focus_tree_not_observable`).
  - Exact six scenario lines (source and observed output):
    - `index 49 lifts to 50, index 50 does not (51-row slice) -> index49_required=50 index49_lifts=true index50_required=0 index50_lifts=false selected49_lifts=true selected50_lifts=false`
    - `status and selection lift matrix -> working=true approval=true input=true unread=false failed=false idle=false idle_sel=true failed_sel=true unread_sel=true`
    - `fold baseline merges auto high-water -> fold_merged=12 auto_cleared=true reopen_effective=12 relift_below_baseline=false relift_above=true e_after_above=13 low_baseline=7`
    - `Show more +5, tail reveal-all, boundaries 5/6/10/11 -> total12_e0=5 r0=7 c1=true s1=10 e1=10 r1=2 c2=true s2=12 e2=12 r2=0 c3=false s3=12 | total5_e=5 r=0 button=false | total6_e=5 c=true s=6 | total10_s=10 | total11_c1=true s1=10 c2=true s2=11`
    - `monotonic hold and steady zero mutation -> floor_lift=false steady_floor=true lift6=true e6=6 steady_fall=true e_hold=6 click=true s_after_click=11 a_after_click=6 e_after_click=11 steady_after_click=true lift_at_total=true e_at_total=12`
    - `document JSON has no waterline keys -> keys=entries,expanded,scrollTop,version waterline_keys=false text_has_waterline=false`
- Post-edit binary SHA-256 `3875c58043a98121b2baf953e5903b86004c94dea6efbb1850040864bf3661ba`.

## Variants 0..8 non-side regression (post-edit vs pre-edit baseline at same flags)

| Variant | Non-side SHA-256 (baseline == post-edit) | Match |
|---|---|---|
| 0 Empty | `8b18126fe9770e3e294e9e87df3f5bede74f8fc849e1ba43591c4937e0b70e72` | true |
| 1 Lifecycle | `af3e5fac274f8fe726c313049f29e6299742cf60865ba175f0185dd3923e0209` | true |
| 2 Damaged document | `97fc2e92a12f981d52d1973bf9fa9e75c3af6dd56fa9896593fcead9f6328c9f` | true |
| 3 No-op guard | `d29fd0fc47feb48c8a7dc572371ab6aad0dc51706080451836cf5f7ae6372136` | true |
| 4 Sorting, fold and scroll | `760899ede6deb54f12b0812b2e2208ecf6d49b63b513a5d5f211d4206e94cf06` | true |
| 5 Path boundaries | `91982be331f27189c8584a366c393a9d197c2cb6e088cc269d17833f37025d30` | true |
| 6 Status & time | `50b99974d7a7d79d96df17a7da6067541687e18c84a370a1c0259446eacd2f5a` | true |
| 7 Scroll restore & retry | `bbc51b458bc0416b89f2e520302c54c7da3dccb4aded84a407b42c9e1056aa1f` | true |
| 8 Availability | `282cc22d97c557ba38365ddbbce7eb033a131dddf67a9ff23adaa52f2ceec1e0` | true |

- Variant 7 `'v'` script readout changed to `doc_scrollTop=120.0 ... last_set_changed=true preview_stage=1`; variant 8 `'p'` script readout changed to `Last p step: stage=1` (existing behavior preserved).
- `'w'` script no-op on variants 0..8: non-side arrays equal the default run for that variant (settled default/script run hashes match; variant 7 settled hash `7f5fb6b9a6c7c736d650da36be6ba66a8b6bf0167f430c7671c34d6f49505750`; others equal their baseline hashes). No `registry-waterline-*` element appears in any non-variant-9 tree.

## Task Commits

No commits were made (plan + global AGENTS.md prohibit `git add`/`git commit`):

1. **Task 1: Capture variants 0..8 Story baseline then implement variant 9 wiring, fixture, pure trace and panel** - uncommitted (working tree)
2. **Task 2: Run variant 9 Story click/tap matrix, determinism, reset no-op and variants 0..8 regression gates** - read-only observation (no repository edits)

**HEAD:** `0b1597ca003c99954645c2e501b9c36da4ba5c45` (unchanged; `git diff --cached --name-only` empty)

## Files Created/Modified

- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (699 raw lines) — 5 append-only variant 9 edits.
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (504 raw lines) — variant 9 imports/`WL_DEMO_STEP`/`reset9`/dispatching guards/`fixture9_value`/`seed_fixture9`/`advance_waterline`/`wl1..wl6`/`WL_LABELS`/`panel9`.
- External temp (not repository files, retained for 09-04): `T/p9-story-base/{meta.json,v0.json..v8.json}`, `T/p9-verify/{p09_story_base.cjs,p09_story_audit.cjs,p09_story_v9.cjs}`. `p9-story-run-*` scratch dirs removed (verified none left).
- Tracked diff under `packages/desktop` is exactly the 10 allowed files (8 Wave 1-2 files + these 2 Story files); untracked under `packages/desktop` is only `features/workspace-registry/src/waterline.rs`; `stories/shell/mod.rs`, `stories/order.rs` unchanged.

## Decisions Made

- `seed_fixture9` pre-runs the existing app hydration polls (`crate::session_menu::hydrate(s)`, `crate::session_viewed::poll(s, &mut rune::Tx::default())`) before seeding so `seed_sessions_for_fixture` captures the current stable `host.session_stamp`; this keeps the 12 seeded rows alive past next-frame `flush_loads` in scripted/settled runs.
- `panel9` readout computes `shown` via `effective(12, state.stored, state.auto_high, state.required)`, `remaining` via `remaining_hidden`, expanded via read-only `reg.get(&scope)`, and JSON key check from `doc.to_json()`; never mutates registry/storage.
- Pass B/C tap coordinates are derived only from rects asserted fully contained in the preview box and both stage rects, with the assertion throwing before any tap on failure.
- No `#[allow(dead_code)]`, no wildcard imports, no new deps, no `std::time::Instant`/`SystemTime`, no asserts/panics/unwraps in Story helpers, no `t!` in `v11.rs`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Seeded fixture rows were overwritten by next-frame `flush_loads` in settled/scripted runs**
- **Found during:** Task 1 local variant 9 script probe (`--script` mark/'w' runs)
- **Issue:** Seeding during Story reset captured `host.session_stamp` before the first frame's one-time app hydration polls; `session_menu::poll`/`unread`/`preferences` bumped `session_menu::MENUS` version 0→2 and `session_viewed::poll` bumped `session_viewed::VIEWING` 0→1, so `session_stamp` changed (12658357788396622302 → 13070695818364907286). Next-frame `flush_loads` saw a stale stamp and replaced `wl-many` with empty fixture rows (`registry-empty-D:/work/wl-many`) at t≈1.3, breaking Pass B/C taps and seed-survival evidence.
- **Fix:** In `v11.rs::seed_fixture9` call existing public `crate::session_menu::hydrate(s)` and `crate::session_viewed::poll(s, &mut rune::Tx::default())` before building rows/calling `seed_sessions_for_fixture`, so the current stamp captured matches post-first-frame stable stamp. No changes to feature crates or outside the two Story files.
- **Files modified:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs`
- **Verification:** scripted/default/settled trees keep 5/10/12 seeded session elements and readout `total=12`; zero `registry-empty-D:/work/wl-many`; full Pass B/C and default/full gates exit 0.
- **Committed in:** n/a (no commits)

### Verification harness adaptations (no repository code deviation)

**2. [Rule 3 - Blocking] Plan gate PowerShell `gitq` helper fails independently of code state (same as 09-01/09-02)**
- **Found during:** Task 1 and Task 2 automated gate runs
- **Issue:** The verbatim gate defines `function gitq { & 'git' @args ... }` and calls `gitq diff --name-only -- packages/desktop` after `Set-Location $D` (`packages/desktop`). PowerShell 7 drops/binds `--` to a function and the cwd-relative pathspec fails with `fatal: ambiguous argument 'packages/desktop'`. Both verbatim gates passed all genuine checks (audit, build, default/full observation, scratch cleanup, line caps, static checks) and failed only at this final gitq diff step.
- **Fix:** Ran the identical gate scripts with the minimal harness adaptation `gitq` → `git -C 'D:/01-project/02-opensource/opencode' @args` and quoted `'--'` in gitq calls. Every non-git check and all cargo/node commands ran unchanged and passed.
- **Files modified:** none (harness-only)
- **Verification:** Adapted Task 1 and Task 2 gates exit 0; staged diff empty; HEAD unchanged; tracked diff exactly the 10 allowed files; untracked only `waterline.rs`.
- **Committed in:** n/a (no commits)

**3. [Rule 3 - Blocking] Variant 7 `'w'` no-op non-side comparison requires settled frame on both sides**
- **Found during:** Task 1 default gate run (variant 7 w-noop mismatch)
- **Issue:** Variant 7's preview scroll area `registry-list-content` width is 720 at frame 0 and 712 once the scrollbar settles (≈1.3s); the default frame-0 tree and scripted `last_t+1.0` tree differ only in this settled scrollbar geometry (183 element rect differences, no state/text/ordering differences). Comparing raw frame-0 default vs settled scripted run cannot be equal for this existing variant.
- **Fix:** For the `'w'` no-op check of variants 0..8, ran both the default run and the `'w'` scripted run with `--settle --at 1.0` (same baseline flags plus settle) and compared full non-side element arrays JSON.stringify + SHA-256; baseline regression comparison remains at the exact `meta.flags` (no extra flags). Containment checks for variant-9 taps remain on the baseline flags.
- **Files modified:** none (verification script only)
- **Verification:** All 9 variants' settled default vs settled `'w'` script non-side SHA-256 match; variants 0..8 baseline regression match at exact meta flags.
- **Committed in:** n/a (no commits)

**Total deviations:** 1 auto-fixed (Rule 1) + 2 verification harness adaptations (Rule 3, no code impact).
**Impact on plan:** Seed survival now holds at settle; all intended string/token/line-cap/diff/observation checks executed and passed.

## Verification

### Build/check
- Verbatim Task 1 gate: all genuine checks passed; failed only at the known `gitq` `--`/cwd harness step (`fatal: ambiguous argument 'packages/desktop'`).
- Adapted Task 1 gate (gitq only): exit 0.
- Verbatim Task 2 gate: all genuine checks passed; failed only at the same known `gitq` step.
- Adapted Task 2 gate (gitq only): exit 0.
- `cargo build -p opencode-desktop --offline` from `packages/desktop`: exit 0; only pre-existing unrelated warnings (16 warnings; zero in Story files/`v11.rs`).
- `node --check` on `p09_story_base.cjs`, `p09_story_audit.cjs`, `p09_story_v9.cjs`: pass.
- `node p09_story_audit.cjs`: `p09-story-audit: OK main_lines=699 v11_lines=504`.
- `node p09_story_v9.cjs --mode default`: `p09-story-v9-default: OK trace_sha256=3ed70bfb0079958c2e1ae9178b14b78e150af04c13ebd7703de554acd93210a4 nonSide_sha256=19726ecd4060f6828fc3adfefc986ec1fd5525f301d6256a7618e3c2fd5978a5 variants_match=9/9`.
- `node p09_story_v9.cjs --mode full`: `p09-story-v9-full: OK ... passB_sha256=9875892e0a4a00afed9caf6fea9a45c70c5515fd51a63aac309d439b6a045f3a passC_sha256=b784fdd1994cb9b6daae1236f7e1236ba432e634bea158808078e8be2a407a27 focused=registry-row-workspace:D:/work/wl-many variants_match=9/9`.
- Static checks in full mode: `main_lines=699` (<=720), `v11_lines=504` (<=520/<=505 goal), `forbid_unsafe_code=true`, `waterline_family=false`, zero forbidden tokens/tests/time tokens/`allow(dead_code)` in Story files.

### Evidence class note
- **`[Model/Story — persists()==false]` only:** variant 9 pure trace, seeded fixture preview, Show more tap flow and variants 0..8 regression are in-memory Story observations; `index=50` and fold/monotonic behavior are proven only at Model/Story level, never live.
- **`[Build/check]`:** cargo build, node checks, audit/default/full scripts above.
- No `[Real-host]` or human-attended claims are made; those remain owned by 09-04/Phase 12.

## Issues Encountered
- Variant 9 seed stamp changed once after frame 0 due to app hydration polls; resolved in `v11.rs::seed_fixture9` by running existing `session_menu::hydrate`/`session_viewed::poll` before seeding (Deviation #1).
- PowerShell `gitq` gate harness issue (same as 09-01/09-02), resolved with `git -C` and quoted `'--'` adaptations (Deviation #2).
- Variant 7 scrollbar geometry settles after frame 0; `'w'` no-op comparison uses `--settle --at 1.0` on both default and scripted runs (Deviation #3).

## User Setup Required

None - no external service configuration required.

## Known Stubs
None.

## Threat Flags
None (no new network/auth/file-access surface; variant 9 fixture is `persists() == false`, memory-only; T-09-11..T-09-15/T-09-21/T-09-SC mitigations implemented and verified by audit/default/full scripts).

## Next Phase Readiness
- `T/p9-story-base/{meta.json,v0.json..v8.json}` and `T/p9-verify/{p09_story_base.cjs,p09_story_audit.cjs,p09_story_v9.cjs}` are retained for 09-04; all `p9-story-run-*` scratch dirs removed.
- 09-04 can reuse the variant 9 baseline scripts for its real-host synthetic checks (separate evidence class) and final cleanup of `p9-*`.
- No blockers; all edits intentionally uncommitted (`commits: 0`).

## Self-Check: PASSED
- Files exist and line counts confirmed: `workspace_registry.rs=699`, `v11.rs=504`; main Story diff contains exactly the 5 planned edits; `stories/shell/mod.rs` and `stories/order.rs` unchanged.
- HEAD unchanged `0b1597ca003c99954645c2e501b9c36da4ba5c45`; `git diff --cached --name-only` empty; tracked diff under `packages/desktop` exactly the 10 allowed files; untracked only `features/workspace-registry/src/waterline.rs`; `stories/shell/mod.rs`/`order.rs` unchanged.
- External temp: `T/p9-story-base/{meta.json,v0.json..v8.json}` retained, `T/p9-verify/{p09_story_base.cjs,p09_story_audit.cjs,p09_story_v9.cjs}` retained, zero `T/p9-story-run-*` dirs remain.
- Verification: adapted Task 1/Task 2 gates exit 0; audit/default/full scripts print OK; cargo build exit 0.

---
*Phase: 09-ui-05-show-more*
*Completed: 2027-01-01*
