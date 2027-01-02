# Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账 - Context

**Gathered:** 2027-01-02
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 12 收尾 v1.1，交付三件互不越界的工作并保持单一证据真相：

1. **三项有界评估（EVL-01..03）**：`BootedDirty` 评估（含按 `DC-27` 落最小写跳过与完整 storage `Phase`/feature `Phase` 对照、真机诊断构建或诚实 code-audit 边界）；Web Phase 4 投影评估（只在当前源码 freshly built wasm/Web bundle 上观测，工具链缺失即记录 blocker，不擅装工具链、不用 2026-12-27 旧 bundle、不以 native 结果替代）；`HostPlatform` `DC-15` Option B 文档化边界 + `platform_mismatch_entries` 非持久化非截断写保护（`HostPlatform::current()` 与 `REG-02` 源码不变）。
2. **分层/多标签验收（ACC-01..05）**：按 `[Model/Story — persists()==false]`、`[Fixture/model — persists()==false]`、`[Build/check]`、`[Code audit]`、`[Real-host — synthetic-attendance]`、`[Real-host — diagnostic-build synthetic-attendance]`、`[Real-host — human-attended]` 记录每一需求证据，零跨级升级；在最终 clean binary 上完成 build/clippy/web-check/guardrails/手工 untracked 检查、隐私与禁改表面核验、隔离真机 synthetic-attendance 持久化/隔离/零变更矩阵；产出完整 human-attended checklist，未实际人类出席项一律保持 `[pending (manual/human-attended)]` 且整体 gate 维持 `partial`/`human_needed`。
3. **单 owner 簿记对账（ACC-06）**：改前在 `<temp>` 备份并记录哈希；串行修订 `04-REVIEW-DISPOSITION.md`、`03-REVIEW-DISPOSITION.md`、`04-UAT.md`、活动 gate/HIST/debug 文档与链接（`03-IN-01` erratum、`04-IN-01` 最终 `fixed`、`03-IN-03`/`04-IN-04` 代码复核确认、A-1 行 `superseded — removed by quick task 261229-w80`），不重写历史 SHA/时间戳/观察正文，不编辑 `04-VERIFICATION.md` `covered_files`/`covered_digest`。

Out of scope：任何新用户功能、UI 文案/i18n、Story variant 追加（固定 append-only 到 11 结束）、新依赖、新 `App` 字段、`packages/desktop` 自动化测试、对 `packages/core`/Protocol/Server/Schema/TUI/pinned Rune/`react.rs`/`shell/tabs/actions.rs` 的修改、`requirement-v2.md`/`requirement.md`/参考图改写、多窗口 field-level 合并、server-reported platform 新来源；不执行 `git add`/`git commit`，所有产物留工作树。

</domain>

<decisions>
## Implementation Decisions

### `BootedDirty` 评估与 DC-27 写跳过（EVL-01）
- 在 `lib.rs` `hydrate_scope` 的 `ready` 分支 `phase_tag == 2`（`BootedDirty → Ready`）落实 `DC-27` 最小写跳过：始终把候选文档晋升为 `Phase::Ready(current)`；在调用 `storage_write_json` 前读取一次 `host.storage_read_json(STORAGE_NAMESPACE, &key)`，以与候选文档同一 `HostPlatform` 解码/规范化后的文档语义相等判断是否跳过写入（stored 为 `None` 或语义不等才写一次；**不**做字段级合并、**不**新增第二份存储读取，**不**改变 `persists()`/`Booted`/`BootedDirty` 非降级语义）。整文档覆盖并发 `Early → Ready` 外部存储变更仍作为未解决边界写入评估记录，不声称安全合并。 — **Reversibility:** costly — 改变 `BootedDirty → Ready` 的持久化写调用契约，评估、真机写计数与后续回归都绑定该行为；回退需同步改评估记录与验证证据
- 评估证据方式（后述“Decided autonomously”中锁定）：优先按 `PITFALLS.md` P-21 执行带 `V11_TEMP_DIAGNOSTIC_HOOK` 标记的临时诊断构建真机观测（3s `storage_ready` 门、warm `boot`、Case 1 早编辑保留并只写一次、Case 2 早编辑回退到 boot 值验证写跳过，用诊断写调用计数而非只看 SQL `updated_at`）；若当前环境无法完成该真机观测，则诚实记录 `[Code audit]` 决策 + 真机 timing `pending`，绝不从 Story/code audit 伪造 timing。无论哪条路径：绝不把 Story 作为 `BootedDirty` 证据（`persists()==false` 恒 `Ready`，进不了 `Booted`/`BootedDirty`）；绝不单靠 SQL `updated_at` 证明零写调用；诊断构建用后必须删 hook、grep 零匹配、clean rebuild 记新 SHA 并单独标注。
- 评估记录 `12-EVL-BOOTEDDIRTY.md` 必须包含：storage 自有 `Phase` 与 feature `Phase` 对照表（native `Booted`/`BootedDirty` 路径、storage `Early` 窗口 `boot_packet()==None` 且 `is_ready()==false` 时 feature `Booted` 暂停持有 pre-`Early` 快照、wasm/Web `boot_packet()` 恒 `None` 故 `Waiting → Ready` 直进且永不进 `Booted`/`BootedDirty`）；固定行为声明（pre-Ready 变更保持 `BootedDirty`、不被 pre-edit 存储覆盖、Ready 时最多一次写）；写跳过结果与残余边界；证据类别标签与命令/SHA/时间。

