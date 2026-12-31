// codechi:test zit
//! Sibling unit tests of `rust_tuple_field`: the indexed element of a written tuple, read through references. The element
//! drops the wrappers its tuple came through; an index past the tuple, or a value that is no tuple, has no element.

use super::rust_tuple_field::rust_tuple_field;
use crate::rust::types::RustWrittenType;

fn written(text: &str) -> RustWrittenType {
    RustWrittenType {
        text: text.into(),
        ..Default::default()
    }
}

#[test]
fn the_indexed_element_of_a_written_tuple_is_its_text() {
    let element = rust_tuple_field(&written("(u8, Inner)"), 1).expect("the second element");
    assert_eq!(element.text, "Inner");
}

#[test]
fn a_tuple_read_through_a_reference_is_read_at_the_same_index() {
    let element = rust_tuple_field(&written("&mut (u8, Inner)"), 0).expect("the first element");
    assert_eq!(element.text, "u8");
}

#[test]
fn an_index_past_the_tuple_has_no_element() {
    assert!(rust_tuple_field(&written("(u8, Inner)"), 2).is_none());
}

/// Enhanced control (wrapper drop): the element is not a `Box` value, even though its tuple was reached through one.
#[test]
fn the_element_drops_the_wrappers_its_tuple_came_through() {
    let tuple = RustWrittenType {
        text: "(u8, Inner)".into(),
        wrappers: vec!["Box".into()],
        ..Default::default()
    };
    let element = rust_tuple_field(&tuple, 1).expect("the second element");
    assert!(element.wrappers.is_empty(), "{:?}", element.wrappers);
}

#[test]
fn a_value_that_is_no_tuple_has_no_element() {
    assert!(rust_tuple_field(&written("Inner"), 0).is_none());
}
