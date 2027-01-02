//! Explicit directory availability state machine (REG-10) and host probe bridge DTOs.
//! `availability_step` is pure: it reads only `state`, the event payload and logical `now`,
//! returns `AvailabilityEffect` directives, and performs zero I/O, host, `Tx`, storage or clock reads.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use opencode_kit::servers::{ServerKey, ServerScope};
use rune::{Tx, WakeKey};

use crate::host::WorkspaceRegistryHost;
use crate::path::{HostPlatform, directory_key};
use crate::state::{Phase, State};

pub const MAX_CONCURRENT_PROBES: usize = 4;
/// HTTP timeout is 10s in the adapter probe pool; the logical machine backstop is 12.0s of logical `now`.
pub const PROBE_LOGICAL_DEADLINE_SECS: f64 = 12.0;
/// Bounded availability probe keyed wake (`0x7773_7072_3030_3031`), independent of focus/scroll wakes.
pub(crate) const PROBE_WAKE_KEY: WakeKey = WakeKey::new(0x7773_7072_3030_3031);

/// Prior-known confirmed availability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownAvailability { Available, Unavailable }

/// Fieldless probe failure classification; never carries URLs, paths or messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeFailKind { Timeout, Transport, Auth, Forbidden, ServerError, BadBody, StaleLocation, Other }

/// Fieldless completion answer from the adapter transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeAnswer { Available, Missing, Inconclusive(ProbeFailKind) }

#[derive(Clone, Debug, PartialEq)]
pub enum RowAvailability { Unprobed, Probing { attempt: u64, last: KnownAvailability, deadline: f64 }, Available, Unavailable, Inconclusive { kind: ProbeFailKind, last: KnownAvailability } }

impl RowAvailability {
    /// The single `unavailable` in `open = expanded && !unavailable`.
    pub fn forces_closed(&self) -> bool {
        match self { Self::Unavailable => true, Self::Probing { last, .. } | Self::Inconclusive { last, .. } => *last == KnownAvailability::Unavailable, Self::Unprobed | Self::Available => false }
    }

    pub fn prior(&self) -> KnownAvailability {
        match self { Self::Unavailable => KnownAvailability::Unavailable, Self::Probing { last, .. } | Self::Inconclusive { last, .. } => *last, Self::Unprobed | Self::Available => KnownAvailability::Available }
    }
}

