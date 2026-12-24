---
phase: 01-registry-core-boundary-persistence-gate
plan: 01
subsystem: desktop-registry
tags: [rust, rune, workspace-registry, story, no-op, expanded-key]

requires: []
provides:
  - "WorkspaceRegistry::remove 严格 no-op：不可登记/无匹配/已移除输入全部返回 false 且不触碰 expanded"
  - "首次有效移除只设置 removedAt、删除自身 expanded key 并返回 true"
  - "Workspaces/Registry Story 的 No-op guard 变体、LAST_CHANGED 指示与 t/b/g/x 触发器"
affects: [01-02 docs, later Registry UI phases]

actuals:
  tokens: 4762
  tasks: 2
  commits: 2
plan_head_before: 56cceb2062ea84ed4a2d38d02aae4d58f2910481
plan_head_after: 8eb0cc94a75f6aeaa801c60ccdf1aa546cfacb7b

tech-stack:
  added: []
  patterns:
    - "纯模型函数按 registrable → find → removed_at 顺序早退，返回 bool changed"
    - "Story 用 thread_local! Cell<Option<bool>> 记录最近一次 remove 返回值"
    - "保留 lib.rs::mutate 的 changed && persists 单一写入门"

key-files:
  created: []
  modified:
    - packages/desktop/features/workspace-registry/src/model.rs
    - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs

key-decisions:
  - "remove 严格按 registrable 早退 → find 无匹配早退 → removed_at.is_some() 早退 → 有效移除写入并删除自身 key"
  - "普通 remove 不清理孤立 expanded key，不新增清理 API/UI（D-02/D-03）"
  - "Story 触发器键 k 与 Rune playground 保留键冲突，改用 g 并保留原文案"
  - "Story 证据仅标注为模型/fixture 证据，不冒充真实宿主持久化证明（D-04）"

patterns-established:
  - "Story no-op 可观察性：现有 Persisted value 文本块首行显示 Last changed: true|false|none"

requirements-completed: [REG-01, REG-02]

coverage:
  - id: D1
    description: "WorkspaceRegistry::remove 严格 no-op，首次有效移除写入 removedAt 并删除自身 expanded key"
    requirement: REG-02
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo build -p opencode-feature-workspace-registry; cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings"
        status: pass
    human_judgment: false
  - id: D2
    description: "No-op guard 变体与 t/b/g/x 触发器在无头 Story 中可观察 no-op 与首次有效移除"
    requirement: REG-02
    verification:
      - kind: other
        ref: "opencode-desktop --fixture ... --playground Workspaces/Registry --variant 'No-op guard' --script (t,b,g => Last changed:false + JSON 逐字节一致; x => Last changed:true + alpha removedAt + 自身 key 删除)"
        status: pass
    human_judgment: false
  - id: D3
    description: "Registry 独立 feature crate 边界与 changed && persists 写入门保持不变，未触碰官方项目状态"
    requirement: REG-01
    verification:
      - kind: other
        ref: "cd packages/desktop && node scripts/guardrails/arch-check.mjs; cargo build -p opencode-desktop; --list-stories"
        status: pass
    human_judgment: false
  - id: D4
    description: "Story 证据等级明确为模型/fixture 证据，不作为真实宿主持久化证明"
    verification: []
    human_judgment: true
    rationale: "证据等级措辞与文档口径需后续 01-02 文档修订与人工验收核对，自动化无法判定"

duration: 42 min
completed: 2026-12-24
status: complete
---

# Phase 01 Plan 01: Registry 核心边界与真实持久化关口 Summary

**修正 WorkspaceRegistry::remove 为严格 no-op，并在 Workspaces/Registry Story 中通过 No-op guard 变体与 t/b/g/x 触发器使 no-op 与首次有效移除可观察**

## Performance

- **Duration:** 42 min
- **Started:** 2026-12-24T11:35:42Z
- **Completed:** 2026-12-24T12:17:14Z
- **Tasks:** 2
- **Files modified:** 2

## Accomplishments
- `model.rs::remove` 改为严格 no-op：不可登记路径、无匹配记录（含孤立 `expanded` key）、已移除记录均直接返回 `false`；仅首次有效移除设置 `removedAt`、删除自身 `expanded` key 并返回 `true`。
- `lib.rs::mutate` 的 `if !changed { return result; }` 与 `persists && storage_key` 写入门保持不变，未改 `path.rs`，未新增公开 API 或依赖。
- `Workspaces/Registry` Story 新增 `No-op guard` 变体（variant 3）、`LAST_CHANGED` thread-local 指示、`Last changed: true|false|none` 行，以及 `t`/`b`/`g` 触发器；现有 `x` 触发器记录返回值。
- 无头 Story 观察确认：`t`/`b`/`g` 后 `Last changed: false` 且待持久化 JSON 逐字节不变；`x` 后 `Last changed: true`，`alpha` 写入 `removedAt`、自身 `expanded` key 消失，`beta` 与各孤立 key 保持不变。

