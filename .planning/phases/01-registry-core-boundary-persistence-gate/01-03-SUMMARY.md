---
phase: 01-registry-core-boundary-persistence-gate
plan: 03
subsystem: desktop-registry-persistence-baseline
tags: [docs, rune, sqlite, localstorage, persistence-baseline, human-acceptance, reg-04, reg-07]

requires:
  - plan: 01-01
    provides: "严格 no-op remove 语义与 No-op guard Story；本基线记录的存储键与写回路径按其保持不变"
provides:
  - "新基线记录 docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md"
  - "隔离 RUNE_DIRS_ROOT 中性路径、native SQLite state 行检查 SQL 与 Web localStorage 键规范"
  - "写回/flush 规则与可滚动列表设置（临时登记 N 条目录使侧栏列表溢出可滚动）"
  - "Native 全流程重启（REG-04）人工验收步骤、观察表与 human-check"
  - "Native 无变化不写（REG-07）前后观察表、判定规则与 human-check"
affects: [01-04 Web/server-scope baseline, Phase 2+ real persistence gate]

actuals:
  tokens: 2025
  tasks: 3
  commits: 3
  plan_head_before: 1470138c93117f308229fdde78ce2b9c52785756
  plan_head_after: b98e7691a7c331fab2c08fa648c87a82509563f3

tech-stack:
  added: []
  patterns:
    - "真实宿主证据与模型/Story 证据、构建/检查证据分档记录，不互相升级"
    - "SQLite state 行用 hex(key) 辨认 SCOPE_SEPARATOR NUL 分隔的 scope key"
    - "可滚动验收前置：先临时登记 N 条中性目录使 workspaces-list 溢出侧栏视口"

key-files:
  created:
    - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
  modified: []

key-decisions:
  - "基线记录仅承载真实宿主证据（待人工验收填写），不升级既有模型/Story 与构建/检查证据"
  - "隔离环境使用用户 profile 之外的中性 RUNE_DIRS_ROOT scratch 路径，不得记录个人绝对路径、用户名、hostname、真实 session ID 或凭据"
  - "Native 检查固定 name='opencode.global.dat'、local key='workspace-registry.v1'、远端 key='<scope>' || char(0) || 'workspace-registry.v1'，对应 lib.rs::storage_key 与 SCOPE_SEPARATOR"
  - "仅登记两条目录不会溢出侧栏列表；涉及滚动的验收必须先按可滚动列表设置临时登记 N 条中性目录，无重复检查覆盖全部 2 + N 条"
  - "REG-04/REG-07 观察表在人工验收确认前保持「待人工验收填写」，不得以空表或占位文案充当已通过"

patterns-established:
  - "真实持久化基线记录：环境/键/写回规范 + 分 REG 的人工验收步骤 + 观察表 + human-check"
  - "无变化不写检查：先等前次真实写入 settle 记录 updated_at 与 value，再执行无变化操作并对比同一 state 行"

requirements-completed: [REG-04, REG-07]

coverage:
  - id: D1
    description: "新建真实宿主持久化基线记录：证据等级声明、隔离 RUNE_DIRS_ROOT 环境、SQLite/localStorage 键与检查 SQL、写回/flush 规则、可滚动列表设置与观察规则"
    requirement: REG-04
    verification:
      - kind: other
        ref: "cd packages/desktop && cargo build -p opencode-desktop (exit 0); rg -c -F checks for 真实宿主证据/RUNE_DIRS_ROOT/storage_key/SCOPE_SEPARATOR/立即前置关口/opencode.global.dat:workspace-registry.v1/SELECT name, hex(key) 均 >= 1"
        status: pass
    human_judgment: false
  - id: D2
    description: "Native 全流程重启（REG-04）人工验收步骤、观察配置记录、观察表与 human-check"
    requirement: REG-04
    verification: []
    human_judgment: true
    rationale: "真实桌面窗口交互、完全退出写回与 SQLite 持久化无法由 executor 自动驱动（packages/desktop 无自动化测试与 live UI harness）；观察值须由 attended 宿主人工验收填写并确认后 REG-04 才算通过"
  - id: D3
    description: "Native 无变化不写（REG-07）人工验收步骤、前后 updated_at/value 观察表、判定规则与 human-check"
    requirement: REG-07
    verification: []
    human_judgment: true
    rationale: "无变化操作需在真实宿主 write-behind settle 后对比同一 SQLite state 行的 updated_at 与 value；无 live harness 可自动驱动，观察值须由人工验收填写并确认后 REG-07 才算通过"

duration: 5 min
completed: 2026-12-24
status: complete
---

# Phase 01 Plan 03: Registry 核心边界与真实持久化关口 Summary

**建立真实 native 宿主 SQLite 持久化基线记录：固定隔离 `RUNE_DIRS_ROOT` 环境、存储键与写回检查规范，并落成 REG-04 全流程重启与 REG-07 无变化不写的人工验收观察表**

## Performance

- **Duration:** 5 min
- **Started:** 2026-12-24T12:23:04Z
- **Completed:** 2026-12-24T12:28:12Z
- **Tasks:** 3
- **Files modified:** 1（新建）

## Accomplishments

