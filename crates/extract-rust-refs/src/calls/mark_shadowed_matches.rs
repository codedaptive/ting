//! `mark_shadowed_matches`: tells a source's own `matches!` apart from std's.

use super::{is_path_segment, RustToken, TokenKind};

/// Marks the name of each `matches!` invocation that names the source's own `macro_rules! matches`
/// `ShadowedMacro`: its arguments are all code, not std's scrutinee-pattern-guard. Runs on the flat lexed tokens,
/// before grouping, so a definition written in a comment or a string changes nothing.
/// - `std::matches!` and `core::matches!`, with or without a leading `::`, are std's: never marked.
/// - A bare `matches!` is marked only after a `macro_rules! matches` and before the bracket enclosing that
///   definition closes: `macro_rules!` textual scope. `#[macro_use]`, which carries the scope past the end of a
///   module, is not followed.
/// - Any other path (`crate::matches!`, `$crate::matches!`, `self::m::matches!`) is marked when the source defines
///   `macro_rules! matches` anywhere: path-based scope does not depend on order.
pub(crate) fn mark_shadowed_matches(source: &str, tokens: &mut [RustToken]) {
    let text = |token: &RustToken| &source[token.start..token.end];
    let defines_at = |at: usize| {
        at >= 2
            && text(&tokens[at - 2]) == "macro_rules"
            && text(&tokens[at - 1]) == "!"
            && text(&tokens[at]) == "matches"
    };
    if !(0..tokens.len()).any(defines_at) {
        return;
    }
    let mut depth = 0usize;
    // The bracket depth of each definition still in textual scope, innermost last.
    let mut live: Vec<usize> = Vec::new();
    let mut marked = Vec::new();
    for at in 0..tokens.len() {
        match tokens[at].kind {
            TokenKind::Open(_) => depth += 1,
            TokenKind::Close => {
                depth = depth.saturating_sub(1);
                live.retain(|&defined| defined <= depth);
            }
            _ if defines_at(at) => live.push(depth),
            TokenKind::Ident if text(&tokens[at]) == "matches" => {
                let invoked = tokens.get(at + 1).is_some_and(|next| text(next) == "!");
                let root = path_root(source, tokens, at);
                let shadowed = if root == at {
                    !live.is_empty()
                } else {
                    !matches!(text(&tokens[root]), "std" | "core")
                };
                if invoked && shadowed {
                    marked.push(at);
                }
            }
            _ => {}
        }
    }
    for at in marked {
        tokens[at].kind = TokenKind::ShadowedMacro;
    }
}

/// The index of the first segment of the path that ends at `tokens[name]`: `name` itself when it is not
/// qualified. A leading `::` is not a segment, so `::std::matches` has root `std`. A keyword is a segment only when
/// it is a path keyword (`crate`, `self`, `super`, `Self`); any other keyword before `::` ends the path, so
/// `return ::core::matches` has root `core`. `$crate` lexes as `Meta` but is a segment like `crate`; other
/// metavariables are not.
fn path_root(source: &str, tokens: &[RustToken], name: usize) -> usize {
    let text = |at: usize| &source[tokens[at].start..tokens[at].end];
    let mut root = name;
    while root >= 2
        && text(root - 1) == "::"
        && (is_path_segment(source, &tokens[root - 2])
            || (tokens[root - 2].kind == TokenKind::Meta && text(root - 2) == "$crate"))
    {
        root -= 2;
    }
    root
}
