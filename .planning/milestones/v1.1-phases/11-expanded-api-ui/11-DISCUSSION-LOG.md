# Phase 11: 独立孤立 expanded 维护 API 与 UI 入口 - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2027-01-02
**Phase:** 11-独立孤立 expanded 维护 API 与 UI 入口
**Areas discussed:** 孤立键定义与 pre-registrable 保护、专用 Phase::Ready 维护执行 API、零孤儿状态 UX 与 footer 入口、确认弹窗与焦点归还、文案与 i18n 键、Story variant 11 与验证纪律

---

## 孤立键定义与 pre-registrable 保护

| Option | Description | Selected |
|--------|-------------|----------|
| Definition A + pre-registrable 原始保护集（DC-20） | 保护 raw `from_json`-valid 记录键（可见/removed/跨平台）∪ live entries 键；只删无匹配有效记录的 expanded 键（含 `""`/无记录相对键）；entries/removedAt/scrollTop/version 不动 | ✓ |
| 仅可见记录差集（Definition B） | 额外清理 removed 记录上的遗留 expanded key；与 ADR 字面「无匹配记录」不一致且更激进 | |
| 仅 decode 后 entries 差集 | 会误删跨平台合法记录的 expanded key；PITFALLS P-12 已否定 | |

**Choice:** Definition A 由 `REQUIREMENTS.md` `DC-20`/`ORM-02` 锁定；保护集存 `ScopeState` 内存字段并在 `install`/`hydrate_scope` 原始 `Value` 解码处同步重建由 agent 自主决定。
**Notes:** pre-`registrable` 保护集不进 `WorkspaceRegistry`/`PartialEq`/`to_json`；执行时与当前 `doc.entries()` 键取并集；普通 `remove`/`remove_in`/`confirm_remove`/`model::remove` 字节不动。

---

## 专用 Phase::Ready 维护执行 API

| Option | Description | Selected |
|--------|-------------|----------|
| 专用 Phase::Ready API + 0 孤立预检 + 单次 registry_mut 写门（DC-10） | 早退 registry_enabled/is_current；只读检查 Ready；0 孤立在 registry_mut 前返回；块内复核 Ready、不 sync_scroll、仅 changed && Ready && persists() 单次写捕获 scope | ✓ |
| 复用通用 apply_change | 会弹 notReady Toast、0 变更也 bump slot、sync_scroll 改 scrollTop、BootedDirty 可能覆盖新存储；P-13 已否定 | |
| 在 remove 内顺带清理 | 违反 Locked ADR / ORM-01 / DC-01 | |

**Choice:** `DC-10` 已锁定为专用 `Phase::Ready` API；`maintenance.rs` 单字模块 + `DialogState::MaintainExpanded` 扩展 Phase 7 穷尽 helper + overlay `.above(REMOVE_OVERLAY_ID)` + IN-01 死代码清理由 agent 按源码事实定稿。
**Notes:** `persists()==false` 只改内存 doc；其它 scope 与 mode-off 零触碰；`04-IN-01` 删除 `with_scroll_top`/`entry_for_key`/`version` getter+私有字段（JSON `"version"` 保留）/重复 `project::is_visible_row`/无意义 binding，均需全仓 `rg` 零调用前置。

---

## 零孤儿状态 UX 与 footer 入口

| Option | Description | Selected |
|--------|-------------|----------|
| footer 常驻入口 + 0 孤儿 aria_disabled 可见禁用 + 原因 tooltip/description | 在 visible.is_empty() 分支外常驻 `registry-maintain-expanded`；0 可见行/有行/折叠/不可用可达；N>0 显示复数计数动作；N=0 与未 Ready 用 aria_disabled(true)+opacity(0.6)+not_allowed 保留键盘可聚焦/焦点环并给本地化原因；on_press+API 双重守卫 | ✓ |
| 0 孤儿隐藏入口 | 违反 DC-21 默认；可能造成布局跳动与发现性差 | |
| 0 孤儿可点开 0 计数弹窗（A1 变体） | 入口可点但弹窗仅显示 0 并禁 Confirm；发现性尚可但多一步交互且弱化 DC-21「可见禁用并给原因」字面 | |
| 用 .disabled(true) 禁用入口 | Rune 会把元素移出键盘/辅助技术焦点，违反 keyboard-focusable + 可见焦点环 | |

