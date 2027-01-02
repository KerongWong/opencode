---
phase: 12-owner
artifact: evl-01-booted-dirty
created: "2027-01-02"
status: partial
diagnostic_mode: diagnostic
diagnostic_observed: true
write_call_counter_used: true
case1_early_edit_preserved: true
case2_write_skipped: true
adapter_baseline_sha256: da2e52e57c18a755445a006e506f0e9b80b0a5b6175acf90ca107f5830b998c6
adapter_restored_sha256: da2e52e57c18a755445a006e506f0e9b80b0a5b6175acf90ca107f5830b998c6
diagnostic_binary_sha256: 4c80abd5bdcb26d532f05fe6dae730db99c2872988968e0d5f05e6852d304d75
clean_binary_sha256: a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef
clean_binary_built_at: 2027-01-01T21:38:40Z
observed_at: 2027-01-01T21:37:56Z
---

# EVL-01: `BootedDirty` evaluation record

**Status:** partial — the DC-27 minimal write-skip is fixed in source and observed through a bounded
diagnostic build (`[Real-host — diagnostic-build synthetic-attendance]`); the concurrent
`Early -> Ready` whole-document overwrite boundary remains unresolved and no safe-merge claim is
made. The diagnostic hook was removed, the adapter was restored byte-identically, and the clean
binary was rebuilt and recorded.

Evidence labels used in this record are separated by class:

- `[Code audit]` — Phase predicate table, fixed behavior and DC-27 write-skip semantics read from
  current source lines.
- `[Real-host — diagnostic-build synthetic-attendance]` — bounded isolated diagnostic-build
  observation of the 3s pre-`Ready` window, Case 1 early-edit preservation and Case 2 revert-to-boot
  write-skip with a write-call counter. Never human-attended; never used as clean-acceptance
  evidence.
- `[Build/check]` — hook removal grep, byte-identical adapter hash, clean rebuild and clean binary
  SHA-256.

## Phase table (storage Phase vs feature Phase)

Storage owns a separate `enum Phase` in `apps/desktop/src/workspace/lifecycle/storage.rs:47-62`
(`Memory` `:49`, `Opening` `:51`, `Booted` `:53`, `Joining` `:55`, `Early` `:60`, `Ready` `:61`);
the feature crate owns `Phase` in `features/workspace-registry/src/state.rs:19-28` (`Waiting` `:20`,
`Booted` `:22`, `BootedDirty` `:25`, `Ready` `:27`). They are distinct machines joined only by the
adapter predicates `storage_ready()` (`apps/desktop/src/workspace/registry.rs:332-334` →
`storage::is_ready()`, `storage.rs:356-358`) and `storage_boot_readable()`
(`apps/desktop/src/workspace/registry.rs:336-338` → `is_ready() || boot_packet().is_some()`);
the hydrating feature arm is `hydrate_scope` (`features/workspace-registry/src/lib.rs:95-256`).

| Storage `Phase` (native) | `storage_ready()` (is_ready) | `boot_packet()` | Feature `Phase` behavior in `hydrate_scope` |
|---|---|---|---|
| `Memory` | true (in-memory run) | `None` | Non-persistent/fixture run short-circuits at `lib.rs:96-106` directly to `Phase::Ready`; never enters `Booted`/`BootedDirty`. Also Story and any `persists() == false` fixture path. |
| `Opening` (`storage.rs:51`) | false (`DOCS_INDEX_READY` false, `storage.rs:356-358`) | `None` (only `Booted`/`Joining` return `Some`, `storage.rs:619-621`) | First hydrate call has `ready == false` and `boot == false`; a missing scope inserts `Phase::Waiting` (`lib.rs:248-254`). |
| `Booted` / `Joining` (`storage.rs:53,55`) | false until stage B joins | `Some` (`storage.rs:619-621`) | `boot && phase_tag == 0` arm (`lib.rs:205-247`) decodes the boot-packet document and sets `Phase::Booted(doc)` (`lib.rs:230`). This is the native `Booted` entry where early edits can happen. |
| `Early` (`storage.rs:60`; entered on `Event::Need` when stage B is already done, `storage.rs:161-163`, exited on `Event::Presented` → `Phase::Ready(storage)`, `storage.rs:170`) | false while `DOCS_INDEX_READY` is not yet true | `None` (`storage.rs:619-621` matches only `Booted`/`Joining`) | A scope in `Phase::Booted` (`phase_tag == 1`) satisfies neither `if ready` (`lib.rs:108,120`) nor `if boot && phase_tag == 0` (`lib.rs:205`), so the feature **pauses in `Booted` holding its pre-`Early` snapshot** and reads nothing new during `Early`. |
| `Ready` (`storage.rs:61`) | true (`storage.rs:356-358`) | `None` | `if ready` arm (`lib.rs:120`): `phase_tag == 2` promotion (`lib.rs:122-151`), `0 | 1` raw decode to `Phase::Ready(doc)` (`lib.rs:152-201`; `phase_tag == 1` behaves like a reload), `phase_tag == 3` returns early (`lib.rs:117-119`). |
| `wasm32` / Web (`boot_packet()` always `None`, `storage.rs:623`) | true once storage is ready (`wasm32` Phase is `Memory`/`Ready`, `storage.rs:66-73`) | always `None` | With `boot == false` and `ready == true`, the first hydrate goes `Waiting -> Ready` directly through `lib.rs:152-201`; feature `Booted`/`BootedDirty` is never entered on Web/wasm. |

