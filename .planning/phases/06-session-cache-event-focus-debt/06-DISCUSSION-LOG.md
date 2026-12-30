# Phase 6: 会话缓存、事件桥与焦点恢复技术债清理 - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-30
**Phase:** 6-会话缓存、事件桥与焦点恢复技术债清理
**Areas discussed:** 模块边界与抽取, 去 stamp 抖动, 有界缓存淘汰, 事件桥与状态口径, 核对关闭与清理边界, 验证/Git

---

## 模块边界与抽取

| Option | Description | Selected |
|--------|-------------|----------|
| 新模块抽取（session_cache.rs + focus.rs） | session.rs/state.rs/row_view.rs 降行数并隔离职责 | ✓ |
| 原文件内联修改 | 不解决 789 行余量 11 行的硬顶风险 | |

**User's choice:** 自动决策（无用户提问；可逆技术选择）
**Notes:** 遵循 SUMMARY Phase 6 模块命名与 folder-shape 规则。

## 去 stamp 抖动

| Option | Description | Selected |
|--------|-------------|----------|
| 删除存储时钟字段，tx 现读 + 仅变化写回 | 消除每帧 registry_mut bump | ✓ |
| 继续用 Cell 缓存时钟 | 存在 prepare(0.0) 时钟毒化与陈旧输入标志风险 | |

**User's choice:** 自动决策
**Notes:** `poll_focus_restore` 保留 INGEST_HYDRATE 位置与提交时丢失追踪。

## 有界缓存淘汰

| Option | Description | Selected |
|--------|-------------|----------|
| 按 oldest epoch / recency-seq 淘汰 | 避免词法最小自驱逐与墓碑复活 | ✓ |
| 保持 BTreeMap 字典序淘汰 | 复现 WR-03 缺陷 | |

**User's choice:** 自动决策
**Notes:** 保留既有 cap/hysteresis 与 256 墓碑上限；WR-06 保留 live tombstone 过滤。

## 事件桥与状态口径

| Option | Description | Selected |
|--------|-------------|----------|
| form.created sid fallback + Activity root_of | 修复死代码路径且不增子行 | ✓ |
| 仅改 form.created，不处理子会话活动 | 子会话活动仍不标脏父行 | |

**User's choice:** 自动决策
**Notes:** 忽略 `""`/`global`；保留 shutdown 过滤；mode-off 早退；共享 mute-mask helper。

## 核对关闭与清理边界

| Option | Description | Selected |
|--------|-------------|----------|
| WR-01 核验 skipped / IN-03 核验 fixed / 其余 helper 延后 | 只读核验关闭，未用 helper 待功能落地后清理 | ✓ |
| 同时删除全部未使用 helper | 可能误删 Phase 11 需要的 entry_for_key | |

**User's choice:** 自动决策
**Notes:** disposition 仅用 open/fixed/skipped/deferred token 且同步 YAML/表/计数。

## 验证/Git

| Option | Description | Selected |
|--------|-------------|----------|
| 零自动化测试 + 分层证据 + 不执行 git add/commit | 遵守全局 AGENTS 与 packages/desktop 规则 | ✓ |

**User's choice:** 固定约束
**Notes:** 新增未跟踪 .rs 需手工只读守卫检查。

---

## Decided autonomously

[auto] [模块边界] — Q: "session/focus 抽取到哪里？" → Selected: "新建 session_cache.rs 与 focus.rs，row_view.rs 仅留 session row markup" (reversible technical — decided autonomously: 纯 crate 内私有重构，移动声明即可回退)
[auto] [去 stamp 抖动] — Q: "如何满足 WR-04 零每帧 bump？" → Selected: "删除 focus_clock/focus_user_input 存储字段，从 tx.clock()/tx.input_waiting() 现读，仅 next != before 写回一次，Idle 非 session 焦点零分配快退" (reversible technical — 局部签名/实现调整，行为由既有焦点恢复矩阵守护)
[auto] [缓存淘汰] — Q: "有界缓存如何淘汰？" → Selected: "tombstone 按 oldest epoch；row index/目录缓存按 recency/seq + 既有 cap 与 hysteresis" (reversible technical — 内部数据结构替换，JSON/UI 契约不变)
[auto] [事件映射] — Q: "form.created 与子会话活动怎么归属？" → Selected: "form.created 从 data.form.sessionID 取值并忽略空/global；仅 Activity 经 root_of 标脏父 root；保留 shutdown 过滤；mode-off 早退" (reversible technical — 适配器映射，可由 Story dirty trace 与真机状态观察验证)
[auto] [WR-01/IN-03] — Q: "已过时/已修复项怎么处理？" → Selected: "当前树只读核验后分别以 skipped 与 fixed 关闭 disposition，不动 react.rs/shell/tabs 且不扩宽 session_stamp" (reversible technical — 仅记录与只读核验，可随时重开复核)
[auto] [未使用 helper] — Q: "现在删还是稍后删？" → Selected: "仅移除 attempt 绑定与死字段；其余 helper 留到功能落地后零调用再删" (reversible technical — 后续 rg/clippy 兜底，避免误删未来使用者)
[auto] [IN-02 Story] — Q: "如何让 muted 场景不夸大？" → Selected: "status.rs 共享纯 mute-mask helper 供适配器与 Story 共用并修正标签" (reversible technical — 纯函数与 Story 文本调整，无持久数据影响)
[auto] [验证/Git] — Q: "验证方式与 Git 操作？" → Selected: "零新增自动化测试；build/clippy/guardrails/web-Check + 手工 untracked .rs 检查 + Story/真机 synthetic 证据；全程不执行 git add/commit" (reversible technical — 无仓库历史副作用，可重复验证)
