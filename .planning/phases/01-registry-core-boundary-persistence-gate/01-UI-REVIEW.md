# Phase 01 — UI Review

**Audited:** 2026-12-24
**Baseline:** `01-UI-SPEC.md`（approved；`shadcn_initialized: false`）
**Screenshots:** captured — 本机已构建 `packages/desktop/target/debug/opencode-desktop.exe` 无头 `--snap` 渲染 `Workspaces/Registry`；无 localhost dev server（3000/5173/8080 均不可达）。共 11 张 PNG 存于 `.planning/ui-reviews/01-20261224-215129/`：`noop-guard-dark.png`、`noop-guard-light.png`、`empty-dark.png`、`empty-light.png`、`noop-guard-window-dark.png`、`before.png`、`after-t.png`、`after-b.png`、`after-g.png`、`after-x.png`、`after-t-r.png`。
**Interaction captures:** off（`workflow.ui_interaction_capture is false`）。补充：使用 Story 自带无头 `--script` 驱动 `t`/`b`/`g`/`x`/`r` 触发并截图/哈希对比（非 chrome-devtools 交互捕获，结果见 Experience Design 小节）。

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 3/4 | 文案、变体名、指示行与文档口径基本符合契约；但 `01-UI-SPEC.md` 仍声明触发器键 `k`，实现与阶段文档实际使用 `g`；`Last changed:` 位于 `Persisted value` 标题下一行而非字面首行 |
| 2. Visuals | 3/4 | 三文本块结构、顺序、明暗主题与 token 均与契约一致；但 Storybook chrome 在 1440×900 下把两条新触发器标签截断为 `Repeat removal of the remov…` / `Remove an unregistered dire…` |
| 3. Color | 4/4 | 新 Story 仅使用 `p.bg_base`/`p.text`/`p.muted`/`p.faint`，零 accent、零 danger、零硬编码 hex/rgb；60/30/10 分布保持不变 |
| 4. Typography | 4/4 | Story 零 `.font()` 覆盖、无新字号/字重/字体；冻结侧栏继续沿用 `section_head::LABEL` |
| 5. Spacing | 4/4 | Story 面板保持 `w(760.0)` / `padding(20.0)` / `gap(12.0)`，舞台 `padding(24.0)`；无新增或任意 spacing 值 |
| 6. Experience Design | 3/4 | `t`/`b`/`g` no-op 与 `x` 首次有效移除、`r` 重置均经无头截图验证；但无可见行时再次按 `x` 会留下陈旧的 `Last changed: true`；真实宿主 REG-04～REG-07 仍待人工验收 |

**Overall: 21/24**

---

## Top 3 Priority Fixes

1. **关闭阶段前补齐真实宿主持久化人工验收（BLOCKER，阶段关口）** — `01-live-persistence-baseline.md` 的 REG-04／REG-05／REG-06／REG-07 观察表仍全部为「待人工验收填写」/「未执行（待人工验收）」（如 `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md:3,55-56,63,84-98,115,153,206,246`），真实重启恢复、Web 重载、server scope 隔离与无变化不写均未被证明；用户影响：按契约这些是继续阶段 3 或新增 Registry UI 前的立即关口，未闭合前持久化行为无真实保证 — 修复：在隔离 `RUNE_DIRS_ROOT` 的真实 native 桌面宿主、served Web 宿主与第二个非本地 server 上执行文档步骤，填写观察值并完成 `<human-check>` 签核。此项不是视觉缺陷，不扣六维视觉分，但按阶段契约必须处理。
2. **修复 `x` 在无可见行时的陈旧 `Last changed: true`** — `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs:38-42` 中 `let Some(dir) = first_visible(s) else { return };` 早退时不更新 `LAST_CHANGED`；在 `No-op guard` 首次按 `x` 移除 `alpha` 后再次按 `x`，指示行仍显示 `Last changed: true`，用户影响：观察者会把一次没有执行任何变更的操作误判为 changed — 修复：在早退前写入 `LAST_CHANGED.set(Some(false))`（或先判断 `first_visible` 并把 `false` 作为无行时的结果）。
3. **消除 UI-SPEC 与实现的触发器键位契约漂移（`k` → `g`）** — approved 的 `01-UI-SPEC.md:106,139` 仍声明 `Remove an unregistered directory` 绑定键 `k`，但实现 `workspace_registry.rs:56` 使用 `g`（Rune playground 保留 `j`/`k` 作故事导航，见 `01-01-SUMMARY.md:121-127`）；阶段文档 `01-registry-core.md:54` 已按 `g` 记录并注明「原拟 `k`」，但 UI-SPEC 本身未修订。用户影响：后续实现者/验收者按 approved 契约会按错键 — 修复：在 `01-UI-SPEC.md` 的 Interaction Contract 与 Copywriting Contract 中将该键改为 `g` 并注明保留键冲突原因（或追加正式契约修订记录）。

