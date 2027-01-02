//! Explicit scroll restoration state machine (`DC-14` Option A) and once-per-frame edge runner.
//!
//! Transition logic is pure: `scroll_step` reads only `state` and the event payload (including
//! logical `now` in seconds), returns `ScrollEffect` directives, and performs zero I/O, timer,
//! or storage side effects. `drain` steps the machine and executes effects after dropping borrows.

use opencode_kit::servers::ServerScope;
use rune::{ScrollSource, Tx, WakeKey};

use crate::host::{STORAGE_NAMESPACE, WorkspaceRegistryHost, storage_key};
use crate::state::{Phase, State};
use crate::view::scroll_key;

const RESTORE_WINDOW_SECS: f64 = 2.0;
const RESTORE_RETRY_SECS: f64 = 0.1;
const MAX_RESTORE_RETRIES: u8 = 32;
const RESTORE_EPS: f64 = 0.5;

/// Explicit restoration phase; each variant carries only the data valid in that phase.
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollPhase {
    /// Waiting for first mount/render readiness before issuing the initial restore jump.
    WaitingRender { target: f64 },
    /// Bounded restore/retry in flight with a fixed `deadline` and shared `retries` budget.
    Restoring {
        target: f64,
        started_at: f64,
        due: f64,
        deadline: f64,
        retries: u8,
        last_max_at_ask: f64,
    },
    /// Budget exhausted at a clamped offset; ignore non-user echoes until user scroll or reset.
    Landed { offset: f64 },
    /// Steady state (cleanly restored, user took over, or no positive target to restore).
    Idle,
}

/// Plain-field scroll machine state for one scope.
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollState {
    pub phase: ScrollPhase,
    pub saved: f64,
    pub observed: f64,
    pub max: f64,
}

impl ScrollState {
    /// Constructs initial machine state for a sanitized saved offset: `saved > 0.0` starts in
    /// `WaitingRender`, otherwise `Idle` with `observed` and `max` at `0.0`.
    pub fn new(saved: f64) -> Self {
        let saved = if saved.is_finite() && saved > 0.0 { saved } else { 0.0 };
        let phase = if saved > 0.0 { ScrollPhase::WaitingRender { target: saved } } else { ScrollPhase::Idle };
        Self { phase, saved, observed: 0.0, max: 0.0 }
    }
}

/// Edge-stamped scroll input queued by render/observer callbacks before `now` is attached.
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollInput {
    Rendered,
    Observed { offset: f64, max: f64, source: ScrollSource },
}

/// Pure machine event; time always comes from the event payload in logical seconds.
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollEvent {
    Rendered { now: f64 },
    Observed { now: f64, offset: f64, max: f64, source: ScrollSource },
    Tick { now: f64 },
    UserInput { now: f64 },
    Reset { target: f64, observed: f64 },
    SetSaved { offset: f64 },
    Disabled,
}

/// Side-effect directive returned for the caller to execute after releasing borrows.
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollEffect {
    ScrollTo(f64),
    WakeAt(f64),
    CancelWake,
    Persist(f64),
}

fn sanitize_nonneg(x: f64) -> f64 {
    if x.is_finite() && x >= 0.0 { x } else { 0.0 }
}

fn is_user_source(source: ScrollSource) -> bool {
    matches!(source, ScrollSource::Direct | ScrollSource::Momentum)
}

