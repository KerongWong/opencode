---
phase: 12-owner
artifact: evl-03-host-platform
created: "2027-01-02"
status: partial
---

# EVL-03 HostPlatform DC-15 Option B Evaluation (2027-01-02)

Dated evaluation record for the `HostPlatform` DC-15 Option B boundary, the
non-persistent `platform_mismatch_entries` count, and the non-truncating write
protection across the four whole-document write gates. Verification combines
`[Code audit]` facts with an isolated native `[Real-host — synthetic-attendance]`
non-truncation probe. No production source was edited by this plan.

## Limitations and workarounds

1. **wasm32/Web `HostPlatform::current()` is always `Linux`.** On wasm32 the
   compile-target fallback in `HostPlatform::current()` (`path.rs`) selects
   `Linux`. A Windows-hosted server's drive-absolute (`D:\...`) and UNC paths are
   therefore rejected by `registrable` (Web Add picker rejects Windows paths, and
   pre-seeded Windows entries are dropped at decode), and Web only works for
   POSIX-hosted servers. No per-server platform source exists (no server-reported
   platform field on `/api/info` or `/api/location`), so this is a documented
   boundary, not fixed.
2. **Native cross-OS remote scopes use the client compile-OS flavor.** A Windows
   native client talking to a Linux remote server (or a POSIX client talking to a
   Windows remote server) calls `HostPlatform::current()` and uses the client's
   compile-OS rules; remote paths of the other OS flavor are misclassified.
3. **Workarounds (no source change in this phase):**
   - Use a native client matching the server OS for cross-OS remote scopes.
   - Use Web only for POSIX-hosted servers.
   - Avoid persisting modifications from a mismatched client on cross-OS remote
     scopes; edits on a mismatch scope are memory-only (see below).
4. **Future server-reported platform requirement (not implemented here):**
   any future server-reported platform source must resolve the platform **before
   the first decode**, **store it per scope**, and perform a **full re-decode
   before any platform switch** (never decode provisionally and flip mid-session).
   This phase does not implement it; `HostPlatform::current()` and `REG-02` source
   are unchanged.

## Non-persistent mismatch count and write protection

- **`platform_mismatch_entries` semantics:** a *non-persistent* `usize` field on
  `ScopeState` (memory-only; never in `WorkspaceRegistry`, `PartialEq`, `to_json`,
  or logs). The pure helper `model.rs::platform_mismatch_entries(value, platform)`
  counts structurally valid raw entries (`WorkspaceEntry::from_json`) that fail
  `registrable` on the current `HostPlatform` but pass `registrable` on at least
  one other `HostPlatform` variant (`Win32`/`Darwin`/`Linux`). All-platform
  garbage (relative, empty/whitespace, NUL, device/pseudo-UNC) is excluded.
- **Rebuild sites:** rebuilt from the same raw `Value` at `install`,
  `hydrate_scope` ready `0 | 1`, and `hydrate_scope` boot `0`; the
  `BootedDirty -> Ready` path preserves the boot-captured count.
- **Four whole-document write gates** (when `platform_mismatch_entries > 0`, keep
  in-memory/no-op semantics but never call `storage_write_json`):
  1. `actions.rs::commit_candidate` Ready branch — ready write gated on
     `persists && scope_state.platform_mismatch_entries == 0`.
  2. `scroll.rs::persist_user_offset` Ready branch — `to_json()`/write gated on
     `changed && scope_state.platform_mismatch_entries == 0`.
  3. `maintenance.rs::clean_orphan_expanded` — write gated on
     `removed > 0 && persists && !blocked` where `blocked = platform_mismatch_entries > 0`.
  4. `lib.rs` `BootedDirty -> Ready` promotion write — skipped when mismatch != 0
     while `Phase::Ready(candidate)` is still promoted.
- **Memory-only edit limitation:** on a mismatch scope, user edits (fold/unfold,
  rename, scroll offset, orphan cleanup) update in-memory state only and are not
  persisted; the stored `value` bytes and `updated_at` remain untouched and
  foreign entries are not truncated.
