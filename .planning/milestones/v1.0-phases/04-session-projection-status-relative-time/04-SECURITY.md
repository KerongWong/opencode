---
phase: "04"
slug: "session-projection-status-relative-time"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-28"
---

# Phase 04 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| official session/status/event source -> adapter read-only projection -> feature cache | Official App session snapshots, marks/requests/busy/outcome/unread/muted state and session events cross into feature DTOs and per-row cache; stale/malformed/cross-scope data could corrupt displayed rows or revive deleted sessions | session rows, status candidates, event payloads, server/scope IDs |
| feature event/load state -> feature poll/actions -> cached rows/view | Event batches, lazy loads, tombstones, attempts and scope/generation guards control which rows/status/time are rendered; incorrect guards can leak cross-server sessions or apply stale responses | session events, load state, tombstones, scope/generation/attempt IDs |
| feature rows/status/open actions -> official open/read flow | Session open, preview upgrade, selected highlight and read-clear must reuse official flows without mutating official session state or creating sessions | server IDs, session IDs, directory keys |
| Story/evidence records -> privacy/evidence classes | Fixtures, observations and summaries cross into planning artifacts; personal paths/session IDs or upgraded evidence claims would misrepresent verification | fixture paths/titles/IDs, evidence records |
| package/toolchain boundary | No new packages/dependencies; do not auto-install toolchain for blocked Web gate | Cargo manifests/lock, toolchain |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-04-01 | Tampering / Spoofing | `features/workspace-registry/src/{sessions,state,lib}.rs` + event hooks `session/events/{react,incoming,mod}.rs` + adapter `workspace/registry.rs` | high | mitigate | `sessions.rs` scope/generation/server/epoch/attempt guards and tombstone filtering in `flush_loads` (700-781); matched `Deleted` removes + tombstones before refresh (309-317, 423-451); unmatched pure-ID events ignored without rescan (452-521); activity `dirty` coalescing + `RowLoad::Requested` single-flight (88, 168-213); `session_event`/`session_reconnected` no-op on `!registry_enabled()` (389, 528); reconnect clears active scope with one pending reload (527-545); shutdown interrupts filtered via official `is_shutdown_interrupt` (`events/mod.rs:181-183`, adapter 210); hooks notification-only (`react.rs:346`, `incoming.rs:215`); scope-switch cleanup (`lib.rs:377-388,416`) | closed |
| T-04-02 | Information Disclosure | `features/workspace-registry/src/{sessions,project,row_view,view}.rs` + adapter `session_rows` | high | mitigate | Feature-owned filter `project.rs:16-21` (`row.server == active_server`, `parent_id.is_none()`, `!archived`, exact normalized `directory_key`) and grouping/sort/cap `28-56`; `sessions.rs:150-157` `ensure_server` clears on server mismatch and 724-741 server guard; adapter `workspace/registry.rs:393-435` projects raw loaded official sessions (incl. closed-project rows) and returns empty when `active != server`; no title/suffix matching | closed |
| T-04-03 | Tampering / Denial of Service | `sessions.rs` cache/event batch + projection/title/time inputs | high | mitigate | Bounded `SESSION_LIMIT = 50` (`project.rs:13,53`), `MAX_DIRECTORY_ENTRIES/INDEX/TOMBSTONES` trims (`sessions.rs:14-16,230-258`), cache clear on scope/server switch (`124-134,150-157`) and removed dirs (`626-637`); coalesced `dirty` set; no per-row timers/polling; safe title/label fallbacks (`row_view.rs:61`, `rune.session.untitled`); no `unwrap`/`expect`/panic paths on malformed inputs in feature src; all touched files <=800 lines | closed |
| T-04-04 | Spoofing / Integrity | adapter status candidate projection + `status.rs` + `row_view.rs` | high | mitigate | Adapter `workspace/registry.rs:408-431` builds read-only candidates only from official `marks.family_requests` (approval/input distinct), `family_busy`/`working_job`/`run_expected`, `outcome_str() == "failed"` (independent of unread), unread/manual, and `preferences::muted` (masks failed/unread); no single official `Status` precedence or feature-side inference; `status.rs:15-58` strict `failed > approval > input > working > unread > idle`; single marker `row_view.rs:62-63,102-109`; unread cleared only through official `open_session` (`row_view.rs:97`, adapter `323-331`) | closed |
| T-04-08 | Tampering / UI redress | `state.rs`/`lib.rs`/`row_view.rs` focus restoration state machine and `Tx::focus` effects | high | mitigate | `SessionFocusRestore` `Idle`/`Tracking`/`PendingRestore` plus `session_focus_step` (`state.rs:144-384`); commit-time row-loss handler `on_focus_change` -> `row_focus_lost` (`row_view.rs:111,258-312`), per-poll step `poll_focus_restore` (`row_view.rs:205-256`, wired `lib.rs:446`); target precedence owning visible workspace header -> first visible header -> `registry-add-folder-empty` (`state.rs:199`); passive relocation allowlist only `None`/sibling Registry row inside sidebar/bounded early `prompt` (`state.rs:209-218`); cancels on dialog/menu non-closed, non-passive focus, user input, scope switch (`lib.rs:419-430`) and mode disable (`lib.rs:339-355`); live uncovered-window checks passed in `04-02-SUMMARY.md` (synthetic-attendance caveat) | closed |
| T-04-09 | Denial of Service / resource wake loops | `lib.rs` `poll` + `tx.wake_at_key`/`cancel_wake` follow-up scheduling | medium | mitigate | Single runtime-unique `WakeKey` (`row_view.rs:25`); bounded logical-clock window 1.5s / max 4 asks (`state.rs:144-146,203-206,241-312`); `WakeDirective` applies `tx.wake_at_key`/`tx.cancel_wake` idempotently (`row_view.rs:193-198`); wake cancelled on landing/timeout/cancel (`state.rs:237-312`), scope switch and disable cleanup (`lib.rs:353-355,428-430`); no `std::time::Instant`/`SystemTime::now`, no per-frame timers or polling loops; `web.ps1 -Check` and `guardrails 14/14` passed in `04-02-SUMMARY.md` | closed |
| T-04-10 | Information Disclosure / Repudiation | `04-02-SUMMARY.md` and temporary real-host scripts/screenshots | medium | mitigate | `04-02-SUMMARY.md` keeps build/check, code-audit, model/Story-untouched, and real-host (synthetic-attendance caveat, pass/fail/pending) evidence classes separate; neutral fixture paths/titles/IDs; temporary helpers/screenshots kept outside repo; guardrails `private-strings` passed 14/14; no personal profile paths/credentials in repo docs | closed |
| T-04-05 | Tampering / UI redress | `row_view.rs`/`view.rs` focus, keyboard, a11y, status/time presentation | medium | mitigate | No-session row non-interactive/no ghost items (`row_view.rs:32-46`); localized row label and `append_control_description(age)` (`66-78`); official `open_session` with drag-press swallow (`93-98`); `a11y_hidden` status slot (`102-109`); `Direction::Auto` (`118,127`); 04-02 `SessionFocusRestore` state machine restores to owner visible workspace header/first visible header/`registry-add-folder-empty`, skipping while dialog/menu open (`state.rs:144-384`, `row_view.rs:111,205-312`, wired `lib.rs:446`); semantic tokens only and static ring on `reduced_motion() || settled_software()` (`status.rs:77-93`) | closed |
| T-04-06 | Denial of Service | adapter `stamp`/`session_stamp` and feature `poll` reactivity | medium | mitigate | Adapter `workspace/registry.rs:71-113` hashes `session_stamp` only when `has_expanded_rows` and `now_minute_ms` only when `has_visible_time_rows`; read-only cache helpers `state.rs:444-474`; `view.rs:117-135` reads minute clock once per render only for non-empty expanded rows; `nav_order`/`unread_uids`/`reveal_uid` (`lib.rs:435-527`) and `focus_order` (`view.rs:511-539`) read cached `sessions_for`; `sync_spelling` gated on `loaded_directories` (`actions.rs:282-293`); no timers | closed |
| T-04-07 | Information Disclosure / Repudiation | `04-01-SUMMARY.md`, Story fixtures, evidence records | medium | mitigate | Neutral fixture paths/titles/IDs only (`stories/shell/workspace_registry.rs:17-25,490-629`), model/Story-only labeling (`485,538`); `04-01-SUMMARY.md` keeps Class 1 model/Story (`165-186`), Class 2 build/check incl. guardrails 14/14 private-strings/tables-check (`188-208`), Class 3 code audit (`210-237`), Class 4 pending/blocked real-host (`239-247`) separate; deferred UI-05/REG-10 recorded not delivered and limitations honest (`237,247`); no personal paths/usernames/hostnames/session IDs/credentials; existing en/zh i18n keys only | closed |
| T-04-SC | Tampering | npm/pip/cargo installs, new dependencies, toolchain auto-install | high | mitigate | No `Cargo.toml`/`Cargo.lock`, `core`/`protocol`/`server`/`tui`/`ai`/`cli` changes (`git diff 458f6ffd8e..HEAD`); feature uses existing workspace/path crates and pinned `anomalyco/rune`; SUMMARY records guardrails 14/14 incl. single-rev-pin/arch-check/no-tests and `web.ps1 -Check` diagnostic with no toolchain install; no automated tests under `packages/desktop` | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-28 | 8 | 8 | 0 | gsd-security-auditor (ASVS L1 grep-depth; register authored at plan time) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-28

## Security Audit 2026-12-28

| Metric | Count |
|---|---|
| Threats found | 11 |
| Closed | 11 |
| Open | 0 |
