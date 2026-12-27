---
last_mapped_commit: c354bbb1ab761ae6ed44335fa3ae4ae626750388
last_mapped_at: 2026-12-26
---
# Coding Conventions

**Analysis Date:** 2026-12-26

## Naming Patterns

**Files:**
- kebab-case for all TypeScript modules: `packages/core/src/blob-store.ts`, `packages/core/src/file-access.ts`, `packages/schema/src/credential-legacy.ts`, `packages/tui/src/model-preference.ts`.
- Platform variants use a dot suffix: `packages/tui/src/attention-sounds.bun.ts`, `packages/tui/src/attention-sounds.node.ts`, `packages/core/src/database/sqlite.workerd.ts`, `packages/ai/src/promise-api.ts` / `effect.ts` entry variants.
- Co-located tests use `.test.ts` / `.test.tsx` (e.g. `packages/ui/src/forms/select/machine.test.ts`, `packages/ui/src/components/scroll-view.test.ts`). Dedicated test trees use the same basename (e.g. `packages/core/test/util/flock.test.ts`).
- Type-level tests use `.types.ts` (`packages/ai/test/promise-parity.types.ts`), subprocess tests `.subprocess.test.ts` (`packages/cli/test/acp/lifecycle.subprocess.test.ts`), recorded provider tests `.recorded.test.ts` (`packages/ai/test/provider/zai.recorded.test.ts`), model-based tests `.tear.ts` (`packages/core/test/instructions/cache/prompt-cache.tear.ts`), UI lab fixtures `.lab.tsx` (`packages/ui/src/components/card.lab.tsx`).
- Test helper directories are `test/fixture/` (runtime fixtures) and `test/lib/` (domain test helpers/layers). See `packages/core/test/fixture/tmpdir.ts`, `packages/core/test/lib/effect.ts`, `packages/ai/test/lib/model.ts`.

**Functions:**
- camelCase verbs: `resolve`, `validate`, `transitionSelectHighlight`, `createSelectHighlightState`, `makeGlobalNode`, `initRepo`, `withEnv`.
- Factory functions are named `make` or `create…`: `makeLocationNode` (`packages/core/src/agent.ts:115`), `createAppFixture` (`packages/tui/test/fixture/app.ts`), `createTestRenderer` usages in TUI tests.
- Effect-returning helpers are created with `Effect.fn("Domain.method")(function* (...) {})` or `Effect.fnUntraced(function* (...) {})` (`packages/core/src/agent.ts:96-111`, `packages/server/test/fixture/server.ts:5`). `Effect.fnUntraced` is used for internal/unexported named effects; `Effect.fn("Name")` for public/service operations.
- Boolean helpers are predicates (`isDeepStrictEqual`, `isAllowedCorsOrigin`, `selectable` local predicates).

**Variables:**
- `const` preferred; reassignment only when unavoidable. Helpers use early returns instead of `else` (root `AGENTS.md` Style Guide).
- Module-level immutable sentinel constants are UPPER_SNAKE_CASE (`CLOSED`, `IDLE`, `COMMITTED`, `DISPOSED`, `NONE`, `REVERT` in `packages/ui/src/forms/select/machine.ts:29-39`; `MAX_SLEEP` in `packages/core/src/automation.ts`).
- Exported config-style constants are camelCase (`defaultID`, `dependencies`, `repositoryConfig` in test fixtures).
- Wide/narrow numeric literals use `_` separators: `15_000`, `30_000`, `120_000`, `5 * 60 * 60_000`.

**Types:**
- PascalCase types and interfaces; schema value + same-name type pair:
  ```ts
  export interface Info extends Schema.Schema.Type<typeof Info> {}
  export const Info = Schema.Struct({ ... })
  ```
  (`packages/schema/AGENTS.md` Public Types; `packages/core/src/location.ts:13-15`, `packages/core/src/agent.ts:17-18`).
