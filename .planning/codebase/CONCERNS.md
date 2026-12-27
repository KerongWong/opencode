---
last_mapped_commit: c354bbb1ab761ae6ed44335fa3ae4ae626750388
last_mapped_at: 2026-12-26
---
# Codebase Concerns

**Analysis Date:** 2026-12-26

## Tech Debt

**Workspace sync lifecycle still incomplete:**
- Issue: `workspace-plan` TODOs record missing boot janitor, ~23h safety snapshot rotation, and interruptible cold wake with a re-pin loop against janitor races. A keyed shared-attempt helper is also duplicated in shape across workspace provisioning, filesystem search, and session run coordination.
- Files: `packages/core/src/workspace.ts:818-822`, `packages/core/src/filesystem/search.ts`, `packages/core/src/session/run-coordinator.ts`
- Impact: provisioned resources and snapshots can be orphaned after crashes; wake and janitor activity can race; three hand-rolled concurrency helpers drift independently.
- Fix approach: implement the boot janitor and snapshot rotation, make cold wake interruptible with a re-pin loop, then extract one keyed join/cancel/drop-on-settle helper and add `@anomaly/tear` lifecycle tests.

**File mutation side-effect pipeline incomplete:**
- Issue: TODOs in the mutation service and edit/write tools mark missing watcher/file-edit events, snapshots/undo, LSP notifications/diagnostics, multi-file transactions/rollback, and crash recovery/idempotency between `Tool.Called` and durable settlement. Edits are applied sequentially and report partial application.
- Files: `packages/core/src/file-mutation.ts:189-195`, `packages/core/src/tool/plugin/edit.ts:278-280`, `packages/core/src/tool/plugin/write.ts:29-31`
- Impact: clients and file trees miss edits, multi-file patches can partially apply, users have no snapshot/undo path, and retried calls can repeat side effects.
- Fix approach: add durable mutation intent/idempotency at the tool-call boundary, stage multi-file writes for atomic apply, publish watcher/file-edit events after settlement, and integrate snapshot + LSP hooks as those services arrive.

**Persistent mode is implemented as a synthetic-message hack:**
- Issue: `HACK` comments document that persistent mode's deadline/clock are stored as hidden synthetic messages, rewritten to developer messages on output, and that the plugin reads core's `Session.Service` directly until plugins can read history.
- Files: `packages/core/src/plugin/persistent.ts:19-25`, `packages/core/src/plugin/persistent.ts:87-121`
- Impact: behavior depends on synthetic message envelopes surviving compaction/restart, tightly couples a provider plugin to core history APIs, and is explicitly marked "do not copy."
- Fix approach: replace with a proper persisted plugin/instruction state mechanism and expose the needed history read API to plugins; remove the message rewrite at the provider boundary.

**Compaction rebuilds the previous summary from storage and duplicates shaping:**
- Issue: TODOs state that the previous summary is reconstructed from stored messages, which drops compaction-hook edits to that message, and that `recentUserMessages`/`estimatePrompt` repeat the runner's unsupported-media and image-budget passes, overestimating image-heavy sessions.
- Files: `packages/core/src/session/compaction.ts:769`, `packages/core/src/session/compaction.ts:1198`
- Impact: plugin/compaction customizations to prior summaries are lost, and image-heavy sessions can trigger earlier compaction than necessary.
- Fix approach: pass the runner-shaped context, previous summary, and media budgets into compaction and token estimation instead of re-deriving them from storage.

**Database migration coupling to runtime search objects:**
- Issue: `SessionSearchIndex` creates runtime `session_search*` triggers/views outside migrations. Any migration that rebuilds/renames `session_v2`, `session_message`, or `session_part`, or drops indexed columns, must first drop and recreate those objects; otherwise Linux/Windows fail with `legacy_alter_table = OFF` and macOS silently leaves orphaned triggers. The migration runner also seeds from legacy Drizzle journals by timestamp prefix.
- Files: `packages/core/src/database/migration.ts:74-80`, `packages/core/src/database/migration/` (80 migration files)
- Impact: schema changes are fragile; an omitted trigger/view drop can break startup or corrupt search state across platforms.
- Fix approach: centralize drop/recreate of `session_search*` objects in a migration helper, add a migration regression test that rebuilds each indexed table, and document the invariant next to schema definitions.

