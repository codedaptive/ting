//! The cold-build measurement of a copy of each workspace crate's `src/`, 200 files per transaction on the default
//! thread count: once without resolution and once with it (the default). It prints its numbers; it asserts only that both
//! builds succeeded, stored the same nodes and files, and that the resolved one has nothing pending.
//!
//! Run once (the validation target builds in release): `make zone-test-one DIR=crates/ccting/tests/validation
//! CARGO_TEST_ARGS="-- --ignored --nocapture sync::index_measurement"`.

use std::time::Instant;

use ::store::Store;
use ::index::index_repo;
use ::index::IndexOptions;
use ::index::NoSearchSink;

use super::copy_crate_sources::copy_crate_sources;
use crate::support::temp_tree;

#[test]
#[ignore = "a measurement: two full cold builds of each crate's src/, run by hand in release"]
fn rit_cold_build_of_src() {
    let tree = temp_tree("index-measurement");
    let src = tree.root.join("src");
    copy_crate_sources(&src);
    let mut counts = Vec::new();
    for resolve in [false, true] {
        let store = Store::open_writer(&tree.root.join(format!("resolve-{resolve}.db"))).unwrap();
        let options = IndexOptions {
            files_per_batch: 200,
            resolve,
            ..IndexOptions::default()
        };
        let began = Instant::now();
        let r = index_repo(&src, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        let wall = began.elapsed().as_secs_f64();
        assert!(r.success, "{:?}", r.resolution);
        let t = r.timings;
        println!(
            "files_per_batch=200 resolve={resolve}: {} files ({} indexed, {} unsupported, {} errored, {} skipped), \
             {} nodes, {} edges, {} references; wall {wall:.2} s; scan {:.0} ms, extract {:.0} ms summed over \
             threads, write {:.0} ms, resolve {:.0} ms, total {:.0} ms",
            r.files_discovered,
            r.files_indexed,
            r.files_unsupported,
            r.files_errored,
            r.files_skipped,
            r.nodes_created,
            r.edges_created,
            r.references_stored,
            t.scan_ms,
            t.extract_ms,
            t.write_ms,
            t.resolve_ms,
            t.total_ms
        );
        println!("  resolution: {:?}", r.resolution);
        counts.push(store.counts().unwrap());
    }
    assert_eq!((counts[0].nodes, counts[0].files), (counts[1].nodes, counts[1].files));
    assert_eq!(counts[1].pending_references, 0);
}
