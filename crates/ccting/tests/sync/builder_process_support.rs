//! The builder process for the builder-process tests: this test binary run again on
//! `builder_process::rit_builder_child`, which calls `run_builder` on its stdin and stdout, and the client options that
//! start it that way, with the polling, kill and log helpers the builder tests share.

use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::test_child::TestChild;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path;
use ::store::Store;
use ::builder_process::BuilderClientOptions;
use ::builder_process::BuilderClientTimings;
use ::builder_process::BuilderProcessOptions;

use crate::builder_service_support::{options as service_options, JobLines, EVENT_HANG_GUARD};

/// Set in the builder process: the state folder it runs on.
pub const BUILDER_STATE_DIR: &str = "CCTING_BUILDER_PROCESS_TEST_STATE";

/// Set in the builder child to disable its live watcher.
pub const BUILDER_NO_WATCH: &str = "CCTING_BUILDER_PROCESS_TEST_NO_WATCH";

/// Hang guard for fixture polling and the client stop wait, allowing the child time to exit under load.
pub const LIMIT: Duration = Duration::from_secs(60);

/// The arguments that run `builder_process::rit_builder_child` alone, its harness output kept to a few lines that are not
/// JSON (the client skips them).
fn child_args() -> Vec<OsString> {
    ["--exact", "builder_process::rit_builder_child", "--ignored", "--nocapture", "-q", "--test-threads=1"]
        .into_iter()
        .map(OsString::from)
        .collect()
}

/// Client options that start this binary as the builder of `state_dir`, with the fork's waits except `up_wait` and
/// a 60 s stop hang guard for the child to exit under load; the log is dropped.
pub fn client_options(state_dir: &Path, up_wait: Duration) -> BuilderClientOptions {
    BuilderClientOptions {
        program: std::env::current_exe().unwrap(),
        args: child_args(),
        envs: vec![(BUILDER_STATE_DIR.into(), state_dir.into())],
        timings: BuilderClientTimings { up_wait, stop_wait: LIMIT, ..BuilderClientTimings::default() },
        log: Arc::new(|_: &str| {}),
    }
}

/// The builder process's options: the real ones for `state_dir` (job lines to its `builder.log`), with the builder
/// service tests' fast timings, fixed watch policy and temporary home (the watch options own its folder, so it lasts
/// as long as the service), keeping diagnostics on stderr.
pub fn process_options(state_dir: &Path) -> BuilderProcessOptions {
    let mut options = BuilderProcessOptions::new(state_dir);
    let fixed = service_options(state_dir, mpsc::channel().0, Arc::new(JobLines::default()));
    options.service.watch_options = fixed.watch_options;
    options.service.timing = fixed.timing;
    options.service.home = fixed.home;
    options
}

/// The builder process started directly, its stdin and stdout piped, its exit grace `exit_grace_ms`
/// (`CCTING_BUILDER_EXIT_GRACE_MS`; the default 30 s when `None`), with `envs` added (a test's gate paths). Killed
/// and reaped on drop, even on panic.
pub fn spawn_builder(state_dir: &Path, exit_grace_ms: Option<&str>, envs: &[(&str, &Path)]) -> TestChild {
    let mut command = Command::new(std::env::current_exe().unwrap());
    match exit_grace_ms {
        Some(ms) => command.env("CCTING_BUILDER_EXIT_GRACE_MS", ms),
        None => command.env_remove("CCTING_BUILDER_EXIT_GRACE_MS"),
    };
    TestChild(command
        .args(child_args())
        .env(BUILDER_STATE_DIR, state_dir)
        .envs(envs.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap())
}

/// Polls `check` every 25 ms until it holds, at most `LIMIT`; whether it did. For state only another process
/// changes (its files), which announces nothing to wait on, and for a flag the builder reports (`watching` in its
/// freshness answer).
pub fn wait_until(check: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + LIMIT;
    while !check() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    true
}

/// Polls `check` every 25 ms until it holds, at most `EVENT_HANG_GUARD`; whether it did. For an outcome a working
/// builder and watcher reach (a freshness push, a watched file synced) after real file events under machine load:
/// the guard only ends a hang so a builder that never gets there fails, and is not a bound under test.
pub fn wait_for(check: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + EVENT_HANG_GUARD;
    while !check() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    true
}

/// Force-kills `pid` (`kill -9` on unix, `taskkill /F` on windows), the status ignored: a best effort, used by the
/// hang guards and by the test client's teardown.
pub fn force_kill(pid: u32) {
    #[cfg(unix)]
    let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
    #[cfg(windows)]
    let _ = Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).status();
}

// The builder's QueueKit drain lease: QueueKit names it `<stream>.drain.lease`, and the builder's stream is
// `ccting-builder` (crates/builder/src/queue/builder_stream.rs).
const QUEUE_LEASE_FILE: &str = "ccting-builder.drain.lease";

/// Whether a builder may take the queue of `state_dir`: `<state_dir>/ccting-builder.drain.lease` is absent,
/// unreadable or unparseable, or its heartbeat is more than `BUILDER_LEASE_TTL` old. It mirrors `BuilderLease::take`
/// on QueueKit's `DrainLease`: the same file (`<owner>\n<epoch seconds>`) and its rule for a foreign owner.
pub fn queue_lease_free(state_dir: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(state_dir.join(QUEUE_LEASE_FILE)) else { return true };
    let Some(Ok(at)) = text.splitn(2, '\n').nth(1).map(|line| line.trim().parse::<f64>()) else { return true };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    now - at > ::builder::BUILDER_LEASE_TTL.as_secs_f64()
}

/// The lines of `<state_dir>/builder.log`.
pub fn builder_log(state_dir: &Path) -> Vec<String> {
    std::fs::read_to_string(state_dir.join("builder.log")).unwrap_or_default().lines().map(str::to_string).collect()
}

/// Whether `builder.log` says a job of `kind` on `root` ended ok.
pub fn job_ended_ok(state_dir: &Path, kind: &str, root: &str) -> bool {
    builder_log(state_dir).iter().any(|l| l.ends_with(&format!(" job end {kind} {root} ok")))
}

/// The pid `writer.pid` of `root` names, if any.
pub fn writer_pid(root: &Path) -> Option<u32> {
    read_writer_lock(root, WRITER_LOCK_FILE).map(|w| w.pid)
}

/// The pid `<state_dir>/builder.pid` names, if any.
pub fn builder_pid_file(state_dir: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(state_dir.join("builder.pid")).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["pid"].as_u64()
}

/// A large cold-build fixture, sized to keep the real builder busy through a signal.
pub fn big_cold_build_fixture(repo: &Path) {
    for n in 0..2_000 {
        crate::support::write(repo, &format!("src/m{n}.rs"), &format!("pub fn f{n}() {{ g{n}(); }}\npub fn g{n}() {{}}\n"));
    }
}

/// Cold-builds `repo` into its own index in this process.
pub fn index(repo: &Path) {
    let store = Store::open_writer(&database_path(repo)).unwrap();
    let options = ::index::IndexOptions::default();
    ::index::index_repo(repo, &store, &options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();
}
