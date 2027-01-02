//! Story variant 7 (`Scroll restore & retry`): model/Story observation text only on a
//! `persists() == false` in-memory fixture. Pure `scroll_step` traces and live in-memory
//! preview readouts are not real-host SQLite persistence or human-attended evidence.
use std::cell::{Cell, RefCell}; use opencode_feature_workspace_registry::{ ADD_OPEN_TIMEOUT_SECS, AddOpenEffect, AddOpenEvent, AddOpenIntent, AddOpenState, AddOutcome, AvailabilityEffect, AvailabilityEvent, AvailabilityState, HostPlatform, KnownAvailability, ProbeAnswer, ProbeFailKind, ProbeTag, RegistrySession, RegistryStatus, RegistryStatusCandidates, RowAvailability, ScrollEffect, ScrollEvent, ScrollPhase, ScrollState, WaterlineState, WorkspaceRegistry, apply_lift, availability_step, classify_add, clean_orphan_expanded, confirm_maintenance, directory_key, effective, fold_reset, maintenance_generation, maintenance_ready, needs_lift, next_waterline, open_maintenance_dialog, orphan_expanded_count, raw_protected_keys, remaining_hidden, required_row, required_waterline, scroll_step, seed_availability_for_fixture, seed_sessions_for_fixture, show_more, transition_add_open, }; use opencode_kit::servers::{ServerKey, ServerScope}; use rune::{El, ScrollSource, col, row, text}; use serde_json::json; use crate::App; use crate::palette::Pal;
thread_local! {
    /// Scenario index `0..6` for the detail block and cyclic preview target stage.
    static PREVIEW_STAGE: Cell<usize> = const { Cell::new(0) };
    /// Last `set_scroll_top` `changed` result observed by `'v'` advance (`None` before first run).
    static LAST_PREVIEW_CHANGED: Cell<Option<bool>> = const { Cell::new(None) };
    /// Variant-8 availability demo stage `0..4` cycled by `'p'`.
    static AVL_DEMO_STEP: Cell<usize> = const { Cell::new(0) };
    /// Last variant-8 `'p'` observation note computed from real in-memory state.
    static AVL_LAST_NOTE: RefCell<String> = const { RefCell::new(String::new()) };
    /// Variant-9 waterline demo scenario index `0..6` cycled by `'w'`.
    static WL_DEMO_STEP: Cell<usize> = const { Cell::new(0) };
    /// Variant-10 add auto-open demo scenario index `0..6` cycled by `'i'`.
    static ADD_OPEN_DEMO_STEP: Cell<usize> = const { Cell::new(0) };
    /// Last variant-10 `'i'` observation note derived from pure classify/trace values.
    static ADD_OPEN_LAST_NOTE: RefCell<String> = const { RefCell::new(String::new()) };
    static MAINT_DEMO_STEP: Cell<usize> = const { Cell::new(0) };
    static MAINT_LAST_NOTE: RefCell<String> = const { RefCell::new(String::new()) }; }
const PREVIEW_OFFSETS: [f64; 6] = [40.0, 120.0, 40.0, 0.0, 40.0, 0.0];
pub(super) fn fixture_value(s: &App) -> serde_json::Value { if *s.fixture_run.variant == 11 { return fixture11_value(s); } if *s.fixture_run.variant == 10 { return fixture10_value(s); }
    if *s.fixture_run.variant == 9 { return fixture9_value(s); }
    if *s.fixture_run.variant == 8 { return fixture8_value(s); }
    let entries = (0..30).map(|i| { let directory = match s.host_platform() { HostPlatform::Win32 => format!("D:\\work\\scroll-{i:02}"), HostPlatform::Darwin | HostPlatform::Linux => format!("/work/scroll-{i:02}"), }; json!({ "directory": directory, "title": format!("Scroll {i:02}"), "order": i, "createdAt": 10 + i * 10 }) }).collect::<Vec<_>>();
    json!({ "version": "workspace-registry.v1", "entries": entries, "scrollTop": 420, "expanded": {} }) }
pub(super) fn reset(_s: &App) { PREVIEW_STAGE.set(0); LAST_PREVIEW_CHANGED.set(None); reset8(); reset9(); reset10(); reset11(); }
pub(super) fn advance(s: &mut App) { if *s.fixture_run.variant != 7 { return; } PREVIEW_STAGE.set((PREVIEW_STAGE.get() + 1) % 6); let target = PREVIEW_OFFSETS[PREVIEW_STAGE.get()]; let changed = opencode_feature_workspace_registry::set_scroll_top(s, target); LAST_PREVIEW_CHANGED.set(Some(changed)); }
pub(super) fn panel(s: &App, p: &Pal) -> El { if *s.fixture_run.variant == 11 { return panel11(s, p); } if *s.fixture_run.variant == 10 { return panel10(s, p); }
    if *s.fixture_run.variant == 9 { return panel9(s, p); }
    if *s.fixture_run.variant == 8 { return panel8(s, p); }
    let b = [b1(), b2(), b3(), b4(), b5(), b6()]; let labels = ["restore 420 on late growth", "99999 cap byte-identical", "Direct user scroll cancel + persist once", "unchanged offset zero persist", "input cancel", "mode-off/scope-switch wake cancel"];
    let mut trace_section = col().key("registry-scroll-trace").w_full().gap(8.0).role("group").label("Scroll restore and retry trace, model/Story fixture, persists() == false").child(text("Scroll restore & retry (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in labels.iter().zip(b.iter()) { trace_section = trace_section.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted))); }
    let stage = PREVIEW_STAGE.get() % 6; let detail = b[stage].1.join("\n"); let trace_section = trace_section.child(text(format!("Selected scenario detail\n{detail}")).wrap().w_full().color(p.faint));
    let scope = s.active_server_scope(); let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope); let doc_top = doc.map_or(0.0, WorkspaceRegistry::scroll_top); let visible_count = doc.map_or(0, |d| d.visible().len());
    let changed_text = match LAST_PREVIEW_CHANGED.get() { Some(true) => "true", Some(false) => "false", None => "none", };
    let preview_section = col().key("registry-scroll-live-preview").w_full().gap(8.0).role("group").label("Live in-memory fixture preview, persists() == false").child(text("Live in-memory fixture preview (persists() == false)").wrap().w_full().color(p.text)).child(text(format!("doc_scrollTop={:?} visible_rows={} last_set_changed={} preview_stage={}", doc_top, visible_count, changed_text, PREVIEW_STAGE.get())).wrap().w_full().color(p.muted)).child(col().key("registry-scroll-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))).child(text("Observation text only. In-memory fixture (persists() == false), not real-host persistence or human-attendance evidence. Story scripts drive keys v, s, r, e only; never click quick-new buttons (they open official drafts/routes).").wrap().w_full().color(p.faint));
    col().key("registry-scroll-v11").w_full().gap(8.0).child(trace_section).child(preview_section) }
fn phase_tag(p: &ScrollPhase) -> &'static str { match p { ScrollPhase::WaitingRender { .. } => "waiting_render", ScrollPhase::Restoring { .. } => "restoring", ScrollPhase::Landed { .. } => "landed", ScrollPhase::Idle => "idle", } }
fn count_scroll_to(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::ScrollTo(_))).count() } fn count_wake_at(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::WakeAt(_))).count() }
fn count_cancel_wake(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::CancelWake)).count() } fn count_persist(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::Persist(_))).count() }
fn last_persist(e: &[ScrollEffect]) -> Option<f64> { e.iter().filter_map(|x| match x { ScrollEffect::Persist(v) => Some(*v), _ => None }).next_back() }
fn fx_tag(e: &[ScrollEffect]) -> String { if e.is_empty() { return "-".to_owned(); } e.iter().map(|x| match x { ScrollEffect::ScrollTo(_) => "st", ScrollEffect::WakeAt(_) => "w", ScrollEffect::CancelWake => "cw", ScrollEffect::Persist(_) => "p" }).collect::<Vec<_>>().join(",") }
struct TraceRun { st: ScrollState, all: Vec<ScrollEffect>, detail: Vec<String>, sim_stored: f64, wake_armed: bool, }
impl TraceRun { fn new(initial_saved: f64) -> Self { Self { st: ScrollState::new(initial_saved), all: Vec::new(), detail: Vec::new(), sim_stored: initial_saved, wake_armed: false } }
    fn push(&mut self, ev_tag: &str, ev: ScrollEvent) { let fx = scroll_step(&mut self.st, ev);
        for e in &fx { match e { ScrollEffect::Persist(v) => self.sim_stored = *v, ScrollEffect::WakeAt(_) => self.wake_armed = true, ScrollEffect::CancelWake => self.wake_armed = false, ScrollEffect::ScrollTo(_) => {} } }
        self.detail.push(format!("ev={} phase={} saved={:?} fx={}", ev_tag, phase_tag(&self.st.phase), self.st.saved, fx_tag(&fx))); self.all.extend(fx); } }