/// Applies one event to `state` and returns the effects the edge runner must execute.
///
/// `RESTORE_EPS` is used only for landed and `max` comparisons, never for the exact
/// user `offset != state.saved` persistence decision. Only `Direct`/`Momentum` user
/// observations can emit `Persist`; `deadline` is fixed once on entering `Restoring`
/// and `retries` is shared by `max`-growth and `Tick` retries.
pub fn scroll_step(state: &mut ScrollState, event: ScrollEvent) -> Vec<ScrollEffect> {
    match event {
        ScrollEvent::Reset { target, observed } => {
            let was_restoring = matches!(state.phase, ScrollPhase::Restoring { .. });
            state.saved = sanitize_nonneg(target);
            state.observed = sanitize_nonneg(observed);
            state.phase = if state.saved > 0.0 {
                ScrollPhase::WaitingRender { target: state.saved }
            } else {
                ScrollPhase::Idle
            };
            if was_restoring {
                return vec![ScrollEffect::CancelWake];
            }
            Vec::new()
        }
        ScrollEvent::Disabled => {
            let was_restoring = matches!(state.phase, ScrollPhase::Restoring { .. });
            state.phase = ScrollPhase::Idle;
            if was_restoring {
                return vec![ScrollEffect::CancelWake];
            }
            Vec::new()
        }
        ScrollEvent::SetSaved { offset } => {
            if !offset.is_finite() || offset < 0.0 {
                return Vec::new();
            }
            let was_restoring = matches!(state.phase, ScrollPhase::Restoring { .. });
            state.saved = offset;
            state.phase = ScrollPhase::Idle;
            if was_restoring {
                return vec![ScrollEffect::CancelWake];
            }
            Vec::new()
        }
        ScrollEvent::Rendered { now } => match state.phase {
            ScrollPhase::WaitingRender { target } => {
                if target <= 0.0 {
                    state.phase = ScrollPhase::Idle;
                    return Vec::new();
                }
                if state.observed > RESTORE_EPS {
                    state.phase = ScrollPhase::Idle;
                    return Vec::new();
                }
                let due = now + RESTORE_RETRY_SECS;
                state.phase = ScrollPhase::Restoring {
                    target,
                    started_at: now,
                    due,
                    deadline: now + RESTORE_WINDOW_SECS,
                    retries: 0,
                    last_max_at_ask: state.max,
                };
                vec![ScrollEffect::ScrollTo(target), ScrollEffect::WakeAt(due)]
            }
            ScrollPhase::Restoring { .. } => Vec::new(),
            ScrollPhase::Landed { .. } => Vec::new(),
            ScrollPhase::Idle => Vec::new(),
        },
        ScrollEvent::Observed { now, offset, max, source } => {
            if !offset.is_finite() || offset < 0.0 {
                return Vec::new();
            }
            let max = sanitize_nonneg(max);
            state.observed = offset;
            state.max = max;
            let was_restoring = matches!(state.phase, ScrollPhase::Restoring { .. });
            if is_user_source(source) {
                let need_persist = offset != state.saved;
                state.phase = ScrollPhase::Idle;
                if need_persist {
                    state.saved = offset;
                }
                let mut effects = Vec::new();
                if was_restoring {
                    effects.push(ScrollEffect::CancelWake);
                }
                if need_persist {
                    effects.push(ScrollEffect::Persist(offset));
                }
                return effects;
            }
            match state.phase {
                ScrollPhase::WaitingRender { .. } => Vec::new(),
                ScrollPhase::Restoring { target, started_at, deadline, retries, last_max_at_ask, .. } => {
                    if offset + RESTORE_EPS >= target {
                        state.phase = ScrollPhase::Idle;
                        return vec![ScrollEffect::CancelWake];
                    }
                    if max > last_max_at_ask + RESTORE_EPS
                        && (offset <= RESTORE_EPS || (offset - max).abs() <= RESTORE_EPS)
                        && now < deadline
                        && retries < MAX_RESTORE_RETRIES
                    {
                        let new_due = now + RESTORE_RETRY_SECS;
                        state.phase = ScrollPhase::Restoring {
                            target,
                            started_at,
                            due: new_due,
                            deadline,
                            retries: retries + 1,
                            last_max_at_ask: max,
                        };
                        return vec![ScrollEffect::ScrollTo(target), ScrollEffect::WakeAt(new_due)];
                    }
                    if now >= deadline || retries >= MAX_RESTORE_RETRIES {
                        state.phase = ScrollPhase::Landed { offset: state.observed };
                        return vec![ScrollEffect::CancelWake];
                    }
                    Vec::new()
                }
                ScrollPhase::Landed { .. } => {
                    state.phase = ScrollPhase::Landed { offset: state.observed };
                    Vec::new()
                }
                ScrollPhase::Idle => Vec::new(),
            }
        }
        ScrollEvent::Tick { now } => match state.phase {
            ScrollPhase::Idle | ScrollPhase::WaitingRender { .. } | ScrollPhase::Landed { .. } => Vec::new(),
            ScrollPhase::Restoring { target, started_at, due, deadline, retries, last_max_at_ask } => {
                let max = state.max;
                if state.observed + RESTORE_EPS >= target {
                    state.phase = ScrollPhase::Idle;
                    return vec![ScrollEffect::CancelWake];
                }
                if now + 1e-6 < due {
                    return Vec::new();
                }
                if now >= due - 1e-6 && now < deadline && retries < MAX_RESTORE_RETRIES {
                    let grew = max > last_max_at_ask + RESTORE_EPS;
                    let can_land = max + RESTORE_EPS >= target;
                    let new_due = now + RESTORE_RETRY_SECS;
                    state.phase = ScrollPhase::Restoring {
                        target,
                        started_at,
                        due: new_due,
                        deadline,
                        retries: retries + 1,
                        last_max_at_ask: if grew { max } else { last_max_at_ask },
                    };
                    if grew || can_land {
                        return vec![ScrollEffect::ScrollTo(target), ScrollEffect::WakeAt(new_due)];
                    }
                    return vec![ScrollEffect::WakeAt(new_due)];
                }
                state.phase = ScrollPhase::Landed { offset: state.observed };
                vec![ScrollEffect::CancelWake]
            }
        },
        ScrollEvent::UserInput { .. } => match state.phase {
            ScrollPhase::WaitingRender { .. } => {
                state.phase = ScrollPhase::Idle;
                Vec::new()
            }
            ScrollPhase::Restoring { .. } => {
                state.phase = ScrollPhase::Idle;
                vec![ScrollEffect::CancelWake]
            }
            ScrollPhase::Idle => Vec::new(),
            ScrollPhase::Landed { .. } => Vec::new(),
        },
    }
}

