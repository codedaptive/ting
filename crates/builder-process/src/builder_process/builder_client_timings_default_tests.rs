// codechi:test rit
use std::time::Duration;

use super::{BuilderClientTimings, BuilderProcessOptions};
use ::repo_state::git::temp_dir;

#[test]
fn the_forks_values() {
    let timings = BuilderClientTimings::default();
    assert_eq!(timings.restart_min, Duration::from_millis(200));
    assert_eq!(timings.restart_max, Duration::from_secs(5));
    assert_eq!(timings.stable_run, Duration::from_secs(10));
    assert_eq!(timings.up_wait, Duration::from_secs(8), "the fork's restart_max + START_UP (5 s + 3 s)");
    assert_eq!(timings.ensure_timeout, Duration::from_secs(120));
    assert_eq!(timings.stop_wait, Duration::from_secs(5));
}

#[test]
fn a_dead_builders_lease_runs_out_inside_the_worst_case_backoff() {
    let timings = BuilderClientTimings::default();
    let dir = temp_dir("client-timings");
    let home = temp_dir("client-timings-home");
    let mut process = BuilderProcessOptions::new(dir.to_path_buf());
    process.service.home = Some(home.to_path_buf());
    assert!(
        timings.restart_max >= process.queue_busy_wait,
        "restart_max {:?} must cover queue_busy_wait {:?}",
        timings.restart_max,
        process.queue_busy_wait
    );
}
