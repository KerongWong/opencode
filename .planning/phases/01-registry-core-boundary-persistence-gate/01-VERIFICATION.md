---
phase: 01-registry-core-boundary-persistence-gate
verified: 2026-12-24T16:13:19Z
status: human_needed
score: 14/19 must-haves verified
covered_files:
  - .planning/phases/01-registry-core-boundary-persistence-gate/01-01-PLAN.md
  - .planning/phases/01-registry-core-boundary-persistence-gate/01-01-SUMMARY.md
  - .planning/phases/01-registry-core-boundary-persistence-gate/01-02-PLAN.md
  - .planning/phases/01-registry-core-boundary-persistence-gate/01-02-SUMMARY.md
  - .planning/phases/01-registry-core-boundary-persistence-gate/01-03-PLAN.md
  - .planning/phases/01-registry-core-boundary-persistence-gate/01-03-SUMMARY.md
  - .planning/phases/01-registry-core-boundary-persistence-gate/01-04-PLAN.md
  - .planning/phases/01-registry-core-boundary-persistence-gate/01-04-SUMMARY.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md
  - docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md
  - packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs
  - packages/desktop/apps/desktop/src/workspace/registry.rs
  - packages/desktop/features/workspace-registry/Cargo.toml
  - packages/desktop/features/workspace-registry/src/lib.rs
  - packages/desktop/features/workspace-registry/src/model.rs
  - packages/desktop/features/workspace-registry/src/path.rs
covered_digest: "v4:sha256:ba991810dd55d472282f9cb3023dadf1b7cc0925a325dd1fc87e9cba19f3b19d"
behavior_unverified: 5
overrides_applied: 0
re_verification:
  previous_status: human_needed
  previous_score: 14/19
  gaps_closed: []
  gaps_remaining: []
  regressions: []
deferred:
  - truth: "expanded 的真实折叠写入、折叠删除、移除清理、跨 server 隔离及孤立 key 组合的真实验收"
    addressed_in: "Phase 4"
    evidence: "ROADMAP Phase 4 成功标准 5：首个真实折叠写入入口接入时，真实宿主验证展开写入、折叠删除、移除清理、跨 server 隔离以及孤立 key 组合下的完全 no-op；01-02/01-04 文档亦明确本阶段不新增折叠或维护 UI"
  - truth: "孤立 expanded key 的独立清理/维护入口"
    addressed_in: "未排期（Deferred，未来另行设计）"
    evidence: "01-decision-remove-noop-expanded.md:30 与 01-CONTEXT.md Deferred Ideas 明确不混入普通 remove"
behavior_unverified_items:
  - truth: "真实 native 桌面宿主完成阶段 2 入口操作后完全退出重启，标题、原顺序/恢复顺序、拖拽排序结果与非零 scrollTop 保持且全部 2 + N 条记录无重复（REG-04）"
    test: "按 01-live-persistence-baseline.md 的 Native 全流程重启（REG-04）与可滚动列表设置在隔离 RUNE_DIRS_ROOT 启动真实 native 宿主，临时登记 N 条目录与两条目标目录，重复登记、重命名、移除恢复、拖拽排序、滚动到非零偏移，完全退出后查 SQLite state 行并重启核对"
    expected: "重启后两条目标记录标题、原始/恢复顺序、排序结果、非零 scrollTop 与退出前一致，2 + N 条登记目录无重复；观察表填写人工确认的实际值"
    why_human: "packages/desktop 无自动化测试与 live UI harness，真实桌面窗口交互、完全退出 flush 与 SQLite 重启恢复无法由 verifier 自动执行"
  - truth: "真实 native 宿主在稳定边界偏移执行重复登记可见目录、空或未变化重命名、未改变顺序拖拽、未改变值滚动提交后，opencode.sqlite state 行 updated_at 与 value 保持不变（REG-07 Native）"
    test: "在隔离 RUNE_DIRS_ROOT 的真实 native 宿主建立可滚动列表并滚到边界偏移，等 write-behind settle 后记录 state 行 updated_at 与 value，执行四种无变化操作，再次退出/等待 settle 后对比同一行"
    expected: "四项操作前后 updated_at 与 value 完全一致，无真实存储写入；观察表填写人工确认的实际值"
    why_human: "需要真实宿主无变化操作、write-behind settle/退出 flush 与 SQLite 行前后对比，无法自动驱动"
  - truth: "真实 Web 宿主在可滚动列表完成同组操作并滚动到非零偏移后重载/重开页面，从 localStorage 的 opencode.global.dat:workspace-registry.v1 恢复 workspace-registry.v1 文档与界面状态（REG-05）"
    test: "在 packages/desktop 以 pwsh scripts/web.ps1 served Web 构建打开真实浏览器，按可滚动列表设置登记 N 条目录与两条目标目录并完成重复登记、重命名、移除恢复、拖拽排序、滚动到非零偏移，等待 settle 或触发 pagehide/visibilitychange flush，检查 localStorage 后重载/重开页面"
    expected: "重载/重开后 localStorage 文档与界面状态（含两条目标记录标题、顺序、非零 scrollTop 与 2 + N 条无重复目录）完整恢复；观察表填写人工确认的实际值"
    why_human: "真实浏览器 WebGPU 宿主与 localStorage reload/flush 无法由 verifier 自动驱动，缺少 served Web live harness"
  - truth: "真实 Web 宿主在稳定边界偏移执行四种无变化操作前后，localStorage 的 opencode.global.dat:workspace-registry.v1 值逐字节一致（REG-07 Web）"
    test: "在 served Web 真实浏览器宿主建立可滚动列表并滚到稳定边界偏移，记录 localStorage 值，执行重复登记可见目录、空/未变化重命名、未改变顺序拖拽、未改变值滚动提交，再次 settle/flush 后重读同一键值"
    expected: "四项无变化操作前后同一 localStorage 值逐字节完全一致；观察表填写人工确认的实际值"
    why_human: "真实浏览器宿主无变化操作与写回 coalesce/pagehide flush 前后对比无法由 verifier 自动执行"
  - truth: "两个真实 server scope（一个 local 与一个 distinct 非本地 ServerKey）来回切换后，各自只读写自己的 Registry 文档，记录、标题、顺序、非零 scrollTop 互不共享并各自恢复（REG-06）"
    test: "准备与 local 不同的真实非本地 server（禁止两个 local/sidecar 端点），在两个 scope 各按可滚动列表设置登记目录并执行阶段 2 写入与滚动，切换后分别检查 native 两行 state 或 Web 两个 scope localStorage 键及界面恢复"
    expected: "两个 scope 的记录、标题、顺序、非零 scrollTop 互不共享，切回各自恢复且各自 2 + N 条目录唯一无重复；对比表填写人工确认的实际值"
    why_human: "需要第二个真实非本地 server 身份与 attended scope 切换；两个 local 端点共享 local scope 无法证明隔离"
