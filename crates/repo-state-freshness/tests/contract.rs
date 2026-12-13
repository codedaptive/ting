mod support;

use repo_state_freshness::{ChangesSinceIndexOptions, IndexReader};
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
    repo_contract::index_changes(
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