fn b1() -> (String, Vec<String>) { let mut r = TraceRun::new(420.0);
    r.push("init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None }); r.push("rendered@0.01", ScrollEvent::Rendered { now: 0.01 }); r.push("obs P max=120@0.05", ScrollEvent::Observed { now: 0.05, offset: 0.0, max: 120.0, source: ScrollSource::Programmatic }); r.push("obs P max=680@0.23", ScrollEvent::Observed { now: 0.23, offset: 0.0, max: 680.0, source: ScrollSource::Programmatic }); r.push("obs P landed@0.25", ScrollEvent::Observed { now: 0.25, offset: 420.0, max: 680.0, source: ScrollSource::Programmatic }); r.push("tick@0.30", ScrollEvent::Tick { now: 0.30 });
    let summary = format!("phase={} saved={:?} stored={:?} persist={} scroll_to={} wake_armed={}", phase_tag(&r.st.phase), r.st.saved, r.sim_stored, count_persist(&r.all), count_scroll_to(&r.all), r.wake_armed);
    (summary, r.detail) }
fn b2() -> (String, Vec<String>) { let mut r = TraceRun::new(99999.0);
    r.push("init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 519.83, source: ScrollSource::None }); r.push("rendered@0.01", ScrollEvent::Rendered { now: 0.01 }); r.push("obs P clamp@0.05", ScrollEvent::Observed { now: 0.05, offset: 519.83, max: 519.83, source: ScrollSource::Programmatic });
    for t in [0.11_f64, 0.31, 0.51, 0.71, 0.91, 1.11, 1.31, 1.51, 1.71, 1.91] { r.push(&format!("tick@{t}"), ScrollEvent::Tick { now: t }); }
    r.push("tick@2.05", ScrollEvent::Tick { now: 2.05 }); r.push("obs N post-expiry@2.20", ScrollEvent::Observed { now: 2.20, offset: 519.83, max: 519.83, source: ScrollSource::None });
    let summary = format!("phase={} saved={:?} stored={:?} stored_eq={} persist={} scroll_to={} wake_armed={}", phase_tag(&r.st.phase), r.st.saved, r.sim_stored, r.sim_stored == 99999.0, count_persist(&r.all), count_scroll_to(&r.all), r.wake_armed);
    (summary, r.detail) }
fn b3() -> (String, Vec<String>) { let mut ra = TraceRun::new(420.0);
    ra.push("A:init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None }); ra.push("A:rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    let m_a = ra.all.len(); ra.push("A:cancel@0.15", ScrollEvent::Observed { now: 0.15, offset: 168.0, max: 680.0, source: ScrollSource::Direct }); let m_b = ra.all.len();
    ra.push("A:tail P@0.20", ScrollEvent::Observed { now: 0.20, offset: 168.0, max: 680.0, source: ScrollSource::Programmatic }); ra.push("A:tail D@0.22", ScrollEvent::Observed { now: 0.22, offset: 168.0, max: 680.0, source: ScrollSource::Direct }); ra.push("A:tick@0.30", ScrollEvent::Tick { now: 0.30 });
    let cancel_p_a = count_persist(&ra.all[m_a..m_b]); let tail_st_a = count_scroll_to(&ra.all[m_b..]); let tail_p_a = count_persist(&ra.all[m_b..]);
    let mut rb = TraceRun::new(420.0);
    rb.push("B:init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None }); rb.push("B:rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    let m_a = rb.all.len(); rb.push("B:cancel@0.12", ScrollEvent::Observed { now: 0.12, offset: 96.0, max: 680.0, source: ScrollSource::Momentum }); let m_b = rb.all.len();
    rb.push("B:tail M@0.16", ScrollEvent::Observed { now: 0.16, offset: 96.0, max: 680.0, source: ScrollSource::Momentum }); rb.push("B:tick@0.20", ScrollEvent::Tick { now: 0.20 });
    let cancel_p_b = count_persist(&rb.all[m_a..m_b]); let tail_p_b = count_persist(&rb.all[m_b..]);
    let summary = format!("direct: phase={} saved={:?} cancel_p={} tail_st={} tail_p={}; mom: cancel_p={} tail_p={}", phase_tag(&ra.st.phase), ra.st.saved, cancel_p_a, tail_st_a, tail_p_a, cancel_p_b, tail_p_b);
    let mut detail = ra.detail; detail.extend(rb.detail);
    (summary, detail) }
fn b4() -> (String, Vec<String>) { let mut st = ScrollState { phase: ScrollPhase::Idle, saved: 168.0, observed: 168.0, max: 680.0 }; let mut all: Vec<ScrollEffect> = Vec::new(); let mut detail: Vec<String> = Vec::new();
    let events = [("user D@1.0", ScrollEvent::Observed { now: 1.0, offset: 168.0, max: 680.0, source: ScrollSource::Direct }), ("obs P@1.01", ScrollEvent::Observed { now: 1.01, offset: 168.0, max: 680.0, source: ScrollSource::Programmatic }), ("obs N@1.02", ScrollEvent::Observed { now: 1.02, offset: 168.0, max: 680.0, source: ScrollSource::None }), ("obs E@1.03", ScrollEvent::Observed { now: 1.03, offset: 168.0, max: 680.0, source: ScrollSource::EdgeReturn }), ("tick@1.1", ScrollEvent::Tick { now: 1.1 }), ];
    for (tag, ev) in events { let fx = scroll_step(&mut st, ev); detail.push(format!("ev={} phase={} saved={:?} fx={}", tag, phase_tag(&st.phase), st.saved, fx_tag(&fx))); all.extend(fx); }
    let summary = format!("phase={} saved={:?} persist={} effects={} scroll_to={} wake_at={}", phase_tag(&st.phase), st.saved, count_persist(&all), all.len(), count_scroll_to(&all), count_wake_at(&all));
    (summary, detail) }
fn b5() -> (String, Vec<String>) { let mut r = TraceRun::new(420.0);
    r.push("init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None }); r.push("rendered@0.01", ScrollEvent::Rendered { now: 0.01 }); r.push("obs P clamp@0.04", ScrollEvent::Observed { now: 0.04, offset: 120.0, max: 120.0, source: ScrollSource::Programmatic });
    let m0 = r.all.len(); r.push("input@0.08", ScrollEvent::UserInput { now: 0.08 }); let phase_after_input = r.st.phase.clone(); let m1 = r.all.len();
    r.push("input:tick@0.20", ScrollEvent::Tick { now: 0.20 }); r.push("input:obs P@0.25", ScrollEvent::Observed { now: 0.25, offset: 120.0, max: 120.0, source: ScrollSource::Programmatic }); r.push("input:tick@0.50", ScrollEvent::Tick { now: 0.50 }); r.push("input:tick@2.10", ScrollEvent::Tick { now: 2.10 }); let m2 = r.all.len();
    r.push("user:D@2.20", ScrollEvent::Observed { now: 2.20, offset: 136.0, max: 680.0, source: ScrollSource::Direct });
    let in_p = count_persist(&r.all[m0..m1]); let in_cw = count_cancel_wake(&r.all[m0..m1]); let later_st = count_scroll_to(&r.all[m1..m2]); let later_p = count_persist(&r.all[m1..m2]); let later_w = count_wake_at(&r.all[m1..m2]); let user_p = count_persist(&r.all[m2..]); let last_p = last_persist(&r.all[m2..]);
    let summary = format!("in_phase={} in_p={} in_cw={} later_st={} later_p={} later_w={} user_p={} last_p={:?}", phase_tag(&phase_after_input), in_p, in_cw, later_st, later_p, later_w, user_p, last_p);
    (summary, r.detail) }
fn b6() -> (String, Vec<String>) { let mut m1 = TraceRun::new(420.0);
    m1.push("A:init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None }); m1.push("A:rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    let ma = m1.all.len(); m1.push("A:disabled", ScrollEvent::Disabled); let mb = m1.all.len(); let phase_after_dis = m1.st.phase.clone();
    m1.push("A:tick@0.50", ScrollEvent::Tick { now: 0.50 });
    let off_cw = count_cancel_wake(&m1.all[ma..mb]); let off_p = count_persist(&m1.all[ma..mb]); let off_late_st = count_scroll_to(&m1.all[mb..]);
    let mut m2 = TraceRun::new(420.0);
    m2.push("B:init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None }); m2.push("B:rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    let mc = m2.all.len(); m2.push("B:reset", ScrollEvent::Reset { target: 88.0, observed: 0.0 }); let sw_cw = count_cancel_wake(&m2.all[mc..]); let sw_st = count_scroll_to(&m2.all[mc..]);
    let q: [(u8, u64, &str); 3] = [(1, 1, "old_scope"), (2, 1, "active"), (2, 9, "stale_gen")]; let active_scope = 2_u8; let active_gen = 1_u64;
    let kept = q.iter().filter(|(s, g, _)| *s == active_scope && *g == active_gen).count(); let dropped = q.len() - kept;
    let summary = format!("off: phase={} cw={} p={} late_st={}; sw: phase={} saved={:?} cw={} st={}; inbox: dropped={} kept={}", phase_tag(&phase_after_dis), off_cw, off_p, off_late_st, phase_tag(&m2.st.phase), m2.st.saved, sw_cw, sw_st, dropped, kept);
    let mut detail = m1.detail; detail.extend(m2.detail);
    (summary, detail) }
fn reset8() { AVL_DEMO_STEP.set(0); AVL_LAST_NOTE.with(|n| n.borrow_mut().clear()); }
fn avl_dirs(platform: HostPlatform) -> [String; 4] { ["avl-missing", "avl-open", "avl-closed", "avl-missing-collapsed"].map(|leaf| match platform { HostPlatform::Win32 => format!("D:\\work\\{leaf}"), HostPlatform::Darwin | HostPlatform::Linux => format!("/work/{leaf}") }) }
fn avl_keys(s: &App) -> [String; 4] { let platform = s.host_platform(); avl_dirs(platform).map(|d| directory_key(&d, platform)) }
fn fixture8_value(s: &App) -> serde_json::Value { let platform = s.host_platform(); let [d0, d1, d2, d3] = avl_dirs(platform); let (k0, k1) = (directory_key(&d0, platform), directory_key(&d1, platform)); json!({ "version": "workspace-registry.v1", "entries": [ { "directory": d0, "title": "avl-missing", "order": 0, "createdAt": 10 }, { "directory": d1, "title": "avl-open", "order": 1, "createdAt": 20 }, { "directory": d2, "title": "avl-closed", "order": 2, "createdAt": 30 }, { "directory": d3, "title": "avl-closed-unavail", "order": 3, "createdAt": 40 }, ], "scrollTop": 0, "expanded": { (k0): true, (k1): true } }) }
pub(super) fn seed_fixture(s: &mut App) { if *s.fixture_run.variant != 8 { return; } let scope = s.active_server_scope(); let k = avl_keys(s); let rows_vec = vec![(k[0].clone(), RowAvailability::Unavailable), (k[1].clone(), RowAvailability::Available), (k[2].clone(), RowAvailability::Available), (k[3].clone(), RowAvailability::Unavailable)]; let _ = opencode_feature_workspace_registry::prepare(s, 0.0); let _ = seed_availability_for_fixture(s, &scope, rows_vec); AVL_DEMO_STEP.set(0); AVL_LAST_NOTE.with(|n| n.borrow_mut().clear()); }
pub(super) fn advance_availability(s: &mut App) { if *s.fixture_run.variant != 8 { return; } let next = (AVL_DEMO_STEP.get() + 1) % 5; AVL_DEMO_STEP.set(next); apply_avl_stage(s, next); }
fn apply_avl_stage(s: &mut App, stage: usize) { let scope = s.active_server_scope(); let k0 = avl_keys(s)[0].clone(); let mut last_change = "none".to_owned();
    if stage == 1 { let _ = seed_availability_for_fixture(s, &scope, vec![(k0.clone(), RowAvailability::Unavailable)]); let stored = { let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); reg.get(&scope).is_some_and(|d| d.expanded(&k0)) }; last_change = opencode_feature_workspace_registry::set_expanded(s, &k0, !stored).to_string(); } else { let row = match stage { 2 => RowAvailability::Available, 3 => RowAvailability::Probing { attempt: 2, last: KnownAvailability::Available, deadline: 12.0 }, _ => RowAvailability::Unavailable }; let _ = seed_availability_for_fixture(s, &scope, vec![(k0.clone(), row)]); }
    let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope); let expanded0 = doc.is_some_and(|d| d.expanded(&k0)); let open0 = reg.row_open(&scope, &k0); let unavail0 = reg.is_unavailable(&scope, &k0); let json_value = doc.map(|d| d.to_json()); let json_expanded0 = json_value.as_ref().and_then(|v| v.get("expanded")).and_then(|m| m.get(&k0)).and_then(|v| v.as_bool()) == Some(true);
    AVL_LAST_NOTE.with(|n| *n.borrow_mut() = format!("stage={} expanded={} open={} unavail={} json_expanded={} last_change={}", stage, expanded0, open0, unavail0, json_expanded0, last_change)); }
fn avl_fx_tag(e: &[AvailabilityEffect]) -> String { if e.is_empty() { return "-".to_owned(); } e.iter().map(|x| match x { AvailabilityEffect::StartProbe { .. } => "sp", AvailabilityEffect::WakeAt(_) => "w", AvailabilityEffect::CancelWake => "cw" }).collect::<Vec<_>>().join(",") }
fn avl_ev(detail: &mut Vec<String>, tag: &str, fx: &[AvailabilityEffect], st: &AvailabilityState) { detail.push(format!("ev={} fx={} in_flight={} queued={}", tag, avl_fx_tag(fx), st.in_flight_count(), st.queued_count())); }
fn avl_first_probe(fx: &[AvailabilityEffect], key: &str) -> Option<ProbeTag> { fx.iter().find_map(|e| match e { AvailabilityEffect::StartProbe { key: k, tag, .. } if k == key => Some(tag.clone()), _ => None }) }
fn a1() -> (String, Vec<String>) { let mut st = AvailabilityState::default(); let mut detail = Vec::new(); let rows = ["k0", "k1", "k2", "k3", "k4", "k5"].map(|k| (k.to_owned(), format!("/work/t-{k}"))).to_vec();
    let fx1 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: ServerScope::local(), generation: 1, batch_epoch: 1, rows, now: 0.0 }); avl_ev(&mut detail, "cap:begin", &fx1, &st);
    let sp1 = fx1.iter().filter(|x| matches!(x, AvailabilityEffect::StartProbe { .. })).count(); let in_flight_1 = st.in_flight_count(); let first = fx1.iter().find_map(|e| match e { AvailabilityEffect::StartProbe { key, tag, .. } => Some((key.clone(), tag.clone())), _ => None });
    let fx2 = if let Some((key0, tag0)) = first { availability_step(&mut st, AvailabilityEvent::Complete { tag: tag0, key: key0, answer: ProbeAnswer::Available, now: 0.1 }) } else { Vec::new() }; avl_ev(&mut detail, "cap:complete0", &fx2, &st);
    let sp2 = fx2.iter().filter(|x| matches!(x, AvailabilityEffect::StartProbe { .. })).count();
    let summary = format!("start_first={} start_next={} max_in_flight={} queued_after={}", sp1, sp2, in_flight_1.max(st.in_flight_count()), st.queued_count());
    (summary, detail) }
fn a2() -> (String, Vec<String>) { let mut st = AvailabilityState::default(); let mut detail = Vec::new(); let scope = ServerScope::local(); let rows = || vec![("u1".to_owned(), "dir-u1".to_owned()), ("a1".to_owned(), "dir-a1".to_owned())];
    let fx1 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: scope.clone(), generation: 1, batch_epoch: 1, rows: rows(), now: 1.0 }); avl_ev(&mut detail, "prior:begin1", &fx1, &st);
    let (tu, ta) = (avl_first_probe(&fx1, "u1"), avl_first_probe(&fx1, "a1"));
    let fx_u1 = match tu { Some(tag) => availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "u1".to_owned(), answer: ProbeAnswer::Missing, now: 1.1 }), None => Vec::new() }; avl_ev(&mut detail, "prior:missing-u1", &fx_u1, &st);
    let fx_a1 = match ta { Some(tag) => availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "a1".to_owned(), answer: ProbeAnswer::Available, now: 1.2 }), None => Vec::new() }; avl_ev(&mut detail, "prior:available-a1", &fx_a1, &st);
    let fx2 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: scope.clone(), generation: 1, batch_epoch: 2, rows: rows(), now: 2.0 }); avl_ev(&mut detail, "prior:begin2", &fx2, &st);
    let probing_u_closed = st.row_forces_closed("u1"); let probing_a_closed = st.row_forces_closed("a1"); let (tu2, ta2) = (avl_first_probe(&fx2, "u1"), avl_first_probe(&fx2, "a1"));
    let fx_iu = match tu2 { Some(tag) => availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "u1".to_owned(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::ServerError), now: 2.1 }), None => Vec::new() }; avl_ev(&mut detail, "prior:inconcl-u1", &fx_iu, &st);
    let fx_ia = match ta2 { Some(tag) => availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "a1".to_owned(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::Timeout), now: 2.2 }), None => Vec::new() }; avl_ev(&mut detail, "prior:inconcl-a1", &fx_ia, &st);
    let inconcl_u_closed = st.row_forces_closed("u1"); let inconcl_a_closed = st.row_forces_closed("a1");
    let mut st_first = AvailabilityState::default(); let fx_f = availability_step(&mut st_first, AvailabilityEvent::BeginRound { scope: scope.clone(), generation: 1, batch_epoch: 1, rows: vec![("first".to_owned(), "dir-first".to_owned())], now: 3.0 });
    let fx_fi = match avl_first_probe(&fx_f, "first") { Some(tag) => availability_step(&mut st_first, AvailabilityEvent::Complete { tag, key: "first".to_owned(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::Transport), now: 3.1 }), None => Vec::new() }; avl_ev(&mut detail, "prior:first-inconcl", &fx_fi, &st_first);
    let summary = format!("probing_unavail_closed={} inconcl_unavail_kept={} probing_avail_open={} inconcl_avail_open={} first_inconcl_not_unavail={}", probing_u_closed, inconcl_u_closed, !probing_a_closed, !inconcl_a_closed, !st_first.row_forces_closed("first"));
    (summary, detail) }
