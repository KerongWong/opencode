<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### 孤立键定义与 pre-registrable 保护
- Definition A（`DC-20` 锁定）: 受保护键 = 解码原始 JSON 中所有 `WorkspaceEntry::from_json` 有效记录经当前平台 `directory_key` 规范化后的非空键（含可见、`removedAt` 已移除、因 `registrable` 被丢弃的跨平台记录）∪ 当前 `doc.entries()` 全部记录键；`expanded` 中 `true` 且不在并集中的键（含 `""`、无记录相对键、无记录绝对键）为孤立；`entries` 记录永不删除，`Availability` 状态不参与判定。
- pre-`registrable` 原始保护集存于 `ScopeState` 内存字段（仅内存、`pub(crate)` 可读，不进 `WorkspaceRegistry`/`PartialEq`/`to_json`），在 `install` 与 `hydrate_scope` 每次从原始 `Value` 解码处同步重建；不额外维护逐 action 同步。执行时取 `raw_protected ∪ live_doc_entries_keys` 并集，使新 `register` 记录键自动受保护。

#### 专用 `Phase::Ready` 维护执行 API 与边界
- `maintenance.rs` 为唯一新增单字模块（无 `maintenance_*` 兄弟文件），承载 `orphan_expanded_count`、`clean_orphan_expanded(host, scope, generation) -> usize`、供 UI 读取的 ready/orphan 只读判断、`open_maintenance_dialog`、`confirm_maintenance`；`actions.rs` 不为维护新增/修改函数，普通 `remove`/`remove_in`/`confirm_remove` 与 `model::remove` 字节不动；维护 API 在 `lib.rs` crate root 重导出供适配器与 Story 调用。
- 执行门（`DC-10` 锁定）: 早退 `!registry_enabled` 或 `!is_current(host, scope, generation)`；只读 `Phase::Ready` 检查（`Waiting`/`Booted`/`BootedDirty` 立即返回 0，不弹 `notReady` Toast、不写、不碰 slot）；只读计算孤立数 0 时在首次 `registry_mut()` 前返回（零 slot bump、零 `to_json`、零写）；唯一 `registry_mut()` 块内再次确认 `Phase::Ready` 后调用纯移除、不调用 `sync_scroll`、保持 `scroll_top` 原样，仅 `changed && Ready && persists()` 时对捕获 scope 的 `storage_key` 单次 `storage_write_json`；`persists()==false` 只改内存 doc；永不遍历其它 scope。
- `DialogState::MaintainExpanded { scope, generation, return_focus }`（不存孤儿计数，弹窗实时按当前 doc 计算），扩展 `scope`/`generation`/`return_focus`/`overlay_id`/`is_open`/rename_edit/rename_edit_mut 等穷尽 helper；新增 `State::maintenance_dialog_open()`；`MAINTAIN_OVERLAY_ID = "dialog.workspace_registry.maintain_expanded"`；适配器注册第三 overlay（`ACTION_DIALOG`、`registry_mode` gate、`.with_dismiss(cancel_dialog)`、`.above(REMOVE_OVERLAY_ID)`），`cancel_dialog`/`close_dialog_without_focus`/`close_stale_dialog`/`clear_disabled_state` 自动覆盖新变体。
- `04-IN-01` 收尾: 全仓 `rg` 确认 `with_scroll_top`、`entry_for_key`、`version()` getter 零调用后删除（含私有 `version` 字段与 decode 局部），`to_json` 继续输出 `"version": DOCUMENT_VERSION`（字面字符串 `"workspace-registry.v1"` 不变）；合并/删除重复的 `project::is_visible_row`；移除无意义 binding；零 `#[allow(dead_code)]`。

#### 零孤儿状态 UX 与 footer 入口（产品/UX 决策）
- footer 维护入口常驻于 `registry-list-content` 末尾、`visible.is_empty()` 分支之外：0 可见行时排在既有空态（含 `registry-add-folder-empty` 按钮）之后，有行时排在现有 `registry-add-folder-row` 之后；不移动/不重复既有 Add 入口，不改变既有空态与列表视觉。
- 入口键固定 `registry-maintain-expanded`；沿用 footer 动作行几何：`row().role("button")`、`.w_full().h(28.0).shrink_by(0.0).px(8.0).gap(8.0).center_y().radius(6.0).focus_inset(p).hover(p.hover).press(p.pressed)`；图标沿用既有 `ic::RESET` 16pt `p.icon_muted`（无新增图标）；文字用 `opencode_ui::style::UI` 13pt/440、`p.muted`/`group_color(p.text)`、`.grow(1.0).shrink().min_w(0.0).dir(Direction::Auto).truncate_fade()`。不加入 `focus_order`（与既有无 `registry-row-` 前缀的 `add_folder_row` 一致，`End` 仍落最后树行，Tab 可达）。
- 状态矩阵: 有 N>0 孤立且 `Phase::Ready` 且 mode on → 启用；可见文本/可访问 label 为复数化计数动作 `plural!("rune.registry.maintenance.actionCount", N)`；`.help` 与 `.append_control_description` 均为 `plural!("rune.registry.maintenance.count", N)`；点击/Enter/Space 激活直接打开确认弹窗。N=0 → 保持可见、`.aria_disabled(true)`（保留键盘可聚焦与可见焦点环，同时向辅助技术宣告禁用并默认抑制激活）、`.opacity(0.6)`、外层 `not_allowed`（不手写 `.cursor`）、可见文本为 `rune.registry.maintenance.action`、`.help` 与 `.append_control_description` 为 `rune.registry.maintenance.noOrphans`（本地化「无孤立键」原因）；`Phase::Ready` 未就绪 → 同样 `aria_disabled` + `.opacity(0.6)` + `not_allowed`，原因用 `rune.registry.maintenance.loading`，无 `notReady` Toast；mode off 时组件不渲染（零存储读/写）。始终挂 `.on_press`/`.on_key`（`press_on_return`）但回调首行再次检查 `disabled`/`ready`/count>0 才调用 `open_maintenance_dialog`，与动作层 `Phase::Ready`/0 孤立门构成双保险；0 孤立下任何交互都不打开弹窗、不写存储。
- 入口不新增行菜单项、不修改 Rename/Remove 菜单项顺序与 ID、不新增 Settings 页、不改官方 chrome。

#### 确认弹窗与焦点归还（产品/UX 决策）
- `dialog.rs` 新增 `maintenance_view`（overlay 用）与可复用 `maintenance_card`（Story 内联真实卡片用）；`sized_modal("registry-maintain-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), card)`；卡片 `.key("registry-maintain-dialog").role("dialog").label_static(title).described_by("registry-maintain-desc").radius(6.0).fill(p.layer1).elevate(p.overlay).clip_soft(0.0).modal_tx(true, cancel)`；标题 `TITLE` 15pt/530 `p.text`，说明 `BODY` 13pt/440 `p.muted` `.wrap().w_full()`，计数行 `BODY` `p.text` 实时读取当前 doc 孤立数；footer `padding(16.0).gap(8.0)` + `spacer` + Cancel（`Ghost`，`common.cancel`，`.autofocus()`，键 `registry-maintain-cancel`）+ Confirm（`ButtonVariant::Contrast`，非 `Danger`、无 `danger_surface`，键 `registry-maintain-confirm`，文案 `rune.registry.maintenance.confirm`，count==0 时 `.disabled(true)` + `not_allowed`）。
- 关闭/焦点: Cancel、Escape、外部点击、默认 Cancel 上 Enter 经通用 `cancel_dialog` 零变更关闭并把焦点归还精确触发入口 `registry-maintain-expanded`（常驻挂载，目标恒存在）；Confirm 调 `confirm_maintenance`：关闭弹窗（不先恢复焦点）→ `clean_orphan_expanded` 唯一写 → 若 `is_current` 仍真且有可见行，聚焦首个可见工作区 header（`workspace_header_key`），否则聚焦空态 Add（`registry-add-folder-empty`；维护不删可见行，0 行空态时其恒挂载）；若目标已聚焦则不重复 `return_focus`。`confirm` 在 `count==0`/非 `Ready` 时恒不写（API 层早退）。
- 弹窗以 `role("dialog")`（非破坏性维护，不宣称删除用户数据；与 Rename 一致，非 Remove 的 `alertdialog`），默认焦点 Cancel；overlay 经官方 stack 捕获焦点；切 server 由 `close_stale_dialog`、mode off 由 `clear_disabled_state` 以 `close_dialog_without_focus` 关闭（旧 scope 目标不聚焦），零数据/存储副作用。

#### 文案与 i18n 键（产品/UX 决策）
- 仅新增 `rune.registry.maintenance.*` 键到 `crates/opencode-i18n/locales/rune/en.json` 与 `zh.json`（其余 locale、`zht.json`、`official/*` 零 diff）；读取用 `t!`/`plural!`，组件内无硬编码产品句。精确键值见 `11-UI-SPEC.md` `## Copywriting Contract`。
- 文案原则: 动作/标题用 "Clean unused fold entries" / "清理未使用的折叠记录"（非危险、与 Remove workspace 明确区分）；计数行用 plural 键说明待清理 N 个；说明段写明「移除不再匹配任何已保存工作区记录的折叠记录，不删除工作区行、文件夹、会话、标题、顺序或移除历史」；确认按钮 `Remove unused fold entries` / `移除未使用的折叠记录`（明确动词+名词，非危险 Danger 红）；0 孤立的禁用原因 `No orphaned fold entries to clean` / `没有可清理的孤立折叠记录`；未就绪原因说明加载完成后可清理。

#### Story variant 11 与验证纪律
- `Workspaces/Registry` 末尾追加 `("Orphan maintenance", 11)`（`VARIANTS[0..=10]` 与现有 `KEYS` 字节不变）；新增未占用触发键 `'j'`，标签 `Run orphan maintenance scenarios`，每个新 trigger 首行做 variant 守卫；现有 `r`/`a,d,x,t,b,g,u,n,f,h,m,q,o,e,s,c,l,y,v,p,w,i` 不改绑。
- variant 11 种子（中性路径）: 可见 `alpha`（保留 `alpha` 键）、已移除 `beta`（`removedAt: 30`，保留 `beta` 键，证明 Definition A）、不可用可见行 `unav`（`expanded` key 保留，通过 `seed_availability_for_fixture` 置 `Unavailable`）与跨平台 pre-`registrable` 原始记录（POSIX 平台 raw 含合法 `D:/work/win-entry`、Win32 平台 raw 含合法 `/work/posix-entry`，被当前平台 `registrable` 在模型 decode 丢弃但保护键保留其 `expanded` key）、真孤立 `gamma` 键、`""` 键、无记录 `relative/path` 键。展示调用真实 feature 维护 API 前后 `entries`/`scrollTop` 字符串字节等价、保留 vs 移除键列表、二跑 `changed=false`、普通 `remove` `t`/`b`/`g`/`x`/重复 `x` 在孤立键存在时仍字节等价 no-op，以及真实 sidebar 预览（footer 入口可见/禁用态与一张 0 可见行预览）和真实 `maintenance_card` 内联预览（open/cancel/confirm 经真实 feature 函数）；全部显式标 `persists()==false` 与 model/Story only。
- 行预算: 主 Story 当前 702/720（余量 18），`v11.rs` 当前 450/520（余量 70）；planner 须先用仅空白/换行合并且证明 variants 7..10 的 `--tree`/readout 等价的方式压缩现有 `v11.rs`（再到主 Story 如必要），再紧凑加入 variant 11 helpers；`v11.rs <= 520`、主 Story `<= 720`、所有 touched `.rs` `<= 760` target（`<= 800` hard）；不跑 `cargo fmt`/`rustfmt` 于 Story 两文件；新 `thread_local!` 在 `reset(s)` 清理。
- 流程/证据纪律沿用项目硬规则: 全局 `AGENTS.md` 禁止 `git add`/`git commit`（记录 `commits: 0`，所有产物留工作树）；`packages/desktop` 零自动化测试（无 `#[test]`/`#[cfg(test)]`/test 文件/mock，不跑 `cargo test`/`bun test`）；验证用 `cargo build -p opencode-desktop`、feature clippy `-D warnings`、`pwsh scripts/web.ps1 -Check`、`pwsh scripts/guardrails.ps1` 14/14、手动只读 untracked `.rs` 检查；Story 与隔离真机合成观测分开标注，human UIA/主题/RTL/对话框行保持 `pending (manual/human-attended)`，不升级证据类别。

#### Locked Requirements Carried Forward (no re-ask)
- `DC-20` Definition A、`DC-10` 专用 `Phase::Ready` 单写门、`DC-21` 零孤儿入口恒挂载禁用并给原因、`DC-01` Locked ADR `remove`、`ORM-01`..`ORM-09`、`04-IN-01` 清理要求均已在 `REQUIREMENTS.md` 与 `PROJECT.md` 锁定。
- Phase 7 的 `DialogState` 穷尽 helper / candidate no-op 模式、Phase 8 `row_open`/不可用行/`ScopeState` 仅内存扩展、Phase 9 footer/留白与 Story append-only 模式、Phase 10 零 git/零测试/证据分级均继续适用。

#### Decided autonomously
- [保护集存储] Q: "pre-`registrable` 保护集放哪里、何时重建？" → Selected: "存 `ScopeState` 内存字段并在 `install`/`hydrate_scope` 每次从原始 `Value` 同步重建，执行时与 live `entries` 键取并集" — 纯内存内部字段，不改存储格式、`PartialEq` 或公开协议，移除/调整仅影响本 crate。
- [纯模型方法] Q: "孤立判定与移除的纯方法签名怎么定？" → Selected: "`model.rs` 内共享单谓词的 `orphan_expanded_count(&self, protected: &BTreeSet<String>) -> usize` 与 `remove_orphan_expanded_keys(&mut self, protected: &BTreeSet<String>) -> usize`，返回计数 0 即 no-op" — 纯函数本地实现，clippy/Story 可即时验证，不影响持久化结构。
- [就绪判定只读 helper] Q: "UI 如何判定当前 scope 可执行维护？" → Selected: "在 `maintenance.rs` 提供只读 `maintenance_ready(host)`/当前活动 scope 孤立计数读取，视图只读 `host.registry()` 判断 `Phase::Ready` 与 mode on，不触碰 `registry_mut()`" — 只读查询，可随时改名/拆分。
- [模型方法版本清理] Q: "`version` 字段/`with_scroll_top`/`entry_for_key` 如何清理？" → Selected: "全仓零调用 `rg` 后删除私有 `version` 字段、getter 与 decode 局部，`to_json` 保留常量 `\"version\": DOCUMENT_VERSION`；同时删除零调用 `with_scroll_top`/`entry_for_key`/重复 `project::is_visible_row`/无意义 binding" — 内部死代码清理，JSON 输出不变，可逆。
- [overlay/模块命名] Q: "overlay id 与模块命名怎么定？" → Selected: "单字 `maintenance.rs` + `MAINTAIN_OVERLAY_ID = \"dialog.workspace_registry.maintain_expanded\"`；overlay `.above(REMOVE_OVERLAY_ID)`" — 内部常量/模块命名，仅本 crate 与适配器一处引用。
- [Story 触发键与压缩] Q: "variant 11 用哪个未占用键、如何处理极紧行预算？" → Selected: "键 `'j'`，标签 `Run orphan maintenance scenarios`；先做仅空白/换行合并且以 variants 7..10 `--tree`/readout 等价证明，再加 variant 11 紧凑 helpers" — Story 本地 helper 与格式整理，不改变生产行为或已有变体输出。

