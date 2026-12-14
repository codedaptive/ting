use builder_protocol::BuilderToServer;
use builder_queue::QueueClock;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use watch_sync_hooks::WatchSyncOptions;

/// The fork's `BuilderServiceOptions`, with the queue's state dir and clock.
#[derive(Clone)]
pub struct BuilderServiceOptions {
    /// The machine state folder: the queue file (`BUILDER_QUEUE_FILENAME`) is opened here.
    pub state_dir: PathBuf,
    /// Sends one message to the server (the process loop writes it as a line on stdout). Called from the service's
    /// threads, never with its lock held.
    pub send: Arc<dyn Fn(&BuilderToServer) + Send + Sync>,
    /// One line for `<state dir>/builder.log`, as given (`format_job_line` stamps it).
    pub job_log: Arc<dyn Fn(&str) + Send + Sync>,
    /// One diagnostic line (stderr).
    pub log: Arc<dyn Fn(&str) + Send + Sync>,
    /// The watch options for each held root's watcher (debounce, policy, callbacks); asked once per watcher.
    pub watch_options: Arc<dyn Fn() -> WatchSyncOptions + Send + Sync>,
    /// The builder's environment lookup: the value of one variable (`CCTING_NO_AUTO_SEED`, the cold-build delay
    /// knob), `None` when it is unset. Called without the service lock; tests supply a fake.
    pub env: Arc<dyn Fn(&str) -> Option<String> + Send + Sync>,
    /// The home directory roots are judged against (the unsafe-index-root and sensitive-path checks): `real_home()`
    /// in production, a temporary directory in tests. `None` when there is no home.
    pub home: Option<PathBuf>,
    pub timing: BuilderTimings,
    /// The queue's clock, and the stamp of each `builder.log` line.
    pub clock: Arc<dyn QueueClock>,
    /// A housekeeping sweep, kept and not called (see `HousekeepingHook`).
    pub housekeeping: Option<HousekeepingHook>,
}

/// The fork's holder timings (`HolderDeps`), each its own field so a test can shorten it. `Default` gives the
/// builder's real settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuilderTimings {
    /// How long an `ensure` waits for its root's `open` job, which queues behind a running job (a cold build runs for
    /// minutes and is never preempted), before it answers and leaves the open queued.
    pub open_wait: Duration,
    /// How long a hold waits for its index recovery job before the open answers anyway. Tessera's store has no
    /// deferred recovery, so no hold queues one yet: the field is the fork's, kept for when it does.
    pub recover_wait: Duration,
    /// How often a hold whose `writer.pid` another live process owns tries to take it.
    pub own_retry: Duration,
    /// How often the held roots' watcher state is read for `freshness` pushes.
    pub poll: Duration,
    /// How long a write waits for SQLite's lock before failing as busy, for the writer opened for a hold and its
    /// sync batches (`Store::open_writer_with_busy_timeout`); cold builds use their own 30 s (`run_cold_build`).
    pub store_busy_timeout: Duration,
}

impl Default for BuilderTimings {
    /// The fork's service comments: open wait 10 s (its `CODEGRAPH_BUILDER_ENSURE_WAIT_MS` default), so a call does
    /// not hang behind a cold build; recover wait 10 s, since a longer recovery leaves reads slower, never wrong; own
    /// retry 1 s, so a takeover follows the other writer's exit quickly; poll 250 ms, how often watcher state is read
    /// for the freshness pushes; store busy timeout 5 s, the fork's writer `busy_timeout` (`src/db/index.ts`,
    /// `configureConnection`): a sync that meets the lock fails as busy and its watch-sync driver retries with its
    /// own backoff, the short timeout `open_writer_with_busy_timeout`'s doc comment asks of such a caller, where
    /// `open_writer`'s 30 s would hold the builder's one job slot behind the other writer.
    fn default() -> BuilderTimings {
        BuilderTimings {
            open_wait: Duration::from_secs(10),
            recover_wait: Duration::from_secs(10),
            own_retry: Duration::from_secs(1),
            poll: Duration::from_millis(250),
            store_busy_timeout: Duration::from_secs(5),
        }
    }
}

/// One pass of the housekeeping sweep (the fork's `EngineHousekeeping.runPass`: tear down the indexes whose
/// worktree is gone, release the held roots whose index vanished). The service keeps it and does not call it; the
/// builder's own pass runs as the maintenance window's remove-gone step.
pub type HousekeepingHook = Arc<dyn Fn() + Send + Sync>;
