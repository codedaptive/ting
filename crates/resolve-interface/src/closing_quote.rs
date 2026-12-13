//! `closing_quote`: where a string or character literal ends (4fdda779, override-parameters.ts:404-410).

/// The index of the quote closing the literal opening at `open` in `text` (a backslash escapes the next byte), or
/// the text's last index when it runs to the end.
pub(crate) fn closing_quote(text: &[u8], open: usize) -> usize {
    let quote = text[open];
    let mut j = open + 1;
    while j < text.len() && text[j] != quote {
        j += if text[j] == b'\\' { 2 } else { 1 };
    }
    j.min(text.len() - 1)
}
