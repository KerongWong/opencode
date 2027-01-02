---
gap_id: G-04-4
phase: 04-session-projection-status-relative-time
status: root_cause_found
mode: find_root_cause_only
date: 2026-12-28
audit_acknowledged:
  milestone: v1.0
  at: 2026-12-29
  status: root_cause_found
---

# Debug Session: Session-row focus fallback lands on sibling row or composer `prompt` instead of workspace header

## 1. Symptoms (pre-filled from UAT Test 4)

**Expected (UAT Test 4):**
"disappearing focused rows move focus to owning visible workspace header/next header/empty Add without stealing from dialogs/menus".
Doc comment on `restore_focus` (`packages/desktop/features/workspace-registry/src/row_view.rs:134-136`) also promises:
> "Restores focus when a focused session row disappears (delete/refresh/collapse/scope switch): moves to the owning visible workspace header, else the first visible workspace header, else the empty-state Add button. Never steals focus while a Registry dialog or menu is open."

**Actual (verified on real native desktop host on two independent setups, including a genuinely uncovered OS-foreground window with `GetForegroundWindow()==main_hwnd` and zero overlapping visible windows above `main_hwnd`):**

- **Case A — Unopened focused session row deleted via HTTP API (draft tab active, row focused via keyboard `ArrowDown` from workspace header), zero app input after delete:**
  - `fk_before_del = registry-row-session:<dir>:ses_unc_foc_unopened`.
  - At **170.4 ms** the row is unmounted (`row_mounted: false`) and focus has already moved to **sibling session row** `registry-row-session:<dir>:ses_v5_swring_clean`.
  - Still on that sibling session row at **4.0 s** (`case1_final_focused`).
  - Original session (`t4-focus-restore-confirm.json`, `confirm_focus_restore.py`) independently observed the same: focus on sibling row `ses_ev_create_clean` after ~0.45 s, held 5 s+.
- **Case B — Focused session row belonging to the currently active open session tab, deleted via HTTP API on verified uncovered OS-foreground window (`fg_matches: true`, `overlappers_above: []`), zero app input after delete:**
  - `fk_before_del = registry-row-session:<dir>:ses_unc_foc_del`.
  - At **107 ms** focus momentarily `null` while row still mounted; at **312.6 ms** `row_still_mounted: false` and `focused: "prompt"`; `fk_final_at_4s = "prompt"` (`uncovered-t3-t4-report.json` field `uncovered_focus_after_delete`).
  - Screenshot `t4-uncovered-focus-after-delete.png` shows the official tab switch moved route to adjacent open session tab `beta / Vis Approval` and selected `Vis Approval` in both open tabs strip and sidebar.
- **Passing sub-behaviors that must not regress:**
  - Focus is never left on an unmounted key.
  - Menu-open guard: when a menu (`popup-menu`) is open, `restore_focus` does not steal focus.
  - Keyboard `ArrowDown` order (`open tabs -> workspace headers -> rendered session rows`), `Home`/`End` + `scroll_into_view`, click/`Enter`/`Space` official `open_session` without duplicates, `role=button` + 2pt inset focus ring, `a11y_hidden` status slot, `label` + `append_control_description(age)`.

**Evidence class:** Real native host with agent-driven synthetic setup and pure HTTP deletion with zero app input during observation (`uncovered-t3-t4-report.json`, `uncovered-focus-case1-form-report.json`, `t4-focus-restore-confirm.json`, `PrintWindow` screenshots). Not model/Story or build evidence.

---

## 2. Hypotheses Tested (scientific method)

