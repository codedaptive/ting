use super::{cold_run_tests::reference, run_round::run_round, ColdPool};
use ::shared::EdgeKind;
#[test]
fn failed_pool_does_not_publish_another_round() {
    let refs = [reference(1, "helper", EdgeKind::Calls)];
    let pool = ColdPool::default();
    pool.lock().failed = true;
    assert!(run_round(&pool, &refs, &mut |_| {}).is_none());
    assert_eq!(pool.lock().round, 0);
}
