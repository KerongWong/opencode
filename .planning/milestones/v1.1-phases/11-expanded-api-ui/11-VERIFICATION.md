---
phase: 11-expanded-api-ui
verified: 2027-01-01T23:05:44Z
status: passed
score: 12/14 must-haves verified
covered_files:
  - .planning/phases/11-expanded-api-ui/11-01-PLAN.md
  - .planning/phases/11-expanded-api-ui/11-01-SUMMARY.md
  - .planning/phases/11-expanded-api-ui/11-02-PLAN.md
  - .planning/phases/11-expanded-api-ui/11-02-SUMMARY.md
  - .planning/phases/11-expanded-api-ui/11-03-PLAN.md
  - .planning/phases/11-expanded-api-ui/11-03-SUMMARY.md
  - .planning/phases/11-expanded-api-ui/11-04-PLAN.md
  - .planning/phases/11-expanded-api-ui/11-04-SUMMARY.md
  - .planning/phases/11-expanded-api-ui/11-05-PLAN.md
  - .planning/phases/11-expanded-api-ui/11-05-SUMMARY.md
  - .planning/phases/11-expanded-api-ui/11-06-PLAN.md
  - .planning/phases/11-expanded-api-ui/11-06-SUMMARY.md
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/apps/desktop/src/workspace/registry/probe.rs
  - packages/desktop/crates/opencode-i18n/locales/rune/en.json
  - packages/desktop/crates/opencode-i18n/locales/rune/zh.json
  - packages/desktop/features/workspace-registry/src/actions.rs
  - packages/desktop/features/workspace-registry/src/availability.rs
  - packages/desktop/features/workspace-registry/src/dialog.rs
  - packages/desktop/features/workspace-registry/src/host.rs
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/maintenance.rs
  - packages/desktop/features/workspace-registry/src/model.rs
  - packages/desktop/features/workspace-registry/src/project.rs
  - packages/desktop/features/workspace-registry/src/session_cache.rs
  - packages/desktop/features/workspace-registry/src/sessions.rs
  - packages/desktop/features/workspace-registry/src/state.rs
  - packages/desktop/features/workspace-registry/src/view.rs
covered_digest: "v5:sha256:c8df0805d1f301f458ead2bb6b940e0cb004b446783e7efce5106e8e391da44e"
behavior_unverified: 2
overrides_applied: 0
behavior_unverified_items:
  - truth: "Dialog focus behavior: default focus lands on Cancel; Enter on default Cancel, Escape, outside-click and Cancel close with exact focus return to `registry-maintain-expanded`; Confirm moves focus to the first surviving visible workspace header or `registry-add-folder-empty`; overlay traps focus; disabled footer stays keyboard-focusable with a visible focus ring"
    test: "Open the maintenance dialog from the enabled footer entry (N>0), press Escape / outside-click / Cancel / Enter, then reopen and Confirm; tab through the disabled footer entry at N=0 in light, dark, high-contrast and RTL"
    expected: "Cancel is focused on open; all dismiss paths close with zero data/key/storage change and move focus exactly to `registry-maintain-expanded`; Confirm closes, performs the single cleanup write, and focuses the first visible workspace header (or the empty-state Add button); focus is trapped inside the overlay; disabled footer keeps a visible focus ring and does not activate"
    why_human: "packages/desktop forbids automated tests and the recorded real-host synthetic observation did not assert focus state; Story evidence is an in-memory fixture that cannot prove real kernel focus/autofocus/UIA behavior; 11-UAT deferred this row to Phase 12 ACC-04"
  - truth: "Visual/UX rendering of the footer entry and confirmation dialog: E1/E2/E3/E4 long-text wrapping/truncation, disabled styling (aria_disabled + opacity 0.6 + not_allowed), theme tokens (light/dark/night-sky/high-contrast), Arabic RTL, narrow widths (136pt), 240pt preview box, no clipping/occlusion, and the Story variant 11 open-dialog duplicate-key/spacing UI-review advisories"
    test: "Human-attended visual pass over the maintenance footer entry (0 rows, populated rows, unavailable rows, N=0/N>0, not-Ready), the confirmation dialog in en/zh/RTL/themes/narrow widths, and Story variant 11 with the dialog open"
    expected: "Text wraps/truncates cleanly with intact accessible labels; semantic tokens and non-danger Contrast confirm are visually correct; no clipping or occlusion; UI-REVIEW 21/24 advisory findings (#2 duplicate dialog role/keys in Story when open, #3 footer row `.mt(6.0)` asymmetry) are judged acceptable or fixed before human acceptance"
    why_human: "Visual appearance, theme/RTL rendering, narrow-width wrapping and hover/press feel require a human observer; Story/headless trees cannot verify pixels, focus rings or screen-reader output; 11-UAT deferred this row to Phase 12 ACC-03/ACC-04"
