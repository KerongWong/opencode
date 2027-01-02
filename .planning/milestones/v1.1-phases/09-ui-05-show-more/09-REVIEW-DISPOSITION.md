---
phase: 09
review: 09-REVIEW.md
titles: json
findings:
  - id: WR-01
    severity: warning
    disposition: open
    title: "移除工作区后 `ScopeState.waterlines` 条目残留，重新添加同一目录继承旧水位"
  - id: WR-02
    severity: warning
    disposition: open
    title: "Show more 按钮非点击卸载时不在焦点恢复状态机内，键盘焦点可能悬空"
  - id: IN-01
    severity: info
    disposition: open
    title: "`WaterlineState.required` 在所有写入路径中与 `auto_high` 恒等，属于冗余状态字段"
  - id: IN-02
    severity: info
    disposition: open
    title: "从未抬升/点击过的行在折叠时仍写入默认等价的 `stored = 5` 条目"
  - id: IN-03
    severity: info
    disposition: open
    title: "`lift` 提交阶段重复实现 `apply_lift` 的写入，生产路径绕过已导出纯 helper"
  - id: IN-04
    severity: info
    disposition: open
    title: "`show_more_row` 硬编码行高 `28.0`，与 `row_view::SESSION_ROW_H` 重复"
  - id: IN-05
    severity: info
    disposition: open
    title: "`shown < total`（是否渲染 Show more）在 `view.rs` 与 `focus_order` 两处重复维护"
  - id: IN-06
    severity: info
    disposition: open
    title: "Story variant 9 的 fixture reset 调用应用级 poll 并修改共享槽位，超出 Story 局部副作用约束"
open: 8
total: 8
recorded: 2027-01-01T05:29:06.690Z
---

# Phase 09: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-01 | warning | open | - |
| WR-02 | warning | open | - |
| IN-01 | info | open | - |
| IN-02 | info | open | - |
| IN-03 | info | open | - |
| IN-04 | info | open | - |
| IN-05 | info | open | - |
| IN-06 | info | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
