//! `split_cpp_top_level`: C++ text split at the commas outside its brackets.

/// `text` split on each comma outside `<>`, `()`, `[]` and `{}`, pieces untrimmed, an empty text one empty piece
/// (fork `splitTopLevel`, cpp-type-aliases.ts:222-237). Every bracket counts alike, so a stray closer never takes the
/// depth below zero.
pub fn split_cpp_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0usize, 0);
    for (i, c) in text.char_indices() {
        match c {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}