human_verification:
  - test: "Open the maintenance dialog from the enabled footer entry (N>0), press Escape / outside-click / Cancel / Enter, then reopen and Confirm; tab through the disabled footer entry at N=0 in light, dark, high-contrast and RTL"
    expected: "Cancel is focused on open; all dismiss paths close with zero data/key/storage change and move focus exactly to `registry-maintain-expanded`; Confirm closes, performs the single cleanup write, and focuses the first visible workspace header (or the empty-state Add button); focus is trapped inside the overlay; disabled footer keeps a visible focus ring and does not activate"
    why_human: "packages/desktop forbids automated tests and the recorded real-host synthetic observation did not assert focus; Story evidence is an in-memory fixture that cannot prove real kernel focus/autofocus/UIA behavior; 11-UAT deferred this row to Phase 12 ACC-04"
  - test: "Human-attended visual pass over the maintenance footer entry (0 rows, populated rows, unavailable rows, N=0/N>0, not-Ready), the confirmation dialog in en/zh/RTL/themes/narrow widths, and Story variant 11 with the dialog open"
    expected: "Text wraps/truncates cleanly with intact accessible labels; semantic tokens and non-danger Contrast confirm are visually correct; no clipping or occlusion; UI-REVIEW 21/24 advisory findings (#2 duplicate dialog role/keys in Story when open, #3 footer row `.mt(6.0)` asymmetry) are judged acceptable or fixed before human acceptance"
    why_human: "Visual appearance, theme/RTL rendering, narrow-width wrapping and hover/press feel require a human observer; Story/headless trees cannot verify pixels, focus rings or screen-reader output; 11-UAT deferred this row to Phase 12 ACC-03/ACC-04"
  - test: "Re-run the full scripted Story variant 11 matrix and the isolated real-host synthetic observation against the current on-disk binary (SHA-256 c945785b...), or confirm behaviorally equivalent rebuilds against recorded evidence"
    expected: "Evidence is bound to the binary actually present in the working tree; variant 11 default + scripted `z`/`r` flow, variants 0..10 no-op/baseline regression, and the 29 real-host synthetic checks pass on the rebuilt binary"
    why_human: "11-06 SUMMARY binds its evidence to binary 3e5c7949...; the tree changed afterwards via the code-review WR-01 Story-only `%4`→`%5` fix and later Phase 12 shared-file changes/review fixes (`platform_mismatch_entries`, write gates, BootedDirty promotion, scroll fix) and the binary was rebuilt to current c945785b... (mtime 06:56:30 later than all workspace sources). Phase 12's 12-05 evidence binds to a25fac7d... and 12-VERIFICATION cites 3b1debbf..., none matching current c945785b; the temporary evidence scripts/baselines were removed at closeout, so the full matrix cannot be re-executed by the verifier. This report re-verified only the headless variant 11 default tree on c945785b..."
---

# Phase 11: 独立孤立 expanded 维护 API 与 UI 入口 Verification Report

**Phase Goal:** Independent orphan `expanded` maintenance ships as a dedicated feature API and footer entry reachable at 0 visible rows, using pre-`registrable` Definition A protection and a dedicated `Phase::Ready` single-write gate, leaving ordinary `remove` Locked ADR semantics byte-for-byte unchanged, with remaining IN-01 helpers cleaned up and observable through Story variant 11.
**Verified:** 2027-01-01T23:05:44Z (local 2027-01-02)
**Status:** human_needed
**Re-verification:** No — initial verification regenerated on the current tree after Phase 12 shared-file edits

## Goal Achievement

### Observable Truths

