---
status: testing
phase: 01-Registry 核心边界与真实持久化关口
source: [01-VERIFICATION.md]
started: 2026-12-24T22:20:00Z
updated: 2026-12-24T22:20:00Z
---

## Current Test

number: 1
name: REG-04 Native 全流程重启
expected: |
  重启后两条目标记录标题、原始顺序与恢复顺序、排序结果及非零 `scrollTop` 与退出前一致，全部 `2 + N` 条登记目录无重复记录；观察表填写人工确认值后标记通过。
awaiting: user response

## Tests

### 1. REG-04 Native 全流程重启
expected: 重启后两条目标记录标题、原始顺序与恢复顺序、排序结果及非零 `scrollTop` 与退出前一致，全部 `2 + N` 条登记目录无重复记录；观察表填写人工确认值后标记通过。
result: [pending]

### 2. REG-07 Native 无变化不写
expected: 四种无变化操作后 `updated_at` 与 `value` 与操作前完全一致，无真实存储写入；观察表填写人工确认值后标记通过。
result: [pending]

### 3. REG-05 Web 全流程恢复
expected: 重载/重开后 `workspace-registry.v1` 文档与界面状态（两条目标记录标题、原顺序/恢复顺序、排序结果、非零 `scrollTop` 同值恢复及全部 `2 + N` 条无重复目录）从 localStorage 完整恢复；观察表填写人工确认值后标记通过。
result: [pending]

### 4. REG-07 Web 无变化不写
expected: 四种无变化操作前后同一 localStorage 值逐字节完全一致（无真实写入）；观察表填写人工确认值后标记通过。
result: [pending]

### 5. REG-06 真实 server scope 隔离
expected: 各 scope 只读写自己的 Registry 文档；记录、标题、顺序、非零 `scrollTop` 互不共享，切回各自恢复且各自 `2 + N` 条目录唯一无重复；对比表填写人工确认值后标记通过。
result: [pending]

### 6. 验收结论签核与状态一致性
expected: 四项真实宿主证据均有人工验收确认的实际观察值；未执行项如实标注阻塞原因；既有 `模型/Story 证据` 与 `构建/检查证据` 等级未升级；需求状态与人工验收结论一致。
result: [pending]

## Summary

total: 6
passed: 0
issues: 0
pending: 6
skipped: 0
blocked: 0

## Gaps
