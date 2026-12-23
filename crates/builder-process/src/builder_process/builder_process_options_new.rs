use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::deadline_setting::deadline_setting;
use super::exit_grace::exit_grace;
use super::idle_exit::idle_exit;
use super::job_log_file::job_log_file;
use super::BuilderProcessOptions;
use ::builder::queue::BUILDER_LEASE_TTL;
use ::builder::BuilderServiceOptions;
use ::builder::BuilderTimings;
use ::index::SyncResult;
use ::shared::sensitive_path::real_home;
use ::builder::SystemClock;
use ::host_lock::fault_log::{fault_log_target, FileFaultLog, FAULT_LOG_ENV};
use ::watcher::WatchOptions;
use ::watch_sync::WatchSyncError;
use ::watch_sync::WatchSyncOptions;

const LOG_ROTATE_BYTES: u64 = 4 * 1024 * 1024;

const QUEUE_RETRY: Duration = Duration::from_millis(250);

const QUEUE_BUSY_MARGIN: Duration = Duration::from_secs(1);

impl BuilderProcessOptions {
    pub fn new(state_dir: impl Into<PathBuf>) -> BuilderProcessOptions {
        let state_dir = state_dir.into();
        let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|line: &str| eprintln!("[Ting builder] {line}"));
        let watch_log = log.clone();
        let exit_grace = exit_grace(std::env::var("CCTING_BUILDER_EXIT_GRACE_MS").ok().as_deref());
        let defaults = BuilderTimings::default();
        let deadline = |name: &str, default| deadline_setting(std::env::var(name).ok().as_deref(), default);
        let fault_target = fault_log_target(std::env::var_os(FAULT_LOG_ENV).as_deref(), &state_dir);
        let service = BuilderServiceOptions {
            job_log: job_log_file(state_dir.join("builder.log"), LOG_ROTATE_BYTES),
            fault_log: Arc::new(FileFaultLog::new(fault_target, env!("CARGO_PKG_VERSION"))),
            state_dir,
            send: Arc::new(|_| {}),
            log,
            watch_options: Arc::new(move || watch_options(&watch_log)),
            timing: BuilderTimings {
                cold_build_deadline: deadline("CCTING_COLD_BUILD_DEADLINE_MS", defaults.cold_build_deadline),
                catch_up_deadline: deadline("CCTING_CATCH_UP_DEADLINE_MS", defaults.catch_up_deadline),
                sync_deadline: deadline("CCTING_SYNC_DEADLINE_MS", defaults.sync_deadline),
                ..defaults
            },
            clock: Arc::new(SystemClock),
            housekeeping: None,
            worker: None,
            reservations: Arc::new(::builder::UnboundedReservations::default()),
            env: Arc::new(|name: &str| std::env::var(name).ok()),
            home: real_home(),
        };
        BuilderProcessOptions {
            service,
            stop_signal: None,
            idle_exit: idle_exit(std::env::var("CCTING_BUILDER_IDLE_EXIT_MS").ok().as_deref()),
            exit_grace,
            queue_busy_wait: BUILDER_LEASE_TTL + QUEUE_BUSY_MARGIN,
            queue_retry: QUEUE_RETRY,
        }
    }
}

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
