---
phase: 11-expanded-api-ui
plan: "04"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, maintenance, orphan-expanded, story-variant, fixture]
requires:
  - phase: 11-expanded-api-ui
    provides: "maintenance.rs API (maintenance_ready, orphan_expanded_count, maintenance_generation, clean_orphan_expanded, open_maintenance_dialog, confirm_maintenance), raw_protected_keys + pure orphan helpers from 11-01"
  - phase: 11-expanded-api-ui
    provides: "v11.rs pre-footer compaction 360 raw lines and T/p11-story-base baseline from 11-02"
  - phase: 11-expanded-api-ui
    provides: "dialog::maintenance_card, footer registry-maintain-expanded entry, en/zh maintenance keys from 11-03"
provides:
  - "stories/shell/workspace_registry.rs: VARIANTS append (\"Orphan maintenance\", 11), KEYS append 'j' trigger, reset arm 7|8|9|10|11, seed_fixture11 call, panel gate includes 11; 705 raw lines"
  - "v11.rs variant 11: MAINT_DEMO_STEP/MAINT_LAST_NOTE + reset11, maint_raw cross-platform expanded keys computed via directory_key, fixture11_value/seed_fixture11 (prepare before seed_availability_for_fixture), advance_maintenance real dialog/cleanup calls, m1..m5 pure trace, panel11 with trace + live preview + real maintenance_card; 472 raw lines"
  - "Post-edit desktop build binary SHA-256 7de9bcfb2bfc05fe55d2afa172a17f465b9190769ffcf34336724e41edb661fa; maintenance-story-audit: OK; guardrails 14/14"
affects: [11-05, 11-06]

actuals:
  tokens: 76000
  basis: touched
  tasks: 1
  commits: 0
  plan_head_before: 1d67a967cb51bc663fc967067221d5e117628f5b
  plan_head_after: 1d67a967cb51bc663fc967067221d5e117628f5b

tech-stack:
  added: []
  patterns:
    - "Append-only Story variant wiring: 5 exact edits in workspace_registry.rs, existing variants 0..10 and KEYS byte-identical"
    - "Pure variant 11 trace on in-memory fixture: raw_protected_keys union live entries keys, no asserts/unwrap/expect/panic, Value::to_string byte comparisons, no registry_mut/get_mut"
    - "Cross-platform protection sample key computed with directory_key(raw, platform) (no hardcoded D:/work/win-entry)"
    - "Real-component Story preview: maintenance_card inline + crate::registry::view sidebar on persists()==false fixture"
    - "No git add/commit (commits: 0), no cargo fmt/rustfmt, no tests per global and packages/desktop AGENTS.md"

key-files:
  created: []
  modified:
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs

key-decisions:
  - "No git add/commit; both Story files remain uncommitted in the working tree (commits: 0, HEAD 1d67a967cb51bc663fc967067221d5e117628f5b)"
  - "variant 11 fixture installs through the existing install(s, scope, &value) path so raw_protected is captured before registrable filtering; expected orphan count 3 (gamma, '', relative/path), retained 4"
  - "advance_maintenance cycles MAINT_DEMO_STEP modulo 4: step 1 open_maintenance_dialog, step 2 confirm_maintenance, step 3 clean_orphan_expanded (second run returns 0)"
  - "m5 remove matrix uses explicit directory arguments (beta, '', '   ', 'relative/path', gamma, alpha twice) and does not rely on main Story 'x' twice"
  - "requirements-completed kept [] because ORM-01..ORM-09 are shared across Phase 11 plans and ready-ids reports them blocked until sibling plans finish"
  - "Platform adaptation: macOS bash/Node/cargo from packages/desktop; pwsh not installed and not claimed"

patterns-established:
  - "Variant N Story addition: dispatch-first fixture_value/panel guards, variant-guarded seed/advance, reset11 thread_local hygiene"
  - "Trace evidence printed from real feature/API computations as retained/orphan/byte-equivalence/remove-matrix labels with persists()==false wording"
  - "Build + static audit + line-budget evidence recorded separately as [Build/check] and [Code audit] with commits: 0"

requirements-completed: []

