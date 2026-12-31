// codechi:test zut
use super::rust_parent_dir::rust_parent_dir;

#[test]
fn the_part_before_the_last_slash() {
    assert_eq!(rust_parent_dir("src/sync/mod.rs"), "src/sync");
    assert_eq!(rust_parent_dir("lib.rs"), "");
}
