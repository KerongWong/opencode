---
phase: 06-session-cache-event-focus-debt
plan: 04
subsystem: ui
tags: [rust, rune-desktop, workspace-registry, verification, disposition, WR-01, WR-02, WR-03, WR-04, WR-05, WR-06, IN-01, IN-02, IN-03, DBT-02, DBT-03, DBT-04, DBT-05, tech-debt]
requires:
  - phase: 06-session-cache-event-focus-debt
    provides: 06-01 session_cache.rs extraction/eviction/reload seam and IN-01 attempt removal, 06-02 focus.rs extraction/WR-04 zero-bump poll, 06-03 WR-02 adapter event bridge, IN-02 shared mute-mask helper and Story dirty trace
  - phase: 04-session-projection-status-relative-time
    provides: 04-REVIEW.md / 04-REVIEW-DISPOSITION.md review findings and WR-02 form.created / status projection baseline
provides:
  - Passing Phase 6 build/check/clippy/guardrails 14/14/wasm32/web-clock evidence on the final source tree (macOS equivalents recorded explicitly)
  - Passing manual read-only untracked .rs guard, line budgets, forbidden-surface diffs (working tree, index and Phase 6 commits) and literal token gates
  - Separated Code audit, Model/Story (persists()==false) dirty trace/muted outputs, and Real-host synthetic-attendance WR-02 child/root form status observations on macOS native window with binary SHA
  - Reconciled 04-REVIEW-DISPOSITION.md Source cells backed by verified current line references and this run's own observed evidence, with consistent YAML/table/frontmatter counts
affects: [Phase 7 ScrollState DBT-01, Phase 8 open/row_open reload switch, Phase 11 IN-01 helper/version cleanup, Phase 12 bookkeeping reconciliation and human-attended acceptance]
actuals:
  tokens: 40279
  tasks: 3
  commits: 0
commits: 0
tech-stack:
  added: []
  patterns:
    - "Evidence classes kept strictly separate: [Build/check], [Code audit], [Model/Story — persists()==false], [Real-host — synthetic-attendance], plus pending (manual/human-attended) items never upgraded"
    - "No-git sequential execution: all task deliverables left uncommitted with git diff --cached empty and commits: 0"
    - "On macOS without pwsh, guardrails use official scripts/guardrails.sh (same 14 checks in scripts/guardrails/run.mjs) and web.ps1 -Check is verified by its two constituent steps with exact CARGO_ENCODED_RUSTFLAGS"
key-files:
  created: []
  modified:
    - .planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md
key-decisions:
  - "Record only this run's own verified evidence in 04-REVIEW-DISPOSITION.md Source cells, replacing prior interrupted run Source cells (committed in checkpoint 0fc62d3586) that cited an unverified Windows binary SHA and timings"
  - "Close WR-01 skipped and WR-02 through WR-06, IN-02, IN-03 fixed; keep IN-01 open (helper/version cleanup deferred to Phase 11/12) and IN-04 open (Phase 7 ScrollState), with counts open 2, fixed 7, skipped 1, deferred 0, total 10"
  - "On macOS use packages/desktop as cwd for every cargo/script command, bash scripts/guardrails.sh and the two exact web.ps1 -Check constituent commands, and never run cargo test or add tests"
  - "Perform real-host synthetic-attendance WR-02 observation on a native --live window driven by Rune --inspect-socket read-only find/tree plus HTTP form API, isolated RUNE_DIRS_ROOT and isolated server DB/ports under approved external temp, with child spawned after desktop SSE connection so official session.created supplies parent knowledge"
  - "Make zero git add/git commit/branch mutations per root AGENTS.md and plan prohibitions; record commits: 0 and update tracking markdown only via non-git gsd_run query verbs"
patterns-established:
  - "Verify every disposition Source line reference with current rg/nl on the final tree and replace any unverified pre-existing citation before closing"
  - "For real-host child form bridge observation, spawn child via official POST /api/session after desktop SSE subscription is live (startup session index is root-only parentID=null)"
requirements-completed: [DBT-02, DBT-03, DBT-04, DBT-05]
coverage:
  - id: D1
    description: "Phase 6 build/static verification suite (feature cargo check 0 warnings, clippy -D warnings 0 diagnostics, desktop check/build exit 0, guardrails 14/14 via scripts/guardrails.sh, wasm32 cargo check exit 0, web-clock clean) and manual untracked .rs guard pass"
    verification:
      - kind: other
        ref: "From packages/desktop: cargo check/clippy/check/build --offline, bash scripts/guardrails.sh (guardrails: ok (14/14 passed)), wasm32 cargo check with exact web.ps1 CARGO_ENCODED_RUSTFLAGS, bun scripts/web-clock.ts; PITFALLS 1.1 Node block exit 0 and explicit file checks exit 0"
        status: pass
    human_judgment: true
    rationale: "Build/static checks and guardrails passed deterministically; final phase-level acceptance sign-off remains with verify-work rather than self-certifying."
  - id: D2
    description: "Code audit verifies WR-01 (no rendered OpenTabInfo.title consumer, 261229-w80, react.rs/tabs actions unchanged), WR-02 bridge, WR-03 ordered eviction/cancel_request, WR-04 focus clock/single write, WR-05 reload seam, WR-06 sync cleanup, IN-01 attempt part, IN-02 shared project helper, IN-03 exact session_elem_matches/rest == session.id, with forbidden surfaces untouched and line budgets met"
    requirement: DBT-04
    verification:
      - kind: other
        ref: "rg/nl current file:line audit recorded in [Code audit]; Task 2 <automated> Node equivalent printed TASK2 AUTOMATED EQUIVALENT: ALL ASSERTIONS PASS (exit 0); forbidden diffs empty for working tree, staged index, 407d76668e..HEAD and 0fc62d3586"
        status: pass
    human_judgment: true
    rationale: "Static code audits and grep gates were verified; IN-01 remaining helper cleanup and IN-04 remain intentionally open and final requirement traceability review belongs to verify-work."
  - id: D3
    description: "Headless Workspaces/Registry Status & time Story observation confirms Candidate document (in-memory, persists() == false), truthful muted projection outputs, Session event dirty trace root true/child false, existing status/time readouts, variants 0..6 and KEYS intact"
    requirement: DBT-02
    verification:
      - kind: other
        ref: "./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --playground 'Workspaces/Registry' --variant 'Status & time' --settle --at 1.0 --tree <external-temp>/status-time.json exited 0; all required strings verified in JSON; temp dir deleted"
        status: pass
    human_judgment: true
    rationale: "Story runs on an in-memory fixture (persists() == false) and proves only model/Story routing and projection labels, never live storage or real-host visual behavior."
  - id: D4
    description: "Real-host synthetic-attendance WR-02 observation on isolated macOS native window: child form.created (data.form.sessionID fallback + child root_of) shows root row 'P6 Form Root (needs input)' with 14pt warning icon in 28.74 ms and DELETE cancel clears in 14.35 ms; root form reply parity also passes; human-attended items stay pending (manual/human-attended)"
    requirement: DBT-02
    verification:
      - kind: other
        ref: "Native packages/desktop/target/debug/opencode-desktop (SHA-256 8eafa71157ae472af3ffa1263b013e76d47a59adda32a80e3578e53f809323db) --live on OS-uncovered foreground window (occluded=false, overlappers_above=[], pointer unchanged, zero app input); official POST/DELETE/reply endpoints with SSE envelope and server form state captured"
        status: pass
    human_judgment: true
    rationale: "Agent-driven synthetic-attendance observation (not human-attended) and depends on live session.created for child parent knowledge; human visual/status confirmation remains pending (manual/human-attended)."
  - id: D5
    description: "04-REVIEW-DISPOSITION.md reconciled consistently (YAML dispositions, Markdown table rows and Source cells with no unescaped pipes, frontmatter open 2 / fixed 7 / skipped 1 / deferred 0 / total 10) with historical titles/IDs/order/recorded/prose and archived files untouched"
    verification:
      - kind: other
        ref: "Plan Task 3 embedded Node checker printed OK rows=10 open=2 (exit 0); verbatim PITFALLS section 1.3 checker printed OK for 04 and 03 disposition files (exit 0); Task 3 <automated> equivalent printed PASS (exit 0); external planning-backup deleted"
        status: pass
    human_judgment: true
    rationale: "Bookkeeping consistency is machine-checked; open rows (IN-01, IN-04) and human-attended acceptance gates remain open by design and require later-phase human/verifier review."
# Metrics
duration: 40 min
completed: 2026-12-31
status: complete
---

# Phase [6] Plan [04]: [Phase 6 Final Verification and Review Disposition Closure] Summary

**Ran the Phase 6 final verification suite on macOS (feature check/clippy zero diagnostics, desktop check/build, guardrails 14/14, wasm32 check, web-clock, manual untracked guard, headless Story dirty trace and isolated real-host synthetic WR-02 form status observation all passing) and reconciled only verified `04-REVIEW-DISPOSITION.md` Source cells/counts with zero git commits.**

## Performance

- **Duration:** 40 min (40 min recorded in `STATE.md` via `state.record-metric`)
- **Started:** 2026-12-30T15:55:56Z (local 2026-12-30 23:55:56 +08:00)
- **Completed:** 2026-12-30T16:35:54Z (local 2026-12-31 00:35:54 +08:00; read-only self-checks and external temp cleanup run immediately after state updates)
- **Tasks:** 3 completed (`3/3`)
- **Files modified:** 1 planned deliverable file modified (`.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md`) plus this plan's `06-04-SUMMARY.md` created and non-git `gsd_run` tracking updates (`ROADMAP.md`, `STATE.md`, `REQUIREMENTS.md` per ready-ids); zero Rust/source/Cargo files modified by this plan

## Accomplishments

- Passed the complete Phase 6 `[Build/check]` suite once on the final source tree from `packages/desktop`: feature `cargo check --offline` (0 warnings), feature `clippy -D warnings --offline` (0 diagnostics), desktop `cargo check`/`cargo build --offline` (exit 0, pre-existing unrelated warnings only), `scripts/guardrails.sh` 14/14 (macOS official equivalent of `guardrails.ps1`), wasm32 `opencode-web --lib` check with exact `web.ps1` flags (exit 0), `bun scripts/web-clock.ts` clean, and the manual read-only untracked `.rs` guard plus explicit line-budget/token checks.
- Verified `[Code audit]` closure for WR-01 (`skipped`, `261229-w80`), WR-02, WR-03, WR-04, WR-05, WR-06, IN-02 and IN-03 (`fixed`), the `attempt` part of IN-01 (remaining helpers/`version` left `open` for Phase 11/12) and `IN-04` left `open` for Phase 7, with current `file:line` citations, zero new `#[allow(dead_code)]`, and empty forbidden-surface diffs across working tree, index and Phase 6 commits.
- Observed headless `Workspaces/Registry` variant `"Status & time"` under `[Model/Story — persists()==false]`: candidate-document label, shared-helper `muted projection` outputs, deterministic `Session event dirty trace` (`activity root ... true`, `activity child ... false`), and existing status/time observations with `VARIANTS` 0..6 and `KEYS` intact.
- Observed `[Real-host — synthetic-attendance]` WR-02 form/question status on an isolated macOS native window: child `form.created` via official `POST` (SSE `data.sessionID` absent, `data.form.sessionID` child) lit owning root row `"P6 Form Root (needs input)"` in 28.74 ms with 14×14 warning-colored icon and `DELETE` cancel cleared it in 14.35 ms on an OS-uncovered foreground window with zero app pointer/keyboard input; root form `reply` parity also passed.
- Reconciled `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md` Source cells to verified current line numbers and this run's own observed evidence; dispositions, titles/IDs/order/`recorded` and historical prose verified consistent (`open: 2`, `fixed: 7`, `skipped: 1`, `deferred: 0`, `total: 10`), both disposition checkers print `OK`, and no git staging or commits occurred.

