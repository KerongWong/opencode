# Roadmap: Workspace Registry v2

## Overview

本路线图围绕显式 Registry 工作区侧栏在新 Rust/Rune 架构上的落地展开。阶段 1 先关闭“Registry 核心边界与真实持久化关口”：校正文档与证据等级、确认 no-op/孤立 key 语义，并用阶段 2 已接线入口取得真实 native SQLite、Web localStorage、server scope 隔离与无变化不写的基线证据。之后依次交付会话投影与行状态、添加目录自动打开、水位线与折叠持久化、`@` 引用短路径、独立客户端修复，以及（在确认仍需要安装包的前提下）新打包链上的独立渠道身份。

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [ ] **Phase 1: Registry 核心边界与真实持久化关口** - 校正阶段状态、确认 no-op 语义并取得真实宿主持久化基线证据
- [ ] **Phase 2: 会话投影、事件与行状态** - 精确目录会话、行级实时刷新、状态优先级与双粒度时钟
- [ ] **Phase 3: 添加目录后自动打开** - 显式 `transitionAddOpen` 状态机自动展开并打开最近会话或草稿
- [ ] **Phase 4: 水位线与折叠持久化** - 内存态会话水位、注意力抬升与 Registry 折叠持久化容错
- [ ] **Phase 5: `@` 引用短路径** - 仅展示层缩短、复制恢复完整 `@path`、光标与 undo 语义
- [ ] **Phase 6: 独立客户端修复** - `packages/client` location alias 与 `.bun-cache` 忽略
- [ ] **Phase 7: 独立渠道与打包** - 在确认需要时按新 Rune 打包链实现 `projects` / `test` 渠道隔离

## Phase Details

### Phase 1: Registry 核心边界与真实持久化关口
**Goal**: 在继续阶段 3 或新增 Registry UI 之前，关闭 Registry 核心边界与真实持久化关口：校正阶段 1/2 文档与证据等级、确认并落实 no-op/孤立 `expanded` key 语义，并使用阶段 2 已有侧栏入口取得真实 native SQLite、Web localStorage、server scope 隔离与无变化不写存储的基线证据。
**Depends on**: Nothing (first phase)
**Requirements**: REG-01, REG-02, REG-03, REG-04, REG-05, REG-06, REG-07
**Success Criteria** (what must be TRUE):
  1. 阶段 1、阶段 2 与任务索引的状态准确区分模型/Story 证据、构建/检查证据与真实宿主证据，no-op 语义决策记录在独立阶段文档中。
  2. 对已移除记录的再次移除、不可登记路径、无匹配记录（含存在孤立 `expanded` key 时）的移除均为完全 no-op，不修改时间戳或 key、不返回 changed、不写存储；首次有效移除存在可见记录时设置 `removedAt`、清理自身 key 并写入。
  3. 通过真实 native 桌面宿主现有阶段 2 入口完成登记、重复登记、重命名、移除恢复、拖拽排序与滚动后完全退出重启，标题、原顺序/恢复顺序、排序结果与滚动位置保持且无重复记录。
  4. 真实 Web 宿主执行同一组操作后重载/重开页面可从 localStorage 恢复；两个真实 server scope 切换后各自文档互不共享并各自恢复；无变化操作不产生真实存储写入。
  5. 现有构建、clippy、Web 检查与 Story 记录保留其原始证据等级，不被升级为重启/持久化证明。
**Plans**: 4/4 plans executed
Plans:
**Wave 1**
- [x] 01-01-PLAN.md — 修正 remove 严格 no-op 语义与 Story No-op guard 可观察性

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 01-03-PLAN.md — Native 真实宿主 SQLite 重启与无变化不写基线记录

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 01-02-PLAN.md — 独立 no-op 决策记录与阶段文档证据等级校正
- [x] 01-04-PLAN.md — Web 恢复、无变化不写与两端 server scope 隔离基线记录

### Phase 2: 会话投影、事件与行状态
**Goal**: 为每个 Registry 行提供按精确目录过滤的会话列表、行级实时事件刷新，以及与基线一致的会话状态、相对时间和双粒度时钟。
**Depends on**: Phase 1
**Requirements**: PROJ-01, PROJ-02, PROJ-03, PROJ-04, PROJ-05, PROJ-06
**Success Criteria** (what must be TRUE):
  1. 同一 git 仓库的两个本地 clone 各自只显示本目录会话，子目录会话不混入；无会话行保留空态，首屏最多 50 条。
  2. 会话创建、归档、恢复、删除、重命名与活动事件只刷新对应可见行；未命中 ID 的事件不触发全局重扫；重连整表加载，展开未加载行懒加载且不阻塞渲染。
  3. 非空会话响应按同一目录 key 校准服务端拼写，空响应回退本地归一，不跨行串用。
  4. 状态优先级 `failed > approval > input > working > unread > idle`、图标/语义颜色/sr-only 文案以及 `now/Nm/Nh/Nd` 时间桶边界与原始规格一致，未来时间被钳制。
  5. 仅当可见 `working` 行存在时运行秒级时钟；点击会话以预览 tab 打开并保留预览升级行为，既有行菜单行为不回归。
**Plans**: TBD

