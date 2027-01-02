# Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账 - Pattern Map

**Mapped:** 2027-01-02
**Files analyzed:** 21（7 个新 `.md` 记录 + 6 个修改 feature `.rs` + 1 个条件修改 adapter `.rs` + 7 个修改既有 `.planning` 记录；另有 `path.rs`、`storage.rs`、`key.rs` 等只读参考）
**Analogs found:** 21 / 21（所有 analog 均用 `git ls-files -- <path>` 核验；未引用任何 `.gsd`/capability 镜像路径）
**Citation base:** 以下 `file:line` 均相对仓库根；`packages/desktop/*` 的源码行号来自 2027-01-02 当前工作树（HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`，含未提交 Phase 10/11 改动）的 `Read`/`rg`/`wc -l` 实测。Rune/Cargo 命令均在 `packages/desktop` cwd 执行。

---

## 0. How the Planner Uses This Map

- **范围锁定**：本阶段只改动 `features/workspace-registry/src/{state,model,lib,actions,scroll,maintenance}.rs`（+ 仅在证据需要时临时改 `apps/desktop/src/workspace/registry.rs`，必须恢复干净），以及 `.planning/` 记录文档。不改 `path.rs`、`host.rs`、`sessions.rs`、`session_cache.rs`、`availability.rs`、`view.rs`、`dialog.rs`、Story 文件、locale、`Cargo.toml`/`Cargo.lock`、`packages/core|server|protocol|schema`、pinned Rune、`react.rs`、`shell/tabs/actions.rs`、需求文档/参考图。
- **硬性规则（每个 PLAN 的 guardrails 必须包含）**：
  - 全局 `AGENTS.md`：禁止 `git add` / `git commit`；所有产物留工作树；不改历史 SHA/时间戳/观察正文。
  - `packages/desktop/AGENTS.md`：`packages/desktop` **零自动化测试**（无 `#[test]`/`#[cfg(test)]`/`tests.rs`/`*_tests.rs`/mock；不跑 `cargo test`/`bun test`）；cargo 与 `scripts/*` 命令必须以 `packages/desktop` 为 cwd（不传 `--manifest-path`）；feature crate 保持 `#![forbid(unsafe_code)]`；`apps/desktop/src` 零 `use crate::*;`；`struct App <= 94` 有效字段；所有 tracked `.rs <= 800` raw physical lines；无 `std::time::Instant`/`SystemTime::now`；零新 `App` 字段；无新 Story variant。
  - 单 owner 串行：ACC-06 的所有 `.planning` 修改必须在代码与真机证据冻结后由单一任务串行执行，改前备份到 `<temp>/planning-backup/` 并记录 pre-edit SHA-256 清单。
  - 临时脚本/报告/截图/SQL dump/代理仅放 `<temp>`（批准目录 `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode` 或平台 temp），用后删除；记录只用中性路径/IDs（`/work/...`、`D:/work/...`、`ses_v11_*`），`password=` 一律 `<redacted>`；不得出现个人路径/真实 session ID/凭据/tailnet hostname。
- **Tracked-source gate 结果（2027-01-02 实测）**：
  - TRACKED（可直接作为 analog/引用）：`packages/desktop/features/workspace-registry/src/{lib,state,model,path,actions,scroll,host}.rs`、`packages/desktop/apps/desktop/src/workspace/registry.rs`、`packages/desktop/apps/desktop/src/workspace/lifecycle/storage.rs`、`packages/desktop/crates/opencode-kit/src/servers/key.rs`、`packages/desktop/scripts/{guardrails.sh,guardrails.ps1,web.ps1,web-clock.ts,clippy.sh,arch-check.sh}`、`packages/desktop/scripts/guardrails/run.mjs`、`.planning/research/PITFALLS.md`、`.planning/milestones/v1.0-phases/03-…/03-{REVIEW-DISPOSITION,REAL-HOST-GATE}.md` 与 `03-01-SUMMARY.md`、`04-…/04-{REVIEW-DISPOSITION,UAT,VERIFICATION,02-SUMMARY,REVIEW}.md`、`05-…/05-{ACCEPTANCE-MATRIX,EVIDENCE-ARCHIVE,HIST-REGRESSION,REAL-HOST-GATE,VERIFICATION}.md`、`.planning/debug/{session-list-event-flush-idle,session-row-focus-fallback-target}.md`、`.planning/phases/06-…/06-{REVIEW-DISPOSITION,VERIFICATION}.md`、`.planning/phases/08-…/08-{UAT,VERIFICATION}.md`、`.planning/phases/09-…/09-{UAT,VERIFICATION}.md`。
  - UNTRACKED 但属于**未提交工作树源码**（非 gitignore、非 `.gsd` 镜像，Phase 10/11 产物，按全局规则原本不 commit）：`packages/desktop/features/workspace-registry/src/maintenance.rs`（目标修改文件）、`.planning/phases/11-…/`（含 `11-VERIFICATION.md`/`11-UAT.md`/`11-PATTERNS.md`）、`.planning/phases/10-…/`（含 `10-UAT.md`）。不要把 Phase 11 文档当作已 tracked 的历史 analog；优先改用 tracked 的 `05-*`/`04-*`/`08-*` 文件。
  - 不存在 `.gsd/capabilities` 或其它 gitignored 镜像被引用。
- **行预算实测（当前 → 建议目标 / 硬顶 800）**：`state.rs` 548 → ≤560；`model.rs` 422 → ≤460；`lib.rs` 613 → ≤675；`actions.rs` 738 → ≤750（仅剩 62 行，禁止任何额外扩展）；`scroll.rs` 434 → ≤450；`maintenance.rs` 182 → ≤205；adapter `registry.rs` 650 → 仅临时 hook，最终 clean 恢复/仅 ServerKey 归一（≤670）。不新增 `.rs` 模块文件（helper 放 `model.rs` 现有边界附近，满足 folder-shape/单字模块规则）。
- **建议执行波次（互不冲突）**：
  - **Wave A — 代码冻结（EVL-01 + EVL-03）**：`state.rs`、`model.rs`、`lib.rs`（3 个 decode 点 + `phase_tag==2` 写跳过/写门）、`actions.rs`、`scroll.rs`、`maintenance.rs`（四个整文档写点统一写门）。同 wave 保证新 helper 有调用者（clippy `-D warnings` 无 dead_code）。
  - **Wave B — 最终 clean 构建与只读检查**：`cargo build -p opencode-desktop`、feature clippy、wasm check + web-clock、guardrails、手工 untracked 检查、隐私/禁改表面 diff、`git diff --cached` 空、记录 clean binary SHA-256。
  - **Wave C — 有界评估与真机 synthetic 证据**：EVL-01/02/03、ACC-01..05；可选临时诊断构建/临时 harness 全在 `<temp>`，结束后 clean rebuild + 新 SHA；若无法观测则诚实 blocked/pending。
  - **Wave D — 单 owner 簿记对账（ACC-06）**：备份 + SHA 清单 → 新建全部 Phase 12 记录 → 串行修改 disposition/UAT/gate/HIST/debug → 跑 §1.3 一致性 checker → 最终只读卫生。

---

## 1. File Classification