**Forked Drizzle Effect SQLite adapter has unknown upstream provenance:**
- Issue: `packages/core/src/database/drizzle` is a maintained source fork of Drizzle's Effect SQLite driver/session and SQLite query builders; its README states the exact upstream revision originally copied is unknown and local adaptations must be preserved.
- Files: `packages/core/src/database/drizzle/README.md`, `packages/core/src/database/drizzle/sqlite-core/effect/`, `packages/core/test/database-drizzle.test.ts`
- Impact: upstream bug/security fixes cannot be cleanly merged automatically, and copied query-builder code can diverge from `drizzle-orm`.
- Fix approach: record the current upstream commit/version baseline, add a sync checklist and diff review step, and keep focused regression tests for every local adaptation.

**Experimental feature-flag surface is broad:**
- Issue: the flag registry contains 22 flags, including work-in-progress paths (`full_codemode`, `codemode_repl`, `codemode_agents`, `machines`, `mcp_apps`, `browser_stream_tunnel`, `artifacts`, `media_blob`, `session_asset`, `sqlite_fts`, `home_memory`, `project_overlay`, `opencode_api`). Local/dev enable most by default; releases keep them off except explicit opt-ins.
- Files: `packages/schema/src/config/flag.ts:10-48`, `packages/core/src/flag/resolve.ts`
- Impact: many partially finished code paths interact with config/policy and need separate verification; experimental API and behavior can change without compatibility guarantees.
- Fix approach: maintain an owner/status inventory, test cross-flag combinations, and delete each flag and dead branch when its feature ships (as required by `AGENTS.md`).

**Monolithic source modules concentrate complexity:**
- Issue: several high-traffic files are multi-thousand-line modules: session route (4,389 lines), client sync store (2,865), shell scanner (2,585), prompt component (2,260), mini stream transport (1,981), session tabs (1,792), automation service (1,767), MCP service (1,721), session restart recovery (1,654), Code Mode tool (1,608), Code Mode REPL (1,565).
- Files: `packages/tui/src/routes/session/index.tsx`, `packages/client/src/solid/data.ts`, `packages/core/src/shell/scan.ts`, `packages/tui/src/component/prompt/index.tsx`, `packages/tui/src/mini/stream-v2.transport.ts`, `packages/tui/src/component/session-tabs.tsx`, `packages/core/src/automation.ts`, `packages/core/src/mcp/index.ts`, `packages/core/src/session/execution/restart.ts`, `packages/core/src/codemode/tool.ts`, `packages/core/src/codemode/repl.ts`
- Impact: review difficulty, merge conflicts, and hidden state-machine interactions.
- Fix approach: split along existing explicit boundaries (state machines, render rows, wire codecs, persistence helpers) incrementally with fixture/regression coverage before moving code.

## Known Bugs

**Client ordering race for `/shell` and `/command` until they admit through the inbox:**
- Symptoms: `session.shell` and `session.command` requests stay open for the entire execution, so a `!shell`/`/command` can reach the server after a later prompt or command that was gated behind an attachment. The client adds a `sequence` chain plus `SEQUENCE_HANDOFF_MS = 250` timing shim to reduce the race.
- Files: `packages/client/src/solid/data.ts:392-411`, `packages/client/src/solid/data.ts:2212-2228`
- Trigger: a session with an attachment gate (for example desktop browser plugin attach) where a prompt and shell/command are sent in rapid succession.
- Workaround: client send-chain sequencing and the 250ms handoff wait; TODO notes the real fix is admitting `session.shell` and `session.command` through the session inbox and publishing completion as events.

**Compaction hook edits to the previous summary are dropped:**
- Symptoms: a compaction hook's edits to the prior compaction summary disappear when the next compaction rebuilds that summary from stored messages.
- Files: `packages/core/src/session/compaction.ts:769`
- Trigger: any compaction hook that mutates the summary message combined with a subsequent compaction.
- Workaround: none documented; the TODO says to read the previous summary from the hooked request once summary and recent content are not merged into one message.

**Remote and managed URIs are not materialized before provider-history lowering:**
- Symptoms: completed tool results containing remote/managed URIs can be lowered into provider history without materializing the referenced content.
- Files: `packages/core/src/session/runner/to-llm-message.ts:231`
- Trigger: tool state completed with remote or managed URI content on a non-local environment.
- Workaround: none documented; materialize such URIs before provider-history lowering.

