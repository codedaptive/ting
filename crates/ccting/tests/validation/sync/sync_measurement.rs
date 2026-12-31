//! The one-file sync measurement on each workspace crate's `src/`: copies cold-built and resolved into a
//! store, one file edited, then synced by its named path and, after a second edit, by a whole-tree reconcile, each
//! resolving what it wrote. It prints its numbers; it asserts only that each sync found exactly the one change and
//! resolved, and that the store's counts match a cold build.
//!
//! Run once (the validation target builds in release): `make zone-test-one DIR=crates/ccting/tests/validation
//! CARGO_TEST_ARGS="-- --ignored --nocapture sync::sync_measurement"`.

use std::path::Path;
use std::time::Instant;

use ::store::Store;
use ::index::index_repo;
use ::index::sync_paths;
use ::index::sync_repo;
use ::watcher::ChangeSet;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use ::index::ResolutionOutcome;
use ::index::SyncResult;

use super::copy_crate_sources::copy_crate_sources;
use crate::support::temp_tree;

/// The file edited: a mid-sized one other files call into.
const EDITED: &str = "store/src/database/writes/write_batch.rs";

fn append(root: &Path, line: &str) {
    let path = root.join(EDITED);
    let mut body = std::fs::read_to_string(&path).unwrap();
    body.push_str(line);
    std::fs::write(path, body).unwrap();
}

fn report(label: &str, wall: f64, r: &SyncResult) {
    let t = r.extraction.timings;
    println!(
        "{label}: wall {:.1} ms; checked {}, modified {}, unchanged {}; scan and reconcile {:.1} ms, extract {:.1} ms, \
         write {:.1} ms, resolve {:.1} ms, total {:.1} ms; {} nodes removed, {} written, {} edges reattached",
        wall * 1000.0,
        r.files_checked,
        r.modified.len(),
        r.unchanged,
        t.scan_ms,
        t.extract_ms,
        t.write_ms,
        t.resolve_ms,
        t.total_ms,
        r.nodes_removed,
        r.extraction.nodes_created,
        r.edges_reattached
    );
    println!("  resolution: {:?}", r.extraction.resolution);
    assert!(matches!(r.extraction.resolution, ResolutionOutcome::Ran(_)));
}

#[test]
#[ignore = "a measurement: a cold build of each crate's src/ and two one-file syncs, run by hand in release"]
fn rit_one_file_sync_of_src() {
    let tree = temp_tree("sync-measurement");
    let src = tree.root.join("src");
    copy_crate_sources(&src);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let began = Instant::now();
    let built = index_repo(&src, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    println!("cold build: {} files, {:.2} s", built.files_discovered, began.elapsed().as_secs_f64());

    append(&src, "\npub fn sync_measurement_probe() {}\n");
    let changes = ChangeSet { changed: vec![EDITED.into()], ..ChangeSet::default() };
    let began = Instant::now();
    let named = sync_paths(&src, &store, &changes, &IndexOptions::default(), None, &mut NoSearchSink, &mut |_| {}, None)
        .unwrap();
    report("sync_paths (one named file)", began.elapsed().as_secs_f64(), &named);
    assert_eq!(named.modified, [EDITED]);

    append(&src, "\npub fn sync_measurement_probe_two() {}\n");
    let began = Instant::now();
    let whole = sync_repo(&src, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    report("sync_repo (whole tree, one file changed)", began.elapsed().as_secs_f64(), &whole);
    assert_eq!(whole.modified, [EDITED]);
    assert_eq!(whole.unchanged + 1, whole.files_checked);

    let cold = Store::open_writer(&tree.root.join("cold.db")).unwrap();
    index_repo(&src, &cold, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    let (synced, rebuilt) = (store.counts().unwrap(), cold.counts().unwrap());
    assert_eq!((synced.nodes, synced.edges, synced.files), (rebuilt.nodes, rebuilt.edges, rebuilt.files));
}
