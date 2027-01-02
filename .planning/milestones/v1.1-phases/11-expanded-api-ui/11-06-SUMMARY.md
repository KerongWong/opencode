---
phase: 11-expanded-api-ui
plan: "06"
subsystem: verification
tags: [rust, rune-desktop, workspace-registry, maintenance, orphan-expanded, gates, code-audit, story, real-host, cleanup]
requires:
  - phase: 11-expanded-api-ui
    provides: "11-01..11-05 production paths (maintenance.rs, model/state/lib/view/dialog/project.rs, adapter registry.rs, en/zh locales, Story variant 11) and the pre-existing uncommitted working tree"
provides:
  - "Final-tree macOS static gates on packages/desktop: feature cargo check + clippy -D warnings (0 warnings), desktop cargo check/build, bash scripts/guardrails.sh 14/14, wasm32 opencode-web check, bun scripts/web-clock.ts clock marker"
  - "Final desktop binary target/debug/opencode-desktop SHA-256 3e5c79499c12d4d42257e7f2cfbfaeca8e4b5853aa244f142f0f11da4d10c20a (rebuilt after the pre-existing 'press z' hint edit)"
  - "p11_final_audit.cjs (ORM-01..ORM-09 / DC-10 / DC-20 / DC-21 code audit + 18 protected-file SHA-256 + line budgets + Story variant 11) -> p11-final-audit: OK"
  - "p11_manual_untracked.cjs -> manual-untracked-check: OK (untracked .rs exactly add_open.rs + maintenance.rs)"
  - "Story variant 11 full matrix on the final binary -> p11-story-v11-default: OK and p11-story-v11-full: OK"
  - "Bounded isolated real-host synthetic observation -> p11_real_host_result.json: prerequisites_established=true, observed_count=29, observed_checks_pass=true, failed_observed_checks=[], not_observed=[], computed result_privacy_verified=true; --scan-only OK"
  - "All Phase 11 external temp artifacts (T/p11-verify, T/p11-story-base, T/p11-gate-run-*) removed; T empty; no sandbox PIDs; final repo hygiene unchanged and uncommitted (commits: 0, HEAD 1d67a967cb51bc663fc967067221d5e117628f5b)"
affects: [12-bounded-evaluations]

actuals:
  tokens: 72000
  basis: touched
  tasks: 2
  commits: 0
  plan_head_before: 1d67a967cb51bc663fc967067221d5e117628f5b
  plan_head_after: 1d67a967cb51bc663fc967067221d5e117628f5b

tech-stack:
  added: []
  patterns:
    - "Read-only final gates on the built tree with external-temp CommonJS audit scripts under T/p11-verify; zero repository edits in this plan"
    - "Final binary SHA-256 bound across the static gates, Story matrix and real-host sandbox result"
    - "Isolated real-host synthetic-attendance sandbox under T/p11-gate-run-*: fresh RUNE_DIRS_ROOT/HOME/XDG/TMPDIR, scratch OPENCODE_DB opencode serve, ephemeral loopback HTTP proxy injecting a random Basic token, client opencode.sqlite offline seeding, --live --inspect-socket inspect socket, clean quit via inspect quit {confirm:true}"
    - "Computed serialization privacy scan (never hardcoded) for p11_real_host_result.json with --scan-only re-verification before cleanup"
    - "Evidence classes recorded separately: [Build/check], [Code audit], [Model/Story — persists()==false], [Real-host — synthetic-attendance]; zero cross-class upgrades"

key-files:
  created: []
  modified: []
  deleted: []

key-decisions:
  - "No git add/commit; all edits and this SUMMARY stay uncommitted in the working tree (commits: 0, HEAD 1d67a967cb51bc663fc967067221d5e117628f5b, staged diff empty)"
  - "Executed on macOS bash/Node from packages/desktop with --offline; pwsh is absent and was never claimed; bash scripts/guardrails.sh (14/14) and cargo wasm check + bun scripts/web-clock.ts were the accepted equivalents of the PowerShell checks"
  - "Desktop binary rebuilt in this plan after the pre-existing out-of-band v11.rs default hint change 'press j' -> 'press z' (before this plan the 11-05 binary was 952db563...); final binary SHA-256 3e5c79499c12d4d42257e7f2cfbfaeca8e4b5853aa244f142f0f11da4d10c20a"
  - "Real-host observation was fully established (prerequisites_established=true) on the final binary in an isolated sandbox; all 29 observed booleans are true, failed_observed_checks=[], no *_not_observed codes were needed; human UIA/theme/RTL/dialog rows remain pending (manual/human-attended)"
  - "Task 2 <verify> block uses git pathspecs from the packages/desktop cwd which resolve relative to that cwd; the equivalent verified commands used git -C <repo root> for the git assertions and exited 0 (documented under Deviations)"
  - "Platform note on real-host harness: socket path <sandbox>/i.sock and sandbox name p11-gate-run-<epoch-seconds> keep the macOS Unix socket path under the 104-byte sun_path limit"
  - "The plan's real-host 'single write' property is evidenced structurally by the code audit (one storage_write_json gated by removed > 0 && persists) plus one observed updated_at advance and expanded-only document delta; no write-counter instrumentation exists"

requirements-completed: [ORM-01, ORM-02, ORM-03, ORM-04, ORM-05, ORM-06, ORM-07, ORM-08, ORM-09]

