---
phase: 04
review: 04-REVIEW.md
titles: json
findings:
  - id: WR-01
    severity: warning
    disposition: open
    title: "折叠状态下 Registry 的 Open tabs 标题不响应 `session.renamed` 事件"
  - id: WR-02
    severity: warning
    disposition: open
    title: "`form.created` 活动事件映射不可达（空 `sid` 被提前丢弃），且非 root 子会话事件也不命中行索引"
  - id: WR-03
    severity: warning
    disposition: open
    title: "有界会话缓存的淘汰策略按字典序而非时间，可丢弃最近 tombstone/活跃映射并触发重载抖动"
  - id: IN-01
    severity: info
    disposition: open
    title: "`project::is_visible_row` 未被使用且过滤条件在 `group_for_directories` 重复实现；`sessions.rs` 存在无意义绑定"
  - id: IN-02
    severity: info
    disposition: open
    title: "Story 中 \"muted\" 场景并未实际观察 mute 屏蔽，证据标签夸大覆盖范围"
  - id: IN-03
    severity: info
    disposition: open
    title: "`restore_focus` 用字符串前缀匹配目录 key，含 `:` 的 POSIX 目录名会命中错误工作区"
  - id: IN-04
    severity: info
    disposition: open
    title: "`ScrollState` 仍是布尔/单元组合的隐式状态机，本轮继续增加 `restore_ignore` 而未按项目规则收敛"
open: 7
total: 7
recorded: 2026-12-28T06:10:00.000Z
---

# Phase 04: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-01 | warning | open | - |
| WR-02 | warning | open | - |
| WR-03 | warning | open | - |
| IN-01 | info | open | - |
| IN-02 | info | open | - |
| IN-03 | info | open | - |
| IN-04 | info | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
