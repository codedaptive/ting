//! `Lexer::in_code`.

use crate::is_word_char::is_word_char;
use crate::lexer::Lexer;
use shared_text::is_js_whitespace as is_js_space;

impl Lexer<'_> {
    /// One step in code at `i`; the offset to read next (`:583-627`).
    pub(crate) fn in_code(&mut self, i: usize) -> usize {
        let src = self.source.as_bytes();
        match (src[i], src.get(i + 1)) {
            (b'/', Some(b'/')) => {
                let end = src[i..].iter().position(|&c| c == b'\n').map_or(src.len(), |p| i + p);
                self.blank(i, end);
                end
            }
            (b'/', Some(b'*')) => {
                let end = block_comment_end(src, i);
                self.blank(i, end);
                end
            }
            (b'{' | b'}', _) if !self.suspended.is_empty() => {
                self.interpolation_brace(i);
                i + 1
            }
            (b'"' | b'\'', _) => {
                let ch = src[i];
                self.raw = i.checked_sub(1).is_some_and(|p| src[p] == b'r')
                    && !i.checked_sub(2).is_some_and(|p| is_word_char(src[p]));
                let triple = src.get(i + 1) == Some(&ch) && src.get(i + 2) == Some(&ch);
                let quote: &'static [u8] = match (ch, triple) {
                    (b'"', true) => b"\"\"\"",
                    (b'"', false) => b"\"",
                    (_, true) => b"'''",
                    (_, false) => b"'",
                };
                self.quote = Some(quote);
                i + quote.len()
            }
            _ => {
                let blank = self.source.get(i..).and_then(|rest| rest.chars().next()).filter(|&c| !c.is_ascii() && is_js_space(c));
                if let Some(c) = blank {
                    self.blank(i, i + c.len_utf8());
                }
                i + 1
            }
        }
    }
}

/// The end of the block comment opened at `from`, nested ones included, or the end of the source (`:590-606`).
fn block_comment_end(src: &[u8], from: usize) -> usize {
    let mut depth = 1;
    let mut j = from + 2;
    while j < src.len() && depth > 0 {
        match (src[j], src.get(j + 1)) {
            (b'/', Some(b'*')) => {
                depth += 1;
                j += 2;
            }
            (b'*', Some(b'/')) => {
                depth -= 1;
                j += 2;
            }
            _ => j += 1,
        }
    }
    j
}
