//! The statement-level lines of a Python `def`.

use super::{python_line_at, python_statement_lines, PythonDefStatement, PYTHON_HEADER_END};

/// The header of the `def` on 1-based line `def_line` and its statement-level body lines before line `upto` (fork
/// `pythonDefStatements`, name-matcher.ts:28128-28169). The header is each of its lines trimmed, each after a space,
/// up to the line ending `):` or `) -> T:`. The body is `python_statement_lines` over the non-blank lines after it,
/// read the fork's way: a line continuing a bracket or a trailing `\` of an earlier line (strings blanked) is
/// skipped, a blank line between them never ending the `\`; a line inside a nested `def` or `class` is skipped, its
/// header line reported with its name as `nested`; every other line gives its statements: strings blanked, split on
/// `;`, trimmed, empty ones dropped.
pub fn python_def_statements(lines: &[String], def_line: usize, upto: usize) -> (String, Vec<PythonDefStatement>) {
    let (header, header_end) = def_header(lines, def_line, upto);
    let non_blank = (header_end + 1..upto).filter(|&k| !python_line_at(lines, k).trim().is_empty());
    let body = python_statement_lines(lines, non_blank, None)
        .into_iter()
        .map(|entry| PythonDefStatement {
            line: entry.line,
            statements: match entry.nested {
                Some(_) => Vec::new(),
                None => entry.text.split(';').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect(),
            },
            nested: entry.nested,
        })
        .collect();
    (header, body)
}

/// The header text from `def_line` and the line it ends on (fork name-matcher.ts:28133-28138): each line trimmed
/// after a space until the text ends `):` or `) -> T:`, or `upto` or the last line is passed.
fn def_header(lines: &[String], def_line: usize, upto: usize) -> (String, usize) {
    let mut header = String::new();
    let mut ln = def_line;
    while ln <= upto && ln <= lines.len() {
        header.push(' ');
        header.push_str(python_line_at(lines, ln).trim());
        if PYTHON_HEADER_END.as_ref().is_some_and(|re| re.is_match(&header)) {
            break;
        }
        ln += 1;
    }
    (header, ln)
}
