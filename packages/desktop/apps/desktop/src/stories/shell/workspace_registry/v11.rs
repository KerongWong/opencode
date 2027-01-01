//! Story variant 7 (`Scroll restore & retry`): model/Story observation text only on a
//! `persists() == false` in-memory fixture. Pure `scroll_step` traces and live in-memory
//! preview readouts are not real-host SQLite persistence or human-attended evidence.

use std::cell::{Cell, RefCell};

use opencode_feature_workspace_registry::{
    AvailabilityEffect, AvailabilityEvent, AvailabilityState, HostPlatform, KnownAvailability, ProbeAnswer,
    ProbeFailKind, ProbeTag, RegistrySession, RegistryStatus, RegistryStatusCandidates, RowAvailability, ScrollEffect, ScrollEvent, ScrollPhase, ScrollState, WaterlineState, WorkspaceRegistry,
    apply_lift, availability_step, directory_key, effective, fold_reset, needs_lift, next_waterline, remaining_hidden, required_row, required_waterline, scroll_step, seed_availability_for_fixture, seed_sessions_for_fixture, show_more,
};
use opencode_kit::servers::ServerScope;
use rune::{El, ScrollSource, col, row, text};
use serde_json::json;

use crate::App;
use crate::palette::Pal;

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
}

const PREVIEW_OFFSETS: [f64; 6] = [40.0, 120.0, 40.0, 0.0, 40.0, 0.0];

pub(super) fn fixture_value(s: &App) -> serde_json::Value {
    if *s.fixture_run.variant == 9 { return fixture9_value(s); }
    if *s.fixture_run.variant == 8 { return fixture8_value(s); }
    let entries = (0..30)
        .map(|i| {
            let directory = match s.host_platform() {
                HostPlatform::Win32 => format!("D:\\work\\scroll-{i:02}"),
                HostPlatform::Darwin | HostPlatform::Linux => format!("/work/scroll-{i:02}"),
            };
            json!({ "directory": directory, "title": format!("Scroll {i:02}"), "order": i, "createdAt": 10 + i * 10 })
        })
        .collect::<Vec<_>>();
    json!({ "version": "workspace-registry.v1", "entries": entries, "scrollTop": 420, "expanded": {} })
}

pub(super) fn reset(_s: &App) {
    PREVIEW_STAGE.set(0);
    LAST_PREVIEW_CHANGED.set(None);
    reset8();
    reset9();
}

pub(super) fn advance(s: &mut App) {
    if *s.fixture_run.variant != 7 { return; }
    PREVIEW_STAGE.set((PREVIEW_STAGE.get() + 1) % 6);
    let target = PREVIEW_OFFSETS[PREVIEW_STAGE.get()];
    let changed = opencode_feature_workspace_registry::set_scroll_top(s, target);
    LAST_PREVIEW_CHANGED.set(Some(changed));
}

pub(super) fn panel(s: &App, p: &Pal) -> El {
    if *s.fixture_run.variant == 9 { return panel9(s, p); }
    if *s.fixture_run.variant == 8 { return panel8(s, p); }
    let b = [b1(), b2(), b3(), b4(), b5(), b6()];
    let labels = ["restore 420 on late growth", "99999 cap byte-identical", "Direct user scroll cancel + persist once", "unchanged offset zero persist", "input cancel", "mode-off/scope-switch wake cancel"];
    let mut trace_section = col().key("registry-scroll-trace").w_full().gap(8.0).role("group").label("Scroll restore and retry trace, model/Story fixture, persists() == false").child(text("Scroll restore & retry (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in labels.iter().zip(b.iter()) {
        trace_section = trace_section.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted)));
    }
    let stage = PREVIEW_STAGE.get() % 6;
    let detail = b[stage].1.join("\n");
    let trace_section = trace_section.child(text(format!("Selected scenario detail\n{detail}")).wrap().w_full().color(p.faint));

    let scope = s.active_server_scope();
    let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY);
    let doc = reg.get(&scope);
    let doc_top = doc.map_or(0.0, WorkspaceRegistry::scroll_top);
    let visible_count = doc.map_or(0, |d| d.visible().len());
    let changed_text = match LAST_PREVIEW_CHANGED.get() {
        Some(true) => "true",
        Some(false) => "false",
        None => "none",
    };
    let preview_section = col().key("registry-scroll-live-preview").w_full().gap(8.0).role("group").label("Live in-memory fixture preview, persists() == false").child(text("Live in-memory fixture preview (persists() == false)").wrap().w_full().color(p.text)).child(text(format!("doc_scrollTop={:?} visible_rows={} last_set_changed={} preview_stage={}", doc_top, visible_count, changed_text, PREVIEW_STAGE.get())).wrap().w_full().color(p.muted)).child(col().key("registry-scroll-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))).child(text("Observation text only. In-memory fixture (persists() == false), not real-host persistence or human-attendance evidence. Story scripts drive keys v, s, r, e only; never click quick-new buttons (they open official drafts/routes).").wrap().w_full().color(p.faint));

    col().key("registry-scroll-v11").w_full().gap(8.0).child(trace_section).child(preview_section)
}

fn phase_tag(p: &ScrollPhase) -> &'static str {
    match p {
        ScrollPhase::WaitingRender { .. } => "waiting_render",
        ScrollPhase::Restoring { .. } => "restoring",
        ScrollPhase::Landed { .. } => "landed",
        ScrollPhase::Idle => "idle",
    }
}

fn count_scroll_to(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::ScrollTo(_))).count() }
fn count_wake_at(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::WakeAt(_))).count() }
fn count_cancel_wake(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::CancelWake)).count() }
fn count_persist(e: &[ScrollEffect]) -> usize { e.iter().filter(|x| matches!(x, ScrollEffect::Persist(_))).count() }
fn last_persist(e: &[ScrollEffect]) -> Option<f64> {
    e.iter().filter_map(|x| match x { ScrollEffect::Persist(v) => Some(*v), _ => None }).next_back()
}

