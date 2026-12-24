---
phase: 01-registry-core-boundary-persistence-gate
plan: 02
subsystem: desktop-registry-docs
tags: [docs, workspace-registry, evidence-grading, decision-record, no-op, expanded-key, reg-03]

requires:
  - plan: 01-01
    provides: "严格 no-op remove 语义与 No-op guard Story（t/b/g/x 触发器）"
  - plan: 01-03
    provides: "真实宿主持久化基线记录 01-live-persistence-baseline.md"
provides:
  - "独立阶段决策记录 01-decision-remove-noop-expanded.md"
  - "01-registry-core.md 状态、no-op 语义、证据矩阵与验证记录校正"
  - "02-workspaces-navigation.md 立即前置关口与 5 项 live 验收清单"
  - "README.md 阶段 1 状态与三类证据等级说明"
affects: [01-04 Web/server-scope baseline, Phase 2+ real persistence gate, future Registry UI phases]

actuals:
  tokens: 4366
  tasks: 3
  commits: 3
  plan_head_before: 266cdc5b8c79cd7959a8c812fff586de7552aa91
  plan_head_after: 0a57be9b0c2733ad940468a1a302c65bdfc68f38

tech-stack:
  added: []
  patterns:
    - "三类证据分开记录：模型/Story 证据、构建/检查证据、真实宿主证据，不得互相升级"
    - "行为澄清写入独立阶段决策记录，原行为基线 workspace-registry-v2.md 保持不变"
    - "阶段 1 状态：实现已落地；真实持久化验收待补（立即关口）"

key-files:
  created:
    - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md
  modified:
    - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md
    - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md
    - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md

key-decisions:
  - "no-op 与孤立 expanded key 语义由独立阶段决策记录承载，未修改原行为基线 workspace-registry-v2.md（D-02/D-05）"
  - "阶段 1 状态校正为 实现已落地；真实持久化验收待补（立即关口），并使用现有阶段 2 入口立即补齐真实宿主证据"
  - "证据矩阵与验证记录显式区分模型/Story 证据、构建/检查证据、真实宿主证据，既有记录保持原等级"
  - "触发无匹配目录移除的键位文档按实际实现记录为 g（Rune playground 保留 j/k 给故事导航）"

patterns-established:
  - "阶段文档证据等级校正：保留既有 build/clippy/Web/Story 记录并标注类别，新增矩阵指向真实宿主基线记录"
  - "立即前置关口：原待 live 验收整理为 Native 重启、Web 恢复、Server 隔离、真实按变化写入与 expanded 后置入口 5 项"

requirements-completed: [REG-03]

coverage:
  - id: D1
    description: "新建独立阶段决策记录 01-decision-remove-noop-expanded.md，记录 D-01/D-02 语义、规格冲突、正常使用影响、deferred 清理与证据等级声明"
    requirement: REG-03
    verification:
      - kind: other
        ref: "rg -c -F '# 阶段 1 决策：移除 no-op 与孤立 expanded key' ...01-decision-remove-noop-expanded.md >= 1; rg -c -F 逐字 no-op 规则 >= 1; git diff --exit-code 56cceb2 -- .../workspace-registry-v2.md exit 0"
        status: pass
    human_judgment: false
  - id: D2
    description: "校正 01-registry-core.md 状态、移除/折叠范围、证据矩阵与验证记录，并重新运行五项构建/检查命令"
    requirement: REG-03
    verification:
      - kind: other
        ref: "rg -c -F 状态/证据矩阵/11 个操作触发器/三类证据/两个文档链接 均 >= 1; cargo build -p opencode-desktop exit 0; cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings exit 0; --list-stories exit 0; pwsh scripts/web.ps1 -Check exit 0; node scripts/guardrails/arch-check.mjs exit 0"
        status: pass
    human_judgment: false
  - id: D3
    description: "校正 02-workspaces-navigation.md 立即前置关口与 5 项 live 验收清单，并校正 README.md 阶段 1 状态与证据等级说明"
    requirement: REG-03
    verification:
      - kind: other
        ref: "rg -c -F 立即前置关口/真实 native SQLite、Web localStorage、server scope 隔离与无变化不写/实现完成，真实持久化验收待补/模型/Story 证据/两个链接 均 >= 1; git diff --exit-code 56cceb2 -- .../workspace-registry-v2.md exit 0"
        status: pass
    human_judgment: false
  - id: D4
    description: "文档证据等级口径与 no-op 决策语义完整性符合 D-02/D-05"
    requirement: REG-03
    verification: []
    human_judgment: true
    rationale: "证据等级未升级与决策记录语义完整性需人工阅读核对，自动化只能证明关键文本与链接存在"

duration: 36 min
completed: 2026-12-24
status: complete
---

# Phase 01 Plan 02: Registry 核心边界与真实持久化关口 Summary

**新建 no-op / 孤立 `expanded` key 独立决策记录，并校正阶段 1、阶段 2 与任务索引的状态、证据矩阵和真实持久化立即前置关口**

## Performance

- **Duration:** 36 min
- **Started:** 2026-12-24T13:00:43Z
- **Completed:** 2026-12-24T13:36:24Z
- **Tasks:** 3
- **Files modified:** 4（新建 1 + 修订 3）

## Accomplishments

