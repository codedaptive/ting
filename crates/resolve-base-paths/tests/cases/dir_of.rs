//! `dir_of` cuts at the last slash.

use resolve_base_paths::dir_of;

#[test]
fn the_directory_of_a_path() {
    assert_eq!(dir_of("a/b/c.ts"), "a/b");
    assert_eq!(dir_of("c.ts"), "");
    assert_eq!(dir_of(""), "");
}