---

## Detailed Findings

### 1. Copywriting (3/4)

**符合契约的部分：**
- 变体名与触发器标签逐字匹配 `01-UI-SPEC.md:136-139`：`No-op guard`（`workspace_registry.rs:20`）、`Repeat removal of the removed row`（`:43`）、`Remove an unregistrable path`（`:48`）、`Remove an unregistered directory`（`:56`）；`Last changed: true|false|none` 映射在 `workspace_registry.rs:207-211`，渲染在 `:230`。
- 既有标题 `Visible rows` / `Persisted value` / `Path boundaries`（`:219,230,234`）与空标记 `(empty)`（`:222`）保持不变；未新增第四个文本块、徽章或 Toast。
- 冻结侧栏文案与 `01-UI-SPEC.md:126-130` 一致：`rune.workspaces.add` / `empty` / `unavailable` / `remove` / `remove.confirm` 位于 `crates/opencode-i18n/locales/rune/en.json:413-417`；`Cancel` / `Delete` / `Save` / `More options` 位于 `crates/opencode-i18n/locales/official/en.json:174,195,222,230`。
- 文档证据与决策记录口径匹配：`01-decision-remove-noop-expanded.md:1,22`、`01-registry-core.md:3,20,54`、`02-workspaces-navigation.md:3,62-72`、`README.md:13,24-26`；原基线 `workspace-registry-v2.md` 相对 `56cceb2` 无 diff（`git diff --stat` 为空）。

**发现：**
- **WARNING（契约漂移）** `01-UI-SPEC.md:106`（Interaction Contract）与 `:139`（Copywriting Contract）仍写键 `k`；实现实际是 `'g'`（`workspace_registry.rs:56-60`），当前 `--list-stories` 与 `noop-guard-window-dark.png` 均显示 `G`。实现侧与阶段文档已记录原因（`01-01-SUMMARY.md:121-127`、`01-registry-core.md:54`），但契约基线本身未更新，形成「approved UI-SPEC ≠ 实际实现」。
- **WARNING（轻微措辞偏差）** UI-SPEC `:93,140` 写「位于现有 `Persisted value` 文本块首行」；实现为 `Persisted value\nLast changed: none\n{...}`（`workspace_registry.rs:230`，见 `noop-guard-dark.png`、`empty-dark.png`），指示行实际是文本块内容的第一行、标题之下。语义与 `01-01-PLAN.md` 的「内容内、JSON 之前」一致，建议在 UI-SPEC 改为「标题后、JSON 前首行」以消除歧义。
- **NOTE（契约信息差，非缺陷）** `01-UI-SPEC.md:95-100` 只列举了 `alpha`、`beta`、`gamma` 三个 `expanded` 场景；实际 fixture 另含 `directory_key("")`、`directory_key("   ")`、`directory_key("relative/path")` 三个孤立 key（`workspace_registry.rs:165-178`，截图中显示为 `"/"`、`"  "`、`"relative/path"`），这是让 `b` 触发器 no-op 可观察所必需，与 `01-01-PLAN.md:97` 一致，建议 UI-SPEC 补充该 fixture 清单。

### 2. Visuals (3/4)