coverage:
  - id: D1
    description: "Main Story append-only variant 11 wiring (VARIANTS, 'j' trigger, reset fixture arm, seed_fixture11 call, panel gate) with 705 raw lines and no mod/use changes"
    requirement: "ORM-07"
    verification:
      - kind: other
        ref: "packages/desktop: rg static checks on workspace_registry.rs (5 exact edits); cargo build -p opencode-desktop --offline exit 0; maintenance-story-audit: OK; bash scripts/guardrails.sh 14/14"
        status: pass
    human_judgment: true
    rationale: "No automated tests under packages/desktop; append-only wiring/line budget proven statically. Variant 0..10 Story observation and variant 11 tree/readout matrix are executed in Plan 11-05; human-attended UIA remains pending (manual/human-attended)."
  - id: D2
    description: "v11.rs variant 11 fixture, cross-platform raw record, seed order, pure m1..m5 trace, advance_maintenance live steps and panel11 trace/preview/maintenance_card with exact labels and safety text"
    requirement: "ORM-01"
    verification:
      - kind: other
        ref: "packages/desktop: node maintenance-story-audit -> maintenance-story-audit: OK (prepare before seed, panel forbidden token scan, maintenance_card present); cargo build -p opencode-desktop --offline exit 0; v11.rs 472 <= 520"
        status: pass
    human_judgment: true
    rationale: "Static audit and build prove symbols, guards, order and panel token constraints; the Story runtime observation matrix (variant 11 readouts and variants 0..10 regression) is Plan 11-05, and real-host/human-attended behavior remains pending by contract."
---

# Phase 11 Plan 04: Orphan maintenance Story variant 11 Summary

**Appended `Workspaces/Registry` variant 11 `("Orphan maintenance", 11)` with trigger `'j'`, deterministic pure trace over Definition A retention/orphan/byte-equivalence/remove-no-op matrices, an in-memory `persists() == false` cross-platform fixture, and live preview of the real footer entry and `maintenance_card`**

## Performance

- **Duration:** ~5 min (single sequential execution)
- **Started:** 2027-01-01T19:13Z (Phase 11 execution)
- **Completed:** 2027-01-01T19:18Z
- **Tasks:** 1/1
- **Files modified:** 2 (Story main + `v11.rs`)
- **Commits:** 0 (per project AGENTS.md)
- **HEAD:** `1d67a967cb51bc663fc967067221d5e117628f5b` (unchanged)

## Accomplishments

- Main Story append-only edits (5): appended `("Orphan maintenance", 11),` to `VARIANTS`, appended `Trigger::key('j', "Run orphan maintenance scenarios", |s, _| v11::advance_maintenance(s)),` to `KEYS`, extended fixture match arm to `7 | 8 | 9 | 10 | 11 => v11::fixture_value(s),`, added `if *s.fixture_run.variant == 11 { v11::seed_fixture11(s); }` after `seed_fixture10`, extended the panel gate with `|| *s.fixture_run.variant == 11`; 702 → 705 raw lines (≤ 720), no new `mod`/`use`, `Evidence` line unchanged.
- `v11.rs`: added `MAINT_DEMO_STEP`/`MAINT_LAST_NOTE` thread locals cleared by `reset11()` (called from existing `reset`), first-line variant 11 dispatch in `fixture_value`/`panel`, `maint_alpha`/`maint_beta`/`maint_unav`/`maint_gamma`/`maint_cross_raw`/`maint_raw` computing every `expanded` key with `directory_key(raw, platform)` (POSIX raw `D:\work\win-entry` / Win32 raw `/work/posix-entry`, no literal `D:/work/win-entry`), `fixture11_value`, `seed_fixture11` (`prepare(s, 0.0)` before `seed_availability_for_fixture`), `advance_maintenance` (modulo-4 steps invoking real `open_maintenance_dialog`/`confirm_maintenance`/`clean_orphan_expanded`), pure `m1`..`m5`, and `panel11` rendering the trace, live readout, `crate::registry::view` sidebar preview (`h(240.0)`), conditional real `dialog::maintenance_card` and exact safety text.
- Expected classification proven by the fixture: retained keys 4 (`alpha`, `beta` removedAt 30, `unav` unavailable, cross-platform computed key), orphan keys 3 (`gamma`, `""`, `relative/path`), count 3 → second run 0 with `changed=false`; ordinary `remove` matrix keeps orphan keys intact and deletes only alpha's own key on first success.
- `v11.rs` 360 → 472 raw lines (≤ 520); no new module files; `stories/shell/mod.rs`, `stories/order.rs` untouched.

## Task Results

1. **Task 1: Append variant 11 fixture, pure trace, live preview and main Story append-only wiring** — implemented both Story files, build green, `maintenance-story-audit: OK`, static forbidden-token/line-budget checks green.

