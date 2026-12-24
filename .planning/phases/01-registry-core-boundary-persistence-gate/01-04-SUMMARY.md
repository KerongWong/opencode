---
phase: 01-registry-core-boundary-persistence-gate
plan: 04
subsystem: desktop-registry-persistence-baseline
tags: [docs, rune, localstorage, server-scope, persistence-baseline, human-acceptance, reg-05, reg-06, reg-07]

requires:
  - plan: 01-01
    provides: "严格 no-op remove 语义与 No-op guard Story；本记录 Web/scope 章节按其保持不变"
  - plan: 01-03
    provides: "01-live-persistence-baseline.md 的隔离环境、SQLite/localStorage 键检查、可滚动列表设置与 Native 章节"
provides:
  - "01-live-persistence-baseline.md 追加 Web 全流程恢复（REG-05）章节、观察表与 human-check"
  - "01-live-persistence-baseline.md 追加 Web 无变化不写（REG-07 Web 侧）章节、观察表与 human-check"
  - "01-live-persistence-baseline.md 追加真实 server scope 隔离（REG-06）章节、观察表与 human-check"
  - "01-live-persistence-baseline.md 追加覆盖 REG-04～REG-07 的验收结论表"
affects: [Phase 2+ real persistence gate, end-of-phase human acceptance]

actuals:
  tokens: 2784
  tasks: 2
  commits: 2
  plan_head_before: 80dbd640d7a02bc6dce7eb5b3835fd3ea5cc9d0e
  plan_head_after: 1379ea807d386433fbbaface7f073924a125d6e0

tech-stack:
  added: []
  patterns:
    - "真实宿主 Web/scope 基线沿用基线记录既有证据等级声明与人工验收填写口径"
    - "Web localStorage 键为 opencode.global.dat:workspace-registry.v1，远端 scope 为 <scope> NUL 分隔键"
    - "两个真实 server scope 须为 local + distinct 非本地 ServerKey，禁止两个 local/sidecar 端点"

key-files:
  created: []
  modified:
    - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md

key-decisions:
  - "Web 章节要求 served Web 构建（pwsh scripts/web.ps1）；缺少 wasm-bindgen-cli 等无法 served 时记录阻塞并保持未执行，不以 web.ps1 -Check 证据替代真实宿主恢复"
  - "Web 无变化不写沿用稳定边界偏移与 write-behind settle/pagehide/visibilitychange flush 规则，四种操作前后比较同一 localStorage 值逐字节一致"
  - "REG-06 明确一个 local scope 加一个 distinct 非本地 ServerKey（优先 loopback 不同端口或脱敏 <second-server-scope>），不得用两个 local/sidecar 端点"
  - "所有观察值保持待人工验收填写，人工验收确认前 REG-05/REG-06/REG-07 不得计为通过；不升级既有模型/Story 与构建/检查证据等级"
  - "expanded 跨 server 隔离留待阶段 5 首个真实折叠入口核对，本阶段不新增折叠 UI"

patterns-established:
  - "真实宿主基线记录追加章节：步骤 + 观察配置记录 + 观察表（含验收状态列）+ human-check"
  - "验收结论表以需求 -> 证据等级 -> 验收状态 -> 记录位置汇总 REG-04～REG-07"

requirements-completed: [REG-05, REG-06, REG-07]

