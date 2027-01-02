# Roadmap: OpenCode Workspace Registry v2

## Milestones

- ✅ **v1.0 Custom Sidebar Core** — Phases 1-5 (shipped 2026-12-29)
- ✅ **v1.1 Workspace Registry v2 收尾** — Phases 6-12 (shipped 2027-01-02)

## Phases

<details>
<summary>✅ v1.0 Custom Sidebar Core (Phases 1-5) — SHIPPED 2026-12-29</summary>

- [x] Phase 1: Feature Crate Foundation & Registry Model (1/1 plans) — completed 2026-12-27
- [x] Phase 2: Custom Sidebar Layout Mode & Navigation Surface (1/1 plans) — completed 2026-12-27
- [x] Phase 3: Registry Sidebar Interactions & Persistence (1/1 plans) — completed 2026-12-27
- [x] Phase 4: Session Projection, Status & Relative Time (2/2 plans) — completed 2026-12-29
- [x] Phase 5: Retained-Scope Acceptance & HIST Regression (1/1 plans) — completed 2026-12-29

</details>

<details>
<summary>✅ v1.1 Workspace Registry v2 收尾 (Phases 6-12) — SHIPPED 2027-01-02</summary>

**Milestone Goal:** Closed out Workspace Registry v2 by delivering the four retained deferred capabilities (UI-05 waterline, UI-06 add-after-auto-open, REG-10 directory availability, and independent orphan `expanded` maintenance) under the Locked ADR, resolving open Phase 04 review findings plus carried scroll/helper debt, completing bounded `BootedDirty`/Web/platform evaluations, and running separated real-host and human-attended acceptance.

- [x] Phase 6: 会话缓存、事件桥与焦点恢复技术债清理 (4/4 plans) — completed 2026-12-31
- [x] Phase 7: 显式 ScrollState 机、两阶段 after_stream 与 DialogState/apply_change 接缝 (4/4 plans) — completed 2026-12-31
- [x] Phase 8: REG-10 可用性探针、row_open 统一与关联延期子句 (9/9 plans) — completed 2027-01-01
- [x] Phase 9: UI-05 会话水位线与 Show more (4/4 plans) — completed 2027-01-01
- [x] Phase 10: UI-06 添加后自动打开显式状态机与边缘 driver (4/4 plans) — completed 2027-01-02
- [x] Phase 11: 独立孤立 expanded 维护 API 与 UI 入口 (6/6 plans) — completed 2027-01-02
- [x] Phase 12: 有界评估、三类/多标签分层验收与单 owner 簿记对账 (7/7 plans) — completed 2027-01-02

**Audit outcome:** `tech_debt` — 7/7 phases passed, 49/61 requirements satisfied, 12 partial pending human-attended verification, 0 unsatisfied, 0 orphaned; integration 18/18, flows 10/10. Full details: `.planning/milestones/v1.1-ROADMAP.md`.

</details>

## Backlog

### Phase 999.1: Follow-up — Phase 08 deferred UAT follow-up: Test 2 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 08 verification
**Source phase:** 08
**Deferred at:** 2027-01-01 during /gsd-verify-work 08 session completion
**Follow-ups:**
- [ ] Test 2: Human-attended visual/UIA acceptance (themes/high-contrast, RTL/LTR, widths, reduced-motion, focus ring/order, UIA tree/accessible names, hover tooltip) deferred by user (low UI requirements); covered by Phase 12 ACC-02..05 human-attended acceptance (deferred 2027-01-01)

### Phase 999.2: Follow-up — Phase 08 deferred UAT follow-up: Test 3 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 08 verification
**Source phase:** 08
**Deferred at:** 2027-01-01 during /gsd-verify-work 08 session completion
**Follow-ups:**
- [ ] Test 3: Optional real-host synthetic scenarios (cross-scope late LResolved discard, scope-keyed stale_l clear, empty-pending SingleRows idle) require an isolated proxy/inspect harness on the final binary; code-audit-only evidence recorded in 08-09 (deferred 2027-01-01)

### Phase 999.3: Follow-up — Phase 09 deferred UAT follow-up: Test 1 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 09 verification
**Source phase:** 09
**Deferred at:** 2027-01-01 during /gsd-verify-work 09 session completion
**Follow-ups:**
- [ ] Test 1: Human visual/keyboard Show more acceptance (focus ring, keyboard traversal, themes/RTL/reduced-motion, accessible description, non-terminal focus retention/scroll, focus text highlight); code fixes for 09-UI-REVIEW warnings applied but human visual/keyboard acceptance remains pending. Covered by Phase 12 ACC-02..05 human-attended acceptance. (deferred 2027-01-01)

