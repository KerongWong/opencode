---
quick_id: 261230-jnp
slug: short-path-display-layer-feasibility-spi
status: complete
completed: 2026-12-30
---

# `@` 短路径显示层可行性 Spike 报告

## 结论

**条件可行（条件受限，不能直接按“纯显示层”落地）。**

Pinned Rune `591bc51` 已具备：
- 静态文本 pill 样式和按 id 的字段 pill 样式/图标/复制回调；
- 编辑器显示替换 `TextEdit::set_replacements`（模型文本不变）；
- `El::selection_copy` 自定义选区复制钩子；
- Undo/Redo、光标、退格、IME preedit 相关的显示变换基础设施与测试。

关键缺口有两个：
1. **没有 pill 独立显示标签 API**。`Mark::Pill(String)` 只保存 id，pill 标签就是编辑器的 `text` 本身；而 `display_pills` 要求显示区间字节长度与模型 pill 完全相等，因此用 `set_replacements` 把完整 `@path` 缩短后，pill chip/icon/style 会被直接丢弃（`rune-edit/src/display.rs:376-411`，条件在 `:404-407`）。
2. **没有 pill/静态文本的逐 pill `title/help`/`data-path` API**。`PillStyle` 只有颜色、icon、ring、radius、padding、margin，没有 help/title（`rune-el/src/el.rs:269-280`）；`El::help` 是整元素提示，静态文本的按范围提示只能用 `Link::help`，会引入交互/视觉元素。

因此：
- **若坚持完整 `@path` 留在编辑器模型文本中 + 仅在显示层缩短**：wire、copy、Undo/Redo、光标/IME/偏移语义最好，但 composer path pill 的既有 chip/icon 样式会丢失；需要 Rune 提供“带独立显示标签的 pill”能力（改 pinned 版本，当前约束不允许，按 MENT-07 应单独立项）。
- **若允许把短标签写入 pill 的文本、把完整路径放在 pill id 中**：可用 pinned Rune 现有 API 保留样式/图标，但 composer 模型/光标偏移就是短标签偏移，wire/echo/copy/paste/upload metadata 都要从 id 重建完整路径；并且 `Wire::display`/`displayText` 会携带短标签，存在与 MENT-04 字面约束冲突的风险。
- **已发送消息的短标签显示**：可完全在 `opencode-kit::mention` + `session-view` 显示层完成（重写 `bubble_marks` 输出和范围映射 + `user_parts`/`user_markdown` 渲染），无需改 Rune；但 `title/help`/`data-path` 需单独决策。

---

## 一、Pinned Rune 实际 API 核对

环境：`packages/desktop/Cargo.lock:2314` 等固定在
`591bc516d500b169855c176a50eab40f38c11dec`；本地 checkout 为
`C:/Users/theso/.cargo/git/checkouts/rune-c9b805e9ed8a3730/591bc51`。

### 确实存在的符号

| 能力 | 符号 / 证据 |
| --- | --- |
| 字段 pill 插入（标签就是文本） | `TextEdit::insert_pill(id, label)` `rune-edit/src/pills.rs:23`；`replace_with_pill(range, id, label)` `:38` |
| pill 只存 id | `Mark::Pill(String)` `rune-edit/src/model.rs:29` |
| 字段 pill 查询 | `TextEdit::pills()` `rune-edit/src/pills.rs:7` |
| 字段 pill 样式 | `El::pill_style` `rune-el/src/el/text/pills.rs:196`；`pill_icon` `:139`；`pill_image` `:167`；`pill_inline_image` `:224` |
| pill 复制载荷 | `El::pill_copy_text` `rune-el/src/el/input.rs:392`；`selected_with_pills` `rune-edit/src/pills.rs:200` |
| pill 事件 | `on_pill_press` / `on_pill_secondary` `rune-el/src/el/text/pills.rs:224,238`（字段）；静态 pill 仅样式 `rune-el/src/el/pills.rs:27,33` |
| 显示层替换（不改模型/不记 Undo） | `TextEdit::set_replacements` / `with_replacements` `rune-edit/src/display_map/edit.rs:264,278`；`set_concealed` `:220` |
| 显示替换的交互语义 | 原子光标步进 `rune-edit/src/display_map/tests.rs:338`；退格/删除/输入/复制保留模型字节 `:377`；IME preedit/词移动 `:451`；Undo/Redo 重放 marks+transforms `rune-edit/src/history/edit_tests.rs:325` |
| 静态文本逐范围复制钩子 | `El::selection_copy` `rune-el/src/el/text/selection.rs:144`；`TextSelection`/`SelectedText` API `rune-el/src/runtime/text_selection.rs:15-90` |
| 静态文本链接提示 | `Link::help` `rune-text-types/src/span/link.rs:92` |

