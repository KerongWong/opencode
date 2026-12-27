---
phase: 01-feature-crate-foundation-registry-model
verified: 2026-12-27T04:45:30Z
status: passed
score: 8/8 must-haves verified
covered_files:
  - .planning/phases/01-feature-crate-foundation-registry-model/01-01-PLAN.md
  - .planning/phases/01-feature-crate-foundation-registry-model/01-01-SUMMARY.md
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/features/workspace-registry/src/model.rs
  - packages/desktop/features/workspace-registry/src/path.rs
covered_digest: "v4:sha256:8c265c71a15afc20dc74d3356517401efcb953cfcd95730d4eef0f01f91a2ad2"
behavior_unverified: 0
overrides_applied: 0
decision_coverage:
  honored: 5
  total: 5
  not_honored: []
deferred:
  - truth: "Registry scroll persistence and change-gated scroll writes (Story `s` advances scrollTop 40 -> 45 but reports Last operation changed: false because actions.rs pre-sets scroll.saved before apply_change/sync_scroll)"
    addressed_in: "Phase 3"
    evidence: "Phase 3 success criteria 3 (scrollTop saved per server scope, no write when unchanged) and 5 (early real-host persistence gate: scroll persists across restart/reload, no-change operations cause no storage write); Phase 3 requirements REG-03, REG-09, REG-11"
  - truth: "Real-host persistence evidence for Registry document writes/restart persistence (REG-07 writes storage; REG-08 persists across restart)"
    addressed_in: "Phase 3"
    evidence: "Phase 3 success criteria 5 early real-host persistence gate (native SQLite full exit/restart and Web localStorage reload); Phase 5 real-host evidence archive"
---

# Phase 1: Feature Crate Foundation & Registry Model Verification Report

