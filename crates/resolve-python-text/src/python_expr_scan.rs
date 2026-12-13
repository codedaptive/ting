//! The top-level shape of a Python expression.

use ::resolve_base::python::text::python_string_close;

use crate::python_expr_open::PythonExprOpen;

/// The top-level shape of an expression and whether it is complete (fork `pythonExprScan`,
/// name-matcher.ts:27936-27963). A string literal reads `S` (its `r`/`b`/`f`/`u` prefix, up to two letters, dropped)
/// and everything inside brackets is dropped, the outermost brackets kept: `Client(a, f(b))` is `Client()`,
/// `Pool().acquire()` stays itself. Whitespace runs collapse to one space and the shape is trimmed. No shape
/// (`None`) with `Continues` for a bracket or triple-quoted string still open or a trailing `\`; with `Broken` for a
/// single-quoted string left open or a closing bracket never opened. A backslash inside a string skips the next
/// character.
pub(crate) fn python_expr_scan(raw: &str) -> (Option<String>, PythonExprOpen) {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::new();
    let mut depth: i32 = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' {
            match string_literal(&chars, i, depth, &mut out) {
                Ok(next) => i = next,
                Err(open) => return (None, open),
            }
            continue;
        }
        if !shape_char(c, &mut depth, &mut out) {
            return (None, PythonExprOpen::Broken);
        }
        i += 1;
    }
    let shape = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if depth > 0 || shape.ends_with('\\') {
        return (None, PythonExprOpen::Continues);
    }
    (Some(shape), PythonExprOpen::Closed)
}

/// The string literal opened at `at` (fork name-matcher.ts:27941-27948): read as `S` at depth 0, its prefix letters
/// dropped; the index after it, or why it never closes (`Continues` for a triple quote, `Broken` for a single one).
fn string_literal(chars: &[char], at: usize, depth: i32, out: &mut String) -> Result<usize, PythonExprOpen> {
    let (close, q) = python_string_close(chars, at);
    if close >= chars.len() {
        return Err(if q == 3 { PythonExprOpen::Continues } else { PythonExprOpen::Broken });
    }
    if depth == 0 {
        drop_string_prefix(out);
        out.push('S');
    }
    Ok(close + q)
}

/// One character outside strings (fork name-matcher.ts:27949-27958): a bracket moves the depth and is kept at depth
/// 0, any other character is kept at depth 0. False for a closing bracket never opened.
fn shape_char(c: char, depth: &mut i32, out: &mut String) -> bool {
    let opens = matches!(c, '(' | '[' | '{');
    let closes = matches!(c, ')' | ']' | '}');
    if closes {
        *depth -= 1;
    }
    if *depth < 0 {
        return false;
    }
    if *depth == 0 {
        out.push(c);
    }
    if opens {
        *depth += 1;
    }
    true
}

/// The fork's `replace(/[rbfuRBFU]{1,2}$/, '')`: up to two trailing string-prefix letters dropped.
fn drop_string_prefix(out: &mut String) {
    for _ in 0..2 {
        if !out.ends_with(['r', 'b', 'f', 'u', 'R', 'B', 'F', 'U']) {
            return;
        }
        out.pop();
    }
}
