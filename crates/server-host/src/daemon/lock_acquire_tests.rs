// codechi:test zut
use super::LockAcquire;

#[test]
fn a_taken_lock_with_nothing_readable_differs_from_an_acquired_one() {
    let taken = LockAcquire::Taken {
        existing: None,
        contents: None,
    };
    assert_ne!(taken, LockAcquire::Acquired);
    assert_eq!(taken.clone(), taken);
}
