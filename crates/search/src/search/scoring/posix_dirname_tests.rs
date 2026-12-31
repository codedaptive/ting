// codechi:test zut
//! `posix_dirname`: Node's `path.posix.dirname`.

use super::posix_dirname::posix_dirname;

#[test]
fn is_everything_before_the_last_segment() {
    assert_eq!(posix_dirname("src/a/b.ts"), "src/a");
    assert_eq!(posix_dirname("b.ts"), ".");
    assert_eq!(posix_dirname("/b.ts"), "/");
    assert_eq!(posix_dirname("src/a/"), "src");
    assert_eq!(posix_dirname("a//b"), "a/");
    assert_eq!(posix_dirname("//a"), "//");
    assert_eq!(posix_dirname(""), ".");
}
