---
phase: 12-owner
artifact: real-host-acceptance
created: "2027-01-02"
status: partial
---

# Phase 12 Real-Host Acceptance (ACC-01 Smoke + ACC-05 Synthetic-Attendance) — 2027-01-02

Dated ACC-01 native smoke + ACC-05 agent-run acceptance record bound to the final
clean binary rebuilt from the frozen Phase 12 tree. Evidence class:
**[Real-host — synthetic-attendance]** only — programmatic inspect-socket driving
and offline read-only SQLite on an isolated scratch sandbox. No human attended;
all human rows stay `[pending (manual/human-attended)]`. No production source was
modified by this plan (`commits: 0`).

- **Clean binary:** `packages/desktop/target/debug/opencode-desktop`, SHA-256
  `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`
  (rebuilt from frozen source; matches `T/p12-verify/final-build-info.txt`
  `final_binary_sha256` and the 12-03 clean binary).
- **build-skew:** none (`build_skew=false`; final SHA equals
  `evl01-result.txt` `clean_binary_sha256` and `evl03-probe-result.txt`
  `clean_binary_sha256`), so no earlier probe row required re-run and
  `12-EVL-HOSTPLATFORM.md` needed no update.
- **Frozen source:** `T/p12-verify/final-source.sha256` (29 files) verifies with
  `shasum -a 256 -c` 29/29 OK after the acceptance runs.
- **Isolation:** fresh `T/p12-realhost-<timestamp>` sandbox removed after the run
  (0 `p12-realhost-*` directories remain) with fresh `RUNE_DIRS_ROOT`, isolated
  `HOME`/`XDG_*`/`TMPDIR`, two separate scratch `opencode serve` processes
  (the local server behind an ephemeral auth-injecting loopback proxy, and a
  distinct neighbor HTTP server with its own DB/port/credentials), neutral
  paths only (`/work/alpha`, `/work/beta`, `/work/gamma`, `/work/missing-dir`
  under the sandbox; `neighbor-work/nb-alpha`), and neutral scratch session
  rows. Harness: `T/p12-verify/run_p12_real_host.mjs`; raw result
  `T/p12-verify/p12-realhost-run.json`; machine result
  `T/p12-verify/real-host-result.txt`.
- **Original value backup:** pre-seed scratch `workspace-registry.v1` row was
  absent (fresh schema); baseline value bytes exported to
  `T/p12-verify/p12-baseline-value.bin` (SHA-256
  `ca34beb3243418f34f210d79adc9c87ebef2ea796476097083c97603763fb522`,
  `updated_at=1798700000100`, `pre_seed_present=false`; manifest in
  `T/p12-verify/p12-baseline.txt`). No user profile DB/session/credential was
  touched.

## Native smoke

Class: `[Real-host — synthetic-attendance]` on the clean binary.

- **Custom sidebar renders registered rows:** `registry-row-workspace:` keys for
  the seeded entries (`/work/alpha`, `/work/beta`, `/work/gamma`,
  `/work/missing-dir`) rendered in `workspace-registry` (`registry-scroll`).
- **Show more appears and works:** with 7 seeded sessions in `/work/alpha`,
  `BASE_ROWS=5` showed 5 session rows plus
  `registry-waterline-more:<key>`; tapping it revealed all 7 rows and the
  Show more key disappeared (memory-only, zero storage write — see zero-change
  matrix). `Show more` observed.
- **Unavailable row/menu state:** `/work/missing-dir` (nonexistent directory)
  rendered its row header and `registry-menu-<key>` while staying forced closed
  despite seeded `expanded=true` (`registry-sessions-<key>` absent); tapping the
  header kept it closed. Observed probe-driven unavailable state.
- **Ordinary remove leaves orphan/maintenance API reachable:** row menu →
  `popup-item-remove` → `registry-remove-dialog` → `registry-remove-confirm`
  removed `/work/gamma` (row hidden, `removedAt` persisted, its own `expanded`
  key dropped); the pre-existing orphan `expanded` key (`/work/orphan-seed`)
  stayed intact and `registry-maintain-expanded` opened
  `registry-maintain-dialog` (maintenance API reachable), then Cancel.
- **Normal exit then SQL parse:** official quit path exit code 0 (`signal=null`);
  offline read-only SQLite shows `workspace-registry.v1` parses with
  `version: workspace-registry.v1`, `entries` array, gamma `removedAt` set,
  gamma `expanded` removed, orphan `expanded` preserved. `native_smoke=pass`.

## SQLite exit/restart

Class: `[Real-host — synthetic-attendance]`.

- **Official quit:** every window quits via inspect `quit {confirm:true}`
  (official quit path), no force-kill, `exit code 0`, `signal=null`.
- **Persisted `expanded` survives restart:** baseline seeded
  `/work/alpha` expanded plus orphan key; in run 1 the row was folded
  (expanded false) after maintenance cleanup; offline SQLite after run 1 shows
  orphan removed and alpha not expanded; relaunch (run 2, no re-seed) shows
  alpha stays collapsed and the orphan row stays hidden with the footer
  disabled (`registry-maintain-dialog` does not open on tap).