**截图验证（真实渲染证据）：**
- `noop-guard-dark.png` / `noop-guard-light.png`（1948×1800，1440×900@2x）：`workspace-registry-story` 面板居中于舞台，背景 `p.bg_base`；三块垂直排列顺序正确（`Visible rows` 亮色 → `Persisted value` 中灰 → `Path boundaries` faint），`Last changed:` 行与 JSON 清晰可读，无裁剪、无重叠。
- `empty-dark.png` / `empty-light.png`：`Visible rows\n(empty)` 正确渲染，三块结构与明暗主题一致。
- `noop-guard-window-dark.png`（2880×1800 全窗口）：Storybook 右侧变体列表完整显示 `1 Empty` / `2 Lifecycle` / `3 Damaged document` / `4 No-op guard`；触发器列表完整 11 项并带有键位字母；主舞台面板不溢出。

**发现：**
- **WARNING（chrome 截断）** 在 1440×900 全窗口截图中，Storybook 右侧触发器面板把两条新增标签单行省略：`Repeat removal of the remov…`（`workspace_registry.rs:43`）与 `Remove an unregistered dire…`（`:56`）；旧标签 `Advance the saved scroll pos…` 也截断，说明是既有 chrome 固定宽度限制，但新标签较长使两条关键新触发器不可完整阅读，用户必须靠文档才能确认完整动作。修复选项：调整 Storybook 触发器列宽/允许换行（Rune chrome 侧），或在 UI-SPEC 修订后使用更短标签（如 `Repeat removal` / `Remove unmatched dir`）。
- **WARNING（既有冻结表面的 a11y 小问题）** 冻结侧栏每行末尾的 icon-only `OUTLINE_DOTS` 按钮标签为通用 `t!("common.moreOptions")`（`apps/desktop/src/shell/view/sidebar/workspaces/row.rs:81-87`，`official/en.json:222` = `More options`），同一列表内多个行按钮的可访问名称完全相同、不含 workspace 标题；视觉上无问题，但读屏用户无法区分目标行。该表面在本阶段冻结（`01-UI-SPEC.md:111-118`），记录为后续阶段可修的既有问题。
- 无新增图标按钮、无布局位移；`Path boundaries` 可达且未被挤出截图视口。

### 3. Color (4/4)

- 静态检查：`packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` 与 `apps/desktop/src/shell/view/sidebar/workspaces/` 中 `#[0-9a-fA-F]{3,8}` / `rgb(` 匹配为 0。
- Story 颜色计数（`:view`，`workspace_registry.rs:212-241`）：`p.bg_base` ×1（面板填充）、`p.text` ×1（`Visible rows`）、`p.muted` ×1（`Persisted value`）、`p.faint` ×1（`Path boundaries`）；`p.accent` 0、`p.danger` 0。对应 `01-UI-SPEC.md:66-83` 的 60/30/10 分配：主表面 `bg_base` 60%、舞台/侧栏 `bg_deep` 30%、accent/danger 仅保留在既有侧栏语义。
- 冻结侧栏：`Folder unavailable` 使用 `p.danger`（`row.rs:73-77`），`Loading…` 与空态使用 `p.faint`（`workspaces/mod.rs:27,53`），与 `01-UI-SPEC.md:75,81,169-170` 一致；`Last changed:` 沿用所属文本块的 `p.muted`，符合「不新增颜色 token / 徽章」契约（`01-UI-SPEC.md:143`）。
- 明暗两套渲染（`noop-guard-light.png` / `noop-guard-dark.png`）对比度正常，无硬编码色或 accent 泄漏到 Story。

### 4. Typography (4/4)

- `rg "\.font\(" packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs` 无命中：Story 全程使用 Rune `text(...)` 默认样式，无新增字号/字重/字体覆盖，符合 `01-UI-SPEC.md:51-62`。
- 冻结侧栏继续使用既有 `section_head::LABEL`（13pt/440 对应角色）与 `opencode_ui::style` 体系，无新增排版值；`common.rename` 对话框标题使用既有 `LABEL`（`dialogs.rs:206`）。
- 截图显示 `Visible rows`、`Persisted value`、`Path boundaries` 三块字号/字重与基线一致，无文本裁剪；JSON 长行按原样换行；Storybook 右侧标签截断属于 chrome 控件宽度问题（计在 Visuals），不是本阶段排版规则引入。

### 5. Spacing (4/4)

