# Phase 11: 独立孤立 expanded 维护 API 与 UI 入口 - Context

**Gathered:** 2027-01-02
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 11 在 `packages/desktop` 内交付独立孤立 `expanded` 键维护（`ORM-01`..`ORM-09`、`DC-20`/`DC-21`、`DC-10`）并完成 `04-IN-01` 剩余无用 helper / `version` 清理：

1. `model.rs` 提供纯孤立计数/移除方法，按 `DC-20` Definition A 以「pre-`registrable` 原始 `from_json`-valid 记录键（含已移除与跨平台被 `registrable` 丢弃的记录）∪ 当前 live `entries` 键」为保护集；只移除 `expanded` 中无匹配有效记录的非空/空/无记录相对键；`entries` 各字段、`removedAt`、`scrollTop`、`version` JSON 与非孤立键保持字节等价；0 孤立返回 `changed=false`/计数 0。
2. 维护只经专用 `Phase::Ready` 门 API 执行：`registry_enabled` / 捕获 `(scope, generation)` 的 `is_current` 早退；非 `Ready` 零变更、零 Toast；0 孤立在 `registry_mut()` 之前返回（零 slot bump）；单次 `registry_mut()` 块内复核 `Ready`、调用纯移除（不 `sync_scroll`）、仅当 `changed && Ready && persists()` 对捕获的活动 scope 单次 `storage_write_json`；`persists()==false` fixture 只更新内存；其它 scope 与 mode-off 零触碰。
3. Custom sidebar 列表区底部新增常驻 feature-owned 维护入口（在 `visible.is_empty()` 分支之外）：0 可见行、有行、折叠/不可用行均可达；键盘可聚焦/可激活（可见焦点环）、语义 role/label、en/zh 本地化；0 孤立时保持可见且 disabled 并带本地化「无孤立键」原因 tooltip/可访问描述；`Phase::Ready` 未就绪时同样 disabled 且无 `notReady` Toast；有孤立时显示数量；激活直接打开确认弹窗（不经 Settings / 官方 chrome / 行菜单）。
4. 确认弹窗使用官方 `DialogSize` preset 与语义 token，en/zh 文案说明 N 且明确不删除工作区行、文件夹、会话、标题、顺序或移除历史；默认焦点落 `Cancel`；默认 Cancel 上 Enter、Escape、外部点击、Cancel 均零数据/key/存储变更；Confirm 执行唯一一次清理写、关闭并把焦点移到合理的存活可见目标（Cancel/Escape 精确回触发入口）；`DialogState::MaintainExpanded { scope, generation, return_focus }` 扩展 Phase 7 穷尽 helper；overlay 捕获焦点、切 server / 离开模式自动清理、关闭零副作用。
5. Story 末尾追加 variant `11` `("Orphan maintenance", 11)`，覆盖保留 vs 孤立键、pre-`registrable` 保护样本、`entries`/`scrollTop` 字节等价、二次运行 `changed=false`、普通 `remove` no-op 矩阵（含存在孤立键）与 `persists()==false` 标注；`04-IN-01` 剩余 helper / `version` getter+私有字段经全仓零调用 `rg` 后删除，JSON `"version"` 保留；在行预算内通过 build、feature clippy `-D warnings`（零 `#[allow(dead_code)]`）、`pwsh scripts/web.ps1 -Check`、`pwsh scripts/guardrails.ps1` 14/14 与手动只读 untracked `.rs` 检查。

Out of scope: `remove`/`remove_in`/`confirm_remove`/Remove 菜单与弹窗行为（Locked ADR 语义逐字不动）；在普通 `remove` 内合并任何清理；`packages/core`/Protocol/Server/Schema/TUI/pinned Rune 变更；新依赖、新 `struct App` 字段、`packages/desktop` 自动化测试；`DC-15`/`DC-27` 与 Phase 12 有界评估/分层验收/单 owner 簿记对账。`HostPlatform::current()` 与 `REG-02` 身份来源不改。

</domain>

<decisions>
## Implementation Decisions