| #   | Truth   | Status     | Evidence       |
| --- | ------- | ---------- | -------------- |
| 1 | Pure `model.rs` orphan count/removal implementing `DC-20` Definition A: `raw_protected_keys` collects `WorkspaceEntry::from_json`-valid raw entries BEFORE any `registrable` filter, normalized via `directory_key`, drops empty keys; `orphan_expanded_count` / `remove_orphan_expanded_keys` share `is_orphan_key = key.is_empty() \|\| !protected.contains(key)`; removal is `expanded.retain` only; `entries`/`scrollTop`/`version` untouched; 0 orphans → no mutation / count 0 | ✓ VERIFIED | `model.rs:58-70, 429-456`; `model.rs:203-210` keeps `"version": DOCUMENT_VERSION`; no `registrable` in `raw_protected_keys`; later Phase 12 `platform_mismatch_entries` helper added at `model.rs:72-108` without changing the orphan predicate |
| 2 | Pre-`registrable` protection set is memory-only on `ScopeState.raw_protected` (never on `WorkspaceRegistry`/`PartialEq`/`to_json`), recreated at `install` and both persistent `hydrate_scope` decode arms from the same raw `Value` | ✓ VERIFIED | `state.rs:58-62, 80`; `lib.rs:82-93` (install), `lib.rs:164-215` (ready arm), `lib.rs:217-259` (boot arm); `WorkspaceRegistry` struct has only `entries`/`scroll_top`/`expanded` (`model.rs:120-125`). Later Phase 12 WR-01 additionally refreshes `raw_protected`/`platform_mismatch_entries` from the fresh stored read in the `phase_tag == 2` BootedDirty promotion (`lib.rs:138-154`) instead of preserving only the boot-captured set — still memory-only and Definition A |
| 3 | Dedicated `Phase::Ready` single-write gate in single-word `maintenance.rs`: `is_current` (mode enabled + active scope + generation) first; read-only `Phase::Ready` check else 0 with no toast; 0 orphans returns before any `registry_mut()`; `persists()`/`host_platform()` read before the mutable borrow; one `registry_mut()` block rechecks `Phase::Ready`, clones `raw_protected`, removes orphans, builds write only when `removed > 0 && persists`; single `storage_write_json` outside borrow for captured scope only; no `sync_scroll`/`apply_change`/`commit_candidate`; no iteration of `scopes` | ✓ VERIFIED | `maintenance.rs:67-117`; `actions.rs:293-297` (`is_current`); grep of `maintenance.rs` shows no `sync_scroll`/`apply_change`/`commit_candidate`/`scopes.iter`/`scopes.values`; line count 183. Later Phase 12 added `blocked = scope_state.platform_mismatch_entries > 0` (`maintenance.rs:99`) and gates the write to `removed > 0 && persists && !blocked` (`:106`), preventing whole-document writes that would drop foreign raw entries; single-write property unchanged |
| 4 | Ordinary `remove` Locked ADR semantics byte-for-byte unchanged and never merged with maintenance | ✓ VERIFIED | `git diff HEAD -- model.rs` shows no change to `remove` (`model.rs:303-321`, identical to HEAD); `actions.rs` later Phase 12 diff touches only `commit_candidate` write-gate (`:245-253`) and `add_folder` pending-pick callback (`:375-399`), not `remove`/`remove_in`/`remove_for`/`confirm_remove`; zero maintenance symbols in `actions.rs`; `confirm_remove` still calls `remove_in` only (`actions.rs:576-604`) |
| 5 | `04-IN-01` cleanup after zero-caller `rg`: `with_scroll_top`, `version()` getter + private `version` field/decode local, `project::is_visible_row`, `view.rs` `let _ = s;` removed; JSON `"version"` kept; `entry_for_key` retained with live callers; zero `#[allow(dead_code)]` | ✓ VERIFIED | repo-wide grep shows zero `with_scroll_top`, zero `.version()` in workspace-registry/adapter/Story, zero `is_visible_row`, no `let _ = s;`; `model.rs:245` `entry_for_key` called by `add_open.rs:243,284,431,576` and `v11.rs:447,449`; `project.rs` 49 lines, no `is_visible_row`; forbidden-token grep over touched files finds no `allow(dead_code)`/`#[test]`/`Instant`/wildcard import |
| 6 | Dialog API + exhaustive state: `DialogState::MaintainExpanded { scope, generation, return_focus }` (no stored count); all 7 helpers (`scope`, `generation`, `return_focus`, `overlay_id`, `is_open`, `rename_edit`, `rename_edit_mut`) handle it without `_` wildcard; `State::maintenance_dialog_open`; `MAINTAIN_OVERLAY_ID = "dialog.workspace_registry.maintain_expanded"`; `open_maintenance_dialog` guards `is_current` + ready + count>0 then sets dialog + `on_overlay_opened(MAINTAIN_OVERLAY_ID, None)`; `confirm_maintenance` closes without focus, runs cleanup, returns focus to first visible header or `registry-add-folder-empty`; lib.rs re-exports all six + `raw_protected_keys` and `pub mod maintenance` | ✓ VERIFIED | `state.rs:123-187, 439-441`; `maintenance.rs:120-183`; `lib.rs:12, 49-56, 78`; `close_stale_dialog`/`clear_disabled_state` in `lib.rs:300-395` use generic `scope()`/`is_open()`; `cancel_dialog` in `actions.rs:526-545` is variant-agnostic |
| 7 | Persistent footer entry `registry-maintain-expanded` inside `registry-list-content` appended outside the `if visible.is_empty()` branch (reachable at 0 rows and populated), not in `focus_order`; geometry/tokens per spec (28pt, px 8, gap 8, radius 6, focus_inset, hover/press, `ic::RESET` 16pt, `UI` 13pt, `Direction::Auto`, `truncate_fade`); state matrix (enabled N>0 with plural `actionCount`; disabled N=0 with `action` + `noOrphans`; disabled not-ready with `action` + `loading`); `.aria_disabled(true).opacity(0.6)` + `not_allowed` (never `.disabled(true)`); `on_press` rechecks disabled/ready/count>0 before `open_maintenance_dialog`; no `.cursor`/`.link`/`.selectable`/`.mt(6.0)`; `add_folder_row` uses `_s: &H` | ✓ VERIFIED | `view.rs:161` (`content = content.child(maintenance_row::<H>(s, p, &scope, generation));` after both branches, before `let scroll_inbox`), `view.rs:233`, `view.rs:627-707`; `focus_order` at `view.rs:498-522` includes no maintenance key; grep of maintenance row finds no `.mt(6.0)`/`.cursor`/`.link`/`.selectable`/`.disabled(` |
| 8 | Confirmation dialog `maintenance_card` + `maintenance_view`: non-destructive `role("dialog")`, official `DialogSize::Normal` + `Fit::Content` via `sized_modal("registry-maintain-dialog", ...)`, live count computed from current doc each render (`orphan_expanded_count`), title/desc/count/footer with en/zh keys, Cancel `Ghost` `.autofocus()`, Confirm `Contrast` `.disabled(count == 0)` wrapped in `not_allowed`, no `Danger`/`danger_surface`/`alertdialog`/`p.danger`/`p.warning`/`apply_change`, no custom >=380 width/height; `maintenance_view` returns empty when `!registry_enabled()` or dialog not `MaintainExpanded` | ✓ VERIFIED | `dialog.rs:178-278`; grep of `dialog.rs:178-279` finds no Danger/danger_surface/alertdialog/p.danger/p.warning/apply_change/custom width-height; `danger_surface`/`alertdialog` earlier lines belong to untouched Remove dialog |
| 9 | Adapter registers third overlay `MAINTAIN_OVERLAY_ID` after Remove: `with_is_open(registry_mode && maintenance_dialog_open)`, `with_render(ACTION_DIALOG, maintenance_view)`, `.above(REMOVE_OVERLAY_ID)`, `.with_dismiss(cancel_dialog)`; no new `App` field/slot/close hook | ✓ VERIFIED | `apps/desktop/src/workspace/registry.rs:617-632`; imports at `:11` and `:15`; guardrails `arch-check` passes (14/14 overall) with `struct App` cap enforced |
| 10 | i18n: exactly 10 `rune.registry.maintenance.*` keys in `rune/en.json` and 8 in `rune/zh.json` at locked insertion point (after `remove.description`, before `notReady.title`), exact locked values, plural siblings (`actionCount.one/.other`, `count.one/.other` en; `.other` zh), only en/zh locale files changed, valid JSON; components use `t!`/`plural!` with no hardcoded product sentences | ✓ VERIFIED | `en.json:918-927` (after `:917`, before `:928`), `zh.json:642-649` (after `:641`, before `:650`); `node` JSON parse OK; `git diff --name-only -- packages/desktop/crates/opencode-i18n` lists only en.json + zh.json; view/dialog use `t!`/`plural!` |
| 11 | Story appends variant 11 `("Orphan maintenance", 11)` + trigger `'z'` (approved deviation from `'j'`), reset arm `7 \| 8 \| 9 \| 10 \| 11`, `seed_fixture11`, panel gate; `v11.rs` fixture with cross-platform raw record and computed `directory_key` keys (no hardcoded `D:/work/win-entry`), expected 3 orphans/4 retained, `prepare` before `seed_availability_for_fixture`, pure `m1..m5` trace (retained vs orphan, pre-registrable protection, byte-equivalent entries/scrollTop/version, second run changed=false, ordinary remove no-op matrix), `advance_maintenance` real `open_maintenance_dialog`/`confirm_maintenance`/`clean_orphan_expanded`, `panel11` with trace + live preview + real `maintenance_card` when open, exact `persists() == false` safety text; budgets main Story 705≤720, v11.rs 472≤520; no `registry_mut`/`get_mut`/asserts in v11 | ✓ VERIFIED | `workspace_registry.rs:30` (VARIANTS append), `:189` (`Trigger::key('z', ...)`; no `'j'`), `:346` (reset arm), `:354` (seed_fixture11), `:553` (panel gate); `v11.rs:363-472`; `wc -l` 705 / 472; grep of v11 for `assert!`/`unwrap(`/`expect(`/`panic!`/`registry_mut`/`get_mut`/literal cross key returns none; current binary `c945785b...` headless run `--playground Workspaces/Registry --variant 12 --size 1280x2400 --frames 1 --tree ...` exited 0 with `registry-maintenance-v11`, trace title, retained `/work/alpha,/work/beta,/work/unav,D:\work\win-entry`, orphans `,/work/gamma,relative/path`, count 3, `visible_rows=2 scroll_top=12.0`, footer label `Clean 3 unused fold entries`, m5 `remove no-op matrix -> t=false b=false g=false x1=true x2=false orphan_keys_intact=true entries_unchanged_on_repeat=true` |
| 12 | Build/static gates on current tree: feature check + clippy `-D warnings` exit 0; `bash scripts/guardrails.sh` 14/14; `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` exit 0; `bun scripts/web-clock.ts` reports no `std::time::Instant`/`SystemTime::now`; protected hashes for untouched files unchanged; untracked `.rs` exactly `add_open.rs` + `maintenance.rs`; staged diff empty; HEAD `1d67a967...`; `commits: 0` | ✓ VERIFIED | Re-ran on current tree from `packages/desktop`: `cargo check -p opencode-feature-workspace-registry --offline` exit 0; `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` exit 0; `bash scripts/guardrails.sh` → `guardrails: ok (14/14 passed in 0.3s)` exit 0; wasm check exit 0; `bun scripts/web-clock.ts` → `2094 files in 60 crates, no std::time::Instant or SystemTime::now`; `shasum` matches 11-06 protected hashes for `availability.rs`, `host.rs`, `session_cache.rs`, `sessions.rs`, `probe.rs`, `path.rs`, `row_view.rs`, `focus.rs`, `status.rs`, `time.rs`, `waterline.rs`, `stories/shell/mod.rs`, `stories/order.rs`, `Cargo.toml`, `Cargo.lock`, `add_open.rs`; `actions.rs` and `scroll.rs` differ from 11-06 protected hashes only because of later Phase 12 shared-file edits (noted, not a failure); `git status` staged empty; untracked `.rs` exactly `add_open.rs` + `maintenance.rs`; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; `commits: 0` |
| 13 | Focus behavior: default focus on Cancel; Enter-on-Cancel/Escape/outside-click/Cancel exact focus return to `registry-maintain-expanded`; Confirm focus to surviving visible header or `registry-add-folder-empty`; overlay traps focus and closes on server switch/mode off; disabled footer focusable with visible focus ring | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | Code is present and wired (`.autofocus()`, `cancel_dialog` return_focus, `confirm_maintenance` target selection, `close_stale_dialog`/`clear_disabled_state`, `.aria_disabled(true)` focusable), but no automated test exists (forbidden in `packages/desktop`), the recorded real-host synthetic observation did not assert focus, 11-UAT row 1 is skipped/deferred to Phase 12 ACC-04, and Story is an in-memory fixture — see Human Verification |
| 14 | Visual/UX rendering and human-attended acceptance: E1/E2/E3/E4 long-text backstops (narrow 136pt/RTL wrapping/truncation), light/dark/high-contrast tokens, theme/RTL sidebar mirror, visible focus ring, screen-reader/UIA names/descriptions, and resolution of the 11-UI-REVIEW advisory findings | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | UI structure/tokens/copy match `11-UI-SPEC.md` and `11-UI-REVIEW.md` scores 21/24, but visual/RTL/theme/UIA behavior is not programmatically verifiable; 11-UAT row 2 is skipped/deferred to Phase 12 ACC-03/ACC-04 — see Human Verification |

