# Phase 1: Feature Crate Foundation & Registry Model - Research

**Researched:** 2026-12-27
**Domain:** Rust/Rune desktop feature crate (`opencode-feature-workspace-registry`): registry document model, directory normalization/identity, tolerant JSON decoding, locked remove/rename semantics, and the registered `Workspaces/Registry` Story
**Confidence:** HIGH (code, planning docs, guardrails and workspace checks read/run this session) / MEDIUM for the decode-normalization recommendation (interpretation of REG-01)

## Summary

Phase 1 is already **substantially implemented in the uncommitted working tree**: `packages/desktop/features/workspace-registry` is a buildable feature crate with `#![forbid(unsafe_code)]`, wired into the workspace and `opencode-desktop`, with runtime state in a `StateSlot` (`WORKSPACE_REGISTRY`), and the `Workspaces/Registry` Story is registered in the stories index and listed by the built binary. Guardrails pass 14/14, the feature crate's `cargo check` and feature clippy pass, and `cargo check -p opencode-desktop` succeeds (only pre-existing warnings in unrelated files). The locked ADR remove semantics (`model.rs::remove`), rename model, tolerant field decode, version marker, D-02/D-03/D-04/D-05 decisions, path normalization/titles, and the six required Story variants are present [VERIFIED: `features/workspace-registry/src/{lib,model,path,actions,host,state}.rs`, `apps/desktop/src/stories/shell/workspace_registry.rs`, guardrails/cargo outputs below].

The remaining Phase 1 gaps are narrow, not architectural: (1) platform-aware decode validates registrable directories and dedups by normalized key but stores the **raw decoded directory spelling** rather than normalizing it (REG-01 says `directory` is the normalized absolute path); (2) the Story's `Path boundaries` evidence is thin (only two normalization examples plus four rejected fixture entries) and does not demonstrate roots/UNC/case-sensitivity/default titles or a decoded unnormalized entry; (3) Story result observability (`LAST_CHANGED`) covers only `remove`, so rename trim-empty/unchanged/not-found/duplicate and register reuse/restore change results are not directly observable, and overall-corrupt `expanded` is not shown; (4) the known-limitations wording and model/Story-only evidence label should be made explicit. Do not rewrite the crate, do not touch later-phase wiring already in the tree (settings/nav/sidebar), and do not add automated tests.

**Primary recommendation:** Keep the existing implementation as the baseline. Make a small model gap-fix (normalize decoded directory spelling inside the platform-aware `from_json_for` path, preserving D-05 first-valid-wins), strengthen the existing `Workspaces/Registry` Story fixture/variants/triggers and its evidence/known-limitation wording, then prove the phase with build/check + model/Story evidence kept strictly separate.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### 现有实现基线
- **D-01:** 保留工作区中已存在的未提交实现（`features/workspace-registry` crate、`Workspaces/Registry` Story 及宿主接入代码），Phase 1 以现有代码为基线逐项核对 REG-01/02/04/07/08 与 PLUGIN-* 要求、修补 Phase 1 缺口并取得构建/Story 证据；不重写、不丢弃现有工作，不扰动后续阶段接线。
  - **Reversibility:** reversible — 改动局限在现有 feature crate/Story 核对与补齐，后续阶段仍可独立调整。

#### 文档版本与兼容
- **D-02:** 持久化文档写入固定字符串版本标识 `"version": "workspace-registry.v1"`，与存储 key 同名，保持自描述并与现有 Story 样例一致。
  - **Reversibility:** costly — 持久化文档形状影响既有数据与后续阶段的读写兼容，修改需要兼容/迁移策略。
- **D-03:** 解码时缺失、非字符串或未知版本值不阻断 `entries` / `scrollTop` / `expanded` 的容错恢复，不丢弃可恢复数据；后续真实写入时统一规范化写回 `"version": "workspace-registry.v1"`。
  - **Reversibility:** costly — 兼容策略决定损坏/旧文档的恢复结果，后续改变会影响已有存储文档。

#### 根路径默认标题
- **D-04:** 新登记根/边界路径的默认标题采用词法片段：POSIX 根为 `/`，Windows 盘符根为 `C:`，UNC 共享取末段（如 `//server/share` → `share`），普通目录取最后一段。标题与语言无关、可直接持久化。

#### 重复记录解码策略
- **D-05:** 同一文档中出现多条归一化目录键相同的有效记录时，按文档顺序保留第一条有效记录，后续同键记录跳过；非法记录先被过滤，不参与占位。

### the agent's Discretion
Not present as a separate section in CONTEXT.md. The story/trigger wording and small doc-comment changes are implementation details as long as locked semantics and evidence classes are preserved.