### 孤立键定义与 pre-registrable 保护
- Definition A（`DC-20` 锁定）: 受保护键 = 解码原始 JSON 中所有 `WorkspaceEntry::from_json` 有效记录经当前平台 `directory_key` 规范化后的非空键（含可见、`removedAt` 已移除、因 `registrable` 被丢弃的跨平台记录）∪ 当前 `doc.entries()` 全部记录键；`expanded` 中 `true` 且不在并集中的键（含 `""`、无记录相对键、无记录绝对键）为孤立；`entries` 记录永不删除，`Availability` 状态不参与判定。
- pre-`registrable` 原始保护集存于 `ScopeState` 内存字段（仅内存、`pub(crate)` 可读，不进 `WorkspaceRegistry`/`PartialEq`/`to_json`），在 `install` 与 `hydrate_scope` 每次从原始 `Value` 解码处同步重建；不额外维护逐 action 同步。执行时取 `raw_protected ∪ live_doc_entries_keys` 并集，使新 `register` 记录键自动受保护。

### 专用 `Phase::Ready` 维护执行 API 与边界
- `maintenance.rs` 为唯一新增单字模块（无 `maintenance_*` 兄弟文件），承载 `orphan_expanded_count`、`clean_orphan_expanded(host, scope, generation) -> usize`、供 UI 读取的 ready/orphan 只读判断、`open_maintenance_dialog`、`confirm_maintenance`；`actions.rs` 不为维护新增/修改函数，普通 `remove`/`remove_in`/`confirm_remove` 与 `model::remove` 字节不动；维护 API 在 `lib.rs` crate root 重导出供适配器与 Story 调用。
- 执行门（`DC-10` 锁定）: 早退 `!registry_enabled` 或 `!is_current(host, scope, generation)`；只读 `Phase::Ready` 检查（`Waiting`/`Booted`/`BootedDirty` 立即返回 0，不弹 `notReady` Toast、不写、不碰 slot）；只读计算孤立数 0 时在首次 `registry_mut()` 前返回（零 slot bump、零 `to_json`、零写）；唯一 `registry_mut()` 块内再次确认 `Phase::Ready` 后调用纯移除、不调用 `sync_scroll`、保持 `scroll_top` 原样，仅 `changed && Ready && persists()` 时对捕获 scope 的 `storage_key` 单次 `storage_write_json`；`persists()==false` 只改内存 doc；永不遍历其它 scope。
- `DialogState::MaintainExpanded { scope, generation, return_focus }`（不存孤儿计数，弹窗实时按当前 doc 计算），扩展 `scope`/`generation`/`return_focus`/`overlay_id`/`is_open`/rename_edit/rename_edit_mut 等穷尽 helper；新增 `State::maintenance_dialog_open()`；`MAINTAIN_OVERLAY_ID = "dialog.workspace_registry.maintain_expanded"`；适配器注册第三 overlay（`ACTION_DIALOG`、`registry_mode` gate、`.with_dismiss(cancel_dialog)`、`.above(REMOVE_OVERLAY_ID)`），`cancel_dialog`/`close_dialog_without_focus`/`close_stale_dialog`/`clear_disabled_state` 自动覆盖新变体。
- `04-IN-01` 收尾: 全仓 `rg` 确认 `with_scroll_top`、`entry_for_key`、`version()` getter 零调用后删除（含私有 `version` 字段与 decode 局部），`to_json` 继续输出 `"version": DOCUMENT_VERSION`（字面字符串 `"workspace-registry.v1"` 不变）；合并/删除重复的 `project::is_visible_row`；移除无意义 binding；零 `#[allow(dead_code)]`。