## Evidence Classes (kept separate)

Working directory for all Cargo and `scripts/*` commands was `<repo>/packages/desktop` (`<repo>` is the pinned repository root, given below only through relative or `<repo>`-relative paths to keep personal home paths out of docs). `<external-temp>` below denotes the approved external temp root `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode` (contains no personal username). No command used `--manifest-path` from the repo root, and no Cargo invocations were run concurrently.

### [Build/check]

All build/check commands ran once on the final source tree after all Phase 6 source edits were already present (Phase 6 source was committed by the user in checkpoint `0fc62d3586`; this plan made zero Rust/Cargo source edits). No `cargo test` was run and no tests were added. Platform note: `pwsh` is not installed on this macOS machine (`which pwsh` → `not found`), so per `packages/desktop/AGENTS.md:32,44` the official macOS entry `bash scripts/guardrails.sh` (same `scripts/guardrails/run.mjs` 14 checks) and the exact two constituent steps of `web.ps1 -Check` were run instead. Plan's non-local Windows context paths were not read; the real local `execute-plan.md` and `summary.md` were read from `$HOME/.config/opencode/gsd-core/...`.

| Step | Exact command (cwd `packages/desktop` unless noted) | Exit | Observed output / result |
|---|---|---|---|
| 1 | `cargo check -p opencode-feature-workspace-registry --offline` | `0` | `Finished dev profile [unoptimized + debuginfo] target(s) in 35.46s`; `grep -c '^warning'` = `0` (zero warnings, zero diagnostics) |
| 2 | `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | `0` | `Finished dev profile [unoptimized + debuginfo] target(s) in 4.67s`; zero diagnostics under `-D warnings` (exit 0 requires zero warnings) |
| 3 | `cargo check -p opencode-desktop --offline` | `0` | `Finished dev profile ... in 4m 26s`; `opencode-desktop (lib) generated 15 warnings` plus unrelated crate warnings (`opencode-plugin-runtime` audio capture_platform deprecated fetch_update, `session-view` recall `StickyClamp` visibility, `timeline-extras` agent_rows visibility); grep confirmed **no warning references** `status.rs`, `session_cache.rs`, `focus.rs`, `sessions.rs`, `state.rs`, `row_view.rs`, `lib.rs`, `workspace/registry.rs`, `stories/shell/workspace_registry.rs` or `workspace-registry` sources (only the `Checking opencode-feature-workspace-registry` progress line matched the crate name) |
| 4 | `cargo build -p opencode-desktop --offline` | `0` | `Finished dev profile ... in 2m 50s`; produced `target/debug/opencode-desktop` (478,541,536 bytes, mtime `2026-12-30T16:18:51.436Z` UTC); pre-existing lib warnings plus one macOS linker note `ld: __eh_frame section too large (max 16MB) ... compact unwind table` |
| 5 | `bash scripts/guardrails.sh` (official macOS equivalent of `pwsh scripts/guardrails.ps1`) | `0` | `guardrails: ok (14/14 passed in 0.4s)`; arch-check `ok (40 features, 32 crates, 6 apps/desktop/src root files, 93/94 effective App fields, 0 cycles, 0 files >800 in desktop/features/crates, 0 crate::* wildcards)`; file-size `over 800: 8, over 1500: 0, errors: 0, warnings: 8` (8 pre-existing browser-engine/generated warnings); folder-shape `families: 0 ... errors: 0`; dialog-size `errors: 0`; tables-check `ok` (146 stories ordered, 918 en keys); plugin-props `0 error(s)`; external-open `errors: 0`; net-trust `errors: 0`; engine-revision `ok` (`76`); office-engine-revision `ok` (`15`); cursor-allow `errors: 0`; text-clip `errors: 0`; private-strings `1632 files checked, errors: 0`; motion-check `ok (253 files scanned)` |
| 6a | wasm32 step of `pwsh scripts/web.ps1 -Check`: `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` with exact `CARGO_ENCODED_RUSTFLAGS` from `scripts/web.ps1:63-127` (`Invoke-WebCargo -CargoArgs @('check','-p','opencode-web','--lib','--target','wasm32-unknown-unknown') -SplitWasm`), `RUSTFLAGS` and `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS` unset | `0` | `Finished dev profile ... in 1m 43s` (checked `opencode-web` after compiling deps; pre-existing warnings only). `rustup target list --installed --toolchain 1.99.1` confirmed `aarch64-apple-darwin` and `wasm32-unknown-unknown`. Exact `CARGO_ENCODED_RUSTFLAGS` flags (unit-separator `0x1F` joined, from `web.ps1:65-118` including `-SplitWasm` for `'check'` which omits reloc flags per `web.ps1:74-79`): `["--cfg", "getrandom_backend=\"wasm_js\"", "-C", "target-feature=+simd128", "--cfg", "rune_wasm_split", "-C", "link-arg=-zstack-size=2097152", "--remap-path-prefix=<repo>/packages/desktop=/app", "--remap-path-prefix=$HOME/.cargo/registry/src=/cargo/reg", "--remap-path-prefix=$HOME/.cargo/git/checkouts=/cargo/git", "--remap-path-prefix=$HOME/.rustup/toolchains/1.99.1-aarch64-apple-darwin=/rustc"]` (exact sysroot from `rustc --print sysroot` and `$HOME/.cargo` resolved by `web.ps1` rules). Only `--offline` was added to `web.ps1`'s bare `cargo check` argv and it passed on first try (no retry without `--offline` ran). |
| 6b | `bun scripts/web-clock.ts` | `0` | `web clock: 2088 files in 60 crates, no std::time::Instant or SystemTime::now` |

Final native binary SHA-256 (`shasum -a 256 target/debug/opencode-desktop`): `8eafa71157ae472af3ffa1263b013e76d47a59adda32a80e3578e53f809323db`.

Environment preparation needed before `--offline` could pass (Rule 3 blocking issue — see Deviations): this Mac's Cargo git checkout cache had no `rune` checkout (`cargo check --offline` initially exited `101` with `can't checkout from 'https://github.com/anomalyco/rune': you are in the offline mode (--offline)`) and `wasm32-unknown-unknown` target was absent. Populated only the already-locked dependency cache via `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo fetch --locked` and `rustup target add wasm32-unknown-unknown --toolchain 1.99.1` through the machine's already-enabled macOS HTTP proxy `http://127.0.0.1:7890` (direct GitHub was ~44 KB/s and `static.rust-lang.org` ~2 KB/s; proxy measured ~5 MB/s). Verified `git diff --name-only -- packages/desktop/Cargo.lock packages/desktop/Cargo.toml packages/desktop/features/workspace-registry/Cargo.toml` was empty (`Cargo.lock` unchanged, zero new dependencies).

#### Manual untracked `.rs` check output

Because user checkpoint `0fc62d3586` committed `session_cache.rs` and `focus.rs` before this execution, `git ls-files --others --exclude-standard` currently reports zero untracked `.rs` files. Ran **both** (a) the verbatim read-only PITFALLS §1.1 Node block from `packages/desktop` (writes zero files) and (b) explicit per-file checks on `session_cache.rs` and `focus.rs` plus every touched `.rs` file and folder-shape family rules. Both passed.

Verbatim PITFALLS §1.1 Node block output (cwd `packages/desktop`, node exit `0`):

```text
NOTE: 0 untracked new .rs files (tracked-file edits were checked by arch-check).
manual-untracked-check: OK (hard cap/test/wildcard/forbid-unsafe/folder-family passed)
```

Explicit per-file guard results (Node exit `0`, `EXPLICIT FILE CHECKS: ALL PASS`):

```text
features/workspace-registry/src/session_cache.rs: raw_lines=395 (>760? false, >800? false), test_attr=false, wildcard_use=false
features/workspace-registry/src/focus.rs: raw_lines=487 (>760? false, >800? false), test_attr=false, wildcard_use=false
session_*.rs files in feature src: ["session_cache.rs"] (count=1)
touched features/workspace-registry/src/session_cache.rs: 395 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
touched features/workspace-registry/src/focus.rs: 487 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
touched features/workspace-registry/src/sessions.rs: 497 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
touched features/workspace-registry/src/state.rs: 476 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
touched features/workspace-registry/src/row_view.rs: 139 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
touched features/workspace-registry/src/lib.rs: 533 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
touched features/workspace-registry/src/status.rs: 115 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
touched apps/desktop/src/workspace/registry.rs: 566 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
touched apps/desktop/src/stories/shell/workspace_registry.rs: 685 lines (<=760: true, dead_code allow: false, allow(dead_code) any: false)
Story raw lines: 685 (<=720 target: true, <=760 automated ceiling: true)
lib.rs has #![forbid(unsafe_code)]: true
git diff --cached --name-only: "" (empty=true)
EXPLICIT FILE CHECKS: ALL PASS
```

Feature `lib.rs:8` contains `#![forbid(unsafe_code)]` (verified line 8). Only one `session_*.rs` file (`session_cache.rs`) exists in `features/workspace-registry/src/`. Every touched `.rs` file is `<= 760` target (and `<= 800` hard) and Story is `685 <= 720`. `git diff --cached --name-only` is empty.

### [Code audit]

All line numbers below are current post-Phase-6 line numbers obtained by `rg -n` / `nl` on the final tree (never review-era lines). Full literal-token gates and Task 2 `<automated>` assertions were executed as a single Node equivalent script and printed `TASK2 AUTOMATED EQUIVALENT: ALL ASSERTIONS PASS (exit 0)` (and separately `TASK2 AUTOMATED EQUIVALENT exit=0`).

