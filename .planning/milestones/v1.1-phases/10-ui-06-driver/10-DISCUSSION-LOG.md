# Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2027-01-01
**Phase:** 10-UI-06 添加后自动打开显式状态机与边缘 driver
**Areas discussed:** 用户接管取消边界

---

## 用户接管取消边界

| Option | Description | Selected |
|--------|-------------|----------|
| 显式意图信号 (Recommended) | 路由/tab 切换、编辑当前草稿或会话输入框内容、手动打开另一个会话/草稿、再次有效 Add 替换 attempt 时取消；单纯移焦点、滚动、展开/折叠行不取消。对话框/菜单按已锁 AOP-11 只延后不取消。 | ✓ |
| 再加输入框获焦 | 在上一项基础上，即使还没输入内容，只要焦点进入草稿/会话输入框也立即 disposed，避免稍后抢走正在准备输入的焦点；代价是点一下输入框也会取消自动打开。 | |
| 任何主动操作都取消 | 等待期间任何不在自动流程内的键盘/指针操作（含滚动、展开/折叠、拖拽）都取消；只保留已锁的对话框/菜单延后规则。最保守，但误取消更多。 | |

**User's choice:** 显式意图信号 (Recommended)
**Notes:** 用户随后表示其余灰区由 agent 按最优方式完成（“你能否按照你认为的最优的方式来做完”），因此剩余选择记录在 CONTEXT.md 的 Agent Discretion（D-02..D-10）中。

---

## the agent's Discretion

- 目录选择器再次打开时延后自动打开、取消 picker 仅 token 隔离 no-op（D-02）。
- 草稿分支沿用官方 `open_draft_in` 复用/切目录与 `focus_session_entry` 焦点策略（D-03）。
- 恢复行清理内存-only waterline 回基线（D-04）。
- 打开目标/确定性 pre-check/真实 dispatch bool（D-05）。
- `loaded_rows` 就绪守卫、Driver-A 一次性 `session.list`、availability settle 与 ≥1 帧 settle（D-06）。
- `after_stream` 顺序、`ADD_OPEN_WAKE_KEY`、dispose 接线与 `add_close` 合并（D-07）。
- `add_open.rs` 模块边界、host 接口扩展与 `actions.rs` 2 行委托（D-08）。
- Story variant 10 append-only + `v11.rs` 极紧预算下的空白压缩策略（D-09）。
- 零 git 提交/零测试/证据分级纪律（D-10）。

## Deferred Ideas

- 无新增延期项；Phase 11/12 既有延期保持原样。