### 零孤儿状态 UX 与 footer 入口（产品/UX 决策）
- footer 维护入口常驻于 `registry-list-content` 末尾、`visible.is_empty()` 分支之外：0 可见行时排在既有空态（含 `registry-add-folder-empty` 按钮）之后，有行时排在现有 `registry-add-folder-row` 之后；不移动/不重复既有 Add 入口，不改变既有空态与列表视觉。
- 入口键固定 `registry-maintain-expanded`；沿用 footer 动作行几何：`row().role("button")`、`.w_full().h(28.0).shrink_by(0.0).px(8.0).gap(8.0).center_y().radius(6.0).focus_inset(p).hover(p.hover).press(p.pressed)`；图标沿用既有 `ic::RESET` 16pt `p.icon_muted`（无新增图标）；文字用 `opencode_ui::style::UI` 13pt/440、`p.muted`/`group_color(p.text)`、`.grow(1.0).shrink().min_w(0.0).dir(Direction::Auto).truncate_fade()`。不加入 `focus_order`（与既有无 `registry-row-` 前缀的 `add_folder_row` 一致，`End` 仍落最后树行，Tab 可达）。
- 状态矩阵: 有 N>0 孤立且 `Phase::Ready` 且 mode on → 启用；可见文本/可访问 label 为复数化计数动作 `plural!("rune.registry.maintenance.actionCount", N)`；`.help` 与 `.append_control_description` 均为 `plural!("rune.registry.maintenance.count", N)`；点击/Enter/Space 激活直接打开确认弹窗。N=0 → 保持可见、`.aria_disabled(true)`（保留键盘可聚焦与可见焦点环，同时向辅助技术宣告禁用并默认抑制激活）、`.opacity(0.6)`、外层 `not_allowed`（不手写 `.cursor`）、可见文本为 `rune.registry.maintenance.action`、`.help` 与 `.append_control_description` 为 `rune.registry.maintenance.noOrphans`（本地化「无孤立键」原因）；`Phase::Ready` 未就绪 → 同样 `aria_disabled` + `.opacity(0.6)` + `not_allowed`，原因用 `rune.registry.maintenance.loading`，无 `notReady` Toast；mode off 时组件不渲染（零存储读/写）。始终挂 `.on_press`/`.on_key`（`press_on_return`）但回调首行再次检查 `disabled`/`ready`/count>0 才调用 `open_maintenance_dialog`，与动作层 `Phase::Ready`/0 孤立门构成双保险；0 孤立下任何交互都不打开弹窗、不写存储。
- 入口不新增行菜单项、不修改 Rename/Remove 菜单项顺序与 ID、不新增 Settings 页、不改官方 chrome。

### 确认弹窗与焦点归还（产品/UX 决策）
- `dialog.rs` 新增 `maintenance_view`（overlay 用）与可复用 `maintenance_card`（Story 内联真实卡片用）；`sized_modal("registry-maintain-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, s.zoom()), card)`；卡片 `.key("registry-maintain-dialog").role("dialog").label_static(title).described_by("registry-maintain-desc").radius(6.0).fill(p.layer1).elevate(p.overlay).clip_soft(0.0).modal_tx(true, cancel)`；标题 `TITLE` 15pt/530 `p.text`，说明 `BODY` 13pt/440 `p.muted` `.wrap().w_full()`，计数行 `BODY` `p.text` 实时读取当前 doc 孤立数；footer `padding(16.0).gap(8.0)` + `spacer` + Cancel（`Ghost`，`common.cancel`，`.autofocus()`，键 `registry-maintain-cancel`）+ Confirm（`ButtonVariant::Contrast`，非 `Danger`、无 `danger_surface`，键 `registry-maintain-confirm`，文案 `rune.registry.maintenance.confirm`，count==0 时 `.disabled(true)` + `not_allowed`）。
- 关闭/焦点: Cancel、Escape、外部点击、默认 Cancel 上 Enter 经通用 `cancel_dialog` 零变更关闭并把焦点归还精确触发入口 `registry-maintain-expanded`（常驻挂载，目标恒存在）；Confirm 调 `confirm_maintenance`：关闭弹窗（不先恢复焦点）→ `clean_orphan_expanded` 唯一写 → 若 `is_current` 仍真且有可见行，聚焦首个可见工作区 header（`workspace_header_key`），否则聚焦空态 Add（`registry-add-folder-empty`；维护不删可见行，0 行空态时其恒挂载）；若目标已聚焦则不重复 `return_focus`。`confirm` 在 `count==0`/非 `Ready` 时恒不写（API 层早退）。
- 弹窗以 `role("dialog")`（非破坏性维护，不宣称删除用户数据；与 Rename 一致，非 Remove 的 `alertdialog`），默认焦点 Cancel；overlay 经官方 stack 捕获焦点；切 server 由 `close_stale_dialog`、mode off 由 `clear_disabled_state` 以 `close_dialog_without_focus` 关闭（旧 scope 目标不聚焦），零数据/存储副作用。

