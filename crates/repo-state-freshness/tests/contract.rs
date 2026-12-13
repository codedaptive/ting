mod support;

use repo_state_freshness::ChangesSinceIndexOptions;
use source_index_api::{IndexChanges, PendingChangeCounts};
use source_index_reader::IndexReader;
use shared::test_repo::{git, TempDir};
use std::time::Duration;
use store::{Store, StoreBatch};

#[test]
fn index_changes() {
    let tmp = TempDir::new("index-contract");
    let root = tmp.join("main");
    std::fs::create_dir(&root).unwrap();
    git(&root, &["init", "-q"]);
    let store = Store::open_writer(&tmp.join("index.db")).unwrap();
    let normal = ChangesSinceIndexOptions::default();
    let empty = IndexReader { store: &store, options: &normal };
    assert_eq!(empty.count(&root).unwrap(), PendingChangeCounts::default());
    assert_eq!(empty.measure(&root).unwrap(), Some(PendingChangeCounts::default()));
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
    check(
        &IndexReader {
            store: &store,
            options: &options,
        },
        &IndexReader {
            store: &store,
            options: &zero,
        },
        &root,
    );
}

fn check<I: IndexChanges<Error = store::StoreError>>(reader: &I, expired: &I, root: &std::path::Path) {
    let counts = PendingChangeCounts { added: 1, modified: 1, removed: 1 };
    assert_eq!(reader.count(root).unwrap(), counts);
    assert_eq!(reader.measure(root).unwrap(), Some(counts));
    assert_eq!(expired.measure(root).unwrap(), None);
    assert_eq!(expired.count(root).unwrap(), counts);
}