fn fx_tag(e: &[ScrollEffect]) -> String {
    if e.is_empty() { return "-".to_owned(); }
    e.iter().map(|x| match x { ScrollEffect::ScrollTo(_) => "st", ScrollEffect::WakeAt(_) => "w", ScrollEffect::CancelWake => "cw", ScrollEffect::Persist(_) => "p" }).collect::<Vec<_>>().join(",")
}

struct TraceRun {
    st: ScrollState,
    all: Vec<ScrollEffect>,
    detail: Vec<String>,
    sim_stored: f64,
    wake_armed: bool,
}

impl TraceRun {
    fn new(initial_saved: f64) -> Self {
        Self { st: ScrollState::new(initial_saved), all: Vec::new(), detail: Vec::new(), sim_stored: initial_saved, wake_armed: false }
    }

    fn push(&mut self, ev_tag: &str, ev: ScrollEvent) {
        let fx = scroll_step(&mut self.st, ev);
        for e in &fx {
            match e {
                ScrollEffect::Persist(v) => self.sim_stored = *v,
                ScrollEffect::WakeAt(_) => self.wake_armed = true,
                ScrollEffect::CancelWake => self.wake_armed = false,
                ScrollEffect::ScrollTo(_) => {}
            }
        }
        self.detail.push(format!("ev={} phase={} saved={:?} fx={}", ev_tag, phase_tag(&self.st.phase), self.st.saved, fx_tag(&fx)));
        self.all.extend(fx);
    }
}