### 文案与 i18n 键（产品/UX 决策）
- 仅新增 `rune.registry.maintenance.*` 键到 `crates/opencode-i18n/locales/rune/en.json` 与 `zh.json`（其余 locale、`zht.json`、`official/*` 零 diff）；读取用 `t!`/`plural!`，组件内无硬编码产品句。精确键值见 `11-UI-SPEC.md` `## Copywriting Contract`。
- 文案原则: 动作/标题用 "Clean unused fold entries" / "清理未使用的折叠记录"（非危险、与 Remove workspace 明确区分）；计数行用 plural 键说明待清理 N 个；说明段写明「移除不再匹配任何已保存工作区记录的折叠记录，不删除工作区行、文件夹、会话、标题、顺序或移除历史」；确认按钮 `Remove unused fold entries` / `移除未使用的折叠记录`（明确动词+名词，非危险 Danger 红）；0 孤立的禁用原因 `No orphaned fold entries to clean` / `没有可清理的孤立折叠记录`；未就绪原因说明加载完成后可清理。

### Story variant 11 与验证纪律
- `Workspaces/Registry` 末尾追加 `("Orphan maintenance", 11)`（`VARIANTS[0..=10]` 与现有 `KEYS` 字节不变）；新增未占用触发键 `'j'`，标签 `Run orphan maintenance scenarios`，每个新 trigger 首行做 variant 守卫；现有 `r`/`a,d,x,t,b,g,u,n,f,h,m,q,o,e,s,c,l,y,v,p,w,i` 不改绑。
- variant 11 种子（中性路径）: 可见 `alpha`（保留 `alpha` 键）、已移除 `beta`（`removedAt: 30`，保留 `beta` 键，证明 Definition A）、不可用可见行 `unav`（`expanded` key 保留，通过 `seed_availability_for_fixture` 置 `Unavailable`）与跨平台 pre-`registrable` 原始记录（POSIX 平台 raw 含合法 `D:/work/win-entry`、Win32 平台 raw 含合法 `/work/posix-entry`，被当前平台 `registrable` 在模型 decode 丢弃但保护键保留其 `expanded` key）、真孤立 `gamma` 键、`""` 键、无记录 `relative/path` 键。展示调用真实 feature 维护 API 前后 `entries`/`scrollTop` 字符串字节等价、保留 vs 移除键列表、二跑 `changed=false`、普通 `remove` `t`/`b`/`g`/`x`/重复 `x` 在孤立键存在时仍字节等价 no-op，以及真实 sidebar 预览（footer 入口可见/禁用态与一张 0 可见行预览）和真实 `maintenance_card` 内联预览（open/cancel/confirm 经真实 feature 函数）；全部显式标 `persists()==false` 与 model/Story only。
- 行预算: 主 Story 当前 702/720（余量 18），`v11.rs` 当前 450/520（余量 70）；planner 须先用仅空白/换行合并且证明 variants 7..10 的 `--tree`/readout 等价的方式压缩现有 `v11.rs`（再到主 Story 如必要），再紧凑加入 variant 11 helpers；`v11.rs <= 520`、主 Story `<= 720`、所有 touched `.rs` `<= 760` target（`<= 800` hard）；不跑 `cargo fmt`/`rustfmt` 于 Story 两文件；新 `thread_local!` 在 `reset(s)` 清理。
- 流程/证据纪律沿用项目硬规则: 全局 `AGENTS.md` 禁止 `git add`/`git commit`（记录 `commits: 0`，所有产物留工作树）；`packages/desktop` 零自动化测试（无 `#[test]`/`#[cfg(test)]`/test 文件/mock，不跑 `cargo test`/`bun test`）；验证用 `cargo build -p opencode-desktop`、feature clippy `-D warnings`、`pwsh scripts/web.ps1 -Check`、`pwsh scripts/guardrails.ps1` 14/14、手动只读 untracked `.rs` 检查；Story 与隔离真机合成观测分开标注，human UIA/主题/RTL/对话框行保持 `pending (manual/human-attended)`，不升级证据类别。

