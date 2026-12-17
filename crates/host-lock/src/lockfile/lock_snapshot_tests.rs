// codechi:test zut
use super::LockSnapshot;

#[test]
fn the_same_lock_is_the_same_bytes_in_the_same_file() {
    let a = LockSnapshot {
        raw: "x".into(),
        dev: 1,
        ino: 2,
    };
    assert_eq!(a, a.clone());
    assert_ne!(
        a,
        LockSnapshot {
            raw: "y".into(),
            ..a.clone()
        }
    );
    assert_ne!(
        a,
        LockSnapshot {
            ino: 3,
            ..a.clone()
        }
    );
}
