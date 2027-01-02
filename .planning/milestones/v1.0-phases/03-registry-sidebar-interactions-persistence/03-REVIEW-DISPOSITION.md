---
phase: "03"
review: 03-REVIEW.md
status: clean
findings:
  critical: 0
  warning: 4
  info: 3
  total: 7
open: 0
fixed: 7
skipped: 0
deferred: 0
total: 7
updated: 2027-01-02
---

# Phase 03 — Code Review Finding Disposition

| ID | Severity | Title | Disposition | Source / Reason |
|----|----------|-------|-------------|-----------------|
| WR-01 | warning | hydrate_scope spelling reset left spelling_stamp stale | fixed | d61bf671d4; re-review confirmed |
| WR-02 | warning | old menu dismiss callback cleared new menu ownership | fixed | 2a49cdf88a; re-review confirmed |
| WR-03 | warning | stale dialog Escape path restored old-scope focus before validation | fixed | f703687d0d; re-review confirmed |
| WR-04 | warning (necessity) | unreachable generation != 0 skip branch | fixed | 74feaf48e6; re-review confirmed |
| IN-01 | info | SUMMARY evidence command/line references drift | fixed | 12-RECONCILIATION.md dated 03-IN-01 erratum (correct command git diff --name-only bbb22becbb..HEAD -- packages/desktop; archived path .planning/milestones/v1.0-phases/03-registry-sidebar-interactions-persistence/03-01-SUMMARY.md; archived SUMMARY prose not rewritten; current line references verified) |
| IN-02 | info | ScrollState uses multiple bools (implicit state machine) | fixed | ScrollPhase enum (scroll.rs:21), ScrollState (scroll.rs:41), pure scroll_step (scroll.rs:100) and RefCell<ScrollState> in state.rs (state.rs:46) replace six Cell fields; p04-code-audit: OK (zero Cell fields, Persist only in is_user_source offset != state.saved), clippy -D warnings 0 diagnostics; Story variant 7 [Model/Story — persists()==false] (persists() == false); final-binary [Real-host — synthetic-attendance] A/B/C pass on SHA-256 3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059 per DBT-01; 03-IN-03/04-IN-04 closed on same evidence; Phase 12 ACC-06 applies; human pending (manual/human-attended). |
| IN-03 | info | Scroll restore one-shot flag risks when content grows/clamps | fixed | DC-14 Option A: scroll_step/scroll::drain (scroll.rs:100,282), after_stream (lib.rs:329,347); Story variant 7 [Model/Story — persists()==false] traces restore 420 on late growth and 99999 cap byte-identical; [Real-host — synthetic-attendance] pass on SHA-256 3bf471bfb28b7c605d927860ddf1814dabe0ce53614e8007782fc902613fe059 at UTC date 2026-12-30: A offset 420 (420±0.5), scrollTop 420, value byte-identical; B 99999 byte-identical value (SHA-256), updated_at unchanged, no post-2s jump; C1 Direct user scroll user_settled_offset 0 in SQLite, no pull-back past deadline. Synthetic-attendance; human pending (manual/human-attended); Phase 12 ACC-06. |
