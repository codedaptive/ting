//! The edit-to-store measurement on each workspace crate's `src/`: copies cold-built into a store, watched with the
//! default debounce, then one file edited five times; each time, how long from the write until the sync that took
//! it in committed (the watcher's quick window for a lone file, plus the scoped sync with the watcher's own scope
//! matcher). It prints its numbers; it asserts only that each edit reached the store.
//!
//! Run once (the validation target builds in release): `make zone-test-one DIR=crates/ccting/tests/validation
//! CARGO_TEST_ARGS="-- --ignored --nocapture sync::watch_sync_measurement"`.

use std::time::{Duration, Instant};

use super::copy_crate_sources::copy_crate_sources;
use super::watch_sync_support::{has_node, live};
use crate::support::temp_tree;

/// The file edited: a mid-sized one other files call into (as `sync_measurement`).
const EDITED: &str = "store/src/database/writes/write_batch.rs";

#[test]
#[ignore = "a measurement: a cold build of each crate's src/ and five watched edits, run by hand in release"]
fn rit_edit_to_store_latency_on_src() {
    let tree = temp_tree("watch-sync-measurement");
    let src = tree.root.join("src");
    copy_crate_sources(&src);
    let began = Instant::now();
    let live = live(&src, &tree.root.join("index.db"), Duration::from_millis(2000));
    println!("cold build and watcher start: {:.2} s", began.elapsed().as_secs_f64());
    let mut walls = Vec::new();
    for n in 0..5 {
        let path = src.join(EDITED);
        let mut body = std::fs::read_to_string(&path).unwrap();
        body.push_str(&format!("\npub fn watch_probe_{n}() {{}}\n"));
        let written = Instant::now();
        std::fs::write(&path, body).unwrap();
        let name = format!("watch_probe_{n}");
        let result = loop {
            let result = live.synced.recv_timeout(Duration::from_secs(30)).expect("a sync within 30 s");
            if result.modified.iter().any(|p| p == EDITED) {
                break result;
            }
        };
        let wall = written.elapsed();
        assert!(has_node(&::store::Store::open_reader(&live.db).unwrap(), EDITED, &name));
        let t = result.extraction.timings;
        println!(
            "edit {n}: write to commit {:.1} ms; sync total {:.1} ms (scan {:.1}, extract {:.1}, write {:.1}), checked {}",
            wall.as_secs_f64() * 1000.0,
            t.total_ms,
            t.scan_ms,
            t.extract_ms,
            t.write_ms,
            result.files_checked
        );
        walls.push(wall);
    }
    walls.sort();
    println!("median write to commit: {:.1} ms", walls[2].as_secs_f64() * 1000.0);
}