## [Build/check]

Run from `packages/desktop`:

- `cargo build -p opencode-desktop --offline` → `Finished dev profile [unoptimized + debuginfo] target(s) in 26.09s` exit 0 (15 pre-existing unrelated warnings, none in touched files)
- Post-edit binary SHA-256: `target/debug/opencode-desktop` = `7de9bcfb2bfc05fe55d2afa172a17f465b9190769ffcf34336724e41edb661fa`
- `node -e '...maintenance-story-audit...'` → `maintenance-story-audit: OK` (prepare before seed_availability_for_fixture, panel forbidden-token regex clean, `maintenance_card` present)
- `test "$(awk END{print NR} workspace_registry.rs)" -le 720` and `-le 520` for v11.rs → `LINES_OK` (705 / 472)
- `bash scripts/guardrails.sh` → `guardrails: ok (14/14 passed in 0.4s)` exit 0 (includes tables check, cursor allow-list 91 entries/0 errors, text clip 0 errors, private strings 0 errors)
- **Platform note:** macOS checkout has no `pwsh`; bash/Node/cargo equivalents were run from `packages/desktop`. `pwsh` was not run and is not claimed.

## [Code audit]

- **Raw line counts vs budgets:** `workspace_registry.rs` 705 / 720; `v11.rs` 472 / 520; both within hard budgets. No `cargo fmt`/`rustfmt` run.
- **Append-only main Story wiring:** the 5 exact edits confirmed (`rg` checks pass); existing `VARIANTS[0..=10]`, existing `KEYS` entries, `stories/shell/mod.rs`, `stories/order.rs`, the single `Workspaces/Registry` registration and the `Evidence` text untouched; no new `mod`/`use`.
- **Variant 11 symbols/guards:** `MAINT_DEMO_STEP`, `MAINT_LAST_NOTE`, `fn reset11(`, `reset11();`, `fn maint_raw(`, `fn fixture11_value(`, `pub(super) fn seed_fixture11(`, `pub(super) fn advance_maintenance(`, `fn m1(`..`fn m5(`, `fn panel11(` (last function); `if *s.fixture_run.variant != 11 { return; }` on seed/advance; `if *s.fixture_run.variant == 11 { return fixture11_value(s); }` and `... return panel11(s, p); }` dispatch-first; `reset11();` appended in existing `reset`.
- **Fixture/Definition A facts:** `maint_raw` computes `alpha`/`beta`/`unav`/`gamma`/cross keys via `directory_key(raw, platform)`; `empty_key = directory_key("", platform)` and `relative_key = directory_key("relative/path", platform)`; raw entries include visible `alpha` (order 0, createdAt 10), removed `beta` (removedAt 30, order 1, createdAt 20), visible `unav` (order 2, createdAt 30), cross raw record (order 3, createdAt 40; POSIX `D:\work\win-entry`, Win32 `/work/posix-entry`), `scrollTop: 12`, 7 true `expanded` keys; `m1` protects raw∪live and reports count 3; `m2` reports `raw_protected_contains_cross=true doc_entries_contains_cross=false expanded_kept=true`; `m3` reports `removed=3` with `entries`/`scrollTop`/`version` byte-identical via `Value::to_string`; `m4` reports `count=0 removed=0 byte_identical=true`; `m5` reports `t=false b=false g=false x1=true x2=false orphan_keys_intact=true entries_unchanged_on_repeat=true` using explicit directory arguments.
- **Seed order:** `seed_fixture11` guard first, then `prepare(s, 0.0)` before `seed_availability_for_fixture(..., vec![(unav_key, RowAvailability::Unavailable)])`, then `reset11()`; variant dispatch installs through main Story `install(s, scope, &value)`.
- **Advance/preview:** `advance_maintenance` step 1 `open_maintenance_dialog(s, &scope, generation, Some("registry-maintain-expanded".to_owned()), &mut tx)`, step 2 `confirm_maintenance(s, &mut tx)`, step 3 `clean_orphan_expanded(s, &scope, generation)`, note in `MAINT_LAST_NOTE`; `panel11` root `registry-maintenance-v11`, trace group `registry-maintenance-trace` with exact label/title and five `label -> summary` rows plus `Orphan maintenance detail [{idx}]`; preview group `registry-maintenance-live-preview` with exact label/title, live readout (`orphans`, `ready`, `dialog_open`, `expanded_keys`, `visible_rows`, `scroll_top`, `last_note`), `registry-maintenance-preview-box` (`h(240.0)`, real `crate::registry::view`), conditional `registry-maintenance-dialog-preview` with real `dialog::maintenance_card` (no `role("dialog")`), and exact safety text; panel text uses only `p.text`/`p.muted`/`p.faint` with `.wrap().w_full()`.
- **Forbidden tokens:** zero matches in `v11.rs` for `#[test|cfg(test|use crate::*|#[allow(dead_code)]|std::time::Instant|SystemTime|registry_mut|get_mut|.cursor(|.link(|.selectable(|unwrap(|expect(|panic!|unreachable!|assert!|assert_eq!|t!(`; zero matches in main Story for test attrs/wildcards/allow(dead_code)/Instant/SystemTime; panel11 slice clean of `.font(`, `.mono()`, `.single_line()`, `.truncate_fade()`, `.clip_soft(0.0)`, `.selectable(`, `.focusable(true)`, `role("dialog")`.
- **Edge probe accounting:** the 25 flagged assumptions remain as surfaced in 11-01 (16) and 11-03 (9); this plan adds fixture/preview only and upgrades none to a plain truth.

