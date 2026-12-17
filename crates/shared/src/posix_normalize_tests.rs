// codechi:test zut
//! Node's `path.posix.normalize`, as the fork's Dart library paths and `affected` arguments use it.

use super::posix_normalize::posix_normalize;

#[test]
fn zut_dot_and_double_dot_segments_resolve() {
    assert_eq!(posix_normalize("lib/./src/../a.dart"), "lib/a.dart");
    assert_eq!(posix_normalize("./lib//a.dart"), "lib/a.dart");
}

#[test]
fn zut_double_dot_past_the_start_stays_unless_absolute() {
    assert_eq!(posix_normalize("lib/../../x"), "../x");
    assert_eq!(posix_normalize("/../x"), "/x");
}

#[test]
fn zut_empty_results_are_dot_or_root() {
    assert_eq!(posix_normalize("a/.."), ".");
    assert_eq!(posix_normalize("a/../"), "./");
    assert_eq!(posix_normalize(""), ".");
    assert_eq!(posix_normalize("/a/.."), "/");
    assert_eq!(posix_normalize("/"), "/");
}

#[test]
fn zut_leading_and_trailing_slashes_stay() {
    assert_eq!(posix_normalize("pkgs/a/"), "pkgs/a/");
    assert_eq!(posix_normalize("/root//src/./a.rs"), "/root/src/a.rs");
}
