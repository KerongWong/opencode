---
last_mapped_commit: c354bbb1ab761ae6ed44335fa3ae4ae626750388
last_mapped_at: 2026-12-26
---
# External Integrations

**Analysis Date:** 2026-12-26

## APIs & External Services

**AI Model Providers (built into `@opencode/ai` / `opencode-ai`):**
- Provider modules in `packages/ai/src/providers/*.ts` and `packages/ai-rs/crates/opencode-ai/src/providers/*.rs` cover 38 providers: OpenAI, OpenAI-compatible, Anthropic, Anthropic-compatible, OpenCode, OpenRouter, Google, Google Vertex, Amazon Bedrock, Azure, Alibaba, Baseten, BytePlus, Cerebras, Cloudflare AI Gateway, Cloudflare Workers AI, Cohere, DeepInfra, DeepSeek, DigitalOcean, Fireworks, Groq, Meta, MiniMax, Mistral, Moonshot, TogetherAI, TypeSafe AI, Venice, Vercel AI Gateway, Volcengine, xAI, Z.AI, Z.AI Coding Plan, AssemblyAI, Cartesia, Deepgram, ElevenLabs.
  - Protocol implementations: `packages/ai/src/protocols/*.ts` (OpenAI Chat/Responses, Anthropic Messages, Gemini, Bedrock Converse/AWS EventStream, Open Responses, media providers, etc.); streaming over SSE, AWS event-stream, and WebSockets.
  - Auth: API keys per provider (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `OPENCODE_API_KEY`, etc., as listed in models.dev catalog and decoded in `packages/core/src/plugin/provider/*.ts`), `Secret` wrapper, plus provider-specific OAuth/ADC/env chains below.
  - Endpoints are provider defaults or `baseURL` overrides: `api.openai.com`, `api.anthropic.com`, `generativelanguage.googleapis.com`, `aiplatform.googleapis.com`, `bedrock-runtime.<region>.amazonaws.com`, `api.x.ai`, `api.mistral.ai`, `api.deepseek.com`, `api.groq.com`, `openrouter.ai`, `api.together.xyz`, `api.fireworks.ai`, `api.cerebras.ai`, `api.deepinfra.com`, `api.minimax.io`, `api.moonshot.ai`, `api.venice.ai`, `api.cohere.ai`, `inference.baseten.co`, `inference.do-ai.run`, `api.meta.ai`, etc.
- **OpenCode inference (`opencode` provider, `opencode-go`):**
  - `https://opencode.ai/inference/openai/v1`, `/inference/anthropic/v1`, `/inference/google/v1beta`, `/inference/xai/v1`, `/inference/minimax`, `/inference/byteplus/api/v3`, `/inference/systemone/v1` (`packages/ai/src/providers/opencode.ts`).
  - Auth: `OPENCODE_API_KEY`; Console account connections and free tier also resolve through the `opencode` integration (`packages/core/src/plugin/provider/opencode.ts`). `opencode-go` is an alias provider routed through Console settings.
- **Core provider integrations (`packages/core/src/plugin/provider/*.ts`):**
  - OpenAI / ChatGPT subscriptions — `https://api.openai.com`; Sign in with ChatGPT / Codex OAuth client registered dynamically at `https://auth.openai.com` (loopback PKCE, token sharing `chatgpt.tokens.use.direct`, revoke at `auth.openai.com/api/accounts/oauth/revoke`), Codex backend `https://chatgpt.com/backend-api/codex`; API key fallback.
  - GitHub Copilot — device OAuth (`clientID` in `github-copilot.ts`); `https://api.githubcopilot.com` (enterprise `https://copilot-api.<domain>`), user endpoint `https://api.github.com/copilot_internal/user`; token refresh.
  - GitLab — OAuth PKCE loopback `http://127.0.0.1:8080/callback` on `gitlab.com` or self-managed (`GITLAB_INSTANCE_URL`); bundled client ID; `gitlab-ai-provider` model discovery; `GITLAB_TOKEN`/`OPENCODE_GITLAB_AUTH_CLIENT_ID` env support.
  - Google — Google API key; Google AI plan OAuth with DPoP (`https://ai.dev/ultra`, `oauth2.googleapis.com/token|revoke`, `generativelanguage.googleapis.com/v1beta`); Google Vertex ADC (`gcloud` config/ADC files, `GOOGLE_VERTEX_PROJECT`, `GOOGLE_VERTEX_LOCATION`, `aiplatform.googleapis.com`).
  - xAI — device/browser OAuth at `https://auth.x.ai/oauth2` (SuperGrok) plus API key (`api.x.ai`).
  - Amazon Bedrock — AWS profiles from `~/.aws/config` + `~/.aws/credentials` or env (`AWS_PROFILE`, `AWS_ACCESS_KEY_ID`, `AWS_WEB_IDENTITY_TOKEN_FILE`, container credentials, `AWS_BEARER_TOKEN_BEDROCK`); SigV4 via `aws4fetch` and `@aws-sdk/credential-providers`.
  - Azure — `cognitiveservices.azure.com`, `ai.azure.com`, `management.azure.com`; API key/OAuth/Entra credentials.
  - Gateways/local runtimes — OpenRouter, Poe (`api.poe.com`), Portkey (`api.portkey.ai`), LiteLLM OAuth (`oauth/litellm.ts`), Bifrost, Kong, LLMGateway (`api.llmgateway.io`), Kilo (`api.kilo.ai`), Zenmux (`zenmux.ai`), Cerebras (`api.cerebras.ai`), NVIDIA (`integrate.api.nvidia.com`), Cloudflare AI Gateway/Workers AI, Databricks, DigitalOcean (`api.digitalocean.com`), Snowflake Cortex, SAP AI Core, Modal, Neon, Baseten, vLLM, Ollama, LM Studio, local.
  - Claude Agent — official Claude Agent SDK (`@anthropic-ai/claude-agent-sdk` 0.3.301 optional peer) and local `claude` binary (`OPENCODE_CLAUDE_PATH`, rotates `CLAUDE_CONFIG_DIR` account directories); `packages/core/src/plugin/provider/claude-agent/*`.