- Story 面板几何精确保留 `01-UI-SPEC.md:43,91`：`col().key("workspace-registry-story").w(760.0).padding(20.0).gap(12.0).fill(p.bg_base)`（`workspace_registry.rs:212-217`），数值均为 4 的倍数。
- 舞台内边距 `padding(24.0)`（`apps/desktop/src/stories/mod.rs:435`）未改动；无新增任意值 `[...px]` / `[...rem]`（rg 无命中）。
- 冻结侧栏的既有几何（`rows.gap(2.0)`、`px(8.0)`、`gap(6.0)`、`padding(16.0)` 等，`workspaces/mod.rs:23-68`、`dialogs.rs:197-216`）未被本阶段修改；UI-SPEC `:43` 明确该侧栏既有内部几何冻结且不属于本阶段 spacing 契约范围。
- `Last changed:` 使 `Persisted value` 文本块高度增加一行，但没有新增间距 token 或移动块结构；与 `01-UI-SPEC.md:91` 授权一致。

### 6. Experience Design (3/4)

**已验证交互（无头 `--script` + 截图哈希）：**
- 初始 `No-op guard`：`Last changed: none`，`Visible rows` 显示 `D:/work/alpha · Alpha · order 0`，JSON 含 `alpha`、已移除 `beta`（`removedAt: 30`）、`scrollTop: 12`、6 个 `expanded` key（`before.png`）。
- 按 `t` → `Last changed: false`，JSON 与初始一致；按 `b` → `Last changed: false`，JSON 一致；按 `g` → `Last changed: false`，JSON 一致。`after-t.png`、`after-b.png`、`after-g.png` 三者 PNG 哈希完全相同（`037C69E6…`），且 JSON 中 `beta`/孤立 key 保持原样。
- 按 `x` → `Last changed: true`，`Visible rows` 变为 `(empty)`；`alpha` 增加 `removedAt`，`expanded` 中 `d:/work/alpha` 消失，`d:/work/beta`、`d:/work/gamma` 等孤立 key 保留（`after-x.png`）。
- 按 `t` 后按 `r` → 重置回 `Last changed: none`，截图哈希与 `before.png` 相同（`545D78E0…`），说明 `LAST_CHANGED` 在 Replay 被清空（`workspace_registry.rs:137`）。
- `--list-stories` 输出含 `Workspaces/Registry`、4 个变体、11 个操作触发器（`t`/`b`/`g` 等）；Story 路径未改，`stories/order.rs` 无需变更。

**契约/状态覆盖检查：**
- 冻结侧栏状态齐全：加载态 `Loading…`（`workspaces/mod.rs:24-27`）、空态 `No registered workspaces` + `Add local folder`（`:44-56`）、不可用行 `Folder unavailable`（`row.rs:73-77`）、Rename 空白时 `Save` 禁用（`dialogs.rs:191-196`）、Remove 确认框 `Cancel` 默认 autofocus 且 `Delete` 为 danger（`dialogs.rs:228-239`）、确认文案含 `Only the sidebar entry is hidden; the folder and sessions are kept.`（`en.json:416`）。本阶段未新增/修改这些交互。

**发现：**
- **WARNING（陈旧状态）** `workspace_registry.rs:38-42`：`x` 在 `first_visible` 返回 `None` 时直接 `return`，不写入 `LAST_CHANGED`。在 `No-op guard` 中首次 `x` 移除 `alpha` 后，再按一次 `x` 无任何可移除行，但指示行依旧是 `Last changed: true`，容易误导 no-op 观察。修复：早退前 `LAST_CHANGED.set(Some(false))`。
- **BLOCKER（阶段关口，非视觉代码缺陷）** 真实宿主交互未完成：`01-live-persistence-baseline.md` 的 REG-04/05/06/07 观察表全部为「待人工验收填写」/「未执行（待人工验收）」（`:3,55-56,63,84-98,115,153,206,246`），`01-registry-core.md:88,95` 与 `02-workspaces-navigation.md:62-72` 也明确真实持久化验收待补。真实重启恢复、Web 重载、server scope 隔离与无变化不写目前只有模型/Story 证据与文档检查规范，没有真实宿主证据；在填写并签核前不得把该关口计为通过。
- 无自动化测试新增（`packages/desktop` 政策符合：`rg "#[test]|#[cfg(test)]|tests.rs"` 在 `features/workspace-registry` 与 Story 文件中 0 命中）。

