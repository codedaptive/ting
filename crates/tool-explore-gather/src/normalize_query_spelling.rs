//! Erlang/Lua symbol spelling is normalized once; path pinning still reads the raw query.
use regex::Regex;
use search::search::is_js_whitespace;
fn delimiter(c: char) -> bool {
    is_js_whitespace(c) || matches!(c, ',' | '(' | ')' | '[' | ']')
}
pub(crate) fn normalize_query_spelling(query: &str) -> Result<String, String> {
    let arity = Regex::new(r"(?-u:\b)([A-Za-z_][A-Za-z0-9_@]*)/([0-9]{1,3})").map_err(|e| e.to_string())?;
    let mut first = String::new();
    let mut at = 0;
    for c in arity.captures_iter(query) {
        let Some(m) = c.get(0) else {
            continue;
        };
        let right = query[m.end()..].chars().next();
        if right.is_some_and(|ch| !delimiter(ch) && ch != '/') {
            continue;
        }
        first.push_str(&query[at..m.start()]);
        first.push_str(&c[1]);
        at = m.end();
    }
    first.push_str(&query[at..]);
    let qualified = Regex::new(r"(^|[\s,()\[\]])([a-z_][A-Za-z0-9_@]*):([A-Za-z_][A-Za-z0-9_@]*)")
        .map_err(|e| e.to_string())?;
    let mut out = String::new();
    at = 0;
    for c in qualified.captures_iter(&first) {
        let Some(m) = c.get(0) else {
            continue;
        };
        if matches!(&c[2], "kind" | "lang" | "language" | "path" | "name")
            || first[m.end()..].chars().next().is_some_and(|ch| !delimiter(ch))
        {
            continue;
        }
        out.push_str(&first[at..m.start()]);
        out.push_str(&c[1]);
        out.push_str(&c[2]);
        out.push('.');
        out.push_str(&c[3]);
        at = m.end();
    }
    out.push_str(&first[at..]);
    Ok(out)
}
