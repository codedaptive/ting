//! `macro_invocation_at`: the token-tree parts of a macro invocation that hold calls to read.

use super::{opens_generic, token_is, RustToken, TokenKind};

/// When `items[bang]` is the `!` of a macro invocation (`name!(..)`, `name![..]`, `name!{..}`) or of
/// `macro_rules! name {..}`, the token slices whose calls are read, and the index just past the invocation.
/// - `macro_rules!`: the right-hand side (transcriber) of each rule, never its left-hand pattern;
/// - std's `matches!`: the scrutinee before the first comma outside any group and any generic arguments, and the guard after
///   a top-level `if`; the pattern between them names constructors, not calls. A `matches!` that names the source's
///   own `macro_rules! matches` in scope (its name marked `ShadowedMacro`; `mark_shadowed_matches` has the scope
///   rule) is an ordinary macro;
/// - `routes!` and `catchers!`: nothing. The kernel reads a bare `routes!`/`catchers!` inside a function body; this
///   reader reads none of them, so no handler is counted twice;
/// - any other macro: its whole token tree.
pub(crate) fn macro_invocation_at<'t>(
    source: &str,
    items: &'t [RustToken],
    bang: usize,
) -> Option<(Vec<&'t [RustToken]>, usize)> {
    let name = items
        .get(bang.checked_sub(1)?)
        .filter(|token| matches!(token.kind, TokenKind::Ident | TokenKind::ShadowedMacro))?;
    if !token_is(source, items.get(bang), "!") {
        return None;
    }
    let is_group = |token: &&RustToken| matches!(token.kind, TokenKind::Group(_));
    if &source[name.start..name.end] == "macro_rules" {
        let named = items
            .get(bang + 1)
            .is_some_and(|token| token.kind == TokenKind::Ident);
        let rules_at = bang + 1 + usize::from(named);
        let rules = items.get(rules_at).filter(is_group)?;
        return Some((transcribers(source, &rules.children), rules_at + 1));
    }
    let body = &items.get(bang + 1).filter(is_group)?.children;
    let parts = match (&source[name.start..name.end], name.kind) {
        ("routes" | "catchers", _) => Vec::new(),
        ("matches", TokenKind::Ident) => matches_parts(source, body),
        _ => vec![body.as_slice()],
    };
    Some((parts, bang + 2))
}

/// Each rule is `(pattern) => {transcriber}`: the groups written right after `=>`.
fn transcribers<'t>(source: &str, rules: &'t [RustToken]) -> Vec<&'t [RustToken]> {
    rules
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(index, token)| {
            matches!(token.kind, TokenKind::Group(_))
                && token_is(source, rules.get(index - 1), "=>")
        })
        .map(|(_, token)| token.children.as_slice())
        .collect()
}

/// The scrutinee ends at the first comma outside generic arguments too, so `f::<A, B>()` stays whole. The
/// scrutinee is an expression, so only a `<` that `opens_generic` opens one: after `::`, after a type's name
/// following `as`, `:` or `->` (`x as Vec<u8>`, `|a: HashMap<K, V>| f(a)`), or inside generics already opened. A
/// comparison or shift (`a < b`, `x as usize + n < len`, `a << g()`) does not, and a `>` closes only what was
/// opened.
fn matches_parts<'t>(source: &str, body: &'t [RustToken]) -> Vec<&'t [RustToken]> {
    let mut depth = 0i32;
    let Some(comma) = (0..body.len()).find(|&at| {
        let opens = || opens_generic(source, body, at);
        match &source[body[at].start..body[at].end] {
            "<" if opens() => depth += 1,
            "<<" if opens() => depth += 2,
            ">" => depth = (depth - 1).max(0),
            ">>" => depth = (depth - 2).max(0),
            "," => return depth == 0,
            _ => {}
        }
        false
    }) else {
        return vec![body];
    };
    let guard = body[comma..]
        .iter()
        .position(|token| token.kind == TokenKind::Keyword && token_is(source, Some(token), "if"));
    let mut parts = vec![&body[..comma]];
    parts.extend(guard.map(|at| &body[comma + at + 1..]));
    parts
}
