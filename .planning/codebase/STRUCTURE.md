---
last_mapped_commit: c354bbb1ab761ae6ed44335fa3ae4ae626750388
last_mapped_at: 2026-12-26
---
# Codebase Structure

**Analysis Date:** 2026-12-26

## Directory Layout

```text
opencode/
├── packages/                 # Bun workspace packages (runtime, clients, UI, Rust workspaces)
│   ├── ai/                   # @opencode/ai — multi-provider AI SDK (Effect + Promise)
│   ├── ai-rs/                # Rust workspace: opencode-ai, bench, replay
│   ├── cli/                  # @opencode/cli — opencode/opencode2 binaries, commands, server lifecycle
│   ├── cli-rs/               # Rust workspace: opencode-native CLI on OpenTUI
│   ├── client/               # @opencode/client — generated Effect/Promise/Solid API clients
│   ├── codemode/             # @opencode/codemode — confined code execution over tools
│   ├── core/                 # @opencode/core — domain services, session engine, tools, plugins, DB
│   ├── data/                 # @opencode/data-{app,core,server} — data site + sync
│   ├── desktop/              # Rust/Rune desktop + wasm32 browser app, features, crates, plugins
│   ├── http-recorder/        # @opencode/http-recorder — HTTP/WS cassette recording/replay
│   ├── httpapi-codegen/      # @opencode/httpapi-codegen — OpenAPI → client codegen
│   ├── latex/                # @opencode/latex — LaTeX parsing/rendering
│   ├── locale/               # @opencode/locale — locale helpers
│   ├── merman/               # @opencode/merman — Mermaid diagram layout/rendering
│   ├── nav-menus/            # @opencode/nav-menus — shared site nav menus
│   ├── plugin/               # @opencode/plugin — server Effect/Promise + TUI plugin SDK
│   ├── plugin-browser/       # @opencode/plugin-browser — desktop browser plugin
│   ├── plugins/              # Official separately-installable plugins (figma, s3, cloudflare, vercel)
│   ├── process-daemon/       # Rust opencode-pty persistent PTY daemon
│   ├── protocol/             # @opencode/protocol — HttpApi groups, middleware, errors, OpenAPI
│   ├── schema/               # @opencode/schema — wire/storage contracts, events, config
│   ├── script/               # @opencode/script — shared build/pack/highlight scripts
│   ├── sdk/                  # @opencode/sdk — embedded host + programmatic OpenCode client
│   ├── server/               # @opencode/server — HTTP handlers, middleware, Node/workerd runtimes
│   ├── simulation/           # @opencode/simulation — deterministic simulated backend/frontend
│   ├── theme/                # @opencode/theme — TUI theme schema/resolution
│   ├── tui/                  # @opencode/tui — Solid/OpenTUI terminal UI
│   ├── ui/                   # @opencode/ui — shared Solid web UI components/tokens
│   └── util/                 # @opencode/util — LayerNode/AppNode, FS, process, observability
├── services/                 # Independently deployed Cloudflare Workers
│   ├── site/                 # opencode.ai website + V2 docs
│   ├── data/                 # /data site, OG images, sync
│   ├── files/                # Public /files/* distribution
│   ├── update/               # Release metadata and update selection
│   └── legacy/               # Deprecated opncd.ai / api.opencode.ai
├── sdks/
│   └── vscode/               # VS Code extension
├── script/                   # Repo-level scripts (generate, lint, pack, release, ast-grep, oxlint)
├── docs/                     # Design docs (`docs/designs/`) and change notes (`docs/changes/`)
├── specs/                    # V2 specs and decision records (`specs/v2/`)
├── patches/                  # Bun patchedDependencies patches
├── nix/                      # Nix packaging (opencode.nix, desktop.nix, hashes)
├── salesforce/               # Salesforce metadata (force-app)
├── .opencode/                # Repo-local OpenCode config/agents/commands/skills/plugins/themes
├── .github/                  # CI workflows and actions
├── .planning/                # GSD planning artifacts (this directory)
├── AGENTS.md                 # Repo-wide contributor/agent rules
├── package.json              # Root workspace manifest, scripts, catalog, patches
├── turbo.json                # Turbo task graph (typecheck, build, test, transit)
├── bunfig.toml               # Bun install/test config (root test guard)
├── tsconfig.json             # Root TS config extending @tsconfig/bun
└── .oxlintrc.json            # Oxlint config + anti-slop plugins
```

## Directory Purposes

**`packages/core/`:**
- Purpose: All runtime domain logic and persistence.
- Contains: Effect services, Location-scoped instance graph, session execution, tools, plugins, MCP, providers/models, filesystem, shell, PTY, machines, workspaces, Code Mode, database/migrations.
- Key files: `src/instance.ts`, `src/bus.ts`, `src/session/session.ts`, `src/session/runner/llm.ts`, `src/session/runner/step.ts`, `src/tool.ts`, `src/plugin.ts`, `src/database/database.ts`, `src/config.ts`, `src/flag.ts`, `src/location.ts`, `src/location-services.ts`, `src/location-lifecycle.ts`, `src/environment/index.ts`, `src/mcp/index.ts`, `src/codemode/`.

