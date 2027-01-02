# Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句 - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-31
**Phase:** 8-REG-10 可用性探针、row_open 统一与关联延期子句
**Areas discussed:** R-LOC 探针传输与冷 L 规则、K=4 并发/纯机边界与宿主桥、row_open 谓词与持久 expanded 保护、DC-16 Quick-new 与缓存健康、Story Variant 8 与共享行预算、Git 与证据分级门禁

---

## R-LOC 探针传输与冷 L 规则

| Option | Description | Selected |
|--------|-------------|----------|
| R-LOC fixed-L server HTTP (DC-06) | `GET /api/debug/location` cached `L` + explicit `location[directory]=L` + encoded absolute `path` via `get_json_within_with`, bypassing negative cache and avoiding Location boots | ✓ |
| `location[directory]=row_dir` / omitted location | Boots Location per row dir and writes/unarchives `project` rows (empirically confirmed +1 project row and `project.updated` SSE on negative control) | |
| Bare `GET /api/location` / `list_server_dir` / client `std::fs` | `GET /api/location` boots default cwd Location; `list_server_dir` reads/writes 120s/300s negative cache and drops `_tag`; `std::fs` checks wrong disk on remote/Web | |

**Choice:** `DC-06` locked by `REQUIREMENTS.md`/`SUMMARY.md:187` (no user prompt needed).
**Notes:** Verified empirically on isolated `opencode serve` v2.7.0 (Basic auth only, bare `PublicRef[]` for `debug.location`, `{location, data}` envelope for `fs.list`, 404 `_tag: FileNotFoundError` for both missing dir and regular file, untagged 404 `tag: None`, nonexistent location `LocationNotFoundError`, before/after `debug.location` identical). Cold `L` is `[]` at cold listen and populates via desktop startup locationMiddleware/catalog/health traffic; empty `L` handled via `ScopeCycle::LFailed` run-level `Inconclusive` with zero idle polling and re-fetch on explicit non-idle triggers.

---

## K=4 并发、纯机边界与宿主桥

| Option | Description | Selected |
|--------|-------------|----------|
| Pure `availability_step` cap 4 + adapter 4 dedicated OS threads (native Condvar / block_on_fast) or 4 `spawn_local` lanes (wasm waker slots) + `PROBE_POOL` Slot + 3 object-safe `host.rs` bridge methods | `Server` stays in adapter `registry/probe.rs`; physical threads/HTTP <=4 structurally; pure Story trace observes cap 4 | ✓ |
| Per-row `spawn_boxed_background` or `job_async` | Verified unbounded thread pool / server-bound target / Inline headless UI-thread blocking / non-waking mpsc traps (P-10) | |
| `probe_client` on `WorkspaceRegistryHost` trait returning `Server` | Leaks kit `Server` into feature trait unnecessarily | |

**Choice:** Decided autonomously (reversible internal architecture) + `UI-SPEC`/`RESEARCH` cross-checked signatures.

---

## row_open 谓词与持久 expanded 保护

| Option | Description | Selected |
|--------|-------------|----------|
| Single `State::row_open = doc.expanded && !is_unavailable` + `open_keys` + `rendered_sessions_for` across 10 consumers, availability never writes `expanded` | Preserves stored `expanded: true` byte-identically, auto-reopens on availability restore, header non-disabled and focusable | ✓ |
| `aria-disabled` or `.disabled` on header | Kills context menu, Shift+F10, drag and keyboard focus in Rune (`node_disabled`) | |
| Clear `expanded` when unavailable | Violates AVL-09 and mutates persisted document | |

**Choice:** `DC-04` Fixed in `SUMMARY.md:185` and `AVL-08`–`AVL-11` (no user prompt needed).

---

## DC-16 Quick-new 与缓存健康

| Option | Description | Selected |
|--------|-------------|----------|
| Option A: disabled leaf quick-new + reason `.help` + `.append_control_description` + `not_allowed` + cached `health::get`/`is_failed` (no polling) + `open_draft_for` guard | Locked `DC-16=A`; reuses official `session.error.unreachable` and adds only 2 `rune.registry.unavailable*` keys | ✓ |
| Hide quick-new on unavailable rows | Breaks header layout stability and tooltip discoverability | |
| Live HTTP health check per render | Violates zero-polling/no-new-requests rule and would freeze render | |

**Choice:** `DC-16` Option A locked in `REQUIREMENTS.md:13` (no user prompt needed).

---

## Story Variant 8 与共享行预算

| Option | Description | Selected |
|--------|-------------|----------|
| `("Availability", 8)` + key `'p'` + whitespace-only compaction of variant 7 `v11.rs` code (proven by variant 7 tree/trace equality) + compact variant 8 helpers (`v11.rs` <=430 target, main Story +3 lines to 696) | Fits shared `v11.rs <=520` across future variants 9–11 without violating folder-shape single-file rule or `cargo fmt` pitfalls | ✓ |
| Add `v11_availability.rs` sibling or run `cargo fmt` | Violates ROADMAP folder-shape Story subfolder rule (`v11.rs` only) or blows raw-line budgets | |

