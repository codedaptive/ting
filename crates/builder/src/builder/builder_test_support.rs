//! Test support for the builder unit tests: temp repositories (indexed or not), a recorder with event-driven waits,
//! a service on fast timings with its sends and job lines recorded, `settle` (waits until a root's watch-sync jobs
//! have ended and nothing is pending), and a stand-in for another live process.

use std::collections::HashMap;
use std::path::Path;
use std::process::{Child, Command};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::test_service::TestService;
use super::{BuilderService, BuilderServiceOptions, BuilderTimings, BuilderToServer};
use ::host_lock::writer::writer_pid_path;
use ::store::location::database_path;
use ::store::Store;
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;
use ::index::index_repo;
use crate::BuilderQueue;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use crate::SystemClock;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;
use ::watch_sync::WatchSyncOptions;
use ::search::search::corpus::SearchReader;

/// The hold key of `root` (as written, not resolved) in the default folder.
pub(super) fn default_key(root: impl AsRef<str>) -> HoldKey {
    HoldKey { root: root.as_ref().to_string(), folder: None }
}

/// Hang guard for coordination waits.
pub(super) const LIMIT: Duration = Duration::from_secs(10);
/// Hang guard for real work under load, such as a queued open, cold build, or catch-up.
pub(super) const LONG: Duration = Duration::from_secs(60);
/// Hang guard far above load for a real job's event: the event stays the wait; the bound turns a stuck wait into
/// a failure.
pub(super) const HANG: Duration = Duration::from_secs(600);

/// How often the settle wait rechecks the root's pending files, which change without a job line: the poll period.
pub(super) const RECHECK: Duration = Duration::from_millis(20);

/// Items a service hands out, which a test waits on.
pub(super) struct Recorder<T> {
    items: Mutex<Vec<T>>,
    added: Condvar,
}

impl<T: Clone> Recorder<T> {
    pub(super) fn new() -> Arc<Recorder<T>> {
        Arc::new(Recorder { items: Mutex::new(Vec::new()), added: Condvar::new() })
    }

    pub(super) fn push(&self, item: T) {
        self.items.lock().unwrap().push(item);
        self.added.notify_all();
    }

    pub(super) fn all(&self) -> Vec<T> {
        self.items.lock().unwrap().clone()
    }

    pub(super) fn wait_for_within(&self, bound: Duration, check: impl Fn(&[T]) -> bool) -> bool {
        let deadline = Instant::now() + bound;
        let mut items = self.items.lock().unwrap();
        while !check(&items) {
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            items = self.added.wait_timeout(items, deadline - now).unwrap().0;
        }
        true
    }

    /// Waits on the event until `check` holds for the items so far, with `HANG` only to fail a stuck real job's wait.
    pub(super) fn wait_until(&self, check: impl Fn(&[T]) -> bool) {
        self.wait_until_within(HANG, check);
    }

    /// Waits until `check` holds, panicking with the hang guard and `bound` if the event never arrives in time.
    pub(super) fn wait_until_within(&self, bound: Duration, check: impl Fn(&[T]) -> bool) {
        assert!(self.wait_for_within(bound, check), "hang guard: job event did not arrive within {bound:?}");
    }
}

/// Production `caught_up` waits on the service's condvar with no deadline by design; tests bound it here so a
/// stuck catch-up fails instead of hanging the gate.
pub(super) fn caught_up_or_hang(shared: &Arc<ServiceShared>, root: &str) {
    let shared = Arc::clone(shared);
    let root = root.to_owned();
    finish_or_hang(HANG, &format!("caught_up for {root}"), move || super::caught_up::caught_up(&shared, &root, None));
}

