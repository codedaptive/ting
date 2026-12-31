// codechi:test zut
use super::rust_join::rust_join;

#[test]
fn a_name_below_a_directory_or_the_root() {
    assert_eq!(rust_join("src", "a.rs"), "src/a.rs");
    assert_eq!(rust_join("", "lib.rs"), "lib.rs");
}
