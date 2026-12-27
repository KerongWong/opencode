---
last_mapped_commit: c354bbb1ab761ae6ed44335fa3ae4ae626750388
last_mapped_at: 2026-12-26
---
# Technology Stack

**Analysis Date:** 2026-12-26

## Languages

**Primary:**
- TypeScript (`typescript` 6.0.2 alias; `@typescript/native` 7.1.0-beta for `tsc`) — All workspace packages in `packages/*`, `packages/plugins/*`, `packages/data/*`, and `services/*`; ~5,260 `.ts`/`.tsx` files. TS project config extends `@tsconfig/bun` at root (`tsconfig.json`), with `@tsconfig/node22` in Node/Workers packages.
- Rust (edition 2024, toolchain pinned to 1.99.1 via `rust-toolchain.toml`) — ~4,100 `.rs` files across `packages/desktop`, `packages/cli-rs`, `packages/ai-rs`, and `packages/process-daemon`.

**Secondary:**
- JavaScript / Psychoscript — Built-in desktop GUI plugins in `packages/desktop/plugins/*` are CommonJS Psychoscript modules; Code Mode runs Psychoscript (`psychoscript` 0.21.0, and Rust git-pinned `psychoscript`/`psychoscript-std` in `packages/cli-rs`).
- SQL — SQLite migrations and schema (`packages/core/src/database`, `packages/update/migrations/*.sql`); MySQL/PlanetScale via Drizzle in `packages/data/core`; D1 SQL in `services/update`.
- Nix — `flake.nix`, `flake.lock`, `nix/opencode.nix`, `nix/desktop.nix`, `nix/node_modules.nix`.
- Shell / PowerShell — `install`, `packages/cli/Dockerfile`, `.github/release/*.sh`, `.github/workflows/*.yml`, `packages/desktop/scripts/*.sh|*.ps1`, `services/site/script/*.ts`.
- CSS — Tailwind CSS 4.1.11 (`@tailwindcss/vite`, `tailwindcss`), component CSS in `packages/ui/src`, site/data styles.
- WebAssembly — Rust `wasm32-unknown-unknown` + WebGPU browser build (`packages/desktop/apps/web`), `packages/desktop/tools/terminal-wasm`, wasm packages on the site (`@resvg/resvg-wasm`).

## Runtime

**Environment:**
- Bun 1.4.4 — Primary runtime, package manager, test runner, bundler, and compiled binary builder. Declared in root `package.json` (`"packageManager": "bun@1.4.4"`); `bunfig.toml` enforces exact installs and the `do-not-run-tests-from-root` guard.
- Node.js 24 — CI runtime (`actions/setup-node` 24 in `.github/actions/setup-bun/action.yml` and workflows); `services/site` and `packages/data/*` declare `"engines": { "node": ">=24" }`. The CLI has a Node-compatible build path (`packages/cli/script/build-node.ts`, `NODE_VERSION = "26.4.0"`).
- Rust 1.99.1 — Pinned in `packages/desktop/rust-toolchain.toml`, `packages/cli-rs/rust-toolchain.toml`, `packages/ai-rs/rust-toolchain.toml`; declared MSRVs: `process-daemon` 1.90, `ai-rs` 1.88. `cli-rs` uses `profile = "minimal"` with `clippy`, `rustfmt`, `rust-src` components.
- Cloudflare Workers / workerd — Runtime target for `services/*`, selected through the `workerd` package condition in `packages/core/src/database`, `pty`, `filesystem`, `image`, and WebSocket/client-TLS modules. Compatibility flags include `nodejs_compat`; `wrangler` 4.110.0 and `cf` 1.0.0-beta.12.
- `wasm32` + WebGPU — `opencode-web` (`packages/desktop/apps/web`) renders the Rune UI in the browser; `packages/desktop/tools/terminal-wasm` builds a Ghostty VT engine for web.
- Supported OS targets: macOS (arm64/x64), Windows (x64/arm64), Linux (x64/arm64, glibc and musl), plus browser wasm32.