### H1: `workspace_header_key()` produces a key that is not mounted or not focusable, so `tx.focus` silently misses
**Verdict: Rejected for normal workspace header targets.**
- `view.rs:34-44` defines `row_elem_key(k) = "registry-row-{k}"` and `workspace_header_key(dir) = row_elem_key("workspace:{dir}")` = `registry-row-workspace:{dir}`.
- `view.rs:42-44` passed `header_key = format!("workspace:{key}")` (`view.rs:94`) into `workspace_row`, which computes `elem_key = row_elem_key(row_key)` (`view.rs:346`) and applies `.key(elem_key)` (`view.rs:378`) with `.focusable(true)` (`view.rs:382`).
- Matches observed UIA/inspect `tree` key `registry-row-workspace:D:/...` (`registry-row-workspace:<dir_key>`). The header element is mounted whenever its workspace is in `visible` (`view.rs:78-115`) and `node_shown` (`sync.rs:569,572`).

### H2: `registry-add-folder-empty` is the wrong key for empty fallback
**Verdict: Rejected — key matches `empty_state` render.**
- `row_view.rs:155,188` targets `"registry-add-folder-empty"`.
- `view.rs:56-60` defaults missing scope doc to `WorkspaceRegistry::default` (`visible` empty), and `view.rs:73-74` mounts `empty_state` when `visible.is_empty()`; `empty_state` sets `.key("registry-add-folder-empty")` (`view.rs:192`).
- `view.rs:217` `registry-add-folder-row` is only rendered at the bottom of a **non-empty** `visible` list (`view.rs:141`); `restore_focus` never targets `registry-add-folder-row` for an empty list, so its `registry-add-folder-empty` choice is consistent with Phase 3 `actions.rs:603-612`.
- Planner note: the empty-state Add button is only mounted when `visible.is_empty()`; any fallback to an Add button must only pick `registry-add-folder-empty` when no visible workspace header exists (and ensure the sidebar itself is mounted/shown — in Narrow/collapsed-sidebar layouts no sidebar header/Add button is in the shown tree).

### H3: `restore_focus` runs before `SessionStore` has applied `session.deleted` on the event frame, so it bails out and Rune's framework rescue moves focus to the sibling row; afterwards `restore_focus` mistakes the sibling's `present == true` for "focused row still present" and never restores
**Verdict: Confirmed — explains Case A completely.**

#### Step-by-step verified causal chain (Case A)

1. **Stage order puts `workspace_registry.poll` before SSE event drain by six tick stages.**
   - `packages/desktop/apps/desktop/src/tick.rs:66-67` declares stage order:
     `INGEST_HYDRATE, INGEST_SERVERS, INGEST_LOCAL, INGEST_DISPATCH, INGEST_SESSION_PRE, INGEST_PAGES, INGEST_STREAM` (`tick.rs:30,42` define the two constants).
   - `workspace_registry.poll` is scheduled at `INGEST_HYDRATE` in `apps/desktop/src/workspace/registry.rs:547-551`:
     `builder.schedule(crate::tick::stage::INGEST_HYDRATE, "workspace_registry.poll", ...)`.
   - `tick.stream` is scheduled at `INGEST_STREAM` in `apps/desktop/src/kernel.rs:522-524` and calls `crate::tick::poll_stream`.
   - `tick::poll_stream` (`apps/desktop/src/tick.rs:551-559`) calls `incoming::poll(s, tx)` at `tick.rs:559`, which drains incoming session SSE events and runs `react_with`, which calls `crate::registry::on_session_event(self, ty, data, sid)` at `session/events/react.rs:346`.
   - Feature event hook `on_session_event` (`apps/desktop/src/workspace/registry.rs:163-218` bridge, feature `session_event` in `features/workspace-registry/src/sessions.rs:388-523`) applies `Deleted` synchronously by removing `id` from `SessionStore.entries` and recording a tombstone (`sessions.rs:309-317` and helper `:261-301`).

