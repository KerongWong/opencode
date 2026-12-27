---
last_mapped_commit: c354bbb1ab761ae6ed44335fa3ae4ae626750388
last_mapped_at: 2026-12-26
---
<!-- refreshed: 2026-12-26 -->
# Architecture

**Analysis Date:** 2026-12-26

## System Overview

OpenCode is a Bun/TypeScript monorepo plus Rust workspaces that ships an AI coding agent as a CLI/TUI, a local HTTP server, an embeddable SDK, and a native desktop app (OpenCode Rune). The TypeScript runtime is built on Effect v4 (`effect` 4.1.0), Drizzle ORM over SQLite, and a schema-first HTTP API (`effect/http-api`). The Rust side provides the desktop app, a native CLI (`opencode-native`), a Rust AI SDK (`opencode-ai`), and a persistent PTY daemon.

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│                              Clients / Surfaces                              │
│  CLI (`packages/cli`)   TUI (`packages/tui`)   Desktop Rune (`packages/desktop`)│
│  SDK (`packages/sdk`)   VS Code (`sdks/vscode`)  Native CLI (`packages/cli-rs`)│
└───────────────┬──────────────────────────────┬───────────────────────────────┘
                │ HTTP/SSE (generated client)  │ embedded host / direct
                ▼                              ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                        Protocol + Client (`packages/protocol`, `client`)     │
│  HttpApi groups (`src/groups/*`) · OpenAPI · generated Effect/Promise clients │
└───────────────────────────────┬──────────────────────────────────────────────┘
                                │
                                ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                         Server (`packages/server`)                           │
