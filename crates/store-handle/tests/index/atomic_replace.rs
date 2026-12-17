use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};

use ::shared_model::Edge;
use ::shared_model::Node;

use graph_data::StoreBatch;
use store_handle::Store;

use crate::rows::{call, file, node};
use crate::temp_dir::TempDir;

/// Nodes per version of the replaced file: enough that a half-written file would show as a partial set.
const NODES: usize = 20;
/// Replaces the writer makes while the reader reads.
const REPLACES: usize = 200;

/// Version `v` of `a.rs`: `NODES` nodes `a.rs#v-i`, a call from each to `b0` in `b.rs`, its record with hash `v`.
fn version(v: &str) -> (Vec<Node>, Vec<Edge>) {
    let nodes: Vec<Node> =
        (0..NODES).map(|i| node(&format!("a.rs#{v}-{i}"), &format!("f{i}"), "a.rs", i as u32 * 5 + 1)).collect();
    let edges = nodes.iter().map(|n| call(&n.id, "b0", Some(2))).collect();
    (nodes, edges)
}

fn ids(v: &str) -> BTreeSet<String> {
    (0..NODES).map(|i| format!("a.rs#{v}-{i}")).collect()
}

fn write_version(store: &Store, v: &str, replace: bool) {
    let (nodes, edges) = version(v);
    let files = [file("a.rs", v)];
    let batch = StoreBatch { nodes: &nodes, edges: &edges, references: &[], files: &files };
    if replace {
        store.replace_file_rows(&["a.rs"], &batch).expect("replace");
    } else {
        store.write_batch(&batch).expect("write");
    }
}

#[test]
fn a_second_reader_never_sees_a_half_replaced_file() {
    let dir = TempDir::new("sync-writes-visibility");
    let writer = Store::open_writer(&dir.index()).expect("open the writer");
    let other = [node("b0", "target", "b.rs", 1)];
    let other_files = [file("b.rs", "b")];
    writer
        .write_batch(&StoreBatch { nodes: &other, files: &other_files, ..StoreBatch::default() })
        .expect("write b.rs");
    write_version(&writer, "v0", false);
    let reader = Store::open_reader(&dir.index()).expect("open a reader");
    let (old, new) = (ids("v0"), ids("v1"));
    let done = AtomicBool::new(false);
    let reads = std::thread::scope(|scope| {
        let reading = scope.spawn(|| {
            let mut reads = 0;
            while !done.load(Ordering::Acquire) {
                let seen: BTreeSet<String> =
                    reader.nodes_by_file("a.rs").expect("read the nodes").into_iter().map(|n| n.id).collect();
                assert!(seen == old || seen == new, "a half-replaced file: {seen:?}");
                let record = reader.file_by_path("a.rs").expect("read the record");
                assert!(record.is_some(), "the file was absent between its delete and its write");
                let into = reader.edges_into(&["b0"], &[]).expect("read the edges");
                assert_eq!(into.len(), NODES, "edges into b0 half-replaced");
                reads += 1;
            }
            reads
        });
        for round in 0..REPLACES {
            write_version(&writer, if round % 2 == 0 { "v1" } else { "v0" }, true);
        }
        done.store(true, Ordering::Release);
        reading.join().expect("the reader")
    });
    assert!(reads > 0);
    let counts = reader.counts().expect("counts");
    assert_eq!((counts.nodes, counts.edges, counts.files), (NODES + 1, NODES, 2));
}
