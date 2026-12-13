//! One step in a template's text (4fdda779 jsx-code.ts:392-418).

use crate::jsx_lexer::JsxLexer;

impl JsxLexer {
    pub(crate) fn template(&mut self, c: u32) -> bool {
        let i = self.i;
        if c == 96 {
            self.stack.pop();
            self.ends_expression(i + 1);
            return true;
        }
        if c == 92 {
            self.blank(i, i + 2);
            self.i = i + 2;
            return true;
        }
        if c == 36 && self.c(i + 1) == 123 {
            self.code_frame();
            self.i = i + 2;
            return true;
        }
        let mut end = i + 1;
        while end < self.n && !matches!(self.c(end), 96 | 92 | 36) {
            end += 1;
        }
        self.blank(i, end);
        self.i = end;
        true
    }
}
