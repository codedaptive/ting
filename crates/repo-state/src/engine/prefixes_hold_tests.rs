// codechi:test zut
use super::prefixes_hold::prefixes_hold;

#[test]
fn prefixes_hold_whole_components() {
    for (prefixes, path, expected) in [
        (vec!["inside".into()], "inside", true),
        (vec!["inside".into()], "inside/a.rs", true),
        (vec!["inside".into()], "insider/a.rs", false),
        (vec!["inside".into(), "outside".into()], "outside/c.rs", true),
        (vec!["".into()], "inside/deep/b.rs", true),
        (vec![], "top.rs", false),
    ] {
        assert_eq!(prefixes_hold(&prefixes, path), expected, "{prefixes:?} {path}");
    }
}