### `HostPlatform` DC-15 Option B 非截断边界与写保护（EVL-03）
- 保持 `HostPlatform::current()` 与 `REG-02` 路径规范化/身份来源源码逐字不变；不改 `HostPlatform` 枚举结构、不新增 server-reported platform 来源、不改变 `from_json_for` 丢弃非法/他平台路径的 decode 语义，确保 `Path boundaries` Story 的垃圾拒绝期望字节不变；`ScopeState` 当前只依赖稳定的 compile-target `host_platform()`（适配器代码审计确认无 mid-session flip），文档记录若未来接入服务器平台来源必须“首次 decode 前解析、按 scope 存储、切换前全量重解码”，本阶段不实施。 — **Reversibility:** costly — `REG-02` 身份与 `HostPlatform` 行为被既有全部验收/持久化键绑定；Option B 写入边界与文档限制一旦发布即成为用户可见契约
- `platform_mismatch_entries` 为 `ScopeState` 上**非持久化**内存字段（计数即可，如 `usize`，不进入 `WorkspaceRegistry`/`PartialEq`/`to_json`、不写入任何日志/错误字符串），在 `install` 与 `hydrate_scope` 每个原始 `Value` 解码点从同一 raw 值重建：统计 `WorkspaceEntry::from_json` 结构有效、在当前平台 `registrable()` 为 false、但至少对另一个 `HostPlatform` 变体 `registrable()` 为 true 的原始 entry 数（明确排除相对/空/空白/device/pseudo-UNC 等所有平台都拒绝的垃圾）。纯 helper 放在 `model.rs`/`path.rs` 现有边界附近，不新建模块。
- 写保护门覆盖该 scope 的**全部整文档 `to_json()` 存储写入点**：`actions::commit_candidate` Ready 写、`scroll::persist_user_offset` Ready 写、`maintenance::clean_orphan_expanded` 写、`lib.rs` `BootedDirty → Ready` 晋升写；只要 `platform_mismatch_entries > 0`，这些点必须继续内存态更新（或按现有 no-op 语义）但**绝不调用** `storage_write_json`，使 storage `value` 字节与 `updated_at` 保持原样、foreign 记录不被截断。不改 `remove` Locked ADR 语义、不新增 UI/Toast/i18n/`notReady` 提示；mismatch scope 上用户编辑仅内存生效且不持久化的限制写入评估记录与规避说明（使用匹配服务器 OS 的原生客户端；Web 仅用于 POSIX-hosted server；跨 OS 远端 scope 避免在错配客户端持久化修改）。 — **Reversibility:** costly — 写阻断影响所有文档写入路径并决定持久化数据是否保留；错误放开会直接造成已证实的跨平台静默截断数据丢失
- 评估记录 `12-EVL-HOSTPLATFORM.md`：dated，列明两类限制与 workaround（wasm32/Web `HostPlatform::current()` 恒 `Linux`，Windows-hosted server 的 `D:\`/UNC 路径被拒收；native 跨 OS 远端 scope 使用客户端编译 OS 风味），声明 Web Windows-path 与跨 OS gate 为 `boundary-protected`/`blocked`/pending，绝不标功能 pass；验证 = `[Code audit]` + 隔离真机 synthetic-attendance 非截断探测（native POSIX SQLite seed 合法 POSIX entry 与合法 Win32 entry + `expanded`，执行滚动/折叠/维护/重命名/添加等写尝试后，存储 `value` 字节与 `updated_at` 不变、foreign 记录仍在；Web localStorage 非截断只在 EVL-02 fresh bundle 可用时观测，否则随 EVL-02 blocker 标 blocked）。`Path boundaries` Story 不改。

### Web Phase 4 评估（EVL-02）
- 预检从 `packages/desktop` cwd 执行并原样记录：`pwsh`/等价 web check（wasm32 `cargo check` + `bun scripts/web-clock.ts`）、`wasm-bindgen --version` 必须匹配 `Cargo.lock` 的 `0.2.129`、wasm32 target 可用；**绝不**未经授权运行 `cargo install`/`rustup` 安装或升级工具链，**绝不**使用盘上 2026-12-27 旧 `target/web` bundle（早于 Phase 4），也绝不以 `web.ps1 -Check`、native Story/真机结果冒充浏览器观测。若 `pwsh` 缺失（当前 macOS 环境已确认 `pwsh not found`、`wasm-bindgen not found`），用现有等价 bash/Node 组成命令记录 `[Build/check]`，并在复检 PATH/cargo home 仍无所需 `wasm-bindgen 0.2.129` 时记录精确 blocker、将浏览器观测行标 `blocked`/`pending`。
- 若工具链实际可用：构建 fresh current bundle（记录命令、bundle 文件清单、`app_bg.wasm` 新 mtime + SHA-256），隔离端口 serve，隔离前台可见浏览器 profile（WebGPU 正常初始化、不节流 rAF）；种子/服务器使用中性 POSIX 路径与 neutral session IDs。观测矩阵按 `PITFALLS.md` P-23 覆盖：exact-directory root/non-archived/active-server 过滤+activity desc/id asc+≤50 cap、非交互空行；status priority/glyph/token、muted 抑制、open read-clear、单主标记；4-bucket relative time 与分钟推进；零输入 live create/delete/archive/rename 与不复活；reconnect 重载 open 行 + scope 重探测；本地与独立非本地 server scope 的 `localStorage` key 形态（local `opencode.global.dat:workspace-registry.v1` 无 NUL，非本地 `opencode.global.dat:<scope>\u0000workspace-registry.v1` 含 NUL，切换/写隔离/≥4s settle + `visibilitychange`/`pagehide` reload 与 no-change reload 字节一致）；`ServerKey` wasm 字符串相等审计（若出现空列表则仅在适配器归一 canonical key，重 build 重测；不散落 `cfg(wasm32)` 比较）。
- 记录 `12-EVL-WEB-PHASE4.md`：dated，bundle mtime/SHA、命令输出、每条观测的证据类别（浏览器 agent 驱动一律 `[Real-host — synthetic-attendance]`，即便 headless/CDP）、blocker 与 blocked/pending 行、人类浏览器验收保持 `[pending (manual/human-attended)]`；总体 Web gate 只要 `HostPlatform` 限制或人类项未过就报 `partial`/boundary，不报无保留 pass。

### 分层验收、真机 synthetic 证据与 human-attended 边界（ACC-01..05）
- 建立 `12-ACCEPTANCE-MATRIX.md`：为 v1.1 全部需求 ID（WAT-01..12、AOP-01..12、AVL-01..14、ORM-01..09、DBT-01..05、EVL-01..03、ACC-01..06）逐行记录明确证据类别、可核验来源（Phase 6–11 验证/摘要/评审 + Phase 12 新记录）、状态；零跨级升级；`App::attended()` 只是写许可绝不当作人类出席；人类未出席的行保持 `[pending (manual/human-attended)]` 且 gate 不以 Story/code audit/synthetic 关闭。
- 建立 `12-HUMAN-ATTENDED-CHECKLIST.md`：完整覆盖 ACC-02（HIST-01..05 live ON/OFF，含官方 copy/fork/revert/Undo/snapshot Git vs 非 Git 限制/Toast/失败超时/子会话限制）、ACC-03（light/dark/night-sky/raised、Arabic RTL/LTR、136/200/248/640pt、Narrow 740/1000、reduced-motion、Show more/lifted、unavailable、maintenance footer/dialog、status icon/11px tabular age、无截断/遮挡/基线跳动）、ACC-04（键盘纯操作、UIA 角色/名称/描述、unavailable header 不展开、Show more 焦点环与隐藏时焦点落点、对话框默认 Cancel/trap/Escape/外部点击/精确 trigger 焦点归还、server-switch/mode-off 关闭未提交对话框）、ACC-05 human 子行（Inbox removed-workspace 可达/深链/re-add 身份、显式用户操作失败的非阻塞 Toast、快速交错 scope/mode/add/picker/probe 压力、官方 Tabs/Sessions/Projects ON/OFF 全量手动回归）；映射 backlog 999.1/999.3/999.5/999.6/999.8/999.11/999.12/999.13 的 human 部分。每条初始/本次保持 `[pending (manual/human-attended)]`，并记录要求：若真实人类出席，记录 date、clean binary SHA-256、`attendance: human-attended live`、presets/flags、具体观察 notes 与结果。
- 建立 `12-REAL-HOST-ACCEPTANCE.md`：在最终 clean binary 上按隔离 `RUNE_DIRS_ROOT` + scratch server DB/ports + 中性路径/IDs 记录 agent-run `[Real-host — synthetic-attendance]`：
  - 原生 SQLite 完整退出（官方 quit path、exit code 0、无非正常杀进程）与重启：persisted `expanded`、orphan cleanup 结果跨重启存活、cleanup 保留 entries/removedAt/scrollTop、pre-hydration seeds 不被覆盖；恢复前若 scratch 曾 seed，先导出原 `value` 到 `<temp>` 备份。
  - 本地 scope + 真实独立非本地 HTTP `opencode serve`（非两个本地 sidecar）作用域隔离：SQL 两 key（`workspace-registry.v1` 与含 NUL 的 `<scope>\0workspace-registry.v1`）独立读写、互不串写；Web `localStorage` reload 仅在 EVL-02 fresh bundle 可用时纳入，否则显式 blocked/pending。
  - 零变更操作矩阵（每次 ≥4s write-behind settle 后正常退出，再离线只读 SQL 比对 `value` SHA-256 与 `updated_at` 并配对代码写门证据）：0-orphan cleanup、重复 remove、重复可见 Add、未变 rename、Remove Cancel、不可用探针翻转/不可用 header 点击、Waterline Show more 点击/auto-lift（尝试真实交互；不可达则诚实 pending 引纯机 Model/Story 证据）；mode-off 零 Registry 读/写且官方 Tabs/Sessions/Projects 不回归；操作官方打开/ACT-05 时按 identity invariants 断言（project name/icon/worktree/time_archived/vcs 不变、`time_active` 仅官方打开可动）。
  - 尝试 Phase 10 backlog 999.7 real-host Add flow 与 Phase 11 backlog 999.14（variant 11 完整脚本矩阵 + variants 0..10 baseline/no-op 回归、post-WR-01 binary 重跑，临时脚本用后删除）；OS-native picker 仍不可 inspect 驱动时保持诚实 `not_observed`/pending，不伪造。HIST-01..05：若有可脚本化实时通道则在隔离 native `--live` + 隔离 server + `<temp>` 代理下记录 agent-run `[Real-host — synthetic-attendance]` 观测并**追加** dated 章节到 `05-HIST-REGRESSION.md`（绝不改动历史 `None was observed in Phase 5` 等原文；官方 copy/revert 路径 diff 必须保持空）；任何未实际观测行保持 pending，人类 ON/OFF 行仍为 `[pending (manual/human-attended)]`。
- ACC-01 终检在 `packages/desktop` cwd：`cargo build -p opencode-desktop`、feature clippy `-D warnings`、web check（`pwsh scripts/web.ps1 -Check` 或记录 macOS `pwsh` 缺失下的等价 wasm32 check + `bun scripts/web-clock.ts`）、guardrails 14/14（`pwsh scripts/guardrails.ps1` 或记录 `bash scripts/guardrails.sh` 等价）、手工只读 untracked `.rs` 检查（<=800 raw lines、无 `#[test]`/`#[cfg(test)]`/test 路径、无 `use crate::*`、`#![forbid(unsafe_code)]`、folder-shape）、`git diff --cached --name-only` 为空、`requirement-v2.md`/`requirement.md`/参考图未改、隐私扫描（无个人路径/真实 session ID/凭据/tailnet hostname；`password=` 一律 `<redacted>`）、临时脚本/截图/dump 全在 `<temp>` 并清理、最终 clean binary 重建并记录 SHA-256、在其上跑 native 冒烟（Custom sidebar 渲染、Show more、不可用行/菜单、普通 remove 留孤儿/维护 API、正常退出后 `workspace-registry.v1` 解析符合预期）。若早期观测在旧 binary，重跑受影响行或显式列出 build-skew，绝不暗示同一 binary。

