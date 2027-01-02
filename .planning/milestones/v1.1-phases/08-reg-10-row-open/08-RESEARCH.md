# Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句 — Narrow Adapter Field-Validation Research

**Researched:** 2026-12-31
**Domain:** `R-LOC` server HTTP probing (`GET /api/debug/location` + `GET /api/fs/list`), K=4 resident native/wasm32 probe execution, `probe_client` server resolution, `Server::is_local()` & `DC-16` cached health
**Confidence:** HIGH (source-verified + live empirical verification on isolated `opencode serve` `v2.7.0`; desktop GUI session `L` frequency at `Phase::Ready` explicitly labeled code-path-inferred, not GUI-observed)
**Output file:** `.planning/phases/08-reg-10-row-open/08-RESEARCH.md` (only file written by this research agent)

**Provenance legend used throughout:**
- **`[verified by source]`** — opened in this session (Read tool unless noted) at cited `path:line` / `path:line-range`; discrete values are quoted verbatim.
- **`[verified empirically on isolated v2.7.0]`** — observed by running installed `<installed-opencode>` (`opencode v2.7.0`) inside fresh `mktemp` sandboxes under `<temp-opencode>` with own PGIDs, Basic auth tokens in memory only, and full cleanup afterward.
- **`[inferred]`** / **`[inferred/unverified — flag clearly]`** — logical deduction from verified code paths (or unrun live step) that has NOT itself been directly executed/observed end-to-end this session. Never treated as empirical proof.

**Path redaction convention:** `<home>` = user home; `<installed-opencode>` = installed `opencode` launcher; `<sandbox>` = per-run external temp sandbox root (`/private/var/folders/<user-temp>/T/opencode/p8-research-...` in commands below written generically as `<temp-opencode>/...`); `Rune:<crate>/...` = pinned Rune checkout sources (rev `591bc51`, unedited). Zero real usernames/home paths, tokens, or non-neutral session IDs appear in this file.

---

<user_constraints>
## User Constraints (Locked — No CONTEXT.md Present for Phase 8)

`.planning/phases/08-reg-10-row-open/` contains **no `CONTEXT.md`** (`ls` verified before and during research). Locks below come from `.planning/REQUIREMENTS.md`, `.planning/ROADMAP.md`, `.planning/research/SUMMARY.md`, and the task's scope boundaries. All are treated with locked-decision authority.

### Locked Decisions & Scope Boundaries
- **`R-LOC` transport is Fixed (`DC-06` / `AVL-01..06`, `SUMMARY.md:187`, `ROADMAP.md:80`):** adapter resolves `Server` by `ServerKey`; resolves ONE fixed cached `L` per round from `GET /api/debug/location` (`locationMiddleware`-free); every row calls target server's `GET /api/fs/list` with explicit `location%5Bdirectory%5D=<enc L>` plus exactly RFC 3986 percent-encoded absolute row `path` (never `.trim()`). **Never** fall back to `location=None`, bare `GET /api/location`, `location[directory]=row_dir`, client `std::fs` default, `list_server_dir`/`list_entries`/`machine_files`, or `servers/fs` negative-cache reads/writes. Local and remote, native and wasm32 all use server HTTP `/api/fs/list` (`SUMMARY.md:98-106`, `REQUIREMENTS.md:56-69`).
- **Classification (`DC-07`, `SUMMARY.md:188`, `AVL-05`/`AVL-06`):** ONLY HTTP `404` with `WireKind::Status` tag `"FileNotFoundError"` classifies `Unavailable` (covers missing path AND non-directory `WrongKind`). `LocationNotFoundError` (under fixed `L` = shared `L` failure), untagged/other 404, 401/403, 500, 503, timeout, transport/TLS, non-OpenCode/HTML login wall, decode failure, `Ok(None)` all classify `Inconclusive`, preserve prior known (`last`), never emit modal/per-row Toast, never delete/rewrite row or `expanded`. Error kinds stored at runtime are fieldless `Copy` `ProbeFailKind` (no URL/path/message strings).
- **Trigger & cancel domain (`DC-05`, `DC-17`, `AVL-02`/`AVL-03`/`AVL-12`/`AVL-14`):** first probe on `Phase::Ready` (or non-persistent `install` `Ready`), re-probe all `visible` rows (collapsed + previously unavailable included) once on reconnect and once on scope re-entry; probe newly added/restored row once after add; **zero** probes on incremental `session.*` events, fold, Show more, Narrow resize, or idle polling timer; reconnect **session data** reload only for `open` rows (`04-WR-05` WR-05 switch completed) while reconnect **probe** covers all `visible` rows; availability memory-only per server scope, never in `to_json`, mode-off stops all probing with zero Registry storage reads/writes and discards late replies.
- **`DC-16` locked (`REQUIREMENTS.md:13`):** unavailable-row quick-new uses Option A — disabled with localized reason tooltip + accessible description; available rows keep official `open_draft_in`; server-unavailable reason via read-only cached health (no new polling).
- **UI/Story/a11y contracts locked by concurrent `.planning/phases/08-reg-10-row-open/08-UI-SPEC.md` (read-only; never edited by this agent):**
  - Exported machine API via `lib.rs` `mod availability;` + `pub use availability::{...}` (like Phase 7 `scroll.rs`, `lib.rs:23,27`), including `KnownAvailability`, `RowAvailability` (`forces_closed`), `ProbeAnswer`, `ProbeFailKind`, `ProbeTag`, `AvailabilityState`, `AvailabilityEvent`, `AvailabilityEffect`, `availability_step`, `seed_availability_for_fixture` (`08-UI-SPEC.md:73`, `[verified by source]`).
  - `State` helpers used by UI/actions: `reg.is_unavailable(&scope, &key)` (`State::is_unavailable`) and `open = expanded && !unavailable` (`08-UI-SPEC.md:418-420,454`, `[verified by source]`); `State::row_open` is also recommended for the 10 consumers.
  - Host health method exact name: `fn server_unavailable_for_draft(&self, server: &ServerKey) -> bool;` on `WorkspaceRegistryHost` and `App` impl (`08-UI-SPEC.md:422-428`, `[verified by source]`). `UI-SPEC.md:75,614` explicitly leaves object-safe probe client/dispatch method signatures to this `08-RESEARCH.md`.
  - Pure machine signature & 3-variant effects locked by `08-UI-SPEC.md:542,549-550,559`: `pub fn availability_step(state: &mut AvailabilityState, event: AvailabilityEvent) -> Vec<AvailabilityEffect>`; `AvailabilityEffect` has **exactly 3 variants** (`StartProbe { key: String, directory: String, tag: ProbeTag }`, `WakeAt(f64)`, `CancelWake`); `ProbeTag` fields `pub scope: ServerScope, pub generation: u64, pub batch_epoch: u64, pub row_attempt: u64` (`Clone + Debug + PartialEq + Eq`, **not `Copy`** because `ServerScope` wraps `Arc<str>`). `BeginRound` emits `StartProbe` **directly** (Story scripts 1–4 rely on this; verified by tracing `08-UI-SPEC.md:557-560` line-by-line in §2.6 below).
  - `PROBE_WAKE_KEY = WakeKey::new(0x7773_7072_3030_3031)` (`08-UI-SPEC.md:406`) — identical hex independently verified unused repo-wide here.
  - Only 2 new locale keys: `rune.registry.unavailable` = `"Folder unavailable"` / `"目录不可用"` and `rune.registry.unavailable.description` = `"Folder is unavailable on its server. You can still rename, reorder, or remove this workspace."` / `"该目录在服务器上不可用，仍可重命名、排序或移除工作区。"` (`08-UI-SPEC.md:178` verbatim, `[verified by source]`); server-unavailable quick-new reason reuses official `session.error.unreachable` (`official/en.json:1676` = `"Can't reach this server"`, `official/zh.json:933` = `"无法访问此服务器"`, verified by grep this session).
  - Story variant `("Availability", 8)`, key `'p'`, 4 fixed trace scenario labels and summary templates (`08-UI-SPEC.md:192-196,557-560`) — our pure types below reproduce all 4 expected summary strings **verbatim by hand-trace**.

### Out of Scope / Hard Boundaries (from task + ROADMAP cross-phase guardrails)
- Do NOT re-open `R-LOC` product choices. No edits to `packages/core`, `packages/server`, `packages/protocol`, `packages/schema`, pinned Rune (`591bc51`), `Cargo.toml`, lockfiles, `Cargo.lock`, `scripts/*-allow.txt` / exceptions files, `App` fields (`struct App` stays ≤94 effective fields; currently 93/94 per `PITFALLS.md:743`), `incoming.rs`, `react.rs`, `shell/tabs/actions.rs` (800 lines hard cap), `shell/view/sidebar.rs`, `stories/order.rs`, `stories/shell/mod.rs`.
- Module rules (`ROADMAP.md:157`): feature `src/` single-word `availability.rs` only; adapter `apps/desktop/src/workspace/registry.rs` + `apps/desktop/src/workspace/registry/probe.rs` declared `mod probe;` inside `registry.rs` (never `workspace/mod.rs` edit, never sibling `registry_probe.rs`, never `registry/mod.rs`). Story uses existing `stories/shell/workspace_registry.rs` + `workspace_registry/v11.rs`.
- Line budgets: every touched `.rs` file targets `<= 760` raw lines, hard cap `<= 800` raw physical lines (comments/blanks included); Story main `<= 720` target, `v11.rs` `<= 520` target; `host.rs` `<= 195` (`UI-SPEC.md` target `<= 185`); feature `lib.rs` keeps `#![forbid(unsafe_code)]`.
- **Zero automated tests** (`packages/desktop` zero-test policy, `AGENTS.md` No tests, `ROADMAP.md:158`): zero `#[test]`, `#[cfg(test)]`, `tests.rs`, `*_test.rs`, `*_tests.rs`, `tests/` dirs, mocks, assertions added to Story (`UI-SPEC.md:551` also forbids `assert!`/`assert_eq!`/`unwrap`/`expect`/`panic!` in Story trace). Validation only via build, feature clippy `-D warnings`, wasm check (`pwsh scripts/web.ps1 -Check` or equivalent cargo `wasm32` check + web-clock), `guardrails.sh`/`guardrails.ps1` 14/14, manual untracked `.rs` check, Story `--tree` observation, code audit, and real-host isolated scenarios.
- **Zero git mutations:** never `git add`, `git commit`, `gsd_run query commit`, `git checkout`, `git restore`, `git reset`, `git stash`, `git clean`, branch/worktree ops. Leave `08-RESEARCH.md` uncommitted; confirm `git diff --cached --name-only` empty.
- Zero `bun install` (root `node_modules` absent — do not network-install); zero `opencode service ...` against user's live service; never signal/kill any pre-existing user process.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Requirement (summary from `REQUIREMENTS.md:56-69`) | Research Support |
|----|----------------------------------------------------|------------------|
| `AVL-01` | First `Ready` load probes every visible row incl. collapsed via target server `/api/fs/list` with fixed cached `L` + absolute `path`, K=4, non-blocking render, zero `std::fs` / Registry writes | Empirically verified cached `L` from `/api/debug/location` (`[verified empirically on isolated v2.7.0]`); `/api/fs/list` outside-`L` absolute `path` returns 200 envelope; pure machine cap 4 + runtime driver in §2.3–2.9; trigger on strict `Phase::Ready` in §2.9 |
| `AVL-02` | Incremental events never re-probe; no idle polling timer; reconnect probes all visible once; add/restore probed once; scope re-entry re-probes once | Pure `SessionChanged` ignored + code-audit grep rules (§2.6, §2.9); reconnect hook `sessions.rs:266-284` & adapter `registry.rs:257` (current lines); add/restore hooks `actions.rs:96-130` (`register_in`) & `:260-284` (`add_folder_in`); scope leave/re-entry reset in `lib.rs:382-434`; no-timer wake mechanics native `Condvar` + wasm `lane_wakers` (§2.5) |
| `AVL-03` | Bounded concurrency, single-flight per row/round, discard stale scope/generation/batch-epoch/visibility/attempt/mode-off completions | `ProbeTag` equality + `in_flight` lookup guard inside pure `availability_step` (§2.3–2.4); Story script 3 passes `4 of 4` stale ignored; dual ≤4 structural bound (feature `in_flight` ≤4 AND fixed 4 worker threads/lanes); adapter epoch skip of unstarted queue + native 10s socket timeout + RAII fallback (§2.5–2.6) |
| `AVL-04` | Zero writes to official `project`/`worktree`/sessions/server Project DB/settings; non-booting cached `L`; no shared 120s/300s negative-cache read/write; native off UI thread; fieldless error kinds | Empirical `project`/`worktree`/`session_v2` full-row canonical SHA-256 byte-identical before/after two rounds and offline post-exit, archived `time_archived` unchanged, `project.updated` SSE = 0 during fixed-`L` probes; negative control `location[directory]=row_dir` created 1 `project` row + 1 `project.updated` (§1.5–1.6); `get_json_within_with` bypasses `servers/fs` cache (§1.4); fieldless `ProbeFailKind` (§1.4) |
| `AVL-05` | Only tagged 404 `FileNotFoundError` (`missing` or `WrongKind` non-directory) → `Unavailable` + localized label/icon/tooltip/a11y | **Empirically confirmed on live `v2.7.0`: regular file as `path` returns HTTP `404`, `Content-Type: application/json`, body keys `["_tag","message","path"]`, `_tag == "FileNotFoundError"`** — matches `local.ts:63-64` → `filesystem.ts:119` → `handlers/fs.ts:40-43` and `WireKind::Status { status: 404, tag: Some("FileNotFoundError"), .. }` (§1.3–1.5). No critical surprise. |
| `AVL-06` | Transient/non-confirmed outcomes (`timeout`, transport, 401/403, untagged 404, 500, 503, non-JSON, failed base-location resolution) → `Inconclusive` preserving `last`, first-probe unknown stays not-unavailable, re-probe on next reconnect, no hot retry timer | Verified empirically for 401 `_tag:"UnauthorizedError"`, untagged route 404 (0-byte non-JSON body → `tag: None`), `LocationNotFoundError` 404 (`tag == "LocationNotFoundError"` ≠ `"FileNotFoundError"`); `RowAvailability` `Probing`/`Inconclusive` carry `last`, `Unprobed` `forces_closed() == false`; cold-`L` failure settles `LFailed` run-level `Inconclusive` with zero timer (§1.8) |
| `AVL-07` | Disk rename/move never auto-follows identity or deletes row; only same-key server spelling calibration allowed | Probe uses `entry.directory` exact string per round, keys by `directory_key`, never mutates `doc` or calls `adopt_directory`; `adopt_directory` untouched (§2.10); recreate/rename-away live probes immediately reflect current disk state with zero cache stickiness (§1.5) |
| `AVL-08` | `open = expanded && !unavailable` single predicate across all 10 consumers | All 10 consumers re-located at current post-Phase-7 line numbers with exact edits (§2.10 — includes `focus.rs:260` `rendered_session_owner` after Phase 6 move, `sessions.rs:314` load set). |
| `AVL-09` | Availability flips never delete/rewrite/persist `expanded`; prior `Unavailable` + `expanded:true` auto-reopens when available again | `availability_step` / `State::row_open` never touch `WorkspaceRegistry` doc or `apply_change`; availability transitions never call `storage_write_json`; driver only touches slot on `forces_closed` visible flip; `flush_loads` right after `availability::poll` in `after_stream` lazy-loads recovered open row (§2.9–2.10) |
| `AVL-10` | Unavailable header click/Enter/Space does not expand/toggle/write `expanded` or load sessions; header focusable, no `.disabled`/`aria-disabled` | `view.rs:314-320` `.on_press` layered guard after `take_drag_press` + `actions.rs:158-169` `set_expanded_in` complete no-op guard for unavailable rows; header never gets `.disabled` (§2.10; UI markup/a11y detail owned by `UI-SPEC.md`) |
| `AVL-11` | Unavailable row keeps More/right-click/`Shift+F10` menu, drag reorder, Rename, Remove | Header `.disabled`/`aria_disabled` omitted; `on_row_key` keeps returning `false` for `ev.mods != Mods::NONE` (`view.rs:452-454`) preserving `Shift+F10`; `on_secondary_press`/`on_drag`/`workspace_menu` untouched (§2.10) |
| `AVL-12` | Unavailable rows don't fetch/reload session batches; lazy-load once only when `open` & no data; reconnect reloads only `open` rows; recovered row auto-loads | `flush_loads` `open_keys` (`HashSet<String>`) for all request/dirty/cancel/reload/grouping predicates while `visible_set` retained for `entries`/`dirty`/`row_index` retention — exact M-04 pairing table at current `sessions.rs` lines (§2.9); `session_cache.rs` current `cancel_request` (`:190-202`) verified not to touch `dirty` |
| `AVL-13` | Quick-new disabled + localized reason on unavailable row; server cached unavailable reason via read-only cached health (no new polling); available rows keep official quick-new | Exact `server_unavailable_for_draft` host method & `App` body verified against `health.rs`/`opencode-servers/health.rs` (`get` `:178` read-only, `is_failed` `:451-453` verbatim, `Health::Stopped`); `registry::stamp` `health::version()` inclusion (`registry.rs:100-105` + `health.rs:201`); `open_draft_for` action guard at `actions.rs:623-626` (§3.5, aligned 100% with `UI-SPEC.md:419-460`) |
| `AVL-14` | Memory-only per server scope, never in `workspace-registry.v1`, no cross-scope bleed, mode-off stops probing with zero Registry storage I/O; Story variant 8 fixture | `ScopeState.availability` `RefCell` interior state (never `to_json`); cleared on non-active scope switch & mode-off (`M-07`); `clear_disabled_state` (`lib.rs:241-306`) does zero storage calls (verified body lines 241–306); `poll_host_steps` default-off early return (`lib.rs:352-355`) keeps subsequent off frames zero-I/O; Story `Source::Fixture` / `!host.is_live()` probe guard + explicit `Fixture` cycle variant (§2.3, §2.9) |
</phase_requirements>

## Summary

All three narrow adapter field-validation questions are answered with source citations and — for transport/classification/gate mechanics — live empirical runs against installed `opencode` CLI `v2.7.0` in isolated sandboxes. **`R-LOC` transport works exactly as `DC-06` specifies on live `v2.7.0`:** `/api/debug/location` requires HTTP Basic auth (`Authorization: Basic base64(opencode:<password>)` — `Bearer` and `x-opencode-password` both empirically return `401 UnauthorizedError`), returns a bare JSON array `[{"directory":"..."}]` with `workspaceID` omitted and zero middleware boot; fixed cached `L` passed back as `location[directory]` plus an absolute `path` outside `L` hits the cached Location (`idleTimeToLive: Duration.infinity`, canonical `ref` with `instance: undefined`), leaves `debug.location` byte-identical, leaves `project`/`worktree`/`session_v2` full-row SHA-256 and archived `time_archived` byte-identical (offline after clean server stop), and emits **zero** `project.updated` SSE. File-as-directory (`WrongKind`) empirically returns **`404` `_tag: "FileNotFoundError"`** (not 500 or another tag), and `.trim()` on a trailing-space directory empirically flips `200 Available` into `404 FileNotFoundError` — proving both `DC-07` classification and the `m-3` no-trim rule on live server behavior.

**The two material surprises are cold-boot facts, not transport failures:**
1. **Cold `L` is `[]` at server listen and stays `[]` after `GET /api/project`, `GET /api/session?limit=10`, and even `POST /api/session` with explicit `location: { directory: ... }`** (`[verified empirically on isolated v2.7.0]`). `L` only becomes non-empty when a route carrying `locationMiddleware` actually boots/caches a Location (e.g. `GET /api/location`, `/api/config`, `/api/model`, `/api/fs/list`, etc.). Bare `GET /api/location` (and omitted `location[directory]` on `/api/fs/list`) falls back to `process.cwd()`, boots it, creates a `project` row for `cwd` (on non-project `cwd` too — negative control confirmed `project` count `0→1` and `project.updated` SSE `1` for `location[directory]=row_dir`, and Round 1 omitted-`location` probe booted `<server-cwd>` with `project.updated` SSE `1`), so probes must never use it to "warm" `L`.
2. **In real desktop sessions, official startup itself populates `L` in practice via three independent code paths** (default-location picker catalog sync `sync_active_stamped` at `jobs.rs:749` issuing `/api/{provider,config,model,agent,integration}` without `location[directory]`; health `ask_home` `/api/location` on non-local-sidecar servers `health.rs:785-791` and wasm `health.rs:725-726`; `start_location::ask_on_connect` `DefaultDirectory` `/api/location` when `should_ask_on_connect` holds). Because none of those is synchronized with Registry `Phase::Ready` storage hydration, a rare cold `[]` race at `Phase::Ready` still exists — so this research gives a deterministic, `DC-06`/`AVL-06`-compliant cold-`L` rule (`LFailed` run-level `Inconclusive`, prior state untouched, zero timer, zero `/api/location` fallback, retry `L` only on allowed round triggers: reconnect, scope re-entry, or explicit row Add/Restore round).

For execution and server matching: native `get_json_within_with` runs `fetch_json_body_sync` synchronously inside its `async fn` body (`http.rs:513`) so it must run off the UI thread — on 4 dedicated `std::thread::Builder` OS threads driven by `opencode_kit::async_task::block_on_fast` (`async_task.rs:47`, already used in native worker loops at `pool.rs:390`) with untimed `std::sync::Condvar` waits (zero idle wakeups, structural OS-thread and HTTP concurrency ≤4 always). Wasm32 uses 4 cooperative `wasm_bindgen_futures::spawn_local` lanes with `std::future::poll_fn` + fixed `[Option<Waker>; 4]` lane waker slots (zero timers, zero lost wakeups, non-`Send` `'static` futures accepted) over non-blocking browser `fetch`. `probe_client` belongs as a **private function inside adapter `registry/probe.rs`** (never exposing `Server` through feature `host.rs`), returning `None` on `Source::Fixture` and resolving active `Source::Live` (`same_peer_key`) → `own_server` for sidecar → `registry::list` + `server_for(&entry.conn)` for non-active `ServerKey`. `is_local()` is empirically/structurally **true** for explicit `--server http://127.0.0.1:...` and loopback Web main servers — never branch probe transport on it. `DC-16` server-unavailable health uses existing `crate::servers::health::get` (pure thread-local cache read at `health.rs:178`) and `registry::stamp` needs `crate::servers::health::version()` added once.

**Primary recommendation:** Implement `availability.rs` with the exact `UI-SPEC.md`-compatible pure `availability_step` (`3` effect variants, `ProbeTag` `Clone` not `Copy`, `row_attempt` minted monotonically, `BTreeMap`/`VecDeque` deterministic order) plus a thin runtime `ScopeAvailability` cycle wrapper on `ScopeState` (`Idle`/`FetchingL`/`ReadyL`/`LFailed`/`Fixture`) and object-safe `host.rs` dispatch/drain methods (`run_probe_work`, `drain_probe_completions`, `server_unavailable_for_draft`); keep all `Server`/`probe_client`/HTTP/K=4 worker code in `apps/desktop/src/workspace/registry/probe.rs` (`mod probe;` in `registry.rs`, plus a `PROBE_POOL` `Slot` registered in `Feature::register` so `App` gains zero fields); run batch 8A real-host gate with offline client Registry seeding and post-startup-quiesce server `project`/`worktree` SHA + `project.updated` SSE baseline before shipping batch 8B UI.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Pure availability state machine (`RowAvailability`, prior `last` carry, cap 4 `in_flight` promotion, `ProbeTag` stale discard, `Tick` logical 12s deadline, `SessionChanged` zero-effect) | Feature `availability.rs` (pure functions/types) | — | Business rules & Story trace; zero `host`/`Tx`/storage/`Instant`/I/O inside `availability_step` (`packages/desktop/AGENTS.md` Explicit state machines) |
| Availability runtime round/`L` cycle wrapper (`ScopeAvailability` cycle `Idle`/`FetchingL`/`ReadyL`/`LFailed`/`Fixture`), trigger gating on `registry_enabled()` / `is_live()` / `Phase::Ready`, effect execution on `tx` & host | Feature `availability.rs` driver (`pub(crate) fn poll`), hooked from `lib.rs` `after_stream` | Feature `sessions.rs` (`session_reconnected` sets round request inside existing `registry_mut`), `actions.rs` (`register_in`/`add_folder_in` enqueue single row) | Feature owns *when* and *which rows*; `after_stream` (`lib.rs:329`, registered at `DERIVE_TIMELINE` `.after_all(&["tick.stream", "jobs.poll"])` `registry.rs:565-571`) already has real `tx` and runs before `flush_loads` |
| Server handle resolution (`probe_client`), Basic-auth HTTP `/api/debug/location` & `/api/fs/list` via `Server::get_json_within_with`, K=4 native OS worker threads / wasm `spawn_local` lanes, `WireError` → fieldless `ProbeAnswer` mapping, cached health read | Adapter `apps/desktop/src/workspace/registry/probe.rs` (private module of `registry.rs`) | `impl WorkspaceRegistryHost for App` in `registry.rs` (1-line delegations only); `App` `live_server_cloned()` (`kernel.rs:21`) & `servers::registry::server_for` (`servers/registry.rs:543`) reused | `opencode_kit::client::Server` never crosses `host.rs` trait; HTTP pool & threads must not add `App` fields; thin adapter pattern (`SUMMARY.md:56`) |
| Single `open = expanded && !unavailable` predicate and action guards | Feature `state.rs` (`State::is_unavailable`, `State::row_open`), `actions.rs`, `sessions.rs`, `view.rs`, `focus.rs`, `lib.rs` | Adapter `registry::stamp` (`registry.rs:72-114`, add `health::version()` + `row_open` via `has_expanded_rows`) | All 10 `doc.expanded` open-consumers live in feature crate; adapter stamp already calls feature `has_expanded_rows`/`has_visible_time_rows` (`registry.rs:82-83`) |
| Cached server `L` enumeration & absolute `path` directory listing | Server HTTP API (`/api/debug/location` handler → `LocationServiceMap.keys`; `/api/fs/list` handler → cached `Location`'s `FileSystem.list`) | Core `LocationServiceMap` `RcMap`/`LayerMap` cache (`location-services.ts:171-250`), Core `filesystem.ts` `list` (`filesystem.ts:197-215`) | `debug.location` reads `RcMap.keys` without `locations.get` (zero boot); `/api/fs/list` `locationMiddleware` with cached `L` hits `inner.get` cache (zero boot, zero `project.resolve`), and `list` has no `FSUtil.contains` restriction unlike `read` |
| Early real-host gate (batch 8A hard precondition for 8B UI) | External isolated harness (Node built-ins `node:http`, `node:sqlite`, `node:child_process`, `node:crypto` — zero npm deps) | Scratch server DB `opencode.db` (`OPENCODE_DB` explicit path) + desktop client DB `opencode.sqlite` under isolated `RUNE_DIRS_ROOT` + isolated `GET /api/event` SSE | Read-only SHA/SSE observations on scratch DBs only; never touches user profile or user server |

## Project Constraints (from AGENTS.md)

Compiled from global `AGENTS.md` (`<home>/.config/opencode/AGENTS.md`), repo root `AGENTS.md`, `packages/desktop/AGENTS.md` (loaded into context), and workspace manifests/scripts read this session. Planner must verify every task against these:

| Source | Actionable directive |
|--------|----------------------|
| Global `AGENTS.md` | Minimal changes only — no unrelated cleanup/refactor/formatting; read before editing; no `git add`, no `git commit`; UTF-8 **without BOM** for docs; clean up temp scripts created during work; never expose secrets/tokens/paths; keep final judgment with primary agent |
| Global `AGENTS.md` + `ROADMAP.md:156,161` | `guardrails.sh`/`guardrails.ps1` use `git ls-files` (`PITFALLS.md:725-726`) and therefore **miss untracked new `.rs` files** (`availability.rs`, `registry/probe.rs`, `v11.rs`). Never `git add` to fix this — run the manual read-only untracked `.rs` check (`PITFALLS.md:1396-1469`) plus `rg` checks for test attrs and `std::time::Instant`/`SystemTime`, and confirm `git diff --cached --name-only` is empty (`ROADMAP.md:156`) |
| `packages/desktop/AGENTS.md` ("No tests") | Zero `#[test]`, `#[cfg(test)]`, `tests.rs`, `*_test.rs`, `*_tests.rs`, `tests/` dirs, mocks, fuzzers, golden/snapshot files. Stories/`--fixture` are app features, **not assertions** ("don't turn them into assertions"). `arch-check.mjs` regexes (`PITFALLS.md:721-723`): `TEST_PATH_RE` also bans `_test`/`_tests` filenames; `TEST_ATTR_RE` catches `#[cfg(any(test, ...))]` — never copy Rune `#[cfg(test)]` helpers |
| `packages/desktop/AGENTS.md` ("Explicit state machines") | **No encoded state:** never encode modes in combinations of `bool`s/`Option`s/timestamps/counters (`AGENTS.md` Explicit state machines). One `enum` per state machine whose variants carry only valid data; one pure transition fn returning effects; timers and async completions arrive as events; effects (`I/O`, timers, redraws, focus) executed by caller outside transition |
| `packages/desktop/AGENTS.md` (Rust best practices & locks) | `#[must_use]` `flush()` results (`let_underscore_must_use = "warn"` in `packages/desktop/Cargo.toml`); lift `.lock()` into standalone `let` bindings **outside `if let`/`while let`/`match` headers**; drop guards before calling `waker()`; swap/drop heavy collections outside locks; remove empty map keys when draining; `shrink_to` hysteresis on bounded queues/caches; prefer `FxHashMap`/`BTreeMap`/deterministic order where iteration order feeds effects; `rune::time::Instant` never `std::time::Instant` in wasm32 |
| `packages/desktop/AGENTS.md` (Style guide — repo root `AGENTS.md`) | Prefer `const`/early returns over `let mut` reassignment and `else` chains; avoid `try`/`catch`-equivalents noise; avoid `any`; no star imports (`use crate::*;` banned by `arch-check`, `PITFALLS.md:743`), no import aliases (`use foo as bar` — in Rust write full paths or normal imports; crate-internal namespace imports like `use crate::path;` are fine, existing files do `use crate::project;` `sessions.rs:11`), rely on type inference; small named helpers below main function only when they name a real concept; comments only for non-obvious constraints |
| `packages/desktop/Cargo.toml` `[workspace.lints.rust]` & `[workspace.lints.clippy]` (read via `sed` this session) | Rust: `unsafe_op_in_unsafe_fn = "deny"`, `unused_must_use = "deny"`, `unsafe_code = "warn"` (feature `lib.rs` has stricter `#![forbid(unsafe_code)]` at `lib.rs:8`, `[verified by source]`). Clippy: `await_holding_lock = "deny"`, `await_holding_refcell_ref = "deny"`, `dbg_macro = "deny"`, `disallowed_types = "deny"`, `expect_used = "warn"`, `unwrap_used = "warn"`, `todo = "warn"`, `let_underscore_must_use = "warn"`, `disallowed_methods = "warn"`. With `cargo clippy ... -- -D warnings`, every `"warn"` above becomes a hard error → **zero `.unwrap()` and zero `.expect()`** anywhere in new code (including `Mutex::lock().unwrap()` and `Option::unwrap()`), use `lock().unwrap_or_else(PoisonError::into_inner)` (`pool.rs:123`, `[verified by source]` via Read at `pool.rs:123`), `let Some(...) = ... else`, `.unwrap_or*`, `.map_or*` |
| `packages/desktop/clippy.toml` (full 6 lines read via `cat`) | `disallowed-methods` bans **`std::env::var`**, **`std::time::SystemTime::now`**, `browser_policy::reveal_in_file_manager`, `rune::Tx::open_url`. → Never call `Server::new(...)` inside new `probe.rs` code (it calls `std::env::var("OPENCODE_SERVER_PASSWORD")` at `crates/opencode-kit/src/client.rs:322`, `[verified by source]` via Read at `client.rs:318-329`) — both lint failure and wrong per-server credentials! |
| `packages/desktop/scripts/web-clock.ts` (`sed`/`rg` lines 1–62 read this session) | Web check rejects `std::time::Instant` and `SystemTime::now` (including `use std::time::{Instant...}` outside non-wasm items). `std::time::Duration` is allowed (needed for HTTP timeout `Duration::from_secs(10)`), or `rune::time::Duration` — use `std::time::Duration` only inside HTTP timeout args |
| `packages/desktop` memory/arch guardrails (`packages/desktop/AGENTS.md` + `PITFALLS.md:743`) | `struct App` stays `<= 94` effective fields (currently 93/94 — **add zero `App` fields**); `apps/desktop/src/` root `.rs` count `<= 10` (`registry/probe.rs` is NOT in root — folder shape `workspace/registry.rs` + `workspace/registry/probe.rs` is explicitly allowed by `ROADMAP.md:157`); feature `src/` breadth currently 16 `.rs` files (well under `>40` warn) |
| Repo root `AGENTS.md` | Branch names short (no branch ops allowed here anyway); no `.changeset` files; keep client/protocol layering untouched (we do not touch Protocol/Server/Schema/Core at all) |

## Standard Stack & Don't Hand-Roll (Existing Workspace Stack — Zero Package Installs)

**This phase installs zero external packages and adds zero Cargo dependencies.** All packages/APIs below already exist in workspace manifests and were verified on the correct package (local path crates, not registry lookups — Package Legitimacy Gate `npm view`/`pip` not applicable and zero installs run).

| Problem | Use Instead (already in manifest) | Where verified | Never use / Don't hand-roll |
|---------|-----------------------------------|----------------|-----------------------------|
| Percent-encoding query values (`L` and `path`) | `opencode_search::query::percent_encode(s: &str) -> String` (`opencode-search` is direct dep of `apps/desktop` at `apps/desktop/Cargo.toml:96`) or `crate::switcher::encode` (re-export of `opencode_feature_switcher::encode` at `workspace/search/switcher.rs:13`, `location_missing/mod.rs:377` precedent) | `crates/opencode-search/src/query.rs:11-26` (Read), `features/switcher/src/lib.rs:554-556` (Read) | `opencode_kit::client::encode_component` (`pub(crate)` at `client.rs:109`, leaves `!` `'` `(` `)` `*` unencoded at `:112` — double defect); raw `format!("...path={dir}")`; JS `encodeURIComponent` without RFC 3986 `!'()*` fixup |
| HTTP GET with timeout & `WireError` `_tag` preservation | `Server::get_json_within_with<T: Default>(&self, path: &str, timeout: Duration, decode: impl FnOnce(&[u8]) -> Result<T, String>) -> Result<T, WireError>` on resolved `Server` (`opencode-kit` direct dep in both feature `Cargo.toml:12` and adapter `Cargo.toml:94`) | `crates/opencode-kit/src/client/http.rs:507-516` (Read) | `list_server_dir` (`RequestError` loses `_tag`, writes 404 into negative cache `fs.rs:144-147`), `list_entries` (`fresh=false` reads 120s negative cache `fs.rs:204`, `fs/cache.rs` 120s/300s per `PITFALLS.md:306`), `Server::list_directory` (`.ok()` swallows errors), custom `ureq::Agent` (breaks auth/agent sharing and `net-trust` rule) |
| Driving native `async` future synchronously on worker OS thread | `opencode_kit::async_task::block_on_fast(fut)` (`pub`, `#[cfg(not(target_arch = "wasm32"))]`, `F: Future` — **no `Send` or `'static` bound on `F`**) | `crates/opencode-kit/src/async_task.rs:46-57` (Read); used on native worker threads at `apps/desktop/src/workspace/servers/health.rs:786-788`, `apps/desktop/src/session/pages/worker/pool.rs:390` (Read) | `futures::executor::block_on` (`futures` crate is NOT a direct dependency in `apps/desktop/Cargo.toml` or feature `Cargo.toml`); `try_block_on_ready` (`async_task.rs:35-42` — drops future on `Poll::Pending`!); `pollster` (not a dep); any HTTP on UI thread |
| Spawning native dedicated resident worker threads | `std::thread::Builder::new().name(...).stack_size(...).spawn(...)` (std, zero deps) | `apps/desktop/src/session/pages/worker/pool.rs:112-132` (Read) | `App::job_async` (unbounded pool, binds to active `Source::Live` server, skips `Fixture` returning `()`, can inline `block_on_fast` on UI thread headless — `SUMMARY.md:109`, `PITFALLS.md:379-383`); `spawn_boxed_background` per job (unbounded `rune_core` pool, `async_task.rs:203-205` + `SUMMARY.md:108`); blocking `Condvar` loop inside `spawn_boxed_background` (permanently occupies 4 shared `rune_core` pool workers — SUMMARY `spawn_boxed_background` wraps `block_on_fast` on pool thread `async_task.rs:204`) |
| Spawning wasm32 cooperative probe lanes | `wasm_bindgen_futures::spawn_local(fut)` inside `#[cfg(target_arch = "wasm32")]` (`wasm-bindgen-futures = "0.4"` direct cfg dep at `apps/desktop/Cargo.toml:170`) — re-exports `js_sys::futures::spawn_local` | `wasm-bindgen-futures-0.4.79/src/lib.rs:14`, `js-sys-0.3.106/src/futures/mod.rs:107-110` signature `pub fn spawn_local<F>(future: F) where F: Future<Output = ()> + 'static` (verified from local cargo registry source). Also `opencode_kit::async_task::spawn_async` (`async_task.rs:253-260`, non-`Send` on wasm) | `std::thread` / `std::sync::Condvar` waits on wasm32; `spawn_async` native path (unbounded pool); `rune_core::task::spawn_local` (not `pub` at `rune_core` root — `rune-core` re-export `web_promise` exists at `Rune:rune-core/src/web_promise.rs:18` but `rune_core` is not a direct dep of `apps/desktop`, whereas `wasm-bindgen-futures` IS) |
| Window wake from background completion | `Option<rune::Waker>` (`rune::Waker = Arc<dyn Fn() + Send + Sync>`, `Rune:rune-core/src/lib.rs:153`) from `AppEnv::waker()` (`crates/opencode-kernel/src/host.rs:53` default `None`, `App` override `apps/desktop/src/kernel.rs:188`), invoked `if let Some(w) = &waker { w(); }` | `features/files/src/ops.rs:43-58` `DirBatchGuard` (Read) — exact in-repo `sender` + `waker` RAII delivery precedent | Bare `std::sync::mpsc` without `waker()` call (`PITFALLS.md:381` — idle/covered windows starve); calling `waker()` while holding a `Mutex` guard |
| `DC-16` cached server health read | `crate::servers::health::get(&ServerKey) -> Option<Health>` + `opencode_servers::health::is_failed` (`opencode-servers` direct dep at `apps/desktop/Cargo.toml:92`) + `crate::servers::health::version()` for `stamp` | `health.rs:178,201` (Read), `opencode-servers/src/health.rs:451-453` (Read) | Any new HTTP `/api/info` probe or timer from feature/Registry; treating `Health::Checking`/`None` as unavailable |

---

## Narrow Item 1 — `GET /api/debug/location` Auth, Shapes, Cached `L`, `R-LOC` `fs.list` Matrix & Cold-`L` Rule

### 1.1 Route Placement & Middleware Matrix (`[verified by source]`)

`.middleware(Authorization)` is applied at the **root `Api` level** (`packages/protocol/src/api.ts:210` — `.annotateMerge(...).middleware(Authorization).middleware(SchemaErrorMiddleware)`, Read at `api.ts:203-211`), so **every** group below is protected by `authorizationLayer` when password is configured unless `authorization.ts` explicitly exempts its exact route path.

| Endpoint | Protocol definition | `locationMiddleware`? | Handler behavior | Empirical on `v2.7.0` |
|----------|--------------------|----------------------|------------------|----------------------|
| `GET /api/debug/location` (`debug.location`) | `packages/protocol/src/groups/debug.ts:44-52`: `success: Schema.Array(Location.PublicRef)` (verbatim line 45: `success: Schema.Array(Location.PublicRef),`) | **NO** — `.add(DebugGroup)` at `api.ts:197` has no `.middleware(locationMiddleware)` (Read `api.ts:197`). Also note `DELETE /api/debug/location` (`debug.ts:55-66`) evicts Locations — **never call DELETE**; `POST /api/debug/heap-dump` (`debug.ts:9`) pauses server & writes file — **never call** | `packages/server/src/handlers/debug.ts:40-46` (Read): `return yield* locations.keys` (`:44`) — pure `LocationServiceMap.keys` enumeration, **no `requestRef`, no `locations.get`, no Location boot** | `200`, `content-type: application/json`, cold body literal `[]`; populated body `[{"directory":"..."}]`, `etag` header **absent** |
| `GET /api/fs/list` (`fs.list`) | `packages/protocol/src/groups/fs.ts:53-57` (Read): `success: Location.response(Schema.Array(FileSystem.Entry))`; `ListQuery` at `fs.ts:9-14` has optional `path: Schema.String` + `LocationQuery` (`location[directory]` optional). **No `limit` parameter** | **YES** — `.add(FileSystemGroup.middleware(locationMiddleware))` at `packages/protocol/src/api.ts:186` (Read, verbatim) | `LocationMiddleware` (`packages/server/src/location.ts:96-110`, Read): `Effect.provide(locations.get(requestRef(request)))` + `locationErrors` (`:104-105`). `requestRef` (`:73-86`, Read): `query.get("location[directory]") \|\| (request.headers["x-opencode-directory"] ? decode(...) : fallback)` with `fallback = process.cwd()` (`:75`), and `Location.Ref.make({ directory: AbsolutePath.make(directory) })` (`:83-85` — `workspaceID` omitted → `undefined`). Handler `packages/server/src/handlers/fs.ts:34-49` (Read) maps `FileSystem.NotFoundError` → `new FileNotFoundError({ path: error.path, message: \`Directory not found: ${error.path}\` })` (`:42`) and `FileSystem.UnavailableError` → `serviceUnavailable` (503). `response` helper `server/src/location.ts:40-51` (Read) returns `{ location: new Location.Info({ directory: location.directory, project: location.project }), data: yield* data }` serialized via `Location.response`'s `PublicRef` schema | See full matrix in §1.5 — exact `topKeys`, `_tag`, envelope |
| `GET /api/info` (`server.info`) | `packages/protocol/src/groups/server.ts:45` (Read): `HttpApiEndpoint.get("server.info", "/api/info", ...)` | **NO** — `.add(ServerGroup)` at `api.ts:170` (Read) | `packages/server/src/handlers/server.ts` `server.info` reads `ServerInfo.Service` (from `requestServices` `routes.ts:256` — no Location service). **Ideal proxy-free readiness poll endpoint** with Basic auth | `200` at ~261–262 ms after spawn; response keys `["capabilities","hostname","paths","pid","urls","version"]` measured, `version == "2.7.0"`, `L` still `[]` after calling it |
| `GET /api/project` (`project.list`) | `ProjectGroup` `api.ts:183` `.add(ProjectGroup)` (Read) | **NO** | `packages/server/src/handlers/project.ts:9` `project.list(ctx.query)` → `packages/core/src/project.ts:476-485` (Read): pure `SELECT ... FROM project WHERE ...` (`visibleProject` `notLike(id, "scratch-%")` and `time_archived IS NULL` unless `archived` input) — zero upsert/resolve | `200`, **bare JSON array** (`projectBodyIsArray: true`), `L` stayed `0` (`[]`) |
| `GET /api/session` (`session.list`) | `packages/protocol/src/groups/session.ts:147-155` (Read): path literal `"/api/session"`, `success: Schema.Struct({ data: Schema.Array(PublicSessionInfo), cursor: ... })` (lines 149–155 verbatim) | **NO** `locationMiddleware` and **NO** `sessionLocationMiddleware` — `api.ts:174` `makeSessionGroup(sessionLocationMiddleware, formLocationMiddleware)` attaches `sessionLocationMiddleware` only on specific endpoints (`session.ts` `.middleware(sessionLocationMiddleware)` lines 406, 430, 450, 503, 552, 567, 815 — none at `session.list` line 147). Official desktop `TIER0_READS` comment confirms: `"Tier-0 reads for Home and routed sessions: pure SQLite/memory endpoints with zero LocationMiddleware fan-out"` with `"/api/project"`, `SESSION_INDEX_PATH`, `"/api/session/active"` (`boot.rs:243-245`, Read verbatim) | Pure DB `session.list(ctx.query)` (directory filter `directory=<enc>` works — empirically returned 1 session for `subDir`; `location[directory]` query param on `/api/session` is ignored and does not boot Location) | `200` `{ cursor, data }`; `POST /api/session` also `200` `{ data: {...} }` — **`debug.location` stayed `0` (`[]`) after ALL of them** |
| `GET /api/location` (`location.get`) | `packages/protocol/src/groups/location.ts:39-44` (Read): path literal `"/api/location"`, `.middleware(locationMiddleware)` at line 43 | **YES** (`.middleware(locationMiddleware)` line 43 verbatim) | Boots/caches Location via `locations.get(requestRef(request))` — bare call with no query uses `process.cwd()` → `Location.node` (`packages/core/src/location.ts:28-32`, Read): `const persist = ref.workspaceID !== undefined || (local && (yield* fs.isDir(ref.directory)));` (`:31`) then `project.resolve(...)` | Bare `GET /api/location` on scratch → `200` `topKeys: ["directory", "project"]`, `directoryMatchesCwd: true`, `debug.location` grew `0 → 1` (`[{ "directory": "<server-cwd>" }]`). **Probes must never call this endpoint** (`DC-06`) |
| `GET /api/event` (`event.subscribe`) | `packages/protocol/src/groups/event.ts:69-71` (Read): path literal `"/api/event"`, `success: HttpApiSchema.StreamSse({ data: EventSchema })` | **NO** — `api.ts:190` `.add(eventGroup)` (Read). **Basic auth required** (no exemption in `authorization.ts` — our harness used `Authorization: Basic ...` and got `200` `text/event-stream`) | `packages/server/src/handlers/event.ts` (shell read): first frame `type: "server.connected"` with `data: { stream: subscription.id }`, heartbeat `: heartbeat\n\n` every 15 s; `EventFeed.frame` `packages/server/src/event-feed.ts:43-45` formats `` `data: ${JSON.stringify(event)}\n\n` `` | `200`, `content-type: text/event-stream`; received `server.connected` + later events cleanly via `node:http` |

**Where `LocationServiceMap` lives (path correction to older research):** implementation is **`packages/core/src/location-services.ts`** (NOT `packages/server/src/location-services.ts`, which does not exist — `Read` returned File not found). `buildLocationServiceMap` is at `location-services.ts:47` and `LocationServiceMap.node` is provided in `routes.ts:114` (`applicationServiceNodes`) — mounted in server build (`routes.ts` Read lines 114, 262 `Layer.provide(layer)` providing `LocationMiddleware`).

### 1.2 Authentication — Source + Live Empirical (`[verified by source]` + `[verified empirically on isolated v2.7.0]`)

**Source facts:**
- Username is hardcoded `"opencode"`: `packages/server/src/auth.ts:21-23` `this.of({ ...input, username: "opencode" })`; password required only when non-empty (`auth.ts:30-41` `passwordOf` returns `undefined` for empty password → `required(config)` false → `authorizationLayer` pass-through at `authorization.ts:100`).
- Credential sources accepted by `credentialFromRequest` (`packages/server/src/middleware/authorization.ts:56-62`, Read):
  1. `auth_token` URL query parameter (`AUTH_TOKEN_QUERY = "auth_token"` at `authorization.ts:20`): value is **Base64 of `username:password`** (`decodeCredential` `authorization.ts:27-38` — `Base64.decodeString`, splits at first `:` into `username` and `password`).
  2. `Authorization` header matching `/^Basic\s+(.+)$/i` (`authorization.ts:59`) — Base64 of `username:password` (`"Basic " + base64("opencode:" + password)`).
  - Validation `ServerAuth.authorized` (`packages/server/src/auth.ts:44-49`, Read): requires `credentials.username === config.username` (`"opencode"`) and (`equalSecret(password, expected)` — SHA-256 `timingSafeEqual` at `auth.ts:35-37` — OR `verifySession` pairing token). **Neither `Bearer` tokens nor `x-opencode-password` headers are read in `credentialFromRequest`.**
- Exemptions from credential checks in `authorizationLayer` (`authorization.ts:109-137`, Read) are an **exact-route-path allowlist of ticketed/special connects only**: ticketed GET `PTY_CONNECT_PATH` / `PERSISTENT_PTY_CONNECT_PATH` / `MCP_CLIENT_PATH`, `PAIRING_CONNECT_PATH`, `MACHINE_LINK_PATH` WebSocket upgrade, `MACHINE_FILE_READ_PATH` with valid ticket, `BROWSER_TUNNEL_PATH` with browser-ticket upgrade. **There is NO general public path prefix allowlist and `DebugGroup`/`debug.location`/`server.info`/`/api/fs/list`/`/api/event` are all protected.** Unauthorized response (`unauthorizedResponse` `authorization.ts:74-79` and `UnauthorizedError` schema `packages/protocol/src/errors.ts:41-45` `httpApiStatus: 401`): status `401`, JSON `{ "_tag": "UnauthorizedError", "message": "Authentication required" }`, header `www-authenticate: Basic realm="Secure Area"` only when `challengeRequest` (`sec-fetch-mode` undefined or `"navigate"` — `authorization.ts:68-71`).

**Empirical results on isolated `v2.7.0` (`[verified empirically on isolated v2.7.0]`):**

| Request on `/api/debug/location` | Status | `Content-Type` / `WWW-Authenticate` | Parsed JSON / `_tag` |
|---------------------------------|--------|-------------------------------------|----------------------|
| `Authorization: Basic base64("opencode:<token>")` | `200` | `application/json` | `[]` cold (array) |
| No auth header | `401` | `application/json`; `www-authenticate: Basic realm="Secure Area"` | keys `["_tag", "message"]`, `_tag == "UnauthorizedError"` |
| `Authorization: Bearer <token>` | `401` | `application/json` | `_tag == "UnauthorizedError"` |
| `x-opencode-password: <token>` | `401` | `application/json` | `_tag == "UnauthorizedError"` |

**`Server::dress` auto-attaches `Authorization` — zero manual header plumbing needed (line-by-line verified chain, `[verified by source]`):**
- `get_json_within_with` (`crates/opencode-kit/src/client/http.rs:507-516`, Read):
  ```rust
  pub async fn get_json_within_with<T: Default>(
      &self,
      path: &str,
      timeout: Duration,
      decode: impl FnOnce(&[u8]) -> Result<T, String>,
  ) -> Result<T, WireError> {
      #[cfg(not(target_arch = "wasm32"))] let prepared = self.fetch_json_body_sync(path, timeout)?;
      #[cfg(target_arch = "wasm32")] let prepared = self.fetch_json_body_boxed(path, timeout).await?;
      finish_json_body(prepared, "GET", path, |body| decode(&body)).map(|(v, _, _)| v)
  }
  ```
  (`http.rs:507-516` — note exact signature `T: Default`, `impl FnOnce(&[u8]) -> Result<T, String>`).
- **Native chain:** `fetch_json_body_sync` (`http.rs:482-485`, Read) calls `self.exchange_with_limit_sync("GET", path, None, Some(timeout), &[], inline_limit(path))` — passes `headers = &[]` (no `x-opencode-directory`!) → `exchange_with_limit_sync` (`crates/opencode-kit/src/client/http/native.rs:21-43`, Read) → `exchange_get_singleflight_sync` (`native.rs:46-76`) → `exchange_get_cached_sync` (`native.rs:79-106`) → `exchange_once_sync` (`native.rs:124-126`) calls `self.dress_with_limit(a.get(url), headers, timeout, limit)` → `dress_with_limit` (`http.rs:625-627`, Read) delegates to `self.dress(...)` → **`dress` (`http.rs:583-586`, Read): `if let Some(a) = &self.auth { req = req.header("Authorization", a); }`**. Timeout applied at `http.rs:603-606`: `.timeout_global(Some(t))` on native. Also note native transport single-flight (`native.rs:31-33,58-75`): identical concurrent GETs on the same `Server` share one leader request (`Enter::Wait` waits up to caller `timeout` on a Condvar) — with distinct row `path` query strings URLs differ per row so rows never share single-flight; `/api/debug/location` fetched once per round also never self-contends.
- **Wasm chain:** `get_json_within_with` `http.rs:514` awaits `fetch_json_body_boxed` (`http.rs:486-489`) → `exchange_with_limit_boxed` (`http.rs:266-272`) → `start_wasm_exchange` (`http.rs:276-280`, `("GET", _) => self.dress_with_limit(a.get(url), headers, timeout, limit).call_async()`) → **`dress_with_limit` (`http.rs:609-613`, Read): `if let Some(a) = &self.auth { req = req.header("Authorization", a); }`** (wasm also has `dress` at `http.rs:611-613` equivalent — `dress_with_limit` lines 610–613 set `Authorization` directly).
- Therefore any `Server` resolved via `live_server_cloned()` / `own_server()` / `registry::server_for(&conn)` already carries its `auth: Some("Basic ...")` (set by `Server::new` `client.rs:321-328`, `with_basic_auth` `client.rs:368-374`, or `HttpBase::apply_auth` `crates/opencode-kit/src/servers/probe.rs:176-181` which calls `server.with_basic_auth(self.username.as_deref(), p)` when password non-empty — all Read-verified) and `get_json_within_with` sends `Authorization: Basic ...` automatically on both native and wasm.

### 1.3 Exact JSON Shapes, `_tag` vs `tag`, and `explanation()` / `WireError` Mechanics

**`/api/debug/location` (`[verified empirically on isolated v2.7.0]` + `[verified by source]`):**
- Source: `success: Schema.Array(Location.PublicRef)` (`debug.ts:45`), `PublicRef = Schema.Struct(Struct.omit(Ref.fields, ["workspaceID"]))` (`packages/schema/src/location.ts:14-16`, Read — `Ref` at `:9-12` has `directory: AbsolutePath`, `workspaceID: optional(WorkspaceID)`).
- Empirical: **bare JSON array** — cold literal `[]` (body bytes `2`, `rawIsEmptyArray: true`); populated `[{"directory":"<server-cwd>"}]` (redacted representation: `[{ "directory": "<server-cwd>" }]`). Measured `elementKeys: ["directory"]`, `anyWorkspaceID: false` on all non-empty reads, `Content-Type: application/json`, `ETag` absent. No envelope (`location`/`data` keys do not exist at top level because top level IS an array).
- Decode closure must NOT use `serde_json::from_slice::<Vec<String>>(bytes)` directly (elements are objects `{ "directory": ... }`, not strings!). Parse `serde_json::Value`, read `item.get("directory").and_then(Value::as_str)`. `Vec<String>: Default` is satisfied (`get_json_within_with` `T: Default` bound).

**`/api/fs/list` success & error wire shapes (`[verified empirically on isolated v2.7.0]` + `[verified by source]`):**
- Success `200` (`application/json`):
  - Top-level keys: **`["data", "location"]`** (envelope from `Location.response` `packages/schema/src/location.ts:34-36`: `Schema.Struct({ location: PublicRef, data })` — verbatim line 35 `return Schema.Struct({ location: PublicRef, data })`).
  - `location` object on wire: keys **`["directory"]`** only (`PublicRef` omits `workspaceID`; although server handler constructs `new Location.Info({ directory, project })` at `server/src/location.ts:44-47`, schema `success` encodes `Location.response` with `PublicRef` so `project` is stripped on wire — verified empirically `locationKeys: ["directory"]`). `location.directory` equals fixed `L` (`locationDirEqualsFixedL: true`).
  - `data` array: element keys **`["path", "type"]`** (`FileSystem.Entry` — `path` is relative to `L`, e.g. `../outside-L-target/alpha-marker.txt`, `type` `"file"` or `"directory"`, sorted directories first then `localeCompare` per `packages/core/src/filesystem.ts:203-214`, Read). Empty existing directory returns **`data: []`** (`dataLength: 0`, still `200` with `data` array present).
  - Headers on `200` `/api/fs/list`: `ETag` **absent** (`etag: null`), `Cache-Control` **absent** (`cacheControl: null`). Source cross-check: `etagMiddleware` (`packages/server/src/middleware/etag.ts:9-18`, Read) `CACHEABLE_PATHS` = `"/api/config"`, `"/api/config/shell"`, `"/api/model"`, `"/api/provider"`, `"/api/agent"`, `"/api/skill"`, `"/api/project"`, `"/api/location"` — **neither `/api/fs/list` nor `/api/debug/location` is in `CACHEABLE_PATHS`** (line 90 `if (!CACHEABLE_PATHS.has(requestPathname(request.url))) return response;`). And client native ETag cache only stores entries when server sent an `ETag` (`crates/opencode-kit/src/client/http/native.rs:141,` plus storage code in `native.rs`; `is_cacheable_path` in `etag_cache.rs:23-37` lists `SENSITIVE_PREFIXES` `"/api/credential"`, `"/api/pair"`, `"/api/fs/read"`, `"/api/experimental/machine/file"` but irrelevant since server never emits ETag on `/api/fs/list` or `/api/debug/location`). → **Zero 304/conditional-GET or client ETag-cache staleness on repeat probes of recreated folders** (empirically proven in §1.5: `recreate` `404 → 200` immediately on identical URL, and `rename away` `200 → 404` immediately!). Also `servers/fs` negative-404 cache is never touched because `get_json_within_with` never calls `cache::acquire` (compare `servers/fs.rs:125` and `:204` where `prepare_list_server`/`prepare_list_entries` call `cache::acquire` — both Read-verified; `get_json_within_with` goes straight to `fetch_json_body_*` → `exchange_with_limit_*` with no `servers::fs` reference).

- Error JSON bodies & `WireKind` construction:
  - `FileNotFoundError` (`packages/protocol/src/errors.ts:130-137`, Read): `Schema.TaggedError<...>()("FileNotFoundError", { path: Schema.String, message: Schema.String }, { httpApiStatus: 404 })` → HTTP `404`, `Content-Type: application/json`, JSON keys **`["_tag", "message", "path"]`**, `"_tag": "FileNotFoundError"`. **There is NO `"tag"` key in the JSON body** (`hasTagKey: false` in every probe response).
  - `LocationNotFoundError` (`errors.ts:5-9`, Read): `httpApiStatus: 404`, fields `{ location: Location.PublicRef, message: Schema.String }` → HTTP `404`, JSON keys **`["_tag", "location", "message"]`**, `_tag == "LocationNotFoundError"`, `location` object has `{"directory": "..."}`. Produced by `locationErrors` (`packages/server/src/location.ts:24-38`, Read) when `locations.get(...)` fails with `FileSystem.DirectoryNotFoundError` (e.g. nonexistent `location[directory]`). **Distinguish from row `FileNotFoundError` — both are 404, separated strictly by `_tag`!**
  - `UnauthorizedError`: HTTP `401`, `_tag == "UnauthorizedError"`, keys `["_tag", "message"]`.
  - Untagged route 404 (e.g. `/api/nonexistent-neutral-route`): HTTP `404`, `content-type` header empty string (`""`), body **0 bytes** (`byteLength: 0`).
  - How `WireKind` gets `tag`: `Answer::refusal` (`crates/opencode-kit/src/client/http.rs:650-665`, Read):
    - `200..=299` → `None` (no error);
    - `300..=399` → `WireKind::Redirected { status: self.status, location: self.location.clone() }` (`:654`);
    - `400..` → `let (tag, message, is_snf) = explanation(&self.content_type, &self.body);` (`:656`) and `WireKind::Status { status: self.status, tag, message }` (`:658`).
  - `explanation` is in **`crates/opencode-kit/src/wire_error.rs:393-418`** (NOT defined in `http.rs` — `http.rs:24` `use crate::wire_error::{WireError, WireKind, explanation, is_json, parse_retry_after};`). Read lines 393–418 verbatim:
    - Checks `is_json(content_type)` first (`wire_error.rs:395`): `is_json` (`wire_error.rs:420-423`) accepts media type equal (case-insensitive) to `"application/json"` or ending with `"+json"`. **If a proxy returns JSON with `_tag` but `Content-Type: text/plain` or missing, `explanation` returns `(None, ...)` → `tag: None` → `Inconclusive`** (extra safety against spoofed proxy error bodies).
    - Tag extraction line 398 verbatim: `let tag = v["_tag"].as_str().or_else(|| v["name"].as_str()).or_else(|| v["error"]["code"].as_str()).map(str::to_owned);` → for OpenCode JSON errors `tag == v["_tag"]` = `Some("FileNotFoundError")` / `Some("LocationNotFoundError")` / `Some("UnauthorizedError")`.
    - Non-JSON branch (`:415-417`): for untagged 0-byte body with `content_type == ""`, `is_json` false and `plain` (`text/plain`) false → returns `(None, None, false)` → `WireKind::Status { status: 404, tag: None, message: None }`.
  - **`WireError` struct & `WireKind` types (`crates/opencode-kit/src/wire_error.rs`, Read):**
    - `WireError` (`wire_error.rs:13-19`): `pub method: &'static str`, `pub path: String` ("The path asked for, query included" `:15`), `pub kind: WireKind`, and **private field** `session_not_found: bool` (`:18`) → external crates **cannot construct `WireError { ... }` struct literals**; public constructor `pub fn new(method: &'static str, path: &str, kind: WireKind) -> WireError` exists at `wire_error.rs:58` (use this if Story/code constructs sample `WireError` values). Destructuring by pattern or reading `err.kind` is fine (`kind` is `pub`).
    - `WireKind` (`wire_error.rs:22-49`) verbatim variants (all quoted from Read lines):
      - `Unreachable(String)` (`:25`), `TimedOut` (`:27`), `Dropped(String)` (`:29`), `Tls(String)` (`:31`),
      - `Redirected { status: u16, location: Option<String> }` (`:34`),
      - `NotOpenCode { status: u16, what: String }` (`:36`),
      - `Status { status: u16, tag: Option<String>, message: Option<String> }` (`:39` — exact field name **`tag`**, type `Option<String>`; **`tag.as_deref() == Some("FileNotFoundError")`** works because `tag` is `Option<String>`),
      - `Shape(String)` (`:41`), `TooLarge { limit: u64, length: Option<u64> }` (`:44`), `PartialOutput { head: std::sync::Arc<str>, at_least: u64 }` (`:46`), `Other(String)` (`:48`).
    - `WireKind` also has `transport` mapping `ureq` errors (`wire_error.rs:319-345` native: `ureq::Error::Timeout` → `WireKind::TimedOut`, `HostNotFound`/`ConnectionFailed`/conn-refused/network-down → `Unreachable`, reset/aborted/eof → `Dropped`, `Tls` → `Tls`). `WireError` `Display` (`wire_error.rs:222-229`) prints `"{method} {path}: {kind}"` including full URL query — **never log `err`, `format!("{:?}", err)`, `err.to_string()`, `err.message()`, or store `WireError`** (`P-security` / `AVL-04` — `message` contains `Directory not found: <full path>` from `handlers/fs.ts:42` and `Location not found: <full path>` from `server/location.ts:33`).

### 1.4 Probe Decode Closures & Fieldless Classification (Concrete Verified Code)

`get_json_within_with` body/error pipeline (`http.rs:689-755`, Read):
- `prepare_json_body` (`:690-699`): first calls `self.refusal` — any non-2xx returns `Err(WireError)` **before `decode` is invoked**. On 2xx, if body empty and (`status == 204` or JSON content-type) returns `PreparedJson::Empty` (`:694`); if non-JSON `Content-Type` returns `WireError` with `WireKind::NotOpenCode { status: self.status, what: ... }` (`:695-697` — e.g. HTML 200 login wall → `Inconclusive`).
- `finish_json_body` (`:746-755`): `PreparedJson::Empty` → `Ok((T::default(), 0, parsing))` (`:748`) — for `T = Option<usize>` that is **`Ok(None)`**, which our classifier maps to **`Inconclusive` (never `Available`)**. For non-empty body, if `decode` returns `Err(e)`, `json_parse_error` (`:742-744`) wraps it into **`WireKind::NotOpenCode { status, what: format!("JSON that doesn't parse ({err})") }`** — NOT `WireKind::Status` — so our catch-all `Err` arm maps it to `Inconclusive` cleanly (use a static short literal for the `decode` `Err(String)` text so it never embeds response data).

**Recommended decode closures (`#[cfg]`-free, work in adapter `probe.rs` on both native and wasm; `serde_json` is direct dep in both feature and adapter):**

```rust
// Target type T = Option<usize> (Option<usize>: Default holds; T::default() = None on empty 204).
fn decode_fs_list(bytes: &[u8]) -> Result<Option<usize>, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "invalid json".to_owned())?;
    if value.get("data").is_some_and(serde_json::Value::is_array) {
        // Constant Some(1): means "valid fs.list envelope with data array".
        // Empty dir data=[] also returns Ok(Some(1)) -> Available (never count-based).
        return Ok(Some(1));
    }
    Err("missing data array".to_owned())
}

// Target type T = Vec<String> (Vec<String>: Default holds; T::default() = [] on empty body).
fn decode_debug_location_dirs(bytes: &[u8]) -> Result<Vec<String>, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "invalid json".to_owned())?;
    let arr = value.as_array().ok_or_else(|| "not array".to_owned())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(dir) = item.get("directory").and_then(serde_json::Value::as_str)
            && !dir.is_empty()
        {
            out.push(dir.to_owned());
        }
    }
    Ok(out)
}
```
(Note: uses `let` chains `if let Some(dir) = ... && !dir.is_empty()` — edition is `"2024"` at `packages/desktop/Cargo.toml:85`, `[verified by source]`, and feature `sessions.rs:252` already uses `if old_visible && let Some(old) = old_key` so let-chains compile throughout this crate. `ok_or_else` is used — zero `.unwrap()`/`.expect()`.)

**Pure fieldless classification (place in feature `availability.rs` as `pub fn classify_probe_answer(result: Result<Option<usize>, opencode_kit::wire_error::WireError>) -> ProbeAnswer` — feature already depends on `opencode-kit` at `features/workspace-registry/Cargo.toml:12` and `wire_error` is `pub mod` at `opencode-kit/src/lib.rs:29`):**

```rust
use opencode_kit::wire_error::{WireError, WireKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeFailKind {
    Timeout,
    Transport,
    Auth,
    Forbidden,
    ServerError,
    BadBody,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeAnswer {
    Available,
    Missing,
    Inconclusive(ProbeFailKind),
}

pub fn classify_probe_answer(
    result: Result<Option<usize>, WireError>,
) -> ProbeAnswer {
    let err = match result {
        Ok(Some(_)) => return ProbeAnswer::Available,
        Ok(None) => return ProbeAnswer::Inconclusive(ProbeFailKind::BadBody),
        Err(err) => err,
    };
    // Only inspect & drop fieldless kind facts; never retain or print err.path/message.
    match err.kind {
        WireKind::Status { status: 404, tag, .. }
            if tag.as_deref() == Some("FileNotFoundError") =>
        {
            ProbeAnswer::Missing
        }
        WireKind::TimedOut => ProbeAnswer::Inconclusive(ProbeFailKind::Timeout),
        WireKind::Status { status: 401, .. } => {
            ProbeAnswer::Inconclusive(ProbeFailKind::Auth)
        }
        WireKind::Status { status: 403, .. } => {
            ProbeAnswer::Inconclusive(ProbeFailKind::Forbidden)
        }
        WireKind::Status { status, .. } if (500..600).contains(&status) => {
            ProbeAnswer::Inconclusive(ProbeFailKind::ServerError)
        }
        WireKind::Unreachable(_) | WireKind::Dropped(_) | WireKind::Tls(_) => {
            ProbeAnswer::Inconclusive(ProbeFailKind::Transport)
        }
        WireKind::NotOpenCode { .. } | WireKind::Shape(_) => {
            ProbeAnswer::Inconclusive(ProbeFailKind::BadBody)
        }
        WireKind::Redirected { .. }
        | WireKind::Status { .. }
        | WireKind::TooLarge { .. }
        | WireKind::PartialOutput { .. }
        | WireKind::Other(_) => ProbeAnswer::Inconclusive(ProbeFailKind::Other),
    }
}
```
- Every `WireKind` variant from `wire_error.rs:22-49` is covered exhaustively without `_` wildcard and without moving any `String` out into retained state (`String` fields dropped at match end inside function scope; `ProbeAnswer` is `Copy` fieldless).
- Exact `DC-07` invariants: `tag.as_deref() == Some("FileNotFoundError")` with `status: 404` is the ONLY arm returning `ProbeAnswer::Missing` (`→ RowAvailability::Unavailable`). `LocationNotFoundError` (`tag.as_deref() == Some("LocationNotFoundError")`) falls into `WireKind::Status { .. }` catch arm → `Inconclusive(Other)` — matches `SUMMARY.md:105` rule 7 and `AVL-06`. Untagged 404 (`tag: None`), HTML/non-JSON 404/200 (`tag: None` or `NotOpenCode`), `401`, `403`, `500`, `503`, `TimedOut`, `Unreachable`, `Dropped`, `Tls`, `Ok(None)` all land in `Inconclusive(...)`. Note `ProbeFailKind` bucket distinctions among non-`Missing` kinds are diagnostic-internal only — all map to identical row behavior (`Inconclusive` preserving `last`).
- Bonus for code audit / Story optional checks: sample `WireError` values can be constructed without touching struct literals via `WireError::new("GET", "/neutral", WireKind::Status { status: 404, tag: Some("FileNotFoundError".to_owned()), message: None })` (`WireError::new` public at `wire_error.rs:58`).

### 1.5 Live Empirical Setup, Classification Matrix & Encoding (`[verified empirically on isolated v2.7.0]`)

**Sandbox & process protocol used (Phase 6/7 proven recipe from `07-04-SUMMARY.md:324-330` extended for server probes):**
- External temp only: `mktemp -d /private/var/folders/<user-temp>/T/opencode/p8-research-...` (recorded here generically as `<sandbox>`; never inside repo). Server cwd `<sandbox>/neutral-cwd` — plain non-git (`git -C ... rev-parse --show-toplevel` failed, `cwdIsGitRepo: false`), zero config files (`cwdHasConfigFiles: 0`), containing `neutral-subdir/`. Separate sibling directories outside `cwd`: `outside-L-target/` (with `alpha-marker.txt`, `beta-note.md`, `subfolder-a/`), `empty-dir-target/`, `regular-file-target.txt`, `probe space & 目录-a/`, `probe!()'()* /` (actual name `probe!()'()*`), `trail-space-dir ` (trailing space), `official-archived-dir/` (and `official-git-project/` git repo in Round 3).
- Spawn: `<installed-opencode>` resolved from PATH (`command -v opencode`; `opencode --version` → `opencode v2.7.0`, symlink to Mach-O arm64 executable — directly spawned, not a shell wrapper). Args `["serve", "--hostname", "127.0.0.1", "--port", "<freePort>"]` with `<freePort>` picked by binding `net.createServer` on `127.0.0.1:0` then closing (`07-04` method; `--port 0` not needed). `detached: true`, and **`pgid === child.pid` asserted via `ps -o pgid= -p <pid>` before any signal** (`pidPgidVerified: true` / `pidPgidMatch: true` on all 6 server launches across R1/R2/R3).
- Env: random 24-byte hex token per launch set in BOTH `OPENCODE_SERVER_PASSWORD` and `OPENCODE_PASSWORD`; isolated `HOME`, `OPENCODE_TEST_HOME`, `XDG_DATA_HOME`/`XDG_CONFIG_HOME`/`XDG_CACHE_HOME`/`XDG_STATE_HOME`, `TMPDIR` under `<sandbox>/home`; **`OPENCODE_DB` set to explicit `<sandbox>/db/opencode.db`** (verified honored — see DB path section below); `OPENCODE_DISABLE_MODELS_FETCH=1`; `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` and lowercase variants **deleted** from child env; `NO_PROXY=127.0.0.1,localhost` and `no_proxy=127.0.0.1,localhost` set.
- HTTP client: Node built-in `node:http` (`http.request({ hostname: "127.0.0.1", port, path, method, family: 4, timeout: 15000, headers })`) — never consults proxy env vars; Basic `Authorization: Basic base64(opencode:<token>)` where specified. Tokens asserted absent from all serialized output (`out.includes(token)` throw guard before `console.log`).
- Stop: `process.kill(-pgid, "SIGTERM")` ONLY on own verified PGID (`pgid === pid`), await exit, then verify `process.kill(pid, 0)` throws `ESRCH` and `process.kill(-pgid, 0)` throws `ESRCH` (`esrch: true`, `pgidGone: true` on every server stop). **`opencode serve v2.7.0` exits with numeric `exitCode: 143`, `exitSignal: null` on SIGTERM** (handles SIGTERM by exiting `128+15` cleanly; SQLite DB fully closed/checkpointed and hash-consistent on subsequent offline read-only opens). Sandboxes deleted with `fs.rmSync(..., { recursive: true, force: true })` — final `leftoverResearchDirs: []` and zero `p8-research-*` dirs on disk. Pre-existing `opencode-pty` user helper process (PID outside our spawned set, belonging to another desktop app) observed alive before and untouched after (`preexistingAllStillAlive: true`); zero `opencode`/`opencode-desktop` processes killed or signaled.

**Repo checkout version vs installed binary version:**
- Installed CLI: **`v2.7.0`** (`opencode --version` and live `GET /api/info` `"version": "2.7.0"`).
- Repo checkout `packages/cli/package.json` `"version"` field: **`"2.6.7"`** (`[verified by source]` Read of `packages/cli/package.json:4` — `"version": "2.6.7",`). Repo is **behind** installed published binary `v2.7.0` by patch/minor version label (`2.6.7` vs `2.7.0`).
- Contract comparison between live `v2.7.0` and repo source in this checkout:
  - `debug.location` bare array of `Location.PublicRef` (`{"directory": ...}`), `workspaceID` omitted: **matches** `debug.ts:45` + `schema/src/location.ts:14-16`.
  - `fs.list` `{ "location": { "directory": ... }, "data": [...] }` envelope with `FileNotFoundError` / `LocationNotFoundError` 404 `_tag` and `UnauthorizedError` 401 `_tag`: **matches** `fs.ts:55`, `schema/location.ts:34-36`, `errors.ts:5-9,130-137`, `handlers/fs.ts:40-43`, `server/location.ts:24-51`, `filesystem.ts:112-122,197-215`, `environment/local.ts:61-67`.
  - `GET /api/info` 200 object keys `capabilities/hostname/paths/pid/urls/version`: **matches** `server-info`/handler fields (`handlers/server.ts` `version`, `pid`, `hostname`, `urls`, `paths`/`capabilities` — schema `ServerInfo` includes `paths`).
  - `GET /api/project` bare array and `GET /api/session` `{ data, cursor }`: **match** `handlers/project.ts:9` (`project.list` returns array of `Info`) and `groups/session.ts:149-155` (`Schema.Struct({ data: ..., cursor: ... })` verbatim).
  - SSE `/api/event` `data: <json>\n\n` frames with `type` and `data` (`server.connected` first frame, `project.updated` on project write): **match** `handlers/event.ts` + `event-feed.ts:43-45` + `schema/src/event.ts:133-140`.
  - **Conclusion:** every contract `R-LOC` depends on is **identical between repo source (`2.6.7` manifest) and live `v2.7.0`** — no v2.7.0-vs-repo contract drift affecting `R-LOC`. (Minor non-`R-LOC` observation: live `POST /api/session` wraps reply in `{ "data": { ... } }`; planner does not use `POST /api/session` in probes, only in gate fixture setup where reading status `200` suffices.)

**Full `R-LOC` classification matrix on live `v2.7.0` with fixed cached `L`** (`L` = cached `<server-cwd>` from `debug.location`, sorted first; every request below used `location%5Bdirectory%5D=<rfc3986(L)>` and `path=<rfc3986(exact abs target)>` via `get`-equivalent `node:http` GET — no `servers/fs` cache involved). Two full rounds were run (round 1 "first-load", round 2 "reconnect-equivalent"); results were **identical in status, `_tag`, and classification across both rounds**:

| Case | HTTP status | `Content-Type` | Top-level JSON keys / shape | `_tag` value | `kitExplanationTag` equivalent (`WireKind::Status.tag`) | `data` length / markers | `DC-07` classification |
|------|-------------|----------------|-----------------------------|--------------|--------------------------------------------------------|-------------------------|------------------------|
| Existing dir **outside `L`** with 2 marker files + 1 subdir | `200` | `application/json` | `["data","location"]`; `locationKeys: ["directory"]`, `location.directory == L` (`true`) | — (success) | — | `data` array len `3`, entry keys `["path","type"]`, marker hits `2`, `subfolderFound: true` | `Available` (`Ok(Some(1))` — decode closure `data` is array `true`) |
| Empty existing dir outside `L` | `200` | `application/json` | `["data","location"]` | — | — | `data` array **`len: 0`** (`dataIsArray: true`) | `Available` (`Ok(Some(1))` — `data.length == 0` never makes it `None`) |
| Nonexistent absolute `path` outside `L` | `404` | `application/json` | `["_tag","message","path"]`, `"tag" in body == false` (`hasTagKey: false`) | **`"FileNotFoundError"`** | `Some("FileNotFoundError")` | n/a | **`Unavailable` (`Missing`)** — `tag.as_deref() == Some("FileNotFoundError")` exact match |
| **Regular file passed as `path` (`WrongKind`)** | **`404`** | **`application/json`** | `["_tag","message","path"]` | **`"FileNotFoundError"`** | **`Some("FileNotFoundError")`** | n/a | **`Unavailable` (`Missing`)** — **`AVL-05` file-as-directory confirmed on live `v2.7.0`, NO critical surprise!** |
| Path with space + `&` + non-ASCII existing (`probe space & 目录-a`) | `200` | `application/json` | `["data","location"]` | — | — | `data` len `1` | `Available` |
| Path with space + `&` + non-ASCII missing | `404` | `application/json` | `["_tag","message","path"]` | `"FileNotFoundError"` | `Some("FileNotFoundError")` | n/a | `Unavailable` (`Missing`) |
| Path with `!` `'` `(` `)` `*` existing (`probe!()'()*`) with RFC 3986 encoding | `200` | `application/json` | `["data","location"]` | — | — | `data` len `0` | `Available` |
| Trailing-space dir exact un-trimmed `path` (`trail-space-dir `) | `200` | `application/json` | `["data","location"]` | — | — | `data` len `0` | `Available` |
| Same trailing-space dir **with `.trim()` applied** (`trail-space-dir`) | **`404`** | `application/json` | `["_tag","message","path"]` | `"FileNotFoundError"` | `Some("FileNotFoundError")` | n/a | Would wrongly classify `Unavailable` → **empirical proof of `m-3` `.trim()` trap** |
| Untagged 404 (unknown route `/api/nonexistent-neutral-route`) | `404` | `""` (empty/absent) | non-JSON, `byteLength: 0` (0-byte body) | none | **`None`** (`tag: None` in `WireKind::Status { status: 404, tag: None, message: None }`) | n/a | **`Inconclusive`** (never `Missing` on status `404` alone) |
| `/api/fs/list` without auth header (`401`) | `401` | `application/json` | `["_tag","message"]` | `"UnauthorizedError"` | `Some("UnauthorizedError")` | n/a | **`Inconclusive`** |
| `location[directory]` = **nonexistent directory** (only `location` fails, `path` valid outside dir) | `404` | `application/json` | `["_tag","location","message"]`, `locationKeys: ["directory"]` | **`"LocationNotFoundError"`** | `Some("LocationNotFoundError")` | n/a | **`Inconclusive`** (`tag` is `"LocationNotFoundError"` ≠ `"FileNotFoundError"`). Failed Location boot left `debug.location` raw JSON **unchanged** (`lUnchangedByFailedLocationBoot: true`) |
| Cached `L` directory temporarily renamed on disk after Location already cached, `path` = outside abs dir | `200` | `application/json` | `["data","location"]`, `location.directory == L` | — | — | `data` len `3` (outside target listed fine) | `Available` — cache hit doesn't re-stat `L` and absolute `path` resolves outside `L` (`filesystem.ts:199-201`) |
| Recreate folder test: probe `recreate` missing → `fs.mkdirSync` + write file → probe **identical URL immediately** | `404` → **`200`** | `application/json` | before `["_tag","message","path"]`, after `["data","location"]` | before `"FileNotFoundError"`, after success | before `Some("FileNotFoundError")`, after `None` | after `data` len `1` (`fresh-file.txt` present) | `Unavailable` → **`Available` immediately (zero 120s/300s negative-cache stickiness, zero ETag stickiness)** |
| Rename-away test: folder created & present (`200`) → `fs.renameSync` away → re-probe **identical URL immediately** | `200` → **`404`** | `application/json` | after rename `["_tag","message","path"]` | after `"FileNotFoundError"` | after `Some("FileNotFoundError")` | n/a | `Available` → **`Unavailable` immediately** |

**`WrongKind` source chain (matches live observation 100%, `[verified by source]`):**
1. `packages/core/src/environment/local.ts:61-67` (Read): `list` does `const info = yield* stat(value, true)` (`:63`, `follow=true` so symlinks to directories work — matches `SUMMARY.md:105`), then `if (info.type !== "directory") return yield* new WrongKind({ path: value, actual: info.type })` (`:64`, verbatim).
2. `packages/core/src/filesystem.ts:112-122` (Read): `mapMissing` maps `"Environment.NotFound"` → `new NotFoundError({ path: target })` (`:118`) and **`"Environment.WrongKind": () => Effect.fail(new NotFoundError({ path: target }))`** (`:119`, verbatim), and `"Environment.Failed": Effect.die` (`:120` → defect → HTTP 500, so permission/I/O failures stay 500 `Inconclusive`, not `Missing`). `FileSystem.list` (`filesystem.ts:197-202`): `if (unavailable) return yield* new UnavailableError(...)` (`:198` → 503 `ServiceUnavailableError` `errors.ts:65-72`); `const directory = envPath.resolve(location.directory, input.path ?? ".");` (`:200`); `const items = yield* mapMissing(environment.files.list(directory), RelativePath.make(input.path ?? "."))` (`:201`). Comment at `:199` verbatim: `// Navigation can leave the cwd without activating another Location.`
3. `packages/server/src/handlers/fs.ts:40-43` (Read): `"FileSystem.NotFoundError"` → `new FileNotFoundError({ path: error.path, message: \`Directory not found: ${error.path}\` })` (`httpApiStatus: 404` at `errors.ts:136`).
4. `packages/protocol/src/api.ts:186` + `packages/server/src/location.ts:100-106`: `/api/fs/list` runs inside `locations.get(requestRef(request))` provided context. For fixed cached `L`, `requestRef` canonicalizes to the same `RcMap` key (proof below).

**Source `path` outside `L` proof (`[verified by source]`):**
- `read` has containment checks `if (!FSUtil.contains(location.directory, absolute, envPath))` at `filesystem.ts:179` and realpath containment at `:183`.
- **`list` (`filesystem.ts:197-215`) has NO `FSUtil.contains` check at all** — it resolves `envPath.resolve(location.directory, input.path ?? ".")` (`:200`) and lists `directory` directly (`:201`). `packages/protocol/src/groups/fs.ts:63-64` endpoint description explicitly says listing includes `"parents and siblings outside its directory"` and `"listing does not switch locations"`. Live empirical confirmed outside-`L` `path` (`<sandbox>/outside-L-target` sibling of `L = <sandbox>/neutral-cwd`) returned `200` with all markers.

### 1.6 Cache-Hit / Zero-Boot / Zero-DB-Write / SSE Proofs & `L` Canonicality

**Why fixed cached `L` never boots or writes `project` (`[verified by source]` chain + empirical proof):**
1. `locations.keys` handler (`handlers/debug.ts:40-46`) calls `LocationServiceMap.Interface.keys`, implemented at `packages/core/src/location-services.ts:250` (Read): `keys: Effect.map(cached, (keys) => Array.from(MutableHashSet.fromIterable(keys.map((key) => key.ref))))` — enumerates cached `key.ref` values without calling `locations.get` or booting anything.
2. Every cached `RcMap` key is constructed by `at` at `location-services.ts:182` (Read verbatim): `const at = (ref: Location.Ref): Key => ({ ref: LocationServiceMap.canonical(ref), instance: undefined });` and `get: (ref) => get(at(ref))` (`:224`) → `inner.get(key)` (`:184`, `inner` is the `LayerMap` wrapping `inner.rcMap`).
3. **Private-instance residual boundary resolved:** `Key` also has a private-instance shape `{ ref: canonical(ref), instance: { owner, key } }` (built in `instances` at `location-services.ts:252-263`, private boot branch at `:109` `if (key.instance) return ...`). In theory `keys` (`:250`) only returns `key.ref` (dropping `instance`), so a `ref` cached ONLY as a private instance could lack a default (`instance: undefined`) entry. **Checked callers:** `rg -n '\.instances\b|locations\.instances'` across `packages/core/src` and `packages/server/src` returned **zero callers of `LocationServiceMap.Interface.instances`** (only an unrelated local variable `instances` in `packages/core/src/machine/machines.ts:526`). `Interface.instances` (`location-service-map.ts:31` — optional field `readonly instances?:`) is therefore never registered on standard desktop server scopes, so every cached `RcMap` key has `instance: undefined` and `at(requestRef)` always addresses an existing default entry.
4. `workspaceID` boundary: HTTP `requestRef` always builds `Location.Ref.make({ directory: AbsolutePath.make(directory) })` with no `workspaceID` (`server/src/location.ts:83-85`, Read verbatim) → `workspaceID` is `undefined` (`location-service-map.ts:69` key string `${normalized.directory}\0${normalized.workspaceID ?? ""}`). `debug.location` serializes `Ref` through `PublicRef` which omits `workspaceID` — for default HTTP Locations `workspaceID` is already `undefined`, so round-tripping `directory` through `location[directory]` reproduces the exact `Ref`. (If a workspace-scoped `workspaceID != undefined` Location were somehow cached, passing its `directory` without `workspaceID` would address a *different* key — another reason the empirical `project` SHA + SSE gate is mandatory; on standard desktop server scopes all Locations come from HTTP `locationMiddleware` with `workspaceID: undefined`.)
5. Canonical idempotence: `LocationServiceMap.canonical` (`packages/core/src/location-service-map.ts:78-87`, Read) normalizes via `path.posix.normalize` (or `path.win32` on win32 non-`/` paths) and strips trailing separator except root (`:82-84`), preserving `workspaceID`. `key.ref` in `debug.location` already went through `canonical` at `location-services.ts:182`. Passing `L` verbatim (`path` query percent-encoded, `L` **not `.trim()`ed**) back as `location[directory]` → `requestRef` wraps in `Ref` (same string, `workspaceID: undefined`) → `canonical` is **idempotent** (`path.normalize` of already-normalized string = same string; trailing separator already stripped) → identical `Key` → `inner.get` hits `RcMap` cache.
6. Cache TTL & cache-hit behavior: `{ idleTimeToLive: Duration.infinity }` (`location-services.ts:171`, Read verbatim) — healthy cached graphs are retained indefinitely. Cache hit in `LayerMap`/`RcMap` does **not** re-run the build callback at `location-services.ts:127-128` (`for (const listener of listeners) listener(key.ref)` `onBoot` listeners live inside the `LayerMap.make` build callback — only invoked on build/cache miss, not on hit) and does not run `Location.node` (`packages/core/src/location.ts:21-40` — `project.resolve` at `:32` runs only when building the `Location` layer) nor `FileSystem` boot `realPath`/`access` gate (`filesystem.ts:156-169`). Only pure `FileSystem.list` filesystem `stat` + `readdir` runs (`local.ts:61-66`).
7. Failed Location boot cleanup: on failed build `Exit` (`location-services.ts:143-158`) `MutableHashMap.remove(builds, key)` and `inner.invalidate(key)` remove failed entries from cache — matches empirical `debug.location` unchanged after `LocationNotFoundError` probe (`lUnchangedByFailedLocationBoot: true`).

**Empirical before/after & DB/SSE evidence on isolated `v2.7.0` (`[verified empirically on isolated v2.7.0]`):**

| Proof item | Observed result |
|------------|-----------------|
| `debug.location` raw HTTP JSON string before vs after full fixed-`L` round 1 (`round1`; all 14 matrix cases in round used fixed `L`, and untagged router 404 never reaches middleware) | **`lRawJsonIdenticalBeforeAfterRound: true`**, `lCountBefore: 1`, `lCountAfter: 1` |
| `debug.location` raw HTTP JSON string before vs after fixed-`L` round 2 (`round2`) | **`lRawJsonIdenticalBeforeAfterRound: true`**, `lCountBefore: 1`, `lCountAfter: 1` |
| `project` table full-row canonical SHA-256 (pre-probe online RO → mid after round 1 → post round 2 online RO → **offline after clean SIGTERM full server stop**) | Count `3 → 3 → 3 → 3`; SHA-256 identical across all four (`projectFullRowShaMatchesPreProbeBaseline: true`, `projectShaSame: true`; SHA prefix `ec5467b45225…` in R2; R3 with different seed SHA also matched pre-probe `projectShaSame: true`) |
| `worktree` table full-row canonical SHA-256 (non-empty `worktree` fixture in R3 git project) | R2 non-git `worktree` count `0` SHA identical; **R3 git `worktree` count `1 → 1`, full-row SHA identical (`worktreeShaSame: true`, `worktreeColumns: ["project_id","directory","strategy","time_created"]`)** |
| Probing an **archived project's own directory as row `path`** (R3: pure-SQL archived official project directory included among probed `path`s with fixed `L`) | `project` count unchanged (`3`), full-row `project` SHA unchanged, archived `time_archived` still **`1700000000000`** (`pureSqlTa: 1700000000000`) — **cached `L` probe on an archived project's folder does NOT unarchive it** |
| Probing a newly created on-disk non-project directory not in `project` table | `project` count unchanged (no `project` row inserted for probed non-project row dirs) |
| Server session rows (`session_v2`) across probes | Count `1 → 1` (`sessionV2Count: 1`), full-row SHA identical before/mid/after/offline (`sessionV2ShaMatchesPreProbeBaseline: true`) — probes create/modify zero sessions |
| SSE `/api/event` `project.updated` count during pure fixed-`L` rounds (SSE open from before baseline through both rounds + 500 ms settle) | **`projectUpdatedCount: 0`** (`r.sseDuringPureFixedLRounds.projectUpdatedCount == 0`) |
| **Negative control on separate scratch server**: `GET /api/fs/list?location%5Bdirectory%5D=<row_dir>&path=<row_dir>` (`location[directory]=row_dir`, forbidden `R-LOC` violation) | `fsListStatus: 200`, **`project` count `0 → 1` (`+1`)**, **`project.updated` SSE count `1`** — proves gate's `project` count/SHA and SSE checks **do catch** transport violations |
| Omitted `location[directory]` on scratch `/api/fs/list?path=<abs>` (diagnostic-only) | Status `200`, `location.directory` became `<server-cwd>`, `debug.location` grew `0 → 1` (`["<server-cwd>"]`) and SSE captured **`project.updated: 1`** plus one each of 11 other `*.updated` boot/catalog events (`integration/provider/model/agent/command/skill/artifact/websearch/reference/plugin.updated`). Never do this in probes |

**Important gate SSE filtering lesson from live run:** during pure fixed-`L` probe rounds `project.updated` was **0**, while non-project background catalog notifications (`model.updated`, `provider.updated`, `integration.updated`, etc., 1 each from initial server/plugin init after `server.connected`) DID appear in the SSE stream if captured immediately after cold server start. Therefore the gate must assert **`project.updated` events attributable to probes == 0** (matching `PITFALLS.md:1727` and `ROADMAP.md:81` exact wording) — **NOT** total SSE event count == 0 — and should start SSE capture before probes and quiesce startup noise before baseline (see §4 gate notes).

### 1.7 Cold `L` Emptiness & Desktop Startup Source Trace (`DC-17` `Phase::Ready` `L` Frequency)

**Measured cold `L` progression on standalone `opencode serve v2.7.0` (never call `/api/location` before stage A; all stages `[verified empirically on isolated v2.7.0]`):**

| Stage | Requests executed (all with Basic auth `opencode:<token>` unless noted) | Status / response shape | `GET /api/debug/location` count & raw shape right after |
|-------|-------------------------------------------------------------------------|-------------------------|----------------------------------------------------------|
| (a) Cold listen (before any `/api/project` or `/api/session`) | Polled `GET /api/info` until `200` (7 polls; `/api/info` first `200` at **261 ms** after spawn), then immediately `GET /api/debug/location` (completed ~**262 ms** after spawn) | `/api/info` `200`; `debug.location` `200`, `Content-Type: application/json` | **`count: 0`, body literal `[]` (`rawIsEmptyArray: true`)**. Cold `LocationServiceMap` is empty at listen (`location-services.ts` lazy `inner.get` — no startup pre-boot of `process.cwd()`). R3 confirmed independently: `coldLAfterOnlyInfo: []` on a fresh DB with zero project rows |
| (b) `GET /api/project` | `GET /api/project` then `debug.location` | `200`, bare JSON array (`projectBodyIsArray: true`, count `0` on fresh DB) | **`count: 0` (`[]`, `changedFromA: false`)** — pure DB read, boots nothing |
| (c) `GET /api/session?limit=10` | `GET /api/session?limit=10` then `debug.location` | `200`, `{ cursor, data }` (`sessionBodyTopKeys: ["cursor","data"]`) | **`count: 0` (`changedFromB: false`)** — `session.list` no Location middleware |
| (d) `POST /api/session` with explicit `location.directory` | `POST /api/session` body `{"id":"ses_neutral_a1","title":"Neutral session A1","location":{"directory":"<server-cwd>/neutral-subdir"}}` → `GET /api/session?directory=<enc subDir>&limit=10` (and diagnostic `location[directory]` variant) → `debug.location` | `POST` `200`, `topKeys: ["data"]`, `postHasDataObject: true`, `postIdMatches: true`; `GET /api/session?directory=...` `200` and returned `count: 1` (session exists in DB); `location[directory]` variant also `200` count `1` (global list ignoring `location[directory]`) | **`count: 0` (`LStillEmptyArray: true`, `LAfterDirSessionQueries: 0`)** — creating a session in `subDir` does NOT cache a Location in `LocationServiceMap`! (Note: `project` table later had a project row for `subDir` as well — `POST /api/session` persists a project row for its session `location.directory` through session creation without caching a `LocationServiceMap` entry. So gate must create any fixture sessions **before** baseline SHA.) |
| Later scratch setup (desktop-like `GET /api/location` — NOT a probe!) | `GET /api/location` bare, then `debug.location` | `200`, `topKeys: ["directory", "project"]`, `directoryMatchesCwd: true` | **`count: 1`**, entries = `["<server-cwd>"]` (`isCwd: true`, element keys `["directory"]`, `anyWorkspaceID: false`) |
| Second server restart on persisted DB | Stop cleanly, restart same DB & cwd (in-memory `LocationServiceMap` cold again) → `debug.location` | `200` | **`count: 0` (`[]`) again after server restart** (`restartColdLBeforeAnyLocationBoot: 0`) — cached `L` is process-memory only, wiped on server restart; after restart `GET /api/location` populated it back to `1` (`<cwd>`) |

**Key takeaway from cold measurements:** `debug.location` is **not** pre-populated by server listen, `/api/project`, `/api/session`, or even `POST /api/session`. It becomes non-empty ONLY when some caller actually runs `locationMiddleware` (`locations.get`) — most commonly `process.cwd()` (via bare `/api/location` or `location[directory]` omission) or an explicit directory. Desktop's own startup issues several such requests automatically (below), which is why `L` is non-empty at `Phase::Ready` *in practice* on real desktop sessions — but never guaranteed against a scheduling race on a fresh server.

**Desktop startup source trace BEFORE Registry `Phase::Ready` (`[verified by source]` for every call/line; combined timing at `Phase::Ready` is `[inferred]`):**

| Desktop path | Source trace with current `path:line` | URL / query / header sent to server | Boots `LocationServiceMap` entry? |
|--------------|----------------------------------------|--------------------------------------|----------------------------------|
| Tier-0 initial lists (`/api/project`, session index, active session IDs) | `boot.rs:243-245` `const TIER0_READS: [&str; 3] = ["/api/project", opencode_kit::client::SESSION_INDEX_PATH, "/api/session/active"];` (Read verbatim at `boot.rs:245`; comment `:243-244` `"pure SQLite/memory endpoints with zero LocationMiddleware fan-out"`); `SESSION_INDEX_PATH = "/api/session?parentID=null&archived=false&order=desc&limit=500"` (`crates/opencode-kit/src/client/worker.rs:38`, shell read) | `/api/project`, `/api/session?...`, `/api/session/active` — `session.list` has no Location middleware | **No** (matches empirical `L` count `0` after `/api/project` and `/api/session`) |
| **Default-location picker catalog sync (`sync_active_stamped`) — strongest always-on startup path** | Per-window server jobs tick in `apps/desktop/src/workspace/lifecycle/jobs.rs:736-750` calls `crate::connect::picker_reads::sync_active_stamped(self, stamp, tx)` at **`jobs.rs:749`** when `picker_epoch` changes (once per server connection checkout epoch — lines `736-745` stamp/epoch check) and `!deferring_picker` (`jobs.rs:739-748` — `deferring_picker` true only on `Route::Session` when `is_side_effects_armed` is false; false on `Route::Home` and once session effects armed). → `sync_active` (`features/connect/src/picker_reads/sync.rs:280-282`) → `ensure_active` (`sync.rs:307-355`) gated by `if !host.server_connected() { return false; }` (`sync.rs:308`) → `projection_dir` (`sync.rs:32-36`, shell read): `connect_target_dir(host)` `Some(None)` → `dir.unwrap_or_default()` = `""`, or `None` → `host.agent_directory_ref().unwrap_or("")` (can be non-empty composer/session directory OR `""`). Then `location_query(dir)` (`features/connect/src/picker_reads.rs:82`, shell read: `format!("/api/{ep}{}", location_query(dir))` with `ep` in `provider`/`config`/`model`/`agent`/`integration`) → `location_query` (`crates/opencode-kit/src/integration.rs:327-329`, Read): `dir.filter(|d| !d.is_empty()).map_or_else(String::new, \|d\| format!("?location%5Bdirectory%5D={}", encode_component(d)))` | When `dir == ""`: **`GET /api/{provider\|config\|model\|agent\|integration}` with NO `location[directory]` query**. When `dir` non-empty: `?location[directory]=<enc dir>`. Does `get` add `x-opencode-directory`? `picker_reads` uses standard `get` — `get_json` passes `&[]` or caps headers (`http.rs:425-429`), no `x-opencode-directory`. All 5 groups have `.middleware(locationMiddleware)` at `api.ts:179` (`ProviderGroup`), `:202` (`ConfigGroup`), `:176` (`ModelGroup`), `:172` (`AgentGroup`), `:180` (`IntegrationGroup`) | **YES.** When `dir == ""` → `requestRef` falls back to **`process.cwd()`** (`server/src/location.ts:75-82`) → caches/binds Location at server `cwd`. When `dir` is non-empty → caches/binds Location at that `dir` (also appears in `debug.location` as a non-empty `L`!). Either way `debug.location` gets a non-empty entry once these catalog GETs complete |
| Health `ask_home` `/api/location` on first healthy probe | `apps/desktop/src/workspace/servers/health.rs:737-795` native `probe` (Read): `discover_sidecar = key.is_sidecar() && !super::has_explicit_server() && !super::local_server_disabled()` (`:743`), `local_sidecar = discover_sidecar && super::runtime::is_local_sidecar(key)` (`:744`), `ask_home = HEALTH.with_borrow(\|h\| !h.homes.contains_key(key))` (`:745`). After healthy probe (`:778` `if !ask_home \|\| !healthy { return; }`): if `local_sidecar && outcome.server.is_local()` uses `crate::dirs::home()` locally (`:781-784` comment: "Use the local home directly instead of `GET /api/location`, which resolves and unarchives it"), **otherwise** calls `outcome.server.get_json_with("/api/location", ...)` (`:786-787`) via `block_on_fast` on health worker thread. On wasm (`health.rs:710-731`, Read): `ask_home` at `:717`, bare `server.get_json_with("/api/location", ...)` at `:725-726` on first healthy answer for ALL keys (no local-sidecar local-home bypass on wasm). Health probes run for every listed server endpoint (`health.rs:3` doc: when listed or endpoint changes, then 10s interval on official existing timer — we add no timer) | Bare **`GET /api/location`** (no `location[directory]` query, `get_json_with` passes `&[]` extra headers `http.rs:524` / `:427` — no `x-opencode-directory`) | **YES on non-managed-local-sidecar servers** (explicit `--server` loopback since `has_explicit_server()` true → `discover_sidecar` false; remote HTTP `ServerKey`; plugin HTTP servers; Web main server on wasm): boots/caches **`process.cwd()`** on target server. **NO on native managed local sidecar** via health (uses local `crate::dirs::home()` instead) |
| `start_location::ask_on_connect` (`DefaultDirectory` → bare `/api/location`) | `apps/desktop/src/session/events/incoming.rs:239` `crate::start_location::ask_on_connect(s)` inside `Incoming::Opened =>` (first stream open — `incoming.rs:232` comment "The first open: the link was never down"), and `incoming.rs:201` in reconnect branch (shell read of `incoming.rs:190-245`). `start_location.rs:191-196` `ask_on_connect` checks `should_ask_on_connect(s)` (`start_location.rs:171-187`, shell read): returns `true` if `*s.route != crate::Route::Home \|\| s.window.is_settings() \|\| s.settings_open() \|\| s.opening.is_some() \|\| crate::arg("--directory").is_some() \|\| crate::arg("--session").is_some() \|\| crate::storage::seed_deferred() \|\| crate::deep_links::has_pending(s) \|\| onboarding pending \|\| open tabs exist \|\| unread restore tabs exist \|\| !*s.gestures.home_open` — i.e. false only when resting on Home with `home_open` true and no tabs/args/pending items. `try_ask` sends `Request::DefaultDirectory(seq)` (`start_location.rs:203`) → worker handler `crates/opencode-kit/src/client/worker.rs:386` `server.get_json_with("/api/location", ...)` | Bare **`GET /api/location`** (no `location[directory]`) when `should_ask_on_connect` true | **YES** — boots/caches server `process.cwd()` when `should_ask_on_connect` holds |
| Other startup requests carrying directory scope | `client.rs:708` `/api/location?location%5Bdirectory%5D=<enc>` (`fetch_location` by directory), `/api/vcs/branch?location%5Bdirectory%5D=...` (`client.rs:701` — `VcsGroup.middleware(locationMiddleware)` at `api.ts:196`), folder picker `RemoteRequest::Locate` bare `/api/location` (`features/projects/src/jobs.rs:86-89` Read — called when remote picker opened, NOT cold sidebar idle) | Explicit `location[directory]=<dir>` or bare `/api/location` | Yes when invoked during startup (e.g. session/draft branch resolution, opening Add picker) |

**Conclusion for non-empty cached `L` at scope `Phase::Ready` (`DC-17`) by scope flavor (honestly labeled evidence classes):**

Sidecar cwd fact (`[verified by source]`): managed local sidecar process is spawned with `cmd.current_dir(home)` (`apps/desktop/src/workspace/servers/sidecar/process.rs:107`, shell `rg` — also `:271`).

| Scope flavor | Is non-empty cached `L` present in `GET /api/debug/location` at `Phase::Ready` in a real desktop session? | Confidence & evidence class | What `L` typically is & practical caveats |
|--------------|--------------------------------------------------------------------------------------------------------|-----------------------------|-------------------------------------------|
| **(i) Native managed local sidecar** (no explicit `--server`; `Source::Live`, `key.is_sidecar()`) | **Very likely non-empty in typical sessions, but NOT 100% guaranteed at the exact instant `Phase::Ready` is first observed** | **`[inferred — HIGH likelihood from verified code-path trace]`**, combined with **`[verified empirically on isolated v2.7.0]`** that `/api/location`, default-location catalog requests, etc. populate `debug.location`. **NOT directly observed on a running GUI desktop window in this research session.** | Sidecar `process.cwd()` is `<home>` (`process.rs:107`). Default catalog `sync_active_stamped` (`jobs.rs:749` → `picker_reads` `dir == ""` requests without `location[directory]`) fires once per window after `server_connected()` even on Home, booting `<home>` into `LocationServiceMap`; `ask_on_connect` `/api/location` also fires when route != Home / tabs open / `--directory` passed. Health alone does NOT boot it on native local sidecar (`health.rs:781-784`). If Registry hydration (`Phase::Ready` from `storage_ready()` `lib.rs:80,92`) beats both SSE `Opened` and first catalog GET completion, `L` can still be momentarily `[]`. Once `<home>` is cached, `L = <home>` cache hits never create row `project` rows. |
| **(ii) Explicit `--server http://127.0.0.1:<port>` loopback adopted as sidecar scope (`"local"`)** | **Non-empty with very high probability by first settled `Phase::Ready` frame in practice; brief cold `[]` still possible on the very first `Ready` transition before server answers land** | **`[inferred — HIGH likelihood from verified source trace]`** + **`[verified empirically on isolated v2.7.0]`** endpoint behavior. Not GUI-window-observed here. | Three independent paths hit it: health `ask_home` bare `/api/location` (because `has_explicit_server()` true → `local_sidecar` false → HTTP `/api/location` branch taken `health.rs:785-787`), default catalog `location[directory]`-less GETs, and `ask_on_connect` `/api/location` (note `should_ask_on_connect` true when `--directory` arg passed as in `07-04` harness `args`). All boot server `process.cwd()`, so `L` = server's `cwd` (`<sandbox>/work` in `07-04` runs). Official startup itself will boot `cwd` and create its `project` row if absent — gate must account for this (§4). |
| **(iii) Remote `ServerKey`** (non-local HTTP server or plugin HTTP server `server_key`) | **High probability on already-listed servers that have completed their first health probe; lower right after adding a brand-new slow remote server** | **`[inferred — MEDIUM-HIGH likelihood]`** (code trace + isolated server endpoint proof, not multi-server GUI run). | Health `probe` runs for every listed server in `HEALTH.conns` and on first healthy answer calls `ask_home` `/api/location` (`health.rs:745,778-787` native; `health.rs:717,725-726` wasm) → caches remote `process.cwd()` Location on remote server. When user later switches to that remote scope, `L` is usually already cached. On a freshly added remote server with high RTT, health `/api/location` and catalog GETs may still be in flight at `Phase::Ready` → cold `L` can be `[]` transiently. |
| After **stream reconnect** (server process restarted on same endpoint) | Server restart wipes in-memory `LocationServiceMap` (`L` = `[]` until desktop reconnect requests land). Desktop reconnect path itself immediately re-fetches `/api/location` via `ask_on_connect` (`incoming.rs:201` when `should_ask_on_connect`) AND invalidates/re-syncs catalogs (`incoming.rs:190-195` `RECONNECT_LISTS` `picker_reads::ensure_active(..., true, tx)` — shell read at `incoming.rs:190-195` showed `RECONNECT_LISTS` force `ensure_active` on reconnect!). On local sidecar health `ask_home` is skipped once `h.homes` already has key — catalog `ensure_active(force_retry=true)` on reconnect covers refilling `L` after server restart. | **`[inferred — MEDIUM-HIGH likelihood]`** from verified source trace + `[verified empirically on isolated v2.7.0]` that `L` resets to `[]` on server process restart | **`AVL-06` + `AVL-02` resilience essential:** reconnect probe may initially hit cold `L` (`[]`) → `LFailed` round-level `Inconclusive` preserving `last` (no mass collapse). Next reconnect or scope re-entry retries `L` — or use the one explicitly evaluated non-timer option below. See §1.8 for exact tradeoff and recommendation. |

### 1.8 Cold-Empty-`L` Deterministic Rule (`DC-17` + `DC-06` + `AVL-01`/`AVL-02`/`AVL-06` Compliance)

Prompt asked to evaluate whether un-probed `Unprobed` rows after a round-level `L` failure can be enqueued once `L` resolves via a bounded non-poll mechanism (e.g. `PROBE_WAKE_KEY` 1s × ≤3 attempts), against exact requirement text. Here is the precise requirement-text boundary and recommendation:

**What the requirement text explicitly allows vs forbids (`[verified by source]`):**

| Mechanism on `L` == `[]` or `FetchL` error at `Phase::Ready` | Allowed by requirement text? | Why |
|--------------------------------------------------------------|------------------------------|-----|
| Fallback to `location=None`, bare `GET /api/location`, `location[directory]=row_dir`, omitting `location` | **FORBIDDEN (`DC-06` Fixed, ROADMAP:80, `AVL-04`)** | Empirically proven to boot `cwd`/`row_dir`, insert/unarchive `project` rows and emit `project.updated` |
| Round-level `Inconclusive` preserving each row's prior state (`Unprobed` stays `forces_closed() == false`; prior `Available` stays open; prior `Unavailable` stays closed) and retrying `L` on **next reconnect, next scope re-entry** | **ALLOWED — explicitly locked by `DC-06` (`SUMMARY.md:187` "`L` 空/失败整轮 `Inconclusive`") and `SUMMARY.md:101` ("若请求失败或列表为空：本轮整体记为 run-level `Inconclusive`（保留各行 prior 状态），下一轮/reconnect 再试")** | Matches `DC-06` verbatim; never invents fallback `L` |
| Retrying `L` for a **newly added/restored row's single-row probe** right after user Add/Restore | **ALLOWED — explicitly mandated by `AVL-02` ("newly registered/restored rows are probed once after add") and ROADMAP criterion 1 ("newly added/restored row")** | Add/restore is an explicit permitted probe trigger, not incremental session event or idle poll; scope the re-fetch to that row's pending single-row target (do not re-probe whole table) |
| **Delayed timer-driven `L` retry** (`PROBE_WAKE_KEY` armed at `now + 1.0` or `now + 0.5` for up to 3 `L` re-fetch attempts while `in_flight` is empty) | **NOT RECOMMENDED — risks violating `AVL-06` literal text and `DC-06` minimalism** | `AVL-06` (`REQUIREMENTS.md:61`, `[verified by source]`) explicitly lists **"failed base-location resolution"** among outcomes that **"add no hot retry timer (optional bounded immediate retry within a round only)"**. A `wake_at_key(now + 1.0)` chain IS a timer-scheduled retry for failed base-location resolution — a strict checker can cite `AVL-06` against it. It is also unnecessary if reconnect/scope-re-entry/add rounds already retry `L` |
| **Optional bounded immediate retry within a round only** — e.g. at most **1** immediate `FetchL` re-issue (re-dispatched immediately to worker on receiving empty/failed `L`, **no `wake_at_key` delay and zero timer**) with an explicit counter cap (`l_immediate_retries: u8` or two-step `FetchingL`/`FetchingLRetry` enum variant — prefer explicit `ScopeCycle` variant so no bool/counter encoding!) | **Allowed by `AVL-06` parenthetical "(optional bounded immediate retry within a round only)" and `DC-07` ("仅可选批次内有界立即重试，默认不重试")** | No timer at all (`in_flight` empty → `PROBE_WAKE_KEY` cancelled/not armed). Default can be **0 retries** (simplest, `DC-07` default "默认不重试直接保留 `last` 等下轮 reconnect"); 1 immediate retry is still literal-compliant if planner wants a cheap race catch (costs one extra `RcMap.keys` read on server, ~sub-ms; empirically `debug.location` GETs returned in <1–2 ms warm) |
| Re-probing `Unprobed` rows on `session_event` / `session_stamp` dirty / fold / Narrow resize / view mount | **FORBIDDEN (`AVL-02`, `AVL-08`, `M-03`, `ROADMAP:80`)** | Explicitly excluded incremental triggers |
| Polling `health::version()` or `debug.location` every frame/10s until `L` non-empty | **FORBIDDEN (equivalent to idle background probe polling loop)** | Indirect idle polling (`AVL-02` "no idle background probe polling timer exists" spirit + letter) |

**Recommended clean deterministic rule (`DC-17` + `DC-06` strict, zero timers on `L` failure):**
1. **State owner:** runtime `ScopeAvailability` in `ScopeState.availability: RefCell<ScopeAvailability>` with explicit `cycle: ScopeCycle` enum:
   - `Idle` — no `L` fetch issued yet for current scope visit/generation.
   - `FetchingL { generation: u64, batch_epoch: u64, target: RoundTarget }` — `FetchL` item dispatched to adapter worker pool once (`RoundTarget` = explicit enum `AllVisible | SingleRows`, **no `bool` mode flag**). `pending_single: Vec<(String, String)>` inside `ScopeAvailability` holds any row Add/Restore keys queued while `FetchingL` is in flight.
   - `ReadyL { generation: u64, batch_epoch: u64, l: String }` — `L` resolved non-empty for this round (`L` fixed string, never `.trim()`ed; cached only for the current round/batch and re-read via `/api/debug/location` on the next round — do not reuse a stale `L` from a prior `batch_epoch` without fresh `debug.location` read, because server restart wipes cache and reuses same `Server` handle).
   - `LFailed { generation: u64, batch_epoch: u64 }` — run-level `Inconclusive` terminal state for this round's `L` resolution.
   - `Fixture` — set only by `seed_availability_for_fixture` (per `UI-SPEC.md:409`) so `poll` never auto-probes or overwrites Story fixture rows.
2. **On `cycle` matching `ScopeCycle::Idle(target)` and scope strict `Phase::Ready` (`matches!(ss.phase, Phase::Ready(_))`) and `registry_enabled() && host.is_live()`:** mint fresh `batch_epoch` via `let batch_epoch = sa.mint_batch_epoch();` (per-scope monotonic `next_batch_epoch: u64` field on `ScopeAvailability` shown in §2.4 code — interior `RefCell` only, **never calls `host.registry_mut()` and bumps slot version 0 times**), transition `cycle = ScopeCycle::FetchingL { generation, batch_epoch, target, deadline: now + 12.0 }`, dispatch ONE `ProbeItem::FetchL` through `host.run_probe_work` to adapter background worker/lane (HTTP `GET /api/debug/location` with timeout `Duration::from_secs(10)` runs **off UI thread** on native, non-blocking `fetch` on wasm). Return `false` for `WORKSPACE_REGISTRY` slot bump (no pixel value changed — `unavailable` unchanged). Do NOT arm `PROBE_WAKE_KEY` for `FetchL` (HTTP has its own 10s socket timeout; `FetchL` completion wakes window via `host.waker()`; even if window covered and waker wakes it, `LResolved` arrives via `drain_probe_completions`). *(Optional extra guard: if planner wants a defensive backstop for a lost `FetchL` completion despite waker, arm a single `ScopeCycle` logical deadline via `PROBE_WAKE_KEY` at `now + 12.0` that transitions to `LFailed` once and never re-arms while `L` stays unresolved — single one-shot fallback deadline, NOT a retry timer! Recommend this one-shot `12.0s` `L` backstop if any `FetchL` is in flight so scope never hangs in `FetchingL`; on expiry it settles `LFailed` and cancels `PROBE_WAKE_KEY` permanently for that round.)*
3. **On `ProbeCompletion::LResolved { batch_epoch, directories }` matching current `FetchingL.batch_epoch`:**
   - Sort + dedup `directories` (in pure helper on `Vec<String>`) and pick first non-empty string `l` (already canonical from `location-services.ts:182`; sort ascending lexicographically for deterministic choice across runs).
   - **If non-empty `l` found:** set `cycle = ReadyL { generation, batch_epoch, l }`, build target `rows: Vec<(String, String)>` (`(dir_key, exact entry.directory)`): for `target == AllVisible` all `doc.visible()` non-empty `dir_key` pairs (deduped in order), plus merge `pending_single` if non-empty; for `target == SingleRows` just `pending_single` rows. Feed `machine` `AvailabilityEvent::BeginRound { scope, generation, batch_epoch, rows, now }` (pure machine immediately emits ≤4 `StartProbe` effects and queues rest — cap 4 enforced inside pure machine!). Drain `pending_single`. Execute returned effects: push `StartProbe` jobs as `ProbeItem::Row { server, l, tag, key, directory }` via `host.run_probe_work` and run `WakeAt`/`CancelWake` on `tx` (only after `RefCell` borrow dropped!). If scope's `Phase` left `Ready` meanwhile, feed `AvailabilityEvent::Invalidate` and cancel queued work instead of starting.
   - **If `directories` empty (cold `[]`) or `LResolved` fetch failed (`L` empty Vec):** transition `cycle = LFailed { generation, batch_epoch }`, do **NOT** call `machine` `BeginRound` (or feed `Invalidate` to machine if any prior in-flight existed — `request_reconnect_round` already invalidated prior machine in-flight before `FetchingL`), keep `machine.rows` prior `RowAvailability` untouched (first-load rows remain `Unprobed` with `forces_closed() == false`, so `open = expanded && !unavailable` keeps them open — `AVL-06` "first-probe unknown stays not-unavailable", zero collapse flash, zero `Folder unavailable` false labels!). Ensure `in_flight` empty and emit `tx.cancel_wake(PROBE_WAKE_KEY)` once (if any wake was armed) — **zero timer, zero repeated per-frame fetch** (`cycle` is `ScopeCycle::LFailed`, `Idle(_)` pattern false so subsequent `after_stream` frames do nothing). Always clear `sa.pending_single` when transitioning into `LFailed` so no hidden queue persists across frames (the next Add/Restore, reconnect, or scope re-entry re-enqueues cleanly — memory stays bounded).
4. **What happens next for rows still `Unprobed` after `LFailed` (no timer, no incremental-event probing):**
   - They get probed on the **next allowed round trigger**: (a) **reconnect** (`session_reconnected` resets `cycle` to `Idle`/`FetchingL` and invalidates old tags — `AVL-02` explicitly re-probes all `visible` rows on reconnect, which includes still-`Unprobed` rows), (b) **scope re-entry** (leaving scope clears non-active scope availability per `M-07` → returning creates fresh `Idle` cycle → full `visible` probe per `DC-17` A), and (c) an **explicit new Add/Restore of a row** (`AVL-02` add trigger) — for single-row add while `LFailed`, re-fetch `L` for `target: SingleRows` so the added/restored row still gets probed once without waiting for reconnect.
   - Between `LFailed` and the next allowed trigger, rows remain prior-known (`Unprobed` → `open` follows `expanded`) — never mislabeled `Unavailable`, never written to Registry, zero timers running. This is **100% literal `DC-06` + `AVL-02` + `AVL-06` compliant**. Also state honestly in plan: on the rare reconnect-after-server-restart cold `L` race, rows can wait until next reconnect/scope re-entry (or `L` usually non-empty already because desktop's own reconnect catalog `ensure_active` and `ask_on_connect` `/api/location` run on `Incoming::Reconnected` — `incoming.rs:190-201` fires on the same reconnect BEFORE `incoming.rs:215` `registry::on_reconnected(s)`! **Key ordering detail:** in `incoming.rs` `Incoming::Reconnected` branch, `picker_reads::ensure_active` (`:195`) and `start_location::ask_on_connect` (`:201`) are dispatched **before** `crate::registry::on_reconnected(s)` at `:215` — by the time `session_reconnected` runs and `after_stream` sends `FetchL` one frame later, those reconnect requests have a head start toward populating `L`, further shrinking the cold-`[]` window on reconnect! Cite `incoming.rs:190-215` `[verified by source]` shell read).

### 1.9 Exact URL Building & Encoding (`m-3` + RFC 3986)

- **Row URL format (built in adapter `probe.rs`, never feature):**
  `format!("/api/fs/list?location%5Bdirectory%5D={}&path={}", opencode_search::query::percent_encode(l), opencode_search::query::percent_encode(exact_entry_directory))`
  or with `crate::switcher::encode` (`workspace/search/switcher.rs:13` re-export, `location_missing/mod.rs:377` precedent — both byte-identical because `features/switcher/src/lib.rs:554-556` body is verbatim `opencode_search::query::percent_encode(s)`).
- **`percent_encode` implementation (`crates/opencode-search/src/query.rs:11-26`, Read verbatim lines 14–17):**
  `match b { b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => { out.push(b as char); } _ => { out.push('%'); out.push(HEX[(b >> 4) as usize] as char); ... } }` with `const HEX: &[u8; 16] = b"0123456789ABCDEF";` (`query.rs:7`, uppercase hex). Only RFC 3986 unreserved bytes pass raw; space → `%20` (not `+`), `&` → `%26`, `=` → `%3D`, `#` → `%23`, `+` → `%2B`, `%` → `%25`, `/` inside path value → `%2F` (query parser decodes `location[directory]`/`path` values after URLSearchParams parsing — server `requestRef` `query.get("location[directory]")` decodes percent-encoding back to exact path string, and `/api/fs/list` `path` query schema `Schema.String` receives decoded value — empirically proven: all special-char paths including `&`, `/` path separators, non-ASCII and trailing spaces matched exact directories on disk!).
- **JS `encodeURIComponent` difference (`[verified empirically on isolated v2.7.0]` via Node string output — pure JS builtin behavior, also visible in `client.rs:112` `encode_component` byte list):**
  - Literal: `probe space & 目录-a!()'()*`
  - JS `encodeURIComponent`: `probe%20space%20%26%20%E7%9B%AE%E5%BD%95-a!()'()*` (`!`, `'`, `(`, `)`, `*` left unencoded)
  - RFC 3986 `percent_encode` equivalent: `probe%20space%20%26%20%E7%9B%AE%E5%BD%95-a%21%28%29%27%28%29%2A` (all non-unreserved bytes percent-encoded uppercase).
  - For query parameter values `&` and `=` ARE encoded by `encodeURIComponent`, so `&` injection into extra query params is already prevented by `encodeURIComponent`; RFC 3986 `percent_encode` additionally encodes `!'()*` and is stricter/canonical. Use `percent_encode` (never `encode_component` which is `pub(crate)` and non-RFC-3986 on `!'()*`).
- **Never `.trim()` `entry.directory` or `L` (`m-3`):** empirical proof in §1.5 (`trail-space-dir ` exact `200 Available` vs `.trim()`ed `404 FileNotFoundError`). `features/workspace-registry/src/path.rs` `directory_key` normalizes for `dir_key` map keys, so pass **two separate strings** in probe jobs: `key` = `dir_key` (for `ProbeTag`/`in_flight` matching and feature lookup) and `directory` = **exact `entry.directory` from `doc.visible()`** (for URL `path` parameter — never send `dir_key` as `path` on Windows/case-normalized platforms! On Win32 `directory_key` normalizes case/slashes differently from on-disk `entry.directory` — always probe using `entry.directory` verbatim, `path.rs` `normalize_directory` only for `dir_key` comparison). Also never derive `path` from `session.directory` or `project.worktree` — only `entry.directory`.
- **Never `.trim()` or client-recompute `L`:** take `l` string verbatim from `/api/debug/location` `directory` field. Sort/dedup with plain `Vec<String>` `sort()`/`dedup()` (lexicographic byte order — deterministic, does not alter string contents).

## Narrow Item 2 — K=4 Resident Workers, Zero-Idle-Poll Wake, Blocking Bridge, Native/wasm32 Split & Module Ownership

### 2.1 Feature vs Adapter Crate Availability & Exact Dependencies (`[verified by source]`)

Feature `packages/desktop/features/workspace-registry/Cargo.toml` (Read in full, 20 lines — lines 9–17 verbatim):
- Dependencies: `opencode-i18n` (`:10`), `opencode-kernel` (`:11`), **`opencode-kit` (`:12` — YES, feature depends on `opencode-kit`!)**, `opencode-ui` (`:13`), `rune.workspace` (`:14`), `rune-kit.workspace` (`:15`), `rune-theme-opencode.workspace` (`:16`), `serde_json.workspace` (`:17`).
- `rune_core` / `rune-core` is **NOT** a direct dependency of feature (use `rune::Waker` / `rune::Tx` / `rune::WakeKey` via `rune` — feature `focus.rs:19` `WakeKey` and `host.rs:10` `use rune::Tx;` already do this). **`futures` / `futures-channel` / `async-channel` / `pollster` are NOT dependencies** of feature or `apps/desktop` (verified `features/workspace-registry/Cargo.toml` and `apps/desktop/Cargo.toml` read in full). Use **`std`** (`std::sync::{Arc, Mutex, Weak, Condvar, PoisonError}`, `std::sync::atomic::{AtomicBool, AtomicU64, Ordering}`, `std::collections::{BTreeMap, BTreeSet, VecDeque}`, `std::future::poll_fn`, `std::panic::{catch_unwind, AssertUnwindSafe}`, `std::task::{Context, Poll, Waker}`).
- `host.rs` imports verified (`host.rs:7-14`): `use opencode_kernel::{AppEnv, AppFeedback, AppOverlays};`, `use opencode_kit::servers::{ServerKey, ServerScope};`, `use rune::Tx;`, `use serde_json::Value;`. `WorkspaceRegistryHost` extends `AppEnv` (`host.rs:84` `pub trait WorkspaceRegistryHost: AppEnv + AppFeedback + AppOverlays + 'static`), so `host.waker()` (`opencode-kernel/src/host.rs:53-55` default `None`; `App` override `apps/desktop/src/kernel.rs:188`), `host.clock()` (`kernel.rs:178` `*self.clock`), `host.is_live()` (`kernel.rs:185` `self.live()`; `App::live` `app.rs:592` `matches!(*self.source, Source::Live { .. })` — `[verified by source]` Read at `app.rs:592` and shell read `app.rs:592`) are **already on `&dyn WorkspaceRegistryHost` / `&dyn AppEnv` without adding any method**! (`clock` and `is_live` Read via `host.rs` `opencode-kernel/src/host.rs` lines 7–55 and `kernel.rs` Read lines 177–196; `App::live` line 592 seen via `rg`.)

Adapter `apps/desktop/Cargo.toml` exact dependency lines (Read in full):
- `[dependencies]`: `opencode-kit` (`:94`), `opencode-servers` (`:92`), `opencode-search` (`:96`), `opencode-feature-switcher` (`:80`), `serde_json.workspace` (`:117`), `serde = { version = "1", features = ["derive"] }` (`:118`), `rune = { workspace = true, features = ["split"] }` (`:111`), `rustc-hash.workspace` (`:116`), `opencode-feature-workspace-registry` (`:87`), `opencode-kernel` (`:89`).
- `#[cfg(target_arch = "wasm32")]` deps: `ureq-web = { path = "../../crates/ureq-web" }` (**line `:167`** — exact match to prompt's expectation; package name `ureq-web`, default Rust lib crate name `ureq_web` used at `session/pages/worker.rs:105,116,392`), `wasm-bindgen-futures = "0.4"` (**`:170`**), `js-sys` (`:166`), `wasm-bindgen` (`:169`), `web-sys` (`:171`).
- `rune-core` is **NOT** a direct dependency of `apps/desktop` (do not write `use rune_core::...` in `probe.rs` — use `rune::Waker`, `rune::time::...` via `rune`, or `opencode_kit::async_task` / `std`).
- `opencode-kit` wasm `ureq` alias: `crates/opencode-kit/src/lib.rs:5-6` (Read via shell `sed` lines 1–10) has `#[cfg(target_arch = "wasm32")]` then `extern crate ureq_web as ureq;` — so `Server` on wasm32 is built directly on local crate `ureq-web` (`ureq_web`). This is why `ureq_web::with_abort_tag_async` wraps `Server` fetches (verified chain in §2.7 below).

### 2.2 Clippy `-D warnings`, Guardrail & Privacy Traps Specific to Probe Code

| Trap | Exact rule / evidence | Concrete avoidance in Phase 8 code |
|------|------------------------|-------------------------------------|
| `.unwrap()` / `.expect()` banned under `-D warnings` | `packages/desktop/Cargo.toml` `unwrap_used = "warn"`, `expect_used = "warn"`, and clippy invoked with `-D warnings` (`PITFALLS.md:751` command `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`) | Zero `.unwrap()`/`.expect()` — use `let Some(x) = ... else { return ...; };`, `match`, `.unwrap_or_default()`/`.map_or(...)`, and `m.lock().unwrap_or_else(PoisonError::into_inner)` for `std::sync::Mutex` (precedent `session/pages/worker/pool.rs:123` `[verified by source]`) |
| Poisoned `Condvar` panic cascade | `Mutex` poisoning makes `.lock()` return `Err` forever after one worker panic | Always recover with `.unwrap_or_else(PoisonError::into_inner)` on both `lock()` and `cv.wait(guard)` (`pool.rs:335,380` uses `.unwrap_or_else(PoisonError::into_inner)` — Read at `pool.rs:335,380`). Also catch panics per job via `catch_unwind(AssertUnwindSafe(...))` (`pool.rs:389-391` verbatim `let run = catch_unwind(AssertUnwindSafe(|| { ... }));` — Read) so one job panic never kills a resident thread (keeps exactly 4 threads alive) |
| `await_holding_lock` / `await_holding_refcell_ref` `deny` | `packages/desktop/Cargo.toml` `[workspace.lints.clippy]` (`await_holding_lock = "deny"`, `await_holding_refcell_ref = "deny"`) | On wasm32 lane loop, acquire `Mutex` and pop job inside an inner block `{ ... }` (or `match` value bound to `let next = { let mut g = ...; ... };`) so `MutexGuard` drops **before** `.await` on `get_json_within_with`. In feature driver drop all `RefCell` `borrow`/`borrow_mut` guards in a scoped block before calling `host.registry_mut()`, `host.run_probe_work(...)`, or `tx.wake_at_key` — mirror `scroll.rs:304-335` block-then-execute pattern (Read at `scroll.rs:304-335`) |
| `unused_must_use` `deny` | `packages/desktop/Cargo.toml` `unused_must_use = "deny"` | `tx.wake_at_key` returns `()` (used at `scroll.rs:365` as bare statement — verified Read), `tx.cancel_wake(...)` bare statement (`scroll.rs:362`), `Vec::push`/`VecDeque::push_back`/`BTreeMap::insert` bare statements (existing `lib.rs:64` `state.scopes.insert(...)` bare compiles today). `let _ = ...` on intentionally ignored `Result` from `.spawn(...)`? No — **handle `.spawn` `Result`** explicitly with `match` / `if let Err(...) = ...` (thread spawn failure must not silently leave machine `Probing` — see spawn-failure handling in §2.5). `condvar.notify_all()` returns `()` |
| `disallowed_methods` `std::env::var` / `SystemTime::now` | `clippy.toml` lines 2–3 | Never `Server::new(...)` in `probe.rs` (`client.rs:322` env read); never read env for password; never call `SystemTime::now`/`Instant` — pure machine `now` from `after_stream`'s `now` parameter (`lib.rs:329` `after_stream(host, now, tx)` receives `now` from scheduler closure `\|s, now, tx\|` at `registry.rs:569`, logical seconds matching `scroll.rs:330` `now >= *due - 1e-6` and `tx.wake_at_key(..., due)` at `scroll.rs:365`). `Duration::from_secs(10)` (`std::time::Duration`) allowed on both targets |
| `std::time::Instant` in shared cross-target code | `scripts/web-clock.ts:55` scans any item not compiled out for wasm32 | Do not use `Instant` anywhere in `availability.rs` or shared `probe.rs` functions; `Instant` isn't needed at all (HTTP timeout uses `Duration`) |
| `private_interfaces` on `pub trait WorkspaceRegistryHost` | `UI-SPEC.md:541` notes signature must not contain `pub(crate)` types | `ProbeBatch`, `ProbeItem`, `ProbeCompletion` (used in `pub trait` methods) MUST be `pub` types (and re-exported via `pub use availability::{...}` at crate root in `lib.rs`), and `ProbeTag`/`ProbeAnswer`/`ProbeFailKind` are `pub` too. Pure machine internals (`Flight`, `ScopeCycle`, `ScopeAvailability`, `RoundTarget`) stay `pub(crate)` and never appear in any `pub`/`pub trait` signature |
| `dead_code` under `-D warnings` (no `#[allow(dead_code)]` per `ROADMAP`/`PITFALLS`) | `PITFALLS.md:744`: `pub` items exported from crate root are exempt from `dead_code`; `pub(crate)` unused fns/fields/variants fail | Export pure machine types/fns via `pub use availability::{...}` in `lib.rs` (Story consumes them). Ensure every `pub(crate)` type's fields and variants are actually constructed AND read in feature code: e.g. `ProbeFailKind` variants all constructed in `classify_probe_answer` (all 7 variants constructed: `Timeout`, `Transport`, `Auth`, `Forbidden`, `ServerError`, `BadBody`, `Other` — check our code in §1.4: `Timeout`, `BadBody`, `Auth`, `Forbidden`, `ServerError`, `Transport`, `Other` = **all 7 constructed** → zero unconstructed-variant `dead_code`!). `ProbeAnswer::Available/Missing/Inconclusive` all constructed. `ScopeCycle` variants all constructed and matched in `poll` |
| `folder-shape` prefix families & module paths | `ROADMAP.md:157`, `PITFALLS.md:727-730` (and manual check formula `PITFALLS.md:1446-1461`) | Feature `src/availability.rs` stem `availability` has no `_` → skipped by family grouping entirely. Adapter `apps/desktop/src/workspace/registry/probe.rs`: declared `mod probe;` inside `registry.rs` (Rust 2018 file+dir module layout: `workspace/mod.rs:3` is `pub mod registry;` — verified via `rg` `3:pub mod registry;` — so `registry.rs` is module root and submodule `probe` resolves to `workspace/registry/probe.rs` without touching `workspace/mod.rs` and without `workspace/registry/mod.rs`). `apps/desktop/src/workspace/` currently has **only `registry.rs`** matching `registry*` (`ls` verified — zero `registry_*` siblings). Creating folder `registry/` containing only `probe.rs` creates zero `_`-containing stems → zero family findings. Do NOT name files `probe_worker.rs`/`probe_queue.rs` |
| Line caps | `ROADMAP.md:156-158`, `PITFALLS.md:720` | Raw physical lines including comments/blanks ≤760 target / ≤800 hard (`UI-SPEC.md` also checks `v11.rs <= 520`, main Story `<= 720` — `UI-SPEC.md:471,479` reports current main Story 693 lines and `v11.rs` 421 untracked lines with 99 lines headroom, so `v11.rs` trace additions must stay within ~99 net lines per `UI-SPEC.md` compact script plan — point this out to planner!) |
| `Debug` path leaks in logs/Story | `AVL-04` fieldless runtime errors, `SUMMARY.md:105` | Never `println!`/`eprintln!`/`dbg!` `WireError`, `ProbeWork`/`ProbeItem` (contains `directory`/`l`), or `AvailabilityState` in real runtime. Derive `Debug` only where required by `AvailabilityState`/`RowAvailability`/`ProbeTag` contracts (`UI-SPEC.md:542,550`) and never format `AvailabilityState` with `{:?}` in production logs. `ProbeItem`/`ProbeBatch`/`ProbeCompletion` do **not** need `Debug` — omit `Debug` on DTOs carrying `directory`/`l`/`key` (`ProbeAnswer`/`ProbeFailKind`/`ProbeTag` keep their required derives). `server.error` `eprintln!` on worker thread spawn failure (`pool.rs:121` precedent prints only error message, no paths) — safe because spawn error has no directory URL |

### 2.3 Clean Feature / Adapter Ownership & Object-Safe Bridge (`App` Fields = 0, `StateSlots` Discipline Kept)

**Decision summary:**
1. **`availability.rs` (feature crate, new single-word file):**
   - Holds **pure** types (`KnownAvailability`, `RowAvailability`, `ProbeAnswer`, `ProbeFailKind`, `ProbeTag`, `AvailabilityState` with private fields + `pub` read-only query methods for Story, `AvailabilityEvent`, 3-variant `AvailabilityEffect`, `availability_step`), pure `classify_probe_answer` (uses `opencode_kit::wire_error` types already available to feature), pure fixture seed helper `seed_availability_for_fixture` (operating on `&State`/`ScopeAvailability` — see signature below), runtime `ScopeAvailability` wrapper (`cycle` + `machine` + `pending_single`) with pure helpers (`request_reconnect_round`, `request_added_row`, `invalidate_scope_availability`), and runtime driver `pub(crate) fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool` (called from `lib.rs` `after_stream` — mirrors `scroll.rs:282` `pub(crate) fn drain(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool` precedent).
   - `availability.rs` contains **zero `Server` type, zero HTTP, zero threads, zero `std::fs`, zero `WireError` retained across calls** (`classify_probe_answer` consumes `WireError` and returns `ProbeAnswer` in one pure call — Story never needs to call `classify_probe_answer` with paths).
2. **`host.rs` (feature crate, currently 145 lines → projected ~158–168 lines, target ≤185/≤195):** add **only 3 object-safe methods** (2 for probe dispatch/drain, 1 locked by `UI-SPEC.md` for health):
   ```rust
   // After registry_enabled at host.rs:93 (per UI-SPEC.md:422):
   fn server_unavailable_for_draft(&self, server: &ServerKey) -> bool;

   // Object-safe probe execution bridge (concrete pub owned DTOs from crate root; Server NEVER crosses here):
   fn run_probe_work(&self, batch: ProbeBatch) { let _ = batch; }
   fn drain_probe_completions(&self) -> Vec<ProbeCompletion> { Vec::new() }
   ```
   (With short doc comments on each method, `host.rs` grows by ~18–22 lines → ~165 lines, comfortably under `UI-SPEC.md` target 185 and hard 195. Default bodies on `run_probe_work`/`drain_probe_completions` are harmless and keep trait non-breaking for hypothetical test-free consumers; `App` explicitly overrides both so production uses real adapter pool. `ProbeBatch` and `ProbeCompletion` imported in `host.rs` via `use crate::availability::{ProbeBatch, ProbeCompletion};` — private sibling module `availability` is accessible within crate `host.rs`, and items are `pub` + re-exported at crate root so effective visibility is public → zero `private_interfaces`.)
3. **`probe_client` location decision:** make `probe_client` a **private free function `fn probe_client(app: &App, server_key: &ServerKey) -> Option<opencode_kit::client::Server>` inside `apps/desktop/src/workspace/registry/probe.rs`** — **do NOT** put `fn probe_client(&self, server: &ServerKey) -> Option<Server>` on `WorkspaceRegistryHost` as `STACK.md:269` tentatively proposed.
   - Why better: (a) `opencode_kit::client::Server` never leaks into feature `host.rs` trait signature (keeps feature trait pure DTO-only and Story boundary obvious); (b) `probe_client` needs concrete `App` internals (`app.is_live()`, `app.live_server_cloned()`, `crate::servers::registry::list(app)`, `server_for(&entry.conn)`) — a private free fn in adapter `probe.rs` has direct `&App` access with zero object-safety wrapper overhead; (c) `host.rs` stays tiny; (d) `UI-SPEC.md:75` explicitly delegated concrete probe client/dispatch signatures to `08-RESEARCH.md` — our `run_probe_work`/`drain_probe_completions` pair is the object-safe dispatch interface while `probe_client` stays private adapter detail. `probe_client` is called for every `FetchL` and `Row` job so it has production callers → zero `dead_code`.
4. **`ScopeState` & `State` additions (`state.rs`, currently 467 lines → ~500 lines):**
   - In `ScopeState` (`state.rs:43-51` — currently `pub(crate)` fields `phase`, `generation`, `scroll: RefCell<ScrollState>`, `sessions: RefCell<SessionStore>`, `spelling_checked`, `spelling_stamp`, `focus_restore`; **no `derive(PartialEq)` on `ScopeState`** — verified `state.rs:43` `[verified by source]`): add **`pub(crate) availability: RefCell<ScopeAvailability>`** (`use std::cell::RefCell` already imported at `state.rs:1`), initialized in single constructor `ScopeState::new` (`state.rs:54-65`) as `availability: RefCell::new(ScopeAvailability::default())` (`ScopeAvailability::default()` sets `cycle: ScopeCycle::Idle(RoundTarget::AllVisible)` and `AvailabilityState::default()` — exact `Default` impl in §2.4 code).
     - Interior `RefCell` follows exact existing `scroll`/`sessions` pattern (`state.rs:46-47`): non-pixel bookkeeping updates use `host.registry()` (`&State`, zero `get_mut` slot bump); pixel-visible `forces_closed` flips are committed with **at most one `host.registry_mut()` per batch** only when `unavailable` values of visible rows actually changed (`M-06` vs `WR-04` — `SUMMARY.md:70`).
     - Never stored in `WorkspaceRegistry` doc, never in `to_json` (`model.rs` completely untouched), never affects `WorkspaceRegistry::PartialEq` (`model.rs` doc equality untouched), never touches `StateSlots` for machine data (availability lives inside existing `WORKSPACE_REGISTRY` slot's `State`, and interior `RefCell` mutations don't bump slot version).
   - Add `pub` methods on `State` (`state.rs`):
     - `pub fn is_unavailable(&self, scope: &ServerScope, key: &str) -> bool` — reads `self.scopes.get(scope).and_then(|ss| ...)` → `ss.availability.borrow().machine.row_forces_closed(key)` (or default `false` when scope missing; `machine.row_forces_closed` is `pub` and handles missing key as `false`).
     - `pub fn row_open(&self, scope: &ServerScope, key: &str) -> bool` — `self.get(scope).is_some_and(|doc| doc.expanded(key)) && !self.is_unavailable(scope, key)` (borrow-safe: `get` borrows `phase` immutably and returns `bool` via `is_some_and` closure that ends before `is_unavailable` borrows `availability` `RefCell` — disjoint fields anyway, no nested `RefCell` conflict).
     - `pub(crate) fn open_keys_for(&self, scope: &ServerScope) -> HashSet<String>` (helper for `sessions.rs`/`lib.rs` if useful — keep `pub(crate)` and call from both so no `dead_code`) returning visible `row_open` keys (`HashSet<String>` to match `HashSet` params in `session_cache.rs:218,226` and `project.rs:30`).
5. **Adapter `registry.rs` & `probe.rs` wiring (`registry.rs` currently 573 lines → projected ~590–600 lines, ≤760 target):**
   - `registry.rs` additions (all tiny delegations; heavy code in `probe.rs`):
     - `mod probe;` (1 line near top after `use crate::App;` or after imports — `mod probe;` resolves to `apps/desktop/src/workspace/registry/probe.rs` — directory `apps/desktop/src/workspace/registry/` does NOT exist today (`ls` failed earlier), creating it with `probe.rs` is clean; do not create `registry/mod.rs`).
     - `builder.register_slot(&probe::PROBE_POOL);` inside `RegistryFeature::register` right after `builder.register_slot(&WORKSPACE_REGISTRY);` (`registry.rs:525`) — `Slot::new()` static declared in `probe.rs` (`static PROBE_POOL: Slot<ProbePoolSlot> = Slot::new();` — `Slot` imported in `probe.rs` from `opencode_kernel::Slot` or `pub(super)`). Registering a new `Slot` adds **zero `App` fields** (`slots.rs:1-9` per-window slots; `PITFALLS.md:743` explicitly allows `Slot::new()` via `builder.register_slot` to avoid adding `App` fields; `WORKSPACE_REGISTRY` precedent at `registry.rs:26,525`). Store pool handle as interior `RefCell<Option<PoolInnerHandle>>` inside `ProbePoolSlot` so `&self` / `&App` methods never call `registry_mut` on `PROBE_POOL` (and never touch `WORKSPACE_REGISTRY` version).
     - `impl WorkspaceRegistryHost for App` (`registry.rs:271` — sole implementor in repo, verified `rg` `impl WorkspaceRegistryHost for` = only `apps/desktop/src/workspace/registry.rs:271`): implement `server_unavailable_for_draft` (`UI-SPEC.md:425-428` exact body), `run_probe_work(&self, batch)` → `probe::run_work(self, batch)`, `drain_probe_completions(&self)` → `probe::drain_done(self)`.
     - In `RegistryFeature::register`: chain `.add_close("workspace_registry.close", probe::close_window)` after `builder.add_setup("workspace_registry.prepare", ...)` (`registry.rs:557-559`) — `KernelBuilder::add_close(&mut self, name: &'static str, f: CloseFn<S>) -> &mut Self` verified at `crates/opencode-kernel/src/lib.rs:205` and `CloseFn<S> = fn(&mut S)` (`scheduler/types.rs:48`, plain `fn` pointer — `probe::close_window` signature `pub(super) fn close_window(s: &mut App)` with `pub(super)` visibility or `fn` — must be visible to `registry.rs`: `pub(super) fn close_window` is visible in parent `registry` module!). `probe::close_window` sets pool `Closed` and notifies Condvar/wakes lanes without `Tx` (close cleanup never writes Registry storage — `AVL-14`/`SUMMARY.md:162` close discipline).
     - `registry::stamp` (`registry.rs:100-105`): append `crate::servers::health::version()` to the 4-tuple at `registry.rs:100-105` (matching `UI-SPEC.md:431`) so `DC-16` cached server health flips repaint quick-new disabled/reason — `stamp` already calls feature `has_expanded_rows(s)`/`has_visible_time_rows(s)` (`registry.rs:82-83`) which become `row_open`-aware via `state.rs` so sidebar stamp also tracks availability-driven open changes through `WORKSPACE_REGISTRY` version bump on visible `forces_closed` flips. **Do NOT add `availability` map hashing to `stamp`** — rely on `WORKSPACE_REGISTRY` slot version bump on visible flips only (`M-06`/`WR-04`).
   - **`App::job_async` is NOT used anywhere in `probe.rs`** — avoids P-10 silent fixture skip, checkout queue swapping, active-server binding, and headless inline `block_on_fast` (`SUMMARY.md:109`, `PITFALLS.md:379-383`).

### 2.4 Pure Machine Types & `availability_step` (Exact Match to `UI-SPEC.md` Contract + All 4 Story Scripts Verified by Hand-Trace)

**Exact `ProbeTag` derive note:** `ServerScope` wraps `Arc<str>` and derives only `Clone` (`packages/desktop/crates/opencode-kit/src/servers/key.rs:70-72`, Read verbatim: `#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]` above `pub struct ServerScope(pub Arc<str>)` — **not `Copy`**!). Therefore **`ProbeTag` derives `Clone, Debug, PartialEq, Eq` (NOT `Copy`)**. Story `v11.rs` must extract tags by reference clone (`tag.clone()` or `.cloned()`), never `*tag`. `row_attempt` is `u64` (Copy).

```rust
// packages/desktop/features/workspace-registry/src/availability.rs (pure machine portion)
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_kit::wire_error::{WireError, WireKind};

pub const MAX_CONCURRENT_PROBES: usize = 4;
/// HTTP timeout is 10s (`Duration::from_secs(10)` in adapter probe.rs).
/// Logical machine backstop is 12.0s of caller-supplied logical `now` (> HTTP 10s).
pub const PROBE_LOGICAL_DEADLINE_SECS: f64 = 12.0;
/// Unique feature-scoped keyed wake — verified unused repo-wide (`rg` in §2.8).
pub(crate) const PROBE_WAKE_KEY: rune::WakeKey = rune::WakeKey::new(0x7773_7072_3030_3031);

/// Prior-known confirmed availability (`Availability` prior enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownAvailability {
    Available,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowAvailability {
    Unprobed,
    Probing {
        attempt: u64,
        last: KnownAvailability,
        deadline: f64,
    },
    Available,
    Unavailable,
    Inconclusive {
        kind: ProbeFailKind,
        last: KnownAvailability,
    },
}

impl RowAvailability {
    /// The single `unavailable` in `open = expanded && !unavailable` (`UI-SPEC.md` calls it `forces_closed`).
    pub fn forces_closed(&self) -> bool {
        match self {
            Self::Unavailable => true,
            Self::Probing { last, .. } | Self::Inconclusive { last, .. } => {
                *last == KnownAvailability::Unavailable
            }
            Self::Unprobed | Self::Available => false,
        }
    }

    pub fn prior(&self) -> KnownAvailability {
        match self {
            Self::Unavailable => KnownAvailability::Unavailable,
            Self::Probing { last, .. } | Self::Inconclusive { last, .. } => *last,
            Self::Unprobed | Self::Available => KnownAvailability::Available,
        }
    }
}

fn settled_of(prior: KnownAvailability) -> RowAvailability {
    match prior {
        KnownAvailability::Available => RowAvailability::Available,
        KnownAvailability::Unavailable => RowAvailability::Unavailable,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeTag {
    pub scope: ServerScope,
    pub generation: u64,
    pub batch_epoch: u64,
    pub row_attempt: u64,
}

#[derive(Clone, PartialEq)]
struct Flight {
    tag: ProbeTag,
    deadline: f64,
    last: KnownAvailability,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AvailabilityState {
    scope: ServerScope,
    generation: u64,
    batch_epoch: u64,
    next_attempt: u64,
    armed_deadline: Option<f64>,
    in_flight: BTreeMap<String, Flight>,
    queue: VecDeque<(String, String)>,
    rows: BTreeMap<String, RowAvailability>,
}

impl Default for AvailabilityState {
    fn default() -> Self {
        Self {
            scope: ServerScope::local(),
            generation: 0,
            batch_epoch: 0,
            next_attempt: 0,
            armed_deadline: None,
            in_flight: BTreeMap::new(),
            queue: VecDeque::new(),
            rows: BTreeMap::new(),
        }
    }
}

impl AvailabilityState {
    pub fn in_flight_count(&self) -> usize {
        self.in_flight.len()
    }

    pub fn queued_count(&self) -> usize {
        self.queue.len()
    }

    pub fn row_forces_closed(&self, key: &str) -> bool {
        self.rows.get(key).is_some_and(RowAvailability::forces_closed)
    }

    /// Internal pure helper for runtime `Fixture` seed.
    pub(crate) fn seed_row(&mut self, key: String, row: RowAvailability) {
        self.rows.insert(key, row);
    }

    /// Clears row map on scope leave / mode-off (`M-07` cross-scope memory bound; DC-17 re-entry fresh pass).
    pub(crate) fn clear_rows(&mut self) {
        self.rows.clear();
    }
}
```
(`row_forces_closed`, `in_flight_count`, `queued_count` are `pub` and used by both Story `v11.rs` and feature `State::is_unavailable`/`poll`; `seed_row`, `clear_rows` and `sync_identity` are `pub(crate)` and each called by `seed_availability_for_fixture` / `invalidate_scope_availability` / runtime single-row path — zero `dead_code`. Runtime `poll` and helpers live inside the same module `availability.rs` so they can also read `machine` private fields such as `armed_deadline` directly without extra getters.)

**`AvailabilityEvent` & `AvailabilityEffect` (exact field names from `UI-SPEC.md:544-550`):**

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum AvailabilityEvent {
    BeginRound {
        scope: ServerScope,
        generation: u64,
        batch_epoch: u64,
        rows: Vec<(String, String)>,
        now: f64,
    },
    Complete {
        tag: ProbeTag,
        key: String,
        answer: ProbeAnswer,
        now: f64,
    },
    Tick {
        now: f64,
    },
    Invalidate,
    SessionChanged,
    /// Extra variant permitted by `UI-SPEC.md:543` ("至少包含以下 `pub` 变体"):
    /// single newly added/restored row enqueue into an existing `ReadyL` batch without touching other in-flight rows.
    EnqueueRow {
        key: String,
        directory: String,
        now: f64,
    },
}

/// EXACTLY 3 variants — `v11.rs` `avl_fx_tag` matches these 3 arms exhaustively (`UI-SPEC.md:549,563`).
#[derive(Clone, Debug, PartialEq)]
pub enum AvailabilityEffect {
    StartProbe {
        key: String,
        directory: String,
        tag: ProbeTag,
    },
    WakeAt(f64),
    CancelWake,
}

// ---- Object-safe host bridge DTOs (`pub` types re-exported via lib.rs `pub use` so `pub trait` has zero `private_interfaces`). ----
// Plain owned types moved by value (no Debug derive -> directory/l strings can never be Debug-printed by accident).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeControl {
    Enabled,      // enqueue work; pool stays enabled and pool queue epoch unchanged
    CancelQueued, // bump pool queue epoch, clear unstarted queue, pool stays enabled; also aborts old wasm tag prefix if optional abort used
    Disabled,     // bump pool queue epoch, clear unstarted queue, set pool enabled=false (workers skip pre-HTTP)
}

pub struct ProbeBatch {
    pub control: ProbeControl,
    pub items: Vec<ProbeItem>,
}

pub enum ProbeItem {
    FetchL {
        server: ServerKey,
        batch_epoch: u64,
    },
    Row {
        server: ServerKey,
        l: String,         // fixed cached L for this round — verbatim, never trimmed
        tag: ProbeTag,
        key: String,       // dir_key for machine matching
        directory: String, // exact untrimmed entry.directory for URL `path`
    },
}

pub enum ProbeCompletion {
    LResolved {
        batch_epoch: u64,
        directories: Vec<String>, // empty vec = fetch failed OR `[]` -> runtime settles LFailed (never row probes with `[]`)
    },
    Row {
        tag: ProbeTag,
        key: String,
        answer: ProbeAnswer, // fieldless Copy only — never WireError/String
    },
}
```
All three plain owned DTO types (`ProbeBatch`, `ProbeItem`, `ProbeCompletion`) are `pub` with public fields and re-exported from `lib.rs` `pub use availability::{...}` (so `private_interfaces` is impossible on `pub trait WorkspaceRegistryHost`), and carry no `Debug`/`Clone` derive because adapter and feature both move them by value (`tag` fields cloned via `tag.clone()` when building fallback completions from `&ProbeItem` references). Every variant and field is constructed and read across `availability.rs` + `probe.rs` so clippy `dead_code` stays silent without `#[allow(dead_code)]`.
(`AvailabilityEvent` derives `Debug` — `rows` contains `(dir_key, directory)` `String`s; Story never `{:?}`-prints `AvailabilityEvent`, only `AvailabilityEffect` mapped through `avl_fx_tag` to `"sp"/"w"/"cw"` — safe.)

**`availability_step` + private pure helpers (complete, compile-clean under `-D warnings`, deterministic order):**

```rust
pub fn availability_step(
    state: &mut AvailabilityState,
    event: AvailabilityEvent,
) -> Vec<AvailabilityEffect> {
    match event {
        AvailabilityEvent::BeginRound { scope, generation, batch_epoch, rows, now } => {
            let keep: BTreeSet<String> = rows.iter().map(|(key, _)| key.clone()).collect();
            state.rows.retain(|key, _| keep.contains(key));
            for (key, _) in &rows {
                if key.is_empty() {
                    continue;
                }
                let prior = state
                    .rows
                    .get(key)
                    .map_or(KnownAvailability::Available, RowAvailability::prior);
                state.rows.insert(key.clone(), settled_of(prior));
            }
            state.in_flight.clear();
            state.queue.clear();
            state.scope = scope;
            state.generation = generation;
            state.batch_epoch = batch_epoch;
            for (key, directory) in rows {
                if !key.is_empty() {
                    state.queue.push_back((key, directory));
                }
            }
            let mut fx = promote(state, now);
            fx.extend(sync_wake_effect(state));
            fx
        }
        AvailabilityEvent::EnqueueRow { key, directory, now } => {
            if key.is_empty() || state.in_flight.contains_key(&key) {
                return Vec::new();
            }
            if state.queue.iter().any(|(queued_key, _)| queued_key == &key) {
                return Vec::new();
            }
            let entry = state
                .rows
                .entry(key.clone())
                .or_insert(RowAvailability::Unprobed);
            let prior = entry.prior();
            *entry = settled_of(prior);
            state.queue.push_back((key, directory));
            let mut fx = promote(state, now);
            fx.extend(sync_wake_effect(state));
            fx
        }
        AvailabilityEvent::Complete { tag, key, answer, now } => {
            let matches_flight = state
                .in_flight
                .get(&key)
                .is_some_and(|flight| flight.tag == tag)
                && state.rows.contains_key(&key);
            if !matches_flight {
                return Vec::new();
            }
            let last = state
                .in_flight
                .get(&key)
                .map_or(KnownAvailability::Available, |flight| flight.last);
            state.in_flight.remove(&key);
            let next_row = match answer {
                ProbeAnswer::Available => RowAvailability::Available,
                ProbeAnswer::Missing => RowAvailability::Unavailable,
                ProbeAnswer::Inconclusive(kind) => {
                    RowAvailability::Inconclusive { kind, last }
                }
            };
            state.rows.insert(key, next_row);
            let mut fx = promote(state, now);
            fx.extend(sync_wake_effect(state));
            fx
        }
        AvailabilityEvent::Tick { now } => {
            if state.in_flight.is_empty() {
                return Vec::new();
            }
            let expired: Vec<String> = state
                .in_flight
                .iter()
                .filter(|(_, flight)| now >= flight.deadline)
                .map(|(key, _)| key.clone())
                .collect();
            if expired.is_empty() {
                return Vec::new();
            }
            for key in expired {
                if let Some(flight) = state.in_flight.remove(&key)
                    && state.rows.contains_key(&key)
                {
                    state.rows.insert(
                        key,
                        RowAvailability::Inconclusive {
                            kind: ProbeFailKind::Timeout,
                            last: flight.last,
                        },
                    );
                }
            }
            let mut fx = promote(state, now);
            fx.extend(sync_wake_effect(state));
            fx
        }
        AvailabilityEvent::Invalidate => {
            state.in_flight.clear();
            state.queue.clear();
            for row in state.rows.values_mut() {
                if matches!(row, RowAvailability::Probing { .. }) {
                    *row = settled_of(row.prior());
                }
            }
            // Also unpin batch identity so pre-Invalidate tags never match even after a future BeginRound reuses fields.
            state.batch_epoch = state.batch_epoch.wrapping_add(1).max(1);
            sync_wake_effect(state)
        }
        AvailabilityEvent::SessionChanged => Vec::new(),
    }
}

fn promote(state: &mut AvailabilityState, now: f64) -> Vec<AvailabilityEffect> {
    let mut fx = Vec::new();
    while state.in_flight.len() < MAX_CONCURRENT_PROBES {
        let Some((key, directory)) = state.queue.pop_front() else {
            break;
        };
        if !state.rows.contains_key(&key) || state.in_flight.contains_key(&key) {
            continue;
        }
        let last = state
            .rows
            .get(&key)
            .map_or(KnownAvailability::Available, RowAvailability::prior);
        state.next_attempt = state.next_attempt.wrapping_add(1).max(1);
        let row_attempt = state.next_attempt;
        let deadline = now + PROBE_LOGICAL_DEADLINE_SECS;
        let tag = ProbeTag {
            scope: state.scope.clone(),
            generation: state.generation,
            batch_epoch: state.batch_epoch,
            row_attempt,
        };
        state.in_flight.insert(
            key.clone(),
            Flight {
                tag: tag.clone(),
                deadline,
                last,
            },
        );
        state.rows.insert(
            key.clone(),
            RowAvailability::Probing {
                attempt: row_attempt,
                last,
                deadline,
            },
        );
        fx.push(AvailabilityEffect::StartProbe { key, directory, tag });
    }
    fx
}

fn sync_wake_effect(state: &mut AvailabilityState) -> Vec<AvailabilityEffect> {
    let want = state
        .in_flight
        .values()
        .map(|flight| flight.deadline)
        .reduce(f64::min);
    if state.armed_deadline == want {
        return Vec::new();
    }
    state.armed_deadline = want;
    match want {
        Some(due) => vec![AvailabilityEffect::WakeAt(due)],
        None => vec![AvailabilityEffect::CancelWake],
    }
}
```
Compile/lint audit of the code above:
- Zero `.unwrap()`, `.expect()`, `if ... { } else { }`, `use crate::*`, `unsafe`, `I/O`, `host`, `Tx`, `Instant`. Only `BTreeMap`/`BTreeSet`/`VecDeque`/`Vec` deterministic structures (`UI-SPEC.md:565` requirement — `StartProbe` sequence follows `VecDeque` input `rows` order and `in_flight` min deadline computed deterministically).
- Every `pub(crate)` item used: `seed_row` called by `seed_availability_for_fixture` below; `Flight` fields `tag`/`deadline`/`last` all read; `RowAvailability::Probing` field `attempt` is read? In our machine `attempt` field on `RowAvailability::Probing` is constructed and `prior()`/`forces_closed()` read `last`/`deadline`... **`attempt` and `deadline` fields inside `RowAvailability` enum variant**: enum variant fields are `pub` by enum visibility — since `RowAvailability` is `pub` (exported at crate root), `dead_code` lint does NOT flag public enum variant fields (`dead_code` only flags fields never read on *private* structs/enums — `RowAvailability` is `pub` externally reachable, exempt!). `Flight` is private struct — fields `tag` (read in `Complete` `flight.tag == tag`), `deadline` (read in `Tick` and `sync_wake_effect`), `last` (read in `Complete` and `Tick`) ALL read → zero `dead_code`. `AvailabilityState` private fields `scope`, `generation`, `batch_epoch`, `next_attempt`, `armed_deadline`, `in_flight`, `queue`, `rows` ALL read in methods/helpers → zero `dead_code`.
- `is_some_and` takes closure `|flight| flight.tag == tag` — moves nothing out of borrowed `tag`? `flight.tag == tag` uses `PartialEq` auto-borrow (`==` borrows both sides) — no move of `tag` while closure only runs once and returns `bool` — compiles cleanly (`tag` not moved by `==` because `PartialEq::eq` takes `&self, &other`!). Note `.is_some_and(RowAvailability::forces_closed)` — `forces_closed` signature `fn(&self) -> bool` and `Option<&RowAvailability>::is_some_and` expects `FnOnce(&RowAvailability) -> bool` — function item `RowAvailability::forces_closed` has signature `fn(&RowAvailability) -> bool` — exact match! (`BTreeMap::get` returns `Option<&RowAvailability>` → `is_some_and` passes `&RowAvailability` by value to predicate — matches `fn(&RowAvailability)` — yes!)

**Hand-traced verification against `UI-SPEC.md` 4 Story scripts (`[verified by source]` of script expectations at `UI-SPEC.md:557-560` + step-by-step trace of code above):**

| Story script | Trace through code above | Produced `summary` (expected per `UI-SPEC.md`) | Match |
|--------------|--------------------------|------------------------------------------------|-------|
| 1 `concurrency cap 4 over 6 rows` | `BeginRound` 6 rows → all 6 pushed to `queue` (`k0..k5`); `promote` pops `k0,k1,k2,k3` (`row_attempt` 1..4, `deadline` 12.0) → 4 `StartProbe` in `fx1` (plus `WakeAt(12.0)` appended at end → `sp1` counts `StartProbe` only = 4); `in_flight_count=4`, `queued_count=2`. `Complete` on `tag0,key0` `Available` → matches tag & `rows` → removes `k0`, sets `Available`, `promote` pops `k4` → 1 `StartProbe` (`k4`) in `fx2` (`sp2=1`); `sync_wake_effect` min deadline of remaining `k1,k2,k3` is `12.0` == `armed_deadline 12.0` → no extra wake effect; `in_flight=4`, `queue` left with `k5` → `queued_after = 1`, `max_flight = 4` | `start_first=4 start_next=1 max_in_flight=4 queued_after=1` | **Exact** |
| 2 `Inconclusive preserves prior known` | `BeginRound` (`u1`,`a1`) → 2 `StartProbe` tags minted; `Complete` `u1` `Missing` → `RowAvailability::Unavailable`, `a1` `Available` → `Available`. Second `BeginRound` (`batch_epoch: 2`) resets both to `settled_of(prior)` then `promote` puts both in `Probing { last }`: `u1` `last=Unavailable` → `probing_u_closed = true`; `a1` `last=Available` → `probing_a_closed = false` (`!probing_a_closed = true`). Their new tags from round-2 `fx` match `Complete`: `u1` `Inconclusive(ServerError)` uses `flight.last` = `Unavailable` → `inconcl_u_closed = true`; `a1` `Inconclusive(Timeout)` uses `flight.last` = `Available` → `inconcl_a_closed = false` (`!inconcl_a_closed = true`). Fresh `st_first` `"first"` prior defaults `Available` → `Inconclusive(Transport)` `last=Available` → `first_inconcl_closed = false` (`!first_inconcl_closed = true`) | `probing_unavail_closed=true inconcl_unavail_kept=true probing_avail_open=true inconcl_avail_open=true first_inconcl_not_unavail=true` | **Exact (all 5 booleans true)** |
| 3 `stale tag completions ignored` | `BeginRound` `"r0"` → `base_tag` in `in_flight`. Three tampered tags differ in `row_attempt`, `batch_epoch`, `generation` → `flight.tag != tag` → `!matches_flight` → returns `Vec::new()` with **zero `state` mutation** (`st == before`, `fx.is_empty()` all 3 → `ignored=3`, `unchanged_all=true`). `Invalidate` clears `in_flight`/`queue`, resets `Probing` row to `settled_of(last)` = `Available`, bumps `state.batch_epoch` (so `tag.batch_epoch` now stale too), returns `CancelWake` (ignored by script). `let before_inv = st.clone();` taken after `Invalidate`; late `Complete` with `base_tag` → `in_flight` empty → returns `Vec::new()`, `st == before_inv` (`true`) → `ignored = 4`; `row_forces_closed("r0")` is `false` (`Available`) | `stale_ignored=4 of=4 unchanged=true not_marked_unavailable=true` | **Exact** |
| 4 `incremental and idle tick zero probe` | Setup `BeginRound` 1 row + `Complete(Available)` → `in_flight` empty, `armed_deadline=None` (setup `CancelWake` returned in setup `fx` which script discards). Script clones `before = st.clone()`. `SessionChanged` → `Vec::new()` state untouched. `Tick { now: 5.2 }` → `in_flight.is_empty()` → `Vec::new()` state untouched (no spurious `CancelWake`!). `Tick { now: 20.0 }` → same. `all` = all 3 `fx` concatenated = empty | `events=3 effects=0 starts=0 state_unchanged=true` | **Exact** |

**Two tiny planner notes for wiring Story scripts to these exact types:**
1. Use **`AvailabilityEvent::SessionChanged`** as a **unit variant** (`UI-SPEC.md:548` formal declaration has no fields; `UI-SPEC.md:560` prose parenthetical `（now: 5.1）` is descriptive only — omit `now` on `SessionChanged`, keeping `now` out of its fields). `Invalidate` is also unit variant (`step(AvailabilityEvent::Invalidate)`).
2. Because `ProbeTag` is `Clone` not `Copy`, extract tags in `v11.rs` with `.cloned()` or `tag.clone()` (e.g. `fx1.iter().find_map(|e| match e { AvailabilityEffect::StartProbe { key, tag, .. } => Some((key.clone(), tag.clone())), _ => None })`), and in script 2 match specific keys with guard `if key == "u1"` (`String` vs `&str` comparison `key == "u1"` works directly for `&String`). Also keep `BeginRound` duplicate-key dedupe: our `BeginRound` loop pushing `rows` into `state.queue` currently pushes every non-empty `key` in `rows` — driver dedupes `visible` `dir_key`s before calling `BeginRound` (`doc.visible()` already dedupes by key in `WorkspaceRegistry::register` — `model.rs` normalizes and dedupes `entries`, still good to dedupe input in driver). (`BeginRound` `promote` also skips `if state.in_flight.contains_key(&key)` so even a duplicate key in `queue` can never create two `in_flight` entries — single-flight per row preserved structurally!)

**Runtime `ScopeAvailability` wrapper (connects pure machine to `L` resolution without polluting `UI-SPEC.md` `BeginRound` immediate-`StartProbe` contract):**

Pure machine `BeginRound` intentionally emits `StartProbe` immediately because Story tests row-batch scheduling, not `L` resolution. In production runtime, `ScopeAvailability` lives in `ScopeState.availability: RefCell<ScopeAvailability>` and resolves fixed `L` BEFORE calling `machine` `BeginRound`:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoundTarget {
    AllVisible,
    SingleRows,
}

pub(crate) enum ScopeCycle {
    Idle(RoundTarget),
    FetchingL {
        generation: u64,
        batch_epoch: u64,
        target: RoundTarget,
        deadline: f64,
    },
    ReadyL {
        generation: u64,
        batch_epoch: u64,
        l: String,
    },
    LFailed {
        generation: u64,
        batch_epoch: u64,
    },
    Fixture,
}

pub(crate) struct ScopeAvailability {
    pub(crate) machine: AvailabilityState,
    pub(crate) cycle: ScopeCycle,
    pub(crate) pending_single: Vec<(String, String)>,
    pub(crate) active_l: String,
    next_batch_epoch: u64, // module-private monotonic round id minted WITHOUT host.registry_mut() (zero slot bump)
}

impl ScopeAvailability {
    pub(crate) fn mint_batch_epoch(&mut self) -> u64 {
        self.next_batch_epoch = self.next_batch_epoch.wrapping_add(1).max(1);
        self.next_batch_epoch
    }
}

impl Default for ScopeAvailability {
    fn default() -> Self {
        Self {
            machine: AvailabilityState::default(),
            cycle: ScopeCycle::Idle(RoundTarget::AllVisible),
            pending_single: Vec::new(),
            active_l: String::new(),
            next_batch_epoch: 0,
        }
    }
}

/// Scope-leave / mode-off reset: clears in-flight & prior rows (`M-07` memory bound), cycle back to fresh AllVisible Idle.
/// Caller that has `tx` also calls `tx.cancel_wake(PROBE_WAKE_KEY)` and sends `ProbeBatch { control: CancelQueued|Disabled, ... }`.
pub(crate) fn invalidate_scope_availability(sa: &mut ScopeAvailability) {
    drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));
    sa.machine.clear_rows();
    sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible);
    sa.pending_single.clear();
    sa.active_l.clear();
}

/// Reconnect hook called from `session_reconnected` inside its existing `registry_mut` block:
/// invalidates old tags/queue but PRESERVES `machine.rows` settled priors so `last` carries without collapse (`AVL-06`).
pub(crate) fn request_reconnect_round(sa: &mut ScopeAvailability) {
    drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));
    sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible);
    sa.active_l.clear();
    // `pending_single` kept: any add still waiting for `L` is merged into the next round.
}

/// Single-row Add/Restore hook called from `actions.rs` `register_in` / `add_folder_in` when `changed`:
/// enqueues just that `(dir_key, exact directory)` into `pending_single` (no slot bump, no storage write, no HTTP on call stack).
/// Driver `poll` flushes `pending_single` into `machine` `EnqueueRow` when `ReadyL` for current generation, or re-fetches `L`
/// for a `SingleRows` round when cycle is `Idle`/`LFailed`. Never overrides Story `Fixture` cycle.
pub(crate) fn request_added_row(
    host: &dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    directory: &str,
) {
    if !host.registry_enabled() || !host.is_live() {
        return;
    }
    let key = directory_key(directory, host.host_platform());
    if key.is_empty() {
        return;
    }
    let Some(ss) = host.registry().scopes.get(scope) else {
        return;
    };
    let mut sa = ss.availability.borrow_mut();
    if matches!(sa.cycle, ScopeCycle::Fixture) {
        return;
    }
    if !sa.pending_single.iter().any(|(k, _)| k == &key) {
        sa.pending_single.push((key, directory.to_owned()));
    }
    if matches!(sa.cycle, ScopeCycle::LFailed { .. }) {
        sa.cycle = ScopeCycle::Idle(RoundTarget::SingleRows);
    }
}
```
(`ScopeCycle` and `ScopeAvailability` intentionally derive **neither `Debug` nor `PartialEq`** — `ScopeState` itself derives neither at `state.rs:43`, `[verified by source]` — so `l`/`active_l` strings cannot be formatted with `{:?}` accidentally. Every `ScopeAvailability` field and every helper above is called by `poll`/hooks listed below; every `ScopeCycle` variant is constructed and matched — zero `dead_code`. In `poll` `Idle` matching is `ScopeCycle::Idle(target)` where `target` `Copy` `RoundTarget` selects `AllVisible` vs `SingleRows` cleanly without any `bool` mode flag. Also note `request_reconnect_round` leaves `cycle` at `Idle(RoundTarget::AllVisible)` and next `poll` mints a fresh strictly increasing `batch_epoch` via `sa.mint_batch_epoch()` passed into `BeginRound` so new `ProbeTag.batch_epoch` never collides with pre-reconnect tags (also `machine` `row_attempt` counter is monotonic inside `machine` across `Invalidate` since `Invalidate` does not reset `next_attempt`).)

**Lifecycle cleanup helpers in `availability.rs` (called from `lib.rs` `poll_host_steps` / `clear_disabled_state` — defined once, zero `dead_code`, zero storage I/O, slot bump = 0):**

```rust
/// Scope leave hook called from lib.rs poll_host_steps `if scope_changed` block (has `tx`).
pub(crate) fn on_scope_leave(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
    tx.cancel_wake(PROBE_WAKE_KEY);
    drop(host.drain_probe_completions());
    {
        let reg = host.registry();
        for ss in reg.scopes.values() {
            let mut sa = ss.availability.borrow_mut();
            invalidate_scope_availability(&mut sa);
        }
    } // all &State and RefCell borrows dropped before host calls
    host.run_probe_work(ProbeBatch {
        control: ProbeControl::CancelQueued,
        items: Vec::new(),
    });
}

/// Mode-off cleanup hook called at top of lib.rs clear_disabled_state (which is called once per mode-on->off transition
/// from poll_host_steps lib.rs:352-358). Performs zero storage reads/writes and zero registry_mut slot bumps for probe state.
pub(crate) fn on_mode_disabled_cleanup(host: &mut dyn WorkspaceRegistryHost, tx: &mut Tx) {
    tx.cancel_wake(PROBE_WAKE_KEY);
    drop(host.drain_probe_completions());
    {
        let reg = host.registry();
        for ss in reg.scopes.values() {
            let mut sa = ss.availability.borrow_mut();
            invalidate_scope_availability(&mut sa);
        }
    }
    host.run_probe_work(ProbeBatch {
        control: ProbeControl::Disabled,
        items: Vec::new(),
    });
}
```
(`lib.rs` changes are minimal: inside `if scope_changed` block at `lib.rs:383` insert `crate::availability::on_scope_leave(host, tx);`; at top of `clear_disabled_state` body at `lib.rs:241-242` insert `crate::availability::on_mode_disabled_cleanup(host, tx);`. Both helpers already called `host.drain_probe_completions()` and reset `machine` `batch_epoch` via `Invalidate`, so any late worker completion pushed into `done` after cleanup either (a) was drained already, or (b) arrives later into `done` while mode off and gets drained & discarded on next mode-on `availability::poll` where `Complete` `tag` (`old batch_epoch` and `row_attempt`) matches nothing in `machine` `in_flight` — zero effect. Also clear any late `done` on mode-on re-entry first frame via `drain_probe_completions` already run inside `poll` before stepping — `poll` drains `done` and feeds `Complete` to `step` which discards non-matching tags with `vec![]` and `state` unchanged → `pixel_changed == false` → zero slot bump!)

Runtime driver `pub(crate) fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool` and hook helpers in `availability.rs` (all `pub(crate)` and called from listed feature files → zero `dead_code`):
- `poll(host, now, tx)` called **FIRST in `lib.rs` `after_stream`** (`lib.rs:344` before `let mut changed = crate::sessions::flush_loads(host);`, after the `registry_enabled` / `has_doc` guards at `lib.rs:330-343`; `poll` itself checks `host.registry_enabled()` and `host.is_live()` first):
  1. If `!host.registry_enabled() || !host.is_live()`: return `false` (mode-off cleanup lives in `clear_disabled_state`/`poll_host_steps` — see §2.8 — so default-off steady state never even borrows availability or calls `host` drain).
  2. Compute active `scope`, `server` (`host.active_server()`), `generation` (`scope_state.generation`), strict `ready = matches!(scope_state.phase, Phase::Ready(_))` (from `host.registry().scopes.get(&scope)` — `Phase` `pub(crate)` `state.rs:16`), and current visible pairs `visible: Vec<(String, String)>` = `doc.visible()` mapped to `(directory_key(&e.directory, host.host_platform()), e.directory.clone())` filtered `!dir_key.is_empty()` and deduped preserving order. If `!ready`: if scope machine non-idle/in-flight, run `invalidate_scope_availability` + cancel wake — return `false` unless slot flip occurred (none on pure cleanup without `registry_mut`).
  3. Drain completions via `let drained = host.drain_probe_completions();` (adapter `drain_done` uses `std::mem::take` on `Mutex<Vec<ProbeCompletion>>` under short lock — O(1) swap, zero per-item `String` allocation beyond what workers already produced; `drain_done` returns `Vec::new()` via `Vec::new()` on empty — `Vec::new()` does not allocate heap buffer when len 0!).
  4. Step scope availability inside a scoped block — outer binding `let (wake_cmd, pixel_changed, host_batches) = { ... };` holding `let reg = host.registry(); let Some(scope_state) = reg.scopes.get(&scope) else { return false; }; let mut sa = scope_state.availability.borrow_mut();` (never hold borrow across `host.registry_mut()` or `tx` calls — lift out per `AGENTS.md` lock rule). At top of block declare locals:
    `let mut fx: Vec<AvailabilityEffect> = Vec::new(); let mut host_batches: Vec<ProbeBatch> = Vec::new(); let mut wake_cancel_now = false; let mut wake_arm_fetch_l: Option<f64> = None;` and `let before_flags: Vec<(String, bool)> = visible.iter().map(|(k, _)| (k.clone(), sa.machine.row_forces_closed(k))).collect();` and `let visible_key_set: BTreeSet<String> = visible.iter().map(|(k, _)| k.clone()).collect();` (rebuilt once per `poll` pass — bounded by `visible` row count).
    - Process `drained` completions (`for completion in drained { match completion { ... } }` — `ProbeCompletion` moved by value per item):
      - **`ProbeCompletion::LResolved { batch_epoch, directories }`** — only if `let ScopeCycle::FetchingL { batch_epoch: cur_epoch, generation: c_gen, target, .. } = sa.cycle` with `cur_epoch == batch_epoch && c_gen == scope_generation` (else ignore stale `L` reply from cancelled round):
        - `let mut dirs = directories; dirs.sort(); dirs.dedup(); let chosen = dirs.into_iter().next();` (non-empty strings guaranteed by `decode_debug_location_dirs`; `dirs` local dropped).
        - `match chosen`:
          - **`Some(l)`:** `sa.cycle = ScopeCycle::ReadyL { generation: scope_generation, batch_epoch, l: l.clone() }; sa.active_l = l; wake_cancel_now = true;` then `match target`:
            - `RoundTarget::AllVisible` (first load / reconnect / scope re-entry full round): build `let mut target_rows = visible.clone(); for (k, d) in sa.pending_single.drain(..) { if !target_rows.iter().any(|(ek, _)| ek == &k) { target_rows.push((k, d)); } }` then `fx.extend(availability_step(&mut sa.machine, AvailabilityEvent::BeginRound { scope: scope.clone(), generation: scope_generation, batch_epoch, rows: target_rows, now }));` — clean full `BeginRound` (machine prunes `rows` to `target_rows` keys and promotes ≤4 `in_flight` + queues rest).
            - `RoundTarget::SingleRows` (single add/restore probe after `LFailed`): do **nothing extra here** — leave `sa.pending_single` intact for the **shared `ReadyL` flush step immediately below** in the same `poll` pass, which feeds each entry via `EnqueueRow` (preserves all other rows' `machine.rows` prior states and `in_flight`; `in_flight` is already empty on any `LFailed` path by invariant below).
          - **`None` (`L` fetch failed or returned `[]`):** `sa.cycle = ScopeCycle::LFailed { generation: scope_generation, batch_epoch }; sa.pending_single.clear(); sa.active_l.clear(); wake_cancel_now = true;` if `sa.machine.in_flight_count() > 0` `drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));` and `host_batches.push(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() });` (clears unstarted adapter queue items). Do **NOT** call `BeginRound` — `machine.rows` prior states untouched (`Unprobed` stays `forces_closed() == false`, prior `Available`/`Unavailable` kept — run-level `Inconclusive` with prior carry per `DC-06`/`AVL-06`).
      - **`ProbeCompletion::Row { tag, key, answer }`:** if `visible_key_set.contains(&key)` (`key` still in current `doc.visible()` — `AVL-03` row visibility guard; `tag` equality against stored `Flight.tag` checked inside `step`): `fx.extend(availability_step(&mut sa.machine, AvailabilityEvent::Complete { tag, key, answer, now }));` (if not in `visible_key_set` skip without calling `step`).
    - **Shared `ReadyL` single-row flush (`pending_single` left over from add while `ReadyL` or from `SingleRows` `LResolved`):**
      `let flush_single: Vec<(String, String)> = match &sa.cycle { ScopeCycle::ReadyL { generation: rg, .. } if *rg == scope_generation => sa.pending_single.drain(..).collect(), _ => Vec::new() };`
      If `!flush_single.is_empty()` and `sa.machine.generation != scope_generation` (read private field directly inside `availability.rs` module): `let ep = sa.mint_batch_epoch(); sa.machine.sync_identity(&scope, scope_generation, ep);`. Then for each `(key, directory)` in `flush_single` call `fx.extend(availability_step(&mut sa.machine, AvailabilityEvent::EnqueueRow { key, directory, now }));` (`EnqueueRow` dedupes `in_flight` and `queue` internally — each added/restored row probed once per pending intent).
    - **Start `FetchingL` when `sa.cycle` is `ScopeCycle::Idle(target)` (and `ready`):**
      `let fresh_epoch = sa.mint_batch_epoch(); sa.cycle = ScopeCycle::FetchingL { generation: scope_generation, batch_epoch: fresh_epoch, target, deadline: now + 12.0 }; sa.active_l.clear(); host_batches.push(ProbeBatch { control: ProbeControl::Enabled, items: vec![ProbeItem::FetchL { server: server.clone(), batch_epoch: fresh_epoch }] }); wake_arm_fetch_l = Some(now + 12.0);` — enqueues ONE `FetchL` per cycle (never per frame — `cycle` moved out of `Idle` immediately).
    - **Runtime `Tick` handling (logical deadlines):**
      - Machine row `in_flight`: `if sa.machine.in_flight_count() > 0 { fx.extend(availability_step(&mut sa.machine, AvailabilityEvent::Tick { now })); }` (`Tick` returns `vec![]` without mutating on quiet ticks).
      - `FetchL` one-shot backstop: `if let ScopeCycle::FetchingL { batch_epoch: fe, deadline: fe_deadline, .. } = sa.cycle { if now >= fe_deadline { sa.cycle = ScopeCycle::LFailed { generation: scope_generation, batch_epoch: fe }; sa.pending_single.clear(); sa.active_l.clear(); wake_cancel_now = true; host_batches.push(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() }); } }` — expires lost `FetchL` once into `LFailed` and clears unstarted queue (never repeats while in `LFailed`).
    - **Pixel diff & single-owner wake invariant (end of step block):**
      `let after_flags: Vec<(String, bool)> = visible.iter().map(|(k, _)| (k.clone(), sa.machine.row_forces_closed(k))).collect(); let pixel_changed = before_flags != after_flags; let batch_l = sa.active_l.clone();` — compute `pixel_changed = before_flags != after_flags` unconditionally at end of block (no `events_applied` flag needed: quiet frames compare equal → `pixel_changed = false` → zero `registry_mut`). Single-owner wake invariant: `FetchingL` is entered ONLY from `Idle`/`LFailed` and exited ONLY on `LResolved` (`wake_cancel_now = true` above), backstop timeout, `on_scope_leave`, or `on_mode_disabled_cleanup` — so `PROBE_WAKE_KEY` never has two overlapping timer owners. Run the exact `wake_cmd`/`row_items` fold in the code block below and return tuple `(wake_cmd, pixel_changed, host_batches)` from step block, dropping all `host.registry()` and `RefCell` borrows.
    - Exact fold at end of step block (using `batch_l` already cloned from `sa.active_l` above and `wake_arm_fetch_l` / `wake_cancel_now` flags accumulated above — `batch_l` initialized non-`mut` via `let batch_l = sa.active_l.clone();` so zero `unused_mut`):
         ```rust
         // Outer Option: None = leave wake untouched this pass; Some(inner) = execute wake_at_key/cancel_wake once.
         let mut wake_cmd: Option<Option<f64>> = if let Some(d) = wake_arm_fetch_l {
             Some(Some(d))
         } else if wake_cancel_now {
             Some(None)
         } else {
             None
         };
         let mut row_items: Vec<ProbeItem> = Vec::new();
         for effect in fx {
             match effect {
                 AvailabilityEffect::StartProbe { key, directory, tag } => {
                     if !batch_l.is_empty() {
                         row_items.push(ProbeItem::Row {
                             server: server.clone(),
                             l: batch_l.clone(),
                             tag,
                             key,
                             directory,
                         });
                     }
                 }
                 AvailabilityEffect::WakeAt(d) => wake_cmd = Some(Some(d)),
                 AvailabilityEffect::CancelWake => wake_cmd = Some(None),
             }
         }
         if !row_items.is_empty() {
             host_batches.push(ProbeBatch {
                 control: ProbeControl::Enabled,
                 items: row_items,
             });
         }
         ```
       - Outside step block (all `RefCell` and `&State` borrows already dropped), execute in this exact fixed order:
         1. If `pixel_changed` → `let _ = host.registry_mut();` ONCE (adapter `registry_mut` at `registry.rs:276-278` is `self.kernel.slots.get_mut(&WORKSPACE_REGISTRY)` — bumps slot version for view repaint and touches **zero** storage; no doc fields modified, never calls `storage_write_json`). If `!pixel_changed` → zero `registry_mut` calls (`WR-04`/`m-4` safe).
         2. Single wake command on `tx`:
            ```rust
            match wake_cmd {
                Some(Some(due)) => tx.wake_at_key(PROBE_WAKE_KEY, due),
                Some(None) => tx.cancel_wake(PROBE_WAKE_KEY),
                None => {}
            }
            ```
            (`PROBE_WAKE_KEY` in `availability.rs` module scope — `pub(crate) const` defined in §2.4; `tx` methods match `scroll.rs:362,365` usage.)
         3. Host batches in `Vec` order: `for batch in host_batches { host.run_probe_work(batch); }` — pure `&self` object-safe host call into adapter `probe::run_work(self, batch)`, zero `Server` in feature. Control `CancelQueued`/`Disabled` batches were pushed into `host_batches` BEFORE the final `Enabled` `row_items` batch in the fold above (disjoint on `LFailed` anyway since `LFailed` emits zero `StartProbe`).

`seed_availability_for_fixture` signature (matches `UI-SPEC.md:73,409` — called by Story `v11::seed_fixture` after `install`):
```rust
pub fn seed_availability_for_fixture(
    host: &mut dyn WorkspaceRegistryHost,
    scope: &ServerScope,
    rows: Vec<(String, RowAvailability)>,
) -> bool
```
- Guards `if host.persists() || host.registry().scopes.get(scope).is_none() { return false; }` (`UI-SPEC.md:409` "内部先查 `!host.persists()`（非持久 fixture 才可 seed）" — follow `UI-SPEC.md` exact `!host.persists()` check; `ScopeState` lookup `pub(crate)` inside feature crate fine).
- Inside one `host.registry_mut()` block (only when `!rows.is_empty()` or `forces_closed` changes — compute `before` flags and `after` flags to bump slot only on real change or always once per seed call — seed called once in Story `reset`, one slot bump at install acceptable, or follow `UI-SPEC.md:409` "按可见行 `forces_closed` 是否变化单次提交 slot" → compute before/after changed boolean): set `sa.cycle = ScopeCycle::Fixture`, clear `sa.pending_single`, `sa.machine` clear queue/in_flight via `availability_step(&mut sa.machine, AvailabilityEvent::Invalidate)` (ignores returned `CancelWake` — no `tx` in seed signature so don't `tx.cancel_wake` — Story fixture never armed `PROBE_WAKE_KEY` because `poll` returns early on `Fixture`!), then `sa.machine.seed_row(key, row)` for each seed row. Returns whether committed/changed (pure in-memory update, `persists()==false` so zero storage write — caller Story ignores or uses return value in note).

**`ScopeState.availability` on `lib.rs` `install` (`lib.rs:61-65`) and `ScopeState::new` (`state.rs:54-65`):** `ScopeState::new` creates `ScopeAvailability::default()` (`cycle: ScopeCycle::Idle(RoundTarget::AllVisible)`). `install` replaces `ScopeState` → fresh `Idle`, then Story `if variant == 8 { v11::seed_fixture(s); }` (`UI-SPEC.md:476`) calls `seed_availability_for_fixture` which sets `cycle = Fixture` → subsequent `after_stream` frames (`poll`) see `cycle == Fixture` and return `false` without touching `machine` or adapter (also `!host.is_live()` guard already returns early on Story `Source::Fixture` — double protection!). For `is_live()` true but `persists() == false` headless/live runs, `Fixture` marker also prevents overwriting — belt and suspenders.

Add one tiny identity setter inside `impl AvailabilityState` in `availability.rs` (used by runtime driver before feeding `EnqueueRow` on a fresh single-row round so `machine.batch_epoch`/`generation`/`scope` are current — `pub(crate)` and called in `poll` so zero `dead_code`):

```rust
pub(crate) fn sync_identity(&mut self, scope: &ServerScope, generation: u64, batch_epoch: u64) {
    self.scope = scope.clone();
    self.generation = generation;
    self.batch_epoch = batch_epoch;
}
```
Summary of batch vs single-row runtime semantics (consistent with step 4 code above): `ScopeAvailability.active_l` is a single `String` field on `ScopeAvailability` (set to `l` on entering `ScopeCycle::ReadyL`, cleared on `Idle`/`LFailed`/`Fixture`/leave), and driver clones it to local `batch_l` before dropping borrows to attach `l: batch_l.clone()` on `ProbeItem::Row`. `AllVisible` rounds use `BeginRound` (clean full batch reset over all visible rows for first load, reconnect, and scope re-entry). Single-row adds use `AvailabilityEvent::EnqueueRow` flushed through the shared `ReadyL` flush block so other rows' in-flight probes and prior settled `rows` are never disturbed (`Complete` matches stored `Flight.tag` in `in_flight`, so even if `sync_identity` was called on an uninitialized machine it never invalidates already in-flight tags — and `row_attempt` is monotonically unique per machine).

### 2.5 Adapter Worker Pool (`registry/probe.rs`): `Server` Resolution, `block_on_fast`, Native K=4 Condvar Loops & Wasm K=4 Lanes

All code in this subsection lives in **`apps/desktop/src/workspace/registry/probe.rs`** (or thin 1-line delegations in `registry.rs`). `probe.rs` never imports `Rc`/`RefCell` into cross-thread structs sent to native OS threads (`Send` discipline — `PITFALLS.md:382`); UI-side slot holder uses `RefCell` only on UI thread (`ProbePoolSlot` inside `Slot<ProbePoolSlot>` accessed via `slots.try_untracked`, never sent to worker threads — worker threads capture `Arc<PoolShared>` / `Weak<PoolShared>` clones directly, NOT `ProbePoolSlot`!).

**`Server` `Clone` + `Send + 'static` verification (`[verified by source]`):**
- `#[derive(Clone)] pub struct Server` at `crates/opencode-kit/src/client.rs:273-274` (Read verbatim `#[derive(Clone)]` line 273, `pub struct Server {` line 274). Fields (`client.rs:275-292`): `pub base: String`, `auth: Option<String>`, `remote_files: bool`, `scope: Option<std::sync::Arc<str>>`, `agent: std::sync::Arc<std::sync::OnceLock<(String, ureq::Agent)>>`, `transport: std::sync::Arc<flight::TransportState>` — shared `ureq::Agent` inside `Arc` (pool shared across worker threads).
- Native `Send` proof: `crates/opencode-kit/src/client/worker.rs:470-471` moves `server: Server` into `async_queue("opencode-fetch", move |r: Request| handle_request(r, server.clone(), ...))` (`worker.rs` shell read lines 470–472) and native `async_queue` requires `F: FnMut(T) -> Fut + Send + 'static` and `Fut: Future<Output = ControlFlow<()>> + Send + 'static` (`crates/opencode-kit/src/async_task.rs:401-406`, Read lines 400–410 verbatim `T: Send + 'static`, `F: FnMut(T) -> Fut + Send + 'static`, `Fut: Future<Output = ControlFlow<()>> + Send + 'static`). Therefore `Server: Send + 'static` on native is compiler-enforced by existing code; moving owned `Server` clones into `NativeJob` structs inside `Mutex<VecDeque<...>>` shared with native worker OS threads compiles cleanly.

**Native HTTP call snippet — run synchronously on worker thread via `block_on_fast` (`[verified by source]`):**

Why `get_json_within_with` on native executes synchronously when polled: `http.rs:507-516` body on native is `let prepared = self.fetch_json_body_sync(path, timeout)?;` at line 513 (`#[cfg(not(target_arch = "wasm32"))]`) — there is **no `.await` anywhere on the native execution path** (`fetch_json_body_sync` `http.rs:483-485` → `exchange_with_limit_sync` → `exchange_get_singleflight_sync` `native.rs:46-76` → `exchange_once_sync` `native.rs:124` `call_idempotent` synchronous `ureq` call; `Enter::Wait` `native.rs:64` blocks thread on Condvar `slot.wait(timeout)` rather than suspending the future). Still, drive the future with `block_on_fast` (`async_task.rs:47`) instead of hand-polling once — robust even if implementation ever suspends:

Why `get_json_within_with` on native must not run on UI thread: `http.rs:507-516` body on native is `let prepared = self.fetch_json_body_sync(path, timeout)?;` at line 513 (`#[cfg(not(target_arch = "wasm32"))]`) — there is **no `.await` anywhere on the native execution path** (`fetch_json_body_sync` `http.rs:483-485` → `exchange_with_limit_sync` → `exchange_get_singleflight_sync` `native.rs:46-76` → `exchange_once_sync` `native.rs:124` `call_idempotent` synchronous `ureq` call; `Enter::Wait` `native.rs:64` blocks thread on Condvar `slot.wait(timeout)` rather than suspending the future). So on native it performs blocking socket I/O inline when first polled — run it only on our 4 worker OS threads driven by `block_on_fast` (`async_task.rs:47`, `pub fn block_on_fast<F: Future>(fut: F) -> F::Output` — **no `Send` and no `'static` bound on `F`** so futures borrowing local `&Server` and local `url` on worker stack compile cleanly; cached thread-local park/unpark waker at `async_task.rs:139-179` avoids per-call waker heap alloc). `block_on_fast` is `#[cfg(not(target_arch = "wasm32"))]` (`async_task.rs:46`) so it is ONLY named inside `#[cfg(not(target_arch = "wasm32"))]` functions below (`execute_native_job` and its small native helper). `classify_probe_answer` is imported from feature crate root (`opencode_feature_workspace_registry::classify_probe_answer` — `pub` re-export in `lib.rs` list in §2.8 below).

**Complete codec, URL, fallback & per-target HTTP execution helpers in `probe.rs` (every function below is called by worker loops / `run_work` — zero placeholder bodies, zero `dead_code`):**

```rust
// ---- Codec closures for Server::get_json_within_with (adapter-private pure byte parsers, zero stored strings) ----
fn decode_fs_list(bytes: &[u8]) -> Result<Option<usize>, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "invalid json".to_owned())?;
    if value.get("data").is_some_and(serde_json::Value::is_array) {
        return Ok(Some(1)); // data=[] empty dir ALSO returns Some(1) -> Available
    }
    Err("missing data array".to_owned())
}

fn decode_debug_location_dirs(bytes: &[u8]) -> Result<Vec<String>, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "invalid json".to_owned())?;
    let arr = value.as_array().ok_or_else(|| "not array".to_owned())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(dir) = item.get("directory").and_then(serde_json::Value::as_str)
            && !dir.is_empty()
        {
            out.push(dir.to_owned());
        }
    }
    Ok(out)
}

fn fs_list_url(l: &str, exact_directory: &str) -> String {
    format!(
        "/api/fs/list?location%5Bdirectory%5D={}&path={}",
        opencode_search::query::percent_encode(l),
        opencode_search::query::percent_encode(exact_directory),
    )
}

// Fallback builders: emit fieldless ProbeAnswer / empty LResolved only (no WireError, no URL/path retained).
fn fallback_for_item(item: &ProbeItem, fail: ProbeFailKind) -> ProbeCompletion {
    match item {
        ProbeItem::FetchL { batch_epoch, .. } => ProbeCompletion::LResolved {
            batch_epoch: *batch_epoch,
            directories: Vec::new(),
        },
        ProbeItem::Row { tag, key, .. } => ProbeCompletion::Row {
            tag: tag.clone(),
            key: key.clone(),
            answer: ProbeAnswer::Inconclusive(fail),
        },
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn fallback_for_job(kind: &JobKind, fail: ProbeFailKind) -> ProbeCompletion {
    match kind {
        JobKind::FetchL { batch_epoch, .. } => ProbeCompletion::LResolved {
            batch_epoch: *batch_epoch,
            directories: Vec::new(),
        },
        JobKind::Row { tag, key, .. } => ProbeCompletion::Row {
            tag: tag.clone(),
            key: key.clone(),
            answer: ProbeAnswer::Inconclusive(fail),
        },
    }
}

// Native execution on our worker OS thread (Server borrowed by reference from QueuedJob; never cloned per HTTP call):
#[cfg(not(target_arch = "wasm32"))]
fn execute_native_job(job: &QueuedJob) -> ProbeCompletion {
    match &job.kind {
        JobKind::FetchL { server, batch_epoch } => {
            let res = opencode_kit::async_task::block_on_fast(server.get_json_within_with(
                "/api/debug/location",
                std::time::Duration::from_secs(10),
                decode_debug_location_dirs,
            ));
            match res {
                Ok(dirs) => ProbeCompletion::LResolved {
                    batch_epoch: *batch_epoch,
                    directories: dirs,
                },
                Err(_) => ProbeCompletion::LResolved {
                    batch_epoch: *batch_epoch,
                    directories: Vec::new(),
                },
            }
        }
        JobKind::Row { server, l, tag, key, directory } => {
            let url = fs_list_url(l, directory);
            let res = opencode_kit::async_task::block_on_fast(server.get_json_within_with(
                &url,
                std::time::Duration::from_secs(10),
                decode_fs_list,
            ));
            let answer = opencode_feature_workspace_registry::classify_probe_answer(res);
            ProbeCompletion::Row {
                tag: tag.clone(),
                key: key.clone(),
                answer,
            }
        }
    }
}

// Wasm execution on cooperative lane (browser fetch non-blocking; borrows &QueuedJob across .await inside lane stack frame):
#[cfg(target_arch = "wasm32")]
async fn execute_wasm_job(job: &QueuedJob) -> ProbeCompletion {
    match &job.kind {
        JobKind::FetchL { server, batch_epoch } => {
            let res = server
                .get_json_within_with(
                    "/api/debug/location",
                    std::time::Duration::from_secs(10),
                    decode_debug_location_dirs,
                )
                .await;
            match res {
                Ok(dirs) => ProbeCompletion::LResolved {
                    batch_epoch: *batch_epoch,
                    directories: dirs,
                },
                Err(_) => ProbeCompletion::LResolved {
                    batch_epoch: *batch_epoch,
                    directories: Vec::new(),
                },
            }
        }
        JobKind::Row { server, l, tag, key, directory } => {
            let url = fs_list_url(l, directory);
            let res = server
                .get_json_within_with(
                    &url,
                    std::time::Duration::from_secs(10),
                    decode_fs_list,
                )
                .await;
            let answer = opencode_feature_workspace_registry::classify_probe_answer(res);
            ProbeCompletion::Row {
                tag: tag.clone(),
                key: key.clone(),
                answer,
            }
        }
    }
}
```
- Optional wasm hard-abort wrapper variant (`#[cfg(target_arch = "wasm32")]`) — planner may substitute inside `execute_wasm_job` around each `get_json_within_with` future (returned tuple `(value, aborted)` per `crates/ureq-web/src/abort.rs:99`, destructured `let (res, _aborted) = ...` like `worker.rs:389`):
  ```rust
  // Example for Row inside execute_wasm_job when optional abort hardening is enabled:
  let tag = format!("ws-registry-probe:{}:", job.epoch); // adapter pool queue epoch (numbers only — never path/URL)
  let fut = server.get_json_within_with(&url, std::time::Duration::from_secs(10), decode_fs_list);
  let (res, _aborted) = ureq_web::with_abort_tag_async(&tag, fut).await;
  ```
  Tag prefix `ws-registry-probe:{job.epoch}:` matches the `abort_tag_prefix(&format!("ws-registry-probe:{old_epoch}:"))` prefix built in `run_work` step 3 (`QueuedJob.epoch` = adapter pool queue epoch snapshotted from `epoch_atomic` at enqueue) — so old pool epoch fetches are aborted precisely on `CancelQueued`/`Disabled`. Omitting the wrapper keeps full logical correctness via `ProbeTag` discard.
- URL literal `"/api/debug/location"` matches `debug.ts:44` `"/api/debug/location"` verbatim. Path segments `"/api/fs/list?location%5Bdirectory%5D="` and `"&path="` match `fs.rs:53` route `/api/fs/list` and `location.ts`/`server/location.ts` `location[directory]` query key (`location%5Bdirectory%5D` is `location[directory]` percent-encoded — `[` = `%5B`, `]` = `%5D`). Both `l` and `exact_directory` encoded with `opencode_search::query::percent_encode` (`opencode-search` direct dep `apps/desktop/Cargo.toml:96`).

**Adapter `PROBE_POOL` slot & `PoolShared` shape (private to `probe.rs`):**

```rust
// In apps/desktop/src/workspace/registry/probe.rs (adapter-private types — Server NEVER leaves this file):
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use opencode_kernel::Slot;
use opencode_kit::client::Server;
use opencode_feature_workspace_registry::{
    ProbeAnswer, ProbeBatch, ProbeCompletion, ProbeControl, ProbeFailKind, ProbeItem, ProbeTag,
};

pub(super) static PROBE_POOL: Slot<ProbePoolSlot> = Slot::new();

pub(super) struct ProbePoolSlot {
    inner: RefCell<Option<Arc<PoolShared>>>, // UI-thread-only slot access; workers get Arc<PoolShared> directly
}
```
(Note `Slot<T>` in `StateSlots` requires `T: 'static` only — `ProbePoolSlot` with `RefCell` works because `slots.try_untracked` never requires `T: Send` — `slots.rs:395` `pub fn try_untracked<T: 'static>` Read-verified; `slots.rs:394` doc "returns `None` without recording any read when absent". `Arc<PoolShared>` inside is shared with native threads via `inner.borrow().clone()` on UI thread in `run_work`/`drain_done`/`close_window` — `RefCell` borrow never leaves UI thread! Use `std::sync::Condvar` and `std::task::Waker` by full path in struct fields below so no target-conditional `use` line can ever be an unused import on one target.)

Internal `PoolShared` (cross-target struct with `#[cfg]` fields — `PoolShared` stays in adapter crate so holding `Server` inside `QueuedJob` is fine). **Single source of truth for pool `enabled` and queue `epoch` is `enabled_atomic` and `epoch_atomic` (never duplicated inside `PoolQueueState` where the two copies could drift):**

```rust
struct QueuedJob {
    epoch: u64, // pool queue epoch snapshotted from epoch_atomic at enqueue time
    kind: JobKind,
}

enum JobKind {
    FetchL { server: Server, batch_epoch: u64 },
    Row { server: Server, l: String, tag: ProbeTag, key: String, directory: String },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WorkersState { Unstarted, Running, Failed, Closed }

struct PoolQueueState {
    queue: VecDeque<QueuedJob>,
    done: Vec<ProbeCompletion>,
    workers: WorkersState,
    #[cfg(target_arch = "wasm32")]
    lane_wakers: [Option<std::task::Waker>; 4],
}

struct PoolShared {
    state: Mutex<PoolQueueState>,
    #[cfg(not(target_arch = "wasm32"))]
    cv: std::sync::Condvar,
    enabled_atomic: AtomicBool,
    epoch_atomic: AtomicU64,
    waker: Option<rune::Waker>,
}
```
`PoolShared` is `Send + Sync` on native: all fields (`Mutex<PoolQueueState>` with `Server`/`String`/`ProbeTag` all `Send`; `std::sync::Condvar`; `AtomicBool`/`AtomicU64`; `Option<rune::Waker>` where `rune::Waker = Arc<dyn Fn() + Send + Sync>`) are `Send + Sync`. On wasm all accesses are on the single browser thread via `Mutex` (never held across `.await`). Order of updates on mode-off/cancel in `run_work`: while holding `state` lock store `epoch_atomic` (and `enabled_atomic`) **first**, then mutate `queue`/`workers` (or atomics then queue — worker pop under lock checks `workers == Closed` and reads atomics for item validity, and pre-HTTP check reads atomics again outside lock — either order is safe because workers never block on `cv` while checking atomics without predicate loop recheck; standard rule: write shared state under lock, release lock, THEN `cv.notify_all()`). Initial atomics on construction: `enabled_atomic: AtomicBool::new(false)` and `epoch_atomic: AtomicU64::new(1)` (`run_work` sets `enabled_atomic` true on first `Enabled` work before enqueueing items).

**Adapter `run_work(app: &App, batch: ProbeBatch)` flow (`&App` — called from `WorkspaceRegistryHost::run_probe_work(&self, ...)` on `App`):**

Pool queue epoch (`PoolQueueState.epoch` / `epoch_atomic` / `QueuedJob.epoch`) is **adapter-owned only** and bumped ONLY on `ProbeControl::CancelQueued` or `ProbeControl::Disabled` — it is completely decoupled from feature `ProbeTag.batch_epoch` (so a single-row add's `Enabled` batch never cancels other queued jobs of the current pool epoch). Feature `ProbeTag.batch_epoch` lives purely inside `ProbeTag`/`ProbeCompletion` for logical tag matching.

1. Guard live source and compute desired pool enabled flag:
   - If `!app.live()` (`App::live` inherent `app.rs:592`): return immediately (fixture/Story — never touch pool or spawn threads or network).
   - `let pool_enabled = batch.control != ProbeControl::Disabled && registry_mode(app);` (`registry_mode(app)` `registry.rs:42-44` checks `NavMode::Registry` without `registry_mut` — `AppEnv::waker` import or call `opencode_kernel::AppEnv::waker(app)` explicitly so inherent method resolution unambiguous).
2. Obtain or lazily create `Arc<PoolShared>` from `PROBE_POOL` slot via `app.kernel.slots.try_untracked(&PROBE_POOL)` (`slots.rs:395` non-panicking `Option` read, zero `Tracked` subscription — `let Some(slot) = app.kernel.slots.try_untracked(&PROBE_POOL) else { return; };`):
   - Clone or create `Arc<PoolShared>` inside one `RefCell` block on `slot.inner` (never touching `pool.state` lock here):
     `let pool: Option<Arc<PoolShared>> = { let mut inner = slot.inner.borrow_mut(); if inner.is_none() { *inner = Some(Arc::new(PoolShared { state: Mutex::new(PoolQueueState { queue: VecDeque::new(), done: Vec::new(), workers: WorkersState::Unstarted, #[cfg(target_arch = "wasm32")] lane_wakers: [None, None, None, None] }), #[cfg(not(target_arch = "wasm32"))] cv: std::sync::Condvar::new(), enabled_atomic: AtomicBool::new(false), epoch_atomic: AtomicU64::new(1), waker: opencode_kernel::AppEnv::waker(app) })); } inner.as_ref().map(Arc::clone) };`
     then `let Some(pool) = pool else { return; };` (`RefCell` guard dropped at end of block — only `Arc<PoolShared>` escapes to threads.)
3. Apply `batch.control` under short `pool.state` lock returning tuple, then drop lock:
   `let (cur_epoch, initial_workers, need_spawn, cancelled_old_epoch) = { let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner); if state.workers == WorkersState::Closed { return; } ... };` where inside the block FIRST declare `let prev_epoch = pool.epoch_atomic.load(Ordering::Acquire); let mut old_epoch_out: Option<u64> = None;` before `match batch.control`:
   - `let prev_epoch = pool.epoch_atomic.load(Ordering::Acquire);`
   - `match batch.control`:
     - `ProbeControl::Enabled` → `pool.enabled_atomic.store(pool_enabled, Ordering::Release);` (`old_epoch_out = None`).
     - `ProbeControl::CancelQueued` → bump `let next_epoch = prev_epoch.wrapping_add(1).max(1); pool.epoch_atomic.store(next_epoch, Ordering::Release);` `pool.enabled_atomic.store(pool_enabled, Ordering::Release);` `state.queue.clear(); if state.queue.capacity() > 64 { state.queue.shrink_to(16); }` (`old_epoch_out = Some(prev_epoch)`).
     - `ProbeControl::Disabled` → bump `epoch_atomic` same way, `pool.enabled_atomic.store(false, Ordering::Release);` `state.queue.clear();` (`old_epoch_out = Some(prev_epoch)`).
   - `let cur_epoch = pool.epoch_atomic.load(Ordering::Acquire);` `let initial_workers = state.workers;` `let need_spawn = pool_enabled && !batch.items.is_empty() && initial_workers == WorkersState::Unstarted;` `if need_spawn { state.workers = WorkersState::Running; }` then tuple `(cur_epoch, initial_workers, need_spawn, old_epoch_out)` returned from block (guard dropped at block end).
   - Outside lock on wasm optional hard-abort (`#[cfg(target_arch = "wasm32")]`): `if let Some(old_epoch) = cancelled_old_epoch { let _aborted_count = ureq_web::abort_tag_prefix(&format!("ws-registry-probe:{old_epoch}:")); }` — aborts browser fetches of old pool epoch (`old_epoch` is previous adapter pool queue epoch; optional wrapper in `execute_wasm_job` tags fetches with `format!("ws-registry-probe:{}:", job.epoch)` where `job.epoch` is `QueuedJob.epoch` — exact prefix match!). Also on native no socket abort exists — bumped `epoch_atomic` makes workers skip unstarted jobs pre-HTTP.
   - Right after wasm optional abort block and BEFORE the `initial_workers` match: `if !pool_enabled { return; }` (`Disabled`/mode-off never spawns workers and never emits fallback completions — adapter `queue` already cleared and `enabled_atomic` false; feature mode-off already invalidated machine `in_flight` so no completion needed). Then handle `initial_workers` exhaustively:
     - `WorkersState::Closed` → already returned above.
     - `WorkersState::Failed` (already failed earlier): build `let fb: Vec<ProbeCompletion> = batch.items.iter().map(|item| fallback_for_item(item, ProbeFailKind::Other)).collect();` push into `done` under short lock, call `wake_pool(&pool)` and window `waker` once outside lock, `return;` — never spawn replacement threads (thread count ever created per window is hard-capped at ≤4).
     - `WorkersState::Unstarted` with `need_spawn == false` (only when `!pool_enabled` or `batch.items.is_empty()`): if `!pool_enabled` return immediately (`Disabled` already cleared queue and set `enabled_atomic` false; feature mode-off invalidated machine `in_flight` so no completion needed). If `pool_enabled && batch.items.is_empty()` (pure `Enabled` wake/control batch with no items) return after `wake_pool(&pool)`. Otherwise (`need_spawn == true`) fall through to spawn below.
     - `WorkersState::Running` → workers/lanes already running (`need_spawn` false) → proceed straight to step 5.
4. Spawn workers once when `need_spawn` (outside `pool.state` lock; `queue` has no new jobs yet because step 5 enqueues only after spawn outcome is known — **note:** if pool had pre-existing jobs in `queue` while `Unstarted`, that cannot happen because jobs are only enqueued in step 5 after first spawn succeeds; assert invariant by construction):
   - Native (`#[cfg(not(target_arch = "wasm32"))]`): `let spawn_ok = spawn_native_workers(&pool);` (spawns exactly 4 OS threads; on partial failure sets `workers = Closed`, `cv.notify_all()` so partial threads exit, returns `false`).
   - Wasm (`#[cfg(target_arch = "wasm32")]`): `spawn_wasm_lanes(&pool); let spawn_ok = true;` (`fn spawn_wasm_lanes(pool: &Arc<PoolShared>)` below spawns exactly 4 `wasm_bindgen_futures::spawn_local` lanes via `wasm_lane_loop(Arc::clone(pool), lane_idx)` for `lane_idx` in `0..4usize` — infallible).
   - If `!spawn_ok`: lock `pool.state`, set `state.workers = WorkersState::Failed`, collect `let fb: Vec<ProbeCompletion> = batch.items.iter().map(|item| fallback_for_item(item, ProbeFailKind::Other)).collect();` and extend `state.done` under same or next short lock, drop lock, call `wake_pool(&pool)` and window `waker` once outside lock, `return;` (`WorkersState` stays `Failed` permanently for window → never retries spawning extra threads).
5. Enqueue items / resolve clients (`pool_enabled` true, workers `Running`):
   - Resolve `Server` for `batch.items` **outside pool lock** by consuming `batch.items` (`for item in batch.items { match item { ... } }`) into local vectors `prepared_jobs: Vec<JobKind>` and `immediate_completions: Vec<ProbeCompletion>` via explicit `match item` on `ProbeItem` variants (fields moved once into branch — zero clones of `tag`/`key`/`l` needed):
     - `ProbeItem::FetchL { server: server_key, batch_epoch }` → `match probe_client(app, &server_key)`: `Some(server)` → `prepared_jobs.push(JobKind::FetchL { server, batch_epoch });`; `None` → `immediate_completions.push(ProbeCompletion::LResolved { batch_epoch, directories: Vec::new() });`.
     - `ProbeItem::Row { server: server_key, l, tag, key, directory }` → `match probe_client(app, &server_key)`: `Some(server)` → `prepared_jobs.push(JobKind::Row { server, l, tag, key, directory });`; `None` → `immediate_completions.push(ProbeCompletion::Row { tag, key, answer: ProbeAnswer::Inconclusive(ProbeFailKind::Transport) });` (moves `tag` and `key` once in either branch, zero clones; `fallback_for_item` is used in the two `Failed` fallback branches in step 4 so it has live callers and zero `dead_code`).
   - Lock `pool.state` once: push all `prepared_jobs` into `state.queue` stamped with `epoch: cur_epoch` (`for kind in prepared_jobs { state.queue.push_back(QueuedJob { epoch: cur_epoch, kind }); }` — `cur_epoch` is adapter pool queue epoch from step 3, NOT feature `batch_epoch`!), and push `immediate_completions` into `state.done` (`for c in immediate_completions { state.done.push(c); }`), record `let had_immediate = !immediate_completions.is_empty();` **before** moving `immediate_completions` in loop. Drop lock at block end.
   - Call `wake_pool(&pool)` outside lock (always safe to wake parked workers/lanes — predicate loop handles spurious/no-op wakes) and if `had_immediate` and `pool.waker` is `Some(w)` call `w()` outside lock. Native workers/lanes also call `waker()` on every completed HTTP job via `ProbeDeliveryGuard` (P-10 no-starvation).

**Small cross-target pool wake helper (`wake_pool`), `drain_done` and `close_window` (exact targets of `registry.rs` delegations and `add_close`):**

```rust
// Cross-target wake of sleeping pool workers (called by run_work, close_window, and spawn-failure paths):
fn wake_pool(pool: &PoolShared) {
    #[cfg(not(target_arch = "wasm32"))]
    pool.cv.notify_all();

    #[cfg(target_arch = "wasm32")]
    {
        let wakers = {
            let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner);
            std::mem::replace(&mut state.lane_wakers, [None, None, None, None])
        };
        for w in wakers.into_iter().flatten() {
            w.wake();
        }
    }
}

// Target of WorkspaceRegistryHost::drain_probe_completions(&self) -> Vec<ProbeCompletion>:
pub(super) fn drain_done(app: &App) -> Vec<ProbeCompletion> {
    let Some(slot) = app.kernel.slots.try_untracked(&PROBE_POOL) else {
        return Vec::new();
    };
    let pool_opt = slot.inner.borrow().clone();
    let Some(pool) = pool_opt else {
        return Vec::new();
    };
    let out = {
        let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut state.done) // std::mem::take leaves fresh capacity-0 Vec -> zero retained peak capacity
    };
    out
}

// Target of KernelBuilder::add_close("workspace_registry.close", probe::close_window) -> CloseFn<App> = fn(&mut App):
pub(super) fn close_window(s: &mut App) {
    let pool_opt = {
        let Some(slot) = s.kernel.slots.try_untracked(&PROBE_POOL) else {
            return;
        };
        let mut inner = slot.inner.borrow_mut();
        inner.take() // take Arc out of slot and set slot None atomically on UI thread
    };
    let Some(pool) = pool_opt else {
        return;
    };
    {
        let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.workers = WorkersState::Closed;
        state.queue.clear();
        pool.epoch_atomic.store(
            pool.epoch_atomic.load(Ordering::Acquire).wrapping_add(1).max(1),
            Ordering::Release,
        );
        pool.enabled_atomic.store(false, Ordering::Release);
    } // lock dropped before notify/wake
    wake_pool(&pool);
}
```
(`close_window` `s` binding: parameter named `s: &mut App` doesn't use `&mut s` fields beyond reading — no unused mut warning because parameter binding `s` itself is not declared `mut`, only type `&mut App` — clean. `inner.take()` takes `Option<Arc<PoolShared>>` out leaving `None` so closing window can never re-submit to closed pool even if a late `run_work` ran before teardown completed — `run_work` step 3 also returns early on `workers == Closed`.)

**Native K=4 resident thread spawn & worker loop (`#[cfg(not(target_arch = "wasm32"))]`):**

Stack size constant following `session/pages/worker/pool.rs:13-19` exact convention (`2 MiB` debug / `1 MiB` release — comment there explicitly cites `ureq + rustls` headroom):
```rust
#[cfg(debug_assertions)]
const PROBE_WORKER_STACK_BYTES: usize = 2 * 1024 * 1024;
#[cfg(not(debug_assertions))]
const PROBE_WORKER_STACK_BYTES: usize = 1024 * 1024;
```

```rust
// Spawn exactly 4 OS threads ONCE per window (never per row, never per reconnect):
#[cfg(not(target_arch = "wasm32"))]
fn spawn_native_workers(pool: &Arc<PoolShared>) -> bool {
    let mut handles = Vec::with_capacity(4);
    for i in 0..4usize {
        let thread_pool = Arc::clone(pool);
        let spawn_res = std::thread::Builder::new()
            .name(format!("ws-registry-probe-{i}"))
            .stack_size(PROBE_WORKER_STACK_BYTES)
            .spawn(move || native_worker_loop(thread_pool));
        match spawn_res {
            Ok(handle) => handles.push(handle), // dropped after loop -> threads detached, owned lifecycle via PoolShared Closed
            Err(_) => {
                // Shut down any partially spawned threads before returning failure (queue is still empty here).
                {
                    let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner);
                    state.workers = WorkersState::Closed;
                }
                pool.cv.notify_all();
                drop(handles);
                return false;
            }
        }
    }
    drop(handles); // detach all 4 JoinHandles; `add_close` Closed flag ends them on window close
    true
}
```
(Note `spawn_native_workers` is called only when `workers` transitioned out of `Unstarted` so at most one 4-thread spawn pass ever runs per window; `Failed` never retries spawning new threads automatically — keeps hard upper bound of 4 threads ever created per window even under spawn errors! On `Failed` with 0 spawned threads (partial spawn set `Closed` and those threads exited immediately) subsequent `run_work` calls take the `workers == Failed` branch pushing immediate `Inconclusive` completions without starting new threads or blocking UI.)

**Native worker loop with untimed `Condvar` predicate wait + per-job `catch_unwind` + RAII delivery guard:**

Precedents (`[verified by source]` Read):
- `pool.rs:334-384` (`let picked = { let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner); loop { ... } };` outer scoped lock + inner predicate `loop` and reassigning `state = ...` guard on wait — exact lock-guard ownership pattern).
- `pool.rs:388-396` per-job `catch_unwind(AssertUnwindSafe(|| { ... }))` so a fault in one fetch never kills a resident pool thread.
- `features/files/src/ops.rs:41-58` `DirBatchGuard` RAII `Drop` delivering `pending` completion and calling `waker` on drop so panic/early exit never wedges loading state.

```rust
// Adapter probe.rs — #[cfg(not(target_arch = "wasm32"))]
struct ProbeDeliveryGuard {
    pool: Arc<PoolShared>,
    pending: Option<ProbeCompletion>,
}

impl Drop for ProbeDeliveryGuard {
    fn drop(&mut self) {
        let Some(completion) = self.pending.take() else { return; };
        {
            let mut state = self.pool.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.done.push(completion);
            if state.done.capacity() > 64 && state.done.is_empty() {
                state.done.shrink_to(8);
            }
        } // lock guard dropped before calling waker
        if let Some(w) = &self.pool.waker {
            w();
        }
    }
}
```
(Note `if state.done.capacity() > 64 && state.done.is_empty()` inside lock is harmless tiny check — `shrink_to` on `Vec` while empty shrinks outside any `&State` borrow; fine. Or do shrink in `drain_done` after `std::mem::take` — cleaner: in `drain_done` do `if state.done.capacity() > 64 { state.done.shrink_to(8); }` right after `let out = std::mem::take(&mut state.done);` because after `std::mem::take` `state.done` is a fresh 0-capacity Vec anyway! Actually `std::mem::take` replaces with `Vec::new()` capacity 0 automatically — **so `done` never retains peak capacity at all** — `std::mem::take` is inherently zero-retention! Mention that: `done` uses `std::mem::take` on drain → capacity always resets to 0, zero hysteresis code needed on `done`. Only `queue` `VecDeque` may retain capacity on `clear()` → `shrink_to` on `queue` after `clear` when `capacity() > 64`.)

Native worker loop (untyped names exact):
```rust
#[cfg(not(target_arch = "wasm32"))]
fn native_worker_loop(pool: Arc<PoolShared>) {
    loop {
        let job: Option<QueuedJob> = {
            let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if state.workers != WorkersState::Running {
                    break None;
                }
                if let Some(item) = state.queue.pop_front() {
                    if pool.enabled_atomic.load(Ordering::Acquire)
                        && item.epoch == pool.epoch_atomic.load(Ordering::Acquire)
                    {
                        break Some(item);
                    }
                    // Stale-epoch or disabled item: skip without HTTP, loop to check Closed/queue again.
                    continue;
                }
                // Queue empty and not closed: block on Condvar with NO timeout -> zero timer wakeups.
                state = pool
                    .cv
                    .wait(state)
                    .unwrap_or_else(|poison| poison.into_inner());
            }
        }; // MutexGuard dropped here before any HTTP or panic catch

        let Some(job) = job else {
            return; // Closed or pool shutting down
        };

        // Cooperative pre-HTTP re-check (narrows race with UI-thread mode-off/epoch bump):
        if !pool.enabled_atomic.load(Ordering::Acquire)
            || job.epoch != pool.epoch_atomic.load(Ordering::Acquire)
        {
            continue;
        }

        let mut guard = ProbeDeliveryGuard {
            pool: Arc::clone(&pool),
            pending: None,
        };
        let run_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            execute_native_job(&job)
        }));
        let completion = match run_result {
            Ok(c) => c,
            Err(_) => fallback_for_job(&job.kind, ProbeFailKind::Other), // fieldless Inconclusive(Other) / empty LResolved only
        };
        guard.pending = Some(completion);
        drop(guard); // delivers completion into pool.state.done + calls waker outside lock
    }
}
```
- `execute_native_job(&job)` (full implementation in §2.5 codec/execution block above) borrows `&QueuedJob` — `block_on_fast` has no `'static` bound on its `F: Future` parameter (`async_task.rs:47`), so passing `server` borrowed from `job.kind` and local `url` into `get_json_within_with(&self, &str, ...)` compiles cleanly on worker stack without cloning `Server` per HTTP call.
- `fallback_for_job(&job.kind, ProbeFailKind::Other)` (`#[cfg(not(target_arch = "wasm32"))]` private fn defined above) emits `Inconclusive(Other)` for `Row` and empty `LResolved` for `FetchL` — called here on `catch_unwind` `Err` branch so used on native and zero `dead_code`. `fallback_for_item` (non-`cfg` cross-target private fn) is called in `run_work`'s two `WorkersState::Failed` fallback branches — both helpers have live callers on the targets they compile for.
- **Shutdown path (`close_window` exact code in §2.5 helper block above):** `add_close("workspace_registry.close", probe::close_window)` runs `close_window` (takes pool `Arc` out of `PROBE_POOL` slot, sets `workers = Closed`, clears `queue`, bumps `epoch_atomic` and sets `enabled_atomic = false` under lock, then calls `wake_pool(&pool)`). native worker loop predicate explicitly checks `if state.workers != WorkersState::Running` (NOT only `== Closed`) — so BOTH `Closed` (window close) AND `Failed` (partial spawn failure followed by `run_work` setting `Failed`) terminate every worker thread with no parked-thread leak: parked threads wake from `cv.wait`/`notify_all` and exit before popping any job; any thread currently in ≤10s `ureq` HTTP finishes within its 10s `timeout_global` bound, loops top, sees `workers != Running` and exits thread — **zero leaked threads, zero timer-driven reaping, zero Condvar threads blocked forever after close**.

**Wasm32 K=4 cooperative lanes + `poll_fn` lane-waker wake (`#[cfg(target_arch = "wasm32"])`):**

Mechanism choice: **do not use `std::sync::Condvar` or `std::thread` on wasm32** (`Condvar::wait` would block browser main thread). Use a short `Mutex` lock per poll step + per-lane `Waker` slots inside `PoolQueueState.lane_wakers: [Option<Waker>; 4]` + `std::future::poll_fn` (used in workspace already at `crates/ureq-web/src/abort.rs:103` — Read at `abort.rs:103`).

- Spawn exactly 4 lanes once per window (`#[cfg(target_arch = "wasm32")] fn spawn_wasm_lanes(pool: &Arc<PoolShared>)` (code below returns `()` — `spawn_local` is infallible returning `()`); call `wasm_bindgen_futures::spawn_local(wasm_lane_loop(Arc::clone(pool), lane_idx))` for `lane_idx in 0..4` — signature `F: Future<Output = ()> + 'static` non-`Send` verified in `js-sys-0.3.106/src/futures/mod.rs:107-110` via re-export `wasm-bindgen-futures` `lib.rs:14`; `Arc<PoolShared>` moved into `'static` future — `PoolShared` fields are all `'static` owned types so future is `'static` whether or not `PoolShared` is `Send` on wasm!).
- Lane loop (async — never holds `MutexGuard` or `RefCell` borrow across `.await`):
```rust
#[cfg(target_arch = "wasm32")]
fn spawn_wasm_lanes(pool: &Arc<PoolShared>) {
    for lane_idx in 0..4usize {
        wasm_bindgen_futures::spawn_local(wasm_lane_loop(Arc::clone(pool), lane_idx));
    }
}

#[cfg(target_arch = "wasm32")]
async fn wasm_lane_loop(pool: Arc<PoolShared>, lane_idx: usize) {
    loop {
        // `poll_fn` closure locks and unlocks synchronously within one poll call -> no guard crosses await.
        let next: Option<QueuedJob> = std::future::poll_fn(|cx| {
            let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if state.workers != WorkersState::Running {
                    return std::task::Poll::Ready(None);
                }
                if let Some(item) = state.queue.pop_front() {
                    if pool.enabled_atomic.load(Ordering::Acquire)
                        && item.epoch == pool.epoch_atomic.load(Ordering::Acquire)
                    {
                        return std::task::Poll::Ready(Some(item));
                    }
                    continue;
                }
                // Queue empty: park this lane's waker in its dedicated slot (replaces old waker -> bounded 4 slots).
                state.lane_wakers[lane_idx] = Some(cx.waker().clone());
                return std::task::Poll::Pending;
            }
        })
        .await; // outer `pool` Arc borrow by poll_fn future ended here; lock was released each poll

        let Some(job) = next else {
            return; // Closed -> lane exits cleanly
        };
        if !pool.enabled_atomic.load(Ordering::Acquire)
            || job.epoch != pool.epoch_atomic.load(Ordering::Acquire)
        {
            continue;
        }
        let completion = execute_wasm_job(&job).await; // async -> browser fetch, non-blocking; full body in §2.5 helper block above
        {
            let mut state = pool.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.done.push(completion);
        } // lock dropped before waking window
        if let Some(w) = &pool.waker {
            w();
        }
    }
}
```
- Wake side on enqueue (`run_work` on wasm after enqueueing `QueuedJob`s under lock, and on `close`):
  - Under lock after pushing items, extract parked lane wakers without allocation via fixed-array swap:
    `let wakers = std::mem::replace(&mut state.lane_wakers, [None, None, None, None]);`
  - Drop `state` lock guard, THEN iterate `for w in wakers.into_iter().flatten() { w.wake(); }` — each woken lane is scheduled on browser microtask queue and re-polls `poll_fn`, re-checks predicate under lock, pops one job. **No lost wakeup:** if a lane was about to sleep (`poll_fn` stores `cx.waker().clone()` and returns `Pending` under the SAME `mutex` lock that `enqueue` locks to push job), then either:
    1. Lane stored waker before `enqueue` locked → `enqueue` sees that waker in `lane_wakers` and wakes it after push; or
    2. `enqueue` pushed and checked `lane_wakers` (slot was `None`) before lane locked → lane then locks, sees non-empty `queue` in predicate, returns `Poll::Ready(Some(job))` immediately without parking!
    Textbook event-driven parking-waker correctness — **zero timers, zero idle microtask spinning, zero idle CPU/battery, immediate wake on job arrival**.
- On `close` (wasm branch of `close_window`): set `workers = Closed`, `enabled` false, clear `queue` under lock, take `lane_wakers` via `std::mem::replace` to `[None; 4]` (`[None, None, None, None]`), drop lock, call `w.wake()` on all taken wakers → parked lanes wake immediately from `poll_fn`, see `Closed` → `Poll::Ready(None)` → lanes return and terminate (plus `abort_tag_prefix` optional hard-abort cancels any currently in-flight fetches on close/mode-off/reconnect so lanes don't linger awaiting dead server sockets).

**Wasm HTTP & optional hard abort via `ureq_web` — verified end-to-end chain (`[verified by source]`):**
- Plain `.await` on `server.get_json_within_with(...)` on wasm32 is non-blocking browser `fetch`: `http.rs:514` `fetch_json_body_boxed` (`http.rs:487-489`) → `exchange_with_limit_boxed` (`http.rs:266-272`) → `start_wasm_exchange` (`http.rs:276-280` `call_async()`) via `ureq_web` alias (`opencode-kit/src/lib.rs:5-6`). Timeout `Duration::from_secs(10)` passed to `dress_with_limit` `ureq-web` config `timeout_global` (`http.rs:617-621` `.timeout_global(Some(t))` — `ureq-web` enforces timeout via `AbortController` per `STACK.md:289` citing `ureq-web/src/lib.rs:558-568,639`).
- Optional hard-abort wrapper (`crates/ureq-web` — direct cfg dep `apps/desktop/Cargo.toml:167`, crate path `ureq_web`):
  - `pub async fn with_abort_tag_async<F: Future>(tag: &str, fut: F) -> (F::Output, bool)` (`crates/ureq-web/src/abort.rs:99-110`, Read — **returns tuple `(value, aborted)`**, NOT bare `F::Output`! Precedent destructure at `apps/desktop/src/session/pages/worker.rs:389-393` `let (fetched, tag_aborted) = { ... ureq_web::with_abort_tag_async(&tag, ...).await };` — `[verified by source]` Read).
  - Re-exports at `crates/ureq-web/src/lib.rs:26`: `pub use abort::{abort_tag, abort_tag_prefix, with_abort_tag_async};` (`rg` verified). `pub fn abort_tag_prefix(prefix: &str) -> usize` at `abort.rs:118-120` (Read — returns count aborted, `#[must_use]`? Plain `usize` return — assign `let _ = ureq_web::abort_tag_prefix(...);` to be safe against `let_underscore_must_use`/`unused_must_use`!). Note `let _ = expr;` on `usize` fine (`let_underscore_must_use` only fires on `#[must_use]` types; plain `usize` isn't `#[must_use]` — or `drop(ureq_web::abort_tag_prefix(...))`? `drop` on `usize` triggers clippy `drop_non_drop`? Clippy `drop_non_drop` is pedantic (not enabled here — workspace lints only listed specific ones — `drop_non_drop` not in workspace lints list read from `Cargo.toml`!). Still cleanest: bind `let _aborted_count = ureq_web::abort_tag_prefix(&prefix);` (`let _aborted_count` unused variable with leading underscore never warns — 100% clean).
  - Why tag wraps `Server` fetches: `with_abort_tag_async` uses `std::future::poll_fn` setting thread-local `ABORT_TAG` around each inner `fut` `poll` (`abort.rs:103-107` — Read) and clears it via `TagScopeGuard` when poll returns; `ureq-web`'s fetch start calls `abort::register_in_flight_abort(Some(&abort))` at `crates/ureq-web/src/lib.rs:615,638` (`rg` verified line numbers), which reads `ABORT_TAG` and records `AbortController` in `ACTIVE_ABORTS` (`abort.rs:67-94`, Read). And `Server`'s wasm `call_async` goes through `ureq_web` (`extern crate ureq_web as ureq` at `opencode-kit/src/lib.rs:5-6`). So calling:
    ```rust
    #[cfg(target_arch = "wasm32")]
    async fn fetch_with_tag(server: &Server, url: &str, tag: &str) -> (Result<Option<usize>, opencode_kit::wire_error::WireError>, bool) {
        let fut = server.get_json_within_with(url, std::time::Duration::from_secs(10), decode_fs_list);
        ureq_web::with_abort_tag_async(tag, fut).await
    }
    ```
    (for `FetchL` use a second tiny helper or generic `fetch_with_tag<T>`? Generic helper `async fn get_tagged<T: Default>(server: &Server, url: &str, tag: &str, decode: fn(&[u8]) -> Result<T, String>) -> (Result<T, WireError>, bool)` — `T: Default` bound matches `get_json_within_with` `T: Default` bound! One generic async helper inside `probe.rs` (adapter crate — monomorphizes for only 2 concrete types `Vec<String>` and `Option<usize>`, tiny) — `decode` passed as `fn` pointer implements `FnOnce` and is `'static` so future `'static` not needed inside lane `.await`.)
  - Tag value: `format!("ws-registry-probe:{}:", job.epoch)` — **only numeric pool queue epoch in tag** (never `dir_key` or `directory` or URL — all jobs of same pool queue epoch share prefix `ws-registry-probe:{epoch}:`). On `CancelQueued` / `Disabled` (`run_work` step 3 above), `run_work` bumps `epoch_atomic` under lock to a new epoch and calls `let _aborted_count = ureq_web::abort_tag_prefix(&format!("ws-registry-probe:{old_epoch}:"));` **outside `mutex` lock** using saved `old_epoch` → immediately aborts browser `AbortController`s of all in-flight old-epoch fetches, unblocking their lanes within microtasks instead of waiting for 10s HTTP timeout. Even without optional abort wrapper, logical `ProbeTag` guards guarantee stale completions are discarded — **abort wrapper is optional optimization for socket/lane release on wasm; correctness never depends on it** (`SUMMARY.md:112`).
  - Note `ureq-web` browser fetch cache (`RequestCache` feature enabled in `ureq-web/Cargo.toml` but no explicit `.cache(...)` found in `crates/ureq-web/src/lib.rs` by grep → browser default fetch cache mode). `/api/fs/list` returns no `ETag` and no `Cache-Control` (`[verified empirically on isolated v2.7.0]`), so browser HTTP cache has no validator/freshness lifetime to serve stale entries from — directory recreate on Web is still verified in Phase 12 Web gate (`ROADMAP.md:144`) (`[inferred — HIGH confidence on HTTP cache semantics; label Web recreate as covered by Phase 12 Web real-host check rather than proven here]`).

### 2.6 Concurrency Cap, Single-Flight & Queue/Memory Bounds (Avoiding Double Sources of Truth)

Reconciling the prompt's important question ("if concurrency cap is enforced ONLY in adapter worker queue, Story pure trace cannot observe cap 4 — reconcile"):
- **Two distinct bounds, each with ONE clear responsibility (no conflicting state):**
  1. **Pure machine `AvailabilityState` owns `in_flight` membership and row-batch `queued` order** — `in_flight.len() <= MAX_CONCURRENT_PROBES` (`4`) enforced in `promote` (`while state.in_flight.len() < MAX_CONCURRENT_PROBES`). Story pure trace directly observes `in_flight_count() == 4`, `StartProbe` counts `4` then `1` (`UI-SPEC.md` script 1 verified above). Machine `in_flight` releases slots ONLY on matching `Complete` (by `ProbeTag` equality) or `Tick` deadline expiry (`>= 12.0s`) or `BeginRound`/`Invalidate` reset.
  2. **Adapter pool owns physical worker count (`4` native threads / `4` wasm lanes, spawned once per window) and physical in-flight HTTP calls per worker (1 at a time)**. Adapter executes `ProbeItem`s in FIFO order from `queue` without its own row-cap state machine — it never reorders, never deduplicates differently from feature (feature already dedupes `queue`/`in_flight` by `dir_key`), and never spawns extra threads/lanes on reconnect or timeout.
- **Physical concurrency is structurally ≤4 ALWAYS (stronger than machine-only cap):**
  - Native: only **4 OS threads** exist for probes for the entire window lifetime. Each thread runs **one** synchronous `ureq` HTTP call at a time and cannot start its next call until the current `block_on_fast` returns (bounded by `timeout_global(10s)` at `http.rs:604`). Even if machine times out a logical slot at 12s or reconnect clears machine `in_flight` and emits 4 new `StartProbe` jobs immediately, those new jobs merely enter adapter `VecDeque` `queue` — **no new threads spawn**, so physical concurrent `ureq` requests from probes can **never exceed 4** (`SUMMARY.md:108` unbounded-pool overlap failure mode eliminated structurally).
  - Wasm32: only **4 lanes** exist. Each lane awaits **one** `fetch` at a time before pulling the next job. Even without optional `ureq_web` abort, active browser `fetch` count for probes is ≤4. With `ureq_web` `abort_tag_prefix` on epoch cancel, aborted old `fetch` rejects and its lane finishes pushing/discarding before pulling next → still ≤4 lanes and ≤4 live fetches (aborted controllers closed by browser).
- **Timeout + adapter-queue handoff bound (honest math):**
  - On native reconnect while 4 old HTTP calls are mid-socket, adapter `queue` is cleared on epoch bump and new round's ≤4 promoted row jobs enter empty `queue`. Worst case for a specific new job at back of a ≤4-item `queue`: up to 3 sibling new jobs get picked by 3 threads as they free (each ≤10s total from job start) and 1 job waits for the 4th oldest old socket to finish (≤10s) plus its own HTTP (≤10s) → pathological worst case from machine `StartProbe` to HTTP reply ≈ **≤20s** (10s wait behind an already-running old socket + 10s own HTTP). Machine `PROBE_LOGICAL_DEADLINE_SECS = 12.0` (>10s HTTP timeout) is still an appropriate **logical backstop** (`SUMMARY.md:111`) because: (a) on healthy/local responses measured here (`0.3–2 ms` loopback) and proxy `delayListMs = 150` (`PITFALLS.md:1738` — 150 ms, well below 12 s), all ≤4 jobs start immediately and complete in ~150 ms, so zero 12s timeouts occur and proxy request counts match exactly one round per visible row; (b) any worker genuinely blocked on a hung HTTP call is bounded by ureq's own `10s` `timeout_global` and returns `TimedOut` completion at ~10s < 12s, freeing machine slot cleanly through normal `Complete`; (c) in the pathological rare case where machine 12s `Tick` expires a job before adapter worker reaches it, `Tick` removes it from machine `in_flight` and settles row `Inconclusive(Timeout, last)`; if it later runs and completes, `Complete` finds `in_flight` empty or new `row_attempt` differs → discarded with zero state mutation. Physical threads still ≤4 throughout. (If planner wants to eliminate even that rare wasted late HTTP on machine-timeout, adapter `ProbeCompletion` discard is sufficient for correctness; physical cap and proxy first-load/reconnect checks are unaffected.)
- **Single-flight per row/round (`AVL-03`):**
  - Machine `in_flight` keyed by `dir_key` (`BTreeMap<String, Flight>`) + `queue` dedupe in `EnqueueRow` (`if state.queue.iter().any(...) return Vec::new()` and `state.in_flight.contains_key(&key)` check) + `BeginRound` builds fresh `queue` from deduped `visible` `(dir_key, directory)` pairs (driver dedupes `visible` via `BTreeSet` seen set before `BeginRound`). Same row can never be in both `in_flight` and `queue` (`EnqueueRow` checks both; `promote` pops from `queue` into `in_flight` and checks `!in_flight.contains_key` — skipped duplicate popped item dropped without `StartProbe`).
- **Memory bounds (`M-07` / `packages/desktop/AGENTS.md` cache rules):**
  - `machine.rows` pruned to current visible `dir_key`s on `AllVisible` `BeginRound` (`state.rows.retain`) and cleared on non-active scope switch / mode-off cleanup (`invalidate_scope_availability` clears `machine` `rows` too? If mode-off `Invalidate` only resets `Probing` rows and keeps `rows` map of settled `Available`/`Unavailable`, non-active scopes still hold small `rows` maps — per `M-07` (`PITFALLS.md:1096`) clear `rows` map on scope leave AND on mode-off disable so memory per scope resets to empty while mode off / non-active (`AVL-14` scope re-entry re-probes fresh anyway per `DC-17`). Add `pub(crate) fn clear_rows(&mut self)` on `AvailabilityState` (`self.rows.clear();`) called by `invalidate_scope_availability` on scope leave and mode-off — `machine` already empty in-flight/queue. Then non-active scope holds only tiny empty `ScopeAvailability` — zero cross-scope map accumulation across 20 server scopes!)
  - `machine.in_flight` ≤4 entries, `machine.queue` ≤ visible count (bounded by `doc.visible()` length; pruned on every round start).
  - Adapter `queue` holds at most unstarted jobs of current epoch (≤ visible count on first burst if machine emitted ≤4? Feature `promote` emits only ≤4 `StartProbe` at once for rows, plus ≤1 `FetchL` → adapter `queue` length after feature `in_flight` cap is **≤5** for current batch (`≤4` row `StartProbe` + `FetchL`), and even with prior-round worker execution overlap adapter `queue` stays ≤ ~5 because feature never emits more than `4 - in_flight` `StartProbe`s without matching `Complete`s!). So adapter `queue` is **naturally bounded to ≤ ~5 items** by the machine's own `in_flight` cap — far below 256! On `CancelQueued`/`Disabled` `queue.clear()` and `if state.queue.capacity() > 64 { state.queue.shrink_to(16); }` (standard `VecDeque::shrink_to` hygiene for burst spikes — `M-07` satisfied).
  - Adapter `done: Vec<ProbeCompletion>` drained via `std::mem::take` (`Vec::new()` left behind — capacity 0 retained automatically) and workers call `waker()` on every push so completions never sit un-drained on idle/covered windows. At most O(≤4 old in-flight + ≤5 queued) completions accumulate between drains — bounded tiny. `ProbeCompletion` carries `ProbeAnswer` (fieldless `Copy`) + `ProbeTag` + `dir_key`/`key` `String` (runtime only, dropped after step) — **zero `WireError`/`message`/`path` strings ever stored in `done`**.
  - `ScopeAvailability` `l` string one per active scope in `ReadyL`, `active_l` same string — bounded to 2 short strings for active scope; cleared on scope leave/mode-off. `BTreeMap` used in pure machine (no `HashMap` randomized iteration anywhere near effect generation — `UI-SPEC.md:565` satisfied).

### 2.7 `PROBE_WAKE_KEY` Uniqueness Proof & Wake Arm/Cancel Discipline (`AVL-03`/`AVL-14`, `m-4`)

- **Exact constant:**
  `pub(crate) const PROBE_WAKE_KEY: rune::WakeKey = rune::WakeKey::new(0x7773_7072_3030_3031);`
  (ASCII bytes decode to `"wspr0001"`: `0x77`=`w`, `0x73`=`s`, `0x70`=`p`, `0x72`=`r`, `0x30`=`0` ×4 — matches sibling feature naming `wsfr0001` and `wssr0001`; identical value to `UI-SPEC.md:406`.)
- **Grep verification executed this session (read-only):**
  - `rg -n '0x7773_7072_3030_3031|7773_7072|77737072' .` from `packages/desktop` → **0 matches** ("ZERO MATCHES (unused)").
  - `rg -n '0x7773_7072_3030_3031' .` from repo root → **0 matches repo-wide** ("WHOLE REPO: `0x7773_7072_3030_3031` unused").
  - Sibling / neighboring `WakeKey` literals confirmed distinct (`rg -n 'WakeKey::new'` across `packages/desktop` + `0x7773` scan):
    - `SESSION_FOCUS_WAKE_KEY = WakeKey::new(0x7773_6672_3030_3031)` (`features/workspace-registry/src/focus.rs:19`, `[verified by source]` via shell `rg` exact line — also `lib.rs:302` uses `SESSION_FOCUS_WAKE_KEY` Read-verified).
    - `SCROLL_RESTORE_WAKE_KEY = WakeKey::new(0x7773_7372_3030_3031)` (`features/workspace-registry/src/scroll.rs:268`, `[verified by source]` Read at `scroll.rs:268`).
    - Workspace prefixed keys (`WORKSPACE_MARKDOWN/HTML/DIFF/FILE`) are `0x7773_5f6d_645f_7370` etc. (third group `5f6d` etc. ≠ `7072`); `OUTBOX_WAKE_PREFIX` = `0x0500_0000_0000_0000` (`features/inbox/src/send_failed/outbox/wake.rs:11`); narrow dynamic keys start `0x0700_0800_...` (`features/narrow/src/lib.rs` `NEXT_NARROW_WAKE_KEY`). Dynamic hash-allocated keys (`cold-pack` `h.finish() | 1`, `NEXT_*` counters in `0x0700...`/`browser rpc` ranges) live outside `0x7773_7072_...` fixed namespace. `WakeKey::new` per Rune uses full `u64` key uniqueness.
- **Where wake effects are executed:** feature runtime `poll` (`after_stream`, real `tx`) translates pure `AvailabilityEffect::WakeAt(due)` → `tx.wake_at_key(PROBE_WAKE_KEY, due)` and `AvailabilityEffect::CancelWake` → `tx.cancel_wake(PROBE_WAKE_KEY)` — exact API signatures used by `scroll.rs:362,365` (`tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY)`, `tx.wake_at_key(SCROLL_RESTORE_WAKE_KEY, due)` — Read at `scroll.rs:361-366`) and `focus.rs:317,321` (`tx.wake_at_key(SESSION_FOCUS_WAKE_KEY, due)`, `tx.cancel_wake(SESSION_FOCUS_WAKE_KEY)` — shell `rg`).
- **Arm only when active work in flight, cancel when idle (`AVL-02` no idle polling timer):**
  - Pure `sync_wake_effect` computes `want = min(in_flight deadlines)` (`None` when `in_flight` empty) and only emits `WakeAt(due)` or `CancelWake` **when `want != state.armed_deadline`** (tracks `armed_deadline` inside pure `AvailabilityState` — note `armed_deadline` is plain `Option<f64>` bookkeeping of last emitted wake effect, used together with explicit `in_flight` state and wake effects, not an implicit mode encoding — machine behavior is driven by `in_flight` map contents and `Tick` events per `AGENTS.md`).
  - Therefore `PROBE_WAKE_KEY` is **armed ONLY while machine `in_flight` is non-empty** (deadline = earliest logical flight deadline `started + 12.0s`, strictly one-shot per armed deadline, never recurring `now + 12` every frame — `m-4`/`SUMMARY` sliding-deadline trap avoided because deadlines live in `Flight.deadline` fixed at promotion and are never rewritten on `Tick`).
  - Optional single one-shot `FetchL` lost-reply backstop (`FetchingL.deadline = now + 12.0` — also a fixed one-shot deadline, never re-armed while `L` unresolved): `PROBE_WAKE_KEY` may be shared with `FetchingL` deadline ONLY while either `in_flight` non-empty or `FetchingL` active — compute `want_due` in driver as `min(machine_min_deadline, fetching_l_deadline)` when `FetchingL` deadline present, emit single `WakeAt`/`CancelWake` from driver dedup so wake always points at earliest active one-shot backstop and is **cancelled immediately once both are empty** (especially on `LFailed` settle!). Simpler alternative avoiding dual-owner `armed_deadline` between `ScopeCycle` and `machine`: put `FetchingL` backstop deadline handling in driver with ONE `armed_probe_wake: Option<f64>` field on `ScopeAvailability` (`pub(crate) armed_probe_wake: Option<f64>`) owned ONLY by runtime driver — and have driver compute `desired_wake: Option<f64>` from `machine` (`min_flight_deadline()` pure read-only `pub fn earliest_deadline(&self) -> Option<f64>` on `AvailabilityState` — add tiny `pub` or `pub(crate)` method returning `self.armed_deadline` or computed min — since `machine.armed_deadline` already equals `want` after every `availability_step` call, expose `pub fn armed_deadline(&self) -> Option<f64> { self.armed_deadline }` read-only) and `FetchingL` `deadline`, then driver syncs `armed_probe_wake` → `tx.wake_at_key`/`tx.cancel_wake` whenever `desired_wake` changed from `armed_probe_wake`. **And filter out `WakeAt`/`CancelWake` effects from `machine` before Story/UI execution?** Story scripts only inspect `AvailabilityEffect` from `availability_step` directly (they WANT `WakeAt`/`CancelWake` in `fx` for `avl_fx_tag` `ev=` lines — script 4 `Tick` idle returns `[]` either way; script 1–3 summary strings count `StartProbe` or state booleans unaffected by `WakeAt`). Cleanest: keep `sync_wake_effect` inside pure `machine` exactly as coded above, and in runtime driver collect `WakeAt`/`CancelWake` from machine `fx` PLUS apply `FetchingL` one-shot deadline wake only when `machine` emitted no wake change and `FetchingL` newly armed (emit one `tx.wake_at_key(PROBE_WAKE_KEY, l_deadline)` on `FetchingL` creation if `in_flight` empty) and cancel `tx.cancel_wake(PROBE_WAKE_KEY)` on transition to `LFailed` when `in_flight` empty. Small, explicit, deterministic — document exact rule in plan so no double `cancel_wake`/`wake_at_key` fights within one frame.
  - Explicit `tx.cancel_wake(PROBE_WAKE_KEY)` also called directly in:
    - `lib.rs` `clear_disabled_state` (`lib.rs:241-306` — has `tx` at `:241`) on mode-off transition;
    - `lib.rs` `poll_host_steps` `scope_changed` branch (`lib.rs:383-434` — has `tx` from `poll_host_steps(host, tx)` at `:351`) on scope switch;
    - runtime driver on `LFailed` settle (if `in_flight` empty);
    - `add_close("workspace_registry.close", ...)` has no `tx` (`CloseFn<S> = fn(&mut S)` `scheduler/types.rs:48`) — window-close wake cleanup happens automatically with window teardown per `SUMMARY.md:162` ("窗口销毁自毁 keyed wakes"), plus `close_window` sets machine `Closed`/clears pool and `ScopeState` dropped on window close.

### 2.8 Current Post-Phase-7 Hook Points & `open` Predicate Wiring (Exact Line Numbers Verified This Session)

**CRITICAL for planner:** older research (`SUMMARY.md`, `PITFALLS.md`, `STACK.md`) cites pre-Phase-6/7 line numbers (`sessions.rs` 789 lines, `focus` in `state.rs`/`row_view.rs`, `flush_loads` at `sessions.rs:570`, `row_view.rs:157` `rendered_session_owner`). Phases 6 and 7 already refactored these files. Measured current line counts (`wc -l` this session): `actions.rs` **726**, `dialog.rs` 176, `focus.rs` **487**, `host.rs` 145, `lib.rs` 531, `model.rs` 407, `path.rs` 213, `project.rs` 57, `row_view.rs` **139**, `scroll.rs` 434, `session_cache.rs` **433**, `sessions.rs` **497**, `state.rs` **467**, `status.rs` 115, `time.rs` 42, `view.rs` **552**; adapter `workspace/registry.rs` **573**. Use ONLY the current line numbers below.

**`lib.rs` pipeline & module exports already present from Phase 7 (`[verified by source]` Read `lib.rs`):**
- `pub mod` declarations at `lib.rs:10-20` and `mod actions; mod scroll;` (`:22-23`) with `pub use scroll::{...}` at `:27`. Add `mod availability;` (after `mod actions;`, single-word module — matches `UI-SPEC.md:73,658` and `scroll.rs` precedent) and one `pub use availability::{...};` line re-exporting `KnownAvailability, RowAvailability, ProbeAnswer, ProbeFailKind, ProbeTag, AvailabilityState, AvailabilityEvent, AvailabilityEffect, ProbeBatch, ProbeControl, ProbeItem, ProbeCompletion, MAX_CONCURRENT_PROBES, availability_step, classify_probe_answer, seed_availability_for_fixture` (`PROBE_WAKE_KEY` stays `pub(crate)` used inside feature `lib.rs`/`availability.rs` — not needed externally; `UI-SPEC.md:406` declares it `pub(crate)`).
- `after_stream` **already exists** at `lib.rs:329-349` and is **already scheduled** in adapter `RegistryFeature::register` at `apps/desktop/src/workspace/registry.rs:565-571` (`DERIVE_TIMELINE`, `"workspace_registry.after_stream"`, closure `|s, now, tx| opencode_feature_workspace_registry::after_stream(s, now, tx)`, `.after_all(&["tick.stream", "jobs.poll"])` — Read `registry.rs:565-571`). **Zero scheduler topology changes needed** — no `.after` edges from any `INGEST_*` system added, `registry.rs` schedule block stays byte-identical.
- Current `after_stream` body (`lib.rs:329-349` Read): `registry_enabled` guard at `:330-335` (mode-off returns `false` after `pending_scroll_wake_cancel` check), `has_doc` guard at `:337` (`ss.phase.document().is_some()`), then `let mut changed = crate::sessions::flush_loads(host);` (`:344`), `sync_spelling` (`:346`), `scroll::drain` (`:347`).
- **Insert availability driver call at `lib.rs:344` BEFORE `sessions::flush_loads`:**
  `let mut changed = crate::availability::poll(host, now, tx);` then `changed |= crate::sessions::flush_loads(host);` (and keep subsequent `sync_spelling`/`scroll::drain` OR-combined via `changed |= ...`). Putting `availability::poll` first means availability flips applied from drained completions commit their slot touch before `flush_loads` reads `open_keys` in the **same** `after_stream` pass — so a newly `Unavailable` row is not session-loaded that frame and a newly recovered `open` row lazy-loads immediately (`AVL-09`/`AVL-12`). Inside `availability::poll` guard `host.is_live()` (or at call site `if host.is_live()` — put inside `availability::poll` first line `if !host.registry_enabled() || !host.is_live() { return false; }` so fixture/Story runs do zero probe work and never touch pool).
- Also `lib.rs` `has_doc` at `lib.rs:337` checks `ss.phase.document().is_some()` — for `after_stream` session loads that is fine, but `availability::poll` itself MUST check **strict `matches!(scope_state.phase, Phase::Ready(_))`** (because `Phase::document()` returns `Some` for `Booted` and `BootedDirty` too — `state.rs:28-33` verbatim: `Self::Waiting => None, Self::Booted(doc) | Self::BootedDirty(doc) | Self::Ready(doc) => Some(doc)` — Read at `state.rs:28-33`). Per `DC-17` probes start ONLY on `Phase::Ready` (persistent `Ready` reached at `lib.rs:110` `BootedDirty` promotion or `lib.rs:137` `Booted`/`Waiting` ready transition) and non-persistent `install`/hydrate (`lib.rs:64,76` construct `Phase::Ready` directly).

**Trigger lifecycle table (all `pub(crate)` helpers in `availability.rs` called from listed feature files — zero `dead_code`):**

| Trigger | Current hook location (`[verified by source]`) | Exact wiring & guards |
|---------|------------------------------------------------|------------------------|
| First `Phase::Ready` load per scope visit (`DC-17`, `AVL-01`) | `after_stream` (`lib.rs:344` → `availability::poll`) evaluating `ScopeState` in `state.rs:43` | `ScopeAvailability.cycle` starts at `ScopeCycle::Idle(RoundTarget::AllVisible)` from `Default`. In `poll`: when `registry_enabled()` && `is_live()` && `matches!(ss.phase, Phase::Ready(_))` and `let ScopeCycle::Idle(target) = sa.cycle`: transition to `ScopeCycle::FetchingL { generation, batch_epoch: fresh_epoch, target, deadline: now + 12.0 }` and send ONE `ProbeBatch { control: ProbeControl::Enabled, items: vec![ProbeItem::FetchL { server: host.active_server(), batch_epoch: fresh_epoch }] }` via `host.run_probe_work` outside `RefCell` borrow. Once-only per cycle (`cycle` moves out of `Idle` immediately — no per-frame re-dispatch). |
| Scope switch away & back (`DC-17` Option A re-entry re-probes once, `M-07` cross-scope cleanup) | `poll_host_steps` `scope_changed` block at `lib.rs:382-434` (currently bumps previous `generation` via `bump_generation(host, &previous)` at `:386`, clears previous `sessions` store at `:387-392`, cancels focus/scroll wakes at `:420-432` — Read `lib.rs:382-434`) | Inside existing `if scope_changed` block insert **one line** `crate::availability::on_scope_leave(host, tx);` (exact helper code in §2.4 block above — cancels `PROBE_WAKE_KEY` on `tx`, drains/discards current pool `done` completions, iterates all `ScopeState`s clearing each `ScopeAvailability` via `invalidate_scope_availability` (`machine` `Invalidate` + `clear_rows` + `cycle = Idle(AllVisible)` + `pending_single.clear()` + `active_l.clear()` — interior `RefCell` only, **zero extra `registry_mut` slot bump, zero storage I/O**), then sends `host.run_probe_work(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() })` so adapter drops unstarted old-scope queue jobs and bumps adapter queue epoch). On switch back, `hydrate_scope` (`lib.rs:435`) sees existing `ScopeState` reused (`lib.rs:79,89-91`) with fresh `Idle(AllVisible)` cycle from leave cleanup → next `after_stream` triggers fresh `FetchingL` → re-probes all visible once (`DC-17` A)! Also `hydrate_scope` `Phase::Booted` → `Phase::Ready` (`lib.rs:129-137` bumps `scope_state.generation` if `phase_tag == 1 && doc changed` at `:130`): `ProbeTag` carries `generation` so stale completions from before `Ready` generation bump fail tag equality anyway (`AVL-03`). |
| Stream reconnect (`AVL-02`, `AVL-06`, `SUMMARY.md:114`) | `incoming.rs:177` `Incoming::Reconnected =>` → `incoming.rs:215` `crate::registry::on_reconnected(s);` (**DO NOT EDIT `incoming.rs`**). Adapter `apps/desktop/src/workspace/registry.rs:257-262` `pub(crate) fn on_reconnected(s: &mut App)` (`if !registry_mode(s) { return; }` at `:258`, calls `opencode_feature_workspace_registry::session_reconnected(s)` at `:261`). Feature `sessions.rs:266-284` `pub fn session_reconnected(host: &mut dyn WorkspaceRegistryHost) -> bool` (Read `sessions.rs:266-284`): guard `!host.registry_enabled() || !host.registry().scopes.contains_key(&host.active_scope())` at `:267`, `let state = host.registry_mut();` at `:272`, `scope_state` at `:273`, `scope_state.generation` bumped at `:276`, `store.clear()` at `:280`, `store.server = Some(server)` `:281`, `store.reload = ReloadState::Pending` `:282` | In `sessions.rs` `session_reconnected`: inside the EXISTING `registry_mut` block (`:272-283`) add a call to pure `crate::availability::request_reconnect_round(&mut scope_state.availability.borrow_mut())` (exact `pub(crate) fn request_reconnect_round(sa: &mut ScopeAvailability)` signature defined in §2.4 above: calls `availability_step(&mut sa.machine, AvailabilityEvent::Invalidate)` which bumps machine internal tag epoch/clears `in_flight` & `queue` while keeping `machine.rows` settled priors via `settled_of(prior)`, and sets `sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible)` — leaving `Idle` so next `after_stream` `poll` starts fresh `FetchingL` with current `generation` and fresh `batch_epoch` minted by `sa.mint_batch_epoch()` — prior-known `last` carries through reconnect without collapse!). Also clear `machine` `rows`? Do NOT clear `rows` on reconnect — `AVL-06` prior-known carry needs `last` preserved during reconnect re-probe (`machine` `Invalidate` keeps `rows` settled priors and only `BeginRound` resets to `Probing` carrying `prior` — perfect!). Then `after_stream` (`lib.rs:344`) `availability::poll` sees `Idle` → `FetchingL` → `ReadyL` → `BeginRound` over **all `doc.visible()` keys including collapsed & previously unavailable rows** (`AVL-02`). Also update stale comments at `sessions.rs:264-265` and adapter `registry.rs:255-256` (both currently say `"without any availability probe"` — Read-verified at `sessions.rs:264-265` `/// reload of the active scope's expanded rows without any availability probe.` and `registry.rs:256` `/// schedules one full visible-table reload without any availability probe.` — replace wording to state reconnect schedules one availability re-probe over all visible rows and session reload over open rows only; `UI-SPEC.md:658` greps that both comments no longer contain `without any availability probe`). |
| Newly registered / restored row added once (`AVL-02`, `REG-06`, `DC-25` duplicate no-op) | **`actions.rs` `register_in`** at `actions.rs:96-130` (currently private `fn register_in`, called by `pub fn register` at `:15-18`; `model.rs` `register` returns `RegisterResult` `:220-267`: duplicate visible returns `changed: false` at `model.rs:232-235`, restore of removed sets `removed_at = None` and returns `changed: true` at `model.rs:237-241`, new insert returns `changed: true` at `:263-266` — all Read-verified). **`actions.rs` `add_folder_in`** at `actions.rs:260-284` (`pub(crate)`, picker `done` closure calls it at `actions.rs:383`; `doc.register` at `:267` and early `return false` when `!result.changed` at `:268-270`, `doc.set_expanded(&key, true)` at `:276`, `if changed { ... expanded_changed ... }` at `:279-282`). Grep verified **no other restore entry function** exists in feature `src/` (`rg -n 'fn restore'` matched only `focus.rs:71` helper `restored_target`). | Hook BOTH `register_in` and `add_folder_in` inside `actions.rs` (both are allowed files; `actions.rs` currently 726 lines — net additions below keep ≤ ~746 total, under 760 target): (a) in `register_in` replace `commit_candidate(host, scope, candidate);` (`:128`) with `let committed = commit_candidate(host, scope, candidate);` then `if committed { ... }` enqueue single row probe helper; `result` still returned at end (`RegisterResult` `changed` semantics unchanged). (b) in `add_folder_in` inside existing `if changed` block (`:279-282`) add same single-row helper call after `expanded_changed`. Helper **`crate::availability::request_added_row(host, scope, directory)`** — exact signature & implementation in §2.4 above (`pub(crate) fn request_added_row(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, directory: &str)`): early-return if `!host.registry_enabled() || !host.is_live()` or `key` empty (`key = directory_key(directory, host.host_platform())`, `directory` kept **untrimmed** for `path`); borrows `ss.availability.borrow_mut()` via `host.registry()` (interior `RefCell` — **zero `registry_mut` slot bump, zero storage write, zero HTTP/thread spawn on call stack**), leaves Story `Fixture` cycle untouched, dedupes `(key, directory.to_owned())` into `sa.pending_single`, and if `sa.cycle` is `ScopeCycle::LFailed` sets `sa.cycle = ScopeCycle::Idle(RoundTarget::SingleRows)`. All effect execution happens in next `after_stream` `poll`: when `sa.cycle` is `ReadyL` matching current `generation`, `poll` drains `sa.pending_single` into `AvailabilityEvent::EnqueueRow` events on `machine` (probing **just those added/restored rows once** without disturbing in-flight batch rows); when `sa.cycle` is `Idle(target)` it starts `FetchingL` with that `target` (a fresh `SingleRows` add after `LFailed` probes just the added rows; an initial `Idle(AllVisible)` first-load round naturally includes the newly added visible row once); when `FetchingL` is already in flight, `poll` merges `pending_single` into target rows on `LResolved` (`AllVisible` also re-reads fresh `doc.visible()` and dedupes by `dir_key` with a `BTreeSet` seen set). Machine `queue`/`in_flight` dedupe additionally guarantees single-flight per row. |
| Mode-off transition & steady off state (`AVL-14`, `DC-12`) | `lib.rs` `clear_disabled_state(host, tx)` at `lib.rs:241-306` (has `tx` — Read `lib.rs:241-306` in full: body performs zero `storage_read_json`/`storage_write_json` calls). Called from `poll_host_steps` `!host.registry_enabled()` branch at `lib.rs:352-358`: `if !host.registry().mode_enabled { return false; }` (`:353-355` — steady off frames return immediately without touching slot/storage/probes!), else `clear_disabled_state` then `mode_enabled = false` (`:356-357`). | Insert **one line** `crate::availability::on_mode_disabled_cleanup(host, tx);` at the **top** of `clear_disabled_state` body (`lib.rs:241-242` — exact helper code in §2.4 block above: cancels `PROBE_WAKE_KEY`, drains/discards pool `done`, resets each scope's `ScopeAvailability` via `invalidate_scope_availability` through interior `RefCell` with **zero `registry_mut` slot bumps and zero storage I/O**, then sends `host.run_probe_work(ProbeBatch { control: ProbeControl::Disabled, items: Vec::new() })` setting adapter pool `enabled_atomic` false and clearing unstarted adapter queue). Because it runs before `let state = host.registry_mut()` at `:252`, there is no overlapping `State` borrow or `RefCell` conflict with `clear_disabled_state`'s existing loop. Subsequent mode-off frames hit `poll_host_steps` `:353-355` early `return false` and `after_stream` `lib.rs:330-335` early return → **zero Registry storage reads/writes and zero probe dispatch while mode off**, and any late worker completions landing in adapter `done` are drained and discarded on next mode-on `poll` (all old `ProbeTag`s fail `Complete` match inside `step` because `in_flight` was cleared and `batch_epoch` bumped on next `BeginRound`/`mint_batch_epoch` — double protection). Workers' pre-HTTP `enabled_atomic` check (`epoch_atomic` bumped too) skips unstarted items before firing HTTP so proxy sees zero new `/api/fs/list` initiated while mode off (`PITFALLS.md:1744`, modulo native ≤4 already-inside-socket calls finishing within 10s timeout — honest boundary stated in §2.6). |
| Incremental `session.*` events, fold, `session_stamp`, Show more, Narrow resize (`AVL-02`, `M-03`) | `sessions.rs:130-262` `pub fn session_event` (Read `sessions.rs:130-262` — only mutates `SessionStore`/`dirty`/`row_index`, returns early if `!host.registry_enabled()` at `:131`); `expanded_changed` at `sessions.rs:57-127`; `set_scroll_top` at `actions.rs:40-57`; `view.rs` | **Zero calls to `availability` / `availability_step` / probe enqueue from any of these.** Code audit grep (`UI-SPEC.md:658`): `session_event` body (`sessions.rs:130-262`) and `view.rs` contain zero probe/availability enqueue calls (`view.rs` only reads `is_unavailable`/`row_open` for render). Narrow resize stays in same `ScopeState` with same `cycle` (`poll_host_steps` `scope_changed` false on width resize — `M-03` satisfied). |

**WR-05 reconnect session reload & `flush_loads` `open_keys` switch with exact `M-04` pairing (`sessions.rs:293-497`, Read in full this session):**
- Current `flush_loads` builds `(visible_set, expanded)` at `sessions.rs:300-319` with `if doc.expanded(&key) { expanded.insert(key); }` at `:314-316`, and file comment at `:297-299` explicitly says: `"Phase 6 keeps that load domain on expanded visible rows; Phase 8 will switch this seam to open/row_open."` — the seam was **left for us by name**.
- Switch local load-domain set from `expanded` to `open_keys` (keep name `open_keys` for clarity, update comment at `:298-299` to state load domain is now `open` (`row_open` = `expanded && !unavailable`)):
  - Build before borrowing `sessions` `RefCell` (already computed at `:300-319` outside `store` borrows — good, `SUMMARY.md:149` requirement): `open_keys: HashSet<String>` inserting `key` only when `s.registry().row_open` / `doc.expanded(&key) && !is_unavailable_on(ss, &key)` (`doc.expanded(&key) && !scope_state.availability.borrow().machine.row_forces_closed(&key)` — read `availability` once before loop into local snapshot `unavailable_keys: HashSet<String>` or compute inside loop borrowing `availability` `RefCell` per row — availability `RefCell` is NOT `sessions` `RefCell` so no nested `sessions` borrow conflict; simplest `let unavailable: BTreeSet<String>` collected from visible `dir_key`s where `machine.row_forces_closed` true, then `doc.expanded(&key) && !unavailable.contains(&key)` — zero repeated `RefCell` borrow!). Keep `visible_set: HashSet<String>` unchanged.
  - **`needs_work` predicates (`sessions.rs:331-352`) — exact M-04 pairings:**
    - `:331` `store.server.as_ref() != Some(&server)` — unchanged (scope/server invariant).
    - `:332` `matches!(store.reload, ReloadState::Pending)` — unchanged (`ReloadState` verbatim `Idle` / `Pending` at `session_cache.rs:45-49`, Read).
    - `:333-338` non-visible retention disjuncts (`store.entries.keys().any(|key| !visible_set.contains(key))`, `store.dirty.iter().any(...)`, `store.row_index.values().any(|entry| !visible_set.contains(&entry.dir))`) — **KEEP on `visible_set`** and keep repairs at `:365-383` on **`visible_set`** (`entries.retain`, `dirty.retain`, `row_index` retain + `dir_lru.retain` `:367`) — exact `visible_set` pairs preserved (`PITFALLS.md:1074`).
    - `:339-341` non-load-domain `Requested` cancellation disjunct `!expanded.contains(key)` → change to **`!open_keys.contains(key)`** ↔ repair loop at `:393-404` `collapsed` filter `!expanded.contains(*key)` → change BOTH to **`!open_keys.contains(...)`** (rename local list `non_open` or keep variable name — change both sides identically!). Repair `store.cancel_request(&key)` at `:402`: verified current `session_cache.rs:190-202` `cancel_request` (`pub(crate) fn cancel_request` — Read via shell lines 190–202) sets `entries` key to `RowLoad::Unloaded` if `rows.is_empty()` (`:198`) else `RowLoad::Loaded { stamp, rows }` (`:200`) and **does NOT insert into `self.dirty`** (post-Phase-6 behavior — older `PITFALLS.md:1072` warning about `cancel_request` re-inserting into `dirty` is **outdated** after `session_cache.rs` extraction; cite `session_cache.rs:190-202` as current truth).
    - `:342` `store.dirty.iter().any(|key| expanded.contains(key))` → change to `open_keys.contains(key)` ↔ dirty flush loop at `:405-417` iterates `for key in &open_keys` (`:405`) and `needs_request` checks `store.dirty.contains(key)` (`:408,410`) → `request_row` calls `self.dirty.remove(key)` at `session_cache.rs:171,178` (verified via shell read of `request_row` — `dirty.remove(key)` on request, and `Loaded` insert at `sessions.rs:487` `store.dirty.remove(key)` after grouping!). Non-open `dirty` keys remain in `store.dirty` but `needs_work` does NOT test them (`:342` checks `open_keys` only and `:334` checks `!visible_set.contains(key)` only), so `needs_work` does NOT spin on dirty non-open rows. When row later becomes `open` (`row_open` true), its `dirty` flag immediately triggers `needs_request` and refresh — desirable self-heal.
    - `:343-345` `expanded.iter().any(|key| matches!(store.entries.get(key), None | Some(RowLoad::Unloaded)))` → **`open_keys.iter()`** (loads unloaded open rows once — unavailable rows excluded so no fetch for unavailable rows `AVL-12`; when row recovers `open`, `None`/`Unloaded` triggers fetch automatically).
    - `:346-351` stamp mismatch check `expanded.iter().any(... Loaded { stamp } ... Some(*stamp) != current_stamp)` → **`open_keys.iter()`** (unavailable rows do not trigger `session_stamp` reload; `current_stamp` at `:320-324` also computed from `open_keys` instead of `expanded` — `let current_stamp = if open_keys.is_empty() { None } else { Some(host.session_stamp(&server)) };` so an all-unavailable sidecar with persisted `expanded:true` never subscribes/queries `session_stamp` — matches `AVL-12` and `has_expanded_rows` stamp narrowing!).
    - `:352` `store.directory_trim_needed(&expanded)` → **`&open_keys`** ↔ repair at `:418` `store.trim_directory_entries(&expanded)` → **`&open_keys`**. Both `directory_trim_needed` and `trim_directory_entries` compute the **exact same** candidate set (`session_cache.rs:218-228` doc comment explicitly states they count the same non-protected, non-`Requested` set and trimming to `MAX_DIRECTORY_ENTRIES - DIRECTORY_LRU_HYSTERESIS` converges below cap — verified via shell read at `session_cache.rs:218-250`), so keeping `protected` argument identical between the two calls preserves convergence AND protects all open rows from LRU eviction.
  - **`ReloadState::Pending` branch (`sessions.rs:384-392`):** `store.reload = ReloadState::Idle` (`:385`), `store.dirty.clear()` (`:386`), `store.row_index.clear()` (`:387`), `for key in &open_keys { store.request_row(key, &open_keys); }` (`:388-390` switch `&expanded` → **`&open_keys`** for BOTH loop and protected set) — reconnect reloads sessions **only for `open` rows** (`04-WR-05`/`AVL-12`), skipping collapsed and unavailable rows! Note `store.clear()` in `session_reconnected` (`sessions.rs:280` → `session_cache.rs:104-115` clears `entries`/`dirty`/`row_index` and sets `reload = Idle` at `:113`, then `session_reconnected` sets `reload = Pending` at `:282`) already emptied `store`, so non-open rows have no cached entries after reconnect and collapsed/unavailable rows stay unrequested until expanded/available.
  - **Fetch/group/apply phase (`sessions.rs:424-495`):** `requested_keys` filter at `:435-437` uses `expanded.contains(*key)` → change to **`open_keys.contains(*key)`**; `group_for_directories(&filtered, &expanded, &server, platform)` at `:463` → pass **`&open_keys`** (`group_for_directories` signature `directories: &HashSet<String>` at `project.rs:28-33` — `HashSet` type matches `open_keys`! Filters rows to keys in `directories` at `project.rs:40` — grouping only `open_keys` is exact and skips work on unavailable/collapsed keys); apply guard at `:471` `!expanded.contains(key)` → **`!open_keys.contains(key)`**.
  - **`expanded_changed` (`sessions.rs:57-127`):** protected set loop at `:96` `if !dir_key.is_empty() && doc.expanded(&dir_key)` (`sessions.rs:96` — Read at `:94-98`) → change to `!dir_key.is_empty() && doc.expanded(&dir_key) && !ss_is_unavailable` (use `row_open` semantics: `open` rows protected from eviction). Also at `expanded_changed` start (`:63`) `if key.is_empty() || ...` guard add `if expanded && unavailable_for_key { return; }` defense-in-depth alongside `set_expanded_in` guard so direct internal calls can never request sessions for an unavailable row.
  - **Convergence audit (`M-04`):** every `needs_work` disjunct has an exact matching repair below with the **same set** (`visible_set` pairs ↔ `visible_set` pairs; `open_keys` pairs ↔ `open_keys` pairs; `reload == Pending` sets `reload = Idle` at `:385`; `directory_trim_needed(&open_keys)` ↔ `trim_directory_entries(&open_keys)` same predicate function internals). Second `flush_loads` with unchanged inputs returns `changed == false` (steady-state `false` per `SUMMARY.md:70`). Also update doc comments in `sessions.rs` referencing `expanded` load set (`:56` `expanded_changed` doc comment okay as it describes fold action, `:298-299` comment update).
- Also `state.rs` `has_expanded_rows` (`state.rs:437-447` — body `!key.is_empty() && doc.expanded(&key)` at `:445`) and `has_visible_time_rows` (`state.rs:451-467` — `doc.expanded(&key)` at `:460` and `!host.registry().sessions_for(&scope, &key).is_empty()` at `:461`): change `doc.expanded(&key)` to `host.registry().row_open(&scope, &key)` (or local `let reg = host.registry();` once per loop/function — `has_expanded_rows` at `:440` calls `host.registry().get(&scope)` and `:443` `doc.visible()` — rewrite minimally using `let reg = host.registry(); let Some(doc) = reg.get(&scope) else { return false; };` then `reg.row_open(&scope, &key)` — note `reg` borrows `State` (`&State`), `row_open` internally borrows `ss.availability` `RefCell` briefly — no conflict!). This stops `registry::stamp` (`registry.rs:82-83,107-112`) subscribing to `session_stamp` and minute clock when only unavailable rows have persisted `expanded:true` (`PITFALLS` consumer 4/5, `AVL-08`).

### 2.9 `row_open` Consumers & Layered Action Guards (Current Post-Phase-7 Line Numbers)

All 10 `doc.expanded` consumers found by `rg`/Read this session (note exact current lines differ from `PITFALLS.md:424-435` — e.g. `rendered_session_owner` is now in `focus.rs`, `view.rs` header key variable named `expanded`, `has_expanded_rows` in `state.rs:437`):

| # | Consumer & current `path:line` | Current verbatim code (`[verified by source]`) | Phase 8 change |
|---|-------------------------------|-----------------------------------------------|----------------|
| 1 | `view.rs:78` (`sidebar` row loop) and body mount `view.rs:114` | `let expanded = doc.expanded(&key);` (`view.rs:78`, Read); `if expanded {` (`view.rs:114`, Read); `expanded` passed to `workspace_row` at `view.rs:102` | Compute `let row_unavailable = s.registry().is_unavailable(&scope, &key);` and `let open = doc.expanded(&key) && !row_unavailable;` (or `s.registry().row_open(&scope, &key)` — computing both from one `row_unavailable` read avoids double `RefCell` borrow). Pass `open` (and `row_unavailable` for badge/label props — `UI-SPEC.md` defines exact `workspace_row` params) to `workspace_row` and use `if open {` at `view.rs:114` so unavailable row mounts **zero** session rows or `noSessions` empty body (`UI-SPEC.md:176` — `noSessions` only when `row_open == true`). |
| 2 | `view.rs:293`, `:299`, `:318`, `:350` (`workspace_row` render & press) | `let row_is_active = active \|\| expanded;` (`:293`), `.expanded(expanded)` (`:299`), `.on_press` body lines `314-320`: `if take_drag_press(s, &press_key) { return; }` (`:315-317`), `let _ = set_expanded_for(s, &press_scope, press_generation, &press_key, !expanded);` (`:318`), `tx.instant();` (`:319`); chevron `.icon_rotation(if expanded { 0.0 } else { -std::f32::consts::FRAC_PI_2 })` (`:350`) | Use `open` for `.expanded(open)` (`aria-expanded`) and `icon_rotation(if open ...)` keeping `.mirror_in_rtl()` (`:351`). `row_is_active` exact active/unavailable highlight styling is owned by `UI-SPEC.md` (do not let unavailable row look open — follow `UI-SPEC.md`). In `.on_press` keep `take_drag_press` **first** (`M-05`), then guard `if unavailable { return; }` (pass `unavailable: bool` into `workspace_row` — or read `s.registry().is_unavailable(&press_scope, &press_key)` inside closure — reading from `s` inside closure avoids extra bool capture and is always current! Use `if s.registry().is_unavailable(&press_scope, &press_key) { return; }` before `set_expanded_for(..., !open)` — zero `set_expanded_for`/`apply_change` call on unavailable press, `tx.instant()` not even needed on early return). Header keeps `.focusable(true).press_on_return()` (`:300-301`) and NO `.disabled` / `.aria_disabled` anywhere on header (`AVL-10`/`P-11`). |
| 3 | `view.rs:440` (`focus_order` — `view.rs:429-449`) | `out.push(format!("workspace:{key}"));` (`:439`), `if !doc.expanded(&key) { continue; }` (`:440`), session keys `format!("session:{key}:{}", session.id)` (`:445`) | Keep `out.push(format!("workspace:{key}"))` for **every visible header including unavailable** (unavailable headers remain keyboard-focusable/traversable via `focus_order` — `on_row_key` at `view.rs:455-472` resolves via `row_elem_key(key)` to `registry-row-workspace:<dir_key>` and focuses it). Change `:440` check to `if !s.registry().row_open(&scope, &key) { continue; }` so unavailable (and collapsed) rows contribute zero session keys to arrow-key chain. (`on_row_key` returns `false` for `ev.mods != Mods::NONE` at `view.rs:452-454` — `Shift+F10` unaffected, `AVL-11`.) Header DOM element key helper `workspace_header_key(dir_key)` = `"registry-row-workspace:<dir_key>"` (`view.rs:35-45` — `row_elem_key` = `format!("registry-row-{row_key}")`, `row_key` passed `"workspace:{key}"` at `view.rs:92` — exact match to `07-04` real-host keys `registry-row-workspace:<dirKey>`). |
| 4 | `state.rs:445` (`has_expanded_rows`, fn `state.rs:437-447`) | `!key.is_empty() && doc.expanded(&key)` (`state.rs:445`, Read) | Use `reg.row_open(&scope, &key)` (feeds adapter `registry::stamp` `:82` so unavailable-closed rows don't subscribe `session_stamp` at `registry.rs:110-112`). |
| 5 | `state.rs:460` (`has_visible_time_rows`, fn `state.rs:451-467`) | `doc.expanded(&key)` (`state.rs:460`, Read) alongside `!sessions_for(...).is_empty()` | Use `reg.row_open(&scope, &key)` (feeds adapter `registry::stamp` `:83,107-109` minute clock subscription — unavailable rows with cached sessions no longer subscribe minute clock). |
| 6 | `lib.rs:466` (`nav_order`, fn `lib.rs:455-477`) | `if !doc.expanded(&key) { continue; }` (`lib.rs:466`, Read) | Use `row_open` (compute `let reg = host.registry();` once outside loop at `:460` instead of re-borrowing `host.registry()` inside loop — keep read-only; loop `if !reg.row_open(&scope, &key)`). Phase 8 uses `row_open` without waterline slice (Phase 9 adds slice per `SUMMARY.md:143`). |
| 7 | `lib.rs:489` (`unread_uids`, fn `lib.rs:479-506`) | `if !doc.expanded(&key) { continue; }` (`lib.rs:489`, Read) | Use `row_open` (`reg.row_open(&scope, &key)`). |
| 8 | `lib.rs:518` (`reveal_uid`, fn `lib.rs:509-531`) | `if !doc.expanded(&key) { continue; }` (`lib.rs:518`, Read) | Use `row_open` — unavailable row's hidden sessions are skipped so `scroll_into_view_in`/`return true` at `:523-527` never fires for unmounted session keys. |
| 9 | `focus.rs:260` (`rendered_session_owner`, fn `focus.rs:251-271` — **moved here from `row_view.rs` in Phase 6**) | `if key.is_empty() \|\| !doc.expanded(&key) { continue; }` (`focus.rs:260`, Read at `focus.rs:251-271`); `row_view.rs` (139 lines) now contains ONLY `session_rows` markup and `row_focus_lost` call at `row_view.rs:106` (Read `row_view.rs` — no `doc.expanded` in `row_view.rs`) | Use `!host.registry().row_open(&scope, &key)` (`focus.rs` can also use `let reg = host.registry();` local). When a focused session's row flips unavailable: body unmounts (`view.rs:114`), `row_still_rendered` becomes false, `SessionFocusRestore` falls back via `restored_target` (`focus.rs:71-80` — Read at `focus.rs:71-80`: returns `crate::view::workspace_header_key(dir_key)` when `dir_key` in `visible_keys`, where `visible_directory_keys` at `focus.rs:288-301` collects **all** `doc.visible()` `dir_key`s **without** `expanded` filter — so unavailable row's `dir_key` IS in `visible_keys` and focus lands cleanly on owning visible header `registry-row-workspace:<dir_key>`!). Keep `visible_directory_keys` unchanged — exact self-healing focus target. Also `focus.rs` check for other `doc.expanded` occurrences (`rg -n 'doc\.expanded' features/workspace-registry/src` during code audit) to ensure zero missed consumers. |
| 10 | `sessions.rs:314` (`flush_loads` load set) & `sessions.rs:96` (`expanded_changed` protected loop) | `if doc.expanded(&key) { expanded.insert(key); }` (`sessions.rs:314`, Read); `if !dir_key.is_empty() && doc.expanded(&dir_key)` (`sessions.rs:96`, Read) | Covered in §2.8 `flush_loads` `open_keys` & M-04 pairing and `expanded_changed` `row_open` protected set. |

**Remaining raw `doc.expanded` uses allowed to stay:** `model.rs` persistence/model logic (`set_expanded`/`expanded` map in `WorkspaceRegistry`) and places explicitly representing **stored fold preference** rather than effective open (e.g. `install`/serialization untouched; Story checks `expanded` key still `true` via `doc.expanded` or `to_json` — `UI-SPEC.md:198` Story prints `expanded=...` vs `row_open=...` and `json_expanded=...` separately — perfect proof that stored `expanded` stays `true` while `row_open` is `false`).

**Action-layer guards (`actions.rs` — `actions.rs` currently 726 lines; additions below budgeted to stay ≤ ~755 ≤760 target):**
- `set_expanded_in` (`actions.rs:158-169`, private `fn` — Read at `actions.rs:158-169`):
  ```rust
  // After scope/key validation at top of set_expanded_in (before apply_change at :164):
  if host.registry().is_unavailable(scope, key) {
      return false;
  }
  ```
  Guard **regardless of `expanded` argument** (`PITFALLS.md:453`: unavailable row `set_expanded` complete no-op — neither deleting `expanded:true` key via `expanded=false` nor setting `expanded=true` — `model::set_expanded` at `model.rs` deletes key when `false`, and `apply_change` would write storage at `actions.rs:252-254`!). Returning `false` before `apply_change` means zero `apply_change`, zero `expanded_changed`, zero `registry_mut`/`commit_candidate`, zero storage write, zero Toast (`UI-SPEC.md:460` zero side effects). Also guard `set_expanded_in` when scope missing? `is_unavailable` returns `false` for missing scope → `apply_change` handles existing scope logic unchanged. Note `set_expanded` public wrapper (`actions.rs:35-38`) and `set_expanded_for` (`actions.rs:417-428` — calls `set_expanded_in` at `:427`) both route through `set_expanded_in` → double coverage of keyboard/inspect/programmatic/direct callers!
- `open_draft_for` (`actions.rs:615-627`, Read at `actions.rs:615-627` — `pub fn open_draft_for(host, scope, generation, server: &ServerKey, directory: &str, tx: &mut Tx)`):
  After `is_current` guard at `:623-625` and before `host.open_draft_in` at `:626`, insert exact guard from `UI-SPEC.md:452-458`:
  ```rust
  let dir_key = directory_key(directory, host.host_platform());
  if host.registry().is_unavailable(scope, &dir_key) || host.server_unavailable_for_draft(server) {
      return;
  }
  ```
  (`directory_key` already imported at `actions.rs:10` — Read `actions.rs:10` `use crate::path::{HostPlatform, directory_key};`.) Zero `open_draft_in`, zero Toast, zero `registry_mut`/`apply_change`, zero fold/drag/selection/route change (`AVL-13`, `DC-16`). (`open_draft_for` already checks `is_current` which checks `host.registry_enabled()` at `actions.rs:286-290` — mode-off also blocked.)
- Also confirm `ui` quick-new button at `view.rs:365-394` uses `draft_server` captured at `view.rs:280` (`server.clone()`) — `open_draft_for` receives `server` parameter matching row's server (`active_server` for active scope — `is_current` ensures `scope == active_scope`, and `view.rs:53` scope's `server` = active server). For `server_unavailable_for_draft` host method implementation on `App` (`UI-SPEC.md:425-428`): calls `crate::servers::health::get(server)` for **that `server` key** (supports non-active `ServerKey` if row belongs to scope's server — read-only per-key lookup `h.resolve(key)` at `health.rs:178` — works for any `ServerKey`, no active-only restriction!). Detail verified in §3.5.

## Narrow Item 3 — `probe_client` Matching for Non-Active `ServerKey`, `Server::is_local()` & `DC-16` Cached Health

### 3.1 `ServerKey` vs `ServerScope` Exact Types and Registry Key Model (`[verified by source]`)

Definitions in `packages/desktop/crates/opencode-kit/src/servers/key.rs` (Read lines 1–140):
- **`ServerKey`** (`key.rs:15-17`): `#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]` `#[serde(transparent)]` **`pub struct ServerKey(pub Arc<str>);`** (`:17`, verbatim). Identity values (doc comment `key.rs:11-14`): `"sidecar"` for app's own local service (`pub const SIDECAR: &'static str = "sidecar";` at `:26`), HTTP normalized address (`http://host:4096`) for address servers, `"<plugin>:<id>"` for plugin servers. Helpers: `ServerKey::sidecar()` (`:32-34`), `pub fn is_sidecar(&self) -> bool { &*self.0 == Self::SIDECAR }` (`:41-43`, verbatim body `&*self.0 == Self::SIDECAR`), `as_str()` (`:45-47`), `pub fn scope(&self) -> ServerScope { ServerScope::from_key(self, None) }` (`:50-52`, verbatim body `ServerScope::from_key(self, None)`). `Debug` impl redacts URL userinfo (`key.rs:19-23`).
- **`ServerScope`** (`key.rs:70-72`): `pub struct ServerScope(pub Arc<str>);` (`:72`, verbatim). **`pub const LOCAL: &'static str = "local";`** (`:81`, verbatim — note **`"local"` scope string ≠ `"sidecar"` server key string**!). `ServerScope::local()` (`:83-85`). `from_key` (`:88-93`, Read verbatim):
  ```rust
  pub fn from_key(key: &ServerKey, canonical_local: Option<&ServerKey>) -> ServerScope {
      if key.is_sidecar() || canonical_local == Some(key) {
          return ServerScope::local();
      }
      ServerScope(key.0.clone())
  }
  ```
  Scoped storage key separator: **`pub const SCOPE_SEPARATOR: char = '\u{0}';`** (`key.rs:107` — verbatim Rust source text `'\u{0}'` NUL escape; used in `host.rs:142` `storage_key` where `scope.as_str() == ServerScope::LOCAL` returns bare `"workspace-registry.v1"` else `<scope>\0workspace-registry.v1` — `host.rs:136-145` Read).
- **How Registry uses them today (`apps/desktop/src/workspace/registry.rs` Read lines 28–40 and 271–295):**
  - `active_server_scope()` (`registry.rs:37-39`) is `crate::servers::runtime::active(self).scope()` → `ServerScope` (`"local"` when `active()` `ServerKey` `is_sidecar()` — which is also the case when explicit `--server` is adopted as sidecar scope, proven in `07-04-SUMMARY.md:327` where explicit `--server` produced storage key bare `"workspace-registry.v1"` on `"local"` scope). `active_scope()` host impl returns `App::active_server_scope(self)` (`registry.rs:284-286`).
  - `active_server()` host impl returns `crate::servers::runtime::active(self).clone()` (`registry.rs:288-290`) → **`ServerKey`** (`"sidecar"` or explicit server URL key or plugin key).
  - `State.scopes` is `BTreeMap<ServerScope, ScopeState>` (`state.rs:314`); `doc.entries()` rows live under a scope (`ScopeState`) and `directory_key` keys are per-scope. Rows do not carry their own `server` field on `WorkspaceEntry` (`model.rs` entries have `directory`/`title`/`order`/`createdAt`/`removedAt`); the server for all rows in the active scope is `host.active_server()` (`ServerKey`).
- **Planner rule — never reverse-map `ServerScope` back to `ServerKey` in probe jobs:**
  Because `ServerScope::LOCAL` = `"local"` while sidecar `ServerKey` = `"sidecar"`, converting `scope.as_str()` into `ServerKey::new(scope.as_str())` would produce `ServerKey("local")` (wrong — neither sidecar nor listed key!). Avoid this class of bug completely:
  - At probe trigger/dispatch time (all probes run for the **active** scope in `after_stream` / `session_reconnected` / `add_folder_in` on active scope), capture **`server: ServerKey = host.active_server()`** directly into `ProbeItem`/`ProbeBatch` alongside `tag: ProbeTag { scope: host.active_scope(), ... }` — `ProbeTag` checks staleness against `ServerScope` (`host.active_scope()`), while adapter `probe_client` resolves transport from `server: ServerKey`. Zero `ServerScope`→`ServerKey` conversion anywhere!
  - `DC-16` `open_draft_for` already receives `server: &ServerKey` parameter (`actions.rs:619`, Read) — passes it directly to `host.server_unavailable_for_draft(server)` and `host.open_draft_in(server, ...)`.

### 3.2 Exact Verified `probe_client` Resolution Order & Code (`[verified by source]`)

Sources read for building blocks:
- `apps/desktop/src/app.rs:36-40` (`pub enum Source { Live { server: Server, requests: ..., writes: ..., allow_send: bool }, Fixture }` — Read at `app.rs:36-40` verbatim `Live { server: Server, requests: Option<opencode_kit::async_task::AsyncQueue<Request>>, writes: Option<opencode_kit::async_task::AsyncQueue<Write>>, allow_send: bool }` and `Fixture`) and `app.rs:592` `pub fn live(&self) -> bool { matches!(*self.source, Source::Live { .. }) }` (`App::live` inherent method — use `app.live()` so no trait import ambiguity).
- `app.live_server_cloned()` (`apps/desktop/src/kernel.rs:21-23` — Read `kernel.rs:13-24`): calls `live_server_ref().cloned()` which matches `crate::Source::Live { server, .. } => Some(server)` else `None` (`kernel.rs:14-19`) — returns `None` automatically for `Source::Fixture`.
- `crate::servers::runtime` helpers (`packages/desktop/apps/desktop/src/workspace/servers/runtime.rs`):
  - `pub fn active` is re-export `pub use super::adapter::{runtime_active as active, ...}` (`runtime.rs:42-47`) → `runtime_active(s: &App) -> &ServerKey` (`adapter.rs:705-707` shell read) → `active_host` returns `&checkout.slot.active` (`runtime.rs:495-499` Read lines 495–499).
  - `pub(crate) fn same_peer_key(a: &ServerKey, b: &ServerKey) -> bool` at `runtime.rs:313-324` (Read lines 305–389): `if a == b { return true; }` (`:314` verbatim), on native returns `false` otherwise (`:315-316` `#[cfg(not(target_arch = "wasm32"))] { false }`), on wasm checks `canonical_peer_key` / shared peer ptr / same endpoint in listed (`:317-323`) — alias-aware on Web, exact on native. `pub(crate)` is callable from sibling module `crate::workspace::registry::probe` inside the same `opencode-desktop` crate.
  - `pub fn own_server() -> Option<Server> { RUNTIME.with_borrow(|r| r.sidecar.clone()) }` at `runtime.rs:201` (Read verbatim); `set_sidecar` stores `server.clone().with_scope(ServerKey::SIDECAR)` (`runtime.rs:176` — Read lines 172–180).
  - `pub fn signed_out(key: &ServerKey) -> bool` at `runtime.rs:378` (Read lines 375–378 verbatim `pub fn signed_out(key: &ServerKey) -> bool { RUNTIME.with_borrow(|r| r.controllers.signed_out(key)) }`).
- Existing resolution-order precedent: `live_server` in `apps/desktop/src/plugin_host/services/session_peer.rs:104-128` (Read `session_peer.rs:95-144` — module is `pub(crate) mod session_peer` at `plugin_host/services/mod.rs:34` inside `pub mod services` at `plugin_host/mod.rs:27`, and `live_server` itself is `pub(crate) fn` so callable from adapter `probe.rs` — but it returns `listed()` `l.server` for listed peers without `registry::server_for`'s builtin/`conn.http()` filter nuances; writing our own explicit 5-step `probe_client` using `registry::list` + `server_for` is preferred by `R-LOC` rule 1 `SUMMARY.md:99`):
  Precedent order in `session_peer.rs:104-128` is: `signed_out` → active `same_peer_key` with `Source::Live` → `key.is_sidecar()` → `own_server` base match → listed `l.key == *key` then `same_peer_key(&l.key, key)` excluding `l.signed_out`.
- Listed entries & `server_for`:
  - `crate::servers::registry::list(app)` — `registry.rs:18-22` re-exports `registry_list as list` from `super::adapter`; `registry_list(s: &App) -> Vec<registry::Entry>` at `apps/desktop/src/workspace/servers/adapter.rs:686-688` (shell read verbatim `pub fn registry_list(s: &App) -> Vec<registry::Entry> { registry::list_host(s) }`) — signature takes `&App` directly!
  - `Entry { pub conn: ServerConn, pub name: String }` (`workspace/servers/registry.rs:27-30` Read) with `pub fn key(&self) -> ServerKey { self.conn.key() }` (`registry.rs:33-35` Read).
  - `pub fn server_for(conn: &ServerConn) -> Option<opencode_kit::client::Server>` at `workspace/servers/registry.rs:543-569` (Read in full, lines 543–569):
    - `conn.builtin()` → `super::runtime::own_server().map(|s| s.with_scope(key.as_str()))` (`:545-547`).
    - `let http = conn.http()?;` (`:548` — returns `None` immediately when plugin server `conn.http()` is `None`, i.e. WSL/SSH server still starting/unready — **never blocks or panics, cleanly returns `None`**).
    - `let expected = http.apply_auth(opencode_kit::client::Server::anonymous(&http.url));` (`:549`).
    - Reuses live runtime listed `Server` connection pool only when `item.key == key && s.base == expected.base && s.auth_header() == expected.auth_header() && same_local` (`:556`) with `.with_scope(key.as_str())` and `if local { s } else { s.with_remote_files() }` (`:558-560`).
    - Fallback `expected.with_scope(key.as_str())` with `.with_remote_files()` when `!local` (`:567-568`).
  - `conn.local(own_url)` (`crates/opencode-servers/src/registry.rs:93-99` shell read lines 93–99): `if self.is_local_builtin() { return true; }` (`:94-96`), otherwise `let (ServerConn::Http { http, .. }, Some(own)) = (self, own_url) else { return false }; same_loopback_endpoint(&http.url, own)` (`:97-98` — loopback HTTP server is treated `local` only if same loopback endpoint as own server URL; another loopback port → `local = false` → `with_remote_files()`).

**Recommended `probe_client` code (private in `apps/desktop/src/workspace/registry/probe.rs`, returns `Option<Server>`):**

```rust
fn probe_client(
    app: &App,
    server_key: &ServerKey,
) -> Option<opencode_kit::client::Server> {
    // 1. Never touch network/servers on fixture or non-live windows (Story / --fixture).
    if !app.live() {
        return None;
    }
    // 2. Server refused credentials: do not fire doomed probe HTTP; caller settles Inconclusive (preserve last).
    if crate::servers::runtime::signed_out(server_key) {
        return None;
    }

    // 3. Active Source::Live server matching server_key (same_peer_key handles wasm aliases).
    if crate::servers::runtime::same_peer_key(server_key, crate::servers::runtime::active(app))
        && let Some(server) = app.live_server_cloned()
    {
        return Some(server);
    }

    // 4. Own sidecar server: direct sidecar key or URL alias matching own base (session_peer.rs:113-121 precedent).
    let own = crate::servers::runtime::own_server();
    if let Some(own) = own {
        if server_key.is_sidecar() {
            return Some(own);
        }
        if own.base.trim_end_matches('/') == server_key.as_str().trim_end_matches('/') {
            return Some(own);
        }
    }

    // 5. Non-active listed server: exact key then same_peer_key among registry::list entries -> server_for(&entry.conn).
    let entries = crate::servers::registry::list(app);
    let matched = entries
        .iter()
        .find(|entry| entry.key() == *server_key)
        .or_else(|| {
            entries
                .iter()
                .find(|entry| crate::servers::runtime::same_peer_key(&entry.key(), server_key))
        });
    let entry = matched?;
    if crate::servers::runtime::signed_out(&entry.key()) {
        return None;
    }
    crate::servers::registry::server_for(&entry.conn)
}
```
Code-audit notes on the snippet above:
- Uses `if ... && let Some(...) = ...` let-chains (edition `"2024"` `Cargo.toml:85`, and `actions.rs`/`lib.rs` already use let-chains at `lib.rs:252` and `actions.rs:46`), `?` on `Option` (`matched?` — allowed in `fn ... -> Option<Server>`, zero `.unwrap()`/`.expect()`), early returns (minimal `else`), no star imports, no import aliases (uses full `crate::...` and `opencode_kit::client::Server` paths so zero `use ... as ...` lines needed at all). Every referenced path is `pub` or `pub(crate)` within `apps/desktop` (`live_server_cloned` `pub(crate)` `kernel.rs:21`, `same_peer_key` `pub(crate)` `runtime.rs:313` — both visible in `crate::workspace::registry::probe` which is in same crate `opencode-desktop`!).
- **Step 1 `!app.live()` covers `Source::Fixture` / Story / `--fixture`** (`app.rs:592` `live()` is `matches!(*self.source, Source::Live { .. })` — `Source::Fixture` gives `false`). Even if global `runtime::own_server()` thread-local happens to hold a sidecar from a live process elsewhere, step 1 short-circuits before `own_server()` so Story/fixtures never receive a network-capable `Server` (`UI-SPEC.md:409` "Story / fixture 与 mode-off 永不触网/起线程" and `SUMMARY.md:114` "`!app.is_live()` 绝不触网/线程").
- **Alternative listed fallback if `entry` not in `registry::list`:** `crate::servers::runtime::listed()` (`runtime.rs:211` `pub fn listed() -> Vec<Listed>`) returns `Listed` with `pub key`, `pub server`, `pub conn`, `pub signed_out` (`runtime.rs:57-68` shell read) and `l.server` is built by `runtime::server_for` (`runtime.rs:482-490`) — since `registry::list_host(app)` is also built from server sources including builtin (`servers/registry.rs:1-5` doc "the app's own (`\"sidecar\"`), the servers added by address (`servers.json`), then the plugins' listed servers"), `registry::list(app)` covers sidecar + address + plugin servers; steps 3–4 already cover active/sidecar fast paths and step 5 covers non-active listed ones. If a `ServerKey` is **not in `registry::list` and not active/sidecar-matching** (offline/removed/unconfigured): `probe_client` returns `None` → `run_work` maps `Row` job to `ProbeAnswer::Inconclusive(ProbeFailKind::Transport)` fallback completion (`row` preserves prior `last`) and `FetchL` to empty `directories` (`LFailed` round `Inconclusive`) — **never marks `Unavailable`** (`AVL-06`).
- **Why `run_work` calls `probe_client` on UI thread (`&App`) before handing owned `Server` to workers:** `probe_client` only reads thread-local/UI `RefCell`s (`RUNTIME`, `registry_list`) and `app.source` — it is non-async and does **zero network I/O** (`server_for` clones URLs/auth/`Arc` agent references — `Server` clone is `String` + `Option<String>` + 2 `Arc` clones; `Server::anonymous`/`with_basic_auth` does one base64 encode of password per call — tiny µs CPU on UI thread, no socket I/O). All HTTP socket I/O happens exclusively inside `get_json_within_with` on worker threads/lanes. Resolving `probe_client(app, &server_key)` **per item in `run_work`** is the chosen design (prescriptive, stateless adapter): it never caches a stale `Server` handle across scope/server credential changes, handles `probe_client == None` per item immediately without worker round-trips, and `probe_client` being a small pure-of-network resolver has no UI-frame cost concern. (`Server` handles never cross `host.rs` or feature `availability.rs` — resolved in `run_work` on UI thread, moved into adapter `JobKind` inside `PoolShared` which lives in `probe.rs`.)

**Auth guarantee on all three `probe_client` paths (`[verified by source]`):**
1. Active `live_server_cloned()` (`Source::Live.server`): initial server from `initial_server()` `boot.rs:225-236` (Read `boot.rs:225-236` — `Server::new(&explicit.unwrap_or_else(opencode_kit::client::default_server))` at `:230`, `local_service::discover_local_server` at `:232` for managed local discovery; `Server::new` sets `auth` from `OPENCODE_SERVER_PASSWORD` or `local_service::password_for_base` at `client.rs:321-327`). Desktop launch also applies password/discovery for explicit `--server` and sidecar (`sidecar/mod.rs:428` `http.apply_auth(Server::anonymous(&http.url))` shell read; `07-04-SUMMARY.md:327` proves `--live --server` desktop connects with `OPENCODE_SERVER_PASSWORD`/`OPENCODE_PASSWORD` set to token and passes Basic `200` to its sidecar server). Also `set_sidecar` (`runtime.rs:176`) clones this same `server`.
2. `own_server()` (`runtime.rs:201`): the stored sidecar `Server` (`set_sidecar` at `runtime.rs:176`) — carries launch `auth` (`auth: Option<String>` on `Server` `client.rs:278` cloned with struct).
3. `server_for(&entry.conn)` (`registry.rs:546,549`): builtin → `own_server()` (same auth); non-builtin → `http.apply_auth(...)` which sets `Basic base64(username:password)` via `with_basic_auth` (`client.rs:368-374` — `with_basic_auth` sets `self.auth = next` at `client.rs:370` and resets shared agent/transport `OnceLock` only when `self.auth != next` at `client.rs:371-374` — Read at `client.rs:368-375` so agent cache invalidated properly on credential change!). It also **reuses** the live runtime listed `Server`'s agent when `(base, auth_header, local)` all match (`registry.rs:556`) so no duplicate TLS/connection config and `net-trust` OS root trust preserved (`http.rs` native uses `self.agent()` built via `net_trust` per `packages/desktop/AGENTS.md` net-trust rule — never construct raw `ureq::Agent`).
All three paths have `Server.auth` populated and `get_json_within_with` attaches `Authorization` via `dress`/`dress_with_limit` (`http.rs:583-586` native and `http.rs:610-613` wasm) — verified empirically Basic `opencode:<password>` is exactly what `v2.7.0` accepts (§1.2). Zero manual header plumbing needed anywhere in `probe.rs`.

### 3.3 `with_scope(...)` and `with_remote_files()` — What They Do and Do Not Send Over HTTP (`[verified by source]`)

- **`with_scope` (`crates/opencode-kit/src/client.rs:355-359`, Read):**
  ```rust
  pub fn with_scope(mut self, scope: impl AsRef<str>) -> Server {
      let s = scope.as_ref();
      self.scope = (!s.is_empty()).then(|| std::sync::Arc::from(s));
      self
  }
  ```
  Field doc at `client.rs:283-285` (Read verbatim): `/// Optional server scope key (\`ServerKey\`) for per-server project/worktree/VCS metadata isolation across worker threads.` Its only reader is `project_scope(&self) -> &str` at `client.rs:362-364` (`self.scope.as_deref().unwrap_or(crate::servers::ServerKey::SIDECAR)`). Grep `project_scope(` across `crates/opencode-kit/src` returned only the definition (`client.rs:362`) and `client.rs:715` inside `Server::projects()` (`client.rs:715-717` `let scope = self.project_scope();` → `crate::project::with_project_scope(scope, || crate::project::commit_projects(raw))` — thread-local client project cache commit scope, not HTTP). Grep `self.scope` across `client.rs` and `client/` returned only lines `357` and `363` — **never added to HTTP headers or URL query anywhere**. So `.with_scope(...)` is 100% inert for `get_json_within_with`.
- **Server header readers (`rg` across `packages/server/src` and `packages/protocol/src` this session):**
  - `x-opencode-directory` read only at `packages/server/src/location.ts:80` (`requestRef`: `query.get("location[directory]") || (request.headers["x-opencode-directory"] ? ... : fallback)` — `server/src/location.ts:78-82` Read: `query.get("location[directory]")` is non-empty for our explicit `location%5Bdirectory%5D=<enc L>` so `||` short-circuits and never touches header even if present) and `packages/server/src/handlers/artifact.ts:34` (artifact route unrelated).
  - `x-opencode-scope` / `x-opencode-server`: **zero readers** anywhere in `packages/server/src` or `packages/protocol/src`.
  - `get_json_within_with` passes `headers: &[]` anyway (`http.rs:484` and `:488` — Read). So neither `/api/fs/list` nor `/api/debug/location` sees any unexpected header from `Server` beyond `Authorization` (and standard transport headers from `ureq`).

- **`with_remote_files` (`crates/opencode-kit/src/client.rs:390-393`, Read):** body verbatim `self.remote_files = true;` then `self`. Grep `remote_files` across `crates/opencode-kit/src` returned **only 5 lines** — all in `client.rs`: field declaration `:282` (`pub(crate) remote_files: bool`), initializers `:328` and `:334` (`remote_files: false`), setter `:391`, and `is_local()` `:422` (`!self.remote_files && ...`). `with_remote_files` is called in `apps/desktop/src` at only 4 places (`runtime.rs:489` `runtime::server_for` non-local branch, `runtime.rs:663` placeholder `http://...invalid` `Meta` server, `registry.rs:559` and `:568` `registry::server_for` non-local branch — verified `rg -n 'with_remote_files' apps/desktop/src`). Therefore `with_remote_files()` changes **zero HTTP behavior** (same URL, headers, auth, body, timeout, agent, response handling) — it ONLY flips `Server::is_local()` to `false`.

### 3.4 `Server::is_local()` Exact Code & Behavior Matrix — Never Branch Probe Transport on It

Verbatim definition (`crates/opencode-kit/src/client.rs:420-423`, Read):
```rust
/// The server shares this machine's filesystem, so a local path means the same file there.
pub fn is_local(&self) -> bool {
    !self.remote_files && crate::servers::loopback_origin(&self.base).is_some()
}
```
`loopback_origin` (`crates/opencode-kit/src/servers/probe.rs:192-202` shell read) parses `scheme://authority`, accepts `http`/`https` case-insensitively (`eq_ignore_ascii_case` at `:195,199`) and checks loopback host in authority (`:202` onward). `Server::new` / `Server::anonymous` set `remote_files: false` (`client.rs:328,334`).

| Case | `remote_files` value | `base` loopback? | `is_local()` result | Source / reason |
|------|----------------------|------------------|---------------------|-----------------|
| Native managed local sidecar (`live_server_cloned()` / `own_server()`) | `false` (`Server::new` `client.rs:328`, kept through clone/`with_scope`) | `true` (loopback sidecar port) | **`true`** | `client.rs:422` formula |
| Native explicit `--server http://127.0.0.1:<port>` (`initial_server` `boot.rs:230` `Server::new(explicit...)`; `Source::Live.server` and `own_server()` sidecar clone) | `false` (`boot.rs:230` `Server::new` sets `false`; `set_sidecar` `runtime.rs:176` only adds `.with_scope(...)`) | `true` | **`true`** on BOTH `live_server` and `own_server` — even if loopback tunnel actually forwards to another machine's disk! | `boot.rs:230` Read (`Server::new`), `client.rs:328`, `runtime.rs:176` |
| Non-local HTTP server via `server_for(&conn)` (`conn.local(own_base)` false — e.g. different host, or loopback SSH/WSL tunnel on a **different port** from own sidecar so `same_loopback_endpoint` false at `opencode-servers/src/registry.rs:97-98`) | **`true`** (`.with_remote_files()` at `registry.rs:559,568` sets `remote_files = true`) | may be `true` or `false` | **`false`** even if `base` is `http://127.0.0.1:...` loopback | `registry.rs:559,568` + `conn.local` `:93-99` + `client.rs:422` |
| Local builtin / same-loopback endpoint server via `server_for` (`conn.local` true) | `false` | `true` | `true` | `registry.rs:559` `if local { s }` + `client.rs:422` |
| Web (`wasm32`) main server in `Source::Live` (`boot.rs:230` `Server::new` cross-target — `remote_files: false`) | `false` | Depends on page/server URL origin: `true` if loopback origin (`localhost`/`127.0.0.1`), `false` if non-loopback | **`true` when Web origin/server base is loopback**, else `false` — **on wasm32 where client `std::fs` does not exist for probing!** | `boot.rs:225-230` (`initial_server` has no `cfg` gate — Read `boot.rs:225-236` lines 225–236 unconditional), `client.rs:328,422` |
| Non-live `Meta` placeholder (`runtime.rs:663` `Server::new("http://...invalid").with_remote_files()`) | `true` | `false` (`.invalid`) | `false` | `runtime.rs:663` — placeholder only, not used for probing |

**Why availability probing must NEVER branch transport on `is_local()` (`AVL-01`/`AVL-04`/`DC-06`):**
1. `is_local() == true` does not guarantee "client `std::fs` checks the probed filesystem": explicit `--server http://127.0.0.1:<port>` can be an SSH/forward tunnel to a remote filesystem, loopback tunnels to WSL/containers also answer on loopback, and on `wasm32` Web loopback `is_local()` is `true` while browser client `std::fs` is unavailable for probing (and `AVL-01` explicitly forbids client `std::fs` on any target).
2. `is_local() == false` does not guarantee "client `std::fs` is local" or unreachable — it just marks `remote_files` metadata flag for pickers/UI; remote HTTP servers must still be probed through **that server's own** HTTP `/api/fs/list` because we want the directory availability in the **server's filesystem namespace** (same disk view used for sessions and `open_draft_in`, `filesystem.ts:200-201`).
3. `ServerScope::LOCAL` (`"local"`), `ServerKey::SIDECAR` (`"sidecar"`), `is_local_sidecar(key)` (`runtime.rs:204-208` — checks `key.is_sidecar() && !local_server_disabled() && sidecar.is_none_or(Server::is_local)`) and `Server::is_local()` are **four distinct concepts**. Probes never use any of them to choose `std::fs` vs HTTP or to construct `location` parameters: `R-LOC` uses server HTTP `/api/fs/list` + cached `L` for all four combinations of local/remote and native/wasm32.

### 3.5 `DC-16` Read-Only Cached Server Health Source (`AVL-13` — Exact API, Enum States, Predicate & Redraw)

All source facts verified via `Read` on `apps/desktop/src/workspace/servers/health.rs` and `packages/desktop/crates/opencode-servers/src/health.rs` / `crates/opencode-kit/src/servers/probe.rs`:

- **Exact cached health lookup API:** `pub fn get(key: &ServerKey) -> Option<Health>` at `apps/desktop/src/workspace/servers/health.rs:177-178` (Read verbatim):
  - Doc line 177: `/// Server \`key\`'s health; None while nothing is known.`
  - Code line 178: `pub fn get(key: &ServerKey) -> Option<Health> { HEALTH.with_borrow(|h| h.state.health(h.resolve(key))) }`
  - `HEALTH` is thread-local `RefCell<Runtime>`: `thread_local! { static HEALTH: RefCell<Runtime> = RefCell::default(); }` at `health.rs:175` (Read verbatim).
  - `h.resolve(key)` (`health.rs:138-145` Read): on native returns `key` unchanged; on `wasm32` follows `self.aliases.get(key)` alias map if present (maps duplicate URL keys matching sidecar onto sidecar health entry — handles Web alias keys automatically).
  - `State::health` (`crates/opencode-servers/src/health.rs:176-178` shell read lines 176–178: `pub fn health(&self, key: &ServerKey) -> Option<Health> { self.get(key).map(Slot::health) }`) and `Slot::health` (`health.rs:95` — `rg` earlier showed `pub fn health(&self) -> Health` at line 95 in `opencode-servers/src/health.rs`) return a **clone of the cached `Health` value** (`Option<Health>` — owned enum value, no borrowed `Slot` reference escaping).
  - **Zero-poll / zero-HTTP proof:** `get` only borrows thread-local `RefCell` immutably and reads `Runtime.state` in memory. It does NOT send HTTP (`/api/info` is sent by the app's pre-existing health `probe` worker loop at `health.rs:737-795` which we do NOT touch or trigger), does NOT call `retry`/`nudge`, does NOT arm or touch `HEALTH_WAKE_KEY`/`Timer`, does NOT read Registry storage, and does NOT bump any `StateSlots` version. Calling it synchronously from `view` render (`&self` / `&App`) or `open_draft_for` action is 100% read-only and adds zero polling. The app's own official 10s health loop already exists (`health.rs:1-3` doc, `Timer` in `health.rs:30-37`) — Registry adds **zero** new timers.
  - Module path inside `registry.rs`/`probe.rs`: `crate::servers::health` — resolves to `apps/desktop/src/workspace/servers/health.rs` (`pub mod health;` at `workspace/servers/mod.rs:12`, `crate::servers` path already used in `registry.rs:38,80,103` — Read at `registry.rs:38,80,103`). `opencode_servers` extern crate is unconditional dependency at `apps/desktop/Cargo.toml:92` (`[dependencies]` section) so `opencode_servers::health::...` path works on both native and wasm32. Also `crate::servers::runtime::health(key)` exists at `runtime.rs:376` (`pub fn health(key: &ServerKey) -> Option<Health> { super::health::get(key) }` — Read at `runtime.rs:375-376`) — either wrapper is fine; `UI-SPEC.md:426` uses `crate::servers::health::get(server)` directly — use that for exact alignment.

- **`Health` enum & `ProbeResult` enum states (verbatim quotes from Read sources):**
  - `Health` in `crates/opencode-servers/src/health.rs:19-27` (Read lines 18–32):
    ```rust
    pub enum Health {
        Probe(ProbeResult),
        /// Waiting for the first answer from the current endpoint.
        Checking { managed: bool },
        Incompatible,
        Starting,
        Auth,
        Stopped,
    }
    ```
    Associated constants (`:30-31`): `pub const UNREACHABLE: Health = Health::Probe(ProbeResult::Unreachable);` and `pub const UNAUTHORIZED: Health = Health::Probe(ProbeResult::Unauthorized);`. Derives `Clone, Debug, PartialEq, Eq, Hash` (`:18`).
  - `ProbeResult` in `crates/opencode-kit/src/servers/probe.rs:222-226` (Read verbatim):
    ```rust
    pub enum ProbeResult {
        Healthy { version: Option<String>, hostname: Option<String> },
        Unauthorized,
        Unreachable,
    }
    ```
  - Helper predicates in `opencode-servers/src/health.rs` (Read at lines 444–458):
    - `is_healthy` (`:446-448`): `matches!(health, Some(Health::Probe(ProbeResult::Healthy { .. })))`.
    - `is_failed` (`:451-453` verbatim):
      ```rust
      pub fn is_failed(health: Option<&Health>) -> bool {
          matches!(health, Some(Health::Probe(ProbeResult::Unreachable | ProbeResult::Unauthorized) | Health::Incompatible))
      }
      ```
      Doc at `:450`: `/// \`isServerFailed\` (\`:155-158\`): its last answer, or its plugin, says it can't be used.`
    - Official `indicator` (`opencode-servers/src/health.rs:506-517` shell read): `ProbeResult::Unreachable` → `Indicator::Unreachable` (`:514`); `Auth`/`Unauthorized` → `Indicator::Auth`; `Incompatible` → `Indicator::Incompatible`; `Healthy` → `Healthy`; `Stopped`/`None`/`Checking { managed: false }` → `Unknown`; `Starting`/`Checking { managed: true }` → `Connecting`.

- **Exact `server_unavailable_for_draft` contract (locked in `UI-SPEC.md:422-428` and verified line-by-line against sources above):**
  - Trait signature in `features/workspace-registry/src/host.rs` after `registry_enabled` (`host.rs:93`):
    `fn server_unavailable_for_draft(&self, server: &ServerKey) -> bool;`
    (Object-safe `&self`, concrete reference `&ServerKey`, `bool` return, no generics — trait is `pub` and `ServerKey` is external `pub` type imported at `host.rs:8` `use opencode_kit::servers::{ServerKey, ServerScope};` — Read at `host.rs:8`.)
  - `App` implementation in `apps/desktop/src/workspace/registry.rs` `impl WorkspaceRegistryHost for App` right after `registry_enabled` impl (`registry.rs:292-294` — Read at `registry.rs:292-294`), using verbatim expression from `UI-SPEC.md:425-428`:
    ```rust
    fn server_unavailable_for_draft(&self, server: &ServerKey) -> bool {
        let h = crate::servers::health::get(server);
        matches!(h, Some(opencode_servers::health::Health::Stopped)) || opencode_servers::health::is_failed(h.as_ref())
    }
    ```
  - State-by-state truth table for this exact expression:
    - `None` (nothing known yet — includes all Story/`--fixture` scopes because `HEALTH` map is empty in fixtures) → **`false`** (unknown health never falsely disables quick-new — `UI-SPEC.md:430` "未知健康不误禁" and `AVL-06` conservative principle applied consistently).
    - `Some(Health::Checking { .. })` or `Some(Health::Starting)` → **`false`** (still connecting — transient state, not confirmed unavailable).
    - `Some(Health::Probe(ProbeResult::Healthy { .. }))` → **`false`** (healthy).
    - `Some(Health::Probe(ProbeResult::Unreachable))` → **`true`** via `is_failed`.
    - `Some(Health::Probe(ProbeResult::Unauthorized))` (server answered `/api/info` with 401/403 — cannot serve workspace requests) → **`true`** via `is_failed`.
    - `Some(Health::Incompatible)` (plugin/server incompatible) → **`true`** via `is_failed`.
    - `Some(Health::Stopped)` → **`true`** via explicit `Health::Stopped` match arm.
    - `Some(Health::Auth)` (distinct enum variant `Auth` vs `Probe(Unauthorized)` — note `is_failed` at `health.rs:452` matches `ProbeResult::Unauthorized` inside `Probe`, NOT the standalone `Health::Auth` variant) → **`false`** under exact locked expression above. Honest precision note: `UI-SPEC.md:430` itself enumerates `is_failed` set accurately as `ProbeResult::Unreachable | ProbeResult::Unauthorized | Health::Incompatible`, and `Health::Auth` is the separate machine variant. Keep the exact `UI-SPEC.md` locked expression unchanged; if planner ever wonders why standalone `Health::Auth` isn't disabled, that is the exact source-verified predicate difference (plugin `Stage` auth prompt vs HTTP 401), and leaving it `false` is conservative for quick-new (official draft open would handle auth surface). No change needed — documented so nobody "fixes" it away from the locked `UI-SPEC.md` body without re-checking `UI-SPEC`.
  - `h` is `Option<Health>` owned value → `h.as_ref()` is `Option<&Health>` matching `is_failed(health: Option<&Health>)` parameter type exactly (`health.rs:451` signature `pub fn is_failed(health: Option<&Health>) -> bool` — verbatim). `matches!(h, Some(...))` consumes `h`? **`matches!(h, ...)` moves `h` if pattern binds by value or enum non-`Copy` — then `h.as_ref()` on next operand would be use-after-move!**
    **CRITICAL COMPILE CHECK on `UI-SPEC.md:427` snippet:**
    `matches!(h, Some(opencode_servers::health::Health::Stopped))` — pattern `Some(Health::Stopped)` binds **no variables** (unit variant pattern matches by value without moving fields out of `h`? In Rust, matching a non-`Copy` value against a pattern that does not bind any by-value variables does **not** move the scrutinee! E.g. `let s = String::new(); matches!(Some(s.clone()), ...)` — for `matches!(opt_string, Some(_))` `_` doesn't bind either — Rust place-expression match only moves if a binding moves out; `Health::Stopped` unit pattern has no bindings so `h` is NOT moved!). Verify mentally with standard Rust semantics: `let x = Some(String::new()); let a = matches!(x, Some(_)); let b = x.is_some();` compiles in Rust because `_` does not bind/move — yes, discriminant-only match reads discriminant without moving contents! Same for `Some(Health::Stopped)` — no field bindings → `h` not moved → `h.as_ref()` on next line compiles cleanly. (Still, if planner wants zero doubt write `matches!(h.as_ref(), Some(opencode_servers::health::Health::Stopped))` — identical result, explicit borrow, also compiles cleanly with zero move questions — recommend `h.as_ref()` in both operands as tiny safe polish and note both compile.) Type of `h.as_ref()` matched against `Some(Health::Stopped)`: matching `Option<&Health>` against pattern `Some(Health::Stopped)` — match ergonomics derefs `&Health` automatically so `Some(Health::Stopped)` matches `Option<&Health>` cleanly in modern Rust — yes match ergonomics since Rust 1.26 handles reference inside `Option` pattern.

- **`registry::stamp` invalidation for `DC-16` (`AVL-13` + `M-06` so quick-new disabled state/tooltip repaints on cached health change):**
  - Adapter `registry::stamp` at `apps/desktop/src/workspace/registry.rs:72-114` (`shell/view/sidebar.rs` calls `crate::registry::stamp(s)` — cited in `UI-SPEC.md:431` `[CITED: 08-UI-SPEC.md:431]`; `stamp` body itself Read at `registry.rs:72-114`). Current tuple at `registry.rs:100-105` (Read verbatim):
    ```rust
    (
        s.kernel.slots.version(&crate::tabs::pins::PINS),
        s.kernel.slots.version(&crate::tabs::sections::SECTIONS),
        crate::servers::version(),
        crate::servers::runtime::version(),
    )
        .hash(&mut h);
    ```
  - Append **`crate::servers::health::version()`** as fifth element of that tuple (making it a 5-tuple — implement `Hash` for `(u64, u64, u64, u64, u64)` standard tuple impls exist up to 12 elements). `crate::servers::health::version()` verified at `apps/desktop/src/workspace/servers/health.rs:200-201` (Read verbatim):
    `/// Changes whenever any server's health does.` / `pub fn version() -> u64 { HEALTH.with_borrow(|h| h.version) }`.
    (`h.version` increments at `health.rs:410` `h.version += 1;` and `health.rs:578` — verified via `rg` lines `410` and `578` — bumped when health state answers/updates occur, not an unchanging constant.) When cached health flips reachable ↔ unavailable, `health::version()` changes → `stamp` hash changes → sidebar `region_with` rebuilds (`M-06` fixed) → quick-new `.disabled`/`not_allowed`/`.help`/`append_control_description` updates immediately with zero new timer and zero extra Registry reads/writes. Steady state when health unchanged: `version()` value unchanged → contributes unchanged hash → zero extra sidebar rebuilds. Do NOT modify `shell/view/sidebar.rs` (forbidden to edit — `UI-SPEC.md:431` also states `sidebar.rs` zero diff).
- **Quick-new leaf button & reason strings (aligned with `UI-SPEC.md` — UI visual details owned by `UI-SPEC.md`):**
  - Leaf-only `.disabled` + `opencode_ui::widgets::not_allowed(control, disabled)` — signature verified at `crates/opencode-ui/src/widgets.rs:42-44` (shell read): `pub fn not_allowed(control: El, disabled: bool) -> El { if disabled { control.hit().cursor(rune::Cursor::NotAllowed) } else { control } }`. Existing in-feature usage precedent `dialog.rs:43-53` (`not_allowed(button(...).disabled(...)...build(...), disabled)` — Read via shell lines 40–55). Because `.cursor` lives inside `opencode-ui`, `cursor-allow` entry lives in `opencode-ui` and feature adds **zero `.cursor` calls** (`PITFALLS.md:731` — do NOT add `.cursor` on feature elements). Never put `.disabled` on header row or outer wrapper (`UI-SPEC.md:413`).
  - Reason selection (`UI-SPEC.md:179-180,420,440`):
    - `row_unavailable` (`reg.is_unavailable(&scope, &key)` / `row_open` inverse) takes precedence for folder reason → `t!("rune.registry.unavailable")` (`"Folder unavailable"` / `"目录不可用"`).
    - Else if `s.server_unavailable_for_draft(&server)` → `t!("session.error.unreachable")` — verified existing strings by grep this session: `packages/desktop/crates/opencode-i18n/locales/official/en.json:1676` = `"Can't reach this server"`, `official/zh.json:933` = `"无法访问此服务器"`; confirmed **absent** from `rune/en.json` and `rune/zh.json` (so no `rune/` override shadowing it — `opencode-i18n/src/lib.rs:8-9` doc says `locales/rune/<id>.json` wins over official layers — since key absent in `rune/*.json`, official value is used cleanly; also check other locales `official/*.json` — official `sync.ts` copies official catalog for all shipped locales so `session.error.unreachable` exists in official translations, and even if a locale lacked it `rune_i18n` falls back to `en` per `i18n.rs:353-358` — safe!).
    - Both reasons applied via `.help(...)` and `.append_control_description(...)` and `.label` remains `rune.registry.newDraftIn` (`UI-SPEC.md:179-181,437-440` — `.label` unchanged preserves label-in-name; server-unavailable string contains no `{{server}}` placeholder so `t!("session.error.unreachable")` returns `&'static str` — `t!` macro `($key:literal)` arm at `opencode-i18n/src/lib.rs:64-66` returns `I18N.text($crate::key!($key))` `&'static str` — Read at `opencode-i18n/src/lib.rs:60-67`).
  - **`open_draft_for` action-layer guard** at `actions.rs:623-626` (`UI-SPEC.md:452-458` — already documented in §2.9 above): `is_unavailable || server_unavailable_for_draft(server)` → early `return` before `host.open_draft_in` — because Rune `Action::Press` dispatch can call `on_press` directly without checking `node_disabled` (`UI-SPEC.md:445` cites `Rune:.../dispatch.rs:259-270` — cite `[CITED: 08-UI-SPEC.md:445]`), action guard is mandatory and implemented in §2.9.

### 3.6 i18n Key & Fallback Facts Relevant to `DC-16` / `AVL-05` (`[verified by source]`)

- Existing `rune.registry.*` keys: 25 keys currently in `packages/desktop/crates/opencode-i18n/locales/rune/en.json` (listed via `rg -o` earlier — includes `rune.registry.addFolder` and child key `rune.registry.addFolder.pickerTitle` coexisting, `rune.registry.newDraftIn`, `rune.registry.sessionStatus`, and legacy unused `rune.registry.openTabs` which `PITFALLS.md:737` says leave untouched). `rune.registry.unavailable` and `rune.registry.unavailable.description` do **not** exist yet → adding exactly these **2 new keys** to `en.json` and `zh.json` matches `UI-SPEC.md:178,169` (which verified leaf + dotted child key coexistence precedent at `en.json:895-896` and `zh.json:620-621`).
- `tables-check` rules (`packages/desktop/scripts/guardrails/tables-check.mjs` — path verified via `ls`, line numbers via `rg`):
  - `scripts/guardrails/tables-check.mjs:231` pushes error `` `${rel}: unknown key "${k}" not present in ${runeDirRel}/en.json` `` → **add keys to `en.json` first or in the same edit as `zh.json`**; all values strings.
  - Coverage of other non-`en`/`zh` locales is only collected into `coverages` and printed as report (`tables-check.mjs:237-250` — `coverages.push(pct)` and summary string, never `errors.push` for missing non-en key — confirmed `errors.push` at `:231` is for `unknown key` i.e. keys in non-en files not present in `en.json`). So editing **only `en.json` + `zh.json`** passes `tables-check` — never edit the other 62 `rune/*.json` files or `official/*` files.
- Runtime fallback to English for missing non-en/non-zh keys (`[verified by source]` from pinned Rune `rune-i18n` sources in local cargo git checkout):
  - `opencode-i18n` `t!` macro (`crates/opencode-i18n/src/lib.rs:62-67` Read) calls `I18N.text(key)` (`I18N` static `rune_i18n::I18n` at `lib.rs:58` Read).
  - `rune_i18n::I18n::text` (`Rune:rune-i18n/src/i18n.rs:133-135` via shell `sed` lines 133–145): `self.text_in(self.locale(), key)`; `text_in` (`:137-139`): `self.get(locale, key.index()).unwrap_or_else(|| self.catalog.keys().get(key.index()).copied().unwrap_or(""))`.
  - `I18n::get` (`Rune:rune-i18n/src/i18n.rs:353-358`): `self.catalog.fallback_chain(locale).find_map(|anc| self.get_in_for(req_rtl, anc, key))` — doc comment at `:131-132` says "walking its BCP 47 parent locales to the source locale" — source locale is `en` (`negotiate` falls back to index `0` at `:128` `unwrap_or(0)`). And final `unwrap_or_else` to `catalog.keys()` is English source key text fallback — so any non-`en`/non-`zh` locale missing `rune.registry.unavailable` cleanly displays English `"Folder unavailable"` rather than key name or blank string.
- Placeholder syntax (`PITFALLS.md:735`): `{{name}}` double braces (`opencode-i18n/src/lib.rs` doc comment and `t!` macro `.format` arm). Our 2 new keys and reused `session.error.unreachable` have **zero placeholders** — plain `t!("...")` — simplest and avoids all format mistakes.

## Early Real-Host Gate Implementation Notes — Phase 8 Batch 8A (Hard Pre-Condition Before Batch 8B UI Ships)

Sources governing this section (`[verified by source]`): `ROADMAP.md:81` (Success Criterion 2), `SUMMARY.md:116` (mandatory early gate & `DC-16`/`DC-17` notes at `SUMMARY.md:197-198`), `PITFALLS.md:1719-1747` (`§3.4.1` early P-08 gate lines `1721-1730`, `§3.4.2` external loopback proxy lines `1732-1744`), and Phase 7 proven harness recipe `07-04-SUMMARY.md:324-330` (read at lines 323–330). Also aligned with `UI-SPEC.md:598` batch split: **batch 8B only proceeds after early real-host gate PASS; if 8A gate FAILs, stop 8B UI and return to transport correction (`UI-SPEC.md:598` verbatim rule, `[verified by source]` Read at `08-UI-SPEC.md:598`).**

### 4.1 Two Non-Vacuity Traps the Gate Must Explicitly Avoid (Learned From Live Runs)

1. **Trap A — Baseline SHA taken before desktop's OWN startup boots `process.cwd()`:**
   - Server started from a never-booted non-project `cwd` has `debug.location == []` at listen (`[verified empirically on isolated v2.7.0]`). Desktop's own startup sends location-booting requests (`jobs.rs:749` default catalog GETs without `location[directory]` once `server_connected()`, health `ask_home` bare `/api/location` on non-local-sidecar servers `health.rs:785-787`, `ask_on_connect` `/api/location` when `should_ask_on_connect` `start_location.rs:171-203`).
   - Empirically, booting `process.cwd()` Location via bare `/api/location` or omitted `location[directory]` on `/api/fs/list` **inserts a `project` row for `cwd` (on non-project `cwd` too), boots the `Instance` graph and broadcasts `project.updated` + 11 catalog `*.updated` SSE events** (`[verified empirically on isolated v2.7.0]` — §1.6 table). Also opening folder picker itself calls bare `/api/location` (`RemoteRequest::Locate` `features/projects/src/jobs.rs:86-92`, Read) and picker directory browsing calls `list_server_dir` (`features/projects/src/remote_picker/mod.rs:436` — Read/shell verified line 436: `list_server_dir(conn, location.filter(|l| !l.is_empty()), dir, fresh)`) which passes `location%5Bdirectory%5D` (`crates/opencode-kit/src/servers/fs.rs:121` Read) and boots browsed Locations.
   - Therefore if baseline `project` SHA or SSE capture starts **before** desktop startup/picker browsing, official startup/picker writes get misattributed to probes and gate FAILs even when `R-LOC` probes are 100% clean.
   - **Solution (two-boot mode-off gate quiesce pattern — detailed in §4.2):** quiesce desktop's official startup with Registry mode **OFF** first (mode-off Registry is locked to perform zero probes and zero Registry storage I/O — `lib.rs:352-355` and `AVL-14`), take pre-probe baseline **after** startup quiesce and SSE `server.connected` handshake (proven cached `L` non-empty and stable), then turn Registry ON for a fresh client boot so **true first-load probes on `Phase::Ready`** run *after* baseline, followed by scope-switch and reconnect probe rounds. And never register rows via picker during the measured window (offline-seed Registry `state` rows per Phase 7 `07-04` protocol instead — picker also rejects nonexistent paths natively per `PITFALLS.md:1728`).
2. **Trap B — Vacuous gate pass when cold `L` is `[]` and probes never actually run:**
   - Per `DC-06` and our §1.8 cold-`L` rule, if `L` is `[]` or fails, the round settles run-level `Inconclusive` with **zero** `/api/fs/list` requests — which trivially leaves `project`/`worktree` SHA unchanged!
   - Therefore the gate MUST additionally assert **positive probe execution evidence** externally (via external loopback proxy request log or backend request log, `PITFALLS.md:1732-1740`): expected `/api/fs/list` probe requests DID occur in each round, `location[directory]` was present and a **single constant `L`** per round, `L` was **not equal to any row's probed `path`**, all visible rows (collapsed included) were requested once per round, and `maxConcurrent <= 4` (with `delayListMs = 150` in concurrency sub-check per `PITFALLS.md:1738` showing `maxConcurrent > 1` and `<= 4` overlap proof). A gate pass with `0` probe HTTP requests MUST be marked `FAIL (vacuous — zero probes dispatched)` — never counted as transport PASS. This external evidence also means **batch 8A gate can run before ANY batch 8B availability UI exists** (badge/label rendering not needed to prove transport non-mutation and request counts).

### 4.2 Exact Scratch Topology, Isolated Server DB Path & Two-Boot Sequence

**Scratch layout (all under `<sandbox>` created via `mktemp -d` under `/private/var/folders/<user-temp>/T/opencode` matching `p8-gate-XXXXXX`, outside repo):**
- `server-cwd/` = `<sandbox>/never-booted-nonproject-cwd` — plain non-git (`git -C ... rev-parse --show-toplevel` fails), **zero config files** (no `.git`, no `opencode.json`/`opencode.jsonc`, no `.opencode/`). Never passed as `location` or row `directory` — must remain **never-booted as a Location until desktop's own startup runs**, and even after desktop startup must never be a probed row directory (choose all row dirs as **siblings outside `server-cwd`** so `L` (`process.cwd()` = `server-cwd` or other cached dir) is never any row `directory`).
- Neutral row target directories (all **siblings of `server-cwd`** under `<sandbox>` so outside `L = server-cwd`; `path.normalize(dir) === dir` asserted like `07-04-SUMMARY.md:326` so POSIX `directory_key` equals `dir` without `/var` symlink alias):
  1. `neutral-a/` (non-project dir with 2 marker files — collapsed row: no `expanded` key entry).
  2. `neutral-b/` (non-project dir — expanded row `expanded: true`).
  3. `probe space & 目录-a/` (space + `&` + non-ASCII name, contains marker file — `m-3` exact un-trimmed probe target).
  4. `nonexistent-row-dir` (**intentionally never created on disk** — tests missing → `404 FileNotFoundError` → unavailable; offline Registry seed registers it cleanly because feature `registrable` is purely lexical `HostPlatform::Darwin | HostPlatform::Linux => raw.starts_with('/')` at `packages/desktop/features/workspace-registry/src/path.rs:95` and `path.rs:65` `if raw.trim().is_empty() || raw.contains('\0')` (`[verified by source]` Read at `path.rs:64-97` — verbatim line 95 `HostPlatform::Darwin | HostPlatform::Linux => raw.starts_with('/')`, line 65 check — does NOT stat disk!). Later recreated on disk mid-gate to prove immediate recovery on next probe round with zero negative-cache stickiness (`PITFALLS.md:1728,1740` recreate availability requirement).
  5. `regular-file-as-dir.txt` (**regular file created with `fs.writeFileSync`** — used directly as row `directory` so `path` is a file path testing `WrongKind` → `404 FileNotFoundError` → unavailable on live `v2.7.0`; also passes lexical `registrable` `raw.starts_with('/')` `path.rs:95` — native picker would reject non-directory/nonexistent path so offline Registry seed is the clean harness path, explicitly labeled synthetic seed).
  6. `rename-away/` (exists initially with marker file; renamed to `rename-away-moved/` on disk between rounds without updating Registry row — row `directory` must stay original path and `title` unchanged `AVL-07`, next probe `404 FileNotFoundError`).
- Official pre-archived project fixture & non-empty `worktree` fixture:
  - `official-archived/` — real directory on disk (contains a marker file so sweep/resolve path exists) that will be seeded in server `project` table with **`time_archived = 1700000000000`** (and its directory ALSO optionally included as a Registry row `path` to prove probing an archived project folder never unarchives it — verified in R3 `pureSqlTa: 1700000000000` after probing `pureArchDir` as row `path`).
  - `official-git/` — real `git init` repo on disk (local `git -C ... init -q`, file `README.md`, `git add`, commit using command-local flags `-c user.name=Neutral -c user.email=neutral@example.com -c commit.gpgsign=false commit -q -m init` — never touches global git config, never mutates repo). Used to populate a real official `project` row and **non-empty `worktree` table** (`worktree` row count `1` verified empirically in R3 via `GET /api/location?location%5Bdirectory%5D=<gitDir>` + `GET /api/worktree?projectID=<gitProjectId>` both returning `200` and `worktreeCount: 1` — label that two-call setup as scratch fixture setup done BEFORE baseline, never inside measured probe window). A `worktree` SHA over 0 rows is weak — gate precondition asserts `worktreeCountBefore >= 1`.

**Exact server SQLite DB path (`[verified by source]` + `[verified empirically on isolated v2.7.0]`):**
- `opencode serve` (`packages/cli/src/commands/handlers/serve.ts` shell read — calls `ServerProcess.run`) → `ServerProcess` sets `database: { path: databasePath(global.data) }` at `packages/cli/src/server-process.ts:115-117` (Read lines 115–117) → `databasePath` in `packages/cli/src/database-path.ts` (shell read full file) chooses:
  - `process.env.OPENCODE_DB` **if set** (first branch `process.env.OPENCODE_DB ??` — line 5), else
  - `"opencode.db"` when channel in `["latest","dev","beta","next","prod"]` or `OPENCODE_DISABLE_CHANNEL_DB` truthy/`"1"`, else `` `opencode-${OPENCODE_CHANNEL...}.db` `` (`database-path.ts` body — note default is **`.db` (`opencode.db`)**, NOT `opencode.sqlite`!).
- **`opencode.sqlite` is the DESKTOP CLIENT SQLite file**, not the server DB: Phase 7 desktop DB path is `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` (`07-04-SUMMARY.md:329` — verbatim `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`, tables `state(name, key, value, updated_at)` and `boot`, `PRAGMA application_id`).
- **Gate rule:** set **`OPENCODE_DB=<sandbox>/server-db/opencode.db`** explicitly in isolated server env so gate script always knows exact server DB path with zero channel-suffix guessing (`[verified empirically on isolated v2.7.0]` — all R2/R3 runs used `OPENCODE_DB` explicit path and `node:sqlite` opened it at exact path). Set isolated `HOME`, `OPENCODE_TEST_HOME`, `XDG_DATA_HOME`/`XDG_CONFIG_HOME`/`XDG_CACHE_HOME`/`XDG_STATE_HOME`, `TMPDIR` inside `<sandbox>/server-home/...` too so logs/cache/config never touch user profile (`07-04-SUMMARY.md:325` full isolation list). `OPENCODE_DISABLE_MODELS_FETCH=1`, `OPENCODE_SERVER_PASSWORD` and `OPENCODE_PASSWORD` both set to random per-run 24+ byte hex token, proxy env vars (`HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` + lowercase) deleted and `NO_PROXY=127.0.0.1,localhost`/`no_proxy` set.

**Topology for `local` + non-local scope-switch & fixed-port reconnect:**
- Run scratch backend B1 on fixed free loopback `<backendPort1>` (`--hostname 127.0.0.1 --port <backendPort1>` chosen via `net.createServer` port 0 closed first) spawned with `cwd = server-cwd`.
- Also run a tiny external Node `node:http` forwarding proxy on fixed `<proxyPort>` in `<temp>` per `PITFALLS.md:1734` (forwards all methods/paths/headers/bodies including `Authorization` — **logs no auth headers**; records per `/api/fs/list` request: start/end timestamps, `location%5Bdirectory%5D` decoded `L` presence/equality booleans (store hashes or booleans rather than paths in summary — store `L` string hash `sha256(L).slice(0,16)` and `rowPathIndex` mapped from pre-known neutral row set so logs contain **no path strings**!), status code, `inFlight`/`maxConcurrent`; fault toggles `delayListMs`/`untagged404`/`forceStatus`/`holdList` via `<temp>` control file from `PITFALLS.md:1734`).
  - Desktop launched with `--live --server http://127.0.0.1:<backendPort1>` (sidecar adopted scope `"local"`, client storage key bare `"workspace-registry.v1"` per `07-04-SUMMARY.md:327`) OR through proxy URL — recommend **local scope = `--server` backend direct** (or local managed sidecar omitted to avoid touching user service — never launch against user's live service!) and **non-local scope B = `http://127.0.0.1:<proxyPort>`** added via isolated `servers.json`/desktop add-server flow (`PITFALLS.md:1734` adds `http://127.0.0.1:<proxyPort>` as server in app producing non-local scope `<proxyScope>\0workspace-registry.v1` and `<proxyScope>` scope string). Having both `local` and `<proxyScope>` scopes in app lets gate genuinely switch `active_scope()` away and back (`scope_changed` branch `lib.rs:382`) and re-enter scope A.
  - Reconnect on scope A: restart backend B1 cleanly (SIGTERM own PGID → respawn `opencode serve` with SAME `--port <backendPort1>` and SAME `OPENCODE_DB` and SAME password env token) while desktop stays running → desktop SSE stream drops and reconnects → real `Incoming::Reconnected` → `registry::on_reconnected` → `session_reconnected` (`incoming.rs:177,215` — source-verified trigger path). Note `LocationServiceMap` on B1 resets to `[]` on server restart (empirical `restartColdLBeforeAnyLocationBoot: 0`), and desktop's own reconnect `picker_reads::ensure_active` (`incoming.rs:190-195`) + `ask_on_connect` (`:201`) fire **before** `on_reconnected` (`:215`) to refill `L` — still, allow one bounded settle window and verify probe round actually dispatched via proxy/backend log (non-vacuity rule §4.1 Trap B). For proxy scope B reconnect, restart B1 on `<backendPort1>` while `<proxyPort>` stays constant (`PITFALLS.md:1740` exact pattern).

### 4.3 Exact SQLite Schema Facts & Pre-Archived Official Project Seed SQL (Verified on `v2.7.0` DB)

Offline SQLite access uses Node built-in **`node:sqlite` `DatabaseSync`** (Node `v26.7.0` measured; built-in SQLite version measured **`3.53.4`** — zero npm dependencies, no `bun install`, no `sqlite3` CLI needed; Python 3 stdlib `sqlite3` used in `07-04` also works if preferred — `07-04-SUMMARY.md:329`).

**Exact `project` table columns (14 columns, measured via live `PRAGMA table_info(project)` on scratch `v2.7.0` DB and matching `packages/core/src/project/sql.ts:12-29` Read):**

| Ordinal | Column (`name`) | Type | `notnull` pragma | DDL `dflt_value` | Notes |
|---------|-----------------|------|-------------------|------------------|-------|
| 0 | `id` | `TEXT` | `0` (`pk: 1`) | `null` | `PRIMARY KEY` (`project/sql.ts:13` `id: text().$type<ProjectSchema.ID>().primaryKey()`) — SQLite reports `notnull=0` for TEXT PK so **always supply non-null `id` explicitly** |
| 1 | `worktree` | `TEXT` | `1` | `null` | Canonical absolute path (`absoluteColumn` `project/sql.ts:14`) |
| 2 | `vcs` | `TEXT` | `0` | `null` | Nullable (`null` for non-git dir) |
| 3 | `name` | `TEXT` | `0` | `null` | Nullable |
| 4 | `icon_url` | `TEXT` | `0` | `null` | Nullable |
| 5 | `icon_url_override` | `TEXT` | `0` | `null` | Nullable |
| 6 | `icon_color` | `TEXT` | `0` | `null` | Nullable |
| 7 | `time_created` | `INTEGER` | `1` | `null` | Millis (`Timestamps` `packages/core/src/database/schema.sql.ts:4-6` — Drizzle `$default` JS-side only, **no SQL DDL default**, must supply value on INSERT) |
| 8 | `time_updated` | `INTEGER` | `1` | `null` | Must supply value on INSERT (`schema.sql.ts:7-9`) |
| 9 | `time_initialized` | `INTEGER` | `0` | `null` | Nullable (`project/sql.ts:21`) |
| 10 | `time_active` | `INTEGER` | `1` | `"0"` (DDL default `0`) | `notNull().default(0)` (`project/sql.ts:22-25`) — supply explicitly anyway for deterministic seed |
| 11 | `time_archived` | `INTEGER` | `0` | `null` | Non-null means archived; `project.list` filters `isNull(time_archived)` unless `archived` query true (`project.ts:480`) |
| 12 | `sandboxes` | `TEXT` | `1` | `null` | JSON array string — `'[]'` for empty (`absoluteArrayColumn` `toDriver` `JSON.stringify(...)` at `packages/core/src/database/path.ts` shell read lines 88–98) |
| 13 | `commands` | `TEXT` | `0` | `null` | JSON text nullable (`project/sql.ts:28`) |

- `worktree` table exact columns (4 columns, live `PRAGMA table_info(worktree)` and `packages/core/src/worktree/sql.ts:7-21` Read): **`project_id`** (`TEXT`, FK references `project.id` `onDelete: cascade`, composite PK part 1), **`directory`** (`TEXT` `notnull`, composite PK part 2), **`strategy`** (`TEXT`, nullable — observed `strategy` value `null` in R3 row), **`time_created`** (`INTEGER` `notnull`, no DDL default — supply integer ms on manual insert). Composite primary key on `(project_id, directory)` (`worktree/sql.ts:20`).
- Server session table exact name: **`session_v2`** (`packages/core/src/session/sql.ts:39-40` Read verbatim `sqliteTable(` / `"session_v2"` at line 40 — NOT `"session"`!). Has `project_id` FK to `project.id` and `id` PK (`sql.ts:42`) — order by `id` for canonical hash.
- `project` wire JSON (`GET /api/project?archived=true` items) has keys `["canonical","id","sandboxes","time"]` (plus optional fields omitted when null: `name`/`vcs`/`icon`/`commands` — `packages/schema/src/project.ts:42-49` Read `Info = Schema.Struct({ id, canonical, vcs: optional(...), name: optional(...), icon: optional(...), commands: optional(...), time: Time, sandboxes: ... })`) and nested **`time`** object with keys **`active`, `archived`, `created`, `updated`** (`Time` `project.ts:33-40` Read — `archived` field name is **`time.archived`** on wire, while SQL column is **`time_archived`**!). Verified empirically seeded row read via API had `time.archived: 1700000000000`.

**Two verified seed methods for pre-archived official project row (both empirically tested on scratch `v2.7.0` DB):**

- **Method A — Pure offline SQL `INSERT` (cleanest for never-booted `server-cwd` condition; verified in R3 `p8_empirical_r3` run — `found: true`, `timeArchived: 1700000000000`):**
  1. While server running, verify DB schema exists (if brand-new DB, server creates & migrates it during startup). Then cleanly stop server (`SIGTERM` own verified PGID, await exit, `esrch` true).
  2. Open `<OPENCODE_DB>` (`opencode.db`) with `DatabaseSync(dbPath)` (server fully stopped), run:
     ```sql
     INSERT INTO project (id, worktree, sandboxes, time_created, time_updated, time_active, time_archived)
     VALUES (?, ?, ?, ?, ?, ?, ?)
     ```
     with params `("prj_neutral_archived_seed", <abs official-archived dir path>, "[]", 1700000000000, 1700000000000, 1700000000000, 1700000000000)` (`id` arbitrary unique non-`global` string; avoid `prj_` or any prefix collision with real server IDs — `"prj_neutral_archived_seed"` fixed literal fine on fresh scratch DB; `visibleProject` filter is `notLike(id, "scratch-%")` (`project/sql.ts:32` Read verbatim `notLike(ProjectTable.id, "scratch-%")`) so ID must **not** start with `"scratch-"` or `/api/project?archived=true` will filter it out — ours `"prj_neutral_archived_seed"` doesn't!). Also check no FK issue: `PRAGMA foreign_keys` only affects child tables referencing `project.id`, inserting a `project` parent row is FK-safe.
  3. `PRAGMA wal_checkpoint(TRUNCATE);`, close `DatabaseSync` cleanly. (Then optionally insert non-archived git `project`/`worktree` rows via SQL or via Method B API below to get non-empty `worktree` — using Method B below for the git project is simpler because official `Location`/`worktree` handlers compute `worktree` row fields properly.)
- **Method B — Official API project creation + offline `UPDATE time_archived` (verified in R2 and non-empty `worktree` path verified in R3):**
  - Non-archived git project for `worktree` table: start server (same isolated DB), call `GET /api/location?location%5Bdirectory%5D=<rfc3986(official-git dir)>` (Basic auth) → `200`, response `project.id` (`location` JSON `project` key object — in R2/R3 `locGit.json?.project?.id` present) and call `GET /api/worktree?projectID=<enc project.id>` → `200` (R3 observed `worktreeCount: 1` in DB afterwards; `worktree` row `strategy` `null` on main repo worktree). Then verify `server-cwd` (`server-cwd` process cwd) is **NOT** in `GET /api/debug/location` (`!entries.includes(serverCwd)`) and **NOT** in `project` table (`SELECT COUNT(*) FROM project WHERE worktree = serverCwd` == `0`) — because we only passed explicit `location[directory]=<gitDir>` and never touched bare `/api/location` or omitted `location` — server-cwd remains a never-booted Location! Record both booleans `true` in gate result JSON.
  - Pre-archived official project row (either from Method A `INSERT` before a prior server start, or create via explicit `GET /api/location?location[directory]=<officialDir>` first then stop server): while server fully stopped, run:
    `UPDATE project SET time_archived = 1700000000000 WHERE id = ?` (exact `PITFALLS.md:1723` statement — `PITFALLS.md:1723` verbatim `UPDATE project SET time_archived=1700000000000 WHERE id='<test-id>'` — verified working in R2 with `time_archived` surviving restart and all probes!). Then `PRAGMA wal_checkpoint(TRUNCATE);` and close cleanly.
  - Never run SQL `UPDATE`/`INSERT` on server DB while server process is alive (avoid WAL writer races) — always stop server cleanly first (`PITFALLS.md:1723` "with isolated server stopped"). Use `readOnly: true` when opening server DB while server IS running for online RO snapshots (`DatabaseSync(dbPath, { readOnly: true })` — verified working in R2 for pre/mid/post online snapshots on live server, and wrap snapshot queries in one read transaction `db.exec("BEGIN"); ... db.exec("COMMIT");` for multi-table consistency on live WAL DB).

### 4.4 Canonical Full-Row SHA-256 Algorithm & Baseline Timing

**Deterministic canonicalization (in-memory only — never write raw rows containing paths to disk or `result.json`):**
1. Columns normalized to plain JS objects with sorted keys (or explicit sorted column list). Normalize values deterministically: `bigint` → decimal string (`typeof v === "bigint" ? v.toString() : v`), `Uint8Array` (blobs, if any) → hex or byte-length tagged representation (our tables' columns are TEXT/INTEGER; check `typeof v === "string" || typeof v === "number" || v === null` — preserve `null` vs `0` distinction strictly — never coerce `null` to `0`!). Open `DatabaseSync` with `{ readOnly: true }` (or pass `readBigInts: false` option only after verifying Node 26 supports it — simpler: normalize `typeof v === "bigint"` in JS mapper which handles either return type!).
2. Deterministic row ordering: `SELECT * FROM project ORDER BY id` (`id` PK unique), `SELECT * FROM worktree ORDER BY project_id, directory` (composite PK unique — `worktree/sql.ts:20`), `SELECT * FROM session_v2 ORDER BY id` (`sql.ts:42` PK). (`ORDER BY` in SQL avoids relying on row insertion order.)
3. `sha256Hex = crypto.createHash("sha256").update(JSON.stringify(canonicalRows), "utf8").digest("hex")`. Record ONLY `{ count, sha256 }` plus `archivedTimeArchived` integer (`1700000000000`) and selected row count in `result.json`. Also store `columns` array names (column names are schema identifiers, not private paths — safe and verified in our outputs).
4. Verified determinism in R2/R3: reopening stopped DB multiple times with fresh `readOnly: true` `DatabaseSync` produced **identical hashes** (`hashDeterministicAcrossReopens: true` in R2) and offline post-exit hashes matched online quiesced RO baseline hashes (`projectFullRowShaMatchesPreProbeBaseline: true`).

**Baseline timing & two-boot quiesce recipe (satisfies ROADMAP criterion 2 every clause without false attribution and without vacuous pass):**
1. Spawn scratch server B1 on fixed `<backendPort1>` with `cwd = server-cwd`, `OPENCODE_DB` explicit path, isolated env + password token, proxy-free `node:http` client. Verify `pgid === child.pid` via `ps -o pgid=`. Poll `GET /api/info` until `200`. Record `debug.location` raw JSON == `[]` (`coldServerDebugLocationEmpty: true`) and offline/RO `project` rows do not include `server-cwd` (`serverCwdNotInProjectAtLaunch: true`).
2. Stop server cleanly (SIGTERM own PGID, verify `esrch`/`pgidGone`), apply Method A (or A+B) offline archived project seed & non-empty git `worktree` fixture setup (`worktreeCount >= 1` verified). Restart server on same `<backendPort1>`/DB/env; verify `/api/info` `200` and `debug.location` still `[]` before desktop launch (or after Method B's explicit `gitDir` setup, verify `server-cwd` NOT in `debug.location` — `serverCwdLocationNeverBooted: true` asserted).
3. Prepare isolated desktop `RUNE_DIRS_ROOT=<sandbox>/rune-dirs` and desktop home; do **calibration first boot** (`07-04` protocol: launch desktop binary with `--live --server http://127.0.0.1:<backendPort1> --inspect-socket <sock>` and isolated env per `07-04-SUMMARY.md:327` — `HOME`/`TMPDIR`/`XDG_*` under `<sandbox>/desktop-home`, `OPENCODE_SERVER_PASSWORD`/`OPENCODE_PASSWORD` = token, `LANG=en_US.UTF-8`, proxy vars stripped, `NO_PROXY`/`no_proxy` set) → `hello` inspect handshake → normal `quit` `{"confirm": true}` → child exit code `0` (`07-04-SUMMARY.md:328`). Now `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` exists (`07-04:329`).
4. While desktop fully exited, offline open desktop `opencode.sqlite` with `DatabaseSync`:
   - Read existing `state` rows to find exact `settings.v3` row namespace (`SELECT name, key FROM state` — `07-04` line 329 updates `settings.v3` JSON and `language` JSON rows; confirm `name` column value for those rows from live DB rather than assuming). Parse `settings.v3` JSON preserving structure; record original official non-Registry `navigation.mode` value string (and remove `enabled: false` override as in `07-04` note: keep `navigation` object shape exact as `07-04` — for Registry OFF boot set `navigation.mode` to original captured non-`"registry"` value). Write updated `settings.v3` back preserving other keys.
   - Write pre-seeded Registry document into `state` row `key = "workspace-registry.v1"` (`name = 'opencode.global.dat'` per `07-04` verbatim query `WHERE name='opencode.global.dat' AND key='workspace-registry.v1'`): JSON exact `to_json` wire shape (`[verified by source]` Read at `packages/desktop/features/workspace-registry/src/model.rs:160-167` and `model.rs:45-55`): top-level keys **`version`**, **`entries`**, **`scrollTop`**, **`expanded`** with `version` literal `"workspace-registry.v1"` (`DOCUMENT_VERSION` at `model.rs:10` verbatim `pub const DOCUMENT_VERSION: &str = "workspace-registry.v1";`). Each visible entry object has keys **`directory`**, **`title`**, **`order`** (f64, e.g. `0.0`, `1.0`), **`createdAt`** (f64 ms number) and omits **`removedAt`** when `None` (`model.rs:51-53` only inserts `removedAt` if `Some` — omit `removedAt` for visible rows to match `to_json` output byte shape!). `expanded` is an object map containing **only keys whose value is `true`** (`model.rs:165` `.filter(|(_, expanded)| **expanded)` — omit `false` keys rather than writing `false`), keyed by `directory_key(&entry.directory, platform)` (`directory_key` at `path.rs:58-60` is `normalize_directory` — for pre-normalized absolute POSIX `dir` paths with `path.normalize(dir) === dir` asserted, `directory_key === dir` as in `07-04`); collapsed rows simply have no entry in `expanded`. Use fixed integer `seed_updated_at` and assert `hex(value)` matches exact UTF-8 bytes and `updated_at == seed_updated_at`. Run `DELETE FROM boot` and `PRAGMA application_id = 0` (`07-04-SUMMARY.md:329` — prevents boot-packet `Booted` deferral from altering first-load semantics; clean `Phase::Ready` hydration from `storage_ready()` then performs **zero storage write** on hydration as verified in `lib.rs:116-152` — `storage_write_json` in `hydrate_scope` is called ONLY in `phase_tag == 2` `BootedDirty` branch at `lib.rs:113` and not in `0 | 1` branch `:116-152`!).
   - Also for scope B (`http://127.0.0.1:<proxyPort>` non-local scope) rows if pre-seeding scope B offline: `storage_key(scope)` for non-local scope is `<scope.as_str()>` + `SCOPE_SEPARATOR` `'\u{0}'` + `"workspace-registry.v1"` (`host.rs:140-144` Read: `key.push_str(scope.as_str()); key.push(opencode_kit::servers::key::SCOPE_SEPARATOR); key.push_str("workspace-registry.v1");` — NUL separator char in SQLite TEXT `key` column works in UTF-8 SQLite strings — verify `07-04`/`SUMMARY` NUL key precedent `PITFALLS.md:798` `<scope>\0...` keys). If scope B registration is added through desktop UI after baseline instead, that mutates only scope B's `workspace-registry.v1` key — to keep Registry `value` assertion simple for ROADMAP "client Registry value/`updated_at` unchanged", pre-seed scope A rows offline and for scope-switch test switch to scope B (with its own pre-seeded scope B Registry key offline too — add proxy server to `servers.json` or via app once during calibration boot so `ServerKey`/`scope` string known, then read its exact `scope` string from `state` keys or `servers` config before offline seeding both scopes' `workspace-registry.v1` rows!). Pre-seeding BOTH scopes' Registry keys offline before Boot 2 means **no registration action during measured window mutates any Registry `value`/`updated_at`** — cleanest match to strict ROADMAP "client Registry value/`updated_at` unchanged" for all seeded scopes!
5. Launch desktop **Boot 1 with Registry mode OFF** (`navigation.mode` = captured original non-Registry value) against running server B1; keep desktop open ~6–8s on foreground window until:
   - `/api/info` healthy and `GET /api/debug/location` has non-empty `L` (`L` count ≥1 — verify via direct proxy-free HTTP GET `/api/debug/location` to server — read-only, does not boot anything!). If `L` still empty after ~3s (e.g. resting on Home with `should_ask_on_connect` false and catalog `dir` non-empty? Catalog default `""` GETs normally populate it — if empty after 5s, perform ONE official UI action on scratch like clicking Home New session picker? That calls `/api/location` — only allowed OUTSIDE probes during quiesce — or set launch `--directory <neutral-non-row-dir>` on Boot 1 so `should_ask_on_connect` true via `crate::arg("--directory").is_some()` at `start_location.rs:175` → `ask_on_connect` fires bare `/api/location` on `Opened` booting `cwd` — note Boot 1 quiesce `L` population via official startup is legitimate and happens BEFORE baseline SHA!). Record how `L` became non-empty honestly in gate notes (`Boot 1 official startup populated cached L before baseline; R-LOC probes themselves never call /api/location`).
   - Verify `L` quiescent: 3 consecutive `GET /api/debug/location` reads 300ms apart return byte-identical raw JSON and non-empty array.
   - Quit desktop Boot 1 normally via inspect `quit` `{"confirm": true}` and await exit code `0` (`07-04:328`). Server **stays running** (keeps warm `LocationServiceMap` cache — avoids server-restart `L` cold wipe before Boot 2 first-load!).
6. Compute & record **pre-probe baseline** while server quiesced (server still running, no desktop attached — zero requests arriving except none): open server DB `readOnly: true` with one read transaction (`BEGIN` ... `COMMIT`) for `project` count/full-row SHA-256, `worktree` count/full-row SHA-256 (assert `worktreeCount >= 1`), `session_v2` count/full-row SHA-256, archived row `time_archived == 1700000000000`. Also read desktop client `state` `workspace-registry.v1` (and scope B key if pre-seeded) `hex(value)` and `updated_at` read-only from closed desktop DB — assert `hex(value)` equals seed hex and `updated_at == seed_updated_at`.
7. Start SSE capture on `GET http://127.0.0.1:<backendPort1>/api/event` with `Authorization: Basic <redacted>` via `node:http` (and a second SSE capture for scope B backend if scope B has its own backend — if scope B is proxy to same backend B1 one SSE stream to B1 suffices since server `project.updated` is global per backend DB/server process!). Buffer SSE frames, confirm first parsed event `type === "server.connected"` received before starting Boot 2 (`EventHandler` always sends `server.connected` as first frame — source-verified `handlers/event.ts` — waiting for `server.connected` guarantees subscription active before probes!).
8. While desktop Boot 2 fully stopped, offline update ONLY `settings.v3` `navigation.mode` to `"registry"` (`"registry"` literal string verified from `07-04` and `registry.rs:43` `NavMode::Registry` setting mode string `"registry"` — verify `NavMode` serde string in `settings/new_navigation.rs` via quick grep if quoting literal — `07-04` set `navigation.mode = "registry"` so exact string `"registry"` verified at `07-04-SUMMARY.md:329`), keep Registry `state` rows' `value` and `updated_at` byte-identical to baseline seed (rewrite exact same bytes if rewriting row, do NOT bump `updated_at`), re-run `DELETE FROM boot` and `PRAGMA application_id = 0` per `07-04` and close desktop DB.
9. Start proxy request logging for `/api/fs/list` (and capture request URLs' query params decoded in memory, summarized into non-path metrics/counts) and start SSE event window marker (`t0`).
10. Launch desktop **Boot 2** (`--live --server http://127.0.0.1:<backendPort1> --inspect-socket <sock>` — and any needed `--server`/scope B configuration from step 4) with Registry ON:
    - **First-load probes on `Phase::Ready`:** wait until probe round settles (proxy `/api/fs/list` count reaches expected `visibleRowCount` and stays flat for ~1.5s settle; on foreground uncovered window via inspect `window.foreground` read-only check so frames/wakes run). Verify proxy shows each visible row `path` (incl. collapsed rows, nonexistent row dir, regular-file row path, special-char row dir, archived-dir row path if included) probed once, single constant `location[directory]` `L` across round, `L` not equal to any row `path`, `maxConcurrent <= 4` (and `> 1` in `delayListMs = 150` concurrency check).
    - **Non-probe triggers negative check:** after first batch settles (`count == N0`), generate incremental session events via HTTP on scratch server (create session in `neutral-b` via `POST /api/session` with `id: "ses_neutral_gate_inc"`, rename it, archive/unarchive if desired — note creating session on scratch server DOES write `session_v2` AND potentially `project` row for `neutral-b`! **DO NOT create sessions via `POST /api/session` during the measured `project` SHA window if it could write `project` — our empirical round 1 showed `POST /api/session` correlated with a `project` row for `subDir`!** Instead for incremental non-probe check use a session in a directory ALREADY having a project row (e.g. `official-git` or create fixture sessions BEFORE baseline!) or use official session activity/rename on an already-existing pre-baseline session whose `project` row already exists — `session.renamed` updates `session_v2` row (`session` full-row SHA check is "server session rows unchanged" per `ROADMAP.md:81` — so incremental session event test that MUTATES `session_v2` rows would break "server session rows unchanged" criterion 2!).
      **Crucial resolution of criterion interaction:** `ROADMAP.md:81` says "server session rows unchanged". Incremental events like `session.created`/`renamed` would change `session` table! `PITFALLS.md:1739` proxy incremental test is a separate §3.4.2 check from §3.4.1 early P-08 gate — keep the two checks in separate sub-runs (or do incremental non-probe check in a separate sub-phase outside the strict session-rows-unchanged baseline window, clearly labeled!). In **batch 8A early gate** (`ROADMAP.md:81` + `PITFALLS.md:1723-1730`) stick to pure probe triggers (first-load, scope-switch, reconnect, disk rename/recreate/special paths) that never write server `session_v2` — so `session_v2` count & SHA unchanged holds strictly! Do incremental-zero-probe verification in a separate sub-run or Story/audit (Story script 4 proves pure machine `SessionChanged` zero-probe, code audit proves `session_event` no probe call, and §3.4.2 proxy incremental test is its own scenario with its own baseline). Explicitly tell planner to separate session-mutating scenarios from the §3.4.1 hash-preservation gate so criteria never contradict!
    - **Scope-switch re-entry probes:** switch active server scope from scope A to scope B (proxy scope on `<proxyPort>`) and back to scope A using official in-memory server switching (official tab/Home server switch UI via inspect or registered official command — avoid persistent Registry doc writes). Verify proxy/backend logs record one fresh deduped probe round over all visible rows on scope A re-entry and probes on scope B target B's `Server` (`probe_client` non-active/server matching verified live via request targets) with fixed `L` per round and zero `project` SHA change.
    - **Reconnect probes:** cleanly restart backend B1 on fixed `<backendPort1>` (SIGTERM own PGID → verify `esrch` → spawn new `opencode serve` with SAME `<backendPort1>`, SAME `OPENCODE_DB`, SAME password token and isolated env — new child PID with its own `pgid === child.pid` verified and tracked in `spawnedServerPids` list for final cleanup check!) → desktop stream reconnects (`Incoming::Reconnected`) → verify one fresh deduped probe round over all visible rows and `project`/`worktree`/`session_v2` invariants still hold. Also while B1 is stopped/down briefly or via proxy `delayListMs` fault mode on a separate proxy sub-check verify `Inconclusive` conservativeness (offline backend → probes `Unreachable`/`Inconclusive` never mark `project` rows or emit `project.updated`; do that fault sub-check with its own baseline or verify `project` SHA still unchanged across it since `Inconclusive` writes nothing — `Inconclusive` also never changes `project` so it CAN run inside the same window as long as nonexistent rows eventually restored — but transient `Inconclusive` preserves prior availability so external SHA/SSE invariants unaffected).
    - **Disk rename / recreate / special char checks during measured window:**
      - `fs.renameSync` on `rename-away` → trigger scope re-entry or reconnect probe round → backend/proxy logs show `path` = original `rename-away` path (proves `entry.directory` did not auto-follow rename) receiving `404` `FileNotFoundError`; row's `entry.directory` in client Registry SQLite `value` unchanged after exit (verified by `hex(value)` equality!). Rename it back on disk (or rename to recreate) → next probe round `200` immediately.
      - Recreate `nonexistent-row-dir` on disk (`fs.mkdirSync`) between rounds → next reconnect/scope-reentry probe receives `200` immediately (no 120s/300s negative-cache stickiness — verified live in §1.5!).
      - `probe space & 目录-a` renamed away & recreated between rounds → `404` then `200` on respective rounds (external proxy status log proves classification responses for exact encoded path).
      - Regular-file row path & nonexistent (before mkdir) rows consistently receive `404` with `_tag == "FileNotFoundError"` on backend/proxy log (proxy can read response JSON `_tag` from backend response body in pass-through proxy and log ONLY `status` and `_tag` field string — `_tag` strings are fixed error tags with zero path content — privacy-safe to store `_tag` and status in gate summary!).

11. After all probe rounds complete and proxy `/api/fs/list` counts flat for settle window (≥2s), quit desktop Boot 2 **normally via inspect `quit` `{"confirm": true}` and await child exit (`quit_exit_code === 0`, PID `ESRCH`)** — never SIGTERM/SIGKILL desktop (`07-04-SUMMARY.md:328`). Close SSE capture cleanly after final settle drain.
12. Clean server stop: verify own PGID(s) of currently running server process(es) via `ps -o pgid= -p <pid>` still match recorded PGID and `pid` in `spawnedServerPids` and `pgid !== process.pid`, send `SIGTERM` to `-pgid`, await exit (`exitCode: 143` with `exitSignal: null` observed on `v2.7.0` — accept `0` or `143` with process fully exited and PGID gone), verify `process.kill(pid, 0)` throws `ESRCH` for **every** spawned server PID (including pre-restart B1 PID) and `process.kill(-pgid, 0)` throws `ESRCH` for every spawned PGID.
13. **Offline post-exit verification (only after all client and server processes exited):**
    - Wait ~2.1s post-exit write-behind settle on client DB (`07-04-SUMMARY.md:329` uses ~`2.1s` post-exit write-behind settle before read-only `mode=ro` open).
    - Open server DB `readOnly: true` via `node:sqlite` `DatabaseSync` → recompute `project` count & full-row canonical SHA-256, `worktree` count & SHA-256, `session_v2` count & SHA-256, archived row `time_archived` (`SELECT time_archived FROM project WHERE id = ?` == `1700000000000`).
    - Open client `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` `readOnly: true` → run exact `07-04` query shape `SELECT hex(value), updated_at FROM state WHERE name='opencode.global.dat' AND key='workspace-registry.v1'` (and each pre-seeded non-local scope key `<scope>\0workspace-registry.v1`) → assert `value` hex and `updated_at` **byte-identical to pre-probe seed** (`seed_updated_at` unchanged — probes, availability flips, and unavailable header activations never wrote Registry storage! `AVL-09`/`AVL-10`/`AVL-14` verified externally offline).

### 4.5 Hard Pass Criteria (All Must Be TRUE) & Stop Rule

Combine `ROADMAP.md:81` criterion 2 and `PITFALLS.md:1727` pass list (ROADMAP strict client Registry `value`/`updated_at` unchanged applied):

| # | Pass condition | Evidence class & source of check |
|---|----------------|----------------------------------|
| G1 | `server-cwd` never-booted non-project cwd preconditions proven: server launch cwd non-git & no config files; pre-desktop `GET /api/debug/location` was `[]` (`coldServerDebugLocationEmpty` or `serverCwdLocationNeverBooted` true); `server-cwd` never appears in `project` table before baseline; pre-desktop neutral row dirs absent from `project` | External RO HTTP + RO SQLite on scratch DB — `[Real-host — synthetic-attendance]` |
| G2 | `project` row count AND full-row canonical SHA-256 **byte-identical** between pre-probe baseline and offline post-full-exit re-hash (also equal at mid-round online RO snapshots). `name`, `worktree`, `time_active`, `time_updated`, `icon_*`, `vcs`, `sandboxes`, `commands`, `time_archived` all inside hash | Offline `node:sqlite` `readOnly: true` + `node:crypto` SHA-256 |
| G3 | `worktree` row count (`>= 1` pre-baseline — non-vacuous table!) and full-row canonical SHA-256 **byte-identical** | Same offline SHA-256 |
| G4 | Pre-archived official row `time_archived` still **`1700000000000`** unchanged (not cleared/unarchived and not re-timestamped) | Offline SQL `SELECT time_archived` + inside `project` full-row SHA |
| G5 | **Zero `project.updated` SSE events** in SSE capture during measured probe window after `server.connected` and baseline (`projectUpdatedDuringProbes === 0` — stricter than only "attributable" and provably achievable because our live runs measured `projectUpdatedCount: 0` during pure fixed-`L` rounds!). If planner prefers reporting attributable subset, report both `projectUpdatedTotalInWindow` (expected 0) and `attributableByDirHash` — any `> 0` fails gate and halts 8B. Never assert total SSE events of all types == 0 (background `model.updated` etc. exist). | Node SSE capture of `GET /api/event` `data:` JSON frames filtered `ev.type === "project.updated"` |
| G6 | Server session rows unchanged: `session_v2` row count and full-row canonical SHA-256 byte-identical pre-baseline vs offline post-exit (fixture sessions created only before baseline; zero sessions created by probes). `POST /api/session` during window avoided so no incidental `project` row creation | Offline `session_v2` SHA-256 |
| G7 | Client Registry `workspace-registry.v1` (and each pre-seeded scope Registry key) **`hex(value)` and `updated_at` byte-identical** to pre-probe seed (`seed_updated_at`) after normal `quit` exit 0 — availability flips, probes, and scope switches wrote zero Registry document bytes (`AVL-09`/`AVL-14`) | Offline RO query `SELECT hex(value), updated_at FROM state WHERE name='opencode.global.dat' AND key=...` after ~2.1s settle (`07-04` protocol) |
| G8 | Non-vacuous probe transport verification from proxy/backend log: for each expected round (first-load, scope re-entry, reconnect), deduplicated probe count over visible rows occurred (including collapsed rows; count matches round's visible rows requested once per row per round); every probe URL had non-empty `location[directory]` equal to ONE constant `L` per round and `L` != each row `path`; special-char paths returned expected statuses (`200` existing / `404` missing after rename / `200` after recreate with zero negative-cache delay); nonexistent & regular-file paths received `404` `_tag == "FileNotFoundError"` (logged by proxy `_tag` string — never raw body paths); `maxConcurrent <= 4` (`> 1` under `delayListMs = 150` sub-check) | External proxy/backend request logs (no auth headers, no raw directory strings persisted in `result.json` — store SHA-256 path hashes or map to neutral row labels `"neutral-a"`, `"nonexistent-row"`, etc.) |
| G9 | Process & hygiene: all client quits normal inspect `quit` exit code `0`; all server stops SIGTERM on verified own PGIDs only; all spawned client & server PIDs verified `ESRCH` and PGIDs gone; all pre-existing user PIDs still alive and never signaled; zero `opencode service` commands run; `git diff --cached --name-only` empty; `result.json` contains zero personal home path substrings (harness asserts `!text.includes(process.env.HOME)` before writing) and zero token strings (asserted before writing); all scratch sandboxes and `<temp>` gate scripts deleted after summary recorded | Harness assertions + final `ps`/filesystem checks |

**Stop rule on any mismatch (`ROADMAP.md:81`, `SUMMARY.md:116`, `PITFALLS.md:1729`):**
- If `G1`–`G8` (or hygiene `G9`) fails on the early gate: **STOP batch 8B UI shipping / stop claiming REG-10 UI availability done**, record `early_gate: fail` with exact failing check IDs and neutral metrics, return to transport correction within locked `R-LOC` (`DC-06`) rules, and re-run the entire gate from fresh scratch sandboxes (`ROADMAP.md:81` "any mismatch stops the UI availability ship and returns to transport correction").
- **Never** "fix" a failed gate by switching to forbidden `location[directory]=row_dir` or `location=None`/bare `/api/location` or client `std::fs` default (those were already empirically proven to write `project` rows / violate `AVL-04`), never SQL-delete/blind-clean a real user DB (scratch sandbox DBs are simply deleted wholesale and recreated — `SUMMARY.md:116` explicitly says scratch DB rebuild, recovery never `git checkout`/`git reset`), never mutate `project` rows via SQL during the measured probe window to make hashes match.
- Record gate evidence with its explicit class **`[Real-host — synthetic-attendance]`** (per `ROADMAP.md:160` evidence classes and `SUMMARY.md:116`) and keep human-attended visual/UIA items **`pending (manual/human-attended)`** — gate pass never upgrades Story/model evidence or human attendance (`ROADMAP.md:160`).

## Pitfall & Guardrail Mapping — How Phase 8 Design Concretely Avoids Each Named Pitfall

Maps task-required pitfalls (`P-08`, `P-09`, `P-10`, `P-11`, `M-03`, `M-04`, `M-07`, `m-3`, `m-4`) plus directly adjacent `M-06`, `M-08`, `P-18`, `P-19`. Verification methods below are build/clippy/guardrails/code-audit/Story `--tree`/real-host observations — **never unit tests**.

| Pitfall | Failure mode (source cited) | Concrete avoidance in our design | Verification method (zero unit tests) |
|---------|-----------------------------|----------------------------------|----------------------------------------|
| **P-08** (`PITFALLS.md:289-337`) | `location[directory]=row_dir` boots full Location `Instance` graph → `Location.node` `persist=true` → `project.resolve` upserts `project` row, clears `time_archived` (unarchives), re-points canonical `worktree`, `project.updated` SSE; omitted `location` falls back `process.cwd()` and boots it; `list_entries` reads 120s/300s negative cache; `list_server_dir` writes 404 to negative cache and loses `_tag` | Fixed `DC-06` `R-LOC`: `L` resolved once per round ONLY from `GET /api/debug/location` (`DebugGroup` no `locationMiddleware`, `handlers/debug.ts:44` `locations.keys` pure cache key enumeration). Every `/api/fs/list` carries explicit `location%5Bdirectory%5D=<enc L>` + absolute `path` → canonical idempotent `requestRef` `instance: undefined` cache hit (`location-services.ts:171,182,224`). Uses `Server::get_json_within_with` which never touches `servers/fs` `cache::acquire` and preserves `WireError.kind.tag`. Zero `project` writes empirically proven over 2 rounds + offline hashes (`project`/`worktree`/`session_v2` SHA identical, `project.updated` = 0), while negative control `location[directory]=row_dir` added `+1` `project` row and `1` `project.updated` | **Mandatory batch 8A early real-host gate (§4)** (`project`/`worktree`/`session_v2` SHA-256 + `time_archived` + `project.updated` SSE + client Registry `value`/`updated_at`) BEFORE batch 8B UI; non-vacuous proxy request-count check. Code audit grep: zero `list_server_dir`/`list_entries`/`machine_files`/`"/api/location"` in `probe.rs` |
| **P-09** (`PITFALLS.md:341-369`) | `catch {}` catch-all marks `unavailable` on offline/timeout/401/503; `Probing` treated as unavailable collapses expanded rows on cold start/reconnect and triggers `SessionFocusRestore` focus churn | Only tagged `404` + `tag.as_deref() == Some("FileNotFoundError")` → `Missing` → `RowAvailability::Unavailable` (`forces_closed() == true`). All else (`LocationNotFoundError`, untagged 404, 401/403, 500, 503, timeout, `Unreachable`/`Dropped`/`Tls`, `NotOpenCode`/HTML wall, `Ok(None)`, decode `Err`) → `ProbeAnswer::Inconclusive(ProbeFailKind)` → `RowAvailability::Inconclusive { kind, last }`. `forces_closed()` returns `last == Unavailable` for `Probing`/`Inconclusive`, `false` for `Unprobed`/`Available`. Cold `L` failure sets `ScopeCycle::LFailed` leaving `machine.rows` untouched (`Unprobed` stays `false`). No modal/Toast ever in `AvailabilityEffect` (3 variants only: `StartProbe`/`WakeAt`/`CancelWake`) | Story script 2 (`Inconclusive preserves prior known`) expected all 5 booleans `true` via `--tree` (`UI-SPEC.md:558`); code audit `rg` confirms no `toast_say`/`toast_fail`/`open_dialog`/`storage_write_json` reachable from `availability.rs` or `probe.rs`; code audit confirms `ProbeFailKind` has zero fields (`Copy` enum) |
| **P-10** (`PITFALLS.md:373-412`, `SUMMARY.md:107-112`) | Unbounded `spawn_*` fan-out (`rune_core` pool unbounded per SUMMARY:108); `job_async` silent skip on `Fixture` returning `()`, wrong active-server binding, inline `block_on_fast` on UI thread headless; mpsc without window waker starves idle windows; `Rc`/`RefCell` captured in native `Send` future fails compile; stale-scope late replies applied; incremental events trigger probe storms | Fixed **4 dedicated `std::thread::Builder` OS threads per window** spawned once (never per row/reconnect — `WorkersState` enum `Unstarted`/`Running`/`Failed`/`Closed`), sequential blocking `block_on_fast` inside each thread → physical HTTP concurrency ≤4 structurally. Jobs carry only `Send` owned values (`Server` clone proven `Send` in §2.5, `String`/`ServerKey`/`ProbeTag`); `done` is `Mutex<Vec<ProbeCompletion>>` drained by `std::mem::take`; workers call cloned `rune::Waker` (`Arc<dyn Fn() + Send + Sync>`) **after dropping lock** on every completion. Per-job `ProbeDeliveryGuard` RAII `Drop` (modeled on `features/files/src/ops.rs:43-58` `DirBatchGuard`) + per-job `catch_unwind` (`pool.rs:389` precedent) push `Inconclusive` fallback on panic/error so slots never wedge. `probe_client == None` or pool spawn failure pushes immediate fallback completions — never stuck `Probing`. `Complete` requires `in_flight.get(&key).tag == tag` (`ProbeTag` `PartialEq` covers scope, generation, batch_epoch, row_attempt) and driver checks `registry_enabled()`/`active_scope()`/`row` still visible. Feature `availability_step` itself enforces cap 4 so Story pure trace proves cap 4 | Build (`cargo check -p opencode-desktop`) catches native `Send` errors; Story script 1 (`concurrency cap 4 over 6 rows`) and script 3 (`stale tag completions ignored`) via `--tree`; proxy real-host checks (`PITFALLS.md:1738-1744` first-load `maxConcurrent <= 4`, one deduped probe per visible row incl. 12 collapsed rows, reconnect one round, stale-scope & mode-off late replies zero effect and zero new mode-off HTTP); code audit zero `job_async` in `probe.rs` |
| **P-11** (`PITFALLS.md:416-469`) | `open` only applied in render leaving 10 consumers on raw `doc.expanded`; header click on `expanded:true` unavailable row passes `!expanded = false` → deletes `expanded` key and writes disk; visual `.disabled` only leaves action layer bypassable; header `.disabled` kills menu/drag/focus; probe deletes `expanded` on `Missing` | `State::row_open` (`expanded && !unavailable`) and `State::is_unavailable` (`forces_closed`) wired to **all 10 current consumers** (`view.rs:78,114,293,299,350,440`, `state.rs:445,460`, `lib.rs:466,489,518`, `focus.rs:260`, `sessions.rs:314` load set — exact current lines in §2.9). Layered guards: header `.on_press` after `take_drag_press` checks `is_unavailable` and returns before `set_expanded_for`; `set_expanded_in` (`actions.rs:158`) returns `false` before `apply_change` for unavailable row for BOTH `true` and `false` args; `open_draft_for` (`actions.rs:623-626`) guards `is_unavailable \|\| server_unavailable_for_draft` before `host.open_draft_in`. Header NEVER gets `.disabled`/`.aria_disabled` — only leaf quick-new gets `.disabled` + `not_allowed` (with action guard because Rune `Action::Press` can bypass `node_disabled` per `UI-SPEC.md:445`). Probes never touch `WorkspaceRegistry` doc or `to_json` or call `storage_write_json` | Code audit `rg -n 'doc\.expanded' features/workspace-registry/src` reviewed against 10-consumer table (only persistence/model uses remain); real-host gate G7 checks client Registry `hex(value)`/`updated_at` byte-identical after probes & availability flips; full `--fixture`/`--live` real-host click/Enter/Space/menu/drag/rename/remove matrix (`PITFALLS.md:1742`) in batch 8B / Phase 8 real-host checks; human UIA items stay `pending (manual/human-attended)` |
| **M-03** (`PITFALLS.md:1063-1068`) | Narrow/sidebar collapse keeps `registry_enabled()` true so `clear_disabled_state` doesn't run; triggering first probe from `view` mount (`note_rendered`) re-probes on every Standard↔Narrow resize | Probe first-load trigger lives ONLY in feature runtime `ScopeCycle::Idle` → `FetchingL` transition on strict `Phase::Ready` inside `availability::poll` from `after_stream` — **zero probe calls or availability writes from `view.rs` mount/`note_rendered`/`on_layout_tx`**. `ScopeState` (and its `availability`) survives Narrow within same scope (`scope_changed` compares `last_scope` `ServerScope` `lib.rs:382`, width change does NOT change `active_scope()`). `view.rs` is read-only for availability | Code audit grep `view.rs` has zero `run_probe_work`/`BeginRound`/`request_added_row`/`availability_step` calls; real-host resize across Narrow breakpoint (`PITFALLS.md:1067` `narrow-tabs-trigger` indicator + restore width, or inspect resize) while proxy `/api/fs/list` count stays flat `N0` |
| **M-04** (`PITFALLS.md:1070-1075` + current `session_cache.rs`) | `needs_work` disjunct uses `open_keys` while repair/retain uses `visible` (or vice versa) → `needs_work` true forever → per-frame `changed = true` and `registry_mut` slot bump every frame (WR-04 redux); dirty non-open keys stuck causing loop | Exact pairing table in §2.8: `visible_set` used for `entries`/`dirty`/`row_index` non-visible retention disjuncts AND their `.retain(...)` repairs (`sessions.rs:333-338` ↔ `:365-383`); `open_keys` used consistently for dirty-flush (`:342` ↔ `:405-417`), non-open `Requested` cancel (`:339-341` ↔ `:393-404`), unloaded/request (`:343-345` ↔ `:405-417`), stamp refresh (`:346-351` ↔ `:405-417`), `directory_trim_needed(&open_keys)` ↔ `trim_directory_entries(&open_keys)` (`:352` ↔ `:418` — internally identical candidate set per `session_cache.rs:223-228`), `ReloadState::Pending` sets `Idle` at `:385` and loops `open_keys`, `requested_keys`/`group_for_directories`/apply guards all use `open_keys`. Verified current `session_cache.rs:190-202` `cancel_request` does NOT touch `dirty` (older PITFALLS note superseded). Second `flush_loads` with unchanged inputs returns `false` | Story summary observation / real-host idle uncovered window check `slots.version(&WORKSPACE_REGISTRY)` not incrementing in steady state after probe batch settles (`SUMMARY.md:70` / `PITFALLS.md:1073` warning sign: slot version increments every frame with zero input); code audit diff pair-by-pair review of `needs_work` vs repairs |
| **M-06** (adjacent — `PITFALLS.md:1084-1090`) | Mutating pixel-visible `unavailable` in `RefCell` via `host.registry()` without touching slot → `region_with` cache never repaints badge/open state until unrelated click; or mutating on quiet ticks → stamp churn | Pure `availability_step` runs on local/`RefCell` machine state; driver compares `row_forces_closed` values over visible rows before vs after batch and calls `host.registry_mut()` **at most once per `after_stream` batch and ONLY when at least one visible row's `forces_closed` changed**. Pure queue/`in_flight`/pending bookkeeping (`L` fetch start, enqueue, quiet ticks) changes `RefCell` via `host.registry()` with **zero** slot bump. `registry::stamp` itself unchanged in structure except existing `has_expanded_rows`/`has_visible_time_rows` now read `row_open` and `health::version()` added once for `DC-16` | Real-host code/proxy observation on uncovered window: availability flip updates UI within one frame after completion drain without unrelated input; steady quiet frames with `in_flight` and zero completions bump `WORKSPACE_REGISTRY` slot version **0** times; Story summary observation reports slot version deltas separately |
| **M-07** (`PITFALLS.md:1092-1097`) | `state.scopes` `BTreeMap` never removes old scopes → availability `BTreeMap` (with `String` directory keys), queues accumulate across 20 server scopes; `VecDeque` capacity never shrinks; non-`Copy` error strings retained | `ScopeAvailability.availability` `machine.rows` pruned on `AllVisible` `BeginRound` and **`clear_rows()` called on scope leave (`poll_host_steps` `scope_changed` cleanup) and mode-off (`clear_disabled_state`)** so non-active/disabled scopes hold empty maps; `pending_single` and `active_l` cleared on leave/disable; `in_flight` and `queue` cleared by `Invalidate`. Adapter `queue` naturally tiny (≤ ~5 items by machine `in_flight` cap) and `queue.clear()` on `CancelQueued`/`Disabled` plus `if state.queue.capacity() > 64 { state.queue.shrink_to(16); }`. `done` uses `std::mem::take` on drain (replaces with capacity-0 `Vec`). `ProbeFailKind` fieldless `Copy`, `ProbeAnswer` fieldless `Copy` | Code audit verify cleanup paths call `clear_rows`/queue `clear` + `shrink_to`; Story scope-switch observation on `App` memory confirms non-active scope availability maps empty after switch (read via feature helper or Story summary string); no `size_of` locks touched |
| **M-08** (adjacent — `PITFALLS.md:1099-1113`) | Story `--tree` is text/JSON report not widget tree; clicking session/quick-new in embedded view leaves Story route mid-script; `thread_local!` statics leak across `reset`; `--script` masks delta | Pure trace runs on **Story stack-local `AvailabilityState::default()`** with fixed `now` literals inside `availability_step` events (`UI-SPEC.md:539-565`) and prints computed `summary` + `ev=` strings into Story text — no `App` slot dependency for trace. Fixture preview uses `seed_availability_for_fixture` setting explicit `ScopeCycle::Fixture` so `after_stream` never overwrites fixture rows; `'p'` steps header guard/in-memory availability with safe model actions only (never `open_session`/quick-new route change — `UI-SPEC.md:199` explicitly warns never click quick-new on available rows or session rows in Story scripts). Any new `thread_local!` added by Story (e.g. `AVL_LAST_NOTE`) must be cleared in `reset(s)` (`UI-SPEC.md` contract) | Run two separate processes on same `--variant "Availability"` base and same `--script` (`[{"t":0.2,"type":"type","text":"p"}]`) and compare `--tree` JSON stage (non-`playground-side`) byte-identical (`07-04` non-side delta method in `07-04-SUMMARY.md:202`); fresh base vs fresh `--script` single-variable delta shows expected `'p'` delta or honest no-delta note; label `[Model/Story — persists()==false]` only |
| **m-3** (`PITFALLS.md:1133-1138`) | `.trim()` before probe changes trailing-space dir; raw `dir` in URL breaks on space/`&`/`#`/`+`/`=`/non-ASCII; importing `pub(crate)` `encode_component` fails compile; probing `dir_key` instead of exact `directory` | Adapter builds URL with `opencode_search::query::percent_encode` (RFC 3986 uppercase hex over unreserved-only `query.rs:11-26`) or `crate::switcher::encode` — never `opencode_kit::client::encode_component` (`pub(crate)` `client.rs:109`). Passes exact `entry.directory` untrimmed as `path` (`directory` field in job) and `dir_key` separately as `key` for machine matching. Never `.trim()` `L` either | Live empirical already proved exact trailing-space path `200` vs `.trim()`ed `404` and space+`&`+`目录` + `!()'()*` `200` (`[verified empirically on isolated v2.7.0]`); real-host gate includes `probe space & 目录-a` and (POSIX) optional trailing-space path check via proxy URL decode equality against exact `entry.directory` |
| **m-4** (`PITFALLS.md:1140-1145`) | Storing `now`/`last_poll` into tracked `State` via `registry_mut` every frame during probe → slot version/stamp churn every frame; `deadline` sliding `now + 12` every frame never fires | `now` arrives as event field (`BeginRound.now`, `Complete.now`, `Tick.now` `f64` logical seconds) and `deadline = now + 12.0` computed **once at promotion in `promote`**, stored fixed in `Flight.deadline` — never rewritten on quiet `Tick`. Quiet `Tick` before deadline returns `Vec::new()` and leaves `state` `PartialEq` unchanged. `sync_wake_effect` emits `WakeAt`/`CancelWake` only when `min(in_flight deadlines)` changed. `ref_cell` interior updates via `host.registry()` don't bump slot; `registry_mut()` called only when visible `forces_closed` flags change | Story script 4 asserts `Tick { now: 20.0 }` idle leaves state unchanged and 0 effects; pure script variant `Tick` quiet frames deterministic across runs; real-host idle uncovered window check `slots.version(&WORKSPACE_REGISTRY)` flat while probes idle/in-flight before deadline |
| **P-18** (guardrails blind spots — `PITFALLS.md:714-770`) | Untracked `.rs` files skipped by `git ls-files` guardrails; 800 raw line cap; `TEST_PATH_RE`/`TEST_ATTR_RE` regexes; folder-shape prefix families; `.cursor` / `text-clip` / i18n `{{}}` / plural / `order.rs` / Story key collision / `App` 93/94 fields / clippy `dead_code` | Single-word stems `availability.rs` and `registry/probe.rs` (`mod probe;` inside `registry.rs`, no `registry_*` siblings, `probe` has no `_`). Every touched file ≤760 target / ≤800 hard (`actions.rs` starts at 726 → keep net add small, `sessions.rs` 497, `state.rs` 467, `lib.rs` 531, `view.rs` 552, `focus.rs` 487, `host.rs` 145 → ~165, adapter `registry.rs` 573 → ~595, new `probe.rs` target ≤500, new `availability.rs` target ≤650, `v11.rs` currently 421 → stay ≤520 per `UI-SPEC.md:479`!). Zero `#[test]`/`#[cfg(...test...)]`/mocks/asserts in Story; zero `.cursor` in feature (use `opencode_ui::widgets::not_allowed`); `UI_SMALL` text style if text badge (owned by `UI-SPEC.md`); only 2 new i18n keys in `en.json` + `zh.json` (`UI-SPEC.md:178`), `en` first/same edit; Story variant appended `("Availability", 8)` and `'p'` key only (existing `'r'`/`'v'` untouched, `order.rs` zero diff); zero `App` fields (uses `ScopeState` field and registered `PROBE_POOL` `Slot`); all `pub(crate)` fns/fields/variants called/wired and pure types `pub` exported via `pub use` | Build + feature clippy `-D warnings`, `bash scripts/guardrails.sh` 14/14 (works without missing `pwsh`!), manual untracked Node `.cjs` check (`PITFALLS.md:1396-1469` equivalent) + `rg` checks (`ROADMAP.md:156`), `git diff --cached --name-only` empty |
| **P-19** (boundary — `PITFALLS.md:774-798`) | Cross-feature crate deps, touching Core/Server/Protocol/Schema/Rune pin, raw custom HTTP `ureq` agent (breaks `net-trust` and password auth), quick-new routed into add/auto-open | Feature `Cargo.toml` unchanged (uses existing `opencode-kit`, `rune`, `serde_json`, etc.); adapter `probe.rs` uses `Server` from `probe_client` (`get_json_within_with` → `Server`'s own `agent()` with `net-trust` OS roots and Basic `auth`) — never builds `ureq::Agent` and never calls `Server::new` (`std::env::var` lint). Quick-new stays on `open_draft_for` → official `open_draft_in` when enabled, action-guarded when disabled — never routed through `add_folder_in` or UI-06 | Code audit `git diff --name-only` matches allowlist (`ROADMAP.md` allowed files only — `Cargo.toml` diff empty); `guardrails.sh` `arch-check` and `net-trust` pass; `git diff` on `Cargo.toml`/lockfiles/packages core/protocol/server empty |

---

## Validation Architecture (Nyquist Disabled & Zero-Test Policy)

**Nyquist & tests status:** `.planning/config.json:4` has `"workflow": { ..., "nyquist_validation": false }` (Read `.planning/config.json` lines 1–10 verbatim line 4). Do **NOT** create `VALIDATION.md` and do **NOT** create any automated test files/mocks/`#[test]`/`#[cfg(test)]` (`ROADMAP.md:158`, `packages/desktop/AGENTS.md` No tests). Per task boundaries, `nyquist_validation` skip and zero-test policy are honored — below is the verification architecture using **build, feature clippy `-D warnings`, wasm check, guardrails 14/14, manual untracked `.rs` check, Story `--tree` fixtures, code audit, and real-host isolated scenarios only**.

### Test / Verification Framework & Commands

All Cargo and guardrail commands run with **`cwd = packages/desktop`** (per `packages/desktop/AGENTS.md` and `PITFALLS.md:750` — never repo root with `--manifest-path`, never concurrent Cargo invocations sharing target lock — serialize checks per checkpoint).

| Property | Value |
|----------|-------|
| Framework | None (zero automated tests by policy). Verification toolchain: Cargo/rustc `1.93.1` (available), Node `v26.7.0` (available, built-in `node:sqlite` SQLite `3.53.4`), Bun `1.3.14` (available at system homebrew path — used by `web-clock.ts`), `bash` (`scripts/guardrails.sh` verified entry point) |
| Config file | None for tests. Build/lint config: `packages/desktop/Cargo.toml` workspace lints, `packages/desktop/clippy.toml`, `packages/desktop/scripts/guardrails/*` |
| Per-task quick check (serialize Cargo runs) | From `packages/desktop`: `cargo check -p opencode-feature-workspace-registry --offline` then `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` (exact commands from `PITFALLS.md:751`) |
| Full suite check at wave/phase gate (serialize, never concurrent Cargo) | From `packages/desktop`: `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` + `cargo build -p opencode-desktop --offline` + `bash scripts/guardrails.sh` (14/14 via `run.mjs` — see below for why `bash` replaces `pwsh` on this machine) + `wasm` check below + manual untracked Node `.cjs` check + `rg` checks + `git diff --cached --name-only` (must output nothing) |
| Wasm check (no `pwsh` on this machine — exact `web.ps1 -Check` equivalent) | `web.ps1:189` runs `cargo check -p opencode-web --lib --target wasm32-unknown-unknown` via `Invoke-WebCargo -SplitWasm` (`web.ps1:63-101` flags `--cfg getrandom_backend="wasm_js"`, `-C target-feature=+simd128`, `--cfg rune_wasm_split`, `-C link-arg=-zstack-size=2097152`, joined with unit separator `0x1f` in `CARGO_ENCODED_RUSTFLAGS`) then `bun scripts/web-clock.ts` (`web.ps1:194`, Read `web.ps1:189-195`). With `pwsh` absent, run equivalent from `packages/desktop` (serialize with other Cargo commands):<br>`US=$(printf '\037')` (POSIX octal `0`+`37` = unit separator `0x1f`, single backslash)<br>`CARGO_ENCODED_RUSTFLAGS="--cfg${US}getrandom_backend=\"wasm_js\"${US}-C${US}target-feature=+simd128${US}--cfg${US}rune_wasm_split${US}-C${US}link-arg=-zstack-size=2097152" cargo check -p opencode-web --lib --target wasm32-unknown-unknown`<br>`bun scripts/web-clock.ts`<br>(`wasm32-unknown-unknown` std target verified installed under rustc sysroot `lib/rustlib/wasm32-unknown-unknown`; `bun` v1.3.14 verified installed. If PowerShell `pwsh` is later installed, `pwsh scripts/web.ps1 -Check` is canonical.) |

### Guardrails & Manual Untracked Check (macOS/Linux without `pwsh`)

- **`pwsh` is MISSING on this machine** (probed `command -v pwsh` → MISSING this session). `packages/desktop/scripts/guardrails.sh` IS present and executable (`-rwxr-xr-x`, Read lines 1–24: line 24 `exec bash "$ROOT/scripts/guardrails/run-js.sh" "$ROOT/scripts/guardrails/run.mjs" "$@"` — runs the **same `scripts/guardrails/run.mjs` 14 checks** as `guardrails.ps1` per `packages/desktop/AGENTS.md`). So use **`bash scripts/guardrails.sh`** from `packages/desktop` and record its `14/14 passed` output under `[Build/check]` (if `guardrails.sh` delegates via `run-js.sh` to node/bun, `run-js.sh` handles runtime selection — script is project-canonical).
- **Manual untracked `.rs` check (`ROADMAP.md:156` + `PITFALLS.md:1392-1469`):** `guardrails.sh`/`arch-check` use `git ls-files` (`PITFALLS.md:725-726`), missing untracked `features/workspace-registry/src/availability.rs`, `apps/desktop/src/workspace/registry/probe.rs` (and untracked `v11.rs` from Phase 7). Because `git add` is forbidden, run the exact JS logic from `PITFALLS.md:1397-1465` via Node **without PowerShell**: save the inner JS (lines 1398–1464 verbatim — CommonJS `require("node:child_process")`, `fs`, `path`, `TEST_PATH_RE`, `TEST_ATTR_RE`, `countLines`, folder-family loop) to `<temp>/p8-untracked-check.cjs`, run `node <temp>/p8-untracked-check.cjs` with `cwd = packages/desktop`, require exit `0` and `manual-untracked-check: OK`, then delete `<temp>/p8-untracked-check.cjs`. This covers **all** untracked `.rs` files (`git ls-files --others --exclude-standard -z`), checking raw `<= 800` lines (`<= 760` target also recorded), zero `TEST_PATH_RE`/`TEST_ATTR_RE`, zero `use crate::*;`, feature `src/lib.rs` `#![forbid(unsafe_code)]`, and folder-shape prefix families over tracked+untracked stems.
- Plus explicit read-only `rg` checks (`ROADMAP.md:156`):
  - `rg -n 'std::time::Instant|SystemTime|#\[\s*test|#\[\s*cfg\s*\([^)]*test' features/workspace-registry/src/availability.rs apps/desktop/src/workspace/registry/probe.rs apps/desktop/src/stories/shell/workspace_registry/v11.rs` → expect **zero matches** (exit `1` from `rg` is expected/good — assert exit code `1`, not `0`).
  - Code-audit greps:
    - `rg -n 'list_server_dir|list_entries|machine_files|/api/location|std::fs|job_async|Server::new' apps/desktop/src/workspace/registry/probe.rs` → **zero matches** (only allowed URL literal is `"/api/debug/location"` via `get_json_within_with` — note `/api/debug/location` contains substring `/api/location`? Check: `"/api/debug/location"` does NOT contain substring `"/api/location"` because `"debug/"` intervenes — `rg` pattern `"/api/location"` matches bare `/api/location` path string only — safe!).
    - `rg -n 'without any availability probe' features/workspace-registry/src/sessions.rs apps/desktop/src/workspace/registry.rs` → **zero matches** (stale comments updated — `UI-SPEC.md:658`).
    - `rg -n 'availability|probe' features/workspace-registry/src/sessions.rs` → inspect matches to confirm `session_event` (`sessions.rs:130-262`) and `visible_keys` contain **zero** availability/probe calls (only `session_reconnected` availability round-request hook present).
    - `rg -n 'availability_step|run_probe_work|BeginRound' features/workspace-registry/src/view.rs` → **zero matches** (`view` never triggers probes — `M-03`).
    - `rg -n 'doc\.expanded\(' features/workspace-registry/src/` → review every remaining match is pure model/persistence/toggle preference (`model.rs`) or Story comparison, and all 10 §2.9 consumers use `row_open`/`open_keys`.

### Phase 8 Success Criteria → Verification Map (No Unit Tests)

| Phase 8 criterion (`ROADMAP.md:80-84`) | Evidence class | Automated/observable verification command or procedure (zero unit tests) | Files exist today? |
|------------------------------------------|----------------|------------------------------------------------------------------------|--------------------|
| C1 transport/K=4/cap/stale/fieldless/no idle/incremental zero-probe/only tagged 404 `FileNotFoundError` (`AVL-01..06`) | `[Build/check]` + `[Model/Story — persists()==false]` + `[Code audit]` + `[Real-host — synthetic-attendance]` (batch 8A gate & proxy) | Feature clippy `-D warnings` + `bash scripts/guardrails.sh` + manual untracked check; Story variant 8 scripts 1–4 via `--tree` (see below); code audit greps above; batch 8A early real-host gate (§4) + proxy `maxConcurrent <= 4` and request-count/stale/mode-off scenarios (`PITFALLS.md:1738-1744` — proxy scenarios run after batch 8B where UI labels needed, while batch 8A external hash/proxy scenarios run before 8B) | `availability.rs` ❌ new; `probe.rs` ❌ new; Story `v11.rs` ✅ exists (untracked, 421 lines — extend per `UI-SPEC.md` budget `<= 520`) |
| C2 early isolated real-host gate before 8B UI (`project`/`worktree` SHA + `time_archived` + SSE + sessions + client Registry unchanged) | `[Real-host — synthetic-attendance]` | Exact §4 two-boot quiesce + offline `node:sqlite` RO canonical SHA-256 + `GET /api/event` SSE `project.updated` filter + non-vacuous proxy request log procedure on isolated `opencode serve v2.7.0` | Gate script ❌ created temporarily in `<temp>` during verification and **deleted after**, never committed |
| C3 `open = expanded && !unavailable` across consumers; unavailable presentation & header click no-op (`AVL-05`/`07..10`) | `[Code audit]` + `[Model/Story — persists()==false]` + `[Real-host — synthetic-attendance]` for keyboard/click/storage; human visual/UIA items `pending (manual/human-attended)` | `rg` `doc.expanded` audit vs 10-consumer table; Story variant 8 interactive fixture `'p'` trace (`open=false` while `json_expanded=true`, `UI-SPEC.md:198`); full-app `--fixture` or `--live` (without `--playground`) inspect click/Enter/Space on unavailable header + offline `state` `hex(value)`/`updated_at` unchanged after normal `quit` (`PITFALLS.md:1742` (a)); visual/UIA contrast/a11y rows stay `pending (manual/human-attended)` (`ROADMAP.md:160`) | `view.rs`/`state.rs`/`focus.rs`/`actions.rs`/`sessions.rs` ✅ |
| C4 menu/drag/Rename/Remove/quick-new `DC-16`/cached health/open-only reload/waterline non-interference/mode-off/memory-only (`AVL-11..14`) | `[Code audit]` + `[Model/Story — persists()==false]` + `[Real-host — synthetic-attendance]` + human `pending` | `M-04` pair audit; `open_draft_for`/`set_expanded_in` guard audit; `health::get` read-only + `stamp` `health::version()` audit; real-host menu/right-click/`Shift+F10`, drag order, Rename/Remove Cancel, quick-new disabled no draft/no server session (`PITFALLS.md:1742` (b)–(e)) and mode-off proxy count flat + Registry SHA unchanged (`PITFALLS.md:1744`); human keyboard/UIA/visual items `pending (manual/human-attended)` | ✅ |
| C5 Story variant `8` (`"Availability"`, `8`), `en`/`zh` keys, build/clippy/web-check/guardrails 14/14/manual untracked check within line budgets (`AVL-14`, `DC-16`/`DC-17` dispositions) | `[Model/Story — persists()==false]` + `[Build/check]` | Story `--tree` commands below + full `[Build/check]` commands above within line budgets and manual untracked check | Story files ✅ / i18n files ✅ (`en.json`/`zh.json` edited only) |

### Story `--tree` / `--script` Commands (Verified Syntax From Phase 7 Real Runs — No Assertions Added to Code)

Run from `packages/desktop` cwd after `cargo build -p opencode-desktop --offline` (exact flags from `07-03-SUMMARY.md:122,127` and `07-04-SUMMARY.md:240-241` — verified exit `0` in Phase 7):

- Base variant 8 tree (outputs into `<temp>` external dir created with `mktemp -d`, deleted afterward):
  `./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant "Availability" --settle --at 1.0 --tree "<temp>/v8-base.json"`
  - **Use `--variant "Availability"` (name form)** — Phase 7 documented (`07-03-SUMMARY.md:127`) that numeric `--variant <n>` is **1-based sidebar index** (`--variant 8` selected 1-based index 8 = variant value `7`), so numeric form for variant value `8` would be `--variant 9` — name form `"Availability"` avoids off-by-one mistakes completely. Also select previous variants by their existing names `"Empty"`, `"Lifecycle"`, `"Damaged document"`, `"No-op guard"`, `"Sorting, fold and scroll"`, `"Path boundaries"`, `"Status & time"`, `"Scroll restore & retry"` (exact names list from `07-04-SUMMARY.md:241` + variant 7 name `"Scroll restore & retry"` at `ROADMAP.md:154`/`07-03` — names `"Empty"`, `"Lifecycle"`, `"Damaged document"`, `"No-op guard"`, `"Sorting, fold and scroll"`, `"Path boundaries"`, `"Status & time"` verified verbatim at `07-04-SUMMARY.md:241`) and verify variants `0..7` non-`playground-side` tree output unchanged except known Story-stage expected deltas (Phase 7 `07-03-SUMMARY.md:202` showed adding a variant appends Rune's own `playground-variant-*`/`playground-trigger-*` buttons inside `playground/playground-side` — scope byte-comparison to non-`playground-side`/stage elements exactly as Phase 7 `p04_story_check.cjs` did, per `07-04-SUMMARY.md:312`).
- `'p'` trigger script (`07-04-SUMMARY.md:240` script JSON shape verbatim: `[{"t": 0.2, "type": "type", "text": "v"}]` → substitute `'p'`):
  Write `<temp>/p.json` = `[{"t": 0.2, "type": "type", "text": "p"}]` via Write tool (or Node script writing `<temp>`), then run:
  `./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant "Availability" --settle --at 1.0 --script "<temp>/p.json" --tree "<temp>/v8-after-p.json"`
  (For multi-press `'p'` check add second object `{"t": 0.4, "type": "type", "text": "p"}` per `vr.json` precedent `[{"t":0.2,...},{"t":0.4,...}]` at `07-04-SUMMARY.md:240`.)
- Check `--tree` JSON text content for the 4 fixed scenario summary strings computed by pure `availability_step` (`UI-SPEC.md:557-560` expected values — our machine verified by hand-trace to produce all four):
  - `concurrency cap 4 over 6 rows -> start_first=4 start_next=1 max_in_flight=4 queued_after=1`
  - `Inconclusive preserves prior known -> probing_unavail_closed=true inconcl_unavail_kept=true probing_avail_open=true inconcl_avail_open=true first_inconcl_not_unavail=true`
  - `stale tag completions ignored -> stale_ignored=4 of=4 unchanged=true not_marked_unavailable=true`
  - `incremental and idle tick zero probe -> events=3 effects=0 starts=0 state_unchanged=true`
  - Plus interactive fixture `open=false` while `json_expanded=true` on `'p'` observation line (`UI-SPEC.md:198`). Verify via external Node checker script in `<temp>` (or `rg -qF` on exported JSON string with escaped text — external script reads JSON tree strings cleanly), then **delete `<temp>` scripts and JSON dumps before finishing** (`ROADMAP.md:145` / `07-04` temp cleanup). Label all such output `[Model/Story — persists()==false]` and never upgrade to real-host or human evidence.

### Sampling Rate (Adapted to Zero-Commit, Zero-Test Rules)

- **Per task completion (no git commit allowed — `ROADMAP.md:161`):** serialize Cargo runs → `cargo check -p opencode-feature-workspace-registry --offline` + `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` (when touching feature) and/or `cargo build -p opencode-desktop --offline` (when touching adapter), plus manual untracked check on any new `.rs` file (`git add` never used).
- **Per wave merge / batch gate:** `cargo build -p opencode-desktop --offline` + feature clippy `-D warnings` + `bash scripts/guardrails.sh` (14/14) + wasm `cargo check -p opencode-web --lib --target wasm32-unknown-unknown` (with `web.ps1` flags) + `bun scripts/web-clock.ts` + manual untracked `.cjs` + `rg` checks + Story `--tree` checks — run **once when preparing wave checkpoint, serialized, never concurrently with source edits** (`ROADMAP.md:161`, `PITFALLS.md:750`).
- **Phase gate before `/gsd-verify-work`:** all above green + batch 8A early real-host gate PASS **before batch 8B ships** + Phase 8 real-host acceptance matrix (`PITFALLS.md:1732-1744`) + code audit complete; human-attended rows explicitly `pending (manual/human-attended)` and phase gates `partial`/`human_needed` where required (`ROADMAP.md:160`).

---

## Environment Availability

Probed this session (read-only commands; zero installs run):

| Dependency | Required By | Available | Version | Fallback / Note |
|------------|-------------|-----------|---------|-----------------|
| Installed `opencode` CLI (server binary) | Live `R-LOC` server probing, isolated real-host gate | ✓ | **`v2.7.0`** (`opencode v2.7.0`, `<installed-opencode>` symlink to Mach-O arm64 `opencode.exe` npm binary) | Repo `packages/cli/package.json` manifest is `2.6.7` — `R-LOC` contracts verified identical between source and `v2.7.0` |
| `node` | Gate/proxy/Story check scripts, `node:sqlite` offline DB, `node:http` proxy-free HTTP/SSE | ✓ | **`v26.7.0`** | `node:sqlite` built-in works (`DatabaseSync` verified; SQLite `3.53.4`) — **zero npm installs needed** |
| `bun` | `scripts/web-clock.ts` in wasm check (`web.ps1:194`) | ✓ | **`1.3.14`** | Do NOT run `bun install` — root `node_modules` absent and forbidden by task rules; `bun <script>` single-file execution uses no project packages (`web-clock.ts` uses std imports — run as `bun scripts/web-clock.ts`) |
| `cargo` / `rustc` | Build, feature clippy, native check, wasm check | ✓ | `cargo 1.93.1`, `rustc 1.93.1` | `cargo` is symlink to rustup shim; `wasm32-unknown-unknown` std target **installed** in rustc sysroot `lib/rustlib/wasm32-unknown-unknown` |
| `git` (read-only commands only) | Manual untracked `git ls-files`, diff audits | ✓ | `git version 2.50.1` | Read-only only: `git status`, `git diff`, `git ls-files` — NEVER `git add`/`commit` |
| `bash` | `scripts/guardrails.sh`, shell harness | ✓ | GNU bash `3.2.57` (macOS default `/bin/bash` 3.2 — avoid bash 4+ associative arrays in gate shell snippets; use Node `.mjs` scripts for harness logic!) | Use Node `.mjs`/`.cjs` scripts for complex gate logic (cleaner than bash 3.2) |
| `pwsh` (PowerShell) | Only if running `guardrails.ps1` / `web.ps1` directly | ✗ **MISSING** (`command -v pwsh` empty) | — | **Use `bash scripts/guardrails.sh`** (runs identical `scripts/guardrails/run.mjs` — verified `guardrails.sh:24`) for guardrails 14/14; for wasm check use exact cargo + `bun scripts/web-clock.ts` equivalent with `web.ps1` flags in Validation table above |
| `python3` (optional) | Alternative SQLite offline reader | ✓ (available on macOS; not required since `node:sqlite` verified) | — (not version-probed — `node:sqlite` used instead) | Prefer verified `node:sqlite` |
| Root repo `node_modules` | N/A — must NOT install | ✗ absent (task states absent; do not `bun install`) | — | All gate scripts use Node built-ins only; feature/adapter builds use existing Cargo crates already in Cargo.lock (`--offline`) |

**Missing dependencies with no fallback:** none blocking (both `pwsh`-only commands have exact verified non-PowerShell equivalents above).
**Missing dependencies with fallback:** `pwsh` → `bash scripts/guardrails.sh` + explicit cargo/`bun scripts/web-clock.ts` command.

---

## Security Domain

`security_enforcement` is not present in `.planning/config.json` (file read in full — only `workflow` and `planner` keys exist), so security domain is included (default enabled). Relevant ASVS categories for a desktop client background HTTP probe feature with Basic-auth loopback/remote servers:

### Applicable ASVS Categories (ASVS 4.0 / 5.0 topic mapping)

| ASVS Category | Applies? | Standard Control in This Phase |
|---------------|----------|--------------------------------|
| V2 Authentication (`V2.1` / HTTP Basic credential handling) | **Yes** | Reuse existing `Server` credentials resolved by `probe_client` (`live_server_cloned`, `own_server`, `server_for` → `HttpBase::apply_auth` / `with_basic_auth` setting `Basic base64(opencode:<password>)`) and `Server::dress` / `dress_with_limit` `Authorization` header attachment (`http.rs:584-586`, `:611-613`). Never accept `Bearer`/`x-opencode-password` from server assumptions; never read `OPENCODE_SERVER_PASSWORD` ad hoc in `probe.rs` (`Server::new` env read avoided for multi-server correctness and `disallowed_methods` lint). Never log credentials/headers in proxy or harness (`PITFALLS.md:1734` proxy logs no auth headers) |
| V3 Session Management | No (no client session creation; probes read-only `GET`) | Probe never creates server sessions (`POST /api/session` never called by probe — empirically `session_v2` unchanged). Server Basic/session tokens left untouched |
| V4 Access Control (`401`/`403` handling) | **Yes** | `401` → `ProbeFailKind::Auth` (`Inconclusive`), `403` → `ProbeFailKind::Forbidden` (`Inconclusive`) — never mark folder missing on auth failure (`AVL-06`). Auth exemption list (`authorization.ts:109-137`) not relied upon — `probe.rs` always uses authenticated `Server` handle |
| V5 Input Validation & Encoding | **Yes** | Exact `entry.directory` RFC 3986 percent-encoded via `opencode_search::query::percent_encode` (`query.rs:11-26`) for query parameter `path` and `L` for `location[directory]` — prevents query-parameter injection (`&`, `=`, `#` encoded). No `.trim()` on directory paths. `decode_fs_list` validates JSON + top-level `data` array shape before `Ok`; all decode errors map to `Inconclusive` (`NotOpenCode`/`BadBody`). `L` strings taken verbatim from server's own `locations.keys` canonical `Ref` — never client-normalized or fabricated |
| V6 Cryptography / TLS Trust | **Yes** (HTTPS remote servers) | Never hand-roll TLS or crypto: `get_json_within_with` uses `Server`'s shared `ureq` agent configured via `net-trust` OS root store (`net_trust` guardrail `packages/desktop/AGENTS.md` & `scripts/guardrails/net-trust.mjs` — raw custom `ureq::Agent` forbidden by P-19). No `danger_accept_invalid_certs` or verification disabling. `Directory key` hashing in gate uses SHA-256 for integrity comparison only (integrity check, not secrets) |
| V7 Error Handling & Logging (privacy & error taxonomy) | **Yes** | Runtime stores ONLY fieldless `Copy` `ProbeFailKind` and `Copy` `ProbeAnswer` — no `WireError` (`path` includes query, `message` embeds `Directory not found: <full path>` at `handlers/fs.ts:42` and `Location not found: <...>` at `location.ts:33`). Never log `WireError` via `Display`/`Debug` (`wire_error.rs:222-229` prints full `method path: kind`). `ProbeItem`/`ProbeCompletion` DTOs omit `Debug` where strings/paths are fields; Story prints fixed labels/counts only |
| V13 / API & Web Service (server-side GET side effects / confused deputy) | **Yes** | `GET /api/fs/list` `locationMiddleware` performs Location `Instance` build with `project.resolve(persist=true)` DB writes on cache miss (`location.ts:31-32`, `project.ts` upsert/unarchive) — classic unsafe side effect behind GET. Mitigated strictly by `R-LOC` cached `L` `RcMap` hit proof (`DC-06`), never omitting `location` or passing row dir, and verified by mandatory pre-UI real-host full-row `project`/`worktree` SHA + `time_archived` + `project.updated` SSE gate |

### Known Threat Patterns for This Stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Spoofed proxy/captive-portal `404` HTML or non-JSON body (or untagged 404 on unknown route) misclassified as `Folder unavailable` | Spoofing / Tampering | `explanation` only extracts `_tag` when `is_json(content_type)` (`wire_error.rs:395,420-423`); `tag` field of `WireKind::Status` must be `Some("FileNotFoundError")` exactly (`tag.as_deref() == Some("FileNotFoundError")`) with `status == 404`. Untagged proxy 404 (`content-type: ""`, 0-byte body empirically → `tag: None`) and HTML `404` classify `Inconclusive` (`AVL-06`) — never `status == 404` alone |
| Auth wall / `401` / `403` / HTML SSO login page misclassified as missing directory (or `503` overload collapsing sidebar) | Spoofing / Denial of Service | `401`/`403`/`503`/`NotOpenCode` all → `Inconclusive` preserving prior `last`; `Probing` carries `last` so in-flight rechecks never collapse open rows or trigger `SessionFocusRestore` focus theft (`P-09`) |
| Background probe mutation of official `Project` rows / unarchiving hidden projects / re-pointing `worktree` / broadcasting `project.updated` | Tampering / Repudiation (unattributed server state mutation) | `R-LOC` fixed cached `L` (`RcMap` `idleTimeToLive: Duration.infinity` hit → `Location.node`/`project.resolve` never executes) + `get_json_within_with` bypasses negative cache; negative control proved non-`L` `location` boots and writes while fixed `L` probes produce 0 SHA change & 0 `project.updated` SSE; mandatory early real-host gate blocks UI ship on any mismatch |
| Probe storm starving UI or network / reconnect fan-out exceeding K=4 (`DoS`) | Denial of Service | Fixed 4 native OS threads / 4 wasm lanes per window (structural HTTP concurrency ≤4, zero per-row `spawn_*`), feature pure cap 4 on `in_flight`, single-flight dedupe by `dir_key`, triggers restricted to `Phase::Ready` first load, reconnect, scope re-entry, add/restore — zero timers in idle, zero incremental-event probing, 10s HTTP timeout + 12s logical backstop |
| Stale async completion from old scope/server/generation/mode-off applied to current scope (cross-scope data/availability bleed) | Tampering | `ProbeTag` full-field equality (`scope`, `generation`, `batch_epoch`, `row_attempt`) checked inside pure `Complete` (`flight.tag == tag` and key present in `in_flight`/`rows`) + driver `registry_enabled()`/`active_scope()`/visible-row checks + `Invalidate`/round reset clearing `in_flight` and bumping epoch + adapter epoch skip of unstarted queued jobs before HTTP |
| Secrets or private path leakage through error strings, `Debug`, logs, proxy capture, or persisted `workspace-registry.v1` | Information Disclosure | Fieldless `Copy` `ProbeFailKind` only persisted in memory; `WireError` dropped immediately inside pure classifier; `workspace-registry.v1` `to_json` untouched and offline gate asserts `value`/`updated_at` unchanged; harness `result.json` asserted free of personal home path prefixes and tokens and temp sandboxes/scripts deleted after run; `ServerKey`/`ServerScope` `Debug` already redact URL userinfo (`key.rs:21,76`) |
| Thread worker panic killing resident worker or poisoning `Mutex` (`Condvar` cascade) causing stuck `Probing` | Denial of Service | Per-job `catch_unwind(AssertUnwindSafe(...))` (`pool.rs:389` precedent) keeps all 4 resident threads alive; poison-tolerant `.lock().unwrap_or_else(PoisonError::into_inner)` and `cv.wait(...).unwrap_or_else(\|e\| e.into_inner())` avoid unwrap panics; RAII `ProbeDeliveryGuard` pushes `Inconclusive` fallback on unwind/drop and calls `waker()` outside lock; 12s machine `Tick` logical deadline backstop recovers any lost completion |
| wasm32 cooperative lane starvation via blocking `Condvar` or timer polling | Denial of Service (UI freeze) | Never use `std::thread`/`Condvar` on wasm32; `poll_fn` + per-lane `Waker` slots park lanes with zero CPU/timers, browser `fetch` non-blocking, no `RefCell`/`Mutex` guards held across `.await` (`clippy::await_holding_lock`/`await_holding_refcell_ref` enforced at `deny`) |

---

## Current-Repo vs Earlier Research Reference Drift (`State of the Art` for This Codebase)

Earlier `.planning/research/*` docs were written before Phases 6 and 7 executed and against slightly older helper layouts. Below is what changed and what Phase 8 planner/executor must use instead (all current facts verified this session):

| Topic | Earlier research statement | Current verified fact (`[verified by source]`) & impact on planner |
|-------|----------------------------|--------------------------------------------------------------------|
| `sessions.rs` size & `flush_loads` / `session_reconnected` lines | `sessions.rs` 789 lines, `session_reconnected` at `sessions.rs:527-545`, `flush_loads` at `:570` (`SUMMARY.md:56,63`, `PITFALLS.md:424`) | `sessions.rs` is now **497 lines** (Read): `session_reconnected` at **`sessions.rs:266-284`** (generation bump `:276`, stale comment `:264-265`), `flush_loads` at **`sessions.rs:293-497`** with explicit Phase 8 seam comment at **`:297-299`**, `session_event` at **`:130-262`**, `expanded_changed` at **`:57-127`**. Huge line headroom restored (~263 free to 760). |
| `rendered_session_owner` location | `row_view.rs:157` (`PITFALLS.md:434`, `SUMMARY.md:148`) | Moved to **`focus.rs:251-271`** (`if key.is_empty() \|\| !doc.expanded(&key)` at **`focus.rs:260`**, Read). `row_view.rs` is now 139 lines with only `session_rows` markup (zero `doc.expanded` in `row_view.rs`). `focus.rs` also holds `visible_directory_keys` (`:288-301`) and `restored_target` (`:71-80`). |
| `session_cache.rs` extraction & `cancel_request` / `ReloadState` | `RowLoad`/`SessionStore` inside `sessions.rs`; `cancel_request` re-inserts non-empty rows into `dirty` (`PITFALLS.md:1072`) | Extracted into **`session_cache.rs`** (433 lines) with `pub(crate) use crate::session_cache::{ReloadState, RowLoad, SessionStore};` re-export in `sessions.rs:12` (Read `sessions.rs:12`). Current `cancel_request` at `session_cache.rs:190-202` sets `Unloaded` or `Loaded` and **does not touch `dirty`** — rely on current source, not outdated M-04 sub-warning; keep exact `needs_work` ↔ repair set pairings from §2.8. |
| `after_stream` registration & `prepare` clock | SUMMARY proposed adding `after_stream` and fixing `prepare(host, 0.0, ...)` (`SUMMARY.md:71,301`) | **Already implemented in Phase 7:** `lib.rs:329-349` `pub fn after_stream(host, now, tx)` exists; adapter `registry.rs:565-571` registers `"workspace_registry.after_stream"` at `DERIVE_TIMELINE` with `.after_all(&["tick.stream", "jobs.poll"])`; `prepare(host, now)` takes `now: f64` (`lib.rs:447`) and adapter `sync(s)` uses `let now = s.clock();` (`registry.rs:47-50`, Read). Phase 8 only calls `availability::poll` inside existing `after_stream` — **zero scheduler registration edits**. |
| `actions.rs` visibility of `apply_change`/`add_folder_in`/`is_current` and sizes | Phase 7 planned making them `pub(crate)`; `actions.rs` 734 lines | Already `pub(crate)` at `actions.rs:178` (`apply_change`), `:260` (`add_folder_in`), `:286` (`is_current`) — Read verified. `set_expanded_in` (`:158`) and `register_in` (`:96`) are still private `fn` — edit hooks **inside** `actions.rs` so no visibility change needed. `actions.rs` is **726 lines** → net add budget ~15–25 lines to stay ≤760 target (≤ ~746 recommended). |
| `LocationServiceMap` file path | SUMMARY cited `packages/server/src/location-services.ts` | File does not exist — implementation is **`packages/core/src/location-services.ts`** (`location-services.ts:47` `buildLocationServiceMap`, `:171` `idleTimeToLive`, `:182` `at`, `:250` `keys` — Read). |
| `explanation` file path | Prompt/research referred to reading `explanation()` in `client/http.rs` | `explanation` is defined in **`crates/opencode-kit/src/wire_error.rs:393-418`** (Read); `client/http.rs` imports it at **`http.rs:24`** and calls it at **`http.rs:656`** inside `refusal` (Read). Both files cited accurately. |
| Server DB filename | Some docs loosely say server `opencode.sqlite` | Server DB default filename is **`opencode.db`** (or `opencode-<channel>.db` depending on `OPENCODE_CHANNEL` — `packages/cli/src/database-path.ts` shell read) and `OPENCODE_DB` env overrides it (`database-path.ts` line 5). Desktop client DB is `opencode.sqlite` under `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` (`07-04-SUMMARY.md:329`). Use `OPENCODE_DB` explicit scratch path. |
| `project` row `time_archived` & wire shape | Gate seed mentions `time_archived` SQL column | SQL column is `time_archived` (`project/sql.ts:26`); wire JSON path in `GET /api/project` items is **`time.archived`** (`packages/schema/src/project.ts:33-49` Read; verified live `timeArchived: 1700000000000` on `item.time.archived`). |
| Live CLI vs repo version | N/A | Installed `opencode` is `v2.7.0`; repo `packages/cli/package.json` is `2.6.7` — all `R-LOC` contracts verified matching. |
| `pwsh` availability on this machine | ROADMAP criteria name `pwsh scripts/guardrails.ps1` / `pwsh scripts/web.ps1 -Check` | `pwsh` is **not installed** on this machine; `bash scripts/guardrails.sh` (present & executable, runs same `run.mjs`) and explicit `web.ps1 -Check` cargo + `bun scripts/web-clock.ts` equivalent (with `web.ps1` rustflags) are verified runnable replacements on macOS. In final phase verification record the exact substitute commands used alongside ROADMAP names (`[Build/check]` evidence honest labeling). |

**Deprecated / rejected approaches (do not revive during planning or execution):**
- `list_server_dir` / `list_entries` / `Server::list_directory` / `machine_files` for probing (`fs.rs:121,204`, `RequestError` tag loss, negative-cache pollution).
- Bare `GET /api/location` or omitted `location[directory]` or `location[directory]=row_dir` as probe or fallback (`location.ts:73-85`, empirically booted `cwd`/`row_dir` and emitted `project.updated` and wrote `project` rows).
- Client `std::fs` probe branch on `is_local()` (wrong disk on tunnels/WSL/remote, unavailable on wasm, violates `AVL-01`/`DC-06`).
- Per-row `spawn_boxed_background`/`spawn_async` or `App::job_async` for probes (unbounded pool / silent fixture skip / headless UI-thread inline execution — `SUMMARY.md:108-109`, `P-10`).
- `futures::executor::block_on` / `futures` channels (`futures` crate not a direct dependency — use `std` + `opencode_kit::async_task::block_on_fast` on native and `std::future::poll_fn` + `wasm_bindgen_futures::spawn_local` on wasm).
- Timer-based `L` retry loops (`wake_at_key(now + 1.0)` × N on failed base location — conflicts with `AVL-06` "failed base-location resolution ... no hot retry timer" literal wording; default zero retry, next allowed round trigger re-fetches `L`).
- `probe_client` on feature `host.rs` trait returning `opencode_kit::client::Server` (unnecessary coupling of feature trait to HTTP client type — keep `probe_client` private in adapter `probe.rs` with `run_probe_work`/`drain_probe_completions` fieldless/DTO bridge on trait).

---

## Sources

### Primary (HIGH confidence — read via Read tool / verified in local source and isolated live runs this session)
- Protocol & Schema: `packages/protocol/src/api.ts` (`:169-211` middleware attachments and `.middleware(Authorization)`), `packages/protocol/src/groups/debug.ts` (`:44-66`), `packages/protocol/src/groups/fs.ts` (`:9-14,35-67`), `packages/protocol/src/groups/location.ts` (`:6-44`), `packages/protocol/src/groups/server.ts` (`:43-55` `"/api/info"`), `packages/protocol/src/groups/session.ts` (`:145-164` `session.list` `{data, cursor}`), `packages/protocol/src/groups/event.ts` (`:46-80` `/api/event` and `types`), `packages/protocol/src/errors.ts` (`:5-9,41-45,65-72,130-137`), `packages/schema/src/location.ts` (`:9-36` `Ref`/`PublicRef`/`response`), `packages/schema/src/event.ts` (`:128-149` `ephemeral` envelope — shell read), `packages/schema/src/project.ts` (`:33-62` `Time`/`Info`/`Updated` — shell read for 61), `packages/schema/src/project-id.ts` (shell read).
- Server: `packages/server/src/middleware/authorization.ts` (full 147 lines Read), `packages/server/src/auth.ts` (full 104 lines Read), `packages/server/src/middleware/etag.ts` (full 115 lines Read), `packages/server/src/fetch.ts` (Read `middleware` `:33-42`), `packages/server/src/routes.ts` (`:78-287` Read), `packages/server/src/location.ts` (`:1-110` Read — `locationErrors`, `response`, `requestRef`, `layer`), `packages/server/src/handlers/fs.ts` (`:16-50` Read), `packages/server/src/handlers/debug.ts` (full Read — `debug.location` `locations.keys`), `packages/server/src/handlers/project.ts` (shell read `project.list`), `packages/server/src/handlers/event.ts` (shell read — `server.connected` frame & heartbeat), `packages/server/src/event-feed.ts` (`:43-45` `frame` shell read), `packages/server/src/auth.ts` `ServerAuth` rules, `packages/server/src/handlers/server.ts` (shell read `server.info`).
- Core: `packages/core/src/filesystem.ts` (`:100-224` Read — `mapMissing` `WrongKind`→`NotFoundError` `:119`, `list` `:197-215` outside-`L` allowed), `packages/core/src/environment/local.ts` (`:25-99` Read — `list` `stat` follow=true + `WrongKind` `:63-64`), `packages/core/src/location.ts` (`:1-50` Read — `persist` `:31` and `project.resolve` `:32`), `packages/core/src/location-service-map.ts` (`:1-89` Read — `key`/`canonical` `:67-87` and `Interface.keys`/`instances`), `packages/core/src/location-services.ts` (`:40-279` Read — `boot` private vs default `:109-112`, build callback `listeners` `:127-128`, `idleTimeToLive: Duration.infinity` `:171`, `at` `:182`, failure `inner.invalidate` `:158`, `get` `:224`, `invalidate` `:243-244`, `keys` `:250`), `packages/core/src/project/sql.ts` (Read — `ProjectTable`, `visibleProject` `notLike("scratch-%")` `:32`), `packages/core/src/project.ts` (`:476-485` `list` SELECT Read), `packages/core/src/worktree/sql.ts` (Read — `worktree` 4 columns + PK), `packages/core/src/session/sql.ts` (`:38-52` Read — `"session_v2"` table name), `packages/core/src/database/schema.sql.ts` (Read — `Timestamps`), `packages/core/src/database/path.ts` (shell read `absoluteColumn`/`absoluteArrayColumn` JSON encoding), `packages/core/src/database/database.ts` (shell read `WAL` and path join).
- Desktop feature & adapter (`packages/desktop` cwd-relative under repo):
  - Feature: `Cargo.toml` (Read), `src/host.rs` (Read full 145 lines), `src/lib.rs` (Read full 531 lines), `src/state.rs` (Read full 467 lines), `src/sessions.rs` (Read full 497 lines), `src/actions.rs` (Read full 726 lines), `src/view.rs` (Read ranges 60–199, 275–454, 451–490 and `rg` key helpers 35–49), `src/focus.rs` (Read 230–309 and shell read `restored_target`/`row_focus` 60–90), `src/row_view.rs` (Read full 139), `src/model.rs` (Read 1–85, 155–184, 215–279), `src/project.rs` (Read full 57), `src/path.rs` (Read 58–107), `src/scroll.rs` (Read 270–369), `src/session_cache.rs` (Read 30–74 and shell reads `request_row`/`cancel_request`/`directory_trim_needed`/`trim_directory_entries`/`clear`/`rows_for`), `src/dialog.rs` (shell read `not_allowed` 40–55).
  - Adapter & kernel: `apps/desktop/src/workspace/registry.rs` (Read full 573 lines), `apps/desktop/src/workspace/servers/registry.rs` (Read 1–65, 530–569), `apps/desktop/src/workspace/servers/runtime.rs` (Read 90–219, 305–389, 390–474, 475–519), `apps/desktop/src/workspace/servers/health.rs` (Read 1–140, 140–219, 692–796 — `get` `:178`, `version` `:201`, health `probe` `/api/location` home branch `:781-787` native / `:717-726` wasm), `apps/desktop/src/workspace/lifecycle/start_location.rs` (Read 180–224 + shell read `should_ask_on_connect` 165–188 and callers), `apps/desktop/src/workspace/lifecycle/launch/boot.rs` (Read 225–246 — `initial_server`, `TIER0_READS`), `apps/desktop/src/workspace/lifecycle/jobs.rs` (shell read 735–756 `sync_active_stamped` at `:749`), `apps/desktop/src/workspace/lifecycle/restore.rs` (`wrap_persist_waker` `rg` context 204–210), `apps/desktop/src/plugin_host/services/session_peer.rs` (Read 95–144), `apps/desktop/src/session/pages/worker/pool.rs` (Read 13–22, 100–159, 325–400 — thread builder, `PoisonError::into_inner`, `cv.wait_timeout`, `catch_unwind`, `block_on_fast`), `apps/desktop/src/session/pages/worker.rs` (Read 385–398 `with_abort_tag_async` tuple destructure), `apps/desktop/src/workspace/servers/sidecar/process.rs` (`current_dir(home)` `rg` `:107,271`), `apps/desktop/src/kernel.rs` (Read 1–40 `live_server_cloned` and 177–206 `AppEnv for App`), `apps/desktop/src/app.rs` (Read 30–69 `Source` and 480–524 `Source::Live` assignment, `live()`/`persists()` `rg` `:592,594`), `apps/desktop/src/session/events/incoming.rs` (shell reads `190–245`, `Reconnected` `177`, `on_reconnected` `215`, `ask_on_connect` `201,239`), `apps/desktop/src/session/events/react.rs` (shell read `270–346` — `registry::on_session_event` called at `:346` for non-streaming-noise events), `apps/desktop/src/workspace/servers/registry.rs` (`server_for` Read `543-569`), `apps/desktop/src/workspace/servers/adapter.rs` (`registry_list` `686-688`, `runtime_active` `705-707` shell reads), `apps/desktop/src/workspace/servers/health.rs` (`version` `200-201` Read).
  - Crates & manifests: `crates/opencode-kit/src/client/http.rs` (Read 255–294, 415–544, 575–719, 720–787), `crates/opencode-kit/src/client/http/native.rs` (Read 1–219), `crates/opencode-kit/src/client.rs` (Read 105–114, 270–454 — `Server` fields, `with_scope`, `with_basic_auth`, `with_remote_files`, `is_local`), `crates/opencode-kit/src/wire_error.rs` (Read full 432 — `WireError`/`WireKind`, `explanation` `:393`, `is_json` `:420`, `transport`), `crates/opencode-kit/src/async_task.rs` (Read 1–280, 395–474 — `try_block_on_ready`, `block_on_fast` `:47`, `spawn_*`, `async_queue` bounds), `crates/opencode-kit/src/servers/key.rs` (Read 1–140 — `ServerKey`, `ServerScope`, `SCOPE_SEPARATOR`), `crates/opencode-kit/src/servers/fs.rs` (Read 108–147, 195–239 — `cache::acquire` in helpers), `crates/opencode-kit/src/servers/probe.rs` (Read 218–232 `ProbeResult`, shell read `apply_auth` 176–181 and `loopback_origin` 192–202), `crates/opencode-servers/src/health.rs` (Read 1–60, 444–458 and shell read 168–245, 506–517 — `Health` `:19-27`, `UNREACHABLE` `:30`, `is_failed` `:451-453`, `indicator` 506–517), `crates/opencode-search/src/query.rs` (Read 1–45 `percent_encode`), `features/switcher/src/lib.rs` (Read 548–567 `encode`), `crates/opencode-servers/src/registry.rs` (`local` 93–99 shell read), `apps/desktop/Cargo.toml` (Read full 209 lines), `packages/desktop/Cargo.toml` `[workspace.lints]` & `clippy.toml` (shell read full), `crates/opencode-kernel/src/host.rs` (Read 1–65 `AppEnv` `waker`/`clock`/`is_live`), `crates/opencode-kernel/src/slots.rs` (Read 385–402 `untracked`/`try_untracked` — note `untracked` panics if slot unregistered `:389`, use `try_untracked`), `crates/opencode-kernel/src/lib.rs` (`add_close` `:205` shell read), `crates/opencode-kernel/src/scheduler/types.rs` (`CloseFn<S> = fn(&mut S)` `:48` shell read), `crates/opencode-ui/src/widgets.rs` (`not_allowed` 42–44 shell read), `crates/opencode-i18n/src/lib.rs` (Read 55–100 `t!`/`I18N` + 1–54), `crates/opencode-i18n/locales/rune/en.json` & `zh.json` (`rune.registry.*` keys via `rg -o`, `official/en.json:1676`/`official/zh.json:933` `session.error.unreachable` via `rg`), `scripts/guardrails/tables-check.mjs` (`unknown key` `:231`, coverage `:237-250` `rg`), `scripts/guardrails.sh` (Read full 24 lines — `run.mjs` `run-js.sh` `:24`), `scripts/web.ps1` (Read 180–207 `cargo check -p opencode-web --lib --target wasm32-unknown-unknown` and `bun web-clock.ts` + `rg` `Invoke-WebCargo` 63–103), `scripts/web-clock.ts` (`rg` regexes lines 55–62).
  - Pinned Rune / cargo registry (local source, read-only): `Rune:rune-core/src/lib.rs:153` (`pub type Waker = std::sync::Arc<dyn Fn() + Send + Sync>;`), `Rune:rune-core/src/web_promise.rs:18`, `Rune:rune-i18n/src/i18n.rs:133-139,353-358` (`text`/`text_in`/`get` fallback chain — shell `sed`/`rg`), `crates/ureq-web/src/abort.rs` (Read 95–129 `with_abort_tag_async` → `(F::Output, bool)` at `:99`, `abort_tag_prefix` at `:118`, shell `sed` `register_in_flight_abort` 60–95 and `ABORT_TAG` refs) and `crates/ureq-web/src/lib.rs:26` (re-export) & `:615,638` (`register_in_flight_abort` call sites) & `crates/ureq-web/Cargo.toml` (package `ureq-web`), `wasm-bindgen-futures-0.4.79/src/lib.rs:14` (`pub use js_sys::futures::{..., spawn_local, ...}`) and `js-sys-0.3.106/src/futures/mod.rs:107-110` (`spawn_local` `F: Future<Output = ()> + 'static` — local cargo registry files, read-only).

### Empirical Primary Evidence (isolated live `opencode v2.7.0` runs — deleted sandboxes, outputs read this session)
- Three isolated Node harness runs (`p8_empirical.mjs` R1, `p8_empirical_r2.mjs` R2, `p8_empirical_r3.mjs` R3 — Node `v26.7.0`, `node:http`, `node:sqlite` SQLite `3.53.4`, `node:crypto`, `node:child_process`) spawning installed `opencode serve` `v2.7.0` (`<installed-opencode>`) with own PGIDs (`pgid === pid` verified via `ps`), random passwords in memory, isolated `HOME`/`XDG_*`/`TMPDIR`/`OPENCODE_DB`, proxy env stripped and `NO_PROXY` set, plus one negative-control server (`p8-research-neg-` sandbox inside R2). All sandboxes (`p8-research-s1-*`, `s2`, `r2-*`, `neg-*`, `r3-*`) and scripts/outputs under `<temp-opencode>` were deleted (`leftoverResearchDirs: []`, `ls` verified `NO p8-research dirs` and `NO p8 scratch files left`). All spawned PIDs verified `ESRCH` and PGIDs gone.

### Secondary (MEDIUM confidence — project planning/research documents, cross-checked where cited)
- `.planning/ROADMAP.md` (Phase 8 `73-88`, cross-phase guardrails `152-161`, Research Flags `167`), `.planning/REQUIREMENTS.md` (`DC` locks `10-18`, `AVL-01..14` `56-69`), `.planning/research/SUMMARY.md` (`38,56-71,77-116,143-149,184-188,197-198,237-241` via ranges read, `300-310`), `.planning/research/STACK.md` (`250-313,315-356`), `.planning/research/PITFALLS.md` (only assigned slices `287-472,714-800,1063-1145,1392-1470,1719-1747` read — never read whole file).
- `.planning/phases/07-scrollstate-after-stream-dialogstate-apply-change/07-04-SUMMARY.md` (`310-344` Read — isolation/SQLite/inspect/cleanup protocol; `rg` lines 240–241, 282 for Story `--script` JSON format and exports) and `07-03-SUMMARY.md` (`rg` lines 122–127, 202 for Story `--tree` flags, 1-based numeric `--variant` mapping and `playground-side` delta boundary).
- `.planning/phases/08-reg-10-row-open/08-UI-SPEC.md` (Read-only ranges `168-202,410-479,539-578` + `rg` lines `73,75,180,267,402,406,408,409,598,614,658,755,760` — concurrent locked UI/i18n/Story/health-method contracts; **never edited by this agent**).

### Tertiary (LOW confidence)
- None relied upon. Training-memory assumptions are explicitly logged in `Assumptions Log` below and labeled `[inferred]`/`[ASSUMED]` rather than cited as fact.

---

## Assumptions Log

All factual claims not tagged `[verified by source]` or `[verified empirically on isolated v2.7.0]` are listed here. None is a locked decision; each carries its concrete fallback already designed above so planning is not blocked.

| # | Assumed / Inferred Claim | Section | Evidence Basis & Risk If Wrong | Mitigation Already Built Into Recommendation |
|---|-------------------------|---------|-------------------------------|----------------------------------------------|
| A1 | At exact first `Phase::Ready` transition in a real GUI desktop session, cached `L` from `GET /api/debug/location` is non-empty with high likelihood for (i) local sidecar, (ii) explicit `--server` loopback, (iii) remote listed `ServerKey` — **timing co-occurrence not directly observed with a live GUI window in this research** | §1.7 | `[inferred]` from verified desktop startup source trace (catalog `sync_active_stamped` `/api/...` without `location[directory]`, health `/api/location` on non-local sidecar, `ask_on_connect` `/api/location`) + live empirical proof that those exact HTTP requests populate `debug.location`. Risk: `Phase::Ready` storage hydration wins race before any catalog/location GET completes → first round sees `[]` | `DC-06`/`AVL-06` compliant `ScopeCycle::LFailed` rule (§1.8): zero fallback to `/api/location`/`location=None`/`row_dir`, rows keep prior (`Unprobed` `forces_closed=false`), zero timer retry, `L` re-fetched on reconnect / scope re-entry / add-restore single-row trigger; gate asserts non-vacuous probe HTTP counts |
| A2 | Reconnect after backend process restart (in-memory `LocationServiceMap` wiped → cold `L`) finds `L` re-populated by the time `after_stream` `FetchL` runs, because desktop `Incoming::Reconnected` dispatches catalog `ensure_active` and `ask_on_connect` **before** `registry::on_reconnected(s)` (`incoming.rs:190-215`) | §1.7, §1.8 | `[inferred]` ordering advantage from source line order + `[verified empirically on isolated v2.7.0]` that server restart resets `L` to `[]`. Network round-trip completion order of those parallel requests vs `FetchL` is not guaranteed (`L` could still be `[]` on that one immediate round) | `LFailed` preserves prior `last` with no collapse/no false `Unavailable`; next reconnect or scope re-entry retries `L`; optional bounded **immediate zero-timer** single `FetchL` retry within round explicitly permitted by `AVL-06` ("immediate retry within a round only") if planner wants to shave that race without a timer |
| A3 | On wasm32 browser HTTP cache, `get_json_within_with` on `/api/fs/list` returns fresh listings after folder recreate (does not serve stale browser HTTP cache) | §2.5 | `[inferred — HIGH confidence]` from verified response headers on `/api/fs/list` (`ETag` absent, `Cache-Control` absent — `etagMiddleware` `CACHEABLE_PATHS` excludes `/api/fs/list` at `etag.ts:9-18,90`, empirically `etag: null`, `cacheControl: null`) and RFC 9111 heuristic freshness having no `Last-Modified` validator; `ureq-web` sets no explicit `RequestCache` override (grep no match). Not browser-observed this session | Native empirical recreate test passed `404 → 200` immediately on identical URL; Web recreate freshness assigned to Web real-host checks (Phase 12 `EVL-01` / `ROADMAP.md:144` lists Web recreate/incremental/reconnect coverage and Phase 8 Web synthetic check where executed) — label Web browser-cache behavior accordingly, never claim native run proved Web browser cache |
| A4 | `KernelBuilder::add_close("workspace_registry.close", probe::close_window)` close callback executes on normal window close so `PoolShared` `Closed` flag wakes native Condvar sleepers to exit cleanly (rather than threads lingering until process exit) | §2.5, §2.7 | API `add_close` and `CloseFn<S> = fn(&mut S)` verified at `opencode-kernel/src/lib.rs:205` and `scheduler/types.rs:48`; close-callback execution on window teardown cited from `SUMMARY.md:162` (`窗口销毁自毁 keyed wakes` — planning research statement, not re-read in scheduler runtime execution path this session). Even if a close path skipped callbacks, process exit still reaps OS threads | Pool threads bounded at 4 per window with zero leaked extra spawns on reconnect; `close()` idempotent `Closed` flag makes double invocation safe; worker threads check `Closed` under lock before taking any queued job so no HTTP runs after close |
| A5 | Offline client `settings.v3` seed path `navigation.mode` and rows `settings.v3`/`language` match current checkout `settings.v3` schema (as proven in Phase 7 `07-04` on this same working tree state) | §4.2–4.3 | `[ASSUMED]` exact JSON subkey placement (`navigation.mode`) from `07-04-SUMMARY.md:329` proven recipe (verified working on this checkout in Phase 7 — very high confidence; still seed harness edits JSON by inspecting `settings.v3` object keys at runtime rather than blind string replace) | Gate script reads `settings.v3` JSON from calibration boot, verifies `navigation` object and mode field exist (and captures original non-Registry mode value directly from DB instead of hardcoding `"tabs"`), and verifies `registry_enabled()` became true/false as expected via behavior before taking baseline |
| A6 | `AvailabilityEvent`/`AvailabilityEffect` additions beyond `UI-SPEC.md` minimum (`EnqueueRow` event variant added; `Effect` kept at exact 3 variants) do not break `UI-SPEC.md` `v11.rs` match exhaustiveness | §2.4 | `[verified by source]` `UI-SPEC.md:543` says "`AvailabilityEvent` **至少包含**以下 `pub` 变体" (minimum set — extra event variant allowed) and `UI-SPEC.md:551-565` Story `v11.rs` matches `AvailabilityEffect` exhaustively (kept at exact 3 variants, so adding `EnqueueRow` on `AvailabilityEvent` cannot break Story exhaustive match); Story scripts construct named events and never match `AvailabilityEvent` exhaustively | Planner confirms in Wave 1 that `v11.rs` never writes `match event` over `AvailabilityEvent` (only `v11` helper `avl_fx_tag` matches `AvailabilityEffect` 3 arms — documented in §2.4) |

**Empty-assumption statement not used:** A1–A6 above list the genuine inferred items; every other discrete value, path, signature, status code, `_tag` and SQL column count in this document was read in source or measured live on isolated `v2.7.0`.

## Open Questions

No open user-ruling questions remain for the three narrow Phase 8 research items:
- Transport (`R-LOC`/`DC-06`), classification (`DC-07`), triggers (`DC-05`/`DC-17`), quick-new disabled+reason and cached health (`DC-16`), cap 4 (`AVL-03`), zero idle polling (`AVL-02`/`AVL-06`) are all locked in `REQUIREMENTS.md`/`ROADMAP.md`/`SUMMARY.md`.
- Pure machine interface, `PROBE_WAKE_KEY` hex, `server_unavailable_for_draft` name & predicate, 2 i18n keys + reused `session.error.unreachable`, Story variant 8 labels/scripts are locked by concurrent `08-UI-SPEC.md`, which explicitly left adapter probe dispatch method signatures to this `08-RESEARCH.md` (`UI-SPEC.md:75,614`) — supplied in §2.3 (`run_probe_work(&self, batch: ProbeBatch)` / `drain_probe_completions(&self) -> Vec<ProbeCompletion>`).
- `L` cold-empty behavior is specified by locked `DC-06` (`L` 空/失败整轮 `Inconclusive`) + `DC-17`/`AVL-02` allowed retry triggers as detailed in §1.8 — planner can lock that deterministic rule directly without a user ask (it is within fixed `DC-06` boundaries and `DC-17` planner default). If planner wants a visual/real-GUI confirmation of cold `L` non-empty frequency at `Phase::Ready` (A1), it can be observed inside the batch 8A real-host gate run itself (gate already records `L` non-empty and rounds probe counts) without opening a separate product decision.

## Metadata

**Confidence breakdown:**
- Narrow Item 1 (`debug.location` auth/shape/cached `L`, `fs.list` classification, `L` cache-hit zero-write, DB seed/gate mechanics): **HIGH** — source-read line-by-line and verified live on isolated installed `opencode v2.7.0` (including `WrongKind` regular-file `404 FileNotFoundError`, trailing-space no-trim proof, negative control proving gate sensitivity, two seed methods, non-empty `worktree` hash check). Only real-GUI `Phase::Ready` `L` co-occurrence frequency is `[inferred]` (A1/A2) and covered by deterministic fallback.
- Narrow Item 2 (feature/adapter boundary, pure machine cap 4 / prior / stale / incremental zero-probe, native `block_on_fast` + K=4 `Condvar` workers + RAII/catch_unwind, wasm K=4 lanes + `poll_fn` waker wake + `spawn_local`, `WakeKey` uniqueness, current post-Phase-7 hook & consumer lines, `M-04` pairings): **HIGH** — signatures/crates/lints/line numbers read directly; pure machine traced by hand against all 4 locked `UI-SPEC.md` scripts producing exact expected summary strings. Full runtime compiled execution is future phase implementation (zero `.rs` files modified in research per scope), so runtime compile/wasm check execution is planned verification, not claimed done here.
- Narrow Item 3 (`probe_client` resolution for active & non-active `ServerKey`, `with_scope`/`with_remote_files` HTTP inertness, `Server::is_local()` truth table, `DC-16` cached `health::get`/`is_failed`/`Health` states and `stamp` `version()`): **HIGH** — every type, predicate and line read in source; `probe_client` ordering reuses verified `session_peer`/`server_for`/`runtime` patterns. Non-active multi-server real GUI probe resolution itself is future gate real-host execution (designed into scope-switch gate step).

**Research date:** 2026-12-31
**Valid until:** Server/protocol contracts (`v2.7.0` installed CLI and repo source) stable ~30 days (until repo branch sync changes Protocol/Server/filesystem contracts); in-repo `packages/desktop` line numbers valid **for immediate Phase 8 planning now** (Phases 6–7 complete and working tree current — Phase execution is strictly sequential per `ROADMAP.md:161`, so Phase 9+ edits must not run before Phase 8 plan is written; executor re-verifies line anchors when editing since `08-UI-SPEC.md` and feature files in working tree are the exact lines cited here). Re-check `cargo`/CLI versions only if environment changes.

## Research Hygiene & Boundary Confirmation

- **Files written by this agent:** ONLY `.planning/phases/08-reg-10-row-open/08-RESEARCH.md` (UTF-8 without BOM). Did **not** create or edit `VALIDATION.md`, `CONTEXT.md`, `08-UI-SPEC.md` (only Read/grepped read-only for alignment), `PLAN.md`, `SUMMARY.md`, `STATE.md`, `ROADMAP.md`, `PROJECT.md`, `REQUIREMENTS.md`, `config.json`, or any `.rs`/`.ts`/`.json` repo or `Cargo.toml`/lockfile file.
- **Git:** zero `git add`, `git commit`, `gsd_run query commit`, `checkout`/`restore`/`reset`/`stash`/`clean`, branch or worktree operations. Only read-only `git status` / `git ls-files` used. `08-RESEARCH.md` left uncommitted; `git diff --cached --name-only` empty (verified before return).
- **Tests:** zero automated tests written or run — zero `cargo test`, `bun test`, `#[test]`, `#[cfg(test)]`, mocks. No `cargo` build/clippy/test commands were run during research (only read-only file/shell probes); empirical verification used only isolated HTTP `opencode serve` runs and offline `node:sqlite` reads.
- **Processes & live service:** never ran `opencode service ...` and never connected to user's live service; never signaled/killed any pre-existing user process (`opencode-desktop`, `OpenCode.app`, OpenChamber `opencode-pty`, etc.). All spawned isolated `opencode serve` processes were launched with `detached: true` and had `pgid === child.pid` verified via `ps` before any signal; all were stopped via `SIGTERM` to their own verified negative PGIDs and verified `process.kill(pid, 0)` throwing `ESRCH` and PGID gone (observed `exitCode: 143`, `pgidGone: true`).
- **Temporary artifacts:** all `p8-research-*` sandboxes and all temporary `p8_empirical*` scripts and output JSON files were deleted from `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/`. Only temporary baseline diff-check helper file (if any) also deleted before finishing — verified via directory listing in final check.
- **Privacy & encoding of `08-RESEARCH.md`:** contains zero personal home path substrings (`<home>` personal home prefix asserted absent by string count check), zero username path substrings, zero real server passwords/tokens and zero non-neutral session IDs (`ses_neutral_...` synthetic IDs only; `<redacted>`/`<token>` placeholders for credentials). Repo file references use `packages/...` repo-relative form (Rune external checkout files referenced as `Rune:...` and cargo registry sources named by crate/version without home paths). Verified UTF-8 without BOM.