- **Models catalog:**
  - Default v2 catalog source: `https://models.opencode.ai` (`packages/core/src/models-dev.ts`, `defaultSource`); legacy v1 `/api.json` accepted via `OPENCODE_MODELS_PATH` / `OPENCODE_MODELS_URL` (`packages/core/src/models-dev/v1.ts`). Bundled snapshot committed at `packages/core/src/models-dev/snapshot.txt`; provider JSON catalogs at `packages/ai/src/providers/catalog/{anthropic,openai,opencode}.json`; `bun run --cwd packages/ai catalog` generates both TS and Rust catalogs from `models.dev`.

**Web Search Providers (`packages/core/src/plugin/websearch/*`):**
- Exa — `https://mcp.exa.ai/mcp`, `EXA_API_KEY`
- Firecrawl — `https://mcp.firecrawl.dev/v2/mcp`, `FIRECRAWL_API_KEY`
- Parallel — `https://search.parallel.ai/mcp`, `PARALLEL_API_KEY`
- Perplexity — `https://api.perplexity.ai/search`, `PERPLEXITY_API_KEY`
- Tavily — `https://api.tavily.com/search`, `TAVILY_API_KEY`
- TinyFish — `https://agent.tinyfish.ai/mcp`, `TINYFISH_API_KEY`
- MCP-backed search and Claude Agent web search are also registered; selection via `websearch.provider` (`random` or provider ID) in `packages/schema/src/config/websearch.ts`.

**OpenCode Console:**
- Base URL `https://opencode.ai/console` (`packages/core/src/console-access.ts`; retired `console.opencode.ai` rewritten to the default).
- Auth: device OAuth flow (`clientID: "opencode-cli"`) — `/auth/device/*` polling, `/auth/device/token`, `/auth/oauth/revoke`; stores OAuth credential with org ID header `x-org-id`; SSO-required responses carry a Console URL.
- Features: `/api/v2/config`, `/api/v2/instructions`, `/api/v2/skills` (workspace config, instructions, skills); artifacts API (`POST /api/artifacts/prepare`, `PUT /api/artifacts/blobs/<sha256>`, `PUT /api/artifacts/<slug>`); event watches over WebSocket (lease reconnects, `x-opencode-event-watches` config header) with SSE/poll fallback. Files: `packages/core/src/plugin/provider/{opencode,opencode-watches,opencode-artifacts}.ts`, `packages/core/src/console-access.ts`.
- Site funnel analytics loads the Console tracker from `/console/funnel/v1.js` (`services/site/src/lib/funnel.ts`); site/legacy URLs redirect to Console pages (`services/site/src/lib/legacy.ts`, `services/site/src/lib/console-api.ts`).

**GitHub, GitLab & Source Control:**
- Git/GitLab VCS integration in `packages/core/src/plugin/vcs/{git,hg}.ts`, `packages/core/src/vcs/*`; GitHub clone base URL override `OPENCODE_REPO_CLONE_GITHUB_BASE_URL`.
- Legacy GitHub App token exchange Worker: `POST https://api.opencode.ai/exchange_github_app_token` (`services/legacy/src/api.ts`) verifies GitHub Actions OIDC JWTs from `https://token.actions.githubusercontent.com/.well-known/jwks` against `aud = opencode-github-action`, then uses `@octokit/auth-app` + `@octokit/rest` with `GITHUB_APP_ID` and `GITHUB_APP_PRIVATE_KEY`; App install URL `https://github.com/apps/opencode-agent`.
- Site GitHub API: unauthenticated `https://api.github.com` for releases/changelog (`services/site/src/lib/github-api.ts`, `github-api.ts`/`changelog-releases.ts`, cached 15 min in memory + edge); build-time repo snapshot generated with `GITHUB_TOKEN` (`services/site/script/github-snapshot.ts`); contributor avatars `https://avatars.githubusercontent.com/u/<id>` and `unavatar.io` references in `services/site/src/lib/{github,contributor-faces}.ts`.
- Desktop About screen calls `https://api.github.com/repos/anomalyco/opencode/contributors?anon=1&per_page=1` for contributor count (`packages/desktop/apps/desktop/src/dialogs/settings/mod.rs`).