- 新建 `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md`，声明 `**证据等级：真实宿主证据（待人工验收填写）**`，明确用于关闭阶段 2 的 `立即前置关口`，且不升级既有 `模型/Story 证据` / `构建/检查证据` 与不修改原基线 `workspace-registry-v2.md`。
- 固定隔离环境与检查规范：用户 profile 之外的 `RUNE_DIRS_ROOT` 中性 scratch 路径（如 `D:\rune-verify\scratch`、`folder-a`、`folder-b`）；native 数据库 `<data>/opencode.sqlite`；`state(name, key, value, updated_at)` 行 `name='opencode.global.dat'`、local `key='workspace-registry.v1'`、远端 `key='<scope>' || char(0) || 'workspace-registry.v1'`（对应 `lib.rs::storage_key` 与 `SCOPE_SEPARATOR`）；SQL `SELECT name, hex(key) AS key_hex, key, value, updated_at FROM state WHERE name='opencode.global.dat';`；Web localStorage 键 `opencode.global.dat:workspace-registry.v1` 与 `opencode.global.dat:<scope>\u0000workspace-registry.v1`；write-behind ~2s 与 native 正常退出 / Web `pagehide`/`visibilitychange` flush 规则。
- 新增 `### 可滚动列表设置`：仅登记两条目标目录不会溢出 `workspaces-list`、`scrollTop` 保持 0；要求先在隔离 scratch 预创建并临时登记 N 条中性目录（如 `scroll-01`…`scroll-N`，N 约 20–40 以实际溢出为准）使列表可滚动，记录 N 与临时目录名单，临时行保持不动，无重复检查覆盖全部 `2 + N` 条登记目录，滚动观察必须记录由存储文档读出的非零 `scrollTop` 及重启后同值恢复。
- 追加 `## Native 全流程重启（REG-04）`：使用现有阶段 2 侧栏 `Add local folder` 登记两目标目录并重复登记一次、本地重命名、移除后重新登记、拖拽排序、滚动非零偏移、正常完全退出、检查 SQLite `state` 行、同环境重启核对；含观察配置记录表、`检查项 | 退出前观察 | 重启后观察 | 验收状态 | 结论` 观察表与 `<human-check>`。
- 追加 `## Native 无变化不写（REG-07）`：在稳定边界偏移记录基线 `updated_at` 与 `value` 摘要，依次执行重复登记可见目录、空/未变化重命名、未改变顺序拖拽、未改变值滚动提交（含「未触发同值滚动提交」如实记录），再次 settle 后确认同一行完全一致；含 `无变化操作 | 操作前 updated_at | 操作后 updated_at | 操作前 value 摘要 | 操作后 value 摘要 | 验收状态 | 是否写入` 观察表、写入缺陷判定规则与 `<human-check>`。
- 所有未执行的人工验收项明确标为「未执行（待人工验收）」并写明原因（无 live UI harness，executor 无法驱动真实窗口），观察值留作「待人工验收填写」，未伪造；人工验收确认前 REG-04/REG-07 不计为通过。

## Task Commits

Each task was committed atomically:

1. **Task 1: 新建真实宿主持久化基线记录并固定隔离环境与存储检查规范** - `a265a43aac` (docs)
2. **Task 2: 记录 Native 全流程重启（REG-04）人工验收步骤与观察表** - `064e497e46` (docs)
3. **Task 3: 记录 Native 无变化不写（REG-07）人工验收步骤与前后观察表** - `b98e7691a7` (docs)

**Plan metadata:** 本次 docs commit（SUMMARY/STATE/ROADMAP/REQUIREMENTS）

## Files Created/Modified

- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md`（新建，148 行，UTF-8 无 BOM / LF）- 阶段 1 真实宿主持久化基线记录：环境与存储检查规范、`### 可滚动列表设置`、`## Native 全流程重启（REG-04）`、`## Native 无变化不写（REG-07）` 与观察表。

## Decisions Made

- 证据等级只标注为 `真实宿主证据（待人工验收填写）`；不升级既有 Story/构建/检查记录等级，也不以其填充真实宿主证据。
- 记录路径统一相对 `RUNE_DIRS_ROOT` 或脱敏；不写个人绝对路径、用户名、hostname、真实 session ID 或凭据。
- 滚动相关验收的前置条件明确为「列表真实溢出可滚动」，并把 N 条临时滚动行与两条目标记录的核对范围分开，无重复检查覆盖全部 `2 + N` 条。
- REG-04/REG-07 的人工验收在人工确认前保持未通过口径，避免以占位表或 Story/构建证据冒充已通过。

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

- 无阻塞。唯一需注意：本任务是纯文档基线，executor 无法驱动真实桌面/浏览器宿主；已在记录中如实标记「未执行（待人工验收）」与阻塞原因，待 end-of-phase 人工验收填写实际观察值后再确认 REG-04/REG-07。
- 既有 `state` ledger 文件 `gsd-plan-head-before-01-03` 记录的旧 base 不在当前分支历史上（来自其它分支的陈旧值），按本计划首个提交前的 `HEAD` 重新捕获为 `1470138c93117f308229fdde78ce2b9c52785756`，以便 `commits` 实测为 3。

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- 阶段 2 的 `立即前置关口` 的记录结构与人工验收步骤已就绪；`01-04` 可继续在同一文件追加 Web 与 server scope 基线章节。
- REG-04/REG-07 仍需 attended 宿主人工验收填写观察表并确认；确认前不计通过。既有 `模型/Story 证据` 与 `构建/检查证据` 等级保持不变。

---

## Self-Check: PASSED

- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md` 存在并已提交。
- 提交 `a265a43aac`、`064e497e46`、`b98e7691a7` 均为当前 HEAD 祖先；`plan_head_before`/`plan_head_after` 与实测一致（`commits: 3`）。
- `cd packages/desktop && cargo build -p opencode-desktop` 通过（exit 0）；各 `rg -c -F` 验收检查均 >= 1。