**Choice:** 常驻 footer 入口 + `aria_disabled` 可见禁用 + 本地化原因（agent 最优工程判断；产品/UX 问题由用户委托自主决定，未提问）。
**Notes:** 入口不加入 `focus_order`（与 `add_folder_row` 一致，Tab 可达）；不修改 Rename/Remove 菜单项；mode off 不渲染；0 孤立下任何交互不触发弹窗或写。

---

## 确认弹窗与焦点归还

| Option | Description | Selected |
|--------|-------------|----------|
| 官方 DialogSize::Normal 弹窗 + 默认 Cancel + 非危险 Contrast Confirm | role("dialog")、DialogSize::Normal+Fit::Content、sized_modal、标题/说明/实时计数、Cancel .autofocus() Ghost、Confirm Contrast 非 Danger、count==0 禁 Confirm；取消精确回触发入口，Confirm 后回首个可见 header（无可见行回空态 Add） | ✓ |
| 危险 alertdialog + Danger Confirm | 维护不删除工作区/文件夹/会话/数据，Danger 语义误导 | |
| 行内菜单项或 Settings 入口 | 违反 ORM-07 直接入口与「不新增行菜单/Settings」范围 | |

**Choice:** 官方 `DialogSize::Normal` + `Fit::Content` 模态确认弹窗，非破坏性语义（agent 最优工程判断）。
**Notes:** `DialogState::MaintainExpanded { scope, generation, return_focus }` 不存 count，实时计算；Cancel/Escape/外部点击/默认 Cancel Enter 走 `cancel_dialog` 零变更；Confirm 走 `close_dialog_without_focus` → `clean_orphan_expanded` 单写 → 聚焦首个可见 header 或 `registry-add-folder-empty`；切 server/模式关由既有清理关闭且不恢复旧 scope 焦点。

---

## 文案与 i18n 键

| Option | Description | Selected |
|--------|-------------|----------|
| 仅新增 rune.registry.maintenance.* en/zh 键组 | action/actionCount.{one,other}/title/description/count.{one,other}/confirm/noOrphans/loading；动作与标题 "Clean unused fold entries" / "清理未使用的折叠记录"；说明明确不删除工作区行/文件夹/会话/标题/顺序/移除历史；Confirm "Remove unused fold entries" / "移除未使用的折叠记录" | ✓ |
| 复用 remove/notReady 文案 | 会混淆 Remove workspace 与未就绪 Toast 路径；缺孤立清理计数/无孤儿原因 | |
| 增加多 locale 同步 | 范围超限（既有惯例仅 en+zh，其余回退 en） | |

**Choice:** 新增键组并写入 en.json/zh.json，plural 用 `plural!`（agent 最优工程判断；精确值在 UI-SPEC）。
**Notes:** 非危险语义；`tables-check` 要求非 en 键在 en.json 存在且 plural 兄弟键合法；组件内无硬编码产品句。

---

## Story variant 11 与验证纪律

| Option | Description | Selected |
|--------|-------------|----------|
| append variant 11 + 键 'j' + 先空白压缩 v11.rs + 真实维护 API/card 观测 | `("Orphan maintenance", 11)`；fixture 含 alpha/beta removed/unav/pre-registrable 跨平台样本/gamma/""/relative 孤立；展示真实 footer、maintenance_card、二跑 changed=false、remove no-op 矩阵；标 persists()==false；保持 v11.rs <=520、主 Story <=720 | ✓ |
| 新增 v11_maintenance.rs 兄弟文件 | 违反 folder-shape / 共享 v11.rs 行预算硬规则 | |
| 只做纯文本 trace 不渲染真实组件 | 无法观察真实 footer 禁用态/弹窗卡片与真实 feature 入口 | |

