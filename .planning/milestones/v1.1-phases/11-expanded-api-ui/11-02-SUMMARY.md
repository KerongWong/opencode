---
phase: 11-expanded-api-ui
plan: "02"
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, dead-code-cleanup, story-compaction]
requires:
  - phase: 11-expanded-api-ui
    provides: "maintenance.rs/state.rs/lib.rs Wave 1 core + model.rs raw_protected_keys/orphan helpers from 11-01"
provides:
  - "model.rs: deleted with_scroll_top, version() getter, private version field/default/decode local; kept DOCUMENT_VERSION, to_json \"version\": DOCUMENT_VERSION, entry_for_key and remove"
  - "project.rs: deleted zero-caller is_visible_row (group_for_directories inline filter kept)"
  - "Wave 1 structural audit (T/p11-verify/p11_wave1_audit.cjs) passing over model/maintenance/state/lib/project"
  - "v11.rs whitespace-only pre-footer compaction 450 -> 360 raw lines with token-stream equality + variants 0..10 non-side 11/11 baseline match"
  - "T/p11-story-base baseline (meta.json + v0..v10 tree/nonside) and T/p11-verify scripts for later Phase 11 plans consuming them read-only"
affects: [11-03, 11-04, 11-05, 11-06]

actuals:
  tokens: 102000
  basis: touched
  tasks: 2
  commits: 0
  plan_head_before: 1d67a967cb51bc663fc967067221d5e117628f5b
  plan_head_after: 1d67a967cb51bc663fc967067221d5e117628f5b

tech-stack:
  added: []
  patterns:
    - "Zero-caller rg evidence before deleting helpers/version decode state; persisted JSON \"version\": DOCUMENT_VERSION kept byte-identical"
    - "Whitespace-only Story compaction (line joins / blank-line removal only, no cargo fmt/rustfmt) proven by literal-aware Node tokenizer + non-side tree baseline"
    - "No commits/staging (commits: 0), no tests, no new dependencies, no Cargo/App field changes per global and packages/desktop AGENTS.md"

key-files:
  created: []
  modified:
    - packages/desktop/features/workspace-registry/src/model.rs
    - packages/desktop/features/workspace-registry/src/project.rs
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs

key-decisions:
  - "No git add/commit; all three touched files remain uncommitted in the working tree (commits: 0, HEAD 1d67a967cb51bc663fc967067221d5e117628f5b)"
  - "entry_for_key retained (add_open.rs:243,284,431,576 callers); model::remove and actions.rs untouched; to_json keeps \"version\": DOCUMENT_VERSION"
  - "v11.rs compacted only by removing 17 blank lines and joining brace lines/headers (no comment deletion, no cargo fmt/rustfmt); 450 -> 360 raw lines"
  - "Baseline captured from pre-compaction binary e3701db4... before any Story edit and never recaptured; post-compaction binary 8998b295..."
  - "requirements-completed kept [] because ORM-01..ORM-06 are shared across Phase 11 plans and ready-ids reports them blocked until sibling plans finish"
  - "Platform adaptation: macOS bash/Node with T=/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode; no pwsh run or claimed"

patterns-established:
  - "Dead helper/version-state deletion gated on scoped zero-caller rg proof with protected JSON output preserved"
  - "Literal-aware tokenizer hash (identifiers/punctuation/punct split, comments/whitespace stripped) as whitespace-only Story compaction proof"
  - "Per-variant non-side element array (drop path containing playground-side) baseline compare by JSON.stringify + SHA-256"

requirements-completed: []

