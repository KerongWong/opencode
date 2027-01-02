---
phase: "12"
slug: "owner"
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: "2027-01-02"
---

# Phase 12 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Raw persisted JSON / boot packet to feature document and mismatch count | Untrusted stored values are decoded once at `install`/`hydrate_scope`; `platform_mismatch_entries` filters structurally valid entries via `WorkspaceEntry::from_json` and platform `registrable` checks before counting | Persisted workspace-registry JSON |
| Feature host trait to per-scope storage | Four whole-document write points (lib promotion, `actions::commit_candidate`, `scroll::persist_user_offset`, `maintenance::clean_orphan_expanded`) call `storage_write_json` only when not blocked by mismatch and existing `persists()`/`Phase` gates | Per-scope storage JSON |
| BootedDirty promotion to storage | Always promotes to `Phase::Ready`; reads stored once; writes once only when stored is `None` or semantically different and mismatch is zero; concurrent `Early -> Ready` overwrite remains a documented residual boundary | Per-scope storage JSON |
| Feature memory state to persisted document/equality | `platform_mismatch_entries` stays on `ScopeState` only; never in `WorkspaceRegistry`/`PartialEq`/`to_json`/logs | In-process count only |
| Evidence claims to attendance boundary | Checklist records only `pending (manual/human-attended)` statuses; `App::attended()` and synthetic/Story/code-audit evidence are never recorded as human attendance | Planning evidence records |
| Document content to repository privacy rules | New planning docs contain only neutral paths/IDs and redacted credentials | Planning markdown / evidence records |
| Checklist completeness to ACC-02..ACC-05 scope | Human sub-rows and backlog mappings are fully enumerated without dropping areas | Planning markdown |
| Diagnostic build to final source | Temporary `V11_TEMP_DIAGNOSTIC_HOOK` edits lived only in `apps/desktop/src/workspace/registry.rs` during the attempt; final adapter matches the pre-plan SHA-256 and marker grep returns 0 | Source / build artifacts |
| Evidence claims to evidence classes | Diagnostic runs are `[Real-host — diagnostic-build synthetic-attendance]`; code-audit-only is `[Code audit]` + timing pending; Story is never BootedDirty evidence; SQL `updated_at` alone is never zero-write proof | Planning evidence records |
| Isolated sandbox to user environment | Fresh `RUNE_DIRS_ROOT`/scratch DB/ports/HOME under `T/p12-evl01-*`; normal quit path; only sandbox PIDs stopped; user profile/server untouched | Scratch DB / sandbox files |
| Diagnostic output to privacy | Neutral paths/IDs only; no personal paths, tokens, real session IDs or hostnames in result/doc | Planning / verification records |
| Toolchain preflight to browser claims | Only a fresh current wasm/Web bundle serves browser observations; missing `pwsh`/`wasm-bindgen 0.2.129`/`target/web` blocks rows; no installs; `-Check`/native/Story never substitute | Build/toolchain evidence |
| Isolated native probe to user environment/SQLite | Scratch `RUNE_DIRS_ROOT`, scratch DB and ports under `T/p12-evl03-*`; original storage value backed up before seed; only sandbox PIDs stopped; official normal quit required | Scratch DB / sandbox files |
| Evidence claims to classes/boundaries | Browser/probe observations are `[Real-host — synthetic-attendance]`; code facts are `[Code audit]`; human rows `[pending (manual/human-attended)]`; Web Windows-path/cross-OS gates boundary-protected/blocked/pending | Evidence records |
| Persisted foreign-platform data | `platform_mismatch_entries > 0` blocks all four whole-document writes; probe verifies value SHA-256 and `updated_at` unchanged and foreign record intact | SQLite storage rows |
| Frozen source to final clean binary | Final build happens after source freeze; source hash manifest guards against post-freeze edits; build-skew versus earlier probe binaries is recorded explicitly | Source manifest / binary SHA |
| Isolated sandbox to user environment (final acceptance) | Fresh `RUNE_DIRS_ROOT`, scratch DB/ports, isolated HOME/XDG/TMPDIR under `T/p12-realhost-*`; only sandbox PIDs stopped; normal quit required; user data never touched | Scratch DB / sandbox files |
| Evidence claims to acceptance classes | Agent-driven observations are `[Real-host — synthetic-attendance]`; unestablished rows `not_observed`/pending; human rows `pending (manual/human-attended)`; no human upgrade | Acceptance records |
| Persistence proof | Each zero-change row pairs offline read-only SQL `value` SHA-256 + `updated_at` with code write-gate evidence; ≥4s settle and normal quit before reading | SQLite storage rows |
| Prior/Phase 12 evidence to matrix rows | Every row cites an existing record and uses its actual evidence class/status; no upgrade or fabrication | Acceptance matrix |
| Human-attendance boundary (matrix) | Human rows stay `[pending (manual/human-attended)]`; `App::attended()` is not human attendance; no synthetic/Story/code-audit substitution | Acceptance matrix |
| New planning doc to repository privacy rules (matrix) | Neutral paths/IDs only; no personal paths, real session IDs, credentials, tailnet hostnames or password values | Planning markdown |
| Historical records to reconciliation edits | Edits are targeted and serial after backup; historical claims/SHAs/timestamps/prose and digest-hashed 04-VERIFICATION.md remain untouched; only stated fields/rows/sections change | Planning history / evidence records |
| Evidence claims to dispositions/UAT/gate | Closed rows cite verifiable code/verification evidence; human/blocked/unobserved items stay pending; A-1 superseded; no pass without observation | Reconciliation / UAT records |
| Backup/temp to repository hygiene | Pre-edit backup created under approved `T/planning-backup`; temp scripts/manifests and backups removed after checks; no temp artifacts in repo | Backup / temp artifacts |
| New edits to repository privacy | Neutral paths/IDs only; no personal paths, real session IDs, credentials, tailnet hostnames or unredacted password values | Reconciliation / edited docs |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-12-01 | Tampering | Cross-platform decode drop followed by whole-document `to_json()` overwrite truncates foreign-platform entries | high | mitigate | `model.rs:75` `platform_mismatch_entries` counts valid foreign-registrable entries; `state.rs:62/81` memory-only field; all four write points gate on mismatch: `lib.rs:135-148` (BootedDirty promotion), `actions.rs:248`, `scroll.rs:420`, `maintenance.rs:99`; rebuild at `lib.rs:90`, `lib.rs:165-184`, `lib.rs:218-232` | closed |
| T-12-02 | Tampering / Integrity | `BootedDirty -> Ready` promotion silently drops early edits or writes redundantly over equal stored values | high | mitigate | `lib.rs:120-151`: always `Phase::Ready(candidate.clone())` after `sync_scroll`; `mismatch == 0` gates a single `storage_read_json` + same-platform `from_json_for == candidate` semantic compare; at most one write only when stored `None`/different; no field merge | closed |
| T-12-03 | Tampering | Mismatch counting includes garbage entries or misses foreign-valid entries because it bypasses entry validation/platform predicates | medium | mitigate | `model.rs:75-91` reuses `WorkspaceEntry::from_json` + `registrable` across `Win32`/`Darwin`/`Linux`, excluding all-platform garbage; rebuilt from same raw `Value` + platform at install (`lib.rs:90`), ready (`lib.rs:165`), boot (`lib.rs:218`); `phase_tag == 2` keeps boot-scanned count | closed |
| T-12-04 | Information Disclosure | Mismatch bookkeeping leaks into persisted JSON, equality, or error/log strings | medium | mitigate | `platform_mismatch_entries` is a `usize` on `ScopeState` only (`state.rs:62`, initialized `:81`, assigned `lib.rs:90/184/232`); `WorkspaceRegistry`/`PartialEq`/`to_json` untouched; no logging/UI strings added | closed |
| T-12-05 | Tampering / Denial | Accidental edits to protected surfaces, line-cap overrun, test/wildcard/unsafe injection | medium | mitigate | 12-01 Summary records only six feature files edited, protected-surface SHA-256 baseline check, no new modules/tests/deps, <=800-line check, feature clippy `-D warnings` and desktop check; current diff confirms no test/`unsafe`/wildcard injection and protected diffs empty | closed |
| T-12-06 | Spoofing | Human-attendance over-claim from Story/code-audit/synthetic evidence or `App::attended()` confusion | high | mitigate | `12-HUMAN-ATTENDED-CHECKLIST.md` header states rows unobserved and `App::attended()` is storage-write permission only; 26 rows / 39 pending markers are literally `pending (manual/human-attended)`; future attendance requires `human-attended live` + date + clean binary SHA-256 + presets/flags + notes | closed |
| T-12-07 | Information Disclosure | Personal path, real session ID, credential or tailnet hostname in checklist | medium | mitigate | Checklist uses neutral `/work/...` and `ses_v11_*` style references only; privacy grep over Phase 12 records finds no personal paths/tailnet/password values; 12-02 Summary records Task 2 privacy check | closed |
| T-12-08 | Tampering | Missing ACC-02..ACC-05 human scope or backlog mappings | medium | mitigate | Checklist contains explicit ACC-02/03/04/05 row groups (26 rows) and mapping table for `999.1/999.3/999.5/999.6/999.8/999.11/999.12/999.13`; 12-02 Summary records static grep coverage check | closed |
| T-12-09 | Spoofing | Over-claiming BootedDirty timing or write-skip from Story/code audit/SQL `updated_at` only | high | mitigate | `12-EVL-BOOTEDDIRTY.md` separates `[Real-host — diagnostic-build synthetic-attendance]`, `[Code audit]` + timing pending, and `[Build/check]` labels; diagnostic hook observations require diagnostic build + counter; Story/SQL-only claims prohibited; 12-03 Summary records evidence separation | closed |
| T-12-10 | Tampering | Diagnostic hook or adapter source change left in repository / diagnostic binary reused for clean acceptance | high | mitigate | `12-EVL-BOOTEDDIRTY.md:11-14` records adapter baseline/restored SHA-256 `da2e52e5...` and separate clean binary SHA `a25fac7d...`; current `rg V11_TEMP_DIAGNOSTIC_HOOK packages/desktop` finds none; 12-03 Summary records clean rebuild | closed |
| T-12-11 | Information Disclosure | Diagnostic logs/result/doc contain personal paths, session IDs, tokens or hostnames | medium | mitigate | `12-EVL-BOOTEDDIRTY.md` uses neutral paths/IDs and marker-only diagnostic output; privacy grep clean; sandbox dirs removed (12-03 Summary) | closed |
| T-12-12 | Spoofing | Claiming Web/browser or HostPlatform acceptance without fresh bundle/real observation, or marking human rows passed | high | mitigate | `12-EVL-WEB-PHASE4.md` records exact `pwsh not found`/`wasm-bindgen not found`/`target/web` absent blockers and blocked/pending browser rows; Web gate `partial`/boundary; `12-EVL-HOSTPLATFORM.md` uses `[Code audit]` + isolated native probe only; human rows literal pending | closed |
| T-12-13 | Tampering | Unauthorized toolchain install/dependency edit or source edit during evaluation | high | mitigate | 12-04 Summary records no `cargo install`/`rustup` install, protected-surface 23/23 baseline OK, Cargo.lock hash check, `files_modified` docs only, no `git add`/`git commit`; current Cargo manifest/lock diff empty and staged diff empty | closed |
| T-12-14 | Information Disclosure | Personal paths, real session IDs, credentials or unredacted passwords in evaluation docs/commands | medium | mitigate | `12-EVL-WEB-PHASE4.md`/`12-EVL-HOSTPLATFORM.md` use neutral `/work/...`, `D:/work/...`, `ses_v11_*`, `password=<redacted>`; 12-04 Summary records privacy grep clean; temp outputs under approved `T` only | closed |
| T-12-15 | Tampering / Integrity | Probe overwrites seeded scratch data, force-kills app, or claims non-truncation from `updated_at` alone | medium | mitigate | `12-EVL-HOSTPLATFORM.md:139-141` records `observed=true`, value SHA-256 and `updated_at` unchanged, foreign record intact, official quit exit 0, ≥4s settle; original value bytes exported before seeding; 12-04 Summary records offline read-only SQL verification | closed |
| T-12-16 | Spoofing | Over-claiming real-host/synthetic results as human-attended or claiming unobserved picker/Web/waterline/HIST flows | high | mitigate | `12-REAL-HOST-ACCEPTANCE.md` labels observations `[Real-host — synthetic-attendance]` only, records `not_observed`/pending rows and literal pending human rows, binds to final clean binary SHA-256 `a25fac7d...`, records build-skew status; 12-05 Summary records evidence honesty | closed |
| T-12-17 | Tampering | Persistence false proof from force-kill, SQL `updated_at` alone, or overwriting pre-hydration seeds | high | mitigate | 12-05 Summary records official quit path exit 0, ≥5s settle, offline read-only SQL `value` SHA-256 + `updated_at` paired with code write-gate evidence, original value backup before seeding, scratch `boot` sync only | closed |
| T-12-18 | Information Disclosure | Personal paths, real session IDs, credentials or hostnames in acceptance records/temp outputs | medium | mitigate | `12-REAL-HOST-ACCEPTANCE.md` uses neutral `/work/...`, `D:/work/...`, `ses_v11_*`, `password=<redacted>`; 12-05 Summary records privacy grep exit 1; temp only under approved `T` | closed |
| T-12-19 | Denial / Tampering | Leftover sandbox processes/temp dirs or source edits during acceptance | medium | mitigate | 12-05 Summary records only sandbox PIDs stopped, sandbox removed (`sandbox_removed=true`), 29-file source manifest verified, tracked diff limited to planning docs, staged empty, `commits: 0`; current `T/p12-*` has only pre-existing `p12-plan` and staged diff is empty | closed |
| T-12-20 | Spoofing | Upgrading evidence classes or marking human rows passed / closing blocked rows | high | mitigate | `12-ACCEPTANCE-MATRIX.md` defines seven evidence classes with zero cross-class upgrades; every human row pending; statuses mirror source records; 12-06 Summary records read-only audit (`TASK2-VERIFY-OK`) verifying status fidelity and no pass for blocked/pending items | closed |
| T-12-21 | Tampering | Omitting requirement IDs or rewriting historical v1.0 matrix/claims | medium | mitigate | `12-ACCEPTANCE-MATRIX.md` contains 61 unique requirement IDs (current unique-ID count 61); 12-06 Summary records existing-source citations and v1.0 `05-ACCEPTANCE-MATRIX.md` diff empty | closed |
| T-12-22 | Information Disclosure | Personal paths, real session IDs, credentials or tailnet hostnames in matrix | medium | mitigate | Matrix uses neutral references only; 12-06 Summary records privacy regex check clean; no temp artifacts in repo | closed |
| T-12-23 | Tampering | Corrupting historical truth, SHAs, timestamps, or digest-hashed `04-VERIFICATION.md` while reconciling | high | mitigate | `12-RECONCILIATION.md` records pre-edit backup + SHA manifests, targeted edits, explicit do-not-edit guards, final protected `git diff --exit-code` guards (current protected diff exits 0; `04-VERIFICATION.md` and `03-01-SUMMARY.md` unchanged) | closed |
| T-12-24 | Spoofing | Marking unresolved/human/blocked items resolved/passed; fabricating checker OK | high | mitigate | `12-RECONCILIATION.md` records only observed/verified closures, human rows pending, A-1 `superseded`, gates partial/human_needed, Test 6/Web/BootedDirty aligned to EVL outcomes, exact §1.3 checker output (`rows=10, open=0`; `rows=7, open=0`); 12-07 Summary records exact OK lines | closed |
| T-12-25 | Information Disclosure | Personal paths, real session IDs, credentials or tailnet hostnames in reconciliation/edits | medium | mitigate | `12-RECONCILIATION.md:195` records privacy grep over reconciled outputs exit 1; all records use neutral references; historical debug prose left untouched; current Phase 12 records privacy grep clean | closed |
| T-12-26 | Denial / Integrity | Missing backup/checker, inconsistent YAML/table/count values, leftover temp dirs/scripts | medium | mitigate | `12-RECONCILIATION.md:139-140` records §1.3 checker OK for both dispositions; 12-07 Summary records backup manifest check, targeted count/table updates, cleanup and zero Phase 12 temp dirs (only pre-existing `T/p12-plan` remains) | closed |
| T-12-SC | Tampering | Package installations / dependency manifest edits | high | mitigate | Zero new dependencies, zero `Cargo.toml`/`Cargo.lock` edits (`git diff` over `packages/desktop` manifests empty at audit time), zero `cargo install`/`rustup` installs across all seven plans | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*
*Note: `T-12-SC` appears identically in all seven PLAN.md threat registers and is recorded once above.*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2027-01-02 | 27 | 27 | 0 | gsd-secure-phase orchestrator (ASVS L1) |

Verification method: State B from artifacts. All seven PLAN.md files contained parseable `<threat_model>` blocks (`register_authored_at_plan_time: true`); SUMMARY.md files contained no `## Threat Flags` entries (all explicitly "None"). With `asvs_level: 1`, `block_on: high`, and `threats_open: 0` after L1 source/artifact verification, the workflow short-circuit applied and no auditor subagent was spawned. Temporary audit/gate scripts from Plans 03-07 were removed as required by cleanup; their recorded results in `12-03-SUMMARY.md`..`12-07-SUMMARY.md` were cross-checked against the current tree.

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2027-01-02
