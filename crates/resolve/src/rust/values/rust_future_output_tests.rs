// codechi:test zit
//! Sibling unit tests of `rust_future_output`: an awaited future is the `Output` its type writes, through `Pin` and `Box`,
//! for `impl Future`, `dyn Future` and the boxed future aliases. A type that writes no output is no future value.

use super::rust_future_output::rust_future_output;
use crate::rust::types::RustWrittenType;

fn written(text: &str) -> RustWrittenType {
    RustWrittenType {
        text: text.into(),
        ..Default::default()
    }
}

#[test]
fn an_impl_future_gives_its_output() {
    assert_eq!(
        rust_future_output(written("impl Future<Output = Inner>"))
            .expect("the output")
            .text,
        "Inner"
    );
}

#[test]
fn a_pinned_boxed_dyn_future_gives_its_output() {
    let pinned = written("Pin<Box<dyn Future<Output = Inner>>>");
    assert_eq!(
        rust_future_output(pinned).expect("the output").text,
        "Inner"
    );
}

#[test]
fn a_boxed_future_alias_gives_its_single_argument() {
    assert_eq!(
        rust_future_output(written("BoxFuture<'a, Inner>"))
            .expect("the output")
            .text,
        "Inner"
    );
}

#[test]
fn a_plain_type_is_no_future() {
    assert!(rust_future_output(written("u8")).is_none());
}

/// Enhanced control: a future that writes no `Output` binding has no awaited value type to give.
#[test]
fn a_future_without_an_output_binding_has_no_output() {
    assert!(rust_future_output(written("impl Future<u8>")).is_none());
}
