// codechi:test zit
//! Tests for `pattern_regions`.

use super::{group_rust_tokens, lex_rust_tokens, pattern_regions};

/// The text of the tokens of `source`'s top-level list that lie in a pattern, joined by spaces.
fn pattern_text(source: &str) -> String {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let pattern = pattern_regions(source, &tree);
    tree.iter()
        .zip(pattern)
        .filter(|(_, inside)| *inside)
        .map(|(token, _)| &source[token.start..token.end])
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn an_arm_pattern_runs_to_its_arrow_and_stops_at_a_guard() {
    assert_eq!(
        pattern_text("Self::V(x) => f(x), _ => g()"),
        "Self :: V (x) _"
    );
    assert_eq!(
        pattern_text("Some(x) if c(x) => h(), None => i()"),
        "Some (x) None"
    );
    assert_eq!(pattern_text("A(x) | B(x) => f(x)"), "A (x) | B (x)");
}

#[test]
fn no_arm_without_an_arrow_before_the_next_separator() {
    assert_eq!(pattern_text("f(a), g(b)"), "");
    assert_eq!(pattern_text("a(x) | b; Some(g()) = o"), "");
}

#[test]
fn r2_rework_unit_arm_after_block_without_comma() {
    assert_eq!(
        pattern_text("Some(x) => { a() } Other(y) => b()"),
        "Some (x) Other (y)"
    );
}

#[test]
fn arm_pattern_after_if_else_block_without_comma() {
    assert_eq!(
        pattern_text("A => if c { 1 } else { 2 } B(x) => f(x)"),
        "A B (x)"
    );
}

#[test]
fn arm_pattern_after_nested_match_block_without_comma() {
    assert_eq!(
        pattern_text("A => match w { _ => 0 } B(x) => f(x)"),
        "A B (x)"
    );
}

#[test]
fn arm_pattern_after_block_starting_with_path_keyword() {
    assert_eq!(
        pattern_text("A => {} Self::V(x) => f(x)"),
        "A Self :: V (x)"
    );
}

#[test]
fn arm_pattern_after_block_starting_with_dollar_crate() {
    assert_eq!(
        pattern_text("A => {} $crate::V(x) => f(x)"),
        "A $crate :: V (x)"
    );
}

#[test]
fn arm_pattern_after_block_starting_with_ref_or_mut() {
    assert_eq!(pattern_text("A => {} ref x => f(x)"), "A ref x");
    assert_eq!(pattern_text("A => {} mut x => f(x)"), "A mut x");
}

#[test]
fn arm_pattern_excludes_if_else_body_calls() {
    assert_eq!(
        pattern_text("A => if c() { g() } else { h() }, _ => k()"),
        "A _"
    );
}

#[test]
fn arm_pattern_does_not_start_at_method_after_block() {
    assert_eq!(pattern_text("A => { x }.m(), B(x) => f(x)"), "A B (x)");
}

#[test]
fn a_let_pattern_runs_to_its_equals_sign_or_semicolon() {
    assert_eq!(
        pattern_text("if let Self::V(x) = e() { l(x) }"),
        "let Self :: V (x)"
    );
    assert_eq!(pattern_text("let a; b(c) == d"), "let a");
    assert_eq!(pattern_text("let x: u8 = y"), "let x : u8");
}