### 单 owner 簿记对账（ACC-06）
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

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `packages/desktop/features/workspace-registry/src/lib.rs` — `hydrate_scope`（`install` 与 `hydrate_scope` 是全部 raw `Value` decode/rebuild 点，含 `phase_tag == 2` `BootedDirty → Ready` 晋升写与 boot/ready raw decode 分支）；已有 `raw_protected` 重建模式可平行用于 `platform_mismatch_entries`。
- `packages/desktop/features/workspace-registry/src/actions.rs` — `apply_change`（候选 clone + `!changed` 早退）与 `commit_candidate`（Ready 唯一 `storage_write_json` 写点之一）；不动的 Locked ADR `remove`/`remove_in`/`confirm_remove`。
- `packages/desktop/features/workspace-registry/src/scroll.rs` — `persist_user_offset`（`Phase::Ready` 时直接 `doc.to_json()` + `storage_write_json` 的独立写点）；`ScrollState`/`scroll_step` 不应为本阶段改写。
- `packages/desktop/features/workspace-registry/src/maintenance.rs` — `clean_orphan_expanded` 的 `Phase::Ready` 单写门（第四个整文档写点），维护 `entries`/`scrollTop` 不变；`maintenance_ready`/`orphan_expanded_count` 只读 helper。
- `packages/desktop/features/workspace-registry/src/model.rs` — `WorkspaceEntry::from_json`、`raw_protected_keys`（`DC-20` 预处理先例）、`from_json_for`/`decode`（`registrable` 过滤处）、`to_json`（整文档序列化）、纯 `orphan_expanded_count`/`remove_orphan_expanded_keys`；可加同风格纯 `platform_mismatch` 统计 helper。
- `packages/desktop/features/workspace-registry/src/path.rs` — `HostPlatform`（`Win32`/`Darwin`/`Linux`）、`normalize_directory`/`directory_key`/`registrable`；`REG-02` 语义与 `HostPlatform::current()` 保持不动。
- `packages/desktop/features/workspace-registry/src/state.rs` — feature `Phase`（`Waiting`/`Booted`/`BootedDirty`/`Ready`）、`ScopeState`（已含内存 `raw_protected`、`scroll`、`sessions`、`availability`、`add_open`、`waterlines` 等，不参与 `PartialEq`/`to_json`）、`DialogState` 与穷尽 helper。
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — `host_platform()` 返回 `HostPlatform::current()`；`storage_ready()`/`storage_boot_readable()`/`storage_read_json`/`storage_write_json` 适配器实现；overlay/登记接线（本阶段不新增 overlay）。
- Story/adapter 既有回归基线：`Workspaces/Registry` variants `0..=11`、`Timeline/Rewind`/`Timeline/Fork`（Phase 5 记录与 05-HIST-REGRESSION）、`--list-stories` 可作 Model/Story 回归；`Path boundaries` 垃圾拒绝期望不能变。
- 既有验收/簿记材料：`06`–`11` 的 `*-VERIFICATION.md`/`*-SUMMARY.md`/`*-UAT.md`/`*-REVIEW*.md`；`.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/{04-REVIEW-DISPOSITION.md,04-UAT.md,04-VERIFICATION.md,04-02-SUMMARY.md}`；`.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/{03-REVIEW-DISPOSITION.md,03-REAL-HOST-GATE.md,03-01-SUMMARY.md}`；`.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/{05-REAL-HOST-GATE.md,05-HIST-REGRESSION.md,05-ACCEPTANCE-MATRIX.md,05-EVIDENCE-ARCHIVE.md}`；`.planning/debug/{session-list-event-flush-idle.md,session-row-focus-fallback-target.md}`；`.planning/research/{PITFALLS.md,SUMMARY.md}`（P-12/P-13/P-20..24 与 Phase 12 协议）。

