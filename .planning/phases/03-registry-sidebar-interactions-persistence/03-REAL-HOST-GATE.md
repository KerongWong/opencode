---
phase: 03-registry-sidebar-interactions-persistence
plan: 01
gate: early-real-host-persistence
status: pending
created: "2026-12-27"
---

# Phase 3 Early Real-Host Persistence Gate

This record keeps the three evidence classes separate and never upgrades one into another:

1. **Model/Story evidence** — headless `Workspaces/Registry` fixture (`persists() == false`, in-memory only). This class is **not** real-host persistence evidence.
2. **Build/check evidence** — cargo checks/clippy/build, guardrails, and Web `-Check` diagnostics. This class is **not** real-host persistence evidence.
3. **Real-host evidence** — attended native SQLite full-exit/restart, served Web localStorage reload, and real local + distinct non-local server scope isolation. All real-host observations in this record are **pending (manual/human-attended)** or **blocked**; none are claimed as passed.

No unattended GUI/real-host harness exists under `packages/desktop` (no automated tests by repository policy). Pointer/keyboard/Shift+F10/drag/focus/dialog/theme/RTL/narrow-width observations are not claimed unless explicitly recorded as observed in an attended session; every such item below is `pending (manual/human-attended)`.

---

## 1. Model/Story Evidence (not real-host evidence)

Executed this round with the built desktop binary in headless mode, output under the approved temp directory (neutral relative paths only):

- `cargo run -q -p opencode-desktop --offline -- --list-stories` includes `"path": "Workspaces/Registry"` (`group: Workspaces`).
- Headless tree runs: `--fixture apps/desktop/assets/fixture.json --playground "Workspaces/Registry" --variant <name> --settle --at 1.0 --tree <temp>/<name>.json` with `--script <temp>/key-<x>.json` key events.

| Scenario | Observed model/Story result | Class |
|----------|-----------------------------|-------|
| Lifecycle initial | `scrollTop: 12.0`; visible `D:/work/alpha` (Alpha, order 0) | Model/Story only |
| Lifecycle `s` (G1) | `changed: true`, `scrollTop: 17.0`, same entries/expanded | Model/Story only |
| No-op guard initial | expanded keys include orphan `D:/work/gamma`, `D:/work/beta`, `relative/path`, `""`; visible alpha only | Model/Story only |
| No-op guard `t` (remove beta already removed) | `changed: false`; JSON byte-identical to initial; expanded unchanged | Model/Story only |
| No-op guard `b` (unregistrable paths) | `changed: false`; JSON byte-identical to initial; expanded unchanged | Model/Story only |
| No-op guard `g` (missing gamma with orphan key) | `changed: false`; JSON byte-identical to initial; orphan expanded keys untouched | Model/Story only |
| No-op guard `x` (first visible) | `changed: true`; alpha gets `removedAt`; alpha's own expanded key removed; `D:/work/beta`/`D:/work/gamma`/`relative/path`/`""` keys left untouched; visible `(empty)` | Model/Story only |
| No-op guard `xx` (repeat remove) | `changed: false`; JSON byte-identical to single `x` state | Model/Story only |
| Sorting/fold/scroll initial | visible beta (order 0, createdAt 5) → alpha (order 0, createdAt 10) → gamma (order 2); `expanded.alpha=true`; scrollTop 40 | Model/Story only |
| Sorting `e` | expand first visible beta: `changed: true`, `expanded.beta=true` | Model/Story only |
| Sorting `ee` | collapse beta: `changed: true`, `expanded.beta` deleted (only `alpha: true` remains; never persisted `false`) | Model/Story only |
| Sorting `o` | reverse visible only: `changed: true`, gamma order 0, alpha order 1, beta order 2; visible rows follow that order | Model/Story only |
| Damaged document initial | alpha recovers with invalid `removedAt` treated absent; beta missing title dropped; invalid scrollTop → 0; invalid `expanded` entries dropped | Model/Story only |
| Damaged `c` (whole-corrupt expanded) | entries and `scrollTop: 32.0` preserved; expanded becomes `{}` | Model/Story only |
| Damaged `l` (legacy missing expanded) | entries and `scrollTop: 24.0` preserved; expanded `{}` | Model/Story only |
| Path boundaries initial | duplicate normalized key keeps first valid record; relative/empty/blank/device/extended/pseudo-UNC rejected; trailing space preserved as distinct key; roots/drive/UNC default titles non-empty; expanded raw keys normalized | Model/Story only |
| Empty initial | visible `(empty)`, entries `[]`, no fallback group | Model/Story only |

Same-value `set_scroll_top` false/write-free branch is covered by code audit (`actions.rs:39-51` + `model.rs:378-385`), not by a Story trigger. Live pointer/keyboard/Shift+F10/drag/focus/dialog/menu observations are **pending (manual/human-attended)**.