### the agent's Discretion
- 用户已明确将所有灰区（含产品/UX 偏好）委托给 agent 按最优工程判断决定（不提问）；上述区域决策与 Decided autonomously 均视为锁定上下文，后续 planner/executor 应执行，除非发现源码事实冲突并在 SUMMARY 记录原因。
- 精确的 `maintenance.rs` 内部函数命名/返回结构（如 ready 只读 helper 的签名、是否提供 active-scope 便利包装）、`raw_protected` 字段名及纯 helper 放置位置、Story variant 11 具体读数行格式/场景顺序与压缩量，留给 planner/executor 按现有模块风格定稿；行为边界由本 CONTEXT 与 UI-SPEC 锁定。
- Story 内是否再展示一张 0 可见行 sidebar 预览（需要临时替换 doc 再恢复）或仅用纯 count/readout 证明，由 planner 在不破坏 `persists()==false` 与安全键约束下选择。

### Deferred Ideas (OUT OF SCOPE)
- Phase 12：`BootedDirty` / Web Phase 4 / `HostPlatform` 有界评估（`DC-15`/`DC-27`）、三类/多标签分层验收与 human-attended 清单、单 owner 簿记对账（`04-IN-01` disposition 收尾、`ACC-*`）。
- 无新增越界需求；讨论未产生独立维护之外的新能力（不新增行菜单项、Settings 入口、批量撤销或自动清理）。
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| ORM-01 | Orphan `expanded` cleanup exists only as an explicit independent maintenance operation; never merged into `remove`/`remove_in`/`confirm_remove`/Remove dialog | Keep `actions.rs` untouched; new `maintenance.rs` only; `model::remove` (`model.rs:269-290`) untouched. Verified `remove_in` is the only remove path (`actions.rs:134-137`) and `confirm_remove` calls it (`actions.rs:599-600`). |
| ORM-02 | Definition A protection: pre-`registrable` raw `from_json`-valid record keys (visible, removed, cross-platform) plus live `entries` keys; `""`/unmatched relative keys orphan; records never deleted | Add `model::raw_protected_keys(&Value, HostPlatform)` reusing private `WorkspaceEntry::from_json` (`model.rs:22-43`) before `registrable` filter (`model.rs:114-125`); capture in `ScopeState.raw_protected` at all `from_json_for` decode points (`lib.rs:76-80`, `lib.rs:132-136`, `lib.rs:174-178`); union with live doc entries keys in `maintenance.rs`. |
| ORM-03 | Cleanup removes only orphan `expanded` keys, returns changed/removed count (0 => no-op); all entry fields, `removedAt`, `scrollTop`, doc `version`, non-orphan keys byte-equivalent | Pure `orphan_expanded_count` / `remove_orphan_expanded_keys` in `model.rs` using `expanded.retain`; never touch `entries`/`scroll_top`; `to_json` keeps `"version": DOCUMENT_VERSION` (`model.rs:160-167`). Verified `expanded` map only stores true keys (`model.rs:133-146`, `387-396`). |
| ORM-04 | Ordinary `remove` Locked ADR semantics byte-for-byte unchanged, including with orphan keys present | `model::remove` (`model.rs:269-290`) untouched; Story variant 11 remove matrix must call explicit directories (see Pitfalls: main Story `x` removes first visible, not repeated alpha). |
| ORM-05 | Dedicated `Phase::Ready` write gate: mode-off/non-current/non-Ready early 0; 0 orphans before `registry_mut()`; single `registry_mut()` rechecks Ready, no `sync_scroll`; single write only when `changed && Ready && persists()`; `persists()==false` memory only; no `notReady` Toast | Implement `clean_orphan_expanded(host, scope, generation)` in new `maintenance.rs`: `is_current` (`actions.rs:293-297`) -> read-only `Phase::Ready` + count -> early return if 0 -> one `registry_mut()` block -> `persists` read before borrow; only `storage_write_json` outside block. Verified `Phase` variants `state.rs:19-28`, `storage_key` `host.rs:185-194`. |
| ORM-06 | Only active scope document/orphans changed; other scopes untouched; mode off zero storage reads/writes | Capture `scope: &ServerScope` parameter and use it throughout; never iterate `state.scopes`; `is_current` includes `registry_enabled()` and active-scope equality (`actions.rs:293-297`); `registry_enabled` checked first in count/clean/open. |
| ORM-07 | Persistent feature footer entry inside list area reachable at 0 visible rows and with rows/unavailable; focusable/activatable with focus ring, semantic role/label, en/zh copy; N=0 visible disabled with reason; disabled when not Ready; shows count; opens dialog directly | Append `maintenance_row` in `view::sidebar` after `if visible.is_empty() { ... } else { ... }` (`view.rs:81-159`); mirror `add_folder_row` (`view.rs:231-265`) and `empty_state` (`view.rs:202-229`); `aria_disabled(true)` + opacity + `not_allowed`; `ic::RESET` exists at pinned Rune `icons.rs:94`. |
| ORM-08 | From 0 orphans no interaction triggers dialog/write; when N>0 activation opens confirmation showing N and removes exactly N only on Confirm | Dual guards: view `on_press` closure rechecks `disabled`/`maintenance_ready`/`orphan_expanded_count > 0`; API `open_maintenance_dialog` also checks `is_current` + Ready + count>0; `confirm_maintenance` routes through `clean_orphan_expanded` early-return gates. |
| ORM-09 | Confirmation dialog uses official DialogSize preset + semantic tokens; en/zh copy states N and non-deletion; default focus Cancel; Cancel/Escape/outside-click/Enter-on-Cancel zero change; Confirm single cleanup write, closes, moves focus to surviving target; overlay traps focus, cleans up on server switch/mode off, zero side effects on dismiss | `dialog.rs` new `maintenance_view`/`maintenance_card` mirroring `remove_view` (`dialog.rs:100-176`); `DialogState::MaintainExpanded` extends all exhaustive helpers (`state.rs:118-170`); `confirm_maintenance` mirrors `confirm_remove` (`actions.rs:572-621`); `cancel_dialog` (`actions.rs:522-540`) already restores `return_focus`; adapter registers third overlay `.above(REMOVE_OVERLAY_ID)` (`apps/desktop/src/workspace/registry.rs:583-616`). |
</phase_requirements>

# Phase 11: 独立孤立 expanded 维护 API 与 UI 入口 - Research

**Researched:** 2027-01-02
**Domain:** `packages/desktop` Rust/Rune desktop feature (`opencode-feature-workspace-registry`), Story fixture and i18n
**Confidence:** HIGH (source-verified against current working tree; no external library research required)

## Summary

Phase 11 has no unknown third-party surface: everything is a small, local extension of the existing `opencode-feature-workspace-registry` crate, its adapter overlay registration, two i18n locale files, and Story variant 11. The locked contracts (`11-CONTEXT.md`, `11-UI-SPEC.md`) match the existing code seams almost one-to-one: `model.rs` pure methods, `ScopeState` memory-only state, `DialogState` exhaustive helpers from Phase 7, `cancel_dialog`/`confirm_remove` lifecycle, `view.rs` footer rows, `dialog.rs` modal cards, and the Story variant machinery.

Two source facts materially change the plan's task list relative to the prose shorthand in `CONTEXT.md`/`ROADMAP.md`:

1. **`entry_for_key` is NOT zero-caller and must NOT be deleted.** `add_open.rs` (Phase 10) calls it at 4 sites: `add_open.rs:243`, `:284`, `:431`, `:576`. The 04-IN-01 cleanup is therefore `with_scroll_top`, `version()` getter + private `version` field + decode local (zero callers), `project::is_visible_row` (zero callers), and the meaningless `let _ = s;` in `view.rs:232`. `entry_for_key` stays.
2. **The UI-SPEC cross-platform sample key `D:/work/win-entry` is not what `directory_key` produces on POSIX.** `normalize_posix` does not rewrite backslashes; raw `D:\work\win-entry` produces key `D:\work\win-entry` on Darwin/Linux. The Story fixture must compute every `expanded` key with `directory_key(raw, platform)` instead of hardcoding the sample string, or the cross-platform protection sample will be misclassified as an orphan.

The current working tree is the Phase 10 final tree (HEAD `1d67a967cb51bc663fc967067221d5e117628f5b`, Phase 10 changes uncommitted, `add_open.rs` untracked, no staged files). All line numbers below were measured in that tree. Verification on this macOS checkout cannot run `pwsh` (not installed); use the bash/Node equivalents already established in Phase 10 (`bash scripts/guardrails.sh` 14/14; `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts`) and record the adaptation honestly.

**Primary recommendation:** Implement in three waves — (A) pure model + `ScopeState.raw_protected` + `maintenance.rs` API + `DialogState::MaintainExpanded`/overlay (feature + adapter); (B) footer row + dialog card + en/zh keys; (C) v11 compaction/equivalent proof then Story variant 11; finish with build/clippy/guardrails/web-check/manual-untracked/`rg` verification, zero git mutations, and no automated tests.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Orphan predicate + pure removal | Feature model (`model.rs`) | — | `WorkspaceEntry::from_json`, `expanded` map, `to_json`, `remove` all live in `model.rs`; pure methods are clippy/Story-testable without host/storage. |
| Pre-`registrable` protection set | Feature state (`state.rs` `ScopeState`) + decode points (`lib.rs`) | Model helper (`raw_protected_keys`) | Only decode sites see raw `Value` before `registrable`; memory-only `ScopeState` field keeps it out of `WorkspaceRegistry`/`PartialEq`/`to_json`. |
| Maintenance write gate / API | Feature `maintenance.rs` | `actions.rs` helpers (`is_current`, `close_dialog_without_focus`) | Dedicated `Phase::Ready` gate must not reuse `apply_change` (`actions.rs:184-262`) which emits `notReady` Toast / `sync_scroll` / `BootedDirty`. |
| Dialog state + lifecycle | Feature `state.rs` + `actions.rs` cancel/close helpers | Adapter overlay registration | Phase 7 exhaustive helpers (`state.rs:118-170`) already drive `cancel_dialog`, `close_stale_dialog`, `clear_disabled_state`; extending variant automatically participates. |
| Footer entry | Feature view (`view.rs`) | i18n locale catalogs | Feature owns list content (`registry-list-content`); official sidebar chrome untouched. |
| Confirmation dialog UI | Feature dialog (`dialog.rs`) | `opencode-ui` widgets | Reuse `sized_modal`/`dialog_window`/`DialogSize::Normal`/`Fit::Content`; non-destructive `role("dialog")`, `Contrast` Confirm. |
| Overlay hosting | Desktop adapter (`apps/desktop/src/workspace/registry.rs`) | — | Feature cannot register kernel overlays; adapter registers third overlay gated by `registry_mode`. |
| Story observation | Desktop Story (`stories/shell/workspace_registry.rs` + `v11.rs`) | Feature pure APIs | Append-only variant 11, `persists()==false` fixture only; no assertions, no network, no real storage. |

## Standard Stack

### Core (all existing; zero new dependencies)
| Library / Crate | Version / Rev | Purpose | Why Standard |
|-----------------|---------------|---------|--------------|
| `opencode-feature-workspace-registry` | workspace member (`version = "0.0.1"`) | Feature model, state, view, dialog, maintenance | Existing feature boundary; new single-word `maintenance.rs` lives here. |
| `opencode_ui` | `0.0.1` | `Pal`, `kit`, `FocusExt`, `widgets::{button, not_allowed, sized_modal, dialog_window, DialogSize, Fit, BODY}`, `dialog::TITLE`, `widgets::not_allowed` | Approved manual design system; all tokens/prefabs already used by Rename/Remove. |
| `rune` (pinned `anomalyco/rune` rev `591bc516d500b169855c176a50eab40f38c11dec`) | pinned git rev | `El`/`Tx`/`Cx`, `aria_disabled`, `press_on_return`, `append_control_description`, `focus_inset`, `return_focus`, `modal_tx` | Pinned upstream; no Rune edits allowed. |
| `rune_kit` | pinned via Rune | `ButtonVariant::{Ghost, Contrast}` | Same as Rename/Remove dialogs; no new variants. |
| `rune_theme_opencode::icons` | pinned via Rune | `ic::RESET` (16×16, `icons.rs:94`) | Already in pinned Rune; UI-SPEC locks this as the only new icon constant for this phase (no new icon definitions). |
| `opencode_i18n` | workspace member | `t!`, `plural!`, `plural_key!`, CLDR catalogs | Required for all product copy; `plural!` reads `.one`/`.other` from `en.json`, `.other` from `zh.json`. |
| `serde_json` | existing via feature | Fixture `Value`, `to_json`, byte-equivalence strings | No new dependency. |

### Supporting
| Library | Purpose | When to Use |
|---------|---------|-------------|
| `Right`-none (no new crates) | — | Any proposed new crate is out of scope (`Cargo.toml`/`Cargo.lock` zero diff). |
| Node/Bun test-free observation scripts (external temp only) | Story output checks/digests | Follow Phase 10 pattern: scripts live only under approved external temp, deleted afterward; nothing committed. |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| New `maintenance.rs` API | Reuse `apply_change` | Forbidden by `DC-10`: `apply_change` emits `notReady` Toast on persisted pre-hydration, calls `sync_scroll`, and accepts `Booted`/`BootedDirty` writes; would violate single-write/Ready-only gate. |
| `ScopeState.raw_protected: BTreeSet<String>` | Recompute from `doc` only | Would lose cross-platform records dropped by `registrable` at decode and removed-record keys are only in raw before filtering; violates Definition A. |
| `Locale` key under existing `rune.registry.*` | New namespace / Settings entry | UI-SPEC locks only `rune.registry.maintenance.*` and forbids Settings/official chrome entry. |

### Installation
No installs. **Do not** modify `Cargo.toml` / `Cargo.lock` or add dependencies.

## Package Legitimacy Audit
Not applicable — no external packages are installed in this phase. All code depends on existing workspace crates, pinned Rune, and existing `opencode-ui` / `opencode-i18n`. No registry lookup is required.

## Verified Source Facts

> Read in this session from the current working tree (Phase 10 final tree); line ranges are as on disk now.