fn b1() -> (String, Vec<String>) {
    let mut r = TraceRun::new(420.0);
    r.push("init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None });
    r.push("rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    r.push("obs P max=120@0.05", ScrollEvent::Observed { now: 0.05, offset: 0.0, max: 120.0, source: ScrollSource::Programmatic });
    r.push("obs P max=680@0.23", ScrollEvent::Observed { now: 0.23, offset: 0.0, max: 680.0, source: ScrollSource::Programmatic });
    r.push("obs P landed@0.25", ScrollEvent::Observed { now: 0.25, offset: 420.0, max: 680.0, source: ScrollSource::Programmatic });
    r.push("tick@0.30", ScrollEvent::Tick { now: 0.30 });
    let summary = format!("phase={} saved={:?} stored={:?} persist={} scroll_to={} wake_armed={}", phase_tag(&r.st.phase), r.st.saved, r.sim_stored, count_persist(&r.all), count_scroll_to(&r.all), r.wake_armed);
    (summary, r.detail)
}

fn b2() -> (String, Vec<String>) {
    let mut r = TraceRun::new(99999.0);
    r.push("init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 519.83, source: ScrollSource::None });
    r.push("rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    r.push("obs P clamp@0.05", ScrollEvent::Observed { now: 0.05, offset: 519.83, max: 519.83, source: ScrollSource::Programmatic });
    for t in [0.11_f64, 0.31, 0.51, 0.71, 0.91, 1.11, 1.31, 1.51, 1.71, 1.91] {
        r.push(&format!("tick@{t}"), ScrollEvent::Tick { now: t });
    }
    r.push("tick@2.05", ScrollEvent::Tick { now: 2.05 });
    r.push("obs N post-expiry@2.20", ScrollEvent::Observed { now: 2.20, offset: 519.83, max: 519.83, source: ScrollSource::None });
    let summary = format!("phase={} saved={:?} stored={:?} stored_eq={} persist={} scroll_to={} wake_armed={}", phase_tag(&r.st.phase), r.st.saved, r.sim_stored, r.sim_stored == 99999.0, count_persist(&r.all), count_scroll_to(&r.all), r.wake_armed);
    (summary, r.detail)
}

fn b3() -> (String, Vec<String>) {
    let mut ra = TraceRun::new(420.0);
    ra.push("A:init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None });
    ra.push("A:rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    let m_a = ra.all.len();
    ra.push("A:cancel@0.15", ScrollEvent::Observed { now: 0.15, offset: 168.0, max: 680.0, source: ScrollSource::Direct });
    let m_b = ra.all.len();
    ra.push("A:tail P@0.20", ScrollEvent::Observed { now: 0.20, offset: 168.0, max: 680.0, source: ScrollSource::Programmatic });
    ra.push("A:tail D@0.22", ScrollEvent::Observed { now: 0.22, offset: 168.0, max: 680.0, source: ScrollSource::Direct });
    ra.push("A:tick@0.30", ScrollEvent::Tick { now: 0.30 });
    let cancel_p_a = count_persist(&ra.all[m_a..m_b]);
    let tail_st_a = count_scroll_to(&ra.all[m_b..]);
    let tail_p_a = count_persist(&ra.all[m_b..]);

    let mut rb = TraceRun::new(420.0);
    rb.push("B:init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None });
    rb.push("B:rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    let m_a = rb.all.len();
    rb.push("B:cancel@0.12", ScrollEvent::Observed { now: 0.12, offset: 96.0, max: 680.0, source: ScrollSource::Momentum });
    let m_b = rb.all.len();
    rb.push("B:tail M@0.16", ScrollEvent::Observed { now: 0.16, offset: 96.0, max: 680.0, source: ScrollSource::Momentum });
    rb.push("B:tick@0.20", ScrollEvent::Tick { now: 0.20 });
    let cancel_p_b = count_persist(&rb.all[m_a..m_b]);
    let tail_p_b = count_persist(&rb.all[m_b..]);

    let summary = format!("direct: phase={} saved={:?} cancel_p={} tail_st={} tail_p={}; mom: cancel_p={} tail_p={}", phase_tag(&ra.st.phase), ra.st.saved, cancel_p_a, tail_st_a, tail_p_a, cancel_p_b, tail_p_b);
    let mut detail = ra.detail;
    detail.extend(rb.detail);
    (summary, detail)
}

fn b4() -> (String, Vec<String>) {
    let mut st = ScrollState { phase: ScrollPhase::Idle, saved: 168.0, observed: 168.0, max: 680.0 };
    let mut all: Vec<ScrollEffect> = Vec::new();
    let mut detail: Vec<String> = Vec::new();
    let events = [
        ("user D@1.0", ScrollEvent::Observed { now: 1.0, offset: 168.0, max: 680.0, source: ScrollSource::Direct }),
        ("obs P@1.01", ScrollEvent::Observed { now: 1.01, offset: 168.0, max: 680.0, source: ScrollSource::Programmatic }),
        ("obs N@1.02", ScrollEvent::Observed { now: 1.02, offset: 168.0, max: 680.0, source: ScrollSource::None }),
        ("obs E@1.03", ScrollEvent::Observed { now: 1.03, offset: 168.0, max: 680.0, source: ScrollSource::EdgeReturn }),
        ("tick@1.1", ScrollEvent::Tick { now: 1.1 }),
    ];
    for (tag, ev) in events {
        let fx = scroll_step(&mut st, ev);
        detail.push(format!("ev={} phase={} saved={:?} fx={}", tag, phase_tag(&st.phase), st.saved, fx_tag(&fx)));
        all.extend(fx);
    }
    let summary = format!("phase={} saved={:?} persist={} effects={} scroll_to={} wake_at={}", phase_tag(&st.phase), st.saved, count_persist(&all), all.len(), count_scroll_to(&all), count_wake_at(&all));
    (summary, detail)
}

fn b5() -> (String, Vec<String>) {
    let mut r = TraceRun::new(420.0);
    r.push("init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None });
    r.push("rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    r.push("obs P clamp@0.04", ScrollEvent::Observed { now: 0.04, offset: 120.0, max: 120.0, source: ScrollSource::Programmatic });
    let m0 = r.all.len();
    r.push("input@0.08", ScrollEvent::UserInput { now: 0.08 });
    let phase_after_input = r.st.phase.clone();
    let m1 = r.all.len();
    r.push("input:tick@0.20", ScrollEvent::Tick { now: 0.20 });
    r.push("input:obs P@0.25", ScrollEvent::Observed { now: 0.25, offset: 120.0, max: 120.0, source: ScrollSource::Programmatic });
    r.push("input:tick@0.50", ScrollEvent::Tick { now: 0.50 });
    r.push("input:tick@2.10", ScrollEvent::Tick { now: 2.10 });
    let m2 = r.all.len();
    r.push("user:D@2.20", ScrollEvent::Observed { now: 2.20, offset: 136.0, max: 680.0, source: ScrollSource::Direct });

    let in_p = count_persist(&r.all[m0..m1]);
    let in_cw = count_cancel_wake(&r.all[m0..m1]);
    let later_st = count_scroll_to(&r.all[m1..m2]);
    let later_p = count_persist(&r.all[m1..m2]);
    let later_w = count_wake_at(&r.all[m1..m2]);
    let user_p = count_persist(&r.all[m2..]);
    let last_p = last_persist(&r.all[m2..]);
    let summary = format!("in_phase={} in_p={} in_cw={} later_st={} later_p={} later_w={} user_p={} last_p={:?}", phase_tag(&phase_after_input), in_p, in_cw, later_st, later_p, later_w, user_p, last_p);
    (summary, r.detail)
}

fn b6() -> (String, Vec<String>) {
    let mut m1 = TraceRun::new(420.0);
    m1.push("A:init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None });
    m1.push("A:rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    let ma = m1.all.len();
    m1.push("A:disabled", ScrollEvent::Disabled);
    let mb = m1.all.len();
    let phase_after_dis = m1.st.phase.clone();
    m1.push("A:tick@0.50", ScrollEvent::Tick { now: 0.50 });
    let off_cw = count_cancel_wake(&m1.all[ma..mb]);
    let off_p = count_persist(&m1.all[ma..mb]);
    let off_late_st = count_scroll_to(&m1.all[mb..]);

    let mut m2 = TraceRun::new(420.0);
    m2.push("B:init@0.0", ScrollEvent::Observed { now: 0.0, offset: 0.0, max: 120.0, source: ScrollSource::None });
    m2.push("B:rendered@0.01", ScrollEvent::Rendered { now: 0.01 });
    let mc = m2.all.len();
    m2.push("B:reset", ScrollEvent::Reset { target: 88.0, observed: 0.0 });
    let sw_cw = count_cancel_wake(&m2.all[mc..]);
    let sw_st = count_scroll_to(&m2.all[mc..]);

    let q: [(u8, u64, &str); 3] = [(1, 1, "old_scope"), (2, 1, "active"), (2, 9, "stale_gen")];
    let active_scope = 2_u8;
    let active_gen = 1_u64;
    let kept = q.iter().filter(|(s, g, _)| *s == active_scope && *g == active_gen).count();
    let dropped = q.len() - kept;

    let summary = format!("off: phase={} cw={} p={} late_st={}; sw: phase={} saved={:?} cw={} st={}; inbox: dropped={} kept={}", phase_tag(&phase_after_dis), off_cw, off_p, off_late_st, phase_tag(&m2.st.phase), m2.st.saved, sw_cw, sw_st, dropped, kept);
    let mut detail = m1.detail;
    detail.extend(m2.detail);
    (summary, detail)
}
fn reset8() { AVL_DEMO_STEP.set(0); AVL_LAST_NOTE.with(|n| n.borrow_mut().clear()); }
fn avl_dirs(platform: HostPlatform) -> [String; 4] { ["avl-missing", "avl-open", "avl-closed", "avl-missing-collapsed"].map(|leaf| match platform { HostPlatform::Win32 => format!("D:\\work\\{leaf}"), HostPlatform::Darwin | HostPlatform::Linux => format!("/work/{leaf}") }) }
fn avl_keys(s: &App) -> [String; 4] { let platform = s.host_platform(); avl_dirs(platform).map(|d| directory_key(&d, platform)) }
fn fixture8_value(s: &App) -> serde_json::Value {
    let platform = s.host_platform(); let [d0, d1, d2, d3] = avl_dirs(platform); let (k0, k1) = (directory_key(&d0, platform), directory_key(&d1, platform));
    json!({ "version": "workspace-registry.v1", "entries": [
        { "directory": d0, "title": "avl-missing", "order": 0, "createdAt": 10 }, { "directory": d1, "title": "avl-open", "order": 1, "createdAt": 20 },
        { "directory": d2, "title": "avl-closed", "order": 2, "createdAt": 30 }, { "directory": d3, "title": "avl-closed-unavail", "order": 3, "createdAt": 40 },
    ], "scrollTop": 0, "expanded": { (k0): true, (k1): true } })
}
pub(super) fn seed_fixture(s: &mut App) {
    if *s.fixture_run.variant != 8 { return; }
    let scope = s.active_server_scope(); let k = avl_keys(s);
    let rows_vec = vec![(k[0].clone(), RowAvailability::Unavailable), (k[1].clone(), RowAvailability::Available), (k[2].clone(), RowAvailability::Available), (k[3].clone(), RowAvailability::Unavailable)];
    let _ = opencode_feature_workspace_registry::prepare(s, 0.0);
    let _ = seed_availability_for_fixture(s, &scope, rows_vec); AVL_DEMO_STEP.set(0); AVL_LAST_NOTE.with(|n| n.borrow_mut().clear());
}
pub(super) fn advance_availability(s: &mut App) {
    if *s.fixture_run.variant != 8 { return; }
    let next = (AVL_DEMO_STEP.get() + 1) % 5; AVL_DEMO_STEP.set(next); apply_avl_stage(s, next);
}
fn apply_avl_stage(s: &mut App, stage: usize) {
    let scope = s.active_server_scope(); let k0 = avl_keys(s)[0].clone(); let mut last_change = "none".to_owned();
    if stage == 1 {
        let _ = seed_availability_for_fixture(s, &scope, vec![(k0.clone(), RowAvailability::Unavailable)]);
        let stored = { let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); reg.get(&scope).is_some_and(|d| d.expanded(&k0)) };
        last_change = opencode_feature_workspace_registry::set_expanded(s, &k0, !stored).to_string();
    } else {
        let row = match stage { 2 => RowAvailability::Available, 3 => RowAvailability::Probing { attempt: 2, last: KnownAvailability::Available, deadline: 12.0 }, _ => RowAvailability::Unavailable };
        let _ = seed_availability_for_fixture(s, &scope, vec![(k0.clone(), row)]);
    }
    let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope);
    let expanded0 = doc.is_some_and(|d| d.expanded(&k0)); let open0 = reg.row_open(&scope, &k0); let unavail0 = reg.is_unavailable(&scope, &k0);
    let json_value = doc.map(|d| d.to_json()); let json_expanded0 = json_value.as_ref().and_then(|v| v.get("expanded")).and_then(|m| m.get(&k0)).and_then(|v| v.as_bool()) == Some(true);
    AVL_LAST_NOTE.with(|n| *n.borrow_mut() = format!("stage={} expanded={} open={} unavail={} json_expanded={} last_change={}", stage, expanded0, open0, unavail0, json_expanded0, last_change));
}
fn avl_fx_tag(e: &[AvailabilityEffect]) -> String { if e.is_empty() { return "-".to_owned(); } e.iter().map(|x| match x { AvailabilityEffect::StartProbe { .. } => "sp", AvailabilityEffect::WakeAt(_) => "w", AvailabilityEffect::CancelWake => "cw" }).collect::<Vec<_>>().join(",") }
fn avl_ev(detail: &mut Vec<String>, tag: &str, fx: &[AvailabilityEffect], st: &AvailabilityState) { detail.push(format!("ev={} fx={} in_flight={} queued={}", tag, avl_fx_tag(fx), st.in_flight_count(), st.queued_count())); }
fn avl_first_probe(fx: &[AvailabilityEffect], key: &str) -> Option<ProbeTag> { fx.iter().find_map(|e| match e { AvailabilityEffect::StartProbe { key: k, tag, .. } if k == key => Some(tag.clone()), _ => None }) }
fn a1() -> (String, Vec<String>) {
    let mut st = AvailabilityState::default(); let mut detail = Vec::new(); let rows = ["k0", "k1", "k2", "k3", "k4", "k5"].map(|k| (k.to_owned(), format!("/work/t-{k}"))).to_vec();
    let fx1 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: ServerScope::local(), generation: 1, batch_epoch: 1, rows, now: 0.0 });
    avl_ev(&mut detail, "cap:begin", &fx1, &st);
    let sp1 = fx1.iter().filter(|x| matches!(x, AvailabilityEffect::StartProbe { .. })).count(); let in_flight_1 = st.in_flight_count();
    let first = fx1.iter().find_map(|e| match e { AvailabilityEffect::StartProbe { key, tag, .. } => Some((key.clone(), tag.clone())), _ => None });
    let fx2 = if let Some((key0, tag0)) = first { availability_step(&mut st, AvailabilityEvent::Complete { tag: tag0, key: key0, answer: ProbeAnswer::Available, now: 0.1 }) } else { Vec::new() };
    avl_ev(&mut detail, "cap:complete0", &fx2, &st);
    let sp2 = fx2.iter().filter(|x| matches!(x, AvailabilityEffect::StartProbe { .. })).count();
    let summary = format!("start_first={} start_next={} max_in_flight={} queued_after={}", sp1, sp2, in_flight_1.max(st.in_flight_count()), st.queued_count());
    (summary, detail)
}
fn a2() -> (String, Vec<String>) {
    let mut st = AvailabilityState::default(); let mut detail = Vec::new(); let scope = ServerScope::local();
    let rows = || vec![("u1".to_owned(), "dir-u1".to_owned()), ("a1".to_owned(), "dir-a1".to_owned())];
    let fx1 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: scope.clone(), generation: 1, batch_epoch: 1, rows: rows(), now: 1.0 });
    avl_ev(&mut detail, "prior:begin1", &fx1, &st);
    let (tu, ta) = (avl_first_probe(&fx1, "u1"), avl_first_probe(&fx1, "a1"));
    let fx_u1 = match tu { Some(tag) => availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "u1".to_owned(), answer: ProbeAnswer::Missing, now: 1.1 }), None => Vec::new() };
    avl_ev(&mut detail, "prior:missing-u1", &fx_u1, &st);
    let fx_a1 = match ta { Some(tag) => availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "a1".to_owned(), answer: ProbeAnswer::Available, now: 1.2 }), None => Vec::new() };
    avl_ev(&mut detail, "prior:available-a1", &fx_a1, &st);
    let fx2 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: scope.clone(), generation: 1, batch_epoch: 2, rows: rows(), now: 2.0 });
    avl_ev(&mut detail, "prior:begin2", &fx2, &st);
    let probing_u_closed = st.row_forces_closed("u1"); let probing_a_closed = st.row_forces_closed("a1");
    let (tu2, ta2) = (avl_first_probe(&fx2, "u1"), avl_first_probe(&fx2, "a1"));
    let fx_iu = match tu2 { Some(tag) => availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "u1".to_owned(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::ServerError), now: 2.1 }), None => Vec::new() };
    avl_ev(&mut detail, "prior:inconcl-u1", &fx_iu, &st);
    let fx_ia = match ta2 { Some(tag) => availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "a1".to_owned(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::Timeout), now: 2.2 }), None => Vec::new() };
    avl_ev(&mut detail, "prior:inconcl-a1", &fx_ia, &st);
    let inconcl_u_closed = st.row_forces_closed("u1"); let inconcl_a_closed = st.row_forces_closed("a1");
    let mut st_first = AvailabilityState::default();
    let fx_f = availability_step(&mut st_first, AvailabilityEvent::BeginRound { scope: scope.clone(), generation: 1, batch_epoch: 1, rows: vec![("first".to_owned(), "dir-first".to_owned())], now: 3.0 });
    let fx_fi = match avl_first_probe(&fx_f, "first") { Some(tag) => availability_step(&mut st_first, AvailabilityEvent::Complete { tag, key: "first".to_owned(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::Transport), now: 3.1 }), None => Vec::new() };
    avl_ev(&mut detail, "prior:first-inconcl", &fx_fi, &st_first);
    let summary = format!("probing_unavail_closed={} inconcl_unavail_kept={} probing_avail_open={} inconcl_avail_open={} first_inconcl_not_unavail={}", probing_u_closed, inconcl_u_closed, !probing_a_closed, !inconcl_a_closed, !st_first.row_forces_closed("first"));
    (summary, detail)
}
fn a3() -> (String, Vec<String>) {
    let mut st = AvailabilityState::default(); let mut detail = Vec::new(); let mut ignored = 0; let mut unchanged_all = true;
    let fx0 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: ServerScope::local(), generation: 7, batch_epoch: 3, rows: vec![("r0".to_owned(), "dir-r0".to_owned())], now: 3.0 });
    avl_ev(&mut detail, "stale:begin", &fx0, &st);
    if let Some(base_tag) = avl_first_probe(&fx0, "r0") {
        let bads = [ProbeTag { row_attempt: base_tag.row_attempt.wrapping_add(1), ..base_tag.clone() }, ProbeTag { batch_epoch: base_tag.batch_epoch.wrapping_add(1), ..base_tag.clone() }, ProbeTag { generation: base_tag.generation.wrapping_add(1), ..base_tag.clone() }];
        for (i, bad) in bads.into_iter().enumerate() {
            let before = st.clone();
            let fx = availability_step(&mut st, AvailabilityEvent::Complete { tag: bad, key: "r0".to_owned(), answer: ProbeAnswer::Missing, now: 3.1 + i as f64 * 0.1 });
            let ok = st == before && fx.is_empty(); unchanged_all &= ok; if ok { ignored += 1; }
            avl_ev(&mut detail, ["stale:bad-attempt", "stale:bad-epoch", "stale:bad-gen"][i], &fx, &st);
        }
        let _ = availability_step(&mut st, AvailabilityEvent::Invalidate);
        let before_inv = st.clone();
        let fx_late = availability_step(&mut st, AvailabilityEvent::Complete { tag: base_tag, key: "r0".to_owned(), answer: ProbeAnswer::Missing, now: 3.9 });
        let ok = st == before_inv && fx_late.is_empty(); unchanged_all &= ok; if ok { ignored += 1; }
        avl_ev(&mut detail, "stale:late-after-invalidate", &fx_late, &st);
    }
    let summary = format!("stale_ignored={} of=4 unchanged={} not_marked_unavailable={}", ignored, unchanged_all, !st.row_forces_closed("r0"));
    (summary, detail)
}
fn a4() -> (String, Vec<String>) {
    let mut st = AvailabilityState::default(); let mut detail = Vec::new();
    let fx0 = availability_step(&mut st, AvailabilityEvent::BeginRound { scope: ServerScope::local(), generation: 1, batch_epoch: 1, rows: vec![("s1".to_owned(), "dir-s1".to_owned())], now: 5.0 });
    if let Some(tag) = avl_first_probe(&fx0, "s1") { let _ = availability_step(&mut st, AvailabilityEvent::Complete { tag, key: "s1".to_owned(), answer: ProbeAnswer::Available, now: 5.1 }); }
    let before = st.clone(); let mut all: Vec<AvailabilityEffect> = Vec::new();
    for (i, ev) in [AvailabilityEvent::SessionChanged, AvailabilityEvent::Tick { now: 5.2 }, AvailabilityEvent::Tick { now: 20.0 }].into_iter().enumerate() {
        let fx = availability_step(&mut st, ev);
        avl_ev(&mut detail, ["noise:session", "noise:tick5", "noise:tick20"][i], &fx, &st);
        all.extend(fx);
    }
    let starts = all.iter().filter(|x| matches!(x, AvailabilityEffect::StartProbe { .. })).count();
    let summary = format!("events=3 effects={} starts={} state_unchanged={}", all.len(), starts, st == before);
    (summary, detail)
}
fn panel8(s: &App, p: &Pal) -> El {
    let b = [a1(), a2(), a3(), a4()]; let labels = ["concurrency cap 4 over 6 rows", "Inconclusive preserves prior known", "stale tag completions ignored", "incremental and idle tick zero probe"];
    let mut trace = col().key("registry-availability-trace").w_full().gap(8.0).role("group").label("Availability machine trace, model/Story fixture, persists() == false").child(text("Availability trace (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in labels.iter().zip(b.iter()) {
        trace = trace.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted)));
    }
    let details = b.iter().flat_map(|(_, lines)| lines.iter()).cloned().collect::<Vec<String>>().join("\n");
    let trace = trace.child(text(format!("Availability step trace\n{details}")).wrap().w_full().color(p.faint));
    let scope = s.active_server_scope(); let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope); let k = avl_keys(s);
    let expanded = [doc.is_some_and(|d| d.expanded(&k[0])), doc.is_some_and(|d| d.expanded(&k[1])), doc.is_some_and(|d| d.expanded(&k[2])), doc.is_some_and(|d| d.expanded(&k[3]))];
    let open = [reg.row_open(&scope, &k[0]), reg.row_open(&scope, &k[1]), reg.row_open(&scope, &k[2]), reg.row_open(&scope, &k[3])]; let unavail = [reg.is_unavailable(&scope, &k[0]), reg.is_unavailable(&scope, &k[1]), reg.is_unavailable(&scope, &k[2]), reg.is_unavailable(&scope, &k[3])];
    let json = doc.map(|d| d.to_json()); let json_exp0 = json.as_ref().and_then(|v| v.get("expanded")).and_then(|m| m.get(&k[0])).and_then(|v| v.as_bool()) == Some(true);
    let note = AVL_LAST_NOTE.with(|n| { let b = n.borrow(); if b.is_empty() { "none (press p to step header guard and availability)".to_owned() } else { b.clone() } });
    let preview = col().key("registry-availability-live-preview").w_full().gap(8.0).role("group").label("Live in-memory availability fixture preview, persists() == false").child(text("Live in-memory availability fixture preview (persists() == false)").wrap().w_full().color(p.text)).child(text(format!("r0(exp={} open={} unavail={} json_exp={}) r1(exp={} open={}) r2(exp={} open={} unavail={}) r3(exp={} open={} unavail={})", expanded[0], open[0], unavail[0], json_exp0, expanded[1], open[1], expanded[2], open[2], unavail[2], expanded[3], open[3], unavail[3])).wrap().w_full().color(p.muted)).child(text(format!("Last p step: {note}")).wrap().w_full().color(p.muted)).child(col().key("registry-availability-preview-box").w_full().h(240.0).child(crate::registry::view(s, p))).child(text("Observation text only. In-memory fixture (persists() == false), model-only (probe transport disabled in fixture); not real-host persistence or human-attendance evidence. Story scripts use keys p, r, e only; never click quick-new on available rows (open_draft_in leaves Story) or session rows.").wrap().w_full().color(p.faint));
    col().key("registry-availability-v11").w_full().gap(8.0).child(trace).child(preview)
}
fn reset9() { WL_DEMO_STEP.set(0); }
const WL_LABELS: [&str; 6] = [
    "index 49 lifts to 50, index 50 does not (51-row slice)", "status and selection lift matrix", "fold baseline merges auto high-water",
    "Show more +5, tail reveal-all, boundaries 5/6/10/11", "monotonic hold and steady zero mutation", "document JSON has no waterline keys",
];
fn wl_dirs(platform: HostPlatform) -> [String; 2] { ["wl-many", "wl-small"].map(|leaf| match platform { HostPlatform::Win32 => format!("D:\\work\\{leaf}"), HostPlatform::Darwin | HostPlatform::Linux => format!("/work/{leaf}") }) }
fn wl_keys(s: &App) -> [String; 2] { let platform = s.host_platform(); wl_dirs(platform).map(|d| directory_key(&d, platform)) }
fn fixture9_value(s: &App) -> serde_json::Value {
    let platform = s.host_platform(); let [d0, d1] = wl_dirs(platform); let k0 = directory_key(&d0, platform);
    json!({ "version": "workspace-registry.v1", "entries": [
        { "directory": d0, "title": "Waterline many", "order": 0, "createdAt": 10 },
        { "directory": d1, "title": "Waterline small", "order": 1, "createdAt": 20 },
    ], "scrollTop": 0, "expanded": { (k0): true } })
}
pub(super) fn seed_fixture9(s: &mut App) {
    if *s.fixture_run.variant != 9 { return; }
    let scope = s.active_server_scope(); let dirs = wl_dirs(s.host_platform()); let key = directory_key(&dirs[0], s.host_platform()); let server = crate::servers::runtime::active(s).clone();
    let _ = opencode_feature_workspace_registry::prepare(s, 0.0);
    let _ = crate::session_menu::hydrate(s);
    let _ = crate::session_viewed::poll(s, &mut rune::Tx::default());
    let rows: Vec<RegistrySession> = (0..12).map(|i| RegistrySession {
        id: format!("ses_p9_wl_{i:02}"), uid: format!("fixture:ses_p9_wl_{i:02}"), server: server.clone(), parent_id: None, archived: false,
        directory: dirs[0].clone(), title: format!("Waterline row {i:02}"), activity: 1000 - i as i64 * 10,
        status: if i == 0 { RegistryStatusCandidates::new(false, false, false, true, false) } else { RegistryStatusCandidates::new(false, false, false, false, false) },
    }).collect();
    let _ = seed_sessions_for_fixture(s, &scope, vec![(key, rows)]); WL_DEMO_STEP.set(0);
}
pub(super) fn advance_waterline(s: &mut App) {
    if *s.fixture_run.variant != 9 { return; }
    WL_DEMO_STEP.set((WL_DEMO_STEP.get() + 1) % 6);
}
fn wl1() -> (String, Vec<String>) {
    let mut r49 = vec![(RegistryStatus::Idle, false); 51]; r49[49] = (RegistryStatus::Working, false);
    let mut r50 = vec![(RegistryStatus::Idle, false); 51]; r50[50] = (RegistryStatus::Working, false);
    let (req49, lift49, req50, lift50) = (required_waterline(&r49), required_row(49, RegistryStatus::Working, false), required_waterline(&r50), required_row(50, RegistryStatus::Working, false));
    let sel49 = required_row(49, RegistryStatus::Idle, true); let sel50 = required_row(50, RegistryStatus::Idle, true);
    let summary = format!("index49_required={} index49_lifts={} index50_required={} index50_lifts={} selected49_lifts={} selected50_lifts={}", req49, lift49, req50, lift50, sel49, sel50);
    (summary, vec![format!("rows=51 working_at=49 required_waterline={req49} row49_lifts={lift49}"), format!("rows=51 working_at=50 required_waterline={req50} row50_lifts={lift50} selected49={sel49} selected50={sel50}")])
}
fn wl2() -> (String, Vec<String>) {
    let m = [required_row(0, RegistryStatus::Working, false), required_row(0, RegistryStatus::Approval, false), required_row(0, RegistryStatus::Input, false), required_row(0, RegistryStatus::Unread, false), required_row(0, RegistryStatus::Failed, false), required_row(0, RegistryStatus::Idle, false), required_row(0, RegistryStatus::Idle, true), required_row(0, RegistryStatus::Failed, true), required_row(0, RegistryStatus::Unread, true)];
    let summary = format!("working={} approval={} input={} unread={} failed={} idle={} idle_sel={} failed_sel={} unread_sel={}", m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]);
    (summary, vec![format!("index=0 matrix={:?}", m)])
}
fn wl3() -> (String, Vec<String>) {
    let base = WaterlineState { stored: 8, auto_high: 12, required: 12 }; let folded = fold_reset(&base, 6); let mut copy = folded;
    let below = apply_lift(&mut copy, 9); let above = apply_lift(&mut copy, 13); let e_above = effective(20, copy.stored, copy.auto_high, copy.required);
    let low = fold_reset(&WaterlineState { stored: 5, auto_high: 0, required: 0 }, 7).stored;
    let summary = format!("fold_merged={} auto_cleared={} reopen_effective={} relift_below_baseline={} relift_above={} e_after_above={} low_baseline={}", folded.stored, folded.auto_high == 0 && folded.required == 0, effective(20, folded.stored, folded.auto_high, folded.required), below, above, e_above, low);
    (summary, vec![format!("fold_reset(stored=8,auto_high=12,required=12,required_at_fold=6) -> stored={} auto_high={} required={}", folded.stored, folded.auto_high, folded.required), format!("relift 9 -> {below}; relift 13 -> {above}; effective_after={e_above}; low_baseline={low}")])
}
fn wl4() -> (String, Vec<String>) {
    let mut st = WaterlineState::default(); let e0 = effective(12, st.stored, st.auto_high, st.required); let r0 = remaining_hidden(12, e0); let predicted = next_waterline(st.stored, e0, st.auto_high, 12);
    let c1 = show_more(&mut st, 12); let s1 = st.stored; let e1 = effective(12, st.stored, st.auto_high, st.required); let r1 = remaining_hidden(12, e1);
    let c2 = show_more(&mut st, 12); let s2 = st.stored; let e2 = effective(12, st.stored, st.auto_high, st.required); let r2 = remaining_hidden(12, e2);
    let c3 = show_more(&mut st, 12); let s3 = st.stored;
    let b5 = WaterlineState::default(); let e5 = effective(5, b5.stored, b5.auto_high, b5.required); let r5 = remaining_hidden(5, e5); let button5 = e5 < 5;
    let mut b6 = WaterlineState::default(); let e6 = effective(6, b6.stored, b6.auto_high, b6.required); let c6 = show_more(&mut b6, 6); let st6 = b6.stored;
    let mut b10 = WaterlineState::default(); let _ = show_more(&mut b10, 10); let st10 = b10.stored;
    let mut b11 = WaterlineState::default(); let c11 = show_more(&mut b11, 11); let st11a = b11.stored; let c11b = show_more(&mut b11, 11); let st11b = b11.stored;
    let summary = format!("total12_e0={} r0={} c1={} s1={} e1={} r1={} c2={} s2={} e2={} r2={} c3={} s3={} | total5_e={} r={} button={} | total6_e={} c={} s={} | total10_s={} | total11_c1={} s1={} c2={} s2={}", e0, r0, c1, s1, e1, r1, c2, s2, e2, r2, c3, s3, e5, r5, button5, e6, c6, st6, st10, c11, st11a, c11b, st11b);
    (summary, vec![format!("next_waterline(0,{e0},0,12)={predicted}; show_more x3 on total=12: stored={s1}->{s2}->{s3}"), format!("boundaries: total5 e={e5} r={r5}; total6 stored={st6}; total10 stored={st10}; total11 stored={st11a}->{st11b}")])
}
fn wl5() -> (String, Vec<String>) {
    let mut st = WaterlineState::default(); let floor_lift = apply_lift(&mut st, 5);
    let before_floor = st; let steady_floor = !needs_lift(&st, 5) && !apply_lift(&mut st, 5) && st == before_floor;
    let lift6 = apply_lift(&mut st, 6); let e6 = effective(20, st.stored, st.auto_high, st.required);
    let before_fall = st; let steady_fall = !apply_lift(&mut st, 4) && st == before_fall; let e_hold = effective(20, st.stored, st.auto_high, st.required);
    let click = show_more(&mut st, 12); let s_after = st.stored; let a_after = st.auto_high; let e_after = effective(12, st.stored, st.auto_high, st.required);
    let before_steady = st; let steady_after_click = !apply_lift(&mut st, 6) && st == before_steady;
    let lift_at_total = apply_lift(&mut st, 12); let e_at_total = effective(12, st.stored, st.auto_high, st.required);
    let summary = format!("floor_lift={} steady_floor={} lift6={} e6={} steady_fall={} e_hold={} click={} s_after_click={} a_after_click={} e_after_click={} steady_after_click={} lift_at_total={} e_at_total={}", floor_lift, steady_floor, lift6, e6, steady_fall, e_hold, click, s_after, a_after, e_after, steady_after_click, lift_at_total, e_at_total);
    (summary, vec![format!("floor=5 lift={floor_lift} steady={steady_floor}; lift6={lift6} e6={e6}"), format!("fall steady={steady_fall} e_hold={e_hold}; click={click} stored={s_after} auto={a_after} e={e_after}"), format!("steady_after_click={steady_after_click} lift_at_total={lift_at_total} e_at_total={e_at_total}")])
}
fn wl6() -> (String, Vec<String>) {
    let value = WorkspaceRegistry::default().to_json();
    let mut keys = value.as_object().map(|m| m.keys().cloned().collect::<Vec<String>>()).unwrap_or_default();
    keys.sort();
    let keys_text = keys.join(",");
    let waterline_keys = keys.iter().any(|k| matches!(k.as_str(), "waterline" | "watermark" | "revealed"));
    let text = serde_json::to_string(&value).map_or_else(|_| String::new(), |text| text);
    let text_has_waterline = text.contains("waterline") || text.contains("watermark") || text.contains("revealed");
    let summary = format!("keys={} waterline_keys={} text_has_waterline={}", keys_text, waterline_keys, text_has_waterline);
    (summary, vec![format!("WorkspaceRegistry::default().to_json() keys={keys_text}; waterline_keys={waterline_keys}; text_has_waterline={text_has_waterline}")])
}
fn panel9(s: &App, p: &Pal) -> El {
    let b = [wl1(), wl2(), wl3(), wl4(), wl5(), wl6()];
    let mut trace = col().key("registry-waterline-trace").w_full().gap(8.0).role("group").label("Waterline trace, model/Story fixture, persists() == false").child(text("Waterline trace (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in WL_LABELS.iter().zip(b.iter()) { trace = trace.child(row().w_full().gap(8.0).center_y().child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted))); }
    let idx = WL_DEMO_STEP.get() % 6;
    let detail = b[idx].1.join("\n");
    let trace = trace.child(text(format!("Waterline detail [{idx}]\n{detail}")).wrap().w_full().color(p.faint));
    let scope = s.active_server_scope(); let reg = s.kernel.slots.get(&crate::registry::WORKSPACE_REGISTRY); let doc = reg.get(&scope); let keys = wl_keys(s); let wl_key = keys[0].clone();
    let state = reg.waterline_for(&scope, &wl_key); let expanded = doc.is_some_and(|d| d.expanded(&wl_key));
    let shown = effective(12, state.stored, state.auto_high, state.required); let remaining = remaining_hidden(12, shown);
    let json_waterline = doc.map(|d| d.to_json()).is_some_and(|v| v.as_object().is_some_and(|m| m.keys().any(|k| matches!(k.as_str(), "waterline" | "watermark" | "revealed"))));
    let preview = col().key("registry-waterline-live-preview").w_full().gap(8.0).role("group").label("Live in-memory waterline fixture preview, persists() == false").child(text("Live in-memory waterline fixture preview (persists() == false)").wrap().w_full().color(p.text)).child(text(format!("wl-many(expanded={} total=12 shown={} remaining={} stored={} auto_high={} required={} json_waterline={})", expanded, shown, remaining, state.stored, state.auto_high, state.required, json_waterline)).wrap().w_full().color(p.muted)).child(col().key("registry-waterline-preview-box").w_full().h(430.0).child(crate::registry::view(s, p))).child(text("Observation text only. In-memory fixture (persists() == false), model-only; clicking Show more in the preview runs the real in-memory waterline edge and stays inside the Story; never click quick-new or session rows (they open official drafts/routes).").wrap().w_full().color(p.faint));
    col().key("registry-waterline-v11").w_full().gap(8.0).child(trace).child(preview)
}
