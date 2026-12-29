---
phase: 03-registry-sidebar-interactions-persistence
plan: 01
gate: early-real-host-persistence
status: partial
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

Therefore the originally anticipated missing `wasm32-unknown-unknown` target is **not** a blocker for `packages/desktop` (its pinned 1.99.1 toolchain has it and `web.ps1 -Check` passed). The served Web real-host gate was initially blocked by: (a) missing `wasm-bindgen` CLI (must match `Cargo.lock`'s `wasm-bindgen`), and (b) missing served bundle in `packages/desktop/target/web`. **Update (later 2026-12-27, see §6):** `wasm-bindgen-cli 0.2.129` was installed and the debug served bundle was built at `packages/desktop/target/web`; Web local-scope localStorage reload was then observed. The known Windows/wasm platform fallback risk was **confirmed in practice**: `HostPlatform::current()` returns `Linux` on `wasm32`, so Windows-style paths selected/registered in Web are rejected by `registrable` (`path.rs:22-40`; adapter comment `workspace/registry.rs:28-31`). This caveat remains a Web-gate limitation, not a full pass.

---

## 3. Real-Host Evidence (attended/manual; all items pending or blocked)

**Current overall status:** Native SQLite gate is **partially observed (agent-driven synthetic input; see §4–§7)** and remains `human_needed` overall because the full attended visual/interaction/scope matrix is incomplete; Web localStorage gate is **partially observed with Windows/wasm platform caveat** (§6 — local scope seeded POSIX fixtures, reload/no-change/scroll/fold/rename/remove/mode-off observed; Windows path registration fails under WASM Linux fallback; Web non-local scope switching not exercised); real local + distinct non-local server scope isolation was **observed on the native host** via a separate HTTP server on port 8799 (§6, synthetic-attendance caveat); visual backstops are partly observed (`right-click`/`Shift+F10` menus, row fold, Rename/Remove dialogs, 1000px Narrow path, 136pt minimum sidebar width) and otherwise `pending (manual/human-attended)`. `IN-03` clamp restore was re-tested with synced boot cache after fix and preserved the saved offset (§7). No full real-host pass is claimed.

The §3.1 checklist rows below preserve the original pre-session `pending (manual/human-attended)` labels; observed items from the subsequent agent-driven native session are recorded in §4–§5 and the remaining items are listed there. Same-value/no-change SQL observations must still be paired with the code write-gate audit because SQL only updates a row when `value` differs from the excluded value.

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
| Real-host — native SQLite full-exit/restart | **partially observed (agent-driven synthetic input, §4–§7)** — seeded cold start, add/auto-expand, rename, remove/restore, drag reorder, collapse/expand, `scrollTop > 0` restore, no-change duplicate/unchanged/cancel session, mode-off unchanged rows, right-click/Shift+F10 menus, row fold, quick-new draft, empty/whitespace Save-disabled, same-value top-scroll no-write, 136pt min sidebar width and synced-boot `IN-03` oversized-scroll preservation observed on real native host; full manual visual matrix and remaining no-op/theme/RTL/reduced-motion items still pending. |
| Real-host — Web localStorage reload | **partially observed with Windows/wasm caveat (§6)** — `wasm-bindgen-cli 0.2.129` installed, debug served bundle built, local-scope POSIX seed reload/scroll/fold/rename/remove/no-change/mode-off observed in isolated headless Edge; Windows paths from picker rejected because wasm32 uses Linux `HostPlatform` fallback; Web non-local scope switching not exercised; not a full pass. |
| Real-host — real local + distinct non-local scope | **observed on native host (agent-driven synthetic input, §6)** — local sidecar + separate `opencode serve` HTTP server on port 8799 connected as `remote-8799`; two independent SQLite rows (`workspace-registry.v1` and `http://127.0.0.1:8799\0workspace-registry.v1`), scoped rows/titles/expanded/scrollTop restored on switching, no cross-scope title/order mutation observed; not substituted with two local sidecars. |
| Visual backstops (narrow/sidebar resize, theme/high-contrast, RTL/LTR, reduced motion) | **partially observed / pending** — 1000px window showed official Narrow path with Registry sidebar hidden cleanly (§6); full 136–640pt sidebar resize, light/dark/high-contrast, RTL/LTR, reduced-motion matrices remain **pending (manual/human-attended)**. |

---

## 4. Real-Host Native Observations (2026-12-27, scripted-input session on isolated RUNE_DIRS_ROOT)

These are actual native-host observations from `packages/desktop/target/debug/opencode-desktop.exe --live` with `RUNE_DIRS_ROOT=D:\rune-verify\scratch`, neutral dirs `D:\rune-verify\folder-a` / `folder-b`; input was performed through scripted Windows UI events, not by a human observer. They are recorded as real-host observations, not as Story/build evidence.

| Observed check | Result |
|---|---|
| Mode selected/persisted | Settings card selected `自定义侧边栏`; SQLite `settings.v3.navigation.mode = "registry"`, `sidebarSort = "recent"` unchanged |
| Add local folder via native picker | `folder-a` and `folder-b` registered and auto-expanded (`expanded` keys written) |
| Rename local title | `folder-a` renamed to `本地项目A` via Rename dialog; SQLite entry title persisted `本地项目A` |
| Remove + restore | Removed `本地项目A` (Remove dialog default Cancel/confirm); re-added `folder-a` via picker; original title `本地项目A`, original order/createdAt restored |
| Drag reorder | Dragged `folder-b` above `本地项目A`; SQLite order persisted `folder-b = 0`, `folder-a = 1`; createdAt values unchanged |
| Collapse deletes key | Collapsed `folder-b`; SQLite `expanded` contains only `D:/rune-verify/folder-a: true` (no `folder-b` key, no `false`) |
| Normal full quit/write-back | Closed window and clicked `退出` on the close confirmation; process exited; SQLite row `state(name='opencode.global.dat', key='workspace-registry.v1')` had `updated_at=1798371321323` and persisted JSON |
| Restart restore | Relaunched with the same `RUNE_DIRS_ROOT`; sidebar restored `folder-b` (order 0, collapsed) and `本地项目A` (order 1, expanded) with persisted title/order/collapse; SQLite value matched pre-exit |
| No-change cold start | Relaunched and normally exited without user changes; `workspace-registry.v1` row kept the same `updated_at=1798371321323` and identical JSON value (`entries`, `scrollTop=0`, `expanded`) |
| Mode-off / other observations | Not exercised in this native session (official mode-off zero-read/write and pointer/keyboard/visual matrix checks remain pending) |
| `scrollTop > 0` persistence | Not exercised because only two entries were registered and the list did not overflow; remains pending |

Remaining pending/blocked real-host items: `scrollTop > 0` with enough neutral `scroll-NN` dirs, Web localStorage reload (missing wasm-bindgen/served bundle; Windows/wasm platform caveat), real local + distinct non-local server scope isolation, full pointer/keyboard/Shift+F10/dialog-focus visual checks, narrow-width/sidebar resize, theme/high-contrast, RTL/LTR and reduced-motion matrices.

---

## Agent-driven native real-host observation (2026-12-27)

This session was executed on the actual built native host (`packages/desktop/target/debug/opencode-desktop.exe --live`) with isolated `RUNE_DIRS_ROOT=D:\rune-verify\scratch`, using synthetic pointer/keyboard automation only to operate the UI. It is recorded as **real-host evidence with synthetic-attendance caveat**, separately from model/Story and build/check evidence; it does not claim manual human observation for unlisted items.

### Setup observed
- Isolated scratch root: `D:\rune-verify\scratch`; native DB relative path: `<RUNE_DIRS_ROOT>/data/rune-opencode/opencode.sqlite`; DB file present.
- Neutral directories registered through the official folder picker: `D:\rune-verify\folder-a` and `D:\rune-verify\folder-b` (no `scroll-NN` directories created, so scroll overflow was not exercised).
- Settings → Preferences → General → Layout: selected `自定义侧边栏`; `settings.v3.navigation.mode = "registry"` persisted in isolated SQLite; existing `sidebarSort = "recent"` preserved.
- Native SQLite `state` row for Registry: `name = 'opencode.global.dat'`, `hex(key) = 776F726B73706163652D72656769737472792E7631` (`workspace-registry.v1`).

### Operations observed
- Added `folder-a`, then `folder-b`; both rows appeared auto-expanded in the sidebar.
- Renamed `folder-a` via more menu → Rename → typed `本地项目A` → Enter; title updated immediately and persisted.
- Removed `本地项目A` via more menu → Remove workspace → confirmation dialog (explains sidebar-only removal; Cancel/confirm focus visuals observed) → confirmed; row disappeared. Re-added `folder-a` via Add local folder → restored original local title `本地项目A` (and original order/createdAt in persisted document) without duplicate row.
- Dragged `folder-b` above `本地项目A`; sidebar order became `folder-b` then `本地项目A`.
- Collapsed `folder-b` (chevron state changed; `expanded` lost its key) and left `本地项目A` expanded.
- Normal full quit via titlebar close → “OpenCode 会在后台保持运行” confirmation → `退出`; process exited normally (no force-kill).

### Persisted document observed after normal exit
```json
{
  "version": "workspace-registry.v1",
  "entries": [
    {"directory": "D:/rune-verify/folder-a", "title": "本地项目A", "order": 1, "createdAt": 1798370701586},
    {"directory": "D:/rune-verify/folder-b", "title": "folder-b", "order": 0, "createdAt": 1798370816611}
  ],
  "scrollTop": 0,
  "expanded": {"D:/rune-verify/folder-a": true}
}
```
- SQLite `updated_at = 1798371321323` for the Registry row.
- Relaunched the same isolated native host; sidebar restored `folder-b` (collapsed) first and `本地项目A` (expanded) second, matching the document.
- Closed the relaunched host normally with **no user changes**; Registry row remained byte-for-byte identical and `updated_at` remained `1798371321323` (cold-start existing-document preservation / no-change startup write-free observed).

### Remaining pending / blocked for Phase 3 gate
- Scroll persistence with `scrollTop > 0`: **pending** — no neutral `scroll-NN` directories were added and no overflow scroll was exercised (`scrollTop` stayed `0`).
- Broader no-change operations (duplicate visible add, unchanged/empty rename, repeated remove, invalid path, same-value scroll/collapse) after write-behind settle: **pending** apart from the no-change cold-start observation above.
- Web served localStorage reload gate: **blocked/pending** (missing `wasm-bindgen` CLI and served `target/web` bundle; toolchain intentionally not installed).
- Real local + distinct non-local server scope isolation: **pending** (requires second real non-local server and attended scope switching).
- Narrow-width/sidebar-resize, theme/high-contrast matrix, RTL/LTR matrix, reduced-motion, keyboard pointer interactions outside the above: **pending (manual/human-attended)**.

Overall gate status remains **human_needed / partial real-host observation**, not passed; `03-VERIFICATION.md` remains `human_needed`.

---

## 5. Extended Agent-Driven Native Real-Host Observations (2026-12-27)

Executed on the same real native host (`packages/desktop/target/debug/opencode-desktop.exe --live`, `RUNE_DIRS_ROOT=D:\rune-verify\scratch`) with synthetic Windows pointer/keyboard automation only; no force-kill was used. This complements §4 and supersedes the §4 “scrollTop > 0 pending” item. It remains real-host evidence with synthetic-attendance caveat, not manual/human-attended evidence and not Story/build evidence.

### Extended setup

- Added neutral directories `D:\rune-verify\scroll-01` … `scroll-12` through the official native folder picker; all auto-expanded. Registry document had 14 entries (`folder-a`, `folder-b`, `scroll-01`…`scroll-12`).
- The sidebar overflowed and became actually scrollable (14 entries expanded); this made `scrollTop > 0` observable instead of clamped at `0`.
- Normal exit was again titlebar close → “OpenCode 会在后台保持运行” confirmation → click `退出`; process exited normally.

### Observed extended checks

| Observed check | Result |
|---|---|
| `scrollTop > 0` write | After adding overflow rows and wheel-scrolling the sidebar to the bottom (`scroll-07`…`scroll-12` plus `添加本地文件夹` visible), SQLite row `state(name='opencode.global.dat', key='workspace-registry.v1')` persisted `"scrollTop":515.8333129882812` with 14 entries; `updated_at=1798371981079`. |
| `scrollTop > 0` restore across full exit/restart | Relaunched the same isolated host; the sidebar restored the same scroll position (showing `scroll-07` partial at top, then `scroll-08`..`scroll-12`, and the add button). |
| No-change restart with nonzero scroll | Relaunched and normal-quit without any user change: `updated_at` stayed `1798371981079` and `scrollTop` stayed `515.8333129882812`; the stored document was unchanged. |
| Rename dialog unchanged save | More menu → `重命名工作区` dialog opened with the title prefilled and selected (`scroll-12`); pressing Enter without changes closed the dialog and changed no registry value. Earlier session also observed the same unchanged prefill/selection for `本地项目A` and Escape closed the dialog with no change. |
| Duplicate visible add | With `folder-a` already registered, opened Add local folder picker and chose `folder-a` again; no duplicate row appeared and the list stayed at 14 entries. |
| Remove dialog cancel | More menu → `移除工作区` opened the native overlay dialog titled `移除工作区` with explanation text (`仅从自定义侧边栏移除 … 文件夹、会话和数据不会被删除；再次添加该文件夹即可恢复。`), `取消` and danger-styled `移除工作区` buttons. Pressing Escape closed the dialog and the row remained (no registry change). |
| Clean no-change session zero-write comparison | Baseline before a no-change session: `updated_at=1798372150841`, value SHA-256 `910c176ab406dcdb34345633e07c0b5622eebc815f63ab8e6b3a7e8483c4ab7b`, `scrollTop=515.8333129882812`, 14 entries. In one session performed duplicate add of `folder-a`, unchanged Rename save on `scroll-12`, and Remove-dialog Escape cancel; waited ~2.5 s, normal-quit, then SQLite row had the **same** `updated_at=1798372150841` and identical SHA-256. (SQL only updates a row when `value` differs; pair with the write-gate code audit.) |
| Right-click context menu | Right-click on the `scroll-12` row in the running sidebar opened the row menu (`重命名`, `移除工作区`). |
| Row click/fold observation | A left click on the `scroll-12` row header collapsed/expanded fold state: chevron changed and scroll-12 lost its `"expanded": true` key; final SQLite had 14 entries and 12 `expanded` keys (the `scroll-12` key was gone). |
| Keyboard `Shift+F10` menu | After the row was focused, pressing `Shift+F10` opened the same row menu (`重命名`, `移除工作区`); Escape closed it. |
| Final state after interaction session | Normal exit; SQLite `workspace-registry.v1` row `updated_at=1798372466546`, `scrollTop=488.83331298828125`, 14 entries, 12 expanded keys (row focus/scrolled-into-view changed scrollTop from 515.8333 to 488.8333). |

### Still pending / blocked after the extended session

- Remaining no-change operation probes: repeated remove of an already-removed row, malformed/invalid path selection, exact same-value scroll/collapse triggers, empty/whitespace rename Save-disabled behavior (visual disabled state not confirmed), and official project/session isolation assertions beyond the registry document.
- Web served localStorage reload gate: **blocked/pending** — missing `wasm-bindgen` CLI matching `Cargo.lock` and absent `packages/desktop/target/web` served bundle; Windows/wasm `HostPlatform::current()` fallback caveat remains unverified; no toolchain was installed.
- Real local + distinct non-local server scope isolation: **pending (manual/human-attended)** — requires a second real non-local server and scope switching; not substituted with two local/sidecar endpoints.
- Full visual/interaction matrices: narrow-width/sidebar resize (136–640pt), light/dark/high-contrast themes, RTL/LTR, reduced-motion, complete keyboard Tab/arrow/Home/End/focus restoration matrix, quick-new draft opening (ACT-05), removal reachability via official search/Inbox/deep links (ACT-04), and official project/session untouched assertions remain pending or only partially observed. No full Phase 3 pass is claimed; `03-VERIFICATION.md` remains `human_needed`.

---

## 6. Agent-Driven Extension: Web Bundle, Non-Local Scope, Mode-Off and Narrow-Path Observations (2026-12-27)

All operations below were agent-driven synthetic-input real-host observations, not manual/human-attended acceptance. They do not upgrade model/Story or build/check evidence. No personal paths, credentials, session IDs, or hostnames are recorded; isolated neutral roots were used.

### Toolchain and served Web setup

- Installed `wasm-bindgen-cli v0.2.129` (`cargo install wasm-bindgen-cli --version 0.2.129 --locked`, matching `Cargo.lock`'s `wasm-bindgen 0.2.129`; this was done after the user explicitly asked to complete all feasible verification items).
- Built the debug served bundle in `packages/desktop` with `pwsh scripts/web.ps1 -Dev -NoServe` → `packages/desktop/target/web` (`app_bg.wasm 212,482,295 bytes`).
- Served it locally with `pwsh scripts/web.ps1 -NoBuild -Port 8790`; opened in an isolated headless Edge profile with WebGPU/remote debugging at `http://127.0.0.1:8790/?server=http%3A%2F%2F127.0.0.1%3A8799` (password passed for connection, not recorded).
- Started a second real server via `opencode serve --hostname 127.0.0.1 --port 8799` (a separate HTTP server, not the app sidecar); added it to the isolated native app through Settings → Servers → Add server with neutral name `remote-8799`; it connected healthy and its `ServerKey`/scope was `http://127.0.0.1:8799` (non-local scope, distinct from sidecar/local).

### Native local + distinct non-local scope observations

| Observed check | Result |
|---|---|
| Two independent storage keys | Local row `state(name='opencode.global.dat', key='workspace-registry.v1')` hex `776F726B73706163652D72656769737472792E7631`; non-local row `key='http://127.0.0.1:8799\0workspace-registry.v1'` hex `687474703A2F2F3132372E302E302E313A3837393900776F726B73706163652D72656769737472792E7631`. |
| Independent documents | Local scope had 14 entries (including local `D:/rune-verify/folder-a` title `本地项目A`, order 1, and `folder-b`, `scroll-01`…`scroll-12`); non-local scope had 1 entry (`D:/rune-verify/folder-a`, title `远端项目A`, order 0, createdAt `1798373883114`) with its own `expanded` containing only that directory; `scrollTop` separate (`0` vs local nonzero). |
| Remote-scope mutations | On `remote-8799`, added `folder-a` via the in-app folder picker and renamed it to `远端项目A`; these writes appeared only in the non-local row; the local row retained `本地项目A` and its 14 entries. |
| Scope switching | Used Settings → Providers → server switcher (`remote-8799` vs local `此电脑`) to switch active server; each switch restored that scope's own rows/title/expanded view (local showed scroll rows; remote showed only `远端项目A`). Switched local→remote→local→remote and verified the independent documents persisted (`remote updated_at=1798373935287`; local `updated_at=1798373972988` after window resize/scope roundtrip; local `scrollTop=288.83331298828125`, remote `scrollTop=0`). No cross-scope title/order mutation was observed. |

### Native mode-off zero-write observation

| Observed check | Result |
|---|---|
| Disable Custom sidebar | Switched Layout card to `侧边栏`; `settings.v3.navigation.mode = "sessions"`; official sidebar showed `最近` session list instead of Registry rows. |
| Registry rows after mode-off exit | Both Registry rows retained exact earlier SHA-256/updated_at: local `updated_at=1798373972988`, SHA-256 `3686664dd3dfd1dec2777119996d05049fd74993c395d6b4e32342b942d283c3`; remote `updated_at=1798373935287`, SHA-256 `a18e1179ba5fa5bb80f1f77f77630b87e6bad8523ebedb221916a70c4eb4d46e`. |
| Mode-off cold start/no-change exit | Relaunched with mode `sessions` and closed normally without changes; both Registry rows remained byte-identical and `settings.v3.navigation.mode` stayed `sessions` (zero Registry writes; read zero verified by code audit `lib.rs:330-338`, no read trace). |
| Restore | Switched back to `自定义侧边栏`; `settings.v3.navigation.mode = "registry"` persisted; Registry rows still present. |

### Web local-scope localStorage observations (built served bundle)

| Observed check | Result |
|---|---|
| Seed + cold start | Seeded `localStorage['opencode.global.dat:workspace-registry.v1']` with neutral POSIX fixtures `/work/alpha`, `/work/beta`, `/work/gamma`; after reload the Web sidebar rendered Alpha/Beta/Gamma and the seeded localStorage value stayed byte-identical (no overwrite). |
| POSIX overflow + scroll | Seeded 14 neutral POSIX entries `/work/alpha`, `/work/beta`, `/work/scroll-01`…`/work/scroll-12` all expanded; after wheel scroll, localStorage persisted `scrollTop=361.5`; after reload the same nonzero `scrollTop` restored and the sidebar showed `scroll-04`…`scroll-12`. |
| Fold persistence / no-change reload | Clicked the `scroll-12` row header in Web → chevron collapsed, after write-behind (`~4s`) localStorage `expanded` lost `/work/scroll-12` and `scrollTop` became `334.5`; reload restored collapsed row and byte-identical localStorage (`len=1479`, SHA-256 `1571d50c2f3fd598e8ac37f17d39c14d8a41b18333ad79bb07813a1bd09d615e`), also unchanged after another no-change reload. |
| Rename dialog | Web more menu → Rename dialog for `scroll-12` opened prefilled/selected; typed `Web-12`, Enter; after write-behind localStorage entry title persisted `Web-12` while order/createdAt/expanded state stayed intact. |
| Remove confirm | Web more menu → `移除工作区` opened the overlay with sidebar-only explanation (`仅从自定义侧边栏移除 Web-12…`); confirming set `removedAt=1798374849430`, removed `/work/scroll-12` from `expanded`, left title/order/createdAt, updated `scrollTop=303.5`; localStorage length 1504 and persisted across reload. |
| Web mode-off | Set `settings.v3.navigation.mode='sessions'` via localStorage and reloaded: official `最近` sidebar shown; both `opencode.global.dat:workspace-registry.v1` (len 1504, SHA-256 `402dab9a83eebd84e7f25f2e6eafd23970882a270085552cc84aa1bf135d8c22`) and seeded non-local key (len 268, SHA-256 `852005c77a15c93c693b28abd7dd686158a2262f8ab67faf0ea39c9ed017ae18`) stayed byte-identical; restoring registry mode re-rendered the retained document. |
| Windows path registration caveat (confirmed) | On Web with the Windows-hosted server, the in-app picker showed Windows paths; selecting/entering `D:\rune-verify\folder-a` closed without adding an entry (`entryCount` stayed 14 and localStorage bytes/len unchanged). This matches `HostPlatform::current() -> Linux` on `wasm32`: `registrable` (`path.rs:70-95`) rejects Windows drive/UNC paths on wasm32, so the known platform fallback risk is real, not merely hypothetical. |
| Web non-local scope | The seeded non-local key `opencode.global.dat:http://127.0.0.1:8799\0workspace-registry.v1` stayed untouched while the Web page server scope was local; switching the Web app to a distinct non-local server scope was **not exercised** (remains pending/blocked for full Web scope-isolation pass). |

### Visual/interaction observations added

| Observed check | Result |
|---|---|
| Native Narrow path at 1000×900 | Resized native app to 1000×900; Registry sidebar hid and the official Narrow layout header (`menu` + `新建会话`) appeared with Settings content cleanly laid out; no overflow/clipping observed in that transition. Full 136–640pt sidebar resize and standard↔narrow matrices remain pending. |
| Dialog/row interactions | Rename dialog prefilled/selected and Escape/Enter cancel/unchanged-save observed on native; Remove dialog explanation/取消/danger button and Escape observed; Web Rename/Remove dialogs mirrored the overlay behavior; row header click toggles fold in both native and Web; right-click and `Shift+F10` open the row menu on native. |

### Still pending / blocked after §6

- Native SQLite remaining boundary/no-change probes not yet observed: repeated remove of already-removed row, invalid/malformed path picker input, exact same-value scroll/collapse triggers, empty/whitespace rename Save-disabled visual state, `BootedDirty` early-edit-before-Ready flow, scroll restore clamp boundary `IN-03` with late content height, and quick-new draft opening (ACT-05).
- Removal reachability via official search/Inbox/deep links (ACT-04) and official project/session untouched assertions remain pending (no sessions populated in the isolated scratch dirs; requires official session fixtures/real sessions).
- Web non-local scope switching; Windows/wasm HostPlatform fallback fix/limitation record; full visual matrices (light/dark/high-contrast, RTL/LTR, reduced motion, full 136–640pt sidebar resize, focus restore matrix, a11y tree).
- Phase 4 session projection/status/time implementation and verification are not executed at current HEAD (planning docs only per §prior session); Phase 5 acceptance/HIST evidence records remain to be executed.
- `03-VERIFICATION.md` remains `human_needed`; no full Phase 3 real-host pass is claimed.

---

## 7. Additional Agent-Driven Boundary and Interaction Observations (2026-12-27)

All observations below are synthetic-input real-host observations; no manual/human-attended visual approval is claimed. Isolated roots under `D:\rune-verify` were used; no personal paths or credentials are recorded.

| Observed check | Result |
|---|---|
| `IN-03` clamp-boundary restore (isolated copies `scratch-clamp*`) | **Initial observation invalidated as test-setup artifact:** editing only the `state` row while the app's on-disk `boot` table still held the prior document made boot phase restore stale `488.8333` and then fresh `Ready` read `99999`, writing `488.83`. Re-tested properly in `D:\rune-verify\scratch-clamp3` with `DELETE FROM boot` + seeded `"scrollTop":99999` in isolated SQLite; launched fixed build 1400×900: restore issued `saved=99999`, viewport clamped to `519.8333` (`scroll-08`…`scroll-12` visible at bottom), repeated restore settle frames were ignored, and after normal exit SQLite kept `updated_at=1798381921721` and `"scrollTop":99999`. Code fix in `lib.rs`/`state.rs` (`restore_ignore` suppress repeated restore-landed offsets until user scrolls to a different offset; preserve restore-issued across Booted→Ready hydration). **Pass for synced-boot oversized saved offset after fix;** later user scroll remains authoritative via offset change. |
| Quick-new draft (ACT-05) | Clicked the quick-new icon on the native `scroll-04` row; after returning from Settings view to the app, a draft composer opened in the official view with the folder selector showing `scroll-04` and directory `D:/rune-verify/scroll-04`. Normal exit after this session left the local Registry row unchanged (`updated_at=1798373972988`, SHA-256 `3686664dd3dfd1dec2777119996d05049fd74993c395d6b4e32342b942d283c3`, `entries=14`, `scrollTop=288.83331298828125`); no Registry mutation observed from quick-new. Layout/draft state changed through the official flow as expected. |
| Rename empty/whitespace Save-disabled | Opened Rename dialog for `scroll-03`; clearing the prefilled title to empty left `保存` visually gray/disabled; typing three spaces kept `保存` gray/disabled; pressing Escape canceled and left the document unchanged in that session. |
| Same-value top scroll no-write | With local Registry saved at `scrollTop=0` and row baseline `updated_at=1798379117747`, SHA-256 `f4045e963cd80dd64ea00363661d7b45c983e97721f3e38cfe24b6894addffab`, launched native host and wheel-scrolled upward at the top (positive delta, offset stays `0`), waited ~2.5s, normal window close. Row remained byte-identical with same `updated_at` and `scrollTop=0`; same-value scroll branch did not write. |
| Sidebar resize minimum | Dragged the native sidebar resize handle left; sidebar reached minimum width (~136pt; screenshot showed titles truncated to a single fragment while quick-new/more trailing buttons stayed visible without overlap, add-folder action still reachable below). Max 640pt drag was not successfully captured by automation and remains pending. |
| Sidebar drag side effect | The resize-interaction session ended with the local Registry row updated to `scrollTop=0` (`updated_at=1798379117747`, SHA-256 `f4045e963cd80dd64ea00363661d7b45c983e97721f3e38cfe24b6894addffab`, entries 14) after UI interaction; this was the baseline for the same-value top-scroll observation above. |

### Remaining items after §7

**Executable but not yet completed in this environment:**
- Native/Settings visual matrices not yet exercised: light/dark/high-contrast themes, RTL/LTR language layout, reduced-motion mode, sidebar maximum 640pt drag, full keyboard Tab/Up/Down/Home/End/focus-order matrix, and visual focus-restoration confirmation after every dialog close path. These require attended visual inspection and/or more UI driving than performed here.
- Removal reachability (ACT-04) and official project/session untouched assertions: the isolated scratch directories contain no official sessions/messages; verifying official search/Inbox/deep-link reachability requires an isolated real session (or official fixture data) in a removed directory and was not executed.
- `BootedDirty` early-edit-before-Ready flow: requires deterministic injection of a user edit during the narrow startup hydration window; not reliably exercised via synthetic UI automation (code-audited only).
- Repeated remove of an already-removed row and invalid/malformed path picker input: not reachable through normal UI because removed rows disappear and the native Windows picker rejects nonexistent/relative paths before Registry input; covered by model/Story and code audit, not live UI.
- Web non-local scope switching: Web page server is treated as local scope; switching Web to a distinct non-local server scope needs the second server added/switched in the Web UI and was not exercised. The Windows/wasm `HostPlatform::current() -> Linux` path rejection also remains an implementation limitation (reproduced §6).
- Phase 4 implementation/verification: Phase 4 code is not executed at HEAD (only planning docs), so Phase 4/retained Phase 5 acceptance rows remain blocked on Phase 4 execution and verification.
- HIST-01..05 live copy/fork/revert/Undo/snapshot flows: require a real conversation/session (and snapshot-enabled local Git workspace) plus attended/isolated real-host interaction; not executed; planning docs only.

**Blocked / cannot be marked passed:** Web full served localStorage pass (Windows/wasm path registration defect; Web non-local scope pending), full attended visual/theme/RTL/reduced-motion matrix (requires human visual judgment), Phase 4/Phase 5 completion (missing Phase 4 implementation/verification). Overall Phase 3 gate remains `human_needed`; `03-VERIFICATION.md` is not upgraded.

---

## 8. Additional Agent-Driven Real-Host Verification — Current Build (2026-12-29)

All results below are **real-host observations with synthetic-attendance caveat** (agent-driven UI input or real storage/server inspection), not manual/human-attended visual acceptance and not Story/build evidence. No production source was modified; no git add/commit/checkout/reset/stash ran; helper scripts were temporary and removed. Evidence paths are relative to the approved temp root (`<temp>/phase3-verify/...`, neutral relative paths only; credentials omitted/redacted, neutral fixture paths and `ses_p3v_*` IDs, scratch root `D:\rune-verify\phase3v`).

**Build under test:** native `packages/desktop/target/debug/opencode-desktop.exe --live --language zh`, size 255,972,864 bytes, mtime `2026-12-29 00:07:41`, SHA-256 `6c9d8f8f3ab8c7f04497324b410ee4b967e4d40e65a8730f5df7e748547fe4b4` (current tree including uncommitted 04-02 `state.rs`/`lib.rs`/`row_view.rs` edits; HEAD `dae1c7f3ba`). Web: existing `packages/desktop/target/web` bundle (built `2026-12-27 20:12`; includes Phase 3 commits `b6a44316b4`/`9df43142ef`; predates `78e0c81e93` IN-03 fix and Phase 4; not rebuilt). Isolated endpoints: local `opencode serve --service` 127.0.0.1:18813, remote HTTP `opencode serve` 127.0.0.1:18814, Web page server 127.0.0.1:18815, each with separate isolated env/DB; Web served by `bun scripts/web-serve.ts target/web 8790` (equivalent to `pwsh scripts/web.ps1 -NoBuild -Port 8790`).

### 8.1 Web served local + distinct non-local scope switching

**Command/evidence:** isolated headless Edge profile + CDP (temp script removed); evidence `<temp>/phase3-verify/evidence/web-scope-switch-report.json`; screenshots `wscope-01-local-loaded.png` … `wscope-08-after-reload.png`. Seeded neutral POSIX docs: local `opencode.global.dat:workspace-registry.v1` (Alpha/Beta, expanded `/work/alpha`), non-local `opencode.global.dat:http://127.0.0.1:18814\u0000workspace-registry.v1` (Remote Alpha/Remote Beta, expanded `/work/remote-alpha`), `opencode.global.dat:server` with remote-18814 + used project ID, `settings.v3.navigation.mode=registry`; loaded `/?server=http%3A%2F%2F127.0.0.1%3A18815&password=[redacted]&language=en`.

| Step (exact observed localStorage/UI) | Result |
|---|---|
| Initial local load | Both keys present; sidebar rendered `Alpha` (expanded, `No sessions yet`) and `Beta` from local key. Local `len=227`, SHA-256 `cecad48ee69ddeebf4d81a676a828958c53ceaaed1bf65dd5fa6c29321c52ca2`; non-local `len=264`, SHA-256 `f84dd8f84cad23d9dd535164c192cbedd76d1dee7af8a6143f9725ae2a4500a4`; both equal seed. |
| Switch to remote via project switcher (search `remote-alpha`, Enter) | Sidebar rendered `Remote Alpha` (expanded) and `Remote Beta` from non-local key; both docs unchanged (same hashes as seed). |
| Collapse `Remote Alpha` header | Only non-local key changed: `len=249`, SHA-256 `bd64954868d41593c780a40f12688d92db617973e58b5170da56386801711a83`, `expanded:{}`; local key byte-identical (`cecad48…`). |
| Switch back to local via project switcher (filter `dirs\alpha`, Enter) | Sidebar rendered local `Alpha`/`Beta`; both hashes unchanged from prior step. |
| Expand local `Beta` | Only local key changed: `len=255`, SHA-256 `1250b688df54d3622478716237d55c94a03277fb7489e4c2ff721852d16cb9f7`, `expanded:{"/work/alpha":true,"/work/beta":true}`; non-local byte-identical (`bd649548…`). |
| Page reload (9 s wait) | Both keys byte-identical to prior step; local view restored `Alpha`/`Beta` expanded; no overwrite/no cross-scope mutation. |

**Windows/wasm caveat:** this run used seeded POSIX paths consistent with the confirmed Windows/wasm limitation (`HostPlatform::current()` → Linux on wasm32; Windows drive/UNC paths from the picker rejected by `registrable`, reproduced §6, not re-triggered here). **Result:** Web local vs non-local NUL-scoped key switching, independent mutations and reload preservation **observed** on the existing served bundle; platform path-rejection limitation remains; attended browser acceptance still pending.

### 8.2 Native SQLite full-exit/restart + local + distinct non-local scope isolation (current build)

**Command/evidence:** isolated `RUNE_DIRS_ROOT=D:\rune-verify\phase3v\native-persist\rune`, shared isolated local sidecar env (`http://127.0.0.1:18813`), remote `http://127.0.0.1:18814`; evidence `<temp>/phase3-verify/evidence/native-persist-report.json`; screenshots `native-persist-01-cold.png` … `native-persist-05-final-restart.png`. Seeded local key `workspace-registry.v1` titles `Local Alpha`, `Local Beta`, `Local Sub`, `Many` (expanded alpha/beta; many false) and non-local key `http://127.0.0.1:18814\0workspace-registry.v1` titles `Remote Alpha B`, `Remote Beta B` (expanded remote-alpha); `settings.v3.navigation.mode=registry`; `boot` cleared. Seeded local `updated_at=1798503261492`, SHA-256 `f4d07ddb0b5d973048b7e0e91df6e5e0acf5ef0887764bd7eae26ec19e30c612`; non-local `updated_at=1798503261592`, SHA-256 `08d58bc21bf1602ef8c42113ac3a66296892b5f9aa16f40151f996628314ac6d`.

| Observed check | Result |
|---|---|
| Cold start, no user change, normal quit | 4 local headers rendered exact labels/expanded; waited 6 s; titlebar close → quit confirmation → **exit 0**. Offline SQL: both rows byte-identical and same `updated_at`, mode `registry` (cold-start preservation/no-write confirmed). |
| Restart + local mutation + remote switch/fold + return | Restart restored 4 local headers. Expanded `Many` via UI (`expanded` adds `D:/rune-verify/phase3v/dirs/many:true`). Switched via draft project picker option `psw-project:http://127.0.0.1:18814:` → sidebar showed `Remote Alpha B`/`Remote Beta B`; collapsed `Remote Alpha B`; switched back via `psw-project:sidecar:` → local view still `Many` expanded. Normal quit **exit 0**. |
| Offline SQL after roundtrip | Two distinct keys: local hex `776F726B73706163652D72656769737472792E7631` (`key_len=21`), non-local hex `687474703A2F2F3132372E302E302E313A313838313400776F726B73706163652D72656769737472792E7631` (`key_len=44`, contains NUL). Local doc: 4 titles preserved, `expanded` `{alpha:true,beta:true,many:true}`, no remote keys, `updated_at=1798503283070`, SHA-256 `03b5209e52251f31c4baa1e6a0ac5842d46e11bd39decb68b4001ec12e1f5f9b`. Non-local doc: titles preserved, `expanded:{}` (remote-alpha key removed, never `false`), `updated_at=1798503292554`, SHA-256 `27f2d17918ddc651d464c37223709ad54b2ff11bcc1259e3143731aed4f717c3`. Mode `registry`. No cross-scope titles/order/expanded mutation. |
| Final restart + no-change quit | Restored local headers with `Many` expanded; normal quit **exit 0**; both rows byte-identical with unchanged `updated_at`/hashes. |

**Not live-observed (honest pending):** repeated remove of an already-removed row and invalid/malformed path picker input are unreachable through normal UI (removed row absent; native picker rejects invalid/nonexistent paths before Registry) — covered by model/Story (`No-op guard` `t`/`xx`, `Path boundaries`) + code audit. `BootedDirty` early-edit-before-Ready remains not deterministically reachable via ordinary UI — code-audit only (`lib.rs:57-165,170-232`), pending.

### 8.3 IN-03 late-content-growth scroll boundary (current build)

**Command/evidence:** `<temp>/phase3-verify/evidence/native-scroll-boundary-report.json`, `native-scroll-boundary-final.png`. Seeded local doc entries `Growth` (expanded, 45 sessions in dir) + `Alpha`/`Beta` collapsed, `scrollTop:420`, `updated_at=1798503349459`, SHA-256 `40b1b553bc2f5de554cf12630e638d2d1ba2f0c43af00761cb3ee0d274e15973`. Inspector tree sampled every ~150 ms for 11 s.

**Observed:** at t=0.0 s only 3 workspace headers mounted, 0 session rows; scroller rect `[11,178,226,686]`, `Growth` header y=243.5 (viewport at top; saved 420 could not fit). First session rows mounted by t=0.228 s (45 rows, Growth header y=243.5, first row y=274.5 unchanged through t=10.81 s). **The viewport stayed at top (offset 0) after content grew beyond the saved offset; no automatic late-content-growth retry occurred.** Normal quit exit 0; SQLite row remained byte-identical to seed (`scrollTop:420`, same SHA-256/updated_at, mode `registry`). **Result:** saved offset **not overwritten** by clamped mount offset (preservation observed), but “restored once content height suffices” was **not observed automatically**; late-growth retry behavior remains an open limitation/pending (matches code-audit note in `03-VERIFICATION.md`).

### 8.4 Removal reachability ACT-04 + official project/session untouched (current build)

**Command/evidence:** `<temp>/phase3-verify/evidence/native-removal-report.json`; screenshots `native-remove-01-before.png` … `native-remove-06-search-opened.png`. Isolated `native-remove/rune`; local doc `Alpha Reachability` (alpha dir expanded) + `Beta Keep`; local server fixture 79 sessions including `ses_p3v_a1`/`a2`/`a3` in alpha dir.

- Initial sidebar rendered `Alpha Reachability` expanded with `a3`/`a2`/`a1` rows and `Beta Keep` collapsed. Tapping `registry-menu-<alpha dir_key>` opened popup items `popup-item-rename` (`重命名`) and `popup-item-remove` (`移除工作区`); tapping remove opened `registry-remove-dialog` with description `仅从自定义侧边栏移除 Alpha Reachability？文件夹、会话和数据不会被删除；再次添加该文件夹即可恢复。`, default focus `registry-remove-cancel`, buttons `取消` / `移除工作区` (`registry-remove-confirm`). Confirm closed the dialog and removed the Alpha row and session rows; `Beta Keep` remained.
- **Official untouched before vs after remove:** API session list status 200, count 79 unchanged, `a1`/`a2`/`a3` present, `a1` title `Alpha One`/directory unchanged; GET `a1`/`a2` 200 unchanged; server SQLite `session_v2` count 79 + rows SHA-256 `1b52eaddb4aee32cc8af47ceda757fca9be33e38f1989e84f82a04dbf83efd71` unchanged; `project` count 6 + rows SHA-256 `41c583bd547c955835e5427a0448f7a5fe23a66f17d91f9a2939e0ddd1c5b02f` unchanged; API projects SHA-256 `f6721e3a10f6157e77d0495ac0f55319d9730311991c61ac33823680718b2102` unchanged.
- **Official search reachability:** tapping official `search` action focused `switcher-input`; typing `Alpha One` returned option `sw-session:ses_p3v_a1` label `Alpha One`; Enter opened official tab `registry-row-open-tab:ses_p3v_a1` with `Alpha One` visible and prompt focused. After search-open, `session_v2` count/rows SHA unchanged (79 / `1b52eadd…`); `project` rows SHA changed to `6100b649…` (API projects `30dbc9cf…`), consistent with official project activity update from opening the session.
- Registry SQLite after normal quit (exit 0): alpha entry kept title/order/createdAt and has `removedAt=1798503459742`; alpha expanded key removed (`expanded:{}`); beta entry untouched; mode `registry`; row SHA-256 `f4567dad5e594ba1b805132e7da0d2f827719b6f6e61f8ab035cdd47aa8a558b`, `updated_at=1798503461759`. **Result:** ACT-04 removal reachability via official search/open and official session/project untouched **observed**; Inbox path not separately exercised; re-add restore remains §4 observation (not re-run); manual attendance pending.

### 8.5 Cross-reference: existing real-host evidence mapped to Phase 3 `human_verification`

**Source/build caveats:** `<temp>/uat04/` reports/evidence (`test4-report.json`, `t4-a11y-audit.json`, `test5-part1-report.json`, `test5-part2-report.json`, `test5-rtl-report.json`, `test5-backstops-report.json`, `test5-sw-ring-report.json`, `test6-persistence-report.json`, `evidence/t4-*`, `evidence/t5-*`, `evidence/t6-*`) and `04-UAT.md` Tests 4–6 were recorded 2026-12-28 on the Phase 4-01 HEAD binary **before** uncommitted 04-02 focus edits. `<temp>/focus02/` reports (`focus02-final-group1-report.json`, `focus02-final-case-b-report.json`, `focus02-collapse-front-report.json`, `focus02-uia-report.json`, `evidence/focus02-final-*.png`) and `04-02-SUMMARY.md` were recorded 2026-12-29 on the **current** binary. All remain synthetic-attendance, not manual human visual judgment.

| Phase 3 human_verification item | Now covered by real-host observations | Genuinely remaining / pending |
|---|---|---|
| Native SQLite full-exit/restart gate | Gate §4–§7 (seeded cold start/no-write, add/auto-expand, rename, remove/restore, drag order, collapse key delete, `scrollTop>0` restore, duplicate add, unchanged rename, Remove cancel, same-value top scroll no-write, Web-free native mode-off zero writes) + `04-UAT` Test 6 (two keys, seeded preservation, per-scope fold/restart, 3 normal exits 0) + §8.2 current-build re-confirm (cold/no-change, local+remote isolation, final restart). | `BootedDirty` early-edit (code-audit only); repeated remove already-removed + invalid picker input (Story/code-audit only); full attended manual acceptance. |
| Web localStorage reload gate | Gate §6 local-scope Web observations (seeded cold start, scroll, fold, rename, remove, mode-off, Windows path-rejection caveat) + §8.1 non-local key switching/mutations/reload on existing bundle. | Windows/wasm `HostPlatform::current()->Linux` path-rejection limitation remains (confirmed §6, not fixed); attended browser acceptance pending; Web Phase 4 session/status behavior is outside Phase 3 gate (04 Test 6 carry-over). |
| Real local + distinct non-local scope isolation gate | Gate §6 native local + HTTP 18812 server; §8.1 Web local/non-local keys isolated (`cecad…`/`bd6495…`/`1250b6…`); §8.2 current-build native 18813/18814 re-confirm with two distinct keys and independent docs. | Rapid interleaved scope/mode stress and manual/attended storage inspection pending; synthetic observations only. |
| Live interaction matrix: pointer/keyboard/focus/dialog/removal/official untouched | Gate §5/§6/§7: right-click contextmenu, Shift+F10, row fold, drag reorder, duplicate add, Rename prefill/select/Save-disabled empty+whitespace/Enter/Escape/unchanged, Remove explanation/Cancel/Escape/confirm, quick-new draft opened with folder selector/dir (no Registry mutation), 136pt min width. `04-UAT` Test 4: ArrowDown chain matches focus_order, Home/End + scroll-into-view, click/Enter/Space open without duplicate session/tab, empty row non-interactive/skipped, menu guard, 2pt focus ring, UIA labels/leaks. `04-02`+`focus02` (current build): focused unopened row deletion → owning header at 368 ms and 4 s; active-open row deletion → owning header at 378 ms and 4 s; owner collapse pointer/keyboard/action → owning header; dialog/menu guard; user-intent non-steal; regression chain/Home/End/Enter/empty row/UIA. §8.4 removal search/open reachable + official session/project rows untouched. | Dialog focus return to exact trigger after Rename/Remove cancel/confirm/outside-click and outside-click close not live-measured; workspace quick-new/more keyboard activation not separately observed; Toast failure feedback not live-injected (code-audit only); rapid stale callback/scope/mode stress and full ACT-05 draft reuse/directory-switch/focus pending; manual attendance. |
| Visual/theme/RTL/narrow/reduced-motion/a11y backstops — theme/high-contrast | `04-UAT` Test 5 (pre-04-02 build) real-host light + dark via Settings scheme select (`t5-theme-light.png`, `t5-real-dark-scheme.png`; dark bg `#080808`, title `#aeaeae`, age `#808080`), night-sky Windows contrast `RUNE_CONTRAST=night-sky` (`t5-contrast-theme-night-sky.png`/focus; `p.forced`, sidebar bg `#000000`, title/age `#ffffff`, status highlight `#d6b4fd`, 2pt focus ring; `contrast=True` audit 0 low-contrast across window), raised contrast `RUNE_INCREASE_CONTRAST=1` (`t5-raised-contrast-forced-focus.png`; title `#161616`, focus ring; 8 registry 3.78:1 `p.faint` age findings spec-sanctioned shared official token), appearance increase-contrast captures `t5-theme-light-high-contrast.png`/`t5-theme-dark-high-contrast.png`; workspace headers visible in captures. | Remove danger dialog / Rename dialog / selected workspace-row states under night-sky/raised contrast not explicitly captured; scrollbar/divider legibility not separately measured; manual visual judgment pending. |
| Visual/theme/RTL/narrow/reduced-motion/a11y backstops — RTL/LTR | `04-UAT` Test 5 full Arabic `--language ar` launch (`t5-rtl-arabic-1400.png`, `t5-rtl-arabic-focus.png`, `test5-rtl-report.json`): Registry sidebar mirrored right edge rect `[1152,0,248,874]`, workspace headers/actions mirrored, session row slot 30.0 pt from row right, age 8.0 pt from row left, slot right of age, age bidi-isolated `\u2066…\u2069`, long title truncates without overlap, 0 warnings, ArrowDown from Beta header → first visible session row with 2pt ring; Arabic title under LTR (`t5-arabic-title-ltr.png`, `Direction::Auto`). | Rename/Remove dialog and row menu RTL live layout, path/help/error text semantics, and full RTL keyboard focus order beyond ArrowDown are code-audited only/pending; manual visual judgment pending. |
| Visual/theme/RTL/narrow/reduced-motion/a11y backstops — narrow/width | `04-UAT` Test 5 sidebar widths 136 (actual 144 incl. 8pt handle), 200, 248, 640 with session-row no-overlap/age-inside/16pt slot/0 sidebar warnings (`t5-sidebar-width-*.png`; workspace headers visible in max_640 capture); narrow window 740×800 cleans to official Narrow layout (0 mounted session rows, `narrow-tabs-trigger`, 0 warnings; `t5-narrow-window-740.png`), restore 900/1400; gate §6 1000×900 Narrow path; §7 136pt workspace header truncation with trailing buttons visible. | Per-width quantitative workspace-row title measurements at 200/248 (screenshots show headers), full attended visual standard↔narrow baseline-jump judgment pending. |
| Visual/theme/RTL/narrow/reduced-motion/a11y backstops — reduced motion | Test 2 `reduceMotion=True` static working ring pixel-identical vs animating normal ring (`t2-ring-normal-vs-reduced.png`); Test 5 settled software (`--renderer cpu`/`RUNE_CPU_FIRST=only`, `reduceMotion=false`) 6 frames pixel-identical static ring (`t5-sw-clean-ring-crops.png`, `test5-sw-ring-report.json`). | Instant scroll restore, dialog transition fallback, no drag-dependent animation under reduced motion not live-observed (code-audited `reduced_motion()`/`scroll_to_instant_f64()`); manual judgment pending. |
| Visual/theme/RTL/narrow/reduced-motion/a11y backstops — a11y/UIA | `04-UAT` Test 4 + `t4-a11y-audit.json`: session-row UIA names/FullDescription, status slot/working-ring hidden (0 leaks/0 ProgressBar), empty row text non-focusable skipped, 2pt focus ring, audit `small-target` 22pt header buttons and `label-in-name` age-in-FullDescription spec-sanctioned; Test 5 night-sky glyph shapes + labels + accessible names (color not sole carrier); `focus02-uia-report.json`: 22 session buttons, 0 bad rows, 0 status/ProgressBar leaks. | Live UIA tree for workspace headers/quick-new/more buttons and dialog roles/names not separately sampled; full a11y audit not repeated across all themes/RTL; manual acceptance pending. |
| Scroll restore boundary IN-03 | Gate §7 synced-boot oversized saved `scrollTop=99999` clamped to 519.83 but preserved after fix (`scratch-clamp3`); §8.3 current-build late-content-growth sampling (0→45 rows at 0.23 s) preserved saved `420` byte-identically but did **not** auto-retry. | Automatic late-content-growth retry not observed/absent; behavior decision/fix and manual boundary confirmation pending. |
| `BootedDirty` early-edit-before-Ready | None (only code audit `lib.rs`/`actions.rs`; Story model evidence). | Not deterministically reachable through UI; still pending code-audit-only real-host timing observation. |

**Overall Phase 3 gate after §8:** still **partial / `human_needed`**; §8 closes the earlier Web non-local scope-switch and ACT-04 removal-reachability gaps synthetically, re-confirms native SQLite/scope isolation on the current binary, and newly records the IN-03 late-growth retry gap honestly. Remaining pending/blocked: manual/human-attended visual and interaction acceptance, Web Windows/wasm platform limitation + attended browser gate, `BootedDirty`, repeated-remove/invalid-picker live paths, late-growth scroll retry, dialog focus-return/outside-click/Toast/RTL-dialog/reduced-motion remainder; `03-VERIFICATION.md` is not modified by this section.
