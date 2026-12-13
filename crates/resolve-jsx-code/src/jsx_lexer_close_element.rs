//! Closing an element (4fdda779 jsx-code.ts:236-244).

use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::Mode;

impl JsxLexer {
    /// Close the innermost element. Closing an element opened among code ends an expression.
    pub fn close_element(&mut self) {
        self.stack.pop();
        if self.top().mode == Mode::Code {
            self.roots.pop();
            self.expr_end = true;
            self.after_dot = false;
        }
    }
}
