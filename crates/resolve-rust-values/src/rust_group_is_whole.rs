//! `rust_group_is_whole`: whether the first bracket group a text opens closes at the text's end.

/// True when the first `(`, `[` or `{` group in `text` closes on its last character (fork 4fdda779
/// name-matcher.ts:12070-12080 rustGroupIsWhole). Brackets of all three kinds count as one depth, as in the fork.
pub(crate) fn rust_group_is_whole(text: &str) -> bool {
    // Signed, as in the fork: a stray closer drops below zero and cannot end a group.
    let mut depth = 0isize;
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return i == text.len() - 1;
                }
            }
            _ => {}
        }
    }
    false
}
