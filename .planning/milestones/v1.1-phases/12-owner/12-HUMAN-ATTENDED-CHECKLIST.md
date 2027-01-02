---
phase: 12-owner
artifact: human-attended-checklist
created: "2027-01-02"
status: pending
attendance: "pending (manual/human-attended)"
---

# Phase 12: Human-Attended Acceptance Checklist (ACC-02..ACC-05 human sub-rows)

This document is the explicit human-attendance boundary for Phase 12. Every row below is unobserved by a human at authoring time and remains literally `pending (manual/human-attended)`. No row in this document may be marked pass/complete from any non-human evidence class.

## Evidence-boundary statement (non-negotiable)

- All ACC-02..ACC-05 human rows are **unobserved by a human** and remain literally `pending (manual/human-attended)` in this phase.
- `App::attended()` is only a storage-write permission flag — it is **never** human attendance and must never be cited as proof that a human observed a row.
- No row may be upgraded from any of: `[Model/Story — persists()==false]`, `[Fixture/model — persists()==false]`, `[Build/check]`, `[Code audit]`, `[Real-host — synthetic-attendance]`, `[Real-host — diagnostic-build synthetic-attendance]`.
- No `[Real-host — human-attended]` record exists for Phase 12 unless a human actually attends. Story trees, code audits, headless runs, synthetic-attendance or diagnostic-build runs cannot close any row here.
- The overall human gate stays `human_needed` / `partial` until dated human attendance is actually recorded.
- Neutral paths/IDs only (`/work/...`, `D:/work/...`, `ses_v11_*`); no personal paths, tailnet hostnames, credentials, unredacted secret values, or real session IDs.

## ACC-02 — HIST-01..HIST-05 live flows (Custom sidebar ON and OFF)

| Check | Status | Required observation / notes |
|---|---|---|
| `ACC-02-HIST-01` — official message menu & hover actions routed official (Custom sidebar ON and OFF), no second copy/revert implementation | pending (manual/human-attended) | Live session with neutral `ses_v11_*` fixture sessions; user and assistant messages show official menu/hover actions; actions route to the official host; Custom sidebar ON and OFF does not bypass or duplicate flows; Registry contains no second copy/revert implementation. |
| `ACC-02-HIST-02` — Copy content completeness (user full `@path`, assistant text joined per official behavior, blank disabled) | pending (manual/human-attended) | Live clipboard observation: user Copy includes the full `@path` text; assistant Copy joins text parts with a blank line per official behavior; blank messages disabled/no-op; no truncated or anomalous content. |
| `ACC-02-HIST-02-FEEDBACK` — Copy feedback nuance (bottom Copy tick ~2s vs menu/right-click clipboard-only, lights up live region) | pending (manual/human-attended) | Observe bottom hover Copy tick (~2 s) and polite live-region announcement; menu/right-click Copy performs clipboard-only with no tick/toast; timing judged in a live attended session. |
| `ACC-02-HIST-03` — Fork boundary/context/child omission/busy and 30s timeout | pending (manual/human-attended) | Live fork from a chosen user-message boundary with a real server: new root session title/messages/draft; child sessions omit/reject fork; busy visual disabled state and second-request rejection; 30 s timeout failure feedback observed in real time. |
| `ACC-02-HIST-04` — latest Undo withdraw + draft restore + focus; earlier Revert boundary | pending (manual/human-attended) | Live latest-message Undo withdraws and restores prompt text/pills/attachments/references to the composer with expected focus placement; an earlier message sets the Revert boundary and context is copied strictly before it. |
| `ACC-02-HIST-04-SNAPSHOT` — snapshot-enabled local Git file restore vs non-Git/non-snapshot limitation | pending (manual/human-attended) | Snapshot-enabled local Git workspace: files modified/added/deleted by a message and later tool operations are restored to pre-message state. Non-Git or snapshot-unavailable directory only rolls back messages/draft — **files are not restored** (explicit documented limitation; never claim files always restore). |
| `ACC-02-HIST-05` — Undo toast/failure timeout/in-progress disable/sub-session restrictions | pending (manual/human-attended) | Live `Reverted` toast with `Undo`; Undo restores timeline/draft/snapshot files when available; controlled failure/timeout restores UI and shows failure; controls disabled while in progress; child sessions offer no fork/revert; no second copy/revert implementation intercepts. |

## ACC-03 — Visual, theme, direction, width, motion and layout attendance