### 1.1 Rust 源码

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality | Line Budget / Note |
|---|---|---|---|---|---|
| `packages/desktop/features/workspace-registry/src/state.rs` | state container（memory-only bookkeeping） | in-memory state（不持久化） | 自身 `ScopeState.raw_protected`（`state.rs:46-60`）、`State::is_unavailable`（`:382-387`） | exact（same file） | 548 → ≤560 / ≤800；只加 `platform_mismatch_entries: usize` 与可选只读 accessor |
| `packages/desktop/features/workspace-registry/src/model.rs` | domain model / pure helper | pure transform | `raw_protected_keys`（`model.rs:58-70`）、`orphan_expanded_count`/`remove_orphan_expanded_keys`/`is_orphan_key`（`:391-418`） | exact | 422 → ≤460 / ≤800；helper 可访问私有 `WorkspaceEntry::from_json` |
| `packages/desktop/features/workspace-registry/src/lib.rs` | hydration/decode boundary + wiring | request-response（state machine） | `install`（`lib.rs:82-89`）、`hydrate_scope`（`:91-234`） | exact | 613 → ≤675 / ≤800；3 个 raw decode 点 + `phase_tag==2` 晋升写 |
| `packages/desktop/features/workspace-registry/src/actions.rs` | action handler / writer | CRUD write | `apply_change`（`actions.rs:184-216`）、`commit_candidate`（`:218-262`） | exact | 738 → ≤750 / ≤800（**仅 62 行余量**；只改 `Ready` 分支写门） |
| `packages/desktop/features/workspace-registry/src/scroll.rs` | scroll persistence writer | effect → single write | `persist_user_offset`（`scroll.rs:378-434`） | exact | 434 → ≤450 / ≤800；只改 `Phase::Ready` 分支写门 |
| `packages/desktop/features/workspace-registry/src/maintenance.rs` | maintenance action / writer | single-write batch | 自身 `clean_orphan_expanded`（`maintenance.rs:67-116`） | exact（target 自身；工作树 untracked） | 182 → ≤205 / ≤800；只改写门，保持 orphan/entries 语义 |
| `packages/desktop/apps/desktop/src/workspace/registry.rs`（条件） | adapter / host boundary | request-response | 自身 `storage_ready`/`storage_read_json`/`storage_write_json`（`registry.rs:332-346`）、`host_platform`（`:36-38, 284-286`） | role-match | 650 → ≤670 / ≤800；**默认只读**；仅临时 `V11_TEMP_DIAGNOSTIC_HOOK` 或 wasm `ServerKey` 归一时改，必须恢复干净 |
| `packages/desktop/features/workspace-registry/src/path.rs`（只读参考） | platform/path predicate | pure predicate | `HostPlatform`（`path.rs:15-20`）、`current()`（`:31-39`）、`registrable`（`:64-97`） | exact reference | 213；**逐字不改**（`REG-02`/`HostPlatform` 契约） |

### 1.2 新建 `.planning/phases/12-owner/` 记录（Documentation records）

| New File | Role | Data Flow | Closest Analog | Match Quality | Note |
|---|---|---|---|---|---|
| `12-EVL-BOOTEDDIRTY.md` | evaluation record | documentation | `05-ACCEPTANCE-MATRIX.md`（证据矩阵/状态表）+ `05-EVIDENCE-ARCHIVE.md:38-53`（build/check 表）+ `PITFALLS.md` P-21 | role-match | 双 `Phase` 对照表、写跳过结果/残余边界、证据标签/命令/SHA/时间 |
| `12-EVL-WEB-PHASE4.md` | evaluation record | documentation | `05-EVIDENCE-ARCHIVE.md:38-53`（build/check + toolchain probe）+ `05-REAL-HOST-GATE.md:19-30` | role-match | 预检输出、blocker、（若可用）fresh bundle mtime/SHA + 观测矩阵 |
| `12-EVL-HOSTPLATFORM.md` | evaluation record | documentation | `05-ACCEPTANCE-MATRIX.md:25-63` + `04-02-SUMMARY.md:140-153` | role-match | 限制/workaround、非截断探测证据、boundary/blocked 标签 |
| `12-ACCEPTANCE-MATRIX.md` | acceptance matrix | documentation | `05-ACCEPTANCE-MATRIX.md`（完整结构） | exact | 全需求 ID 行：证据类别/来源/状态；零跨级升级 |
| `12-HUMAN-ATTENDED-CHECKLIST.md` | human checklist | documentation | `05-REAL-HOST-GATE.md:38-76`（Check/Status/Observation 表）、`08-UAT.md:20-48`、`04-UAT.md:32-46` | role-match | 每条初始 `pending (manual/human-attended)` + 未来人类出席记录要求 |
| `12-REAL-HOST-ACCEPTANCE.md` | real-host synthetic evidence record | documentation | `04-02-SUMMARY.md:140-153`（Sub-check/Observed/Status 表）+ `05-REAL-HOST-GATE.md:19-30` + `05-EVIDENCE-ARCHIVE.md:67-78` | role-match | 绑定 clean binary SHA；不可达项 `not_observed`/pending |
| `12-RECONCILIATION.md`（文件名 planner 裁量，见 A5） | reconciliation / erratum record | documentation | `05-EVIDENCE-ARCHIVE.md:92-99`（hygiene/scope audit）+ `04-REVIEW-DISPOSITION.md` / `03-REVIEW-DISPOSITION.md` | role-match | 含 dated `03-IN-01` erratum、backup 路径+SHA 清单、checker 结果；若并入其它 Phase 12 文档，`03` disposition Source 必须指向真实存在的路径/章节 |

### 1.3 修改既有 `.planning` 记录（书簿对账，单 owner 串行）

| Modified File | Role | Data Flow | Closest Analog | Match Quality | Current Key Lines |
|---|---|---|---|---|---|
| `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md` | disposition（YAML+表格+计数） | bookkeeping edit | 自身 + `06-REVIEW-DISPOSITION.md`（同 YAML+表格布局） | exact | YAML `IN-01` `:30-33`；表 `IN-01` `:64`；计数 `:46-50`；允许 token `:69` |
| `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-UAT.md` | UAT record | bookkeeping edit | 自身 + `08-UAT.md`（状态/跳过行格式） | exact | `status: diagnosed` `:2`；Test 4 `:32-36`；`G-04-4` `:59-81`；陈旧指针 `:111` |
| `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md` | disposition（表格+frontmatter 计数） | bookkeeping edit | 自身 + §1.3 checker | exact | frontmatter `:1-15`；`IN-01` `:25`；表头 `:19-20` |
| `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-REAL-HOST-GATE.md` | continuation gate | bookkeeping edit | 自身 + `03-REAL-HOST-GATE.md` | exact | 链接 `:21`；A-1 行 `:59`；BootedDirty 行 `:60`；总 gate `:78-82`；历史真话 `:40` |
| `.planning/milestones/v1.0-phases/05-retained-scope-acceptance-hist-regression/05-HIST-REGRESSION.md` | regression record | bookkeeping edit | 自身 + `05-REAL-HOST-GATE.md` | exact | 历史真话 `:20`；code-audit 表 `:28-47`；pending 表 `:73-83` |
| `.planning/debug/session-list-event-flush-idle.md` | debug record | bookkeeping pointer edit | 自身 `## Resolution`/follow-up `:114-119,169-184` | exact | frontmatter `:1-10`；`next_action` `:17`；`verification` `:118` |
| `.planning/debug/session-row-focus-fallback-target.md` | debug record | bookkeeping dated closure pointer | 自身 + `04-02-SUMMARY.md` | exact | frontmatter `:1-11`；历史诊断正文不改 |

**Do NOT edit（只读守卫）**：
- `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-VERIFICATION.md` — `covered_files`（`:6-25`）与 `covered_digest`（`:26`）被 digest 哈希；历史 claims 不改。
- `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md` — 历史 prose（`:230-264` 等）不改；只在 `12-RECONCILIATION.md` 写 dated erratum（正确命令 `git diff --name-only bbb22becbb..HEAD -- packages/desktop`、归档路径）。
- 归档 `v1.0-MILESTONE-AUDIT.md`、`v1.0-REQUIREMENTS.md`、`04-REVIEW.md` 正文、`docs/changes/.../requirement*.md`、参考图、feature `Cargo.toml`、`packages/desktop/Cargo.*`、Story/i18n/`view.rs` 等。

---

## 2. Pattern Assignments

### `packages/desktop/features/workspace-registry/src/state.rs` (state container, memory-only)

**Analog:** 自身 `ScopeState.raw_protected`（`state.rs:46-60`）与 `ScopeState::new`（`:63-79`）

**Memory-only 字段模式**（`state.rs:46-60`）：
```rust
pub(crate) struct ScopeState {
    pub(crate) phase: Phase,
    pub(crate) generation: u64,
    pub(crate) scroll: RefCell<ScrollState>,
    pub(crate) sessions: RefCell<SessionStore>,
    pub(crate) availability: RefCell<ScopeAvailability>,
    pub(crate) add_open: RefCell<AddOpenState>,
    pub(crate) add_open_fetched: RefCell<Option<AddOpenFetched>>,
    pub(crate) waterlines: RefCell<BTreeMap<String, WaterlineState>>,
    pub(crate) spelling_checked: Cell<bool>,
    pub(crate) spelling_stamp: Cell<Option<u64>>,
    pub(crate) focus_restore: SessionFocusRestore,
    /// Raw pre-`registrable` protection keys rebuilt at every decode site; memory-only.
    pub(crate) raw_protected: BTreeSet<String>,
}
```
**要仿照的要点**：
- 新字段加在 `raw_protected` 之后并带同样注释风格：`pub(crate) platform_mismatch_entries: usize,` — 注释明确「rebuilt at every decode site; memory-only; non-persistent」。**不**放到 `WorkspaceRegistry`（`model.rs:81-87` 只有 `entries`/`scroll_top`/`expanded`）、不进 `PartialEq`/`to_json`/日志/错误字符串。
- `ScopeState::new`（`:63-79`）初始化 `platform_mismatch_entries: 0,`（紧跟 `raw_protected: BTreeSet::new(),`）。
- 可仿照 `State::is_unavailable`（`state.rs:382-387`）增加只读查询（planner 可选择直接读字段以避免额外借用）：
```rust
pub fn is_unavailable(&self, scope: &ServerScope, key: &str) -> bool {
    self.scopes
        .get(scope)
        .is_some_and(|ss| ss.availability.borrow().row_forces_closed(key))
}
```
→ 对应 `pub(crate) fn platform_mismatch(&self, scope: &ServerScope) -> bool { self.scopes.get(scope).is_some_and(|ss| ss.platform_mismatch_entries > 0) }`。若加 accessor，确保至少一个 caller（clippy `-D warnings`）。
- **不要改** `State::open_keys` 中 `HostPlatform::current()` 调用（`state.rs:395-404`）、`Phase` 枚举（`:19-44`）或 `DialogState`。

