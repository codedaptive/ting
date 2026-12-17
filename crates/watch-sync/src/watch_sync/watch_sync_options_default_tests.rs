// codechi:test zit
use std::time::Instant;

use super::WatchSyncOptions;

#[test]
fn default_rearm_clock_reads_the_wall_clock() {
    let options = WatchSyncOptions::default();
    let before = Instant::now();
    let reading = (options.rearm_clock)();
    let after = Instant::now();
    assert!(before <= reading && reading <= after);
}

#[test]
fn the_guard_is_on_for_windows_only_and_nothing_else_is_set() {
    let options = WatchSyncOptions::default();
    assert_eq!(options.metadata_guard, cfg!(windows));
    assert!(options.indexed_record.is_none() && options.on_synced.is_none() && options.on_sync_error.is_none());
}