- **Unchanged surfaces:** no new UI/Toast/i18n/`notReady` surfaces were added
  (existing `notReady` toast is unchanged and unrelated); `HostPlatform::current()`,
  `REG-02` (`normalize_directory`/`directory_key`/`registrable`) and the
  `Path boundaries` Story expectations are unchanged; `remove` Locked ADR
  semantics and orphan definitions are unchanged.

## Verification

### `[Code audit]`

Current source facts (read-only audit of the frozen tree at HEAD
`1d67a967cb51bc663fc967067221d5e117628f5b` with uncommitted Phase 12 changes):

- `model.rs::platform_mismatch_entries` + private `platform_mismatch` reuse
  `WorkspaceEntry::from_json` and `registrable` across `Win32`/`Darwin`/`Linux`,
  excluding all-platform garbage.
- `state.rs` declares memory-only `ScopeState.platform_mismatch_entries: usize`
  (default `0`); it never enters `WorkspaceRegistry`/`PartialEq`/`to_json`/logs.
- `lib.rs` rebuilds it at `install`, ready `0 | 1`, and boot `0`, and gates the
  `BootedDirty -> Ready` promotion write (`if mismatch == 0`).
- `actions.rs::commit_candidate`, `scroll.rs::persist_user_offset`, and
  `maintenance.rs::clean_orphan_expanded` gate their whole-document writes as
  above; `rg` finds exactly four `host.storage_write_json(` implementation call
  lines across the feature crate (`lib.rs`, `actions.rs`, `scroll.rs`,
  `maintenance.rs`).
- `path.rs` is byte-unchanged (SHA-256
  `b0c22b408d9bc25c9fd7151e4fa85ae1e9dd47c117a34498c2c114d0189f6f2c`); protected
  baseline `shasum -a 256 -c` 23/23 OK, including `Path boundaries` Story files,
  locales, adapter, feature `Cargo.toml`, `Cargo.toml`, `Cargo.lock`.
- `HostPlatform::current()` and `REG-02` source are unchanged; zero new
  modules/dependencies/`App` fields/Story variants.

### `[Real-host — synthetic-attendance]` non-truncation probe