**`packages/server/`:**
- Purpose: HTTP API serving and request handling.
- Contains: Route assembly, handlers per protocol group, middleware (auth, CORS, location, schema errors, defects), SSE event feed, Node HTTP server, web-standard fetch handler, workerd Durable Object profile.
- Key files: `src/api.ts`, `src/routes.ts`, `src/handlers.ts`, `src/handlers/*.ts`, `src/middleware/`, `src/event-feed.ts`, `src/process.ts`, `src/fetch.ts`, `src/workerd.ts`, `src/location.ts`, `src/auth.ts`, `src/options.ts`.

**`packages/protocol/`:**
- Purpose: HTTP API contract and OpenAPI generation.
- Contains: `HttpApi` groups, middleware identities, protocol errors, client-side API metadata, simulation protocol.
- Key files: `src/api.ts`, `src/groups/*.ts`, `src/middleware/authorization.ts`, `src/middleware/schema-error.ts`, `src/errors.ts`, `src/client.ts`, `script/generate-openapi.ts`.

**`packages/schema/`:**
- Purpose: Browser-safe wire and storage contracts.
- Contains: Domain schemas, event definitions/manifests, config schemas, durable event manifest, V1 compatibility contracts.
- Key files: `src/index.ts`, `src/event.ts`, `src/durable-event-manifest.ts`, `src/event-manifest.ts`, `src/config.ts`, `src/config/flag.ts`, `src/session.ts`, `src/session-event.ts`, `src/session-message.ts`, `src/session-inbox.ts`, `src/v1/`.

**`packages/client/`:**
- Purpose: Typed clients for the HTTP API.
- Contains: Generated Effect/Promise clients, Solid reactive data/connection helpers, local service discovery types, RPC runtime, MCP client helpers.
- Key files: `src/promise/index.ts`, `src/promise/generated/`, `src/effect/index.ts`, `src/effect/generated/`, `src/solid/index.ts`, `src/solid/data.ts`, `src/solid/connection.ts`, `src/service.ts`, `src/contract.ts`, `script/generate.ts`.

**`packages/sdk/`:**
- Purpose: Programmatic embedded OpenCode host.
- Contains: `OpenCode.create`, embedded host, Promise/Effect SDK wrappers, environment helpers, workerd entry, tool helpers, contracts.
- Key files: `src/index.ts`, `src/opencode.ts`, `src/internal/host.ts`, `src/internal/promise.ts`, `src/internal/effect.ts`, `src/internal/instances.ts`, `src/internal/workerd.ts`, `src/workerd.ts`, `src/environment/`, `src/effect/`.

**`packages/cli/`:**
- Purpose: CLI entrypoint, command framework, server/service lifecycle, TUI launch, ACP, non-interactive run.
- Contains: Command specs and lazy handlers, server connection/service config/registration, updater, remote tunnel, web UI, ACP implementation, run/mini modes, config, node plugin runtime.
- Key files: `src/index.ts`, `src/commands/commands.ts`, `src/commands/handlers/*`, `src/framework/runtime.ts`, `src/framework/spec.ts`, `src/server-process.ts`, `src/services/server-connection.ts`, `src/services/service-config.ts`, `src/services/service-registration.ts`, `src/acp/`, `src/run/`, `src/mini.ts`, `bin/opencode.cjs`.

**`packages/tui/`:**
- Purpose: Terminal UI.
- Contains: Root app/providers, contexts, routes, components, UI primitives, plugin host/slots, feature plugins, config, prompt history/frecency/stash, theme, mini mode, simulation, devtools.
- Key files: `src/index.tsx`, `src/app.tsx`, `src/context/client.tsx`, `src/context/data.tsx`, `src/context/event.ts`, `src/context/route.tsx`, `src/routes/home.tsx`, `src/routes/session/index.tsx`, `src/plugin/context.tsx`, `src/plugin/render.tsx`, `src/plugin/discovery.ts`, `src/feature-plugins/`, `src/component/`, `src/ui/`.

**`packages/ai/`:**
- Purpose: Multi-provider AI SDK.
- Contains: Effect and Promise APIs, providers, wire protocols, request executor/transport, schemas, media, tools, loop, WebSocket, testing, cassettes.
- Key files: `src/index.ts`, `src/effect.ts`, `src/ai.ts`, `src/ai-service.ts`, `src/providers/`, `src/protocols/`, `src/route/executor.ts`, `src/route/transport/`, `src/schema/`, `src/tool.ts`, `src/loop.ts`, `src/websocket.ts`, `test/fixtures/recordings/`.