**Score:** 12/14 truths verified (12 verified, 2 present-behavior-unverified)

### Deferred Items

No blocking gap is deferred to a later milestone phase. The three 11-UAT rows (focus behavior, human-attended visual pass, full matrix/re-host evidence re-run) remain recorded as skipped/deferred to Phase 12 ACC-03/ACC-04/reconciliation and are carried below as human verification items, not as gaps.

### Required Artifacts

| Artifact | Expected    | Status | Details |
| -------- | ----------- | ------ | ------- |
| `features/workspace-registry/src/maintenance.rs` | Single-word module with count/ready/generation/clean/open/confirm API and `Phase::Ready` single-write gate | ✓ VERIFIED | 183 lines; 6 public functions + private `protected_keys`; no `maintenance_*` siblings; no forbidden tokens; Phase 12 `!blocked` write gate noted |
| `features/workspace-registry/src/model.rs` | `raw_protected_keys` + pure orphan methods; IN-01 deletions; `remove` unchanged; `entry_for_key` kept | ✓ VERIFIED | 460 lines; `remove` identical to HEAD; `to_json` emits version; Phase 12 `platform_mismatch_entries` added without altering Definition A |
| `features/workspace-registry/src/state.rs` | `raw_protected` field, `MaintainExpanded` variant, exhaustive helpers, `maintenance_dialog_open` | ✓ VERIFIED | 552 lines; memory-only field; no wildcard match arm; Phase 12 `platform_mismatch_entries` added memory-only |
| `features/workspace-registry/src/lib.rs` | `pub mod maintenance`, `MAINTAIN_OVERLAY_ID`, re-exports, raw-protection rebuild at install/hydrate | ✓ VERIFIED | 662 lines; `#![forbid(unsafe_code)]`; raw-protection rebuild sites at install/ready/boot (+ BootedDirty refresh from stored in Phase 12) |
| `features/workspace-registry/src/view.rs` | Footer entry outside empty branch + state matrix + dual guard; `add_folder_row` `_s` cleanup | ✓ VERIFIED | 707 lines (≤760 target/≤800 hard); maintenance_row lines 627-707 |
| `features/workspace-registry/src/dialog.rs` | `maintenance_card` + `maintenance_view` with official preset and locked tokens/copy | ✓ VERIFIED | 279 lines; no danger/custom-size tokens at/above 380 |
| `features/workspace-registry/src/project.rs` | Duplicate `is_visible_row` removed | ✓ VERIFIED | 49 lines; grep zero matches; hash unchanged |
| `apps/desktop/src/workspace/registry.rs` | Third overlay registration for `MAINTAIN_OVERLAY_ID` | ✓ VERIFIED | 650 lines; `.above(REMOVE_OVERLAY_ID)`; gated by `registry_mode && maintenance_dialog_open` |
| `crates/opencode-i18n/locales/rune/en.json` / `zh.json` | 10 en + 8 zh locked `rune.registry.maintenance.*` keys | ✓ VERIFIED | Exact values/positions verified; valid JSON |
| `apps/desktop/src/stories/shell/workspace_registry.rs` | Append-only variant 11 wiring + `'z'` trigger | ✓ VERIFIED | 705 lines (≤720); existing VARIANTS 0..10/KEYS unchanged |
| `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | Variant 11 fixture/trace/preview helpers | ✓ VERIFIED | 472 lines (≤520); headless run renders variant 11 on current binary |
| `features/workspace-registry/src/add_open.rs` | Pre-existing untracked Phase 10 file unchanged | ✓ VERIFIED | SHA-256 `31c12d0c...` matches protected hash; 752 lines |

### Key Link Verification

| From | To  | Via | Status | Details |
| ---- | --- | --- | ------ | ------- |
| `lib.rs` install/hydrate_scope raw `Value` | `ScopeState.raw_protected` | `raw_protected_keys(value, platform)` before `registrable` | WIRED | `lib.rs:89, 146, 173, 226` (plus BootedDirty refresh `lib.rs:144-153`) |
| `ScopeState.raw_protected` + live `doc.entries()` | `model::is_orphan_key` | `maintenance::protected_keys` → `orphan_expanded_count`/`remove_orphan_expanded_keys` | WIRED | `maintenance.rs:19-32, 56-57, 85-86, 104-105` |
| Footer `on_press` | `open_maintenance_dialog` → `DialogState::MaintainExpanded` | View guard + API guard + `on_overlay_opened(MAINTAIN_OVERLAY_ID)` | WIRED | `view.rs:672-690`; `maintenance.rs:120-144` |
| `confirm_maintenance` | `close_dialog_without_focus` → `clean_orphan_expanded` → `storage_write_json` | Single cleanup write, focus target selection | WIRED | `maintenance.rs:148-183`, `67-117` |
| `MAINTAIN_OVERLAY_ID` | Adapter overlay registration | `overlay_id()` helper + `registry_mode` gate + `maintenance_view` render + `cancel_dialog` dismiss | WIRED | `state.rs:158-165, 439-441`; `apps/desktop/src/workspace/registry.rs:617-632` |
| `maintenance_card` | `orphan_expanded_count` / `confirm_maintenance` / `cancel_dialog` | Live count each render; Confirm/Cancel handlers | WIRED | `dialog.rs:178-262` |
| Story `VARIANTS`/`KEYS`/reset/seed/panel | `v11.rs` variant 11 | `advance_maintenance`, `fixture_value`, `seed_fixture11`, `panel11`; real `maintenance_card` + `crate::registry::view` | WIRED | `workspace_registry.rs:30, 189, 346, 354, 553`; `v11.rs:363-472` |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| Footer maintenance row (`view.rs`) | `ready`, `count`, `label`, `reason` | `maintenance::maintenance_ready` + `orphan_expanded_count` reading `ScopeState.phase` doc + `raw_protected` + live entries | Yes (live document state, not hardcoded) | ✓ FLOWING |
| Maintenance dialog count (`dialog.rs`) | `count` | `maintenance::orphan_expanded_count(s, &scope)` recomputed per render | Yes | ✓ FLOWING |
| `clean_orphan_expanded` write value | `doc.to_json()` | Live `Phase::Ready` document after pure removal | Yes (single write only when removed > 0 && persists && !blocked) | ✓ FLOWING |
| Story variant 11 trace/preview | `m1..m5`, slot readout | Real `raw_protected_keys`/`remove_orphan_expanded_keys`/`remove`, real slot state | Yes (in-memory fixture `persists()==false`) | ✓ FLOWING |
| Variant 11 live actions | `open_maintenance_dialog` / `confirm_maintenance` / `clean_orphan_expanded` | Real feature API on `persists()==false` fixture | Yes | ✓ FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Feature crate compiles clean | `cargo check -p opencode-feature-workspace-registry --offline` (from `packages/desktop`) | exit 0, Finished | ✓ PASS |
| Feature crate clean under clippy `-D warnings` | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` (from `packages/desktop`) | exit 0, no diagnostics | ✓ PASS |
| Guardrails (14 checks incl. arch, dialog-size, tables-check, cursor-allow, text-clip, private-strings, motion) | `bash scripts/guardrails.sh` | `guardrails: ok (14/14 passed in 0.3s)`, exit 0 | ✓ PASS |
| Browser wasm lib compiles and clock guard holds | `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts` | exit 0; `no std::time::Instant or SystemTime::now` | ✓ PASS |
| Story variant 11 renders on current on-disk binary `c945785b...` | `./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --playground Workspaces/Registry --variant 12 --size 1280x2400 --frames 1 --tree ...` | exit 0; tree has `registry-maintenance-v11`, trace title, retained `[alpha,beta,unav,cross]`, orphan count 3, footer `Clean 3 unused fold entries`, `visible_rows=2 scroll_top=12.0` | ✓ PASS |
| Scripted `'z'` Story flow (`p11_story_v11.cjs --mode full`) | script deleted at 11-06 closeout; not re-runnable by verifier | Recorded in 11-05/11-06 SUMMARY (default/full OK) on pre-WR-01 binaries | ? SKIP (not run) |
| Real-host synthetic maintenance flow | scripts/sandbox deleted at 11-06 closeout; not re-runnable by verifier | Recorded in 11-06 SUMMARY (29/29 observed true; `prerequisites_established=true`) on binary `3e5c7949...` | ? SKIP (not run) |