coverage:
  - id: D1
    description: "04-IN-01 dead-helper/version cleanup in model.rs and project.rs with entry_for_key retained and to_json version unchanged"
    verification:
      - kind: other
        ref: "packages/desktop: cargo check -p opencode-feature-workspace-registry --offline; cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings; cargo check -p opencode-desktop --offline; node p11_wave1_audit.cjs"
        status: pass
    human_judgment: true
    rationale: "No automated tests under packages/desktop; deletion correctness is proven by scoped zero-caller rg evidence plus build/clippy/static audit; no runtime behavior change beyond dead-code removal."
  - id: D2
    description: "Wave 1 structural audit (T/p11-verify/p11_wave1_audit.cjs) over model/maintenance/state/lib/project passes"
    verification:
      - kind: other
        ref: "node --check + node T/p11-verify/p11_wave1_audit.cjs -> p11-wave1-audit: OK"
        status: pass
    human_judgment: false
  - id: D3
    description: "Pre-footer v11.rs whitespace-only compaction 450 -> 360 raw lines with token-stream equality and variants 0..10 non-side baseline 11/11"
    verification:
      - kind: other
        ref: "node T/p11-verify/p11_tokens.cjs --check v11.rs meta.json -> p11-tokens: OK; node T/p11-verify/p11_story_compare.cjs -> non-side baseline match 11/11, p11-story-compact: OK"
        status: pass
    human_judgment: true
    rationale: "Compaction equivalence is proven structurally by tokenizer hash equality and 11/11 non-side tree hashes from the pre/post binaries; later UI plans (11-03..11-05) re-verify Story output after the footer change."
---

# Phase 11 Plan 02: 04-IN-01 cleanup + Wave 1 audit and pre-footer v11.rs compaction Summary

**Deleted the remaining 04-IN-01 dead helpers/version state after scoped zero-caller rg proof, passed the Wave 1 structural audit, and whitespace-only compacted v11.rs 450 → 360 raw lines with token-stream and variants 0..10 non-side equivalence proven**

## Performance

- **Duration:** ~4 min (single sequential execution)
- **Started:** 2027-01-01T19:03:49Z (Phase 11 execution)
- **Completed:** 2027-01-01T19:07:54Z
- **Tasks:** 2/2
- **Files modified:** 3 tracked (`model.rs`, `project.rs`, `v11.rs`); 0 new repo files
- **Commits:** 0 (per project AGENTS.md)
- **HEAD:** `1d67a967cb51bc663fc967067221d5e117628f5b` (unchanged)

## Accomplishments