### Feature model (`packages/desktop/features/workspace-registry/src/model.rs`, 407 lines)
- `WorkspaceEntry::from_json(value: &Value) -> Option<Self>` is private and validates directory/non-NUL/title/order/createdAt, with tolerant `removedAt` (`model.rs:22-43`). Quote:
  ```rust
  fn from_json(value: &Value) -> Option<Self> {
      let directory = value.get("directory")?.as_str()?.to_owned();
      if directory.trim().is_empty() || directory.contains('\0') { return None; }
      let title = value.get("title")?.as_str()?.to_owned();
      let order = value.get("order")?.as_f64().filter(|v| v.is_finite())?;
      let created_at = value.get("createdAt")?.as_f64().filter(|v| v.is_finite())?;
      let removed_at = value.get("removedAt").and_then(Value::as_f64).filter(|v| v.is_finite());
      Some(Self { directory, title, order, created_at, removed_at })
  }
  ```
- `WorkspaceRegistry` fields (`model.rs:68-75`): `entries: Vec<WorkspaceEntry>`, `scroll_top: f64`, `expanded: BTreeMap<String, bool>`, `version: String`. Quote:
  ```rust
  pub struct WorkspaceRegistry {
      entries: Vec<WorkspaceEntry>,
      scroll_top: f64,
      /// Row fold state by `directory_key`; only `true` means expanded.
      expanded: BTreeMap<String, bool>,
      /// Version marker decoded from, or written into, the persisted document.
      version: String,
  }
  ```
- `decode` iterates raw `entries`, calls `WorkspaceEntry::from_json`, then `if let Some(platform) = platform { if !registrable(&entry.directory, platform) { continue; } ... }` (`model.rs:102-127`). **This is the exact pre-`registrable` capture point** but the helper should be separate (`raw_protected_keys`) so `from_json_for` behavior stays unchanged.
- `expanded` decode keeps only `value.as_bool() == Some(true)` and normalizes keys via `directory_key(key, platform)` when platform is `Some` (`model.rs:133-146`).
- `decode` reads `version` (`model.rs:147-151`); `to_json` hardcodes `"version": DOCUMENT_VERSION` (`model.rs:160-167`). Quote `to_json`:
  ```rust
  pub fn to_json(&self) -> Value {
      json!({
          "version": DOCUMENT_VERSION,
          "entries": self.entries.iter().map(WorkspaceEntry::to_json).collect::<Vec<_>>(),
          "scrollTop": self.scroll_top,
          "expanded": self.expanded.iter().filter(|(_, expanded)| **expanded).collect::<BTreeMap<_, _>>(),
      })
  }
  ```
- `with_scroll_top` (`model.rs:169-175`): zero callers in repo; delete. `version(&self) -> &str` (`model.rs:176-179`): zero callers; delete getter + private field + `Default` init + decode local (see cleanup below). `entry_for_key` (`model.rs:213-218`): **4 active callers in `add_open.rs`** (`:243`, `:284`, `:431`, `:576`); must keep. `remove` (`model.rs:269-290`) Locked ADR semantics: `!registrable` false; find visible record; else false; set `removed_at`; `self.expanded.remove(&key)`; returns true. Quote:
  ```rust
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
- `set_expanded` (`model.rs:387-396`) inserts only `true` and removes on false. `visible()` sorts visible by order/createdAt/directory (`model.rs:185-203`).

### Workspace registry state (`state.rs`, 531 lines)
- `Phase` (`state.rs:19-28`) quote:
  ```rust
  pub(crate) enum Phase {
      Waiting,
      /// Hydrated from the boot packet; storage is not ready yet and writes are still suppressed.
      Booted(WorkspaceRegistry),
      /// Changed by the user while booted; the change is kept and written once after storage is
      /// ready without clobbering the live edit.
      BootedDirty(WorkspaceRegistry),
      /// Reconciled with fully ready storage; per-scope writes are allowed when `persists()`.
      Ready(WorkspaceRegistry),
  }
  ```
- `ScopeState` fields (`state.rs:46-58`) quote:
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
  }
  ```
  `ScopeState::new(phase)` is the single constructor (`state.rs:60-76`), sets `generation: 1`, `scroll: RefCell::new(ScrollState::new(saved))`, etc. Add `raw_protected: BTreeSet<String>` here (empty initialization); `BTreeSet` import must be added to line 2 (`use std::collections::{BTreeMap, HashMap, HashSet};`).
- `DialogState` (`state.rs:97-116`) variants `Closed`, `Rename { scope, generation, directory, original, editor, return_focus }`, `Remove { scope, generation, directory, title, return_focus }`. Exhaustive helpers `scope`, `generation`, `return_focus`, `overlay_id`, `is_open`, `rename_edit`, `rename_edit_mut` at `state.rs:118-170` — all must add `MaintainExpanded` arm (no `_` catch-all).
- `State::rename_dialog_open` / `remove_dialog_open` (`state.rs:414-420`) compare `dialog.overlay_id()` to constants; add `maintenance_dialog_open` same pattern.
- `State::scope_generation` is **`pub(crate)`** (`state.rs:398-400`): `pub(crate) fn scope_generation(&self, scope: &ServerScope) -> Option<u64>`. Story in `apps/desktop` cannot call it (see Pitfalls / Story integration).
- `State` has no `PartialEq`; `ScopeState` has no `PartialEq`; `WorkspaceRegistry` does derive `PartialEq` (`model.rs:67`), so `raw_protected` must live on `ScopeState`, never on `WorkspaceRegistry`.

### Feature entry points / wiring (`lib.rs`, 592 lines)
- Overlay constants at `lib.rs:68-70`: `RENAME_OVERLAY_ID = "dialog.workspace_registry.rename"`, `REMOVE_OVERLAY_ID = "dialog.workspace_registry.remove"`; add `MAINTAIN_OVERLAY_ID = "dialog.workspace_registry.maintain_expanded"` here.
- Module declaration/export area `lib.rs:22-54`: `mod add_open; mod availability; mod scroll; mod waterline;` and `pub use ...`. Add `mod maintenance;` + `pub use maintenance::{...};` and add `raw_protected_keys` to `pub use model::{...}` (or path via `crate::model`). `pub use state::{State, has_expanded_rows, has_visible_time_rows};` currently doesn't export `DialogState` (not needed outside crate).
- `install` (`lib.rs:76-80`) quote:
  ```rust
  pub fn install(host: &mut dyn WorkspaceRegistryHost, scope: ServerScope, value: &Value) {
      let doc = WorkspaceRegistry::from_json_for(value, host.host_platform());
      let state = host.registry_mut();
      state.scopes.insert(scope, ScopeState::new(Phase::Ready(doc)));
  }
  ```
  Must compute `raw_protected_keys(value, platform)` here and set on the new `ScopeState` before insert. Note `install` replaces the whole scope state (generation resets to 1).
- `hydrate_scope` (`lib.rs:82-213`) has exactly two raw decode points for persistent scopes:
  - ready path `lib.rs:132-136`: `let raw = host.storage_read_json(STORAGE_NAMESPACE, &key); let doc = raw.as_ref().map(|value| WorkspaceRegistry::from_json_for(value, host.host_platform())).unwrap_or_default();` then in block at `lib.rs:140-161`, sets `scope_state.phase = Phase::Ready(doc);`.
  - boot path `lib.rs:174-178`: same `raw`/`doc` shape, then `scope_state.phase = Phase::Booted(doc);` at `lib.rs:189`.
  - non-persistent path (`lib.rs:84-93`) inserts `Phase::Ready(WorkspaceRegistry::default())` with no raw value → empty `raw_protected`; `phase_tag == 2` BootedDirty→Ready promotion (`lib.rs:109-130`) must keep existing `raw_protected` from boot decode.
- `clear_disabled_state` (`lib.rs:257-340`) closes open dialog via `close_dialog_without_focus` (uses exhaustive `dialog.overlay_id()`), `close_stale_dialog` (`lib.rs:245-252`) uses `dialog.scope()`; both automatically cover `MaintainExpanded` once helpers updated. No per-variant edits needed in `lib.rs` beyond helper extension.
- `add_open::poll` checks `state.dialog.is_open()` (`add_open.rs:442`, `:585`) and `focus.rs` checks `matches!(host.registry().dialog, DialogState::Closed)` (`focus.rs:338`, `:438`); new variant counts as open automatically.

### Feature actions (`actions.rs`, 738 lines; MUST NOT be modified by Phase 11)
- `is_current` (`actions.rs:293-297`) quote:
  ```rust
  pub(crate) fn is_current(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64) -> bool {
      host.registry_enabled()
          && host.active_scope() == *scope
          && host.registry().scope_generation(scope).is_some_and(|current| current == generation)
  }
  ```
- `close_dialog_without_focus` (`actions.rs:514-520`) clears dialog state and calls `host.on_overlay_closed(overlay_id)`.
- `cancel_dialog` (`actions.rs:522-540`) clones dialog, validates `dialog.scope()`/`generation()` with `is_current`, takes `return_focus`, clears, closes overlay, and calls `tx.return_focus(target, tx.focus_visible())` iff `tx.focused() != Some(target.as_str())`. Quote:
  ```rust
  pub fn cancel_dialog(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
      let dialog = host.registry().dialog.clone();
      let Some(overlay_id) = dialog.overlay_id() else { return; };
      let target = match (dialog.scope(), dialog.generation()) {
          (Some(scope), Some(generation)) if is_current(host, scope, generation) => dialog.return_focus(),
          _ => None,
      };
      clear_dialog_state(host);
      host.on_overlay_closed(overlay_id);
      if let Some(target) = target && tx.focused() != Some(target.as_str()) {
          tx.return_focus(target, tx.focus_visible());
      }
  }
  ```
- `confirm_remove` (`actions.rs:572-621`) order: extract `DialogState::Remove`; `!is_current` → close without focus + return; compute fallback index; `close_dialog_without_focus(host)`; `remove_in(...)`; compute target (visible row header via `crate::view::workspace_header_key` or `"registry-add-folder-empty"`); return_focus if not already focused. Mirror this order for `confirm_maintenance`.
- `apply_change`/`commit_candidate` (`actions.rs:184-262`) not to be reused: `apply_change` calls `reject_until_hydrated` (Toast), `candidate.set_scroll_top(machine_saved)`, and `commit_candidate` handles `Booted`/`BootedDirty`; this is the trap `DC-10` forbids.
- `open_remove_dialog` (`actions.rs:479-501`) pattern: `is_current` guard, set `host.registry_mut().dialog`, then `host.on_overlay_opened(REMOVE_OVERLAY_ID, None)` (comment explains no overlay-stack focus restore).

### Feature view (`view.rs`, 624 lines)
- `sidebar` builds `content` at `view.rs:81`: `col().key("registry-list-content").w_full().gap(ROW_GAP).pb(10.0)`; `if visible.is_empty()` at `:82-84` adds `empty_state`, `else` at `:85-159` adds rows then `content = content.child(add_folder_row::<H>(s, p));` at `:158`. Add maintenance footer after the `if/else` block (around `:160`), inside `content`, so it is mounted in both branches.
- `empty_state` (`view.rs:202-229`) renders `registry-empty`, `text(t!("rune.registry.empty.title"))`, `text(t!("rune.registry.empty.description"))`, and Add button key `registry-add-folder-empty` (`button(t!("rune.registry.addFolder"), ButtonVariant::Neutral)`).
- `add_folder_row` (`view.rs:231-265`) quote geometry:
  ```rust
  fn add_folder_row<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El {
      let _ = s;
      row().key("registry-add-folder-row").role("button")
          .label_static(t!("rune.registry.addFolder"))
          .focusable(true).press_on_return()
          .w_full().h(ROW_H).px(8.0).gap(8.0).center_y().radius(6.0)
          .focus_inset(p).hover(p.hover).press(p.pressed)
          ... .mt(6.0)
  }
  ```
  `ROW_H` = 28.0 (`view.rs:25`). Note `let _ = s;` at `view.rs:232` is the meaningless binding from 04-IN-01; replacing param with `_s` and removing this line is the minimal cleanup.
- `workspace_header_key(directory_key: &str)` is `pub(crate)` at `view.rs:43-45`, returns `format!("registry-row-workspace:{directory_key}")` via `row_elem_key`.
- `focus_order` (`view.rs:497-521`) includes visible workspace headers, open-row rendered sessions, and Show more; footer row must NOT be added (per CONTEXT).
- `view.rs` imports at lines 5-22: `opencode_i18n::t` imported, `opencode_ui::focus::FocusExt`, `opencode_ui::palette::{Pal, kit}`, `rune::{..., el, icon, row, text}`, `ic`; for the maintenance row use fully-qualified `opencode_i18n::plural!` and `opencode_ui::widgets::not_allowed` (as `view.rs:459` already does for quick-new) to avoid import churn, or add imports carefully.

### Feature dialog (`dialog.rs`, 176 lines)
- Imports `opencode_i18n::t`, `opencode_ui::dialog::TITLE`, `opencode_ui::palette::{Elevate as _, Pal, kit}`, `opencode_ui::widgets::{BODY, DialogSize, Fit, button, danger_surface, dialog_window, sized_modal}`, `rune::{Cx, El, Tx, col, row, spacer, text}`, `rune_kit::{ButtonVariant, TextInput}`, `use crate::{cancel_dialog, confirm_remove, submit_rename};` (`dialog.rs:3-14`).
- `remove_view` (`dialog.rs:100-176`) is the direct analog: `let DialogState::Remove { title, .. } = &s.registry().dialog else { return Vec::new(); };`; Cancel `.autofocus()`; card `col().key(...).role("alertdialog").label_static(...).described_by(...).radius(6.0).fill(p.layer1).elevate(p.overlay).clip_soft(0.0).modal_tx(true, cancel)`; header `col().w_full().padding(16.0).gap(4.0)`; footer `row().w_full().padding(16.0).gap(8.0).child(spacer()).child(cancel).child(confirm)`; `sized_modal("registry-remove-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), card)`.
- `dialog.rs` line count 176; new maintenance card/view roughly +80 lines still far under 760.

### Adapter (`apps/desktop/src/workspace/registry.rs`, 634 lines)
- `mod probe;` at line 27; imports at lines 11-17:
  ```rust
  use opencode_feature_workspace_registry::dialog::{remove_view, rename_view};
  use opencode_feature_workspace_registry::{
      AddOpenFetchCompletion, AddOpenFetchRequest, AddOpenIntent, ContextMenuPick, HostPlatform,
      OpenTabInfo, OpenTabKind, ProbeBatch, ProbeCompletion, RegistrySession,
      RegistryStatusCandidates, REMOVE_OVERLAY_ID, RENAME_OVERLAY_ID, SessionEvent,
      State as RegistryState, WorkspaceRegistryHost,
  };
  ```
  Add `maintenance_view` to the `dialog::{...}` import and `MAINTAIN_OVERLAY_ID` to root import list.
