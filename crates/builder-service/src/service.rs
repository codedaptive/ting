use builder_holds::{poll_holds, BuilderServiceOptions, ServiceShared, ServiceState};
use builder_jobs::run_jobs;
use builder_queue::{BuilderQueue, BuilderQueueError};
#[cfg(feature = "test-support")]
use std::sync::OnceLock;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// The builder in one process, so a test can run it in-process: the queue (`BuilderQueue` on the state dir), the
/// held roots, and the request handler a channel of JSON lines feeds (`serve`, or `handle` for one request).
///
/// Every index write is a job on the queue, run one at a time by the runner thread: cold builds, the writable open
/// of a held root, its catch-up, every sync (a caller's or a watcher's). A held root has its index open for writing,
/// `writer.pid` taken in mode `builder`, and a watcher whose change sets are queued as `watch-sync` jobs; another
/// live process owning `writer.pid` leaves the hold serving nothing until it is gone. A poll thread pushes each held
/// root's watcher state as `freshness` when it changes. Stopping (or dropping) the service starts bounded teardown
/// of non-busy holds; a hold with a job still running past the grace is left held (see `stop`).
pub struct BuilderService {
    pub(crate) shared: Arc<ServiceShared>,
    /// The runner and the poll thread, joined off-thread by `stop` (the runner only if done within the grace).
    pub(crate) threads: Mutex<Vec<JoinHandle<()>>>,
    /// The teardown thread the effective `stop` started, kept so a test can join it (`await_teardown`); it returns
    /// how many service threads it joined. Nothing joins it in production: dropping the service detaches it.
    pub(crate) teardown: Mutex<Option<JoinHandle<usize>>>,
    /// Set under the service lock when teardown finishes, before waking any test waiting for it.
    #[cfg(feature = "test-support")]
    pub(crate) teardown_done: Arc<OnceLock<()>>,
    /// The teardown's join count once `await_teardown` has joined it, so every later wait answers the same.
    #[cfg(feature = "test-support")]
    pub(crate) teardown_joined: OnceLock<usize>,
}

impl BuilderService {
    /// Opens the builder queue in `options.state_dir` (`BuilderQueue::open`: `Busy` while another live builder uses
    /// it or this process already holds it) and starts the job runner and the poll thread. A caller outside
    /// `run_builder` must hold the state folder's `builder.pid` while jobs run. `run_builder` takes it before start
    /// and removes it after bounded stop: a job surviving that return has only the short (3 s) queue lease against
    /// another process, and the Kit's same-process open guard. The jobs a previous builder left run first; the roots
    /// of its cold builds answer `building` until they ran. Holds nothing yet: the server's `ensure` calls ask for
    /// each root.
    pub fn start(options: BuilderServiceOptions) -> Result<BuilderService, BuilderQueueError> {
        let queue = BuilderQueue::open(&options.state_dir, options.clock.clone())?;
        let shared = Arc::new(ServiceShared::new(options, ServiceState::new(queue)));
        let spawn = |name: &str, body: fn(Arc<ServiceShared>)| {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name(name.into())
                .spawn(move || body(shared))
                .map_err(|e| BuilderQueueError::Kit(format!("could not start the builder's {name} thread: {e}")))
        };
        let runner = spawn("tessera-builder-jobs", run_jobs)?;
        let poller = match spawn("tessera-builder-poll", poll_holds) {
            Ok(poller) => poller,
            Err(e) => {
                shared.lock().stopping = true;
                shared.notify();
                let _ = runner.join();
                return Err(e);
            }
        };
        Ok(BuilderService {
            shared,
            threads: Mutex::new(vec![runner, poller]),
            teardown: Mutex::new(None),
            #[cfg(feature = "test-support")]
            teardown_done: Arc::new(OnceLock::new()),
            #[cfg(feature = "test-support")]
            teardown_joined: OnceLock::new(),
        })
    }
}

impl Drop for BuilderService {
    /// Zero-grace stop with bounded teardown, except the busy hold. An explicitly stopped service does nothing.
    fn drop(&mut self) {
        self.stop(Duration::ZERO);
    }
}