- **WR-01 (`skipped`)** — A-1 strip removal and rendered-title consumer audit:
  - Quick task `261229-w80` removed `open_tabs_strip` and open-tab focus/nav entries, keeping `tabs` snapshot only for active highlighting (`.planning/quick/261229-w80-remove-a-1-open-tabs-strip-from-custom-s/261229-w80-SUMMARY.md:10-30`; recorded in commit `407d76668e`). Feature doc comment confirms `no flat open-tabs strip` (`view.rs:3`) and `view.rs:69-137` renders only `empty_state` or workspace headers plus `crate::row_view::session_rows` (`view.rs:127`).
  - `OpenTabInfo.title` (`host.rs:33`) is never read by rendered feature markup: `view.rs:62-66` filters `open_tabs_snapshot()` by `tab.server == server`, `view.rs:78-81` uses only `tab.active` and `tab.directory` for `has_active`, `row_view.rs:57-59` uses only `tab.active`, `tab.kind == OpenTabKind::Session`, `tab.tab_id == uid` for `selected`. `rg -n 'tab\.title'` over `features/workspace-registry/src/` → exit `1` (zero matches). `.title` reads in feature are workspace `entry.title` (`view.rs:100`), session row `session.title` (`row_view.rs:63`, rendered `text(title)` at `row_view.rs:118`), model/serializer strings and dialog strings (`model.rs:48,302,305`, `dialog.rs:25,109`, `actions.rs:179`).
  - Session titles come from `SessionStore` via `sessions_for` (`view.rs:114`, `row_view.rs:63`) and refresh through `session_stamp` gated on expanded rows (`workspace/registry.rs:82` `has_expanded_rows`, `:110-112` `if expanded { session_stamp(...) }`); broad unconditional `session_stamp` was not restored (`workspace/registry.rs:72-114` unchanged by this plan).
  - `apps/desktop/src/session/events/react.rs` and `apps/desktop/src/shell/tabs/actions.rs` are byte-unchanged: `git diff --name-only` empty for working tree vs HEAD, `--cached`, `407d76668e..HEAD` and `git show --name-only 0fc62d3586` on all forbidden paths.
- **WR-02 (`fixed`)** — adapter bridge (`apps/desktop/src/workspace/registry.rs`):
  - Mode-off early return `if !registry_mode(s) { return false; }` at `:164-167` (function starts `:164`).
  - `form.created` sid fallback `if sid.is_empty() && ty == "form.created" { data["form"]["sessionID"].as_str().unwrap_or("") } else { sid }` at `:168-172`; empty/`"global"` guard `if sid.is_empty() || sid == "global" { return false; }` at `:173-175`.
  - `SessionEvent::Deleted { id: sid.to_owned() }` id-only (never mapped through `root_of`) at `:202`.
  - Activity arm `t if is_registry_activity_event(t)` keeps shutdown filter `crate::session::events::is_shutdown_interrupt(ty, data)` at `:219-221`, then maps only Activity via `let root_sid = s.root_of(sid).to_owned(); SessionEvent::Activity { id: root_sid }` at `:222-223`.
  - `is_registry_activity_event` list at `:230-253` includes `"form.created"` (`:243`), `"form.replied"` (`:244`), `"form.cancelled"` (`:245`); `on_reconnected` mode-off guard at `:257-261` (`:258`).
  - `session_rows` at `:406` reads `let (permission, form) = marks.family_requests(root);` (`:422` after `let root = self.root_of(...)` at `:421`), `let muted = crate::session_menu::preferences::muted(server, info.id.as_str());` (`:423`), `let input = form.is_some();` (`:427`), `raw_failed`/`raw_unread` (`:431-432`) and projects via `RegistryStatusCandidates::project(...)` (`:442-444`).
  - No child rows or `Deleted` stuffing into `row_index`: root-only `group_for_directories` filter (`project.rs:36`), `SessionEvent::Created` ignores `parent_id.is_some()` (`sessions.rs:132-134`), `snapshot_index` skips `row.parent_id.is_some()` (`sessions.rs:448`), and `index_session` is only called from root `apply_created`/`index_session` on root-filtered sets (`sessions.rs:233,361` and `:490` restricted to `applied_keys` from expanded rows).
- **WR-03 (`fixed`)** — ordered bounded eviction and `cancel_request` (`features/workspace-registry/src/session_cache.rs`):
  - Caps and hysteresis constants: `MAX_SESSION_INDEX = 4096` (`:14`), `MAX_TOMBSTONES = 256` (`:15`), `MAX_DIRECTORY_ENTRIES = 256` (`:16`), `INDEX_LRU_HYSTERESIS = 64` (`:17`), `DIRECTORY_LRU_HYSTERESIS = 32` (`:18`); monotonic `lru_seq` (`:71`, `next_lru_seq` `:125-128`).
  - `IndexEntry` carries `seq` (`:52-56`); `touch_row_index` refreshes `seq` (`:152-160`); `index_session` inserts with `seq` and trims (`:303-316`).
  - `trim_row_index` sorts by `entry.seq` and evicts down to `MAX_SESSION_INDEX - INDEX_LRU_HYSTERESIS` (`:285-301`, target at `:289`) — never lexical key order.
  - `trim_tombstones` evicts by smallest `epoch` then `id` tie-break (`:264-281`, comparator `:269-273`); `apply_deleted` bumps `epoch` and inserts tombstone with `self.epoch` then trims (`:365-368`).
  - `trim_directory_entries` / `evictable_directory_count` protect `protected` (expanded/open) keys and in-flight `RowLoad::Requested` rows (`:209-216`, `:238-242`), sort candidates by `dir_lru` sequence and evict to `MAX_DIRECTORY_ENTRIES - DIRECTORY_LRU_HYSTERESIS` with `protected_present` floor (`:224-260`, target `:233-235`). `request_row` touches `dir_lru` (`touch_directory`) and protects the just-requested key via caller `protected` (`:162-186`).
  - `cancel_request` (`:190-202`, doc `:188-189`) converts `RowLoad::Requested` to `Unloaded` when `rows.is_empty()` (`:197-198`) else back to `Loaded { stamp, rows }` (`:199-200`) and performs **no** `dirty` insertion.
  - Literal `keys().next()` and `next_attempt` absent from `session_cache.rs` (`rg -F` exit `1`).
- **WR-04 (`fixed`)** — focus clock/input without per-frame slot churn (`focus.rs`, `state.rs`, `lib.rs`, adapter):
  - `ScopeState` (`state.rs:59-67`) holds only `focus_restore: SessionFocusRestore` (`:66`, init `:86`) for focus; `pub(crate) use crate::focus::SessionFocusRestore;` at `state.rs:13`. Literal `focus_clock` and `focus_user_input` absent from `state.rs` and all `features/workspace-registry/src/*.rs` (`rg` exit `1`).
  - `poll_focus_restore` takes logical `now: f64` (`focus.rs:331-335`), reads `user_input = tx.input_waiting()` (`:354`) and passes `now` into `FocusFrame` (`:397`); `row_focus_lost` reads `let now = tx.clock();` and `let user_input = tx.input_waiting();` at `:435-436`.
  - Zero-allocation `Idle` non-session-focus fast exit before `.clone()` (`focus.rs:343-349`, clone at `:350`).
  - `poll_focus_restore` writes slot only when `next != before` (`:411` condition, sole `host.registry_mut()` call in poll at `:412`, body `:411-421`); `row_focus_lost` likewise only when `next != before` (`:481-485`, `registry_mut()` at `:482`). `rg -n 'registry_mut\(' features/workspace-registry/src/focus.rs` returns **only lines 412 and 482**.
  - Owner scans are gated by state (`focus.rs:357-384`) and `visible_directory_keys` runs only when `needs_visible_keys` (`:386-390`); `apply_focus_effect` returns `acted` only when an actual focus/wake action executed (`:303-326`).
  - `lib.rs` `mod focus;` and `mod session_cache;` at `lib.rs:23-24`; `poll` calls `crate::focus::poll_focus_restore(host, now, tx)` at `lib.rs:444` (in `INGEST_HYDRATE` poll position unchanged); `prepare(host, now)` forwards `now` into `poll` at `lib.rs:450-453`, and adapter `sync` passes real `s.clock()` (`workspace/registry.rs:47-50`, `let now = s.clock();` at `:48`).
- **WR-05 (`fixed`)** — reload scope seam (`features/workspace-registry/src/sessions.rs`):
  - Reload branch `if matches!(store.reload, ReloadState::Pending)` clears `reload`/`dirty`/`row_index` and loops `for key in &expanded { store.request_row(key, &expanded); }` only (`:367-375`, loop at `:371`). Literal `for key in &visible` is absent from `sessions.rs` (`rg -F` exit `1`).
  - Reload frames run collapsed `Requested` cancellation: `needs_work` includes `ReloadState::Pending` (`:315`) and collapsed `Requested` (`:322-324`), and the `needs_work` block collects collapsed `Requested` keys and calls `store.cancel_request(&key)` at `:376-387` (`cancel_request` at `:385`).
  - `row_index` rebuilt from loaded expanded keys: `snapshot_index` built only for `row.server == server && row.parent_id.is_none()` and `expanded.contains(&key)` (`:446-455`, `:448`, `:452`); `applied_keys` populated only for `requested_keys` still `expanded` and `Requested` (`:462-483`); `row_index` entries removed/re-indexed only within `applied_keys` (`:484-492`, `:487`, `:489`).
  - Pre-group `tombstone_ids` filter retained (`:430-445`, filter at `:444` before `group_for_directories` at `:456`); seam comment documents Phase 6 `expanded` domain and Phase 8 switch to `open`/`row_open` (`sessions.rs:280-282`).
- **WR-06 (`fixed`)** — synchronous-host contract cleanup (`sessions.rs`, `session_cache.rs`):
  - Updated sync contract comment at `sessions.rs:269-276` states `session_rows` is a synchronous, non-reentrant `&self` read today, only pre-group `tombstone_ids` and `epoch` tombstones are live guards, direct guards after fetch are absent, and async migration must restore scope/generation/server/epoch/attempt checks.
  - `fetch_epoch`, `scope_generation`, `attempt` locals/guards and duplicate post-fetch tombstone filtering are absent from `sessions.rs` (`rg` for `fetch_epoch` and `scope_generation` in `sessions.rs` exits `1`; source after `host.session_rows(&server)` at `:429` flows directly to `tombstone_ids` and grouping).
  - `RowLoad::Requested` carries only `stamp` and `rows` (`session_cache.rs:23-33`, `Requested` fields `:25-28`); match at `session_cache.rs:39` uses `{ rows, .. }`. `let _ = attempt` and `next_attempt` are absent (`rg` exit `1`).
  - `epoch` field and bump-on-delete semantics preserved (`session_cache.rs:67`, `:111` on `clear`, `:366-367` on `apply_deleted`) and pre-group `tombstone_ids` live filter preserved (`sessions.rs:430-445`).
  - Token-gate precision note: per `<automated>` and line 158, `scope_generation` is gated in `sessions.rs` (absent there). The unrelated `WorkspaceRegistry::scope_generation(&scope)` document accessor method still legitimately exists at `state.rs:327` and its pre-existing call sites (`view.rs:54`, `lib.rs:284`, `actions.rs:263,335,353` — `view.rs` was not touched by Phase 6); this is not the removed `flush_loads` local.
- **IN-01 (`open` — attempt part fixed, helpers deferred to Phase 11/12)**:
  - Removed in Phase 6: `let _ = attempt` binding absent from `sessions.rs` (`rg` exit `1`) and `RowLoad::Requested` `attempt`/`next_attempt` fields removed (`session_cache.rs:25-28`, `{ rows, .. }` match at `session_cache.rs:39`).
  - Still present and intentionally deferred to Phase 11/12 per `06-CONTEXT.md` and `ROADMAP.md:30,40`: `with_scroll_top` (`model.rs:171`), `version` getter and private `version` field (`model.rs:177`, `:74` — JSON `"version"` preserved), `entry_for_key` (`model.rs:214`), and `project::is_visible_row` (`project.rs:16`, zero call sites by `rg -n 'is_visible_row\('` which finds only its definition; duplicate filter still in `group_for_directories` at `project.rs:36`). Disposition `IN-01` remains `open` citing this.
