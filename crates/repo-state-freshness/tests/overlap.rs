use repo_state_freshness::{changes_since_index, ChangesSinceIndexOptions};
use repo_state_freshness::PendingChangeCounts;
use shared::test_support::TempDir;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use store_handle::Store;

#[test]
fn a_zero_budget_joiner_inherits_the_first_scan_and_never_samples_its_own_clock() {
    let tmp = TempDir::new("shared-count");
    let root = tmp.join("project");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("added.rs"), "fn added() {}").unwrap();
    let path = tmp.join("index.db");
    let writer = Store::open_writer(&path).unwrap();
    let joined = AtomicBool::new(false);
    let calls = AtomicUsize::new(0);
    let clock = || {
        calls.fetch_add(1, Ordering::Relaxed);
        Instant::now()
    };
    let mut options = ChangesSinceIndexOptions {
        clock: &clock,
        timeout: Duration::ZERO,
        ..Default::default()
    };
    options.scan.exclude.push("added.rs".into());
    let alias = root.join("missing/..");
    let expected = PendingChangeCounts {
        added: 1,
        modified: 0,
        removed: 0,
    };
    let limit = Instant::now() + Duration::from_secs(15);
    std::thread::scope(|scope| {
        let owner = scope.spawn(|| {
            let reader = Store::open_reader(&path).unwrap();
            while !joined.load(Ordering::Acquire) && Instant::now() < limit {
                let answer = changes_since_index(&root, reader.path(), &Default::default()).unwrap();
                if let Some(counts) = answer {
                    assert_eq!(counts, expected);
                }
            }
        });
        // Only a join can answer a zero-budget call. Retry between scans without timing the worker.
        while Instant::now() < limit {
            let before = calls.load(Ordering::Relaxed);
            if let Some(counts) = changes_since_index(&alias, writer.path(), &options).unwrap() {
                joined.store(true, Ordering::Release);
                assert_eq!(counts, expected);
                assert_eq!(calls.load(Ordering::Relaxed), before);
                break;
            }
            std::thread::yield_now();
        }
        owner.join().unwrap();
    });
    assert!(joined.load(Ordering::Acquire));
}
