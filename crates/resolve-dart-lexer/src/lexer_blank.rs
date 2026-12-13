//! `Lexer::blank`.

use crate::lexer::Lexer;

impl Lexer<'_> {
    pub(crate) fn blank(&mut self, from: usize, to: usize) {
        for k in from..to.min(self.out.len()) {
            if !matches!(self.out[k], b'\n' | b'\r') {
                self.out[k] = b' ';
            }
        }
    }
}