- **IN-02 (`fixed`)** — shared mute-mask helper and truthful Story labels:
  - `RegistryStatusCandidates::project` `pub const fn` at `status.rs:43-58`: `failed: failed && !muted` (`:52`), `unread: unread && !muted` (`:56`), `approval`/`input`/`working` passthrough (`:53-55`); official preference lookup explicitly outside pure helper (doc `:40-42`).
  - Adapter uses it in `session_rows` (`workspace/registry.rs:442-444`) with official `preferences::muted` lookup at `:423`.
  - Story calls it 3 times at `stories/shell/workspace_registry.rs:574,578,582` with `"muted projection: ..."` labels (`:573,577,581`), truthful note naming shared pure helper and adapter preference boundary (`:645`), and candidate label `Candidate document (in-memory, persists() == false)` (`:510`, no `Persisted value` remaining — `rg` exit `1`).
- **IN-03 (`fixed`)** — exact session element key equality:
  - `rendered_session_owner` at `focus.rs:251-271` calls `session_elem_matches(elem_key, &key, session)` at `:265`.
  - `session_elem_matches` (`focus.rs:275-286`) strips `"registry-row-session:"` (`:276`), then exact `dir_key` (`:279`), then single `':'` (`:282`), then requires `rest == session.id` (`:285`) — exact full element key match, safe for directory keys containing colons.
  - No `split(':')` or `split_once(':')` anywhere in `features/workspace-registry/src/*.rs` (`rg` exit `1`); `restored_target` uses exact `key == dir_key` (`focus.rs:71-80`, condition at `:73`). Same semantics as 04-02 `session_elem_key == elem_key` (not in the current review).

Scope, forbidden-surface and hygiene audit results (all read-only `git`/`rg`):

- **Working tree / index:** `git diff --name-only` for all 23 forbidden paths was empty; `git diff --cached --name-only` empty (exit 0, output `""`); `git diff --cached --name-only` for forbidden paths also empty.
- **Phase 6 committed range (because checkpoint `0fc62d3586` already committed Phase 6 source edits):** `git diff --name-only 407d76668e..HEAD -- <all 23 forbidden paths>` → empty (exit 0), and `git show --name-only --format= 0fc62d3586 -- <all 23 forbidden paths>` → empty (exit 0). Zero forbidden surfaces touched by Phase 6. Forbidden list covered `react.rs`, `incoming.rs`, `session/events/mod.rs`, `shell/tabs/actions.rs`, `shell/view/sidebar.rs`, `shell/tabs/navigation.rs`, `shell/nav/layout_state.rs`, `workspace/system/notifications.rs`, `workspace/system/notifications`, `stories/order.rs`, `stories/shell/mod.rs`, `features/mentions`, `features/history`, `crates/session-view/src/timeline`, `features/workspace-registry/Cargo.toml`, `packages/desktop/Cargo.toml`, `packages/desktop/Cargo.lock`, `packages/core`, `packages/server`, `packages/protocol`, `packages/schema`, `requirement-v2.md`, `requirement.md` (all under their exact repo-relative paths).
- `#[allow(dead_code)]` count in all feature `src/*.rs`, `apps/desktop/src/workspace/registry.rs` and `apps/desktop/src/stories/shell/workspace_registry.rs`: **0** (both exact `#[allow(dead_code)]` and `allow\s*\(\s*dead_code\s*\)` regex found zero).
- Literal token gates (`rg -n -F` exit `1` in every gated file, including comments): `focus_clock` and `focus_user_input` in `state.rs` (and all feature `src`); `next_attempt` and `keys().next()` in `session_cache.rs`; `fetch_epoch`, `scope_generation`, `let _ = attempt` and `for key in &visible` in `sessions.rs` (and `let _ = attempt` / `for key in &visible` across feature `src`); `split(':')` and `split_once(':')` across feature `src` — **all PASS**.
- PITFALLS §1.2 / §6 static scans: test attribute regex `rg` exit `1` (no `#[test]`/`#[cfg(test)]` in feature, adapter, Story); `std::time::(Instant|SystemTime)`/`SystemTime::now(` `rg` exit `1` in feature and adapter; HIST forbidden tokens (`rewind`, `fork_from`, `message_items`, `copyMessage`, `undoMessage`, `revertMessage`, `tx.copy`) `rg` exit `1` in feature/adapter/Story; `V11_TEMP_DIAGNOSTIC_HOOK` absent across `packages/desktop`; `Users/` personal path grep over feature/adapter/Story `rg` exit `1` (0 matches).

### [Model/Story — persists()==false]

Evidence class is Story/model on an in-memory fixture only (`persists() == false`); this is **not** real-host persistence, live event stream, or human-attended visual evidence.

Commands run from `packages/desktop` with binary `./target/debug/opencode-desktop` (macOS, no `.exe`):

1. `./target/debug/opencode-desktop --list-stories` → exit `0` (stdout JSON array of 1,414 line entries; line `4051` is `"path": "Workspaces/Registry"`, confirming Story registered).
2. `./target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant "Status & time" --settle --at 1.0 --tree "$TEMP_DIR/status-time.json"` (with `TEMP_DIR=$(mktemp -d /private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p6-story-XXXXXX)`) → exit `0` (stdout summary `rune: 61 frames at 60 fps ...`, `status-time.json` written, 779,450 bytes; JSON parsed cleanly with keys `t, anim_t, viewport, scale, dark_system, reduced_motion, time_scale, animating, elements, warnings, title, accessibility` and 5,984 string values).
   - Note: `VARIANTS` index for `"Status & time"` is `6` (`--variant` selects by name per CLI contract; the run rendered all variant-6-only sections, confirming variant 6 active). The full Task 2 `<automated>` equivalent script also ran this same headless command once inside its gate (exit `0`, required strings present) and deleted its own temp dir.

Verified tree observations (all eight `must` substring checks printed `PASS`, `story tree assertions exit=0`; verbatim strings below):

```text
Candidate document (in-memory, persists() == false)
Last operation: none changed: none
{ ... entries: Alpha /work/alpha order 0 createdAt 10, Beta /work/beta order 1 createdAt 20, scrollTop 0.0, expanded { "/work/alpha": true }, version workspace-registry.v1 ... }

Relative time
now..30m..1h..1d = now / 30m / 1h / 1d
Status priority
failed > approval > input > working > unread > idle

Status & time observations (model/Story evidence only — in-memory fixture)

muted projection: raw failed + unread masked -> Idle (none) · no mark (16x16 slot retained)

muted projection: approval preserved (raw approval) -> Approval (awaiting approval) · CIRCLE_EXCLAMATION 14pt p.warning

muted projection: working preserved (raw working) -> Working (working) · activity_ring 14pt (static on reduced_motion/settled_software)

Muted scenarios call the shared pure `RegistryStatusCandidates::project(..., muted=true)` with raw failed/unread candidates; the adapter's official preference lookup is outside Story; approval/input/working follow official semantics preserved by the helper.

Relative time boundaries
0s -> now (Now)
59s -> now (Now)
60s -> 1m (Minutes(1))
3599s -> 59m (Minutes(59))
3600s -> 1h (Hours(1))
86399s -> 23h (Hours(23))
86400s -> 1d (Days(1))
future now+60s -> now (Now)

Session event dirty trace
root created: true; child created: false; activity root (dirty owning root row): true; activity child (not indexed): false
Feature session_event on an in-memory fixture (persists() == false); adapter root_of child-to-root mapping is covered separately by code audit and real-host observation.

Evidence
Model/Story evidence only — in-memory fixture (persists() == false), not real-host SQLite/localStorage persistence evidence.
```

Source integrity checks on Story file (`apps/desktop/src/stories/shell/workspace_registry.rs`, 685 raw lines):

- `VARIANTS` at lines `17-25` has exact indices `0..6`: `("Empty", 0)`, `("Lifecycle", 1)`, `("Damaged document", 2)`, `("No-op guard", 3)`, `("Sorting, fold and scroll", 4)`, `("Path boundaries", 5)`, `("Status & time", 6)` — unchanged, no variant 7 added.
- `KEYS` at lines `43-178` unchanged: starts with `replay(...)` (`:44`) and 18 `Trigger::key` characters `a d x t b g u n f h m q o e s c l y`; registered Story line `:684` still passes `keys: KEYS, variants: VARIANTS` with `knobs: &[]`.
- `ACTIVITY_DIRTY_TRACE` thread-local (`:34`) is cleared to `None` in `reset` (`:217`) and populated from four real feature `session_event` calls (`root_created`, `child_created`, `activity_root` at `:355-360`, `activity_child` at `:361-366`) stored at `:367-372`.
- Temp dir cleanup verified: `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p6-story-87mxJy` removed (`CLEANUP OK`), and the Task 2 `<automated>` equivalent temp dir removed inside `finally` with explicit `existsSync` check.

### [Real-host — synthetic-attendance]

