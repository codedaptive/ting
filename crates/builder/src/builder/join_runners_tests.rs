// codechi:test zit
use super::builder_test_support::idle_shared_with;
use super::join_runners::join_runners;

#[test]
fn joins_and_counts_a_finished_runner() {
    let (shared, _) = idle_shared_with("join-runners", |_| {});
    let handle = std::thread::spawn(|| {});
    while !handle.is_finished() {
        std::thread::yield_now();
    }
    join_runners(&shared, vec![handle]);
    assert_eq!(shared.lock().runners_joined, 1);
}
