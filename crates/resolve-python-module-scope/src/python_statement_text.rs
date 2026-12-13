//! The text of one Python statement with its continuation lines.

/// The statement that starts at line `index`: that line, then each following line that starts no statement, joined
/// by `\n` (the join the fork's `pythonDynamicGlobalWrite` and `pythonExternalWrites` share, name-matcher.ts:1289,
/// :1358). An index past the last line gives an empty text.
pub fn python_statement_text(lines: &[String], statements: &[bool], index: usize) -> String {
    let mut text = lines.get(index).cloned().unwrap_or_default();
    for line in (index + 1..lines.len())
        .take_while(|&j| !statements.get(j).copied().unwrap_or(false))
        .map(|j| &lines[j])
    {
        text.push('\n');
        text.push_str(line);
    }
    text
}
