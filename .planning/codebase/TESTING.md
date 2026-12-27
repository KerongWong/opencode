---
last_mapped_commit: c354bbb1ab761ae6ed44335fa3ae4ae626750388
last_mapped_at: 2026-12-26
---
# Testing Patterns

**Analysis Date:** 2026-12-26

## Test Framework

**Runner:**
- `bun test` (Bun 1.4.4 pinned in root `package.json` `packageManager`), no Jest/Vitest.
- Root `bunfig.toml` blocks accidental root runs: `[test] root = "./do-not-run-tests-from-root"`; root `bun run test` prints "do not run tests from root" and exits 1.
- Per-package `bunfig.toml` sets test preloads/roots:
  - `packages/core/bunfig.toml`: `preload = ["./test/preload.ts"]` (isolates HOME/XDG/tmp, forces `OPENCODE_DB=:memory:`, removes `SHELL` on Windows, strips credential-leaking env vars; see `packages/core/test/preload.ts`).
  - `packages/cli/bunfig.toml`: `preload = ["@opentui/solid/preload"]`.
  - `packages/tui/bunfig.toml`: `preload = ["@opentui/solid/preload", "./test/preload.ts"]` (removes `OPENCODE_FLAGS`, patches `OptimizedBuffer.getRealCharBytes` for `OutputBusy`; `packages/tui/test/preload.ts`).
  - `packages/ui/bunfig.toml`: `preload = ["./test/solid-jsx.ts"]` (compiles TSX with Solid hyperscript runtime).
  - `packages/nav-menus/bunfig.toml`: `root = "./test"`, `preload = ["./test/happydom.ts"]` (registers happy-dom, stubs `Element.prototype.animate`).
  - `packages/locale/bunfig.toml`: `root = "./test"`.

**Assertion Library:**
- `bun:test` exports: `describe`, `test`, `it`, `expect`, `beforeAll`, `afterAll`, `afterEach`, `spyOn`, `mock`, `jest` (fake timers). Matchers used: `toEqual`, `toBe`, `toContain`, `toMatchObject`, `toHaveLength`, `toBeGreaterThan`, `toMatch`, `arrayContaining`, `objectContaining`, `toBeInstanceOf`.
- Effect tests use the repo's `it.effect` / `it.live` / `testEffect(layer)` wrappers around `test()` (`packages/core/test/lib/effect.ts`, `packages/ai/test/lib/effect.ts`).

**Run Commands:**
```bash
# from a package directory (never from repo root)
cd packages/core && bun run test               # bun run script/test.ts (sharded, isolated env, 30s timeout)
cd packages/ai && bun test --timeout 30000 --only-failures
cd packages/cli && bun test --timeout 30000 --only-failures --parallel=2 --no-isolate
cd packages/tui && bun test --timeout 30000 --only-failures --parallel=2 --no-isolate
cd packages/server && bun run test             # bun run ../core/script/test.ts
cd packages/sdk && bun run test                # bun run ../core/script/test.ts --timeout=5000
cd packages/ui && bun test src --only-failures
cd packages/codemode && bun test
cd packages/client && bun test --timeout 5000
cd packages/http-recorder && bun test --timeout 30000 --only-failures
# single test file (core)
cd packages/core && bun run script/test.ts test/util/flock.test.ts
cd packages/tui && bun test --timeout 30000 test/command-selection.test.tsx
# rerun / order checks (from unit-tests skill)
cd packages/<pkg> && bun test <file> --rerun-each 10
cd packages/<pkg> && bun test <file> --randomize
# model-based tests (tear, fixed seed budget; CI runs the same command via turbo)
cd packages/core && bun run test:tear           # tear test test/instructions/cache/prompt-cache.tear.ts --runs 25 --seed 1
# full CI-equivalent from repo root
bun turbo test --affected --concurrency=3
bun turbo test:tear --affected
```
- Core's `script/test.ts` (`packages/core/script/test.ts`) shards test files across up to 3 Bun processes (2 on Windows) when there are no positional args or `--coverage`/`--watch`/`--isolate`/`--reporter`/`--parallel`/`--shards` (those flags force a single process), each with an isolated HOME/XDG/TMPDIR and `--only-failures --timeout=30000`. It excludes `node_modules/` and `dist/`. `--coverage`, `--watch`, reporters, and `--shards` are forwarded.