fn settled_of(prior: KnownAvailability) -> RowAvailability {
    match prior { KnownAvailability::Available => RowAvailability::Available, KnownAvailability::Unavailable => RowAvailability::Unavailable }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeTag { pub scope: ServerScope, pub generation: u64, pub batch_epoch: u64, pub row_attempt: u64 }

#[derive(Clone, Debug, PartialEq)]
struct Flight { tag: ProbeTag, deadline: f64, last: KnownAvailability }

#[derive(Clone, Debug, PartialEq)]
pub struct AvailabilityState {
    scope: ServerScope, generation: u64, batch_epoch: u64, next_attempt: u64, armed_deadline: Option<f64>,
    in_flight: BTreeMap<String, Flight>, queue: VecDeque<(String, String)>, rows: BTreeMap<String, RowAvailability>,
}

impl Default for AvailabilityState {
    fn default() -> Self {
        Self { scope: ServerScope::local(), generation: 0, batch_epoch: 0, next_attempt: 0, armed_deadline: None, in_flight: BTreeMap::new(), queue: VecDeque::new(), rows: BTreeMap::new() }
    }
}

impl AvailabilityState {
    pub fn in_flight_count(&self) -> usize { self.in_flight.len() }
    pub fn queued_count(&self) -> usize { self.queue.len() }
    pub fn row_forces_closed(&self, key: &str) -> bool { self.rows.get(key).is_some_and(RowAvailability::forces_closed) }
    /// Settled availability for the add-open gate (DC-26); queued/in-flight rows are never settled.
    pub fn row_settled(&self, key: &str) -> Option<bool> {
        if self.in_flight.contains_key(key) || self.queue.iter().any(|(k, _)| k == key) { return None; }
        match self.rows.get(key) {
            None | Some(RowAvailability::Unprobed) | Some(RowAvailability::Probing { .. }) => None,
            Some(RowAvailability::Available) => Some(true),
            Some(RowAvailability::Unavailable) => Some(false),
            Some(RowAvailability::Inconclusive { last, .. }) => Some(*last == KnownAvailability::Available),
        }
    }
    /// Internal pure helper for the fixture seed.
    pub(crate) fn seed_row(&mut self, key: String, row: RowAvailability) { self.rows.insert(key, row); }
    pub(crate) fn clear_rows(&mut self) { self.rows.clear(); }
    pub(crate) fn sync_identity(&mut self, scope: &ServerScope, generation: u64, batch_epoch: u64) {
        self.scope = scope.clone(); self.generation = generation; self.batch_epoch = batch_epoch;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AvailabilityEvent {
    BeginRound { scope: ServerScope, generation: u64, batch_epoch: u64, rows: Vec<(String, String)>, now: f64 },
    Complete { tag: ProbeTag, key: String, answer: ProbeAnswer, now: f64 },
    Tick { now: f64 },
    Invalidate,
    /// Explicit no-op notification: incremental session changes never start probes.
    SessionChanged,
    /// Single newly added/restored row enqueue into an existing `ReadyL` batch.
    EnqueueRow { key: String, directory: String, now: f64 },
}

/// Exactly 3 variants: pure probe bookkeeping can never emit persistence, dialog, focus or open.
#[derive(Clone, Debug, PartialEq)]
pub enum AvailabilityEffect {
    StartProbe { key: String, directory: String, tag: ProbeTag },
    WakeAt(f64),
    CancelWake,
}

// Bridge DTOs exchanged with the adapter probe pool: owned types moved by value and
// deliberately without `Debug`/`Clone` so directory and `l` strings are never logged or cloned.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeControl { Enabled, CancelQueued, Disabled }

pub struct ProbeBatch { pub control: ProbeControl, pub items: Vec<ProbeItem> }

pub enum ProbeItem {
    FetchL { server: ServerKey, scope: ServerScope, generation: u64, batch_epoch: u64 },
    Row { server: ServerKey, l: String, tag: ProbeTag, key: String, directory: String },
}

pub enum ProbeCompletion {
    LResolved { scope: ServerScope, generation: u64, batch_epoch: u64, directories: Vec<String> },
    Row { tag: ProbeTag, key: String, answer: ProbeAnswer },
}

pub fn availability_step(state: &mut AvailabilityState, event: AvailabilityEvent) -> Vec<AvailabilityEffect> {
    match event {
        AvailabilityEvent::BeginRound { scope, generation, batch_epoch, rows, now } => {
            let keep: BTreeSet<String> = rows.iter().map(|(key, _)| key.clone()).collect();
            state.rows.retain(|key, _| keep.contains(key));
            for (key, _) in &rows {
                if key.is_empty() { continue; }
                let prior = state.rows.get(key).map_or(KnownAvailability::Available, RowAvailability::prior);
                state.rows.insert(key.clone(), settled_of(prior));
            }
            state.in_flight.clear(); state.queue.clear();
            state.scope = scope; state.generation = generation; state.batch_epoch = batch_epoch;
            for (key, directory) in rows {
                if !key.is_empty() { state.queue.push_back((key, directory)); }
            }
            let mut fx = promote(state, now);
            fx.extend(sync_wake_effect(state));
            fx
        }
        AvailabilityEvent::EnqueueRow { key, directory, now } => {
            if key.is_empty() || state.in_flight.contains_key(&key) { return Vec::new(); }
            if state.queue.iter().any(|(queued_key, _)| queued_key == &key) { return Vec::new(); }
            let entry = state.rows.entry(key.clone()).or_insert(RowAvailability::Unprobed);
            let prior = entry.prior();
            *entry = settled_of(prior);
            state.queue.push_back((key, directory));
            let mut fx = promote(state, now);
            fx.extend(sync_wake_effect(state));
            fx
        }
        AvailabilityEvent::Complete { tag, key, answer, now } => {
            let matches_flight = state.in_flight.get(&key).is_some_and(|flight| flight.tag == tag) && state.rows.contains_key(&key);
            if !matches_flight { return Vec::new(); }
            let last = state.in_flight.get(&key).map_or(KnownAvailability::Available, |flight| flight.last);
            state.in_flight.remove(&key);
            let next_row = match answer {
                ProbeAnswer::Available => RowAvailability::Available,
                ProbeAnswer::Missing => RowAvailability::Unavailable,
                ProbeAnswer::Inconclusive(kind) => RowAvailability::Inconclusive { kind, last },
            };
            state.rows.insert(key, next_row);
            let mut fx = promote(state, now);
            fx.extend(sync_wake_effect(state));
            fx
        }
        AvailabilityEvent::Tick { now } => {
            if state.in_flight.is_empty() { return Vec::new(); }
            let expired: Vec<String> = state.in_flight.iter().filter(|(_, flight)| now >= flight.deadline).map(|(key, _)| key.clone()).collect();
            if expired.is_empty() { return Vec::new(); }
            for key in expired {
                if let Some(flight) = state.in_flight.remove(&key) && state.rows.contains_key(&key) {
                    let row = RowAvailability::Inconclusive { kind: ProbeFailKind::Timeout, last: flight.last };
                    state.rows.insert(key, row);
                }
            }
            let mut fx = promote(state, now);
            fx.extend(sync_wake_effect(state));
            fx
        }
        AvailabilityEvent::Invalidate => {
            state.in_flight.clear(); state.queue.clear();
            for row in state.rows.values_mut() {
                if matches!(row, RowAvailability::Probing { .. }) { *row = settled_of(row.prior()); }
            }
            state.batch_epoch = state.batch_epoch.wrapping_add(1).max(1);
            sync_wake_effect(state)
        }
        AvailabilityEvent::SessionChanged => Vec::new(),
    }
}

fn promote(state: &mut AvailabilityState, now: f64) -> Vec<AvailabilityEffect> {
    let mut fx = Vec::new();
    while state.in_flight.len() < MAX_CONCURRENT_PROBES {
        let Some((key, directory)) = state.queue.pop_front() else { break; };
        if !state.rows.contains_key(&key) || state.in_flight.contains_key(&key) { continue; }
        let last = state.rows.get(&key).map_or(KnownAvailability::Available, RowAvailability::prior);
        state.next_attempt = state.next_attempt.wrapping_add(1).max(1);
        let row_attempt = state.next_attempt;
        let deadline = now + PROBE_LOGICAL_DEADLINE_SECS;
        let tag = ProbeTag { scope: state.scope.clone(), generation: state.generation, batch_epoch: state.batch_epoch, row_attempt };
        state.in_flight.insert(key.clone(), Flight { tag: tag.clone(), deadline, last });
        state.rows.insert(key.clone(), RowAvailability::Probing { attempt: row_attempt, last, deadline });
        fx.push(AvailabilityEffect::StartProbe { key, directory, tag });
    }
    fx
}

fn sync_wake_effect(state: &mut AvailabilityState) -> Vec<AvailabilityEffect> {
    let want = state.in_flight.values().map(|flight| flight.deadline).reduce(f64::min);
    if state.armed_deadline == want { return Vec::new(); }
    state.armed_deadline = want;
    match want {
        Some(due) => vec![AvailabilityEffect::WakeAt(due)],
        None => vec![AvailabilityEffect::CancelWake],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoundTarget { AllVisible, SingleRows }

pub(crate) enum ScopeCycle {
    Idle(RoundTarget),
    FetchingL { generation: u64, batch_epoch: u64, target: RoundTarget, deadline: f64 },
    ReadyL { generation: u64, batch_epoch: u64, l: String },
    LFailed,
    Fixture,
}

pub(crate) struct ScopeAvailability {
    pub(crate) machine: AvailabilityState, cycle: ScopeCycle, pending_single: Vec<(String, String)>,
    next_batch_epoch: u64, armed_wake_due: Option<f64>, pending_wake_cancel: bool,
}

impl Default for ScopeAvailability {
    fn default() -> Self {
        Self {
            machine: AvailabilityState::default(), cycle: ScopeCycle::Idle(RoundTarget::AllVisible),
            pending_single: Vec::new(), next_batch_epoch: 0, armed_wake_due: None, pending_wake_cancel: false,
        }
    }
}

impl ScopeAvailability {
    pub(crate) fn row_forces_closed(&self, key: &str) -> bool { self.machine.row_forces_closed(key) }
    pub(crate) fn row_settled(&self, key: &str) -> Option<bool> { self.machine.row_settled(key) }
    fn mint_batch_epoch(&mut self) -> u64 {
        self.next_batch_epoch = self.next_batch_epoch.wrapping_add(1).max(1);
        self.next_batch_epoch
    }
}

pub(crate) fn invalidate_scope_availability(sa: &mut ScopeAvailability) {
    drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));
    sa.machine.clear_rows(); sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible);
    sa.pending_single.clear(); sa.armed_wake_due = None; sa.pending_wake_cancel = true;
}

pub(crate) fn request_reconnect_round(sa: &mut ScopeAvailability) {
    drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));
    sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible); sa.armed_wake_due = None; sa.pending_wake_cancel = true;
}