## [UI]

- Covered UI considerations: E4 empty (trace/readout render on first frame; zero-orphan state after first run and second-run `changed=false`), loading (synchronous `Phase::Ready` in-memory fixture), error (remove no-op matrix renders `changed=false` and byte-identical lines, no Toast/panic), populated (retained vs removed keys, pre-registrable sample, byte-equivalent summary, second run, remove matrix, sidebar preview, real `maintenance_card`), overflow (root `w(760.0)` unchanged; `.wrap().w_full()`; preview `h(240.0)`), zero-one-many (3 orphans then 0 with `changed=false`), long-text (default `BODY` 13/440/lh20, no `.mono()`/truncation).
- Backstop row remains held-out/manual: E4 partial (`--tree` readout inspection) is recorded as a backstop item and is not claimed as human-attended or automated evidence.

## Repo diff confirmation

- Tracked modifications added by this plan: `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (+3 net lines relative to pre-plan working tree; 702 → 705) and `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (360 → 472; pre-plan uncommitted compaction from 11-02 remains part of the same working-tree diff vs HEAD).
- Pre-existing uncommitted Phase 10 and plans 11-01..11-03 changes preserved untouched.
- No new repository files; no tests; no dependencies/`Cargo.toml`/`Cargo.lock` edits; `stories/mod.rs` and `stories/order.rs` untouched.
- `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` unchanged; zero `git add`/`git commit`; `commits: 0`.

## Deviations from Plan

- None affecting behavior. Note: the plan's expected main Story length was 705 (702 + 3) which matches; the pre-plan working tree already contained the uncommitted `v11.rs` compaction from 11-02, so `v11.rs` measured 360 before this plan (not 450) and 472 after.
- **Shared requirements not marked complete:** `requirements.ready-ids` reports ORM-01..ORM-09 blocked (shared across Phase 11 plans 11-01..11-06), so `requirements-completed: []` and no `requirements.mark-complete` was run.
- **`commits: 0`:** per plan output and global AGENTS.md, no task or metadata commits were made.

## Issues Encountered

- None blocking. No checkpoint reached; no auth gate; no package installation; no auto-fix iterations needed.

## Next Phase Readiness

- Ready for Plan 11-05 (Story observation matrix + variants 0..10 regression: variant 11 readouts and footer delta on variants 7..10 previews; `T/p11-story-base/*` pre-UI baseline consumed read-only) and Plan 11-06 (cleanup + final guards).
- Variant 11 fixture/trace/preview compiles and the desktop binary builds; `maintenance-story-audit` and guardrails pass.

---

*Phase: 11-expanded-api-ui*
*Completed: 2027-01-02*

## Self-Check: PASSED

- Both touched files exist: `workspace_registry.rs` (705 raw lines), `v11.rs` (472 raw lines); `11-04-SUMMARY.md` exists.
- `uat.classify-coverage` returned `missing_block: false`, `errors: []`, `total: 2` (D1/D2 both `human_judgment: true` with rationale).
- `cargo build -p opencode-desktop --offline` exit 0; `maintenance-story-audit: OK`; `bash scripts/guardrails.sh` 14/14.
- `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; `commits: 0`; no git add/commit performed.
