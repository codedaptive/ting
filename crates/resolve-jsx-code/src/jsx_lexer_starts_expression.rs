//! An operator or opener: an expression can start after it (4fdda779 jsx-code.ts:312-314, 319-321, 386-388).

use crate::jsx_lexer::JsxLexer;

impl JsxLexer {
    pub(crate) fn starts_expression(&mut self, next: usize) {
        self.i = next;
        self.expr_end = false;
        self.after_dot = false;
    }
}
