use std::ops::Range;
use super::PATH_KEYWORDS;
use super::RustToken;
use super::TokenKind;
use super::keyword_at;
use super::skip_generic;
use super::token_in;
use super::type_start;
use super::unclosed_angle;

/// The `( .. )` group right after `fn <name>` (a name or a metavariable, `fn $name(..)`) and any `<..>` generics,
/// each as a one-token range. A `fn` with no name after it (the pointer type `fn(u8)`) has none. The generics are
/// passed over with `skip_generic`; the const-block calls it collects go to a scratch list and are dropped, since
/// this function only marks where patterns are.
pub(super) fn fn_parameters(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| {
            keyword_at(source, items, at, "fn")
                && items
                    .get(at + 1)
                    .is_some_and(|name| matches!(name.kind, TokenKind::Ident | TokenKind::Meta))
        })
        .map(|at| {
            if token_in(source, items, at + 2, &["<"]) {
                skip_generic(source, items, at + 2, &mut Vec::new())
            } else {
                at + 2
            }
        })
        .filter(|&open| {
            items
                .get(open)
                .is_some_and(|group| group.kind == TokenKind::Group(b'('))
        })
        .map(|open| open..open + 1)
        .collect()
}

/// The parameter lists of the closures written in `items`: a `|` that does not follow an operand
/// (`follows_operand`) opens a list, which ends at the next `|`. `||` is one token, an empty list. A closure
/// parameter list holds no `=>`, so a `|` whose list would reach a `=>`, or that finds no closing `|`, opens none
/// (a match arm's leading or-bar, `| A => f(a), | B => g()`), and the scan goes on from the next token. Scans left
/// to right, so a list's closing `|` is never read as opening another.
pub(super) fn closure_parameters(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    let mut regions = Vec::new();
    let mut at = 0;
    while at < items.len() {
        if token_in(source, items, at, &["|"]) && !follows_operand(source, items, at) {
            let close = (at + 1..items.len())
                .find(|&index| token_in(source, items, index, &["|", "=>"]))
                .filter(|&index| token_in(source, items, index, &["|"]));
            if let Some(close) = close {
                regions.push(at + 1..close);
                at = close;
            }
        }
        at += 1;
    }
    regions
}

/// Whether the token before `items[at]` ends an operand, so a `|` there is a bitwise or: a name, literal, group,
/// metavariable, path keyword (`self`, `Self`, `super`, `crate`), `await` (`x.await | y`), `?`, or a `>` or `>>`
/// closing the generic arguments of a type cast with `as` (`a as Mask<u8> | b`, `closes_cast_generic`).
fn follows_operand(source: &str, items: &[RustToken], at: usize) -> bool {
    let Some(previous) = at.checked_sub(1) else {
        return false;
    };
    match items[previous].kind {
        TokenKind::Ident | TokenKind::Literal | TokenKind::Meta | TokenKind::Group(_) => true,
        TokenKind::Keyword => {
            token_in(source, items, previous, PATH_KEYWORDS)
                || token_in(source, items, previous, &["await"])
        }
        _ => {
            token_in(source, items, previous, &["?"])
                || closes_cast_generic(source, items, previous)
        }
    }
}

/// Whether the `>` or `>>` at `items[close]` closes the generic arguments of a type written right after `as`: its
/// matching `<` (a `>>` closes two, so `a as Vec<Vec<u8>>` matches the outer `<`) follows a name, and walking back
/// over the rest of that type (`type_start`: its `seg::` path prefix, a leading `::`, `$crate`, pointer and
/// reference markers, lifetimes) the token before it is `as` (`a as *const ::core::Mask<u8> | b`). Only after
/// `as`: a type after `:`, `->` or `,` does not end an expression operand, and a `>` with no such `<` compares
/// (`a > b | c`).
fn closes_cast_generic(source: &str, items: &[RustToken], close: usize) -> bool {
    let inner = match &source[items[close].start..items[close].end] {
        ">" | ">>" => unclosed_angle(source, &items[..close]),
        _ => return false,
    };
    // A `>>` closes the found `<`, or a half-open `<<`'s remaining half, and the angle before it; a fully open `<<`
    // it closes alone.
    let open = match inner {
        Some(inner)
            if token_in(source, items, close, &[">>"])
                && (token_in(source, items, inner, &["<"])
                    || net_closes(source, &items[inner + 1..close]) > 0) =>
        {
            unclosed_angle(source, &items[..inner])
        }
        _ => inner,
    };
    let Some(name) = open.and_then(|open| open.checked_sub(1)) else {
        return false;
    };
    items[name].kind == TokenKind::Ident
        && type_start(source, items, name)
            .checked_sub(1)
            .is_some_and(|before| keyword_at(source, items, before, "as"))
}

/// The angles `tokens` close net of those they open: `>` counts 1, `>>` 2, `<` -1, `<<` -2. In the span after a `<<`
/// that `unclosed_angle` returned, positive means the tokens close one of its halves, leaving the other open.
fn net_closes(source: &str, tokens: &[RustToken]) -> isize {
    tokens
        .iter()
        .map(|token| match &source[token.start..token.end] {
            ">" => 1,
            ">>" => 2,
            "<" => -1,
            "<<" => -2,
            _ => 0,
        })
        .sum()
}