**Phase Goal:** A buildable, isolated `opencode-feature-workspace-registry` crate whose registry model, directory normalization, tolerant decoding, and locked remove no-op semantics are correct and observable through the registered `Workspaces/Registry` Story.
**Verified:** 2026-12-27T04:45:30Z
**Status:** passed
**Re-verification:** Yes — refreshed against latest code after code-review fixes (`9ef33f7fa0`, `f8a08cdf41`, `f0510f1cdf`, `fbda4cd2d5`, `5476b8b735`, `640e6d69e4`, `030bf97c6c`); prior report digest was stale.

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Platform-aware decode accepts only registrable directories, normalizes accepted `entry.directory` spelling (Win32 slash/drive/UNC, POSIX case preserved), filters invalid records before duplicate bookkeeping, and keeps the first valid record for duplicate normalized keys (D-05). | ✓ VERIFIED | `model.rs:102-127` filters `WorkspaceEntry::from_json` first, then `registrable`, `normalize_directory`, `directory_key`, `seen` check/push, and normalized assignment. `path.rs:46-97` preserves raw non-empty whitespace and rejects leading-space/device/pseudo-UNC paths; `model.rs:133-146` also normalizes platform-aware `expanded` keys. Headless `Path boundaries` render shows `C:/work` / `C:/` / `//server/share` / `D:/work/delta`, preserves `C:/work ` with trailing-space title, drops duplicate alpha, leading-space, relative/empty/blank, and device/UNC fixtures, and persists normalized `expanded` key `D:/work/delta` from raw `d:\work\\delta\`. |
| 2 | Document writes use fixed version `workspace-registry.v1`; missing/non-string/unknown versions never discard recoverable `entries`/`scrollTop`/`expanded` (D-02/D-03). | ✓ VERIFIED | `model.rs:10` `DOCUMENT_VERSION = "workspace-registry.v1"`; `model.rs:160-167` `to_json` always writes that fixed version; `model.rs:147-151` version decode is independent of entries/scrollTop/expanded. Headless legacy trigger `l` (no version) renders `"version": "workspace-registry.v1"` with entries and scrollTop intact. |
| 3 | Malformed entries drop only invalid records, invalid `scrollTop` falls back to default, malformed `expanded` degrades per-entry or to an empty map without affecting `entries`/`scrollTop`, and legacy documents missing `expanded` decode collapsed. | ✓ VERIFIED | `model.rs:22-43` validates entries per record and treats damaged `removedAt` as absent; `model.rs:128-146` sanitizes scrollTop (`finite && >= 0`), filters expanded to boolean `true`, and normalizes keys on platform-aware decode. Headless `Damaged document` base render keeps `Recovered alpha`, drops beta missing title, scrollTop `0`, filters invalid/false expanded; trigger `c` renders entries alpha/beta, `scrollTop: 32`, `expanded: {}`; trigger `l` renders entries alpha/beta, `scrollTop: 24`, `expanded: {}`. |
| 4 | Locked ADR remove semantics hold: only the first valid removal of an existing visible record sets `removedAt`, clears its own `expanded` key, reports changed, and writes; repeated removal, unregistrable path, or unmatched directory (including an orphan `expanded` key) is a full no-op with no key/timestamp change and no write. | ✓ VERIFIED | `model.rs:272-290` returns false before touching `expanded` for unregistrable/already-removed/unmatched; only the matched visible row gets `removedAt` and `self.expanded.remove(&key)` (key is `directory_key`, matching normalized decode keys). `actions.rs:133-136,175-218` routes `remove_in` through change-gated `apply_change` (returns false before write). Headless `No-op guard` triggers `x` then `t`, `g`, `b` show first removal true with own key removed and orphan keys retained; repeat/unmatched/unregistrable false. |
| 5 | Rename updates only the local title; trim-empty, unchanged, and not-found stay false with no write; duplicate titles are allowed. | ✓ VERIFIED | `model.rs:293-307` trims, rejects empty, finds by key, rejects unchanged, updates only `title`, has no uniqueness check. `actions.rs:138-147` uses `apply_change` so false returns before any write. Headless Lifecycle triggers: `n` true with title `Renamed locally`; `f` trim-empty false; `h` unchanged false; `m` missing false; Sorting trigger `q` true with rows `Beta`, `Beta`, `Gamma`. |
| 6 | Directory normalization and default titles follow REG-02/D-04; duplicate/trailing separators collapse, Win32 backslash unifies to slash with uppercase drive and preserved `C:/` and `//` UNC roots, POSIX stays case-sensitive, empty/whitespace/relative paths rejected, roots resolve to `/`, `C:`, or UNC share's last segment; alias limitation documented; server spelling calibration (`adopt_directory`/`sync_spelling`) audited as same-key-only, no-cross-row, empty-list fallback, unchanged no-write. | ✓ VERIFIED | `path.rs:42-213` pure syntactic implementation: preserves significant whitespace in non-empty paths, rejects leading-space/relative/empty/whitespace-only/NUL; Win32 rejects `\\?\`, `\\.\`, `//C:/work`, and malformed UNC server/share; POSIX keeps `/work/alpha ` distinct from `/work/alpha`; `default_title` preserves trailing spaces and roots (`/`, `C:`, UNC share). `path.rs:5-8` documents alias limitation and `path.rs:22-39` documents `HostPlatform::current()` wasm32/remote-server limitation. Headless `Path boundaries` view renders `[work ]`, `[alpha ]`, distinct key `true`, leading-space rejected `true`, device/pseudo-UNC rejected `true`, raw expanded-key normalization lines, and roots/titles. `model.rs:351-376` `adopt_directory` checks registrable/same `directory_key`/missing/unchanged; `actions.rs:248-295` `sync_spelling` returns false without write on empty `session_rows`, matches only same normalized key, and uses change-gated `apply_change`. |
| 7 | `Workspaces/Registry` Story is registered and interactively demonstrates empty, lifecycle, damaged document, no-op guard (including untouched orphan expanded key), path boundaries, and sorting/fold/scroll, and explicitly labels itself as model/Story evidence only. | ✓ VERIFIED | Registered in `apps/desktop/src/stories/order.rs:152`, `stories/shell/mod.rs:17`, and `workspace_registry.rs:460-462`; `--list-stories` includes `Workspaces/Registry`. Six variants and triggers exercised headlessly with `--playground`/`--variant`/`--script`/`--tree`; `Workspaces/Registry` view renders the evidence label at `workspace_registry.rs:455` and module docs lines 1-3. Trigger labels updated to operation-accurate neutral names (`Register the gamma directory`, `Register the alpha directory`, `Remove the beta directory`, `Remove the gamma directory`, `Register the beta directory`, etc.) and observed headlessly; `Path boundaries` now includes whitespace/device/expanded-key fixtures; `Damaged document` includes whole-corrupt/legacy triggers. |
| 8 | Crate stays isolated and buildable: `#![forbid(unsafe_code)]`, zero cross-feature deps, single files ≤800 lines, only existing layer/Rune deps, pinned Rune unchanged, runtime state in `StateSlots`, no new `struct App` fields, no automated tests under `packages/desktop`, and later-phase wiring untouched (D-01). | ✓ VERIFIED | `features/workspace-registry/Cargo.toml:9-17` lists only existing `opencode-{i18n,kernel,kit,ui}`, Rune workspace crates, and `serde_json`; `lib.rs:8` has `#![forbid(unsafe_code)]`; line counts `model.rs` 407, `path.rs` 213, `workspace_registry.rs` 462 (all ≤800); all Rune deps use rev `591bc516d500b169855c176a50eab40f38c11dec`; `workspace/registry.rs:25,403` declares/registers `Slot<RegistryState>` `WORKSPACE_REGISTRY`; `pwsh scripts/guardrails.ps1` passes `14/14`; no test files in any Phase 1/fix commit; review-fix commits `9ef33f7fa0`, `f8a08cdf41`, `f0510f1cdf`, `fbda4cd2d5`, `5476b8b735`, `640e6d69e4`, `030bf97c6c` touch only the three planned files, leaving later-phase wiring and manifests untouched. |

