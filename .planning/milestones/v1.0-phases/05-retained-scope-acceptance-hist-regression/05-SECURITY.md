---
phase: "05"
slug: "retained-scope-acceptance-hist-regression"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-29"
---

# Phase 05 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| evidence records -> verification trust | Acceptance matrix, HIST record, archive, gate, and summary cross into verification claims; upgrading evidence classes, inventing observations, or claiming unobserved manual/live passes would misrepresent acceptance | evidence claims, statuses, requirement mappings |
| official HIST/UI/server source -> audit/regression record | Existing official copy/fork/revert/Undo flows are audited read-only; accidental source edits, a second implementation, or staging uncommitted 04-02 files into new commits could regress or misreport the baseline | official file paths, audit references, working-tree state |
| fixture/real-host observations -> docs/Story output | Neutral fixture paths/titles/IDs, redacted DB paths, and temporary evidence paths cross into planning documents; personal paths, hostnames, real session IDs, credentials, or large logs would leak | fixture paths/IDs, evidence references |
| repository/workspace -> scope and dependency constraints | Phase 5 is docs-only; source/test/Cargo/toolchain/baseline changes, bookkeeping edits, or `git add`/`git commit` operations would violate scope and working-tree integrity | repo files, manifests, git state |
| carried Phase 3/4 evidence -> current-HEAD baseline | Older Phase 3/4 artifacts use different build hashes/timestamps and uncommitted 04-02 files; misstating HEAD/working-tree state or upgrading synthetic-attendance evidence would corrupt the audit trail | HEAD hash, working tree status, evidence caveats |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-05-01 | Information Disclosure | All five Phase 5 docs, Story/model temp outputs, evidence tables | high | mitigate | Docs use neutral fixture/scratch paths and redacted `<RUNE_DIRS_ROOT>/...` / `<temp>/...`; privacy regex audit over all five docs passed; `guardrails.ps1` passed 14/14 including `private-strings`; no personal dirs/usernames/hostnames/real session IDs/credentials/large logs | closed |
| T-05-02 | Spoofing / Repudiation | `05-ACCEPTANCE-MATRIX.md`, `05-HIST-REGRESSION.md`, `05-EVIDENCE-ARCHIVE.md`, `05-REAL-HOST-GATE.md`, `05-01-SUMMARY.md` | high | mitigate | Four separated evidence classes with explicit labels (Model/Story, Build/check, Code audit, Real-host); rows cite exact artifact references and statuses; unobserved/manual rows stay `Pending (manual/human-attended)`/`Blocked`; synthetic-attendance caveat preserved; no real-host pass inferred from Model/Story, Build/check, or Code audit | closed |
| T-05-03 | Tampering / Scope Creep | Repository working tree, production source, tests, Cargo/i18n/baseline docs, pre-existing uncommitted 04-02 files | high | mitigate | Docs-only execution writing only the five Phase 5 docs; `git status --porcelain -- packages/desktop` matches only the pre-existing 04-02 `state.rs`/`lib.rs`/`row_view.rs`; baseline docs status empty; no `#[test]`/`#[cfg(test)]`; no deps/Cargo/core/protocol/server/TUI/pinned Rune/i18n/App changes; guardrails 14/14; zero git add/commit | closed |
| T-05-04 | Tampering / Integrity | Official HIST files (`features/history`, `session-view`, desktop rewind/fork/context/toast, core revert/snapshot, server session handlers) | high | mitigate | Regression-only audit with file:line references; Registry-isolation `rg` exited 1 (no matches); `git diff` on official HIST paths exited 0 and empty; no second implementation/port; live rows remain pending | closed |
| T-05-05 | Denial of Service / Documentation integrity | Phase 5 documents, evidence outputs, temp outputs | medium | mitigate | All five Phase 5 docs are ≤800 physical lines (82/89/99/82/177); concise tables and no large logs; temp outputs kept under approved temp directory and helpers cleaned; unavailability recorded honestly | closed |
| T-05-06 | Repudiation / Stale Baseline | Baseline header, prerequisite status, carried caveats | high | mitigate | Current baseline recorded (`HEAD dae1c7f3ba`, uncommitted 04-02 files, Phases 1–4 verified passed); `04-UAT.md` recorded as `diagnosed`/unreconciled (Tests 1–3 and 5 pass; Test 4 G-04-4 closed per `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F; Test 6 blocked/deferred); `03-REAL-HOST-GATE.md` §8 with exact caveats; stale "Phase 4 not executed" claims rejected by docs audit | closed |
| T-05-SC | Tampering | Package/dependency/toolchain installs for Web or tests | high | mitigate | Phase 5 adds no packages/dependencies/Cargo changes and performs no toolchain installs; existing `wasm-bindgen 0.2.129` and `target/web` bundle used read-only; guardrails single-rev-pin/arch-check passed | closed |

*Status: open → closed → open → below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) — accept (documented risk) — transfer (third-party)*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-29 | 7 | 7 | 0 | orchestrator verification (ASVS L1; threat register authored at plan time in `05-01-PLAN.md`) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-29

## Security Audit 2026-12-29

| Metric | Count |
|---|---|
| Threats found | 7 |
| Closed | 7 |
| Open | 0 |