### Established Patterns
- 隔离 Rust feature crate + 薄 `App` 适配器 + `StateSlots`（无新 `App` 字段）且 `#![forbid(unsafe_code)]`；`ScopeState` 承载非持久化内存簿记，绝不进入 `WorkspaceRegistry`/`PartialEq`/`to_json`。
- 写纪律：候选 clone → `!changed` 早退；`Phase::Ready` + `persists()` 门；单次 `registry_mut()` 单写；`persists()==false` fixture 不写真实存储；写点必须与 `value`/`updated_at` 及代码写门配对论证（SQL 同值跳过更新，`updated_at` 单独不能证明零调用）。
- 显式状态机/纯 helper；`std::time::Instant/SystemTime` 禁用（wasm 时钟检查）；`std::env::var` 禁用；零自动化测试（无 `#[test]`/`#[cfg(test)]`/test 文件/mock），不运行 `cargo test`/`bun test`。
- Story append-only 顺序已冻结（`0..=11`）；新 Story 修改非本阶段计划；`--tree`/脚本输出证据与真机证据严格分标签；`persists()==false` 不能证明 `Booted`/`BootedDirty` 或 prompt 焦点。
- 证据纪律：`[Model/Story — persists()==false]`、`[Fixture/model — persists()==false]`、`[Build/check]`、`[Code audit]`、`[Real-host — synthetic-attendance]`、`[Real-host — diagnostic-build synthetic-attendance]`、`[Real-host — human-attended]` 严格分离；`App::attended()` 仅写许可。
- 真机协议：`packages/desktop` cwd；隔离 `RUNE_DIRS_ROOT`/scratch DB/ports；正常 quit（`titlebar close → 退出`，exit 0，不 force-kill）；write-behind ~2s 后 ≥4s settle 并 flush；seed 前导出原 `value` 备份、warm boot 或仅 scratch `DELETE FROM boot`；中性路径/IDs，临时脚本/证据/代理只放 `<temp>` 并清理；无遮挡窗口协议用于时序/焦点观测，避免 covered-window `tree` 陈旧伪影。
- 流程：全局 `AGENTS.md` 禁 `git add`/`git commit`；所有产物留工作树；单 owner 串行修改共享文档；历史记录不改写，只在活动文档追加 dated 章节/指针；`04-VERIFICATION.md` `covered_files` 被 digest 哈希不可编辑。

