---
phase: 12-owner
plan: "04"
subsystem: desktop-workspace-registry
tags: [evaluation, web-phase-4, host-platform, non-truncation, evidence-discipline, probe]
requires:
  - phase: 12
    plan: "01"
    provides: "EVL-03 platform_mismatch_entries helper, memory-only ScopeState field, four whole-document write gates"
  - phase: 12
    plan: "03"
    provides: "Clean binary SHA-256 a25fac7d... (evl01-result.txt) and clean source-freeze state"
provides:
  - ".planning/phases/12-owner/12-EVL-WEB-PHASE4.md: dated EVL-02 record with exact pwsh/wasm-bindgen 0.2.129/wasm32/target-web preflight, blocked browser rows, human browser pending, overall Web gate partial/boundary"
  - ".planning/phases/12-owner/12-EVL-HOSTPLATFORM.md: dated EVL-03 DC-15 Option B record with two limitations/workarounds, non-persistent mismatch count, four write gates, [Code audit] + isolated native non-truncation probe observed=true"
affects: [12-05-REAL-HOST-ACCEPTANCE, 12-07, ACC-01]

actuals:
  tokens: 52000
  basis: touched
  tasks: 2
  commits: 0

tech-stack:
  added: []
  patterns:
    - "EVL-02 truth: exact toolchain preflight transcript, blocked/pending browser rows, no cargo install/rustup install, no stale target/web reuse, no web.ps1 -Check/native/Story as browser observation, overall Web gate partial/boundary"
    - "EVL-03 truth: [Code audit] of mismatch write gates plus isolated scratch SQLite native probe (seed valid POSIX + valid Win32 + expanded + orphan; real fold/rename/scroll/maintenance attempts; >=4s settle; official clean quit; offline SQL value SHA-256 + updated_at unchanged; foreign record intact)"
    - "External temp harness only under approved T/p12-verify; sandbox T/p12-evl03-* removed after run; neutral paths/IDs in docs"

key-files:
  created:
    - .planning/phases/12-owner/12-EVL-WEB-PHASE4.md
    - .planning/phases/12-owner/12-EVL-HOSTPLATFORM.md
  modified: []

key-decisions:
  - "EVL-02 takes the expected blocked branch: pwsh not found, wasm-bindgen not found (Cargo.lock pins 0.2.129), target/web absent; wasm32-unknown-unknown target present for 1.99.1, cargo check opencode-web wasm32 exit 0, bun scripts/web-clock.ts exit 0; all browser observation rows blocked/pending; Web gate partial/boundary"
  - "EVL-03 probe uses the clean binary SHA a25fac7d... (exactly matching evl01-result; no build skew) with seeded POSIX /work/alpha (sandbox path), Win32 foreign D:/work/win-seed, expanded keys incl. one orphan key, plus extra POSIX rows so scroll is genuinely reachable"
  - "Real probe attempts exercised fold_unfold (commit_candidate), rename (commit_candidate), scroll (persist_user_offset; rect y 1286 -> 726), maintenance cleanup (clean_orphan_expanded); add_workspace recorded not_observed (OS-native picker not inspect-drivable)"
  - "Probe result observed=true: value_sha_unchanged=true, updated_at_unchanged=true, foreign_record_intact=true, exit_code=0 (official quit), settle_seconds=5; Web localStorage non-truncation blocked by EVL-02; Web Windows-path/cross-OS gates boundary-protected/blocked/pending"

patterns-established:
  - "Dated evaluation records separate [Build/check], [Code audit], [Real-host — synthetic-attendance], [pending (manual/human-attended)] and never upgrade across classes"
  - "Toolchain enemy discipline recorded verbatim before any browser claim; isolated native probe script under T/p12-verify reusing the 12-03 launch/serve/proxy/quit pattern"

requirements-completed: [EVL-02, EVL-03]

