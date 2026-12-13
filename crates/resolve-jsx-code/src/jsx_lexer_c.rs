//! The lexer's char at an index (4fdda779 jsx-code.ts:164, `this.src.charCodeAt`).

use resolve_jsx_tokens::at;
use crate::jsx_lexer::JsxLexer;

impl JsxLexer {
    pub(crate) fn c(&self, k: usize) -> u32 {
        at(&self.src, k)
    }
}