/// Single newly added/restored row probe enqueue: zero slot bump, storage or `registry_mut`.
pub(crate) fn request_added_row(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, directory: &str) {
    if !host.registry_enabled() || !host.is_live() { return; }
    let key = directory_key(directory, host.host_platform());
    if key.is_empty() { return; }
    let reg = host.registry();
    let Some(ss) = reg.scopes.get(scope) else { return; };
    let mut sa = ss.availability.borrow_mut();
    if matches!(sa.cycle, ScopeCycle::Fixture) { return; }
    if !sa.pending_single.iter().any(|(k, _)| k == &key) { sa.pending_single.push((key, directory.to_owned())); }
    if matches!(sa.cycle, ScopeCycle::LFailed) { sa.cycle = ScopeCycle::Idle(RoundTarget::SingleRows); }
}

/// Shared DC-16 quick-new predicate: folder unavailable takes precedence over cached server health.
pub(crate) fn quick_new_disabled(host: &dyn WorkspaceRegistryHost, scope: &ServerScope, server: &ServerKey, dir_key: &str) -> bool {
    host.registry().is_unavailable(scope, dir_key) || host.server_unavailable_for_draft(server)
}

pub(crate) fn flush_probe_wake_cancels(host: &dyn WorkspaceRegistryHost, tx: &mut Tx) {
    let mut any_cancel = false;
    let reg = host.registry();
    for ss in reg.scopes.values() {
        let mut sa = ss.availability.borrow_mut();
        if sa.pending_wake_cancel { sa.pending_wake_cancel = false; any_cancel = true; }
    }
    if any_cancel { tx.cancel_wake(PROBE_WAKE_KEY); }
}

