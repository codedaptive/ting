// codechi:test zit
//! Flags written as `None` read back as `Some(false)`: a node's `is_exported`, `is_async`, `is_static`,
//! `is_abstract` (stored 1 or 0 and read `== 1`, the fork's convention) and a file's `generated` (the store always
//! holds a known value; `FileRecord::generated`'s doc says so).

use ::store::Store;
use ::store::StoreBatch;

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

#[test]
fn none_flags_read_back_as_some_false_through_a_reader() {
    let dir = TempDir::new("unknown-flags");
    let mut unknown = node("n1", "run", "src/a.rs", 1);
    unknown.is_exported = None;
    unknown.is_async = None;
    unknown.is_static = None;
    unknown.is_abstract = None;
    let mut record = file("src/a.rs", "ha");
    record.generated = None;
    let writer = Store::open_writer(&dir.index()).expect("open the writer");
    writer
        .write_batch(&StoreBatch {
            nodes: &[unknown],
            files: &[record],
            ..StoreBatch::default()
        })
        .expect("write");
    writer.close().expect("close");

    let reader = Store::open_reader(&dir.index()).expect("open a reader");
    let read = reader.node_by_id("n1").expect("read").expect("the node");
    assert_eq!(
        (
            read.is_exported,
            read.is_async,
            read.is_static,
            read.is_abstract
        ),
        (Some(false), Some(false), Some(false), Some(false))
    );
    let record = reader
        .file_by_path("src/a.rs")
        .expect("read")
        .expect("the file");
    assert_eq!(record.generated, Some(false));
}
