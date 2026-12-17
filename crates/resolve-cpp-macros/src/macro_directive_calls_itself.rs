//! `macro_directive_calls_itself`: whether a function-like macro's body calls the macro's own name.

use shared_text::is_js_whitespace as is_js_space;

/// Whether the body of the `#define NAME(` at `lines[index]`, its `\` continuation lines joined with a space, calls
/// `name` as `NAME (` or `(NAME) (` (fork `callsItself`, cpp-macro-visibility.ts:217-223). The fork's per-name regex
/// is a scan here, so no pattern is built per name.
pub(crate) fn macro_directive_calls_itself(lines: &[String], index: usize, name: &str) -> bool {
    let mut text = lines[index].clone();
    let mut j = index;
    while lines[j].trim_end_matches(is_js_space).ends_with('\\') && j + 1 < lines.len() {
        text.push(' ');
        text.push_str(&lines[j + 1]);
        j += 1;
    }
    let body = &text[text.find('(').map_or(0, |at| at + 1)..];
    // Occurrences overlapping an earlier one follow a word character, so neither form can start there.
    body.match_indices(name)
        .any(|(at, _)| called_at(&body[..at], &body[at + name.len()..]))
}

/// Whether a name with `before` and `after` around it reads `\bNAME\s*\(` or `\(\s*NAME\s*\)\s*\(`.
fn called_at(before: &str, after: &str) -> bool {
    let after = after.trim_start_matches(is_js_space);
    let word_before = before
        .bytes()
        .next_back()
        .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !word_before && after.starts_with('(') {
        return true;
    }
    before.trim_end_matches(is_js_space).ends_with('(')
        && after
            .strip_prefix(')')
            .is_some_and(|rest| rest.trim_start_matches(is_js_space).starts_with('('))
}
