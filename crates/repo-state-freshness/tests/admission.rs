use repo_state_freshness::*;
use shared::test_support::TempDir;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use store_handle::Store;

#[test]
fn a_third_root_is_rejected_while_two_owners_can_still_count_inline() {
    let tmp = TempDir::new("admission");
    let path = tmp.join("index.db");
    let db = Store::open_writer(&path).unwrap();
    for name in ["a", "b", "c"] {
        std::fs::create_dir(tmp.join(name)).unwrap();
    }
    std::fs::write(tmp.join("c/new.rs"), "fn f() {}").unwrap();
    let first = AtomicBool::new(true);
    let second = AtomicBool::new(true);
    // The first clock sample comes after admission, before the worker can deliver its answer.
    let inner = || {
        if second.swap(false, Ordering::Relaxed) {
            let reader = Store::open_reader(&path).unwrap();
            let options = ChangesSinceIndexOptions::default();
            assert_eq!(changes_since_index(&tmp.join("c"), reader.path(), &options).unwrap(), None);
            assert_eq!(
                count_changes_since_index(&source_files::DiskSource, &tmp.join("c"), &reader, &options.scan)
                    .unwrap()
                    .added,
                1
            );
        }
        Instant::now()
    };
    let outer = || {
        if first.swap(false, Ordering::Relaxed) {
            let reader = Store::open_reader(&path).unwrap();
            let options = ChangesSinceIndexOptions {
                clock: &inner,
                ..Default::default()
            };
            assert!(changes_since_index(&tmp.join("b"), reader.path(), &options)
                .unwrap()
                .is_some());
        }
        Instant::now()
    };
    let options = ChangesSinceIndexOptions {
        clock: &outer,
        timeout: Duration::from_secs(30),
        ..Default::default()
    };
    assert!(changes_since_index(&tmp.join("a"), db.path(), &options).unwrap().is_some());
    assert!(!second.load(Ordering::Relaxed));
    end_freshness_measurements();
}
