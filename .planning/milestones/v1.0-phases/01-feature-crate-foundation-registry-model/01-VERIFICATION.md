---
phase: 01-feature-crate-foundation-registry-model
verified: 2026-12-28T17:26:47Z
status: passed
score: 8/8 must-haves verified
covered_files:
  - .planning/phases/01-feature-crate-foundation-registry-model/01-01-PLAN.md
  - .planning/phases/01-feature-crate-foundation-registry-model/01-01-SUMMARY.md
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/features/workspace-registry/src/model.rs
  - packages/desktop/features/workspace-registry/src/path.rs
covered_digest: "v4:sha256:0596e0c5eab537bb8e766d30852665079a0e4bdb05200466142efc8b4c6bb54b"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: passed
  previous_score: 8/8
  gaps_closed: []
  gaps_remaining: []
  regressions: []
decision_coverage:
  honored: 5
  total: 5
  not_honored: []
deferred:
  - truth: "Registry scroll persistence and change-gated scroll writes (previously `actions.rs::set_scroll_top` reported `changed: false` while mutating scrollTop)"
    addressed_in: "Phase 3"
    evidence: "Phase 3 fixed `actions.rs::set_scroll_top` (now sets `scroll.saved` after `apply_change`); current Story `s` reports `Advance the saved scroll position changed: true` with scrollTop 40 -> 45. Real-host scroll persistence remains under the Phase 3 human gate / Phase 5 evidence archive."
  - truth: "Real-host persistence evidence for Registry document writes/restart persistence (REG-07 writes storage; REG-08 persists across restart)"
    addressed_in: "Phase 3 / Phase 5"
    evidence: "Phase 3 success criteria 3 and 5 (03-REAL-HOST-GATE.md; real-host observations still pending/blocked under Phase 3 human verification); Phase 5 success criteria cover the retained-scope acceptance and three-evidence-class archive."
---

# Phase 1: Feature Crate Foundation & Registry Model Verification Report

