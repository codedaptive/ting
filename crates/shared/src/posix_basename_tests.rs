// codechi:test zut
//! `posix_basename`: Node's `path.posix.basename`.

use super::posix_basename;

#[test]
fn is_the_last_segment_without_trailing_slashes() {
    assert_eq!(posix_basename("src/a/b.ts"), "b.ts");
    assert_eq!(posix_basename("b.ts"), "b.ts");
    assert_eq!(posix_basename("src/a/"), "a");
    assert_eq!(posix_basename("/"), "");
    assert_eq!(posix_basename(""), "");
}