**CI:**
- `.github/workflows/check-test.yml` runs `bun turbo test --affected --concurrency=3` on 4-vCPU Linux runners for PRs (Linux only); pushes/manual/nightly run Linux + Windows. `CI=true` is set in CI and passed through Turbo (`turbo.json` `globalPassThroughEnv`).
- CI also runs `bun run test:effect-simplification-rules`, `bun run lint:effect-simplifications`, `bun turbo test:tear --affected`, `packages/codemode` `bun run pack`, `bun turbo verify:package --filter=@opencode/sdk`, `bun run check:generated` in `packages/client` and `packages/protocol`, and build/CLI smoke scripts.
- Turbo `test` task (`turbo.json`) depends on `transit` (folds workspace dependency closure into hash) and has `outputs: []`. Every package with a `test` script runs automatically; a package with test files but no `test` script never runs in CI — add one and check `bun turbo test --dry=json` (`unit-tests` skill).
- Tests import workspace sources (packages export `./*` → `./src/*.ts`); they must not read a dependency's `dist`. Library build verification is a separate CI step.

## Test File Organization

**Location:**
- Mirrored `test/` trees for most packages: `packages/core/test/**`, `packages/ai/test/**`, `packages/server/test/**`, `packages/cli/test/**`, `packages/tui/test/**`, `packages/client/test/**`, `packages/util/test/**`, `packages/codemode/test/**`, `packages/http-recorder/test/**`, `packages/httpapi-codegen/test/**`, `packages/protocol/test/**`, `packages/schema/test/**`.
- Co-located tests next to source in `packages/ui/src/**/*.test.ts`, `packages/util/src/**/*.test.ts`, `packages/merman/src/**/*.test.ts`, `packages/latex/src/**/*.test.ts`, and some `packages/cli/src/**/*.test.ts`.
- Helper locations:
  - `test/fixture/` — runtime fixtures (tmpdir, env, git, servers, workers, sqlite, path gates).
  - `test/lib/` — domain test helpers and layer builders (`packages/core/test/lib/effect.ts`, `clock.ts`, `database.ts`, `tool.ts`, `eventually.ts`; `packages/ai/test/lib/model.ts`, `response.ts`, `effect.ts`).
  - `test/preload.ts` — package-level test preload (core, tui, ui).
  - `packages/ai/test/fixtures/recordings/` — shared HTTP cassettes (JSON, one per scenario; shared with `packages/ai-rs`).

**Naming:**
- `<subject>.test.ts` / `<subject>.test.tsx` (e.g. `packages/core/test/util/flock.test.ts`, `packages/tui/test/component/retry-provider.test.tsx`, `packages/ui/src/forms/select/machine.test.ts`).
- Variants: `.recorded.test.ts` replay cassettes, `.subprocess.test.ts` spawn real CLI subprocess, `.types.ts` compile-time contract tests, `.tear.ts` model-based tests, `.lab.tsx` UI lab states.
- TUI component tests live in `packages/tui/test/component/`, CLI TUI tests in `packages/tui/test/cli/tui/`, TUI fixtures in `packages/tui/test/fixture/`.
- Suite descriptions are dotted module names or short feature names: `describe("util.flock", ...)` (`packages/core/test/util/flock.test.ts:39`), `describe("select highlight preview", ...)` (`packages/ui/src/forms/select/machine.test.ts:32`), `describe("resource", ...)` (`packages/core/test/effect/observability.test.ts:17`).
- Test names are lowercase behavior sentences ("choosing the previewed option keeps its preview through the close", "enforces mutual exclusion under process contention", "only an already-painted running call starts a provider transition"). Bug-fix tests often start with a `// Before: ...` comment describing the regression.

