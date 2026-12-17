// codechi:test zit
//! Sibling unit tests of `rust_unwrapped`: each unwrap takes the first argument of an `Option` or `Result`, and nothing
//! else can be unwrapped. Zero unwraps keep the type as written.

use super::rust_unwrapped::rust_unwrapped;
use crate::rust::types::RustWrittenType;

fn written(text: &str) -> RustWrittenType {
    RustWrittenType {
        text: text.into(),
        ..Default::default()
    }
}

#[test]
fn an_option_unwraps_to_its_payload() {
    assert_eq!(
        rust_unwrapped(written("Option<Inner>"), 1)
            .expect("the payload")
            .text,
        "Inner"
    );
}

#[test]
fn a_result_unwraps_to_its_first_argument() {
    assert_eq!(
        rust_unwrapped(written("Result<Inner, Error>"), 1)
            .expect("the success type")
            .text,
        "Inner"
    );
}

#[test]
fn two_unwraps_peel_two_layers() {
    assert_eq!(
        rust_unwrapped(written("Result<Option<Inner>, Error>"), 2)
            .expect("the inner payload")
            .text,
        "Inner"
    );
}

#[test]
fn zero_unwraps_keep_the_type_as_written() {
    assert_eq!(
        rust_unwrapped(written("Vec<Inner>"), 0)
            .expect("the same type")
            .text,
        "Vec<Inner>"
    );
}

/// Enhanced control: a `Vec` is no `Option` or `Result`, so a `?` on it has no value type.
#[test]
fn a_type_that_is_neither_option_nor_result_cannot_be_unwrapped() {
    assert!(rust_unwrapped(written("Vec<Inner>"), 1).is_none());
}

#[test]
fn unwrapping_past_the_payload_has_no_type() {
    assert!(rust_unwrapped(written("Option<Inner>"), 2).is_none());
}
