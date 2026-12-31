// codechi:test zut
use super::paths_outside_prefixes;

#[test]
fn returns_the_paths_no_prefix_holds_in_input_order() {
    let paths = ["inside", "inside/a.rs", "inside/deep/b.rs", "insider/a.rs", "outside/c.rs", "top.rs"];
    for (prefixes, expected) in [
        (vec!["".into()], vec![]),
        (vec![], vec!["inside", "inside/a.rs", "inside/deep/b.rs", "insider/a.rs", "outside/c.rs", "top.rs"]),
        (vec!["inside".into()], vec!["insider/a.rs", "outside/c.rs", "top.rs"]),
        (vec!["top.rs".into()], vec!["inside", "inside/a.rs", "inside/deep/b.rs", "insider/a.rs", "outside/c.rs"]),
        (vec!["inside".into(), "outside".into()], vec!["insider/a.rs", "top.rs"]),
        (vec!["inside".into(), "inside/deep".into()], vec!["insider/a.rs", "outside/c.rs", "top.rs"]),
        (vec!["inside/deep".into()], vec!["inside", "inside/a.rs", "insider/a.rs", "outside/c.rs", "top.rs"]),
    ] {
        assert_eq!(paths_outside_prefixes(paths, &prefixes), expected, "{prefixes:?}");
    }
}
