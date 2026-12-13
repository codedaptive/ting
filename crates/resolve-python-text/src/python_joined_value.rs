//! A Python value joined with the lines that continue it.

use crate::python_expr_scan::python_expr_scan;
use crate::python_expr_open::PythonExprOpen;

/// The value `first`, which starts on 1-based line `ln`, joined with the lines that continue it, and the last line
/// used (fork `pythonJoinedValue`, name-matcher.ts:28042-28053). Only a value `python_expr_scan` reads as
/// `Continues` is joined: each next line, trimmed, is appended after a space (a trailing `\` dropped first), up to
/// `last_line` and at most 30 lines, until the text is `Closed`. A value that is not open, ends `Broken` or never
/// closes is returned as `first` alone at `ln`, so the lines after it are still read as statements of their own.
pub fn python_joined_value(lines: &[String], ln: usize, first: &str, last_line: usize) -> (String, usize) {
    if python_expr_scan(first).1 != PythonExprOpen::Continues {
        return (first.to_string(), ln);
    }
    let mut text = first.to_string();
    let mut end = ln;
    while end < last_line && end - ln < 30 {
        let kept = text.trim_end();
        if let Some(cut) = kept.strip_suffix('\\') {
            text = cut.to_string();
        }
        text.push(' ');
        text.push_str(lines.get(end).map_or("", |l| l.trim()));
        end += 1;
        match python_expr_scan(&text).1 {
            PythonExprOpen::Closed => return (text, end),
            PythonExprOpen::Broken => break,
            PythonExprOpen::Continues => {}
        }
    }
    (first.to_string(), ln)
}
