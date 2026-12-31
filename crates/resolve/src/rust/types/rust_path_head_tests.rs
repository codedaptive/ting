// codechi:test zut
//! Sibling unit tests of `rust_path_head`: a written type's path, last name and type arguments. A path segment that is not an
//! identifier, or text after the closing bracket, is no type head.

use super::rust_path_head::rust_path_head;

#[test]
fn a_path_head_splits_its_module_path_its_name_and_its_arguments() {
    assert_eq!(
        rust_path_head("crate::Worker<T>"),
        Some((
            vec!["crate".to_string()],
            "Worker".to_string(),
            "T".to_string()
        ))
    );
}

#[test]
fn a_bare_name_with_nested_arguments_keeps_them_whole() {
    assert_eq!(
        rust_path_head("Vec<Option<u8>>"),
        Some((vec![], "Vec".to_string(), "Option<u8>".to_string()))
    );
}

#[test]
fn a_path_with_no_arguments_has_no_arguments() {
    assert_eq!(
        rust_path_head("std::fmt::Display"),
        Some((
            vec!["std".to_string(), "fmt".to_string()],
            "Display".to_string(),
            String::new()
        ))
    );
}

/// Enhanced control (trailing text): text after the closing bracket is no bare head, so the head is refused.
#[test]
fn text_after_the_closing_bracket_is_no_head() {
    assert!(rust_path_head("Worker<T> extra").is_none());
}

/// Enhanced control (not a path): a reference or a space-separated text is no path segment.
#[test]
fn a_segment_that_is_not_an_identifier_is_no_head() {
    assert!(rust_path_head("&u8").is_none());
    assert!(rust_path_head("a b").is_none());
}