/// Bounded scroll-restore keyed wake (`0x7773_7372_3030_3031`), independent of session focus wake.
pub(crate) const SCROLL_RESTORE_WAKE_KEY: WakeKey = WakeKey::new(0x7773_7372_3030_3031);

impl State {
    pub(crate) fn push_scroll_input(&self, scope: ServerScope, generation: u64, input: ScrollInput) {
        if let Ok(mut q) = self.scroll_inbox.try_borrow_mut() {
            q.push((scope, generation, input));
        }
    }
}

/// Once-per-frame scroll edge runner on `after_stream`'s real `tx`: drains and filters the inbox,
/// steps the active scope machine in logical seconds `now`, then coalesces and executes effects
/// after all `RefCell` borrows have dropped. Returns `true` only when a `ScrollTo` actually ran or
/// a `Persist` committed a document change.
pub(crate) fn drain(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if host.registry().pending_scroll_wake_cancel.replace(false) {
        tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY);
    }
    if !host.registry_enabled() {
        let mut q = host.registry().scroll_inbox.borrow_mut();
        q.clear();
        return false;
    }
    let drained: Vec<(ServerScope, u64, ScrollInput)> = {
        let mut q = host.registry().scroll_inbox.borrow_mut();
        q.drain(..).collect()
    };
    let active_scope = host.active_scope();
    let inputs: Vec<ScrollInput> = drained
        .into_iter()
        .filter(|entry| {
            entry.0 == active_scope && host.registry().scope_generation(&entry.0) == Some(entry.1)
        })
        .map(|(_, _, input)| input)
        .collect();
    let input_waiting = tx.input_waiting();
    let (effects, saw_rendered, still_restoring) = {
        let mut effects: Vec<ScrollEffect> = Vec::new();
        let mut saw_rendered = false;
        let state = host.registry();
        let Some(ss) = state.scopes.get(&active_scope) else {
            return false;
        };
        let mut m = ss.scroll.borrow_mut();
        if input_waiting {
            effects.extend(scroll_step(&mut m, ScrollEvent::UserInput { now }));
        }
        for input in inputs {
            match input {
                ScrollInput::Rendered => {
                    saw_rendered = true;
                    effects.extend(scroll_step(&mut m, ScrollEvent::Rendered { now }));
                }
                ScrollInput::Observed { offset, max, source } => {
                    effects.extend(scroll_step(
                        &mut m,
                        ScrollEvent::Observed { now, offset, max, source },
                    ));
                }
            }
        }
        if let ScrollPhase::Restoring { due, .. } = &m.phase
            && now >= *due - 1e-6
        {
            effects.extend(scroll_step(&mut m, ScrollEvent::Tick { now }));
        }
        (effects, saw_rendered, matches!(m.phase, ScrollPhase::Restoring { .. }))
    };
    if saw_rendered {
        host.registry().mark_rendered(&active_scope);
    }
    let requested_cancel = effects.iter().any(|e| matches!(e, ScrollEffect::CancelWake));
    let last_wake_due = effects
        .iter()
        .filter_map(|e| match e {
            ScrollEffect::WakeAt(d) => Some(*d),
            _ => None,
        })
        .next_back();
    let last_scroll_to = effects
        .iter()
        .filter_map(|e| match e {
            ScrollEffect::ScrollTo(y) if y.is_finite() && *y > 0.0 => Some(*y),
            _ => None,
        })
        .next_back();
    let last_persist = effects
        .iter()
        .filter_map(|e| match e {
            ScrollEffect::Persist(y) if y.is_finite() && *y >= 0.0 => Some(*y),
            _ => None,
        })
        .next_back();
    if requested_cancel {
        tx.cancel_wake(SCROLL_RESTORE_WAKE_KEY);
    }
    if still_restoring && let Some(due) = last_wake_due {
        tx.wake_at_key(SCROLL_RESTORE_WAKE_KEY, due);
    }
    let mut changed = false;
    if still_restoring && let Some(y) = last_scroll_to {
        tx.scroll_to_instant_f64(scroll_key(&active_scope), 0.0, y);
        changed = true;
    }
    if let Some(y) = last_persist {
        changed |= persist_user_offset(host, &active_scope, y);
    }
    changed
}

