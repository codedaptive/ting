// codechi:test rit
use std::time::Duration;

use super::BuilderProcessOptions;
use ::repo_state::git::temp_dir;
use ::builder::BuilderTimings;

#[test]
fn the_real_settings_for_a_state_folder() {
    let dir = temp_dir("process-options");
    let home = temp_dir("process-options-home");
    let mut options = BuilderProcessOptions::new(dir.to_path_buf());
    options.service.home = Some(home.to_path_buf());
    assert_eq!(options.service.state_dir, dir.to_path_buf());
    assert_eq!(options.service.timing.deadline_grace, Duration::from_secs(30));
    assert_eq!(options.service.timing, BuilderTimings::default());
    assert!(options.service.housekeeping.is_none());
    if std::env::var_os("CCTING_BUILDER_IDLE_EXIT_MS").is_none() {
        assert_eq!(options.idle_exit, Duration::from_secs(60));
    }
    assert_eq!(options.queue_retry, Duration::from_millis(250));
    assert_eq!(options.queue_busy_wait, Duration::from_secs(4), "the builder lease's 3 s TTL plus 1 s");
    if std::env::var_os("CCTING_BUILDER_EXIT_GRACE_MS").is_none() {
        assert_eq!(options.exit_grace, Duration::from_secs(30));
    }
}

#[test]
fn job_lines_go_to_builder_log_in_the_state_folder() {
    let dir = temp_dir("process-options-log");
    let home = temp_dir("process-options-log-home");
    let mut options = BuilderProcessOptions::new(dir.to_path_buf());
    options.service.home = Some(home.to_path_buf());
    (options.service.job_log)("2026-10-31T00:00:00.000Z job start sync /r");
    assert_eq!(std::fs::read_to_string(dir.join("builder.log")).unwrap(), "2026-10-31T00:00:00.000Z job start sync /r\n");
}

#[test]
fn every_watcher_gets_its_log_callbacks() {
    let dir = temp_dir("process-options-watch");
    let home = temp_dir("process-options-watch-home");
    let mut options = BuilderProcessOptions::new(dir.to_path_buf());
    options.service.home = Some(home.to_path_buf());
    let watch = (options.service.watch_options)();
    assert!(watch.watch.on_degraded.is_some());
    assert!(watch.on_synced.is_some());
    assert!(watch.on_sync_error.is_some());
}