- 新建 `01-decision-remove-noop-expanded.md`：标题为 `# 阶段 1 决策：移除 no-op 与孤立 expanded key`，逐字记录首次有效移除才设置 `removedAt`、清理自身 `expanded` key、报告 changed 并写入；其余重复移除、不可登记路径和无匹配记录（含孤立 key）全部完全 no-op；明确普通 `remove` 永不清理孤立 key、不新增清理 API/UI、孤立 key 清理列入 deferred，并说明正常使用影响与证据等级声明。
- 校正 `01-registry-core.md`：状态改为 `实现已落地；真实持久化验收待补（立即关口）`；移除/折叠范围按 no-op 语义更新并链接决策记录；新增 `## 证据矩阵`（四列表格 + 三类证据声明）覆盖构建/检查、模型/Story 与待补真实宿主项；更新 `No-op guard` 验证入口；保留全部既有验证记录原证据等级，重新运行五项命令并记录实际结果与 `11 个操作触发器` / `4 个场景`。
- 校正 `02-workspaces-navigation.md`：保留状态行 `实现完成，live 验收待补` 与全部既有验证记录并标注证据类别；新增 `## 立即前置关口`，写明真实 native SQLite、Web localStorage、server scope 隔离与无变化不写是继续阶段 3 或新增 Registry UI 前的立即前置关口，整理 5 项 live 验收清单并保留既有 `tables-check`/`private-strings` 说明。
- 校正 `README.md`：阶段 1 状态改为 `实现完成，真实持久化验收待补`，新增证据等级与立即前置关口说明，链接决策记录与真实宿主基线记录；其余阶段行与执行规则未改动。
- 原行为基线 `workspace-registry-v2.md` 相对 `56cceb2` 保持不变。

## Task Commits

Each task was committed atomically:

1. **Task 1: 新建阶段 1 决策记录 01-decision-remove-noop-expanded.md** - `9ab720c012` (docs)
2. **Task 2: 校正 01-registry-core.md 状态、证据矩阵与验证记录** - `ad5d2370fd` (docs)
3. **Task 3: 校正 02-workspaces-navigation.md 与 README.md 的立即关口与证据等级** - `0a57be9b0c` (docs)

**Plan metadata:** 见本次 docs commit

## Files Created/Modified

- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md`（新建）- 独立阶段决策记录
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md` - 阶段 1 状态、no-op 语义、证据矩阵与验证记录
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md` - 立即前置关口与 5 项 live 验收
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md` - 阶段 1 状态与证据等级说明

## Decisions Made

- 证据类别严格分开（`模型/Story 证据`、`构建/检查证据`、`真实宿主证据`），既有记录只标注类别、不升级为重启或持久化证明。
- 原行为基线 `workspace-registry-v2.md` 不修改；行为澄清放入独立决策记录，符合 README 规则 7。
- 无匹配目录移除触发器在文档中按实际实现记为 `g`（Rune playground 保留 `j`/`k` 给故事导航），并注明原拟 `k`。

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] 验证入口触发器键位按实际实现记录为 `g`**
- **Found during:** Task 2（校正 `01-registry-core.md` 验证入口）
- **Issue:** 计划文本提到 `t`/`b`/`k`/`x` 触发器，但 01-01 已因 Rune playground 保留 `j`/`k` 将无匹配目录移除触发器改为 `g`；若文档写 `k` 会与实际 Story 不符。
- **Fix:** 文档按实际实现记录 `t`/`b`/`g`/`x`，并注明「原拟 `k`；Rune playground 保留 `j`/`k` 给故事导航，改用 `g`」。
- **Files modified:** `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md`
- **Verification:** `--list-stories` exit 0 且列出三个触发器标签；`rg -c -F` 验收检查通过。
- **Committed in:** `ad5d2370fd` (Task 2 commit)

---

**Total deviations:** 1 auto-fixed (1 bug)
**Impact on plan:** 仅修正文档以反映已落地 Story 的实际键位，语义、证据等级与范围未变。

## Issues Encountered

- `gsd_run` 未加入 Windows PATH，改用 `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs` 调用等价 GSD 命令。
- 既有 ledger `.git/gsd-plan-head-before-01-02` 保存了另一分支的陈旧 base（非当前 HEAD 祖先），在首个提交前按当前 HEAD `266cdc5b8c79cd7959a8c812fff586de7552aa91` 重新捕获，以使 `commits` 实测准确。
- `pwsh scripts/web.ps1 -Check` 在后台完成（exit 0），输出 `web clock: 2026 files in 60 crates, no std::time::Instant or SystemTime::now`。

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- REG-03 文档状态、证据等级与决策记录已闭合；`01-live-persistence-baseline.md` 已被阶段 1/2 文档与 README 引用。
- 真实宿主证据（REG-04～REG-07）仍待 `01-live-persistence-baseline.md` 人工验收填写并确认；确认前不计为通过。

---

## Self-Check: PASSED

- 四份文档存在：`01-decision-remove-noop-expanded.md`、`01-registry-core.md`、`02-workspaces-navigation.md`、`README.md`。
- 三个任务提交 `9ab720c012`、`ad5d2370fd`、`0a57be9b0c` 均为当前 HEAD 祖先；`plan_head_before`/`plan_head_after` 与实测一致（`commits: 3`）。
- `git diff --exit-code 56cceb2 -- docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md` 退出 0。
- 五项构建/检查命令均退出 0（`cargo build -p opencode-desktop`、feature crate clippy、`--list-stories`、`pwsh scripts/web.ps1 -Check`、`node scripts/guardrails/arch-check.mjs`）。
- 各 `rg -c -F` 验收检查均 >= 1。

---
*Phase: 01-registry-core-boundary-persistence-gate*
*Completed: 2026-12-24*