**Abrupt owner death tears down process-daemon terminals and commands:**
- Symptoms: losing the owner connection stops the PTY daemon and all terminals/processes it owns, so background shells and interactive terminals die on an unclean server crash unless a handoff was prepared.
- Files: `packages/process-daemon/README.md:27-35`, `packages/process-daemon/src/daemon.rs`, `packages/process-daemon/src/ownership.rs`
- Trigger: server process crash/kill without sending `prepare_handoff` first.
- Workaround: planned restarts prepare a single-use handoff ticket (120s window); no persisted ownership/handoff exists for crash recovery.

**Nested forks do not reuse the root session's cache lineage:**
- Symptoms: cache keys/affinity for nested forks are not persisted as shared lineage with the root session, reducing provider prompt-cache reuse and increasing cost/latency.
- Files: `packages/core/src/session/model-request.ts:559`, `packages/core/src/session/affinity.ts`
- Trigger: fork of a fork (nested fork) continuing the same conversation prefix.
- Workaround: none documented; persist cache lineage and expose affinity through the `model.request` hook instead of plugins deriving it from `ctx.session.get`.

## Security Considerations

**No sandbox around agent tools:**
- Risk: shell, file, and web tools run with the user's full privileges. The permission system is explicitly documented as a UX aid, not a security boundary.
- Files: `SECURITY.md`, `packages/core/src/tool/plugin/shell.ts`, `packages/core/src/tool/plugin/edit.ts`, `packages/core/src/permission.ts`
- Current mitigation: per-action permission prompts and saved rules; managed policies can deny tool use.
- Recommendations: keep the no-sandbox warning prominent and require container/VM isolation for untrusted prompts or repositories; do not treat permission approvals as isolation.

**Shell permission analysis relies on a custom shell parser:**
- Risk: shell approvals are derived from parsing Bash/Zsh/PowerShell command syntax. Opaque constructs (command substitution, compound commands, heredocs, dynamic execution, invalid structure, over-length input) cannot be inspected. A parser gap could approve a broader command prefix than intended.
- Files: `packages/core/src/shell/scan.ts:3-30`, `packages/core/src/shell/scan.ts:94-95`, `packages/core/src/shell/parse.ts`, `packages/core/src/shell/permissions.ts:37-45`, `packages/core/src/permission/policy.ts`
- Current mitigation: over-length/deep constructs become `opaque`; when a shell deny rule exists, opaque commands fail closed with `UnverifiableError`; otherwise they request wildcard `external_directory` plus raw shell approval and are not saveable.
- Recommendations: retain fail-closed behavior for configured deny rules, add parser corpus/fuzz tests, and steer high-risk environments to OS/container isolation.

**Session tokens never expire by design:**
- Risk: paired session tokens are HMACs valid for a 400-day cookie window, and verification intentionally does not check timestamp expiry so already-paired tokens remain accepted until the server password is rotated. A leaked token grants indefinite API access.
- Files: `packages/server/src/auth.ts:17-18`, `packages/server/src/auth.ts:44-63`, `packages/server/test/auth.test.ts:11-30`
- Current mitigation: tokens are bound to a key derived from the server password; changing the password revokes every token. Timing-safe comparisons and signature checks reject tampering.
- Recommendations: add a token revocation/version or bounded session lifetime with refresh, and document password rotation as the revocation mechanism.

**Credentials accepted in URL query strings:**
- Risk: Basic credentials/session tokens can be supplied via `?auth_token=`, and PTY/MCP/machine connections accept ticket query parameters. URLs leak through proxies, reverse-proxy access logs, browser history, and crash dumps beyond the app.
- Files: `packages/server/src/middleware/authorization.ts:20`, `packages/server/src/middleware/authorization.ts:40-59`, `packages/server/src/request-tracing.ts:8-14`, `packages/server/src/handlers/pty.ts:120-148`
- Current mitigation: `auth_token`, machine file ticket, and connect tickets are registered with Effect URL redaction; PTY/MCP/file tickets are consumed/validated by handlers; file tickets are scoped to one path and expire after one hour.
- Recommendations: keep query credentials limited to headerless browser/WebSocket paths, prefer short-lived single-use tickets, strip credentials from any external access logs, and avoid treating redacted Effect logs as full redaction for proxies.