### Integration Points
- `lib.rs::hydrate_scope`（3 个 decode 点 + `phase_tag == 2` 晋升）接入 `platform_mismatch_entries` 重建与 `BootedDirty` 写跳过；`state.rs::ScopeState` 加非持久化 mismatch 字段；`model.rs`/`path.rs` 加纯统计 helper；`actions.rs::commit_candidate`、`scroll.rs::persist_user_offset`、`maintenance.rs::clean_orphan_expanded` 接入统一写阻断检查（可在 feature 内定义小 helper 读取 scope 的 mismatch 状态，注意不借用冲突）。
- `packages/desktop/apps/desktop/src/workspace/registry.rs` 仅可能用于临时 `V11_TEMP_DIAGNOSTIC_HOOK` 诊断构建与 Web `ServerKey` 归一（如实测需要），必须恢复干净；其余适配器只读/真机观测入口。
- `.planning/phases/12-owner/` 新建全部评估/验收/对账记录；对归档 gate/HIST/UAT/debug/disposition 的少量 dated 追加/修订由单一 owner 在代码与真机冻结后串行执行。
- `.planning/STATE.md`/`ROADMAP.md`/`REQUIREMENTS.md` 的本阶段 status/checklists 由 orchestrator/后续 transition 更新；本阶段讨论产物仅 `12-CONTEXT.md`/`12-DISCUSSION-LOG.md`。

