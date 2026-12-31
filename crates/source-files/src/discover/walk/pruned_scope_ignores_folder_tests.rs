// codechi:test zut
use super::{pruned_scope::PrunedScope, ScopeIgnores};

#[test]
fn pruned_named_folder_matches_only_named_prefixes() {
    for (name, rel, unnamed, expected) in [
        ("named ancestor", "gen/sub/", None, true),
        ("named folder", "gen/", None, true),
        ("outside named scope", "src/", None, false),
        ("unnamed twin only", "src/", Some(("src/".into(), 1)), false),
    ] {
        let scope = PrunedScope {
            named: ["gen/".into()].into(),
            unnamed: unnamed.into_iter().collect(),
        };
        assert_eq!(scope.ignores_named_folder(rel), expected, "{name}");
    }
}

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
