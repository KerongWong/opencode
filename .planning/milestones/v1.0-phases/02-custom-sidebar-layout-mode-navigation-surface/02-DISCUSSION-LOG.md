# Phase 2: Custom Sidebar Layout Mode & Navigation Surface - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-27
**Phase:** 2-custom-sidebar-layout-mode-navigation-surface
**Areas discussed:** Open tabs strip 视觉形态（其余为自动决定的可逆技术项）

---

## Open tabs strip 视觉形态

| Option | Description | Selected |
|--------|-------------|----------|
| 纵向紧凑行首段 | 列表区第一段，“Open tabs”小标题下逐行显示图标 + 单行标题 + 当前高亮；与下方行共用列表视觉语言，窄侧栏无需横向滚动，占用更多垂向空间 | ✓ |
| 顶部横向 chip 条 | 列表顶部单行横向滚动 chip；高度更小更像浏览器标签条，但窄侧栏下需横向滚动/截断 | |

**User's choice:** 纵向紧凑行首段
**Notes:** 用户偏好列表行语言与窄侧栏可用性，选择当前实现对应的纵向紧凑行首段。

---

## Decided autonomously

| Area | Question | Decision | Why cheap to undo |
|------|----------|----------|-------------------|
| 现有实现基线 | 如何处理已有未提交实现？ | 保留并核对/补齐 Phase 2 缺口 | 仅审计与局部修补，可随时调整 |
| 导航抽象 | 如何接入自定义列表导航？ | 复用 `NavSurface::Registry` 并穷举分派 | 局部枚举/分支改动 |
| 设置预览 | 第三卡片预览如何设计？ | 复用官方卡片样式 + 可区分 mini custom-sidebar 图示 | 仅视觉布局 |
| 宿主适配 | 宿主接入结构？ | 薄 object-safe `WorkspaceRegistryHost` + StateSlots + 官方能力注入 | 适配层局部实现 |
| 存储门控 | 持久化如何实现？ | 现有 StoragePort + 每 scope 显式水合门，未选模式零读写 | 内部协调逻辑可扩展 |
| 测试与证据 | Phase 2 如何验证？ | 不新增 packages/desktop 自动化测试；模型/Story + build/check 证据，真实宿主关口留给 Phase 3/5 | 验证流程约定 |

## the agent's Discretion

- 设置卡片预览具体图形细节、Story/测试触发键位与显示文案细节、导航消费点审计顺序由 agent 按现有代码约定处理
- 所有 Phase 2 需求（PLUGIN-01/03/04/05、SET-01..06、UI-01、VIS-03、X-01、X-04、REQ-layout-settings-entry）与 A-1 已锁定语义按 ROADMAP/REQUIREMENTS/设计文档执行，无需再次确认

## Deferred Ideas

- 无新增延后项；既有 D2–D5 延后范围保持原样
