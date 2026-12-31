// codechi:test zit
//! Tests for `read_chain_root`.

use super::{group_rust_tokens, lex_rust_tokens, read_chain_root, CallReceiver};

/// The receiver the head at the start of `source` leaves, the text after it, and the calls read on the way.
fn root(source: &str) -> (CallReceiver, String, Vec<(usize, String)>) {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let mut out = Vec::new();
    let (receiver, next) = read_chain_root(source, &tree, 0, &mut out);
    let rest = tree[next..]
        .iter()
        .map(|token| &source[token.start..token.end])
        .collect::<Vec<_>>()
        .join(" ");
    (receiver, rest, out)
}

fn call(byte: usize, name: &str) -> (usize, String) {
    (byte, name.to_string())
}

#[test]
fn a_path_call_is_named_without_turbofish_and_becomes_a_path_receiver() {
    assert_eq!(
        root("Vec::<u8>::with_capacity(n()) .x"),
        (
            CallReceiver::PathCall("Vec::with_capacity".into()),
            ". x".into(),
            vec![call(0, "Vec::with_capacity"), call(25, "n")]
        )
    );
    assert_eq!(
        root("$crate::a::f()").0,
        CallReceiver::PathCall("crate::a::f".into())
    );
    assert_eq!(root("$crate::a::f()").2, vec![call(0, "crate::a::f")]);
}

#[test]
fn a_one_segment_call_is_named_and_leaves_an_other_receiver() {
    assert_eq!(
        root("f(x) .m"),
        (CallReceiver::Other, ". m".into(), vec![call(0, "f")])
    );
}

#[test]
fn names_and_self_without_a_call_are_roots_and_other_paths_are_other() {
    assert_eq!(root("x .m").0, CallReceiver::Root("x".into()));
    assert_eq!(root("self .m").0, CallReceiver::Root("self".into()));
    assert_eq!(root("A::B .m").0, CallReceiver::Other);
    assert_eq!(root("Self .m").0, CallReceiver::Other);
}

#[test]
fn literals_groups_macros_and_metavariables() {
    assert_eq!(root("\"s\" .len").0, CallReceiver::Literal);
    assert_eq!(
        root("(f()) .m"),
        (CallReceiver::Other, ". m".into(), vec![call(1, "f")])
    );
    assert_eq!(
        root("vec![g()] .len"),
        (CallReceiver::Other, ". len".into(), vec![call(5, "g")])
    );
    assert_eq!(
        root("$f(h())"),
        (
            CallReceiver::Metavariable,
            String::new(),
            vec![call(3, "h")]
        )
    );
    assert_eq!(root("$o .m").0, CallReceiver::Metavariable);
}

#[test]
fn root_calls_are_named_even_before_pattern_like_punctuation() {
    assert_eq!(root("Some(g()) = o").2, vec![call(0, "Some"), call(5, "g")]);
    assert_eq!(root("Ok(g()) => 1").2, vec![call(0, "Ok"), call(3, "g")]);
    assert_eq!(root("A(g()) | B").2, vec![call(0, "A"), call(2, "g")]);
    assert_eq!(root("Some(1) == x").2, vec![call(0, "Some")]);
    assert_eq!(root("Some(1) || x").2, vec![call(0, "Some")]);
    assert_eq!(root("FnMut(u8)").2, vec![]);
    assert_eq!(root("std::ops::Fn(u8)").2, vec![]);
    assert_eq!(root("custom::Fn(u8)").2, vec![call(0, "custom::Fn")]);
}