- **Binary:** clean binary `packages/desktop/target/debug/opencode-desktop`,
  SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`,
  matching `clean_binary_sha256` in `T/p12-verify/evl01-result.txt` (no build
  skew).
- **Isolation:** fresh `T/p12-evl03-<timestamp>` sandbox with isolated
  `RUNE_DIRS_ROOT`, scratch `OPENCODE_DB`, isolated `HOME`/`XDG_*`/`TMPDIR`;
  neutral POSIX workspace path `/work/alpha` (isolated sandbox
  `<sandbox>/runedirs/work/alpha`) plus 32 extra neutral POSIX rows
  (`<sandbox>/runedirs/work/scroll-01..32`) so the sidebar is scrollable; neutral
  Win32 foreign entry `D:/work/win-seed`; `expanded` contains both normalized raw
  keys plus one orphan key so maintenance cleanup is reachable; scratch server
  `opencode serve` on loopback with an ephemeral auth-injecting proxy; no
  personal paths/real session IDs/credentials in records.
- **Original value backup:** baseline `value` bytes exported to
  `T/p12-verify/evl03-original-value.bin` and recorded in
  `T/p12-verify/evl03-baseline.txt`; baseline SHA-256
  `2b500d3e0748b97b8a92759bc31e482fe2dcb7f51341f35bbae88f8d49ced675`,
  `updated_at` `1798700000100`, 34 entries, 3 expanded keys. Pre-seed scratch row
  was absent (fresh schema; nothing overwritten).
- **Write attempts (real interactions):** `fold_unfold_row` (tap POSIX row twice
  through `commit_candidate` Ready gate), `rename_workspace` (row menu →
  `popup-item-rename` → dialog input → Save through `commit_candidate`),
  `scroll_sidebar` (wheel over `registry-scroll`; scroll offset moved, maintenance
  trigger rect y 1286 → 726, exercising `persist_user_offset`), `maintenance_cleanup`
  (tap `registry-maintain-expanded` → confirm through
  `clean_orphan_expanded`). `add_workspace` was not observed (OS-native folder
  picker not inspect-drivable; recorded honestly as `not_observed=add_workspace`).
- **Settle and quit:** waited `settle_seconds=5` after the attempts; quit via the
  official quit path (inspect `quit {confirm:true}`, no force-kill);
  `exit_code=0`, clean exit (`signal=null`).
- **Offline read-only SQL (post-exit):** local key `workspace-registry.v1`
  (`hex(key)` `776F726B73706163652D72656769737472792E7631`, length 21), stored
  `value` SHA-256
  `2b500d3e0748b97b8a92759bc31e482fe2dcb7f51341f35bbae88f8d49ced675` (equal to
  baseline) and `updated_at` `1798700000100` (equal to baseline); both seeded
  records and the foreign `D:/work/win-seed` entry + expanded key remain intact.
- **Result file:** `T/p12-verify/evl03-probe-result.txt` records
  `observed=true`, `value_sha_unchanged=true`, `updated_at_unchanged=true`,
  `foreign_record_intact=true`, `exit_code=0`, `settle_seconds=5`,
  `clean_binary_sha256=a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`,
  `attempts=fold_unfold_row,rename_workspace,scroll_sidebar,maintenance_cleanup`,
  `not_observed=add_workspace`.
- **Sandbox cleanup:** `T/p12-evl03-*` sandbox removed after capturing results
  (0 remaining); evidence files live only under `T/p12-verify/`.

### Boundary gates (never functional pass)

- **Web `localStorage` non-truncation:** `blocked` — EVL-02 has no fresh current
  wasm/Web bundle (`wasm-bindgen 0.2.129` CLI and `pwsh` missing; `target/web`
  absent); see `12-EVL-WEB-PHASE4.md`. Web `localStorage` was not observed.
- **Web Windows-path gate:** `boundary-protected`/`blocked`/`pending` — wasm32
  `HostPlatform::current()` is always `Linux`; Web rejects Windows `D:\`/UNC
  paths. Never a functional pass.
- **Cross-OS native remote gate:** `boundary-protected`/`blocked`/`pending` — no
  cross-OS remote host available; client compile-OS flavor limitation only.

## Evidence labels and commands

- `[Code audit]`: source reads/greps listed above (`platform_mismatch_entries`,
  four write gates, `path.rs` SHA-256 baseline check 23/23 OK).
- `[Real-host — synthetic-attendance]`: isolated native probe harness
  `T/p12-verify/run_evl03.mjs` run from `packages/desktop` cwd against the clean
  binary SHA-256
  `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`; probe result
  `T/p12-verify/evl03-probe-result.txt`, baseline
  `T/p12-verify/evl03-baseline.txt`, exported bytes
  `T/p12-verify/evl03-original-value.bin`.
- `[Real-host — human-attended]`: none — agent-driven synthetic attendance only;
  no human attended rows are claimed.
- `pending`: `add_workspace` probe (OS-native picker), Web `localStorage`
  non-truncation (`blocked` by EVL-02), Web Windows-path and cross-OS gates
  (`boundary-protected`/`blocked`/`pending`).
- **Probe accounting:** this plan surfaces 3 unresolved spec-less edge-probe items
  (EVL-02 unclassified: 1; EVL-03 boundary, precision: 2); none upgraded;
  cumulative phase total remains 11 (12-02) + 2 (12-03) + 3 (here) + 10 (12-05) +
  5 (12-07) = 31, zero drops.
- **Hygiene:** no `git add`/`git commit`; staged diff empty; HEAD
  `1d67a967cb51bc663fc967067221d5e117628f5b`; no production source edited;
  `Path boundaries` Story unchanged.
