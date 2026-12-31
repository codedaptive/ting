// codechi:test zut
use super::*;

#[test]
fn sorted_flags_come_out_in_fork_order() {
    use SuspectFlag::*;
    let set: std::collections::BTreeSet<_> = [LowConfidence, StdCollision, SeveralDefinitions, MissingImport].into();
    assert_eq!(set.into_iter().collect::<Vec<_>>(), [StdCollision, MissingImport, SeveralDefinitions, LowConfidence]);
}