</code_context>

<specifics>
## Specific Ideas

- 用户明确指示：不提问，全部灰区按最佳工程判断决定并记录；因此以上所有区域决策与 Decided autonomously 均为锁定上下文，planner/executor 应直接执行，除非发现源码事实冲突并在 SUMMARY 记录原因。
- `BootedDirty` 诊断构建若做：hook 只加 `V11_TEMP_DIAGNOSTIC_HOOK` 标记行，强制 `storage_ready()` 在初始 boot packet 读取后 3s 返回 false（保留真实 `persists()==true`、不改 `packages/core` 存储引擎）；先 warm `boot` 确认 `Booted` 能看到预置标题；Case 1 早编辑（fold/rename）释放后正常退出 SQL 验证预置记录与早编辑均在；Case 2 早编辑后改回 boot 值用诊断写调用计数对照 SQL `value`/`updated_at`；结束 `rg -n "V11_TEMP_DIAGNOSTIC_HOOK" packages/desktop` exit 1、`git diff` 无 hook 残留、clean rebuild 新 SHA，后续 clean 证据与诊断证据分开标签。
- `HostPlatform` 非截断探测可用 native POSIX 隔离 scratch：seed SQLite `state` 一条合法 POSIX entry（如 `/work/alpha`）与一条合法 Win32 entry（如 `D:/work/win-seed`）+ 各自 `expanded`（并导出原 `value` 备份）；启动 clean binary，执行滚动/折叠/维护清理/重命名/添加等操作，≥4s settle 后正常退出；离线只读 SQL 验证 `value` 字节 SHA 与 `updated_at` 均未变、foreign 原始记录保留；Web localStorage 同场景仅在 EVL-02 fresh bundle 可运行时执行。
- Web EVL-02 预检当前 macOS 已知：`pwsh not found`、`wasm-bindgen not found`；executor 仍需再查 PATH/`~/.cargo/bin`/`cargo home` 是否已有 `0.2.129` 与 wasm target；不得安装；记录实际结果。fresh bundle 不存在时不要构建/不要引用盘上旧 bundle 结果。
- 真机 synthetic 验收必须把 agent 驱动交互一律标 `[Real-host — synthetic-attendance]`；即使窗口在前台、零输入观察窗口也不能写成 human-attended。人类 checklist 中每个未实际出席项保持 `[pending (manual/human-attended)]`，gate frontmatter 保持 `partial`/`human_needed`。无人类出席时不存在 `[Real-host — human-attended]` 记录；若未来有人类出席，按 date + clean binary SHA-256 + presets/flags + `attendance: human-attended live` + 具体观察笔记记录。
- 簿记修改前备份所有目标 `.planning` 文件到 `<temp>/planning-backup/` 并保存 pre-edit SHA-256 清单；修改只用 `edit` 定点进行，保留历史正文、时间戳、SHA；不要碰 `04-VERIFICATION.md` 与归档 `v1.0-MILESTONE-AUDIT.md`/`v1.0-REQUIREMENTS.md`；`03-IN-01` erratum 使用正确命令 `git diff --name-only bbb22becbb..HEAD -- packages/desktop` 与归档路径，不重写 `03-01-SUMMARY.md` 历史 prose。
- 最终 clean source 重建前确认所有源码修改（写跳过、mismatch 字段/写门、可能的 wasm key 归一）已冻结；后续只读卫生核验与最终 binary SHA-256 记录是唯一最终构建声明；早期观测若在旧 binary 则显式记录 build-skew 并在受影响行重跑或标旧。
- 隐私与清理：所有脚本/报告/截图/SQL dump/代理仅放批准的外部 `<temp>`（优先 `/private/var/folders/.../T/opencode` 或对应平台 temp）；记录中用中性 `/work/...`、`D:/work/...`、`ses_v11_*`；`password=` 一律 `<redacted>`；完成后删除临时脚本与 dumps（记录的哈希/摘录可留），确保 repo 内无临时文件。