- **Orphan cleanup survives restart:** run 2 footer disabled and value
  byte-identical to run 1 (`value` SHA-256 and `updated_at` unchanged across
  restart).
- **Cleanup preserves entries/removedAt/scrollTop:** the seeded
  `removedAt: 30` entry, `scrollTop: 12`, `version` and all other entry fields
  stayed preserved; only the orphan expanded key was removed.
- **Pre-hydration seeds are not overwritten:** pre-seed value backup recorded
  (row absent); seeded baseline survived launch unchanged until the intended
  edits, and the offline SQLite `value` reflected only the explicit operations
  (no reset to defaults). `sqlite_restart=observed`.

## Scope isolation

Class: `[Real-host — synthetic-attendance]`.

- **Two real servers:** one local scratch `opencode serve` (via the ephemeral
  loopback proxy) and a distinct neighbor standalone HTTP `opencode serve` with
  its own DB, port and credentials (not two local sidecars). The neighbor was
  added through the saved server list row and selected in Home
  (`hs-http://127.0.0.1:<port>`), switching the active scope to the non-local
  server key; the registry scroll key changed to
  `workspace-registry-scroll:http://127.0.0.1:<port>` and local rows were hidden
  on the neighbor scope.
- **Two SQLite keys (`hex(key)`/`length(key)`/NUL):**
  - local key `workspace-registry.v1` (`hex(key)`
    `776F726B73706163652D72656769737472792E7631`, 21 bytes);
  - neighbor key `<scope>\0workspace-registry.v1` where `<scope>` is the
    neighbor URL: `length(CAST(key AS BLOB)) = 44` = URL(22) + NUL(1) + 21, NUL
    byte at 1-based position 23 (`instr(CAST(key AS BLOB), X'00') = 23`).
- **Independent reads/writes, no cross-scope writes:** on the neighbor scope the
  neighbor row rendered and its fold persisted only in the neighbor NUL key
  (local `value` SHA-256 and `updated_at` unchanged); then on the local scope a
  local fold persisted only in `workspace-registry.v1` while the neighbor key
  stayed byte-identical. `scope_isolation=observed`.
- **Web `localStorage` reload:** **blocked/pending** — EVL-02 has no fresh
  current wasm/Web bundle (`pwsh`/`wasm-bindgen 0.2.129` missing, `target/web`
  absent per `12-EVL-WEB-PHASE4.md`), so `localStorage` reload was not observed
  and stays `pending`.

## Zero-change matrix

Class: `[Real-host — synthetic-attendance]`. Each row ran in its own settled
window: isolated seed → real interaction → ≥5s settle (≥4s write-behind) →
official quit (exit code 0) → offline read-only SQLite comparison of stored
`value` SHA-256 and `updated_at` (plus code write-gate pairing; `updated_at`
alone is never used as zero-write proof).

| Operation | Observed | Result |
|---|---|---|
| 0-orphan cleanup | footer present, tap opens no `registry-maintain-dialog` | `value` SHA-256 unchanged, `updated_at` unchanged |
| repeat remove | `not_observed` — already-removed entry is hidden by `visible()`, so no UI row/menu exists; `WorkspaceRegistry::remove` no-op path is `[Code audit]` only | n/a |
| duplicate visible Add | `not_observed` — local-scope Add uses the OS-native folder picker (not inspect-drivable) | n/a |
| unchanged rename | rename dialog opened, Save with identical title, dialog closed, row stayed | `value` SHA-256 unchanged, `updated_at` unchanged |
| Remove Cancel | remove dialog opened, `registry-remove-cancel`, dialog closed, row stayed | `value` SHA-256 unchanged, `updated_at` unchanged |
| unavailable header click | unavailable row forced closed; tap stays closed; menu present | `value` SHA-256 unchanged, `updated_at` unchanged |
| unavailable probe flip | directory created → relaunch → header tap folded and persisted (row became available) | probe transition wrote no registry state on its own; the later fold persisted as expected |
| Waterline Show more | Show more key present, click 5 → 7 rows, key gone | `value` SHA-256 unchanged, `updated_at` unchanged |
| Waterline auto-lift | `not_observed` — requires a session in Working/Approval/Input status at index ≥5; no live streaming session seeded (Model/Story evidence only) | n/a |
| mode-off | `navigation.mode = tabs`: Registry sidebar absent (`workspace-registry`/`registry-scroll`), official sidebar and `titlebar-tabs`/`tab-strip` present, Home main content present | `value` SHA-256 unchanged, `updated_at` unchanged |

Write-gate pairing (code audit): `actions::commit_candidate` Ready,
`scroll::persist_user_offset`, `maintenance::clean_orphan_expanded` and the
`BootedDirty -> Ready` promotion write each only call `storage_write_json` when
their own gate passes (`!changed` / `removed == 0` / same-document skip and
`platform_mismatch_entries == 0`), matching the observed unchanged rows.
`zero_change_matrix=observed` (observed rows passed; unreachable rows stay
`not_observed`).

