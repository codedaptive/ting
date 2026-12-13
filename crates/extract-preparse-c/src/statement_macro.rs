//! `statement_macro_close`: find the end of a C statement-macro call, including wrapped arguments.

use ::source_files::js::quoted_paren_close;

/// The closing `(line, column)` on the head line or within five continuation lines; a continuation's `;` or brace
/// before the close rejects the call. A balanced head line is accepted even when its arguments contain those tokens.
pub(crate) fn statement_macro_close(view: &[u8], ranges: &[(usize, usize)], i: usize, open: usize) -> Option<(usize, usize)> {
    let line = |k: usize| &view[ranges[k].0..ranges[k].1];
    if let Some(close) = quoted_paren_close(line(i), open) {
        return Some((i, close));
    }
    if line(i).contains(&b';') {
        return None;
    }
    let mut depth = paren_depth(line(i), open);
    for j in i + 1..ranges.len().min(i + 6) {
        match continue_scan(line(j), &mut depth) {
            Ok(Some(close)) => return Some((j, close)),
            Ok(None) => {}
            Err(()) => return None,
        }
    }
    None
}

/// The parentheses still open at the end of the head line, literals skipped (braces do not stop this scan).
fn paren_depth(line: &[u8], open: usize) -> i32 {
    let mut depth = 0;
    let mut k = open;
    while k < line.len() {
        match line[k] {
            b'"' | b'\'' => k = quote_end(line, k),
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ => {}
        }
        k += 1;
    }
    depth
}

/// One continuation line: the `)` that closes the call, nothing yet, or `Err` at a `;` or a brace.
fn continue_scan(line: &[u8], depth: &mut i32) -> Result<Option<usize>, ()> {
    let mut k = 0;
    while k < line.len() {
        match line[k] {
            b'"' | b'\'' => k = quote_end(line, k),
            b';' | b'{' | b'}' => return Err(()),
            b'(' => *depth += 1,
            b')' => {
                *depth -= 1;
                if *depth == 0 {
                    return Ok(Some(k));
                }
            }
            _ => {}
        }
        k += 1;
    }
    Ok(None)
}

/// Skip a literal to its closing quote (or past the line), with backslash escaping the following unit.
fn quote_end(line: &[u8], open: usize) -> usize {
    let mut k = open + 1;
    while k < line.len() && line[k] != line[open] {
        k += if line[k] == b'\\' { 2 } else { 1 };
    }
    k
}

const KEYWORDS: &[&[u8]] = &[b"if", b"while", b"for", b"switch", b"return", b"do", b"else", b"sizeof"];

/// `^[ \t]+([a-z_][a-z0-9_]*|[A-Z_][A-Z0-9_]*)[ \t]*\(` on a line, the name no control keyword: the name's start
/// and the `(`. A PascalCase name matches neither alternative (a constructor, if the file is C++).
pub(crate) fn statement_macro_head(line: &[u8]) -> Option<(usize, usize)> {
    let indent = line.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    if indent == 0 {
        return None;
    }
    fn lower(b: u8) -> bool {
        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'
    }
    fn upper(b: u8) -> bool {
        b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'
    }
    let first = *line.get(indent)?;
    let tries: [(bool, fn(u8) -> bool); 2] =
        [(first.is_ascii_lowercase() || first == b'_', lower), (first.is_ascii_uppercase() || first == b'_', upper)];
    // The fork tests the keyword after the regex matched, so a keyword stops the line (no second alternative).
    let (_, class) = tries.into_iter().find(|t| t.0 && {
        let end = indent + 1 + line[indent + 1..].iter().take_while(|&&b| (t.1)(b)).count();
        let open = end + line[end..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        line.get(open) == Some(&b'(')
    })?;
    let end = indent + 1 + line[indent + 1..].iter().take_while(|&&b| class(b)).count();
    let open = end + line[end..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    (!KEYWORDS.contains(&&line[indent..end])).then_some((indent, open))
}
