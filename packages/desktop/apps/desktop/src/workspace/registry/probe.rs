//! Adapter-only REG-10 directory availability probe transport: R-LOC fs-list requests over a
//! fixed K=4 native OS worker pool or 4 wasm32 lanes. Resolved `Server` handles and HTTP errors
//! stay inside this module and never cross the feature host trait.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};
use core::time::Duration;

use opencode_feature_workspace_registry::{
    AddOpenFetchCompletion, AddOpenFetchRequest, FetchedRows, ProbeAnswer, ProbeBatch,
    ProbeCompletion, ProbeControl, ProbeFailKind, ProbeItem, ProbeTag,
};
use opencode_kernel::{AppEnv, Slot};
use opencode_kit::client::Server;
use opencode_kit::model::SessionInfo;
use opencode_kit::servers::{ServerKey, ServerScope};
use opencode_kit::wire_error::{WireError, WireKind};

use crate::App;

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Condvar;
#[cfg(target_arch = "wasm32")]
use std::future::poll_fn;
#[cfg(target_arch = "wasm32")]
use std::task::{Poll, Waker};

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
const WORKER_STACK_BYTES: usize = 2 * 1024 * 1024;
#[cfg(all(not(debug_assertions), not(target_arch = "wasm32")))]
const WORKER_STACK_BYTES: usize = 1024 * 1024;

pub(super) static PROBE_POOL: Slot<ProbePoolSlot> = Slot::new();

pub(super) struct ProbePoolSlot { handle: RefCell<Option<PoolHandle>> }

impl Default for ProbePoolSlot {
    fn default() -> Self { Self { handle: RefCell::new(None) } }
}

fn decode_fs_list(bytes: &[u8]) -> Result<Option<usize>, String> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| "invalid json".to_owned())?;
    if value.get("data").is_some_and(serde_json::Value::is_array) {
        // Constant Some(1): valid fs.list envelope with a data array; an empty dir is Available.
        return Ok(Some(1));
    }
    Err("missing data array".to_owned())
}

fn decode_debug_location_dirs(bytes: &[u8]) -> Result<Vec<String>, String> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| "invalid json".to_owned())?;
    let arr = value.as_array().ok_or_else(|| "not array".to_owned())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(dir) = item.get("directory").and_then(serde_json::Value::as_str) && !dir.is_empty() {
            out.push(dir.to_owned());
        }
    }
    Ok(out)
}

fn build_fs_list_url(l: &str, directory: &str) -> String {
    format!(
        "/api/fs/list?location%5Bdirectory%5D={}&path={}",
        opencode_search::query::percent_encode(l),
        opencode_search::query::percent_encode(directory),
    )
}

// DC-07: ONLY 404 with tag == Some("FileNotFoundError") -> Missing. Everything else -> Inconclusive.
fn classify(result: Result<Option<usize>, WireError>) -> ProbeAnswer {
    let err = match result {
        Ok(Some(_)) => return ProbeAnswer::Available,
        Ok(None) => return ProbeAnswer::Inconclusive(ProbeFailKind::BadBody),
        Err(err) => err,
    };
    // Inspect and drop only fieldless kind facts; never retain or print err.path/message.
    match err.kind {
        WireKind::Status { status: 404, tag, .. } if tag.as_deref() == Some("FileNotFoundError") => ProbeAnswer::Missing,
        WireKind::TimedOut => ProbeAnswer::Inconclusive(ProbeFailKind::Timeout),
        WireKind::Status { status: 401, .. } => ProbeAnswer::Inconclusive(ProbeFailKind::Auth),
        WireKind::Status { status: 403, .. } => ProbeAnswer::Inconclusive(ProbeFailKind::Forbidden),
        WireKind::Status { status, .. } if (500..600).contains(&status) => ProbeAnswer::Inconclusive(ProbeFailKind::ServerError),
        WireKind::Unreachable(_) | WireKind::Dropped(_) | WireKind::Tls(_) => ProbeAnswer::Inconclusive(ProbeFailKind::Transport),
        WireKind::NotOpenCode { .. } | WireKind::Shape(_) => ProbeAnswer::Inconclusive(ProbeFailKind::BadBody),
        WireKind::Redirected { .. } | WireKind::Status { .. } | WireKind::TooLarge { .. } | WireKind::PartialOutput { .. } | WireKind::Other(_) => ProbeAnswer::Inconclusive(ProbeFailKind::Other),
    }
}

