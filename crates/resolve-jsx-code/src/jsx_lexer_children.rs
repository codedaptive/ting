//! One step among an element's children (4fdda779 jsx-code.ts:489-518).

use resolve_jsx_tokens::is_id_start;
use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::name_end;
use resolve_jsx_tokens::skip_space;

impl JsxLexer {
    /// False when the file is given up.
    pub(crate) fn children(&mut self, c: u32) -> bool {
        let i = self.i;
        if c == 123 {
            self.code_frame();
            self.i = i + 1;
            return true;
        }
        if c == 60 {
            let d = self.c(i + 1);
            if d == 47 {
                return self.closing_tag();
            }
            if (d == 62 || is_id_start(d)) && self.open_element(i) {
                return true;
            }
            return self.reread();
        }
        // JSX text can't hold a `>` or a `}`: code read as text.
        if c == 62 || c == 125 {
            return self.reread();
        }
        let mut end = i + 1;
        while end < self.n && !matches!(self.c(end), 123 | 60 | 62 | 125) {
            end += 1;
        }
        self.i = end;
        true
    }

    /// `</name>`, which must name the element it closes.
    fn closing_tag(&mut self) -> bool {
        let start = skip_space(&self.src, self.i + 2);
        let end = name_end(&self.src, start);
        let gt = skip_space(&self.src, end);
        let (from, to) = self.top().name;
        if self.c(gt) != 62 || self.src[start..end] != self.src[from..to] {
            return self.reread();
        }
        self.i = gt + 1;
        self.close_element();
        true
    }
}