2. **Therefore, in the frame the SSE `session.deleted` event arrives, `restore_focus` runs too early at `INGEST_HYDRATE` and sees `present == true`.**
   - `features/workspace-registry/src/lib.rs:416` runs `flush_loads(host)` and `lib.rs:421` runs `changed |= crate::row_view::restore_focus(host, tx);` inside feature `poll`.
   - `restore_focus` (`row_view.rs:137-195`) reads live focus via `tx.focused()` (`row_view.rs:138`; Rune `rune-el/src/el/tx/keys.rs:227-238` documents: "Timers, polls and updates read the focus as they run").
   - At `INGEST_HYDRATE` in the arrival frame, `incoming::poll` has not yet run this frame, so `host.registry().sessions_for(&scope, &key)` (`row_view.rs:170`) still contains `session_id`. `doc.expanded(&key)` is also true (`row_view.rs:167`).
   - Thus `present` (`row_view.rs:167-172`) is `true` and `restore_focus` returns `false` at `row_view.rs:177-179` (`if owner.as_ref().is_some_and(|(_, present)| *present) { return false; }`). **No `tx.focus` is issued by Registry on the transition frame.**

3. **Same-frame later stage (`INGEST_STREAM`) removes the row and rebuilds `view`; commit runs Rune's default focus rescue.**
   - `tick.stream` (`INGEST_STREAM`) drains `session.deleted`, removes the session from `SessionStore.entries`, and marks the Registry slot/state dirty.
   - Frame `view` rebuild renders expanded rows from `s.registry().sessions_for(&scope, &key)` (`features/workspace-registry/src/view.rs:117` → `row_view.rs:51` loop), so the deleted row element `registry-row-session:{key}:{id}` is absent from the new tree.

4. **Rune commit `sync_requested_focus` has no `asked` request and falls through to `resolve_focus_rescue` -> `focus_fallback`, which chooses the next focusable sibling.**
   - Rune latches `Tx` focus requests into `self.kbd.focus_request` via `latch_focus` (`anomalyco/rune crates/rune-runtime/src/runtime/frame/latch.rs:200-202,233-244`), and applies them during commit in `sync_requested_focus` (`anomalyco/rune crates/rune-runtime/src/runtime/input/focus/sync.rs:164,211`).
   - `restore_focus` issued no `tx.focus` on the transition frame, so `asked` is `None` (`sync.rs:216-223`) and `restore` (`return_to` restore stack, `sync.rs:245-247`) is `None`.
   - `next_with_select` chain (`sync.rs:298-316`) tries in order:
     - `newly_requested_win` (`first_newly_requested` model-focused text inputs, `sync.rs:289-300`) -> none in Case A;
     - `asked` (`sync.rs:300`) -> `None`;
     - `virtual_picked` / `restore` / `entered` (`sync.rs:311-313`) -> none;
     - `can_keep_focus_path` for current focus (`sync.rs:314`, `can_keep_focus_path` `:644-655`) -> fails because old row path is not in new `nodes`;
     - `first_requested` fallback (`sync.rs:315`) -> not applicable to non-input row focus;
     - **`resolve_focus_rescue` (`sync.rs:316`)** -> `self.focus_fallback(...)` (`sync.rs:658-660`).
   - `focus_fallback` (`anomalyco/rune crates/rune-runtime/src/runtime/input/focus/set/fallback.rs:92-146` and doc policy `:73-86`, specifically `:83-85`):
     > "**It wasn't** (an item of a roving group, a control out of the Tab order): the next control after it that can take focus, else the one before, else the container, as a native list hands its selection to the neighbour."
   - The deleted session row is not a roving-group item (plain `.focusable(true)` `row()`, `row_view.rs:74-80`); its next focusable neighbour in the sidebar tree is the adjacent sibling session row (`ses_v5_swring_clean` / `ses_ev_create_clean`). Rune therefore moves focus to that sibling row and commits it. (`record_unmounted_focused` at `sync.rs:233` and `handoff` at `fallback.rs:108` allow this handoff for deleted controls.)

