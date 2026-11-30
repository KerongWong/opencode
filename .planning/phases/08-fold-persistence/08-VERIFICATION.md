---
phase: 08-fold-persistence
verified: 2026-11-30T16:56:30Z
status: passed
score: 7/7 must-haves verified
covered_files:
  - ".planning/phases/08-fold-persistence/08-01-PLAN.md"
  - ".planning/phases/08-fold-persistence/08-01-SUMMARY.md"
  - "packages/app/e2e/regression/home.spec.ts"
  - "packages/app/src/workspace-sidebar/registry.test.ts"
  - "packages/app/src/workspace-sidebar/registry.ts"
  - "packages/app/src/workspace-sidebar/sidebar.tsx"
  - "packages/app/src/workspace-sidebar/store.ts"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: passed
  previous_score: 7/7
  gaps_closed: []
  gaps_remaining: []
  regressions: []
covered_digest: "v4:sha256:d8fb27e558b19c8c8e96c1127f9256f5e5a7ebe295b87d2e03d00544625d4d67"
advisory:
  - finding: "FOLD-02's 'new directory auto-expands and stays expanded after restart' has no automated test; add() is only verified by code inspection (sidebar.tsx:343) on the same persist path the e2e proves."
    category: other
    reason: "Review IN-01 (open, info). The auto-expand call is present and wired, but no test drives the Add-project picker then reloads. Would be resolved by an add-then-reload case or a recorded manual check."
    evidence_status: "none provided"
  - finding: "The fold e2e seeds only the local server's registry document; per-server scope isolation is not exercised by a test."
    category: other
    reason: "Review IN-02 (open, info). Isolation is provided by the pre-existing Persist.serverGlobal mapping and registryTarget(scope), verified by code inspection and the registry key unit test, not by an e2e."
    evidence_status: "none provided"
---

# Phase 8: 工作区行折叠状态持久化 Verification Report

**Phase Goal:** 用户对 Projects 侧栏每个工作区行的展开/折叠操作跨应用重启保留；启动时行恢复上次状态，不再全部折回折叠态；折叠只由用户操作发起；会话水位语义不变（仍为内存态）。
**Verified:** 2026-11-30T16:56:30Z
**Status:** passed
**Re-verification:** Yes — after the upstream merge that broke `home.spec.ts` imports (CR-01, fixed in `1d397edc9a`)

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | 用户展开过的行在应用重启后仍是展开态（FOLD-01） | ✓ VERIFIED | `home.spec.ts:307-352`：点击 Alpha → `aria-expanded=true` → `page.reload()` → 仍 `true`；built e2e 实跑 1 passed (53.1s) |
| 2 | 用户折叠过的行在应用重启后仍是折叠态（FOLD-01） | ✓ VERIFIED | 同一 e2e：再点 Alpha → `false` → reload → 仍 `false`；Beta 全程 `false` |
| 3 | 未操作过的行默认折叠（FOLD-02） | ✓ VERIFIED | e2e 首帧断言 Alpha/Beta 均 `aria-expanded=false`；`registry.ts:30 initialRegistry.expanded = {}`；`store.ts:135-137` 仅 `true` 为展开 |
| 4 | 新登记目录仍自动展开并持久化（FOLD-02） | ✓ VERIFIED | `sidebar.tsx:336-343`：`register()` 成功后 `registry.setExpanded(directoryKey(...), true)`，与点击 toggle 同一持久化写路径（该路径已由 e2e reload 证明）。补充断言覆盖见 Advisory IN-01 |
| 5 | 折叠态按 rowKey 记录且按 server scope 隔离（FOLD-01） | ✓ VERIFIED | schema `registry.ts:25` 为 `Persistence.record`；`store.ts:89` 用 `persisted(registryTarget(scope), ...)`；`registry.ts:36-38` → `Persist.serverGlobal`，`storage.ts:456-459` 按 scope 分键；读写键均为 `directoryKey(entry.directory, host)`（`sidebar.tsx:449,457,307,343`）；`registry.test.ts:283-285` 断言 key。隔离未被 e2e 直接覆盖，见 Advisory IN-02 |
| 6 | 旧文档无 expanded 时 entries/scrollTop 不丢，expanded 回退 {}；单条脏值只丢该条 | ✓ VERIFIED | `registry.test.ts:256-281` 两条用例（旧文档回退、脏表逐条恢复）；`bun test` 56 pass / 0 fail |
| 7 | 会话水位仍为内存态，折叠重置语义不变（COLL-05 不回退） | ✓ VERIFIED | `sidebar.tsx:116-118` COLL-05 注释 + `setRowWatermark`（`150`, `312`）未变；registry schema 无任何水位字段；`sessions.ts` 的会话刷新订阅（独立 quick task `112657e190`）不写入水位持久层 |