### Phase 3: 添加目录后自动打开
**Goal**: 把“添加目录”扩展为显式、可取消、不阻塞侧栏的自动流程：登记后展开该行，等待会话数据，打开最近会话或创建草稿。
**Depends on**: Phase 2
**Requirements**: ADD-01, ADD-02, ADD-03
**Success Criteria** (what must be TRUE):
  1. 添加有历史会话的目录后自动展开该行并打开最近会话。
  2. 添加空目录后自动展开并新建、打开草稿。
  3. 快速连续 Add 时先前 attempt 的异步结果失效，只有最后一次 attempt 能触发打开。
  4. 10 秒超时、打开失败与侧栏销毁均静默终止且无陈旧副作用，之后仍可再次 Add，不弹错、不阻塞侧栏。
**Plans**: TBD

### Phase 4: 水位线与折叠持久化
**Goal**: 实现完整的会话水位内存行为，并把行展开状态统一接入 Registry 持久化文档与容错解码，在首个真实折叠入口完成真实宿主证据。
**Depends on**: Phase 3
**Requirements**: WATER-01, WATER-02, WATER-03, WATER-04, WATER-05, WATER-06
**Success Criteria** (what must be TRUE):
  1. 默认显示 5 条，`Show N more` 每次 +5，剩余不超过 5 时一次全部展开并隐藏按钮；总数不超过 5 不折叠；没有 `Show less`。
  2. `working`、`approval`、`input` 或 active 会话在首 50 条内时自动抬升水位，`unread` / `failed` / `idle` 不抬升；稳态零写入；折叠重置后不被立即顶回；水位不持久化。
  3. 行展开/折叠与 Add 后自动展开统一使用 Registry `expanded` 映射并跨重启保持；未操作行仍折叠，不可用行不能展开；折叠时删除对应 key。
  4. 旧文档或损坏的 `expanded` 只丢失非法项或回退空映射，不丢 `entries` / `scrollTop`。
  5. 首个真实折叠写入入口接入时，真实宿主验证展开写入、折叠删除、移除清理、跨 server 隔离以及孤立 key 组合下的完全 no-op。
**Plans**: TBD

### Phase 5: `@` 引用短路径
**Goal**: 仅在展示层缩短文件引用并在同一 draft 或同一消息内消歧；复制、正文、wire、模型输入与提交始终保持完整 `@path`。
**Depends on**: Phase 4
**Requirements**: MENT-01, MENT-02, MENT-03, MENT-04, MENT-05
**Success Criteria** (what must be TRUE):
  1. 同一作用域唯一 basename 显示 basename，多个同名文件显示最短可区分后缀；根路径与尾分隔符不退化，大小写敏感。
  2. 已发送消息与 composer file pill 显示短标签，`title` / `data-path` / 数据结构保留完整路径；提交与 wire 始终使用完整 `@path`。
  3. 从短标签任意位置复制消息选区都恢复完整 mention；mention 后继续输入正文不会重开 `@` 菜单，undo 与光标偏移保持正确。
  4. 全局 workspace 同名消歧、wire/正文格式变更与 TUI/core/server 改动保持排除。
**Plans**: TBD

### Phase 6: 独立客户端修复
**Goal**: 迁移仍适用于当前 `dev` 的小型独立修复，不夹带 Registry UI 或旧架构实现。
**Depends on**: Phase 5
**Requirements**: CLIENT-01, CLIENT-02, CLIENT-03
**Success Criteria** (what must be TRUE):
  1. `packages/client` location 资源具备 canonical → requested alias 注册表，`agent` / `vcs` 在客户端与服务端路径拼写分叉时仍能解析。
  2. 回归测试覆盖 canonical/requested 双向场景，包括 Add-folder 自动打开草稿后 agent 可解析、分支可显示、提交不被 `agentMissing` 永久阻塞。
  3. 未启用 alias 的资源行为与公开接口不变；`.bun-cache` 被 git 忽略且不删除已有用户文件；`script/check-greys.ts` 不重复迁移。
**Plans**: TBD

### Phase 7: 独立渠道与打包
**Goal**: 在用户确认仍需要独立安装包的前提下，按新 Rune 打包链现状重新设计并实现可与官方并存的 `projects` / `test` 渠道身份与服务隔离，不复活旧 Electron 打包链。
**Depends on**: Phase 6
**Requirements**: PKG-01, PKG-02, PKG-03, PKG-04
**Success Criteria** (what must be TRUE):
  1. 渠道身份、协议、端口、数据库与注册文件命名由 channel 派生；默认 channel 未设置或无法识别时选择 `projects`，且无自动更新源。
  2. 捆绑 CLI 使用同一 channel 构建；构建期校验实际 CLI 版本与预期一致，服务探测遵循同一命名规则。
  3. 各渠道可与官方应用并存，不覆盖应用 ID、协议、快捷方式或卸载身份；Registry 重命名不写 `project` 表 `name` / `icon`。
  4. 在新 Rune 打包链支持的平台完成构建与安装/启动人工验收；若阶段 8 未获确认或链条尚不支持，明确标记未实施/未验证，不用旧 Electron 结果替代。
**Plans**: TBD

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3 → 4 → 5 → 6 → 7

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Registry 核心边界与真实持久化关口 | 4/4 | In Progress | - |
| 2. 会话投影、事件与行状态 | 0/TBD | Not started | - |
| 3. 添加目录后自动打开 | 0/TBD | Not started | - |
| 4. 水位线与折叠持久化 | 0/TBD | Not started | - |
| 5. `@` 引用短路径 | 0/TBD | Not started | - |
| 6. 独立客户端修复 | 0/TBD | Not started | - |
| 7. 独立渠道与打包 | 0/TBD | Not started | - |
