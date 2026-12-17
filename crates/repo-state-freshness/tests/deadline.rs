use repo_state_freshness::*;
use shared::test_support::TempDir;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use store_handle::Store;

#[test]
fn changing_the_default_affects_only_future_probes_and_saturates() {
    let before = ChangesSinceIndexOptions::default();
    set_default_measurement_timeout(Duration::MAX);
    let after = ChangesSinceIndexOptions::default();
    set_default_measurement_timeout(before.timeout);
    assert_eq!(before.timeout, Duration::from_secs(8));
    assert_eq!(after.timeout, Duration::from_nanos(u64::MAX));
}

#[test]
fn zero_and_expired_budgets_answer_unknown_instead_of_a_partial_count() {
    let tmp = TempDir::new("deadline");
    let db = Store::open_writer(&tmp.join("db")).unwrap();
    let start = Instant::now();
    let calls = AtomicUsize::new(0);
    let clock = || start + Duration::from_secs(60 * calls.fetch_add(1, Ordering::Relaxed) as u64);
    let mut options = ChangesSinceIndexOptions {
        clock: &clock,
        timeout: Duration::ZERO,
        scan: Default::default(),
    };
    assert_eq!(changes_since_index(&tmp.path, db.path(), &options).unwrap(), None);
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    options.timeout = Duration::from_secs(30);
    assert_eq!(changes_since_index(&tmp.path, db.path(), &options).unwrap(), None);
    assert!(calls.load(Ordering::Relaxed) > 1);
    end_freshness_measurements();
}