[Code audit] The `Booted` → `BootedDirty` transition happens in `actions::commit_candidate`
(`features/workspace-registry/src/actions.rs:218-263`): a `Phase::Booted` change with `persists()`
true becomes `Phase::BootedDirty(candidate)` (`:234-241`); further changes keep it
`BootedDirty` (`:243-246`); no storage write occurs in either arm (`write = None`). `persists()` is
`App::persists()` = `self.live() && attended()` (`apps/desktop/src/app.rs:594`); Story/`--fixture`
runs have `persists() == false` and therefore keep `Phase::Ready` directly (`lib.rs:96-106`) and
cannot enter `Booted` or `BootedDirty`.

## Fixed behavior

[Code audit] Pre-`Ready` mutations made between `Booted` and `Ready` remain `BootedDirty` until
storage is ready; they are **not overwritten by pre-edit storage** because the `phase_tag == 2`
arm (`lib.rs:122-151`) promotes the `BootedDirty` candidate instead of re-decoding the stored
document (`0 | 1` arm would reload). On `Ready` they persist at most once:

- DC-27 minimal write-skip in `hydrate_scope` `phase_tag == 2` (`lib.rs:122-151`):
  1. `scope_state.sync_scroll()` (`state.rs:85-90`) is called before capture (`lib.rs:130`).
  2. The candidate is cloned from `Phase::BootedDirty` (`lib.rs:131-134`); a non-`BootedDirty`
     phase returns `false`.
  3. The feature **always promotes** `scope_state.phase = Phase::Ready(candidate.clone())`
     (`lib.rs:136`) after `sync_scroll`; it never stays `BootedDirty` and never downgrades.
  4. Only when `platform_mismatch_entries == 0` (`lib.rs:139`) it performs a **single**
     `host.storage_read_json(STORAGE_NAMESPACE, &key)` (`lib.rs:140`); there is no second storage
     read.
  5. The stored JSON is decoded with the **same** `HostPlatform` via
     `WorkspaceRegistry::from_json_for(value, platform)` and compared semantically with `==` to
     the candidate (`lib.rs:141-145`); stored `None` yields `same = false` (`lib.rs:145`).
  6. `host.storage_write_json(STORAGE_NAMESPACE, &key, &candidate.to_json())` is called **once
     only** when stored is `None` or semantically different (`lib.rs:146-148`); when the decoded
     stored document is semantically equal, `storage_write_json` is skipped.
  7. No field-level merge and no second read are added; the `Early`-activated dirty scope still
     writes at most once.

Residual boundary (see `## Residual boundary`): external storage changes written by another window
between the pre-`Early` snapshot and `Ready` are still overwritten wholesale by the candidate write
when it fires; DC-27 skips only the semantically-equal write.

## Write-skip result

[Real-host — diagnostic-build synthetic-attendance] A bounded diagnostic build was run in an
isolated sandbox (short `T/p12-evl01-*` sandbox with fresh `RUNE_DIRS_ROOT`, isolated
`HOME`/`TMPDIR`/`XDG_*`, scratch server SQLite via `OPENCODE_DB`, scratch `opencode serve`
behind an ephemeral auth-injecting loopback proxy, neutral seeded POSIX directories `work/alpha`,
`work/beta`, `anchor` and neutral document title IDs `EVL Alpha` / `EVL Beta`). The sandbox was
removed after the run; only neutral scalars/booleans were recorded.

