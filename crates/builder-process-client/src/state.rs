use crate::options::BuilderClientOptions;
use builder_protocol::BuilderFreshness;
use index_data::IndexProgress;
use std::collections::HashMap;
use std::io::Write;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use watch_sync_errors::WatchSyncError;

/// The options, the state behind one lock, and one condition every change is announced on (a child started or
/// exited, `ready`, a reply, a stop), which every waiter rechecks its own condition after.
pub(crate) struct ClientShared {
    pub(crate) options: BuilderClientOptions,
    pub(crate) state: Mutex<ClientState>,
    pub(crate) changed: Condvar,
}

impl ClientShared {
    pub(crate) fn new(options: BuilderClientOptions) -> ClientShared {
        let state = ClientState::new(options.timings.restart_min);
        ClientShared { options, state: Mutex::new(state), changed: Condvar::new() }
    }

    /// The state, whatever a panicked holder of the lock left in it.
    pub(crate) fn lock(&self) -> MutexGuard<'_, ClientState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Releases the lock until the next change or `timeout`, and takes it again.
    pub(crate) fn wait<'a>(
        &self,
        guard: MutexGuard<'a, ClientState>,
        timeout: Duration,
    ) -> MutexGuard<'a, ClientState> {
        self.changed.wait_timeout(guard, timeout).unwrap_or_else(|e| e.into_inner()).0
    }

    /// Announces a change to every waiter.
    pub(crate) fn notify(&self) {
        self.changed.notify_all();
    }

    /// One diagnostic line.
    pub(crate) fn log(&self, line: &str) {
        (self.options.log)(line);
    }
}

/// One request's answer: `None` while it waits, then the reply's result or the failure (the builder exited, the
/// client stopped). The waiting caller takes it out.
pub(crate) type Answer = Option<Result<Option<serde_json::Value>, WatchSyncError>>;

/// The fork's `BuilderClient` fields. `held`, `building` and `fresh` are keyed by canonical root and folder
/// (`client_key`, SPEC rule 39); `held` keeps the root as the builder named it and the folder as the call named it,
/// to ask for again after a restart; `building` is oldest first.
pub(crate) struct ClientState {
    pub(crate) child: Option<RunningBuilder>,
    /// The builder has said `ready` and has not exited.
    pub(crate) up: bool,
    pub(crate) stopping: bool,
    /// The last child's generation; each spawn takes the next.
    pub(crate) generation: u64,
    /// The next restart's wait (see `schedule_restart`).
    pub(crate) backoff: Duration,
    /// When the next builder is started, while none runs.
    pub(crate) restart_at: Option<Instant>,
    pub(crate) next_id: u64,
    pub(crate) pending: HashMap<u64, Answer>,
    pub(crate) held: HashMap<(String, Option<String>), (String, Option<String>)>,
    pub(crate) building: Vec<((String, Option<String>), BuildAsk)>,
    pub(crate) fresh: HashMap<(String, Option<String>), BuilderFreshness>,
    /// The progress pushed for each request whose caller takes it (`client_rpc_with_progress` registers the
    /// request), oldest first, not yet handed to that caller.
    pub(crate) progress: HashMap<u64, Vec<IndexProgress>>,
}

impl ClientState {
    /// No child yet, the backoff at its first wait.
    pub(crate) fn new(restart_min: Duration) -> ClientState {
        ClientState {
            child: None,
            up: false,
            stopping: false,
            generation: 0,
            backoff: restart_min,
            restart_at: None,
            next_id: 1,
            pending: HashMap::new(),
            held: HashMap::new(),
            building: Vec::new(),
            fresh: HashMap::new(),
            progress: HashMap::new(),
        }
    }
}

/// The call's path, the session anchor it carried (a plain directory is built at the anchor, not at the path) and
/// the index folder it named (None: the default folder).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BuildAsk {
    pub(crate) project_path: String,
    pub(crate) anchor_root: Option<String>,
    pub(crate) folder: Option<String>,
}

/// The live child: its pid, the generation that tells its messages and its exit from an earlier child's, the write
/// end of its stdin (taken by `stop`, which closes the pipe once no request is writing), and when it started (for
/// the backoff's stable-run reset).
pub(crate) struct RunningBuilder {
    pub(crate) pid: u32,
    pub(crate) generation: u64,
    pub(crate) stdin: Option<Arc<Mutex<Box<dyn Write + Send>>>>,
    pub(crate) started_at: Instant,
}
