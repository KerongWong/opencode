# Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账 - Research

**Researched:** 2027-01-02
**Domain:** Bounded evaluations (`BootedDirty`, Web Phase 4, `HostPlatform`), layered evidence-classed acceptance with human-attendance boundary, and single-owner bookkeeping reconciliation (OpenCode Rune `packages/desktop`, Workspace Registry v2 v1.1)
**Confidence:** HIGH for code, environment, and bookkeeping facts verified this session; MEDIUM/LOW only for intentionally unobserved evaluation outcomes (Web browser observations, human-attended rows, and live-only probes) which must remain `blocked`/`pending` per CONTEXT.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### `BootedDirty` 评估与 DC-27 写跳过（EVL-01）
- 在 `lib.rs` `hydrate_scope` 的 `ready` 分支 `phase_tag == 2`（`BootedDirty → Ready`）落实 `DC-27` 最小写跳过：始终把候选文档晋升为 `Phase::Ready(current)`；在调用 `storage_write_json` 前读取一次 `host.storage_read_json(STORAGE_NAMESPACE, &key)`，以与候选文档同一 `HostPlatform` 解码/规范化后的文档语义相等判断是否跳过写入（stored 为 `None` 或语义不等才写一次；**不**做字段级合并、**不**新增第二份存储读取，**不**改变 `persists()`/`Booted`/`BootedDirty` 非降级语义）。整文档覆盖并发 `Early → Ready` 外部存储变更仍作为未解决边界写入评估记录，不声称安全合并。 — **Reversibility:** costly — 改变 `BootedDirty → Ready` 的持久化写调用契约，评估、真机写计数与后续回归都绑定该行为；回退需同步改评估记录与验证证据
- 评估证据方式（后述“Decided autonomously”中锁定）：优先按 `PITFALLS.md` P-21 执行带 `V11_TEMP_DIAGNOSTIC_HOOK` 标记的临时诊断构建真机观测（3s `storage_ready` 门、warm `boot`、Case 1 早编辑保留并只写一次、Case 2 早编辑回退到 boot 值验证写跳过，用诊断写调用计数而非只看 SQL `updated_at`）；若当前环境无法完成该真机观测，则诚实记录 `[Code audit]` 决策 + 真机 timing `pending`，绝不从 Story/code audit 伪造 timing。无论哪条路径：绝不把 Story 作为 `BootedDirty` 证据（`persists()==false` 恒 `Ready`，进不了 `Booted`/`BootedDirty`）；绝不单靠 SQL `updated_at` 证明零写调用；诊断构建用后必须删 hook、grep 零匹配、clean rebuild 记新 SHA 并单独标注。
- 评估记录 `12-EVL-BOOTEDDIRTY.md` 必须包含：storage 自有 `Phase` 与 feature `Phase` 对照表（native `Booted`/`BootedDirty` 路径、storage `Early` 窗口 `boot_packet()==None` 且 `is_ready()==false` 时 feature `Booted` 暂停持有 pre-`Early` 快照、wasm/Web `boot_packet()` 恒 `None` 故 `Waiting → Ready` 直进且永不进 `Booted`/`BootedDirty`）；固定行为声明（pre-Ready 变更保持 `BootedDirty`、不被 pre-edit 存储覆盖、Ready 时最多一次写）；写跳过结果与残余边界；证据类别标签与命令/SHA/时间。

#### `HostPlatform` DC-15 Option B 非截断边界与写保护（EVL-03）
- 保持 `HostPlatform::current()` 与 `REG-02` 路径规范化/身份来源源码逐字不变；不改 `HostPlatform` 枚举结构、不新增 server-reported platform 来源、不改变 `from_json_for` 丢弃非法/他平台路径的 decode 语义，确保 `Path boundaries` Story 的垃圾拒绝期望字节不变；`ScopeState` 当前只依赖稳定的 compile-target `host_platform()`（适配器代码审计确认无 mid-session flip），文档记录若未来接入服务器平台来源必须“首次 decode 前解析、按 scope 存储、切换前全量重解码”，本阶段不实施。 — **Reversibility:** costly — `REG-02` 身份与 `HostPlatform` 行为被既有全部验收/持久化键绑定；Option B 写入边界与文档限制一旦发布即成为用户可见契约
- `platform_mismatch_entries` 为 `ScopeState` 上**非持久化**内存字段（计数即可，如 `usize`，不进入 `WorkspaceRegistry`/`PartialEq`/`to_json`、不写入任何日志/错误字符串），在 `install` 与 `hydrate_scope` 每个原始 `Value` 解码点从同一 raw 值重建：统计 `WorkspaceEntry::from_json` 结构有效、在当前平台 `registrable()` 为 false、但至少对另一个 `HostPlatform` 变体 `registrable()` 为 true 的原始 entry 数（明确排除相对/空/空白/device/pseudo-UNC 等所有平台都拒绝的垃圾）。纯 helper 放在 `model.rs`/`path.rs` 现有边界附近，不新建模块。
- 写保护门覆盖该 scope 的**全部整文档 `to_json()` 存储写入点**：`actions::commit_candidate` Ready 写、`scroll::persist_user_offset` Ready 写、`maintenance::clean_orphan_expanded` 写、`lib.rs` `BootedDirty → Ready` 晋升写；只要 `platform_mismatch_entries > 0`，这些点必须继续内存态更新（或按现有 no-op 语义）但**绝不调用** `storage_write_json`，使 storage `value` 字节与 `updated_at` 保持原样、foreign 记录不被截断。不改 `remove` Locked ADR 语义、不新增 UI/Toast/i18n/`notReady` 提示；mismatch scope 上用户编辑仅内存生效且不持久化的限制写入评估记录与规避说明（使用匹配服务器 OS 的原生客户端；Web 仅用于 POSIX-hosted server；跨 OS 远端 scope 避免在错配客户端持久化修改）。 — **Reversibility:** costly — 写阻断影响所有文档写入路径并决定持久化数据是否保留；错误放开会直接造成已证实的跨平台静默截断数据丢失
- 评估记录 `12-EVL-HOSTPLATFORM.md`：dated，列明两类限制与 workaround（wasm32/Web `HostPlatform::current()` 恒 `Linux`，Windows-hosted server 的 `D:\`/UNC 路径被拒收；native 跨 OS 远端 scope 使用客户端编译 OS 风味），声明 Web Windows-path 与跨 OS gate 为 `boundary-protected`/`blocked`/pending，绝不标功能 pass；验证 = `[Code audit]` + 隔离真机 synthetic-attendance 非截断探测（native POSIX SQLite seed 合法 POSIX entry 与合法 Win32 entry + `expanded`，执行滚动/折叠/维护/重命名/添加等写尝试后，存储 `value` 字节与 `updated_at` 不变、foreign 记录仍在；Web localStorage 非截断只在 EVL-02 fresh bundle 可用时观测，否则随 EVL-02 blocker 标 blocked）。`Path boundaries` Story 不改。

#### Web Phase 4 评估（EVL-02）
- 预检从 `packages/desktop` cwd 执行并原样记录：`pwsh`/等价 web check（wasm32 `cargo check` + `bun scripts/web-clock.ts`）、`wasm-bindgen --version` 必须匹配 `Cargo.lock` 的 `0.2.129`、wasm32 target 可用；**绝不**未经授权运行 `cargo install`/`rustup` 安装或升级工具链，**绝不**使用盘上 2026-12-27 旧 `target/web` bundle（早于 Phase 4），也绝不以 `web.ps1 -Check`、native Story/真机结果冒充浏览器观测。若 `pwsh` 缺失（当前 macOS 环境已确认 `pwsh not found`、`wasm-bindgen not found`），用现有等价 bash/Node 组成命令记录 `[Build/check]`，并在复检 PATH/cargo home 仍无所需 `wasm-bindgen 0.2.129` 时记录精确 blocker、将浏览器观测行标 `blocked`/`pending`。
- 若工具链实际可用：构建 fresh current bundle（记录命令、bundle 文件清单、`app_bg.wasm` 新 mtime + SHA-256），隔离端口 serve，隔离前台可见浏览器 profile（WebGPU 正常初始化、不节流 rAF）；种子/服务器使用中性 POSIX 路径与 neutral session IDs。观测矩阵按 `PITFALLS.md` P-23 覆盖：exact-directory root/non-archived/active-server 过滤+activity desc/id asc+≤50 cap、非交互空行；status priority/glyph/token、muted 抑制、open read-clear、单主标记；4-bucket relative time 与分钟推进；零输入 live create/delete/archive/rename 与不复活；reconnect 重载 open 行 + scope 重探测；本地与独立非本地 server scope 的 `localStorage` key 形态（local `opencode.global.dat:workspace-registry.v1` 无 NUL，非本地 `opencode.global.dat:<scope>\u0000workspace-registry.v1` 含 NUL，切换/写隔离/≥4s settle + `visibilitychange`/`pagehide` reload 与 no-change reload 字节一致）；`ServerKey` wasm 字符串相等审计（若出现空列表则仅在适配器归一 canonical key，重 build 重测；不散落 `cfg(wasm32)` 比较）。
- 记录 `12-EVL-WEB-PHASE4.md`：dated，bundle mtime/SHA、命令输出、每条观测的证据类别（浏览器 agent 驱动一律 `[Real-host — synthetic-attendance]`，即便 headless/CDP）、blocker 与 blocked/pending 行、人类浏览器验收保持 `[pending (manual/human-attended)]`；总体 Web gate 只要 `HostPlatform` 限制或人类项未过就报 `partial`/boundary，不报无保留 pass。

#### 分层验收、真机 synthetic 证据与 human-attended 边界（ACC-01..05）
- 建立 `12-ACCEPTANCE-MATRIX.md`：为 v1.1 全部需求 ID（WAT-01..12、AOP-01..12、AVL-01..14、ORM-01..09、DBT-01..05、EVL-01..03、ACC-01..06）逐行记录明确证据类别、可核验来源（Phase 6–11 验证/摘要/评审 + Phase 12 新记录）、状态；零跨级升级；`App::attended()` 只是写许可绝不当作人类出席；人类未出席的行保持 `[pending (manual/human-attended)]` 且 gate 不以 Story/code audit/synthetic 关闭。
- 建立 `12-HUMAN-ATTENDED-CHECKLIST.md`：完整覆盖 ACC-02（HIST-01..05 live ON/OFF，含官方 copy/fork/revert/Undo/snapshot Git vs 非 Git 限制/Toast/失败超时/子会话限制）、ACC-03（light/dark/night-sky/raised、Arabic RTL/LTR、136/200/248/640pt、Narrow 740/1000、reduced-motion、Show more/lifted、unavailable、maintenance footer/dialog、status icon/11px tabular age、无截断/遮挡/基线跳动）、ACC-04（键盘纯操作、UIA 角色/名称/描述、unavailable header 不展开、Show more 焦点环与隐藏时焦点落点、对话框默认 Cancel/trap/Escape/外部点击/精确 trigger 焦点归还、server-switch/mode-off 关闭未提交对话框）、ACC-05 human 子行（Inbox removed-workspace 可达/深链/re-add 身份、显式用户操作失败的非阻塞 Toast、快速交错 scope/mode/add/picker/probe 压力、官方 Tabs/Sessions/Projects ON/OFF 全量手动回归）；映射 backlog 999.1/999.3/999.5/999.6/999.8/999.11/999.12/999.13 的 human 部分。每条初始/本次保持 `[pending (manual/human-attended)]`，并记录要求：若真实人类出席，记录 date、clean binary SHA-256、`attendance: human-attended live`、presets/flags、具体观察 notes 与结果。
- 建立 `12-REAL-HOST-ACCEPTANCE.md`：在最终 clean binary 上按隔离 `RUNE_DIRS_ROOT` + scratch server DB/ports + 中性路径/IDs 记录 agent-run `[Real-host — synthetic-attendance]`：
  - 原生 SQLite 完整退出（官方 quit path、exit code 0、无非正常杀进程）与重启：persisted `expanded`、orphan cleanup 结果跨重启存活、cleanup 保留 entries/removedAt/scrollTop、pre-hydration seeds 不被覆盖；恢复前若 scratch 曾 seed，先导出原 `value` 到 `<temp>` 备份。
  - 本地 scope + 真实独立非本地 HTTP `opencode serve`（非两个本地 sidecar）作用域隔离：SQL 两 key（`workspace-registry.v1` 与含 NUL 的 `<scope>\0workspace-registry.v1`）独立读写、互不串写；Web `localStorage` reload 仅在 EVL-02 fresh bundle 可用时纳入，否则显式 blocked/pending。
  - 零变更操作矩阵（每次 ≥4s write-behind settle 后正常退出，再离线只读 SQL 比对 `value` SHA-256 与 `updated_at` 并配对代码写门证据）：0-orphan cleanup、重复 remove、重复可见 Add、未变 rename、Remove Cancel、不可用探针翻转/不可用 header 点击、Waterline Show more 点击/auto-lift（尝试真实交互；不可达则诚实 pending 引纯机 Model/Story 证据）；mode-off 零 Registry 读/写且官方 Tabs/Sessions/Projects 不回归；操作官方打开/ACT-05 时按 identity invariants 断言（project name/icon/worktree/time_archived/vcs 不变、`time_active` 仅官方打开可动）。
  - 尝试 Phase 10 backlog 999.7 real-host Add flow 与 Phase 11 backlog 999.14（variant 11 完整脚本矩阵 + variants 0..10 baseline/no-op 回归、post-WR-01 binary 重跑，临时脚本用后删除）；OS-native picker 仍不可 inspect 驱动时保持诚实 `not_observed`/pending，不伪造。HIST-01..05：若有可脚本化实时通道则在隔离 native `--live` + 隔离 server + `<temp>` 代理下记录 agent-run `[Real-host — synthetic-attendance]` 观测并**追加** dated 章节到 `05-HIST-REGRESSION.md`（绝不改动历史 `None was observed in Phase 5` 等原文；官方 copy/revert 路径 diff 必须保持空）；任何未实际观测行保持 pending，人类 ON/OFF 行仍为 `[pending (manual/human-attended)]`。
  - ACC-01 终检在 `packages/desktop` cwd：`cargo build -p opencode-desktop`、feature clippy `-D warnings`、web check（`pwsh scripts/web.ps1 -Check` 或记录 macOS `pwsh` 缺失下的等价 wasm32 check + `bun scripts/web-clock.ts`）、guardrails 14/14（`pwsh scripts/guardrails.ps1` 或记录 `bash scripts/guardrails.sh` 等价）、手工只读 untracked `.rs` 检查（<=800 raw lines、无 `#[test]`/`#[cfg(test)]`/test 路径、无 `use crate::*`、`#![forbid(unsafe_code)]`、folder-shape）、`git diff --cached --name-only` 为空、`requirement-v2.md`/`requirement.md`/参考图未改、隐私扫描（无个人路径/真实 session ID/凭据/tailnet hostname；`password=` 一律 `<redacted>`）、临时脚本/截图/dump 全在 `<temp>` 并清理、最终 clean binary 重建并记录 SHA-256、在其上跑 native 冒烟（Custom sidebar 渲染、Show more、不可用行/菜单、普通 remove 留孤儿/维护 API、正常退出后 `workspace-registry.v1` 解析符合预期）。若早期观测在旧 binary，重跑受影响行或显式列出 build-skew，绝不暗示同一 binary。

