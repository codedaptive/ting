//! `go_param_names`: the names a Go parameter list declares.

use resolve_go_packages::is_go_ident_byte;
use crate::is_go_type_keyword::is_go_type_keyword;

/// The names the parameter list between `from` and `to` declares, each with its offset and the type it is declared
/// as (fork `goParamNames`, `src/resolution/name-matcher.ts:3599-3629`): `(a, b int, c string)` declares a and b as
/// `int` and c as `string`. A list with no typed name names no parameters, its lone identifiers being types:
/// `(int, pkg.T)` and `(*T, ...U)` declare none.
pub(crate) fn go_param_names(code: &str, from: usize, to: usize) -> Vec<(String, usize, String)> {
    let mut names = Vec::new();
    let mut grouped: Vec<(&str, usize)> = Vec::new();
    for (s, e) in top_level_parts(code.as_bytes(), from, to) {
        let text = &code[s..e];
        let lead = text.len() - text.trim_start().len();
        let word = &text[lead..];
        if !word.as_bytes().first().is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_') {
            continue;
        }
        let len = word.bytes().take_while(|&c| is_go_ident_byte(c)).count();
        let name = &word[..len];
        if is_go_type_keyword(name) {
            continue;
        }
        let rest = word[len..].trim_start();
        // `pkg.T` is a type; a variadic `args ...T` is a name.
        if rest.starts_with('.') && !rest.starts_with("...") {
            continue;
        }
        if rest.is_empty() {
            grouped.push((name, s + lead));
            continue;
        }
        // `a, b int`: the names before a typed one share its type.
        let type_ = rest.trim_end();
        for (named, at) in grouped.drain(..) {
            names.push((named.to_string(), at, type_.to_string()));
        }
        names.push((name.to_string(), s + lead, type_.to_string()));
    }
    names
}

/// The list split at its commas outside brackets, as `(start, end)` offsets.
fn top_level_parts(code: &[u8], from: usize, to: usize) -> Vec<(usize, usize)> {
    let mut parts = Vec::new();
    let mut depth = 0i64;
    let mut start = from;
    for (i, &c) in code.iter().enumerate().take(to).skip(from) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                parts.push((start, i));
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push((start, to));
    parts
}