**Score:** 7/7 truths verified (0 present-but-behavior-unverified)

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `registry.ts` | 文档新增 `expanded` 字段与初始值 | ✓ EXISTS + SUBSTANTIVE | L25 `expanded: Persistence.record(Schema.Boolean.pipe(catchDecoding))`；L30 initial 含 `expanded: {}` |
| `store.ts` | 读取/写入折叠态 | ✓ EXISTS + SUBSTANTIVE | L98-108 `setExpanded`（折叠即 delete key）；L135-137 `expanded(key)`；L126 `remove()` 清理该目录 key |
| `sidebar.tsx` | 行折叠改读 registry | ✓ EXISTS + SUBSTANTIVE | L278 `registry.expanded`；L307 `registry.setExpanded`；L343 Add 自动展开；`ui.expanded`/`setUi` 零残留；`open()` 单一派生（L533）驱动 aria/chevron/内容 |
| `registry.test.ts` | round-trip / 旧文档 / 脏表 | ✓ EXISTS + SUBSTANTIVE | 文档级测试 5 条；实跑 56 pass |
| `home.spec.ts` | 跨 reload 折叠态回归 | ✓ EXISTS + SUBSTANTIVE | L307-352 新增用例；实跑 built 模式 1 passed |

**Artifacts:** 5/5 verified

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|----|--------|---------|
| `WorkspaceRow` toggle | registry store | `onToggle` → `registry.setExpanded` | ✓ WIRED | `sidebar.tsx:304-307, 459` |
| Add folder flow | registry store | register 成功后 `registry.setExpanded` | ✓ WIRED | `sidebar.tsx:336-343` |
| registry store | `workspace-registry.v1` | `persisted(registryTarget(scope), WorkspaceRegistrySchema, initialRegistry)` | ✓ WIRED | `store.ts:89`；schema `registry.ts:21-26` |
| e2e click | persisted state | Solid store → persistStore 写穿 + reload | ✓ WIRED | built e2e reload 后断言通过 |

**Wiring:** 4/4 connections verified

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| `sidebar.tsx` row open state | `expanded(key)` | `registry.expanded(key)` → `state.expanded[key] === true` ← `workspace-registry.v1` (persisted) | Yes | ✓ FLOWING |
| `registry.ts` expanded map | `state.expanded` | user toggle/add writes → `setExpanded` → persisted store | Yes | ✓ FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Registry schema/document round-trip, old doc fallback, dirty-entry recovery | `bun test ... ./src/workspace-sidebar/registry.test.ts` | 56 pass / 0 fail | ✓ PASS |
| Type-check phase files incl. CR-01-fixed spec | `bun check --no-script e2e/regression/home.spec.ts src/workspace-sidebar/{registry,registry.test,store}.ts src/workspace-sidebar/sidebar.tsx` | ✓ No type errors in 678 files | ✓ PASS |
| Fold state survives a real reload, both directions | `PLAYWRIGHT_BUILD=1 playwright test e2e/regression/home.spec.ts -g "fold state"` | 1 passed (53.1s) | ✓ PASS |

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| FOLD-01 | 08-01-PLAN | 展开或折叠任意行后，重启恢复上次状态（按 server scope 的 `workspace-registry.v1` + rowKey） | ✓ SATISFIED | e2e reload 双向通过；registry/schema/store wiring 见 truths 1,2,5 |
| FOLD-02 | 08-01-PLAN | 未操作行默认折叠；新增/重新登记行沿用自动展开并持久化 | ✓ SATISFIED | 默认折叠 e2e + initial `{}`；自动展开代码位置见 truth 4（自动化覆盖缺口见 Advisory） |

**Coverage:** 2/2 requirements satisfied. No orphaned requirements (REQUIREMENTS.md maps only FOLD-01/FOLD-02 to Phase 8).

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| - | - | 无 `TBD`/`FIXME`/`XXX`/`TODO`/`HACK`/empty-impl stub（仅测试中 `placeholder` 属性断言/查询，非债务标记） | ℹ️ Info | 符合项目约束；无新增 `any` / try-catch / 测试专属 seam |

**Anti-patterns:** 0 blockers found

### Advisory (New Scope, Unevidenced)

| # | Finding | Category | Why Advisory |
|---|---------|----------|--------------|
| 1 | FOLD-02「新增目录自动展开且重启后保持」无自动化测试 | other | Review IN-01（open, info）；`setExpanded` 调用已存在并接同一持久化路径，属覆盖缺口而非缺陷；无失败测试可作阻断证据 |
| 2 | 折叠 e2e 只 seed 本地服务器文档，未直接验证 per-server 隔离 | other | Review IN-02（open, info）；隔离由既有 `Persist.serverGlobal` + `registryTarget(scope)` 提供，已由代码与 key 单测验证；无失败证据 |

### Human Verification Required

None blocking. Residual (IN-02 from `08-REVIEW.md`): the e2e exercises synchronous web `localStorage`; on desktop the same `workspace-registry.v1` document hydrates asynchronously over IPC — the same persisted path already used for `entries`/`scrollTop` in this fork. The user's next self-initiated restart after installing a new build is the final desktop confirmation; AI must not restart the installed app.

### Gaps Summary

**No gaps found.** Phase goal achieved. CR-01 from `08-REVIEW.md` (dropped `tabKey`/`expectSessionTitle` imports in `home.spec.ts`) is fixed in `1d397edc9a`; `bun check` over the covered set reports no type errors; the fold e2e passes in built mode. The two open review info items (IN-01, IN-02) are coverage gaps recorded as non-blocking advisories, not defects.

---

_Verified: 2026-11-30T16:56:30Z_
_Verifier: the agent (gsd-verifier)_