human_verification:
  - test: "REG-04 Native 全流程重启：按 01-live-persistence-baseline.md 的 Native 全流程重启（REG-04）与可滚动列表设置，在隔离 RUNE_DIRS_ROOT 的真实 native 桌面宿主临时登记 N 条目录使列表溢出可滚动，再登记两目标目录并重复登记一次、本地重命名、移除后重新登记、拖拽排序，滚动到非零偏移，正常完全退出后查询 <RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite 的 state 行（确认 value JSON 中 scrollTop > 0），再在同环境重启核对界面与文档。"
    expected: "重启后两条目标记录标题、原始顺序与恢复顺序、排序结果及非零 scrollTop 与退出前一致，全部 2 + N 条登记目录无重复记录；观察表填入人工验收确认的实际观察值后标记通过。"
    why_human: "真实桌面窗口交互、完全退出写回与 SQLite 持久化无法自动驱动；packages/desktop 无自动化测试与 live UI harness。"
  - test: "REG-07 Native 无变化不写：在隔离 RUNE_DIRS_ROOT 的真实 native 宿主建立可滚动列表并滚到一端稳定边界偏移，等前次真实写入 settle 后记录 state 行 updated_at 与 value，再执行重复登记可见目录、空或未变化重命名、未改变顺序拖拽、未改变值滚动提交（边界外继续滚动产生同值提交），正常退出/等待 settle 后重查同一行。"
    expected: "四种无变化操作后 state 行 updated_at 与 value 与操作前完全一致，无真实存储写入；观察表填入人工验收确认的实际观察值后标记通过。"
    why_human: "需真实宿主无变化操作与 SQLite 行前后对比，且必须在 write-behind 稳定后观察；无 live UI harness。"
  - test: "REG-05 Web 全流程恢复：在 packages/desktop 用 pwsh scripts/web.ps1 启动 served Web 构建（缺 wasm-bindgen-cli 等无法 served 时如实记录阻塞），在真实浏览器 Web 宿主按可滚动列表设置临时登记 N 条中性目录使列表溢出可滚动，再登记两目标目录并重复登记一次、本地重命名、移除后重新登记、拖拽排序并滚动到非零偏移，等待写回或触发关闭/重载 flush，检查 localStorage 的 opencode.global.dat:workspace-registry.v1（确认 scrollTop > 0），再重载或重开页面核对文档与界面恢复。"
    expected: "重载/重开后 workspace-registry.v1 文档与界面状态（两条目标记录标题、原顺序/恢复顺序、排序结果、非零 scrollTop 同值恢复及全部 2 + N 条目录无重复）从 localStorage 完整恢复；观察表填入人工验收确认的实际观察值后标记通过。"
    why_human: "真实浏览器 WebGPU 宿主与 localStorage 重载/flush 无法由 verifier 自动驱动；无 served Web 自动化 live harness。"
  - test: "REG-07 Web 无变化不写：在 served Web 构建的真实浏览器宿主按可滚动列表设置建立可滚动列表并滚到稳定边界偏移，等待写回 settle 或触发 pagehide/visibilitychange flush 后记录 localStorage opencode.global.dat:workspace-registry.v1 的值，再执行重复登记可见目录、空/未变化重命名、未改变顺序拖拽、未改变值滚动提交（边界外继续滚动产生同值提交），再次 settle/flush 后重读同一值。"
    expected: "四项无变化操作前后同一 localStorage 值逐字节保持一致（无真实写入）；观察表填入人工验收确认的实际观察值后标记通过。"
    why_human: "需要真实浏览器 Web 宿主的无变化操作与 localStorage 值前后对比；写回 coalesce 与 pagehide/visibilitychange flush 无法自动驱动。"
  - test: "REG-06 真实 server scope 隔离：准备一个与 local 不同的真实非本地 server（distinct ServerKey，非第二个 local/sidecar），在两个真实 scope 各按可滚动列表设置临时登记 N 条目录使列表溢出可滚动，再分别登记目标目录并执行重命名、移除恢复、排序、滚动到非零偏移，来回切换后分别检查 native SQLite 两个 state 行（确认各自 scrollTop > 0）或 Web localStorage 两个 scope 键的文档，并核对界面恢复。"
    expected: "两个 scope 各自只读写自己的 Registry 文档；记录、标题、顺序、非零 scrollTop 互不共享；切回各 scope 后各自文档与界面恢复自身条目与非零 scrollTop，且各 scope 全部 2 + N 条登记目录无重复；对比表填入人工验收确认的实际观察值后标记通过。"
    why_human: "需要第二个真实非本地 server 身份与 attended scope 切换；两个 local 端点会共享 local scope，无法由静态检查或 Story 代替。"
  - test: "验收结论签核：人工阅读并核对 01-live-persistence-baseline.md 的 REG-04、REG-05、REG-06、REG-07 各章节步骤、观察表与验收结论表，确认每项观察值来自真实 attended 宿主并按各章节口径填写完整；同时确认 .planning/REQUIREMENTS.md 中 REG-04～REG-07 保持未勾选/Pending 直到人工确认，并决定是否同步修正 01-03/01-04 SUMMARY frontmatter 的 requirements-completed 标记。"
    expected: "四项真实宿主证据均有人工验收确认的实际观察值；未执行项如实标注阻塞原因；既有模型/Story 证据与构建/检查证据等级未被升级；REQUIREMENTS.md 状态与人工验收结论一致。"
    why_human: "验收结论需人工确认观察值真实、完整、证据等级未被升级；当前 REQUIREMENTS.md 已回退为 Pending，但 SUMMARY 元数据仍含 REG-04～07 完成声明。"
  - test: "Judgment-tier prohibitions 人工复核（12 项）：逐条核对 01-01/01-02/01-03/01-04 PLAN frontmatter 的 prohibitions（不修改官方项目状态与原基线、不清理孤立 expanded key/不新增清理 API/UI、不将 Story/构建/静态推理冒充真实持久化证明、不触碰真实用户 profile、不在 write-behind/flush 前宣称持久化、不用两个 local 端点冒充 server scope 隔离）。"
    expected: "12 项 must-NOT 均得到人工确认；LLM-judge 结论仅为非权威辅助意见，不视为已闭环。"
    why_human: "prohibitions 为 judgment-tier 验证；按 ADR-550 规则记录非权威 LLM-judge 结论并加 unverified-prohibition — human review recommended 标记，需人工复核确认。"
---

# Phase 01: Registry 核心边界与真实持久化关口 Verification Report

**Phase Goal:** 在继续阶段 3 或新增 Registry UI 之前，关闭 Registry 核心边界与真实持久化关口：校正阶段 1/2 文档与证据等级、确认并落实 no-op/孤立 `expanded` key 语义，并使用阶段 2 已有侧栏入口取得真实 native SQLite、Web localStorage、server scope 隔离与无变化不写存储的基线证据。
**Verified:** 2026-12-24T16:13:19Z
**Status:** human_needed
**Re-verification:** Yes — after code-review fixes（上一轮 `human_needed`，14/19；本轮复核 WR-01/WR-02 修复及其余改动）

## Code Review Fix Verification（复审）

