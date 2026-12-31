// codechi:test zut
//! Sibling unit tests of `rust_trailing_call`: the callee and argument text of a value that ends in a call. Brackets in
//! the arguments are matched, and a value that does not end in a call has none.

use super::rust_trailing_call::rust_trailing_call;

#[test]
fn a_call_gives_its_callee_and_its_argument_text() {
    assert_eq!(rust_trailing_call("f(a, b)"), Some(("f", "a, b")));
}

#[test]
fn a_method_call_with_no_arguments_has_an_empty_argument_text() {
    assert_eq!(rust_trailing_call("x.clone()"), Some(("x.clone", "")));
}

#[test]
fn the_last_call_is_the_outer_one_and_its_arguments_keep_their_inner_call() {
    assert_eq!(
        rust_trailing_call("outer(inner(1))"),
        Some(("outer", "inner(1)"))
    );
}

#[test]
fn brackets_inside_the_arguments_are_matched() {
    assert_eq!(
        rust_trailing_call("v.get(vec[1])"),
        Some(("v.get", "vec[1]"))
    );
}

/// Enhanced control: an index is no call, so `x[0]` has no trailing call.
#[test]
fn an_index_is_no_trailing_call() {
    assert_eq!(rust_trailing_call("x[0]"), None);
}

#[test]
fn a_value_that_does_not_end_in_a_call_has_none() {
    assert_eq!(rust_trailing_call("a + b"), None);
    assert_eq!(rust_trailing_call("vec![1]"), None);
}
