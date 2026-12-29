---
phase: "03"
slug: "registry-sidebar-interactions-persistence"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-27"
---

# Phase 03 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| user interaction -> Registry mutations | Row actions, menus, dialogs, drag reorder, scroll/collapse and picker callbacks mutate Registry state | directory keys, titles, order, scrollTop, expanded |
| Registry document -> per-scope StoragePort | Registry writes cross `opencode.global.dat` with local/non-local scope keys and hydration gate | persisted JSON document |
| scope switch / mode switch -> stale callbacks | Late async callbacks/dialogs/menus from old scope or mode must not mutate or restore focus | scope/generation IDs, overlay state |
| Registry row actions -> official shell flows | Quick new draft/open session/folder picker invoke official flows without touching project/session server state | server IDs, directory paths |
| UI copy/theme/a11y -> user-visible surfaces | i18n keys, semantic tokens, focus/keyboard, reduced-motion, RTL/LTR | locale keys, UI state |
| evidence records -> verification trust | Story/build/real-host classes must not be conflated | evidence records |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-03-01 | Tampering / Information Disclosure | scope storage/actions/hydration gate | high | mitigate | Local/non-local keys with NUL separator; `changed && Ready && persists()` write gate; scope/generation guards; pending pick/menu/dialog/scroll cleanup on scope/mode switch; mode-off early return and action gates | closed |
| T-03-02 | Tampering / Denial of Service | tolerant model/path scroll input | high | mitigate | Per-record tolerant decode, finite/non-negative scroll sanitize, path rejection/device/UNC guards, single-line fallback titles, locked ADR remove no-op; Story damaged/path variants | closed |
| T-03-03 | Spoofing / UI redress | dialogs/overlays/focus/menus/rows | medium | mitigate | Official overlay + DialogSize Normal + roles/labels; explicit return_focus with is_current checks; safe post-remove fallback; a11y hidden status slots with row label; row/more focus keys | closed |
| T-03-04 | Tampering / Integrity | model mutations/actions/drag/quick-new | high | mitigate | Visible-only contiguous order; max(order)+1 preserving removed slots; rename title-only; own expanded key removal; add/restore single batch; quick new delegates official open_draft_in; drag/press guards | closed |
| T-03-05 | Denial of Service | state/scroll/caching/StateSlots | medium | mitigate | Explicit Phase/Menu/Dialog/Drag state in StateSlots; no new App fields; frame-coalesced scroll sink; bounded session cache (50/dir); guardrails 14/14 and <=800 lines; no new polling/wakeups | closed |
| T-03-06 | Information Disclosure / Repudiation | evidence/docs/fixtures | medium | mitigate | Separate model/Story, build/check, real-host evidence; honest pending/blocked real-host status; neutral paths; no personal paths/session IDs/credentials; guardrails private-strings/tables-check pass | closed |
| T-03-SC | Tampering | npm/pip/cargo installs / dependencies | high | mitigate | No Cargo.toml/Cargo.lock changes or new dependencies; existing workspace/path crates + pinned Rune; no toolchain auto-install; guardrails arch-check/zero-tests pass | closed |

*Status: open · closed · open below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-27 | 7 | 7 | 0 | gsd-security-auditor (ASVS L1 grep-depth; register authored at plan time) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-27