**Secrets stored in plaintext files and printed to stdout in foreground mode:**
- Risk: managed service config stores the server password and arbitrary `env` entries (for example provider API keys) as plaintext JSON; the generated foreground password is printed to stdout when no environment password is supplied.
- Files: `packages/cli/src/services/service-config.ts:225-233`, `packages/cli/src/services/service-registration.ts:32-42`, `packages/cli/src/server-process.ts:238`
- Current mitigation: service config and registration files are written with mode `0600` on POSIX; Windows relies on user-profile inherited ACLs; stdio mode deletes `OPENCODE_PASSWORD`/`OPENCODE_SERVER_PASSWORD` from the inherited environment and tool env strips those variables.
- Recommendations: avoid logging the password outside local diagnostics, verify restrictive ACLs on Windows, and move long-lived secrets to the OS keychain or an encrypted store where available.

**Session export sanitization is opt-in:**
- Risk: normal session export includes full message text, tool input/output, file names, paths, and metadata; secrets pasted or printed by tools are exported unless the caller requests `sanitize`.
- Files: `packages/core/src/session/transfer.ts:45-72`, `packages/core/src/session/transfer.ts:250-398`, `packages/server/src/handlers/session.ts:210`, `packages/cli/src/commands/commands.ts:504`
- Current mitigation: an explicit sanitizer replaces text, metadata, tool inputs/results, paths, and patches with redaction placeholders when `sanitize` is true.
- Recommendations: prompt or default to sanitized export for sharing workflows, and warn when exporting raw transcripts.

**Embedded/workerd listeners can explicitly run unauthenticated:**
- Risk: `ServerWorkerd.Options.password` is optional with "omit to serve unauthenticated"; `ServerProcess.start` requires a password, but embedders can construct listeners without auth.
- Files: `packages/server/src/workerd.ts:74-75`, `packages/server/src/options.ts:63`, `packages/server/src/process.ts:124-125`
- Current mitigation: Node CLI service always generates or configures a password; `ServerProcess.start` fails when password is missing; machine-link and ticket routes have narrow auth paths.
- Recommendations: require an explicit insecure flag for unauthenticated listeners and audit CORS/origin checks for embedders.

## Performance Bottlenecks

**Compaction token estimation repeats request shaping:**
- Problem: `estimatePrompt` and `recentUserMessages` repeat the runner's unsupported-media and image-budget passes, and `estimatePrompt` only sees images since the last measured anchor, so image-heavy sessions estimate high and may compact sooner than required.
- Files: `packages/core/src/session/compaction.ts:1198`, `packages/core/src/session/model-request.ts`
- Cause: estimation rebuilds messages independently instead of consuming the already-shaped runner context.
- Improvement path: pass shaped history and media bounds from the runner into estimation/compaction and test with image-heavy sessions.

**Nested fork prompt-cache lineage is lost:**
- Problem: nested forks do not inherit the root session's persisted cache lineage, reducing provider cache hits across fork families.
- Files: `packages/core/src/session/model-request.ts:559`, `packages/core/src/session/affinity.ts:5`
- Cause: cache lineage is computed from the immediate session/parent rather than persisted from the root chain.
- Improvement path: persist root lineage on session metadata and reuse it for affinity/cache keys; cover with a multi-level fork test.

**Windows PTY daemon polls instead of event-driving:**
- Problem: the process daemon's Windows backend polls every 25ms for connections/ownership, unlike Unix's poll/wake-socket loop.
- Files: `packages/process-daemon/README.md:71`, `packages/process-daemon/src/transport/windows.rs`
- Cause: Windows named pipes have no half-close and the current accept loop polls with a bounded wait.
- Improvement path: use event-driven overlapped/IOCP completion for accept/ownership state and measure idle wakeups before changing behavior.

**Desktop performance/memory requirements are tight and manually gated:**
- Problem: desktop targets hard limits of `<= 200 MB` active and `~100 MB` idle OS private memory, with caches, eviction cadence, allocator behavior, and plugin dormancy tuned by hand. Regressions are caught only by guardrails and a manual pre-release performance run on bare-metal macOS/Windows.
- Files: `packages/desktop/AGENTS.md`, `packages/desktop/docs/memory-and-performance.md`, `packages/desktop/docs/releasing.md`
- Cause: rich native UI, embedded browser/Office sidecars, and many plugin VMs on a shared UI process; no automated tests or CI perf gates per workspace policy.
- Improvement path: preserve the perf breakdown harness and pre-release checks, and add lightweight automated smoke metrics for memory/frame time where policy allows.

## Fragile Areas