### Locked Requirements Carried Forward (no re-ask)
- `DC-20` Definition A、`DC-10` 专用 `Phase::Ready` 单写门、`DC-21` 零孤儿入口恒挂载禁用并给原因、`DC-01` Locked ADR `remove`、`ORM-01`..`ORM-09`、`04-IN-01` 清理要求均已在 `REQUIREMENTS.md` 与 `PROJECT.md` 锁定。
- Phase 7 的 `DialogState` 穷尽 helper / candidate no-op 模式、Phase 8 `row_open`/不可用行/`ScopeState` 仅内存扩展、Phase 9 footer/留白与 Story append-only 模式、Phase 10 零 git/零测试/证据分级均继续适用。

### Decided autonomously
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

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `packages/desktop/features/workspace-registry/src/model.rs` — `WorkspaceEntry::from_json`（私有，`:22` 结构校验）、`WorkspaceRegistry::decode`（`:102`，`:115` `registrable` 过滤前正好可采集 raw 保护键）、`from_json_for`/`from_json`、`entries()`/`visible()`/`expanded()`/`set_expanded`、`remove`（`:272` Locked ADR 不动）、`to_json`（`:160` 输出 `version` 常量）；需删除 `with_scroll_top`、`entry_for_key`、`version()` + 私有 `version` 字段/decode 局部（当前 `lib.rs`/`dialog.rs`/tests 无其它调用者，plan 时 `rg` 复核）。
- `lib.rs` — `install`（`:61` 调 `from_json_for`）、`hydrate_scope`（`:77` 起 3 个 `from_json_for` 解码点）是同步重建 `raw_protected` 的唯一位置；overlay id 常量、`mod maintenance;` + `pub use` 导出；`close_stale_dialog`/`clear_disabled_state` 已泛化覆盖新 `DialogState`。
- `state.rs` — `Phase`（`Waiting`/`Booted`/`BootedDirty`/`Ready`）、`ScopeState { phase, generation, scroll, sessions, availability, add_open, add_open_fetched, waterlines, spelling_checked, spelling_stamp, focus_restore }` 与单构造器 `ScopeState::new`；`DialogState`（`Closed`/`Rename`/`Remove`）与穷尽 helper（`scope`/`generation`/`return_focus`/`overlay_id`/`is_open`/`rename_edit`/`rename_edit_mut`）；`State::rename_dialog_open`/`remove_dialog_open`；新增字段请保持 `ScopeState` 不进 `PartialEq`。
- `actions.rs` — `apply_change`/`commit_candidate`（不要用于维护）、`is_current`、`close_dialog_without_focus`、`cancel_dialog`、`confirm_remove`（Confirm 后焦点落点参考）、`open_workspace_menu` 菜单项（不新增维护项）；当前 738 行，维护不改此文件。
- `dialog.rs` — `rename_view`/`remove_view`（`sized_modal` + `dialog_window` + 卡片 `.role/.label_static/.described_by/.modal_tx`、`not_allowed`、`.autofocus()` 先例）；新增 `maintenance_view`/`maintenance_card` 复用同结构。
- `view.rs` — `sidebar` 的 `registry-list-content` 构建（`:72` 起 `if visible.is_empty()` 与 `else` 分支）；`add_folder_row`（`:201` 起 footer 动作行几何）；`empty_state`（`:166` 起 `registry-add-folder-empty`）；`workspace_header_key`（`:44`）；`focus_order`（`:481` 不含 footer 行）；需在 `content` 末尾、分支外追加维护入口。
- `apps/desktop/src/workspace/registry.rs` — `RegistryFeature::register`（`:574` 起注册 Rename/Remove overlay、setup/close/schedule）；新增第三 overlay 注册 `.above(REMOVE_OVERLAY_ID)`；`registry_mode(s)` gate；`WORKSPACE_REGISTRY` slot。
- `crates/opencode-i18n/locales/rune/en.json`/`zh.json` — `rune.registry.*` 区块（en `:895-921`、zh `:620-646`）；`plural!`/`plural_key!`/`t!` 宏；`tables-check` 要求非 en 键在 `en.json` 存在且 plural 兄弟键合法。
- `apps/desktop/src/stories/shell/workspace_registry.rs`（702/720）与 `v11.rs`（450/520）— `VARIANTS` 0..10、现有 `KEYS` 字符占用、`fixture_value`/`reset`/`panel` 分派、variant 8 `seed_availability_for_fixture`、variant 9/10 紧凑 helper 先例；新 variant 11 helper 全放 `v11.rs`。
- 官方参考: `dialog.rs` Remove 的默认 Cancel `.autofocus()`/`cancel_dialog`/`tx.return_focus`、`state.rs` `workspace_header_key` 与 `confirm_remove` 幸存 header 焦点落点；Rune pinned `591bc516` 的 `El::aria_disabled(bool)` 明确保留可聚焦性并抑制激活（区别于 `.disabled(true)` 移除焦点），`opencode_ui::widgets::not_allowed` 为唯一批准禁用光标包装。

