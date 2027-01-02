# Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账 - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2027-01-02
**Phase:** 12-有界评估、三类/多标签分层验收与单 owner 簿记对账
**Areas discussed:** `BootedDirty` 评估与 DC-27 写跳过、`HostPlatform` DC-15 Option B 非截断边界、Web Phase 4 评估、分层验收与 human-attended 边界、单 owner 簿记对账

---

## `BootedDirty` 评估与 DC-27 写跳过（EVL-01）

| Option | Description | Selected |
|--------|-------------|----------|
| 最小写跳过（DC-27 推荐）：Ready 晋升前读 storage 语义比较，相等跳过 `storage_write_json`，始终晋升 `Ready`；语义比较用同平台 decode | 修掉 revert-to-boot/相等值仍调用写函数且被 SQL 同值更新掩盖的问题；单次 read，无字段合并 | ✓ |
| 保持无条件写，仅文档化边界 | 无代码改动但保留冗余写调用；DC-27 明确允许但推荐最小写跳过 | |
| 序列化字符串/字节比较后写跳过 | 格式/键序敏感，语义等价文档可能误判仍写 | |
| 字段级/多窗口 merge | 复杂度高且未经用户批准；超出 `DC-27` 默认 | |

**User's choice:** 未提问；按全局指示以最佳工程判断选择最小写跳过并记录。
**Notes:** 始终晋升 `Phase::Ready(current)`，保留 `BootedDirty` 非降级与 `persists()` 门；残余并发 `Early → Ready` 整文档覆盖写入评估记录，不声称合并安全。

| Option | Description | Selected |
|--------|-------------|----------|
| 诊断构建真机 timing（`V11_TEMP_DIAGNOSTIC_HOOK` 3s `storage_ready` 门）+ 清理/clean rebuild/新 SHA；失败则 code-audit-only + timing pending | 符合 `PITFALLS.md` P-21；Case 1 早编辑保留、Case 2 写跳过计数；绝不把 Story 当 `BootedDirty` 证据 | ✓ |
| 仅 code audit 决策 + real-host timing pending | 允许的诚实边界，但不尝试可确定性注入的窗口 | |
| 用 Story `persists()==false` 观察 BootedDirty | 不可能进入 `Booted`/`BootedDirty`，禁止 | |

**User's choice:** 未提问；选择优先诊断真机 timing，环境不可完成时诚实降级 code-audit-only。
**Notes:** 诊断标签 `[Real-host — diagnostic-build synthetic-attendance]`；hook 必须用后 `rg` 零匹配、diff 干净、clean binary 新 SHA；SQL `updated_at` 绝不单独证明零写调用；记录 wasm/Web `boot_packet()==None` 与 `Early` 暂停窗口。

---

## `HostPlatform` DC-15 Option B 非截断边界（EVL-03）

| Option | Description | Selected |
|--------|-------------|----------|
| Option B：`HostPlatform::current()`/`REG-02` 不变，文档化 wasm/Web 与跨 OS 限制，加 `platform_mismatch_entries` 非持久化写保护 | 消除滚动/fold/cleanup 整文档覆盖导致 foreign 记录被截断的数据丢失；Web/跨 OS gate 标 `boundary-protected`/`blocked` | ✓ |
| Option L / Option 1：接入 server-reported platform 身份来源 | 违反 `DC-15` 锁定；需 Core/Server 新字段或启发式与稳定性改造，超出本阶段与允许表面 | |
| B-raw：只记录限制不加写保护 | 已证实滚动/fold 写会永久擦除被 decode 丢弃的 foreign 条目，存在静默数据丢失 | |

**User's choice:** 未提问；按 `DC-15` 锁定 Option B + 非截断写保护。
**Notes:** mismatch 检测统计“raw `from_json` 有效、当前平台 `registrable` 为 false、任一其他 `HostPlatform` 变体为 true”的条目；不改变 `from_json_for` 过滤语义与 `Path boundaries` Story 期望。