**MCP Servers:**
- SDK `@modelcontextprotocol/client` 2.4.0 in `packages/core/src/mcp/*`; transports: stdio (`stdio.ts`), Streamable HTTP/SSE (`client.ts`, `event-stream.ts`), WebSocket/Unix socket (`socket-client.ts`), configured in `mcp.servers` (`packages/schema/src/config/mcp.ts`).
- OAuth 2.1 + Dynamic Client Registration + PKCE with loopback callback or pasted redirect URL (`packages/core/src/mcp/oauth.ts`, `packages/core/src/identity/oidc.ts`); shared identity credentials across integrations; token refresh/revocation.
- MCP tools, prompts, resources, skills discovery and event push/poll (`packages/core/src/mcp/index.ts`, `pool.ts`, `resilience.ts`); experimental MCP Apps (`io.modelcontextprotocol/ui`) in desktop (`packages/desktop/features/mcp-apps`), using a sandboxed loopback host and JSON-RPC bridge.
- Official Figma plugin (`packages/plugins/figma`) registers Figma's remote MCP server via existing OAuth/DCR and vendors Figma skills.

**OpenCode Hosted Services (Cloudflare Workers):**
- **Update service** (`services/update`, Worker `opencode-update`, `https://opencode.ai/update`):
  - Public API `/api/<channel>/...` for CLI/npm/desktop artifacts and Electron update manifests (`latest-mac.yml`, etc.); `?current=` and User-Agent parsing; semver selection, minimum versions, staged rollout by `CF-Connecting-IP` hash; `Cache-Control: no-store`.
  - Storage: D1 database `opencode-update` (migrations in `services/update/migrations`).
  - Publishing: `POST /update/api/publish` authenticated by GitHub Actions OIDC JWT verified against `https://token.actions.githubusercontent.com/.well-known/jwks`; admin `/update/admin*` verified by Cloudflare Access JWT (`https://anomalyco.cloudflareaccess.com/cdn-cgi/access/certs`, application audience) with `Cf-Access-Jwt-Assertion`/`CF_Authorization`.
  - Observability: every request sends an event to Cloudflare Pipelines binding `EVENTS` (shared production lake stream) via `ctx.waitUntil`.
  - Clients: `packages/cli/src/services/updater.ts` (npm/curl/bun/pnpm/yarn/vp/brew/winget methods, Homebrew formula metadata from `https://formulae.brew.sh/api/formula/opencode.json`, curl installer `https://opencode.ai/v2/install`); `install` script queries `/update/api/latest/cli/npm` and registry; desktop updater `rune-update` default `https://opencode.ai/update` with legacy `anoma.ly/release` AnomalyFeed support (`packages/desktop/features/updater/src/config.rs`, `transport.rs`); verifies macOS codesign team and Windows Authenticode publisher `Anomaly Innovations, Inc https://anoma.ly/`.
- **Files service** (`services/files`, Worker `opencode-files`, Wrangler):
  - `https://opencode.ai/files/*` (production bucket `opencode-production-files`), `https://dev.opencode.ai/files/*` (dev bucket `opencode-dev-files`); R2 bindings declared in `services/files/wrangler.jsonc`.
  - Handles CORS, conditional GET/HEAD, ETag/Last-Modified, byte ranges, edge cache; public read-only, uploads via R2/S3 API; hosts release binaries (`releases/<version>/...`, `bin/<version>/...`), desktop installers, and site media (`services/files/README.md`).
- **Legacy service** (`services/legacy`, `cf`):
  - `https://api.opencode.ai` (dev `api.dev.opencode.ai`) GitHub App token exchange; `https://opncd.ai` / `https://dev.opncd.ai` retired session-sharing tombstone and V1 share API stubs (`services/legacy/src/{index,api,share,github}.ts`). Session sharing is discontinued; `services/share` has no active source.