**Result: PASS (observed on real macOS native window of this run's Task 1 binary), with explicit synthetic-attendance caveat and documented child-spawn-order dependency.** Human-attended visual/status items remain `pending (manual/human-attended)` and are never upgraded.

- **Binary:** `packages/desktop/target/debug/opencode-desktop` (native `Mach-O arm64` path `./target/debug/opencode-desktop` from `packages/desktop`; macOS has no `.exe`).
  - **SHA-256:** `8eafa71157ae472af3ffa1263b013e76d47a59adda32a80e3578e53f809323db`
  - **Binary mtime (UTC):** `2026-12-30T16:18:51.436Z` (built by Task 1 `cargo build -p opencode-desktop --offline`; binary never rebuilt after Task 1 — every real-host harness attempt ran on this exact SHA).
- **Timestamps (UTC and local UTC+08:00):**
  - Harness run start → finish: `2026-12-30T16:29:42.403Z` → `2026-12-30T16:30:01.569Z` (local `2026-12-31T00:29:42.403+08:00` → `2026-12-31T00:30:01.569+08:00`).
  - Observation Window 1 (child form): `2026-12-30T16:29:57.719Z` to `2026-12-30T16:29:58.049Z` (local `2026-12-31 00:29:57.719` to `00:29:58.049` +08:00).
  - Observation Window 2 (root form reply parity): `2026-12-30T16:29:58.672Z` to `2026-12-30T16:30:01.272Z` (local `2026-12-31 00:29:58.672` to `00:30:01.272` +08:00).
- **Isolation (no user process, port, config or DB touched):**
  - Pre-existing `opencode-desktop` processes before any launch: `[]` (none running). After cleanup: `[]` again.
  - Isolated server: installed `opencode` CLI `v2.7.0` run as `opencode serve --hostname 127.0.0.1 --port 0` (ephemeral OS-assigned port, zero fixed-port collisions) bound to `http://127.0.0.1:53687` with `OPENCODE_SERVER_PASSWORD` and `OPENCODE_PASSWORD` set to a random per-run token (redacted here; Basic `opencode:<redacted>` auth verified by HTTP 200 on `GET /api/project` and `GET /api/session`). Server `HOME`, `OPENCODE_TEST_HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_STATE_HOME`, `TMPDIR` all pointed inside `<external-temp>/p6-rh-iuiL3A/`; `OPENCODE_DISABLE_MODELS_FETCH=1`, project config disabled, proxy env stripped and `NO_PROXY=127.0.0.1,localhost`.
  - Desktop environment: isolated `RUNE_DIRS_ROOT=<external-temp>/p6-rh-iuiL3A/rune-dirs` (desktop SQLite at `<external-temp>/p6-rh-iuiL3A/rune-dirs/data/rune-opencode/opencode.sqlite`, verified path), isolated `HOME`/`TMPDIR`/XDG dirs, `LANG=en_US.UTF-8`, `LC_ALL=en_US.UTF-8`, `OPENCODE_SERVER_PASSWORD` matching isolated server. Updater off (`updater: off (scratch root (RUNE_DIRS_ROOT))`).
  - Desktop command (cwd `<repo>/packages/desktop`): `./target/debug/opencode-desktop --live --server http://127.0.0.1:53687 --directory <ALPHA_DIR> --inspect-socket <external-temp>/p6s2-<rand>.sock` (`<ALPHA_DIR>` = `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p6-rh-iuiL3A/work/alpha`). Explicit `--server` is adopted by desktop as local `sidecar` `ServerKey` (`tabs`/`layout` rows carry `"server":"sidecar"`), so active `ServerScope` is `"local"` and Registry document storage key is bare `"workspace-registry.v1"` under namespace `opencode.global.dat`.
  - Native window inspect bridge: Rune `--inspect-socket` v2 JSON-RPC over Unix domain socket (`hello`, `windows`, `tree`, `find` read-only during observation; `window.foreground`, `window.resize` and `quit` used only in setup/cleanup phases). OS window geometry/occlusion/pointer read via read-only CoreGraphics C APIs (`CGWindowListCopyWindowInfo`, `CGEventGetLocation`) through a Python `ctypes` helper under external temp — no Win32 `PrintWindow`/`MoveWindow` on macOS and no Accessibility permission prompt.
  - Registry settings seeded only in the isolated temp DB while desktop was not running (between Boot 1 normal `quit` exit 0 and Boot 2): `settings.v3` `navigation.mode = "registry"`, `language` `{"locale":"en"}`, and `workspace-registry.v1` document `{ version: "workspace-registry.v1", entries: [{ directory: DIR_KEY, title: "P6 Form Alpha", order: 0, createdAt: ... }], scrollTop: 0, expanded: { [DIR_KEY]: true } }`. Because Rune's early boot settings load reads from the packed `boot` record written at clean quit, Boot 2 temp DB had `DELETE FROM boot WHERE id = 1` and `PRAGMA application_id = 0` applied so Boot 2 read fresh `state` rows from SQLite. All of this touched only our isolated temp SQLite DB (never user DB).
- **Neutral IDs and directories:**
  - Workspace directory `DIR_KEY` = `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode/p6-rh-iuiL3A/work/alpha` (contains no personal username prefix, no symlink aliasing — `normalize_posix` is syntactic; `DIR_KEY === ALPHA_DIR` verified `true`), workspace row title `"P6 Form Alpha"`, expanded (`expanded: { [DIR_KEY]: true }`, seeded expanded and verified rendered).
  - Root session `ses_p6_form_root` (title `"P6 Form Root"`, `directory = DIR_KEY` via `POST /api/session` `{ id, title, location: { directory } }` → HTTP 200).
  - Child session `ses_p6_form_child` (`parentID = "ses_p6_form_root"`, same directory `DIR_KEY` — observed `childDir == dirKey: true`, `childParent: ses_p6_form_root` via live `POST /api/session` after desktop connected).
  - Synthetic form IDs (created on scratch server, neutral): child form `frm_2c7c97259001Kz11v4uhXqfzco`, root form `frm_2c7c97f8b001yS6JuQzNAxiskE`.
- **Uncovered foreground window and synthetic-attendance facts (zero app pointer/keyboard input during observation windows):**
  - Rune inspect `windows` RPC after setup foreground: `shown: true`, `occluded: false`, `inputDenied: false`, `backgroundLocked: false`, `clockMode: "wall"` (JSON `{"windows":[{"key":"window-d3836c83bffeaiTOBDEmVvDZOv","frame":5,"revision":5,"idle":false,"shown":true,"occluded":false,"inputDenied":false,"backgroundLocked":false,"recording":false,"clockMode":"wall"}]}`).
  - OS CoreGraphics Z-order checks before and after **both** Window 1 and Window 2: main layer-0 window `winNum` `1390`, bounds `rect [320, 25, 1280, 860]`, `alpha 1`, `onscreen`, `frontLayer0Window` owner PID equals our desktop child PID (`80090`), `isFrontLayer0Window: true`, `overlappers_above: []` (empty array — zero layer-0 windows above ours overlapping >64 pt), and `minor_overlaps: []` (also zero small overlaps).
  - OS pointer position unchanged across every probe before and after both observation windows: `[409.5, 689.7]` — agent never moved or clicked the pointer. During observation windows our harness issued **only** read-only inspect `find`/`tree` requests and HTTP calls to the isolated server (`inputMethodsUsed: "none (only read-only inspect find/tree over socket and HTTP calls to isolated server)"`) — zero `input` or `action` inspect calls. Setup-only `window.foreground`/`window.resize` and Boot 1/DB seed happened before observation windows.

#### Window 1: child `form.created` → owning root `input` status → `DELETE` cancel clears (`[Real-host — synthetic-attendance]`)

Child `ses_p6_form_child` was spawned live after desktop connected (see spawn-order note below). Live `session.created` SSE was captured with envelope keys `["id","created","type","location","data","durable"]` and `data` keys `["sessionID","slug","version","projectID","parentID","location","subpath","title"]` (`data.sessionID = "ses_p6_form_child"`, `data.parentID = "ses_p6_form_root"`, same `location.directory`).

After child creation and 1.5 s settle (zero app input), child session row `registry-row-session:<DIR_KEY>:ses_p6_form_child` was **not** rendered in the sidebar (`childRowMatchedAfterChildCreate: false`), while owning root row `registry-row-session:<DIR_KEY>:ses_p6_form_root` was rendered with label `"P6 Form Root"`, `role: "button"`, `rect: [11, 230, 226, 28]`, and empty 16×16 status slot `registry-status-ses_p6_form_root` (`rect: [41, 236, 16, 16]`, `statusIconDescendants: []`).

| Step | Action / measurement | Observed result |
|---|---|---|
| Create child form | `POST /api/session/ses_p6_form_child/form` payload `{ "title": "Input status probe", "fields": [{ "key": "q", "type": "string", "title": "Question", "description": "Input status probe", "custom": true }] }` (schema checked against `session.ts:916-930` `FormCreatePayload` at `:99-104` and `Form.StringField` in `packages/schema/src/form.ts:53-64`) | HTTP **200**, `data.id = "frm_2c7c97259001Kz11v4uhXqfzco"`, `data.sessionID = "ses_p6_form_child"`; HTTP duration 3.13 ms |
| Wire `form.created` envelope proof | Read-only SSE listener on `GET /api/event` captured raw `form.created` | Envelope keys `["id","created","type","location","data"]`; `data` keys `["form"]` — **`data.sessionID` absent** (exercises bridge fallback); **`data.form.sessionID = "ses_p6_form_child"`**. Raw `data` snippet: `{"form":{"id":"frm_2c7c97259001Kz11v4uhXqfzco","sessionID":"ses_p6_form_child","title":"Input status probe","fields":[{"key":"q","title":"Question","description":"Input status probe","type":"string","custom":true}]}}` |
| Root row input status appearance | Poll read-only `find` by exact `rowKey` (`limit: 5`), zero app input | Label became **`"P6 Form Root (needs input)"`** in **28.74 ms from POST start** and **25.61 ms after HTTP POST response received** (detected on poll #3 of 280 capacity; well inside the ~0.1–0.5 s settle window) |
| Status icon / mark in live tree | Read-only `tree` during input state | Row label `"P6 Form Root (needs input)"`, `rect: [11,230,226,28]` unchanged; 16×16 slot `registry-status-ses_p6_form_root` retained at `rect: [41,236,16,16]` and now contains one descendant `{"rect":[42,237,14,14],"role":"icon","color":"#f2cf76ff","fill":"#00000000"}` — a **14×14 pt icon** on the semantic warning token (`status_mark` `Input` arm `icon(&ic::HELP, 14.0).color(p.warning).a11y_hidden()` at `status.rs:103`; resolved `p.warning` color in this palette render `#f2cf76ff`). `childRowPresent: false` still true. |
| In-place update (no full sidebar rebuild) | Compare full-tree row element `path` and `rect` before vs pending | `inPlaceRowPathUnchanged: true` and `inPlaceRowRectUnchanged: true` — same mounted row element key `registry-row-session:<DIR_KEY>:ses_p6_form_root`, same element `path` and same `[11,230,226,28]` rect while its label and status child updated. (Element key/path/rect identity in retained tree is recorded; no DOM node object identity claim beyond Rune tree fields.) |
| Official server status during | `GET /api/session/ses_p6_form_child/form` and `GET /api/session/ses_p6_form_child/form/<formId>` | List HTTP 200 with `count: 1` (`ids: ["frm_2c7c97259001Kz11v4uhXqfzco"]`); detail `state.status = "pending"` |
| Cancel child form | `DELETE /api/session/ses_p6_form_child/form/<formId>` (official `session.form.cancel` route `session.ts:963`) with zero app input | HTTP **204** (NoContent; HTTP duration 1.25 ms); SSE `form.cancelled` `data.sessionID = "ses_p6_form_child"` |
| Input status clears | Poll read-only `find` until label no longer contains `needs input`, then full `tree` | Label returned to **`"P6 Form Root"`** in **14.35 ms from DELETE start** and **13.11 ms after DELETE response**; `afterCancelRowSnapshot.statusIconDescendants: []` (status icon removed, 16×16 slot still retained at `[41,236,16,16]`); row `rect` still `[11,230,226,28]` |
| Official server status after cancel | `GET .../form` and `GET .../form/<formId>` | List `count: 0`; detail `state.status = "cancelled"` |
| STAT priority note | During this window root had no `failed` (`info.outcome_str()` not failed) and no `approval` (`permission` none), so `Input` won `failed > approval > input > working > unread > idle`; after cancel with no candidates remaining row returned to `Idle` (no status label, `{{title}}` alone per `rune.registry.sessionStatus = "{{title}} ({{status}})"` and `status_label(Idle) = None`). | Matches `status.rs:62-77` priority resolver and `status.rs:81-90` labels |

#### Window 2: root form parity create → `input` → `reply` clears (`[Real-host — synthetic-attendance]`)

- Create on root: `POST /api/session/ses_p6_form_root/form` with `{ title: "Root input parity probe", fields: [{ key: "q", type: "string", title: "Question", description: "Root parity probe", custom: true }] }` → HTTP **200**, `form.id = frm_2c7c97f8b001yS6JuQzNAxiskE`, SSE `form.created` `data.form.sessionID = "ses_p6_form_root"` (`data.sessionID` absent).
  - Timing honesty: this root `POST` took **2428.91 ms** server-side (isolated server latency on that call; observed earlier run-2 root POST took 662.57 ms server-side). Measured from client `POST` start to `needs input` was `2470.61 ms`, and measured **from HTTP POST response received** was **41.74 ms** — i.e., once the server completed and emitted `form.created`, the adapter bridge reflected root input status in 41.74 ms (consistent with Window 1's 25.61 ms post-response). Both numbers are recorded rather than hiding server POST latency.
  - During pending: label `"P6 Form Root (needs input)"`, 14×14 icon `rect [42,237,14,14]` `color #f2cf76ff` in 16×16 slot, row `rect` unchanged.
- Reply on root: `POST /api/session/ses_p6_form_root/form/<formId>/reply` payload `{ "answer": { "q": "pong" } }` (`Form.Reply` schema `form.ts:168-171`, route `session.ts:947-961`) → HTTP **204**; SSE `form.replied` `data.sessionID = "ses_p6_form_root"`.
  - Label cleared to `"P6 Form Root"` in **21.92 ms from reply start** and **17.91 ms after reply response received**.
  - Official server `GET /api/session/ses_p6_form_root/form` after reply → HTTP 200 `count: 0`.

#### Official status parity and child parent-knowledge boundary (stated precisely, never overstated)

- **Official parity basis observed:** server form-list counts and `state.status` (`pending` during input mark, `cancelled` after cancel, empty list after reply) were queried directly from the isolated server and match the row's input status appearance/clearing. Official status derivation parity is also supported by code audit: both `session_rows` (`workspace/registry.rs:422-427`) and official `MarksSnapshot::marks_for_root` (`apps/desktop/src/session/meta/status.rs:70-80`, doc `:69` "Exact parity with `App::marks(root_id)`") read the **same** `family_requests(root)` (`status.rs:52-54`, family `root_of` match in `requests_matching` `status.rs:322-324,369-388`) so `form.is_some()` drives `input` in `session_rows` and `attention = permission.is_some() || form.is_some()` in official `marks` (`tab_status_of_with` `shell/tabs/actions.rs:299-304` / `status_here` `:315-316`).
- **What was not separately observed:** we did not open a root official session tab in the window to capture its tab icon side-by-side (would require `action`/input or extra routing changes); official tab visual icon parity is therefore supported via the shared `MarksSnapshot` code path and server pending state, not a separate tab-icon screenshot/tree capture. Visual/human confirmation stays `pending (manual/human-attended)`.
- **Child spawn-order boundary observed (honest finding):** in an earlier attempt on the **same binary SHA `8eafa711...`** (run 2), creating both root and child sessions via HTTP **before** launching desktop resulted in child `form.created` (HTTP 200, server pending list count 1, `state.status` `"pending"`, `data.form.sessionID` child) **not** setting root `needs input` within a 4.0 s window (280 `find` polls), and child form `DELETE` cancel still cleared server form state cleanly (`count` 1→0, `state.status` `"cancelled"`). Root-form create/reply in that run did pass on the same binary (input at 29.53 ms after POST response, clear at 26.9 ms after reply response). Source diagnosis: desktop's startup `SESSION_INDEX_PATH` is `/api/session?parentID=null&archived=false&order=desc&limit=500` (`crates/opencode-kit/src/client/worker.rs:38`), which loads root sessions only, so desktop had not learned child `parentID` and `s.root_of(child)` (`shell/tabs/actions.rs:258-278`) fell back to `child` in both the bridge and `family_requests`. In real subagent flow the child is spawned while desktop is running: live `session.created` with `data.parentID` triggers desktop `apply_created` (`apps/desktop/src/session/events/mod.rs:636-664`), which records parent in `s.sessions` (`:650-664`) before family routing needs it. Spawning child after desktop SSE connection (Window 1 above) exercised the WR-02 adapter bridge fallback + `root_of` child→root mapping end-to-end and passed in 28.74 ms. Both the run-2 limitation (pre-existing child not in root-only startup index) and run-3 pass are reported here rather than omitting run 2.

#### Real-host process lifecycle and cleanup

- Boot 1 desktop closed via inspect `quit {"confirm": true}` (normal quit path `request_programmatic_quit`): exit code **0**, `remainingInGroup: []` (no surviving processes in its group).
- Boot 2 (observation) desktop closed via inspect `quit {"confirm": true}`: exit code **0**, `remainingInGroup: []`.
- Isolated server we spawned (`pid/pgid 80074`, own process group) was stopped with `SIGTERM` sent **only** to `-80074` (our own spawned process group): exited with code **143** (`128 + SIGTERM(15)`, standard signal termination status — no broad `pkill`, no signal to any pre-existing process).
- `ps` verification after harness and again after Task 3: `opencode-desktop` process list `[]` (same as pre-run `[]`), zero processes matching harness ports/temp dirs/socket names.
- Temporary harness files (`realhost.mjs`, `winprobe.py`, `p6-rh-iuiL3A` DBs/cache/browser download logs, `06-04-run` logs/results, temp `.sock` files) were all under external temp — never inside the repo — and were deleted after SUMMARY verification (cleanup verification recorded in Self-Check below). Pre-existing browser/engine/user cache dirs outside temp were checked (`~/Library/Caches` and `~/Library/Application Support` showed no new Rune/browser-engine profile folders created by these runs).

### Human-attended items (kept literally pending — never upgraded)

The following remain exactly `pending (manual/human-attended)`:

- Human-attended visual confirmation of Registry row input/question status icon shape/color/theme legibility (light/dark/high-contrast) and label layout/truncation on an expanded root row when child forms arrive and settle.
- Human-attended live interaction verification of child question form reply/cancel through the actual desktop UI and matching official tab/sidebar status side-by-side (`pending (manual/human-attended)`).
- Any other human-attended visual/a11y/UIA/RTL/motion gates from later phases (Phase 12 layered acceptance). Synthetic-attendance observations above are agent-observed with zero app input during observation windows; they are labeled `[Real-host — synthetic-attendance]` and do not substitute for human attendance.

## Disposition Closure Summary (`04-REVIEW-DISPOSITION.md`)

Only `Source` cells of the 10 Markdown rows were edited by us. YAML `findings[].disposition` values and frontmatter counts in the file already held the target mapping from the checkpoint and were verified to match; titles, IDs, severities, order, `recorded: 2026-12-28T16:43:29.329Z`, table header and trailing prose were byte-compared against archived pre-Phase-6 `407d76668e` and confirmed identical. Pre-existing Source cells in HEAD (`0fc62d3586`) carried a prior interrupted Windows run's binary SHA (`f7fb1893...`) and timings (`178.8`/`166.0` ms); we replaced them with this run's verified current line references and this run's own observed evidence so nothing unverified is claimed as ours.

| ID | Disposition | Source evidence classes (in `04-REVIEW-DISPOSITION.md`) |
|---|---|---|
| WR-01 | `skipped` | `[Code audit]` + quick task `261229-w80` (cited, present) |
| WR-02 | `fixed` | `06-03` adapter bridge `[Code audit]` + `[Model/Story — persists()==false]` dirty trace + `[Real-host — synthetic-attendance]` child form/cancel and root reply parity on binary SHA `8eafa711...` |
| WR-03 | `fixed` | `[Code audit]` `session_cache.rs` epoch/seq LRU eviction with hysteresis, `cancel_request`, no `keys().next()`/`next_attempt` |
| WR-04 | `fixed` | `[Code audit]` `focus.rs` `tx.clock()`/`tx.input_waiting()`/logical now, `state.rs` field removal, single guarded `registry_mut` on `next != before`, Idle fast exit, `prepare` real clock |
| WR-05 | `fixed` | `[Code audit]` `sessions.rs` expanded-only reload, reload-frame collapsed cancellation, `row_index` from loaded expanded keys; Phase 8 `open`/`row_open` switch noted |
| WR-06 | `fixed` | `[Code audit]` sync contract comment, dead post-fetch guards removed, `Requested` fields cleaned, `tombstone_ids` and `epoch` preserved |
| IN-01 | `open` | `[Code audit]` attempt part removed; `with_scroll_top`/`entry_for_key`/`version`/`project::is_visible_row` deferred to Phase 11/12 |
| IN-02 | `fixed` | `[Code audit]` shared `RegistryStatusCandidates::project` + `[Model/Story — persists()==false]` observed muted outputs and truthful labels |
| IN-04 | `open` | `[Code audit]` `ScrollState` deferred to Phase 7 explicit `ScrollState` machine work |
| IN-03 | `fixed` | `[Code audit]` `focus.rs` `rendered_session_owner`/`session_elem_matches` `rest == session.id`, no `split(':')`/`split_once(':')`, exact `restored_target`, `(not in the current review)` note preserved |

Checker outputs (all exit `0`):

- Plan Task 3 embedded Node checker: `OK rows=10 open=2` (`TASK3 AUTOMATED EQUIVALENT: PASS (exit 0)` for the full `<automated>` block equivalent).
- Verbatim unmodified PITFALLS §1.3 checker:
  `OK .planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md: rows=10, open=2`
  `OK .planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REVIEW-DISPOSITION.md: rows=7, open=3`
- Column-count check on `04-REVIEW-DISPOSITION.md`: every one of the 12 table lines has `headerCols = 6` split cells (no unescaped `|` inside any Source cell).
- Historical archived files unchanged: `git diff --name-only` on `04-01-SUMMARY.md`, `04-02-SUMMARY.md`, `04-VERIFICATION.md`, `04-REVIEW.md`, `v1.0-MILESTONE-AUDIT.md`, `v1.0-REQUIREMENTS.md`, `v1.0-ROADMAP.md` empty both for working tree vs HEAD and for `407d76668e` → working tree/HEAD (`03-REVIEW-DISPOSITION.md` also untouched by us).
- External backup `planning-backup/04-REVIEW-DISPOSITION.md` was created before editing (SHA matched pre-edit file) and removed (`rm -rf`) only after all Task 3 checks passed.

## Task Commits

No commits were created (executor override explicitly forbids git add/git commit):

1. **Task 1: Run final build, feature clippy, desktop build, guardrails and web clock checks** — `—` (not committed by instruction)
2. **Task 2: Run code audits, untracked guard, scope checks and headless Story observation** — `—` (not committed by instruction)
3. **Task 3: Update 04-REVIEW-DISPOSITION.md verified closure rows, counts and Source evidence** — `—` (not committed by instruction)

**Plan metadata:** `—` (not committed by instruction)

_All task edits remain uncommitted in the working tree; `git diff --cached --name-only` is empty. Zero `git add`, `git commit`, `git reset`, `git checkout`, `git restore`, `git stash`, `git switch`, branch, or worktree mutations were run (only read-only `git status`, `git diff`, `git log`, `git show`, `git rev-parse`, `git ls-files` were used)._

## Files Created/Modified

- **Modified (task deliverable):** `.planning/milestones/v1.0-phases/04-session-projection-status-relative-time/04-REVIEW-DISPOSITION.md` — 10 Markdown `Source` cells updated with verified current `file:line` citations and this run's own separated evidence; dispositions/counts/historical fields preserved; uncommitted.
- **Created (plan summary):** `.planning/phases/06-session-cache-event-focus-debt/06-04-SUMMARY.md` — this summary; uncommitted.
- **Tracking files updated by official non-git `gsd_run query` verbs only** (never `gsd_run query commit`), all exit `0`:
  - `.planning/ROADMAP.md` via `roadmap.update-plan-progress "06"` — returned `{"updated": true, "phase": "06", "plan_count": 4, "summary_count": 4, "status": "In Progress", "complete": false, "verification_stale_check_indeterminate": false}` (no `missing_phase_details` decline). Applied `**Plans**: 4/4 plans executed` and `- [x] 06-04-PLAN.md` (all four plan checkboxes checked); GSD keeps the phase-level status `In Progress` / summary checkbox unchecked until phase verification completes.
  - `.planning/STATE.md` via `state.advance-plan` (`{"advanced": false, "reason": "last_plan", "current_plan": 4, "total_plans": 4, "status": "ready_for_verification"}` — sets frontmatter `status: verifying` and Current Position `Status: Phase complete — ready for verification`), `state.update-progress` (`completed: 4, total: 4, percent: 14`), `state.record-metric --phase "06" --plan "04" --duration "40 min" --tasks "3" --files "1"`, five `state.add-decision --phase "06" --summary ...` calls (all `"added": true`), and `state.record-session --stopped-at "Completed 06-04-PLAN.md" --resume-file "None"` (`stopped_at: Completed 06-04-PLAN.md` confirmed on disk).
  - `.planning/REQUIREMENTS.md` via `requirements.ready-ids` and `requirements.mark-complete`: `ready-ids "<abs 06-04-PLAN.md>" DBT-02 DBT-03 DBT-04 DBT-05` returned `{"ready": ["DBT-02","DBT-03","DBT-04","DBT-05"], "blocked": [], "total": 4}`; `mark-complete` received only those four ready IDs and returned `"marked_complete": ["DBT-02","DBT-03","DBT-04","DBT-05"]`, `"already_complete": []`, `"write_set_complete": true` (both checkbox `[x]` and traceability `Complete` applied for all four). Frontmatter `requirements-completed: [DBT-02, DBT-03, DBT-04, DBT-05]` matches this exactly.
  - Pre-existing note: before this execution began, `git status --short` already showed `.planning/STATE.md` and `.planning/state.json` modified by the orchestrator's Phase 6 startup; those changes were preserved and never reverted.

## Decisions Made

- Record only our own observed real-host evidence in `04-REVIEW-DISPOSITION.md` WR-02 Source: replaced the prior interrupted attempt's committed Source cells (which cited an earlier Windows SHA `f7fb1893...` and timings) with our macOS native run's binary SHA `8eafa711...`, timings, icon geometry/color, server status transitions and explicit synthetic-attendance/human-pending labels.
- Preserve `open` dispositions for `IN-01` (only the `attempt` binding/fields were Phase 6 scope; remaining helpers/`version` cleanup belongs to Phase 11/12) and `IN-04` (Phase 7 `ScrollState`), and `skipped` for `WR-01` (moot after `261229-w80`), yielding exact counts `open: 2`, `fixed: 7`, `skipped: 1`, `deferred: 0`, `total: 10`.
- Use Rune's built-in `--inspect-socket` JSON-RPC bridge (read-only `find`/`tree`/`windows`) plus CoreGraphics window-list reads on macOS to observe a real native `--live` window with zero pointer/keyboard input during observation windows, avoiding Windows-only tools (`PrintWindow`, Win32 Z-order) and avoiding any Accessibility permission prompt.
- Spawn the child session via official `POST /api/session` after desktop has connected to SSE (rather than pre-seeding child before boot), because desktop's startup session index intentionally loads `parentID=null` root sessions and learns child parentage from live `session.created` `data.parentID`; documented both the pre-boot-child limitation and live-spawn pass on the same binary SHA.
- Populate the cold Cargo/rustup dependency caches without modifying `Cargo.lock` or manifests (`cargo fetch --locked` and `rustup target add`), routing downloads through the machine's already-enabled local proxy (`127.0.0.1:7890`) after direct downloads ran at ~44 KB/s / ~2 KB/s, then running every mandated `--offline` verification command cleanly.

## Deviations from Plan

**No Rust/source/Cargo files were modified by this plan and zero Rules 1–2 code auto-fixes were needed.** All deviations are environment/platform command-equivalence adaptations, cold-cache/toolchain environment blockers (Rule 3), or real-host harness methodology facts; no check was skipped or weakened.

1. **[Environment/platform — macOS without `pwsh`, `cargo test` prohibition, Windows paths]** (Found during: Tasks 1–3)
   - **Issue:** Plan authored on Windows references `pwsh scripts/guardrails.ps1`, `pwsh scripts/web.ps1 -Check`, `opencode-desktop.exe`, non-local Windows context paths (`C:\...`), and PowerShell `<automated>` scripts marked `[UNVALIDATABLE]`. On this machine `pwsh` is not installed, platform is macOS (`Darwin` arm64), binary has no `.exe`, and `packages/desktop/AGENTS.md` forbids any tests.
   - **Fix:** Used real local context paths (`$HOME/.config/opencode/gsd-core/...`); cwd always `packages/desktop`; binary `./target/debug/opencode-desktop`; guardrails via official `bash scripts/guardrails.sh` (`packages/desktop/AGENTS.md:32` — exact same `scripts/guardrails/run.mjs` 14 checks, `14/14 passed`); `web.ps1 -Check` via its two exact constituent steps (wasm32 `cargo check` with exact `web.ps1:63-127` `CARGO_ENCODED_RUSTFLAGS` and `bun scripts/web-clock.ts`); executed every logical assertion of Task 2 and Task 3 `<automated>` PowerShell blocks via Node/bash equivalents with all conditions verified passing. Never ran `cargo test` or added tests.
   - **Files modified:** none (verification-only).
   - **Verification:** Table in `[Build/check]` and `TASK2 AUTOMATED EQUIVALENT: ALL ASSERTIONS PASS (exit 0)`, `TASK3 AUTOMATED EQUIVALENT: PASS (exit 0)`.
   - **Committed in:** `—` (no commits by instruction).
2. **[Rule 3 - Blocking issue / cold environment] Missing Cargo `rune` git checkout and cold registry on this machine made mandated `--offline` checks exit `101`** (Found during: Task 1)
   - **Issue:** First run of `cargo check -p opencode-feature-workspace-registry --offline` and `cargo clippy ... --offline` exited `101`: `can't checkout from 'https://github.com/anomalyco/rune': you are in the offline mode (--offline)` (`$HOME/.cargo/git/checkouts` did not exist; prior attempt's `p6-verify/cargo.log` showed direct git fetch failed with `curl 56 Recv failure: Connection reset by peer`). No Rust workspace target artifacts had ever been built here either.
   - **Fix:** Fetched **already-declared, already-locked** dependencies without changing any manifest/lockfile using `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo fetch --locked`. Initial direct download ran ~10 min at ~44 KB/s for `rune` (242k-object pack) and ~2 KB/s for rustup component; verified `verge-mihomo` local proxy already running and enabled in macOS system settings at `http://127.0.0.1:7890` (tested ~5 MB/s via proxy). Terminated **only our own two download process groups** (`PGID` 64433 and 64559, verified group ownership via `ps` tree inspection first; both exited via our SIGTERM and background notifications confirmed exit 143), removed orphaned `tmp_pack_*` of our own aborted fetch, and re-ran both through proxy env (`HTTPS_PROXY=http://127.0.0.1:7890`, `HTTP_PROXY=http://127.0.0.1:7890`) — both completed with exit `0` in seconds. Then ran all four plan Cargo commands with `--offline` from `packages/desktop`, all exit `0`.
   - **Files modified:** none in repository; verified `git diff --name-only` on `Cargo.lock`, desktop `Cargo.toml`, feature `Cargo.toml` empty. No new dependencies added (only fetching `Cargo.lock` entries into user cargo cache).
   - **Verification:** Steps 1–4 in `[Build/check]` all exit `0`, clippy `-D warnings` zero diagnostics, guardrails 14/14, wasm32 check and web-clock pass.
   - **Committed in:** `—` (no commits by instruction).
3. **[Environment/toolchain — missing `wasm32-unknown-unknown` target for pinned `1.99.1`]** (Found during: Task 1 pre-check)
   - **Issue:** `rustup target list --installed` inside `packages/desktop` (active toolchain `1.99.1` from `rust-toolchain.toml`) listed only `aarch64-apple-darwin`; `web.ps1 -Check`'s wasm32 cargo check requires the `wasm32-unknown-unknown` stdlib target. (`04-02-SUMMARY` on another machine already had it; this machine's toolchain folder was installed 22:34 without it.)
   - **Fix:** Ran `rustup target add wasm32-unknown-unknown --toolchain 1.99.1` (through local proxy after direct slowness) — succeeded exit `0`; `rustup target list --installed --toolchain 1.99.1` now lists both targets. No `rust-toolchain.toml` or Cargo file edit.
   - **Files modified:** none in repository (rustup toolchain dir only).
   - **Verification:** wasm32 `cargo check` with exact `web.ps1` flags exited `0`; `bun scripts/web-clock.ts` exited `0` clean.
   - **Committed in:** `—` (no commits by instruction).
4. **[Rule 3 / environment methodology — real-host native harness on macOS]** (Found during: Task 2 item 5)
   - **Issue:** Plan's example real-host procedure assumed Windows-style pre-seeding and tools and pre-seeding both sessions before launch. Three concrete environment behaviors differed: (a) Rune's early boot settings read from packed `boot` table record rather than direct offline SQL edits to `state`, so `settings.v3` seeded into `state` alone was ignored on first relaunch; (b) explicit `--server http://127.0.0.1:<port>` is adopted as local `sidecar` server (`ServerScope::local()`), so the active Registry document key is bare `"workspace-registry.v1"` not `<url>\0workspace-registry.v1`; (c) desktop's startup session index (`SESSION_INDEX_PATH`, `worker.rs:38`) is `parentID=null` root-only, so pre-boot-created child sessions are not in `s.sessions` until live `session.created` supplies `parentID` (observed run-2 non-trigger within 4 s window on same binary SHA).
   - **Fix:** In isolated temp DB only (desktop cleanly quit first), seeded `settings.v3.navigation.mode="registry"`, `language={"locale":"en"}` and bare `workspace-registry.v1` (workspace `P6 Form Alpha`, expanded) and cleared `boot` row + `PRAGMA application_id = 0` so Boot 2 loaded from `state`. Drove native window via Rune `--inspect-socket` JSON-RPC (read-only `find`/`tree`/`windows` in observation windows; `window.foreground`/`resize` setup-only; normal `quit` `{confirm:true}` → exit `0`) and read-only CoreGraphics window/pointer probes. Spawned child session via `POST /api/session` **after** desktop connected to SSE (real subagent spawn order). Recorded run-2's non-trigger and diagnosis explicitly alongside run-3's pass — nothing hidden or upgraded.
   - **Files modified:** only temporary helper scripts/DBs outside repo under `<external-temp>`; zero repo source files touched.
   - **Verification:** Window 1 child create/cancel and Window 2 root create/reply all passed on uncovered foreground native window (`occluded: false`, `overlappers_above: []`, zero app input), desktop exited `0` via normal quit, all temp files cleaned (Self-Check).
   - **Committed in:** `—` (no commits by instruction).
5. **[Deviation from default GSD commit protocol — mandated by prompt/global AGENTS.md]** (All tasks + metadata)
   - **Issue:** Default `execute-plan.md` and `<task_commit_protocol>` call for per-task `git add`/`git commit` and final `gsd_run query commit`.
   - **Fix:** Explicitly overridden by global `AGENTS.md` ("Do not run `git add`... Do not run `git commit`"), plan `<prohibitions>`, `06-CONTEXT.md` `[验证/Git]` and prompt `<objective>` override. Skipped all git staging/commit and commit-only HEAD guards; used non-git `gsd_run` state/ROADMAP/requirements verbs only; recorded `commits: 0`.
   - **Verification:** `git diff --cached --name-only` empty at start, after every task and in Self-Check.
   - **Committed in:** `—` (none by instruction).

---

**Total deviations:** 0 code auto-fixes (Rules 1–2); 4 environment/platform/Rule-3/methodology deviations documented above (1 platform command-equivalence covering Tasks 1–3, 1 cold Cargo cache Rule 3 blocker, 1 missing wasm32 target blocker, 1 macOS real-host harness methodology deviation) plus the mandated no-git-commit protocol override. **Impact on plan:** No check weakened or skipped (all equivalents passed), no scope creep, no source or dependency edits, and disposition Sources cite only verified line numbers and this run's own observed evidence.

## Issues Encountered

- Cold offline Cargo cache and throttled direct network to GitHub/rustup (resolved via locked `cargo fetch --locked` through the existing local proxy, plus `rustup target add` — see Deviations 2–3). All subsequent `--offline` build/clippy/check commands passed first try after cache population.
- Pre-boot child session creation did not trigger root `needs input` in real-host run 2 because desktop startup loads only `parentID=null` sessions; diagnosed to `SESSION_INDEX_PATH` and official `apply_created`, then re-ran with live child spawn after SSE connection and observed full WR-02 behavior on the identical binary (see `[Real-host — synthetic-attendance]` boundary note).
- Isolated server `POST /api/session/ses_p6_form_root/form` in Window 2 took 2428.91 ms server-side on that call (client bridge still reflected status 41.74 ms after POST response); both server duration and post-response bridge latency are recorded transparently.
- My first ad-hoc wrapper around the PITFALLS §1.3 checker added an extra `cells.length !== 5` assertion that forgot the trailing empty string from `.split("|")` (6 parts for 4 columns, 7 for 5) and thus falsely flagged untouched `03-REVIEW-DISPOSITION.md`. Re-ran the **verbatim unmodified** PITFALLS §1.3 checker (passed both files, exit `0`) plus a correct separate `cells.length === headerCols` check (all 12 lines pass).

## User Setup Required

None - no external service configuration required.

## Known Stubs

None — this plan edited only one disposition Markdown file and created this SUMMARY; zero source code stubs, placeholders, mocks or hardcoded UI values were introduced.

## Next Phase Readiness

- Phase 6's four plans (`06-01` through `06-04`) all have `status: complete` SUMMARY records, build/clippy/guardrails/web checks pass, Story dirty trace and real-host synthetic WR-02 evidence are captured under separated classes, and `04-REVIEW-DISPOSITION.md` consistently reflects verified closures.
- Ready for Phase 7 (`DBT-01` explicit `ScrollState` state machine and `04-IN-04`/`03-IN-02` closure) after orchestrator verify-work / phase transition flow. Remaining Phase 6 non-blocking carryovers by design: `IN-01` helper/`version` cleanup (Phase 11/12), `IN-04` `ScrollState` (Phase 7), Phase 8 `open`/`row_open` reload switch, and human-attended visual/status items kept `pending (manual/human-attended)`.
- Requirements traceability note: GSD `ready-ids`/`mark-complete` marked `DBT-02..05` complete as returned ready by the official verb (all siblings complete). Because `REQUIREMENTS.md`'s `DBT-05` sentence also mentions unused helper/`version` removal, note that `IN-01`'s non-attempt helper/`version` portion is explicitly assigned to Phase 11/12 by `ROADMAP.md:30,40` and `06-CONTEXT.md` and remains `open` in `04-REVIEW-DISPOSITION.md` — recorded here so the traceability box never obscures the deferred helper scope.
- Phase 6 closeout bookkeeping (`04-UAT.md`, gate UAT/status reconciliation, debug note and milestone-level items in PITFALLS §6 items 2–3) was intentionally **not** touched — plan `prohibitions` forbid rewriting historical `04-VERIFICATION`/milestone files and restrict this plan's edit to `04-REVIEW-DISPOSITION.md`; Phase 12 owns milestone-wide bookkeeping reconciliation per `ROADMAP.md:31`.

## Self-Check: PASSED

- [x] Root pin guard (`<project_root_pin>`) ran and passed (`ROOT PIN OK`) before the first Edit/Write and again before all `gsd_run` state-tracking writes; never ran in a wrong checkout.
- [x] Planned artifacts exist on disk: `FOUND` `06-04-SUMMARY.md` and `04-REVIEW-DISPOSITION.md`. `04-REVIEW-DISPOSITION.md` differs from HEAD (`git diff --name-only -- $p` non-empty) while `04-VERIFICATION.md`, `04-01-SUMMARY.md`, `04-02-SUMMARY.md`, `04-REVIEW.md` and `v1.0-MILESTONE-AUDIT`/`v1.0-REQUIREMENTS`/`v1.0-ROADMAP` diffs are all empty (working tree and vs `407d76668e`).
- [x] Disposition consistency re-verified after edits and state updates: plan Task 3 embedded Node checker prints `OK rows=10 open=2`; verbatim unmodified PITFALLS §1.3 checker prints `OK` for both `04-REVIEW-DISPOSITION.md` (`rows=10, open=2`) and `03-REVIEW-DISPOSITION.md` (`rows=7, open=3`); all 12 table lines have exact header column count (no raw `|` inside Source); titles/IDs/severities/order/`recorded`/trailing prose byte-match `407d76668e`; `261229-w80` cited; frontmatter counts `open: 2, fixed: 7, skipped: 1, deferred: 0, total: 10`.
- [x] Zero git mutations and zero commits: HEAD remained `0fc62d358648b25ae782c53d92b6c606017acd64` from start to end (`HEAD_NOW` check matched); `git diff --cached --name-only` is empty (`""`); no `git add`/`git commit`/`git reset`/`git checkout`/`gsd_run query commit` was run. `commits: 0` recorded in SUMMARY frontmatter (`actuals.commits` and top-level `commits`).
- [x] Task 1 `[Build/check]` all green on final source tree from `packages/desktop`: feature check (`0` warnings), feature clippy `-D warnings` (`0` diagnostics), desktop check and build (exit `0`), `bash scripts/guardrails.sh` `14/14 passed`, wasm32 `opencode-web` check with exact `web.ps1` flags (exit `0`), `bun scripts/web-clock.ts` clean (`2088 files in 60 crates, no std::time::Instant or SystemTime::now`). No `cargo test` run, no tests added, no `Cargo.toml`/`Cargo.lock`/`requirement*.md` changes.
- [x] Task 2 manual untracked guard, line budgets (all touched `<= 760`, Story `685 <= 720`), forbidden-surface checks (working tree, staged index, `407d76668e..HEAD`, `0fc62d3586` all empty), literal token gates, `#[allow(dead_code)]` zero and full Task 2 `<automated>` Node equivalent (`TASK2 AUTOMATED EQUIVALENT: ALL ASSERTIONS PASS (exit 0)`) passed; current `rg` line references cited in `[Code audit]`.
- [x] `[Model/Story — persists()==false]` headless `Workspaces/Registry` `Status & time` exited `0` and showed candidate-document label, truthful `muted projection` outputs, `Session event dirty trace` with `activity root (dirty owning root row): true` and `activity child (not indexed): false`, existing status/time readouts, and intact `VARIANTS` `0..6` / `KEYS`. Evidence classes kept separate; no class upgraded.
- [x] `[Real-host — synthetic-attendance]` recorded with real binary SHA `8eafa71157ae472af3ffa1263b013e76d47a59adda32a80e3578e53f809323db`, UTC/local timestamps, isolated `RUNE_DIRS_ROOT`/server DB/ports, neutral IDs and paths, uncovered-window facts (`occluded: false`, `overlappers_above: []`, `isFrontLayer0Window: true`, pointer unchanged `[409.5, 689.7]`), child form `POST` → root `"P6 Form Root (needs input)"` in 28.74 ms and `DELETE` cancel clear in 14.35 ms, and root reply parity — plus explicit caveats (synthetic only, child parent knowledge from live `session.created`, run-2 pre-boot child non-trigger reported). Human-attended items remain literally `pending (manual/human-attended)`.
- [x] Coverage block self-check passed: `gsd_run query uat.classify-coverage --summary ...` exited `0`, returned valid JSON with `"mode": "coverage"`, `"total": 5`, `"errors": []`, `"missing_block": false` (no `missing_block: true` and no `malformed_block` in `errors`).
- [x] Non-git tracking updates all exited `0` and match disk/SUMMARY: `roadmap.update-plan-progress "06"` (`updated: true`, no `missing_phase_details` decline; `ROADMAP` shows `4/4 plans executed` and `- [x] 06-04-PLAN.md`), `state.advance-plan` (`last_plan` → phase status `verifying` / `Phase complete — ready for verification`), `state.update-progress` (`completed: 4`), `state.record-metric` (`duration: "40 min"`, `--tasks 3`, `--files 1`), five `state.add-decision` calls (`added: true`), `state.record-session` (`stopped_at: Completed 06-04-PLAN.md`). `requirements.ready-ids` returned all four `DBT-02..05` (`blocked: []`), `mark-complete` marked exactly those four (`write_set_complete: true`, all `Complete` in `REQUIREMENTS.md`), matching SUMMARY frontmatter `requirements-completed: [DBT-02, DBT-03, DBT-04, DBT-05]`. `DBT-05` helper-cleanup deferral nuance documented above.
- [x] Temp, file and process hygiene verified: external temp root `/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode` is completely empty after cleanup (`ls -A` empty), `planning-backup` and orphaned prior-run `p6-verify` removed, `/tmp/nope` removed, zero temp helper scripts in repo. Self-check initially caught a stray 0-byte `packages/desktop/-` accidentally created by our own `node -` script using `process.argv[1]` (`"-"` for stdin) with `fs.writeFileSync`; verified 0 bytes, removed it (`rm -f -- packages/desktop/-`), and re-ran `git status --porcelain` and `git ls-files --others --exclude-standard`: `git diff --name-only -- packages/ docs/` is empty and the only untracked file in the repository is `.planning/phases/06-session-cache-event-focus-debt/06-04-SUMMARY.md` itself. No `opencode-desktop` or harness child processes remain running.
- [x] No personal `/Users/` paths in `06-04-SUMMARY.md` or `04-REVIEW-DISPOSITION.md` (`rg` verified zero matches).