5. **From the next frame onward, `restore_focus` is structurally incapable of recognizing that the focused row was replaced by a sibling.**
   - `restore_focus` keeps **no memory** of the previously focused session-row key across frames (`row_view.rs:137-195` is stateless apart from `tx.focused()`; grep of `restore_focus` across feature confirms call site only at `lib.rs:421` with no previous-focus state field in `state.rs`).
   - In subsequent frames `tx.focused()` returns the **sibling session row key** `registry-row-session:{dir}:<sibling_session_id>`.
   - `row_view.rs:141` passes prefix check (`starts_with("registry-row-session:")`).
   - `row_view.rs:160-175` matches the workspace prefix and extracts `session_id` from the **current (sibling) focused key** (`row_view.rs:166` `focused.strip_prefix(&prefix)`), not the originally focused session.
   - `sessions_for` contains that sibling session -> `present = true` (`row_view.rs:167-172`) -> `row_view.rs:177` guard `present == true` returns `false` forever.
   - Matches observed UAT behavior: sibling row focused at ~0.17–0.45 s and unchanged at 4–5 s+.

### H4: In Case B, official active-tab switching on session deletion focuses `prompt` composer, which overwrites/outranks `restore_focus`, and `restore_focus` then bails because focus is no longer on a session row
**Verdict: Confirmed — explains Case B and why it diverges from Case A.**