#### 单 owner 簿记对账（ACC-06）
- 改前把全部待改 `.planning` 目标文件备份到 `<temp>/planning-backup/` 并记录 pre-edit SHA-256 清单；按单一 owner 串行顺序修改（不与其它写 `.md` 任务并行），修改前先完成相关代码核验；不得用 `git checkout`/`git reset`；完成后保留/清理 temp 规则按临时文件清理，记录实际备份路径与哈希。 — **Reversibility:** costly — 直接修订历史验收与 disposition 记录；必须保持历史真话与内部一致，错误写入会污染里程碑审计
- `04-REVIEW-DISPOSITION.md`：先复核当前代码（`with_scroll_top`/`version()`/`project::is_visible_row` 零调用、JSON `"version"` 仍在、零 `#[allow(dead_code)]`、clippy clean；Phase 11 已清理）再仅把 `IN-01` 置 `fixed`，Source 说明 Phase 6 `attempt` 部分与 Phase 11 helper/version 清理（引用当前行/命令证据），更新 YAML disposition、表行与 frontmatter 计数为 `open:0, fixed:9, skipped:1, deferred:0, total:10`；其它历史行正文/Source 不改写；只用允许 token `open`/`fixed`/`skipped`/`deferred`，`WR-01` 保持 `skipped`（Source 保留 261229-w80）。
- `03-REVIEW-DISPOSITION.md`：在当前对账文档写入 dated `03-IN-01` erratum（正确命令 `git diff --name-only bbb22becbb..HEAD -- packages/desktop`、归档路径 `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md`、说明归档 SUMMARY 历史正文不改写、行号引用漂移以当前核对为准），把 `IN-01` 置 `fixed` 并在 Source 指向 erratum；只改 YAML disposition、表行与 frontmatter 计数为 `open:0, fixed:7, skipped:0, deferred:0, total:7`；历史 `WR-*`/`IN-02`/`IN-03` 内容不改写。四份/相关 disposition 与 `04-UAT` 计数用 `PITFALLS.md` §1.3 Node 一致性检查器验证输出 OK。
- `04-UAT.md`：保留原 `reported` 历史文本与 Tests 1–6 原始结果正文；追加 dated reconciliation 章节并把 frontmatter `status` 收敛到合法值（不再停在未对账的 `diagnosed`；按实际 G-04-4 已闭合但 Test 6/Web/BootedDirty 仍 boundary/blocked 的语义选择合法的 `partial` 或按 schema 允许的完整状态，禁止制造 all-pass）；G-04-4 记录 closure 来源 `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F（明确 synthetic-attendance caveat，不改写历史 `failed` 原因文字，可增设 resolved 记录），Test 6/Web 行对齐实际 EVL-02/EVL-03 结果（`blocked`/boundary/`pending`，绝不 all-pass）；底部陈旧“only G-04-4 remains”指针被 reconciliation 章节明确 supersede（历史行保留或仅加 dated 注记，不改写历史观察）。
- 活动 gate/HIST/debug 文档：`05-REAL-HOST-GATE.md:59` A-1 Open tabs strip 行改为 `superseded — removed by quick task 261229-w80`（绝不标 pass/pending）；修正活动 gate/reconciliation 文档中 `.planning/phases/0[1-5]-...` 链接为 `.planning/milestones/v1.0-phases/...`（至少 `05-REAL-HOST-GATE.md:21` 等；历史 `04-REVIEW.md`/`03-01-SUMMARY.md` 正文不动，不编辑 `04-VERIFICATION.md` `covered_files` 或 `covered_digest`）；已交付 v1.1 项只指向真实存在的 v1.1 记录，人类未出席项仍 `pending (manual/human-attended)`，gate 状态保持 `partial`/`human_needed`；`.planning/debug/session-list-event-flush-idle.md` 顶部 `next_action` 与 `## Resolution` `verification` 更新为指向 G-04-3 遮挡伪影结论/04-UAT Test 3 pass 已移出 Gaps（frontmatter `status` 仅当确认 GSD 合法性后修改，否则保留原合法 `status` 并加 `resolution_status: disproven_artifact` 与日期说明）；`session-row-focus-fallback-target.md` 增加 dated closure 指针指向 G-04-4 闭环/Phase 12 对账，不改历史诊断正文。
- 最终只读卫生：`git diff --exit-code` 验证 `requirement-v2.md`/`requirement.md`/参考图、feature `Cargo.toml`、`packages/core|server|protocol|schema`、features mentions/history、session-view timeline、react.rs、Rune rev pin diff 为空；`V11_TEMP_DIAGNOSTIC_HOOK`、测试属性、个人路径 grep exit 1；`git diff --cached --name-only` 空；工作树仅保留预期未提交产物（既有 261230-jnp planning 项与 Phase 6–12 未提交改动原样）。

