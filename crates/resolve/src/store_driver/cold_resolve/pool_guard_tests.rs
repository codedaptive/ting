use super::{ColdPool, PoolGuard};
#[test]
fn driver_shutdown_on_unwind_sets_done() {
    let pool = ColdPool::default();
    let result = std::panic::catch_unwind(|| {
        let _guard = PoolGuard::Driver(&pool);
        panic!("progress");
    });
    assert!(result.is_err());
    assert!(pool.lock().done);
}
