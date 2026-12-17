// codechi:test rit
#![cfg(unix)]

use super::daemon_reap_dead_clients_tests::{client, closed_within, start};
use ::shared::test_pids::dead_pid;
use std::time::Duration;

#[test]
fn the_sweep_reaps_on_its_own() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (_tmp, daemon) = start("sweep");
    daemon.sweep_dead_clients_every(Duration::from_millis(20));
    let mut dead = client(&daemon, dead_pid());
    assert!(closed_within(&mut dead, Duration::from_secs(5)));
    daemon.stop();
}