### Decided autonomously
- [`BootedDirty` 评估] Q: "评估记录文件与证据组织怎么定？" → Selected: "新建 `12-EVL-BOOTEDDIRTY.md`，包含双 `Phase` 对照表、写跳过代码/真机结果、残余边界与分标签证据；不新增 Story variant" — 仅新增文档与临时诊断观测（用后清理），可逆
- [`BootedDirty` 评估] Q: "写跳过的语义比较基准是什么？" → Selected: "存储 JSON 经同一平台 `from_json_for` 解码后与候选文档 `==` 比较；stored `None`/不等才写，始终晋升 `Ready`" — 局部 helper 与写分支改动，无存储 schema 变更
- [`BootedDirty` 评估] Q: "无法完成诊断真机观测时怎么记录？" → Selected: "诚实标 `[Code audit]` 决策 + real-host timing `pending`，绝不从 Story/code audit 伪造 timing；诊断构建若使用则必须删 hook、grep 0、clean rebuild 记新 SHA" — 纯评估/流程记录，可重复
- [`HostPlatform`] Q: "`platform_mismatch_entries` 记在哪里、记什么形态？" → Selected: "`ScopeState` 非持久化 `usize` 计数，在 `install`/`hydrate_scope` 每个 raw decode 点用纯 helper 重建，排除所有平台都拒绝的垃圾；不进 `WorkspaceRegistry`/`PartialEq`/`to_json`/日志" — 纯内存字段，不影响存储格式或公开协议
- [`HostPlatform`] Q: "错配时 UI/写保护如何实现？" → Selected: "四个整文档写点统一跳过 `storage_write_json`，保留内存态行为；不新增 Toast/i18n/只读模式 UI，只更新文档限制与 workaround" — 局部写门检查，不改 UI 或用户可见文案
- [`Web Phase 4`] Q: "工具链缺失时如何处理？" → Selected: "记录精确 blocker（如 macOS `pwsh`/`wasm-bindgen 0.2.129` 缺失/不匹配）并把浏览器观测行标 blocked/pending；不安装工具链、不用旧 bundle、不用 native 结果替代" — 评估边界选择，无源码影响
- [`Web Phase 4`] Q: "若工具链可用，bundle 与观测怎么绑定？" → Selected: "fresh current bundle 重建后记录 mtime+SHA-256，隔离端口/前台可见浏览器 profile，逐项按 P-23 矩阵观测并标 `[Real-host — synthetic-attendance]`" — 评估流程，可重跑
- [`分层验收`] Q: "验收文档如何拆分？" → Selected: "`12-ACCEPTANCE-MATRIX.md`（全需求证据类别/来源/状态）、`12-HUMAN-ATTENDED-CHECKLIST.md`（ACC-02..05 human 清单）、`12-REAL-HOST-ACCEPTANCE.md`（真机 synthetic 记录）；`05-HIST-REGRESSION.md` 仅追加 dated 章节" — 仅文档组织，不改变产品行为
- [`分层验收`] Q: "真机 synthetic 记录中不可达项怎么标记？" → Selected: "实际观测到的才写 pass 并绑定 clean binary SHA；OS picker/水线 lift 等不可驱动场景保持 `not_observed`/pending 或引 Model/Story 证据，零伪造" — 证据纪律，不升级类别
- [`簿记对账`] Q: "改前如何保证可恢复？" → Selected: "`<temp>/planning-backup/` 备份目标文件并记录 pre-edit SHA-256 清单，单 owner 串行修改，不用 git checkout/reset" — 临时备份与顺序约束，可核查
- [`簿记对账`] Q: "活动 gate 链接修正范围？" → Selected: "仅修活动 gate/reconciliation/HIST/debug 文档中的 `.planning/phases/0[1-5]-...` 为 `.planning/milestones/v1.0-phases/...`，不编辑 `04-VERIFICATION.md` `covered_files`/`covered_digest`，不改历史 REVIEW/SUMMARY 正文" — 文档指针修正，范围可审
- [`簿记对账`] Q: "`03-IN-01` erratum 放哪里？" → Selected: "在当前 Phase 12 对账文档中写 dated erratum（含正确命令与归档路径），`03-REVIEW-DISPOSITION.md` IN-01 置 fixed 并引用该 erratum" — 文档修订，可逆
- [`簿记对账`] Q: "debug 文档如何更新？" → Selected: "更新 `session-list-event-flush-idle.md` 的 `next_action`/`verification` 指向遮挡伪影结论与 04-UAT Test 3 pass 已移出 Gaps；`session-row-focus-fallback-target.md` 追加 dated closure 指针，不改历史诊断正文；不冒险改未知枚举 `status`" — 只追加/更新指针，可逆

### the agent's Discretion
- 用户已明确要求本阶段不提问，所有灰区（含产品/UX 与 hard-to-reverse 选择）按上述最优工程判断锁定；planner/executor 可细化内部 helper 名称、计数/结构位置、记录文档内章节排版与执行波次顺序（只要求最终输出互不冲突、源码验收期冻结）。
- 精确诊断构建实现（`V11_TEMP_DIAGNOSTIC_HOOK` 加在适配器何处、如何暴露写调用计数/日志且不泄露路径/身份、3s 窗口的具体 clock/真实计时表达）由 planner/executor 按 `PITFALLS.md` P-21 与现有适配器结构定稿；若不实施诊断构建走 code-audit-only，须在记录中显式说明原因与边界。
- 各真实主机脚本、代理、DOM/inspect 驱动的具体 harness 形态留在 `<temp>` 并由 executor 按现有可用工具实现；不可达项按决策诚实降级为 pending/blocked 而非扩大源码修改。
- 是否修 Web wasm `ServerKey` 相等问题由 executor 仅在 fresh Web 实测出现空列表且证据充分时按 P-23 在适配器内归一 canonical key，并重 build 重测；若 Web 被工具链 blocker 阻断则仅在 EVL-02 记录该未观测边界，不做投机修改。

### Specific Ideas (from CONTEXT)
- 用户明确指示：不提问，全部灰区按最佳工程判断决定并记录；因此以上所有区域决策与 Decided autonomously 均为锁定上下文，planner/executor 应直接执行，除非发现源码事实冲突并在 SUMMARY 记录原因。
- `BootedDirty` 诊断构建若做：hook 只加 `V11_TEMP_DIAGNOSTIC_HOOK` 标记行，强制 `storage_ready()` 在初始 boot packet 读取后 3s 返回 false（保留真实 `persists()==true`、不改 `packages/core` 存储引擎）；先 warm `boot` 确认 `Booted` 能看到预置标题；Case 1 早编辑（fold/rename）释放后正常退出 SQL 验证预置记录与早编辑均在；Case 2 早编辑后改回 boot 值用诊断写调用计数对照 SQL `value`/`updated_at`；结束 `rg -n "V11_TEMP_DIAGNOSTIC_HOOK" packages/desktop` exit 1、`git diff` 无 hook 残留、clean rebuild 新 SHA，后续 clean 证据与诊断证据分开标签。
- `HostPlatform` 非截断探测可用 native POSIX 隔离 scratch：seed SQLite `state` 一条合法 POSIX entry（如 `/work/alpha`）与一条合法 Win32 entry（如 `D:/work/win-seed`）+ 各自 `expanded`（并导出原 `value` 备份）；启动 clean binary，执行滚动/折叠/维护清理/重命名/添加等操作，≥4s settle 后正常退出；离线只读 SQL 验证 `value` 字节 SHA 与 `updated_at` 均未变、foreign 原始记录保留；Web localStorage 同场景仅在 EVL-02 fresh bundle 可运行时执行。
- Web EVL-02 预检当前 macOS 已知：`pwsh not found`、`wasm-bindgen not found`；executor 仍需再查 PATH/`~/.cargo/bin`/`cargo home` 是否已有 `0.2.129` 与 wasm target；不得安装；记录实际结果。fresh bundle 不存在时不要构建/不要引用盘上旧 bundle 结果。
- 真机 synthetic 验收必须把 agent 驱动交互一律标 `[Real-host — synthetic-attendance]`；即使窗口在前台、零输入观察窗口也不能写成 human-attended。人类 checklist 中每个未实际出席项保持 `[pending (manual/human-attended)]`，gate frontmatter 保持 `partial`/`human_needed`。无人类出席时不存在 `[Real-host — human-attended]` 记录；若未来有人类出席，按 date + clean binary SHA-256 + presets/flags + `attendance: human-attended live` + 具体观察笔记记录。
- 簿记修改前备份所有目标 `.planning` 文件到 `<temp>/planning-backup/` 并保存 pre-edit SHA-256 清单；修改只用 `edit` 定点进行，保留历史正文、时间戳、SHA；不要碰 `04-VERIFICATION.md` 与归档 `v1.0-MILESTONE-AUDIT.md`/`v1.0-REQUIREMENTS.md`；`03-IN-01` erratum 使用正确命令 `git diff --name-only bbb22becbb..HEAD -- packages/desktop` 与归档路径，不重写 `03-01-SUMMARY.md` 历史 prose。
- 最终 clean source 重建前确认所有源码修改（写跳过、mismatch 字段/写门、可能的 wasm key 归一）已冻结；后续只读卫生核验与最终 binary SHA-256 记录是唯一最终构建声明；早期观测若在旧 binary 则显式记录 build-skew 并在受影响行重跑或标旧。
- 隐私与清理：所有脚本/报告/截图/SQL dump/代理仅放批准的外部 `<temp>`（优先 `/private/var/folders/.../T/opencode` 或对应平台 temp）；记录中用中性 `/work/...`、`D:/work/...`、`ses_v11_*`；`password=` 一律 `<redacted>`；完成后删除临时脚本与 dumps（记录的哈希/摘录可留），确保 repo 内无临时文件。

