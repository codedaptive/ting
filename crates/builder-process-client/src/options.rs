use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// The builder's command line and the client's waits. `BuilderClientOptions::new` gives `<program> builder` on the
/// fork's timings, logging to stderr.
#[derive(Clone)]
pub struct BuilderClientOptions {
    /// The executable the builder runs as: the program's own binary (`std::env::current_exe()`).
    pub program: PathBuf,
    /// Its arguments: `["builder"]`, the subcommand that calls `run_builder`.
    pub args: Vec<OsString>,
    /// Variables set for the builder on top of this process's environment, which it inherits as the fork's does.
    pub envs: Vec<(OsString, OsString)>,
    pub timings: BuilderClientTimings,
    /// One diagnostic line: a builder that exited, a request that failed.
    pub log: Arc<dyn Fn(&str) + Send + Sync>,
}

impl BuilderClientOptions {
    /// `<program> builder`, no extra variables, the fork's timings, and diagnostics to stderr as
    /// `[Ting MCP] <line>` (the client prefix for the server's lines).
    pub fn new(program: impl Into<PathBuf>) -> BuilderClientOptions {
        BuilderClientOptions {
            program: program.into(),
            args: vec!["builder".into()],
            envs: Vec::new(),
            timings: BuilderClientTimings::default(),
            log: Arc::new(|line: &str| eprintln!("[Ting MCP] {line}")),
        }
    }
}

/// The fork's client constants (`client.ts`), each a field so a test can shorten it. `Default` gives the fork's
/// values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuilderClientTimings {
    /// The first wait before a restart, doubled per quick failure up to `restart_max`.
    pub restart_min: Duration,
    pub restart_max: Duration,
    /// A builder that ran this long before it exited starts the next backoff over from `restart_min`.
    pub stable_run: Duration,
    /// How long a request waits for a builder that is starting or restarting before it answers as failed.
    pub up_wait: Duration,
    /// The reply wait after an `ensure` or `clean_up_queue` request is sent; the separate up wait applies first.
    pub ensure_timeout: Duration,
    /// How long `stop` waits for the builder to exit once its stdin is closed.
    pub stop_wait: Duration,
}

/// How long a builder takes from its spawn to `ready` once its queue is free: the fork's allowance inside its 8 s up
/// wait (3 s beside its 5 s worst-case backoff).
const START_UP: Duration = Duration::from_secs(3);

impl Default for BuilderClientTimings {
    /// The fork's `RESTART_MIN_MS` 200 ms and `RESTART_MAX_MS` 5 s; `STABLE_RUN_MS` 10 s; `ENSURE_TIMEOUT_MS` 120 s;
    /// `STOP_WAIT_MS` 5 s. The up wait is its sum of one worst-case backoff and a builder's start-up: 8 s.
    /// A dead builder's lease can age during the restart backoff; after the new process starts, it retries a busy
    /// queue for up to `queue_busy_wait` (4 s). The 8 s wait is not a guarantee that every restart completes in time.
    fn default() -> BuilderClientTimings {
        let restart_max = Duration::from_secs(5);
        BuilderClientTimings {
            restart_min: Duration::from_millis(200),
            restart_max,
            stable_run: Duration::from_secs(10),
            up_wait: restart_max + START_UP,
            ensure_timeout: Duration::from_secs(120),
            stop_wait: Duration::from_secs(5),
        }
    }
}