**Phase Goal:** A buildable, isolated `opencode-feature-workspace-registry` crate whose registry model, directory normalization, tolerant decoding, and locked remove no-op semantics are correct and observable through the registered `Workspaces/Registry` Story.
**Verified:** 2026-12-28T17:26:47Z
**Status:** passed
**Re-verification:** Yes — stale-refresh against the current on-disk codebase. Since the prior report (`2026-12-27T04:45:30Z`), later-phase commits changed `workspace_registry.rs` (Phase 2 `fc150aea79`, Phase 4 `df2ffc21e6`) and the crate's later-phase files; `model.rs`/`path.rs` are unchanged since the Phase 1 fix commits. Current 8/8 truths re-verified directly; no regressions found.

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Platform-aware decode accepts only registrable directories, normalizes accepted `entry.directory` spelling (Win32 slash/drive/UNC, POSIX case preserved), filters invalid records before duplicate bookkeeping, and keeps the first valid record for duplicate normalized keys (D-05). | ✓ VERIFIED | `model.rs:102-127` filters `WorkspaceEntry::from_json` first, then `registrable`, `normalize_directory`, `directory_key`, `seen` check/push, and normalized assignment. `path.rs:46-97` preserves raw non-empty whitespace and rejects leading-space/device/pseudo-UNC paths; `model.rs:133-146` also normalizes platform-aware `expanded` keys. Headless `Path boundaries` render shows `D:/work/alpha`, `C:/work`, `C:/`, `//server/share`, preserved `C:/work ` with trailing-space title, `D:/work/delta` from `d:\work\\delta\` with supplied title `Normalized delta`, drops duplicate `alpha`, relative/empty/blank, leading-space, and device/pseudo-UNC fixtures, and persists normalized expanded key `D:/work/delta`. |
| 2 | Document writes use fixed version `workspace-registry.v1`; missing/non-string/unknown versions never discard recoverable `entries`/`scrollTop`/`expanded` (D-02/D-03). | ✓ VERIFIED | `model.rs:10` `DOCUMENT_VERSION = "workspace-registry.v1"`; `model.rs:160-167` `to_json` always writes that fixed version; `model.rs:147-151` version decode is independent of entries/scrollTop/expanded. Headless legacy trigger `l` (no version) renders `"version": "workspace-registry.v1"` with entries and `scrollTop: 24` intact. |
| 3 | Malformed entries drop only invalid records, invalid `scrollTop` falls back to default, malformed `expanded` degrades per-entry or to an empty map without affecting `entries`/`scrollTop`, and legacy documents missing `expanded` decode collapsed. | ✓ VERIFIED | `model.rs:22-43` validates entries per record and treats damaged `removedAt` as absent; `model.rs:128-146` sanitizes scrollTop (`finite && >= 0`), filters expanded to boolean `true`, and normalizes keys on platform-aware decode. Headless `Damaged document` base render keeps `Recovered alpha`, drops beta missing title, scrollTop `0`, keeps only `D:/work/alpha: true`; trigger `c` renders entries alpha/beta, `scrollTop: 32`, `expanded: {}`; trigger `l` renders entries Legacy alpha/beta, `scrollTop: 24`, `expanded: {}`. |
| 4 | Locked ADR remove semantics hold: only the first valid removal of an existing visible record sets `removedAt`, clears its own `expanded` key, reports changed, and writes; repeated removal, unregistrable path, or unmatched directory (including an orphan `expanded` key) is a full no-op with no key/timestamp change and no write. | ✓ VERIFIED | `model.rs:272-290` returns false before touching `expanded` for unregistrable/already-removed/unmatched; only the matched visible row gets `removedAt` and `self.expanded.remove(&key)` (key is `directory_key`, matching normalized decode keys). `actions.rs:138-141,184-230` routes `remove_in` through change-gated `apply_change` (returns false before write). Headless `No-op guard`: `x` first removal true, own `D:/work/alpha` key removed while orphan keys (`""`, `D:/work/beta`, `D:/work/gamma`, `relative/path`) remain; `x+t` repeat false, `t` already-removed false, `b` unregistrable false, `g` unregistered gamma with orphan key false — JSON unchanged in each no-op case. |
| 5 | Rename updates only the local title; trim-empty, unchanged, and not-found stay false with no write; duplicate titles are allowed. | ✓ VERIFIED | `model.rs:293-307` trims, rejects empty, finds by key, rejects unchanged, updates only `title`, has no uniqueness check. `actions.rs:143-152` uses `apply_change` so false returns before any write. Headless observations: `n` true with title `Renamed locally` (other entry unchanged including `removedAt: 30`); `f` trim-empty false; `h` unchanged false; `m` missing false; Sorting `q` true with rows `Beta`, `Beta`, `Gamma`. |
| 6 | Directory normalization and default titles follow REG-02/D-04; duplicate/trailing separators collapse, Win32 backslash unifies to slash with uppercase drive and preserved `C:/` and `//` UNC roots, POSIX stays case-sensitive, empty/whitespace/relative paths rejected, roots resolve to `/`, `C:`, or UNC share's last segment; alias limitation documented; server spelling calibration (`adopt_directory`/`sync_spelling`) audited as same-key-only, no-cross-row, empty-list fallback, unchanged no-write. | ✓ VERIFIED | `path.rs:132-213` pure syntactic implementation: preserves significant whitespace in non-empty paths, rejects leading-space/relative/empty/whitespace-only/NUL; Win32 rejects `\\?\`, `\\.\`, `//C:/work`, and malformed UNC server/share; POSIX keeps `/work/alpha ` distinct from `/work/alpha`; `default_title` preserves trailing spaces and roots (`/`, `C:`, UNC share). `path.rs:1-8` documents symlink/8.3/case-insensitive alias limitation and `path.rs:22-39` documents `HostPlatform::current()` wasm32/remote-server limitation. Headless `Path boundaries` render prints `C:/work`, `C:/`, `//server/share`, `[work ]`, `[alpha ]`, `distinct key from /work/alpha: true`, leading-space rejected `true`, device/pseudo-UNC rejected `true`, expanded raw keys normalized, and roots/titles. `model.rs:351-376` `adopt_directory` checks registrable/same `directory_key`/missing/unchanged; `actions.rs:266-321` `sync_spelling` returns false without write on empty `session_rows` (`loaded_directories` empty), matches only same normalized key, calls only `adopt_directory` inside `apply_change`. |
| 7 | `Workspaces/Registry` Story is registered and interactively demonstrates empty, lifecycle, damaged document, no-op guard (including untouched orphan expanded key), path boundaries (Win32 drive/UNC, POSIX case, duplicate/trailing separators, rejected paths, default titles), and sorting/fold/scroll, and explicitly labels itself as model/Story evidence only. | ✓ VERIFIED | Registered in `stories/order.rs:152`, `stories/shell/mod.rs:17`, and `workspace_registry.rs:631-633`; `--list-stories` includes `"path": "Workspaces/Registry"`. Current Story (633 lines) retains all six Phase 1 variants and triggers, with an additive Phase 4 `Status & time` variant (index 6) and `y` trigger; Phase 1 variant names/order remain `Empty`, `Lifecycle`, `Damaged document`, `No-op guard`, `Sorting, fold and scroll`, `Path boundaries`. All Phase 1 variants exercised headlessly on the current binary; module header lines 1-3 and rendered evidence line (`workspace_registry.rs:484-487`) state model/Story evidence only (`persists() == false`). |
| 8 | Crate stays isolated and buildable: `#![forbid(unsafe_code)]`, zero cross-feature deps, single files ≤800 lines, only existing layer/Rune deps, pinned Rune unchanged, runtime state in `StateSlots`, no new `struct App` fields, no automated tests under `packages/desktop`, and later-phase wiring untouched (D-01). | ✓ VERIFIED | `features/workspace-registry/Cargo.toml:9-17` lists only existing `opencode-{i18n,kernel,kit,ui}`, Rune workspace crates, and `serde_json`; `lib.rs:8` has `#![forbid(unsafe_code)]`; line counts `model.rs` 407, `path.rs` 213, `workspace_registry.rs` 633 (all ≤800; guardrails reports 0 files >800 across features/crates); all 23 workspace Rune dependency lines use rev `591bc516d500b169855c176a50eab40f38c11dec`; `workspace/registry.rs:26,512` declares and registers `Slot<RegistryState>` `WORKSPACE_REGISTRY`; `pwsh scripts/guardrails.ps1` passes `14/14` (arch-check 93/94 App fields, 0 cycles, 0 cross-feature deps, zero-tests check pass; stories 146 registered / 146 ordered); `Cargo.lock:1728-1739` lists only `opencode-feature-workspace-registry` with those deps. Current working-tree build, clippy, web check, and headless Story runs pass with no Phase 1 regression. |