coverage:
  - id: D1
    description: "Dated EVL-02 Web Phase 4 record 12-EVL-WEB-PHASE4.md: exact preflight outputs (pwsh/wasm-bindgen 0.2.129/wasm32/target-web/cargo check opencode-web wasm32/bun web-clock), blockers, blocked/pending P-23 browser rows, localStorage key shapes, ServerKey wasm boundary, human browser pending, overall Web gate partial/boundary"
    requirement: EVL-02
    verification:
      - kind: other
        ref: "Task 1 automated verify (TASK1-VERIFY-OK; created 2027-01-02, required tokens pwsh/wasm-bindgen/0.2.129/wasm32-unknown-unknown/cargo check/bun web-clock/target-web/[Build/check]/pending (manual/human-attended)/P-23/localStorage/local key/NUL/ServerKey/cargo install/blocked/partial|boundary; protected baseline 23/23 OK; privacy clean; staged empty; HEAD 1d67a967...)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Dated EVL-03 HostPlatform record 12-EVL-HOSTPLATFORM.md: limitations/workarounds (Web always Linux Windows paths rejected; native cross-OS client compile-OS; future server-reported platform rule), non-persistent platform_mismatch_entries, four whole-document write gates, [Code audit] + isolated native synthetic-attendance probe observed=true with foreign D:/work/win-seed intact, Web localStorage blocked, boundary-protected gates"
    requirement: EVL-03
    verification:
      - kind: other
        ref: "Task 2 automated verify (TASK2-VERIFY-OK; required limitation/write-gate/evidence-class tokens, clean binary SHA from evl03-probe-result.txt present, observed=true with value_sha/updated_at/foreign/exit_code=0/settle>=4, original-value.bin present, zero p12-evl03-* dirs, protected baseline + path.rs hash b0c22b40... OK, privacy clean, staged empty, HEAD 1d67a967...)"
        status: pass
    human_judgment: false
duration: 6min
completed: 2027-01-02
status: complete
---

# Phase 12 Plan 04: EVL-02 Web Phase 4 + EVL-03 HostPlatform Evaluation Summary

**Dated EVL-02 Web Phase 4 record (exact `pwsh`/`wasm-bindgen 0.2.129`/`target/web` blockers, blocked/pending browser rows, Web gate `partial`/boundary) and dated EVL-03 HostPlatform DC-15 Option B record (`[Code audit]` + isolated native non-truncation probe `observed=true`, foreign `D:/work/win-seed` intact), with no production source edits**

## Performance

- **Duration:** ~6 min
- **Started:** 2027-01-01T21:42Z (approx.)
- **Completed:** 2027-01-01T21:50Z (approx.)
- **Tasks:** 2/2
- **Files created:** 2 (`.planning/phases/12-owner/12-EVL-WEB-PHASE4.md`, `.planning/phases/12-owner/12-EVL-HOSTPLATFORM.md`)
- **Source files modified:** 0
- **Commits:** 0 (per project AGENTS.md: no `git add`/`git commit`; HEAD unchanged at `1d67a967cb51bc663fc967067221d5e117628f5b`)

## Accomplishments

