// codechi:test zit
use store::{FileWrites, Store, StoreBatch};

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

#[test]
fn reader_file_paths_follow_each_commit_that_changes_files() {
    let dir = TempDir::new("file-paths-memo");
    let path = dir.index();
    let writer = Store::open_writer(&path).unwrap();
    writer
        .write_batch(&StoreBatch {
            files: &[file("a.rs", "a"), file("c.rs", "c")],
            ..StoreBatch::default()
        })
        .unwrap();

    let reader = Store::open_reader(&path).unwrap();
    assert_eq!(reader.file_paths().unwrap(), ["a.rs", "c.rs"]);
    assert_eq!(reader.file_paths().unwrap(), ["a.rs", "c.rs"]);
    writer.set_metadata("branch", "main", 1).unwrap();
    assert_eq!(reader.file_paths().unwrap(), ["a.rs", "c.rs"]);

    let add_file = |path: &str, id: &str| {
        writer
            .write_batch(&StoreBatch {
                files: &[file(path, id)],
                nodes: &[node(id, id, path, 1)],
                ..StoreBatch::default()
            })
            .unwrap();
    };
    add_file("b.rs", "b");
    assert_eq!(reader.file_paths().unwrap(), ["a.rs", "b.rs", "c.rs"]);
    FileWrites::delete_file_rows(&writer, "c.rs").unwrap();
    assert_eq!(reader.file_paths().unwrap(), ["a.rs", "b.rs"]);

    let status = Store::open_status_reader(&path).unwrap();
    assert_eq!(status.file_paths().unwrap(), ["a.rs", "b.rs"]);
    add_file("d.rs", "d");
    assert_eq!(status.file_paths().unwrap(), ["a.rs", "b.rs", "d.rs"]);
    assert_eq!(writer.file_paths().unwrap(), ["a.rs", "b.rs", "d.rs"]);
}