## Mode-off and identity invariants

Class: `[Real-host — synthetic-attendance]` + `[Code audit]`.

- **mode-off:** with `settings.v3` navigation mode `tabs`, the custom Registry
  sidebar was absent, official Tabs/Sessions/Projects shell rendered
  (`sidebar`, `titlebar-tabs`, `tab-strip`, Home main content), and the stored
  Registry key stayed byte-identical (`value` SHA-256 and `updated_at`
  unchanged) — zero Registry reads/writes in mode-off. `mode_off=observed`.
- **identity invariants (official open / ACT-05):** seeded 7 sessions in
  `/work/alpha`; tapping a Registry session row opened the official session
  route; the ACT-05 quick-new button was attempted on an available row. Server
  SQLite `project` table compare: 5 pre-existing rows; existing-row identity
  fields `worktree`, `vcs`, `name`, `icon_url`, `icon_url_override`,
  `icon_color`, `time_archived`, `time_initialized` all **unchanged**
  (`identity_fields_changed: []`); exactly 1 row changed `time_active` on the
  official open (allowed); 1 new project row appeared for the quick-new draft
  directory (new row, not a mutation of existing identity). Unavailable row
  quick-new remains disabled per DC-16 (code audit). `identity_invariants=observed`.

## Backlog 999.7 and 999.14 attempts

- **Backlog 999.7 real-host Add flow:** `not_observed` — on the local scope the
  Registry Add action routes to the OS-native folder picker
  (`pick_settling -> open_folder_dialog`), which the inspect socket cannot
  complete; no fake observation was recorded. Code-audit evidence stands for
  the single `add_folder_in` write path.
- **Backlog 999.14 (variant 11 + variants 0..10):** `not_observed` at real-host
  — the variant 11 scripted matrix and variants 0..10 baseline/no-op regression
  are Model/Story evidence (`persists() == false`), and no scriptable re-run
  harness is retained for this plan; they were not fabricated as real-host
  observations. OS-native picker rows remain honest `not_observed`.
- **HIST-01..HIST-05 live attempt:** no scriptable live channel for the official
  copy/revert/fork HIST-01..HIST-05 flows was established in this bounded run,
  so **no** `T/p12-verify/hist-live-observed.flag` was written and the rows stay
  pending: `HIST-01 pending`, `HIST-02 pending`, `HIST-03 pending`,
  `HIST-04 pending`, `HIST-05 pending`. Official copy/revert path diffs remain
  empty (`git diff` over the forbidden surfaces including
  `session/events/react.rs` is empty). If a future run observes them, 12-07
  owns a dated append to `05-HIST-REGRESSION.md` without rewriting
  historical text; human ON/OFF rows stay `[pending (manual/human-attended)]`.

## Unreachable / not_observed rows

- `not_observed`: repeat remove (UI hidden), duplicate visible Add (OS-native
  picker), Waterline auto-lift (no live attention-status session), backlog
  999.7 real-host Add flow, backlog 999.14 real-host re-run, HIST-01..HIST-05
  live attempt.
- `blocked`/`pending`: Web `localStorage` reload (EVL-02 fresh bundle
  unavailable).
- `pending (manual/human-attended)`: all ACC-02/ACC-03/ACC-04/ACC-05 human rows
  (see `12-HUMAN-ATTENDED-CHECKLIST.md`); no human attended rows exist.

## Human boundary

- This record is **synthetic attendance only** — `[Real-host — synthetic-attendance]`.
  It never upgrades any row to `[Real-host — human-attended]`.
- Every human-attended row in `12-HUMAN-ATTENDED-CHECKLIST.md` remains
  `[pending (manual/human-attended)]`; overall gate remains `partial`/`human_needed`.

## Privacy and cleanup

- Neutral paths/IDs only (`/work/...`, `neighbor-work/...`, synthetic scratch
  sessions); no personal paths, tailnet hostnames, real session IDs, credentials
  or unredacted `password=` values in this record or the temp result files
  (privacy scan exit 1 expected / no matches; result JSON `privacy_clean=true`).
- Original value backed up before seeding (`T/p12-verify/p12-original-value.bin`
  not needed — pre-seed absent; baseline bytes in `p12-baseline-value.bin`).
- Sandbox deleted (`sandbox_removed=true`; 0 `p12-realhost-*` directories
  remain); only sandbox PIDs stopped; temp harness/result files live only under
  the approved `T/p12-verify` and are cleaned in 12-07.
- No repository source edits, no `git add`/`git commit` (`commits: 0`), staged
  diff empty, HEAD unchanged at `1d67a967cb51bc663fc967067221d5e117628f5b`.

## Edge probe flagged assumptions (spec-less fallback)

Ten unresolved edge-probe items surfaced here (none upgraded): ACC-01 boundary,
adjacency, empty, ordering, precision, concurrency (6); ACC-05 boundary,
precision, idempotency, concurrency (4). Cumulative phase total remains
11 (12-02) + 2 (12-03) + 3 (12-04) + 10 (here) + 5 (12-07) = 31, zero drops.