- **Site service** (`services/site`, SolidStart + Nitro on Cloudflare, `https://opencode.ai`; dev `https://dev.opencode.ai`):
  - Cloudflare Worker `opencode-site-production` / `opencode-site-dev` (`services/site/cloudflare.config.ts`); static assets + `/docs` V2 docs + `/v1/docs`; changelog via GitHub API; build-time GitHub snapshot.
  - External calls: `https://status.opencode.ai/api/status` for footer status bars (`services/site/src/lib/status.ts`, cached); Console funnel tracker `/console/funnel/v1.js` (`funnel.ts`); legacy `/download/*` redirects to `https://opencode.ai/update/api/...` (`services/site/src/lib/legacy.ts`); `/auth` and `/workspace/*` redirect to `https://opencode.ai/console/login`; `/go`, `/zen`, `/pricing`, `/models`, `/teams`, `/enterprise` redirect to Console pages.
  - Voice demo API routes (`services/site/src/routes/api/voice/*`): ElevenLabs `https://api.elevenlabs.io/v1/speech-to-text` and `.../v1/text-to-speech/<voice>/stream` with `ELEVENLABS_API_KEY`; OpenCode Zen chat completions `https://opencode.ai/zen/v1/chat/completions` with `OPENCODE_API_KEY` (`VOICE_DEMO_MODEL`, `VOICE_DEMO_VOICE`).
- **Data service** (`services/data` + `packages/data`, `https://opencode.ai/data*` and locale prefixes):
  - Workers: `opencode-data-<stage>` (SolidStart/Nitro), private `opencode-data-og-<stage>` (OG images reached via `OG_WORKER` service binding), `opencode-data-sync-<stage>` (Cloudflare Workflows `DataSyncWorkflow` + cron `5 * * * *` and `20 3 * * *`); configs `services/data/{cloudflare,og,sync}.config.ts`, deployment `services/data/README.md`.
  - Data store: PlanetScale MySQL `opencode-stats` (`@planetscale/database`, Drizzle MySQL, `packages/data/core/drizzle.config.ts`); secrets `DATA_DATABASE_HOST`, `DATA_DATABASE_USERNAME`, `DATA_DATABASE_PASSWORD`, `DATA_HIDDEN_MODELS` from AWS Secrets Manager `opencode/<stage>/*`.
  - Cloudflare R2 SQL aggregate sync: `https://api.sql.cloudflarestorage.com` with `R2_SQL_AUTH_TOKEN` (and `R2_SQL_ACCOUNT_ID` on dev); code `packages/data/core/src/r2-sql.ts`.

**Artifact Providers (opt-in official plugins, installed from Git):**
- **Cloudflare artifacts** (`packages/plugins/cloudflare-artifacts`) — `https://api.cloudflare.com/client/v4`: Workers upload, D1 databases, KV namespaces, R2 buckets, Cron Triggers, workers.dev subdomains; auth `CLOUDFLARE_ACCOUNT_ID` + `CLOUDFLARE_API_TOKEN` (or plugin options).
- **S3 artifacts** (`packages/plugins/s3-artifacts`) — S3-compatible API at `https://s3.<region>.amazonaws.com` or custom endpoint (R2, MinIO); auth `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_PROFILE`/`AWS_SHARED_CREDENTIALS_FILE` or options.
- **Vercel artifacts** (`packages/plugins/vercel-artifacts`) — `https://api.vercel.com`; auth `VERCEL_TOKEN` (or option), `VERCEL_TEAM_ID`; Vercel Blob via OIDC for blob bindings; Cron Jobs.
- **Figma** (`packages/plugins/figma`) — Figma remote MCP server over OAuth/DCR and vendored Figma skills (`packages/plugins/figma`).

**Remote Access / Local Service Tunnels:**
- OpenTunnel (`@opentunnel/client` 0.6.2) — outbound tunnel client creates/attaches a route to local OpenCode server, exposing `https://<route>.<tunnel-hostname>` (`packages/cli/src/services/remote-tunnel.ts`); configured through `opencode service set remote true` (`service.json` `remote.route`, `remoteAccepted`, `hostname`). Used by desktop pairing/QR flow (`packages/desktop/plugins/pairing`, `packages/server/src/pairing.ts`). Domain `opentunnel.xyz` appears in `services/site/src/lib/press-content.ts`.

**Desktop Native Components (local, no remote API):**
- Embedded browser — Chromium Embedded Framework 158.1.0 via `opencode-browser-engine` sidecar (`packages/desktop/apps/browser-engine`, crates `browser-pane`, `browser-policy`, `browser-extensions`); CDP, MV3 extension signature checks, Chromium/Electron cookie import (Windows DPAPI, macOS Keychain, Linux Secret Service/KDE Wallet).
- Office previews — `opencode-office-engine` sidecar built on BetterOffice + Vello (`packages/desktop/apps/office-engine`, `crates/office-preview`, `crates/office-protocol`), lazy-downloaded and managed by `features/office`.
- Notifications — OS notifications via `rune-notify` (`packages/desktop/features/notifications`).
- Telemetry — local OTLP/HTTP trace exporter (`otlp-lite`, `opencode-platform::telemetry`) to Motel at `127.0.0.1:27686/v1/traces`; disabled on wasm32, opt-in local collector.

