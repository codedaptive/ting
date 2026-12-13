//! `Lexer::in_string`.

use crate::lexer::Lexer;

impl Lexer<'_> {
    /// One step inside a string at `i`; the offset to read next (`:554-582`).
    pub(crate) fn in_string(&mut self, i: usize, quote: &'static [u8]) -> usize {
        let src = self.source.as_bytes();
        if src[i..].starts_with(quote) {
            self.quote = None;
            return i + quote.len();
        }
        if !self.raw && src[i] == b'\\' {
            self.blank(i, i + 2);
            return i + 2;
        }
        if !self.raw && src[i] == b'$' && src.get(i + 1) == Some(&b'{') {
            self.blank(i, i + 2);
            self.suspended.push((quote, 0));
            self.quote = None;
            return i + 2;
        }
        if quote.len() != 1 || src[i] != b'\n' {
            self.blank(i, i + 1);
        } else {
            self.quote = None;
        }
        i + 1
    }
}
