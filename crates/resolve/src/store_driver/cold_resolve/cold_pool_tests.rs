use super::ColdPool;
#[test]
fn shutdown_can_recover_state_after_lock_poisoning() {
    let pool = ColdPool::default();
    let _ = std::panic::catch_unwind(|| {
        let mut state = pool.lock();
        state.round = 3;
        panic!("locked");
    });
    assert_eq!(pool.lock().round, 3);
}