---

### `packages/desktop/features/workspace-registry/src/model.rs` (domain model / pure helper)

**Analog:** `raw_protected_keys`（`model.rs:58-70`）、`WorkspaceEntry::from_json`（`:22-43`）、`orphan_expanded_count`/`is_orphan_key`（`:391-418`）

**现有 raw 预过滤 helper 模式**（`model.rs:58-70`）：
```rust
/// Protection keys from the raw persisted JSON: every `WorkspaceEntry::from_json`-valid record
/// normalized to its platform key, collected BEFORE any `registrable` filter (DC-20 Definition A).
pub fn raw_protected_keys(value: &Value, platform: HostPlatform) -> BTreeSet<String> {
    value
        .get("entries")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(WorkspaceEntry::from_json)
        .map(|entry| directory_key(&entry.directory, platform))
        .filter(|key| !key.is_empty())
        .collect()
}
```
**结构有效性入口**（`model.rs:22-43`，私有，所以 helper 必须留在 `model.rs` 同模块；`path.rs` 无法直接调用）：
```rust
impl WorkspaceEntry {
    fn from_json(value: &Value) -> Option<Self> {
        let directory = value.get("directory")?.as_str()?.to_owned();
        if directory.trim().is_empty() || directory.contains('\0') {
            return None;
        }
        let title = value.get("title")?.as_str()?.to_owned();
        let order = value.get("order")?.as_f64().filter(|v| v.is_finite())?;
        let created_at = value.get("createdAt")?.as_f64().filter(|v| v.is_finite())?;
        let removed_at = value.get("removedAt").and_then(Value::as_f64).filter(|v| v.is_finite());
        Some(Self { directory, title, order, created_at, removed_at })
    }
}
```
**纯 helper 风格**（`model.rs:391-418`）：
```rust
pub fn orphan_expanded_count(&self, protected: &BTreeSet<String>) -> usize {
    self.expanded.keys().filter(|key| is_orphan_key(key, protected)).count()
}
...
fn is_orphan_key(key: &str, protected: &BTreeSet<String>) -> bool {
    key.is_empty() || !protected.contains(key)
}
```
**建议新增（与 `raw_protected_keys` 相邻，复用 `WorkspaceEntry::from_json` 与 `registrable`）**：
```rust
/// Count of structurally valid raw entries that fail `registrable` on `platform` but are
/// registrable on at least one other host platform. Entries rejected on every platform
/// (relative/empty/whitespace/device/pseudo-UNC/NUL) are excluded.
pub fn platform_mismatch_entries(value: &Value, platform: HostPlatform) -> usize {
    value
        .get("entries")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(WorkspaceEntry::from_json)
        .filter(|entry| platform_mismatch(&entry.directory, platform))
        .count()
}

fn platform_mismatch(directory: &str, platform: HostPlatform) -> bool {
    !registrable(directory, platform)
        && [HostPlatform::Win32, HostPlatform::Darwin, HostPlatform::Linux]
            .into_iter()
            .filter(|other| *other != platform)
            .any(|other| registrable(directory, other))
}
```
- `model.rs:6` 已导入 `HostPlatform, default_title, directory_key, normalize_directory, registrable`，无需新 import；`HostPlatform` 已派生 `PartialEq`（`path.rs:15`）。
- 可选 re-export 到 `lib.rs`（现 `lib.rs:53` 是 `pub use model::{DOCUMENT_VERSION, RegisterResult, WorkspaceEntry, WorkspaceRegistry, raw_protected_keys};`）；若仅 feature 内部用则 `pub(crate)` + lib.rs 内部 `use crate::model::platform_mismatch_entries`，避免扩大公开 API。
- **不要改** `from_json_for`/`decode` 丢弃语义（`model.rs:113-163`；`registrable` 过滤在 `:125-128`，`expanded` 保留在 `:144-157`）、`to_json`（`:165-172`，保留 `"version": DOCUMENT_VERSION`）、`remove`（`:265-283` Locked ADR）、`orphan_expanded_count`/`remove_orphan_expanded_keys`。

---

### `packages/desktop/features/workspace-registry/src/lib.rs` (hydration/decode boundary + DC-27 write-skip + EVL-03 gate)

**Analog:** `install`（`lib.rs:82-89`）、`hydrate_scope` 的 `install`/ready/boot decode 块（`:91-234`）

**三个 raw decode 点现有 `raw_protected` 模式**：
- `install`（`lib.rs:82-89`）：
```rust
pub fn install(host: &mut dyn WorkspaceRegistryHost, scope: ServerScope, value: &Value) {
    let platform = host.host_platform();
    let doc = WorkspaceRegistry::from_json_for(value, platform);
    let mut scope_state = ScopeState::new(Phase::Ready(doc));
    scope_state.raw_protected = raw_protected_keys(value, platform);
    let state = host.registry_mut();
    state.scopes.insert(scope, scope_state);
}
```
→ 同一处加：
```rust
scope_state.platform_mismatch_entries = platform_mismatch_entries(value, platform);
```
- ready `0 | 1` 分支（`lib.rs:140-184`）：raw decode `:141-150`，`raw_protected` 赋值 `:167`：
```rust
let raw = host.storage_read_json(STORAGE_NAMESPACE, &key);
let platform = host.host_platform();
let doc = raw.as_ref().map(|value| WorkspaceRegistry::from_json_for(value, platform)).unwrap_or_default();
let raw_protected = raw.as_ref().map(|value| raw_protected_keys(value, platform)).unwrap_or_default();
...
scope_state.phase = Phase::Ready(doc);
scope_state.raw_protected = raw_protected;
```
→ 用完全相同的 `raw` 重建 `let platform_mismatch = raw.as_ref().map(|value| platform_mismatch_entries(value, platform)).unwrap_or_default();`，在 `scope_state` 块内赋值 `scope_state.platform_mismatch_entries = platform_mismatch;`（注意保持 `phase_tag == 1` 时的 generation/spelling 逻辑不变）。
- boot 分支（`lib.rs:188-225`）：raw decode `:189-198`，赋值 `:209-210`；同样重建并赋值。`Waiting` 分支（`:226-232`）无 raw decode，字段保持初值 0。

