// codechi:test zut
use std::sync::TryLockError;

#[test]
fn exported_lock_guards_the_shared_probes_mutex() {
    let _guard = crate::measurement_test_lock();
    assert!(matches!(
        super::measurement_test_lock::PROBES.try_lock(),
        Err(TryLockError::WouldBlock)
    ));
}
