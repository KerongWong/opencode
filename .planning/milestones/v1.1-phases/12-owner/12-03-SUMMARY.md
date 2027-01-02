---
phase: 12-owner
plan: "03"
subsystem: desktop-workspace-registry
tags: [rust, rune, workspace-registry, booted-dirty, evaluation, diagnostic-build, evidence-discipline]
requires:
  - phase: 12
    plan: "01"
    provides: "EVL-01 DC-27 write-skip in hydrate_scope phase_tag == 2"
provides:
  - ".planning/phases/12-owner/12-EVL-BOOTEDDIRTY.md: dated EVL-01 record (dual Phase table, fixed behavior, DC-27 write-skip result, residual boundary, evidence labels/commands/SHAs)"
  - "Bounded diagnostic-build synthetic-attendance observation: Case 1 early edit preserved + one write, Case 2 revert-to-boot write-skip with diagnostic write-call counter"
  - "Restored adapter byte-identical (da2e52...), hook removed (rg exit 1), clean binary rebuilt and SHA recorded (a25fac7d...)"
affects: [12-04-EVL-HOSTPLATFORM, 12-05-REAL-HOST-ACCEPTANCE, 12-07]

actuals:
  tokens: 46000
  basis: touched
  tasks: 2
  commits: 0

tech-stack:
  added: []
  patterns:
    - "Temporary V11_TEMP_DIAGNOSTIC_HOOK adapter-only diagnostic build: 3s storage_ready false window (rune::time::Instant) + write-call counter, removed with targeted edits and byte-identical restore"
    - "Bounded isolated real-host sandbox: fresh RUNE_DIRS_ROOT/HOME/XDG/TMPDIR, scratch opencode serve behind ephemeral auth-injecting loopback proxy, --live --inspect-socket, warm boot seed, clean quit via inspect quit {confirm:true}"
    - "Evidence separation: [Code audit] semantics vs [Real-host — diagnostic-build synthetic-attendance] observation vs [Build/check] hook removal/hash/rebuild"

key-files:
  created:
    - .planning/phases/12-owner/12-EVL-BOOTEDDIRTY.md
  modified: []

key-decisions:
  - "Ran the bounded P-21 diagnostic-build observation instead of the code-audit fallback; both cases passed (Case 1 write_calls=1, Case 2 write_calls=0 with stored bytes/updated_at equal baseline)"
  - "Diagnostic hook confined to adapter registry.rs storage_ready/storage_boot_readable/storage_write_json with exact V11_TEMP_DIAGNOSTIC_HOOK marker on every temporary line; no packages/core, feature crate or dependency edits"
  - "Restored adapter via targeted reverse edits (no git checkout/reset); SHA matches pre-plan baseline da2e52... and marker grep exits 1; clean rebuild recorded a25fac7d..."
  - "Record keeps residual boundary explicit: concurrent Early -> Ready whole-document overwrite unresolved, no field-level merge/safe-merge claim; Story (persists() == false) never used as BootedDirty evidence; SQL updated_at alone never proves zero storage_write_json calls"

patterns-established:
  - "Diagnostic-build labelling and clean-binary separation: diagnostic binary 4c80abd5... never reused for clean acceptance; clean binary a25fac7d... bound to rebuilt restored source"
  - "External temp harness (Node built-ins + node:sqlite) under approved T/p12-verify; sandbox removed after run; only neutral scalars/booleans recorded"

requirements-completed: [EVL-01]

coverage:
  - id: D1
    description: "Bounded V11_TEMP_DIAGNOSTIC_HOOK BootedDirty diagnostic-build observation: 3s pre-Ready window, warm boot, Case 1 early edit preserved with one write-call, Case 2 revert-to-boot zero write-call, adapter restored byte-identically, hook removed, clean binary rebuilt"
    requirement: EVL-01
    verification:
      - kind: other
        ref: "Task 1 automated verify (evl01-result.txt fields, adapter sha da2e52..., rg V11_TEMP_DIAGNOSTIC_HOOK exit 1, cargo build -p opencode-desktop --offline, clean binary sha a25fac7d..., no p12-evl01-* dir, staged empty, HEAD 1d67a967...)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Dated EVL-01 record 12-EVL-BOOTEDDIRTY.md: storage vs feature Phase table with source citations, fixed behavior + DC-27 write-skip, diagnostic-build write-skip result, residual Early -> Ready boundary, Story/SQL updated_at boundaries, evidence labels/commands/SHAs/times, 2-item probe accounting"
    requirement: EVL-01
    verification:
      - kind: other
        ref: "Task 2 automated verify (frontmatter date, required tokens Phase table/DC-27/residual/evidence labels, clean SHA from evl01-result.txt verbatim, diagnostic label present, privacy patterns absent)"
        status: pass
    human_judgment: false
