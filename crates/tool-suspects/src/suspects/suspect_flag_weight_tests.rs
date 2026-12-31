// codechi:test zut
use super::*;

#[test]
fn flag_weights_follow_fork_order() {
    use SuspectFlag::*;
    let flags = [StdCollision, MissingImport, SeveralDefinitions, LowConfidence];
    assert_eq!(flags.iter().map(|f| f.weight()).collect::<Vec<_>>(), [4, 3, 2, 1]);
}
