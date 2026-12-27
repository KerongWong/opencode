## Conflict Detection Report

### BLOCKERS (0)

### WARNINGS (6)

[WARNING] Scope conflict: session waterline deferred vs required
  Found: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/05-waterline-expanded.md requires session waterline baseline 5 / +5 / `Show N more` / attention auto-lift / memory-only reset; docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md UI-05 and A11 require the same. docs/designs/workspace-registry-v2-staged-implementation.md (D4, S3, "UI-05 waterline (DEFERRED, D4)") defers waterline to `TODOS.md` and falls back to rendering up to 50 loaded sessions directly without Show-more/auto-lift.
  Impact: Roadmapper cannot tell whether waterline (UI-05/A11) is in this roadmap or deferred; acceptance criteria differ (waterline behavior vs direct 50-item render).
  → Confirm whether D4 deferral governs this round or requirement-v2/05-waterline-expanded.md remains required; record the chosen variant before routing.

[WARNING] Scope conflict: add-after-auto-open deferred vs required
  Found: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/04-add-open.md requires the `transitionAddOpen` auto-open flow; docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md UI-06 and A10 require automatic expand + open recent session/draft with 10s timeout. docs/designs/workspace-registry-v2-staged-implementation.md (D3, S2) defers UI-06 to `TODOS.md`, keeping only add/restore auto-expand and persistence; docs/designs/workspace-registry-v2-staged-implementation.md Slice 2 also marks add-after-auto-open DEFERRED.
  Impact: Roadmapper may schedule or omit a whole state machine and its acceptance scenario A10; behavior and test expectations diverge.
  → Confirm whether D3 deferral governs this round or auto-open stays in scope; record chosen variant before routing.

[WARNING] Scope conflict: directory availability probe/unavailable state deferred vs required
  Found: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md requires read-only `file.list` availability probing on full load/reconnect with `Folder unavailable` row state and disabled expand; docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md REG-10 and A11 require the same. docs/designs/workspace-registry-v2-staged-implementation.md (D5, S4, "REG-10 availability probe (DEFERRED, D5)") defers per-row probe/unavailable state to `TODOS.md`; rows render normally and host failure feedback remains.
  Impact: Roadmapper gets contradictory scope for REG-10/A11 and may plan unavailable-state UI that is deferred, or omit required behavior.
  → Confirm whether D5 deferral governs this round or REG-10/02-workspaces-navigation.md remains required; record chosen variant before routing.

[WARNING] Scope conflict: `@` mention short paths deferred vs required
  Found: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/06-mention-labels.md requires `mentionLabels(paths)`, message/composer short labels and full-path copy/wire/undo behavior; docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md MENT-01..08 and A8 require the same. docs/designs/workspace-registry-v2-staged-implementation.md (D2, S1, Slice 3) defers the entire `@` short path slice to `TODOS.md` behind a pinned Rune `TextEdit` spike gate; no implementation this round.
  Impact: Roadmapper may treat MENT-01..08/A8 as committed work while the latest design defers it behind an unresolved feasibility spike.
  → Confirm whether D2 deferral/spike gate governs this round or `@` short paths remain required; record chosen variant before routing.

[WARNING] Scope conflict: independent channel packaging included vs excluded
  Found: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/08-packaging.md defines `projects`/`test` channel identities, CLI build-time channel derivation, isolated ports/databases and no update sources when independent installers are still needed. docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md §3.2 excludes independent channel packaging (`不包含独立渠道打包（projects / test 渠道身份、独立安装包等）`), and docs/designs/workspace-registry-v2-staged-implementation.md (Constraints / Distribution Plan) also excludes independent channel packaging from this round.
  Impact: Roadmapper cannot tell if Stage 8 packaging work belongs in the roadmap; the stage 8 doc remains "待开始，实施前需确认仍需要独立安装包".
  → Confirm packaging is out of scope (or schedule only after explicit user confirmation that independent installers are still needed).

[WARNING] Implementation status contradiction across docs
  Found: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md states "状态：实现已落地；真实持久化验收待补", docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/02-workspaces-navigation.md states "实现完成，live 验收待补", and docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md records stages 1/2 implementation complete. docs/designs/workspace-registry-v2-staged-implementation.md Problem Statement and Premises state the current branch `workspace-registry-v2` only has an isolated `packages/desktop/features/workspace-registry/src/model.rs` draft and unregistered Story draft, with no buildable crate or host wiring, and old stage "实现完成" status cannot be used as current branch evidence. docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md separately marks real-host REG-04..REG-07 as 未执行（待人工验收）.
  Impact: Roadmapper may assume Registry crate and sidebar already exist/are done and skip Slice 0/1 work, or conversely may duplicate completed work.
  → Verify current branch code state before routing; treat the newest design/task evidence as authoritative only after inspecting the repo.

### INFO (3)

[INFO] Auto-resolved: LOCKED ADR wins over baseline removal/expanded-key statements
  Note: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md (status locked/已确认, source docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-decision-remove-noop-expanded.md) rules only first valid removal of an existing visible record (`removedAt` empty) sets `removedAt`, deletes that directory's own `expanded` key, reports changed and writes; repeat removal of already-removed record, unregistrable path (empty/blank/relative), and no matching record (including orphan `expanded` key present) are fully no-op — no timestamp/key change, no changed, no write; ordinary `remove` never cleans orphan `expanded` keys. docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md §3.7 says "`remove()` 同时清理该目录的折叠 key" (and §3.1 says removed/unregistrable removals are no-op), while docs/designs/workspace-registry-v2-stage1-review.md §"需要确认的一处规格冲突" identifies the same conflict. Per precedence, LOCKED ADR wins over non-locked SPEC; docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-registry-core.md and 02-workspaces-navigation.md already reference the decision and align. Baseline doc text remains unmodified per ADR.

[INFO] Auto-resolved: A-1 Open tabs strip exception vs requirement-v2 baseline
  Note: docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md REG-05/UI-01 say visible rows only come from unremoved Registry records and empty registry shows only empty prompt/Add local folder. docs/designs/workspace-registry-v2-staged-implementation.md "基线例外 A-1：Open tabs strip" (with header note it is the sole explicit contract amendment, approved with that document) adds a compact Open tabs strip shown whenever open tabs exist for the current active server (drafts + saved session tabs), visible independent of workspace folded/removed/unregistered state, and revises REG-05/UI-01 only for that exception. Staged implementation is SPEC and explicitly documents the exception; SPEC wins over PRD per precedence, and requirement-v2 baseline file is intentionally left unmodified.

[INFO] Auto-resolved: waterline attention boundary `index <= 50` vs `index < 50`
  Note: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2.md §3.5 says attention sessions in first 50 entries (`index <= 50`, 0-based); docs/changes/20261225-workspace-registry-v2-remake/requirement-v2.md UI-05 says first 50 entries (`0-based index < 50`) and explicitly labels old-branch `index <= 50` a boundary deviation. Under default precedence SPEC > PRD, SPEC (`workspace-registry-v2.md`) outranks PRD; however SPEC prose itself says "首 50 条内". If waterline is resumed (see waterline scope WARNING), confirm the intended boundary (`index < 50`) before implementation; recorded as auto-resolved for now.