**Score:** 8/8 truths verified (0 present, behavior-unverified)

### Focused Re-Verification Checks (Post-Review Fixes & Later-Phase Regression)

| Check | Evidence | Status |
|-------|----------|--------|
| Path whitespace identity (CR-01) | `path.rs:42-130` no longer trims non-empty path identity; leading-space paths rejected by `registrable`; Story renders `C:/work ` / `[work ]` and POSIX `[alpha ]` with `distinct key from /work/alpha: true`, leading-space rejection `true` | ✓ VERIFIED |
| Expanded key normalization (CR-02) | `model.rs:133-146` normalizes platform-aware `expanded` keys via `directory_key`; Story `Path boundaries` fixture raw key `d:\work\\delta\` renders persisted `expanded` key `"D:/work/delta": true`; `remove` uses normalized `key` at `model.rs:288` | ✓ VERIFIED |
| Device/extended/pseudo-UNC rejects (WR-01) | `path.rs:69-94` rejects server `.`/`?`, server/share containing `:`, so `\\?\C:\work`, `\\.\pipe`, `//C:/work`, `\\?\UNC\server\share` are not registrable; Story renders `Win32 device/extended/pseudo UNC rejected: true` and drops fixture entries | ✓ VERIFIED |
| Contiguous `apply_order` (WR-02 + residual WR-01) | `model.rs:309-348` constructs `visible_keys` from `removed_at.is_none()` entries, skips unregistrable/invisible/duplicate input keys, assigns contiguous `next` from `0.0` only to visible listed keys, leaves removed/unlisted unchanged; Story trigger `o` reverses visible rows and reports `changed: true` with contiguous orders 0/1/2 | ✓ VERIFIED (code audit + Story `o`) |
| Story operation labels (WR-04) | `workspace_registry.rs:40-176` trigger labels describe actual operations; headless outputs show updated labels and expected `changed` outcomes for `a,d,u,f,o,s,g,c,l,n,h,m,x,t,b,q,e` | ✓ VERIFIED |
| Later-phase additive changes | `fc150aea79` (Phase 2) only added the registry-mode gate call near Story reset; `df2ffc21e6` (Phase 4) added the `Status & time` variant/view and `y` trigger without touching Phase 1 variants, fixtures, or labels; Phase 3 `actions.rs` fixed the scroll ordering; current working-tree changes in `lib.rs`/`row_view.rs`/`state.rs` are Phase 4 focus-restore work and do not alter Phase 1 model/Story behavior (re-run build + headless Story confirms) | ✓ VERIFIED |
| Evidence discipline | Only model/Story and build/check evidence recorded; no real-host persistence claim; no automated tests added; later-phase wiring baseline untouched by Phase 1 | ✓ VERIFIED |