coverage:
  - id: D1
    description: "追加 Web 全流程恢复（REG-05）章节、观察表与 human-check"
    requirement: REG-05
    verification:
      - kind: other
        ref: "cd packages/desktop && pwsh scripts/web.ps1 -Check (exit 0); rg -c -F '## Web 全流程恢复（REG-05）' / 'opencode.global.dat:workspace-registry.v1' 均 >= 1"
        status: pass
    human_judgment: false
  - id: D2
    description: "Web 真实宿主恢复（重载/重开 localStorage 文档与界面、非零 scrollTop）的人工验收观察"
    requirement: REG-05
    verification: []
    human_judgment: true
    rationale: "真实浏览器 WebGPU 宿主与 localStorage 重载/flush 无法由 executor 自动驱动；观察值须由 attended 宿主人工验收填写确认后才计通过"
  - id: D3
    description: "追加真实 server scope 隔离（REG-06）与验收结论章节、观察表与 human-check"
    requirement: REG-06
    verification:
      - kind: other
        ref: "rg -c -F '## 真实 server scope 隔离（REG-06）' / '## 验收结论' / 'REG-04' / 'non-local' / 'NUL' 均 >= 1"
        status: pass
    human_judgment: false
  - id: D4
    description: "两个真实 server scope（local + distinct 非本地 ServerKey）隔离与各自恢复的人工验收观察"
    requirement: REG-06
    verification: []
    human_judgment: true
    rationale: "需要第二个真实非本地 server 身份与 attended scope 切换；两个 local 端点共享 local scope，无法由静态检查或 Story 代替"
  - id: D5
    description: "追加 Web 无变化不写（REG-07 Web 侧）章节、四种操作前后观察表与 human-check"
    requirement: REG-07
    verification:
      - kind: other
        ref: "rg -c -F '## Web 无变化不写（REG-07）' / 'pagehide' / 'visibilitychange' 均 >= 1"
        status: pass
    human_judgment: false
  - id: D6
    description: "Web 无变化操作前后 localStorage 值逐字节一致的人工验收观察"
    requirement: REG-07
    verification: []
    human_judgment: true
    rationale: "需真实 Web 宿主无变化操作与 write-behind settle/pagehide/visibilitychange flush 前后对比；无自动化 live harness"

duration: 3 min
completed: 2026-12-24
status: complete
---

# Phase 01 Plan 04: Registry 核心边界与真实持久化关口 Summary

**追加 Web 全流程恢复、Web 无变化不写与真实 server scope 隔离章节，并在基线记录汇总 REG-04～REG-07 验收结论表**

## Performance

- **Duration:** 3 min
- **Started:** 2026-12-24T13:41:07Z
- **Completed:** 2026-12-24T13:44:05Z
- **Tasks:** 2
- **Files modified:** 1（追加 174 行，既有 Native 章节未改动）

## Accomplishments

- 追加 `## Web 全流程恢复（REG-05）`：说明 `packages/desktop` 的 served Web 启动方式 `pwsh scripts/web.ps1`（缺少 `wasm-bindgen-cli` 等无法 served 时记录阻塞原因且保持未执行）；要求先按 `### 可滚动列表设置` 临时登记 N 条中性目录并记录 N 与名单，使列表溢出可滚动，再登记两个目标目录并重复登记一次、本地重命名、移除后重新登记、拖拽排序，并滚动到非零偏移；等待 write-behind settle 或触发 `pagehide`/`visibilitychange` flush 后检查 `localStorage` 的 `opencode.global.dat:workspace-registry.v1`，重载/重开后核对文档与界面（含非零 `scrollTop` 同值恢复与全部 `2 + N` 条目录无重复）。含观察配置记录、观察表（含 `验收状态` 列）与 `<human-check>`。
- 追加 `## Web 无变化不写（REG-07）`：在稳定边界偏移处记录 `opencode.global.dat:workspace-registry.v1` 的值摘要，依次执行重复登记可见目录、空/未变化重命名、未改变顺序拖拽、未改变值滚动提交（如实记录同值提交是否观察到），再次 settle/flush 后确认同一 localStorage 值逐字节一致。含观察表（含 `验收状态` 列）、判定规则与 `<human-check>`。
- 追加 `## 真实 server scope 隔离（REG-06）`：明确一个 `ServerScope::LOCAL`（native `workspace-registry.v1` / Web `opencode.global.dat:workspace-registry.v1`）加一个 distinct 非本地 `ServerKey`（优先 loopback 不同端口，远端/tailnet 脱敏为 `<second-server-scope>`），**禁止两个 local/sidecar 端点**（`ServerScope::from_key` 均映射 `"local"`）；说明 NUL 分隔 key 规则与 `SCOPE_SEPARATOR`；要求两个 scope 各自按 `### 可滚动列表设置` 临时登记 N_local / N_nonlocal 并记录名单，来回切换核对记录/标题/顺序/非零 `scrollTop` 互不共享、各自恢复且各 scope 全部 `2 + N` 条目录无重复；注明 `expanded` 跨 server 隔离留待阶段 5 首个真实折叠入口。含观察配置记录、观察表（含 `是否共享` 与 `验收状态` 列）与 `<human-check>`。
- 追加 `## 验收结论`：以 `需求 | 证据等级 | 验收状态 | 记录位置` 表列出 `REG-04`、`REG-05`、`REG-06`、`REG-07`，均指向本记录对应章节并标注真实宿主证据，明确不升级既有 `模型/Story 证据` 与 `构建/检查证据`，人工验收确认前不将任何需求标记通过。含 `<human-check>`。
- 所有未执行项如实标记「未执行（待人工验收）」与「待人工验收填写」，未伪造观察值；既有 Native 章节与证据等级未改动，原行为基线 `workspace-registry-v2.md` 未修改。