- Task 1: Recorded scoped zero-caller `rg` evidence, then deleted `with_scroll_top`, the `version()` getter, the private `version: String` field/default and decode local from `model.rs` (kept `DOCUMENT_VERSION`, `to_json`'s `"version": DOCUMENT_VERSION`, `entry_for_key` and `remove` untouched) and deleted zero-caller `project::is_visible_row` (kept `group_for_directories` inline filter and imports).
- Task 1: Authored read-only `T/p11-verify/p11_wave1_audit.cjs` covering model/maintenance/state/lib/project structural facts + line budgets; prints `p11-wave1-audit: OK`.
- Task 2: Captured pre-compaction baseline for variants 0..10 at `--playground Workspaces/Registry --size 1280x2400` from binary `e3701db4...` (`T/p11-story-base/{meta.json,vN.json,vN.nonside.json}`); compacted `v11.rs` by blank-line removal and brace/header line joins only (no comment removal, no `cargo fmt`/`rustfmt`); rebuilt (`8998b295...`) and proved token hash equality plus 11/11 non-side element array hashes.

## Task Results

1. **Task 1: 04-IN-01 cleanup + Wave 1 audit** — zero-caller rg proof recorded; `model.rs` 443→422, `project.rs` 57→49; audit script OK; feature check/clippy `-D warnings` and desktop check exit 0.
2. **Task 2: pre-footer v11.rs whitespace-only compaction** — baseline captured once; `v11.rs` 450→360 raw lines (90 reclaimed, ≥80 target); `p11_tokens.cjs --check` OK; `p11_story_compare.cjs` → `non-side baseline match: 11/11` → `p11-story-compact: OK`.

## [Build/check]

Run from `packages/desktop`:

- `node --check $T/p11-verify/p11_wave1_audit.cjs && node $T/p11-verify/p11_wave1_audit.cjs` → `p11-wave1-audit: OK`
- `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ...` exit 0
- `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` → `Finished dev profile ...` exit 0
- `cargo check -p opencode-desktop --offline` → `Finished dev profile ...` exit 0 (15 pre-existing unrelated warnings, none in touched files)
- Baseline `cargo build -p opencode-desktop --offline` → exit 0; binary SHA-256 `e3701db479830335f660749da401dd17c0a3423a91b8004a7e57a327d7ca9e4e`
- Post-compaction `cargo build -p opencode-desktop --offline` → `Finished dev profile [unoptimized + debuginfo] target(s) in 7.85s` exit 0; binary SHA-256 `8998b295b009163b4dfceb4b50a69605f3157b97a7c771369bbf357290ddf532`
- `node $T/p11-verify/p11_story_base.cjs` → `p11-story-base: OK` (11 variants, viewport `[1280,2400]`, `v11_pre_lines=450`, `v11_token_sha256=c60544ac55fe722e6d9ee9812237bb70f078e6b7bbe012a9bedd91b043547280`)
- `node $T/p11-verify/p11_tokens.cjs --check apps/desktop/src/stories/shell/workspace_registry/v11.rs $T/p11-story-base/meta.json` → `p11-tokens: OK (sha256=c60544ac55fe722e6d9ee9812237bb70f078e6b7bbe012a9bedd91b043547280 tokens=15891)`
- `node $T/p11-verify/p11_story_compare.cjs` → `token stream equal`, `v11.rs raw lines: pre=450 post=360`, `non-side baseline match: 11/11`, `p11-story-compact: OK`
- Plan 11-02 Task 1 automated verify block → exit 0; Task 2 automated verify block → exit 0 (no leftover `p11-story-run-*`, forbidden-token rg empty, `v11.rs` 360 ≤ 520)
- Protected baseline check (`T/p11-verify/protected-baseline.json`, 18 files incl. `actions.rs`, `host.rs`, `path.rs`, `add_open.rs`, `probe.rs`, stories mod/order, `Cargo.toml`, `Cargo.lock`) → 0 changed

## [Code audit]

**Raw line counts (targets ≤760 / hard cap ≤800; `v11.rs` ≤520):** `model.rs` 422 (from 443), `project.rs` 49 (from 57), `maintenance.rs` 182, `state.rs` 548, `lib.rs` 613, `v11.rs` 360 (from 450); all within target.

**Scoped zero-caller `rg` evidence (captured before deletion, repo root):**

- `rg -n 'with_scroll_top' packages/desktop/features/workspace-registry packages/desktop/apps/desktop/src/workspace/registry.rs packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` → only `model.rs:185` (`pub fn with_scroll_top(&self, scroll_top: f64) -> Self`) — deleted.
- `rg -n 'fn version\(' <same paths>` → only `model.rs:191` — deleted; `rg -n '\.version\(\)' <same paths>` → zero matches.
- `rg -n 'is_visible_row' packages/desktop/features/workspace-registry packages/desktop/apps/desktop/src` → only `project.rs:16` — deleted.
- `rg -n 'entry_for_key' packages/desktop/features/workspace-registry packages/desktop/apps/desktop/src` → `model.rs:228` plus `add_open.rs:243`, `:284`, `:431`, `:576` — retained (4 callers).

**04-IN-01 cleanup confirmation:** `rg -n 'version' features/workspace-registry/src/model.rs` now returns only line 167 `"version": DOCUMENT_VERSION,` inside `to_json`; zero `with_scroll_top`, `fn version`, `version: String`, `self.version`; `entry_for_key` present; `remove` unchanged (keeps `self.expanded.remove(&key)` and `entry.removed_at.is_none()`, no maintenance/orphan call); `DOCUMENT_VERSION` literal `"workspace-registry.v1"` unchanged. `project.rs` keeps `RegistrySession`, `HostPlatform`, `directory_key`, `ServerKey` imports (all still used) and its inline visible filter; feature clippy `-D warnings` passes with zero unused-import/dead-code diagnostics.

**Wave 1 audit (`p11_wave1_audit.cjs`) facts verified:** `raw_protected_keys` (`WorkspaceEntry::from_json`, `directory_key`, empty-key filter, no `registrable`), `orphan_expanded_count`/`remove_orphan_expanded_keys` both call `is_orphan_key` (`key.is_empty() || !protected.contains(key)`), `self.expanded.retain` + `before - self.expanded.len()`; `protected_keys` unions raw with `doc.entries()`; `clean_orphan_expanded` order (`is_current` → read-only `Phase::Ready`/count-0 early return before `registry_mut()` → exactly one `registry_mut()` block with second `Phase::Ready` recheck → `remove_orphan_expanded_keys` → `removed > 0 && persists` → `storage_write_json` after the block; no `sync_scroll`/`apply_change`/`commit_candidate`); `open_maintenance_dialog` guards + `DialogState::MaintainExpanded` + `on_overlay_opened(MAINTAIN_OVERLAY_ID, None)`; `confirm_maintenance` order (`close_dialog_without_focus` before `clean_orphan_expanded`, `workspace_header_key`, `registry-add-folder-empty`); no `scopes.values`/`scopes.iter`; `registry_mut(` occurrences ≤3; `state.rs` `raw_protected` field/`BTreeSet::new()`, `MaintainExpanded { scope, generation, return_focus }`, all 7 `DialogState` helpers include it with no `_ =>`, `maintenance_dialog_open`; `lib.rs` `pub mod maintenance;`, `MAINTAIN_OVERLAY_ID` literal `dialog.workspace_registry.maintain_expanded`, six maintenance re-exports + `raw_protected_keys`, `raw_protected_keys` in `install` and both persistent `hydrate_scope` arms, `#![forbid(unsafe_code)]`; `project.rs` no `is_visible_row`; all five files ≤800 lines.

**Forbidden surfaces:** no `#[test]`/`#[cfg(test)]`/`use crate::*`/`#[allow(dead_code)]`/`std::time::Instant`/`SystemTime` in touched files; no tests added; no dependencies/Cargo.toml/Cargo.lock edits; no new `struct App` fields; no `cargo fmt`/`rustfmt`; `git diff --cached --name-only` empty.

**Edge probe accounting:** the 16 unresolved spec-less edge-probe items for ORM-01..ORM-06 remain surfaced in `11-01-PLAN.md` and the remaining 9 ORM-07..ORM-09 items in `11-03-PLAN.md` (16 + 9 = 25, zero drops); this plan adds cleanup/compaction only, introduces no new probe items, and upgrades none to a plain truth or backstop.

**Prohibitions (judgment):** `entry_for_key` kept; `model::remove`/`actions.rs` untouched; persisted `"version": DOCUMENT_VERSION` output unchanged; no `#[allow(dead_code)]`/tests/unwrap/expect/panic/assert/wildcard or aliased imports/`std::time` added; zero new dependencies/`Cargo.toml`/`Cargo.lock`/struct App edits; no `git add`/`git commit`; no `cargo fmt`/`rustfmt`; compaction changed no token, string literal, label, color, element/evaluation order.

**Platform adaptation:** macOS checkout has no `pwsh`; all commands run via bash/Node/cargo from `packages/desktop` using external temp `T=/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode`. `pwsh` was not run and is not claimed.

## [Model/Story prep]

**Compaction line counts:** `v11.rs` pre `450` raw lines → post `360` raw lines (90 lines reclaimed: 17 blank lines removed + closing-brace lines joined onto previous lines + opening `{` headers joined with their first body line; comments untouched; `cargo fmt`/`rustfmt` not run).

**Token SHA-256 equality:** pre = post = `c60544ac55fe722e6d9ee9812237bb70f078e6b7bbe012a9bedd91b043547280` (15891 tokens, `p11_tokens.cjs --check` → `p11-tokens: OK`).

**Variants 0..10 non-side element array hashes (JSON.stringify + SHA-256; baseline == post-compaction, 11/11):**

| Variant | Name | non-side SHA-256 | Match |
|---------|------|------------------|-------|
| 0 | Empty | `d4090150c7a4aba0524df4055779122dbf5f1c789b151ac09e84f490423b0f24` | ✓ |
| 1 | Lifecycle | `dfc10136e567aab9cd70426b843856d4fa229d2e710025fe84e4bb9936839fc1` | ✓ |
| 2 | Damaged document | `75daa1648c68f9ba19b48f6ec8329c09c83ea28549d906570360b2bbea0825dd` | ✓ |
| 3 | No-op guard | `20d90ff214e25200a4874b8078ab6b2b278f902fe836199ecd668a6b6dd5525a` | ✓ |
| 4 | Sorting, fold and scroll | `57106cf88c1e1f780f3f059499278903cd586ec91244602d6f9cb79b42313428` | ✓ |
| 5 | Path boundaries | `7e95c9d799090bbe2b732e8e8f55bbd50339582550877c74cb7d86abdf34ec50` | ✓ |
| 6 | Status & time | `1f81dab252b93d19161aa1c113d9aa1d92df800eb53a056e972af0716370f073` | ✓ |
| 7 | Scroll restore & retry | `44555e1686323be8de1b8c61302eda7cd1854591097c2ddd33af6d9914137f74` | ✓ |
| 8 | Availability | `2a655c5b24da1ccfea0a3ebd9881ec8e91d4f532f6c677fcd4d6407c8c847e8e` | ✓ |
| 9 | Waterline | `d0445521742c37c185a46a298a148e4197c2ff32e2d390b4c80e843b4ae060b3` | ✓ |
| 10 | Add auto-open | `cc4244a3de9abc6aab6acf34399684e4d13eae7c772c556fe1d94019bbbb199f` | ✓ |

Baseline flags `["--playground","Workspaces/Registry","--size","1280x2400"]`, viewport `[1280,2400]`, 11 variant names; baseline binary `e3701db479830335f660749da401dd17c0a3423a91b8004a7e57a327d7ca9e4e`, post-compaction binary `8998b295b009163b4dfceb4b50a69605f3157b97a7c771369bbf357290ddf532`. Per-run `T/p11-story-run-*` scratch removed; `T/p11-story-base` and `T/p11-verify` retained for later Phase 11 plans (cleanup in 11-06).

## Repo diff confirmation

- Tracked modifications added by this plan: `model.rs`, `project.rs`, `v11.rs` (plus pre-existing uncommitted Phase 10/11-01 working-tree changes preserved untouched).
- No new repository files; external temp only (`T/p11-verify/{p11_wave1_audit.cjs,p11_tokens.cjs,p11_story_base.cjs,p11_story_compare.cjs}`, `T/p11-story-base/*`; pre-existing `protected-baseline.json` unchanged).
- `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` unchanged; zero `git add`/`git commit`; `commits: 0`.

## Deviations from Plan

- None affecting behavior. Two minor implementation notes: (1) the compaction transformation also joined opening `{` header lines with their first body line (whitespace-only, token hash proven identical), reaching 360 lines (90 reclaimed vs ≥80 target); (2) the temporary pre-compaction copy used while verifying was removed after the proof, leaving only the plan-listed temp artifacts.
- **Shared requirements not marked complete:** `requirements.ready-ids` reported ORM-01..ORM-06 blocked (shared across Phase 11 plans), so `requirements-completed: []`.
- **`commits: 0`:** Per plan output and global AGENTS.md, no task or metadata commits were made.

## Issues Encountered

- None blocking. No checkpoint reached; no auth gate; no package installation.

## Next Phase Readiness

- Ready for Plan 11-03 (production footer maintenance entry/dialog overlay/i18n) and later Story variant 11 work: `v11.rs` is at 360/520 with 160 lines headroom; pre-UI baseline `T/p11-story-base/*` is available read-only for 11-04/11-05.
- `04-IN-01` remaining cleanup is complete in the files assigned to this plan (`model.rs`, `project.rs`); `entry_for_key` retained for `add_open.rs`.

---

*Phase: 11-expanded-api-ui*
*Completed: 2027-01-02*

## Self-Check: PASSED

- Touched files exist: `packages/desktop/features/workspace-registry/src/model.rs` (422 lines), `project.rs` (49), `packages/desktop/apps/desktop/src/stories/shell/workspace_registry/v11.rs` (360); `11-02-SUMMARY.md` exists.
- `uat.classify-coverage` returned `missing_block: false`, `errors: []`, total 3 deliverables; D1/D3 carry `human_judgment: true` + rationale, D2 auto-passed.
- Plan Task 1 and Task 2 automated verify blocks exit 0; `p11_wave1_audit.cjs` → `p11-wave1-audit: OK`; `p11_tokens.cjs --check` → `p11-tokens: OK`; `p11_story_compare.cjs` → `non-side baseline match: 11/11`, `p11-story-compact: OK`.
- Feature `cargo check`, feature `cargo clippy --no-deps --offline -- -D warnings`, `cargo check -p opencode-desktop --offline`, `cargo build -p opencode-desktop --offline` all exit 0.
- Protected baseline 18 files → 0 changed; `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; `commits: 0`; no git add/commit performed.
- STATE.md and ROADMAP.md updated via `gsd_run query` state/roadmap verbs.
