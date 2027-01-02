# Phase 7: 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝 - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-31
**Phase:** 7-显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝
**Areas discussed:** 滚动恢复策略 (DC-14), 模块结构与两阶段调度 (after_stream), DialogState 穷尽 helper 与 apply_change 接缝, Cross-phase REQUIREMENTS decision locks

**Mode:** `$gsd-autonomous` Smart Discuss (`INTERACTIVE` unset). No interactive user prompts were needed: every candidate grey area was either already locked in `REQUIREMENTS.md` (`DC-01..16`, `DC-20`, `DC-24..26` — including `DC-14` Option A locked at `REQUIREMENTS.md:11,85,123`), Fixed in ADR/`SUMMARY.md`, planner-default per `SUMMARY.md:215`, or a reversible technical choice decided autonomously below.

---

## 滚动恢复策略 (DC-14)

| Option | Description | Selected |
|--------|-------------|----------|
| Option A (`DC-14` Option A) | Bounded `max`/`source`-aware auto-retry (`<= 2.0s` logical window + finite retries + keyed wake only in flight); hard cancel on `Direct`/`Momentum`/input persisting user offset; programmatic/clamp offsets never persisted; `03-IN-03` `fixed` only after real-host verification | ✓ |
| Option B (one-shot clamp) | Keep one-shot restore on mount only, no late-growth retry; `03-IN-03` `skipped` | (Superseded by `REQUIREMENTS.md:11,85,123` Option A lock) |

**Resolution source:** `.planning/REQUIREMENTS.md` Decision Locks line 11, `DBT-01` line 85, verification matrix line 123 (already single-branch Option A). ROADMAP Phase 7 retained legacy Option B branch prose; REQUIREMENTS is authoritative for the chosen branch (`autonomous-smart-discuss` skip-already-decided rule). User also explicitly instructed "按照你认为最优的方式来处理".

---

## Cross-phase locked decisions check

Checked `REQUIREMENTS.md:10-17` against research `ask user` list (`SUMMARY.md:212`): `DC-13` (A), `DC-14` (A), `DC-15` (Option B + write protection), `DC-16` (A + cached health), `DC-20` (Definition A), `DC-24` (AddedNew+Restored), `DC-25` (silent reuse), `DC-26` (await availability settle) are ALL already single-valued in `REQUIREMENTS.md`. Recorded in Phase 7 `CONTEXT.md` so subsequent Phase 8/10/11/12 Smart Discuss reads them as locked prior decisions and never re-asks.

## Decided autonomously

- [auto] [滚动模块] — Q: '新滚动状态机放哪个文件、ScopeState 如何持有？' → Selected: '单字模块 scroll.rs + ScopeState 内 RefCell<ScrollState>，纯 step 不碰 Tx/host/storage' (reversible technical — decided autonomously: 内部私有模块归属与借用方式，改起来只涉及本 crate 编译)
- [auto] [回调与渲染边界] — Q: 'view.rs 挂载观察如何不碰 Cell？' → Selected: 'view.rs 只向内部 scroll_inbox/sink 投递 Observed/Rendered 事件，由 after_stream 的 scroll::drain 统一消费' (reversible technical — decided autonomously: 仅改内部 inbox 类型与回调闭包，不改公开契约)
- [auto] [滚动观察载荷] — Q: 'scroller 是否已透传 ScrollPos.source/max？' → Selected: '已透传（view.rs:155 on_scroll_offset 参数即 Rune ScrollPos），把 feature scroll_sink 从 f64 扩为携带 offset/max/source（或 ScrollPos），不改 opencode-ui' (reversible technical — decided autonomously: 已源码核实的只读事实，扩展内部元组零外部影响)
- [auto] [唤醒键] — Q: '滚动恢复使用哪个 WakeKey？' → Selected: 'SCROLL_RESTORE_WAKE_KEY = WakeKey::new(0x7773_7372_3030_3031)' (reversible technical — decided autonomously: 常量值 crate 内部私有且已验证唯一)
- [auto] [调度接线] — Q: 'flush_loads/sync_spelling/drain_scroll 迁移与 after_stream 边如何接？' → Selected: 'after_stream 注册 DERIVE_TIMELINE + .after_all(&[tick.stream, jobs.poll])；after_stream 跑 flush_loads → sync_spelling → scroll::drain；poll 保留 hydration/picked/drag/末尾 focus::poll_focus_restore' (reversible technical — decided autonomously: 已由 kernel.rs/tick.rs 源码验证阶段先后，改接线立即由 build 验证)
- [auto] [DialogState helper] — Q: '用散落的 was_* bool 还是穷尽方法？' → Selected: 'DialogState impl 上的穷尽纯方法（scope/generation/return_focus/overlay_id/rename_edit_mut），四个关闭助手只调 helper' (reversible technical — decided autonomously: 纯方法签名局部调整，编译器穷尽检查兜底)
- [auto] [apply_change 接缝] — Q: 'candidate clone 提交顺序与可见性？' → Selected: 'clone doc 上跑 change，未变提前 false（零 registry_mut）；变了才单次 registry_mut 提交并保留 Phase/persists 门；apply_change/add_folder_in/is_current 改 pub(crate)' (reversible technical — decided autonomously: 直接实现 ROADMAP 已锁标准，局部可逆)
- [auto] [证据与 Git] — Q: '验证与提交策略？' → Selected: '零测试；macOS 下用 scripts/guardrails.sh + web.ps1 -Check 的两个等价组成命令 + 手工 untracked .rs 检查 + Story headless + 隔离真机 synthetic 观察；全程零 git add/commit' (reversible technical — decided autonomously: 沿用项目硬规则与 Phase 6 已验证的 macOS 流程，可重复执行)

## the agent's Discretion

None — no "You decide" answers were delegated interactively; technical choices above were autonomously decided per `autonomous-smart-discuss` rules and logged for audit.

## Deferred Ideas

All later-phase features and `03-IN-01` final erratum/disposition are tracked in `07-CONTEXT.md` `<deferred>` and ROADMAP Phases 8–12 (not pulled into Phase 7 scope).