- Overlay registrations at lines 586-616 register Rename then Remove with `.above(RENAME_OVERLAY_ID)`. Add third registration after Remove:
  ```rust
  builder.register_overlay(
      OverlayRegistration::<App>::new(MAINTAIN_OVERLAY_ID)
          .with_is_open(|s| registry_mode(s) && s.kernel.slots.get(&WORKSPACE_REGISTRY).maintenance_dialog_open())
          .with_render(crate::overlays::layer::ACTION_DIALOG, |s, cx| {
              let p = &crate::palette::pal(s.dark(cx));
              maintenance_view(s, p, cx)
          })
          .above(REMOVE_OVERLAY_ID)
          .with_dismiss(|s, tx| opencode_feature_workspace_registry::cancel_dialog(s, tx)),
  );
  ```
- `registry_mode(s)` (`registry.rs:45-47`) checks `s.settings.new_navigation.mode == NavMode::Registry`.
- `WORKSPACE_REGISTRY: Slot<RegistryState>` at line 29; `RegistryFeature::register` lines 583-633. `add_close` registration at line 620 only `probe::close_window`; do not add another close hook.
- Adapter line count 634; +~14 lines fine.

### i18n (`crates/opencode-i18n/locales/rune/en.json`, `zh.json`)
- `en.json` `rune.registry.*` block is lines 895-923; exact insertion target from `11-UI-SPEC.md`: after `"rune.registry.remove.description": ...` (line 917) before `"rune.registry.notReady.title"` (line 918). `zh.json` block lines 620-646; after `"rune.registry.remove.description"` (line 641) before `"rune.registry.notReady.title"` (line 642).
- Existing plural example: `en.json:906-907` `"rune.registry.showMore.one"` / `"rune.registry.showMore.other"`; `zh.json:631` only `"rune.registry.showMore.other"`. `plural!` macro (`crates/opencode-i18n/src/lib.rs:83-96`) uses `PluralKey::named(PLURALS, key)`; `PLURALS` is generated from en.json plural stems (build.rs uses `rune_i18n::codegen::generate`); `t!` (`lib.rs:63-71`) compile-time `key!`.
- `tables-check.mjs` validates every non-en rune locale key exists in en.json (`enSet.has`) or is a valid plural sibling of an en plural stem; non-en locales are not required to contain every en key (coverage metric only). So `zh.json` may contain only `.other` for both new plural bases; en must contain `.one` and `.other`.
- Exact copy for the 10 en keys + 8 zh keys is locked in `11-UI-SPEC.md` lines 161-172; do not vary values.

### Story (`stories/shell/workspace_registry.rs`, 702 lines; `v11.rs`, 450 lines)
- Main Story `VARIANTS` lines 18-30 ends `("Add auto-open", 10),`; append `("Orphan maintenance", 11),` (+1 line).
- `KEYS` lines 48-188 ends `Trigger::key('i', "Step add-open scenarios", |s, _| v11::advance_add_open(s)),`; append `Trigger::key('j', "Run orphan maintenance scenarios", |s, _| v11::advance_maintenance(s)),` (+1 line). Used chars verified: replay `r` plus `a,d,x,t,b,g,u,n,f,h,m,q,o,e,s,c,l,y,v,p,w,i`; `'j'` unused.
- `reset` match arm line 344: `7 | 8 | 9 | 10 => v11::fixture_value(s),` — extend `| 11`. After `install(s, scope, &value);` line 348, seed calls lines 349-351:
  ```rust
  if *s.fixture_run.variant == 8 { v11::seed_fixture(s); }
  if *s.fixture_run.variant == 9 { v11::seed_fixture9(s); }
  if *s.fixture_run.variant == 10 { v11::seed_fixture10(s); }
  ```
  add variant 11 seed line (+1, or merge with line 351 on same line to save one). `view` panel gate line 550:
  ```rust
  if *s.fixture_run.variant == 7 || *s.fixture_run.variant == 8 || *s.fixture_run.variant == 9 || *s.fixture_run.variant == 10 {
      root = root.child(v11::panel(s, p));
  }
  ```
  add `|| *s.fixture_run.variant == 11` (same line, +0). `reset` calls `v11::reset(s)` at line 227. `Evidence` line 554 stays byte-identical. Import block lines 5-11 already has `HostPlatform, WorkspaceRegistry, directory_key, install, normalize_directory, registrable, time, ...`; new variant helpers go in v11.rs.
- Story main line count: 702 + ~3 = ~705 (cap 720).
- `v11.rs` line structure: imports one line `v11.rs:5`; `thread_local!` block lines 7-22 (7 statics + doc comments); `PREVIEW_OFFSETS` line 24; `fixture_value` lines 26-32 with dispatch `if variant == 10 { ... } if 9 ... if 8 ...` at 27-29; `reset` line 34 (`reset8(); reset9(); reset10();`); `advance` line 36; `panel` lines 38-50 dispatch 10/9/8 at 39-41; variant 8 helpers lines 136-207; variant 9 lines 208-280; variant 10 lines 281-450 (including `panel10` 438-450). `v11.rs` total 450 lines, 17 blank lines, max line length 1115 (already dense). All new variant 11 `thread_local!` must be reset in `v11::reset`.
- `v11.rs` currently has direct `WorkspaceRegistry::from_json_for` calls at `:310` and `:391` (variant 10 pure traces); new pure variant 11 trace can follow this pattern.
- Variant 11 fixture must be installed through `install(s, scope, &value)` (main reset does this) so `raw_protected` is built from raw JSON. `seed_fixture` for availability must run after `install`; existing variant 8 `seed_fixture` calls `let _ = opencode_feature_workspace_registry::prepare(s, 0.0);` before `seed_availability_for_fixture` (`v11.rs:140`); variant 9 also calls `prepare` (`:216`). Follow this order for variant 11 (`prepare` → `seed_availability_for_fixture` with `RowAvailability::Unavailable` for `unav` key).
- `seed_availability_for_fixture` signature verified `availability.rs:493`: `pub fn seed_availability_for_fixture(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, rows: Vec<(String, RowAvailability)>) -> bool`.

### Current measured line counts (2027-01-02 working tree)
| File | Lines | Cap / target |
|------|-------|--------------|
| `features/workspace-registry/src/model.rs` | 407 | <=760 / <=800 |
| `state.rs` | 531 | <=760 / <=800 |
| `lib.rs` | 592 | <=760 / <=800 |
| `actions.rs` | 738 | untouched by this phase |
| `view.rs` | 624 | <=760 / <=800 |
| `dialog.rs` | 176 | <=760 / <=800 |
| `project.rs` | 57 | <=760 / <=800 |
| `add_open.rs` (untracked) | 752 | unchanged, <=760 / <=800 |
| `availability.rs` | 520 | unchanged |
| `sessions.rs` | 581 | unchanged |
| `apps/desktop/src/workspace/registry.rs` | 634 | <=760 / <=800 |
| `stories/shell/workspace_registry.rs` | 702 | **<=720 hard** |
| `stories/shell/workspace_registry/v11.rs` | 450 | **<=520 hard** |

### Environment verified now
- `cargo` 1.99.1 (`rust-toolchain.toml` channel `1.99.1`), homebrew `bun` 1.3.14, `/Users/kerong/.local/bin/node` v26.7.0; `rustup target list --toolchain 1.99.1 --installed` includes `aarch64-apple-darwin` and `wasm32-unknown-unknown`; `~/.rustup/toolchains/1.99.1-aarch64-apple-darwin/lib/rustlib/wasm32-unknown-unknown` exists.
- **`pwsh` is NOT installed** (`command -v pwsh` empty; no `powershell`). `bash scripts/guardrails.sh` runs all 14 checks and currently prints `guardrails: ok (14/14 passed in 0.3s)`. `bun scripts/web-clock.ts` prints `web clock: 2093 files in 60 crates, no std::time::Instant or SystemTime::now`.
- `scripts/web.ps1 -Check` equivalent (per Phase 10 precedent, `10-04-SUMMARY.md:139-145`): `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` plus `bun scripts/web-clock.ts`. Run from `packages/desktop`; never root `--manifest-path`.
- `git diff --cached --name-only` is empty; HEAD is `1d67a967cb51bc663fc967067221d5e117628f5b`; working tree has 11 modified Phase 10 files plus untracked `features/workspace-registry/src/add_open.rs` and Phase 10/11 planning files.

</phase_requirements>

## Architecture Patterns

### System Architecture Diagram

```
Raw stored JSON Value (per scope; storage_read_json / Story install)
        │
        ├─► WorkspaceRegistry::from_json_for(value, platform)       [decode; registrable filter]
        │       └─► Phase::Ready(doc) / Booted(doc) in ScopeState
        └─► raw_protected_keys(value, platform)                     [NEW pure model fn, pre-registrable]
                └─► ScopeState.raw_protected: BTreeSet<String>     [memory only, not in doc/PartialEq/to_json]

Sidebar render (view::sidebar, H: &H)
    ├─ reads host.registry() read-only:
    │    maintenance_ready(host, scope)  ── Phase::Ready + registry_enabled
    │    orphan_expanded_count(host, scope) ── raw_protected ∪ live entries keys
    │      → doc.orphan_expanded_count(&protected)  [pure]
    └─ appends footer row key=registry-maintain-expanded
         ├─ N>0 && Ready: enabled; press → open_maintenance_dialog(host, scope, gen, Some(entry), tx)
         ├─ N=0 / not Ready: aria_disabled + opacity(0.6) + not_allowed; press guard returns
         └─ mode off: sidebar not rendered; zero storage reads/writes

open_maintenance_dialog ── is_current && maintenance_ready && count>0
        └─ registry_mut().dialog = DialogState::MaintainExpanded { scope, generation, return_focus }
        └─ on_overlay_opened(MAINTAIN_OVERLAY_ID, None)

Overlay (adapter registry.rs, ACTION_DIALOG, .above(REMOVE_OVERLAY_ID), gate=registry_mode(s))
    └─ dialog::maintenance_view(s,p,cx) ── sized_modal(Normal, Fit::Content, maintenance_card)
          card reads live count from active/dialog scope; Cancel .autofocus()
          ├─ Cancel / Escape / outside / Enter-on-Cancel → cancel_dialog → restore return_focus
          └─ Confirm → confirm_maintenance
                 ├─ close_dialog_without_focus
                 ├─ clean_orphan_expanded(host, scope, generation)
                 │     ├─ is_current(registry_enabled + active scope + generation) else 0
                 │     ├─ read-only Ready check + count; count==0 → return 0 BEFORE registry_mut()
                 │     ├─ single registry_mut(): recheck Ready → remove_orphan_expanded_keys(protected)
                 │     ├─ if persists && removed>0: to_json once → write out of borrow block
                 │     └─ persists()==false: memory doc updated, no write
                 └─ focus first visible workspace header, else registry-add-folder-empty, else return_focus
```

### Recommended Project Structure (only these files change/add)
```
packages/desktop/
├── features/workspace-registry/src/
│   ├── maintenance.rs          # NEW single-word module: gates, read-only helpers, open/confirm dialog APIs
│   ├── model.rs                # raw_protected_keys, orphan count/remove; delete with_scroll_top/version/...
│   ├── state.rs                # ScopeState.raw_protected; DialogState::MaintainExpanded; State::maintenance_dialog_open
│   ├── lib.rs                  # decode sites populate raw_protected; mod/re-export; MAINTAIN_OVERLAY_ID
│   ├── view.rs                 # footer maintenance row in registry-list-content (outside empty branch)
│   ├── dialog.rs               # maintenance_view + maintenance_card
│   └── project.rs              # delete unused is_visible_row
├── apps/desktop/src/workspace/registry.rs   # third overlay registration
├── apps/desktop/src/stories/shell/
│   ├── workspace_registry.rs   # append variant 11 + key 'j' + dispatch/seed/panel gate
│   └── workspace_registry/v11.rs            # variant 11 helpers (compact first; <=520)
└── crates/opencode-i18n/locales/rune/{en,zh}.json  # new rune.registry.maintenance.* keys
```
Not touched: `actions.rs`, `add_open.rs`, `availability.rs`, `sessions.rs`, `session_cache.rs`, `focus.rs`, `scroll.rs`, `waterline.rs`, `path.rs`, `host.rs`, `probe.rs`, `stories/mod.rs`, `stories/order.rs`, `Cargo.toml`/`Cargo.lock`.

