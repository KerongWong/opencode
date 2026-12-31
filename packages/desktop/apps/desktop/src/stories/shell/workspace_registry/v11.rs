//! Story variant 7 (`Scroll restore & retry`): model/Story observation text only on a
//! `persists() == false` in-memory fixture. Pure `scroll_step` traces and live in-memory
//! preview readouts are not real-host SQLite persistence or human-attended evidence.

use std::cell::Cell;

use opencode_feature_workspace_registry::{
    HostPlatform, ScrollEffect, ScrollEvent, ScrollPhase, ScrollState, WorkspaceRegistry, scroll_step,
};
use rune::{El, ScrollSource, col, row, text};
use serde_json::json;

use crate::App;
use crate::palette::Pal;

thread_local! {
    /// Scenario index `0..6` for the detail block and cyclic preview target stage.
    static PREVIEW_STAGE: Cell<usize> = const { Cell::new(0) };
    /// Last `set_scroll_top` `changed` result observed by `'v'` advance (`None` before first run).
    static LAST_PREVIEW_CHANGED: Cell<Option<bool>> = const { Cell::new(None) };
}

const PREVIEW_OFFSETS: [f64; 6] = [40.0, 120.0, 40.0, 0.0, 40.0, 0.0];

pub(super) fn fixture_value(s: &App) -> serde_json::Value {
    let entries = (0..30)
        .map(|i| {
            let directory = match s.host_platform() {
                HostPlatform::Win32 => format!("D:\\work\\scroll-{i:02}"),
                HostPlatform::Darwin | HostPlatform::Linux => format!("/work/scroll-{i:02}"),
            };
            json!({
                "directory": directory,
                "title": format!("Scroll {i:02}"),
                "order": i,
                "createdAt": 10 + i * 10,
            })
        })
        .collect::<Vec<_>>();
    json!({
        "version": "workspace-registry.v1",
        "entries": entries,
        "scrollTop": 420,
        "expanded": {},
    })
}

pub(super) fn reset(_s: &App) {
    PREVIEW_STAGE.set(0);
    LAST_PREVIEW_CHANGED.set(None);
}

pub(super) fn advance(s: &mut App) {
    if *s.fixture_run.variant != 7 { return; }
    PREVIEW_STAGE.set((PREVIEW_STAGE.get() + 1) % 6);
    let target = PREVIEW_OFFSETS[PREVIEW_STAGE.get()];
    let changed = opencode_feature_workspace_registry::set_scroll_top(s, target);
    LAST_PREVIEW_CHANGED.set(Some(changed));
}

pub(super) fn panel(s: &App, p: &Pal) -> El {
    let b = [b1(), b2(), b3(), b4(), b5(), b6()];
    let labels = [
        "restore 420 on late growth",
        "99999 cap byte-identical",
        "Direct user scroll cancel + persist once",
        "unchanged offset zero persist",
        "input cancel",
        "mode-off/scope-switch wake cancel",
    ];
    let mut trace_section = col()
        .key("registry-scroll-trace")
        .w_full()
        .gap(8.0)
        .role("group")
        .label("Scroll restore and retry trace, model/Story fixture, persists() == false")
        .child(text("Scroll restore & retry (model/Story evidence only)").wrap().w_full().color(p.text));
    for (label, (summary, _)) in labels.iter().zip(b.iter()) {
        trace_section = trace_section.child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(text(format!("{label} -> {summary}")).wrap().w_full().color(p.muted)),
        );
    }
    let stage = PREVIEW_STAGE.get() % 6;
    let detail = b[stage].1.join("\n");
    let trace_section = trace_section.child(
        text(format!("Selected scenario detail\n{detail}")).wrap().w_full().color(p.faint),
    );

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
    let preview_section = col()
        .key("registry-scroll-live-preview")
        .w_full()
        .gap(8.0)
        .role("group")
        .label("Live in-memory fixture preview, persists() == false")
        .child(text("Live in-memory fixture preview (persists() == false)").wrap().w_full().color(p.text))
        .child(
            text(format!(
                "doc_scrollTop={:?} visible_rows={} last_set_changed={} preview_stage={}",
                doc_top, visible_count, changed_text, PREVIEW_STAGE.get()
            ))
            .wrap()
            .w_full()
            .color(p.muted),
        )
        .child(
            col()
                .key("registry-scroll-preview-box")
                .w_full()
                .h(240.0)
                .child(crate::registry::view(s, p)),
        )
        .child(
            text("Observation text only. In-memory fixture (persists() == false), not real-host persistence or human-attendance evidence. Story scripts drive keys v, s, r, e only; never click quick-new buttons (they open official drafts/routes).")
                .wrap()
                .w_full()
                .color(p.faint),
        );

    col()
        .key("registry-scroll-v11")
        .w_full()
        .gap(8.0)
        .child(trace_section)
        .child(preview_section)
}

