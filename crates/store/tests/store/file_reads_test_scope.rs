// codechi:test zit
use store::{FileReads, Store, StoreBatch};

use crate::rows::file;
use crate::temp_dir::TempDir;

#[test]
fn test_scope_exposes_only_declared_paths_until_drop() {
    let dir = TempDir::new("file-reads-test-scope");
    let store = Store::open_writer(&dir.index()).unwrap();
    let mut unit = file("a.rs", "a");
    unit.test_level = Some("zut".into());
    let mut integration = file("b.rs", "b");
    integration.test_level = Some("zit".into());
    store
        .write_batch(&StoreBatch {
            files: &[unit, integration, file("c.rs", "c")],
            ..StoreBatch::default()
        })
        .unwrap();

    let paths = ["a.rs", "b.rs", "c.rs"];
    let guard = FileReads::test_scope(&store).unwrap();
    assert_eq!(paths.map(shared::is_declared_test), [true, true, false]);
    drop(guard);
    assert_eq!(paths.map(shared::is_declared_test), [false, false, false]);
}