## Task Commits

Each task was committed atomically:

1. **Task 1: 修正 WorkspaceRegistry::remove 严格 no-op 并打通 Story 首个可观察移除路径** - `2a167ebdac` (fix)
2. **Task 2: 补全 No-op guard 的 t/b/k 触发器并核对 no-op 可观察结果** - `8eb0cc94a7` (feat)

**Plan metadata:** 见本次 docs commit

## Files Created/Modified
- `packages/desktop/features/workspace-registry/src/model.rs` - `remove` 改为严格 no-op，仅有效移除清理自身 key
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` - No-op guard 变体、`LAST_CHANGED`、`Last changed:` 行与 t/b/g/x 触发器

## Decisions Made
- 保持 `remove` 的判定顺序为 `registrable` 早退 → `find` 无匹配早退 → `removed_at.is_some()` 早退 → 有效移除分支，避免在不可登记输入上计算 `directory_key` 或触碰 `expanded`。
- 不清理孤立 `expanded` key，不新增清理 API/UI（D-02/D-03）。
- Story 的 changed 可观察输出并入现有 `Persisted value` 文本块首行（D-04），不新增文本块、徽章、Toast 或几何/颜色变更。

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Rune playground 保留键 `k` 导致 `--list-stories` panic**
- **Found during:** Task 2（补全 No-op guard 触发器后运行 `--list-stories`）
- **Issue:** Rune playground 的 `trigger` 断言禁止 `j`/`k`（保留给故事导航），添加 `Trigger::key('k', ...)` 后 `--list-stories` 以 `J and K move between stories; give the "Remove an unregistered directory" trigger another key` panic（exit 101）。
- **Fix:** 将 “Remove an unregistered directory” 触发器键从 `k` 改为 `g`，文案与行为不变；`--list-stories` 恢复正常并注册 11 个操作触发器 + 4 个变体。
- **Files modified:** `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`
- **Verification:** `--list-stories` exit 0 且包含三个触发器标签；无头 Story 触发 `t`/`b`/`g` 得到预期结果。
- **Committed in:** `8eb0cc94a7` (Task 2 commit)

### Out-of-scope blockers unblocked locally (not committed)

- **Found during:** Task 1/2 验证 `cargo build -p opencode-desktop`
- **Issue:** 工作区已有未跟踪的阶段 3 WIP 文件 `packages/desktop/apps/desktop/src/shell/view/sidebar/workspaces/sessions.rs` 存在两处编译错误：导入私有 `opencode_kit::client::encode_component`，以及 `start_row` 的 `&str` key 跨 async 闭包生命周期/类型不匹配。它们与本计划文件无关，但导致 `opencode-desktop` 无法编译、无法执行 Story 验证。
- **Fix:** 仅本地修改该未跟踪文件以解除阻塞（改用公开的 `opencode_search::query::percent_encode`，并在 `start_row` 提前拥有 key）。**未 stage、未提交**，不属于本计划提交文件集。
- **Verification:** `cargo build -p opencode-desktop` 通过；`--list-stories` 与无头 Story 观察通过。

---

**Total deviations:** 1 auto-fixed (1 blocking) + 1 out-of-scope local unblock (uncommitted)
**Impact on plan:** 键位偏差仅由 Rune 运行时约束导致，语义与文案未变；本地解除阻塞未引入任何计划提交范围外的文件。

## Issues Encountered
- 工作区存在与本计划无关的未跟踪 WIP 编译错误（见上），已在本地解除以完成 `opencode-desktop` 构建与 Story 验证，未纳入提交。

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- REG-01、REG-02 的模型/Story 证据已闭合；`changed && persists` 写入门与 feature crate 边界保持不变。
- Story 证据仅限模型/fixture 证据，真实 native SQLite / Web localStorage 重启持久化仍由后续计划（01-03、01-04）与 01-02 文档校正完成。

---

## Self-Check: PASSED

- `packages/desktop/features/workspace-registry/src/model.rs` 存在并已提交。
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` 存在并已提交。
- 提交 `2a167ebdac`、`8eb0cc94a7` 均为当前 HEAD 祖先；`plan_head_before` 与 `plan_head_after` 已按 ledger 实测记录。

---
*Phase: 01-registry-core-boundary-persistence-gate*
*Completed: 2026-12-24*