---

## 补充发现（非六维评分）

- **BLOCKER（仓库完整性/干净检出）** `git ls-files` 显示本轮 Story/模型依赖的多数文件仍未入库：`packages/desktop/features/workspace-registry/Cargo.toml`、`src/lib.rs`、`src/path.rs`、`packages/desktop/apps/desktop/src/workspace/registry.rs`、`packages/desktop/apps/desktop/src/shell/view/sidebar/workspaces/`、`packages/desktop/apps/desktop/src/stories/shell/workspaces.rs` 均为 `??` 未跟踪；本阶段提交只纳入了 `features/workspace-registry/src/model.rs` 与 `apps/desktop/src/stories/shell/workspace_registry.rs`（`git show --stat 2a167ebdac`、`8eb0cc94a7`）。从干净 checkout 构建会缺少 `lib.rs`/`path.rs` 等依赖；需在收尾时一并 stage/commit，或明确说明它们属于哪条基线分支。同时 `git status` 还显示大量与本阶段无关的已修改/未跟踪文件（`packages/app/`、`packages/desktop/out/`、`m.exe` 等），不属于本阶段审计范围，未计入评分。
- **说明** `.planning/ui-reviews/01-20261224-215129/` 内仅保留被 `.planning/ui-reviews/.gitignore` 覆盖的图片；无头渲染生成的元素树 JSON 已移出该目录，脚本 JSON 位于系统临时目录，未污染仓库跟踪面。
- **说明** `components.json` 不存在、UI-SPEC 未声明任何第三方 registry，因此不执行也不添加 Registry Safety 章节。

---

## Files Audited

**Plan / Context / Spec**
- `.planning/phases/01-registry-core-boundary-persistence-gate/01-UI-SPEC.md`
- `.planning/phases/01-registry-core-boundary-persistence-gate/01-CONTEXT.md`
- `.planning/phases/01-registry-core-boundary-persistence-gate/01-01-PLAN.md` ～ `01-04-PLAN.md`
- `.planning/phases/01-registry-core-boundary-persistence-gate/01-01-SUMMARY.md` ～ `01-04-SUMMARY.md`
- `.planning/phases/01-registry-core-boundary-persistence-gate/01-RESEARCH.md`

**Implementation**
- `packages/desktop/features/workspace-registry/src/model.rs`
- `packages/desktop/features/workspace-registry/src/lib.rs`
- `packages/desktop/apps/desktop/src/stories/shell/workspace_registry.rs`
- `packages/desktop/apps/desktop/src/stories/shell/workspaces.rs`
- `packages/desktop/apps/desktop/src/stories/mod.rs`（Story 框架/render 路径核对）
- `packages/desktop/apps/desktop/src/shell/view/sidebar/workspaces/mod.rs`
- `packages/desktop/apps/desktop/src/shell/view/sidebar/workspaces/dialogs.rs`
- `packages/desktop/apps/desktop/src/shell/view/sidebar/workspaces/row.rs`
- `packages/desktop/crates/opencode-i18n/locales/rune/en.json`
- `packages/desktop/crates/opencode-i18n/locales/official/en.json`

**Docs**
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md`
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md`
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md`
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md`
- `docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md`

**Rendered Evidence**
- `.planning/ui-reviews/01-20261224-215129/noop-guard-dark.png`
- `.planning/ui-reviews/01-20261224-215129/noop-guard-light.png`
- `.planning/ui-reviews/01-20261224-215129/empty-dark.png`
- `.planning/ui-reviews/01-20261224-215129/empty-light.png`
- `.planning/ui-reviews/01-20261224-215129/noop-guard-window-dark.png`
- `.planning/ui-reviews/01-20261224-215129/before.png`
- `.planning/ui-reviews/01-20261224-215129/after-t.png`
- `.planning/ui-reviews/01-20261224-215129/after-b.png`
- `.planning/ui-reviews/01-20261224-215129/after-g.png`
- `.planning/ui-reviews/01-20261224-215129/after-x.png`
- `.planning/ui-reviews/01-20261224-215129/after-t-r.png`
