// codechi:test zut
use crate::discover::include_ignored_pattern_for;

#[test]
fn anchors_the_path_and_escapes_glob_characters() {
    assert_eq!(include_ignored_pattern_for("repos/a/"), "/repos/a/");
    assert_eq!(include_ignored_pattern_for("[draft]/x*/"), "/\\[draft]/x\\*/");
    assert_eq!(include_ignored_pattern_for("a?/"), "/a?/");
}