### Phase 999.4: Follow-up — Phase 09 deferred UAT follow-up: Test 2 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 09 verification
**Source phase:** 09
**Deferred at:** 2027-01-01 during /gsd-verify-work 09 session completion
**Follow-ups:**
- [ ] Test 2: Real-host auto-lift zero-write observation requires live runtime attention/selection below the waterline; 09-04 recorded lift_real_host_not_observed. Owned by Phase 12 ACC-05. (deferred 2027-01-01)

### Phase 999.5: Follow-up — Phase 09 deferred UAT follow-up: Test 3 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 09 verification
**Source phase:** 09
**Deferred at:** 2027-01-01 during /gsd-verify-work 09 session completion
**Follow-ups:**
- [ ] Test 3: Fold/reopen waterline runtime reset observation requires human/real-host interaction; only pure fold_reset Story math and code audit exist. Covered by Phase 12 ACC-02..05 / ACC-05. (deferred 2027-01-01)

### Phase 999.6: Follow-up — Phase 09 deferred UAT follow-up: Test 4 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 09 verification
**Source phase:** 09
**Deferred at:** 2027-01-01 during /gsd-verify-work 09 session completion
**Follow-ups:**
- [ ] Test 4: Non-click Show more unmount focus recovery (WR-02) and remove/re-add waterline reset (WR-01) are unexercised interaction paths; covered by Phase 12 ACC-02..05. (deferred 2027-01-01)

### Phase 999.7: Follow-up — Phase 10 deferred UAT follow-up: Test 1 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 10 verification
**Source phase:** 10
**Deferred at:** 2027-01-01 during /gsd-verify-work 10 session completion
**Follow-ups:**
- [ ] Test 1: Real-host synthetic add-flow observation (recent-session add, empty-dir draft/focus, rapid A→B only-last, picker cancel zero-write, typing-during-wait non-hijack, silent 10s timeout); 10-04 recorded not_observed due to OS-native Add picker prerequisite. Owned by Phase 12 ACC-05. (deferred 2027-01-01)

### Phase 999.8: Follow-up — Phase 10 deferred UAT follow-up: Test 2 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 10 verification
**Source phase:** 10
**Deferred at:** 2027-01-01 during /gsd-verify-work 10 session completion
**Follow-ups:**
- [ ] Test 2: Human-attended prompt focus timing (~0.5s/2s) and live silent 10s timeout; Story StageHeld does not prove prompt focus. Owned by Phase 12 ACC-02..05 / ACC-05. (deferred 2027-01-01)

### Phase 999.9: Follow-up — Phase 10 deferred UAT follow-up: Test 3 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 10 verification
**Source phase:** 10
**Deferred at:** 2027-01-01 during /gsd-verify-work 10 session completion
**Follow-ups:**
- [ ] Test 3: Live lifecycle disposal (mode-off, scope switch, reconnect, window close) while Awaiting/Opening with no late open/wake. Owned by Phase 12 ACC-02..05. (deferred 2027-01-01)

### Phase 999.10: Follow-up — Phase 10 deferred UAT follow-up: Test 4 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 10 verification
**Source phase:** 10
**Deferred at:** 2027-01-01 during /gsd-verify-work 10 session completion
**Follow-ups:**
- [ ] Test 4: Live driver guards (intent cancellation, defer gate, draft hijack, OpenRecent liveness, pre-check silent failures). Owned by Phase 12 ACC-02..05. (deferred 2027-01-01)

### Phase 999.11: Follow-up — Phase 10 deferred UAT follow-up: Test 5 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 10 verification
**Source phase:** 10
**Deferred at:** 2027-01-01 during /gsd-verify-work 10 session completion
**Follow-ups:**
- [ ] Test 5: Human review of 20 judgment-tier prohibitions under attended use. Owned by Phase 12 ACC-02..05 / ACC-06. (deferred 2027-01-01)

### Phase 999.12: Follow-up — Phase 11 deferred UAT follow-up: Test 1 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 11 verification
**Source phase:** 11
**Deferred at:** 2027-01-01 during /gsd-verify-work 11 session completion
**Follow-ups:**
- [ ] Test 1: Maintenance footer/dialog focus behavior (Cancel autofocus, focus return, Confirm focus, trap, disabled focus ring) not observable in Story/real-host synthetic run. Owned by Phase 12 ACC-04. (deferred 2027-01-01)

