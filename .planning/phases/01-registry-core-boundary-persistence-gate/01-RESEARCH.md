# Phase 01: Registry 核心边界与真实持久化关口 - Research

**Researched:** 2026-12-24
**Domain:** Rust/Rune desktop `opencode-feature-workspace-registry` model semantics + native SQLite / Web localStorage persistence verification + stage documentation evidence grading
**Confidence:** HIGH (code & docs read this session; environment probed) / MEDIUM for attended live-host steps (human-verified)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### No-op 与移除语义
- **D-01:** 只有对存在的可见记录（`removedAt` 为空）执行首次有效移除时，才设置 `removedAt`、清理该记录自己的 `expanded` key、返回 changed 并写入存储。已移除记录的再次移除、不可登记路径（空/纯空白/相对路径）、无匹配记录的移除（即使存在孤立 `expanded` key）全部为完全 no-op：不修改时间戳或任何 key、不返回 changed、不写存储。
- **D-02:** 普通 `remove` 永不清理孤立 `expanded` key；本阶段不新增孤立 key 的清理或维护 API，也不增加对应 UI。该语义写入独立阶段决策记录，孤立 key 清理仅作为未来可能另行设计的维护修复（见 Deferred Ideas）。
- **D-03:** 实现范围限定为最小修改 `WorkspaceRegistry::remove`（`packages/desktop/features/workspace-registry/src/model.rs`）的判定与清理逻辑：只在有效移除分支删除该目录的 `expanded` key；不可登记、无匹配或已移除分支直接 no-op，不触碰 `expanded`。不重构模块、不新增公开 API，保留 `lib.rs::mutate` 的“仅 changed 且 persists 时写入”路径。

#### 验证方式
- **D-04:** 扩展 `Workspaces/Registry` Story（`packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`）的场景或触发器，使重复移除、不可登记路径、无匹配目录且存在孤立 `expanded` key 时待持久化 JSON 完全不变可观察，并覆盖首次有效移除时写入 `removedAt`、删除对应 `expanded` key 与触发 changed。Story 证据明确标注为模型/fixture 证据，不升级为真实宿主持久化证明；`packages/desktop` 不添加自动化测试。
- **D-05:** no-op 语义由独立阶段决策记录承载，原行为基线 `workspace-registry-v2.md` 保持不修改；同时按设计评审校正 `01-registry-core.md`、`02-workspaces-navigation.md` 与任务索引 `README.md` 的状态、证据等级和真实持久化关口表述，保留既有 build、clippy、Web 检查与 Story 记录且不升级其证据等级。

### the agent's Discretion
- `Workspaces/Registry` Story 的场景名称、触发器键位与展示文案；独立决策记录的具体文件路径与措辞；阶段文档修订的排版细节。执行时只要不改变上述语义和证据等级即可。

### Deferred Ideas (OUT OF SCOPE)
- 孤立 `expanded` key 的独立清理/维护入口：若未来确需清理，另行设计维护修复能力并评估，不混入普通 `remove`（本阶段不实现）。
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| REG-01 | Registry 数据模型与纯变更逻辑保留在独立 `opencode-feature-workspace-registry` 边界内，经薄 host adapter、`ServerScope` 与 `StoragePort` 接入；不修改官方项目状态机 | Boundary already exists and is verified: pure model in `features/workspace-registry/src/{model,path}.rs`, thin adapter in `apps/desktop/src/workspace/registry.rs` implementing `WorkspaceRegistryHost`, `storage_key` keyed by `ServerScope`, storage via `opencode_platform::storage`. This phase only edits `model.rs::remove`; no re-architecture. Verify with `bun scripts/guardrails/arch-check.mjs` + `cargo build`/`clippy`. |
| REG-02 | 首次有效移除才写 `removedAt`、清自身 `expanded` key、报告 changed 并写入；重复移除 / 不可登记路径 / 无匹配记录（含孤立 key）完全 no-op | Exact bug at `model.rs:162-173` (`self.expanded.remove(&key).is_some() || changed`). Fix with early-return branches; `lib.rs:133-156` `mutate` already gates write on `changed && persists`. Story extension makes in-memory JSON observability explicit. |
| REG-03 | 阶段 1、2 文档与任务索引状态准确区分证据等级；no-op 语义写入独立阶段决策记录 | Three docs to correct (`01-registry-core.md`, `02-workspaces-navigation.md`, `workspace-registry-v2/README.md`) + one new decision record; baseline `workspace-registry-v2.md` untouched. Evidence matrix from design review supplies the grading rows. |
| REG-04 | 真实 native 桌面宿主经阶段 2 入口完成登记/重复登记/重命名/移除恢复/拖拽排序/滚动，完全退出重启后保持且无重复 | Native storage is `opencode.sqlite` in app data folder; `state(name,key,value,updated_at)` row with `name='opencode.global.dat'`, `key='workspace-registry.v1'` (local scope). Use `RUNE_DIRS_ROOT` scratch root to isolate & inspect; write-behind flushes on quit. Human-verify checkpoint. |
| REG-05 | 真实 Web 宿主同组操作后重载/重开从 localStorage 恢复 | Web state is `localStorage` key `opencode.global.dat:workspace-registry.v1` (local scope); 2 s write-behind + `pagehide`/`visibilitychange` flush. Human-verify checkpoint. |
| REG-06 | 两个真实 server scope 各自读写自己的 Registry 文档，切换互不共享并各自恢复 | `ServerScope` key `"local"` vs remote `ServerKey` string; `storage_key` produces `<scope>\0workspace-registry.v1` (`SCOPE_SEPARATOR = '\u{0}'`). Switching active server replaces in-memory `WorkspaceRegistryState` and `load` reads that scope's key. Two real scopes need a second non-local server. Human-verify checkpoint. |
| REG-07 | 真实宿主无变化操作（重复登记可见目录、空/未变化重命名、未改变顺序的拖拽、未改变值的滚动提交）不产生真实存储写入 | Model returns `changed=false`; `lib.rs::mutate` returns before `write_json` (`lib.rs:148-154`). In real host verify `state.updated_at` (SQLite) / localStorage value unchanged after no-op with write-behind settled. Human-verify checkpoint. |
</phase_requirements>

## Summary

Phase 01 is a **gate-closing phase**, not a UI phase. It has two parallel workstreams:

1. **Model + Story + documentation (implementable by the executor).** Fix the one real semantic bug in the pure model (`WorkspaceRegistry::remove` at `model.rs:162-173` currently deletes an orphan `expanded` key and returns `changed=true` even when the directory is unregistrable, unmatched, or already removed). Extend the existing `Workspaces/Registry` Story so the no-op vs. first-valid-removal outcomes are observable as in-memory `to_json()` + last-result behavior. Write a standalone stage decision record for the no-op / orphan-`expanded`-key rule. Correct the status labels and evidence grades in the three stage docs (`01-registry-core.md`, `02-workspaces-navigation.md`, task index `README.md`) while keeping the baseline `workspace-registry-v2.md` untouched and preserving existing build/clippy/Web/Story records at their original evidence level.

2. **Real-host persistence baseline (human-verified / attended-host evidence).** Using the already-wired stage 2 sidebar entry points, record four baselines: native desktop full quit+restart (SQLite), Web reload/reopen (localStorage), two real server scopes isolation, and no-op operations producing no real storage write. None of these can be proven by the Story (fixture hosts have `persists() == false` and storage is not even opened under `--fixture`); they must be observed on an attended host and recorded separately.

**Primary recommendation:** Make the smallest possible early-return change in `model.rs::remove`; add one Story variant + triggers + a `thread_local!` last-result indicator; write the decision record; correct the three docs with an explicit evidence matrix; and gate REG-04..REG-07 behind `checkpoint:human-verify` tasks whose evidence is the observed SQLite `state` row / localStorage value and documented observations.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Registry pure model & no-op semantics (`register`/`remove`/`rename`/`apply_order`/`set_expanded`/`set_scroll_top`) | Feature crate `opencode-feature-workspace-registry` (`model.rs`, `path.rs`) | — | Feature owns all pure state transitions and `changed` flags; no host/storage calls inside. |
| Change-gated persistence decision (`changed && persists` → write) | Feature crate adapter entry (`lib.rs::mutate`) | — | Single gate decides whether host storage is written; model never writes. |
| Host adapter wiring / active scope / platform / clock | Desktop shell (`apps/desktop/src/workspace/registry.rs`, `WorkspaceRegistryHost` on `App`) | — | Thin adapter only; reads `active_server_scope`, `host_platform`, `now_ms`, `persists` from `App`. |
| Persisted storage (native SQLite / Web localStorage) | `opencode-platform` `StoragePort` → `opencode-storage` (`native` SQLite / `web` localStorage) | — | Host shell configures `StoragePort` once; feature crate only calls `read_json`/`write_json`. |
| Server scope identity & storage key | `opencode-kit` (`ServerScope`, `ServerKey`, `SCOPE_SEPARATOR`) + `lib.rs::storage_key` | — | Scope is derived from active server; local canonical maps to `"local"`. |
| Stage 2 sidebar entry points (Add local folder, remote picker, rename, remove, restore, drag reorder, scroll) | Desktop shell UI (`shell/view/sidebar/workspaces/*`) | Feature adapters | Already wired; used as the only real-host entry for baseline evidence. |
| Model/Story observability | `Workspaces/Registry` Story (`apps/desktop/src/stories/shell/workspace_registry.rs`) | Story framework (`stories/mod.rs`) | Fixture host `persists()==false`; model/encoding evidence only. |
| Decision record & stage docs | `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/` | `docs/designs/workspace-registry-v2-stage1-review.md` | Rule 7: baseline unchanged; clarifications go to stage decision record + stage docs. |

## Standard Stack

No new external packages are installed in this phase. Existing stack verified in the working environment:

### Core
| Library / Tool | Version (verified this session) | Purpose | Why Standard |
|---------|---------|---------|--------------|
| Rust / Cargo | `cargo 1.93.1`, `rustc 1.93.1` | Build `opencode-feature-workspace-registry`, clippy, run desktop binary | Workspace toolchain; feature crate uses `edition = "2024"`. |
| `opencode-feature-workspace-registry` | path crate `0.0.1` | Pure model + adapter boundary | The boundary this phase preserves (REG-01). |
| `serde_json` | workspace dep | JSON encode/decode of `workspace-registry.v1` | Already used by `model.rs` / `lib.rs` / Story. |
| `opencode-kernel`, `opencode-kit`, `opencode-platform` | path deps | `AppEnv`, `ServerScope`/`SCOPE_SEPARATOR`, `StoragePort` | Layer dependencies per `features/workspace-registry/Cargo.toml`. |
| clippy | `clippy 0.1.93` | `-D warnings` gate | Recorded stage 1 check. |
| PowerShell / Bun / Node | `pwsh 7.7.1`, `bun 1.4.4`, `node v24.21.0` | Run `scripts/web.ps1 -Check`, guardrails, Story scripts | Repo script prerequisites. |
| sqlite3 CLI | `3.44.3` | Inspect `opencode.sqlite` `state` row after native run | Available for evidence capture; not a build dependency. |

### Supporting
| Tool / File | Purpose | When to Use |
|-------------|---------|-------------|
| `packages/desktop/apps/desktop/assets/fixture.json` | Fixture world for Story runs | `cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry"` |
| Story framework (`--playground`, `--variant`, `--tree`, `--snap`, `--script`) | Observe Story state headlessly | Model/fixture evidence capture (not persistence proof). |
| `RUNE_DIRS_ROOT=<scratch>` | Move all app folders (data/cache/logs) under a scratch root | Isolated native live verification and deterministic `opencode.sqlite` location. |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Minimal `remove` early-return branches | Refactor model into explicit state machine / new helper | Rejected: D-03 forbids refactor/new public API; extra churn for personal fork. |
| No orphan-key cleanup API | Add a maintenance function/UI | Rejected/deferred: D-02; keep normal `remove` strictly no-op. |
| Extend existing Story | Add automated tests in `packages/desktop` | Forbidden by `packages/desktop/AGENTS.md` ("no automated tests of any kind"); Story is the sanctioned observable surface. |
| Human live verification | Scripted live UI automation | No live UI harness exists in the workspace; `--script`/playground is fixture-only and `--fixture` disables storage (`storage.rs:312`). |

**Installation:**
```bash
# No package installation. Run from packages/desktop (never --manifest-path from repo root).
```

**Version verification:** `cargo --version`, `rustc --version`, `cargo-clippy --version`, `pwsh --version`, `bun --version`, `node --version`, `sqlite3 --version` all executed in this session (see Environment Availability).

## Package Legitimacy Audit