### Deferred Ideas (OUT OF SCOPE)
- 人类实际出席的 ACC-02/ACC-03/ACC-04/ACC-05 human 子行在真实人类完成观察前保持 `[pending (manual/human-attended)]`，整体 gate `partial`/`human_needed`；本阶段只能产出完整 checklist、agent synthetic 记录与诚实 pending，不能关闭 human gate。
- 多窗口/并发 `Early → Ready` 的 field-level 文档合并、server-reported platform 新来源、跨 OS 远端实机 server（若环境无 Linux 远端）不在本阶段实现，仅作为有界评估的残余边界文档化。
- Web fresh bundle 若因工具链 blocker（`pwsh`/`wasm-bindgen 0.2.129` 缺失）无法构建/观测，浏览器真机行与 Web 非截断证明保持 `blocked`/`pending` 并记录精确 blocker，不升级为 pass；不授权安装工具链。
- OS-native Add picker 不可 inspect 驱动导致的 Phase 10 real-host add-flow 行、以及任何当前 harness 不可达的焦点/视觉交互行仍保持 `not_observed`/pending 并引用已有 Model/Story/代码证据，不伪造观测。
- 无新增能力；讨论未产生新功能或超出 Phase 12 范围的修改（`@` 短路径保持 Closed / won't do）。

</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| EVL-01 | Dated `BootedDirty` evaluation record; DC-27 minimal write-skip in `hydrate_scope` `phase_tag == 2`; dual Phase table; diagnostic-build timing if feasible; never Story/SQL-only proof | `hydrate_scope` current branch, exact `storage.rs` `Phase`/`boot_packet`/`is_ready` lines, diagnostic hook rules, residual `Early → Ready` boundary |
| EVL-02 | Dated Web Phase 4 evaluation on fresh current bundle; P-23 matrix; toolchain blocker recorded; no old bundle/native substitute; browser observations synthetic vs human boundary | Verified macOS environment: `pwsh` absent, `wasm-bindgen` absent, `target/web` absent, wasm32 target present for 1.99.1; exact equivalent commands; `ServerKey`/scope key forms; blocker template |
| EVL-03 | `HostPlatform` DC-15 Option B documented boundary + non-persistent `platform_mismatch_entries` + all-write-point truncation protection; `Path boundaries` unchanged | Exact `HostPlatform`/`registrable`/`from_json_for`/`to_json` lines; all four `storage_write_json` call sites; helper placement/privacy; non-truncation probe protocol |
| ACC-01 | Layered evidence classes, zero upgrades; build/clippy/web-check/guardrails/manual untracked check/privacy/git hygiene; clean binary + smoke | Exact commands/conventions from Phase 6–11, environment availability, PITFALLS §1.1–§1.2, line budgets |
| ACC-02 | `[pending (manual/human-attended)]` human HIST-01..05 ON/OFF checklist | HIST nuances P-20 and `05-HIST-REGRESSION.md` historical lines; complete checklist scope |
| ACC-03 | `[pending (manual/human-attended)]` human theme/RTL/width/narrow/reduced-motion/visual checklist | Checklist scope from CONTEXT + P-20/P-24 attendance labels |
| ACC-04 | `[pending (manual/human-attended)]` human keyboard-only/UIA checklist | Checklist scope + P-24 focus/UIA boundaries; existing `04-02-SUMMARY` Cases A–F synthetic only |
| ACC-05 | Agent synthetic real-host persistence/isolation/restart/zero-change records + human sub-rows pending | Isolated harness protocol, scope/key facts, zero-change matrix, backlog mapping |
| ACC-06 | Single-owner truthful bookkeeping reconciliation (04/03 dispositions, 04-UAT, active gate/HIST/debug, erratum, A-1 superseded, archived links, immutable 04-VERIFICATION) | Exact current files/line numbers/counts, §1.3 Node checker, UAT `resolved_by` rule, debug status enum nuance, backup/edit discipline |

</phase_requirements>

## Summary

Phase 12 is a bounded close-out phase: two small feature-crate changes (EVL-01 write-skip, EVL-03 mismatch write protection), three dated evaluation records, three acceptance record documents, and a single-owner reconciliation edit pass over archived v1.0 bookkeeping. No new dependency, Story variant, `App` field, UI/i18n, or automated test is allowed.

**Primary recommendation:** Freeze the code changes first (EVL-01 + EVL-03), then run the final clean build/checks on that frozen tree, record EVL-02 as blocked by the verified missing toolchain (no install), collect only agent-observed native synthetic-attendance evidence for EVL-01/EVL-03/ACC-05, write all new Phase 12 documents, and do all ACC-06 edits last, serially, after a `<temp>/planning-backup/` + SHA-256 manifest. Never claim Web browser observation, human-attended pass, or SQL `updated_at`-only zero-write proof.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| `BootedDirty → Ready` promotion + DC-27 equality skip | Feature crate (`lib.rs`/`state.rs`/`model.rs`) | Adapter storage port (`workspace/registry.rs`) | Hydration state machine and document semantics live in the feature; adapter only reads/writes storage JSON. |
| `platform_mismatch_entries` counting + write gate | Feature crate (`state.rs`/`model.rs`/`actions.rs`/`scroll.rs`/`maintenance.rs`/`lib.rs`) | Adapter `host_platform()` (unchanged) | Raw decode and all whole-doc writes are feature-owned; adapter exposes storage and stable compile-target platform. |
| Web Phase 4 evaluation | Docs/evidence (Phase 12 record) | Build/check tooling (`cargo`/`bun`) | No source change expected; browser observation is blocked by missing `pwsh`/`wasm-bindgen`/bundle. |
| Layered acceptance + human boundary | Phase 12 planning docs | Phase 6–11 evidence docs | Evidence classes stay separated; human rows remain pending. |
| Native synthetic real-host acceptance | Executor temp harness + `12-REAL-HOST-ACCEPTANCE.md` | Existing app binary/SQLite + official quit path | Agent-run observations must be labeled `synthetic-attendance`; OS-native picker remains `not_observed`. |
| Bookkeeping reconciliation | `.planning` docs (04/03 dispositions, 04-UAT, 05 gate/HIST, debug) | Phase 12 reconciliation doc | Single owner sequential edits after code verification; historical claims/SHA/digest immutable. |

## Standard Stack

No external packages are added in Phase 12; dependency installation is forbidden by `packages/desktop/AGENTS.md` and Phase 12 CONTEXT. Existing stack facts:

| Tool / Library | Version / State | Purpose | Evidence |
|---|---|---|---|
| Rust desktop workspace | `rust-toolchain.toml` pins `1.99.1`; installed; `cargo` in PATH reports default 1.93.1 but `packages/desktop` uses 1.99.1 | Build/check EVL-01/EVL-03 and ACC-01 | [VERIFIED: packages/desktop/rust-toolchain.toml:1-4; shell `rustup toolchain list`; `cargo --version`] |
| `wasm32-unknown-unknown` target | Installed for `1.99.1-aarch64-apple-darwin` | Equivalent `web.ps1 -Check` wasm check | [VERIFIED: shell `rustup run 1.99.1 rustup target list --installed` → `aarch64-apple-darwin`, `wasm32-unknown-unknown`] |
| `wasm-bindgen` CLI | Missing (`command -v wasm-bindgen` fails; no match under `~/.cargo`) | Fresh Web bundle build (EVL-02) | [VERIFIED: shell `command -v wasm-bindgen`, `ls ~/.cargo/bin`] |
| `pwsh` | Missing (`pwsh not found`) | Exact PowerShell check scripts | [VERIFIED: shell `command -v pwsh`] |
| `bun` / `node` / `git` | bun 1.3.14, node v26.7.0, git 2.50.1 | Scripts, guardrails, temp harness, read-only checks | [VERIFIED: shell versions] |
| Web bundle | `packages/desktop/target/web` absent | EVL-02 served browser observations | [VERIFIED: shell `ls packages/desktop/target/web` → No such file or directory] |
| Existing desktop binary | `packages/desktop/target/debug/opencode-desktop`, SHA-256 `052c31e921a21e54d4e58d0734962d35d27b87f600092206654e87f03b540cc7`, mtime Jan 2 04:12 | Baseline only; must be rebuilt after frozen Phase 12 source edits for final acceptance | [VERIFIED: shell `shasum -a 256` / `ls -la`] |
| `serde_json`, `opencode_kernel`/`opencode_kit` | Existing workspace dependencies | Document JSON, `StateSlots`, server scope/key types | [VERIFIED: Cargo/source tree] |

### Package Legitimacy Audit

**Not applicable** — Phase 12 installs no external package and must not run `cargo install`/`rustup` installs or change dependencies. `[CITED: .planning/phases/12-owner/12-CONTEXT.md:34, EVL-02; packages/desktop/AGENTS.md]`

## Exact Current Code Facts

### EVL-01: `hydrate_scope` and storage phases

- Feature `Phase` variants are `Waiting | Booted(WorkspaceRegistry) | BootedDirty(WorkspaceRegistry) | Ready(WorkspaceRegistry)`; `document()`/`document_mut()` are `pub(crate)`. `[VERIFIED: packages/desktop/features/workspace-registry/src/state.rs:19-44]`
  > `pub(crate) enum Phase {` / `Waiting,` / `/// Hydrated from the boot packet; storage is not ready yet and writes are still suppressed.` / `Booted(WorkspaceRegistry),` / `BootedDirty(WorkspaceRegistry),` / `Ready(WorkspaceRegistry),` / `}`