coverage:
  - id: D1
    description: "Final-tree macOS static gates and exhaustive ORM-01..ORM-09 / DC-10 / DC-20 / DC-21 code audit on binary 3e5c79499c12d4d42257e7f2cfbfaeca8e4b5853aa244f142f0f11da4d10c20a (feature check + clippy -D warnings, desktop check/build, guardrails 14/14, wasm32 check, web-clock, protected 18 hashes, line caps, manual untracked check)"
    verification:
      - kind: other
        ref: "cargo check -p opencode-feature-workspace-registry --offline; cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings; cargo check -p opencode-desktop --offline; cargo build -p opencode-desktop --offline; bash scripts/guardrails.sh -> 14/14 passed; cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline; bun scripts/web-clock.ts -> no std::time::Instant or SystemTime::now; node p11_final_audit.cjs -> p11-final-audit: OK; node p11_manual_untracked.cjs -> manual-untracked-check: OK"
        status: pass
    human_judgment: false
  - id: D2
    description: "Model/Story variant 11 full matrix re-run on the final binary: deterministic default trace/tree, viewport/geometry, readouts, safety text, scripted open/confirm/second-run/reset, z no-op in variants 0..10, variants 0..6 exact baseline and variants 7..10 single footer delta"
    verification:
      - kind: other
        ref: "node p11_story_audit.cjs -> p11-story-audit: OK; node p11_story_v11.cjs --mode default -> p11-story-v11-default: OK; node p11_story_v11.cjs --mode full -> p11-story-v11-full: OK"
        status: pass
    human_judgment: false
  - id: D3
    description: "Real-host synthetic-attendance observation of orphan maintenance footer/dialog/confirm/cancel/0-orphan/restart/scope-isolation/mode-off behavior in an isolated sandbox, with computed result_privacy_verified=true re-verified by --scan-only"
    verification:
      - kind: other
        ref: "node run_p11_real_host.mjs -> prerequisites_established=true observed_checks_pass=true observed_count=29 failed_observed_checks=[] not_observed=[] cleanup all true; node run_p11_real_host.mjs --scan-only p11_real_host_result.json -> p11-real-host-privacy-scan: OK result_privacy_verified=true"
        status: pass
    human_judgment: false
  - id: D4
    description: "Cleanup of all Phase 11 external temp artifacts and final repository hygiene (17-file tracked diff, 2 untracked .rs, protected hashes, staged empty, HEAD unchanged, commits 0)"
    verification:
      - kind: other
        ref: "find T -maxdepth 1 -type d -name 'p11-*' -> 0; tracked diff exact 17 files; untracked .rs exactly add_open.rs + maintenance.rs; protected-unchanged: OK; git diff --cached --name-only empty; git rev-parse HEAD = 1d67a967cb51bc663fc967067221d5e117628f5b"
        status: pass
    human_judgment: false
  - id: D5
    description: "Human-attended UIA/theme/RTL/dialog/real-host visual acceptance rows remain pending (manual/human-attended)"
    verification: []
    human_judgment: true
    rationale: "This plan's evidence classes are Build/check, Code audit, Model/Story (persists()==false) and Real-host — synthetic-attendance (programmatic inspect + offline SQLite). Human-attended UI acceptance (visible focus ring / theme / RTL / narrow-wrap visuals, human dialog interaction) is neither claimed nor proven by these classes and stays pending (manual/human-attended) for acceptance."

duration: ~28min
completed: 2027-01-02
status: complete
---

# Phase 11 Plan 06: Final gates, orphan maintenance audit, Story re-run, real-host observation and cleanup Summary

**All macOS static gates, the ORM-01..ORM-09 / DC-10 / DC-20 / DC-21 code audit, the manual untracked check, the variant 11 Story matrix and a fully-established isolated real-host synthetic observation pass on the rebuilt final binary (`3e5c7949...`), all Phase 11 temp artifacts are cleaned (T empty), and the repository is left uncommitted with zero edits (`commits: 0`, HEAD `1d67a967...`).**

## Performance

