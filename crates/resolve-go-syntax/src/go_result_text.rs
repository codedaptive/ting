//! `go_result_text`: one result type of a Go signature, as written.

use std::sync::LazyLock;

use regex::Regex;

use crate::go_closing_bracket::go_closing_bracket;
use crate::go_split_top_level::go_split_top_level;
use resolve_go_declarations::is_go_type_keyword;

/// A named result, `n int`: its name, then its type (fork line 27349).
static NAMED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?s)^([A-Za-z_][A-Za-z0-9_]*)\s+(\S.*)$").ok());

/// Result `result` (0-based) of a Go signature written `(params) results`, as written: `CardDo` of
/// `(value int) CardDo`, `*Response` of `(ctx context.Context) (*Response, error)`, `int` of `() (n int, err error)`
/// (fork `goResultText`, `src/resolution/name-matcher.ts:27330-27360`). Named results share a type with the names
/// before it, so a name's type is the first one written from it on. `None` when there is no such result.
pub fn go_result_text(signature: &str, result: usize) -> Option<&str> {
    let sig = signature.trim();
    if !sig.starts_with('(') {
        return None;
    }
    let text = sig[go_closing_bracket(sig, 0)? + 1..].trim();
    if text.is_empty() {
        return None;
    }
    if !text.starts_with('(') {
        return (result == 0).then_some(text);
    }
    let end = go_closing_bracket(text, 0)?;
    let parts: Vec<&str> =
        go_split_top_level(&text[1..end], ",").into_iter().map(str::trim).filter(|p| !p.is_empty()).collect();
    let wanted = if parts.iter().any(|p| named(p).is_some()) {
        parts.iter().skip(result).find_map(|p| named(p))
    } else {
        parts.get(result).copied()
    };
    wanted.map(str::trim)
}

/// The type of a named result `name T`, unless the first word is a keyword starting a type (`func(…) error`).
fn named(part: &str) -> Option<&str> {
    let found = NAMED.as_ref()?.captures(part)?;
    if is_go_type_keyword(found.get(1)?.as_str()) {
        return None;
    }
    Some(found.get(2)?.as_str())
}