**Structure:**
```
packages/core/test/
├── fixture/          # runtime fixtures (tmpdir.ts, git.ts, env.ts, global.ts, ...)
├── lib/              # layer/effect helpers (effect.ts, database.ts, clock.ts, ...)
├── preload.ts        # process isolation for every core test run
├── util/             # per-domain test files
├── effect/
├── config/
├── tool/
└── instructions/cache/prompt-cache.tear.ts

packages/tui/test/
├── fixture/          # app.ts (createAppFixture), frame.ts, tui-client.ts, fixture.ts, turn.ts
├── component/        # component .test.tsx
├── cli/tui/          # CLI TUI tests
└── preload.ts

packages/ai/test/
├── fixtures/recordings/   # JSON cassettes
├── lib/                   # effect.ts, model.ts, response.ts, sse.ts, http.ts, ...
├── provider/              # provider tests incl. *.recorded.test.ts
└── recorded-test.ts       # recordedTests() cassette test factory
```

## Test Structure

**Suite Organization:**

Non-Effect test (`packages/ui/src/forms/select/machine.test.ts`):
```ts
import { describe, expect,test } from "bun:test"
import { createSelectHighlightState, transitionSelectHighlight, type SelectHighlightEvent } from "./machine"

const highlight = (key: string): SelectHighlightEvent => ({ type: "highlight.changed", key, previewable: true })

describe("select highlight preview", () => {
  test("choosing the previewed option keeps its preview through the close", () => {
    // Before: onChange ran the highlighted option's undo after onSelect had committed it.
    const steps = run(createSelectHighlightState(false), OPEN, highlight("b"), select("b"), CLOSE)
    expect(steps[1]!.effects).toEqual([{ type: "preview.apply", key: "b" }])
    expect(steps.at(-1)!.state).toEqual({ status: "closed" })
  })
})
```

Effect test with `testEffect` layer (`packages/core/test/util/effect-flock.test.ts:48-70`):
```ts
const testGlobal = Global.layerWith({ ... })
const testLayer = LayerNode.compile(EffectFlock.node, { replacements: [Global.node.replace(testGlobal)] })

describe("util.effect-flock", () => {
  const it = testEffect(testLayer)

  it.live("acquire and release via scoped Effect", Effect.gen(function* () {
    const flock = yield* EffectFlock.Service
    ...
  }))
})
```

Effect test with `it.effect`/`it.live` from core (`packages/server/test/fetch.test.ts:23-65`):
```ts
import { it } from "../../core/test/lib/effect"

it.live("returns LocationNotFoundError for a missing folder and recovers once it exists", () =>
  Effect.gen(function* () {
    const config = yield* Effect.acquireDisposable(Effect.promise(() => tmpdir("opencode-directory-errors-")))
    const handler = yield* ServerFetch.make({ ...options, config: { directory: config.path } })
    ...
  }),
)
```

TUI component test with `ManualClock` (`packages/tui/test/component/retry-provider.test.tsx:9-49`):
```ts
async function fixture() {
  const clock = new ManualClock()
  const app = await createTestRenderer({ width: 60, height: 2, clock })
  app.renderer.pause()
  ...
  return { ...app, clock, renderOnce, step: async (millis) => { clock.setTime(clock.now() + millis); await renderOnce() },
    [Symbol.dispose]: () => { ... } }
}

test("only an already-painted running call starts a provider transition", async () => {
  using app = await fixture()
  ...
  expect(app.captureCharFrame().trim()).toBe('Web Search via Parallel "query"')
})
```

**Patterns:**
- Setup: use scoped fixtures (`await using tmp = await tmpdir(...)`) or `try/finally`; Effect acquisitions use `Effect.acquireDisposable` / `Effect.acquireRelease` / `Layer.unwrap(Effect.acquireRelease(...))`; renderers/app fixtures implement `[Symbol.asyncDispose]`.
- Teardown: destroy renderers, stop fixture servers, kill child processes, restore env/realtime, then remove the tmpdir last (`packages/tui/test/fixture/app.ts:86-94`, `packages/core/test/fixture/tmpdir.ts:33-43`). Windows open-handle removal retries `EBUSY` after `Bun.gc(true)` in `tmpdir.remove`.
- Assertions: direct `expect` on returned values/frames/spans; Effect failures via `Effect.flip`, `Exit.isFailure`, or `Error` instance checks; equality where possible (`expect(out.map(...)).toEqual(...)`), object shapes with `toMatchObject` / `objectContaining`.
- Table tests: `test.each([...])("parses $args", async (...) => { ... })` (`packages/cli/test/flag.test.ts:33-50`); `test.each(table)(name, fn, 30_000)` takes per-test timeout as third arg (`unit-tests` skill).
- State machines tested as pure transitions: `run(state, ...events)` collects transition states/effects and asserts effect arrays (`packages/ui/src/forms/select/machine.test.ts:22-39`).