duration: 8min
completed: 2027-01-02
status: complete
---

# Phase 12 Plan 03: EVL-01 BootedDirty Evaluation Summary

**Dated EVL-01 BootedDirty record with a bounded diagnostic-build synthetic-attendance observation (Case 1 early edit preserved + one write-call, Case 2 revert-to-boot zero write-calls), adapter restored byte-identical, hook removed and clean binary rebuilt**

## Performance

- **Duration:** ~8 min
- **Started:** 2027-01-01T21:33Z (approx.)
- **Completed:** 2027-01-01T21:40Z
- **Tasks:** 2/2
- **Files created:** 1 (`.planning/phases/12-owner/12-EVL-BOOTEDDIRTY.md`)
- **Commits:** 0 (per project AGENTS.md: no `git add`/`git commit`; HEAD unchanged at `1d67a967cb51bc663fc967067221d5e117628f5b`)

## Accomplishments

- **Task 1 — bounded P-21 diagnostic observation executed (no fallback):** temporary `V11_TEMP_DIAGNOSTIC_HOOK` lines only in `packages/desktop/apps/desktop/src/workspace/registry.rs` forced `storage_ready()` false for a real 3s window (`rune::time::Instant`) after boot readiness and incremented a write-call counter inside `storage_write_json` with marker-only stderr lines; real `persists() == true` and real SQLite were kept. Diagnostic binary SHA-256 `4c80abd5bdcb26d532f05fe6dae730db99c2872988968e0d5f05e6852d304d75`.
- **Isolated sandbox run:** fresh short `T/p12-evl01-*` sandbox with isolated `RUNE_DIRS_ROOT`, `HOME`, `TMPDIR`, `XDG_*`; neutral seeded POSIX dirs `work/alpha`, `work/beta`, `anchor`; scratch `opencode serve` (`OPENCODE_DB` scratch SQLite) behind an ephemeral auth-injecting loopback proxy; desktop launched `--live --server <proxy> --directory <anchor> --inspect-socket <sandbox>/i.sock --inspect-background --no-local-server`; warm launch+quit refreshed the `boot` record (29383 bytes). Sandbox removed after the run (0 `p12-evl01-*` dirs remain).
- **Case 1 (early edit preserved + one write):** during the 3s window the seeded row `registry-row-workspace:<alpha>` (title `EVL Alpha`, visible at 30 ms) was tapped at 73 ms; window release at 2982 ms. Diagnostic write-call counter at promotion `write_calls = 1` (`writes_before_release = 0`); offline SQLite after clean quit contained both seeded entries, `expanded` alpha key true, `updated_at` advanced. `case1_early_edit_preserved=true`.
- **Case 2 (revert-to-boot write-skip):** baseline reseeded and warm boot refreshed; inside the window row tapped at 105 ms then tapped again at 236 ms to revert to the exact boot value (release at 2976 ms). Write-call counter `write_calls = 0`; stored `value` bytes and `updated_at` identical to the baseline seed. `case2_write_skipped=true` (counter + semantic-equality gate, not SQL `updated_at` alone).
- **Restore + clean rebuild:** every temporary hook line removed with targeted edits (no `git checkout`/`git reset`); adapter SHA-256 `da2e52e57c18a755445a006e506f0e9b80b0a5b6175acf90ca107f5830b998c6` (byte-identical to baseline copy); `rg -n "V11_TEMP_DIAGNOSTIC_HOOK" packages/desktop` exit 1; `cargo build -p opencode-desktop --offline` produced clean binary SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` at `2027-01-01T21:38:40Z`; protected baseline `shasum -a 256 -c` 23/23 OK; staged empty; HEAD `1d67a967...`.
- **Task 2 — dated record authored:** `.planning/phases/12-owner/12-EVL-BOOTEDDIRTY.md` (frontmatter `phase: 12-owner`, `artifact: evl-01-booted-dirty`, `created: "2027-01-02"`, `status: partial`) contains the storage `Phase` vs feature `Phase` table with exact line citations (`storage.rs:47-62,131-143,161-163,170,356-358,619-623`; `lib.rs:95-256` arms), fixed behavior + DC-27 minimal write-skip (`sync_scroll`, always `Phase::Ready(candidate)`, single `storage_read_json`, same-platform `from_json_for == candidate`, write once only when stored `None`/different, equal skips `storage_write_json`, no field merge/second read), the diagnostic write-skip result, residual `Early -> Ready` whole-document overwrite boundary, Story/`persists() == false` and SQL `updated_at` boundaries, evidence labels/commands/SHAs/UTC times, and the 2-item edge-probe accounting.
- **Temp evidence record:** `T/p12-verify/evl01-result.txt` (`mode=diagnostic`, `diagnostic_observed=true`, `write_call_counter_used=true`, `case1_early_edit_preserved=true`, `case2_write_skipped=true`, `hook_removed=true`, `adapter_sha256=da2e52...`, `clean_binary_sha256=a25fac7d...`, `clean_binary_built_at=2027-01-01T21:38:40Z`, `diagnostic_binary_sha256=4c80abd5...`), plus `evl01-run.json`, `adapter-before.sha256`, `registry.rs.before`, `run_evl01.mjs` (cleaned in 12-07).

## [Code audit]

- **Phase table basis:** storage `enum Phase` (`apps/desktop/src/workspace/lifecycle/storage.rs:47-62`), `Event::Need` → `Phase::Early` (`:161-163`), `Event::Presented` → `Phase::Ready` (`:170`), `is_ready()` (`:356-358`), `boot_packet()` native `Some` only in `Booted`/`Joining` (`:619-621`) and always `None` on wasm32 (`:623`). Feature `Phase` (`features/workspace-registry/src/state.rs:19-28`), `hydrate_scope` arms (`lib.rs:95-256`: non-persist `:96-106`, `phase_tag` `:108-115`, `phase_tag==2` `:122-151`, ready `0|1` `:152-201`, boot `:205-247`, Waiting `:248-254`). Adapter predicates `apps/desktop/src/workspace/registry.rs:332-346`.
- **DC-27 flow audited as implemented in 12-01:** `sync_scroll` before capture (`lib.rs:130`), candidate clone + unconditional `Phase::Ready(candidate.clone())` (`:136`), single `storage_read_json` (`:140`), `from_json_for(value, platform) == candidate` (`:141-145`), write only when `!same` (`:146-148`), mismatch gate `:139`. `actions::commit_candidate` Booted→BootedDirty (`actions.rs:234-241`), BootedDirty stays (`:243-246`), Ready write gate (`:247-256`). `persists()` = `live() && attended()` (`apps/desktop/src/app.rs:594`).
- **Residual boundary:** concurrent `Early -> Ready` external whole-document overwrite remains unresolved (no field-level merge, no safe-merge claim). Story cannot enter `Booted`/`BootedDirty` (`persists() == false` keeps `Ready` directly). SQL `updated_at` alone never proves zero `storage_write_json` calls (`storage::set_json`→`set`→`put`, `storage.rs:483-484,532-552`, `storage.rs:482` comment notwithstanding).
- **Edge-probe accounting:** this plan surfaces the 2 EVL-01 unresolved edge-probe items (boundary, precision) as flagged assumptions in the record, never upgraded; cumulative phase distribution remains 11 (12-02) + 2 (here) + 3 (12-04) + 10 (12-05) + 5 (12-07) = 31, zero drops.

## [Real-host — diagnostic-build synthetic-attendance]

- **Evidence class:** `[Real-host — diagnostic-build synthetic-attendance]` only (programmatic inspect socket + offline SQLite on a temporary diagnostic build; never human-attended, never clean acceptance evidence, never upgraded).
- **Diagnostic build:** temporary `V11_TEMP_DIAGNOSTIC_HOOK` adapter edits (3s `storage_ready` false window after boot readiness + write-call counter/marker lines); binary SHA-256 `4c80abd5bdcb26d532f05fe6dae730db99c2872988968e0d5f05e6852d304d75`; every temporary line contained the marker; restored afterwards.
- **Observation results:** warm boot refreshed (29383 bytes, application_id 3); Case 1 visible 30 ms / tap 73 ms / release 2982 ms, `write_calls=1`, entries preserved, alpha expanded, `updated_at` advanced; Case 2 tap 105 ms / tap 236 ms / release 2976 ms, `write_calls=0`, stored bytes and `updated_at` equal baseline. Observation completed `2027-01-01T21:37:56Z`.

## [Build/check]

- `shasum -a 256 apps/desktop/src/workspace/registry.rs` → `da2e52e57c18a755445a006e506f0e9b80b0a5b6175acf90ca107f5830b998c6` (equals baseline; `cmp` byte-identical to backup).
- `rg -n "V11_TEMP_DIAGNOSTIC_HOOK" packages/desktop` from `packages/desktop`: exit 1 (0 matches).
- `cargo build -p opencode-desktop --offline` from `packages/desktop`: exit 0 (clean rebuild; `Finished dev profile ...`), clean binary SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`, built `2027-01-01T21:38:40Z`.
- `shasum -a 256 -c T/p12-verify/protected-baseline.sha256` from `packages/desktop`: 23/23 OK.
- Task 1 automated verify: PASSED (`TASK1-VERIFY-OK`); Task 2 automated verify: PASSED (`TASK2-VERIFY-OK`).
- `find T -maxdepth 1 -type d -name 'p12-evl01-*'` = 0; `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`.