### Deferred Items

Items not yet met in Phase 1 but explicitly addressed in later milestone phases.

| # | Item | Addressed In | Evidence |
|---|------|-------------|----------|
| 1 | Registry scroll persistence / change-gated scroll writes (previous `set_scroll_top` ordering warning is fixed in Phase 3) | Phase 3 | Phase 3 `actions.rs:39-50` fixes the ordering; current Story `s` reports `changed: true`, scrollTop 40 -> 45. Real-host scroll persistence still under Phase 3 human gate / Phase 5 archive. |
| 2 | Real-host persistence evidence for Registry writes/restart (REG-07 storage write, REG-08 persists across restart) | Phase 3 / Phase 5 | Phase 3 success criteria 3/5 (`03-REAL-HOST-GATE.md`; observations pending/blocked under Phase 3 human verification); Phase 5 retained-scope acceptance and evidence-class archive. |

### Advisory (New Scope, Unevidenced)

New-scope findings from Step 7 with no deterministic evidence — reported, not blocking.

| # | Finding | Category | Why Advisory |
|---|---------|----------|--------------|
| — | None | — | — |

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `packages/desktop/features/workspace-registry/src/model.rs` | Tolerant registry document model and pure mutations | ✓ EXISTS + SUBSTANTIVE + WIRED | 407 lines; `WorkspaceEntry`, `WorkspaceRegistry`, `DOCUMENT_VERSION`, `from_json`/`from_json_for`, `decode`, `to_json`, `register`, `remove`, `rename`, `apply_order`, `adopt_directory`, `set_scroll_top`, `set_expanded`, `visible`; exported by `lib.rs:29`; used by `actions.rs` and Story; normalized expanded keys and contiguous visible-only `apply_order` present. |
| `packages/desktop/features/workspace-registry/src/path.rs` | Platform-aware normalization, identity, rejection, default title, alias limitation doc | ✓ EXISTS + SUBSTANTIVE + WIRED | 213 lines; no `std::path`/fs; imported by `model.rs:6`, exported by `lib.rs:30-32`, used by Story; whitespace identity, device/UNC rejects, alias and `HostPlatform::current()` limitations documented. |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | Registered interactive `Workspaces/Registry` Story with model/Story evidence label and scenarios | ✓ EXISTS + SUBSTANTIVE + WIRED | 633 lines; six Phase 1 variants plus additive Phase 4 `Status & time`; neutral trigger labels, host-consistent fixtures, expanded-key/whitespace/device-path examples, whole-corrupt/legacy triggers, operation outcomes, evidence label; registered at lines 631-633 and `order.rs:152`; headless renders/scripts re-verified. |
| `packages/desktop/features/workspace-registry/Cargo.toml` | Isolated feature manifest with existing dependencies only | ✓ EXISTS + SUBSTANTIVE + WIRED | Workspace member `packages/desktop/Cargo.toml:47`; app dependency `apps/desktop/Cargo.toml:87`; lockfile entry `Cargo.lock:1728-1739` adds only path package deps. |
| `packages/desktop/features/workspace-registry/src/lib.rs` | Crate root, unsafe forbid, exports, install/poll | ✓ EXISTS + SUBSTANTIVE + WIRED | `#![forbid(unsafe_code)]` line 8; exports model/path/host/state; `install` line 58 uses `from_json_for`; hydration/poll baseline retained. |
| `packages/desktop/features/workspace-registry/src/actions.rs` | Change-gated actions, spelling sync, remove/rename entry points | ✓ EXISTS + SUBSTANTIVE + WIRED (audited) | `apply_change` (`184-230`) and `register_in` (`89-136`) write only when changed/persists/phase allows; `remove_in`/`rename_in`/`reorder_in`/`set_expanded_in` use `apply_change`; `sync_spelling` (`266-321`) same-key/empty-list behavior audited; `set_scroll_top` (`39-50`) fixed in Phase 3. |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | StateSlots slot and thin host adapter | ✓ EXISTS + SUBSTANTIVE + WIRED (baseline) | `WORKSPACE_REGISTRY` slot line 26, registration line 512; adapter baseline unchanged by Phase 1 fixes. |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|----|--------|---------|
| `model.rs` | `path.rs` | `normalize_directory` / `directory_key` / `registrable` / `default_title` drive platform-aware decode, identity, rejection, default titles | ✓ WIRED | Import at `model.rs:6`; calls in `decode` (`115-124`), `register` (`226-250`), `remove` (`273-288`), `rename` (`298-305`), `apply_order` (`312-337`), `adopt_directory` (`357-375`); expanded key normalization uses `directory_key` (`141`). |
| `workspace_registry.rs` (Story) | `model.rs` | `install`/`from_json_for` decodes fixtures and register/remove/rename/reorder/set_expanded/set_scroll_top exercise pure model | ✓ WIRED | Imports `WorkspaceRegistry`, `install`, `normalize_directory`, `default_title`, `directory_key`, `registrable` at lines 5-8; triggers call `opencode_feature_workspace_registry::{register,remove,rename,reorder,set_expanded,set_scroll_top}`; view reads slot registry and `to_json`; headless trees confirm rendered rows/JSON. |
| `stories/order.rs` | `stories/shell/workspace_registry.rs` | `Workspaces/Registry` registration matches stories order table | ✓ WIRED | `order.rs:152` `"Workspaces/Registry"`; `stories/shell/mod.rs:17`; `register!` path at `workspace_registry.rs:631-633`; guardrails tables-check reports `146 registered, 146 ordered`. |
| `model.rs` | `actions.rs` | Pure model returns `changed`/`RegisterResult`; actions enforce change-gated writes | ✓ WIRED | `remove_in`/`rename_in`/`reorder_in`/`set_expanded_in`/`adopt_directory` use `apply_change`; `register` uses `register_in` with equivalent inline change-gate; both return before `storage_write_json` on false. Story `s` now reports changed true after Phase 3 fix. |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| `Workspaces/Registry` Story view | visible entries + persisted JSON | Fixture document installed through `install` → `WorkspaceRegistry::from_json_for` (decode) → `view` → `visible()` / `to_json()` | Yes for in-memory model document (fixture is the input; `persists() == false`, no storage writes) | ✓ FLOWING (model/Story evidence) |
| `actions.rs` persistence path | JSON document written to host | Model mutation result gated by `apply_change`/`register_in` when `changed && persists && phase allows` | Code-audited only in Phase 1; fixture host `persists() == false` never writes | ✓ WIRED (real-host execution deferred to Phase 3/5) |

