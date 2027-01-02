---
phase: 12-owner
artifact: evl-02-web-phase-4
created: "2027-01-02"
status: partial
---

# EVL-02 Web Phase 4 Evaluation (2027-01-02)

Dated evaluation record for the Web Phase 4 projection: preflight outputs, exact
toolchain blocker, honestly `blocked`/`pending` browser observation rows, human
browser acceptance boundary, `ServerKey` wasm equality boundary, and overall Web
gate `partial`/boundary (never unqualified pass).

## Preflight commands and exact outputs

All commands were run with cwd `packages/desktop` (repo-relative; the exact
external temp transcript is `T/p12-verify/web-preflight.txt`, where
`T=/private/var/folders/wd/jrql7_ps0ps2ntlcxzp3pyr40000gn/T/opencode`). No
personal paths appear in this record.

| Command (cwd `packages/desktop`) | Exact output summary | Class |
|---|---|---|
| `command -v pwsh` | exit 1, no output → `pwsh not found` | `[Build/check]` |
| `command -v wasm-bindgen` | exit 1, no output → `wasm-bindgen not found` | `[Build/check]` |
| `wasm-bindgen --version` | exit 127, `command not found: wasm-bindgen` | `[Build/check]` |
| `ls -1 "${CARGO_HOME:-$HOME/.cargo}/bin" \| grep -i wasm-bindgen` | no `wasm-bindgen` CLI in cargo home bin | `[Build/check]` |
| `grep -n -A2 '^name = "wasm-bindgen"' Cargo.lock` | lines 4124-4125: `name = "wasm-bindgen"` / `version = "0.2.129"` (source crates.io index) | `[Build/check]` |
| `rustup toolchain list` | `stable-aarch64-apple-darwin (default)`, `1.99.1-aarch64-apple-darwin (active)` | `[Build/check]` |
| `rustup run 1.99.1 rustup target list --installed` | `aarch64-apple-darwin`, `wasm32-unknown-unknown` (wasm32 target available) | `[Build/check]` |
| `rustup target list --installed` (default) | `aarch64-apple-darwin`, `wasm32-unknown-unknown` | `[Build/check]` |
| `ls -ld target/web` | `ls: target/web: No such file or directory` → `target/web` absent; `target/web/app_bg.wasm` absent | `[Build/check]` |
| `bun --version` / `node --version` | `1.3.14` / `v26.7.0` | `[Build/check]` |
| `pwsh scripts/web.ps1 -Check` | not run — `pwsh` missing (exit 127); never say PowerShell ran | `[Build/check]` |
| `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` | exit 0, `Checking opencode-web v0.0.1 ...`, `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 3.90s`; pre-existing warnings only (e.g. `opencode-desktop (lib) generated 53 warnings`) | `[Build/check]` |
| `bun scripts/web-clock.ts` | exit 0, `web clock: 2094 files in 60 crates, no std::time::Instant or SystemTime::now` | `[Build/check]` |

Accepted macOS adaptation for `pwsh scripts/web.ps1 -Check`: the two equivalent
commands `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline`
and `bun scripts/web-clock.ts` above. These are build/check diagnostics only and
are **not** browser observation.

## Bundle

- **Fresh current bundle:** `not built — blocked`. No fresh wasm/Web bundle was
  built or served in this evaluation (`wasm-bindgen` CLI matching `0.2.129` is
  absent; `pwsh` is absent; `target/web` is absent).
- **`target/web/app_bg.wasm` mtime/SHA-256:** not applicable — `target/web` does
  not exist on disk in this working tree (and any stale bundle would never be
  reused as evidence).
- No stale 2026-12-27 `target/web` bundle was used as evidence.

## Blockers (exact strings)

1. `pwsh not found` (`command -v pwsh` exit 1; `pwsh scripts/web.ps1 -Check` not run).
2. `wasm-bindgen not found` (`command -v wasm-bindgen` exit 1; `wasm-bindgen --version` exit 127); required CLI must match `Cargo.lock` `wasm-bindgen` `0.2.129` (`Cargo.lock:4124-4125`), and cargo home `bin` has no `wasm-bindgen`.
3. `target/web absent` (`ls -ld target/web`: No such file or directory) — no fresh current bundle built/served.

Non-blocking preflight facts: `wasm32-unknown-unknown` target is installed for toolchain `1.99.1`; `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline` exits 0; `bun scripts/web-clock.ts` exits 0.

No `cargo install` and no `rustup install` / `rustup target add` were run. No
dependency manifest (`Cargo.toml`/`Cargo.lock`) was modified. No toolchain was
installed or upgraded.

## Observation matrix (P-23)

Every browser observation row below is `blocked`/`pending` because no fresh
current wasm/Web bundle can be built or served:
`wasm-bindgen` CLI (matching `Cargo.lock` `0.2.129`) is missing and `pwsh` is
missing, and `target/web` is absent. No browser was launched; no WebGPU
initialization, no rAF timing, and no `localStorage` reads were performed.
`web.ps1 -Check`, native Story runs and native real-host results are never
substituted as browser observation.