**Score:** 8/8 truths verified (0 present, behavior-unverified)

### Focused Re-Verification Checks (Post-Review Fixes)

| Check | Evidence | Status |
|-------|----------|--------|
| Path whitespace identity (CR-01) | `path.rs:42-130` no longer trims non-empty path identity; leading-space paths rejected by `registrable`; Story renders `C:/work ` / `[work ]` and POSIX `[alpha ]` with `distinct key from /work/alpha: true`, leading-space rejection `true` | ✓ VERIFIED |
| Expanded key normalization (CR-02) | `model.rs:133-146` normalizes platform-aware `expanded` keys via `directory_key`; Story `Path boundaries` fixture raw key `d:\work\\delta\` renders persisted `expanded` key `"D:/work/delta": true`; `remove` uses normalized `key` at `model.rs:288` | ✓ VERIFIED |
| Device/extended/pseudo-UNC rejects (WR-01) | `path.rs:69-94` rejects server `.`/`?`, server/share containing `:`, so `\\?\C:\work`, `\\.\pipe`, `//C:/work`, `\\?\UNC\server\share` are not registrable; Story renders `Win32 device/extended/pseudo UNC rejected: true` and drops fixture entries | ✓ VERIFIED |
| Contiguous `apply_order` (WR-02 + residual WR-01) | `model.rs:309-348` constructs `visible_keys` from `removed_at.is_none()` entries, skips unregistrable/invisible/duplicate input keys, assigns contiguous `next` from `0.0` only to visible listed keys, leaves removed/unlisted unchanged; Story trigger `o` reverses visible rows and reports `changed: true` with contiguous orders 0/1/2 | ✓ VERIFIED (code audit + Story `o`) |
| Story operation labels (WR-04) | `workspace_registry.rs:39-75` labels now describe actual operations; headless `a`/`d`/`u`/`f`/`o`/`s`/`g` outputs show updated labels and expected `changed` outcomes | ✓ VERIFIED |
| Evidence discipline | Only model/Story and build/check evidence recorded; no real-host persistence claim; no automated tests added; later-phase wiring baseline untouched | ✓ VERIFIED |

