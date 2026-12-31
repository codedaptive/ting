// codechi:test zut
use super::PendingChangeCounts;

#[test]
fn a_known_empty_count_is_zero_and_added_modified_removed_are_independent() {
    assert_eq!(PendingChangeCounts::default(), PendingChangeCounts { added: 0, modified: 0, removed: 0 });
    let original = PendingChangeCounts { added: 1, modified: 2, removed: 3 };
    let mut copy = original;
    copy.added += 1;
    assert_eq!(original, PendingChangeCounts { added: 1, modified: 2, removed: 3 });
    assert_eq!(copy, PendingChangeCounts { added: 2, modified: 2, removed: 3 });
}