**`packages/codemode/`:**
- Purpose: Confined code execution over schema-described tools.
- Contains: Code Mode runtime, tool schema/runtime, namespace, scan, OpenAPI, diagnostics, extensions.
- Key files: `src/index.ts`, `src/codemode/codemode.ts`, `src/codemode/tool.ts`, `src/codemode/tools.ts`, `src/codemode/tool-runtime.ts`, `src/codemode/openapi/`.

**`packages/plugin/`:**
- Purpose: Plugin authoring SDK.
- Contains: Effect domain APIs, Promise adapter, TUI plugin SDK, host entrypoint resolution, runtime module loader, options/storage/rpc/message/permission/worktree helpers.
- Key files: `src/effect/index.ts`, `src/effect/plugin.ts`, `src/promise/index.ts`, `src/promise/plugin.ts`, `src/tui/index.ts`, `src/tui/plugin.ts`, `src/host.ts`, `src/runtime.ts`, `src/runtime-modules.ts`, `src/source*.ts`.

**`packages/util/`:**
- Purpose: Shared utilities and Effect graph primitives.
- Contains: `LayerNode`/`AppNode`, observability, runtime import shims, FS/process/npm/path/retry/flock/teardown/hash/media/QR/open helpers.
- Key files: `src/effect/layer-node.ts`, `src/effect/app-node.ts`, `src/effect/app-node-platform.ts`, `src/observability/`, `src/global.ts`, `src/fs-util.ts`, `src/process.ts`, `src/npm.ts`, `src/path.ts`.

**`packages/theme/`:**
- Purpose: TUI theme schema, resolution, color/syntax helpers, V1 migration.
- Key files: `src/tui/index.ts`, `src/tui/schema.ts`, `src/tui/resolve.ts`, `src/tui/color.ts`, `src/tui/syntax.ts`, `src/tui/v1.ts`.

**`packages/ui/`:**
- Purpose: Shared Solid web UI components, design tokens, icons, themes, i18n, motion.
- Key files: `src/actions/`, `src/data-display/`, `src/forms/`, `src/navigation/`, `src/overlays/`, `src/feedback/`, `src/typography/`, `src/theme/`, `src/styles/`, `src/i18n/`, `src/hooks/`, `src/context/`.

**`packages/simulation/`:**
- Purpose: Deterministic simulated backend/frontend.
- Key files: `src/backend/index.ts`, `src/backend/simulated-provider.ts`, `src/backend/network.ts`, `src/frontend/simulation.ts`, `src/protocol/index.ts`, `src/control-server.ts`, `src/recording.ts`.

**`packages/plugin-browser/`:**
- Purpose: Desktop browser plugin (RPC, workspace, preview path, proxy, stream, tunnel host).
- Key files: `src/index.ts`, `src/rpc.ts`, `src/workspace.ts`, `src/proxy.ts`, `src/stream.ts`, `src/tunnel-host.ts`.

**`packages/plugins/`:**
- Purpose: Official separately-installable plugins (not bundled).
- Contains: `cloudflare-artifacts/`, `figma/`, `s3-artifacts/`, `vercel-artifacts/`.
- Key files: each `index.ts`, `package.json`, `README.md`.

**`packages/desktop/`:**
- Purpose: OpenCode Rune desktop + wasm32 browser app and shared Rust crates.
- Contains:
  - `apps/desktop/` — shared library + native binary (`src/lib.rs`, `src/main.rs`, `src/app.rs`, `src/kernel.rs`, `src/tick.rs`, `src/shell/`, `src/session/`, `src/workspace/`, `src/surfaces/`, `src/dialogs/`, `src/plugin_host/`, `src/stories/`).
  - `apps/web/` — wasm32/WebGPU browser entry (`src/lib.rs`, `src/web.rs`).
  - `apps/installer/`, `apps/desktop-thin/`, `apps/desktop-library/`, `apps/browser-engine/`, `apps/office-engine/`.
  - `features/*` — 40 decoupled `opencode-feature-*` crates.
  - `crates/*` — 33 crates (`opencode-kernel`, `opencode-ui`, `opencode-runtime`, `opencode-storage`, `opencode-servers`, `opencode-kit`, `opencode-search`, `opencode-plugin-spec`, `opencode-plugin-runtime`, `session-view`, `opencode-code-view`, `opencode-pickers`, `terminal`, `browser-pane`, `office-preview`, etc.).
  - `plugins/*` — Psychoscript JS plugins with `plugin.toml` (browser, btw, context, debug, details, file, goal, media, microsoft-office, pairing, review, rune-ui, sources, ssh, terminal, updater, usage, wsl).
- Key docs: `packages/desktop/AGENTS.md`, `packages/desktop/ARCHITECTURE.md`, `packages/desktop/docs/`.