### 关键缺失 / 不匹配

1. **没有 `pill_label` / `pill_display` / `PillLabel` 等独立 pill 显示标签 API**（pinned checkout `rg` 无相关公开符号）。`PillStyle` 字段见 `rune-el/src/el.rs:269-280`，不含 help/title。
2. **`display_pills` 会丢弃长度变化的替换 pill**：
   `rune-edit/src/display.rs:404-407` 要求
   `map.map_range(s, e)` 得到单个范围且 `(de - ds) == m.end - m.start`；
   短标签导致长度变化 -> 返回 `None` -> `sync_input_pills` 不再构造 `PillChip`（`rune-el/src/el/text/pills.rs:296-...` 调用 `display_pills()` 于 `:313`）。
3. **`selected_with_pills` 只替换完整选中的 pill**：文档与实现明确“部分覆盖的 pill 保持纯文本” `rune-edit/src/pills.rs:183-190,219`；测试 `rune-edit/src/pill_copy_tests.rs:4` 等也覆盖此行为。
4. **无 pill 自定义测量/布局回调**：chip 宽度由 label 文本宽度 + `PillStyle::extra_width` 固定计算（`rune-el/src/el/pills.rs:647-657`），没有“显示标签与测量分离”的接口。
5. **显示变换下 IME 认证路径被禁用**：`certified_preedit_display` 在有 display transforms 时返回 `None`（`rune-edit/src/ime_tests.rs:221-227`）；虽存在 preedit display map 兜底，仍需真实 IME 验证。

---

## 二、现有接入点（最小改动面）

### 1. Composer 插入与样式
- `features/mentions/src/lib.rs:735-762`：`pick()` 用 `composer.replace_with_pill(at..caret, item.key.clone(), &item.content)`，`content` 当前是 `@` + 完整路径。
- `features/mentions/src/index.rs:221-249,473-480`：file/reference 搜索项 `key = "file:" + path`，`content = "@" + label`（label 是相对/alias 路径）。
- `features/mentions/src/wire.rs:102-180`：`wire_resolved_inner` 取 `shown = &text[range]`，file/reference 的 wire `content` 直接使用 `shown`；`files[].uri` 已从 id 的完整路径构造（`:148-166`）；marks 按 wire 文本计算（`:142`）。
- `session-view/src/composer/view.rs:479-490`：挂载 `pill_style(composer_pill_style(..))`、`on_pill_secondary`、`on_input_copy(pills::copy)`。
- `session-view/src/user_parts.rs:54-107`：`mention_style` 按 kind 保留 icon/chip；`composer_pill_style` 按 pill id 解析 kind/attachment。
- 文件 path pill 当前没有 hover/help：`apps/desktop/src/shell/view/composer.rs:672-680` 的 `composer_on_pill_secondary` 只处理 `session:` pill，其余返回 false。

### 2. Composer 复制/粘贴与回显
- `session-view/src/composer/pills.rs:58-88`：`copy_inner` 使用 `edit.selected()`（当前显示文本）+ `edit.pills()` 构造不透明 HTML；`:95-148` 的 `paste_own_pills` 用 `edit.insert_pill(id, &clean[range])` 恢复 pill。
- `features/mentions/src/badge.rs:53-91`：`echo_resolved` / `echo_mentions` 基于 composer 文本和 pill range 生成 pending 本地 echo marks。
- `features/mentions/src/wire.rs:53-60`：`Wire` 含 `text`（完整 wire 文本）、`display`（as-typed）、`files`、`marks`；`apps/desktop/src/session/inbox/send.rs:269-400` 将 `wire.display` 作为 `Prompt.display_text` 发出（`opencode-kit/src/prompt.rs:151-157,385` 写入 `displayText` metadata），并 `echo_wire_mentions` 记录 `wire.marks`；本地 echo 展示 `wire.text`（`:608-616`）。