### Probe Execution

Step 7c is not applicable — this phase declares no `scripts/**/tests/probe-*.sh` probes or stage-marker probe contract; verification uses build/guardrails/Story/code-audit evidence per `packages/desktop` policy.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ----------- | ----------- | ------ | -------- |
| ORM-01 | 11-01..11-06 | Cleanup only as explicit independent maintenance op (model/API/action/UI); never invoked by ordinary `remove`/`remove_in`/`confirm_remove`/Remove menu/dialog | ✓ SATISFIED | `maintenance.rs` standalone module; `model::remove` diff identical to HEAD; `actions.rs` remove paths untouched by later Phase 12 edits; no maintenance symbol in `actions.rs` |
| ORM-02 | 11-01, 11-02, 11-04 | Definition A classification with pre-`registrable` raw protection union live entries; entries never deleted | ✓ SATISFIED | `model.rs:58-70, 429-456`; `lib.rs:89, 146, 173, 226`; `maintenance.rs:19-32`; Phase 12 `platform_mismatch_entries` does not change Definition A |
| ORM-03 | 11-01, 11-02, 11-04 | Removes only qualifying orphan keys; entries/removedAt/scrollTop/version/non-orphans byte-equivalent; 0 orphans → changed=false/count 0 | ✓ SATISFIED | `model.rs:439-443` (`expanded.retain` only, returns count delta); `to_json` untouched apart from expanded; current binary headless trace m3/m4 shows `removed=3 entries_byte_identical=true scrollTop_byte_identical=true version_preserved=true` and second-run `count=0 removed=0 byte_identical=true` |
| ORM-04 | 11-01, 11-02, 11-04 | Ordinary `remove` keeps Locked ADR semantics incl. no matching record even with orphan key; never removes unrelated orphan keys | ✓ SATISFIED | `model.rs:303-321` identical to HEAD; headless variant 11 m5 matches `t=false b=false g=false x1=true x2=false orphan_keys_intact=true entries_unchanged_on_repeat=true` |
| ORM-05 | 11-01, 11-03, 11-06 | Maintenance writes real storage at most once per execution, active scope only, only when changed && `Phase::Ready` && `persists()`; dedicated gate never generic deferral; no `sync_scroll`; fixture updates memory only; pre-Ready disabled with no toast | ✓ SATISFIED | `maintenance.rs:67-117`; single `storage_write_json` call; `!blocked` Phase 12 foreign-record write gate added; `view.rs` uses ready-gated disabled state; recorded real-host confirm/cancel/zero-orphan/restart checks on 3e5c7949 |
| ORM-06 | 11-01, 11-06 | Only active scope's document/orphans touched; other scopes including identical keys untouched; mode-off cannot run and zero storage | ✓ SATISFIED | `is_current` checks `registry_enabled` + `active_scope() == scope` + generation; `maintenance.rs` never iterates `scopes`; recorded real-host scope-isolation/mode-off checks; `maintenance_ready`/`orphan_expanded_count` gate on `registry_enabled` |
| ORM-07 | 11-03, 11-04, 11-05 | Persistent feature footer entry reachable at 0 visible rows and with rows; keyboard-focusable/activatable, visible focus ring, semantic role/label, en/zh copy; 0 orphans visible+disabled with localized reason; disabled when preconditions fail; shows count; activation opens confirmation directly | ? NEEDS HUMAN (structurally satisfied) | `view.rs:161, 627-707` (outside branch, role button, focusable, focus_inset, `aria_disabled`+opacity+not_allowed, localized keys, guarded on_press); headless tree shows enabled footer label; visible focus ring and real activation/keyboard traversal remain human-attended (see Human Verification) |
| ORM-08 | 11-03, 11-04, 11-05, 11-06 | From 0-orphan state no interaction triggers dialog/write; N>0 confirmation opens showing N and removes exactly N on Confirm | ✓ SATISFIED | `view.rs:672-690` disabled early return + recheck; `maintenance.rs:127-135` is_current/ready/count guard; recorded real-host 0-orphan no-dialog/zero-write + N=3 confirm checks; Story confirm removes 3 leaving 4 expanded keys |
| ORM-09 | 11-03, 11-04, 11-05, 11-06 | Official DialogSize preset + semantic tokens, en/zh copy explaining N and no deletions; default focus Cancel; Enter-on-Cancel/Escape/outside-click/Cancel zero changes; Confirm single write + closes + focus to sensible surviving target; `DialogState::MaintainExpanded` extends exhaustive helpers; overlay traps focus, cleans up on server switch/mode-off, zero side effects on dismiss | ? NEEDS HUMAN (structurally satisfied; focus unverified) | `dialog.rs:178-278`; `state.rs:123-187, 439-441`; `maintenance.rs:148-183`; `apps/desktop/src/workspace/registry.rs:617-632`; focus behavior and visual acceptance pending human-attended (truths 13/14) |