**`phase_tag == 2`（`BootedDirty → Ready`）当前代码**（`lib.rs:116-139`）：
```rust
if ready {
    match phase_tag {
        2 => {
            // Early boot-packet edits win; promote and write once now that storage is ready.
            let value = {
                let state = host.registry_mut();
                let Some(scope_state) = state.scopes.get_mut(scope) else {
                    return false;
                };
                scope_state.sync_scroll();
                let value = match &scope_state.phase {
                    Phase::BootedDirty(doc) => doc.to_json(),
                    _ => return false,
                };
                let current = match &scope_state.phase {
                    Phase::BootedDirty(doc) => doc.clone(),
                    _ => unreachable!(),
                };
                scope_state.phase = Phase::Ready(current);
                value
            };
            host.storage_write_json(STORAGE_NAMESPACE, &key, &value);
            return true;
        }
```
**DC-27 + EVL-03 改写模式**（始终晋升 `Phase::Ready`；读一次 stored；semantic equality 决定写；mismatch > 0 绝不写；不持有 `registry_mut` 借用时调用 host storage）：
```rust
2 => {
    // Early boot-packet edits win; promote and write once now that storage is ready.
    let (candidate, mismatch) = {
        let state = host.registry_mut();
        let Some(scope_state) = state.scopes.get_mut(scope) else {
            return false;
        };
        scope_state.sync_scroll();
        let candidate = match &scope_state.phase {
            Phase::BootedDirty(doc) => doc.clone(),
            _ => return false,
        };
        let mismatch = scope_state.platform_mismatch_entries;
        scope_state.phase = Phase::Ready(candidate.clone());
        (candidate, mismatch)
    };
    if mismatch == 0 {
        let stored = host.storage_read_json(STORAGE_NAMESPACE, &key);
        let platform = host.host_platform();
        let same = stored
            .as_ref()
            .map(|value| WorkspaceRegistry::from_json_for(value, platform) == candidate)
            .unwrap_or(false);
        if !same {
            host.storage_write_json(STORAGE_NAMESPACE, &key, &candidate.to_json());
        }
    }
    return true;
}
```
要点（`CONTEXT.md:23-25`、`RESEARCH.md:191-200`）：
- **只读一次** `storage_read_json`（不新增第二份读取；保留 `sync_scroll()` 行为；不做字段级合并）。
- stored 为 `None`（或无法解码→default≠candidate）或语义不等才写**一次**；相等则跳过写调用；**始终** `Phase::Ready(candidate)`。
- `platform_mismatch_entries > 0` 时跳过写（仍推进 Ready 与内存态），storage `value` 字节与 `updated_at` 原样。
- 并发 `Early → Ready` 外部存储整文档覆盖仍作为未解决边界写入 `12-EVL-BOOTEDDIRTY.md`，不声称合并安全。
- `hydrate_scope` 其余相位/`install` 无 `persists()` 分支不动；`path.rs:31-39` 的 `HostPlatform::current()` 与 `from_json_for` 解码语义不动。

**写门统一 helper（可选但推荐，减少四处重复）**：在 feature 内定义小 helper（放 `state.rs` 或 `model.rs`，如 `pub(crate) fn write_blocked(scope_state: &ScopeState) -> bool { scope_state.platform_mismatch_entries > 0 }` 或直接读字段），避免每处重复 `> 0` 语义。**不要**新建模块文件（folder-shape/单字模块）。

---

### `packages/desktop/features/workspace-registry/src/actions.rs` (write point #1)

**Analog:** `commit_candidate`（`actions.rs:218-262`）

**当前 Ready 写点**（`actions.rs:227-260`）：
```rust
let (commit_ok, write) = {
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(scope) else {
        return false;
    };
    let prev = std::mem::replace(&mut scope_state.phase, Phase::Waiting);
    match prev {
        Phase::Booted(_) => { /* BootedDirty(candidate) ... */ }
        Phase::BootedDirty(_) => { scope_state.phase = Phase::BootedDirty(candidate); (true, None) }
        Phase::Ready(_) => {
            let value = if persists { Some(candidate.to_json()) } else { None };
            scope_state.phase = Phase::Ready(candidate);
            (true, value)
        }
        Phase::Waiting => { scope_state.phase = Phase::Waiting; (false, None) }
    }
};
if commit_ok && let Some(value) = write {
    host.storage_write_json(STORAGE_NAMESPACE, &storage_key(scope), &value);
}
commit_ok
```
**写门模式**（内存态更新保留，只有值构造受门控）：
```rust
Phase::Ready(_) => {
    let value = if persists && scope_state.platform_mismatch_entries == 0 {
        Some(candidate.to_json())
    } else {
        None
    };
    scope_state.phase = Phase::Ready(candidate);
    (true, value)
}
```
- `commit_ok` 保持 `true`，调用方（`apply_change` 返回值/`register_in` 结果）语义不变：mismatch scope 上用户编辑仅内存生效、不持久化。
- **不改** `apply_change`（`:184-216`）的 candidate clone + `!changed` 早退、`ensure_scope_exists`/`reject_until_hydrated`/`notReady` Toast（不新增提示）、`remove`/`remove_in`/`confirm_remove` Locked ADR 语义。

---

### `packages/desktop/features/workspace-registry/src/scroll.rs` (write point #2)

**Analog:** `persist_user_offset`（`scroll.rs:378-434`）

**当前 Ready 分支**（`scroll.rs:398-433`）：
```rust
match std::mem::replace(&mut scope_state.phase, Phase::Waiting) {
    Phase::Waiting => { scope_state.phase = Phase::Waiting; (false, None) }
    Phase::Booted(mut doc) => { /* BootedDirty(doc) no write when changed */ }
    Phase::BootedDirty(mut doc) => { scope_state.phase = Phase::BootedDirty(doc); (ch, None) }
    Phase::Ready(mut doc) => {
        if doc.set_scroll_top(y) {
            let value = doc.to_json();
            scope_state.phase = Phase::Ready(doc);
            (true, Some(value))
        } else {
            scope_state.phase = Phase::Ready(doc);
            (false, None)
        }
    }
}
...
if let Some(value) = write {
    host.storage_write_json(STORAGE_NAMESPACE, &storage_key(scope), &value);
}
```
**写门模式**（保持 `set_scroll_top` 的内存更新与 `doc_changed` 返回，仅跳过 `to_json`/写）：
```rust
Phase::Ready(mut doc) => {
    let changed = doc.set_scroll_top(y);
    let blocked = scope_state.platform_mismatch_entries > 0;
    let value = if changed && !blocked { Some(doc.to_json()) } else { None };
    scope_state.phase = Phase::Ready(doc);
    (changed, value)
}
```
- 保留 `persist_user_offset` 开头 `!y.is_finite() || y < 0.0`、`!host.persists()`、`can_commit`（`:385-389`）守卫；`Booted`/`BootedDirty` 无写路径不动。
- **不改** `ScrollState`/`ScrollPhase`/`scroll_step`（`:19-265`）与 `drain`（`:282-376`）的 effect/coalesce 逻辑。

---

### `packages/desktop/features/workspace-registry/src/maintenance.rs` (write point #3)

**Analog:** `clean_orphan_expanded`（`maintenance.rs:67-116`）

**当前写门**（`maintenance.rs:91-114`）：
```rust
let (removed, write) = {
    let state = host.registry_mut();
    let Some(scope_state) = state.scopes.get_mut(scope) else {
        return 0;
    };
    if !matches!(&scope_state.phase, Phase::Ready(_)) {
        return 0;
    }
    let raw = scope_state.raw_protected.clone();
    let Some(doc) = scope_state.phase.document_mut() else {
        return 0;
    };
    let protected = protected_keys(&raw, doc, platform);
    let removed = doc.remove_orphan_expanded_keys(&protected);
    let write = if removed > 0 && persists {
        Some((storage_key(scope), doc.to_json()))
    } else {
        None
    };
    (removed, write)
};
if let Some((key, value)) = write {
    host.storage_write_json(STORAGE_NAMESPACE, &key, &value);
}
removed
```
**写门模式**（在 `document_mut` 借用前读取 mismatch 字段）：
```rust
let blocked = scope_state.platform_mismatch_entries > 0;
let raw = scope_state.raw_protected.clone();
let Some(doc) = scope_state.phase.document_mut() else {
    return 0;
};
let protected = protected_keys(&raw, doc, platform);
let removed = doc.remove_orphan_expanded_keys(&protected);
let write = if removed > 0 && persists && !blocked {
    Some((storage_key(scope), doc.to_json()))
} else {
    None
};
```
- 保留 `is_current`、`Phase::Ready` 检查、`count == 0` 提前返回（`:88-90`）、`raw_protected` 重建/`protected_keys` Definition A（`:18-32`）与 `orphan_expanded_count`/`maintenance_ready`/`confirm_maintenance`/`open_maintenance_dialog` 不变；`entries`/`scrollTop` 不动；不弹 Toast。
- 与 `remove` Locked ADR 语义、`Path boundaries` Story 期望字节不变。

---

### `packages/desktop/apps/desktop/src/workspace/registry.rs` (adapter — 默认只读，条件临时改动)

**Analog:** `storage_ready`/`storage_read_json`/`storage_write_json`（`registry.rs:332-346`）、`host_platform`（`:36-38, 284-286`）

