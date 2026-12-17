// codechi:test zit
//! Write, close, reopen and read; a second connection reads what the writer committed.

use ::store::Store;
use ::store::StoreBatch;

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

/// Writes two files' rows with one batch each and returns the writer.
fn write_two_files(dir: &TempDir) -> Store {
    let store = Store::open_writer(&dir.index()).expect("open the writer");
    let a_nodes = [
        node("a1", "parse", "src/a.rs", 1),
        node("a2", "emit", "src/a.rs", 9),
    ];
    let a_edges = [call("a1", "a2", Some(4)), call("a1", "b1", None)];
    let a_refs = [reference("a1", "io.write", "src/a.rs")];
    let a_files = [file("src/a.rs", "ha")];
    let b_nodes = [node("b1", "run", "src/b.rs", 1)];
    let b_files = [file("src/b.rs", "hb")];
    let batches = [
        StoreBatch {
            nodes: &a_nodes,
            edges: &a_edges,
            references: &a_refs,
            files: &a_files,
        },
        StoreBatch {
            nodes: &b_nodes,
            files: &b_files,
            ..StoreBatch::default()
        },
    ];
    for batch in &batches {
        store.write_batch(batch).expect("write a batch");
    }
    store
}

#[test]
fn what_is_written_reads_back_after_reopening() {
    let dir = TempDir::new("reopen");
    write_two_files(&dir).close().expect("close");
    let store = Store::open_writer(&dir.index()).expect("reopen");
    assert_eq!(
        store.node_by_id("a1").expect("read"),
        Some(node("a1", "parse", "src/a.rs", 1))
    );
    let out = store.edges_out("a1", &[]).expect("read");
    assert_eq!(out, [call("a1", "a2", Some(4)), call("a1", "b1", None)]);
    assert_eq!(
        store.file_by_path("src/b.rs").expect("read"),
        Some(file("src/b.rs", "hb"))
    );
    let pending = store.pending_references_after(0, 10, None).expect("read");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].reference_name, "io.write");
    assert!(pending[0].row_id.is_some());
}

#[test]
fn a_second_connection_reads_what_the_writer_commits() {
    let dir = TempDir::new("second-connection");
    let writer = write_two_files(&dir);
    let reader = Store::open_reader(&dir.index()).expect("open a reader");
    assert_eq!(reader.counts().expect("counts").nodes, 3);
    let callers: Vec<String> = reader
        .edges_in("b1", &[])
        .expect("read")
        .into_iter()
        .map(|e| e.source)
        .collect();
    assert_eq!(callers, ["a1"]);
    // The writer goes on; the open reader sees the new commit on its next read.
    writer.delete_file_rows("src/b.rs").expect("delete");
    assert!(reader.node_by_id("b1").expect("read").is_none());
    assert_eq!(reader.edges_in("b1", &[]).expect("read"), []);
    assert_eq!(reader.counts().expect("counts").files, 1);
}