**`packages/cli-rs/`:**
- Purpose: Rust native CLI (`opencode-native`) on OpenTUI.
- Contains: `crates/cli`, `crates/tui`, `crates/ui`, `crates/api`, `crates/api-types`, `crates/acp`, `crates/drive`, `crates/latex`, `crates/local`, `crates/mermaid`, `crates/mini`, `crates/parity`, `crates/plugin`, `crates/plugin-abi`, `crates/service`, `crates/store`, `crates/util`; `parity/` fixtures/deviations; `script/`.
- Key files: `crates/cli/src/main.rs`, `parity/deviations/`, `AGENTS.md`.

**`packages/ai-rs/`:**
- Purpose: Rust port of `@opencode/ai`.
- Contains: `crates/opencode-ai/` (`src/lib.rs`, `src/protocols/`, `src/providers/`, `src/schema/`, `src/transport/`, `src/auth/`, `src/media/`, `examples/`, `catalog/`), `crates/opencode-ai-bench/`, `crates/opencode-ai-replay/`, `fuzz/`.
- Key files: `crates/opencode-ai/src/lib.rs`, `AGENTS.md`.

**`packages/process-daemon/`:**
- Purpose: Persistent Rust PTY service (`opencode-pty`).
- Contains: `src/main.rs`, `src/lib.rs`, `src/daemon.rs`, `src/service.rs`, `src/client.rs`, `src/protocol.rs`, `src/transport/`, `src/ghostty/`, `src/daemon/`, `src/service/`, `npm/`.
- Key files: `src/main.rs`, `Cargo.toml`, `AGENTS.md`, `SPEC.md`.

**`packages/data/`:**
- Purpose: Data site and sync pipeline.
- Contains: `app/` (`@opencode/data-app`, SolidStart/Vite), `core/` (`@opencode/data-core`, Drizzle/PlanetScale), `server/` (`@opencode/data-server`, sync).
- Key files: `app/src/`, `core/src/`, `server/src/`, `core/migrations/`.

**`packages/http-recorder/`:**
- Purpose: HTTP/WebSocket cassette recording and replay.
- Key files: `src/index.ts`, `src/api.ts`, `src/cassette/`, `src/http/`, `src/replay/`, `src/redaction/`, `src/websocket/`.

**`packages/httpapi-codegen/`:**
- Purpose: OpenAPI → client code generation.
- Key files: `src/index.ts`.

**`packages/latex/`, `packages/merman/`, `packages/locale/`, `packages/nav-menus/`:**
- Purpose: Rendering/locale/navigation helpers used by TUI and site.
- Key files: `packages/latex/src/parser.ts`, `render.ts`; `packages/merman/src/core/`, `flowchart/`, `sequence/`, `gantt/`, `state/`, `gitgraph/`, `timeline/`; `packages/locale/src/index.ts`; `packages/nav-menus/src/index.ts`.

**`packages/script/`:**
- Purpose: Shared build/pack/highlight scripts.
- Key files: `src/index.ts`, `src/pack.ts`, `src/highlights.ts`.

**`services/`:**
- Purpose: Independently deployed Cloudflare Workers.
- Key files: `services/site/src/entry-server.tsx`, `entry-client.tsx`, `src/docs/`, `src/routes/`; `services/data/`; `services/files/src/`; `services/update/src/`; `services/legacy/src/`.

**`sdks/vscode/`:**
- Purpose: VS Code extension.
- Key files: `src/extension.ts`, `package.json`, `esbuild.js`.

**`script/`:**
- Purpose: Repo-level tooling.
- Contains: `generate.ts` (protocol + site generation), `lint-changed.ts`, `pack.ts`, `release.ts`, `profile-typecheck*.ts`, `check-greys.ts`, `format.ts`, `native-arch.ts`, `upgrade-*.ts`, `ast-grep/` (rules + effect simplifications), `oxlint/anti-slop/`, `github/`, `drive/`, `hooks/`.

**`docs/` and `specs/`:**
- Purpose: Design docs and V2 specifications/decision records.
- Key files: `docs/designs/workspace-registry-v2-*.md`, `specs/v2/README.md`, `specs/v2/session.md`, `specs/v2/tools.md`, `specs/v2/event-stream-architecture.md`, `specs/v2/provider-policy.md`.

**`.opencode/`:**
- Purpose: Repo-local OpenCode configuration and assets.
- Contains: `agent/`, `command/`, `glossary/`, `plugins/`, `skills/`, `themes/`, `tool/`, `opencode.jsonc`, `tui.json`.

**`.github/`:**
- Purpose: CI/CD workflows and actions.
- Key files: `.github/workflows/check.yml`, `check-test.yml`, `check-desktop.yml`, `check-cli-rs.yml`, `check-ai-rs.yml`, `check-process-daemon.yml`, `release.yml`, `release-cli-rs.yml`, `release-ai-rs.yml`, `deploy-site.yml`, `deploy.yml`, `deploy-files.yml`, `deploy-update.yml`.

## Key File Locations

