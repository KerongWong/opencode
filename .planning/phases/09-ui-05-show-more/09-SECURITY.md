---
phase: "09"
slug: "ui-05-show-more"
status: verified
threats_open: 0
asvs_level: 1
created: "2027-01-01"
---

# Phase 09 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Persisted `workspace-registry.v1` document to memory-only waterline state | `ScopeState.waterlines` is interior `RefCell` state derived from cached rows; it must never reach `to_json`, `WorkspaceRegistry`, `PartialEq`, or storage writes | Local registry metadata / memory only |
| Host selection/status state to pure waterline slice switch | `rendered_sessions_for` is host-free; the host-aware lift pass in `after_stream` is the only writer of `auto_high`/`required`, and `row_view::is_session_selected` is the single selection predicate | In-process session status / selection |
| Per-frame scheduler to reactive slot | `registry_mut()` bumps the `WORKSPACE_REGISTRY` slot; lift commits at most one batched write only when a real lift occurs and never on steady frames | In-process reactive slot |
| Scope/lifecycle events to bounded memory | `waterlines` is per `ServerScope`; hydrate, mode-off, scope-leave and reconnect clear it, incremental session events do not | In-process memory only |
| Fixture seed to live session cache | `seed_sessions_for_fixture` only runs on non-persistent hosts and uses the current `host.session_stamp` so `flush_loads` does not overwrite seeds | Test/Story fixture memory |
| Rune press/keyboard handlers to waterline state | Show more click validates `is_current` and `row_open`, writes only memory in one `registry_mut` when `stored` changes | In-process memory only |
| Edit-mode fold action to waterline memory | `set_expanded_in` fold computes `required_at_fold` and merges `auto_high` into `stored` without touching persisted `expanded`/storage | In-process memory only |
| Focus traversal to Show more element | Logical key `waterline:<dir>` maps to `registry-waterline-more:<dir>` and does not collide with `registry-row-` passive focus restoration | In-process focus keys |
| Locale catalog to UI strings | `plural!` lookup uses exact `rune.registry.showMore` en `.one`/`.other` and zh `.other`; no hardcoded copy | Localized UI strings |
| Slice consistency to view/focus | `rendered_sessions_for` length drives rendering and `focus_order`; total comes from `sessions_for`, so `shown < total` matches the rendered button | In-process view state |
| Append-only Story registry (`VARIANTS`/`KEYS`) and variants 0..8 | Variant 9 appends at index 9 with trigger `'w'`; existing entries/behavior remain byte-identical | Story fixture data / memory only |
| Story fixture seed vs live session cache | Seed runs after `install`, uses `seed_sessions_for_fixture` (current stamp), `persists() == false`; no real storage writes/network/threads | Fixture memory only |
| Story preview vs real app navigation | The preview uses `crate::registry::view`; Show more press is memory-only; quick-new/session rows would leave the Story and are never clicked by scripts | Story fixture data / memory only |
| Story helper budgets vs shared v11.rs | Variant 9 helpers stay in `v11.rs` within <=520 raw lines and do not alter variant 7/8 strings or behavior | Source layout |
| Isolated real-host sandbox to user environment | Sandbox uses fresh temp roots/env vars/loopback proxy/scratch DBs under `T/p9-gate-run-*`; only sandbox-spawned PIDs are stopped; user profile/DB/servers are never touched | Scratch DB / synthetic sessions |
| Evidence claims to verification classes | Model/Story, Build/check, Code audit, Real-host synthetic classes are recorded separately; contradictions or unestablished prerequisites are recorded honestly | Evidence reports |
| Read-only audits to repository state | All audits are read-only (Node/PowerShell reading files/git); zero repository edits in 09-04 | Read-only filesystem / git metadata |
| Sanitized result JSON to personal-data hygiene | Result JSON/SUMMARY contain no personal paths, tokens, real session ids or hostnames; temp artifacts deleted before final gate | Sanitized JSON |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-09-01 | Tampering | Waterline state leak into persisted document or storage | high | mitigate | `waterlines` only on `ScopeState`; `model.rs` untouched; p09_final_audit confirmed zero storage/`to_json` calls in waterline paths | closed |
| T-09-02 | Tampering | Per-frame slot churn / steady-frame mutation from `waterline::lift` | high | mitigate | Read-only candidates then one `registry_mut()` only when pending non-empty; steady frames perform zero mutation | closed |
| T-09-03 | Spoofing | Divergent selection predicate / wrong status priority | medium | mitigate | Single `row_view::is_session_selected` shared by highlight and lift; `resolve()` priority intact | closed |
| T-09-04 | Denial of Service | Unbounded per-scope memory or cross-scope leakage | medium | mitigate | Per-scope `waterlines`; hydrate/clear_disabled_state/scope-leave/reconnect clear paths verified | closed |
| T-09-05 | Repudiation | Fixture seeding with stale stamp overwritten by `flush_loads` | medium | mitigate | `seed_sessions_for_fixture` uses current `host.session_stamp`, `ensure_server`, `index_session`, in-memory `set_expanded` | closed |
| T-09-06 | Tampering | Show more click writing storage or mutating persisted `expanded` | high | mitigate | `activate_show_more` writes only `ScopeState.waterlines` in memory via one `registry_mut`; audit confirmed zero storage/scroll/expanded calls | closed |
| T-09-07 | Tampering | Fold path corrupting persisted state or double/no reset | high | mitigate | `waterline::fold` memory-only reset inside `if changed && !expanded` after `expanded_changed`; unavailable guard stays first | closed |
| T-09-08 | Spoofing | Show more key captured by `registry-row-` focus or focus lost after terminal click | high | mitigate | Element key `registry-waterline-more:<dir>` via single `more_elem_key`; terminal click explicitly focuses owning visible header | closed |
| T-09-09 | Information Disclosure | Hardcoded EN/ZH copy or extra i18n keys | medium | mitigate | Exactly three locale keys added; `plural!` lookup verified; JSON parses; locale diff limited to two files | closed |
| T-09-10 | Denial of Service | Line-budget overflow or steady-state slot churn | medium | mitigate | Line counts within caps (waterline 370, view 624, actions 737, Story 699, v11 504); `activate_show_more` writes only when `show_more` returns true | closed |
| T-09-11 | Tampering | Append-only Story order / existing variant regression | high | mitigate | Variants 0..8 equal to pre-edit baseline (9/9) at tall-stage flags; audit enforces order and no new mod/use | closed |
| T-09-12 | Tampering | Fixture seed overwritten by `flush_loads` or writing real storage | high | mitigate | `seed_fixture9` uses `seed_sessions_for_fixture` after install with `persists() == false`; seeded total persists after settle | closed |
| T-09-13 | Denial of Service | `v11.rs`/main Story line budget overflow | high | mitigate | Main Story 699 <=720; `v11.rs` 504 <=520; no rustfmt/cargo fmt run | closed |
| T-09-14 | Spoofing | Story claims for `index=50`/focus exceeding Model/Story evidence | medium | mitigate | Story output labeled Model/Story `persists() == false`; `index=50` claimed only via Model/Story; human rows remain pending | closed |
| T-09-15 | Repudiation | Non-deterministic trace or scattered variant 9 logic | medium | mitigate | Pure stack-local helpers, fixed labels, deterministic reset, all helpers in `v11.rs` | closed |
| T-09-16 | Spoofing | Over-claimed evidence | high | mitigate | SUMMARY sections separated; `index=50` Model/Story only; human rows `pending (manual/human-attended)`; lift real-host not observed recorded honestly | closed |
| T-09-17 | Tampering | Audit/gate weakening or skipped checks to force green | high | mitigate | Gates assert concrete strings/counts; audit, guardrails 14/14, web -Check and Story full matrix passed on final tree | closed |
| T-09-18 | Information Disclosure | Personal paths/tokens/real session ids in result or SUMMARY | medium | mitigate | Sanitized result schema and privacy verification; no personal paths or tokens in SUMMARY | closed |
| T-09-19 | Denial of Service | Leftover sandbox processes, PIDs or temp dirs | medium | mitigate | Clean quit before cleanup; no sandbox processes; `T/p9-*` count 0 after cleanup | closed |
| T-09-20 | Tampering | Accidental repository edits during verification | medium | mitigate | 09-04 read-only; tracked diff exactly 10 expected files, untracked production only waterline.rs, staged empty, HEAD unchanged | closed |
| T-09-21 | Tampering | Variant-9 tap observation against clipped stage | high | mitigate | Variant-9 runs use `--size 1280x2400`; script asserts preview/Show more containment before every tap | closed |
| T-09-SC | Tampering | Package installs / dependency manifest edits | high | mitigate | Zero new dependencies, zero `Cargo.toml`/`Cargo.lock` edits, zero installs | closed |

*Status: open — closed — open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) — accept (documented risk) — transfer (third-party)*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2027-01-01 | 22 | 22 | 0 | orchestrator + p09_final_audit (ASVS L1) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2027-01-01

## Security Audit 2027-01-01

| Metric | Count |
|---|---|
| Threats found | 22 |
| Closed | 22 |
| Open | 0 |