- **Duration:** ~28 min (two verification-only tasks + real-host sandbox development/trials)
- **Started:** 2027-01-02 (Phase 11 Wave 6)
- **Completed:** 2027-01-02
- **Tasks:** 2/2
- **Files modified:** 0 (read-only plan; `files_modified: []`; external temp scripts only)
- **Commits:** 0 (per project AGENTS.md)
- **HEAD:** `1d67a967cb51bc663fc967067221d5e117628f5b` (unchanged; `git diff --cached --name-only` empty)
- **Final binary:** `packages/desktop/target/debug/opencode-desktop` SHA-256 `3e5c79499c12d4d42257e7f2cfbfaeca8e4b5853aa244f142f0f11da4d10c20a` (size 480602032; rebuilt in this plan from the pre-existing working tree after the `press z` hint change; 11-05's binary was `952db563...`)

## Blocker-resolution / pre-existing working-tree context (deviation from plan text)

Before this plan began, the out-of-band blocker resolution from 11-05 had already been applied to the pre-existing uncommitted working tree (this plan edited no repository file):

- `apps/desktop/src/stories/shell/workspace_registry.rs` variant 11 trigger is `'z'` (`Trigger::key('z', ...)`; rune-devtools reserves j/k).
- `v11.rs` safety text uses `Story scripts drive keys z, r, t, b, g, x, e only; ...`.
- The leftover default hint text in `v11.rs` had been changed from `"none (press j to step maintenance scenarios)"` to `"none (press z to step maintenance scenarios)"` (same line count, 472 raw lines).
- Because the 11-05 binary predates the hint edit, `cargo build -p opencode-desktop --offline` was run in this plan; final binary `3e5c7949...` differs from `952db563...` and all Story/real-host evidence below is bound to `3e5c7949...`.

## Accomplishments

- Built the final desktop binary and recorded SHA-256; ran the full macOS gate set (feature check + clippy `-D warnings` zero diagnostics, desktop check/build, guardrails 14/14, wasm32 `opencode-web` check, `bun scripts/web-clock.ts` clock marker).
- Wrote and ran `T/p11-verify/p11_final_audit.cjs` (`p11-final-audit: OK`) covering model/maintenance/state/lib/view/dialog/adapter/i18n/Story facts, the 18 protected-file SHA-256 constants, line budgets and budgets/forbidden tokens; wrote and ran `T/p11-verify/p11_manual_untracked.cjs` (`manual-untracked-check: OK`) proving untracked `.rs` is exactly `add_open.rs` + `maintenance.rs` (add_open hash, maintenance bounds/tokens, no `maintenance_*` sibling, `lib.rs` `#![forbid(unsafe_code)]`).
- Re-ran `T/p11-verify/p11_story_audit.cjs`, `p11_story_v11.cjs --mode default` and `--mode full` on the final binary: static audit OK (705<=720 / 472<=520), default viewport/trace/footer OK, full scripted flow + variants 0..10 `z` no-op + baseline regression OK.
- Authored and ran `T/p11-verify/run_p11_real_host.mjs`: a bounded isolated sandbox under `T/p11-gate-run-<epoch>` with scratch `opencode serve` behind an ephemeral loopback proxy (random in-memory Basic token), seeded client SQLite, isolated HOME/XDG/TMPDIR/RUNE_DIRS_ROOT/OPENCODE_DB, `--live --server <proxy> --directory <anchor> --inspect-socket <sandbox>/i.sock`; observed all listed footer/dialog/confirm/cancel/0-orphan/restart/scope-isolation/mode-off behaviors (29 booleans true), computed `result_privacy_verified=true`, re-verified with `--scan-only`, clean quit via inspect `quit {confirm:true}`, stopped only its own PIDs, removed its sandbox.
- Ran the Task 1 `<verify>` block (exit 0, `TASK1_VERIFY_OK`) and the Task 2 `<verify>` block (exit 0 after the documented `git -C "$ROOT"` cwd fix), cleaned all `T/p11-*` directories (T now empty), confirmed no sandbox processes, exact 17-file tracked diff, 2 untracked `.rs` files, protected hashes unchanged, staged diff empty, HEAD unchanged, `commits: 0`.

## Task Results

1. **Task 1: Run full macOS static gates, exhaustive orphan maintenance code audit, manual untracked check and Story full matrix on final binary** — final build `3e5c7949...`; all gates/audits/Story matrix pass; evidence in `[Build/check]`, `[Code audit]`, `[Model/Story — persists()==false]`; zero repository edits.
2. **Task 2: Real-host synthetic observation attempt, cleanup of all p11-* temp artifacts and final repo hygiene gate** — prerequisites established and all 29 observed booleans true; `p11_real_host_result.json` sanitized with computed `result_privacy_verified=true` and `--scan-only` OK; all `T/p11-*` dirs removed; final hygiene passes; zero commits.

## [Build/check]

Run from `packages/desktop` (macOS; `pwsh` not installed and never claimed; `T=/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode`):

- `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ...` exit 0
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ...` exit 0, 0 clippy diagnostics
- `cargo check -p opencode-desktop --offline` → `Finished dev profile ...` exit 0 (15 pre-existing unrelated warnings, none in touched files)
- `cargo build -p opencode-desktop --offline` → `Finished dev profile [unoptimized + debuginfo] target(s) in 7.85s` exit 0 (1 pre-existing bin warning); `target/debug/opencode-desktop` SHA-256 `3e5c79499c12d4d42257e7f2cfbfaeca8e4b5853aa244f142f0f11da4d10c20a` (Node crypto; size 480602032)
- `bash scripts/guardrails.sh` → `guardrails: ok (14/14 passed in 0.4s)` exit 0 (incl. `tables check: ok`, `cursor allow-list: 91 entries, 101 calls, errors: 0`, `text clip: errors: 0`, `private strings: 1632 files checked, errors: 0`, `motion-check: ok (253 files scanned)`)
- `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` → `Finished dev profile ...` exit 0 (53 pre-existing `opencode-desktop` lib warnings)
- `bun scripts/web-clock.ts` → `web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now` exit 0
- `node --check` on `p11_final_audit.cjs`, `p11_manual_untracked.cjs`, `p11_story_audit.cjs`, `p11_story_v11.cjs`, `run_p11_real_host.mjs` → all exit 0; `T/p11-story-base/meta.json` flags contain `--size 1280x2400` and 11 variant names
- `node T/p11-verify/p11_story_audit.cjs` → `main Story raw lines: 705 (<=720)`, `v11.rs raw lines: 472 (<=520)`, `p11-story-audit: OK`
- `node T/p11-verify/p11_final_audit.cjs` → `p11-final-audit: OK`
- `node T/p11-verify/p11_manual_untracked.cjs` →
  ```
  untracked .rs under packages/desktop:
    packages/desktop/features/workspace-registry/src/add_open.rs
    packages/desktop/features/workspace-registry/src/maintenance.rs
  manual-untracked-check: OK
  ```
- Task 1 `<verify>` automated block (macOS bash/Node) → exit 0, `TASK1_VERIFY_OK` (guardrails `14/14 passed`, story audit/final audit/manual/untrusted OK, story default/full OK, no `p11-story-run-*` scratch, `Cargo.toml`/`Cargo.lock` diff empty, staged diff empty, HEAD unchanged)
- **Platform adaptation:** macOS checkout has no `pwsh`; `bash scripts/guardrails.sh` (canonical macOS equivalent), `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` and `bun scripts/web-clock.ts` (macOS equivalents of `pwsh scripts/web.ps1 -Check`) were run instead. `pwsh` was not run and is not claimed.

## [Code audit]

`T/p11-verify/p11_final_audit.cjs` (`p11-final-audit: OK`) statically audited the final tree (read-only):

- **Definition A protection (ORM-02, DC-20):** `model.rs` `raw_protected_keys` reads raw `entries`, maps `WorkspaceEntry::from_json` → `directory_key`, filters empty keys and never calls `registrable`; `is_orphan_key` is `key.is_empty() || !protected.contains(key)`; `orphan_expanded_count` and `remove_orphan_expanded_keys` share it; removal uses `self.expanded.retain` and returns `before - self.expanded.len()`. `state.rs` has `raw_protected: BTreeSet<String>` with `BTreeSet::new()`; `lib.rs` rebuilds it in `install` plus both persistent `hydrate_scope` decode arms; `raw_protected` never appears on `WorkspaceRegistry`/`to_json`/`PartialEq`.
- **`maintenance.rs` single-word module / single write gate (ORM-05, DC-10):** no `maintenance_*` sibling file; `protected_keys` unions raw + `doc.entries()` keys; `clean_orphan_expanded` order verified (`is_current` → read-only `Phase::Ready` else 0 → `count == 0` early return before any `registry_mut()` → `persists()` and `platform` before borrow → exactly one `registry_mut()` block rechecking `Phase::Ready`, cloning `raw_protected`, calling `remove_orphan_expanded_keys`, no `sync_scroll`/`apply_change`/`commit_candidate`, write tuple only when `removed > 0 && persists` → single `storage_write_json` outside the borrow); no `scopes.values`/`scopes.iter`; `open_maintenance_dialog` guards `is_current` + `maintenance_ready` + count > 0, sets `DialogState::MaintainExpanded`, calls `on_overlay_opened(MAINTAIN_OVERLAY_ID, None)`; `confirm_maintenance` closes without focus before `clean_orphan_expanded`, focuses `workspace_header_key` (fallback `registry-add-folder-empty`), guards `tx.focused()`; `maintenance_ready`/`orphan_expanded_count`/`maintenance_generation` present; `registry_mut(` occurrences ≤3; zero `unwrap(`/`expect(`/`panic!`/`assert!`.
- **DialogState exhaustive helpers (ORM-09):** `MaintainExpanded { scope, generation, return_focus }` (no stored count); all 7 helpers (`scope`, `generation`, `return_focus`, `overlay_id`, `is_open`, `rename_edit`, `rename_edit_mut`) include `MaintainExpanded` with no `_ =>` wildcard; `maintenance_dialog_open` present; `lib.rs` `pub mod maintenance;`, `MAINTAIN_OVERLAY_ID = "dialog.workspace_registry.maintain_expanded"`, six maintenance re-exports + `raw_protected_keys`, `#![forbid(unsafe_code)]`.
- **`04-IN-01` cleanup:** no `with_scroll_top`, no `fn version(`, no `version: String`, no `self.version`; `to_json` still emits `"version": DOCUMENT_VERSION`; `entry_for_key` present; `remove` keeps `registrable`, `entry.removed_at.is_none()`, `self.expanded.remove(&key)` and no orphan/maintenance call; `project.rs` has no `is_visible_row`; `view.rs` `add_folder_row` takes `_s: &H` and no `let _ = s;`.
- **Footer entry (ORM-07, DC-21):** `view.rs` `maintenance_row` has key `registry-maintain-expanded`, exact geometry (`focusable(true)`, `press_on_return()`, `w_full()`, `h(28.0)`, `shrink_by(0.0)`, `px(8.0)`, `gap(8.0)`, `center_y()`, `radius(6.0)`, `focus_inset(p)`, `hover(p.hover)`, `press(p.pressed)`), `ic::RESET` 16pt `p.icon_muted`, UI text tokens (`opencode_ui::style::UI`, `p.muted`, `group_color(p.text)`, `grow(1.0)`, `shrink()`, `min_w(0.0)`, `rune::Direction::Auto`, `truncate_fade()`), conditional `aria_disabled(true)` + `opacity(0.6)` + `not_allowed`, never `.disabled(true)`, no `.cursor(`/`.link(`/`.selectable(`/`hover_group_focus(`/`.mt(6.0)`; on_press rechecks `maintenance_ready` and `orphan_expanded_count` before `open_maintenance_dialog`; single 4-space `content = content.child(maintenance_row::<H>(s, p, &scope, generation));` after `add_folder_row` and before `let scroll_inbox`; `focus_order` excludes `registry-maintain-expanded`; no `registry-maintenance` opaque key in view.rs.
- **Dialog (ORM-09):** `dialog.rs` maintenance slice has `maintenance_card`/`maintenance_view`, `role("dialog")`, `DialogSize::Normal`, `Fit::Content`, `label_static(title)`, `described_by("registry-maintain-desc")`, all 8 `registry-maintain-*` keys, Cancel `.autofocus()`, `ButtonVariant::Contrast` Confirm `.disabled(count == 0)` + `not_allowed`, live `orphan_expanded_count(s, &scope)`, `cancel_dialog`/`confirm_maintenance`, `registry_enabled()` + `MaintainExpanded` guard, no `Danger`/`danger_surface`/`alertdialog`/`p.danger`/`p.warning`/`apply_change`, no `.w/.h/.max_w/.max_h` literal ≥380 and no `_W`/`_H` consts.
- **Adapter third overlay:** `apps/desktop/src/workspace/registry.rs` imports `maintenance_view` and `MAINTAIN_OVERLAY_ID`, registers `OverlayRegistration::<App>::new(MAINTAIN_OVERLAY_ID)` gated by `registry_mode(s)` + `maintenance_dialog_open()`, renders `ACTION_DIALOG` via `maintenance_view(s, p, cx)`, `.above(REMOVE_OVERLAY_ID)`, `with_dismiss(cancel_dialog)`; exactly one `add_close` hook, one `WORKSPACE_REGISTRY` slot registration and one `PROBE_POOL` slot registration (unchanged).
- **i18n:** `rune/en.json` has exactly 10 locked `rune.registry.maintenance.*` keys (values exact), `rune/zh.json` exactly 8 locked keys; plural siblings (`actionCount.one/.other`, `count.one/.other` in en; `.other`-only in zh); locale diff is exactly `rune/en.json` + `rune/zh.json`.
- **Story (ORM-07/11-04 wiring):** main Story has `("Orphan maintenance", 11)`, `'z'` trigger, reset arm `7 | 8 | 9 | 10 | 11 => v11::fixture_value(s),`, exactly one `seed_fixture11` call, panel gate `|| *s.fixture_run.variant == 11`; `v11.rs` has `reset11`, `maint_raw`, `fixture11_value`, `seed_fixture11`, `advance_maintenance`, `panel11`, `directory_key(` usage, cross-platform raw strings, no forbidden `D:/work/win-entry`, safety text `keys z, r, t, b, g, x, e only`, `press z`; `prepare(s, 0.0)` precedes `seed_availability_for_fixture`; main Story 705 ≤720, `v11.rs` 472 ≤520.
- **Protected unchanged hashes (18/18 match):** `actions.rs` `1c98cd...`, `availability.rs` `7f44fe...`, `host.rs` `15d27b...`, `session_cache.rs` `521485...`, `sessions.rs` `90b288...`, `add_open.rs` `31c12d...`, `path.rs` `b0c22b...`, `row_view.rs` `bac56f...`, `scroll.rs` `fb3eb6...`, `focus.rs` `f7ef3a...`, `status.rs` `61a9d9...`, `time.rs` `37b361...`, `waterline.rs` `8d6b43...`, `registry/probe.rs` `c45b81...`, `stories/shell/mod.rs` `0e34a8...`, `stories/order.rs` `f56706...`, `Cargo.toml` `ecd67d...`, `Cargo.lock` `6b43b6...`; task-2 verify block also printed `protected-unchanged: OK`.
- **Raw line counts vs budgets (hard ≤800, targets main Story ≤720 / v11 ≤520 / view ≤760):**

  | File | Raw lines | Budget |
  |------|-----------|--------|
  | `apps/desktop/src/stories/shell/workspace_registry.rs` | 705 | ≤720 |
  | `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | 472 | ≤520 |
  | `features/workspace-registry/src/maintenance.rs` | 182 | ≤800 |
  | `features/workspace-registry/src/model.rs` | 422 | ≤800 |
  | `features/workspace-registry/src/state.rs` | 548 | ≤800 |
  | `features/workspace-registry/src/lib.rs` | 613 | ≤800 |
  | `features/workspace-registry/src/view.rs` | 707 | ≤760 / ≤800 |
  | `features/workspace-registry/src/dialog.rs` | 279 | ≤800 |
  | `features/workspace-registry/src/project.rs` | 49 | ≤800 |
  | `apps/desktop/src/workspace/registry.rs` | 650 | ≤800 |
  | `features/workspace-registry/src/add_open.rs` | 752 | ≤800 |
  | `features/workspace-registry/src/actions.rs` | 738 | ≤800 |
  | `features/workspace-registry/src/availability.rs` | 520 | ≤800 |
  | `features/workspace-registry/src/host.rs` | 194 | ≤800 |
  | `features/workspace-registry/src/session_cache.rs` | 490 | ≤800 |
  | `features/workspace-registry/src/sessions.rs` | 581 | ≤800 |
  | `apps/desktop/src/workspace/registry/probe.rs` | 593 | ≤800 |

- **Edge-probe accounting:** the 25 unresolved spec-less flagged assumptions remain exactly as surfaced in `11-01-PLAN.md` (16) and `11-03-PLAN.md` (9) — 16 + 9 = 25, zero drops, none upgraded to a plain truth or backstop; this verification plan introduces no probe items.

## [Model/Story — persists()==false]

All evidence in this section is **Model/Story evidence only** (`persists() == false`, in-memory fixture); it is never real-host SQLite/localStorage persistence proof, real-host focus proof, or human-attended UI evidence. Re-run on the final binary `3e5c7949...`:

- `node T/p11-verify/p11_story_audit.cjs` → `main Story raw lines: 705 (<=720)`, `v11.rs raw lines: 472 (<=520)`, `p11-story-audit: OK`
- `node T/p11-verify/p11_story_v11.cjs --mode default` →
  - `variant11 default: trace_sha256=6593f75da559577c1fd9824a795bdfc4eb27e5e71739d071d52e00ee0e8f1c40 nonSide_sha256=2d76072c0d247afda56996b1afc49373b04c9e12171275ada1ea4da3b9e5aaf1 runs_equal=true`
  - `variant11 geometry: viewport=[1280,2400] story_stage_h=2400 playground_stages=1 preview_box_h=240 preview_inside=true`
  - `variant11 footer: element=registry-maintain-expanded role=button focusable=true label=Clean 3 unused fold entries disabled=false a11y_disabled=false`
  - `p11-story-v11-default: OK`
- `node T/p11-verify/p11_story_v11.cjs --mode full` → default lines plus:
  - `variant11 confirm: orphans=0 expanded_keys=4 scroll_top=12 footer_disabled=true (element=true a11y=true) entries_unchanged=true label=Clean unused fold entries`
  - `variant11 second_run: last_note=step=3 orphans=0 doc_byte_identical=true footer_disabled=true`
  - `variant11 reset_r: orphans=3 expanded_keys=7 dialog_open=false footer_enabled=true doc_restored=true`
  - `variant7 z no-op: scripted z == scripted mark (equal script times) sha256=07fd965eb2d5bf4b105526bf1d96d562b2ebf5ae66dd5db7ae9170f6e04d7cbf`
  - variants 0..6 exact pre-UI baseline non-side hashes: v0 `d4090150...`, v1 `dfc10136...`, v2 `75daa164...`, v3 `20d90ff2...`, v4 `57106cf8...`, v5 `7e95c9d7...`, v6 `1f81dab2...` (7/7 MATCH)
  - variants 7..10 footer delta: `added=3 removed=0 geometry_rect_only=4` (v7) / `2` (v8, v9, v10), label `Clean unused fold entries`, disabled=true; `variants 0..10 z no-op: 11/11 (variant 7 scripted-vs-scripted)`; `variants baseline: 0..6 exact 7/7; 7..10 footer delta 4/4 (added=3 removed=0)`
  - `p11-story-v11-full: OK`
- Note: the default non-side hash changed from 11-05's `b1deb49b...` to `2d76072c...` because the pre-existing `v11.rs` hint text changed from `press j` to `press z`. The `trace_sha256` is unchanged.

## [Real-host — synthetic-attendance]

- **Evidence class:** `Real-host — synthetic-attendance` (programmatic inspect socket + offline SQLite in an isolated sandbox; never human-attended, never upgraded).
- **Harness:** `T/p11-verify/run_p11_real_host.mjs` (Node built-ins only; `--scan-only` mode supported). On the final binary SHA-256 `3e5c79499c12d4d42257e7f2cfbfaeca8e4b5853aa244f142f0f11da4d10c20a`.
- **Sandbox/isolation:** fresh `T/p11-gate-run-<epoch>`; isolated `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME`, `TMPDIR`, `RUNE_DIRS_ROOT` under the sandbox; neutral dirs `wm-alpha`, `wm-beta`, `wm-gamma`, `wm-orphan-gamma`, `anchor`; scratch `opencode serve` v2.7.0 with `OPENCODE_DB` scratch sqlite and a random in-memory Basic token; ephemeral loopback `127.0.0.1:0` HTTP/SSE forwarder adding `Authorization: Basic ...`; desktop launched `--live --server <proxy> --directory <anchor> --inspect-socket <sandbox>/i.sock --inspect-background`; clean quit only via inspect `quit {confirm:true}` (exit 0); only the sandbox server PID stopped and ESRCH-checked; sandbox deleted.
- **Seeded client state:** `opencode.global.dat` rows `settings.v3 = {"navigation":{"mode":"registry"}}`; `workspace-registry.v1` baseline doc with 3 entries (`wm-alpha` visible, `wm-beta` removedAt 30, `wm-gamma` visible), `scrollTop: 12`, `version: "workspace-registry.v1"`, `expanded` = 3 retained keys + orphan keys `wm-orphan-gamma` (unmatched absolute path), `""`, `relative/path`; distinct non-local scope key `http://neighbor.invalid:4096\u0000workspace-registry.v1` with the identical document; boot record cleared + `application_id=0` before each seeded launch (one initial bootstrap launch creates the client SQLite schema before offline seeding).
- **Result JSON (`T/p11-verify/p11_real_host_result.json`):** `schema: p11-maintenance-real-host-v1`, `attendance: Real-host — synthetic-attendance`, `prerequisites_established: true`, `observed_checks_pass: true`, `observed_count: 29`, `failed_observed_checks: []`, `not_observed: []`, `result_privacy_verified: true`, `cleanup: {desktop_clean_quit: true, server_stopped: true, sandbox_removed: true, spawned_pids_gone: true}`. No `*_not_observed` codes were needed (all prerequisites established; every check observed).
- **Computed privacy flag:** `result_privacy_verified=true` computed from the serialization privacy scan (home dir, sandbox root, token value, temp root, auth markers, non-neutral `ses_` tokens); never hardcoded. Verbatim `--scan-only` output (exit 0, recorded before any temp deletion):
  ```
  p11-real-host-privacy-scan: OK result_privacy_verified=true
  ```
- **Observed booleans (all true; 29/29):**
  - N>0 entry: `n_gt_0_footer_label` (Clean 3 unused fold entries), `n_gt_0_footer_enabled`, `n_gt_0_footer_help` (`3 unused fold entries to clean`)
  - Dialog: `n_gt_0_dialog_opened` (`registry-maintain-dialog` role dialog), `n_gt_0_dialog_count_text` (`3 unused fold entries to clean`), `n_gt_0_dialog_buttons` (Cancel + `Remove unused fold entries`)
  - Cancel/Escape zero write: `cancel_closes_dialog`, `escape_closes_dialog`, `cancel_zero_write` (local `value` bytes and `updated_at` unchanged from baseline after clean quit)
  - Confirm single-write outcome: `confirm_footer_enabled_baseline`, `confirm_dialog_opened`, `confirm_dialog_closed`, `confirm_footer_disabled_after`, `confirm_expanded_only_retained` (expanded keys exactly the 3 retained keys `wm-alpha`/`wm-beta`/`wm-gamma`), `confirm_entries_byte_equivalent` (all entries fields incl. `removedAt`), `confirm_scroll_top_preserved` (12), `confirm_version_preserved`, `confirm_value_changed`, `confirm_updated_at_advanced`
  - Restart persistence + 0-orphan state: `restart_cleanup_survives_footer`, `restart_cleanup_survives` (cleaned document persisted across relaunch), `zero_orphan_footer_disabled`, `zero_orphan_reason_text` (`No orphaned fold entries to clean`), `zero_orphan_no_dialog` (activating the disabled footer does not open `registry-maintain-dialog`), `zero_orphan_zero_write` (`value`/`updated_at` unchanged)
  - Scope isolation: `scope_isolation_unchanged` (non-local scope key value/updated_at byte-identical after local cleanup)
  - Mode off: `mode_off_footer_absent`, `mode_off_registry_sidebar_absent`, `mode_off_zero_write` (registry value/updated_at unchanged)
- **Honesty caveats:** `single write` is evidenced structurally by code audit plus one observed `updated_at` advance and an expanded-only document delta (no write-counter instrumentation exists); synthetic attendance is not human-attended UI/focus/theme/RTL acceptance. Human UIA/theme/RTL/dialog rows stay literally **pending (manual/human-attended)**.

## Cleanup and final repository hygiene

- **Cleanup:** all Phase 11 external temp artifacts removed — `T/p11-verify` (scripts + `p11_real_host_result.json`), `T/p11-story-base`, and the harness sandbox `T/p11-gate-run-*` were deleted; `find T -maxdepth 1 -type d -name 'p11-*'` count = 0; `T` is empty (at cleanup start T contained only `p11-verify` and `p11-story-base`; no pre-existing orchestrator files such as `p11-coverage.json` were present); no unrelated temp was touched; `ps` shows no `opencode-desktop`/`opencode serve` or `p11-gate-run` processes remain.
- **Tracked diff under `packages/desktop` (from repo root): exactly 17 files:**
  `apps/desktop/src/stories/shell/workspace_registry.rs`, `apps/desktop/src/stories/shell/workspace_registry/v11.rs`, `apps/desktop/src/workspace/registry.rs`, `apps/desktop/src/workspace/registry/probe.rs`, `crates/opencode-i18n/locales/rune/en.json`, `crates/opencode-i18n/locales/rune/zh.json`, `features/workspace-registry/src/{actions.rs,availability.rs,dialog.rs,host.rs,lib.rs,model.rs,project.rs,session_cache.rs,sessions.rs,state.rs,view.rs}`.
- **Untracked `.rs`:** exactly `features/workspace-registry/src/add_open.rs` + `features/workspace-registry/src/maintenance.rs`.
- **Protected hashes:** 18/18 unchanged (verified by `p11_final_audit.cjs` and the Task 2 verify block `protected-unchanged: OK`).
- **Forbidden surfaces:** `git diff` empty for `packages/desktop/Cargo.toml`, `packages/desktop/Cargo.lock`, `packages/core`, `packages/protocol`, `packages/server`, `packages/schema`, `packages/tui`, `docs/changes/20261225-workspace-registry-v2-remake`, `packages/desktop/scripts`; feature `lib.rs` keeps `#![forbid(unsafe_code)]`; no `maintenance_*` sibling file; forbidden-token `rg` over the touched paths returns zero matches.
- **State:** staged diff empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; zero git mutations (`commits: 0`); pre-existing uncommitted Phase 10 / 11-01..11-05 working-tree changes preserved untouched.

## Deviations from Plan

1. **Pre-existing out-of-band `'j'` → `'z'` fix and leftover hint:** this plan started with the working tree already carrying the variant 11 trigger `'z'`, the `'z'` safety text, and the default hint changed to `press z` (the 11-05 summary recorded the hint as still saying `press j`). No repository edits were made by this plan; the desktop binary was rebuilt so all 11-06 evidence is bound to the new binary SHA-256 `3e5c79499c12d4d42257e7f2cfbfaeca8e4b5853aa244f142f0f11da4d10c20a` (11-05 binary `952db563...`).
2. **macOS platform adaptation:** `pwsh` is absent; `bash scripts/guardrails.sh` (`14/14 passed`), `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` and `bun scripts/web-clock.ts` (clock marker) were used as the accepted macOS equivalents of `pwsh scripts/guardrails.ps1` / `pwsh scripts/web.ps1 -Check`; `pwsh` was never run or claimed.
3. **Task 2 `<verify>` git pathspec cwd quirk:** the plan's Task 2 automated block does `cd packages/desktop` and then `git diff --name-only -- packages/desktop`; from that cwd git resolves the pathspec relative to it and returned empty, so the literal block exits 1 at the 17-file assertion. The block was re-run with `git -C "$ROOT"` for the five git commands (all other assertions unchanged) and exited 0; the tracked 17-file diff, untracked `.rs`, forbidden-surface, staged and HEAD assertions all passed.
4. **Real-host harness details:** socket path `<sandbox>/i.sock` and sandbox `p11-gate-run-<epoch-seconds>` keep the macOS `sun_path` under 104 bytes; one initial bootstrap desktop launch creates the client SQLite schema before the offline seed (no schema mutation of the repository); the client seed clears the `boot` row, sets `application_id=0` and checkpoints WAL so the relaunch reads the seeded state; a real background OS window is used (`--live`, `--inspect-background`) with programmatic inspect driving, yet the evidence remains `[Real-host — synthetic-attendance]` (no human attendance claimed).
5. **Requirements marked complete after reaching ready:** `requirements.ready-ids 11-06-PLAN.md ORM-01..ORM-09` returned all 9 ready (`blocked: []`); `requirements.mark-complete ORM-01..ORM-09` marked checkbox + traceability (`total: 9`, `write_set_complete: true`). `requirements-completed` lists all 9.
6. **`commits: 0`:** per the plan output and project AGENTS.md, no task or metadata commits were made; SUMMARY/STATE/ROADMAP stay uncommitted in the working tree.

## Issues Encountered

- No blockers, auth gates, or package installations. The only tooling hiccup was the Task 2 verify-block git pathspec cwd behavior documented above (resolved by running the git commands from the repo root with `git -C`).
- Real-host harness development required one initial trial to find the macOS Unix-socket path-length limit (104-byte `sun_path`) and to distinguish dialog presence by key (`registry-maintain-confirm`) rather than substring (the enabled footer's help text also contains `unused fold entries to clean`); both are handled in the final harness.

## Next Phase Readiness

- Phase 11 is ready for closeout/Phase 12: the final binary is built and bound to all evidence (`3e5c7949...`), static gates and code audit pass, Story variant 11 full matrix passes on the final binary, the isolated real-host synthetic observation succeeded with 29/29 observed checks and a computed privacy flag, and the repository is left uncommitted with the exact 17-file tracked diff and 2 untracked `.rs` files.
- Human-attended UIA/theme/RTL/dialog acceptance rows remain `pending (manual/human-attended)` for Phase 12 acceptance; no evidence class was upgraded across boundaries.

---

*Phase: 11-expanded-api-ui*
*Completed: 2027-01-02*

## Self-Check: PASSED

- `FOUND: .planning/phases/11-expanded-api-ui/11-06-SUMMARY.md`; `FOUND: .planning/STATE.md`; `FOUND: .planning/ROADMAP.md`; `FOUND: .planning/REQUIREMENTS.md`.
- `uat.classify-coverage --summary 11-06-SUMMARY.md` → `missing_block: false`, `errors: []`, `total: 5` (D1..D4 auto-passed with `status: pass`; D5 `human_judgment: true` with rationale), exit 0.
- `requirements.ready-ids 11-06-PLAN.md ORM-01..ORM-09` → all 9 ready (`blocked: []`, `total: 9`); `requirements.mark-complete ORM-01..ORM-09` → `total: 9`, `marked_complete: [ORM-01..ORM-09]`, `write_set_complete: true` (REQUIREMENTS.md checkboxes and traceability table now Complete).
- `roadmap.update-plan-progress 11` → updated true, `plan_count: 6`, `summary_count: 6`, status `In Progress` (Phase 11 is ready for verification); ROADMAP `11-06-PLAN.md` checked.
- `state.advance-plan` → advanced false (`reason: last_plan`), `current_plan: 6`, `total_plans: 6`, `status: ready_for_verification`; `state.update-progress` → `completed: 31`, `total: 31`, `percent: 86`; `state.record-metric --phase 11 --plan 06 --duration "28 min" --tasks 2 --files 0` recorded; 5 `state.add-decision --phase 11` entries added; `state.record-session --stopped-at "Completed 11-06-PLAN.md" --resume-file "None"` recorded (previous Stopped At `Completed 11-05-PLAN.md`). All STATE/ROADMAP edits were made via the gsd-tools query verbs, uncommitted.
- Zero repository source edits by this plan; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; staged diff empty; `commits: 0`; no `git add`/`git commit` performed; planning artifacts (SUMMARY/STATE/ROADMAP/REQUIREMENTS) stay in the working tree.
- `find T -maxdepth 1 -type d -name 'p11-*'` → 0; `T` empty; no `opencode-desktop`/`opencode serve`/`p11-gate-run` processes remain.
