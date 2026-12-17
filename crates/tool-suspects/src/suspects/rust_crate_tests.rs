// codechi:test zit
use super::*;

#[test]
fn rust_crate_uses_normalized_paths_longest_prefix_and_root() {
    let members = cargo_members(&[("root".into(), ".".into()), ("outer".into(), "a".into()), ("inner-pkg".into(), "a/b".into())]);
    let nested = rust_crate("a\\b\\src\\lib.rs", &members).unwrap();
    assert_eq!((nested.id.as_str(), nested.name.as_str()), ("a/b", "inner_pkg"));
    let outer = rust_crate("a/src/lib.rs", &members).unwrap();
    assert_eq!((outer.id.as_str(), outer.name.as_str()), ("a", "outer"));
    let root = rust_crate("elsewhere/file.rs", &members).unwrap();
    assert_eq!((root.id.as_str(), root.name.as_str()), ("", "root"));
    assert!(rust_crate("elsewhere/file.rs", &members[..2]).is_none());
}

#[test]
fn a_directory_prefix_without_a_slash_is_not_the_crate() {
    let members = cargo_members(&[("ab".into(), "ab".into())]);
    assert!(rust_crate("abc/src/lib.rs", &members).is_none());
    assert!(rust_crate("ab", &members).is_none());
}
