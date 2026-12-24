---
phase: "01"
slug: "registry-core-boundary-persistence-gate"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: validated
nyquist_compliant: false
wave_0_complete: true
created: "2026-12-24"
---

# Phase 01 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | None — no automated tests in `packages/desktop` (`packages/desktop/AGENTS.md`); verification via `cargo build`, `cargo clippy`, `scripts/web.ps1 -Check`, `scripts/guardrails.*`, headless Story inspection, and manual live host records |
| **Config file** | None (no test config; `packages/desktop` has zero `#[test]` / tests.rs / test dirs) |
| **Quick run command** | `cd packages/desktop; cargo build -p opencode-feature-workspace-registry` |
| **Full suite command** | `cd packages/desktop; cargo build -p opencode-desktop; cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings; pwsh scripts/web.ps1 -Check; bun scripts/guardrails/arch-check.mjs; pwsh scripts/guardrails.ps1` |
| **Estimated runtime** | ~60–180 seconds (Rust build + clippy + web check dominate; no test framework) |

---

## Sampling Rate

- **After every task commit:** Run `cd packages/desktop; cargo build -p opencode-feature-workspace-registry` (+ `--list-stories` when Story touched)
- **After every plan wave:** Run `cd packages/desktop; cargo build -p opencode-desktop; pwsh scripts/web.ps1 -Check; bun scripts/guardrails/arch-check.mjs`
- **Before `/gsd-verify-work`:** Full suite must be green and all four live-host baselines (REG-04..07) recorded with observed values and evidence level
- **Max feedback latency:** ~180 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 01-01-01 | 01 | 1 | REG-02 | T-01-01 | Invalid/non-registrable/absent/already-removed paths cannot mutate state or orphan keys | model/story observation (manual headless) | `cd packages/desktop; cargo build -p opencode-feature-workspace-registry`; Story `Workspaces/Registry` `No-op guard` comparison | ✅ W0 | ✅ passed |
| 01-01-02 | 01 | 1 | REG-01, REG-02 | T-01-01 | Host adapter write gate remains `changed && persists`; no new public API or unsafe code | static + build/guardrail | `cd packages/desktop; cargo build -p opencode-feature-workspace-registry`; `bun scripts/guardrails/arch-check.mjs` | ✅ existing | ✅ passed |
| 01-02-01 | 02 | 3 | REG-03 | T-01-07 | Decision record exists and states no-op / orphan-key semantics, normal-use impact, evidence classes, deferred cleanup | docs review / rg checks | Read `01-decision-remove-noop-expanded.md`; verify original baseline diff empty | ✅ W0 (new doc) | ✅ passed |
| 01-02-02 | 02 | 3 | REG-03 | T-01-06 | `01-registry-core.md` status, evidence matrix, and validation records corrected without upgrading evidence grades | docs review (manual) | Read `01-registry-core.md`; check evidence classes and real-host gate wording | ✅ existing | ✅ passed |
| 01-02-03 | 02 | 3 | REG-03 | T-01-07 | `02-workspaces-navigation.md` immediate gate and `README.md` stage-1 status/evidence rules corrected | docs review / rg checks | Read `02-workspaces-navigation.md` and `README.md`; confirm links to decision record and live baseline | ✅ existing | ✅ passed |
| 01-03-01 | 03 | 2 | REG-04, REG-07 | T-01-03 | Baseline doc fixes isolated `RUNE_DIRS_ROOT`, SQLite/localStorage key rules, flush rules, and scrollable-list setup (`### 可滚动列表设置`) | docs + build / rg checks | `cd packages/desktop && cargo build -p opencode-desktop`; rg checks on `01-live-persistence-baseline.md` | ✅ W0 (new doc) | ✅ passed |
| 01-03-02 | 03 | 2 | REG-04 | T-01-08 | Native quit/restart preserves two target records (plus N temporary scroll rows), title/order/drag result/non-zero scrollTop, no duplicates (2+N unique) | manual live (human-verify) | Attended native desktop (`RUNE_DIRS_ROOT=<scratch>`): temp-register N dirs per `### 可滚动列表设置` until list scrolls; register 2 targets, re-register, rename, remove/re-register, drag reorder, scroll to non-zero; fully quit; inspect `state` row (`scrollTop > 0`, 2+N entries); restart and verify UI | ❌ manual checkpoint | ⬜ pending |
| 01-03-03 | 03 | 2 | REG-07 | T-01-08, T-01-05 | Native no-change operations produce no real storage write | manual live (human-verify) | Scrollable native list settled at a boundary scrollTop; record `state.updated_at`/value; perform repeat register visible, blank/unchanged rename, no-op drag, same-value boundary scroll; confirm unchanged | ❌ manual checkpoint | ⬜ pending |
| 01-04-01 | 04 | 3 | REG-05, REG-07 | T-01-10 | Web restore from localStorage with non-zero scrollTop and 2+N unique entries; Web no-change ops write nothing | manual live (human-verify) | `pwsh scripts/web.ps1` (served); temp-register N dirs for scrollable list; repeat target ops + scroll to non-zero; reload/reopen; inspect `localStorage['opencode.global.dat:workspace-registry.v1']`; boundary-offset no-change ops and byte-identical value | ❌ manual checkpoint | ⬜ pending |
| 01-04-02 | 04 | 3 | REG-06 | T-01-09, T-01-11 | Two real server scopes isolated; no record/title/order/non-zero scrollTop sharing | manual live (human-verify) | Distinct ServerKeys (one local + one non-local); each scope temp-registers its own scrollable list; write/scroll each scope; switch back and forth; inspect two `state` rows / localStorage scope keys and UI; confirm independent restore and 2+N uniqueness per scope | ❌ manual checkpoint | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [x] `packages/desktop/features/workspace-registry/src/model.rs` — apply minimal `remove` fix (no automated test framework)
- [x] `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` — add `No-op guard` variant + triggers for REG-02 observability
- [x] `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md` — standalone decision record for D-01/D-02 semantics + normal-use impact + deferred cleanup
- [x] `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/{01-registry-core.md,02-workspaces-navigation.md,README.md}` — evidence matrix + status corrections + immediate persistence gate wording
- [x] Live verification evidence record — capture REG-04..07 observations and storage values, labeled as real-host evidence