### Deferred Items

Items not yet met but explicitly addressed in later milestone phases.

| # | Item | Addressed In | Evidence |
|---|------|-------------|----------|
| 1 | Registry scroll persistence / change-gated scroll writes (`actions.rs::set_scroll_top` reports `changed: false` while mutating `scrollTop`) | Phase 3 | Phase 3 success criteria 3 and 5; requirements REG-03, REG-09, REG-11 |
| 2 | Real-host persistence evidence for Registry writes/restart (REG-07 storage write, REG-08 persists across restart) | Phase 3 | Phase 3 success criterion 5 early real-host persistence gate; Phase 5 evidence archive |

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `packages/desktop/features/workspace-registry/src/model.rs` | Tolerant registry document model and pure mutations | ✓ EXISTS + SUBSTANTIVE + WIRED | 407 lines; `WorkspaceEntry`, `WorkspaceRegistry`, `DOCUMENT_VERSION`, `from_json`/`from_json_for`/`decode`, `to_json`, `register`, `remove`, `rename`, `apply_order`, `adopt_directory`, `set_scroll_top`, `set_expanded`, `visible`; exported by `lib.rs:26`; used by `actions.rs` and Story; normalized expanded keys and contiguous visible-only `apply_order` present. |
| `packages/desktop/features/workspace-registry/src/path.rs` | Platform-aware normalization, identity, rejection, default title, alias limitation doc | ✓ EXISTS + SUBSTANTIVE + WIRED | 213 lines; no `std::path`/fs; imported by `model.rs:6`, exported by `lib.rs:27-29`, used by Story; whitespace identity, device/UNC rejects, alias and `HostPlatform::current()` limitations documented. |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | Registered interactive `Workspaces/Registry` Story with model/Story evidence label and scenarios | ✓ EXISTS + SUBSTANTIVE + WIRED | 462 lines; six variants, neutral trigger labels, host-consistent fixtures, expanded-key/whitespace/device-path examples, whole-corrupt/legacy triggers, operation outcomes, evidence label; registered at lines 460-462 and `order.rs:152`; headless render verified. |
| `packages/desktop/features/workspace-registry/Cargo.toml` | Isolated feature manifest with existing dependencies only | ✓ EXISTS + SUBSTANTIVE + WIRED | Workspace member `packages/desktop/Cargo.toml:47`; app dependency `apps/desktop/Cargo.toml:87`; lockfile adds only path package. |
| `packages/desktop/features/workspace-registry/src/lib.rs` | Crate root, unsafe forbid, exports, install/poll | ✓ EXISTS + SUBSTANTIVE + WIRED | `#![forbid(unsafe_code)]` line 8; exports model/path/host/state; `install` uses `from_json_for`; hydration/poll baseline retained. |
| `packages/desktop/features/workspace-registry/src/actions.rs` | Change-gated actions, spelling sync, remove/rename entry points | ✓ EXISTS + SUBSTANTIVE + WIRED (audited) | `apply_change` and `register_in` write only when changed/persists/phase allows; `sync_spelling` same-key/empty-list behavior audited; scroll ordering finding recorded below (outside Phase 1 files). |
| `packages/desktop/apps/desktop/src/workspace/registry.rs` | StateSlots slot and thin host adapter | ✓ EXISTS + SUBSTANTIVE + WIRED (baseline) | `WORKSPACE_REGISTRY` slot lines 25,403; adapter baseline unchanged by Phase 1 fixes. |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|----|--------|---------|
| `model.rs` | `path.rs` | `normalize_directory` / `directory_key` / `registrable` / `default_title` drive platform-aware decode, identity, rejection, default titles | ✓ WIRED | Import at `model.rs:6`; calls in `decode` (`115-124`), `register` (`226-250`), `remove` (`273-288`), `rename` (`298-305`), `apply_order` (`312-337`), `adopt_directory` (`357-375`); expanded key normalization uses `directory_key` (`141`). |
| `workspace_registry.rs` (Story) | `model.rs` | `install`/`from_json_for` decodes fixtures and register/remove/rename/reorder/set_expanded/set_scroll_top exercise pure model | ✓ WIRED | Imports `WorkspaceRegistry`, `install`, `normalize_directory`, `default_title`, `directory_key`, `registrable`; triggers call `opencode_feature_workspace_registry::{register,remove,rename,reorder,set_expanded,set_scroll_top}`; view reads slot registry and `to_json`; headless `--tree` confirms rendered rows/JSON. |
| `stories/order.rs` | `stories/shell/workspace_registry.rs` | `Workspaces/Registry` registration matches stories order table | ✓ WIRED | `order.rs:152` `"Workspaces/Registry"`; `stories/shell/mod.rs:17`; `register!` path at `workspace_registry.rs:461`; guardrails tables-check reports `146 registered, 146 ordered`. |
| `model.rs` | `actions.rs` | Pure model returns `changed`/`RegisterResult`; actions enforce change-gated writes | ✓ WIRED | `remove_in`/`rename_in`/`reorder_in`/`set_expanded_in`/`adopt_directory` use `apply_change`; `register` uses `register_in` with equivalent inline change-gate; both return before `storage_write_json` on false. Note: scroll trigger exposes an `actions.rs::set_scroll_top` ordering finding deferred to Phase 3 (see Limitations). |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| `Workspaces/Registry` Story view | visible entries + persisted JSON | Fixture document installed through `install` → `WorkspaceRegistry::from_json_for` (decode) → `view` → `visible()` / `to_json()` | Yes for in-memory model document (fixture is the input; `persists() == false`, no storage writes) | ✓ FLOWING (model/Story evidence) |
| `actions.rs` persistence path | JSON document written to host | Model mutation result gated by `apply_change`/`register_in` when `changed && persists && phase allows` | Code-audited only in Phase 1; fixture host `persists() == false` never writes | ✓ WIRED (real-host execution deferred to Phase 3) |

