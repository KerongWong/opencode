---
phase: 01-feature-crate-foundation-registry-model
fixed_at: 2026-12-27T12:40:05Z
review_path: D:/01-project/02-opensource/opencode/.planning/phases/01-feature-crate-foundation-registry-model/01-REVIEW.md
iteration: 2
findings_in_scope: 1
fixed: 1
skipped: 0
status: all_fixed
---

# Phase 01: Code Review Fix Report (Iteration 2)

**Fixed at:** 2026-12-27T12:40:05Z
**Source review:** `D:/01-project/02-opensource/opencode/.planning/phases/01-feature-crate-foundation-registry-model/01-REVIEW.md`
**Iteration:** 2
**Fix scope:** `critical_warning` (0 Critical + 1 Warning; 4 Info findings were out of scope)

**Summary:**
- Findings in scope: 1
- Fixed: 1
- Skipped: 0
- Prior iteration findings (CR-01, CR-02, WR-01 direct-device/UNC, WR-03, WR-04) were confirmed fixed by the re-review; prior WR-02's residual removed/unregistered-order boundary is this iteration's WR-01.
- Info findings left untouched (out of scope): IN-01, IN-02, IN-03, IN-04.

## Fix Table

| Finding | Severity | Status | Files modified | Commit | Applied fix |
| --- | --- | --- | --- | --- | --- |
| WR-01 (prior WR-02 residual) | Warning | fixed | `packages/desktop/features/workspace-registry/src/model.rs` | `030bf97c6c` | `apply_order` now collects the normalized keys of currently visible records and assigns `order = index` (contiguous from 0) only to those keys present in the final input list and not repeated; valid-but-removed or unregistered directories in the input are skipped without consuming an index, while removed and unlisted records stay unchanged. |

## Fixed Issues

### WR-01: `apply_order` let removed/unregistered valid directories consume an order index

**File modified:** `packages/desktop/features/workspace-registry/src/model.rs`
**Commit:** `030bf97c6c`
**Applied fix:**
- Added `BTreeSet` import.
- `apply_order` builds `visible_keys` from entries with `removed_at.is_none()` using `directory_key(entry.directory, platform)`.
- The input loop still skips unregistrable paths and duplicate keys, and now also skips keys not in `visible_keys`, so only currently visible records present in the final list receive contiguous `next` positions starting at `0.0`.
- Updated the doc comment to state `order = index` (from 0) applies to currently visible records present in the final ordered list, with removed/unlisted records unchanged.
- No Story fixture change was required: existing Story `Sorting, fold and scroll` exercises visible-row reordering and remains valid; no automated tests were added per `packages/desktop/AGENTS.md`.

## Verification

Verification ran in the **main working tree** (`D:/01-project/02-opensource/opencode`, branch `workspace-registry-v2`, `packages/desktop` working directory) — no isolated worktree was created, per task instruction. Only `model.rs` was modified; later-phase wiring and baseline uncommitted files were left untouched.

- `cd packages/desktop && cargo check -p opencode-feature-workspace-registry --offline` — PASS
- `cd packages/desktop && cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` — PASS (zero diagnostics)
- `cd packages/desktop && cargo check -p opencode-desktop --offline` — PASS (only pre-existing warnings in unrelated crates/files)
- `cd packages/desktop && cargo build -p opencode-desktop --offline` — PASS (pre-existing warnings only)
- `cd packages/desktop && pwsh scripts/guardrails.ps1` — PASS (`guardrails: ok (14/14 passed in 1.0s)`, 93/94 effective App fields, 0 files >800, 0 cycles, 146/146 stories ordered)
- Behavioral check by inspection: for a document with visible `alpha` and removed `beta`, input `[beta, alpha]` now yields `visible_keys = {alpha}` and `positions = {alpha: 0}`, so `alpha` gets `order = 0` and removed `beta` is unchanged; an unregistered valid directory in input is likewise ignored.

## Skipped Issues

None — the only in-scope finding was fixed.

## Out-of-Scope Info Findings (unchanged)

- `IN-01` — `HostPlatform::current()` wasm32/remote-server host-platform follow-up remains a later host-wiring item (documented in `path.rs`, later-phase adapter untouched per D-01).
- `IN-02` — unused `version()` / `entry_for_key` and fixed `DOCUMENT_VERSION` write behavior.
- `IN-03` — unreachable `out == "//"` branch in `normalize_posix`.
- `IN-04` — public platform-less `WorkspaceRegistry::from_json` raw variant.

---

_Fixed: 2026-12-27T12:40:05Z_
_Fixer: the agent (gsd-code-fixer)_
_Iteration: 2_