**Entry Points:**
- `packages/cli/src/index.ts`: CLI binary entry (`opencode` / `opencode2`).
- `packages/cli/src/server-process.ts`: Server process lifecycle (`serve`, `--service`, `--stdio`).
- `packages/server/src/process.ts`: Node HTTP server (`ServerProcess.start`).
- `packages/server/src/fetch.ts`: Web-standard fetch handler (`ServerFetch.make`).
- `packages/server/src/workerd.ts`: Cloudflare Durable Object profile (`ServerWorkerd.create`).
- `packages/sdk/src/opencode.ts`: Embedded SDK host (`OpenCode.create`).
- `packages/tui/src/index.tsx` → `packages/tui/src/app.tsx`: TUI entry (`run`).
- `packages/desktop/apps/desktop/src/main.rs` → `lib.rs`: Desktop native entry.
- `packages/desktop/apps/web/src/lib.rs`: wasm32 browser entry.
- `packages/cli-rs/crates/cli/src/main.rs`: Rust native CLI entry.
- `packages/ai-rs/crates/opencode-ai/src/lib.rs`: Rust AI SDK crate root.
- `packages/process-daemon/src/main.rs`: PTY daemon entry.
- `services/site/src/entry-server.tsx`, `entry-client.tsx`: Site entrypoints.

**Configuration:**
- `package.json`: Root workspaces, scripts, catalog, patched dependencies.
- `turbo.json`: Task graph (`typecheck`, `typecheck:tsc`, `build`, `test`, `transit`).
- `bunfig.toml`: Bun install/test config; root test guard.
- `tsconfig.json`: Root TS config.
- `.oxlintrc.json`: Oxlint rules and anti-slop plugins.
- `packages/core/src/config.ts`: Core config service.
- `packages/schema/src/config.ts`, `packages/schema/src/config/flag.ts`: Config and flag schemas.
- `packages/cli/src/config/`: CLI config and migration.
- `packages/desktop/Cargo.toml`: Desktop Rust workspace manifest.
- `packages/cli-rs/Cargo.toml`, `packages/ai-rs/Cargo.toml`, `packages/process-daemon/Cargo.toml`: Rust workspace manifests.
- `packages/desktop/scripts/guardrails.*`: Desktop guardrail scripts.

**Core Logic:**
- `packages/core/src/instance.ts`: Location-scoped service graph.
- `packages/core/src/bus.ts`: Durable event bus + projectors.
- `packages/core/src/session/session.ts`: Session API (prompt, inbox, rename, archive, etc.).
- `packages/core/src/session/execution.ts`: Process-local execution coordinator.
- `packages/core/src/session/runner/llm.ts`: Session drain loop.
- `packages/core/src/session/runner/step.ts`: One model step + tool execution.
- `packages/core/src/session/model-request.ts`: LLM request preparation.
- `packages/core/src/session/context.ts`: Session/agent/model/instruction/tool selection.
- `packages/core/src/session/projector.ts`: Durable event → SQLite projections.
- `packages/core/src/session/inbox.ts`, `doorbell.ts`, `run-coordinator.ts`: Admission/wake/serialization.
- `packages/core/src/tool.ts`: Tool registry and execution.
- `packages/core/src/plugin.ts`, `plugin/host.ts`, `plugin/hooks.ts`, `plugin/supervisor.ts`: Plugin runtime.
- `packages/core/src/mcp/index.ts`: MCP server management.
- `packages/core/src/environment/index.ts`: Environment abstraction.
- `packages/core/src/database/database.ts`: SQLite/Drizzle setup + migrations.
- `packages/core/src/location-services.ts`: Location instance cache.
- `packages/server/src/routes.ts`: Route graph assembly.
- `packages/server/src/handlers.ts`: Handler layer merge.
- `packages/protocol/src/api.ts`: HttpApi assembly.
- `packages/ai/src/route/executor.ts`: AI HTTP request executor.
- `packages/ai/src/providers/`, `protocols/`: Provider/protocol implementations.
- `packages/codemode/src/codemode/`: Code Mode runtime.
- `packages/desktop/apps/desktop/src/kernel.rs`, `tick.rs`: Desktop kernel/scheduler.
- `packages/desktop/crates/opencode-kit/src/client.rs`: Desktop HTTP/SSE/WS client.

**Testing:**
- `packages/core/test/`: Core tests (opt-in; run from `packages/core`).
- `packages/server/test/`: Server tests (opt-in).
- `packages/ai/test/`: AI tests + cassettes (`test/fixtures/recordings/`).
- `packages/ai-rs/crates/opencode-ai/examples/`: Rust examples with cassette tests.
- `packages/client/test/`: Client tests.
- `packages/tui/test/`: TUI tests (OpenTUI renderer tests; see `tui-tests` skill).
- `packages/cli/test/`: CLI tests.
- `packages/schema/test/`, `packages/protocol/test/`, `packages/plugin/test/`, `packages/util/test/`, `packages/theme/test/`, `packages/simulation/test/`.
- `packages/desktop`: No automated tests by policy (`packages/desktop/AGENTS.md`).
- `packages/cli-rs/parity/`: Parity fixtures and deviations.
- `services/site/test/`, `services/legacy/test/`, `services/update/test/`, `packages/data/*/test/`.