fn is_location_not_found(err: &WireError) -> bool {
    match &err.kind {
        WireKind::Status { status: 404, tag, .. } => tag.as_deref() == Some("LocationNotFoundError"),
        _ => false,
    }
}

fn is_stale_l(stale_l: &Arc<Mutex<Option<(ServerScope, String)>>>, scope: &ServerScope, l: &str) -> bool {
    let stale = { let guard = stale_l.lock().unwrap_or_else(PoisonError::into_inner); guard.clone() };
    stale.as_ref().is_some_and(|(s, v)| s == scope && v.as_str() == l)
}

fn mark_stale_l(stale_l: &Arc<Mutex<Option<(ServerScope, String)>>>, scope: &ServerScope, l: &str) {
    let mut guard = stale_l.lock().unwrap_or_else(PoisonError::into_inner);
    *guard = Some((scope.clone(), l.to_owned()));
}

fn clear_stale_l(stale_l: &Arc<Mutex<Option<(ServerScope, String)>>>) {
    let mut guard = stale_l.lock().unwrap_or_else(PoisonError::into_inner);
    *guard = None;
}

fn row_outcome_with_l_tracking(
    scope: &ServerScope,
    l: &str,
    result: Result<Option<usize>, WireError>,
    stale_l: &Arc<Mutex<Option<(ServerScope, String)>>>,
) -> ProbeAnswer {
    let bad_l = match result { Err(ref err) => is_location_not_found(err), Ok(_) => false };
    if bad_l { mark_stale_l(stale_l, scope, l); return ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation); }
    classify(result)
}

fn push_and_wake<T>(done: &Arc<Mutex<Vec<T>>>, waker: &Option<rune::Waker>, completion: T) {
    {
        let mut q = done.lock().unwrap_or_else(PoisonError::into_inner);
        q.push(completion);
    }
    if let Some(w) = waker { w(); }
}

struct ReplyGuard<T> {
    done: Arc<Mutex<Vec<T>>>,
    waker: Option<rune::Waker>,
    fallback: Option<T>,
}

impl<T> ReplyGuard<T> {
    fn finish(mut self, completion: T) {
        push_and_wake(&self.done, &self.waker, completion);
        self.fallback = None;
    }
}

impl<T> Drop for ReplyGuard<T> {
    fn drop(&mut self) {
        if let Some(fallback) = self.fallback.take() {
            push_and_wake(&self.done, &self.waker, fallback);
        }
    }
}

fn fallback_for_item(item: &ProbeItem) -> ProbeCompletion {
    match item {
        ProbeItem::FetchL { scope, generation, batch_epoch, .. } => ProbeCompletion::LResolved { scope: scope.clone(), generation: *generation, batch_epoch: *batch_epoch, directories: Vec::new() },
        ProbeItem::Row { tag, key, .. } => ProbeCompletion::Row { tag: tag.clone(), key: key.clone(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::Other) },
    }
}

fn probe_client(app: &App, server_key: &ServerKey) -> Option<opencode_kit::client::Server> {
    if !app.live() { return None; }
    if crate::servers::runtime::signed_out(server_key) { return None; }
    if crate::servers::runtime::same_peer_key(server_key, crate::servers::runtime::active(app))
        && let Some(server) = app.live_server_cloned()
    {
        return Some(server);
    }
    if let Some(own) = crate::servers::runtime::own_server() {
        if server_key.is_sidecar() || own.base.trim_end_matches('/') == server_key.as_str().trim_end_matches('/') {
            return Some(own);
        }
    }
    let entries = crate::servers::registry::list(app);
    let matched = entries
        .iter()
        .find(|entry| entry.key() == *server_key)
        .or_else(|| entries.iter().find(|entry| crate::servers::runtime::same_peer_key(&entry.key(), server_key)));
    let entry = matched?;
    if crate::servers::runtime::signed_out(&entry.key()) { return None; }
    crate::servers::registry::server_for(&entry.conn)
}

enum JobKind { FetchL { scope: ServerScope, generation: u64, batch_epoch: u64 }, Row { l: String, tag: ProbeTag, key: String, directory: String } }

struct JobSpec { server: Server, kind: JobKind, queue_epoch: u64, fallback: ProbeCompletion }