```rust
fn storage_ready(&self) -> bool { crate::storage::is_ready() }
fn storage_boot_readable(&self) -> bool { crate::storage::is_ready() || crate::storage::boot_packet().is_some() }
fn storage_read_json(&self, namespace: &str, key: &str) -> Option<Value> { crate::storage::json(namespace, key) }
fn storage_write_json(&mut self, namespace: &str, key: &str, value: &Value) { crate::storage::set_json(namespace, key, value); }
```
- 默认**不改**。若执行 EVL-01 诊断构建：只在此文件加临时标记 `V11_TEMP_DIAGNOSTIC_HOOK`（3s `storage_ready` 门，使用 `rune::time::Instant` / 非 wasm 真实 clock，不改 `packages/core` 存储、保持真实 `persists()==true`）；用后删 hook、`rg -n "V11_TEMP_DIAGNOSTIC_HOOK" packages/desktop` exit 1、clean rebuild 记录新 SHA。参考 `PITFALLS.md` P-21（`:884-895`）。
- 若 fresh Web 实测出现空列表且证据充分：仅在适配器归一 canonical `ServerKey`（参考 `servers/runtime.rs` 的 `same_peer_key` 语义，禁止在 feature 内散落 `cfg(wasm32)` 比较；`PITFALLS.md:974`）；否则不做投机修改。
- 相关只读事实（`EVL-01` 对照表引用）：`storage.rs` 自有 `Phase`（`:47-62`）、`Early` 进入/退出（`:161-164, 170`）、`is_ready()`（`:356-358`）、`boot_packet()`（native `:619-622`, wasm 恒 `None` `:623`）、`json()`（`:443-449`）、`set_json()`（`:482-484` 注释“An unchanged value writes nothing”不等于调用方未调 `storage_write_json`）。

---

## 3. Documentation Record Patterns (new + modified `.planning`)

### 3.1 `12-ACCEPTANCE-MATRIX.md` — exact analog `05-ACCEPTANCE-MATRIX.md`

**Frontmatter 模式**（`05-ACCEPTANCE-MATRIX.md:1-7`）：
```markdown
---
phase: 05-retained-scope-acceptance-hist-regression
plan: 01
artifact: retained-scope-acceptance-matrix
created: "2026-12-29"
status: partial
---
```
**证据类别声明**（`:25-32`）— 不升级；Phase 12 需用完整标签集 `[Model/Story — persists()==false]`、`[Fixture/model — persists()==false]`、`[Build/check]`、`[Code audit]`、`[Real-host — synthetic-attendance]`、`[Real-host — diagnostic-build synthetic-attendance]`、`[Real-host — human-attended]`（见 `CONTEXT.md:12,39`、`PITFALLS.md:1010`），并明确 `App::attended()` 只是写许可。
**矩阵表头**（`:49-50`）：
```markdown
| Scenario | Req ID(s) | Evidence class | Exact command / observation reference | Observed outcome | Status |
|---|---|---|---|---|---|
```
**覆盖面**：v1.1 全部需求 ID `WAT-01..12`、`AOP-01..12`、`AVL-01..14`、`ORM-01..09`、`DBT-01..05`、`EVL-01..03`、`ACC-01..06`，逐行给证据类别、可核验来源（Phase 6–11 `*-VERIFICATION.md`/`*-SUMMARY.md`/`*-REVIEW*.md` + Phase 12 新记录）、状态；人类未出席行保持 `[pending (manual/human-attended)]`。参考事实：06 passed 12/12、07 43/43、08 16/17、09 13/17、10 16/28、11 12/14（均带 `behavior_unverified` human rows）；`08/09/10/11-UAT` 历史 `status: complete`；`05-.../05-VERIFICATION.md` passed 6/6。**不要**把 `05-ACCEPTANCE-MATRIX.md` 历史 `Partially observed/Pending` 改写为 pass；新矩阵是 v1.1 分层验收，二者引用关系显式说明。

### 3.2 `12-HUMAN-ATTENDED-CHECKLIST.md` — analog `05-REAL-HOST-GATE.md:38-76`

**Checklist 表模式**（`05-REAL-HOST-GATE.md:40-44`）：
```markdown
Status values: `pending (manual/human-attended)` or `blocked/pending`. No real observation was made by Phase 5; nothing below is claimed passed.

| Check | Status | Observation / expected evidence |
|---|---|---|
| A1 layout toggle — ... | pending (manual/human-attended) | Attended native/Web session observing ... |
```
**UAT 跳过/延迟行模式**（`08-UAT.md:20-48`）：
```markdown
### 2. Human-attended visual/UIA acceptance (Phase 12 ACC-02..05)
expected: ...
result: skipped
reason: "Deferred follow-up: Requires human-attended visual/UIA acceptance ..."
```
- 覆盖 ACC-02（HIST-01..05 live ON/OFF + 官方 copy/fork/revert/Undo/snapshot Git vs 非 Git 限制/Toast/失败超时/子会话限制）、ACC-03（themes/RTL/widths/Narrow/reduced-motion/Show more/unavailable/maintenance footer+dialog/status icon/11px tabular age/无截断/遮挡/基线跳动）、ACC-04（键盘纯操作/UIA/unavailable header 不展开/Show more 焦点环与隐藏落点/对话框默认 Cancel/trap/Escape/外部点击/精确 trigger 焦点归还/server-switch/mode-off 关闭未提交对话框）、ACC-05 human 子行（Inbox removed-workspace、显式失败 Toast、快速交错压力、官方 Tabs/Sessions/Projects ON/OFF 回归）并映射 backlog `999.1/999.3/999.5/999.6/999.8/999.11/999.12/999.13`。
- 每条初始/本次保持 `[pending (manual/human-attended)]`；记录若未来真实人类出席必须附带：date、clean binary SHA-256、`attendance: human-attended live`、presets/flags、具体观察 notes 与结果。**禁止**把 synthetic-attendance/Story/code audit 写成 human-attended。

### 3.3 `12-REAL-HOST-ACCEPTANCE.md` — analog `04-02-SUMMARY.md:140-153`

**真实主机证据节模式**（`04-02-SUMMARY.md:140-153`）：
```markdown
- **Class/caveat:** Real native host (... --live) launched with isolated `RUNE_DIRS_ROOT`/XDG dirs and an isolated local sidecar (...); neutral fixture directories ... and neutral session IDs (`ses_f02_*`). Agent-driven synthetic input/setup; not manual human-attended observation. ...
| Sub-check | Observed result | Status |
|---|---|---|
| **a. ...** | ... | **pass** |
```
- 必须绑定最终 clean binary SHA-256（build-skew 显式记录，不暗示旧 binary 结果）；按 `CONTEXT.md:41-45` 覆盖：
  1. 原生 SQLite 完整退出（官方 quit `titlebar close → 退出`，exit code 0，不 force-kill）与重启：persisted `expanded`、orphan cleanup 跨重启、cleanup 保留 entries/removedAt/scrollTop、pre-hydration seeds 不被覆盖；恢复前 seed 备份原 `value` 到 `<temp>`。
  2. 本地 scope + 真实独立非本地 HTTP `opencode serve` 作用域隔离：SQL 两 key（`workspace-registry.v1` 与含 NUL 的 `<scope>\0workspace-registry.v1`；查 `hex(key)` 字节长度）、独立读写不串写；Web `localStorage` reload 仅在 EVL-02 fresh bundle 可用时纳入，否则 blocked/pending。
  3. 零变更矩阵（每次 ≥4s settle 后正常退出，离线只读 SQL 比对 `value` SHA-256 与 `updated_at` 并配对代码写门证据）：0-orphan cleanup、重复 remove、重复可见 Add、未变 rename、Remove Cancel、不可用探针翻转/不可用 header 点击、Waterline Show more/auto-lift（不可达诚实 pending）、mode-off 零 Registry 读写且官方 Tabs/Sessions/Projects 不回归、官方打开/ACT-05 identity invariants（project name/icon/worktree/time_archived/vcs 不变，`time_active` 仅官方打开可动）。
  4. backlog `999.7` real-host Add flow、`999.14`（variant 11 完整脚本矩阵 + variants 0..10 baseline/no-op 回归、post-WR-01 binary 重跑；临时脚本用后删）；OS-native picker 不可 inspect 驱动时保持 `not_observed`/pending。HIST-01..05 若有可脚本化实时通道，在隔离 native `--live` + 隔离 server + `<temp>` 代理下记录 `[Real-host — synthetic-attendance]` 并**追加** dated 章节到 `05-HIST-REGRESSION.md`（不改历史 `None was observed in Phase 5`；官方 copy/revert diff 保持空）。
- 不可达项按 `05-REAL-HOST-GATE.md` 习惯诚实标 pending/not_observed，不伪造。

### 3.4 `12-EVL-BOOTEDDIRTY.md` — analog `05-ACCEPTANCE-MATRIX.md` + `05-EVIDENCE-ARCHIVE.md:38-53` + `PITFALLS.md` P-21

