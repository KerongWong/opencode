---
phase: 12-owner
fixed_at: 2027-01-01T22:36:16Z
review_path: /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/12-owner/12-REVIEW.md
iteration: 1
findings_in_scope: 3
fixed: 3
skipped: 0
status: all_fixed
---

# Phase 12: Code Review Fix Report

**Fixed at:** 2027-01-01T22:36:16Z
**Source review:** /Users/kerong/Kerong/01-project/02-opensource/opencode/.planning/phases/12-owner/12-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 3
- Fixed: 3
- Skipped: 0

## Fixed Issues

### CR-01: Normalized Windows UNC paths bypass `platform_mismatch_entries` and are silently rewritten/dropped cross-platform

**Files modified:** `packages/desktop/features/workspace-registry/src/model.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** `platform_mismatch` now treats a `//server/share` spelling on a non-Win32 platform as foreign when Win32 `registrable` accepts it. Such a path is already registrable on POSIX, so it previously short-circuited the mismatch predicate and could be normalized to `/server/share` and written back, where Win32 decode would drop it. On Linux/Darwin this now raises `platform_mismatch_entries` above zero so all four whole-document write gates block while the in-memory document stays usable. The predicate doc comment now states both mismatch cases.

### WR-01: `phase_tag == 2` promotion gates on a stale boot-time mismatch count instead of the fresh stored value

**Files modified:** `packages/desktop/features/workspace-registry/src/lib.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** The `BootedDirty -> Ready` promotion branch now reads the current stored value unconditionally, recomputes `platform_mismatch_entries` and `raw_protected_keys` from that fresh value, and refreshes the scope bookkeeping fields before deciding the DC-27 write. The whole-document write is now gated on `stored_mismatch == 0 && !same`, closing the race where a concurrent foreign entry was missing from the boot-time count. Phase promotion, one read, and at most one write are preserved.

### WR-02: Impossible-state guard — redundant `other != platform` check in `platform_mismatch`

**Files modified:** `packages/desktop/features/workspace-registry/src/model.rs`
**Commit:** uncommitted (project AGENTS.md forbids `git add` / `git commit`)
**Applied fix:** Removed the redundant `other != platform` filter and replaced the hard-coded platform array with an exhaustive `other_platforms(platform)` match helper, so the current platform is excluded structurally and a future `HostPlatform` variant cannot be silently omitted. This also resolves out-of-scope Info finding IN-01 incidentally.

## Notes

- `IN-01` (hard-coded platform array) is out of scope for the default Critical + Warning fix scope, but is resolved incidentally by the exhaustive `other_platforms(platform)` helper introduced with WR-02.
- `packages/desktop/features/workspace-registry/src/path.rs` was not modified; only `model.rs` and `lib.rs` changed.
- The rebuild after these fixes invalidates the earlier 12-05 clean binary evidence at SHA-256 `a25fac7d681c3315c3ae483e2f192cf981ad2878991f16f959b7538545ebceef`; the rebuilt debug binary is `3b1debbf2786f0b345fcf2ec12ca70b343a1ed4d027a654b3718fc1ff5dc9a92`. Historical 12-05/EVR records were intentionally not edited.

## Verification

- Ran from `packages/desktop` in the main checkout:
  - `cargo check -p opencode-feature-workspace-registry --offline` — passed.
  - `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings` — passed.
  - `cargo check -p opencode-desktop --offline` — passed (pre-existing workspace warnings only; no errors).
  - `cargo build -p opencode-desktop --offline` — passed; rebuilt `target/debug/opencode-desktop` SHA-256 `3b1debbf2786f0b345fcf2ec12ca70b343a1ed4d027a654b3718fc1ff5dc9a92`.
- Did not run `cargo test` (forbidden by `packages/desktop/AGENTS.md`).

---

_Fixed: 2027-01-01T22:36:16Z_
_Fixer: gsd-code-fixer workflow (executed in primary session)_
_Iteration: 1_
