//! Mark a range to blank (4fdda779 jsx-code.ts:178-180).

use crate::jsx_lexer::JsxLexer;

impl JsxLexer {
    /// An empty range is not marked; an end past the text is cut to it.
    pub(crate) fn blank(&mut self, from: usize, to: usize) {
        if to > from {
            self.blanks.push(from);
            self.blanks.push(to.min(self.n));
        }
    }
}