## Mocking

**Framework:** `bun:test` (`spyOn`, `mock`, `jest` fake timers) plus Effect layer injection. There is no `vi`/`jest.mock`.

**Patterns:**

Effect dependency injection via layers (`packages/core/test/fixture/provider-failure.ts:7-36`):
```ts
export const httpFailure = (input: {...}) =>
  ai.generate(ai.request({ model: openaiCompatible({ baseURL: input.baseURL, apiKey: "test" }).model("test"), prompt: "Hi" }))
    .pipe(
      Effect.flip,
      Effect.provide(
        AI.layer.pipe(
          Layer.provide(
            Layer.succeed(HttpClient.HttpClient, HttpClient.make((request) =>
              Effect.succeed(HttpClientResponse.fromWeb(request, new Response(input.body, { status: input.status, headers: input.headers }))),
            )),
          ),
        ),
      ),
    )
```

Node replacement for tests (`packages/core/test/lib/tool.ts:26-38`):
```ts
export const toolNodeReplacements = (permission = permissionLayer()): LayerNode.Replacements => [
  Config.node.replace(Config.testLayer()),
  Image.node.replace(imagePassthrough),
  Permission.node.replace(permission),
]
```
- Node/layer replacement helpers: `LayerNode.compile(Service.node, { replacements: [...] })`, `Database.node.replace(layer)` (`packages/core/test/lib/database.ts:43-44`), `Global.layerWith({ ... })`, `Config.testLayer()`, `tempGlobalLayer` (`packages/core/test/fixture/global.ts`), `elsewhere()` for target environments (`packages/core/test/fixture/target-environment.ts`).
- `spyOn` is used sparingly at the boundary on SDK client objects or process streams, e.g. `spyOn(sdk.session, "get").mockResolvedValue(...)` (`packages/cli/test/session-target.test.ts:34-50`), `spyOn(sdk.event, "subscribe")` / `spyOn(process.stdout, "write")` (`packages/cli/test/run/noninteractive.test.ts:296-369`), `spyOn(performance, "now").mockReturnValue(...)` (`packages/ui/src/motion/core.test.ts:284`). Restore or scope these carefully (process stdout leaks across non-isolated files).
- Product timing seams instead of mocks: real options like `Flock.Options`, `connection.ts` `idleTimeout`/`flushInterval`, `timeoutMs` forwarded to worker payloads; hidden seam `withEnsureTiming` (`packages/client/src/service-timing.ts:31`, `packages/client/test/fixture/service-timing.ts`). Prefer real product options over test-only seams (`unit-tests` skill).

**What to Mock:**
- External HTTP/provider exchanges: replay recorded cassettes via `HttpRecorder` layers (`packages/ai/test/recorded-test.ts`), or provide an explicit `HttpClient.HttpClient` layer.
- SDK clients (stubbed methods via `spyOn`), process streams (`stdout`/`stderr`), clocks (`ManualClock`, Effect `TestClock`, `jest.useFakeTimers()` when nothing is injectable), and platform capabilities (e.g. `FileSystem.layerNoop` in `packages/tui/test/fixture/app.ts:83`).
- UI/TUI fetch handlers: in-process `createFetch` / `createEventStream` fixtures (`packages/tui/test/fixture/tui-client.ts`) or a `fetch` handler passed to `createAppFixture` (`packages/tui/test/command-selection.test.tsx:32-61`). Fixture servers bind `port: 0` and use `server.url`.