## Task Commits

No commits — project `AGENTS.md` forbids `git add` / `git commit`; all changes left uncommitted in the working tree (`commits: 0`, `plan_head_before = plan_head_after = 1d67a967cb51bc663fc967067221d5e117628f5b`).

1. **Task 1: Bounded diagnostic observation, adapter restore and clean rebuild** — uncommitted (temporary hook edits applied and reversed; external temp under `T/p12-verify`)
2. **Task 2: Author dated EVL-01 record** — uncommitted (new file `.planning/phases/12-owner/12-EVL-BOOTEDDIRTY.md`)

## Files Created/Modified

- `.planning/phases/12-owner/12-EVL-BOOTEDDIRTY.md` — new dated EVL-01 BootedDirty evaluation record (dual Phase table, fixed behavior + DC-27 write-skip, diagnostic-build result, residual boundary, evidence labels/commands/SHAs/times, 2-item probe accounting).
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — temporary `V11_TEMP_DIAGNOSTIC_HOOK` lines during the diagnostic build only; final file byte-identical to pre-plan baseline (`da2e52...`), no net change.
- External temp (cleaned in 12-07): `T/p12-verify/evl01-result.txt`, `evl01-run.json`, `adapter-before.sha256`, `registry.rs.before`, `run_evl01.mjs`.