1. When the focused session row's session is the **active open tab**, deleting it causes official session-deletion/tab handling to close/switch the active session tab to another open session tab (`select_tab`, `apps/desktop/src/shell/tabs/actions.rs:506-518` -> `select_tab_with_focus` -> `select_tab_mode_with_focus` `:523-535`; in Case B trace active route switched to `beta / Vis Approval` with open tab `Vis Approval` selected, per `t4-uncovered-focus-after-delete.png`).
2. Tab/route activation moves focus to composer `prompt` via `focus_opened_entry` (`apps/desktop/src/session/timeline/question.rs:158-175`, specifically `:167` `focus_session_entry(...)`, which calls `tx.focus("prompt", ring)` at `question.rs:152-153`; draft/new-tab path also sets model `self.composer.focused = true` at `tabs/actions.rs:498-500`).
3. Rune `Tx::focus` writes into a **single `Option` slot** `cold.focus_to` (`anomalyco/rune crates/rune-el/src/el/tx/focus.rs:54-56`: `self.cold_mut().focus_to = Some(...)`) and `latch_focus` takes only the last value (`latch.rs:233`). Rune's own docs state a request is replaced when "another focus is asked for" (`focus.rs:87-88`) and regression test `action_merge_tests.rs:93` asserts `"a later focus ask replaces the earlier one"`.
   - So any `restore_focus` `tx.focus(header)` issued earlier in the frame (or an earlier commit's one-shot `focus_request`, which is consumed via `self.kbd.focus_request.take()` at `sync.rs:211` rather than persisted) is superseded by official tab-switch `tx.focus("prompt")`.
   - Even if `restore_focus`'s `tx.focus(header)` and a model-level `composer.focused = true` land in the same commit, `sync_requested_focus` explicitly ranks `newly_requested_win` (`first_newly_requested`, any text input with `input.edit.focused == true` that was not focused before this commit, `sync.rs:263-292`) **above** `asked` (`sync.rs:298-300`), under the comment `sync.rs:259`: "A newly requested text field wins; a focused control otherwise retains focus." `tx.focus` docs repeat this (`rune-el/src/el/tx/focus.rs:52`: "A text field focused through its model (`TextEdit::focused`) in the same change wins over it").
4. Once focus settles on `prompt`, subsequent frames run `restore_focus` at `INGEST_HYDRATE` and read `tx.focused() == Some("prompt")` -> hits `if !focused.starts_with("registry-row-session:") { return false; }` at `row_view.rs:141-143`. It never restores to the workspace header, leaving focus on `prompt` indefinitely (observed stable from 312.6 ms to 4.0 s).

### Why the menu/dialog guard works (and its limits)

- `row_view.rs:144-148` checks feature-local `DialogState::Closed` and `MenuState::Closed` and returns `false` otherwise.
- Rune's own focus fallback also avoids modal layers (`focus_fallback` `fallback.rs:144-146` `modal_containing` -> `None`, and modal focus left to modal machine per doc `fallback.rs:90`).
- However, relying solely on feature-local `DialogState`/`MenuState` plus current `tx.focused()` prefix is insufficient for general "without stealing from dialogs/menus" and "user already moved focus elsewhere": if a non-Registry popup/overlay or OS focus change or user keyboard move happens between row loss and restore, a stateless post-hoc `tx.focused()` check cannot distinguish "framework moved focus because our row unmounted" from "user focused this control".

---

## 3. Root Cause (concise synthesis)

`restore_focus` (`features/workspace-registry/src/row_view.rs:137-195`) is a **stateless, single-frame heuristic invoked at the wrong pipeline point**:
1. **Wrong timing relative to mutation:** It runs only inside feature `poll` at tick stage `INGEST_HYDRATE` (`lib.rs:421`, scheduled at `apps/desktop/src/workspace/registry.rs:547-551`), which executes **before** `INGEST_STREAM` (`tick.rs:66-67`) where `tick.stream` -> `incoming::poll` (`kernel.rs:522`, `tick.rs:559`) -> `react_with` (`react.rs:346`) applies `session.deleted` to `SessionStore` (`sessions.rs:309-317`). On the frame the row is actually removed, `restore_focus` still sees `present == true` (`row_view.rs:167-179`) and emits nothing.
2. **Stateless inference after framework/official focus has already moved:** Because it never records which session-row element key held focus before the disappearance, `restore_focus` only checks the *current* `tx.focused()`:
   - After Rune's commit-time `sync_requested_focus` finds `asked == None` and unmounted focus cannot be kept (`sync.rs:298-316`), Rune's `resolve_focus_rescue` -> `focus_fallback` (`sync.rs:316,658-660`, `focus/set/fallback.rs:83-85,92-146`) moves focus to the next focusable neighbour (a sibling session row). On the next frame `restore_focus` reads that sibling's `session_id` from `tx.focused()`, finds `present == true` for the sibling, and bails at `row_view.rs:177-179` (Case A).
   - When the deleted row was the active session's tab, official tab switch calls `select_tab` -> `focus_opened_entry` -> `focus_session_entry` (`shell/tabs/actions.rs:506-535`, `session/timeline/question.rs:160-167,152-153`) which focuses `prompt` via `tx.focus("prompt")` (single-slot `focus_to` last-writer-wins at `rune-el/src/el/tx/focus.rs:55` + `latch.rs:233`) or model `composer.focused = true` (`tabs/actions.rs:498-500`, `nav/route.rs:54-55`), and model-focused text fields outrank `asked` in `sync_requested_focus` (`rune-runtime/src/runtime/input/focus/sync.rs:289-300`, comment `:259`). Once `tx.focused()` is `"prompt"`, `restore_focus` bails on the prefix check (`row_view.rs:141-143`) (Case B).
3. **Contract-target scope detail to align during closure:** When `owner` is not found in `doc.visible()` (`row_view.rs:180-189`), current code falls back to `visible.first()` header or `registry-add-folder-empty` (doc comment says "first visible workspace header", UAT `expected` says `owning visible workspace header/next header/empty Add`). Closure must ensure a deterministic, **mounted/shown/focusable** target following the UAT expected precedence (owning visible workspace header; else next/fallback visible workspace header; else empty-state Add `registry-add-folder-empty` — never `registry-add-folder-row` on an empty list, and only when the sidebar is actually rendered/shown).

---

## 4. Files Involved

- `packages/desktop/features/workspace-registry/src/row_view.rs` (195 physical lines):
  - `restore_focus` (`:137-195`) is stateless (reads only current `tx.focused()`), bails on sibling `present == true` (`:167-179`) and on non-`registry-row-session:` focus (`:141-143`); targets `workspace_header_key` / `visible.first()` / `"registry-add-folder-empty"` (`:180-189`).
- `packages/desktop/features/workspace-registry/src/lib.rs` (527 physical lines):
  - `poll` calls `restore_focus` at `:421` (at `INGEST_HYDRATE` via adapter schedule), after `flush_loads` (`:416`) but before `INGEST_STREAM` event ingestion; no focus-history tracking or post-unmount verification exists. Scope-switch cleanup at `:380-407` also clears scope session caches without a coordinated session-focus owner transition.
- `packages/desktop/features/workspace-registry/src/state.rs` (474 physical lines):
  - Feature-owned per-scope state `ScopeState` (`:57-64`) has `phase`, `generation`, `scroll`, `sessions`, `spelling_*` and **no** focused-session-row tracking or focus-restoration state machine fields (feature-local `ScopeState`/registry state can hold a small explicit state without touching `struct App` or adding StateSlots).
- `packages/desktop/features/workspace-registry/src/view.rs` (642 physical lines):
  - Renders `empty_state` (`registry-add-folder-empty`, `:185-192`) only when `visible.is_empty()` (`:73-74`), else workspace headers (`:95-115`) and `add_folder_row` (`registry-add-folder-row`, `:141,214-217`). Header key format `workspace_header_key` (`:42-44`) is correct.
- `packages/desktop/apps/desktop/src/workspace/registry.rs` (adapter):
  - Schedules `workspace_registry.poll` at `INGEST_HYDRATE` (`:547-551`); receives `session_event` notification from `on_session_event` (`:163-218`) which runs during `INGEST_STREAM` (`session/events/react.rs:346`, `tick.rs:559`).
  - Note: do not blindly "fix" by moving all of `workspace_registry.poll` later without checking `flush_loads`/hydration coupling; any post-ingest focus-settle check must preserve `INGEST_HYDRATE` responsibilities and avoid extra wakeups on collapsed/hidden sidebar (STAT-06 / X-01).
- Upstream/reference (do NOT edit in this Phase 4 repo fix — pinned Rune and official flows must remain unchanged):
  - `anomalyco/rune` `crates/rune-runtime/src/runtime/input/focus/sync.rs` (`sync_requested_focus` priority ladder `:259,289-316`, `resolve_asked_focus` `:557-581`, `resolve_focus_rescue` `:658-660`) and `.../focus/set/fallback.rs` (`focus_fallback` `:73-86,92-146`).
  - `anomalyco/rune` `crates/rune-el/src/el/tx/focus.rs` (`Tx::focus` `:46-56`, `focus_when_shown` `:83-91`) and `crates/rune-runtime/src/runtime/frame/latch.rs` (`latch_focus` `:200-244`).
  - `apps/desktop/src/shell/tabs/actions.rs` (`select_tab` `:506-518`, `select_tab_mode_with_focus` `:523-535`) and `session/timeline/question.rs` (`focus_opened_entry` `:160-175`, `tx.focus("prompt")` `:152-153`) — official open-tab behavior is intentionally unchanged per `STAT-07` and `UI-03`.

---

## 5. Suggested Fix Direction (NON-BINDING — planner chooses mechanism that achieves `missing` properties)

The binding contract is the UAT truth/`missing` properties. A robust mechanism must achieve all of the following together:

1. **Track focused session-row identity explicitly across frames in feature state** (e.g., small explicit state machine on feature-owned `ScopeState` or feature registry state per `ScopeState` in `state.rs:57-64`, cleared on scope switch/disable/unmount — NOT a loose set of booleans per `packages/desktop/AGENTS.md` explicit-state-machine rule):
   - Record the last known focused `registry-row-session:{dir_key}:{session_id}` key (and its owning `dir_key` + position/neighbour header context) while it is focused and `DialogState::Closed`/`MenuState::Closed`.
   - When that specific recorded row key is no longer present/rendered (deleted, unarchived filter, refresh, collapse of owner row, or scope/server switch) **and** its disappearance was not user navigation away to another still-visible control, request focus to the contract fallback target.
2. **Act AFTER the row removal has been committed to the tree, and make the focus request actually stick over Rune rescue and composer autofocus:**
   - Because `INGEST_HYDRATE` `poll` runs before `INGEST_STREAM` `session.deleted` removal, checking only at `INGEST_HYDRATE` misses the transition commit. Ensure the fallback runs after the store/render removal is visible to Rune's focus commit (for example: issue a persistent/waiting focus ask once removal is observed and retry/verify on the subsequent commit while the recorded pending restore is still armed and user has not intervened — `Tx::focus_when_shown` `rune-el/src/el/tx/focus.rs:83-91` waits across commits until target shows, but note its doc says it is dropped "when another focus is asked for", which would drop it if official tab switch asks `prompt` focus afterwards; therefore the feature must **re-assert/complete** its pending restore on a later poll/tick frame *after* official tab-switch focus settles rather than relying on a single `Tx::focus` call in the same frame as official `select_tab`).
   - Handle Case B explicitly: when deletion of an active session's row triggers official tab switch whose `focus_opened_entry` moves focus to `prompt` on a subsequent frame (`question.rs:153`), the feature's pending focus restoration (still armed from having recorded that exact session row as the pre-removal focus owner, and still within a short bounded restore window with zero user input events) must run **after** that official focus settle and win the final focus position on the target header. It must NOT run if the user themselves typed into `prompt` or pressed keys/clicked elsewhere (distinguish feature-issued restore continuation from user intent; cancel pending restore on user pointer/key input, menu/dialog open, or explicit focus command).
3. **Target selection and mount safety:**
   - Owning workspace header (`crate::view::workspace_header_key(&dir_key)` = `registry-row-workspace:{dir_key}`) when the owning workspace is still visible (even if collapsed — its header is still mounted).
   - If owning workspace header is no longer visible (e.g., owner removed from Registry / scope switch), target next visible workspace header (or first visible header per documented fallback precedence aligned with UAT expected), and only if no visible workspace header exists target `"registry-add-folder-empty"` (never `"registry-add-folder-row"` on an empty list — `view.rs:73-74,141` mounts `registry-add-folder-empty` only when `visible.is_empty()`).
   - Do not issue a doomed focus request that silently no-ops and burns the one-shot restore (`focus.rs:53` "Nothing happens when no such element shows") when sidebar is hidden/collapsed or Narrow mode or target header is not mounted/shown in current layout — keep pending restore bounded (do not spin forever; cancel cleanly when sidebar is not visible / user interacts / scope changes).
4. **Preserve guards and all passing Test 4 behaviors:**
   - Never steal from Registry dialog (`DialogState::Closed`), Registry menu (`MenuState::Closed`), or non-Registry modal/popup/menu focus (e.g., verify target/focus scope is not inside a modal layer or `popup-menu`; check how existing code detects popup/overlay focus if needed, without cross-feature deps).
   - Do not steal focus when user deliberately focused another workspace header, open tab, composer (`prompt`) by their own typing/click, or another app control — bind restoration to **the specific recorded focused session row disappearing**, not a broad timer that overrides focus for 1–2 seconds unconditionally.
   - Keep `ArrowDown`/`Home`/`End` `nav_order`, `open_session` click/Enter/Space, 2pt focus ring, `a11y_hidden` status slot, `label`/`description` unchanged. Keep semantic tokens and no i18n key changes.

---

## 6. Downstream Planner Constraints (verified)

- **Line caps (`packages/desktop/scripts/guardrails/arch-check.mjs` Rule 8):** `HARD_LINE_CAP = 800` raw physical lines (including comments/blank lines) in `apps/desktop/`, `features/`, and non-exempt `crates/`; **801 fails, zero exceptions**. Measured physical line counts now:
  - `features/workspace-registry/src/row_view.rs`: **195** lines
  - `features/workspace-registry/src/lib.rs`: **527** lines
  - `features/workspace-registry/src/state.rs`: **474** lines
  - `features/workspace-registry/src/view.rs`: **642** lines
  - `packages/desktop/apps/desktop/src/workspace/registry.rs`: check before editing if touched (prefer keeping fix inside feature crate files above, which have plenty of headroom; adapter changes should not be needed if feature-only state/poll handles it).
- **No automated tests:** `packages/desktop/AGENTS.md` and `arch-check` forbid `#[test]`, `#[cfg(test)]`, `tests.rs`, `*_test(s).rs`, `tests/` directories, mocks, golden files. Verify by:
  - `cargo check -p opencode-feature-workspace-registry --offline` and `cargo check -p opencode-desktop --offline` (and `cargo build -p opencode-desktop --offline` if running live check) with working directory `packages/desktop` (never `--manifest-path` from root per `packages/desktop/AGENTS.md`),
  - feature `cargo clippy -p opencode-feature-workspace-registry --no-deps --offline -- -D warnings`,
  - `pwsh scripts/guardrails.ps1` with working directory `packages/desktop`,
  - `pwsh scripts/web.ps1 -Check` if touching shared files compiled for wasm (feature crate compiles on wasm — check if feature code uses `std::time::Instant` or non-wasm APIs; avoid wall-clock `std::time` — use Rune poll `now: f64` already passed to `poll(host, now, tx)` in `lib.rs`!). **Important:** `poll` receives `now: f64` (`lib.rs` signature `poll(s, now, tx)`) — use `now` for any bounded restore window timing so `web-clock.ts` (`no std::time::Instant or SystemTime::now`) passes on `wasm32`.
- **State machine / state hygiene:** Follow `packages/desktop/AGENTS.md` "Explicit state machines" for any non-trivial restore lifecycle (explicit `enum` state rather than 3 loosely-coupled bool/Option flags). No new `struct App` fields (`App` effective fields must stay `<= 94`); feature-owned `ScopeState`/`WorkspaceRegistry` state in `state.rs` requires no `App` field changes. Keep `StateSlots` unchanged unless adding a slot via existing pattern without raising `App` fields.
- **No unsafe / no cross-feature deps / no new i18n keys / semantic tokens only:** Feature crate has `#![forbid(unsafe_code)]`; zero cross-feature dependencies; reuse existing focus keys and existing i18n strings (no copy changes needed).
- **Git rule:** Global rules forbid `git add` and `git commit` — executor/planner docs should record file lists and verification commands without running git staging or commits.

---

## 7. Reproduction Notes for Live Verification After Fix

After executor builds the desktop binary, run on a genuinely **uncovered, OS-foreground** window (avoid `RUNE_INSPECT_BACKGROUND=1` occlusion trap documented in `.planning/debug/session-list-event-flush-idle.md` and `04-UAT.md` Test 3 Evidence Notes):
1. Verify `GetForegroundWindow() == main_hwnd` and no overlapping visible windows above `main_hwnd` via Z-order walk before starting zero-input observation.
2. Focus an unopened session row via keyboard (`ArrowDown` from owning workspace header), confirm `tree` focused key == that row, delete via `DELETE /api/session/:id` with zero app input; expect focused key within ~1s to be `registry-row-workspace:{owner_dir_key}` and stay there at 3–4s.
3. Open session row via click/Enter so it is the active tab, focus its sidebar row (`focus_key` or keyboard), confirm focused key, delete via HTTP with zero app input; expect after official tab switch settles (allow up to ~1–2s) focused key to land on owning/next workspace header and remain stable at 4s — NOT on sibling session row and NOT on `prompt`.
4. Re-check menu-open guard (open `popup-menu` before triggering removal or while pending restore window active -> menu keeps focus, stays open) and normal ArrowDown order/open flows.

## Closure pointer (2027-01-02)

- **Status:** G-04-4 is closed by `04-02-PLAN.md` (`gap_ids: [G-04-4]`) and `04-02-SUMMARY.md` Cases A-F; corroborated by `04-VERIFICATION.md` (`gaps_closed`). Dated reconciliation record: `12-RECONCILIATION.md` (2027-01-02).
- **Caveat:** the closure real-host evidence is agent-driven synthetic-attendance, not human-attended; human UIA/focus/visual rows remain `pending (manual/human-attended)`.
- Historical diagnosis and frontmatter above are preserved unchanged.