---

## 2. Build/Check Evidence (not real-host evidence)

Run from the repository root with the explicit `cd packages/desktop && ...` prefix:

| Command | Outcome | Class |
|---------|---------|-------|
| `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` | Finished (exit 0) | Build/check |
| `cd packages/desktop && cargo check -p opencode-desktop --offline` | Finished (exit 0; pre-existing warnings only) | Build/check |
| `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` | Finished (exit 0, no diagnostics) | Build/check |
| `cd packages/desktop && cargo build -p opencode-desktop --offline` | Finished `dev` profile (exit 0) | Build/check |
| `cd packages/desktop && pwsh scripts/guardrails.ps1` | `guardrails: ok (14/14 passed)`, exit 0 | Build/check |
| `cd packages/desktop && pwsh scripts/web.ps1 -Check` | Finished `dev` profile for `opencode-web`; `web clock: 2083 files in 60 crates, no std::time::Instant or SystemTime::now`; exit 0 | Build/check diagnostic |

Guardrails confirmed: arch-check ok (40 features, 32 crates, 6 root files, 93/94 effective App fields, 0 files >800 in desktop/features/crates), file-size errors 0, folder-shape 0, dialog-size 0, tables-check ok (en 918 keys; en/zh registry keys intact), plugin-props/external-open/net-trust/engine/office/cursor/text-clip/private-strings/motion-check ok.

### Web toolchain probe (recorded accurately)

- `rustup target list --installed` (default active toolchain at repo root): `x86_64-pc-windows-msvc` only.
- `packages/desktop/rust-toolchain.toml` selects `channel = "1.99.1"`; `rustup +1.99.1-x86_64-pc-windows-msvc target list --installed` reports `wasm32-unknown-unknown` and `x86_64-pc-windows-msvc`.
- `wasm-bindgen --version`: not found (CLI absent from PATH).
- `Test-Path packages/desktop/target/web`: `False` (no served bundle present).
- No toolchain/package was installed or upgraded in this round.