### Pattern 1: Pure model methods + pre-registrable key capture (`model.rs`)
**What:** `raw_protected_keys(value: &Value, platform: HostPlatform) -> BTreeSet<String>` iterates `value["entries"]` with `WorkspaceEntry::from_json` **before** `registrable`, maps `directory_key(&entry.directory, platform)`, drops empty keys. `WorkspaceRegistry::orphan_expanded_count(&self, protected: &BTreeSet<String>) -> usize` and `remove_orphan_expanded_keys(&mut self, protected: &BTreeSet<String>) -> usize` share one private predicate (`key.is_empty() || !protected.contains(key)`). `remove_orphan_expanded_keys` uses `self.expanded.retain(|key, _| !orphan(key, protected))` and returns before/after length difference (0 means no state change).
**When to use:** Always for orphan classification/removal; UI counts, dialog count line, confirm removal, and Story readouts must call the same predicate.
**Skeleton:**
```rust
pub fn raw_protected_keys(value: &Value, platform: HostPlatform) -> BTreeSet<String> {
    value
        .get("entries")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|raw| WorkspaceEntry::from_json(raw))
        .map(|entry| directory_key(&entry.directory, platform))
        .filter(|key| !key.is_empty())
        .collect()
}

pub fn orphan_expanded_count(&self, protected: &BTreeSet<String>) -> usize {
    self.expanded.keys().filter(|key| is_orphan_key(key, protected)).count()
}

pub fn remove_orphan_expanded_keys(&mut self, protected: &BTreeSet<String>) -> usize {
    let before = self.expanded.len();
    self.expanded.retain(|key, _| !is_orphan_key(key, protected));
    before - self.expanded.len()
}

fn is_orphan_key(key: &str, protected: &BTreeSet<String>) -> bool {
    key.is_empty() || !protected.contains(key)
}
```
**Forbidden:** `to_json` round-trip enumeration; `for key in expanded { entry_for_key(key) }` (O(K×E) and IN-01 bans that helper's removal rationale); using `doc.entries()`/`visible()` alone as the protection set; adding protection data to `WorkspaceRegistry`/`to_json`/`PartialEq`.

### Pattern 2: Memory-only protection capture in `ScopeState` + decode rebuild (`lib.rs`, `state.rs`)
**What:** Add `pub(crate) raw_protected: BTreeSet<String>` to `ScopeState`; initialize `BTreeSet::new()` in `ScopeState::new`. In `install` and the two persistent decode branches of `hydrate_scope`, compute `raw_protected_keys(value, platform)` from the same raw `Value` passed to `from_json_for` and assign it to the scope state.
**When to use:** Only at those three decode points (`lib.rs:77`, `lib.rs:135`, `lib.rs:177`); no per-action sync; `register` keys are covered at execution by the live `entries` union.
**Trap:** `install` replaces `ScopeState`, so set `raw_protected` on the new state before `insert`; `hydrate_scope` `phase_tag == 2` (`BootedDirty → Ready`) preserves whatever boot decode captured; the `!persists()` branch has no raw `Value` (empty set) and `phase_tag == 0 && !exists` inserts `Waiting` (empty until later ready/boot decode continues).
**Skeleton (`install`):**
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
`hydrate_scope` ready/boot branches must compute `let platform = host.host_platform();` before `host.registry_mut()`, compute `raw_protected` from `raw.as_ref()`, and assign `scope_state.raw_protected = raw_protected;` near `scope_state.phase = Phase::Ready(doc)` / `Phase::Booted(doc)`.

### Pattern 3: Dedicated `Phase::Ready` maintenance API (`maintenance.rs`)
**What:** New single-word module with read-only helpers and the one write entry point. Exact internal helper names are planner discretion; recommended shape:
```rust
// pub crate-root re-exports (lib.rs)
pub const MAINTAIN_OVERLAY_ID: &str = "dialog.workspace_registry.maintain_expanded";

pub fn maintenance_ready(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> bool;
pub fn orphan_expanded_count(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> usize;
pub fn clean_orphan_expanded(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, generation: u64) -> usize;
pub fn open_maintenance_dialog(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    generation: u64,
    return_focus: Option<String>,
    _tx: &mut Tx,
);
pub fn confirm_maintenance(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx);
```
**Protected-set helper (private in `maintenance.rs`):**
```rust
fn protected_keys(scope_state: &ScopeState, doc: &WorkspaceRegistry, platform: HostPlatform) -> BTreeSet<String> {
    let mut protected = scope_state.raw_protected.clone();
    protected.extend(
        doc.entries()
            .iter()
            .map(|entry| directory_key(&entry.directory, platform))
            .filter(|key| !key.is_empty()),
    );
    protected
}
```
**Read-only helpers:**
- `maintenance_ready`: `host.registry_enabled()` and matched `state.scopes.get(scope)` with `matches!(ss.phase, Phase::Ready(_))`. Never calls `registry_mut()`.
- `orphan_expanded_count`: `if !host.registry_enabled() { return 0; }`; `state.scopes.get(scope)` -> `phase.document()` else 0; compute `protected_keys`; return `doc.orphan_expanded_count(&protected)`. Read-only, no storage, no slot bump. (No Ready requirement here per UI-SPEC; view gates on `maintenance_ready` for loading reason; `clean_orphan_expanded` requires Ready.)
**`clean_orphan_expanded` exact order (critical):**
1. `if !is_current(host, scope, generation) { return 0; }` (covers mode-off, wrong active scope, generation mismatch).
2. Read-only block (`host.registry()`, no mut): get scope state, require `Phase::Ready(_)` (else 0 — this includes Waiting/Booted/BootedDirty with no Toast and no mutation); get doc; compute `protected_keys`; `count = doc.orphan_expanded_count(&protected)`; `if count == 0 { return 0; }` **before any `registry_mut()`**.
3. `let persists = host.persists(); let platform = host.host_platform();` before taking a mutable borrow.
4. Single `host.registry_mut()` block:
   - `let Some(ss) = state.scopes.get_mut(scope) else { return 0; };`
   - recheck `matches!(ss.phase, Phase::Ready(_))` else 0;
   - clone `ss.raw_protected` before mutable borrow of `ss.phase` (or use disjoint field access if borrow checker accepts; cloning a small `BTreeSet` is safest and simple);
   - `let Some(doc) = ss.phase.document_mut() else { return 0; };`
   - extend protected with current live entries keys (new `register` keys protected);
   - `let removed = doc.remove_orphan_expanded_keys(&protected);`
   - **do not call `sync_scroll`; do not touch `scroll_top` or `scope_state.scroll`**;
   - `let write = if removed > 0 && persists { Some((storage_key(scope), doc.to_json())) } else { None };`
   - return `(removed, write)` out of the block (borrow ends).
5. Outside borrow: `if let Some((key, value)) = write { host.storage_write_json(STORAGE_NAMESPACE, &key, &value); }` — exactly once for captured `scope`.
6. Return `removed`. Never iterate `state.scopes`; never read/write other scopes' storage.
**`open_maintenance_dialog`:** `if !is_current(host, scope, generation) { return; } if !maintenance_ready(host, scope) { return; } if orphan_expanded_count(host, scope) == 0 { return; }` then set `host.registry_mut().dialog = DialogState::MaintainExpanded { scope: scope.clone(), generation, return_focus };` then `host.on_overlay_opened(MAINTAIN_OVERLAY_ID, None);` (do not pass focus to overlay stack — `cancel_dialog` validates scope/generation before restoring `return_focus`, mirroring `open_remove_dialog` comment at `actions.rs:498-500`).
**`confirm_maintenance`:** mirror `confirm_remove` order:
```rust
let DialogState::MaintainExpanded { scope, generation, return_focus } = host.registry().dialog.clone() else { return; };
if !is_current(host, &scope, generation) {
    close_dialog_without_focus(host);
    return;
}
close_dialog_without_focus(host);            // closes overlay; no focus restore yet
let _ = clean_orphan_expanded(host, &scope, generation);
let platform = host.host_platform();
let target = if is_current(host, &scope, generation) {
    match host.registry().get(&scope) {
        Some(doc) => doc
            .visible()
            .first()
            .map(|entry| crate::view::workspace_header_key(&directory_key(&entry.directory, platform)))
            .or_else(|| Some("registry-add-folder-empty".to_owned())),
        None => return_focus,
    }
} else {
    return_focus
};
if let Some(target) = target && tx.focused() != Some(target.as_str()) {
    tx.return_focus(target, tx.focus_visible());
}
```
Target semantics: first visible header when any visible rows exist; else `registry-add-folder-empty` (always mounted in empty state; maintenance never deletes rows); if no doc/current, fallback `return_focus`. Default Cancel/Escape/outside/Enter-on-Cancel go through the generic `cancel_dialog` (`actions.rs:522-540`), which already returns focus to `return_focus == Some("registry-maintain-expanded")`.

### Pattern 4: `DialogState::MaintainExpanded` exhaustive extension (`state.rs`, `lib.rs`)
**What:** Add variant `MaintainExpanded { scope: ServerScope, generation: u64, return_focus: Option<String> }` (no count stored). Update all 7 helpers (`state.rs:118-170`): `scope`, `generation`, `return_focus`, `overlay_id` -> `Some(crate::MAINTAIN_OVERLAY_ID)`, `is_open` -> true, `rename_edit`/`rename_edit_mut` -> None arm includes `Self::MaintainExpanded { .. }`. Add `pub fn maintenance_dialog_open(&self) -> bool { self.dialog.overlay_id() == Some(crate::MAINTAIN_OVERLAY_ID) }` next to `rename_dialog_open`/`remove_dialog_open` (`state.rs:414-420`).
**Why:** All existing lifecycle consumers (`close_stale_dialog` uses `dialog.scope()`, `cancel_dialog` uses `scope/generation/return_focus/overlay_id`, `clear_disabled_state`/`close_dialog_without_focus` use `is_open/overlay_id`, `add_open`/`focus` check `is_open`/`Closed`) automatically work without touching them. Never use `_` wildcard in the match arms (exhaustive intent locked by Phase 7).
**Overlay registration:** third registration in adapter after Remove, `.above(REMOVE_OVERLAY_ID)`, `ACTION_DIALOG`, `with_is_open(|s| registry_mode(s) && s.kernel.slots.get(&WORKSPACE_REGISTRY).maintenance_dialog_open())`, render `maintenance_view(s, p, cx)`, `.with_dismiss(|s, tx| cancel_dialog(s, tx))`.

### Pattern 5: Footer maintenance entry (`view.rs`)
**What:** Append a single `maintenance_row::<H>(s, p)` child to `content` after the `if visible.is_empty() { ... } else { ... }` block (`view.rs:81-160`), inside `registry-list-content` (scroller content, before `pb(10.0)`). Never inside the `visible.is_empty()` branch.
**Signature/inputs captured:** `scope = s.active_scope()`, `generation = s.registry().scope_generation(&scope).unwrap_or(0)` already computed at `view.rs:63,66`; gate label/reason/disabled from read-only `crate::maintenance::maintenance_ready(s, &scope)` and `crate::maintenance::orphan_expanded_count(s, &scope)`.
**Exact state matrix:**
- `ready = maintenance_ready(s,&scope)`, `count = if ready { orphan_expanded_count(s,&scope) } else { 0 }`, `disabled = !ready || count == 0`.
- `label`: if `ready && count > 0` -> `opencode_i18n::plural!("rune.registry.maintenance.actionCount", count)`; else `t!("rune.registry.maintenance.action").to_owned()`.
- `reason`: if `!ready` -> `t!("rune.registry.maintenance.loading").to_owned()`; else if `count == 0` -> `t!("rune.registry.maintenance.noOrphans").to_owned()`; else `opencode_i18n::plural!("rune.registry.maintenance.count", count)`.
- Build row mirroring `add_folder_row` (`view.rs:231-265`):
  ```rust
  row().key("registry-maintain-expanded").role("button")
      .label(label.clone())
      .help(reason.clone())
      .append_control_description(reason)
      .focusable(true).press_on_return()
      .w_full().h(28.0).shrink_by(0.0).px(8.0).gap(8.0).center_y().radius(6.0)
      .focus_inset(p).hover(p.hover).press(p.pressed)
      .on_press(move |s: &mut H, tx: &mut Tx| {
          if disabled { return; }
          if !crate::maintenance::maintenance_ready(s, &press_scope) { return; }
          if crate::maintenance::orphan_expanded_count(s, &press_scope) == 0 { return; }
          crate::maintenance::open_maintenance_dialog(
              s, &press_scope, press_generation,
              Some("registry-maintain-expanded".to_owned()), tx,
          );
          tx.instant();
      })
      .child(icon(&ic::RESET, 16.0).color(p.icon_muted).shrink_by(0.0))
      .child(text(label).font(opencode_ui::style::UI).color(p.muted).group_color(p.text)
          .grow(1.0).shrink().min_w(0.0).dir(rune::Direction::Auto).truncate_fade())
  ```
  If `disabled`, before wrapping with `opencode_ui::widgets::not_allowed(row, disabled)`, apply `.aria_disabled(true).opacity(0.6)` (conditional binding on the row). Use `.aria_disabled`, never `.disabled(true)` for this entry (keeps Tab focusability + focus ring; `.disabled(true)` removes focus per pinned Rune `properties.rs:460-484`). Do not add `.cursor(...)`/`.link`/`.selectable`; `not_allowed` supplies `Cursor::NotAllowed` (`widgets.rs:42-44`). Do not add to `focus_order` (`view.rs:497-521`). Note `add_folder_row` has `.mt(6.0)`; contract geometry list does not require mt; follow UI-SPEC geometry exactly (`h(28.0)` etc.) and content `gap(ROW_GAP)` handles spacing.
**Accessibility:** visible text == `.label` (label-in-name); `.help` + `.append_control_description` both expose count/reason; disabled announcement via `.aria_disabled(true)` while text remains readable; `ic::RESET` decorative with text.

### Pattern 6: Confirmation dialog card/view (`dialog.rs`)
**What:** `pub fn maintenance_card<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El` and `pub fn maintenance_view<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal, cx: &Cx<H>) -> Vec<El>`.
**Card structure (mirror `remove_view` while non-destructive):**
- Determine scope for live count: `let scope = s.registry().dialog.scope().cloned().unwrap_or_else(|| s.active_scope());` `let count = crate::maintenance::orphan_expanded_count(s, &scope);` (`DialogState::scope` returns `Option<&ServerScope>`; dialog in same crate). Compute `title = t!("rune.registry.maintenance.title")`, `description = t!("rune.registry.maintenance.description")`, `count_text = opencode_i18n::plural!("rune.registry.maintenance.count", count)`, `confirm_label = t!("rune.registry.maintenance.confirm")`.
- Root card:
  ```rust
  col().key("registry-maintain-dialog").role("dialog")
      .label_static(title).described_by("registry-maintain-desc")
      .radius(6.0).fill(p.layer1).elevate(p.overlay).clip_soft(0.0)
      .modal_tx(true, |s: &mut H, tx: &mut Tx| { cancel_dialog(s, tx); tx.instant(); })
  ```
- Header: `col().key("registry-maintain-header").w_full().padding(16.0).gap(4.0)` with `text(title).font(TITLE).color(p.text)` and `text(description).key("registry-maintain-desc").font(BODY).color(p.muted).wrap().w_full()`.
- Count line: `col().key("registry-maintain-body").w_full().px(16.0)` with `text(count_text).key("registry-maintain-count").font(BODY).color(p.text).wrap().w_full()`.
- Footer: `row().key("registry-maintain-footer").w_full().padding(16.0).gap(8.0).child(spacer())` + Cancel + Confirm.
  - Cancel: `button(t!("common.cancel"), ButtonVariant::Ghost).on_press(|s, tx| { cancel_dialog(s, tx); tx.instant(); }).build(&k).key("registry-maintain-cancel").autofocus()`.
  - Confirm: `opencode_ui::widgets::not_allowed(button(t!("rune.registry.maintenance.confirm"), ButtonVariant::Contrast).disabled(count == 0).on_press(|s, tx| { confirm_maintenance(s, tx); tx.instant(); }).build(&k).key("registry-maintain-confirm"), count == 0)`. No `danger_surface`, no `ButtonVariant::Danger`, no `p.danger`/`p.warning`.
- `maintenance_view`: `if !s.registry_enabled() { return Vec::new(); } if !matches!(&s.registry().dialog, DialogState::MaintainExpanded { .. }) { return Vec::new(); }` then `sized_modal("registry-maintain-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), maintenance_card(s, p))`. No custom width/height; `dialog-size.mjs` scans files containing `role("dialog")` for literal `w/h/max_* >= 380` — none of the new literals are >=380 (28, 16, 6, 4, 8). Note `dialog.rs` already contains `role("dialog")`, so any new large literal in this file would trip the guardrail.
- Story reuses `maintenance_card` directly (never a visual copy); inline container carries `col().key("registry-maintenance-dialog-preview").w_full().gap(8.0)` without its own `role("dialog")` (the card has the role).

### Pattern 7: Story variant 11 (`v11.rs` + main Story)
**What:** Append variant `11` `("Orphan maintenance", 11)` and key `'j'`. Main Story exact edits (net +3 to +4 lines, stays <=706):
1. `VARIANTS` append line after `("Add auto-open", 10),`.
2. `KEYS` append `Trigger::key('j', "Run orphan maintenance scenarios", |s, _| v11::advance_maintenance(s)),`.
3. `reset` variant match line 344 -> `7 | 8 | 9 | 10 | 11 => v11::fixture_value(s),`.
4. After line 348 `install`, add `if *s.fixture_run.variant == 11 { v11::seed_fixture11(s); }` (or merge with line 351 on one line to save a line; do not alter existing variant 8/9/10 behavior).
5. Panel gate line 550 add `|| *s.fixture_run.variant == 11`.
**v11.rs edits (helpers all stay in v11.rs; no sibling files):**
- Add `reset11();` into existing `reset` line 34 (single-line append saves a line); add thread-local step/notes reset there.
- `fixture_value` add `if *s.fixture_run.variant == 11 { return fixture11_value(s); }` as first dispatch line; `panel` add same dispatch.
- `fixture11_value(s)`: raw JSON with `"version": "workspace-registry.v1"`, `entries`:
  - `alpha` visible (`D:\work\alpha` / `/work/alpha`), order 0, createdAt 10;
  - `beta` removed (`.../beta`), order 1, createdAt 20, `"removedAt": 30`;
  - `unav` visible (`.../unav`), order 2, createdAt 30 (availability seeded Unavailable via `seed_availability_for_fixture`);
  - cross-platform raw record: on POSIX raw `"D:\\work\\win-entry"` (literal backslash; `from_json` valid, `registrable` false on Darwin/Linux); on Win32 raw `"/work/posix-entry"` (`from_json` valid, `registrable` false on Win32); order 3, createdAt 40; include it in `entries` raw so decode drops it but `raw_protected_keys` keeps its key.
  - `"scrollTop": 12` (non-zero).
  - `expanded` map: `alpha`, `beta`, `unav`, cross-platform key, `gamma` key (no record), `""`, `"relative/path"` all `true`. Build every key through `directory_key(dir, platform)` (including `""` and `"relative/path"`) — **do not hardcode `D:/work/win-entry`**; POSIX `directory_key("D:\\work\\win-entry", Darwin/Linux)` returns `"D:\\work\\win-entry"` (backslashes preserved). Use `(key_expr): true` in `json!`.
  - Expected count 3 (`gamma`, `""`, `"relative/path"`); retained 4 (`alpha`, `beta`, `unav`, cross-platform key); `visible()` has 2 rows (`alpha`, `unav`).
- `seed_fixture11(s)`: first line `if *s.fixture_run.variant != 11 { return; }`; `let scope = s.active_server_scope();`; `let _ = opencode_feature_workspace_registry::prepare(s, 0.0);`; compute `unav` key; `let _ = seed_availability_for_fixture(s, &scope, vec![(unav_key, RowAvailability::Unavailable)]);`; `reset11();`.
- `advance_maintenance(s)`: first line `if *s.fixture_run.variant != 11 { return; }`; cycle stage for live preview: stage 0 initial `N=3` closed dialog; stage 1 calls real `open_maintenance_dialog(s, &scope, generation, Some("registry-maintain-expanded".to_owned()), &mut tx)` (see generation pitfall below); stage 2 calls real `confirm_maintenance(s, &mut tx)` (count becomes 0, footer disabled, dialog closed); optionally stage 3 second `clean_orphan_expanded` returns 0 or reinstall fixture; use `let mut tx = rune::Tx::default();` for Story-driven calls. A separate cancel path can be shown in pure trace or via stage calling `cancel_dialog`.
- Pure trace helpers: construct a local `WorkspaceRegistry::from_json_for(&raw, platform)` + `let raw_protected = raw_protected_keys(&raw, platform)` + union with `doc.entries()` keys; show (1) retained vs orphan key lists; (2) cross-platform pre-registrable key retained even though `doc.entries()` lacks it; (3) `to_json` entries/scrollTop/version before vs after `remove_orphan_expanded_keys` byte-equivalent; (4) second run count 0 / removed 0 and JSON byte-equal; (5) ordinary `remove` matrix on a fresh copy: `remove(beta_dir,..)` false (already removed), `remove("",..)`/`remove("   ",..)`/`remove("relative/path",..)` false, `remove(gamma_dir,..)` false (no record, orphan gamma key stays), `remove(alpha_dir,..)` true (only alpha gets `removedAt`, only alpha expanded key removed, orphan keys gamma/""/relative remain), second `remove(alpha_dir,..)` false and byte-equivalent. **Use explicit directory arguments; do not rely on main Story trigger `'x'` twice** because after alpha is removed the first visible row is `unav`, so a second `'x'` would remove `unav` (not a no-op).
- `panel11(s,p)`: trace section `col().key("registry-maintenance-trace").w_full().gap(8.0).role("group").label("Orphan maintenance trace, model/Story fixture, persists() == false")` + title `"Orphan maintenance trace (model/Story evidence only)"` `p.text`; scenario rows `row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted))`; detail `p.faint`. Live preview section `col().key("registry-maintenance-live-preview").w_full().gap(8.0).role("group").label("Live in-memory maintenance fixture preview, persists() == false")` with readout `p.muted`, sidebar preview container `col().key("registry-maintenance-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))`, inline card container `col().key("registry-maintenance-dialog-preview").w_full().gap(8.0)` rendering `opencode_feature_workspace_registry::dialog::maintenance_card(s, p)` when the dialog is open (or per chosen initial-preview semantics), safety text `p.faint` exact string from `11-UI-SPEC.md:198`. Root `col().key("registry-maintenance-v11").w_full().gap(8.0).child(trace).child(preview)`.
**Compaction discipline:** v11.rs is 450/520 with 17 blank lines and multi-line helpers; compact existing variant 7-10 helpers by joining lines at whitespace/newline boundaries only (no token/string changes), prove token stream and variants 7..10 `--tree`/readout equivalence on the pre-feature tree, then add variant 11. Never `cargo fmt`/`rustfmt` Story files; never create sibling helper files.

### Pattern 8: `04-IN-01` cleanup exact edits
- `model.rs`:
  - delete `with_scroll_top` (`model.rs:169-175`);
  - delete `version(&self) -> &str` getter (`model.rs:176-179`), private `version: String` field (`model.rs:74`), `Default` assignment `version: DOCUMENT_VERSION.to_owned()` (`model.rs:83`), decode local `let version = value.get(...)...` (`model.rs:147-151`) and struct init `version,` (`model.rs:156`); keep `DOCUMENT_VERSION` const (`model.rs:10`) and `"version": DOCUMENT_VERSION` in `to_json` (`model.rs:162`).
  - **Keep** `entry_for_key` (`model.rs:213-218`) — active callers in `add_open.rs:243,284,431,576`.
  - remove maybe unused imports? `Map`, `Value`, `json`, `BTreeMap`, `BTreeSet`, `Ordering`, path imports all still used; `String` still used.
- `project.rs`: delete `pub fn is_visible_row` (`project.rs:15-21`); `group_for_directories` keeps its own inline filter (`project.rs:36-42`); imports `RegistrySession`, `HostPlatform`, `directory_key`, `ServerKey` still used.
- `view.rs`: `add_folder_row` signature `fn add_folder_row<H: WorkspaceRegistryHost + 'static>(s: &H, p: &Pal) -> El { let _ = s; ... }` (`view.rs:231-232`) -> rename param `_s` and delete `let _ = s;` (only call site is `view.rs:158`). This is the "meaningless binding".
- Verify with `rg` before/after: `with_scroll_top`, `\.version\(\)` in feature, `is_visible_row`, `allow\(dead_code\)` (zero); `entry_for_key` remains only in model + add_open callers.

### Anti-Patterns to Avoid
- **Computing protection from `doc.entries()`/`visible()` alone:** drops cross-platform raw records filtered by `registrable` and would delete their `expanded` keys; always union raw protected + live entries.
- **Adding protection state to `WorkspaceRegistry`/`to_json`/`PartialEq`:** violates storage byte-equivalence and memory-only requirement.
- **Calling `apply_change`/`commit_candidate` for maintenance:** triggers `notReady` Toast, `sync_scroll`, `BootedDirty` deferral, and `candidate.set_scroll_top`; `DC-10` explicitly forbids.
- **Calling `registry_mut()` to compute count:** would bump slot version on 0-orphan reads and every render; always compute read-only via `host.registry()`.
- **Putting maintenance entry inside `visible.is_empty()` branch or duplicating it:** must be one row after the if/else; 0-row empty state must still show it after `registry-add-folder-empty`.
- **Using `.disabled(true)` on footer entry:** removes keyboard focus/AT focusability; use `.aria_disabled(true)` + `.opacity(0.6)` + `not_allowed`; guard press handler and API.
- **Storing count in `DialogState::MaintainExpanded`:** stale count drifts after edits; recompute live from current doc each render.
- **Using `Danger`/`danger_surface`/`alertdialog`/`p.warning`/`p.danger` in maintenance UI:** non-destructive maintenance; use `Contrast`, `role("dialog")`, `p.text`/`p.muted`.
- **New cursor calls/link/selectable:** cursor-allow list has zero entries for feature/Story; `not_allowed` is only allowed disabled cursor wrapper.
- **Deleting `entry_for_key`:** active `add_open.rs` callers.
- **Reliance on trigger `'x'` twice for remove no-op matrix:** wrong row removed second time.
- **Running `cargo test`/adding tests or `git add`/`git commit`:** forbidden by repo/global rules.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Orphan removal map mutation | Custom index/scan of entries per key | `expanded.retain` with shared predicate in `model.rs` | O(K) vs O(K×E), single predicate prevents count/removal drift; no hidden fields. |
| Protection set reconstruction | Re-decode JSON or per-action sync | `raw_protected_keys` at existing decode points + `ScopeState` memory field | Only decode sites see raw pre-`registrable` records; avoids partial sync bugs. |
| Ready-gated single write | Reuse `apply_change`/`commit_candidate` | Dedicated `clean_orphan_expanded` in `maintenance.rs` | Avoids `notReady` Toast, `sync_scroll`, `BootedDirty`; guarantees 0-orphan early return before `registry_mut()`. |
| Dialog focus/dismiss lifecycle | New Escape layer/focus trap logic | Existing `DialogState` helpers + `sized_modal`/`modal_tx` + `cancel_dialog` + `on_overlay_opened` | Official overlay stack and Phase 7 exhaustive helpers already handle scope switch/mode off/focus return. |
| Dialog buttons/disabled cursor | Custom button markup or `.cursor(...)` | `opencode_ui::widgets::button` + `not_allowed` + `DialogSize` presets | Guardrails (`dialog-size`, `cursor-allow`) and design-system tokens; official geometry. |
| i18n pluralization | Manual `if N == 1` strings | `opencode_i18n::plural!` with en `.one`/`.other` + zh `.other` and `tables-check` catalog | CLDR correctness, compile-time key checks, catalog coverage check. |
| Footer focus styling/aria | Custom focus ring or `aria-disabled` markup | `FocusExt::focus_inset(p)`, `El::aria_disabled(true)`, `append_control_description` | Rune-native a11y semantics verified in pinned checkout. |
| Story variant plumbing | New Story module/file/order entry | Append-only `VARIANTS`/`KEYS` + existing `v11.rs` dispatch + `thread_local!` reset | `stories/order.rs` and `stories/mod.rs` must stay byte-identical; folder-shape/file budget rules. |

## Common Pitfalls

### P1 (high): Cross-platform protected record key must be computed, not hardcoded
**What goes wrong:** Copying the UI-SPEC sample key `D:/work/win-entry` into the expanded map while raw entry directory is `D:\work\win-entry`. On POSIX `normalize_posix` leaves backslashes untouched, so `directory_key("D:\\work\\win-entry", Darwin/Linux)` is `D:\work\win-entry`; `D:/work/win-entry` matches no raw record and becomes a 4th orphan, breaking expected count 3 and the pre-registrable protection proof. On Win32 `normalize_win32` converts slashes and uppercases the drive; raw `/work/posix-entry` remains `/work/posix-entry`.
**Why it happens:** UI-SPEC table is illustrative; `path.rs` normalization is platform-specific syntactic (`path.rs:46-96,132-196`).
**How to avoid:** Compute every fixture key via `directory_key(raw, platform)` (both `entries` and `expanded` keys); choose raw paths `D:\work\win-entry` (POSIX) / `/work/posix-entry` (Win32) and assert via readout that `doc.entries()` lacks the record while retained keys include its computed key.
**Warning signs:** variant 11 count shows 4 (or cross-platform key appears in removed orphan list) on macOS/Linux.

### P2 (high): `entry_for_key` has active callers; do not delete it
**What goes wrong:** Following stale wording ("zero-caller helpers") and deleting `model::entry_for_key` breaks `add_open.rs` compile at 4 sites (`:243`, `:284`, `:431`, `:576`).
**Why it happens:** Phase 10 added calls after the IN-01 list was written; CONTEXT says delete only after rg confirms zero callers.
**How to avoid:** Run `rg -n 'entry_for_key' packages/desktop`; keep the method. Cleanup scope is `with_scroll_top`, `version` getter/field/decode local, `project::is_visible_row`, and `view.rs:232 let _ = s;`. Record in SUMMARY that `entry_for_key` remains due to Phase 10 callers.

### P3 (high): Never reuse `apply_change`/`commit_candidate` for maintenance
**What goes wrong:** `apply_change` calls `reject_until_hydrated` (`notReady` Toast), clones + `candidate.set_scroll_top(machine_saved)` (`sync_scroll`-like mutation), and `commit_candidate` accepts `Booted`/`BootedDirty` deferred writes; 0-orphan calls still `registry_mut()` bump slot; violates `DC-10` and byte-equivalence of `scrollTop`.
**How to avoid:** Implement `clean_orphan_expanded` exactly as Pattern 3: read-only count before mut, single `registry_mut` block, `doc.remove_orphan_expanded_keys(&protected)`, no `sync_scroll`, no `apply_change` import/call, write only when `removed > 0 && persists` (persists read before borrow).

### P4 (high): `registry_mut()` on 0 orphans / non-Ready / render path
**What goes wrong:** `orphan_expanded_count` called from `view::sidebar` (every render) or `clean_orphan_expanded` on 0 orphans takes `&mut State` or bumps `WORKSPACE_REGISTRY` slot; violates zero slot bump and DBT-05 idle-churn rules.
**How to avoid:** Both count and ready helpers only take `host.registry()` (`&State`); `clean_orphan_expanded` computes count read-only and returns 0 before `registry_mut()`; `open_maintenance_dialog` only takes `registry_mut()` on the successful open path after guards.

### P5 (medium-high): Borrow conflict reading `persists()`/platform inside `registry_mut` block
**What goes wrong:** Calling `host.persists()` or `host.host_platform()` while `let state = host.registry_mut()` borrow is live fails to compile (host mutably borrowed). Also `ss.phase` mutable borrow + `ss.raw_protected` read can be avoided.
**How to avoid:** Read `platform` and `persists` before the block; clone `ss.raw_protected` before mutably borrowing `ss.phase.document_mut()`; calculate `(removed, write)` and return it out of the block; do `storage_write_json` after the block.

### P6 (high): Footer entry placement / disabled semantics / activation guards
**What goes wrong:** Adding maintenance row inside `add_folder_row`/`else` branch makes it unreachable at 0 visible rows; using `.disabled(true)` removes it from Tab/focus ring and violates `ORM-07`; forgetting per-press recheck relies only on visual state (assistive press dispatch may call handler).
**How to avoid:** Append after the `if visible.is_empty() ... else ...` block in `sidebar` (`view.rs:82-160`); build it outside both branches; disabled state uses `.aria_disabled(true)` + `.opacity(0.6)` + `not_allowed`; keep `.focusable(true).press_on_return()` and `.focus_inset(p)`; `on_press` closure captures `scope`/`generation` and rechecks `disabled`, `maintenance_ready`, `orphan_expanded_count > 0` before calling `open_maintenance_dialog`; API repeats the guards. Do not add to `focus_order`; do not add `.cursor`/`.link`/`.selectable`.

### P7 (medium-high): Dialog `role("dialog")` guardrail scans the whole file for >=380 sizing literals
**What goes wrong:** Any line in `dialog.rs` (which contains `role("dialog")`) with `.w(...)`/`.h(...)`/`.max_w(...)`/`.max_h(...)` >= 380 (regex `3[89][0-9]|[4-9][0-9]{2}|[0-9]{4,}`) fails `dialog-size.mjs`, even if unrelated to the dialog.
**How to avoid:** Rely on `sized_modal(..., DialogSize::Normal, Fit::Content, ...)`; no custom width/height constants in `dialog.rs`; Story preview `h(240.0)` is < 380 and safe; inline preview container must not add its own `role("dialog")`. Run `bash scripts/guardrails.sh` (includes dialog-size) before finishing.

### P8 (high): Story variants 7–10 baselines will legitimately change once the footer row is added
**What goes wrong:** Expecting Phase 10 SHA baseline for variants 7..10 to match after adding `registry-maintain-expanded` to `view::sidebar`; variants 7–10 embed `crate::registry::view(s, p)` in preview boxes, so their tree gains the new disabled footer row (N=0 in their fixtures). Variants 0–6 don't render sidebar preview and stay byte-identical.
**Why:** UI-SPEC 6.1 requires proving v11 compaction equivalence *before* adding variant 11 and states non-affected variants stay equivalent; the production footer is a new element.
**How to avoid:** Prove token-stream + variants 7..10 `--tree`/readout equivalence immediately after whitespace-only compaction (before production footer change); after footer addition, assert variants 0..6 baseline unchanged and account for ONLY the expected new footer row delta in 7..10 previews (and variant 11 new tree), documenting it honestly. Never modify `VARIANTS[0..=10]`/existing `KEYS` bytes.

### P9 (medium-high): Story cannot read `scope_generation` (pub(crate)) for `open_maintenance_dialog`
**What goes wrong:** `State::scope_generation` is `pub(crate)` (`state.rs:398-400`), but `open_maintenance_dialog` takes `generation: u64` and Story lives in `apps/desktop` (outside feature crate). Passing an arbitrary/wrong generation makes `is_current` false and the dialog never opens; compile error if directly calling `scope_generation`.
**How to avoid:** Planner chooses one: (a) expose a read-only feature helper (e.g., `pub fn maintenance_generation(host: &dyn WorkspaceRegistryHost, scope: &ServerScope) -> u64`, or widen `State::scope_generation` to `pub`), and use it in Story `advance_maintenance`; or (b) document/use fixture generation `1` immediately after `install` (ScopeState::new sets generation 1; reset installs new state) with a comment. Recommendation: add a tiny read-only maintenance/state accessor so Story exercises real captures and does not depend on a fixture constant. Keep view-side closure using the captured generation it already reads inside feature (`view.rs:66`).

### P10 (medium-high): Ordinary `remove` matrix via main Story `'x'` twice is wrong
**What goes wrong:** Trigger `'x'` removes the first visible row (`main Story:60-64`). In fixture 11 visible rows are `alpha` (order 0) and `unav` (order 2); a second `'x'` removes `unav`, not a repeated `alpha` no-op, so byte-equivalence expectation fails.
**How to avoid:** In variant 11 pure trace call `doc.remove(alpha_dir, platform, now)` twice with explicit directory (first true, second false byte-equal); also test `beta` (already removed), unregistrable `""`/`"   "`/`"relative/path"`, and `gamma` normalized no-record path (false, orphan gamma key stays). Keep main Story triggers unchanged.

### P11 (medium): `version` field removal changes `WorkspaceRegistry` PartialEq and decode
**What goes wrong:** Deleting private `version` field means `WorkspaceRegistry::decode` no longer records decoded version string; `PartialEq` no longer compares it (previously two same-content docs with different stored version strings compared unequal). Keep `to_json` literal `"version": DOCUMENT_VERSION` unchanged; `from_json` stays tolerant of missing/old/unknown version values (it simply ignores them).
**How to avoid:** Delete field, `Default` init, getter, decode local + struct field init; grep `\bversion\b` in feature to ensure only `DOCUMENT_VERSION`/JSON literal remain; run clippy `-D warnings` and feature check; never alter `to_json` key/value.

### P12 (high): Story line budgets and untracked-file guardrail blindness
**What goes wrong:** v11.rs 450/520 (only 70 spare; 17 blank lines + dense multi-line helpers) and main Story 702/720 (18 spare). New `maintenance.rs` is untracked, so `scripts/guardrails.sh` `git ls-files` checks (line cap, tests, wildcard, forbid unsafe, folder-shape) skip it; `git diff --cached` remains empty because no `git add`.
**How to avoid:** Compress v11 by whitespace/newline joins first (prove token stream and variants 7..10 equivalence); write variant 11 compactly; main Story net ≤+4 lines; never run `cargo fmt`/`rustfmt` on Story files; run the manual untracked `.rs` check (`PITFALLS.md:1396-1469` Node block) plus `rg` for `#[test]`, `cfg(test)`, `use crate::*`, `#[allow(dead_code)]`, `std::time::Instant`/`SystemTime`, and verify new file is single-word `maintenance.rs` (no `maintenance_*` siblings, folder-shape family safe).

### P13 (medium): Story fixture seeding order and availability overwrite
**What goes wrong:** Seeding availability before `prepare(s, 0.0)` can be cleared by first poll scope-change handling; observed in Phase 8 fix (`v11.rs:140` calls `prepare` before `seed_availability_for_fixture`). `fixture11_value` must go through `install(s, scope, &value)` so `raw_protected` is populated; constructing `WorkspaceRegistry` directly would bypass pre-`registrable` protection and hide the Definition A behavior.
**How to avoid:** `seed_fixture11` (guarded by variant != 11) calls `let _ = prepare(s, 0.0)` then `seed_availability_for_fixture` with `(unav_key, RowAvailability::Unavailable)`; reset thread locals in `reset11()` called from `v11::reset`.

### P14 (medium): `versions`/i18n catalog ordering and plural sibling check
**What goes wrong:** Adding non-en keys without en counterparts or using wrong plural base (`actionCount` vs `actionCount.one`) fails `tables-check`; editing other locale files or `zht.json` violates locked scope.
**How to avoid:** Add the exact 10 en keys and 8 zh keys at the specified insertion points (after `rune.registry.remove.description`, before `rune.registry.notReady.title`), valid JSON commas, UTF-8 no BOM; use `t!` for action/title/description/confirm/noOrphans/loading and `plural!` for `actionCount`/`count`; do not touch other locales; run `bash scripts/guardrails.sh` (tables-check).

### P15 (medium): Real-host evidence class limits and `persists()==false`
**What goes wrong:** Claiming Story fixture output as persistence evidence, or claiming human-attended UIA/theme/RTL results; Story stage holds focus (`StageHeld`), no real storage write occurs.
**How to avoid:** All Story readouts/labels explicitly say `persists() == false`, model/Story only, not real-host SQLite/localStorage evidence, not human-attended UI evidence; no assertions/panic/unwrap/expect in Story; never click quick-new/session rows; human UIA/theme/RTL/dialog rows stay `pending (manual/human-attended)`. Executor may run isolated real-host synthetic observations separately (single write/cancel zero change/restart/scope isolation) and label `Real-host — synthetic-attendance`; absent ones stay pending, never upgraded.

### P16 (low-medium): `hover_group_focus` and spacing ambiguity on footer
**What goes wrong:** UI-SPEC geometry lists `focus_inset(p).hover(p.hover).press(p.pressed)` and says `hover_group_focus()（如邻行一致）`; `add_folder_row` (`view.rs:231-265`) does not call `hover_group_focus` while `workspace_row`/Show more do. Adding `.mt(6.0)` (as `add_folder_row` does) is not in the UI-SPEC geometry line.
**How to avoid:** Follow the locked `CONTEXT.md:36` geometry exactly; omit `hover_group_focus` (mirror `add_folder_row`) unless UI verification requires; omit `.mt(6.0)` unless visual check demands it (content gap already separates; do not add non-4-multiple spacing literal beyond existing frozen row geometry). Keep `h(28.0)` etc.

## State of the Art
| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Cleanup merged into `remove` | Separate explicit maintenance API + UI entry; `remove` Locked ADR unchanged | v1.0 Locked ADR → v1.1 `DC-20`/`DC-10` | Maintenance cannot change `remove` behavior; new module/API/entry required. |
| `apply_change` generic write path | Dedicated `Phase::Ready` single-write gate for maintenance | Phase 7/Phase 10 (`DC-10`) | No Toast on pre-Ready, no `sync_scroll`, no `BootedDirty`; 0-orphan zero slot bump. |
| Protection from decoded `entries()` | pre-`registrable` raw key set ∪ live entries keys | Phase 11 `DC-20` Definition A | Cross-platform/removed record keys never falsely orphaned. |
| Generic disabled `.disabled(true)` | `.aria_disabled(true)` + opacity + `not_allowed` for focusable disabled entry | pinned Rune (`properties.rs:82-104`) + Phase 8/11 UI-SPEC | Keeps keyboard focus/AT focus announcement with reason; no cursor allowlist change. |
| Story line-cap escape via sibling helpers | Single `v11.rs` + whitespace-only compaction + equivalence proofs | Phases 8/9/10 | Supervises `<=520` v11, `<=720` main; append-only variants. |

**Deprecated/outdated:**
- Using `entry_for_key` for orphan classification (O(K×E)) and deleting it blindly: now Phase 10 uses it in `add_open.rs`; keep it.
- Reusing `apply_change` for maintenance: explicitly rejected in `DC-10`.
- Expecting UI-SPEC sample literal `D:/work/win-entry` to be the POSIX key: use `directory_key(raw, platform)` instead.
- Relying on `cargo fmt`/`rustfmt` for Story files: forbidden; use whitespace-only compaction with equivalence proof.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Implementation follows locked CONTEXT/UI-SPEC without re-litigating copy/geometry/keys; no user confirmation needed | All | Low — contracts are approved; deviations must be recorded in SUMMARY. |
| A2 | Internal `maintenance.rs` helper names/signatures (e.g., `maintenance_ready(host, scope)`, `clean_orphan_expanded`, `open_maintenance_dialog`, `confirm_maintenance`) are planner discretion; recommended shapes in Pattern 3 | Pattern 3 | Low — only feature/adapter/Story call these; behavior boundaries locked. |
| A3 | Add a read-only generation accessor (or use fixture generation 1 right after `install`) so Story can call `open_maintenance_dialog`; preferred is a small public helper | Pattern 7 / P9 | Medium — without it Story cannot open real dialog via API without hardcoding; planner must choose and record. |
| A4 | Variant 11 inline card preview is rendered when `maintenance_dialog_open()` is true (stage 1 via `'j'`), with default first frame showing trace + sidebar preview; UI-SPEC line 147/360 permits conditional/triggered preview | Pattern 7 | Low-medium — if harness expects card on first frame, initialize open state in seed or render card unconditionally in dedicated preview container (still production `maintenance_card`, parent container no `role("dialog")`). |
| A5 | `pwsh` unavailable on macOS is handled by bash/Node equivalents (`bash scripts/guardrails.sh`; wasm cargo check + `bun scripts/web-clock.ts`) as Phase 10 did; recorded as platform adaptation | Environment Availability | Low — matches Phase 10 accepted precedent; plan must include exact commands and honest labels. |
| A6 | Cross-platform fixture raw string on POSIX is `D:\work\win-entry` and key computed via `directory_key`; Win32 raw is `/work/posix-entry` | Pattern 7 / P1 | Medium — if planner copies `D:/work/win-entry`, count becomes 4; verify readout. |
| A7 | Footer uses `add_folder_row`-like geometry without `hover_group_focus`/`.mt(6.0)` unless visual check requires; no accent/danger tokens | Pattern 5 / P16 | Low — matches locked geometry; visual human gate remains pending. |
| A8 | Real-host synthetic observations (single write/cancel zero change/restart/scope/mode-off) may be attempted by executor like Phase 10; if blocked, record honestly and leave human-attended rows pending, never upgrade evidence class | P15 / Verification | Medium — acceptance evidence for `ACC-05` is Phase 12; Phase 11 must not claim unobserved persistence. |
| A9 | `WorkspaceRegistry::PartialEq` no longer compares decoded version after `version` field deletion; `to_json` JSON still emits `"version": "workspace-registry.v1"` | Pattern 8 / P11 | Low — no caller depends on version equality except hydrate compare where version differences were incidental; preserve JSON output. |
| A10 | `actions.rs`, `add_open.rs`, `availability.rs`, `sessions.rs`, `host.rs`, `path.rs`, `model::remove` stay byte-identical; only listed files change | Recommended Project Structure | Medium — any necessary fix in one of these must be justified and added to modified file list/SUMMARY. |

## Open Questions

None — all implementation questions are resolved from the current source tree and locked CONTEXT/UI-SPEC; items left to planner are explicitly discretionary (Pattern/Pitfalls/Assumptions). Real-host/human-attended observation rows are scheduled verification tasks, not open design questions, and must remain `pending (manual/human-attended)` until actually observed.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| `cargo` (pinned toolchain 1.99.1) | feature check/clippy, desktop check/build, wasm check | ✓ | 1.99.1 (`rust-toolchain.toml` channel `1.99.1`) | — |
| `rustup` wasm32 target | `web.ps1 -Check` equivalent | ✓ (under 1.99.1 toolchain) | `wasm32-unknown-unknown` | — |
| `bun` | web-clock check, guardrails/Story tooling | ✓ | 1.3.14 | Node 26.7.0 also present |
| `node` | guardrails JS checks, external temp scripts | ✓ | v26.7.0 | bun |
| `pwsh` / PowerShell | canonical `scripts/guardrails.ps1`, `scripts/web.ps1 -Check` | ✗ | — | `bash scripts/guardrails.sh` (14/14); `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts` (Phase 10 precedent) |
| `git` | read-only status/untracked inspection | ✓ | repo git | — |

**Missing dependencies with no fallback:**
- None (PowerShell commands have exact bash/Node equivalents confirmed by Phase 10 summary and current environment; `bash scripts/guardrails.sh` passes 14/14 now).

**Missing dependencies with fallback:**
- `pwsh` — use bash/Node equivalents above; record adaptation and never claim `pwsh` ran.

## Security Domain

> `.planning/config.json` contains only `workflow: { use_worktrees: false, nyquist_validation: false, ui_safety_gate: false }`; `security_enforcement` is not disabled, so this section is retained. Scope is pure client-side Rust feature/UI + local storage writes already owned by the feature; no new server/network surface.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | No new credentials/auth flow; existing host/storage APIs unchanged. |
| V3 Session Management | no | No session/auth state; generation/scope capture is local staleness guard only. |
| V4 Access Control | yes | `registry_enabled()` + `active_scope()` + `scope_generation` via `is_current` (`actions.rs:293-297`); maintenance only touches captured active scope; mode off early return; overlay gated by `registry_mode(s)`. |
| V5 Input Validation | yes | Directory validation reuses `WorkspaceEntry::from_json`/`normalize_directory`/`directory_key`/`registrable` (`model.rs:22-43`, `path.rs:46-97`); no new user string inputs; i18n keys compile-time checked (`t!`/`plural!`); Story uses fixed neutral paths. |
| V6 Cryptography | no | No new crypto/hash; no version/secret handling changes. |
| V7 Error Handling & Logging | yes | No panic/unwrap/expect; maintenance silently returns 0 / no Toast on preconditions; no path/URL logging; failure paths zero-write; Story has no assertions. |
| V8 Data Protection | yes | Maintenance only removes orphan `expanded` keys; `entries`/titles/order/removedAt/scrollTop/version preserved; `raw_protected` memory-only, not serialized/PartialEq; only active scope storage key written once. |
| V11 Business Logic | yes | Explicit orphan predicate + dedicated `Phase::Ready` single-write gate; 0-orphan early return before `registry_mut()`; `persists()==false` memory only; ordinary `remove` Locked ADR untouched; modal default Cancel/zero-side-effect dismissal. |
| V12 Files & Resources | yes (minimal) | No filesystem access; single bounded `storage_write_json` to captured scope key; no new background timers/threads/caches. |

### Known Threat Patterns for Rust desktop / Rune UI + local storage
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Stale scope/generation dialog or write after server switch/mode off | Tampering / Spoofing | `DialogState::MaintainExpanded` stores `scope`+`generation`; `is_current` in open/confirm/clean/cancel; `close_stale_dialog`/`clear_disabled_state` close without old-scope focus; overlay gate `registry_mode(s)`. |
| Cross-scope cleanup or double write | Tampering | Captured `scope` only; single `registry_mut()` block; `storage_write_json` once outside borrow only when `removed>0 && persists`; never iterate `scopes`; count read-only `host.registry()`. |
| Accidental deletion of live/removed/cross-platform records or expanded keys | Tampering / Data Loss | Definition A protected union (`raw_protected` + live entries); pure `expanded.retain`; `entries` never mutated; `to_json` byte-equivalence checked in Story. |
| Precondition bypass via disabled-looking footer (keyboard/programmatic) | Tampering / Repudiation | Dual guard: `aria_disabled` visual/AT + on_press recheck + API `is_current`/`Ready`/count>0; `clean` rechecks Ready inside `registry_mut`; `open_maintenance_dialog` refuses 0/non-Ready. |
| Toast/noise or storage write on 0-orphan/non-Ready/`persists()==false` | Repudiation / DoS | Count early return before `registry_mut()`; no `apply_change`; no `notReady` Toast; write gated by `persists()`; `persists()==false` updates memory only. |
| Non-destructive copy mistaken for destructive remove; default focus on Confirm | Spoofing / Repudiation | `role("dialog")` (not `alertdialog`), `Contrast` Confirm (no Danger/danger surface), default `.autofocus()` Cancel, Escape/outside/Cancel zero change, copy explicitly states no rows/folders/sessions/titles/order/history deletion. |
| New cursor/link/selectable or dialog size literals bypass guardrails | Tampering | Use `not_allowed` only, no `.cursor`/`.link`/`.selectable`; use `DialogSize::Normal`+`Fit::Content`; no >=380 literals in `dialog.rs`; run guardrails + cursor-allow. |
| New untracked `.rs` bypassing git-ls-files guardrails (line cap/tests/wildcard/unsafe/folder-shape) | Tampering | Single-word `maintenance.rs`, no `maintenance_*` siblings; manual read-only untracked check (`PITFALLS.md:1396-1469`), `rg` scans, verify `git diff --cached --name-only` empty; `#![forbid(unsafe_code)]` retained in feature `lib.rs`. |
| Story evidence over-claim / personal data leak | Repudiation / Info Disclosure | Explicit `persists()==false`/model-only labels; no quick-new/session click; neutral `D:\work\...`/`/work/...` paths; no personal paths/real ids/secrets; human-attended rows stay pending; external temp scripts deleted. |
| Dependency/core cross-boundary change | Tampering / Supply Chain | Zero new deps (`Cargo.toml`/`Cargo.lock` untouched); only `packages/desktop` feature/adapter/Story/i18n; pinned Rune unchanged; `struct App` fields unchanged; no `packages/core/protocol/server/schema/tui` edits. |

## Project Constraints (from AGENTS.md)

From repo root `AGENTS.md` and `packages/desktop/AGENTS.md` (applies to planning/execution):

- **Language/docs:** default Chinese responses; documentation UTF-8 without BOM. Keep final technical judgment with primary agent.
- **Minimal changes / scope:** change only required files; no unrelated cleanup/formatting/refactoring/renaming/optimization; read existing file before editing; no speculative hardening; no new tests; no new dependencies (`Cargo.toml`/`Cargo.lock` zero diff); do not touch `packages/core`/Protocol/Server/Schema/TUI, official Projects/Tabs/Sessions/HIST, pinned Rune, `requirement.md`/`requirement-v2.md`/reference images; no new `struct App` fields (use `StateSlots`/existing slots); no edits to `stories/order.rs`/`stories/shell/mod.rs`/exceptions/allowlists.
- **Git:** NEVER `git add` or `git commit` (also no branch mutations); `commits: 0`; all artifacts stay in working tree; verification read-only; keep `git diff --cached --name-only` empty.
- **Zero automated tests:** `packages/desktop` has no `#[test]`, `#[cfg(test)]`, `tests.rs`/`*_tests.rs`/`*_test.rs`/`tests/`, mocks/fuzzers/golden/snapshots/benches; do not run `cargo test`/`bun test`; verify via build, Story/fixture, real-host/manual observation.
- **Checks (cwd = `packages/desktop`; never pass `--manifest-path packages/desktop/Cargo.toml` from root; run serially):**
  - `cargo check -p opencode-feature-workspace-registry --offline`
  - `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` (zero diagnostics, zero `#[allow(dead_code)]`)
  - `cargo check -p opencode-desktop --offline`
  - `cargo build -p opencode-desktop --offline`
  - `bash scripts/guardrails.sh` → `guardrails: ok (14/14 passed ...)` (macOS equivalent of `pwsh scripts/guardrails.ps1`)
  - `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` + `bun scripts/web-clock.ts` (macOS equivalent of `pwsh scripts/web.ps1 -Check`; current toolchain has wasm32 target)
  - Manual read-only untracked `.rs` check (`PITFALLS.md:1396-1469` Node snippet) because new `maintenance.rs` is untracked and excluded by `git ls-files` guardrails; also `rg` for `std::time::(Instant|SystemTime)`, `#[test]`/`cfg(test)`, `#[allow(dead_code)]`.
- **Line budgets:** all touched `.rs` <=760 target, <=800 hard; main Story <=720; `v11.rs` <=520; do not run `cargo fmt`/`rustfmt` on Story two files; v11 compression whitespace/newline-only with token-stream and variants equivalence proof.
- **Rust/structure conventions:** `#![forbid(unsafe_code)]` in feature `lib.rs`; no aliased imports, no star imports, no type-position `import(...)`; prefer `const`, early returns over `else`; avoid `try`/`catch`, `any`; no `unwrap`/`expect`/`panic`/`assert`; explicit pure state machines for behavior with modes; validate unknown once at boundary; no single-use helper extraction unless meaningful; add comments only for non-obvious constraints.
- **Storage/state discipline:** `ScopeState` interior `RefCell`/memory fields not in `to_json`/`PartialEq`; single `registry_mut()` only on real visible/doc change; no per-frame `registry_mut`; never `try_get_mut_untracked` on `Slot::new()`; `persists()==false` fixtures never write storage.
- **wasm/clock:** no `std::time::Instant`/`SystemTime::now` in browser build (`web-clock`); use logical `now: f64`/`rune::time::Instant`; `core::time::Duration` allowed.
- **Performance/tracking:** `Tracked::untracked` for reading official sources; don't hash coarse large structures per frame; `struct App` <=94 effective fields (currently 93/94; no new fields).
- **Privacy/evidence:** no personal paths (`/Users/<name>`), real session IDs, credentials, `*.ts.net` (except `*.example.ts.net`); neutral `D:\work\...`/`/work/...` paths; evidence classes strictly separated `[Model/Story — persists()==false]`, `[Build/check]`, `[Code audit]`, `[Real-host — synthetic-attendance]`, `[Real-host — diagnostic-build synthetic-attendance]`, `[Real-host — human-attended]` with zero cross-class upgrades; human-attended rows stay `pending (manual/human-attended)`; temp scripts/artifacts in approved external temp and removed before finish.
- **Official parity/a11y/theme:** match shared conventions, don't copy official bugs; semantic theme tokens only (no hex/raw colors, no new token unless schema extended — none needed); TUI not affected; Rune `aria_disabled` semantics; no new icon definitions (reuse `ic::RESET`).

## Sources

### Primary (HIGH confidence — read/verified this session)
- `packages/desktop/features/workspace-registry/src/{model.rs,state.rs,lib.rs,actions.rs,view.rs,dialog.rs,project.rs,host.rs,path.rs,availability.rs}` (current working tree; quoted line ranges in Verified Source Facts)
- `packages/desktop/features/workspace-registry/src/add_open.rs` (untracked Phase 10 file; `entry_for_key` call sites `:243,:284,:431,:576`; 752 lines)
- `packages/desktop/apps/desktop/src/workspace/registry.rs` (adapter overlay registration `:583-633`, imports `:11-17`, `registry_mode` `:45-47`)
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` (702 lines) and `.../workspace_registry/v11.rs` (450 lines), `apps/desktop/src/stories/mod.rs` (`Trigger`/`Story`/variant handling), `apps/desktop/src/shell/app_state.rs` (`FixtureRun`)
- `packages/desktop/crates/opencode-i18n/locales/rune/{en.json,zh.json}` (`rune.registry.*` blocks and `showMore` plural precedent), `crates/opencode-i18n/src/lib.rs` (`t!`/`plural!`/`plural_key!` macros at `:63-116`), `crates/opencode-i18n/build.rs`
- `packages/desktop/crates/opencode-ui/src/{widgets.rs,dialog.rs}` (`not_allowed` `:42-44`, `sized_modal` `:190`, `DialogSize`, `Fit`), `scripts/guardrails/{dialog-size.mjs,tables-check.mjs,run.mjs}`, `scripts/{guardrails.sh,web.ps1,web-clock.ts}`
- Pinned Rune checkout `~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/591bc51`: `themes/opencode/src/icons.rs:64,94` (`FOLDER_ADD_LEFT`, `RESET`), `crates/rune-el/src/el/a11y/properties.rs:82-104,458-484` (`aria_disabled` vs `disabled`), `el/a11y/describe.rs:27` (`append_control_description`)
- `.planning/phases/11-expanded-api-ui/{11-CONTEXT.md,11-UI-SPEC.md}`, `.planning/REQUIREMENTS.md` (`ORM-01..09`, `DC-20/DC-10/DC-21/DC-01`), `.planning/ROADMAP.md` (Phase 11 + Cross-Phase Hard Guardrails), `.planning/STATE.md`, `.planning/phases/10-ui-06-driver/{10-PATTERNS.md,10-RESEARCH.md,10-04-SUMMARY.md}`, `.planning/research/PITFALLS.md:1396-1469`, `.planning/config.json`, repo root `AGENTS.md`, `packages/desktop/AGENTS.md`
- Tool measurements this session: `wc -l` line counts table; `rg` callers for `with_scroll_top`/`entry_for_key`/`version`/`is_visible_row`; `bash scripts/guardrails.sh` → `14/14 passed`; `bun scripts/web-clock.ts` → `no std::time::Instant or SystemTime::now`; `rustup target list --toolchain 1.99.1 --installed`; `command -v pwsh` (absent); `git rev-parse HEAD` (`1d67a967cb...`) and `git diff --cached --name-only` (empty).

### Secondary (MEDIUM confidence)
- None — no external web/Context7 lookups; all findings are local source or approved planning contracts.

### Tertiary (LOW confidence)
- None. Unobserved runtime items (real-host persistence/cancel/scope isolation; human UIA/theme/RTL/dialog attendance; exact visual spacing of footer) are explicitly deferred/marked pending in Assumptions/Open Questions and must not be claimed as verified.

## Metadata

**Confidence breakdown:**
- Standard Stack: HIGH — zero new dependencies; all crates/APIs verified in current tree and pinned Rune checkout.
- Architecture: HIGH for existing seams and locked contracts; MEDIUM for internal `maintenance.rs` helper naming and Story generation accessor choice (explicitly discretionary).
- Pitfalls: HIGH — P1/P2/P3/P6/P8/P9/P10/P11/P12 verified against current source/line numbers; P16 visual nuance flagged for human verification.
- Verification/Nyquist: `workflow.nyquist_validation` is `false` in `.planning/config.json`; per template **Validation Architecture section is intentionally omitted**. There are no automated tests in `packages/desktop`; verification is build/clippy/guardrails/web-check/manual-untracked/Story/real-host-synthetic per project rules.

**Research date:** 2027-01-02
**Valid until:** 2027-02-01 (30 days; re-check if Phase 10/working tree is committed/reset or feature seams change)

