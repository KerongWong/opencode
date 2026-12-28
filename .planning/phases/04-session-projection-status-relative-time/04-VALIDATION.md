---
phase: "04"
slug: "session-projection-status-relative-time"
status: validated
nyquist_compliant: false
wave_0_complete: true
created: "2026-12-27"
---

# Phase 04 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | None under `packages/desktop` (repo rule: no automated tests); verification via Cargo check/build/clippy, guardrails, Story/fixture observations, code audits, and pending real-host/visual records |
| **Config file** | none — workspace manifests under `packages/desktop` |
| **Quick run command** | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` (from repo root) |
| **Full suite command** | `cd packages/desktop && cargo check -p opencode-desktop --offline`, feature clippy, `cargo build -p opencode-desktop --offline`, `pwsh scripts/guardrails.ps1` |
| **Estimated runtime** | ~60–120 seconds |

---

## Sampling Rate

- After every task commit: quick check touched feature/desktop crate
- After every wave/task: desktop check + clippy/build/guardrails as appropriate
- Before verification: full checks green + Story/fixture observations; evidence classes separate
- Max feedback latency: ~120 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 04-01-T1 | 01 | 1 | UI-03, STAT-01..STAT-05, STAT-07, REQ-session-status-icons, REQ-session-relative-time | T-04-01, T-04-02, T-04-03, T-04-04, T-04-05 | Feature-owned exact-directory/root/non-archived/active-server filtering, bounded lazy cache, official candidate projection with strict priority/muted masking, static working ring, safe a11y/time rendering, no host load in render | build/check + code audit + Task 3 Story/model observation (live pending) | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline` | existing (created by T1) | passed |
| 04-01-T2 | 01 | 1 | UI-03, STAT-04, STAT-06, STAT-07, REQ-session-status-icons | T-04-01, T-04-03, T-04-05, T-04-06 | Notification-only incremental events with scope/generation/server/attempt/tombstone guards, deleted removal before refresh, coalescing/single-flight, shutdown-interrupt ignore, one-shot reconnect reload, focus-loss fallback, conditional minute/session stamp reactivity | build/check + code audit + Task 3 Story/model observation (live event/focus/reconnect pending) | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | existing (created by T1–T2) | passed |
| 04-01-T3 | 01 | 1 | UI-03, STAT-01..STAT-07, REQ-session-status-icons, REQ-session-relative-time, X-02, X-03, VIS-01/02/04, X-07 | T-04-05, T-04-07, T-04-SC | Story/status/time boundary observations with neutral fixtures; separated evidence classes; structural/no-deps/no-tests/line-budget/privacy audit; pending/blocked real-host items never upgraded | model/Story + build/check + code audit + real-host checklists (separated; pending/blocked honest) | `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1` | existing (SUMMARY created by T3) | passed |

*Status: pending -> passed; map mirrors `04-01-PLAN.md` `<validation_mapping>`. Manual-only phase per packages/desktop no-tests policy: build/check commands and model/Story observations passed per `04-01-SUMMARY.md`; live/visual/real-host items remain pending/blocked.*

*Gap analysis (validate-phase 2026-12-28): 3/3 tasks lack automated test coverage by repository policy (no automated tests under `packages/desktop`); escalated to Manual-Only, no test files generated, `nyquist_compliant` remains false.*

---

## Wave 0 Requirements

Existing infrastructure covers all phase requirements — no automated test files are added under `packages/desktop` per repository policy. Build/check commands, guardrails, and `Workspaces/Registry` Story are available.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Session row projection/status icons/relative time/empty/no-ghost/keyboard/read-clear | UI-03, STAT-01..07, REQs | No automated UI tests under packages/desktop | Walk `Workspaces/Registry` Story/fixture observations and record as model/Story evidence; verify status priority/icons, unread check, working ring, muted, four time buckets and exact boundaries/future clamp |
| Real-host session events/reconnect/timing/visual matrix | UI-03, STAT-04/06, X-02/03 | Requires attended real host and real sessions; Phase 3 gate still pending | Record observed or explicitly pending in verification/gate record; do not claim real-host pass from Story/build |
| Build/check, clippy, guardrails and model/Story observation run | UI-03, STAT-01..07, REQ-session-status-icons, REQ-session-relative-time | No automated test harness under `packages/desktop`; commands are build/check evidence and Story is model/Story-only | Run `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline && cargo check -p opencode-desktop --offline && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings && cargo build -p opencode-desktop --offline && pwsh scripts/guardrails.ps1`; headless `Workspaces/Registry` Status & time variant/`y` trigger observations per `04-01-SUMMARY.md` |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies (manual/Story verification documented)
- [x] Sampling continuity: no 3 consecutive tasks without verification
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter (manual-only phase per packages/desktop no-tests policy; keep false if manual-only)

**Approval:** approved 2026-12-28

## Validation Audit 2026-12-28

| Metric | Count |
|---|---|
| Gaps found | 3 |
| Resolved | 0 |
| Escalated | 3 |