No external packages are added, upgraded, or installed in this phase. The feature crate's dependencies (`opencode-kernel`, `opencode-kit`, `opencode-platform`, `serde_json`) already exist in the workspace (`features/workspace-registry/Cargo.toml`). **Audit not applicable.**

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
Stage 2 sidebar entry points (apps/desktop/src/shell/view/sidebar/workspaces/*)
  ├─ Add local folder / remote picker ──► register(host, dir)
  ├─ Rename dialog ──────────────────────► rename(host, dir, title)
  ├─ Remove dialog ──────────────────────► remove(host, dir)
  ├─ Drag reorder ───────────────────────► reorder(host, order)
  └─ Scroll poll ────────────────────────► set_scroll_top(host, value)
                     │
                     ▼
  feature crate adapter  (features/workspace-registry/src/lib.rs)
    mutate(host, change):
      1. load(host): if state.get(scope) absent → read_json(NAMESPACE, storage_key(scope))
      2. clone current scope registry
      3. (result, changed) = change(&mut registry, platform, now)
      4. if !changed            ──► return result (NO write, NO state replacement)   ◄── no-op branch
      5. if persists && storage_key(scope):
             → storage::write_json(NAMESPACE, key, registry.to_json())           ◄── real write branch
      6. state = Loaded { scope, registry }
                     │
                     ▼
  StoragePort  (opencode-platform storage::read_json / write_json)
       ├─ native: opencode-storage native SQLite
       │     data dir: %APPDATA%\rune-opencode(.debug)  or  $RUNE_DIRS_ROOT/data
       │     table: state(name, key, value, updated_at)
       │     row: name='opencode.global.dat'
       │           key ='workspace-registry.v1'                 (scope = "local")
       │           key ='<scope>\0workspace-registry.v1'        (remote scopes)
       └─ web:    opencode-storage web localStorage
                 key = 'opencode.global.dat:workspace-registry.v1'
                     = 'opencode.global.dat:<scope>\0workspace-registry.v1'

  Story path (Workspaces/Registry, fixture host: live()==false → persists()==false)
    Story Trigger ──► same feature adapter fns ──► in-memory registry ──► view shows to_json()
    (storage is NOT opened under --fixture: lifecycle/storage.rs:312)
```

### Recommended Project Structure (files touched by this phase)

```
packages/desktop/
├── features/workspace-registry/src/
│   ├── model.rs                              # EDIT: remove() early-return fix (only valid first removal prunes own key)
│   ├── lib.rs                                # READ ONLY: mutate gate unchanged (changed && persists)
│   └── path.rs                               # READ ONLY: registrable / directory_key unchanged
└── apps/desktop/src/
    ├── stories/shell/workspace_registry.rs   # EDIT: new no-op/orphan-key variant + triggers + last-result indicator
    ├── workspace/registry.rs                 # READ ONLY: host adapter
    ├── shell/view/sidebar/workspaces/*.rs    # READ ONLY: stage 2 entry points (registration/scroll/drag/dialogs)
    ├── workspace/lifecycle/storage.rs        # READ ONLY: storage gating (attended && !fixture && !demo)
    └── stories/mod.rs / order.rs             # READ ONLY: story framework; path unchanged so order.rs needs no edit

docs/
├── changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md   # DO NOT MODIFY (baseline)
└── changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/
    ├── README.md                              # EDIT: stage 1 status + rule/evidence wording
    ├── 01-registry-core.md                    # EDIT: status, completion criteria, evidence matrix, verification records
    ├── 02-workspaces-navigation.md            # EDIT: status + immediate live persistence gate
    └── <new stage decision record>.md         # CREATE: no-op / orphan expanded key semantics (path at planner discretion)
```

### Pattern 1: Pure model + `changed` flag + mutation gate

**What:** Model functions mutate in memory and return `changed: bool` (or `bool`); only `lib.rs::mutate` writes storage when `changed && persists`.

**When to use:** All Registry changes. Never write storage from `model.rs`.

**Example (verified verbatim, `lib.rs:133-156`):**
```rust
fn mutate<R>(
    host: &mut dyn WorkspaceRegistryHost,
    change: impl FnOnce(&mut WorkspaceRegistry, HostPlatform, i64) -> (R, bool),
) -> R {
    load(host);
    let scope = host.active_server_scope();
    let platform = host.host_platform();
    let now = host.now_ms();
    let persists = host.persists();
    let mut registry = host
        .workspace_registry_state()
        .get(&scope)
        .cloned()
        .unwrap_or_default();
    let (result, changed) = change(&mut registry, platform, now);
    if !changed {
        return result;
    }
    if persists && let Some(key) = storage_key(&scope) {
        storage::write_json(NAMESPACE, &key, &registry.to_json());
    }
    *host.workspace_registry_state_mut() = WorkspaceRegistryState::Loaded { scope, registry };
    result
}
```
Note: when `!changed`, `mutate` returns **before** replacing host state — a strict no-op leaves both storage and in-memory state untouched.

### Pattern 2: Story variant + trigger pattern

**What:** Story variants are declared in `VARIANTS: &[(&str, usize)]`; `reset(s)` matches on `*s.fixture_run.variant`; triggers are `Trigger::key('<char>', "label", |s, _| …)` calling the same feature adapter functions. Story-local state can use `thread_local! { static X: Cell<...> }` (precedent: `stories/timeline/command_count.rs`, `stories/shell/keycaps.rs`).

**When to use:** Making no-op vs. first-valid-removal observable in-memory.

**Example (verified verbatim, `stories/shell/workspace_registry.rs:107-132`, existing reset):**
```rust
fn reset(s: &mut App) {
    let alpha = normalized(s, "alpha");
    let beta = normalized(s, "beta");
    let alpha_key = directory_key(&alpha, s.host_platform());
    let value = match *s.fixture_run.variant {
        1 => json!({
            "entries": [
                { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
                { "directory": beta, "title": "Custom beta", "order": 1, "createdAt": 20, "removedAt": 30 },
            ],
            "scrollTop": 12,
            "expanded": { (alpha_key): true },
        }),
        2 => json!({ ... }),
        _ => json!({ "entries": [], "scrollTop": 0 }),
    };
    let scope = active_scope(s);
    install(s, scope, &value);
}
```
`install(host, scope, value)` is a fixture-only helper (`lib.rs:158-164`) that sets in-memory state without touching host storage.

### Pattern 3: Minimal early-return `remove()`

**What:** Only an existing, visible (`removed_at == None`) matching entry is masked; only that branch removes its own `expanded` key and returns `true`.

**Example (current buggy code, verified verbatim, `model.rs:161-173`):**
```rust
/// Masks the first matching record and prunes its fold state without deleting any user data.
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    let key = directory_key(directory, platform);
    let mut changed = false;
    if registrable(directory, platform)
        && let Some(index) = self.find(&key, platform)
        && self.entries[index].removed_at.is_none()
    {
        self.entries[index].removed_at = Some(now_ms as f64);
        changed = true;
    }
    self.expanded.remove(&key).is_some() || changed
}
```
The final line `self.expanded.remove(&key).is_some() || changed` is the defect: for an orphan `expanded` key matching `key`, it removes the key and returns `true` even when `registrable` is false, no entry matched, or the entry was already removed.

**Fixed shape (skeleton, consistent with repo style: early returns, no `else`):**
```rust
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    if !registrable(directory, platform) {
        return false;
    }
    let key = directory_key(directory, platform);
    let Some(index) = self.find(&key, platform) else {
        return false;
    };
    if self.entries[index].removed_at.is_some() {
        return false;
    }
    self.entries[index].removed_at = Some(now_ms as f64);
    self.expanded.remove(&key);
    true
}
```
Verified: `BTreeMap::remove` returns `Option<V>`; ignoring it does not trigger `-D warnings` (tested with `rustc -D warnings` in this session). Keep `lib.rs::mutate` untouched.

### Anti-Patterns to Avoid
- **Cleaning orphan `expanded` keys inside `remove`:** violates D-01/D-02 and the baseline no-op rule.
- **Adding a cleanup API/UI now:** deferred; this phase only records the rule.
- **Adding automated tests under `packages/desktop`:** forbidden (`packages/desktop/AGENTS.md`: "no automated tests of any kind").
- **Modifying `workspace-registry-v2.md`:** baseline must stay untouched (README rule 7; D-05).
- **Upgrading Story/build/clippy/Web evidence to "real persistence proven":** evidence grades must remain distinct (D-04/D-05; design review evidence matrix).
- **Refactoring the module or adding public API:** D-03 explicit minimal-scope.
- **Writing storage directly from `model.rs` or the Story:** keep the `mutate` gate as the single write path.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Directory normalization / registrability | New path checks in Story or host | `path::registrable`, `normalize_directory`, `directory_key` | Platform rules (Win32/UNC/POSIX) already centralized; avoid divergence. |
| Persistence write gate | Direct `storage::write_json` calls or custom dirty tracking | `lib.rs::mutate` (`if !changed { return }`) and `persists` | Preserves `changed && persists` invariant and single write path. |
| Storage backend / flush | Direct file or SQLite code in feature crate | `opencode_platform::storage` (`StoragePort`) / existing `opencode-storage` | Backend differences (SQLite vs localStorage, write-behind) are owned by storage crate. |
| Server scope keying | New key format | `ServerScope` + `lib.rs::storage_key` | Scope semantics (`"local"`, remote key, NUL separator) already defined. |
| Story driving / inspection | Custom test harness or scripts asserting | Story framework triggers/variants + `--tree`/`--snap`/`--script` | Matches repo's sanctioned "headless eyes, zero tests" workflow. |
| Decision/docs content | Rewriting baseline spec | New stage decision record + required stage-doc corrections | README rule 7. |

**Key insight:** This phase's risk is *evidence inflation*, not missing abstraction. The existing boundary, storage port, and Story machinery are adequate; the work is one small semantic correction plus honest evidence recording.

## Runtime State Inventory

Not applicable — this is not a rename/refactor/migration phase. The runtime state changes here are the intended persistence behaviors being verified (SQLite `state` row / localStorage keys), documented under Environment Availability, Common Pitfalls, and Validation Architecture.

## Common Pitfalls

### Pitfall 1: Treating Story/fixture output as persistence proof
**What goes wrong:** `Workspaces/Registry` shows a `Persisted value` JSON that looks like storage; readers assume restart persistence was verified.
**Why it happens:** Story hosts are fixture apps with `Source::Fixture`, so `App::persists() == self.live() && attended()` is false (`app.rs:590`); storage is not even opened under `--fixture`/demo (`workspace/lifecycle/storage.rs:312`: `if !crate::attended() || crate::arg("--fixture").is_some() || crate::demo::requested() { return None; }`, verified verbatim).
**How to avoid:** Label Story evidence "模型/fixture 证据"; keep REG-04..07 evidence separate and observed on an attended host.
**Warning signs:** Any claim of "verified restart" whose only artifact is a Story screenshot/JSON.

### Pitfall 2: Inspecting storage before write-behind flushes
**What goes wrong:** Reading SQLite/localStorage immediately after an operation shows old/absent data.
**Why it happens:** `opencode-storage` writes behind: state/window coalesce ~2 s; documents/previews/caches ~5 s; flush hooks land queued rows on hide, close, quit, session end (native) and `pagehide`/`visibilitychange` (web) — from `crates/opencode-storage/src/lib.rs:5-12` header.
**How to avoid:** For no-op checks, first let prior real writes settle and record `updated_at`; then perform the no-op and confirm it did not change. For restart checks, fully quit/close (not kill) so flush runs, or wait out the coalesce window before reading. On Web, closing/reloading triggers `pagehide` flush.
**Warning signs:** "write never persisted" from a check taken <2 s after the action, or read while the app holds the DB.

### Pitfall 3: Wrong native database location (debug vs release vs rooted)
**What goes wrong:** Looking in `%APPDATA%\rune-opencode\opencode.sqlite` while the dev build writes to `rune-opencode.debug`.
**Why it happens:** `dirs.rs` chooses `DEBUG_APP_ID = "rune-opencode.debug"` for debug builds (`dirs.rs:34`), and `RUNE_DIRS_ROOT` relocates all folders under a scratch root (`dirs.rs:12-13, 41-44, 74-76`). Data dir is `dirs::data()` (`dirs.rs:79-81`), DB is `<data>/opencode.sqlite` (`native/mod.rs:123`).
**How to avoid:** Prefer `RUNE_DIRS_ROOT=<scratch>` for the verification run so `<scratch>/data/opencode.sqlite` (or the rooted layout reported by `dirs::data`) is deterministic and isolated from the user's real profile. Record the exact path used.
**Warning signs:** An empty DB or missing `state` row.

### Pitfall 4: Reading the wrong key format in SQLite or localStorage
**What goes wrong:** Querying `key='workspace-registry.v1'`/`localStorage['workspace-registry.v1']` and finding nothing, or not realizing remote scopes embed a NUL byte.
**Why it happens:** `NAMESPACE="opencode.global.dat"` (`lib.rs:19`), `REGISTRY_KEY="workspace-registry.v1"` (`lib.rs:18`), `storage_key` returns bare key for `"local"` and `format!("{scope}{SCOPE_SEPARATOR}{REGISTRY_KEY}")` otherwise (`lib.rs:52-63`), with `SCOPE_SEPARATOR: char = '\u{0}'` (`key.rs:107`).
**How to avoid:** Native SQLite: `SELECT name, key, value, updated_at FROM state WHERE name='opencode.global.dat'` and inspect `key` (NUL keys render awkwardly in terminal → use `hex(key)`). Web localStorage key is `<name>:<key>` (e.g. `opencode.global.dat:workspace-registry.v1`; remote: `opencode.global.dat:<scope>\0workspace-registry.v1`) per `web.rs:4` header.
**Warning signs:** Empty result where a row should be, or a NUL-truncated-looking key.

### Pitfall 5: Two "local" servers still share the `"local"` scope
**What goes wrong:** Expecting two local-sidecar endpoints to be isolated, but both map to scope `"local"`.
**Why it happens:** `ServerScope::from_key` returns `ServerScope::local()` when `key.is_sidecar() || canonical_local == Some(key)` (`key.rs:88-93`), and `LOCAL = "local"` (`key.rs:81`).
**How to avoid:** For REG-06 use one local scope and one genuinely remote/different `ServerKey` (e.g. a second standalone `opencode serve` at a distinct `http://host:port` added via the connect/server UI, or a remote server). Record both keys and the resulting storage keys.
**Warning signs:** "two scopes" that share one `workspace-registry.v1` key.

### Pitfall 6: `remove` computes key before checking registrability
**What goes wrong:** For "", whitespace, or relative paths, `directory_key` still normalizes (`""` → `/`; `"rel/dir"` → `"rel/dir"`), so an orphan key matching that value gets deleted by old code.
**Why it happens:** Current `remove` computes `let key = directory_key(directory, platform);` before checking `registrable` (`model.rs:163-172`).
**How to avoid:** Early-return `false` on `!registrable` before computing/touching `expanded`; only the valid-removal branch removes `key`.
**Warning signs:** No-op Story variant showing changed JSON for unregistrable inputs.

### Pitfall 7: Adding a new Story path instead of extending the existing one
**What goes wrong:** Adds a new Story path, requiring `stories/order.rs` update (tables-check enforces `order.rs` against `STORY_LIST`).
**Why it happens:** New `Story { path: "Workspaces/..." }`.
**How to avoid:** Extend the existing `Workspaces/Registry` variant/triggers (already in `order.rs:103`). If a new path is unavoidable, update `order.rs` and note `tables-check` scans tracked files (staged) only.
**Warning signs:** Guardrail failure `tables-check` for unregistered story path.

### Pitfall 8: Running commands from the wrong directory / adding tests
**What goes wrong:** `cargo` fails or builds wrong; adding `#[test]` fails arch-check and violates policy.
**Why it happens:** Repo requires `packages/desktop` as cwd for Cargo/scripts (`packages/desktop/AGENTS.md`); `packages/desktop` forbids tests (`#[test]`, `#[cfg(test)]`, `tests.rs`, etc.).
**How to avoid:** Always `cd packages/desktop`; never add tests/mocks/fuzzers; verify via build/story/live.
**Warning signs:** `do-not-run-tests-from-root` or `arch-check` test-ban failure.

## Code Examples

### Example A: Fixed `WorkspaceRegistry::remove` (target of REG-02)

```rust
/// Masks the first matching visible record and prunes only its own fold state.
/// Already-removed, unregistrable, and unmatched inputs are complete no-ops.
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    if !registrable(directory, platform) {
        return false;
    }
    let key = directory_key(directory, platform);
    let Some(index) = self.find(&key, platform) else {
        return false;
    };
    if self.entries[index].removed_at.is_some() {
        return false;
    }
    self.entries[index].removed_at = Some(now_ms as f64);
    self.expanded.remove(&key);
    true
}
```
(Keep imports/style; `registrable`, `directory_key`, `find` already in `model.rs`/`path.rs`; no new public API.)

### Example B: Story no-op/orphan-key variant + triggers (target of D-04)

```rust
// Workspaces/Registry story — extend VARIANTS and reset(); add triggers using adapter fns.
const VARIANTS: &[(&str, usize)] = &[
    ("Empty", 0),
    ("Lifecycle", 1),
    ("Damaged document", 2),
    ("No-op and orphan key", 3), // NEW
];

thread_local! {
    static LAST_CHANGED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

// In reset(), variant 3 installs a doc with a visible entry + an orphan expanded key:
// {
//   "entries": [
//     { "directory": alpha, "title": "Alpha", "order": 0, "createdAt": 10 },
//     { "directory": beta,  "title": "Beta",  "order": 1, "createdAt": 20, "removedAt": 30 }
//   ],
//   "scrollTop": 0,
//   "expanded": { (alpha_key): true, (orphan_key): true }
// }
// where orphan_key = directory_key(sample(s, "gamma"), platform) and gamma has NO entry.
//
// New Triggers (letters at planner's discretion):
//   - "Remove already-removed beta"    → remove(s, &beta); record changed
//   - "Remove unregistrable path"      → remove(s, ""); remove(s, "   "); remove(s, "relative/path")
//   - "Remove unmatched dir w/ orphan" → remove(s, &gamma); record changed
//   - "First valid removal of alpha"   → remove(s, &alpha); record changed
//
// In view(), show LAST_CHANGED and the existing "Persisted value" JSON so no-op leaves JSON identical
// (orphan_key still present, beta removedAt unchanged) and first valid removal adds removedAt on alpha,
// drops alpha_key from expanded, sets changed=true.
```

### Example C: Inspecting real persisted values (evidence for REG-04..07)

```sql
-- Native SQLite (after full quit; DB path from dirs::data() / RUNE_DIRS_ROOT):
--   <data>/opencode.sqlite ; table defined in native/schema.rs:74
SELECT name, hex(key) AS key_hex, key, value, updated_at
FROM state
WHERE name = 'opencode.global.dat';
-- local scope row: key = 'workspace-registry.v1'
-- remote scope row: key = '<scope>' || char(0) || 'workspace-registry.v1'
-- no-op write check: updated_at and value must be identical before/after the no-op action
```
```js
// Web browser DevTools:
localStorage.getItem("opencode.global.dat:workspace-registry.v1"); // local scope
// remote scope: "opencode.global.dat:" + scope + "\u0000" + "workspace-registry.v1"
// no-op write check: value string identical before/after; note write-behind ~2s + pagehide flush
```

### Example D: Verification commands (run from `packages/desktop`)

```powershell
cd packages/desktop
cargo build -p opencode-feature-workspace-registry
cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings
cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --list-stories
cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry"
# headless observation variants: --tree (element tree), --snap out.png, --script <json>
cargo build -p opencode-desktop
pwsh scripts/web.ps1 -Check
bun scripts/guardrails/arch-check.mjs
pwsh scripts/guardrails.ps1
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Stage 1 doc status "已完成；真实存储重启验收转入阶段 2" | Stage 1 = "实现已落地；真实持久化验收待补，使用现有阶段 2 入口立即补齐"; evidence matrix added | Design review 2026-12-23; this phase | Evidence grades separated; real persistence gate moved before stage 3/Registry UI. |
| `remove` always prunes matching `expanded` key and reports `changed` | Only first valid removal of an existing visible entry prunes its own key; all else complete no-op | This phase (D-01..D-03) | No-op operations never write storage; orphan keys untouched. |
| Stage 2 "实现完成，live 验收待补" listed as future | Stage 2 already has wired entries; real persistence is the immediate gate before stage 3 | Design review; this phase | Baseline must be captured with existing sidebar entries, no temp debug UI. |
| Old Electron `drafts.sqlite` / old web localStorage | New Rune `opencode.sqlite` `state` table / Web `localStorage` (`<name>:<key>`) | New architecture | Old `workspace-sidebar-ui.v1` zero read/write; old data import is deferred (MIGR-01). |

**Deprecated/outdated:**
- Old Electron persistence (`drafts.sqlite`) and old `workspace-registry.v1` migration: deferred, out of scope.
- `redeemed`/`revealed`/`workspace-sidebar-ui.v1`: zero read/write.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Real-host verification (REG-04..07) must be performed by an attended human/windowed native app and real browser; the executor cannot drive it, so tasks need `checkpoint:human-verify`. | Summary / Validation | Planner might write a non-executable task expecting automated GUI driving (no live harness exists). |
| A2 | A second real server scope for REG-06 will be a distinct non-local `ServerKey` (e.g., second `opencode serve` URL or remote server) because sidecar/canonical local both map to scope `"local"`. | Common Pitfalls | Using two local endpoints would silently share the `"local"` key and fail to prove isolation. |
| A3 | Stage decision record path is planner discretion; selected path: `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md` (matching UI-SPEC default). | Structure | Minor rework if a different naming convention is preferred. |
| A4 | Story "changed" observability can use a `thread_local! { Cell<Option<bool>> }` (precedent in `stories/timeline/command_count.rs`), or a Story slot; planner picks. | Code Examples | Story needs another mechanism if thread_local state resets unexpectedly. |
| A5 | Native graceful quit flushes write-behind writes (documented flush hooks on hide/close/quit); executor/user must quit normally, not force-kill. | Pitfalls | Force-kill could lose unflushed writes and give a false failure. |
| A6 | The verification run should use `RUNE_DIRS_ROOT=<scratch>` for isolated, deterministic DB path and to avoid touching user's real profile. | Environment / Pitfalls | Without it, debug vs release profile paths and user data could confuse evidence. |
| A7 | Debug build data dir is `%APPDATA%\rune-opencode.debug\opencode.sqlite` on Windows (debug_assertions → DEBUG_APP_ID); release/dev channel differs. | Pitfalls | Looking in the wrong folder yields empty DB. |

**If this table is empty:** N/A — see above; A1/A2 are the key confirmation points for planning.

## Open Questions (RESOLVED)

1. **Can the executor perform the live host runs in this environment, or must the user?**
   - What we know: No live UI automation harness exists; `--script`/`--playground` are fixture/playground paths; `--fixture` disables storage (`storage.rs:312`) and makes `live()==false` (`app.rs:590`), so Story runs cannot prove persistence. The workspace has `--harness-writes` (only when `RUNE_DIRS_ROOT` set) making a headless run `attended`, but driving real sidebar actions still needs the UI.
   - What's unclear: Whether the executor session has an interactive desktop/browser available.
   - Recommendation: Plan REG-04..07 as explicit `checkpoint:human-verify` tasks with step-by-step observation instructions and an evidence record location (e.g. append to stage 2 / phase verification notes). Provide a fallback path for the user to run and paste observed SQLite/localStorage values.
   - RESOLVED: 01-03 与 01-04 将这些基线作为 `checkpoint:human-verify` 等价的人工验收步骤与 `<human-check>` 块交给 attended 宿主上的人工验收；观察值只能由人工验收填写并确认，executor 无法驱动时必须如实标记未执行与阻塞原因，不得伪造。

2. **Which concrete second server scope to use for REG-06?**
   - What we know: `ServerScope::from_key` maps sidecar/canonical-local to `"local"`; other servers use their `ServerKey` string (`http://host:port` normalized).
   - What's unclear: User's available second server (local second port vs remote).
   - Recommendation: Plan to start a second local server (`opencode serve`) at a distinct port or use an existing remote server, record both scope keys and their storage keys, and verify isolation on both.
   - RESOLVED: 01-04 Task 2 要求一个 `ServerScope::LOCAL` 加一个 distinct 非本地 `ServerKey`（例如独立端口的第二个 `opencode serve` 或远端 server），并明确禁止用两个 local/sidecar 端点冒充隔离；同时记录 local 与非本地 scope 的存储 key 规则。

3. **Where should the decision record live and who signs off?**
   - What we know: README rule 7 requires separate stage decision record; D-05 puts no-op semantics there; user already accepted recommended priority in discuss-phase.
   - What's unclear: Exact path/name (planner discretion).
   - Recommendation: Create `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decisions.md` (or similar), record confirmed decision + deferred maintenance cleanup + normal-use impact.
   - RESOLVED: 01-02 Task 1 新建 `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md`（与 01-UI-SPEC.md 默认路径一致），承载 D-01/D-02 语义、deferred 清理与正常使用影响，并由 end-of-phase 人工验收签核。

4. **Should Story surface `changed` via thread-local Cell or a dedicated display of returned bool?**
   - What we know: Story triggers ignore return values today; `view()` shows `Persisted value` JSON.
   - What's unclear: Preferred minimal mechanism.
   - Recommendation: `thread_local! Cell<Option<bool>>` written by new triggers and shown in `view()`; keep naming/wording at discretion.
   - RESOLVED: 01-01 Task 1 采用 `thread_local! { static LAST_CHANGED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) }; }`，由 `t`/`b`/`k`/`x` 触发器写入，并在现有 `Persisted value` 文本块首行显示单行 `Last changed: true|false|none`（01-UI-SPEC.md 已按 D-04 授权）。

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| cargo / rustc | Build & clippy feature/desktop | ✓ | cargo 1.93.1 / rustc 1.93.1 | — |
| clippy | Check gate | ✓ | clippy 0.1.93 | — |
| pwsh | `scripts/web.ps1`, `scripts/guardrails.ps1` | ✓ | PowerShell 7.7.1 | `.sh` scripts under Git Bash |
| bun / node | Guardrail scripts, web script steps | ✓ | bun 1.4.4 / node v24.21.0 | either |
| sqlite3 CLI | Inspect native `opencode.sqlite` | ✓ | 3.44.3 (32-bit) | Query via a small script or sqlite viewer |
| wasm32 target / prior target dir | `web.ps1 -Check` / web build | ✓ (present) | `packages/desktop/target/{debug,wasm32-unknown-unknown}` exists | — |
| wasm-bindgen-cli (`web.ps1` full build) | Building served Web app | Not probed | — | `web.ps1 -Check` needs cargo check; full serve needs bindgen-cli per script docs |
| Interactive native window / GUI | REG-04, REG-06, REG-07 native live | Human required (assumed on user's machine) | — | Cannot be automated by executor → human-verify checkpoint |
| Real browser (Chrome/Edge WebGPU) + `localStorage` | REG-05, REG-06 Web, REG-07 Web | Human required (assumed) | — | Human-verify checkpoint with DevTools inspection |

**Missing dependencies with no fallback:**
- Interactive attended host interaction for REG-04..REG-07 (no automated live UI harness in repo). Plan must include `checkpoint:human-verify` gates with explicit observations.

**Missing dependencies with fallback:**
- `wasm-bindgen-cli` for full web serve build → not needed for `-Check`; install per `web.ps1` header if a served Web build is needed.

## Validation Architecture

> `workflow.nyquist_validation` is `true` in `.planning/config.json` (line 27), so this section is included. Note: `packages/desktop` has **no automated tests by policy**; validation is build/check/guardrail + headless Story observation + manual live-host evidence.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | None — no automated tests in `packages/desktop` (`packages/desktop/AGENTS.md`). Verification via `cargo build`, `cargo clippy`, `scripts/web.ps1 -Check`, `scripts/guardrails.*`, headless Story inspection, and manual live host records. |
| Config file | None (no test config; `packages/desktop` has zero `#[test]` / `tests.rs` / test dirs). |
| Quick run command | `cd packages/desktop; cargo build -p opencode-feature-workspace-registry` |
| Full suite command | `cd packages/desktop; cargo build -p opencode-desktop; cargo clippy -p opencode-feature-workspace-registry --no-deps --all-targets -- -D warnings; pwsh scripts/web.ps1 -Check; bun scripts/guardrails/arch-check.mjs; pwsh scripts/guardrails.ps1` |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command / Evidence | File Exists? |
|--------|----------|-----------|------------------------------|--------------|
| REG-01 | Pure model boundary; ServerScope + StoragePort wiring; no official project state change | static + build/guardrail | `cargo build -p opencode-feature-workspace-registry`; `bun scripts/guardrails/arch-check.mjs`; review `lib.rs`/`registry.rs` unchanged boundary | ✅ existing |
| REG-02 | First valid removal writes `removedAt`/prunes own key/changed; all others strict no-op; orphan key untouched | model/story observation (manual headless) | `cargo run -p opencode-desktop -- --fixture assets/fixture.json --playground "Workspaces/Registry"` → variant "No-op and orphan key" → triggers; compare `Persisted value` JSON + last `changed` | ❌ Wave 0 (Story extension) |
| REG-03 | Docs statuses/evidence grades corrected; decision record exists; baseline unchanged | docs review (manual) | Read `01-registry-core.md`, `02-workspaces-navigation.md`, `README.md`, new decision record; `git diff -- workspace-registry-v2.md` empty | ❌ Wave 0 (docs) |
| REG-04 | Native host full quit+restart preserves title/order/scroll, no duplicates | manual live (human-verify) | Run attended native desktop (`RUNE_DIRS_ROOT=<scratch>`, `cargo run -p opencode-desktop -- --live`), use stage 2 entries, fully quit, inspect `state` row in `opencode.sqlite`, restart, verify UI | ❌ manual checkpoint (no auto harness) |
| REG-05 | Web host reload/reopen restores from localStorage | manual live (human-verify) | `pwsh scripts/web.ps1` (served), perform operations, reload/reopen, inspect `localStorage['opencode.global.dat:workspace-registry.v1']` + UI | ❌ manual checkpoint |
| REG-06 | Two real server scopes isolated; each restores independently | manual live (human-verify) | Two distinct server keys (one local + one non-local), switch, inspect two `state` rows / localStorage keys, verify no sharing | ❌ manual checkpoint |
| REG-07 | No-change operations produce no real storage write | manual live (human-verify) + model evidence | After prior writes settle, record `state.updated_at`/localStorage value; perform no-op actions (re-register visible, blank/unchanged rename, no-op drag, same scroll); confirm unchanged | ❌ manual checkpoint |
| REG-03/05 etc. | Story remains model/fixture evidence only | docs/record | Explicit labeling in docs/verification notes; no claim upgrades | ❌ Wave 0 (doc wording) |

### Sampling Rate
- **Per task commit:** `cd packages/desktop; cargo build -p opencode-feature-workspace-registry` (+ `--list-stories` when Story touched).
- **Per wave merge:** `cargo build -p opencode-desktop`; `pwsh scripts/web.ps1 -Check`; `bun scripts/guardrails/arch-check.mjs` (and `pwsh scripts/guardrails.ps1` before PR).
- **Phase gate:** Full suite green + all four live-host baselines (REG-04..07) recorded with observed values and evidence level; no untracked Story/doc gaps.

### Wave 0 Gaps
- [ ] `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` — add variant + triggers + last-result indicator for REG-02 observability.
- [ ] `packages/desktop/features/workspace-registry/src/model.rs` — apply minimal `remove` fix.
- [ ] `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decisions.md` (recommended path) — standalone decision record for D-01/D-02 semantics + normal-use impact + deferred cleanup.
- [ ] `01-registry-core.md`, `02-workspaces-navigation.md`, `workspace-registry-v2/README.md` — evidence matrix + status corrections + immediate persistence gate wording.
- [ ] Live verification evidence record (location at planner discretion, e.g. appended to stage 2 verification notes or a phase verification note) capturing REG-04..07 observations and storage values.
- [ ] No test framework install needed (policy forbids).

## Security Domain

> `security_enforcement` is true in `.planning/config.json` (line 52), ASVS level 1 (line 53). This phase changes local pure-model logic + docs + verification; no network/auth/crypto surface changes.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | No authentication surface; personal local client. |
| V3 Session Management | no | No session/auth state touched. |
| V4 Access Control | no | No authorization decisions; Registry vs official Projects isolation is functional, not ACL. |
| V5 Input Validation | yes | Directory input validated by existing `path::registrable` (reject empty/whitespace/relative) and `normalize_directory`; JSON decode is tolerant by design (`from_json` skips invalid entries/keys). Fix preserves rejection behavior. |
| V6 Cryptography | no | No cryptography. |

### Known Threat Patterns for this stack
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Path traversal / relative path registration | Tampering | `registrable` rejects non-absolute/empty/whitespace before any record/key mutation; keep early-return. |
| Corrupted/attacker-edited persisted JSON (`expanded`, `scrollTop`, entry fields) | Tampering | `from_json` per-field tolerance (`filter_map`, `as_bool`/`as_f64`, fallback defaults) — existing; don't weaken. |
| Scope separator injection in storage key | Tampering | `storage_key` returns `None` when scope or key contains `SCOPE_SEPARATOR` (`lib.rs:53-58`); don't bypass. |
| Unbounded/unsafe code | Elevation | Crate uses `#![forbid(unsafe_code)]` (`lib.rs:3`); dependency direction enforced by arch-check. |
| Evidence/claim inflation | Repudiation (integrity of acceptance) | Explicit evidence grades; Story/build not labeled as persistence proof (D-04/D-05). |

## Sources

### Primary (HIGH confidence — read this session)
- `packages/desktop/features/workspace-registry/src/model.rs:161-173` — current `remove` defect; `:8-56` data model.
- `packages/desktop/features/workspace-registry/src/lib.rs:18-19,52-63,65-78,133-164` — key/namespace, `storage_key`, `load`, `mutate` gate, `install`.
- `packages/desktop/features/workspace-registry/src/path.rs:75-84` — `registrable`.
- `packages/desktop/apps/desktop/src/workspace/registry.rs:13-34` — host adapter + `active_server_scope` / `host_platform`.
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs:16-18,18-76,107-132` — Story variants/triggers/reset/view.
- `packages/desktop/apps/desktop/src/stories/mod.rs:133-162,310-322` — `Trigger`/`Story`/variant/trigger registration.
- `packages/desktop/crates/opencode-kit/src/servers/key.rs:67-107` — `ServerScope`, `LOCAL`, `from_key`, `SCOPE_SEPARATOR`.
- `packages/desktop/crates/opencode-platform/src/storage.rs:24-47,101-135` — `StoragePort`, `read_json`/`write_json`.
- `packages/desktop/crates/opencode-storage/src/native/schema.rs:74` — `state(name,key,value,updated_at)` table.
- `packages/desktop/crates/opencode-storage/src/native/mod.rs:49-67,115-131` — `StorageConfig`, `opencode.sqlite` path.
- `packages/desktop/crates/opencode-storage/src/web.rs:1-12` — localStorage `<name>:<key>` + write-behind.
- `packages/desktop/crates/opencode-storage/src/lib.rs:1-12` — write-behind/flush behavior.
- `packages/desktop/apps/desktop/src/workspace/system/dirs.rs:1-24,33-48,78-81` — app data dir, debug id, `RUNE_DIRS_ROOT`.
- `packages/desktop/apps/desktop/src/app.rs:195-205,588-590` — `harness_writes`, `attended`, `persists`.
- `packages/desktop/apps/desktop/src/workspace/lifecycle/storage.rs:309-320` — storage skipped for fixture/demo/unattended.
- `packages/desktop/apps/desktop/src/shell/view/sidebar/workspaces/{mod,registration,scroll,drag,dialogs}.rs` — stage 2 entry points.
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md:71-145` — baseline data model/remove/sort/scroll semantics (read-only).
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/{README,01-registry-core,02-workspaces-navigation}.md` — status/evidence docs to correct.
- `docs/designs/workspace-registry-v2-stage1-review.md:44-120` — approved design: evidence matrix + immediate persistence gate + conflict resolution.
- `.planning/{REQUIREMENTS,ROADMAP,PROJECT}.md`, `.planning/phases/01-.../01-CONTEXT.md` — requirements/decisions.
- `packages/desktop/AGENTS.md` — no tests; state-machine/guardrail rules; cwd rules.
- `packages/desktop/README.md:60,63-77` — `--snap`/`--tree`/`--script`, run commands.
- Environment probes executed this session (cargo/rustc/clippy/pwsh/bun/node/sqlite3 versions; target dir presence; `rustc -D warnings` must_use probe).

### Secondary (MEDIUM confidence)
- `packages/desktop/docs/fast-builds.md` — build profiles & dev loop.
- `packages/desktop/scripts/web.ps1:1-29` — web build/check flags.

### Tertiary (LOW confidence / assumptions)
- A1–A7 in Assumptions Log (attended human feasibility, chosen second server scope, decision-record path, Story `changed` mechanism, graceful quit flush).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — versions probed; stack pre-existing; no new packages.
- Architecture & boundary: HIGH — source read directly; adapter/mutate/key formats cited verbatim with line ranges.
- Model fix: HIGH — exact defect and minimal fix identified in code read this session.
- Story extension: MEDIUM — mechanism + precedent verified; exact naming/trigger letters are discretion and need no external info.
- Real-host baselines (REG-04..07): MEDIUM — storage paths/keys/flush behavior verified in code; actual attended run is human-verified and environment-dependent (not run in research).
- Pitfalls: HIGH — grounded in source lines (storage gating, write-behind, dirs, scope keys).

**Research date:** 2026-12-24
**Valid until:** ~30 days (stable codebase areas); re-check if `opencode-storage`/`dirs`/`ServerScope` change before execution.
