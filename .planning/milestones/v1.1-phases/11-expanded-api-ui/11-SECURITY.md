---
phase: "11"
slug: "expanded-api-ui"
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: "2027-01-02"
---

# Phase 11 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Raw persisted JSON / boot packet to feature document and protection set | Untrusted stored values are decoded once at `install`/`hydrate_scope`; `raw_protected_keys` validates entries through `WorkspaceEntry::from_json` before normalization | Persisted workspace-registry JSON |
| Feature host trait to per-scope storage | Only `clean_orphan_expanded` writes, to the captured active scope key, once, only when `removed > 0 && persists()` | Per-scope storage JSON |
| Dialog state to lifecycle and scope switches | `MaintainExpanded` stores `scope` + `generation`; `is_current` + `Phase::Ready` rechecks gate open/confirm; `cancel_dialog`/`clear_disabled_state`/`close_stale_dialog` close stale dialogs | In-process dialog/scope generation state |
| Sidebar render to footer activation | The footer entry renders read-only; activation is guarded in the view `on_press` closure and again in `open_maintenance_dialog`/`confirm_maintenance`/`clean_orphan_expanded` | In-process UI events |
| Dialog overlay to scope/mode lifecycle | `MaintainExpanded` carries scope/generation; `cancel_dialog` validates `is_current`; `close_stale_dialog`/`clear_disabled_state` close via `close_dialog_without_focus`; overlay is gated by `registry_mode(s)` | In-process dialog state |
| Product copy to i18n catalogs | All copy comes from `rune.registry.maintenance.*` en/zh keys checked by compile-time `t!`/`plural!` and `tables-check`; no hardcoded sentences | Locale catalogs |
| Maintenance UI to official chrome and guardrails | Only feature-owned `registry-list-content`/dialog changes; `dialog-size`, `cursor-allow`, `text-clip`, `tables-check` guardrails cover new literals/keys | Source layout |
| Append-only Story registry (VARIANTS/KEYS) and existing variants 0..10 | New variant appends at index 11 with trigger `'j'`; existing entries and outputs stay byte-identical or show only the expected footer delta | Story fixture data / memory only |
| Story fixture vs real storage/network | Fixture document is in-memory (`persists() == false`); real maintenance APIs run with `Tx::default()` on the in-memory fixture only; no real storage writes or network | Fixture memory only |
| Story preview vs official navigation | Preview renders `crate::registry::view` and `maintenance_card`; scripts drive keys `j`/`r`/`t`/`b`/`g`/`x`/`e` only and never click quick-new or session rows | Story fixture data / memory only |
| v11/main Story budgets vs shared phase 7-11 files | Variant 11 helpers stay in `v11.rs`; `v11.rs <= 520`, main Story `<= 720`; no `cargo fmt`/`rustfmt` | Source layout |
| Observation scripts to repository state | Scripts are read-only Node under `T/p11-verify`; zero repository edits and zero baseline recapture; all assertions read `--tree` output and files | Read-only filesystem |
| Model/Story evidence to verification classes | All output is labeled `[Model/Story — persists()==false]`; real-host/focus/human-attended claims stay out of plan evidence | Evidence reports |
| Isolated real-host sandbox to user environment | Sandbox uses fresh temp roots/env vars/loopback proxy/scratch DBs under `T/p11-gate-run-*`; only sandbox-spawned PIDs are stopped; user profile/DB/servers are never touched | Scratch DB / synthetic sessions |
| Read-only audits to repository state | All audits are read-only (Node reading files/git); zero repository edits; temp scripts removed after evidence capture | Read-only filesystem / git metadata |
| Sanitized result JSON to personal-data hygiene | Result JSON/SUMMARY contain no personal paths, tokens, real session ids or hostnames; temp artifacts deleted before final gate | Sanitized JSON |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-11-01 | Spoofing | Stale scope/generation dialog or cleanup after server switch or mode off | high | mitigate | `open_maintenance_dialog`/`confirm_maintenance`/`clean_orphan_expanded` all call `is_current` (`maintenance.rs:72,126,156`); `MaintainExpanded` stores `scope` + `generation`; `close_stale_dialog`/`clear_disabled_state` (`lib.rs:266,278`) close via `close_dialog_without_focus`; no old-scope focus restore | closed |
| T-11-02 | Tampering | Cross-scope cleanup or double storage write | high | mitigate | `scope` captured for whole call; read-only count before any `registry_mut()` (`maintenance.rs:77-90`); single `registry_mut()` block; one `storage_write_json` outside borrow only when `removed > 0 && persists` (`maintenance.rs:105-114`); `state.scopes` never iterated | closed |
| T-11-03 | Tampering | Accidental deletion of live/removed/cross-platform record keys or entry fields | high | mitigate | Definition A protection = `raw_protected_keys` union live `entries` keys (`maintenance.rs:19-32`); pure `is_orphan_key` (`model.rs:416`); `expanded.retain` only (`model.rs:403`); `entries`/`scroll_top`/`version` untouched; Story variant 11 byte-equivalence evidence in 11-01/11-05 SUMMARY | closed |
| T-11-04 | Tampering | Precondition bypass via direct API call at 0 orphans, non-Ready, or mode off | high | mitigate | Read-only `Phase::Ready` check else 0 (`maintenance.rs:35-58,82-90`); count 0 returns before `registry_mut()` (`maintenance.rs:88-90`); `Ready` rechecked inside the single `registry_mut()` (`maintenance.rs:96`); `maintenance.rs` never calls `apply_change`/`commit_candidate` | closed |
| T-11-05 | Information Disclosure / Integrity | `raw_protected` leaking into persisted document or equality | medium | mitigate | `raw_protected` lives only on `ScopeState` (`state.rs:59` `BTreeSet<String>`), never on `WorkspaceRegistry`/`PartialEq`/`to_json`; `#![forbid(unsafe_code)]` kept (`lib.rs:8`); no path/URL logging in `maintenance.rs` | closed |
| T-11-06 | Tampering | New untracked `maintenance.rs` bypassing git-ls-files guardrails or becoming a multi-word module family | medium | mitigate | Single-word `maintenance.rs` (182 lines `<= 800`), no `maintenance_*` siblings; grep confirms no tests/wildcard/`allow(dead_code)`/`std::time`; 11-06 SUMMARY records manual untracked check and `git diff --cached --name-only` empty | closed |
| T-11-07 | Tampering | Footer entry unreachable at 0 visible rows or rendered when mode is off | high | mitigate | `maintenance_row::<H>` appended after `if visible.is_empty()` block inside `registry-list-content` (`view.rs:161`); `maintenance_view` returns empty when `!registry_enabled()` (`dialog.rs:264-266`) | closed |
| T-11-08 | Tampering | Disabled-looking footer activation bypass via assistive/keyboard/programmatic press | high | mitigate | Dual guard: view `on_press` rechecks `disabled`/`maintenance_ready`/count > 0 before `open_maintenance_dialog` (`view.rs:670-684`); `open_maintenance_dialog` and `clean_orphan_expanded` repeat `is_current` + `Phase::Ready` + count gates (`maintenance.rs:72,126-134`); `aria_disabled(true)` keeps focusability (`view.rs:704`) | closed |
| T-11-09 | Spoofing | Maintenance mistaken for destructive removal (wrong role/color/focus) | medium | mitigate | `role("dialog")` not alertdialog (`dialog.rs:211`); `ButtonVariant::Contrast` confirm with no Danger/danger_surface (`dialog.rs:198`); copy states rows/folders/sessions/titles/order/remove history are not deleted (`en.json:922`); Cancel `.autofocus()` (`dialog.rs:197`) | closed |
| T-11-10 | Tampering | Dialog dismissal or confirm writing/focusing after scope switch or on 0 orphans | high | mitigate | Cancel/Escape/outside route through `cancel_dialog` (`actions.rs:522`); Confirm calls `close_dialog_without_focus` then `clean_orphan_expanded` (`maintenance.rs:160-161`); focus target picks surviving visible header or `registry-add-folder-empty` (`maintenance.rs:163-180`) | closed |
| T-11-11 | Repudiation | Missing/mismatched i18n keys or hardcoded strings bypassing catalog checks | medium | mitigate | Exact 10 en (`en.json:918-927`) + 8 zh (`zh.json:642-649`) keys at the locked insertion point; `plural!`/`t!` compile-time keys (`dialog.rs:189-198`); `tables-check` guardrail wired in `scripts/guardrails.sh` | closed |
| T-11-12 | Tampering | New dialog sizing/cursor literals bypassing `dialog-size`/`cursor-allow`/`text-clip` guardrails | medium | mitigate | `DialogSize::Normal` + `Fit::Content` (`dialog.rs:172-173,274-275`); only `not_allowed` for disabled cursor (`dialog.rs:199-214`); no `.cursor`/`.link`/`.selectable`/`.mono()`/`.clip_soft(0.0)` on text; guardrails scripts present in `scripts/guardrails.sh` | closed |
| T-11-13 | Tampering | Append-only Story order / variants 0..10 regression | high | mitigate | 11-02 captured baseline; 11-05 SUMMARY records variants 0..6 exact 7/7 and 7..10 footer-subtree delta 4/4 (3 added elements, 0 removed) against `v<N>.nonside.json` | closed |
| T-11-14 | Tampering | Line-budget overflow or cargo fmt/rustfmt churn | high | mitigate | Current raw lines: `v11.rs` 472 <= 520, main Story 705 <= 720; 11-02 SUMMARY records whitespace-only compaction with token-stream equality; no `cargo fmt`/`rustfmt` run | closed |
| T-11-15 | Spoofing | Story evidence over-claimed as real-host/persistence/focus/human | medium | mitigate | `v11.rs` labels `persists() == false`, `model/Story evidence only`, `not real-host persistence or human-attendance evidence` (`v11.rs:34,39,353,361,459`); 11-06 SUMMARY keeps human rows literally `pending (manual/human-attended)` | closed |
| T-11-16 | Tampering | Cross-platform fixture key miscomputed -> wrong orphan count or false protection proof | high | mitigate | Every `expanded` key computed via `directory_key(raw, platform)` (`v11.rs:102-103,161-162,371-381`); grep confirms no literal `D:/work/win-entry` in `v11.rs`; 11-04/11-05 SUMMARY record expected count 3/retained 4 | closed |
| T-11-17 | Repudiation | Non-deterministic trace or stale `thread_local!` not reset | medium | mitigate | Stack-local pure traces with fixed literals; `reset11` clears `MAINT_DEMO_STEP`/`MAINT_LAST_NOTE` and is called from `reset(s)` (`v11.rs:28,363,384`); 11-05 SUMMARY records two-run equality hash and `'r'` reset check | closed |
| T-11-18 | Spoofing | Over-claimed evidence (Story/Model/Story as real-host, human rows passed, observed checks without observation) | high | mitigate | 11-06 SUMMARY separates evidence classes; `persists() == false`/model-only labels verbatim; human rows literally `pending (manual/human-attended)`; 11-06 SUMMARY records `failed_observed_checks=[]`, `not_observed=[]` | closed |
| T-11-19 | Tampering | Audit/gate weakening or skipped checks to force green | high | mitigate | 11-06 SUMMARY records gate asserting concrete symbols/strings/counts and protected SHA-256 hashes; throwing failure paths; guardrails `14/14 passed`; temp audit scripts not edited after pass and removed | closed |
| T-11-20 | Information Disclosure | Personal paths/tokens/real session ids in real-host result or SUMMARY | medium | mitigate | 11-06 SUMMARY records neutral ids/dirs (`ses_p11_rh_*`, `wm-*`), computed `result_privacy_verified=true` from serialization privacy scan, verbatim `p11-real-host-privacy-scan: OK` via `--scan-only` before cleanup; sandbox temp deleted | closed |
| T-11-21 | Denial of Service | Leftover sandbox processes, queued server PIDs or temp dirs | medium | mitigate | 11-06 SUMMARY records clean quit via inspect, verified PID stop, `sandbox_removed=true`, `T/p11-*` count 0, no sandbox processes | closed |
| T-11-22 | Tampering | Accidental repository edits/commits during verification | medium | mitigate | 11-06 SUMMARY records exact 17-file tracked diff, untracked `.rs` exactly `add_open.rs` + `maintenance.rs`, protected hashes unchanged, staged empty, HEAD unchanged, `commits: 0`; current `git diff --cached --name-only` count 0 | closed |
| T-11-23 | Tampering | Deleting `version` state/helpers without proving zero callers or changing persisted version output | high | mitigate | 11-02 SUMMARY records scoped `rg` evidence before deletion; `model.rs:167` keeps `"version": DOCUMENT_VERSION`; `entry_for_key` retained (`model.rs:207`); grep confirms zero `with_scroll_top`/`is_visible_row` (`model.rs`/`project.rs`) | closed |
| T-11-24 | Tampering | Whitespace compaction altering tokens, literals, or existing variant output | high | mitigate | 11-02 SUMMARY records read-only Node tokenizer hash equal to pre-compaction `v11_token_sha256` and variants 0..10 non-side arrays equal baseline 11/11; no `cargo fmt`/`rustfmt` | closed |
| T-11-25 | Tampering | Cleanup/compaction edits leaking outside the declared files or adding tests/dependencies | medium | mitigate | 11-02 SUMMARY records `files_modified` exactly `model.rs`, `project.rs`, `v11.rs`; feature/desktop `cargo check` + clippy `-D warnings` passed; no Cargo/App field changes | closed |
| T-11-26 | Tampering | Observation compares wrong payloads (variant 7 t=0 vs settled run, wrong baseline filename/shape, footer deep element count) | high | mitigate | 11-05 SUMMARY records variant 7 `'z'` compares scripted `'z'` vs scripted no-op `mark` event at equal script time; default variant 7 compared to `v7.nonside.json` separately; footer delta asserts 1 keyed row + 2 descendants (3 added, 0 removed) | closed |
| T-11-27 | Repudiation | Non-deterministic tree/readout or stale `thread_local!` producing false pass | medium | mitigate | 11-05 SUMMARY records two-run trace/non-side SHA-256 equality, `'r'` reset, second-run `removed=0`/`byte_identical=true`, permanent `reset11` cleanup, scratch `T/p11-story-run-*` removed | closed |
| T-11-28 | Tampering | Observation writes repository files or recaptures baselines to force green | high | mitigate | 11-05 SUMMARY records read-only `files_modified: []` scripts, baseline captured in 11-02 and never recaptured, `node --check` and clean `git diff` checks for final files; 11-06 SUMMARY confirms unchanged repo state | closed |
| T-11-SC | Tampering | Package installations / dependency manifest edits | high | mitigate | Zero new dependencies, zero `Cargo.toml`/`Cargo.lock` edits (`git diff` over `packages/desktop` manifests empty at audit time), zero installs | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*
*Note: `T-11-SC` appears identically in all six PLAN.md threat registers and is recorded once above.*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2027-01-02 | 29 | 29 | 0 | gsd-secure-phase orchestrator (ASVS L1) |

Verification method: State B from artifacts. All six PLAN.md files contained parseable `<threat_model>` blocks (`register_authored_at_plan_time: true`); SUMMARY.md files contained no `## Threat Flags` entries. With `asvs_level: 1`, `block_on: high`, and `threats_open: 0` after L1 source/artifact verification, the workflow short-circuit applied and no auditor subagent was spawned. Temporary audit/gate scripts from Plans 04-06 were removed as required by cleanup; their recorded results in `11-05-SUMMARY.md` / `11-06-SUMMARY.md` were cross-checked against the current tree.

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2027-01-02