**Workspace and remote-machine execution:**
- Files: `packages/core/src/workspace.ts`, `packages/core/src/machine/driver.ts`, `packages/core/src/machine/mux.ts`, `packages/core/src/machine/link.ts`, `packages/core/src/session/execution/restart.ts`
- Why fragile: combines provisioning locks, idle deadlines/alarms, machine workers that can disconnect or restart, ambiguous command outcomes (`Unknown`, `ProcessLost`), protocol version refusals, flow-control credits, and crash-recovery claims. Remote spawn also rejects piped commands, shell option, stdin, and extra fds in places.
- Safe modification: preserve typed offline/lost errors and explicit retry boundaries, keep protocol caps/credits, and add concurrency/restart tests (`@anomaly/tear`) before changing lifecycle logic.
- Test coverage: core tests cover session execution/restart paths, but janitor/snapshot/wake races are unimplemented TODOs and the remote-machine feature remains flag-gated (`machines`).

**File edit/write tool chain:**
- Files: `packages/core/src/file-mutation.ts`, `packages/core/src/file-write.ts`, `packages/core/src/tool/plugin/edit.ts`, `packages/core/src/tool/plugin/write.ts`, `packages/core/src/tool/plugin/patch.ts`
- Why fragile: sequential writes can partially apply, no rollback/snapshot/undo, no LSP or watcher integration, and path approval spans workspace-local vs external absolute paths and Windows/machine case rules.
- Safe modification: keep per-target locking and permission assertions at the leaf, validate path resolution through `FileAccess`, and treat every mutation as observable only after success; do not add out-of-band writes that bypass `FileMutation`/`FileWrite`.
- Test coverage: tool and permission tests exist; multi-file failure and crash/retry behavior is untested by design.

**SQLite persistence and schema evolution:**
- Files: `packages/core/src/database/database.ts`, `packages/core/src/database/migration.ts`, `packages/core/src/database/drizzle/`, `packages/core/src/database/v1-migration.bun.ts`
- Why fragile: 80 migrations on a single SQLite file, legacy journal seeding, runtime-created search triggers/views, a maintained Drizzle fork, and an in-process lock map that cannot coordinate separate processes. Startup migrations run inside `Effect.orDie`, so lock/error conditions are fatal.
- Safe modification: keep schema changes additive where possible, use migration helper for search objects, test fresh bootstrap and upgrade paths, and avoid opening the same DB file from multiple processes.
- Test coverage: `packages/core/test/database-migration.test.ts`, `database-drizzle.test.ts`, `sqlite-workerd.test.ts`, and v1 migration tests exist; cross-process contention is not covered.

**Shell parsing and path permission policy:**
- Files: `packages/core/src/shell/scan.ts`, `packages/core/src/shell/parse.ts`, `packages/core/src/shell/permissions.ts`, `packages/core/src/permission/policy.ts`, `packages/core/src/file-access.ts`
- Why fragile: a 2,585-line hand-written parser handles Bash/Zsh/PowerShell syntax, and matching spans platform case sensitivity, Windows/machine/workspace prefixes, path aliases, and wildcard semantics. A subtle mismatch changes approval behavior.
- Safe modification: keep fail-closed behavior for opaque commands with deny rules, route all path checks through `FileAccess`, add corpus tests for every new syntax form, and never bypass `ShellPermissions.requests` in tools.
- Test coverage: `packages/core/test/shell-scan/` (bash/powershell safety, adversarial, closure, parity suites), `packages/core/test/shell-parse*.test.ts`, and `packages/core/test/permission.test.ts` cover parsing; new shell syntax still needs corpus updates whenever a shell grammar changes.

**Client data store event ordering and reconnect:**
- Files: `packages/client/src/solid/data.ts`, `packages/client/src/solid/`
- Why fragile: a 2,865-line store reconciles server events, local mutations, message file restoration, deleted-session tracking, and in-flight reads. Correctness depends on sequencing and a fixed 250ms handoff wait for long-lived `/shell` and `/command` POSTs.
- Safe modification: route mutations through the existing sequence chain, keep event replay/reconciliation idempotent, do not add more timing shims; the durable fix is server-side inbox admission for shell/command.
- Test coverage: `packages/client/test/solid-data.test.ts` is large, but timing races remain possible under slow attachment gates.