| Finding | 状态 | 验证证据 |
| --- | --- | --- |
| WR-01：`remove` 只检查首个匹配记录（损坏文档重复目录键阻断可见记录移除） | ✓ FIXED | `f907d074d0` 修改 `packages/desktop/features/workspace-registry/src/model.rs:163-176`：`remove` 现在用 `self.entries.iter().position(\|entry\| entry.removed_at.is_none() && directory_key(&entry.directory, platform) == key)` 定位首个**可见**匹配记录；重复目录键文档中已移除首条不再阻断后续可见记录的有效移除。`registrable` 早退、无可见匹配早退、有效移除写 `removedAt` + `self.expanded.remove(&key);` 返回 `true` 均保留；WR-01 不再存在。`cargo build`/`cargo clippy` 通过 |
| WR-02：基线 SQLite 路径示例漏 `rune-opencode` 应用目录 | ✓ FIXED | `7420e7a09c` 修改 `01-live-persistence-baseline.md:14,86`：示例更正为 `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`，第 14 行补明设置 `RUNE_DIRS_ROOT` 后应用目录名固定 `rune-opencode`、不再附加 `.debug` 后缀 |
| IN-01：决策记录引用原基线非逐字原文 | ℹ️ OPEN（Info） | `01-decision-remove-noop-expanded.md:13,16` 仍为改述（`重复移除、找不到或不可登记目录，移除为 no-op` 等），非逐字引用；`01-REVIEW-DISPOSITION.md` 标为 open info，不在 critical_warning 修复范围。语义一致，不阻塞 must-have |
| UI-REVIEW #2：`x` 无可见行时留下陈旧 `Last changed: true` | ✓ FIXED | `a72eef58fb` 修改 `workspace_registry.rs:38-42`：无可见行时写入 `LAST_CHANGED.set(Some(false))` 后返回。本轮独立无头复跑：`x` 一次后 `Last changed: true` 且 `alpha` 被移除，再按 `x` 显示 `Last changed: false` |
| UI-REVIEW #3：UI-SPEC 触发键 `k` 与实现 `g` 漂移 | ✓ FIXED | `a72eef58fb` 提交 `01-UI-SPEC.md`；现 `:93,106,139` 均为 `g` 并注明 Rune 保留 `j`/`k` 给故事导航；与 `workspace_registry.rs:59` 及 `01-registry-core.md:54` 一致 |
| REQUIREMENTS.md 提前标记 REG-04～07 Complete | ✓ FIXED | `52fb8dd636` 将 `.planning/REQUIREMENTS.md:15-18` 改回 `[ ]`、Traceability `:103-106` 改为 `Pending`；`a881abd431` 写入 `01-UAT.md`（6 项全部 `[pending]`，status `testing`） |
| 既有依赖文件未纳入 Git 跟踪 | ⚠️ 仍存在（Warning） | `git status --short` 仍显示 `features/workspace-registry/{Cargo.toml,src/lib.rs,src/path.rs}`、`apps/desktop/src/workspace/registry.rs`、`apps/desktop/src/shell/view/sidebar/workspaces/`、`apps/desktop/src/stories/shell/workspaces.rs` 为 `??`；工作区可构建，但干净 checkout HEAD 缺这些依赖。非本阶段 PLAN artifact 缺失，按 Warning 保留 |

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
| --- | --- | --- | --- |
| 1 | Registry 纯模型保持在 `opencode-feature-workspace-registry` 独立边界内，经 `lib.rs` 薄 adapter、`ServerScope` 与存储层接入，不修改官方项目状态（REG-01） | ✓ VERIFIED | `features/workspace-registry/src/{model,lib,path}.rs` 存在；`lib.rs` 定义 `WorkspaceRegistryHost`、`storage_key`、`load`、`mutate`，使用 `ServerScope`/`SCOPE_SEPARATOR` 与 `opencode_platform::storage`；phase 提交仅改 `model.rs`/Story 与文档，`arch-check` 实际输出 `arch check: ok (40 features, 32 crates, ...)` exit 0 |
| 2 | 对存在可见记录（`removedAt` 为空）首次有效移除时设置 `removedAt`、删除该目录自身 `expanded` key 并返回 `true`（D-01/REG-02） | ✓ VERIFIED | `model.rs:163-176` 顺序为 `registrable` → 定位首个 `removed_at.is_none()` 且目录 key 匹配的 entry（无则 `return false`）→ 写 `removedAt`、`self.expanded.remove(&key);`、`true`；`lib.rs:87-92` 把 bool 作为 `changed` 传入 `mutate`。本轮独立无头 Story `--script` 按 `x`：`Last changed: true`、`alpha` 增加 `removedAt`、`d:/work/alpha` 从 `expanded` 消失、孤立 key 保留。WR-01 已修复 |
| 3 | 重复移除已移除记录、不可登记路径（空/纯空白/相对路径）、无匹配记录（含存在孤立 `expanded` key）全部返回 `false`，不修改任何 entry/`expanded`，即使存在孤立 key（D-01/REG-02） | ✓ VERIFIED | `model.rs:164-172` 三条早退分支均在触碰 `entries`/`expanded` 之前返回 `false`；`workspace_registry.rs:168-182` fixture variant 3 含 `beta` 已移除、`gamma` 无匹配及空/空白/相对路径孤立 key。本轮独立无头 `--script` 依次按 `t`/`b`/`g`：`Last changed: false`，`Persisted value` JSON 保持 `beta` `removedAt: 30`、`scrollTop: 12`、6 个 `expanded` key 全部原样（`alpha`、`beta`、`gamma`、`"   "`、`/`、`relative/path`） |
| 4 | 普通 `remove` 不清理孤立 `expanded` key，不新增清理 API/UI；本阶段修改仅限 `model.rs::remove` 与 Story（D-02/D-03） | ✓ VERIFIED | `model.rs` 无孤立 key 清理逻辑；`lib.rs` 未新增公开清理函数；`model.rs` 中 `self.expanded.remove(&key);` 仅出现于有效移除分支（`model.rs:174`），无 `.remove(&key).` 返回式；phase 01-01 提交 `2a167ebdac`/`8eb0cc94a7` 只改 `model.rs` 与 `workspace_registry.rs` |
| 5 | `lib.rs::mutate` 保持单一写入门：`changed == false` 直接返回，仅 `changed && persists` 时写 storage（D-03） | ✓ VERIFIED | `lib.rs:147-155`：`let (result, changed) = ...; if !changed { return result; }`，随后 `if persists && let Some(key) = storage_key(&scope)` 才 `storage::write_json`；`lib.rs` 未修改 |
| 6 | `Workspaces/Registry` Story 的 `No-op guard` 变体与 `t`/`b`/`g`/`x` 触发器可在 fixture 内存文档观察严格 no-op 与首次有效移除，并仅标注为模型/Story 证据（D-04；计划原拟 `k`，因 Rune 保留 `j`/`k` 改为 `g`） | ✓ VERIFIED | `workspace_registry.rs:16-26` 注册 `("No-op guard", 3)`、`LAST_CHANGED`；`--list-stories` 实际输出含 `Workspaces/Registry`、`No-op guard`、`Repeat removal of the removed row`、`Remove an unregistrable path`、`Remove an unregistered directory`；本轮独立无头脚本：初始 `Last changed: none`，`t`/`b`/`g` 后 `false` 且 JSON 不变，`x` 后 `true` + `removedAt` + 自身 key 删除，再 `x` 后 `false`（修复陈旧状态）。`view()` 保持三文本块与 `w(760.0)`/`padding(20.0)`/`gap(12.0)`；文档明确标为模型/Story 证据。`01-UI-SPEC.md:93,106,139` 已统一键 `g` |
| 7 | 独立阶段决策记录 `01-decision-remove-noop-expanded.md` 存在，标题与 D-01/D-02 语义、孤立 key 永不清理/deferred、正常使用影响、证据等级声明齐备（D-02/D-05） | ✓ VERIFIED | 文件存在；标题 `# 阶段 1 决策：移除 no-op 与孤立 expanded key`；`:22` 逐字规则完整，`:26-30` 首次有效移除/完全 no-op/孤立 key 永不清理/不新增 API/UI/deferred，`:32-34` 正常使用影响，`:36-44` 三类证据等级声明。附注：IN-01 引述基线非逐字（Info open） |
| 8 | `01-registry-core.md` 状态为 `实现已落地；真实持久化验收待补（立即关口）`，含证据矩阵、三类证据与既有验证记录且不升级证据等级（D-05） | ✓ VERIFIED | `01-registry-core.md:3` 精确状态；`## 证据矩阵` 表格 `:65-78` 覆盖构建/检查、模型/Story 与待补真实宿主项；`:67,71-77` 三类证据名称存在；两个文档链接存在（`:4,41,67,74-77,88,95`）；验证记录保留 build/clippy/Web/Story 条目并标注类别，记录 `11 个操作触发器`、`4 个场景`（`:83,92`） |
| 9 | `02-workspaces-navigation.md` 保留 `实现完成，live 验收待补`，明确真实 native SQLite、Web localStorage、server scope 隔离与无变化不写为立即前置关口，并列出 5 项立即关口（D-05） | ✓ VERIFIED | `02-workspaces-navigation.md:3` 状态保留；`:62-64` `## 立即前置关口` 含指定关键句与基线记录链接；`:68-72` 5 项清单完整；既有验证记录保留并标注证据类别（`:45-60`） |
| 10 | `README.md` 阶段 1 行状态为 `实现完成，真实持久化验收待补`，含三类证据等级说明与指向决策记录/基线记录的链接（D-05） | ✓ VERIFIED | `README.md:13` 阶段 1 行精确状态；`:24-26` 证据等级说明与两个链接；其余阶段行与执行规则未变 |
| 11 | 原行为基线 `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md` 相对阶段基准提交 `56cceb2` 未被修改 | ✓ VERIFIED | 实际运行 `git diff --exit-code 56cceb2062ea84ed4a2d38d02aae4d58f2910481 -- docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md` 退出码 0 |
| 12 | 基线记录 `01-live-persistence-baseline.md` 固定隔离 `RUNE_DIRS_ROOT` 中性路径、SQLite `state` 表/键/检查 SQL、Web localStorage 键、写回/flush 规则与可滚动列表设置，且不升级既有证据等级 | ✓ VERIFIED | 文档含 `RUNE_DIRS_ROOT`（`:10-15,46-51`）、`<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`（`:14,86`，WR-02 已修复）、`opencode.global.dat`、`storage_key`/`SCOPE_SEPARATOR`（`:20-22`）、`SELECT name, hex(key)`（`:26-28`）、`opencode.global.dat:workspace-registry.v1`（`:36,166`）、`pagehide`/`visibilitychange`（`:42,165`）、`### 可滚动列表设置`（`:46-51`）与证据等级声明（`:6,57`）；与 `opencode-storage/src/{web.rs,native/schema.rs}`、`key.rs` 规则一致 |
| 13 | 真实 native 桌面宿主完成阶段 2 入口操作后完全退出重启，标题、原顺序/恢复顺序、排序结果、非零 `scrollTop` 保持且全部 2 + N 条记录无重复（REG-04） | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `01-live-persistence-baseline.md:60-110` 有 `## Native 全流程重启（REG-04）` 步骤、观察表、`<human-check>`，但执行状态 `:63` 为「未执行（待人工验收）」，观察表全部为「待人工验收填写」；无 attended 宿主实际观察值 |
| 14 | 真实 native 宿主无变化操作后 `opencode.sqlite` `state` 行 `updated_at` 与 `value` 保持一致（REG-07 Native） | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `:112-148` `## Native 无变化不写（REG-07）` 步骤与前后观察表存在，但执行状态 `:115`「未执行（待人工验收）」、表值待填；无真实前后对比证据 |
| 15 | 未执行的人工验收项明确标记未执行与阻塞原因，不以空观察表或占位冒充通过，确认前真实宿主证据不成立 | ✓ VERIFIED | `01-live-persistence-baseline.md:55-58,63,115,153,206,246,303` 均写明未执行（待人工验收）及原因，观察表均标「待人工验收」；验收结论表 `:305-310` 均「待人工验收」；`.planning/REQUIREMENTS.md:15-18,103-106` 已回退为未勾选/Pending |
| 16 | 真实 Web 宿主同组操作后重载/重开页面，从 localStorage 的 `opencode.global.dat:workspace-registry.v1` 恢复文档与界面状态（REG-05） | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `:150-201` `## Web 全流程恢复（REG-05）` 步骤、观察表、`<human-check>` 存在，执行状态 `:153`「未执行（待人工验收）」，观察表待填；未实际启动 served Web 宿主记录恢复 |
| 17 | 真实 Web 宿主无变化操作前后 localStorage 值逐字节一致（REG-07 Web） | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `:203-241` `## Web 无变化不写（REG-07）` 章节、观察表与判定规则存在，执行状态 `:206`「未执行（待人工验收）」，表值待填；无真实前后对比 |
| 18 | 两个真实 server scope（local + distinct 非本地 ServerKey）切换后各自文档/标题/顺序/非零 `scrollTop` 互不共享并各自恢复（REG-06） | ⚠️ PRESENT_BEHAVIOR_UNVERIFIED | `:243-298` `## 真实 server scope 隔离（REG-06）` 步骤、对比表、`<human-check>` 存在并明确禁止两个 local/sidecar 端点；执行状态 `:246`「未执行（待人工验收）」，表值待填；无 attended 切换观察 |
| 19 | 验收结论表列出 REG-04～REG-07 的真实宿主证据状态与记录位置，人工验收确认前不得标记通过，且不升级既有模型/Story 与构建/检查证据等级（循环校验关联） | ✓ VERIFIED | `:300-322` `## 验收结论` 列出 REG-04～07、`真实宿主证据`、`待人工验收` 与章节位置，`:303,312` 声明不升级既有证据等级；`01-registry-core.md`/`02-workspaces-navigation.md`/README 保留原证据等级；`REQUIREMENTS.md` 已回到 Pending。附注：01-03/01-04 SUMMARY frontmatter 的 `requirements-completed` 仍含 REG-04～07（Warning） |

