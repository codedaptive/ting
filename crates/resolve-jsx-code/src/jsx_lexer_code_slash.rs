//! A `/` among code: a comment, a division or a regex literal (4fdda779 jsx-code.ts:254-289).

use resolve_jsx_tokens::find_from;
use resolve_jsx_tokens::is_id_part;
use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::line_end;
use resolve_jsx_tokens::regex_end;

impl JsxLexer {
    pub(crate) fn code_slash(&mut self) -> bool {
        let i = self.i;
        let d = self.c(i + 1);
        if d == 47 {
            let end = line_end(&self.src, i);
            self.blank(i, end);
            self.i = end;
            return true;
        }
        if d == 42 {
            let Some(end) = find_from(&self.src, "*/", i + 2) else {
                return self.reread();
            };
            self.blank(i, end + 2);
            self.i = end + 2;
            return true;
        }
        if self.expr_end {
            // `/>` among code: an element read as code.
            if d == 62 {
                return self.reread();
            }
            self.starts_expression(i + 1);
            return true;
        }
        let Some(end) = regex_end(&self.src, i) else {
            self.i = i + 1;
            return true;
        };
        self.blank(i + 1, end);
        let mut k = end + 1;
        while k < self.n && is_id_part(self.c(k)) {
            k += 1;
        }
        self.ends_expression(k);
        true
    }
}
