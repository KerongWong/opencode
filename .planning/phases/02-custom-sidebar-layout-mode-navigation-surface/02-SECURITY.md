---
phase: "02"
slug: "custom-sidebar-layout-mode-navigation-surface"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-27"
---

# Phase 02 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| settings selection -> SettingsHost layout/sidebar hooks | User selection changes persisted `newNavigation.mode` and triggers shell layout/sidebar transitions | mode value, layout state |
| persisted settings/storage -> per-scope Registry hydration gate | Existing official settings/storage reads cross into Registry hydration state machine and adapter `StoragePort` projection | settings/storage document, scope keys |
| official tabs/route/server state -> A-1 open-tabs snapshot | Official tab UIDs/session IDs, tab visibility, active flag, titles, route/server identity cross into Registry view/navigation | tab metadata |
| Registry list/nav -> official open/focus actions | Registry rows and strip rows trigger official tab/session/draft open/focus flows and UID navigation | official UIDs / session IDs |
| new copy/components -> i18n/theme/accessibility surfaces | UI strings, semantic tokens, focus/keyboard, reduced-motion, RTL/LTR presentation | localization keys / UI state |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-02-01 | Tampering / Information Disclosure | `features/workspace-registry/src/{lib,actions}.rs` + `storage_key` adapter projection | high | mitigate | `registry_enabled()` gates on hydrate/sync_spelling/scroll/picker/dialogs; write only `Ready && persists()`; per-scope keys; `persists()==false` no reads/writes; drop stale scope/generation callbacks; mode-off zero access | closed |
| T-02-02 | Spoofing / Tampering | `workspace/registry.rs::open_tabs_snapshot` and A-1 strip/nav UID mapping | high | mitigate | Snapshot filters active server, tab visibility, closing tabs; dedupes official tab UID; preserves official order; `nav_order` dedupes UID; activation uses official focus/open flow without session/project/Registry mutation | closed |
| T-02-03 | Tampering / Denial of Service | `features/settings/src/pages/sidebar_nav.rs::pick_mode`, `new_navigation`, `mode_card` | medium | mitigate | Fixed enum parse defaults Tabs; `pick_mode` changes only mode, syncs layout before conditional open-sidebar; `sidebar_sort`/official fields preserved; no new `App` fields or panic paths; cross-window/narrow sidebar opening handled | closed |
| T-02-04 | Information Disclosure / Spoofing | en/zh locale copy, touched UI components, docs/Story fixtures | medium | mitigate | Existing en/zh keys with matching parameters; no hardcoded Chinese/hex; neutral fixture paths; no personal paths/session IDs/credentials/tailnet hosts; guardrails private-strings/tables-check pass | closed |
| T-02-05 | Tampering / Denial of Service | `workspace/registry.rs::stamp`, `features/workspace-registry/src/view.rs` | medium | mitigate | Narrow bounded stamp includes Registry scroller gutter, no streaming hash; no new polling/wakeups; both-empty inside `registry-list-content`; 800-line cap/no new deps/tests; files <=800 | closed |
| T-02-SC | Tampering | npm/pip/cargo package installs or new third-party dependencies | high | mitigate | No dependencies added; existing workspace/path crates and pinned `anomalyco/rune` only; guardrails single-rev-pin/arch-check pass; no tests added | closed |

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
| 2026-12-27 | 6 | 6 | 0 | gsd-security-auditor (ASVS L1 grep-depth; register authored at plan time) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-27
