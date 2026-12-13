//! Enter code: a JSX `{…}` or a template's `${…}` (4fdda779 jsx-code.ts:182-186).

use resolve_jsx_tokens::Frame;
use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::Mode;

impl JsxLexer {
    pub fn code_frame(&mut self) {
        self.stack.push(Frame::new(Mode::Code, (0, 0)));
        self.expr_end = false;
        self.after_dot = false;
    }
}
