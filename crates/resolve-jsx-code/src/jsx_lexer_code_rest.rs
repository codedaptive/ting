//! Numbers, dots and the remaining punctuation among code (4fdda779 jsx-code.ts:346-389).

use resolve_jsx_tokens::is_id_part;
use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::line_end;

impl JsxLexer {
    pub(crate) fn code_rest(&mut self, c: u32) -> bool {
        let i = self.i;
        let d = self.c(i + 1);
        let digit = |x: u32| (48..=57).contains(&x);
        if digit(c) || (c == 46 && digit(d)) {
            let mut end = i + 1;
            while end < self.n && (is_id_part(self.c(end)) || self.c(end) == 46) {
                end += 1;
            }
            self.ends_expression(end);
            return true;
        }
        if c == 46 {
            if d == 46 && self.c(i + 2) == 46 {
                self.starts_expression(i + 3);
            } else {
                self.i = i + 1;
                self.expr_end = false;
                self.after_dot = true;
            }
            return true;
        }
        if c == 41 || c == 93 {
            self.ends_expression(i + 1);
            return true;
        }
        // `++` and `--` leave the expression where it was, and so does TypeScript's `x!`.
        if (c == 43 || c == 45) && d == c {
            self.i = i + 2;
            return true;
        }
        if c == 33 && self.expr_end && d != 61 {
            self.i = i + 1;
            return true;
        }
        if c == 35 && i == 0 && d == 33 {
            self.i = line_end(&self.src, 0);
            return true;
        }
        self.starts_expression(i + 1);
        true
    }
}
