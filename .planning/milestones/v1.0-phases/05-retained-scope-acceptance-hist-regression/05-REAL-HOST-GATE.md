---
phase: 05-retained-scope-acceptance-hist-regression
plan: 01
gate: retained-scope-acceptance
status: partial
created: "2026-12-29"
---

# Phase 5: Retained-Scope Real-Host Continuation Gate

This is the Phase 5 continuation gate record. It carries forward `03-REAL-HOST-GATE.md` (referenced, not duplicated; its §3.1–§3.4 checklists remain in that file) and Phase 4 UAT records, and lists the residual real-host checks for retained scope and HIST flows. It does not modify source or bookkeeping files.

## Evidence Classes (never upgraded)

- **Model/Story** (`persists() == false` headless fixtures), **Build/check**, and **Code audit** are separate from **Real-host**. None of them substitutes for real-host acceptance.
- Real-host evidence is either attended/manual or recorded **with the synthetic-attendance caveat** (agent-driven UI/storage/server observations in `03-REAL-HOST-GATE.md` §4–§8, `04-UAT.md`, `04-02-SUMMARY.md`). Synthetic-attendance observations are not manual/human-attended acceptance and are not Story/build evidence.
- No automated GUI/real-host harness exists under `packages/desktop`; no automated tests were added. Pointer/keyboard/focus/dialog/theme/RTL/narrow/reduced-motion items remain `pending (manual/human-attended)` unless a dated attended observation is recorded.

## Carried-Forward Phase 3 Gate Summary

Source: `.planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-REAL-HOST-GATE.md` (frontmatter `status: partial`; overall `human_needed`).

- **Class/caveat:** §4–§8 are real-host observations with the **synthetic-attendance caveat**; they do not upgrade model/Story or build/check evidence and do not claim manual/human-attended visual acceptance.
- **§4–§7 highlights:** native SQLite seeded cold-start/no-change zero-write, add/auto-expand, rename, remove/restore, drag reorder, collapse key delete/expand, `scrollTop > 0` write/restore across full exit/restart, no-change operations (`duplicate add`, `unchanged rename`, `Remove cancel`) zero-write, right-click/`Shift+F10` menus, row fold, quick-new draft with folder selector and no Registry mutation, empty/whitespace Save-disabled, same-value top-scroll no-write, 136 pt minimum sidebar width; Web served local-scope localStorage observations; native mode-off zero Registry writes/restart; IN-03 synced-boot oversized saved offset preserved after fix.
- **§8.1 Web served local + non-local scope switching:** existing `packages/desktop/target/web` bundle (built 2026-12-27; predates `78e0c81e93`/Phase 4; not rebuilt), isolated headless Edge, POSIX seeded docs `/work/alpha`/`/work/beta`; local and NUL-scoped non-local keys independently mutated and byte-identical after reload; Windows/wasm `HostPlatform::current()` → Linux path-rejection caveat remains.
- **§8.2 Native SQLite full-exit/restart + local + distinct non-local scope isolation (current build):** normal quits exit 0; seeded cold-start/no-change rows byte-identical with unchanged `updated_at`; two distinct SQLite keys (local and NUL-scoped non-local) with independent documents and no cross-scope mutation; final restart/no-change quit byte-identical.
- **§8.3 IN-03 late-content-growth probe:** saved `scrollTop:420` preserved byte-identically after clamped mount; 45 session rows mounted at 0.228 s; viewport stayed at top — no automatic late-growth retry observed.
- **§8.4 Removal reachability (ACT-04) + official untouched:** remove dialog default Cancel/danger/explanation; after confirm, official search/open reached `sw-session:ses_p3v_a1` → official tab; official session/project row SHAs unchanged before vs after removal (project activity SHA changed only after official open); Registry entry kept `removedAt` and own expanded key removed; Inbox path not separately exercised.
- **§8.5 Cross-reference:** `04-UAT.md` Tests 4–5 and `04-02-SUMMARY.md`/`focus02` mapped to theme/high-contrast (light/dark/night-sky/raised), Arabic RTL/LTR, widths 136/200/248/640 pt, narrow 740/1000, reduced-motion static ring, a11y/UIA and focus restoration; remaining items listed there as pending.
- **Status:** the Phase 3 gate remains `status: partial` / `human_needed`; `03-VERIFICATION.md` was passed after §8 (not modified by this record).

## Phase 4 UAT Status (reference with exact caveats)