- `hydrate_scope(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope) -> bool` spans `lib.rs:91-234`:
  - non-persistent branch inserts `Phase::Ready(WorkspaceRegistry::default())` `:93-102`;
  - `phase_tag` maps `Waiting→0, Booted→1, BootedDirty→2, Ready→3` `:106-111`;
  - **`ready` + `phase_tag == 2` branch** `:116-139`: calls `scope_state.sync_scroll()` (`:125`), builds `value = doc.to_json()` (`:127`), clones current doc, sets `Phase::Ready(current)` (`:134`), then **unconditionally** calls `host.storage_write_json(STORAGE_NAMESPACE, &key, &value)` (`:137`);
  - ready `0 | 1` branch raw decode at `:141-150`, `raw_protected` at `:147-150`, replaces `Phase::Ready(doc)` at `:166`;
  - boot branch (`boot && phase_tag == 0`) raw decode at `:189-198`, `raw_protected` at `:195-198`, sets `Phase::Booted(doc)` at `:209`.
  `[VERIFIED: packages/desktop/features/workspace-registry/src/lib.rs:91-234]`
- `install` (Story/fixture helper) decodes raw with `WorkspaceRegistry::from_json_for(value, platform)`, builds `ScopeState::new(Phase::Ready(doc))`, sets `raw_protected = raw_protected_keys(value, platform)` `[VERIFIED: lib.rs:82-89]`. There are exactly three in-repo raw decode sites for `from_json_for`/`raw_protected_keys` in this feature: `install`, `hydrate_scope` ready branch, `hydrate_scope` boot branch (plus Story fixtures). `[VERIFIED: grep results; lib.rs:82-89,141-150,189-198]`
- `ScopeState` currently holds `phase`, `generation`, `scroll`, `sessions`, `availability`, `add_open`, `add_open_fetched`, `waterlines`, `spelling_checked`, `spelling_stamp`, `focus_restore`, `raw_protected` `[VERIFIED: state.rs:46-60]`. New `platform_mismatch_entries` belongs here, memory-only.
- Storage has its own distinct `enum Phase`: `Memory`, `Opening`, `Booted { boot, opening, queued }`, `Joining { boot, queued }`, `Early { storage, boot }`, `Ready(Storage)` (native-only variants gated `#[cfg(not(target_arch = "wasm32"))]` except `Memory`/`Ready`) `[VERIFIED: packages/desktop/apps/desktop/src/workspace/lifecycle/storage.rs:46-62]`.
- `is_ready()` reads `DOCS_INDEX_READY.load(Ordering::Acquire)` `[VERIFIED: storage.rs:354-358]`. `boot_packet()` returns `Some` only for storage `Booted | Joining`, `None` otherwise on native, and `None` unconditionally on `wasm32` `[VERIFIED: storage.rs:617-623]`.
  > `#[cfg(target_arch = "wasm32")] pub fn boot_packet() -> Option<Arc<BootPacket>> { None }`
- `storage.rs` transition lines relevant to `Early`: `(Phase::Booted { .. }, Event::Need)` → `Phase::Early { storage, boot }` when `try_storage()` succeeds; `(Phase::Early { .. }, Event::Presented)` → `Phase::Ready(storage)` `[VERIFIED: storage.rs:155-171]`.
- `storage::json` returns pending-writer JSON first on native (`json_writer::pending_json`) then parses stored text `[VERIFIED: storage.rs:443-449]`; `set_json` calls `set(name, key, value.to_string())` and `set` invokes `put` `[VERIFIED: storage.rs:482-484]`. Comment says “An unchanged value writes nothing” (`storage.rs:482`), but that does **not** prove the caller avoided calling `storage_write_json`; use equality skip + diagnostic call counter/`value`+`updated_at` pairing per P-21/P-24.
- Adapter storage methods: `storage_ready` → `crate::storage::is_ready()`; `storage_boot_readable` → `is_ready() || boot_packet().is_some()`; `storage_read_json` → `crate::storage::json`; `storage_write_json` → `crate::storage::set_json` `[VERIFIED: packages/desktop/apps/desktop/src/workspace/registry.rs:332-346]`. `host_platform()` returns `HostPlatform::current()` `[VERIFIED: registry.rs:36-38,284-286]`.

### EVL-03: paths, decode, write points

- `HostPlatform` is exactly `Win32 | Darwin | Linux`; `current()` returns `Win32` on Windows, `Darwin` on macOS, else `Linux`; do not alter it `[VERIFIED: packages/desktop/features/workspace-registry/src/path.rs:15-20,31-39]`.
  > `pub enum HostPlatform {` / `Win32,` / `Darwin,` / `Linux,` / `}`
- `registrable(raw, platform)` behavior: rejects empty/whitespace/NUL; `Win32` accepts drive-absolute (`X:` or `X:/...`) and valid UNC `//server/share` excluding malformed `?`/`.`/`:` server/share; `Darwin | Linux` accepts only `raw.starts_with('/')` `[VERIFIED: path.rs:64-97]`.
- `WorkspaceRegistry::from_json_for(value, platform)` calls `decode(value, Some(platform))` `[VERIFIED: model.rs:102-111]`; `decode` drops entries failing `registrable` (`:125-128`) and keeps `expanded` keys normalized by `directory_key` without a `registrable` check (`:144-157`) `[VERIFIED: model.rs:113-163]`. `to_json` emits `"version": DOCUMENT_VERSION`, `"entries"`, `"scrollTop"`, `"expanded"` `[VERIFIED: model.rs:165-172]`.
- `WorkspaceEntry::from_json` is private to `model.rs` and validates `directory` (trim non-empty, no NUL), `title`, finite `order`/`createdAt`, optional finite `removedAt` `[VERIFIED: model.rs:22-43]`. `raw_protected_keys(value, platform)` is the existing raw-pre-`registrable` helper pattern `[VERIFIED: model.rs:60-70]`. Prefer putting the new pure mismatch helper near `raw_protected_keys` in `model.rs` (it can call `WorkspaceEntry::from_json`; `path.rs` cannot without making `from_json` public).
- All whole-document `to_json()` storage writes (verified by grep + Read):
  1. `actions.rs::commit_candidate` `Phase::Ready` branch produces `Some(candidate.to_json())` and writes at `:258-260` `[VERIFIED: actions.rs:218-262]`;
  2. `scroll.rs::persist_user_offset` `Phase::Ready` branch builds `doc.to_json()` at `:420` and writes at `:430-432` `[VERIFIED: scroll.rs:378-434]`;
  3. `maintenance.rs::clean_orphan_expanded` builds `(storage_key(scope), doc.to_json())` at `:105-108` and writes at `:112-114` `[VERIFIED: maintenance.rs:67-116]`;
  4. `lib.rs::hydrate_scope` promotion writes at `:137` `[VERIFIED: lib.rs:118-139]`.
  No other `storage_write_json` call exists in the feature crate (`host.rs` trait declaration only; adapter implementation `:344-346`). `[VERIFIED: grep `storage_write_json` results]`
- `ScopeState`-owned `is_unavailable`/`row_open` use availability; `open_keys` currently calls `HostPlatform::current()` at `state.rs:397`; do not modify `HostPlatform::current()`/REG-02. `[VERIFIED: state.rs:383-404]`
- `maintenance.rs::protected_keys` unions pre-`registrable` `raw_protected` with live `doc.entries()` keys `[VERIFIED: maintenance.rs:18-32]`; the write gate must not change normal `remove` (`model.rs:265-283`) or maintenance orphan definition (`model.rs:391-418`).

### EVL-02: Web/ServerKey facts and routes

- `ServerKey` is a transparent string: `"sidecar"` for local service, HTTP normalized address `http://host:4096`, or `<plugin>:<id>`; `ServerScope::from_key(key, canonical_local)` is `"local"` iff `key.is_sidecar()` or `canonical_local == Some(key)`, else the key string `[VERIFIED: packages/desktop/crates/opencode-kit/src/servers/key.rs:11-17,25-53,67-98]`; `SCOPE_SEPARATOR: char = '\u{0}'` `[VERIFIED: key.rs:106-107]`.
- `storage_key(scope)` is `"workspace-registry.v1"` when `scope.as_str() == ServerScope::LOCAL`; otherwise `<scope>\0workspace-registry.v1` using `SCOPE_SEPARATOR` `[VERIFIED: packages/desktop/features/workspace-registry/src/host.rs:18,184-194]`.
- On `wasm32`, `App` normalizes a listed peer key equal to `sidecar` onto `ServerKey::sidecar()` via `same_peer_key` `[VERIFIED: packages/desktop/apps/desktop/src/workspace/lifecycle/restore.rs:438-441]`; `same_peer_key` is alias-aware only on `wasm32` `[VERIFIED: packages/desktop/apps/desktop/src/workspace/servers/runtime.rs:312-324]`. The Web URL `?server=` is passed to `start(server, password)` `[CITED: packages/desktop/apps/web/src/web.rs:123-142]`; v1.0 Web scope-switch evidence seeded `opencode.global.dat:server` and used project switcher `[CITED: .planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md:394-408]`. Observed `localStorage` key citations (`local` no NUL, non-local NUL) are in PITFALLS P-23/P-24 `[CITED: .planning/research/PITFALLS.md:961,1003]`.
- Exact revert route strings (verified this session):
  - `session.revert.stage`: `POST "/api/session/:sessionID/revert/stage"` `[VERIFIED: packages/protocol/src/groups/session.ts:545-560]`
  - `session.revert.clear`: `DELETE "/api/session/:sessionID/revert"` `[VERIFIED: packages/protocol/src/groups/session.ts:561-569]`
  - `session.revert.commit`: `POST "/api/session/:sessionID/revert/commit"` `[VERIFIED: packages/protocol/src/groups/session.ts:570-576]`
  - Server handlers `session.revert.stage` (`:510-530`), `session.revert.clear` (`:531-545`), `session.revert.commit` (`:546-558`) `[VERIFIED: packages/server/src/handlers/session.ts:510-558]`.