**Score:** 14/19 truths verified（5 个 present, behavior-unverified）

### Deferred Items

Items not yet met but explicitly addressed in later milestone phases.

| # | Item | Addressed In | Evidence |
| --- | --- | --- | --- |
| 1 | `expanded` 的真实折叠写入、折叠删除、移除清理、跨 server 隔离及孤立 key 组合的真实验收 | Phase 4（docs 阶段 5 水位线与折叠持久化） | Phase 4 成功标准 5：`首个真实折叠写入入口接入时，真实宿主验证展开写入、折叠删除、移除清理、跨 server 隔离以及孤立 key 组合下的完全 no-op`；01-02/01-04 文档亦明确本阶段不新增折叠或维护 UI |
| 2 | 孤立 `expanded` key 的独立清理/维护入口 | 未排期（Deferred，未来另行设计） | `01-decision-remove-noop-expanded.md:30` 与 `01-CONTEXT.md` Deferred Ideas 明确不混入普通 `remove` |

### Required Artifacts

| Artifact | Expected | Status | Details |
| --- | --- | --- | --- |
| `packages/desktop/features/workspace-registry/src/model.rs` | `WorkspaceRegistry::remove` 严格 no-op 与有效移除清理自身 key | ✓ VERIFIED | 存在、已提交（`2a167ebdac` + `f907d074d0`）；`remove` 符合 `registrable → 首个可见匹配 → removed_at` 语义；`self.expanded.remove(&key);` 存在；无 stub 模式；WR-01 重复键缺陷已修复 |
| `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` | `No-op guard` 变体、`t`/`b`/`g`/`x` 触发器与 `LAST_CHANGED` | ✓ VERIFIED | 存在、已提交（`2a167ebdac`/`8eb0cc94a7`/`a72eef58fb`）；`--list-stories` 实际输出包含 4 variants 与全部触发器；无可见行按 `x` 现在写入 `Some(false)` |
| `packages/desktop/features/workspace-registry/src/lib.rs` | host adapter、`ServerScope`/`storage_key`、`mutate` 单一写入门 | ✓ VERIFIED（存在且接线；Git 跟踪警告） | 存在且未修改；被 Story 与 `mutate` 链接使用；但该文件仍为未跟踪（`??`），干净检出 HEAD 缺失（见 Anti-Patterns） |
| `packages/desktop/features/workspace-registry/src/path.rs` | `HostPlatform`、`registrable`、`directory_key` 等 | ✓ VERIFIED（存在且接线；Git 跟踪警告） | 存在且被 `model.rs` 引用；同为未跟踪文件（`??`） |
| `docs/changes/.../01-decision-remove-noop-expanded.md` | 独立 no-op/孤立 key 决策记录 | ✓ VERIFIED | 已提交（`9ab720c012`）；标题、逐字规则、deferred、正常使用影响、证据等级齐备 |
| `docs/changes/.../01-registry-core.md` | 阶段 1 状态、证据矩阵与验证记录 | ✓ VERIFIED | 已提交（`ad5d2370fd`）；状态、矩阵、三类证据与两链接均命中 |
| `docs/changes/.../02-workspaces-navigation.md` | 立即前置关口与 5 项 live 验收清单 | ✓ VERIFIED | 已提交（`0a57be9b0c`）；`立即前置关口` 命中，5 项清单完整 |
| `docs/changes/.../README.md` | 阶段 1 状态与证据等级说明 | ✓ VERIFIED | 已提交（`0a57be9b0c`）；状态与证据/链接齐备 |
| `docs/changes/.../01-live-persistence-baseline.md` | 真实宿主基线规范、Native/Web/scope 章节、观察表、验收结论 | ✓ VERIFIED（观察值待人工验收） | 已提交（`a265a43aac`/`064e497e46`/`b98e7691a7`/`f307bdcce1`/`1379ea807d`/`7420e7a09c`）；结构完整；SQLite 路径 WR-02 已修复，但全部观察表仍为「待人工验收填写」 |