/// Waits until every `watch-sync` job that started has ended and `root` has nothing pending, so no sync of the
/// fixture's own events is in flight when the test sets its gate and edits.
pub(super) fn settle(service: &BuilderService, jobs: &Recorder<String>, root: &Path) {
    let deadline = Instant::now() + HANG;
    loop {
        let lines = jobs.all();
        let count = |what: &str| lines.iter().filter(|line| line.contains(what)).count();
        if count(" job start watch-sync ") == count(" job end watch-sync ")
            && service.freshness(root).unwrap().pending_files.is_empty()
        {
            return;
        }
        assert!(Instant::now() < deadline, "hang guard: the root's watch-sync jobs settle within {HANG:?}");
        jobs.wait_for_within(RECHECK, |now| now.len() > lines.len());
    }
}

/// Runs `work` with a hang guard, re-raising its panic or failing if it does not finish within `bound`.
pub(super) fn finish_or_hang(bound: Duration, what: &str, work: impl FnOnce() + Send + 'static) {
    let (done, finished) = mpsc::channel();
    let worker = thread::spawn(move || {
        work();
        done.send(()).unwrap();
    });
    match finished.recv_timeout(bound) {
        Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {
            if let Err(panic) = worker.join() {
                std::panic::resume_unwind(panic);
            }
        }
        Err(mpsc::RecvTimeoutError::Timeout) => panic!("hang guard: {what} did not finish within {bound:?}"),
    }
}

/// A service's options with fast retry and poll periods, hang guards for open and recovery, and the production
/// store busy timeout. The fixed watch policy is on with 50 ms debounce; sends, job lines and diagnostics are recorded.
/// The home is a temporary directory of its own, so no test judges roots against the real home.
pub(super) struct Recorded {
    pub(super) options: BuilderServiceOptions,
    pub(super) sent: Arc<Recorder<BuilderToServer>>,
    pub(super) jobs: Arc<Recorder<String>>,
    pub(super) logs: Arc<Recorder<String>>,
}

pub(super) fn recorded(name: &str, open_wait: Duration) -> Recorded {
    let (sent, jobs, logs) = (Recorder::new(), Recorder::new(), Recorder::new());
    let (to_sent, to_jobs, to_logs) = (sent.clone(), jobs.clone(), logs.clone());
    let watch_options = Arc::new(|| {
        let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
        let watch = WatchOptions { debounce: Duration::from_millis(50), probe, ..WatchOptions::default() };
        WatchSyncOptions { watch, ..WatchSyncOptions::default() }
    });
    let state = temp_dir(&format!("{name}-state"));
    let home = temp_dir(&format!("{name}-home"));
    let options = BuilderServiceOptions {
        state_dir: state.to_path_buf(),
        home: Some(home.to_path_buf()),
        send: Arc::new(move |message: &BuilderToServer| to_sent.push(message.clone())),
        job_log: Arc::new(move |line: &str| to_jobs.push(line.to_string())),
        log: Arc::new(move |line: &str| {
            let _keep = (&state, &home);
            to_logs.push(line.to_string());
        }),
        fault_log: Arc::new(::host_lock::fault_log::RecordingFaultLog::default()),
        watch_options,
        env: Arc::new(|name: &str| std::env::var(name).ok()),
        timing: BuilderTimings {
            open_wait,
            recover_wait: LONG,
            own_retry: Duration::from_millis(50),
            poll: Duration::from_millis(20),
            ..BuilderTimings::default()
        },
        clock: Arc::new(SystemClock),
        housekeeping: None,
        worker: None,
        reservations: Arc::new(super::UnboundedReservations::default()),
    };
    Recorded { options, sent, jobs, logs }
}

/// A started service on `recorded`'s options.
pub(super) fn service(name: &str) -> (TestService, Recorded) {
    service_with(name, |_| {})
}

/// `service` with its options changed by `edit` first.
pub(super) fn service_with(name: &str, edit: impl FnOnce(&mut BuilderServiceOptions)) -> (TestService, Recorded) {
    let mut recorded = recorded(name, LONG);
    edit(&mut recorded.options);
    (TestService(BuilderService::start(recorded.options.clone()).unwrap()), recorded)
}

/// Watch options with the policy on and a 10 ms debounce, so the five contention retries before a degrade take
/// about 310 ms.
pub(super) fn fast_watch(options: &mut BuilderServiceOptions) {
    options.watch_options = Arc::new(|| {
        let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
        let watch = WatchOptions { debounce: Duration::from_millis(10), probe, ..WatchOptions::default() };
        WatchSyncOptions { watch, ..WatchSyncOptions::default() }
    });
}