No orphaned requirements: `REQUIREMENTS.md` maps ORM-01..ORM-09 to Phase 11 and all nine appear across the plan frontmatter requirements fields.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | 1 | Stale module doc still describes only variant 7 (11-REVIEW IN-01) | ℹ️ Info | Documentation accuracy only; no behavior impact |
| `features/workspace-registry/src/view.rs` | 655, 686; `v11.rs:389` | Literal `"registry-maintain-expanded"` duplicated across key and return-focus call sites (11-REVIEW IN-02) | ℹ️ Info | Drift risk for focus return; currently consistent |
| `apps/desktop/src/stories/shell/workspace_registry/v11.rs` | 469-470 | Variant 11 inline `maintenance_card` can render alongside the real overlay card with duplicate dialog keys/roles when open (11-UI-REVIEW priority #2) | ℹ️ Info (advisory) | Story visual/a11y tree duplication; production unaffected; advisory 21/24 |
| `features/workspace-registry/src/view.rs` | 654-671 | Maintenance row lacks `add_folder_row`'s `.mt(6.0)`, giving asymmetric footer spacing (11-UI-REVIEW priority #3) | ℹ️ Info (advisory) | Cosmetic rhythm difference in sidebar footer; advisory 21/24 |
| `packages/desktop/target/debug/opencode-desktop` | — | On-disk binary SHA-256 `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab` (mtime 06:56:30, newer than all workspace sources) differs from both 11-06's `3e5c7949...` and Phase 12's 12-05 `a25fac7d...` / 12-VERIFICATION-cited `3b1debbf...` after later-phase rebuilds | ⚠️ Warning | Evidence-binding mismatch only; later-phase shared-file changes and Story-only WR-01 fix account for the rebase. Headless variant 11 default tree on current c945785b was re-verified by this report; full scripted/real-host matrix not re-run on this binary |

No debt markers (`TBD`/`FIXME`/`XXX`) found in files modified by this phase. No stub patterns in production code. No `#[allow(dead_code)]`, tests, `unwrap`/`expect`/`panic`/`assert` in `maintenance.rs`. No `let _ = s;` binding in `view.rs`.

### Human Verification Required

1. **Focus behavior of footer and dialog**

   **Test:** Open the maintenance dialog from the enabled footer entry (N>0), press Escape / outside-click / Cancel / Enter; reopen and Confirm; tab through the disabled footer entry at N=0 in light, dark, high-contrast and RTL.
   **Expected:** Cancel focused on open; all dismiss paths close with zero data/key/storage change and move focus exactly to `registry-maintain-expanded`; Confirm closes, performs the single cleanup write, and focuses the first visible workspace header (or `registry-add-folder-empty`); focus trapped in overlay; disabled footer focusable with visible focus ring and does not activate.
   **Why human:** `packages/desktop` forbids automated tests; the recorded real-host synthetic observation did not assert focus state; Story is an in-memory fixture incapable of proving kernel focus/autofocus/UIA behavior; 11-UAT row 1 skipped/deferred to Phase 12 ACC-04.

2. **Visual / theme / RTL / narrow-width pass (E1/E2/E3/E4 long-text backstops)**

   **Test:** Human-attended pass over the maintenance footer entry (0 rows, populated, unavailable, N=0/N>0, not-Ready), the dialog in en/zh/RTL/themes/narrow widths, and Story variant 11 with the dialog open.
   **Expected:** Text wraps/truncates cleanly with intact accessible labels; semantic tokens and non-danger Contrast confirm render correctly; no clipping/occlusion; UI-REVIEW advisory findings #2 (duplicate dialog keys/roles in Story when open) and #3 (footer `.mt(6.0)` asymmetry) are judged acceptable or fixed before human acceptance.
   **Why human:** Visual appearance, theme/RTL rendering, wrapping and hover/press feel require a human observer; headless trees cannot verify pixels, focus rings or screen-reader output; 11-UAT row 2 skipped/deferred to Phase 12 ACC-03/ACC-04.

3. **Re-bind full evidence to the current on-disk binary**

   **Test:** Re-run the scripted Story variant 11 matrix and isolated real-host synthetic observation against the current on-disk binary `c945785b224bcfb2a2f34caa6cb2513e804758eeec4e8d53888318bd2ecc8bab`, or accept the recorded evidence as behaviorally equivalent across rebuilds.
   **Expected:** Evidence bound to the binary actually present in the working tree; variant 11 default/scripted flow, variants 0..10 `z` no-op/baseline regression, and the 29 real-host synthetic checks pass on the current binary.
   **Why human:** 11-06 SUMMARY binds evidence to binary `3e5c7949...`; later-phase changes (Story-only WR-01 `%4`→`%5`, Phase 12 `platform_mismatch_entries`/write gates/BootedDirty promotion/B1 scroll fix) rebuilt the binary to `c945785b...`; Phase 12's 12-05 evidence is bound to `a25fac7d...` and 12-VERIFICATION cites `3b1debbf...`, neither matching current `c945785b`. Temporary evidence scripts/baselines were deleted at closeout, so the full matrix cannot be re-executed by this verifier; only the headless variant 11 default tree was re-verified on `c945785b...`.

### Gaps Summary

No blocking gaps were found in the phase goal implementation on the current tree. All nine ORM requirements have matching production code, wiring, i18n copy, Story variant 11 coverage, and build/guardrail gates that passed on the current tree (feature check, feature clippy `-D warnings`, guardrails 14/14, wasm check, web-clock, headless Story variant 11 render on current binary `c945785b...`). Ordinary `remove` remains identical to HEAD in `model.rs`; later Phase 12 edits to `actions.rs`/`scroll.rs`/`lib.rs`/`state.rs` touch shared write-gate paths and do not merge maintenance into remove or change the dedicated gate's single-write shape. IN-01 cleanup is complete with `entry_for_key` properly retained for its live callers, and Phase 12's WR-01 fixes keep `raw_protected` refreshed from fresh stored data.

Remaining items are non-blocking: two truths (dialog focus behavior and visual/RTL/theme/UIA acceptance) are present and wired but not behaviorally verifiable under the project's no-tests policy, so they route to human verification; 11-UAT rows 1–3 remain skipped/deferred to Phase 12; evidence binding now points at current on-disk binary `c945785b...` while 11-06 records `3e5c7949...` and Phase 12 records `a25fac7d...` (12-06 verification cited `3b1debbf...`); and the advisory UI-review (21/24) and review Info findings remain documented but not applied. Human-attended UIA/theme/RTL/dialog rows remain `pending (manual/human-attended)`, and the recorded real-host evidence is synthetic-attendance only.

---

_Verified: 2027-01-01T23:05:44Z_
_Verifier: the agent (gsd-verifier)_
