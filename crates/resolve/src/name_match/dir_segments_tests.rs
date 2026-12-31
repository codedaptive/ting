// codechi:test zut
//! `dir_segments` drops the file name.

use super::dir_segments::dir_segments;

#[test]
fn the_file_name_is_dropped() {
    assert_eq!(dir_segments("a/b/c.ts"), ["a", "b"]);
    assert!(dir_segments("c.ts").is_empty());
}