### 3. 已发送消息 mention 渲染
- `opencode-kit/src/mention.rs:643-683`：`bubble_marks` 从完整 body + `UserMention` 生成展示文本和 `BubbleMark` 范围（当前 file mention 只去掉 `@`，不缩短路径）。
- `session-view/src/user_parts.rs:198-266`：`bubble_badges` 把 marks 转为静态 `PillStyle` 列表；无 file mention 的 help/title。
- `session-view/src/timeline/parts.rs:164-196`：plain bubble 用 `text(shown).pills(badges)`；`parts.rs:91-124` 的 `copy_prompt_button` 复制原始 `body`（已保留完整 `@path`）。
- `session-view/src/timeline/user_markdown.rs:105-169`：markdown bubble 只重写 `@session:ses_...`，recorded file mentions 只收集 range 用 `Highlight` 画 chip；`:410-438` 重映射 ranges；`:481-488` 的 `selection_copy` 仅当选中所有文本均为 whole/empty 时返回原始 body。
- `session-view/src/timeline/parts.rs:408-427`：markdown 与普通 bubble 两条路径并存，MENT-03 需同时覆盖。

---

## 三、MENT-01..08 逐条判断

| 条款 | 判断 | 说明 / 证据 |
| --- | --- | --- |
| MENT-01 纯函数 | ✅ 可满足 | 与 Rune 无关；`features/mentions` 纯 Rust 计算 basename/后缀，按 draft/单条消息作用域；缓存键按内容 hash。 |
| MENT-02 composer 显示 | ⚠️ 条件可行 | **方案 A**：完整路径留模型 + `set_replacements` 缩短 -> 标签正确，但长度变化导致 `display_pills` 丢弃 chip/icon/style（`display.rs:404-407`），不满足“保留 `@` 类型图标/样式”。**方案 B**：pill 文本直接写 `@短标签`，id 存 `file:<完整路径>` -> `pill_style`/`pill_icon` 可用（`text/pills.rs:196,139`），但模型/光标偏移变成短标签偏移（偏离“显示层投影完整路径范围”）。两方案都缺逐 pill `title/help`（`PillStyle` 无 help，字段 pill 无 hover tooltip API）；搜索列表保持完整路径、附件/`agent`/`skill`/`session` 不变容易满足。 |
| MENT-03 消息显示 | ⚠️ 条件可行 | 普通 bubble 可在 `bubble_marks` 输出短标签并保留完整路径元数据，`text(shown).pills(badges)` 继续画既有 chip；`parts.rs:188-192`。markdown bubble 需在 `prepare_mentions` 中增加 file mention 重写 + range 重映射，改动较大但无需改 Rune。**但** `PillStyle`/静态 `El::pills` 无 per-pill help/title，Rune 桌面端也无 `data-path` 属性；现有 file mention 本就没有 tooltip。要满足完整路径 help 只能改用 `Link::help`（引入 link 交互/视觉，违背“不新增元素”）或扩展 Rune。 |
| MENT-04 数据完整性 | ⚠️ 条件可行 | 方案 A：模型文本、wire、提交、files URI、body、本地 echo marks 全保留完整 `@path`，天然满足。方案 B：必须在 `wire_resolved_inner` 用 id 重建 `@完整路径`（当前 `shown` 来自文本，`wire.rs:124-166`），且 `Wire::display` 当前是 typed text（会变短标签）并作为 `displayText` 发给服务端（`send.rs:397`、`prompt.rs:385`），有把短标签写入服务端 metadata 的风险；`files[].uri` 已按 id 构造不受影响。两条路都无需改协议/`packages/core`。 |
| MENT-05 复制/选区 | ⚠️ 条件可行 | Composer：现有 `on_input_copy` + `selected_with_pills`/`pill_copy_text` 可输出完整 `@path`；当前 `pills::copy` 用 `edit.selected()`，方案 B 下会复制短标签，需改用它并同步 opaque paste（`pills.rs:58-148`）。注意 `selected_with_pills` 仅替换完整覆盖的 pill（`rune-edit/src/pills.rs:183-190,219`），部分选中仍回退 label。已发送消息：`El::selection_copy` 可在 `SelectedText` 范围上做原子映射，把落在短标签中间的选区扩成完整 `@path`；当前 `user_markdown.rs:483` 只处理 whole/empty，plain bubble 尚未挂 hook，两路都需补。Copy message 已复制原始 body（`parts.rs:91-124`）✅。 |
| MENT-06 编辑器交互 | ✅/⚠️ | 方案 A：Rune 测试覆盖原子光标步进/退格/删除/输入/复制保留模型字节（`display_map/tests.rs:338,377`）、Undo/Redo 恢复 marks+transforms（`history/edit_tests.rs:325`）、IME preedit（`:451`），偏移语义最好；但 pill chip 仍丢。方案 B：现有 pill 原子性、Undo 恢复 `Mark::Pill(id)`、退格删除整 pill 均保留；id 保存全路径身份；但偏移是短标签偏移，wire/echo 需重算。继续输入不重开 `@` 菜单依赖现有 pill 范围排除逻辑（`features/mentions/src/lib.rs:746-761`），与标签长短无关。Own-pill copy/paste 需同时保存完整路径载荷与恢复短标签；附件 pill 机制可兼容。 |
| MENT-07 实现边界 | ⚠️ 条件可行 | 可只在 `features/mentions`、`session-view`、composer、`opencode-kit::mention` 改动，pinned Rune 版本不变。但“优先显示层/编辑器 pill 标签能力”在 pinned Rune 上无法同时满足完整模型文本 + pill chip；若需要通用最小“pill display label”接口，属于 Rune 上游能力，按约束应单独立项评估，不能改 pinned rev。 |
| MENT-08 性能/稳定性 | ✅ 可满足（需实现注意） | 标签计算纯函数 O(n log n) 可缓存；`set_replacements` 每次调用会 `forget_display_maps`（`display_map/edit.rs:223-224,270`），不能在每帧重建，必须按 draft/消息变化更新；Rune 的 display map 本身有缓存（`display_map/edit.rs:382-405`）。Rune `set_replacements` 会按 char boundary 归一化，桌面侧仍须对空短标签/控制字符/Windows 长路径做防御。 |