### Behavioral Spot-Checks

Run from repository root with `cd packages/desktop && ...`; all commands independently re-run during this refreshed verification against the current tree/binary.

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Feature crate compiles | `cargo check -p opencode-feature-workspace-registry --offline` | `Finished dev profile ... in 1.68s`, exit 0 | ✓ PASS |
| Feature crate lint clean | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | `Finished dev profile ... in 1.61s`, exit 0, zero diagnostics | ✓ PASS |
| Desktop app checks | `cargo check -p opencode-desktop --offline` | `Finished dev profile ... in 2.07s`, exit 0 (pre-existing unrelated warnings) | ✓ PASS |
| Guardrails 14/14 | `pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 1.0s)`; arch-check 93/94 App fields, 0 files >800, 0 cycles; stories 146/146; private strings 1632 files 0 errors | ✓ PASS |
| Web wasm + clock check | `pwsh scripts/web.ps1 -Check` | exit 0; `Finished dev profile ... in 1.54s`; `web clock: 2086 files in 60 crates, no std::time::Instant or SystemTime::now` | ✓ PASS |
| Story registered | `target/debug/opencode-desktop.exe --list-stories` | exit 0; output includes `"path": "Workspaces/Registry"` | ✓ PASS |
| Empty variant | `--fixture ... --playground "Workspaces/Registry" --variant "Empty" --frames 1 --tree ...` | `(empty)`; JSON `version: workspace-registry.v1`, `entries: []`, `scrollTop: 0`, `expanded: {}`; `Last operation: none changed: none` | ✓ PASS |
| Path boundaries Story render | `--variant "Path boundaries" --frames 1 --tree ...` | Visible rows `D:/work/alpha`, `C:/work`, `C:/`, `//server/share`, `D:/work/delta`, `C:/work `; leading-space/device/pseudo-UNC/relative/empty/blank/duplicate dropped; persisted normalized dirs + expanded keys `D:/work/alpha`, `D:/work/delta`, `relative/path`; view shows whitespace/roots/device/expanded examples and evidence label | ✓ PASS |
| Damaged document Story base + triggers | `--variant "Damaged document"` and scripts `c` / `l` | Base: keeps `Recovered alpha`, drops beta missing title, scrollTop `0`, expanded only `D:/work/alpha`; `c`: entries alpha/beta, `scrollTop: 32`, `expanded: {}`; `l`: entries Legacy alpha/beta, `scrollTop: 24`, `expanded: {}`, version `workspace-registry.v1` | ✓ PASS |
| Lifecycle triggers | `--variant "Lifecycle"` scripts `a,d,u,f,n,h,m` | `a` new gamma true; `d` visible alpha false; `u` restore removed beta true with original `Custom beta`; `n` rename true `Renamed locally`; `f` trim-empty false; `h` unchanged false; `m` missing false | ✓ PASS |
| No-op guard triggers | `--variant "No-op guard"` scripts `x`, `x+t`, `t`, `b`, `g` | `x` first removal true, own alpha key removed, orphan keys (`""`, `D:/work/beta`, `D:/work/gamma`, `relative/path`) kept; `x+t`/`t`/`b`/`g` all false with JSON unchanged | ✓ PASS |
| Sorting/fold/scroll triggers | `--variant "Sorting, fold and scroll"` scripts `q,o,e,ee,s` | `q` duplicate title true (`Beta`, `Beta`, `Gamma`); `o` reverse true contiguous orders 0/1/2; `e` fold on true adds beta key; `ee` false removes beta key with alpha key preserved; `s` changed true scrollTop 40 -> 45 (Phase 3 fix confirmed) | ✓ PASS |

