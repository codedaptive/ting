// codechi:test zut
use std::collections::BTreeSet;

use super::must_build_again;

#[test]
fn rebuilds_for_unreadable_parent_or_changed_scope() {
    for (paths, recorded, expected) in [
        (None, Some("now"), true),
        (Some(vec![]), None, false),
        (Some(vec![]), Some("old"), true),
        (Some(vec!["src/a.rs"]), Some("now"), false),
        (Some(vec![".gitignore"]), None, true),
        (Some(vec!["a.rs", "src/lib/.gitignore"]), Some("now"), true),
        (Some(vec!["ccting.json"]), None, true),
        (Some(vec!["src/ccting.json"]), None, false),
        (Some(vec!["other.gitignore"]), None, false),
        (Some(vec![".git/info/exclude"]), None, true),
        (Some(vec![".ccting/.gitignore"]), None, false),
        (Some(vec!["src/.codegraph-win/.gitignore"]), None, false),
    ] {
        let moved = paths.map(|paths| paths.into_iter().map(String::from).collect::<BTreeSet<_>>());
        assert_eq!(must_build_again(moved.as_ref(), recorded, "now"), expected, "{moved:?} {recorded:?}");
    }
}