---

## 四、建议方案

1. **不要把“纯显示层 + 保留现有 composer pill 样式”作为当前可交付方案**：pinned Rune 缺 pill 独立显示标签，`set_replacements` 会让 `display_pills` 丢弃 chip。
2. **若未来立项实现**：
   - **首选**：推动/等待 Rune 增加最小可复用的“pill display label（显示标签与模型标签分离，测量/复制/选区沿用模型文本）”能力；桌面侧使用完整 `@path` 模型 + `set_replacements`/新接口，wire、files URI、body、本地 echo marks 保持现状，符合 MENT-04/05/06/07 原意。
   - **不改 pinned Rune 的降级方案**：采用 **方案 B**（pill 文本 `@短标签`，id = `file:<完整路径>`），改动点：
     - `features/mentions`: `mention_labels` 纯函数；`pick` 用短标签插入；`wire_resolved_inner` 对 file/reference 从 id 重建完整 `@path`，不要用 `shown`；处理 `Wire::display`/`displayText` 与本地 echo 映射；
     - `session-view/composer`: `pill_style` 继续按 id；`pills::copy` 用 `edit.selected_with_pills` 输出完整 `@path` 并把完整路径/短标签都带入 opaque paste；`paste_own_pills` 恢复短标签 + 原 id；
     - `session-view` 消息：`opencode-kit::mention::bubble_marks` 输出短标签文本/范围并保留完整路径元数据；`user_parts` + `user_markdown` 两条渲染路径消费；补 `selection_copy` 的原子全路径恢复；`Copy message` 保持复制原始 body；
     - 显式记录与 MENT-02 tooltip、MENT-04 字面“显示层投影全路径范围”、MENT-06“完整路径偏移语义”的偏差及风险。
