// codechi:test zut
use super::LockRemoval;

#[test]
fn the_outcomes_are_distinct() {
    let all = [
        LockRemoval::Removed,
        LockRemoval::Gone,
        LockRemoval::Changed,
        LockRemoval::Busy,
    ];
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate() {
            assert_eq!(i == j, a == b);
        }
    }
}