**Desktop native application stack:**
- Files: `packages/desktop/AGENTS.md`, `packages/desktop/ARCHITECTURE.md`, `packages/desktop/docs/memory-and-performance.md`, `packages/desktop/Cargo.toml`
- Why fragile: 3,047 Rust source files across 40 feature crates, 33 crates, and 7 apps; unsafe/FFI allowlists (platform, updater, browser/office engines), vendored Linux allocator, custom sidecar installers/signature trust, plugin VM dormancy, and explicit memory/size locks. Behavior is verified by building/running stories/fixtures and manual measurements, not automated tests.
- Safe modification: run `scripts/guardrails.sh`/`.ps1`, respect `size_of` locks and file-size caps, avoid allocator/TLS/trust-pin changes without measurements, and use `--fixture`/stories/live verification for behavior.
- Test coverage: none automated by explicit policy (`packages/desktop/AGENTS.md:22-27`); only static guardrails run on PRs.

**Process daemon lifecycle and Windows transport parity:**
- Files: `packages/process-daemon/README.md`, `packages/process-daemon/src/daemon.rs`, `packages/process-daemon/src/transport/windows.rs`, `packages/process-daemon/src/ownership.rs`
- Why fragile: a daemon has one owner connection, handoff is single-use and in-memory with no persistence, owner loss kills all terminals, Windows named pipes lack half-close and use polling, and the Windows Rust `TerminalClient`/interactive CLI are not ported.
- Safe modification: preserve protocol 9 framing, token/ACL checks, single-successor handoff semantics, and bounded reads; validate changes on both Unix and Windows CI (package has Miri + Windows CI jobs).
- Test coverage: dedicated Rust tests and Windows CI exist; abrupt-crash recovery and Windows interactive parity are not covered.

**Workerd runtime profile feature parity:**
- Files: `packages/server/src/workerd.ts:33-47`, `packages/server/src/workerd.ts:74-75`, `packages/server/src/workerd.ts:192-195`
- Why fragile: Durable Object mode intentionally stubs or disables watcher, PTY, fff, photon, blob storage, video generation, npm installs, stdio MCP, and bare-location filesystem/shell operations, and has smaller isolate/memory budgets.
- Safe modification: gate new core services behind capability checks or provide workerd implementations; keep unsupported paths failing with typed errors instead of falling through.
- Test coverage: `packages/core/test/sqlite-workerd.test.ts` and `packages/server/script/workerd-probe.ts` exist; parity gaps are documented rather than fully tested.

## Scaling Limits

**Single-process SQLite database ownership:**
- Current capacity: one SQLite file in WAL mode with `busy_timeout = 5000`, `cache_size = -64000`, `synchronous = NORMAL`, and a single in-process bootstrap lock per filename.
- Limit: a separate process opening the same file can contend past the 5s busy timeout; open/migration failures are fatal through `Layer.orDie`. Concurrent sessions share one SQLite writer.
- Scaling path: add a cross-process lock/retry around bootstrap/migrations, document one server per database file, or move durable state to a multi-writer server database for clustered deployments.

**Machine transport and shell output size caps:**
- Current capacity: buffered bulk reads cap at 64 MiB native and 16 MiB on workerd; mux control messages cap at 16 MiB with 256 concurrent channels; shell result capture caps at 64 MiB; Code Mode keeps up to 64 warm REPL sessions and 256 MiB of warm bytes.
- Limit: larger files/results must stream through bulk channels; workerd isolate memory is explicitly cited as a binding constraint (~128 MiB heap); excess warm REPLs evict idle state and require reload from SQLite.
- Scaling path: keep streaming paths for large payloads, expose limits in errors, and tune warm-REPL/memory budgets against measured workloads rather than raising static caps.

**Desktop memory and process footprint:**
- Current capacity: target `<= 200 MB` active OS private memory and `~100 MB` idle across platforms; bounded caches/eviction for media, markdown, review, office previews, and plugin VMs.
- Limit: large sessions, many tabs/servers, open browser/office panes, or heavy plugins push eviction/dormancy machinery and can exceed targets; regressions are only visible through manual memory breakdown checks.
- Scaling path: preserve byte ceilings and off-UI-thread eviction, add perf breakdown coverage for new caches, and keep heavy surfaces out of persistent chrome.

**Process daemon ownership model:**
- Current capacity: one live owner connection per daemon; one successor handoff ticket valid for 120s; unowned daemons stop at ownership deadline; no persisted ownership/handoff state.
- Limit: cannot share a daemon across clustered servers or survive owner death without prior handoff; a single failed handoff loses all child processes.
- Scaling path: persist/recover ownership or add a supervisor model designed for crash survival, with explicit fencing; current local-only model should not be assumed to scale horizontally.

