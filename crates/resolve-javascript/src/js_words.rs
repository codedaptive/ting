//! `js_words`: the identifier words a piece of TS/JS text writes.

use ::resolve_base::source_text::is_js_word_char;

/// Each maximal run of the fork's `[\w$]` characters (`is_js_word_char`) in `text`, left to right, with the byte
/// offset it starts at: the places the fork's `(?<![\w$])word(?![\w$])` can match, for every word at once.
pub(crate) fn js_words(text: &str) -> Vec<(usize, &str)> {
    let mut words = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices() {
        match (is_js_word_char(c), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                words.push((from, &text[from..at]));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        words.push((from, &text[from..]));
    }
    words
}