### Probe Execution

N/A — no probe scripts or probe-based verification criteria are declared for this model/Story phase.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| PLUGIN-02 | 01-01 | Isolated feature crate with `#![forbid(unsafe_code)]`, zero cross-feature deps, files ≤800 lines, StateSlots, no new App fields | ✓ SATISFIED | `Cargo.toml:9-17`; `lib.rs:8`; line counts 407/213/633 (max crate file under 800); `workspace/registry.rs:26,512`; guardrails arch-check 40 features, 32 crates, 93/94 fields, 0 files >800, 0 cycles |
| PLUGIN-06 | 01-01 | No private env vars/local absolute paths; no personal paths/credentials/real session IDs in logs/diagnostics | ✓ SATISFIED | Grep over crate/Story for `std::env`/logging/personal paths found none; Story fixtures use neutral `D:\work\...`, `/work/...`, `C:/`, `//server/share`; guardrails private-strings 0 errors over 1632 files |
| PLUGIN-07 | 01-01 | Registered interactive Story covering required states; not treated as real-host persistence evidence | ✓ SATISFIED | `--list-stories` contains `Workspaces/Registry`; headless renders/triggers exercise Empty, Lifecycle, Damaged document, No-op guard, Sorting/fold/scroll, Path boundaries (plus additive Phase 4 Status & time); evidence label present in module docs and rendered view; no real-host claim |
| PLUGIN-08 | 01-01 | No new third-party deps in core; feature depends only on existing layer crates; pinned Rune unchanged | ✓ SATISFIED | Feature deps only existing workspace layer/Rune crates plus `serde_json`; `Cargo.lock:1728-1739` lists only those; all 23 Rune dependency lines use rev `591bc516d500b169855c176a50eab40f38c11dec`; guardrails single-rev-pin passes |
| REG-01 | 01-01 | Entry/document shape and `workspace-registry.v1` version; normalized directory PK; expanded keyed by normalized directory | ✓ SATISFIED | `model.rs:12-19,66-75,102-167`; `to_json` writes fixed version; decode normalizes directory and platform-aware expanded keys; `expanded` keys use `directory_key`; `host.rs` storage key; Story Path boundaries shows normalized expanded key |
| REG-02 | 01-01 | Normalization, identity, rejection, default titles, known limitations, server spelling calibration | ✓ SATISFIED | `path.rs:1-213`; whitespace identity preserved; device/pseudo-UNC rejected; Story Path boundaries render; `adopt_directory`/`sync_spelling` code-audited same-key/no-cross-row/empty-list fallback/unchanged no-write; reject paths return false before actions write |
| REG-04 | 01-01 | Tolerant decode for entries, scrollTop, expanded, legacy missing expanded | ✓ SATISFIED | `model.rs:22-43,102-158`; headless Damaged document base + `c` + `l` observations |
| REG-07 | 01-01 | Locked ADR first valid removal vs complete no-op including orphan keys | ✓ SATISFIED | `model.rs:269-290`; change-gated actions path; headless No-op guard `x`/`x+t`/`t`/`b`/`g`; normalized expanded key removal matches decode; real-host write proof deferred to Phase 3/5 |
| REG-08 | 01-01 | Rename only local title; trim-empty/unchanged/missing no-op; duplicates allowed | ✓ SATISFIED | `model.rs:292-307`; headless triggers `n`/`f`/`h`/`m`/`q`; model touches only `title`; restart persistence real-host proof deferred to Phase 3/5 |
| REQ-plugin-isolation | 01-01 | Isolated plugin-like crate, existing functionality not broken, merge conflicts minimized | ✓ SATISFIED | Phase 1 commits touch only `model.rs`, `path.rs`, `workspace_registry.rs`; registration limited to existing workspace/Story entries; cargo check/build, web check, guardrails pass; later-phase wiring additive and current tree unregressed |