### Behavioral Spot-Checks

Run from repository root with `cd packages/desktop && ...`; all commands independently re-run during this refreshed verification.

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Feature crate compiles | `cargo check -p opencode-feature-workspace-registry --offline` | `Finished dev profile ... in 1.95s`, exit 0 | ✓ PASS |
| Feature crate lint clean | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | `Finished dev profile ... in 8.34s`, exit 0, zero diagnostics | ✓ PASS |
| Desktop app builds | `cargo build -p opencode-desktop --offline` | `Finished dev profile ... in 2.00s`, exit 0 (pre-existing unrelated warnings) | ✓ PASS |
| Guardrails 14/14 | `pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed in 1.0s)`; private strings 0 errors | ✓ PASS |
| Web wasm + clock check | `pwsh scripts/web.ps1 -Check` | exit 0; `Finished dev profile ... in 8.03s`; `web clock: 2083 files in 60 crates, no std::time::Instant or SystemTime::now` | ✓ PASS |
| Story registered | `target/debug/opencode-desktop.exe --list-stories` | exit 0; output includes `"path": "Workspaces/Registry"` | ✓ PASS |
| Path boundaries Story render | `opencode-desktop.exe --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant "Path boundaries" --frames 1 --tree ...` | Visible rows include `C:/work ` (Trailing space); leading-space/device/pseudo-UNC entries dropped; persisted normalized directories + normalized expanded key `D:/work/delta`; view shows whitespace/roots/device/expanded examples and evidence label | ✓ PASS |
| Damaged document Story triggers | `--variant "Damaged document" --script` keys `c` / `l` | `c`: entries alpha/beta, `scrollTop: 32`, `expanded: {}`; `l`: entries Legacy alpha/beta, `scrollTop: 24`, `expanded: {}`, version `workspace-registry.v1` | ✓ PASS |
| Lifecycle/No-op guard/Sorting triggers | `--script` keys `a,d,u,f,o,s,g` (plus prior `n,h,m,q,x,t,b,e`) | `a`: `Register the gamma directory changed: true`; `d`: `Register the alpha directory changed: false`; `u`: `Register the beta directory changed: true`; `f`: trim-empty false; `g`: `Remove the gamma directory changed: false`; `o` reverse true; `q` on Sorting duplicate titles true; `x+t` first removal true/repeat false with orphan keys kept | ✓ PASS |
| Scroll outcome observation | `--variant "Sorting, fold and scroll" --script` key `s` | `scrollTop` 40 → 45, but `Last operation: Advance the saved scroll position changed: false` (pre-existing `actions.rs` ordering finding; deferred to Phase 3) | ⚠️ PASS with out-of-scope finding |

