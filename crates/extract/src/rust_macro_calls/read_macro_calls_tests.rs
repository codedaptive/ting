// codechi:test zit
//! Tests for `read_macro_calls`.

use super::{group_rust_tokens, lex_rust_tokens, read_macro_calls};

fn calls(source: &str) -> Vec<(usize, String)> {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let mut out = Vec::new();
    read_macro_calls(source, &tree, &mut out);
    out
}

#[test]
fn reads_each_chain_at_its_own_head() {
    let expected =
        [(0, "f"), (6, "x.g"), (14, "crate::h")].map(|(byte, name)| (byte, name.to_string()));
    assert_eq!(calls("f(); !x.g(); &crate::h()"), expected);
}

#[test]
fn reads_nested_macros_and_groups_but_not_attributes_or_definition_names() {
    let names: Vec<_> = calls("#[cfg(a())] fn d(x: u8) { m!(e()) } struct S(u8); { g() }")
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(names, ["e", "g"]);
}

#[test]
fn a_name_after_a_path_separator_starts_no_chain() {
    assert_eq!(calls("<T as Tr>::f()"), Vec::<(usize, String)>::new());
}

#[test]
fn pattern_positions_are_not_calls() {
    let cases: &[(&str, &[&str])] = &[
        ("m!(impl Tr for S { fn f() { g() } })", &["g"]),
        ("m!(a | b(c))", &["b"]),
        ("m!(a as Mask<u8> | f(b) | g(c))", &["f", "g"]),
        ("m!(a as Mask<<u8 as Bits>::Repr> | f(b) | g(c))", &["f", "g"]),
        ("m!(a as Vec<Mask<<u8 as Bits>::Repr>> | f(b) | g(c))", &["f", "g"]),
        ("m!(a as *const Mask<u8> | f(b) | g(c))", &["f", "g"]),
        ("m!(a as ::core::Mask<u8> | f(b) | g(c))", &["f", "g"]),
        ("m!(a as $crate::Mask<u8> | f(b) | g(c))", &["f", "g"]),
        ("m!(x.await | y(z) | w())", &["y", "w"]),
        (
            "macro_rules! m { ($n:ident) => { fn $n(Wrap(x): Wrap) { g(x) } } }",
            &["g"],
        ),
        (
            "tokio::select! { v = rx.recv() => g(v), _ = sleep(d) => h() }",
            &["rx.recv", "g", "sleep", "h"],
        ),
        (
            "tokio::select! { Some(m) = rx.recv(), if on => g(m), _ = sleep(d) => h() }",
            &["rx.recv", "g", "sleep", "h"],
        ),
        ("m!(match x { | A => f(a), | B => g() })", &["f", "g"]),
        ("m!(match x { | A => f(), _ => |y| y })", &["f"]),
        ("m!(for P(x) in v() { g(x) })", &["v", "g"]),
        ("m!(v.map(|Wrap(x)| x))", &["v.map"]),
        ("macro_rules! m { () => { fn g(Wrap(x): Wrap) {} } }", &[]),
    ];
    let failures: Vec<_> = cases
        .iter()
        .filter_map(|(source, expected)| {
            let actual: Vec<_> = calls(source).into_iter().map(|(_, name)| name).collect();
            (actual != *expected).then(|| (*source, actual, *expected))
        })
        .collect();
    assert!(failures.is_empty(), "call mismatches: {failures:?}");
}