## Task Commits

Each task was committed atomically:

1. **Task 1: 追加 Web 全流程恢复（REG-05）与 Web 无变化不写（REG-07）章节** - `f307bdcce1` (docs)
2. **Task 2: 追加真实 server scope 隔离（REG-06）与验收结论** - `1379ea807d` (docs)

**Plan metadata:** 本次 docs commit（SUMMARY/STATE/ROADMAP/REQUIREMENTS）

## Files Created/Modified

- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md`（修改，追加 174 行）- 新增 `## Web 全流程恢复（REG-05）`、`## Web 无变化不写（REG-07）`、`## 真实 server scope 隔离（REG-06）`、`## 验收结论` 及各自观察表与 `<human-check>`。

## Decisions Made

- Web 基线以 served Web 构建（`pwsh scripts/web.ps1`）为入口；`web.ps1 -Check` 只属构建/检查证据，不能替代真实宿主恢复证据。
- 无变化不写沿用同一稳定边界偏移与 write-behind/flush 规则，前后读取同一 localStorage 键值逐字节对比。
- REG-06 必须以 distinct 非本地 `ServerKey` 作为第二个真实 scope，并显式禁止两个 local/sidecar 端点冒充隔离。
- 所有观察值与 `验收状态` 留待 attended 宿主人工验收填写确认，确认前 REG-05/REG-06/REG-07 不计通过。
- `expanded` 跨 server 隔离留待阶段 5 首个真实折叠入口，本阶段不新增折叠或维护 UI。

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

- 既有 `.git/gsd-plan-head-before-01-04` 记录了另一分支的陈旧 base `618fbc206c`（非当前 HEAD 祖先）；按本计划首个提交前的 `HEAD` 重新捕获为 `80dbd640d7a02bc6dce7eb5b3835fd3ea5cc9d0e`，以便 `commits` 实测为 2。
- `pwsh scripts/web.ps1 -Check` 通过（exit 0，输出 `web clock: 2026 files in 60 crates, no std::time::Instant or SystemTime::now`）；存在既有编译 warning，与本计划文档变更无关。
- 真实浏览器 served Web 与第二个真实非本地 server 的人工验收无法由 executor 自动执行；文档已如实标记未执行（待人工验收）并写明原因与阻塞处理口径。
- `gsd_run` 未加入 Windows PATH，改用 `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs` 调用等价 GSD 命令。

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- `01-live-persistence-baseline.md` 已覆盖 REG-04～REG-07 四个真实宿主证据章节（Native 全流程重启、Web 全流程恢复、真实 server scope 隔离、Native/Web 无变化不写）及验收结论表，等待 end-of-phase attended 宿主人工验收填写实际观察值并确认；确认前不计通过。
- 原行为基线 `workspace-registry-v2.md` 未修改；既有 `模型/Story 证据` 与 `构建/检查证据` 等级未升级。

---

## Self-Check: PASSED

- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md` 存在并包含四个新增章节。
- 提交 `f307bdcce1`、`1379ea807d` 均为当前 HEAD 祖先；`plan_head_before`/`plan_head_after` 与实测一致（`commits: 2`）。
- `cd packages/desktop && pwsh scripts/web.ps1 -Check` 退出 0；`rg -c -F` 验收检查均 >= 1。