/// Fast watch options whose re-arm cooldown reads the supplied clock, independently of live event delivery.
pub(super) fn fast_watch_with_rearm_clock(options: &mut BuilderServiceOptions, rearm_clock: Arc<dyn Fn() -> Instant + Send + Sync>) {
    fast_watch(options);
    let watch_options = options.watch_options.clone();
    options.watch_options = Arc::new(move || WatchSyncOptions { rearm_clock: rearm_clock.clone(), ..watch_options() });
}

/// The shared part of a service with no threads, so a test drives each step itself.
pub(super) fn idle_shared(name: &str) -> (Arc<ServiceShared>, Recorded) {
    idle_shared_with(name, |_| {})
}

pub(super) fn idle_shared_with(name: &str, edit: impl FnOnce(&mut BuilderServiceOptions)) -> (Arc<ServiceShared>, Recorded) {
    let mut recorded = recorded(name, LONG);
    edit(&mut recorded.options);
    let queue = BuilderQueue::open(&recorded.options.state_dir, Arc::new(SystemClock)).unwrap();
    let registry = ::store::registry::Registry::open_rebuilding(&recorded.options.state_dir, 0).unwrap();
    (Arc::new(ServiceShared::new(recorded.options.clone(), ServiceState::new(queue), registry)), recorded)
}

/// A repository with one Rust file, not indexed.
pub(super) fn repo(name: &str) -> TestDir {
    let root = temp_dir(name);
    write(&root, "src/a.rs", "pub fn a() {}\n");
    root
}

pub(super) fn layered_repo(name: &str) -> TestDir {
    let root = repo(name);
    crate::registry::child_branch(&root);
    root
}

/// `repo`, cold-built into its own index.
pub(super) fn indexed_repo(name: &str) -> TestDir {
    let root = repo(name);
    let store = Store::open_writer(&database_path(&root)).unwrap();
    index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();
    root
}

pub(super) fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// Whether the index of `root` has a node named `name` in `file`.
pub(super) fn has_node(root: &Path, file: &str, name: &str) -> bool {
    let store = Store::open_reader(&database_path(root)).unwrap();
    store.nodes_by_file(file).unwrap().iter().any(|node| node.name == name)
}

/// The id of the node named `name` in `file` of the index of `root`.
pub(super) fn node_id(root: &Path, file: &str, name: &str) -> String {
    let store = Store::open_reader(&database_path(root)).unwrap();
    store.nodes_by_file(file).unwrap().into_iter().find(|node| node.name == name).unwrap().id
}

/// The ids the search sidecar of `root` matches for the one token `word` (tools' `SearchReader`, as the server
/// reads it); `None` when the root has no sidecar with a corpus.
pub(super) fn search_ids(root: &Path, word: &str) -> Option<Vec<String>> {
    let mut reader = SearchReader::open(&database_path(root)).unwrap()?;
    Some(reader.phrase_matches(&[word.to_string()], false).unwrap().ids)
}

/// Another live process (a `sleep`), killed when dropped, standing in for another writer of a root.
pub(super) struct OtherProcess(pub(super) Child);

impl OtherProcess {
    pub(super) fn start() -> OtherProcess {
        // A live-event wait can last up to HANG; the stand-in writer must stay alive for that wait.
        OtherProcess(Command::new("sleep").arg(HANG.as_secs().to_string()).spawn().unwrap())
    }

    /// Writes its record to the lock path `writer_pid_path` gives for `root` and `lock_file`, as that process would
    /// have taken the lock.
    pub(super) fn holds(&self, root: &Path, lock_file: &str) {
        let record = format!("{{\"pid\":{},\"mode\":\"direct\",\"startedAt\":1}}\n", self.0.id());
        let path = writer_pid_path(root, lock_file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, record).unwrap();
    }
}

impl Drop for OtherProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