**Other Protocols / Tooling:**
- Agent Client Protocol (`@agentclientprotocol/sdk` 1.6.0) — `opencode acp` over stdio NDJSON (`packages/cli/src/acp/*`, `packages/cli/src/commands.ts`).
- LSP servers — user-configured local commands in `lsp` config (`packages/schema/src/config/lsp.ts`); no hosted LSP.
- PTY / shell — local processes only: `@lydell/node-pty` 1.2.0-beta.12, `bun-pty` 0.4.11, `@opencode/pty` 0.6.1 / Rust `opencode-pty` daemon (`packages/process-daemon`), Ghostty VT (`libghostty-vt`, `crates/terminal`).
- Nix — `flake.nix`/`nix/*` build derivation; models catalog supplied as `MODELS_DEV_API_JSON` at build time (`nix/opencode.nix`).

## Data Storage

**Databases:**
- Local SQLite (primary user database) — `packages/core/src/database/database.ts`, `drizzle-orm`; default path `$XDG_DATA_HOME/opencode`/`~/.local/share/opencode` + `opencode.db` (or `opencode-<channel>.db` for non-release channels; override `OPENCODE_DB`, `:memory:` supported) (`packages/cli/src/database-path.ts`, `packages/util/src/global-roots.ts`). WAL mode, `synchronous=NORMAL`, `busy_timeout=5000`, foreign keys on; POSIX file mode `0600`; migrations in `packages/core/src/database/migration` and `packages/core/migration`, schema snapshot `packages/core/schema.json`. Runtime adapters: `bun:sqlite` (`sqlite.bun.ts`), Node SQLite (`sqlite.node.ts`), workerd (`sqlite.workerd.ts`).
- SQLite tables include `account`/`account_state`, `credential`, `kv`, `blob_v2` metadata, `artifact`, `automation`, sessions/messages, etc. (see `packages/core/schema.json`; account/credential schemas in `packages/core/src/account/sql.ts`, `packages/core/src/credential/sql.ts`).
- Desktop storage — SQLite on native (`rusqlite` bundled via `packages/desktop/crates/opencode-storage`, write-behind/draft journal) and `localStorage`/IndexedDB on wasm32 (`opencode-storage/src/web/*`); paths from `opencode-platform` `PlatformPaths`.
- Cloudflare D1 — `services/update` database `opencode-update` (`artifact`, `channel_rollout`, etc.; `services/update/wrangler.jsonc`, `migrations/`).
- PlanetScale MySQL — `opencode-stats` database for `services/data` (dev branch for dev, production branch for production), `@planetscale/database` + Drizzle (`packages/data/core`, `services/data/README.md`).

**File Storage:**
- Local filesystem blobs — content-addressed SHA-256 files in `<data>/blobs` with metadata in SQLite `blob_v2` (`packages/core/src/blob-store.ts`); workspace files, snapshots, PTY artifacts are local.
- Cloudflare R2 — public bucket `opencode-production-files` (dev `opencode-dev-files`) through `services/files` at `/files/*`; `opencode-data-sync` reads R2 SQL via `api.sql.cloudflarestorage.com`.
- S3-compatible buckets — optional artifact plugin storage (AWS S3, Cloudflare R2, MinIO) (`packages/plugins/s3-artifacts`).
- Browser profile data — Chromium/Electron `Local State`, Cookies, LevelDB owned by desktop browser engine (`packages/desktop/crates/browser-pane`, `leveldb-ro`); not uploaded.

**Caching:**
- Core KV table (`packages/core/src/kv.ts`, `kv/sql.ts`) + `SharedCache` (`packages/core/src/shared-cache.ts`) backed by SQLite; models.dev catalog/metadata cached in KV (`packages/core/src/models-dev.ts`).
- Server memory caches and Effect caches (e.g., models catalog, agent catalogs, provider refresh); Cloudflare edge cache in `services/files` and site (`services/site/src/lib/edge-cache.ts`), 15-minute GitHub changelog cache (`services/site/src/lib/github-api.ts`), update service isolate read cache (60s TTL).
- No Redis/Memcached integration detected.

## Authentication & Identity

