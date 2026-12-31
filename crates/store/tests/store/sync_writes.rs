// codechi:test rit
//! The writes a sync makes, over a real file: a file replaced in one transaction is never seen half-replaced by a
//! second reader; resolution edges read by target name and turned back into references; parked references
//! re-opened; a writer with a short busy timeout failing fast with `is_busy` while another connection holds the lock.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ::shared::Edge;
use ::shared::Node;
use ::shared::UnresolvedReference;
use ::store::HideCauses;
use ::store::Store;
use ::store::StoreBatch;

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

/// Nodes per version of the replaced file: enough that a half-written file would show as a partial set.
const NODES: usize = 20;
/// Replaces the writer makes while the reader reads.
const REPLACES: usize = 200;

/// Version `v` of `a.rs`: `NODES` nodes `a.rs#v-i`, a call from each to `b0` in `b.rs`, its record with hash `v`.
fn version(v: &str) -> (Vec<Node>, Vec<Edge>) {
    let nodes: Vec<Node> = (0..NODES)
        .map(|i| {
            node(
                &format!("a.rs#{v}-{i}"),
                &format!("f{i}"),
                "a.rs",
                i as u32 * 5 + 1,
            )
        })
        .collect();
    let edges = nodes.iter().map(|n| call(&n.id, "b0", Some(2))).collect();
    (nodes, edges)
}

fn ids(v: &str) -> BTreeSet<String> {
    (0..NODES).map(|i| format!("a.rs#{v}-{i}")).collect()
}

fn write_version(store: &Store, v: &str, replace: bool) {
    let (nodes, edges) = version(v);
    let files = [file("a.rs", v)];
    let batch = StoreBatch {
        nodes: &nodes,
        edges: &edges,
        references: &[],
        files: &files,
    };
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
        .write_batch(&StoreBatch {
            nodes: &other,
            files: &other_files,
            ..StoreBatch::default()
        })
        .expect("write b.rs");
    write_version(&writer, "v0", false);
    let reader = Store::open_reader(&dir.index()).expect("open a reader");
    let (old, new) = (ids("v0"), ids("v1"));
    let done = AtomicBool::new(false);
    let reads = std::thread::scope(|scope| {
        let reading = scope.spawn(|| {
            let mut reads = 0;
            while !done.load(Ordering::Acquire) {
                let seen: BTreeSet<String> = reader
                    .nodes_by_file("a.rs")
                    .expect("read the nodes")
                    .into_iter()
                    .map(|n| n.id)
                    .collect();
                assert!(seen == old || seen == new, "a half-replaced file: {seen:?}");
                let record = reader.file_by_path("a.rs").expect("read the record");
                assert!(
                    record.is_some(),
                    "the file was absent between its delete and its write"
                );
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
    assert_eq!(
        (counts.nodes, counts.edges, counts.files),
        (NODES + 1, NODES, 2)
    );
}

/// `a.rs` (`caller`, calling `pct` in `b.rs` and in `c.rs`, and `util.greet`, unresolved), `b.rs` (`pct`, calling
/// `render`, unresolved), `c.rs` (another `pct`).
fn several_files(label: &str) -> (TempDir, Store) {
    let dir = TempDir::new(label);
    let store = Store::open_writer(&dir.index()).expect("open");
    let nodes = [
        node("a0", "caller", "a.rs", 1),
        node("b0", "pct", "b.rs", 1),
        node("c0", "pct", "c.rs", 1),
    ];
    let edges = [call("a0", "b0", Some(4)), call("a0", "c0", Some(5))];
    let references = [
        reference("a0", "util.greet", "a.rs"),
        reference("b0", "render", "b.rs"),
    ];
    let files = [file("a.rs", "a"), file("b.rs", "b"), file("c.rs", "c")];
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &references,
            files: &files,
        })
        .expect("write");
    (dir, store)
}

#[test]
fn stale_resolution_edges_go_back_to_pending_references() {
    let (_dir, store) = several_files("sync-writes-rebind");
    let found = store
        .resolution_edges_by_target_name(&["pct"], 500, None)
        .expect("read");
    let targets: Vec<&str> = found.iter().map(|e| e.edge.target.as_str()).collect();
    assert_eq!(targets, ["b0", "c0"]);
    assert!(found.iter().all(|e| e.source_file_path == "a.rs"));
    let back: Vec<UnresolvedReference> = found
        .iter()
        .map(|e| reference(&e.edge.source, "pct", &e.source_file_path))
        .collect();
    let ids: Vec<i64> = found.iter().map(|e| e.edge_id).collect();
    assert_eq!(
        store
            .replace_edges_with_references(&ids, &back, &HideCauses::new())
            .expect("replace"),
        2
    );
    let counts = store.counts().expect("counts");
    assert_eq!((counts.edges, counts.pending_references), (0, 4));
}

#[test]
fn parked_references_are_reopened_all_or_by_tail_across_files() {
    let (_dir, store) = several_files("sync-writes-requeue");
    let pending = store.pending_references_after(0, 10, None).expect("read");
    assert_eq!(store.park_references(&pending, &HideCauses::new()).expect("park"), 2);
    assert_eq!(
        store
            .requeue_parked_references(Some(&["greet"]))
            .expect("by tail"),
        1
    );
    let names: Vec<String> = store
        .pending_references_after(0, 10, None)
        .expect("read")
        .into_iter()
        .map(|r| r.reference_name)
        .collect();
    assert_eq!(names, ["util.greet"]);
    assert_eq!(store.requeue_parked_references(None).expect("all"), 1);
    assert_eq!(store.counts().expect("counts").pending_references, 2);
}

#[test]
fn replacing_one_file_leaves_the_others_and_their_references() {
    let (_dir, store) = several_files("sync-writes-replace");
    let nodes = [node("b1", "pct", "b.rs", 2)];
    let files = [file("b.rs", "b2")];
    let report = store
        .replace_file_rows(
            &["b.rs"],
            &StoreBatch {
                nodes: &nodes,
                files: &files,
                ..StoreBatch::default()
            },
        )
        .expect("replace");
    assert_eq!(report.deleted_nodes, 1);
    let counts = store.counts().expect("counts");
    // a0 -> b0 and b0's reference went; a0 -> c0 and a0's reference stay.
    assert_eq!(
        (counts.nodes, counts.edges, counts.pending_references),
        (3, 1, 1)
    );
}

#[test]
fn a_short_busy_timeout_fails_fast_and_says_busy() {
    let dir = TempDir::new("sync-writes-busy");
    Store::open_writer(&dir.index())
        .expect("create")
        .close()
        .expect("close");
    let store = Store::open_writer_with_busy_timeout(&dir.index(), Duration::from_millis(100))
        .expect("open with a short timeout");
    let raw = rusqlite::Connection::open(dir.index()).expect("a raw connection");
    raw.execute_batch("BEGIN IMMEDIATE")
        .expect("take the write lock");
    let started = Instant::now();
    let err = store
        .write_batch(&StoreBatch::default())
        .expect_err("the raw connection holds the lock");
    assert!(err.is_busy(), "{err:?}");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    raw.execute_batch("ROLLBACK").expect("free the lock");
    store
        .write_batch(&StoreBatch::default())
        .expect("the lock is free again");
}