**What NOT to Mock:**
- Do not use `mock.module`: scripts run all suite files in one process without `--isolate`, so module mocks leak across files (`unit-tests` skill: `packages/cli/test/mini-config.test.ts:25` and `packages/core/test/plugin/provider-gitlab.test.ts:74` are known leaks; do not copy). In Effect packages provide dependencies through test layers; in non-Effect packages drive real modules and inject through existing parameters.
- Never add `--isolate` or bare `--parallel` (implies isolate, slows suites 3–4×); `--parallel=2 --no-isolate` is allowed in cli/tui scripts because it keeps the shared registry.
- No `globalThis.*` mocks as a first choice (`AGENTS.md` Testing); use only as a last resort.
- Do not mock the implementation under test or duplicate its logic in a fake.

## Fixtures and Factories

**Test Data:**

Temp dir fixture with async disposal (`packages/core/test/fixture/tmpdir.ts:8-16`):
```ts
export const tmpdir = async (prefix = "opencode-core-test-") => {
  const dir = await make(prefix)
  return {
    path: dir,
    [Symbol.asyncDispose]() { return remove(dir) },
  }
}
// usage
await using tmp = await tmpdir("flock-test-")
```
- Effect-scoped variants: `tmpdirScoped(prefix)` and `withTempDir(body)` (`packages/core/test/fixture/tmpdir.ts:18-29`).
- Git repos: `initGit(directory, ...args)` (one `git init` + appended `.git/config`), `initRepo`, `gitRemote`, `withRemote`, `commit`, `branch`, `git(cwd, ...args)` (`packages/core/test/fixture/git.ts`). Use these rather than per-file `git init`/`git config` copies; identity stays repo-local.
- Environment overrides: `withEnv(variables, () => effect)` for Effect tests and manual save/restore (or `afterEach`) for non-Effect tests (`packages/core/test/fixture/env.ts`, `packages/core/test/effect/observability.test.ts:10-15`).
- Database: `TestDatabase.client` / `TestDatabase.layer` / `TestDatabase.replacement` build each test DB from a serialized migrated in-memory template with production pragmas (`packages/core/test/lib/database.ts:12-44`); file/WAL/migration/lock tests use the real `Database.layer`.
- Clock helpers: `advance(condition)` (bounded by 15s real time), `drain`, `trackSleeps()` (`packages/core/test/lib/clock.ts`); `eventually`/`waitUntil` bounded by 10s real time (`packages/core/test/lib/eventually.ts`).
- AI model factory: `languageModel(...)` built through `Provider.make` (`packages/ai/test/lib/model.ts:21-45`); response helpers `generateResponse`, `protocolStream`, `responseOf`, `expectUsage` (`packages/ai/test/lib/response.ts`).
- TUI fixtures: `createAppFixture` (`packages/tui/test/fixture/app.ts`) provides started renderer, in-process `Bun.serve` on port 0, `kittyKeyboard: true`, `mockInput`, `events`, `config`, `[Symbol.asyncDispose]`; `waitForHighlightedFrame` (`packages/tui/test/fixture/frame.ts`); `TestTuiContexts` (`packages/tui/test/fixture/tui-environment.tsx`); `copyPlugin`/`tmpdir` (`packages/tui/test/fixture/fixture.ts`).
- CLI subprocess env: `isolatedEnv(root, overrides)` with shared `transpilerCache` and isolated HOME/XDG/DB (`packages/cli/test/fixture/environment.ts`).
- Server fixtures: `startServer` (`packages/server/test/fixture/server.ts`), `createFetch`/`createEventStream` route helpers (`packages/server/test/fixture/routes.ts`), interaction helpers (`packages/server/test/fixture/interactions.ts`).
- AI cassettes: `recordedTests({ prefix, provider, protocol, requires })` in `packages/ai/test/recorded-test.ts`; cases call `recorded.effect.with(name, { tags }, () => Effect.gen(...), timeout)` (`packages/ai/test/provider/zai.recorded.test.ts:13-35`). Replay is default; record with `CI` unset and `RECORD=true` plus provider API key (`packages/ai/AGENTS.md`); cassettes are shared with `packages/ai-rs` and must not be edited by hand.