**Auth Provider:**
- Custom local credential manager (no mandatory cloud account) — `packages/core/src/credential.ts`, `packages/core/src/integration.ts`, `packages/core/src/credential/sql.ts` (SQLite `credential` + `account` tables), `packages/schema/src/credential.ts`, `packages/schema/src/integration.ts`.
- Supported integration methods (`packages/schema/src/integration.ts`):
  - OAuth methods: authorization code + PKCE with loopback callback (`packages/core/src/oauth/loopback.ts`, `redirect.ts`, callback HTML pages `page.ts`) or pasted redirect; device code polling (Console, GitHub Copilot, xAI); DPoP support (`packages/core/src/oauth/dpop.ts`); refresh single-flight under SQLite/Effect flock (`Credential.refresh`); remote revocation on sign-out; token storage in `credential` table; OAuth token sharing / identity reuse across providers.
  - OIDC identity config (`packages/schema/src/config/identity.ts`, `packages/core/src/identity/oidc.ts`): discovery from issuer `/.well-known/openid-configuration`, client secret optional, configurable callback port/redirect URI, shared `identity` credentials for providers and remote MCP servers; `identity.revoke` and refresh handling.
  - Key methods: API key stored in `credential` (`type: "key"`).
  - Env methods: reads named env vars at use time (`type: "env"`), e.g. `OPENAI_API_KEY`, `OPENCODE_API_KEY`, `AWS_BEARER_TOKEN_BEDROCK`, `*_API_KEY` for search.
  - External methods: references to externally managed credentials (form-managed, `type: "external"`).
  - Command methods: local command prints token or JSON `{ token, expires_at }` (`type: "command"`).
- Server-local auth — `packages/server/src/auth.ts`: HTTP Basic auth (username `opencode`, password from `OPENCODE_PASSWORD`/`OPENCODE_SERVER_PASSWORD` or service config), HMAC-signed session tokens (password-derived key), signed file tickets for media URLs; pairing one-time codes (`packages/server/src/pairing.ts`, 5-minute TTL) and QR/device links via `packages/cli` `pair` command; service registration file `$XDG_STATE_HOME/opencode/service*.json` stores URL + password with `0600`.
- Desktop plugin secrets — per-plugin OS keychain storage in `packages/desktop/crates/opencode-plugin-runtime/src/secrets.rs` via `rune::credentials::Credentials::system`: Windows Credential Manager, macOS Keychain, Linux Secret Service (D-Bus); headless uses memory; wasm32 fails closed.
- Browser cookie import — Windows DPAPI, macOS Keychain, Linux Secret Service/KDE Wallet (`packages/desktop/crates/browser-pane/src/cookies/*`).
- Missing/invalid credential status — integrations report `needs_auth` connection status (`packages/schema/src/connection.ts`); Console `SsoRequired` errors carry sign-in URL.

## Monitoring & Observability

**Error Tracking:**
- None detected — no Sentry/Datadog/PostHog/Amplitude SDK usage in workspace sources (catalog entries may exist but are not imported). Errors are surfaced through Effect logging, structured CLI stderr logs, HTTP error responses, and desktop diagnostics.

**Logs:**
- CLI/server — Effect logging (`Effect.log*`), `--print-logs`, `--log-level`; `OPENCODE_PRINT_LOGS`, `OPENCODE_LOG_LEVEL`, `OPENCODE_DIRECT_TRACE`; log output path `$XDG_DATA_HOME/opencode/log` (`packages/util/src/global.ts`).
- Cloudflare Workers — `compatibility` `observability.enabled = true` in service configs (`services/site`, `services/data`, `services/legacy`, `services/update`, `services/files`); legacy production `logpush`; update requests emitted to Cloudflare Pipelines (`EVENTS` binding, `source: "update"`, path/method/user-agent/IP/country/colo, no query strings or headers) (`services/update/src/index.ts`).
- Desktop — diagnostics `.runecap` capture and viewer (`packages/desktop/features/diag`), harness log crate (`crates/harness-log`), memory/perf monitor (`rune-perf-monitor`, `features/perf-monitor` toggles), local OTLP/HTTP traces to Motel `127.0.0.1:27686` via `otlp-lite` when enabled (`crates/otlp-lite`, `crates/opencode-platform/src/telemetry.rs`); `OPENCODE_DESKTOP_MEMORY_LOG` enables memory logging in desktop.

**Tracing/Perf:**
- `@opencode/util/observability` (Effect tracing/logging helpers), `@opencode/util/effect` modules; site Strobe performance benchmarks (`services/site/perf`, `strobe.json`); desktop PGO/perf profiles (`apps/desktop/pgo`).

## CI/CD & Deployment

**Hosting:**
- Cloudflare Workers for all hosted services (`services/site`, `services/data` ×3 workers, `services/legacy`, `services/files`, `services/update`); custom domains/routes declared per service config and pinned in `.github/release/targets/`.
- Cloudflare D1 (`opencode-update`), R2 (`opencode-production-files`, `opencode-dev-files`, data R2 SQL), Cloudflare Pipelines, Workflows, Cloudflare Access.
- PlanetScale MySQL (`opencode-stats`) for `services/data`.
- AWS Secrets Manager (`opencode/<stage>/*`) as deploy-time secret source; AWS OIDC role per stage (`environment: dev` / `production`) mints a short-lived Cloudflare API token via `cloudflare-token.sh` / secrets token issuer.
- Public distribution: npm registry (`@opencode/cli` and platform packages, `opencode-pty`), GitHub Releases, GitHub Container Registry (`ghcr.io/anomalyco/opencode` via `publish-docker.sh`), Homebrew tap (`anomalyco/homebrew-tap`), Arch AUR `opencode-beta`, WinGet `Anomaly.OpenCode`, Nix flake, crates.io `opencode-ai`, and `https://opencode.ai/files/`.

