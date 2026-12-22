// codechi:test zut
use super::{pruned_scope::PrunedScope, ScopeIgnores};

#[test]
fn pruned_folder_matches_unnamed_key_or_named_ancestor() {
    let scope = PrunedScope {
        named: ["gen/".into()].into(),
        unnamed: [("src/".into(), 1)].into(),
    };
    for (parent, index, expected) in [("src/", 1, true), ("gen/sub/", 0, true), ("src/", 0, false)] {
        assert_eq!(scope.ignores_folder("twin/", &(parent.into(), index)), expected, "{parent}:{index}");
    }
}
