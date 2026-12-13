//! `extends_clause`: the text a TS/JS class declaration's `extends` clause is written in.

use crate::js_words::js_words;

/// Where `word` is first written as a whole word in `text`.
fn first_word(text: &str, word: &str) -> Option<usize> {
    js_words(text).into_iter().find(|&(_, w)| w == word).map(|(at, _)| at)
}

/// Whether the `(`s before `at` in `text` are all closed: a `class` inside a decorator's arguments is not the
/// declaration's keyword.
fn outside_parens(text: &str, at: usize) -> bool {
    let before = &text[..at];
    before.matches('(').count() <= before.matches(')').count()
}

/// `rest` (the text after the `class` keyword) up to the body's `{`, with every `<...>` list blanked: a type
/// parameter's bound (`<T extends Store>`) and a type argument (`Base<Peer>`) are no supertype the class extends. A
/// `{` inside a type list or a parenthesis (`<T extends { id: number }>`, `extends mixin({})`) is not the body's.
fn top_level_header(rest: &str) -> String {
    let (mut angle, mut paren, mut prev) = (0usize, 0usize, ' ');
    let mut out = String::with_capacity(rest.len());
    for c in rest.chars() {
        match c {
            '{' if angle == 0 && paren == 0 => break,
            '<' => angle += 1,
            '>' if angle > 0 && prev != '=' => angle -= 1,
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            _ => {}
        }
        out.push(if angle > 0 || matches!(c, '<' | '>') { ' ' } else { c });
        prev = c;
    }
    out
}

/// What the `extends` clause of the class declared in `decl` (its text from its start column) is written in: the text
/// after the top-level `extends` keyword up to `implements` or the body's `{`, type lists blanked (see
/// `top_level_header`); empty when the class extends nothing. `None` when `decl` writes no `class` keyword outside a
/// decorator's arguments. The fork reads a class's superclasses from its resolved `extends` edges
/// (`getSuperclassNodes`, `resolution/index.ts:1160-1170`); Tessera's supertype nodes carry `implements` targets beside
/// them with no edge kind to tell the two apart, so the header does.
pub(crate) fn extends_clause(decl: &str) -> Option<String> {
    let (keyword, _) = js_words(decl)
        .into_iter()
        .find(|&(at, word)| word == "class" && !decl[..at].ends_with('.') && outside_parens(decl, at))?;
    let header = top_level_header(&decl[keyword + "class".len()..]);
    let Some(extends) = first_word(&header, "extends") else {
        return Some(String::new());
    };
    let clause = &header[extends + "extends".len()..];
    let end = first_word(clause, "implements").unwrap_or(clause.len());
    Some(clause[..end].to_string())
}