</specifics>

<deferred>
## Deferred Ideas

- 人类实际出席的 ACC-02/ACC-03/ACC-04/ACC-05 human 子行在真实人类完成观察前保持 `[pending (manual/human-attended)]`，整体 gate `partial`/`human_needed`；本阶段只能产出完整 checklist、agent synthetic 记录与诚实 pending，不能关闭 human gate。
- 多窗口/并发 `Early → Ready` 的 field-level 文档合并、server-reported platform 新来源、跨 OS 远端实机 server（若环境无 Linux 远端）不在本阶段实现，仅作为有界评估的残余边界文档化。
- Web fresh bundle 若因工具链 blocker（`pwsh`/`wasm-bindgen 0.2.129` 缺失）无法构建/观测，浏览器真机行与 Web 非截断证明保持 `blocked`/`pending` 并记录精确 blocker，不升级为 pass；不授权安装工具链。
- OS-native Add picker 不可 inspect 驱动导致的 Phase 10 real-host add-flow 行、以及任何当前 harness 不可达的焦点/视觉交互行仍保持 `not_observed`/pending 并引用已有 Model/Story/代码证据，不伪造观测。
- 无新增能力；讨论未产生新功能或超出 Phase 12 范围的修改（`@` 短路径保持 Closed / won't do）。

</deferred>