enum RawSessionResult { Rows(Vec<SessionInfo>), Failed }
struct RawSessionFetch { attempt: u64, server: ServerKey, scope: ServerScope, generation: u64, dir_key: String, result: RawSessionResult }
struct SessionJob { server: Server, queue_epoch: u64, request: AddOpenFetchRequest, fallback: RawSessionFetch }
enum QueuedJob { Probe(JobSpec), Session(SessionJob) }

impl QueuedJob {
    fn queue_epoch(&self) -> u64 { match self { Self::Probe(job) => job.queue_epoch, Self::Session(job) => job.queue_epoch } }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PoolStatus { Running, Closed, Failed }

#[cfg(not(target_arch = "wasm32"))]
struct NativeQueueState { status: PoolStatus, enabled: bool, epoch: u64, queue: VecDeque<QueuedJob> }

#[cfg(not(target_arch = "wasm32"))]
struct PoolShared { state: Mutex<NativeQueueState>, cv: Condvar, done: Arc<Mutex<Vec<ProbeCompletion>>>, done_sessions: Arc<Mutex<Vec<RawSessionFetch>>>, stale_l: Arc<Mutex<Option<(ServerScope, String)>>>, waker: Option<rune::Waker> }

#[cfg(not(target_arch = "wasm32"))]
struct PoolHandle { shared: Arc<PoolShared> }

#[cfg(target_arch = "wasm32")]
struct WasmQueue { closed: bool, enabled: bool, epoch: u64, queue: VecDeque<QueuedJob>, wakers: [Option<Waker>; 4] }

#[cfg(target_arch = "wasm32")]
struct PoolShared { state: Mutex<WasmQueue>, done: Arc<Mutex<Vec<ProbeCompletion>>>, done_sessions: Arc<Mutex<Vec<RawSessionFetch>>>, stale_l: Arc<Mutex<Option<(ServerScope, String)>>>, waker: Option<rune::Waker> }

#[cfg(target_arch = "wasm32")]
struct PoolHandle { shared: Arc<PoolShared> }

#[cfg(not(target_arch = "wasm32"))]
fn execute_native_job(job: QueuedJob, done: Arc<Mutex<Vec<ProbeCompletion>>>, done_sessions: Arc<Mutex<Vec<RawSessionFetch>>>, waker: Option<rune::Waker>, stale_l: Arc<Mutex<Option<(ServerScope, String)>>>) {
    match job {
        QueuedJob::Probe(JobSpec { server, kind, fallback, .. }) => {
            let guard = ReplyGuard { done, waker, fallback: Some(fallback) };
            match kind {
                JobKind::FetchL { scope, generation, batch_epoch } => {
                    let res = opencode_kit::async_task::block_on_fast(server.get_json_within_with("/api/debug/location", Duration::from_secs(10), decode_debug_location_dirs));
                    let mut directories = match res { Ok(dirs) => dirs, Err(_) => Vec::new() };
                    directories.sort(); directories.dedup(); directories.retain(|d| !d.is_empty());
                    if !directories.is_empty() { clear_stale_l(&stale_l); }
                    guard.finish(ProbeCompletion::LResolved { scope, generation, batch_epoch, directories });
                }
                JobKind::Row { l, tag, key, directory } => {
                    if l.is_empty() {
                        guard.finish(ProbeCompletion::Row { tag, key, answer: ProbeAnswer::Inconclusive(ProbeFailKind::Other) });
                        return;
                    }
                    if is_stale_l(&stale_l, &tag.scope, &l) {
                        guard.finish(ProbeCompletion::Row { tag, key, answer: ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation) });
                        return;
                    }
                    let url = build_fs_list_url(&l, &directory);
                    let res = opencode_kit::async_task::block_on_fast(server.get_json_within_with(&url, Duration::from_secs(10), decode_fs_list));
                    let answer = row_outcome_with_l_tracking(&tag.scope, &l, res, &stale_l);
                    guard.finish(ProbeCompletion::Row { tag, key, answer });
                }
            }
        }
        QueuedJob::Session(SessionJob { server, request, fallback, .. }) => {
            let guard = ReplyGuard { done: done_sessions, waker, fallback: Some(fallback) };
            let AddOpenFetchRequest { attempt, server: server_key, scope, generation, dir_key, query_directory } = request;
            let url = format!("/api/session?directory={}&parentID=null&archived=false&order=desc&limit=50", opencode_search::query::percent_encode(&query_directory));
            let result = match opencode_kit::async_task::block_on_fast(server.get_json_within_with(&url, Duration::from_secs(8), SessionInfo::parse_sessions_bytes)) {
                Ok(rows) => RawSessionResult::Rows(rows),
                Err(_) => RawSessionResult::Failed,
            };
            guard.finish(RawSessionFetch { attempt, server: server_key, scope, generation, dir_key, result });
        }
    }
}