fn bump_registry_slot(host: &mut dyn WorkspaceRegistryHost) { let _ = host.registry_mut(); }

fn reset_scope_cycles(host: &mut dyn WorkspaceRegistryHost) { let reg = host.registry(); for ss in reg.scopes.values() { let mut sa = ss.availability.borrow_mut(); invalidate_scope_availability(&mut sa); } }

pub(crate) fn on_scope_leave(host: &mut dyn WorkspaceRegistryHost) {
    drop(host.drain_probe_completions());
    reset_scope_cycles(host);
    host.run_probe_work(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() });
}

pub(crate) fn on_mode_disabled_cleanup(host: &mut dyn WorkspaceRegistryHost) {
    drop(host.drain_probe_completions());
    reset_scope_cycles(host);
    host.run_probe_work(ProbeBatch { control: ProbeControl::Disabled, items: Vec::new() });
}

pub(crate) fn poll(host: &mut dyn WorkspaceRegistryHost, now: f64, tx: &mut Tx) -> bool {
    if !host.registry_enabled() || !host.is_live() { return false; }
    let scope = host.active_scope();
    let server = host.active_server();
    let platform = host.host_platform();
    let (generation, ready, is_fixture) = {
        let reg = host.registry();
        let Some(ss) = reg.scopes.get(&scope) else { return false; };
        let fixture = matches!(ss.availability.borrow().cycle, ScopeCycle::Fixture);
        (ss.generation, matches!(ss.phase, Phase::Ready(_)), fixture)
    };
    if is_fixture { return false; }
    if !ready {
        let needs_invalidate = {
            let reg = host.registry();
            let Some(ss) = reg.scopes.get(&scope) else { return false; };
            let sa = ss.availability.borrow();
            sa.machine.in_flight_count() > 0 || !matches!(sa.cycle, ScopeCycle::Idle(_) | ScopeCycle::Fixture)
        };
        if needs_invalidate {
            let (before, after) = {
                let reg = host.registry();
                let Some(ss) = reg.scopes.get(&scope) else { return false; };
                let before = visible_closed_flags(reg, &scope, platform, &ss.availability.borrow().machine);
                { let mut sa = ss.availability.borrow_mut(); invalidate_scope_availability(&mut sa); }
                let after = visible_closed_flags(reg, &scope, platform, &ss.availability.borrow().machine);
                (before, after)
            };
            if before != after { bump_registry_slot(host); }
            host.run_probe_work(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() });
        }
        return false;
    }
    let visible: Vec<(String, String)> = {
        let reg = host.registry();
        let Some(doc) = reg.get(&scope) else { return false; };
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut rows = Vec::new();
        for entry in doc.visible() {
            let key = directory_key(&entry.directory, platform);
            if key.is_empty() || !seen.insert(key.clone()) { continue; }
            rows.push((key, entry.directory.clone()));
        }
        rows
    };
    let visible_key_set: BTreeSet<String> = visible.iter().map(|(k, _)| k.clone()).collect();
    let drained = host.drain_probe_completions();
    let (wake_cmd, pixel_changed, host_batches) = {
        let reg = host.registry();
        let Some(scope_state) = reg.scopes.get(&scope) else { return false; };
        let mut sa = scope_state.availability.borrow_mut();
        if matches!(sa.cycle, ScopeCycle::Fixture) { return false; }
        sa.pending_single.retain(|(k, _)| visible_key_set.contains(k));
        let before_flags: Vec<bool> = visible.iter().map(|(key, _)| sa.machine.row_forces_closed(key)).collect();
        let mut fx: Vec<AvailabilityEffect> = Vec::new();
        let mut host_batches: Vec<ProbeBatch> = Vec::new();
        for completion in drained {
            match completion {
                ProbeCompletion::LResolved { scope: c_scope, generation: r_gen, batch_epoch, directories } => {
                    let cur_fetch = match &sa.cycle {
                        ScopeCycle::FetchingL { generation: g, batch_epoch: b, target, deadline } => Some((*g, *b, *target, *deadline)), _ => None,
                    };
                    if let Some((c_gen, cur_epoch, target, _deadline)) = cur_fetch && c_scope == scope && r_gen == generation && c_gen == generation && cur_epoch == batch_epoch {
                        let mut dirs = directories;
                        dirs.sort(); dirs.dedup(); dirs.retain(|d| !d.is_empty());
                        match dirs.into_iter().next() {
                            Some(l) => {
                                sa.cycle = ScopeCycle::ReadyL { generation, batch_epoch, l };
                                match target {
                                    RoundTarget::AllVisible => {
                                        sa.pending_single.clear();
                                        fx.extend(availability_step(&mut sa.machine, AvailabilityEvent::BeginRound { scope: scope.clone(), generation, batch_epoch, rows: visible.clone(), now }));
                                    }
                                    RoundTarget::SingleRows => {
                                        if sa.pending_single.is_empty() { sa.cycle = ScopeCycle::Idle(RoundTarget::SingleRows); }
                                    }
                                }
                            }
                            None => {
                                sa.cycle = ScopeCycle::LFailed;
                                sa.pending_single.clear();
                                if sa.machine.in_flight_count() > 0 {
                                    drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));
                                    host_batches.push(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() });
                                }
                            }
                        }
                    }
                }
                ProbeCompletion::Row { tag, key, answer } => {
                    if tag.scope == scope && tag.generation == generation && tag.batch_epoch == sa.machine.batch_epoch {
                        if matches!(answer, ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation)) {
                            drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));
                            sa.cycle = ScopeCycle::Idle(RoundTarget::AllVisible);
                            host_batches.push(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() });
                        } else if visible_key_set.contains(&key) {
                            fx.extend(availability_step(&mut sa.machine, AvailabilityEvent::Complete { tag, key, answer, now }));
                        }
                    }
                }
            }
        }
        if sa.machine.in_flight_count() > 0 {
            fx.extend(availability_step(&mut sa.machine, AvailabilityEvent::Tick { now }));
        }
        let fetch_exp = match &sa.cycle {
            ScopeCycle::FetchingL { generation: fg, deadline: fd, .. } => Some((*fg, *fd)), _ => None,
        };
        if let Some((fg, fd)) = fetch_exp && fg == generation && now >= fd {
            sa.cycle = ScopeCycle::LFailed;
            sa.pending_single.clear();
            host_batches.push(ProbeBatch { control: ProbeControl::CancelQueued, items: Vec::new() });
        }
        let idle_target = match &sa.cycle { ScopeCycle::Idle(target) => Some(*target), _ => None };
        if let Some(target) = idle_target && ready && ((matches!(target, RoundTarget::AllVisible) && !visible.is_empty()) || !sa.pending_single.is_empty()) {
            let fresh_epoch = sa.mint_batch_epoch();
            sa.cycle = ScopeCycle::FetchingL { generation, batch_epoch: fresh_epoch, target, deadline: now + PROBE_LOGICAL_DEADLINE_SECS };
            host_batches.push(ProbeBatch { control: ProbeControl::Enabled, items: vec![ProbeItem::FetchL { server: server.clone(), scope: scope.clone(), generation, batch_epoch: fresh_epoch }] });
        }
        let ready_info = match &sa.cycle {
            ScopeCycle::ReadyL { generation: rg, batch_epoch: rb, l } => Some((*rg, *rb, !l.is_empty())), _ => None,
        };
        if let Some((rg, rb, l_ok)) = ready_info && rg == generation && l_ok && !sa.pending_single.is_empty() {
            if sa.machine.batch_epoch != rb || sa.machine.generation != rg {
                sa.machine.sync_identity(&scope, rg, rb);
            }
            let flushed = std::mem::take(&mut sa.pending_single);
            for (key, directory) in flushed {
                fx.extend(availability_step(&mut sa.machine, AvailabilityEvent::EnqueueRow { key, directory, now }));
            }
        }
        let round_l: Option<String> = match &sa.cycle {
            ScopeCycle::ReadyL { l, .. } => if l.is_empty() { None } else { Some(l.clone()) }, _ => None,
        };
        let mut row_items: Vec<ProbeItem> = Vec::new();
        for effect in fx {
            match effect {
                AvailabilityEffect::StartProbe { key, directory, tag } => {
                    if let Some(l) = round_l.as_ref() {
                        row_items.push(ProbeItem::Row { server: server.clone(), l: l.clone(), tag, key, directory });
                    }
                }
                AvailabilityEffect::WakeAt(_) => {}
                AvailabilityEffect::CancelWake => {}
            }
        }
        let min_flight_due = sa.machine.in_flight.values().map(|flight| flight.deadline).reduce(f64::min);
        let fetch_l_due = match &sa.cycle { ScopeCycle::FetchingL { deadline, .. } => Some(*deadline), _ => None };
        let desired_wake = [min_flight_due, fetch_l_due].into_iter().flatten().reduce(f64::min);
        let wake_cmd = if sa.armed_wake_due == desired_wake { None } else { sa.armed_wake_due = desired_wake; Some(desired_wake) };
        let after_flags: Vec<bool> = visible.iter().map(|(key, _)| sa.machine.row_forces_closed(key)).collect();
        let pixel_changed = before_flags != after_flags;
        if !row_items.is_empty() {
            host_batches.push(ProbeBatch { control: ProbeControl::Enabled, items: row_items });
        }
        (wake_cmd, pixel_changed, host_batches)
    };
    if pixel_changed {
        let _ = host.registry_mut();
    }
    match wake_cmd {
        Some(Some(due)) => tx.wake_at_key(PROBE_WAKE_KEY, due),
        Some(None) => tx.cancel_wake(PROBE_WAKE_KEY),
        None => {}
    }
    for batch in host_batches { host.run_probe_work(batch); }
    pixel_changed
}