## Decisions Made

- Executed the P-21 diagnostic-build observation rather than the code-audit fallback; both cases observed as expected, so `mode=diagnostic`, `diagnostic_observed=true`.
- Kept the diagnostic hook adapter-only and marker-prefixed on every line; restored with targeted reverse edits (no git checkout/reset) and verified byte-identical before the clean rebuild.
- Kept diagnostic binary SHA (`4c80abd5...`) separate from clean binary SHA (`a25fac7d...`); diagnostic observations labeled `[Real-host — diagnostic-build synthetic-attendance]` and never reused for clean acceptance.
- Documented the 2 EVL-01 unresolved edge-probe assumptions (boundary, precision) without upgrading them; cumulative 31 distribution unchanged.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

- First harness trial failed on `wait` timeout units (the inspect `wait` timeout parameter is seconds, capped at 300, not milliseconds); corrected the harness timeouts to seconds and the full run then observed both cases (recorded as a harness fix only, no repository impact).

## User Setup Required

None - no external service configuration required.

## Threat Flags

None — the diagnostic hook was removed and adapter restored byte-identically (T-12-09 over-claim mitigated by evidence labels + counter; T-12-10 tampering mitigated by pre-hook SHA, restore, grep exit 1 and clean rebuild SHA; T-12-11 information disclosure mitigated by neutral sandbox/IDs and removed sandbox; T-12-SC no dependency/Cargo edits or installs).

## Next Phase Readiness

- EVL-01 evaluation record complete with truthful diagnostic-build evidence and clean binary SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` for 12-04 EVL-03 / 12-05 final acceptance build binding.
- Residual concurrent `Early -> Ready` whole-document overwrite boundary documented (no field-level merge/safe-merge claim).
- All edits and the record remain uncommitted in the working tree; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b` unchanged.

---

## Self-Check: PASSED

- Found: `.planning/phases/12-owner/12-EVL-BOOTEDDIRTY.md`; Found: `.planning/phases/12-owner/12-03-SUMMARY.md`.
- Commits: 0 (per project AGENTS.md policy, no `git add`/`git commit`; `git diff --cached --name-only` empty; HEAD remains `1d67a967cb51bc663fc967067221d5e117628f5b`). No commit hash to verify.
- Task 1 and Task 2 automated verify blocks executed and passed;
  `gsd-tools query uat.classify-coverage` is not available in the installed gsd-tools version (`Unknown uat subcommand`), so the coverage block was verified manually against the template's `<coverage_guidance>`.

---

*Phase: 12-owner*
*Completed: 2027-01-02*