fn a3() -> (String, Vec<String>) { let mut st = AvailabilityState::default(); let mut detail = Vec::new(); let mut ignored = 0; let mut unchanged_all = true;
    let fx0 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: ServerScope::local(), generation: 7, batch_epoch: 3, rows: vec![("r0".to_owned(), "dir-r0".to_owned())], now: 3.0 }); avl_ev(&mut detail, "stale:begin", &fx0, &st);
    if let Some(base_tag) = avl_first_probe(&fx0, "r0") { let bads = [ProbeTag { row_attempt: base_tag.row_attempt.wrapping_add(1), ..base_tag.clone() }, ProbeTag { batch_epoch: base_tag.batch_epoch.wrapping_add(1), ..base_tag.clone() }, ProbeTag { generation: base_tag.generation.wrapping_add(1), ..base_tag.clone() }];
        for (i, bad) in bads.into_iter().enumerate() { let before = st.clone(); let fx = availability_step(&mut st, AvailabilityEvent::Complete { tag: bad, key: "r0".to_owned(), answer: ProbeAnswer::Missing, now: 3.1 + i as f64 * 0.1 }); let ok = st == before && fx.is_empty(); unchanged_all &= ok; if ok { ignored += 1; } avl_ev(&mut detail, ["stale:bad-attempt", "stale:bad-epoch", "stale:bad-gen"][i], &fx, &st); }
        let _ = availability_step(&mut st, AvailabilityEvent::Invalidate); let before_inv = st.clone(); let fx_late = availability_step(&mut st, AvailabilityEvent::Complete { tag: base_tag, key: "r0".to_owned(), answer: ProbeAnswer::Missing, now: 3.9 }); let ok = st == before_inv && fx_late.is_empty(); unchanged_all &= ok; if ok { ignored += 1; } avl_ev(&mut detail, "stale:late-after-invalidate", &fx_late, &st); }
    let summary = format!("stale_ignored={} of=4 unchanged={} not_marked_unavailable={}", ignored, unchanged_all, !st.row_forces_closed("r0"));
    (summary, detail) }
fn a4() -> (String, Vec<String>) { let mut st = AvailabilityState::default(); let mut detail = Vec::new(); let fx0 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: ServerScope::local(), generation: 1, batch_epoch: 1, rows: vec![("s1".to_owned(), "dir-s1".to_owned())], now: 5.0 });
    if let Some(tag) = avl_first_probe(&fx0, "s1") { let _ = availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "s1".to_owned(), answer: ProbeAnswer::Available, now: 5.1 }); }
    let before = st.clone(); let mut all: Vec<AvailabilityEffect> = Vec::new();
    for (i, ev) in [AvailabilityEvent::SessionChanged, AvailabilityEvent::Tick { now: 5.2 }, AvailabilityEvent::Tick { now: 20.0 }].into_iter().enumerate() { let fx = availability_step(&mut st, ev); avl_ev(&mut detail, ["noise:session", "noise:tick5", "noise:tick20"][i], &fx, &st); all.extend(fx); }
    let starts = all.iter().filter(|x| matches!(x, AvailabilityEffect::StartProbe { .. })).count(); let summary = format!("events=3 effects={} starts={} state_unchanged={}", all.len(), starts, st == before);
    (summary, detail) }