- `04-VERIFICATION.md` passed 10/10 must-haves with deferred items in frontmatter; `04-01-SUMMARY.md` and `04-02-SUMMARY.md` exist.
- **`04-UAT.md` remains `status: diagnosed`/unreconciled:** Tests 1–3 and 5 pass; Test 4 records issue **G-04-4** (minor) with gap `status: failed`, whose closure comes from `04-VERIFICATION.md` + `04-02-SUMMARY.md` Cases A–F (synthetic-attendance caveat); Test 6 is blocked/deferred (`blocked_by: other`) for Web/BootedDirty carryovers.
- `04-02-SUMMARY.md` Cases A–F real-host focus-restoration observations pass with the synthetic-attendance caveat; `04-UAT.md` is not relabeled as an all-pass record and `04-REVIEW-DISPOSITION.md` advisories remain open/non-blocking (IN-03 resolution is recorded in `04-REVIEW.md`/`04-VERIFICATION.md`, while the disposition row itself remains open/not in current review).

## Phase 5 Residual Real-Host Checklist — Retained Scenarios

Status values: `pending (manual/human-attended)` or `blocked/pending`. No real observation was made by Phase 5; nothing below is claimed passed.

| Check | Status | Observation / expected evidence |
|---|---|---|
| A1 layout toggle — full visual/narrow manual matrix and switch-back to official Tabs/Sidebar in an attended session | pending (manual/human-attended) | Attended native/Web session observing third card, preview distinction, card alignment at narrow widths, vertical sidebar entry, persistence/restart, and complete official Tabs/Sessions restoration. |
| A2 same repo two directories — register two real clones of the same Git repository | pending (manual/human-attended) | Two neutral clone directories registered separately; two independent rows; exact-directory session filtering; duplicate re-add no duplicate row. |
| A2 / A4 / A5 / A11 / A13 / A14 — manual visual attendance of workspace rows, dialogs, menus, quick-new, status/time, themes, RTL, widths | pending (manual/human-attended) | Attended visual judgment for light/dark/high-contrast, RTL/LTR dialog/menu/row layout, widths 136/200/248/640 pt, narrow 740/1000 paths, baseline/overflow/occlusion checks. |
| A3 rename — attended dialog keyboard/focus and official project UI assertion | pending (manual/human-attended) | Focus return to exact trigger after Rename cancel/confirm/outside-click; official project settings name/icon unchanged in UI. |
| A4 remove/restore — Inbox removal reachability path and manual attendance | pending (manual/human-attended) | Open removed workspace's sessions from official Inbox/deep link; re-add restores original title/order/createdAt; attendee observes confirmation/focus/danger styling. |
| A5 quick-new — draft reuse/directory-switch/focus remainder and after-send row attribution | pending (manual/human-attended) | Repeated quick-new on draft tab, directory switch, focus landing in composer, send creates session appearing in that workspace row. |
| A6 status icons — manual visual attendance | pending (manual/human-attended) | Attended observation of six glyphs/tokens, single priority mark, read-clear, reduced-motion static ring across themes; synthetic-attendance evidence exists in `04-UAT.md` Tests 2/5 only. |
| A7 relative time — minute-advance visual judgment and manual attendance | pending (manual/human-attended) | Attended observation that bucket transitions occur without jank; widths/RTL evidence remains synthetic-attendance only. |
| A9 copy and revert — all HIST live rows | pending (manual/human-attended) | See HIST live table below; live snapshot-enabled Git file restore vs non-Git/non-snapshot limitation and full Undo flows require attended/live observation. |
| A11 fold/scroll — full fold visual matrix; IN-03 late-growth auto-retry | blocked/pending | Saved offset preserved (§8.3) but no automatic retry after content growth; behavior decision/fix remains open; attended manual boundary confirmation pending. |
| A11 waterline UI-05 and REG-10 availability probe | blocked/pending | Explicitly deferred (`Not delivered (deferred)`); not part of this round's acceptance. |
| A12 server isolation — Web Windows/wasm path registration, Web Phase 4 projection, attended browser acceptance | blocked/pending | Windows/wasm `HostPlatform::current()` → Linux path-rejection limitation confirmed (§6, not fixed); Web Phase 4 session/status/time projection in browser host unexercised; attended browser acceptance pending. |
| A12 — rapid interleaved scope/mode stress and manual/attended storage inspection | pending (manual/human-attended) | Rapid switching stress and attended storage inspection; no two-local-sidecar substitute. |
| A13 isolation — full official Tabs/Sessions/Projects manual flow regression and rapid stale-callback stress | pending (manual/human-attended) | Attended official flow regression with Custom sidebar off; rapid stale-callback/scope/mode stress (code-audited only). |
| A14 visual — workspace dialog/row states under high contrast, dialog/menu RTL, reduced-motion instant scroll/dialog transition, workspace-header UIA | pending (manual/human-attended) | Attended/host capture of Rename/Remove dialogs and workspace rows in night-sky/raised contrast, Arabic dialog/menu layout, reduced-motion scroll/dialog fallback, UIA tree for workspace headers/quick-new/more/dialog; `@` short labels deferred (A8). |
| A-1 Open tabs strip — live activation/focus observation | superseded — removed by quick task 261229-w80 | Superseded: the A-1 Open tabs strip was removed from the custom sidebar by quick task 261229-w80 (see `.planning/quick/261229-w80-remove-a-1-open-tabs-strip-from-custom-s/261229-w80-SUMMARY.md`); this live observation row no longer applies (never pass, never pending). |
| `BootedDirty` early-edit-before-Ready timing | blocked/pending | Not deterministically reachable via ordinary UI; code-audited only; early-edit timing observation pending. |
| Repeated remove of already-removed row and invalid/malformed picker input via normal UI | blocked/pending | Unreachable through normal UI (removed rows disappear; native picker rejects invalid/nonexistent paths); Story/code-audit only. |
| Dialog focus-return exact trigger, outside-click close, Toast failure injection, RTL dialog/menu layout, reduced-motion instant scroll/dialog transition, workspace-header UIA, Inbox path, ACT-05 remainder, rapid stale-callback stress | pending (manual/human-attended) | Low-level real-host observations not yet measured; code-audited/partially observed in `03-REAL-HOST-GATE.md` §5–§8.5 and `04-02-SUMMARY.md`. |