*No test framework install — `packages/desktop` policy forbids desktop automated tests.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| First valid removal sets `removedAt`, removes own `expanded` key, writes; other removals are no-op | REG-02 | `packages/desktop` has no automated tests by policy | Use `Workspaces/Registry` Story `No-op guard` variant; invoke triggers `t`/`b`/`k`/`x`; compare `Persisted value` JSON before/after and observe changed result; label as model/fixture evidence only |
| Native host full quit+restart preserves title/order/scroll and avoids duplicates | REG-04 | No automated live UI harness in repo | Run attended native desktop with isolated `RUNE_DIRS_ROOT`; temp-register N neutral dirs per `### 可滚动列表设置` so the sidebar list overflows, then register 2 target dirs, rename, remove/re-register, drag reorder, scroll to non-zero offset; fully quit; inspect SQLite `state` row (`scrollTop > 0`, `2 + N` unique entries); restart and verify UI |
| Web host reload/reopen restores from localStorage | REG-05 | No automated live browser harness | Run served Web build; make the list scrollable with N temp dirs, perform same target operation set and scroll to non-zero offset; reload/reopen; inspect `localStorage['opencode.global.dat:workspace-registry.v1']` (`scrollTop > 0`, `2 + N` unique entries) and UI |
| Two real server scopes stay isolated | REG-06 | Requires two real server identities and attended switching | Use one local and one non-local server key; each scope gets its own temp-dir scrollable list; write and scroll in each scope; switch back and forth; inspect both persisted documents (`scrollTop > 0` per scope) and UI; confirm no sharing |
| No-change operations cause no real storage writes | REG-07 | Requires observing real storage timestamps/values in live host | On a scrollable list settled at a boundary offset, record storage state; perform no-change actions (re-register visible, blank/unchanged rename, no-op drag, same-value boundary scroll submit); confirm `state.updated_at`/localStorage value unchanged |

*Manual only — no automated live UI harness exists; build/clippy/Story evidence remains at its original grade.*

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 180s
- [ ] `nyquist_compliant: true` set in frontmatter — manual-only live host verifications remain (REG-04..07); `packages/desktop` policy forbids automated tests

**Approval:** approved 2026-12-24

## Validation Audit 2026-12-24

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 4 |
