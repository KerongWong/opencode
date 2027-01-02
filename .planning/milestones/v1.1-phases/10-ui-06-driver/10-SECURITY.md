---
phase: "10"
slug: "ui-06-driver"
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: "2027-01-02"
---

# Phase 10 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Adapter server/HTTP layer to feature host trait | `Server`, `SessionInfo`, `WireError`, URLs and error strings stay inside `workspace/registry/probe.rs` + `registry.rs`; only owned fieldless feature DTOs cross the trait | Read-only session-list DTOs / no raw server/error types |
| User/draft state to intent baseline | Read-only route/tab/composer hash facts captured at `registered`; prompt/draft text never crosses into the feature, storage or Story | In-process hashes and bool only |
| Driver machine/effects to visible UI and storage | Pure transition performs no I/O; effects are executed by the caller after borrows drop; no Toast/Dialog/Persist/Scroll effect exists by type construction | In-process state machine directives |
| Driver-A async completion to active attempt | Attempt/scope/generation/dir_key stamped completions are discarded unless they match the current `Awaiting` attempt and active scope | In-process attempt metadata |
| User intent (route/tab/composer/draft) to driver cancellation | Read-only hashed `AddOpenIntent` captured at `registered` and compared before any readiness/open step; explicit intent changes only | In-process hashes and bool only |
| Draft tabs to official `open_draft_in` reuse | Edited current Draft must not be redirected; guard before dispatching `OpenDraft`; focus via official `focus_session_entry` only | Official navigation state |
| Lifecycle teardown/mode-off/scope-switch/reconnect/close to pending wake and machine state | Every teardown path sets `Idle`, clears fetch cache and cancels `ADD_OPEN_WAKE_KEY` on real `tx` or via pending-cancel flag; close hook is single-registration | In-process lifecycle state |
| Picker cancel token isolation to unrelated attempts | `(token, None)` early return; pending picker only defers via `pending_picks` under the same 10s deadline | Official picker callback token |
| Append-only Story registry (`VARIANTS`/`KEYS`) and existing variants 0..9 | New variant appends at index 10 with trigger `'i'`; existing entries/behavior must stay byte-identical and be proven against a pre-edit baseline | Story fixture data / memory only |
| Story fixture vs real storage/network/session cache | Fixture document is in-memory (`persists() == false`); no real storage writes, network, threads or official route opens; `seed_fixture10` runs only after install | Fixture memory only |
| Story preview vs real app navigation | Preview wraps `crate::registry::view`; scripts drive keys `i`/`r`/`e` only and never click quick-new or session rows | Story fixture data / memory only |
| v11/main Story budgets vs shared phase 7-11 files | Variant 10 helpers stay in `v11.rs` within `<=520`/main `<=720`; compaction is whitespace-only with proven token and non-side tree equivalence | Source layout |
| Isolated real-host sandbox to user environment | Sandbox uses fresh temp roots/env vars/loopback proxy/scratch DBs under `T/p10-gate-run-*`; only sandbox-spawned PIDs are stopped; user profile/DB/servers are never touched | Scratch DB / synthetic sessions |
| Evidence claims to verification classes | Model/Story, Build/check, Code audit, Real-host synthetic classes are recorded separately; contradictions or unestablished prerequisites are recorded honestly | Evidence reports |
| Read-only audits to repository state | All audits are read-only (Node/PowerShell reading files/git); zero repository edits in this plan; temp scripts removed after evidence capture | Read-only filesystem / git metadata |
| Sanitized result JSON to personal-data hygiene | Result JSON/SUMMARY contain no personal paths, tokens, real session ids or hostnames; temp artifacts deleted before final gate | Sanitized JSON |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-10-01 | Spoofing | Stale Driver-A completion / old attempt triggering a late open | high | mitigate | `add_open.rs` `transition_add_open` guards `event_attempt == attempt` for `SessionsReady`/`WatchTimedOut`/`OpenFailed`/`Opened`; `Registered` replaces any prior state with a new deadline; `apply_fetch_completions` matches `attempt`/`scope`/`generation`/`dir_key`; `next_event` checks scope/server/generation | closed |
| T-10-02 | Tampering | Prompt/draft text leaking into intent DTO, state, logs or Story | high | mitigate | `host.rs` `AddOpenIntent` fields are only `u8`/`u64` and `bool`; `registry.rs` `intent_hash` uses in-process `DefaultHasher`; no prompt/draft `String` in feature state or logs; Story uses fixed neutral fixture values | closed |
| T-10-03 | Information Disclosure | Adapter `Server`/`WireError`/URL/path strings crossing into feature DTOs or logs | medium | mitigate | `host.rs` fetch DTOs have no `Debug`/`Clone` and `FetchedRows::Failed` is fieldless; `Server`/`SessionInfo` confined to `probe.rs`; relative `/api/session?...` URL with `percent_encode` at `probe.rs:250,292`; no `Server::new`; no error/path printing in fetch path | closed |
| T-10-04 | Tampering | Timer or open-failure path writing storage or surfacing Toast/Dialog | high | mitigate | `AddOpenEffect` has exactly `WatchStart`/`WatchStop`/`OpenRecent`/`OpenDraft`; `add_open::poll` contains zero `registry_mut`/`storage_write_json`/`apply_change`; timeout/`OpenFailed` transition to `Failed` with `WatchStop` only | closed |
| T-10-05 | Denial of Service | Bounded Driver-A fetch exceeding 10s or flooding the probe pool | medium | mitigate | One `request_add_open_fetch` per valid `Registered` in `apply_picked_directory`; `Duration::from_secs(8)` at `probe.rs:251,293`; reuses existing K=4 probe pool epoch/cancel/close; `FetchedRows::Failed` stores nothing; resolved by the single 10s `ADD_OPEN_TIMEOUT_SECS` wake | closed |
| T-10-SC | Tampering | Package installations / dependency manifest edits | high | mitigate | Zero new dependencies, zero `Cargo.toml`/`Cargo.lock` edits (`git diff` over `packages/desktop` manifests empty), zero installs | closed |
| T-10-06 | Tampering | Auto-open hijacks an edited draft or steals focus from active typing | high | mitigate | `next_event` compares `host.add_open_intent() != intent` before readiness/open; `dispatch_open_draft` guards `route_tag == 3 && draft_has_content` before `open_draft_in`; dialog/menu/picker defer gate; `focus_composer` delegates to official `focus_session_entry` (`registry.rs:391`) | closed |
| T-10-07 | Spoofing | Late open effect after dispose/mode-off/scope switch/reconnect/window close | high | mitigate | Explicit reset wired in `clear_disabled_state` (`lib.rs`), scope-change block (`lib.rs`), `session_reconnected` (`sessions.rs:257`), and `probe::close_window` -> `dispose` (`probe.rs:552`); generation/attempt guards; `WatchStop`; `pending_add_open_wake_cancel` flushed on real `tx` in `add_open::poll` and `after_stream` | closed |
| T-10-08 | Tampering | Picker cancel `(token, None)` disposes an unrelated in-flight attempt | medium | mitigate | `actions.rs` picker closure returns early on `let Some(directory) = directory else { return; }`; `pending_picks` non-empty only defers; new valid `Registered` replaces attempt under a new deadline | closed |
| T-10-09 | Information Disclosure | Prompt/draft text captured or compared in intent baseline | high | mitigate | `AddOpenIntent` contains only `route_tag: u8`, `route_id`/`tab_uid`/`composer_text`/`draft_dir: u64` and `draft_has_content: bool`; no `String` prompt/draft text; no logging, persistence or Story text copy | closed |
| T-10-10 | Repudiation | Duplicate close hooks or missed cleanup leaving wake/state behind | low | mitigate | Single `builder.add_close("workspace_registry.close", probe::close_window)` registration at `registry.rs:620`; `probe::close_window` calls `dispose`; four lifecycle disposal sites present (`clear_disabled_state`, scope-change, `session_reconnected`, `close_window`) | closed |
| T-10-11 | Tampering | Append-only Story order / variants 0..9 regression | high | mitigate | `VARIANTS` appends `("Add auto-open", 10)` and `KEYS` adds `'i'`/`'r'`; pre-edit baseline captured before edits; 10-03/10-04 SUMMARY record variants 0..9 non-side equal 10/10 and `p10-story-audit: OK mainLines=702 v11Lines=450` | closed |
| T-10-12 | Denial of Service | `v11.rs`/main Story line-budget overflow or cargo fmt churn | high | mitigate | Current raw lines: main Story 702 <= 720, `v11.rs` 450 <= 520 (hard 800); 10-03 SUMMARY records whitespace-only compaction with byte-identical 10811-token stream and 10/10 non-side equality; no `cargo fmt`/`rustfmt` run | closed |
| T-10-13 | Spoofing | Story evidence over-claiming focus/real-host behavior (`StageHeld`) | medium | mitigate | `v11.rs` panel 10 labels `persists() == false`, `StageHeld`, `prompt focus is NOT proven here`, `not real-host persistence or human-attendance evidence`; grep confirms zero `assert!`/`panic!`/`unwrap`/`expect` in both Story files | closed |
| T-10-14 | Repudiation | Non-deterministic trace or stale `thread_local!` not reset | medium | mitigate | Variant 10 traces use stack-local `AddOpenState` values and fixed literals; `reset10` clears `ADD_OPEN_DEMO_STEP`/`ADD_OPEN_LAST_NOTE` from `reset(s)`; 10-04 SUMMARY records two-run equal hashes (`runs_equal=true`) and `'r'` reset | closed |
| T-10-15 | Tampering | Story fixture writing real storage or leaving the Story via official open | medium | mitigate | In-memory fixture (`persists() == false`); `seed_fixture10` calls only `prepare(s, 0.0)` + `reset10`; panel reads slot document; Story scripts drive keys `i`/`r`/`e` only and never click quick-new/session rows or call open/register | closed |
| T-10-16 | Spoofing | Over-claimed evidence (Story/StageHeld as prompt focus, Model/Story as real-host, human rows passed, timeout claimed without observation) | high | mitigate | 10-04 SUMMARY records separated `[Build/check]`, `[Code audit]`, `[Model/Story — persists()==false]`, `[Real-host — synthetic-attendance]` sections; verbatim caveats; `prerequisite_established:false`, `observed_checks_pass:false`, `observed:{}`, `not_observed:[add_open_real_host_not_observed: ...]`; human rows literally `pending (manual/human-attended)`; contradictions set false and halt per gate design | closed |
| T-10-17 | Tampering | Audit/gate weakening or skipped checks to force green | high | mitigate | 10-04 SUMMARY records `p10-final-audit: OK` asserting concrete symbols/strings/counts from must_haves with throwing failure paths, plus `p10-manual-untracked` OK and guardrails 14/14; current-tree re-check confirms line caps, zero forbidden tokens, `#![forbid(unsafe_code)]`; temp audit removed after evidence capture per cleanup | closed |
| T-10-18 | Information Disclosure | Personal paths/tokens/real session ids in real-host result or SUMMARY | medium | mitigate | 10-04 SUMMARY records computed `result_privacy_verified=true` from serialization privacy scan (never hardcoded) and verbatim `p10-real-host-scan: OK result_privacy_verified=true` (exit 0 before cleanup); real-host result uses neutral ids (`ses_p10_rh_*`, `ao-*`); no tokens/auth markers/non-neutral `ses_` ids in SUMMARY | closed |
| T-10-19 | Denial of Service | Leftover sandbox processes, queued server PIDs or temp dirs | medium | mitigate | 10-04 SUMMARY records clean inspect quit, verified PID cleanup, `sandbox_removed=true`, `server_pid_gone=true`, `desktop_pid_gone=true`, `T/p10-*` count 0; current check finds no `p10` temp leftovers under `T/opencode` and no `opencode-desktop`/`p10` processes | closed |
| T-10-20 | Tampering | Accidental repository edits/commits during verification | medium | mitigate | Current git state: tracked `packages/desktop` diff exactly 11 Phase 10 files, untracked `.rs` only `add_open.rs`, staged empty, HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`; 10-04 SUMMARY records `commits: 0` and unchanged `waterline.rs` hash | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*
*Note: `T-10-SC` appears identically in all four PLAN.md threat registers and is recorded once above.*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2027-01-02 | 21 | 21 | 0 | gsd-secure-phase orchestrator (ASVS L1) |

Verification method: State B from artifacts. All four PLAN.md files contained parseable `<threat_model>` blocks (`register_authored_at_plan_time: true`); SUMMARY.md files contained no `## Threat Flags` entries. With `asvs_level: 1`, `block_on: high`, and `threats_open: 0` after L1 source/artifact verification, the workflow short-circuit applied and no auditor subagent was spawned. Temporary audit/gate scripts from Plan 04 were removed as required by cleanup; their recorded results in `10-04-SUMMARY.md` were cross-checked against the current tree.

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2027-01-02