- **Task 1 — EVL-02 preflight and dated record:** ran read-only preflight from `packages/desktop`, writing verbatim output to `T/p12-verify/web-preflight.txt`. Exact results: `pwsh not found` (exit 1), `wasm-bindgen not found` (exit 1; `wasm-bindgen --version` exit 127; no `wasm-bindgen` in cargo home `bin`), `Cargo.lock:4124-4125` `wasm-bindgen` `0.2.129`, `wasm32-unknown-unknown` installed for `1.99.1` (and default), `target/web` absent (`ls: target/web: No such file or directory`), `bun 1.3.14` / `node v26.7.0`, `pwsh scripts/web.ps1 -Check` not run (pwsh missing). Equivalent macOS `[Build/check]`: `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` exit 0 (`Finished \`dev\` profile ... in 3.90s`; pre-existing warnings only) and `bun scripts/web-clock.ts` exit 0 (`web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now`). Wrote `12-EVL-WEB-PHASE4.md` with Bundle `not built — blocked`, exact blockers, all P-23 browser rows `blocked`/`pending`, `localStorage` key shapes (local `opencode.global.dat:workspace-registry.v1` no NUL vs non-local NUL-containing), `ServerKey` wasm boundary, P-22 HostPlatform note, human browser acceptance `[pending (manual/human-attended)]`, overall Web gate `partial`/boundary. No `cargo install`/`rustup` install was run, no stale `target/web` reused, and `web.ps1 -Check`/native results were never presented as browser observation.
- **Task 2 — EVL-03 code audit + isolated native probe + dated record:** audited current source: `model.rs::platform_mismatch_entries` + `platform_mismatch` (reusing `WorkspaceEntry::from_json` + `registrable` over `Win32`/`Darwin`/`Linux`, excluding all-platform garbage); memory-only `ScopeState.platform_mismatch_entries` in `state.rs`; rebuilds in `lib.rs` at `install`/ready `0|1`/boot `0`; four whole-document write gates (`actions.rs::commit_candidate`, `scroll.rs::persist_user_offset`, `maintenance.rs::clean_orphan_expanded`, `lib.rs` `BootedDirty -> Ready`); `path.rs` hash unchanged `b0c22b40...`; protected baseline 23/23 OK; `Path boundaries` Story unchanged; no UI/Toast/i18n/`notReady` additions. Ran isolated native probe `T/p12-verify/run_evl03.mjs` against clean binary SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` (matches `evl01-result.txt` `clean_binary_sha256`; no build skew) in fresh `T/p12-evl03-*` sandbox with isolated `RUNE_DIRS_ROOT`/scratch `OPENCODE_DB`/`HOME`/`XDG_*`/`TMPDIR` and scratch `opencode serve` behind ephemeral auth-injecting loopback proxy. Seeded baseline `workspace-registry.v1`: valid POSIX `/work/alpha` (sandbox `<sandbox>/runedirs/work/alpha`), valid Win32 foreign `D:/work/win-seed`, 32 extra POSIX rows (sidebar scrollable), `expanded` both normalized raw keys + one orphan key; exported baseline value bytes to `T/p12-verify/evl03-original-value.bin` (SHA-256 `2b500d3e0748b97b8a92759bc31e482fe2dcb7f51341f35bbae88f8d49ced675`, `updated_at 1798700000100`, 34 entries, 3 expanded keys; pre-seed row absent). Real attempts: `fold_unfold_row` (tap row), `rename_workspace` (menu → `popup-item-rename` → dialog type → Save), `scroll_sidebar` (wheel; scroll moved, maintenance trigger rect y `1286 -> 726`), `maintenance_cleanup` (tap `registry-maintain-expanded` → confirm); `not_observed=add_workspace` (OS-native picker). Waited `settle_seconds=5`, quit officially (inspect `quit {confirm:true}`) with `exit_code=0`; offline read-only SQL confirmed key `workspace-registry.v1` (`hex(key)` `776F726B73706163652D72656769737472792E7631`, length 21), `value` SHA-256 unchanged, `updated_at` unchanged, both seeded entries + foreign `D:/work/win-seed` + expanded key intact. Wrote `12-EVL-HOSTPLATFORM.md` (limitations/workarounds, future server-reported platform rule not implemented, non-persistent mismatch count, four write gates, memory-only limitation, Web `localStorage` `blocked`, Web Windows-path/cross-OS gates `boundary-protected`/`blocked`/`pending`, `[Code audit]` + `[Real-host — synthetic-attendance]`, 3-item probe accounting). Sandbox removed (0 `p12-evl03-*` dirs remain).

## Probe result fields (verbatim `T/p12-verify/evl03-probe-result.txt`)

```
observed=true
value_sha_unchanged=true
updated_at_unchanged=true
foreign_record_intact=true
exit_code=0
settle_seconds=5
clean_binary_sha256=a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef
attempts=fold_unfold_row,rename_workspace,scroll_sidebar,maintenance_cleanup
not_observed=add_workspace
```

Baseline `T/p12-verify/evl03-baseline.txt`: `original_value_sha256=2b500d3e0748b97b8a92759bc31e482fe2dcb7f51341f35bbae88f8d49ced675`, `updated_at=1798700000100`, `entries=34`, `expanded_keys=3`, `pre_seed_row=absent`.

## [Build/check]

All preflight from `packages/desktop` cwd (macOS):

| Command | Result |
|---|---|
| `command -v pwsh` | exit 1 (`pwsh not found`) |
| `command -v wasm-bindgen` / `wasm-bindgen --version` | exit 1 / exit 127 (`wasm-bindgen not found`) |
| `grep -n -A2 '^name = "wasm-bindgen"' Cargo.lock` | lines 4124-4125 `0.2.129` |
| `rustup run 1.99.1 rustup target list --installed` | `aarch64-apple-darwin`, `wasm32-unknown-unknown` |
| `ls -ld target/web` | absent (`No such file or directory`) |
| `pwsh scripts/web.ps1 -Check` | not run — `pwsh` missing |
| `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` | exit 0 (`Finished \`dev\` profile ... in 3.90s`; pre-existing warnings) |
| `bun scripts/web-clock.ts` | exit 0 (`web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now`) |

