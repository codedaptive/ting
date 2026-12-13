//! `parse_braced_list`: a `{ ... }` specifier list.

use super::is_id_continue::ident_end;
use super::is_id_continue::skip_whitespace;
use super::is_id_continue::is_id_continue;
use super::is_id_continue::is_id_start;

/// `{`, a list of at least one character holding no brace, `}` at `i`: the list text and the position after the
/// closing brace. A list never holds a brace, so an unclosed list ends at the next brace instead of rescanning to the
/// end of the file, which keeps a file of unclosed lists linear. No length cap: a barrel's thousand-name list parses.
pub(super) fn parse_braced_list(s: &str, i: usize) -> Option<(&str, usize)> {
    let body = s[i..].strip_prefix('{')?;
    let len = body.find(['{', '}'])?;
    (len > 0 && body[len..].starts_with('}')).then(|| (&body[..len], i + 1 + len + 1))
}

/// An identifier not followed by an identifier character or `{`, then optional whitespace and an optional comma with
/// whitespace, at `i`: the name and the position after. A default binding is never followed by `{`, so the `${` of a
/// code generator's `` `import ${name} from '${src}'` `` is no binding.
pub(super) fn parse_default_binding(s: &str, i: usize) -> Option<(String, usize)> {
    let end = ident_end(s, i)?;
    if s[end..].starts_with('{') {
        return None;
    }
    let after = skip_whitespace(s, end);
    let after = match s[after..].strip_prefix(',') {
        Some(rest) => skip_whitespace(s, s.len() - rest.len()),
        None => after,
    };
    Some((s[i..end].to_string(), after))
}

/// `*`, `as`, whitespace and an identifier, then optional whitespace, at `i`: the identifier and the position after.
pub(super) fn parse_namespace_binding(s: &str, i: usize) -> Option<(String, usize)> {
    let after_star = s[i..].strip_prefix('*')?;
    let as_at = skip_whitespace(s, s.len() - after_star.len());
    let after_as = s[as_at..].strip_prefix("as")?;
    let name_start = s.len() - after_as.len();
    let name_at = skip_whitespace(s, name_start);
    if name_at == name_start {
        return None;
    }
    let end = ident_end(s, name_at)?;
    Some((s[name_at..end].to_string(), skip_whitespace(s, end)))
}

/// `from`, optional whitespace and a quoted source with no quote inside, at `i`: the source and the position after the
/// closing quote.
pub(super) fn parse_from_clause(s: &str, i: usize) -> Option<(String, usize)> {
    let rest = s[i..].strip_prefix("from")?;
    let quote_at = skip_whitespace(s, s.len() - rest.len());
    s[quote_at..]
        .chars()
        .next()
        .filter(|c| matches!(c, '\'' | '"'))?;
    let start = quote_at + 1;
    let len = s[start..].find(['\'', '"'])?;
    (len > 0).then(|| (s[start..start + len].to_string(), start + len + 1))
}

/// Whether `from` at `i` is the word `from` (not followed by an identifier character).
fn is_from_word(s: &str, i: usize) -> bool {
    s[i..]
        .strip_prefix("from")
        .is_some_and(|rest| !rest.chars().next().is_some_and(is_id_continue))
}

/// The positions after a modifier at `i`, best first. The modifier (`typeof`, `type`, `defer`) is followed directly
/// by `{` or `*` (whitespace allowed), or by whitespace and a name that is not `from`: `import type from '...'` (any
/// spacing) is a default import NAMED `type`, which is why that form gives no position.
pub(super) fn parse_import_modifier(s: &str, i: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for word in ["typeof", "type", "defer"] {
        let Some(rest) = s[i..].strip_prefix(word) else {
            continue;
        };
        let at = s.len() - rest.len();
        let after = skip_whitespace(s, at);
        if s[after..].starts_with(['{', '*']) {
            out.push(after);
        } else if after > at
            && !is_from_word(s, after)
            && s[after..].chars().next().is_some_and(is_id_start)
        {
            out.push(after);
        }
    }
    out
}
