//! `word_end`: the end of the run of `\w` units at an offset.

use super::is_word;

/// The offset just past the run of word units (`is_word`) starting at `at`; `at` itself when none starts there.
pub fn word_end(view: &[u8], at: usize) -> usize {
    let mut end = at;
    while end < view.len() && is_word(view[end]) {
        end += 1;
    }
    end
}