fn panel8(s: &App, p: &Pal) -> El { let b = [a1(), a2(), a3(), a4()]; let labels = ["concurrency cap 4 over 6 rows", "Inconclusive preserves prior known", "stale tag completions ignored", "incremental and idle tick zero probe"];
    let mut trace = col().key("registry-availability-trace").w_full().gap(8.0).role("group").label("Availability machine trace, model/Story fixture, persists() == false").child(text("Availability trace (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in labels.iter().zip(b.iter()) { trace = trace.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted))); }
    let details = b.iter().flat_map(|(_, lines)| lines.iter()).cloned().collect::<Vec<String>>().join("\n"); let trace = trace.child(text(format!("Availability step trace\n{details}")).wrap().w_full().color(p.faint));
    let scope = s.active_server_scope(); let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope); let k = avl_keys(s);
    let expanded = [doc.is_some_and(|d| d.expanded(&k[0])), doc.is_some_and(|d| d.expanded(&k[1])), doc.is_some_and(|d| d.expanded(&k[2])), doc.is_some_and(|d| d.expanded(&k[3]))];
    let open = [reg.row_open(&scope, &k[0]), reg.row_open(&scope, &k[1]), reg.row_open(&scope, &k[2]), reg.row_open(&scope, &k[3])]; let unavail = [reg.is_unavailable(&scope, &k[0]), reg.is_unavailable(&scope, &k[1]), reg.is_unavailable(&scope, &k[2]), reg.is_unavailable(&scope, &k[3])];
    let json = doc.map(|d| d.to_json()); let json_exp0 = json.as_ref().and_then(|v| v.get("expanded")).and_then(|m| m.get(&k[0])).and_then(|v| v.as_bool()) == Some(true);
    let note = AVL_LAST_NOTE.with(|n| { let b = n.borrow(); if b.is_empty() { "none (press p to step header guard and availability)".to_owned() } else { b.clone() } });
    let preview = col().key("registry-availability-live-preview").w_full().gap(8.0).role("group").label("Live in-memory availability fixture preview, persists() == false").child(text("Live in-memory availability fixture preview (persists() == false)").wrap().w_full().color(p.text)).child(text(format!("r0(exp={} open={} unavail={} json_exp={}) r1(exp={} open={}) r2(exp={} open={} unavail={}) r3(exp={} open={} unavail={})", expanded[0], open[0], unavail[0], json_exp0, expanded[1], open[1], expanded[2], open[2], unavail[2], expanded[3], open[3], unavail[3])).wrap().w_full().color(p.muted)).child(text(format!("Last p step: {note}")).wrap().w_full().color(p.muted)).child(col().key("registry-availability-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))).child(text("Observation text only. In-memory fixture (persists() == false), model-only (probe transport disabled in fixture); not real-host persistence or human-attendance evidence. Story scripts use keys p, r, e only; never click quick-new on available rows (open_draft_in leaves Story) or session rows.").wrap().w_full().color(p.faint));
    col().key("registry-availability-v11").w_full().gap(8.0).child(trace).child(preview) }
fn reset9() { WL_DEMO_STEP.set(0); }
const WL_LABELS: [&str; 6] = [ "index 49 lifts to 50, index 50 does not (51-row slice)", "status and selection lift matrix", "fold baseline merges auto high-water", "Show more +5, tail reveal-all, boundaries 5/6/10/11", "monotonic hold and steady zero mutation", "document JSON has no waterline keys", ];
fn wl_dirs(platform: HostPlatform) -> [String; 2] { ["wl-many", "wl-small"].map(|leaf| match platform { HostPlatform::Win32 => format!("D:\\work\\{leaf}"), HostPlatform::Darwin | HostPlatform::Linux => format!("/work/{leaf}") }) }
fn wl_keys(s: &App) -> [String; 2] { let platform = s.host_platform(); wl_dirs(platform).map(|d| directory_key(&d, platform)) }
fn fixture9_value(s: &App) -> serde_json::Value { let platform = s.host_platform(); let [d0, d1] = wl_dirs(platform); let k0 = directory_key(&d0, platform); json!({ "version": "workspace-registry.v1", "entries": [ { "directory": d0, "title": "Waterline many", "order": 0, "createdAt": 10 }, { "directory": d1, "title": "Waterline small", "order": 1, "createdAt": 20 }, ], "scrollTop": 0, "expanded": { (k0): true } }) }
pub(super) fn seed_fixture9(s: &mut App) { if *s.fixture_run.variant != 9 { return; }
    let scope = s.active_server_scope(); let dirs = wl_dirs(s.host_platform()); let key = directory_key(&dirs[0], s.host_platform()); let server = crate::servers::runtime::active(s).clone();
    let _ = opencode_feature_workspace_registry::prepare(s, 0.0); let _ = crate::session_menu::hydrate(s); let _ = crate::session_viewed::poll(s, &mut rune::Tx::default());
    let rows: Vec<RegistrySession> = (0..12).map(|i| RegistrySession { id: format!("ses_p9_wl_{i:02}"), uid: format!("fixture:ses_p9_wl_{i:02}"), server: server.clone(), parent_id: None, archived: false, directory: dirs[0].clone(), title: format!("Waterline row {i:02}"), activity: 1000 - i as i64 * 10, status: if i == 0 { RegistryStatusCandidates::new(false, false, false, true, false) } else { RegistryStatusCandidates::new(false, false, false, false, false) }, }).collect();
    let _ = seed_sessions_for_fixture(s, &scope, vec![(key, rows)]); WL_DEMO_STEP.set(0); }
pub(super) fn advance_waterline(s: &mut App) { if *s.fixture_run.variant != 9 { return; } WL_DEMO_STEP.set((WL_DEMO_STEP.get() + 1) % 6); }
fn wl1() -> (String, Vec<String>) { let mut r49 = vec![(RegistryStatus::Idle, false); 51]; r49[49] = (RegistryStatus::Working, false); let mut r50 = vec![(RegistryStatus::Idle, false); 51]; r50[50] = (RegistryStatus::Working, false);
    let (req49, lift49, req50, lift50) = (required_waterline(&r49), required_row(49, RegistryStatus::Working, false), required_waterline(&r50), required_row(50, RegistryStatus::Working, false));
    let sel49 = required_row(49, RegistryStatus::Idle, true); let sel50 = required_row(50, RegistryStatus::Idle, true);
    let summary = format!("index49_required={} index49_lifts={} index50_required={} index50_lifts={} selected49_lifts={} selected50_lifts={}", req49, lift49, req50, lift50, sel49, sel50);
    (summary, vec![format!("rows=51 working_at=49 required_waterline={req49} row49_lifts={lift49}"), format!("rows=51 working_at=50 required_waterline={req50} row50_lifts={lift50} selected49={sel49} selected50={sel50}")]) }
fn wl2() -> (String, Vec<String>) { let m = [required_row(0, RegistryStatus::Working, false), required_row(0, RegistryStatus::Approval, false), required_row(0, RegistryStatus::Input, false), required_row(0, RegistryStatus::Unread, false), required_row(0, RegistryStatus::Failed, false), required_row(0, RegistryStatus::Idle, false), required_row(0, RegistryStatus::Idle, true), required_row(0, RegistryStatus::Failed, true), required_row(0, RegistryStatus::Unread, true)];
    let summary = format!("working={} approval={} input={} unread={} failed={} idle={} idle_sel={} failed_sel={} unread_sel={}", m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]);
    (summary, vec![format!("index=0 matrix={:?}", m)]) }
fn wl3() -> (String, Vec<String>) { let base = WaterlineState { stored: 8, auto_high: 12, required: 12 }; let folded = fold_reset(&base, 6); let mut copy = folded; let below = apply_lift(&mut copy, 9); let above = apply_lift(&mut copy, 13); let e_above = effective(20, copy.stored, copy.auto_high, copy.required);
    let low = fold_reset(&WaterlineState { stored: 5, auto_high: 0, required: 0 }, 7).stored;
    let summary = format!("fold_merged={} auto_cleared={} reopen_effective={} relift_below_baseline={} relift_above={} e_after_above={} low_baseline={}", folded.stored, folded.auto_high == 0 && folded.required == 0, effective(20, folded.stored, folded.auto_high, folded.required), below, above, e_above, low);
    (summary, vec![format!("fold_reset(stored=8,auto_high=12,required=12,required_at_fold=6) -> stored={} auto_high={} required={}", folded.stored, folded.auto_high, folded.required), format!("relift 9 -> {below}; relift 13 -> {above}; effective_after={e_above}; low_baseline={low}")]) }
fn wl4() -> (String, Vec<String>) { let mut st = WaterlineState::default(); let e0 = effective(12, st.stored, st.auto_high, st.required); let r0 = remaining_hidden(12, e0); let predicted = next_waterline(st.stored, e0, st.auto_high, 12);
    let c1 = show_more(&mut st, 12); let s1 = st.stored; let e1 = effective(12, st.stored, st.auto_high, st.required); let r1 = remaining_hidden(12, e1);
    let c2 = show_more(&mut st, 12); let s2 = st.stored; let e2 = effective(12, st.stored, st.auto_high, st.required); let r2 = remaining_hidden(12, e2);
    let c3 = show_more(&mut st, 12); let s3 = st.stored;
    let b5 = WaterlineState::default(); let e5 = effective(5, b5.stored, b5.auto_high, b5.required); let r5 = remaining_hidden(5, e5); let button5 = e5 < 5;
    let mut b6 = WaterlineState::default(); let e6 = effective(6, b6.stored, b6.auto_high, b6.required); let c6 = show_more(&mut b6, 6); let st6 = b6.stored;
    let mut b10 = WaterlineState::default(); let _ = show_more(&mut b10, 10); let st10 = b10.stored;
    let mut b11 = WaterlineState::default(); let c11 = show_more(&mut b11, 11); let st11a = b11.stored; let c11b = show_more(&mut b11, 11); let st11b = b11.stored;
    let summary = format!("total12_e0={} r0={} c1={} s1={} e1={} r1={} c2={} s2={} e2={} r2={} c3={} s3={} | total5_e={} r={} button={} | total6_e={} c={} s={} | total10_s={} | total11_c1={} s1={} c2={} s2={}", e0, r0, c1, s1, e1, r1, c2, s2, e2, r2, c3, s3, e5, r5, button5, e6, c6, st6, st10, c11, st11a, c11b, st11b);
    (summary, vec![format!("next_waterline(0,{e0},0,12)={predicted}; show_more x3 on total=12: stored={s1}->{s2}->{s3}"), format!("boundaries: total5 e={e5} r={r5}; total6 stored={st6}; total10 stored={st10}; total11 stored={st11a}->{st11b}")]) }
fn wl5() -> (String, Vec<String>) { let mut st = WaterlineState::default(); let floor_lift = apply_lift(&mut st, 5);
    let before_floor = st; let steady_floor = !needs_lift(&st, 5) && !apply_lift(&mut st, 5) && st == before_floor;
    let lift6 = apply_lift(&mut st, 6); let e6 = effective(20, st.stored, st.auto_high, st.required);
    let before_fall = st; let steady_fall = !apply_lift(&mut st, 4) && st == before_fall; let e_hold = effective(20, st.stored, st.auto_high, st.required);
    let click = show_more(&mut st, 12); let s_after = st.stored; let a_after = st.auto_high; let e_after = effective(12, st.stored, st.auto_high, st.required);
    let before_steady = st; let steady_after_click = !apply_lift(&mut st, 6) && st == before_steady;
    let lift_at_total = apply_lift(&mut st, 12); let e_at_total = effective(12, st.stored, st.auto_high, st.required);
    let summary = format!("floor_lift={} steady_floor={} lift6={} e6={} steady_fall={} e_hold={} click={} s_after_click={} a_after_click={} e_after_click={} steady_after_click={} lift_at_total={} e_at_total={}", floor_lift, steady_floor, lift6, e6, steady_fall, e_hold, click, s_after, a_after, e_after, steady_after_click, lift_at_total, e_at_total);
    (summary, vec![format!("floor=5 lift={floor_lift} steady={steady_floor}; lift6={lift6} e6={e6}"), format!("fall steady={steady_fall} e_hold={e_hold}; click={click} stored={s_after} auto={a_after} e={e_after}"), format!("steady_after_click={steady_after_click} lift_at_total={lift_at_total} e_at_total={e_at_total}")]) }
fn wl6() -> (String, Vec<String>) { let value = WorkspaceRegistry::default().to_json(); let mut keys = value.as_object().map(|m| m.keys().cloned().collect::<Vec<String>>()).unwrap_or_default(); keys.sort();
    let keys_text = keys.join(","); let waterline_keys = keys.iter().any(|k| matches!(k.as_str(), "waterline" | "watermark" | "revealed"));
    let text = serde_json::to_string(&value).map_or_else(|_| String::new(), |text| text); let text_has_waterline = text.contains("waterline") || text.contains("watermark") || text.contains("revealed");
    let summary = format!("keys={} waterline_keys={} text_has_waterline={}", keys_text, waterline_keys, text_has_waterline);
    (summary, vec![format!("WorkspaceRegistry::default().to_json() keys={keys_text}; waterline_keys={waterline_keys}; text_has_waterline={text_has_waterline}")]) }
fn panel9(s: &App, p: &Pal) -> El { let b = [wl1(), wl2(), wl3(), wl4(), wl5(), wl6()];
    let mut trace = col().key("registry-waterline-trace").w_full().gap(8.0).role("group").label("Waterline trace, model/Story fixture, persists() == false").child(text("Waterline trace (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in WL_LABELS.iter().zip(b.iter()) { trace = trace.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted))); }
    let idx = WL_DEMO_STEP.get() % 6; let detail = b[idx].1.join("\n"); let trace = trace.child(text(format!("Waterline detail [{idx}]\n{detail}")).wrap().w_full().color(p.faint));
    let scope = s.active_server_scope(); let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope); let keys = wl_keys(s); let wl_key = keys[0].clone();
    let state = reg.waterline_for(&scope, &wl_key); let expanded = doc.is_some_and(|d| d.expanded(&wl_key));
    let shown = effective(12, state.stored, state.auto_high, state.required); let remaining = remaining_hidden(12, shown);
    let json_waterline = doc.map(|d| d.to_json()).is_some_and(|v| v.as_object().is_some_and(|m| m.keys().any(|k| matches!(k.as_str(), "waterline" | "watermark" | "revealed"))));
    let preview = col().key("registry-waterline-live-preview").w_full().gap(8.0).role("group").label("Live in-memory waterline fixture preview, persists() == false").child(text("Live in-memory waterline fixture preview (persists() == false)").wrap().w_full().color(p.text)).child(text(format!("wl-many(expanded={} total=12 shown={} remaining={} stored={} auto_high={} required={} json_waterline={})", expanded, shown, remaining, state.stored, state.auto_high, state.required, json_waterline)).wrap().w_full().color(p.muted)).child(col().key("registry-waterline-preview-box").w_full().h(430.0).child(crate::registry::view(s, p))).child(text("Observation text only. In-memory fixture (persists() == false), model-only; clicking Show more in the preview runs the real in-memory waterline edge and stays inside the Story; never click quick-new or session rows (they open official drafts/routes).").wrap().w_full().color(p.faint));
    col().key("registry-waterline-v11").w_full().gap(8.0).child(trace).child(preview) }
fn reset10() { ADD_OPEN_DEMO_STEP.set(0); ADD_OPEN_LAST_NOTE.with(|n| n.borrow_mut().clear()); }
fn ao_dirs(platform: HostPlatform) -> [String; 2] { ["ao-open", "ao-restore"].map(|leaf| match platform { HostPlatform::Win32 => format!("D:\\work\\{leaf}"), HostPlatform::Darwin | HostPlatform::Linux => format!("/work/{leaf}") }) }
fn fixture10_value(s: &App) -> serde_json::Value { let platform = s.host_platform(); let [d0, d1] = ao_dirs(platform); let k0 = directory_key(&d0, platform);
    json!({ "version": "workspace-registry.v1", "entries": [
        { "directory": d0, "title": "Add-open visible", "order": 0, "createdAt": 10 },
        { "directory": d1, "title": "Add-open restore", "order": 1, "createdAt": 20, "removedAt": 25 },
    ], "scrollTop": 0, "expanded": { (k0): true } }) }
pub(super) fn seed_fixture10(s: &mut App) { if *s.fixture_run.variant != 10 { return; }
    let _ = opencode_feature_workspace_registry::prepare(s, 0.0);
    reset10(); }
const AO_ATTEMPTS: [u64; 6] = [1, 3, 2, 1, 1, 1];
const AO_LABELS: [&str; 6] = [
    "AOP-01/AOP-07 deadline 9.999s/10.0s Awaiting+Opening, SessionsReady keeps due and emits no WatchStop",
    "AOP-04/AOP-09 replacement from Awaiting/Opening + stale SessionsReady/Opened/OpenFailed/WatchTimedOut ignored",
    "AOP-10/AOP-11 Disposed Awaiting/Opening -> Idle+WatchStop, Failed/Idle Disposed, new Add after Disposed/Failed",
    "AOP-02 classify AddedNew/Restored/DuplicateVisible/Rejected from pure add outcomes",
    "AOP-03/AOP-06/AOP-08/AOP-12 unavailable OpenFailed silent Failed+WatchStop, Opened Idle+WatchStop, one open effect per Opening",
    "AOP-01/AOP-05 effect taxonomy WatchStart/WatchStop/OpenRecent/OpenDraft with no Toast/Dialog/Persist/Scroll variant",
];
fn ao_registered(attempt: u64, now: f64) -> AddOpenEvent { AddOpenEvent::Registered { attempt, scope: ServerScope::local(), server: ServerKey::new("local"), generation: 1, dir_key: "ao-key".to_owned(), directory: "ao-dir".to_owned(), query_directory: "ao-query".to_owned(), intent: AddOpenIntent::default(), now } }
fn ao_state_tag(st: &AddOpenState) -> &'static str { match st { AddOpenState::Idle => "Idle", AddOpenState::Awaiting { .. } => "Awaiting", AddOpenState::Opening { .. } => "Opening", AddOpenState::Failed { .. } => "Failed", } }
fn ao_effect_tag(e: &AddOpenEffect) -> &'static str { match e { AddOpenEffect::WatchStart { .. } => "WatchStart", AddOpenEffect::WatchStop => "WatchStop", AddOpenEffect::OpenRecent { .. } => "OpenRecent", AddOpenEffect::OpenDraft { .. } => "OpenDraft", } }
fn ao_fx_tag(e: &[AddOpenEffect]) -> String { if e.is_empty() { return "-".to_owned(); } e.iter().map(ao_effect_tag).collect::<Vec<_>>().join(",") }
fn ao_outcomes(platform: HostPlatform) -> [AddOutcome; 4] { let dirs = ao_dirs(platform); let visible_json = json!({ "version": "workspace-registry.v1", "entries": [{ "directory": dirs[0].clone(), "title": "ao-open", "order": 0, "createdAt": 10 }] });
    let visible = WorkspaceRegistry::from_json_for(&visible_json, platform);
    let mut restored = WorkspaceRegistry::default(); let _ = restored.register(&dirs[1], platform, 10); let _ = restored.remove(&dirs[1], platform, 20);
    let fresh = WorkspaceRegistry::default();
    [classify_add(Some(&fresh), &dirs[0], platform), classify_add(Some(&restored), &dirs[1], platform), classify_add(Some(&visible), &dirs[0], platform), classify_add(None, &dirs[0], platform)] }
fn ao_outcome_label(o: &AddOutcome) -> &'static str { match o { AddOutcome::AddedNew { .. } => "AddedNew", AddOutcome::Restored { .. } => "Restored", AddOutcome::DuplicateVisible { .. } => "DuplicateVisible", AddOutcome::Rejected => "Rejected", } }
fn ao_step_note(platform: HostPlatform, index: usize) -> String { let outcomes = ao_outcomes(platform); format!("scenario={} last_outcome={} last_attempt={}", index, ao_outcome_label(&outcomes[index % outcomes.len()]), AO_ATTEMPTS[index % AO_ATTEMPTS.len()]) }
fn ao_check_stale(st: &mut AddOpenState, event: AddOpenEvent, label: &str, detail: &mut Vec<String>) -> bool { let before = st.clone(); let fx = transition_add_open(st, event); let ok = *st == before && fx.is_empty(); detail.push(format!("stale={} unchanged={} fx={} state={}", label, ok, ao_fx_tag(&fx), ao_state_tag(st))); ok }
pub(super) fn advance_add_open(s: &mut App) { if *s.fixture_run.variant != 10 { return; }
    let next = (ADD_OPEN_DEMO_STEP.get() + 1) % 6; ADD_OPEN_DEMO_STEP.set(next);
    let note = ao_step_note(s.host_platform(), next); ADD_OPEN_LAST_NOTE.with(|n| *n.borrow_mut() = note); }
fn ao1() -> (String, Vec<String>) { let mut detail = Vec::new(); let mut st = AddOpenState::Idle;
    let fx_start = transition_add_open(&mut st, ao_registered(1, 0.0)); detail.push(format!("awaiting: registered@0.0 state={} fx={}", ao_state_tag(&st), ao_fx_tag(&fx_start)));
    let before_9999 = st.clone(); let fx_await_9999 = transition_add_open(&mut st, AddOpenEvent::WatchTimedOut { attempt: 1, now: 9.999 }); let await_9999_unchanged = st == before_9999;
    detail.push(format!("awaiting: watch.timed-out@9.999 unchanged={} fx={}", await_9999_unchanged, ao_fx_tag(&fx_await_9999)));
    let fx_await_10 = transition_add_open(&mut st, AddOpenEvent::WatchTimedOut { attempt: 1, now: 10.0 }); let await_10_state = ao_state_tag(&st); let await_10_fx = ao_fx_tag(&fx_await_10);
    detail.push(format!("awaiting: watch.timed-out@10.0 state={} fx={}", await_10_state, await_10_fx.as_str()));
    let mut st2 = AddOpenState::Idle; let _ = transition_add_open(&mut st2, ao_registered(1, 0.0));
    let fx_ready = transition_add_open(&mut st2, AddOpenEvent::SessionsReady { attempt: 1, recent_session_id: Some("ses_ao_1".to_owned()) });
    let ready_due_kept = matches!(&st2, AddOpenState::Opening { due, .. } if *due == ADD_OPEN_TIMEOUT_SECS); let ready_fx = ao_fx_tag(&fx_ready); let ready_watch_stop = fx_ready.iter().any(|e| matches!(e, AddOpenEffect::WatchStop));
    detail.push(format!("opening: sessions.ready due_kept={} fx={} watch_stop={}", ready_due_kept, ready_fx.as_str(), ready_watch_stop));
    let before_open_9999 = st2.clone(); let fx_open_9999 = transition_add_open(&mut st2, AddOpenEvent::WatchTimedOut { attempt: 1, now: 9.999 }); let open_9999_unchanged = st2 == before_open_9999;
    detail.push(format!("opening: watch.timed-out@9.999 unchanged={} fx={}", open_9999_unchanged, ao_fx_tag(&fx_open_9999)));
    let fx_open_10 = transition_add_open(&mut st2, AddOpenEvent::WatchTimedOut { attempt: 1, now: 10.0 }); let open_10_state = ao_state_tag(&st2); let open_10_fx = ao_fx_tag(&fx_open_10);
    detail.push(format!("opening: watch.timed-out@10.0 state={} fx={}", open_10_state, open_10_fx.as_str()));
    let summary = format!("await9999_unchanged={} await1000_state={} await1000_fx={} ready_due_kept={} ready_fx={} ready_watch_stop={} open9999_unchanged={} open1000_state={} open1000_fx={}", await_9999_unchanged, await_10_state, await_10_fx.as_str(), ready_due_kept, ready_fx.as_str(), ready_watch_stop, open_9999_unchanged, open_10_state, open_10_fx.as_str());
    (summary, detail) }
fn ao2() -> (String, Vec<String>) { let mut detail = Vec::new(); let mut st = AddOpenState::Idle; let mut ignored = 0usize; let mut total = 0usize;
    let _ = transition_add_open(&mut st, ao_registered(1, 0.0));
    let fx_replace2 = transition_add_open(&mut st, ao_registered(2, 3.0));
    let replace2_due = match &st { AddOpenState::Awaiting { due, attempt, .. } if *attempt == 2 => *due, _ => -1.0 };
    detail.push(format!("replace awaiting attempt1->2 due={} fx={}", replace2_due, ao_fx_tag(&fx_replace2)));
    let stale1 = [("attempt1.sessions_ready", AddOpenEvent::SessionsReady { attempt: 1, recent_session_id: None }), ("attempt1.opened", AddOpenEvent::Opened { attempt: 1 }), ("attempt1.open_failed", AddOpenEvent::OpenFailed { attempt: 1 }), ("attempt1.watch_timed_out", AddOpenEvent::WatchTimedOut { attempt: 1, now: 99.0 })];
    for (label, ev) in stale1 { total += 1; if ao_check_stale(&mut st, ev, label, &mut detail) { ignored += 1; } }
    let mut st_open = st.clone();
    let fx_ready_recent = transition_add_open(&mut st_open, AddOpenEvent::SessionsReady { attempt: 2, recent_session_id: Some("ses_ao_recent".to_owned()) });
    let ready_recent_once = fx_ready_recent.iter().filter(|e| matches!(e, AddOpenEffect::OpenRecent { .. })).count() == 1;
    detail.push(format!("ready(attempt2, Some) fx={} open_once={}", ao_fx_tag(&fx_ready_recent), ready_recent_once));
    let stale1_open = [("opening.attempt1.sessions_ready", AddOpenEvent::SessionsReady { attempt: 1, recent_session_id: None }), ("opening.attempt1.opened", AddOpenEvent::Opened { attempt: 1 }), ("opening.attempt1.open_failed", AddOpenEvent::OpenFailed { attempt: 1 }), ("opening.attempt1.watch_timed_out", AddOpenEvent::WatchTimedOut { attempt: 1, now: 99.0 })];
    for (label, ev) in stale1_open { total += 1; if ao_check_stale(&mut st_open, ev, label, &mut detail) { ignored += 1; } }
    let fx_replace3 = transition_add_open(&mut st_open, ao_registered(3, 4.0));
    let replace3_state = ao_state_tag(&st_open); let replace3_due = match &st_open { AddOpenState::Awaiting { due, attempt, .. } if *attempt == 3 => *due, _ => -1.0 };
    detail.push(format!("replace opening attempt2->3 state={} due={} fx={}", replace3_state, replace3_due, ao_fx_tag(&fx_replace3)));
    let stale2 = [("attempt2.sessions_ready", AddOpenEvent::SessionsReady { attempt: 2, recent_session_id: Some("ses_ao_old".to_owned()) }), ("attempt2.opened", AddOpenEvent::Opened { attempt: 2 }), ("attempt2.open_failed", AddOpenEvent::OpenFailed { attempt: 2 }), ("attempt2.watch_timed_out", AddOpenEvent::WatchTimedOut { attempt: 2, now: 99.0 })];
    for (label, ev) in stale2 { total += 1; if ao_check_stale(&mut st_open, ev, label, &mut detail) { ignored += 1; } }
    let mut st_draft = AddOpenState::Idle; let _ = transition_add_open(&mut st_draft, ao_registered(5, 5.0));
    let fx_ready_draft = transition_add_open(&mut st_draft, AddOpenEvent::SessionsReady { attempt: 5, recent_session_id: None });
    let ready_draft_once = fx_ready_draft.iter().filter(|e| matches!(e, AddOpenEffect::OpenDraft { .. })).count() == 1; let ready_draft_fx = ao_fx_tag(&fx_ready_draft);
    detail.push(format!("ready(attempt5, None) fx={}", ready_draft_fx.as_str()));
    let summary = format!("replace2_due={} replace3_state={} replace3_due={} stale_ignored={} stale_of={} stale_unchanged={} ready_recent_once={} ready_draft_once={} ready_draft_fx={}", replace2_due, replace3_state, replace3_due, ignored, total, ignored == total, ready_recent_once, ready_draft_once, ready_draft_fx.as_str());
    (summary, detail) }
fn ao3() -> (String, Vec<String>) { let mut detail = Vec::new();
    let mut st_a = AddOpenState::Idle; let _ = transition_add_open(&mut st_a, ao_registered(1, 0.0)); let fx_a = transition_add_open(&mut st_a, AddOpenEvent::Disposed);
    let disposed_a_state = ao_state_tag(&st_a); let disposed_a_fx = ao_fx_tag(&fx_a);
    detail.push(format!("dispose awaiting: state={} fx={}", disposed_a_state, disposed_a_fx.as_str()));
    let mut st_o = AddOpenState::Idle; let _ = transition_add_open(&mut st_o, ao_registered(2, 0.0)); let _ = transition_add_open(&mut st_o, AddOpenEvent::SessionsReady { attempt: 2, recent_session_id: None }); let fx_o = transition_add_open(&mut st_o, AddOpenEvent::Disposed);
    let disposed_o_state = ao_state_tag(&st_o); let disposed_o_fx = ao_fx_tag(&fx_o);
    detail.push(format!("dispose opening: state={} fx={}", disposed_o_state, disposed_o_fx.as_str()));
    let mut st_f = AddOpenState::Idle; let _ = transition_add_open(&mut st_f, ao_registered(1, 0.0)); let _ = transition_add_open(&mut st_f, AddOpenEvent::WatchTimedOut { attempt: 1, now: 10.0 }); let fx_f = transition_add_open(&mut st_f, AddOpenEvent::Disposed);
    let disposed_f_state = ao_state_tag(&st_f); let disposed_f_fx = ao_fx_tag(&fx_f);
    detail.push(format!("dispose failed: state={} fx={}", disposed_f_state, disposed_f_fx.as_str()));
    let mut st_i = AddOpenState::Idle; let before_i = st_i.clone(); let fx_i = transition_add_open(&mut st_i, AddOpenEvent::Disposed);
    let disposed_i_unchanged = st_i == before_i; let disposed_i_fx = ao_fx_tag(&fx_i);
    let fx_add_after_dispose = transition_add_open(&mut st_o, ao_registered(3, 20.0)); let add_dispose_state = ao_state_tag(&st_o); let add_dispose_fx = ao_fx_tag(&fx_add_after_dispose);
    let mut st_f2 = AddOpenState::Idle; let _ = transition_add_open(&mut st_f2, ao_registered(1, 0.0)); let _ = transition_add_open(&mut st_f2, AddOpenEvent::WatchTimedOut { attempt: 1, now: 10.0 });
    let fx_add_after_failed = transition_add_open(&mut st_f2, ao_registered(2, 21.0)); let add_failed_state = ao_state_tag(&st_f2); let add_failed_fx = ao_fx_tag(&fx_add_after_failed);
    let add_failed_due = match &st_f2 { AddOpenState::Awaiting { due, attempt, .. } if *attempt == 2 => *due, _ => -1.0 };
    detail.push(format!("new add after dispose: state={} fx={}; after failed: state={} due={} fx={}", add_dispose_state, add_dispose_fx.as_str(), add_failed_state, add_failed_due, add_failed_fx.as_str()));
    let summary = format!("dispose_awaiting_state={} dispose_awaiting_fx={} dispose_opening_state={} dispose_opening_fx={} dispose_failed_state={} dispose_failed_fx={} dispose_idle_unchanged={} dispose_idle_fx={} add_after_dispose_state={} add_after_dispose_fx={} add_after_failed_state={} add_after_failed_due={} add_after_failed_fx={}", disposed_a_state, disposed_a_fx.as_str(), disposed_o_state, disposed_o_fx.as_str(), disposed_f_state, disposed_f_fx.as_str(), disposed_i_unchanged, disposed_i_fx.as_str(), add_dispose_state, add_dispose_fx.as_str(), add_failed_state, add_failed_due, add_failed_fx.as_str());
    (summary, detail) }
fn ao4() -> (String, Vec<String>) { let platform = HostPlatform::Linux; let dir_open = "/work/ao-open"; let dir_restore = "/work/ao-restore";
    let visible_json = json!({ "version": "workspace-registry.v1", "entries": [{ "directory": dir_open, "title": "ao-open", "order": 0, "createdAt": 10 }] });
    let visible = WorkspaceRegistry::from_json_for(&visible_json, platform);
    let mut restored = WorkspaceRegistry::default(); let _ = restored.register(dir_restore, platform, 10); let _ = restored.remove(dir_restore, platform, 20);
    let fresh = WorkspaceRegistry::default();
    let added = classify_add(Some(&fresh), dir_open, platform); let restored_out = classify_add(Some(&restored), dir_restore, platform); let duplicate = classify_add(Some(&visible), dir_open, platform); let rejected_none = classify_add(None, dir_open, platform); let rejected_relative = classify_add(Some(&fresh), "relative/path", platform);
    let labels = [ao_outcome_label(&added), ao_outcome_label(&restored_out), ao_outcome_label(&duplicate), ao_outcome_label(&rejected_none), ao_outcome_label(&rejected_relative)];
    let mut distinct = labels.as_slice().to_vec(); distinct.sort(); distinct.dedup(); let distinct_count = distinct.len();
    let detail = vec![format!("fresh -> {}", labels[0]), format!("removed record -> {}", labels[1]), format!("visible record -> {}", labels[2]), format!("None doc -> {}", labels[3]), format!("unregistrable relative -> {}", labels[4])];
    let summary = format!("added={} restored={} duplicate={} rejected_none={} rejected_relative={} distinct_outcomes={}", labels[0], labels[1], labels[2], labels[3], labels[4], distinct_count);
    (summary, detail) }
fn ao5() -> (String, Vec<String>) { let mut detail = Vec::new();
    let mut st_unavail = AddOpenState::Idle; let _ = transition_add_open(&mut st_unavail, ao_registered(1, 0.0)); let fx_unavail = transition_add_open(&mut st_unavail, AddOpenEvent::OpenFailed { attempt: 1 });
    let unavail_state = ao_state_tag(&st_unavail); let unavail_fx = ao_fx_tag(&fx_unavail); let no_open = !fx_unavail.iter().any(|e| matches!(e, AddOpenEffect::OpenRecent { .. } | AddOpenEffect::OpenDraft { .. }));
    detail.push(format!("awaiting + open.failed(unavailable): state={} fx={} no_open={}", unavail_state, unavail_fx.as_str(), no_open));
    let mut st_ready = AddOpenState::Idle; let _ = transition_add_open(&mut st_ready, ao_registered(2, 0.0));
    let fx_ready = transition_add_open(&mut st_ready, AddOpenEvent::SessionsReady { attempt: 2, recent_session_id: Some("ses_ao_ok".to_owned()) });
    let recent_once = fx_ready.iter().filter(|e| matches!(e, AddOpenEffect::OpenRecent { .. })).count() == 1;
    let mut st_draft = AddOpenState::Idle; let _ = transition_add_open(&mut st_draft, ao_registered(3, 0.0));
    let fx_ready_draft = transition_add_open(&mut st_draft, AddOpenEvent::SessionsReady { attempt: 3, recent_session_id: None });
    let draft_once = fx_ready_draft.iter().filter(|e| matches!(e, AddOpenEffect::OpenDraft { .. })).count() == 1;
    let fx_opened = transition_add_open(&mut st_ready, AddOpenEvent::Opened { attempt: 2 }); let opened_state = ao_state_tag(&st_ready); let opened_fx = ao_fx_tag(&fx_opened);
    detail.push(format!("opening + opened: state={} fx={}", opened_state, opened_fx.as_str()));
    let mut st_fail = AddOpenState::Idle; let _ = transition_add_open(&mut st_fail, ao_registered(4, 0.0)); let _ = transition_add_open(&mut st_fail, AddOpenEvent::SessionsReady { attempt: 4, recent_session_id: None }); let fx_open_failed = transition_add_open(&mut st_fail, AddOpenEvent::OpenFailed { attempt: 4 });
    let openfailed_state = ao_state_tag(&st_fail); let openfailed_fx = ao_fx_tag(&fx_open_failed);
    detail.push(format!("opening + open.failed: state={} fx={}", openfailed_state, openfailed_fx.as_str()));
    let summary = format!("openfailed_awaiting_state={} openfailed_awaiting_fx={} no_open_effect={} opened_state={} opened_fx={} openfailed_opening_state={} openfailed_opening_fx={} recent_once={} draft_once={}", unavail_state, unavail_fx.as_str(), no_open, opened_state, opened_fx.as_str(), openfailed_state, openfailed_fx.as_str(), recent_once, draft_once);
    (summary, detail) }
fn ao6() -> (String, Vec<String>) { let mut tags: Vec<String> = Vec::new(); let mut detail = Vec::new();
    let mut st_stop = AddOpenState::Idle; let fx_start = transition_add_open(&mut st_stop, ao_registered(1, 0.0)); tags.extend(fx_start.iter().map(|e| ao_effect_tag(e).to_owned()));
    let fx_stop = transition_add_open(&mut st_stop, AddOpenEvent::WatchTimedOut { attempt: 1, now: 10.0 }); tags.extend(fx_stop.iter().map(|e| ao_effect_tag(e).to_owned()));
    let mut st_recent = AddOpenState::Idle; let _ = transition_add_open(&mut st_recent, ao_registered(2, 0.0));
    let fx_recent = transition_add_open(&mut st_recent, AddOpenEvent::SessionsReady { attempt: 2, recent_session_id: Some("ses_ao_7".to_owned()) }); tags.extend(fx_recent.iter().map(|e| ao_effect_tag(e).to_owned()));
    let mut st_draft = AddOpenState::Idle; let _ = transition_add_open(&mut st_draft, ao_registered(3, 0.0));
    let fx_draft = transition_add_open(&mut st_draft, AddOpenEvent::SessionsReady { attempt: 3, recent_session_id: None }); tags.extend(fx_draft.iter().map(|e| ao_effect_tag(e).to_owned()));
    let mut sorted = tags.clone(); sorted.sort(); sorted.dedup();
    let expected = ["WatchStart", "WatchStop", "OpenRecent", "OpenDraft"];
    let expected_present = expected.iter().all(|t| sorted.iter().any(|x| x.as_str() == *t));
    let only_expected = sorted.iter().all(|t| expected.contains(&t.as_str()));
    let tags_text = sorted.join(",");
    detail.push(format!("observed effect tags: {tags_text}"));
    detail.push("AddOpenEffect variants: WatchStart, WatchStop, OpenRecent, OpenDraft; no Toast/Dialog/Persist/Scroll variant.".to_owned());
    let summary = format!("tags={} variant_count={} expected_present={} only_expected={}", tags_text, sorted.len(), expected_present, only_expected);
    (summary, detail) }
fn panel10(s: &App, p: &Pal) -> El { let b = [ao1(), ao2(), ao3(), ao4(), ao5(), ao6()];
    let mut trace = col().key("registry-add-open-trace").w_full().gap(8.0).role("group").label("Add auto-open trace, model/Story fixture, persists() == false").child(text("Add auto-open trace (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in AO_LABELS.iter().zip(b.iter()) { trace = trace.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted))); }
    let idx = ADD_OPEN_DEMO_STEP.get() % 6; let detail = b[idx].1.join("\n"); let trace = trace.child(text(format!("Add auto-open detail [{idx}]\n{detail}")).wrap().w_full().color(p.faint));
    let scope = s.active_server_scope(); let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope);
    let entries_count = doc.map_or(0, |d| d.entries().len());
    let expanded_text = doc.map(|d| d.to_json()).and_then(|v| v.get("expanded").cloned()).map_or_else(|| "{}".to_owned(), |v| serde_json::to_string(&v).unwrap_or_default());
    let step_note = ao_step_note(s.host_platform(), idx);
    let note = ADD_OPEN_LAST_NOTE.with(|n| { let b = n.borrow(); if b.is_empty() { "none (press i to step auto-open scenarios)".to_owned() } else { b.clone() } });
    let preview = col().key("registry-add-open-live-preview").w_full().gap(8.0).role("group").label("Add auto-open fixture summary, persists() == false").child(text("Add auto-open fixture summary (persists() == false)").wrap().w_full().color(p.text)).child(text(format!("doc entries={} expanded={} route=story-fixture (no official open in Story) {}", entries_count, expanded_text, step_note)).wrap().w_full().color(p.muted)).child(text(format!("Last i step: {note}")).wrap().w_full().color(p.muted)).child(col().key("registry-add-open-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))).child(text("Observation text only. In-memory fixture (persists() == false), route=story-fixture (no official open in Story); Story stage holds focus (StageHeld) so prompt focus is NOT proven here; not real-host persistence or human-attendance evidence. Story scripts use keys i, r, e only; never click quick-new or session rows (they open official drafts/routes).").wrap().w_full().color(p.faint));
    col().key("registry-add-open-v11").w_full().gap(8.0).child(trace).child(preview) }
fn reset11() { MAINT_DEMO_STEP.set(0); MAINT_LAST_NOTE.with(|n| n.borrow_mut().clear()); }
fn maint_alpha(platform: HostPlatform) -> String { match platform { HostPlatform::Win32 => "D:\\work\\alpha".to_owned(), HostPlatform::Darwin | HostPlatform::Linux => "/work/alpha".to_owned() } }
fn maint_beta(platform: HostPlatform) -> String { match platform { HostPlatform::Win32 => "D:\\work\\beta".to_owned(), HostPlatform::Darwin | HostPlatform::Linux => "/work/beta".to_owned() } }
fn maint_unav(platform: HostPlatform) -> String { match platform { HostPlatform::Win32 => "D:\\work\\unav".to_owned(), HostPlatform::Darwin | HostPlatform::Linux => "/work/unav".to_owned() } }
fn maint_gamma(platform: HostPlatform) -> String { match platform { HostPlatform::Win32 => "D:\\work\\gamma".to_owned(), HostPlatform::Darwin | HostPlatform::Linux => "/work/gamma".to_owned() } }
fn maint_cross_raw(platform: HostPlatform) -> String { match platform { HostPlatform::Win32 => "/work/posix-entry".to_owned(), HostPlatform::Darwin | HostPlatform::Linux => "D:\\work\\win-entry".to_owned() } }
fn maint_raw(platform: HostPlatform) -> serde_json::Value {
    let (alpha, beta, unav, cross, gamma) = (maint_alpha(platform), maint_beta(platform), maint_unav(platform), maint_cross_raw(platform), maint_gamma(platform));
    let (alpha_key, beta_key, unav_key, cross_key, gamma_key) = (directory_key(&alpha, platform), directory_key(&beta, platform), directory_key(&unav, platform), directory_key(&cross, platform), directory_key(&gamma, platform));
    let empty_key = directory_key("", platform); let relative_key = directory_key("relative/path", platform);
    json!({ "version": "workspace-registry.v1", "entries": [
        { "directory": alpha, "title": "Maint alpha", "order": 0, "createdAt": 10 },
        { "directory": beta, "title": "Maint beta", "order": 1, "createdAt": 20, "removedAt": 30 },
        { "directory": unav, "title": "Maint unav", "order": 2, "createdAt": 30 },
        { "directory": cross, "title": "Maint cross", "order": 3, "createdAt": 40 },
    ], "scrollTop": 12, "expanded": { (alpha_key): true, (beta_key): true, (unav_key): true, (cross_key): true, (gamma_key): true, (empty_key): true, (relative_key): true } }) }
fn fixture11_value(s: &App) -> serde_json::Value { maint_raw(s.host_platform()) }
pub(super) fn seed_fixture11(s: &mut App) { if *s.fixture_run.variant != 11 { return; }
    let scope = s.active_server_scope(); let platform = s.host_platform(); let unav_key = directory_key(&maint_unav(platform), platform);
    let _ = opencode_feature_workspace_registry::prepare(s, 0.0);
    let _ = seed_availability_for_fixture(s, &scope, vec![(unav_key, RowAvailability::Unavailable)]);
    reset11(); }
pub(super) fn advance_maintenance(s: &mut App) { if *s.fixture_run.variant != 11 { return; }
    let step = (MAINT_DEMO_STEP.get() + 1) % 5; MAINT_DEMO_STEP.set(step);
    let scope = s.active_server_scope(); let generation = maintenance_generation(s, &scope);
    let mut tx = rune::Tx::default();
    if step == 1 { open_maintenance_dialog(s, &scope, generation, Some("registry-maintain-expanded".to_owned()), &mut tx); }
    else if step == 2 { confirm_maintenance(s, &mut tx); }
    else if step == 3 { let _ = clean_orphan_expanded(s, &scope, generation); }
    let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope);
    let orphans = orphan_expanded_count(s, &scope); let ready = maintenance_ready(s, &scope); let open = reg.maintenance_dialog_open();
    let expanded_keys = doc.map_or(0, |d| d.to_json().get("expanded").and_then(|v| v.as_object()).map_or(0, |m| m.len()));
    let scroll_top = doc.map_or(0.0, WorkspaceRegistry::scroll_top);
    MAINT_LAST_NOTE.with(|n| *n.borrow_mut() = format!("step={} orphans={} ready={} dialog_open={} expanded_keys={} scroll_top={:?}", step, orphans, ready, open, expanded_keys, scroll_top)); }
fn m1(platform: HostPlatform) -> (String, Vec<String>) {
    let raw = maint_raw(platform); let doc = WorkspaceRegistry::from_json_for(&raw, platform);
    let mut protected = raw_protected_keys(&raw, platform);
    protected.extend(doc.entries().iter().map(|e| directory_key(&e.directory, platform)).filter(|k| !k.is_empty()));
    let count = doc.orphan_expanded_count(&protected); let expanded = doc.to_json()["expanded"].clone();
    let mut orphan_keys = expanded.as_object().map(|m| m.keys().filter(|k| k.is_empty() || !protected.contains(k.as_str())).cloned().collect::<Vec<String>>()).unwrap_or_default();
    let mut retained_keys = expanded.as_object().map(|m| m.keys().filter(|k| !k.is_empty() && protected.contains(k.as_str())).cloned().collect::<Vec<String>>()).unwrap_or_default();
    orphan_keys.sort(); retained_keys.sort();
    let summary = format!("retained=[{}] orphan=[{}] count={}", retained_keys.join(","), orphan_keys.join(","), count);
    let detail = vec![format!("protected_keys={} raw_protected={} live_entries={}", protected.len(), raw_protected_keys(&raw, platform).len(), doc.entries().len()), format!("retained=[{}] orphan=[{}] count={}", retained_keys.join(","), orphan_keys.join(","), count)];
    (summary, detail) }
fn m2(platform: HostPlatform) -> (String, Vec<String>) {
    let raw = maint_raw(platform); let doc = WorkspaceRegistry::from_json_for(&raw, platform);
    let cross_raw = maint_cross_raw(platform); let cross_key = directory_key(&cross_raw, platform);
    let raw_protected_contains = raw_protected_keys(&raw, platform).contains(&cross_key);
    let doc_entries_contains = doc.entries().iter().any(|e| directory_key(&e.directory, platform) == cross_key);
    let expanded_kept = doc.expanded(&cross_key);
    let summary = format!("raw_protected_contains_cross={} doc_entries_contains_cross={} expanded_kept={}", raw_protected_contains, doc_entries_contains, expanded_kept);
    let detail = vec![format!("cross_raw={} cross_key={} raw_protected_contains={} doc_entries_contains={} expanded={}", cross_raw, cross_key, raw_protected_contains, doc_entries_contains, expanded_kept)];
    (summary, detail) }
fn m3(platform: HostPlatform) -> (String, Vec<String>) {
    let raw = maint_raw(platform); let mut doc = WorkspaceRegistry::from_json_for(&raw, platform);
    let mut protected = raw_protected_keys(&raw, platform);
    protected.extend(doc.entries().iter().map(|e| directory_key(&e.directory, platform)).filter(|k| !k.is_empty()));
    let before = doc.to_json(); let removed = doc.remove_orphan_expanded_keys(&protected); let after = doc.to_json();
    let entries_byte_identical = before["entries"].to_string() == after["entries"].to_string();
    let scroll_byte_identical = before["scrollTop"].to_string() == after["scrollTop"].to_string();
    let version_preserved = before["version"].to_string() == after["version"].to_string();
    let summary = format!("removed={} entries_byte_identical={} scrollTop_byte_identical={} version_preserved={}", removed, entries_byte_identical, scroll_byte_identical, version_preserved);
    let detail = vec![format!("removed={} entries_len={} expanded_left={}", removed, before["entries"].as_array().map_or(0, |a| a.len()), after["expanded"].as_object().map_or(0, |m| m.len()))];
    (summary, detail) }
fn m4(platform: HostPlatform) -> (String, Vec<String>) {
    let raw = maint_raw(platform); let mut doc = WorkspaceRegistry::from_json_for(&raw, platform);
    let mut protected = raw_protected_keys(&raw, platform);
    protected.extend(doc.entries().iter().map(|e| directory_key(&e.directory, platform)).filter(|k| !k.is_empty()));
    let _ = doc.remove_orphan_expanded_keys(&protected); let count = doc.orphan_expanded_count(&protected);
    let before = doc.to_json(); let removed = doc.remove_orphan_expanded_keys(&protected); let after = doc.to_json();
    let byte_identical = before.to_string() == after.to_string();
    let summary = format!("count={} removed={} byte_identical={}", count, removed, byte_identical);
    let detail = vec![format!("second_run_count={} second_run_removed={} doc_byte_identical={}", count, removed, byte_identical)];
    (summary, detail) }
fn m5(platform: HostPlatform) -> (String, Vec<String>) {
    let raw = maint_raw(platform); let mut doc = WorkspaceRegistry::from_json_for(&raw, platform);
    let beta_dir = maint_beta(platform); let alpha_dir = maint_alpha(platform); let gamma_dir = maint_gamma(platform);
    let t = doc.remove(&beta_dir, platform, 0);
    let b_empty = doc.remove("", platform, 0); let b_blank = doc.remove("   ", platform, 0); let b_relative = doc.remove("relative/path", platform, 0);
    let b = b_empty || b_blank || b_relative; let g = doc.remove(&gamma_dir, platform, 0);
    let gamma_key = directory_key(&gamma_dir, platform); let alpha_key = directory_key(&alpha_dir, platform); let beta_key = directory_key(&beta_dir, platform);
    let orphans_after_gamma = doc.expanded(&gamma_key) && doc.expanded("") && doc.expanded("relative/path");
    let x1 = doc.remove(&alpha_dir, platform, 90);
    let alpha_removed = doc.entry_for_key(&alpha_key, platform).and_then(|e| e.removed_at) == Some(90.0);
    let alpha_key_deleted = !doc.expanded(&alpha_key);
    let beta_kept = doc.entry_for_key(&beta_key, platform).and_then(|e| e.removed_at) == Some(30.0);
    let orphan_keys_intact = orphans_after_gamma && doc.expanded(&gamma_key) && doc.expanded("") && doc.expanded("relative/path") && beta_kept && alpha_removed && alpha_key_deleted;
    let after_x1 = doc.to_json(); let x2 = doc.remove(&alpha_dir, platform, 91); let after_x2 = doc.to_json();
    let entries_unchanged_on_repeat = after_x1.to_string() == after_x2.to_string();
    let summary = format!("t={} b={} g={} x1={} x2={} orphan_keys_intact={} entries_unchanged_on_repeat={}", t, b, g, x1, x2, orphan_keys_intact, entries_unchanged_on_repeat);
    let detail = vec![format!("t(beta removed)={} b(empty/blank/relative)={}/{}/{} g(no record)={} gamma_orphan_kept={}", t, b_empty, b_blank, b_relative, g, orphans_after_gamma), format!("x1(alpha)={} alpha_removed_at_90={} alpha_key_deleted={} beta_removed_at_30_kept={} x2(repeat)={} repeat_byte_identical={}", x1, alpha_removed, alpha_key_deleted, beta_kept, x2, entries_unchanged_on_repeat)];
    (summary, detail) }
fn panel11(s: &App, p: &Pal) -> El {
    let platform = s.host_platform(); let b = [m1(platform), m2(platform), m3(platform), m4(platform), m5(platform)];
    let labels = ["retained vs orphan keys", "pre-registrable protection", "entries/scrollTop byte-identical", "second run changed=false", "remove no-op matrix"];
    let mut trace = col().key("registry-maintenance-trace").w_full().gap(8.0).role("group").label("Orphan maintenance trace, model/Story fixture, persists() == false").child(text("Orphan maintenance trace (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in labels.iter().zip(b.iter()) { trace = trace.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted))); }
    let idx = MAINT_DEMO_STEP.get() % 5; let details = b[idx].1.clone();
    let trace = trace.child(text(format!("Orphan maintenance detail [{idx}]\n{}", details.join("\n"))).wrap().w_full().color(p.faint));
    let scope = s.active_server_scope(); let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope);
    let orphans = orphan_expanded_count(s, &scope); let ready = maintenance_ready(s, &scope); let open = reg.maintenance_dialog_open();
    let expanded_keys = doc.map_or(0, |d| d.to_json().get("expanded").and_then(|v| v.as_object()).map_or(0, |m| m.len()));
    let visible_rows = doc.map_or(0, |d| d.visible().len()); let scroll_top = doc.map_or(0.0, WorkspaceRegistry::scroll_top);
    let last_note = MAINT_LAST_NOTE.with(|n| { let note = n.borrow(); if note.is_empty() { "none (press z to step maintenance scenarios)".to_owned() } else { note.clone() } });
    let mut preview = col().key("registry-maintenance-live-preview").w_full().gap(8.0).role("group").label("Live in-memory maintenance fixture preview, persists() == false").child(text("Live in-memory maintenance fixture preview (persists() == false)").wrap().w_full().color(p.text)).child(text(format!("maint: orphans={} ready={} dialog_open={} expanded_keys={} visible_rows={} scroll_top={:?} last_note={}", orphans, ready, open, expanded_keys, visible_rows, scroll_top, last_note)).wrap().w_full().color(p.muted)).child(col().key("registry-maintenance-preview-box").w_full().h(240.0).child(crate::registry::view(s, p)));
    let mut dialog_preview = col().key("registry-maintenance-dialog-preview").w_full().gap(8.0);
    if open { dialog_preview = dialog_preview.child(opencode_feature_workspace_registry::dialog::maintenance_card(s, p)); }
    preview = preview.child(dialog_preview).child(text("Observation text only. In-memory fixture (persists() == false), model-only; not real-host SQLite/localStorage persistence evidence and not human-attended UI evidence. Story scripts drive keys z, r, t, b, g, x, e only; never click quick-new on available rows or session rows.").wrap().w_full().color(p.faint));
    col().key("registry-maintenance-v11").w_full().gap(8.0).child(trace).child(preview) }