fn visible_closed_flags(reg: &State, scope: &ServerScope, platform: HostPlatform, machine: &AvailabilityState) -> Vec<bool> {
    let Some(doc) = reg.get(scope) else { return Vec::new(); };
    doc.visible().into_iter().filter_map(|entry| {
        let key = directory_key(&entry.directory, platform);
        if key.is_empty() { None } else { Some(machine.row_forces_closed(&key)) }
    }).collect()
}

/// Story fixture availability seed: only non-persistent in-memory fixture hosts may be seeded.
pub fn seed_availability_for_fixture(host: &mut dyn WorkspaceRegistryHost, scope: &ServerScope, rows: Vec<(String, RowAvailability)>) -> bool {
    if host.persists() || !host.registry().scopes.contains_key(scope) { return false; }
    let platform = host.host_platform();
    let before = {
        let reg = host.registry();
        let Some(ss) = reg.scopes.get(scope) else { return false; };
        visible_closed_flags(reg, scope, platform, &ss.availability.borrow().machine)
    };
    {
        let reg = host.registry();
        let Some(ss) = reg.scopes.get(scope) else { return false; };
        let mut sa = ss.availability.borrow_mut();
        drop(availability_step(&mut sa.machine, AvailabilityEvent::Invalidate));
        sa.cycle = ScopeCycle::Fixture;
        sa.pending_single.clear(); sa.armed_wake_due = None; sa.pending_wake_cancel = false;
        for (key, row) in rows {
            if !key.is_empty() { sa.machine.seed_row(key, row); }
        }
    }
    let after = {
        let reg = host.registry();
        let Some(ss) = reg.scopes.get(scope) else { return false; };
        visible_closed_flags(reg, scope, platform, &ss.availability.borrow().machine)
    };
    let changed = before != after;
    if changed { let _ = host.registry_mut(); }
    changed
}