- Service modules use `Interface` for the service contract and `class Service extends Context.Service<Service, Interface>()("@opencode/Name") {}` (`packages/core/src/app.ts:6-12`, `packages/core/src/agent.ts:47`, `packages/core/src/automation.ts:150`).
- Error classes are `Schema.TaggedError<Name>()("Domain.Name", {...})` with short kind names (`NotFoundError`, `InvalidError`, `DisabledError`, `InUseError`, `UnavailableError`) and a domain-qualified tag like `"Automation.NotFoundError"` (`packages/core/src/automation.ts:82-98`, `packages/core/src/blob-store.ts:26-41`).
- Schema identifiers are domain-qualified and stable (`"Agent.ID"`, `"Model.Ref"`, `"Agent.Color"`), e.g. `packages/schema/src/agent.ts:14`.
- Branded IDs expose `ID` value + `type ID = typeof ID.Type` and construct through `ID.make(...)` / `ID.create()` (`packages/core/src/agent.ts:9-10`, `packages/schema/AGENTS.md`).
- UI state machines use readonly discriminated unions with `status` and `type` tags and readonly effect arrays (`packages/ui/src/forms/select/machine.ts`).

## Code Style

**Formatting:**
- Prettier configured in root `package.json` (`"prettier": { "semi": false, "printWidth": 120 }`): no semicolons, double quotes, 2-space indentation, trailing commas in multiline lists.
- `.editorconfig` sets UTF-8, LF line endings, 2-space indent, final newline (`max_line_length = 80` there; Prettier uses 120 and is the effective formatter).
- No standalone `eslint.config.*` / `biome.json` / `.prettierrc`; Prettier settings live in `package.json`.