| # | P-23 matrix row | Evidence class | Status |
|---|---|---|---|
| 1 | Preflight toolchain + bundle presence (`pwsh`, `wasm-bindgen`, `0.2.129`, `wasm32-unknown-unknown`, `target/web`, `cargo check -p opencode-web --lib --target wasm32-unknown-unknown --offline`, `bun scripts/web-clock.ts`) | `[Build/check]` | Recorded above; blocker present → browser gate `blocked` |
| 2 | Exact-directory root/non-archived/active-server filtering + activity desc/id asc + ≤50 cap | — | `blocked`/`pending` — no fresh bundle served |
| 3 | Non-interactive empty row | — | `blocked`/`pending` — no fresh bundle served |
| 4 | Status priority/glyph/token, muted suppression, open read-clear, single primary mark | — | `blocked`/`pending` — no fresh bundle served |
| 5 | 4-bucket relative time and minute advance | — | `blocked`/`pending` — no fresh bundle served |
| 6 | Zero-input live create/delete/archive/rename and non-resurrection | — | `blocked`/`pending` — no fresh bundle served |
| 7 | Reconnect reload open rows + scope reprobe | — | `blocked`/`pending` — no fresh bundle served |
| 8 | `localStorage` key shapes: local `opencode.global.dat:workspace-registry.v1` (no NUL) vs non-local `opencode.global.dat:<scope>\u0000workspace-registry.v1` (NUL-containing), switch/write isolation, ≥4s write-behind settle + `visibilitychange`/`pagehide` reload, no-change reload byte-identical | — | `blocked`/`pending` — no fresh bundle served |
| 9 | `ServerKey` wasm string equality audit (empty-row risk; adapter-only canonical normalization considered only on fresh-bundle empty-list evidence) | — | `blocked`/`pending` — not observable without a fresh current bundle; no production source edited in this plan |

Neutral paths/IDs for any future run: `/work/...`, neutral session IDs
`ses_v11_*`, credentials always recorded as `password=<redacted>`. No such
seeded browser run happened here.

## `ServerKey` wasm equality audit boundary

- Source fact: `ServerKey` is a transparent string and `ServerScope::from_key`
  treats `"local"` specially (`crates/opencode-kit/src/servers/key.rs`); on
  `wasm32` the app has alias-aware `same_peer_key` normalization paths.
- Because no fresh Web bundle could be built or served, wasm `ServerKey` string
  equality could not be observed (no empty-list browser evidence exists).
- Boundary: no speculative adapter or feature edit was made; no `cfg(wasm32)`
  comparison was scattered. If a future authorized toolchain run produces
  fresh-bundle empty-list evidence, only adapter-side canonical key normalization
  (rebuild + re-run) would be the next step; otherwise this stays a
  `blocked`/`pending` follow-up boundary.

## P-22 HostPlatform limitation note (Web)

- On `wasm32`/Web, `HostPlatform::current()` is always `Linux`, so Windows-hosted
  server paths (`D:\...` / UNC) are rejected by `registrable` and Web project
  picker acceptance of Windows paths is not functional support.
- The Web Windows-path and cross-OS gates remain `boundary-protected`/`blocked`/
  `pending` (never a functional pass). Non-truncation write protection is
  documented in `12-EVL-HOSTPLATFORM.md`; Web `localStorage` non-truncation could
  only be observed on a fresh EVL-02 bundle and is therefore `blocked` here.

## Human browser acceptance

- Human browser acceptance: `[pending (manual/human-attended)]` — no human
  attended any browser session. Agent/headless/CDP observation would be
  `[Real-host — synthetic-attendance]` only; none occurred here.

## Overall Web gate

- **Overall Web gate: `partial` / boundary.** Never unqualified pass.
- Reason: exact toolchain blockers (`pwsh` missing, `wasm-bindgen 0.2.129` CLI
  missing, fresh `target/web` absent), all browser observation rows
  `blocked`/`pending`, `HostPlatform` Web limitation `boundary-protected`, and
  human browser acceptance `pending (manual/human-attended)`.

## Evidence labels and commands

- `[Build/check]`: rows in the preflight table above (commands from
  `packages/desktop`, no personal paths in this record; verbatim transcript in
  `T/p12-verify/web-preflight.txt`).
- `[Real-host — synthetic-attendance]`: none — no fresh bundle, no browser run.
- `[Real-host — human-attended]`: none.
- `[pending (manual/human-attended)]`: human browser acceptance and all browser
  matrix rows pending until a fresh current bundle can be built and a human
  attends.
- Safety confirmations: no `cargo install`; no `rustup install`/`rustup target add`;
  no `web.ps1 -Check` claimed; no stale `target/web` bundle reused; no native
  Story/real-host result presented as browser observation; no production source
  edited; no `git add`/`git commit`.
