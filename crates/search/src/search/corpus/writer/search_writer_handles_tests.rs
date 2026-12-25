// codechi:test rit
use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use ::store::location::remove_database_files;

#[test]
fn closed_handles_are_opened_again_and_open_ones_are_kept() {
    let dir = TempDir::new("writer-handles");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let first = writer.handles().unwrap() as *const _;
    assert_eq!(writer.handles().unwrap() as *const _, first, "kept");
    writer.handles = None;
    remove_database_files(&writer.sidecar).unwrap();
    writer.handles().unwrap();
    assert!(writer.sidecar.is_file(), "opened again, and so created");
}