必须包含（`CONTEXT.md:24-25`、`RESEARCH.md:191-195`）：
- dated 标题/frontmatter；双 `Phase` 对照表：
  - storage 自有 `Phase`（`storage.rs:47-62`）：`Booted`/`Joining`/`Early`/`Ready`；`Early` 窗口 `boot_packet()==None`（`:619-623`）且 `is_ready()==false`（`:356-358`）时 feature `Booted` 暂停持有 pre-`Early` 快照（对应 `lib.rs:103-105,188-232`）；
  - native `Booted`/`BootedDirty` 路径 vs wasm/Web `boot_packet()` 恒 `None` → `Waiting → Ready` 直进（`lib.rs:93-102,116,188`；`storage.rs:623`）；
- 固定行为声明（pre-Ready 变更保持 `BootedDirty`、不被 pre-edit 存储覆盖、Ready 时最多一次写）；DC-27 写跳过结果（相等语义比较、stored `None`/不等才写、`sync_scroll()` 保持、绝不分字段合并）；残余边界（并发 `Early → Ready` 整文档覆盖）；
- 证据：优先 `[Real-host — diagnostic-build synthetic-attendance]`（P-21 3s hook 步骤、warm `boot`、Case 1 早编辑保留且只写一次、Case 2 早编辑回退验证写跳过；用诊断写调用计数而非只看 SQL `updated_at`）；若无法执行则 `[Code audit]` + real-host timing `pending`。**绝不**用 Story 作 `BootedDirty` 证据；**绝不**单靠 `updated_at` 证零调用；hook 清理证明 + clean rebuild 新 SHA + 分开标签。

### 3.5 `12-EVL-WEB-PHASE4.md` — analog `05-EVIDENCE-ARCHIVE.md:38-53`

- 从 `packages/desktop` cwd 预检并原样记录：`pwsh`/等价 web check（wasm32 `cargo check` + `bun scripts/web-clock.ts`）、`wasm-bindgen --version` 必须匹配 `Cargo.lock` `0.2.129`、wasm32 target 可用。**绝不** `cargo install`/`rustup` 安装/升级，**绝不**用 2026-12-27 旧 `target/web` bundle，**绝不**用 `web.ps1 -Check`/native Story 冒充浏览器观测。当前 macOS 已确认 `pwsh not found`、`wasm-bindgen not found`、`target/web` 不存在（执行时复检并原样记录）。
- 若工具链实际可用：fresh bundle 记录命令、文件清单、`app_bg.wasm` 新 mtime + SHA-256；隔离端口 serve；隔离前台可见浏览器 profile（WebGPU 初始化、不节流 rAF）；中性 POSIX 路径与 neutral session IDs；按 `PITFALLS.md` P-23 矩阵观测（过滤/排序/≤50 cap、非交互空行、status/glyph/token/muted/read-clear/单主、4-bucket relative time、零输入 live create/delete/archive/rename 不复活、reconnect、local vs NUL non-local key 形态与 ≥4s settle + `visibilitychange`/`pagehide` reload 字节一致、`ServerKey` wasm 相等审计）。
- 记录 `[Build/check]` 与 `[Real-host — synthetic-attendance]`（浏览器 agent 驱动即便 headless/CDP 也是 synthetic）分开；blocker 写精确原因并把浏览器观测行标 `blocked`/`pending`；人类浏览器验收 `[pending (manual/human-attended)]`；总体 Web gate 有 `HostPlatform` 限制或人类项未过即 `partial`/boundary，不报无保留 pass。

### 3.6 `12-EVL-HOSTPLATFORM.md` — analog `05-ACCEPTANCE-MATRIX.md:25-63` + `04-02-SUMMARY.md:140-153`

- dated；列明两类限制与 workaround：wasm32/Web `HostPlatform::current()` 恒 `Linux`（`path.rs:31-39`）→ Windows-hosted server 的 `D:\`/UNC 路径被 `registrable` 拒收（`path.rs:64-97`）；native 跨 OS 远端 scope 使用客户端编译 OS 风味（`registry.rs:31-38`）；`HostPlatform` 枚举/来源源码不动；文档记录未来若接服务器平台来源必须“首次 decode 前解析、按 scope 存储、切换前全量重解码”（本阶段不实施）。
- `platform_mismatch_entries` 语义（见 §2 `model.rs`）与非持久化声明；四个整文档写点的写门说明（见 §2 `lib.rs`/`actions.rs`/`scroll.rs`/`maintenance.rs`）；不新增 UI/Toast/i18n/`notReady` 提示；mismatch scope 编辑仅内存生效限制与规避建议（匹配服务器 OS 的原生客户端；Web 仅 POSIX-hosted server；跨 OS 远端 scope 避免在错配客户端持久化修改）。
- 验证 = `[Code audit]` + 隔离真机 `[Real-host — synthetic-attendance]` 非截断探测（native POSIX scratch SQLite seed 合法 POSIX entry 如 `/work/alpha` + 合法 Win32 entry 如 `D:/work/win-seed` + 各自 `expanded`、导出原 `value` 备份；执行滚动/折叠/维护/重命名/添加等尝试；≥4s settle 后正常退出 exit 0；离线只读 SQL 验证 `value` SHA-256 与 `updated_at` 不变、foreign 记录仍在）；Web localStorage 非截断仅在 EVL-02 fresh bundle 可用时观测，否则 `blocked`；`Path boundaries` Story 不改。声明 Web Windows-path 与跨 OS gate 为 `boundary-protected`/`blocked`/pending，绝不标功能 pass。

### 3.7 `12-RECONCILIATION.md` — analog `05-EVIDENCE-ARCHIVE.md:92-99` + disposition formats

- 记录改前备份路径（`<temp>/planning-backup/`）与 pre-edit SHA-256 清单；修改清单与顺序；完成后的 post-edit 核对/§1.3 checker 输出（`OK <file>: rows=..., open=...`）；`git diff --cached --name-only` 空、只读卫生命令结果摘录；隐私/清理声明。
- **dated `03-IN-01` erratum 内容**（`CONTEXT.md:51`、`RESEARCH.md:228`）：
  - 正确命令：`git diff --name-only bbb22becbb..HEAD -- packages/desktop`（归档 `03-01-SUMMARY.md:246` 原命令缺 `-- packages/desktop`）；
  - 归档路径：`.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md`；
  - 说明归档 SUMMARY 历史正文不改写、行号引用漂移以当前核对为准；
  - 跨引用 `04-02` closure / EVL-02 / EVL-03 结果与 `04-REVIEW-DISPOSITION`/`03-REVIEW-DISPOSITION`/`04-UAT` 对账结果。
- 若 planner 不新建本文件而并入 `12-ACCEPTANCE-MATRIX.md`，则 `03-REVIEW-DISPOSITION.md` 的 `IN-01` Source 必须指向真实路径 + 具体章节名（A5）。

### 3.8 `04-REVIEW-DISPOSITION.md` 修改 — YAML + 表 + 计数必须一处不改三处同步

**当前关键摘录**：
- frontmatter YAML `IN-01`（`:30-33`）：
```yaml
  - id: IN-01
    severity: info
    disposition: open
    title: "`project::is_visible_row` 未被使用且过滤条件在 `group_for_directories` 重复实现；`sessions.rs` 存在无意义绑定"
```
- 计数（`:46-50`）：`open: 1`、`fixed: 8`、`skipped: 1`、`deferred: 0`、`total: 10`
- 表行（`:56-64`）：
```markdown
| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| IN-01 | info | open | 06-01 removed the `attempt` binding ... cleanup is deferred to Phase 11/12 after feature landing |
```
- 允许 token（`:69`）：`open` / `fixed` / `skipped` / `deferred`；`WR-01` 保持 `skipped`（其 Source `:58` 保留 `261229-w80`）；避免 Source 单元格裸 `|`（用 `\|` 或改写）。

**目标**（`CONTEXT.md:50`、`RESEARCH.md:227`）：先复核当前代码（`with_scroll_top`/`version()`/`project::is_visible_row` 零调用、JSON `"version"` 仍在 `model.rs:167`、零 `#[allow(dead_code)]`、clippy clean；Phase 11 已清理）→ 仅把 `IN-01` 三处置 `fixed`；Source 说明 Phase 6 `attempt` 部分与 Phase 11 helper/version 清理并引用当前行/命令证据；计数改为 `open:0 fixed:9 skipped:1 deferred:0 total:10`；其它历史行正文/Source 不改写。运行 §1.3 checker 验证 `OK`。

