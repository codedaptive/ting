// codechi:test zut
//! `slash_basename`.

use super::slash_basename::slash_basename;

#[test]
fn takes_what_follows_the_last_slash_or_backslash() {
    assert_eq!(slash_basename("src/a/b.ts"), "b.ts");
    assert_eq!(slash_basename("src\\a\\b.ts"), "b.ts");
    assert_eq!(slash_basename("src\\a/b.ts"), "b.ts");
    assert_eq!(slash_basename("b.ts"), "b.ts");
    assert_eq!(slash_basename("src/"), "");
}
