---
phase: "01"
slug: "feature-crate-foundation-registry-model"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-27"
---

# Phase 01 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| persisted JSON document -> tolerant model decode | Untrusted/corrupted persisted fields cross into `WorkspaceRegistry` decode; no filesystem or network input | `entries`, `scrollTop`, `expanded`, `version` |
| user path input -> normalization/identity | Empty/whitespace/relative/malformed paths and separator/drive/UNC/case variants cross into registration, remove, rename, and decode | directory strings |
| Story fixture -> interactive evidence | Fixture uses neutral paths and in-memory `persists() == false` host; must not leak personal paths or masquerade as real-host evidence | fixture paths, displayed JSON |
| workspace manifest -> feature crate dependency | Cargo manifest and pinned Rune rev define supply-chain and layer isolation | crate dependencies |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-01-01 | Tampering / Denial of Service | `model.rs` tolerant decode (`from_json`, `decode`) | high | mitigate | Per-record `Option` filtering, finite/range checks for numbers, `expanded` per-entry/whole-object fallback, missing/unknown version tolerated, no `unwrap`/panic; Story `Damaged document` variant plus whole-corrupt and legacy-missing triggers demonstrate recovery | closed |
| T-01-02 | Spoofing / Tampering | `path.rs` normalization/identity and `decode` duplicate handling | medium | mitigate | Pure syntactic `HostPlatform` normalization; filter invalid records before `seen`; D-05 first valid duplicate wins; reject empty/whitespace/relative/NUL; alias limitation documented; Story `Path boundaries` covers drive/UNC/POSIX case/duplicates/rejected paths | closed |
| T-01-03 | Tampering / Repudiation | `model.rs::remove` no-op path and `expanded` map | medium | mitigate | Early return before any key change for unregistrable, already-removed, and unmatched inputs; only first valid removal sets `removedAt` and removes its own normalized expanded key; Story `No-op guard` preserves orphan expanded key; no orphan cleanup added | closed |
| T-01-04 | Information Disclosure | Story fixture, crate docs, diagnostics | medium | mitigate | Neutral fixture paths only, no env/path logging, no real session IDs/credentials; private-strings guardrail 0 errors | closed |
| T-01-05 | Tampering / Elevation | Feature manifest, Cargo.lock, pinned `anomalyco/rune` rev | high | mitigate | No new third-party dependencies; feature depends only on existing layer/Rune workspace crates and `serde_json`; guardrails single-rev-pin and arch-check pass; pinned Rune rev unchanged | closed |
| T-01-SC | Tampering | Any npm/pip/cargo package install | high | mitigate | No package installation in Phase 1; commits touched only `model.rs`, `path.rs`, and Story | closed |

*Status: open · closed · open below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-27 | 6 | 6 | 0 | gsd-security-auditor (ASVS L1 grep-depth; register authored at plan time) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-27
