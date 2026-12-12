//! `BuilderProcessOptions::new`: the real settings for one state folder.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::exit_grace::exit_grace;
use super::hold_idle_timeout::{hold_idle_timeout, HOLD_IDLE_ENV};
use super::job_log_file::job_log_file;
use super::BuilderProcessOptions;
use ::builder::queue::BUILDER_LEASE_TTL;
use ::builder::BuilderServiceOptions;
use ::builder::BuilderTimings;
use ::index::SyncResult;
use ::shared::sensitive_path::real_home;
use ::builder::SystemClock;
use ::watcher::WatchOptions;
use ::watch_sync::WatchSyncError;
use ::watch_sync::WatchSyncOptions;

/// The fork's `LOG_ROTATE_BYTES`: past 4 MiB `builder.log` moves to `builder.log.1`.
const LOG_ROTATE_BYTES: u64 = 4 * 1024 * 1024;

/// How often a start retries a queue a dead builder's lease still holds: often enough that the builder is up soon
/// after the lease lapses, rarely enough to cost nothing.
const QUEUE_RETRY: Duration = Duration::from_millis(250);

/// Past the lease's TTL, so a lease whose heartbeat was written just before its builder died has lapsed.
const QUEUE_BUSY_MARGIN: Duration = Duration::from_secs(1);

impl BuilderProcessOptions {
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
            timing: BuilderTimings {
                hold_idle_timeout: hold_idle_timeout(std::env::var(HOLD_IDLE_ENV).ok().as_deref()),
                ..BuilderTimings::default()
            },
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
        on_sync_error: Some(Arc::new(move |error: &WatchSyncError| failed(&format!("Auto-sync error: {}", error.message())))),
        ..WatchSyncOptions::default()
    }
}
