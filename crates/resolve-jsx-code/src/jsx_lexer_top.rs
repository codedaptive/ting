//! The innermost frame (4fdda779 jsx-code.ts:163).

use resolve_jsx_tokens::Frame;
use crate::jsx_lexer::JsxLexer;

impl JsxLexer {
    /// The stack always holds the file's own code frame below whatever opened on it.
    pub fn top(&mut self) -> &mut Frame {
        let last = self.stack.len() - 1;
        &mut self.stack[last]
    }
}
