// codechi:test zut
use super::ignored_prefix;

#[test]
fn matches_only_slash_terminated_prefixes() {
    for (rel, expected) in [
        ("a/b/c.rs", true),
        ("x/a/c.rs", false),
        ("a", false),
        ("a/", true),
        ("b/a/", false),
    ] {
        assert_eq!(ignored_prefix(rel, |prefix| prefix == "a/"), expected, "{rel}");
    }
}
