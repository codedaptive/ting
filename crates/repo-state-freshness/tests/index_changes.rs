mod support;

use repo_state_freshness::{changes_since_index, count_changes_since_index, ChangesSinceIndexOptions, PendingChangeCounts};
use shared::test_support::TempDir;
use std::time::Duration;
use store_handle::Store;
use graph_data::StoreBatch;

#[test]
fn index_changes() {
    let tmp = TempDir::new("index-contract");
    let root = tmp.join("main");
    std::fs::create_dir(&root).unwrap();
    let store = Store::open_writer(&tmp.join("index.db")).unwrap();
    let normal = ChangesSinceIndexOptions::default();
    assert_eq!(count_changes_since_index(&source_files::DiskSource, &root, &store, &normal.scan).unwrap(), PendingChangeCounts::default());
    assert_eq!(changes_since_index(&root, store.path(), &normal).unwrap(), Some(PendingChangeCounts::default()));
    let files = ["gone.rs", "changed.rs"].map(support::tracked);
    store
        .write_batch(&StoreBatch {
            files: &files,
            ..Default::default()
        })
        .unwrap();
    for name in ["new.rs", "changed.rs"] {
        std::fs::write(root.join(name), "fn now() {}").unwrap();
    }
    let options = ChangesSinceIndexOptions::default();
    let zero = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        ..Default::default()
    };
    let counts = PendingChangeCounts { added: 1, modified: 1, removed: 1 };
    assert_eq!(count_changes_since_index(&source_files::DiskSource, &root, &store, &options.scan).unwrap(), counts);
    assert_eq!(changes_since_index(&root, store.path(), &options).unwrap(), Some(counts));
    assert_eq!(changes_since_index(&root, store.path(), &zero).unwrap(), None);
    assert_eq!(count_changes_since_index(&source_files::DiskSource, &root, &store, &zero.scan).unwrap(), counts);
}