**Location:**
- `packages/core/test/fixture/` and `packages/core/test/lib/` (described above).
- `packages/ai/test/lib/`, `packages/ai/test/fixtures/recordings/`.
- `packages/cli/test/fixture/` (`environment.ts`, `tmpdir.ts`); subprocess lifecycle helpers live in `packages/cli/test/service-lifecycle.test.ts` and `packages/cli/test/service.test.ts`.
- `packages/server/test/fixture/` (`server.ts`, `routes.ts`, `interactions.ts`, `worktree-plugin/`, etc.).
- `packages/tui/test/fixture/` (`app.ts`, `frame.ts`, `tui-client.ts`, `fixture.ts`, `turn.ts`, `media/`, `plugin/`).
- Individual packages define local `test/fixture` helpers as needed (`packages/client/test/fixture/service-timing.ts`, `packages/util/test/global.test.ts`, etc.).

## Coverage

**Requirements:** None enforced. No coverage configuration or threshold is defined; package `test` scripts do not pass `--coverage`. Core's `script/test.ts` accepts `--coverage` but forces a single process for it (`packages/core/script/test.ts:12`).

**View Coverage:**
```bash
cd packages/core && bun run script/test.ts --coverage
# or from a package: bun test --coverage
```
- CI instead relies on `bun turbo test --affected --concurrency=3`, plus `bun turbo test:tear` for model-based tests (`turbo.json`, `.github/workflows/check-test.yml`).

## Test Types

**Unit Tests:**
- Scope: pure functions, schemas, state machines, utilities, UI components. Examples: `packages/ui/src/forms/select/machine.test.ts`, `packages/core/test/util/flock.test.ts`, `packages/util/src/uuid.test.ts`, `packages/cli/test/flag.test.ts`.
- Approach: most suites run in-process without isolation; fixtures are scoped per test (`await using`, `afterEach`). TestClock drives Effect timers (`it.effect`); real platform work uses `it.live`.

**Integration Tests:**
- Scope: Effect services with real dependencies/layers (SQLite, filesystem, git, HTTP servers), server HTTP handlers, CLI services with isolated HOME, and AI provider cassette replay.
- Examples: `packages/server/test/fetch.test.ts` (in-process `ServerFetch.make` + real `Request`/`Response`), `packages/core/test/effect/observability.test.ts` (spawns a child process for import-time behavior), `packages/cli/test/service.test.ts` (in-process Effect tests + subprocess fixtures), `packages/ai/test/provider/*.recorded.test.ts`.
- Conformance suites: `packages/core/test/lib/environment-conformance.ts` and `artifact-conformance.ts` define shared cases for environment/artifact implementations.

**Recorded / Cassette Tests:**
- Scope: AI provider wire behavior; JSON cassettes in `packages/ai/test/fixtures/recordings/` replayed deterministically with no API keys; shared with `packages/ai-rs` tests. See `packages/ai/test/recorded-test.ts` and `packages/ai/AGENTS.md`.

**Subprocess Tests:**
- Scope: CLI exit codes, signals, stdio, port binding, service lifecycle, ACP sessions. Naming `.subprocess.test.ts` and `packages/cli/test/service.test.ts` / `service-lifecycle.test.ts`.
- Approach: minimize spawns (each `bun run src/index.ts` boot costs ~1.3s); use `isolatedEnv(root)` (`packages/cli/test/fixture/environment.ts`); keep one or two real subprocess tests per file; test timing logic in-process under `TestClock`; Windows cannot catch SIGTERM (assert per platform via `catchesSigterm` / `stopSignal` in `packages/client/test/fixture/service-fixture.ts`); avoid re-binding a stopped port (assert `expectNotListening`).

**TUI Tests:**
- Scope: `packages/tui` renderer/component tests and `packages/cli` TUI tests. `bun test --timeout 30000 --parallel=2 --no-isolate` (runs ~170 files in one process).
- Renderer modes (`tui-tests` skill): component logic via `testRender`/`createTestRenderer` without `start()`, then `renderOnce()` and assert `captureCharFrame()`; time-driven renderables with injected `ManualClock` + `renderer.pause()`; whole app with `createAppFixture` (started renderer, in-process `Bun.serve` port 0, `kittyKeyboard: true`, call `await setup.ready`); server behavior via `createFetch`/`createEventStream` fixtures.
- Wait on real signals, not frame budgets: poll `waitForFrame`/`waitFor` with focus in predicate, use `waitForHighlightedFrame` for markdown/code text; always pass `width`/`height`; cover narrow and wide widths; use `setup.mockInput` (`pressKey`, `typeText`, `pressEnter`, `pressEscape`, `pressArrow`, `pasteBracketedText`); clean up with `await using` and destroy renderer/server/tmpdir in order. Frame budget failures are a wrong wait, not a timeout problem; do not raise `maxPasses` or use `skipIf(win32)` to hide timing flakes.
- `TestTuiContexts` defaults `home`/`state` to fixed `/tmp/opencode/...`; pass `paths` from `tmpdir()` when providers persist to disk (`packages/tui/test/fixture/tui-environment.tsx`).