## Naming Conventions

**Files:**
- TypeScript: kebab-case for multi-word files (`location-service-map.ts`, `model-request.ts`, `to-llm-message.ts`, `app-node.ts`, `session-event.ts`); single lowercase word otherwise (`bus.ts`, `tool.ts`, `config.ts`). React/Solid components are kebab-case `.tsx` (`dialog-model.tsx`, `session-tabs.tsx`).
- Tests: `*.test.ts` / `*.test.tsx` (co-located or in `test/` directories).
- Rust: snake_case files (`app_state.rs`, `model_request.rs` style), crate directories kebab-case (`opencode-kit`, `opencode-feature-files`).
- Packages: kebab-case directory names (`plugin-browser`, `httpapi-codegen`, `process-daemon`); npm names scoped `@opencode/<name>`.
- Services: kebab-case (`site`, `data`, `files`, `update`, `legacy`).
- Desktop plugins: kebab-case directories with `plugin.toml` (`microsoft-office`, `rune-ui`).
- Schema modules: kebab-case (`session-inbox.ts`, `durable-event-manifest.ts`, `permission-saved.ts`).

**Directories:**
- TypeScript packages: lowercase/kebab-case (`packages/core/src/session/`, `packages/core/src/tool/plugin/`).
- Desktop Rust: `apps/`, `features/`, `crates/`, `plugins/`; feature crates `features/<id>/` with package `opencode-feature-<id>`; core crates `crates/opencode-<name>/`.
- Desktop app domain folders: `shell/`, `session/`, `workspace/`, `surfaces/`, `dialogs/`, `plugin_host/`, `stories/`.
- Services: `services/<name>/src/`.

**Functions:**
- TypeScript: camelCase (`makeRoutes`, `createRoutes`, `buildLocationServiceMap`, `resolveModel`, `prepare`); Effect functions often wrapped with `Effect.fn("Domain.name")` or `Effect.fnUntraced`.
- Rust: snake_case (`run_native`, `register_slot`, `poll`, `step`).

**Variables:**
- TypeScript: camelCase; constants UPPER_SNAKE_CASE (`SubscriberCapacity`, `MAX_ATTEMPTS`, `DEFAULT_MAX_ATTEMPTS`); branded IDs PascalCase namespaces (`Session.ID`, `Model.Ref`, `Location.Ref`).
- Rust: snake_case; statics UPPER_SNAKE_CASE (`OUTPUT_ERRORS`, `VIEW_RUNS`).

**Types:**
- TypeScript: PascalCase interfaces/types (`SessionSchema.Info`, `Location.Ref`, `Plugin.Generation`, `LayerNode.Graph`); namespace exports PascalCase (`export * as Session from "./session.js"`); schema values PascalCase (`Session.Info`, `Agent.ID`).
- Rust: PascalCase types/enums (`App`, `Kernel`, `StateSlots`, `Feature`); traits PascalCase (`AppEnv`, `AppFeedback`, `AppOverlays`, `TimelineHost`).

**Exports:**
- TypeScript modules commonly self-export a namespace at the top: `export * as Session from "./session.js"` (see `packages/core/src/session/session.ts`, `packages/core/src/bus.ts`).
- Schema modules export flat canonical values plus namespace projections (`packages/schema/AGENTS.md`).
- Rust crates expose `pub mod` modules and re-export key types at crate root (`packages/ai-rs/crates/opencode-ai/src/lib.rs`).

## Where to Add New Code

**New Schema contract:**
- Add a module under `packages/schema/src/<domain>.ts` and export it from `packages/schema/src/index.ts` (or a direct entrypoint for specialized/event/V1 modules).
- Follow `packages/schema/AGENTS.md`: readonly contracts, `optional(...)` helper, same-name interfaces for `Schema.Struct`, `Schema.Literals` for closed sets, no `Schema.Any` in current contracts.
- If it is a durable event, register it in the durable event manifest (`packages/schema/src/durable-event-manifest.ts`) and event manifest (`packages/schema/src/event-manifest.ts`).

**New HTTP endpoint:**
- Add/extend a group in `packages/protocol/src/groups/<group>.ts` and wire it into `packages/protocol/src/api.ts` (`makeApiFromGroup`).
- Implement the handler in `packages/server/src/handlers/<group>.ts` using `HttpApiBuilder.group(Api, "server.<group>", ...)` and add it to `packages/server/src/handlers.ts`.
- Add middleware (`LocationMiddleware`, `SessionLocationMiddleware`, `FormLocationMiddleware`) as appropriate in `packages/protocol/src/api.ts`.
- Regenerate clients: run `bun run generate` from `packages/client` (also regenerates Rust client API files in `packages/cli-rs`; requires `rustfmt`). Do not edit generated files directly.
- Add protocol error mappings in `packages/protocol/src/errors.ts` and handler error mapping.