## Phase 5 Residual Real-Host Checklist — HIST Live Flows

Source: `05-HIST-REGRESSION.md` (code audit + model/Story observations only; live rows pending).

| Check | Status | Observation / expected evidence |
|---|---|---|
| Message menu / bottom hover actions visible for user and assistant with Custom sidebar on and off | pending (manual/human-attended) | Live running host observation with neutral fixture sessions; official actions route to official host; no second copy/undo implementation intercepts. |
| Copy completeness and feedback nuance | pending (manual/human-attended) | Live clipboard observation: user copy includes full `@path`; assistant copy joins text parts with blank line; blank disabled; bottom Copy tick (~2 s)/live-region vs menu/right-click clipboard-only behavior observed. |
| Fork boundary/context and restrictions | pending (manual/human-attended) | Live fork from message boundary with real server; new session title/messages/draft; child session omission/rejection; busy visual disabled state and second-request rejection; 30 s timeout failure feedback. |
| Latest Undo withdraw + draft restore and focus; earlier Revert boundary | pending (manual/human-attended) | Live interaction observing prompt text/pills/attachments/references restored to composer and focus placement; earlier message sets revert boundary. |
| Snapshot-enabled local Git file restore vs non-Git/non-snapshot limitation | pending (manual/human-attended) | Live snapshot-enabled local Git workspace: files modified/added/deleted by message and later tool operations restored to pre-message state; non-Git or snapshot-unavailable directory only rolls back messages/draft — files are not restored (explicit limitation, never claim files always restore). |
| Undo toast; failure/timeout UI restoration; in-progress disable; sub-session restrictions | pending (manual/human-attended) | Live `Reverted` toast with `Undo`, Undo restores timeline/draft/snapshot files when available, controlled failure/timeout restores UI and shows failure, controls disabled while in progress, child sessions offer no fork/revert. |
| Custom sidebar on/off does not bypass/break HIST flows | pending (manual/human-attended) | Live comparison with Custom sidebar enabled and disabled. |

## Overall Gate Status

- **Overall:** `human_needed` / `partial`; not passed, not upgraded by model/Story, build/check, or code-audit evidence.
- **Carried pending/blocked items:** Windows/wasm `HostPlatform::current()` → Linux path-rejection limitation and attended browser acceptance; `BootedDirty` early-edit timing; IN-03 late-growth auto-retry; low-level dialog focus-return/outside-click/Toast/RTL-dialog/reduced-motion scroll; workspace header UIA; Inbox removal path; ACT-05 remainder; rapid stale-callback stress; manual visual attendance; and all HIST live rows (copy/fork/revert/Undo/snapshot Git file restore vs non-Git limitation/failure-timeout/in-progress disable/sub-session/sidebar on-off).
- Phase 5 performed no new attended real-host session. Documentation deliverables are complete (`05-01-SUMMARY.md`), while retained-scope real-host acceptance remains partial/pending for these unobserved items.
