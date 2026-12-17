use repo_state_freshness::*;
use shared::test_support::TempDir;
use std::time::Instant;
use store_handle::Store;

#[test]
fn shutdown_settles_an_admitted_probe_as_unknown_and_allows_a_clean_restart() {
    let tmp = TempDir::new("shutdown");
    let db = Store::open_writer(&tmp.join("index.db")).unwrap();
    let root = tmp.join("repo");
    std::fs::create_dir(&root).unwrap();
    let clock = || {
        end_freshness_measurements();
        Instant::now()
    };
    let options = ChangesSinceIndexOptions {
        clock: &clock,
        ..Default::default()
    };
    assert_eq!(changes_since_index(&root, db.path(), &options).unwrap(), None);
    std::fs::write(root.join("after.rs"), "fn after() {}").unwrap();
    let answer = changes_since_index(&root, db.path(), &ChangesSinceIndexOptions::default()).unwrap();
    assert_eq!(answer.unwrap().added, 1);
    end_freshness_measurements();
}