| Option | Description | Selected |
|--------|-------------|----------|
| mismatch 时保留内存态行为、所有整文档写点静默跳过 `storage_write_json`；不新增 UI/Toast/i18n | 最小侵入，存储字节与 `updated_at` 不变；限制与 workaround 写入评估文档 | ✓ |
| mismatch 时整 scope 只读/禁用交互并新增非阻塞提示 | 需要新 UI 文案/i18n 与行为设计，超出 EVL-03 范围且有未指定 UX 风险 | |
| 仅阻断 scroll 写点，其他写点保留 | fold/rename/remove/maintenance 仍会截断持久记录，保护不完整 | |

**User's choice:** 未提问；选择覆盖全部四个写点的静默写阻断 + 文档化限制/workaround。
**Notes:** 写点：`actions::commit_candidate`、`scroll::persist_user_offset`、`maintenance::clean_orphan_expanded`、`lib.rs` `BootedDirty` 晋升；不修改 `HostPlatform::current()`/`REG-02`；Web localStorage 非截断仅在 EVL-02 fresh bundle 可用时观测，否则随 blocker 标 blocked。

---

## Web Phase 4 评估（EVL-02）

| Option | Description | Selected |
|--------|-------------|----------|
| 预检工具链；fresh current bundle 才可观测；缺失 `pwsh`/`wasm-bindgen 0.2.129` 时记录精确 blocker 并标 `blocked`/`pending`，不安装、不用旧 bundle、不用 native 替代 | 当前 macOS 已确认 `pwsh`/`wasm-bindgen` 缺失；符合 P-23 不擅装工具链与证据纪律 | ✓ |
| 尝试安装 `wasm-bindgen-cli`/工具链后构建 | 违反“无未授权安装”与项目工具链约束 | |
| 使用盘上现有 2026-12-27 `target/web` bundle | 早于 Phase 4/后续 v1.1 代码，结果无效且误导 | |
| 用 `web.ps1 -Check` 或 native Story/真机结果填 Web 浏览器行 | `-Check` 仅 build/check，native 不能替代浏览器 host | |

**User's choice:** 未提问；选择诚实预检/blocker 路径，工具链实际可用时才执行 fresh bundle 浏览器矩阵。
**Notes:** 可用时记录 bundle mtime+SHA-256、前台可见浏览器、隔离 profile、零输入 live 事件、reconnect reload+probe、local vs NUL 非本地 `localStorage` key、≥4s settle + reload；headless/CDP 也标 `[Real-host — synthetic-attendance]`；人类浏览器验收保持 pending；整体 Web gate partial/boundary。

---

## 分层验收与 human-attended 边界（ACC-01..05）

| Option | Description | Selected |
|--------|-------------|----------|
| 新建 `12-ACCEPTANCE-MATRIX.md` + `12-HUMAN-ATTENDED-CHECKLIST.md` + `12-REAL-HOST-ACCEPTANCE.md`，HIST 观察仅追加到 `05-HIST-REGRESSION.md` dated 章节 | 全需求逐行标证据类别来源；human 清单完整且全部 pending；历史文件不改写 | ✓ |
| 把 synthetic/Story 结果并入 human gate 以关闭验收 | 跨级升级证据，违反 ACC-01/ACC-02..05 与项目硬规则 | |
| 只写一份汇总报告不拆分 human/真机/eval 记录 | 难以逐项审计证据类别与 blame，风险混淆人工与合成出席 | |

**User's choice:** 未提问；选择拆分记录 + 严格分标签 + 历史仅追加。
**Notes:** 每行证据类别用精确标签；`App::attended()` 非人类出席；无人类出席时不存在 human-attended pass；所有 human 项保持 `[pending (manual/human-attended)]` 且 gate `partial`/`human_needed`；最终 clean binary 重建并记录 SHA-256 后跑 native 冒烟。

---

## 单 owner 簿记对账（ACC-06）