### 3.9 `03-REVIEW-DISPOSITION.md` 修改 — 表-only 布局 + frontmatter 计数

**当前**（`03-REVIEW-DISPOSITION.md:1-27`）：
```markdown
---
phase: "03"
review: 03-REVIEW.md
status: clean
findings:
  critical: 0
  warning: 4
  info: 3
  total: 7
open: 1
fixed: 6
skipped: 0
deferred: 0
updated: 2026-12-31
---
...
| ID | Severity | Title | Disposition | Source / Reason |
|----|----------|-------|-------------|-----------------|
| IN-01 | info | SUMMARY evidence command/line references drift | open | Docs-only info outside fix scope |
```
**目标**（`CONTEXT.md:51`、`RESEARCH.md:228`）：仅改 YAML/frontmatter 计数、`IN-01` 表行（不引入 YAML findings 列表，保持表-only 布局）为 `fixed`，Source 指向 `12-RECONCILIATION.md`（或实际文档）dated erratum；计数 `open:0 fixed:7 skipped:0 deferred:0 total:7`（`updated` 日期按实际修改日更新，保留 `status: clean` 历史字段或按实际一致更新，不改历史 WR-*/IN-02/IN-03 正文）。四份/相关 disposition 与 `04-UAT` 计数用 §1.3 Node 检查器输出 `OK`。**不要**在 `03-REVIEW-DISPOSITION.md` 内自行新增 erratum 正文（`CONTEXT.md:51,68` 要求放当前对账文档）。

### 3.10 `04-UAT.md` 修改 — 保留历史，追加 dated reconciliation，合法状态

**当前关键摘录**：
- frontmatter（`:1-11`）：`status: diagnosed`、`updated: 2026-12-28T14:32:42.000Z`
- Test 4（`:32-36`）：`result: issue` + `reported: "... (b) ... (a) ..."` + `severity: minor`
- Gap `G-04-4`（`:59-81`）：`status: failed`、`reason: "Real native host ..."`、`test: 4`、`debug_session: ".planning/debug/session-row-focus-fallback-target.md"`
- 底部陈旧指针（`:111`）：`only G-04-4 remains as an unresolved code gap ...`
**目标**（`CONTEXT.md:52`、`RESEARCH.md:229`、`PITFALLS.md:1034`）：
- 保留原 `reported` 历史文本与 Tests 1–6 原始结果正文；不改写历史 `failed` 原因文字；追加 dated reconciliation 章节（如 `## Reconciliation (2027-01-02)`）。
- frontmatter `status` 收敛到合法值：GSD UAT 合法值 `testing | partial | complete | diagnosed` → 选 `partial`（不可 all-pass，Test 6/Web/BootedDirty 仍 boundary/blocked），更新 `updated`。
- `G-04-4` 改为 `status: resolved` + `resolved_by: 04-02-PLAN.md` + `resolved_at: <date>`（GSD UAT predicate 需 `04-02-PLAN.md` 存在且 `gap_ids: [G-04-4]`、`04-02-SUMMARY.md` 存在且匹配）；保留原 `reason` 原文，新增 closure 证据引用 `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F（明确 synthetic-attendance caveat）。
- Test 6/Web 行对齐 EVL-02/EVL-03 实际 `blocked`/boundary/`pending` 结果，绝不改 `pass`；`reconciliation` 章节明确 supersede `:111` 陈旧指针（或给历史行加 dated 注记，不改历史观察文本）。

### 3.11 `05-REAL-HOST-GATE.md` 修改 — gate 指针/A-1 superseded/状态维持 partial

**当前关键行**：
- `:21`: `Source: \`.planning/phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md\` ...`（归档链接失效，应改 `.planning/milestones/v1.0-phases/...`）
- `:40`: `Status values: ... No real observation was made by Phase 5; nothing below is claimed passed.`（历史真话，不改）
- `:59`: `| A-1 Open tabs strip — live activation/focus observation | pending (manual/human-attended) | ... |`
- `:60`: `| \`BootedDirty\` early-edit-before-Ready timing | blocked/pending | ... |`
- `:78-82` 总 gate `human_needed` / `partial`。
**目标**（`CONTEXT.md:53`、`RESEARCH.md:230`、`PITFALLS.md:1016-1017,1035`）：
- 仅修活动 gate/reconciliation/HIST/debug 文档中 `.planning/phases/0[1-5]-...` 链接为 `.planning/milestones/v1.0-phases/...`（至少 `:21`）；不编辑历史 `04-REVIEW.md`/`03-01-SUMMARY.md` 正文、不编辑 `04-VERIFICATION.md` `covered_files`/`covered_digest`。
- `:59` A-1 行改为 `superseded — removed by quick task 261229-w80`（**绝不**标 pass/pending）。
- 人类未出席行仍 `pending (manual/human-attended)`；已交付 v1.1 项只指向真实存在的 v1.1 记录；总 gate 保持 `partial` / `human_needed`；历史行保留或仅加 dated 注记。

### 3.12 `05-HIST-REGRESSION.md` 修改 — 只追加 dated 章节（若有实测）

- 历史 `:20`（`None was observed in Phase 5`）与 Phase 5 claims 不改写；`:28-47` code-audit 表与 `:73-83` pending 表不重写历史。
- 若执行了可脚本化实时通道：追加 dated `## v1.1 Live Observations`（`CONTEXT.md:45`）章节，记录隔离 native `--live` + 隔离 server + `<temp>` 代理下的 `[Real-host — synthetic-attendance]` 观测，官方 copy/revert 路径 diff 必须保持空；未实际观测行保持 pending；人类 ON/OFF 行仍 `[pending (manual/human-attended)]`。若无实测则仅保持 pending（不追加伪造章节）。

### 3.13 `.planning/debug/session-list-event-flush-idle.md` 修改 — 只更新指针/状态说明

**当前**：
- frontmatter（`:1-10`）：`status: diagnosed`，`audit_acknowledged.status: diagnosed`
- `Current Focus` `next_action`（`:17`）：`Diagnosis-only session complete — return ... No source edits made.`
- `## Resolution`（`:114-119`）：`verification: N/A — diagnosis-only session ...`
- follow-up（`:169-184`）已证 G-04-3 为遮挡伪影、已从 `04-UAT` Gaps 移除且 Test 3 改 `pass`。
**目标**（`CONTEXT.md:53`、`RESEARCH.md:232`、`PITFALLS.md:1028`）：
- 顶部 `next_action` 与 `## Resolution` 的 `verification` 改为指向 follow-up G-04-3 遮挡伪影结论/`04-UAT` Test 3 pass 已移出 Gaps（含行号引用 `:169-184` / `04-UAT.md:90-93` 注释）；不改历史 trace 正文。
- GSD DEBUG 模板枚举为 `gathering | investigating | fixing | verifying | awaiting_human_verify | resolved`，而 diagnose workflow 用 `diagnosed`；按 CONTEXT 安全做法：**保留原 `status: diagnosed`**，加 `resolution_status: disproven_artifact` 与 dated 说明行（仅确证合法枚举后才改 status）。

### 3.14 `.planning/debug/session-row-focus-fallback-target.md` 修改 — 追加 dated closure 指针

- 当前 frontmatter `:1-11`（`gap_id: G-04-4`、`status: root_cause_found`、`mode: find_root_cause_only`、`date: 2026-12-28`）；历史诊断正文不改。
- 追加 dated closure 指针指向 G-04-4 闭环（`04-02-PLAN.md`/`04-02-SUMMARY.md` Cases A–F、`04-VERIFICATION.md`）与 Phase 12 对账；不改历史正文/frontmatter 历史字段。

---

## 4. Shared Patterns (cross-cutting)

### 4.1 Memory-only `ScopeState` bookkeeping（`raw_protected` 先例）
**Source:** `state.rs:58-59` + `lib.rs:86,147-150,195-198`
**Apply to:** `state.rs`、`model.rs`、`lib.rs`、全部读取 scope 状态的写点
- 重建点只在 `install` 与 `hydrate_scope` 的 raw decode 分支，且必须使用同一 `raw: Value` 与同一 `platform = host.host_platform()`。
- 字段绝不进入 `WorkspaceRegistry`（`model.rs:81-87`）、`PartialEq`、`to_json`（`model.rs:165-172`）、日志/错误字符串/Toast/i18n。