**New Core domain/service:**
- Create `packages/core/src/<domain>.ts` (or `packages/core/src/<domain>/index.ts`) with `Context.Service`, `Layer`, and `LayerNode` declaration (`makeGlobalNode` or `makeLocationNode`).
- Add global nodes to `applicationServiceNodes` in `packages/server/src/routes.ts` if server-wide; add Location-scoped nodes to `nodes` in `packages/core/src/instance.ts`.
- Add SQL tables/migrations under `packages/core/src/<domain>/sql.ts` and `packages/core/src/database/migration/` (additive-only, SQLite 3.39.4 compatible).
- Add tests under `packages/core/test/` only when warranted (security/auth boundary, durable state, public contract).

**New Session behavior:**
- Add durable events in `packages/schema/src/session-event.ts` and project them in `packages/core/src/session/projector.ts`.
- Add runner logic in `packages/core/src/session/runner/` (`llm.ts`, `step.ts`, `model-request.ts`, `retry.ts`).
- Add inbox item types in `packages/schema/src/session-inbox.ts` and `packages/core/src/session/inbox.ts`.
- Keep durable events minimal; derive read models in projections (`AGENTS.md` "Session Core").

**New Tool:**
- Add a built-in tool plugin under `packages/core/src/tool/plugin/<name>.ts` and register it in the tool plugin layer (see `packages/core/src/tool/plugin/`).
- Follow `packages/core/src/tool/AGENTS.md`: `input`/`output` schemas, `Permission.invocation(context)`, leaf-owned resolution/permission/ordering, no `catchCause`, return `ToolFailure` only for expected typed errors.
- For plugin tools, use `ToolEditor.add` through `@opencode/plugin/effect/tool`.

**New AI provider/protocol:**
- Add provider module under `packages/ai/src/providers/<provider>.ts` and protocol under `packages/ai/src/protocols/<protocol>.ts`.
- Run `bun run --cwd packages/ai script/providers.ts` to regenerate exports/entry files, and `bun run --cwd packages/core script/provider-packages.ts` to regenerate Core's provider package map.
- Mirror changes in `packages/ai-rs/crates/opencode-ai/src/{providers,protocols}/` and keep catalogs/cassettes in sync (`packages/ai/AGENTS.md`, `packages/ai-rs/AGENTS.md`).

**New CLI command:**
- Add a `Spec.make(...)` entry in `packages/cli/src/commands/commands.ts`.
- Add a lazy handler in `packages/cli/src/commands/handlers/<name>.ts` using `Runtime.handler(Commands.commands.<name>, ...)`.
- Register the loader in `Handlers` in `packages/cli/src/index.ts`.
- Add services under `packages/cli/src/services/` if needed.

**New TUI component/route/feature:**
- Components: `packages/tui/src/component/<name>.tsx`; UI primitives: `packages/tui/src/ui/`.
- Routes: `packages/tui/src/routes/<name>.tsx` or `routes/session/<name>.tsx`; register in `packages/tui/src/app.tsx` route switch.
- Contexts: `packages/tui/src/context/<name>.tsx` using `createSimpleContext` (`context/helper.tsx`).
- Feature plugins: `packages/tui/src/feature-plugins/{home,prompt,sidebar,system}/`; stories under `feature-plugins/system/storybook/` and register in `index.tsx`.
- Plugin slots: use `<Slot path="...">` (`packages/tui/src/plugin/render.tsx`) and declare slot paths in `@opencode/plugin/tui/context`.
- Theme tokens: extend `packages/theme/src/tui/schema.ts` and defaults if a new semantic role is needed (`AGENTS.md` "TUI Theme Tokens").

**New Desktop (Rune) feature:**
- Lane A (default): `packages/desktop/plugins/<id>/` with `plugin.toml`, `init.js`, `locales/en.json`; scaffold with `scripts/new-feature.sh plugin <id>` / `pwsh scripts/new-feature.ps1 plugin <id>`.
- Lane B: `packages/desktop/features/<id>/` (`opencode-feature-<id>`) + thin host adapter in `apps/desktop/src/{surfaces,dialogs,session,shell,workspace}/`; register in `apps/desktop/src/kernel.rs::build()`; scaffold with `scripts/new-feature.sh feature <id>`.
- Lane C: reusable crate in `packages/desktop/crates/<id>/`.
- Follow `packages/desktop/ARCHITECTURE.md` ("Which file do I touch?") for dialogs, overlays, commands, shortcuts, per-frame polls, and per-window state (`StateSlots`).

**New Desktop plugin (Psychoscript):**
- Add `packages/desktop/plugins/<id>/plugin.toml` + CommonJS JS files; typed via `plugins/opencode.d.ts`; contract additions go in `crates/opencode-plugin-spec/contract.json` (additive in 1.x; prefer reusable UI primitives/services).