### Phase 999.13: Follow-up — Phase 11 deferred UAT follow-up: Test 2 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 11 verification
**Source phase:** 11
**Deferred at:** 2027-01-01 during /gsd-verify-work 11 session completion
**Follow-ups:**
- [ ] Test 2: Human-attended visual/theme/RTL/narrow-width/UIA pass over maintenance footer/dialog and UI-REVIEW 21/24 advisories. Owned by Phase 12 ACC-03/ACC-04. (deferred 2027-01-01)

### Phase 999.14: Follow-up — Phase 11 deferred UAT follow-up: Test 3 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 11 verification
**Source phase:** 11
**Deferred at:** 2027-01-01 during /gsd-verify-work 11 session completion
**Follow-ups:**
- [ ] Test 3: Full scripted Story variant 11 matrix + real-host synthetic re-run on post-WR-01 binary (or confirm %4->%5 Story-only fix equivalence); temporary scripts/baselines removed at closeout. Owned by Phase 12 reconciliation. (deferred 2027-01-01)

### Phase 999.15: Follow-up — Phase 12 deferred UAT follow-up: Test 1 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 12 verification
**Source phase:** 12
**Deferred at:** 2027-01-01 during /gsd-verify-work 12 session completion
**Follow-ups:**
- [ ] Test 1: ACC-02 human-attendance rows (HIST-01..05 live ON/OFF etc.) remain pending (manual/human-attended); durable record in 12-HUMAN-ATTENDED-CHECKLIST.md. (deferred 2027-01-01)

### Phase 999.16: Follow-up — Phase 12 deferred UAT follow-up: Test 2 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 12 verification
**Source phase:** 12
**Deferred at:** 2027-01-01 during /gsd-verify-work 12 session completion
**Follow-ups:**
- [ ] Test 2: ACC-03 human-attendance visual/theme/RTL/width/motion rows remain pending (manual/human-attended). (deferred 2027-01-01)

### Phase 999.17: Follow-up — Phase 12 deferred UAT follow-up: Test 3 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 12 verification
**Source phase:** 12
**Deferred at:** 2027-01-01 during /gsd-verify-work 12 session completion
**Follow-ups:**
- [ ] Test 3: ACC-04 human-attendance keyboard/UIA rows remain pending (manual/human-attended). (deferred 2027-01-01)

### Phase 999.18: Follow-up — Phase 12 deferred UAT follow-up: Test 4 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 12 verification
**Source phase:** 12
**Deferred at:** 2027-01-01 during /gsd-verify-work 12 session completion
**Follow-ups:**
- [ ] Test 4: ACC-05 human sub-rows (Inbox/Toast/rapid stress/official regression) remain pending (manual/human-attended). (deferred 2027-01-01)

### Phase 999.19: Follow-up — Phase 12 deferred UAT follow-up: Test 5 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 12 verification
**Source phase:** 12
**Deferred at:** 2027-01-01 during /gsd-verify-work 12 session completion
**Follow-ups:**
- [ ] Test 5: EVL-02 human browser acceptance blocked on pwsh/wasm-bindgen 0.2.129/target/web; P-23 browser matrix pending. (deferred 2027-01-01)

### Phase 999.20: Follow-up — Phase 12 deferred UAT follow-up: Test 6 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 12 verification
**Source phase:** 12
**Deferred at:** 2027-01-01 during /gsd-verify-work 12 session completion
**Follow-ups:**
- [ ] Test 6: Re-run EVL-03 non-truncation probe / ACC-05 real-host rows / ACC-01 native smoke on post-review binary 3b1debbf... or record dated acceptance of pre-fix evidence. (deferred 2027-01-01)

### Phase 999.21: Follow-up — Phase 12 deferred UAT follow-up: Test 7 (BACKLOG)

**Goal:** Resolve the UAT checkpoint deferred during Phase 12 verification
**Source phase:** 12
**Deferred at:** 2027-01-01 during /gsd-verify-work 12 session completion
**Follow-ups:**
- [ ] Test 7: Add dated append-only errata for post-review documentation drift or accept historical records bound to pre-fix source. (deferred 2027-01-01)

## Archived Details

- Milestone roadmap: `.planning/milestones/v1.0-ROADMAP.md`, `.planning/milestones/v1.1-ROADMAP.md`
- Milestone requirements: `.planning/milestones/v1.0-REQUIREMENTS.md`, `.planning/milestones/v1.1-REQUIREMENTS.md`
- Milestone audit: `.planning/milestones/v1.0-MILESTONE-AUDIT.md` (status: tech_debt), `.planning/milestones/v1.1-MILESTONE-AUDIT.md` (status: tech_debt; 49/61 satisfied, 12 partial human-pending, 0 blockers)
- Deferred v2 scope and acknowledged items: `.planning/STATE.md` Deferred Items and archived requirements.
