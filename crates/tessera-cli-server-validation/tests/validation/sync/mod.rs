//! The sync lane's validation tests: its measurements of cold builds, syncs and watch-driven syncs, ignored and run
//! by hand, and tests too large for the sync integration target. `watch_sync_support` serves the watch-sync
//! measurement; `copy_crate_sources` serves the three measurements.

mod copy_crate_sources;
mod index_measurement;
mod sync_measurement;
mod watch_sync_measurement;
mod watch_sync_support;

#[test]
#[ignore = "release measurements over copies of each crate"]
fn cold_build_resolution_and_sync_measurements() {
    check_cases![
        index_measurement::rit_cold_build_of_src,
        sync_measurement::rit_one_file_sync_of_src,
        watch_sync_measurement::rit_edit_to_store_latency_on_src,
        super::store_perf::store_perf_without_memos,
        super::store_perf::store_perf_with_memos,
    ];
}
