//! `strip_js_comments`: remove JavaScript comments, leaving strings alone.



/// Strips `//` and `/* */` comments from top-level JS/TS text. It tracks three contexts only: single-quote,
/// double-quote and template strings; it has no regex-literal awareness, which is fine for top-level files and import
/// lists. A block comment becomes a space (`A/**/as B` must stay two words); a line comment leaves its newline.
pub(super) fn strip_js_comments(content: &str) -> String {
    let chars: Vec<char> = content.chars().collect();
    let mut out = String::with_capacity(content.len());
    let mut quote: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        let next = chars.get(i + 1).copied();
        if let Some(q) = quote {
            out.push(ch);
            if ch == '\\' && next.is_some() {
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if ch == q {
                quote = None;
            }
            i += 1;
        } else if matches!(ch, '"' | '\'' | '`') {
            quote = Some(ch);
            out.push(ch);
            i += 1;
        } else if ch == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && next == Some('*') {
            i += 2;
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i += 2;
            out.push(' ');
        } else {
            out.push(ch);
            i += 1;
        }
    }
    out
}

/// Removes, from the start of each line, whitespace and a `*` that does not begin `*/`.
pub(super) fn without_jsdoc_prefixes(list: &str) -> String {
    let lines: Vec<String> = list
        .split('\n')
        .map(|line| {
            let body = line.trim_start_matches([' ', '\t']);
            match body.strip_prefix('*') {
                Some(rest) if !rest.starts_with('/') => rest.to_string(),
                _ => line.to_string(),
            }
        })
        .collect();
    lines.join("\n")
}

/// The list with comments stripped, only when it holds a `/` (most do not): a comma in a comment must not split it.
pub(super) fn clean_specifier_list(list: &str) -> String {
    if list.contains('/') {
        strip_js_comments(list)
    } else {
        list.to_string()
    }
}