### Established Patterns
- 显式状态机/纯函数边界与单字模块命名（`scroll.rs`/`waterline.rs`/`availability.rs`/`add_open.rs` → `maintenance.rs`）；`model.rs` 纯文档方法不碰 storage/host。
- candidate no-op 纪律（`apply_change` 候选 clone + `changed == false` 零写）在维护中由专用 `Phase::Ready` API 复刻但不复用 `apply_change`：预先只读算计数、0 孤立零 `registry_mut()`；单次 slot bump + 单次 `to_json`/写入；`persists()==false` 只改内存。
- `DialogState` 穷尽 helper + overlay `on_overlay_opened(id, None)` + 通用 `cancel_dialog`/`close_dialog_without_focus` 生命周期（切 scope/模式关自动清理）；`FocusExt::focus_inset(p)` 可见焦点环；逻辑 `pl/pr`、`Direction::Auto`、`truncate_fade`、语义 `Pal` token、无 hex/自写 cursor。
- i18n plural 键（`showMore.one/.other` 先例）、仅 en/zh 同改；Story append-only + 空白合行压缩 + `thread_local!` reset 清理 + 无断言/无网络/无真实存储写。
- 证据/流程纪律: `packages/desktop` 为 cwd 跑 build/clippy/web.ps1/guardrails；零自动化测试/零 `git add`/`git commit`；手动只读 untracked `.rs` 检查（<=800 行、无 test attrs、无 `use crate::*`、forbid unsafe、folder-shape）。

### Integration Points
- `model.rs`: 新增 raw 保护键纯 helper（从原始 `&Value` 在 `registrable` 前收集 `from_json`-valid 记录的规范化非空 key，供 `ScopeState` 重建）与 `orphan_expanded_count`/`remove_orphan_expanded_keys`（共享单谓词，只碰 `expanded`）；删除 IN-01 死代码。
- `state.rs`: `ScopeState` 新增 `raw_protected`（或等价）字段并在 `ScopeState::new` 初始化空集；`DialogState` 新增 `MaintainExpanded` 并扩展所有穷尽 match；`State::maintenance_dialog_open`。
- `lib.rs`: `install`/`hydrate_scope` 解码处同步重建 raw 保护集；`pub mod maintenance;`、`MAINTAIN_OVERLAY_ID` 与 crate root 重导出；确认 `close_stale_dialog`/`clear_disabled_state` 已覆盖新变体。
- `maintenance.rs`（新）: 计数/清理/弹窗打开/确认与只读 ready 判断；`clean_orphan_expanded` 专用 `Phase::Ready` 单次 `registry_mut` 写门；不调用 `apply_change`/`sync_scroll`。
- `dialog.rs`: `maintenance_view` + `maintenance_card`，`DialogSize::Normal` + `Fit::Content`，Cancel `.autofocus()`，Confirm Contrast + count==0 禁用。
- `view.rs`: 在 `registry-list-content` 末尾（`if visible.is_empty()` 分支外）追加常驻 `registry-maintain-expanded` footer 行；状态矩阵/文案/aria_disabled/not_allowed 与 on_press 守卫；不改 `focus_order`。
- `apps/desktop/src/workspace/registry.rs`: 注册 `MAINTAIN_OVERLAY_ID` overlay（`ACTION_DIALOG`、`registry_mode` gate、`.with_dismiss(cancel_dialog)`、`.above(REMOVE_OVERLAY_ID)`）；无新 `App` 字段。
- `en.json`/`zh.json`: 新增 `rune.registry.maintenance.*` 键组（action/actionCount/title/description/count/confirm/noOrphans/loading，plural 按 en `.one`+`.other`、zh `.other` 先例）。
- `stories/shell/workspace_registry.rs` + `v11.rs`: variant 11 `("Orphan maintenance", 11)`、触发键 `'j'`、fixture/seed/panel/triggers；先压缩既有 `v11.rs` 空白并验证 variants 7..10 等价，保持 `v11.rs <=520` 与主 Story `<=720`。
- `project.rs`: 删除/合并重复 `is_visible_row`（按零调用 `rg` 结果）；其余 `sessions.rs`/`waterline.rs`/`add_open.rs` 不需改动（仅复核 raw 保护不影响现有引用）。

