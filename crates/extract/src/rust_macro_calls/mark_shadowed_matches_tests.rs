// codechi:test zit
//! Tests for `mark_shadowed_matches`.

use super::{lex_rust_tokens, mark_shadowed_matches, TokenKind};

/// The kind of each `matches` token in `source` after marking.
fn matches_kinds(source: &str) -> Vec<TokenKind> {
    let mut tokens = lex_rust_tokens(source);
    mark_shadowed_matches(source, &mut tokens);
    tokens
        .into_iter()
        .filter(|token| &source[token.start..token.end] == "matches")
        .map(|token| token.kind)
        .collect()
}

macro_rules! shadowing_scope_cases {
    ($( $name:ident: $source:expr => [$($kind:ident),* $(,)?]; )*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(matches_kinds($source), [$(TokenKind::$kind),*]);
            }
        )*
    };
}

shadowing_scope_cases! {
    shadowing_scope_definition_only_marks_later_bare_invocations:
        "matches!(a); macro_rules! matches { () => {} } matches!(b)"
        => [Ident, Ident, ShadowedMacro];
    shadowing_scope_std_is_never_marked:
        "macro_rules! matches { ($e:expr) => { $e } } fn f() { std::matches!(o, Some(V)) }"
        => [Ident, Ident];
    shadowing_scope_core_is_never_marked:
        "macro_rules! matches { ($e:expr) => { $e } } fn f() { core::matches!(o, Some(V)) }"
        => [Ident, Ident];
    shadowing_scope_absolute_std_is_never_marked:
        "macro_rules! matches { ($e:expr) => { $e } } fn f() { ::std::matches!(o, Some(V)) }"
        => [Ident, Ident];
    shadowing_scope_absolute_core_is_never_marked:
        "macro_rules! matches { ($e:expr) => { $e } } fn f() { ::core::matches!(o, Some(V)) }"
        => [Ident, Ident];
    shadowing_scope_bare_before_definition_is_not_marked:
        "fn f() { matches!(o, Some(V)) } macro_rules! matches { ($e:expr) => { $e } }"
        => [Ident, Ident];
    shadowing_scope_bare_after_definition_is_marked:
        "macro_rules! matches { ($e:expr) => { $e } } fn f() { matches!(o, Some(V)) }"
        => [Ident, ShadowedMacro];
    shadowing_scope_bare_after_enclosing_scope_is_not_marked:
        "fn a() { macro_rules! matches { ($e:expr) => { $e } } } fn b() { matches!(o, Some(x)) }"
        => [Ident, Ident];
    shadowing_scope_crate_path_with_later_definition_is_marked:
        "fn f() { crate::matches!(o, Some(V)) } macro_rules! matches { ($e:expr) => { $e } }"
        => [ShadowedMacro, Ident];
    shadowing_scope_dollar_crate_path_with_later_definition_is_marked:
        "fn f() { $crate::matches!(o, Some(V)) } macro_rules! matches { ($e:expr) => { $e } }"
        => [ShadowedMacro, Ident];
}

#[test]
fn without_a_local_definition_nothing_is_marked() {
    assert_eq!(
        matches_kinds("// macro_rules! matches {}\n\"macro_rules! matches\"; matches!(a)"),
        [TokenKind::Ident]
    );
}