│  routes.ts · handlers/* · middleware/* · EventFeed · ServerProcess · Workerd  │
│  LocationMiddleware / SessionLocationMiddleware / Authorization / CORS       │
└───────────────────────────────┬──────────────────────────────────────────────┘
                                │ Effect LayerNode graph
                                ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                          Core (`packages/core`)                              │
│  Global services: Bus · Database · Config · Project · Session · Plugin · Job  │
│  Location-scoped Instance graph (`instance.ts`): SessionRunner, Tool, MCP,   │
│  Permission, FileSystem, Shell, Pty, Provider/Model, CodeMode, Instructions  │
└───────────────┬──────────────────────────────┬───────────────────────────────┘
                │                              │
                ▼                              ▼
┌──────────────────────────────┐   ┌───────────────────────────────────────────┐
│ Schema (`packages/schema`)   │   │ Support packages                          │
│ Wire + storage contracts     │   │ `@opencode/ai` · `@opencode/codemode` ·   │
│ (browser-safe, no runtime)   │   │ `@opencode/plugin` · `@opencode/util` ·   │
└──────────────────────────────┘   │ `@opencode/simulation` · `@opencode/theme`│
                                   └───────────────────────────────────────────┘
                │
                ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│  Persistence: SQLite (Drizzle, `packages/core/src/database`) + event log      │
│  External: provider APIs via `@opencode/ai`, MCP servers, GitHub, VCS, etc.   │
└──────────────────────────────────────────────────────────────────────────────┘
```

## Component Responsibilities

| Component | Responsibility | File |
|-----------|----------------|------|
| Schema | Browser-safe wire/storage contracts, events, config, IDs, durable manifests | `packages/schema/src/index.ts` |
| Protocol | `HttpApi` group definitions, middleware placement, errors, OpenAPI generation | `packages/protocol/src/api.ts`, `packages/protocol/src/groups/` |
| Core | Domain services, Location-scoped instance graph, session execution, tools, plugins, MCP, persistence | `packages/core/src/instance.ts`, `packages/core/src/session/`, `packages/core/src/bus.ts` |
| Server | HTTP route assembly, handlers, auth/CORS/location middleware, SSE event feed, Node/workerd runtimes | `packages/server/src/routes.ts`, `packages/server/src/handlers.ts`, `packages/server/src/process.ts`, `packages/server/src/workerd.ts` |
| Client | Generated Effect/Promise/Solid clients and local service discovery | `packages/client/src/promise/index.ts`, `packages/client/src/effect/index.ts`, `packages/client/src/solid/index.ts` |
| SDK | Embedded host, programmatic `OpenCode.create`, plugin composition, workerd entry | `packages/sdk/src/opencode.ts`, `packages/sdk/src/internal/host.ts`, `packages/sdk/src/workerd.ts` |
| CLI | Command parsing, lazy handlers, server/service lifecycle, TUI launch, ACP, non-interactive run | `packages/cli/src/index.ts`, `packages/cli/src/commands/commands.ts`, `packages/cli/src/server-process.ts` |
| TUI | Solid/OpenTUI terminal UI, routes, contexts, plugin slots, feature plugins | `packages/tui/src/app.tsx`, `packages/tui/src/context/`, `packages/tui/src/plugin/` |
| Desktop (Rune) | Native desktop + wasm32 browser app, feature crates, Psychoscript plugins, shell kernel | `packages/desktop/apps/desktop/src/lib.rs`, `packages/desktop/apps/desktop/src/kernel.rs`, `packages/desktop/ARCHITECTURE.md` |
| AI | Multi-provider model SDK (Effect + Promise APIs), protocols, providers, media, tools | `packages/ai/src/index.ts`, `packages/ai/src/effect.ts`, `packages/ai/src/providers/`, `packages/ai/src/protocols/` |
| Codemode | Confined code execution over schema-described tools (Psychoscript) | `packages/codemode/src/codemode/` |
| Plugin | Server Effect/Promise plugin SDK and TUI plugin SDK | `packages/plugin/src/effect/`, `packages/plugin/src/promise/`, `packages/plugin/src/tui/` |
| Util | Shared Effect helpers (`LayerNode`, `AppNode`), FS, process, observability, npm, paths | `packages/util/src/effect/layer-node.ts`, `packages/util/src/effect/app-node.ts` |
| Simulation | Deterministic simulated backend/frontend for tests and demos | `packages/simulation/src/backend/`, `packages/simulation/src/frontend/` |
| Services | Independently deployed Cloudflare Workers (site, data, files, update, legacy) | `services/site/`, `services/data/`, `services/files/`, `services/update/`, `services/legacy/` |
| Native CLI (Rust) | `opencode-native` on OpenTUI with parity fixtures | `packages/cli-rs/crates/cli/src/main.rs` |
| AI Rust | `opencode-ai` crate mirroring `@opencode/ai` capabilities/cassettes | `packages/ai-rs/crates/opencode-ai/src/lib.rs` |
| PTY daemon | Persistent Rust PTY service (`opencode-pty`) | `packages/process-daemon/src/main.rs` |

## Pattern Overview

**Overall:** Effect-TS layered service architecture with a compile-time `LayerNode` dependency graph, Location-scoped instance graphs, and an event-sourced session core backed by SQLite.

**Key Characteristics:**
- Every domain is an Effect `Context.Service` with a `Layer` and a `LayerNode` declaration (`makeGlobalNode` or `makeLocationNode`).
- Global services are built once per server process; Location-scoped services are built per `Location.Ref` (directory + optional workspace) and cached in `LocationServiceMap`.
- Session state is event-sourced through `Bus`: durable events are appended per aggregate with sequence numbers and projected into SQLite tables inside the same transaction.
- HTTP is defined once in `@opencode/protocol` as `HttpApi` groups; `@opencode/server` supplies handlers and middleware; `@opencode/client` is generated from the assembled API.
- Plugins are Effect programs loaded asynchronously per Location; they mutate domain state through replayable `State` transforms and hooks.
- The same server graph runs on Bun/Node (`ServerProcess`), workerd Durable Objects (`ServerWorkerd`), and embedded hosts (`ServerFetch` / SDK).
- Rust desktop uses a separate progressive-disclosure architecture (plugins → features → crates → apps) with explicit state machines and a kernel scheduler.

## Layers

**Schema (`@opencode/schema`):**
- Purpose: Browser-safe wire and storage contracts shared by protocol, server, core, and generated SDKs.
- Location: `packages/schema/src/`
- Contains: Effect Schema structs, branded IDs, event definitions/manifests, config schemas, durable event manifest, V1 compatibility contracts under `src/v1/`.
- Depends on: `effect`, `@standard-schema/spec`.
- Used by: Protocol, Core, Client, Plugin, AI, Simulation, SDK.

**Protocol (`@opencode/protocol`):**
- Purpose: HTTP API contract and middleware placement.
- Location: `packages/protocol/src/`
- Contains: `api.ts` (`makeApi`, `makeDefaultApi`), `groups/*` endpoint groups, `middleware/authorization.ts`, `middleware/schema-error.ts`, `errors.ts`, `client.ts` (client-side middleware identities and endpoint metadata), `simulation/`.
- Depends on: Schema, Effect.
- Used by: Server (handlers), Client (generation), Plugin, SDK, Simulation.

**Core (`@opencode/core`):**
- Purpose: All runtime behavior, persistence, session execution, tools, plugins, MCP, providers/models, filesystem, shell, PTY, machines, workspaces.
- Location: `packages/core/src/`
- Contains:
  - Global nodes: `app.ts`, `bus.ts`, `database/database.ts`, `config.ts`, `flag.ts`, `project.ts`, `session.ts`, `plugin.ts`, `job.ts`, `kv.ts`, `blob-store.ts`, `credential.ts`, `integration.ts`, `identity.ts`, `machine/`, `workspace.ts`, `worktree.ts`, `automation.ts`, `push/`, `wellknown.ts`, `location-service-map.ts`, `location-services.ts`, `location-lifecycle.ts`, `instance/service.ts`.
  - Location-scoped graph: `instance.ts` (`nodes` list, `graph`, `layer`, `globals`).
  - Session domain: `session/` (events, inbox, doorbell, execution, runner, step, model-request, context, history, compaction, search, transfer, projector, store, sql).
  - Tools: `tool.ts`, `tool/plugin/*` built-ins, `tool/model-policy.ts`, `tool/runtime.ts`.
  - Plugins: `plugin.ts`, `plugin/service.ts`, `plugin/host.ts`, `plugin/hooks.ts`, `plugin/supervisor.ts`, `plugin/provider/*`, `plugin/command/`, `plugin/skill/`, `plugin/vcs/`, `plugin/websearch/`, `plugin/system-prompt/`.
  - Code Mode: `codemode/` (REPL, snapshots, jobs, agents, API, tool).
  - Environment abstraction: `environment/` (local, memory, workspace drivers, files, host).
- Depends on: Schema, AI, Codemode, Plugin, Plugin Browser, Util, Effect, Drizzle, SQLite, MCP SDK, node-pty, fff, Photon.
- Used by: Server, CLI, TUI, SDK, Simulation.

**Server (`@opencode/server`):**
- Purpose: HTTP serving and request handling.
- Location: `packages/server/src/`
- Contains: `api.ts` (assembled `Api` with concrete middleware keys), `routes.ts` (`createRoutes`, `createEmbeddedRoutes`, `makeRoutes`), `handlers.ts` + `handlers/*`, `middleware/*`, `event-feed.ts`, `location.ts`, `auth.ts`, `cors.ts`, `remote-access.ts`, `process.ts` (Node HTTP server), `fetch.ts` (web-standard fetch handler), `workerd.ts` (Durable Object profile), `workerd-machine-link.ts`, `options.ts`.
- Depends on: Core, Protocol, Schema, Simulation, Util, Effect.
- Used by: CLI (`server-process.ts`), SDK (`internal/host.ts`), Simulation, tests.

**Client (`@opencode/client`):**
- Purpose: Typed client for the HTTP API in Effect, Promise, and Solid flavors.
- Location: `packages/client/src/`
- Contains: `promise/` (`client.ts`, `api.ts`, `generated/`, `service.ts`, `media.ts`, `rpc.ts`), `effect/` (`client.ts`, `api.ts`, `generated/`, `service.ts`, `rpc.ts`), `solid/` (`data.ts`, `connection.ts`, `pty.ts`, `retention.ts`, `usage.ts`), `service.ts` (local service endpoint/discovery types), `contract.ts`, `mcp.ts`, `pty-handoff.ts`, `rpc-runtime.ts`.
- Depends on: Schema, Protocol; peer `effect`, `solid-js`.
- Used by: CLI, TUI, Plugin, SDK, Desktop (via HTTP), Simulation.

**SDK (`@opencode/sdk`):**
- Purpose: Programmatic embedded OpenCode host and client composition.
- Location: `packages/sdk/src/`
- Contains: `opencode.ts` (`OpenCode.create`), `internal/host.ts`, `internal/promise.ts`, `internal/effect.ts`, `internal/instances.ts`, `internal/workerd.ts`, `environment/`, `effect/`, `workerd.ts`, `tool.ts`, `contracts.ts`, `logging.ts`.
- Depends on: Client, Core, Plugin, Schema, Server, Util, Effect.
- Used by: External consumers, tests, services.

**CLI (`@opencode/cli`):**
- Purpose: `opencode` / `opencode2` binaries, command framework, server/service lifecycle, TUI launch, ACP, non-interactive run.
- Location: `packages/cli/src/`
- Contains: `index.ts` (entry), `commands/commands.ts` (Effect CLI specs), `commands/handlers/*` (lazy-loaded handlers), `framework/runtime.ts` (lazy handler wiring), `framework/spec.ts`, `framework/flag.ts`, `services/*` (server connection, service config/registration, updater, remote tunnel, web UI, plugin startup), `server-process.ts`, `acp/`, `run/`, `ui/`, `mini.ts`, `mini-host.ts`, `config/`, `node/`, `util/`.
- Depends on: Client, Server, TUI, Plugin, Schema, Util, Effect, OpenTUI, ACP SDK.
- Used by: End users, desktop service spawning, VS Code extension.

**TUI (`@opencode/tui`):**
- Purpose: Terminal UI built with SolidJS and OpenTUI.
- Location: `packages/tui/src/`
- Contains: `app.tsx` (root app/providers), `index.tsx` (exports `run`), `context/*` (client, data, event, route, theme, dialog, local, location, permission, session-tabs, storage, runtime, etc.), `routes/` (`home.tsx`, `session/`), `component/*` (dialogs, panels, timeline, prompt, media), `ui/*` (dialog primitives, layout, toast, animation), `plugin/*` (plugin host, slots, discovery, render), `feature-plugins/` (home, prompt, sidebar, system), `config/`, `prompt/`, `theme/`, `util/`, `mini/`, `simulation/`, `devtools/`.
- Depends on: Client, Core, Plugin, Schema, Theme, UI, Util, Simulation, OpenTUI, Solid.
- Used by: CLI default handler, `mini` command, tests.

**Desktop (`packages/desktop`, Rust/Rune):**
- Purpose: Native desktop app, wasm32 browser app, installer, sidecars, and embeddable Rune crates.
- Location: `packages/desktop/`
- Contains: `apps/desktop` (`opencode-desktop` lib + bin), `apps/web` (`opencode-web` wasm32), `apps/installer`, `apps/desktop-thin`, `apps/desktop-library`, `apps/browser-engine`, `apps/office-engine`; `features/*` (40 decoupled feature crates); `crates/*` (33 crates: kernel, UI, runtime, storage, servers, kit, search, plugin spec/runtime, session-view, code-view, pickers, terminal, browser-pane, office-preview, etc.); `plugins/*` (Psychoscript JS plugins with `plugin.toml`).
- Depends on: `anomalyco/rune` (git rev pinned), Rust crates, OpenCode HTTP API via `opencode-kit`.
- Used by: Desktop users, browser build, installer.

**AI (`@opencode/ai`):**
- Purpose: Schema-first multi-provider AI SDK with Effect and Promise surfaces.
- Location: `packages/ai/src/`
- Contains: `index.ts` (Promise client), `effect.ts` (Effect API), `ai.ts`, `ai-service.ts`, `providers/` (provider modules + generated catalog), `protocols/` (wire protocols), `route/` (RequestExecutor, transport, auth, framing), `schema/`, `media*`, `tool*`, `loop.ts`, `websocket.ts`, `testing.ts`.
- Depends on: Schema, Effect, AWS SDK credential providers, google-auth-library, aws4fetch.
- Used by: Core, Plugin, Simulation, SDK.

**Codemode (`@opencode/codemode`):**
- Purpose: Confined code execution over schema-described tools using `psychoscript`.
- Location: `packages/codemode/src/codemode/`
- Contains: `codemode.ts`, `tool.ts`, `tools.ts`, `tool-runtime.ts`, `tool-schema.ts`, `namespace.ts`, `scan.ts`, `openapi/`, `diagnostic.ts`, `extension.ts`, `tool-error.ts`.
- Depends on: `effect`, `psychoscript`, `acorn`.
- Used by: Core (`tool.ts`, `codemode/`), Plugin.

**Plugin (`@opencode/plugin`):**
- Purpose: Plugin authoring SDK for server (Effect and Promise) and TUI.
- Location: `packages/plugin/src/`
- Contains: `effect/` (domain APIs: agent, command, event, mcp, model, permission, provider, session, shell, skill, storage, tool, vcs, websearch, worktree, etc.), `promise/` (Promise adapter), `tui/` (TUI plugin context/solid), `host.ts` (entrypoint resolution), `runtime.ts` (Bun module loader), `runtime-modules.ts`, `source*.ts`, `options.ts`, `storage.ts`, `rpc.ts`, `message.ts`, `permission.ts`, `worktree.ts`, `app.ts`.
- Depends on: AI, Client, Protocol, Schema, Util, Effect; optional Theme/OpenTUI/Solid.
- Used by: Core plugin host, TUI plugin host, external plugins.

**Util (`@opencode/util`):**
- Purpose: Shared low-level utilities and Effect graph primitives.
- Location: `packages/util/src/`
- Contains: `effect/layer-node.ts` (LayerNode graph compiler), `effect/app-node.ts` (global/location tags), `effect/app-node-platform.ts`, `observability/` (logging, tracing, OTLP), `runtime/` (import per runtime), `fs-util.ts`, `global.ts`, `process.ts`, `npm.ts`, `path.ts`, `retry.ts`, `flock.ts`, `effect-flock.ts`, `teardown.ts`, `hash.ts`, `media.ts`, `qr.ts`, `open.ts`, `session-*.ts`, etc.
- Depends on: Effect, platform-node, npm tooling, cross-spawn, glob, mime-types, minimatch, open, pacote.
- Used by: All TypeScript packages.

**Simulation (`@opencode/simulation`):**
- Purpose: Deterministic simulated backend/frontend for tests and demos.
- Location: `packages/simulation/src/`
- Contains: `backend/` (`index.ts`, `network.ts`, `openai.ts`, `simulated-provider.ts`), `frontend/`, `protocol/`, `control-server.ts`, `manifest.ts`, `recording.ts`.
- Depends on: Core, AI, Plugin, Protocol, Util, OpenTUI, ws, Effect.
- Used by: Server (`options.simulation`), TUI, tests.

**Services (`services/*`):**
- Purpose: Independently deployed Cloudflare Workers.
- Location: `services/site`, `services/data`, `services/files`, `services/update`, `services/legacy`.
- Contains: SolidStart/Vite site + docs, data site/OG/sync, file distribution, update metadata, legacy redirects.
- Depends on: `@opencode/ui`, `@opencode/nav-menus`, `@opencode/locale`, `@opencode/data-*`, Cloudflare tooling.
- Used by: Public web, docs, release pipeline.

**Rust workspaces:**
- `packages/desktop` — Rune desktop/browser app (see `packages/desktop/ARCHITECTURE.md`).
- `packages/cli-rs` — native CLI (`opencode-native`) with crates `cli`, `tui`, `ui`, `api`, `api-types`, `acp`, `drive`, `latex`, `local`, `mermaid`, `mini`, `parity`, `plugin`, `plugin-abi`, `service`, `store`, `util`.
- `packages/ai-rs` — `opencode-ai` crate + `opencode-ai-bench` + `opencode-ai-replay`.
- `packages/process-daemon` — `opencode-pty` persistent PTY daemon.

## Data Flow

### Primary HTTP Request Path

1. Client sends request to `/api/...` (generated client in `packages/client/src/promise/generated/` or `effect/generated/`).
2. `ServerProcess.start` (`packages/server/src/process.ts`) or `ServerFetch.make` (`packages/server/src/fetch.ts`) dispatches to the `HttpRouter` built by `createRoutes` (`packages/server/src/routes.ts`).
3. Request middleware runs: `RequestSite.middleware` (cross-site 403), `etagMiddleware`, CORS (`ServerFetch.middleware`), then `HttpApiBuilder.layer(Api, ...)` middleware chain: `authorizationLayer` (`packages/server/src/middleware/authorization.ts`), `schemaErrorLayer`, `defectResponseLayer`, `formLocationLayer`, `sessionLocationLayer`, and `LocationMiddleware` (`packages/server/src/location.ts`).
4. `LocationMiddleware` resolves `Location.Ref` from `location[directory]` query or `x-opencode-directory` header (`requestRef`), then provides `LocationServiceMap.get(ref)` — booting or reusing the Location's `Instance` graph (`packages/core/src/instance.ts`).
5. Group handler in `packages/server/src/handlers/*` (e.g. `session.ts`) calls Core services (`Session.Service`, `SessionStore`, `SessionTransfer`, etc.) and maps domain errors to protocol errors (`packages/protocol/src/errors.ts`).
6. Core services read/write SQLite via `Database.Service` (`packages/core/src/database/database.ts`) and publish durable/ephemeral events through `Bus.Service` (`packages/core/src/bus.ts`).
7. Response is encoded by `HttpApi` schema and returned; errors are mapped by `schemaErrorLayer` / `defectResponseLayer`.

### Session Execution Flow

1. `Session.prompt` (`packages/core/src/session/session.ts`) prepares input via `SessionPrompt.prepare` (`packages/core/src/session/prompt.ts`), triggers `session.prompt` plugin hooks, and admits a durable inbox item through `SessionInbox.admit` (`packages/core/src/session/inbox.ts`), which publishes `SessionEvent.InboxEnqueued` and rings the durable doorbell (`packages/core/src/session/doorbell.ts`).
2. `SessionExecution.wake` (`packages/core/src/session/execution.ts`) pokes `SessionRunCoordinator` (`packages/core/src/session/run-coordinator.ts`), which starts one drain fiber per Session.
3. `SessionRunner.drain` (`packages/core/src/session/runner/llm.ts`) loops over boundaries: promotes inbox items, resolves context (`SessionContext.select`/`load` in `packages/core/src/session/context.ts`), builds the model request (`SessionModelRequest` in `packages/core/src/session/model-request.ts`), and runs `SessionStep.attempt` (`packages/core/src/session/runner/step.ts`).
4. `SessionStep` calls `AI.Service.stream` (`@opencode/ai/effect`) through `SessionRunnerLLM`; provider stream events are published as durable/ephemeral `SessionEvent`s by `createStreamEventPublisher` (`packages/core/src/session/runner/publish-stream-event.ts`), while tool calls execute via `Tool.Snapshot.execute` (`packages/core/src/tool.ts`) in scoped fibers.
5. `Bus.publish` (`packages/core/src/bus.ts`) appends durable events to `event`/`event_sequence` tables and runs registered projectors (`SessionProjector` in `packages/core/src/session/projector.ts`) inside the same SQLite transaction, updating `session_v2`, `session_message`, `session_part`, `session_inbox`, etc.
6. `SessionExecution` writes a durable execution claim (`time_suspended`) at start; terminal events release it. `SessionRestart.resumeSuspendedSessions` (`packages/core/src/session/execution/restart.ts`) resumes orphaned claims on server boot.
7. Live text/tool progress is overlaid from in-memory `LiveText` / `LiveToolMetadata` (`packages/core/src/session/runner/live-text.ts`, `live-tool-metadata.ts`) onto message reads.

### Event Stream Flow

1. `Bus` publishes events to `EventFeed` (`packages/server/src/event-feed.ts`) via `bus.listen`.
2. `EventFeed` filters to public events (`isOpenCodeEvent`), encodes SSE frames (`data: ...\n\n`), and fans out to per-subscriber bounded queues (`SubscriberCapacity = 4096`).
3. `EventHandler` (`packages/server/src/handlers/event.ts`) serves `GET /api/event` as `text/event-stream`, prepending `server.connected` and merging a 15s heartbeat.
4. `ServerProcess` optionally gzips `/api/event` with `Z_SYNC_FLUSH` (`compressEventStream` in `packages/server/src/process.ts`).
5. Clients consume the stream via `@opencode/client` (`createClientConnection` in `packages/client/src/solid/connection.ts`), and TUI contexts (`packages/tui/src/context/client.tsx`, `event.ts`) dispatch typed events to UI stores.

### TUI Flow

1. CLI default handler (`packages/cli/src/commands/handlers/default.ts`) resolves the server via `ServerConnection.resolve`, then dynamically imports `@opencode/tui` and calls `run({ app, server, args, config, updater, packages, environment, log })`.
2. `packages/tui/src/app.tsx` mounts providers: `ClientProvider` (client + SSE connection), `DataProvider` (`createData` from `@opencode/client/solid`), `LocationProvider`, `RouteProvider`, `ThemeProvider`, `DialogProvider`, `PluginProvider`, etc.
3. Routes (`packages/tui/src/routes/home.tsx`, `routes/session/index.tsx`) render components; session data comes from `useData()` (location-scoped stores synced from API + events).
4. Plugins are discovered from config/local/package sources (`packages/tui/src/plugin/discovery.ts`), loaded through `PluginProvider` (`plugin/context.tsx`), and rendered into host slots via `<Slot>` / `<PluginRoute>` (`plugin/render.tsx`).

### Desktop Flow (Rust/Rune)

1. `apps/desktop/src/main.rs` calls `opencode_desktop::run_native()`; `apps/web` compiles the same library for `wasm32` (`apps/web/src/lib.rs`).
2. `App` (`apps/desktop/src/app.rs`) holds `opencode_kernel::Kernel<App>` and tracked state; `kernel.rs::build()` registers features, slots, overlays, commands, and scheduler systems.
3. `tick.rs::poll` runs four phases (`Ingest` → `Derive` → `React` → `Persist`) through `LifecycleScheduler` stages (`tick.rs::stage`).
4. `opencode-kit` (`crates/opencode-kit`) talks to the OpenCode HTTP/SSE/WS server; `opencode-storage` persists local state; `opencode-plugin-runtime` runs Psychoscript JS plugins from `plugins/*`.
5. Feature crates (`features/*`) implement domain state machines and views, wired through thin host adapters in `apps/desktop/src/{shell,session,workspace,surfaces,dialogs,plugin_host}/`.

### CLI Flow

1. `packages/cli/src/index.ts` installs runtime hooks (`ensurePluginRuntime`, heap/CPU profiling, shutdown deadline), builds lazy `Handlers` map (`Runtime.handlers(Commands, ...)`), and runs `Runtime.run(Commands, Handlers, ...)` (`packages/cli/src/framework/runtime.ts`).
2. `Commands` (`packages/cli/src/commands/commands.ts`) defines the Effect CLI tree; each handler is dynamically imported on demand.
3. Default command resolves/start the background service (`ServerConnection.resolve` in `packages/cli/src/services/server-connection.ts`), optionally starts a standalone server (`ServerProcess.run` in `packages/cli/src/server-process.ts`), and launches TUI.
4. `serve` runs `ServerProcess.run` (`packages/cli/src/commands/handlers/serve.ts`); `run` runs non-interactive execution (`packages/cli/src/run/run.ts`); `acp` starts the Agent Client Protocol server (`packages/cli/src/acp/`); `mini` runs the compact TUI (`packages/cli/src/mini.ts`).

**State Management:**
- Server state: SQLite via Drizzle (`packages/core/src/database/`), event log (`event`, `event_sequence`), projections (`session_v2`, `session_message`, `session_part`, `session_inbox`, etc.).
- Location instances: cached in `LocationServiceMap` (`packages/core/src/location-services.ts`) keyed by canonical `Location.Ref`; idle eviction via `LocationLifecycle` (`packages/core/src/location-lifecycle.ts`).
- Client/TUI state: Solid stores created by `@opencode/client/solid` (`createData`, `createClientConnection`) and TUI contexts (`packages/tui/src/context/`).
- Desktop state: `rune::Tracked` fields in `App` + `opencode_kernel::StateSlots` + feature state machines.
- Plugin state: replayable `State` transforms (`packages/core/src/state.ts`) scoped to plugin activation.

## Key Abstractions

**Location (`Location.Ref` / `Location.Service`):**
- Purpose: Identifies a working directory (plus optional workspace ID) and owns its project/VCS resolution.
- Examples: `packages/core/src/location.ts`, `packages/schema/src/location.ts`.
- Pattern: `makeLocationNode` binds a `Location.Ref` into a per-Location `Instance` graph; `LocationServiceMap` caches built instances.

**Instance (`Instance.Service` / `Instance.layer`):**
- Purpose: One compiled, fresh copy of the Location-scoped service graph standing on a directory.
- Examples: `packages/core/src/instance.ts`, `packages/core/src/instance/service.ts`, `packages/core/src/location-services.ts`.
- Pattern: `LayerNode.compile(graph, { replacements, shared: global })`; `Instance.node.replace(...)` allows per-instance overrides (e.g. SDK `instances` option).

**LayerNode / AppNode (`@opencode/util/effect/layer-node`):**
- Purpose: Typed dependency graph over Effect `Layer`s with tags (`global`, `location`), replacements, mocks, and compile-time validation.
- Examples: `packages/util/src/effect/layer-node.ts`, `packages/util/src/effect/app-node.ts`, `packages/core/src/effect/app-node-builder.ts`.
- Pattern: `makeGlobalNode({ service, layer, deps })`, `makeLocationNode(...)`, `LayerNode.group([...])`, `node.replace(...)`, `LayerNode.compile(...)`.

**Bus (`Bus.Service`):**
- Purpose: Durable, ordered per-aggregate event log plus volatile live PubSub and projectors.
- Examples: `packages/core/src/bus.ts`, `packages/core/src/event/sql.ts`, `packages/schema/src/durable-event-manifest.ts`.
- Pattern: `bus.publish(Definition, data, { commit })`, `bus.publishAll([...])`, `bus.subscribe(...)`, `bus.log({ aggregateID, follow })`, `bus.project(Definition, projector)`.

**Session Inbox / Doorbell / RunCoordinator:**
- Purpose: Durable prompt admission, wake coalescing, and per-Session serialized execution.
- Examples: `packages/core/src/session/inbox.ts`, `packages/core/src/session/doorbell.ts`, `packages/core/src/session/run-coordinator.ts`, `packages/core/src/session/execution.ts`.
- Pattern: `SessionInbox.admit` publishes `InboxEnqueued`; `SessionDoorbell` stores `doorbell`/`time_suspended` columns; `SessionRunCoordinator` runs one drain fiber per Session; `SessionExecution` routes Session IDs to the selected instance's runner.

**SessionRunner / SessionStep / SessionModelRequest:**
- Purpose: One drain = one turn; one step = one `llm.stream` call; request preparation is separate from selection.
- Examples: `packages/core/src/session/runner/index.ts`, `runner/llm.ts`, `runner/step.ts`, `session/model-request.ts`, `session/context.ts`.
- Pattern: `SessionContext.select` → `load` → `SessionModelRequest.prepare` → `SessionStep.attempt` → `AI.Service.stream` → tool fibers → durable events.

**Tool Registry (`Tool.Service`):**
- Purpose: Location-scoped tool registration, effective lookup, execution, and Code Mode snapshotting.
- Examples: `packages/core/src/tool.ts`, `packages/core/src/tool/plugin/*`, `packages/core/src/tool/runtime.ts`, `packages/core/src/tool/model-policy.ts`.
- Pattern: `Tool.Service.transform(editor => ...)` with `add`/`update`/`remove`/`namespace`; latest valid registration wins; `Tool.snapshot(policy, options)` captures definitions/executors per model request.

**Plugin Host (`Plugin.Service`, `PluginHooks`, `PluginSupervisor`):**
- Purpose: Asynchronous plugin activation per Location, hook dispatch, and state transforms.
- Examples: `packages/core/src/plugin.ts`, `plugin/service.ts`, `plugin/host.ts`, `plugin/hooks.ts`, `plugin/supervisor.ts`, `packages/plugin/src/effect/`.
- Pattern: `Plugin.activate(generations)`; plugins receive a host (`PluginHost.makeFactory`) with domain APIs; `PluginHooks.register/trigger`; `State.transform` replayable edits; `Plugin.awaitActivation` gates Session entry points.

**Environment (`Environment.Service`):**
- Purpose: Abstracts local, memory, and workspace/remote filesystem + process execution.
- Examples: `packages/core/src/environment/index.ts`, `environment/local.ts`, `environment/memory.ts`, `environment/workspace-connector.ts`, `environment/host.ts`.
- Pattern: `Environment.make(id, driver, options)`; `local`, `workspace`, `bare`, `unavailable`; `files`, `spawner`, `spawnToFile`, `path` rules.

**HttpApi (`@opencode/protocol`):**
- Purpose: Single source of truth for HTTP routes, schemas, errors, and middleware placement.
- Examples: `packages/protocol/src/api.ts`, `groups/*.ts`, `middleware/*.ts`, `packages/server/src/api.ts`.
- Pattern: `makeDefaultApi({ locationMiddleware, formLocationMiddleware, sessionLocationMiddleware })`; `HttpApiBuilder.group(Api, "server.session", ...)` in handlers; generated clients from OpenAPI (`packages/client/script/generate.ts`).

**Generated Client (`@opencode/client`):**
- Purpose: Typed Effect/Promise/Solid clients generated from the assembled `HttpApi`.
- Examples: `packages/client/src/promise/generated/`, `packages/client/src/effect/generated/`, `packages/client/src/solid/data.ts`.
- Pattern: `OpenCode.make({ baseUrl, headers })`; `client.api.<group>.<method>(...)`; `createData({ api, event, connection, directory })`.

**Code Mode (`@opencode/codemode` + `packages/core/src/codemode`):**
- Purpose: Confined JS/Psychoscript execution over schema-described tools with durable snapshots.
- Examples: `packages/codemode/src/codemode/`, `packages/core/src/codemode/tool.ts`, `repl.ts`, `snapshots.ts`, `job.ts`, `agents.ts`.
- Pattern: `CodeMode` host + `Runtime.make`; durable calls use JSON cursors/handle IDs; `RUN_STATE_FORMAT` versioning in `packages/core/src/codemode/tool.ts`.

**Simulation (`@opencode/simulation`):**
- Purpose: Deterministic backend/frontend simulation for tests and demos.
- Examples: `packages/simulation/src/backend/index.ts`, `simulated-provider.ts`, `frontend/simulation.ts`.
- Pattern: `ServerOptions.simulation` swaps backend replacements (`simulationReplacements`); frontend drives TUI/desktop.

## Entry Points

**CLI binary (`opencode` / `opencode2`):**
- Location: `packages/cli/bin/opencode.cjs`, `packages/cli/bin/opencode2.cjs`, `packages/cli/src/index.ts`
- Triggers: User shell invocation, desktop service spawn, VS Code extension.
- Responsibilities: Parse commands, lazy-load handlers, manage background service, launch TUI/ACP/run/mini.

**Server process (`opencode serve`):**
- Location: `packages/cli/src/commands/handlers/serve.ts`, `packages/cli/src/server-process.ts`, `packages/server/src/process.ts`
- Triggers: `opencode serve`, background service (`opencode serve --service`), standalone mode.
- Responsibilities: Bind HTTP listener, build route layer, register service file, handle PTY handoff, serve web UI transform.

**Web-standard fetch handler:**
- Location: `packages/server/src/fetch.ts` (`ServerFetch.make`, `makeWithContext`)
- Triggers: workerd Durable Objects, Deno/Bun.serve, tests, embedders.
- Responsibilities: Build route layer eagerly, resume suspended Sessions, return `(Request) => Promise<Response>`.

**Workerd profile:**
- Location: `packages/server/src/workerd.ts` (`ServerWorkerd.create`, `routes`, `serve`)
- Triggers: Cloudflare Durable Object (`@opencode/sdk/workerd`).
- Responsibilities: Replace local services (SQLite via Durable Object storage, no watcher/PTY/fff/photon, bare environment), machine link hibernation, `alarm()` workspace suspension.

**Embedded SDK host:**
- Location: `packages/sdk/src/opencode.ts`, `packages/sdk/src/internal/host.ts`, `packages/sdk/src/internal/promise.ts`
- Triggers: `OpenCode.create(options)`.
- Responsibilities: Build server routes in-process, register plugins, expose client API + `close()`/`Symbol.asyncDispose`.

**TUI:**
- Location: `packages/tui/src/index.tsx` → `packages/tui/src/app.tsx` (`run`)
- Triggers: CLI default handler, `mini` command, tests/stories.
- Responsibilities: Render Solid/OpenTUI app, connect client/SSE, load plugins, manage routes/dialogs.

**Desktop app:**
- Location: `packages/desktop/apps/desktop/src/main.rs` → `lib.rs::run_native`; `packages/desktop/apps/web/src/lib.rs` for wasm32.
- Triggers: User launch, `bun run dev:desktop`, browser build.
- Responsibilities: Rune window/app, kernel scheduler, HTTP/SSE/WS to server, Psychoscript plugins, storage.

**Native CLI (Rust):**
- Location: `packages/cli-rs/crates/cli/src/main.rs`
- Triggers: `opencode-native` binary.
- Responsibilities: Parse args, run commands, TUI on OpenTUI, ACP, service management, parity with TS CLI.

**Rust AI SDK:**
- Location: `packages/ai-rs/crates/opencode-ai/src/lib.rs`
- Triggers: Rust consumers, examples, tests.
- Responsibilities: Mirror `@opencode/ai` capabilities/wire behavior/cassettes.

**PTY daemon:**
- Location: `packages/process-daemon/src/main.rs`
- Triggers: Persistent PTY service (`opencode-pty`).
- Responsibilities: Own terminal children, libghostty-vt parsing, bounded replay tail, thread-safe operations.

**Services:**
- Location: `services/site/src/entry-server.tsx`, `services/site/src/entry-client.tsx`, `services/data/`, `services/files/src/`, `services/update/src/`, `services/legacy/src/`.
- Triggers: Cloudflare Workers deployments (`deploy-site.yml`, `deploy.yml`, `deploy-files.yml`, `release.yml`).
- Responsibilities: Website/docs, data site, file distribution, update metadata, legacy redirects.

## Architectural Constraints

- **Dependency direction:** `@opencode/schema` → `@opencode/protocol` → `@opencode/server`; Core and Protocol depend on Schema; Client runtime may depend on Schema and Protocol but never Core or Server; `sdk` composes Client, Core, and Server (`AGENTS.md`, `packages/schema/AGENTS.md`).
- **Effect generators:** Bind services to named variables before calling methods; do not use nested service yields (`AGENTS.md`).
- **Location scoping:** `Tool.Service`, `SessionRunner`, model resolution, permissions, and filesystem are Location-scoped; do not make the tool registry process-global (`packages/core/src/tool/AGENTS.md`).
- **Process-global execution:** `SessionExecution` is process-global and Session-ID based; local drains are process-local until clustering is implemented (`AGENTS.md`).
- **Durable events:** Keep durable events minimal; record irreducible new facts; enrich projections/read models instead of repeating derivable state (`AGENTS.md`).
- **Prompt admission vs execution:** `Session.prompt` publishes `session.inbox.enqueued` before scheduling `SessionExecution.wake`; delivery publishes `session.inbox.delivered`; `session_inbox` stores only unconsumed work (`AGENTS.md`).
- **One step = one `llm.stream` call:** Do not add an in-memory tool loop; each step continues from reloaded history (`AGENTS.md`).
- **SQLite compatibility:** Migrations are additive-only; never use SQL newer than SQLite 3.39.4; `SessionSearchIndex` runtime triggers/views must be dropped before table rebuilds (`packages/core/AGENTS.md`).
- **Plugin loading:** Plugins load asynchronously; server handlers never wait for plugins (`Plugin.awaitActivation`), never retry until something appears, and never turn slow plugins into timeouts/503 (`AGENTS.md`).
- **Experimental API:** Experimental endpoints live at `/api/experimental/<group>/...`, OpenAPI id `experimental.<group>.<method>`, SDK `client.experimental.<group>.<method>`; new endpoints/behaviors start experimental (`AGENTS.md`).
- **Feature flags:** Risky/new user-visible behavior is gated by a key in `packages/schema/src/config/flag.ts`, read via `Flag.enabled("<key>")`; flags default on in local/dev and off in releases except `optInOnly` (`AGENTS.md`).
- **AI package:** `@opencode/ai` and `packages/ai-rs` stay in sync; all HTTP goes through `RequestExecutor`; no `fetch`/`HttpClient` outside `route/executor.ts` (`packages/ai/AGENTS.md`, `.oxlintrc.json`).
- **Desktop Rust:** Strict downward crate layers, zero cross-feature deps, `#![forbid(unsafe_code)]` in core/feature crates, `struct App <= 94` fields, `<= 800`-line file cap, no automated tests in `packages/desktop` (`packages/desktop/AGENTS.md`, `packages/desktop/ARCHITECTURE.md`).
- **Desktop explicit state machines:** No implicit state machines; one `enum State`, one `step(&mut State, Event) -> Effects` transition function (`packages/desktop/AGENTS.md`).
- **TUI theme tokens:** Choose theme tokens by semantic role; extend theme schema rather than borrowing unrelated tokens (`AGENTS.md`).
- **No `else` statements, prefer early returns; avoid `try`/`catch`, `any`, star imports, import aliases** (`AGENTS.md`).
- **Tests:** Root `bun test` is blocked (`bunfig.toml` `root = "./do-not-run-tests-from-root"`); run from package directories. `packages/core` and `packages/server` unit tests are opt-in (`AGENTS.md`).

## Anti-Patterns

### Adding an in-memory tool loop in the Session runner

**What happens:** A step tries to execute tools and immediately continue the model call in the same in-memory loop.
**Why it's wrong:** Breaks durable step boundaries, restart recovery, and event-sourced replay; each step must be one explicit `llm.stream` call continuing from reloaded history.
**Do this instead:** Publish durable tool events and let `SessionRunner.drain` advance to the next step from reloaded history (`packages/core/src/session/runner/llm.ts`, `step.ts`).

### Making a Location-scoped service process-global

**What happens:** A service such as `Tool.Service` or `SessionRunner` is declared with `makeGlobalNode` or stored in module-level state.
**Why it's wrong:** Different Locations (directories/workspaces) must have isolated tools, permissions, filesystem, and model catalogs; process-global state leaks across projects and breaks multi-Location serving.
**Do this instead:** Declare it with `makeLocationNode` and add it to the `nodes` list in `packages/core/src/instance.ts`; use `LocationServiceMap.get(ref)` to access it.

### Waiting for plugins in server handlers

**What happens:** A handler calls `Plugin.awaitActivation` or polls `plugin.list` until a plugin appears.
**Why it's wrong:** Plugins load asynchronously; blocking handlers turns slow plugin loads into timeouts/503s and violates the plugin loading contract.
**Do this instead:** Serve what is loaded now; clients wait on their side or refresh on `*.updated` events (`AGENTS.md` "Plugin Loading", `packages/cli/src/services/plugin-startup.ts`).

### Re-validating already-typed values

**What happens:** Code repeats `typeof value === "object"` or property-existence checks after a Schema decode/constructor.
**Why it's wrong:** Duplicates validation, obscures the owning boundary, and encourages `any`/casts.
**Do this instead:** Validate unknown values once at the boundary that owns them and pass typed values inward (`AGENTS.md` "General Principles").

### Adding fields to desktop `struct App` or editing central dispatch chains

**What happens:** A new Rust feature adds fields to `App` or edits `lib.rs`, `tick.rs`, `shell/input/keys.rs`, or `shell/view/mod.rs`.
**Why it's wrong:** Violates the `struct App <= 94` ratchet and the three-lane feature rule; makes features coupled and compile-heavy.
**Do this instead:** Use Lane A (`plugins/<id>/` Psychoscript), Lane B (`features/<id>/` + host adapter registered in `kernel.rs::build()`), or Lane C (`crates/<id>/`) (`packages/desktop/ARCHITECTURE.md`).

### Sending HTTP outside `RequestExecutor` in `@opencode/ai`

**What happens:** A provider or helper calls `fetch` or imports `HttpClient` directly.
**Why it's wrong:** Skips executor-wide and scoped middleware (HTTP hooks), breaking recording, auth, and retry behavior.
**Do this instead:** Route all requests through `RequestExecutor` (`packages/ai/src/route/executor.ts`); lint rules in `.oxlintrc.json` enforce this.

## Error Handling

**Strategy:** Typed Effect errors (`Schema.TaggedError`) at domain boundaries; defects for invariant violations; protocol error mapping at the HTTP boundary.

**Patterns:**
- Domain services define tagged errors (e.g. `Session.NotFoundError`, `Session.BusyError`, `Mcp.ToolCallError`, `SessionInbox.LifecycleConflict`) and return them through the Effect error channel.
- `Bus` treats projector failures as defects (`Effect.die`) to roll back the SQLite transaction; `InvalidDurableEventError` is a tagged defect.
- Server handlers map domain errors to protocol errors (`packages/protocol/src/errors.ts`) via `Effect.catchTag` / `Effect.mapError` (e.g. `packages/server/src/handlers/session.ts`).
- `schemaErrorLayer` and `defectResponseLayer` (`packages/server/src/middleware/`) convert schema/defect failures into HTTP responses.
- `ServerProcess` logs error responses via `errorResponseLogger` (`packages/server/src/process.ts`).
- CLI catches causes at the top level and writes pretty causes to stderr (`packages/cli/src/index.ts`).
- Desktop Rust uses `Result`/typed errors and explicit state machines; no `unwrap`/`expect` outside tests in `ai-rs` (`packages/ai-rs/AGENTS.md`).

## Cross-Cutting Concerns

**Logging:** Effect `Logger`/`Effect.log*` with `Observability.layer` (`packages/util/src/observability/`) and OTLP export; `EventLogger` logs selected events (`packages/core/src/event-logger.ts`); CLI `--print-logs` sets `OPENCODE_PRINT_LOGS`; server request tracing in `packages/server/src/request-tracing.ts`.

**Validation:** Effect Schema at all boundaries (`@opencode/schema`), `Schema.decodeUnknown*` for untrusted input, `Schema.TaggedError` for typed failures, `schemaErrorLayer` for HTTP validation errors.

**Authentication:** HTTP Basic auth via `ServerAuth` (`packages/server/src/auth.ts`) and `authorizationLayer` (`packages/server/src/middleware/authorization.ts`); local service password stored in service registration (`packages/cli/src/services/service-config.ts`); `RemoteAccess` (`packages/server/src/remote-access.ts`) for remote/tunnel access; machine links use Noise/X25519 (`packages/core/src/machine/`).

**Configuration:** `Config.Service` (`packages/core/src/config.ts`) merges system/global/project/integration/managed-policy documents with JSONC parsing and watching; `Flag.Service` (`packages/core/src/flag.ts`) resolves feature flags; CLI `Config` (`packages/cli/src/config/`) handles CLI config and migration.

**Observability:** OpenTelemetry tracing/spans (`Effect.withSpan`, `withoutParentSpan`), metrics (`Metric.counter` in `packages/core/src/session/model-transport.ts`), heap/CPU profiling in CLI (`packages/cli/src/heap.ts`, `cpu-profile.ts`), desktop perf/telemetry crates (`packages/desktop/crates/otlp-lite`, `harness-log`).

---

*Architecture analysis: 2026-12-26*