**Many small services/packages increase coordination cost:**
- Current capacity: 41 `packages/*` directories, 7 `services/*` directories, plus `sdks/*`, Rust workspaces (`ai-rs`, `cli-rs`, `desktop`, `process-daemon`), and generated clients committed in multiple languages.
- Limit: each cross-cutting contract change must update TS core/server/schema/protocol/client, Rust API types and generated client, and possibly desktop/plugin contracts; CI covers affected packages selectively.
- Scaling path: keep generated contracts authoritative (`packages/client/script/generate.ts`, `check:drift`), batch cross-language changes, and avoid duplicating domain logic across TS/Rust beyond the documented parity layers.

## Dependencies at Risk

**Drizzle ORM/Kit pinned to release candidates and locally forked:**
- Risk: `drizzle-orm` and `drizzle-kit` are pinned to `1.0.0-rc.5-*` commits, while `packages/core/src/database/drizzle` is a source fork with unknown upstream provenance.
- Impact: upgrades can break query-builder typing/runtime behavior or force manual fork rebasing; security/bug fixes from upstream do not arrive automatically.
- Migration plan: pin a known upstream commit baseline for the fork, run `test/database-drizzle.test.ts` and migration tests on every bump, and upstream local fixes where feasible.

**Beta/dual TypeScript toolchain:**
- Risk: `typescript` resolves to `npm:@typescript/typescript6@6.0.2` and `@typescript/native` to `npm:typescript@7.1.0-beta`; local `bun check` and CI `typecheck:tsc` (official native compiler) can disagree, and `bun check` writes no declarations.
- Impact: typecheck results differ between local and CI; declaration-emit errors surface only in `tsc`; compiler behavior can change under beta releases.
- Migration plan: keep CI `typecheck:tsc` as source of truth, track the Bun issue noted in `AGENTS.md`, and move to stable compiler versions as they become available.

**Large set of patched third-party packages:**
- Risk: 14 `patchedDependencies` entries patch AI SDK packages, MCP client, Vite, Solid, Kobalte, npm/pacote, fff-bun, photon-node, and bun-pty (`patches/`). Patches carry maintenance cost and can mask upstream incompatibilities.
- Impact: dependency upgrades require patch rebases; security fixes may lag until patches are ported; patched behavior diverges from public packages.
- Migration plan: document each patch's reason and upstream issue/link, push fixes upstream, and include patch checks in dependency-update PRs.

**Vendored allocator and platform-gated native dependencies:**
- Risk: `packages/desktop/vendor/libmimalloc-sys` vendors 136 files of C allocator code with local Linux tuning; Rune, OpenTUI, CEF, and BetterOffice dependencies are git/rev/checksum pinned with guardrail-enforced revisions.
- Impact: allocator bugs affect desktop stability; native engine upgrades require coordinated revision/hash bumps across manifests and release pipelines.
- Migration plan: keep patch rationale and revision pins in guardrails, upstream allocator changes, and test builds on all supported OSes before bumping engine revisions.

**Exact runtime and native-pty pins:**
- Risk: package manager pins `bun@1.4.4`; `@lydell/node-pty` is `1.2.0-beta.12`; `@opencode/pty` is `0.6.1`; Effect packages are exact `4.1.0`. Native PTY and runtime pin mismatches can break terminals or service startup.
- Impact: installing/running with a different Bun/PTY binary may produce platform-specific failures.
- Migration plan: upgrade Bun and PTY packages together with TUI/CLI smoke tests (`service-smoke`, PTY/server tests) on Linux, macOS, and Windows.

## Missing Critical Features

**Sandboxed execution:**
- Problem: no OS/container sandbox; permissions only prompt the user and are not a security boundary (`SECURITY.md`).
- Blocks: safely running untrusted prompts/repositories or auto-approval modes without risking host compromise.

**File mutation safety stack:**
- Problem: no snapshots/undo, watcher/file-edit events, LSP diagnostics, multi-file transactions, or crash-recovery/idempotency for edits.
- Blocks: trustworthy undo, live UI/LSP updates, atomic multi-file refactors, and safe retry after crashes.

**Workspace lifecycle completion and session restore:**
- Problem: boot janitor/snapshot rotation/cold-wake re-pin are not implemented, and recorded sessions cannot be restored onto replacement synchronized workspaces (`session.ts:380`).
- Blocks: durable long-lived synchronized workspaces and safe recovery from workspace replacement.