**New Rust CLI feature:**
- Add crate under `packages/cli-rs/crates/<name>/`; wire into `crates/cli` commands; update parity fixtures/deviations (`packages/cli-rs/AGENTS.md`).

**New Service:**
- Add `services/<name>/` as a Bun workspace with `package.json`, `src/`, `wrangler.jsonc`/`cloudflare.config.ts`; add deployment workflow under `.github/workflows/`.

**New shared utility:**
- Add to `packages/util/src/<name>.ts` (or `packages/util/src/effect/` for Effect graph primitives); export via package `./*` pattern (`packages/util/package.json`).

**New UI component (web):**
- Add to `packages/ui/src/<category>/<component>/` and export from `packages/ui/package.json`; use i18n keys (never hardcode English), semantic theme tokens, and explicit state machines (`packages/ui/AGENTS.md`).

## Special Directories

**`.planning/`:**
- Purpose: GSD planning artifacts and codebase maps (`codebase/ARCHITECTURE.md`, `STRUCTURE.md`, etc.).
- Generated: Yes (by GSD commands).
- Committed: Typically yes (project planning).

**`.opencode/`:**
- Purpose: Repo-local OpenCode configuration, agents, commands, skills, plugins, themes, glossary.
- Generated: No.
- Committed: Yes.

**`.github/`:**
- Purpose: CI workflows, actions, triage/release automation.
- Generated: No.
- Committed: Yes.

**`patches/`:**
- Purpose: Bun `patchedDependencies` patches for third-party packages (AI SDK, Solid, Vite, Kobalte, MCP client, etc.).
- Generated: No.
- Committed: Yes.

**`nix/`:**
- Purpose: Nix packaging (`opencode.nix`, `desktop.nix`, `node_modules.nix`, `hashes.json`, `scripts/`).
- Generated: Partially (hashes).
- Committed: Yes.

**`docs/` and `specs/`:**
- Purpose: Design docs (`docs/designs/`), change notes (`docs/changes/`), V2 specs/decision records (`specs/v2/`).
- Generated: No.
- Committed: Yes.

**`script/`:**
- Purpose: Repo-level generation, lint, pack, release, profiling, ast-grep/oxlint rules.
- Generated: No.
- Committed: Yes.

**`packages/desktop/target/`, `packages/desktop/dist/`, `packages/desktop/.turbo/`, `packages/desktop/node_modules/`:**
- Purpose: Rust build output, packaged artifacts, Turbo cache, dependencies.
- Generated: Yes.
- Committed: No (ignored).

**`packages/app/`, `packages/web/`, `packages/lab/`, `packages/stories/`, `packages/function/`, `packages/session-ui/`, `packages/patchmark/`, `packages/console/`, `packages/stats/`:**
- Purpose: Legacy/placeholder directories containing only build artifacts (`dist/`), `node_modules/`, or empty subfolders; not active workspace packages (no `package.json` at package root).
- Generated: Build artifacts only.
- Committed: No (source absent; do not add new code here — use `packages/desktop`, `packages/ui`, `packages/tui`, or `packages/data`).

**`packages/identity/`:**
- Purpose: Brand mark assets (`mark.svg`, PNG variants); not a code package.
- Generated: No.
- Committed: Yes.

**`packages/effect-drizzle-sqlite/`:**
- Purpose: Example migrations only (`examples/migrations/...`); not an active workspace package.
- Generated: No.
- Committed: Yes.

**`packages/data/app/`, `packages/data/core/`, `packages/data/server/`:**
- Purpose: Data site workspace packages (`@opencode/data-app`, `@opencode/data-core`, `@opencode/data-server`).
- Generated: Partially (migrations, build output).
- Committed: Source and migrations yes; build output no.

**`packages/desktop/plugins/*/`:**
- Purpose: Built-in Psychoscript JS plugins embedded into the desktop binary; hot-reloaded in dev.
- Generated: No (hand-written CommonJS JS + `plugin.toml`).
- Committed: Yes.

**`packages/desktop/features/*/`, `packages/desktop/crates/*/`:**
- Purpose: Decoupled Rust feature crates and shared embeddable crates.
- Generated: No.
- Committed: Yes.

**`packages/cli-rs/parity/`:**
- Purpose: Parity fixtures and deviation records between TS and Rust CLI.
- Generated: Fixtures yes (`bun run fixtures`); deviations hand-written.
- Committed: Yes.

**`packages/ai/test/fixtures/recordings/`:**
- Purpose: Shared HTTP cassettes for `@opencode/ai` and `opencode-ai` (Rust) replay tests.
- Generated: Recorded (`RECORD=true`), not hand-edited.
- Committed: Yes.

**`dist/`, `node_modules/`, `.turbo/`, `.cache/`:**
- Purpose: Build outputs, dependencies, Turbo cache, caches.
- Generated: Yes.
- Committed: No.

---

*Structure analysis: 2026-12-26*