**Choice:** Decided autonomously (reversible Story-local layout/compaction) within locked Story variant order.

---

## Git 与证据分级门禁

| Option | Description | Selected |
|--------|-------------|----------|
| Zero git add/commit, zero automated tests, separated evidence classes, early Gate G hard precondition before 8B UI, human-attended rows pending | Global/project AGENTS.md, ROADMAP cross-phase guardrails and criterion 2 | ✓ |
| git add untracked .rs so guardrails sees them | Explicitly forbidden by user/global AGENTS.md; replaced by verbatim PITFALLS §1.1 manual untracked check | |

**Choice:** Locked by user global `AGENTS.md`, `PROJECT.md`, and ROADMAP guardrails.

## the agent's Discretion

No open discretionary items — all reversible technical choices are recorded under `Decided autonomously` above.

## Deferred Ideas

- Phase 9 waterline slice and `DC-18`/`DC-19`; Phase 10 UI-06 auto-open and `DC-22`–`DC-26`; Phase 11 orphan maintenance (`DC-20`) and `04-IN-01` code cleanup; Phase 12 evaluations (`DC-15`/`DC-27`) and single-owner bookkeeping.
- Human-attended visual/theme/RTL/reduced-motion/narrow/UIA/HIST live items remain `pending (manual/human-attended)` for Phase 12 human attendance.

## Decided autonomously

[auto] [模块归属] — Q: '探针纯状态机与 HTTP/worker 线程池分别放哪里？' → Selected: 'feature availability.rs 放纯状态机与桥 DTO；HTTP/worker 池放 adapter workspace/registry/probe.rs 并由 registry.rs 内 mod probe; 声明' (reversible technical — decided autonomously: 纯内部模块划分，不碰公开协议或依赖清单)
[auto] [Host trait 接口] — Q: 'probe_client 是否作为方法放进 WorkspaceRegistryHost？' → Selected: 'probe_client 留 adapter probe.rs 私有自由函数；trait 只加 server_unavailable_for_draft/run_probe_work/drain_probe_completions' (reversible technical — decided autonomously: 唯一实现方 App，内部 trait 编译期可验证)
[auto] [桥 DTO 可见性与 Debug] — Q: '跨 host.rs 的桥 DTO 可见性与派生怎么定？' → Selected: '桥 DTO pub 且 crate root 导出、不 derive Debug/Clone；ScopeCycle/ScopeAvailability pub(crate)；State::open_keys 统一命名' (reversible technical — decided autonomously: 纯类型签名细节，clippy 兜底)
[auto] [纯机与 worker 并发上限] — Q: '并发 cap 4 由纯机还是 worker 池管？' → Selected: '双层同上限 4：纯机 in_flight<=4 供 Story trace 观察，adapter 恒 4 线程/lane 共享队列保证物理并发恒 <=4' (reversible technical — decided autonomously: 同一常量约束本地结构)
[auto] [冷 L 空列表] — Q: '冷启动 debug/location 返回 [] 怎么处理？' → Selected: 'ScopeCycle::LFailed 整轮 Inconclusive 保留 prior/Unprobed，零热重试定时器，下次显式触发重取 L' (reversible technical — decided autonomously: 只改运行时壳状态分支，符合 DC-06/AVL-06)
[auto] [唤醒键与调度槽位] — Q: 'PROBE_WAKE_KEY 与 after_stream 插入点？' → Selected: '0x7773_7072_3030_3031；availability 在 flush_loads 之前且非短路累加，mode-off/缺文档早退真实 tx 取消 wake' (reversible technical — decided autonomously: 复用 Phase 7 scroll wake 已验证模式)
[auto] [Slot bump 与存储零写] — Q: '可用性变化如何重绘而不写存储？' → Selected: '簿记只改 RefCell，仅可见 forces_closed 变化做一次不改 phase/doc 的重绘提交，永不调 apply_change/to_json' (reversible technical — decided autonomously: 对齐 M-06/WR-04/AVL-09)
[auto] [i18n 键最小集] — Q: '新增几个 i18n 键？' → Selected: '仅 2 个 rune.registry.unavailable* 键进 en.json/zh.json，服务器 reason 复用官方 session.error.unreachable' (reversible technical — decided autonomously: 复用现有官方键)
[auto] [Story 共享预算与触发键] — Q: 'v11.rs 空间不足怎么容纳变体 8–11？' → Selected: 'key p + v11 空白合行压缩 + 紧凑 variant 8 helpers，Phase 8 后 v11.rs <=430、主 Story 696' (reversible technical — decided autonomously: Story 内部压缩由前后树/trace 相等证明)
[auto] [早期真机门基线] — Q: 'Gate G 如何区分桌面自身启动 cwd boot 与 probe 写入？' → Selected: '两 boot mode-off 静默基线 + 外部只读代理非空请求计数与固定 L 断言 + OPENCODE_DB=opencode.db 与 session_v2 表核对' (reversible technical — decided autonomously: 仅测试编排方法，消除误报与空转假通过)