</code_context>

<specifics>
## Specific Ideas

- Definition A 的关键陷阱: 不能拿 decode 后 `doc.entries()` 或 `visible()` 做差集（会误删跨平台被 `registrable` 丢弃的合法记录/已移除记录的 `expanded` key）；必须从原始 `Value` 在 `registrable` 之前采集 `from_json`-valid 记录键并在执行时与 live `entries` 键取并集。`""` 与无记录相对键不匹配任何有效记录，必须被清理。Story variant 11 必须显式展示 `beta`（removedAt）与跨平台 raw entry 的 key 被保留、`gamma`/`""`/无记录相对键被移除。
- Write gate 的关键陷阱: 绝不复用 `apply_change`（会弹 `notReady` Toast、0 变更也 `registry_mut` bump slot、调用 `sync_scroll` 改 `scrollTop`、`Booted → BootedDirty` 在 Ready 时可能用旧 boot 快照覆盖新存储）；必须在 `registry_mut()` 前只读算孤立数并 0 早退，块内复核 `Phase::Ready`，仅 `changed && Ready && persists()` 单次写捕获 scope 的 storage key。
- footer 入口的关键陷阱: 现 `add_folder_row` 在 `visible.is_empty()` 的 `else` 分支内，0 可见行时不存在；维护入口必须在该分支之外，0 可见行也能到达。禁用态不要用 `.disabled(true)`（会从键盘焦点/辅助技术 focus 中移除，无法满足 keyboard-focusable + 可见焦点环）；用 `.aria_disabled(true)`（Rune 明确保留 focusable）+ `.opacity(0.6)` + `not_allowed`，并在 on_press 与 API 两层双重守卫（Rune `Action::Press` 辅助功能分发不检查 disabled）。
- 弹窗焦点: Cancel/Escape/外部点击/默认 Cancel Enter 精确回 `registry-maintain-expanded`；Confirm 后先 `close_dialog_without_focus` → 执行唯一写 → 聚焦首个可见 header（无可见行则 `registry-add-folder-empty`），与 `confirm_remove` 同序；`DialogState::MaintainExpanded` 不存计数，卡片实时从当前 doc 算，确保预览与实际删除数不漂移。
- 非危险语义: 维护不删除任何工作区行/文件夹/会话/标题/顺序/移除历史，Confirm 用 `ButtonVariant::Contrast` 非 `Danger`/无 `danger_surface`；文案显式说明不删除这些数据，避免与 Remove workspace 混淆。
- Story 预算现实: 主 Story 702/720、`v11.rs` 450/520，必须沿用 Phase 8/9/10 的纯空白/换行合行压缩手法（前后 `--tree`/readout 等价证明）腾出空间加入 variant 11；禁止对 Story 两文件运行 `cargo fmt`，禁止新建副 helper 文件绕过 folder-shape。
- 真实主机合成观测（executor 做，discuss 不做）: 验证确认流单次写、Cancel/Escape/0 孤儿零 `value`/`updated_at` 变化、重启保留清理结果、local 与 NUL 非本地 scope 隔离、`entries`/`removedAt`/`scrollTop` 字节等价；human UIA/主题/RTL/对话框行保持 `pending (manual/human-attended)`，绝不升级为人类出席证据。

</specifics>

<deferred>
## Deferred Ideas

- Phase 12：`BootedDirty` / Web Phase 4 / `HostPlatform` 有界评估（`DC-15`/`DC-27`）、三类/多标签分层验收与 human-attended 清单、单 owner 簿记对账（`04-IN-01` disposition 收尾、`ACC-*`）。
- 无新增越界需求；讨论未产生独立维护之外的新能力（不新增行菜单项、Settings 入口、批量撤销或自动清理）。

</deferred>

---

*Phase: 11-独立孤立 expanded 维护 API 与 UI 入口*
*Context gathered: 2027-01-02*
