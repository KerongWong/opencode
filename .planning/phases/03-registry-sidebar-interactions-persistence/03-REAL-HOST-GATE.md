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

Therefore the originally anticipated missing `wasm32-unknown-unknown` target is **not** a blocker for `packages/desktop` (its pinned 1.99.1 toolchain has it and `web.ps1 -Check` passed). The served Web real-host gate remains **blocked/pending** by: (a) missing `wasm-bindgen` CLI (must match `Cargo.lock`'s `wasm-bindgen`), and (b) missing served bundle in `packages/desktop/target/web`. In addition, the known Windows/wasm platform fallback risk remains unverified: `HostPlatform::current()` returns `Linux` on `wasm32`, so a Windows server's Windows-style paths may be rejected by `registrable` under Web (`path.rs:22-40`; adapter comment `workspace/registry.rs:28-31`). This risk is a Web-gate caveat, not a pass.

---

## 3. Real-Host Evidence (attended/manual; all items pending or blocked)

**Current overall status:** Native SQLite gate is **partially observed (agent-driven synthetic input; see §4–§5)** and remains `human_needed` overall because the full attended visual/interaction/scope matrix is incomplete; Web localStorage gate is `blocked/pending` (missing `wasm-bindgen` CLI and served bundle); real local + distinct non-local scope gate is `pending (manual/human-attended)`; visual backstops are partly observed (`right-click` and `Shift+F10` menus, row fold) and otherwise `pending (manual/human-attended)`. No full real-host pass is claimed.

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
| Real-host — native SQLite full-exit/restart | **partially observed (agent-driven synthetic input, §4–§5)** — seeded cold start, add/auto-expand, rename, remove/restore, drag reorder, collapse/expand, `scrollTop > 0` restore, no-change duplicate/unchanged/cancel session, right-click/Shift+F10 menus and row fold observed on real native host; full manual visual matrix and remaining no-op/theme/RTL/reduced-motion items still pending. |
| Real-host — Web localStorage reload | **blocked/pending** — missing `wasm-bindgen` CLI and `target/web` served bundle; wasm32 target present in `packages/desktop` 1.99.1 toolchain; Windows/wasm fallback risk unverified; no toolchain install. |
| Real-host — real local + distinct non-local scope | **pending (manual/human-attended)** — needs second real non-local server. |
| Visual backstops (narrow/sidebar resize, theme/high-contrast, RTL/LTR, reduced motion) | **pending (manual/human-attended)**. |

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
