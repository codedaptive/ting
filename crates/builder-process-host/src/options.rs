use crate::job_log_file::job_log_file;
use builder_queue::BUILDER_LEASE_TTL;
use builder_holds::{BuilderServiceOptions, BuilderTimings};
use builder_queue::SystemClock;
use index_sync::SyncResult;
use shared_paths::sensitive_path::real_home;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use watch_sync_errors::WatchSyncError;
use watch_sync_hooks::WatchSyncOptions;
use watcher_policy::WatchOptions;

/// The builder service's options and the process's own waits. `BuilderProcessOptions::new` gives the real
/// settings for a state folder; a test shortens the waits.
#[derive(Clone)]
pub struct BuilderProcessOptions {
    /// The service's options; `service.state_dir` is the machine state folder the process claims. Its `send` is
    /// replaced by `run_builder`, which writes each message as a line on stdout.
    pub service: BuilderServiceOptions,
    /// How long the running job gets before bounded hold teardown when the pipe closes and the stop source reads
    /// false. A watched signal or a true source read on close gives zero grace (fork: 4fdda779 main.ts:170-172).
    pub exit_grace: Duration,
    /// A polled stop source; `None` shares process SIGTERM/SIGINT handlers until the last such run returns.
    pub stop_signal: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// How long a start waits for a dead builder's queue lease to lapse (see `start_service`).
    pub queue_busy_wait: Duration,
    /// How often a start retries the queue while that lease holds.
    pub queue_retry: Duration,
}

/// The fork's `LOG_ROTATE_BYTES`: past 4 MiB `builder.log` moves to `builder.log.1`.
const LOG_ROTATE_BYTES: u64 = 4 * 1024 * 1024;

/// How often a start retries a queue a dead builder's lease still holds: often enough that the builder is up soon
/// after the lease lapses, rarely enough to cost nothing.
const QUEUE_RETRY: Duration = Duration::from_millis(250);

/// Past the lease's TTL, so a lease whose heartbeat was written just before its builder died has lapsed.
const QUEUE_BUSY_MARGIN: Duration = Duration::from_secs(1);

impl BuilderProcessOptions {
    /// The builder of `state_dir`, as the fork's `main.ts` sets it up: job lines to `<state_dir>/builder.log`
    /// (rotated past 4 MiB), diagnostics to stderr as `[Ting builder] <line>`, each held root's watcher on the
    /// environment's debounce (`WatchOptions::from_env`) with its syncs, failures and degrade logged, the service's
    /// default timings, the exit grace from `CCTING_BUILDER_EXIT_GRACE_MS` (default 30 s), and a dead builder's
    /// queue lease waited out for `BUILDER_LEASE_TTL` plus 1 s. The service reads its environment
    /// (`CCTING_NO_AUTO_SEED`, the cold-build delay knob) from this process's, per call; its home is this process's
    /// (`real_home`), taken once here.
    pub fn new(state_dir: impl Into<PathBuf>) -> BuilderProcessOptions {
        let state_dir = state_dir.into();
        let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|line: &str| eprintln!("[Ting builder] {line}"));
        let watch_log = log.clone();
        let service = BuilderServiceOptions {
            job_log: job_log_file(state_dir.join("builder.log"), LOG_ROTATE_BYTES),
            state_dir,
            send: Arc::new(|_| {}),
            log,
            watch_options: Arc::new(move || watch_options(&watch_log)),
            timing: BuilderTimings::default(),
            clock: Arc::new(SystemClock),
            housekeeping: None,
            env: Arc::new(|name: &str| std::env::var(name).ok()),
            home: real_home(),
        };
        BuilderProcessOptions {
            service,
            stop_signal: None,
            exit_grace: exit_grace(std::env::var("CCTING_BUILDER_EXIT_GRACE_MS").ok().as_deref()),
            queue_busy_wait: BUILDER_LEASE_TTL + QUEUE_BUSY_MARGIN,
            queue_retry: QUEUE_RETRY,
        }
    }
}

/// The fork's `watchOptions`: the environment's debounce, and a line for each sync that changed files, each failed
/// sync, and a watcher that gave up (its reason names the remedy).
fn watch_options(log: &Arc<dyn Fn(&str) + Send + Sync>) -> WatchSyncOptions {
    let (synced, failed, degraded) = (log.clone(), log.clone(), log.clone());
    let watch = WatchOptions {
        on_degraded: Some(Arc::new(move |reason: &str| degraded(&format!("File watcher degraded: {reason}")))),
        ..WatchOptions::from_env()
    };
    WatchSyncOptions {
        watch,
        on_synced: Some(Arc::new(move |result: &SyncResult| {
            let changed = result.added.len() + result.modified.len() + result.removed.len();
            if changed > 0 {
                synced(&format!("Auto-synced {changed} file(s)"));
            }
        })),
        on_sync_error: Some(Arc::new(move |error: &WatchSyncError| {
            failed(&format!("Auto-sync error: {}", error.message()))
        })),
        ..WatchSyncOptions::default()
    }
}

/// The fork's `DEFAULT_EXIT_GRACE_MS`: long enough for a sync or a small cold build to end, short enough that a
/// builder does not outlive its server for long.
const DEFAULT_EXIT_GRACE: Duration = Duration::from_secs(30);

/// The fork's `exitGraceMs` over the text of `CCTING_BUILDER_EXIT_GRACE_MS`: a non-negative whole number of
/// milliseconds; absent, blank or anything else is the 30 s default.
pub(crate) fn exit_grace(raw: Option<&str>) -> Duration {
    match raw.map(str::trim) {
        Some(text) if !text.is_empty() => text.parse::<u64>().map_or(DEFAULT_EXIT_GRACE, Duration::from_millis),
        _ => DEFAULT_EXIT_GRACE,
    }
}