**Coverage:** 10/10 requirements satisfied for Phase 1 scope. All Phase 1 requirement IDs from `REQUIREMENTS.md` traceability appear in the plan's `requirements` frontmatter; 0 orphaned requirements. Real-host persistence/restart evidence is not claimed in Phase 1 and remains for Phase 3/5.

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts. (5/5 honored; not_honored: `[]`.)

- **D-01:** Existing baseline preserved; Phase 1 plan/fix commits touch only the three planned files; later-phase changes (Story variant, crate Phase 4 work) are additive and current build/Story checks pass.
- **D-02:** `to_json` writes fixed `"version": "workspace-registry.v1"` (`model.rs:10,162`).
- **D-03:** Missing/non-string/unknown version decode tolerates and never blocks entries/scrollTop/expanded; legacy Story `l` shows normalized write version (`model.rs:147-151`).
- **D-04:** `default_title` handles `/`, `C:`, UNC share last segment, leaf, and significant trailing whitespace (`path.rs:101-130`); Story renders examples.
- **D-05:** Invalid records filtered before `seen`; first valid duplicate normalized key kept (`model.rs:111-126`); Story duplicate-key fixture shows duplicate dropped.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| Phase 1 target files (`model.rs`, `path.rs`, `workspace_registry.rs`) and crate files | — | No `TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/placeholder markers; no stub returns; no assertions/tests | ℹ️ None | Clean |
| `packages/desktop/features/workspace-registry/src/actions.rs` | 39-50 | Previous `set_scroll_top` ordering warning (`scroll.saved` set before `apply_change`/`sync_scroll`) | ✓ Resolved (Phase 3) | Current code sets `scroll.saved` after `apply_change`; Story `s` reports `changed: true` with scrollTop 40 -> 45; no Phase 1 impact |

**Anti-patterns:** 0 blockers, 0 warnings in Phase 1 files.

### Non-Blocking Review Advisories (from 01-REVIEW.md)

The 4 Info findings remain non-blocking and out of Phase 1 scope; none affects Phase 1 must-haves or requirements:

| ID | File | Advisory | Disposition |
|----|------|----------|-------------|
| IN-01 | `path.rs:22-39` | `HostPlatform::current()` falls back to client build target (`wasm32`→`Linux`; remote cross-OS uses client target); host adapter still calls fallback | Documented Phase 1 limitation (WR-03 resolved in docs); later host-wiring follow-up to supply active server platform via `WorkspaceRegistryHost::host_platform` |
| IN-02 | `model.rs:73-74,147-151,177-179,214-218` | `version()` / `entry_for_key` unused; `version` read from decode but `to_json` always writes fixed `DOCUMENT_VERSION` | Non-blocking; keep fixed write; remove/tighten or document when a consumer exists |
| IN-03 | `path.rs:150-152` | `normalize_posix` retains unreachable `if out == "//"` branch after trailing-slash loop | Non-blocking cleanup candidate; normalization output unchanged |
| IN-04 | `model.rs:89-127` | Public platform-less `from_json` raw variant bypasses REG-02/D-05; hosts use `from_json_for` | Non-blocking; retain raw doc or tighten visibility later to prevent host misuse |

### Limitations & Evidence Class Separation

- **Build/check evidence (independently re-run on current tree):** feature `cargo check`, feature clippy `-D warnings`, `cargo check -p opencode-desktop`, `pwsh scripts/guardrails.ps1` (14/14), `pwsh scripts/web.ps1 -Check` (wasm32 + web clock), and `--list-stories` all pass.
- **Model/Story evidence:** `Workspaces/Registry` fixture is in-memory (`persists() == false`); headless `--playground`/`--variant`/`--script`/`--tree` runs observed the rendered model outputs and operation outcomes on the current binary (built from the current working tree). This is **not** real-host SQLite/localStorage persistence evidence.
- **No real-host evidence claimed:** native SQLite full exit/restart, Web localStorage reload, and real local + non-local server scope isolation remain Phase 3 (early real-host persistence gate; see 03-VERIFICATION.md `human_needed`) and Phase 5 (retained-scope acceptance/evidence archive). REG-07 storage write and REG-08 restart persistence are satisfied in Phase 1 only at model/code-audit scope.
- **No automated tests added:** `packages/desktop` policy forbids tests; Phase 1/fix commits contain no test files; guardrails zero-tests check passes.
- **Later-phase change context:** subsequent commits `fc150aea79` (Phase 2), `df2ffc21e6` (Phase 4), plus Phase 3 fixes and the current uncommitted Phase 4 focus-restore changes in `lib.rs`/`row_view.rs`/`state.rs` were verified as additive/non-regressing for Phase 1: `model.rs`/`path.rs` unchanged since Phase 1 fixes and all Phase 1 Story variants/triggers produce the expected current outputs. The report digest was recomputed over the current covered files.

### Human Verification Required

N/A — infrastructure/foundation phase with no user-facing elements to test manually. All acceptance criteria are verifiable via code audit, headless Story tree observations, and build/check commands; no `⚠️ PRESENT_BEHAVIOR_UNVERIFIED` truths exist. (Real-host persistence belongs to Phase 3 human verification and Phase 5, not Phase 1.)

### Gaps Summary

**No gaps found** for Phase 1 within its declared scope and evidence classes. Phase goal is achieved on the current codebase after refreshing the stale report; later-phase Story/crate changes are additive and non-regressing. The only findings are the four non-blocking review Info advisories and the unchanged deferred real-host persistence evidence (Phase 3 human gate / Phase 5), recorded above; none violates a Phase 1 requirement or must-have.

---

## Verification Metadata

**Verification approach:** Goal-backward (derived from phase goal and must-haves)
**Must-haves source:** `01-01-PLAN.md` frontmatter plus ROADMAP Phase 1 success criteria
**Automated checks:** 5 build/check commands passed, 0 failed; headless Story renders/triggers for all Phase 1 variants passed on current binary
**Human checks required:** 0
**Total verification time:** ~8 min

---
*Verified: 2026-12-28T17:26:47Z*
*Verifier: the agent (gsd-verifier)*