Therefore the originally anticipated missing `wasm32-unknown-unknown` target is **not** a blocker for `packages/desktop` (its pinned 1.99.1 toolchain has it and `web.ps1 -Check` passed). The served Web real-host gate remains **blocked/pending** by: (a) missing `wasm-bindgen` CLI (must match `Cargo.lock`'s `wasm-bindgen`), and (b) missing served bundle in `packages/desktop/target/web`. In addition, the known Windows/wasm platform fallback risk remains unverified: `HostPlatform::current()` returns `Linux` on `wasm32`, so a Windows server's Windows-style paths may be rejected by `registrable` under Web (`path.rs:22-40`; adapter comment `workspace/registry.rs:28-31`). This risk is a Web-gate caveat, not a pass.

---

## 3. Real-Host Evidence (attended/manual; all items pending or blocked)

**Current overall status:** Native SQLite gate `pending (manual/human-attended)`; Web localStorage gate `blocked/pending` (missing `wasm-bindgen` CLI and served bundle); real local + distinct non-local scope gate `pending (manual/human-attended)`; visual backstops `pending (manual/human-attended)`. No real-host pass is claimed.

### 3.1 Native SQLite full-exit/restart checklist

**Procedure reference:** neutral scratch root outside the user profile (for example `D:\rune-verify\scratch`), neutral target dirs `folder-a`/`folder-b`, and enough neutral `scroll-01` … `scroll-N` dirs (for example N=20–40 as needed) to make the list actually overflow/scroll. Use a normal complete quit (never force-kill) to trigger write-behind flush. Native SQLite DB path is `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` (debug build with `RUNE_DIRS_ROOT` fixed app dir name `rune-opencode`).

Native SQL inspection (NUL key visible via `hex(key)`):

```sql
SELECT name, hex(key), key, value, updated_at
FROM state
WHERE name = 'opencode.global.dat';
```

Note: native SQL only updates a row when `value` differs from the excluded value, so same-value/no-change SQL observations must be paired with the code write-gate audit (`actions.rs:178-225`, `lib.rs:57-165`, `lib.rs:170-232`) rather than claimed as call-level proof.

#### Configuration record (attended fill-in)

| Item | Record |
|------|--------|
| Scratch root / neutral dirs | pending (manual/human-attended) — e.g. `D:\rune-verify\scratch`, `folder-a`, `folder-b`, `scroll-01`…`scroll-N` |
| Scrollable setup / viewport | pending (manual/human-attended) |
| N scroll dirs and list | pending (manual/human-attended) |
| DB path (relative/redacted only) | `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite` |
| `hex(key)` observed | pending (manual/human-attended) — local key hex for `workspace-registry.v1` |
| `updated_at` before/after | pending (manual/human-attended) |

#### Checklist and observation table

| Check | Status | Observation / expected evidence |
|-------|--------|---------------------------------|
| Seeded existing Registry document on cold start is not overwritten; `Waiting→Booted→Ready` or direct `Ready` with no user change; no write before a user change | pending (manual/human-attended) | Pre-seed `state` row; start real native host; confirm SQL value/updated_at unchanged after normal quit with no change. |
| `BootedDirty` only for early user-change scenarios; early valid edit retained and written once after Ready | pending (manual/human-attended) | Record scenario/observed `value`; code gate audited in `lib.rs:57-165`, `lib.rs:170-232`. |
| Register two neutral target dirs via official picker; auto-expand persists in same batch | pending (manual/human-attended) | Observe rows + `expanded` true keys. |
| Rename local title persists; duplicate title allowed; no official project change | pending (manual/human-attended) | Observe row title + JSON `title`. |
| Remove row (sidebar-only); own expanded key removed; restore via Add restores original title/order/createdAt | pending (manual/human-attended) | Observe row hide/restore + JSON fields. |
| Drag reorder persists visible order; removed/unlisted unchanged | pending (manual/human-attended) | Record visible order + JSON order values. |
| Collapse deletes `expanded` key (never persists false); expand persists true | pending (manual/human-attended) | Observe JSON `expanded` keys. |
| `scrollTop` > 0 written and restored after full exit/restart; restore also after scope re-entry/switch back | pending (manual/human-attended) | Record stored `scrollTop`, quit, restart, verify same nonzero value and scroll position. |
| No-change operations produce no write after write-behind settle (~2s): duplicate visible add, unchanged/empty rename, repeated remove, invalid path, same scroll/collapse value | pending (manual/human-attended) | Compare `updated_at` and `value` before/after; pair with write-gate audit; SQL only updates row when value differs. |
| Complete quit (no force-kill) before SQL read | pending (manual/human-attended) | Record quit method. |

### 3.2 Web localStorage reload checklist — **BLOCKED/PENDING**

**Current blockers (exact):**

- `wasm-bindgen` CLI not found on PATH (`wasm-bindgen --version` fails); served Web build requires the version matching `Cargo.lock` (not installed this round).
- `packages/desktop/target/web` is absent (`Test-Path` = `False`); no served bundle/page exists to open in a browser.
- `pwsh scripts/web.ps1 -Check` **passed** as build/check diagnostic (`cargo check -p opencode-web --lib --target wasm32-unknown-unknown` finished; web-clock check passed), which is not a served bundle and is not real-host evidence. The `packages/desktop` 1.99.1 toolchain has `wasm32-unknown-unknown` even though the default root toolchain only lists `x86_64-pc-windows-msvc`.
- Known Windows/wasm platform fallback risk (`HostPlatform::current()` → `Linux` on wasm32) remains unverified for Windows server paths; record as Web-gate caveat.
- Toolchain installation/upgrade was intentionally not performed. Web real-host gate remains blocked/pending until `wasm-bindgen` and a served bundle are provided.

**Procedure reference (when unblocked):** run `pwsh scripts/web.ps1` in `packages/desktop` to build/serve, open in Chrome/Edge (WebGPU), use isolated browser origin and neutral dirs, and verify localStorage keys:

- local scope: `opencode.global.dat:workspace-registry.v1`
- non-local scope: `opencode.global.dat:<scope>\u0000workspace-registry.v1`

Wait for ~2s write-behind or trigger `pagehide`/`visibilitychange` flush, then reload and compare the same localStorage values.

| Check | Status | Observation / expected evidence |
|-------|--------|---------------------------------|
| Served bundle available / `wasm-bindgen` present | blocked/pending | Missing `wasm-bindgen` CLI and `target/web` bundle; no toolchain install performed. |
| Seeded existing document cold start not overwritten; no early write before user change | blocked/pending | pending served Web page + localStorage observation. |
| Register/auto-expand, rename, remove, restore, restore original title/order | blocked/pending | pending. |
| Drag sort visible order persists; removed/unlisted unchanged | blocked/pending | pending. |
| Collapse deletes key / expand persists true | blocked/pending | pending. |
| `scrollTop` > 0 with enough neutral `scroll-NN` dirs persists across reload/flush | blocked/pending | pending scrollable setup + localStorage. |
| No-change operations (duplicate visible add, unchanged/empty rename, repeated remove, invalid path, same scroll/collapse) do not change localStorage value byte-for-byte | blocked/pending | pending. |

### 3.3 Real local + distinct non-local server scope isolation checklist

Requirement: one real local scope plus one distinct non-local server scope (`opencode serve --port <port>` on a separate port, or a real non-local server; **never** two local/sidecar endpoints, which both map to `ServerScope::LOCAL = "local"`).

Expected storage rows/keys:

- local native `state`: `name='opencode.global.dat'`, `key='workspace-registry.v1'` (`hex(key)` = `776f726b73706163652d72656769737472792e7631`)
- non-local native `state`: `key='<scope>' || char(0) || 'workspace-registry.v1'` (verify via `hex(key)`)
- Web: `opencode.global.dat:workspace-registry.v1` and `opencode.global.dat:<scope>\u0000workspace-registry.v1`

| Check | Status | Observation / expected evidence |
|-------|--------|---------------------------------|
| Two distinct scopes prepared (local + real non-local server; not two local/sidecars) | pending (manual/human-attended) | Record neutral/redacted server origin; if no second server, keep pending with blocker. |
| Local scope rows/titles/order/expanded/scrollTop independent | pending (manual/human-attended) | Observe local doc + UI; two SQLite rows or two localStorage keys. |
| Non-local scope rows/titles/order/expanded/scrollTop independent | pending (manual/human-attended) | Observe non-local doc + UI. |
| Switching back restores each scope's own state; no cross-scope writes | pending (manual/human-attended) | Compare before/after docs after switch; verify no shared rows/titles/order/scroll. |
| Redacted/relative values only; no personal paths, usernames, hostnames, real session IDs, credentials | pending (manual/human-attended) | Record neutral relative paths only. |

### 3.4 Human-attended markers and visual backstops

All items in this subsection are **pending (manual/human-attended)** unless an attended session is actually recorded. None are upgraded from Story/build/Web-check results.

| Gate / backstop | Status | Required attendance note |
|-----------------|--------|--------------------------|
| Native SQLite full-exit/restart gate (3.1) | pending (manual/human-attended) | Requires real native window interaction, normal complete quit, SQLite state query, restart. |
| Web localStorage reload gate (3.2) | blocked/pending | Blocked by missing `wasm-bindgen` CLI + served bundle; also verify Windows/wasm fallback risk. |
| Real local + distinct non-local scope gate (3.3) | pending (manual/human-attended) | Requires second real non-local server and switching; no two-local substitute. |
| Pointer/keyboard interactions: quick-new, more menu pointer, right-click `contextmenu`, `Shift+F10`, row fold, drag sort, inline action non-fold/non-drag | pending (manual/human-attended) | Live GUI observations not claimed; code-audited only. |
| Dialog focus capture/restore (Rename prefill/select, Save disabled trim-empty, Enter/Escape/outside/confirm, Remove Cancel default focus, focus fallback after removal) | pending (manual/human-attended) | Live GUI observations not claimed; code-audited only. |
| Narrow-width / sidebar resize: official `Narrow` path vs standard-width Registry list, sidebar 136–640pt, no overflow/occlusion/text jump on standard↔narrow transition | pending (manual/human-attended) | Observe at min/default/max width; row 22pt trailing buttons + `truncate_fade`; not claimed from build/Story. |
| Theme / high-contrast matrix: light/dark/high-contrast (`p.forced`) focus/selected/danger/status/scrollbar/divider legibility | pending (manual/human-attended) | Headless Story run used default appearance only; full matrix pending. |
| RTL / LTR matrix: `Direction::Auto` titles/content, mirrored directional chevron only, logical start/end, LTR path/help/error semantics, truncation/buttons/menu/dialog layout, focus order | pending (manual/human-attended) | Visual matrix pending; code-audited only. |
| Reduced motion: static working ring, instant scroll restore, dialog transition fallback, no drag dependent animation | pending (manual/human-attended) | Code-audited for `reduced_motion()`/`scroll_to_instant_f64`; live observation pending. |

---

## Gate Summary (no upgraded claims)

| Evidence class | Result |
|----------------|--------|
| Model/Story (`Workspaces/Registry`, headless) | Recorded in section 1 (G1 scroll trigger, no-op guard, fold/order, damaged/legacy/path boundaries); `persists() == false`; not real-host proof. |
| Build/check | Recorded in section 2 (checks/clippy/build/guardrails 14/14; `web.ps1 -Check` pass diagnostic); not real-host proof. |
| Real-host — native SQLite full-exit/restart | **pending (manual/human-attended)** — no attended session performed. |
| Real-host — Web localStorage reload | **blocked/pending** — missing `wasm-bindgen` CLI and `target/web` served bundle; wasm32 target present in `packages/desktop` 1.99.1 toolchain; Windows/wasm fallback risk unverified; no toolchain install. |
| Real-host — real local + distinct non-local scope | **pending (manual/human-attended)** — needs second real non-local server. |
| Visual backstops (narrow/sidebar resize, theme/high-contrast, RTL/LTR, reduced motion) | **pending (manual/human-attended)**. |
