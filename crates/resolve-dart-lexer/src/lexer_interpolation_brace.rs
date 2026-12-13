//! `Lexer::interpolation_brace`.

use crate::lexer::Lexer;

impl Lexer<'_> {
    /// A brace in an interpolation's code: one it opens, one it closes, or the `}` that ends it and resumes its string.
    pub(crate) fn interpolation_brace(&mut self, i: usize) {
        let opens = self.source.as_bytes()[i] == b'{';
        let Some(top) = self.suspended.last_mut() else {
            return;
        };
        if opens {
            top.1 += 1;
        } else if top.1 > 0 {
            top.1 -= 1;
        } else {
            let quote = top.0;
            self.suspended.pop();
            self.blank(i, i + 1);
            self.quote = Some(quote);
            self.raw = false;
        }
    }
}
