// codechi:test zut
use super::*;

#[test]
fn flag_names_follow_fork_order() {
    use SuspectFlag::*;
    let flags = [StdCollision, MissingImport, SeveralDefinitions, LowConfidence];
    assert_eq!(flags.iter().map(|f| f.as_str()).collect::<Vec<_>>(), ["std-collision", "missing-import", "several-definitions", "low-confidence"]);
}
