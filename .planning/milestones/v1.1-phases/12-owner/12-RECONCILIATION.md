---
phase: 12-owner
artifact: reconciliation
created: "2027-01-02"
status: partial
---

# Phase 12: Single-Owner Bookkeeping Reconciliation (ACC-06, 2027-01-02)

Dated reconciliation record for the ACC-06 single-owner bookkeeping pass over archived v1.0
records. Edits are targeted, serial, and backup-first; historical claims, SHAs, timestamps,
and observation prose are not rewritten; `04-VERIFICATION.md` (`covered_files` /
`covered_digest`) and archived `v1.0-MILESTONE-AUDIT.md` / `v1.0-REQUIREMENTS.md` are not
edited. No production source was modified; no `git add`/`git commit` was run (`commits: 0`).

## 03-IN-01 erratum (2027-01-02)

Erratum for `03-REVIEW-DISPOSITION.md` finding `03-IN-01` ("SUMMARY evidence command/line
references drift", `03-REVIEW.md:49-53`):

- The archived `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md`
  (line 246) recorded `git diff --name-only bbb22becbb..HEAD` as listing exactly the 7 planned
  source files. That command omitted the scope pathspec and therefore also listed planning
  documents.
- Correct command: `git diff --name-only bbb22becbb..HEAD -- packages/desktop`
  (verified exit 0, 24 files at this reconciliation date; the historical 7-file claim is a
  point-in-time record, not re-asserted for today's HEAD).
- Archived path: `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md`
  exists at the milestones path; the older `.planning/phases/03-...` prefix is stale.
- Archived SUMMARY historical prose is **not rewritten**. Line-number references drift as
  source evolves; current source verification is authoritative (current line-number references
  drift, and the live `file:line` checks recorded below govern closure).
  Current line-number references drift; line-number references drift with source edits and
  current verification is authoritative.
- `03-REVIEW-DISPOSITION.md` `IN-01` is dispositioned `fixed` and its Source points to this
  dated erratum.

## Pre-edit backup

- Backup path: `T/planning-backup/` where `T=/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode`
  (outside the repository; created before any target edit; cleaned after verification).
- Pre-edit SHA-256 manifest: `T/planning-backup/SHA256SUMS` (8 target files, paths relative to
  repo root), manifest SHA-256 digest:
  `983c0f7eb46ea07502c7860b7bc0c783eb1aec85a2163943cec6e85ce0073dda`.
- Guard (do-not-edit) SHA-256 manifest: `T/planning-backup/GUARD_SHA256SUMS` (9 guard files),
  manifest SHA-256 digest:
  `a9728f9de8b1687edd2a9f3d61c4bce7041f537050e2f2a490209b0b334bcc4f`.
- All edits use targeted `edit` operations executed serially by one owner; `git checkout` /
  `git reset` were never used.

Per-file pre-edit SHA-256 (from `T/planning-backup/SHA256SUMS`):

| Target file | Pre-edit SHA-256 |
|---|---|
| `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md` | `b03df40b8fa9b40a192f8e0504c20f6b4c52d93bff0512d974de76e2826c459d` |
| `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-UAT.md` | `ffdc5dededb8c92121633c960cf37bb2f06e019b6fed922720051cf5116f1149` |
| `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md` | `f213c59efac1ecd0d4c98fae1aa66b841617bdebf4cd96d900e69a6db12429d7` |
| `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md` | `52771dafc9f59b2a8ac9e7072e18539f143f3c9947464bf9c231567e9aa60ba5` |
| `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-HIST-REGRESSION.md` | `fe3abfd01f0afae3241ecf833ca9b5933443d0c313689b7ce57b8a71c215073f` |
| `.planning/debug/session-list-event-flush-idle.md` | `d1a5d375422a1ffeb4d43e51171305f53b496dfa0b8c142c9a4a3fce3e4bbabf` |
| `.planning/debug/session-row-focus-fallback-target.md` | `f613d57c2ce00b5e0593b6909b719c90dd57e6c4ae5bd37bc90a8628bda26439` |
| `.planning/phases/12-owner/12-ACCEPTANCE-MATRIX.md` | `1b535e72c07980c9fff2a4f1a59e71225f510b36ae6887b6f11164159c783be8` |

Guard (do-not-edit) files hashed in `GUARD_SHA256SUMS` (verified unchanged at final hygiene):
`04-VERIFICATION.md`, `03-01-SUMMARY.md`, `v1.0-MILESTONE-AUDIT.md`,
`v1.0-REQUIREMENTS.md`, `docs/changes/20261225-workspace-registry-v2-remake/{requirement-v2.md,requirement.md,sidebar-project-rename.png,sidebar-settings-place.png,undo-and-copy.png}`.

## Code and closure verification

Read-only verification executed before any bookkeeping edit; exact transcript in
`T/p12-verify/closure-verify.txt`.

- **04-IN-01 (fixed):**
  - Zero callers: `rg -n "with_scroll_top|is_visible_row|fn version\(|\.version\(\)" packages/desktop/features/workspace-registry/src packages/desktop/apps/desktop/src/workspace/registry.rs packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`
    → exit 1 (no matches). Phase 6 `06-01` removed the `attempt` binding and
    `Requested.attempt`/`next_attempt`; Phase 11 cleanup removed `with_scroll_top`, the
    `version` getter/private field, and the duplicate `project::is_visible_row` after
    scoped zero-caller `rg`.
  - JSON version retained: `rg -n '"version": DOCUMENT_VERSION' packages/desktop/features/workspace-registry/src/model.rs`
    → `model.rs:188: "version": DOCUMENT_VERSION,` (exit 0).
  - Zero `#[allow(dead_code)]` in feature src: `rg -n "allow\(dead_code\)" packages/desktop/features/workspace-registry/src`
    → exit 1.
  - Feature clippy `-D warnings`: relied on the Phase 12 12-05 final run
    (`T/p12-verify/final-gates.txt`: feature check/clippy finished with no diagnostics, exit
    0) and confirmed no source change since the frozen final-source manifest: 29/29 files
    `shasum -a 256 -c T/p12-verify/final-source.sha256` OK from `packages/desktop`.
- **03-IN-01 (fixed via dated erratum above):**
  - Commit exists: `git cat-file -e bbb22becbb^{commit}` → OK.
  - Correct command: `git diff --name-only bbb22becbb..HEAD -- packages/desktop` → exit 0,
    24 files listed.
  - Archived path exists: `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md`
    (32366 bytes).
  - Historical `03-01-SUMMARY.md:246` still reads `git diff --name-only bbb22becbb..HEAD`
    (without `-- packages/desktop`); recorded read-only, not edited.
  - `03-REVIEW.md:49-53` drift description read for context (command scope + drifting
    `view.rs` line references).
- **04-02 closure predicate (G-04-4):**
  - `04-02-PLAN.md:17` has `gap_ids: [G-04-4]`.
  - `04-02-SUMMARY.md` exists and contains real-host evidence Cases A–F
    (`04-02-SUMMARY.md:140-153`, e.g. Case A at 368.2 ms, Case B at 378.1 ms, owner collapse,
    dialog/menu guard, user-intent non-steal, regression smoke) under the explicit
    `synthetic-attendance` caveat (agent-driven; not human-attended).
  - `04-VERIFICATION.md:33-34,49` references `G-04-4` closure after 04-02.
  - `04-UAT.md` gap `G-04-4` is therefore closed with `resolved_by: 04-02-PLAN.md`.
- **Pre-edit disposition counts confirmed:** 04 → `open: 1, fixed: 8, skipped: 1, deferred: 0, total: 10`;
  03 → `open: 1, fixed: 6, skipped: 0, deferred: 0` (YAML `total: 7`).

## Single-owner edit order

Serial, single-owner order (no parallel `.md` writers):

1. Pre-edit backup (`T/planning-backup/` + `SHA256SUMS` + `GUARD_SHA256SUMS`) and closure/code
   verification (this document).
2. `04-REVIEW-DISPOSITION.md` (IN-01 fixed, counts open 0 / fixed 9).
3. `03-REVIEW-DISPOSITION.md` (IN-01 fixed, counts open 0 / fixed 7) + dated `03-IN-01` erratum
   in this document.
4. `04-UAT.md` (status `partial`, G-04-4 `resolved`, dated reconciliation section).
5. `05-REAL-HOST-GATE.md`, `05-HIST-REGRESSION.md` (only if live observed), debug docs.
6. `12-ACCEPTANCE-MATRIX.md` ACC-06 row.
7. PITFALLS §1.3 Node consistency checker over both disposition files; final read-only hygiene;
   temp cleanup.

## Hist live append

hist_live_appended=false

(`T/p12-verify/hist-live-observed.flag` was absent; `05-HIST-REGRESSION.md` was not appended
and its historical `Pending (live)` / `Pending (real host)` rows remain unchanged; no
fabrication.)

## Final checker and hygiene

### PITFALLS §1.3 Node consistency checker

Extracted verbatim from `.planning/research/PITFALLS.md:1516-1572` to
`T/p12-verify/disposition_check.cjs`; `node --check` exit 0; run from repo root:

```text
OK .planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md: rows=10, open=0
OK .planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md: rows=7, open=0
```

exit 0.

### Edits applied (before -> after)

- `04-REVIEW-DISPOSITION.md`: IN-01 YAML + table row `open` -> `fixed`; counts
  `open: 1, fixed: 8, skipped: 1, deferred: 0, total: 10` ->
  `open: 0, fixed: 9, skipped: 1, deferred: 0, total: 10`; WR-01 stays `skipped` with
  `261229-w80`; Source cites Phase 6 `06-01` + Phase 11 cleanup + `12-RECONCILIATION.md`.
- `03-REVIEW-DISPOSITION.md`: IN-01 row `open` -> `fixed` (Source -> dated `03-IN-01` erratum);
  counts `open: 1, fixed: 6, skipped: 0, deferred: 0` -> `open: 0, fixed: 7, skipped: 0,
  deferred: 0, total: 7`; `updated: 2027-01-02`; table-only layout and WR-*/IN-02/IN-03
  unchanged.
- `04-UAT.md`: frontmatter `status: diagnosed` -> `status: partial`, `updated` ->
  `2027-01-02T00:00:00.000Z`; `G-04-4` `status: failed` -> `status: resolved`, added
  `resolved_by: 04-02-PLAN.md`, `resolved_at: 2027-01-02`, `closure_evidence` citing
  `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A-F with synthetic-attendance caveat;
  appended `## Reconciliation (2027-01-02)` superseding the stale line-111 pointer while
  preserving all historical text; `04-VERIFICATION.md` untouched.
- `05-REAL-HOST-GATE.md`: line 21 archived link corrected to
  `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md`;
  A-1 row status/observation `superseded — removed by quick task 261229-w80`; historical line
  40, human pending rows, `BootedDirty` blocked/pending, `status: partial`/`human_needed`
  preserved.
- `05-HIST-REGRESSION.md`: unchanged (`hist_live_appended=false`); historical line 20
  `None was observed in Phase 5` and `Pending (live)`/`Pending (real host)` rows preserved.
- `.planning/debug/session-list-event-flush-idle.md`: frontmatter
  `resolution_status: disproven_artifact` + dated note (2027-01-02); `next_action` and
  `## Resolution` `verification` point to follow-up G-04-3 occlusion-artifact conclusion and
  04-UAT Test 3 pass removed from Gaps; `status: diagnosed` and historical trace preserved.
- `.planning/debug/session-row-focus-fallback-target.md`: appended
  `## Closure pointer (2027-01-02)` to G-04-4 closure (`04-02-PLAN.md`/`04-02-SUMMARY.md`
  Cases A-F/`04-VERIFICATION.md`) and `12-RECONCILIATION.md`, synthetic-attendance caveat,
  human rows pending; historical diagnosis/frontmatter preserved.
- `.planning/phases/12-owner/12-ACCEPTANCE-MATRIX.md`: only the ACC-06 row updated
  (`pending — 12-07 reconciliation` marker removed; cites `12-RECONCILIATION.md`, single-owner
  bookkeeping reconciliation, §1.3 checker OK; other 60 rows untouched; human rows pending).
- New: `.planning/phases/12-owner/12-RECONCILIATION.md` (this record).

### Final read-only hygiene

- Protected paths `git diff --exit-code` (requirement docs/images, feature/Cargo manifests,
  `packages/core|server|protocol|schema`, mentions/history, session-view timeline, session
  timeline, `react.rs`, `04-VERIFICATION.md`, `03-01-SUMMARY.md`, `v1.0-MILESTONE-AUDIT.md`,
  `v1.0-REQUIREMENTS.md`): exit 0 (clean).
- `rg -n "V11_TEMP_DIAGNOSTIC_HOOK" packages/desktop`: exit 1 (no matches).
- Test-attribute grep over feature/adapter/Story: exit 1 (no matches).
- `git diff --cached --name-only`: empty (0 staged files; no `git add`/`git commit` run,
  `commits: 0`).
- HEAD: `1d67a967cb51bc663fc967067221d5e117628f5b` (unchanged).
- Untracked `.rs` under `packages/desktop`: exactly
  `packages/desktop/features/workspace-registry/src/add_open.rs` and
  `packages/desktop/features/workspace-registry/src/maintenance.rs`.
- Privacy grep (`/Users/<name>`, `*.ts.net`, `password=<value>`) over this record,
  `12-ACCEPTANCE-MATRIX.md`, and edited non-debug docs: exit 1 (no matches).
- Guard manifest verification: 9/9 OK (guard files byte-unchanged).
- Working tree contains only expected uncommitted artifacts (pre-existing 261230-jnp planning
  items, Phase 6-12 changes, Phase 10-12 planning docs); no temp scripts/screenshots/dumps in
  the repo.
- Temp cleanup: removed `T/p12-verify`, `T/planning-backup` (no `T/p12-evl01-*`,
  `T/p12-evl03-*`, `T/p12-realhost-*` existed); 0 matching Phase 12 temp dirs remain;
  unrelated `T/p12-plan` left untouched. Backup manifest digests recorded above remain as
  historical record.
- No source edits, no `git checkout`/`git reset`/`git add`/`git commit`; all edits uncommitted
  (`commits: 0`).