**Graceful shutdown tracking for new PTY connect route:**
- Problem: TODO notes graceful-shutdown socket tracking is not integrated for `pty.connect` before clients migrate to it.
- Blocks: clean shutdown/restart behavior for WebSocket PTY clients on the new route.

**Remote machine worker feature parity:**
- Problem: machine driver explicitly rejects piped commands, stdin, shell option, extra file descriptors, and cwd-less spawns; worker updates may be unsupported by older workers.
- Blocks: matching local shell/tool behavior on paired machines.

**Workerd/Durable Object feature parity:**
- Problem: npm package installs, blob storage, video generation, stdio MCP, watcher, PTY, fff, and photon are unsupported or stubbed; bare locations have no execution plane; auth/image resizer are embedder-supplied.
- Blocks: full OpenCode feature set in Cloudflare/workerd deployments.

**Windows process-daemon interactive client parity:**
- Problem: Windows Rust `TerminalClient` and interactive CLI are not ported; Windows named pipes have no half-close.
- Blocks: complete Windows parity for daemon-driven interactive terminals.

## Test Coverage Gaps

**Desktop has no automated tests:**
- What's not tested: all desktop native/web UI behavior, lifecycle state machines, plugin host, browser/office sidecars, memory/performance invariants, and release packaging behavior beyond static guardrails.
- Files: `packages/desktop/AGENTS.md:22-27`, `.github/workflows/check-desktop.yml:43-44`, `packages/desktop/scripts/guardrails/`
- Risk: regressions in 3,047 Rust source files across 40 feature crates are caught only by static rules/manual fixture/story/live checks and manual pre-release performance runs.
- Priority: High

**cli-rs TypeScript parity suites are not wired into CI:**
- What's not tested in CI: `parity:cli`, `parity:pty`, `parity:sim`, `parity:acp`, and `parity:machines` scenarios; CI runs `cargo fmt`, clippy, `cargo test`, and `check:drift`, while tests needing an `opencode` binary or TS helpers skip unless run locally with `OPENCODE_RS_REQUIRE_TS=1`.
- Files: `.github/workflows/check-cli-rs.yml`, `packages/cli-rs/AGENTS.md:24-28`, `packages/cli-rs/docs/testing.md:10-18`, `packages/cli-rs/docs/testing.md:39-52`
- Risk: Rust client behavior can drift from the TypeScript reference client and pass CI; parity scenarios are only checked when a developer runs them locally.
- Priority: High

**Windows TS/unit coverage is deferred to dev pushes/nightly:**
- What's not tested on pull requests: Windows unit tests and compiled builds run only on `dev` pushes/nightly/manual runs, not PRs; the release gate skips Windows because Bun crashes in the file watcher on Windows runners in about one run in five. Multiple tests are also `skipIf(process.platform === "win32")`.
- Files: `.github/workflows/check-test.yml:52-54`, `packages/cli/test/service.test.ts:272-322`, `packages/tui/test/client-mcp.test.tsx:39-95`, `packages/tui/test/app-lifecycle.test.tsx:1503`, `packages/client/test/service.test.ts:233-460`
- Risk: Windows-specific regressions (paths, service lifecycle, terminals, file watcher) can merge on Linux-only PR checks and surface only after merge.
- Priority: High

**Core/server tests are opt-in by policy:**
- What's not tested: new durable-state, concurrency, and lifecycle behavior in `packages/core` and `packages/server`; repository guidance says permanent unit tests are opt-in and contributors should verify with throwaway scripts by default.
- Files: `AGENTS.md:201-202`, `packages/core/test/` (432 test files), `packages/server/test/` (75 test files)
- Risk: subtle concurrency, migration, and recovery regressions are not required to ship with regression tests, despite high-risk durable state.
- Priority: Medium

**Permanently skipped TUI footer tests:**
- What's not tested: command-panel frame recreation across Ctrl+P/Ctrl+C transitions and leader-variant binding dispatch when leader is registered.
- Files: `packages/tui/test/mini/footer.view.test.tsx:1659`, `packages/tui/test/mini/footer.view.test.tsx:1683`
- Risk: OpenTUI/Bun crash in the full `test/cli/run` directory leaves these flows unverified after any footer/command/keybind change.
- Priority: Medium

---

*Concerns audit: 2026-12-26*