**Package Manager:**
- Bun workspaces (`packages/*`, `packages/plugins/*`, `services/*`, `packages/data/*`) with shared `catalog` versions and `overrides` in root `package.json`.
- Lockfiles: `bun.lock` (Bun); `Cargo.lock` in each Rust workspace (`packages/desktop`, `packages/cli-rs`, `packages/ai-rs`, `packages/process-daemon`). No pnpm/yarn lockfile.
- `bunfig.toml`: `exact = true`, `minimumReleaseAge = 259200` (3-day release age with a long explicit exclude list for OpenCode/partner packages), and `[test] root = "./do-not-run-tests-from-root"`.
- 16 patched dependencies in `patches/` (AI SDK providers, `vite@8.2.4`, `@modelcontextprotocol/client`, `solid-js`, `@kobalte/core`, `bun-pty`, `pacote`, `@npmcli/agent`, etc.). `trustedDependencies`: `esbuild`, `node-pty`, `protobufjs`.
- Pinned CI/release CLIs live under `.github/release/{cf,wrangler}` (npm lockfiles) rather than the root workspace.

## Frameworks

**Core:**
- Effect 4.1.0 — Central runtime, Schema, HTTP, CLI, SQL, and service abstraction across `packages/core`, `packages/server`, `packages/protocol`, `packages/schema`, `packages/client`, `packages/plugin`, `packages/ai`, `packages/cli`, `packages/tui`, `packages/sdk`, and services (~1,966 TS files import `effect`). Platform adapters: `@effect/platform-node`, `@effect/platform-node-shared`, `@effect/sql-sqlite-bun`, `@effect/sql-sqlite-node`.
- SolidJS 1.9.17 + `@solidjs/start` 2.1.0 + `@solidjs/router` 1.0.0 + Vite 7.3.7/8.2.4 + Nitro 3.0.260903-beta — `packages/ui`, `packages/tui` (via OpenTUI Solid), `services/site`, `services/data`, `packages/data/app`.
- OpenTUI 0.9.18 (`@opentui/core`, `@opentui/keymap`, `@opentui/solid`; Rust crate `opentui = "=0.9.18"`) — Terminal UI in `packages/cli`, `packages/tui`, `packages/theme`, `packages/plugin`, `packages/latex`, `packages/merman`, `packages/simulation`, and `packages/cli-rs`.
- Rune (custom Rust UI framework; git `https://github.com/anomalyco/rune` pinned to rev `591bc516d500b169855c176a50eab40f38c11dec`) — `packages/desktop` native desktop app, `apps/web` wasm32 browser app, and feature/crate layers.
- Drizzle ORM 1.0.0-rc.5 + Drizzle Kit — SQLite in `packages/core` (schema globs `*.sql.ts`) and MySQL/PlanetScale in `packages/data/core` / `services/data` (`@planetscale/database` 1.19.0).
- Hono 4.13.13 — `services/legacy` HTTP worker.
- MCP SDK `@modelcontextprotocol/client|core|server` 2.4.0 — stdio, Streamable HTTP/SSE, WebSocket, Unix socket transports in `packages/core/src/mcp`.
- Agent Client Protocol — `@agentclientprotocol/sdk` 1.6.0 in `packages/cli/src/acp/*` (`opencode acp`).
- Code Mode — `@opencode/codemode` 2.6.7 on `psychoscript` 0.21.0 and `acorn` 8.15.0.
- AI SDK compatibility — `@ai-sdk/provider` 3.0.19; optional `@anthropic-ai/claude-agent-sdk` 0.3.301 peer; `gitlab-ai-provider` 6.25.1.
- Site text-mode app — `@textjs/*` 1.6.1 (`services/site/textjs`).

**Testing:**
- Bun test (`bun:test`) — default runner across TS packages, with package-local `bunfig.toml` preloads (e.g. `packages/core/bunfig.toml`, `packages/cli/bunfig.toml`, `packages/tui/bunfig.toml`). `packages/core/script/test.ts` shards tests with isolated HOME/XDG dirs and cleans credentials.
- Property/model-based testing — `fast-check` 4.9.0, `@anomaly/tear` 0.3.1 (`.tear.ts` model tests and `@anomaly/tear/pbt` property tests), `tear-pbt` git dependency in `packages/ai-rs`.
- Worker/edge testing — `miniflare` 4.20260708.1 (core tests, site checks) and a 5.x alpha in site devDependencies; `@opencode/http-recorder` for HTTP/WebSocket cassette record/replay; provider cassettes under `packages/ai/test/fixtures/recordings`.
- Browser tooling — `playwright-core` 1.59.1 used by site scripts (`services/site/script/ai-hero-stills.ts`, `og-stills.ts`, checks); `@playwright/test` 1.60.0 in root catalog.
- Performance — `@hona/strobe` 0.44.1 benchmark harness in `packages/ui/perf`, `packages/core/perf`, `services/site/perf`, and desktop pre-release perf.
- Rust — `cargo test` for `cli-rs` (including parity/fixture suites) and `ai-rs` (examples + `tear-pbt`); fuzz targets under `packages/ai-rs/fuzz` (`cargo-fuzz`). `packages/desktop` intentionally has no automated tests; verification is via `packages/desktop/scripts/guardrails.sh|.ps1` and builds/stories.

