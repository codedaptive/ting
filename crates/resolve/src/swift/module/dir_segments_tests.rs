// codechi:test zut
//! The directory segments of a path.

use super::dir_segments::dir_segments;

#[test]
fn both_separators_and_no_file_name() {
    assert_eq!(dir_segments("Sources/Core/A.swift"), ["Sources", "Core"]);
    assert_eq!(dir_segments("Sources\\Core\\A.swift"), ["Sources", "Core"]);
    assert_eq!(dir_segments("/a//b/c.swift"), ["a", "b"]);
}

#[test]
fn a_bare_file_has_none() {
    assert!(dir_segments("A.swift").is_empty());
    assert!(dir_segments("").is_empty());
}
