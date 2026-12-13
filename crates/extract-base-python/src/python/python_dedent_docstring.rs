//! dedentDocstring, fork 4fdda779 languages/python.ts:89-115.

use extract_base_syntax::is_js_whitespace;

/// A docstring's text with PEP 257's indentation rule applied, so it reads as a comment-derived one does: line
/// breaks become `\n`, tabs expand to 8-column stops, the common indent of the lines after the first is removed
/// (the first starts right after the opening quotes), the first line is trimmed, the others lose trailing
/// whitespace, and blank leading and trailing lines are dropped.
pub(crate) fn python_dedent_docstring(raw: &str) -> String {
    let lines: Vec<String> = raw
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(expand_tabs)
        .collect();
    let blank = |line: &str| line.trim_matches(is_js_whitespace).is_empty();
    let indent = lines[1..]
        .iter()
        .filter(|line| !blank(line))
        .map(|line| line.chars().take_while(|c| is_js_whitespace(*c)).count())
        .min()
        .unwrap_or(0);
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    out.push(lines[0].trim_matches(is_js_whitespace).to_string());
    out.extend(lines[1..].iter().map(|line| {
        line.chars()
            .skip(indent)
            .collect::<String>()
            .trim_end_matches(is_js_whitespace)
            .to_string()
    }));
    let start = out.iter().position(|line| !blank(line)).unwrap_or(out.len());
    let end = out.iter().rposition(|line| !blank(line)).map_or(start, |last| last + 1);
    out[start..end].join("\n")
}

/// Each tab becomes the spaces up to the next multiple-of-8 column.
fn expand_tabs(line: &str) -> String {
    let mut column = 0;
    let mut out = String::with_capacity(line.len());
    for c in line.chars() {
        if c == '\t' {
            let width = 8 - column % 8;
            out.push_str(&" ".repeat(width));
            column += width;
        } else {
            out.push(c);
            column += 1;
        }
    }
    out
}
