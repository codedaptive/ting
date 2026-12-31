// codechi:test zit
use rusqlite::Connection;
use store::Store;

use crate::temp_dir::TempDir;

#[test]
fn clearing_vocab_advances_content_revision_only_when_rows_change() {
    let dir = TempDir::new("vocab-content-revision");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.set_metadata("content_revision", "40", 0).unwrap();
    Connection::open(dir.index()).unwrap().execute(
        "INSERT INTO name_segment_vocab (segment, name) VALUES ('parse', 'parseFile')",
        [],
    ).unwrap();
    store.clear_name_segment_vocab().unwrap();
    assert_eq!(store.content_revision().unwrap(), 41);
    store.clear_name_segment_vocab().unwrap();
    assert_eq!(store.content_revision().unwrap(), 41);
}