**Choice:** append-only variant 11 + 真实组件/真实 feature API 观测 + 空白合行压缩（agent 自主决定，符合既有 Story 模式）。
**Notes:** 零 git add/commit、零自动化测试；build/clippy/web.ps1 -Check/guardrails 14/14/手动 untracked .rs 检查；Story 与合成真机观测分开标注；human UIA/主题/RTL/对话框行保持 `pending (manual/human-attended)`。

---

## the agent's Discretion

- 用户已明确要求不提问、所有灰区（含产品/UX）由 agent 按最优工程判断决定，并记录于讨论日志与 CONTEXT；上述所有区域决策均按此执行。
- 精确的 `maintenance.rs` 内部 helper 命名/签名、`raw_protected` 字段名、Story variant 11 读数文案与是否加 0 行预览图，留给 planner/executor 按现有风格定稿。

## Deferred Ideas

- Phase 12：`BootedDirty` / Web Phase 4 / `HostPlatform` 有界评估、三类/多标签分层验收与 human-attended 清单、单 owner 簿记对账与 `04-IN-01` disposition 收尾。
- 无新增延期项；未产生独立维护之外的越界能力。

## Decided autonomously

[auto] [孤立键定义与 pre-registrable 保护] — Q: "pre-`registrable` 保护集放哪里、何时重建？" → Selected: "存 `ScopeState` 内存字段并在 `install`/`hydrate_scope` 每次从原始 `Value` 同步重建，执行时与 live `entries` 键取并集" (reversible technical — decided autonomously: 纯内存内部字段，不改存储格式、`PartialEq` 或公开协议)
[auto] [孤立键定义与 pre-registrable 保护] — Q: "孤立判定与移除的纯方法签名怎么定？" → Selected: "`model.rs` 内共享单谓词的 `orphan_expanded_count(&self, protected: &BTreeSet<String>) -> usize` 与 `remove_orphan_expanded_keys(&mut self, protected: &BTreeSet<String>) -> usize`，返回计数 0 即 no-op" (reversible technical — decided autonomously: 纯函数本地实现，clippy/Story 可即时验证，不影响持久化结构)
[auto] [专用 Phase::Ready 维护执行 API] — Q: "UI 如何判定当前 scope 可执行维护？" → Selected: "在 `maintenance.rs` 提供只读 `maintenance_ready(host)`/当前活动 scope 孤立计数读取，视图只读 `host.registry()` 判断 `Phase::Ready` 与 mode on，不触碰 `registry_mut()`" (reversible technical — decided autonomously: 只读查询，可随时改名/拆分)
[auto] [专用 Phase::Ready 维护执行 API] — Q: "`version` 字段/`with_scroll_top`/`entry_for_key` 如何清理？" → Selected: "全仓零调用 `rg` 后删除私有 `version` 字段、getter 与 decode 局部，`to_json` 保留常量 `\"version\": DOCUMENT_VERSION`；同时删除零调用 `with_scroll_top`/`entry_for_key`/重复 `project::is_visible_row`/无意义 binding" (reversible technical — decided autonomously: 内部死代码清理，JSON 输出不变，可逆)
[auto] [专用 Phase::Ready 维护执行 API] — Q: "overlay id 与模块命名怎么定？" → Selected: "单字 `maintenance.rs` + `MAINTAIN_OVERLAY_ID = \"dialog.workspace_registry.maintain_expanded\"`；overlay `.above(REMOVE_OVERLAY_ID)`" (reversible technical — decided autonomously: 内部常量/模块命名，仅本 crate 与适配器一处引用)
[auto] [Story variant 11 与验证纪律] — Q: "variant 11 用哪个未占用键、如何处理极紧行预算？" → Selected: "键 `'j'`，标签 `Run orphan maintenance scenarios`；先做仅空白/换行合并且以 variants 7..10 `--tree`/readout 等价证明，再加 variant 11 紧凑 helpers" (reversible technical — decided autonomously: Story 本地 helper 与格式整理，不改变生产行为或已有变体输出)