- Server platform/home sources audit (research flag): `/api/info` is parsed into `ServerInfo` (`pid`, `version`, `hostname`) with no platform field `[VERIFIED: packages/desktop/apps/desktop/src/workspace/servers/health.rs:656-667]`; `infer_home_dir` only projects `opencode_kit::path::infer_home(dir)`/project dir `[VERIFIED: health.rs:627-632]`; remote picker uses path-flavor guesses `is_windows_path`/`is_windows_drive(home)` `[VERIFIED: packages/desktop/features/projects/src/remote_picker/paths.rs:12-23,66-75]`. No authoritative server-reported platform field exists in these surfaces; Option B is correct.

## Architecture Patterns

### Pattern 1: DC-27 minimal write-skip (EVL-01)
- In `hydrate_scope` `phase_tag == 2`, read stored JSON **once** via `host.storage_read_json(STORAGE_NAMESPACE, &key)` before the write decision, decode with the same `HostPlatform` via `WorkspaceRegistry::from_json_for`, compare semantically (`==`) with the candidate document; **write only when stored is `None` or the decoded stored document differs from the candidate; skip `storage_write_json` when semantically equal**; always set `Phase::Ready(candidate)`; do not add a second read or field merge; keep `sync_scroll()` behavior and at most one write. `[VERIFIED: lib.rs:118-139; model.rs:109-111; .planning/phases/12-owner/12-CONTEXT.md:23]`
- Record the residual concurrency boundary: `Early → Ready` external storage changes still face whole-document overwrite; no field-level merge and no safety claim. `[CITED: .planning/phases/12-owner/12-CONTEXT.md:23,129; PITFALLS.md:870-883]`
- Diagnostic timing build (only if executed): temporary `V11_TEMP_DIAGNOSTIC_HOOK` marker in adapter `storage_ready` forcing a 3-second false window after initial boot packet read using a real/non-wasm clock (`rune::time::Instant` allowed; no `std::time::Instant`/`SystemTime::now`), keep `persists()==true`, warm `boot`, record diagnostic binary SHA and hook diff; then delete hook, verify `rg "V11_TEMP_DIAGNOSTIC_HOOK" packages/desktop` exits 1, clean rebuild, record new SHA, and label diagnostic runs `[Real-host — diagnostic-build synthetic-attendance]`. [`CITED: CONTEXT.md:24,115; PITFALLS.md:884-895; VERIFIED: registry.rs:332-334`]
- `12-EVL-BOOTEDDIRTY.md` must include: feature Phase vs storage Phase behavior table (native `Booted`/`BootedDirty`, storage `Early` pause with `boot_packet()==None`/`is_ready()==false`, wasm `boot_packet()==None` → `Waiting→Ready` direct), fixed behavior, write-skip result, residual boundary, evidence labels/commands/SHA/time. `[CITED: CONTEXT.md:25,115]`

### Pattern 2: Non-truncating `platform_mismatch_entries` write gate (EVL-03)
- Add a non-persisted `usize` on `ScopeState` and rebuild it from the same raw `Value` at all three decode sites (`install`, `hydrate_scope` ready `0|1`, boot `0`); do not put it on `WorkspaceRegistry`/`PartialEq`/`to_json`/logs. `[VERIFIED: lib.rs:82-89,141-150,189-198; state.rs:46-60; CONTEXT.md:29-30]`
- Pure helper counts structurally valid raw entries (`WorkspaceEntry::from_json`, so empty/whitespace/NUL/degenerate records excluded) that fail `registrable(directory, current)` but pass `registrable(directory, other)` for at least one other `HostPlatform` variant (`Win32`/`Darwin`/`Linux`); exclude all-platform garbage (relative/empty/whitespace/device/pseudo-UNC). `[VERIFIED: model.rs:22-43; path.rs:64-97; CONTEXT.md:29]`
- Gate all four whole-document writes: `actions::commit_candidate` Ready write, `scroll::persist_user_offset` Ready write, `maintenance::clean_orphan_expanded` write, `lib.rs` promotion write. When mismatch > 0: keep in-memory state mutation (or existing no-op) but never call `storage_write_json`; storage bytes and `updated_at` must stay untouched and foreign records preserved. Do not add UI/Toast/i18n/`notReady`; do not change `remove` Locked ADR or `Path boundaries` Story expectations. `[VERIFIED: four call sites; CONTEXT.md:30-31]`
- Verification: `[Code audit]` plus isolated native POSIX scratch SQLite seed (valid POSIX entry `/work/alpha` + valid Win32 entry `D:/work/win-seed` + each `expanded`; export original `value` backup) → scroll/fold/maintenance/rename/add attempts → ≥4s settle → normal exit (exit 0) → offline read-only SQL verifies `value` SHA-256 and `updated_at` unchanged, foreign record remains. Web localStorage non-truncation only if EVL-02 fresh bundle exists, else `blocked`. `[CITED: CONTEXT.md:31,116; PITFALLS.md:935-937]`

### Pattern 3: Layered acceptance and evidence discipline
- Create `12-ACCEPTANCE-MATRIX.md`, `12-HUMAN-ATTENDED-CHECKLIST.md`, `12-REAL-HOST-ACCEPTANCE.md` with exact evidence classes: `[Model/Story — persists()==false]`, `[Fixture/model — persists()==false]`, `[Build/check]`, `[Code audit]`, `[Real-host — synthetic-attendance]`, `[Real-host — diagnostic-build synthetic-attendance]`, `[Real-host — human-attended]`; zero class upgrades; `App::attended()` is only a storage-write permission, never human attendance. `[CITED: CONTEXT.md:38-46; PITFALLS.md:1008-1010]`
- Phase 6–11 evidence inventory for the matrix: `06-VERIFICATION.md` passed 12/12; `07-VERIFICATION.md` passed 43/43; `08-VERIFICATION.md` passed 16/17; `09-VERIFICATION.md` passed 13/17; `10-VERIFICATION.md` passed 16/28; `11-VERIFICATION.md` passed 12/14 (all with `behavior_unverified` human rows); `08-UAT.md`, `09-UAT.md`, `10-UAT.md`, `11-UAT.md` all `status: complete` historically; Phase 6/08/09/10 have `REVIEW-DISPOSITION.md` files. `[CITED: each file frontmatter; ROADMAP.md:255-350]`
- Human checklist must map backlog 999.1/999.3/999.5/999.6/999.8/999.11/999.12/999.13 human parts (and preserve `pending (manual/human-attended)`); historical rows carry exact requirement scope from CONTEXT lines 40–46. `[CITED: CONTEXT.md:40, ROADMAP.md:255-350]`

### Pattern 4: Single-owner bookkeeping reconciliation (ACC-06)
- Backup all target `.planning` files into `<temp>/planning-backup/` and record pre-edit SHA-256 manifest before any edit; edit serially in one owner; no `git checkout`/`git reset`; preserve historical prose/SHAs/timestamps; never edit `04-VERIFICATION.md` `covered_files`/`covered_digest`; never rewrite archived `v1.0-MILESTONE-AUDIT.md`/`v1.0-REQUIREMENTS.md`. `[CITED: CONTEXT.md:48-54; PITFALLS.md:1031-1033]`

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---|---|---|---|
| Raw pre-`registrable` entry parsing | New JSON struct/duplicate decoding | `WorkspaceEntry::from_json` / `raw_protected_keys` pattern in `model.rs` | Preserves exact field validation, NUL/whitespace/number rules and `Path boundaries` semantics. |
| Scope storage key | New key formatter | `storage_key(scope)` in `host.rs` | Exact local `"workspace-registry.v1"` vs `<scope>\0workspace-registry.v1` contract; `SCOPE_SEPARATOR` NUL. |
| Scope/generation guard | New currency checks | `actions::is_current` and `maintenance_ready`/`orphan_expanded_count` | Existing stale-scope guards and `Phase::Ready` gate. |
| Disposition consistency validation | Ad-hoc grep counts | PITFALLS §1.3 Node checker (`PITFALLS.md:1510-1575`) | Validates YAML findings ↔ table rows ↔ frontmatter counts for both 04/03 layouts. |
| UAT gap resolution predicate | Hand-written status text | `04-02-PLAN.md` `gap_ids: [G-04-4]` + `04-02-SUMMARY.md` existence; `status: resolved` with `resolved_by: 04-02-PLAN.md` | GSD UAT predicate requires `resolved_by` plan existence, matching SUMMARY, and `gap_ids` membership (`uat-predicate.cjs:368-420`). `[CITED: ~/.config/opencode/gsd-core/bin/lib/uat-predicate.cjs:368-420]` |
| Real-host harness | New test framework / committed scripts | Temporary scripts/proxies in approved `<temp>/opencode`, deleted after run; existing `--live --inspect-socket`, HTTP/SQLite protocol | Repository forbids automated tests and temp files; Phase 11 precedent uses external temp. |
| Web build | Trying old bundle / `cargo install wasm-bindgen` | Record blocker and use only allowed equivalent `cargo check` + `bun scripts/web-clock.ts` | No authorized install; no old bundle exists (directory absent). |

## Exact Bookkeeping Targets (ACC-06)