### Key Link Verification

| From | To | Via | Status | Details |
| --- | --- | --- | --- | --- |
| `stories/shell/workspace_registry.rs` | `features/workspace-registry/src/lib.rs` | Story Trigger 调用 `opencode_feature_workspace_registry::remove` 经 `mutate` 门控 | ✓ WIRED | `workspace_registry.rs:43,48,55,61` 均调用 `opencode_feature_workspace_registry::remove`；Story 导入 feature crate |
| `features/workspace-registry/src/lib.rs` | `features/workspace-registry/src/model.rs` | `lib.rs::remove` 闭包调用 `registry.remove` 并把 bool 作为 `changed` | ✓ WIRED | `lib.rs:87-92`：`let changed = registry.remove(directory, platform, now); (changed, changed)` |
| `features/workspace-registry/src/model.rs` | `features/workspace-registry/src/path.rs` | `remove` 先 `registrable` 早退，再用 `directory_key` 查找可见匹配 | ✓ WIRED | `model.rs:6` 导入 `registrable, directory_key, normalize_directory`；`model.rs:163-176` 使用 |
| `docs/.../README.md` | `docs/.../01-decision-remove-noop-expanded.md` | Markdown 链接到阶段决策记录 | ✓ WIRED | `README.md:26` 链接文本与文件名存在；`Select-String` 命中 |
| `docs/.../02-workspaces-navigation.md` | `docs/.../01-live-persistence-baseline.md` | 立即前置关口链接到真实宿主基线记录 | ✓ WIRED | `02-workspaces-navigation.md:60,64` 链接；文件存在 |
| `docs/.../01-registry-core.md` | `docs/.../01-live-persistence-baseline.md` | 证据矩阵与验证记录链接基线记录 | ✓ WIRED | `01-registry-core.md:4,41,67,74-77,88,95` 链接；文件存在 |
| `docs/.../01-live-persistence-baseline.md` | `packages/desktop/features/workspace-registry/src/lib.rs` | 记录 `storage_key`/`SCOPE_SEPARATOR` 对应实际 key 规则 | ✓ WIRED | 文档 `:20-22`；`lib.rs:53-63` 实际实现 local 裸 key 与 `<scope>\0<key>`；`key.rs:107` `SCOPE_SEPARATOR = '\u{0}'` |
| `docs/.../01-live-persistence-baseline.md` | `docs/.../02-workspaces-navigation.md` | 基线记录关闭阶段 2 立即前置关口 | ✓ WIRED | 基线 `:4` 与 `02-workspaces-navigation.md:64` 相互引用同一 `立即前置关口` |
| `docs/.../01-live-persistence-baseline.md` | `packages/desktop/crates/opencode-storage/src/web.rs` | Web localStorage 键 `<name>:<key>` 与 `pagehide`/`visibilitychange` flush | ✓ WIRED | `web.rs:4,7` 明确 `<name>:<key>`、`WriteBehind` 2s、`pagehide`/`visibilitychange` 立即 flush；与文档 `:35-44` 一致 |
| `docs/.../01-live-persistence-baseline.md` | `packages/desktop/crates/opencode-kit/src/servers/key.rs` | `ServerScope`/`SCOPE_SEPARATOR` 决定 scope 存储 key | ✓ WIRED | `key.rs:81,88-90,107` 定义 `LOCAL="local"`、`from_key`（sidecar/canonical local 均映射 local）、`SCOPE_SEPARATOR='\u{0}'`；与文档 `:250-255` 一致；WR-02 路径已修正 |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| --- | --- | --- | --- | --- |
| `workspace_registry.rs` Story `view()` | `registry` (via `install`) | Story fixture JSON in `reset()` — intentionally in-memory (`persists() == false`) | No — fixture data, documented as `模型/Story 证据` only | ✓ N/A (fixture-only by design; not a product data path) |
| `workspace_registry.rs` Story `view()` | `LAST_CHANGED` thread-local | `remove` trigger return value (`t`/`b`/`g`/`x`) / `reset` sets `None` | Yes — live trigger return written and rendered as `Last changed:` line | ✓ FLOWING |
| `model.rs::remove` persisted field | `entries[index].removed_at`, `expanded` map | pure model state; `lib.rs::mutate` copies into host state and, only when `persists()` is true, writes via `storage::write_json` | Real path exists for persisted hosts (`WorkspaceRegistryHost::persists`), not executed in Story | ✓ WIRED (real-host write behavior unexecuted — see human verification) |
| `01-live-persistence-baseline.md` docs | — | Documentation only; no runtime data | N/A | ✓ N/A |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| --- | --- | --- | --- |
| Feature crate compiles after WR-01 fix | `cd packages/desktop && cargo build -p opencode-feature-workspace-registry` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)`，exit 0 | ✓ PASS |
| Feature crate clippy zero diagnostics | `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings` | `Finished ...`，exit 0 | ✓ PASS |
| Story registry includes `Workspaces/Registry`, `No-op guard`, triggers | `cd packages/desktop && cargo run -q -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --list-stories` | 输出包含 `Workspaces/Registry`、`No-op guard`、`Repeat removal of the removed row`、`Remove an unregistrable path`、`Remove an unregistered directory`，exit 0 | ✓ PASS |
| Architecture boundary guardrail | `cd packages/desktop && node scripts/guardrails/arch-check.mjs` | `arch check: ok (40 features, 32 crates, 6 apps/desktop/src root files, 93/94 effective App fields ..., 0 cycles, 0 files >800 ..., 0 crate::* wildcards)`，exit 0 | ✓ PASS |
| Web clock / wasm check | `cd packages/desktop && pwsh scripts/web.ps1 -Check` | `web clock: 2026 files in 60 crates, no std::time::Instant or SystemTime::now`，exit 0 | ✓ PASS |
| Headless Story `No-op guard` initial state | `target/debug/opencode-desktop.exe --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant "No-op guard" --settle --tree <temp>.json` | `Persisted value\nLast changed: none\n{...}`，`alpha` 可见、`beta` 含 `removedAt: 30`、`scrollTop: 12`、6 个 `expanded` key；`Visible rows` 为 `D:/work/alpha · Alpha · order 0` | ✓ PASS |
| Headless Story triggers `t`/`b`/`g` strict no-op | 同 Story + `--script`（`key t` 0.3s、`b` 0.7s、`g` 1.1s），`--tree` 检查 | `Last changed: false`；`entries`/`removedAt: 30`/`scrollTop: 12`/全部 6 个 `expanded` key 与初始完全一致 | ✓ PASS |
| Headless Story `x` first valid removal and second `x` empty | 同 Story + `--script`（`x` 一次；另一次 `x` 两次） | 第一次 `x`：`Last changed: true`、`alpha` 增加 `removedAt`、`d:/work/alpha` 从 `expanded` 消失、`beta` 与其余孤立 key 保留；第二次 `x`：`Last changed: false`、JSON 不变（UI-REVIEW #2 已修） | ✓ PASS |
| Decision coverage gate | `node C:/Users/theso/.config/opencode/gsd-core/bin/gsd-tools.cjs query check.decision-coverage-verify <phaseDir> <CONTEXT.md>` | `{"skipped": false, "blocking": false, "total": 5, "honored": 5, "not_honored": [], "message": "All trackable CONTEXT.md decisions are honored by shipped artifacts."}` | ✓ PASS |

### Probe Execution

| Probe | Command | Result | Status |
| --- | --- | --- | --- |
| 无 probe 脚本声明或适用 | — | PLAN 未声明 `scripts/*/tests/probe-*.sh`，本阶段非迁移/CLI 工具 phase | N/A (Step 7c skipped) |

### Test Quality Audit

`packages/desktop` 依 `packages/desktop/AGENTS.md` 政策禁止任何自动化测试（无 `#[test]`、`#[cfg(test)]`、`tests.rs`、测试目录）；本阶段未新增测试文件，因此无 disabled/skipped 测试、无 circular test、无 fixture 由被测系统生成的 circular 证据。行为证据仅为 `Workspaces/Registry` Story 的 fixture 内存态观察（`模型/Story 证据`），真实宿主证据（REG-04～07）全部仍待人工验收，不被替代。

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| --- | --- | --- | --- | --- |
| REG-01 | 01-01 | Registry 数据模型与纯变更逻辑保留在独立 `opencode-feature-workspace-registry` 边界内，经薄 host adapter、`ServerScope` 与 `StoragePort` 接入；不修改官方项目状态机 | ✓ SATISFIED | feature crate 与 `lib.rs` host adapter 存在并接线；`arch-check` exit 0；phase 提交未修改官方项目状态；未跟踪依赖文件警告仍见 Anti-Patterns |
| REG-02 | 01-01 | 仅对存在可见记录首次有效移除设置 `removedAt`、清理自身 `expanded` key、报告 changed 并写入；其余完全 no-op | ✓ SATISFIED | `model.rs:163-176`（WR-01 修复后首个可见匹配）、`lib.rs:87-92,147-155`；Story `No-op guard` fixture/triggers 与独立无头复跑（`t`/`b`/`g` false 且 JSON 不变，`x` true 且写 `removedAt`/清自身 key，再 `x` false） |
| REG-03 | 01-02 | 阶段 1、2 文档与任务索引准确区分三类证据等级，no-op 语义决策记录在独立阶段文档 | ✓ SATISFIED | 决策记录与三份文档校正完成；原基线 `git diff --exit-code 56cceb2` 为空；IN-01 引述不逐字为 Info open |
| REG-04 | 01-03 | 真实 native 桌面宿主阶段 2 入口操作后完全退出重启，标题/顺序/排序/滚动保持且无重复 | ⚠️ NEEDS HUMAN | 仅基线步骤、观察表、`<human-check>` 就绪（`:60-110`）；执行状态「未执行（待人工验收）」、观察表待填；未执行 attended native 重启 |
| REG-05 | 01-04 | 真实 Web 宿主执行同组操作后重载/重开，从 localStorage 恢复文档与界面状态 | ⚠️ NEEDS HUMAN | `## Web 全流程恢复（REG-05）` 步骤/观察表/`<human-check>` 就绪（`:150-201`）；观察表待人工填写；未执行 served Web 重载 |
| REG-06 | 01-04 | 两个真实 server scope 切换后各自只读写自身 Registry 文档，互不共享并各自恢复 | ⚠️ NEEDS HUMAN | `## 真实 server scope 隔离（REG-06）` 步骤/对比表/`<human-check>` 就绪（`:243-298`），明确禁止两个 local/sidecar；观察表待填；未执行两 scope attended 切换 |
| REG-07 | 01-03, 01-04 | 真实宿主无变化操作不产生真实存储写入（Native SQLite + Web localStorage） | ⚠️ NEEDS HUMAN | Native/Web `无变化不写（REG-07）` 章节/观察表/`<human-check>` 就绪（`:112-148,203-241`）；观察表均待人工填写；未执行前后 `updated_at`/value 对比 |

**Orphaned requirements check:** `.planning/REQUIREMENTS.md` 映射到 Phase 1 的 REG-01～REG-07 全部出现在 PLAN frontmatter 的 `requirements`（01-01：REG-01/02；01-02：REG-03；01-03：REG-04/07；01-04：REG-05/06/07）；无 ORPHANED 需求。

**状态一致性说明：** `.planning/REQUIREMENTS.md:15-18,103-106` 现为未勾选/Pending（已修正）；但 `01-03-SUMMARY.md:48` 与 `01-04-SUMMARY.md:49` 的 `requirements-completed` 仍列 REG-04～07，属元数据不一致（Warning，不改变本报告未通过结论）。

### Prohibitions (Must-NOT)

| 来源 | Prohibition | 验证级别 | 判定 | 证据 |
| --- | --- | --- | --- | --- |
| 01-01 | MUST NOT modify official project state 或只读基线 `workspace-registry-v2.md` | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | phase 提交只改 `model.rs`/Story/docs；`git diff --exit-code 56cceb2 -- .../workspace-registry-v2.md` exit 0 |
| 01-01 | MUST NOT 在普通 remove/no-op 分支清理孤立 `expanded` key，不新增清理 API/UI | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | `model.rs:163-176` 仅有效移除分支删自身 key；`lib.rs` 无清理 API；Story 无清理入口 |
| 01-01 | MUST NOT 将 Story fixture JSON、构建/clippy 结果或静态推理作为真实持久化证明 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | Story 文档与阶段文档均标 `模型/Story 证据`；基线记录观察表待人工验收 |
| 01-02 | MUST NOT 修改只读基线或把既有 build/clippy/Web/Story 记录改写成真实宿主持久化证明 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 基线 diff 为空；`01-registry-core.md`/`02-workspaces-navigation.md` 保留原记录并标类别 |
| 01-02 | MUST NOT 新增孤立 expanded-key 清理 API/UI 或声称已存在维护能力 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 决策记录明确 deferred；无相关 API/UI 代码 |
| 01-03 | MUST NOT 把 Story fixture/构建/clippy/静态推理当作真实 native SQLite 重启持久化证明 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 基线记录 `:55-58,63` 明确未执行；无伪造观察值 |
| 01-03 | MUST NOT 对用户真实 app profile 运行 live 验收或修改其数据；使用隔离 `RUNE_DIRS_ROOT` scratch 根 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 基线记录 `:10-15,46-51` 规定用户 profile 之外中性路径与只读既有数据；验收尚未执行 |
| 01-03 | MUST NOT 在 write-behind coalesce/flush 前读取并宣称持久化恢复或无变化不写 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 基线记录 `:40-44,120-127` 要求先 settle/正常退出/触发 flush 后观察 |
| 01-04 | MUST NOT 把 Story/构建/clippy/web 检查/静态推理当作真实 Web 恢复或两 scope 隔离证明 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 基线记录 `:152-153,205-206,245-246` 均标未执行；无伪造观察值 |
| 01-04 | MUST NOT 用两个 local/sidecar 端点冒充两个隔离 server scope | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 基线记录 `:250-252` 明确要求 distinct 非本地 `ServerKey` 并禁止两个 local/sidecar |
| 01-04 | MUST NOT 在 write-behind coalesce/flush 前宣称 Web 恢复或无变化不写 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 基线记录 `:42-44,212-220` 要求等待 settle 或 `pagehide`/`visibilitychange` flush 后比较 |
| 01-04 | MUST NOT 对用户真实 app profile 或浏览器数据运行 live 验收；使用隔离 `RUNE_DIRS_ROOT`/browser origin 与只读既有数据 | judgment | LLM-judge: 满足（非权威）；`unverified-prohibition — human review recommended` | 基线记录 `:10-15,158` 规定隔离 origin/scratch 与脱敏记录；验收尚未执行 |

**Flag:** `unverified-prohibition — human review recommended`（12 项 judgment-tier prohibitions；LLM-judge 结论仅为非权威辅助，不代替人工复核）。无 test-tier prohibitions。

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| --- | --- | --- | --- | --- |
| `docs/changes/.../01-decision-remove-noop-expanded.md` | 13, 16 | IN-01：决策记录引述基线「移除与恢复」原文为概要而非逐字（基线 `:127` 原文为「重复移除保留第一次写入的时间戳，已移除或不可登记目录的移除为 no-op」）；`01-REVIEW-DISPOSITION.md` 标为 open info | ℹ️ Info | 语义一致但引用不精确，削弱后续回溯/核对；建议改为逐字引用或标注改述 |
| `.planning/phases/.../01-03-SUMMARY.md`, `01-04-SUMMARY.md` | 48, 49 | frontmatter `requirements-completed` 仍包含 REG-04～REG-07，而基线记录、UAT 与 `.planning/REQUIREMENTS.md` 均为待人工验收/Pending | ⚠️ Warning | 元数据与人工验收口径不一致；人工验收前不应视 REG-04～07 已通过 |
| Git working tree：`packages/desktop/features/workspace-registry/{Cargo.toml,src/lib.rs,src/path.rs}`、`apps/desktop/src/workspace/registry.rs`、`apps/desktop/src/shell/view/sidebar/workspaces/*`、`apps/desktop/src/stories/shell/workspaces.rs` | — | 相关文件在当前工作树存在且可编译，但未纳入 Git 跟踪（`??`）；`01-UI-REVIEW.md` 补充发现标为仓库完整性 BLOCKER | ⚠️ Warning | 当前工作区可构建，但干净 checkout HEAD 缺少这些文件，`model.rs`/Story 依赖的 `path.rs`/`lib.rs` 与阶段 2 侧栏不可复现；提交前需按流程纳入对应基线或阶段提交（本 verifier 不提交） |
| `.planning/phases/.../01-01-PLAN.md` 字面验收检查 | 113 | 修复 WR-01 后 `if self.entries[index].removed_at.is_some() {` 不再字面出现（现为 `position(\|entry\| entry.removed_at.is_none() && ...)`） | ℹ️ Info | 行为语义仍满足且更正确（覆盖损坏重复键）；字面 grep 已过时，非 must-have 失败 |

**Debt marker gate:** 在检查的 phase 相关源码/文档文件中检索 `TBD|FIXME|XXX|TODO|HACK|PLACEHOLDER`（忽略大小写）0 命中；无未引用债务标记 blocker。

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts.（`total: 5, honored: 5, not_honored: []`, `blocking: false`）

### Human Verification Required

1. **REG-04 Native 全流程重启**
   - **Test:** 按 `01-live-persistence-baseline.md` 的 `## Native 全流程重启（REG-04）` 与 `### 可滚动列表设置`，在隔离 `RUNE_DIRS_ROOT`（用户 profile 之外中性路径）启动真实 native 桌面宿主，临时登记 N 条中性目录使列表溢出可滚动，再登记 `folder-a`/`folder-b` 并重复登记一次、本地重命名、移除后重新登记、拖拽排序，将列表滚动到非零偏移，正常完全退出后查询 `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` 的 `state` 行（确认 value JSON `scrollTop > 0`），记录相对路径、`hex(key)`、`value` 与 `updated_at`，再同环境重启核对界面与文档。
   - **Expected:** 重启后两条目标记录标题、原始顺序与恢复顺序、排序结果及非零 `scrollTop` 与退出前一致，全部 `2 + N` 条登记目录无重复记录；观察表填写人工确认值后标记通过。
   - **Why human:** 真实桌面窗口交互、完全退出写回与 SQLite 持久化无法自动驱动；`packages/desktop` 无自动化测试与 live UI harness。

2. **REG-07 Native 无变化不写**
   - **Test:** 在隔离 `RUNE_DIRS_ROOT` 真实 native 宿主建立可滚动列表并滚到一端稳定边界偏移，等待前次真实写入经 write-behind settle 后记录 `state` 行 `updated_at` 与 `value`，再执行重复登记可见目录、空或未变化重命名、未改变顺序拖拽、未改变值滚动提交（含边界外继续滚动并如实记录是否观察到同值提交），再正常退出/等待 settle 后查询同一行。
   - **Expected:** 四种操作后 `updated_at` 与 `value` 与操作前完全一致，无真实存储写入；观察表填写人工确认值后标记通过。
   - **Why human:** 需要真实宿主无变化操作与 SQLite 行前后对比，且必须在 write-behind 稳定后观察；无 live UI harness。

3. **REG-05 Web 全流程恢复**
   - **Test:** 在 `packages/desktop` 以 `pwsh scripts/web.ps1` 启动 served Web 构建（若缺少 `wasm-bindgen-cli` 等无法 served 则记录阻塞原因且保持未执行），在真实浏览器 Web 宿主按可滚动列表设置登记 N 条中性目录使列表可滚动，再登记两目标目录并重复登记一次、本地重命名、移除后重新登记、拖拽排序并滚动到非零偏移，等待写回或触发 `pagehide`/`visibilitychange` flush，读取 `localStorage.getItem("opencode.global.dat:workspace-registry.v1")`（确认 `scrollTop > 0`），重载/重开页面核对文档与界面恢复。
   - **Expected:** 重载/重开后文档与界面状态（两条目标记录标题、原顺序/恢复顺序、排序结果、非零 `scrollTop` 同值恢复及全部 `2 + N` 条无重复目录）从 localStorage 完整恢复；观察表填写人工确认值后标记通过。
   - **Why human:** 真实浏览器 WebGPU 宿主与 localStorage 重载/flush 无法自动驱动；无 served Web live harness。

4. **REG-07 Web 无变化不写**
   - **Test:** 在 served Web 构建的真实浏览器宿主建立可滚动列表并滚到稳定边界偏移，等待 settle 或触发 flush 后记录 `opencode.global.dat:workspace-registry.v1` 的值，执行重复登记可见目录、空或未变化重命名、未改变顺序拖拽、未改变值滚动提交（含同值提交观察），再次 settle/flush 后重读同一键值。
   - **Expected:** 四种无变化操作前后同一 localStorage 值逐字节完全一致；观察表填写人工确认值后标记通过。
   - **Why human:** 需要真实浏览器 Web 宿主无变化操作与写回 coalesce/flush 前后对比，无法自动驱动。

5. **REG-06 真实 server scope 隔离**
   - **Test:** 准备一个与 local 不同的真实非本地 server（distinct `ServerKey`，优先 loopback 不同端口；禁止两个 local/sidecar 端点），在两个真实 scope 各按可滚动列表设置登记 N 条目录使列表可滚动，再分别登记目标目录并执行重命名、移除恢复、排序、滚动到非零偏移，来回切换后分别检查 native SQLite 两个 `state` 行或 Web localStorage 两个 scope 键的脱敏文档与界面恢复。
   - **Expected:** 各 scope 只读写自己的 Registry 文档；记录、标题、顺序、非零 `scrollTop` 互不共享，切回各自恢复且各自 `2 + N` 条目录唯一无重复；对比表填写人工确认值后标记通过。
   - **Why human:** 需要第二个真实非本地 server 身份与 attended scope 切换；两个 local 端点共享 `local` scope 无法证明隔离。

6. **验收结论签核与状态一致性**
   - **Test:** 人工阅读核对 `01-live-persistence-baseline.md` 的 REG-04/05/06/07 步骤、观察表与 `## 验收结论` 表，确认每项观察值来自真实 attended 宿主、填写完整并完成各章节 `<human-check>`；确认 `.planning/REQUIREMENTS.md` 中 REG-04～07 保持未勾选/Pending，并决定是否修正 01-03/01-04 SUMMARY 的 `requirements-completed` 元数据。
   - **Expected:** 四项真实宿主证据均有人工验收确认的实际观察值；未执行项如实标注阻塞原因；既有 `模型/Story 证据` 与 `构建/检查证据` 等级未升级；需求状态与人工验收结论一致。
   - **Why human:** 验收结论需人工确认观察值真实、完整与证据等级未升级；当前 SUMMARY 元数据仍含 REG-04～07 完成声明。

7. **Judgment-tier prohibitions 人工复核（12 项）**
   - **Test:** 逐条核对 01-01/01-02/01-03/01-04 PLAN frontmatter 的 prohibitions（不修改官方项目状态与原基线、不清理孤立 `expanded` key/不新增清理 API/UI、不将 Story/构建/静态推理冒充真实持久化证明、不触碰真实用户 profile、不在 write-behind/flush 前宣称持久化、不用两个 local 端点冒充 server scope 隔离）。
   - **Expected:** 12 项 must-NOT 均得到人工确认。
   - **Why human:** judgment-tier prohibitions；`unverified-prohibition — human review recommended`（LLM-judge 结论为非权威辅助）。

### Gaps Summary

- 已由源码、实际命令与无头 Story 独立验证的部分：REG-01、REG-02、REG-03 的模型/Story 语义与文档校正。WR-01（`remove` 只检查首个匹配含已移除记录）已由 `f907d074d0` 修复：`model.rs:163-176` 现在定位首个 `removed_at.is_none()` 的目录 key 匹配项，损坏重复键文档不再阻断可见记录有效移除；`cargo build`、`cargo clippy`、`arch-check`、`web.ps1 -Check` 全部 exit 0。WR-02（SQLite 路径漏 `rune-opencode`）已由 `7420e7a09c` 修复：基线记录 `:14,86` 统一为 `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`。UI-REVIEW #2（`x` 无可见行陈旧 `true`）与 #3（UI-SPEC `k`→`g`）已在 `a72eef58fb` 修复并经无头 `--script` 复跑确认（`t`/`b`/`g` 后 `Last changed: false` 且 JSON 不变；首次 `x` 后 `true` + 写 `removedAt` + 删自身 key；再次 `x` 后 `false`）。
- 尚未满足的阶段关口：REG-04、REG-05、REG-06、REG-07 均只有基线步骤、观察表与 `<human-check>`，状态明确为「未执行（待人工验收）」，没有任何 attended 真实宿主观察值。它们属于本阶段 goal 的「取得真实 native SQLite、Web localStorage、server scope 隔离与无变化不写存储的基线证据」核心交付，因此在人工验收填写并签核前不能视为已通过。`REQUIREMENTS.md` 已回退为 Pending 且 `01-UAT.md` 记录 6 项 pending，但 01-03/01-04 SUMMARY 仍保留 REG-04～07 完成声明（Warning）。
- 按 honest-verifier 规则，本次判定为 **human_needed**（5 个 present-behavior-unverified truths；14/19 已验证）。无 blocker must-have 失败。另 12 项 judgment-tier prohibitions 标为 `unverified-prohibition — human review recommended`，非权威 LLM-judge 判定均为满足，需人工复核。

---

_Verified: 2026-12-24T16:13:19Z_
_Verifier: the agent (gsd-verifier)_