fn phase_tag(p: &ScrollPhase) -> &'static str {
    match p {
        ScrollPhase::WaitingRender { .. } => "waiting_render",
        ScrollPhase::Restoring { .. } => "restoring",
        ScrollPhase::Landed { .. } => "landed",
        ScrollPhase::Idle => "idle",
    }
}

fn count_scroll_to(e: &[ScrollEffect]) -> usize {
    e.iter().filter(|x| matches!(x, ScrollEffect::ScrollTo(_))).count()
}

fn count_wake_at(e: &[ScrollEffect]) -> usize {
    e.iter().filter(|x| matches!(x, ScrollEffect::WakeAt(_))).count()
}

fn count_cancel_wake(e: &[ScrollEffect]) -> usize {
    e.iter().filter(|x| matches!(x, ScrollEffect::CancelWake)).count()
}

fn count_persist(e: &[ScrollEffect]) -> usize {
    e.iter().filter(|x| matches!(x, ScrollEffect::Persist(_))).count()
}

fn last_persist(e: &[ScrollEffect]) -> Option<f64> {
    e.iter()
        .filter_map(|x| match x {
            ScrollEffect::Persist(v) => Some(*v),
            _ => None,
        })
        .next_back()
}

fn fx_tag(e: &[ScrollEffect]) -> String {
    if e.is_empty() {
        return "-".to_owned();
    }
    e.iter()
        .map(|x| match x {
            ScrollEffect::ScrollTo(_) => "st",
            ScrollEffect::WakeAt(_) => "w",
            ScrollEffect::CancelWake => "cw",
            ScrollEffect::Persist(_) => "p",
        })
        .collect::<Vec<_>>()
        .join(",")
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
        Self {
            st: ScrollState::new(initial_saved),
            all: Vec::new(),
            detail: Vec::new(),
            sim_stored: initial_saved,
            wake_armed: false,
        }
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
        self.detail.push(format!(
            "ev={} phase={} saved={:?} fx={}",
            ev_tag,
            phase_tag(&self.st.phase),
            self.st.saved,
            fx_tag(&fx)
        ));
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
    let summary = format!(
        "phase={} saved={:?} stored={:?} persist={} scroll_to={} wake_armed={}",
        phase_tag(&r.st.phase),
        r.st.saved,
        r.sim_stored,
        count_persist(&r.all),
        count_scroll_to(&r.all),
        r.wake_armed
    );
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
    let summary = format!(
        "phase={} saved={:?} stored={:?} stored_eq={} persist={} scroll_to={} wake_armed={}",
        phase_tag(&r.st.phase),
        r.st.saved,
        r.sim_stored,
        r.sim_stored == 99999.0,
        count_persist(&r.all),
        count_scroll_to(&r.all),
        r.wake_armed
    );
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

    let summary = format!(
        "direct: phase={} saved={:?} cancel_p={} tail_st={} tail_p={}; mom: cancel_p={} tail_p={}",
        phase_tag(&ra.st.phase),
        ra.st.saved,
        cancel_p_a,
        tail_st_a,
        tail_p_a,
        cancel_p_b,
        tail_p_b
    );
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
    let summary = format!(
        "phase={} saved={:?} persist={} effects={} scroll_to={} wake_at={}",
        phase_tag(&st.phase),
        st.saved,
        count_persist(&all),
        all.len(),
        count_scroll_to(&all),
        count_wake_at(&all)
    );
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
    let summary = format!(
        "in_phase={} in_p={} in_cw={} later_st={} later_p={} later_w={} user_p={} last_p={:?}",
        phase_tag(&phase_after_input),
        in_p,
        in_cw,
        later_st,
        later_p,
        later_w,
        user_p,
        last_p
    );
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

    let summary = format!(
        "off: phase={} cw={} p={} late_st={}; sw: phase={} saved={:?} cw={} st={}; inbox: dropped={} kept={}",
        phase_tag(&phase_after_dis),
        off_cw,
        off_p,
        off_late_st,
        phase_tag(&m2.st.phase),
        m2.st.saved,
        sw_cw,
        sw_st,
        dropped,
        kept
    );
    let mut detail = m1.detail;
    detail.extend(m2.detail);
    (summary, detail)
}