**CI Pipeline:**
- GitHub Actions in `.github/workflows/`:
  - Checks — `check.yml` (lint + typecheck via TS 7.1 `typecheck:tsc` + `lint:changed`), `check-test.yml` (unit tests on Linux/Windows, model-based `test:tear`, package verification, packed codemode/workerd SDK), `check-desktop.yml` (Rune guardrails), `check-nix.yml`, `check-docs.yml`, `check-cli-rs.yml`, `check-ai-rs.yml`, `check-process-daemon.yml`, bot/triage workflows.
  - Deploy — `deploy.yml` (legacy + data), `deploy-site.yml`, `deploy-files.yml`, `deploy-update.yml` (production only). Build jobs run repo code without secrets and upload hashed artifacts; deploy jobs run only `.github/release/` scripts, verify artifact digest, install pinned `cf`/`wrangler`, check pinned targets in `.github/release/targets/`, and run with short-lived credentials.
  - Release — `release.yml` (scheduled/manual; `plan` → builds → sign → publish jobs: docker, npm CLI, engines, desktop, Homebrew, AUR, WinGet, GitHub release, Discord announcement, version PR, revoke-engine/desktop, staging); `release-ai-rs.yml` (crates.io trusted publishing), `release-cli-rs.yml`, `release-process-daemon.yml`.
  - Runners: Blacksmith (`blacksmith-4vcpu-ubuntu-2404`, `blacksmith-4vcpu-windows-2025`); setup via `.github/actions/setup-bun` (Node 24 + Bun version from `packageManager`, baseline x64 download for Linux).
  - Security: `.github/release/` deploy boundary documented in `.github/release/README.md`; `gitleaks` ignore file `.gitleaksignore`; `CODEOWNERS` for release scripts/targets.

**Secrets location:**
- Runtime user secrets: local SQLite credential store (`<data>/opencode.db` `credential` table, POSIX mode 0600) and env vars; desktop plugin secrets in OS keychain; service password in `$XDG_STATE_HOME/opencode/service*.json` (0600) or env.
- CI/CD: GitHub Actions repository/environment secrets (`dev`, `production`, `release`) + OIDC role assumption; release scripts fetch secrets from AWS Secrets Manager (`opencode/<stage>/*`) into temp files (`--secrets-file`) and delete them after deploy; Cloudflare Access JWT for update admin; local Nix build disables models fetch via `OPENCODE_DISABLE_MODELS_FETCH`.
- Never commit tokens; site snapshot uses build-only `GITHUB_TOKEN`; Worker holds no GitHub token.

## Environment Configuration

**Required env vars:**
- None required to start local `opencode` without cloud features; provider credentials required only for the chosen provider/feature.
- Core runtime: `OPENCODE_CONFIG` / `OPENCODE_CONFIG_CONTENT` / `OPENCODE_CONFIG_DIR` (optional config overrides), `OPENCODE_DB` (database path), `OPENCODE_MODELS_URL` / `OPENCODE_MODELS_PATH` / `OPENCODE_DISABLE_MODELS_FETCH` (catalog), `OPENCODE_FLAGS` (experimental flags), `OPENCODE_PASSWORD` or `OPENCODE_SERVER_PASSWORD` + optional `OPENCODE_SERVER_USERNAME` (server auth), `OPENCODE_PORT`, `OPENCODE_CLIENT`, `OPENCODE_CHANNEL`, `OPENCODE_VERSION`, `OPENCODE_DISABLE_AUTOUPDATE`.
- Providers: `OPENCODE_API_KEY`, `OPENCODE_GO_API_KEY`/`OPENCODE_ZEN_API_KEY` (legacy aliases), `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GOOGLE_API_KEY` / `GOOGLE_VERTEX_PROJECT` / `GOOGLE_VERTEX_LOCATION`, `AWS_BEARER_TOKEN_BEDROCK`/`AWS_PROFILE`/`AWS_ACCESS_KEY_ID`/`AWS_SECRET_ACCESS_KEY`/`AWS_REGION`, `GITLAB_TOKEN`/`GITLAB_INSTANCE_URL`/`OPENCODE_GITLAB_AUTH_CLIENT_ID`, `OPENCODE_CLAUDE_PATH`, `CLOUDSDK_CONFIG`/`APPDATA` (gcloud config discovery), `AZURE_*`/`DATABRICKS_*` etc. as provider plugins expect.
- Web search: `EXA_API_KEY`, `FIRECRAWL_API_KEY`, `PARALLEL_API_KEY`, `PERPLEXITY_API_KEY`, `TAVILY_API_KEY`, `TINYFISH_API_KEY`.
- Plugins/artifacts: `CLOUDFLARE_ACCOUNT_ID`, `CLOUDFLARE_API_TOKEN`; `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_PROFILE`, `AWS_SHARED_CREDENTIALS_FILE`; `VERCEL_TOKEN`, `VERCEL_TEAM_ID`.
- Services/deploy: `OPENCODE_API_KEY` + `ELEVENLABS_API_KEY` (site voice routes), `GITHUB_TOKEN` (site snapshot build only), `OPENCODE_DISABLE_SHARE` (Turbo global pass-through), `OPENCODE_PASSWORD` (dev live), Cloudflare/AWS/GitHub deployment secrets (`CLOUDFLARE_API_TOKEN`, `AWS_*` OIDC role, `GITHUB_APP_ID`, `GITHUB_APP_PRIVATE_KEY`, `DISCORD_WEBHOOK`, `AUR_KEY`, `HOMEBREW_TAP_DEPLOY_KEY`, `ENGINE_*`, etc.).
- Desktop/CLI test overrides: `OPENCODE_TEST_HOME`, `OPENCODE_RUNE_*`, `OPENCODE_RS_REQUIRE_TS`, `OPENCODE_ZIG_CPU`, `GHOSTTY_SOURCE_DIR`, `OPENCODE_APP_ARCHIVE`, `OPENCODE_TARGET`, `OPENCODE_WEB_DIR`, `OPENCODE_PTY_BIN`.

