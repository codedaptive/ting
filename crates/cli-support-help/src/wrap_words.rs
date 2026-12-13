//! `wrap_words`: greedy word wrap on single spaces.

/// `text` split on single spaces and laid greedily into lines of at most `width` characters (chars, not bytes):
/// a word starts a new line when the line already holds a word and the space plus the word would pass `width`.
/// A word longer than `width` stays whole on a line of its own.
pub fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut line_len = 0;
    for word in text.split(' ') {
        let word_len = word.chars().count();
        if line_len > 0 && line_len + 1 + word_len > width {
            lines.push(std::mem::take(&mut line));
            line_len = 0;
        }
        if line_len > 0 {
            line.push(' ');
            line_len += 1;
        }
        line.push_str(word);
        line_len += word_len;
    }
    lines.push(line);
    lines
}