3. **已发送消息显示层**可先独立落地（不依赖 composer 方案）：普通 bubble + markdown bubble均输出短标签并映射 range，保留完整 body 供 copy；tooltip/data-path 待单独立项确认（Rune `Link::help` 或上游 pill help 能力）。
4. **验证清单（未来实现时）**：真实输入法组合输入（尤其 `set_replacements` 激活时）、Undo/Redo 跨 pill、部分选中 pill 复制、短标签与完整路径偏移映射、Windows 混合分隔符/根路径/长路径、消息 markdown 重写后的选区/搜索/复制、性能缓存失效测试。

## 五、主要风险

- `display_pills` 长度相等硬约束：缩短替换会静默失去 pill chip/icon，且难以通过桌面侧绕过。
- per-pill `title/help` 与 `data-path` 在 pinned Rune 桌面端不存在；用 `Link` 会改变交互/视觉语义，违反 MENT-03“不新增/删除既有元素”的严格解释。
- 方案 B 的 `displayText` 可能把短标签写入服务端消息 metadata；需确认服务端/会话记录契约或改为提交完整 display text。
- `selected_with_pills` 不原子替换部分覆盖 pill；已发送消息必须用 `selection_copy` 自定义映射才能做到“选区从短标签中间开始/结束仍输出完整 `@path`”。
- markdown 消息重写会与 protected spans、session link 重写、find/copy_source 映射交互，需要额外回归。
- `set_replacements` 使 `certified_preedit_display` 失效，IME 行为需真实环境验证；每帧调用会使 display map 缓存失效，需缓存标签与替换。

## 证据文件

- Pinned Rune 版本：`packages/desktop/Cargo.lock:2314`（`591bc516d500b169855c176a50eab40f38c11dec`）
- Rune checkout（`.../rune-c9b805e9ed8a3730/591bc51/`）：
  - `crates/rune-edit/src/pills.rs:7,23,38,200`；`crates/rune-edit/src/pill_copy_tests.rs:4`
  - `crates/rune-edit/src/model.rs:29`；`crates/rune-edit/src/display.rs:376-411`
  - `crates/rune-edit/src/display_map/edit.rs:220,264,278,382-405`
  - `crates/rune-edit/src/display_map/tests.rs:338,377,451`；`crates/rune-edit/src/history/edit_tests.rs:325`
  - `crates/rune-edit/src/ime_tests.rs:221-227`
  - `crates/rune-el/src/el.rs:269-280`；`crates/rune-el/src/el/pills.rs:27,33,647-657`
  - `crates/rune-el/src/el/text/pills.rs:139,167,196,224,238,296,313`
  - `crates/rune-el/src/el/input.rs:392`；`crates/rune-el/src/el/text/selection.rs:144`
  - `crates/rune-el/src/runtime/text_selection.rs:15-90`；`crates/rune-text-types/src/span/link.rs:92`
- 桌面接入点：
  - `packages/desktop/features/mentions/src/lib.rs:735-762`、`badge.rs:53-91`、`wire.rs:53-60,102-180`、`index.rs:221-249,473-480`
  - `packages/desktop/crates/opencode-kit/src/mention.rs:643-683`、`prompt.rs:151-157,385`
  - `packages/desktop/crates/session-view/src/user_parts.rs:54-107,198-266`
  - `packages/desktop/crates/session-view/src/composer/view.rs:479-490`、`composer/pills.rs:58-88,95-148`
  - `packages/desktop/crates/session-view/src/timeline/parts.rs:91-124,164-196,408-427`
  - `packages/desktop/crates/session-view/src/timeline/user_markdown.rs:105-169,410-438,481-488`
  - `packages/desktop/apps/desktop/src/session/inbox/send.rs:269-400`、`apps/desktop/src/shell/view/composer.rs:672-680`
  - 需求基线（只读核对）：`.planning/milestones/v1.0-REQUIREMENTS.md:120-127`、`docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md:236-251,308`