### 4.2 Single-write discipline & no-op early return
**Source:** `actions.rs:184-216`、`actions.rs:218-262`、`scroll.rs:378-434`、`maintenance.rs:67-116`、`lib.rs:118-139`
**Apply to:** 四个整文档写点
- 候选 clone → `!changed` 早退；`Phase::Ready` + `persists()` 门；单次 `registry_mut()`；写入在借用释放后调用 `host.storage_write_json` 一次；不新增第二读取（`phase_tag == 2` 例外明确只读一次做语义比较）。
- `platform_mismatch_entries > 0` 时：内存态照常更新（`commit_ok`/`doc_changed`/`removed` 语义保留），**绝不调用** `storage_write_json`；不新增 UI/Toast/i18n/`notReady` 提示；`remove` Locked ADR 与维护 orphan 定义不变。
- **不要**用 SQL `updated_at` 单独证明零写调用（`storage.rs:482` 注释与 `PITFALLS.md:1002`）；写门代码审计 + 非截断探测 value SHA/updated_at 配对。

### 4.3 Pure helper & no new module
**Source:** `model.rs:58-70,391-418`、`path.rs:64-97`
**Apply to:** `model.rs`（新 `platform_mismatch_entries`/`platform_mismatch`）；`path.rs` 不改
- 纯函数、无 I/O、无 `std::time`/env var；复用 `WorkspaceEntry::from_json`/`registrable`；不新建模块文件（folder-shape 单字模块）。

### 4.4 Evidence labels & attendance boundary
**Source:** `05-ACCEPTANCE-MATRIX.md:25-32`、`PITFALLS.md:1008-1010,1023-1035`
**Apply to:** 所有 Phase 12 新记录与追加章节
- 严格标签：`[Model/Story — persists()==false]`、`[Fixture/model — persists()==false]`、`[Build/check]`、`[Code audit]`、`[Real-host — synthetic-attendance]`、`[Real-host — diagnostic-build synthetic-attendance]`、`[Real-host — human-attended]`；零跨级升级。
- `App::attended()` 只是写许可；`persists()==false` 的 Story/fixture 不能证明 `Booted`/`BootedDirty` 或 prompt 焦点；`web.ps1 -Check`/native 结果不能代替浏览器观测。
- 人类未出席项一律 `[pending (manual/human-attended)]`；总 gate 维持 `partial` / `human_needed`；无人类出席时不存在 `[Real-host — human-attended]` 记录。

### 4.5 Single-owner bookkeeping reconciliation & backup
**Source:** `PITFALLS.md:1031-1036`、`05-EVIDENCE-ARCHIVE.md:92-99`
**Apply to:** 所有第 1.3 节修改文件
- 修改前：`<temp>/planning-backup/` 备份全部待改 `.planning` 文件 + pre-edit SHA-256 清单；单 owner 串行（不与其它写 `.md` 任务并行）；不用 `git checkout`/`git reset`。
- 修改只用定点 `edit`，保留历史正文/SHA/时间戳/观察；只用合法 disposition token `open/fixed/skipped/deferred`；表格 Source 内避免裸 `|`。
- 改后：§1.3 Node 一致性检查器（`PITFALLS.md:1510-1575`）对两份 disposition 输出 `OK`；最终只读卫生（§5）。

---

## 5. Verification Helpers (describe only — do NOT modify)

| Helper / Command | Location / Scope | Use in Phase 12 |
|---|---|---|
| Disposition YAML ↔ table ↔ frontmatter checker | `.planning/research/PITFALLS.md:1510-1575`（inline Node 脚本，`node - <file1> <file2>`） | ACC-06 验证 `04`/`03` disposition 一致性，必须 `OK <file>: rows=..., open=...` |
| Manual untracked `.rs` check | `.planning/research/PITFALLS.md:1398-1468`（inline Node，read-only，零写文件） | ACC-01：`<=800` raw lines、无 `#[test]`/`#[cfg(test)]`/test 路径、无 `use crate::*`、`#![forbid(unsafe_code)]`、folder-shape |
| Build/check & scope/hygiene commands | `.planning/research/PITFALLS.md:1350-1398`（clippy/build/guardrails/web check expected）、`:1473-1506`（§1.2 baseline/diff/forbidden surface/test attribute/wasm clock/HIST isolation/`V11_TEMP_DIAGNOSTIC_HOOK` grep） | ACC-01 最终 clean 只读核验；从 `packages/desktop` 跑 cargo/scripts |
| 14 cheap guardrails | `packages/desktop/scripts/guardrails.sh` → `scripts/guardrails/run.mjs`（tracked）；Windows `scripts/guardrails.ps1` | `bash scripts/guardrails.sh`（macOS 无 `pwsh` 时记录 `pwsh` 缺失，不声称 PowerShell 运行）；要求 `14/14 passed` |
| Web check equivalent | `packages/desktop/scripts/web.ps1`（`-Check`：wasm32 `cargo check -p opencode-web --lib --target wasm32-unknown-unknown` + `bun scripts/web-clock.ts`）、`scripts/web-clock.ts`（tracked） | EVL-02/ACC-01 记录 `[Build/check]`；当前 macOS 用等价 `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts`（必须输出 `no std::time::Instant or SystemTime::now`）；不得替浏览器观测 |
| Feature clippy | `packages/desktop` cwd：`cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | ACC-01/代码冻结：exit 0 零诊断 |
| Build + binary SHA | `packages/desktop` cwd：`cargo build -p opencode-desktop --offline`；`shasum -a 256 target/debug/opencode-desktop` | 最终 clean binary SHA-256 绑定真机证据；旧观测标 build-skew |
| Story / real-host harness | 既有 `--fixture`/`--playground`/`--tree`/`--live --inspect-socket`；临时脚本/代理/SQL dump 只放 `<temp>` 并在结束删除 | 禁止提交脚本/测试；模型/Story 仅 `persists()==false` 证据；真实主机交互标 synthetic-attendance |
| Isolation facts | `apps/desktop/src/workspace/lifecycle/storage.rs`（tracked）`:443-449`（pending JSON 覆盖优先）、`:482-484`（set_json）；`crates/opencode-kit/src/servers/key.rs`（tracked）`ServerKey`/`ServerScope`/`SCOPE_SEPARATOR` | EVL-01/EVL-02/EVL-03 证据记录引用；不改这些文件 |

---

## 6. No Analog Found / External-Only Protocols

| Item | Role | Data Flow | Reason |
|---|---|---|---|
| Fresh Web bundle build + served browser matrix (`EVL-02`) | evaluation observation | browser real-host | 当前工具链缺失（`pwsh`、`wasm-bindgen 0.2.129`、`target/web` 均无）；仓库无 fresh bundle/automation；只按 `PITFALLS.md` P-23 预检/记录 blocker，fresh 可用时才用 `<temp>` 驱动 |
| `V11_TEMP_DIAGNOSTIC_HOOK` 3s `storage_ready` 诊断构建 | temporary diagnostic hook | real-host timing | 仓库无既有 hook；严格按 `PITFALLS.md` P-21（`:884-895`）与 `CONTEXT.md:115` 执行、用后删除并 grep exit 1 + clean rebuild 新 SHA |
| Temp real-host harness/scripts/proxies | verification helper | external | 仓库禁止 automated tests/committed scripts；仅按 `05-EVIDENCE-ARCHIVE.md`/`PITFALLS.md` 放 `<temp>` 并用后清理 |
| `12-RECONCILIATION.md`（若单独建） | reconciliation record | documentation | 无同名先例；综合 `05-EVIDENCE-ARCHIVE.md:92-99` 与 disposition/checker 规则组织（planner 裁量并入其它文档时按 A5 保证链接真实） |

---

## 7. Metadata

**Analogs verified tracked:** all named analog files pass `git ls-files -- <path>`（2027-01-02 工作树）；`maintenance.rs` 为目标文件（untracked 工作树、非 ignore、非镜像）；未命名任何 `.gsd/capabilities` 镜像路径。
**Analog search scope:** `packages/desktop/features/workspace-registry/src/`、`packages/desktop/apps/desktop/src/workspace/`、`packages/desktop/apps/desktop/src/workspace/lifecycle/`、`packages/desktop/scripts/`、`.planning/phases/06-11/`、`.planning/milestones/v1.0-phases/{03,04,05}/`、`.planning/debug/`、`.planning/research/PITFALLS.md`。
**Files read for extraction:** 30+（see citations above）；未修改任何生产源码或规划文件，仅写本 `12-PATTERNS.md`。
**Pattern extraction date:** 2027-01-02
