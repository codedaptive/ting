//! `pattern_regions`: which tokens of one token list are pattern text, where no call is written.

use std::ops::Range;

use super::{
    closure_parameters, fn_parameters, keyword_at, token_in, RustToken, TokenKind, PATH_KEYWORDS,
};

/// For each token of `items` (one group's direct children), whether it lies in a pattern. Five positions hold one:
/// - a match arm's pattern: from an arm start (the list start, right after a `,` or `;`, or right after an arm body
///   that ends in a block with no comma, `after_block_arm`) up to the first of the arm's `=>`, a guard `if`, or a
///   `=`. An arm exists only when its `=>` comes before the next `;` or the next `,` not directly followed by the
///   keyword `if`, so `f(a), g(b)` holds no pattern. A `, if` is a `select!` precondition
///   (`Some(m) = rx.recv(), if on => g(m)`): it does not end the search for `=>`, and the pattern still ends at the
///   first `=` or guard `if`, so the future and the precondition are code. The lexer reads `==`, `=>`, `<=`, `>=`,
///   `!=` and `..=` as one token each, so a lone `=` cannot occur in a match pattern: it ends only a `select!` arm's
///   pattern (`v = rx.recv() => g(v)`), whose future after it is code;
/// - a `let` pattern (`let`, `if let`, `while let`): from `let` up to the first `=` or `;`;
/// - a `for` binding: after a `for` not followed by `<`, the tokens up to an `in` that comes before any `{ .. }`
///   group or `;`. With none (`impl Tr for S { .. }`, `for<'a>`) there is no binding;
/// - closure parameters (`closure_parameters`);
/// - fn parameters (`fn_parameters`).
///
/// A group inside a pattern is pattern too: `(Some(a), _)` names no call. Accepted limits: a `for` binding written
/// with a struct pattern (`for S { f: Wrap(x) } in v()`) is not seen, since its `{ .. }` ends the search; a call
/// written in a fn parameter's type (an array length) is not read.
pub(crate) fn pattern_regions(source: &str, items: &[RustToken]) -> Vec<bool> {
    let mut pattern = vec![false; items.len()];
    [
        arm_patterns,
        let_patterns,
        for_bindings,
        closure_parameters,
        fn_parameters,
    ]
    .into_iter()
    .flat_map(|regions| regions(source, items))
    .for_each(|region| pattern[region].fill(true));
    pattern
}

fn arm_patterns(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| {
            at == 0
                || token_in(source, items, at - 1, &[",", ";"])
                || after_block_arm(source, items, at)
        })
        .filter_map(|start| {
            let end = (start..items.len()).find(|&at| {
                token_in(source, items, at, &["=>", ";"])
                    || (token_in(source, items, at, &[","])
                        && !keyword_at(source, items, at + 1, "if"))
            })?;
            token_in(source, items, end, &["=>"]).then(|| {
                let stop = (start..end)
                    .find(|&at| {
                        keyword_at(source, items, at, "if") || token_in(source, items, at, &["="])
                    })
                    .unwrap_or(end);
                start..stop
            })
        })
        .collect()
}

fn let_patterns(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| keyword_at(source, items, at, "let"))
        .map(|start| {
            let end = (start..items.len())
                .find(|&at| token_in(source, items, at, &["=", ";"]))
                .unwrap_or(items.len());
            start..end
        })
        .collect()
}

fn for_bindings(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| {
            keyword_at(source, items, at, "for") && !token_in(source, items, at + 1, &["<"])
        })
        .filter_map(|start| {
            let end = (start + 1..items.len()).find(|&at| {
                keyword_at(source, items, at, "in")
                    || items[at].kind == TokenKind::Group(b'{')
                    || token_in(source, items, at, &[";"])
            })?;
            keyword_at(source, items, end, "in").then_some(start + 1..end)
        })
        .collect()
}

/// Whether an arm starts at `items[at]` right after a `{ .. }` block that ends the previous arm's body without a
/// comma: `A => {} B(x)`, `A => if c { 1 } else { 2 } B(x)`, `A => match w { .. } B(x)`. A `=>` must come before the
/// block with no `,` or `;` between them, and `items[at]` must start a pattern (a name other than `else`, `_`
/// included; a path keyword `self`, `Self`, `super`, `crate` or `$crate`; `ref` or `mut`; a literal; a `(` or `[`
/// group; `&`, `|` or `::`; `as` is a keyword, never a name), so `{ 1 } else` and `{ x }.m()` start nothing.
fn after_block_arm(source: &str, items: &[RustToken], at: usize) -> bool {
    let Some(block) = at.checked_sub(1) else {
        return false;
    };
    let starts_pattern = match items[at].kind {
        TokenKind::Ident => !token_in(source, items, at, &["else"]),
        TokenKind::Keyword => {
            token_in(source, items, at, PATH_KEYWORDS)
                || token_in(source, items, at, &["ref", "mut"])
        }
        TokenKind::Meta => token_in(source, items, at, &["$crate"]),
        TokenKind::Literal | TokenKind::Group(b'(') | TokenKind::Group(b'[') => true,
        _ => token_in(source, items, at, &["&", "&&", "|", "::"]),
    };
    starts_pattern
        && items[block].kind == TokenKind::Group(b'{')
        && (0..block)
            .rev()
            .find(|&index| token_in(source, items, index, &["=>", ",", ";"]))
            .is_some_and(|index| token_in(source, items, index, &["=>"]))
}