**Secrets location:**
- Local: SQLite `credential` table / OS keychain (desktop plugins) / `$XDG_STATE_HOME/opencode/service*.json` (0600) / environment variables; no `.env` root file detected.
- CI/CD: GitHub Actions environments and OIDC tokens; AWS Secrets Manager `opencode/<stage>/*`; Cloudflare Access JWT for admin; `.github/release/with-secrets.sh` writes temporary secrets files; `.gitleaksignore` lists known false positives.

## Webhooks & Callbacks

**Incoming:**
- OAuth loopback callbacks on `127.0.0.1:<port>` (authorization code + PKCE, state validation, callback HTML pages) for OpenAI/ChatGPT, Google AI plan, GitLab (`127.0.0.1:8080/callback`), GitHub Copilot, xAI, LiteLLM, OIDC identities, and MCP servers (`packages/core/src/oauth/*`, `packages/core/src/identity/oidc.ts`, `packages/core/src/mcp/oauth.ts`); pasted redirect URL fallback for browsers that cannot reach loopback.
- Local OpenCode HTTP/SSE/WebSocket server (`opencode serve`, default port channel-derived or `OPENCODE_PORT`) for local TUI/CLI/Desktop/SDK clients and paired devices; auth via Basic password / bearer session token / signed file tickets (`packages/server/src/auth.ts`, `routes.ts`).
- Desktop local sockets/loopback: browser engine Unix socket (AF_UNIX), MCP Apps sandbox host, SSH askpass local HTTP server (`OPENCODE_SSH_ASKPASS_PORT`/`TOKEN`), Browser CDP/extension bridge.
- Update service `POST https://opencode.ai/update/api/publish` — called by release workflow with GitHub Actions OIDC JWT (verified via `token.actions.githubusercontent.com` JWKS); `/update/admin*` Cloudflare Access callback routes.
- Cloudflare scheduled triggers: data sync Worker cron (`5 * * * *`, `20 3 * * *`), update/files/site no cron; service route callbacks from Cloudflare Workers.
- No public inbound webhook receiver in the OpenCode app itself; hosted Console triggers (Slack/GitHub/Discord/email/webhooks) belong to Console outside this repository.

**Outgoing:**
- OAuth redirects to authorization endpoints and back-channel token/refresh/revoke requests (`accounts.google.com`, `oauth2.googleapis.com`, `auth.openai.com`, `auth.x.ai`, `gitlab.com/oauth/*`, `auth.x.ai/oauth2`, custom OIDC issuers, MCP authorization servers/DCR).
- Model calls to AI provider APIs and model catalog fetch (`https://models.opencode.ai`); web search API/MCP calls; MCP tool/event calls and WebSocket streams; Console device/token/artifacts/config/skills/watches; OpenTunnel outbound tunnel connection; git fetch/clone/push and VCS host APIs.
- Desktop update checks/downloads from `https://opencode.ai/update` (or `anoma.ly/release` in legacy mode); sidecar downloads for `opencode-browser-engine`/`opencode-office-engine`; desktop About GitHub contributor count; site status/GitHub/Console funnel calls; release announcement `DISCORD_WEBHOOK` via `.github/release/publish-discord.sh` (CI only, not runtime).
- Cloudflare Pipelines events from update Worker; Workers observability/logpush output; desktop local OTLP export to loopback Motel.

---

*Integration analysis: 2026-12-26*