### Specific Ideas (from CONTEXT.md)
- 用户明确要求保留现有未提交实现并按 Phase 1 规格核对补齐，而不是从 draft 重做
- 证据等级严格区分：模型/Story 证据不等于真实宿主持久化证据；本阶段不新增 `packages/desktop` 自动化测试
- 文档版本、根路径标题、重复记录解码策略均已在本讨论中明确拍板，后续阶段不得改动其语义

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope. 既有延后项（D2–D5：`@` 短路径、add-after-auto-open、session waterline、目录可用性探测；孤立 `expanded` key 清理维护）继续按 `.planning/PROJECT.md` / `.planning/REQUIREMENTS.md` 保持延后，不属于本阶段。
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PLUGIN-02 | Registry model, path normalization, state machines, persistence coordination, view data, UI helpers in isolated crate `opencode-feature-workspace-registry` with `#![forbid(unsafe_code)]`, zero cross-feature deps, single file ≤800 lines, runtime state in `StateSlots`, no new `struct App` fields | Crate manifest/wiring/module files verified; guardrails arch-check reports `40 features` ok, `93/94` App fields, `0 files >800`, `0 crate::* wildcards` [VERIFIED: `pwsh scripts/guardrails.ps1` output]; `lib.rs:8` declares `#![forbid(unsafe_code)]`; `workspace/registry.rs:25` declares the slot; `Cargo.toml:47` workspace member + `apps/desktop/Cargo.toml:87` dep [VERIFIED: paths/lines]. |
| PLUGIN-06 | No private env vars / local absolute paths; no personal paths, credentials, or real session IDs in logs/diagnostics | Grep across crate, adapter, Story found no `std::env`/logging/personal paths; Story fixture paths are neutral (`D:\work\alpha`, `/work/alpha`) [VERIFIED: grep + `stories/shell/workspace_registry.rs:116-121`]; `private-strings` guardrail reports 0 errors over 1632 files [VERIFIED: guardrails output]. |
| PLUGIN-07 | Registered interactive fixture/Story (e.g. `Workspaces/Registry`) covering required states; not real-host persistence evidence | Story is registered in `stories/order.rs:152` and `stories/shell/mod.rs:17`; built binary `--list-stories` lists `Workspaces/Registry`; six variants present [VERIFIED: `stories/shell/workspace_registry.rs:16-23`, `--list-stories` output]. Story needs path-boundary/rename-observability/evidence-label strengthening (see gaps below). |
| PLUGIN-08 | No new third-party dependencies in core; feature deps only existing layer crates; pinned Rune unchanged; generic display capability separate minimal interface | Feature `Cargo.toml:10-17` depends only on existing `opencode-{i18n,kernel,kit,ui}` + existing Rune workspace crates + `serde_json`; `Cargo.lock` adds only the path crate; workspace Rune rev unchanged (`591bc516d500b169855c176a50eab40f38c11dec`, `packages/desktop/Cargo.toml:131`); guardrails single-rev-pin check passes [VERIFIED]. |
| REG-01 | Entry fields `directory` (normalized abs path, PK), `title`, `order`, `createdAt`, `removedAt`; document `entries`, `scrollTop`, `expanded` (key→true), version; `workspace-registry.v1` shape | `WorkspaceEntry` fields + `WorkspaceRegistry` fields/`to_json` version verified [VERIFIED: `model.rs:12-19,67-75,151-158`]; **gap:** platform-aware decode checks registrable/dedup but stores raw `entry.directory` without normalization [VERIFIED: `model.rs:101-124`]. |
| REG-02 | Normalization (collapse dup separators, strip trailing; Win32 `\`→`/`, drive upper, `C:/` & `//` roots; POSIX case-sensitive), reject empty/whitespace/relative, one record per normalized key, known-limitations documented, server spelling calibration same-key only | `path.rs` implements forms; `model.rs::from_json_for` enforces registrable/uniqueness and `adopt_directory`/`sync_spelling` exist [VERIFIED: `path.rs:28-188`, `model.rs:97-124,331-356`, `actions.rs:248-295`]; Story coverage of roots/UNC/case/titles is missing; known-limitations wording can be strengthened in `path.rs:1-6`. |
| REG-04 | Corrupt document/field types never crash or drop recoverable data; entries tolerant per-record; invalid scrollTop default; expanded tolerant per-entry & whole-corrupt → empty; legacy missing expanded collapsed | `decode` filters invalid entries, sanitizes `scrollTop`, filters `expanded` bools, tolerates missing/unknown version [VERIFIED: `model.rs:22-43,101-149`]; Story `Damaged document` variant demonstrates per-entry/bad scrollTop [VERIFIED: `stories/shell/workspace_registry.rs:166-173`]; overall-corrupt expanded not shown. |
| REG-07 | Locked ADR: only first valid removal of visible record sets `removedAt`, deletes own `expanded` key, changed/write; repeat/unregistrable/unmatched (incl. orphan key) fully no-op | `model.rs::remove` checks registrable, finds `removed_at.is_none()` record, then sets removedAt/removes own key; early returns skip `expanded` for no-op [VERIFIED: `model.rs:263-281`; ADR rule quote in `01-decision-remove-noop-expanded.md:22`]; Story `No-op guard` variant + triggers observe changed and persisted JSON [VERIFIED: `stories/shell/workspace_registry.rs:40-65,174-188`]. |
| REG-08 | Rename only record title; trim-empty/unchanged/not-found keep value & write nothing; duplicate titles allowed; local-only persistence | `model.rs::rename` trims, rejects empty, compares title, no name-uniqueness check, updates only title [VERIFIED: `model.rs:284-298`]; Story has rename trigger but no trim-empty/unchanged/not-found/duplicate observability [VERIFIED: `stories/shell/workspace_registry.rs:70-73`]. |
| REQ-plugin-isolation | Isolated plugin-like crate so existing functionality is not broken and upstream `dev` merge conflicts are minimized | Isolated crate + thin adapter + minimal registration (Cargo workspace/member, `kernel.rs:259`, `exports.rs:57`, Story index/order) [VERIFIED: diffs/reads]; guardrails pass; later-phase settings/nav/sidebar edits already exist in working tree and must not be reworked in Phase 1 per D-01. |
</phase_requirements>

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Registry document model, path normalization, tolerant decode, remove/rename/order/fold/scroll semantics | Feature crate `features/workspace-registry/src/{model,path}.rs` | — | Pure domain logic and `changed`/`RegisterResult` return values; no host/storage access [VERIFIED: `model.rs`, `path.rs`] |
| Persistence coordination / hydration gate / action entry points | Feature crate `lib.rs`, `actions.rs`, `state.rs` | App adapter `apps/desktop/src/workspace/registry.rs` via host trait | Feature owns `Phase` machine and change-gated writes; adapter only forwards storage/clock/scope primitives [VERIFIED: `state.rs:11-40`, `actions.rs:175-218`, `lib.rs:54-157`] |
| Per-window runtime state | `StateSlots` slot `WORKSPACE_REGISTRY` in adapter | App kernel registration | No new `struct App` fields; arch-check 93/94 [VERIFIED: `workspace/registry.rs:25,403`, guardrails] |
| Host boundary (scope/platform/clock/storage/picker/open-tab/status) | `features/workspace-registry/src/host.rs` trait | `App` impl in `apps/desktop/src/workspace/registry.rs` | Object-safe `WorkspaceRegistryHost`; adapter thin, no business rules [VERIFIED: `host.rs:78-120`, `workspace/registry.rs:178-344`] |
| Model/Story evidence surface | `apps/desktop/src/stories/shell/workspace_registry.rs` + stories order/mod | Story playground runtime | Fixture in-memory (`persists() == false`), neutral paths, no assertions [VERIFIED: story header lines 1-2; `--list-stories` output] |

## Standard Stack

### Core

| Library / Tool | Version (verified this session) | Purpose | Why Standard |
|---------|---------|---------|--------------|
| Rust / Cargo | `cargo 1.99.1`, `rustc 1.99.1` | Build feature crate and workspace checks | Workspace toolchain [VERIFIED: command output] |
| `clippy` | `0.1.99` | `-D warnings` gate | Required pre-PR check [VERIFIED: command output; `packages/desktop/AGENTS.md:42`] |
| `opencode-feature-workspace-registry` | path crate `0.0.1` | Registry domain crate | Existing workspace member [VERIFIED: `features/workspace-registry/Cargo.toml:1-7`, `packages/desktop/Cargo.toml:47`] |
| `opencode-i18n`, `opencode-kernel`, `opencode-kit`, `opencode-ui` | workspace path crates | Feature layer crates used by the crate (i18n keys, `AppEnv`/overlays, `ServerScope`/`ServerKey`/`SCOPE_SEPARATOR`, UI/popup/widgets) | Existing layer crates only [VERIFIED: `features/workspace-registry/Cargo.toml:10-13`] |
| `rune`, `rune-kit` (`rune-kit-core`), `rune-theme-opencode` | pinned workspace rev `591bc516d500b169855c176a50eab40f38c11dec` | Rune types, kit widgets/icons/theme | Same pinned Rune rev; unchanged [VERIFIED: `packages/desktop/Cargo.toml:131-142`; guardrails] |
| `serde_json` | workspace dep | Tolerant JSON value decode/encode | Existing workspace dep; no new package [VERIFIED: `features/workspace-registry/Cargo.toml:17`] |

### Supporting

| Tool | Purpose | When to Use |
|------|---------|-------------|
| `pwsh scripts/guardrails.ps1` (or `scripts/guardrails.sh`) | Cheap structural checks: arch-check, file-size, folder-shape, dialog-size, tables-check (Story order/i18n), private strings, etc. | Before phase gate; run from `packages/desktop` [VERIFIED: 14/14 passed in 34.1s] |
| Desktop binary `apps/desktop` with story feature | Story listing / interactive Story run | `packages/desktop/target/debug/opencode-desktop.exe --list-stories`; `cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry"` |
| `packages/desktop/apps/desktop/assets/fixture.json` | Fixture world for Story/playground runs | Present (89,629 bytes) [VERIFIED: filesystem] |
| `scripts/clippy.sh`, `pwsh scripts/web.ps1 -Check` | Slow compile/lint checks | Run separately at phase gate; not run in this research (only feature clippy + desktop `cargo check` ran) |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Small fixes to existing crate/Story (D-01 baseline) | Rewriting crate/model from draft | Explicitly rejected by D-01; existing build/wiring/Story already pass and later phases already use it |
| Story fixture + interactive triggers | New automated tests in `packages/desktop` | Forbidden by `AGENTS.md` "No tests" and arch-check Rule 7 (zero tests) [VERIFIED: `AGENTS.md:22-28`, `scripts/arch-check.sh:11`] |
| `HostPlatform` explicit syntactic normalization | `std::path::Path` / host filesystem calls | `std::path` is host-dependent; REG-02 requires deterministic syntactic behavior across platforms and no fs lookups [VERIFIED: `path.rs:1-6`] |

**Installation:**
```bash
# No package installation. Run all Cargo / scripts from packages/desktop.
```

**Version verification:** Tool versions were checked this session: `cargo 1.99.1`, `rustc 1.99.1`, `clippy 0.1.99`, `node v24.21.0`, `bun 1.4.4`, `PowerShell 7.7.1`. No external package is added; the feature crate manifest lists only existing workspace crates.

## Package Legitimacy Audit

**Not applicable — no external package is added, upgraded, or installed in Phase 1.** The feature crate manifest uses only existing workspace path crates, existing pinned Rune crates, and workspace `serde_json` [VERIFIED: `features/workspace-registry/Cargo.toml:9-17`]. `Cargo.lock` adds only the `opencode-feature-workspace-registry` path package entry and the `opencode-desktop` dependency edge [VERIFIED: `git diff packages/desktop/Cargo.lock`].

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```text
Story fixture (Workspaces/Registry)            Desktop runtime (Phase 2+ wiring already present)
  reset(): install(host, scope, json)            WorkspaceRegistryHost on App
  triggers: register/remove/rename/               ├─ storage_read_json / storage_write_json
            reorder/set_expanded/set_scroll       ├─ active_scope / active_server / host_platform / now_ms
            (all host.persists() == false)        ├─ pick_folder / open_draft_in / open_session / focus_open_tab
                │                                 ├─ open_tabs_snapshot / session_rows / session_stamp
                ▼                                 └─ open_context_menu / overlays / toast
      feature actions (actions.rs)                          │
        register_in / remove_in / rename_in                 ▼
        reorder_in / set_expanded_in / set_scroll_top  feature crate poll/lib.rs
        apply_change: changed? -> Phase write gate     hydrate_scope (Waiting→Booted→BootedDirty→Ready)
                │                                        sync_spelling / nav_order / view
                ▼
      pure model + path (model.rs, path.rs)
        WorkspaceRegistry::decode/from_json_for  (REG-04 tolerant, D-05 dedup)
        register / remove (ADR) / rename / apply_order
        adopt_directory / set_scroll_top / set_expanded
        visible() sorted order, createdAt, directory
                │
                ▼
        to_json(): version + entries + scrollTop + expanded (true map)
```

File-to-implementation mapping belongs in the table above; the diagram shows data/decision flow through feature actions, model, and host boundary.

### Recommended Project Structure (existing, do not restructure)

```text
packages/desktop/features/workspace-registry/
├── Cargo.toml                 # manifest: existing layer/Rune deps only
└── src/
    ├── lib.rs                 # #![forbid(unsafe_code)], exports, hydrate/poll, install
    ├── model.rs               # WorkspaceEntry/WorkspaceRegistry, tolerant decode, pure mutations
    ├── path.rs                # HostPlatform, normalize/key/registrable/default_title
    ├── actions.rs             # action entry points, apply_change write gate, spelling sync
    ├── state.rs               # per-scope hydration Phase, dialog/drag state, scroll state
    ├── host.rs                # WorkspaceRegistryHost trait + storage_key
    ├── dialog.rs              # rename/remove overlays (later-phase UI, already present)
    ├── project.rs / time.rs / view.rs  # session grouping/time/sidebar UI (later-phase UI, already present)
packages/desktop/apps/desktop/src/
├── workspace/registry.rs      # thin App adapter, StateSlot, Feature registration
└── stories/shell/workspace_registry.rs  # Workspaces/Registry Story fixture/triggers/variants
```

### Pattern 1: Pure model returns `changed` / `RegisterResult`; host coordination gates writes

**What:** All model mutations are pure and return whether the document actually changed; `actions.rs::apply_change` / `register_in` only enter the write path when changed, and only when persists + phase allows.
**When to use:** Every Phase 1 model operation (register, remove, rename, apply_order, set_scroll_top, set_expanded, adopt_directory).
**Evidence:**
```rust
// Source: features/workspace-registry/src/actions.rs:175-218 (verified this session)
let changed = match scope_state.phase.document_mut() {
    Some(doc) => change(doc, platform),
    None => false,
};
if !changed { return false; }
let write = if persists { match &mut scope_state.phase {
    Phase::Booted(doc) => { let current = doc.clone(); scope_state.phase = Phase::BootedDirty(current); None }
    Phase::BootedDirty(_) => None,
    Phase::Ready(doc) => Some(doc.to_json()),
    Phase::Waiting => None,
} } else { None };
if let Some(value) = write { host.storage_write_json(STORAGE_NAMESPACE, &key, &value); }
```
This is already correct; Phase 1 gap work must not reintroduce writes on no-op.

### Pattern 2: Platform-aware tolerant decode with D-05 first-valid-wins

**What:** `from_json_for(value, platform)` filters invalid records first (`WorkspaceEntry::from_json`), rejects unregistrable directories, dedups by `directory_key`, then tolerantly decodes `scrollTop`, `expanded`, and `version`. `from_json(value)` is the platform-less raw variant (used nowhere else in repo; grep shows only its definition).
**When to use:** All host reads and Story `install` use `from_json_for` [VERIFIED: `lib.rs:48-51,107,134`].
**Gap:** decoded `entry.directory` is pushed unchanged; REG-01 requires normalized absolute path.
Recommended shape:
```rust
// Source: proposed adjustment to features/workspace-registry/src/model.rs:101-124
let Some(mut entry) = WorkspaceEntry::from_json(raw) else { continue };
if let Some(platform) = platform {
    if !registrable(&entry.directory, platform) { continue; }
    let normalized = normalize_directory(&entry.directory, platform);
    let key = directory_key(&normalized, platform);
    if key.is_empty() || seen.contains(&key) { continue; }
    seen.push(key);
    entry.directory = normalized;
}
entries.push(entry);
```
Keep invalid filtering before `seen` so invalid records do not occupy a key (D-05).

### Pattern 3: Locked ADR remove and rename semantics

**What:** `remove` only modifies the first visible matching record; no-op branches return before touching `expanded`. `rename` trims and rejects empty/unchanged/missing, stores only `title`, and does not enforce title uniqueness.
**Evidence:**
```rust
// Source: features/workspace-registry/src/model.rs:263-281 (verified this session)
pub fn remove(&mut self, directory: &str, platform: HostPlatform, now_ms: i64) -> bool {
    if !registrable(directory, platform) { return false; }
    let key = directory_key(directory, platform);
    let Some(index) = self.entries.iter().position(|entry| {
        entry.removed_at.is_none() && directory_key(&entry.directory, platform) == key
    }) else { return false; };
    let removed_at = if now_ms as f64 >= 0.0 && (now_ms as f64).is_finite() { now_ms as f64 } else { 0.0 };
    self.entries[index].removed_at = Some(removed_at);
    self.expanded.remove(&key);
    true
}
```
```rust
// Source: features/workspace-registry/src/model.rs:284-298 (verified this session)
pub fn rename(&mut self, directory: &str, title: &str, platform: HostPlatform) -> bool {
    let title = title.trim();
    if title.is_empty() { return false; }
    let key = directory_key(directory, platform);
    let Some(index) = self.find(&key, platform) else { return false; };
    if self.entries[index].title == title { return false; }
    self.entries[index].title = title.to_owned();
    true
}
```

### Pattern 4: Story as model/Story evidence, not a test

**What:** `Workspaces/Registry` uses `install(...)` to place a decoded document in `Phase::Ready` in memory; the host's `persists()` is false in fixtures, so no storage writes occur. Variants are named by scenario; triggers have short labels; `LAST_CHANGED` records the last remove result.
**When to use:** Demonstrate model/Story evidence only; never claim real SQLite/localStorage persistence from a Story [VERIFIED: requirement-v2 §6.2; `01-decision-remove-noop-expanded.md:38-42`].

### Anti-Patterns to Avoid

- **Storing decoded raw directory spelling:** leaves trailing separators/backslashes/whitespace in persisted/displayed `directory`, violating REG-01 normalization and weakening `default_title` fallback.
- **Cleaning orphan `expanded` keys in `remove`:** explicitly forbidden by the locked ADR; only the effectively removed record's own normalized key may be deleted.
- **Using `std::path::Path` or filesystem calls in `path.rs`:** violates syntactic, cross-platform, no-fs-lookup normalization contract.
- **Adding automated tests or assertions to the Story:** forbidden by `packages/desktop/AGENTS.md` ("No tests") and arch-check Rule 7.
- **Touching later-phase wiring:** settings/new_navigation, nav surface/sidebar branches, dialogs, session projection are already present for later phases; D-01 says do not disturb them in Phase 1.

## Current Implementation Audit vs Phase 1 Success Criteria

| Criterion / Requirement | Status | Evidence (verified this session) | Gap / Action |
|---|---|---|---|
| Buildable isolated crate; `#![forbid(unsafe_code)]`; zero cross-feature deps; ≤800 lines; only existing layer deps; pinned Rune unchanged; `StateSlots`; no new `struct App` fields | **PASS** | `cargo check -p opencode-feature-workspace-registry --offline` finished 9.70s; feature clippy finished 1.62s; `pwsh scripts/guardrails.ps1` 14/14 passed in 34.1s with output `arch check: ok (40 features, 32 crates, 6 apps/desktop/src root files, 93/94 effective App fields ..., 0 cycles, 0 files >800 in desktop/features/crates, 0 crate::* wildcards)`; `lib.rs:8`; `workspace/registry.rs:25,403`; `Cargo.toml:47`, `apps/desktop/Cargo.toml:87`; Rune rev line 131 | None; preserve. Note `view.rs` is closest to cap (758 lines read; arch-check still 0 >800) — avoid adding implementation there. |
| REG-02 normalization/identity/titles/calibration/known limitations | **PASS with doc/Story gaps** | `path.rs:28-188` implements collapse/trailing, Win32 slash/drive/UNC, POSIX case; `registrable` rejects empty/whitespace/relative/NUL; `default_title` handles `/`, `C:`, UNC share, leaf; `adopt_directory` same-key only; guardrails ok | Strengthen `path.rs:1-6` doc to state aliases may yield two rows (not silently merged); extend Story Path boundaries with roots/UNC/case/titles; consider decode normalization gap under REG-01 |
| REG-04 tolerant decode | **PASS with optional Story gap** | `model.rs:22-43` validates fields, treats damaged `removedAt` absent, drops invalid entries; `model.rs:101-149` sanitizes scrollTop (`finite && >=0`), filters expanded `true` only, tolerates missing/unknown version; Story Damaged document variant lines 166-173 | Add a Story case/variant where `expanded` is a whole wrong type (e.g. array/string) or add display/trigger proving empty map fallback while entries/scrollTop survive (currently only per-entry filtering shown) |
| REG-07 locked ADR remove | **PASS** | `model.rs:263-281` early returns before `expanded`; action write gate `actions.rs:175-218`; Story No-op guard variant 3 lines 174-188 with triggers `x` (first valid removal true, own keys removed), `t` (repeat removed false), `b` (unregistrable false), `g` (unregistered/orphan false); JSON display preserves orphan keys | Optional: make `LAST_CHANGED`/operation result visible for all operations; keep orphan-key no-op behavior untouched |
| REG-08 rename model | **PASS with Story gap** | `model.rs:284-298` trims, rejects empty/unchanged/missing, updates only title, no uniqueness check; Story trigger `n` line 70-73 only does valid rename to `" Renamed locally "` | Add Story triggers/observations for trim-empty, unchanged, missing directory, and duplicate title across two visible rows; confirm persisted JSON unchanged on false |
| REG-01 document shape/version | **PASS with potential gap** | `model.rs:10` `DOCUMENT_VERSION = "workspace-registry.v1"`; `model.rs:151-158` writes `"version"` fixed + entries/scrollTop/expanded; `decode` missing/non-string/unknown tolerated; Story variants 4/5 include version, variants 1-3 omit as legacy [VERIFIED] | Gap G1: `decode` accepts raw directory but does not normalize stored `entry.directory`; recommend normalizing in `from_json_for` (see Pattern 2). Also consider using `DOCUMENT_VERSION` constant in `host.rs:123-131` storage key construction to avoid duplicate literal drift (optional, not required behavior). |
| PLUGIN-07 / criterion 5 Story | **PARTIAL** | Story registered (`stories/order.rs:152`, `stories/shell/mod.rs:17`, `kernel.rs:259`, `exports.rs:57`); `--list-stories` lists `Workspaces/Registry`; six variants lines 16-23; keys lines 30-110; neutral paths lines 116-121; header lines 1-2; Story fixture `install` `lib.rs:48-52` | Gap G2–G5: extend Path boundaries coverage; rename/register observability; whole-corrupt expanded case; explicit "model/Story evidence only, not real-host persistence" wording in header/footer |
| PLUGIN-06 privacy/neutral paths | **PASS** | No env/log/personal references in crate/adapter/Story; story neutral paths; private-strings guardrail 0 errors | Preserve; do not add path logging |
| PLUGIN-08 / repo-isolation constraints | **PASS** | Feature `Cargo.toml:10-17` existing deps only; `Cargo.lock` only adds path crate; Rune rev unchanged; guardrails arch-check ok | Preserve; do not add external crates or edit pinned Rune |

### Concrete Gaps to Feed the Plan

- **G1 (model, medium):** `WorkspaceRegistry::decode` in `features/workspace-registry/src/model.rs:101-124` stores the raw decoded directory. REG-01 says `directory` is the normalized absolute path (`requirements-v2` REG-01 line 133; PROJECT constraints line 74). Fix in platform-aware decode: after `registrable` + key/dedup checks, assign `entry.directory = normalize_directory(&entry.directory, platform)` before pushing; preserve D-05 (filter invalid first, first valid duplicate wins) and D-03 (do not drop entries). This also makes `default_title`/visible display deterministic for legacy/trailing-separator docs. [VERIFIED code fact; MEDIUM for whether caller expects raw spelling until next write]
- **G2 (Story path boundaries, medium):** Current variant 5 lines 199-209 seeds only duplicate alpha/relative/empty/blank entries and view lines 291-299 prints two normalization examples. Extend the variant's displayed/observed evidence to include: Win32 `c:\work\` → `C:/work`, `C:/` preserved + default title `C:`, `\\server\share` → `//server/share` + title `share`, POSIX `/` title `/`, POSIX case-distinct `/work/Alpha` vs `/work/alpha`, duplicate/trailing collapse, and (after G1) a unique unnormalized entry whose decoded normalized spelling appears in the displayed persisted JSON. Keep fixture entries consistent with current host platform because `from_json_for` filters by `HostPlatform`.
- **G3 (known limitations doc, low):** `path.rs:1-6` already states "deliberately syntactic: no filesystem lookups, symlink resolution, Windows 8.3 expansion, or case folding (POSIX paths stay case-sensitive)". Add explicit sentence that symlink/8.3/case-insensitive filesystem aliases may produce two rows and are not silently merged (REG-02 wording). PROJECT.md already records this known limitation [VERIFIED: `.planning/PROJECT.md:69`], but crate-local doc is the source-adjacent place.
- **G4 (Story observability, medium):** `LAST_CHANGED` in `stories/shell/workspace_registry.rs:25-28` is set only by remove triggers (`x`,`t`,`b`,`g`). Generalize or add operation result display and triggers so register reuse (`d`) shows `changed=false`, restore (`u`) shows `changed=true` with preserved title/order/createdAt, rename valid/trim-empty/unchanged/missing/duplicate outcomes are observable, and sorting/fold/scroll result/write-gating is visible. Do not turn triggers into assertions; keep persisted JSON + a human-readable "Last operation: ... changed: ..." line.
- **G5 (evidence label + damaged variant, low/medium):** Update Story header/footer to state "model/Story evidence only — fixture in-memory (`persists() == false`), not real-host SQLite/localStorage persistence evidence" (PLUGIN-07, X-07). Optionally add/extend damaged fixture showing overall-corrupt `expanded` (non-object) falling back to `{}` without losing `entries`/`scrollTop`.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| JSON parse/decode of persisted documents | Custom tokenizer/parser or `unwrap`-heavy `serde_json::from_value` with all-or-nothing failure | `serde_json::Value` + existing tolerant `decode` in `model.rs` | REG-04 requires per-record/per-field recovery, not all-or-nothing deserialize [VERIFIED: `model.rs:101-149`] |
| Cross-platform path normalization | `std::path::Path`/`PathBuf` or `std::fs::canonicalize` | Existing `HostPlatform` + pure `normalize_directory`/`directory_key`/`registrable`/`default_title` in `path.rs` | Deterministic syntactic rules, no filesystem lookups, POSIX case sensitivity, Windows UC/drive rules [VERIFIED: `path.rs:28-188`] |
| Storage persistence / hydration state | New SQLite/storage layer or immediate writes inside model | Existing `WorkspaceRegistryHost` methods + `actions.rs::apply_change` write gate + `state.rs::Phase` | P1 hydration gate and no-op write avoidance already in feature; later phases own real host storage acceptance [VERIFIED: `actions.rs:175-218`, `state.rs:11-40`] |
| Per-window state / dialog/drag state | New `struct App` fields or global statics | `StateSlots` slot `WORKSPACE_REGISTRY` in `apps/desktop/src/workspace/registry.rs` | App field ceiling 94 (currently 93) and kernel architecture [VERIFIED: guardrails; `workspace/registry.rs:25`, `ARCHITECTURE.md:313`] |
| Story test harness | Unit tests / `#[test]` / assertion scripts in `packages/desktop` | Existing Story fixture/triggers/variants; manual run via `--playground "Workspaces/Registry"` | "No tests" rule; arch-check Rule 7 fails tests [VERIFIED: `AGENTS.md:22-28`, `scripts/arch-check.sh:11`] |
| Generic display capability | New dependency/crate or forked Rune copy | Existing crate APIs; only add separate minimal reusable interface if later needed (MENT-07, deferred) | PLUGIN-08 / pinned Rune unchanged |

**Key insight:** Phase 1's complexity is already concentrated in the pure feature crate; the remaining work is correctness hardening and observable Story evidence, not new architecture.

## Common Pitfalls

### Pitfall 1: Treating Story/fixture output as real-host persistence proof
**What goes wrong:** Phase 1 success is claimed from `Workspaces/Registry` showing saved JSON, but fixture hosts have `persists() == false` and no SQLite/localStorage I/O.
**Why it happens:** Story displays `to_json()` output that looks like persisted storage.
**How to avoid:** Label Story as `model/Story evidence`; reserve `real-host evidence` for Phase 3/5 real native SQLite restart, Web localStorage reload, and distinct server-scope observations [VERIFIED: requirement-v2 §6.2; ADR evidence lines].
**Warning signs:** "Story shows persisted JSON, therefore storage works"; mixing evidence classes in phase summary.

### Pitfall 2: Decoding raw directory spelling
**What goes wrong:** A legacy/damaged document with trailing separator, backslashes, or surrounding whitespace decodes; `visible()` displays unnormalized `directory`, `default_title` may return a wrong/whole path for backslash-only strings, and `to_json` writes non-canonical spelling.
**Why it happens:** `from_json_for` validates `registrable`/dedup key but does not replace `entry.directory`.
**How to avoid:** Normalize accepted directory with `normalize_directory(&entry.directory, platform)` inside platform-aware decode; keep `directory_key` for dedup; add Story fixture showing normalized persisted spelling.
**Warning signs:** Persisted JSON contains `D:\work\alpha\` or `/work//alpha/` in `directory`.

### Pitfall 3: Accidentally cleaning orphan `expanded` keys or reporting changed on no-op remove
**What goes wrong:** Repeated remove/unregistrable/missing dir mutates/deletes orphan `expanded` key and returns changed → storage write, violating locked ADR.
**Why it happens:** Removing `expanded` key before checking whether a visible record exists.
**How to avoid:** Keep early-return sequence: registrable check → find visible matching `removed_at.is_none()` → only then set `removedAt` + remove own normalized key; Story No-op guard JSON must remain byte-identical for `t`/`b`/`g`.
**Warning signs:** `remove` returns true with no visible record; persisted JSON loses orphan keys; action layer writes on false.

### Pitfall 4: Platform normalization shortcuts
**What goes wrong:** Using `std::path` or trimming trailing slash off `C:/` / breaking `//server/share`; treating POSIX paths case-insensitively; fabricating `/` for empty/relative input; creating two rows for same normalized key from decoded docs.
**Why it happens:** Host-dependent APIs and ad-hoc string handling.
**How to avoid:** Use `HostPlatform` explicit pure functions; preserve drive-root `C:/` and UNC `//`; keep POSIX case; reject empty/whitespace/relative/NUL; D-05 first valid duplicate wins; document symlink/8.3/case-insensitive aliases as known limitation.
**Warning signs:** Story Path boundaries lacks Windows/UNC/case cases; normalized key changes with server spelling; `default_title` returns empty.

### Pitfall 5: Touching later-phase wiring or exceeding structural guardrails
**What goes wrong:** Phase 1 edits settings/nav/sidebar/session projection files already in working tree, adds `struct App` fields, adds external crates, or pushes `view.rs` over 800 lines.
**Why it happens:** The working tree already contains Slice 1/2 wiring beyond Phase 1.
**How to avoid:** Per D-01 keep baseline; limit Phase 1 edits to feature crate model/path docs and Story; run guardrails after edits; do not modify `Cargo.lock`/Rune pins/App fields; keep files ≤800 lines (arch-check hard cap; `view.rs` already 758 lines read this session).
**Warning signs:** Diffs in official settings/nav files; new `#[test]`; guardrails arch-check failing; new crate deps.

### Pitfall 6: Adding Story/trigger keys that conflict with playground controls or using personal paths
**What goes wrong:** Story trigger key colliding with playground variant navigation (`j`/`k`) or fixture using real user path; privacy guardrail/requirement violation.
**Why it happens:** Arbitrary key letters/paths.
**How to avoid:** Use unused keys distinct from existing `a,d,x,t,b,g,u,n,o,e,s` and avoid `j`/`k`; keep neutral `D:\work\alpha` / `/work/alpha`; ensure i18n JSON remains valid UTF-8 if Story labels need text (old Story text is hardcoded English; labels are not user product copy, but avoid real paths) [VERIFIED: story lines 30-110, 116-121].
**Warning signs:** duplicate `Trigger::key`, `private-strings` failure, path under real user home.

## Code Examples

### Tolerant decode (`REG-04`) — verified existing pattern
```rust
// Source: features/workspace-registry/src/model.rs:101-149 (verified this session)
let scroll_top = value
    .get("scrollTop")
    .and_then(Value::as_f64)
    .filter(|v| v.is_finite() && *v >= 0.0)
    .unwrap_or_default();
let expanded = value
    .get("expanded")
    .and_then(Value::as_object)
    .into_iter()
    .flatten()
    .filter(|(_, value)| value.as_bool() == Some(true))
    .map(|(key, _)| (key.clone(), true))
    .collect();
let version = value
    .get("version")
    .and_then(Value::as_str)
    .filter(|v| !v.is_empty())
    .map_or_else(|| DOCUMENT_VERSION.to_owned(), str::to_owned);
```

### Version marker and write shape (`REG-01` / D-02)
```rust
// Source: features/workspace-registry/src/model.rs:10,151-158 (verified this session)
pub const DOCUMENT_VERSION: &str = "workspace-registry.v1";
pub fn to_json(&self) -> Value {
    json!({
        "version": DOCUMENT_VERSION,
        "entries": self.entries.iter().map(WorkspaceEntry::to_json).collect::<Vec<_>>(),
        "scrollTop": self.scroll_top,
        "expanded": self.expanded.iter().filter(|(_, expanded)| **expanded).collect::<BTreeMap<_, _>>(),
    })
}
```

### Path normalization (`REG-02` / D-04) — verified existing functions
```rust
// Source: features/workspace-registry/src/path.rs:28-43,76-105 (verified this session)
pub fn normalize_directory(raw: &str, platform: HostPlatform) -> String { /* ... */ }
pub fn directory_key(raw: &str, platform: HostPlatform) -> String {
    normalize_directory(raw, platform)
}
pub fn default_title(directory: &str) -> String { /* last segment; `/`; `C:`; UNC share last segment */ }
```
(`normalize_win32` at `path.rs:132-171` folds `\`→`/`, uppercases drive, preserves drive-root `C:/` and UNC `//`; `normalize_posix` at `path.rs:107-130` preserves case and collapses duplicate `/`.)

### Story registration (verified)
```rust
// Source: apps/desktop/src/stories/shell/workspace_registry.rs:308-309 (verified this session)
rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story { path: "Workspaces/Registry", scene: |s| { reset(s); stage(s, view); }, knobs: &[], keys: KEYS, variants: VARIANTS },
]);
```
Wiring quotes: `stories/shell/mod.rs:17` `pub(crate) mod workspace_registry;`; `stories/order.rs:152` `"Workspaces/Registry",`; `kernel.rs:259` `b.with_feature(&crate::registry::RegistryFeature);`; `exports.rs:57` `registry,` [VERIFIED].

## State of the Art

| Old Approach (draft / historical) | Current Approach (working tree) | When Changed | Impact |
|---|---|---|---|
| Draft `model.rs` only, no crate manifest / no `from_json_for` / no version / all-or-nothing entry decode / no story registration [VERIFIED: `git show HEAD:.../model.rs`] | Buildable crate with `from_json_for` platform dedup, `DOCUMENT_VERSION`, tolerant decode, `removedAt` recovery, stable sort tie-breaker, `StateSlots` adapter, registered Story [VERIFIED: working tree + checks] | Uncommitted working tree (2026-12-26 files; verified 2026-12-27) | Phase 1 mostly complete; only narrow gap fixes + Story evidence remain [VERIFIED: audit table] |
| Historical phase docs claimed stage implementation completed | Current baseline doc says draft only / historical status not current evidence [VERIFIED: requirement-v2 §2.1; `.planning/PROJECT.md:65`] | 2026-12-27 planning | Do not use old branch docs as Phase 1 evidence; use current code + checks + Story |

**Deprecated/outdated:**
- Old Electron/`workspace-registry` branch code and historical `docs/changes/20261223-...` status claims: reference only, not current-branch evidence [VERIFIED: `.planning/PROJECT.md:65`, `docs/designs/workspace-registry-v2-staged-implementation.md:17`].
- Automated tests under `packages/desktop`: prohibited, never add [VERIFIED: `packages/desktop/AGENTS.md:22-28`].

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Platform-aware decode should normalize accepted `entry.directory` spelling to satisfy REG-01 (`directory` is the normalized absolute path) rather than preserving raw spelling until a later write | Current Implementation Audit / Pattern 2 | Low–medium: if the user intended raw decode spelling preserved, this changes decoded display/persisted output for legacy docs; `adopt_directory` already normalizes server spelling so no identity/key change occurs; confirm with planner/user only if doubt. [ASSUMED interpretation of REG-01] |
| A2 | `WorkspaceRegistry::from_json` (platform-less) is unused by hosts/Story and can remain raw-tolerant without platform validation | Pattern 2 | Low: grep shows only definition; if a caller added later, it would bypass REG-02 filtering [ASSUMED / code search verified no uses]. |
| A3 | Existing later-phase wiring in the working tree (settings/nav/sidebar/session projection) is intentionally kept and not in Phase 1 scope per D-01 | Summary / Pitfall 5 | Low: locked D-01 states do not disturb later wiring. |

**If this table is empty:** Not empty — A1–A3 are recorded above; A1 is the only behavioral recommendation needing planner attention.

## Open Questions (RESOLVED)

1. **Decode normalization (G1)** — **RESOLVED:** Normalize directory spelling on platform-aware decode (`from_json_for`) to satisfy REG-01, preserving D-05 first-valid-wins ordering.
   - What we know: REG-01 calls `directory` the normalized absolute path; `from_json_for` currently validates/dedups but stores raw `entry.directory` [VERIFIED: `model.rs:101-124`].
   - Decision: Normalize on decode in `from_json_for` (small, low-risk, aligns with REG-01 and makes `default_title`/display deterministic); keep D-05 order.
2. **Story path/rename coverage depth** — **RESOLVED:** Extend existing Story coverage for Path boundaries/rename/no-op/legacy missing `expanded` and overall malformed `expanded` as needed, without adding assertions/tests.
   - What we know: Current Story has six required variants and neutral paths, but path boundaries and rename no-op results are thinly observable.
   - Decision: Extend existing Story variants/triggers for Path boundaries, rename/no-op observability, legacy missing `expanded`, and overall malformed `expanded`; avoid `j`/`k`; show persisted JSON + "Last operation changed" text.
3. **`adopt_directory` Story demonstration** — **RESOLVED:** Treat `adopt_directory`/`sync_spelling` same-key calibration as a code-audited API in Phase 1; no separate Story is required unless the planner adds one.
   - What we know: `adopt_directory`/`sync_spelling` exist and only change same-key spelling; after decode normalization they will typically be no-ops for canonical docs.
   - Decision: Code-audited API in Phase 1; no separate Story required unless the planner adds one.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|-------------|-----------|---------|----------|
| Rust / Cargo | Build/check feature + desktop | ✓ | cargo 1.99.1 / rustc 1.99.1 | — |
| Clippy | Feature clippy gate | ✓ | clippy 0.1.99 | — |
| PowerShell | `scripts/guardrails.ps1` | ✓ | PowerShell 7.7.1 | `scripts/guardrails.sh` (bash) |
| Bun / Node | Guardrail runner | ✓ | bun 1.4.4; node v24.21.0 | either works (>=18) |
| Built desktop binary / target | Story run/list | ✓ | `packages/desktop/target/debug/opencode-desktop.exe` built 2026-12-26 13:32; source newest 13:23; `--list-stories` lists `Workspaces/Registry` | rebuild with `cargo build -p opencode-desktop` |
| `apps/desktop/assets/fixture.json` | Story/playground run | ✓ | 89,629 bytes | — |
| `wasm32-unknown-unknown` + `web.ps1 -Check` | Web build/check evidence | Directory exists; `web.ps1 -Check` not run in this research | — | Run at phase gate (`pwsh scripts/web.ps1 -Check`) |

**Missing dependencies with no fallback:**
- None identified.

**Missing dependencies with fallback:**
- None blocking. Full `scripts/clippy.sh` and `pwsh scripts/web.ps1 -Check` were not run in this research (only feature clippy, feature check, desktop check, guardrails, `--list-stories`); plan should run them at the phase gate if required by the evidence record.

## Validation Architecture

> `packages/desktop` prohibits automated tests (`AGENTS.md` "No tests"; arch-check Rule 7). Validation for Phase 1 is build/check evidence + model/Story evidence collected manually through the Story, never real-host persistence evidence.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | None — no automated tests allowed in `packages/desktop` [VERIFIED: `packages/desktop/AGENTS.md:22-28`; arch-check Rule 7 `scripts/arch-check.sh:11`] |
| Config file | None (Story variants/triggers in `apps/desktop/src/stories/shell/workspace_registry.rs` are app features, not tests) |
| Quick run command | `cargo check -p opencode-feature-workspace-registry --offline` (ran in 9.70s) |
| Full suite command | `cargo build -p opencode-desktop` + `cargo clippy -p opencode-feature-workspace-registry --no-deps -- -D warnings` + `pwsh scripts/guardrails.ps1` + Story run (`--list-stories` / `--playground "Workspaces/Registry"`); optionally `pwsh scripts/clippy.sh` and `pwsh scripts/web.ps1 -Check` |

### Phase Requirements → Validation Map
| Req ID | Behavior to validate | Validation Type | Command / Evidence | File Exists? |
|--------|----------------------|-----------------|--------------------|--------------|
| PLUGIN-02 | Isolated crate, forbid unsafe, ≤800 lines, StateSlots, no App fields | Build/check | `pwsh scripts/guardrails.ps1` (arch-check output); `cargo check -p opencode-feature-workspace-registry`; `cargo clippy -p opencode-feature-workspace-registry --no-deps -- -D warnings`; review `Cargo.toml`, `lib.rs:8`, `workspace/registry.rs:25,403` | ✅ existing |
| PLUGIN-06 | No env/personal path/log leakage; neutral Story paths | Static/audit | grep crate/adapter/Story; `private-strings` guardrail; Story fixture strings `D:\work\alpha` / `/work/alpha` | ✅ existing |
| PLUGIN-07 | Registered interactive Story covering required states | Model/Story | `opencode-desktop.exe --list-stories` shows `Workspaces/Registry`; launch `cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry"`; walk all six variants/triggers; observe UI + displayed persisted JSON | ⚠️ registered; Story extension gaps G2/G4/G5 |
| PLUGIN-08 | No new deps; existing layer deps; pinned Rune unchanged | Build/check | Review `features/workspace-registry/Cargo.toml:9-17`, `git diff Cargo.lock`, `packages/desktop/Cargo.toml:131`; guardrails arch-check single-rev-pin ok | ✅ existing |
| REG-01 | Document shape/fields/version; normalized directory; expanded keys | Code/Story | Review `model.rs:12-19,67-75,151-158,101-124`; Story Lifecycle/Empty persisted JSON shows `version: "workspace-registry.v1"`, entries, scrollTop, expanded | ⚠️ gap G1 decode normalization |
| REG-02 | Normalization/identity/rejection/roots/UNC/POSIX case/titles | Code + Model/Story | Review `path.rs:28-188`; Story Path boundaries extended (roots/UNC/case/titles/duplicate rejection/normalized decode); verify `default_title` outputs `/`, `C:`, `share`, leaf | ⚠️ Story coverage gap G2; doc G3 |
| REG-04 | Tolerant decode entries/scrollTop/expanded/legacy version | Code + Story | Review `model.rs:22-43,101-149`; Story Damaged document variant; add/extend whole-corrupt `expanded` fixture (optional G5) | ✅ code; ⚠️ Story extra case |
| REG-07 | Locked ADR first valid remove vs full no-op | Code + Model/Story | Review `model.rs:263-281` and ADR; Story No-op guard variant triggers `x`/`t`/`b`/`g`; persisted JSON keeps orphan keys on no-op and removes alpha's own key on first removal | ✅ existing |
| REG-08 | Rename only title; trim-empty/unchanged/missing no-op; duplicates allowed | Code + Model/Story | Review `model.rs:284-298`; Story Lifecycle rename trigger + add empty/unchanged/missing/duplicate triggers showing `changed` and unchanged JSON | ⚠️ Story observability gap G4 |
| REQ-plugin-isolation | Minimal isolated integration; no official behavior changes | Static/build | Review diffs/wiring; guardrails; confirm Phase 1 edits stay in feature crate/Story; do not touch later-phase settings/nav/sidebar wiring; no tests added | ✅ existing |

### Sampling Rate
- **Per task commit:** `cargo check -p opencode-feature-workspace-registry --offline` (fast; confirms crate compile after model/path changes).
- **Per wave merge:** `cargo clippy -p opencode-feature-workspace-registry --no-deps -- -D warnings` + `pwsh scripts/guardrails.ps1` (from `packages/desktop`).
- **Phase gate:** `cargo build -p opencode-desktop`; feature clippy (and optionally `scripts/clippy.sh`); `pwsh scripts/guardrails.ps1`; `opencode-desktop.exe --list-stories` contains `Workspaces/Registry`; manually run Story across all six variants and every trigger (legacy/lifecycle/damaged/no-op/path/sort-fold-scroll), recording: (a) model/Story observation (fixture in-memory only), (b) build/check command outputs. Do not record real-host persistence evidence in Phase 1; optionally `pwsh scripts/web.ps1 -Check` as build/check evidence.

### Wave 0 Gaps
- [ ] No automated test files may be added (`arch-check` Rule 7); do not create `tests/` or `#[test]`.
- [ ] `apps/desktop/src/stories/shell/workspace_registry.rs` — extend Path boundaries variant/view with roots/UNC/POSIX case/default titles and decoded normalization case (covers REG-01/REG-02).
- [ ] `apps/desktop/src/stories/shell/workspace_registry.rs` — add rename/register/restore result observability and optional whole-corrupt expanded fixture (covers REG-04/REG-07/REG-08/PLUGIN-07).
- [ ] `features/workspace-registry/src/model.rs` — normalize decoded directory in `from_json_for` (G1, if accepted); `path.rs` known-limitations doc update (G3).
- [ ] `apps/desktop/src/stories/shell/workspace_registry.rs` header/footer — explicit model/Story evidence label (G5).
- [ ] Existing verification infra: build/check/guardrails/Story commands available; no test framework install needed.

## Security Domain

> `security_enforcement` absent in `.planning/config.json` (enabled by default); include applicability. Phase 1 is a pure local model/crate/Story phase with no network, auth, or filesystem I/O in its code path.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | No auth surface in Phase 1 |
| V3 Session Management | no | No session state; server-scope storage is later phase |
| V4 Access Control | no | No access control; single local user registry document model only |
| V5 Input Validation | yes | Syntactic path validation (`registrable`, NUL/empty/relative rejection) + tolerant JSON decode with finite-number checks and no panics [VERIFIED: `path.rs:47-71`, `model.rs:22-43,101-149`] |
| V6 Cryptography | no | No crypto; do not hand-roll |

### Known Threat Patterns for Rust/Rune workspace-registry
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Path identity confusion / duplicate rows from separators, drive case, UNC, trailing slash, aliases | Tampering / Spoofing | Pure `HostPlatform` normalization; D-05 first valid dedup; reject unregistrable; document symlink/8.3/case-insensitive alias limitation and never silently merge [VERIFIED: `path.rs:1-6,28-188`, `model.rs:101-124`] |
| Malformed persisted JSON causing panic / data loss | Denial of Service / Tampering | Tolerant per-record/per-field decode; finite/range checks; missing/unknown version tolerated; no unwraps in decode path [VERIFIED: `model.rs:22-43,101-149`] |
| Duplicate-key smuggling / invalid record occupying first key | Tampering | Invalid records filtered before `seen`; first valid record wins (D-05) [VERIFIED: `model.rs:110-123`] |
| Personal path leakage in Story/docs/logs | Information Disclosure | Neutral fixture paths (`D:\work\alpha`, `/work/alpha`), no logging of paths, `private-strings` guardrail; X-06 [VERIFIED: story lines 116-121; guardrails] |
| Dependency supply-chain / pinned Rune drift | Tampering / Elevation | No new external crates; existing pinned Rune rev; guardrails single-rev-pin check [VERIFIED: `features/.../Cargo.toml:9-17`, `packages/desktop/Cargo.toml:131`] |

## Recommended Approach (Plan Shape)

1. **Task 1 — Model/path gap closure (small, feature crate only).** In `model.rs::decode` (platform-aware path), normalize accepted `entry.directory` with `normalize_directory` while preserving registrable filtering and D-05 ordering; keep `from_json` documented as platform-less raw decode or mark canonical host path as `from_json_for`. Add explicit known-limitations statement in `path.rs` doc comment (symlink/8.3/case-insensitive aliases may produce two rows; not silently merged). Do not touch working `remove`/`rename`/tolerant-decode/order logic except comments if needed.
2. **Task 2 — Story evidence extension (`stories/shell/workspace_registry.rs` only).** Add explicit model/Story-only evidence note in header/footer; extend Path boundaries with roots/UNC/POSIX-case/default-title display and normalized-decode fixture entry; generalize operation result display so register/reuse/restore/rename trim-empty/unchanged/not-found/duplicate and fold/scroll show changed/no-write; add whole-corrupt `expanded` observation if low-cost. Keep neutral paths, six existing variant names/order, trigger keys distinct and avoid `j`/`k`; no assertions/tests.
3. **Task 3 — Verification and evidence record.** Run from `packages/desktop`: `cargo check -p opencode-feature-workspace-registry --offline`, `cargo clippy -p opencode-feature-workspace-registry --no-deps -- -D warnings`, `cargo build -p opencode-desktop`, `pwsh scripts/guardrails.ps1`, `opencode-desktop.exe --list-stories` (expect `Workspaces/Registry`), interactive Story walkthrough of all variants/triggers; optionally `pwsh scripts/clippy.sh` and `pwsh scripts/web.ps1 -Check`. Record model/Story evidence and build/check evidence separately; explicitly state Phase 1 does not claim real-host persistence evidence. Confirm no later-phase files were touched beyond baseline and no tests were added.
4. **Ordering / stop condition:** Task 1 → Task 2 → Task 3. Stop when model/decode/Story gaps are closed and all available build/check + Story checks pass; do not expand into Phase 2–4 work.

## Sources

### Primary (HIGH confidence)
- `packages/desktop/features/workspace-registry/src/{lib,model,path,actions,host,state,dialog,project,time,view}.rs` — read in full this session; exact line citations above.
- `packages/desktop/features/workspace-registry/Cargo.toml` — lines 1-20; dependency list.
- `packages/desktop/apps/desktop/src/workspace/registry.rs` — adapter, slot, host impl, feature registration.
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` — Story fixture/triggers/variants/registration.
- `packages/desktop/apps/desktop/src/stories/{order.rs,shell/mod.rs}`, `kernel.rs:259`, `exports.rs:57`, `workspace/mod.rs`, `Cargo.toml:47`, `apps/desktop/Cargo.toml:87`, `Cargo.lock` diff.
- `.planning/phases/01-feature-crate-foundation-registry-model/01-CONTEXT.md`, `.planning/REQUIREMENTS.md`, `.planning/ROADMAP.md`, `.planning/PROJECT.md`, `.planning/STATE.md`.
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md` — locked ADR rule line 22 and evidence classes lines 38-42.
- `docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md` — REG-01..REG-11, PLUGIN-01..08, X-07, §6.2.
- `docs/designs/workspace-registry-v2-staged-implementation.md` — Slice 0, P1/P2 decisions, D2–D5 deferrals, constraints.
- `packages/desktop/AGENTS.md` (no tests, working rules, guardrails) and `packages/desktop/ARCHITECTURE.md` (layers, arch rules, StateSlots, file caps).
- Verified commands this session:
  - `cargo check -p opencode-feature-workspace-registry --offline` → `Finished dev profile ... in 9.70s`
  - `cargo clippy -p opencode-feature-workspace-registry --no-deps -- -D warnings` → `Finished dev profile ... in 1.62s`
  - `cargo check -p opencode-desktop --offline` → `Finished dev profile ... in 15.94s` (16 pre-existing warnings in unrelated files, none in registry files)
  - `pwsh scripts/guardrails.ps1` → `guardrails: ok (14/14 passed in 34.1s)`; arch-check output quoted above; tables-check reports 146 stories registered/146 ordered
  - `packages/desktop/target/debug/opencode-desktop.exe --list-stories` → lists `"path": "Workspaces/Registry"`

### Secondary (MEDIUM confidence)
- Prior deleted phase-1 research from git HEAD (`.planning/phases/01-registry-core-boundary-persistence-gate/01-RESEARCH.md`) and historical `docs/changes/20261223-workspace-registry-v2-remake/...` — used only as reference for workflow/commands, not as current-branch evidence.
- `docs/changes/20261223-workspace-registry-v2-remake/.../01-registry-core.md` — historical reference only.

### Tertiary (LOW confidence)
- None relied upon; only A1 interpretation of REG-01 decode normalization is marked `[ASSUMED]` in the Assumptions Log.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — manifests, workspace pins, and commands read/run this session.
- Architecture: HIGH — crate/adapter/Story structure and guardrails verified this session.
- Pitfalls/gaps: HIGH for code-level findings (G1/G2/G4/G5 verified by file reads); MEDIUM for the REG-01 decode-normalization recommendation (A1 interpretation).
- Validation: HIGH for available commands and current check results; phase gate still needs executor to run `cargo build -p opencode-desktop` and interactive Story walkthrough (not run interactively in this research).

**Research date:** 2026-12-27
**Valid until:** 30 days for stable workspace conventions; re-check working tree if later-phase files change (Phase 1 baseline is uncommitted and shared with later-phase wiring).