### Probe Execution

N/A — no probe scripts or probe-based verification criteria are declared for this model/Story phase.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| PLUGIN-02 | 01-01 | Isolated feature crate with `#![forbid(unsafe_code)]`, zero cross-feature deps, files ≤800 lines, StateSlots, no new App fields | ✓ SATISFIED | `Cargo.toml:9-17`; `lib.rs:8`; line counts 407/213/462; `workspace/registry.rs:25,403`; guardrails arch-check 93/94 fields, 0 files >800, 0 cross-feature cycles |
| PLUGIN-06 | 01-01 | No private env vars/local absolute paths; no personal paths/credentials/real session IDs in logs/diagnostics | ✓ SATISFIED | Grep over crate/Story for `std::env`/logging/personal paths found none; Story fixtures use neutral `D:\work\...`, `/work/...`, `C:/`, `//server/share`; guardrails private-strings 0 errors over 1632 files |
| PLUGIN-07 | 01-01 | Registered interactive Story covering required states; not treated as real-host persistence evidence | ✓ SATISFIED | `--list-stories` contains `Workspaces/Registry`; headless renders/triggers exercise Empty, Lifecycle, Damaged document, No-op guard, Sorting/fold/scroll, Path boundaries; status-priority/time labels in view; unavailable fixture deferred with REG-10 per requirements; evidence label present; no real-host claim |
| PLUGIN-08 | 01-01 | No new third-party deps in core; feature depends only on existing layer crates; pinned Rune unchanged | ✓ SATISFIED | Feature deps only existing workspace layer/Rune crates plus `serde_json`; `Cargo.lock` adds only `opencode-feature-workspace-registry` path package; all 23 Rune dependency lines use rev `591bc516d500b169855c176a50eab40f38c11dec`; fix commits did not touch manifests |
| REG-01 | 01-01 | Entry/document shape and `workspace-registry.v1` version; normalized directory PK; expanded keyed by normalized directory | ✓ SATISFIED | `model.rs:12-19,66-75,102-167`; `to_json` writes fixed version; decode normalizes directory and platform-aware expanded keys; `expanded` keys use `directory_key`; `host.rs:123-132` storage key name; Story Path boundaries shows normalized expanded key |
| REG-02 | 01-01 | Normalization, identity, rejection, default titles, known limitations, server spelling calibration | ✓ SATISFIED | `path.rs:1-213`; whitespace identity preserved; device/pseudo-UNC rejected; Story path boundaries render; `adopt_directory`/`sync_spelling` code-audited same-key/no-cross-row/empty-list fallback/unchanged no-write; reject paths return false before actions write |
| REG-04 | 01-01 | Tolerant decode for entries, scrollTop, expanded, legacy missing expanded | ✓ SATISFIED | `model.rs:22-43,102-158`; headless Damaged document base + `c` + `l` observations |
| REG-07 | 01-01 | Locked ADR first valid removal vs complete no-op including orphan keys | ✓ SATISFIED | `model.rs:269-290`; change-gated actions path; headless No-op guard `x+t`/`g`/`b`; normalized expanded key removal matches decode; real-host write proof deferred to Phase 3 (evidence class note) |
| REG-08 | 01-01 | Rename only local title; trim-empty/unchanged/missing no-op; duplicates allowed | ✓ SATISFIED | `model.rs:292-307`; headless triggers `n`/`f`/`h`/`m`/`q`; model touches only `title`; restart persistence real-host proof deferred to Phase 3 (evidence class note) |
| REQ-plugin-isolation | 01-01 | Isolated plugin-like crate, existing functionality not broken, merge conflicts minimized | ✓ SATISFIED | Phase 1/fix commits touch only `model.rs`, `path.rs`, `workspace_registry.rs`; registration limited to existing workspace/Story entries; cargo build/check, web check, guardrails pass; pre-existing baseline later-phase wiring untouched |