| Option | Description | Selected |
|--------|-------------|----------|
| 单 owner 串行修改，改前 `<temp>/planning-backup/` 备份 + pre-edit SHA-256 清单；`04-IN-01`→`fixed`、`03-IN-01`→`fixed`（dated erratum + 活动链接修复）、`04-UAT` 追加 dated reconciliation、A-1 标 `superseded — removed by quick task 261229-w80`；不动 `04-VERIFICATION.md` `covered_files` | 内部一致、可恢复、保留历史真话；历史 SHA/时间戳/正文不改写 | ✓ |
| 直接重写历史 UAT/REVIEW 正文与状态 | 改写历史真话且 `covered_digest` 失效，违反 ACC-06 | |
| 只改 YAML 不改表/计数或不跑一致性检查 | 造成 disposition 表/YAML/计数不一致，触发审计失败 | |
| 不备份直接批量编辑 | 无恢复路径；与 ACC-06 改前备份要求冲突 | |

**User's choice:** 未提问；选择单 owner 备份后串行修订 + 一致性检查器验证。
**Notes:** 允许 token 仅 `open`/`fixed`/`skipped`/`deferred`；`04` 计数 `open:0 fixed:9 skipped:1 deferred:0 total:10`，`03` `open:0 fixed:7 skipped:0 deferred:0 total:7`；`03-IN-01` erratum 写正确命令 `git diff --name-only bbb22becbb..HEAD -- packages/desktop` 与归档路径；`04-UAT` 记录 G-04-4 closure 经 `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F（synthetic caveat）并让 Test 6/Web 对齐 EVL 实际 blocked/boundary；debug 文档仅更新指针/追加 closure，不猜未知枚举；`git diff --cached --name-only` 为空且临时文件清理。

---

## the agent's Discretion

- 用户已明确指示不提问；所有灰区（含产品/UX、hard-to-reverse 选择与评估边界）由 agent 按最优工程判断决定并记录于本日志与 CONTEXT。
- 精确 `V11_TEMP_DIAGNOSTIC_HOOK` 诊断实现与写调用计数暴露方式、`platform_mismatch_entries` 计数 helper 命名/位置、写阻断 helper 形态、各真机 harness/脚本与代理实现细节、记录文档内部章节排版与执行波次，留给 planner/executor 按现有代码风格与 `PITFALLS.md` 定稿。
- 不可达真机/工具链项（Web fresh bundle、OS-native Add picker、依赖人类判断的视觉/焦点/UIA 行）由 executor 诚实降级为 blocked/pending/not_observed，不扩大源码修改。

## Deferred Ideas

- 人类真实出席的 ACC-02/ACC-03/ACC-04/ACC-05 human 子行保持 `[pending (manual/human-attended)]`（gate `partial`/`human_needed`），本阶段只产出完整 checklist 与合成证据。
- 多窗口 field-level 合并、server-reported platform 新来源、跨 OS 远端实机（若环境缺失）不在本阶段实施，仅记录为评估残余边界。
- Web fresh bundle 因工具链 blocker 不可构建/观测时，浏览器行与 Web 非截断证明保持 blocked/pending 并记录精确 blocker；不授权安装工具链。
- OS-native Add picker/不可达焦点交互行保持 `not_observed`/pending；无新增越界功能，`@` 短路径维持 Closed / won't do。

## Decided autonomously

[auto] [`BootedDirty` 评估] — Q: "评估记录文件与证据组织怎么定？" → Selected: "新建 `12-EVL-BOOTEDDIRTY.md`，包含双 `Phase` 对照表、写跳过代码/真机结果、残余边界与分标签证据；不新增 Story variant" (reversible technical — decided autonomously: 仅新增文档与临时诊断观测（用后清理），可逆)
[auto] [`BootedDirty` 评估] — Q: "写跳过的语义比较基准是什么？" → Selected: "存储 JSON 经同一平台 `from_json_for` 解码后与候选文档 `==` 比较；stored `None`/不等才写，始终晋升 `Ready`" (reversible technical — decided autonomously: 局部 helper 与写分支改动，无存储 schema 变更)
[auto] [`BootedDirty` 评估] — Q: "无法完成诊断真机观测时怎么记录？" → Selected: "诚实标 `[Code audit]` 决策 + real-host timing `pending`，绝不从 Story/code audit 伪造 timing；诊断构建若使用则必须删 hook、grep 0、clean rebuild 记新 SHA" (reversible technical — decided autonomously: 纯评估/流程记录，可重复)
[auto] [`HostPlatform`] — Q: "`platform_mismatch_entries` 记在哪里、记什么形态？" → Selected: "`ScopeState` 非持久化 `usize` 计数，在 `install`/`hydrate_scope` 每个 raw decode 点用纯 helper 重建，排除所有平台都拒绝的垃圾；不进 `WorkspaceRegistry`/`PartialEq`/`to_json`/日志" (reversible technical — decided autonomously: 纯内存字段，不影响存储格式或公开协议)
[auto] [`HostPlatform`] — Q: "错配时 UI/写保护如何实现？" → Selected: "四个整文档写点统一跳过 `storage_write_json`，保留内存态行为；不新增 Toast/i18n/只读模式 UI，只更新文档限制与 workaround" (reversible technical — decided autonomously: 局部写门检查，不改 UI 或用户可见文案)
[auto] [`Web Phase 4`] — Q: "工具链缺失时如何处理？" → Selected: "记录精确 blocker（如 macOS `pwsh`/`wasm-bindgen 0.2.129` 缺失/不匹配）并把浏览器观测行标 blocked/pending；不安装工具链、不用旧 bundle、不用 native 结果替代" (reversible technical — decided autonomously: 评估边界选择，无源码影响)
[auto] [`Web Phase 4`] — Q: "若工具链可用，bundle 与观测怎么绑定？" → Selected: "fresh current bundle 重建后记录 mtime+SHA-256，隔离端口/前台可见浏览器 profile，逐项按 P-23 矩阵观测并标 `[Real-host — synthetic-attendance]`" (reversible technical — decided autonomously: 评估流程，可重跑)
[auto] [`分层验收`] — Q: "验收文档如何拆分？" → Selected: "`12-ACCEPTANCE-MATRIX.md`（全需求证据类别/来源/状态）、`12-HUMAN-ATTENDED-CHECKLIST.md`（ACC-02..05 human 清单）、`12-REAL-HOST-ACCEPTANCE.md`（真机 synthetic 记录）；`05-HIST-REGRESSION.md` 仅追加 dated 章节" (reversible technical — decided autonomously: 仅文档组织，不改变产品行为)
[auto] [`分层验收`] — Q: "真机 synthetic 记录中不可达项怎么标记？" → Selected: "实际观测到的才写 pass 并绑定 clean binary SHA；OS picker/水线 lift 等不可驱动场景保持 `not_observed`/pending 或引 Model/Story 证据，零伪造" (reversible technical — decided autonomously: 证据纪律，不升级类别)
[auto] [`簿记对账`] — Q: "改前如何保证可恢复？" → Selected: "`<temp>/planning-backup/` 备份目标文件并记录 pre-edit SHA-256 清单，单 owner 串行修改，不用 git checkout/reset" (reversible technical — decided autonomously: 临时备份与顺序约束，可核查)
[auto] [`簿记对账`] — Q: "活动 gate 链接修正范围？" → Selected: "仅修活动 gate/reconciliation/HIST/debug 文档中的 `.planning/phases/0[1-5]-...` 为 `.planning/milestones/v1.0-phases/...`，不编辑 `04-VERIFICATION.md` `covered_files`/`covered_digest`，不改历史 REVIEW/SUMMARY 正文" (reversible technical — decided autonomously: 文档指针修正，范围可审)
[auto] [`簿记对账`] — Q: "`03-IN-01` erratum 放哪里？" → Selected: "在当前 Phase 12 对账文档中写 dated erratum（含正确命令与归档路径），`03-REVIEW-DISPOSITION.md` IN-01 置 fixed 并引用该 erratum" (reversible technical — decided autonomously: 文档修订，可逆)
[auto] [`簿记对账`] — Q: "debug 文档如何更新？" → Selected: "更新 `session-list-event-flush-idle.md` 的 `next_action`/`verification` 指向遮挡伪影结论与 04-UAT Test 3 pass 已移出 Gaps；`session-row-focus-fallback-target.md` 追加 dated closure 指针，不改历史诊断正文；不冒险改未知枚举 `status`" (reversible technical — decided autonomously: 只追加/更新指针，可逆)