#[cfg(target_arch = "wasm32")]
async fn execute_wasm_job(job: QueuedJob, done: Arc<Mutex<Vec<ProbeCompletion>>>, done_sessions: Arc<Mutex<Vec<RawSessionFetch>>>, waker: Option<rune::Waker>, stale_l: Arc<Mutex<Option<(ServerScope, String)>>>) {
    match job {
        QueuedJob::Probe(JobSpec { server, kind, fallback, .. }) => {
            let guard = ReplyGuard { done, waker, fallback: Some(fallback) };
            match kind {
                JobKind::FetchL { scope, generation, batch_epoch } => {
                    let res = server.get_json_within_with("/api/debug/location", Duration::from_secs(10), decode_debug_location_dirs).await;
                    let mut directories = match res { Ok(dirs) => dirs, Err(_) => Vec::new() };
                    directories.sort(); directories.dedup(); directories.retain(|d| !d.is_empty());
                    if !directories.is_empty() { clear_stale_l(&stale_l); }
                    guard.finish(ProbeCompletion::LResolved { scope, generation, batch_epoch, directories });
                }
                JobKind::Row { l, tag, key, directory } => {
                    if l.is_empty() {
                        guard.finish(ProbeCompletion::Row { tag, key, answer: ProbeAnswer::Inconclusive(ProbeFailKind::Other) });
                        return;
                    }
                    if is_stale_l(&stale_l, &tag.scope, &l) {
                        guard.finish(ProbeCompletion::Row { tag, key, answer: ProbeAnswer::Inconclusive(ProbeFailKind::StaleLocation) });
                        return;
                    }
                    let url = build_fs_list_url(&l, &directory);
                    let res = server.get_json_within_with(&url, Duration::from_secs(10), decode_fs_list).await;
                    let answer = row_outcome_with_l_tracking(&tag.scope, &l, res, &stale_l);
                    guard.finish(ProbeCompletion::Row { tag, key, answer });
                }
            }
        }
        QueuedJob::Session(SessionJob { server, request, fallback, .. }) => {
            let guard = ReplyGuard { done: done_sessions, waker, fallback: Some(fallback) };
            let AddOpenFetchRequest { attempt, server: server_key, scope, generation, dir_key, query_directory } = request;
            let url = format!("/api/session?directory={}&parentID=null&archived=false&order=desc&limit=50", opencode_search::query::percent_encode(&query_directory));
            let result = match server.get_json_within_with(&url, Duration::from_secs(8), SessionInfo::parse_sessions_bytes).await {
                Ok(rows) => RawSessionResult::Rows(rows),
                Err(_) => RawSessionResult::Failed,
            };
            guard.finish(RawSessionFetch { attempt, server: server_key, scope, generation, dir_key, result });
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn wake_pool(sh: &PoolShared) { sh.cv.notify_all(); }

#[cfg(target_arch = "wasm32")]
fn wake_pool(sh: &PoolShared) {
    let wakers = {
        let mut q = sh.state.lock().unwrap_or_else(PoisonError::into_inner);
        [q.wakers[0].take(), q.wakers[1].take(), q.wakers[2].take(), q.wakers[3].take()]
    };
    for w in wakers.into_iter().flatten() { w.wake(); }
}

#[cfg(not(target_arch = "wasm32"))]
fn ensure_pool_started(app: &App, slot: &ProbePoolSlot) {
    let existing = slot.handle.borrow().as_ref().map(|h| Arc::clone(&h.shared));
    if existing.is_some() { return; }
    let shared = Arc::new(PoolShared {
        state: Mutex::new(NativeQueueState { status: PoolStatus::Running, enabled: true, epoch: 0, queue: VecDeque::new() }),
        cv: Condvar::new(),
        done: Arc::new(Mutex::new(Vec::new())),
        done_sessions: Arc::new(Mutex::new(Vec::new())),
        stale_l: Arc::new(Mutex::new(None)),
        waker: app.waker(),
    });
    { let mut handle = slot.handle.borrow_mut(); *handle = Some(PoolHandle { shared: Arc::clone(&shared) }); }
    for i in 0..4usize {
        let worker = Arc::clone(&shared);
        let spawn_sh = Arc::clone(&shared);
        let spawned = std::thread::Builder::new()
            .name(format!("wsreg-probe-{i}"))
            .stack_size(WORKER_STACK_BYTES)
            .spawn(move || native_worker_loop(worker));
        if let Err(e) = spawned {
            eprintln!("opencode-rune: probe worker thread spawn failed: {e}");
            { let mut state = spawn_sh.state.lock().unwrap_or_else(PoisonError::into_inner); state.status = PoolStatus::Failed; }
            spawn_sh.cv.notify_all();
            break;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_worker_loop(shared: Arc<PoolShared>) {
    loop {
        let mut dropped_sessions: Vec<RawSessionFetch> = Vec::new();
        let next_job = {
            let mut g = shared.state.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if g.status != PoolStatus::Running { break None; }
                let popped = if g.enabled { g.queue.pop_front() } else { None };
                match popped {
                    Some(job) if job.queue_epoch() == g.epoch => break Some(job),
                    Some(job) => {
                        if let QueuedJob::Session(session) = job {
                            dropped_sessions.push(session.fallback);
                        }
                        continue;
                    }
                    None => g = shared.cv.wait(g).unwrap_or_else(PoisonError::into_inner),
                }
            }
        };
        for fallback in dropped_sessions {
            push_and_wake(&shared.done_sessions, &shared.waker, fallback);
        }
        let Some(job) = next_job else { return; };
        let _job_panic_guard = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            execute_native_job(job, Arc::clone(&shared.done), Arc::clone(&shared.done_sessions), shared.waker.clone(), Arc::clone(&shared.stale_l));
        }));
    }
}

#[cfg(target_arch = "wasm32")]
fn ensure_pool_started(app: &App, slot: &ProbePoolSlot) {
    let existing = slot.handle.borrow().as_ref().map(|h| Arc::clone(&h.shared));
    if existing.is_some() { return; }
    let shared = Arc::new(PoolShared {
        state: Mutex::new(WasmQueue { closed: false, enabled: true, epoch: 0, queue: VecDeque::new(), wakers: std::array::from_fn(|_| None) }),
        done: Arc::new(Mutex::new(Vec::new())),
        done_sessions: Arc::new(Mutex::new(Vec::new())),
        stale_l: Arc::new(Mutex::new(None)),
        waker: app.waker(),
    });
    { let mut handle = slot.handle.borrow_mut(); *handle = Some(PoolHandle { shared: Arc::clone(&shared) }); }
    for i in 0..4usize {
        wasm_bindgen_futures::spawn_local(lane_loop(Arc::clone(&shared), i));
    }
}

#[cfg(target_arch = "wasm32")]
async fn lane_loop(sh: Arc<PoolShared>, idx: usize) {
    loop {
        let next = poll_fn(|cx| {
            let mut dropped_sessions: Vec<RawSessionFetch> = Vec::new();
            let outcome = {
                let mut q = sh.state.lock().unwrap_or_else(PoisonError::into_inner);
                if q.closed {
                    None
                } else {
                    loop {
                        let item = q.queue.pop_front();
                        match item {
                            Some(job) if q.enabled && job.queue_epoch() == q.epoch => {
                                q.wakers[idx] = None;
                                break Some(Some(job));
                            }
                            Some(job) => {
                                if let QueuedJob::Session(session) = job {
                                    dropped_sessions.push(session.fallback);
                                }
                                continue;
                            }
                            None => {
                                q.wakers[idx] = Some(cx.waker().clone());
                                break Some(None);
                            }
                        }
                    }
                }
            };
            for fallback in dropped_sessions {
                push_and_wake(&sh.done_sessions, &sh.waker, fallback);
            }
            match outcome {
                Some(Some(job)) => Poll::Ready(Some(job)),
                Some(None) => Poll::Pending,
                None => Poll::Ready(None),
            }
        })
        .await;
        let Some(job) = next else { break; };
        execute_wasm_job(job, Arc::clone(&sh.done), Arc::clone(&sh.done_sessions), sh.waker.clone(), Arc::clone(&sh.stale_l)).await;
    }
}

fn clear_session_done(sh: &PoolShared) {
    { let mut q = sh.done_sessions.lock().unwrap_or_else(PoisonError::into_inner); q.clear(); }
}

pub(super) fn run_work(app: &App, batch: ProbeBatch) {
    if !app.live() { return; }
    let slot = app.kernel.slots.untracked(&PROBE_POOL);
    match batch.control {
        ProbeControl::Disabled => {
            if let Some(sh) = slot.handle.borrow().as_ref().map(|h| Arc::clone(&h.shared)) {
                { let mut state = sh.state.lock().unwrap_or_else(PoisonError::into_inner); state.enabled = false; state.epoch = state.epoch.wrapping_add(1); state.queue.clear(); if state.queue.capacity() > 64 { state.queue.shrink_to(16); } }
                clear_stale_l(&sh.stale_l);
                clear_session_done(&sh);
                wake_pool(&sh);
            }
        }
        ProbeControl::CancelQueued => {
            if let Some(sh) = slot.handle.borrow().as_ref().map(|h| Arc::clone(&h.shared)) {
                {
                    let mut state = sh.state.lock().unwrap_or_else(PoisonError::into_inner);
                    state.epoch = state.epoch.wrapping_add(1);
                    let epoch = state.epoch;
                    state.queue.retain_mut(|job| match job {
                        QueuedJob::Probe(_) => false,
                        QueuedJob::Session(session) => {
                            session.queue_epoch = epoch;
                            true
                        }
                    });
                    if state.queue.capacity() > 64 { state.queue.shrink_to(16); }
                }
                clear_stale_l(&sh.stale_l);
                wake_pool(&sh);
            }
        }
        ProbeControl::Enabled => {
            if batch.items.is_empty() { return; }
            ensure_pool_started(app, slot);
            let shared = slot.handle.borrow().as_ref().map(|h| Arc::clone(&h.shared));
            let Some(sh) = shared else { return; };
            let accepting = {
                let mut state = sh.state.lock().unwrap_or_else(PoisonError::into_inner);
                state.enabled = true;
                #[cfg(not(target_arch = "wasm32"))]
                { state.status == PoolStatus::Running }
                #[cfg(target_arch = "wasm32")]
                { !state.closed }
            };
            if !accepting {
                for item in &batch.items { push_and_wake(&sh.done, &sh.waker, fallback_for_item(item)); }
                return;
            }
            let epoch = { let state = sh.state.lock().unwrap_or_else(PoisonError::into_inner); state.epoch };
            let mut jobs: Vec<QueuedJob> = Vec::new();
            for item in batch.items {
                match item {
                    ProbeItem::FetchL { server: server_key, scope, generation, batch_epoch } => {
                        clear_stale_l(&sh.stale_l);
                        let fallback = ProbeCompletion::LResolved { scope: scope.clone(), generation, batch_epoch, directories: Vec::new() };
                        if let Some(server) = probe_client(app, &server_key) {
                            jobs.push(QueuedJob::Probe(JobSpec { server, kind: JobKind::FetchL { scope, generation, batch_epoch }, queue_epoch: epoch, fallback }));
                        } else {
                            push_and_wake(&sh.done, &sh.waker, fallback);
                        }
                    }
                    ProbeItem::Row { server: server_key, l, tag, key, directory } => {
                        if l.is_empty() {
                            push_and_wake(&sh.done, &sh.waker, ProbeCompletion::Row { tag, key, answer: ProbeAnswer::Inconclusive(ProbeFailKind::Transport) });
                            continue;
                        }
                        let fallback = ProbeCompletion::Row { tag: tag.clone(), key: key.clone(), answer: ProbeAnswer::Inconclusive(ProbeFailKind::Transport) };
                        if let Some(server) = probe_client(app, &server_key) {
                            jobs.push(QueuedJob::Probe(JobSpec { server, kind: JobKind::Row { l, tag, key, directory }, queue_epoch: epoch, fallback }));
                        } else {
                            push_and_wake(&sh.done, &sh.waker, fallback);
                        }
                    }
                }
            }
            if !jobs.is_empty() {
                { let mut state = sh.state.lock().unwrap_or_else(PoisonError::into_inner); for job in jobs { state.queue.push_back(job); } }
                wake_pool(&sh);
            }
        }
    }
}

pub(super) fn drain_done(app: &App) -> Vec<ProbeCompletion> {
    let shared = app.kernel.slots.untracked(&PROBE_POOL).handle.borrow().as_ref().map(|h| Arc::clone(&h.shared));
    let Some(sh) = shared else { return Vec::new(); };
    { let mut q = sh.done.lock().unwrap_or_else(PoisonError::into_inner); std::mem::take(&mut *q) }
}

pub(super) fn request_session_list(app: &App, request: AddOpenFetchRequest) {
    if !app.live() { return; }
    let slot = app.kernel.slots.untracked(&PROBE_POOL);
    ensure_pool_started(app, slot);
    let shared = slot.handle.borrow().as_ref().map(|h| Arc::clone(&h.shared));
    let Some(sh) = shared else { return; };
    let fallback = RawSessionFetch { attempt: request.attempt, server: request.server.clone(), scope: request.scope.clone(), generation: request.generation, dir_key: request.dir_key.clone(), result: RawSessionResult::Failed };
    let (accepting, epoch) = {
        let mut state = sh.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.enabled = true;
        #[cfg(not(target_arch = "wasm32"))]
        { (state.status == PoolStatus::Running, state.epoch) }
        #[cfg(target_arch = "wasm32")]
        { (!state.closed, state.epoch) }
    };
    match probe_client(app, &request.server) {
        Some(server) if accepting => {
            let job = SessionJob { server, queue_epoch: epoch, request, fallback };
            { let mut state = sh.state.lock().unwrap_or_else(PoisonError::into_inner); state.queue.push_back(QueuedJob::Session(job)); }
            wake_pool(&sh);
        }
        _ => push_and_wake(&sh.done_sessions, &sh.waker, fallback),
    }
}

pub(super) fn drain_session_lists(app: &App) -> Vec<AddOpenFetchCompletion> {
    let shared = app.kernel.slots.untracked(&PROBE_POOL).handle.borrow().as_ref().map(|h| Arc::clone(&h.shared));
    let Some(sh) = shared else { return Vec::new(); };
    let raws = { let mut q = sh.done_sessions.lock().unwrap_or_else(PoisonError::into_inner); std::mem::take(&mut *q) };
    if raws.is_empty() { return Vec::new(); }
    let marks = app.marks_snapshot();
    let recent = rune::Tracked::untracked(&app.recent_page);
    raws.into_iter().map(|raw| {
        let rows = match raw.result {
            RawSessionResult::Rows(infos) => FetchedRows::Rows(infos.iter().map(|info| super::registry_session(app, &raw.server, info, &marks, &recent)).collect()),
            RawSessionResult::Failed => FetchedRows::Failed,
        };
        AddOpenFetchCompletion { attempt: raw.attempt, scope: raw.scope, generation: raw.generation, dir_key: raw.dir_key, rows }
    }).collect()
}

pub(super) fn close_window(app: &mut App) {
    let shared = app.kernel.slots.untracked(&PROBE_POOL).handle.borrow().as_ref().map(|h| Arc::clone(&h.shared));
    if let Some(sh) = shared {
        #[cfg(not(target_arch = "wasm32"))]
        {
            { let mut state = sh.state.lock().unwrap_or_else(PoisonError::into_inner); state.status = PoolStatus::Closed; state.enabled = false; state.epoch = state.epoch.wrapping_add(1); state.queue.clear(); if state.queue.capacity() > 64 { state.queue.shrink_to(16); } }
            sh.cv.notify_all();
        }
        #[cfg(target_arch = "wasm32")]
        {
            let wakers = {
                let mut q = sh.state.lock().unwrap_or_else(PoisonError::into_inner);
                q.closed = true; q.enabled = false; q.epoch = q.epoch.wrapping_add(1); q.queue.clear();
                if q.queue.capacity() > 64 { q.queue.shrink_to(16); }
                [q.wakers[0].take(), q.wakers[1].take(), q.wakers[2].take(), q.wakers[3].take()]
            };
            for w in wakers.into_iter().flatten() { w.wake(); }
        }
        clear_session_done(&sh);
        clear_stale_l(&sh.stale_l);
    }
    opencode_feature_workspace_registry::dispose(app);
}
