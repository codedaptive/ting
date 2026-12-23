// codechi:test zut
use super::layer_commit_moved;

#[test]
fn layer_commit_moved_compares_the_recorded_parent_commit() {
    for (name, recorded, commit, expected) in [
        ("same commit", Some("abc"), "abc", false),
        ("different commit", Some("abc"), "def", true),
        ("no commit recorded", None, "def", false),
    ] {
        assert_eq!(layer_commit_moved(recorded, commit), expected, "{name}");
    }
}