**Linting:**
- `oxlint` configured by `.oxlintrc.json`. All built-in categories are `"off"`; only explicit rules apply.
- Global rule: `Reflect` is banned via `no-restricted-globals` ("Use typed property access or direct invocation. Suppress this rule only for genuine reflection.").
- `packages/ai/src/**` additionally bans global `fetch` and imports of `HttpClient`/`FetchHttpClient` from `effect/http` (message: send HTTP through `RequestExecutor`; exception: `packages/ai/src/route/executor.ts`).
- `packages/ui/**` enables warn-level `anti-slop/*` rules (custom plugin in `script/oxlint/anti-slop/index.ts`): `no-array-filter-map`, `no-reduce-accumulator-copy`, `no-chained-type-assertions`, `no-conditional-empty-object-spread`, `no-known-value-widening`, `no-module-mocking`, `no-object-parameters`, `no-reflect-apply`, `no-reflect-get`, `no-runtime-typeof`, `no-shape-in-symbol-names`, `no-unknown-parameters`, `no-unknown-returns`, `no-unknown-type-aliases`, `no-unsafe-dictionary-type`, `no-widen-then-assert`, `require-readable-spacing`, `require-safety-comment-for-type-assertion`, plus `oxc/no-accumulating-spread`. CI fails on warn-level anti-slop diagnostics in changed UI files (`bun run lint:changed`), so UI code must be clean at warn level.
- `packages/tui/src/**` forbids importing `useTerminalDimensions` / `onResize` from `@opentui/solid`; use `src/util/terminal-dimensions` instead (one shared resize listener per renderer).
- `ast-grep` rules in `script/ast-grep/rules/` enforce: `no-effect-die-string` (die with `new Error(...)`, never a string), `no-import-alias`, `no-json-parse-cast`, `no-star-import`, `no-nested-effect-service-yield`, `no-drizzle-column-name` (snake_case keys, no explicit column names in `*.sql.ts`), plus `script/ast-grep/effect-simplifications/` (reject `Effect.map(() => …)`, identity pipes, `.then(Effect.succeed)`, `Effect.catch*(() => Effect.fail/succeed)`).
- `bun run lint` runs `oxlint`, `ast-grep scan --rule script/ast-grep/dialog-size.yml packages`, `script/check-greys.ts`, and provider catalog checks. `bun run check` = `bun run lint && bun run typecheck`. Run checks only when preparing a PR (`AGENTS.md` Checks).
- Per-package typecheck is `bun run typecheck` (`bun check --no-script`, using Bun's TS 7.1-aligned checker); CI truth is `bun run typecheck:tsc` (`tsc` via `@typescript/native`).

**Language-level style rules (`AGENTS.md` Style Guide):**
- Keep things in one function unless composable/reusable; do not extract single-use helpers preemptively.
- Validate unknown values once at the boundary that owns them; pass typed values inward; do not defensively revalidate schema- or constructor-guaranteed values.
- Avoid `try`/`catch` where possible; avoid `any`; avoid non-null assertions and unchecked casts (`effect` skill).
- Use Bun APIs where possible (`Bun.file()`); rely on type inference; avoid explicit annotations unless needed for exports/clarity.
- Prefer functional array methods (`flatMap`, `filter`, `map`) over loops; use type guards on `filter`.
- Reduce total variable count by inlining single-use values (example in `AGENTS.md`: `const journal = await Bun.file(path.join(dir, "journal.json")).json()`).
- Avoid unnecessary destructuring when dot access preserves context (`obj.a` over `const { a } = obj`).
- Avoid `else`; use early returns or ternaries.
- Prefer `const`; no `let` reassignment chains.
- No comments for obvious assignments; comment non-obvious constraints and surprising behavior (see `packages/core/src/location.ts:29-30`, `packages/core/test/fixture/tmpdir.ts:33`).

**Effect style (Effect v4, see `.opencode/skills/effect/SKILL.md` and `packages/ai/AGENTS.md`):**
- Multi-step workflows use `Effect.gen(function* () { ... })`.
- Bind services to named variables before calling methods: `const bus = yield* Bus.Service` then `bus.publish(...)`, never `yield* (yield* Foo.Service).bar()` (`packages/core/src/agent.ts:52`).
- Return/throw typed failures with `return yield* new MyError(...)`, not `Effect.fail(...)` (`packages/ai/AGENTS.md`); use `Effect.void`, not `Effect.succeed(undefined)`.
- Defects use `Effect.die(new Error("..."))` (see `packages/core/test/lib/tool.ts:19`, `packages/ai/test/lib/response.ts:31`).
- Helpers that are not effectful stay synchronous; do not return `Effect` from synchronous parsing/validation helpers.
- Product time is read through `Clock` and waits through `Effect.sleep`/`Schedule`; nested effects run on the caller's context so tests can drive `TestClock` (`unit-tests` skill).
- Use `HttpClient`, `Stream`, and Effect `Schema` codecs instead of `fetch`, async generators, and `JSON.parse`/`JSON.stringify` (`packages/ai/AGENTS.md` Code style; `no-json-parse-cast` rule).
- Typed errors are `Schema.TaggedError` classes; match with `Effect.match`/`Effect.catchTag` and AST rules `prefer-effect-match`, `no-manual-effect-error-tag`, `no-manual-tag-comparison`, `no-manual-tagged-construction` (`script/ast-grep/effect-simplifications/`).

**UI specifics (`packages/ui/AGENTS.md`):**
- No hardcoded user-visible English copy; all copy uses i18n `t(...)` / `tDynamic(...)`, count-sensitive copy through `plural(baseKey, count, params)`.
- Model component lifecycles with explicit state machines (`machine.ts`) rather than boolean flag combinations; keep public props compatible.
- Focus/typography/timeline rules: shared `--line-height-*` tokens, `var(--font-family-sans|mono)` only, no font `@font-face`, semantic theme tokens only.
- Tests for `packages/ui` are co-located `*.test.ts` under `src/` and run with `bun test src --only-failures`.

**Schema specifics (`packages/schema/AGENTS.md`):**
- One canonical exported value per contract; no aliases such as `SessionSchema`/`PluginID`.
- Prefer importing a schema module namespace and reading canonical members (`Plugin.ID`, `Question.Info`, `Session.Info`).
- Use package `optional(...)` helper instead of raw `Schema.optional(...)`, and `statics(...)` for combinators.
- Public contracts are readonly by default; no `Schema.mutable(...)` in public contracts; avoid `Schema.Any` (use `Schema.Json` or `Schema.Unknown`).
- Current names are unversioned (`Session`, `Permission`); retained legacy contracts live under `src/v1/` with `V1` suffix and must not be imported by new code.
- Use `Schema.Literals(...)` for closed documented string sets; accept open pass-through options for forward compatibility.

**Drizzle schema style:**
- Use snake_case keys without explicit column-name strings (`id: text().primaryKey()`, `created_at: integer().notNull()`), enforced by `no-drizzle-column-name` (`AGENTS.md` Schema Definitions, `script/ast-grep/rules/no-drizzle-column-name.yml`).
- SQLite migrations are additive-only and must stay compatible with SQLite 3.39.4 on macOS 13 (`packages/core/AGENTS.md` SQLite).

**Server/router specifics (`AGENTS.md`):**
- Experiment features at `/api/experimental/<group>/...` with identifier `experimental.<group>.<method>` and `client.experimental.<group>.<method>`; description includes "Experimental: may change without compatibility guarantees." Enforced by `packages/protocol/test/experimental-identifiers.test.ts`.
- New endpoints and default behaviors start experimental; graduate by moving out of `/api/experimental` and noting it in `CHANGELOG.md`.

## Import Organization

**Order:**
Neither Prettier nor lint enforces import ordering/sorting. Observed order in modules:
1. Self namespace export at top of file: `export * as Agent from "./agent.js"` (`packages/core/src/agent.ts:1`, `packages/core/src/flag.ts:1`, `packages/schema/src/agent.ts:1`; for core/schema/ai packages use the `.js` extension).
2. Node built-ins (`node:crypto`, `node:fs/promises`, `node:path`) or plain `fs`/`path` (depends on package).
3. Third-party packages (`effect`, `drizzle-orm`, `bun:test` in tests).
4. Workspace packages (`@opencode/schema/...`, `@opencode/core/...`, `@opencode/util/...`, `@opencode/client/...`). Server uses extensionless relative imports (`packages/server/src/fetch.ts:1-11`); core/schema/ai generally use `.js` relative imports.

**Path Aliases:**
- No `tsconfig` `paths` aliases. Workspace packages export sources directly: `"exports": { "./*": "./src/*.ts" }` (`packages/core/package.json:32-35`, `packages/server/package.json:18-20`), so imports use package subpaths: `@opencode/core/session/execution/restart`, `@opencode/schema/location`, `import { Flock } from "@opencode/util/flock"`.
- Internal platform-conditional subpath imports in `packages/core/package.json`: `#sqlite`, `#pty`, `#claude-agent-sdk`, `#persistent-pty-binary`, `#fff` (each maps `workerd`/`bun`/`node`/`default` files).

**Import rules:**
- Never alias value imports (`import { foo as bar }`), never use star imports, never use type-position `import("...")`; if a type name collides, use a dedicated aliased `import type` as last resort (`AGENTS.md` Imports; ast-grep `no-import-alias`, `no-star-import`).
- Use `import type` for type-only imports; runtime imports in tests are slow because every file that loads a module runs its imports (`unit-tests` skill).
- Prefer dynamic imports for heavy modules on startup-sensitive paths; destructure dynamic import bindings at the top of the narrowest scope instead of inline `await import(...).then(...)` chains.
- Import canonical Schema values directly from `@opencode/schema/<domain>`; namespace-style value import is `import { Project } from "@opencode/core/project"` then `Project.ID`, never `import * as Project`.

## Error Handling

**Patterns:**
- Domain failures are typed Effect errors: classes extending `Schema.TaggedError<Name>()("Domain.Name", { fields })` (`packages/core/src/automation.ts:82-102`, `packages/core/src/artifact.ts:83-126`). Error tags are domain-qualified.
- Functions declare error channels through `Effect.Effect<A, E, R>`, returning failures with `return yield* new E(...)`; callers narrow with `Effect.catchTag`/`Effect.flip`/`Effect.match`.
- Defects are thrown with `Effect.die(new Error("..."))` (`packages/core/test/lib/tool.ts:19`, `packages/ai/test/lib/response.ts:31`); string defects are rejected by `no-effect-die-string`.
- HTTP server maps domain errors to tagged JSON responses, e.g. `{ _tag: "LocationNotFoundError", location, message }` (`packages/server/test/fetch.test.ts:49-53`).
- Avoid `try`/`catch` in product code (`AGENTS.md`); Effect catches are preferred (`Effect.catch*`), with simplification rules enforcing catch+fail/succeed collapsing.
- Non-Effect code (CLI/TUI/UI/client) uses ordinary async functions and explicit checks; `packages/cli/test/fixture/environment.ts`, `packages/cli/test/env.test.ts` show synchronous result handling.
- In tests, expected failures are asserted via `Effect.flip` (`packages/core/test/fixture/provider-failure.ts:18`), `Exit.isFailure(exit)` (`packages/cli/test/flag.test.ts:65`), or `await expect(...).rejects.toThrow(...)` (`packages/cli/test/service.test.ts:56`).

## Logging

**Framework:** Effect's `Effect.log*` (`Effect.logError`, `Effect.logWarning`, `Effect.logDebug`) with `Logger` from Effect.

**Patterns:**
- Log with structured metadata objects, not string interpolation: `Effect.logWarning("automation skipped: stored in an invalid state", { automationID: row.id, reason })` (`packages/core/src/automation.ts:443`), `Effect.logError("Event listener failed", { eventID, eventType, cause })` (`packages/core/src/bus.ts:557`), `Effect.logError("command execution failed", { command: input.name, error })` (`packages/core/src/command.ts:89`).
- Unrecoverable-but-expected background failures are logged with the cause and piped (`Effect.catchCause((cause) => Effect.logError("...", { cause }))`, `packages/core/src/automation.ts:1301-1309`).
- UI/TUI surfaces logs through providers (`packages/tui/src/context/log.tsx`, `LogProvider`/`LogSink` in `packages/tui/src/app.tsx:11`) and pass a `log` sink in tests (`packages/tui/test/fixture/app.ts:68`); avoid `console.log` in core domain code.
- CLI diagnostics use Effect `Logger` / sinks; `Effect.logError` is used in `packages/core/test/lib/effect.ts:42` to print `Cause.prettyErrors(exit.cause)` before rethrowing test exits.

## Comments

**When to Comment:**
- Explain non-obvious constraints, bug history, and "why": `// Before: onChange ran the highlighted option's undo after onSelect had committed it.` (`packages/ui/src/forms/select/machine.test.ts:34`), `// Bun's callback APIs expose short paths and can hang during recursive removal on Windows.` (`packages/core/test/fixture/tmpdir.ts:33`), `// Appended to the new repository's own config instead of running one git config process per key...` (`packages/core/test/fixture/git.ts:13-14`).
- Comment platform workarounds and timing/race reasons (`packages/core/test/fixture/tmpdir.ts:33`, `packages/tui/test/preload.ts:6-8`, `packages/tui/test/fixture/app.ts:95-96`).
- Do not comment obvious assignments or control flow (`AGENTS.md` Complex Logic).

**JSDoc/TSDoc:**
- `/** ... */` blocks describe exported helpers, contracts, and state machines: `packages/ui/src/forms/select/machine.ts:1-5`, `packages/core/test/lib/database.ts:34-44`, `packages/ai/AGENTS.md` notes, `packages/core/test/fixture/target-environment.ts:16-20`, `packages/ai/test/lib/model.ts:16-20`.
- JSDoc is written as prose explaining purpose and constraints, often multi-line; inline `//` comments are preferred for short single-line notes.

## Function Design

**Size:** Small focused functions; main export reads as happy path with supporting helpers placed below it (`AGENTS.md` Complex Logic; `packages/core/src/agent.ts:53-70` local helpers). Long orchestration lives in a named Effect service method (`Effect.fn("Automation.…")` in `packages/core/src/automation.ts`).

**Parameters:**
- Single options object with `readonly` fields for multiple related inputs (`packages/ai/test/lib/model.ts:21-32`, `packages/ai/test/recorded-test.ts:21-27`).
- Positional args for simple single-purpose helpers (`Flock.withLock(key, fn, options)`, `initGit(directory, ...args)` in `packages/core/test/fixture/git.ts:24`).
- Test helpers use `satisfies` for message/table types instead of widening casts (`packages/core/test/util/flock.test.ts:58`, `:84`).

**Return Values:**
- Explicit typed interfaces for exported service contracts (`Interface` in `packages/core/src/*.ts`).
- Sync functions return plain values; effectful work returns `Effect.Effect<A, E, R>`.
- Test helpers return `Effect` or async functions with `await using` disposables (`packages/core/test/lib/clock.ts:24`, `packages/core/test/fixture/tmpdir.ts:8-16`).
- Avoid returning `Effect` from helpers that do no effectful work (`AGENTS.md` Complex Logic).
- Discriminated-union results for UI state transitions: `{ readonly state; readonly effects }` (`packages/ui/src/forms/select/machine.ts:24-27`).

## Module Design

**Exports:**
- Core/schema/plugin modules begin with a self namespace export: `export * as Automation from "./automation.js"`; consumers import the namespace and call members (`Automation.…`) or re-export canonical values (`packages/schema/AGENTS.md` Module Shape; `packages/core/src/flag.ts:1`).
- Service modules export `Interface`, `Service`, `layer`, `node` (`makeLocationNode`/`makeGlobalNode`), and optionally `testLayer` (`packages/core/src/flag.ts:16-83`). `packages/core/src/agent.ts:115` exports `node = makeLocationNode(...)`; `packages/core/src/app.ts:26-31` exports `layer`, `configured`, `node`.
- Config modules under `packages/core/src/config` follow a self-export at the top: `export * as ConfigAgent from "./agent.js"` (`AGENTS.md` Style Guide).
- Schema modules export canonical values + matching type aliases; public `Schema.Struct` records use same-name interface (`Info`) and `optional(...)` helper.
- Server modules export a namespace (`export * as ServerFetch from "./fetch"`) and `Layer`/`Context.Service` composition (`packages/server/src/fetch.ts:1`).
- UI modules export named components/props/types and machine functions (`export function AnimatedNumber`, `export type AppIconProps`, `export function transitionSelectHighlight`).

**Barrel Files:**
- No generic re-export barrels for packages; `packages/core` and `packages/server` use `"exports": { "./*": "./src/*.ts" }` for direct source subpaths (`packages/core/package.json:32-35`).
- `packages/schema` has a root barrel (`src/index.ts`) for canonical current domain contracts; specialized event/manifest/infrastructure/V1 modules use direct entrypoints (`packages/schema/AGENTS.md`).
- `packages/client` has generated folders (`src/generated`, `src/generated-effect`) excluded from Prettier/oxlint; never edit generated files directly (`AGENTS.md`, `.prettierignore`, `.oxlintrc.json`).
- Package-local `exports` maps in `packages/ui/package.json:35-107` list each public component/subpath explicitly; new UI components must add an entry there.

**Package boundaries (`AGENTS.md`):**
- Runtime dependency direction: Schema → Core and Protocol → Server. Client runtime may depend on Schema and Protocol but never Core or Server; `sdk` composes Client, Core, and Server.
- `packages/ai` and `packages/ai-rs` stay in sync at all times (`packages/ai/AGENTS.md`).
- `packages/desktop` (Rust/Rune) has its own Cargo workspace, `AGENTS.md`, `ARCHITECTURE.md`, and guardrails; run Cargo/scripts from `packages/desktop` only.

**Generated / checked files:**
- Do not hand-edit: `packages/client/src/generated*`, `packages/core/src/provider-packages.generated.ts`, `packages/ai/src/providers.ts` entry files (generated by `bun script/providers.ts`), `packages/protocol` generated OpenAPI (`bun run check:generated`), `sst-env.d.ts` (`.gitignore`/`.prettierignore`).
- After public Protocol/Server `HttpApi` changes run `bun run generate` from `packages/client`; never edit generated client files.

---

*Convention analysis: 2026-12-26*