| Target | Current verified state (line refs) | Required Phase 12 action |
|---|---|---|
| `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md` | YAML `IN-01 disposition: open` lines 30-33; table IN-01 line 64; frontmatter `open:1 fixed:8 skipped:1 deferred:0 total:10` lines 46-50; `WR-01` line 58 `skipped` Source cites 261229-w80; code verification: no `with_scroll_top`/`version()`/`is_visible_row`/`allow(dead_code)` matches in feature/adapter/Story; `model.rs:167` still has `"version": DOCUMENT_VERSION`; `model.rs:207` `entry_for_key` retained (add_open/Story callers) `[VERIFIED: file read; model.rs:10,165-172,207; grep]` | Change only IN-01 YAML disposition/table row to `fixed`; Source mentions Phase 6 `attempt` part + Phase 11 helper/version cleanup with current evidence; update counts to `open:0 fixed:9 skipped:1 deferred:0 total:10`; do not rewrite other rows; run §1.3 checker to `OK`. |
| `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md` | Frontmatter lines 1-15: `status: clean`, `open:1 fixed:6 skipped:0 deferred:0 updated:2026-12-31`; IN-01 line 25 `open` Source "Docs-only info outside fix scope"; rows lines 19-27. `03-REVIEW.md:49-53` describes drift (`03-01-SUMMARY.md:246` command missing `-- packages/desktop`, line 52/line refs); `03-01-SUMMARY.md:246` exact command currently `git diff --name-only bbb22becbb..HEAD`; `git diff --name-only bbb22becbb..HEAD -- packages/desktop` works (24 files at research time). `[VERIFIED: file read; 03-REVIEW.md:49-53 via grep; 03-01-SUMMARY.md:240-251 read; shell git]` | Write dated `03-IN-01` erratum in Phase 12 reconciliation doc (correct command `git diff --name-only bbb22becbb..HEAD -- packages/desktop`, archived path `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md`, note archived prose not rewritten/line refs drift); set IN-01 row/YAML `fixed` and Source point to erratum; counts `open:0 fixed:7 skipped:0 deferred:0 total:7`; do not rewrite historical WR/IN-02/IN-03; §1.3 checker `OK`. |
| `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-UAT.md` | Frontmatter `status: diagnosed` line 2, `updated` line 6; Tests 1–6 lines 20-46 (Test 4 result `issue` line 34 + `reported` line 35; Test 6 `blocked` lines 42-46); Summary lines 48-55 (`total 6 passed 4 issues 1 blocked 1`); Gap `G-04-4` lines 59-81 with `status: failed` line 61 + `reason` line 62 + `test: 4`; Evidence Notes lines 83-111; stale bottom line 111 “only G-04-4 remains”. `[VERIFIED: file read]` | Keep original `reported` and Tests 1–6 result text; append dated reconciliation section; set frontmatter `status: partial` (valid UAT template value; Test 6 blocked remains; never all-pass) and updated date; change G-04-4 gap `status: failed` → `resolved` with `resolved_by: 04-02-PLAN.md` and `resolved_at` date while keeping historical `reason` text verbatim; add closure evidence from `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F (`04-02-SUMMARY.md:140-153`, synthetic-attendance caveat); note Test 6/Web/BootedDirty aligned to EVL-02/EVL-03 blocked/boundary/pending; explicitly supersede line 111 in reconciliation section without rewriting historical observation. |
| `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md` | Frontmatter `status: partial` lines 1-7; active link line 21 `.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md`; A-1 row line 59 `pending (manual/human-attended)`; BootedDirty row line 60 `blocked/pending`; overall gate lines 78-82 `human_needed`/`partial`; historical line 40 “No real observation was made by Phase 5”. `[VERIFIED: file read]` | Fix active archived-prefix links (at minimum line 21 → `.planning/milestones/v1.0-phases/...`); change line 59 A-1 row to `superseded — removed by quick task 261229-w80` (never pass/pending); keep human/pending/blocked rows; keep status `partial`/`human_needed`; preserve historical claims; if appending v1.1 status, use dated section. |
| `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-HIST-REGRESSION.md` | Frontmatter `status: partial`; line 20 “None was observed in Phase 5”; live pending table lines 75-83. `[VERIFIED: file read]` | Do not edit historical line 20/Phase 5 claims. If a scriptable live HIST-01..05 run is executed in isolated native `--live` + isolated server + temp proxy, append dated `## v1.1 Live Observations` section with synthetic-attendance labels and keep official copy/revert path diffs empty; otherwise leave rows pending; human ON/OFF rows stay `pending (manual/human-attended)`. |
| `.planning/debug/session-list-event-flush-idle.md` | Frontmatter `status: diagnosed` line 2 (and audit status line 9); `next_action` line 17 says diagnosis-only complete; `## Resolution` lines 114-119 has `verification: N/A — diagnosis-only session` line 118; follow-up disproven-artifact section lines ~163-185. `[VERIFIED: file read lines 1-20,108-127; shell tail]` | Update top `next_action` and `## Resolution` `verification` to point to follow-up G-04-3 occlusion-artifact conclusion and 04-UAT Test 3 pass removed from Gaps; do not alter historical trace. GSD DEBUG template enum is `gathering | investigating | fixing | verifying | awaiting_human_verify | resolved` `[CITED: ~/.config/opencode/gsd-core/templates/DEBUG.md:11]`, while GSD diagnose workflow says set status `"diagnosed"` `[CITED: ~/.config/opencode/gsd-core/workflows/diagnose-issues.md:282]` — safest per CONTEXT: preserve current `status` and add `resolution_status: disproven_artifact` + dated note; only change enum if verified. |
| `.planning/debug/session-row-focus-fallback-target.md` | Frontmatter `status: root_cause_found` lines 1-10; historical diagnostic body unchanged. `[VERIFIED: file read lines 1-14]` | Append dated closure pointer to G-04-4 closure / 04-02 / Phase 12 reconciliation; do not rewrite historical diagnosis. |
| `04-VERIFICATION.md` (archived) | `covered_files` lines 6-25; `covered_digest: "v4:sha256:cf7728c775dcd522ba12e81ac099856f73bf2d24715285cf6f074c2a04148ee6"` line 26; status passed line 4 `[VERIFIED: file read]` | **Do not edit** `covered_files` or `covered_digest` (digest-hashed); do not edit historical claims. |
| Phase 12 reconciliation document | New in `.planning/phases/12-owner/`; exact filename is planner discretion (`12-ACCEPTANCE-MATRIX.md` or separate reconciliation doc) | Must contain dated `03-IN-01` erratum, backup path/SHA manifest record, disposition/checker results, and cross-reference to `04-02` closure/evaluation outcomes. |

Bookkeeping checker: exact read-only Node script in `PITFALLS.md:1510-1575`; run from repo root with the two disposition paths; it validates YAML findings vs table rows and frontmatter counts and prints `OK <file>: rows=..., open=...` or exits 1. Avoid raw unescaped `|` in Source cells. `[CITED: PITFALLS.md:1510-1575]`

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|---|---|---|---|---|
| `git` | read-only diffs/hygiene | ✓ | 2.50.1 (Apple Git-155) | — |
| `cargo` | EVL-01/03 build/check, wasm check, clippy | ✓ | default 1.93.1; `packages/desktop` toolchain `1.99.1` installed | — |
| `rustup` target `wasm32-unknown-unknown` | Web check equivalent | ✓ (for 1.99.1) | installed | — |
| `bun` | `scripts/web-clock.ts`, guardrails, temp scripts | ✓ | 1.3.14 | — |
| `node` | §1.3 checker, manual untracked script, temp harness | ✓ | v26.7.0 | — |
| `pwsh` | exact `scripts/web.ps1 -Check`, `scripts/guardrails.ps1` | ✗ | — | Use equivalent bash/Node commands from `packages/desktop` and record `pwsh` absent; never claim PowerShell passed |
| `wasm-bindgen` CLI | fresh Web bundle build (EVL-02) | ✗ | — | **No fallback without unauthorized install**; record blocker and mark Web browser rows blocked/pending |
| `packages/desktop/target/web` | served Web bundle (EVL-02) | ✗ (directory absent) | — | **No fallback**; do not use stale bundle; record blocker |
| approved external temp | backups, scripts, screenshots, dumps | ✓ | `TMPDIR=/var/folders/.../T/`, approved `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode` exists and empty | use there; clean up |
| desktop binary | native smoke/real-host | ✓ baseline (stale after edits) | SHA `052c31e9...` mtime Jan 2 04:12 | rebuild clean binary after freezing source and record final SHA-256 |

**Missing dependencies with no fallback:** fresh Web bundle build (`wasm-bindgen 0.2.129` CLI missing; `pwsh` missing for exact script) — EVL-02 browser observation rows must remain `blocked`/`pending`, not pass. `[VERIFIED: shell probes]`

**Missing dependencies with fallback:** PowerShell check scripts → equivalent bash/Node commands accepted by Phase 6–11 precedent (`bash scripts/guardrails.sh`, `cargo check ... wasm32`, `bun scripts/web-clock.ts`) with `pwsh` absence recorded. `[CITED: .planning/phases/11-expanded-api-ui/11-06-SUMMARY.md:43,57,136-139]`

## Common Pitfalls

