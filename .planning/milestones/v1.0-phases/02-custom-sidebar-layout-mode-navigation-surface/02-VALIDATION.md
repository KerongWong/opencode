---
phase: "02"
slug: "custom-sidebar-layout-mode-navigation-surface"
status: validated
nyquist_compliant: false
wave_0_complete: true
created: "2026-12-27"
---

# Phase 02 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | None under `packages/desktop` (repo rule: no automated tests); verification via Cargo check/build/clippy, guardrails, web check, and Story/fixture observations |
| **Config file** | none — workspace manifests under `packages/desktop` |
| **Quick run command** | `cd packages/desktop && cargo check -p opencode-feature-settings --offline && cargo check -p opencode-feature-workspace-registry --offline` (from repo root) |
| **Full suite command** | `cd packages/desktop && cargo check -p opencode-desktop --offline`, `cargo build -p opencode-desktop`, `cargo clippy ... -D warnings`, `pwsh scripts/guardrails.ps1`, `pwsh scripts/web.ps1 -Check` |
| **Estimated runtime** | ~60–120 seconds |

---

## Sampling Rate

- **After every task commit:** Run quick check for touched packages (settings/registry/desktop)
- **After every plan wave:** Run desktop check, guardrails, and relevant Story observations
- **Before `/gsd-verify-repair`/verify:** Full checks green and Story walks recorded
- **Max feedback latency:** ~120 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 02-01-01 | 01 | 1 | SET-01..06, PLUGIN-01/04/05, VIS-03, REQ-layout-settings-entry | T-02-01, T-02-04 | Settings third card selects Registry mode with correct order (sync layout before open sidebar); official predicates keep Tabs/Home semantics; draft title predicate includes Registry; official views/storage untouched when mode off | Story + code audit + build | `cd packages/desktop && cargo check -p opencode-feature-settings --offline && cargo check -p opencode-desktop --offline` | existing | passed |
| 02-01-02 | 01 | 1 | UI-01, X-01, PLUGIN-03/05 | T-02-01, T-02-02, T-02-03 | Registry stamp includes scroller gutter; A-1 strip vertical compact rows with closing-tab consistency and empty-title fallback; both-empty container wrapped; adapter projection-only documented | Story + code audit + build | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline` | existing | passed |
| 02-01-03 | 01 | 1 | PLUGIN-01/03/04/05, X-01, X-04, UI-01, SET-01..06, VIS-03 | T-02-01..05, T-02-SC | Exhaustive NavSurface dispatch, zero Registry reads/writes when off, i18n/token/no-tests evidence, guardrails, Story/live observations | build/guardrails + Story + audit | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && pwsh scripts/guardrails.ps1` | existing | passed |

*Status: ? pending → ? green → ? red → ?? flaky*

---

## Wave 0 Requirements

Existing infrastructure covers all phase requirements — no automated test files are added under `packages/desktop` per repository policy. Build/check commands, guardrails, and registered Stories (`Settings/Page`, `Settings/Layout switch`, `Workspaces/Registry`) are available.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Third card preview/card style/search/reveal/keyboard | SET-01, SET-04, VIS-03 | No automated UI tests under packages/desktop | Launch fixture `--playground "Settings/Page"` / `"Settings/Layout switch"`; confirm three cards align, custom preview distinct, selection/persist, search keywords find and navigate to layout row |
| Mode switch opens collapsed sidebar and restores official views | SET-02, SET-03 | No automated UI harness | In Story/live fixture, start from collapsed Tabs/Sessions, select Custom sidebar, confirm sidebar opens and Registry view retained when switching back/forth; verify unknown/missing mode fallback |
| A-1 Open tabs strip visibility/refresh/activation | UI-01, X-01 | No automated UI harness | Walk Workspaces/Registry and live fixture; confirm vertical compact rows first section, active server only, all drafts/session tabs in official order, active highlight, survives workspace collapse/removal/unregistry, activates via official open flow, refreshes on tab/title/route changes |
| Zero Registry reads/writes when Custom sidebar off and default official behavior | PLUGIN-01, PLUGIN-04, PLUGIN-05 | Requires runtime observation/code audit | Audit `new_navigation.registry_list()` gates and storage/hydration calls; fixture/live confirm official sidebar/session list/settings fields unchanged |
| Exhaustive NavSurface dispatch, UID uniqueness/keyboard, adapter thinness | PLUGIN-03/04/05, X-01 | Code audit + Story/live | `rg "NavSurface"` audit; verify nav_order/nav_current/selection/pinned/multi-select disabled; keyboard order/activation; adapter carries no new business rules; record in SUMMARY |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies (manual/Story verification documented)
- [x] Sampling continuity: no 3 consecutive tasks without verification
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter (manual-only phase per packages/desktop no-tests policy; keep false if manual-only)

**Approval:** approved 2026-12-27

## Validation Audit 2026-12-27

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 5 |