**Build/Dev:**
- Turborepo 2.10.2 (`turbo.json`) — tasks `typecheck`, `typecheck:tsc`, `build`, `test`, `test:tear`, and synthetic `transit`; `globalEnv` includes `CI` and `OPENCODE_DISABLE_SHARE`.
- Lint/format — `oxlint` 1.93.0 with custom JS plugins (`script/oxlint/anti-slop`, `anti-slop/effect`), `ast-grep` (`@ast-grep/cli` 0.44.0, rules in `script/ast-grep`), Prettier 3.6.2 (`semi: false`, `printWidth: 120`), Husky 9.1.7.
- Type checking — Local `bun check` (package scripts) and CI `typecheck:tsc` using the official native TypeScript 7.1 compiler (`@typescript/native`).
- Bundling/compilation — Vite 7.3.7/8.2.4 with `vite-plugin-solid`; Bun bundler + `Bun.build` compile targets in `packages/cli/script/build.ts` (12 platform targets, baseline/AVX2, musl; web UI app archive) and `build-node.ts` (Node SEA). Desktop builds with Cargo profiles (`dev`, `dev-fast`, `release` fat LTO, `release-quick`, `release-thin`, `perf`, PGO profile) plus `--features` toggles.
- Cloudflare deploy tooling — `cf` 1.0.0-beta.12 (`cf/config`, `cf deploy --prebuilt`) for `services/site`, `services/data`, `services/legacy`; Wrangler 4.110.0 for `services/files`, `services/update`; pinned target manifests in `.github/release/targets/`.
- Nix / Docker — `flake.nix` devShell and `opencode`/`opencode-desktop` derivations; `packages/cli/Dockerfile` multi-stage Alpine image built from static musl outputs.
- Code generation (committed) — `bun run --cwd packages/client generate` (TS clients + Rust `packages/cli-rs` API/types/flags/plugin operations), `packages/protocol` OpenAPI + API skill, `packages/ai` provider exports and models.dev catalog, `packages/core` `provider-packages.generated.ts`, `packages/theme` schema, `packages/cli` config schema.

## Key Dependencies

**Critical:**
- `effect` 4.1.0 and workspace packages `@opencode/schema`, `@opencode/protocol`, `@opencode/client`, `@opencode/server`, `@opencode/core`, `@opencode/ai`, `@opencode/plugin`, `@opencode/codemode`, `@opencode/sdk`, `@opencode/util`, `@opencode/tui`, `@opencode/ui`, `@opencode/cli`.
- AI stack — `@opencode/ai` (Promise + Effect APIs, 38 providers, protocols in `packages/ai/src/protocols`), `opencode-ai` Rust crate (`packages/ai-rs`, same catalogs/cassettes), `@aws-sdk/credential-providers` 3.1057.0, `aws4fetch` 1.0.20, `google-auth-library` 10.9.1, `@standard-schema/spec` 1.1.0, `@smithy/eventstream-codec` 4.2.14.
- UI stack — `solid-js`, `@opentui/core|keymap|solid`, `@kobalte/core` 0.13.13, `@kitlangton/solid-motion` 0.2.2, `@pierre/diffs` 1.6.1, `@pierre/highlights` 0.2.0, `tailwindcss` 4.1.11, `fuzzysort` 3.1.0, `katex` 0.18.11, `marked` 18.0.11, `shiki` 4.4.3, `solid-list` 0.3.0, `solid-sonner` 0.3.1.
- Storage/DB — `drizzle-orm` + `drizzle-kit`, `@planetscale/database` 1.19.0, `rusqlite` 0.41 (desktop), SQLite through `@effect/sql-sqlite-bun`/`-node` and runtime-specific `bun:sqlite`/Node SQLite adapters (`packages/core/src/database/sqlite.*.ts`).
- Rust runtime — `tokio` 1.53, `reqwest` 0.13, `ureq` 3.4, `rustls` 0.23 + `ring` 0.17, `tokio-tungstenite` 0.30, `tungstenite` 0.28, `serde`/`serde_json`, `polling` 3.11, `crossbeam-channel` 0.5, `portable-pty` 0.9 (`packages/process-daemon`), `nix` 0.28 / `windows-sys` 0.61, `cef = "=158.1.0"` (browser engine), `vello` 0.11 (office engine), `tree-sitter-*` grammar crates (cli-rs), `libghostty-vt` (desktop terminal and `process-daemon`).