| Check | Status | Required observation / notes |
|---|---|---|
| `ACC-03-THEMES` — light/dark/night-sky/raised themes | pending (manual/human-attended) | Attended visual check of light/dark/night-sky high-contrast and raised themes across sidebar rows, cards, dialogs, menus, footer and status/time tokens; no color-only meaning. |
| `ACC-03-RTL` — Arabic RTL and LTR (sidebar mirror, title auto-direction, path LTR, chevron mirror, dialog/menu order) | pending (manual/human-attended) | Attended Arabic RTL and LTR session: sidebar mirrors, titles auto-direction, paths stay LTR, chevron mirrors, dialog/menu order correct, mixed-direction text legible. |
| `ACC-03-WIDTHS` — widths 136/200/248/640pt and Narrow 740/1000 | pending (manual/human-attended) | Attended resize through 136/200/248/640 pt widths and narrow 740/1000 paths; row hierarchy, third card alignment and actions stay usable. |
| `ACC-03-MOTION` — reduced-motion (static ring, instant dialog/scroll) | pending (manual/human-attended) | Reduced-motion setting: focus ring is static, dialog and scroll transitions are instant, no jank or partial animation. |
| `ACC-03-WATERLINE` — third card alignment/row hierarchy/Show more and lifted rows | pending (manual/human-attended) | Attended visual check of third card alignment, row hierarchy, Show more control, lifted rows and fold/reopen waterline behavior. |
| `ACC-03-UNAVAILABLE` — unavailable icon/text/tooltip without squeezing actions; maintenance footer/dialog | pending (manual/human-attended) | Unavailable workspace rows show icon/text/tooltip without squeezing actions; maintenance footer and maintenance dialog present and visually correct. |
| `ACC-03-STATUS` — status icons/11px tabular age legibility without color-only meaning | pending (manual/human-attended) | 11px tabular age text and status icons legible in all themes; meaning never conveyed by color alone; glyphs do not jump or alias. |
| `ACC-03-LAYOUT` — zero truncation/occlusion/baseline jump (MENT short labels excluded) | pending (manual/human-attended) | No truncation, occlusion or baseline jump in rows, headers, dialogs, footer or menus at tested widths/themes/RTL (MENT short labels excluded from this check). |

## ACC-04 — Keyboard-only and UIA attendance

| Check | Status | Required observation / notes |
|---|---|---|
| `ACC-04-HEADERS` — keyboard-only headers (unavailable header no-op expand and stays focused) | pending (manual/human-attended) | Keyboard-only traversal of workspace headers; unavailable header does not expand and stays focused; visible focus indicator throughout. |
| `ACC-04-MENUS` — Shift+F10/right-click/More menus with Rename/Remove; quick-new/More keyboard reach | pending (manual/human-attended) | `Shift+F10`, right-click and More menus open with Rename/Remove entries; quick-new and More are keyboard-reachable and operable. |
| `ACC-04-TRAVERSAL` — Up/Down/Home/End exactly rendered headers plus waterline-visible rows with `scroll_into_view` | pending (manual/human-attended) | `Up`/`Down`/`Home`/`End` traverse exactly the rendered headers plus waterline-visible rows; off-screen targets scroll into view; no hidden row receives focus. |
| `ACC-04-FOCUS` — Show more focus ring and focus placement when hidden | pending (manual/human-attended) | Show more has a visible focus ring; when it becomes hidden, focus lands on a sensible visible target and is retained without terminal loss. |
| `ACC-04-DIALOGS` — focus trap/Rename title preselect+Save disabled on trim-empty/default Cancel in Remove and maintenance dialogs/Escape/outside-click/Cancel zero side effects and exact-trigger focus return | pending (manual/human-attended) | Dialog focus is trapped; Rename preselects the title and disables Save on trim-empty; Remove and maintenance dialogs default focus Cancel; `Escape`, outside-click and Cancel leave zero side effects and return focus to the exact trigger. |
| `ACC-04-LIFECYCLE` — server-switch or mode-off closes uncommitted dialogs | pending (manual/human-attended) | Switching servers or turning Custom sidebar off while an uncommitted dialog is open closes it with no stale focus and no side effects. |
| `ACC-04-UIA` — UIA roles/names/descriptions including unavailable reason and expanded state, status slot hidden, zero waterline-hidden/unavailable session nodes | pending (manual/human-attended) | Assistive-tech (UIA) tree exposes correct roles, names and descriptions including localized unavailable reason and expanded state; status slot hidden; zero waterline-hidden or unavailable session nodes are exposed. |

## ACC-05 — Human sub-rows for persistence, isolation and official regression