- **P-12 / P-13 (orphan/expanded semantics):** Do not accidentally change orphan protection/writes while adding the mismatch gate; `raw_protected` is rebuilt at every decode site, and `remove` Locked ADR semantics (`model.rs:265-283`) must stay unchanged. Write gate must not bypass existing `Phase::Ready`/`persists()` gates or call `registry_mut()` on no-op paths.
- **P-21 (`BootedDirty`):** Story cannot enter `Booted`/`BootedDirty` (`persists()==false` -> `Ready` immediately); do not add a Story variant or cite Story as `BootedDirty` evidence. SQL `updated_at` alone does not prove zero `storage_write_json` calls (`storage.rs:482` comment notwithstanding); pair code audit with diagnostic counter or semantic equality branch. `Early` storage phase: `boot_packet()==None`, `is_ready()==false`, feature `Booted` pauses with pre-`Early` snapshot. Diagnostic hook must be removed, grep 0, clean rebuild new SHA. `[CITED: PITFALLS.md:857-896; VERIFIED: storage.rs:617-623,354-358; lib.rs:91-234]`
- **P-22 (`HostPlatform`):** Naive mismatch write allowed causes silent truncation on ordinary scroll/fold/cleanup (`lib.rs:248-250` equivalent current `scroll.rs:418-432`, `actions.rs:247-260`) because decode drops foreign entries (`model.rs:125-128`) while keeping `expanded` (`model.rs:144-157`). Do not change `HostPlatform::current()` or `from_json_for`; do not add UI/Toast/i18n; do not assume server-reported platform exists (only home/path heuristics confirmed). Web Windows-hosted-server/cross-OS gates are boundary-protected/blocked. `[CITED: PITFALLS.md:900-944]`
- **P-23 (Web Phase 4):** `target/web` missing; stale bundle never to be used; `pwsh scripts/web.ps1 -Check` is build/check only, not browser runtime; `wasm-bindgen` absent; do not auto-install. If a fresh bundle somehow becomes available, record mtime/SHA, foreground visible browser profile, WebGPU, ≥4s settle + `visibilitychange`/`pagehide`, local vs NUL non-local key forms, `ServerKey` wasm alias normalization only in adapter if empty-list evidence; otherwise mark browser rows blocked/pending and human browser acceptance `pending (manual/human-attended)`. `[CITED: PITFALLS.md:948-982; VERIFIED: shell environment]`
- **P-24 (evidence/bookkeeping):** Covered-window `rt.tree` artifacts must not reopen G-04-3; native write-behind requires normal `退出` exit 0 (not force kill) + ≥4s settle; `boot` table sync (`DELETE FROM boot` in isolated scratch DB only or warm boot via normal launch/quit); attendance labels never merged (`attended()` is write permission only); backed-up edits before bookkeeping; never edit `04-VERIFICATION.md` digest input; active links vs immutable historical prose; no `password=`, personal paths, real session IDs/tailnet hostnames in docs/scripts. `[CITED: PITFALLS.md:986-1033]`
- **P-20 (HIST):** Assume official nuances from `05-HIST-REGRESSION.md`/PITFALLS: menu copy clipboard-only no tick/toast vs bottom copy tick/live-region; clipboard bytes not in `rt.tree` (read OS clipboard); fork creates real server session (+1) and child omission; fork menu may remain enabled while machine rejects second request; revert draft restore only if composer unchanged; 30s timeout on logical clock; non-Git/snapshot-unavailable files are NOT restored; scratch `git init` only, never `git add`/`commit`; verify official paths diff empty. `[CITED: PITFALLS.md:808-853]`
- **Repository policy / line caps / tests:** No automated tests (`#[test]`, `#[cfg(test)]`, `tests.rs`, `*_tests.rs`, mocks) under `packages/desktop`; no `std::time::Instant/SystemTime::now`; touched `.rs` must stay <=800 raw lines (current counts: `lib.rs` 613, `state.rs` 548, `model.rs` 422, `path.rs` 213, `actions.rs` 738, `scroll.rs` 434, `maintenance.rs` 182, adapter `registry.rs` 650; watch `actions.rs` headroom 62); `use crate::*` banned; `#![forbid(unsafe_code)]` preserved; no new Story variant/order change; no new `App` fields; no new module file needed (helper in existing `model.rs`). `[VERIFIED: wc -l; packages/desktop/AGENTS.md; ROADMAP.md:219-224]`
- **Bookkeeping traps:** `04` disposition uses YAML findings + Markdown table + frontmatter counts; update all together; avoid unescaped `|`; `03` uses table-only findings plus frontmatter counts; `04-UAT.md` gap `resolved` needs `resolved_by: 04-02-PLAN.md` with matching `04-02-PLAN.md` `gap_ids: [G-04-4]` and `04-02-SUMMARY.md`; UAT status valid values are `testing | partial | complete | diagnosed` (use `partial`, not `diagnosed`); debug `status` enum nuance above; `03-01-SUMMARY.md` historical prose untouched; `04-VERIFICATION.md` `covered_files`/`covered_digest` untouched; active links in `05-REAL-HOST-GATE.md:21` only, not archived `04-REVIEW.md`/`03-01-SUMMARY.md` prose. `[CITED: PITFALLS.md:1011-1018; UAT template; debug template/workflow]`

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | No human will attend the ACC-02..05 human checklist during Phase 12; all human rows stay `[pending (manual/human-attended)]` and gates remain `partial`/`human_needed`. | Acceptance / human boundary | If a human does attend, record `[Real-host — human-attended]` with date, clean binary SHA, flags, notes; never fabricate. |
| A2 | Fresh Web bundle cannot be built in this environment because `pwsh`, `wasm-bindgen 0.2.129` CLI, and `target/web` are absent; installation is forbidden. | EVL-02 / Environment | If user later authorizes/provides toolchain, builder must re-run preflight and only then consider browser matrix; otherwise record blocker. |
| A3 | `V11_TEMP_DIAGNOSTIC_HOOK` diagnostic real-host timing may be infeasible if harness cannot deterministically inject the 3s pre-Ready window; executor may honestly degrade to `[Code audit]` + timing pending. | EVL-01 | Never fabricate timing; do not leave hook/source remnants. |
| A4 | Plan can add no new `.rs` files; all EVL-01/03 helpers fit in existing `model.rs`/`state.rs`/`lib.rs`/`actions.rs`/`scroll.rs`/`maintenance.rs` under line caps. | Code changes / ACC-01 | If line cap exceeded, compact whitespace only (no behavior/comment loss) or ask; do not add module files casually (folder-shape family risk). |
| A5 | The reconciliation document file name/placement is planner discretion; `03-REVIEW-DISPOSITION.md` Source will reference its actual path/section, and `03-IN-01` erratum content lives there (not in archived `03-01-SUMMARY.md`). | ACC-06 | A dead/uncreated link or editing historical SUMMARY fails ACC-06. |

## Open Questions

None — all product/engineering decisions are locked in `12-CONTEXT.md`; human attendance (ACC-02..05 rows remain `[pending (manual/human-attended)]`) and Web toolchain availability are documented evidence boundaries, not open user-ruling questions.

## Security Domain

- **V5 Input validation (applicability: yes):** Raw persisted JSON decode remains tolerant (`WorkspaceEntry::from_json`, `from_json_for` filter unchanged); new mismatch helper must only classify structurally valid entries and never alter `registrable`/`from_json_for` filtering or `Path boundaries` Story expected bytes. `[VERIFIED: model.rs:22-43,113-163; CONTEXT.md:28]`
- **Privacy (always applies):** No personal paths (`/Users/<name>`), real session IDs, credentials, or `*.ts.net` hostnames in code/Story/logs/docs; `password=` redacted; temp scripts/screenshots/SQL dumps confined to approved `<temp>` and cleaned; scratch DB/ports isolated; no secrets in evidence. `[CITED: packages/desktop/AGENTS.md; PITFALLS.md:1018]`
- **No new auth/session/crypto surfaces:** Phase 12 changes no authentication, session management, cryptography, network endpoints, or dependencies. `[VERIFIED: scope/CONTEXT out-of-scope]`
- **Threat pattern:** Silent cross-platform data truncation via whole-document write after decode drop — mitigation is the EVL-03 `platform_mismatch_entries > 0` write gate across all four write points plus non-truncation probe. `[VERIFIED: write sites; PITFALLS.md:900-944]`

## Sources

### Primary (HIGH confidence — read this session)
- `packages/desktop/features/workspace-registry/src/{lib.rs,state.rs,actions.rs,scroll.rs,maintenance.rs,model.rs,path.rs,host.rs}` — exact hydration/decode/write/state/path behavior.
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — adapter host_platform/storage/registration wiring.
- `packages/desktop/apps/desktop/src/workspace/lifecycle/storage.rs` — storage `Phase`, `is_ready`, `boot_packet`, `json`/`set_json`.
- `packages/desktop/crates/opencode-kit/src/servers/key.rs` and `packages/desktop/apps/desktop/src/workspace/lifecycle/restore.rs` — `ServerKey`/`ServerScope`/NUL scope key forms and wasm alias normalization.
- `packages/protocol/src/groups/session.ts:545-576` and `packages/server/src/handlers/session.ts:510-558` — exact HIST revert routes.
- `packages/desktop/apps/desktop/src/workspace/servers/health.rs` and `packages/desktop/features/projects/src/remote_picker/paths.rs` — home/path-flavor only, no server-reported platform.
- `.planning/phases/12-owner/12-CONTEXT.md`, `.planning/REQUIREMENTS.md`, `.planning/STATE.md`, `.planning/ROADMAP.md`, `.planning/research/PITFALLS.md`.
- Archived bookkeeping files read: `04-REVIEW-DISPOSITION.md`, `03-REVIEW-DISPOSITION.md`, `04-UAT.md`, `05-REAL-HOST-GATE.md`, `05-HIST-REGRESSION.md`, `04-VERIFICATION.md`, `04-02-SUMMARY.md:140-159`, `03-01-SUMMARY.md:240-251`, debug docs, `11-VERIFICATION.md`/`11-06-SUMMARY.md`.
- Environment shell probes (read-only): tool versions, `rustup` targets/toolchains, `command -v` checks, `target/web` absence, binary SHA-256, temp dir, git cached empty.

### Secondary (MEDIUM confidence — cited process/reference)
- `.planning/research/PITFALLS.md` §1.1–§1.3, P-12/P-13/P-20..P-24 (protocols, checker, command lists).
- `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` §8 (historical Web/native behavior; not a current pass).
- GSD templates/workflow facts: `~/.config/opencode/gsd-core/templates/UAT.md`, `templates/DEBUG.md`, `workflows/diagnose-issues.md`, `bin/lib/uat-predicate.cjs`.

### Tertiary (LOW confidence)
- None material; all implementation facts above were read or probed this session. Unobserved behavioral outcomes remain explicitly `pending`/`blocked`.

## Metadata

**Confidence breakdown:**
- Standard stack/environment: HIGH — verified live toolchain, filesystem, and helper command state.
- Code locations/behavior: HIGH — all cited functions and line ranges read this session.
- Bookkeeping target state: HIGH — target files read; UAT/debug schema nuances cited.
- Web browser / diagnostic / human-attended outcomes: LOW by design — not observed; must be recorded as blocked/pending per CONTEXT, not inferred.

**Research date:** 2027-01-02
**Valid until:** 2027-02-01 (stable source/docs; recheck toolchain only if environment changes).