Clean binary: `packages/desktop/target/debug/opencode-desktop` SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` (matches `T/p12-verify/evl01-result.txt`; no build skew). Protected baseline `shasum -a 256 -c T/p12-verify/protected-baseline.sha256` from `packages/desktop`: 23/23 OK; `path.rs` SHA-256 `b0c22b408d9bc25c9fd7151e4fa85ae1e9dd47c117a34498c2c114d0189f6f2c`. Task 1 verify: `TASK1-VERIFY-OK`; Task 2 verify: `TASK2-VERIFY-OK`.

## [Code audit]

- `model.rs::platform_mismatch_entries(value, platform)` iterates raw `entries` via `WorkspaceEntry::from_json` and counts entries failing `registrable` on the current `HostPlatform` but registrable on any other `HostPlatform` variant (`Win32`/`Darwin`/`Linux`), excluding all-platform garbage.
- `state.rs`: memory-only `ScopeState.platform_mismatch_entries: usize` default `0`; never in `WorkspaceRegistry`/`PartialEq`/`to_json`/logs.
- `lib.rs`: rebuilds mismatch at `install`, ready `0 | 1`, and boot `0`; `BootedDirty -> Ready` preserves boot count and gates its write via `if mismatch == 0`; exact `host.storage_write_json(` implementation call lines = 4 (`lib.rs`, `actions.rs`, `scroll.rs`, `maintenance.rs`).
- Write gates: `actions.rs::commit_candidate` Ready (`persists && platform_mismatch_entries == 0`), `scroll.rs::persist_user_offset` Ready (`changed && platform_mismatch_entries == 0`), `maintenance.rs::clean_orphan_expanded` (`removed > 0 && persists && !blocked`), `lib.rs` promotion (`mismatch == 0`).
- `HostPlatform::current()`/`REG-02`/`path.rs` unchanged; `Path boundaries` Story expected bytes unchanged (protected baseline includes Story files); no UI/Toast/i18n/`notReady` additions; `remove` Locked ADR and orphan definitions unchanged.

## [Real-host — synthetic-attendance]

- **Class:** `[Real-host — synthetic-attendance]` only (agent-driven inspect socket + offline SQLite on the clean binary; never human-attended, never upgraded).
- **Clean binary:** SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`.
- **Probe:** isolated scratch SQLite seed (`/work/alpha` neutral POSIX under sandbox, foreign `D:/work/win-seed`, 32 extra scrollable rows, expanded incl. orphan); real fold/unfold, rename, scroll, maintenance cleanup attempts; `add_workspace` not observed; `settle_seconds=5`; official quit `exit_code=0`; post-exit stored `value` SHA-256 and `updated_at` unchanged; foreign record intact. Detail: `12-EVL-HOSTPLATFORM.md` and `T/p12-verify/evl03-run.json`.

## [pending (manual/human-attended)] and boundary gates

- EVL-02 browser rows and human browser acceptance remain `[pending (manual/human-attended)]`; overall Web gate `partial`/boundary.
- EVL-03 Web `localStorage` non-truncation `blocked` (no EVL-02 fresh bundle); Web Windows-path gate and cross-OS native remote gate `boundary-protected`/`blocked`/`pending` (never functional pass).

## Probe accounting (3 unresolved spec-less edge-probe items)

- EVL-02 (unclassified): 1 — browser runtime behavior on a fresh wasm bundle cannot be inferred by classification; blocker persists, all browser rows remain `blocked`/`pending`.
- EVL-03 (boundary): 1 — mismatch boundaries classified by the pure helper over `WorkspaceEntry::from_json` + `registrable`; probe boundary covers seeded POSIX + Win32 and write attempts; unreachable add attempt listed honestly.
- EVL-03 (precision): 1 — non-truncation precision = exact stored `value` SHA-256 + `updated_at` unchanged + foreign record intact after ≥4s settle and normal exit; no Web `localStorage` claim without an EVL-02 fresh bundle.
- None upgraded; cumulative phase total remains 11 (12-02) + 2 (12-03) + 3 (here) + 10 (12-05) + 5 (12-07) = 31, zero drops.

## Task Commits

No commits — project `AGENTS.md` forbids `git add` / `git commit`; all changes left uncommitted in the working tree (`commits: 0`, `plan_head_before = plan_head_after = 1d67a967cb51bc663fc967067221d5e117628f5b`).

1. **Task 1: EVL-02 preflight + dated record** — uncommitted (new file `.planning/phases/12-owner/12-EVL-WEB-PHASE4.md`; external temp `T/p12-verify/web-preflight.txt`, `web-check-cargo.log`, `web-clock.log`)
2. **Task 2: EVL-03 code audit + isolated native probe + dated record** — uncommitted (new file `.planning/phases/12-owner/12-EVL-HOSTPLATFORM.md`; external temp `T/p12-verify/{evl03-probe-result.txt,evl03-baseline.txt,evl03-original-value.bin,evl03-run.json,run_evl03.mjs}`; sandbox `T/p12-evl03-*` removed)

## Files Created/Modified

- `.planning/phases/12-owner/12-EVL-WEB-PHASE4.md` — new dated EVL-02 Web Phase 4 evaluation record.
- `.planning/phases/12-owner/12-EVL-HOSTPLATFORM.md` — new dated EVL-03 HostPlatform DC-15 boundary + non-truncation record.
- External temp only (cleaned in 12-07): `T/p12-verify/web-preflight.txt`, `web-check-cargo.log`, `web-clock.log`, `evl03-probe-result.txt`, `evl03-baseline.txt`, `evl03-original-value.bin`, `evl03-run.json`, `run_evl03.mjs`; sandbox `T/p12-evl03-*` removed after run.
- No production source files modified.

## Deviations from Plan

- **Probe seed superset (minor):** in addition to the required valid POSIX `/work/alpha` and valid Win32 foreign `D:/work/win-seed` entries + both normalized expanded raw keys, the probe seed added 32 extra neutral POSIX rows (so the sidebar is actually scrollable and `scroll.rs::persist_user_offset` is genuinely exercised with a changed offset) and one orphan `expanded` key (so `registry-maintain-expanded` is enabled and `maintenance.rs::clean_orphan_expanded` is genuinely exercised). This did not change the required probe assertions; the stored value SHA-256/`updated_at` remained unchanged and the foreign record stayed intact.
- **Scroll direction:** the first probe run used positive `wheel` `dy` which Rune treats as scroll-up (no movement); corrected to negative `dy` (scroll down), confirmed by maintenance trigger rect y moving `1286 -> 726`, then re-ran the full probe successfully. No repository impact.

## Threat Flags

None — no new network endpoints, auth paths, file-access patterns, or trust-boundary surface introduced beyond the plan's threat model (T-12-12..T-12-15 and T-12-SC mitigated: exact preflight/blockers, no installs/source edits, neutral paths/IDs, original value backup + ≥4s settle + official quit exit 0 + offline SQL value/updated_at/foreign checks, protected baseline 23/23 OK).

## Issues Encountered

- First probe harness run attempted maintenance cleanup while the trigger was below the drawn window (`registry-maintain-expanded` box y=1286 outside visible range); corrected ordering/scroll (negative wheel dy) and re-ran, after which all four attempts completed with zero attempt errors.

## User Setup Required

None - no external service configuration required.

## Edge probe accounting

3 unresolved spec-less edge-probe items surfaced here (EVL-02 unclassified: 1; EVL-03 boundary, precision: 2); none upgraded; cumulative 31 zero drops (see "Probe accounting" above).

## Next Phase Readiness

- EVL-02 and EVL-03 evaluation records complete and honest (blockers/boundaries + native probe `observed=true`).
- 12-05 can bind the final acceptance records to clean binary SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` and cite `12-EVL-WEB-PHASE4.md`/`12-EVL-HOSTPLATFORM.md`.
- All edits and both records remain uncommitted in the working tree; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` unchanged.

---

## Self-Check: PASSED

- Found: `.planning/phases/12-owner/12-EVL-WEB-PHASE4.md`; Found: `.planning/phases/12-owner/12-EVL-HOSTPLATFORM.md`; Found: `.planning/phases/12-owner/12-04-SUMMARY.md`.
- Task 1 automated verify: `TASK1-VERIFY-OK`; Task 2 automated verify: `TASK2-VERIFY-OK`.
- Commits: 0 (per project AGENTS.md policy, no `git add`/`git commit`; `git diff --cached --name-only` empty; HEAD remains `1d67a967cb51bc663fc967067221d5e117628f5b`). No commit hash to verify.
- Coverage block present with D1/D2 (`human_judgment: false` with passing `verification` each); `gsd_run query uat.classify-coverage --summary .planning/phases/12-owner/12-04-SUMMARY.md` returned `total: 2`, `all_auto_covered: true`, no errors.

---

*Phase: 12-owner*
*Completed: 2027-01-02*