**Infrastructure:**
- MCP/auth — `@modelcontextprotocol/client|core|server` 2.4.0, `jose` 6.0.11, `@octokit/rest` 22.0.0, `@octokit/auth-app` 8.0.1.
- Networking/tunnel — `ws` 8.21.0, `undici` 8.12.3, `http-proxy-agent` 7.0.2, `https-proxy-agent` 7.0.6, `@opentunnel/client` 0.6.2.
- Local tooling/native — `@lydell/node-pty` 1.2.0-beta.12, `bun-pty` 0.4.11, `@opencode/pty` 0.6.1, `@parcel/watcher` 2.5.1, `@ff-labs/fff-bun|node` 0.10.5, `@silvia-odwyer/photon-node` 0.3.4, `web-tree-sitter` 0.25.10, `diff` 8.0.4, `jsonc-parser` 3.3.1, `immer` 11.1.4, `gray-matter` 4.0.3, `zod` 4.6.7, `remeda` 2.26.0, `luxon` 3.6.1, `semver` 7.7.4.
- CLI — `@clack/core|prompts` 1.0.0-alpha.1, `@agentclientprotocol/sdk` 1.6.0, `picocolors` 1.1.1.
- Site/data — `nitro`, `@solidjs/start`, `three` 0.180.0, `react` 19.3.1, `satori` 0.63.2, `sharp` 0.34.5, `pagefind` 1.5.2, `@ibm/plex` 6.4.1, `@resvg/resvg-wasm` 2.6.2, `d3-scale` 4.0.2, `i18n-iso-countries` 7.14.0.
- Git-sourced Rune crates are pinned by exact rev across `packages/desktop/Cargo.toml`; `office-engine` patches `yrs` to `openooxml/y-crdt` rev `e785c006...`.

## Configuration

**Environment:**
- App configuration: `opencode.json` / `opencode.jsonc` (JSONC, env substitution). Precedence/locations: managed policy (macOS MDM `ai.opencode.managed` plist; Windows `HKLM\SOFTWARE\Policies\opencode` `Config`), system dir (`/Library/Application Support/opencode`, `/etc/opencode`, `C:\ProgramData\opencode`), global `$XDG_CONFIG_HOME/opencode` or `~/.config/opencode`, project dirs (`.claude`, `.agents`, `.opencode`, `opencode.json(c)`), project overlay `~/.config/opencode/project/<project-id>/`. Discovery is in `packages/core/src/config/discovery.ts`; config schema in `packages/schema/src/config.ts`.
- Common env vars (full list can be searched with `rg 'OPENCODE_[A-Z0-9_]+'`): `OPENCODE_CONFIG`, `OPENCODE_CONFIG_CONTENT`, `OPENCODE_CONFIG_DIR`, `OPENCODE_DB`, `OPENCODE_MODELS_URL`, `OPENCODE_MODELS_PATH`, `OPENCODE_DISABLE_MODELS_FETCH`, `OPENCODE_DISABLE_AUTOUPDATE`, `OPENCODE_FLAGS`, `OPENCODE_API_KEY`, `OPENCODE_PASSWORD` / `OPENCODE_SERVER_PASSWORD`, `OPENCODE_SERVER_USERNAME`, `OPENCODE_PORT`, `OPENCODE_CLIENT`, `OPENCODE_TUI_CHANNEL`, `OPENCODE_WEB_DIR`, `OPENCODE_VERSION`, `OPENCODE_CHANNEL`, `OPENCODE_ARTIFACT`, `OPENCODE_CLAUDE_PATH`, `OPENCODE_DISABLE_CLAUDE_CODE*`, `OPENCODE_GIT_BASH_PATH`, `OPENCODE_PTY_BIN`, `OPENCODE_SSH_ASKPASS_PORT/TOKEN`, `OPENCODE_TEST_HOME`, `OPENCODE_RUNE_*`, `OPENCODE_RS_REQUIRE_TS`, `OPENCODE_ZIG_CPU`.
- CLI merges `NO_PROXY`/`no_proxy` with `127.0.0.1,localhost,::1` (`packages/cli/src/index.ts`). No root `.env` file is present; `.gitleaksignore` exists for secret scanning exemptions.
- Desktop build-time env: `OPENCODE_RUNE_BUILD_CHANNEL`, `OPENCODE_RUNE_BUNDLE_ASSETS`, `OPENCODE_RUNE_BUNDLE_I18N`, `OPENCODE_RUNE_UPDATE_FEED` / `OPENCODE_RUNE_RELEASE_URL`, `OPENCODE_RUNE_ALLOW_HARNESS_UPDATES`, `OPENCODE_RUNE_MAX_GLIBC`, `OPENCODE_RUNE_PGO_USE`, `OPENCODE_RUNE_PGO_PROFILE` (see `packages/desktop` docs/scripts).