fn persist_user_offset(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, y: f64) -> bool {
    if !y.is_finite() || y < 0.0 {
        return false;
    }
    if !host.persists() {
        return false;
    }
    let can_commit = scope == &host.active_scope()
        && host.registry().scopes.get(scope).is_some_and(|ss| {
            !matches!(ss.phase, Phase::Waiting)
                && ss.phase.document().is_some_and(|doc| doc.scroll_top() != y)
        });
    if !can_commit {
        return false;
    }
    let (doc_changed, write) = {
        let state = host.registry_mut();
        let Some(scope_state) = state.scopes.get_mut(scope) else {
            return false;
        };
        match std::mem::replace(&mut scope_state.phase, Phase::Waiting) {
            Phase::Waiting => {
                scope_state.phase = Phase::Waiting;
                (false, None)
            }
            Phase::Booted(mut doc) => {
                let ch = doc.set_scroll_top(y);
                if ch {
                    scope_state.phase = Phase::BootedDirty(doc);
                    (true, None)
                } else {
                    scope_state.phase = Phase::Booted(doc);
                    (false, None)
                }
            }
            Phase::BootedDirty(mut doc) => {
                let ch = doc.set_scroll_top(y);
                scope_state.phase = Phase::BootedDirty(doc);
                (ch, None)
            }
            Phase::Ready(mut doc) => {
                let changed = doc.set_scroll_top(y);
                let value = if changed && scope_state.platform_mismatch_entries == 0 {
                    Some(doc.to_json())
                } else {
                    None
                };
                scope_state.phase = Phase::Ready(doc);
                (changed, value)
            }
        }
    };
    if let Some(value) = write {
        host.storage_write_json(STORAGE_NAMESPACE, &storage_key(scope), &value);
    }
    doc_changed
}
