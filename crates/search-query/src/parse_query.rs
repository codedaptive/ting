//! `parse_query`: the fork's `parseQuery` (query-parser.ts).

use crate::ParsedQuery;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use search_text::is_js_whitespace;

/// Split `raw` into field filters and free text. Never fails.
///
/// Tokens are whitespace-separated; a `"…"` span, at the start or inside a token, belongs to that token whitespace
/// and all, and an unterminated quote takes the rest of the input. A token `key:value` (colon neither first nor last)
/// with key `kind` (an exact node kind), `lang`/`language` (a language, lowercased), `path` or `name` (kept as typed)
/// becomes a filter, the value losing one surrounding pair of double quotes. Every other token, an empty value or an
/// unknown kind or language included, stays in `text`.
pub fn parse_query(raw: &str) -> ParsedQuery {
    let mut out = ParsedQuery::default();
    let mut text_parts: Vec<&str> = Vec::new();
    for tok in tokens(raw) {
        match filter_of(tok) {
            Some(Filter::Kind(kind)) => out.kinds.push(kind),
            Some(Filter::Language(language)) => out.languages.push(language),
            Some(Filter::Path(value)) => out.path_filters.push(value.to_string()),
            Some(Filter::Name(value)) => out.name_filters.push(value.to_string()),
            None => text_parts.push(tok),
        }
    }
    out.text = text_parts
        .join(" ")
        .trim_matches(is_js_whitespace)
        .to_string();
    out
}

enum Filter<'a> {
    Kind(NodeKind),
    Language(Language),
    Path(&'a str),
    Name(&'a str),
}

/// The filter a token names, or None when it stays text.
fn filter_of(tok: &str) -> Option<Filter<'_>> {
    let colon = tok.find(':')?;
    if colon == 0 || colon == tok.len() - 1 {
        return None;
    }
    let key = tok[..colon].to_lowercase();
    let value = unquote(&tok[colon + 1..]);
    if value.is_empty() {
        return None;
    }
    match key.as_str() {
        "kind" => value.parse().ok().map(Filter::Kind),
        "lang" | "language" => value.to_lowercase().parse().ok().map(Filter::Language),
        "path" => Some(Filter::Path(value)),
        "name" => Some(Filter::Name(value)),
        _ => None,
    }
}

/// `s` without one surrounding pair of double quotes.
fn unquote(s: &str) -> &str {
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// The whitespace-separated tokens of `raw`, a quoted span kept inside its token.
fn tokens(raw: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut chars = raw.char_indices().peekable();
    while let Some(&(start, c)) = chars.peek() {
        if is_js_whitespace(c) {
            chars.next();
            continue;
        }
        let mut end = raw.len();
        while let Some(&(at, c)) = chars.peek() {
            if is_js_whitespace(c) {
                end = at;
                break;
            }
            chars.next();
            if c == '"' {
                match raw[at + 1..].find('"') {
                    // Skip to just past the closing quote.
                    Some(rel) => {
                        let close = at + 1 + rel;
                        while chars.peek().is_some_and(|&(i, _)| i <= close) {
                            chars.next();
                        }
                    }
                    None => while chars.next().is_some() {},
                }
            }
        }
        out.push(&raw[start..end]);
    }
    out
}