**Build:**
- Root manifests/config: `package.json` (version `2.6.7`, workspaces/catalog/overrides/patches), `bunfig.toml`, `bun.lock`, `turbo.json`, `tsconfig.json`, `.oxlintrc.json`, `.prettierignore`, `.editorconfig`, `.gitattributes`, `.gitignore`, `.gitleaksignore`.
- Per-package TypeScript configs (`tsconfig.json`, `tsconfig.build.json`, `tsconfig.tests.json`, `tsconfig.dist.json`), package `bunfig.toml` preloads, and `packages/core/drizzle.config.ts` (SQLite migrations: `packages/core/migration`).
- Service deploy configs: `services/site/cloudflare.config.ts`, `services/data/{cloudflare,og,sync}.config.ts`, `services/legacy/cloudflare.config.ts`, `services/update/wrangler.jsonc`, `services/files/wrangler.jsonc`; pinned deploy targets in `.github/release/targets/`.
- Desktop workspace: `packages/desktop/Cargo.toml` (workspace members + profile/lints), `apps/{desktop,web,installer,desktop-thin,desktop-library,browser-engine,office-engine}`, `crates/*`, `features/*`, `plugins/*`, guardrail scripts under `packages/desktop/scripts/`.
- Tooling config: `flake.nix`, `nix/*.nix`, `packages/cli/Dockerfile`, `packages/cli-rs/{deny.toml,clippy.toml,rustfmt.toml,deps-allow.txt}`, `services/site/strobe.json`, `packages/core/schema.json`.

## Platform Requirements

**Development:**
- Bun 1.4.4; Node.js 24 (CI and site/data); Git; Python 3 + setuptools for native install scripts; Rust 1.99.1 with `rustfmt`, `clippy` (`rust-src` for cli-rs cross-target std); platform C/C++ toolchain (e.g. `pkg-config`, `openssl` via Nix devShell at `flake.nix`).
- Desktop extra: CEF 158.1.0 sidecar build (`packages/desktop/apps/browser-engine`), Vello/wgpu office engine (`packages/desktop/apps/office-engine`), Ghostty source checkout for VT bindings (`process-daemon` `build.rs`); macOS/Windows/Linux toolchain with linker support.
- Test environment isolation: `packages/core/script/test.ts` sets `OPENCODE_TEST_HOME` and XDG dirs per process; tests must run from package dirs (root test guard in `bunfig.toml`).

**Production:**
- CLI: Bun-compiled standalone binaries for `linux` (x64/arm64, glibc/musl, baseline/AVX2), `darwin` (arm64/x64), `win32` (x64/arm64); distributed via npm `@opencode/cli`, `https://opencode.ai/v2/install`, Homebrew tap, AUR, WinGet, Nix, and Docker `ghcr.io/anomalyco/opencode`. Node build targets `linux/darwin/win32` (Node 26.4.0 SEA).
- Desktop: Rune native binaries packaged as `.dmg`, Windows installer/NSIS + WinGet, `.deb`/`.rpm`/`.AppImage`, plus the `opencode-web` wasm32 bundle; artifacts served from `https://opencode.ai/files/` R2 and metadata/update feeds from `https://opencode.ai/update`.
- Services: Cloudflare Workers (`cf` Build Output or Wrangler) on `dev` and `production` environments; D1 (`services/update`), R2 (`services/files`, data stats), Pipelines, Workflows, and Cloudflare Access; PlanetScale MySQL for `services/data`; Node >=24 engines for site/data tooling.
- Rust library/crate: `opencode-ai` publishes to crates.io (`packages/ai-rs`); `opencode-pty` package publishes from `packages/process-daemon` release workflow.

---

*Stack analysis: 2026-12-26*
