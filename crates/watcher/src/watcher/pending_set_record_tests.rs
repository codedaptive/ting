// codechi:test zit
use super::pending_set::PendingSet;

#[test]
fn the_first_event_of_a_path_decides_whether_it_was_created() {
    let mut pending = PendingSet::default();
    pending.record("a.rs", true);
    pending.record("a.rs", false);
    pending.record("b.rs", false);
    pending.record("b.rs", true);
    assert_eq!(pending.paths.get("a.rs"), Some(&true));
    assert_eq!(pending.paths.get("b.rs"), Some(&false));
    assert_eq!(pending.paths.len(), 2);
}
