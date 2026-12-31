// codechi:test zut
use super::join_swift_composition_continuations::join_swift_composition_continuations as join;

#[test]
fn defer_fallback_join_preserves_unrelated_source() {
    let source = "class S {\n  let a = 1\n}\n";
    assert_eq!(join(source), source);
}

#[test]
fn defer_fallback_join_moves_each_continuation_without_changing_length_or_lines() {
    let source = "class S {\n    @A public typealias X = A.Client\n      & B.Client\n      & C.Client\n    let service: any P\n      & Q\n}\n";
    let expected = "class S {\n    @A public typealias X = A.Client&\n       B.Client&\n       C.Client\n    let service: any P&\n       Q\n}\n";
    let actual = join(source);
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), source.len());
    assert_eq!(actual.lines().count(), source.lines().count());
}

#[test]
fn defer_fallback_join_leaves_top_level_and_non_declaration_heads_untouched() {
    for source in ["typealias X = A\n    & B\n", "class C {\n  func f() {\n    mask\n      & 1\n  }\n}\n"] {
        assert_eq!(join(source), source);
    }
}

#[test]
fn defer_fallback_join_leaves_other_ampersand_operators_untouched() {
    let source = "func f() {\n  let ok = a\n    && b\n  let n = x\n    &+ y\n  foo(\n    &z)\n}\n";
    assert_eq!(join(source), source);
}

#[test]
fn defer_fallback_join_leaves_a_trailing_comment_untouched() {
    let source = "class C {\n  typealias X = A // comment\n    & B\n}\n";
    assert_eq!(join(source), source);
}

#[test]
fn defer_fallback_join_retains_crlf() {
    let source = "struct S {\r\n  typealias X = A\r\n    & B\r\n}\r\n";
    assert_eq!(join(source), "struct S {\r\n  typealias X = A&\r\n     B\r\n}\r\n");
}
