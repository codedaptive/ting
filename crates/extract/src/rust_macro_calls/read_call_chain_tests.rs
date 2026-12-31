// codechi:test zit
//! Tests for `read_call_chain`.

use super::{group_rust_tokens, lex_rust_tokens, read_call_chain};

/// The calls of the chain at the start of `source`, and the text left after it.
fn chain(source: &str) -> (Vec<(usize, String)>, String) {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let mut out = Vec::new();
    let next = read_call_chain(source, &tree, 0, &mut out);
    (
        out,
        tree[next..]
            .iter()
            .map(|token| &source[token.start..token.end])
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn names(source: &str) -> Vec<String> {
    chain(source).0.into_iter().map(|(_, name)| name).collect()
}

#[test]
fn every_call_of_a_chain_sits_at_its_head() {
    let (calls, rest) = chain("Foo::new().add(p).build().unwrap() + 1");
    let expected = [
        (0, "Foo::new"),
        (0, "Foo::new().add"),
        (0, "build"),
        (0, "unwrap"),
    ];
    assert_eq!(calls, expected.map(|(byte, name)| (byte, name.to_string())));
    assert_eq!(rest, "+ 1");
}

#[test]
fn chains_on_names_and_self_keep_fields_and_calls() {
    assert_eq!(names("x.a.b().m()"), ["x.a.b", "x.a.b().m"]);
    assert_eq!(
        names("self.store().put().get()"),
        ["self.store", "self.store().put", "self.store().put().get"]
    );
    assert_eq!(names("x.0.m::<u8>()"), ["x.0.m"]);
}

#[test]
fn index_try_and_await_make_the_method_bare_and_arguments_are_read() {
    assert_eq!(names("x[i()].m()"), ["i", "m"]);
    assert_eq!(names("x?.m()"), ["m"]);
    assert_eq!(names("x.await.m()"), ["m"]);
    assert_eq!(names("x.m(g(h()))"), ["x.m", "g", "h"]);
}

#[test]
fn methods_on_literals_and_metavariables_are_not_named() {
    assert_eq!(names("42.to_string().len()"), ["len"]);
    assert_eq!(names("$o.m(inner()).n()"), ["inner"]);
}

#[test]
fn stops_at_anything_that_is_not_a_link() {
    assert_eq!(chain("x.a { b }").1, "{ b }");
    assert_eq!(chain("x.a = b").1, "= b");
}