Diagnostic build change (temporary, marker `V11_TEMP_DIAGNOSTIC_HOOK`): in the adapter
(`apps/desktop/src/workspace/registry.rs`, restored afterwards) `storage_ready()` returned `false`
for a fixed 3-second real window (`rune::time::Instant`) from the initial boot-packet
observation/readiness, keeping real `persists() == true` and the real SQLite storage; the adapter
`storage_write_json` path incremented a write-call counter and emitted a marker-only line
`V11_TEMP_DIAGNOSTIC_HOOK write_call count=<n>`. No `packages/core` storage, feature crate
semantics or dependencies were touched.

- **Cold seed + warm `boot`:** client SQLite seeded with the neutral registry document
  (`entries` for alpha/beta, `scrollTop: 0`, `expanded: {}`), `settings.v3` registry mode,
  `boot` cleared and `application_id=0`, then a warm launch+quit refreshed the `boot` record
  (observed `length(data) = 29383` bytes, `application_id = 3`). The warm runs produced zero
  registry writes and kept the seeded value/`updated_at` unchanged.
- **Case 1 (early edit preserved + one write):** during the 3s window (window_start → release
  `2977 ms` warm observation; Case 1 release at `2982 ms`), the seeded row
  `registry-row-workspace:<alpha>` with title `EVL Alpha` was visible at `30 ms` and tapped at
  `73 ms` (inside the window, before `window_release`). Diagnostic write-call counter at promotion:
  `write_calls = 1` (`writes_before_release = 0`). Offline SQLite after clean quit: both seeded
  entries (`EVL Alpha`, `EVL Beta`) present, `expanded` contains the alpha key `true`,
  `updated_at` advanced. `case1_early_edit_preserved=true`.
- **Case 2 (revert-to-boot write-skip):** baseline reseeded and warm `boot` refreshed (29383 bytes,
  `application_id = 2`); inside the 3s window the alpha row was tapped at `105 ms` and tapped
  again at `236 ms` to revert to the exact boot value (release at `2976 ms`). Diagnostic
  write-call counter at promotion/quit: `write_calls = 0`; offline SQLite stored `value` bytes and
  `updated_at` are identical to the seeded baseline. `case2_write_skipped=true`. This is backed by
  the diagnostic write-call counter plus the semantic-equality code gate (`lib.rs:139-148`), **not**
  by SQL `updated_at` alone.
- **Hook removal and clean rebuild:** `[Build/check]` the adapter was restored with targeted
  removal of every temporary line (no `git checkout`/`git reset`); `shasum -a 256
  apps/desktop/src/workspace/registry.rs` = `da2e52e57c18a755445a006e506f0e9b80b0a5b6175acf90ca107f5830b998c6`
  (byte-identical to the pre-plan baseline copy). `rg -n "V11_TEMP_DIAGNOSTIC_HOOK"
  packages/desktop` exits 1 (0 matches). `cargo build -p opencode-desktop --offline` rebuilt the
  clean binary at `2027-01-01T21:38:40Z`.
- **Clean binary SHA-256:** the clean binary SHA-256 is `clean_binary_sha256` =
  `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`
  (clean `target/debug/opencode-desktop`, rebuilt from restored source; the diagnostic binary was
  `4c80abd5bdcb26d532f05fe6dae730db99c2872988968e0d5f05e6852d304d75` and is never used as clean
  acceptance evidence).

[Code audit] Decision basis independent of the run: the DC-27 flow reads stored JSON once, decodes
with the same `HostPlatform` through `from_json_for`, skips `storage_write_json` when equal, and
always promotes `Phase::Ready(candidate)`; `storage::set_json` (`storage.rs:484`) → `set` (`:483`)
→ `put` (`:532`) forwards to `json_writer::put_sync`/`put_raw`, so SQL `updated_at` alone never
proves a zero write-call count (`storage.rs:482` comment notwithstanding). Result-mode fields were
written to external temp `T/p12-verify/evl01-result.txt` (`mode=diagnostic`,
`diagnostic_observed=true`, `write_call_counter_used=true`, `case1_early_edit_preserved=true`,
`case2_write_skipped=true`, `hook_removed=true`).

## Residual boundary

- **Concurrent `Early -> Ready` external overwrite remains unresolved.** A second window (or any
  external writer) changing storage between the pre-`Early` snapshot and `Ready` is overwritten
  wholesale when the `BootedDirty` candidate differs from stored and writes once. There is no
  field-level merge, no multi-window safe-merge claim, and DC-27 only skips the semantically equal
  write (`lib.rs:122-151`). A future field-level merge was explicitly out of scope for Phase 12.