**Coverage:** 10/10 requirements satisfied for Phase 1 scope. Real-host persistence/restart evidence is not claimed in Phase 1 and remains for Phase 3/5.

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts. (5/5 honored; not_honored: `[]`.)

- **D-01:** Existing baseline preserved; Phase 1/fix commits touch only the three planned files; later-phase wiring and manifests unchanged.
- **D-02:** `to_json` writes fixed `"version": "workspace-registry.v1"` (`model.rs:10,162`).
- **D-03:** Missing/non-string/unknown version decode tolerates and never blocks entries/scrollTop/expanded; legacy Story `l` shows normalized write version (`model.rs:147-151`).
- **D-04:** `default_title` handles `/`, `C:`, UNC share last segment, leaf, and significant trailing whitespace (`path.rs:99-130`); Story renders examples.
- **D-05:** Invalid records filtered before `seen`; first valid duplicate normalized key kept (`model.rs:111-126`); Story duplicate-key fixture shows duplicate dropped.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| `packages/desktop/features/workspace-registry/src/actions.rs` | 39-49, 191 (with `state.rs:89-93`) | `set_scroll_top` sets `scroll.saved` before `apply_change`; `sync_scroll` mutates document before closure, so closure returns false while document scrollTop changed (Story `s`: 40→45, `changed: false`); in a Ready persistent host the false gate would skip the write | ⚠️ Warning (out of Phase 1 scope; deferred to Phase 3) | Not a Phase 1 requirement/must-have; pre-existing baseline file untouched by Phase 1; must be fixed before relying on scroll persistence (REG-09) / real-host gate |
| Phase 1 target files (`model.rs`, `path.rs`, `workspace_registry.rs`) | — | No `TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/placeholder, no stub returns, no assertions/tests | ℹ️ None | Clean |

**Anti-patterns:** 1 out-of-scope warning, 0 blockers in Phase 1 files.

### Non-Blocking Review Advisories (from 01-REVIEW.md)

The 4 Info findings remain non-blocking and out of Phase 1 scope; none affects Phase 1 must-haves or requirements:

| ID | File | Advisory | Disposition |
|----|------|----------|-------------|
| IN-01 | `path.rs:22-39` | `HostPlatform::current()` falls back to client build target (`wasm32`→`Linux`; remote cross-OS uses client target); host adapter still calls fallback | Documented Phase 1 limitation (WR-03 resolved in docs); later host-wiring follow-up to supply active server platform via `WorkspaceRegistryHost::host_platform` |
| IN-02 | `model.rs:73-74,147-151,177-179,214-218` | `version()` / `entry_for_key` unused; `version` read from decode but `to_json` always writes fixed `DOCUMENT_VERSION` | Non-blocking; keep fixed write; remove/tighten or document when a consumer exists |
| IN-03 | `path.rs:132-155` | `normalize_posix` retains unreachable `if out == "//"` branch after trailing-slash loop | Non-blocking cleanup candidate; normalization output unchanged |
| IN-04 | `model.rs:89-93,102-126` | Public platform-less `from_json` raw variant bypasses REG-02/D-05; hosts use `from_json_for` | Non-blocking; retain raw doc or tighten visibility later to prevent host misuse |

### Limitations & Evidence Class Separation

- **Build/check evidence (independently re-run):** feature `cargo check`, feature clippy `-D warnings`, `cargo build -p opencode-desktop`, `pwsh scripts/guardrails.ps1` (14/14), `pwsh scripts/web.ps1 -Check` (wasm32 + web clock), and `--list-stories` all pass.
- **Model/Story evidence:** `Workspaces/Registry` fixture is in-memory (`persists() == false`); headless `--playground`/`--variant`/`--script`/`--tree` runs observed the rendered model outputs and operation outcomes. This is **not** real-host SQLite/localStorage persistence evidence.
- **No real-host evidence claimed:** native SQLite full exit/restart, Web localStorage reload, and real local + non-local server scope isolation remain Phase 3 (early real-host persistence gate) and Phase 5 (evidence archive). REG-07 storage write and REG-08 restart persistence are satisfied in Phase 1 only at model/code-audit scope.
- **No automated tests added:** `packages/desktop` policy forbids tests; Phase 1/fix commits contain no test files; guardrails zero-tests check passes.
- **Fix commit scope:** the seven post-review fix commits touch only `model.rs`, `path.rs`, and `workspace_registry.rs`; later-phase wiring, `Cargo.toml`, and `Cargo.lock` remain untouched by Phase 1. The working tree still contains pre-existing uncommitted baseline changes for later slices and planning artifacts.
- **Documentation note:** the working-tree `01-01-SUMMARY.md` diff only fixes two path prefixes; review-fix details are recorded in `01-REVIEW-FIX.md`/`01-REVIEW.md`, and this verification checked the latest code and Story directly rather than summary claims.
- **Out-of-scope scroll finding:** `actions.rs::set_scroll_top` (lines 39-49) pre-sets `scope_state.scroll.saved`, then `apply_change` calls `scope_state.sync_scroll()` which writes the saved value into the document before the closure calls `doc.set_scroll_top(value)`; the closure therefore sees no change and returns `false` while `scrollTop` changes. The separate `lib.rs::drain_scroll` path (`with_scroll_top` + `scroll.saved`) was not modified. Phase 1 explicitly excludes REG-03/REG-09/REG-11 and real-host persistence, so this is recorded and deferred to Phase 3 rather than blocking Phase 1; fix before relying on scroll persistence in a persistent host.

### Human Verification Required

N/A — infrastructure/foundation phase with no user-facing elements to test manually. All acceptance criteria are verifiable via code audit, headless Story tree observations, and build/check commands; no `⚠️ PRESENT_BEHAVIOR_UNVERIFIED` truths exist.

### Gaps Summary

**No gaps found** for Phase 1 within its declared scope and evidence classes. Phase goal achieved after review fixes. The only findings are the pre-existing out-of-scope `actions.rs::set_scroll_top` ordering issue and the four non-blocking review Info advisories, all recorded above; none violates a Phase 1 requirement or must-have.

---

## Verification Metadata

**Verification approach:** Goal-backward (derived from phase goal and must-haves)
**Must-haves source:** `01-01-PLAN.md` frontmatter plus ROADMAP Phase 1 success criteria
**Automated checks:** 6 build/check commands passed, 0 failed; headless Story render/trigger observations passed
**Human checks required:** 0
**Total verification time:** ~10 min

---
*Verified: 2026-12-27T04:45:30Z*
*Verifier: the agent (gsd-verifier)*