**Type-level Tests:**
- Scope: compile-time contracts, e.g. `packages/ai/test/promise-parity.types.ts`, `promise-surface.types.ts`, `provider-options/*.types.ts`, `packages/ai/test/error-reason.types.ts`; checked by `tsc`/`bun check` and CI scripts (`bun run script/promise-surface.ts`).

**Model-based Tests:**
- Scope: stateful concurrency/lifecycle/prompt-cache invariants using `@anomaly/tear`; `packages/core/test/instructions/cache/prompt-cache.tear.ts` with `prompt-cache.tear.ts` `test:tear` script (fixed seed, 25 runs), `test:tear:long` locally; README at `packages/core/test/instructions/cache/README.md`.

**E2E Tests:**
- Not detected in the TS packages (no Playwright specs or browser E2E suite found; `@playwright/test` appears only in root catalog, unused). `packages/desktop` (Rust/Rune) has no automated tests by policy; verify by running the app and `cd packages/desktop && pwsh scripts/guardrails.ps1` (or `scripts/guardrails.sh`), per `CONTRIBUTING.md` and `packages/desktop/AGENTS.md`.

## Common Patterns

**Async Testing:**
```ts
// Scoped async fixture (use after every test)
test("...", async () => {
  await using tmp = await tmpdir("flock-test-")
  // ...
  expect(hit).toBe(true)
})

// Effect test on TestClock (timer-driven code)
it.effect("...", () =>
  Effect.gen(function* () {
    yield* TestClock.adjust("500 millis")
    // ...
  }),
)

// Effect test with live platform behavior (fs, git, sockets, child processes)
it.live("...", () => Effect.gen(function* () { /* ... */ }))

// Non-Effect time-dependent code: fake timers with cleanup
beforeEach(() => jest.useFakeTimers())
afterEach(() => { jest.restoreAllMocks(); jest.useRealTimers() })
```
- In `it.effect`, fork with `Effect.forkChild({ startImmediately: true })` or await a `Deferred` and `Effect.yieldNow` before `TestClock.adjust`; use `TestClock.withLive(Effect.sleep(...))` for real I/O between virtual steps; use `it.live` whenever real processes, sockets, or file events drive Effect timeouts (`unit-tests` skill).
- Debounced streams/watchers: use `advance(condition)` / `drain` from `packages/core/test/lib/clock.ts` rather than `Bun.sleep`.
- Bounded real-time waits use wall-clock deadlines (`until` in `packages/cli/test/service-lifecycle.test.ts:267`, `eventually` in `packages/core/test/lib/eventually.ts`), not attempt-count loops or wall-clock speed assertions.
- Temporary test scripts: prefer `bun -e` with no committed file; delete any script created (`AGENTS.md` Testing).

**Error Testing:**
```ts
// Effect failure
const failure = yield* effect.pipe(Effect.flip)
expect(failure._tag).toBe("...")

// Rejected promise
await expect(run(ServiceConfig.set("disabled", "yes"))).rejects.toThrow("Disabled must be true or false")

// Exit-based CLI parsing
expect(Exit.isFailure(result.exit)).toBe(true)
```
- Assert child stderr before exit codes when diagnosing subprocess failures (`unit-tests` skill).
- For bugs, test the failure with realistic fixtures and comments naming the prior behavior; avoid over-mocking (`AGENTS.md` Testing; `packages/ui/src/forms/select/machine.test.ts`).

---

*Testing analysis: 2026-12-26*