- **Story cannot enter `Booted`/`BootedDirty`.** Story and `--fixture` runs have
  `persists() == false` (`apps/desktop/src/app.rs:594`), so `hydrate_scope` short-circuits to
  `Phase::Ready` directly (`lib.rs:96-106`) and never runs `Waiting -> Booted -> BootedDirty`.
  Story is never used as `BootedDirty` evidence in this record or phase, and no Story variant was
  added.
- **SQL `updated_at` alone never proves zero `storage_write_json` calls.** Storage skips
  same-value writes and only updates `updated_at` on a changed value (`storage.rs:482-484,532-552`);
  write-skip claims require the semantic-equality code gate plus the diagnostic write-call counter
  used above.
- **Web/wasm** never enters `Booted`/`BootedDirty` because `boot_packet()` is always `None`
  (`storage.rs:623`); that is a documented platform boundary, not an observed native timing claim.

## Evidence labels and commands

Labels used: `[Code audit]` (Phase table, fixed behavior, residual boundary); `[Real-host —
diagnostic-build synthetic-attendance]` (the bounded diagnostic-build Case 1/Case 2 observation
only); `[Build/check]` (hook removal, adapter hash, clean rebuild). No `[Real-host — human-attended]`
record exists for EVL-01; no human attendance is claimed. Real-host timing is observed only for the
synthetic diagnostic build, never inferred from Story, code audit or SQL `updated_at`.

Commands and citations (run from `packages/desktop` unless noted):

- Source citations: `storage.rs:47-62`, `:131-143`, `:161-163`, `:170`, `:356-358`, `:428-445`,
  `:483-484`, `:532-552`, `:619-623`; `features/workspace-registry/src/lib.rs:95-256` (arms
  `:96-106`, `:108-119`, `:120-151`, `:152-201`, `:205-247`, `:248-254`);
  `features/workspace-registry/src/state.rs:19-28`, `:85-90`;
  `features/workspace-registry/src/actions.rs:218-263`; `apps/desktop/src/app.rs:594`;
  `apps/desktop/src/workspace/registry.rs:332-346`; `features/workspace-registry/src/host.rs:143-148`.
- Adapter hash before/after: `shasum -a 256 apps/desktop/src/workspace/registry.rs` =
  `da2e52e57c18a755445a006e506f0e9b80b0a5b6175acf90ca107f5830b998c6` (baseline and restored
  byte-identical; baseline copy recorded in `T/p12-verify/adapter-before.sha256` /
  `T/p12-verify/registry.rs.before`).
- Hook removal proof: `rg -n "V11_TEMP_DIAGNOSTIC_HOOK" packages/desktop` → exit 1 (0 matches).
- Clean rebuild: `cargo build -p opencode-desktop --offline` (clean binary built
  `2027-01-01T21:38:40Z`); `shasum -a 256 target/debug/opencode-desktop` =
  `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef` (recorded verbatim in
  `T/p12-verify/evl01-result.txt` as `clean_binary_sha256`).
- Diagnostic binary SHA-256: `4c80abd5bdcb26d532f05fe6dae730db99c2872988968e0d5f05e6852d304d75`
  (never used for clean acceptance evidence); observation completed `2027-01-01T21:37:56Z`.
- Protected baseline: `shasum -a 256 -c T/p12-verify/protected-baseline.sha256` → all 23 OK; no
  `p12-evl01-*` sandbox directory remains (`find T -maxdepth 1 -type d -name 'p12-evl01-*'` = 0);
  `git diff --cached --name-only` empty; HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`
  (`commits: 0`).

## Probe accounting (EVL-01 edge-probe flagged assumptions)

- **EVL-01 (boundary, unresolved):** the boundary between the pre-`Early` boot snapshot, the
  storage `Early` window (`boot_packet() == None`, `is_ready() == false`) and `Ready` is documented
  from the cited code lines and the 3s diagnostic window; deterministic real-host holding of the
  `Early` boundary itself is not claimed. Flagged assumption remains unresolved, not upgraded.
- **EVL-01 (precision, unresolved):** write-call precision at promotion is proven by the
  diagnostic write-call counter plus the semantic-equality code gate, not by SQL `updated_at`;
  timing precision beyond the configured 3s window is not claimed. Flagged assumption remains
  unresolved, not upgraded.

Cumulative phase distribution unchanged: 11 (12-02) + 2 (here) + 3 (12-04) + 10 (12-05) + 5
(12-07) = 31, zero drops; neither item upgraded to a truth or backstop.