| Check | Status | Required observation / notes |
|---|---|---|
| `ACC-05-INBOX` — Inbox removed-workspace reachability and deep link plus re-add identity restore | pending (manual/human-attended) | Open a removed workspace's sessions from the official Inbox and a deep link; re-adding the same directory restores original title/order/createdAt identity. |
| `ACC-05-TOAST` — non-blocking Toast for explicit user-action failure (distinct from silent UI-06) | pending (manual/human-attended) | An explicit user-action failure shows a non-blocking Toast; verify this is distinct from the silent UI-06 timeout path and does not block interaction. |
| `ACC-05-STRESS` — rapid interleaved scope/mode/add/picker/probe stress with zero cross-scope writes or stale auto-opens | pending (manual/human-attended) | Rapid interleaving of scope switch, mode toggle, add, picker cancel and availability probe produces zero cross-scope writes and zero stale auto-opens. |
| `ACC-05-OFFICIAL` — full official Tabs/Sessions/Projects manual regression ON/OFF | pending (manual/human-attended) | Full manual regression of official Tabs/Sessions/Projects with Custom sidebar ON and OFF; official surfaces remain intact and unregressed. |

## Backlog mapping

Each human-part backlog item maps to its ACC row(s) and stays `pending (manual/human-attended)`.

| Backlog ID | Summary | Mapped ACC row(s) | Status |
|---|---|---|---|
| `999.1` | Phase 08 Test 2: human-attended visual/UIA acceptance (themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip) | `ACC-03-THEMES`, `ACC-03-RTL`, `ACC-03-WIDTHS`, `ACC-03-MOTION`, `ACC-04-FOCUS`, `ACC-04-UIA` | pending (manual/human-attended) |
| `999.3` | Phase 09 Test 1: human visual/keyboard Show more acceptance (focus ring, keyboard traversal, themes/RTL/reduced-motion, accessible description, non-terminal focus retention, focus text highlight) | `ACC-03-WATERLINE`, `ACC-03-THEMES`, `ACC-03-RTL`, `ACC-03-MOTION`, `ACC-04-FOCUS`, `ACC-04-TRAVERSAL`, `ACC-04-UIA` | pending (manual/human-attended) |
| `999.5` | Phase 09 Test 3: fold/reopen waterline runtime reset observation | `ACC-03-WATERLINE`, `ACC-05-STRESS` | pending (manual/human-attended) |
| `999.6` | Phase 09 Test 4: non-click Show more unmount focus recovery and remove/re-add waterline reset | `ACC-04-FOCUS`, `ACC-05-INBOX` | pending (manual/human-attended) |
| `999.8` | Phase 10 Test 2: human-attended prompt focus timing (~0.5s/2s) and live silent 10s timeout | `ACC-04-FOCUS`, `ACC-05-TOAST`, `ACC-05-STRESS` | pending (manual/human-attended) |
| `999.11` | Phase 10 Test 5: human review of 20 judgment-tier prohibitions under attended use | `ACC-02-HIST-01`..`ACC-02-HIST-05` rows, `ACC-03` rows, `ACC-04` rows, `ACC-05` rows (attended review across all human sub-rows) | pending (manual/human-attended) |
| `999.12` | Phase 11 Test 1: maintenance footer/dialog focus behavior (Cancel autofocus, focus return, Confirm focus, trap, disabled focus ring) | `ACC-04-DIALOGS`, `ACC-03-UNAVAILABLE` | pending (manual/human-attended) |
| `999.13` | Phase 11 Test 2: human-attended visual/theme/RTL/narrow-width/UIA pass over maintenance footer/dialog and UI-REVIEW advisories | `ACC-03-THEMES`, `ACC-03-RTL`, `ACC-03-WIDTHS`, `ACC-03-UNAVAILABLE`, `ACC-04-UIA` | pending (manual/human-attended) |

Non-human backlog items (`999.2`, `999.4`, `999.7`, `999.9`, `999.10`, `999.14`) are tracked elsewhere — agent synthetic acceptance in `12-REAL-HOST-ACCEPTANCE.md` — and are not human rows in this checklist.

## Attendance record schema (future)

If a human actually attends a row, the record must include all of the following:

- `date`: the attendee's observation date (ISO `YYYY-MM-DD`)
- `clean binary SHA-256`: SHA-256 of the clean rebuilt binary used for the observation
- `attendance: human-attended live`
- `presets/flags`: themes, locales, widths/narrow path, reduced-motion and feature flags active during observation
- specific observation notes and result per row (what was seen, expected vs observed)

Future record block shape (clearly labelled, never populated without real human attendance):

```yaml
record: human-attended live
date: "<YYYY-MM-DD>"
binary_sha256: "<clean binary SHA-256>"
attendance: human-attended live
presets: "<themes / locale / width / narrow / reduced-motion / flags>"
rows:
  - id: "<ACC row ID>"
    result: "<observed result>"
    notes: "<specific observation notes>"
```

Until such a dated human-attended record exists, every row in this checklist remains `pending (manual/human-attended)`.
