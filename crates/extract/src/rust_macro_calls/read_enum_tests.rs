// codechi:test zit
//! Tests for `read_enum`.

use super::{group_rust_tokens, lex_rust_tokens, read_enum};

/// The calls read from the enum at the start of `source`, and the text left after it.
fn read(source: &str) -> (Vec<String>, String) {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let mut out = Vec::new();
    let next = read_enum(source, &tree, 0, &mut out);
    let rest = tree[next..]
        .iter()
        .map(|token| &source[token.start..token.end])
        .collect::<Vec<_>>()
        .join(" ");
    (out.into_iter().map(|(_, name)| name).collect(), rest)
}

#[test]
fn tuple_and_struct_variants_name_no_call() {
    assert_eq!(
        read("enum E<T> { A(u8), B(Vec<T>), C { x: D(u8) } } after()"),
        (vec![], "after ()".to_string())
    );
}

#[test]
fn discriminants_are_read() {
    assert_eq!(read("enum E { A = f(), B = 2 }").0, ["f"]);
}

#[test]
fn an_enum_without_a_body_reads_nothing() {
    assert_eq!(read("enum").1, "");
}
